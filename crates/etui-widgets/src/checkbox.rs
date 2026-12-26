//! A checkbox.

use etui_core::accessibility::{AccessAction, AccessNode, Role};
use etui_core::event::{Event, EventResult, PointerButton, PointerKind};
use etui_core::geometry::{Constraints, Edges, Point, Size};
use etui_core::keyboard::{Key, NamedKey};
use etui_render::command::Path;

use crate::context::{EventCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A labeled checkbox.
pub struct Checkbox {
    label: String,
    checked: bool,
    on_change: Option<Box<dyn FnMut(bool)>>,
    hovered: bool,
    focused: bool,
    pressed: bool,
    enabled: bool,
    padding: Edges,
}

impl Checkbox {
    /// Creates a checkbox.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            checked: false,
            on_change: None,
            hovered: false,
            focused: false,
            pressed: false,
            enabled: true,
            padding: Edges::new(4.0, 0.0, 4.0, 0.0),
        }
    }

    /// Sets checked state.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Sets the change callback.
    #[must_use]
    pub fn on_change(mut self, callback: impl FnMut(bool) + 'static) -> Self {
        self.on_change = Some(Box::new(callback));
        self
    }

    /// Enables or disables the checkbox.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Returns current checked state.
    #[must_use]
    pub fn is_checked(&self) -> bool {
        self.checked
    }

    fn toggle(&mut self) {
        if !self.enabled {
            return;
        }
        self.checked = !self.checked;
        if let Some(cb) = &mut self.on_change {
            cb(self.checked);
        }
    }
}

impl Widget for Checkbox {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        _children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let style = ctx.theme.text_style();
        let metrics = ctx.text.measure(&self.label, &style, None);
        let box_size = 18.0;
        let gap = 10.0;
        let width = box_size + gap + metrics.size.width + self.padding.horizontal_sum();
        let height = (metrics.size.height.max(box_size) + self.padding.vertical_sum()).max(24.0);
        constraints.constrain(Size::new(width, height))
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        let box_size = 18.0;
        let gap = 10.0;
        let box_rect = etui_core::geometry::Rect::new(
            rect.x + self.padding.left,
            rect.y + (rect.height - box_size) / 2.0,
            box_size,
            box_size,
        );
        let border_color = if !self.enabled {
            ctx.theme.border
        } else if self.focused {
            ctx.theme.accent
        } else {
            ctx.theme.border
        };
        let fill = if self.checked {
            if self.enabled { ctx.theme.accent } else { ctx.theme.border }
        } else if self.hovered && self.enabled {
            ctx.theme.surface
        } else {
            ctx.theme.surface
        };
        let shape = Path::rounded_rect(box_rect, 4.0);
        ctx.painter.fill_path(&shape, fill);
        ctx.painter.stroke_path(&shape, if self.focused { 2.0 } else { 1.0 }, border_color);

        if self.checked {
            let mark = Path::new()
                .move_to(Point::new(box_rect.x + 4.0, box_rect.y + 9.0))
                .line_to(Point::new(box_rect.x + 7.5, box_rect.y + 12.5))
                .line_to(Point::new(box_rect.x + 14.0, box_rect.y + 5.5));
            let mark_color = if self.enabled { ctx.theme.accent_text } else { ctx.theme.muted_text };
            ctx.painter.stroke_path(&mark, 2.0, mark_color);
        }

        let text_color = if self.enabled { ctx.theme.text } else { ctx.theme.muted_text };
        let style = ctx.theme.text_style().with_color(text_color);
        let shaped = ctx.text.shape(&self.label, &style, None);
        let text_origin = Point::new(
            box_rect.x + box_size + gap,
            rect.y + (rect.height - shaped.metrics.size.height) / 2.0,
        );
        for run in shaped.runs() {
            ctx.painter.draw_text(text_origin, run);
        }
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        if !self.enabled {
            return EventResult::IGNORED;
        }
        match event {
            Event::Pointer(pointer) => match pointer.kind {
                PointerKind::Down if pointer.button == Some(PointerButton::Primary) => {
                    self.pressed = true;
                    let target = ctx.target;
                    ctx.request_focus(target);
                    ctx.capture_pointer();
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                PointerKind::Up if pointer.button == Some(PointerButton::Primary) => {
                    let was_pressed = self.pressed;
                    self.pressed = false;
                    ctx.release_pointer();
                    if was_pressed && ctx.rect.contains(pointer.position) {
                        self.toggle();
                    }
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                PointerKind::Move => {
                    let hovered = ctx.rect.contains(pointer.position);
                    if hovered != self.hovered {
                        self.hovered = hovered;
                        ctx.request_redraw();
                    }
                    if hovered || self.pressed {
                        EventResult::HANDLED
                    } else {
                        EventResult::IGNORED
                    }
                }
                PointerKind::Enter => {
                    self.hovered = true;
                    ctx.request_redraw();
                    EventResult::IGNORED
                }
                PointerKind::Leave => {
                    let changed = self.hovered || self.pressed;
                    self.hovered = false;
                    self.pressed = false;
                    if changed {
                        ctx.request_redraw();
                    }
                    EventResult::IGNORED
                }
                _ => EventResult::IGNORED,
            },
            Event::Keyboard(key)
                if key.is_pressed()
                    && (matches!(key.named(), Some(NamedKey::Enter | NamedKey::Space))
                        || matches!(&key.key, Key::Character(text) if text == " ")) =>
            {
                self.toggle();
                ctx.request_redraw();
                EventResult::HANDLED
            }
            _ => EventResult::IGNORED,
        }
    }

    fn focusable(&self) -> bool {
        self.enabled
    }

    fn focus_changed(&mut self, focused: bool) {
        self.focused = focused;
    }

    fn access_action(&mut self, ctx: &mut EventCtx<'_>, action: &AccessAction) -> EventResult {
        if !self.enabled {
            return EventResult::IGNORED;
        }
        match action {
            AccessAction::Click => {
                self.toggle();
                ctx.request_redraw();
                EventResult::HANDLED
            }
            AccessAction::Focus => {
                let target = ctx.target;
                ctx.request_focus(target);
                EventResult::HANDLED
            }
            _ => EventResult::IGNORED,
        }
    }

    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::Checkbox;
        node.label = Some(self.label.clone());
        node.value = Some(if self.checked { "checked".into() } else { "unchecked".into() });
        node.disabled = !self.enabled;
        if self.enabled {
            node.actions.push(AccessAction::Focus);
            node.actions.push(AccessAction::Click);
        }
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
    fn checkbox_toggles_and_exposes_accessibility() {
        let checkbox = WidgetNode::new(Checkbox::new("Enable"));
        let id = checkbox.id();
        let mut tree = WidgetTree::new(WidgetNode::new(crate::containers::Column::new(0.0)).child(checkbox));
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(200.0, 40.0), 1.0);

        fn find(node: &etui_core::accessibility::AccessNode, role: Role) -> Option<&etui_core::accessibility::AccessNode> {
            if node.role == role { return Some(node); }
            node.children.iter().find_map(|c| find(c, role))
        }

        let access = tree.accessibility_tree();
        let cb = find(&access, Role::Checkbox).expect("checkbox node");
        assert_eq!(cb.label.as_deref(), Some("Enable"));
        assert_eq!(cb.value.as_deref(), Some("unchecked"));

        let mut services = crate::context::EventServices::new();
        let outcome = tree.dispatch_accessibility(id, AccessAction::Click, &mut services);
        assert!(outcome.handled);

        let access = tree.accessibility_tree();
        let cb = find(&access, Role::Checkbox).expect("checkbox node");
        assert_eq!(cb.value.as_deref(), Some("checked"));
    }
}
