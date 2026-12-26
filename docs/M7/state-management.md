# M7: RustCraft Foundation — State Management

## Decision

ETUI's core state management approach is **explicit state with an event-driven update cycle**.

### Primary model (framework-level)

- **App-owned state**: application state lives in plain Rust structs/enums owned by the app (or `Rc<RefCell<T>>` / `Arc<Mutex<T>>` where shared access is needed).
- **Event handlers mutate state**: widget callbacks / event handlers update state directly.
- **Explicit invalidation**: after state changes, the app requests redraw/layout through the existing widget tree/window API (`request_redraw()`, `request_layout()` as applicable). No hidden scheduler.
- **Retained widget tree**: ETUI keeps a retained widget tree; widgets read state during measure/layout/paint. The framework does not require rebuilding the whole tree for every state change.

This matches ETUI's current architecture (retained tree, explicit paint/layout, no virtual DOM) and keeps the core dependency-free.

### Secondary patterns (optional, app-level)

- **Signals/observables**: apps may use a signals crate for fine-grained derived state, but ETUI core does not depend on one. Signal updates should end by calling the same explicit invalidation APIs.
- **Pub-sub/messages**: cross-component communication uses typed callbacks/messages (event bus pattern) at the app layer. Useful for decoupled features, but not a replacement for owning state.
- **Reducer/update loop**: apps that prefer Elm-like structure can implement `fn update(msg, state)` over the same explicit invalidation cycle.

### Rules

- No global mutable framework state required for UI correctness.
- State changes that affect visuals must result in an explicit redraw/layout request.
- Widgets remain general-purpose; app/domain state (mail accounts, OAuth, stores) stays outside ETUI.

### Why not signals-first in core

Signals give fine-grained reactivity but add runtime/ownership complexity and constrain widget APIs. ETUI's retained tree + explicit invalidation already supports efficient updates (including virtualized lists and targeted redraws), so signals are an optional app-level choice, not a core requirement.

### Baseline

The existing widget tests (including mail-shell, themes, performance/virtualization) serve as the baseline: state changes update widgets/tree behavior without introducing a framework-level reactive runtime.