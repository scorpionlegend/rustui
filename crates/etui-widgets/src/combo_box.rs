//! A value-holding combo box / select.

use etui_core::accessibility::{AccessAction, AccessNode, Role};
use etui_core::event::{Event, EventResult, PointerButton, PointerKind};
use etui_core::geometry::{Constraints, Edges, Point, Rect, Size};
use etui_core::keyboard::{Key, NamedKey};
use etui_render::command::Path;

use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A simple value-holding select/combo box.
pub struct ComboBox {
    options: Vec<String>,
    selected: Option<usize>,
    open: bool,
    hovered: bool,
    focused: bool,
    on_change: Option<Box<dyn FnMut(usize, &str)>>,
    padding: Edges,
}

impl ComboBox {
    /// Creates a combo box with options.
    #[must_use]
    pub fn new(options: Vec<String>) -> Self {
        Self {
            options,
            selected: None,
            open: false,
            hovered: false,
            focused: false,
            on_change: None,
            padding: Edges::new(8.0, 10.0, 8.0, 10.0),
        }
    }

    /// Sets selected index.
    #[must_use]
    pub fn selected(mut self, index: usize) -> Self {
        if index < self.options.len() {
            self.selected = Some(index);
        }
        self
    }

    /// Sets change callback.
    #[must_use]
    pub fn on_change(mut self, callback: impl FnMut(usize, &str) + 'static) -> Self {
        self.on_change = Some(Box::new(callback));
        self
    }

    /// Selected index.
    #[must_use]
    pub fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    /// Selected value.
    #[must_use]
    pub fn value(&self) -> Option<&str> {
        self.selected.and_then(|i| self.options.get(i)).map(String::as_str)
    }

    fn select(&mut self, index: usize) {
        if index >= self.options.len() {
            return;
        }
        self.selected = Some(index);
        if let Some(cb) = &mut self.on_change {
            cb(index, &self.options[index]);
        }
    }

    fn trigger_height(&self, text_height: f32) -> f32 {
        (text_height + self.padding.vertical_sum()).max(32.0)
    }

    fn option_height(&self, text_height: f32) -> f32 {
        (text_height + 10.0).max(28.0)
    }
}

impl Widget for ComboBox {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        _children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let style = ctx.theme.text_style();
        let mut max_text_w: f32 = 80.0;
        let mut text_h: f32 = 16.0;
        let label = self.value().unwrap_or("Select...");
        for s in self.options.iter().map(String::as_str).chain(std::iter::once(label)) {
            let m = ctx.text.measure(s, &style, None);
            max_text_w = max_text_w.max(m.size.width);
            text_h = text_h.max(m.size.height);
        }
        let trigger_h = self.trigger_height(text_h);
        let list_h = if self.open {
            self.options.len() as f32 * self.option_height(text_h)
        } else {
            0.0
        };
        constraints.constrain(Size::new(
            max_text_w + self.padding.horizontal_sum() + 24.0,
            trigger_h + list_h,
        ))
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        let style = ctx.theme.text_style();
        let text_h = 16.0_f32.max(style.size);
        let trigger_h = self.trigger_height(text_h);
        let trigger = Rect::new(rect.x, rect.y, rect.width, trigger_h);
        let bg = if self.hovered { ctx.theme.surface } else { ctx.theme.background };
        let border = if self.focused { ctx.theme.accent } else { ctx.theme.border };
        let shape = Path::rounded_rect(trigger, ctx.theme.radius);
        ctx.painter.fill_path(&shape, bg);
        ctx.painter.stroke_path(&shape, if self.focused { 2.0 } else { 1.0 }, border);

        let label = self.value().unwrap_or("Select...").to_string();
        let color = if self.selected.is_some() { ctx.theme.text } else { ctx.theme.muted_text };
        let shaped = ctx.text.shape(&label, &style.clone().with_color(color), Some((trigger.width - self.padding.horizontal_sum() - 20.0).max(1.0)));
        let origin = Point::new(trigger.x + self.padding.left, trigger.y + (trigger_h - shaped.metrics.size.height) / 2.0);
        for run in shaped.runs() {
            ctx.painter.draw_text(origin, run);
        }
        // chevron
        let cx = trigger.x + trigger.width - 14.0;
        let cy = trigger.y + trigger_h / 2.0;
        let chev = Path::new().move_to(Point::new(cx - 4.0, cy - 2.0)).line_to(Point::new(cx, cy + 2.0)).line_to(Point::new(cx + 4.0, cy - 2.0));
        ctx.painter.stroke_path(&chev, 1.5, ctx.theme.muted_text);

        if !self.open {
            return;
        }
        let option_h = self.option_height(text_h);
        for (i, opt) in self.options.iter().enumerate() {
            let or = Rect::new(rect.x, trigger.y + trigger_h + i as f32 * option_h, rect.width, option_h);
            let selected = self.selected == Some(i);
            let fill = if selected { ctx.theme.accent.with_alpha(40) } else { ctx.theme.surface };
            ctx.painter.fill_rect(or, fill);
            ctx.painter.stroke_rect(or, 1.0, ctx.theme.border);
            let shaped = ctx.text.shape(opt, &style.clone().with_color(ctx.theme.text), Some((or.width - 20.0).max(1.0)));
            let o = Point::new(or.x + self.padding.left, or.y + (option_h - shaped.metrics.size.height) / 2.0);
            for run in shaped.runs() {
                ctx.painter.draw_text(o, run);
            }
        }
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        let rect = ctx.rect;
        let style_h = 16.0;
        let trigger_h = self.trigger_height(style_h);
        let trigger = Rect::new(rect.x, rect.y, rect.width, trigger_h);
        match event {
            Event::Pointer(pointer) => match pointer.kind {
                PointerKind::Down if pointer.button == Some(PointerButton::Primary) => {
                    if trigger.contains(pointer.position) {
                        self.open = !self.open;
                        ctx.request_focus(ctx.target);
                        ctx.request_redraw();
                        return EventResult::HANDLED;
                    }
                    if self.open {
                        let option_h = self.option_height(style_h);
                        for i in 0..self.options.len() {
                            let or = Rect::new(rect.x, trigger.y + trigger_h + i as f32 * option_h, rect.width, option_h);
                            if or.contains(pointer.position) {
                                self.select(i);
                                self.open = false;
                                ctx.request_redraw();
                                return EventResult::HANDLED;
                            }
                        }
                        self.open = false;
                        ctx.request_redraw();
                    }
                    EventResult::IGNORED
                }
                PointerKind::Move => {
                    let hovered = rect.contains(pointer.position);
                    if hovered != self.hovered {
                        self.hovered = hovered;
                        ctx.request_redraw();
                    }
                    EventResult::IGNORED
                }
                PointerKind::Leave => {
                    if self.hovered {
                        self.hovered = false;
                        ctx.request_redraw();
                    }
                    EventResult::IGNORED
                }
                _ => EventResult::IGNORED,
            },
            Event::Keyboard(key) if key.is_pressed() => {
                match key.named() {
                    Some(NamedKey::Enter | NamedKey::Space) => {
                        self.open = !self.open;
                        ctx.request_redraw();
                        EventResult::HANDLED
                    }
                    Some(NamedKey::Escape) if self.open => {
                        self.open = false;
                        ctx.request_redraw();
                        EventResult::HANDLED
                    }
                    Some(NamedKey::ArrowDown) => {
                        let next = self.selected.map(|i| (i + 1).min(self.options.len().saturating_sub(1))).unwrap_or(0);
                        if !self.options.is_empty() { self.select(next); self.open = true; ctx.request_redraw(); }
                        EventResult::HANDLED
                    }
                    Some(NamedKey::ArrowUp) => {
                        let next = self.selected.map(|i| i.saturating_sub(1)).unwrap_or(0);
                        if !self.options.is_empty() { self.select(next); self.open = true; ctx.request_redraw(); }
                        EventResult::HANDLED
                    }
                    _ => EventResult::IGNORED,
                }
            }
            _ => EventResult::IGNORED,
        }
    }

    fn focusable(&self) -> bool { true }

    fn focus_changed(&mut self, focused: bool) { self.focused = focused; if !focused { self.open = false; } }

    fn access_action(&mut self, ctx: &mut EventCtx<'_>, action: &AccessAction) -> EventResult {
        match action {
            AccessAction::Click => { self.open = !self.open; ctx.request_redraw(); EventResult::HANDLED }
            AccessAction::Focus => { ctx.request_focus(ctx.target); EventResult::HANDLED }
            _ => EventResult::IGNORED,
        }
    }

    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::ComboBox;
        node.label = Some(self.value().unwrap_or("Select...").to_string());
        node.value = self.value().map(str::to_string);
        node.actions.push(AccessAction::Focus);
        node.actions.push(AccessAction::Click);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::WidgetNode;
    use crate::tree::WidgetTree;
    use crate::theme::Theme;
    use etui_core::geometry::Size;
    use etui_render::text::SimpleTextSystem;

    #[test]
    fn combo_box_selects_and_exposes_value() {
        let combo = WidgetNode::new(ComboBox::new(vec!["One".into(), "Two".into()]).selected(1));
        let id = combo.id();
        let mut tree = WidgetTree::new(WidgetNode::new(crate::containers::Column::new(0.0)).child(combo));
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(200.0, 200.0), 1.0);

        fn find(node: &etui_core::accessibility::AccessNode, role: Role) -> Option<&etui_core::accessibility::AccessNode> {
            if node.role == role { return Some(node); }
            node.children.iter().find_map(|c| find(c, role))
        }

        let access = tree.accessibility_tree();
        let cb = find(&access, Role::ComboBox).expect("combobox");
        assert_eq!(cb.value.as_deref(), Some("Two"));

        let mut services = crate::context::EventServices::new();
        let outcome = tree.dispatch_accessibility(id, AccessAction::Click, &mut services);
        assert!(outcome.handled);
    }
}
