//! Platform abstraction contracts for ETUI.
//!
//! Concrete backends (for example a `winit` backend) live in separate crates
//! and implement these traits. ETUI Core never depends on a particular
//! windowing library.

#![forbid(unsafe_code)]

pub mod accessibility;
pub mod platform;
pub mod window;

pub use accessibility::AccessibilityAdapter;
pub use platform::{Platform, PlatformApp, PlatformCtx, WindowHost};
pub use window::{CursorIcon, MonitorInfo, PlatformError, WindowBackend, WindowOptions};
