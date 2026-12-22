//! A small single-line text field.
//!
//! This widget demonstrates RustUI's input contract; it is deliberately basic.
//! Rich editing belongs to components such as OpenWrite, which implement
//! [`TextInputClient`] themselves and keep their own document model.

use std::ops::Range;

use rustui_core::accessibility::{AccessAction, AccessNode, Role};
use rustui_core::event::{Event, EventResult, PointerButton, PointerKind};
use rustui_core::geometry::{Constraints, Edges, Point, Rect, Size};
use rustui_core::ime::{ImeContext, ImeEvent, SurroundingText, TextInputKind};
use rustui_core::keyboard::{Key, KeyEvent, NamedKey};
use rustui_core::text_input::{InputResult, TextInputClient};
use rustui_render::command::Path;
use rustui_render::text::TextStyle;

use crate::context::{EventCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::theme::Theme;
use crate::widget::Widget;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Preedit {
    text: String,
    cursor: Option<Range<usize>>,
}

/// A minimal single-line text field with IME support.
#[derive(Clone, Debug)]
pub struct TextInput {
    text: String,
    cursor: usize,
    anchor: usize,
    preedit: Option<Preedit>,
    focused: bool,
    caret_visible: bool,
    caret_rect: Rect,
    baseline: f32,
    padding: Edges,
    placeholder: String,
    font_size: Option<f32>,
}

impl Default for TextInput {
    fn default() -> Self {
        Self::new()
    }
}

impl TextInput {
    /// An empty field.
    #[must_use]
    pub fn new() -> Self {
        Self {
            text: String::new(),
            cursor: 0,
            anchor: 0,
            preedit: None,
            focused: false,
            caret_visible: true,
            caret_rect: Rect::ZERO,
            baseline: 0.0,
            padding: Edges::new(6.0, 8.0, 6.0, 8.0),
            placeholder: String::new(),
            font_size: None,
        }
    }

    /// A field containing `text`, with the caret at the end.
    #[must_use]
    pub fn with_text(text: impl Into<String>) -> Self {
        let text = text.into();
        let cursor = text.len();
        Self {
            text,
            cursor,
            anchor: cursor,
            ..Self::new()
        }
    }

    /// Sets placeholder text.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets inner padding.
    #[must_use]
    pub fn padding(mut self, padding: Edges) -> Self {
        self.padding = padding;
        self
    }

    /// Sets the font size.
    #[must_use]
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = Some(size);
        self
    }

    /// The current text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Replaces the text and moves the caret to the end.
    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.cursor = self.text.len();
        self.anchor = self.cursor;
        self.preedit = None;
    }

    /// The selected byte range.
    #[must_use]
    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }

    fn selected_text(&self) -> String {
        self.text
            .get(self.selection())
            .unwrap_or_default()
            .to_owned()
    }

    fn delete_selection(&mut self) -> bool {
        let selection = self.selection();
        if selection.start == selection.end {
            return false;
        }
        self.text.replace_range(selection.clone(), "");
        self.cursor = selection.start;
        self.anchor = selection.start;
        true
    }

    fn insert_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.delete_selection();
        self.text.insert_str(self.cursor, text);
        self.cursor += text.len();
        self.anchor = self.cursor;
    }

    fn move_cursor(&mut self, forward: bool, extend: bool) {
        self.cursor = if forward {
            next_boundary(&self.text, self.cursor)
        } else {
            prev_boundary(&self.text, self.cursor)
        };
        if !extend {
            self.anchor = self.cursor;
        }
    }

    fn backspace(&mut self) -> bool {
        if self.delete_selection() {
            return true;
        }
        if self.cursor == 0 {
            return false;
        }
        let previous = prev_boundary(&self.text, self.cursor);
        self.text.replace_range(previous..self.cursor, "");
        self.cursor = previous;
        self.anchor = previous;
        true
    }

    fn delete(&mut self) -> bool {
        if self.delete_selection() {
            return true;
        }
        if self.cursor >= self.text.len() {
            return false;
        }
        let next = next_boundary(&self.text, self.cursor);
        self.text.replace_range(self.cursor..next, "");
        true
    }

    fn style(&self, theme: &Theme) -> TextStyle {
        let mut style = theme.text_style();
        if let Some(size) = self.font_size {
            style.size = size;
            style.line_height = None;
        }
        style
    }

    fn display_text(&self) -> String {
        let selection = self.selection();
        let mut display = String::with_capacity(self.text.len() + 16);
        display.push_str(&self.text[..selection.start]);
        match &self.preedit {
            Some(preedit) => display.push_str(&preedit.text),
            None => display.push_str(&self.text[selection.clone()]),
        }
        display.push_str(&self.text[selection.end..]);
        display
    }
}

fn floor_boundary(text: &str, mut index: usize) -> usize {
    index = index.min(text.len());
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn prev_boundary(text: &str, index: usize) -> usize {
    let index = floor_boundary(text, index);
    text[..index]
        .char_indices()
        .last()
        .map_or(0, |(offset, _)| offset)
}

fn next_boundary(text: &str, index: usize) -> usize {
    let index = floor_boundary(text, index);
    text[index..]
        .chars()
        .next()
        .map_or(text.len(), |character| index + character.len_utf8())
}

fn draw_run(
    ctx: &mut PaintCtx<'_>,
    text: &str,
    style: &TextStyle,
    origin: Point,
    underline: bool,
) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let shaped = ctx.text.shape(text, style, None);
    let width = shaped.metrics.size.width;
    for run in shaped.runs() {
        ctx.painter.draw_text(origin, run);
    }
    if underline {
        ctx.painter.fill_rect(
            Rect::new(origin.x, origin.y + style.size * 1.05, width, 1.0),
            style.color,
        );
    }
    width
}

fn measure_text(ctx: &mut PaintCtx<'_>, text: &str, style: &TextStyle) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    ctx.text.measure(text, style, None).size.width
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

impl TextInputClient for TextInput {
    fn ime_context(&self) -> ImeContext {
        ImeContext {
            allowed: self.focused,
            cursor_area: self.caret_rect,
            surrounding_text: Some(SurroundingText::new(self.text.clone(), self.selection())),
            kind: TextInputKind::Text,
        }
    }

    fn ime_event(&mut self, event: ImeEvent) -> InputResult {
        match event {
            ImeEvent::Enabled => InputResult::HANDLED.with_ime_update(),
            ImeEvent::Preedit { text, cursor } => {
                self.preedit = Some(Preedit { text, cursor });
                InputResult::IME_UPDATED
            }
            ImeEvent::Commit(text) => {
                self.preedit = None;
                self.insert_text(&text);
                InputResult::IME_UPDATED
            }
            ImeEvent::Cancel => {
                self.preedit = None;
                InputResult::IME_UPDATED
            }
            ImeEvent::Disabled => {
                self.preedit = None;
                InputResult::HANDLED
            }
            _ => InputResult::IGNORED,
        }
    }

    fn key_event(&mut self, event: &KeyEvent) -> InputResult {
        if !event.is_pressed() {
            return InputResult::IGNORED;
        }
        match &event.key {
            Key::Named(NamedKey::Backspace) => {
                if self.backspace() {
                    InputResult::HANDLED
                } else {
                    InputResult::IGNORED
                }
            }
            Key::Named(NamedKey::Delete) => {
                if self.delete() {
                    InputResult::HANDLED
                } else {
                    InputResult::IGNORED
                }
            }
            Key::Named(NamedKey::ArrowLeft) => {
                self.move_cursor(false, event.modifiers.shift());
                InputResult::HANDLED
            }
            Key::Named(NamedKey::ArrowRight) => {
                self.move_cursor(true, event.modifiers.shift());
                InputResult::HANDLED
            }
            Key::Named(NamedKey::Home) => {
                self.cursor = 0;
                if !event.modifiers.shift() {
                    self.anchor = 0;
                }
                InputResult::HANDLED
            }
            Key::Named(NamedKey::End) => {
                self.cursor = self.text.len();
                if !event.modifiers.shift() {
                    self.anchor = self.cursor;
                }
                InputResult::HANDLED
            }
            Key::Named(NamedKey::Escape) => {
                if self.preedit.take().is_some() {
                    InputResult::HANDLED.with_ime_update()
                } else {
                    InputResult::IGNORED
                }
            }
            Key::Named(NamedKey::Space) if event.text.is_none() => {
                if event.modifiers.control() || event.modifiers.alt() {
                    return InputResult::IGNORED;
                }
                self.insert_text(" ");
                InputResult::HANDLED
            }
            _ => {
                if event.modifiers.control() || event.modifiers.alt() {
                    return InputResult::IGNORED;
                }
                if let Some(text) = &event.text
                    && !text.is_empty()
                {
                    self.insert_text(text);
                    return InputResult::HANDLED;
                }
                if let Key::Character(text) = &event.key
                    && !text.is_empty()
                {
                    self.insert_text(text);
                    return InputResult::HANDLED;
                }
                InputResult::IGNORED
            }
        }
    }

    fn text_event(&mut self, text: &str) -> InputResult {
        if text.is_empty() {
            return InputResult::IGNORED;
        }
        self.insert_text(text);
        InputResult::HANDLED
    }

    fn focus_changed(&mut self, focused: bool) {
        self.focused = focused;
        // A freshly focused field shows its caret immediately.
        self.caret_visible = true;
        if !focused {
            self.preedit = None;
        }
    }
}

impl Widget for TextInput {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        _children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let style = self.style(ctx.theme);
        let display = self.display_text();
        let metrics = ctx.text.measure(&display, &style, None);
        self.baseline = self.padding.top + metrics.baseline;
        let size = Size::new(
            metrics.size.width + self.padding.horizontal_sum(),
            metrics.size.height.max(style.line_height()) + self.padding.vertical_sum(),
        );
        constraints.constrain(size)
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let style = self.style(ctx.theme);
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
        ctx.painter.push_clip(content);

        let selection = self.selection();
        let before = self.text[..selection.start].to_owned();
        let selected = self.text[selection.clone()].to_owned();
        let after = self.text[selection.end..].to_owned();
        let prefix = self.text[..self.cursor].to_owned();
        let preedit = self.preedit.clone();
        let origin = content.origin();

        let before_width = draw_run(ctx, &before, &style, origin, false);
        let selected_width = measure_text(ctx, &selected, &style);
        if !selected.is_empty() {
            ctx.painter.fill_rect(
                Rect::new(
                    origin.x + before_width,
                    origin.y,
                    selected_width,
                    style.line_height(),
                ),
                ctx.theme.accent.with_alpha(48),
            );
        }

        let mut advance = before_width;
        if let Some(preedit) = &preedit {
            let preedit_width = draw_run(
                ctx,
                &preedit.text,
                &style,
                Point::new(origin.x + advance, origin.y),
                true,
            );
            let cursor = preedit
                .cursor
                .as_ref()
                .map_or(preedit.text.len(), |range| range.start);
            let cursor = floor_boundary(&preedit.text, cursor);
            let caret_offset = measure_text(ctx, &preedit.text[..cursor], &style);
            self.caret_rect = Rect::new(
                origin.x + advance + caret_offset,
                origin.y,
                1.0,
                style.line_height(),
            );
            advance += preedit_width;
        } else {
            draw_run(
                ctx,
                &selected,
                &style,
                Point::new(origin.x + advance, origin.y),
                false,
            );
            let prefix_width = measure_text(ctx, &prefix, &style);
            self.caret_rect =
                Rect::new(origin.x + prefix_width, origin.y, 1.0, style.line_height());
            advance += selected_width;
        }

        draw_run(
            ctx,
            &after,
            &style,
            Point::new(origin.x + advance, origin.y),
            false,
        );

        if self.focused && self.caret_visible {
            ctx.painter.fill_rect(self.caret_rect, ctx.theme.text);
        }

        if self.text.is_empty() {
            let placeholder_style = ctx.theme.muted_text_style();
            draw_run(ctx, &self.placeholder, &placeholder_style, origin, false);
        }

        ctx.painter.pop_clip();
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        // Any interaction restarts the blink cycle.
        self.caret_visible = true;
        match event {
            Event::Keyboard(key) if key.is_pressed() => {
                if key.modifiers.control()
                    && let Key::Character(character) = &key.key
                {
                    match character.to_ascii_lowercase().as_str() {
                        "a" => {
                            self.anchor = 0;
                            self.cursor = self.text.len();
                            return EventResult::HANDLED;
                        }
                        "c" => {
                            let selected = self.selected_text();
                            if !selected.is_empty() {
                                write_clipboard(ctx, &selected);
                            }
                            return EventResult::HANDLED;
                        }
                        "x" => {
                            let selected = self.selected_text();
                            if !selected.is_empty() {
                                write_clipboard(ctx, &selected);
                                self.delete_selection();
                            }
                            return EventResult::HANDLED;
                        }
                        "v" => {
                            let pasted = ctx
                                .clipboard()
                                .and_then(|clipboard| clipboard.read_text().ok().flatten());
                            if let Some(text) = pasted {
                                self.insert_text(&text);
                            }
                            return EventResult::HANDLED;
                        }
                        _ => {}
                    }
                }
                event_result(self.key_event(key))
            }
            Event::Ime(event) => event_result(self.ime_event(event.clone())),
            Event::Text(text) => event_result(self.text_event(text)),
            Event::Pointer(pointer)
                if pointer.kind == PointerKind::Down
                    && pointer.button == Some(PointerButton::Primary) =>
            {
                let target = ctx.target;
                ctx.request_focus(target);
                EventResult::HANDLED
            }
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

    fn baseline(&self) -> Option<f32> {
        Some(self.baseline)
    }

    fn access_action(&mut self, ctx: &mut EventCtx<'_>, action: &AccessAction) -> EventResult {
        match action {
            AccessAction::Focus | AccessAction::Click => {
                let target = ctx.target;
                ctx.request_focus(target);
                EventResult::HANDLED
            }
            AccessAction::SetValue(value) => {
                self.set_text(value.clone());
                ctx.request_redraw();
                ctx.request_ime_update();
                EventResult::HANDLED
            }
            _ => EventResult::IGNORED,
        }
    }

    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::TextInput;
        node.value = Some(self.text.clone());
        if !self.placeholder.is_empty() {
            node.label = Some(self.placeholder.clone());
        }
        node.actions.push(AccessAction::Focus);
        node.actions.push(AccessAction::SetValue(self.text.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::EventCtx;
    use rustui_core::clipboard::{Clipboard, ClipboardError};
    use rustui_core::event::{Event, EventPhase};
    use rustui_core::id::WidgetId;
    use rustui_core::keyboard::{KeyState, Modifiers};

    fn key(named: NamedKey) -> KeyEvent {
        KeyEvent::new(
            Key::Named(named),
            rustui_core::keyboard::KeyState::Pressed,
            Modifiers::NONE,
        )
    }

    #[derive(Default)]
    struct MemoryClipboard {
        text: Option<String>,
    }

    impl Clipboard for MemoryClipboard {
        fn read_text(&mut self) -> Result<Option<String>, ClipboardError> {
            Ok(self.text.clone())
        }

        fn write_text(&mut self, text: &str) -> Result<(), ClipboardError> {
            self.text = Some(text.to_owned());
            Ok(())
        }
    }

    #[test]
    fn clipboard_shortcuts_go_through_the_event_context() {
        let mut input = TextInput::with_text("hello");
        input.anchor = 0;

        let mut clipboard = MemoryClipboard::default();
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), Some(&mut clipboard));
        ctx.rect = Rect::new(0.0, 0.0, 100.0, 20.0);

        let copy = KeyEvent::new(
            Key::Character("c".into()),
            KeyState::Pressed,
            Modifiers::CONTROL,
        );
        input.event(&mut ctx, &mut [], &Event::Keyboard(copy));
        let copied = ctx
            .clipboard()
            .and_then(|clipboard| clipboard.read_text().ok().flatten());
        assert_eq!(copied.as_deref(), Some("hello"));

        input.set_text("");
        let paste = KeyEvent::new(
            Key::Character("v".into()),
            KeyState::Pressed,
            Modifiers::CONTROL,
        );
        input.event(&mut ctx, &mut [], &Event::Keyboard(paste));
        assert_eq!(input.text(), "hello");
    }

    #[test]
    fn typing_and_deleting() {
        let mut input = TextInput::new();
        input.text_event("hello");
        assert_eq!(input.text(), "hello");
        input.key_event(&key(NamedKey::Backspace));
        assert_eq!(input.text(), "hell");
        input.key_event(&key(NamedKey::Home));
        input.key_event(&key(NamedKey::Delete));
        assert_eq!(input.text(), "ell");
    }

    #[test]
    fn ime_preedit_is_separate_until_commit() {
        let mut input = TextInput::new();
        input.text_event("ab");
        input.ime_event(ImeEvent::preedit("XY"));
        assert_eq!(input.text(), "ab");
        assert_eq!(input.display_text(), "abXY");
        input.ime_event(ImeEvent::Commit("XY".into()));
        assert_eq!(input.text(), "abXY");
        assert_eq!(input.preedit, None);
    }

    #[test]
    fn ime_preedit_update_replaces_previous_preedit() {
        let mut input = TextInput::new();
        input.ime_event(ImeEvent::preedit("か"));
        assert_eq!(input.display_text(), "か");
        input.ime_event(ImeEvent::preedit("かな"));
        // The second preedit replaces the first; it is not appended.
        assert_eq!(input.display_text(), "かな");
        input.ime_event(ImeEvent::Commit("仮名".into()));
        assert_eq!(input.text(), "仮名");
        assert_eq!(input.preedit, None);
    }

    #[test]
    fn ime_cancel_discards_preedit() {
        let mut input = TextInput::with_text("ab");
        input.ime_event(ImeEvent::preedit("かな"));
        assert_eq!(input.display_text(), "abかな");
        input.ime_event(ImeEvent::Cancel);
        assert_eq!(input.text(), "ab");
        assert_eq!(input.preedit, None);
        assert_eq!(input.display_text(), "ab");
    }

    #[test]
    fn ime_commit_without_preedit_inserts() {
        let mut input = TextInput::with_text("ab");
        input.ime_event(ImeEvent::Commit("日本".into()));
        assert_eq!(input.text(), "ab日本");
    }

    #[test]
    fn ime_commit_after_focus_loss_inserts_once() {
        let mut input = TextInput::new();
        TextInputClient::focus_changed(&mut input, true);
        input.ime_event(ImeEvent::preedit("にほ"));
        TextInputClient::focus_changed(&mut input, false);
        // Focus loss discards the composition.
        assert_eq!(input.preedit, None);
        // A late commit is still applied exactly once.
        input.ime_event(ImeEvent::Commit("日本".into()));
        assert_eq!(input.text(), "日本");
    }

    #[test]
    fn ime_disabled_discards_preedit() {
        let mut input = TextInput::new();
        input.ime_event(ImeEvent::preedit("x"));
        input.ime_event(ImeEvent::Disabled);
        assert_eq!(input.preedit, None);
        assert_eq!(input.text(), "");
    }

    #[test]
    fn shift_selection_replaces_on_typing() {
        let mut input = TextInput::with_text("abc");
        let mut event = key(NamedKey::ArrowLeft);
        event.modifiers = Modifiers::SHIFT;
        input.key_event(&event);
        input.key_event(&event);
        assert_eq!(input.selection(), 1..3);
        input.text_event("X");
        assert_eq!(input.text(), "aX");
    }

    #[test]
    fn caret_rect_tracks_composition_for_candidate_window() {
        use rustui_render::scene::Scene;
        use rustui_render::text::SimpleTextSystem;

        let mut input = TextInput::with_text("ab");
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        let mut scene = Scene::default();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: Rect::new(0.0, 0.0, 200.0, 20.0),
            scale_factor: 1.0,
        };

        input.paint(&mut ctx, &[]);
        let idle = input.caret_rect;
        assert!(idle.x > 0.0, "the caret follows the two typed characters");

        // The preedit cursor at the start of the marked text keeps the caret
        // where composition began.
        input.ime_event(ImeEvent::preedit("かな").with_cursor(0..3));
        input.paint(&mut ctx, &[]);
        let composing = input.caret_rect;
        assert_eq!(composing.x, idle.x);

        // Committing advances the caret past the inserted text, and the IME
        // context reports the same rectangle for the candidate window.
        input.ime_event(ImeEvent::Commit("かな".into()));
        input.paint(&mut ctx, &[]);
        let committed = input.caret_rect;
        assert!(committed.x > idle.x);
        assert_eq!(input.ime_context().cursor_area, committed);
    }

    #[test]
    fn ime_context_reports_selection_and_caret() {
        let mut input = TextInput::with_text("hello");
        input.caret_rect = Rect::new(1.0, 2.0, 1.0, 10.0);
        let context = input.ime_context();
        assert!(!context.allowed);
        assert_eq!(context.cursor_area, Rect::new(1.0, 2.0, 1.0, 10.0));
        assert_eq!(context.surrounding_text.unwrap().selection, 5..5);
    }
}
