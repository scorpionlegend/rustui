//! A RustUI widget hosting an OpenWrite editor.
//!
//! [`OpenWriteEditor`] owns the OpenWrite [`Editor`](openwrite::Editor) - its
//! document, selection, history and IME composition - and exposes it to RustUI
//! as an ordinary [`Widget`] and [`TextInputClient`]. RustUI only sees a
//! rectangle, paint commands and input results; the document never leaves the
//! adapter.
//!
//! Painting goes through OpenWrite's own layout: selection rectangles, text
//! glyphs and the caret all come from [`DocumentLayout`], so geometry, hit
//! testing and rendering agree.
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

use openwrite::{
    DocumentLayout, Editor, KeyboardCommand, LayoutOptions, Movement, Selection, TextShaper,
};

use crate::fonts::FontBridge;
use crate::ime::ImeBridge;
use crate::paint::PaintBridge;
use crate::rustui::core::accessibility::{AccessAction, AccessNode, Role};
use crate::rustui::core::event::{Event, EventResult, PointerButton, PointerKind};
use crate::rustui::core::geometry::{Constraints, Edges, Point, Rect, Size};
use crate::rustui::core::ime::{ImeContext, ImeEvent, TextInputKind};
use crate::rustui::core::keyboard::{Key, KeyEvent, NamedKey};
use crate::rustui::core::text_input::{InputResult, TextInputClient};
use crate::rustui::render::command::Path;
use crate::rustui::widgets::{EventCtx, MeasureCtx, PaintCtx, Widget, WidgetNode};
use crate::units::UnitScale;
use crate::document_from_text;

/// A multi-line rich-text editor backed by OpenWrite.
///
/// The widget handles keyboard, text and IME input itself and reports its caret
/// to the platform for candidate-window placement. OpenWrite keeps ownership of
/// the document model, layout, editing commands and undo history.
pub struct OpenWriteEditor {
    editor: Editor,
    shaper: TextShaper,
    fonts: FontBridge,
    layout: Option<DocumentLayout>,
    focused: bool,
    caret_visible: bool,
    caret_rect: Rect,
    padding: Edges,
    units: UnitScale,
    font_size: f32,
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
        let shaper = TextShaper::with_system_fonts();
        let fonts = FontBridge::new(shaper.fonts().clone());
        Self {
            editor: Editor::new(document),
            shaper,
            fonts,
            layout: None,
            focused: false,
            caret_visible: true,
            caret_rect: Rect::ZERO,
            padding: Edges::all(8.0),
            units: UnitScale::default(),
            font_size: 14.0,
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

    /// Sets the points-to-logical-pixels conversion.
    #[must_use]
    pub fn with_units(mut self, units: UnitScale) -> Self {
        self.units = units;
        self
    }

    /// Sets the base font size used for layout and hit testing.
    #[must_use]
    pub fn with_font_size(mut self, font_size: f32) -> Self {
        self.font_size = font_size;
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

    /// The font bridge holding registered font bytes.
    ///
    /// A renderer can read them through
    /// [`registry`](FontBridge::registry).
    #[must_use]
    pub fn fonts(&self) -> &FontBridge {
        &self.fonts
    }

    /// The font bridge, mutably.
    pub fn fonts_mut(&mut self) -> &mut FontBridge {
        &mut self.fonts
    }

    /// The last computed document layout.
    #[must_use]
    pub fn layout(&self) -> Option<&DocumentLayout> {
        self.layout.as_ref()
    }

    /// The unit conversion in use.
    #[must_use]
    pub fn units(&self) -> UnitScale {
        self.units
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

    fn layout_options(&self, width: f32, font_size: f32) -> Option<LayoutOptions> {
        let width_pt = self.units.dips_to_points(width);
        if !width_pt.is_finite() || width_pt <= 0.0 {
            return None;
        }
        Some(
            LayoutOptions::new(width_pt)
                .with_font_size_pt(self.units.dips_to_points(font_size).max(1.0)),
        )
    }

    /// Lays out the displayed document (including an IME preview).
    fn document_layout(&self, width: f32, font_size: f32) -> Option<DocumentLayout> {
        let options = self.layout_options(width, font_size)?;
        let composed = self.editor.composed_document().ok().flatten();
        let document = composed.as_ref().unwrap_or_else(|| self.editor.document());
        document.layout(&self.shaper, &options).ok()
    }

    fn map_rect(&self, rect: openwrite::Rect, origin: Point) -> Rect {
        let mapped = self.units.rect_to_dips(rect);
        Rect::new(
            mapped.x + origin.x,
            mapped.y + origin.y,
            mapped.width,
            mapped.height,
        )
    }

    /// Applies a keyboard command to the document.
    fn apply_command(&mut self, command: KeyboardCommand) -> InputResult {
        match self.editor.apply_keyboard(command) {
            Ok(_) => InputResult::IME_UPDATED,
            Err(_) => InputResult::IGNORED,
        }
    }
}

impl TextInputClient for OpenWriteEditor {
    fn ime_context(&self) -> ImeContext {
        ImeBridge::context(
            self.editor.document(),
            self.editor.selection(),
            self.caret_rect,
            TextInputKind::Multiline,
        )
    }

    fn ime_event(&mut self, event: ImeEvent) -> InputResult {
        ImeBridge::event(&mut self.editor, event)
    }

    fn key_event(&mut self, event: &KeyEvent) -> InputResult {
        if !event.is_pressed() {
            return InputResult::IGNORED;
        }
        if let Some(command) = keyboard_command(event) {
            return self.apply_command(command);
        }
        if event.named() == Some(NamedKey::Escape) && self.editor.is_composing() {
            let _ = self.editor.cancel_composition();
            return InputResult::IME_UPDATED;
        }
        InputResult::IGNORED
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

/// Maps a key event to an OpenWrite editing command.
fn keyboard_command(event: &KeyEvent) -> Option<KeyboardCommand> {
    let extend = event.modifiers.shift();
    let control = event.modifiers.control();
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
        Some(NamedKey::PageUp) => Some(Movement::ParagraphUp),
        Some(NamedKey::PageDown) => Some(Movement::ParagraphDown),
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
        return Some(if extend {
            KeyboardCommand::Extend(movement)
        } else {
            KeyboardCommand::Move(movement)
        });
    }
    match event.named() {
        Some(NamedKey::Backspace) => Some(KeyboardCommand::Backspace),
        Some(NamedKey::Delete) => Some(KeyboardCommand::Delete),
        Some(NamedKey::Enter) => Some(KeyboardCommand::InsertParagraphBreak),
        _ => None,
    }
}

/// HTML for a clipboard payload, exported from its blocks.
fn clipboard_html(content: &openwrite::ClipboardContent) -> Option<String> {
    let document = openwrite::Document::from_blocks(content.blocks().to_vec()).ok()?;
    openwrite::to_html_fragment(&document).ok()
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

        let origin = content.origin();
        let font_size = self.font_size;
        if let Some(layout) = self.document_layout(content.width, font_size) {
            for rect in layout.selection_rects(self.editor.selection()) {
                ctx.painter.fill_rect(
                    self.map_rect(rect, origin),
                    ctx.theme.accent.with_alpha(64),
                );
            }

            {
                let units = self.units;
                let mut bridge = PaintBridge::new(&mut *ctx.painter, &mut self.fonts)
                    .with_origin(origin)
                    .with_unit_scale(units);
                let _ = openwrite::render(&layout.display_list(), &mut bridge);
            }

            // During composition the caret follows the preedit cursor.
            let caret_position = self
                .editor
                .composition_caret()
                .map_or_else(|| self.editor.selection().focus(), |selection| selection.focus());
            if let Some(rect) = layout.caret_rect(caret_position) {
                self.caret_rect = self.map_rect(rect, origin);
            }
            if self.focused && self.caret_visible {
                ctx.painter.fill_rect(self.caret_rect, ctx.theme.text);
            }
            self.layout = Some(layout);
        }

        if self.editor.document().plain_text().is_empty() && !self.editor.is_composing() {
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
                if pointer.kind == PointerKind::Down
                    && pointer.button == Some(PointerButton::Primary) =>
            {
                let target = ctx.target;
                ctx.request_focus(target);
                let content = ctx.rect.inset(self.padding);
                if let Some(layout) = self.document_layout(content.width, self.font_size) {
                    let local = Point::new(
                        self.units
                            .dips_to_points(pointer.position.x - content.x),
                        self.units
                            .dips_to_points(pointer.position.y - content.y),
                    );
                    if let Some(position) = layout.position_at(local.x, local.y) {
                        let selection = if pointer.modifiers.shift() {
                            self.editor.selection().extended_to(position)
                        } else {
                            Selection::caret(position)
                        };
                        self.editor.set_selection(selection);
                    }
                    self.layout = Some(layout);
                }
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
                                write_clipboard(ctx, &content);
                            }
                            return EventResult::HANDLED;
                        }
                        "x" => {
                            if let Ok(Some(content)) = self.editor.cut() {
                                write_clipboard(ctx, &content);
                            }
                            return EventResult::HANDLED;
                        }
                        "v" => {
                            paste_clipboard(ctx, self);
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
                        "b" => {
                            let _ = self
                                .editor
                                .format(openwrite::CharacterFormatChange::Bold(true));
                            return EventResult::HANDLED;
                        }
                        "i" => {
                            let _ = self
                                .editor
                                .format(openwrite::CharacterFormatChange::Italic(true));
                            return EventResult::HANDLED;
                        }
                        "u" => {
                            let _ = self
                                .editor
                                .format(openwrite::CharacterFormatChange::Underline(true));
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

    fn access_action(&mut self, ctx: &mut EventCtx<'_>, action: &AccessAction) -> EventResult {
        match action {
            AccessAction::Focus | AccessAction::Click => {
                let target = ctx.target;
                ctx.request_focus(target);
                EventResult::HANDLED
            }
            AccessAction::SetValue(value) => {
                self.editor.select_all();
                let _ = self.editor.type_plain_text(value);
                ctx.request_redraw();
                ctx.request_ime_update();
                EventResult::HANDLED
            }
            _ => EventResult::IGNORED,
        }
    }

    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::MultilineTextInput;
        node.value = Some(self.text());
        node.actions.push(AccessAction::Focus);
        node.actions.push(AccessAction::SetValue(self.text()));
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

fn write_clipboard(ctx: &mut EventCtx<'_>, content: &openwrite::ClipboardContent) {
    let text = content.to_plain_text();
    let html = clipboard_html(content);
    if let Some(clipboard) = ctx.clipboard() {
        let _ = clipboard.write_text(&text);
        if let Some(html) = html {
            let _ = clipboard.write_html(&html);
        }
    }
}

fn paste_clipboard(ctx: &mut EventCtx<'_>, editor: &mut OpenWriteEditor) {
    let html = ctx
        .clipboard()
        .and_then(|clipboard| clipboard.read_html().ok().flatten());
    let text = ctx
        .clipboard()
        .and_then(|clipboard| clipboard.read_text().ok().flatten());

    if let Some(html) = html
        && let Ok(document) = openwrite::from_html(&html)
        && let Ok(content) =
            openwrite::ClipboardContent::from_blocks(document.blocks().to_vec())
    {
        let _ = editor
            .editor
            .apply_keyboard(KeyboardCommand::Paste(content));
        return;
    }
    if let Some(text) = text {
        let _ = editor.editor.paste_plain_text(&text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rustui::core::clipboard::{Clipboard, ClipboardError};
    use crate::rustui::core::event::EventPhase;
    use crate::rustui::core::id::WidgetId;
    use crate::rustui::core::keyboard::{KeyState, Modifiers};
    use crate::rustui::render::scene::{PaintCommand, Scene};
    use crate::rustui::render::text::SimpleTextSystem;
    use crate::rustui::widgets::Theme;

    #[derive(Default)]
    struct MemoryClipboard {
        text: Option<String>,
        html: Option<String>,
    }

    impl Clipboard for MemoryClipboard {
        fn read_text(&mut self) -> Result<Option<String>, ClipboardError> {
            Ok(self.text.clone())
        }

        fn write_text(&mut self, text: &str) -> Result<(), ClipboardError> {
            self.text = Some(text.to_owned());
            Ok(())
        }

        fn read_html(&mut self) -> Result<Option<String>, ClipboardError> {
            Ok(self.html.clone())
        }

        fn write_html(&mut self, html: &str) -> Result<(), ClipboardError> {
            self.html = Some(html.to_owned());
            Ok(())
        }
    }

    fn paint_editor(editor: &mut OpenWriteEditor, rect: Rect) -> Scene {
        TextInputClient::focus_changed(editor, true);
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect,
            scale_factor: 1.0,
        };
        editor.paint(&mut ctx, &[]);
        scene
    }

    fn key_event(named: NamedKey, modifiers: Modifiers) -> KeyEvent {
        KeyEvent::new(Key::Named(named), KeyState::Pressed, modifiers)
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
        let result = editor.key_event(&key_event(NamedKey::Backspace, Modifiers::NONE));
        assert!(result.handled);
        assert_eq!(editor.text(), "ab");
    }

    #[test]
    fn arrow_keys_move_and_shift_extends() {
        let mut editor = OpenWriteEditor::from_text("abc").expect("editor");
        assert!(editor.key_event(&key_event(NamedKey::ArrowLeft, Modifiers::NONE)).handled);
        assert_eq!(editor.selection().focus().offset(), 2);
        assert!(editor.key_event(&key_event(NamedKey::ArrowLeft, Modifiers::SHIFT)).handled);
        let selection = editor.selection();
        assert!(!selection.is_collapsed());
        assert_eq!(selection.start().offset(), 1);
        assert_eq!(selection.end().offset(), 2);
    }

    #[test]
    fn ime_preedit_is_not_in_the_document_until_commit() {
        let mut editor = OpenWriteEditor::empty();
        let result = editor.ime_event(ImeEvent::preedit("かな"));
        assert!(result.handled);
        assert!(editor.editor().is_composing());
        assert_eq!(editor.text(), "");

        let result = editor.ime_event(ImeEvent::Commit("仮名".into()));
        assert!(result.handled);
        assert!(!editor.editor().is_composing());
        assert_eq!(editor.text(), "仮名");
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
        editor.key_event(&key_event(NamedKey::ArrowLeft, Modifiers::NONE));
        editor.key_event(&key_event(NamedKey::ArrowLeft, Modifiers::NONE));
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
        let rect = Rect::new(10.0, 20.0, 200.0, 80.0);
        let scene = paint_editor(&mut editor, rect);
        assert!(!scene.is_empty());
        let caret = editor.caret_rect();
        assert!(caret.x > rect.x);
        assert!(caret.y >= rect.y);
        assert!(caret.width <= 3.0);
        assert!(editor.layout().is_some());
    }

    #[test]
    fn caret_geometry_follows_new_lines() {
        let mut editor = OpenWriteEditor::from_text("abc").expect("editor");
        let scene = paint_editor(&mut editor, Rect::new(0.0, 0.0, 200.0, 120.0));
        let _ = scene;
        let first = editor.caret_rect();
        editor.key_event(&key_event(NamedKey::Enter, Modifiers::NONE));
        paint_editor(&mut editor, Rect::new(0.0, 0.0, 200.0, 120.0));
        let second = editor.caret_rect();
        assert!(second.y > first.y, "caret moved down: {first:?} -> {second:?}");
    }

    #[test]
    fn shift_selection_paints_a_highlight() {
        let mut editor = OpenWriteEditor::from_text("hello").expect("editor");
        editor.key_event(&key_event(NamedKey::ArrowLeft, Modifiers::SHIFT));
        editor.key_event(&key_event(NamedKey::ArrowLeft, Modifiers::SHIFT));
        assert!(!editor.selection().is_collapsed());
        let scene = paint_editor(&mut editor, Rect::new(0.0, 0.0, 200.0, 80.0));
        let theme = Theme::light();
        assert!(
            scene.commands().iter().any(|command| matches!(
                command,
                PaintCommand::FillRect { color, .. }
                    if *color == theme.accent.with_alpha(64)
            )),
            "selection highlight painted"
        );
    }

    #[test]
    fn pointer_click_hit_tests_the_caret() {
        let mut editor = OpenWriteEditor::from_text("hello world").expect("editor");
        paint_editor(&mut editor, Rect::new(0.0, 0.0, 200.0, 80.0));

        let click = |editor: &mut OpenWriteEditor, x: f32| {
            let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
            ctx.rect = Rect::new(0.0, 0.0, 200.0, 80.0);
            let mut pointer =
                crate::rustui::core::event::PointerEvent::new(Point::new(x, 20.0), PointerKind::Down);
            pointer.button = Some(PointerButton::Primary);
            editor.event(&mut ctx, &mut [], &Event::Pointer(pointer));
        };

        click(&mut editor, 10.0);
        let left = editor.selection().focus().offset();
        click(&mut editor, 190.0);
        let right = editor.selection().focus().offset();
        assert_eq!(left, 0, "clicking the left edge puts the caret at the start");
        assert!(right > left, "clicking right moves the caret forward");
    }

    #[test]
    fn copy_writes_text_and_html() {
        let mut editor = OpenWriteEditor::from_text("hello").expect("editor");
        editor.editor_mut().select_all();
        let mut clipboard = MemoryClipboard::default();
        {
            let mut ctx = EventCtx::new(
                EventPhase::Target,
                WidgetId::next(),
                Some(&mut clipboard),
            );
            let event = Event::Keyboard(KeyEvent::new(
                Key::Character("c".into()),
                KeyState::Pressed,
                Modifiers::CONTROL,
            ));
            let result = editor.event(&mut ctx, &mut [], &event);
            assert!(result.handled);
        }
        assert_eq!(clipboard.text.as_deref(), Some("hello"));
        let html = clipboard.html.expect("html written");
        assert!(html.contains("hello"), "got {html:?}");
    }

    #[test]
    fn paste_prefers_html_over_text() {
        let mut editor = OpenWriteEditor::empty();
        let mut clipboard = MemoryClipboard {
            text: Some("plain".into()),
            html: Some("<p>html</p>".into()),
        };
        {
            let mut ctx = EventCtx::new(
                EventPhase::Target,
                WidgetId::next(),
                Some(&mut clipboard),
            );
            let event = Event::Keyboard(KeyEvent::new(
                Key::Character("v".into()),
                KeyState::Pressed,
                Modifiers::CONTROL,
            ));
            editor.event(&mut ctx, &mut [], &event);
        }
        assert!(editor.text().contains("html"), "got {:?}", editor.text());
    }

    #[test]
    fn paste_falls_back_to_plain_text() {
        let mut editor = OpenWriteEditor::empty();
        let mut clipboard = MemoryClipboard {
            text: Some("plain".into()),
            html: None,
        };
        {
            let mut ctx = EventCtx::new(
                EventPhase::Target,
                WidgetId::next(),
                Some(&mut clipboard),
            );
            let event = Event::Keyboard(KeyEvent::new(
                Key::Character("v".into()),
                KeyState::Pressed,
                Modifiers::CONTROL,
            ));
            editor.event(&mut ctx, &mut [], &event);
        }
        assert_eq!(editor.text(), "plain");
    }

    #[test]
    fn blink_caret_damages_the_caret_rect() {
        let mut editor = OpenWriteEditor::from_text("abc").expect("editor");
        paint_editor(&mut editor, Rect::new(0.0, 0.0, 100.0, 40.0));
        let caret = editor.caret_rect();
        assert_eq!(editor.blink_caret(), Some(caret));
        assert_eq!(editor.blink_caret(), Some(caret));

        TextInputClient::focus_changed(&mut editor, false);
        assert_eq!(editor.blink_caret(), None);
    }

    #[test]
    fn enter_starts_a_new_paragraph() {
        let mut editor = OpenWriteEditor::from_text("a").expect("editor");
        editor.key_event(&key_event(NamedKey::Enter, Modifiers::NONE));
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
