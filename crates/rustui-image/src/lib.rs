//! Images for RustUI: decoding, [`ImageId`] registration and placeholders.
//!
//! [`ImageRegistry`] decodes PNG, JPEG, GIF and WebP into RGBA8, assigns stable
//! [`ImageId`]s and implements
//! [`ResourceProvider`](rustui_render::renderer::ResourceProvider) so
//! renderers can read the pixels. [`placeholder`] draws media placeholders with
//! plain painter commands when no image is available.
//!
//! ```no_run
//! use rustui_image::ImageRegistry;
//! use std::path::Path;
//!
//! let mut images = ImageRegistry::new();
//! let id = images.decode_file(Path::new("photo.png")).expect("decoded");
//! println!("registered {id:?}");
//! ```

#![forbid(unsafe_code)]

pub mod decode;
pub mod registry;

pub use decode::{DecodedImage, ImageError, decode, decode_file};
pub use registry::ImageRegistry;

pub use rustui_render::placeholder::{MediaKind, PlaceholderStyle, paint_placeholder};

pub use rustui_render::command::ImageId;
