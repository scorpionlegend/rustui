//! Feature parity: representative interfaces built through `.rui` and through
//! Rust must match in structure, layout, styling, accessibility and behavior.

use std::collections::BTreeSet;

use rustui::core::accessibility::AccessNode;
use rustui::core::color::Color;
use rustui::core::event::{Event, PointerButton, PointerEvent, PointerKind};
use rustui::core::geometry::{Edges, Point, Rect, Size};
use rustui::core::id::WidgetId;
use rustui::core::keyboard::{Key, KeyEvent, KeyState, Modifiers, NamedKey};
use rustui::render::command::{ImageFit, ImageId};
use rustui::render::placeholder::MediaKind;
use rustui::render::scene::Scene;
use rustui::render::text::SimpleTextSystem;
use rustui::widgets::{
    Align, AlignItems, Border, Button, Column, ContextMenu, Dialog, EventServices, Flex,
    FlexDirection, Image, Justify, Label, List, MediaPlaceholder, Menu, MenuItem, Overlay, Panel,
    Popup, Row, ScrollDirection, ScrollView, SizedBox, SplitPane, Stack, Table, Tabs, TextInput,
    Theme, Toolbar, Tree, TreeNode, WidgetNode, WidgetTree,
};
use rustui_rui::{Element, Registry, lower, parse};

const VIEWPORT: Size = Size {
    width: 600.0,
    height: 900.0,
};

const LOGIN: &str = r##"
<window title="Sign in" width="400" height="300">
    <panel padding="12" background="#ffffff" border="#d1d5db" radius="6">
        <column spacing="8" align="stretch">
            <label text="Welcome back" size="28" color="#2563eb" />
            <label wrap="true">Sign in to continue</label>
            <text-input placeholder="Username" value="ada" />
            <text-input placeholder="Password" font-size="16" />
            <row spacing="6" align="center">
                <button label="Sign in" />
                <button enabled="false">Forgot password</button>
            </row>
        </column>
    </panel>
</window>
"##;

fn login() -> WidgetNode {
    let form = WidgetNode::new(Column::new(8.0).align(Align::Stretch))
        .child(WidgetNode::new(
            Label::new("Welcome back")
                .with_font_size(28.0)
                .with_color(Color::rgb(37, 99, 235)),
        ))
        .child(WidgetNode::new(
            Label::new("Sign in to continue").with_wrap(true),
        ))
        .child(WidgetNode::new({
            let mut input = TextInput::new().placeholder("Username");
            input.set_text("ada");
            input
        }))
        .child(WidgetNode::new(
            TextInput::new().placeholder("Password").font_size(16.0),
        ))
        .child(
            WidgetNode::new(Row::new(6.0).align(Align::Center))
                .child(WidgetNode::new(Button::new("Sign in")))
                .child(WidgetNode::new(
                    Button::new("Forgot password").enabled(false),
                )),
        );
    WidgetNode::new(Panel::new()).child(
        WidgetNode::new(
            Panel::new()
                .padding(Edges::all(12.0))
                .background(Color::WHITE)
                .border(Border::new(1.0, Color::rgb(209, 213, 219)))
                .radius(6.0),
        )
        .child(form),
    )
}

const SHELL: &str = r#"
<column spacing="4">
    <toolbar spacing="4" align="center">
        <button label="Compose" />
        <button label="Reply" />
    </toolbar>
    <sized-box height="200">
        <split-pane fraction="0.3" divider="6" min-first="80" min-second="120" resizable="true">
            <scroll-view direction="vertical" scrollbar="true">
                <tree>
                    <tree-node label="Folders" expanded="true" indent="12">
                        <tree-node label="Inbox" />
                        <tree-node label="Sent" />
                    </tree-node>
                </tree>
            </scroll-view>
            <split-pane direction="vertical">
                <list spacing="2" selected="0">
                    <label text="First message" />
                    <label text="Second message" />
                </list>
                <tabs titles="Preview, Source" selected="1" tab-height="30">
                    <label text="Rendered" />
                    <label text="Raw" />
                </tabs>
            </split-pane>
        </split-pane>
    </sized-box>
    <table columns="2" spacing="4" header-rows="1">
        <label text="Name" />
        <label text="Size" />
        <label text="notes.txt" />
        <label text="4 KB" />
    </table>
</column>
"#;

fn shell() -> WidgetNode {
    let tree = WidgetNode::new(Tree::new()).child(
        WidgetNode::new(TreeNode::new("Folders").expanded(true).indent(12.0))
            .child(WidgetNode::new(TreeNode::new("Inbox")))
            .child(WidgetNode::new(TreeNode::new("Sent"))),
    );
    let mut list = List::new().spacing(2.0);
    list.set_selected(Some(0));
    let messages = WidgetNode::new(list)
        .child(WidgetNode::new(Label::new("First message")))
        .child(WidgetNode::new(Label::new("Second message")));
    let tabs = WidgetNode::new(Tabs::new(["Preview", "Source"]).selected(1).tab_height(30.0))
        .child(WidgetNode::new(Label::new("Rendered")))
        .child(WidgetNode::new(Label::new("Raw")));
    let panes = WidgetNode::new(
        SplitPane::new()
            .fraction(0.3)
            .divider(6.0)
            .min_sizes(80.0, 120.0)
            .resizable(true),
    )
    .child(
        WidgetNode::new(
            ScrollView::new()
                .direction(ScrollDirection::Vertical)
                .scrollbar(true),
        )
        .child(tree),
    )
    .child(
        WidgetNode::new(SplitPane::vertical())
            .child(messages)
            .child(tabs),
    );
    let table = WidgetNode::new(Table::new(2).spacing(4.0).header_rows(1))
        .child(WidgetNode::new(Label::new("Name")))
        .child(WidgetNode::new(Label::new("Size")))
        .child(WidgetNode::new(Label::new("notes.txt")))
        .child(WidgetNode::new(Label::new("4 KB")));
    WidgetNode::new(Column::new(4.0))
        .child(
            WidgetNode::new(Toolbar::new().spacing(4.0).align(AlignItems::Center))
                .child(WidgetNode::new(Button::new("Compose")))
                .child(WidgetNode::new(Button::new("Reply"))),
        )
        .child(WidgetNode::new(SizedBox::height(200.0)).child(panes))
        .child(table)
}

const LAYERS: &str = r##"
<flex direction="column" spacing="6" justify="start" align="start">
    <menu spacing="2">
        <menu-item label="Copy" shortcut="Ctrl+C" />
        <menu-item label="Paste" enabled="false" />
    </menu>
    <context-menu>
        <label text="Right-click me" />
    </context-menu>
    <image image="1" fit="cover" opacity="0.5" />
    <media-placeholder kind="video" width="80" height="40" />
    <sized-box width="200" height="60">
        <stack>
            <label text="Under" />
            <overlay justify="center" align="center" inset="4" scrim="#00000080">
                <label text="Over" />
            </overlay>
        </stack>
    </sized-box>
    <popup open="true" above="true" offset="2">
        <label text="Tip" />
    </popup>
    <dialog title="Confirm" open="true" width="240" height="120">
        <button label="OK" />
    </dialog>
</flex>
"##;

fn layers() -> WidgetNode {
    let menu = WidgetNode::new(Menu::new().spacing(2.0))
        .child(WidgetNode::new(MenuItem::new("Copy").shortcut("Ctrl+C")))
        .child(WidgetNode::new(MenuItem::new("Paste").enabled(false)));
    let stack = WidgetNode::new(Stack::new())
        .child(WidgetNode::new(Label::new("Under")))
        .child(
            WidgetNode::new(
                Overlay::new()
                    .justify(Justify::Center)
                    .align(Align::Center)
                    .inset(Edges::all(4.0))
                    .scrim(Color::rgba(0, 0, 0, 0x80)),
            )
            .child(WidgetNode::new(Label::new("Over"))),
        );
    WidgetNode::new(
        Flex::new(FlexDirection::Column)
            .spacing(6.0)
            .justify(Justify::Start)
            .align(AlignItems::Start),
    )
    .child(menu)
    .child(WidgetNode::new(ContextMenu::new()).child(WidgetNode::new(Label::new("Right-click me"))))
    .child(WidgetNode::new(
        Image::new(ImageId::from_raw(1))
            .with_fit(ImageFit::Cover)
            .with_opacity(0.5),
    ))
    .child(WidgetNode::new(
        MediaPlaceholder::new(MediaKind::Video).with_size(Size::new(80.0, 40.0)),
    ))
    .child(WidgetNode::new(SizedBox::new(Size::new(200.0, 60.0))).child(stack))
    .child(
        WidgetNode::new(Popup::new(Rect::ZERO).open(true).above().offset(2.0))
            .child(WidgetNode::new(Label::new("Tip"))),
    )
    .child(
        WidgetNode::new(Dialog::new("Confirm").open(true).width(240.0).height(120.0))
            .child(WidgetNode::new(Button::new("OK"))),
    )
}

fn from_rui(source: &str) -> WidgetNode {
    let parsed = parse(source);
    assert!(parsed.is_ok(), "parse errors: {:?}", parsed.errors);
    let mut lowered = lower(&parsed.document, &Registry::builtin());
    assert!(lowered.is_ok(), "lower errors: {:?}", lowered.errors);
    assert_eq!(lowered.roots.len(), 1);
    lowered.roots.remove(0)
}

fn layout(tree: &mut WidgetTree) {
    tree.layout(
        &mut SimpleTextSystem::default(),
        &Theme::light(),
        VIEWPORT,
        1.0,
    );
}

fn painted(tree: &mut WidgetTree, theme: &Theme) -> String {
    let mut scene = Scene::new();
    tree.paint(&mut scene, &mut SimpleTextSystem::default(), theme, 1.0);
    assert!(!scene.commands().is_empty());
    format!("{:?}", scene.commands())
}

/// Widget IDs differ between any two trees, so they are blanked out.
fn without_ids(mut node: AccessNode) -> AccessNode {
    node.id = WidgetId::default();
    node.children = node.children.into_iter().map(without_ids).collect();
    node
}

fn rects(node: &WidgetNode, out: &mut Vec<Rect>) {
    out.push(node.rect());
    for child in node.children() {
        rects(child, out);
    }
}

/// Everything observable about a tree: structure and accessibility, layout,
/// focus, and painting in both themes.
fn snapshot(tree: &mut WidgetTree) -> Vec<String> {
    let mut layout_rects = Vec::new();
    rects(tree.root(), &mut layout_rects);
    let focus = tree.focused().and_then(|id| tree.root().path_to(id));
    vec![
        format!("{:?}", without_ids(tree.accessibility_tree())),
        format!("{layout_rects:?}"),
        format!("{focus:?}"),
        painted(tree, &Theme::light()),
        painted(tree, &Theme::dark()),
    ]
}

/// Keyboard traversal and typing, then a click on every widget.
fn script(tree: &WidgetTree) -> Vec<Event> {
    let key = |key: Key| Event::Keyboard(KeyEvent::new(key, KeyState::Pressed, Modifiers::default()));
    let mut events = Vec::new();
    for _ in 0..12 {
        events.push(key(Key::Named(NamedKey::Tab)));
        events.push(Event::Text("x".into()));
        events.push(key(Key::Named(NamedKey::ArrowRight)));
        events.push(key(Key::Named(NamedKey::ArrowDown)));
        events.push(key(Key::Named(NamedKey::Enter)));
    }
    let mut targets = Vec::new();
    rects(tree.root(), &mut targets);
    for rect in targets {
        let center = Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        for kind in [PointerKind::Move, PointerKind::Down, PointerKind::Up] {
            events.push(Event::Pointer(
                PointerEvent::new(center, kind).with_button(PointerButton::Primary),
            ));
        }
    }
    events
}

fn assert_parity(source: &str, rust: WidgetNode) {
    let mut markup = WidgetTree::new(from_rui(source));
    let mut code = WidgetTree::new(rust);
    layout(&mut markup);
    layout(&mut code);
    let initial = snapshot(&mut markup);
    assert_eq!(initial, snapshot(&mut code), "before any input");

    let mut handled = 0;
    for (step, event) in script(&markup).iter().enumerate() {
        let a = markup.dispatch(event, &mut EventServices::new());
        let b = code.dispatch(event, &mut EventServices::new());
        handled += usize::from(a.handled);
        assert_eq!(a, b, "outcome of step {step}: {event:?}");
        layout(&mut markup);
        layout(&mut code);
        assert_eq!(
            snapshot(&mut markup),
            snapshot(&mut code),
            "after step {step}: {event:?}"
        );
    }
    assert!(handled > 0, "the script exercised no behavior");
}

#[test]
fn login_form_matches() {
    assert_parity(LOGIN, login());
}

#[test]
fn application_shell_matches() {
    assert_parity(SHELL, shell());
}

#[test]
fn menus_media_and_layers_match() {
    assert_parity(LAYERS, layers());
}

#[test]
fn a_difference_is_detected() {
    let mut markup = WidgetTree::new(from_rui(r#"<button label="Send" />"#));
    let mut code = WidgetTree::new(WidgetNode::new(Button::new("Send").enabled(false)));
    layout(&mut markup);
    layout(&mut code);
    assert_ne!(snapshot(&mut markup), snapshot(&mut code));
}

#[test]
fn every_element_markup_can_build_is_covered() {
    fn names(element: &Element, out: &mut BTreeSet<String>) {
        out.insert(element.name.clone());
        element.elements().for_each(|child| names(child, out));
    }
    let mut covered = BTreeSet::new();
    for source in [LOGIN, SHELL, LAYERS] {
        parse(source)
            .document
            .elements()
            .for_each(|element| names(element, &mut covered));
    }
    let needs_rust = ["virtual-list", "drop-target", "open-write-editor"];
    let missing: Vec<&str> = Registry::builtin()
        .elements()
        .iter()
        .map(|element| element.name)
        .filter(|name| !needs_rust.contains(name) && !covered.contains(*name))
        .collect();
    assert!(missing.is_empty(), "no parity coverage for {missing:?}");
}
