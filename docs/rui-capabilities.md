# `.rui` Capability Design

Status: design. The XML/HTML-inspired parser, element registry and lowering are
implemented in `rustui-rui`; this document fixes the capability semantics that
lowering and the Rust integration build on.

The rule from [rui-format.md](rui-format.md) still holds: **every `.rui`
capability must have an equivalent Rust API**, and markup never introduces a
second runtime, layout engine or widget set. `.rui` lowers into exactly the
`WidgetNode` tree an application would build by hand.

## 0. Naming and values

- Elements and attributes are kebab-case. `TextInput`, `text_input` and
  `text-input` all resolve to `text-input`.
- Attribute values are typed by the parser: quoted strings, bare numbers,
  bare booleans. A property expecting a number also accepts a quoted number
  (`spacing="8"`).
- Two reference forms appear inside attribute values:
  - `@name` - a Rust-provided value binding (`@draft`, `@user.name`).
  - `name` - in an `on-*` attribute, the name of a Rust handler.

```
<button label="Send" on-click="send" />
<text-input value="@draft" on-change="update_draft" />
<label text="@status" when="@show_status" />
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

Layout elements map one-to-one to RustUI containers: `panel`, `column`, `row`,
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
- Text is shaped by the framework's `TextSystem`; `.rui` never shapes text.

Rust parity: `Label::new("Hello").with_style(...).with_wrap(true)`.

## 3. Buttons and inputs

```
<button label="Save" on-click="save" />
<text-input placeholder="Search" value="@query" on-change="set_query" />
```

- `button` has `label` and optional text content.
- `text-input` exposes `placeholder`, `value` and `font-size`.
- `on-click`, `on-change`, `on-submit`, `on-focus` and `on-blur` name handlers
  from the Rust integration context.
- Disabled state comes from a binding (`disabled="@busy"`) once widgets expose
  it; the Rust API gains the same setter at the same time.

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
- Large collections use repetition (section 8) together with `virtual-list`,
  which needs a Rust row painter and therefore cannot be lowered from markup
  alone.

Rust parity: `List::new()`, `Table::new(2)`, `Tabs::new(["Compose",
"Preview"])`, `TreeNode::new("Documents")`.

## 5. Event handlers

```
<button label="Undo" on-click="undo" />
<text-input on-key="handle_key" on-ime="handle_ime" />
```

- The value is a **handler name**, never an expression or a closure body.
- Handlers are supplied by the Rust application through a handler registry.
- An unknown handler is a lowering error, not a silent no-op.
- Handler callbacks receive the same RustUI event types as Rust widgets, so
  logic and state stay in Rust.

## 6. Data bindings

```
<column>
    <label text="@status" />
    <text-input value="@draft" on-change="set_draft" />
    <button label="Send" disabled="@sending" on-click="send" />
</column>
```

- `@name` names a value provided by the Rust side; dotted access (`@user.name`)
  names a field on that bound value. The finalized syntax and type-conversion
  rules are in [rui-values.md](rui-values.md).
- The intended data flow is one-way: `value="@draft"` plus `on-change` to write
  back. Two-way `bind:` is deliberately deferred; explicit value/change pairs
  keep data flow visible.
- A Rust-owned binding context must resolve the name and check the property's
  expected type. There is no hidden reactive runtime in `.rui`. The current
  plain `lower` API does not accept a binding context and reports unresolved
  bindings rather than substituting a value.

Rust parity: applications own the bound values and update them in response to
RustUI events.

## 7. Conditional rendering

```
<if test="@has_unread">
    <label text="New mail" />
    <else />
    <label text="No new mail" />
</if>
```

- `if` is a markup control element, not a widget. `test` is a binding or a
  literal.
- `else` is an optional child element.
- Lowering emits Rust `if`/`else` around the lowered children, so the widget
  tree contains only the active branch.
- Arbitrary expressions are not allowed; only bindings and literals.

Rust parity: `if has_unread { node } else { other }`.

## 8. Repeated components

```
<for each="@messages" item="message" index="i">
    <label text="@message.subject" />
</for>
```

- `each` is a binding to an iterable, `item` (and optional `index`) name the
  loop values.
- Lowering emits a Rust `for` loop; children are lowered once per item.
- Repetition is data-driven only. There are no loops over arbitrary code.

Rust parity: `for (i, message) in messages.iter().enumerate() { ... }`.

## 9. Reusable custom components

Two kinds, both lowering to ordinary nodes:

```rui
<component name="card" params="title">
    <panel padding="8">
        <label text="@title" />
        <slot />
    </panel>
</component>

<card title="Composer">
    <text-input placeholder="Write..." />
</card>
```

- `.rui` components declare typed parameters and an optional `<slot />`.
- Invocation passes attributes and children; children fill the slot.
- Parameters are the only names in scope inside the component body.
- Components are expanded during lowering; they have no runtime identity.
- Rust components are registered by name in the integration context
  (`open-write-editor`, `virtual-list`), giving markup access to any widget
  constructor the application exposes.

Recursion is detected and reported. Unknown parameters, missing required
parameters and slot content in a component without a slot are errors.

## 10. Styling and themes

Phase 1: inline attributes (`padding`, `spacing`, `background`, `color`,
`radius`) - implemented.

Phase 2:

```
<button label="Save" class="primary" />
<panel class="surface elevated" />
```

- `class` names a rule in a Rust-owned style sheet built on the token-based
  style system (`rustui-widgets::style`).
- Themes and skins are Rust values (`Theme`, `StyleTheme`); markup references
  them but never embeds a parallel stylesheet language.
- Theme switching happens at runtime in Rust and needs no tree rebuild, so
  `.rui` documents are theme-independent.

Rust parity: the same `Theme`/`StyleTheme` values and `class`-style lookups
through the Rust API.

## 11. Rust application integration

```
rui source ──parse──▶ Document ──validate──▶ ElementDef/AttributeDef
                    ──lower──▶ WidgetNode(s)  (bindings + handlers resolved)
                    ──build──▶ WidgetTree / Ui
```

- The runtime entry point takes the source, a `Registry`, and a context of
  bindings, handlers and Rust component constructors:
  `lower_with(source, &registry, &mut context)`.
- The context is generic over the application's state; `.rui` has no global
  state of its own.
- Errors carry spans and are rendered with source excerpts.
- `rustui` never depends on `rustui-rui`; applications opt in. A build-time
  code generator or proc macro can reuse the same parser and lowering later.
- OpenWrite, mail and document logic stay in application crates; the context
  exposes them as Rust components and handlers.

## 12. Capability matrix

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

## 13. Open questions

- Exact syntax for `if`/`for` (control elements versus attributes).
- Whether `@` references and `on-*` names share one namespace.
- How component parameters are typed and how errors point inside components.
- Whether `class` styles are resolved at lowering time or paint time.
- Which integration is primary: runtime lowering, build script or proc macro.
- How slots with multiple named regions are expressed.
