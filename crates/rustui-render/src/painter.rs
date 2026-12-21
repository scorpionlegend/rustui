//! The drawing interface implemented by widgets and recorded by scenes.

use rustui_core::color::Color;
use rustui_core::geometry::{Point, Rect};

use crate::command::{GlyphRun, ImageFit, ImageId, LayerId, Path, Transform};

/// A compositing layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    /// Layer identifier, used by renderers for caching.
    pub id: LayerId,
    /// Opacity in `[0, 1]`.
    pub opacity: f32,
    /// Transform applied to the layer's contents.
    pub transform: Transform,
}

impl Layer {
    /// An opaque layer with the identity transform.
    #[must_use]
    pub fn new(id: LayerId) -> Self {
        Self {
            id,
            opacity: 1.0,
            transform: Transform::IDENTITY,
        }
    }

    /// Sets opacity.
    #[must_use]
    pub fn with_opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// Sets the transform.
    #[must_use]
    pub fn with_transform(mut self, transform: Transform) -> Self {
        self.transform = transform;
        self
    }
}

/// A target for drawing commands.
///
/// Widgets receive `&mut dyn Painter`; the application decides whether that is
/// a recording [`crate::scene::Scene`], a GPU renderer or a test double.
pub trait Painter {
    /// Fills a rectangle.
    fn fill_rect(&mut self, rect: Rect, color: Color);

    /// Strokes a rectangle outline centered on its edges.
    fn stroke_rect(&mut self, rect: Rect, width: f32, color: Color);

    /// Fills a path.
    fn fill_path(&mut self, path: &Path, color: Color);

    /// Strokes a path.
    fn stroke_path(&mut self, path: &Path, width: f32, color: Color);

    /// Draws a shaped glyph run at `origin`.
    fn draw_text(&mut self, origin: Point, run: &GlyphRun);

    /// Draws an image into `rect`.
    fn draw_image(&mut self, rect: Rect, image: ImageId, fit: ImageFit, opacity: f32);

    /// Restricts subsequent drawing to `rect`.
    fn push_clip(&mut self, rect: Rect);

    /// Restores the previous clip.
    fn pop_clip(&mut self);

    /// Starts a compositing layer.
    fn push_layer(&mut self, layer: Layer);

    /// Ends the current layer.
    fn pop_layer(&mut self);
}
