//! Mail shell example: the composer is migrated to `OpenWriteEditor`.
//!
//! - The `.etui` markup declares `<open-write-editor text="" />` for the composer.
//! - The Rust side builds the same shell with `OpenWriteEditor`.
//! - `open-write-editor` requires host construction (it is a stateful editor),
//!   so the `.etui` is parsed/validated here and the Rust tree is laid out.

use etui::core::color::Color;
use etui::core::geometry::{Constraints, Edges, Point, Rect, Size};
use etui::render::text::SimpleTextSystem;
use etui::widgets::{
    AlignItems, Border, Button, Column, Flex, Justify, Label, LayoutCtx, List, MeasureCtx, Panel,
    ScrollView, SizedBox, SplitPane, Theme, Toolbar, WidgetNode, WidgetTree,
};
use etui_openwrite::OpenWriteEditor;
use etui_markup::{parse, Registry};

const VIEWPORT: Size = Size {
    width: 1000.0,
    height: 900.0,
};

fn build_in_rust() -> WidgetNode {
    let header = WidgetNode::new(
        Panel::new()
            .background(Color::rgb(232, 232, 232))
            .border(Border::new(1.0, Color::rgb(192, 192, 192)))
            .radius(0.0)
            .padding(Edges::all(8.0)),
    )
    .child(
        WidgetNode::new(Flex::row().justify(Justify::SpaceBetween).align(AlignItems::Center))
            .child(WidgetNode::new(
                Label::new("SparkPC Mail").with_font_size(20.0),
            ))
            .child(WidgetNode::new(Button::new("Compose"))),
    );

    let toolbar = WidgetNode::new(Toolbar::new().spacing(6.0))
        .child(WidgetNode::new(Button::new("Reply")))
        .child(WidgetNode::new(Button::new("Forward")))
        .child(WidgetNode::new(Button::new("Delete")))
        .child(WidgetNode::new(Button::new("Archive")));

    let mut sidebar = WidgetNode::new(List::new().spacing(2.0));
    for folder in ["Inbox", "Drafts", "Sent", "Archive", "Trash"] {
        sidebar = sidebar.child(WidgetNode::new(Label::new(folder)));
    }

    let messages = WidgetNode::new(List::new().spacing(2.0))
        .child(WidgetNode::new(Label::new("Message 1")))
        .child(WidgetNode::new(Label::new("Message 2")));

    let reading = WidgetNode::new(ScrollView::new()).child(
        WidgetNode::new(Column::new(6.0))
            .child(WidgetNode::new(
                Label::new("Subject: Welcome to ETUI").with_font_size(18.0),
            ))
            .child(WidgetNode::new(Label::new(
                "From: ETUI <hello@etui.dev>",
            )))
            .child(WidgetNode::new(
                Label::new(
                    "ETUI is a pure-Rust desktop UI framework. This reading pane is a scroll view.",
                )
                .with_wrap(true),
            )),
    );

    let message_area = WidgetNode::new(
        SplitPane::new()
            .fraction(0.4)
            .divider(6.0)
            .min_sizes(100.0, 200.0)
            .resizable(true),
    )
    .child(messages)
    .child(reading);

    let body = WidgetNode::new(
        SplitPane::new()
            .fraction(0.22)
            .divider(6.0)
            .min_sizes(100.0, 200.0)
            .resizable(true),
    )
    .child(sidebar)
    .child(message_area);

    // Composer migrated to OpenWriteEditor (rich text, IME, undo/redo, clipboard).
    let composer = WidgetNode::new(
        Panel::new()
            .background(Color::rgb(232, 232, 232))
            .border(Border::new(1.0, Color::rgb(192, 192, 192)))
            .radius(0.0)
            .padding(Edges::all(8.0)),
    )
    .child(
        WidgetNode::new(Column::new(6.0))
            .child(WidgetNode::new(Label::new("Compose")))
            .child(WidgetNode::new(
                OpenWriteEditor::from_text("").expect("openwrite editor"),
            ))
            .child(
                WidgetNode::new(Flex::row().justify(Justify::End).spacing(8.0))
                    .child(WidgetNode::new(Button::new("Attach")))
                    .child(WidgetNode::new(Button::new("Send"))),
            ),
    );

    let status = WidgetNode::new(
        Panel::new()
            .background(Color::rgb(232, 232, 232))
            .border(Border::new(1.0, Color::rgb(192, 192, 192)))
            .radius(0.0)
            .padding(Edges::all(8.0)),
    )
    .child(WidgetNode::new(Label::new("3 unread · Connected")));

    WidgetNode::new(
        Panel::new()
            .padding(Edges::all(0.0))
            .background(Color::rgb(245, 245, 245)),
    )
    .child(
        WidgetNode::new(Column::new(0.0))
            .child(header)
            .child(toolbar)
            .child(WidgetNode::new(SizedBox::height(500.0)).child(body))
            .child(composer)
            .child(status),
    )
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

fn count_nodes(node: &WidgetNode) -> usize {
    1 + node.children().iter().map(count_nodes).sum::<usize>()
}

fn main() {
    // .etui side: markup declares the OpenWrite composer.
    let markup = include_str!("mail_shell.etui");
    let parsed = parse(markup);
    assert!(parsed.is_ok(), "parse errors: {:?}", parsed.errors);
    let registry = Registry::builtin();
    assert!(registry.contains("open-write-editor"));
    assert!(
        markup.contains("<open-write-editor"),
        ".etui composer must use open-write-editor"
    );

    // Rust side: composer is an OpenWriteEditor.
    let mut tree = WidgetTree::new(build_in_rust());
    layout(&mut tree);
    let nodes = count_nodes(tree.root());
    assert!(nodes > 10, "mail shell should have substantial widget tree");

    println!("Mail shell composer migration:");
    println!("  .etui declares: <open-write-editor text=\"\" />");
    println!("  Rust builds:   OpenWriteEditor::from_text(\"\")");
    println!("  widget nodes:  {nodes}");
}

#[test]
fn composer_uses_open_write_editor() {
    // .etui markup declares the OpenWrite editor.
    let markup = include_str!("mail_shell.etui");
    let parsed = parse(markup);
    assert!(parsed.is_ok(), "parse errors: {:?}", parsed.errors);
    assert!(markup.contains("<open-write-editor"));

    // Registry knows the element.
    let registry = Registry::builtin();
    let def = registry.element("open-write-editor").expect("registered");
    assert_eq!(def.name, "open-write-editor");

    // Rust-built shell lays out with an OpenWriteEditor composer.
    let mut tree = WidgetTree::new(build_in_rust());
    layout(&mut tree);
    assert!(count_nodes(tree.root()) > 10);
}