//! Production text for RustUI: font discovery, shaping, fallback, line
//! breaking and metrics.
//!
//! [`ProductionTextSystem`] implements the
//! [`TextSystem`](rustui_render::text::TextSystem) contract used by built-in
//! widgets. It discovers installed fonts, shapes runs with `rustybuzz`,
//! substitutes fonts for missing glyphs, wraps lines with Unicode break rules
//! and reports metrics from the actual font.
//!
//! ```no_run
//! use rustui_text::ProductionTextSystem;
//! use rustui_render::text::{TextStyle, TextSystem};
//!
//! let mut text = ProductionTextSystem::new();
//! let shaped = text.shape("Hello, world", &TextStyle::new(14.0), Some(200.0));
//! for run in shaped.runs() {
//!     println!("{} glyphs in font {:?}", run.glyphs.len(), run.font);
//! }
//! ```

#![forbid(unsafe_code)]

pub mod database;
pub mod linebreak;
pub mod system;

pub use database::{FaceRecord, FontDatabase};
pub use system::ProductionTextSystem;
