//! Layout containers and a decorated panel.

use rustui_core::accessibility::Role;
use rustui_core::color::Color;
use rustui_core::geometry::{Constraints, Edges, Rect, Size};
use rustui_render::command::Path;

use crate::context::{LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// Cross-axis alignment for [`Column`] and [`Row`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Align {
    /// Align to the start edge.
    Start,
    /// Center.
    Center,
    /// Align to the end edge.
    End,
    /// Fill the available cross-axis space.
    #[default]
    Stretch,
}

/// Stacks children vertically.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Column {
    /// Gap between children.
    pub spacing: f32,
    /// Cross-axis alignment.
    pub align: Align,
}

impl Column {
    /// Creates a column with `spacing`.
    #[must_use]
    pub fn new(spacing: f32) -> Self {
        Self {
            spacing,
            align: Align::default(),
        }
    }

    /// Sets cross-axis alignment.
    #[must_use]
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }
}

impl Widget for Column {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let child_constraints = Constraints::loose(constraints.max);
        let mut width = 0.0_f32;
        let mut height = 0.0_f32;
        for (index, child) in children.iter_mut().enumerate() {
            let size = child.measure(ctx, child_constraints);
            width = width.max(size.width);
            if index > 0 {
                height += self.spacing;
            }
            height += size.height;
        }
        constraints.constrain(Size::new(width, height))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        let mut y = rect.y;
        for child in children {
            let measured = child.measured_size();
            let height = measured.height.min((rect.bottom() - y).max(0.0));
            let width = match self.align {
                Align::Stretch => rect.width,
                _ => measured.width.min(rect.width),
            };
            let x = match self.align {
                Align::Center => rect.x + (rect.width - width) / 2.0,
                Align::End => rect.right() - width,
                Align::Start | Align::Stretch => rect.x,
            };
            child.layout(ctx, Rect::new(x, y, width, height));
            y += height + self.spacing;
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Column;
    }
}

/// Stacks children horizontally.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Row {
    /// Gap between children.
    pub spacing: f32,
    /// Cross-axis alignment.
    pub align: Align,
}

impl Row {
    /// Creates a row with `spacing`.
    #[must_use]
    pub fn new(spacing: f32) -> Self {
        Self {
            spacing,
            align: Align::default(),
        }
    }

    /// Sets cross-axis alignment.
    #[must_use]
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }
}

impl Widget for Row {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let child_constraints = Constraints::loose(constraints.max);
        let mut width = 0.0_f32;
        let mut height = 0.0_f32;
        for (index, child) in children.iter_mut().enumerate() {
            let size = child.measure(ctx, child_constraints);
            height = height.max(size.height);
            if index > 0 {
                width += self.spacing;
            }
            width += size.width;
        }
        constraints.constrain(Size::new(width, height))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        let mut x = rect.x;
        for child in children {
            let measured = child.measured_size();
            let width = measured.width.min((rect.right() - x).max(0.0));
            let height = match self.align {
                Align::Stretch => rect.height,
                _ => measured.height.min(rect.height),
            };
            let y = match self.align {
                Align::Center => rect.y + (rect.height - height) / 2.0,
                Align::End => rect.bottom() - height,
                Align::Start | Align::Stretch => rect.y,
            };
            child.layout(ctx, Rect::new(x, y, width, height));
            x += width + self.spacing;
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Row;
    }
}

/// Overlays children in the same rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stack;

impl Stack {
    /// Creates a stack.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Widget for Stack {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let mut size = Size::ZERO;
        for child in children {
            size = size.max(child.measure(ctx, Constraints::loose(constraints.max)));
        }
        constraints.constrain(size)
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        for child in children {
            child.layout(ctx, rect);
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Panel;
    }
}

/// A rectangular border.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Border {
    /// Line width.
    pub width: f32,
    /// Line color.
    pub color: Color,
}

impl Border {
    /// Creates a border.
    #[must_use]
    pub fn new(width: f32, color: Color) -> Self {
        Self { width, color }
    }
}

/// A decorated container with padding and an optional background and border.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Panel {
    /// Fill color.
    pub background: Option<Color>,
    /// Border.
    pub border: Option<Border>,
    /// Inner spacing.
    pub padding: Edges,
    /// Corner radius.
    pub radius: f32,
}

impl Panel {
    /// An undecorated panel.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the background.
    #[must_use]
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// Sets the border.
    #[must_use]
    pub fn border(mut self, border: Border) -> Self {
        self.border = Some(border);
        self
    }

    /// Sets padding.
    #[must_use]
    pub fn padding(mut self, padding: Edges) -> Self {
        self.padding = padding;
        self
    }

    /// Sets the corner radius.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

impl Widget for Panel {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let inner = constraints.deflate(self.padding);
        let mut size = Size::ZERO;
        for child in children {
            size = size.max(child.measure(ctx, inner));
        }
        let size = Size::new(
            size.width + self.padding.horizontal_sum(),
            size.height + self.padding.vertical_sum(),
        );
        constraints.constrain(size)
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        let inner = rect.inset(self.padding);
        for child in children {
            child.layout(ctx, inner);
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        if let Some(background) = self.background {
            if self.radius > 0.0 {
                ctx.painter
                    .fill_path(&Path::rounded_rect(rect, self.radius), background);
            } else {
                ctx.painter.fill_rect(rect, background);
            }
        }
        if let Some(border) = self.border {
            if self.radius > 0.0 {
                ctx.painter.stroke_path(
                    &Path::rounded_rect(rect, self.radius),
                    border.width,
                    border.color,
                );
            } else {
                ctx.painter.stroke_rect(rect, border.width, border.color);
            }
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Panel;
    }
}

#[cfg(test)]
mod tests {
    use rustui_core::geometry::{Constraints, Size};
    use rustui_render::text::SimpleTextSystem;

    use super::*;
    use crate::label::Label;
    use crate::theme::Theme;

    #[test]
    fn column_stacks_children() {
        let mut root = WidgetNode::new(Column::new(4.0))
            .child(WidgetNode::new(Label::new("one")))
            .child(WidgetNode::new(Label::new("two")));
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        let mut ctx = MeasureCtx {
            text: &mut text,
            theme: &theme,
        };
        let size = root.measure(&mut ctx, Constraints::loose(Size::new(100.0, 100.0)));
        assert!(size.height > 20.0);

        let mut ctx = LayoutCtx {
            text: &mut text,
            theme: &theme,
            scale_factor: 1.0,
        };
        root.layout(&mut ctx, Rect::new(0.0, 0.0, 100.0, 100.0));

        let first = root.children()[0].rect();
        let second = root.children()[1].rect();
        assert_eq!(first.y, 0.0);
        assert_eq!(second.y, first.height + 4.0);
    }

    #[test]
    fn panel_insets_children() {
        let mut root = WidgetNode::new(Panel::new().padding(Edges::all(5.0)))
            .child(WidgetNode::new(Label::new("x")));
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        let mut ctx = MeasureCtx {
            text: &mut text,
            theme: &theme,
        };
        root.measure(&mut ctx, Constraints::loose(Size::new(100.0, 100.0)));
        let mut ctx = LayoutCtx {
            text: &mut text,
            theme: &theme,
            scale_factor: 1.0,
        };
        root.layout(&mut ctx, Rect::new(0.0, 0.0, 100.0, 100.0));
        assert_eq!(root.children()[0].rect(), Rect::new(5.0, 5.0, 90.0, 90.0));
    }
}
