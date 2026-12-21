//! A registry that hands out stable [`ImageId`]s for decoded images.

use std::path::Path;

use rustui_render::command::{FontId, ImageId};
use rustui_render::renderer::{ImageData, ResourceProvider};

use crate::decode::{DecodedImage, ImageError, decode, decode_file};

/// Owns decoded images and maps them to [`ImageId`]s.
///
/// IDs are indices into the registry, so a given image keeps its ID for the
/// lifetime of the registry. The registry implements [`ResourceProvider`], so
/// a renderer can look images up directly.
///
/// ```
/// use rustui_image::{DecodedImage, ImageRegistry};
/// let mut registry = ImageRegistry::new();
/// let id = registry.register(DecodedImage::transparent(4, 4));
/// assert!(registry.get(id).is_some());
/// ```
#[derive(Clone, Debug, Default)]
pub struct ImageRegistry {
    images: Vec<DecodedImage>,
}

impl ImageRegistry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an already decoded image.
    pub fn register(&mut self, image: DecodedImage) -> ImageId {
        let id = ImageId::from_raw(self.images.len() as u64);
        self.images.push(image);
        id
    }

    /// Decodes `bytes` and registers the result.
    pub fn decode_and_register(&mut self, bytes: &[u8]) -> Result<ImageId, ImageError> {
        Ok(self.register(decode(bytes)?))
    }

    /// Reads, decodes and registers an image file.
    pub fn decode_file(&mut self, path: &Path) -> Result<ImageId, ImageError> {
        Ok(self.register(decode_file(path)?))
    }

    /// Looks up a registered image.
    #[must_use]
    pub fn get(&self, id: ImageId) -> Option<&DecodedImage> {
        self.images.get(id.raw() as usize)
    }

    /// Number of registered images.
    #[must_use]
    pub fn len(&self) -> usize {
        self.images.len()
    }

    /// Whether no images are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.images.is_empty()
    }
}

impl ResourceProvider for ImageRegistry {
    fn font(&self, id: FontId) -> Option<&[u8]> {
        let _ = id;
        None
    }

    fn image(&self, id: ImageId) -> Option<ImageData<'_>> {
        self.get(id).map(DecodedImage::data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_png() -> Vec<u8> {
        use image::ImageEncoder;
        let pixels = vec![10, 20, 30, 255, 40, 50, 60, 255];
        let mut output = Vec::new();
        image::codecs::png::PngEncoder::new(&mut output)
            .write_image(&pixels, 2, 1, image::ExtendedColorType::Rgba8)
            .expect("encode sample");
        output
    }

    #[test]
    fn ids_are_stable_and_sequential() {
        let mut registry = ImageRegistry::new();
        assert!(registry.is_empty());
        let first = registry.register(DecodedImage::transparent(1, 1));
        let second = registry.register(DecodedImage::transparent(2, 2));
        assert_eq!(first.raw(), 0);
        assert_eq!(second.raw(), 1);
        assert_eq!(registry.len(), 2);
        assert_eq!(registry.get(first).expect("first").width(), 1);
    }

    #[test]
    fn decodes_and_registers() {
        let mut registry = ImageRegistry::new();
        let id = registry.decode_and_register(&sample_png()).expect("decoded");
        let image = registry.get(id).expect("registered");
        assert_eq!(image.width(), 2);
        assert_eq!(image.height(), 1);
    }

    #[test]
    fn provides_image_data_to_renderers() {
        let mut registry = ImageRegistry::new();
        let id = registry.register(DecodedImage::transparent(3, 2));
        let data = registry.image(id).expect("image data");
        assert_eq!(data.width, 3);
        assert_eq!(data.height, 2);
        assert_eq!(data.rgba.len(), 3 * 2 * 4);
        assert!(registry.font(FontId::from_raw(0)).is_none());
        assert!(registry.image(ImageId::from_raw(99)).is_none());
    }

    #[test]
    fn bad_bytes_are_not_registered() {
        let mut registry = ImageRegistry::new();
        assert!(registry.decode_and_register(b"nope").is_err());
        assert!(registry.is_empty());
    }
}
