//! Platform-neutral accessibility data.
//!
//! Widgets describe themselves as an [`AccessNode`] tree. A platform adapter
//! translates that tree into the native accessibility API (for example,
//! AccessKit on desktop platforms) and sends actions back to the widget with
//! the matching [`crate::id::WidgetId`].

use crate::geometry::{Point, Rect};
use crate::id::WidgetId;

/// The semantic role of a widget.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Role {
    /// No more specific role.
    #[default]
    Generic,
    /// A top-level window.
    Window,
    /// A grouping panel.
    Panel,
    /// A push button.
    Button,
    /// Static text.
    Label,
    /// A single-line text field.
    TextInput,
    /// A multi-line text field.
    MultilineTextInput,
    /// A document or editing surface.
    Document,
    /// A list.
    List,
    /// An item in a list.
    ListItem,
    /// A menu.
    Menu,
    /// An item in a menu.
    MenuItem,
    /// A toolbar.
    Toolbar,
    /// An image.
    Image,
    /// A scrollable region.
    ScrollView,
    /// A checkbox.
    Checkbox,
    /// A radio button.
    RadioButton,
    /// A combo box.
    ComboBox,
    /// A dialog.
    Dialog,
    /// A status bar.
    StatusBar,
    /// A tab.
    Tab,
    /// A tab panel.
    TabPanel,
    /// A tree.
    Tree,
    /// An item in a tree.
    TreeItem,
    /// A hyperlink.
    Link,
    /// A progress indicator.
    ProgressIndicator,
    /// A slider.
    Slider,
    /// A switch / toggle.
    Switch,
    /// A table.
    Table,
    /// A horizontal row.
    Row,
    /// A vertical column.
    Column,
}

/// An action an assistive technology can request.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum AccessAction {
    /// Move focus to the node.
    Focus,
    /// Activate the node.
    Click,
    /// Replace the node's value.
    SetValue(String),
    /// Increase the value.
    Increment,
    /// Decrease the value.
    Decrement,
    /// Expand the node.
    Expand,
    /// Collapse the node.
    Collapse,
    /// Scroll by the given delta.
    ScrollBy(Point),
}

/// A serializable description of one accessible widget.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccessNode {
    /// The widget this node describes.
    pub id: WidgetId,
    /// Semantic role.
    pub role: Role,
    /// Short accessible name.
    pub label: Option<String>,
    /// Longer description.
    pub description: Option<String>,
    /// Current value, for inputs and sliders.
    pub value: Option<String>,
    /// Bounds in window logical pixels.
    pub bounds: Rect,
    /// Whether the widget is disabled.
    pub disabled: bool,
    /// Whether the widget currently has focus.
    pub focused: bool,
    /// Actions supported by the widget.
    pub actions: Vec<AccessAction>,
    /// Child nodes.
    pub children: Vec<AccessNode>,
}

impl AccessNode {
    /// Creates a node for `id` with `role`.
    #[must_use]
    pub fn new(id: WidgetId, role: Role) -> Self {
        Self {
            id,
            role,
            ..Self::default()
        }
    }

    /// Sets the bounds.
    #[must_use]
    pub fn with_bounds(mut self, bounds: Rect) -> Self {
        self.bounds = bounds;
        self
    }

    /// Adds a supported action.
    #[must_use]
    pub fn with_action(mut self, action: AccessAction) -> Self {
        self.actions.push(action);
        self
    }

    /// Marks the node with `id` as focused and clears the flag everywhere else.
    pub fn mark_focused(&mut self, id: WidgetId) {
        self.focused = self.id == id;
        for child in &mut self.children {
            child.mark_focused(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nodes_are_composable() {
        let node = AccessNode::new(WidgetId::from_raw(7), Role::Button)
            .with_bounds(Rect::new(0.0, 0.0, 10.0, 10.0))
            .with_action(AccessAction::Click)
            .with_action(AccessAction::Focus);
        assert_eq!(node.id.raw(), 7);
        assert_eq!(node.actions.len(), 2);
        assert_eq!(node.bounds.width, 10.0);
    }
}
