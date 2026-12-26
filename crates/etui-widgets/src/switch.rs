//! A toggle switch.

use etui_core::accessibility::{AccessAction, AccessNode, Role};
use etui_core::event::{Event, EventResult, PointerButton, PointerKind};
use etui_core::geometry::{Constraints, Edges, Point, Size};
use etui_core::keyboard::{Key, NamedKey};
use etui_render::command::Path;

use crate::context::{EventCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A labeled on/off switch.
pub struct Switch {
    label: String,
    on: bool,
    on_change: Option<Box<dyn FnMut(bool)>>,
    hovered: bool,
    focused: bool,
    pressed: bool,
    enabled: bool,
    padding: Edges,
}

impl Switch {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), on: false, on_change: None, hovered: false, focused: false, pressed: false, enabled: true, padding: Edges::new(4.0,0.0,4.0,0.0) }
    }
    #[must_use] pub fn on(mut self, on: bool) -> Self { self.on = on; self }
    #[must_use] pub fn on_change(mut self, cb: impl FnMut(bool) + 'static) -> Self { self.on_change = Some(Box::new(cb)); self }
    #[must_use] pub fn enabled(mut self, enabled: bool) -> Self { self.enabled = enabled; self }
    #[must_use] pub fn is_on(&self) -> bool { self.on }

    fn toggle(&mut self) {
        if !self.enabled { return; }
        self.on = !self.on;
        if let Some(cb) = &mut self.on_change { cb(self.on); }
    }
}

impl Widget for Switch {
    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _children: &mut [WidgetNode], constraints: Constraints) -> Size {
        let style = ctx.theme.text_style();
        let m = ctx.text.measure(&self.label, &style, None);
        let (w,h) = (36.0, 20.0);
        constraints.constrain(Size::new(w + 10.0 + m.size.width + self.padding.horizontal_sum(), (m.size.height.max(h) + self.padding.vertical_sum()).max(24.0)))
    }
    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        let (w,h) = (36.0, 20.0);
        let track = etui_core::geometry::Rect::new(rect.x + self.padding.left, rect.y + (rect.height-h)/2.0, w, h);
        let track_fill = if self.on { if self.enabled {ctx.theme.accent} else {ctx.theme.border} } else { ctx.theme.border };
        let track_shape = Path::rounded_rect(track, h/2.0);
        ctx.painter.fill_path(&track_shape, track_fill);
        if self.focused { ctx.painter.stroke_path(&track_shape, 2.0, ctx.theme.accent); }
        let knob_r = 7.0;
        let knob_x = if self.on { track.x + w - knob_r - 3.0 } else { track.x + knob_r + 3.0 };
        let knob_y = track.y + h/2.0;
        let knob = etui_core::geometry::Rect::new(knob_x-knob_r, knob_y-knob_r, knob_r*2.0, knob_r*2.0);
        ctx.painter.fill_path(&Path::rounded_rect(knob, knob_r), ctx.theme.accent_text);
        let color = if self.enabled { ctx.theme.text } else { ctx.theme.muted_text };
        let style = ctx.theme.text_style().with_color(color);
        let shaped = ctx.text.shape(&self.label, &style, None);
        let o = Point::new(track.x + w + 10.0, rect.y + (rect.height - shaped.metrics.size.height)/2.0);
        for run in shaped.runs() { ctx.painter.draw_text(o, run); }
    }
    fn event(&mut self, ctx: &mut EventCtx<'_>, _children: &mut [WidgetNode], event: &Event) -> EventResult {
        if !self.enabled { return EventResult::IGNORED; }
        match event {
            Event::Pointer(pointer) => match pointer.kind {
                PointerKind::Down if pointer.button == Some(PointerButton::Primary) => { self.pressed=true; ctx.request_focus(ctx.target); ctx.capture_pointer(); ctx.request_redraw(); EventResult::HANDLED }
                PointerKind::Up if pointer.button == Some(PointerButton::Primary) => { let was=self.pressed; self.pressed=false; ctx.release_pointer(); if was && ctx.rect.contains(pointer.position) { self.toggle(); } ctx.request_redraw(); EventResult::HANDLED }
                PointerKind::Move => { let h=ctx.rect.contains(pointer.position); if h!=self.hovered {self.hovered=h; ctx.request_redraw();} if h||self.pressed {EventResult::HANDLED}else{EventResult::IGNORED} }
                PointerKind::Leave => { let c=self.hovered||self.pressed; self.hovered=false; self.pressed=false; if c {ctx.request_redraw();} EventResult::IGNORED }
                _ => EventResult::IGNORED,
            },
            Event::Keyboard(key) if key.is_pressed() && (matches!(key.named(), Some(NamedKey::Enter|NamedKey::Space)) || matches!(&key.key, Key::Character(t) if t==" ")) => { self.toggle(); ctx.request_redraw(); EventResult::HANDLED }
            _ => EventResult::IGNORED,
        }
    }
    fn focusable(&self) -> bool { self.enabled }
    fn focus_changed(&mut self, focused: bool) { self.focused = focused; }
    fn access_action(&mut self, ctx: &mut EventCtx<'_>, action: &AccessAction) -> EventResult {
        match action {
            AccessAction::Click => { self.toggle(); ctx.request_redraw(); EventResult::HANDLED }
            AccessAction::Focus => { ctx.request_focus(ctx.target); EventResult::HANDLED }
            _ => EventResult::IGNORED,
        }
    }
    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::Switch; node.label = Some(self.label.clone());
        node.value = Some(if self.on {"on".into()} else {"off".into()});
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
    fn switch_toggles() {
        let sw = WidgetNode::new(Switch::new("Wifi"));
        let id = sw.id();
        let mut tree = WidgetTree::new(WidgetNode::new(crate::containers::Column::new(0.0)).child(sw));
        let theme = Theme::light(); let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(200.0,40.0), 1.0);
        let mut services = crate::context::EventServices::new();
        let outcome = tree.dispatch_accessibility(id, AccessAction::Click, &mut services);
        assert!(outcome.handled);
        fn find(node:&etui_core::accessibility::AccessNode, role:Role)->Option<&etui_core::accessibility::AccessNode>{ if node.role==role {return Some(node);} node.children.iter().find_map(|c| find(c,role)) }
        let access = tree.accessibility_tree();
        assert_eq!(find(&access, Role::Switch).unwrap().value.as_deref(), Some("on"));
    }
}
