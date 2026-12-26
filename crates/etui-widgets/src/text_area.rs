//! A plain multiline text area.

use etui_core::accessibility::{AccessAction, AccessNode, Role};
use etui_core::cursor::CursorIcon;
use etui_core::event::{Event, EventResult, PointerButton, PointerKind};
use etui_core::geometry::{Constraints, Edges, Point, Rect, Size};
use etui_core::keyboard::{Key, NamedKey};
use etui_render::command::Path;

use crate::context::{EventCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A basic multiline plain-text editor.
pub struct TextArea {
    text: String,
    placeholder: String,
    cursor: usize, // byte index
    focused: bool,
    hovered: bool,
    padding: Edges,
    min_lines: usize,
}

impl TextArea {
    #[must_use]
    pub fn new() -> Self {
        Self { text: String::new(), placeholder: String::new(), cursor: 0, focused: false, hovered: false, padding: Edges::all(8.0), min_lines: 4 }
    }
    #[must_use] pub fn placeholder(mut self, text: impl Into<String>) -> Self { self.placeholder = text.into(); self }
    #[must_use] pub fn text(mut self, text: impl Into<String>) -> Self { self.text = text.into(); self.cursor = self.text.len(); self }
    #[must_use] pub fn min_lines(mut self, lines: usize) -> Self { self.min_lines = lines.max(1); self }
    #[must_use] pub fn value(&self) -> &str { &self.text }
    pub fn set_text(&mut self, text: impl Into<String>) { self.text = text.into(); self.cursor = self.cursor.min(self.text.len()); }

    fn insert_str(&mut self, s: &str) {
        self.text.insert_str(self.cursor, s);
        self.cursor += s.len();
    }
    fn backspace(&mut self) {
        if self.cursor == 0 { return; }
        let prev = self.text[..self.cursor].char_indices().last().map(|(i,_)| i).unwrap_or(0);
        self.text.replace_range(prev..self.cursor, "");
        self.cursor = prev;
    }
    fn delete(&mut self) {
        if self.cursor >= self.text.len() { return; }
        let mut it = self.text[self.cursor..].char_indices();
        it.next();
        let end = it.next().map(|(i,_)| self.cursor + i).unwrap_or(self.text.len());
        self.text.replace_range(self.cursor..end, "");
    }
    fn move_left(&mut self) { if self.cursor==0 {return;} self.cursor = self.text[..self.cursor].char_indices().last().map(|(i,_)|i).unwrap_or(0); }
    fn move_right(&mut self) {
        if self.cursor >= self.text.len() { return; }
        let mut it = self.text[self.cursor..].char_indices();
        it.next();
        self.cursor = it.next().map(|(i,_)| self.cursor+i).unwrap_or(self.text.len());
    }
    fn line_starts(text: &str) -> Vec<usize> {
        let mut starts = vec![0usize];
        for (i,ch) in text.char_indices() { if ch == '\n' { starts.push(i+1); } }
        starts
    }
    fn current_line_col(&self) -> (usize, usize) {
        let starts = Self::line_starts(&self.text);
        let line = starts.iter().rposition(|&s| s <= self.cursor).unwrap_or(0);
        (line, self.cursor - starts[line])
    }
    fn move_vertical(&mut self, delta: isize) {
        let starts = Self::line_starts(&self.text);
        let (line, col) = self.current_line_col();
        let new_line = if delta < 0 { line.saturating_sub(delta.unsigned_abs()) } else { (line + delta as usize).min(starts.len().saturating_sub(1)) };
        let start = starts[new_line];
        let end = starts.get(new_line+1).map(|s| s.saturating_sub(1)).unwrap_or(self.text.len());
        let line_text = &self.text[start..end];
        let mut new_col = 0usize;
        let mut count = 0usize;
        for (i, ch) in line_text.char_indices() {
            if count == col { new_col = i; self.cursor = start + new_col; return; }
            new_col = i + ch.len_utf8();
            count += ch.len_utf8();
        }
        // col past end
        let line_len = line_text.len();
        self.cursor = start + col.min(line_len);
    }

    fn lines(&self) -> Vec<&str> { if self.text.is_empty() { vec![""] } else { self.text.split('\n').collect() } }
}

impl Default for TextArea { fn default() -> Self { Self::new() } }

impl Widget for TextArea {
    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _children: &mut [WidgetNode], constraints: Constraints) -> Size {
        let style = ctx.theme.text_style();
        let line_h = ctx.text.measure("Mg", &style, None).size.height.max(16.0);
        let lines = self.lines().len().max(self.min_lines);
        constraints.constrain(Size::new(constraints.max.width.max(120.0).min(constraints.max.width), line_h * lines as f32 + self.padding.vertical_sum()))
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        let border = if self.focused { ctx.theme.accent } else { ctx.theme.border };
        let shape = Path::rounded_rect(rect, ctx.theme.radius);
        ctx.painter.fill_path(&shape, ctx.theme.surface);
        ctx.painter.stroke_path(&shape, if self.focused {2.0} else {1.0}, border);

        let style = ctx.theme.text_style();
        let line_h = ctx.text.measure("Mg", &style, None).size.height.max(16.0);
        let x = rect.x + self.padding.left;
        let mut y = rect.y + self.padding.top;
        let display = if self.text.is_empty() && !self.focused { self.placeholder.as_str() } else { self.text.as_str() };
        let color = if self.text.is_empty() && !self.focused { ctx.theme.muted_text } else { ctx.theme.text };
        let text_style = style.clone().with_color(color);
        let lines: Vec<&str> = if display.is_empty() { vec![""] } else { display.split('\n').collect() };
        for line in &lines {
            let shaped = ctx.text.shape(if line.is_empty() { " " } else { line }, &text_style, Some((rect.width - self.padding.horizontal_sum()).max(1.0)));
            for run in shaped.runs() { ctx.painter.draw_text(Point::new(x,y), run); }
            y += line_h;
        }

        if self.focused {
            let (line_idx, col_bytes) = self.current_line_col();
            let starts = Self::line_starts(&self.text);
            let line_start = starts.get(line_idx).copied().unwrap_or(0);
            let line_end = starts.get(line_idx+1).map(|s| s.saturating_sub(1)).unwrap_or(self.text.len());
            let before = &self.text[line_start..(line_start + col_bytes).min(line_end)];
            let caret_x = x + ctx.text.measure(before, &style, None).size.width;
            let caret_y = rect.y + self.padding.top + line_idx as f32 * line_h;
            ctx.painter.fill_rect(Rect::new(caret_x, caret_y, 1.0, line_h), ctx.theme.text);
        }
    }

    fn event(&mut self, ctx: &mut EventCtx<'_>, _children: &mut [WidgetNode], event: &Event) -> EventResult {
        match event {
            Event::Pointer(pointer) => match pointer.kind {
                PointerKind::Down if pointer.button == Some(PointerButton::Primary) && ctx.rect.contains(pointer.position) => {
                    ctx.request_focus(ctx.target);
                    // rough caret placement: line only
                    let line_h = 16.0_f32;
                    let rel_y = (pointer.position.y - ctx.rect.y - self.padding.top).max(0.0);
                    let line = ((rel_y / line_h).floor() as usize).min(self.lines().len().saturating_sub(1));
                    let starts = Self::line_starts(&self.text);
                    let start = starts.get(line).copied().unwrap_or(0);
                    let end = starts.get(line+1).map(|s| s.saturating_sub(1)).unwrap_or(self.text.len());
                    self.cursor = start + self.text[start..end].len();
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                PointerKind::Move => {
                    let h = ctx.rect.contains(pointer.position);
                    if h { ctx.set_cursor(CursorIcon::Text); }
                    if h != self.hovered { self.hovered = h; ctx.request_redraw(); }
                    EventResult::IGNORED
                }
                PointerKind::Leave => { if self.hovered { self.hovered=false; ctx.request_redraw(); } EventResult::IGNORED }
                _ => EventResult::IGNORED,
            },
            Event::Keyboard(key) if self.focused && key.is_pressed() => {
                match key.named() {
                    Some(NamedKey::Enter) => { self.insert_str("\n"); ctx.request_redraw(); EventResult::HANDLED }
                    Some(NamedKey::Backspace) => { self.backspace(); ctx.request_redraw(); EventResult::HANDLED }
                    Some(NamedKey::Delete) => { self.delete(); ctx.request_redraw(); EventResult::HANDLED }
                    Some(NamedKey::ArrowLeft) => { self.move_left(); ctx.request_redraw(); EventResult::HANDLED }
                    Some(NamedKey::ArrowRight) => { self.move_right(); ctx.request_redraw(); EventResult::HANDLED }
                    Some(NamedKey::ArrowUp) => { self.move_vertical(-1); ctx.request_redraw(); EventResult::HANDLED }
                    Some(NamedKey::ArrowDown) => { self.move_vertical(1); ctx.request_redraw(); EventResult::HANDLED }
                    Some(NamedKey::Home) => { let (line, _) = self.current_line_col(); let starts=Self::line_starts(&self.text); self.cursor = starts[line]; ctx.request_redraw(); EventResult::HANDLED }
                    Some(NamedKey::End) => { let (line, _) = self.current_line_col(); let starts=Self::line_starts(&self.text); let end = starts.get(line+1).map(|s| s.saturating_sub(1)).unwrap_or(self.text.len()); self.cursor=end; ctx.request_redraw(); EventResult::HANDLED }
                    Some(NamedKey::Space) => { self.insert_str(" "); ctx.request_redraw(); EventResult::HANDLED }
                    _ => {
                        if let Key::Character(t) = &key.key { if !t.is_empty() && !key.modifiers.control() && !key.modifiers.alt() && !key.modifiers.super_key() { self.insert_str(t); ctx.request_redraw(); return EventResult::HANDLED; } }
                        EventResult::IGNORED
                    }
                }
            }
            _ => EventResult::IGNORED,
        }
    }

    fn focusable(&self) -> bool { true }
    fn focus_changed(&mut self, focused: bool) { self.focused = focused; }

    fn access_action(&mut self, ctx: &mut EventCtx<'_>, action: &AccessAction) -> EventResult {
        match action {
            AccessAction::Focus => { ctx.request_focus(ctx.target); EventResult::HANDLED }
            AccessAction::SetValue(v) => { self.set_text(v.clone()); ctx.request_redraw(); EventResult::HANDLED }
            _ => EventResult::IGNORED,
        }
    }

    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::MultilineTextInput;
        node.label = if self.placeholder.is_empty() { None } else { Some(self.placeholder.clone()) };
        node.value = Some(self.text.clone());
        node.actions.push(AccessAction::Focus);
        node.actions.push(AccessAction::SetValue(String::new()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::WidgetNode; use crate::tree::WidgetTree; use crate::theme::Theme;
    use etui_core::geometry::Size; use etui_render::text::SimpleTextSystem;
    #[test]
    fn text_area_sets_value_via_accessibility() {
        let ta = WidgetNode::new(TextArea::new().placeholder("Notes"));
        let id = ta.id();
        let mut tree = WidgetTree::new(WidgetNode::new(crate::containers::Column::new(0.0)).child(ta));
        let theme = Theme::light(); let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(300.0, 200.0), 1.0);
        let mut services = crate::context::EventServices::new();
        let outcome = tree.dispatch_accessibility(id, AccessAction::SetValue("hello\nworld".into()), &mut services);
        assert!(outcome.handled);
        fn find(node:&etui_core::accessibility::AccessNode, role:Role)->Option<&etui_core::accessibility::AccessNode>{ if node.role==role {return Some(node);} node.children.iter().find_map(|c| find(c,role)) }
        let access = tree.accessibility_tree();
        assert_eq!(find(&access, Role::MultilineTextInput).unwrap().value.as_deref(), Some("hello\nworld"));
    }
}
