//! Command-level tests: the exact paint commands emitted by built-in widgets.

use rustui_core::geometry::{Constraints, Rect, Size};
use rustui_render::command::{ImageFit, ImageId, LayerId};
use rustui_render::painter::{Layer, Painter};
use rustui_render::placeholder::MediaKind;
use rustui_render::scene::{PaintCommand, Scene};
use rustui_render::text::SimpleTextSystem;
use rustui_widgets::{
    Button, Image, Label, MediaPlaceholder, PaintCtx, Theme, Widget,
};

fn paint(widget: &mut dyn Widget, rect: Rect) -> Scene {
    let mut scene = Scene::new();
    let mut text = SimpleTextSystem::default();
    let theme = Theme::light();
    let mut ctx = PaintCtx {
        painter: &mut scene,
        text: &mut text,
        theme: &theme,
        rect,
        scale_factor: 1.0,
    };
    widget.paint(&mut ctx, &[]);
    scene
}

#[test]
fn label_emits_one_text_run() {
    let mut label = Label::new("AB");
    let scene = paint(&mut label, Rect::new(3.0, 4.0, 100.0, 20.0));
    assert_eq!(scene.commands().len(), 1);
    match &scene.commands()[0] {
        PaintCommand::DrawText { origin, run } => {
            assert_eq!(*origin, rustui_core::geometry::Point::new(3.0, 4.0));
            assert_eq!(run.glyphs.len(), 2);
            assert_eq!(run.color, Theme::light().text);
            assert_eq!(run.glyphs[1].cluster, 1);
        }
        other => panic!("unexpected command {other:?}"),
    }
}

#[test]
fn button_paints_background_then_label() {
    let theme = Theme::light();
    let mut button = Button::new("OK");
    let scene = paint(&mut button, Rect::new(0.0, 0.0, 60.0, 32.0));
    assert_eq!(scene.commands().len(), 2);
    match &scene.commands()[0] {
        PaintCommand::FillPath { path, color } => {
            assert!(!path.verbs.is_empty());
            assert_eq!(*color, theme.accent);
        }
        other => panic!("unexpected command {other:?}"),
    }
    match &scene.commands()[1] {
        PaintCommand::DrawText { run, .. } => {
            assert_eq!(run.glyphs.len(), 2);
            assert_eq!(run.color, theme.accent_text);
        }
        other => panic!("unexpected command {other:?}"),
    }
}

#[test]
fn image_emits_draw_image_with_its_settings() {
    let mut image = Image::new(ImageId::from_raw(7))
        .with_fit(ImageFit::Cover)
        .with_opacity(0.25);
    let rect = Rect::new(1.0, 2.0, 30.0, 40.0);
    let scene = paint(&mut image, rect);
    assert_eq!(scene.commands().len(), 1);
    match &scene.commands()[0] {
        PaintCommand::DrawImage {
            rect: painted,
            image,
            fit,
            opacity,
        } => {
            assert_eq!(*painted, rect);
            assert_eq!(image.raw(), 7);
            assert_eq!(*fit, ImageFit::Cover);
            assert_eq!(*opacity, 0.25);
        }
        other => panic!("unexpected command {other:?}"),
    }
}

#[test]
fn media_placeholder_paints_background_border_and_icon() {
    let mut placeholder = MediaPlaceholder::new(MediaKind::Video);
    let scene = paint(&mut placeholder, Rect::new(0.0, 0.0, 64.0, 48.0));
    assert!(matches!(scene.commands()[0], PaintCommand::FillRect { .. }));
    assert!(matches!(
        scene.commands()[1],
        PaintCommand::StrokeRect { .. }
    ));
    assert!(
        scene
            .commands()
            .iter()
            .any(|command| matches!(command, PaintCommand::FillPath { .. }))
    );
}

#[test]
fn scene_keeps_clip_and_layer_nesting_in_order() {
    let mut scene = Scene::new();
    scene.push_clip(Rect::new(0.0, 0.0, 5.0, 5.0));
    scene.fill_rect(Rect::new(0.0, 0.0, 1.0, 1.0), rustui_core::color::Color::WHITE);
    scene.push_layer(Layer::new(LayerId::from_raw(2)).with_opacity(0.3));
    scene.fill_path(
        &rustui_render::command::Path::rect(Rect::new(0.0, 0.0, 2.0, 2.0)),
        rustui_core::color::Color::BLACK,
    );
    scene.pop_layer();
    scene.pop_clip();

    let commands = scene.commands();
    assert_eq!(commands.len(), 6);
    assert!(matches!(commands[0], PaintCommand::PushClip { .. }));
    assert!(matches!(commands[1], PaintCommand::FillRect { .. }));
    assert!(matches!(
        commands[2],
        PaintCommand::PushLayer {
            layer: Layer { opacity: 0.3, .. }
        }
    ));
    assert!(matches!(commands[3], PaintCommand::FillPath { .. }));
    assert_eq!(commands[4], PaintCommand::PopLayer);
    assert_eq!(commands[5], PaintCommand::PopClip);
}

#[test]
fn widget_measure_uses_the_text_system() {
    let mut label = Label::new("hello");
    let mut text = SimpleTextSystem::default();
    let theme = Theme::light();
    let mut ctx = rustui_widgets::MeasureCtx {
        text: &mut text,
        theme: &theme,
    };
    let size = label.measure(&mut ctx, &mut [], Constraints::loose(Size::new(200.0, 50.0)));
    assert!(size.width > 0.0);
    assert!(size.height > 0.0);
}
