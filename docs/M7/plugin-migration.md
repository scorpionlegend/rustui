# M7: Migrate One Real RustCraft Plugin End-to-End (Git Panel)

This documents the Git panel as the first real RustCraft plugin migrated end-to-end onto ETUI.

## Plugin

**Git panel** (`crates/rustcraft-app/src/ui/git_panel.rs`)

Provides:
- repo path input + Open/Refresh actions
- clone URL input + Clone action
- status line
- file tree (repo browsing)

## End-to-end slices

1. **State/model** (`GitPanelState`, `FileTreeEntry`)
   - plain Rust state owned by app; no framework-global state.
2. **UI** (`git_panel(state) -> WidgetNode`)
   - composed from ETUI widgets (`Panel`, `Column`, `Row`, `Label`, `TextInput`, `Button`, `ScrollView`).
3. **Service/backend** (`crates/rustcraft-app/src/services/git.rs`)
   - `browse_repo()` reads filesystem tree (depth/entry limited).
   - `clone_repo()` clones via `libgit2` with authenticated HTTPS credentials (`GitAuth`).
4. **Security integration**
   - credentials/tokens come from secret stores (`api_keys` / `keyring_store`), not hardcoded.
5. **Tests**
   - UI render baseline: `baseline_git_panel_renders` (`crates/rustcraft-app/tests/baseline.rs`).
   - service browse: `browse_repo_lists_files`.
   - service clone smoke (libgit2): `clone_repo_local_smoke`.

## Migration pattern

For each plugin:
- define plain state struct
- implement pure UI builder `fn <plugin>(state: &State) -> WidgetNode`
- put IO/backend behind a service module/trait
- wire explicit event handlers to mutate state + request redraw
- add UI render test + service test + one end-to-end smoke test
