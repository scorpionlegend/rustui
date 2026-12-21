//! The application-facing platform contract.

use rustui_core::clipboard::Clipboard;
use rustui_core::event::Event;
use rustui_core::id::WindowId;
use rustui_core::ime::ImeContext;
use rustui_render::scene::Scene;

use crate::accessibility::AccessibilityAdapter;
use crate::window::{PlatformError, WindowBackend, WindowOptions};

/// What a platform backend calls back into the application.
pub trait PlatformHandler {
    /// Delivers an input or window event.
    fn event(&mut self, window: WindowId, event: &Event);

    /// Draws a frame for a window.
    fn redraw(&mut self, window: WindowId, scene: &Scene) -> Result<(), PlatformError>;

    /// Returns the IME context to push to the platform, if any.
    fn ime_context(&mut self, window: WindowId) -> Option<ImeContext>;
}

/// A native platform integration.
///
/// Backends own the event loop. `run` drives the loop and calls the handler;
/// it returns when the loop exits or a fatal error occurs.
pub trait Platform {
    /// The backend's window type.
    type Window: WindowBackend;

    /// Runs the event loop.
    fn run(&mut self, handler: &mut dyn PlatformHandler) -> Result<(), PlatformError>;

    /// Creates a window.
    fn create_window(&mut self, options: WindowOptions) -> Result<Self::Window, PlatformError>;

    /// Access to the platform clipboard.
    fn clipboard(&mut self) -> &mut dyn Clipboard;

    /// Access to the accessibility adapter.
    fn accessibility(&mut self) -> &mut dyn AccessibilityAdapter;
}
