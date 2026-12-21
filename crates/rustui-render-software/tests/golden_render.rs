//! Golden-image tests for the software renderer.
//!
//! Each test renders a scene and compares the surface against a checked-in
//! golden file under `tests/golden`. Regenerate them with:
//!
//! ```text
//! $env:UPDATE_GOLDEN = "1"; cargo test -p rustui-render-software --test golden_render
//! ```

use std::path::PathBuf;

use rustui_core::color::Color;
use rustui_core::geometry::{Point, Rect, Size};
use rustui_render::command::{FontId, ImageFit, ImageId, LayerId, Path, Transform};
use rustui_render::painter::{Layer, Painter};
use rustui_render::renderer::{ImageData, RenderTarget, Renderer, ResourceProvider};
use rustui_render::scene::Scene;
use rustui_render::text::{SimpleTextSystem, TextStyle, TextSystem};
use rustui_render_software::SoftwareRenderer;
use rustui_render_software::golden::GoldenImage;
use rustui_render_software::Surface;

struct Checker;

impl ResourceProvider for Checker {
    fn font(&self, _id: FontId) -> Option<&[u8]> {
        None
    }

    fn image(&self, _id: ImageId) -> Option<ImageData<'_>> {
        const PIXELS: [u8; 16] = [
            255, 0, 0, 255, // red
            0, 255, 0, 255, // green
            0, 0, 255, 255, // blue
            255, 255, 255, 255, // white
        ];
        Some(ImageData {
            width: 2,
            height: 2,
            rgba: &PIXELS,
        })
    }
}

fn render(scene: &Scene, width: f32, height: f32, scale: f32) -> SoftwareRenderer {
    let mut renderer = SoftwareRenderer::new();
    renderer
        .render(scene, &RenderTarget::new(Size::new(width, height), scale))
        .expect("infallible");
    renderer
}

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(format!("{name}.txt"))
}

fn check_golden(name: &str, surface: &Surface) {
    let actual = GoldenImage::from_surface(surface);
    let path = golden_path(name);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(path.parent().expect("golden dir")).expect("create golden dir");
        std::fs::write(&path, actual.encode()).expect("write golden");
        return;
    }
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing golden {name}: run with UPDATE_GOLDEN=1"));
    let expected = GoldenImage::decode(&text).expect("valid golden");
    if let Err(mismatch) = actual.compare(&expected) {
        panic!("golden mismatch for {name}: {mismatch}");
    }
}

#[test]
fn shapes() {
    let mut scene = Scene::new();
    scene.fill_rect(Rect::new(0.0, 0.0, 32.0, 24.0), Color::rgb(250, 250, 250));
    scene.fill_path(
        &Path::rounded_rect(Rect::new(2.0, 2.0, 12.0, 10.0), 3.0),
        Color::rgb(37, 99, 235),
    );
    scene.stroke_rect(Rect::new(16.0, 2.0, 13.0, 10.0), 2.0, Color::rgb(220, 38, 38));
    scene.stroke_path(
        &Path::rect(Rect::new(2.0, 14.0, 10.0, 8.0)),
        1.0,
        Color::rgb(22, 163, 74),
    );
    let renderer = render(&scene, 32.0, 24.0, 1.0);
    check_golden("shapes", renderer.surface());
}

#[test]
fn clips() {
    let mut scene = Scene::new();
    scene.fill_rect(Rect::new(0.0, 0.0, 24.0, 24.0), Color::rgb(253, 224, 71));
    scene.push_clip(Rect::new(4.0, 4.0, 10.0, 10.0));
    scene.fill_rect(Rect::new(0.0, 0.0, 24.0, 24.0), Color::rgb(17, 24, 39));
    scene.push_clip(Rect::new(7.0, 7.0, 2.0, 20.0));
    scene.fill_rect(Rect::new(0.0, 0.0, 24.0, 24.0), Color::rgb(239, 68, 68));
    scene.pop_clip();
    scene.pop_clip();
    scene.fill_rect(Rect::new(18.0, 18.0, 4.0, 4.0), Color::rgb(59, 130, 246));
    let renderer = render(&scene, 24.0, 24.0, 1.0);
    check_golden("clips", renderer.surface());
}

#[test]
fn layers() {
    let mut scene = Scene::new();
    scene.fill_rect(Rect::new(0.0, 0.0, 20.0, 20.0), Color::rgb(239, 68, 68));
    scene.push_layer(
        Layer::new(LayerId::from_raw(0))
            .with_opacity(0.5)
            .with_transform(Transform::translate(6.0, 4.0)),
    );
    scene.fill_rect(Rect::new(0.0, 0.0, 8.0, 8.0), Color::rgb(37, 99, 235));
    scene.pop_layer();
    let renderer = render(&scene, 20.0, 20.0, 1.0);
    check_golden("layers", renderer.surface());
}

#[test]
fn text() {
    let mut scene = Scene::new();
    let mut text = SimpleTextSystem::default();
    let shaped = text.shape("Hi 42", &TextStyle::new(14.0), None);
    scene.draw_text(Point::new(2.0, 4.0), &shaped.run);
    let renderer = render(&scene, 48.0, 20.0, 1.0);
    check_golden("text", renderer.surface());
}

#[test]
fn images() {
    let mut scene = Scene::new();
    scene.draw_image(
        Rect::new(0.0, 0.0, 16.0, 16.0),
        ImageId::from_raw(0),
        ImageFit::Fill,
        1.0,
    );
    scene.push_clip(Rect::new(2.0, 2.0, 8.0, 8.0));
    scene.draw_image(
        Rect::new(0.0, 0.0, 16.0, 16.0),
        ImageId::from_raw(0),
        ImageFit::Contain,
        0.5,
    );
    scene.pop_clip();
    let mut renderer = SoftwareRenderer::new().with_resources(Box::new(Checker));
    renderer
        .render(&scene, &RenderTarget::new(Size::new(16.0, 16.0), 1.0))
        .expect("infallible");
    check_golden("images", renderer.surface());
}

#[test]
fn scaled() {
    let mut scene = Scene::new();
    scene.fill_rect(Rect::new(1.0, 1.0, 3.0, 2.0), Color::rgb(15, 118, 110));
    scene.stroke_rect(Rect::new(1.0, 1.0, 3.0, 2.0), 1.0, Color::rgb(17, 24, 39));
    let renderer = render(&scene, 6.0, 5.0, 2.0);
    check_golden("scaled", renderer.surface());
}
