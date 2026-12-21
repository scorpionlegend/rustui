//! Path flattening and anti-aliased scanline rasterization.
//!
//! Curves are flattened into line segments and filled with the nonzero winding
//! rule. Anti-aliasing uses four sub-scanlines per pixel row with exact
//! horizontal span coverage.

use rustui_core::geometry::{Point, Rect};
use rustui_render::command::{Path, PathVerb};

/// Sub-scanlines per pixel row.
const SUBSAMPLES: usize = 4;

/// Flattens a path into polygons of line segments.
///
/// Each subpath becomes one polygon. `Close` joins the last point back to the
/// first; open subpaths are closed implicitly by the fill rule.
#[must_use]
pub fn flatten(path: &Path) -> Vec<Vec<Point>> {
    let mut polygons = Vec::new();
    let mut current: Vec<Point> = Vec::new();
    let mut cursor = Point::ZERO;
    let mut start = Point::ZERO;

    for verb in &path.verbs {
        match *verb {
            PathVerb::MoveTo(to) => {
                if current.len() > 1 {
                    polygons.push(std::mem::take(&mut current));
                } else {
                    current.clear();
                }
                cursor = to;
                start = to;
                current.push(to);
            }
            PathVerb::LineTo(to) => {
                current.push(to);
                cursor = to;
            }
            PathVerb::QuadTo { ctrl, to } => {
                flatten_quad(cursor, ctrl, to, &mut current);
                cursor = to;
            }
            PathVerb::CubicTo { c1, c2, to } => {
                flatten_cubic(cursor, c1, c2, to, &mut current);
                cursor = to;
            }
            PathVerb::Close => {
                if current.len() > 1 {
                    current.push(start);
                    polygons.push(std::mem::take(&mut current));
                } else {
                    current.clear();
                }
                cursor = start;
            }
        }
    }
    if current.len() > 1 {
        polygons.push(current);
    }
    polygons
}

fn flatten_quad(from: Point, ctrl: Point, to: Point, out: &mut Vec<Point>) {
    let length = distance(from, ctrl) + distance(ctrl, to);
    let steps = (length / 2.0).ceil().clamp(4.0, 64.0) as usize;
    for step in 1..=steps {
        let t = step as f32 / steps as f32;
        let inverse = 1.0 - t;
        let x = inverse * inverse * from.x + 2.0 * inverse * t * ctrl.x + t * t * to.x;
        let y = inverse * inverse * from.y + 2.0 * inverse * t * ctrl.y + t * t * to.y;
        out.push(Point::new(x, y));
    }
}

fn flatten_cubic(from: Point, c1: Point, c2: Point, to: Point, out: &mut Vec<Point>) {
    let length = distance(from, c1) + distance(c1, c2) + distance(c2, to);
    let steps = (length / 2.0).ceil().clamp(4.0, 64.0) as usize;
    for step in 1..=steps {
        let t = step as f32 / steps as f32;
        let inverse = 1.0 - t;
        let i2 = inverse * inverse;
        let i3 = i2 * inverse;
        let t2 = t * t;
        let t3 = t2 * t;
        let x = i3 * from.x + 3.0 * i2 * t * c1.x + 3.0 * inverse * t2 * c2.x + t3 * to.x;
        let y = i3 * from.y + 3.0 * i2 * t * c1.y + 3.0 * inverse * t2 * c2.y + t3 * to.y;
        out.push(Point::new(x, y));
    }
}

fn distance(a: Point, b: Point) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

/// The four corners of `rect` as a polygon.
#[must_use]
pub fn rect_polygon(rect: Rect) -> Vec<Point> {
    vec![
        rect.origin(),
        Point::new(rect.right(), rect.y),
        Point::new(rect.right(), rect.bottom()),
        Point::new(rect.x, rect.bottom()),
    ]
}

/// A coverage mask over a bounded region of the surface.
pub struct CoverageMask {
    origin_x: i32,
    origin_y: i32,
    width: u32,
    height: u32,
    data: Vec<f32>,
}

impl CoverageMask {
    /// The covered region in surface pixels.
    #[must_use]
    pub fn bounds(&self) -> Rect {
        Rect::new(
            self.origin_x as f32,
            self.origin_y as f32,
            self.width as f32,
            self.height as f32,
        )
    }

    /// Coverage at a pixel position, in `[0, 1]`.
    #[must_use]
    pub fn at(&self, x: i32, y: i32) -> f32 {
        let local_x = x - self.origin_x;
        let local_y = y - self.origin_y;
        if local_x < 0
            || local_y < 0
            || local_x >= self.width as i32
            || local_y >= self.height as i32
        {
            return 0.0;
        }
        self.data[local_y as usize * self.width as usize + local_x as usize]
    }

    /// Calls `visit(x, y, coverage)` for every pixel with nonzero coverage.
    pub fn for_each(&self, mut visit: impl FnMut(i32, i32, f32)) {
        for row in 0..self.height {
            for column in 0..self.width {
                let coverage = self.data[(row * self.width + column) as usize];
                if coverage > 0.0 {
                    visit(
                        self.origin_x + column as i32,
                        self.origin_y + row as i32,
                        coverage,
                    );
                }
            }
        }
    }
}

/// Rasterizes polygons into a coverage mask clipped to `clip`.
///
/// Returns `None` when the polygons are empty or entirely outside the clip.
#[must_use]
pub fn rasterize(polygons: &[Vec<Point>], clip: Rect) -> Option<CoverageMask> {
    if polygons.is_empty() || clip.is_empty() {
        return None;
    }
    let mut min = Point::new(f32::INFINITY, f32::INFINITY);
    let mut max = Point::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
    for polygon in polygons {
        for point in polygon {
            if !point.x.is_finite() || !point.y.is_finite() {
                return None;
            }
            min.x = min.x.min(point.x);
            min.y = min.y.min(point.y);
            max.x = max.x.max(point.x);
            max.y = max.y.max(point.y);
        }
    }

    let x0 = (min.x.floor() as i32).max(clip.x.floor() as i32);
    let y0 = (min.y.floor() as i32).max(clip.y.floor() as i32);
    let x1 = (max.x.ceil() as i32).min(clip.right().ceil() as i32);
    let y1 = (max.y.ceil() as i32).min(clip.bottom().ceil() as i32);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }

    let width = (x1 - x0) as u32;
    let height = (y1 - y0) as u32;
    let mut data = vec![0.0_f32; width as usize * height as usize];

    let mut crossings: Vec<(f32, i32)> = Vec::new();
    for row in 0..height {
        let base = row as usize * width as usize;
        for sub in 0..SUBSAMPLES {
            let sample_y = (y0 + row as i32) as f32 + (sub as f32 + 0.5) / SUBSAMPLES as f32;

            crossings.clear();
            for polygon in polygons {
                if polygon.len() < 2 {
                    continue;
                }
                let n = polygon.len();
                for i in 0..n {
                    let a = polygon[i];
                    let b = polygon[(i + 1) % n];
                    let (top, bottom) = if a.y <= b.y { (a, b) } else { (b, a) };
                    if sample_y >= top.y && sample_y < bottom.y && bottom.y > top.y {
                        let t = (sample_y - top.y) / (bottom.y - top.y);
                        let x = top.x + t * (bottom.x - top.x);
                        crossings.push((x, if b.y > a.y { 1 } else { -1 }));
                    }
                }
            }
            if crossings.is_empty() {
                continue;
            }
            crossings.sort_by(|left, right| left.0.total_cmp(&right.0));

            let mut winding = 0;
            let mut span_start = 0.0;
            for (x, direction) in &crossings {
                if winding != 0 && *x > span_start {
                    accumulate_span(&mut data[base..base + width as usize], x0, span_start, *x, sub);
                }
                winding += direction;
                span_start = *x;
            }
        }
    }

    Some(CoverageMask {
        origin_x: x0,
        origin_y: y0,
        width,
        height,
        data,
    })
}

fn accumulate_span(row: &mut [f32], origin_x: i32, start: f32, end: f32, _sub: usize) {
    let weight = 1.0 / SUBSAMPLES as f32;
    let start = (start - origin_x as f32).max(0.0);
    let end = (end - origin_x as f32).min(row.len() as f32);
    if start >= end {
        return;
    }
    let first = start.floor() as usize;
    let last = (end.ceil() as usize).min(row.len());
    for (index, cell) in row.iter_mut().enumerate().skip(first).take(last.saturating_sub(first)) {
        let left = (index as f32).max(start);
        let right = ((index + 1) as f32).min(end);
        if right > left {
            *cell += (right - left) * weight;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flattens_rounded_rect() {
        let path = Path::rounded_rect(Rect::new(0.0, 0.0, 20.0, 20.0), 5.0);
        let polygons = flatten(&path);
        assert_eq!(polygons.len(), 1);
        assert!(polygons[0].len() > 8, "curves are subdivided");
    }

    #[test]
    fn full_coverage_inside_a_rect() {
        let polygons = [rect_polygon(Rect::new(2.0, 2.0, 4.0, 4.0))];
        let clip = Rect::new(0.0, 0.0, 10.0, 10.0);
        let mask = rasterize(&polygons, clip).expect("mask");
        assert_eq!(mask.at(3, 3), 1.0);
        assert_eq!(mask.at(1, 3), 0.0);
        assert_eq!(mask.at(6, 3), 0.0);
    }

    #[test]
    fn fractional_edges_get_partial_coverage() {
        let polygons = [rect_polygon(Rect::new(2.5, 2.0, 2.0, 2.0))];
        let clip = Rect::new(0.0, 0.0, 10.0, 10.0);
        let mask = rasterize(&polygons, clip).expect("mask");
        assert!((mask.at(2, 2) - 0.5).abs() < 0.01);
        assert_eq!(mask.at(3, 2), 1.0);
        assert_eq!(mask.at(5, 2), 0.0);
    }

    #[test]
    fn clip_bounds_the_mask() {
        let polygons = [rect_polygon(Rect::new(0.0, 0.0, 100.0, 100.0))];
        let clip = Rect::new(5.0, 5.0, 3.0, 3.0);
        let mask = rasterize(&polygons, clip).expect("mask");
        assert_eq!(mask.bounds(), Rect::new(5.0, 5.0, 3.0, 3.0));
        assert_eq!(mask.at(4, 5), 0.0);
        assert_eq!(mask.at(5, 5), 1.0);
    }

    #[test]
    fn winding_cancels_overlapping_hole() {
        // An outer square plus an inner square wound the opposite way leaves
        // a hole with the nonzero rule.
        let outer = rect_polygon(Rect::new(0.0, 0.0, 10.0, 10.0));
        let inner = {
            let mut points = rect_polygon(Rect::new(4.0, 4.0, 2.0, 2.0));
            points.reverse();
            points
        };
        let clip = Rect::new(0.0, 0.0, 20.0, 20.0);
        let mask = rasterize(&[outer, inner], clip).expect("mask");
        assert_eq!(mask.at(1, 1), 1.0);
        assert_eq!(mask.at(5, 5), 0.0, "the reversed inner square is a hole");
    }
}
