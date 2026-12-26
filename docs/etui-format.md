# The `.etui` Declarative Frontend

Status: the XML/HTML-inspired grammar, parser, registry and lowering are
implemented in `etui-markup`; [etui-capabilities.md](etui-capabilities.md) defines
the higher-level capability semantics.

## 1. Goals

`.etui` is an optional markup frontend for ETUI. It must:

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

The Rust API is the semantic reference. `.etui` is syntax sugar that constructs
the same tree. If a feature cannot be expressed in the Rust widget API, it
cannot be expressed in `.etui` either.

Both paths share:

- `WidgetNode` and `Widget`;
- layout and measurement;
- theme and styling;
- event routing and focus;
- text input and IME;
- rendering and accessibility.

## 3. Finalized XML/HTML-inspired grammar

The parser accepts elements, attributes, comments and text. This is the syntax
implemented by `etui-markup` (not the older brace-based sketch).

```text
 document       := node*
 node           := element | comment | text
 element        := "<" name (space attribute)* space? "/>"
                 | "<" name (space attribute)* space? ">" node* "</" name space? ">"
 attribute      := name (space? "=" space? value)?
 value          := quoted | bare
 quoted         := '"' double_char* '"' | "'" single_char* "'"
 bare           := bare_char+
 comment        := "<!--" comment_char* "-->"
 name           := name_char+
 space          := Unicode whitespace+
```

Lexical rules and semantics:

- A name cannot contain whitespace or `<`, `>`, `/`, `=`, `"` or `'`. The
  registry normalizes element/attribute names to kebab-case and validates
  registered names; exact normalization and custom-registry rules are in
  [etui-registry.md](etui-registry.md). Closing element names must match the
  opening spelling.
- At least one whitespace character separates the tag name and each attribute,
  and separates adjacent attributes. Whitespace/newlines around `=` are allowed.
- Attributes may be valueless (`disabled`), in which case the AST stores no
  value. Otherwise values can use single quotes, double quotes or a bare token.
  Bare tokens end at whitespace, `>` or `/`; quote values to include spaces or
  `/`.
- Quoted values may contain newlines. In either quote style, `\\` decodes to a
  backslash, `\"` and `\'` decode to the corresponding quote, and `\n`, `\r`
  and `\t` decode to newline, carriage return and tab. Unknown or unfinished
  escapes are diagnostics. Text nodes are literal; escapes are not interpreted
  in text content.
- Comments start with `<!--` and end at the first `-->`; comments do not nest.
  Comments are permitted between document or element child nodes.
- Text runs from the current position to the next `<`. Non-whitespace text is
  preserved as-is in the AST; whitespace-only text nodes are omitted.
- Whitespace is ignored between child nodes and around a closing tag name and
  its `>`. Closing tag names themselves are case-sensitive and must match.
- Value classification and conversion are defined in
  [etui-values.md](etui-values.md). Quoted tokens are strings; bare booleans,
  finite numbers and `@` binding paths are typed distinctly.

Examples:

```xml
<window title="Welcome">
    <!-- Newlines separate attributes naturally. -->
    <button
        label="Say \"hello\""
        enabled="true"
    />
</window>
```

Every AST node and attribute keeps a source span. The parser reports malformed
syntax with recoverable, span-based diagnostics.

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

1. `.etui` components: reusable markup with typed parameters.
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

Later: `class:` and `style:` references resolved by ETUI's token-based style
system. Themes and skins remain Rust values; markup never embeds a parallel
stylesheet language.

## 8. Lowering

```text
.etui source
    │ parse
    ▼
EtuiDocument AST (spans preserved)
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

The parser and lowering are one crate (`etui-markup`). Three entry points can
reuse them:

1. **Build time:** a `build.rs` reads `.etui` files and generates Rust.
2. **Proc macro:** `etui! { include_str!("composer.etui") }` expands at compile
   time for small files and better spans.
3. **Runtime:** the application parses `.etui` at startup for tooling, tests or
   optional hot reload.

The first release should pick one primary path. Recommendation: parser/lowering
library first, then a proc macro, with a runtime parser kept for tooling and
tests. Hot reload is optional and must not affect the core.

Optionality:

```text
app using .rs only:  etui
app using .etui:      etui + etui-markup (+ macro crate)
```

`etui` never depends on `etui-markup`.

## 10. Diagnostics

Errors must include file, line, column and a useful span:

```text
error: unknown property `paddingg` on `Panel`
  --> ui/composer.etui:4:20
   |
 4 |     Panel(paddingg: 12) {
   |           ^^^^^^^^ did you mean `padding`?
```

Type errors, unknown elements, invalid child placement, duplicate properties
and unbound names should be diagnosed before code generation.

## 11. Testing

- Parser tests for valid and invalid syntax.
- Lowering tests comparing `.etui` and hand-written `.rs` trees.
- Snapshot tests for diagnostics.
- A sample application built both ways.
- A check that an app without `.etui` does not pull in the parser.

## 12. Roadmap

1. Freeze the grammar and lowering semantics.
2. Implement `etui-markup` AST, parser and diagnostics.
3. Implement lowering to `WidgetNode`.
4. Add a proc macro or build-script integration.
5. Add components, styling references and tooling.
6. Optional hot reload.

## 13. Open questions

- Exact grammar for properties, children and text content.
- How component parameters and Rust bindings are typed.
- Whether `bind:` is needed initially or explicit value/change callbacks suffice.
- Proc macro versus build script as the primary integration.
- How `.etui` files participate in incremental compilation.
- How hot reload swaps a subtree without losing focus, IME state or editor state.
