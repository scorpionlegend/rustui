//! Rendering contracts for RustUI.
//!
//! Widgets paint into a [`painter::Painter`]. The default implementation of
//! that trait records commands into a [`scene::Scene`], which a platform
//! renderer later consumes. Text is represented as positioned glyph runs so a
//! rich-text engine such as OpenWrite can hand over its own shaped output
//! without RustUI taking ownership of the document or its shaping.

#![forbid(unsafe_code)]

pub mod command;
pub mod damage;
pub mod debug;
pub mod painter;
pub mod placeholder;
pub mod renderer;
pub mod scene;
pub mod text;
