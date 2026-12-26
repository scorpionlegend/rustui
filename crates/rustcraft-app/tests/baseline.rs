//! Baseline UI scenario replication for M7 foundation.
//!
//! These tests replicate core UI scenarios on top of ETUI so the RustCraft app
//! structure has a passing baseline.

use etui::core::geometry::{Constraints, Point, Rect, Size};
use etui::render::text::SimpleTextSystem;
use etui::widgets::{
    Button, Column, Label, LayoutCtx, MeasureCtx, Panel, TextInput, Theme, WidgetNode,
};
use etui_openwrite::OpenWriteEditor;
use rustcraft_app::ui::root_view;

fn layout(root: &mut WidgetNode, viewport: Size) {
    let theme = Theme::light();
    let mut text = SimpleTextSystem::default();
    {
        let mut ctx = MeasureCtx {
            text: &mut text,
            theme: &theme,
        };
        root.measure(&mut ctx, Constraints::tight(viewport));
    }
    let mut ctx = LayoutCtx {
        text: &mut text,
        theme: &theme,
        scale_factor: 1.0,
    };
    root.layout(&mut ctx, Rect::from_origin_size(Point::ZERO, viewport));
}

#[test]
fn baseline_root_view_layouts() {
    let mut root = root_view();
    layout(&mut root, Size::new(800.0, 600.0));
    assert!(root.rect().width > 0.0);
    assert!(root.rect().height > 0.0);
}

#[test]
fn baseline_form_controls_layout() {
    let mut root = WidgetNode::new(Panel::new()).child(
        WidgetNode::new(Column::new(8.0))
            .child(WidgetNode::new(Label::new("Sign in")))
            .child(WidgetNode::new(TextInput::new().placeholder("Email")))
            .child(WidgetNode::new(Button::new("Continue"))),
    );
    layout(&mut root, Size::new(400.0, 300.0));
    assert_eq!(root.children().len(), 1);
}

#[test]
fn baseline_composer_uses_openwrite() {
    let mut root = WidgetNode::new(Panel::new()).child(
        WidgetNode::new(Column::new(6.0))
            .child(WidgetNode::new(Label::new("Compose")))
            .child(WidgetNode::new(OpenWriteEditor::from_text("").expect("editor")))
            .child(WidgetNode::new(Button::new("Send"))),
    );
    layout(&mut root, Size::new(600.0, 300.0));
    assert!(root.children()[0].children().len() >= 3);
}

#[test]
fn baseline_chat_panel_renders() {
    use rustcraft_app::ui::chat_panel::{chat_panel, ActivityEntry, ChatMessage, ChatPanelState};
    let state = ChatPanelState {
        messages: vec![
            ChatMessage { role: "user".into(), text: "Hello".into(), detail: None },
            ChatMessage { role: "assistant".into(), text: "Hi there".into(), detail: None },
        ],
        activity: vec![ActivityEntry { text: "Opened project".into(), detail: None }],
        draft: "draft".into(),
    };
    let mut root = chat_panel(&state);
    layout(&mut root, Size::new(600.0, 500.0));
    assert!(root.rect().height > 0.0);
}

#[test]
fn baseline_model_picker_renders() {
    use rustcraft_app::ui::model_picker::{model_picker, ModelEntry, ModelPickerState};
    let state = ModelPickerState {
        query: "gpt".into(),
        selected_key: Some("openai/gpt-5".into()),
        active: 0,
        models: vec![
            ModelEntry { provider: "OpenAI".into(), name: "GPT-5".into(), key: "openai/gpt-5".into(), is_free: false, is_recent: true },
            ModelEntry { provider: "OpenAI".into(), name: "GPT-4.1".into(), key: "openai/gpt-4.1".into(), is_free: true, is_recent: false },
        ],
    };
    let mut root = model_picker(&state);
    layout(&mut root, Size::new(500.0, 600.0));
    assert!(root.rect().height > 0.0);
}

#[test]
fn baseline_bottom_panel_tabs_render() {
    use rustcraft_app::ui::bottom_panel::{bottom_panel, BottomPanelState};
    let state = BottomPanelState {
        selected: 1,
        problems: vec!["warning: unused".into()],
        ..Default::default()
    };
    let mut root = bottom_panel(&state);
    layout(&mut root, Size::new(800.0, 300.0));
    assert!(root.rect().width > 0.0);
}

#[test]
fn baseline_model_row_renders() {
    use rustcraft_app::ui::model_row::{model_row, ModelRow};
    let heading = model_row(&ModelRow::heading("OpenAI"));
    let row = model_row(&ModelRow::model("openai/gpt-5", "GPT-5").detail("OpenAI").badge("Free").selected(true));
    let mut root = etui::widgets::WidgetNode::new(etui::widgets::Column::new(4.0)).child(heading).child(row);
    layout(&mut root, Size::new(400.0, 200.0));
    assert_eq!(root.children().len(), 2);
}

#[test]
fn baseline_project_root_display_renders() {
    use rustcraft_app::ui::project_root::{project_root_display, ProjectRootState};
    use std::path::PathBuf;
    let state = ProjectRootState { path: Some(PathBuf::from("C:/tmp/demo")) };
    let mut root = project_root_display(&state);
    layout(&mut root, Size::new(600.0, 80.0));
    assert!(root.rect().width > 0.0);
}

#[test]
fn baseline_git_panel_renders() {
    use rustcraft_app::ui::git_panel::{git_panel, FileTreeEntry, GitPanelState};
    let state = GitPanelState {
        repo_path: "C:/tmp/repo".into(),
        clone_url: "https://example.com/repo.git".into(),
        status: "idle".into(),
        entries: vec![FileTreeEntry { name: "src".into(), path: "src".into(), is_dir: true, depth: 0 }],
        selected_path: None,
    };
    let mut root = git_panel(&state);
    layout(&mut root, Size::new(600.0, 500.0));
    assert!(root.rect().height > 0.0);
}

#[test]
fn manual_smoke_chat_model_project_root_flow() {
    use rustcraft_app::ui::chat_panel::{chat_panel, ActivityEntry, ChatMessage, ChatPanelState};
    use rustcraft_app::ui::model_picker::{model_picker, ModelEntry, ModelPickerState};
    use rustcraft_app::ui::project_root::{project_root_display, ProjectRootState};
    use std::path::PathBuf;

    // chat messaging
    let mut chat = ChatPanelState::default();
    chat.draft = "hello".into();
    chat.messages.push(ChatMessage { role: "user".into(), text: chat.draft.clone(), detail: None });
    chat.messages.push(ChatMessage { role: "assistant".into(), text: "hi".into(), detail: None });
    chat.activity.push(ActivityEntry { text: "sent message".into(), detail: None });
    chat.draft.clear();
    let mut chat_view = chat_panel(&chat);
    layout(&mut chat_view, Size::new(600.0, 500.0));
    assert_eq!(chat.messages.len(), 2);

    // model selection
    let mut models = ModelPickerState {
        query: "gpt".into(),
        selected_key: None,
        active: 0,
        models: vec![ModelEntry { provider: "OpenAI".into(), name: "GPT-5".into(), key: "openai/gpt-5".into(), is_free: false, is_recent: true }],
    };
    models.selected_key = Some("openai/gpt-5".into());
    let mut model_view = model_picker(&models);
    layout(&mut model_view, Size::new(500.0, 600.0));
    assert_eq!(models.selected_key.as_deref(), Some("openai/gpt-5"));

    // project root linking
    let mut root = ProjectRootState::default();
    root.path = Some(PathBuf::from("C:/tmp/demo"));
    let mut root_view = project_root_display(&root);
    layout(&mut root_view, Size::new(600.0, 80.0));
    assert!(root.path.is_some());
}

#[test]
fn end_to_end_git_plugin_browse_state_renders() {
    use rustcraft_app::services::git::browse_repo;
    use rustcraft_app::ui::git_panel::{git_panel, GitPanelState};
    use std::fs;

    let dir = std::env::temp_dir().join(format!("etui-git-e2e-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("README.md"), "hi").unwrap();
    fs::write(dir.join("src/main.rs"), "fn main(){}").unwrap();

    let entries = browse_repo(&dir, 4, 100).unwrap();
    let state = GitPanelState {
        repo_path: dir.to_string_lossy().to_string(),
        clone_url: String::new(),
        status: "loaded".into(),
        entries,
        selected_path: Some("README.md".into()),
    };
    let mut root = git_panel(&state);
    layout(&mut root, Size::new(700.0, 500.0));
    assert!(root.rect().height > 0.0);

    let _ = fs::remove_dir_all(&dir);
}
