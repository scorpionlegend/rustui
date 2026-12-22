//! A selectable list and a grid table.

use rustui_core::accessibility::Role;
use rustui_core::color::Color;
use rustui_core::event::{Event, EventResult, PointerKind};
use rustui_core::geometry::{Constraints, Edges, Rect, Size};
use rustui_core::keyboard::{Key, KeyEvent, KeyState, Modifiers, NamedKey};

use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A vertical list with a selected item.
///
/// Up/Down (and Home/End) move the selection, Enter dispatches an activation
/// event to the selected child, and pointer movement highlights rows.
///
/// ```
/// use rustui_core::geometry::{Constraints, Size};
/// use rustui_render::text::SimpleTextSystem;
/// use rustui_widgets::{Label, List, Theme, WidgetNode};
///
/// let mut list = WidgetNode::new(List::new())
///     .child(WidgetNode::new(Label::new("one")))
///     .child(WidgetNode::new(Label::new("two")));
/// let theme = Theme::light();
/// let mut text = SimpleTextSystem::default();
/// list.measure(&mut rustui_widgets::MeasureCtx { text: &mut text, theme: &theme }, Constraints::loose(Size::new(200.0, 200.0)));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct List {
    selected: Option<usize>,
    hovered: Option<usize>,
    rects: Vec<Rect>,
    spacing: f32,
    padding: Edges,
    background: Option<Color>,
}

impl Default for List {
    fn default() -> Self {
        Self::new()
    }
}

impl List {
    /// An empty list.
    #[must_use]
    pub fn new() -> Self {
        Self {
            selected: None,
            hovered: None,
            rects: Vec::new(),
            spacing: 0.0,
            padding: Edges::new(2.0, 2.0, 2.0, 2.0),
            background: None,
        }
    }

    /// Sets the gap between rows.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Sets inner padding.
    #[must_use]
    pub fn padding(mut self, padding: Edges) -> Self {
        self.padding = padding;
        self
    }

    /// Sets the background color.
    #[must_use]
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// The selected row.
    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Selects a row.
    pub fn set_selected(&mut self, selected: Option<usize>) {
        self.selected = selected;
    }

    fn move_selection(&mut self, delta: isize, count: usize) {
        if count == 0 {
            self.selected = None;
            return;
        }
        let current = self.selected.map_or(0, |index| index as isize + delta);
        self.selected = Some(current.rem_euclid(count as isize) as usize);
    }
}

impl Widget for List {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let inner = constraints.deflate(self.padding);
        let mut width = 0.0_f32;
        let mut height = 0.0_f32;
        for (index, child) in children.iter_mut().enumerate() {
            let size = child.measure(ctx, inner);
            width = width.max(size.width);
            if index > 0 {
                height += self.spacing;
            }
            height += size.height;
        }
        constraints.constrain(Size::new(
            width + self.padding.horizontal_sum(),
            height + self.padding.vertical_sum(),
        ))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        self.rects.clear();
        let inner = rect.inset(self.padding);
        let mut y = inner.y;
        for child in children {
            let measured = child.measured_size();
            let child_rect = Rect::new(inner.x, y, inner.width, measured.height);
            child.layout(ctx, child_rect);
            self.rects.push(child_rect);
            y += measured.height + self.spacing;
        }
        if let Some(selected) = self.selected
            && selected >= self.rects.len()
        {
            self.selected = None;
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        if let Some(background) = self.background {
            ctx.painter
                .fill_rect(Rect::new(ctx.rect.x, ctx.rect.y, ctx.rect.width, ctx.rect.height), background);
        }
        if let Some(hovered) = self.hovered
            && let Some(rect) = self.rects.get(hovered)
        {
            ctx.painter.fill_rect(*rect, ctx.theme.accent.with_alpha(24));
        }
        if let Some(selected) = self.selected
            && let Some(rect) = self.rects.get(selected)
        {
            ctx.painter.fill_rect(*rect, ctx.theme.accent.with_alpha(48));
        }
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        let count = children.len();
        match event {
            Event::Keyboard(key) if key.is_pressed() => match key.named() {
                Some(NamedKey::ArrowDown) => {
                    self.move_selection(1, count);
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                Some(NamedKey::ArrowUp) => {
                    self.move_selection(-1, count);
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                Some(NamedKey::Home) => {
                    self.selected = Some(0);
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                Some(NamedKey::End) => {
                    if count > 0 {
                        self.selected = Some(count - 1);
                    }
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                Some(NamedKey::Enter) => {
                    if let Some(selected) = self.selected
                        && let Some(child) = children.get_mut(selected)
                    {
                        let rect = ctx.rect;
                        let enter = Event::Keyboard(KeyEvent::new(
                            Key::Named(NamedKey::Enter),
                            KeyState::Pressed,
                            Modifiers::NONE,
                        ));
                        let result = child.dispatch(ctx, &enter);
                        ctx.rect = rect;
                        return result;
                    }
                    EventResult::IGNORED
                }
                _ => EventResult::IGNORED,
            },
            Event::Pointer(pointer) => match pointer.kind {
                PointerKind::Move => {
                    let hovered = self
                        .rects
                        .iter()
                        .position(|rect| rect.contains(pointer.position));
                    if hovered != self.hovered {
                        self.hovered = hovered;
                        ctx.request_redraw();
                    }
                    EventResult::IGNORED
                }
                PointerKind::Up if pointer.button == Some(rustui_core::event::PointerButton::Primary) => {
                    if let Some(index) = self
                        .rects
                        .iter()
                        .position(|rect| rect.contains(pointer.position))
                    {
                        self.selected = Some(index);
                        ctx.request_redraw();
                        EventResult::HANDLED
                    } else {
                        EventResult::IGNORED
                    }
                }
                PointerKind::Leave => {
                    if self.hovered.take().is_some() {
                        ctx.request_redraw();
                    }
                    EventResult::IGNORED
                }
                _ => EventResult::IGNORED,
            },
            _ => EventResult::IGNORED,
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::List;
    }
}

/// A grid that lays children out row-major in `columns` columns.
///
/// Column widths and row heights come from the widest/tallest child in each
/// column and row, and extra horizontal space is shared between columns.
///
/// ```
/// use rustui_core::geometry::{Constraints, Size};
/// use rustui_render::text::SimpleTextSystem;
/// use rustui_widgets::{Label, Table, Theme, WidgetNode};
///
/// let mut table = WidgetNode::new(Table::new(2))
///     .child(WidgetNode::new(Label::new("Name")))
///     .child(WidgetNode::new(Label::new("Size")))
///     .child(WidgetNode::new(Label::new("main.rs")))
///     .child(WidgetNode::new(Label::new("12 KB")));
/// let theme = Theme::light();
/// let mut text = SimpleTextSystem::default();
/// table.measure(&mut rustui_widgets::MeasureCtx { text: &mut text, theme: &theme }, Constraints::loose(Size::new(300.0, 200.0)));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    columns: usize,
    spacing: f32,
    padding: Edges,
    header_rows: usize,
    background: Option<Color>,
    column_widths: Vec<f32>,
    row_heights: Vec<f32>,
}

impl Table {
    /// A table with `columns` columns.
    #[must_use]
    pub fn new(columns: usize) -> Self {
        Self {
            columns: columns.max(1),
            spacing: 0.0,
            padding: Edges::new(2.0, 4.0, 2.0, 4.0),
            header_rows: 0,
            background: None,
            column_widths: Vec::new(),
            row_heights: Vec::new(),
        }
    }

    /// Sets the gap between cells.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Sets inner padding.
    #[must_use]
    pub fn padding(mut self, padding: Edges) -> Self {
        self.padding = padding;
        self
    }

    /// Tints the first `rows` rows as a header.
    #[must_use]
    pub fn header_rows(mut self, rows: usize) -> Self {
        self.header_rows = rows;
        self
    }

    /// Sets the background color.
    #[must_use]
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }
}

impl Widget for Table {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let columns = self.columns.max(1);
        let inner = constraints.deflate(self.padding);
        let mut column_widths = vec![0.0_f32; columns];
        let mut row_heights: Vec<f32> = Vec::new();
        for (index, child) in children.iter_mut().enumerate() {
            let size = child.measure(ctx, inner);
            let column = index % columns;
            let row = index / columns;
            column_widths[column] = column_widths[column].max(size.width);
            if row_heights.len() <= row {
                row_heights.push(0.0);
            }
            row_heights[row] = row_heights[row].max(size.height);
        }
        self.column_widths = column_widths.clone();
        self.row_heights = row_heights.clone();
        let width = column_widths.iter().sum::<f32>()
            + self.spacing * (columns.saturating_sub(1)) as f32
            + self.padding.horizontal_sum();
        let height = row_heights.iter().sum::<f32>()
            + self.spacing * row_heights.len().saturating_sub(1) as f32
            + self.padding.vertical_sum();
        constraints.constrain(Size::new(width, height))
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        let columns = self.columns.max(1);
        let inner = rect.inset(self.padding);
        let gaps = self.spacing * (columns.saturating_sub(1)) as f32;
        let measured: f32 = self.column_widths.iter().sum();
        let extra = ((inner.width - measured - gaps).max(0.0)) / columns as f32;
        let widths: Vec<f32> = self.column_widths.iter().map(|width| width + extra).collect();
        let mut y = inner.y;
        for (row, row_height) in self.row_heights.clone().into_iter().enumerate() {
            let mut x = inner.x;
            for (column, width) in widths.iter().enumerate() {
                let index = row * columns + column;
                if let Some(child) = children.get_mut(index) {
                    child.layout(ctx, Rect::new(x, y, *width, row_height));
                }
                x += width + self.spacing;
            }
            y += row_height + self.spacing;
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        if let Some(background) = self.background {
            ctx.painter.fill_rect(rect, background);
        }
        if self.header_rows > 0 && !self.row_heights.is_empty() {
            let rows = self.header_rows.min(self.row_heights.len());
            let height: f32 = self.row_heights[..rows].iter().sum::<f32>()
                + self.spacing * rows.saturating_sub(1) as f32;
            ctx.painter.fill_rect(
                Rect::new(rect.x, rect.y, rect.width, height + self.padding.top),
                ctx.theme.background,
            );
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Table;
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use rustui_core::event::EventPhase;
    use rustui_core::id::WidgetId;
    use rustui_render::scene::Scene;
    use rustui_render::text::SimpleTextSystem;

    use super::*;
    use crate::label::Label;
    use crate::menu::MenuItem;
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

    fn list() -> WidgetNode {
        WidgetNode::new(List::new())
            .child(WidgetNode::new(Label::new("one")))
            .child(WidgetNode::new(Label::new("two")))
            .child(WidgetNode::new(Label::new("three")))
    }

    #[test]
    fn list_stacks_rows() {
        let mut root = list();
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        let first = root.children()[0].rect();
        let second = root.children()[1].rect();
        assert_eq!(second.y, first.bottom());
    }

    #[test]
    fn list_arrow_keys_move_the_selection() {
        let mut root = list();
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        let down = Event::Keyboard(KeyEvent::new(
            Key::Named(NamedKey::ArrowDown),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        assert!(root.dispatch_event(&mut ctx, &down).handled);
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut paint = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: Rect::new(0.0, 0.0, 200.0, 200.0),
            scale_factor: 1.0,
        };
        root.widget_mut().paint(&mut paint, &[]);
        assert_eq!(scene.commands().len(), 1, "one selection highlight");
    }

    #[test]
    fn list_enter_activates_the_selected_item() {
        let activated = Rc::new(Cell::new(false));
        let flag = Rc::clone(&activated);
        let mut root = WidgetNode::new(List::new()).child(WidgetNode::new(
            MenuItem::new("one").on_activate(move || flag.set(true)),
        ));
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        let down = Event::Keyboard(KeyEvent::new(
            Key::Named(NamedKey::ArrowDown),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        root.dispatch_event(&mut ctx, &down);
        let enter = Event::Keyboard(KeyEvent::new(
            Key::Named(NamedKey::Enter),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        root.dispatch_event(&mut ctx, &enter);
        assert!(activated.get());
    }

    #[test]
    fn table_places_children_in_a_grid() {
        let mut root = WidgetNode::new(Table::new(2))
            .child(WidgetNode::new(Label::new("aaa")))
            .child(WidgetNode::new(Label::new("b")))
            .child(WidgetNode::new(Label::new("c")))
            .child(WidgetNode::new(Label::new("dd")));
        measure_and_layout(&mut root, Size::new(300.0, 200.0));
        let first = root.children()[0].rect();
        let second = root.children()[1].rect();
        let third = root.children()[2].rect();
        assert_eq!(second.x, first.right());
        assert_eq!(third.y, first.bottom());
        assert_eq!(third.x, first.x);
    }

    #[test]
    fn table_measures_all_rows_and_columns() {
        let mut root = WidgetNode::new(Table::new(2).spacing(4.0))
            .child(WidgetNode::new(Label::new("aaa")))
            .child(WidgetNode::new(Label::new("b")))
            .child(WidgetNode::new(Label::new("c")))
            .child(WidgetNode::new(Label::new("dd")));
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        let mut ctx = MeasureCtx {
            text: &mut text,
            theme: &theme,
        };
        let size = root.measure(&mut ctx, Constraints::loose(Size::new(1000.0, 1000.0)));
        let column_width = root.children()[0].measured_size().width;
        assert!(size.width >= column_width * 2.0);
        assert!(size.height > row_height(&root) * 2.0);
    }

    fn row_height(root: &WidgetNode) -> f32 {
        root.children()[0].measured_size().height
    }

    #[test]
    fn table_header_paints_over_the_first_rows() {
        let mut root = WidgetNode::new(Table::new(1).header_rows(1))
            .child(WidgetNode::new(Label::new("head")))
            .child(WidgetNode::new(Label::new("body")));
        measure_and_layout(&mut root, Size::new(100.0, 100.0));
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: Rect::new(0.0, 0.0, 100.0, 100.0),
            scale_factor: 1.0,
        };
        root.widget_mut().paint(&mut ctx, &[]);
        assert_eq!(scene.commands().len(), 1);
    }
}
