#!rust
//! CPU software rasterizer for RustUI.
//!
//! Rasterizes rectangles, paths, clips and glyph runs into a [Surface].
//!
//! # Usage
//!
//! `
//! use rustui_render_software::Surface;
//! let mut surface = rustui_render_software::Surface::new(100, 100);
//! surface.clear(rustui_core::color::Color::TRANSPARENT);
//! `
//!
pub mod glyphs;
pub mod raster;
pub mod surface;
