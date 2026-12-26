# M7: RustCraft Foundation — Reactivity Model

## Decision

ETUI's reactivity model is **manual/explicit update cycles** with event-driven invalidation.

## Model

1. **Events arrive** (input, timer, backend response).
2. **App updates state** (plain Rust data; `Rc<RefCell<T>>`/`Arc<Mutex<T>>` when shared).
3. **App invalidates UI** via explicit redraw/layout requests.
4. **ETUI runs pass**: measure/layout only when needed; paint when redrawn.

This is the primary model for RustCraft on ETUI.

## Why this model

- Matches ETUI's retained widget tree and existing `request_redraw()`/event loop design.
- No framework runtime, scheduler, or signal graph required.
- Easy to test deterministically (mutate state, run pass, assert tree/scene).
- Works with virtualized lists and OpenWrite editor integration.

## Optional app-level patterns

- **Observer/pub-sub**: allowed for app services (e.g. backend events) but must end in explicit UI invalidation.
- **Signals**: optional app dependency for derived state; not an ETUI core dependency.
- **Reducer**: optional `update(msg, state)` style over the same invalidation cycle.

## Non-goals (for core)

- No implicit signal-tracked widget rebuild runtime in ETUI core.
- No required global reactive store.