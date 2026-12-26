# `.etui` Autocomplete for Elements and Attributes

Decision: `.etui` autocomplete is provided by the editor/IDE through the
language definition and completion items generated from the registry of built-in
and custom elements. The parser and lowerer do not implement a completion
engine; completion is a editor-side concern driven by the registered vocabulary.

This is a design decision; the grammar and registry already provide the
foundation (element names, attribute names, value kinds, kebab-case normalization).
Completion items are derived from this data.

## Completion Sources

### 1. Built-in elements (from `Registry::builtin()`)

The following elements are available for autocomplete, normalized to kebab-case:

| Written form | Normalized | Scope |
|---|---|---|
| `window` | `window` | root container |
| `panel` | `panel` | panel container |
| `column` | `column` | vertical layout |
| `row` | `row` | horizontal layout |
| `stack` | `stack` | stack layout |
| `flex` | `flex` | flex layout |
| `split-pane` | `split-pane` | split container |
| `button` | `button` | clickable button |
| `label` | `label` | text label |
| `text-input` | `text-input` | text input field |
| `text` | `text` | plain text |
| `image` | `image` | image display |
| `media-placeholder` | `media-placeholder` | placeholder for media |
| `sized-box` | `sized-box` | fixed-size box |
| `stack` | `stack` | stack widget |
| `popup` | `popup` | popup window |
| `dialog` | `dialog` | dialog window |
| `menu` | `menu` | menubar |
| `menu-item` | `menu-item` | menu item |
| `checkbox` | `checkbox` | binary choice |
| `radio` | `radio` | radio button |
| `scroll-view` | `scroll-view` | scrolling container |
| `scroll-bar` | `scroll-bar` | scrollbar |
| `list` | `list` | list view |
| `tabs` | `tabs` | tab navigator |
| `tab` | `tab` | individual tab |
| `table` | `table` | table layout |
| `table-column` | `table-column` | table column |
| `tree` | `tree` | tree view |
| `tree-node` | `tree-node` | tree node |
| `flex-direction-horizontal` | `flex-direction-horizontal` | flex direction |
| `flex-direction-vertical` | `flex-direction-vertical` | flex direction |
| `align-stretch` | `align-stretch` | alignment |
| `align-items-start` | `align-items-start` | alignment |
| `align-items-center` | `align-items-center` | alignment |
| `align-items-end` | `align-items-end` | alignment |
| `justify-start` | `justify-start` | justification |
| `justify-center` | `justify-center` | justification |
| `justify-end` | `justify-end` | justification |
| `background` | `background` | background color |
| `color` | `color` | text color |
| `radius` | `radius` | corner radius |
| `font-size` | `font-size` | text size |
| `spacing` | `spacing` | spacing/gap |
| `padding` | `padding` | padding |
| `border` | `border` | border |
| `enabled` | `enabled` | enable/disable |
| `disabled` | `disabled` | enable/disable |
| `on-click` | `on-click` | click handler |
| `on-change` | `on-change` | change handler |
| `on-focus` | `on-focus` | focus handler |
| `on-blur` | `on-blur` | blur handler |
| `on-key` | `on-key` | key handler |
| `on-ime` | `on-ime` | IME handler |
| `value` | `value` | input value |
| `placeholder` | `placeholder` | placeholder text |
| `placeholder` | `placeholder` | placeholder text |
| `title` | `title` | window title |
| `width` | `width` | window width |
| `height` | `height` | window height |
| `radius` | `radius` | corner radius |
| `border` | `border` | border |
| `class` | `class` | stylesheet class |
| `class` | `class` | class name |

### 2. Custom elements (from user's `Registry::new()`)

Users who create a custom `Registry` with `register(ElementDef::new("..."))` get
autocomplete for their custom element names, normalized to kebab-case.

### 3. Attribute names (per element)

Each element declares allowed attributes with `ValueKind` (`String`, `Number`,
`Boolean`, `Any`). Autocomplete suggests attribute names that the selected
element accepts.

**Example**: typing `<button` shows `label`, `enabled`, `on-click`, etc.
typing `<text-input` shows `value`, `placeholder`, `font-size`, etc.

### 4. Value completions for specific attributes

Attributes with constrained value kinds show relevant completions:

| Attribute | Completions |
|---|---|
| `enabled` | `true`, `false` |
| `align` | `stretch`, `start`, `center`, `end` |
| `justify` | `start`, `center`, `end` |
| `valign` (if supported) | `top`, `middle`, `bottom` |
| `direction` (split-pane) | `horizontal`, `vertical` |
| `role` (accessibility) | `button`, `text-input`, `menu`, etc. |

## Completion Triggers

- After `<` — shows element names
- After ` ` (space) following an element name — shows attribute names
- After `=` and `"`/`'` — shows no completion (value is free-form, but escape
  sequences may be suggested)
- After `@` — shows binding reference completions (if a binding context is
  active) — not yet implemented; `@` followed by a-z/_ starts a binding path

## Example Completion Sessions

### Session 1: Building a button

| User types | VS Code shows |
|---|---|
| `<bu` | `button` |
| `<button` | (no more element completions) |
| `<button ` | `enabled`, `label`, `on-click`, `class` |
| `<button en` | `enabled` |
| `<button enabled=` | (value input) |
| `<button enabled="` | (string completion starts) |

### Session 2: Building a layout

| User types | VS Code shows |
|---|---|
| `<col` | `column` |
| `<column ` | `spacing`, `align`, `justify` |
| `<column spac` | `spacing` |
| `<column spacing=` | (number input) |

### Session 3: Using a binding

| User types | VS Code shows |
|---|---|
| `<label text=` | (no binding completion yet — `@` starts a path) |
| `<label text=@` | (no completions yet — binding path not implemented) |

## Design Decisions

| Decision | Rationale |
|---|---|
| **Completion driven by registry** | The `Registry::builtin()` and `Registry::new()` are the single source of truth for what elements and attributes exist. Completeness is guaranteed by construction. |
| **No completion engine in parser/lowerer** | Keeps the frontend focused on parsing/lowering; editor features are orthogonal. |
| **Kebabs-case normalization** | Completer normalizes user input the same way the registry does (`TextInput` → `text-input`, etc.), so users can type either form. |
| **No `@` binding completion in M5** | Binding path completion requires a binding context API (`lower_with`) that is not yet implemented. The `@` prefix is recognized but no path completion is provided. |
| **Future: snippet library** | Complex patterns (e.g., `<split-pane fraction="0.3" divider="6" ...>`) could be provided as code snippets separately. |
| **Future: diagnostic integration** | If the user types an unknown attribute, the same diagnostic mechanism that reports errors in the `errors` vector can also inform the completer. |

## VS Code Implementation

The language definition (` .vscode/syntaxes/etui.tmLanguage.json`) provides basic
highlighting. Autocomplete is typically implemented via:

1. **`package.json` completion contributions** — not yet added; the `package.json`
   currently only contributes the language definition.
2. **Custom completion provider** — a `.ts` file in the extension that reads the
   registry and returns completion items. This would be a natural next step
   after the language definition is accepted.
3. **Snippets** — `.code-snippets` files for common patterns (e.g., a full
   `<window>` layout, `<button>` with handler, etc.).

**Minimal `package.json` addition for basic completion** (not yet implemented):

```json
"contributes": {
  "completions": {
    "triggerCharacters": ["<", " ", "@"],
    "provide": "etuiCompletion"
  }
}
```

## Open Questions (future)

| Question | Current approach |
|---|---|
| Trigger characters | `<` and ` ` are natural; `@` starts binding path (not implemented) |
| Scope of custom element completion | Only elements registered via `registry.register()` — not dynamically generated |
| Fuzzy matching vs. prefix matching | Prefix matching is simpler; fuzzy could be added later |
| How to surface unknown-attribute diagnostics during completion | The `errors` vector from `parse()`/`lower()` could be checked, but this requires running the parser incrementally |
| Snippet library for common patterns | Not yet; could be a follow-up contribution |

## Reference

- **Registry**: `crates/etui-markup/src/registry.rs` — `Registry::builtin()`, `ElementDef`
- **Grammar**: `docs/etui-format.md` — finalized XML/HTML-inspired grammar
- **Language definition**: `.vscode/syntaxes/etui.tmLanguage.json` — current highlighting
- **Tests**: `crates/etui-markup/tests/feature_parity.rs` — verifies lowering, not completion
- **Design**: `docs/etui-composition.md` — `.etui` and `.rs` share the same core

---
*This design is finalized for M5. Completion engine implementation is a future phase;
the documentation and registry data provide the foundation.*