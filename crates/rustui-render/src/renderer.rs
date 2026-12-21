//! Backend-facing rendering traits and resource access.

use std::sync::Arc;

use rustui_core::geometry::Size;

use crate::command::{FontId, ImageId};
use crate::scene::Scene;

/// The surface a renderer draws into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderTarget {
    /// Size in logical pixels.
    pub size: Size,
    /// Logical-to-physical scale factor.
    pub scale_factor: f32,
}

impl RenderTarget {
    /// Creates a target.
    #[must_use]
    pub fn new(size: Size, scale_factor: f32) -> Self {
        Self { size, scale_factor }
    }

    /// The physical pixel dimensions, rounded up and at least one pixel.
    #[must_use]
    pub fn physical_size(&self) -> (u32, u32) {
        (
            (self.size.width * self.scale_factor).ceil().max(1.0) as u32,
            (self.size.height * self.scale_factor).ceil().max(1.0) as u32,
        )
    }
}

/// Decoded image pixels in RGBA8 order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageData<'a> {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Row-major RGBA8 data.
    pub rgba: &'a [u8],
}

/// Font and image data used by a renderer.
///
/// The registry is the bridge between external text engines and RustUI: an
/// adapter can register a face from another engine's font database and map its
/// opaque face ID to a RustUI [`FontId`].
pub trait ResourceProvider {
    /// Font file bytes for `id`.
    fn font(&self, id: FontId) -> Option<&[u8]>;

    /// The face index inside the font file, for font collections.
    fn font_index(&self, id: FontId) -> u32 {
        let _ = id;
        0
    }

    /// Decoded image data for `id`.
    fn image(&self, id: ImageId) -> Option<ImageData<'_>>;
}

/// One registered font file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontEntry {
    data: Arc<[u8]>,
    index: u32,
}

impl FontEntry {
    /// The font file bytes.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// The face index within the file.
    #[must_use]
    pub fn index(&self) -> u32 {
        self.index
    }
}

/// Owns font bytes and hands out stable [`FontId`]s.
///
/// This is intentionally independent of any shaping library. An adapter for an
/// external engine resolves a face opaque ID to bytes, registers them here once,
/// and caches the resulting RustUI ID.
#[derive(Clone, Debug, Default)]
pub struct FontRegistry {
    fonts: Vec<FontEntry>,
}

impl FontRegistry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers font bytes and returns their ID.
    pub fn register(&mut self, data: impl Into<Arc<[u8]>>, index: u32) -> FontId {
        let id = FontId::from_raw(self.fonts.len() as u32);
        self.fonts.push(FontEntry {
            data: data.into(),
            index,
        });
        id
    }

    /// Looks up a registered font.
    #[must_use]
    pub fn get(&self, id: FontId) -> Option<&FontEntry> {
        self.fonts.get(id.raw() as usize)
    }

    /// Number of registered fonts.
    #[must_use]
    pub fn len(&self) -> usize {
        self.fonts.len()
    }

    /// Whether no fonts are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.fonts.is_empty()
    }
}

impl ResourceProvider for FontRegistry {
    fn font(&self, id: FontId) -> Option<&[u8]> {
        self.get(id).map(FontEntry::data)
    }

    fn font_index(&self, id: FontId) -> u32 {
        self.get(id).map_or(0, FontEntry::index)
    }

    fn image(&self, id: ImageId) -> Option<ImageData<'_>> {
        let _ = id;
        None
    }
}

/// Consumes a recorded scene and draws it into a surface.
pub trait Renderer {
    /// Backend-specific error.
    type Error;

    /// Draws `scene` for `target`.
    fn render(&mut self, scene: &Scene, target: &RenderTarget) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_registry_assigns_stable_ids() {
        let mut registry = FontRegistry::new();
        assert!(registry.is_empty());
        let first = registry.register(vec![1, 2, 3], 0);
        let second = registry.register(vec![4, 5], 7);
        assert_ne!(first, second);
        assert_eq!(registry.font(first), Some(&[1, 2, 3][..]));
        assert_eq!(registry.font_index(second), 7);
        assert_eq!(registry.len(), 2);
        assert_eq!(registry.font(FontId::from_raw(99)), None);
        assert_eq!(registry.image(ImageId::from_raw(0)), None);
    }
}
