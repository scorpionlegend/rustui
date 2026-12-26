//! A radio button.

use etui_core::accessibility::{AccessAction, AccessNode, Role};
use etui_core::event::{Event, EventResult, PointerButton, PointerKind};
use etui_core::geometry::{Constraints, Edges, Point, Size};
use etui_core::keyboard::{Key, NamedKey};
use etui_render::command::Path;

use crate::context::{EventCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A labeled radio button (app manages group exclusivity).
pub struct RadioButton {
    label: String,
    selected: bool,
    on_select: Option<Box<dyn FnMut()>>,
    hovered: bool,
    focused: bool,
    pressed: bool,
    enabled: bool,
    padding: Edges,
}

impl RadioButton {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), selected: false, on_select: None, hovered: false, focused: false, pressed: false, enabled: true, padding: Edges::new(4.0,0.0,4.0,0.0) }
    }
    #[must_use] pub fn selected(mut self, selected: bool) -> Self { self.selected = selected; self }
    #[must_use] pub fn on_select(mut self, cb: impl FnMut() + 'static) -> Self { self.on_select = Some(Box::new(cb)); self }
    #[must_use] pub fn enabled(mut self, enabled: bool) -> Self { self.enabled = enabled; self }
    #[must_use] pub fn is_selected(&self) -> bool { self.selected }

    fn activate(&mut self) {
        if !self.enabled { return; }
        if !self.selected { self.selected = true; }
        if let Some(cb) = &mut self.on_select { cb(); }
    }
}

impl Widget for RadioButton {
    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _children: &mut [WidgetNode], constraints: Constraints) -> Size {
        let style = ctx.theme.text_style();
        let m = ctx.text.measure(&self.label, &style, None);
        let r = 9.0;
        constraints.constrain(Size::new(r*2.0 + 10.0 + m.size.width + self.padding.horizontal_sum(), (m.size.height.max(r*2.0) + self.padding.vertical_sum()).max(24.0)))
    }
    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        let r = 9.0;
        let cx = rect.x + self.padding.left + r;
        let cy = rect.y + rect.height / 2.0;
        let border = if !self.enabled { ctx.theme.border } else if self.focused { ctx.theme.accent } else { ctx.theme.border };
        let fill = if self.hovered && self.enabled { ctx.theme.surface } else { ctx.theme.background };
        // outer circle (approx with rounded rect path isn't available as circle; use path arc not present) -> use rounded rect square
        let outer = etui_core::geometry::Rect::new(cx-r, cy-r, r*2.0, r*2.0);
        let shape = Path::rounded_rect(outer, r);
        ctx.painter.fill_path(&shape, fill);
        ctx.painter.stroke_path(&shape, if self.focused {2.0} else {1.0}, border);
        if self.selected {
            let inner = etui_core::geometry::Rect::new(cx-4.0, cy-4.0, 8.0, 8.0);
            ctx.painter.fill_path(&Path::rounded_rect(inner, 4.0), if self.enabled { ctx.theme.accent } else { ctx.theme.muted_text });
        }
        let color = if self.enabled { ctx.theme.text } else { ctx.theme.muted_text };
        let style = ctx.theme.text_style().with_color(color);
        let shaped = ctx.text.shape(&self.label, &style, None);
        let o = Point::new(cx + r + 10.0, rect.y + (rect.height - shaped.metrics.size.height)/2.0);
        for run in shaped.runs() { ctx.painter.draw_text(o, run); }
    }
    fn event(&mut self, ctx: &mut EventCtx<'_>, _children: &mut [WidgetNode], event: &Event) -> EventResult {
        if !self.enabled { return EventResult::IGNORED; }
        match event {
            Event::Pointer(pointer) => match pointer.kind {
                PointerKind::Down if pointer.button == Some(PointerButton::Primary) => { self.pressed = true; ctx.request_focus(ctx.target); ctx.capture_pointer(); ctx.request_redraw(); EventResult::HANDLED }
                PointerKind::Up if pointer.button == Some(PointerButton::Primary) => { let was=self.pressed; self.pressed=false; ctx.release_pointer(); if was && ctx.rect.contains(pointer.position) { self.activate(); } ctx.request_redraw(); EventResult::HANDLED }
                PointerKind::Move => { let h=ctx.rect.contains(pointer.position); if h!=self.hovered {self.hovered=h; ctx.request_redraw();} if h||self.pressed {EventResult::HANDLED}else{EventResult::IGNORED} }
                PointerKind::Leave => { let c=self.hovered||self.pressed; self.hovered=false; self.pressed=false; if c {ctx.request_redraw();} EventResult::IGNORED }
                _ => EventResult::IGNORED,
            },
            Event::Keyboard(key) if key.is_pressed() && (matches!(key.named(), Some(NamedKey::Enter|NamedKey::Space)) || matches!(&key.key, Key::Character(t) if t==" ")) => { self.activate(); ctx.request_redraw(); EventResult::HANDLED }
            _ => EventResult::IGNORED,
        }
    }
    fn focusable(&self) -> bool { self.enabled }
    fn focus_changed(&mut self, focused: bool) { self.focused = focused; }
    fn access_action(&mut self, ctx: &mut EventCtx<'_>, action: &AccessAction) -> EventResult {
        match action {
            AccessAction::Click => { self.activate(); ctx.request_redraw(); EventResult::HANDLED }
            AccessAction::Focus => { ctx.request_focus(ctx.target); EventResult::HANDLED }
            _ => EventResult::IGNORED,
        }
    }
    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::RadioButton; node.label = Some(self.label.clone());
        node.value = Some(if self.selected {"selected".into()} else {"unselected".into()});
        node.disabled = !self.enabled;
        if self.enabled { node.actions.push(AccessAction::Focus); node.actions.push(AccessAction::Click); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::WidgetNode; use crate::tree::WidgetTree; use crate::theme::Theme;
    use etui_core::geometry::Size; use etui_render::text::SimpleTextSystem;
    #[test]
    fn radio_button_selects() {
        let rb = WidgetNode::new(RadioButton::new("A"));
        let id = rb.id();
        let mut tree = WidgetTree::new(WidgetNode::new(crate::containers::Column::new(0.0)).child(rb));
        let theme = Theme::light(); let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(200.0,40.0), 1.0);
        let mut services = crate::context::EventServices::new();
        let outcome = tree.dispatch_accessibility(id, AccessAction::Click, &mut services);
        assert!(outcome.handled);
        fn find(node:&etui_core::accessibility::AccessNode, role:Role)->Option<&etui_core::accessibility::AccessNode>{ if node.role==role {return Some(node);} node.children.iter().find_map(|c| find(c,role)) }
        let access = tree.accessibility_tree();
        assert_eq!(find(&access, Role::RadioButton).unwrap().value.as_deref(), Some("selected"));
    }
}
