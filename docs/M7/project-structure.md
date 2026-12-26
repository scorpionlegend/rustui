# M7: RustCraft Foundation — Project Structure

## Decision

RustCraft application code lives as a workspace crate on top of ETUI (`crates/rustcraft-app`).

## Workspace Layout

```
crates/
  etui/                 # ETUI facade
  etui-core/            # core types (geometry, color, event, accessibility)
  etui-widgets/         # widgets, layout, tree
  etui-render/          # render commands/scene
  etui-render-software/ # software renderer
  etui-openwrite/       # OpenWrite editor adapter
  etui-markup/             # .etui markup (optional frontend)
  ...
  rustcraft-app/        # RustCraft application foundation (M7+)
```

## RustCraft App Structure (`crates/rustcraft-app`)

```
crates/rustcraft-app/
  Cargo.toml
  src/
    main.rs             # app entry point
    lib.rs              # module exports
    app/
      mod.rs            # AppState + update cycle
    ui/
      mod.rs            # ETUI view composition (widgets)
    services/           # (M9+) backend adapters: OpenCode/RustCraft/Git
```

## Conventions

- ETUI crates remain general-purpose (no account/mail/OAuth/message-store code).
- RustCraft app owns application state and backend integrations.
- UI is composed from ETUI widgets; OpenWrite is used for rich-text composition.
- New feature work follows the M7 state/reactivity/test decisions.