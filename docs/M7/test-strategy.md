# M7: RustCraft Foundation — Test Strategy

## Existing Test Baseline

The following test suites already exist and should be the baseline for M7:

| Crate | Test File | Purpose |
|---|---|---|
| `etui-widgets` | `tests/mail_shell.rs` | Verifies mail shell assembles from general‑purpose widgets and paints correctly |
| `etui-widgets` | `tests/themes.rs` | Verifies light/dark theme switching without tree rebuild |
| `etui-widgets` | `tests/resizable.rs` | Verifies panel resizing and layout stability |
| `etui-widgets` | `tests/parity.rs` | Feature‑parity checks between `.rui` and Rust paths |
| `etui-rui` | `tests/optional.rs` | Verifies no other crate depends on `etui-rui` |
| `etui-rui` | `tests/feature_parity.rs` | Verifies 3 screens built through both `.rui` and Rust produce identical output |
| `etui-openwrite` | `tests/editor_integration.rs` | Verifies OpenWrite editor: typing, IME, clipboard, undo/redo, format changes |
| `etui-core` | (unit tests) | Verifies core types: geometry, color, events, accessibility |

## Recommended Test Strategy for M7

### 1. Replicate Existing Scenarios

- Replicate the 28 UI test scenarios as baseline tests under `crates/etui-widgets/tests/`.
- Ensure all existing tests pass with the new state management approach.
- Add golden file comparisons for paint output across state changes (light/dark, resize, etc.).

### 2. Add State‑Specific Tests

- Tests that verify state changes trigger the correct UI updates (layout/paint).
- Tests that verify `request_redraw()` or signal-based updates work correctly.
- Tests that verify no memory leaks or handle leaks occur during state churn.

### 3. Integration Tests

- End‑to‑end scenarios that combine UI state, OpenWrite editor, and navigation.
- Tests that verify the composer (OpenWriteEditor) integrates correctly with the mail shell.
- Tests that verify accessibility state (focus, selection) is preserved across state changes.

### 4. Golden File Workflow

- Store reference paint output for key scenarios (mail shell, form layouts, etc.).
- Use `cargo insta` or manual comparison to detect regressions.
- Store golden files in `docs/M7/golden/` or `crates/*/tests/golden/`.

### 5. CI Integration

- Ensure `cargo test --workspace` passes on every commit.
- Add a CI job that runs the full test suite with `--all-features` if optional features are added.
- Track test coverage and ensure no test is added without corresponding coverage.

### Migration Checklist

- [ ] Replicate all 28 existing UI test scenarios.
- [ ] Add 5–10 new tests for state‑management scenarios (signals, observers, explicit updates).
- [ ] Add golden file comparisons for 3 key scenarios (mail shell, form layout, theme switch).
- [ ] Verify `cargo test --workspace` passes.
- [ ] Add CI pipeline configuration if not already present.

---
*This is a design draft for M7. The final test strategy will depend on the chosen state management approach and the team's testing preferences.*