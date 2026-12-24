//! A push button.

use rustui_core::accessibility::{AccessAction, AccessNode, Role};
use rustui_core::event::{Event, EventResult, PointerButton, PointerKind};
use rustui_core::geometry::{Constraints, Edges, Point, Size};
use rustui_core::keyboard::{Key, NamedKey};
use rustui_render::command::Path;

use crate::context::{EventCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A clickable button with a text label.
pub struct Button {
    label: String,
    on_click: Option<Box<dyn FnMut()>>,
    pressed: bool,
    hovered: bool,
    focused: bool,
    padding: Edges,
    enabled: bool,
}

impl Button {
    /// Creates a button.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            on_click: None,
            pressed: false,
            hovered: false,
            focused: false,
            padding: Edges::new(10.0, 16.0, 10.0, 16.0),
            enabled: true,
        }
    }

    /// Sets the click callback.
    #[must_use]
    pub fn on_click(mut self, callback: impl FnMut() + 'static) -> Self {
        self.on_click = Some(Box::new(callback));
        self
    }

    /// Sets inner padding.
    #[must_use]
    pub fn padding(mut self, padding: Edges) -> Self {
        self.padding = padding;
        self
    }

    /// Enables or disables the button. A disabled button ignores input.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn activate(&mut self) {
        if let Some(callback) = &mut self.on_click {
            callback();
        }
    }
}

impl Widget for Button {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        _children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let style = ctx.theme.text_style();
        let metrics = ctx.text.measure(&self.label, &style, None);
        let size = Size::new(
            metrics.size.width + self.padding.horizontal_sum(),
            (metrics.size.height + self.padding.vertical_sum()).max(32.0),
        );
        constraints.constrain(size)
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        let background = if !self.enabled {
            ctx.theme.border
        } else if self.pressed {
            ctx.theme.accent.with_alpha(190)
        } else if self.hovered {
            ctx.theme.accent.with_alpha(225)
        } else {
            ctx.theme.accent
        };
        let shape = Path::rounded_rect(rect, ctx.theme.radius);
        ctx.painter.fill_path(&shape, background);
        if self.focused {
            ctx.painter.stroke_path(&shape, 2.0, ctx.theme.accent_text);
        }

        let text_color = if self.enabled {
            ctx.theme.accent_text
        } else {
            ctx.theme.muted_text
        };
        let style = ctx.theme.text_style().with_color(text_color);
        let shaped = ctx.text.shape(
            &self.label,
            &style,
            Some((rect.width - self.padding.horizontal_sum()).max(1.0)),
        );
        let text_size = shaped.metrics.size;
        let origin = Point::new(
            rect.x + (rect.width - text_size.width) / 2.0,
            rect.y + (rect.height - text_size.height) / 2.0,
        );
        for run in shaped.runs() {
            ctx.painter.draw_text(origin, run);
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
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                PointerKind::Up if pointer.button == Some(PointerButton::Primary) => {
                    let was_pressed = self.pressed;
                    self.pressed = false;
                    if was_pressed && ctx.rect.contains(pointer.position) {
                        self.activate();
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
                    EventResult::IGNORED
                }
                PointerKind::Enter => {
                    self.hovered = true;
                    ctx.request_redraw();
                    EventResult::IGNORED
                }
                PointerKind::Leave => {
                    self.hovered = false;
                    self.pressed = false;
                    ctx.request_redraw();
                    EventResult::IGNORED
                }
                _ => EventResult::IGNORED,
            },
            Event::Keyboard(key)
                if key.is_pressed()
                    && (matches!(key.named(), Some(NamedKey::Enter | NamedKey::Space))
                        || matches!(&key.key, Key::Character(text) if text == " ")) =>
            {
                self.activate();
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
                self.activate();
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
        node.role = Role::Button;
        node.label = Some(self.label.clone());
        node.disabled = !self.enabled;
        if self.enabled {
            node.actions.push(AccessAction::Focus);
            node.actions.push(AccessAction::Click);
        }
    }
}
