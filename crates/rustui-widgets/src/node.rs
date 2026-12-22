//! Widget nodes: the retained tree structure.

use rustui_core::accessibility::{AccessNode, Role};
use rustui_core::event::{Event, EventResult};
use rustui_core::geometry::{Constraints, Point, Rect, Size};
use rustui_core::id::WidgetId;
use rustui_core::ime::ImeContext;
use rustui_core::text_input::TextInputClient;
use rustui_render::painter::Painter;
use rustui_render::text::TextSystem;

use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::theme::Theme;
use crate::widget::Widget;

/// One widget in the retained tree.
///
/// The node owns the boxed widget and its children. Widgets receive their
/// children as slices, which keeps custom widgets and built-ins on exactly the
/// same footing.
pub struct WidgetNode {
    id: WidgetId,
    widget: Box<dyn Widget>,
    children: Vec<WidgetNode>,
    rect: Rect,
    measured: Size,
}

impl WidgetNode {
    /// Creates a node with a freshly allocated ID.
    #[must_use]
    pub fn new(widget: impl Widget) -> Self {
        Self::with_id(WidgetId::next(), widget)
    }

    /// Creates a node with an explicit ID.
    #[must_use]
    pub fn with_id(id: WidgetId, widget: impl Widget) -> Self {
        Self {
            id,
            widget: Box::new(widget),
            children: Vec::new(),
            rect: Rect::ZERO,
            measured: Size::ZERO,
        }
    }

    /// The node's ID.
    #[must_use]
    pub fn id(&self) -> WidgetId {
        self.id
    }

    /// The node's rectangle from the last layout.
    #[must_use]
    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// The size from the last measurement.
    #[must_use]
    pub fn measured_size(&self) -> Size {
        self.measured
    }

    /// The boxed widget.
    #[must_use]
    pub fn widget(&self) -> &dyn Widget {
        self.widget.as_ref()
    }

    /// The boxed widget, mutably.
    pub fn widget_mut(&mut self) -> &mut dyn Widget {
        self.widget.as_mut()
    }

    /// Children in painting order.
    #[must_use]
    pub fn children(&self) -> &[WidgetNode] {
        &self.children
    }

    /// Children in painting order, mutably.
    pub fn children_mut(&mut self) -> &mut Vec<WidgetNode> {
        &mut self.children
    }

    /// Adds a child in place.
    pub fn push_child(&mut self, child: WidgetNode) {
        self.children.push(child);
    }

    /// Adds a child and returns the node, for builder-style construction.
    #[must_use]
    pub fn child(mut self, child: WidgetNode) -> Self {
        self.children.push(child);
        self
    }

    /// Measures this subtree and caches the result.
    pub fn measure(&mut self, ctx: &mut MeasureCtx<'_>, constraints: Constraints) -> Size {
        let size = self.widget.measure(ctx, &mut self.children, constraints);
        self.measured = constraints.constrain(size);
        self.measured
    }

    /// Lays out this subtree in `rect`.
    pub fn layout(&mut self, ctx: &mut LayoutCtx<'_>, rect: Rect) {
        self.rect = rect;
        self.widget.layout(ctx, &mut self.children, rect);
    }

    /// Paints this subtree.
    pub fn paint(
        &mut self,
        painter: &mut dyn Painter,
        text: &mut dyn TextSystem,
        theme: &Theme,
        scale_factor: f32,
    ) {
        let clip = self.widget.clip_children();
        {
            let mut ctx = PaintCtx {
                painter,
                text,
                theme,
                rect: self.rect,
                scale_factor,
            };
            self.widget.paint(&mut ctx, &self.children);
        }

        if let Some(clip) = clip {
            painter.push_clip(clip);
        }
        for child in &mut self.children {
            child.paint(painter, text, theme, scale_factor);
        }
        if clip.is_some() {
            painter.pop_clip();
        }
    }

    /// Dispatches an event to this node's widget.
    pub fn dispatch(&mut self, ctx: &mut EventCtx<'_>, event: &Event) -> EventResult {
        ctx.rect = self.rect;
        self.widget.event(ctx, &mut self.children, event)
    }

    /// Dispatches an event to this node's widget with its own children.
    ///
    /// Unlike [`dispatch`](Self::dispatch) this does not overwrite
    /// [`EventCtx::rect`], so callers can supply a rect.
    pub fn dispatch_event(&mut self, ctx: &mut EventCtx<'_>, event: &Event) -> EventResult {
        self.widget.event(ctx, &mut self.children, event)
    }

    /// The deepest node containing `point`.
    #[must_use]
    pub fn hit_test(&self, point: Point) -> Option<WidgetId> {
        if !self.rect.contains(point) {
            return None;
        }
        for child in self.children.iter().rev() {
            if let Some(id) = child.hit_test(point) {
                return Some(id);
            }
        }
        Some(self.id)
    }

    /// The child indices from this node to `id`.
    #[must_use]
    pub fn path_to(&self, id: WidgetId) -> Option<Vec<usize>> {
        if self.id == id {
            return Some(Vec::new());
        }
        for (index, child) in self.children.iter().enumerate() {
            if let Some(mut path) = child.path_to(id) {
                path.insert(0, index);
                return Some(path);
            }
        }
        None
    }

    /// Resolves a path produced by [`WidgetNode::path_to`].
    pub fn node_at_mut(&mut self, path: &[usize]) -> Option<&mut WidgetNode> {
        let mut node = self;
        for &index in path {
            node = node.children.get_mut(index)?;
        }
        Some(node)
    }

    /// Collects focusable nodes in depth-first order.
    pub fn collect_focusables(&self, out: &mut Vec<WidgetId>) {
        if self.widget.focusable() {
            out.push(self.id);
        }
        for child in &self.children {
            child.collect_focusables(out);
        }
    }

    /// The text-input client of this node, if any.
    pub fn text_input(&mut self) -> Option<&mut dyn TextInputClient> {
        self.widget.text_input()
    }

    /// The IME context of this node's text client.
    pub fn ime_context(&mut self) -> Option<ImeContext> {
        self.widget.text_input().map(|client| client.ime_context())
    }

    /// Notifies this node's widget of a focus change.
    pub fn focus_changed(&mut self, focused: bool) {
        self.widget.focus_changed(focused);
    }

    /// Delivers an accessibility action to this node's widget.
    pub fn access_action(
        &mut self,
        ctx: &mut EventCtx<'_>,
        action: &rustui_core::accessibility::AccessAction,
    ) -> EventResult {
        ctx.rect = self.rect;
        self.widget.access_action(ctx, action)
    }

    /// The widget's text baseline from the last measure, if any.
    #[must_use]
    pub fn baseline(&self) -> Option<f32> {
        self.widget.baseline()
    }

    /// The rectangle of the node with `id`, from the last layout.
    #[must_use]
    pub fn rect_of(&self, id: WidgetId) -> Option<Rect> {
        if self.id == id {
            return Some(self.rect);
        }
        self.children.iter().find_map(|child| child.rect_of(id))
    }

    /// Toggles blinking carets in this subtree, returning the damaged area.
    pub fn blink_caret(&mut self) -> Option<Rect> {
        let mut damaged = self.widget.blink_caret();
        for child in &mut self.children {
            if let Some(rect) = child.blink_caret() {
                damaged = Some(damaged.map_or(rect, |existing| existing.union(rect)));
            }
        }
        damaged
    }

    /// Builds the accessibility subtree rooted here.
    #[must_use]
    pub fn accessibility(&self) -> AccessNode {
        let mut node = AccessNode::new(self.id, Role::Generic);
        node.bounds = self.rect;
        self.widget.accessibility(&mut node);
        for child in &self.children {
            node.children.push(child.accessibility());
        }
        node
    }
}
