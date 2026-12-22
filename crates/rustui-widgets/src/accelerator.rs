//! Keyboard accelerators (key chords) and their parsing.

use rustui_core::keyboard::{Key, KeyEvent, Modifiers, NamedKey};

/// A key chord such as Ctrl+S.
///
/// ```
/// use rustui_widgets::Accelerator;
///
/// let save = Accelerator::parse("Ctrl+S").expect("valid");
/// assert_eq!(save.to_string(), "Ctrl+S");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Accelerator {
    /// The key.
    pub key: Key,
    /// Required modifiers.
    pub modifiers: Modifiers,
}

impl Accelerator {
    /// A chord for `key` with `modifiers`.
    #[must_use]
    pub fn new(key: Key, modifiers: Modifiers) -> Self {
        Self { key, modifiers }
    }

    /// A chord for a character, case-insensitive on match.
    #[must_use]
    pub fn character(character: char, modifiers: Modifiers) -> Self {
        Self::new(Key::Character(character.to_string()), modifiers)
    }

    /// A chord for a named key.
    #[must_use]
    pub fn named(named: NamedKey, modifiers: Modifiers) -> Self {
        Self::new(Key::Named(named), modifiers)
    }

    /// Whether `event` triggers this accelerator.
    ///
    /// Control, Shift and Alt must match exactly; a character compares
    /// case-insensitively.
    #[must_use]
    pub fn matches(&self, event: &KeyEvent) -> bool {
        if !event.is_pressed() {
            return false;
        }
        self.modifiers.control() == event.modifiers.control()
            && self.modifiers.shift() == event.modifiers.shift()
            && self.modifiers.alt() == event.modifiers.alt()
            && match (&self.key, &event.key) {
                (Key::Named(left), Key::Named(right)) => left == right,
                (Key::Character(left), Key::Character(right)) => left.eq_ignore_ascii_case(right),
                _ => false,
            }
    }

    /// Parses chords like `Ctrl+Shift+S`, `Alt+Enter` or `F5`.
    ///
    /// Modifier names are case-insensitive (`Ctrl`/`Control`, `Shift`, `Alt`,
    /// `Super`/`Meta`). The last component is a single character or a named
    /// key such as `Enter`, `Tab`, `Escape`, `Backspace`, `Delete`, `Left`,
    /// `Right`, `Up`, `Down`, `Home`, `End`, `Space` or `F1`-`F12`.
    #[must_use]
    pub fn parse(input: &str) -> Option<Self> {
        let mut modifiers = Modifiers::NONE;
        let mut key = None;
        for part in input.split('+').map(str::trim).filter(|part| !part.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => modifiers = modifiers | Modifiers::CONTROL,
                "shift" => modifiers = modifiers | Modifiers::SHIFT,
                "alt" | "option" => modifiers = modifiers | Modifiers::ALT,
                "super" | "meta" | "cmd" | "win" => modifiers = modifiers | Modifiers::SUPER,
                _ => {
                    if key.is_some() {
                        return None;
                    }
                    key = Some(parse_key(part)?);
                }
            }
        }
        Some(Self::new(key?, modifiers))
    }
}

fn parse_key(part: &str) -> Option<Key> {
    let mut characters = part.chars();
    if let (Some(character), None) = (characters.next(), characters.next()) {
        return Some(Key::Character(character.to_string()));
    }
    let named = match part.to_ascii_lowercase().as_str() {
        "enter" | "return" => NamedKey::Enter,
        "tab" => NamedKey::Tab,
        "escape" | "esc" => NamedKey::Escape,
        "backspace" => NamedKey::Backspace,
        "delete" | "del" => NamedKey::Delete,
        "left" | "arrowleft" => NamedKey::ArrowLeft,
        "right" | "arrowright" => NamedKey::ArrowRight,
        "up" | "arrowup" => NamedKey::ArrowUp,
        "down" | "arrowdown" => NamedKey::ArrowDown,
        "home" => NamedKey::Home,
        "end" => NamedKey::End,
        "pageup" => NamedKey::PageUp,
        "pagedown" => NamedKey::PageDown,
        "space" => return Some(Key::Character(" ".into())),
        _ => return None,
    };
    Some(Key::Named(named))
}

impl std::fmt::Display for Accelerator {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.modifiers.control() {
            write!(formatter, "Ctrl+")?;
        }
        if self.modifiers.shift() {
            write!(formatter, "Shift+")?;
        }
        if self.modifiers.alt() {
            write!(formatter, "Alt+")?;
        }
        if self.modifiers.super_key() {
            write!(formatter, "Super+")?;
        }
        match &self.key {
            Key::Character(text) => write!(formatter, "{text}"),
            Key::Named(named) => write!(formatter, "{named:?}"),
            _ => write!(formatter, "?"),
        }
    }
}

#[cfg(test)]
mod tests {
    use rustui_core::keyboard::KeyState;

    use super::*;

    fn event(key: Key, modifiers: Modifiers) -> KeyEvent {
        KeyEvent::new(key, KeyState::Pressed, modifiers)
    }

    #[test]
    fn parses_modifiers_and_keys() {
        let save = Accelerator::parse("Ctrl+S").expect("parsed");
        assert_eq!(save.key, Key::Character("S".into()));
        assert!(save.modifiers.control());
        assert!(!save.modifiers.shift());

        let chord = Accelerator::parse("ctrl+shift+enter").expect("parsed");
        assert_eq!(chord.key, Key::Named(NamedKey::Enter));
        assert!(chord.modifiers.control() && chord.modifiers.shift());
    }

    #[test]
    fn rejects_bad_chords() {
        assert!(Accelerator::parse("Ctrl+").is_none());
        assert!(Accelerator::parse("Ctrl+S+T").is_none());
        assert!(Accelerator::parse("Ctrl+NotAKey").is_none());
        assert!(Accelerator::parse("").is_none());
    }

    #[test]
    fn matches_case_insensitively() {
        let save = Accelerator::parse("Ctrl+S").expect("parsed");
        assert!(save.matches(&event(Key::Character("s".into()), Modifiers::CONTROL)));
        assert!(!save.matches(&event(Key::Character("s".into()), Modifiers::NONE)));
        assert!(!save.matches(&event(Key::Character("s".into()), Modifiers::CONTROL | Modifiers::SHIFT)));
        assert!(!save.matches(&event(Key::Character("x".into()), Modifiers::CONTROL)));
    }

    #[test]
    fn matches_named_keys() {
        let escape = Accelerator::named(NamedKey::Escape, Modifiers::NONE);
        assert!(escape.matches(&event(Key::Named(NamedKey::Escape), Modifiers::NONE)));
        assert!(!escape.matches(&event(Key::Named(NamedKey::Enter), Modifiers::NONE)));
    }

    #[test]
    fn released_keys_do_not_match() {
        let save = Accelerator::parse("Ctrl+S").expect("parsed");
        let released = KeyEvent::new(
            Key::Character("s".into()),
            KeyState::Released,
            Modifiers::CONTROL,
        );
        assert!(!save.matches(&released));
    }

    #[test]
    fn display_round_trips() {
        for chord in ["Ctrl+S", "Ctrl+Shift+Enter", "Alt+ArrowLeft"] {
            let parsed = Accelerator::parse(chord).expect("parsed");
            assert_eq!(parsed.to_string(), chord);
        }
    }
}
