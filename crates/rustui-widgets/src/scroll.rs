//! Scrollable viewports with clipping, and a virtualized list.

use std::ops::Range;

use rustui_core::accessibility::Role;
use rustui_core::color::Color;
use rustui_core::event::{Event, EventResult};
use rustui_core::geometry::{Constraints, Point, Rect, Size};

use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// Which axes a [`ScrollView`] scrolls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollDirection {
    /// Vertical scrolling only.
    #[default]
    Vertical,
    /// Horizontal scrolling only.
    Horizontal,
    /// Both axes.
    Both,
}

/// A clipped, scrollable viewport around its children.
///
/// Children are clipped to the viewport during painting. A wheel event inside
/// the viewport scrolls it, clamped to the content extent.
///
/// ```
/// use rustui_core::geometry::{Constraints, Rect, Size};
/// use rustui_render::text::SimpleTextSystem;
/// use rustui_widgets::{Label, ScrollView, Theme, WidgetNode};
///
/// let mut view = WidgetNode::new(ScrollView::new()).child(WidgetNode::new(Label::new("tall")));
/// let theme = Theme::light();
/// let mut text = SimpleTextSystem::default();
/// view.measure(&mut rustui_widgets::MeasureCtx { text: &mut text, theme: &theme }, Constraints::loose(Size::new(200.0, 100.0)));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ScrollView {
    offset: Point,
    direction: ScrollDirection,
    content: Size,
    viewport: Rect,
    scrollbar: bool,
    scrollbar_width: f32,
    background: Option<Color>,
}

impl Default for ScrollView {
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollView {
    /// A vertical scroll view.
    #[must_use]
    pub fn new() -> Self {
        Self {
            offset: Point::ZERO,
            direction: ScrollDirection::Vertical,
            content: Size::ZERO,
            viewport: Rect::ZERO,
            scrollbar: true,
            scrollbar_width: 8.0,
            background: None,
        }
    }

    /// Sets the scrollable axes.
    #[must_use]
    pub fn direction(mut self, direction: ScrollDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Shows or hides the scrollbar.
    #[must_use]
    pub fn scrollbar(mut self, scrollbar: bool) -> Self {
        self.scrollbar = scrollbar;
        self
    }

    /// Sets the scrollbar width.
    #[must_use]
    pub fn scrollbar_width(mut self, width: f32) -> Self {
        self.scrollbar_width = width;
        self
    }

    /// Fills the viewport with `color` before painting children.
    #[must_use]
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// The scroll offset in logical pixels.
    #[must_use]
    pub fn offset(&self) -> Point {
        self.offset
    }

    /// Scrolls to `offset`, clamped to the content extent.
    pub fn set_offset(&mut self, offset: Point) {
        self.offset = offset;
        self.clamp_offset();
    }

    /// The largest allowed offset for the current content and viewport.
    #[must_use]
    pub fn max_offset(&self) -> Point {
        let inner = self.inner_rect();
        let x = match self.direction {
            ScrollDirection::Vertical => 0.0,
            ScrollDirection::Horizontal | ScrollDirection::Both => {
                (self.content.width - inner.width).max(0.0)
            }
        };
        let y = match self.direction {
            ScrollDirection::Horizontal => 0.0,
            ScrollDirection::Vertical | ScrollDirection::Both => {
                (self.content.height - inner.height).max(0.0)
            }
        };
        Point::new(x, y)
    }

    /// The content extent from the last layout.
    #[must_use]
    pub fn content_size(&self) -> Size {
        self.content
    }

    fn inner_rect(&self) -> Rect {
        let scrollbar = if self.scrollbar && self.direction != ScrollDirection::Horizontal {
            self.scrollbar_width
        } else {
            0.0
        };
        let horizontal = if self.scrollbar && self.direction != ScrollDirection::Vertical {
            self.scrollbar_width
        } else {
            0.0
        };
        Rect::new(
            self.viewport.x,
            self.viewport.y,
            (self.viewport.width - scrollbar).max(0.0),
            (self.viewport.height - horizontal).max(0.0),
        )
    }

    fn clamp_offset(&mut self) {
        let max = self.max_offset();
        self.offset.x = self.offset.x.clamp(0.0, max.x);
        self.offset.y = self.offset.y.clamp(0.0, max.y);
    }
}

impl Widget for ScrollView {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let inner_max = match self.direction {
            ScrollDirection::Vertical => Size::new(constraints.max.width, f32::INFINITY),
            ScrollDirection::Horizontal => Size::new(f32::INFINITY, constraints.max.height),
            ScrollDirection::Both => Size::new(f32::INFINITY, f32::INFINITY),
        };
        let mut content = Size::ZERO;
        for child in children {
            content = content.max(child.measure(ctx, Constraints::loose(inner_max)));
        }
        self.content = content;
        let width = if constraints.max.width.is_finite() {
            constraints.max.width
        } else {
            content.width
        };
        let height = if constraints.max.height.is_finite() {
            constraints.max.height
        } else {
            content.height
        };
        constraints.constrain(Size::new(width, height))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        self.viewport = rect;
        let inner = self.inner_rect();
        let mut content = Size::ZERO;
        for child in children {
            let measured = child.measured_size();
            let width = match self.direction {
                ScrollDirection::Vertical => inner.width,
                ScrollDirection::Horizontal | ScrollDirection::Both => {
                    measured.width.max(inner.width)
                }
            };
            let height = match self.direction {
                ScrollDirection::Horizontal => inner.height,
                ScrollDirection::Vertical | ScrollDirection::Both => measured.height,
            };
            child.layout(
                ctx,
                Rect::new(
                    inner.x - self.offset.x,
                    inner.y - self.offset.y,
                    width,
                    height,
                ),
            );
            content = content.max(Size::new(width, height));
        }
        self.content = content;
        self.clamp_offset();
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let viewport = self.viewport;
        if let Some(background) = self.background {
            ctx.painter.fill_rect(viewport, background);
        }
        if !self.scrollbar || viewport.is_empty() {
            return;
        }
        let inner = self.inner_rect();
        let max = self.max_offset();
        if max.y > 0.0 {
            let track = Rect::new(
                inner.right(),
                viewport.y,
                self.scrollbar_width,
                viewport.height,
            );
            ctx.painter
                .fill_rect(track, ctx.theme.background.with_alpha(120));
            let ratio = (viewport.height / self.content.height).clamp(0.0, 1.0);
            let thumb_height = (viewport.height * ratio).max(24.0).min(viewport.height);
            let travel = viewport.height - thumb_height;
            let thumb = Rect::new(
                track.x + 1.0,
                track.y + travel * (self.offset.y / max.y),
                (self.scrollbar_width - 2.0).max(1.0),
                thumb_height,
            );
            ctx.painter
                .fill_rect(thumb, ctx.theme.muted_text.with_alpha(160));
        }
        if max.x > 0.0 {
            let track = Rect::new(
                viewport.x,
                inner.bottom(),
                viewport.width,
                self.scrollbar_width,
            );
            ctx.painter
                .fill_rect(track, ctx.theme.background.with_alpha(120));
            let ratio = (viewport.width / self.content.width).clamp(0.0, 1.0);
            let thumb_width = (viewport.width * ratio).max(24.0).min(viewport.width);
            let travel = viewport.width - thumb_width;
            let thumb = Rect::new(
                track.x + travel * (self.offset.x / max.x),
                track.y + 1.0,
                thumb_width,
                (self.scrollbar_width - 2.0).max(1.0),
            );
            ctx.painter
                .fill_rect(thumb, ctx.theme.muted_text.with_alpha(160));
        }
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        match event {
            Event::Wheel(wheel) if ctx.rect.contains(wheel.position) => {
                match self.direction {
                    ScrollDirection::Vertical => self.offset.y -= wheel.delta.y,
                    ScrollDirection::Horizontal => self.offset.x -= wheel.delta.x,
                    ScrollDirection::Both => {
                        self.offset.x -= wheel.delta.x;
                        self.offset.y -= wheel.delta.y;
                    }
                }
                self.clamp_offset();
                ctx.request_redraw();
                EventResult::HANDLED
            }
            _ => EventResult::IGNORED,
        }
    }

    fn clip_children(&self) -> Option<Rect> {
        Some(self.viewport)
    }

    fn access_action(
        &mut self,
        ctx: &mut EventCtx<'_>,
        action: &rustui_core::accessibility::AccessAction,
    ) -> EventResult {
        if let rustui_core::accessibility::AccessAction::ScrollBy(delta) = action {
            self.offset.x += delta.x;
            self.offset.y += delta.y;
            self.clamp_offset();
            ctx.request_redraw();
            EventResult::HANDLED
        } else {
            EventResult::IGNORED
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::ScrollView;
    }
}

/// A fixed-stride list that only paints visible rows.
///
/// Items are painted by a closure instead of being child widgets, so a list of
/// thousands of rows costs only the visible ones. Scrolling uses wheel events.
///
/// ```
/// use rustui_core::color::Color;
/// use rustui_core::geometry::Rect;
///
/// let mut list = rustui_widgets::VirtualList::new(20.0, 1000, |index, rect, ctx| {
///     ctx.painter.fill_rect(rect, Color::rgb((index % 255) as u8, 0, 0));
/// });
/// list.set_offset(400.0);
/// assert_eq!(list.offset(), 400.0);
/// ```
pub struct VirtualList {
    offset: f32,
    stride: f32,
    count: usize,
    viewport: Rect,
    paint_item: RowPainter,
}

/// Paints one visible row of a [`VirtualList`].
type RowPainter = Box<dyn for<'a> FnMut(usize, Rect, &mut PaintCtx<'a>)>;

impl VirtualList {
    /// A list of `count` rows, each `stride` logical pixels tall.
    pub fn new(
        stride: f32,
        count: usize,
        paint_item: impl for<'a> FnMut(usize, Rect, &mut PaintCtx<'a>) + 'static,
    ) -> Self {
        Self {
            offset: 0.0,
            stride: stride.max(0.0),
            count,
            viewport: Rect::ZERO,
            paint_item: Box::new(paint_item),
        }
    }

    /// The scroll offset in logical pixels.
    #[must_use]
    pub fn offset(&self) -> f32 {
        self.offset
    }

    /// Row height in logical pixels.
    #[must_use]
    pub fn stride(&self) -> f32 {
        self.stride
    }

    /// Number of rows.
    #[must_use]
    pub fn count(&self) -> usize {
        self.count
    }

    /// Replaces the row count, clamping the offset.
    pub fn set_count(&mut self, count: usize) {
        self.count = count;
        self.clamp();
    }

    /// The largest allowed offset.
    #[must_use]
    pub fn max_offset(&self) -> f32 {
        (self.count as f32 * self.stride - self.viewport.height).max(0.0)
    }

    /// Scrolls to `offset`, clamped to the content.
    pub fn set_offset(&mut self, offset: f32) {
        self.offset = offset;
        self.clamp();
    }

    /// Scrolls by `delta` logical pixels.
    pub fn scroll_by(&mut self, delta: f32) {
        self.set_offset(self.offset + delta);
    }

    /// Scrolls so `index` is at the top of the viewport.
    pub fn scroll_to_item(&mut self, index: usize) {
        self.set_offset(index as f32 * self.stride);
    }

    /// The rows that intersect the viewport.
    #[must_use]
    pub fn visible_range(&self) -> Range<usize> {
        if self.count == 0 || self.stride <= 0.0 || self.viewport.height <= 0.0 {
            return 0..0;
        }
        let first = ((self.offset / self.stride).floor() as usize).min(self.count);
        let last = (((self.offset + self.viewport.height) / self.stride).ceil() as usize)
            .min(self.count);
        first..last.max(first)
    }

    fn clamp(&mut self) {
        self.offset = self.offset.clamp(0.0, self.max_offset());
    }
}

impl Widget for VirtualList {
    fn measure(
        &mut self,
        _ctx: &mut MeasureCtx<'_>,
        _children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let width = if constraints.max.width.is_finite() {
            constraints.max.width
        } else {
            constraints.min.width
        };
        let intrinsic = self.count as f32 * self.stride;
        let height = intrinsic
            .min(constraints.max.height)
            .max(constraints.min.height);
        constraints.constrain(Size::new(width, height))
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _children: &mut [WidgetNode], rect: Rect) {
        self.viewport = rect;
        self.clamp();
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let viewport = self.viewport;
        if viewport.is_empty() {
            return;
        }
        let range = self.visible_range();
        if range.is_empty() {
            return;
        }
        ctx.painter.push_clip(viewport);
        for index in range {
            let rect = Rect::new(
                viewport.x,
                viewport.y + index as f32 * self.stride - self.offset,
                viewport.width,
                self.stride,
            );
            (self.paint_item)(index, rect, ctx);
        }
        ctx.painter.pop_clip();
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        match event {
            Event::Wheel(wheel) if ctx.rect.contains(wheel.position) => {
                self.scroll_by(-wheel.delta.y);
                ctx.request_redraw();
                EventResult::HANDLED
            }
            _ => EventResult::IGNORED,
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::List;
        node.value = Some(format!("{} items", self.count));
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use rustui_core::event::{EventPhase, WheelEvent, WheelUnit};
    use rustui_core::id::WidgetId;
    use rustui_core::keyboard::Modifiers;
    use rustui_render::scene::Scene;
    use rustui_render::text::SimpleTextSystem;

    use super::*;
    use crate::label::Label;
    use crate::theme::Theme;

    const VIEWPORT: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 100.0,
    };

    /// A leaf with a fixed intrinsic size, for tall scroll content.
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

    fn wheel(y: f32, position: Point) -> Event {
        Event::Wheel(WheelEvent {
            position,
            delta: Point::new(0.0, y),
            unit: WheelUnit::Pixel,
            modifiers: Modifiers::NONE,
        })
    }

    fn dispatch(root: &mut WidgetNode, event: &Event) -> EventResult {
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        ctx.rect = VIEWPORT;
        root.dispatch_event(&mut ctx, event)
    }

    #[test]
    fn scroll_view_clips_children_to_the_viewport() {
        let mut root = WidgetNode::new(ScrollView::new())
            .child(WidgetNode::new(Label::new("tall content")));
        measure_and_layout(&mut root, Size::new(100.0, 100.0));
        assert_eq!(
            root.widget().clip_children(),
            Some(Rect::new(0.0, 0.0, 100.0, 100.0))
        );
    }

    #[test]
    fn wheel_scrolls_children_and_clamps() {
        let mut root = WidgetNode::new(ScrollView::new().scrollbar(false))
            .child(WidgetNode::new(Fixed(Size::new(100.0, 300.0))));
        measure_and_layout(&mut root, Size::new(100.0, 100.0));

        dispatch(&mut root, &wheel(-50.0, Point::new(10.0, 10.0)));
        measure_and_layout(&mut root, Size::new(100.0, 100.0));
        let child = root.children()[0].rect();
        assert_eq!(child.y, -50.0, "content scrolled up");

        dispatch(&mut root, &wheel(-1000.0, Point::new(10.0, 10.0)));
        measure_and_layout(&mut root, Size::new(100.0, 100.0));
        let child = root.children()[0].rect();
        assert_eq!(child.y, -200.0, "clamped to content minus viewport");
    }

    #[test]
    fn wheel_outside_the_viewport_is_ignored() {
        let mut root = WidgetNode::new(ScrollView::new())
            .child(WidgetNode::new(Fixed(Size::new(100.0, 300.0))));
        measure_and_layout(&mut root, Size::new(100.0, 100.0));
        let result = dispatch(&mut root, &wheel(-50.0, Point::new(500.0, 500.0)));
        assert_eq!(result, EventResult::IGNORED);
    }

    #[test]
    fn scroll_view_paints_a_scrollbar_when_content_overflows() {
        let mut root = WidgetNode::new(ScrollView::new())
            .child(WidgetNode::new(Fixed(Size::new(100.0, 300.0))));
        measure_and_layout(&mut root, Size::new(100.0, 100.0));
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: VIEWPORT,
            scale_factor: 1.0,
        };
        root.widget_mut().paint(&mut ctx, &[]);
        assert!(
            scene
                .commands()
                .iter()
                .filter(|command| matches!(command, rustui_render::scene::PaintCommand::FillRect { .. }))
                .count()
                >= 2,
            "track and thumb"
        );
    }

    #[test]
    fn virtual_list_paints_only_visible_rows() {
        let painted = Rc::new(RefCell::new(Vec::new()));
        let record = Rc::clone(&painted);
        let mut list = VirtualList::new(20.0, 1000, move |index, _rect, _ctx| {
            record.borrow_mut().push(index);
        });

        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        list.layout(
            &mut LayoutCtx {
                text: &mut text,
                theme: &theme,
                scale_factor: 1.0,
            },
            &mut [],
            VIEWPORT,
        );
        {
            let mut scene = Scene::new();
            let mut ctx = PaintCtx {
                painter: &mut scene,
                text: &mut text,
                theme: &theme,
                rect: VIEWPORT,
                scale_factor: 1.0,
            };
            list.paint(&mut ctx, &[]);
        }
        assert_eq!(*painted.borrow(), (0..5).collect::<Vec<_>>());

        painted.borrow_mut().clear();
        list.set_offset(1000.0);
        {
            let mut scene = Scene::new();
            let mut ctx = PaintCtx {
                painter: &mut scene,
                text: &mut text,
                theme: &theme,
                rect: VIEWPORT,
                scale_factor: 1.0,
            };
            list.paint(&mut ctx, &[]);
        }
        assert_eq!(*painted.borrow(), (50..55).collect::<Vec<_>>());
        assert!(
            *painted.borrow()
                != (0..1000).collect::<Vec<_>>(),
            "not every row is painted"
        );
    }

    #[test]
    fn virtual_list_clamps_the_offset() {
        let mut list = VirtualList::new(20.0, 10, |_, _, _| {});
        list.layout(
            &mut LayoutCtx {
                text: &mut SimpleTextSystem::default(),
                theme: &Theme::light(),
                scale_factor: 1.0,
            },
            &mut [],
            VIEWPORT,
        );
        list.set_offset(10_000.0);
        assert_eq!(list.max_offset(), 100.0);
        assert_eq!(list.offset(), 100.0);
        list.set_offset(-5.0);
        assert_eq!(list.offset(), 0.0);
    }

    #[test]
    fn virtual_list_measures_content_bounded_by_constraints() {
        let mut list = VirtualList::new(20.0, 3, |_, _, _| {});
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        let mut ctx = MeasureCtx {
            text: &mut text,
            theme: &theme,
        };
        let small = list.measure(
            &mut ctx,
            &mut [],
            Constraints::loose(Size::new(200.0, 1000.0)),
        );
        assert_eq!(small.height, 60.0);
        let clipped = list.measure(
            &mut ctx,
            &mut [],
            Constraints::loose(Size::new(200.0, 40.0)),
        );
        assert_eq!(clipped.height, 40.0);
    }
}

