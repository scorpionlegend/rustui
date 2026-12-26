# `.etui` Component Navigation

Decision: component navigation provides editor features for jumping between
`<component>` declarations and their use sites. This is a design decision for
M5; the data model and navigation rules are documented so the VS Code extension
can implement the feature in a future phase.

## Data Model

### 1. Component Declaration

A component declaration is a top-level `<component name="…">` element with
`<param>` children and a template root. Declarations are collected during
parsing, and each is assigned a unique identifier based on its source span.

**Declaration metadata**:

| Field | Source |
|---|---|
| `name` | `component` element's `name` attribute, kebab-case normalized |
| `span` | Source range of the `<component name="…">` start tag |
| `params` | `<param>` children: `name`, `type`, `default` |
| `template_root` | The single child element that forms the template |
| `has_default_slot` | Whether the template contains an unnamed `<slot />` |
| `named_slots` | Set of named `<slot name="…">` declarations |

**Example**:

```rust
// Parsed declaration metadata:
ComponentDecl {
    name: "message-card".to_string(),
    span: Span { start: 0, end: 45 },
    params: vec![
        Param { name: "title", type: "string", default: None },
        Param { name: "unread", type: "boolean", default: Some("false") },
        Param { name: "count", type: "number", default: Some("0") },
    ],
    template_root: Element { name: "panel", /* children */ },
    has_default_slot: true,
    named_slots: {"actions"},
}
```

### 2. Component Use Site

A component use site is an `<component name="…">` invocation with attributes
and children that fill the template's slots.

**Use site metadata**:

| Field | Source |
|---|---|
| `name` | The `name` attribute value (kebab-case normalized) |
| `span` | Source range of the `<component name="…">` start tag |
| `decl_span` | **Back-reference** to the declaration's span (once resolved) |
| `supplied_params` | Attributes passed at the use site |
| `supplied_slots` | Children supplied for named slots; unnamed children fill the default slot |
| `resolved` | `true` if the declaration was found and linked; `false` otherwise |

**Example**:

```etui
<message-card title=@subject unread=true count=2>
    <label text=@preview />
    <slot name="actions">
        <button label="Open" on-click="open_message" />
    </slot>
</message-card>
```

Use site metadata would track:
- `decl_span` → links back to the `<component name="message-card">` declaration
- `supplied_params`: `title=@subject`, `unread=true`, `count=2`
- `supplied_slots`: `actions` slot contains a `<button>`

## Navigation Directions

### 1. Declaration → Use Sites (Find All Usages)

Given a component declaration, list all `.etui` files and positions where it is
used.

**Algorithm**:

1. During parsing, build an index: `HashMap<normalized_name, Vec<(file_path, use_span)>>`
2. When the user triggers "Go to Usages" on a declaration, look up the name
3. Return all `(file, line, column)` positions

**Example**: If `message-card` is declared in `forms.etui` and used in `ui.etui` and `settings.etui`, the navigation feature lists all three locations.

### 2. Use Site → Declaration (Go to Definition)

Given a `<component name="…">` use site, jump to the declaration.

**Algorithm**:

1. Read the `name` attribute from the use site
2. Normalize to kebab-case (same rules as the registry)
3. Look up the declaration in the index
4. If found, open the file at the declaration's `span`
5. If not found, surface a "not found" diagnostic

**Example**: Clicking on `<message-card` in `ui.etui` opens `forms.etui` at the
`<component name="message-card">` line.

### 3. Use Site → Parameter Details

When navigating to a use site, show the component's parameter declarations in
a hover or sidebar.

**Displayed information**:

- Parameter names and types
- Which have defaults, and what the defaults are
- Which are required (no default)

**Example hover**:

```
message-card
────────────
Params:
  title   string   (required)
  unread  boolean  (default: false)
  count   number   (default: 0)

Children:
  <slot />                       (default/unnamed slot)
  <slot name="actions">...</slot>  (named slot)
```

## VS Code Integration

### 1. Trigger Characters / Commands

- `F12` or `Ctrl+Click` on a `<component name="…">` use site → Go to Definition
- `Ctrl+Shift+F12` or `Shift+F12` on a declaration → Find All Usages
- A command palette entry: `ETUI: Go to Component Declaration`

### 2. Data Structures for the Extension

**Index** (built once per workspace reload):

```typescript
interface ComponentIndex {
  // Maps normalized name → list of declaration spans
  declarations: Map<string, DeclarationInfo[]>;
  // Maps normalized name → list of use-site spans with metadata
  uses: Map<string, UseInfo[]>;
}
```

**DeclarationInfo**:

```typescript
interface DeclarationInfo {
  name: string;          // kebab-case
  file: string;          // relative path
  span: { start: number; end: number; } // byte range
  params: ParamInfo[];
  template_root: string; // element name
  has_default_slot: boolean;
  named_slots: string[];
}
```

**UseInfo**:

```typescript
interface UseInfo {
  name: string;          // kebab-case, matches declaration
  file: string;
  span: { start: number; end: number; };
  supplied_params: { [key: string]: string }; // attr_name → attr_value
  supplied_slots: string[]; // names of slots filled by caller
  resolved: boolean;
}
```

### 2. Commands

- **`etui.goToComponentDefinition`**: Jumps from a use site to its declaration.
- **`etui.findComponentUsages`**: Shows all places a component is used in the
  workspace.
- **`etui.showComponentParams`**: Hover shows the component's parameter signature.

### 2. UI Flow

**Go to Definition** (F12 on `<message-card`):

1. Cursor is on the `name` attribute of a `<component>` use site.
2. Extension reads the `name` value, normalizes it.
3. Looks up the index; if exactly one declaration matches, opens the file.
4. If multiple declarations with the same name exist (unlikely but possible with
   custom registrations), shows a picker.
5. If no declaration found, shows a diagnostic: "Component `message-card` not
   defined; ensure it is registered in the `Registry`."

**Find All Usages** (Ctrl+Shift+F12 on `<component name="message-card">`):

1. Extension looks up the normalized name in the index.
2. Lists all `(file, line, column)` positions where the component is used.
3. User clicks one → jumps to that location.

**Show Params** (hover over `<message-card`):

1. Extension reads the use site, looks up the linked declaration.
2. Displays the parameter table in a hover tooltip.
3. If no declaration is linked (e.g., custom component not in index), shows
   "Component definition not found."

## Design Decisions

| Decision | Rationale |
|---|---|
| **Kebabe-case normalization** | Component names are normalized the same way the registry does, so `MessageCard`, `message-card`, and `message_card` all resolve to the same entry. |
| **Index built at parse time** | The index is constructed once when the workspace loads (on first `.etui` file parse). It is not incrementally updated per-keystroke (M5 design choice). |
| **No semantic resolution beyond naming** | The navigator matches by name string only; it does not check parameter compatibility or slot consistency at navigation time. That check would be a separate feature. |
| **No recursive navigation** | Navigating from a use site goes to the declaration; navigating from the declaration does not automatically go to use sites (though "Find All Usages" is available). |
| **Future: type-aware navigation** | Future phases could integrate with the type checker to only show declarations where parameter types match the use site. |

## Open Questions (future)

| Question | Current approach |
|---|---|
| **Index invalidation** | Index is rebuilt on workspace reload; no incremental updates in M5. |
| **Multiple declarations with same name** | If two custom components have the same normalized name, the index stores both; the user picks via picker. |
| **Cross-workspace navigation** | Index is per-workspace; cross-workspace nav not supported in M5. |
| **Navigation from declaration** | "Go to Definition" from a declaration goes nowhere by default; "Find All Usages" is the counterpart. |
| **Parameter validation on nav** | Not checked; the navigator shows the declaration's params regardless of whether the use site matches. |

## Reference

- **Component design**: `docs/etui-components.md` — declaration/invocation contract
- **Registry**: `crates/etui-markup/src/registry.rs` — `Registry::builtin()`, `register()`
- **Parser**: `crates/etui-markup/src/parser.rs` — `parse()`, component element handling (currently treated as ordinary)
- **VS Code extension**: planned `package.json` contributions for diagnostics, completions, and navigation
- **Tests**: `crates/etui-markup/tests/feature_parity.rs` — verifies lowering, not navigation

---
*This design is finalized for M5. Component navigation implementation is a future phase;
the data model and navigation rules are documented so the VS Code extension can be built on top of it.*