//! Accessibility bridge from RustUI's node tree to the native API.

use rustui_core::accessibility::{AccessAction, AccessNode};
use rustui_core::id::WidgetId;

/// Translates RustUI's accessibility tree into a platform accessibility tree.
pub trait AccessibilityAdapter {
    /// Replaces the current tree.
    fn update_tree(&mut self, root: &AccessNode);

    /// Announces a message to the user.
    fn announce(&mut self, message: &str) {
        let _ = message;
    }

    /// Takes the next action requested by assistive technology.
    fn take_action(&mut self) -> Option<(WidgetId, AccessAction)> {
        None
    }
}
