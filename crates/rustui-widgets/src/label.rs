//! Static text.

use rustui_core::accessibility::Role;
use rustui_core::geometry::{Constraints, Point, Size};
use rustui_render::text::TextStyle;

use crate::context::{MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::theme::Theme;
use crate::widget::Widget;

/// A block of text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Label {
    text: String,
    style: Option<TextStyle>,
    wrap: bool,
    baseline: f32,
}

impl Label {
    /// Creates a label.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: None,
            wrap: false,
            baseline: 0.0,
        }
    }

    /// Overrides the theme text style.
    #[must_use]
    pub fn with_style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Enables wrapping at the available width.
    #[must_use]
    pub fn with_wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// The label's text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    fn resolved_style(&self, theme: &Theme) -> TextStyle {
        self.style.clone().unwrap_or_else(|| theme.text_style())
    }
}

impl Widget for Label {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        _children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let style = self.resolved_style(ctx.theme);
        let max_width = if self.wrap {
            Some(constraints.max.width)
        } else {
            None
        };
        let metrics = ctx.text.measure(&self.text, &style, max_width);
        self.baseline = metrics.baseline;
        constraints.constrain(metrics.size)
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let style = self.resolved_style(ctx.theme);
        let max_width = if self.wrap {
            Some(ctx.rect.width)
        } else {
            None
        };
        let shaped = ctx.text.shape(&self.text, &style, max_width);
        let origin = Point::new(ctx.rect.x, ctx.rect.y);
        for run in shaped.runs() {
            ctx.painter.draw_text(origin, run);
        }
    }

    fn baseline(&self) -> Option<f32> {
        if self.text.is_empty() {
            None
        } else {
            Some(self.baseline)
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Label;
        node.label = Some(self.text.clone());
    }
}
