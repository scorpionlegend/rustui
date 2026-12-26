//! Bottom panel: tabbed interface (Output/Problems/Tests/Git/Terminal/Debug).

use etui::widgets::{Button, Column, Label, Panel, Row, ScrollView, SizedBox, Tabs, WidgetNode};
use etui::core::color::Color;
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

impl BottomPanelState {
    pub fn select_tab(&mut self, index: usize) { self.selected = index.min(5); }
    pub fn tab_titles() -> [&'static str; 6] { ["Output", "Problems", "Tests", "Git", "Terminal", "Debug"] }
    pub fn tab_labels() -> [&'static str; 6] { ["▤ Output", "⚠ Problems", "✓ Tests", "⎇ Git", ">_ Terminal", "🐞 Debug"] }
}

fn lines_panel(lines: &[String], empty: &str) -> WidgetNode {
    let mut col = WidgetNode::new(Column::new(4.0));
    if lines.is_empty() {
        col = col.child(WidgetNode::new(Label::new(empty).with_color(Color::rgb(107, 114, 128))));
    } else {
        for line in lines {
            col = col.child(WidgetNode::new(Label::new(line.clone()).with_wrap(true)));
        }
    }
    WidgetNode::new(SizedBox::height(160.0)).child(WidgetNode::new(ScrollView::new()).child(col))
}

fn problems_panel(lines: &[String]) -> WidgetNode {
    let mut col = WidgetNode::new(Column::new(4.0));
    if lines.is_empty() {
        col = col.child(WidgetNode::new(Label::new("No problems detected.").with_color(Color::rgb(107, 114, 128))));
    } else {
        for line in lines {
            let (color, prefix) = if line.to_lowercase().contains("error") {
                (Color::rgb(185, 28, 28), "Error: ")
            } else if line.to_lowercase().contains("warn") {
                (Color::rgb(161, 98, 7), "Warning: ")
            } else {
                (Color::rgb(55, 65, 81), "Info: ")
            };
            let text = if line.starts_with("Error:") || line.starts_with("Warning:") || line.starts_with("Info:") { line.clone() } else { format!("{prefix}{line}") };
            col = col.child(WidgetNode::new(Label::new(text).with_color(color).with_wrap(true)));
        }
    }
    WidgetNode::new(SizedBox::height(160.0)).child(WidgetNode::new(ScrollView::new()).child(col))
}

fn tests_panel(lines: &[String]) -> WidgetNode {
    let passed = lines.iter().filter(|l| l.to_lowercase().contains("pass")).count();
    let failed = lines.iter().filter(|l| l.to_lowercase().contains("fail")).count();
    let summary = if lines.is_empty() { "No tests run.".to_string() } else { format!("{} results • {} passed • {} failed", lines.len(), passed, failed) };
    let mut col = WidgetNode::new(Column::new(6.0))
        .child(WidgetNode::new(Label::new(summary).with_color(if failed > 0 { Color::rgb(185, 28, 28) } else { Color::rgb(55, 65, 81) })));
    for line in lines {
        let color = if line.to_lowercase().contains("fail") { Color::rgb(185, 28, 28) } else if line.to_lowercase().contains("pass") { Color::rgb(22, 101, 52) } else { Color::rgb(55, 65, 81) };
        col = col.child(WidgetNode::new(Label::new(line.clone()).with_color(color).with_wrap(true)));
    }
    WidgetNode::new(SizedBox::height(160.0)).child(WidgetNode::new(ScrollView::new()).child(col))
}

fn terminal_panel(lines: &[String]) -> WidgetNode {
    let mut col = WidgetNode::new(Column::new(4.0));
    if lines.is_empty() {
        col = col.child(WidgetNode::new(Label::new("Terminal not started.").with_color(Color::rgb(107, 114, 128))));
        col = col.child(WidgetNode::new(Label::new("$ ").with_color(Color::rgb(55, 65, 81))));
    } else {
        for line in lines {
            let text = if line.starts_with('$') || line.starts_with("> ") { line.clone() } else { format!("$ {line}") };
            col = col.child(WidgetNode::new(Label::new(text).with_wrap(true)));
        }
    }
    WidgetNode::new(SizedBox::height(160.0)).child(WidgetNode::new(ScrollView::new()).child(col))
}

fn debug_panel(lines: &[String]) -> WidgetNode {
    let mut col = WidgetNode::new(Column::new(4.0))
        .child(WidgetNode::new(Label::new(if lines.is_empty() { "No debug session." } else { "Debug session" }).with_color(Color::rgb(55, 65, 81))));
    for line in lines {
        col = col.child(WidgetNode::new(Label::new(line.clone()).with_wrap(true)));
    }
    WidgetNode::new(SizedBox::height(160.0)).child(WidgetNode::new(ScrollView::new()).child(col))
}

/// Builds the bottom panel view.
#[must_use]
pub fn bottom_panel(state: &BottomPanelState) -> WidgetNode {
    let titles = BottomPanelState::tab_titles();
    let labels = BottomPanelState::tab_labels();
    let tabs = Tabs::new(labels.iter().map(|s| (*s).to_string()).collect::<Vec<String>>()).selected(state.selected);
    let active = titles.get(state.selected).copied().unwrap_or("Output");
    let count = match state.selected {
        0 => state.output.len(),
        1 => state.problems.len(),
        2 => state.tests.len(),
        3 => state.git.len(),
        4 => state.terminal.len(),
        _ => state.debug.len(),
    };
    let header = WidgetNode::new(Row::new(8.0))
        .child(WidgetNode::new(Label::new(format!("{active} ({count})"))))
        .child(WidgetNode::new(Button::new("Clear")));

    WidgetNode::new(Panel::new().padding(Edges::all(8.0)).accessible_label("Bottom panel"))
        .child(WidgetNode::new(tabs))
        .child(header)
        .child(match state.selected {
            0 => lines_panel(&state.output, "No output yet."),
            1 => problems_panel(&state.problems),
            2 => tests_panel(&state.tests),
            3 => lines_panel(&state.git, "No git changes."),
            4 => terminal_panel(&state.terminal),
            _ => debug_panel(&state.debug),
        })
}
