//! A CPU pixel surface with straight-alpha source-over compositing.

use rustui_core::color::Color;
use rustui_core::geometry::Rect;

/// An RGBA8 pixel buffer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Surface {
    width: u32,
    height: u32,
    pixels: Vec<[u8; 4]>,
}

impl Surface {
    /// Creates `width` x `height` transparent pixels.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![[0; 4]; width as usize * height as usize],
        }
    }

    /// Resizes the surface, clearing it to `clear`.
    pub fn resize(&mut self, width: u32, height: u32, clear: Color) {
        self.width = width;
        self.height = height;
        self.pixels.clear();
        self.pixels
            .resize(width as usize * height as usize, clear.to_array());
    }

    /// Fills every pixel with `color`, replacing the content.
    pub fn clear(&mut self, color: Color) {
        self.pixels.fill(color.to_array());
    }

    /// Fills `rect` with `color`, replacing the content, clamped to bounds.
    pub fn fill_rect(&mut self, rect: Rect, color: Color) {
        let x0 = rect.x.floor().max(0.0) as u32;
        let y0 = rect.y.floor().max(0.0) as u32;
        let x1 = (rect.right().ceil().max(0.0) as u32).min(self.width);
        let y1 = (rect.bottom().ceil().max(0.0) as u32).min(self.height);
        let color = color.to_array();
        for y in y0..y1 {
            for x in x0..x1 {
                self.pixels[y as usize * self.width as usize + x as usize] = color;
            }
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

    /// Raw RGBA8 rows.
    #[must_use]
    pub fn pixels(&self) -> &[[u8; 4]] {
        &self.pixels
    }

    /// One pixel, or transparent when out of bounds.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Color {
        if x >= self.width || y >= self.height {
            return Color::TRANSPARENT;
        }
        let [r, g, b, a] = self.pixels[y as usize * self.width as usize + x as usize];
        Color::rgba(r, g, b, a)
    }

    /// Composites `color` at `coverage` in `[0, 1]` onto one pixel.
    ///
    /// Uses the source-over operator with straight alpha.
    pub fn blend(&mut self, x: u32, y: u32, color: Color, coverage: f32) {
        if x >= self.width || y >= self.height {
            return;
        }
        let coverage = coverage.clamp(0.0, 1.0);
        let source_alpha = f32::from(color.a) / 255.0 * coverage;
        if source_alpha <= 0.0 {
            return;
        }
        let index = y as usize * self.width as usize + x as usize;
        let destination = &mut self.pixels[index];
        let destination_alpha = f32::from(destination[3]) / 255.0;
        let out_alpha = source_alpha + destination_alpha * (1.0 - source_alpha);
        if out_alpha <= 0.0 {
            *destination = [0; 4];
            return;
        }
        let channel = |source: u8, destination: u8| {
            let source = f32::from(source) / 255.0;
            let destination = f32::from(destination) / 255.0;
            let mixed = (source * source_alpha
                + destination * destination_alpha * (1.0 - source_alpha))
                / out_alpha;
            (mixed * 255.0).round().clamp(0.0, 255.0) as u8
        };
        *destination = [
            channel(color.r, destination[0]),
            channel(color.g, destination[1]),
            channel(color.b, destination[2]),
            (out_alpha * 255.0).round().clamp(0.0, 255.0) as u8,
        ];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaque_fill_replaces() {
        let mut surface = Surface::new(2, 2);
        surface.blend(0, 0, Color::rgb(10, 20, 30), 1.0);
        assert_eq!(surface.pixel(0, 0), Color::rgb(10, 20, 30));
    }

    #[test]
    fn half_alpha_blends_over_background() {
        let mut surface = Surface::new(1, 1);
        surface.blend(0, 0, Color::WHITE, 1.0);
        surface.blend(0, 0, Color::BLACK.with_alpha(128), 1.0);
        let pixel = surface.pixel(0, 0);
        assert_eq!(pixel.a, 255);
        assert!((126..=129).contains(&pixel.r), "got {pixel:?}");
    }

    #[test]
    fn coverage_scales_alpha() {
        let mut surface = Surface::new(1, 1);
        surface.blend(0, 0, Color::WHITE, 0.5);
        let pixel = surface.pixel(0, 0);
        assert!((127..=128).contains(&pixel.a), "got {pixel:?}");
    }

    #[test]
    fn fill_rect_replaces_only_inside() {
        let mut surface = Surface::new(4, 4);
        surface.clear(Color::WHITE);
        surface.fill_rect(Rect::new(1.0, 1.0, 2.0, 2.0), Color::BLACK);
        assert_eq!(surface.pixel(1, 1), Color::BLACK);
        assert_eq!(surface.pixel(2, 2), Color::BLACK);
        assert_eq!(surface.pixel(0, 0), Color::WHITE);
        assert_eq!(surface.pixel(3, 3), Color::WHITE);
        // Clamped to bounds.
        surface.fill_rect(Rect::new(-5.0, -5.0, 100.0, 100.0), Color::rgb(1, 2, 3));
        assert_eq!(surface.pixel(0, 0), Color::rgb(1, 2, 3));
    }

    #[test]
    fn out_of_bounds_is_ignored() {
        let mut surface = Surface::new(1, 1);
        surface.blend(5, 5, Color::WHITE, 1.0);
        assert_eq!(surface.pixel(5, 5), Color::TRANSPARENT);
    }
}
