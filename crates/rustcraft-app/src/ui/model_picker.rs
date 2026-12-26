//! Model picker: recent groups, provider groupings, live search, Free badges, selection.

use etui::core::color::Color;
use etui::core::geometry::Edges;
use etui::widgets::{Border, Button, Column, Label, Panel, Row, ScrollView, SizedBox, TextInput, WidgetNode};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelEntry {
    pub provider: String,
    pub name: String,
    pub key: String,
    pub is_free: bool,
    pub is_recent: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelPickerState {
    pub query: String,
    pub selected_key: Option<String>,
    pub models: Vec<ModelEntry>,
}

impl ModelPickerState {
    fn matches(&self, model: &ModelEntry) -> bool {
        if self.query.trim().is_empty() {
            return true;
        }
        let q = self.query.to_lowercase();
        model.name.to_lowercase().contains(&q)
            || model.provider.to_lowercase().contains(&q)
            || model.key.to_lowercase().contains(&q)
    }
}

/// Builds the model picker view.
#[must_use]
pub fn model_picker(state: &ModelPickerState) -> WidgetNode {
    let mut search = TextInput::new().placeholder("Search models...");
    search.set_text(&state.query);

    let mut recent = WidgetNode::new(Column::new(4.0)).child(WidgetNode::new(Label::new("Recent")));
    let mut providers: Vec<String> = Vec::new();
    for m in state.models.iter().filter(|m| self_matches(state, m) && m.is_recent) {
        recent = recent.child(model_row(m, state.selected_key.as_deref()));
    }
    if recent.children().len() == 1 {
        recent = recent.child(WidgetNode::new(Label::new("No recent models").with_color(Color::rgb(120, 120, 120))));
    }

    for m in state.models.iter().filter(|m| state.matches(m)) {
        if !providers.iter().any(|p| p == &m.provider) {
            providers.push(m.provider.clone());
        }
    }

    let mut groups = WidgetNode::new(Column::new(8.0));
    for provider in providers {
        let mut group = WidgetNode::new(Column::new(4.0))
            .child(WidgetNode::new(Label::new(provider.clone())));
        for m in state.models.iter().filter(|m| m.provider == provider && state.matches(m)) {
            group = group.child(model_row(m, state.selected_key.as_deref()));
        }
        groups = groups.child(group);
    }

    WidgetNode::new(Panel::new().padding(Edges::all(8.0)).accessible_label("Model picker")).child(
        WidgetNode::new(Column::new(8.0))
            .child(WidgetNode::new(Label::new("Model")))
            .child(WidgetNode::new(search))
            .child(WidgetNode::new(SizedBox::height(120.0)).child(WidgetNode::new(ScrollView::new()).child(recent)))
            .child(WidgetNode::new(Label::new("Providers")))
            .child(WidgetNode::new(SizedBox::height(260.0)).child(WidgetNode::new(ScrollView::new()).child(groups))),
    )
}

fn self_matches(state: &ModelPickerState, m: &ModelEntry) -> bool {
    state.matches(m)
}

fn model_row(model: &ModelEntry, selected: Option<&str>) -> WidgetNode {
    let is_selected = selected == Some(model.key.as_str());
    let mut row = WidgetNode::new(Row::new(8.0))
        .child(WidgetNode::new(Label::new(model.name.clone())))
        .child(WidgetNode::new(Label::new(model.provider.clone()).with_color(Color::rgb(110, 110, 110))));
    if model.is_free {
        row = row.child(
            WidgetNode::new(
                Panel::new()
                    .padding(Edges::new(2.0, 6.0, 2.0, 6.0))
                    .background(Color::rgb(220, 252, 231))
                    .border(Border::new(1.0, Color::rgb(134, 239, 172)))
                    .radius(10.0),
            )
            .child(WidgetNode::new(Label::new("Free").with_color(Color::rgb(22, 101, 52)))),
        );
    }
    if is_selected {
        row = row.child(WidgetNode::new(Label::new("Selected").with_color(Color::rgb(37, 99, 235))));
    }
    // row is clickable in real app; represented as button for now
    WidgetNode::new(Panel::new().padding(Edges::all(4.0)).background(if is_selected {
        Color::rgb(219, 234, 254)
    } else {
        Color::rgb(255, 255, 255)
    }).border(Border::new(1.0, Color::rgb(229, 231, 235))).radius(4.0))
    .child(row)
    .child(WidgetNode::new(Button::new(if is_selected { "Selected" } else { "Select" })))
}
