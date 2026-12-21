//! Clipboard access behind a platform-neutral trait.

use std::error::Error;
use std::fmt;

/// A clipboard failure.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ClipboardError {
    /// The platform clipboard is not available.
    Unavailable,
    /// The requested format is not supported.
    Unsupported(String),
    /// The platform backend failed.
    Backend(String),
}

impl fmt::Display for ClipboardError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => write!(formatter, "clipboard is unavailable"),
            Self::Unsupported(format) => {
                write!(formatter, "clipboard format is unsupported: {format}")
            }
            Self::Backend(message) => write!(formatter, "clipboard backend error: {message}"),
        }
    }
}

impl Error for ClipboardError {}

/// Platform clipboard access.
///
/// Implementations are supplied by platform backends. Rich editors use the
/// text and HTML methods; custom widgets can use the generic format methods.
pub trait Clipboard {
    /// Reads plain text.
    fn read_text(&mut self) -> Result<Option<String>, ClipboardError>;

    /// Writes plain text.
    fn write_text(&mut self, text: &str) -> Result<(), ClipboardError>;

    /// Reads HTML.
    fn read_html(&mut self) -> Result<Option<String>, ClipboardError> {
        Ok(None)
    }

    /// Writes HTML.
    fn write_html(&mut self, html: &str) -> Result<(), ClipboardError> {
        let _ = html;
        Err(ClipboardError::Unsupported("text/html".into()))
    }

    /// Reads a custom format.
    fn read(&mut self, format: &str) -> Result<Option<Vec<u8>>, ClipboardError> {
        let _ = format;
        Ok(None)
    }

    /// Writes a custom format.
    fn write(&mut self, format: &str, data: &[u8]) -> Result<(), ClipboardError> {
        let _ = (format, data);
        Err(ClipboardError::Unsupported("custom format".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MemoryClipboard {
        text: Option<String>,
    }

    impl Clipboard for MemoryClipboard {
        fn read_text(&mut self) -> Result<Option<String>, ClipboardError> {
            Ok(self.text.clone())
        }

        fn write_text(&mut self, text: &str) -> Result<(), ClipboardError> {
            self.text = Some(text.to_owned());
            Ok(())
        }
    }

    #[test]
    fn clipboard_is_object_safe_and_round_trips_text() {
        let mut clipboard = MemoryClipboard { text: None };
        let dynamic: &mut dyn Clipboard = &mut clipboard;
        dynamic.write_text("hello").unwrap();
        assert_eq!(dynamic.read_text().unwrap().as_deref(), Some("hello"));
        assert_eq!(
            dynamic.read_html().unwrap(),
            None,
            "default HTML read is empty"
        );
        assert!(dynamic.write_html("<b>x</b>").is_err());
    }
}
