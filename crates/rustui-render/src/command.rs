//! Drawing primitives shared by painters, scenes and renderers.

use rustui_core::color::Color;
use rustui_core::geometry::{Point, Rect};

/// Identifies a registered font resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FontId(u32);

impl FontId {
    /// Wraps a raw resource index.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self(raw)
    }

    /// The raw resource index.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// Identifies a registered image resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImageId(u64);

impl ImageId {
    /// Wraps a raw resource index.
    #[must_use]
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// The raw resource index.
    #[must_use]
    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// Identifies a compositing layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LayerId(u64);

impl LayerId {
    /// Wraps a raw value.
    #[must_use]
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// The raw value.
    #[must_use]
    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// One positioned glyph.
///
/// Coordinates are relative to the origin passed to
/// [`crate::painter::Painter::draw_text`]. `cluster` is the source byte offset
/// of the glyph's character cluster, which lets an editor map glyphs back to
/// document positions.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Glyph {
    /// Font-specific glyph identifier.
    pub glyph_id: u32,
    /// Source byte offset of the cluster.
    pub cluster: usize,
    /// Horizontal position relative to the text origin.
    pub x: f32,
    /// Baseline position relative to the text origin.
    pub y: f32,
    /// Horizontal advance.
    pub advance: f32,
}

/// A shaped run of glyphs from a single font.
#[derive(Clone, Debug, PartialEq)]
pub struct GlyphRun {
    /// Font resource.
    pub font: FontId,
    /// Font size in logical pixels.
    pub size: f32,
    /// Text color.
    pub color: Color,
    /// Glyphs in visual order.
    pub glyphs: Vec<Glyph>,
}

impl GlyphRun {
    /// Creates an empty run.
    #[must_use]
    pub fn new(font: FontId, size: f32, color: Color) -> Self {
        Self {
            font,
            size,
            color,
            glyphs: Vec::new(),
        }
    }

    /// The approximate bounding rectangle of the run, relative to its origin.
    #[must_use]
    pub fn bounds(&self) -> Rect {
        let mut bounds = Rect::ZERO;
        for glyph in &self.glyphs {
            let glyph_rect = Rect::new(
                glyph.x,
                glyph.y - self.size,
                glyph.advance.max(0.0),
                self.size * 1.2,
            );
            bounds = bounds.union(glyph_rect);
        }
        bounds
    }
}

/// How an image is fitted into its destination rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageFit {
    /// Stretch to fill the rectangle.
    #[default]
    Fill,
    /// Scale uniformly to fit entirely inside.
    Contain,
    /// Scale uniformly to cover, cropping overflow.
    Cover,
    /// Draw at natural size, aligned to the top-left.
    None,
}

/// A path vertex stream.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    /// Commands in order.
    pub verbs: Vec<PathVerb>,
}

/// One path command.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathVerb {
    /// Start a subpath at a point.
    MoveTo(Point),
    /// A straight line.
    LineTo(Point),
    /// A quadratic Bézier curve.
    QuadTo {
        /// Control point.
        ctrl: Point,
        /// End point.
        to: Point,
    },
    /// A cubic Bézier curve.
    CubicTo {
        /// First control point.
        c1: Point,
        /// Second control point.
        c2: Point,
        /// End point.
        to: Point,
    },
    /// Close the current subpath.
    Close,
}

impl Path {
    /// An empty path.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a move.
    #[must_use]
    pub fn move_to(mut self, point: Point) -> Self {
        self.verbs.push(PathVerb::MoveTo(point));
        self
    }

    /// Appends a line.
    #[must_use]
    pub fn line_to(mut self, point: Point) -> Self {
        self.verbs.push(PathVerb::LineTo(point));
        self
    }

    /// Appends a quadratic curve.
    #[must_use]
    pub fn quad_to(mut self, ctrl: Point, to: Point) -> Self {
        self.verbs.push(PathVerb::QuadTo { ctrl, to });
        self
    }

    /// Appends a cubic curve.
    #[must_use]
    pub fn cubic_to(mut self, c1: Point, c2: Point, to: Point) -> Self {
        self.verbs.push(PathVerb::CubicTo { c1, c2, to });
        self
    }

    /// Closes the current subpath.
    #[must_use]
    pub fn close(mut self) -> Self {
        self.verbs.push(PathVerb::Close);
        self
    }

    /// A rectangular path.
    #[must_use]
    pub fn rect(rect: Rect) -> Self {
        Self::new()
            .move_to(rect.origin())
            .line_to(Point::new(rect.right(), rect.y))
            .line_to(Point::new(rect.right(), rect.bottom()))
            .line_to(Point::new(rect.x, rect.bottom()))
            .close()
    }

    /// A rounded-rectangle path using quadratic corners.
    #[must_use]
    pub fn rounded_rect(rect: Rect, radius: f32) -> Self {
        let radius = radius.max(0.0).min(rect.width / 2.0).min(rect.height / 2.0);
        if radius <= 0.0 {
            return Self::rect(rect);
        }
        let left = rect.x;
        let top = rect.y;
        let right = rect.right();
        let bottom = rect.bottom();
        Self::new()
            .move_to(Point::new(left + radius, top))
            .line_to(Point::new(right - radius, top))
            .quad_to(Point::new(right, top), Point::new(right, top + radius))
            .line_to(Point::new(right, bottom - radius))
            .quad_to(
                Point::new(right, bottom),
                Point::new(right - radius, bottom),
            )
            .line_to(Point::new(left + radius, bottom))
            .quad_to(Point::new(left, bottom), Point::new(left, bottom - radius))
            .line_to(Point::new(left, top + radius))
            .quad_to(Point::new(left, top), Point::new(left + radius, top))
            .close()
    }
}

/// A 2D affine transform.
///
/// Points are transformed as:
/// `x' = m11 * x + m21 * y + dx`,
/// `y' = m12 * x + m22 * y + dy`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    /// x scale / skew.
    pub m11: f32,
    /// y skew from x.
    pub m12: f32,
    /// x skew from y.
    pub m21: f32,
    /// y scale.
    pub m22: f32,
    /// x translation.
    pub dx: f32,
    /// y translation.
    pub dy: f32,
}

impl Transform {
    /// The identity transform.
    pub const IDENTITY: Self = Self {
        m11: 1.0,
        m12: 0.0,
        m21: 0.0,
        m22: 1.0,
        dx: 0.0,
        dy: 0.0,
    };

    /// A translation.
    #[must_use]
    pub const fn translate(x: f32, y: f32) -> Self {
        Self {
            dx: x,
            dy: y,
            ..Self::IDENTITY
        }
    }

    /// A scale.
    #[must_use]
    pub const fn scale(x: f32, y: f32) -> Self {
        Self {
            m11: x,
            m22: y,
            ..Self::IDENTITY
        }
    }

    /// A rotation in radians.
    #[must_use]
    pub fn rotate(radians: f32) -> Self {
        let (sin, cos) = radians.sin_cos();
        Self {
            m11: cos,
            m12: sin,
            m21: -sin,
            m22: cos,
            dx: 0.0,
            dy: 0.0,
        }
    }

    /// Applies the transform to a point.
    #[must_use]
    pub fn apply(self, point: Point) -> Point {
        Point::new(
            self.m11 * point.x + self.m21 * point.y + self.dx,
            self.m12 * point.x + self.m22 * point.y + self.dy,
        )
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_rect_clamps_radius() {
        let path = Path::rounded_rect(Rect::new(0.0, 0.0, 10.0, 10.0), 100.0);
        assert!(path.verbs.len() > 4);
        let plain = Path::rounded_rect(Rect::new(0.0, 0.0, 10.0, 10.0), 0.0);
        assert_eq!(plain, Path::rect(Rect::new(0.0, 0.0, 10.0, 10.0)));
    }

    #[test]
    fn transforms_apply() {
        let transform = Transform::translate(10.0, 20.0);
        assert_eq!(
            transform.apply(Point::new(1.0, 2.0)),
            Point::new(11.0, 22.0)
        );
        let scaled = Transform::scale(2.0, 3.0);
        assert_eq!(scaled.apply(Point::new(4.0, 5.0)), Point::new(8.0, 15.0));
    }

    #[test]
    fn glyph_run_bounds_cover_glyphs() {
        let run = GlyphRun {
            font: FontId::from_raw(0),
            size: 10.0,
            color: Color::BLACK,
            glyphs: vec![
                Glyph {
                    glyph_id: 1,
                    cluster: 0,
                    x: 0.0,
                    y: 10.0,
                    advance: 5.0,
                },
                Glyph {
                    glyph_id: 2,
                    cluster: 1,
                    x: 5.0,
                    y: 10.0,
                    advance: 5.0,
                },
            ],
        };
        let bounds = run.bounds();
        assert_eq!(bounds.x, 0.0);
        assert_eq!(bounds.width, 10.0);
        assert!(bounds.height > 0.0);
    }
}
