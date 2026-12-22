//! IME bridge: RustUI [`ImeEvent`]s to OpenWrite compositions.
//!
//! OpenWrite keeps preedit text in a [`Composition`] outside the document and
//! commits it atomically. [`ImeBridge`] maps the platform lifecycle onto that
//! model and reports the caret area plus surrounding text back to the platform.
//!
//! ```
//! use rustui_openwrite::ime::ImeBridge;
//! use rustui_openwrite::openwrite::{Document, Editor};
//! use rustui_openwrite::rustui::core::ime::ImeEvent;
//!
//! let mut editor = Editor::new(Document::new());
//! ImeBridge::event(&mut editor, ImeEvent::preedit("かな"));
//! assert_eq!(editor.document().plain_text(), "", "preedit is not in the document");
//! ImeBridge::event(&mut editor, ImeEvent::Commit("仮名".into()));
//! assert_eq!(editor.document().plain_text(), "仮名");
//! ```

use openwrite::{Document, Editor, Selection};

use crate::rustui::core::geometry::Rect;
use crate::rustui::core::ime::{ImeContext, ImeEvent, SurroundingText, TextInputKind};
use crate::rustui::core::text_input::InputResult;

/// Maps IME events onto an OpenWrite editor.
#[derive(Clone, Copy, Debug, Default)]
pub struct ImeBridge;

impl ImeBridge {
    /// Handles an IME event, updating the editor's composition.
    pub fn event(editor: &mut Editor, event: ImeEvent) -> InputResult {
        match event {
            ImeEvent::Preedit { text, cursor } => {
                Self::preedit(editor, &text, cursor.map(|range| range.start))
            }
            ImeEvent::Commit(text) => Self::commit(editor, &text),
            ImeEvent::Cancel => Self::cancel(editor),
            ImeEvent::Enabled | ImeEvent::Disabled => InputResult::IGNORED,
            _ => InputResult::IGNORED,
        }
    }

    /// Starts or updates the preedit text.
    ///
    /// The first preedit starts a composition over the current selection; later
    /// ones replace the composition text. `cursor` is a byte offset into
    /// `text`.
    pub fn preedit(editor: &mut Editor, text: &str, cursor: Option<usize>) -> InputResult {
        if !editor.is_composing() {
            let selection = editor.selection();
            if editor.start_composition(selection).is_err() {
                return InputResult::IGNORED;
            }
        }
        if editor.set_composition_text(text, cursor).is_ok() {
            InputResult::IME_UPDATED
        } else {
            InputResult::IGNORED
        }
    }

    /// Commits the composition, replacing it with `text` when non-empty.
    ///
    /// Without an active composition the text is inserted directly.
    pub fn commit(editor: &mut Editor, text: &str) -> InputResult {
        if editor.is_composing() {
            if !text.is_empty() {
                let _ = editor.set_composition_text(text, None);
            }
            let _ = editor.commit_composition();
            InputResult::IME_UPDATED
        } else if !text.is_empty() {
            match editor.type_plain_text(text) {
                Ok(_) => InputResult::IME_UPDATED,
                Err(_) => InputResult::IGNORED,
            }
        } else {
            InputResult::IGNORED
        }
    }

    /// Discards the composition.
    pub fn cancel(editor: &mut Editor) -> InputResult {
        if editor.is_composing() {
            let _ = editor.cancel_composition();
            InputResult::IME_UPDATED
        } else {
            InputResult::IGNORED
        }
    }

    /// Text around the selection, with the selection as byte offsets.
    #[must_use]
    pub fn surrounding_text(document: &Document, selection: Selection) -> SurroundingText {
        let range = document.offset_of(selection.start())..document.offset_of(selection.end());
        SurroundingText::new(document.plain_text(), range)
    }

    /// A full IME context for the platform.
    #[must_use]
    pub fn context(
        document: &Document,
        selection: Selection,
        caret: Rect,
        kind: TextInputKind,
    ) -> ImeContext {
        ImeContext::enabled(caret)
            .with_kind(kind)
            .with_surrounding_text(Self::surrounding_text(document, selection))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_from_text;
    use openwrite::Position;

    fn editor(text: &str) -> Editor {
        let document = document_from_text(text).expect("document");
        let mut editor = Editor::new(document);
        let end = Position::end_of(editor.document());
        editor.set_selection(Selection::caret(end));
        editor
    }

    #[test]
    fn preedit_starts_a_composition_without_touching_the_document() {
        let mut editor = editor("abc");
        let result = ImeBridge::preedit(&mut editor, "かな", None);
        assert!(result.handled);
        assert!(editor.is_composing());
        assert_eq!(editor.document().plain_text(), "abc");
        assert_eq!(
            editor.composition().expect("composition").text(),
            "かな"
        );
    }

    #[test]
    fn preedit_updates_replace_the_text() {
        let mut editor = editor("");
        ImeBridge::preedit(&mut editor, "か", None);
        ImeBridge::preedit(&mut editor, "かな", Some(3));
        let composition = editor.composition().expect("composition");
        assert_eq!(composition.text(), "かな");
        assert_eq!(composition.cursor(), Some(3));
    }

    #[test]
    fn commit_inserts_the_composition_text() {
        let mut editor = editor("ab");
        ImeBridge::preedit(&mut editor, "かな", None);
        let result = ImeBridge::commit(&mut editor, "仮名");
        assert!(result.handled);
        assert!(!editor.is_composing());
        assert_eq!(editor.document().plain_text(), "ab仮名");
    }

    #[test]
    fn cancel_discards_the_preedit() {
        let mut editor = editor("ab");
        ImeBridge::preedit(&mut editor, "かな", None);
        let result = ImeBridge::cancel(&mut editor);
        assert!(result.handled);
        assert!(!editor.is_composing());
        assert_eq!(editor.document().plain_text(), "ab");
    }

    #[test]
    fn commit_without_preedit_inserts_directly() {
        let mut editor = editor("");
        let result = ImeBridge::commit(&mut editor, "text");
        assert!(result.handled);
        assert_eq!(editor.document().plain_text(), "text");
        assert_eq!(ImeBridge::commit(&mut editor, ""), InputResult::IGNORED);
    }

    #[test]
    fn cancel_without_preedit_is_ignored() {
        let mut editor = editor("ab");
        assert_eq!(ImeBridge::cancel(&mut editor), InputResult::IGNORED);
        assert_eq!(ImeBridge::event(&mut editor, ImeEvent::Enabled), InputResult::IGNORED);
        assert_eq!(ImeBridge::event(&mut editor, ImeEvent::Disabled), InputResult::IGNORED);
    }

    #[test]
    fn composition_preview_is_available() {
        let mut editor = editor("ab");
        ImeBridge::preedit(&mut editor, "cd", None);
        let preview = editor.composed_document().expect("preview").expect("some");
        assert_eq!(preview.plain_text(), "abcd");
        assert_eq!(editor.document().plain_text(), "ab", "base unchanged");
    }

    #[test]
    fn surrounding_text_spans_paragraphs() {
        let document = document_from_text("ab\ncd").expect("document");
        let position = Position::new(1, 1);
        let surrounding = ImeBridge::surrounding_text(&document, Selection::caret(position));
        assert_eq!(surrounding.text, "ab\ncd");
        assert_eq!(surrounding.selection, 4..4);
    }

    #[test]
    fn surrounding_text_reports_a_selection() {
        let document = document_from_text("hello").expect("document");
        let selection = Selection::new(Position::new(0, 1), Position::new(0, 4));
        let surrounding = ImeBridge::surrounding_text(&document, selection);
        assert_eq!(surrounding.selection, 1..4);
    }

    #[test]
    fn context_reports_caret_kind_and_text() {
        let document = document_from_text("hi").expect("document");
        let caret = Rect::new(1.0, 2.0, 1.0, 16.0);
        let context = ImeBridge::context(
            &document,
            Selection::caret(Position::new(0, 2)),
            caret,
            TextInputKind::Multiline,
        );
        assert!(context.allowed);
        assert_eq!(context.cursor_area, caret);
        assert_eq!(context.kind, TextInputKind::Multiline);
        assert_eq!(
            context.surrounding_text.expect("text").selection,
            2..2
        );
    }
}
