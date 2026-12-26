# Slint -> ETUI mapping (RustCraft)

## Event system

| Slint | ETUI |
| --- | --- |
| `clicked => { ... }` | Rust callback: `Button::new("Save").on_click(|| { ... })` (or app event handler) |
| `edited => { ... }` | `TextInput`/editor state update in Rust (`set_text`/event handling) or callback wrappers |
| hover/pointer move switching | `Event::Pointer(PointerKind::Move/Enter/Leave)` in widgets; `MenuBar` includes hover-switching when open |
| keyboard handlers | `Event::Keyboard` (`KeyEvent`, `NamedKey`) in widget/app dispatch |

## Theming

| Slint concept | ETUI |
| --- | --- |
| `theme.toml` / palette properties | `etui_widgets::Theme` fields (`background/surface/text/muted_text/accent/accent_text/border/...`) |
| color tokens | `Theme::light()` / `Theme::dark()` or custom `Theme { ... }` |
| runtime theme switch | swap `Theme` passed to layout/paint; `StyleTheme` helpers exist for palette-based styling |
| font family/size | `Theme.font_size/line_height` + `etui_text` (`TextStyle`, font selection/shaping fallback) |

## Layout

| Slint | ETUI |
| --- | --- |
| `VerticalLayout` / `HorizontalLayout` | `Column` / `Row` / `Flex` |
| `Rectangle` | `Panel` / `Border` |
| `Text` | `Label` |
| `ScrollView` | `ScrollView` (supports `stick_to_bottom`) |
| anchors / `horizontal-stretch` | compose with Row/Column/Flex/SizedBox/Stack constraints (no direct anchor syntax) |
