//! Keyboard events and modifier state.

use std::ops::BitOr;

/// A set of keyboard modifiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Modifiers(u8);

impl Modifiers {
    /// No modifiers.
    pub const NONE: Self = Self(0);
    /// Shift.
    pub const SHIFT: Self = Self(1 << 0);
    /// Control.
    pub const CONTROL: Self = Self(1 << 1);
    /// Alt / Option.
    pub const ALT: Self = Self(1 << 2);
    /// Super / Windows / Command.
    pub const SUPER: Self = Self(1 << 3);
    /// Caps Lock is active.
    pub const CAPS_LOCK: Self = Self(1 << 4);
    /// Num Lock is active.
    pub const NUM_LOCK: Self = Self(1 << 5);

    /// Whether every modifier in `other` is present.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// The union of two modifier sets.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Whether Shift is held.
    #[must_use]
    pub const fn shift(self) -> bool {
        self.contains(Self::SHIFT)
    }

    /// Whether Control is held.
    #[must_use]
    pub const fn control(self) -> bool {
        self.contains(Self::CONTROL)
    }

    /// Whether Alt is held.
    #[must_use]
    pub const fn alt(self) -> bool {
        self.contains(Self::ALT)
    }

    /// Whether Super / Windows / Command is held.
    #[must_use]
    pub const fn super_key(self) -> bool {
        self.contains(Self::SUPER)
    }
}

impl BitOr for Modifiers {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

/// Named (non-character) keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NamedKey {
    /// Return / Enter.
    Enter,
    /// Tab.
    Tab,
    /// Escape.
    Escape,
    /// Space.
    Space,
    /// Backspace.
    Backspace,
    /// Delete.
    Delete,
    /// Insert.
    Insert,
    /// Home.
    Home,
    /// End.
    End,
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
    /// Left arrow.
    ArrowLeft,
    /// Right arrow.
    ArrowRight,
    /// Up arrow.
    ArrowUp,
    /// Down arrow.
    ArrowDown,
    /// Shift.
    Shift,
    /// Control.
    Control,
    /// Alt.
    Alt,
    /// Super / Windows / Command.
    Super,
    /// Caps Lock.
    CapsLock,
    /// Num Lock.
    NumLock,
    /// Context menu key.
    ContextMenu,
    /// Print Screen.
    PrintScreen,
    /// Pause.
    Pause,
    /// Scroll Lock.
    ScrollLock,
    /// A function key, `F1` through `F35`.
    F(u8),
}

/// A logical key.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Key {
    /// A character produced by the key layout.
    Character(String),
    /// A named key.
    Named(NamedKey),
    /// A dead key, optionally with the combining character.
    Dead(Option<char>),
    /// The platform could not identify the key.
    Unidentified,
}

/// Whether a key was pressed or released.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyState {
    /// The key went down.
    Pressed,
    /// The key came up.
    Released,
}

/// A keyboard event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    /// The logical key.
    pub key: Key,
    /// Text produced by the key, if any.
    ///
    /// This is the text a text editor would insert for a plain key press. IME
    /// composition arrives separately as [`crate::ime::ImeEvent`].
    pub text: Option<String>,
    /// Active modifiers.
    pub modifiers: Modifiers,
    /// Pressed or released.
    pub state: KeyState,
    /// Whether this is an auto-repeat.
    pub repeat: bool,
}

impl KeyEvent {
    /// Creates an event without text.
    #[must_use]
    pub fn new(key: Key, state: KeyState, modifiers: Modifiers) -> Self {
        Self {
            key,
            text: None,
            modifiers,
            state,
            repeat: false,
        }
    }

    /// Adds produced text.
    #[must_use]
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Marks the event as an auto-repeat.
    #[must_use]
    pub fn with_repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }

    /// Whether the key was pressed.
    #[must_use]
    pub fn is_pressed(&self) -> bool {
        self.state == KeyState::Pressed
    }

    /// The named key, if this is one.
    #[must_use]
    pub fn named(&self) -> Option<NamedKey> {
        match self.key {
            Key::Named(named) => Some(named),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifiers_compose() {
        let modifiers = Modifiers::SHIFT | Modifiers::CONTROL;
        assert!(modifiers.shift());
        assert!(modifiers.control());
        assert!(!modifiers.alt());
        assert!(modifiers.contains(Modifiers::SHIFT));
        assert!(!modifiers.contains(Modifiers::SHIFT | Modifiers::ALT));
    }

    #[test]
    fn key_helpers() {
        let event = KeyEvent::new(
            Key::Named(NamedKey::Enter),
            KeyState::Pressed,
            Modifiers::NONE,
        )
        .with_text("\n");
        assert!(event.is_pressed());
        assert_eq!(event.named(), Some(NamedKey::Enter));
        assert_eq!(event.text.as_deref(), Some("\n"));
    }
}
