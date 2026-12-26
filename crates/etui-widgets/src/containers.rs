//! Layout containers and a decorated panel.

use etui_core::accessibility::Role;
use etui_core::color::Color;
use etui_core::geometry::{Constraints, Edges, Rect, Size};
use etui_render::command::Path;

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

    fn accessibility(&self, node: &mut etui_core::accessibility::AccessNode) {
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

    fn accessibility(&self, node: &mut etui_core::accessibility::AccessNode) {
        node.role = Role::Row;
    }
}

/// Direction of a [`Flex`] container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlexDirection {
    /// Left to right.
    #[default]
    Row,
    /// Top to bottom.
    Column,
}

/// Distribution of free space along a [`Flex`] container's main axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Justify {
    /// Pack at the start.
    #[default]
    Start,
    /// Pack at the end.
    End,
    /// Center the group.
    Center,
    /// Equal space between items, none at the edges.
    SpaceBetween,
    /// Equal space around items, half at the edges.
    SpaceAround,
    /// Equal space between and at the edges.
    SpaceEvenly,
}

/// Cross-axis alignment for [`Flex`], including baseline alignment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlignItems {
    /// Align to the cross-axis start.
    Start,
    /// Center on the cross axis.
    Center,
    /// Align to the cross-axis end.
    End,
    /// Fill the cross axis.
    #[default]
    Stretch,
    /// Align the children's first text baselines.
    ///
    /// Falls back to [`AlignItems::Start`] for children without a baseline and
    /// in a column.
    Baseline,
}

/// A one-dimensional flex container with justification and alignment.
///
/// Children keep their intrinsic size. Free space along the main axis is
/// distributed according to [`Justify`]; the cross axis follows
/// [`AlignItems`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flex {
    /// Layout direction.
    pub direction: FlexDirection,
    /// Main-axis distribution.
    pub justify: Justify,
    /// Cross-axis alignment.
    pub align: AlignItems,
    /// Minimum gap between children.
    pub spacing: f32,
}

impl Flex {
    /// A row with `spacing`.
    #[must_use]
    pub fn new(direction: FlexDirection) -> Self {
        Self {
            direction,
            ..Self::default()
        }
    }

    /// A horizontal flex container.
    #[must_use]
    pub fn row() -> Self {
        Self::new(FlexDirection::Row)
    }

    /// A vertical flex container.
    #[must_use]
    pub fn column() -> Self {
        Self::new(FlexDirection::Column)
    }

    /// Sets the gap between children.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Sets main-axis distribution.
    #[must_use]
    pub fn justify(mut self, justify: Justify) -> Self {
        self.justify = justify;
        self
    }

    /// Sets cross-axis alignment.
    #[must_use]
    pub fn align(mut self, align: AlignItems) -> Self {
        self.align = align;
        self
    }
}

fn main_extent(size: Size, direction: FlexDirection) -> f32 {
    match direction {
        FlexDirection::Row => size.width,
        FlexDirection::Column => size.height,
    }
}

fn cross_extent(size: Size, direction: FlexDirection) -> f32 {
    match direction {
        FlexDirection::Row => size.height,
        FlexDirection::Column => size.width,
    }
}

fn from_main_cross(main: f32, cross: f32, direction: FlexDirection) -> Size {
    match direction {
        FlexDirection::Row => Size::new(main, cross),
        FlexDirection::Column => Size::new(cross, main),
    }
}

/// Start offset and gap between items for a justification mode.
fn justify_distribution(
    justify: Justify,
    free: f32,
    count: usize,
    spacing: f32,
) -> (f32, f32) {
    if count == 0 {
        return (0.0, spacing);
    }
    let n = count as f32;
    match justify {
        Justify::Start => (0.0, spacing),
        Justify::End => (free, spacing),
        Justify::Center => (free / 2.0, spacing),
        Justify::SpaceBetween => {
            if count > 1 {
                (0.0, spacing + free / (n - 1.0))
            } else {
                (0.0, spacing)
            }
        }
        Justify::SpaceAround => (free / (2.0 * n), spacing + free / n),
        Justify::SpaceEvenly => (free / (n + 1.0), spacing + free / (n + 1.0)),
    }
}

impl Widget for Flex {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let mut main = 0.0_f32;
        let mut cross = 0.0_f32;
        for (index, child) in children.iter_mut().enumerate() {
            if index > 0 {
                main += self.spacing;
            }
            let remaining = (main_extent(constraints.max, self.direction) - main).max(0.0);
            let child_constraints = match self.direction {
                FlexDirection::Row => Constraints::loose(Size::new(remaining, constraints.max.height)),
                FlexDirection::Column => Constraints::loose(Size::new(constraints.max.width, remaining)),
            };
            let size = child.measure(ctx, child_constraints);
            main += main_extent(size, self.direction);
            cross = cross.max(cross_extent(size, self.direction));
        }
        constraints.constrain(from_main_cross(main, cross, self.direction))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        let count = children.len();
        let (main_length, cross_length) = match self.direction {
            FlexDirection::Row => (rect.width, rect.height),
            FlexDirection::Column => (rect.height, rect.width),
        };
        let total: f32 = children
            .iter()
            .map(|child| main_extent(child.measured_size(), self.direction))
            .sum::<f32>()
            + if count > 1 {
                self.spacing * (count - 1) as f32
            } else {
                0.0
            };
        let free = (main_length - total).max(0.0);
        let (offset, gap) = justify_distribution(self.justify, free, count, self.spacing);

        let (main_start, cross_start) = match self.direction {
            FlexDirection::Row => (rect.x, rect.y),
            FlexDirection::Column => (rect.y, rect.x),
        };

        let baseline_group = matches!(self.align, AlignItems::Baseline)
            && matches!(self.direction, FlexDirection::Row);
        let max_baseline = if baseline_group {
            children
                .iter()
                .filter_map(|child| child.baseline())
                .fold(0.0_f32, f32::max)
        } else {
            0.0
        };

        let mut cursor = main_start + offset;
        for child in children {
            let measured = child.measured_size();
            let child_main = main_extent(measured, self.direction)
                .min((main_start + main_length - cursor).max(0.0));
            let child_cross = match self.align {
                AlignItems::Stretch => cross_length,
                _ => cross_extent(measured, self.direction).min(cross_length),
            };
            let cross_position = match self.align {
                AlignItems::Start | AlignItems::Stretch => cross_start,
                AlignItems::Center => cross_start + (cross_length - child_cross) / 2.0,
                AlignItems::End => cross_start + cross_length - child_cross,
                AlignItems::Baseline => {
                    if baseline_group {
                        let baseline = child.baseline().unwrap_or(0.0);
                        (cross_start + max_baseline - baseline).max(cross_start)
                    } else {
                        cross_start
                    }
                }
            };
            let child_rect = match self.direction {
                FlexDirection::Row => {
                    Rect::new(cursor, cross_position, child_main, child_cross)
                }
                FlexDirection::Column => {
                    Rect::new(cross_position, cursor, child_cross, child_main)
                }
            };
            child.layout(ctx, child_rect);
            cursor += child_main + gap;
        }
    }

    fn accessibility(&self, node: &mut etui_core::accessibility::AccessNode) {
        node.role = match self.direction {
            FlexDirection::Row => Role::Row,
            FlexDirection::Column => Role::Column,
        };
    }
}


/// Forces a child to a given width and/or height.
///
/// A missing dimension follows the incoming constraints, so
/// `SizedBox::height(200.0)` takes the available width and a fixed height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SizedBox {
    /// Fixed width, or `None` to follow constraints.
    pub width: Option<f32>,
    /// Fixed height, or `None` to follow constraints.
    pub height: Option<f32>,
}

impl SizedBox {
    /// Fixes both dimensions.
    #[must_use]
    pub fn new(size: Size) -> Self {
        Self {
            width: Some(size.width),
            height: Some(size.height),
        }
    }

    /// Fixes the width, following constraints for the height.
    #[must_use]
    pub fn width(width: f32) -> Self {
        Self {
            width: Some(width),
            height: None,
        }
    }

    /// Fixes the height, following constraints for the width.
    #[must_use]
    pub fn height(height: f32) -> Self {
        Self {
            width: None,
            height: Some(height),
        }
    }
}

impl Widget for SizedBox {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let desired = Size::new(
            self.width.unwrap_or_else(|| {
                if constraints.max.width.is_finite() {
                    constraints.max.width
                } else {
                    constraints.min.width
                }
            }),
            self.height.unwrap_or_else(|| {
                if constraints.max.height.is_finite() {
                    constraints.max.height
                } else {
                    constraints.min.height
                }
            }),
        );
        let size = constraints.constrain(desired);
        let inner = Constraints::tight(size);
        for child in children {
            child.measure(ctx, inner);
        }
        size
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        for child in children {
            child.layout(ctx, rect);
        }
    }

    fn accessibility(&self, node: &mut etui_core::accessibility::AccessNode) {
        node.role = Role::Panel;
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

    fn accessibility(&self, node: &mut etui_core::accessibility::AccessNode) {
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
    /// Accessible role (defaults to [`Role::Panel`]).
    pub accessible_role: Option<Role>,
    /// Accessible label for screen readers.
    pub accessible_label: Option<String>,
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

    /// Sets the accessible role (e.g. [`Role::StatusBar`], [`Role::Panel`]).
    #[must_use]
    pub fn accessible_role(mut self, role: Role) -> Self {
        self.accessible_role = Some(role);
        self
    }

    /// Sets the accessible label.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<String>) -> Self {
        self.accessible_label = Some(label.into());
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

    fn accessibility(&self, node: &mut etui_core::accessibility::AccessNode) {
        node.role = self.accessible_role.unwrap_or(Role::Panel);
        node.label = self.accessible_label.clone();
    }
}

#[cfg(test)]
mod tests {
    use etui_core::geometry::{Constraints, Size};
    use etui_render::text::{SimpleTextSystem, TextStyle};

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

    fn layout_tree(root: &mut WidgetNode, max: Size) {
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
    fn flex_row_centers_children() {
        let mut root = WidgetNode::new(Flex::row().justify(Justify::Center))
            .child(WidgetNode::new(Label::new("a")))
            .child(WidgetNode::new(Label::new("b")));
        layout_tree(&mut root, Size::new(100.0, 40.0));
        let first = root.children()[0].rect();
        let second = root.children()[1].rect();
        let group = first.width + second.width;
        assert!((first.x - (100.0 - group) / 2.0).abs() < 0.01);
        assert!((second.x - (first.x + first.width)).abs() < 0.01);
    }

    #[test]
    fn flex_space_between_pushes_last_to_the_end() {
        let mut root = WidgetNode::new(Flex::row().justify(Justify::SpaceBetween))
            .child(WidgetNode::new(Label::new("a")))
            .child(WidgetNode::new(Label::new("b")))
            .child(WidgetNode::new(Label::new("c")));
        layout_tree(&mut root, Size::new(120.0, 40.0));
        assert_eq!(root.children()[0].rect().x, 0.0);
        assert!((root.children()[2].rect().right() - 120.0).abs() < 0.01);
    }

    #[test]
    fn flex_space_evenly_has_equal_gaps() {
        let mut root = WidgetNode::new(Flex::row().justify(Justify::SpaceEvenly))
            .child(WidgetNode::new(Label::new("a")))
            .child(WidgetNode::new(Label::new("b")));
        layout_tree(&mut root, Size::new(100.0, 40.0));
        let first = root.children()[0].rect();
        let second = root.children()[1].rect();
        let leading = first.x;
        let middle = second.x - first.right();
        let trailing = 100.0 - second.right();
        assert!((leading - middle).abs() < 0.01);
        assert!((middle - trailing).abs() < 0.01);
    }

    #[test]
    fn flex_stretch_fills_the_cross_axis() {
        let mut root = WidgetNode::new(Flex::row())
            .child(WidgetNode::new(Label::new("a")));
        layout_tree(&mut root, Size::new(100.0, 60.0));
        assert_eq!(root.children()[0].rect().height, 60.0);
    }

    #[test]
    fn flex_align_end_positions_on_the_cross_axis() {
        let mut root = WidgetNode::new(Flex::row().align(AlignItems::End))
            .child(WidgetNode::new(Label::new("a")));
        layout_tree(&mut root, Size::new(100.0, 60.0));
        let child = root.children()[0].rect();
        assert!((child.bottom() - 60.0).abs() < 0.01);
    }

    #[test]
    fn flex_aligns_baselines() {
        let mut root = WidgetNode::new(Flex::row().align(AlignItems::Baseline))
            .child(WidgetNode::new(
                Label::new("small").with_style(TextStyle::new(10.0)),
            ))
            .child(WidgetNode::new(
                Label::new("big").with_style(TextStyle::new(20.0)),
            ));
        layout_tree(&mut root, Size::new(200.0, 80.0));
        let first = &root.children()[0];
        let second = &root.children()[1];
        let first_baseline = first.rect().y + first.baseline().expect("baseline");
        let second_baseline = second.rect().y + second.baseline().expect("baseline");
        assert!((first_baseline - second_baseline).abs() < 0.01);
    }

    #[test]
    fn flex_column_stacks_with_spacing() {
        let mut root = WidgetNode::new(Flex::column().spacing(4.0))
            .child(WidgetNode::new(Label::new("one")))
            .child(WidgetNode::new(Label::new("two")));
        layout_tree(&mut root, Size::new(100.0, 100.0));
        let first = root.children()[0].rect();
        let second = root.children()[1].rect();
        assert_eq!(first.y, 0.0);
        assert_eq!(second.y, first.height + 4.0);
    }

    #[test]
    fn flex_measures_intrinsically() {
        let mut root = WidgetNode::new(Flex::row().spacing(4.0))
            .child(WidgetNode::new(Label::new("aa")))
            .child(WidgetNode::new(Label::new("bb")));
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        let mut ctx = MeasureCtx {
            text: &mut text,
            theme: &theme,
        };
        let size = root.measure(&mut ctx, Constraints::loose(Size::new(1000.0, 1000.0)));
        let first = root.children()[0].measured_size();
        let second = root.children()[1].measured_size();
        assert!((size.width - (first.width + second.width + 4.0)).abs() < 0.01);
        assert!((size.height - first.height.max(second.height)).abs() < 0.01);
    }

    #[test]
    fn flex_respects_min_constraints() {
        let mut root = WidgetNode::new(Flex::row())
            .child(WidgetNode::new(Label::new("x")));
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        let mut ctx = MeasureCtx {
            text: &mut text,
            theme: &theme,
        };
        let size = root.measure(
            &mut ctx,
            Constraints::new(Size::new(200.0, 50.0), Size::new(300.0, 100.0)),
        );
        assert_eq!(size, Size::new(200.0, 50.0));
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


