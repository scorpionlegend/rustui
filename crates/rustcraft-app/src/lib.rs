//! RustCraft application foundation.
//!
//! Project structure:
//! - `app`: application state and update loop
//! - `ui`: ETUI view composition
//! - `services`: backend adapters (OpenCode/RustCraft/Git) behind traits

pub mod app;
pub mod services;
pub mod ui;
