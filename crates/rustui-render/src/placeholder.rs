//! Placeholders for media that is not available yet.
//!
//! A placeholder is drawn with ordinary painter commands, so it works with
//! every backend and needs no decoded image.
//!
//! ```
//! use rustui_core::geometry::Rect;
//! use rustui_render::placeholder::{MediaKind, PlaceholderStyle, paint_placeholder};
//! use rustui_render::scene::Scene;
//!
//! let mut scene = Scene::new();
//! paint_placeholder(
//!     &mut scene,
//!     Rect::new(0.0, 0.0, 120.0, 80.0),
//!     MediaKind::Image,
//!     PlaceholderStyle::default(),
//! );
//! assert!(!scene.is_empty());
//! ```

use rustui_core::color::Color;
use rustui_core::geometry::{Point, Rect};
use crate::command::Path;
use crate::painter::Painter;

/// The kind of media a placeholder stands in for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MediaKind {
    /// A still image.
    #[default]
    Image,
    /// Audio playback.
    Audio,
    /// Video playback.
    Video,
}

/// Colors and line width for [`paint_placeholder`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaceholderStyle {
    /// Filled background.
    pub background: Color,
    /// Outline color.
    pub border: Color,
    /// Icon color.
    pub icon: Color,
    /// Outline width in logical pixels.
    pub border_width: f32,
}

impl Default for PlaceholderStyle {
    fn default() -> Self {
        Self {
            background: Color::rgba(107, 114, 128, 26),
            border: Color::rgba(107, 114, 128, 102),
            icon: Color::rgba(107, 114, 128, 204),
            border_width: 1.0,
        }
    }
}

impl PlaceholderStyle {
    /// Uses `background` and derives a border and icon from it.
    #[must_use]
    pub fn from_background(background: Color) -> Self {
        Self {
            background,
            border: Color::rgba(107, 114, 128, 102),
            icon: Color::rgba(107, 114, 128, 204),
            border_width: 1.0,
        }
    }
}

/// Paints a media placeholder filling `rect`.
///
/// The background is filled, the outline stroked and a simple icon drawn for
/// `kind`. Degenerate rectangles paint nothing.
pub fn paint_placeholder(
    painter: &mut dyn Painter,
    rect: Rect,
    kind: MediaKind,
    style: PlaceholderStyle,
) {
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return;
    }
    painter.fill_rect(rect, style.background);
    if style.border_width > 0.0 {
        painter.stroke_rect(rect, style.border_width, style.border);
    }

    let side = (rect.width.min(rect.height) * 0.4).clamp(8.0, 48.0);
    let icon = Rect::new(
        rect.x + (rect.width - side) / 2.0,
        rect.y + (rect.height - side) / 2.0,
        side,
        side,
    );
    match kind {
        MediaKind::Image => paint_image_icon(painter, icon, style.icon),
        MediaKind::Audio => paint_audio_icon(painter, icon, style.icon),
        MediaKind::Video => paint_video_icon(painter, icon, style.icon),
    }
}

fn paint_image_icon(painter: &mut dyn Painter, rect: Rect, color: Color) {
    painter.stroke_rect(rect, 1.5, color);
    // Sun.
    let sun = rect.width * 0.16;
    painter.fill_rect(
        Rect::new(rect.x + rect.width * 0.2, rect.y + rect.height * 0.18, sun, sun),
        color,
    );
    // Mountains.
    let base = rect.bottom() - rect.height * 0.18;
    fill_polygon(
        painter,
        &[
            (rect.x + rect.width * 0.12, base),
            (rect.x + rect.width * 0.42, rect.y + rect.height * 0.42),
            (rect.x + rect.width * 0.62, base),
        ],
        color,
    );
    fill_polygon(
        painter,
        &[
            (rect.x + rect.width * 0.5, base),
            (rect.x + rect.width * 0.72, rect.y + rect.height * 0.55),
            (rect.x + rect.width * 0.9, base),
        ],
        color,
    );
}

fn paint_video_icon(painter: &mut dyn Painter, rect: Rect, color: Color) {
    painter.stroke_rect(rect, 1.5, color);
    fill_polygon(
        painter,
        &[
            (rect.x + rect.width * 0.38, rect.y + rect.height * 0.25),
            (rect.x + rect.width * 0.38, rect.y + rect.height * 0.75),
            (rect.x + rect.width * 0.75, rect.y + rect.height * 0.5),
        ],
        color,
    );
}

fn paint_audio_icon(painter: &mut dyn Painter, rect: Rect, color: Color) {
    // Speaker cone.
    fill_polygon(
        painter,
        &[
            (rect.x + rect.width * 0.1, rect.y + rect.height * 0.38),
            (rect.x + rect.width * 0.3, rect.y + rect.height * 0.38),
            (rect.x + rect.width * 0.5, rect.y + rect.height * 0.18),
            (rect.x + rect.width * 0.5, rect.y + rect.height * 0.82),
            (rect.x + rect.width * 0.3, rect.y + rect.height * 0.62),
            (rect.x + rect.width * 0.1, rect.y + rect.height * 0.62),
        ],
        color,
    );
    // Sound waves as short vertical bars.
    for (index, height) in [0.3_f32, 0.55, 0.8].into_iter().enumerate() {
        let x = rect.x + rect.width * (0.6 + index as f32 * 0.12);
        painter.fill_rect(
            Rect::new(
                x,
                rect.y + rect.height * (0.5 - height / 2.0),
                1.5,
                rect.height * height,
            ),
            color,
        );
    }
}

fn fill_polygon(painter: &mut dyn Painter, points: &[(f32, f32)], color: Color) {
    let Some((first, rest)) = points.split_first() else {
        return;
    };
    let mut path = Path::new().move_to(Point::new(first.0, first.1));
    for (x, y) in rest {
        path = path.line_to(Point::new(*x, *y));
    }
    painter.fill_path(&path.close(), color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{PaintCommand, Scene};

    #[test]
    fn placeholder_paints_background_border_and_icon() {
        let mut scene = Scene::new();
        paint_placeholder(
            &mut scene,
            Rect::new(0.0, 0.0, 100.0, 60.0),
            MediaKind::Image,
            PlaceholderStyle::default(),
        );
        assert!(matches!(scene.commands()[0], PaintCommand::FillRect { .. }));
        assert!(matches!(
            scene.commands()[1],
            PaintCommand::StrokeRect { .. }
        ));
        assert!(
            scene
                .commands()
                .iter()
                .any(|command| matches!(command, PaintCommand::FillPath { .. }))
        );
    }

    #[test]
    fn every_kind_paints_something() {
        for kind in [MediaKind::Image, MediaKind::Audio, MediaKind::Video] {
            let mut scene = Scene::new();
            paint_placeholder(
                &mut scene,
                Rect::new(5.0, 5.0, 40.0, 40.0),
                kind,
                PlaceholderStyle::default(),
            );
            assert!(!scene.is_empty(), "{kind:?} should paint");
        }
    }

    #[test]
    fn empty_rect_paints_nothing() {
        let mut scene = Scene::new();
        paint_placeholder(
            &mut scene,
            Rect::new(0.0, 0.0, 0.0, 10.0),
            MediaKind::Video,
            PlaceholderStyle::default(),
        );
        assert!(scene.is_empty());
    }
}
