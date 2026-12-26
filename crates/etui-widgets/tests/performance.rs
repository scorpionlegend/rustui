//! Performance-oriented checks for large mailboxes/documents.

use std::cell::Cell;
use std::rc::Rc;

use etui_core::geometry::{Constraints, Point, Rect, Size};
use etui_render::scene::Scene;
use etui_render::text::SimpleTextSystem;
use etui_widgets::{LayoutCtx, MeasureCtx, Theme, VirtualList, WidgetNode};

#[test]
fn virtual_list_paints_only_visible_rows_for_large_mailbox() {
    let painted = Rc::new(Cell::new(0usize));
    let painted_hook = Rc::clone(&painted);
    let mut list = WidgetNode::new(VirtualList::new(24.0, 100_000, move |_index, _rect, _ctx| {
        painted_hook.set(painted_hook.get() + 1);
    }));

    let theme = Theme::light();
    let mut text = SimpleTextSystem::default();
    let mut measure = MeasureCtx {
        text: &mut text,
        theme: &theme,
    };
    list.measure(&mut measure, Constraints::tight(Size::new(400.0, 240.0)));
    let mut layout = LayoutCtx {
        text: &mut text,
        theme: &theme,
        scale_factor: 1.0,
    };
    list.layout(&mut layout, Rect::from_origin_size(Point::ZERO, Size::new(400.0, 240.0)));

    let mut scene = Scene::new();
    list.paint(&mut scene, &mut text, &theme, 1.0);

    // 240px viewport / 24px rows = 10 visible rows (plus possible partial).
    assert!(painted.get() <= 12, "should paint only visible rows, painted {}", painted.get());
    assert!(painted.get() >= 10, "should paint visible rows, painted {}", painted.get());
}

#[test]
fn virtual_list_scrolls_within_large_range() {
    let mut list = VirtualList::new(20.0, 100_000, |_index, _rect, _ctx| {});
    list.set_offset(1_999_980.0); // near bottom (100000*20 - 20)
    assert!(list.offset() >= 0.0);
    let range = list.visible_range();
    assert!(range.end <= 100_000);
}

#[test]
#[ignore = "performance benchmark; run manually with --ignored --nocapture"]
fn benchmark_virtual_list_large_mailbox() {
    use std::time::Instant;
    let mut list = WidgetNode::new(VirtualList::new(24.0, 100_000, |_index, _rect, _ctx| {}));
    let theme = Theme::light();
    let mut text = SimpleTextSystem::default();

    let start = Instant::now();
    let mut measure = MeasureCtx { text: &mut text, theme: &theme };
    list.measure(&mut measure, Constraints::tight(Size::new(400.0, 600.0)));
    let mut layout = LayoutCtx { text: &mut text, theme: &theme, scale_factor: 1.0 };
    list.layout(&mut layout, Rect::from_origin_size(Point::ZERO, Size::new(400.0, 600.0)));
    let layout_ms = start.elapsed().as_secs_f64() * 1000.0;

    let start = Instant::now();
    let mut scene = Scene::new();
    list.paint(&mut scene, &mut text, &theme, 1.0);
    let paint_ms = start.elapsed().as_secs_f64() * 1000.0;

    eprintln!("virtual_list 100k rows: layout={layout_ms:.3}ms paint={paint_ms:.3}ms");
    assert!(layout_ms >= 0.0);
    assert!(paint_ms >= 0.0);
}
