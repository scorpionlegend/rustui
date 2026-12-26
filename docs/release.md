# Packaging and Release Automation

## CI
- `.github/workflows/ci.yml`: test matrix (Windows/macOS/Linux).
- `.github/workflows/release.yml`: tag/workflow-dispatch build+test; publish job placeholder.

## Release steps
1. Update versions in workspace/Cargo manifests as needed.
2. Update `docs/migration-guide.md` and changelog/release notes.
3. Run locally:
   - `cargo test --workspace`
4. Tag and push:
   - `git tag vX.Y.Z`
   - `git push origin vX.Y.Z`
5. Confirm GitHub Actions release workflow passes.

## crates.io publishing
- Publish in dependency order (`etui-core`, `etui-render`, `etui-widgets`, `etui-platform`, `etui-openwrite`, `etui-markup`, `etui-webview`, `etui`).
- Use `CARGO_REGISTRY_TOKEN` secret for automated publish (workflow currently dry-run by default).
