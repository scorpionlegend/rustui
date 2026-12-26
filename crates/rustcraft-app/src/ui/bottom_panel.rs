//! Bottom panel: tabbed interface (Output/Problems/Tests/Git/Terminal/Debug).

use etui::widgets::{Column, Label, Panel, ScrollView, SizedBox, Tabs, WidgetNode};
use etui::core::geometry::Edges;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BottomPanelState {
    pub selected: usize,
    pub output: Vec<String>,
    pub problems: Vec<String>,
    pub tests: Vec<String>,
    pub git: Vec<String>,
    pub terminal: Vec<String>,
    pub debug: Vec<String>,
}

fn lines_panel(lines: &[String], empty: &str) -> WidgetNode {
    let mut col = WidgetNode::new(Column::new(4.0));
    if lines.is_empty() {
        col = col.child(WidgetNode::new(Label::new(empty)));
    } else {
        for line in lines {
            col = col.child(WidgetNode::new(Label::new(line.clone()).with_wrap(true)));
        }
    }
    WidgetNode::new(SizedBox::height(160.0)).child(WidgetNode::new(ScrollView::new()).child(col))
}

/// Builds the bottom panel view.
#[must_use]
pub fn bottom_panel(state: &BottomPanelState) -> WidgetNode {
    let tabs = Tabs::new(vec![
        "Output".to_string(),
        "Problems".to_string(),
        "Tests".to_string(),
        "Git".to_string(),
        "Terminal".to_string(),
        "Debug".to_string(),
    ])
    .selected(state.selected);

    WidgetNode::new(Panel::new().padding(Edges::all(8.0)).accessible_label("Bottom panel"))
        .child(WidgetNode::new(tabs))
        .child(match state.selected {
            0 => lines_panel(&state.output, "No output yet."),
            1 => lines_panel(&state.problems, "No problems."),
            2 => lines_panel(&state.tests, "No tests run."),
            3 => lines_panel(&state.git, "No git changes."),
            4 => lines_panel(&state.terminal, "Terminal not started."),
            _ => lines_panel(&state.debug, "No debug session."),
        })
}
