# M7: RustCraft Foundation — State Management

## Core State Management Approaches

| Approach | Description | Pros | Cons |
|---|---|---|---|
| **Signals** | Fine-grained reactive primitives (`createSignal`, `onSignal`) that trigger updates only when specific values change. | Minimal re-render overhead; fine-grained tracking; popular in SolidJS, Qwik. | Requires signal-aware runtime; learning curve for developers new to signals. |
| **Signals-based** | Higher-level combinators (`derived`, `effect`, `watch`) built on top of signal primitives. | More ergonomic; automatic cleanup; good for complex derivations. | Still depends on underlying signal runtime. |
| **Pub-Sub** | Publishers emit events; subscribers react. Decouples producers and consumers. | Loose coupling; good for cross-cutting concerns. | Can lead to "spaghetti" event flows; harder to reason about data provenance. |
| **Manual update cycles** | State is updated explicitly; the UI re-renders when the app calls `request_redraw()` or similar. | Full control; no hidden reactivity; easy to debug. | Manual bookkeeping; UI updates may lag state changes if not explicitly triggered. |

### ETUI Recommendation

Given ETUI's existing architecture (no virtual DOM, explicit layout/paint cycle), a **hybrid approach** is recommended:

1. **Explicit state holders** (`Rc<RefCell<T>>`, `Arc<T>`) for UI state that needs to trigger rebuilds.
2. **Optional signal crate** (e.g., `signals` or `mithril`) for developers who want fine-grained reactivity.
3. **Manual `request_redraw()`** calls when state changes affect the UI, which is the simplest and most compatible approach with ETUI's current design.

### Test Strategy Baseline

The existing 28 UI test scenarios in `crates/etui-widgets/tests/` provide a solid baseline. Migration to M7 should:

- Replicate these tests with the new state management approach.
- Ensure no regression in layout, painting, or event behavior.
- Add golden file comparisons for paint output across state changes.

---
*This is a design draft for M7. The final approach will depend on ergonomics, performance, and compatibility with the existing ETUI codebase.*