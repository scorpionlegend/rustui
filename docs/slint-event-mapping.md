# Slint -> ETUI event mapping

ETUI does not use Slint callback syntax. Use Rust widget callbacks and/or `Widget::event` handlers.

## Common mappings

| Slint | ETUI pattern |
| --- | --- |
| `clicked => { ... }` | `Button::new("Save").on_click(move || { /* ... */ })` |
| `enabled` / disabled state | widget `enabled(...)` where supported (e.g. `Button`, `Checkbox`, `Switch`, `RadioButton`) |
| `edited => { ... }` | read/update widget/app state when handling `Event::Keyboard` / `Event::Pointer`; for `TextInput`/`TextArea`/`CodeEditor` update via app state (`set_text`/value sync) |
| `accepted` (text enter) | handle `Event::Keyboard` where `key.named() == Some(NamedKey::Enter)` |
| hover visual change | handle `PointerKind::Move/Enter/Leave` in `Widget::event`, set hover state, `ctx.request_redraw()` |
| hover-switching menu bar | `MenuBar` does this built-in when a menu is open; or implement same pattern: on `Move`, if open!=hovered { open = hovered; redraw } |
| pointer pressed/released | `Event::Pointer` with `PointerKind::Down/Up`, check `PointerButton::Primary` and `ctx.rect.contains(pos)` |
| mouse cursor | `ctx.set_cursor(CursorIcon::Pointer/Text/...)`; app applies `DispatchOutcome.cursor` to `WindowBackend::set_cursor()` |
| key binding | handle `Event::Keyboard` / use accelerators (`etui_widgets::accelerator`) as appropriate |

## Example: click

```rust
use etui::prelude::*;

let button = Button::new("Save").on_click(|| {
    // handle click
});
```

## Example: hover-switching (manual)

```rust
// In Widget::event:
match event {
    Event::Pointer(p) if p.kind == PointerKind::Move => {
        let hovered = index_at(p.position);
        if self.open.is_some() && self.open != hovered {
            self.open = hovered;
            ctx.request_redraw();
        }
    }
    _ => {}
}
```

## Notes

- ETUI events are dispatched by `WidgetTree` (`DispatchOutcome` tells you if handled/redraw/ime/focus/cursor changed).
- `.etui` markup declares structure; dynamic behavior is wired in Rust.
