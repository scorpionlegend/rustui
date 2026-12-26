# Slint types -> ETUI/Rust mapping

ETUI uses plain Rust structs/enums for state (no `.slint` type system).

| Slint concept | ETUI/Rust equivalent |
| --- | --- |
| `struct` / properties | Rust `struct` + fields (`AppState`, panel state structs) |
| callbacks | Rust callbacks/closures (`on_click`, `on_change`) or event handlers |
| `in-out property` | field in state struct; update + request redraw |
| models/lists | `Vec<T>` / virtualized list data |
| enums | Rust `enum` |
| global singleton | app-owned shared state (`Rc<RefCell<T>>` / service) |

Suggested Rust-side types for these screens:
- `AppShellState { project_root, active_tab, ... }`
- `AiPanelState { model_picker, chat, activity }` (see `rustcraft-app/src/ui/*`)
- `EditorState { open_files, active_file, diagnostics }`
- `BottomPanelState` (exists in `rustcraft-app`)
- `GitHubLoginState { token, status, error }`
