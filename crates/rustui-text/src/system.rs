//! A production [`TextSystem`] backed by real font shaping.
//!
//! [`ProductionTextSystem`] discovers installed fonts, shapes with
//! `rustybuzz`, falls back across families for missing glyphs, breaks lines
//! with Unicode rules and reports font-derived metrics.
//!
//! ```
//! use rustui_text::ProductionTextSystem;
//! use rustui_render::text::{TextStyle, TextSystem};
//!
//! let mut text = ProductionTextSystem::new();
//! let shaped = text.shape("Hello", &TextStyle::new(14.0), None);
//! assert!(shaped.metrics.size.height > 0.0);
//! ```

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use rustui_core::geometry::Size;
use rustui_render::command::{FontId, Glyph, GlyphRun};
use rustui_render::renderer::FontRegistry;
use rustui_render::text::{ShapedText, SimpleTextSystem, TextMetrics, TextStyle, TextSystem};

use crate::database::FontDatabase;
use crate::linebreak;

/// A text system that shapes with installed fonts.
///
/// Font bytes are loaded lazily and registered in [`FontRegistry`], available
/// through [`registry`](Self::registry) so a renderer can draw the glyphs.
pub struct ProductionTextSystem {
    database: FontDatabase,
    registry: FontRegistry,
    font_ids: HashMap<usize, FontId>,
    bytes: HashMap<usize, Arc<[u8]>>,
    coverage: HashMap<(usize, char), bool>,
    resolved: HashMap<(Option<usize>, char), Option<usize>>,
    fallback: SimpleTextSystem,
}

impl Default for ProductionTextSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl ProductionTextSystem {
    /// Discovers the platform's fonts.
    #[must_use]
    pub fn new() -> Self {
        Self::with_database(FontDatabase::discover())
    }

    /// Uses an existing database, for example one built from a test fixture.
    #[must_use]
    pub fn with_database(database: FontDatabase) -> Self {
        Self {
            database,
            registry: FontRegistry::new(),
            font_ids: HashMap::new(),
            bytes: HashMap::new(),
            coverage: HashMap::new(),
            resolved: HashMap::new(),
            fallback: SimpleTextSystem::default(),
        }
    }

    /// The discovered font catalog.
    #[must_use]
    pub fn database(&self) -> &FontDatabase {
        &self.database
    }

    /// Font resources registered while shaping.
    ///
    /// A renderer reads these through
    /// [`ResourceProvider`](rustui_render::renderer::ResourceProvider).
    #[must_use]
    pub fn registry(&self) -> &FontRegistry {
        &self.registry
    }

    /// Number of discovered faces.
    #[must_use]
    pub fn face_count(&self) -> usize {
        self.database.len()
    }

    fn face_bytes(&mut self, face: usize) -> Option<Arc<[u8]>> {
        if let Some(bytes) = self.bytes.get(&face) {
            return Some(bytes.clone());
        }
        let record = self.database.faces().get(face)?.clone();
        let bytes: Arc<[u8]> = std::fs::read(record.path()).ok()?.into();
        self.bytes.insert(face, bytes.clone());
        Some(bytes)
    }

    fn covers(&mut self, face: usize, character: char) -> bool {
        if let Some(&covered) = self.coverage.get(&(face, character)) {
            return covered;
        }
        let covered = self.face_bytes(face).is_some_and(|bytes| {
            let index = self.database.faces()[face].index();
            ttf_parser::Face::parse(&bytes, index)
                .ok()
                .and_then(|parsed| parsed.glyph_index(character))
                .is_some()
        });
        self.coverage.insert((face, character), covered);
        covered
    }

    fn resolve_char(&mut self, preferred: Option<usize>, character: char) -> Option<usize> {
        if let Some(&resolved) = self.resolved.get(&(preferred, character)) {
            return resolved;
        }
        let mut result = None;
        if let Some(face) = preferred
            && self.covers(face, character)
        {
            result = Some(face);
        }
        if result.is_none() {
            for face in 0..self.database.len() {
                if Some(face) == preferred {
                    continue;
                }
                if self.covers(face, character) {
                    result = Some(face);
                    break;
                }
            }
        }
        self.resolved.insert((preferred, character), result);
        result
    }

    fn font_id(&mut self, face: usize) -> FontId {
        if let Some(&id) = self.font_ids.get(&face) {
            return id;
        }
        let Some(data) = self.face_bytes(face) else {
            return FontId::from_raw(0);
        };
        let index = self.database.faces()[face].index();
        let id = self.registry.register(data, index);
        self.font_ids.insert(face, id);
        id
    }

    fn preferred_face(&self, style: &TextStyle) -> Option<usize> {
        self.database
            .best_match(style.family.as_deref(), style.weight, style.italic)
    }

    fn primary_font_id(&mut self, style: &TextStyle) -> FontId {
        match self.preferred_face(style) {
            Some(face) => self.font_id(face),
            None => FontId::from_raw(0),
        }
    }

    /// Vertical metrics `(ascent, descent, line gap)` in logical pixels.
    fn vertical_metrics(&mut self, face: Option<usize>, style: &TextStyle) -> (f32, f32, f32) {
        if let Some(face) = face
            && let Some(bytes) = self.face_bytes(face)
            && let Ok(parsed) = ttf_parser::Face::parse(&bytes, self.database.faces()[face].index())
        {
            let upem = f32::from(parsed.units_per_em()).max(1.0);
            let scale = style.size / upem;
            return (
                f32::from(parsed.ascender()) * scale,
                -f32::from(parsed.descender()) * scale,
                f32::from(parsed.line_gap()) * scale,
            );
        }
        (style.size * 0.8, style.size * 0.2, 0.0)
    }

    fn range_width(&mut self, text: &str, style: &TextStyle) -> f32 {
        self.shape_line(text, style, 0.0).width
    }

    fn shape_line(&mut self, text: &str, style: &TextStyle, baseline: f32) -> LineLayout {
        let preferred = self.preferred_face(style);
        let (ascent, descent, line_gap) = self.vertical_metrics(preferred, style);
        let mut runs: Vec<(usize, Vec<Glyph>)> = Vec::new();
        let mut pen = 0.0;

        let mut group_start = 0;
        let mut group_face: Option<usize> = None;
        for (offset, character) in text.char_indices() {
            let face = if character.is_control() {
                None
            } else {
                self.resolve_char(preferred, character)
            };
            if offset == 0 {
                group_face = face;
            } else if face != group_face {
                self.push_run(
                    text,
                    group_start..offset,
                    group_face,
                    style,
                    baseline,
                    &mut pen,
                    &mut runs,
                );
                group_start = offset;
                group_face = face;
            }
        }
        if !text.is_empty() {
            self.push_run(
                text,
                group_start..text.len(),
                group_face,
                style,
                baseline,
                &mut pen,
                &mut runs,
            );
        }

        LineLayout {
            runs,
            width: pen,
            ascent,
            descent,
            line_gap,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push_run(
        &mut self,
        text: &str,
        range: Range<usize>,
        face: Option<usize>,
        style: &TextStyle,
        baseline: f32,
        pen: &mut f32,
        runs: &mut Vec<(usize, Vec<Glyph>)>,
    ) {
        let slice = &text[range.clone()];
        let face = face.filter(|&face| self.face_bytes(face).is_some());
        let Some(face) = face else {
            for character in slice.chars() {
                *pen += simple_advance(character, style);
            }
            return;
        };

        let data = self.face_bytes(face).expect("checked above");
        let index = self.database.faces()[face].index();
        let Some(face_ref) = rustybuzz::Face::from_slice(&data, index) else {
            for character in slice.chars() {
                *pen += simple_advance(character, style);
            }
            return;
        };
        let upem = (face_ref.units_per_em() as f32).max(1.0);
        let scale = style.size / upem;

        let mut buffer = rustybuzz::UnicodeBuffer::new();
        buffer.push_str(slice);
        buffer.guess_segment_properties();
        let shaped = rustybuzz::shape(&face_ref, &[], buffer);

        let mut glyphs = Vec::with_capacity(shaped.len());
        for (info, position) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
            let advance = position.x_advance as f32 * scale + style.letter_spacing;
            glyphs.push(Glyph {
                glyph_id: info.glyph_id,
                cluster: range.start + info.cluster as usize,
                x: *pen + position.x_offset as f32 * scale,
                y: baseline - position.y_offset as f32 * scale,
                advance,
            });
            *pen += advance;
        }
        if glyphs.is_empty() {
            return;
        }
        match runs.last_mut() {
            Some((last_face, existing)) if *last_face == face => existing.extend(glyphs),
            _ => runs.push((face, glyphs)),
        }
    }
}

impl TextSystem for ProductionTextSystem {
    fn measure(&mut self, text: &str, style: &TextStyle, max_width: Option<f32>) -> TextMetrics {
        self.shape(text, style, max_width).metrics
    }

    fn shape(&mut self, text: &str, style: &TextStyle, max_width: Option<f32>) -> ShapedText {
        if self.database.is_empty() {
            return self.fallback.shape(text, style, max_width);
        }

        let lines = linebreak::wrap(text, max_width, |range| {
            self.range_width(&text[range], style)
        });

        let mut collected: Vec<(usize, Vec<Glyph>)> = Vec::new();
        let mut width = 0.0_f32;
        let mut height = 0.0_f32;
        let mut first_ascent = None;
        for range in &lines {
            let layout = self.shape_line(&text[range.clone()], style, 0.0);
            let line_height = style
                .line_height
                .unwrap_or_else(|| (layout.ascent + layout.descent + layout.line_gap).max(style.size));
            let offset = height + layout.ascent;
            first_ascent.get_or_insert(layout.ascent);
            width = width.max(layout.width);
            for (face, glyphs) in layout.runs {
                let shifted = glyphs
                    .into_iter()
                    .map(|glyph| Glyph {
                        y: glyph.y + offset,
                        ..glyph
                    })
                    .collect();
                collected.push((face, shifted));
            }
            height += line_height;
        }

        let mut runs: Vec<GlyphRun> = Vec::new();
        for (face, glyphs) in collected {
            runs.push(GlyphRun {
                font: self.font_id(face),
                size: style.size,
                color: style.color,
                glyphs,
            });
        }
        let mut runs = runs.into_iter();
        let run = runs
            .next()
            .unwrap_or_else(|| GlyphRun::new(self.primary_font_id(style), style.size, style.color));
        let extra_runs: Vec<GlyphRun> = runs.collect();

        ShapedText {
            run,
            extra_runs,
            metrics: TextMetrics {
                size: Size::new(width, height),
                baseline: first_ascent.unwrap_or(style.size * 0.8),
            },
        }
    }
}

struct LineLayout {
    runs: Vec<(usize, Vec<Glyph>)>,
    width: f32,
    ascent: f32,
    descent: f32,
    line_gap: f32,
}

fn simple_advance(character: char, style: &TextStyle) -> f32 {
    let base = match character {
        '\t' => style.size * 2.4,
        ' ' => style.size * 0.6,
        _ if character.is_ascii() => style.size * 0.6,
        _ if character.is_whitespace() => style.size * 0.5,
        _ => style.size,
    };
    base + style.letter_spacing
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn system_font() -> Option<PathBuf> {
        for directory in crate::database::system_font_directories() {
            let Ok(entries) = std::fs::read_dir(&directory) else {
                continue;
            };
            let mut files: Vec<PathBuf> = entries
                .filter_map(|entry| entry.ok().map(|e| e.path()))
                .filter(|path| {
                    path.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "ttf" | "otf"))
                })
                .collect();
            files.sort();
            if let Some(file) = files.into_iter().next() {
                return Some(file);
            }
        }
        None
    }

    fn system_with_font() -> Option<ProductionTextSystem> {
        let file = system_font()?;
        let mut database = FontDatabase::new();
        if database.add_file(&file) == 0 {
            return None;
        }
        Some(ProductionTextSystem::with_database(database))
    }

    #[test]
    fn empty_database_falls_back_to_simple_text() {
        let mut system = ProductionTextSystem::with_database(FontDatabase::new());
        let style = TextStyle::new(10.0);
        let shaped = system.shape("abcdef", &style, None);
        assert_eq!(shaped.run.glyphs.len(), 6);
        assert_eq!(shaped.metrics.size.height, 12.0);
    }

    #[test]
    fn shapes_real_text_with_positive_metrics() {
        let Some(mut system) = system_with_font() else {
            return;
        };
        let style = TextStyle::new(16.0);
        let shaped = system.shape("Hello", &style, None);
        assert!(!shaped.run.glyphs.is_empty());
        assert!(shaped.metrics.size.width > 0.0);
        assert!(shaped.metrics.size.height > 0.0);
        assert!(shaped.metrics.baseline > 0.0);
        assert!(!system.registry().is_empty(), "the font is registered");
    }

    #[test]
    fn wraps_to_max_width() {
        let Some(mut system) = system_with_font() else {
            return;
        };
        let style = TextStyle::new(16.0);
        let text = "the quick brown fox jumps over the lazy dog";
        let wide = system.measure(text, &style, None);
        let narrow = system.measure(text, &style, Some(120.0));
        assert!(narrow.size.height > wide.size.height);
        assert!(narrow.size.width <= 120.0 + 1.0);
    }

    #[test]
    fn clusters_map_back_to_source_bytes() {
        let Some(mut system) = system_with_font() else {
            return;
        };
        let text = "ab cd";
        let shaped = system.shape(text, &TextStyle::new(16.0), None);
        for glyph in &shaped.run.glyphs {
            assert!(glyph.cluster < text.len());
        }
    }

    #[test]
    fn newlines_produce_multiple_lines() {
        let Some(mut system) = system_with_font() else {
            return;
        };
        let one = system.measure("one", &TextStyle::new(16.0), None);
        let two = system.measure("one\ntwo", &TextStyle::new(16.0), None);
        assert!((two.size.height - one.size.height * 2.0).abs() < 1.0);
    }
}
