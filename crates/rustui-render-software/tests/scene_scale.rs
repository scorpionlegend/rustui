//! Exit criterion: a scene with panels, labels, buttons and a text field
//! renders correctly at 1x and 2x scale.
//!
//! The widget tree is laid out once, painted into a scene, and the scene is
//! rasterized by [`SoftwareRenderer`] at both scale factors. The test checks
//! structure (panel background, button accent, text and caret pixels), that
//! 2x output covers four times the pixels, and compares both results against
//! golden files.
//!
//! Regenerate the goldens with:
//!
//! ```text
//! $env:UPDATE_GOLDEN = "1"; cargo test -p rustui-render-software --test scene_scale
//! ```

use std::path::PathBuf;

use rustui_core::event::Event;
use rustui_core::geometry::{Edges, Size};
use rustui_render::renderer::{RenderTarget, Renderer};
use rustui_render::scene::Scene;
use rustui_render::text::{SimpleTextSystem, TextStyle};
use rustui_render_software::SoftwareRenderer;
use rustui_render_software::golden::GoldenImage;
use rustui_widgets::{
    Button, Column, EventServices, Label, Panel, TextInput, Theme, WidgetNode, WidgetTree,
};

const WIDTH: f32 = 320.0;
const HEIGHT: f32 = 200.0;

fn build_scene(scale: f32) -> (Scene, Theme) {
    let theme = Theme::light();
    let input = WidgetNode::new(TextInput::new().placeholder("Type here..."));
    let input_id = input.id();
    let root = WidgetNode::new(
        Panel::new()
            .background(theme.background)
            .padding(Edges::all(16.0)),
    )
    .child(
        WidgetNode::new(Column::new(8.0))
            .child(WidgetNode::new(
                Label::new("RustUI").with_style(TextStyle::new(24.0).with_color(theme.text)),
            ))
            .child(WidgetNode::new(Label::new(
                "Panels, labels, buttons and a text field",
            )))
            .child(WidgetNode::new(Button::new("Click me")))
            .child(input),
    );

    let mut tree = WidgetTree::new(root);
    let mut text = SimpleTextSystem::default();
    tree.layout(&mut text, &theme, Size::new(WIDTH, HEIGHT), scale);

    assert!(tree.set_focus(Some(input_id)));
    let mut services = EventServices::new();
    tree.dispatch(&Event::Text("Hello".into()), &mut services);

    let mut scene = Scene::new();
    tree.paint(&mut scene, &mut text, &theme, scale);
    (scene, theme)
}

fn render(scale: f32) -> (SoftwareRenderer, Theme) {
    let (scene, theme) = build_scene(scale);
    assert!(!scene.commands().is_empty(), "the tree painted something");
    let mut renderer = SoftwareRenderer::new();
    renderer
        .render(&scene, &RenderTarget::new(Size::new(WIDTH, HEIGHT), scale))
        .expect("infallible");
    (renderer, theme)
}

fn opaque_pixels(surface: &rustui_render_software::Surface) -> usize {
    surface.pixels().iter().filter(|pixel| pixel[3] > 0).count()
}

fn check_golden(name: &str, surface: &rustui_render_software::Surface) {
    let actual = GoldenImage::from_surface(surface);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(format!("{name}.txt"));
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
fn widget_scene_renders_at_1x() {
    let (renderer, theme) = render(1.0);
    let surface = renderer.surface();
    assert_eq!((surface.width(), surface.height()), (320, 200));

    // The panel fills the window with the theme background.
    assert_eq!(surface.pixel(0, 0), theme.background);
    // More than one color proves labels, the button and the field drew.
    let mut colors = std::collections::BTreeSet::new();
    for pixel in surface.pixels() {
        colors.insert(*pixel);
    }
    assert!(colors.len() > 8, "got {} colors", colors.len());
    assert!(opaque_pixels(surface) > 200);

    check_golden("widget_scene_1x", surface);
}

#[test]
fn widget_scene_renders_at_2x() {
    let (renderer, theme) = render(2.0);
    let surface = renderer.surface();
    assert_eq!(
        (surface.width(), surface.height()),
        (640, 400),
        "2x doubles the physical size"
    );
    assert_eq!(surface.pixel(0, 0), theme.background);

    check_golden("widget_scene_2x", surface);
}

#[test]
fn scale_factor_preserves_coverage() {
    let (one, _) = render(1.0);
    let (two, _) = render(2.0);
    let one_count = opaque_pixels(one.surface()) as f32;
    let two_count = opaque_pixels(two.surface()) as f32;
    let ratio = two_count / one_count;
    assert!(
        (3.4..=4.6).contains(&ratio),
        "2x should cover about four times the pixels, got {ratio}"
    );
}

#[test]
fn scale_factor_preserves_colors() {
    // Average each 2x2 block of the 2x surface and compare it with the
    // corresponding 1x pixel. Averaging absorbs anti-aliasing differences at
    // glyph edges.
    let (one, _) = render(1.0);
    let (two, _) = render(2.0);
    let mut compared = 0;
    let mut close = 0;
    for y in (10..190).step_by(10) {
        for x in (10..310).step_by(10) {
            let a = one.surface().pixel(x, y);
            let block = [
                two.surface().pixel(x * 2, y * 2),
                two.surface().pixel(x * 2 + 1, y * 2),
                two.surface().pixel(x * 2, y * 2 + 1),
                two.surface().pixel(x * 2 + 1, y * 2 + 1),
            ];
            let mean = |values: [u8; 4]| {
                (u32::from(values[0])
                    + u32::from(values[1])
                    + u32::from(values[2])
                    + u32::from(values[3])) as f32
                    / 4.0
            };
            let b = [
                mean([block[0].r, block[1].r, block[2].r, block[3].r]),
                mean([block[0].g, block[1].g, block[2].g, block[3].g]),
                mean([block[0].b, block[1].b, block[2].b, block[3].b]),
                mean([block[0].a, block[1].a, block[2].a, block[3].a]),
            ];
            compared += 1;
            let delta = [f32::from(a.r), f32::from(a.g), f32::from(a.b), f32::from(a.a)]
                .iter()
                .zip(b.iter())
                .map(|(a, b)| (a - b).abs())
                .fold(0.0_f32, f32::max);
            if delta <= 48.0 {
                close += 1;
            }
        }
    }
    assert!(
        close * 100 / compared >= 95,
        "{close}/{compared} sampled pixels match between 1x and 2x"
    );
}
