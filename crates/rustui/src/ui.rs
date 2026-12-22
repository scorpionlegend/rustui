//! A convenience wrapper around a widget tree, theme and scale factor.

use rustui_core::accessibility::AccessAction;
use rustui_core::event::Event;
use rustui_core::geometry::Size;
use rustui_core::id::WidgetId;
use rustui_render::painter::Painter;
use rustui_render::text::TextSystem;
use rustui_widgets::context::EventServices;
use rustui_widgets::node::WidgetNode;
use rustui_widgets::theme::Theme;
use rustui_widgets::tree::{DispatchOutcome, WidgetTree};

/// One UI instance: a retained widget tree plus presentation settings.
pub struct Ui {
    tree: WidgetTree,
    theme: Theme,
    scale_factor: f32,
}

impl Ui {
    /// Creates a UI around a root widget.
    #[must_use]
    pub fn new(root: WidgetNode) -> Self {
        Self {
            tree: WidgetTree::new(root),
            theme: Theme::light(),
            scale_factor: 1.0,
        }
    }

    /// Replaces the theme.
    #[must_use]
    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    /// Sets the logical-to-physical scale factor.
    #[must_use]
    pub fn with_scale_factor(mut self, scale_factor: f32) -> Self {
        self.scale_factor = scale_factor;
        self
    }

    /// The active theme.
    #[must_use]
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Replaces the theme without touching the widget tree.
    ///
    /// The next paint uses the new colors; widget identity and layout are
    /// unchanged.
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    /// The active theme, mutably.
    pub fn theme_mut(&mut self) -> &mut Theme {
        &mut self.theme
    }

    /// The widget tree.
    #[must_use]
    pub fn tree(&self) -> &WidgetTree {
        &self.tree
    }

    /// The widget tree, mutably.
    pub fn tree_mut(&mut self) -> &mut WidgetTree {
        &mut self.tree
    }

    /// Measures and arranges the interface for a viewport.
    pub fn layout(&mut self, text: &mut dyn TextSystem, viewport: Size) {
        self.tree
            .layout(text, &self.theme, viewport, self.scale_factor);
    }

    /// Paints the interface.
    pub fn paint(&mut self, painter: &mut dyn Painter, text: &mut dyn TextSystem) {
        self.tree
            .paint(painter, text, &self.theme, self.scale_factor);
    }

    /// Routes an event.
    pub fn dispatch(&mut self, event: &Event, services: &mut EventServices<'_>) -> DispatchOutcome {
        self.tree.dispatch(event, services)
    }

    /// Routes an accessibility action requested by assistive technology.
    pub fn dispatch_accessibility(
        &mut self,
        id: WidgetId,
        action: AccessAction,
        services: &mut EventServices<'_>,
    ) -> DispatchOutcome {
        self.tree.dispatch_accessibility(id, action, services)
    }
}
