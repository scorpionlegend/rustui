# `.etui` Diagnostics, Spans, Recovery and Error Codes

The `.etui` parser and lowering report problems as span-based diagnostics.
Every error carries a source location so tools and users can pinpoint the
issue. The parser uses error recovery to continue parsing after errors; the
lowerer reports errors but still produces valid results where possible.

## 1. Error types

### Parse errors (`etui_markup::Error`)

Represent a syntax problem in `.etui` markup. Every error carries a `Span`
pointing into the source string.

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    /// What went wrong.
    pub message: String,
    /// Where it went wrong (byte range in the source).
    pub span: Span,
}
```

**Construction** (`parser.rs:178`):

```rust
fn error(&mut self, message: impl Into<String>, span: Span) {
    self.errors.push(Error::new(message, span));
}
```

**Display** (`parser.rs:87`):

```
error: mismatched closing tag: expected `</a>`, found `</b>`
  1: <window>
  2:     <column>
  3:         <label text="Hi" />
  4:     </column>
  5: </window>
          <-- here     ^
```

The format is:

```
error: {message}
  {gutter}  --> {line}:{column}
  {gutter}   |
  {line:>number_width$} | {line_text}
  {gutter}   | {caret}
```

### Lowering errors (`etui_markup::lower::LowerError`)

Represent a problem during AST → `WidgetNode` lowering. Also span-based.

```rust
pub struct LowerError {
    /// Message describing the problem.
    pub message: String,
    /// Source span of the element/attribute where the problem occurred.
    pub span: Span,
}
```

Lowering errors do **not** stop lowering of other elements — the `LowerResult`
contains successfully built roots alongside any errors.

## 2. Spans

A `Span` identifies a contiguous region of source text.

```rust
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    /// Byte offset of the start of the span (inclusive).
    pub start: usize,
    /// Byte offset of the end of the span (exclusive).
    pub end: usize,
}
```

**Methods** (`parser.rs:68-69`):

- `span.start` / `span.end` — raw byte positions
- `span.text(source)` — the source string slice
- `span.line_column(source)` → `(usize, usize)` — one-based line and column

**Span creation** throughout the parser:

- `Span::new(start, end)` — create from byte offsets
- `Span::empty(pos)` — zero-length span at position `pos`
- `self.span` / `self.position` — tracked internally by the recursive-descent parser

## 3. Error categories

### Parser errors (syntax)

| Category | Example | Diagnostic message |
|---|---|---|
| Unknown element | `<bogus />` | `unknown element: "bogus"` |
| Unknown attribute | `<button foo="bar" />` | `unknown attribute: "foo"` |
| Missing required attribute | `<button />` (no `label`) | `attribute "label" is required for element "button"` |
| Wrong value kind | `<button enabled="maybe" />` | `attribute "enabled" expects a boolean, got "maybe"` |
| Unterminated comment | `<!-- text` | `unterminated comment` |
| Unterminated string | `<a value="unclosed` | `unterminated attribute value` |
| Malformed binding | `<a value=@ />` | `malformed binding reference` |
| Attributes without separator | `<a x="1"y="2" />` | `attributes must be separated by whitespace` |
| Unsupported escape | `<a value="bad\\q" />` | `unsupported escape sequence \`q\`` |

### Lowering errors (semantic / construction)

| Category | Example | Diagnostic message |
|---|---|---|
| Unresolved binding | `<label text=@status />` (no context) | `binding `@status` needs a binding-aware lowering context` |
| Unknown element (after registry check) | `<custom-thing />` | `unknown element: "custom-thing"` |
| Unknown attribute (after registry check) | `<button color="red" />` on a widget that doesn't accept `color` | `unknown attribute: "color"` |
| Wrong value kind | `<text-input font-size="notanumber" />` | `attribute "font-size" expects a number, got "notanumber"` |
| Text content on element that doesn't allow it | `<button>hello</button>` | `element "button" does not accept text content` |
| Missing required child | `<column> missing required child </column>` (per ChildPolicy) | `element "column" expects at least one child element` |
| Callback without registration | `on-click="handler"` where `handler` is not registered | `unknown event handler: "handler"` |

## 4. Error recovery

### Parser recovery

The recursive-descent parser **recovers from errors** and continues parsing.

- After an error, the parser attempts to synchronize by skipping to the next
  recognizable construct (next `<`, next `>`, next `-->`, etc.).
- **Every** error is recorded; parsing always finishes and returns a `Document`
  with an `errors` vector.
- The parser **never** panics or aborts due to a single syntax error.
- Recovered syntax may be semantically invalid (e.g., a self-closing tag parsed
  as an opening tag), but the AST structure is always well-formed.

**Recovery strategies**:

| Construct | Recovery method |
|---|---|
| Unknown element | Skip to next `>` or `/>` |
| Unknown attribute | Skip to next attribute separator (whitespace + name) |
| Unterminated string | Treat the value up to `>` as the string content |
| Mismatched closing tag | Record error; continue with the next sibling |
| Missing required attribute | Record error; treat the attribute as absent |
| Unexpected token | Skip forward to the next `<` or end of input |

### Lowerer recovery

The lowerer **reports errors but continues lowering** other elements.

- `lowerer.error(message, span)` pushes an error into `lowerer.errors` but does
  **not** halt the lowering pass.
- Successfully lowered elements are still added to `lowered.roots`.
- The application can check `lowered.is_ok()` / `lowered.errors` after lowering.
- Some errors **do** prevent construction of the affected widget (e.g., unknown
  element → that element and its children are skipped).

**Example**: lowering `<window><unknown><label text="hi" /></unknown></window>`

1. `<window>` lowers successfully.
2. `<unknown>` → error: `unknown element: "unknown"`; its children are skipped.
3. `<label text="hi" />` → still lowers normally (it's a sibling of `<unknown>`, not a child).
4. Result: `lowered.roots` contains the `window` root with the `label` child; one error is recorded.

## 5. Error code values

The parser uses static string messages for now; there is no numeric error code
enum. Errors are identified by their message text and span.

**Pattern** (`parser.rs:49-52`):

```rust
self.error(
    "mismatched closing tag: expected `</a>`, found `</b>`",
    Span::new(start, self.position),
);
```

**Pattern** (`lower.rs:514-516`):

```rust
self.error(
    format!("attribute `{name}` on `{}` expects a string, got {other:?}",
        element.name),
    attribute.span,
);
```

**Pattern** (`lower.rs:493-495`):

```rust
self.error(
    format!("`{name}` needs a Rust callback or type and cannot be lowered from markup alone"),
    element.name_span,
);
```

## 6. Diagnostics rendering

### In tests

```rust
#[test]
fn reports_unknown_elements() {
    let result = parse(r#"<window><bogus /></window>"#);
    assert!(!result.is_ok());
    assert!(result.errors.iter().any(|e| e.message.contains("unknown element")));
}
```

### In documentation

Error messages are designed to be self-explanatory and include:

- The **offending token** or construct
- The **expected** kind or value
- The **source location** (span)
- A **caret** pointing to the exact column (when rendered)

### In CI / tooling

The `errors` vector on `Document` / `LowerResult` is the canonical source of
diagnostics. Tools can:

- Filter by message pattern
- Group by element/attribute name
- Render with source snippets (the `Display` impl format above)
- Exit with non-zero code if any errors exist (for CI gate)

## 7. CI and test coverage

All parser lowering errors are covered by unit tests in `crates/etui-markup/src/`:

- **Parser tests** (`parser::tests::*`): cover every syntax form and its error case
- **Lowering tests** (`lower::tests::*`): cover every element/attribute and its error case
- **Integration tests** (`tests/feature_parity.rs`, `tests/optional.rs`): verify that
  valid `.etui` lowers to equivalent `WidgetNode` trees

**Test pattern**:

```rust
#[test]
fn reports_unknown_attributes() {
    let result = parse(r#"<button color="red" />"#);
    assert!(!result.is_ok());
    assert!(
        result.errors.iter().any(|e| e.message.contains("unknown attribute")),
        "expected unknown attribute error, got {:?}", result.errors
    );
}
```

## 8. Design decisions

| Decision | Rationale |
|---|---|
| **Span-based** | Enables precise editor integration (caret pointing, source snippets). |
| **Always return Document/LowerResult** | Never panic; every parse/lowering produces a result plus errors. |
| **Recovery over abort** | Users can fix multiple errors in one pass; tooling can report all at once. |
| **No numeric error codes** | Messages are self-describing; enum would need constant maintenance as forms change. |
| **Separate parse vs. lower** | Parse errors are syntax; lower errors are semantic/construction. Different handling appropriate. |

## 9. Open questions (future)

| Question | Current approach |
|---|---|
| Error accumulation across rebuilds | Currently fresh each `parse`/`lower` call; incremental may track prior errors. |
| Error codes for tooling | Messages are the primary identifier; numeric codes could be added later. |
| Annex withRecovery grammars | Not needed for M5; recovery strategies are ad-hoc and sufficient. |
| Color/codes in terminal output | Depends on tool; the `Display` format is plain text, easily colorized by consumers. |

## 10. Reference

- **Parser**: `crates/etui-markup/src/parser.rs` — `Error` struct, `parse()` function, `error()` method
- **Lowerer**: `crates/etui-markup/src/lower.rs` — `LowerResult`, `Lowerer::error()`, `lower()` function
- **Span**: `crates/etui-markup/src/span.rs` (internal to parser) — `Span` struct, `start`, `end`, `text()`, `line_column()`
- **Tests**: `crates/etui-markup/tests/parity.rs`, `crates/etui-markup/tests/optional.rs`, `crates/etui-markup/src/parser::tests*`, `crates/etui-markup/src/lower::tests*`
- **Design**: `docs/etui-capabilities.md` — error-carrying lower; `docs/etui-format.md` — grammar errors

---
*This design is finalized for M5. New error categories or recovery strategies would be additional design decisions.*