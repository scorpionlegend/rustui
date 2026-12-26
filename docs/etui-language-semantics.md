# `.etui` Handlers, Bindings and Control Flow

Decision: `.etui` is declarative syntax that names Rust-owned values and callbacks.
It does not evaluate expressions, run a script, or contain Rust code. Derived
values and decisions are computed by Rust and exposed to the markup by name.

This records the design; handlers, binding resolution, `if` and `for` are not
yet implemented by the parser/lowerer.

## Handler references

An event attribute contains one quoted Rust handler name, never a body or
expression:

```etui
<button label="Save" on-click="save_document" />
<text-input value="@query" on-change="update_query" />
```

- Handler names use one ASCII identifier (`[A-Za-z_][A-Za-z0-9_]*`). Unlike
  bindings, they are not prefixed by `@` and have no dotted access.
- The application registers named callbacks in the per-build Rust context.
  Names are resolved in that context, not as global symbols.
- Each event attribute has a fixed callback signature. For example,
  `on-click` receives no payload, `on-change` receives the new text value, and
  `on-key` receives a ETUI `KeyEvent`. The Rust registration API checks the
  callback's expected signature for the event attribute.
- An unknown name, wrong callback signature, or event attribute not supported by
  that widget is a span diagnostic. It never silently becomes a no-op.
- Handler bodies, closure syntax, argument lists, and callback composition stay
  in Rust. Applications may factor logic into ordinary Rust functions.

The initial event attributes are `on-click`, `on-change`, `on-submit`,
`on-focus`, `on-blur`, `on-key` and `on-ime`; an element only accepts the events
its Rust widget API actually emits.

## Data bindings

Bindings use the typed bare-value form already recognized by the AST:

```etui
<label text=@status />
<text-input value=@draft on-change="update_draft" />
<label text=@user.display_name />
```

- A binding reference is `@identifier(.identifier)*`; identifiers use ASCII
  letters/underscore initially and ASCII letters/digits/underscore thereafter.
- The path resolves against values explicitly provided in the Rust context. A
  quoted `"@status"` is literal text, not a binding.
- Binding resolution returns a typed value. It must match the target property's
  registry kind; no implicit stringify/parse conversion is applied to resolved
  bindings. Missing paths and type mismatches are diagnostics at the value span.
- Reads are one-way snapshots for a UI build. To write state, use a named event
  handler such as `on-change="update_draft"`. Rust owns state updates and
  decides when to update or rebuild the UI; there is no hidden signals store or
  scheduler.
- No expressions are allowed in a binding: no calls, operators, indexing,
  fallback expressions or arbitrary field computations. Compute those in Rust
  and expose a named value.

## Conditional rendering

```etui
<if test=@has_unread>
    <label text="New mail" />
    <else />
    <label text="No new mail" />
</if>
```

- `if` and `else` are structural control tags, not widgets. `test` must be a
  boolean literal or a binding resolving to `bool`.
- An `if` has one then-branch (zero or more child elements) and at most one
  `<else />`, which must be a direct child and separates the branches. `else`
  has no attributes and no children.
- Both branches are validated, but only the selected branch is expanded into
  `WidgetNode`s for a UI build. Conditions are evaluated using the Rust-provided
  context; no code expression appears in markup.
- On state changes, the application updates/rebuilds through the Rust
  integration. The markup runtime introduces no independent reactivity system.

Rust equivalent: `if state.has_unread { then_nodes } else { else_nodes }`.

## Repetition

```etui
<for each=@messages item="message" index="i">
    <label text=@message.subject />
    <label text=@i />
</for>
```

- `each` is required and must be a binding to a Rust iterable/sequence. `item`
  is a required local identifier; `index` is an optional local identifier.
- The body is a template expanded once per item, in iteration order. Within the
  body, `@message` refers to the current item, `@message.field` reads a field,
  and `@i` is the zero-based integer index. These locals are lexically scoped;
  nested loops may use distinct names.
- There are no filters, maps, ranges, iterators, loops over arbitrary code, or
  key expressions in markup. Prepare a transformed collection in Rust before
  providing it.
- Empty input produces no nodes. Repetition builds ordinary child nodes in the
  same tree and has the same behavior as a Rust `for` loop. Stable keyed
  reconciliation/state preservation across rebuilds is deferred to Rust APIs.

## Rejected forms

The following are intentionally not `.etui` syntax:

```text
on-click={|| save()}       // closure body
text=@query.trim()         // call
if=@ready && @valid        // operators / expression language
for each=0..count          // code-defined iterator
```

If a value needs computation, the Rust application computes it and provides a
binding. If an interaction needs logic, the application registers a handler.

## Implementation boundary

The current parser recognizes `@path` as `AttributeValue::Binding` and rejects
malformed paths. The current `lower(document, registry)` intentionally reports
an error for binding values because it has no Rust binding context. The rules
above are the contract for a future context-aware `lower_with`/generated-code
entry point; they do not imply that runtime binding or control-flow support is
already implemented.
