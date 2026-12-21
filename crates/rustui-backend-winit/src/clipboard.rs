//! Platform clipboard backed by `arboard`.

use rustui_core::clipboard::{Clipboard, ClipboardError};

/// Clipboard implementation used by the winit backend.
///
/// If `arboard` cannot initialize (for example in a headless session), the
/// backend stays usable and clipboard operations report an error.
pub enum WinitClipboard {
    /// A working native clipboard.
    Available(arboard::Clipboard),
    /// Initialization failed; carries the reason.
    Unavailable(String),
}

impl Default for WinitClipboard {
    fn default() -> Self {
        Self::new()
    }
}

impl WinitClipboard {
    /// Opens the platform clipboard, falling back to an unavailable handle.
    #[must_use]
    pub fn new() -> Self {
        match arboard::Clipboard::new() {
            Ok(clipboard) => Self::Available(clipboard),
            Err(error) => Self::Unavailable(error.to_string()),
        }
    }

    /// Whether a native clipboard is available.
    #[must_use]
    pub fn is_available(&self) -> bool {
        matches!(self, Self::Available(_))
    }

    fn unavailable(&self) -> ClipboardError {
        match self {
            Self::Unavailable(reason) => ClipboardError::Backend(reason.clone()),
            Self::Available(_) => ClipboardError::Unavailable,
        }
    }
}

fn map_read<T>(result: Result<T, arboard::Error>) -> Result<Option<T>, ClipboardError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(arboard::Error::ContentNotAvailable) => Ok(None),
        Err(error) => Err(ClipboardError::Backend(error.to_string())),
    }
}

fn map_write(result: Result<(), arboard::Error>) -> Result<(), ClipboardError> {
    result.map_err(|error| ClipboardError::Backend(error.to_string()))
}

impl Clipboard for WinitClipboard {
    fn read_text(&mut self) -> Result<Option<String>, ClipboardError> {
        match self {
            Self::Available(clipboard) => map_read(clipboard.get_text()),
            Self::Unavailable(_) => Err(self.unavailable()),
        }
    }

    fn write_text(&mut self, text: &str) -> Result<(), ClipboardError> {
        match self {
            Self::Available(clipboard) => map_write(clipboard.set_text(text)),
            Self::Unavailable(_) => Err(self.unavailable()),
        }
    }

    fn read_html(&mut self) -> Result<Option<String>, ClipboardError> {
        match self {
            Self::Available(clipboard) => map_read(clipboard.get().html()),
            Self::Unavailable(_) => Err(self.unavailable()),
        }
    }

    fn write_html(&mut self, html: &str) -> Result<(), ClipboardError> {
        match self {
            Self::Available(clipboard) => map_write(clipboard.set().html(html, None)),
            Self::Unavailable(_) => Err(self.unavailable()),
        }
    }

    fn read(&mut self, format: &str) -> Result<Option<Vec<u8>>, ClipboardError> {
        Err(ClipboardError::Unsupported(format.to_owned()))
    }

    fn write(&mut self, format: &str, _data: &[u8]) -> Result<(), ClipboardError> {
        Err(ClipboardError::Unsupported(format.to_owned()))
    }
}
