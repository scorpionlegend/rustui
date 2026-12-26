//! Image, media and animation presentation.

use std::time::Duration;

use etui_core::geometry::Rect;
use etui_render::command::{ImageFit, ImageId};
use etui_render::placeholder::MediaKind;
use etui_render::scene::{PaintCommand, Scene};
use etui_render::text::SimpleTextSystem;
use etui_widgets::animation::{Easing, ManualClock, Transition};
use etui_widgets::{Image, MediaPlaceholder, PaintCtx, Theme, Widget};

fn paint_widget(widget: &mut dyn Widget, rect: Rect) -> Scene {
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
fn image_presents_a_draw_image_command() {
    let mut image = Image::new(ImageId::from_raw(1))
        .with_fit(ImageFit::Cover)
        .with_opacity(0.75);
    let scene = paint_widget(&mut image, Rect::new(0.0, 0.0, 120.0, 80.0));
    assert!(matches!(
        scene.commands()[0],
        PaintCommand::DrawImage { image, opacity, .. } if image.raw() == 1 && (opacity - 0.75).abs() < 0.001
    ));
}

#[test]
fn media_placeholders_present_image_audio_and_video() {
    for kind in [MediaKind::Image, MediaKind::Audio, MediaKind::Video] {
        let mut placeholder = MediaPlaceholder::new(kind);
        let scene = paint_widget(&mut placeholder, Rect::new(0.0, 0.0, 64.0, 48.0));
        assert!(matches!(scene.commands().first(), Some(PaintCommand::FillRect { .. })));
        assert!(
            scene
                .commands()
                .iter()
                .any(|c| matches!(c, PaintCommand::FillPath { .. } | PaintCommand::StrokePath { .. })),
            "placeholder should draw an icon"
        );
    }
}

#[test]
fn animation_transition_drives_presentation_values() {
    let mut clock = ManualClock::default();
    let transition = Transition::new(&clock, 0.0, 100.0, Duration::from_millis(1000))
        .with_easing(Easing::QuadOut);

    clock.advance(Duration::from_millis(0));
    let start = transition.value(&clock);
    clock.advance(Duration::from_millis(500));
    let mid = transition.value(&clock);
    clock.advance(Duration::from_millis(500));
    let end = transition.value(&clock);

    assert!((start - 0.0).abs() < 0.001);
    assert!(mid > 0.0 && mid < 100.0, "mid presentation value should interpolate");
    assert!((end - 100.0).abs() < 0.001);
}
