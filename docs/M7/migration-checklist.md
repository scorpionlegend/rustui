# M7: RustCraft Foundation — Migration Checklist

## 1. Replicate Existing Test Scenarios

- [ ] Copy the 28 UI test scenarios from `crates/etui-widgets/tests/` into the new M7 structure.
- [ ] Ensure all existing tests pass with `cargo test -p etui-widgets --test <test_name>`.
- [ ] Verify that layout, painting, and event behavior are unchanged.

## 2. Set Up Project Structure

- [ ] Create the recommended directory layout (see `project-structure.md`).
- [ ] Update workspace `Cargo.toml` with the correct members and dependencies.
- [ ] Add `.vscode/` configuration for VS Code extension and language support.
- [ ] Add `docs/M7/` design documents (state‑management, reactivity‑model, test‑strategy).

## 3. Choose and Implement State Management

- [ ] Decide on an explicit update cycle (recommended for M7).
- [ ] If using signals, add the signal crate as an optional dependency.
- [ ] Implement the chosen approach and ensure `cargo test --workspace` passes.

## 4. Migrate or Replicate Test Scenarios

- [ ] Replicate all 28 existing UI test scenarios.
- [ ] Add 5–10 new tests for state‑management scenarios.
- [ ] Add golden file comparisons for 3 key scenarios.
- [ ] Verify `cargo test --workspace` passes with all new tests.

## 5. Update Documentation

- [ ] Write design documents for state management, reactivity model, and test strategy.
- [ ] Update the roadmap (`ROADMAP.md`) to reflect M7 progress.
- [ ] Add VS Code extension configuration if needed.
- [ ] Update the `README.md` with any new build or run instructions.

## 5. Final Verification

- [ ] Run `cargo test --workspace` and ensure all tests pass.
- [ ] Run `cargo clippy --workspace --all-targets` and fix any warnings.
- [ ] Document any breaking changes or migration steps for users.
- [ ] Tag the release (e.g., `v0.4`, `v0.5`, etc.) if appropriate.

---
*This checklist is draft #1 for M7. It will be refined as the foundation work progresses.*