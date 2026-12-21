//! Accessibility adapter placeholder for the winit backend.
//!
//! The neutral accessibility tree already exists in `rustui-core`. A native
//! AccessKit adapter is a separate milestone; this type keeps the platform
//! contract complete without pretending to expose accessibility yet.

use rustui_core::accessibility::{AccessAction, AccessNode};
use rustui_core::id::WidgetId;
use rustui_platform::accessibility::AccessibilityAdapter;

/// An adapter that accepts tree updates but publishes nothing yet.
#[derive(Debug, Default)]
pub struct NoopAccessibility;

impl AccessibilityAdapter for NoopAccessibility {
    fn update_tree(&mut self, root: &AccessNode) {
        let _ = root;
    }

    fn announce(&mut self, message: &str) {
        let _ = message;
    }

    fn take_action(&mut self) -> Option<(WidgetId, AccessAction)> {
        None
    }
}
