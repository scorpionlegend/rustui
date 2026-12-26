//! Input and window events, plus event-handling results.

use std::path::PathBuf;

use crate::geometry::{Point, Size};
use crate::ime::ImeEvent;
use crate::keyboard::{KeyEvent, Modifiers};

/// A pointer button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PointerButton {
    /// Left / primary.
    Primary,
    /// Right / secondary.
    Secondary,
    /// Middle.
    Middle,
    /// Back.
    Back,
    /// Forward.
    Forward,
    /// A platform-specific button.
    Other(u16),
}

/// What a pointer event represents.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PointerKind {
    /// A button or touch contact went down.
    Down,
    /// The pointer moved.
    Move,
    /// A button or touch contact went up.
    Up,
    /// The pointer entered a region.
    Enter,
    /// The pointer left a region.
    Leave,
    /// The gesture was cancelled.
    Cancel,
}

/// A mouse, pen or touch event.
#[derive(Clone, Debug, PartialEq)]
pub struct PointerEvent {
    /// Position in window logical pixels.
    pub position: Point,
    /// What happened.
    pub kind: PointerKind,
    /// The button involved, when applicable.
    pub button: Option<PointerButton>,
    /// Active modifiers.
    pub modifiers: Modifiers,
    /// Stable pointer identifier for multi-pointer input.
    pub pointer_id: u64,
    /// Pressure in `[0, 1]`, when available.
    pub pressure: f32,
}

impl PointerEvent {
    /// Creates a pointer event.
    #[must_use]
    pub fn new(position: Point, kind: PointerKind) -> Self {
        Self {
            position,
            kind,
            button: None,
            modifiers: Modifiers::NONE,
            pointer_id: 0,
            pressure: 0.0,
        }
    }

    /// Sets the button.
    #[must_use]
    pub fn with_button(mut self, button: PointerButton) -> Self {
        self.button = Some(button);
        self
    }

    /// Sets modifiers.
    #[must_use]
    pub fn with_modifiers(mut self, modifiers: Modifiers) -> Self {
        self.modifiers = modifiers;
        self
    }
}

/// The unit of a wheel delta.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WheelUnit {
    /// Logical pixels.
    Pixel,
    /// Lines of text.
    Line,
    /// Pages.
    Page,
}

/// A mouse-wheel or trackpad scroll event.
#[derive(Clone, Debug, PartialEq)]
pub struct WheelEvent {
    /// Position in window logical pixels.
    pub position: Point,
    /// Horizontal and vertical delta.
    pub delta: Point,
    /// Unit of `delta`.
    pub unit: WheelUnit,
    /// Active modifiers.
    pub modifiers: Modifiers,
}

/// Focus changes for a widget.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FocusEvent {
    /// The widget gained keyboard focus.
    Gained,
    /// The widget lost keyboard focus.
    Lost,
}

/// Data carried by a drag-and-drop operation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DragData {
    /// Plain text.
    pub text: Option<String>,
    /// HTML.
    pub html: Option<String>,
    /// File paths.
    pub files: Vec<PathBuf>,
}

impl DragData {
    /// Whether no payload is present.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_none() && self.html.is_none() && self.files.is_empty()
    }
}

/// A drag-and-drop event.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DragDropEvent {
    /// A drag entered the window.
    Enter {
        /// Position in window logical pixels.
        position: Point,
        /// Available payload.
        data: DragData,
    },
    /// A drag moved over the window.
    Over {
        /// Position in window logical pixels.
        position: Point,
    },
    /// A drag was released.
    Drop {
        /// Position in window logical pixels.
        position: Point,
        /// Dropped payload.
        data: DragData,
    },
    /// A drag left the window or was cancelled.
    Leave,
}

/// A window or input event.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Event {
    /// The window was resized, in logical pixels.
    Resized(Size),
    /// The display scale factor changed.
    ScaleFactorChanged(f32),
    /// The platform asks for another frame.
    RedrawRequested,
    /// Pointer input.
    Pointer(PointerEvent),
    /// Wheel input.
    Wheel(WheelEvent),
    /// Keyboard input.
    Keyboard(KeyEvent),
    /// Committed text not tied to a key event.
    Text(String),
    /// IME lifecycle, preedit, commit or cancellation.
    Ime(ImeEvent),
    /// A widget gained or lost focus.
    Focus(FocusEvent),
    /// Drag and drop.
    DragDrop(DragDropEvent),
}

/// Which phase of event propagation is running.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventPhase {
    /// From the root toward the target.
    Capture,
    /// At the target.
    Target,
    /// From the target back toward the root.
    Bubble,
}

/// What a widget did with an event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventResult {
    /// Whether the event was consumed.
    pub handled: bool,
    /// Whether propagation should stop after this widget.
    pub stop_propagation: bool,
    /// Whether the widget needs repainting.
    pub redraw: bool,
    /// Whether the IME context (caret, surrounding text) must be refreshed.
    pub ime_update: bool,
}

impl EventResult {
    /// Not handled.
    pub const IGNORED: Self = Self {
        handled: false,
        stop_propagation: false,
        redraw: false,
        ime_update: false,
    };

    /// Handled, with a repaint.
    pub const HANDLED: Self = Self {
        handled: true,
        stop_propagation: false,
        redraw: true,
        ime_update: false,
    };

    /// Handled, with a repaint, and propagation stops.
    pub const STOP: Self = Self {
        handled: true,
        stop_propagation: true,
        redraw: true,
        ime_update: false,
    };

    /// Marks the result as requesting a repaint.
    #[must_use]
    pub const fn with_redraw(mut self) -> Self {
        self.redraw = true;
        self
    }

    /// Marks the result as requesting an IME context refresh.
    #[must_use]
    pub const fn with_ime_update(mut self) -> Self {
        self.ime_update = true;
        self
    }
}

impl std::ops::BitOr for EventResult {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self {
            handled: self.handled || rhs.handled,
            stop_propagation: self.stop_propagation || rhs.stop_propagation,
            redraw: self.redraw || rhs.redraw,
            ime_update: self.ime_update || rhs.ime_update,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_combines() {
        let combined = EventResult::IGNORED | EventResult::HANDLED.with_redraw();
        assert!(combined.handled);
        assert!(!combined.stop_propagation);
        assert!(combined.redraw);
    }

    #[test]
    fn drag_data_emptiness() {
        let mut data = DragData::default();
        assert!(data.is_empty());
        data.text = Some("hello".into());
        assert!(!data.is_empty());
    }
}
