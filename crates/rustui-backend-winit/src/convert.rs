//! Conversion from winit input types to RustUI types.

use rustui_core::geometry::{Point, Size};
use rustui_core::ime::ImeEvent;
use rustui_core::keyboard::{Key, KeyEvent, KeyState, Modifiers, NamedKey};
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, Ime, KeyEvent as WinitKeyEvent, MouseButton, MouseScrollDelta};
use winit::keyboard::{Key as WinitKey, ModifiersState, NamedKey as WinitNamedKey};

/// Converts a physical size to logical pixels.
#[must_use]
pub fn logical_size(size: PhysicalSize<u32>, scale: f32) -> Size {
    let scale = if scale > 0.0 { scale } else { 1.0 };
    Size::new(size.width as f32 / scale, size.height as f32 / scale)
}

/// Converts a physical position to logical pixels.
#[must_use]
pub fn logical_position(position: PhysicalPosition<f64>, scale: f32) -> Point {
    let scale = if scale > 0.0 { scale } else { 1.0 };
    Point::new(position.x as f32 / scale, position.y as f32 / scale)
}

/// Converts winit modifier state.
#[must_use]
pub fn modifiers(state: ModifiersState) -> Modifiers {
    let mut modifiers = Modifiers::NONE;
    if state.shift_key() {
        modifiers = modifiers | Modifiers::SHIFT;
    }
    if state.control_key() {
        modifiers = modifiers | Modifiers::CONTROL;
    }
    if state.alt_key() {
        modifiers = modifiers | Modifiers::ALT;
    }
    if state.super_key() {
        modifiers = modifiers | Modifiers::SUPER;
    }
    modifiers
}

/// Converts a winit keyboard event.
#[must_use]
pub fn keyboard(event: WinitKeyEvent, modifiers: Modifiers) -> KeyEvent {
    KeyEvent {
        key: match event.logical_key {
            WinitKey::Character(text) => Key::Character(text.to_string()),
            WinitKey::Named(named) => named_key(named).map_or(Key::Unidentified, Key::Named),
            WinitKey::Dead(character) => Key::Dead(character),
            _ => Key::Unidentified,
        },
        text: event.text.map(|text| text.to_string()),
        modifiers,
        state: match event.state {
            ElementState::Pressed => KeyState::Pressed,
            ElementState::Released => KeyState::Released,
        },
        repeat: event.repeat,
    }
}

fn named_key(named: WinitNamedKey) -> Option<NamedKey> {
    use WinitNamedKey as W;
    Some(match named {
        W::Alt => NamedKey::Alt,
        W::CapsLock => NamedKey::CapsLock,
        W::Control => NamedKey::Control,
        W::NumLock => NamedKey::NumLock,
        W::ScrollLock => NamedKey::ScrollLock,
        W::Shift => NamedKey::Shift,
        W::Super => NamedKey::Super,
        W::Enter => NamedKey::Enter,
        W::Tab => NamedKey::Tab,
        W::Space => NamedKey::Space,
        W::ArrowDown => NamedKey::ArrowDown,
        W::ArrowLeft => NamedKey::ArrowLeft,
        W::ArrowRight => NamedKey::ArrowRight,
        W::ArrowUp => NamedKey::ArrowUp,
        W::End => NamedKey::End,
        W::Home => NamedKey::Home,
        W::PageDown => NamedKey::PageDown,
        W::PageUp => NamedKey::PageUp,
        W::Backspace => NamedKey::Backspace,
        W::Delete => NamedKey::Delete,
        W::Insert => NamedKey::Insert,
        W::ContextMenu => NamedKey::ContextMenu,
        W::Escape => NamedKey::Escape,
        W::Pause => NamedKey::Pause,
        W::PrintScreen => NamedKey::PrintScreen,
        W::F1 => NamedKey::F(1),
        W::F2 => NamedKey::F(2),
        W::F3 => NamedKey::F(3),
        W::F4 => NamedKey::F(4),
        W::F5 => NamedKey::F(5),
        W::F6 => NamedKey::F(6),
        W::F7 => NamedKey::F(7),
        W::F8 => NamedKey::F(8),
        W::F9 => NamedKey::F(9),
        W::F10 => NamedKey::F(10),
        W::F11 => NamedKey::F(11),
        W::F12 => NamedKey::F(12),
        _ => return None,
    })
}

/// Converts a winit mouse button.
#[must_use]
pub fn mouse_button(button: MouseButton) -> rustui_core::event::PointerButton {
    use rustui_core::event::PointerButton as R;
    match button {
        MouseButton::Left => R::Primary,
        MouseButton::Right => R::Secondary,
        MouseButton::Middle => R::Middle,
        MouseButton::Back => R::Back,
        MouseButton::Forward => R::Forward,
        MouseButton::Other(button) => R::Other(button),
    }
}

/// Converts a winit IME event.
#[must_use]
pub fn ime(ime: Ime) -> ImeEvent {
    match ime {
        Ime::Enabled => ImeEvent::Enabled,
        Ime::Preedit(text, cursor) => ImeEvent::Preedit {
            text,
            cursor: cursor.map(|(start, end)| start..end),
        },
        Ime::Commit(text) => ImeEvent::Commit(text),
        Ime::Disabled => ImeEvent::Disabled,
    }
}

/// Converts a scroll delta and its unit.
///
/// Pixel deltas arrive in physical pixels and are divided by `scale`; line
/// deltas are already logical.
#[must_use]
pub fn wheel_delta(delta: MouseScrollDelta, scale: f32) -> (Point, rustui_core::event::WheelUnit) {
    use rustui_core::event::WheelUnit;
    let scale = if scale > 0.0 { scale } else { 1.0 };
    match delta {
        MouseScrollDelta::LineDelta(x, y) => (Point::new(x, y), WheelUnit::Line),
        MouseScrollDelta::PixelDelta(position) => (
            Point::new(position.x as f32 / scale, position.y as f32 / scale),
            WheelUnit::Pixel,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustui_core::event::{PointerButton, WheelUnit};
    use winit::event::Ime;
    use winit::keyboard::ModifiersState;

    #[test]
    fn physical_values_become_logical() {
        assert_eq!(
            logical_size(PhysicalSize::new(200, 100), 2.0),
            Size::new(100.0, 50.0)
        );
        assert_eq!(
            logical_position(PhysicalPosition::new(10.0, 20.0), 2.0),
            Point::new(5.0, 10.0)
        );
        assert_eq!(
            logical_size(PhysicalSize::new(3, 3), 0.0),
            Size::new(3.0, 3.0),
            "a zero scale falls back to 1x"
        );
    }

    #[test]
    fn modifier_flags_compose() {
        let modifiers = modifiers(ModifiersState::SHIFT | ModifiersState::CONTROL);
        assert!(modifiers.shift());
        assert!(modifiers.control());
        assert!(!modifiers.alt());
        assert!(!modifiers.super_key());
    }

    #[test]
    fn ime_preedit_keeps_cursor_range() {
        assert_eq!(
            ime(Ime::Preedit("かな".into(), Some((0, 3)))),
            ImeEvent::Preedit {
                text: "かな".into(),
                cursor: Some(0..3)
            }
        );
        assert_eq!(ime(Ime::Commit("x".into())), ImeEvent::Commit("x".into()));
    }

    #[test]
    fn wheel_delta_preserves_units() {
        assert_eq!(
            wheel_delta(MouseScrollDelta::LineDelta(1.0, -2.0), 2.0),
            (Point::new(1.0, -2.0), WheelUnit::Line)
        );
        assert_eq!(
            wheel_delta(
                MouseScrollDelta::PixelDelta(PhysicalPosition::new(10.0, 12.0)),
                2.0
            ),
            (Point::new(5.0, 6.0), WheelUnit::Pixel)
        );
    }

    #[test]
    fn mouse_buttons_map() {
        assert_eq!(mouse_button(MouseButton::Left), PointerButton::Primary);
        assert_eq!(mouse_button(MouseButton::Right), PointerButton::Secondary);
        assert_eq!(mouse_button(MouseButton::Other(9)), PointerButton::Other(9));
    }
}
