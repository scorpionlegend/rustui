# RustUI

A pure-Rust UI framework for desktop applications, built to be extended rather than replaced.

RustUI provides one shared engine for windows, rendering, layout, widgets, events,
focus, text input, IME, clipboard, drag and drop, accessibility and theming. It does
not require applications to use a fixed widget set: custom widgets and custom
rendering are first-class, and advanced components can own their own models and
rendering.

RustUI is the intended UI layer for [OpenWrite](https://github.com/scorpionlegend/openwrite)-based
editing and for SparkPC Mail (the IncrediMail-inspired desktop client), but neither
project is part of RustUI. OpenWrite remains an independent, reusable rich-text
engine and is not a RustUI dependency.

## Status

This repository currently contains the architectural foundation:

- A dependency-free `rustui-core` with geometry, colors, IDs, events, keyboard and
  IME types, the `TextInputClient` contract, clipboard access and accessibility data.
- A `rustui-render` crate with a painter interface, recorded paint scenes, glyph runs,
  a `TextSystem` contract and a font registry for bridging external text engines.
- A `rustui-widgets` crate with the retained widget tree, measure/layout passes,
  capture/target/bubble event routing, focus management, theming and foundational
  controls (`Column`, `Row`, `Stack`, `Panel`, `Label`, `Button`, `TextInput`).
- A `rustui-platform` crate defining window, input, clipboard and accessibility
  backend contracts, plus a `rustui-backend-winit` desktop backend.
- A `rustui` facade and a headless example.

The native window backend now opens real windows, routes input through winit,
and publishes accessibility trees through AccessKit. A production text shaper,
real GPU/software renderers and the optional `.rui` declarative frontend are
still planned. See [ROADMAP.md](ROADMAP.md).

## Workspace

```text
crates/
  rustui-core/          no-dependency vocabulary: geometry, input, IME, clipboard, a11y
  rustui-render/        painters, scenes, glyph runs, text contracts, font registry
  rustui-widgets/       widget tree, layout, focus, event routing, built-in widgets
  rustui-platform/      window and platform backend contracts
  rustui-backend-winit/ winit windowing, input, clipboard and IME backend
  rustui/               facade, Ui convenience wrapper and examples
```

Dependency direction is strictly downward:

```text
rustui
├── rustui-widgets ── rustui-render ── rustui-core
├── rustui-platform ─ rustui-render
└── rustui-render

rustui-backend-winit ── rustui-platform ── rustui-core
                      └─ rustui-render
```

No crate depends on OpenWrite, Slint or an application-specific mail type.

## Quick start

```sh
cargo run -p rustui --example hello
cargo run -p rustui-backend-winit --example winit_window
cargo test --workspace
```

The first example builds a small programmatic interface, lays it out headlessly,
paints it into a `Scene`, and prints the recorded commands. The second opens a
native winit window hosting the same widget system.

## Documentation

- [ARCHITECTURE.md](ARCHITECTURE.md) - layering, contracts and design decisions.
- [ROADMAP.md](ROADMAP.md) - incremental delivery plan and exit criteria.
- [docs/status.md](docs/status.md) - what exists today versus what is planned.
- [docs/openwrite-integration.md](docs/openwrite-integration.md) - how OpenWrite plugs
  in without entering RustUI Core.
- [docs/rui-format.md](docs/rui-format.md) - design of the optional declarative frontend.

## License

MIT. See [LICENSE](LICENSE).
