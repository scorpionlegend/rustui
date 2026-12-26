# ETUI v0.1.0

Initial public release of **ETUI (Extra Terrestrial UI)** — a pure-Rust, extensible desktop UI framework.

## Highlights

- **Core framework**: `etui-core`, `etui-render`, `etui-render-software`, `etui-platform`, `etui-widgets`, `etui` facade.
- **Text & images**: `etui-text` shaping/layout stack and `etui-image` decode/placeholder support.
- **Backend**: `etui-backend-winit` window/input integration.
- **Rich text composition**: `etui-openwrite` adapter (OpenWrite-backed editor) for IME, formatting, undo/redo, clipboard round-trips.
- **Markup**: optional `etui-markup` (`.etui`) frontend.
- **Web content slot**: optional `etui-webview` platform-backed placeholder/host-mount widget.
- **RustCraft foundation**: `rustcraft-app` skeleton/services/UI slices (chat, model picker, git panel, config/keyring/backend switching).

## Crates (published)

`etui-core`, `etui-render`, `etui-text`, `etui-platform`, `etui-image`, `etui-widgets`, `etui-render-software`, `etui-webview`, `etui`, `etui-backend-winit`, `etui-markup`, `etui-openwrite`

## Notes / Known Limitations

- Real CJK IME composition and candidate-window placement validation on enabled system IMEs is still pending manual desktop validation (see `docs/ime-validation.md`).
- High-DPI and full screen-reader manual validation are recommended.
- See `docs/support-matrix.md` and `docs/security-review.md` for details.
