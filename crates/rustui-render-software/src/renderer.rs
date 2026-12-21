//! A [`Renderer`] that rasterizes scenes into a [`Surface`].
//!
//! The renderer maintains a clip stack (intersected rectangles) and a layer
//! stack. Commands inside a layer draw into an offscreen surface that is
//! composited back when the layer pops, honoring the layer's opacity and
//! affine transform.
//!
//! ```
//! use rustui_core::geometry::{Rect, Size};
//! use rustui_render::command::LayerId;
//! use rustui_render::painter::{Layer, Painter};
//! use rustui_render::renderer::{RenderTarget, Renderer};
//! use rustui_render::scene::Scene;
//! use rustui_render_software::SoftwareRenderer;
//!
//! let mut scene = Scene::new();
//! scene.push_clip(Rect::new(0.0, 0.0, 4.0, 4.0));
//! scene.fill_rect(Rect::new(0.0, 0.0, 8.0, 8.0), rustui_core::color::Color::WHITE);
//! scene.pop_clip();
//! scene.push_layer(Layer::new(LayerId::from_raw(0)).with_opacity(0.5));
//! scene.fill_rect(Rect::new(0.0, 0.0, 8.0, 8.0), rustui_core::color::Color::BLACK);
//! scene.pop_layer();
//!
//! let mut renderer = SoftwareRenderer::new();
//! renderer.render(&scene, &RenderTarget::new(Size::new(8.0, 8.0), 1.0)).unwrap();
//! // The clipped white square is half-covered by the 50% black layer.
//! assert!((126..=129).contains(&renderer.surface().pixel(2, 2).r));
//! // Outside the clip the layer is 50% black over transparent.
//! assert!((126..=129).contains(&renderer.surface().pixel(6, 6).a));
//! ```

use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::Arc;

use rustui_core::color::Color;
use rustui_core::geometry::{Point, Rect};
use rustui_render::command::{FontId, GlyphRun, ImageFit, ImageId, Path};
use rustui_render::painter::Layer;
use rustui_render::renderer::{RenderTarget, Renderer, ResourceProvider};
use rustui_render::scene::{PaintCommand, Scene};

use crate::glyphs::{HEIGHT, WIDTH, glyph_rows};
use crate::raster::{flatten, rasterize, rect_polygon};
use crate::surface::Surface;

/// Rasterizes scenes into an RGBA surface with clip and layer stacks.
pub struct SoftwareRenderer {
    surface: Surface,
    scale: f32,
    clips: Vec<Rect>,
    layers: Vec<LayerSurface>,
    resources: Option<Box<dyn ResourceProvider>>,
    /// Font bytes resolved from `resources`, cached by ID.
    fonts: HashMap<FontId, (Arc<[u8]>, u32)>,
    /// Physical rectangle currently being repainted, when rendering partial
    /// damage.
    damage: Option<Rect>,
}

struct LayerSurface {
    surface: Surface,
    layer: Layer,
    clip_depth: usize,
}

impl Default for SoftwareRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl SoftwareRenderer {
    /// A renderer with an empty surface.
    #[must_use]
    pub fn new() -> Self {
        Self {
            surface: Surface::new(0, 0),
            scale: 1.0,
            clips: Vec::new(),
            layers: Vec::new(),
            resources: None,
            fonts: HashMap::new(),
            damage: None,
        }
    }

    /// Supplies font and image resources for text and image commands.
    #[must_use]
    pub fn with_resources(mut self, resources: Box<dyn ResourceProvider>) -> Self {
        self.resources = Some(resources);
        self
    }

    /// The rendered pixels.
    #[must_use]
    pub fn surface(&self) -> &Surface {
        &self.surface
    }

    /// Current logical-to-physical scale factor.
    #[must_use]
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Number of active clip rectangles.
    #[must_use]
    pub fn clip_depth(&self) -> usize {
        self.clips.len()
    }

    /// Number of active layers.
    #[must_use]
    pub fn layer_depth(&self) -> usize {
        self.layers.len()
    }

    fn target_dimensions(&self) -> (u32, u32) {
        match self.layers.last() {
            Some(layer) => (layer.surface.width(), layer.surface.height()),
            None => (self.surface.width(), self.surface.height()),
        }
    }

    fn target_mut(&mut self) -> &mut Surface {
        match self.layers.last_mut() {
            Some(layer) => &mut layer.surface,
            None => &mut self.surface,
        }
    }

    /// The effective clip in physical pixels.
    fn effective_clip(&self) -> Option<Rect> {
        let (width, height) = self.target_dimensions();
        let mut clip = Rect::new(0.0, 0.0, width as f32, height as f32);
        for rect in &self.clips {
            clip = clip.intersect(*rect)?;
        }
        if let Some(damage) = self.damage {
            clip = clip.intersect(damage)?;
        }
        if clip.is_empty() { None } else { Some(clip) }
    }

    /// Whether a physical pixel lies in the damage rectangle, if any.
    fn in_damage(&self, x: u32, y: u32) -> bool {
        self.damage.is_none_or(|damage| {
            damage.contains(Point::new(x as f32 + 0.5, y as f32 + 0.5))
        })
    }

    fn physical(&self, rect: Rect) -> Rect {
        Rect::new(
            rect.x * self.scale,
            rect.y * self.scale,
            rect.width * self.scale,
            rect.height * self.scale,
        )
    }

    fn fill_polygons(&mut self, polygons: &[Vec<Point>], color: Color) {
        if color.a == 0 {
            return;
        }
        let Some(clip) = self.effective_clip() else {
            return;
        };
        let Some(mask) = rasterize(polygons, clip) else {
            return;
        };
        let target = self.target_mut();
        mask.for_each(|x, y, coverage| {
            if x >= 0 && y >= 0 {
                target.blend(x as u32, y as u32, color, coverage);
            }
        });
    }

    fn fill_rect(&mut self, rect: Rect, color: Color) {
        let rect = self.physical(rect);
        if rect.is_empty() {
            return;
        }
        self.fill_polygons(&[rect_polygon(rect)], color);
    }

    fn stroke_rect(&mut self, rect: Rect, width: f32, color: Color) {
        let rect = self.physical(rect);
        let width = width * self.scale;
        if rect.is_empty() || width <= 0.0 {
            return;
        }
        let half = width / 2.0;
        let edges = [
            Rect::new(rect.x - half, rect.y - half, rect.width + width, width),
            Rect::new(
                rect.x - half,
                rect.bottom() - half,
                rect.width + width,
                width,
            ),
            Rect::new(
                rect.x - half,
                rect.y + half,
                width,
                (rect.height - width).max(0.0),
            ),
            Rect::new(
                rect.right() - half,
                rect.y + half,
                width,
                (rect.height - width).max(0.0),
            ),
        ];
        let polygons: Vec<Vec<Point>> = edges
            .into_iter()
            .filter(|edge| !edge.is_empty())
            .map(rect_polygon)
            .collect();
        self.fill_polygons(&polygons, color);
    }

    fn fill_path(&mut self, path: &Path, color: Color) {
        let polygons = self.scaled_polygons(path);
        self.fill_polygons(&polygons, color);
    }

    fn stroke_path(&mut self, path: &Path, width: f32, color: Color) {
        let width = width * self.scale;
        if width <= 0.0 {
            return;
        }
        let half = width / 2.0;
        let mut polygons = Vec::new();
        for polygon in self.scaled_polygons(path) {
            for edge in polygon.windows(2) {
                let (a, b) = (edge[0], edge[1]);
                let dx = b.x - a.x;
                let dy = b.y - a.y;
                let length = (dx * dx + dy * dy).sqrt();
                if length <= f32::EPSILON {
                    continue;
                }
                let nx = -dy / length * half;
                let ny = dx / length * half;
                polygons.push(vec![
                    Point::new(a.x + nx, a.y + ny),
                    Point::new(b.x + nx, b.y + ny),
                    Point::new(b.x - nx, b.y - ny),
                    Point::new(a.x - nx, a.y - ny),
                ]);
            }
        }
        self.fill_polygons(&polygons, color);
    }

    fn scaled_polygons(&self, path: &Path) -> Vec<Vec<Point>> {
        flatten(path)
            .into_iter()
            .map(|polygon| {
                polygon
                    .into_iter()
                    .map(|point| Point::new(point.x * self.scale, point.y * self.scale))
                    .collect()
            })
            .collect()
    }

    fn draw_text(&mut self, origin: Point, run: &GlyphRun) {
        if run.color.a == 0 || run.glyphs.is_empty() {
            return;
        }
        if let Some((data, index)) = self.font_resource(run.font) {
            self.draw_outline_text(origin, run, &data, index);
        } else {
            // Without font bytes the built-in bitmap font stands in, so
            // headless tests still show text.
            self.draw_bitmap_text(origin, run);
        }
    }

    /// Font bytes registered for `id`, from the resources or the cache.
    fn font_resource(&mut self, id: FontId) -> Option<(Arc<[u8]>, u32)> {
        if let Some(entry) = self.fonts.get(&id) {
            return Some(entry.clone());
        }
        let (bytes, index) = {
            let resources = self.resources.as_ref()?;
            let bytes = Arc::<[u8]>::from(resources.font(id)?);
            (bytes, resources.font_index(id))
        };
        self.fonts.insert(id, (bytes.clone(), index));
        Some((bytes, index))
    }

    /// Draws glyph IDs as real outlines from registered font bytes.
    fn draw_outline_text(&mut self, origin: Point, run: &GlyphRun, data: &[u8], index: u32) {
        let Ok(face) = ttf_parser::Face::parse(data, index) else {
            self.draw_bitmap_text(origin, run);
            return;
        };
        let upem = f32::from(face.units_per_em()).max(1.0);
        let glyph_scale = run.size / upem * self.scale;
        for glyph in &run.glyphs {
            let mut outline = ScaledOutline {
                path: Path::new(),
                origin_x: (origin.x + glyph.x) * self.scale,
                origin_y: (origin.y + glyph.y) * self.scale,
                scale: glyph_scale,
            };
            if face
                .outline_glyph(ttf_parser::GlyphId(glyph.glyph_id as u16), &mut outline)
                .is_none()
            {
                continue;
            }
            let polygons = flatten(&outline.path);
            self.fill_polygons(&polygons, run.color);
        }
    }

    fn draw_bitmap_text(&mut self, origin: Point, run: &GlyphRun) {
        let cell = run.size / HEIGHT as f32;
        if cell <= 0.0 {
            return;
        }
        let top = run.size;
        for glyph in &run.glyphs {
            let character = char::from_u32(glyph.glyph_id).unwrap_or('\u{FFFD}');
            let rows = glyph_rows(character).unwrap_or(tofu());
            for (row, bits) in rows.iter().enumerate() {
                for column in 0..WIDTH {
                    if bits & (1 << (WIDTH - 1 - column)) == 0 {
                        continue;
                    }
                    let rect = Rect::new(
                        origin.x + glyph.x + column as f32 * cell,
                        origin.y + glyph.y - top + row as f32 * cell,
                        cell,
                        cell,
                    );
                    self.fill_rect(rect, run.color);
                }
            }
        }
    }

    fn draw_image(&mut self, rect: Rect, image: ImageId, fit: ImageFit, opacity: f32) {
        let opacity = opacity.clamp(0.0, 1.0);
        let Some(resources) = &self.resources else {
            return;
        };
        let Some(data) = resources.image(image) else {
            return;
        };
        if data.width == 0 || data.height == 0 || opacity <= 0.0 {
            return;
        }
        let destination = self.physical(rect);
        if destination.is_empty() {
            return;
        }
        let Some(clip) = self.effective_clip() else {
            return;
        };
        let Some(clipped) = destination.intersect(clip) else {
            return;
        };

        let source_width = data.width as f32;
        let source_height = data.height as f32;
        let (scale_x, scale_y, offset_x, offset_y) =
            fit_transform(fit, destination, source_width, source_height);

        // Collect first so the resource borrow ends before drawing.
        let mut pixels = Vec::new();
        let x0 = clipped.x.floor() as i32;
        let y0 = clipped.y.floor() as i32;
        let x1 = clipped.right().ceil() as i32;
        let y1 = clipped.bottom().ceil() as i32;
        for y in y0..y1 {
            for x in x0..x1 {
                let source_x = (x as f32 + 0.5 - destination.x - offset_x) / scale_x;
                let source_y = (y as f32 + 0.5 - destination.y - offset_y) / scale_y;
                if source_x < 0.0 || source_y < 0.0 || source_x >= source_width || source_y >= source_height
                {
                    continue;
                }
                let sx = source_x as usize;
                let sy = source_y as usize;
                let index = (sy * data.width as usize + sx) * 4;
                let color = Color::rgba(
                    data.rgba[index],
                    data.rgba[index + 1],
                    data.rgba[index + 2],
                    data.rgba[index + 3],
                );
                if color.a > 0 && self.in_damage(x as u32, y as u32) {
                    pixels.push((x, y, color));
                }
            }
        }
        let target = self.target_mut();
        for (x, y, color) in pixels {
            if x >= 0 && y >= 0 {
                target.blend(x as u32, y as u32, color, opacity);
            }
        }
    }

    fn push_clip(&mut self, rect: Rect) {
        self.clips.push(self.physical(rect));
    }

    fn pop_clip(&mut self) {
        self.clips.pop();
    }

    fn push_layer(&mut self, layer: Layer) {
        let (width, height) = self.target_dimensions();
        self.layers.push(LayerSurface {
            surface: Surface::new(width, height),
            layer,
            clip_depth: self.clips.len(),
        });
    }

    fn pop_layer(&mut self) {
        let Some(layer) = self.layers.pop() else {
            return;
        };
        self.clips.truncate(layer.clip_depth);
        let opacity = layer.layer.opacity.clamp(0.0, 1.0);
        if opacity <= 0.0 {
            return;
        }
        let (width, height) = self.target_dimensions();
        let transform = layer.layer.transform;
        let identity = transform == rustui_render::command::Transform::IDENTITY;
        let determinant = transform.m11 * transform.m22 - transform.m12 * transform.m21;

        let mut pixels = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let (source_x, source_y) = if identity {
                    (x as f32 + 0.5, y as f32 + 0.5)
                } else {
                    if determinant.abs() < f32::EPSILON {
                        continue;
                    }
                    let dx = x as f32 + 0.5 - transform.dx;
                    let dy = y as f32 + 0.5 - transform.dy;
                    (
                        (transform.m22 * dx - transform.m21 * dy) / determinant,
                        (-transform.m12 * dx + transform.m11 * dy) / determinant,
                    )
                };
                if source_x < 0.0 || source_y < 0.0 {
                    continue;
                }
                let sx = source_x as u32;
                let sy = source_y as u32;
                if sx >= layer.surface.width() || sy >= layer.surface.height() {
                    continue;
                }
                let color = layer.surface.pixel(sx, sy);
                if color.a > 0 && self.in_damage(x, y) {
                    pixels.push((x, y, color));
                }
            }
        }

        let target = self.target_mut();
        for (x, y, color) in pixels {
            target.blend(x, y, color, opacity);
        }
    }

    fn apply(&mut self, command: &PaintCommand) {
        match command {
            PaintCommand::FillRect { rect, color } => self.fill_rect(*rect, *color),
            PaintCommand::StrokeRect { rect, width, color } => {
                self.stroke_rect(*rect, *width, *color);
            }
            PaintCommand::FillPath { path, color } => self.fill_path(path, *color),
            PaintCommand::StrokePath { path, width, color } => {
                self.stroke_path(path, *width, *color);
            }
            PaintCommand::DrawText { origin, run } => self.draw_text(*origin, run),
            PaintCommand::DrawImage {
                rect,
                image,
                fit,
                opacity,
            } => self.draw_image(*rect, *image, *fit, *opacity),
            PaintCommand::PushClip { rect } => self.push_clip(*rect),
            PaintCommand::PopClip => self.pop_clip(),
            PaintCommand::PushLayer { layer } => self.push_layer(*layer),
            PaintCommand::PopLayer => self.pop_layer(),
            _ => {}
        }
    }
}

impl SoftwareRenderer {
    /// Renders `scene`, repainting only `damage`.
    ///
    /// Pixels outside the damaged region keep their previous content, so a
    /// backend can present only the changed area (for example a blinking
    /// caret). When the target size changed the whole frame is repainted,
    /// because the old content no longer exists.
    ///
    /// ```
    /// use rustui_core::color::Color;
    /// use rustui_core::geometry::{Rect, Size};
    /// use rustui_render::damage::DamageRegion;
    /// use rustui_render::painter::Painter;
    /// use rustui_render::renderer::{RenderTarget, Renderer};
    /// use rustui_render::scene::Scene;
    /// use rustui_render_software::SoftwareRenderer;
    ///
    /// let target = RenderTarget::new(Size::new(8.0, 8.0), 1.0);
    /// let mut renderer = SoftwareRenderer::new();
    /// let mut full = Scene::new();
    /// full.fill_rect(Rect::new(0.0, 0.0, 8.0, 8.0), Color::WHITE);
    /// renderer.render(&full, &target).unwrap();
    ///
    /// let mut partial = Scene::new();
    /// partial.fill_rect(Rect::new(0.0, 0.0, 8.0, 8.0), Color::BLACK);
    /// let mut damage = DamageRegion::new();
    /// damage.add(Rect::new(2.0, 2.0, 2.0, 2.0));
    /// renderer.render_damaged(&partial, &target, &damage).unwrap();
    ///
    /// assert_eq!(renderer.surface().pixel(0, 0), Color::WHITE, "outside is untouched");
    /// assert_eq!(renderer.surface().pixel(3, 3), Color::BLACK, "inside is repainted");
    /// ```
    pub fn render_damaged(
        &mut self,
        scene: &Scene,
        target: &RenderTarget,
        damage: &rustui_render::damage::DamageRegion,
    ) -> Result<(), Infallible> {
        let resized = self.prepare(target);
        if resized {
            return self.render(scene, target);
        }
        if damage.is_empty() {
            return Ok(());
        }
        let bounds = Rect::new(
            0.0,
            0.0,
            self.surface.width() as f32,
            self.surface.height() as f32,
        );
        let rects: Vec<Rect> = damage
            .rects()
            .iter()
            .filter_map(|rect| self.physical(*rect).intersect(bounds))
            .collect();
        for rect in &rects {
            self.surface.fill_rect(*rect, Color::TRANSPARENT);
        }
        for rect in rects {
            self.damage = Some(rect);
            self.run(scene);
        }
        self.damage = None;
        Ok(())
    }

    /// Sizes the surface for `target`; returns whether it was resized.
    fn prepare(&mut self, target: &RenderTarget) -> bool {
        self.scale = if target.scale_factor > 0.0 {
            target.scale_factor
        } else {
            1.0
        };
        let (width, height) = target.physical_size();
        if self.surface.width() == width && self.surface.height() == height {
            false
        } else {
            self.surface.resize(width, height, Color::TRANSPARENT);
            true
        }
    }

    /// Replays a scene from a clean clip and layer stack.
    fn run(&mut self, scene: &Scene) {
        self.clips.clear();
        self.layers.clear();
        for command in scene.commands() {
            self.apply(command);
        }
        while !self.layers.is_empty() {
            self.pop_layer();
        }
    }
}

impl Renderer for SoftwareRenderer {
    type Error = Infallible;

    fn render(&mut self, scene: &Scene, target: &RenderTarget) -> Result<(), Self::Error> {
        self.prepare(target);
        self.surface.clear(Color::TRANSPARENT);
        self.damage = None;
        self.run(scene);
        Ok(())
    }
}

fn tofu() -> [u8; HEIGHT] {
    [
        0b11111, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11111,
    ]
}

/// Returns `(scale_x, scale_y, offset_x, offset_y)` for an image fit.
fn fit_transform(fit: ImageFit, destination: Rect, width: f32, height: f32) -> (f32, f32, f32, f32) {
    match fit {
        ImageFit::Fill => (
            destination.width / width.max(1.0),
            destination.height / height.max(1.0),
            0.0,
            0.0,
        ),
        ImageFit::Contain | ImageFit::Cover => {
            let scale = if fit == ImageFit::Contain {
                (destination.width / width).min(destination.height / height)
            } else {
                (destination.width / width).max(destination.height / height)
            };
            (
                scale,
                scale,
                (destination.width - width * scale) / 2.0,
                (destination.height - height * scale) / 2.0,
            )
        }
        ImageFit::None => (1.0, 1.0, 0.0, 0.0),
    }
}

/// Collects a glyph outline into a [`Path`], mapping font units to physical
/// pixels and flipping the y axis for screen coordinates.
struct ScaledOutline {
    path: Path,
    origin_x: f32,
    origin_y: f32,
    scale: f32,
}

impl ScaledOutline {
    fn map(&self, x: f32, y: f32) -> Point {
        Point::new(self.origin_x + x * self.scale, self.origin_y - y * self.scale)
    }

    fn take(&mut self) -> Path {
        std::mem::take(&mut self.path)
    }
}

impl ttf_parser::OutlineBuilder for ScaledOutline {
    fn move_to(&mut self, x: f32, y: f32) {
        let point = self.map(x, y);
        self.path = self.take().move_to(point);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let point = self.map(x, y);
        self.path = self.take().line_to(point);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let ctrl = self.map(x1, y1);
        let to = self.map(x, y);
        self.path = self.take().quad_to(ctrl, to);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let c1 = self.map(x1, y1);
        let c2 = self.map(x2, y2);
        let to = self.map(x, y);
        self.path = self.take().cubic_to(c1, c2, to);
    }

    fn close(&mut self) {
        self.path = self.take().close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustui_core::geometry::Size;
    use rustui_render::command::{LayerId, Transform};
    use rustui_render::painter::Painter;
    use rustui_render::renderer::ImageData;
    use rustui_render::text::{TextStyle, TextSystem};

    fn render(scene: &Scene, width: f32, height: f32, scale: f32) -> SoftwareRenderer {
        let mut renderer = SoftwareRenderer::new();
        renderer
            .render(
                scene,
                &RenderTarget::new(Size::new(width, height), scale),
            )
            .expect("infallible");
        renderer
    }

    #[test]
    fn fills_rectangles() {
        let mut scene = Scene::new();
        scene.fill_rect(Rect::new(0.0, 0.0, 4.0, 4.0), Color::WHITE);
        let renderer = render(&scene, 6.0, 6.0, 1.0);
        assert_eq!(renderer.surface().pixel(2, 2), Color::WHITE);
        assert_eq!(renderer.surface().pixel(5, 5).a, 0);
    }

    #[test]
    fn clip_restricts_and_pop_restores() {
        let mut scene = Scene::new();
        scene.fill_rect(Rect::new(0.0, 0.0, 10.0, 10.0), Color::WHITE);
        scene.push_clip(Rect::new(2.0, 2.0, 3.0, 3.0));
        scene.fill_rect(Rect::new(0.0, 0.0, 10.0, 10.0), Color::BLACK);
        scene.pop_clip();
        scene.fill_rect(Rect::new(8.0, 8.0, 2.0, 2.0), Color::rgb(255, 0, 0));
        let renderer = render(&scene, 10.0, 10.0, 1.0);
        assert_eq!(renderer.surface().pixel(1, 1), Color::WHITE);
        assert_eq!(renderer.surface().pixel(3, 3), Color::BLACK);
        assert_eq!(renderer.surface().pixel(6, 6), Color::WHITE);
        assert_eq!(renderer.surface().pixel(9, 9), Color::rgb(255, 0, 0));
    }

    #[test]
    fn nested_clips_intersect() {
        let mut scene = Scene::new();
        scene.push_clip(Rect::new(0.0, 0.0, 5.0, 10.0));
        scene.push_clip(Rect::new(0.0, 0.0, 10.0, 5.0));
        scene.fill_rect(Rect::new(0.0, 0.0, 10.0, 10.0), Color::WHITE);
        scene.pop_clip();
        scene.pop_clip();
        let renderer = render(&scene, 10.0, 10.0, 1.0);
        assert_eq!(renderer.surface().pixel(4, 4), Color::WHITE);
        assert_eq!(renderer.surface().pixel(6, 2).a, 0);
        assert_eq!(renderer.surface().pixel(2, 6).a, 0);
    }

    #[test]
    fn layer_opacity_composites() {
        let mut scene = Scene::new();
        scene.fill_rect(Rect::new(0.0, 0.0, 4.0, 4.0), Color::rgb(255, 0, 0));
        scene.push_layer(Layer::new(LayerId::from_raw(0)).with_opacity(0.5));
        scene.fill_rect(Rect::new(0.0, 0.0, 4.0, 4.0), Color::rgb(0, 0, 255));
        scene.pop_layer();
        let renderer = render(&scene, 4.0, 4.0, 1.0);
        let pixel = renderer.surface().pixel(2, 2);
        assert!((126..=129).contains(&pixel.r), "got {pixel:?}");
        assert!((126..=129).contains(&pixel.b), "got {pixel:?}");
    }

    #[test]
    fn layer_transform_moves_contents() {
        let mut scene = Scene::new();
        scene.push_layer(
            Layer::new(LayerId::from_raw(0)).with_transform(Transform::translate(2.0, 0.0)),
        );
        scene.fill_rect(Rect::new(0.0, 0.0, 2.0, 2.0), Color::WHITE);
        scene.pop_layer();
        let renderer = render(&scene, 6.0, 4.0, 1.0);
        assert_eq!(renderer.surface().pixel(0, 0).a, 0);
        assert_eq!(renderer.surface().pixel(3, 1), Color::WHITE);
    }

    #[test]
    fn scale_factor_maps_logical_to_physical() {
        let mut scene = Scene::new();
        scene.fill_rect(Rect::new(1.0, 1.0, 2.0, 2.0), Color::WHITE);
        let renderer = render(&scene, 4.0, 4.0, 2.0);
        assert_eq!(renderer.surface().width(), 8);
        assert_eq!(renderer.surface().pixel(2, 2), Color::WHITE);
        assert_eq!(renderer.surface().pixel(5, 5), Color::WHITE);
        assert_eq!(renderer.surface().pixel(7, 7).a, 0);
    }

    #[test]
    fn strokes_rectangles_and_paths() {
        let mut scene = Scene::new();
        scene.stroke_rect(Rect::new(1.0, 1.0, 8.0, 8.0), 2.0, Color::WHITE);
        scene.stroke_path(&Path::rect(Rect::new(0.0, 0.0, 4.0, 4.0)), 1.0, Color::WHITE);
        let renderer = render(&scene, 12.0, 12.0, 1.0);
        assert_eq!(renderer.surface().pixel(1, 1), Color::WHITE);
        assert_eq!(renderer.surface().pixel(5, 5).a, 0);
    }

    #[test]
    fn draws_text_glyphs() {
        let mut scene = Scene::new();
        let mut text = rustui_render::text::SimpleTextSystem::default();
        let style = TextStyle::new(14.0);
        let shaped = text.shape("A", &style, None);
        scene.draw_text(Point::new(0.0, 0.0), &shaped.run);
        let renderer = render(&scene, 20.0, 20.0, 1.0);
        let painted = (0..20)
            .flat_map(|y| (0..20).map(move |x| (x, y)))
            .any(|(x, y)| renderer.surface().pixel(x, y).a > 0);
        assert!(painted, "the glyph should paint pixels");
    }

    fn system_font_bytes() -> Option<(Vec<u8>, u32)> {
        use rustui_text::FontDatabase;
        let database = FontDatabase::discover();
        let face = database.faces().first()?;
        let data = std::fs::read(face.path()).ok()?;
        Some((data, face.index()))
    }

    fn painted_pixels(surface: &Surface) -> (usize, std::collections::BTreeSet<u8>) {
        let mut count = 0;
        let mut alphas = std::collections::BTreeSet::new();
        for pixel in surface.pixels() {
            if pixel[3] > 0 {
                count += 1;
                alphas.insert(pixel[3]);
            }
        }
        (count, alphas)
    }

    #[test]
    fn draws_glyph_ids_from_registered_fonts() {
        use rustui_render::command::Glyph;
        use rustui_render::renderer::FontRegistry;

        let Some((data, index)) = system_font_bytes() else {
            return;
        };
        let face = ttf_parser::Face::parse(&data, index).expect("parse font");
        let glyph_id = face.glyph_index('A').expect("glyph for A").0 as u32;

        let mut registry = FontRegistry::new();
        let font = registry.register(data, index);
        let run = GlyphRun {
            font,
            size: 48.0,
            color: Color::WHITE,
            glyphs: vec![Glyph {
                glyph_id,
                cluster: 0,
                x: 0.0,
                y: 48.0,
                advance: 30.0,
            }],
        };
        let mut scene = Scene::new();
        scene.draw_text(Point::new(8.0, 8.0), &run);

        let mut renderer = SoftwareRenderer::new().with_resources(Box::new(registry));
        renderer
            .render(&scene, &RenderTarget::new(Size::new(64.0, 64.0), 1.0))
            .expect("infallible");
        let (count, alphas) = painted_pixels(renderer.surface());
        assert!(count > 50, "the outline paints, got {count}");
        assert!(alphas.len() > 2, "anti-aliased edges, got {alphas:?}");
    }

    #[test]
    fn external_text_engine_output_draws_by_glyph_id() {
        use rustui_render::text::{TextStyle, TextSystem};
        use rustui_text::ProductionTextSystem;

        let mut text = ProductionTextSystem::new();
        if text.face_count() == 0 {
            return;
        }
        let shaped = text.shape("Hi", &TextStyle::new(32.0), None);
        if shaped.run.glyphs.is_empty() {
            return;
        }
        let registry = text.registry().clone();
        assert!(!registry.is_empty());

        let mut scene = Scene::new();
        for run in shaped.runs() {
            scene.draw_text(Point::new(4.0, 40.0), run);
        }
        let mut renderer = SoftwareRenderer::new().with_resources(Box::new(registry));
        renderer
            .render(&scene, &RenderTarget::new(Size::new(80.0, 56.0), 1.0))
            .expect("infallible");
        let (count, _) = painted_pixels(renderer.surface());
        assert!(count > 50, "shaped glyph IDs paint, got {count}");
    }

    #[test]
    fn draws_registered_images() {
        struct OneImage {
            rgba: [u8; 4],
        }
        impl ResourceProvider for OneImage {
            fn font(&self, _id: rustui_render::command::FontId) -> Option<&[u8]> {
                None
            }
            fn image(&self, _id: ImageId) -> Option<ImageData<'_>> {
                Some(ImageData {
                    width: 1,
                    height: 1,
                    rgba: &self.rgba,
                })
            }
        }

        let mut scene = Scene::new();
        scene.draw_image(
            Rect::new(0.0, 0.0, 4.0, 4.0),
            ImageId::from_raw(0),
            ImageFit::Fill,
            1.0,
        );
        let mut renderer = SoftwareRenderer::new().with_resources(Box::new(OneImage {
            rgba: [255, 0, 0, 255],
        }));
        renderer
            .render(&scene, &RenderTarget::new(Size::new(4.0, 4.0), 1.0))
            .expect("infallible");
        assert_eq!(renderer.surface().pixel(2, 2), Color::rgb(255, 0, 0));
    }

    #[test]
    fn damaged_render_keeps_untouched_pixels() {
        use rustui_render::damage::DamageRegion;

        let target = RenderTarget::new(Size::new(6.0, 6.0), 1.0);
        let mut renderer = SoftwareRenderer::new();
        let mut full = Scene::new();
        full.fill_rect(Rect::new(0.0, 0.0, 6.0, 6.0), Color::WHITE);
        renderer.render(&full, &target).expect("infallible");

        let mut update = Scene::new();
        update.fill_rect(Rect::new(0.0, 0.0, 6.0, 6.0), Color::BLACK);
        let mut damage = DamageRegion::new();
        damage.add(Rect::new(1.0, 1.0, 2.0, 2.0));
        damage.add(Rect::new(4.0, 4.0, 2.0, 2.0));
        renderer
            .render_damaged(&update, &target, &damage)
            .expect("infallible");

        assert_eq!(renderer.surface().pixel(0, 0), Color::WHITE);
        assert_eq!(renderer.surface().pixel(3, 3), Color::WHITE);
        assert_eq!(renderer.surface().pixel(2, 2), Color::BLACK);
        assert_eq!(renderer.surface().pixel(5, 5), Color::BLACK);
    }

    #[test]
    fn damaged_render_respects_layers_and_clips() {
        use rustui_render::damage::DamageRegion;

        let target = RenderTarget::new(Size::new(4.0, 4.0), 1.0);
        let mut renderer = SoftwareRenderer::new();
        let mut update = Scene::new();
        update.push_clip(Rect::new(0.0, 0.0, 2.0, 4.0));
        update.push_layer(Layer::new(LayerId::from_raw(0)).with_opacity(0.5));
        update.fill_rect(Rect::new(0.0, 0.0, 4.0, 4.0), Color::WHITE);
        update.pop_layer();
        update.pop_clip();
        let mut damage = DamageRegion::new();
        damage.add(Rect::new(0.0, 0.0, 4.0, 4.0));
        renderer
            .render_damaged(&update, &target, &damage)
            .expect("infallible");
        let inside = renderer.surface().pixel(1, 1);
        assert!((127..=128).contains(&inside.a), "got {inside:?}");
        assert_eq!(renderer.surface().pixel(3, 1).a, 0, "clip still applies");
    }

    #[test]
    fn empty_damage_is_a_no_op() {
        use rustui_render::damage::DamageRegion;

        let target = RenderTarget::new(Size::new(2.0, 2.0), 1.0);
        let mut renderer = SoftwareRenderer::new();
        let mut white = Scene::new();
        white.fill_rect(Rect::new(0.0, 0.0, 2.0, 2.0), Color::WHITE);
        renderer.render(&white, &target).expect("infallible");

        let mut black = Scene::new();
        black.fill_rect(Rect::new(0.0, 0.0, 2.0, 2.0), Color::BLACK);
        renderer
            .render_damaged(&black, &target, &DamageRegion::new())
            .expect("infallible");
        assert_eq!(renderer.surface().pixel(0, 0), Color::WHITE);
    }

    #[test]
    fn unbalanced_layers_are_flushed() {
        let mut scene = Scene::new();
        scene.push_layer(Layer::new(LayerId::from_raw(0)));
        scene.fill_rect(Rect::new(0.0, 0.0, 2.0, 2.0), Color::WHITE);
        let mut renderer = SoftwareRenderer::new();
        renderer
            .render(&scene, &RenderTarget::new(Size::new(2.0, 2.0), 1.0))
            .expect("infallible");
        assert_eq!(renderer.layer_depth(), 0);
        assert_eq!(renderer.surface().pixel(1, 1), Color::WHITE);
    }


}
