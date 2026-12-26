//! The retained widget tree: layout, painting, focus and event routing.

use etui_core::accessibility::{AccessAction, AccessNode};
use etui_core::event::{DragDropEvent, Event, EventPhase, PointerEvent, PointerKind};
use etui_core::geometry::{Constraints, Point, Rect, Size};
use etui_core::id::WidgetId;
use etui_core::ime::ImeContext;
use etui_core::keyboard::NamedKey;
use etui_render::damage::DamageRegion;
use etui_render::painter::Painter;
use etui_render::text::TextSystem;

use crate::accelerator::Accelerator;
use crate::context::{EventCtx, EventServices, LayoutCtx, MeasureCtx};
use crate::node::WidgetNode;
use crate::theme::Theme;

/// What happened during an event dispatch.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DispatchOutcome {
    /// Whether a widget consumed the event.
    pub handled: bool,
    /// Whether the UI needs repainting.
    pub redraw: bool,
    /// The region that needs repainting, when widgets reported one.
    ///
    /// Applications can pass this to a renderer's partial repaint so a caret
    /// blink only touches the caret instead of the whole window.
    pub damage: DamageRegion,
    /// Whether the IME context should be pushed to the platform again.
    pub ime_update: bool,
    /// Whether keyboard focus moved.
    pub focus_changed: bool,
    /// Cursor requested by the hovered/handling widget.
    pub cursor: Option<etui_core::cursor::CursorIcon>,
}

/// A widget tree with focus, pointer capture, hover and accelerator state.
pub struct WidgetTree {
    root: WidgetNode,
    focus: Option<WidgetId>,
    pointer_capture: Option<WidgetId>,
    hovered: Option<WidgetId>,
    accelerators: Vec<(Accelerator, WidgetId)>,
}

impl WidgetTree {
    /// Creates a tree around `root`.
    #[must_use]
    pub fn new(root: WidgetNode) -> Self {
        Self {
            root,
            focus: None,
            pointer_capture: None,
            hovered: None,
            accelerators: Vec::new(),
        }
    }

    /// The widget holding pointer capture, if any.
    #[must_use]
    pub fn pointer_capture(&self) -> Option<WidgetId> {
        self.pointer_capture
    }

    /// The widget under the pointer, if any.
    #[must_use]
    pub fn hovered(&self) -> Option<WidgetId> {
        self.hovered
    }

    /// Routes `accelerator` to `id` whenever it is pressed.
    pub fn add_accelerator(&mut self, id: WidgetId, accelerator: Accelerator) {
        self.accelerators.push((accelerator, id));
    }

    /// Removes every registered accelerator.
    pub fn clear_accelerators(&mut self) {
        self.accelerators.clear();
    }

    /// Sends a synthetic pointer event to one widget.
    fn send_pointer(&mut self, id: WidgetId, position: Point, kind: PointerKind) {
        let Some(path) = self.root.path_to(id) else {
            return;
        };
        let mut ctx = EventCtx::new(EventPhase::Target, id, None);
        let event = Event::Pointer(PointerEvent::new(position, kind));
        if let Some(node) = self.root.node_at_mut(&path) {
            node.dispatch(&mut ctx, &event);
        }
    }

    /// Updates hover state, sending Leave and Enter events on changes.
    fn update_hover(&mut self, position: Point) {
        let candidate = self.root.hit_test(position);
        if candidate == self.hovered {
            return;
        }
        if let Some(old) = self.hovered.take() {
            self.send_pointer(old, position, PointerKind::Leave);
        }
        if let Some(new) = candidate {
            self.send_pointer(new, position, PointerKind::Enter);
            self.hovered = Some(new);
        }
    }

    fn clear_hover(&mut self, position: Point) {
        if let Some(old) = self.hovered.take() {
            self.send_pointer(old, position, PointerKind::Leave);
        }
    }

    /// The root node.
    #[must_use]
    pub fn root(&self) -> &WidgetNode {
        &self.root
    }

    /// The root node, mutably.
    pub fn root_mut(&mut self) -> &mut WidgetNode {
        &mut self.root
    }

    /// The currently focused widget.
    #[must_use]
    pub fn focused(&self) -> Option<WidgetId> {
        self.focus
    }

    /// Measures and arranges the tree in a viewport.
    pub fn layout(
        &mut self,
        text: &mut dyn TextSystem,
        theme: &Theme,
        viewport: Size,
        scale_factor: f32,
    ) {
        let constraints = Constraints::tight(viewport);
        {
            let mut ctx = MeasureCtx { text, theme };
            self.root.measure(&mut ctx, constraints);
        }
        let mut ctx = LayoutCtx {
            text,
            theme,
            scale_factor,
        };
        self.root
            .layout(&mut ctx, Rect::from_origin_size(Point::ZERO, viewport));
    }

    /// Paints the tree.
    pub fn paint(
        &mut self,
        painter: &mut dyn Painter,
        text: &mut dyn TextSystem,
        theme: &Theme,
        scale_factor: f32,
    ) {
        self.root.paint(painter, text, theme, scale_factor);
    }

    /// Routes an event through capture, target and bubble phases.
    pub fn dispatch(&mut self, event: &Event, services: &mut EventServices<'_>) -> DispatchOutcome {
        if let Event::Pointer(pointer) = event {
            match pointer.kind {
                PointerKind::Move => self.update_hover(pointer.position),
                PointerKind::Leave => self.clear_hover(pointer.position),
                _ => {}
            }
        }
        let target = self.event_target(event);
        let path = target.and_then(|id| self.root.path_to(id));
        let fallback_target = target.unwrap_or_else(|| self.root.id());

        let mut ctx = EventCtx::new(
            EventPhase::Target,
            fallback_target,
            services.clipboard.as_deref_mut(),
        );
        let mut handled = false;
        let mut redraw = false;
        let mut ime_update = false;

        if let Some(path) = &path {
            let len = path.len();

            for depth in 0..len {
                if ctx.is_stopped() {
                    break;
                }
                ctx.phase = EventPhase::Capture;
                if let Some(node) = self.root.node_at_mut(&path[..depth]) {
                    let result = node.dispatch(&mut ctx, event);
                    handled |= result.handled;
                    redraw |= result.redraw;
                    ime_update |= result.ime_update;
                    if result.stop_propagation {
                        ctx.stop_propagation();
                    }
                }
            }

            if !ctx.is_stopped() {
                ctx.phase = EventPhase::Target;
                if let Some(node) = self.root.node_at_mut(path) {
                    let result = node.dispatch(&mut ctx, event);
                    handled |= result.handled;
                    redraw |= result.redraw;
                    ime_update |= result.ime_update;
                    if result.stop_propagation {
                        ctx.stop_propagation();
                    }
                }
            }

            for depth in (0..len).rev() {
                if ctx.is_stopped() {
                    break;
                }
                ctx.phase = EventPhase::Bubble;
                if let Some(node) = self.root.node_at_mut(&path[..depth]) {
                    let result = node.dispatch(&mut ctx, event);
                    handled |= result.handled;
                    redraw |= result.redraw;
                    ime_update |= result.ime_update;
                    if result.stop_propagation {
                        ctx.stop_propagation();
                    }
                }
            }
        } else {
            ctx.phase = EventPhase::Target;
            let result = self.root.dispatch(&mut ctx, event);
            handled |= result.handled;
            redraw |= result.redraw;
            ime_update |= result.ime_update;
        }

        let focus_request = ctx.focus_request;
        redraw |= ctx.redraw_requested;
        ime_update |= ctx.ime_update_requested;

        if matches!(event, Event::Pointer(pointer) if pointer.kind == PointerKind::Up) {
            self.pointer_capture = None;
        }
        if let Some(capture) = ctx.take_capture_request() {
            self.pointer_capture = capture;
        }

        let mut focus_changed = false;
        if let Some(id) = focus_request {
            focus_changed = self.set_focus(Some(id));
            if focus_changed {
                redraw = true;
                ime_update = true;
            }
        }

        if !handled
            && let Event::Keyboard(key) = event
            && key.is_pressed()
            && key.named() == Some(NamedKey::Tab)
            && self.focus_next(key.modifiers.shift())
        {
            handled = true;
            redraw = true;
            ime_update = true;
            focus_changed = true;
        }

        let redraw = redraw || handled;
        let mut damage = DamageRegion::new();
        for rect in ctx.damaged() {
            damage.add(*rect);
        }
        if redraw && damage.is_empty()
            && let Some(rect) = target.and_then(|id| self.root.rect_of(id))
        {
            // Conservative fallback: a widget asked for a repaint without
            // saying where, so repaint its rectangle.
            damage.add(rect);
        }

        DispatchOutcome {
            handled,
            redraw,
            damage,
            ime_update,
            focus_changed,
            cursor: ctx.cursor_request(),
        }
    }

    /// Routes an accessibility action to the widget with `id`.
    ///
    /// Platform adapters hand actions back as `(WidgetId, AccessAction)`;
    /// applications forward them here. A `Focus` action also sets keyboard
    /// focus on the widget.
    pub fn dispatch_accessibility(
        &mut self,
        id: WidgetId,
        action: AccessAction,
        services: &mut EventServices<'_>,
    ) -> DispatchOutcome {
        let Some(path) = self.root.path_to(id) else {
            return DispatchOutcome::default();
        };
        let mut ctx = EventCtx::new(EventPhase::Target, id, services.clipboard.as_deref_mut());
        let mut handled = false;
        let mut redraw = false;
        if let Some(node) = self.root.node_at_mut(&path) {
            let result = node.access_action(&mut ctx, &action);
            handled = result.handled;
            redraw = result.redraw;
            if result.stop_propagation {
                ctx.stop_propagation();
            }
        }
        let mut focus_changed = false;
        if matches!(action, AccessAction::Focus) {
            focus_changed = self.set_focus(Some(id));
            handled = true;
            redraw = true;
        }
        let mut damage = DamageRegion::new();
        for rect in ctx.damaged() {
            damage.add(*rect);
        }
        if redraw
            && damage.is_empty()
            && let Some(rect) = self.root.rect_of(id)
        {
            damage.add(rect);
        }
        DispatchOutcome {
            handled,
            redraw: redraw || handled,
            damage,
            ime_update: false,
            focus_changed,
            cursor: ctx.cursor_request(),
        }
    }

    /// Toggles blinking carets and returns the region that needs repainting.
    ///
    /// Applications call this from their blink timer and pass the result to a
    /// partial repaint. Only focused widgets with an animated caret report
    /// damage.
    pub fn blink_caret(&mut self) -> DamageRegion {
        let mut damage = DamageRegion::new();
        if let Some(rect) = self.root.blink_caret() {
            damage.add(rect);
        }
        damage
    }

    fn event_target(&self, event: &Event) -> Option<WidgetId> {
        if let Event::Keyboard(key) = event
            && key.is_pressed()
            && let Some((_, id)) = self
                .accelerators
                .iter()
                .find(|(accelerator, _)| accelerator.matches(key))
        {
            return Some(*id);
        }
        match event {
            Event::Pointer(pointer) => self
                .pointer_capture
                .or_else(|| self.root.hit_test(pointer.position)),
            Event::Wheel(wheel) => self.root.hit_test(wheel.position),
            Event::Keyboard(_) | Event::Ime(_) | Event::Text(_) => self.focus,
            Event::Focus(_) => self.focus,
            Event::DragDrop(
                DragDropEvent::Enter { position, .. }
                | DragDropEvent::Over { position }
                | DragDropEvent::Drop { position, .. },
            ) => self.root.hit_test(*position),
            _ => None,
        }
    }

    /// Focuses `id` if it is focusable.
    ///
    /// Returns whether focus changed.
    pub fn set_focus(&mut self, id: Option<WidgetId>) -> bool {
        if self.focus == id {
            return false;
        }
        if let Some(id) = id {
            let Some(path) = self.root.path_to(id) else {
                return false;
            };
            let Some(node) = self.root.node_at_mut(&path) else {
                return false;
            };
            if !node.widget().focusable() {
                return false;
            }
        }

        if let Some(old) = self.focus
            && let Some(path) = self.root.path_to(old)
            && let Some(node) = self.root.node_at_mut(&path)
        {
            node.focus_changed(false);
        }

        self.focus = id;

        if let Some(new) = id
            && let Some(path) = self.root.path_to(new)
            && let Some(node) = self.root.node_at_mut(&path)
        {
            node.focus_changed(true);
        }
        true
    }

    /// Moves focus to the next (or previous) focusable widget.
    ///
    /// Returns whether focus changed.
    pub fn focus_next(&mut self, reverse: bool) -> bool {
        let mut ids = Vec::new();
        self.root.collect_focusables(&mut ids);
        if ids.is_empty() {
            return false;
        }
        let current = self
            .focus
            .and_then(|id| ids.iter().position(|&candidate| candidate == id));
        let next = match (current, reverse) {
            (Some(index), false) => (index + 1) % ids.len(),
            (Some(index), true) => (index + ids.len() - 1) % ids.len(),
            (None, false) => 0,
            (None, true) => ids.len() - 1,
        };
        self.set_focus(Some(ids[next]))
    }

    /// Clears focus.
    pub fn clear_focus(&mut self) -> bool {
        self.set_focus(None)
    }

    /// The IME context of the focused text client.
    pub fn ime_context(&mut self) -> Option<ImeContext> {
        let id = self.focus?;
        let path = self.root.path_to(id)?;
        self.root.node_at_mut(&path)?.ime_context()
    }

    /// Builds the accessibility tree.
    #[must_use]
    pub fn accessibility_tree(&self) -> AccessNode {
        let mut tree = self.root.accessibility();
        if let Some(focus) = self.focus {
            tree.mark_focused(focus);
        }
        tree
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::containers::Column;
    use crate::text_input::TextInput;
    use etui_core::event::{EventResult, PointerButton, PointerEvent, PointerKind};
    use etui_core::ime::ImeEvent;
    use etui_core::keyboard::{Key, KeyEvent, KeyState, Modifiers, NamedKey};
    use etui_render::text::SimpleTextSystem;

    use crate::widget::Widget;

    fn tree_with_input() -> (WidgetTree, WidgetId) {
        let input = WidgetNode::new(TextInput::new());
        let id = input.id();
        let root = WidgetNode::new(Column::new(0.0)).child(input);
        let mut tree = WidgetTree::new(root);
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(200.0, 100.0), 1.0);
        (tree, id)
    }

    #[test]
    fn tab_focuses_text_input_and_ime_routes_to_it() {
        let (mut tree, id) = tree_with_input();
        let mut services = EventServices::new();
        let tab = KeyEvent::new(
            Key::Named(NamedKey::Tab),
            KeyState::Pressed,
            Modifiers::NONE,
        );

        let outcome = tree.dispatch(&Event::Keyboard(tab), &mut services);
        assert!(outcome.handled);
        assert!(outcome.focus_changed);
        assert_eq!(tree.focused(), Some(id));

        let outcome = tree.dispatch(&Event::Ime(ImeEvent::preedit("かな")), &mut services);
        assert!(outcome.handled);
        assert!(outcome.ime_update);

        let context = tree.ime_context().expect("focused text client");
        assert!(context.allowed);
        assert_eq!(
            context
                .surrounding_text
                .expect("surrounding text")
                .selection,
            0..0
        );
    }

    #[test]
    fn pointer_press_focuses_the_hit_widget() {
        let (mut tree, id) = tree_with_input();
        let mut services = EventServices::new();
        let pointer = PointerEvent::new(Point::new(10.0, 10.0), PointerKind::Down)
            .with_button(PointerButton::Primary);

        let outcome = tree.dispatch(&Event::Pointer(pointer), &mut services);
        assert!(outcome.handled);
        assert_eq!(tree.focused(), Some(id));
    }

    #[test]
    fn hit_testing_survives_resize_and_scale_changes() {
        let input = WidgetNode::new(TextInput::new());
        let id = input.id();
        let root = WidgetNode::new(Column::new(0.0)).child(input);
        let mut tree = WidgetTree::new(root);
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();

        // Initial layout at 1x.
        tree.layout(&mut text, &theme, Size::new(200.0, 100.0), 1.0);
        let field = tree.root().children()[0].rect();
        assert_eq!(
            tree.root().hit_test(field.center()),
            Some(id),
            "the field is hit before resizing"
        );

        // Shrink the window: everything is re-laid-out for the new viewport.
        tree.layout(&mut text, &theme, Size::new(120.0, 60.0), 1.0);
        let field = tree.root().children()[0].rect();
        assert_eq!(
            tree.root().hit_test(field.center()),
            Some(id),
            "the field is hit at its new position after resizing"
        );
        assert_eq!(
            tree.root().hit_test(etui_core::geometry::Point::new(150.0, 50.0)),
            None,
            "points outside the shrunken viewport miss"
        );

        // A scale-factor change keeps layout in logical pixels, so hit
        // testing with logical pointer coordinates is unaffected.
        tree.layout(&mut text, &theme, Size::new(120.0, 60.0), 2.0);
        let field = tree.root().children()[0].rect();
        assert_eq!(
            tree.root().hit_test(field.center()),
            Some(id),
            "the field is hit after a scale-factor change"
        );
    }

    #[test]
    fn resize_and_scale_changes_keep_hit_testing_consistent() {
        use crate::context::EventServices;
        use etui_render::scene::Scene;

        let (mut tree, id) = tree_with_input();
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        let mut services = EventServices::new();

        // Focus the text input and build an active selection.
        let tab = KeyEvent::new(
            Key::Named(NamedKey::Tab),
            KeyState::Pressed,
            Modifiers::NONE,
        );
        tree.dispatch(&Event::Keyboard(tab), &mut services);
        assert_eq!(tree.focused(), Some(id));
        tree.dispatch(&Event::Text("abcdef".into()), &mut services);
        let shift_left = KeyEvent::new(
            Key::Named(NamedKey::ArrowLeft),
            KeyState::Pressed,
            Modifiers::SHIFT,
        );
        tree.dispatch(&Event::Keyboard(shift_left.clone()), &mut services);
        tree.dispatch(&Event::Keyboard(shift_left), &mut services);

        // Logical layout and hit testing are identical at every scale factor.
        let mut reference = None;
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            tree.layout(&mut text, &theme, Size::new(200.0, 100.0), scale);
            let rect = tree.root().children()[0].rect();
            if let Some(reference) = reference {
                assert_eq!(rect, reference, "layout is scale-independent at {scale}x");
            }
            reference = Some(rect);
            assert_eq!(
                tree.root().hit_test(rect.center()),
                Some(id),
                "hit testing resolves the field at {scale}x"
            );
        }

        // Resize: dispatch the window event, relayout, and confirm the rects
        // are not stale.
        let before = tree.root().children()[0].rect();
        tree.dispatch(&Event::Resized(Size::new(120.0, 60.0)), &mut services);
        tree.layout(&mut text, &theme, Size::new(120.0, 60.0), 2.0);
        let after = tree.root().children()[0].rect();
        assert_ne!(before, after, "the resize relayout changed the field rect");
        assert_eq!(tree.root().hit_test(after.center()), Some(id));
        assert_eq!(
            tree.root().hit_test(Point::new(150.0, 50.0)),
            None,
            "a point outside the shrunken viewport misses; stale geometry would hit"
        );

        // A scale-factor change is dispatched and relaid out the same way.
        tree.dispatch(&Event::ScaleFactorChanged(1.25), &mut services);
        tree.layout(&mut text, &theme, Size::new(120.0, 60.0), 1.25);
        let after_scale = tree.root().children()[0].rect();
        assert_eq!(after_scale, after, "scale changes keep logical rects");
        assert_eq!(tree.root().hit_test(after_scale.center()), Some(id));

        // With the input focused and a selection active, the IME context
        // survives; the caret is reported inside the field and follows it.
        let mut scene = Scene::default();
        tree.paint(&mut scene, &mut text, &theme, 1.25);
        let context = tree.ime_context().expect("focused client");
        assert!(context.allowed);
        let caret = context.cursor_area;
        assert!(
            caret.x >= after.x && caret.x <= after.right(),
            "the caret is inside the field horizontally"
        );
        assert!(
            caret.y >= after.y && caret.y <= after.bottom(),
            "the caret is inside the field vertically"
        );

        let right = KeyEvent::new(
            Key::Named(NamedKey::ArrowRight),
            KeyState::Pressed,
            Modifiers::NONE,
        );
        tree.dispatch(&Event::Keyboard(right), &mut services);
        let mut scene = Scene::default();
        tree.paint(&mut scene, &mut text, &theme, 1.25);
        let moved = tree.ime_context().expect("focused client").cursor_area;
        assert!(
            moved.x >= caret.x,
            "the caret follows the cursor after a scale change"
        );
    }

    #[test]
    fn focus_cycles_only_through_focusable_widgets() {
        let (mut tree, id) = tree_with_input();
        assert!(tree.focus_next(false));
        assert_eq!(tree.focused(), Some(id));
        assert!(!tree.focus_next(false), "only one focusable widget");
        assert!(tree.clear_focus());
        assert_eq!(tree.focused(), None);
    }

    #[test]
    fn caret_blink_damages_only_the_caret() {
        let (mut tree, _id) = tree_with_input();
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        let mut services = EventServices::new();
        let tab = KeyEvent::new(
            Key::Named(NamedKey::Tab),
            KeyState::Pressed,
            Modifiers::NONE,
        );
        tree.dispatch(&Event::Keyboard(tab), &mut services);

        // The caret rect is computed while painting.
        let mut scene = etui_render::scene::Scene::default();
        tree.paint(&mut scene, &mut text, &theme, 1.0);

        let damage = tree.blink_caret();
        assert_eq!(damage.len(), 1);
        let caret = damage.bounds().expect("caret damage");
        assert!(caret.width <= 2.0, "only the caret is damaged: {caret:?}");
        assert!(caret.height > 0.0);

        // Blinking again damages the same small area.
        let again = tree.blink_caret().bounds().expect("caret damage");
        assert_eq!(again, caret);
    }

    struct Recorder {
        log: std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>,
        size: Size,
        capture: bool,
    }

    impl Widget for Recorder {
        fn measure(
            &mut self,
            _ctx: &mut MeasureCtx<'_>,
            _children: &mut [WidgetNode],
            constraints: Constraints,
        ) -> Size {
            constraints.constrain(self.size)
        }

        fn event(
            &mut self,
            ctx: &mut EventCtx<'_>,
            _children: &mut [WidgetNode],
            event: &Event,
        ) -> EventResult {
            match event {
                Event::Pointer(pointer) => match pointer.kind {
                    PointerKind::Down => {
                        self.log.borrow_mut().push("down");
                        if self.capture {
                            ctx.capture_pointer();
                        }
                        EventResult::HANDLED
                    }
                    PointerKind::Move => {
                        self.log.borrow_mut().push("move");
                        EventResult::HANDLED
                    }
                    PointerKind::Up => {
                        self.log.borrow_mut().push("up");
                        ctx.release_pointer();
                        EventResult::HANDLED
                    }
                    PointerKind::Enter => {
                        self.log.borrow_mut().push("enter");
                        EventResult::IGNORED
                    }
                    PointerKind::Leave => {
                        self.log.borrow_mut().push("leave");
                        EventResult::IGNORED
                    }
                    _ => EventResult::IGNORED,
                },
                Event::Keyboard(_) => {
                    self.log.borrow_mut().push("key");
                    EventResult::HANDLED
                }
                _ => EventResult::IGNORED,
            }
        }

        fn access_action(
            &mut self,
            _ctx: &mut EventCtx<'_>,
            action: &AccessAction,
        ) -> EventResult {
            self.log.borrow_mut().push(match action {
                AccessAction::Click => "access-click",
                AccessAction::Focus => "access-focus",
                _ => "access",
            });
            EventResult::HANDLED
        }
    }

    fn recorder(
        log: &std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>,
        capture: bool,
    ) -> WidgetNode {
        WidgetNode::new(Recorder {
            log: std::rc::Rc::clone(log),
            size: Size::new(20.0, 20.0),
            capture,
        })
    }

    fn pointer_event(position: Point, kind: PointerKind) -> Event {
        Event::Pointer(PointerEvent::new(position, kind))
    }

    #[test]
    fn captured_pointer_keeps_receiving_events_outside_its_rect() {
        let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let child = recorder(&log, true);
        let id = child.id();
        let mut tree = WidgetTree::new(WidgetNode::new(Column::new(0.0)).child(child));
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(200.0, 100.0), 1.0);
        let mut services = EventServices::new();

        tree.dispatch(&pointer_event(Point::new(5.0, 5.0), PointerKind::Down), &mut services);
        assert_eq!(tree.pointer_capture(), Some(id));

        tree.dispatch(&pointer_event(Point::new(150.0, 80.0), PointerKind::Move), &mut services);
        assert_eq!(*log.borrow(), vec!["down", "move"]);

        tree.dispatch(&pointer_event(Point::new(150.0, 80.0), PointerKind::Up), &mut services);
        assert_eq!(tree.pointer_capture(), None);

        tree.dispatch(&pointer_event(Point::new(150.0, 80.0), PointerKind::Move), &mut services);
        assert_eq!(*log.borrow(), vec!["down", "move", "up"]);
    }

    #[test]
    fn hover_sends_enter_and_leave() {
        let first = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let second = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let mut tree = WidgetTree::new(
            WidgetNode::new(Column::new(0.0))
                .child(recorder(&first, false))
                .child(recorder(&second, false)),
        );
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(200.0, 100.0), 1.0);
        let mut services = EventServices::new();

        tree.dispatch(&pointer_event(Point::new(5.0, 5.0), PointerKind::Move), &mut services);
        assert_eq!(*first.borrow(), vec!["enter", "move"]);
        tree.dispatch(&pointer_event(Point::new(5.0, 25.0), PointerKind::Move), &mut services);
        assert_eq!(*first.borrow(), vec!["enter", "move", "leave"]);
        assert_eq!(*second.borrow(), vec!["enter", "move"]);
        tree.dispatch(&pointer_event(Point::new(150.0, 80.0), PointerKind::Move), &mut services);
        assert_eq!(*second.borrow(), vec!["enter", "move", "leave"]);
        assert_eq!(tree.hovered(), Some(tree.root().id()), "hover falls back to the root");
    }

    #[test]
    fn accessibility_actions_route_to_the_target_widget() {
        let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let child = recorder(&log, false);
        let id = child.id();
        let mut tree = WidgetTree::new(WidgetNode::new(Column::new(0.0)).child(child));
        let mut services = EventServices::new();

        let outcome = tree.dispatch_accessibility(id, AccessAction::Click, &mut services);
        assert!(outcome.handled);
        assert_eq!(*log.borrow(), vec!["access-click"]);

        let outcome = tree.dispatch_accessibility(
            WidgetId::from_raw(9999),
            AccessAction::Click,
            &mut services,
        );
        assert!(!outcome.handled, "unknown widget ids are ignored");
    }

    #[test]
    fn accessibility_focus_sets_keyboard_focus() {
        let (mut tree, id) = tree_with_input();
        let mut services = EventServices::new();
        let outcome = tree.dispatch_accessibility(id, AccessAction::Focus, &mut services);
        assert!(outcome.focus_changed);
        assert_eq!(tree.focused(), Some(id));
    }

    #[test]
    fn accessibility_click_activates_a_button() {
        let activated = std::rc::Rc::new(std::cell::Cell::new(false));
        let flag = std::rc::Rc::clone(&activated);
        let button =
            WidgetNode::new(crate::button::Button::new("go").on_click(move || flag.set(true)));
        let id = button.id();
        let mut tree = WidgetTree::new(WidgetNode::new(Column::new(0.0)).child(button));
        let mut services = EventServices::new();
        let outcome = tree.dispatch_accessibility(id, AccessAction::Click, &mut services);
        assert!(outcome.handled);
        assert!(activated.get());
    }

    #[test]
    fn accessibility_set_value_updates_a_text_input() {
        let (mut tree, id) = tree_with_input();
        tree.set_focus(Some(id));
        let mut services = EventServices::new();
        let outcome = tree.dispatch_accessibility(
            id,
            AccessAction::SetValue("hello".into()),
            &mut services,
        );
        assert!(outcome.handled);
        let context = tree.ime_context().expect("focused context");
        assert_eq!(
            context.surrounding_text.expect("surrounding").text,
            "hello"
        );
    }

    #[test]
    fn accelerators_route_keys_to_registered_widgets() {
        let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let child = recorder(&log, false);
        let id = child.id();
        let mut tree = WidgetTree::new(WidgetNode::new(Column::new(0.0)).child(child));
        let theme = Theme::light();
        let mut text = SimpleTextSystem::default();
        tree.layout(&mut text, &theme, Size::new(200.0, 100.0), 1.0);
        tree.add_accelerator(id, Accelerator::parse("Ctrl+S").expect("accelerator"));
        let mut services = EventServices::new();

        let save = Event::Keyboard(KeyEvent::new(
            Key::Character("s".into()),
            KeyState::Pressed,
            Modifiers::CONTROL,
        ));
        tree.dispatch(&save, &mut services);
        assert_eq!(*log.borrow(), vec!["key"]);

        // An unregistered chord goes to the focused widget instead.
        let other = Event::Keyboard(KeyEvent::new(
            Key::Character("x".into()),
            KeyState::Pressed,
            Modifiers::CONTROL,
        ));
        tree.dispatch(&other, &mut services);
        assert_eq!(*log.borrow(), vec!["key"], "no focus, no delivery");
    }

    #[test]
    fn redraw_without_precise_damage_falls_back_to_the_widget_rect() {
        let (mut tree, id) = tree_with_input();
        let mut services = EventServices::new();
        let tab = KeyEvent::new(
            Key::Named(NamedKey::Tab),
            KeyState::Pressed,
            Modifiers::NONE,
        );
        tree.dispatch(&Event::Keyboard(tab), &mut services);

        let outcome = tree.dispatch(&Event::Text("a".into()), &mut services);
        assert!(outcome.redraw);
        let damage = outcome.damage.bounds().expect("fallback damage");
        let widget = tree.root().rect_of(id).expect("widget rect");
        assert_eq!(damage, widget);
    }
}
