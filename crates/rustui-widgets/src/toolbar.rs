//! A horizontal toolbar container.

use rustui_core::accessibility::Role;
use rustui_core::color::Color;
use rustui_core::geometry::{Constraints, Edges, Rect, Size};

use crate::containers::AlignItems;
use crate::context::{LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A horizontal strip of controls with spacing, padding and a background.
///
/// Children keep their intrinsic width and are aligned on the cross axis
/// (stretched by default).
///
/// ```
/// use rustui_core::geometry::{Constraints, Size};
/// use rustui_render::text::SimpleTextSystem;
/// use rustui_widgets::{Button, Theme, Toolbar, WidgetNode};
///
/// let mut toolbar = WidgetNode::new(Toolbar::new().spacing(8.0))
///     .child(WidgetNode::new(Button::new("Open")))
///     .child(WidgetNode::new(Button::new("Save")));
/// let theme = Theme::light();
/// let mut text = SimpleTextSystem::default();
/// toolbar.measure(&mut rustui_widgets::MeasureCtx { text: &mut text, theme: &theme }, Constraints::loose(Size::new(300.0, 40.0)));
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Toolbar {
    spacing: f32,
    align: AlignItems,
    padding: Edges,
    background: Option<Color>,
    border: Option<Color>,
}

impl Toolbar {
    /// An empty toolbar.
    #[must_use]
    pub fn new() -> Self {
        Self {
            spacing: 4.0,
            align: AlignItems::Stretch,
            padding: Edges::new(4.0, 8.0, 4.0, 8.0),
            background: None,
            border: None,
        }
    }

    /// Sets the gap between children.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Sets cross-axis alignment.
    #[must_use]
    pub fn align(mut self, align: AlignItems) -> Self {
        self.align = align;
        self
    }

    /// Sets inner padding.
    #[must_use]
    pub fn padding(mut self, padding: Edges) -> Self {
        self.padding = padding;
        self
    }

    /// Sets the background color.
    #[must_use]
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// Draws a one-pixel bottom border in `color`.
    #[must_use]
    pub fn border(mut self, color: Color) -> Self {
        self.border = Some(color);
        self
    }
}

impl Widget for Toolbar {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let inner = constraints.deflate(self.padding);
        let mut width = 0.0_f32;
        let mut height = 0.0_f32;
        for (index, child) in children.iter_mut().enumerate() {
            if index > 0 {
                width += self.spacing;
            }
            let size = child.measure(ctx, inner);
            width += size.width;
            height = height.max(size.height);
        }
        constraints.constrain(Size::new(
            width + self.padding.horizontal_sum(),
            height + self.padding.vertical_sum(),
        ))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        let inner = rect.inset(self.padding);
        let mut x = inner.x;
        for child in children {
            let measured = child.measured_size();
            let width = measured.width.min((inner.right() - x).max(0.0));
            let height = match self.align {
                AlignItems::Stretch => inner.height,
                _ => measured.height.min(inner.height),
            };
            let y = match self.align {
                AlignItems::Center => inner.y + (inner.height - height) / 2.0,
                AlignItems::End => inner.bottom() - height,
                AlignItems::Start | AlignItems::Stretch | AlignItems::Baseline => inner.y,
            };
            child.layout(ctx, Rect::new(x, y, width, height));
            x += width + self.spacing;
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        if let Some(background) = self.background {
            ctx.painter.fill_rect(rect, background);
        }
        if let Some(border) = self.border
            && rect.height > 0.0
        {
            ctx.painter.fill_rect(
                Rect::new(rect.x, rect.bottom() - 1.0, rect.width, 1.0),
                border,
            );
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Toolbar;
    }
}

#[cfg(test)]
mod tests {
    use rustui_render::scene::PaintCommand;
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

    fn toolbar() -> WidgetNode {
        WidgetNode::new(Toolbar::new().spacing(6.0).padding(Edges::new(2.0, 4.0, 2.0, 4.0)))
            .child(WidgetNode::new(Label::new("a")))
            .child(WidgetNode::new(Label::new("bb")))
    }

    #[test]
    fn lays_children_left_to_right_with_spacing() {
        let mut root = toolbar();
        measure_and_layout(&mut root, Size::new(200.0, 40.0));
        let first = root.children()[0].rect();
        let second = root.children()[1].rect();
        assert_eq!(first.x, 4.0);
        assert_eq!(second.x, first.right() + 6.0);
    }

    #[test]
    fn stretches_children_on_the_cross_axis_by_default() {
        let mut root = toolbar();
        measure_and_layout(&mut root, Size::new(200.0, 40.0));
        assert_eq!(root.children()[0].rect().height, 36.0);
    }

    #[test]
    fn centers_children_on_the_cross_axis() {
        let mut root = WidgetNode::new(Toolbar::new().align(AlignItems::Center))
            .child(WidgetNode::new(Label::new("a")));
        measure_and_layout(&mut root, Size::new(200.0, 40.0));
        let child = root.children()[0].rect();
        assert!((child.center().y - 20.0).abs() < 0.01);
    }

    #[test]
    fn paints_background_and_bottom_border() {
        use rustui_core::color::Color;
        use rustui_render::scene::Scene;

        let mut root = WidgetNode::new(
            Toolbar::new()
                .background(Color::WHITE)
                .border(Color::BLACK),
        );
        measure_and_layout(&mut root, Size::new(100.0, 30.0));
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: Rect::new(0.0, 0.0, 100.0, 30.0),
            scale_factor: 1.0,
        };
        root.widget_mut().paint(&mut ctx, &[]);
        assert!(matches!(
            scene.commands()[0],
            PaintCommand::FillRect { color, .. } if color == Color::WHITE
        ));
        assert!(matches!(
            scene.commands()[1],
            PaintCommand::FillRect { rect, .. } if rect.y == 29.0
        ));
    }
}
