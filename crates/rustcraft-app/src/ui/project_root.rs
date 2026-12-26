//! Project root display: link chat to a filesystem path.

use std::path::PathBuf;

use etui::core::color::Color;
use etui::core::geometry::Edges;
use etui::widgets::{Border, Button, Label, Panel, Row, WidgetNode};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectRootState {
    pub path: Option<PathBuf>,
}

impl ProjectRootState {
    #[must_use]
    pub fn label(&self) -> String {
        match &self.path {
            Some(path) => format!("Project: {}", path.display()),
            None => "Project: (none)".to_string(),
        }
    }
}

/// Displays the active project root and an action to link/change it.
#[must_use]
pub fn project_root_display(state: &ProjectRootState) -> WidgetNode {
    WidgetNode::new(
        Panel::new()
            .padding(Edges::all(8.0))
            .background(Color::rgb(248, 250, 252))
            .border(Border::new(1.0, Color::rgb(226, 232, 240)))
            .radius(4.0)
            .accessible_label("Project root"),
    )
    .child(
        WidgetNode::new(Row::new(8.0))
            .child(WidgetNode::new(Label::new(state.label()).with_wrap(true)))
            .child(WidgetNode::new(Button::new(if state.path.is_some() {
                "Change"
            } else {
                "Link Project"
            }))),
    )
}
