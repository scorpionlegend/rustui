//! The widget trait.

use rustui_core::accessibility::{AccessAction, AccessNode};
use rustui_core::event::{Event, EventResult};
use rustui_core::geometry::{Constraints, Rect, Size};
use rustui_core::text_input::TextInputClient;

use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;

/// A UI element.
///
/// Widgets are stored as boxed trait objects inside [`WidgetNode`]s. Children
/// are owned by the node and passed to the widget's methods, so every widget
/// can decide how to measure, arrange, paint and route events for them.
///
/// Custom widgets are equal to built-ins: they use the same trait, the same
/// contexts and the same rendering and input contracts.
pub trait Widget: 'static {
    /// Computes the desired size under `constraints`.
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size;

    /// Assigns `rect` and arranges children.
    ///
    /// The default stacks every child in the same rectangle.
    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        let _ = ctx;
        for child in children {
            child.layout(ctx, rect);
        }
    }

    /// Paints the widget. Children are painted afterwards by the tree unless
    /// the widget clips them.
    fn paint(&mut self, ctx: &mut PaintCtx<'_>, children: &[WidgetNode]) {
        let _ = (ctx, children);
    }

    /// Handles an event during capture, target or bubble phase.
    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        let _ = (ctx, children, event);
        EventResult::IGNORED
    }

    /// Whether the widget can receive keyboard focus.
    fn focusable(&self) -> bool {
        false
    }

    /// Exposes a text-input client for IME and keyboard routing.
    ///
    /// Widgets embedding a rich-text editor return that editor here. Advanced
    /// editing does not need to use RustUI's built-in text input.
    fn text_input(&mut self) -> Option<&mut dyn TextInputClient> {
        None
    }

    /// Called when keyboard focus changes.
    ///
    /// Widgets that embed a [`TextInputClient`] should forward this to it.
    fn focus_changed(&mut self, focused: bool) {
        let _ = focused;
    }

    /// Toggles an animated caret, returning the rectangle that needs repaint.
    ///
    /// The default does nothing. [`crate::TextInput`] uses this for caret
    /// blinking so an application can repaint only the caret instead of the
    /// whole window.
    fn blink_caret(&mut self) -> Option<Rect> {
        None
    }

    /// Distance from the widget's top edge to its first text baseline.
    ///
    /// Containers use it to align children along a shared baseline. The value
    /// is normally cached during [`measure`](Self::measure); the default `None`
    /// means the widget has no meaningful baseline.
    fn baseline(&self) -> Option<f32> {
        None
    }

    /// Handles an accessibility action requested by assistive technology.
    ///
    /// Widgets advertise the actions they support in
    /// [`accessibility`](Self::accessibility); the platform routes a request
    /// back here with the target widget's context.
    fn access_action(&mut self, ctx: &mut EventCtx<'_>, action: &AccessAction) -> EventResult {
        let _ = (ctx, action);
        EventResult::IGNORED
    }

    /// Fills in accessibility data for this widget.
    fn accessibility(&self, node: &mut AccessNode) {
        let _ = node;
    }

    /// An optional clip rectangle applied to children.
    fn clip_children(&self) -> Option<Rect> {
        None
    }
}
