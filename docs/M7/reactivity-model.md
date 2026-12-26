# M7: RustCraft Foundation — Reactivity Model

## Design Options

| Model | Description | Trigger Mechanism | State Flow |
|---|---|---|---|
| **Explicit update cycle** | State is held in `Rc<RefCell<T>>` or `Arc<T>`; when state changes, the app calls `widget.tree.request_redraw()`. | explicit `request_redraw()` call | State → redraw → layout → paint |
| **Observer pattern** | State objects notify observers when mutated. Observers update the UI tree. | `state.notify()` → observers re-render | State → notify → UI update |
| **Signal-based** | Signals (`create_signal`, `derive_signal`) automatically trigger updates when read/written. | read/write access to signal | State → signal → auto-reaction → UI |
| **Computed properties** | Derived state is computed from base state; UI re-renders when derived values change. | dependent recomputation | State → derived → UI re-render |

### ETUI‑Friendly Recommendation

Given that ETUI does not use a virtual DOM and relies on explicit layout/paint cycles, the **explicit update cycle** is the most natural fit:

1. **State** is stored in types that implement `Clone` + `PartialEq` (or use `Rc<RefCell<T>>` for interior mutability).
2. When state changes, the app calls `widget.tree.request_redraw()` (or the equivalent in the specific widget).
3. The framework runs a **layout pass** only if the change affects sizing; otherwise, only the **paint pass** runs.
4. This approach is consistent with the existing test suite (`crates/etui-widgets/tests/`) and requires no new runtime.

### Compatibility with Existing Tests

The 28 UI test scenarios in `crates/etui-widgets/tests/` should continue to pass without modification, since they explicitly call `measure_and_layout()` and `paint()` after state changes. A signal-based or observer model would require a compatibility layer or wrapper types.

### Migration Path

1. **Phase 1** — Keep explicit `request_redraw()` calls; no new reactivity crate.
2. **Phase 2** — Optional: add a signals crate (`signals` or `mithril`) as an opt‑in feature for developers who want fine‑grained reactivity.
3. **Phase 3** — If needed, replace explicit calls with signal-based updates in a future major release.

---
*This is a design draft for M7. The final reactivity model will balance ergonomics, performance, and compatibility with the existing ETUI codebase.*