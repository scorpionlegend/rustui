# ETUI v0.1.1

Incremental release on top of v0.1.0 with widget additions, Slint-migration helpers, and platform/input polish.

## Highlights

- **New widgets**: `Checkbox`, `RadioButton`, `Switch`, `ComboBox`, `TextArea` (plain multiline), `Tooltip`, `ProgressBar`, `Spinner`, `FormField`, `MenuBar` (hover-switch when open), `CodeEditor` (baseline: line numbers, simple syntax highlighting, diagnostics hooks).
- **Cursor API**: `etui_core::cursor::CursorIcon` + `EventCtx::set_cursor` / `DispatchOutcome.cursor` (widgets can request pointer/text cursors; app/backend applies to window).
- **Scroll behavior**: `ScrollView::stick_to_bottom(true)` for auto-follow/preserve-manual-scroll behavior.
- **Window/platform polish**: `WindowBackend` outer position + monitor listing/current monitor APIs; winit backend implementation.
- **RustCraft/Slint migration**: model picker parity improvements (active keyboard-nav state, checkmark, active/selected styling, shared row), chat role-colored bubbles/detail lines + stick-to-bottom, bottom panel per-tab summaries/icons, Slint->ETUI mapping docs (`docs/slint-event-mapping.md`, `docs/slint-theme-mapping.md`) and theme TOML importer (`rustcraft-app`).

## Notes / Known Limitations

- Manual CJK IME composition/candidate-window validation on enabled system IMEs is still pending (`docs/ime-validation.md`).
- `CodeEditor` is a baseline editor (not a full LSP client/IDE editor); LSP wiring is app/service-side.
- `etui-backend-winit` and some widgets set/request cursors, but apps should apply `DispatchOutcome.cursor` to the window backend.

## Crates

Publishable crates versioned `0.1.1` (workspace): `etui-core`, `etui-render`, `etui-text`, `etui-platform`, `etui-image`, `etui-widgets`, `etui-render-software`, `etui-webview`, `etui`, `etui-backend-winit`, `etui-markup`, `etui-openwrite`.
