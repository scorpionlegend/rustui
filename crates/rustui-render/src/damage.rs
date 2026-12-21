//! Regions of the window that need repainting.
//!
//! A [`DamageRegion`] collects rectangles reported by widgets, coalescing
//! overlapping ones. Backends can use it to repaint only the affected pixels
//! instead of the whole window, for example when a text caret blinks.
//!
//! ```
//! use rustui_core::geometry::Rect;
//! use rustui_render::damage::DamageRegion;
//!
//! let mut damage = DamageRegion::new();
//! damage.add(Rect::new(0.0, 0.0, 10.0, 10.0));
//! damage.add(Rect::new(5.0, 5.0, 10.0, 10.0));
//! assert_eq!(damage.len(), 1, "overlapping rects coalesce");
//! assert_eq!(damage.bounds(), Some(Rect::new(0.0, 0.0, 15.0, 15.0)));
//! ```

use rustui_core::geometry::Rect;

/// A set of rectangles that need repainting.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DamageRegion {
    rects: Vec<Rect>,
}

impl DamageRegion {
    /// An empty region.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `rect`, merging it with any overlapping rectangles.
    ///
    /// Empty rectangles are ignored.
    pub fn add(&mut self, rect: Rect) {
        if rect.is_empty() {
            return;
        }
        let mut merged = rect;
        let mut index = 0;
        while index < self.rects.len() {
            if self.rects[index].intersects(merged) {
                merged = merged.union(self.rects.remove(index));
            } else {
                index += 1;
            }
        }
        self.rects.push(merged);
    }

    /// Adds every rectangle from `other`.
    pub fn union(&mut self, other: &Self) {
        for rect in &other.rects {
            self.add(*rect);
        }
    }

    /// The non-overlapping rectangles in the region.
    #[must_use]
    pub fn rects(&self) -> &[Rect] {
        &self.rects
    }

    /// Number of rectangles.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rects.len()
    }

    /// Whether nothing needs repainting.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rects.is_empty()
    }

    /// Removes every rectangle.
    pub fn clear(&mut self) {
        self.rects.clear();
    }

    /// The bounding rectangle of the whole region.
    #[must_use]
    pub fn bounds(&self) -> Option<Rect> {
        let mut rects = self.rects.iter();
        let first = *rects.next()?;
        Some(rects.fold(first, |bounds, rect| bounds.union(*rect)))
    }

    /// Whether `point` lies inside any damaged rectangle.
    #[must_use]
    pub fn contains(&self, point: rustui_core::geometry::Point) -> bool {
        self.rects.iter().any(|rect| rect.contains(point))
    }
}

impl FromIterator<Rect> for DamageRegion {
    fn from_iter<T: IntoIterator<Item = Rect>>(iter: T) -> Self {
        let mut region = Self::new();
        for rect in iter {
            region.add(rect);
        }
        region
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustui_core::geometry::Point;

    #[test]
    fn empty_region_is_ignored() {
        let mut damage = DamageRegion::new();
        damage.add(Rect::ZERO);
        assert!(damage.is_empty());
        assert_eq!(damage.bounds(), None);
    }

    #[test]
    fn overlapping_rects_coalesce() {
        let mut damage = DamageRegion::new();
        damage.add(Rect::new(0.0, 0.0, 10.0, 10.0));
        damage.add(Rect::new(5.0, 5.0, 10.0, 10.0));
        assert_eq!(damage.len(), 1);
        assert_eq!(damage.rects()[0], Rect::new(0.0, 0.0, 15.0, 15.0));
    }

    #[test]
    fn disjoint_rects_stay_separate() {
        let mut damage = DamageRegion::new();
        damage.add(Rect::new(0.0, 0.0, 4.0, 4.0));
        damage.add(Rect::new(10.0, 0.0, 4.0, 4.0));
        assert_eq!(damage.len(), 2);
        assert_eq!(damage.bounds(), Some(Rect::new(0.0, 0.0, 14.0, 4.0)));
        assert!(damage.contains(Point::new(11.0, 1.0)));
        assert!(!damage.contains(Point::new(7.0, 1.0)));
    }

    #[test]
    fn union_merges_regions() {
        let mut left = DamageRegion::new();
        left.add(Rect::new(0.0, 0.0, 4.0, 4.0));
        let mut right = DamageRegion::new();
        right.add(Rect::new(2.0, 2.0, 4.0, 4.0));
        left.union(&right);
        assert_eq!(left.len(), 1);
        assert_eq!(left.rects()[0], Rect::new(0.0, 0.0, 6.0, 6.0));
    }

    #[test]
    fn collects_from_an_iterator() {
        let damage: DamageRegion = [
            Rect::new(0.0, 0.0, 2.0, 2.0),
            Rect::new(1.0, 1.0, 2.0, 2.0),
        ]
        .into_iter()
        .collect();
        assert_eq!(damage.len(), 1);
    }
}
