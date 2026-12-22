//! A widget that accepts drag-and-drop payloads.

use rustui_core::accessibility::Role;
use rustui_core::color::Color;
use rustui_core::event::{DragData, DragDropEvent, Event, EventResult};
use rustui_core::geometry::{Constraints, Rect, Size};

use crate::context::{EventCtx, LayoutCtx, MeasureCtx, PaintCtx};
use crate::node::WidgetNode;
use crate::widget::Widget;

/// Accepts dropped text, HTML or files and highlights while a drag is over it.
///
/// ```
/// use rustui_core::geometry::{Constraints, Size};
/// use rustui_render::text::SimpleTextSystem;
/// use rustui_widgets::{DropTarget, Label, Theme, WidgetNode};
///
/// let mut target = WidgetNode::new(DropTarget::new(|data| {
///     println!("dropped {} file(s)", data.files.len());
/// }))
/// .child(WidgetNode::new(Label::new("Drop files here")));
/// let theme = Theme::light();
/// let mut text = SimpleTextSystem::default();
/// target.measure(&mut rustui_widgets::MeasureCtx { text: &mut text, theme: &theme }, Constraints::loose(Size::new(300.0, 200.0)));
/// ```
pub struct DropTarget {
    hovered: bool,
    accepts_text: bool,
    accepts_files: bool,
    highlight: Option<Color>,
    on_drop: Option<DropCallback>,
}

/// Callback receiving a dropped payload.
type DropCallback = Box<dyn FnMut(&DragData)>;

impl DropTarget {
    /// Accepts text, HTML and files, calling `on_drop` with the payload.
    pub fn new(on_drop: impl FnMut(&DragData) + 'static) -> Self {
        Self {
            hovered: false,
            accepts_text: true,
            accepts_files: true,
            highlight: None,
            on_drop: Some(Box::new(on_drop)),
        }
    }

    /// Whether text and HTML payloads are accepted.
    #[must_use]
    pub fn accepts_text(mut self, accepts: bool) -> Self {
        self.accepts_text = accepts;
        self
    }

    /// Whether file payloads are accepted.
    #[must_use]
    pub fn accepts_files(mut self, accepts: bool) -> Self {
        self.accepts_files = accepts;
        self
    }

    /// Sets the highlight color used while a drag is over the target.
    #[must_use]
    pub fn highlight(mut self, color: Color) -> Self {
        self.highlight = Some(color);
        self
    }

    /// Whether a drag is currently over the target.
    #[must_use]
    pub fn is_hovered(&self) -> bool {
        self.hovered
    }

    /// Whether `data` can be dropped here.
    #[must_use]
    pub fn accepts(&self, data: &DragData) -> bool {
        if (data.text.is_some() || data.html.is_some()) && !self.accepts_text {
            return false;
        }
        if !data.files.is_empty() && !self.accepts_files {
            return false;
        }
        !data.is_empty()
    }
}

impl Widget for DropTarget {
    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        children: &mut [WidgetNode],
        constraints: Constraints,
    ) -> Size {
        let mut size = Size::ZERO;
        for child in children {
            size = size.max(child.measure(ctx, constraints));
        }
        constraints.constrain(size)
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, children: &mut [WidgetNode], rect: Rect) {
        for child in children {
            child.layout(ctx, rect);
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _children: &[WidgetNode]) {
        if !self.hovered {
            return;
        }
        let color = self.highlight.unwrap_or(ctx.theme.accent);
        ctx.painter.fill_rect(ctx.rect, color.with_alpha(32));
        ctx.painter.stroke_rect(ctx.rect, 2.0, color);
    }

    fn event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _children: &mut [WidgetNode],
        event: &Event,
    ) -> EventResult {
        let Event::DragDrop(drag) = event else {
            return EventResult::IGNORED;
        };
        match drag {
            DragDropEvent::Enter { position, data } => {
                if ctx.rect.contains(*position) && self.accepts(data) {
                    self.hovered = true;
                    ctx.request_redraw();
                    EventResult::HANDLED
                } else {
                    EventResult::IGNORED
                }
            }
            DragDropEvent::Over { position } => {
                let inside = ctx.rect.contains(*position);
                if inside != self.hovered {
                    self.hovered = inside;
                    ctx.request_redraw();
                }
                if inside {
                    EventResult::HANDLED
                } else {
                    EventResult::IGNORED
                }
            }
            DragDropEvent::Drop { position, data } => {
                if !ctx.rect.contains(*position) {
                    return EventResult::IGNORED;
                }
                self.hovered = false;
                ctx.request_redraw();
                if !self.accepts(data) {
                    return EventResult::IGNORED;
                }
                if let Some(callback) = &mut self.on_drop {
                    callback(data);
                }
                EventResult::HANDLED
            }
            DragDropEvent::Leave => {
                if self.hovered {
                    self.hovered = false;
                    ctx.request_redraw();
                }
                EventResult::IGNORED
            }
            _ => EventResult::IGNORED,
        }
    }

    fn accessibility(&self, node: &mut rustui_core::accessibility::AccessNode) {
        node.role = Role::Panel;
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use rustui_core::event::EventPhase;
    use rustui_core::geometry::Point;
    use rustui_core::id::WidgetId;
    use rustui_render::scene::Scene;
    use rustui_render::text::SimpleTextSystem;

    use super::*;
    use crate::label::Label;
    use crate::theme::Theme;

    fn target(dropped: Rc<RefCell<Option<String>>>) -> WidgetNode {
        let sink = Rc::clone(&dropped);
        WidgetNode::new(DropTarget::new(move |data| {
            *sink.borrow_mut() = data.text.clone();
        }))
        .child(WidgetNode::new(Label::new("drop")))
    }

    fn layout(root: &mut WidgetNode, max: Size) {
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

    fn dispatch(root: &mut WidgetNode, event: &Event) -> EventResult {
        let mut ctx = EventCtx::new(EventPhase::Target, WidgetId::next(), None);
        ctx.rect = Rect::new(0.0, 0.0, 100.0, 100.0);
        root.dispatch_event(&mut ctx, event)
    }

    #[test]
    fn accepts_and_reports_dropped_text() {
        let dropped = Rc::new(RefCell::new(None));
        let mut root = target(Rc::clone(&dropped));
        layout(&mut root, Size::new(100.0, 100.0));

        let data = DragData {
            text: Some("hello".into()),
            ..DragData::default()
        };
        let enter = Event::DragDrop(DragDropEvent::Enter {
            position: Point::new(10.0, 10.0),
            data: data.clone(),
        });
        assert!(dispatch(&mut root, &enter).handled);

        let drop = Event::DragDrop(DragDropEvent::Drop {
            position: Point::new(10.0, 10.0),
            data,
        });
        assert!(dispatch(&mut root, &drop).handled);
        assert_eq!(dropped.borrow().as_deref(), Some("hello"));
    }

    #[test]
    fn rejects_payloads_it_does_not_accept() {
        let dropped = Rc::new(RefCell::new(None));
        let sink = Rc::clone(&dropped);
        let mut root = WidgetNode::new(
            DropTarget::new(move |data| {
                *sink.borrow_mut() = data.text.clone();
            })
            .accepts_text(false),
        );
        layout(&mut root, Size::new(100.0, 100.0));
        let data = DragData {
            text: Some("nope".into()),
            ..DragData::default()
        };
        let enter = Event::DragDrop(DragDropEvent::Enter {
            position: Point::new(1.0, 1.0),
            data: data.clone(),
        });
        assert_eq!(dispatch(&mut root, &enter), EventResult::IGNORED);
        let drop = Event::DragDrop(DragDropEvent::Drop {
            position: Point::new(1.0, 1.0),
            data,
        });
        assert_eq!(dispatch(&mut root, &drop), EventResult::IGNORED);
        assert!(dropped.borrow().is_none());
    }

    #[test]
    fn highlights_while_a_drag_is_over() {
        let dropped = Rc::new(RefCell::new(None));
        let mut root = target(dropped);
        layout(&mut root, Size::new(100.0, 100.0));
        let data = DragData {
            text: Some("x".into()),
            ..DragData::default()
        };
        dispatch(
            &mut root,
            &Event::DragDrop(DragDropEvent::Enter {
                position: Point::new(1.0, 1.0),
                data,
            }),
        );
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
        assert_eq!(scene.commands().len(), 2, "highlight fill and border");
    }
}
