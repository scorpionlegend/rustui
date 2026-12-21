//! The contract between RustUI input routing and custom text-editing clients.
//!
//! Advanced text editing does not have to use RustUI's built-in widgets. A
//! component such as OpenWrite implements [`TextInputClient`] on its own
//! widget and receives native keyboard, IME and focus events directly.

use crate::geometry::Rect;
use crate::ime::{ImeContext, ImeEvent};
use crate::keyboard::KeyEvent;

/// The result of offering an input event to a text-input client.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputResult {
    /// Whether the client consumed the event.
    pub handled: bool,
    /// Whether the client's visual state changed and needs repainting.
    pub redraw: bool,
    /// Whether the IME context (caret, surrounding text) changed and should be
    /// pushed back to the platform.
    pub ime_update: bool,
}

impl InputResult {
    /// Not handled.
    pub const IGNORED: Self = Self {
        handled: false,
        redraw: false,
        ime_update: false,
    };

    /// Handled, with a repaint.
    pub const HANDLED: Self = Self {
        handled: true,
        redraw: true,
        ime_update: false,
    };

    /// Handled, with a repaint and an IME context update.
    pub const IME_UPDATED: Self = Self {
        handled: true,
        redraw: true,
        ime_update: true,
    };

    /// Marks the result as needing a repaint.
    #[must_use]
    pub const fn with_redraw(mut self) -> Self {
        self.redraw = true;
        self
    }

    /// Marks the result as needing an IME context update.
    #[must_use]
    pub const fn with_ime_update(mut self) -> Self {
        self.ime_update = true;
        self
    }
}

/// A text-editing client embedded in a RustUI widget.
///
/// The trait is object-safe so widgets can expose it as
/// `Option<&mut dyn TextInputClient>`. Implementors keep ownership of their
/// document model, editing operations, rendering and undo history.
pub trait TextInputClient {
    /// Describes the current IME state.
    ///
    /// Called after focus changes and after any event that reports
    /// [`InputResult::ime_update`].
    fn ime_context(&self) -> ImeContext {
        ImeContext::default()
    }

    /// Handles an IME lifecycle, preedit, commit or cancellation event.
    fn ime_event(&mut self, event: ImeEvent) -> InputResult {
        let _ = event;
        InputResult::IGNORED
    }

    /// Handles a native key event.
    fn key_event(&mut self, event: &KeyEvent) -> InputResult {
        let _ = event;
        InputResult::IGNORED
    }

    /// Returns the caret rectangle in window logical pixels.
    ///
    /// This is used by the platform to position the IME candidate window.
    /// The rectangle should be in the widget's local coordinate space,
    /// typically around the current cursor position.
    fn caret_rect(&self) -> Option<Rect> {
        None
    }

    /// Handles committed text that did not come from a key event.
    fn text_event(&mut self, text: &str) -> InputResult {
        let _ = text;
        InputResult::IGNORED
    }

    /// Called when the client gains or loses keyboard focus.
    fn focus_changed(&mut self, focused: bool) {
        let _ = focused;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct RecordingClient {
        preedit: String,
    }

    impl TextInputClient for RecordingClient {
        fn ime_event(&mut self, event: ImeEvent) -> InputResult {
            if let ImeEvent::Preedit { text, .. } = event {
                self.preedit = text;
                InputResult::IME_UPDATED
            } else {
                InputResult::IGNORED
            }
        }
    }

    #[test]
    fn client_is_object_safe() {
        let mut client = RecordingClient::default();
        let dynamic: &mut dyn TextInputClient = &mut client;
        let result = dynamic.ime_event(ImeEvent::preedit("abc"));
        assert_eq!(result, InputResult::IME_UPDATED);
        assert_eq!(client.preedit, "abc");
    }
}
