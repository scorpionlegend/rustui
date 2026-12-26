# Slint -> ETUI migration starters

Starter `.etui` equivalents for the Slint files listed. These are scaffolds to adapt inside the RustCraft app.

| Slint file | ETUI equivalent | Notes |
| --- | --- | --- |
| `crates/rustcraft-ui/ui/app.slint` | `app.etui` | App shell/layout skeleton |
| `crates/rustcraft-ui/ui/widgets/ai_panel.slint` | `widgets/ai_panel.etui` | Chat/model picker/activity; complex |
| `crates/rustcraft-ui/ui/widgets/controls.slint` | `widgets/controls.etui` | Close/tab close controls |
| `crates/rustcraft-ui/ui/widgets/menu_bar.slint` | `widgets/menu_bar.etui` | Menu bar with hover switching |
| `crates/rustcraft-ui/ui/widgets/editor.slint` | `widgets/editor.etui` | Code editor area placeholder |
| `crates/rustcraft-ui/ui/widgets/bottom_panel.slint` | `widgets/bottom_panel.etui` | Output/Problems/Tests/Git/Terminal/Debug tabs |
| `crates/rustcraft-ui/ui/widgets/github_login_dialog.slink` | `widgets/github_login_dialog.etui` | GitHub auth/token flow dialog |
| `crates/rustcraft-ui/ui/types.slint` | `types.md` | Data structure mapping (ETUI uses Rust types) |

See also:
- ../../docs/slint-theme-mapping.md
- ../../docs/slint-event-mapping.md
- mapping.md
