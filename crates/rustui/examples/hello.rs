//! Builds a small interface programmatically and prints its paint commands.

use rustui::prelude::*;
use rustui::render::debug::DebugRenderer;

fn main() {
    let root = WidgetNode::new(
        Panel::new()
            .background(Color::rgb(243, 244, 246))
            .padding(Edges::all(16.0)),
    )
    .child(
        WidgetNode::new(Column::new(8.0))
            .child(WidgetNode::new(
                Label::new("RustUI foundation").with_style(TextStyle::new(24.0).with_weight(600)),
            ))
            .child(WidgetNode::new(
                Label::new("Programmatic UI, custom widgets, OpenWrite-ready input.")
                    .with_style(TextStyle::new(14.0).with_color(Color::rgb(107, 114, 128))),
            ))
            .child(WidgetNode::new(
                TextInput::new().placeholder("Type here..."),
            )),
    );

    let mut ui = Ui::new(root);
    let mut text = SimpleTextSystem::default();
    let viewport = Size::new(640.0, 140.0);
    ui.layout(&mut text, viewport);

    let mut scene = Scene::default();
    ui.paint(&mut scene, &mut text);

    let mut renderer = DebugRenderer::default();
    renderer
        .render(&scene, &RenderTarget::new(viewport, 1.0))
        .expect("debug renderer is infallible");
    println!("{}", renderer.output());
}
