//! Menus, menu items and context menus.

use rustui_core::accessibility::{AccessAction, AccessNode, Role};
use rustui_core::color::Color;
use rustui_core::event::{Event, EventResult, PointerButton, PointerKind};
use rustui_core::geometry::{Constraints, Edges, Point, Rect, Size};
use rustui_core::keyboard::{Key, KeyEvent, KeyState, Modifiers, NamedKey};
use rustui_render::command::Path;

use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// A vertical menu that tracks an active item.
///
/// Arrow keys move the active item, Enter dispatches an activation event to it,
/// and pointer movement highlights the item under the pointer.
///
/// ```
/// use rustui_core::geometry::{Constraints, Size};
/// use rustui_render::text::SimpleTextSystem;
/// use rustui_widgets::{Menu, MenuItem, Theme, WidgetNode};
///
/// let mut menu = WidgetNode::new(Menu::new())
///     .child(WidgetNode::new(MenuItem::new("Open")))
///     .child(WidgetNode::new(MenuItem::new("Save")));
/// let theme = Theme::light();
/// let mut text = SimpleTextSystem::default();
/// menu.measure(&mut rustui_widgets::MeasureCtx { text: &mut text, theme: &theme }, Constraints::loose(Size::new(200.0, 200.0)));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    active: Option<usize>,
    rects: Vec<Rect>,
    rect: Rect,
    padding: Edges,
    spacing: f32,
    background: Option<Color>,
    border: Option<Color>,
    radius: f32,
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

impl Menu {
    /// An empty menu.
    #[must_use]
    pub fn new() -> Self {
        Self {
            active: None,
            rects: Vec::new(),
            rect: Rect::ZERO,
            padding: Edges::new(2.0, 2.0, 2.0, 2.0),
            spacing: 0.0,
            background: None,
            border: None,
            radius: 0.0,
        }
    }

    /// Sets inner padding.
    #[must_use]
    pub fn padding(mut self, padding: Edges) -> Self {
        self.padding = padding;
        self
    }

    /// Sets the gap between items.
    #[must_use]
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// Sets the menu background.
    #[must_use]
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// Sets the menu border.
    #[must_use]
    pub fn border(mut self, color: Color) -> Self {
        self.border = Some(color);
        self
    }

    /// Sets the corner radius.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// The highlighted item.
    #[must_use]
    pub fn active(&self) -> Option<usize> {
        self.active
    }

    fn move_active(&mut self, delta: isize, count: usize) {
        if count == 0 {
            self.active = None;
            return;
        }
        let current = self.active.map_or(0, |index| index as isize + delta);
        let next = current.rem_euclid(count as isize) as usize;
        self.active = Some(next);
    }
}

impl Widget for Menu {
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
        self.rect = rect;
        self.rects.clear();
        let inner = rect.inset(self.padding);
        let count = children.len();
        let mut y = inner.y;
        for child in children {
            let measured = child.measured_size();
            let child_rect = Rect::new(inner.x, y, inner.width, measured.height);
            child.layout(ctx, child_rect);
            self.rects.push(child_rect);
            y += measured.height + self.spacing;
        }
        if let Some(active) = self.active
            && active >= count
        {
            self.active = None;
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        if let Some(background) = self.background {
            if self.radius > 0.0 {
                ctx.painter
                    .fill_path(&Path::rounded_rect(self.rect, self.radius), background);
            } else {
                ctx.painter.fill_rect(self.rect, background);
            }
        }
        if let Some(border) = self.border {
            ctx.painter.stroke_rect(self.rect, 1.0, border);
        }
        if let Some(active) = self.active
            && let Some(rect) = self.rects.get(active)
        {
            ctx.painter.fill_rect(*rect, ctx.theme.accent.with_alpha(40));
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
                    self.move_active(1, count);
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                Some(NamedKey::ArrowUp) => {
                    self.move_active(-1, count);
                    ctx.request_redraw();
                    EventResult::HANDLED
                }
                Some(NamedKey::Enter) => {
                    if let Some(active) = self.active
                        && let Some(child) = children.get_mut(active)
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
                Some(NamedKey::Escape) => {
                    self.active = None;
                    ctx.request_redraw();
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
                    if hovered != self.active {
                        self.active = hovered;
                        ctx.request_redraw();
                    }
                    EventResult::IGNORED
                }
                PointerKind::Leave => {
                    if self.active.take().is_some() {
                        ctx.request_redraw();
                    }
                    EventResult::IGNORED
                }
                _ => EventResult::IGNORED,
            },
            _ => EventResult::IGNORED,
        }
    }

    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::Menu;
    }
}

/// One row in a [`Menu`].
///
/// Activation runs the callback on Enter or a primary click. Disabled items
/// ignore activation and paint muted.
pub struct MenuItem {
    label: String,
    shortcut: Option<String>,
    enabled: bool,
    hovered: bool,
    on_activate: Option<Box<dyn FnMut()>>,
}

impl MenuItem {
    /// An enabled item labelled `label`.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
            enabled: true,
            hovered: false,
            on_activate: None,
        }
    }

    /// Shows a right-aligned shortcut hint.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Enables or disables the item.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Sets the activation callback.
    #[must_use]
    pub fn on_activate(mut self, callback: impl FnMut() + 'static) -> Self {
        self.on_activate = Some(Box::new(callback));
        self
    }

    /// The item's label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    fn activate(&mut self, ctx: &mut EventCtx<'_>) -> EventResult {
        if !self.enabled {
            return EventResult::IGNORED;
        }
        if let Some(callback) = &mut self.on_activate {
            callback();
        }
        ctx.request_redraw();
        EventResult::HANDLED
    }
}

impl Widget for MenuItem {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        _children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let style = ctx.theme.text_style();
        let label = ctx.text.measure(&self.label, &style, None);
        let shortcut = self
            .shortcut
            .as_ref()
            .map_or(0.0, |shortcut| {
                ctx.text.measure(shortcut, &ctx.theme.muted_text_style(), None)
                    .size
                    .width
                    + 24.0
            });
        constraints.constrain(Size::new(
            label.size.width + shortcut + 24.0,
            label.size.height.max(style.line_height()) + 8.0,
        ))
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        let rect = ctx.rect;
        if self.hovered && self.enabled {
            ctx.painter
                .fill_rect(rect, ctx.theme.accent.with_alpha(40));
        }
        let style = if self.enabled {
            ctx.theme.text_style()
        } else {
            ctx.theme.muted_text_style()
        };
        let origin = Point::new(rect.x + 12.0, rect.y + 4.0);
        let shaped = ctx.text.shape(&self.label, &style, None);
        for run in shaped.runs() {
            ctx.painter.draw_text(origin, run);
        }
        if let Some(shortcut) = &self.shortcut {
            let muted = ctx.theme.muted_text_style();
            let shaped = ctx.text.shape(shortcut, &muted, None);
            let x = rect.right() - 12.0 - shaped.metrics.size.width;
            for run in shaped.runs() {
                ctx.painter.draw_text(Point::new(x, origin.y), run);
            }
        }
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        match event {
            Event::Pointer(pointer) => match pointer.kind {
                PointerKind::Enter | PointerKind::Move => {
                    if !self.hovered {
                        self.hovered = true;
                        ctx.request_redraw();
                    }
                    EventResult::IGNORED
                }
                PointerKind::Leave => {
                    if self.hovered {
                        self.hovered = false;
                        ctx.request_redraw();
                    }
                    EventResult::IGNORED
                }
                PointerKind::Up
                    if pointer.button == Some(PointerButton::Primary)
                        && ctx.rect.contains(pointer.position) =>
                {
                    self.activate(ctx)
                }
                _ => EventResult::IGNORED,
            },
            Event::Keyboard(key)
                if key.is_pressed() && key.named() == Some(NamedKey::Enter) =>
            {
                self.activate(ctx)
            }
            _ => EventResult::IGNORED,
        }
    }

    fn access_action(&mut self, ctx: &mut EventCtx<'_>, action: &AccessAction) -> EventResult {
        match action {
            AccessAction::Click => self.activate(ctx),
            AccessAction::Focus => {
                let target = ctx.target;
                ctx.request_focus(target);
                EventResult::HANDLED
            }
            _ => EventResult::IGNORED,
        }
    }

    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::MenuItem;
        node.label = Some(self.label.clone());
        if self.enabled {
            node.actions.push(AccessAction::Click);
        }
        node.disabled = !self.enabled;
    }
}

/// A menu that opens at a pointer position on secondary click.
///
/// ```
/// use rustui_widgets::{ContextMenu, Menu, MenuItem, WidgetNode};
///
/// let menu = WidgetNode::new(ContextMenu::new())
///     .child(WidgetNode::new(Menu::new()).child(WidgetNode::new(MenuItem::new("Copy"))));
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContextMenu {
    open_at: Option<Point>,
    rect: Rect,
    menu_rect: Rect,
    margin: f32,
}

impl ContextMenu {
    /// A closed context menu.
    #[must_use]
    pub fn new() -> Self {
        Self {
            open_at: None,
            rect: Rect::ZERO,
            menu_rect: Rect::ZERO,
            margin: 4.0,
        }
    }

    /// Whether the menu is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open_at.is_some()
    }

    /// Opens the menu at `position`.
    pub fn open_at(&mut self, position: Point) {
        self.open_at = Some(position);
    }

    /// Closes the menu.
    pub fn close(&mut self) {
        self.open_at = None;
    }

    /// The rectangle assigned to the menu child on the last layout.
    #[must_use]
    pub fn menu_rect(&self) -> Rect {
        self.menu_rect
    }
}

impl Widget for ContextMenu {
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
        for child in children {
            match self.open_at {
                Some(position) => {
                    let measured = child.measured_size();
                    let x = position
                        .x
                        .min((rect.right() - self.margin - measured.width).max(rect.x));
                    let y = position
                        .y
                        .min((rect.bottom() - self.margin - measured.height).max(rect.y));
                    self.menu_rect = Rect::new(x, y, measured.width, measured.height);
                    child.layout(ctx, self.menu_rect);
                }
                None => {
                    self.menu_rect = Rect::ZERO;
                    child.layout(ctx, Rect::ZERO);
                }
            }
        }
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
                    && pointer.button == Some(PointerButton::Secondary)
                    && ctx.rect.contains(pointer.position) =>
            {
                self.open_at(pointer.position);
                ctx.request_redraw();
                EventResult::HANDLED
            }
            Event::Pointer(pointer)
                if self.is_open()
                    && pointer.kind == PointerKind::Down
                    && !self.menu_rect.contains(pointer.position) =>
            {
                self.close();
                ctx.request_redraw();
                EventResult::HANDLED
            }
            Event::Keyboard(key)
                if self.is_open()
                    && key.is_pressed()
                    && key.named() == Some(NamedKey::Escape) =>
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

    fn accessibility(&self, node: &mut AccessNode) {
        node.role = Role::Menu;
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

    fn menu() -> WidgetNode {
        WidgetNode::new(Menu::new().background(Color::WHITE))
            .child(WidgetNode::new(MenuItem::new("Open").shortcut("Ctrl+O")))
            .child(WidgetNode::new(MenuItem::new("Save")))
    }

    #[test]
    fn menu_stacks_items_in_a_column() {
        let mut root = menu();
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        let first = root.children()[0].rect();
        let second = root.children()[1].rect();
        assert_eq!(second.y, first.bottom());
        assert_eq!(second.width, first.width);
    }

    #[test]
    fn arrow_keys_move_the_active_item() {
        use rustui_core::keyboard::KeyState;

        let mut root = menu();
        measure_and_layout(&mut root, Size::new(200.0, 200.0));
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        let down = Event::Keyboard(KeyEvent::new(
            Key::Named(NamedKey::ArrowDown),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        assert!(root.dispatch_event(&mut ctx, &down).handled);
        // The highlight rect is recorded by painting.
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
        assert_eq!(scene.commands().len(), 2, "background plus one highlight");
    }

    #[test]
    fn enter_activates_the_active_item() {
        use rustui_core::keyboard::KeyState;

        let activated = Rc::new(Cell::new(0));
        let first = Rc::clone(&activated);
        let mut root = WidgetNode::new(Menu::new())
            .child(WidgetNode::new(
                MenuItem::new("Open").on_activate(move || first.set(first.get() + 1)),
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
        assert_eq!(activated.get(), 1);
    }

    #[test]
    fn disabled_items_do_not_activate() {
        use rustui_core::keyboard::KeyState;

        let activated = Rc::new(Cell::new(false));
        let flag = Rc::clone(&activated);
        let mut item = MenuItem::new("Open")
            .enabled(false)
            .on_activate(move || flag.set(true));
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        let enter = Event::Keyboard(KeyEvent::new(
            Key::Named(NamedKey::Enter),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        let result = item.event(&mut ctx, &mut [], &enter);
        assert_eq!(result, EventResult::IGNORED);
        assert!(!activated.get());
    }

    #[test]
    fn context_menu_opens_at_the_pointer_and_closes() {
        use rustui_core::event::PointerEvent;

        let mut root = WidgetNode::new(ContextMenu::new())
            .child(WidgetNode::new(Menu::new()).child(WidgetNode::new(MenuItem::new("Copy"))));
        measure_and_layout(&mut root, Size::new(200.0, 100.0));

        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        ctx.rect = Rect::new(0.0, 0.0, 200.0, 100.0);
        let mut press = PointerEvent::new(Point::new(40.0, 30.0), PointerKind::Down);
        press.button = Some(PointerButton::Secondary);
        assert!(root.dispatch_event(&mut ctx, &Event::Pointer(press)).handled);

        measure_and_layout(&mut root, Size::new(200.0, 100.0));
        let menu_rect = root.children()[0].rect();
        assert_eq!(menu_rect.x, 40.0);
        assert_eq!(menu_rect.y, 30.0);

        let escape = Event::Keyboard(KeyEvent::new(
            Key::Named(NamedKey::Escape),
            KeyState::Pressed,
            Modifiers::NONE,
        ));
        assert!(root.dispatch_event(&mut ctx, &escape).handled);
        measure_and_layout(&mut root, Size::new(200.0, 100.0));
        assert_eq!(root.children()[0].rect(), Rect::ZERO);
    }

    #[test]
    fn menu_item_paints_label_and_shortcut() {
        let mut item = MenuItem::new("Open").shortcut("Ctrl+O");
        let mut scene = Scene::new();
        let mut text = SimpleTextSystem::default();
        let theme = Theme::light();
        let mut ctx = PaintCtx {
            painter: &mut scene,
            text: &mut text,
            theme: &theme,
            rect: Rect::new(0.0, 0.0, 150.0, 24.0),
            scale_factor: 1.0,
        };
        item.paint(&mut ctx, &[]);
        let texts = scene
            .commands()
            .iter()
            .filter(|command| matches!(command, rustui_render::scene::PaintCommand::DrawText { .. }))
            .count();
        assert_eq!(texts, 2, "label and shortcut");
    }
}
