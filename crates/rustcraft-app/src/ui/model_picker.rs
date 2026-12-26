//! Model picker: recent groups, provider groupings, live search, Free badges, selection.

use etui::core::color::Color;
use etui::core::geometry::Edges;
use etui::widgets::{Column, Label, Panel, ScrollView, SizedBox, TextInput, WidgetNode};

use super::model_row::{model_row, ModelRow};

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
    /// Active (keyboard-focused) row index within `visible_models()`.
    pub active: usize,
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

    #[must_use]
    pub fn visible_models(&self) -> Vec<&ModelEntry> {
        self.models.iter().filter(|m| self.matches(m)).collect()
    }

    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
        let len = self.visible_models().len();
        if len == 0 { self.active = 0; } else { self.active = self.active.min(len - 1); }
    }

    pub fn move_active(&mut self, delta: isize) {
        let len = self.visible_models().len();
        if len == 0 { self.active = 0; return; }
        let cur = self.active.min(len - 1) as isize;
        let next = (cur + delta).clamp(0, (len as isize) - 1) as usize;
        self.active = next;
    }

    pub fn select_active(&mut self) {
        let key = self.visible_models().get(self.active).map(|m| m.key.clone());
        if let Some(key) = key { self.selected_key = Some(key); }
    }

    #[must_use]
    pub fn active_key(&self) -> Option<&str> {
        self.visible_models().get(self.active).map(|m| m.key.as_str())
    }
}

/// Builds the model picker view.
#[must_use]
pub fn model_picker(state: &ModelPickerState) -> WidgetNode {
    let mut search = TextInput::new().placeholder("Search models...");
    search.set_text(&state.query);

    let visible = state.visible_models();
    let active_key = visible.get(state.active.min(visible.len().saturating_sub(1))).map(|m| m.key.as_str());

    let mut recent = WidgetNode::new(Column::new(4.0)).child(WidgetNode::new(Label::new("Recent")));
    let mut recent_count = 0usize;
    for m in visible.iter().copied().filter(|m| m.is_recent) {
        recent_count += 1;
        recent = recent.child(selectable_row(m, state.selected_key.as_deref(), active_key));
    }
    if recent_count == 0 {
        recent = recent.child(WidgetNode::new(Label::new("No recent models").with_color(Color::rgb(120, 120, 120))));
    }

    let mut providers: Vec<String> = Vec::new();
    for m in visible.iter().copied() {
        if !providers.iter().any(|p| p == &m.provider) {
            providers.push(m.provider.clone());
        }
    }

    let mut groups = WidgetNode::new(Column::new(8.0));
    for provider in providers {
        let mut group = WidgetNode::new(Column::new(4.0))
            .child(WidgetNode::new(Label::new(provider.clone()).with_color(Color::rgb(90, 90, 90))));
        for m in visible.iter().copied().filter(|m| m.provider == provider) {
            group = group.child(selectable_row(m, state.selected_key.as_deref(), active_key));
        }
        groups = groups.child(group);
    }

    if visible.is_empty() {
        groups = groups.child(WidgetNode::new(Label::new("No models match").with_color(Color::rgb(120, 120, 120))));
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

fn selectable_row(model: &ModelEntry, selected: Option<&str>, active: Option<&str>) -> WidgetNode {
    let is_selected = selected == Some(model.key.as_str());
    let is_active = active == Some(model.key.as_str());
    let mut row = ModelRow::model(&model.key, &model.name)
        .detail(&model.provider)
        .selected(is_selected)
        .active(is_active);
    if model.is_free {
        row = row.badge("Free");
    }
    model_row(&row)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_state() -> ModelPickerState {
        ModelPickerState {
            query: String::new(),
            selected_key: None,
            active: 0,
            models: vec![
                ModelEntry { provider: "OpenAI".into(), name: "gpt-4.1".into(), key: "openai/gpt-4.1".into(), is_free: false, is_recent: true },
                ModelEntry { provider: "OpenAI".into(), name: "gpt-4o-mini".into(), key: "openai/gpt-4o-mini".into(), is_free: true, is_recent: false },
                ModelEntry { provider: "Anthropic".into(), name: "claude".into(), key: "anthropic/claude".into(), is_free: false, is_recent: false },
            ],
        }
    }

    #[test]
    fn keyboard_nav_and_select_active() {
        let mut s = sample_state();
        assert_eq!(s.active_key(), Some("openai/gpt-4.1"));
        s.move_active(1);
        assert_eq!(s.active_key(), Some("openai/gpt-4o-mini"));
        s.select_active();
        assert_eq!(s.selected_key.as_deref(), Some("openai/gpt-4o-mini"));
        s.move_active(-10);
        assert_eq!(s.active_key(), Some("openai/gpt-4.1"));
    }

    #[test]
    fn query_filters_visible_models() {
        let mut s = sample_state();
        s.set_query("claude");
        let visible = s.visible_models();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].key, "anthropic/claude");
    }
}
