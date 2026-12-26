//! Chat panel: message rendering, activity logs, and send input.

use etui::widgets::{
    AlignItems, Border, Button, Column, Flex, Justify, Label, Panel, ScrollView, SizedBox,
    TextInput, WidgetNode,
};
use etui::core::color::Color;
use etui::core::geometry::Edges;

/// A chat message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMessage {
    pub role: String,
    pub text: String,
}

/// An activity log entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityEntry {
    pub text: String,
}

/// State for the chat panel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChatPanelState {
    pub messages: Vec<ChatMessage>,
    pub activity: Vec<ActivityEntry>,
    pub draft: String,
}

/// Builds the chat panel view.
#[must_use]
pub fn chat_panel(state: &ChatPanelState) -> WidgetNode {
    let mut messages = WidgetNode::new(Column::new(6.0));
    for msg in &state.messages {
        messages = messages.child(
            WidgetNode::new(
                Panel::new()
                    .padding(Edges::all(8.0))
                    .background(Color::rgb(245, 245, 245))
                    .border(Border::new(1.0, Color::rgb(220, 220, 220)))
                    .radius(6.0)
                    .accessible_label(format!("{} message", msg.role)),
            )
            .child(
                WidgetNode::new(Column::new(4.0))
                    .child(WidgetNode::new(Label::new(format!("{}:", msg.role))))
                    .child(WidgetNode::new(Label::new(msg.text.clone()).with_wrap(true))),
            ),
        );
    }

    let mut activity = WidgetNode::new(Column::new(4.0));
    for entry in &state.activity {
        activity = activity.child(WidgetNode::new(Label::new(entry.text.clone()).with_wrap(true)));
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
                    WidgetNode::new(ScrollView::new()).child(messages),
                ),
            )
            .child(WidgetNode::new(Label::new("Activity")))
            .child(
                WidgetNode::new(SizedBox::height(100.0)).child(
                    WidgetNode::new(ScrollView::new()).child(activity),
                ),
            )
            .child(WidgetNode::new(input))
            .child(send_row),
    )
}
