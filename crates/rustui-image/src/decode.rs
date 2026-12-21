//! Decoding image files into RGBA8 pixels.

use std::fmt;
use std::path::Path;

use rustui_core::geometry::Size;
use rustui_render::renderer::ImageData;

/// A decoded image in RGBA8 order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedImage {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl DecodedImage {
    /// Creates an image, checking that `rgba` holds `width * height * 4` bytes.
    pub fn new(width: u32, height: u32, rgba: impl Into<Vec<u8>>) -> Result<Self, ImageError> {
        let rgba = rgba.into();
        let expected = width as usize * height as usize * 4;
        if rgba.len() != expected {
            return Err(ImageError::InvalidBuffer {
                expected,
                actual: rgba.len(),
            });
        }
        Ok(Self {
            width,
            height,
            rgba,
        })
    }

    /// A fully transparent image.
    #[must_use]
    pub fn transparent(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            rgba: vec![0; width as usize * height as usize * 4],
        }
    }

    /// Width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Size in pixels.
    #[must_use]
    pub fn size(&self) -> Size {
        Size::new(self.width as f32, self.height as f32)
    }

    /// Row-major RGBA8 pixels.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// Borrowed renderer view of the pixels.
    #[must_use]
    pub fn data(&self) -> ImageData<'_> {
        ImageData {
            width: self.width,
            height: self.height,
            rgba: &self.rgba,
        }
    }

    /// Whether the image has no pixels.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }
}

/// Why an image could not be decoded or registered.
#[derive(Debug)]
pub enum ImageError {
    /// The file could not be read.
    Io(std::io::Error),
    /// The bytes are not a supported image.
    Decode(String),
    /// Pixel data does not match the stated dimensions.
    InvalidBuffer {
        /// Required byte count.
        expected: usize,
        /// Supplied byte count.
        actual: usize,
    },
}

impl fmt::Display for ImageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "could not read image: {error}"),
            Self::Decode(message) => write!(formatter, "could not decode image: {message}"),
            Self::InvalidBuffer { expected, actual } => {
                write!(formatter, "expected {expected} RGBA bytes, got {actual}")
            }
        }
    }
}

impl std::error::Error for ImageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Decode(_) | Self::InvalidBuffer { .. } => None,
        }
    }
}

impl From<std::io::Error> for ImageError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

/// Decodes PNG, JPEG, GIF or WebP bytes to RGBA8.
pub fn decode(bytes: &[u8]) -> Result<DecodedImage, ImageError> {
    let reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| ImageError::Decode(error.to_string()))?;
    let decoded = reader
        .decode()
        .map_err(|error| ImageError::Decode(error.to_string()))?;
    let rgba = decoded.to_rgba8();
    let (width, height) = rgba.dimensions();
    Ok(DecodedImage {
        width,
        height,
        rgba: rgba.into_raw(),
    })
}

/// Reads and decodes an image file.
pub fn decode_file(path: &Path) -> Result<DecodedImage, ImageError> {
    decode(&std::fs::read(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_png() -> Vec<u8> {
        use image::ImageEncoder;
        // A 2x2 RGBA PNG generated in the test so it needs no external assets.
        let pixels = vec![
            255, 0, 0, 255, // red
            0, 255, 0, 255, // green
            0, 0, 255, 255, // blue
            255, 255, 255, 255, // white
        ];
        let mut output = Vec::new();
        image::codecs::png::PngEncoder::new(&mut output)
            .write_image(&pixels, 2, 2, image::ExtendedColorType::Rgba8)
            .expect("encode sample");
        output
    }

    #[test]
    fn decodes_png_to_rgba() {
        let image = decode(&sample_png()).expect("decoded");
        assert_eq!(image.width(), 2);
        assert_eq!(image.height(), 2);
        assert_eq!(image.rgba().len(), 2 * 2 * 4);
        assert_eq!(image.data().rgba.len(), 16);
    }

    #[test]
    fn rejects_garbage() {
        assert!(matches!(decode(b"not an image"), Err(ImageError::Decode(_))));
    }

    #[test]
    fn validates_buffer_length() {
        assert!(matches!(
            DecodedImage::new(2, 2, vec![0; 3]),
            Err(ImageError::InvalidBuffer {
                expected: 16,
                actual: 3
            })
        ));
        assert!(DecodedImage::new(1, 1, vec![0; 4]).is_ok());
    }

    #[test]
    fn transparent_images_are_empty_when_zero_sized() {
        let image = DecodedImage::transparent(0, 4);
        assert!(image.is_empty());
        assert_eq!(image.size().width, 0.0);
    }
}
