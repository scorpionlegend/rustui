//! A basic code editor widget (line numbers + simple syntax highlighting hooks).

use etui_core::accessibility::{AccessAction, AccessNode, Role};
use etui_core::color::Color;
use etui_core::cursor::CursorIcon;
use etui_core::event::{Event, EventResult, PointerButton, PointerKind};
use etui_core::geometry::{Constraints, Edges, Point, Rect, Size};
use etui_core::keyboard::{Key, NamedKey};
use etui_render::command::Path;

use crate::context::{EventCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyntaxKind { Normal, Keyword, String, Comment, Number }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub line: usize, // 0-based
    pub message: String,
}

/// Basic code editor state/widget.
pub struct CodeEditor {
    text: String,
    cursor: usize, // byte index
    focused: bool,
    hovered: bool,
    padding: Edges,
    min_lines: usize,
    language: String,
    diagnostics: Vec<Diagnostic>,
}

impl CodeEditor {
    #[must_use]
    pub fn new() -> Self {
        Self { text: String::new(), cursor: 0, focused: false, hovered: false, padding: Edges::all(8.0), min_lines: 8, language: "plain".into(), diagnostics: Vec::new() }
    }
    #[must_use] pub fn text(mut self, text: impl Into<String>) -> Self { self.text = text.into(); self.cursor = self.cursor.min(self.text.len()); self }
    #[must_use] pub fn language(mut self, lang: impl Into<String>) -> Self { self.language = lang.into(); self }
    #[must_use] pub fn diagnostics(mut self, diagnostics: Vec<Diagnostic>) -> Self { self.diagnostics = diagnostics; self }
    #[must_use] pub fn min_lines(mut self, lines: usize) -> Self { self.min_lines = lines.max(1); self }
    #[must_use] pub fn value(&self) -> &str { &self.text }
    pub fn set_text(&mut self, text: impl Into<String>) { self.text = text.into(); self.cursor = self.cursor.min(self.text.len()); }
    pub fn set_diagnostics(&mut self, diagnostics: Vec<Diagnostic>) { self.diagnostics = diagnostics; }

    fn insert_str(&mut self, s: &str) { self.text.insert_str(self.cursor, s); self.cursor += s.len(); }
    fn backspace(&mut self) { if self.cursor==0 {return;} let prev=self.text[..self.cursor].char_indices().last().map(|(i,_)|i).unwrap_or(0); self.text.replace_range(prev..self.cursor,""); self.cursor=prev; }
    fn delete(&mut self) { if self.cursor>=self.text.len(){return;} let mut it=self.text[self.cursor..].char_indices(); it.next(); let end=it.next().map(|(i,_)| self.cursor+i).unwrap_or(self.text.len()); self.text.replace_range(self.cursor..end,""); }
    fn move_left(&mut self) { if self.cursor==0 {return;} self.cursor=self.text[..self.cursor].char_indices().last().map(|(i,_)|i).unwrap_or(0); }
    fn move_right(&mut self) { if self.cursor>=self.text.len(){return;} let mut it=self.text[self.cursor..].char_indices(); it.next(); self.cursor=it.next().map(|(i,_)| self.cursor+i).unwrap_or(self.text.len()); }
    fn line_starts(text:&str)->Vec<usize>{ let mut s=vec![0]; for (i,ch) in text.char_indices(){ if ch=='\n'{s.push(i+1);} } s }
    fn current_line_col(&self)->(usize,usize){ let starts=Self::line_starts(&self.text); let line=starts.iter().rposition(|&s| s<=self.cursor).unwrap_or(0); (line, self.cursor-starts[line]) }
    fn move_vertical(&mut self, delta:isize){ let starts=Self::line_starts(&self.text); let (line,col)=self.current_line_col(); let new_line = if delta<0 { line.saturating_sub(delta.unsigned_abs()) } else { (line + delta as usize).min(starts.len().saturating_sub(1)) }; let start=starts[new_line]; let end=starts.get(new_line+1).map(|s| s.saturating_sub(1)).unwrap_or(self.text.len()); let line_len=(end-start); self.cursor = start + col.min(line_len); }
    fn lines(&self)->Vec<&str>{ if self.text.is_empty(){vec![""]} else { self.text.split('\n').collect() } }

    fn highlight_line<'a>(&self, line: &'a str) -> Vec<(SyntaxKind, &'a str)> {
        // very small tokenizer for Rust-like syntax
        let keywords = ["fn","let","mut","pub","struct","enum","impl","use","mod","if","else","match","return","for","while","loop","break","continue","true","false","self","Self"];
        let mut out = Vec::new();
        if line.trim_start().starts_with("//") { out.push((SyntaxKind::Comment, line)); return out; }
        let mut i = 0usize;
        let bytes = line.as_bytes();
        while i < bytes.len() {
            let ch = line[i..].chars().next().unwrap();
            let start = i;
            if ch == '"' {
                i += ch.len_utf8();
                while i < bytes.len() {
                    let c = line[i..].chars().next().unwrap();
                    i += c.len_utf8();
                    if c == '\\' && i < bytes.len() { let n=line[i..].chars().next().unwrap(); i+=n.len_utf8(); continue; }
                    if c == '"' { break; }
                }
                out.push((SyntaxKind::String, &line[start..i]));
            } else if ch.is_ascii_digit() {
                i += ch.len_utf8();
                while i < bytes.len() { let c=line[i..].chars().next().unwrap(); if c.is_ascii_alphanumeric() || c=='.' || c=='_' { i+=c.len_utf8(); } else { break; } }
                out.push((SyntaxKind::Number, &line[start..i]));
            } else if ch.is_alphabetic() || ch=='_' {
                i += ch.len_utf8();
                while i < bytes.len() { let c=line[i..].chars().next().unwrap(); if c.is_alphanumeric() || c=='_' { i+=c.len_utf8(); } else { break; } }
                let tok=&line[start..i];
                let kind = if keywords.contains(&tok) { SyntaxKind::Keyword } else { SyntaxKind::Normal };
                out.push((kind, tok));
            } else {
                i += ch.len_utf8();
                out.push((SyntaxKind::Normal, &line[start..i]));
            }
        }
        if out.is_empty() { out.push((SyntaxKind::Normal, "")); }
        out
    }

    fn color_for(kind: SyntaxKind, theme: &crate::theme::Theme) -> Color {
        match kind {
            SyntaxKind::Normal => theme.text,
            SyntaxKind::Keyword => theme.accent,
            SyntaxKind::String => Color::rgb(22, 163, 74),
            SyntaxKind::Comment => theme.muted_text,
            SyntaxKind::Number => Color::rgb(217, 119, 6),
        }
    }
}

impl Default for CodeEditor { fn default() -> Self { Self::new() } }

impl Widget for CodeEditor {
    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _children: &mut [WidgetNode], constraints: Constraints) -> Size {
        let style = ctx.theme.text_style();
        let line_h = ctx.text.measure("Mg", &style, None).size.height.max(16.0);
        let lines = self.lines().len().max(self.min_lines);
        constraints.constrain(Size::new(constraints.max.width.max(200.0).min(constraints.max.width), line_h * lines as f32 + self.padding.vertical_sum()))
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        let border = if self.focused { ctx.theme.accent } else { ctx.theme.border };
        let shape = Path::rounded_rect(rect, ctx.theme.radius);
        ctx.painter.fill_path(&shape, ctx.theme.surface);
        ctx.painter.stroke_path(&shape, if self.focused {2.0} else {1.0}, border);

        let style = ctx.theme.text_style();
        let line_h = ctx.text.measure("Mg", &style, None).size.height.max(16.0);
        let gutter_w = 36.0;
        let gutter = Rect::new(rect.x, rect.y, gutter_w, rect.height);
        ctx.painter.fill_rect(gutter, ctx.theme.background);
        let text_x = rect.x + gutter_w + self.padding.left;
        let mut y = rect.y + self.padding.top;
        let lines = self.lines();
        for (idx, line) in lines.iter().enumerate() {
            let ln = format!("{}", idx + 1);
            let ln_style = style.clone().with_color(ctx.theme.muted_text);
            let ln_shaped = ctx.text.shape(&ln, &ln_style, Some((gutter_w - 8.0).max(1.0)));
            for run in ln_shaped.runs() { ctx.painter.draw_text(Point::new(rect.x + 6.0, y), run); }

            let has_diag = self.diagnostics.iter().any(|d| d.line == idx);
            if has_diag {
                ctx.painter.fill_rect(Rect::new(text_x - 2.0, y, (rect.width - gutter_w - self.padding.horizontal_sum()).max(1.0), line_h), Color::rgb(254, 226, 226));
            }

            let mut x = text_x;
            for (kind, tok) in self.highlight_line(line) {
                let color = Self::color_for(kind, ctx.theme);
                let tstyle = style.clone().with_color(color);
                let shaped = ctx.text.shape(if tok.is_empty() { " " } else { tok }, &tstyle, None);
                for run in shaped.runs() { ctx.painter.draw_text(Point::new(x, y), run); }
                x += ctx.text.measure(if tok.is_empty() { " " } else { tok }, &tstyle, None).size.width;
            }
            y += line_h;
        }

        if self.focused {
            let (line_idx, col_bytes) = self.current_line_col();
            let starts = Self::line_starts(&self.text);
            let line_start = starts.get(line_idx).copied().unwrap_or(0);
            let line_end = starts.get(line_idx+1).map(|s| s.saturating_sub(1)).unwrap_or(self.text.len());
            let before = &self.text[line_start..(line_start + col_bytes).min(line_end)];
            let caret_x = text_x + ctx.text.measure(before, &style, None).size.width;
            let caret_y = rect.y + self.padding.top + line_idx as f32 * line_h;
            ctx.painter.fill_rect(Rect::new(caret_x, caret_y, 1.0, line_h), ctx.theme.text);
        }
    }

    fn event(&mut self, ctx: &mut EventCtx<'_>, _children: &mut [WidgetNode], event: &Event) -> EventResult {
        match event {
            Event::Pointer(pointer) => match pointer.kind {
                PointerKind::Down if pointer.button == Some(PointerButton::Primary) && ctx.rect.contains(pointer.position) => {
                    ctx.request_focus(ctx.target);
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
                    Some(NamedKey::Tab) => { self.insert_str("    "); ctx.request_redraw(); EventResult::HANDLED }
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
        node.label = Some("Code editor".into());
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
    fn code_editor_renders_and_sets_value() {
        let ed = WidgetNode::new(CodeEditor::new().language("rust").text("fn main() {}\n"));
        let mut tree = WidgetTree::new(ed);
        let theme = Theme::light(); let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(400.0, 200.0), 1.0);
        let access = tree.accessibility_tree();
        assert_eq!(access.role, Role::MultilineTextInput);
    }
}
