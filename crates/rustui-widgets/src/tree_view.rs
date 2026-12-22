//! A tree view with expandable nodes.

use rustui_core::accessibility::{AccessAction, Role};
use rustui_core::color::Color;
use rustui_core::event::{Event, EventResult, PointerButton, PointerKind};
use rustui_core::geometry::{Constraints, Edges, Point, Rect, Size};
use rustui_core::keyboard::NamedKey;
use rustui_render::command::Path;

use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A container for [`TreeNode`]s.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tree {
    padding: Edges,
    background: Option<Color>,
}

impl Tree {
    /// An empty tree.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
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
}

impl Widget for Tree {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let inner = constraints.deflate(self.padding);
        let mut size = Size::ZERO;
        for child in children {
            let child_size = child.measure(ctx, inner);
            size.width = size.width.max(child_size.width);
            size.height += child_size.height;
        }
        constraints.constrain(Size::new(
            size.width + self.padding.horizontal_sum(),
            size.height + self.padding.vertical_sum(),
        ))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        let inner = rect.inset(self.padding);
        let mut y = inner.y;
        for child in children {
            let measured = child.measured_size();
            child.layout(ctx, Rect::new(inner.x, y, inner.width, measured.height));
            y += measured.height;
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        if let Some(background) = self.background {
            ctx.painter.fill_rect(ctx.rect, background);
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Tree;
    }
}

/// One expandable row in a [`Tree`].
///
/// Children are indented below the row and laid out only while expanded.
/// Clicking the row or pressing Left/Right expands and collapses it.
///
/// ```
/// use rustui_core::geometry::{Constraints, Size};
/// use rustui_render::text::SimpleTextSystem;
/// use rustui_widgets::{Label, Theme, TreeNode, WidgetNode};
///
/// let mut node = WidgetNode::new(TreeNode::new("folder").expanded(true))
///     .child(WidgetNode::new(Label::new("file.txt")));
/// let theme = Theme::light();
/// let mut text = SimpleTextSystem::default();
/// node.measure(&mut rustui_widgets::MeasureCtx { text: &mut text, theme: &theme }, Constraints::loose(Size::new(300.0, 300.0)));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    label: String,
    expanded: bool,
    indent: f32,
    arrow: f32,
    header_height: f32,
    hovered: bool,
    header_rect: Rect,
}

impl TreeNode {
    /// A collapsed node labelled `label`.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            expanded: false,
            indent: 16.0,
            arrow: 12.0,
            header_height: 0.0,
            hovered: false,
            header_rect: Rect::ZERO,
        }
    }

    /// Sets the initial expanded state.
    #[must_use]
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Sets the indentation per level.
    #[must_use]
    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = indent.max(0.0);
        self
    }

    /// Whether the node is expanded.
    #[must_use]
    pub fn is_expanded(&self) -> bool {
        self.expanded
    }

    /// Expands or collapses the node.
    pub fn set_expanded(&mut self, expanded: bool) {
        self.expanded = expanded;
    }

    /// The label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }
}

impl Widget for TreeNode {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let style = ctx.theme.text_style();
        let metrics = ctx.text.measure(&self.label, &style, None);
        self.header_height = metrics.size.height.max(style.line_height());
        let header_width = self.arrow + 8.0 + metrics.size.width;
        let mut size = Size::new(header_width, self.header_height);
        if self.expanded {
            let inner = Constraints::loose(Size::new(
                (constraints.max.width - self.indent).max(0.0),
                constraints.max.height,
            ));
            for child in children {
                let child_size = child.measure(ctx, inner);
                size.width = size.width.max(child_size.width + self.indent);
                size.height += child_size.height;
            }
        }
        constraints.constrain(size)
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        self.header_rect = Rect::new(rect.x, rect.y, rect.width, self.header_height);
        let mut y = rect.y + self.header_height;
        for child in children {
            if self.expanded {
                let measured = child.measured_size();
                child.layout(
                    ctx,
                    Rect::new(
                        rect.x + self.indent,
                        y,
                        (rect.width - self.indent).max(0.0),
                        measured.height,
                    ),
                );
                y += measured.height;
            } else {
                child.layout(ctx, Rect::ZERO);
            }
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let header = self.header_rect;
        if self.hovered {
            ctx.painter
                .fill_rect(header, ctx.theme.accent.with_alpha(24));
        }
        let center_y = header.y + header.height / 2.0;
        let tip = header.x + 4.0;
        let triangle = if self.expanded {
            Path::new()
                .move_to(Point::new(tip, center_y - 3.0))
                .line_to(Point::new(tip + self.arrow, center_y - 3.0))
                .line_to(Point::new(tip + self.arrow / 2.0, center_y + 4.0))
                .close()
        } else {
            Path::new()
                .move_to(Point::new(tip, center_y - 3.0))
                .line_to(Point::new(tip + self.arrow / 2.0 + 2.0, center_y + 1.0))
                .line_to(Point::new(tip, center_y + 5.0))
                .close()
        };
        ctx.painter.fill_path(&triangle, ctx.theme.muted_text);

        let style = ctx.theme.text_style();
        let origin = Point::new(tip + self.arrow + 8.0, header.y);
        let shaped = ctx.text.shape(&self.label, &style, None);
        for run in shaped.runs() {
            ctx.painter.draw_text(origin, run);
        }
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        match event {
            Event::Pointer(pointer) => match pointer.kind {
                PointerKind::Down
                    if pointer.button == Some(PointerButton::Primary)
                        && self.header_rect.contains(pointer.position) =>
                {
                    self.expanded = !self.expanded;
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                PointerKind::Enter | PointerKind::Move => {
                    if !self.hovered {
                        self.hovered = true;
                        ctx.request_redraw();
                    }
                    EventResult::IGNORED
                }
                PointerKind::Leave => {
                    if self.hovered {
                        self.hovered = false;
                        ctx.request_redraw();
                    }
                    EventResult::IGNORED
                }
                _ => EventResult::IGNORED,
            },
            Event::Keyboard(key) if key.is_pressed() => match key.named() {
                Some(NamedKey::ArrowRight) if !self.expanded => {
                    self.expanded = true;
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                Some(NamedKey::ArrowLeft) if self.expanded => {
                    self.expanded = false;
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                _ => EventResult::IGNORED,
            },
            _ => EventResult::IGNORED,
        }
    }

    fn access_action(
        &mut self,
        ctx: &mut EventCtx<'_>,
        action: &AccessAction,
    ) -> EventResult {
        match action {
            AccessAction::Expand => {
                self.expanded = true;
            }
            AccessAction::Collapse => {
                self.expanded = false;
            }
            AccessAction::Click => {
                self.expanded = !self.expanded;
            }
            _ => return EventResult::IGNORED,
        }
        ctx.request_redraw();
        EventResult::HANDLED
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::TreeItem;
        node.label = Some(self.label.clone());
        node.value = Some(if self.expanded { "expanded" } else { "collapsed" }.into());
        node.actions.push(if self.expanded {
            AccessAction::Collapse
        } else {
            AccessAction::Expand
        });
    }
}

#[cfg(test)]
mod tests {
    use rustui_core::event::EventPhase;
    use rustui_core::id::WidgetId;
    use rustui_core::keyboard::{Key, KeyEvent, KeyState, Modifiers};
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

    fn node() -> WidgetNode {
        WidgetNode::new(TreeNode::new("folder"))
            .child(WidgetNode::new(Label::new("file")))
    }

    #[test]
    fn collapsed_nodes_hide_children() {
        let mut root = node();
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        assert_eq!(root.children()[0].rect(), Rect::ZERO);
    }

    #[test]
    fn clicking_the_header_expands() {
        let mut root = node();
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        ctx.rect = Rect::new(0.0, 0.0, 200.0, 200.0);
        let mut pointer = rustui_core::event::PointerEvent::new(
            Point::new(6.0, 6.0),
            PointerKind::Down,
        );
        pointer.button = Some(PointerButton::Primary);
        assert!(root.dispatch_event(&mut ctx, &Event::Pointer(pointer)).handled);
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        assert!(root.children()[0].rect().height > 0.0);
        assert_eq!(root.children()[0].rect().x, 16.0);
    }

    #[test]
    fn arrow_keys_expand_and_collapse() {
        let mut root = node();
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        let right = Event::Keyboard(KeyEvent::new(
            Key::Named(NamedKey::ArrowRight),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        assert!(root.dispatch_event(&mut ctx, &right).handled);
        let left = Event::Keyboard(KeyEvent::new(
            Key::Named(NamedKey::ArrowLeft),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        assert!(root.dispatch_event(&mut ctx, &left).handled);
    }

    #[test]
    fn tree_stacks_nodes() {
        let mut root = WidgetNode::new(Tree::new().padding(Edges::all(4.0)))
            .child(WidgetNode::new(TreeNode::new("a")))
            .child(WidgetNode::new(TreeNode::new("b")));
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        let first = root.children()[0].rect();
        let second = root.children()[1].rect();
        assert_eq!(first.x, 4.0);
        assert_eq!(second.y, first.bottom());
    }
}
