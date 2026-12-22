//! Exit criterion: panels resize correctly and the layout remains stable.
//!
//! Nested [`SplitPane`]s are dragged, the window is resized, and minimum sizes
//! are stressed. After every change the test checks that panes tile their
//! parent, children stay inside their parents and repeated layout is
//! idempotent.

use rustui_core::event::{Event, EventPhase, EventResult, PointerEvent, PointerKind};
use rustui_core::geometry::{Constraints, Edges, Point, Rect, Size};
use rustui_core::id::WidgetId;
use rustui_render::text::SimpleTextSystem;
use rustui_widgets::{
    Column, EventCtx, Label, LayoutCtx, MeasureCtx, Panel, SplitPane, Theme, WidgetNode,
};

const VIEWPORT: Size = Size {
    width: 600.0,
    height: 400.0,
};

fn panel(name: &str) -> WidgetNode {
    WidgetNode::new(Panel::new().padding(Edges::all(8.0)))
        .child(WidgetNode::new(Label::new(name)))
}

/// A mail-like shell: sidebar | (message list over reading pane).
fn shell() -> WidgetNode {
    WidgetNode::new(SplitPane::new().fraction(0.3).divider(4.0))
        .child(
            WidgetNode::new(Panel::new()).child(
                WidgetNode::new(Column::new(4.0))
                    .child(WidgetNode::new(Label::new("Inbox")))
                    .child(WidgetNode::new(Label::new("Drafts")))
                    .child(WidgetNode::new(Label::new("Sent"))),
            ),
        )
        .child(
            WidgetNode::new(SplitPane::vertical().fraction(0.4).divider(4.0))
                .child(panel("messages"))
                .child(panel("reading")),
        )
}

fn measure_and_layout(root: &mut WidgetNode, viewport: Size) {
    let theme = Theme::light();
    let mut text = SimpleTextSystem::default();
    {
        let mut ctx = MeasureCtx {
            text: &mut text,
            theme: &theme,
        };
        root.measure(&mut ctx, Constraints::loose(viewport));
    }
    let mut ctx = LayoutCtx {
        text: &mut text,
        theme: &theme,
        scale_factor: 1.0,
    };
    root.layout(
        &mut ctx,
        Rect::from_origin_size(Point::ZERO, viewport),
    );
}

fn dispatch(root: &mut WidgetNode, viewport: Size, event: &Event) -> EventResult {
    let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
    ctx.rect = Rect::from_origin_size(Point::ZERO, viewport);
    root.dispatch_event(&mut ctx, event)
}

fn pointer(position: Point, kind: PointerKind, button: Option<rustui_core::event::PointerButton>) -> Event {
    let mut event = PointerEvent::new(position, kind);
    event.button = button;
    Event::Pointer(event)
}

fn drag(root: &mut WidgetNode, viewport: Size, from: Point, to: Point) {
    use rustui_core::event::PointerButton;
    assert!(dispatch(root, viewport, &pointer(from, PointerKind::Down, Some(PointerButton::Primary))).handled);
    assert!(dispatch(root, viewport, &pointer(to, PointerKind::Move, None)).handled);
    assert!(dispatch(root, viewport, &pointer(to, PointerKind::Up, Some(PointerButton::Primary))).handled);
}

fn assert_contained(node: &WidgetNode) {
    let parent = node.rect();
    for child in node.children() {
        let rect = child.rect();
        if !rect.is_empty() {
            assert!(
                rect.x >= parent.x - 0.01
                    && rect.y >= parent.y - 0.01
                    && rect.right() <= parent.right() + 0.01
                    && rect.bottom() <= parent.bottom() + 0.01,
                "{rect:?} escapes {parent:?}"
            );
        }
        assert_contained(child);
    }
}

fn collect(node: &WidgetNode, out: &mut Vec<Rect>) {
    out.push(node.rect());
    for child in node.children() {
        collect(child, out);
    }
}

#[test]
fn dragging_a_divider_resizes_panes_and_keeps_layout_stable() {
    let mut root = shell();
    measure_and_layout(&mut root, VIEWPORT);

    let before_left = root.children()[0].rect();
    let before_right = root.children()[1].rect();
    assert!((before_left.width + 4.0 + before_right.width - VIEWPORT.width).abs() < 0.01);

    // The outer divider sits at the right edge of the left pane.
    let divider = Point::new(before_left.right() + 2.0, 200.0);
    drag(&mut root, VIEWPORT, divider, Point::new(divider.x + 100.0, 200.0));
    measure_and_layout(&mut root, VIEWPORT);

    let after_left = root.children()[0].rect();
    let after_right = root.children()[1].rect();
    assert!(
        (after_left.width - (before_left.width + 100.0)).abs() < 1.5,
        "left pane grew by the drag: {} -> {}",
        before_left.width,
        after_left.width
    );
    assert!(
        (after_left.width + 4.0 + after_right.width - VIEWPORT.width).abs() < 0.01,
        "panes still tile the window"
    );
    assert_eq!(after_left.y, before_left.y);
    assert_eq!(after_left.height, VIEWPORT.height);

    // The nested vertical split still tiles its parent.
    let top = after_right;
    let messages = root.children()[1].children()[0].rect();
    let reading = root.children()[1].children()[1].rect();
    assert!((messages.height + 4.0 + reading.height - top.height).abs() < 0.01);
    assert_contained(&root);

    // Re-layout is idempotent.
    let mut first = Vec::new();
    collect(&root, &mut first);
    measure_and_layout(&mut root, VIEWPORT);
    let mut second = Vec::new();
    collect(&root, &mut second);
    assert_eq!(first, second);
}

#[test]
fn resizing_the_window_relayouts_without_stale_rects() {
    let mut root = shell();
    measure_and_layout(&mut root, VIEWPORT);
    let wide = root.children()[0].rect().width;

    let small = Size::new(300.0, 200.0);
    measure_and_layout(&mut root, small);
    let left = root.children()[0].rect();
    let right = root.children()[1].rect();
    assert!(left.width < wide, "the sidebar shrank with the window");
    assert!((left.width + 4.0 + right.width - small.width).abs() < 0.01);
    assert!(left.right() <= small.width + 0.01, "no stale geometry");
    assert_contained(&root);

    // Growing again restores the proportional split.
    measure_and_layout(&mut root, VIEWPORT);
    let restored = root.children()[0].rect().width;
    assert!((restored - wide).abs() < 0.01);
}

#[test]
fn minimum_sizes_hold_while_dragging() {
    let mut root = WidgetNode::new(
        SplitPane::new()
            .divider(4.0)
            .fraction(0.5)
            .min_sizes(200.0, 150.0),
    )
    .child(panel("left"))
    .child(panel("right"));
    let viewport = Size::new(400.0, 100.0);
    measure_and_layout(&mut root, viewport);

    drag(
        &mut root,
        viewport,
        Point::new(200.0, 50.0),
        Point::new(0.0, 50.0),
    );
    measure_and_layout(&mut root, viewport);
    assert!(root.children()[0].rect().width >= 200.0 - 0.01);

    drag(
        &mut root,
        viewport,
        Point::new(200.0, 50.0),
        Point::new(399.0, 50.0),
    );
    measure_and_layout(&mut root, viewport);
    assert!(root.children()[1].rect().width >= 150.0 - 0.01);
    assert_contained(&root);
}
