//! Unit conversion between OpenWrite and RustUI.
//!
//! OpenWrite measures in typographic points (1/72 inch); RustUI uses logical
//! pixels (DIPs, 1/96 inch at the baseline). [`UnitScale`] is the single
//! conversion factor so geometry, carets and hit testing cannot drift apart.
//!
//! ```
//! use rustui_openwrite::UnitScale;
//!
//! let units = UnitScale::default();
//! assert_eq!(units.points_to_dips(72.0), 96.0);
//! assert_eq!(units.dips_to_points(96.0), 72.0);
//! ```

use crate::rustui::core::geometry::{Point, Rect};

/// Logical pixels per typographic point at the 96 DPI baseline (96 / 72).
pub const DIPS_PER_POINT: f32 = 4.0 / 3.0;

/// Converts between OpenWrite points and RustUI logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitScale {
    /// Logical pixels per typographic point.
    pub points_to_logical: f32,
}

impl Default for UnitScale {
    fn default() -> Self {
        Self {
            points_to_logical: DIPS_PER_POINT,
        }
    }
}

impl UnitScale {
    /// The 96 DPI default: one point is 4/3 logical pixels.
    pub const POINTS_TO_DIPS: Self = Self {
        points_to_logical: DIPS_PER_POINT,
    };

    /// A custom factor.
    #[must_use]
    pub const fn new(points_to_logical: f32) -> Self {
        Self { points_to_logical }
    }

    /// One logical pixel per point.
    ///
    /// Reproduces applications that passed typographic points straight through
    /// as logical units.
    #[must_use]
    pub const fn one_to_one() -> Self {
        Self {
            points_to_logical: 1.0,
        }
    }

    /// Converts a length in points to logical pixels.
    #[must_use]
    pub fn points_to_dips(self, points: f32) -> f32 {
        points * self.points_to_logical
    }

    /// Converts a length in logical pixels to points.
    #[must_use]
    pub fn dips_to_points(self, dips: f32) -> f32 {
        dips / self.points_to_logical
    }

    /// Converts an offset in points to logical pixels.
    #[must_use]
    pub fn offset_to_dips(self, offset: Point) -> Point {
        Point::new(
            self.points_to_dips(offset.x),
            self.points_to_dips(offset.y),
        )
    }

    /// Converts an OpenWrite rectangle to logical pixels.
    #[must_use]
    pub fn rect_to_dips(self, rect: openwrite::Rect) -> Rect {
        Rect::new(
            self.points_to_dips(rect.x),
            self.points_to_dips(rect.y),
            self.points_to_dips(rect.width),
            self.points_to_dips(rect.height),
        )
    }

    /// Converts a RustUI rectangle to OpenWrite points.
    #[must_use]
    pub fn rect_to_points(self, rect: Rect) -> openwrite::Rect {
        openwrite::Rect {
            x: self.dips_to_points(rect.x),
            y: self.dips_to_points(rect.y),
            width: self.dips_to_points(rect.width),
            height: self.dips_to_points(rect.height),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_the_96_dpi_ratio() {
        let units = UnitScale::default();
        assert_eq!(units.points_to_logical, 4.0 / 3.0);
        assert_eq!(units.points_to_dips(12.0), 16.0);
    }

    #[test]
    fn conversions_round_trip() {
        for factor in [1.0, 4.0 / 3.0, 2.0] {
            let units = UnitScale::new(factor);
            for value in [0.0, 1.0, 12.5, 300.0] {
                let dips = units.points_to_dips(value);
                assert!((units.dips_to_points(dips) - value).abs() < 0.001);
            }
        }
    }

    #[test]
    fn one_to_one_reproduces_points_as_pixels() {
        let units = UnitScale::one_to_one();
        assert_eq!(units.points_to_dips(14.0), 14.0);
        assert_eq!(units.dips_to_points(14.0), 14.0);
    }

    #[test]
    fn rectangles_convert_both_ways() {
        let units = UnitScale::default();
        let points = openwrite::Rect {
            x: 3.0,
            y: 6.0,
            width: 9.0,
            height: 12.0,
        };
        let dips = units.rect_to_dips(points);
        assert_eq!(dips, Rect::new(4.0, 8.0, 12.0, 16.0));
        let back = units.rect_to_points(dips);
        assert!((back.x - points.x).abs() < 0.001);
        assert!((back.height - points.height).abs() < 0.001);
    }

    #[test]
    fn offsets_convert() {
        let units = UnitScale::default();
        assert_eq!(
            units.offset_to_dips(Point::new(3.0, 6.0)),
            Point::new(4.0, 8.0)
        );
    }
}
