//! Chat panel: message rendering, activity logs, and send input.

use etui::widgets::{
    AlignItems, Border, Button, Column, Flex, Justify, Label, Panel, Row, ScrollView, SizedBox,
    TextInput, WidgetNode,
};
use etui::core::color::Color;
use etui::core::geometry::Edges;

/// A chat message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMessage {
    pub role: String,
    pub text: String,
    pub detail: Option<String>,
}

impl ChatMessage {
    #[must_use]
    pub fn new(role: impl Into<String>, text: impl Into<String>) -> Self {
        Self { role: role.into(), text: text.into(), detail: None }
    }
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self { self.detail = Some(detail.into()); self }
}

/// An activity log entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityEntry {
    pub text: String,
    pub detail: Option<String>,
}

impl ActivityEntry {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self { Self { text: text.into(), detail: None } }
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self { self.detail = Some(detail.into()); self }
}

/// State for the chat panel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChatPanelState {
    pub messages: Vec<ChatMessage>,
    pub activity: Vec<ActivityEntry>,
    pub draft: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RoleKind { User, Assistant, Activity, System, Other }

fn role_kind(role: &str) -> RoleKind {
    match role.trim().to_lowercase().as_str() {
        "user" | "0" => RoleKind::User,
        "assistant" | "agent" | "1" => RoleKind::Assistant,
        "activity" | "tool" | "3" => RoleKind::Activity,
        "system" => RoleKind::System,
        _ => RoleKind::Other,
    }
}

fn role_label(role: &str) -> &str {
    match role_kind(role) {
        RoleKind::User => "User",
        RoleKind::Assistant => "Assistant",
        RoleKind::Activity => "Activity",
        RoleKind::System => "System",
        RoleKind::Other => role,
    }
}

fn role_colors(role: &str) -> (Color, Color, Color) {
    // (background, border, label)
    match role_kind(role) {
        RoleKind::User => (Color::rgb(219, 234, 254), Color::rgb(147, 197, 253), Color::rgb(30, 64, 175)),
        RoleKind::Assistant => (Color::rgb(243, 244, 246), Color::rgb(209, 213, 219), Color::rgb(55, 65, 81)),
        RoleKind::Activity => (Color::rgb(254, 249, 195), Color::rgb(253, 224, 71), Color::rgb(133, 77, 14)),
        RoleKind::System => (Color::rgb(237, 233, 254), Color::rgb(196, 181, 253), Color::rgb(91, 33, 182)),
        RoleKind::Other => (Color::rgb(245, 245, 245), Color::rgb(220, 220, 220), Color::rgb(75, 85, 99)),
    }
}

/// Builds the chat panel view.
#[must_use]
pub fn chat_panel(state: &ChatPanelState) -> WidgetNode {
    let mut messages = WidgetNode::new(Column::new(8.0));
    for msg in &state.messages {
        let (bg, border, label_color) = role_colors(&msg.role);
        let mut header = WidgetNode::new(Row::new(8.0))
            .child(WidgetNode::new(Label::new(role_label(&msg.role)).with_color(label_color)));
        if let Some(detail) = &msg.detail {
            header = header.child(WidgetNode::new(Label::new(detail.clone()).with_color(Color::rgb(107, 114, 128))));
        }
        let bubble = WidgetNode::new(
            Panel::new()
                .padding(Edges::all(10.0))
                .background(bg)
                .border(Border::new(1.0, border))
                .radius(8.0)
                .accessible_label(format!("{} message", role_label(&msg.role))),
        )
        .child(
            WidgetNode::new(Column::new(4.0))
                .child(header)
                .child(WidgetNode::new(Label::new(msg.text.clone()).with_wrap(true))),
        );

        // align user messages to the right a bit by indenting others? simple: full-width bubbles with color.
        messages = messages.child(bubble);
    }

    let mut activity = WidgetNode::new(Column::new(4.0));
    for entry in &state.activity {
        let mut row = WidgetNode::new(Column::new(2.0))
            .child(WidgetNode::new(Label::new(entry.text.clone()).with_wrap(true).with_color(Color::rgb(75, 85, 99))));
        if let Some(detail) = &entry.detail {
            row = row.child(WidgetNode::new(Label::new(detail.clone()).with_color(Color::rgb(107, 114, 128))));
        }
        activity = activity.child(
            WidgetNode::new(Panel::new().padding(Edges::new(4.0, 6.0, 4.0, 6.0)).background(Color::rgb(249, 250, 251)).radius(4.0)).child(row)
        );
    }

    let mut input = TextInput::new().placeholder("Send a message...");
    input.set_text(&state.draft);

    let send_row = WidgetNode::new(
        Flex::row()
            .justify(Justify::End)
            .align(AlignItems::Center)
            .spacing(8.0),
    )
    .child(WidgetNode::new(Button::new("Send")));

    WidgetNode::new(Panel::new().padding(Edges::all(8.0)).accessible_label("Chat panel")).child(
        WidgetNode::new(Column::new(8.0))
            .child(WidgetNode::new(Label::new("Chat")))
            .child(
                WidgetNode::new(SizedBox::height(260.0)).child(
                    WidgetNode::new(ScrollView::new().stick_to_bottom(true)).child(messages),
                ),
            )
            .child(WidgetNode::new(Label::new("Activity")))
            .child(
                WidgetNode::new(SizedBox::height(100.0)).child(
                    WidgetNode::new(ScrollView::new().stick_to_bottom(true)).child(activity),
                ),
            )
            .child(WidgetNode::new(input))
            .child(send_row),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_colors_distinguish_user_assistant_activity() {
        assert_ne!(role_colors("user"), role_colors("assistant"));
        assert_ne!(role_colors("assistant"), role_colors("activity"));
        assert_eq!(role_label("0"), "User");
        assert_eq!(role_label("1"), "Assistant");
        assert_eq!(role_label("3"), "Activity");
    }
}
