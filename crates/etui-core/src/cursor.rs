//! Mouse cursor icons.

/// A mouse cursor shown over a window or widget.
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
