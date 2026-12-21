# Declaring Focusable Widgets with IME Support

RustUI widgets follow a consistent pattern: implement the [`Widget`] trait and
optionally embed a [`TextInputClient`] for IME and keyboard routing.

## Minimal Focusable Widget

```rust
use rustui_core::event::{Event, EventResult};
use rustui_core::geometry::{Constraints, Rect, Size};
use rustui_core::keyboard::KeyEvent;
use rustui_core::ime::ImeContext;
use rustui_core::text_input::{TextInputClient, InputResult};
use rustui_widgets::widget::{Widget, EventCtx};
use rustui_widgets::node::WidgetNode;
use rustui_render::painter::Painter;

/// A simple focusable label that also demonstrates IME integration.
struct LabelWidget {
    /// The label's text.
    text: String,
    /// Whether the label has focus.
    focused: bool,
    /// Optional IME client if this widget embeds text editing.
    text_input: Option<Box<dyn TextInputClient>>,
}

impl LabelWidget {
    /// Creates a new label widget.
    fn new(text: String) -> Self {
        Self {
            text,
            focused: false,
            text_input: None,
        }
    }

    /// Set an optional text-input client for IME support.
    fn with_text_input(mut self, client: Box<dyn TextInputClient>) -> Self {
        self.text_input = Some(client);
        self
    }
}

impl Widget for LabelWidget {
    /// Compute the desired size.
    fn measure(&mut self, _ctx: &mut rustui_core::context::MeasureCtx<'_>, _children: &mut [WidgetNode], _constraints: Constraints) -> Size {
        Size::new(self.text.width().max(10.0), 20.0)
    }

    /// Layout the widget (default stacks children).
    fn layout(&mut self, _ctx: &mut rustui_core::context::LayoutCtx<'_>, _children: &mut [WidgetNode], rect: Rect) {
        // Widget rectangle is set by the tree; we just accept it.
    }

    /// Paint the label text.
    fn paint(&mut self, ctx: &mut rustui_render::painter::Painter, _children: &[WidgetNode]) {
        ctx.painter.draw_text(&self.text, ctx.rect.top_left(), rustui_core::theme::TextColor);
    }

    /// Forward focus changes to the embedded text-input client.
    fn focus_changed(&mut self, focused: bool) {
        self.focused = focused;
        // Forward to embedded text client if present
        if let Some(client) = self.text_input.as_mut() {
            client.focus_changed(focused);
        }
    }

    /// Handle keyboard events — pass character keys to the text client.
    fn event(&mut self, ctx: &mut EventCtx<'_>, _children: &mut [WidgetNode], event: &Event) -> EventResult {
        match event {
            Event::Keyboard(key_event) => {
                if !key_event.is_pressed() {
                    return EventResult::IGNORED;
                }
                // Pass character-relevant keys to the text client
                if let Some(client) = self.text_input.as_mut() {
                    // Key events during IME composition are handled by the client
                    let _ = client.key_event(key_event);
                }
                EventResult::HANDLED
            }
            Event::Ime(ime_event) => {
                // Forward IME events to the text client
                if let Some(client) = self.text_input.as_mut() {
                    let result = client.ime_event(ime_event.clone());
                    // Request IME context refresh if needed
                    if result.ime_update {
                        ctx.request_ime_update();
                    }
                    // Return the result's handled flag
                    return result.into();
                }
                EventResult::IGNORED
            }
            _ => EventResult::IGNORED,
        }
    }

    /// Label is focusable.
    fn focusable(&self) -> bool {
        true
    }

    /// Expose the text-input client for IME routing.
    fn text_input(&mut self) -> Option<&mut dyn TextInputClient> {
        self.text_input.as_mut()
    }
}
```

## Key Patterns

### 1. `focusable()` → `true`
The widget declares it can receive keyboard focus. The focus tree routes
keyboard events to the focused widget.

### 2. `text_input()` → `Option<&mut dyn TextInputClient>`
Returns an optional mutable reference to the embedded text-input client.
The built-in [`TextInput`] widget implements this; custom widgets can too.

### 3. `focus_changed()` → forward to client
When the widget gains or loses focus, forward the signal to the text client
so it can cancel or start IME composition.

### 4. `event()` → forward IME and key events
The widget's `event()` method matches on `Event::Ime(...)` and
`Event::Keyboard(...)` and forwards them to the text client. The client's
`ime_event()` and `key_event()` methods handle the semantics.

### 5. `ime_context()` from the client
The platform calls `widget.text_input().client.ime_context()` to get the
current IME state (`allowed`, `cursor_area`, `surrounding_text`).

### Example: Embedding a Custom Text Editor

```rust
struct RichTextEditor {
    // ... editor state ...
}

// Implement TextInputClient for the editor (as shown in ime-example.md)
// ...

impl Widget for RichTextEditor {
    fn text_input(&mut self) -> Option<&mut dyn TextInputClient> {
        Some(&mut self)
    }

    // ... other Widget methods ...
}
```

The rich-text editor then implements `TextInputClient` (with `ime_event()`,
`caret_rect()`, etc.) and returns `self` from `text_input()`. The platform
routes all IME/events through to it.

## Accessibility Integration

Widgets can also implement `accessibility()` to provide role, label, and
state information for screen readers like AccessKit.