//! A RustUI widget hosting an OpenWrite editor.
//!
//! [`OpenWriteEditor`] owns the OpenWrite [`Editor`](openwrite::Editor) - its
//! document, selection, history and IME composition - and exposes it to RustUI
//! as an ordinary [`Widget`] and [`TextInputClient`]. RustUI only sees a
//! rectangle, paint commands and input results; the document never leaves the
//! adapter.
//!
//! ```
//! use rustui_openwrite::OpenWriteEditor;
//! use rustui_openwrite::rustui::core::text_input::TextInputClient;
//!
//! let mut editor = OpenWriteEditor::from_text("Hello").unwrap();
//! let result = editor.text_event(", world");
//! assert!(result.handled);
//! assert_eq!(editor.text(), "Hello, world");
//! ```

use openwrite::{Editor, Movement, Selection, TextShaper};

use crate::rustui::core::accessibility::{AccessAction, AccessNode, Role};
use crate::rustui::core::event::{Event, EventResult};
use crate::rustui::core::geometry::{Constraints, Edges, Point, Rect, Size};
use crate::rustui::core::ime::{ImeContext, ImeEvent, SurroundingText, TextInputKind};
use crate::rustui::core::keyboard::{Key, KeyEvent, NamedKey};
use crate::rustui::core::text_input::{InputResult, TextInputClient};
use crate::rustui::render::command::Path;
use crate::rustui::render::text::TextStyle;
use crate::rustui::widgets::{
    EventCtx, MeasureCtx, PaintCtx, Widget, WidgetNode,
};

use crate::{DIPS_PER_POINT, document_from_text};

/// A multi-line rich-text editor backed by OpenWrite.
///
/// The widget handles keyboard, text and IME input itself and reports its caret
/// to the platform for candidate-window placement. OpenWrite keeps ownership of
/// the document model, layout, editing commands and undo history.
pub struct OpenWriteEditor {
    editor: Editor,
    shaper: TextShaper,
    focused: bool,
    caret_visible: bool,
    caret_rect: Rect,
    padding: Edges,
}

impl Default for OpenWriteEditor {
    fn default() -> Self {
        Self::empty()
    }
}

impl OpenWriteEditor {
    /// An editor over `document`.
    #[must_use]
    pub fn new(document: openwrite::Document) -> Self {
        Self {
            editor: Editor::new(document),
            shaper: TextShaper::with_system_fonts(),
            focused: false,
            caret_visible: true,
            caret_rect: Rect::ZERO,
            padding: Edges::all(8.0),
        }
    }

    /// An editor over plain text, one paragraph per line.
    ///
    /// # Errors
    ///
    /// Returns [`openwrite::Error`] if the text cannot form a document.
    pub fn from_text(text: &str) -> openwrite::Result<Self> {
        let mut editor = Self::new(document_from_text(text)?);
        let end = openwrite::Position::end_of(editor.editor.document());
        editor.editor.set_selection(Selection::caret(end));
        Ok(editor)
    }

    /// An editor over an empty document.
    #[must_use]
    pub fn empty() -> Self {
        Self::new(openwrite::Document::new())
    }

    /// Sets inner padding.
    #[must_use]
    pub fn with_padding(mut self, padding: Edges) -> Self {
        self.padding = padding;
        self
    }

    /// The OpenWrite editor state.
    #[must_use]
    pub fn editor(&self) -> &Editor {
        &self.editor
    }

    /// The OpenWrite editor state, mutably.
    pub fn editor_mut(&mut self) -> &mut Editor {
        &mut self.editor
    }

    /// The document as plain text.
    #[must_use]
    pub fn text(&self) -> String {
        self.editor.document().plain_text()
    }

    /// The current selection.
    #[must_use]
    pub fn selection(&self) -> Selection {
        self.editor.selection()
    }

    /// The caret rectangle from the last paint, in window coordinates.
    #[must_use]
    pub fn caret_rect(&self) -> Rect {
        self.caret_rect
    }

    /// The text to display, including an IME composition preview.
    fn display_text(&self) -> String {
        match self.editor.composed_document() {
            Ok(Some(document)) => document.plain_text(),
            _ => self.editor.document().plain_text(),
        }
    }

    fn apply_movement(&mut self, movement: Movement, extend: bool) -> InputResult {
        let moved = if extend {
            self.editor.extend_selection(movement)
        } else {
            self.editor.move_caret(movement)
        };
        match moved {
            Ok(_) => InputResult::IME_UPDATED,
            Err(_) => InputResult::IGNORED,
        }
    }
}

impl TextInputClient for OpenWriteEditor {
    fn ime_context(&self) -> ImeContext {
        let document = self.editor.document();
        let selection = self.editor.selection();
        let range = document.offset_of(selection.start())..document.offset_of(selection.end());
        ImeContext::enabled(self.caret_rect)
            .with_kind(TextInputKind::Multiline)
            .with_surrounding_text(SurroundingText::new(document.plain_text(), range))
    }

    fn ime_event(&mut self, event: ImeEvent) -> InputResult {
        match event {
            ImeEvent::Preedit { text, cursor } => {
                if !self.editor.is_composing() {
                    let selection = self.editor.selection();
                    if self.editor.start_composition(selection).is_err() {
                        return InputResult::IGNORED;
                    }
                }
                let cursor = cursor.map(|range| range.start);
                if self.editor.set_composition_text(&text, cursor).is_ok() {
                    InputResult::IME_UPDATED
                } else {
                    InputResult::IGNORED
                }
            }
            ImeEvent::Commit(text) => {
                if self.editor.is_composing() {
                    if !text.is_empty() {
                        let _ = self.editor.set_composition_text(&text, None);
                    }
                    let _ = self.editor.commit_composition();
                } else if !text.is_empty() {
                    let _ = self.editor.type_plain_text(&text);
                }
                InputResult::IME_UPDATED
            }
            ImeEvent::Cancel => {
                if self.editor.is_composing() {
                    let _ = self.editor.cancel_composition();
                    InputResult::IME_UPDATED
                } else {
                    InputResult::IGNORED
                }
            }
            ImeEvent::Enabled | ImeEvent::Disabled => InputResult::IGNORED,
            _ => InputResult::IGNORED,
        }
    }

    fn key_event(&mut self, event: &KeyEvent) -> InputResult {
        if !event.is_pressed() {
            return InputResult::IGNORED;
        }
        let control = event.modifiers.control();
        let shift = event.modifiers.shift();
        let movement = match event.named() {
            Some(NamedKey::ArrowLeft) => Some(if control {
                Movement::WordLeft
            } else {
                Movement::CharLeft
            }),
            Some(NamedKey::ArrowRight) => Some(if control {
                Movement::WordRight
            } else {
                Movement::CharRight
            }),
            Some(NamedKey::ArrowUp) => Some(Movement::ParagraphUp),
            Some(NamedKey::ArrowDown) => Some(Movement::ParagraphDown),
            Some(NamedKey::Home) => Some(if control {
                Movement::DocumentStart
            } else {
                Movement::ParagraphStart
            }),
            Some(NamedKey::End) => Some(if control {
                Movement::DocumentEnd
            } else {
                Movement::ParagraphEnd
            }),
            _ => None,
        };
        if let Some(movement) = movement {
            return self.apply_movement(movement, shift);
        }
        let result = match event.named() {
            Some(NamedKey::Backspace) => self.editor.backspace(),
            Some(NamedKey::Delete) => self.editor.delete(),
            Some(NamedKey::Enter) => self.editor.insert_paragraph_break(),
            Some(NamedKey::Escape) => {
                if self.editor.is_composing() {
                    let _ = self.editor.cancel_composition();
                    return InputResult::IME_UPDATED;
                }
                return InputResult::IGNORED;
            }
            _ => return InputResult::IGNORED,
        };
        match result {
            Ok(_) => InputResult::IME_UPDATED,
            Err(_) => InputResult::IGNORED,
        }
    }

    fn caret_rect(&self) -> Option<Rect> {
        Some(self.caret_rect)
    }

    fn text_event(&mut self, text: &str) -> InputResult {
        if text.is_empty() {
            return InputResult::IGNORED;
        }
        match self.editor.type_plain_text(text) {
            Ok(_) => InputResult::IME_UPDATED,
            Err(_) => InputResult::IGNORED,
        }
    }

    fn focus_changed(&mut self, focused: bool) {
        self.focused = focused;
        self.caret_visible = true;
        if !focused && self.editor.is_composing() {
            let _ = self.editor.cancel_composition();
        }
    }
}

impl Widget for OpenWriteEditor {
    fn measure(
        &mut self,
        _ctx: &mut MeasureCtx<'_>,
        _children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let width = if constraints.max.width.is_finite() {
            constraints.max.width
        } else {
            constraints.min.width.max(320.0)
        };
        let height = if constraints.max.height.is_finite() {
            constraints.max.height
        } else {
            constraints.min.height.max(120.0)
        };
        constraints.constrain(Size::new(width, height))
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        let content = rect.inset(self.padding);
        let shape = Path::rounded_rect(rect, ctx.theme.radius);
        ctx.painter.fill_path(&shape, ctx.theme.surface);
        let border = if self.focused {
            ctx.theme.accent
        } else {
            ctx.theme.border
        };
        ctx.painter.stroke_path(&shape, 1.0, border);
        if content.is_empty() {
            return;
        }
        ctx.painter.push_clip(content);

        let style = ctx.theme.text_style();
        let origin = content.origin();
        let display = self.display_text();
        let shaped = ctx.text.shape(&display, &style, Some(content.width));
        for run in shaped.runs() {
            ctx.painter.draw_text(origin, run);
        }

        let offset = self
            .editor
            .document()
            .offset_of(self.editor.selection().focus())
            .min(display.len());
        self.caret_rect = caret_geometry(ctx, &display, offset, &style, origin, content.width);
        if self.focused && self.caret_visible {
            ctx.painter.fill_rect(self.caret_rect, ctx.theme.text);
        }

        if display.is_empty() {
            let placeholder = ctx.theme.muted_text_style();
            let shaped = ctx.text.shape("Type here...", &placeholder, Some(content.width));
            for run in shaped.runs() {
                ctx.painter.draw_text(origin, run);
            }
        }

        ctx.painter.pop_clip();
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        self.caret_visible = true;
        match event {
            Event::Pointer(pointer)
                if pointer.kind == crate::rustui::core::event::PointerKind::Down
                    && pointer.button == Some(crate::rustui::core::event::PointerButton::Primary) =>
            {
                let target = ctx.target;
                ctx.request_focus(target);
                EventResult::HANDLED
            }
            Event::Keyboard(key) if key.is_pressed() => {
                if key.modifiers.control()
                    && let Key::Character(character) = &key.key
                {
                    match character.to_ascii_lowercase().as_str() {
                        "a" => {
                            self.editor.select_all();
                            return EventResult::HANDLED;
                        }
                        "c" => {
                            if let Ok(Some(content)) = self.editor.copy() {
                                write_clipboard(ctx, &content.to_plain_text());
                            }
                            return EventResult::HANDLED;
                        }
                        "x" => {
                            if let Ok(Some(content)) = self.editor.cut() {
                                write_clipboard(ctx, &content.to_plain_text());
                            }
                            return EventResult::HANDLED;
                        }
                        "v" => {
                            let pasted = ctx
                                .clipboard()
                                .and_then(|clipboard| clipboard.read_text().ok().flatten());
                            if let Some(text) = pasted {
                                let _ = self.editor.paste_plain_text(&text);
                            }
                            return EventResult::HANDLED;
                        }
                        "z" => {
                            let _ = if key.modifiers.shift() {
                                self.editor.redo()
                            } else {
                                self.editor.undo()
                            };
                            return EventResult::HANDLED;
                        }
                        "y" => {
                            let _ = self.editor.redo();
                            return EventResult::HANDLED;
                        }
                        _ => {}
                    }
                }
                event_result(self.key_event(key))
            }
            Event::Text(text) => event_result(self.text_event(text)),
            Event::Ime(ime) => event_result(self.ime_event(ime.clone())),
            _ => EventResult::IGNORED,
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn text_input(&mut self) -> Option<&mut dyn TextInputClient> {
        Some(self)
    }

    fn focus_changed(&mut self, focused: bool) {
        TextInputClient::focus_changed(self, focused);
    }

    fn blink_caret(&mut self) -> Option<Rect> {
        if !self.focused {
            return None;
        }
        self.caret_visible = !self.caret_visible;
        Some(self.caret_rect)
    }

    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::MultilineTextInput;
        node.value = Some(self.text());
        node.actions.push(AccessAction::Focus);
        node.actions
            .push(AccessAction::SetValue(self.text()));
    }
}

fn event_result(input: InputResult) -> EventResult {
    if input.handled {
        EventResult {
            handled: true,
            stop_propagation: false,
            redraw: input.redraw,
            ime_update: input.ime_update,
        }
    } else {
        EventResult::IGNORED
    }
}

fn write_clipboard(ctx: &mut EventCtx<'_>, text: &str) {
    if let Some(clipboard) = ctx.clipboard() {
        let _ = clipboard.write_text(text);
    }
}

/// The caret rectangle for a byte offset, using the same wrapping as the
/// painted text.
fn caret_geometry(
    ctx: &mut PaintCtx<'_>,
    text: &str,
    offset: usize,
    style: &TextStyle,
    origin: Point,
    max_width: f32,
) -> Rect {
    let mut offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    if offset == 0 {
        return Rect::new(origin.x, origin.y, 1.0, style.line_height());
    }
    let shaped = ctx.text.shape(&text[..offset], style, Some(max_width));
    let mut baseline = f32::MIN;
    let mut x = 0.0;
    for run in shaped.runs() {
        for glyph in &run.glyphs {
            if glyph.y > baseline + 0.01 {
                baseline = glyph.y;
                x = glyph.x + glyph.advance;
            } else if (glyph.y - baseline).abs() <= 0.01 {
                x = x.max(glyph.x + glyph.advance);
            }
        }
    }
    if baseline == f32::MIN {
        return Rect::new(origin.x, origin.y, 1.0, style.line_height());
    }
    Rect::new(
        origin.x + x,
        origin.y + baseline - shaped.metrics.baseline,
        1.0,
        style.line_height(),
    )
}

/// Converts a point measurement to logical pixels.
#[must_use]
pub fn points_to_logical(points: f32) -> f32 {
    points * DIPS_PER_POINT
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rustui::core::event::EventPhase;
    use crate::rustui::core::id::WidgetId;
    use crate::rustui::core::keyboard::{KeyState, Modifiers};
    use crate::rustui::render::scene::Scene;
    use crate::rustui::render::text::SimpleTextSystem;
    use crate::rustui::widgets::Theme;

    fn key(named: NamedKey, modifiers: Modifiers) -> Event {
        Event::Keyboard(KeyEvent::new(
            Key::Named(named),
            KeyState::Pressed,
            modifiers,
        ))
    }

    #[test]
    fn typing_appends_and_moves_the_caret() {
        let mut editor = OpenWriteEditor::empty();
        let result = editor.text_event("Hello");
        assert!(result.handled);
        assert_eq!(editor.text(), "Hello");
        assert!(editor.selection().is_collapsed());
        assert_eq!(editor.selection().focus().offset(), 5);
    }

    #[test]
    fn backspace_deletes_before_the_caret() {
        let mut editor = OpenWriteEditor::from_text("abc").expect("editor");
        let result = editor.key_event(&KeyEvent::new(
            Key::Named(NamedKey::Backspace),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        assert!(result.handled);
        assert_eq!(editor.text(), "ab");
    }

    #[test]
    fn arrow_keys_move_and_shift_extends() {
        let mut editor = OpenWriteEditor::from_text("abc").expect("editor");
        assert!(editor
            .key_event(&KeyEvent::new(
                Key::Named(NamedKey::ArrowLeft),
                KeyState::Pressed,
                Modifiers::NONE,
            ))
            .handled);
        assert_eq!(editor.selection().focus().offset(), 2);
        assert!(editor
            .key_event(&KeyEvent::new(
                Key::Named(NamedKey::ArrowLeft),
                KeyState::Pressed,
                Modifiers::SHIFT,
            ))
            .handled);
        let selection = editor.selection();
        assert!(!selection.is_collapsed());
        assert_eq!(selection.start().offset(), 1);
        assert_eq!(selection.end().offset(), 2);
    }

    #[test]
    fn ime_preedit_is_not_in_the_document_until_commit() {
        let mut editor = OpenWriteEditor::empty();
        let result = editor.ime_event(ImeEvent::preedit("ã‹ãª"));
        assert!(result.handled);
        assert!(editor.editor().is_composing());
        assert_eq!(editor.text(), "");

        let result = editor.ime_event(ImeEvent::Commit("ä»®å".into()));
        assert!(result.handled);
        assert!(!editor.editor().is_composing());
        assert_eq!(editor.text(), "ä»®å");
    }

    #[test]
    fn ime_cancel_discards_the_preedit() {
        let mut editor = OpenWriteEditor::empty();
        editor.ime_event(ImeEvent::preedit("abc"));
        let result = editor.ime_event(ImeEvent::Cancel);
        assert!(result.handled);
        assert!(!editor.editor().is_composing());
        assert_eq!(editor.text(), "");
    }

    #[test]
    fn surrounding_text_reports_the_selection() {
        let mut editor = OpenWriteEditor::from_text("hello").expect("editor");
        editor.key_event(&KeyEvent::new(
            Key::Named(NamedKey::ArrowLeft),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        editor.key_event(&KeyEvent::new(
            Key::Named(NamedKey::ArrowLeft),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        let context = editor.ime_context();
        assert!(context.allowed);
        assert_eq!(context.kind, TextInputKind::Multiline);
        let surrounding = context.surrounding_text.expect("surrounding text");
        assert_eq!(surrounding.text, "hello");
        assert_eq!(surrounding.selection, 3..3);
    }

    #[test]
    fn paint_draws_text_and_places_the_caret() {
        let mut editor = OpenWriteEditor::from_text("abc").expect("editor");
        TextInputClient::focus_changed(&mut editor, true);
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let rect = Rect::new(10.0, 20.0, 200.0, 80.0);
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect,
            scale_factor: 1.0,
        };
        editor.paint(&mut ctx, &[]);
        assert!(!scene.is_empty());
        let caret = editor.caret_rect();
        assert!(caret.x > rect.x);
        assert!(caret.y >= rect.y);
        assert!(caret.width <= 2.0);
    }

    #[test]
    fn blink_caret_damages_the_caret_rect() {
        let mut editor = OpenWriteEditor::from_text("abc").expect("editor");
        TextInputClient::focus_changed(&mut editor, true);
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: Rect::new(0.0, 0.0, 100.0, 40.0),
            scale_factor: 1.0,
        };
        editor.paint(&mut ctx, &[]);
        let caret = editor.caret_rect();
        assert_eq!(editor.blink_caret(), Some(caret));
        assert_eq!(editor.blink_caret(), Some(caret));

        TextInputClient::focus_changed(&mut editor, false);
        assert_eq!(editor.blink_caret(), None);
    }

    #[test]
    fn enter_starts_a_new_paragraph() {
        let mut editor = OpenWriteEditor::from_text("a").expect("editor");
        editor.key_event(&KeyEvent::new(
            Key::Named(NamedKey::Enter),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        assert!(editor.text().contains('\n'), "got {:?}", editor.text());
    }

    #[test]
    fn select_all_then_typing_replaces_the_document() {
        let mut editor = OpenWriteEditor::from_text("abc").expect("editor");
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        let event = Event::Keyboard(KeyEvent::new(
            Key::Character("a".into()),
            KeyState::Pressed,
            Modifiers::CONTROL,
        ));
        let result = editor.event(&mut ctx, &mut [], &event);
        assert!(result.handled);
        editor.text_event("x");
        assert_eq!(editor.text(), "x");
    }

    #[test]
    fn widget_exposes_its_text_client() {
        let mut editor = OpenWriteEditor::empty();
        assert!(editor.focusable());
        assert!(editor.text_input().is_some());
        assert!(TextInputClient::caret_rect(&editor).is_some());
    }
}

