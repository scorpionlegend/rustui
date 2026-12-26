//! Exit criterion: light and dark themes switch without rebuilding the tree.
//!
//! The same widget tree is painted twice with different themes. Widget IDs and
//! layout rectangles must be identical, the command structure must match, and
//! only the colors may change. The token-based [`StyleTheme`] is checked the
//! same way.

use etui_core::color::Color;
use etui_core::geometry::{Constraints, Point, Rect, Size};
use etui_core::id::WidgetId;
use etui_render::scene::{PaintCommand, Scene};
use etui_render::text::SimpleTextSystem;
use etui_widgets::style::{State, StateSet, StyleTheme};
use etui_widgets::{
    Button, Column, Label, LayoutCtx, MeasureCtx, Panel, TextInput, Theme, WidgetNode,
};

const VIEWPORT: Size = Size {
    width: 320.0,
    height: 200.0,
};

fn sample() -> WidgetNode {
    WidgetNode::new(Panel::new()).child(
        WidgetNode::new(Column::new(6.0))
            .child(WidgetNode::new(Label::new("hello theme")))
            .child(WidgetNode::new(Button::new("Action")))
            .child(WidgetNode::new(
                TextInput::new().placeholder("type here"),
            )),
    )
}

fn measure_and_layout(root: &mut WidgetNode) {
    let theme = Theme::light();
    let mut text = SimpleTextSystem::default();
    {
        let mut ctx = MeasureCtx {
            text: &mut text,
            theme: &theme,
        };
        root.measure(&mut ctx, Constraints::loose(VIEWPORT));
    }
    let mut ctx = LayoutCtx {
        text: &mut text,
        theme: &theme,
        scale_factor: 1.0,
    };
    root.layout(
        &mut ctx,
        Rect::from_origin_size(Point::ZERO, VIEWPORT),
    );
}

fn paint(root: &mut WidgetNode, theme: &Theme) -> Scene {
    let mut text = SimpleTextSystem::default();
    let mut scene = Scene::new();
    root.paint(&mut scene, &mut text, theme, 1.0);
    scene
}

fn ids(node: &WidgetNode, out: &mut Vec<WidgetId>) {
    out.push(node.id());
    for child in node.children() {
        ids(child, out);
    }
}

fn rects(node: &WidgetNode, out: &mut Vec<Rect>) {
    out.push(node.rect());
    for child in node.children() {
        rects(child, out);
    }
}

fn colors(scene: &Scene) -> Vec<Color> {
    scene
        .commands()
        .iter()
        .filter_map(|command| match command {
            PaintCommand::FillRect { color, .. }
            | PaintCommand::StrokeRect { color, .. }
            | PaintCommand::FillPath { color, .. }
            | PaintCommand::StrokePath { color, .. } => Some(*color),
            _ => None,
        })
        .collect()
}

#[test]
fn switching_themes_keeps_the_tree_and_layout() {
    let mut root = sample();
    measure_and_layout(&mut root);

    let mut before_ids = Vec::new();
    ids(&root, &mut before_ids);
    let mut before_rects = Vec::new();
    rects(&root, &mut before_rects);

    let light_theme = Theme::light();
    let dark_theme = Theme::dark();
    let light = paint(&mut root, &light_theme);
    let dark = paint(&mut root, &dark_theme);

    let mut after_ids = Vec::new();
    ids(&root, &mut after_ids);
    let mut after_rects = Vec::new();
    rects(&root, &mut after_rects);
    assert_eq!(before_ids, after_ids, "no widget was rebuilt");
    assert_eq!(before_rects, after_rects, "layout is untouched");

    assert_eq!(
        light.commands().len(),
        dark.commands().len(),
        "the command structure is identical"
    );
    for (a, b) in light.commands().iter().zip(dark.commands()) {
        assert_eq!(
            std::mem::discriminant(a),
            std::mem::discriminant(b),
            "command kinds match: {a:?} vs {b:?}"
        );
    }
    assert_ne!(colors(&light), colors(&dark), "only the colors changed");
    assert!(
        colors(&dark).contains(&dark_theme.accent),
        "the dark accent is painted"
    );
    assert!(
        colors(&light).contains(&light_theme.accent),
        "the light accent is painted"
    );
}

#[test]
fn token_theme_switches_without_rebuilding_the_sheet() {
    let mut theme = StyleTheme::light();
    let rules = theme.sheet().rules().len();
    let light = theme.resolve(State::Hovered.into());

    theme.toggle_dark();
    let dark = theme.resolve(State::Hovered.into());

    assert_eq!(theme.sheet().rules().len(), rules, "the sheet is unchanged");
    assert_ne!(light.background, dark.background);
    assert_eq!(
        theme.resolve(StateSet::EMPTY).background,
        theme.tokens().color(etui_widgets::Token::Surface),
        "rules still resolve against the new tokens"
    );
}

#[test]
fn switching_to_a_custom_app_palette_keeps_tree_and_layout() {
    let mut root = sample();
    measure_and_layout(&mut root);

    let mut before_ids = Vec::new();
    ids(&root, &mut before_ids);
    let mut before_rects = Vec::new();
    rects(&root, &mut before_rects);

    // An application-provided palette (skin).
    let mut app_tokens = etui_widgets::style::TokenSet::light();
    app_tokens.set_color(etui_widgets::style::Token::Background, Color::rgb(10, 20, 30));
    app_tokens.set_color(etui_widgets::style::Token::Surface, Color::rgb(20, 30, 40));
    app_tokens.set_color(etui_widgets::style::Token::Text, Color::rgb(230, 240, 250));
    app_tokens.set_color(etui_widgets::style::Token::Accent, Color::rgb(255, 140, 0));
    let mut style_theme = StyleTheme::light();
    let before = paint(&mut root, &style_theme.theme());

    style_theme.set_tokens(app_tokens);
    let after = paint(&mut root, &style_theme.theme());

    let mut after_ids = Vec::new();
    ids(&root, &mut after_ids);
    let mut after_rects = Vec::new();
    rects(&root, &mut after_rects);
    assert_eq!(before_ids, after_ids, "no widget was rebuilt");
    assert_eq!(before_rects, after_rects, "layout is untouched");
    assert_eq!(before.commands().len(), after.commands().len());
    assert_ne!(colors(&before), colors(&after), "custom palette should change colors");
}
