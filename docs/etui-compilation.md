# `.etui` Compilation Strategy

Status: decided. The recommendation below is the chosen strategy.

## Today

`parse` builds a span-preserving `Document`, and `lower` turns it into
`WidgetNode`s while the application runs. Validation happens inside lowering, so
a mistake in a `.etui` file shows up at run time, not at `cargo build`.

## Options

| | Runtime lowering | Generate Rust code | Intermediate representation (IR) |
| --- | --- | --- | --- |
| Errors found | At run time (or in a test) | At `cargo build` | Depends on when it is built |
| Bindings and handlers | Looked up by name | Type-checked by `rustc` | Looked up by name |
| `if` / `for` | Interpreted by ETUI | Become Rust `if` / `for` | Interpreted by ETUI |
| Hot reload and tooling | Yes | No | Yes |
| Parser shipped in the app | Yes | No | Optional |
| Extra work | None | A code generator | An IR and its interpreter |

The main risk with code generation is a second element-to-widget mapping that
drifts from `lower.rs`. A shared IR limits this: validate once into typed,
resolved nodes, then let both the runtime builder and the code generator consume
them.

## Build script or proc macro

A build script is the simpler first choice:

- `cargo:rerun-if-changed` tracks edits to `.etui` files. Stable proc macros have
  no equivalent for files they read themselves.
- The generated Rust can be opened and inspected.
- It needs no separate proc-macro crate.

The `etui! { include_str!("composer.etui") }` sketch in
[etui-format.md](etui-format.md) would not work as written: a proc macro receives
the `include_str!` tokens, not the file contents. It would have to take a path.

## Recommendation

1. Keep runtime lowering while bindings, handlers, conditionals and repetition
   are still being designed.
2. Before adding code generation, split `lower.rs` into validation (producing
   the IR) and widget building.
3. Then generate Rust from a build script, keeping runtime lowering for tests,
   tooling and hot reload.

This differs from `etui-format.md`, which recommends a proc macro first.
[etui-capabilities.md](etui-capabilities.md) also describes `if` and `for` as
emitting Rust, which only applies to code generation; runtime lowering has to
interpret them.

## Parity gaps (fixed)

- `<button enabled="false">` now disables the button, through `Button::enabled`.
- `<label>` now follows the theme's text style; `size` and `color` override only
  those values, through `Label::with_font_size` and `Label::with_color`.
