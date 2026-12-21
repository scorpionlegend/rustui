//! winit backend for RustUI.
//!
//! [`WinitPlatform`] implements RustUI's platform contract using winit's
//! application-handler event loop model. Native windows are represented by
//! [`WinitWindow`].

#![forbid(unsafe_code)]

pub mod accessibility;
pub mod clipboard;
pub mod convert;
pub mod platform;
pub mod window;

pub use platform::WinitPlatform;
pub use window::WinitWindow;
