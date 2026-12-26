# `.etui` Diagnostics and Error Reporting

Decision: the `.etui` parser and lowering produce span-based errors that can be
rendered in the editor. The VS Code extension exposes these as inline problems,
hover tooltips, and a problems panel. Errors are also surfaceable through
`cargo test` and `cargo check`.

This is a design decision for M5; the diagnostics rendering is not yet built
into the extension but the data path is documented so it can be implemented in a future phase.

## Error Data Path

### 1. Parse errors (`Document::errors`)

The parser always returns a `Document` with an `errors: Vec<Error>` field.

```rust
pub struct Error {
    pub message: String,
    pub span: Span,
}
```

**Each error carries**:
- A `message: String` describing what went wrong
- A `span: Span` identifying the byte range in the source

**`Span` methods** (from `parser.rs`):
- `span.start` / `span.end` — byte offsets (inclusive start, exclusive end)
- `span.text(source)` — `&str` slice of the source
- `span.line_column(source)` → `(usize, usize)` — 1-based line and column

**Render format** (from `parser.rs:87`, `Display` impl):

```
error: {message}
  {gutter}  --> {line}:{column}
  {gutter}   |
  {line:>number_width$} | {line_text}
  {gutter}   | {caret}
```

**Example** (from a test):

```text
error: unknown element: "bogus"
  1: <window>
  2:     <bogus />
          ^^^^^
```

### 2. Lowering errors (`LowerResult::errors`)

The lowerer reports problems while still producing valid roots.

```rust
pub struct LowerError {
    pub message: String,
    pub span: Span,
}
```

**The application checks** `lowered.is_ok()` / `lowered.errors` after
`lower(document, registry)`.

**Example**: `<label text=@status />` without a binding context:

```
error: binding `@status` needs a binding-aware lowering context
  1: <window>
  2:     <label text=@status />
                       ^^^^^^^^^^^
```

### 2. VS Code Extension Diagnostics

The extension reads the `errors` vectors and reports them through the VS Code
diagnostics API.

**Data flow**:

1. User saves a `.etui` file (or on trigger)
2. Extension invokes `parse(source)` and/or `lower(&doc, &registry)`
3. Results contain `errors: Vec<Error>` / `errors: Vec<LowerError>`
4. Extension converts each error to a `Diagnostic` object
5. Extension sets `Diagnostic::range()` from `span.start..span.end` (byte range)
6. Extension sets `Diagnostic::severity()` based on error type
7. Extension renders in the **PROBLEMS** panel and as **inline underlines**

**Diagnostic severity**:

| Source | Suggested severity |
|---|---|
| Parse error (syntax) | `Error` |
| Lowering error (semantic) | `Warning` or `Error` |
| Both | `Error` has priority |

**Diagnostic range**: the `span` byte range. If the span is zero-length (e.g.,
at cursor position), the extension may use the word/token range instead.

**Example Diagnostic** (VS Code `Diagnostic`):

```typescript
{
  severity: DiagnosticSeverity.Error,
  range: { start: { line: 1, character: 28 }, end: { line: 1, character: 45 } },
  message: "unknown element: \"bogus\"",
  source: "etui",
  code: Some(1001),
}
```

## Editor Integration Features

### 1. Inline Underlines

- Each parse/lowering error underlines the offending source region.
- Hover shows the error message.
- Multiple errors can underlap; the renderer orders by source position.

### 2. Problems Panel

- All errors from the current file appear in the **PROBLEMS** sidebar.
- Clicking an entry jumps to the error location and selects the span.
- Errors persist across saves; new errors are added, fixed errors are removed.

### 3. Hover Tooltips

- Hovering over underlined text shows the error message.
- Includes the `span.line_column(source)` rendering for context.

### 4. Error Summary

- On save, the extension can report: `N errors, M warnings`.
- If `N > 0`, `cargo check` / `cargo test` may also surface them.

## Design Decisions

| Decision | Rationale |
|---|---|
| **Span-based** | Enables precise editor integration (caret pointing, source snippets). |
| **Always return errors** | Never panic; every parse/lowering produces a result plus errors. |
| **Separate parse vs. lower** | Parse errors are syntax; lower errors are semantic/construction. Different UI possible. |
| **VS Code diagnostics API** | Familiar pattern for Rust/ VS Code extensions; works across platforms. |
| **No numeric error codes** | Messages are self-describing; enum would need constant maintenance. |
| **Diagnostics on demand** | Not on every keystroke (too expensive); triggered on save or explicit check. |

## VS Code Extension Implementation (planned)

**Minimal contribution** (not yet added to `package.json`):

```json
{
  "contributes": {
    "diagnostics": {
      "etui": {
        "path": "**/*.etui",
        "severity": 1, // Error
      }
    }
  }
}
```

**Diagnostic provider function** (pseudo-code):

```rust
fn provide_etui_diagnostics(document: Document, registry: Registry) {
    for error in document.errors {
        let range = ByteRange::new(error.span.start, error.span.end);
        Some(Diagnostic {
            range,
            severity: DiagnosticSeverity::Error,
            message: error.message,
            source: Some("etui"),
        })
    }
}
```

**Lowering diagnostics**:

```rust
fn provide_etui_lowering_diagnostics(result: LowerResult) {
    for error in result.errors {
        let range = ByteRange::new(error.span.start, error.span.end);
        Some(Diagnostic {
            range,
            severity: DiagnosticSeverity::Warning,
            message: error.message,
            source: Some("etui"),
        })
    }
}
```

## Open Questions (future)

| Question | Current approach |
|---|---|
| **Diagnostic on every save** | Yes; could be on every change with debounce, but M5 uses save-triggered. |
| **Diagnostics during typing** | Not in M5; would require incremental parsing and is a phase-2 concern. |
| **Suppressible errors** | Not yet; all errors from `parse`/`lower` are surfaceable. |
| **Error categorization by element** | Possible via message pattern matching; not yet implemented. |
| **Quick-fix actions** | Not yet; could be a follow-up for removing/common-workaround errors. |

## Reference

- **Parser**: `crates/etui-markup/src/parser.rs` — `Error` struct, `parse()` function, `error()` method, `Display` impl
- **Lowerer**: `crates/etui-markup/src/lower.rs` — `LowerResult`, `Lowerer::error()`, `lower()` function
- **Span**: `crates/etui-markup/src/parser.rs` internal — `Span` struct, `start`, `end`, `text()`, `line_column()`
- **VS Code diagnostics**: `package.json` `"contributes": { "diagnostics": ... }`
- **Tests**: `crates/etui-markup/tests/parity.rs`, `crates/etui-markup/tests/optional.rs`, `crates/etui-markup/src/parser::tests*`, `crates/etui-markup/src/lower::tests*`

---
*This design is finalized for M5. Diagnostics rendering implementation is a future phase;
the data path is documented so the VS Code extension can be built on top of it.*