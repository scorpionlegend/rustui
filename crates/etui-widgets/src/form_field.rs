//! Form/field helpers.

use etui_core::accessibility::{AccessNode, Role};
use etui_core::geometry::{Constraints, Point, Rect, Size};
use etui_render::command::Path;

use crate::context::{LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A labeled form field wrapper with optional helper/error text.
///
/// The first child is the field content.
pub struct FormField {
    label: String,
    helper: Option<String>,
    error: Option<String>,
    required: bool,
    spacing: f32,
}

impl FormField {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), helper: None, error: None, required: false, spacing: 4.0 }
    }
    /// Sets helper text shown below the field.
    #[must_use]
    pub fn helper(mut self, text: impl Into<String>) -> Self { self.helper = Some(text.into()); self }
    /// Sets validation/error text (shown below field, error color).
    #[must_use]
    pub fn error(mut self, text: impl Into<String>) -> Self { self.error = Some(text.into()); self }
    /// Marks the field as required (adds `*` to label).
    #[must_use]
    pub fn required(mut self, required: bool) -> Self { self.required = required; self }
    /// Updates helper text.
    pub fn set_helper(&mut self, text: Option<String>) { self.helper = text; }
    /// Updates error text.
    pub fn set_error(&mut self, text: Option<String>) { self.error = text; }

    fn label_text(&self) -> String {
        if self.required { format!("{} *", self.label) } else { self.label.clone() }
    }
    fn message(&self) -> Option<(&str, bool)> {
        if let Some(e) = &self.error { Some((e.as_str(), true)) }
        else if let Some(h) = &self.helper { Some((h.as_str(), false)) }
        else { None }
    }
}

impl Widget for FormField {
    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, children: &mut [WidgetNode], constraints: Constraints) -> Size {
        let style = ctx.theme.text_style();
        let label_h = ctx.text.measure(&self.label_text(), &style, None).size.height.max(14.0);
        let msg_h = self.message().map(|(m, _)| ctx.text.measure(m, &style, None).size.height.max(12.0) + self.spacing).unwrap_or(0.0);
        let mut child_size = Size::ZERO;
        let child_constraints = Constraints {
            min: Size::new(0.0, 0.0),
            max: Size::new(constraints.max.width, (constraints.max.height - label_h - msg_h - self.spacing).max(0.0)),
        };
        for child in children.iter_mut().take(1) {
            child_size = child.measure(ctx, child_constraints);
        }
        let width = label_h.max(child_size.width).max(constraints.min.width);
        let height = label_h + self.spacing + child_size.height + msg_h;
        constraints.constrain(Size::new(width, height))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        let style = ctx.theme.text_style();
        let label_h = ctx.text.measure(&self.label_text(), &style, None).size.height.max(14.0);
        let msg_h = self.message().map(|(m, _)| ctx.text.measure(m, &style, None).size.height.max(12.0) + self.spacing).unwrap_or(0.0);
        let child_y = rect.y + label_h + self.spacing;
        let child_h = (rect.height - label_h - self.spacing - msg_h).max(0.0);
        for child in children.iter_mut().take(1) {
            child.layout(ctx, Rect::new(rect.x, child_y, rect.width, child_h));
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        let style = ctx.theme.text_style();
        let label = self.label_text();
        let label_metrics = ctx.text.measure(&label, &style, None);
        let label_h = label_metrics.size.height.max(14.0);
        let label_style = style.clone().with_color(ctx.theme.text);
        let shaped = ctx.text.shape(&label, &label_style, Some(rect.width.max(1.0)));
        for run in shaped.runs() { ctx.painter.draw_text(Point::new(rect.x, rect.y), run); }

        if let Some((msg, is_error)) = self.message() {
            let color = if is_error { etui_core::color::Color::rgb(220, 38, 38) } else { ctx.theme.muted_text };
            let msg_style = style.clone().with_color(color);
            let shaped = ctx.text.shape(msg, &msg_style, Some(rect.width.max(1.0)));
            let y = rect.y + rect.height - ctx.text.measure(msg, &style, None).size.height.max(12.0);
            for run in shaped.runs() { ctx.painter.draw_text(Point::new(rect.x, y), run); }
            // subtle error outline hint when there is a child area
            if is_error {
                let child_y = rect.y + label_h + self.spacing;
                let child_h = (rect.height - label_h - self.spacing - (ctx.text.measure(msg, &style, None).size.height.max(12.0) + self.spacing)).max(0.0);
                let r = Rect::new(rect.x, child_y, rect.width, child_h);
                ctx.painter.stroke_path(&Path::rounded_rect(r, ctx.theme.radius), 1.0, etui_core::color::Color::rgb(220, 38, 38).with_alpha(120));
            }
        }
    }

    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::Panel;
        node.label = Some(self.label_text());
        if let Some((msg, is_error)) = self.message() {
            node.description = Some(msg.to_string());
            if is_error { node.value = Some("invalid".into()); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::WidgetNode;
    use crate::tree::WidgetTree;
    use crate::theme::Theme;
    use crate::text_input::TextInput;
    use etui_core::geometry::Size;
    use etui_render::text::SimpleTextSystem;

    #[test]
    fn form_field_reports_label_and_error() {
        let field = WidgetNode::new(FormField::new("Email").required(true).error("Required"))
            .child(WidgetNode::new(TextInput::new()));
        let mut tree = WidgetTree::new(field);
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(240.0, 80.0), 1.0);
        let access = tree.accessibility_tree();
        assert_eq!(access.label.as_deref(), Some("Email *"));
        assert_eq!(access.description.as_deref(), Some("Required"));
        assert_eq!(access.value.as_deref(), Some("invalid"));
    }
}
