# Migration Guide

## Unreleased / current workspace

### RustUI -> ETUI rename
- Crate/import prefix: `rustui*` -> `etui*`.
- Workspace/app naming: RustUI -> ETUI.
- Update `Cargo.toml` dependencies and `use` paths.

### `.rui` -> `.etui` markup
- Markup extension: `.rui` -> `.etui`.
- Crate: `etui-rui` -> `etui-markup` (`etui_rui` -> `etui_markup`).
- VSCode/language identifiers: `rui` -> `etui`.

### Mail composer migration (SparkPC Mail readiness)
- Replace hand-built composer field with `etui-openwrite::OpenWriteEditor`.
- In `.etui` markup, use `<open-write-editor ... />` (host-constructed where stateful).

### Config/auth
- OpenCode auth: username `opencode`, password from `OPENCODE_SERVER_PASSWORD` / keychain provider.
- App config (`config.toml`): `preferred_backend`, `recent_opencode_models`, `recent_rustcraft_models`, `[[providers]]`.
- Env vars take priority over keychain.

## Migration checklist
- [ ] Update crate names/imports.
- [ ] Rename `.rui` files to `.etui`.
- [ ] Update CI/build scripts.
- [ ] Run `cargo test --workspace`.
- [ ] Validate IME manually on enabled CJK IMEs (see `docs/ime-validation.md`).
