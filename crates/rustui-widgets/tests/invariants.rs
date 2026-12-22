//! Widget-level invariants: focus order, event propagation and layout.
//!
//! These tests use only RustUI's public API, like an application would.

use std::cell::RefCell;
use std::rc::Rc;

use rustui_core::event::{Event, EventPhase, EventResult, PointerEvent, PointerKind};
use rustui_core::geometry::{Constraints, Edges, Point, Rect, Size};
use rustui_core::keyboard::{Key, KeyEvent, KeyState, Modifiers, NamedKey};
use rustui_render::text::SimpleTextSystem;
use rustui_widgets::{
    Align, AlignItems, Button, Column, Dialog, EventCtx, EventServices, Flex, Justify, Label,
    MeasureCtx, Overlay, Panel, SplitPane, Table, Tabs, TextInput, Theme, Widget, WidgetNode,
    WidgetTree,
};

fn theme() -> Theme {
    Theme::light()
}

fn measure(root: &mut WidgetNode, max: Size) {
    let theme = theme();
    let mut text = SimpleTextSystem::default();
    let mut ctx = MeasureCtx {
        text: &mut text,
        theme: &theme,
    };
    root.measure(&mut ctx, Constraints::loose(max));
}

fn layout(root: &mut WidgetNode, rect: Rect) {
    let theme = theme();
    let mut text = SimpleTextSystem::default();
    let mut ctx = rustui_widgets::LayoutCtx {
        text: &mut text,
        theme: &theme,
        scale_factor: 1.0,
    };
    root.layout(&mut ctx, rect);
}

fn measure_and_layout(root: &mut WidgetNode, rect: Rect) {
    measure(root, rect.size());
    layout(root, rect);
}

fn tab() -> Event {
    Event::Keyboard(KeyEvent::new(
        Key::Named(NamedKey::Tab),
        KeyState::Pressed,
        Modifiers::NONE,
    ))
}

fn shift_tab() -> Event {
    Event::Keyboard(KeyEvent::new(
        Key::Named(NamedKey::Tab),
        KeyState::Pressed,
        Modifiers::SHIFT,
    ))
}

fn assert_rect_inside(parent: Rect, child: Rect, context: &str) {
    assert!(child.width >= 0.0 && child.height >= 0.0, "{context}: negative size {child:?}");
    assert!(
        child.x >= parent.x - 0.01
            && child.y >= parent.y - 0.01
            && child.right() <= parent.right() + 0.01
            && child.bottom() <= parent.bottom() + 0.01,
        "{context}: {child:?} escapes {parent:?}"
    );
}

// ---------------------------------------------------------------------------
// Focus order
// ---------------------------------------------------------------------------

#[test]
fn focus_order_is_depth_first_and_wraps() {
    let first = WidgetNode::new(Button::new("first"));
    let first_id = first.id();
    let nested = WidgetNode::new(Column::new(0.0)).child(WidgetNode::new(TextInput::new()));
    let nested_id = nested.children()[0].id();
    let last = WidgetNode::new(Button::new("last"));
    let last_id = last.id();
    let mut tree = WidgetTree::new(
        WidgetNode::new(Column::new(0.0))
            .child(first)
            .child(WidgetNode::new(Label::new("not focusable")))
            .child(nested)
            .child(last),
    );
    let theme = theme();
    let mut text = SimpleTextSystem::default();
    tree.layout(&mut text, &theme, Size::new(300.0, 300.0), 1.0);
    let mut services = EventServices::new();

    for expected in [first_id, nested_id, last_id, first_id] {
        tree.dispatch(&tab(), &mut services);
        assert_eq!(tree.focused(), Some(expected), "tab order");
    }
    tree.dispatch(&shift_tab(), &mut services);
    assert_eq!(tree.focused(), Some(last_id), "shift-tab goes backwards");
}

#[test]
fn focus_skips_non_focusable_widgets() {
    let button = WidgetNode::new(Button::new("only"));
    let id = button.id();
    let mut tree = WidgetTree::new(
        WidgetNode::new(Column::new(0.0))
            .child(WidgetNode::new(Label::new("label")))
            .child(button)
            .child(WidgetNode::new(Label::new("another label"))),
    );
    let theme = theme();
    let mut text = SimpleTextSystem::default();
    tree.layout(&mut text, &theme, Size::new(200.0, 200.0), 1.0);
    let mut services = EventServices::new();
    tree.dispatch(&tab(), &mut services);
    assert_eq!(tree.focused(), Some(id));
    tree.dispatch(&tab(), &mut services);
    assert_eq!(tree.focused(), Some(id), "wraps to the only focusable widget");
}

// ---------------------------------------------------------------------------
// Event propagation
// ---------------------------------------------------------------------------

struct Probe {
    name: &'static str,
    log: Rc<RefCell<Vec<String>>>,
    stop_on_capture: bool,
}

impl Widget for Probe {
    fn measure(
        &mut self,
        _ctx: &mut MeasureCtx<'_>,
        _children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        constraints.constrain(Size::new(10.0, 10.0))
    }

    fn layout(
        &mut self,
        ctx: &mut rustui_widgets::LayoutCtx<'_>,
        children: &mut [WidgetNode],
        rect: Rect,
    ) {
        // Keep children small so hit testing can miss them.
        for child in children {
            child.layout(ctx, Rect::new(rect.x, rect.y, 10.0, 10.0));
        }
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        _event: &Event,
    ) -> EventResult {
        self.log
            .borrow_mut()
            .push(format!("{:?}:{}", ctx.phase, self.name));
        if self.stop_on_capture && ctx.phase == EventPhase::Capture {
            EventResult {
                stop_propagation: true,
                ..EventResult::HANDLED
            }
        } else {
            EventResult::HANDLED
        }
    }
}

fn probe(name: &'static str, log: &Rc<RefCell<Vec<String>>>, stop_on_capture: bool) -> WidgetNode {
    WidgetNode::new(Probe {
        name,
        log: Rc::clone(log),
        stop_on_capture,
    })
}

fn press() -> Event {
    Event::Pointer(PointerEvent::new(Point::new(1.0, 1.0), PointerKind::Down))
}

#[test]
fn events_travel_capture_target_then_bubble() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut tree = WidgetTree::new(
        probe("root", &log, false).child(
            probe("middle", &log, false).child(probe("leaf", &log, false)),
        ),
    );
    let theme = theme();
    let mut text = SimpleTextSystem::default();
    tree.layout(&mut text, &theme, Size::new(100.0, 100.0), 1.0);
    tree.dispatch(&press(), &mut EventServices::new());
    assert_eq!(
        *log.borrow(),
        vec![
            "Capture:root",
            "Capture:middle",
            "Target:leaf",
            "Bubble:middle",
            "Bubble:root",
        ]
    );
}

#[test]
fn stopping_in_capture_prevents_deeper_phases() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut tree = WidgetTree::new(
        probe("root", &log, true).child(probe("leaf", &log, false)),
    );
    let theme = theme();
    let mut text = SimpleTextSystem::default();
    tree.layout(&mut text, &theme, Size::new(100.0, 100.0), 1.0);
    let outcome = tree.dispatch(&press(), &mut EventServices::new());
    assert!(outcome.handled);
    assert_eq!(*log.borrow(), vec!["Capture:root"]);
}

#[test]
fn unhit_pointer_events_reach_the_root() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut tree = WidgetTree::new(
        probe("root", &log, false).child(probe("leaf", &log, false)),
    );
    let theme = theme();
    let mut text = SimpleTextSystem::default();
    tree.layout(&mut text, &theme, Size::new(100.0, 100.0), 1.0);
    // The leaf measures 10x10 at the origin; press far outside it.
    let outside = Event::Pointer(PointerEvent::new(Point::new(80.0, 80.0), PointerKind::Down));
    tree.dispatch(&outside, &mut EventServices::new());
    assert_eq!(*log.borrow(), vec!["Target:root"]);
}

// ---------------------------------------------------------------------------
// Layout invariants
// ---------------------------------------------------------------------------

#[test]
fn containers_place_children_inside_themselves() {
    let mut panel = WidgetNode::new(Panel::new().padding(Edges::all(8.0)))
        .child(WidgetNode::new(Column::new(4.0))
            .child(WidgetNode::new(Label::new("one")))
            .child(WidgetNode::new(Flex::row().align(AlignItems::Center))
                .child(WidgetNode::new(Label::new("two")))
                .child(WidgetNode::new(Label::new("three")))))
        .child(WidgetNode::new(Overlay::new().align(Align::End).justify(Justify::End))
            .child(WidgetNode::new(Label::new("overlay"))));
    let rect = Rect::new(0.0, 0.0, 320.0, 200.0);
    measure_and_layout(&mut panel, rect);

    let mut stack = vec![(&panel, rect)];
    while let Some((node, parent)) = stack.pop() {
        for child in node.children() {
            assert_rect_inside(parent, child.rect(), "container child");
            stack.push((child, child.rect()));
        }
    }
}

#[test]
fn split_panes_tile_their_rectangle() {
    let mut split = WidgetNode::new(SplitPane::new().divider(4.0))
        .child(WidgetNode::new(Label::new("left")))
        .child(WidgetNode::new(Label::new("right")));
    let rect = Rect::new(0.0, 0.0, 200.0, 100.0);
    measure_and_layout(&mut split, rect);
    let left = split.children()[0].rect();
    let right = split.children()[1].rect();
    assert_rect_inside(rect, left, "left pane");
    assert_rect_inside(rect, right, "right pane");
    assert!((left.width + 4.0 + right.width - rect.width).abs() < 0.01);
}

#[test]
fn table_cells_stay_inside_the_table() {
    let mut table = WidgetNode::new(Table::new(3).spacing(2.0))
        .child(WidgetNode::new(Label::new("a")))
        .child(WidgetNode::new(Label::new("bb")))
        .child(WidgetNode::new(Label::new("ccc")))
        .child(WidgetNode::new(Label::new("d")))
        .child(WidgetNode::new(Label::new("ee")));
    let rect = Rect::new(0.0, 0.0, 300.0, 100.0);
    measure_and_layout(&mut table, rect);
    for child in table.children() {
        assert_rect_inside(rect, child.rect(), "table cell");
    }
}

#[test]
fn tabs_host_the_selected_page_inside_the_panel() {
    let mut tabs = WidgetNode::new(Tabs::new(["One", "Two"]))
        .child(WidgetNode::new(Label::new("first")))
        .child(WidgetNode::new(Label::new("second")));
    let rect = Rect::new(0.0, 0.0, 200.0, 120.0);
    measure_and_layout(&mut tabs, rect);
    let page = tabs.children()[0].rect();
    assert_rect_inside(rect, page, "selected page");
    assert!(page.y >= 28.0, "below the tab bar: {page:?}");
    assert_eq!(tabs.children()[1].rect(), Rect::ZERO);
}

#[test]
fn dialog_content_is_inside_the_centered_box() {
    let mut dialog = WidgetNode::new(Dialog::new("Title").open(true).width(200.0).height(120.0))
        .child(WidgetNode::new(Label::new("content")));
    let rect = Rect::new(0.0, 0.0, 400.0, 300.0);
    measure_and_layout(&mut dialog, rect);
    let content = dialog.children()[0].rect();
    assert_rect_inside(rect, content, "dialog content");
    assert!((content.center().x - 200.0).abs() < 20.0);
    assert!((content.center().y - 150.0).abs() < 40.0);
}

#[test]
fn layout_is_deterministic_and_scale_independent() {
    fn build() -> WidgetNode {
        WidgetNode::new(Panel::new().padding(Edges::all(6.0))).child(
            WidgetNode::new(Flex::row().justify(Justify::SpaceBetween).spacing(4.0))
                .child(WidgetNode::new(Label::new("a")))
                .child(WidgetNode::new(Label::new("bb"))),
        )
    }

    let mut first = build();
    measure_and_layout(&mut first, Rect::new(0.0, 0.0, 200.0, 80.0));
    let snapshot: Vec<Rect> = first.children()[0]
        .children()
        .iter()
        .map(WidgetNode::rect)
        .collect();

    // Running again is idempotent.
    measure_and_layout(&mut first, Rect::new(0.0, 0.0, 200.0, 80.0));
    let again: Vec<Rect> = first.children()[0]
        .children()
        .iter()
        .map(WidgetNode::rect)
        .collect();
    assert_eq!(snapshot, again);

    // A different scale factor does not change logical geometry.
    let mut second = build();
    measure(&mut second, Size::new(200.0, 80.0));
    let theme = theme();
    let mut text = SimpleTextSystem::default();
    let mut ctx = rustui_widgets::LayoutCtx {
        text: &mut text,
        theme: &theme,
        scale_factor: 2.0,
    };
    second.layout(&mut ctx, Rect::new(0.0, 0.0, 200.0, 80.0));
    let scaled: Vec<Rect> = second.children()[0]
        .children()
        .iter()
        .map(WidgetNode::rect)
        .collect();
    assert_eq!(snapshot, scaled);
}

#[test]
fn children_never_get_negative_sizes() {
    let mut row = WidgetNode::new(Flex::row().spacing(50.0))
        .child(WidgetNode::new(Label::new("aaaaaaaaaaaaaaaaaaaa")))
        .child(WidgetNode::new(Label::new("bbbbbbbbbbbbbbbbbbbb")));
    measure_and_layout(&mut row, Rect::new(0.0, 0.0, 40.0, 20.0));
    for child in row.children() {
        assert!(child.rect().width >= 0.0);
        assert!(child.rect().height >= 0.0);
    }
}

