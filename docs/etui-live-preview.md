# `.etui` Live Preview and Reload

Decision: live preview allows seeing `.etui` changes reflected in the running
application without a full restart. Reload triggered on save (or explicit reload)
re-parses and re-lowers the `.etui` file, updating the `WidgetNode` tree while
preserving application state where possible.

This is a design decision for M5; the mechanism is documented so it can be
built on top of the existing parser/lowerer infrastructure in a future phase.

## Preview Mechanisms

### 1. Save-Triggered Reload

On each save of a `.etui` file (or on `Ctrl+S`), the editor:

1. Re-reads the file source
2. Invokes `etui_markup::parse(source)` → `Document`
3. Invokes `etui_markup::lower(&doc, &registry)` → `LowerResult<WidgetNode>`
4. Sends the new `WidgetNode` tree to the running application
5. The application replaces the affected subtree in the `WidgetTree`

**Preserved state** across reload:
- Rust-owned `Binding` values (if a binding-aware `lower_with` context is available)
- `WidgetId` assignments (these are allocation-specific; the navigator may remap)
- Focus position (if the tree structure hasn't changed)
- Selection highlights

**Invalidated state**:
- Any `WidgetId`-dependent references (these are reassigned on each reload)
- Layout rects (re-computed by the layout engine)
- Paint commands (re-generated from the new tree)

### 2. Hot-Reload via Build Script

A build script (`build.rs`) watches `.etui` files with `cargo:rerun-if-changed`:

1. On change, the build script can emit Rust code that embeds the `.etui` as a
   `&'static str` constant
2. Or the build script can invoke the parser/lowerer and write the resulting
   `WidgetNode` data to a `static` variable
3. The running application reads the updated static on the next redraw

This approach is useful at **compile time** or for **developer workflows** where
the app is restarted after `cargo build`.

### 3. Hybrid: Partial Tree Update

The application can choose to **diff** the old and new `WidgetNode` trees and
only update the changed parts:

1. Old tree → new tree diff
2. Identify moved, added, removed nodes
3. Update only the affected subtrees, preserving focus, selection, and scroll
   position where possible

This provides the smoothest UX but requires application-level logic.

## Data Path

### 1. Parse → Lower (each reload)

```
.etui file  ──parse──▶ Document ──lower──▶ LowerResult<WidgetNode>
         errors?   ↑              ↑
         yes     errors    errors
```

**Each reload** goes through the full parse/lower cycle. The parser is fast
(recursive-descent, span-preserving), and lowering is similarly efficient.

### 2. Application Integration

The application receives the new `WidgetNode` tree and:

1. **Replaces** the corresponding subtree in the existing `WidgetTree`
2. **Re-layouts** the affected area (`tree.layout(...)`)
3. **Re-paints** the affected area (`tree.paint(...)`)
4. **Preserves** focus/scroll/selection if the tree structure is unchanged

**Example integration** (pseudo-Rust):

```rust
fn handle_etui_reload(new_doc: etui_markup::Document, registry: etui_markup::Registry) {
    let result = etui_markup::lower(&new_doc, &registry);
    if let Ok(lowered) = result {
        // Replace the etui subtree in the app's WidgetTree
        app.ui.replace_etui_subtree(lowered.roots.remove(0));
        // Re-layout and re-paint
        app.ui.layout(&mut SimpleTextSystem::default(), &Theme::light(), VIEWPORT, 1.0);
        app.ui.request_repaint();
    } else {
        // Surface errors via the diagnostics system
        for error in result.errors {
            diagnostics.report(error);
        }
    }
}
```

## Design Decisions

| Decision | Rationale |
|---|---|
| **Save-triggered (not keystroke-triggered)** | Parsing/lowering has some cost; triggering on save avoids excessive work. Keystroke-triggered can be added later with debounce. |
| **Full re-parse/lower each time** | Simpler and more reliable than incremental parsing; the parser is fast enough for typical `.etui` files. |
| **Preserve what's possible** | Focus, selection, and scroll position are preserved when the tree structure is unchanged; `WidgetId`-dependent things are invalidated by design. |
| **No incremental AST caching** | Keeps the implementation simple; the parser is fast enough that caching isn't needed for M5. |
| **Application-controlled** | The mechanism is opt-in; apps that don't need live preview can ignore reload events. |
| **No state synchronization protocol** | The app decides what to preserve; there is no built-in state sync protocol in M5. |

## VS Code Integration (planned)

**Save trigger**:

- VS Code saves the `.etui` file → extension extension invokes `parse`/`lower`
- If errors: report via the diagnostics system (already implemented)
- If ok: send the new `WidgetNode` to the app via a channel or RPC

**Command palette**:

- `ETUI: Reload .etui` — manually trigger a reload without saving
- `ETUI: Toggle Live Preview` — enable/disable live preview mode

**Output channel**:

- Messages sent to the VS Code output panel: "ETUI reload successful — 3 widgets updated"
- Or: "ETUI reload errors — 2 syntax errors in forms.etui"

## Open Questions (future)

| Question | Current approach |
|---|---|
| **Incremental parsing** | Not in M5; full parse each reload. Could be a phase-2 optimization. |
| **State preservation heuristics** | Application-defined; no built-in rules. Future work could provide heuristics (e.g., "preserve scroll position if the same number of children"). |
| **Selective reload** | Reload the whole tree or a subtree? Application decides. Future could add subtree detection. |
| **Binding persistence** | Not yet; requires `lower_with` binding context. Future phase. |
| **Undo/redo across reload** | Not supported in M5; the app's existing undo stack may be invalidated. |

## Reference

- **Parser**: `crates/etui-markup/src/parser.rs` — `parse()`, fast span-preserving
- **Lowerer**: `crates/etui-markup/src/lower.rs` — `lower()`, efficient AST → WidgetNode
- **WidgetTree**: `crates/etui-widgets/src/tree.rs` — `layout`, `paint`, `replace_subtree` (app-dependent)
- **VS Code extension**: planned save-event handler, command palette entries, output channel messages
- **Design**: `docs/etui-component-navigation.md` — navigator data model (similar integration patterns)

---
*This design is finalized for M5. Live preview/reload implementation is a future phase;
the data path is documented so the application and VS Code extension can be built on top of
the existing parser/lowerer infrastructure.*