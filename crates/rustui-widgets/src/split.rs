//! Split panes: two panes separated by a draggable divider.

use rustui_core::accessibility::Role;
use rustui_core::event::{Event, EventResult, PointerButton, PointerKind};
use rustui_core::geometry::{Constraints, Point, Rect, Size};

use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// Orientation of a [`SplitPane`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitDirection {
    /// Panes side by side, split along the horizontal axis.
    #[default]
    Horizontal,
    /// Panes stacked, split along the vertical axis.
    Vertical,
}

/// Two panes with a divider that can be dragged to resize them.
///
/// ```
/// use rustui_core::geometry::{Constraints, Size};
/// use rustui_render::text::SimpleTextSystem;
/// use rustui_widgets::{Label, SplitPane, Theme, WidgetNode};
///
/// let mut split = WidgetNode::new(SplitPane::new())
///     .child(WidgetNode::new(Label::new("left")))
///     .child(WidgetNode::new(Label::new("right")));
/// let theme = Theme::light();
/// let mut text = SimpleTextSystem::default();
/// split.measure(&mut rustui_widgets::MeasureCtx { text: &mut text, theme: &theme }, Constraints::loose(Size::new(200.0, 100.0)));
/// split.layout(&mut rustui_widgets::LayoutCtx { text: &mut text, theme: &theme, scale_factor: 1.0 }, rustui_core::geometry::Rect::new(0.0, 0.0, 200.0, 100.0));
/// assert!(split.children()[0].rect().width > 0.0);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct SplitPane {
    direction: SplitDirection,
    fraction: f32,
    divider: f32,
    min_first: f32,
    min_second: f32,
    resizable: bool,
    dragging: bool,
    rect: Rect,
}

impl Default for SplitPane {
    fn default() -> Self {
        Self::new()
    }
}

impl SplitPane {
    /// A horizontal split at half size.
    #[must_use]
    pub fn new() -> Self {
        Self {
            direction: SplitDirection::Horizontal,
            fraction: 0.5,
            divider: 4.0,
            min_first: 0.0,
            min_second: 0.0,
            resizable: true,
            dragging: false,
            rect: Rect::ZERO,
        }
    }

    /// A vertical split (panes stacked).
    #[must_use]
    pub fn vertical() -> Self {
        Self {
            direction: SplitDirection::Vertical,
            ..Self::new()
        }
    }

    /// Sets the initial fraction of the first pane, in `[0, 1]`.
    #[must_use]
    pub fn fraction(mut self, fraction: f32) -> Self {
        self.fraction = fraction.clamp(0.0, 1.0);
        self
    }

    /// Sets the divider thickness in logical pixels.
    #[must_use]
    pub fn divider(mut self, divider: f32) -> Self {
        self.divider = divider.max(0.0);
        self
    }

    /// Sets the minimum size of each pane in logical pixels.
    #[must_use]
    pub fn min_sizes(mut self, first: f32, second: f32) -> Self {
        self.min_first = first.max(0.0);
        self.min_second = second.max(0.0);
        self
    }

    /// Enables or disables dragging the divider.
    #[must_use]
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// The fraction of the first pane.
    #[must_use]
    pub fn current_fraction(&self) -> f32 {
        self.fraction
    }

    /// The fraction of the first pane after minimum sizes are applied.
    #[must_use]
    pub fn effective_fraction(&self) -> f32 {
        let (first, _, _) = self.split(self.rect);
        let available = self.available(self.rect);
        if available > 0.0 {
            first / available
        } else {
            0.0
        }
    }

    fn available(&self, rect: Rect) -> f32 {
        let extent = match self.direction {
            SplitDirection::Horizontal => rect.width,
            SplitDirection::Vertical => rect.height,
        };
        (extent - self.divider).max(0.0)
    }

    /// Pane sizes and the divider rectangle.
    fn split(&self, rect: Rect) -> (f32, f32, Rect) {
        let available = self.available(rect);
        let max_first = (available - self.min_second).max(0.0);
        let min_first = self.min_first.min(max_first);
        let first = (available * self.fraction).clamp(min_first, max_first);
        let second = (available - first).max(0.0);
        let divider = match self.direction {
            SplitDirection::Horizontal => Rect::new(
                rect.x + first,
                rect.y,
                self.divider.min(rect.width),
                rect.height,
            ),
            SplitDirection::Vertical => Rect::new(
                rect.x,
                rect.y + first,
                rect.width,
                self.divider.min(rect.height),
            ),
        };
        (first, second, divider)
    }

    fn move_divider(&mut self, position: Point) {
        let available = self.available(self.rect);
        if available <= 0.0 {
            return;
        }
        let local = match self.direction {
            SplitDirection::Horizontal => position.x - self.rect.x - self.divider / 2.0,
            SplitDirection::Vertical => position.y - self.rect.y - self.divider / 2.0,
        };
        self.fraction = (local / available).clamp(0.0, 1.0);
    }
}

impl Widget for SplitPane {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let child_constraints = Constraints::loose(constraints.max);
        let mut sizes = [Size::ZERO; 2];
        for (slot, child) in children.iter_mut().take(2).enumerate() {
            sizes[slot] = child.measure(ctx, child_constraints);
        }
        let size = match self.direction {
            SplitDirection::Horizontal => Size::new(
                sizes[0].width + sizes[1].width + self.divider,
                sizes[0].height.max(sizes[1].height),
            ),
            SplitDirection::Vertical => Size::new(
                sizes[0].width.max(sizes[1].width),
                sizes[0].height + sizes[1].height + self.divider,
            ),
        };
        constraints.constrain(size)
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        self.rect = rect;
        let (first, second, divider) = self.split(rect);
        match self.direction {
            SplitDirection::Horizontal => {
                if let Some(child) = children.get_mut(0) {
                    child.layout(ctx, Rect::new(rect.x, rect.y, first, rect.height));
                }
                if let Some(child) = children.get_mut(1) {
                    child.layout(ctx, Rect::new(
                        divider.right(),
                        rect.y,
                        second,
                        rect.height,
                    ));
                }
            }
            SplitDirection::Vertical => {
                if let Some(child) = children.get_mut(0) {
                    child.layout(ctx, Rect::new(rect.x, rect.y, rect.width, first));
                }
                if let Some(child) = children.get_mut(1) {
                    child.layout(ctx, Rect::new(
                        rect.x,
                        divider.bottom(),
                        rect.width,
                        second,
                    ));
                }
            }
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let (_, _, divider) = self.split(self.rect);
        if divider.is_empty() {
            return;
        }
        let color = if self.dragging {
            ctx.theme.accent
        } else {
            ctx.theme.border
        };
        ctx.painter.fill_rect(divider, color);
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        let Event::Pointer(pointer) = event else {
            return EventResult::IGNORED;
        };
        match pointer.kind {
            PointerKind::Down
                if pointer.button == Some(PointerButton::Primary)
                    && self.resizable
                    && self.split(self.rect).2.contains(pointer.position) =>
            {
                self.dragging = true;
                ctx.capture_pointer();
                ctx.request_redraw();
                ctx.stop_propagation();
                EventResult::HANDLED
            }
            PointerKind::Move if self.dragging => {
                self.move_divider(pointer.position);
                ctx.request_redraw();
                EventResult::HANDLED
            }
            PointerKind::Up if self.dragging && pointer.button == Some(PointerButton::Primary) => {
                self.dragging = false;
                ctx.release_pointer();
                ctx.request_redraw();
                EventResult::HANDLED
            }
            _ => EventResult::IGNORED,
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Panel;
    }
}

#[cfg(test)]
mod tests {
    use rustui_render::scene::{PaintCommand, Scene};
    use rustui_render::text::SimpleTextSystem;

    use super::*;
    use crate::theme::Theme;

    fn fixed(size: Size) -> WidgetNode {
        WidgetNode::new(Fixed(size))
    }

    struct Fixed(Size);

    impl Widget for Fixed {
        fn measure(
            &mut self,
            _ctx: &mut MeasureCtx<'_>,
            _children: &mut [WidgetNode],
            constraints: Constraints,
        ) -> Size {
            constraints.constrain(self.0)
        }
    }

    fn root() -> WidgetNode {
        WidgetNode::new(SplitPane::new().divider(4.0))
            .child(fixed(Size::new(10.0, 10.0)))
            .child(fixed(Size::new(10.0, 10.0)))
    }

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

    fn pointer(position: Point, kind: PointerKind, button: Option<PointerButton>) -> Event {
        let mut event = rustui_core::event::PointerEvent::new(position, kind);
        event.button = button;
        Event::Pointer(event)
    }

    fn dispatch(root: &mut WidgetNode, event: &Event) -> EventResult {
        let mut ctx = EventCtx::new(rustui_core::event::EventPhase::Target, rustui_core::id::WidgetId::next(), None);
        ctx.rect = Rect::new(0.0, 0.0, 100.0, 100.0);
        root.dispatch_event(&mut ctx, event)
    }

    #[test]
    fn splits_the_available_space() {
        let mut root = root();
        measure_and_layout(&mut root, Size::new(100.0, 50.0));
        let first = root.children()[0].rect();
        let second = root.children()[1].rect();
        assert_eq!(first.width, 48.0);
        assert_eq!(second.width, 48.0);
        assert_eq!(second.x, 52.0);
        assert_eq!(first.height, 50.0);
    }

    #[test]
    fn vertical_splits_stack_panes() {
        let mut root = WidgetNode::new(SplitPane::vertical().divider(4.0))
            .child(fixed(Size::new(10.0, 10.0)))
            .child(fixed(Size::new(10.0, 10.0)));
        measure_and_layout(&mut root, Size::new(100.0, 100.0));
        let first = root.children()[0].rect();
        let second = root.children()[1].rect();
        assert_eq!(first.height, 48.0);
        assert_eq!(second.height, 48.0);
        assert_eq!(second.y, 52.0);
    }

    #[test]
    fn minimum_sizes_are_respected() {
        let mut root = WidgetNode::new(
            SplitPane::new()
                .divider(4.0)
                .min_sizes(60.0, 20.0),
        )
        .child(fixed(Size::new(10.0, 10.0)))
        .child(fixed(Size::new(10.0, 10.0)));
        measure_and_layout(&mut root, Size::new(100.0, 50.0));
        assert_eq!(root.children()[0].rect().width, 60.0);
        assert_eq!(root.children()[1].rect().width, 36.0);
    }

    #[test]
    fn dragging_the_divider_resizes_panes() {
        let mut root = root();
        measure_and_layout(&mut root, Size::new(100.0, 50.0));
        let divider = Rect::new(48.0, 0.0, 4.0, 50.0).center();

        assert!(dispatch(&mut root, &pointer(divider, PointerKind::Down, Some(PointerButton::Primary))).handled);
        assert!(dispatch(&mut root, &pointer(Point::new(70.0, 25.0), PointerKind::Move, None)).handled);
        assert!(dispatch(&mut root, &pointer(Point::new(70.0, 25.0), PointerKind::Up, Some(PointerButton::Primary))).handled);

        measure_and_layout(&mut root, Size::new(100.0, 50.0));
        let first = root.children()[0].rect();
        assert!((first.width - 68.0).abs() < 1.0, "got {}", first.width);
    }

    #[test]
    fn non_resizable_ignores_drags() {
        let mut root = WidgetNode::new(SplitPane::new().resizable(false).divider(4.0))
            .child(fixed(Size::new(10.0, 10.0)))
            .child(fixed(Size::new(10.0, 10.0)));
        measure_and_layout(&mut root, Size::new(100.0, 50.0));
        let result = dispatch(&mut root, &pointer(Point::new(50.0, 25.0), PointerKind::Down, Some(PointerButton::Primary)));
        assert_eq!(result, EventResult::IGNORED);
    }

    #[test]
    fn paint_draws_the_divider() {
        let mut root = root();
        measure_and_layout(&mut root, Size::new(100.0, 50.0));
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: Rect::new(0.0, 0.0, 100.0, 50.0),
            scale_factor: 1.0,
        };
        root.widget_mut().paint(&mut ctx, &[]);
        assert!(matches!(
            scene.commands()[0],
            PaintCommand::FillRect { rect, .. } if rect == Rect::new(48.0, 0.0, 4.0, 50.0)
        ));
    }
}
