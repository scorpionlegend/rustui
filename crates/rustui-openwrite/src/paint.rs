//! Paint bridge: OpenWrite display lists onto RustUI's [`Painter`].
//!
//! [`PaintBridge`] implements [`openwrite::RenderBackend`]. It maps OpenWrite
//! geometry (points) to RustUI logical pixels, forwards clips, converts text
//! runs to [`GlyphRun`]s and resolves media through optional hooks.
//!
//! ```
//! use rustui_openwrite::paint::{FontResolver, PaintBridge};
//! use rustui_openwrite::openwrite::{DisplayCommand, RenderBackend};
//! use rustui_openwrite::openwrite::Rect as OwRect;
//! use rustui_openwrite::openwrite::Color;
//! use rustui_openwrite::rustui::render::scene::Scene;
//!
//! struct NoFonts;
//! impl FontResolver for NoFonts {
//!     fn resolve(&mut self, _face: rustui_openwrite::openwrite::FontFaceId) -> Option<rustui_openwrite::rustui::render::command::FontId> {
//!         None
//!     }
//! }
//!
//! let mut scene = Scene::new();
//! let mut fonts = NoFonts;
//! let mut bridge = PaintBridge::new(&mut scene, &mut fonts).with_origin((10.0, 20.0).into());
//! bridge
//!     .draw(&DisplayCommand::FillRect {
//!         rect: OwRect { x: 1.0, y: 2.0, width: 3.0, height: 4.0 },
//!         color: Color::rgb(255, 0, 0),
//!     })
//!     .unwrap();
//! assert_eq!(scene.commands().len(), 1);
//! ```
//!
//! [`Painter`]: rustui_render::painter::Painter

use std::convert::Infallible;

use openwrite::{
    DisplayCommand, DisplayGlyph, DisplayText, FontFaceId, MediaRef, RenderBackend,
};

use crate::color;
use crate::rustui::core::geometry::{Point, Rect};
use crate::rustui::render::command::{FontId, Glyph, GlyphRun, ImageFit, ImageId};
use crate::rustui::render::painter::Painter;
use crate::{DIPS_PER_POINT, layout_rect};

/// Maps an OpenWrite font face to a RustUI [`FontId`].
///
/// A font bridge backed by `FontManager` implements this; tests can use an
/// empty map or a constant face.
pub trait FontResolver {
    /// The RustUI font for `face`, or `None` to skip the text.
    fn resolve(&mut self, face: FontFaceId) -> Option<FontId>;
}

impl FontResolver for std::collections::HashMap<FontFaceId, FontId> {
    fn resolve(&mut self, face: FontFaceId) -> Option<FontId> {
        self.get(&face).copied()
    }
}

/// A resolver with no fonts, which skips text drawing.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoFonts;

impl FontResolver for NoFonts {
    fn resolve(&mut self, _face: FontFaceId) -> Option<FontId> {
        None
    }
}

/// Resolves OpenWrite media references to registered RustUI images.
///
/// The default methods return `None`, so a bridge without a resolver draws
/// nothing for media.
pub trait MediaResolver {
    /// Resolves a background image source string.
    fn resolve_image(&mut self, source: &str) -> Option<ImageId> {
        let _ = source;
        None
    }

    /// Resolves an embedded media reference.
    fn resolve_media(&mut self, media: &MediaRef) -> Option<ImageId> {
        let _ = media;
        None
    }
}

/// Draws an OpenWrite display list through a RustUI [`Painter`].
pub struct PaintBridge<'a> {
    painter: &'a mut dyn Painter,
    fonts: &'a mut dyn FontResolver,
    media: Option<&'a mut dyn MediaResolver>,
    origin: Point,
    points_to_logical: f32,
}

impl<'a> PaintBridge<'a> {
    /// A bridge drawing at the origin with 96 DPI units.
    pub fn new(painter: &'a mut dyn Painter, fonts: &'a mut dyn FontResolver) -> Self {
        Self {
            painter,
            fonts,
            media: None,
            origin: Point::ZERO,
            points_to_logical: DIPS_PER_POINT,
        }
    }

    /// Offsets all drawing, typically to the editor's content rectangle.
    #[must_use]
    pub fn with_origin(mut self, origin: Point) -> Self {
        self.origin = origin;
        self
    }

    /// Sets the logical pixels per typographic point.
    #[must_use]
    pub fn with_units(mut self, points_to_logical: f32) -> Self {
        self.points_to_logical = points_to_logical;
        self
    }

    /// Supplies a media resolver.
    #[must_use]
    pub fn with_media(mut self, media: &'a mut dyn MediaResolver) -> Self {
        self.media = Some(media);
        self
    }

    fn map_rect(&self, rect: openwrite::layout::Rect) -> Rect {
        let mapped = layout_rect(rect, self.points_to_logical);
        Rect::new(
            mapped.x + self.origin.x,
            mapped.y + self.origin.y,
            mapped.width,
            mapped.height,
        )
    }
}

impl RenderBackend for PaintBridge<'_> {
    type Error = Infallible;

    fn draw(&mut self, command: &DisplayCommand) -> Result<(), Self::Error> {
        match command {
            DisplayCommand::FillRect { rect, color: fill } => {
                self.painter.fill_rect(self.map_rect(*rect), color(*fill));
            }
            DisplayCommand::DrawBorder {
                rect,
                width,
                color: line,
                ..
            } => {
                self.painter.stroke_rect(
                    self.map_rect(*rect),
                    width * self.points_to_logical,
                    color(*line),
                );
            }
            DisplayCommand::DrawBackgroundImage {
                rect,
                source,
                repeat,
                size,
                position,
            } => {
                let _ = (repeat, size, position);
                let resolved = self
                    .media
                    .as_mut()
                    .and_then(|media| media.resolve_image(source));
                if let Some(image) = resolved {
                    self.painter
                        .draw_image(self.map_rect(*rect), image, ImageFit::Cover, 1.0);
                }
            }
            DisplayCommand::DrawMedia { rect, media, .. } => {
                let resolved = self
                    .media
                    .as_mut()
                    .and_then(|resolver| resolver.resolve_media(media));
                if let Some(image) = resolved {
                    self.painter
                        .draw_image(self.map_rect(*rect), image, ImageFit::Contain, 1.0);
                }
            }
            DisplayCommand::DrawText(text) => {
                self.draw_text(text, "")?;
            }
            DisplayCommand::PushClip { rect } => {
                self.painter.push_clip(self.map_rect(*rect));
            }
            DisplayCommand::PopClip => self.painter.pop_clip(),
            _ => {}
        }
        Ok(())
    }

    fn draw_text(&mut self, text: &DisplayText, _source: &str) -> Result<(), Self::Error> {
        let Some(font) = self.fonts.resolve(text.font) else {
            return Ok(());
        };
        let run = glyph_run(
            font,
            text.size_pt,
            text.color,
            &text.glyphs,
            self.origin,
            self.points_to_logical,
        );
        if run.glyphs.is_empty() {
            return Ok(());
        }
        let decorations = decoration_rects(
            &run,
            text.underline,
            text.strikethrough,
            self.points_to_logical,
        );
        self.painter.draw_text(self.origin, &run);
        for rect in decorations {
            self.painter.fill_rect(rect, run.color);
        }
        Ok(())
    }
}

/// Builds a RustUI glyph run from an OpenWrite text run.
fn glyph_run(
    font: FontId,
    size_pt: f32,
    text_color: openwrite::Color,
    glyphs: &[DisplayGlyph],
    origin: Point,
    units: f32,
) -> GlyphRun {
    GlyphRun {
        font,
        size: size_pt * units,
        color: color(text_color),
        glyphs: glyphs
            .iter()
            .map(|glyph| Glyph {
                glyph_id: glyph.glyph_id,
                cluster: glyph.cluster,
                x: origin.x + glyph.x * units,
                y: origin.y + glyph.y * units,
                advance: glyph.advance * units,
            })
            .collect(),
    }
}

/// Underline and strikethrough rectangles for a run.
fn decoration_rects(run: &GlyphRun, underline: bool, strikethrough: bool, units: f32) -> Vec<Rect> {
    if run.glyphs.is_empty() || (!underline && !strikethrough) {
        return Vec::new();
    }
    let left = run
        .glyphs
        .iter()
        .map(|glyph| glyph.x)
        .fold(f32::INFINITY, f32::min);
    let right = run
        .glyphs
        .iter()
        .map(|glyph| glyph.x + glyph.advance)
        .fold(f32::NEG_INFINITY, f32::max);
    let baseline = run.glyphs.iter().map(|glyph| glyph.y).fold(0.0, f32::max);
    let width = (right - left).max(0.0);
    let thickness = (run.size * 0.06).max(1.0);
    let mut rects = Vec::new();
    if underline {
        rects.push(Rect::new(
            left,
            baseline + 1.0 * units,
            width,
            thickness,
        ));
    }
    if strikethrough {
        rects.push(Rect::new(
            left,
            baseline - run.size * 0.3,
            width,
            thickness,
        ));
    }
    rects
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rustui::core::color::Color;
    use crate::rustui::render::scene::{PaintCommand, Scene};
    use openwrite::layout::Rect as OwRect;

    fn fill_command(x: f32, y: f32) -> DisplayCommand {
        DisplayCommand::FillRect {
            rect: OwRect {
                x,
                y,
                width: 3.0,
                height: 4.0,
            },
            color: openwrite::Color::rgb(10, 20, 30),
        }
    }

    #[test]
    fn fill_rect_maps_units_and_origin() {
        let mut scene = Scene::new();
        let mut fonts = NoFonts;
        let mut bridge = PaintBridge::new(&mut scene, &mut fonts)
            .with_origin(Point::new(10.0, 20.0))
            .with_units(2.0);
        bridge.draw(&fill_command(1.0, 2.0)).unwrap();
        match &scene.commands()[0] {
            PaintCommand::FillRect { rect, color } => {
                assert_eq!(*rect, Rect::new(12.0, 24.0, 6.0, 8.0));
                assert_eq!(*color, Color::rgb(10, 20, 30));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn clips_are_forwarded() {
        let mut scene = Scene::new();
        let mut fonts = NoFonts;
        let mut bridge = PaintBridge::new(&mut scene, &mut fonts);
        bridge
            .draw(&DisplayCommand::PushClip {
                rect: OwRect {
                    x: 0.0,
                    y: 0.0,
                    width: 5.0,
                    height: 5.0,
                },
            })
            .unwrap();
        bridge.draw(&DisplayCommand::PopClip).unwrap();
        assert!(matches!(scene.commands()[0], PaintCommand::PushClip { .. }));
        assert_eq!(scene.commands()[1], PaintCommand::PopClip);
    }

    #[test]
    fn border_becomes_a_stroke() {
        let mut scene = Scene::new();
        let mut fonts = NoFonts;
        let mut bridge = PaintBridge::new(&mut scene, &mut fonts);
        bridge
            .draw(&DisplayCommand::DrawBorder {
                rect: OwRect {
                    x: 0.0,
                    y: 0.0,
                    width: 10.0,
                    height: 10.0,
                },
                width: 2.0,
                color: openwrite::Color::rgb(1, 2, 3),
                style: openwrite::BorderStyle::Solid,
            })
            .unwrap();
        match &scene.commands()[0] {
            PaintCommand::StrokeRect { width, color, .. } => {
                assert_eq!(*width, 2.0 * DIPS_PER_POINT);
                assert_eq!(*color, Color::rgb(1, 2, 3));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn renders_a_real_display_list() {
        use std::collections::HashMap;

        use openwrite::{
            CharacterFormat, Document, LayoutOptions, Paragraph, TextShaper,
        };

        let shaper = TextShaper::with_system_fonts();
        if shaper.fonts().is_empty() {
            return;
        }
        let mut document = Document::new();
        let mut paragraph = Paragraph::new();
        paragraph
            .push_text("hello", CharacterFormat::default())
            .unwrap();
        document.push_paragraph(paragraph).unwrap();
        let layout = document
            .layout(&shaper, &LayoutOptions::new(200.0))
            .unwrap();
        let display_list = layout.display_list();

        let mut faces = HashMap::new();
        for (index, face) in shaper.fonts().face_ids().into_iter().enumerate() {
            faces.insert(face, FontId::from_raw(index as u32));
        }
        let mut scene = Scene::new();
        let mut bridge = PaintBridge::new(&mut scene, &mut faces);
        openwrite::render(&display_list, &mut bridge).unwrap();
        assert!(
            scene
                .commands()
                .iter()
                .any(|command| matches!(command, PaintCommand::DrawText { .. })),
            "the display list contains text"
        );
    }

    #[test]
    fn glyphs_map_to_positions_and_advances() {
        let glyphs = [
            DisplayGlyph {
                glyph_id: 7,
                cluster: 0,
                x: 10.0,
                y: 20.0,
                advance: 5.0,
            },
            DisplayGlyph {
                glyph_id: 8,
                cluster: 1,
                x: 15.0,
                y: 20.0,
                advance: 5.0,
            },
        ];
        let run = glyph_run(
            FontId::from_raw(3),
            12.0,
            openwrite::Color::rgb(1, 2, 3),
            &glyphs,
            Point::new(100.0, 200.0),
            2.0,
        );
        assert_eq!(run.font, FontId::from_raw(3));
        assert_eq!(run.size, 24.0);
        assert_eq!(run.glyphs[0].glyph_id, 7);
        assert_eq!(run.glyphs[0].x, 120.0);
        assert_eq!(run.glyphs[0].y, 240.0);
        assert_eq!(run.glyphs[1].advance, 10.0);
        assert_eq!(run.glyphs[1].cluster, 1);
    }

}
