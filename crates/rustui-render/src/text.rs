//! Text styling, measurement and shaping contracts.
//!
//! RustUI's built-in widgets use [`TextSystem`]. Advanced editors are not
//! required to: a rich-text engine can shape its own text and emit
//! [`crate::command::GlyphRun`]s directly.

use rustui_core::color::Color;
use rustui_core::geometry::Size;

use crate::command::{FontId, Glyph, GlyphRun};

/// Visual style of a text run.
#[derive(Clone, Debug, PartialEq)]
pub struct TextStyle {
    /// Font family name; `None` means the platform default.
    pub family: Option<String>,
    /// Font size in logical pixels.
    pub size: f32,
    /// Font weight (100-900).
    pub weight: u16,
    /// Whether the font is italic.
    pub italic: bool,
    /// Text color.
    pub color: Color,
    /// Explicit line height in logical pixels; `None` derives it from size.
    pub line_height: Option<f32>,
    /// Extra spacing after each character.
    pub letter_spacing: f32,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            family: None,
            size: 14.0,
            weight: 400,
            italic: false,
            color: Color::BLACK,
            line_height: None,
            letter_spacing: 0.0,
        }
    }
}

impl TextStyle {
    /// A style at `size` with default family, weight and color.
    #[must_use]
    pub fn new(size: f32) -> Self {
        Self {
            size,
            ..Self::default()
        }
    }

    /// Sets the color.
    #[must_use]
    pub fn with_color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets the family.
    #[must_use]
    pub fn with_family(mut self, family: impl Into<String>) -> Self {
        self.family = Some(family.into());
        self
    }

    /// Sets the weight.
    #[must_use]
    pub fn with_weight(mut self, weight: u16) -> Self {
        self.weight = weight;
        self
    }

    /// Sets italics.
    #[must_use]
    pub fn with_italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    /// Sets an explicit line height.
    #[must_use]
    pub fn with_line_height(mut self, line_height: f32) -> Self {
        self.line_height = Some(line_height);
        self
    }

    /// Sets letter spacing.
    #[must_use]
    pub fn with_letter_spacing(mut self, letter_spacing: f32) -> Self {
        self.letter_spacing = letter_spacing;
        self
    }

    /// The effective line height.
    #[must_use]
    pub fn line_height(&self) -> f32 {
        self.line_height.unwrap_or(self.size * 1.2)
    }
}

/// Measured extent of text.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextMetrics {
    /// Bounding size.
    pub size: Size,
    /// Distance from the top of the box to the first baseline.
    pub baseline: f32,
}

/// Shaped text plus its metrics.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapedText {
    /// Positioned glyphs from the primary font.
    pub run: GlyphRun,
    /// Additional runs from fallback fonts, in visual order after `run`.
    ///
    /// A line that mixes scripts can need several fonts; each run carries its
    /// own [`FontId`] and glyphs positioned in the same coordinate space.
    pub extra_runs: Vec<GlyphRun>,
    /// Measured extent.
    pub metrics: TextMetrics,
}

impl ShapedText {
    /// Every run in visual order: the primary run, then fallback runs.
    pub fn runs(&self) -> impl Iterator<Item = &GlyphRun> {
        std::iter::once(&self.run).chain(self.extra_runs.iter())
    }
}

/// Measures and shapes text for RustUI's built-in widgets.
///
/// Implementations are supplied by the application or platform. A production
/// implementation would use a shaping engine (for example rustybuzz) and a
/// font database; [`SimpleTextSystem`] is a deterministic fallback for tests
/// and headless examples.
pub trait TextSystem {
    /// Measures `text`, wrapping at `max_width` when supplied.
    fn measure(&mut self, text: &str, style: &TextStyle, max_width: Option<f32>) -> TextMetrics;

    /// Shapes `text`, wrapping at `max_width` when supplied.
    fn shape(&mut self, text: &str, style: &TextStyle, max_width: Option<f32>) -> ShapedText;
}

/// A deterministic monospace-ish text system.
///
/// This is intentionally simple: it advances ASCII characters by
/// `0.6 * font size`, other characters by the font size, and breaks lines at
/// character boundaries. It exists so the framework can run and be tested
/// without loading fonts. It is not a substitute for real shaping.
#[derive(Clone, Debug)]
pub struct SimpleTextSystem {
    /// Font resource reported in shaped runs.
    pub font: FontId,
}

impl Default for SimpleTextSystem {
    fn default() -> Self {
        Self {
            font: FontId::from_raw(0),
        }
    }
}

impl SimpleTextSystem {
    /// Creates a text system that reports `font`.
    #[must_use]
    pub fn new(font: FontId) -> Self {
        Self { font }
    }
}

#[derive(Clone, Debug)]
struct SimpleLine {
    glyphs: Vec<Glyph>,
    width: f32,
}

fn char_advance(character: char, style: &TextStyle) -> f32 {
    let base = match character {
        '\t' => style.size * 2.4,
        ' ' => style.size * 0.6,
        _ if character.is_ascii() => style.size * 0.6,
        _ if character.is_whitespace() => style.size * 0.5,
        _ => style.size,
    };
    base + style.letter_spacing
}

fn layout_simple(text: &str, style: &TextStyle, max_width: Option<f32>) -> Vec<SimpleLine> {
    let mut lines = vec![SimpleLine {
        glyphs: Vec::new(),
        width: 0.0,
    }];
    let mut pen_x = 0.0;

    for (cluster, character) in text.char_indices() {
        match character {
            '\n' => {
                lines.push(SimpleLine {
                    glyphs: Vec::new(),
                    width: 0.0,
                });
                pen_x = 0.0;
                continue;
            }
            '\r' => continue,
            _ => {}
        }

        let advance = char_advance(character, style);
        if let Some(max_width) = max_width
            && pen_x > 0.0
            && pen_x + advance > max_width
        {
            lines.push(SimpleLine {
                glyphs: Vec::new(),
                width: 0.0,
            });
            pen_x = 0.0;
        }

        let line = lines.last_mut().expect("at least one line");
        if !character.is_control() {
            line.glyphs.push(Glyph {
                glyph_id: character as u32,
                cluster,
                x: pen_x,
                y: 0.0,
                advance,
            });
        }
        pen_x += advance;
        line.width = pen_x;
    }

    lines
}

impl TextSystem for SimpleTextSystem {
    fn measure(&mut self, text: &str, style: &TextStyle, max_width: Option<f32>) -> TextMetrics {
        let lines = layout_simple(text, style, max_width);
        let width = lines.iter().map(|line| line.width).fold(0.0_f32, f32::max);
        let line_height = style.line_height();
        TextMetrics {
            size: Size::new(width, line_height * lines.len() as f32),
            baseline: style.size * 0.8,
        }
    }

    fn shape(&mut self, text: &str, style: &TextStyle, max_width: Option<f32>) -> ShapedText {
        let lines = layout_simple(text, style, max_width);
        let line_height = style.line_height();
        let ascent = style.size * 0.8;
        let mut glyphs = Vec::new();
        for (line_index, line) in lines.iter().enumerate() {
            let baseline = ascent + line_index as f32 * line_height;
            for glyph in &line.glyphs {
                glyphs.push(Glyph {
                    y: baseline,
                    ..*glyph
                });
            }
        }
        let width = lines.iter().map(|line| line.width).fold(0.0_f32, f32::max);
        let metrics = TextMetrics {
            size: Size::new(width, line_height * lines.len() as f32),
            baseline: ascent,
        };
        ShapedText {
            run: GlyphRun {
                font: self.font,
                size: style.size,
                color: style.color,
                glyphs,
            },
            extra_runs: Vec::new(),
            metrics,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_at_max_width() {
        let mut system = SimpleTextSystem::default();
        let style = TextStyle::new(10.0);
        let unwrapped = system.measure("abcdef", &style, None);
        assert!((unwrapped.size.width - 36.0).abs() < 0.01);
        assert_eq!(unwrapped.size.height, 12.0);

        let wrapped = system.measure("abcdef", &style, Some(20.0));
        assert!(wrapped.size.height > unwrapped.size.height);
        assert!(wrapped.size.width <= 20.0);
    }

    #[test]
    fn shapes_by_line() {
        let mut system = SimpleTextSystem::default();
        let style = TextStyle::new(10.0);
        let shaped = system.shape("ab\ncd", &style, None);
        assert_eq!(shaped.run.glyphs.len(), 4);
        assert_eq!(shaped.run.glyphs[0].y, 8.0);
        assert_eq!(shaped.run.glyphs[2].y, 20.0);
        assert_eq!(shaped.metrics.size.height, 24.0);
    }

    #[test]
    fn explicit_line_height_is_used() {
        let style = TextStyle::new(10.0).with_line_height(30.0);
        assert_eq!(style.line_height(), 30.0);
    }
}
