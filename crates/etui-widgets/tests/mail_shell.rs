//! Exit criterion: a mock mail-style shell assembled from general-purpose
//! widgets.
//!
//! The shell uses only public, mail-agnostic widgets: `Panel`, `Column`,
//! `Flex`, `Toolbar`, `List`, `VirtualList`, `ScrollView`, `SplitPane`,
//! `TextInput`, `Button` and `Label`. There is no mail-specific widget.

use etui_core::geometry::{Constraints, Edges, Rect, Size};
use etui_render::scene::{PaintCommand, Scene};
use etui_render::text::{SimpleTextSystem, TextStyle};
use etui_widgets::{
    Button, Column, Flex, Justify, Label, LayoutCtx, List, MeasureCtx, Panel, ScrollView, SizedBox,
    SplitPane, TextInput, Theme, Toolbar, VirtualList, WidgetNode,
};

const VIEWPORT: Size = Size {
    width: 1000.0,
    height: 900.0,
};

fn mail_shell() -> WidgetNode {
    let theme = Theme::light();

    let header = WidgetNode::new(
        Panel::new()
            .background(theme.surface)
            .padding(Edges::new(8.0, 12.0, 8.0, 12.0)),
    )
    .child(
        WidgetNode::new(Flex::row().justify(Justify::SpaceBetween))
            .child(WidgetNode::new(
                Label::new("SparkPC Mail").with_style(TextStyle::new(20.0).with_weight(600)),
            ))
            .child(WidgetNode::new(Button::new("Compose"))),
    );

    let toolbar = WidgetNode::new(
        Toolbar::new()
            .spacing(6.0)
            .background(theme.surface)
            .border(theme.border),
    )
    .child(WidgetNode::new(Button::new("Reply")))
    .child(WidgetNode::new(Button::new("Forward")))
    .child(WidgetNode::new(Button::new("Delete")))
    .child(WidgetNode::new(Button::new("Archive")));

    let mut sidebar = WidgetNode::new(List::new().background(theme.surface).spacing(2.0));
    for folder in ["Inbox", "Drafts", "Sent", "Archive", "Trash"] {
        sidebar = sidebar.child(WidgetNode::new(Label::new(folder)));
    }

    let messages = WidgetNode::new(VirtualList::new(48.0, 100, |index, rect, ctx| {
        if index % 2 == 0 {
            ctx.painter.fill_rect(rect, ctx.theme.surface);
        }
        let style = ctx.theme.text_style();
        let shaped = ctx.text.shape(&format!("Message {index}"), &style, None);
        let origin = etui_core::geometry::Point::new(rect.x + 8.0, rect.y + 8.0);
        for run in shaped.runs() {
            ctx.painter.draw_text(origin, run);
        }
    }));

    let reading = WidgetNode::new(ScrollView::new()).child(
        WidgetNode::new(Column::new(6.0))
            .child(WidgetNode::new(
                Label::new("Subject: Welcome to ETUI").with_style(TextStyle::new(18.0)),
            ))
            .child(WidgetNode::new(Label::new("From: ETUI <hello@etui.dev>")))
            .child(WidgetNode::new(
                Label::new("ETUI is a pure-Rust desktop UI framework. This reading pane is a scroll view.")
                    .with_wrap(true),
            )),
    );

    let message_area = WidgetNode::new(SplitPane::new().fraction(0.4))
        .child(messages)
        .child(reading);

    let body = WidgetNode::new(SplitPane::new().fraction(0.22))
        .child(sidebar)
        .child(message_area);

    let composer = WidgetNode::new(
        Panel::new()
            .background(theme.surface)
            .padding(Edges::all(8.0)),
    )
    .child(
        WidgetNode::new(Column::new(6.0))
            .child(WidgetNode::new(Label::new("Compose")))
            .child(WidgetNode::new(
                TextInput::new().placeholder("Write a message..."),
            ))
            .child(
                WidgetNode::new(Flex::row().justify(Justify::End).spacing(8.0))
                    .child(WidgetNode::new(Button::new("Attach")))
                    .child(WidgetNode::new(Button::new("Send"))),
            ),
    );

    let status = WidgetNode::new(
        Panel::new()
            .background(theme.surface)
            .padding(Edges::new(2.0, 12.0, 2.0, 12.0)),
    )
    .child(WidgetNode::new(
        Label::new("3 unread · Connected").with_style(theme.muted_text_style()),
    ));

    WidgetNode::new(Panel::new().background(theme.background)).child(
        WidgetNode::new(Column::new(0.0))
            .child(header)
            .child(toolbar)
            // The shell body takes the flexible middle; the composer and
            // status bar keep their space below it.
            .child(WidgetNode::new(SizedBox::height(650.0)).child(body))
            .child(composer)
            .child(status),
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
    root.layout(&mut ctx, Rect::from_origin_size(etui_core::geometry::Point::ZERO, VIEWPORT));
}

#[test]
fn mail_shell_assembles_from_general_purpose_widgets() {
    let mut shell = mail_shell();
    measure_and_layout(&mut shell);

    let column = &shell.children()[0];
    assert_eq!(column.children().len(), 5, "header, toolbar, body, composer, status");

    // Every top-level region gets real space.
    for (index, name) in ["header", "toolbar", "body", "composer", "status"]
        .into_iter()
        .enumerate()
    {
        let rect = column.children()[index].rect();
        assert!(rect.height > 0.0, "{name} has no height: {rect:?}");
        assert!(rect.width > 0.0, "{name} has no width: {rect:?}");
    }

    // The folder sidebar is a fraction of the body.
    let body = &column.children()[2].children()[0];
    let sidebar = body.children()[0].rect();
    let messages = body.children()[1].rect();
    assert!(sidebar.height > 0.0);
    assert!((sidebar.width - (VIEWPORT.width - 4.0) * 0.22).abs() < 1.0);
    assert!(messages.width > sidebar.width);

    // The reading pane is inside the message area.
    let reading = &body.children()[1];
    assert!(reading.children()[0].rect().width > 0.0);
}

#[test]
fn mail_shell_paints_text_and_virtualizes_the_message_list() {
    let mut shell = mail_shell();
    measure_and_layout(&mut shell);

    let theme = Theme::light();
    let mut text = SimpleTextSystem::default();
    let mut scene = Scene::new();
    shell.paint(&mut scene, &mut text, &theme, 1.0);

    assert!(!scene.is_empty());
    let texts = scene
        .commands()
        .iter()
        .filter(|command| matches!(command, PaintCommand::DrawText { .. }))
        .count();
    assert!(texts > 10, "labels, buttons and messages paint: {texts}");
    assert!(
        texts < 80,
        "only visible messages paint, not all 100: {texts}"
    );
    assert!(
        scene
            .commands()
            .iter()
            .any(|command| matches!(command, PaintCommand::FillPath { .. })),
        "buttons and panels paint paths"
    );
}

#[test]
fn mail_shell_exposes_accessibility_roles_for_shell_and_composer() {
    use etui_core::accessibility::Role;
    use etui_widgets::TextInput;

    let theme = Theme::light();
    let header = WidgetNode::new(
        Panel::new()
            .background(theme.surface)
            .padding(Edges::new(8.0, 12.0, 8.0, 12.0))
            .accessible_label("Header"),
    )
    .child(WidgetNode::new(Label::new("SparkPC Mail")));

    let toolbar = WidgetNode::new(Toolbar::new().spacing(6.0))
        .child(WidgetNode::new(Button::new("Reply")))
        .child(WidgetNode::new(Button::new("Delete")));

    let list = WidgetNode::new(List::new().spacing(2.0))
        .child(WidgetNode::new(Label::new("Inbox")))
        .child(WidgetNode::new(Label::new("Sent")));

    let composer = WidgetNode::new(
        Panel::new()
            .background(theme.surface)
            .padding(Edges::all(8.0))
            .accessible_label("Composer"),
    )
    .child(
        WidgetNode::new(Column::new(6.0))
            .child(WidgetNode::new(Label::new("Compose")))
            .child(WidgetNode::new({
                let mut input = TextInput::new().placeholder("Write a message...");
                input.set_text("");
                input
            }))
            .child(WidgetNode::new(Button::new("Send"))),
    );

    let status = WidgetNode::new(
        Panel::new()
            .background(theme.surface)
            .padding(Edges::new(2.0, 12.0, 2.0, 12.0))
            .accessible_role(Role::StatusBar)
            .accessible_label("Status bar"),
    )
    .child(WidgetNode::new(Label::new("3 unread · Connected")));

    let mut root = WidgetNode::new(Panel::new().accessible_label("Mail shell")).child(
        WidgetNode::new(Column::new(0.0))
            .child(header)
            .child(toolbar)
            .child(list)
            .child(composer)
            .child(status),
    );
    measure_and_layout(&mut root);
    let access = root.accessibility();

    fn walk(node: &etui_core::accessibility::AccessNode, out: &mut Vec<(Role, Option<String>)>) {
        out.push((node.role, node.label.clone()));
        for child in &node.children {
            walk(child, out);
        }
    }

    let mut roles = Vec::new();
    walk(&access, &mut roles);

    assert!(roles.iter().any(|(r, _)| *r == Role::Toolbar));
    assert!(roles.iter().any(|(r, _)| *r == Role::List));
    assert!(roles.iter().any(|(r, _)| *r == Role::TextInput || *r == Role::MultilineTextInput), "composer should be accessible");
    assert!(roles.iter().any(|(r, _)| *r == Role::StatusBar));
    assert!(roles.iter().any(|(r, l)| *r == Role::Panel && l.as_deref() == Some("Mail shell")));
    assert!(roles.iter().any(|(r, l)| *r == Role::StatusBar && l.as_deref() == Some("Status bar")));
}
