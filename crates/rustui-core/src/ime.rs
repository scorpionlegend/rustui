//! Input-method editor (IME) composition data.
//!
//! RustUI does not edit text itself. Platform IME events are forwarded to the
//! focused [`crate::text_input::TextInputClient`], which owns the preedit,
//! commit and cancellation semantics. A rich-text engine such as OpenWrite
//! keeps its preedit outside its document and commits atomically.

use std::ops::Range;

use crate::geometry::Rect;

/// The kind of text being edited, used by the platform IME.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TextInputKind {
    /// Single-line plain text.
    #[default]
    Text,
    /// Multi-line text.
    Multiline,
    /// Password field; the IME should normally be disabled.
    Password,
    /// Numeric input.
    Numeric,
    /// Decimal input.
    Decimal,
    /// Email address.
    Email,
    /// URL.
    Url,
    /// Search field.
    Search,
    /// Phone number.
    Phone,
}

/// Text around the cursor, with the current selection.
///
/// Offsets are UTF-8 byte offsets into [`SurroundingText::text`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurroundingText {
    /// The surrounding document text.
    pub text: String,
    /// The selected range within `text`.
    pub selection: Range<usize>,
}

impl SurroundingText {
    /// Creates surrounding text and clamps the selection to character
    /// boundaries.
    #[must_use]
    pub fn new(text: impl Into<String>, selection: Range<usize>) -> Self {
        let text = text.into();
        let start = floor_char_boundary(&text, selection.start.min(text.len()));
        let end = floor_char_boundary(&text, selection.end.min(text.len()));
        let selection = if start <= end { start..end } else { end..start };
        Self { text, selection }
    }
}

fn floor_char_boundary(text: &str, mut index: usize) -> usize {
    if index >= text.len() {
        return text.len();
    }
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

/// Everything the platform needs to place and configure the IME.
#[derive(Clone, Debug, PartialEq)]
pub struct ImeContext {
    /// Whether the IME should be enabled for the focused client.
    pub allowed: bool,
    /// Caret rectangle in window logical pixels.
    pub cursor_area: Rect,
    /// Text around the selection, if the client can provide it.
    pub surrounding_text: Option<SurroundingText>,
    /// The kind of input.
    pub kind: TextInputKind,
}

impl Default for ImeContext {
    fn default() -> Self {
        Self {
            allowed: false,
            cursor_area: Rect::ZERO,
            surrounding_text: None,
            kind: TextInputKind::Text,
        }
    }
}

impl ImeContext {
    /// A disabled context.
    #[must_use]
    pub fn disabled() -> Self {
        Self::default()
    }

    /// An enabled context with a caret area.
    #[must_use]
    pub fn enabled(cursor_area: Rect) -> Self {
        Self {
            allowed: true,
            cursor_area,
            ..Self::default()
        }
    }

    /// Attaches surrounding text.
    #[must_use]
    pub fn with_surrounding_text(mut self, text: SurroundingText) -> Self {
        self.surrounding_text = Some(text);
        self
    }

    /// Sets the input kind.
    #[must_use]
    pub fn with_kind(mut self, kind: TextInputKind) -> Self {
        self.kind = kind;
        self
    }
}

/// An IME event delivered to the focused text-input client.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImeEvent {
    /// The IME was enabled.
    Enabled,
    /// Updated preedit (marked) text.
    Preedit {
        /// The preedit text.
        text: String,
        /// The cursor or selection inside `text`, as byte offsets.
        cursor: Option<Range<usize>>,
    },
    /// The IME committed text to the document.
    Commit(String),
    /// The IME cancelled composition; the preedit must be discarded.
    Cancel,
    /// The IME was disabled.
    Disabled,
}

impl ImeEvent {
    /// A preedit event with the caret at the end.
    #[must_use]
    pub fn preedit(text: impl Into<String>) -> Self {
        Self::Preedit {
            text: text.into(),
            cursor: None,
        }
    }

    /// Sets the cursor range of a preedit event.
    #[must_use]
    pub fn with_cursor(mut self, cursor: Range<usize>) -> Self {
        if let Self::Preedit { cursor: slot, .. } = &mut self {
            *slot = Some(cursor);
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surrounding_text_clamps_to_char_boundaries() {
        let surrounding = SurroundingText::new("aé", 2..99);
        assert_eq!(surrounding.selection, 1..3);
        let reversed = {
            #[allow(clippy::reversed_empty_ranges)]
            let range = 2..1;
            SurroundingText::new("abc", range)
        };
        assert_eq!(reversed.selection, 1..2);
    }

    #[test]
    fn preedit_builder() {
        let event = ImeEvent::preedit("かな").with_cursor(0..3);
        assert_eq!(
            event,
            ImeEvent::Preedit {
                text: "かな".into(),
                cursor: Some(0..3)
            }
        );
    }

    #[test]
    fn enabled_context() {
        let context = ImeContext::enabled(Rect::new(1.0, 2.0, 3.0, 4.0))
            .with_kind(TextInputKind::Multiline)
            .with_surrounding_text(SurroundingText::new("hello", 1..2));
        assert!(context.allowed);
        assert_eq!(context.kind, TextInputKind::Multiline);
        assert_eq!(context.surrounding_text.unwrap().selection, 1..2);
    }
}
