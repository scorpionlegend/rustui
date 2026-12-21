# IME Support for Custom Widgets

RustUI provides IME (Input Method Editor) support through the [`TextInputClient`] trait. Custom widgets can implement this trait to receive IME events and report their caret rectangle for candidate window placement.

## Implementing `TextInputClient` for a Custom Widget

```rust
use rustui_core::ime::{ImeEvent, ImeContext, TextInputKind};
use rustui_core::geometry::Rect;
use rustui_core::keyboard::KeyEvent;
use rustui_core::text_input::TextInputClient;
use rustui_core::input::InputResult;

/// A custom rich-text editor widget.
struct RichTextEditor {
    /// The editor's text content.
    text: String,
    /// Current cursor position (byte offset).
    cursor: usize,
    /// Selection anchor (byte offset).
    anchor: usize,
    /// Current preedit text from IME.
    preedit: Option<String>,
    /// IME cursor range within preedit.
    preedit_cursor: Option<std::ops::Range<usize>>,
    /// Whether the editor has focus.
    focused: bool,
}

impl RichTextEditor {
    /// Creates a new empty editor.
    fn new() -> Self {
        Self {
            text: String::new(),
            cursor: 0,
            anchor: 0,
            preedit: None,
            preedit_cursor: None,
            focused: false,
        }
    }

    /// Insert text at the current cursor position.
    fn insert_text(&mut self, text: &str) {
        self.text.insert(self.cursor, text.to_string());
        self.cursor += text.len();
    }

    /// Move cursor left by one character.
    fn move_cursor_left(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            // Also adjust anchor if needed for selection
        }
    }
}

impl TextInputClient for RichTextEditor {
    /// Describes the current IME state.
    ///
    /// The IME is enabled when the widget has focus.
    fn ime_context(&self) -> ImeContext {
        ImeContext {
            allowed: self.focused,
            // Report the caret rectangle for IME candidate window placement
            cursor_area: self.caret_rect(),
            surrounding_text: Some(rustui_core::ime::SurroundingText::new(
                &self.text,
                std::ops::Range { start: self.cursor.saturating_sub(20).max(0).., end: self.cursor.min(self.text.len()) }),
            )),
            kind: TextInputKind::Text,
        }
    }

    /// Handles an IME lifecycle, preedit, commit or cancellation event.
    fn ime_event(&mut self, event: ImeEvent) -> InputResult {
        match event {
            // IME was enabled - start composing
            ImeEvent::Enabled => {
                InputResult::HANDLED.with_ime_update()
            }

            // Preedit update - replace the previous preedit text in place
            ImeEvent::Preedit { text, cursor } => {
                self.preedit = Some(text);
                self.preedit_cursor = cursor;
                // Update the visual preedit display
                InputResult::IME_UPDATED
            }

            // IME committed text - replace any active preedit and insert into document
            ImeEvent::Commit(committed_text) => {
                // Discard any active preedit
                self.preedit = None;
                self.preedit_cursor = None;
                // Insert the committed text at the cursor position
                self.insert_text(&committed_text);
                // Move cursor past the inserted text
                self.cursor += committed_text.len();
                InputResult::IME_UPDATED
            }

            // IME cancelled - discard any active preedit
            ImeEvent::Cancel => {
                self.preedit = None;
                self.preedit_cursor = None;
                InputResult::IME_UPDATED
            }

            // IME was disabled
            ImeEvent::Disabled => {
                self.preedit = None;
                self.preedit_cursor = None;
                InputResult::HANDLED
            }

            _ => InputResult::IGNORED,
        }
    }

    /// Returns the caret rectangle in window logical pixels.
    ///
    /// The rectangle should encompass the current cursor position.
    /// The IME platform uses this to position the candidate window.
    fn caret_rect(&self) -> Option<Rect> {
        // Return a rect around the current cursor position
        // This is typically the blinking caret rectangle
        let caret_size = Rect::new(0.0, 0.0, 2.0, 16.0); // 2px wide, 16px tall
        Some(caret_size) // In a real implementation, position based on cursor layout
    }

    /// Handles a native key event.
    fn key_event(&mut self, event: &KeyEvent) -> InputResult {
        // Handle key events, potentially interacting with IME composition
        if !event.is_pressed() {
            return InputResult::IGNORED;
        }

        // During IME composition, some keys should be forwarded
        // and others consumed by the IME
        match &event.key {
            // Navigation keys always work
            Key::Named(rustui_core::keyboard::NamedKey::ArrowLeft) => {
                self.move_cursor_left();
                InputResult::HANDLED
            }
            // Other keys...
            _ => InputResult::IGNORED,
        }
    }

    /// Handles committed text that did not come from a key event.
    fn text_event(&mut self, text: &str) -> InputResult {
        self.insert_text(text);
        InputResult::HANDLED
    }

    /// Called when the widget gains or loses focus.
    fn focus_changed(&mut self, focused: bool) {
        self.focused = focused;
        // When losing focus, cancel any active IME composition
        if !focused {
            self.preedit = None;
            self.preedit_cursor = None;
        }
    }
}
```

## Key Design Decisions

1. **`ime_context()` returns the IME state**: The `allowed` flag tells the platform whether to show the IME. The `cursor_area` rectangle positions the candidate window. The `surrounding_text` helps the IME understand context.

2. **`ime_event()` handles all IME lifecycle events**:
   - `Enabled`: Start IME composition
   - `Preedit`: Update the marked (preedit) text - **replaces** previous preedit in place
   - `Commit`: Insert committed text, discarding any active preedit - **never appends after preedit**
   - `Cancel`: Discard the preedit
   - `Disabled`: Clean up IME state

3. **`caret_rect()` reports the cursor position**: The platform uses this to position the candidate window. Should return `None` if the IME shouldn't be shown (e.g., for password fields).

4. **`focus_changed()` cancels composition on focus loss**: When the widget loses focus, any active IME composition is cancelled so the text isn't lost.

## Coordinate Space

- The `caret_rect()` rectangle is in **window logical pixels**.
- The `ImeContext::cursor_area` is also in window logical pixels.
- The origin (0,0) is the top-left of the window.
- Rectangles use the standard `Rect { x, y, width, height }` format.

## Example Usage in the Event Loop

```rust
// In the platform's window event handler:
WindowEvent::Ime(ime_event) => {
    // Get the focused widget that implements TextInputClient
    if let Some(client) = focused_client.as_mut() {
        let result = client.ime_event(convert::ime_event(ime_event);
        
        // If the event was handled with an IME update, refresh the IME context
        if result.ime_update {
            // The platform will call widget.ime_context() again to get updated state
        }
    }
}
```