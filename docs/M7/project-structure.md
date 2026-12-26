# M7: RustCraft Foundation — Project Structure

## Recommended Directory Layout

```
etui/
├─ crates/
│  ├─ etui/          # core application crate
│  ├─ etui-core/     # core algorithmic lib (no std, no GUI)
│  ├─ etui-widgets/  # primary widget library
│  ├─ etui-render/   # rendering backend (software, etc.)
│  ├─ etui-openwrite/# OpenWrite editor adapter
│  └─ ...              # other specialized crates
├─ docs/
│  ├─ M1-M13/          # design documents per milestone
│  └─ reference/       # reference material
├─ tools/
│  └─ ...              # build scripts, CI configs, etc.
├─ examples/
│  ├─ mail_shell/      # verified mail shell (M6)
│  └─ ...              # other demo applications
├─ .cargo/
│  └─ config/          # Cargo CI settings
├─ .vscode/            # VS Code extensions & language support
└─ README.md
```

### Key Conventions

- **`etui-core`** must not depend on `etui-widgets` or any GUI crate. It provides geometry, color, event, and accessibility types that are purely functional.
- **`etui-widgets`** depends on `etui-core` and provides the concrete widget implementations, layout engine, and painting.
- **`etui-openwrite`** depends on `etui-widgets` and provides the `OpenWriteEditor` widget that implements `TextInputClient`.
- **Examples** live in the root or `examples/` and are built with `cargo run -p etui-rui --example <name>`.
- **`docs/`** contains milestone-specific design documents (`M1/` through `M13/`).

### Cargo Workspace Configuration

The workspace `Cargo.toml` should:
- List all relevant crates as members.
- Use `resolver = "3"` for best dependency resolution.
- Define shared lints and edition in the workspace `Cargo.toml`.
- Add `etui-openwrite` as a workspace dependency once the OpenWrite adapter is integrated.

### Migration Checklist

- [ ] Move or duplicate the 28 UI test scenarios from `crates/etui-widgets/tests/` into the new structure.
- [ ] Ensure `etui-core` compiles as a `no_std` crate (if desired).
- [ ] Verify `etui-widgets` builds and its tests pass with the new structure.
- [ ] Update `Cargo.toml` workspace settings as needed.
- [ ] Add `.vscode/` configuration for new developers.

---
*This is a design draft for M7. The final structure will depend on the team's conventions and the chosen state management approach.*