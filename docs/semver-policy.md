# Semver Policy

ETUI follows Cargo SemVer.

## Pre-1.0 (`0.x`)
- `0.x.y` -> `0.(x+1).0`: may include breaking API changes.
- `0.x.y` -> `0.x.(y+1)`: backwards-compatible fixes/features.

## 1.0+
- Breaking changes require a major version bump.
- Additive APIs/features require a minor version bump.
- Bug fixes/docs-only/internal changes use patch bumps.

## What counts as API
- Public types/traits/functions/macros and their signatures.
- Public crate/feature names.
- `.etui` markup syntax/registry behavior (for `etui-markup`).
- Behavioral contracts documented as stable (layout/event/accessibility/IME contracts).

## Deprecation
- Prefer deprecating before removal when practical.
- Provide migration notes in `docs/migration-guide.md` and changelog/release notes.
