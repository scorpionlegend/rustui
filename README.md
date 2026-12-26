# Extra Terrestrial UI (etui)

A pure-Rust UI framework for desktop applications, built to be extended rather than replaced.

ETUI provides one shared engine for windows, rendering, layout, widgets, events,
focus, text input, IME, clipboard, drag and drop, accessibility and theming. It does
not require applications to use a fixed widget set: custom widgets and custom
rendering are first-class, and advanced components can own their own models and
rendering.

ETUI is the intended UI layer for [OpenWrite](https://github.com/scorpionlegend/openwrite)-based
editing and for SparkPC Mail (the IncrediMail-inspired desktop client), but neither
project is part of ETUI. OpenWrite remains an independent, reusable rich-text
engine and is not a ETUI dependency.

## Status

This repository currently contains the architectural foundation:

- A dependency-free `etui-core` with geometry, colors, IDs, events, keyboard and
  IME types, the `TextInputClient` contract, clipboard access and accessibility data.
- A `etui-render` crate with a painter interface, recorded paint scenes, glyph runs,
  a `TextSystem` contract and a font registry for bridging external text engines.
- A `etui-widgets` crate with the retained widget tree, measure/layout passes,
  capture/target/bubble event routing, focus management, theming and foundational
  controls (`Column`, `Row`, `Stack`, `Panel`, `Label`, `Button`, `TextInput`).
- A `etui-platform` crate defining window, input, clipboard and accessibility
  backend contracts, plus a `etui-backend-winit` desktop backend.
- A `etui` facade and a headless example.

The native window backend now opens real windows, routes input through winit,
and publishes accessibility trees through AccessKit. A production text shaper,
real GPU/software renderers and the optional `.etui` declarative frontend are
still planned. See [ROADMAP.md](ROADMAP.md).

## Workspace

```text
crates/
  etui-core/          no-dependency vocabulary: geometry, input, IME, clipboard, a11y
  etui-render/        painters, scenes, glyph runs, text contracts, font registry
  etui-widgets/       widget tree, layout, focus, event routing, built-in widgets
  etui-platform/      window and platform backend contracts
  etui-backend-winit/ winit windowing, input, clipboard and IME backend
  etui/               facade, Ui convenience wrapper and examples
```

Dependency direction is strictly downward:

```text
etui
├── etui-widgets ── etui-render ── etui-core
├── etui-platform ─ etui-render
└── etui-render

etui-backend-winit ── etui-platform ── etui-core
                      └─ etui-render
```

No crate depends on OpenWrite, Slint or an application-specific mail type.

## Quick start

```sh
cargo run -p etui --example hello
cargo run -p etui-backend-winit --example winit_window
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
  in without entering ETUI Core.
- [docs/etui-format.md](docs/etui-format.md) - design of the optional declarative frontend.

## License

MIT. See [LICENSE](LICENSE).
