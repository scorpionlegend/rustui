//! winit backend for RustUI.
//!
//! [`WinitPlatform`] implements RustUI's platform contract using winit's
//! application-handler event loop model. Native windows are represented by
//! [`WinitWindow`].
//!
//! On Windows the backend also subclasses the window procedure to answer IME
//! surrounding-text requests that winit itself does not expose.

pub mod accessibility;
pub mod clipboard;
pub mod convert;
pub mod platform;
pub mod window;

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod tsf;

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod windows_ime;

pub use platform::WinitPlatform;
pub use window::WinitWindow;
