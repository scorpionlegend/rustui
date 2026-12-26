# `.etui` Reusable Components

Decision: `.etui` component declarations are compile/lower-time templates with
typed literal-or-binding parameters and explicit child slots. They expand to
ordinary `WidgetNode` trees; they do not create a component runtime or implicit
state scope. This is a design decision, not a feature implemented by the current
parser/lowerer.

## Declaration and invocation

```etui
<component name="message-card">
    <param name="title" type="string" />
    <param name="unread" type="boolean" default=false />
    <param name="count" type="number" default=0 />

    <panel padding="8">
        <column spacing="4">
            <label text=@title />
            <if test=@unread>
                <label text="Unread" />
            </if>
            <slot />
            <slot name="actions">
                <label text="No actions" />
            </slot>
        </column>
    </panel>
</component>

<message-card title=@subject unread=true count=2>
    <label text=@preview />
    <slot name="actions">
        <button label="Open" on-click="open_message" />
    </slot>
</message-card>
```

- A component declaration is a top-level `<component name="...">` with
  `<param>` declarations followed by exactly one template root element.
  Declarations are collected for the document before invocations are expanded,
  so a component may be invoked before or after its declaration.
- `name` is normalized using the kebab-case rules in
  [etui-registry.md](etui-registry.md). A component may not shadow a built-in
  element or a second component with the same normalized name.
- Each direct `<param>` has `name`, `type`, and optional `default`. Types are
  `string`, `number`, `boolean` and `any`, matching `.etui` value kinds. Without a
  default the parameter is required. Defaults are literals only and must match
  the declared type (with the same contextual quoted-number/boolean conversions
  in [etui-values.md](etui-values.md)); bindings and expressions are not defaults.
- At invocation, attributes are the named arguments. Unknown arguments, missing
  required parameters and literal type mismatches are diagnostics at the
  invocation attribute/component span.
- Parameters are the component's only markup value scope, along with lexical
  locals introduced by a surrounding `for`. The definition does not capture
  bindings from its declaration site. `@param` and `@param.field` refer to
  passed values; named handler references still resolve through the Rust-owned
  handler context.

## Children and slots

- Direct element children at the invocation fill the unnamed default slot.
- A named slot is supplied by a direct `<slot name="slot-name">...</slot>`
  wrapper inside the invocation. The wrapper is assignment syntax only; it does
  not become a widget.
- The component template may contain one unnamed `<slot />` and at most one
  placeholder for each named slot. A placeholder's child elements are its
  fallback content, used only when the caller did not provide that slot.
- Supplied content for an undeclared slot, duplicate slot assignments, duplicate
  slot placeholders, or children when the component declares no default slot
  are diagnostics. Slot names use kebab-case.
- Slot payloads are widget elements, not raw text; wrap visible text in a
  `<label>`. Comments are ignored. Whitespace-only text is ignored; other text
  in a slot payload is diagnosed rather than silently discarded.
- An omitted slot with no fallback expands to no child nodes.

This explicit wrapper syntax separates a component's own parameters from named
child regions and does not add special expressions to attribute values.

## Expansion, recursion and Rust parity

- A component declaration emits no root node. Each invocation substitutes
  parameters and slot content in the template, then lowers the expanded tree
  through the same registry and widget constructors as ordinary markup.
- Component names are resolved across the document. Recursive references and
  cycles between components are errors; recursive widget trees must be built in
  Rust, where their termination and data handling are explicit.
- A Rust function/builder that returns a `WidgetNode` is the direct Rust
  equivalent. Rust-registered component constructors may use the same
  parameter/slot contract, but remain Rust implementations.
- No markup body, callback, computed argument or state is evaluated by a
  component runtime. Rust remains responsible for behavior and state.

## Current implementation boundary

The parser currently treats `component`, `param` and `slot` as ordinary element
names; it does not collect declarations, validate parameters, expand slots or
detect recursion. Implementing this design needs a component-collection and
expansion phase before ordinary registry lowering, with source spans preserved
through expansion so diagnostics can point both to the use site and definition.
