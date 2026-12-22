//! Overlay and anchored popup containers.

use rustui_core::accessibility::Role;
use rustui_core::color::Color;
use rustui_core::event::{Event, EventResult};
use rustui_core::geometry::{Constraints, Edges, Point, Rect, Size};
use rustui_core::keyboard::NamedKey;

use crate::containers::{Align, Justify};
use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// Overlays children on top of a rectangle.
///
/// Each child is aligned inside the inset area: `align` positions it on the
/// horizontal axis and `justify` on the vertical one. An optional scrim fills
/// the rectangle first, dimming whatever is painted beneath.
///
/// ```
/// use rustui_core::geometry::{Constraints, Size};
/// use rustui_render::text::SimpleTextSystem;
/// use rustui_widgets::{Align, Justify, Label, Overlay, Theme, WidgetNode};
///
/// let mut overlay = WidgetNode::new(Overlay::new().justify(Justify::End).align(Align::End))
///     .child(WidgetNode::new(Label::new("toast")));
/// let theme = Theme::light();
/// let mut text = SimpleTextSystem::default();
/// overlay.measure(&mut rustui_widgets::MeasureCtx { text: &mut text, theme: &theme }, Constraints::loose(Size::new(200.0, 100.0)));
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Overlay {
    justify: Justify,
    align: Align,
    inset: Edges,
    scrim: Option<Color>,
    rect: Rect,
}

impl Overlay {
    /// An overlay with children at the top-left.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets vertical placement.
    #[must_use]
    pub fn justify(mut self, justify: Justify) -> Self {
        self.justify = justify;
        self
    }

    /// Sets horizontal placement.
    #[must_use]
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Insets the alignment area.
    #[must_use]
    pub fn inset(mut self, inset: Edges) -> Self {
        self.inset = inset;
        self
    }

    /// Paints a scrim over the rectangle.
    #[must_use]
    pub fn scrim(mut self, color: Color) -> Self {
        self.scrim = Some(color);
        self
    }
}

impl Widget for Overlay {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let inner = constraints.deflate(self.inset);
        let mut content = Size::ZERO;
        for child in children {
            content = content.max(child.measure(ctx, inner));
        }
        let width = if constraints.max.width.is_finite() {
            constraints.max.width
        } else {
            content.width + self.inset.horizontal_sum()
        };
        let height = if constraints.max.height.is_finite() {
            constraints.max.height
        } else {
            content.height + self.inset.vertical_sum()
        };
        constraints.constrain(Size::new(width, height))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        self.rect = rect;
        let inner = rect.inset(self.inset);
        for child in children {
            let measured = child.measured_size();
            let width = match self.align {
                Align::Stretch => inner.width,
                _ => measured.width.min(inner.width),
            };
            let height = measured.height.min(inner.height);
            let x = match self.align {
                Align::Start | Align::Stretch => inner.x,
                Align::Center => inner.x + (inner.width - width) / 2.0,
                Align::End => inner.right() - width,
            };
            let y = match self.justify {
                Justify::End => inner.bottom() - height,
                Justify::Center
                | Justify::SpaceBetween
                | Justify::SpaceAround
                | Justify::SpaceEvenly => inner.y + (inner.height - height) / 2.0,
                Justify::Start => inner.y,
            };
            child.layout(ctx, Rect::new(x, y, width, height));
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        if let Some(scrim) = self.scrim {
            ctx.painter.fill_rect(self.rect, scrim);
        }
    }

    fn clip_children(&self) -> Option<Rect> {
        Some(self.rect)
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Panel;
    }
}

/// Shows one child anchored next to a rectangle, like a dropdown or tooltip.
///
/// While open the child is placed beside `anchor` and clamped inside the popup
/// rectangle. Pointer presses outside the child and Escape close it.
///
/// ```
/// use rustui_core::geometry::{Rect, Size};
/// use rustui_widgets::{Popup, WidgetNode};
/// use rustui_widgets::Label;
///
/// let popup = WidgetNode::new(
///     Popup::new(Rect::new(10.0, 10.0, 20.0, 20.0)).open(true),
/// ).child(WidgetNode::new(Label::new("menu")));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Popup {
    anchor: Rect,
    open: bool,
    justify: Justify,
    align: Align,
    offset: f32,
    margin: f32,
    rect: Rect,
    child_rect: Rect,
}

impl Popup {
    /// A popup anchored to `anchor`, initially closed.
    #[must_use]
    pub fn new(anchor: Rect) -> Self {
        Self {
            anchor,
            open: false,
            justify: Justify::Start,
            align: Align::Start,
            offset: 4.0,
            margin: 4.0,
            rect: Rect::ZERO,
            child_rect: Rect::ZERO,
        }
    }

    /// Sets whether the popup is shown.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Places the child above the anchor instead of below.
    #[must_use]
    pub fn above(mut self) -> Self {
        self.justify = Justify::End;
        self
    }

    /// Sets horizontal alignment relative to the anchor.
    #[must_use]
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Sets the gap between the anchor and the child.
    #[must_use]
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }

    /// Moves the anchor rectangle.
    pub fn set_anchor(&mut self, anchor: Rect) {
        self.anchor = anchor;
    }

    /// Whether the popup is shown.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Shows or hides the popup.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Hides the popup.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// The rectangle assigned to the child on the last layout.
    #[must_use]
    pub fn child_rect(&self) -> Rect {
        self.child_rect
    }

    fn place(&self, measured: Size) -> Rect {
        let width = measured.width.min(self.rect.width.max(0.0));
        let height = measured.height.min(self.rect.height.max(0.0));
        let x = match self.align {
            Align::Start | Align::Stretch => self.anchor.x,
            Align::Center => self.anchor.x + (self.anchor.width - width) / 2.0,
            Align::End => self.anchor.right() - width,
        };
        let y = match self.justify {
            Justify::End => self.anchor.y - height - self.offset,
            Justify::Center => self.anchor.y + (self.anchor.height - height) / 2.0,
            _ => self.anchor.bottom() + self.offset,
        };
        let min_x = self.rect.x + self.margin;
        let min_y = self.rect.y + self.margin;
        let max_x = (self.rect.right() - self.margin - width).max(min_x);
        let max_y = (self.rect.bottom() - self.margin - height).max(min_y);
        Rect::new(x.clamp(min_x, max_x), y.clamp(min_y, max_y), width, height)
    }
}

impl Widget for Popup {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        for child in children {
            child.measure(ctx, Constraints::loose(constraints.max));
        }
        let width = if constraints.max.width.is_finite() {
            constraints.max.width
        } else {
            constraints.min.width
        };
        let height = if constraints.max.height.is_finite() {
            constraints.max.height
        } else {
            constraints.min.height
        };
        constraints.constrain(Size::new(width, height))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        self.rect = rect;
        for child in children {
            if self.open {
                self.child_rect = self.place(child.measured_size());
                child.layout(ctx, self.child_rect);
            } else {
                self.child_rect = Rect::ZERO;
                child.layout(ctx, Rect::ZERO);
            }
        }
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        if !self.open {
            return EventResult::IGNORED;
        }
        match event {
            Event::Keyboard(key)
                if key.is_pressed() && key.named() == Some(NamedKey::Escape) =>
            {
                self.open = false;
                ctx.request_redraw();
                EventResult::HANDLED
            }
            Event::Pointer(pointer)
                if pointer.kind == rustui_core::event::PointerKind::Down
                    && !self.child_rect.contains(pointer.position) =>
            {
                self.open = false;
                ctx.request_redraw();
                EventResult::HANDLED
            }
            _ => EventResult::IGNORED,
        }
    }

    fn clip_children(&self) -> Option<Rect> {
        Some(self.rect)
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Dialog;
    }
}

/// An anchoring point in window coordinates.
#[must_use]
pub fn anchor_at(position: Point, size: Size) -> Rect {
    Rect::new(position.x, position.y, size.width, size.height)
}

#[cfg(test)]
mod tests {
    use rustui_render::text::SimpleTextSystem;

    use super::*;
    use crate::label::Label;
    use crate::theme::Theme;

    fn measure_and_layout(root: &mut WidgetNode, max: Size) {
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        {
            let mut ctx = MeasureCtx {
                text: &mut text,
                theme: &theme,
            };
            root.measure(&mut ctx, Constraints::loose(max));
        }
        let mut ctx = LayoutCtx {
            text: &mut text,
            theme: &theme,
            scale_factor: 1.0,
        };
        root.layout(&mut ctx, Rect::new(0.0, 0.0, max.width, max.height));
    }

    #[test]
    fn overlay_alignment_positions_children() {
        let mut root = WidgetNode::new(
            Overlay::new()
                .justify(Justify::End)
                .align(Align::End)
                .inset(Edges::all(10.0)),
        )
        .child(WidgetNode::new(Label::new("x")));
        measure_and_layout(&mut root, Size::new(100.0, 80.0));
        let child = root.children()[0].rect();
        assert!((child.right() - 90.0).abs() < 0.01);
        assert!((child.bottom() - 70.0).abs() < 0.01);
    }

    #[test]
    fn overlay_centers_children() {
        let mut root = WidgetNode::new(Overlay::new().justify(Justify::Center).align(Align::Center))
            .child(WidgetNode::new(Label::new("x")));
        measure_and_layout(&mut root, Size::new(100.0, 80.0));
        let child = root.children()[0].rect();
        assert!((child.center().x - 50.0).abs() < 0.01);
        assert!((child.center().y - 40.0).abs() < 0.01);
    }

    #[test]
    fn overlay_scrim_paints_first() {
        use rustui_core::color::Color;
        use rustui_render::scene::{PaintCommand, Scene};

        let mut root = WidgetNode::new(Overlay::new().scrim(Color::BLACK));
        measure_and_layout(&mut root, Size::new(10.0, 10.0));
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: Rect::new(0.0, 0.0, 10.0, 10.0),
            scale_factor: 1.0,
        };
        root.widget_mut().paint(&mut ctx, &[]);
        assert!(matches!(scene.commands()[0], PaintCommand::FillRect { color: Color::BLACK, .. }));
    }

    #[test]
    fn popup_places_child_below_the_anchor() {
        let mut root = WidgetNode::new(
            Popup::new(Rect::new(20.0, 20.0, 30.0, 10.0)).open(true),
        )
        .child(WidgetNode::new(Label::new("menu")));
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        let child = root.children()[0].rect();
        assert!(child.y >= 30.0);
        assert!(child.x >= 20.0);
    }

    #[test]
    fn popup_above_places_child_over_the_anchor() {
        let mut root = WidgetNode::new(
            Popup::new(Rect::new(20.0, 60.0, 30.0, 10.0))
                .open(true)
                .above(),
        )
        .child(WidgetNode::new(Label::new("menu")));
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        assert!(root.children()[0].rect().bottom() <= 60.0);
    }

    #[test]
    fn popup_is_clamped_inside_the_widget() {
        let mut root = WidgetNode::new(
            Popup::new(Rect::new(190.0, 190.0, 10.0, 10.0)).open(true),
        )
        .child(WidgetNode::new(Label::new("a wide menu entry")));
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        let child = root.children()[0].rect();
        assert!(child.right() <= 200.0);
        assert!(child.bottom() <= 200.0);
    }

    #[test]
    fn closed_popup_lays_child_out_at_zero() {
        let mut root = WidgetNode::new(Popup::new(Rect::new(10.0, 10.0, 5.0, 5.0)))
            .child(WidgetNode::new(Label::new("menu")));
        measure_and_layout(&mut root, Size::new(100.0, 100.0));
        assert_eq!(root.children()[0].rect(), Rect::ZERO);
    }

    #[test]
    fn escape_and_outside_press_close_the_popup() {
        use rustui_core::event::{EventPhase, PointerKind};
        use rustui_core::id::WidgetId;
        use rustui_core::keyboard::{Key, KeyEvent, KeyState, Modifiers};

        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        let mut children = vec![WidgetNode::new(Label::new("menu"))];
        let mut popup = Popup::new(Rect::new(10.0, 10.0, 5.0, 5.0)).open(true);
        {
            let mut measure = MeasureCtx {
                text: &mut text,
                theme: &theme,
            };
            for child in &mut children {
                child.measure(&mut measure, Constraints::loose(Size::new(100.0, 100.0)));
            }
        }
        popup.layout(
            &mut LayoutCtx {
                text: &mut text,
                theme: &theme,
                scale_factor: 1.0,
            },
            &mut children,
            Rect::new(0.0, 0.0, 100.0, 100.0),
        );

        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        let escape = Event::Keyboard(KeyEvent::new(
            Key::Named(NamedKey::Escape),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        assert!(popup.event(&mut ctx, &mut children, &escape).handled);
        assert!(!popup.is_open());

        popup.set_open(true);
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        let press = Event::Pointer(rustui_core::event::PointerEvent::new(
            Point::new(90.0, 90.0),
            PointerKind::Down,
        ));
        assert!(popup.event(&mut ctx, &mut children, &press).handled);
        assert!(!popup.is_open());
    }
}
