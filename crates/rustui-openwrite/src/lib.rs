//! Adapter between RustUI and the [OpenWrite](https://crates.io/crates/openwrite)
//! rich-text engine.
//!
//! This is the only crate in the workspace that depends on OpenWrite. RustUI
//! Core and the built-in widgets stay independent of it: an application that
//! wants rich text opts into this crate, and OpenWrite keeps ownership of the
//! document model, layout, editing and undo history.
//!
//! The helpers here convert between the two worlds:
//!
//! ```
//! use rustui_openwrite::{document_from_text, text_style};
//! use rustui_openwrite::rustui::render::text::TextStyle;
//!
//! let document = document_from_text("Hello\nworld").unwrap();
//! assert_eq!(document.plain_text(), "Hello\nworld");
//!
//! let format = rustui_openwrite::openwrite::CharacterFormat::default()
//!     .with_bold(true)
//!     .with_font_size_pt(12.0);
//! let style = text_style(&format, TextStyle::default());
//! assert_eq!(style.weight, 700);
//! assert_eq!(style.size, 16.0);
//! ```

#![forbid(unsafe_code)]

pub mod editor;
pub mod fonts;
pub mod paint;

pub use editor::OpenWriteEditor;
pub use fonts::FontBridge;
pub use paint::{FontResolver, MediaResolver, NoFonts, PaintBridge};

pub use openwrite;
pub use rustui;

use rustui::core::color::Color;
use rustui::render::text::TextStyle;

/// Logical pixels per typographic point at the 96 DPI baseline.
pub const DIPS_PER_POINT: f32 = 4.0 / 3.0;

/// Builds a document with one paragraph per line of `text`.
///
/// ```
/// use rustui_openwrite::document_from_text;
/// let document = document_from_text("a\nb").unwrap();
/// assert_eq!(document.block_count(), 2);
/// ```
pub fn document_from_text(text: &str) -> openwrite::Result<openwrite::Document> {
    let mut document = openwrite::Document::new();
    for line in text.split('\n') {
        let mut paragraph = openwrite::Paragraph::new();
        paragraph.push_text(line, openwrite::CharacterFormat::default())?;
        document.push_paragraph(paragraph)?;
    }
    Ok(document)
}

/// Converts an OpenWrite color to a RustUI color.
#[must_use]
pub fn color(color: openwrite::Color) -> Color {
    Color::rgba(color.red, color.green, color.blue, color.alpha)
}

/// Converts an OpenWrite layout rectangle to logical pixels.
#[must_use]
pub fn layout_rect(rect: openwrite::Rect, points_to_logical: f32) -> rustui::core::geometry::Rect {
    rustui::core::geometry::Rect::new(
        rect.x * points_to_logical,
        rect.y * points_to_logical,
        rect.width * points_to_logical,
        rect.height * points_to_logical,
    )
}

/// Applies OpenWrite character formatting on top of `base`.
///
/// Font sizes convert from typographic points to logical pixels; bold maps to
/// weight 700 and normal text to 400.
#[must_use]
pub fn text_style(format: &openwrite::CharacterFormat, mut base: TextStyle) -> TextStyle {
    if let Some(size) = format.font_size_pt {
        base.size = size * DIPS_PER_POINT;
    }
    if let Some(fill) = format.color {
        base.color = color(fill);
    }
    if let Some(family) = &format.font_family {
        base.family = Some(family.clone());
    }
    base.weight = if format.bold { 700 } else { 400 };
    base.italic = format.italic;
    base
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_round_trips_through_a_document() {
        let document = document_from_text("first\nsecond").expect("document");
        assert_eq!(document.plain_text(), "first\nsecond");
        assert_eq!(document.block_count(), 2);
    }

    #[test]
    fn empty_text_is_one_empty_paragraph() {
        let document = document_from_text("").expect("document");
        assert_eq!(document.plain_text(), "");
        assert_eq!(document.block_count(), 1);
    }

    #[test]
    fn character_format_converts_to_a_text_style() {
        let format = openwrite::CharacterFormat::default()
            .with_bold(true)
            .with_italic(true)
            .with_font_size_pt(9.0)
            .with_font_family("Georgia")
            .with_color(openwrite::Color::rgb(10, 20, 30));
        let style = text_style(&format, TextStyle::new(14.0));
        assert_eq!(style.weight, 700);
        assert!(style.italic);
        assert_eq!(style.size, 12.0);
        assert_eq!(style.family.as_deref(), Some("Georgia"));
        assert_eq!(style.color, Color::rgb(10, 20, 30));
    }

    #[test]
    fn normal_text_maps_to_weight_400() {
        let style = text_style(&openwrite::CharacterFormat::default(), TextStyle::new(14.0));
        assert_eq!(style.weight, 400);
        assert!(!style.italic);
        assert_eq!(style.size, 14.0, "no size keeps the base size");
    }

    #[test]
    fn colors_keep_alpha() {
        let rgba = openwrite::Color::rgba(1, 2, 3, 4);
        assert_eq!(color(rgba), Color::rgba(1, 2, 3, 4));
    }
}

