# API Review (M11)

## Scope
Public surfaces reviewed:
- `etui` facade (`crates/etui/src/lib.rs`)
- `etui-core` (geometry/color/event/accessibility)
- `etui-widgets` (Widget trait, WidgetNode/WidgetTree, built-in widgets)
- `etui-render` / `etui-render-software`
- `etui-openwrite`
- `etui-markup` (optional frontend)
- `etui-webview` (optional platform-backed)

## Notes
- **Facade-first**: apps should prefer `etui::...` re-exports; lower crates remain available for focused use.
- **Stability boundary**: widget/layout APIs are evolving pre-1.0; breaking changes allowed with semver + migration notes.
- **No app coupling**: no mail/OAuth/message-store types in ETUI crates.
- **Optional features**: webview/markup are isolated crates; keep optional deps/features optional.
- **Text/IME**: `TextInputClient`/IME caret-rect contract is a core integration point; changes require migration notes.
- **Accessibility**: widgets should expose role/label/actions; new interactive widgets must include accessibility.

## Follow-ups
- Publish rustdoc for public crates.
- Add explicit MSRV policy when releasing.
- Continue reducing `pub` surface where fields can become builders/getters without losing ergonomics.
