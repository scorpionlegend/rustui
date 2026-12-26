# `.etui` Naming and Element Registry

The parser preserves names as written. Registry and lowering lookups normalize
names with `kebab_case`, so spelling/case conventions resolve to the same
registered vocabulary.

## Name normalization

`kebab_case` applies these rules in order:

1. `_`, `-` and ASCII space each act as a separator. Runs collapse to one `-`,
   and separators at either edge are removed.
2. Insert `-` before an uppercase character when it follows a lowercase
   character or digit.
3. For an acronym followed by a lowercase word, insert a boundary before the
   last uppercase character: `XMLHttpRequest` → `xml-http-request`.
4. Lowercase Unicode characters using Rust's Unicode lowercase mapping.
5. Preserve all other characters unchanged.

Examples:

| Input | Normalized |
| --- | --- |
| `TextInput`, `text_input`, `text-input` | `text-input` |
| `paddingTop` | `padding-top` |
| `XMLHttpRequest` | `xml-http-request` |
| `already--kebab` | `already-kebab` |
| `__leading__` | `leading` |
| `État` | `état` |

Names used by built-ins and recommended for custom definitions are canonical
kebab-case. Custom definitions may be registered with other supported spellings;
lookups normalize both the request and definition, and equivalent definitions
replace one another.

## Registry contract

`Registry::builtin()` is the framework's built-in vocabulary. `Registry::new()`
starts empty; add custom elements with `register(ElementDef::new(name))`.
Definitions describe only markup validation and construction metadata; they do
not create new runtime/widget implementations. Custom lowering still requires
Rust code that constructs the resulting widget.

- **Element names:** an absent registry entry is an unknown-element diagnostic.
- **Attributes:** each element declares allowed attribute names, a `ValueKind`
  (`String`, `Number`, `Boolean`, `Any`) and whether it is required. Unknown
  attributes and incompatible literal kinds are diagnostics.
- **Bindings:** `BindingRef` values are provisionally accepted for typed kinds;
  a future binding context must resolve and verify the actual value type.
- **Children:** `ChildPolicy` is `None`, `Elements`, `Text` or `Any`. Lowering
  diagnoses content that violates the selected policy.
- **Replacement:** registering a definition with an equivalent normalized
  element name replaces the prior definition; it does not append a duplicate.
- **Attribute lookup:** attribute names normalize the same way as element
  names.

Example custom registration:

```rust
use etui_markup::{ElementDef, Registry, ValueKind};

let mut registry = Registry::new();
registry.register(
    ElementDef::new("StatusBadge")
        .attribute("backgroundColor", ValueKind::String),
);
assert!(registry.element("status-badge").is_some());
assert!(registry
    .element("status_badge")
    .unwrap()
    .attribute_named("background-color")
    .is_some());
```

The ETUI built-in list and all declared attributes are in
`Registry::builtin()` in `crates/etui-markup/src/registry.rs`. Tests check
normalization conventions, custom aliases, metadata, replacement semantics and
that the built-in inventory is canonical kebab-case.
