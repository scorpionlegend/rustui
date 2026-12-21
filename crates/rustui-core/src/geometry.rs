//! Geometry primitives shared by every RustUI crate.
//!
//! RustUI uses logical pixels (device-independent pixels, "DIPs") with the
//! origin in the top-left corner and positive `y` pointing down. Platform
//! backends report a scale factor that converts between logical and physical
//! pixels.
//!
//! OpenWrite and other typographic engines work in points (1/72 inch). The
//! integration layer is responsible for converting: at the conventional 96 DPI
//! logical baseline, one point is `4 / 3` logical pixels.

use std::ops::{Add, Div, Mul, Sub};

/// A two-dimensional position or offset in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// Horizontal coordinate.
    pub x: f32,
    /// Vertical coordinate.
    pub y: f32,
}

impl Point {
    /// The origin, `(0, 0)`.
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    /// Creates a point.
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Euclidean distance to another point.
    #[must_use]
    pub fn distance(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    /// Component-wise minimum.
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self::new(self.x.min(other.x), self.y.min(other.y))
    }

    /// Component-wise maximum.
    #[must_use]
    pub fn max(self, other: Self) -> Self {
        Self::new(self.x.max(other.x), self.y.max(other.y))
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl From<(f32, f32)> for Point {
    fn from((x, y): (f32, f32)) -> Self {
        Self::new(x, y)
    }
}

/// A width and height in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    /// Horizontal extent.
    pub width: f32,
    /// Vertical extent.
    pub height: f32,
}

impl Size {
    /// The zero size.
    pub const ZERO: Self = Self {
        width: 0.0,
        height: 0.0,
    };

    /// Creates a size.
    #[must_use]
    pub const fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }

    /// Component-wise minimum.
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self::new(self.width.min(other.width), self.height.min(other.height))
    }

    /// Component-wise maximum.
    #[must_use]
    pub fn max(self, other: Self) -> Self {
        Self::new(self.width.max(other.width), self.height.max(other.height))
    }

    /// Clamps each component into `[min, max]`.
    #[must_use]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        self.max(min).min(max)
    }

    /// Whether either extent is zero or negative.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.width <= 0.0 || self.height <= 0.0
    }

    /// Width multiplied by height.
    #[must_use]
    pub fn area(self) -> f32 {
        self.width * self.height
    }
}

impl Add for Size {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.width + rhs.width, self.height + rhs.height)
    }
}

impl Sub for Size {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.width - rhs.width, self.height - rhs.height)
    }
}

impl Mul<f32> for Size {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        Self::new(self.width * rhs, self.height * rhs)
    }
}

impl Div<f32> for Size {
    type Output = Self;

    fn div(self, rhs: f32) -> Self::Output {
        Self::new(self.width / rhs, self.height / rhs)
    }
}

/// An axis-aligned rectangle in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Horizontal extent.
    pub width: f32,
    /// Vertical extent.
    pub height: f32,
}

impl Rect {
    /// An empty rectangle at the origin.
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    };

    /// Creates a rectangle from its top-left corner and size.
    #[must_use]
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Creates a rectangle from an origin and size.
    #[must_use]
    pub const fn from_origin_size(origin: Point, size: Size) -> Self {
        Self::new(origin.x, origin.y, size.width, size.height)
    }

    /// The top-left corner.
    #[must_use]
    pub const fn origin(self) -> Point {
        Point::new(self.x, self.y)
    }

    /// The size of the rectangle.
    #[must_use]
    pub const fn size(self) -> Size {
        Size::new(self.width, self.height)
    }

    /// The right edge (`x + width`).
    #[must_use]
    pub fn right(self) -> f32 {
        self.x + self.width
    }

    /// The bottom edge (`y + height`).
    #[must_use]
    pub fn bottom(self) -> f32 {
        self.y + self.height
    }

    /// The center point.
    #[must_use]
    pub fn center(self) -> Point {
        Point::new(self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    /// Whether the rectangle has no area.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.width <= 0.0 || self.height <= 0.0
    }

    /// Whether `point` lies inside the rectangle.
    ///
    /// The left and top edges are inclusive; the right and bottom edges are
    /// exclusive.
    #[must_use]
    pub fn contains(self, point: Point) -> bool {
        point.x >= self.x && point.y >= self.y && point.x < self.right() && point.y < self.bottom()
    }

    /// Whether two rectangles overlap.
    #[must_use]
    pub fn intersects(self, other: Self) -> bool {
        self.intersect(other).is_some()
    }

    /// The overlapping area, if any.
    #[must_use]
    pub fn intersect(self, other: Self) -> Option<Self> {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let right = self.right().min(other.right());
        let bottom = self.bottom().min(other.bottom());
        if right > x && bottom > y {
            Some(Self::new(x, y, right - x, bottom - y))
        } else {
            None
        }
    }

    /// The smallest rectangle containing both inputs.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        let right = self.right().max(other.right());
        let bottom = self.bottom().max(other.bottom());
        Self::new(x, y, right - x, bottom - y)
    }

    /// Shrinks the rectangle by `edges`.
    ///
    /// The resulting width and height never become negative.
    #[must_use]
    pub fn inset(self, edges: Edges) -> Self {
        Self::new(
            self.x + edges.left,
            self.y + edges.top,
            (self.width - edges.horizontal_sum()).max(0.0),
            (self.height - edges.vertical_sum()).max(0.0),
        )
    }

    /// Moves the rectangle by `offset`.
    #[must_use]
    pub fn translate(self, offset: Point) -> Self {
        Self::new(
            self.x + offset.x,
            self.y + offset.y,
            self.width,
            self.height,
        )
    }

    /// Clamps the rectangle to lie inside `bounds` without changing its size
    /// where possible.
    #[must_use]
    pub fn clamp_inside(self, bounds: Self) -> Self {
        let width = self.width.min(bounds.width);
        let height = self.height.min(bounds.height);
        let x = self.x.clamp(bounds.x, bounds.right() - width);
        let y = self.y.clamp(bounds.y, bounds.bottom() - height);
        Self::new(x, y, width, height)
    }
}

impl Add<Point> for Rect {
    type Output = Self;

    fn add(self, rhs: Point) -> Self::Output {
        self.translate(rhs)
    }
}

/// Per-side spacing, used for padding, margins and insets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edges {
    /// Space above.
    pub top: f32,
    /// Space to the right.
    pub right: f32,
    /// Space below.
    pub bottom: f32,
    /// Space to the left.
    pub left: f32,
}

impl Edges {
    /// No spacing.
    pub const ZERO: Self = Self {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };

    /// Creates per-side spacing.
    #[must_use]
    pub const fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    /// The same spacing on every side.
    #[must_use]
    pub const fn all(value: f32) -> Self {
        Self::new(value, value, value, value)
    }

    /// Spacing on the left and right only.
    #[must_use]
    pub const fn horizontal(value: f32) -> Self {
        Self::new(0.0, value, 0.0, value)
    }

    /// Spacing on the top and bottom only.
    #[must_use]
    pub const fn vertical(value: f32) -> Self {
        Self::new(value, 0.0, value, 0.0)
    }

    /// Sum of the left and right spacing.
    #[must_use]
    pub const fn horizontal_sum(self) -> f32 {
        self.left + self.right
    }

    /// Sum of the top and bottom spacing.
    #[must_use]
    pub const fn vertical_sum(self) -> f32 {
        self.top + self.bottom
    }

    /// Whether every side is zero.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.top == 0.0 && self.right == 0.0 && self.bottom == 0.0 && self.left == 0.0
    }
}

/// Minimum and maximum size bounds passed down the layout tree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Constraints {
    /// Smallest allowed size.
    pub min: Size,
    /// Largest allowed size.
    pub max: Size,
}

impl Constraints {
    /// Creates constraints, normalizing so `max` is never smaller than `min`.
    #[must_use]
    pub fn new(min: Size, max: Size) -> Self {
        let max = Size::new(max.width.max(min.width), max.height.max(min.height));
        Self { min, max }
    }

    /// No minimum and the given maximum.
    #[must_use]
    pub fn loose(max: Size) -> Self {
        Self::new(Size::ZERO, max)
    }

    /// Exactly `size`.
    #[must_use]
    pub fn tight(size: Size) -> Self {
        Self::new(size, size)
    }

    /// Unbounded constraints.
    #[must_use]
    pub fn unbounded() -> Self {
        Self::new(Size::ZERO, Size::new(f32::INFINITY, f32::INFINITY))
    }

    /// Clamps `size` into these constraints.
    #[must_use]
    pub fn constrain(self, size: Size) -> Size {
        size.clamp(self.min, self.max)
    }

    /// Shrinks the constraints by `edges`, saturating at zero.
    #[must_use]
    pub fn deflate(self, edges: Edges) -> Self {
        let horizontal = edges.horizontal_sum();
        let vertical = edges.vertical_sum();
        Self::new(
            Size::new(
                (self.min.width - horizontal).max(0.0),
                (self.min.height - vertical).max(0.0),
            ),
            Size::new(
                (self.max.width - horizontal).max(0.0),
                (self.max.height - vertical).max(0.0),
            ),
        )
    }
}

impl Default for Constraints {
    fn default() -> Self {
        Self::unbounded()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_contains_uses_half_open_edges() {
        let rect = Rect::new(0.0, 0.0, 10.0, 10.0);
        assert!(rect.contains(Point::new(0.0, 0.0)));
        assert!(rect.contains(Point::new(9.9, 9.9)));
        assert!(!rect.contains(Point::new(10.0, 5.0)));
        assert!(!rect.contains(Point::new(-0.1, 5.0)));
    }

    #[test]
    fn intersect_and_union() {
        let a = Rect::new(0.0, 0.0, 10.0, 10.0);
        let b = Rect::new(5.0, 5.0, 10.0, 10.0);
        assert_eq!(a.intersect(b), Some(Rect::new(5.0, 5.0, 5.0, 5.0)));
        assert_eq!(a.union(b), Rect::new(0.0, 0.0, 15.0, 15.0));
        assert!(!a.intersects(Rect::new(20.0, 20.0, 1.0, 1.0)));
    }

    #[test]
    fn inset_saturates() {
        let rect = Rect::new(0.0, 0.0, 4.0, 4.0);
        let inset = rect.inset(Edges::all(5.0));
        assert_eq!(inset.width, 0.0);
        assert_eq!(inset.height, 0.0);
        assert_eq!(inset.x, 5.0);
    }

    #[test]
    fn constraints_normalize_and_deflate() {
        let constraints = Constraints::new(Size::new(10.0, 10.0), Size::new(5.0, 5.0));
        assert_eq!(constraints.max, Size::new(10.0, 10.0));
        assert_eq!(
            constraints.constrain(Size::new(1.0, 1.0)),
            Size::new(10.0, 10.0)
        );

        let deflated = Constraints::tight(Size::new(20.0, 20.0)).deflate(Edges::all(2.0));
        assert_eq!(deflated.min, Size::new(16.0, 16.0));
        assert_eq!(deflated.max, Size::new(16.0, 16.0));
    }
}
