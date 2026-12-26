# Accessibility Audit (Code-level)

Date: 2026-03-26 (repo audit)

## Scope
- ETUI widget accessibility roles/labels/actions (`crates/etui-widgets`)
- OpenWrite editor accessibility (`crates/etui-openwrite`)
- RustCraft shell/panel composition labels (`crates/rustcraft-app`)

## Findings (pass)
- **Interactive controls expose roles/actions**: `Button` (role+label+focus/click), `TextInput` (role+label+focus/set_value), `OpenWriteEditor` (MultilineTextInput+value+focus/set_value).
- **Structural roles present**: Panel/Row/Column/ScrollView/List/Table/Toolbar/Tabs/Menu/TreeView/Dialog/Image/StatusBar (where used).
- **Focus routing**: tree accessibility actions route to target widgets (focus/click/set_value tests in `etui-widgets/src/tree.rs`).
- **RustCraft shell labels**: panel regions use `accessible_label`/`accessible_role` (mail shell test, status bar).
- **Tests**: widget accessibility action tests pass; mail shell accessibility test passes.

## Gaps / follow-ups
- No full screen-reader (NVDA/VoiceOver/Orca) manual audit performed in this environment.
- Some decorative containers have no explicit label (acceptable when not interactive), but app-specific regions should continue to set labels.
- Tab order/focus-ring visuals depend on platform/app integration; verify in desktop shell.
- Live IME + accessibility interaction should be validated on enabled-IME systems (see `docs/ime-validation.md`).

## Recommendation
- Keep adding accessibility assertions to UI baseline tests for new panels/controls.
- Run a manual screen-reader pass on Windows (Narrator/NVDA) for chat, model picker, git panel, and composer.
