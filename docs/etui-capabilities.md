# `.etui` Capability Design

Status: design. The XML/HTML-inspired parser, element registry and lowering are
implemented in `etui-markup`; this document records capability decisions. Handler,
binding and control-flow support is specified in
[etui-language-semantics.md](etui-language-semantics.md) but is not implemented yet.

The rule from [etui-format.md](etui-format.md) still holds: **every `.etui`
capability must have an equivalent Rust API**, and markup never introduces a
second runtime, layout engine or widget set. `.etui` lowers into exactly the
`WidgetNode` tree an application would build by hand.

## 0. Naming and values

- Elements and attributes are kebab-case. `TextInput`, `text_input` and
  `text-input` all resolve to `text-input`.
- Attribute values are typed as described in [etui-values.md](etui-values.md):
  quoted strings, bare strings/numbers/booleans, or bare `@` binding references.
- `@name` denotes a Rust-provided binding; an `on-*` value is a Rust handler
  name. Their distinct syntax and scope rules are specified in
  [etui-language-semantics.md](etui-language-semantics.md).

```etui
<button label="Send" on-click="send" />
<text-input value=@draft on-change="update_draft" />
<label text=@status />
```

## 1. Windows and layouts

`<window>` is the optional root. It configures the platform window; the
application owns the actual window object.

```
<window title="Mail" width="1000" height="700">
    <panel padding="12">
        <column spacing="8"> ... </column>
    </panel>
</window>
```

Layout elements map one-to-one to ETUI containers: `panel`, `column`, `row`,
`stack`, `flex` (`direction`, `justify`, `align`, `spacing`), `overlay`,
`sized-box`, `scroll-view`, `split-pane` and `tabs`.

- Layout is the framework's layout; markup only passes properties.
- `window` at lower time becomes the root container; its `title`, `width` and
  `height` are metadata for the application's window setup.
- A document may have several top-level elements; they become sibling roots
  unless a `window` wraps them.

Rust parity: `Panel::new().padding(...)`, `Column::new(8.0)`, `Flex::row()`,
`ScrollView::new()`, ...

## 2. Labels and text

```
<label text="Hello" size="14" color="#111827" />
<label wrap="true">Long text content</label>
```

- Text may come from the `text` attribute or from element content. When both
  exist the attribute wins; content is trimmed for whitespace-only text.
- `wrap` enables wrapping at the available width.
- Text is shaped by the framework's `TextSystem`; `.etui` never shapes text.

Rust parity: `Label::new("Hello").with_style(...).with_wrap(true)`.

## 3. Buttons and inputs

```
<button label="Save" on-click="save" />
<text-input placeholder="Search" value=@query on-change="set_query" />
```

- `button` has `label` and optional text content.
- `text-input` exposes `placeholder`, `value` and `font-size`.
- `on-click`, `on-change`, `on-submit`, `on-focus` and `on-blur` name handlers
  from the Rust integration context.
- Disabled state can be supplied by a binding (`disabled=@busy`) when the
  widget and a binding-aware Rust context support it.

Rust parity: `Button::new("Save").on_click(save)`,
`TextInput::new().placeholder("Search")`.

## 4. Lists and collections

```
<list spacing="2" selected="0">
    <label text="Inbox" />
    <label text="Drafts" />
</list>

<table columns="2" header-rows="1"> ... </table>
<tabs titles="Compose,Preview" selected="0"> ... </tabs>
<tree>
    <tree-node label="Documents" expanded="true"> ... </tree-node>
</tree>
```

- Collection containers accept child elements; the child order is the item
  order.
- `table` is a row-major grid: `columns` is required, children fill rows.
- `tabs` titles are comma-separated; each child is a page.
- Large collections use repetition (section 5) together with `virtual-list`,
  which needs a Rust row painter and therefore cannot be lowered from markup
  alone.

Rust parity: `List::new()`, `Table::new(2)`, `Tabs::new(["Compose",
"Preview"])`, `TreeNode::new("Documents")`.

## 5. Event handlers, bindings and control flow

The language decisions for named Rust handlers, typed `@` bindings, restricted
`if`/`else`, and data-driven `for` expansion are specified in
[etui-language-semantics.md](etui-language-semantics.md). These features keep
application logic and state in Rust; they are design decisions, not implemented
capabilities of the current plain lowering API.

```etui
<button label="Send" on-click="send" />
<text-input value=@draft on-change="set_draft" />

<if test=@has_unread>
    <label text="New mail" />
    <else />
    <label text="No new mail" />
</if>

<for each=@messages item="message" index="i">
    <label text=@message.subject />
</for>
```

Equivalent Rust uses ordinary callbacks, state reads, `if` expressions and
`for` loops. `.etui` introduces no expression evaluator or hidden reactive
runtime.

## 6. Reusable custom components

The component contract is decided in [etui-components.md](etui-components.md):
typed `<param>` declarations, one template root, a default slot plus optional
named slots, and explicit slot assignment at invocation. Components expand to
ordinary `WidgetNode`s without runtime identity. Rust functions/builders provide
the direct Rust equivalent.

This syntax is designed but not implemented yet; the current parser/lowerer does
not collect or expand component declarations.

## 7. Styling and themes

Phase 1: inline attributes (`padding`, `spacing`, `background`, `color`,
`radius`) - implemented.

Phase 2:

```
<button label="Save" class="primary" />
<panel class="surface elevated" />
```

- `class` names a rule in a Rust-owned style sheet built on the token-based
  style system (`etui-widgets::style`).
- Themes and skins are Rust values (`Theme`, `StyleTheme`); markup references
  them but never embeds a parallel stylesheet language.
- Theme switching happens at runtime in Rust and needs no tree rebuild, so
  `.etui` documents are theme-independent.

Rust parity: the same `Theme`/`StyleTheme` values and `class`-style lookups
through the Rust API.

## 8. Rust application integration

```
etui source ──parse──▶ Document ──validate──▶ ElementDef/AttributeDef
                    ──lower──▶ WidgetNode(s)  (bindings + handlers resolved)
                    ──build──▶ WidgetTree / Ui
```

- The future binding-aware entry point receives a `Registry` and a Rust-owned
  context of bindings, handlers and registered Rust components. This layer is
  not implemented yet; plain `lower` reports unresolved bindings and callbacks.
- The context is owned by the application; `.etui` has no global state of its
  own. Errors carry source spans.
- `etui` never depends on `etui-markup`; applications opt in. The selected
  direction is build-time Rust generation, reusing the parser and lowering.
- OpenWrite, mail and document logic stay in application crates and are exposed
  by those crates as Rust components and handlers.

## 9. Capability matrix

| Capability | Markup | Lowers to | Rust parity |
| --- | --- | --- | --- |
| Windows and layouts | `window`, containers | `WidgetNode` tree | containers |
| Labels and text | `label` | `Label` | `Label` |
| Buttons and inputs | `button`, `text-input` | `Button`, `TextInput` | same |
| Lists and collections | `list`, `table`, `tabs`, `tree-node` | collection widgets | same |
| Event handlers | `on-*="handler"` | Rust callback | `.on_click(...)` |
| Data bindings | `@name` | value passed at lowering | function arguments |
| Conditional rendering | `if` / `else` | Rust `if` | `if` |
| Repeated components | `for` | Rust `for` | `for` |
| Reusable components | `component`, `slot` | inlined subtree | functions / builders |
| Styling and themes | inline attrs, `class` | `Theme` / `StyleTheme` | same |
| Rust integration | lowering context | app state and handlers | direct calls |

## 10. Open questions

- Whether `class` styles are resolved at lowering time or paint time.
