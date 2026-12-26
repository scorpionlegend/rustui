//! Optional platform-backed web content widget.
//!
//! [`WebView`] represents an embedded web content slot. ETUI does not ship a web
//! engine; a platform backend may mount a native webview over this widget's
//! bounds. When no platform backend is attached, it paints a placeholder.

#![forbid(unsafe_code)]

use etui_core::accessibility::Role;
use etui_core::geometry::{Constraints, Size};
use etui_render::placeholder::{MediaKind, PlaceholderStyle, paint_placeholder};
use etui_widgets::{MeasureCtx, PaintCtx, Widget, WidgetNode};

/// Configuration for an embedded web view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebViewConfig {
    /// The URL to display, if any.
    pub url: Option<String>,
    /// Optional HTML content to display directly.
    pub html: Option<String>,
}

impl WebViewConfig {
    /// A web view pointing at a URL.
    #[must_use]
    pub fn url(url: impl Into<String>) -> Self {
        Self {
            url: Some(url.into()),
            html: None,
        }
    }

    /// A web view displaying inline HTML.
    #[must_use]
    pub fn html(html: impl Into<String>) -> Self {
        Self {
            url: None,
            html: Some(html.into()),
        }
    }
}

/// An embedded web content slot.
///
/// This widget is platform-backed: an embedding host may observe its bounds and
/// mount a native webview. The core widget itself has no web engine dependency;
/// it paints a placeholder when rendered by the software renderer.
#[derive(Clone, Debug, PartialEq)]
pub struct WebView {
    config: WebViewConfig,
    size: Option<Size>,
    placeholder_style: Option<PlaceholderStyle>,
}

impl WebView {
    /// Creates a web view with the given configuration.
    #[must_use]
    pub fn new(config: WebViewConfig) -> Self {
        Self {
            config,
            size: None,
            placeholder_style: None,
        }
    }

    /// Creates a web view for a URL.
    #[must_use]
    pub fn from_url(url: impl Into<String>) -> Self {
        Self::new(WebViewConfig::url(url))
    }

    /// Sets a preferred size.
    #[must_use]
    pub fn with_size(mut self, size: Size) -> Self {
        self.size = Some(size);
        self
    }

    /// Overrides the placeholder style.
    #[must_use]
    pub fn with_placeholder_style(mut self, style: PlaceholderStyle) -> Self {
        self.placeholder_style = Some(style);
        self
    }

    /// The configuration.
    #[must_use]
    pub fn config(&self) -> &WebViewConfig {
        &self.config
    }
}

impl Widget for WebView {
    fn measure(
        &mut self,
        _ctx: &mut MeasureCtx<'_>,
        _children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let desired = self.size.unwrap_or_else(|| {
            let max = constraints.max;
            if max.width.is_finite() && max.height.is_finite() {
                max
            } else {
                constraints.min
            }
        });
        constraints.constrain(desired)
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        paint_placeholder(
            ctx.painter,
            ctx.rect,
            MediaKind::Image,
            self.placeholder_style.unwrap_or_default(),
        );
    }

    fn accessibility(&self, node: &mut etui_core::accessibility::AccessNode) {
        node.role = Role::Generic;
        node.label = Some("Web content".to_string());
        // Expose URL for screen readers; do not dump inline HTML into accessibility value.
        node.value = self
            .config
            .url
            .clone()
            .or_else(|| self.config.html.as_ref().map(|_| "Inline HTML".to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use etui_core::geometry::Rect;
    use etui_render::scene::{PaintCommand, Scene};
    use etui_render::text::SimpleTextSystem;
    use etui_widgets::Theme;

    #[test]
    fn webview_has_config_and_paints_placeholder() {
        let mut view = WebView::from_url("https://example.com").with_size(Size::new(320.0, 200.0));
        assert_eq!(view.config().url.as_deref(), Some("https://example.com"));

        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: Rect::new(0.0, 0.0, 320.0, 200.0),
            scale_factor: 1.0,
        };
        view.paint(&mut ctx, &[]);
        assert!(matches!(scene.commands().first(), Some(PaintCommand::FillRect { .. })));
    }

    #[test]
    fn webview_measures_to_requested_size() {
        let mut view = WebView::from_url("https://example.com").with_size(Size::new(100.0, 50.0));
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = MeasureCtx {
            text: &mut text,
            theme: &theme,
        };
        let size = view.measure(&mut ctx, &mut [], Constraints::loose(Size::new(500.0, 500.0)));
        assert_eq!(size, Size::new(100.0, 50.0));
    }
}
