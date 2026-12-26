//! Git panel: repo browsing, file tree, authenticated cloning.

use etui::core::color::Color;
use etui::core::geometry::Edges;
use etui::widgets::{Border, Button, Column, Label, Panel, Row, ScrollView, SizedBox, TextInput, WidgetNode};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileTreeEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub depth: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GitPanelState {
    pub repo_path: String,
    pub clone_url: String,
    pub status: String,
    pub entries: Vec<FileTreeEntry>,
    pub selected_path: Option<String>,
}

/// Builds the Git panel view.
#[must_use]
pub fn git_panel(state: &GitPanelState) -> WidgetNode {
    let mut repo_input = TextInput::new().placeholder("Repository path...");
    repo_input.set_text(&state.repo_path);
    let mut clone_input = TextInput::new().placeholder("https://github.com/org/repo.git");
    clone_input.set_text(&state.clone_url);

    let mut tree = WidgetNode::new(Column::new(2.0));
    if state.entries.is_empty() {
        tree = tree.child(WidgetNode::new(Label::new("No repository loaded").with_color(Color::rgb(120, 120, 120))));
    } else {
        for entry in &state.entries {
            let indent = "  ".repeat(entry.depth);
            let icon = if entry.is_dir { "[D]" } else { "[F]" };
            let selected = state.selected_path.as_deref() == Some(entry.path.as_str());
            let label = format!("{indent}{icon} {}", entry.name);
            tree = tree.child(
                WidgetNode::new(
                    Panel::new()
                        .padding(Edges::new(2.0, 4.0, 2.0, 4.0))
                        .background(if selected { Color::rgb(219, 234, 254) } else { Color::rgba(0, 0, 0, 0) })
                        .accessible_label(entry.path.clone()),
                )
                .child(WidgetNode::new(Label::new(label))),
            );
        }
    }

    WidgetNode::new(Panel::new().padding(Edges::all(8.0)).accessible_label("Git panel")).child(
        WidgetNode::new(Column::new(8.0))
            .child(WidgetNode::new(Label::new("Git")))
            .child(WidgetNode::new(Label::new("Repository")))
            .child(WidgetNode::new(repo_input))
            .child(WidgetNode::new(Row::new(8.0)).child(WidgetNode::new(Button::new("Open"))).child(WidgetNode::new(Button::new("Refresh"))))
            .child(WidgetNode::new(Label::new("Clone URL")))
            .child(WidgetNode::new(clone_input))
            .child(WidgetNode::new(Button::new("Clone")))
            .child(WidgetNode::new(Label::new(if state.status.is_empty() { "Status: idle".to_string() } else { format!("Status: {}", state.status) }).with_color(Color::rgb(90, 90, 90))))
            .child(WidgetNode::new(Label::new("Files")))
            .child(WidgetNode::new(SizedBox::height(260.0)).child(WidgetNode::new(ScrollView::new()).child(tree))),
    )
}
