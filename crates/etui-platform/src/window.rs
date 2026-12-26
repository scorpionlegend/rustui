//! Window creation, properties and platform errors.

use std::error::Error;
use std::fmt;
use std::ops::Range;

use etui_core::geometry::{Point, Rect, Size};
use etui_core::id::WindowId;

/// A platform or windowing failure.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlatformError {
    /// The event loop or window is gone.
    WindowClosed,
    /// The platform does not support the requested operation.
    Unsupported(String),
    /// A backend-specific failure.
    Backend(String),
}

impl fmt::Display for PlatformError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WindowClosed => write!(formatter, "window is closed"),
            Self::Unsupported(what) => write!(formatter, "unsupported by platform: {what}"),
            Self::Backend(message) => write!(formatter, "platform backend error: {message}"),
        }
    }
}

impl Error for PlatformError {}

/// Options for creating a window.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowOptions {
    /// Window title.
    pub title: String,
    /// Initial size in logical pixels.
    pub size: Size,
    /// Optional minimum size.
    pub min_size: Option<Size>,
    /// Whether the user can resize it.
    pub resizable: bool,
    /// Whether native decorations are shown.
    pub decorations: bool,
    /// Whether the window background is transparent.
    pub transparent: bool,
}

impl Default for WindowOptions {
    fn default() -> Self {
        Self {
            title: "ETUI".to_owned(),
            size: Size::new(800.0, 600.0),
            min_size: Some(Size::new(320.0, 240.0)),
            resizable: true,
            decorations: true,
            transparent: false,
        }
    }
}

pub use etui_core::cursor::CursorIcon;

/// A monitor/display descriptor.
#[derive(Clone, Debug, PartialEq)]
pub struct MonitorInfo {
    pub name: Option<String>,
    pub position: Point,
    pub size: Size,
    pub scale_factor: f32,
    pub is_primary: bool,
}

/// Operations on one native window.
///
/// Sizes and rectangles are in logical pixels. The backend is responsible for
/// converting to and from physical pixels using [`WindowBackend::scale_factor`].
pub trait WindowBackend {
    /// The window's ETUI identifier.
    fn id(&self) -> WindowId;

    /// Client-area size in logical pixels.
    fn size(&self) -> Size;

    /// Logical-to-physical scale factor.
    fn scale_factor(&self) -> f32;

    /// Asks the platform for another frame.
    fn request_redraw(&mut self);

    /// Changes the title.
    fn set_title(&mut self, title: &str);

    /// Enables or disables IME input.
    fn set_ime_allowed(&mut self, allowed: bool);

    /// Positions the IME candidate window near the caret.
    fn set_ime_cursor_area(&mut self, area: Rect);

    /// Supplies surrounding text and the selection to the IME.
    fn set_ime_surrounding_text(&mut self, text: Option<&str>, selection: Range<usize>);

    /// Changes the mouse cursor.
    fn set_cursor(&mut self, cursor: CursorIcon);

    /// Returns the window outer position in logical pixels, if available.
    fn outer_position(&self) -> Option<Point> { None }

    /// Moves the window to position in logical pixels.
    fn set_outer_position(&mut self, _position: Point) {}

    /// Lists available monitors, if the backend supports it.
    fn monitors(&self) -> Vec<MonitorInfo> { Vec::new() }

    /// Returns the current monitor, if known.
    fn current_monitor(&self) -> Option<MonitorInfo> { None }

    /// Requests that the window close.
    fn close(&mut self);
}
