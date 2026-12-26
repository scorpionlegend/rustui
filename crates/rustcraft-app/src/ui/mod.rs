//! UI composition built from ETUI widgets.

pub mod bottom_panel;
pub mod chat_panel;
pub mod git_panel;
pub mod model_picker;
pub mod model_row;
pub mod project_root;

use etui::widgets::{Column, Label, Panel, WidgetNode};

/// Builds a minimal placeholder root view.
#[must_use]
pub fn root_view() -> WidgetNode {
    WidgetNode::new(Panel::new()).child(
        WidgetNode::new(Column::new(8.0))
            .child(WidgetNode::new(Label::new("RustCraft")))
            .child(WidgetNode::new(Label::new("ETUI foundation skeleton"))),
    )
}
