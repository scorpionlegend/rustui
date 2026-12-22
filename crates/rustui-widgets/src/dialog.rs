//! Modal dialogs.

use rustui_core::accessibility::Role;
use rustui_core::color::Color;
use rustui_core::event::{Event, EventResult, PointerButton, PointerKind};
use rustui_core::geometry::{Constraints, Edges, Rect, Size};
use rustui_core::keyboard::NamedKey;
use rustui_render::command::Path;

use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A modal box with a title bar and one content child.
///
/// While open it paints a scrim over its rectangle, centers a dialog box and
/// routes the content into it. Escape or a press outside the box closes it.
///
/// ```
/// use rustui_core::geometry::{Constraints, Size};
/// use rustui_render::text::SimpleTextSystem;
/// use rustui_widgets::{Dialog, Label, Theme, WidgetNode};
///
/// let mut dialog = WidgetNode::new(Dialog::new("Confirm").open(true))
///     .child(WidgetNode::new(Label::new("Are you sure?")));
/// let theme = Theme::light();
/// let mut text = SimpleTextSystem::default();
/// dialog.measure(&mut rustui_widgets::MeasureCtx { text: &mut text, theme: &theme }, Constraints::loose(Size::new(400.0, 300.0)));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Dialog {
    title: String,
    open: bool,
    scrim: Color,
    width: Option<f32>,
    height: Option<f32>,
    padding: Edges,
    title_height: f32,
    rect: Rect,
    dialog_rect: Rect,
}

impl Dialog {
    /// A closed dialog with `title`.
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            open: false,
            scrim: Color::rgba(0, 0, 0, 120),
            width: None,
            height: None,
            padding: Edges::all(16.0),
            title_height: 32.0,
            rect: Rect::ZERO,
            dialog_rect: Rect::ZERO,
        }
    }

    /// Sets whether the dialog is shown.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Fixes the dialog width.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Fixes the dialog height.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Sets content padding.
    #[must_use]
    pub fn padding(mut self, padding: Edges) -> Self {
        self.padding = padding;
        self
    }

    /// Sets the scrim color.
    #[must_use]
    pub fn scrim(mut self, color: Color) -> Self {
        self.scrim = color;
        self
    }

    /// Whether the dialog is shown.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Shows or hides the dialog.
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Hides the dialog.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// The centered dialog box from the last layout.
    #[must_use]
    pub fn dialog_rect(&self) -> Rect {
        self.dialog_rect
    }
}

impl Widget for Dialog {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        for child in children {
            child.measure(ctx, Constraints::loose(constraints.max));
        }
        let width = if constraints.max.width.is_finite() {
            constraints.max.width
        } else {
            constraints.min.width
        };
        let height = if constraints.max.height.is_finite() {
            constraints.max.height
        } else {
            constraints.min.height
        };
        constraints.constrain(Size::new(width, height))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        self.rect = rect;
        if !self.open {
            self.dialog_rect = Rect::ZERO;
            for child in children {
                child.layout(ctx, Rect::ZERO);
            }
            return;
        }
        let measured = children.first().map_or(Size::ZERO, WidgetNode::measured_size);
        let width = self
            .width
            .unwrap_or(measured.width + self.padding.horizontal_sum())
            .max(120.0)
            .min(rect.width);
        let height = self
            .height
            .unwrap_or(measured.height + self.title_height + self.padding.vertical_sum())
            .max(80.0)
            .min(rect.height);
        self.dialog_rect = Rect::new(
            rect.x + (rect.width - width) / 2.0,
            rect.y + (rect.height - height) / 2.0,
            width,
            height,
        );
        let content = Rect::new(
            self.dialog_rect.x + self.padding.left,
            self.dialog_rect.y + self.title_height + self.padding.top,
            (width - self.padding.horizontal_sum()).max(0.0),
            (height - self.title_height - self.padding.vertical_sum()).max(0.0),
        );
        for child in children {
            child.layout(ctx, content);
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        if !self.open {
            return;
        }
        ctx.painter.fill_rect(self.rect, self.scrim);
        let box_rect = self.dialog_rect;
        let shape = Path::rounded_rect(box_rect, ctx.theme.radius.max(2.0));
        ctx.painter.fill_path(&shape, ctx.theme.surface);
        ctx.painter.stroke_path(&shape, 1.0, ctx.theme.border);
        ctx.painter.fill_rect(
            Rect::new(box_rect.x, box_rect.y, box_rect.width, self.title_height),
            ctx.theme.background,
        );
        if !self.title.is_empty() {
            let style = ctx.theme.text_style().with_weight(600);
            let shaped = ctx.text.shape(&self.title, &style, None);
            let origin = rustui_core::geometry::Point::new(
                box_rect.x + self.padding.left,
                box_rect.y + (self.title_height - shaped.metrics.size.height) / 2.0,
            );
            for run in shaped.runs() {
                ctx.painter.draw_text(origin, run);
            }
        }
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        if !self.open {
            return EventResult::IGNORED;
        }
        match event {
            Event::Keyboard(key)
                if key.is_pressed() && key.named() == Some(NamedKey::Escape) =>
            {
                self.close();
                ctx.request_redraw();
                EventResult::HANDLED
            }
            Event::Pointer(pointer)
                if pointer.kind == PointerKind::Down
                    && pointer.button == Some(PointerButton::Primary)
                    && !self.dialog_rect.contains(pointer.position) =>
            {
                self.close();
                ctx.request_redraw();
                EventResult::HANDLED
            }
            _ => EventResult::IGNORED,
        }
    }

    fn clip_children(&self) -> Option<Rect> {
        Some(self.rect)
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Dialog;
        node.label = Some(self.title.clone());
    }
}

#[cfg(test)]
mod tests {
    use rustui_core::event::EventPhase;
    use rustui_core::id::WidgetId;
    use rustui_core::keyboard::{Key, KeyEvent, KeyState, Modifiers};
    use rustui_render::scene::Scene;
    use rustui_render::text::SimpleTextSystem;

    use super::*;
    use crate::label::Label;
    use crate::theme::Theme;

    fn measure_and_layout(root: &mut WidgetNode, max: Size) {
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        {
            let mut ctx = MeasureCtx {
                text: &mut text,
                theme: &theme,
            };
            root.measure(&mut ctx, Constraints::loose(max));
        }
        let mut ctx = LayoutCtx {
            text: &mut text,
            theme: &theme,
            scale_factor: 1.0,
        };
        root.layout(&mut ctx, Rect::new(0.0, 0.0, max.width, max.height));
    }

    fn dialog(open: bool) -> WidgetNode {
        WidgetNode::new(Dialog::new("Confirm").open(open))
            .child(WidgetNode::new(Label::new("Are you sure?")))
    }

    #[test]
    fn closed_dialog_hides_content_and_paints_nothing() {
        let mut root = dialog(false);
        measure_and_layout(&mut root, Size::new(400.0, 300.0));
        assert_eq!(root.children()[0].rect(), Rect::ZERO);

        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: Rect::new(0.0, 0.0, 400.0, 300.0),
            scale_factor: 1.0,
        };
        root.widget_mut().paint(&mut ctx, &[]);
        assert!(scene.is_empty());
    }

    #[test]
    fn open_dialog_centers_and_hosts_content() {
        let mut root = dialog(true);
        measure_and_layout(&mut root, Size::new(400.0, 300.0));
        let box_rect = root.children()[0].rect();
        assert!(box_rect.width > 0.0);
        assert!(box_rect.x >= 0.0 && box_rect.right() <= 400.0);
        assert!(box_rect.y >= 0.0 && box_rect.bottom() <= 300.0);
    }

    #[test]
    fn explicit_size_is_honored_and_clamped() {
        let mut root = WidgetNode::new(Dialog::new("x").open(true).width(500.0).height(500.0))
            .child(WidgetNode::new(Label::new("y")));
        measure_and_layout(&mut root, Size::new(200.0, 150.0));
        let box_rect = root.children()[0].rect();
        assert!(box_rect.right() <= 200.0);
        assert!(box_rect.bottom() <= 150.0);
    }

    #[test]
    fn escape_closes_the_dialog() {
        let mut root = dialog(true);
        measure_and_layout(&mut root, Size::new(400.0, 300.0));
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        let escape = Event::Keyboard(KeyEvent::new(
            Key::Named(NamedKey::Escape),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        assert!(root.dispatch_event(&mut ctx, &escape).handled);
        measure_and_layout(&mut root, Size::new(400.0, 300.0));
        assert_eq!(root.children()[0].rect(), Rect::ZERO);
    }

    #[test]
    fn outside_press_closes_but_inside_does_not() {
        use rustui_core::event::PointerEvent;
        use rustui_core::geometry::Point;

        let mut root = dialog(true);
        measure_and_layout(&mut root, Size::new(400.0, 300.0));
        let box_rect = root.children()[0].rect();

        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        let mut inside = PointerEvent::new(box_rect.center(), PointerKind::Down);
        inside.button = Some(PointerButton::Primary);
        assert_eq!(
            root.dispatch_event(&mut ctx, &Event::Pointer(inside)),
            EventResult::IGNORED
        );

        let mut outside = PointerEvent::new(Point::new(2.0, 2.0), PointerKind::Down);
        outside.button = Some(PointerButton::Primary);
        assert!(root.dispatch_event(&mut ctx, &Event::Pointer(outside)).handled);
    }

    #[test]
    fn paints_scrim_and_title() {
        use rustui_render::scene::PaintCommand;

        let mut root = dialog(true);
        measure_and_layout(&mut root, Size::new(400.0, 300.0));
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: Rect::new(0.0, 0.0, 400.0, 300.0),
            scale_factor: 1.0,
        };
        root.widget_mut().paint(&mut ctx, &[]);
        assert!(matches!(scene.commands()[0], PaintCommand::FillRect { .. }));
        assert!(
            scene
                .commands()
                .iter()
                .any(|command| matches!(command, PaintCommand::DrawText { .. })),
            "the title is painted"
        );
    }
}
