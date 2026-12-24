//! Paired example: `paired_login.rui` and this hand-written Rust tree describe
//! the same login panel. Run with `cargo run -p rustui-rui --example paired_login`.

use rustui::core::color::Color;
use rustui::core::geometry::{Constraints, Edges, Point, Rect, Size};
use rustui::core::id::WidgetId;
use rustui::render::scene::{PaintCommand, Scene};
use rustui::render::text::SimpleTextSystem;
use rustui::widgets::{
    Align, Border, Button, Column, Label, LayoutCtx, MeasureCtx, Panel, Row, TextInput, Theme,
    WidgetNode, WidgetTree,
};
use rustui_rui::{Registry, lower, parse};

const VIEWPORT: Size = Size {
    width: 360.0,
    height: 240.0,
};

const MARKUP: &str = include_str!("paired_login.rui");

fn build_in_rust() -> WidgetNode {
    let form = WidgetNode::new(Column::new(8.0).align(Align::Stretch))
        .child(WidgetNode::new(
            Label::new("Welcome back")
                .with_font_size(24.0)
                .with_color(Color::rgb(37, 99, 235)),
        ))
        .child(WidgetNode::new(
            Label::new("Sign in to continue").with_wrap(true),
        ))
        .child({
            let mut email = TextInput::new().placeholder("Email");
            email.set_text("ada@example.test");
            WidgetNode::new(email)
        })
        .child(
            WidgetNode::new(Row::new(8.0).align(Align::Center))
                .child(WidgetNode::new(Button::new("Sign in")))
                .child(WidgetNode::new(Button::new("Cancel").enabled(false))),
        );

    WidgetNode::new(Panel::new())
        .child(WidgetNode::new(
            Panel::new()
                .padding(Edges::all(12.0))
                .background(Color::WHITE)
                .border(Border::new(1.0, Color::rgb(209, 213, 219)))
                .radius(6.0),
        ).child(form))
}

fn build_from_rui() -> WidgetNode {
    let parsed = parse(MARKUP);
    assert!(parsed.is_ok(), "parse diagnostics: {:?}", parsed.errors);
    let mut result = lower(&parsed.document, &Registry::builtin());
    assert!(result.is_ok(), "lowering diagnostics: {:?}", result.errors);
    assert_eq!(result.roots.len(), 1, "window lowers to one root widget");
    result.roots.remove(0)
}

fn layout(tree: &mut WidgetTree) {
    let theme = Theme::light();
    let mut text = SimpleTextSystem::default();
    {
        let mut ctx = MeasureCtx {
            text: &mut text,
            theme: &theme,
        };
        tree.root_mut()
            .measure(&mut ctx, Constraints::tight(VIEWPORT));
    }
    let mut ctx = LayoutCtx {
        text: &mut text,
        theme: &theme,
        scale_factor: 1.0,
    };
    tree.root_mut().layout(
        &mut ctx,
        Rect::from_origin_size(Point::ZERO, VIEWPORT),
    );
}

fn rects(node: &WidgetNode, output: &mut Vec<Rect>) {
    output.push(node.rect());
    for child in node.children() {
        rects(child, output);
    }
}

fn accessible_without_ids(mut node: rustui::core::accessibility::AccessNode) -> rustui::core::accessibility::AccessNode {
    node.id = WidgetId::default();
    node.children = node
        .children
        .into_iter()
        .map(accessible_without_ids)
        .collect();
    node
}

fn commands(tree: &mut WidgetTree) -> Vec<PaintCommand> {
    let mut scene = Scene::new();
    tree.paint(
        &mut scene,
        &mut SimpleTextSystem::default(),
        &Theme::light(),
        1.0,
    );
    scene.commands().to_vec()
}

fn main() {
    let mut from_rui = WidgetTree::new(build_from_rui());
    let mut from_rust = WidgetTree::new(build_in_rust());
    layout(&mut from_rui);
    layout(&mut from_rust);

    let mut rui_rects = Vec::new();
    let mut rust_rects = Vec::new();
    rects(from_rui.root(), &mut rui_rects);
    rects(from_rust.root(), &mut rust_rects);
    assert_eq!(rui_rects, rust_rects, "layout must match");
    assert_eq!(
        accessible_without_ids(from_rui.accessibility_tree()),
        accessible_without_ids(from_rust.accessibility_tree()),
        "accessibility tree must match (widget IDs are allocation-specific)",
    );
    assert_eq!(commands(&mut from_rui), commands(&mut from_rust), "paint output must match");

    println!("The paired Rust and .rui login examples match:");
    println!("  {} widget rectangles", rui_rects.len());
    println!("  layout, accessibility, and paint commands are equivalent");
}
