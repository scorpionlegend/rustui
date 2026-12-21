//! Window creation, properties and platform errors.

use std::error::Error;
use std::fmt;
use std::ops::Range;

use rustui_core::geometry::{Rect, Size};
use rustui_core::id::WindowId;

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
            title: "RustUI".to_owned(),
            size: Size::new(800.0, 600.0),
            min_size: Some(Size::new(320.0, 240.0)),
            resizable: true,
            decorations: true,
            transparent: false,
        }
    }
}

/// A mouse cursor shown over a window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CursorIcon {
    /// The platform default arrow.
    #[default]
    Default,
    /// An I-beam, for text.
    Text,
    /// A hand, for links and buttons.
    Pointer,
    /// An open hand, for draggable content.
    Grab,
    /// A closed hand, while dragging.
    Grabbing,
    /// Horizontal resize.
    ResizeHorizontal,
    /// Vertical resize.
    ResizeVertical,
    /// Crosshair.
    Crosshair,
    /// Not allowed.
    NotAllowed,
    /// Busy indicator.
    Wait,
}

/// Operations on one native window.
///
/// Sizes and rectangles are in logical pixels. The backend is responsible for
/// converting to and from physical pixels using [`WindowBackend::scale_factor`].
pub trait WindowBackend {
    /// The window's RustUI identifier.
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

    /// Requests that the window close.
    fn close(&mut self);
}
