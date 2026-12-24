# The `.rui` Declarative Frontend

Status: the XML/HTML-inspired parser, registry and lowering exist in
`rustui-rui`; [rui-capabilities.md](rui-capabilities.md) fixes the capability
semantics. The brace-based sketch in section 3 is historical and superseded by
the XML/HTML-inspired direction described in the roadmap.

## 1. Goals

`.rui` is an optional markup frontend for RustUI. It must:

- lower into exactly the same `WidgetNode` tree, widgets, layout, theme and
  event system as programmatic `.rs` code;
- stay optional: applications that do not use it must not depend on it;
- keep arbitrary logic in Rust, not in markup;
- give useful compile-time (or load-time) diagnostics with source spans;
- support reusable components;
- be usable both at build time and by tooling.

It is not a scripting language, a second widget system or a replacement for
Rust.

## 2. Relationship to `.rs`

The Rust API is the semantic reference. `.rui` is syntax sugar that constructs
the same tree. If a feature cannot be expressed in the Rust widget API, it
cannot be expressed in `.rui` either.

Both paths share:

- `WidgetNode` and `Widget`;
- layout and measurement;
- theme and styling;
- event routing and focus;
- text input and IME;
- rendering and accessibility.

## 3. Syntax sketch

```rui
// composer.rui
component Composer(body, status) {
    Panel(padding: 12) {
        Column(spacing: 8) {
            Toolbar {
                Button(label: "Bold", on_click: bold)
                Button(label: "Italic", on_click: italic)
            }

            OpenWriteEditor(bind: body, grow: 1)

            StatusBar(text: status)
        }
    }
}
```

Grammar outline:

```text
file       := item*
item       := component | use_decl
component  := "component" ident "(" params? ")" "{" element "}"
params     := ident ("," ident)*
element    := ident "(" props? ")" ("{" element* "}")?
props      := prop ("," prop)*
prop       := ident ":" value
value      := string | number | bool | ident | ident ":" ident
```

The concrete grammar will be finalized with the parser. Comments and trailing
commas should follow Rust conventions.

## 4. Element and property semantics

- An element name resolves to a registered widget constructor, for example
  `Panel`, `Column`, `Button`, `TextInput` or `OpenWriteEditor`.
- Children in braces become child `WidgetNode`s in order.
- A property maps to a typed setter or constructor argument. `padding: 12`
  must convert to the same `Edges` value a Rust caller would pass.
- Unknown elements or properties are errors, not silently ignored.
- A widget declares whether it accepts children, text content or neither.
- A `bind:` property passes a Rust-owned value/handle into the widget; the
  initial version should prefer explicit `value:` plus `on_change:` over
  general two-way binding.
- `on_click: bold` names a handler supplied by the surrounding Rust code. The
  markup does not define the handler's body.

## 5. Components

Two kinds:

1. `.rui` components: reusable markup with typed parameters.
2. Rust components: any `Widget` constructor registered by name.

Components must lower to ordinary nodes; they have no hidden runtime, no
separate state model and no second event loop.

## 6. Expressions

Deliberately restricted. The initial version should allow only:

- literals (string, number, boolean);
- references to component parameters or Rust-provided bindings;
- named handlers;
- maybe simple field access on bound values.

No arbitrary Rust expressions, closures, loops or conditionals in markup.
Conditional and repeated content is expressed by calling Rust functions/builder
APIs that return nodes, or by future dedicated `if`/`for` syntax that lowers
directly to Rust control flow. Logic stays in Rust.

## 7. Styling

Phase 1: properties directly on elements (`padding`, `spacing`, `background`).

Later: `class:` and `style:` references resolved by RustUI's token-based style
system. Themes and skins remain Rust values; markup never embeds a parallel
stylesheet language.

## 8. Lowering

```text
.rui source
    │ parse
    ▼
RuiDocument AST (spans preserved)
    │ validate names and types
    │ lower
    ▼
WidgetNode / WidgetTree
```

The lowering target is the same Rust builder API an application would call by
hand. A generated function looks conceptually like:

```rust
fn build_composer(
    body: &mut OpenWriteEditor,
    status: &str,
    handlers: &mut ComposerHandlers,
) -> WidgetNode {
    WidgetNode::new(Panel::new().padding(Edges::all(12.0)))
        .child(WidgetNode::new(Column::new(8.0))
            .child(/* Toolbar */)
            .child(WidgetNode::new(/* OpenWriteEditor binding */))
            .child(/* StatusBar */))
}
```

## 9. Compilation strategies

The parser and lowering are one crate (`rustui-rui`). Three entry points can
reuse them:

1. **Build time:** a `build.rs` reads `.rui` files and generates Rust.
2. **Proc macro:** `rui! { include_str!("composer.rui") }` expands at compile
   time for small files and better spans.
3. **Runtime:** the application parses `.rui` at startup for tooling, tests or
   optional hot reload.

The first release should pick one primary path. Recommendation: parser/lowering
library first, then a proc macro, with a runtime parser kept for tooling and
tests. Hot reload is optional and must not affect the core.

Optionality:

```text
app using .rs only:  rustui
app using .rui:      rustui + rustui-rui (+ macro crate)
```

`rustui` never depends on `rustui-rui`.

## 10. Diagnostics

Errors must include file, line, column and a useful span:

```text
error: unknown property `paddingg` on `Panel`
  --> ui/composer.rui:4:20
   |
 4 |     Panel(paddingg: 12) {
   |           ^^^^^^^^ did you mean `padding`?
```

Type errors, unknown elements, invalid child placement, duplicate properties
and unbound names should be diagnosed before code generation.

## 11. Testing

- Parser tests for valid and invalid syntax.
- Lowering tests comparing `.rui` and hand-written `.rs` trees.
- Snapshot tests for diagnostics.
- A sample application built both ways.
- A check that an app without `.rui` does not pull in the parser.

## 12. Roadmap

1. Freeze the grammar and lowering semantics.
2. Implement `rustui-rui` AST, parser and diagnostics.
3. Implement lowering to `WidgetNode`.
4. Add a proc macro or build-script integration.
5. Add components, styling references and tooling.
6. Optional hot reload.

## 13. Open questions

- Exact grammar for properties, children and text content.
- How component parameters and Rust bindings are typed.
- Whether `bind:` is needed initially or explicit value/change callbacks suffice.
- Proc macro versus build script as the primary integration.
- How `.rui` files participate in incremental compilation.
- How hot reload swaps a subtree without losing focus, IME state or editor state.
