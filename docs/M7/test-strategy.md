# M7: RustCraft Foundation — Test Strategy

## Decision

Use a layered test strategy centered on deterministic ETUI tree tests.

## Layers

1. **Unit tests (state/logic)**
   - Pure Rust tests for app state, reducers/update functions, and services.
   - No windowing, no rendering backend.

2. **UI state -> visual tests (primary)**
   - Build widget tree from state, run measure/layout/paint, assert:
     - layout rects/sizes
     - accessibility tree/roles/labels
     - paint commands/scene output (or key command properties)
   - Use `ManualClock` for animation/time-dependent behavior.

3. **Integration tests**
   - End-to-end flows across widgets + OpenWrite editor + app state (compose, selection, focus, clipboard/IME where supported).
   - Run in `cargo test` (headless/software renderer where applicable).

4. **Golden/snapshot tests (selective)**
   - For stable visual scenes, snapshot serialized scene/paint commands (or rendered images when renderer is involved).
   - Keep golden scope small (high-value screens: mail shell, composer, theme variants).

## Conventions

- Prefer deterministic, headless tests.
- Avoid timing sleeps; use manual clocks/explicit steps.
- Existing widget tests remain the baseline and must keep passing.
- New M7+ features add tests in the same crate/feature area.

## Baseline (existing)

- `etui-widgets/tests/mail_shell.rs`
- `etui-widgets/tests/themes.rs`
- `etui-widgets/tests/resizable.rs`
- `etui-widgets/tests/performance.rs`
- `etui-widgets/tests/presentation.rs`
- `etui-openwrite/tests/editor_integration.rs`
- `etui-markup` feature-parity/optional tests 

## CI

- `cargo test --workspace` is the required baseline gate.
- Add feature-matrix CI only when optional features/backends are added.