//! Progress indicators.

use etui_core::accessibility::{AccessNode, Role};
use etui_core::geometry::{Constraints, Rect, Size};
use etui_render::command::Path;

use crate::context::{MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A horizontal progress bar. `value` is 0.0..=1.0; `None` means indeterminate.
pub struct ProgressBar {
    value: Option<f32>,
    phase: f32,
}

impl ProgressBar {
    #[must_use]
    pub fn new() -> Self { Self { value: None, phase: 0.0 } }
    /// Sets determinate progress (clamped to 0..=1).
    #[must_use]
    pub fn value(mut self, value: f32) -> Self { self.value = Some(value.clamp(0.0, 1.0)); self }
    /// Sets indeterminate phase (0..=1), used when value is None.
    #[must_use]
    pub fn phase(mut self, phase: f32) -> Self { self.phase = phase.rem_euclid(1.0); self }
    /// Updates determinate progress.
    pub fn set_value(&mut self, value: Option<f32>) { self.value = value.map(|v| v.clamp(0.0, 1.0)); }
    /// Updates indeterminate phase.
    pub fn set_phase(&mut self, phase: f32) { self.phase = phase.rem_euclid(1.0); }
}

impl Default for ProgressBar { fn default() -> Self { Self::new() } }

impl Widget for ProgressBar {
    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _children: &mut [WidgetNode], constraints: Constraints) -> Size {
        constraints.constrain(Size::new(constraints.max.width.clamp(80.0, 240.0), 8.0))
    }
    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        let track = Path::rounded_rect(rect, rect.height / 2.0);
        ctx.painter.fill_path(&track, ctx.theme.border);
        let fill_rect = if let Some(v) = self.value {
            Rect::new(rect.x, rect.y, rect.width * v, rect.height)
        } else {
            let w = (rect.width * 0.3).max(16.0);
            let x = rect.x + (rect.width - w) * self.phase;
            Rect::new(x, rect.y, w, rect.height)
        };
        if fill_rect.width > 0.0 {
            ctx.painter.fill_path(&Path::rounded_rect(fill_rect, rect.height / 2.0), ctx.theme.accent);
        }
    }
    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::ProgressIndicator;
        node.value = self.value.map(|v| format!("{}%", (v * 100.0).round() as i32));
    }
}

/// A simple spinning indicator. `phase` is 0..=1 representing rotation.
pub struct Spinner {
    phase: f32,
    size: f32,
}

impl Spinner {
    #[must_use]
    pub fn new() -> Self { Self { phase: 0.0, size: 20.0 } }
    #[must_use] pub fn phase(mut self, phase: f32) -> Self { self.phase = phase.rem_euclid(1.0); self }
    #[must_use] pub fn size(mut self, size: f32) -> Self { self.size = size.max(8.0); self }
    pub fn set_phase(&mut self, phase: f32) { self.phase = phase.rem_euclid(1.0); }
}

impl Default for Spinner { fn default() -> Self { Self::new() } }

impl Widget for Spinner {
    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _children: &mut [WidgetNode], constraints: Constraints) -> Size {
        constraints.constrain(Size::new(self.size, self.size))
    }
    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let r = ctx.rect;
        let cx = r.x + r.width / 2.0;
        let cy = r.y + r.height / 2.0;
        let radius = (r.width.min(r.height) / 2.0) - 2.0;
        let dots = 8usize;
        let lead = (self.phase * dots as f32).floor() as usize % dots;
        for i in 0..dots {
            let angle = (i as f32 / dots as f32) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let x = cx + angle.cos() * radius;
            let y = cy + angle.sin() * radius;
            let dist = (lead + dots - i) % dots;
            let alpha = match dist { 0 => 255u8, 1 => 200, 2 => 140, 3 => 90, _ => 50 };
            let dot = Rect::new(x - 2.0, y - 2.0, 4.0, 4.0);
            ctx.painter.fill_path(&Path::rounded_rect(dot, 2.0), ctx.theme.accent.with_alpha(alpha));
        }
    }
    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::ProgressIndicator;
        node.label = Some("Loading".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::WidgetNode;
    use crate::tree::WidgetTree;
    use crate::theme::Theme;
    use etui_core::geometry::Size;
    use etui_render::text::SimpleTextSystem;

    #[test]
    fn progress_and_spinner_expose_accessibility() {
        let mut tree = WidgetTree::new(
            WidgetNode::new(crate::containers::Column::new(4.0))
                .child(WidgetNode::new(ProgressBar::new().value(0.5)))
                .child(WidgetNode::new(Spinner::new().phase(0.25))),
        );
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(200.0, 100.0), 1.0);
        let access = tree.accessibility_tree();
        fn count(node: &etui_core::accessibility::AccessNode, role: Role) -> usize {
            let mut n = usize::from(node.role == role);
            for c in &node.children { n += count(c, role); }
            n
        }
        assert_eq!(count(&access, Role::ProgressIndicator), 2);
    }
}
