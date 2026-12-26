//! Contexts passed to widget lifecycle methods.

use etui_core::clipboard::Clipboard;
use etui_core::cursor::CursorIcon;
use etui_core::event::EventPhase;
use etui_core::geometry::{Rect, Size};
use etui_core::id::WidgetId;
use etui_render::painter::Painter;
use etui_render::text::TextSystem;

use crate::theme::Theme;

/// Context for the measurement pass.
pub struct MeasureCtx<'a> {
    /// Text measurement and shaping.
    pub text: &'a mut dyn TextSystem,
    /// Active theme.
    pub theme: &'a Theme,
}

/// Context for the arrangement pass.
pub struct LayoutCtx<'a> {
    /// Text measurement and shaping.
    pub text: &'a mut dyn TextSystem,
    /// Active theme.
    pub theme: &'a Theme,
    /// Logical-to-physical scale factor.
    pub scale_factor: f32,
}

/// Context for painting one widget.
pub struct PaintCtx<'a> {
    /// Drawing target.
    pub painter: &'a mut dyn Painter,
    /// Text measurement and shaping.
    pub text: &'a mut dyn TextSystem,
    /// Active theme.
    pub theme: &'a Theme,
    /// The widget's rectangle in window logical pixels.
    pub rect: Rect,
    /// Logical-to-physical scale factor.
    pub scale_factor: f32,
}

/// Services available while handling an event.
#[derive(Default)]
pub struct EventServices<'a> {
    /// The platform clipboard, when the backend provides one.
    pub clipboard: Option<&'a mut (dyn Clipboard + 'static)>,
}

impl<'a> EventServices<'a> {
    /// No services.
    #[must_use]
    pub fn new() -> Self {
        Self { clipboard: None }
    }

    /// With clipboard access.
    #[must_use]
    pub fn with_clipboard(clipboard: &'a mut (dyn Clipboard + 'static)) -> Self {
        Self {
            clipboard: Some(clipboard),
        }
    }
}

/// Mutable state shared across one event dispatch.
pub struct EventCtx<'a> {
    /// Current propagation phase.
    pub phase: EventPhase,
    /// The widget the event is routed to.
    pub target: WidgetId,
    /// The current widget's rectangle.
    pub rect: Rect,
    /// Whether a widget requested a repaint.
    pub redraw_requested: bool,
    /// Whether a widget asked for the IME context to be refreshed.
    pub ime_update_requested: bool,
    /// A widget requested keyboard focus.
    pub focus_request: Option<WidgetId>,
    damage: Vec<Rect>,
    capture_request: Option<Option<WidgetId>>,
    cursor_request: Option<CursorIcon>,
    clipboard: Option<&'a mut (dyn Clipboard + 'static)>,
    propagation_stopped: bool,
}

impl<'a> EventCtx<'a> {
    /// Creates a context for `target`.
    #[must_use]
    pub fn new(
        phase: EventPhase,
        target: WidgetId,
        clipboard: Option<&'a mut (dyn Clipboard + 'static)>,
    ) -> Self {
        Self {
            phase,
            target,
            rect: Rect::ZERO,
            redraw_requested: false,
            ime_update_requested: false,
            focus_request: None,
            capture_request: None,
            cursor_request: None,
            damage: Vec::new(),
            clipboard,
            propagation_stopped: false,
        }
    }

    /// The clipboard, if available.
    pub fn clipboard(&mut self) -> Option<&mut (dyn Clipboard + 'static)> {
        self.clipboard.as_deref_mut()
    }

    /// Stops propagation to further widgets.
    pub fn stop_propagation(&mut self) {
        self.propagation_stopped = true;
    }

    /// Whether propagation was stopped.
    #[must_use]
    pub fn is_stopped(&self) -> bool {
        self.propagation_stopped
    }

    /// Requests a mouse cursor for the current pointer position.
    pub fn set_cursor(&mut self, cursor: CursorIcon) {
        self.cursor_request = Some(cursor);
    }

    /// The cursor requested by widgets, if any.
    #[must_use]
    pub fn cursor_request(&self) -> Option<CursorIcon> {
        self.cursor_request
    }

    /// Requests focus for a widget after the event finishes.
    pub fn request_focus(&mut self, id: WidgetId) {
        self.focus_request = Some(id);
    }

    /// Requests a repaint.
    pub fn request_redraw(&mut self) {
        self.redraw_requested = true;
    }

    /// Asks the tree to route pointer events to this widget until release.
    ///
    /// Useful for drags that continue outside the widget rectangle, such as a
    /// split-pane divider.
    pub fn capture_pointer(&mut self) {
        self.capture_request = Some(Some(self.target));
    }

    /// Releases a previous pointer capture.
    pub fn release_pointer(&mut self) {
        self.capture_request = Some(None);
    }

    /// Takes a pending capture change: `Some(Some(id))` captures, `Some(None)`
    /// releases, `None` leaves the state unchanged.
    #[must_use]
    pub fn take_capture_request(&mut self) -> Option<Option<WidgetId>> {
        self.capture_request.take()
    }

    /// Marks `rect` as needing repaint.
    ///
    /// Prefer this over relying on the whole-widget fallback when a widget
    /// knows the exact area that changed, such as a caret.
    pub fn damage(&mut self, rect: Rect) {
        if !rect.is_empty() {
            self.damage.push(rect);
        }
    }

    /// The rectangles reported through [`damage`](Self::damage).
    #[must_use]
    pub fn damaged(&self) -> &[Rect] {
        &self.damage
    }

    /// Requests an IME context refresh.
    pub fn request_ime_update(&mut self) {
        self.ime_update_requested = true;
    }

    /// The size of the current widget.
    #[must_use]
    pub fn size(&self) -> Size {
        self.rect.size()
    }
}
