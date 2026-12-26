//! ModelRow component for model pickers/lists.

use etui::core::color::Color;
use etui::core::geometry::Edges;
use etui::widgets::{Border, Label, Panel, Row, WidgetNode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelRowKind {
    Heading = 0,
    Model = 1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelRow {
    pub kind: ModelRowKind,
    pub key: String,
    pub label: String,
    pub detail: String,
    pub badge: Option<String>,
    pub selected: bool,
}

impl ModelRow {
    #[must_use]
    pub fn heading(label: impl Into<String>) -> Self {
        Self {
            kind: ModelRowKind::Heading,
            key: String::new(),
            label: label.into(),
            detail: String::new(),
            badge: None,
            selected: false,
        }
    }

    #[must_use]
    pub fn model(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            kind: ModelRowKind::Model,
            key: key.into(),
            label: label.into(),
            detail: String::new(),
            badge: None,
            selected: false,
        }
    }

    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// Renders a ModelRow.
#[must_use]
pub fn model_row(row: &ModelRow) -> WidgetNode {
    match row.kind {
        ModelRowKind::Heading => WidgetNode::new(
            Panel::new().padding(Edges::new(6.0, 4.0, 2.0, 4.0)),
        )
        .child(WidgetNode::new(Label::new(row.label.clone()).with_color(Color::rgb(90, 90, 90)))),
        ModelRowKind::Model => {
            let mut r = WidgetNode::new(Row::new(8.0))
                .child(WidgetNode::new(Label::new(row.label.clone())))
                .child(WidgetNode::new(Label::new(row.detail.clone()).with_color(Color::rgb(120, 120, 120))));
            if let Some(badge) = &row.badge {
                r = r.child(
                    WidgetNode::new(
                        Panel::new()
                            .padding(Edges::new(2.0, 6.0, 2.0, 6.0))
                            .background(Color::rgb(220, 252, 231))
                            .border(Border::new(1.0, Color::rgb(134, 239, 172)))
                            .radius(10.0),
                    )
                    .child(WidgetNode::new(Label::new(badge.clone()).with_color(Color::rgb(22, 101, 52)))),
                );
            }
            WidgetNode::new(
                Panel::new()
                    .padding(Edges::all(6.0))
                    .background(if row.selected { Color::rgb(219, 234, 254) } else { Color::rgb(255, 255, 255) })
                    .border(Border::new(1.0, if row.selected { Color::rgb(96, 165, 250) } else { Color::rgb(229, 231, 235) }))
                    .radius(4.0)
                    .accessible_label(if row.selected { format!("{} selected", row.label) } else { row.label.clone() }),
            )
            .child(r)
        }
    }
}
