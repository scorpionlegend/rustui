//! CPU software rasterizer for RustUI.
//!
//! Rasterizes rectangles, paths, clips and glyph runs into a [`Surface`], and
//! renders recorded scenes with clip and layer stacks through
//! [`SoftwareRenderer`].
//!
//! # Usage
//!
//! ```
//! use rustui_render_software::Surface;
//! let mut surface = Surface::new(100, 100);
//! surface.clear(rustui_core::color::Color::TRANSPARENT);
//! ```

pub mod golden;
pub mod glyphs;
pub mod raster;
pub mod renderer;
pub mod surface;

pub use renderer::SoftwareRenderer;
pub use surface::Surface;
