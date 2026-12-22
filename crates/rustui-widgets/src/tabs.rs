//! A tabbed container.

use rustui_core::accessibility::Role;
use rustui_core::event::{Event, EventResult, PointerButton, PointerKind};
use rustui_core::geometry::{Constraints, Edges, Rect, Size};
use rustui_core::keyboard::{NamedKey};

use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// Shows one of several pages with a tab bar.
///
/// Titles are declared up front; the children are the pages in the same order.
/// Only the selected page is laid out and painted.
///
/// ```
/// use rustui_core::geometry::{Constraints, Size};
/// use rustui_render::text::SimpleTextSystem;
/// use rustui_widgets::{Label, Tabs, Theme, WidgetNode};
///
/// let mut tabs = WidgetNode::new(Tabs::new(["One", "Two"]))
///     .child(WidgetNode::new(Label::new("first page")))
///     .child(WidgetNode::new(Label::new("second page")));
/// let theme = Theme::light();
/// let mut text = SimpleTextSystem::default();
/// tabs.measure(&mut rustui_widgets::MeasureCtx { text: &mut text, theme: &theme }, Constraints::loose(Size::new(300.0, 200.0)));
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tabs {
    titles: Vec<String>,
    selected: usize,
    tab_height: f32,
    padding: Edges,
    rect: Rect,
    tab_rects: Vec<Rect>,
}

impl Tabs {
    /// Tabs with `titles`, the first selected.
    #[must_use]
    pub fn new(titles: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            titles: titles.into_iter().map(Into::into).collect(),
            selected: 0,
            tab_height: 28.0,
            padding: Edges::new(8.0, 8.0, 8.0, 8.0),
            rect: Rect::ZERO,
            tab_rects: Vec::new(),
        }
    }

    /// Selects a tab.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }

    /// Sets the tab bar height.
    #[must_use]
    pub fn tab_height(mut self, height: f32) -> Self {
        self.tab_height = height.max(0.0);
        self
    }

    /// Sets the page padding.
    #[must_use]
    pub fn padding(mut self, padding: Edges) -> Self {
        self.padding = padding;
        self
    }

    /// The selected tab index.
    #[must_use]
    pub fn selected_index(&self) -> usize {
        self.selected
    }

    /// Selects `index`, clamped to the number of titles.
    pub fn set_selected(&mut self, index: usize) {
        if !self.titles.is_empty() {
            self.selected = index.min(self.titles.len() - 1);
        }
    }

    /// Replaces the titles.
    pub fn set_titles(&mut self, titles: impl IntoIterator<Item = impl Into<String>>) {
        self.titles = titles.into_iter().map(Into::into).collect();
        self.set_selected(self.selected);
    }

    fn move_selection(&mut self, delta: isize) {
        if self.titles.is_empty() {
            return;
        }
        let count = self.titles.len() as isize;
        self.selected = (self.selected as isize + delta).rem_euclid(count) as usize;
    }
}

impl Widget for Tabs {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let inner = constraints.deflate(self.padding);
        let mut page = Size::ZERO;
        for child in children {
            page = page.max(child.measure(ctx, inner));
        }
        let width = if constraints.max.width.is_finite() {
            constraints.max.width
        } else {
            page.width + self.padding.horizontal_sum()
        };
        constraints.constrain(Size::new(
            width,
            self.tab_height + page.height + self.padding.vertical_sum(),
        ))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        self.rect = rect;
        self.tab_rects.clear();
        let count = self.titles.len().max(1);
        let tab_width = rect.width / count as f32;
        for index in 0..self.titles.len() {
            self.tab_rects.push(Rect::new(
                rect.x + index as f32 * tab_width,
                rect.y,
                tab_width,
                self.tab_height,
            ));
        }
        let page = Rect::new(
            rect.x + self.padding.left,
            rect.y + self.tab_height + self.padding.top,
            (rect.width - self.padding.horizontal_sum()).max(0.0),
            (rect.height - self.tab_height - self.padding.vertical_sum()).max(0.0),
        );
        for (index, child) in children.iter_mut().enumerate() {
            if index == self.selected {
                child.layout(ctx, page);
            } else {
                child.layout(ctx, Rect::ZERO);
            }
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let bar = Rect::new(self.rect.x, self.rect.y, self.rect.width, self.tab_height);
        ctx.painter.fill_rect(bar, ctx.theme.background);

        let style = ctx.theme.text_style();
        for (index, title) in self.titles.iter().enumerate() {
            let Some(tab) = self.tab_rects.get(index) else {
                continue;
            };
            let selected = index == self.selected;
            let text_style = if selected {
                style.clone()
            } else {
                ctx.theme.muted_text_style()
            };
            let shaped = ctx.text.shape(title, &text_style, None);
            let origin = rustui_core::geometry::Point::new(
                tab.x + (tab.width - shaped.metrics.size.width) / 2.0,
                tab.y + (tab.height - shaped.metrics.size.height) / 2.0,
            );
            for run in shaped.runs() {
                ctx.painter.draw_text(origin, run);
            }
            if selected {
                ctx.painter.fill_rect(
                    Rect::new(tab.x, tab.bottom() - 2.0, tab.width, 2.0),
                    ctx.theme.accent,
                );
            }
        }
        ctx.painter.fill_rect(
            Rect::new(bar.x, bar.bottom() - 1.0, bar.width, 1.0),
            ctx.theme.border,
        );
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        match event {
            Event::Pointer(pointer)
                if pointer.kind == PointerKind::Down
                    && pointer.button == Some(PointerButton::Primary) =>
            {
                if let Some(index) = self
                    .tab_rects
                    .iter()
                    .position(|tab| tab.contains(pointer.position))
                {
                    if self.selected != index {
                        self.selected = index;
                        ctx.request_redraw();
                    }
                    return EventResult::HANDLED;
                }
                EventResult::IGNORED
            }
            Event::Keyboard(key) if key.is_pressed() => match key.named() {
                Some(NamedKey::ArrowLeft) => {
                    self.move_selection(-1);
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                Some(NamedKey::ArrowRight) => {
                    self.move_selection(1);
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                Some(NamedKey::Home) => {
                    self.selected = 0;
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                Some(NamedKey::End) => {
                    if !self.titles.is_empty() {
                        self.selected = self.titles.len() - 1;
                    }
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                _ => EventResult::IGNORED,
            },
            _ => EventResult::IGNORED,
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::TabPanel;
    }
}

#[cfg(test)]
mod tests {
    use rustui_core::event::EventPhase;
    use rustui_core::id::WidgetId;
    use rustui_core::keyboard::{Key, KeyEvent, KeyState, Modifiers};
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

    fn tabs() -> WidgetNode {
        WidgetNode::new(Tabs::new(["One", "Two"]))
            .child(WidgetNode::new(Label::new("first")))
            .child(WidgetNode::new(Label::new("second")))
    }

    #[test]
    fn only_the_selected_page_is_laid_out() {
        let mut root = tabs();
        measure_and_layout(&mut root, Size::new(300.0, 200.0));
        assert!(root.children()[0].rect().height > 0.0);
        assert_eq!(root.children()[1].rect(), Rect::ZERO);
    }

    #[test]
    fn clicking_a_tab_selects_it() {
        let mut root = tabs();
        measure_and_layout(&mut root, Size::new(300.0, 200.0));
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        let mut pointer = rustui_core::event::PointerEvent::new(
            rustui_core::geometry::Point::new(250.0, 10.0),
            PointerKind::Down,
        );
        pointer.button = Some(PointerButton::Primary);
        assert!(root.dispatch_event(&mut ctx, &Event::Pointer(pointer)).handled);
        measure_and_layout(&mut root, Size::new(300.0, 200.0));
        assert!(root.children()[1].rect().height > 0.0);
        assert_eq!(root.children()[0].rect(), Rect::ZERO);
    }

    #[test]
    fn arrow_keys_cycle_selection() {
        let mut root = tabs();
        measure_and_layout(&mut root, Size::new(300.0, 200.0));
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        let right = Event::Keyboard(KeyEvent::new(
            Key::Named(NamedKey::ArrowRight),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        assert!(root.dispatch_event(&mut ctx, &right).handled);
        measure_and_layout(&mut root, Size::new(300.0, 200.0));
        assert!(root.children()[1].rect().height > 0.0);
    }

    #[test]
    fn tab_bar_paints_titles_and_underline() {
        use rustui_render::scene::Scene;

        let mut root = tabs();
        measure_and_layout(&mut root, Size::new(300.0, 200.0));
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: Rect::new(0.0, 0.0, 300.0, 200.0),
            scale_factor: 1.0,
        };
        root.widget_mut().paint(&mut ctx, &[]);
        assert!(scene.commands().iter().any(|command| matches!(
            command,
            rustui_render::scene::PaintCommand::DrawText { .. }
        )));
        assert!(scene.commands().iter().any(|command| matches!(
            command,
            rustui_render::scene::PaintCommand::FillRect { color, .. } if *color == theme.accent
        )));
    }
}
