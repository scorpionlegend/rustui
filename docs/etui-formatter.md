# `.etui` Formatter

Decision: a `.etui` formatter normalizes `.etui` source files into a
canonical form. It is a developer-tool convenience; it does not affect parsing
or lowering (the parser accepts the same syntax before and after formatting).

This is a design decision for M5; the formatter is not yet implemented but its
specification is documented so it can be built in a future phase.

## Formatting Rules

### 1. Global whitespace normalization

- **Collapse internal whitespace**: multiple spaces, tabs, and newlines within a
  line are collapsed to a single space, except inside quoted attribute values.
- **Preserve structural newlines**: blank lines between major sections are kept.
- **Trim leading/trailing whitespace** on each line.

### 2. Element and tag formatting

- **Self-closing tags** `<element attr="val" />`: one line, no parent closing tag.
- **Opening + closing tags** `<element>...</element>`: the opening tag on its own
  line, children indented by 2 spaces, closing tag on its own line with no
  extra indentation.
- **Multiline attributes** are encouraged but not required; the formatter may
  split a single-attribute-per-line format.

**Examples**:

```etui
<!-- Before -->
<window title="Main"><column spacing="8"><label text="Hi" /></column></window>

<!-- After -->
<window title="Main">
    <column spacing="8">
        <label text="Hi" />
    </column>
</window>
```

```etui
<!-- Before -->
<button label="Click" enabled="true" />

<!-- After -->
<button label="Click" enabled="true" />
```
( self-closing stays on one line when compact )

```etui
<!-- Before -->
<column>
  <label text="Hi"/>
</column>

<!-- After -->
<column>
  <label text="Hi" />
</column>
```