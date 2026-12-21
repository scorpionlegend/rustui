//! The application-facing platform contract.
//!
//! A backend owns the native event loop. While it runs, it hands the
//! application a [`PlatformCtx`] that provides clipboard access,
//! accessibility, and window creation and lookup. This matches native event
//! loops (including winit's) where windows can only be created from inside the
//! loop.

use rustui_core::clipboard::Clipboard;
use rustui_core::event::Event;
use rustui_core::id::WindowId;
use rustui_core::ime::ImeContext;
use rustui_render::scene::Scene;

use crate::accessibility::AccessibilityAdapter;
use crate::window::{PlatformError, WindowBackend, WindowOptions};

/// Window creation, lookup and accessibility exposed during a platform
/// callback.
pub trait WindowHost {
    /// Creates a native window and returns its RustUI ID.
    fn create_window(&mut self, options: WindowOptions) -> Result<WindowId, PlatformError>;

    /// Looks up a window created earlier.
    fn window_mut(&mut self, id: WindowId) -> Option<&mut (dyn WindowBackend + 'static)>;

    /// The accessibility adapter for a window.
    fn accessibility(&mut self, id: WindowId) -> Option<&mut (dyn AccessibilityAdapter + 'static)>;
}

/// Services available to the application during a platform callback.
pub struct PlatformCtx<'a> {
    clipboard: &'a mut (dyn Clipboard + 'static),
    windows: &'a mut dyn WindowHost,
}

impl<'a> PlatformCtx<'a> {
    /// Creates a context from platform services.
    #[must_use]
    pub fn new(
        clipboard: &'a mut (dyn Clipboard + 'static),
        windows: &'a mut dyn WindowHost,
    ) -> Self {
        Self { clipboard, windows }
    }

    /// Platform clipboard access.
    pub fn clipboard(&mut self) -> &mut (dyn Clipboard + 'static) {
        &mut *self.clipboard
    }

    /// The accessibility adapter for a window.
    pub fn accessibility(
        &mut self,
        window: WindowId,
    ) -> Option<&mut (dyn AccessibilityAdapter + 'static)> {
        self.windows.accessibility(window)
    }

    /// Creates a window.
    pub fn create_window(&mut self, options: WindowOptions) -> Result<WindowId, PlatformError> {
        self.windows.create_window(options)
    }

    /// Looks up a window by ID.
    pub fn window_mut(&mut self, id: WindowId) -> Option<&mut (dyn WindowBackend + 'static)> {
        self.windows.window_mut(id)
    }
}

/// The application side of a running platform.
pub trait PlatformApp {
    /// The platform is ready; create windows here.
    fn resumed(&mut self, ctx: &mut PlatformCtx<'_>);

    /// The platform is suspending the application.
    fn suspended(&mut self, ctx: &mut PlatformCtx<'_>) {
        let _ = ctx;
    }

    /// An input or window event arrived for a window.
    fn event(&mut self, ctx: &mut PlatformCtx<'_>, window: WindowId, event: &Event);

    /// The platform asks for a frame. The returned scene is handed to the
    /// backend's renderer, when one is installed.
    fn redraw(
        &mut self,
        ctx: &mut PlatformCtx<'_>,
        window: WindowId,
    ) -> Result<Scene, PlatformError>;

    /// The IME context the platform should push for a window, if any.
    fn ime_context(&mut self, window: WindowId) -> Option<ImeContext> {
        let _ = window;
        None
    }
}

/// A native platform integration.
pub trait Platform {
    /// Runs the event loop until it exits.
    fn run(&mut self, app: &mut dyn PlatformApp) -> Result<(), PlatformError>;
}
