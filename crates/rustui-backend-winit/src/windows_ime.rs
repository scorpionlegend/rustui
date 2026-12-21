//! Native IMM32 surrounding-text support for Windows.
//!
//! winit does not expose surrounding text, so the backend subclasses the
//! window procedure and answers `WM_IME_REQUEST` queries from the state the
//! [`WindowBackend`](rustui_platform::window::WindowBackend) provides:
//!
//! - `IMR_RECONVERTSTRING` and `IMR_DOCUMENTFEED` receive surrounding text,
//!   the selection and the target clause.
//! - `IMR_QUERYCHARPOSITION` receives the caret position in screen
//!   coordinates.
//! - `IMR_CONFIRMRECONVERTSTRING` is accepted unchanged.
//!
//! The IME asks for these when it needs context for reconversion or improved
//! conversion, so the application never has to poll or guess.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::ptr;

use rustui_core::ime::SurroundingText;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::Input::Ime::{
    IMECHARPOSITION, IMR_CONFIRMRECONVERTSTRING, IMR_DOCUMENTFEED, IMR_QUERYCHARPOSITION,
    IMR_RECONVERTSTRING, RECONVERTSTRING,
};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetClientRect, WM_IME_REQUEST};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

const SUBCLASS_ID: usize = 0x5255_5354; // "RUST"

#[derive(Clone, Default)]
struct State {
    surrounding: Option<SurroundingText>,
    caret: RECT,
}

thread_local! {
    static STATES: RefCell<HashMap<isize, State>> = RefCell::new(HashMap::new());
}

/// Installs the IME subclass on `window`.
///
/// Returns an opaque handle used by the other functions, or `None` when the
/// window has no Win32 handle or subclassing failed.
pub fn install(window: &Window) -> Option<isize> {
    let handle = window.window_handle().ok()?;
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return None;
    };
    let hwnd = win32.hwnd.get() as HWND;
    let key = hwnd as isize;

    STATES.with(|states| {
        states.borrow_mut().insert(key, State::default());
    });

    let installed = unsafe { SetWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID, 0) };
    if installed == 0 {
        STATES.with(|states| {
            states.borrow_mut().remove(&key);
        });
        None
    } else {
        Some(key)
    }
}

/// Removes the IME subclass and drops its state.
pub fn uninstall(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    let hwnd = hwnd as HWND;
    unsafe {
        RemoveWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID);
    }
    STATES.with(|states| {
        states.borrow_mut().remove(&(hwnd as isize));
    });
}

/// Updates the surrounding text and selection reported to the IME.
pub fn set_surrounding_text(hwnd: isize, text: Option<&str>, selection: Range<usize>) {
    if hwnd == 0 {
        return;
    }
    STATES.with(|states| {
        if let Some(state) = states.borrow_mut().get_mut(&hwnd) {
            state.surrounding = text.map(|text| SurroundingText::new(text, selection));
        }
    });
}

/// Updates the caret rectangle in physical client coordinates.
pub fn set_caret_area(hwnd: isize, x: i32, y: i32, width: i32, height: i32) {
    if hwnd == 0 {
        return;
    }
    STATES.with(|states| {
        if let Some(state) = states.borrow_mut().get_mut(&hwnd) {
            state.caret = RECT {
                left: x,
                top: y,
                right: x + width.max(1),
                bottom: y + height.max(1),
            };
        }
    });
}

unsafe extern "system" fn subclass_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    if message == WM_IME_REQUEST
        && let Some(result) = handle_request(hwnd, wparam as u32, lparam)
    {
        return result;
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

fn state(hwnd: HWND) -> Option<State> {
    STATES.with(|states| states.borrow().get(&(hwnd as isize)).cloned())
}

fn handle_request(hwnd: HWND, request: u32, lparam: LPARAM) -> Option<LRESULT> {
    let state = state(hwnd)?;
    match request {
        IMR_RECONVERTSTRING | IMR_DOCUMENTFEED => fill_reconvert_string(&state, lparam),
        IMR_CONFIRMRECONVERTSTRING => Some(1),
        IMR_QUERYCHARPOSITION => Some(fill_char_position(hwnd, &state, lparam)),
        _ => None,
    }
}

fn utf16_offset(text: &str, byte: usize) -> usize {
    let mut byte = byte.min(text.len());
    while byte > 0 && !text.is_char_boundary(byte) {
        byte -= 1;
    }
    text[..byte].encode_utf16().count()
}

fn fill_reconvert_string(state: &State, lparam: LPARAM) -> Option<LRESULT> {
    let surrounding = state.surrounding.as_ref()?;
    let text: Vec<u16> = surrounding.text.encode_utf16().collect();
    let start = utf16_offset(&surrounding.text, surrounding.selection.start);
    let end = utf16_offset(&surrounding.text, surrounding.selection.end);
    let str_offset = size_of::<RECONVERTSTRING>();
    let size = str_offset + (text.len() + 1) * size_of::<u16>();

    if lparam == 0 {
        return Some(size as LRESULT);
    }

    let reconvert = RECONVERTSTRING {
        dwSize: size as u32,
        dwVersion: 0,
        dwStrLen: text.len() as u32,
        dwStrOffset: str_offset as u32,
        dwCompStrLen: (end - start) as u32,
        dwCompStrOffset: (start * size_of::<u16>()) as u32,
        dwTargetStrLen: (end - start) as u32,
        dwTargetStrOffset: (start * size_of::<u16>()) as u32,
    };

    unsafe {
        let buffer = lparam as *mut u8;
        ptr::write(buffer as *mut RECONVERTSTRING, reconvert);
        let target = buffer.add(str_offset) as *mut u16;
        ptr::copy_nonoverlapping(text.as_ptr(), target, text.len());
        *target.add(text.len()) = 0;
    }

    Some(size as LRESULT)
}

fn fill_char_position(hwnd: HWND, state: &State, lparam: LPARAM) -> LRESULT {
    if lparam == 0 {
        return 0;
    }

    let mut client = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe {
        GetClientRect(hwnd, &mut client);
    }
    let mut document_origin = POINT {
        x: client.left,
        y: client.top,
    };
    let mut document_end = POINT {
        x: client.right,
        y: client.bottom,
    };
    let mut caret = POINT {
        x: state.caret.left,
        y: state.caret.top,
    };
    unsafe {
        ClientToScreen(hwnd, &mut document_origin);
        ClientToScreen(hwnd, &mut document_end);
        ClientToScreen(hwnd, &mut caret);
    }

    unsafe {
        let position = lparam as *mut IMECHARPOSITION;
        (*position).dwSize = size_of::<IMECHARPOSITION>() as u32;
        (*position).pt = caret;
        (*position).cLineHeight = (state.caret.bottom - state.caret.top).max(1) as u32;
        (*position).rcDocument = RECT {
            left: document_origin.x,
            top: document_origin.y,
            right: document_end.x,
            bottom: document_end.y,
        };
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_offsets_are_clamped_to_char_boundaries() {
        assert_eq!(utf16_offset("aé😀", 0), 0);
        assert_eq!(utf16_offset("aé😀", 3), 2);
        assert_eq!(utf16_offset("aé😀", 5), 2, "inside the emoji");
        assert_eq!(utf16_offset("aé😀", 7), 4);
        assert_eq!(utf16_offset("aé😀", 99), 4);
    }

    #[test]
    fn reconvert_string_serializes_text_and_selection() {
        let state = State {
            surrounding: Some(SurroundingText::new("hello", 1..3)),
            caret: RECT {
                left: 10,
                top: 20,
                right: 11,
                bottom: 40,
            },
        };

        let size = fill_reconvert_string(&state, 0).expect("size query") as usize;
        let mut buffer = vec![0u8; size];
        let written = fill_reconvert_string(&state, buffer.as_mut_ptr() as LPARAM).expect("fill");

        assert_eq!(written as usize, size);
        unsafe {
            let header = &*(buffer.as_ptr() as *const RECONVERTSTRING);
            assert_eq!(header.dwVersion, 0);
            assert_eq!(header.dwStrLen, 5);
            assert_eq!(header.dwCompStrOffset, 2);
            assert_eq!(header.dwCompStrLen, 2);
            assert_eq!(header.dwTargetStrOffset, 2);
            assert_eq!(header.dwTargetStrLen, 2);

            let text = std::slice::from_raw_parts(
                buffer.as_ptr().add(header.dwStrOffset as usize) as *const u16,
                header.dwStrLen as usize,
            );
            assert_eq!(String::from_utf16(text).unwrap(), "hello");
        }
    }
}
