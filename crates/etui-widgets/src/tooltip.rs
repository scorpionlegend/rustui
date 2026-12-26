//! A simple tooltip wrapper.

use etui_core::accessibility::{AccessNode, Role};
use etui_core::event::{Event, EventResult, PointerKind};
use etui_core::geometry::{Constraints, Point, Rect, Size};
use etui_render::command::Path;

use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// Wraps a child and shows tooltip text while hovered.
pub struct Tooltip {
    text: String,
    hovered: bool,
}

impl Tooltip {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self { Self { text: text.into(), hovered: false } }
    #[must_use] pub fn text(mut self, text: impl Into<String>) -> Self { self.text = text.into(); self }
}

impl Widget for Tooltip {
    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, children: &mut [WidgetNode], constraints: Constraints) -> Size {
        let mut size = Size::ZERO;
        for child in children { size = size.max(child.measure(ctx, constraints)); }
        constraints.constrain(size)
    }
    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        for child in children { child.layout(ctx, rect); }
    }
    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        if !self.hovered || self.text.is_empty() { return; }
        let style = ctx.theme.text_style();
        let m = ctx.text.measure(&self.text, &style, None);
        let pad = 6.0;
        let w = m.size.width + pad * 2.0;
        let h = m.size.height + pad * 2.0;
        let x = ctx.rect.x;
        let y = (ctx.rect.y - h - 4.0).max(0.0);
        let rect = Rect::new(x, y, w, h);
        let shape = Path::rounded_rect(rect, 4.0);
        ctx.painter.fill_path(&shape, ctx.theme.surface);
        ctx.painter.stroke_path(&shape, 1.0, ctx.theme.border);
        let shaped = ctx.text.shape(&self.text, &style, Some((w - pad*2.0).max(1.0)));
        let o = Point::new(rect.x + pad, rect.y + pad);
        for run in shaped.runs() { ctx.painter.draw_text(o, run); }
    }
    fn event(&mut self, ctx: &mut EventCtx<'_>, _children: &mut [WidgetNode], event: &Event) -> EventResult {
        match event {
            Event::Pointer(p) => match p.kind {
                PointerKind::Move | PointerKind::Enter => {
                    let h = ctx.rect.contains(p.position);
                    if h != self.hovered { self.hovered = h; ctx.request_redraw(); }
                    EventResult::IGNORED
                }
                PointerKind::Leave => { if self.hovered { self.hovered = false; ctx.request_redraw(); } EventResult::IGNORED }
                _ => EventResult::IGNORED,
            },
            _ => EventResult::IGNORED,
        }
    }
    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::Panel;
        node.label = Some(self.text.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::WidgetNode; use crate::tree::WidgetTree; use crate::theme::Theme;
    use etui_core::geometry::Size; use etui_render::text::SimpleTextSystem;
    use crate::label::Label;
    #[test]
    fn tooltip_measures_child() {
        let tip = WidgetNode::new(Tooltip::new("Help")).child(WidgetNode::new(Label::new("Hi")));
        let mut tree = WidgetTree::new(tip);
        let theme = Theme::light(); let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(200.0, 40.0), 1.0);
        let access = tree.accessibility_tree();
        assert_eq!(access.label.as_deref(), Some("Help"));
    }
}
