//! Text-encoded golden images for regression tests.
//!
//! A [`GoldenImage`] captures a [`Surface`] as run-length encoded RGBA rows.
//! Tests compare rendered output against a checked-in file and print the first
//! differing pixel on mismatch. The encoding is plain text so golden updates
//! show up as readable diffs.
//!
//! ```
//! use rustui_core::color::Color;
//! use rustui_render_software::golden::GoldenImage;
//! use rustui_render_software::Surface;
//!
//! let mut surface = Surface::new(2, 1);
//! surface.clear(Color::WHITE);
//! let golden = GoldenImage::from_surface(&surface);
//! let restored = GoldenImage::decode(&golden.encode()).expect("round trip");
//! assert_eq!(golden, restored);
//! ```

use std::fmt;

use crate::surface::Surface;

const HEADER: &str = "rustui-golden 1";

/// A captured surface as RGBA8 pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoldenImage {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl GoldenImage {
    /// Captures `surface`.
    #[must_use]
    pub fn from_surface(surface: &Surface) -> Self {
        let mut rgba = Vec::with_capacity(surface.pixels().len() * 4);
        for pixel in surface.pixels() {
            rgba.extend_from_slice(pixel);
        }
        Self {
            width: surface.width(),
            height: surface.height(),
            rgba,
        }
    }

    /// Builds an image from raw RGBA8 bytes.
    pub fn from_rgba(width: u32, height: u32, rgba: impl Into<Vec<u8>>) -> Result<Self, GoldenError> {
        let rgba = rgba.into();
        let expected = width as usize * height as usize * 4;
        if rgba.len() != expected {
            return Err(GoldenError::PixelCount {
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

    /// Raw RGBA8 pixels.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// The RGBA of one pixel.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = (y as usize * self.width as usize + x as usize) * 4;
        Some([
            self.rgba[index],
            self.rgba[index + 1],
            self.rgba[index + 2],
            self.rgba[index + 3],
        ])
    }

    /// Encodes the image as text with run-length encoded rows.
    #[must_use]
    pub fn encode(&self) -> String {
        let mut output = String::new();
        output.push_str(HEADER);
        output.push('\n');
        output.push_str(&format!("{}x{}\n", self.width, self.height));
        for y in 0..self.height {
            let mut run: Option<([u8; 4], usize)> = None;
            let mut tokens: Vec<String> = Vec::new();
            for x in 0..=self.width {
                let pixel = if x < self.width {
                    self.pixel(x, y)
                } else {
                    None
                };
                match (run, pixel) {
                    (Some((color, count)), Some(next)) if color == next => {
                        run = Some((color, count + 1));
                    }
                    (Some((color, count)), _) => {
                        push_token(&mut tokens, color, count);
                        run = pixel.map(|next| (next, 1));
                    }
                    (None, Some(next)) => run = Some((next, 1)),
                    (None, None) => {}
                }
            }
            output.push_str(&tokens.join(" "));
            output.push('\n');
        }
        output
    }

    /// Decodes text produced by [`encode`](Self::encode).
    pub fn decode(text: &str) -> Result<Self, GoldenError> {
        let mut lines = text.lines();
        let header = lines.next().ok_or(GoldenError::Header)?;
        if header.trim() != HEADER {
            return Err(GoldenError::Header);
        }
        let dimensions = lines.next().ok_or(GoldenError::Dimensions)?;
        let (width, height) = dimensions
            .split_once('x')
            .ok_or(GoldenError::Dimensions)?;
        let width: u32 = width.trim().parse().map_err(|_| GoldenError::Dimensions)?;
        let height: u32 = height.trim().parse().map_err(|_| GoldenError::Dimensions)?;

        let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
        for _ in 0..height {
            let row = lines.next().ok_or(GoldenError::RowCount)?;
            let mut pixels = 0u32;
            for token in row.split_whitespace() {
                let (count, hex) = match token.split_once('*') {
                    Some((count, hex)) => (
                        count.parse::<u32>().map_err(|_| GoldenError::Token)?,
                        hex,
                    ),
                    None => (1, token),
                };
                let color = decode_hex(hex)?;
                for _ in 0..count {
                    rgba.extend_from_slice(&color);
                }
                pixels += count;
            }
            if pixels != width {
                return Err(GoldenError::RowWidth {
                    expected: width,
                    actual: pixels,
                });
            }
        }
        Self::from_rgba(width, height, rgba)
    }

    /// Compares against `other`, returning the first difference.
    pub fn compare(&self, other: &Self) -> Result<(), GoldenMismatch> {
        if self.width != other.width || self.height != other.height {
            return Err(GoldenMismatch::Dimensions {
                expected: (other.width, other.height),
                actual: (self.width, self.height),
            });
        }
        let mut differing = 0;
        let mut max_delta = 0;
        let mut first = None;
        for y in 0..self.height {
            for x in 0..self.width {
                let expected = other.pixel(x, y).unwrap_or([0; 4]);
                let actual = self.pixel(x, y).unwrap_or([0; 4]);
                if expected != actual {
                    differing += 1;
                    let delta = expected
                        .iter()
                        .zip(actual.iter())
                        .map(|(e, a)| e.abs_diff(*a))
                        .max()
                        .unwrap_or(0);
                    max_delta = max_delta.max(delta);
                    first.get_or_insert((x, y, expected, actual));
                }
            }
        }
        match first {
            Some((x, y, expected, actual)) => Err(GoldenMismatch::Pixels(GoldenDiff {
                x,
                y,
                expected,
                actual,
                differing,
                max_channel_delta: max_delta,
            })),
            None => Ok(()),
        }
    }
}

fn push_token(tokens: &mut Vec<String>, color: [u8; 4], count: usize) {
    let hex = hex(color);
    if count == 1 {
        tokens.push(hex);
    } else {
        tokens.push(format!("{count}*{hex}"));
    }
}

fn hex(color: [u8; 4]) -> String {
    format!(
        "{:02x}{:02x}{:02x}{:02x}",
        color[0], color[1], color[2], color[3]
    )
}

fn decode_hex(hex: &str) -> Result<[u8; 4], GoldenError> {
    if hex.len() != 8 {
        return Err(GoldenError::Token);
    }
    let mut color = [0u8; 4];
    for (index, channel) in color.iter_mut().enumerate() {
        *channel = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16)
            .map_err(|_| GoldenError::Token)?;
    }
    Ok(color)
}

/// Why a golden image could not be decoded or captured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoldenError {
    /// The header line is missing or wrong.
    Header,
    /// The `WxH` line is missing or malformed.
    Dimensions,
    /// Fewer rows than the stated height.
    RowCount,
    /// A row has the wrong number of pixels.
    RowWidth {
        /// Stated width.
        expected: u32,
        /// Pixels found in the row.
        actual: u32,
    },
    /// A run token or hex color is malformed.
    Token,
    /// Pixel data does not match the dimensions.
    PixelCount {
        /// Required byte count.
        expected: usize,
        /// Supplied byte count.
        actual: usize,
    },
}

impl fmt::Display for GoldenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Header => write!(formatter, "missing or unsupported golden header"),
            Self::Dimensions => write!(formatter, "missing or malformed golden dimensions"),
            Self::RowCount => write!(formatter, "fewer rows than the stated height"),
            Self::RowWidth { expected, actual } => {
                write!(formatter, "row has {actual} pixels, expected {expected}")
            }
            Self::Token => write!(formatter, "malformed run token"),
            Self::PixelCount { expected, actual } => {
                write!(formatter, "expected {expected} RGBA bytes, got {actual}")
            }
        }
    }
}

impl std::error::Error for GoldenError {}

/// How a rendered image differs from its golden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoldenMismatch {
    /// Image sizes differ.
    Dimensions {
        /// Golden dimensions.
        expected: (u32, u32),
        /// Rendered dimensions.
        actual: (u32, u32),
    },
    /// Pixels differ.
    Pixels(GoldenDiff),
}

impl fmt::Display for GoldenMismatch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dimensions { expected, actual } => write!(
                formatter,
                "size mismatch: golden is {}x{}, rendered is {}x{}",
                expected.0, expected.1, actual.0, actual.1
            ),
            Self::Pixels(diff) => write!(formatter, "{diff}"),
        }
    }
}

impl std::error::Error for GoldenMismatch {}

/// The first differing pixel and summary statistics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoldenDiff {
    /// X coordinate of the first difference.
    pub x: u32,
    /// Y coordinate of the first difference.
    pub y: u32,
    /// Golden pixel.
    pub expected: [u8; 4],
    /// Rendered pixel.
    pub actual: [u8; 4],
    /// Total differing pixels.
    pub differing: usize,
    /// Largest per-channel difference.
    pub max_channel_delta: u8,
}

impl fmt::Display for GoldenDiff {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "first difference at ({}, {}): expected #{}, got #{}; {} pixel(s) differ, max channel delta {}",
            self.x,
            self.y,
            hex(self.expected),
            hex(self.actual),
            self.differing,
            self.max_channel_delta
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustui_core::color::Color;

    #[test]
    fn encodes_and_decodes_round_trip() {
        let mut surface = Surface::new(3, 2);
        surface.clear(Color::rgb(10, 20, 30));
        surface.blend(1, 0, Color::rgba(255, 0, 0, 128), 1.0);
        let golden = GoldenImage::from_surface(&surface);
        let encoded = golden.encode();
        assert!(encoded.starts_with(HEADER));
        let decoded = GoldenImage::decode(&encoded).expect("decoded");
        assert_eq!(golden, decoded);
        assert_eq!(decoded.width(), 3);
        assert_eq!(decoded.height(), 2);
    }

    #[test]
    fn runs_compress_repeated_pixels() {
        let mut surface = Surface::new(4, 1);
        surface.clear(Color::WHITE);
        let encoded = GoldenImage::from_surface(&surface).encode();
        assert!(encoded.contains("4*ffffffff"), "got {encoded:?}");
    }

    #[test]
    fn compares_and_reports_the_first_difference() {
        let mut a = Surface::new(2, 1);
        a.clear(Color::BLACK);
        let mut b = Surface::new(2, 1);
        b.clear(Color::BLACK);
        b.blend(1, 0, Color::WHITE, 1.0);
        let golden = GoldenImage::from_surface(&a);
        let actual = GoldenImage::from_surface(&b);
        let mismatch = actual.compare(&golden).expect_err("differs");
        match mismatch {
            GoldenMismatch::Pixels(diff) => {
                assert_eq!((diff.x, diff.y), (1, 0));
                assert_eq!(diff.differing, 1);
                assert_eq!(diff.max_channel_delta, 255);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn compares_dimensions() {
        let small = GoldenImage::from_rgba(1, 1, vec![0; 4]).expect("small");
        let large = GoldenImage::from_rgba(2, 1, vec![0; 8]).expect("large");
        assert!(matches!(
            large.compare(&small),
            Err(GoldenMismatch::Dimensions { .. })
        ));
    }

    #[test]
    fn rejects_malformed_text() {
        assert_eq!(GoldenImage::decode("nope"), Err(GoldenError::Header));
        assert_eq!(
            GoldenImage::decode("rustui-golden 1\nbad"),
            Err(GoldenError::Dimensions)
        );
        assert_eq!(
            GoldenImage::decode("rustui-golden 1\n1x1\nzzzzzzzz"),
            Err(GoldenError::Token)
        );
        assert_eq!(
            GoldenImage::decode("rustui-golden 1\n2x1\nffffffff"),
            Err(GoldenError::RowWidth {
                expected: 2,
                actual: 1
            })
        );
    }
}
