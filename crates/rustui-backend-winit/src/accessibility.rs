//! AccessKit adapter for the winit backend.
//!
//! RustUI widgets describe themselves as a neutral
//! [`AccessNode`](rustui_core::accessibility::AccessNode) tree. This module
//! translates that tree into AccessKit nodes and publishes it through
//! `accesskit_winit`. Action requests are queued with their target widget ID
//! so an application can route them back into the widget tree.

use std::collections::VecDeque;

use accesskit::{
    Action as AkAction, ActionData, ActionRequest, Node as AkNode, NodeId, Role as AkRole, TreeId,
    TreeInfo, TreeUpdate,
};
use rustui_core::accessibility::{AccessAction, AccessNode, Role};
use rustui_core::geometry::Rect;
use rustui_core::id::WidgetId;
use rustui_platform::accessibility::AccessibilityAdapter;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::Window;

use crate::window::UserEvent;

/// AccessKit integration for one RustUI window.
pub struct WinitAccessibility {
    adapter: accesskit_winit::Adapter,
    actions: VecDeque<(WidgetId, AccessAction)>,
    scale_factor: f32,
}

impl WinitAccessibility {
    /// Creates the adapter for a window that has not been shown yet.
    pub(crate) fn new(
        event_loop: &ActiveEventLoop,
        window: &Window,
        proxy: EventLoopProxy<UserEvent>,
        scale_factor: f32,
    ) -> Self {
        Self {
            adapter: accesskit_winit::Adapter::with_event_loop_proxy(event_loop, window, proxy),
            actions: VecDeque::new(),
            scale_factor,
        }
    }

    /// Forwards a winit event to AccessKit.
    pub(crate) fn process_event(&mut self, window: &Window, event: &WindowEvent) {
        if matches!(event, WindowEvent::ScaleFactorChanged { .. }) {
            self.scale_factor = window.scale_factor() as f32;
        }
        self.adapter.process_event(window, event);
    }

    /// Queues an accessibility action requested by a platform client.
    pub(crate) fn push_action(&mut self, request: ActionRequest) {
        let target = WidgetId::from_raw(request.target_node.0);
        if let Some(action) = requested_action(&request) {
            self.actions.push_back((target, action));
        }
    }

    /// Drops queued actions, for example when accessibility is deactivated.
    pub(crate) fn clear_actions(&mut self) {
        self.actions.clear();
    }
}

impl AccessibilityAdapter for WinitAccessibility {
    fn update_tree(&mut self, root: &AccessNode) {
        let update = tree_update(root, self.scale_factor);
        self.adapter.update_if_active(|| update);
    }

    fn take_action(&mut self) -> Option<(WidgetId, AccessAction)> {
        self.actions.pop_front()
    }
}

fn node_id(id: WidgetId) -> NodeId {
    NodeId(id.raw())
}

fn role(role: Role) -> AkRole {
    match role {
        Role::Window => AkRole::Window,
        Role::Panel => AkRole::Pane,
        Role::Button => AkRole::Button,
        Role::Label => AkRole::Label,
        Role::TextInput => AkRole::TextInput,
        Role::MultilineTextInput => AkRole::MultilineTextInput,
        Role::Document => AkRole::Document,
        Role::List => AkRole::List,
        Role::ListItem => AkRole::ListItem,
        Role::Menu => AkRole::Menu,
        Role::MenuItem => AkRole::MenuItem,
        Role::Toolbar => AkRole::Toolbar,
        Role::Image => AkRole::Image,
        Role::ScrollView => AkRole::ScrollView,
        Role::Checkbox => AkRole::CheckBox,
        Role::RadioButton => AkRole::RadioButton,
        Role::ComboBox => AkRole::ComboBox,
        Role::Dialog => AkRole::Dialog,
        Role::StatusBar => AkRole::Status,
        Role::Tab => AkRole::Tab,
        Role::TabPanel => AkRole::TabPanel,
        Role::Tree => AkRole::Tree,
        Role::TreeItem => AkRole::TreeItem,
        Role::Link => AkRole::Link,
        Role::ProgressIndicator => AkRole::ProgressIndicator,
        Role::Slider => AkRole::Slider,
        Role::Switch => AkRole::Switch,
        Role::Table => AkRole::Table,
        Role::Row => AkRole::Row,
        Role::Column => AkRole::Group,
        _ => AkRole::GenericContainer,
    }
}

fn supported_action(action: &AccessAction) -> Option<AkAction> {
    match action {
        AccessAction::Focus => Some(AkAction::Focus),
        AccessAction::Click => Some(AkAction::Click),
        AccessAction::SetValue(_) => Some(AkAction::SetValue),
        AccessAction::Increment => Some(AkAction::Increment),
        AccessAction::Decrement => Some(AkAction::Decrement),
        AccessAction::Expand => Some(AkAction::Expand),
        AccessAction::Collapse => Some(AkAction::Collapse),
        AccessAction::ScrollBy(_) => Some(AkAction::ScrollIntoView),
        _ => None,
    }
}

fn requested_action(request: &ActionRequest) -> Option<AccessAction> {
    match request.action {
        AkAction::Focus => Some(AccessAction::Focus),
        AkAction::Click => Some(AccessAction::Click),
        AkAction::SetValue => match &request.data {
            Some(ActionData::Value(value)) => Some(AccessAction::SetValue(value.to_string())),
            _ => None,
        },
        AkAction::Increment => Some(AccessAction::Increment),
        AkAction::Decrement => Some(AccessAction::Decrement),
        AkAction::Expand => Some(AccessAction::Expand),
        AkAction::Collapse => Some(AccessAction::Collapse),
        _ => None,
    }
}

fn bounds(rect: Rect, scale_factor: f32) -> accesskit::Rect {
    let scale = f64::from(scale_factor.max(0.0));
    accesskit::Rect {
        x0: f64::from(rect.x) * scale,
        y0: f64::from(rect.y) * scale,
        x1: f64::from(rect.right()) * scale,
        y1: f64::from(rect.bottom()) * scale,
    }
}

fn build_node(node: &AccessNode, scale_factor: f32, nodes: &mut Vec<(NodeId, AkNode)>) -> NodeId {
    let id = node_id(node.id);
    let mut accessible = AkNode::new(role(node.role));
    accessible.set_bounds(bounds(node.bounds, scale_factor));
    if let Some(label) = &node.label {
        accessible.set_label(label.clone());
    }
    if let Some(description) = &node.description {
        accessible.set_description(description.clone());
    }
    if let Some(value) = &node.value {
        accessible.set_value(value.clone());
    }
    if node.disabled {
        accessible.set_disabled();
    }
    for action in &node.actions {
        if let Some(action) = supported_action(action) {
            accessible.add_action(action);
        }
    }

    let children: Vec<NodeId> = node
        .children
        .iter()
        .map(|child| build_node(child, scale_factor, nodes))
        .collect();
    if !children.is_empty() {
        accessible.set_children(children);
    }

    nodes.push((id, accessible));
    id
}

fn focused_node(node: &AccessNode) -> Option<NodeId> {
    if node.focused {
        return Some(node_id(node.id));
    }
    node.children.iter().find_map(focused_node)
}

/// Converts a RustUI accessibility tree into an AccessKit tree update.
#[must_use]
pub fn tree_update(root: &AccessNode, scale_factor: f32) -> TreeUpdate {
    let mut nodes = Vec::new();
    let root_id = build_node(root, scale_factor, &mut nodes);
    let focus = focused_node(root).unwrap_or(root_id);
    let mut tree = TreeInfo::new(root_id);
    tree.toolkit_name = Some("RustUI".to_owned());
    tree.toolkit_version = Some(env!("CARGO_PKG_VERSION").to_owned());
    TreeUpdate {
        nodes,
        tree: Some(tree),
        tree_id: TreeId::ROOT,
        focus,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> AccessNode {
        let mut button = AccessNode::new(WidgetId::from_raw(2), Role::Button);
        button.label = Some("Save".into());
        button.bounds = Rect::new(10.0, 20.0, 30.0, 40.0);
        button.actions.push(AccessAction::Click);
        button.actions.push(AccessAction::Focus);

        let mut root = AccessNode::new(WidgetId::from_raw(1), Role::Panel);
        root.bounds = Rect::new(0.0, 0.0, 100.0, 100.0);
        root.children.push(button);
        root
    }

    #[test]
    fn converts_tree_with_bounds_and_focus() {
        let mut root = sample();
        root.mark_focused(WidgetId::from_raw(2));
        let update = tree_update(&root, 2.0);

        assert_eq!(update.focus, NodeId(2));
        assert_eq!(update.nodes.len(), 2);
        let (_, button) = update
            .nodes
            .iter()
            .find(|(id, _)| *id == NodeId(2))
            .unwrap();
        assert_eq!(
            button.bounds(),
            Some(accesskit::Rect {
                x0: 20.0,
                y0: 40.0,
                x1: 80.0,
                y1: 120.0
            })
        );
        assert!(button.supports_action(AkAction::Click));
        assert!(button.supports_action(AkAction::Focus));
    }

    #[test]
    fn focus_falls_back_to_root() {
        let update = tree_update(&sample(), 1.0);
        assert_eq!(update.focus, NodeId(1));
    }

    #[test]
    fn maps_requested_actions() {
        let request = ActionRequest {
            action: AkAction::SetValue,
            target_tree: TreeId::ROOT,
            target_node: NodeId(7),
            data: Some(ActionData::Value("new".into())),
        };
        assert_eq!(
            requested_action(&request),
            Some(AccessAction::SetValue("new".into()))
        );
        assert_eq!(
            WidgetId::from_raw(request.target_node.0),
            WidgetId::from_raw(7)
        );
    }
}
