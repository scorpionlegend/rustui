//! Platform abstraction contracts for RustUI.
//!
//! Concrete backends (for example a `winit` backend) live in separate crates
//! and implement these traits. RustUI Core never depends on a particular
//! windowing library.

#![forbid(unsafe_code)]

pub mod accessibility;
pub mod platform;
pub mod window;

pub use accessibility::AccessibilityAdapter;
pub use platform::{Platform, PlatformApp, PlatformCtx, WindowHost};
pub use window::{CursorIcon, PlatformError, WindowBackend, WindowOptions};
