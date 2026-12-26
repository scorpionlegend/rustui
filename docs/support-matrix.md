# Support Matrix and Known Limitations

## Support Matrix

| Area | Windows | macOS | Linux | Notes |
|---|---|---|---|---|
| Core widgets/layout/render (`etui-core/widgets/render`) | Supported (CI) | CI | CI | Primary local validation in this repo was on Windows. |
| Software renderer | Supported | CI | CI | Headless tests/scene validation. |
| OpenWrite editor integration | Supported | CI | CI | Composition/clipboard tests in `etui-openwrite`. |
| Clipboard | Platform-dependent | Platform-dependent | Platform-dependent | Requires platform clipboard service. |
| Drag and drop | Platform-dependent | Platform-dependent | Platform-dependent | Widget accepts payloads; platform must supply events. |
| IME (basic) | Implemented | Implemented (platform-dependent) | Implemented (platform-dependent) | Real CJK IME validation still manual. |
| Keyring/secrets | Windows native backend via `keyring` | Supported by `keyring` backend | Supported by `keyring` backend | Real keyring round-trip test is ignored by default. |
| WebView | Placeholder/host-mounted | Placeholder/host-mounted | Placeholder/host-mounted | No built-in web engine; host must embed native webview. |
| Git clone (libgit2) | Supported | CI | CI | Requires native git/libgit2 build deps on CI images. |

## Known Limitations

- Real CJK IME composition/candidate-window validation requires enabled system IME desktop sessions (see `docs/ime-validation.md`).
- High-DPI validation requires manual visual checks on real displays.
- WebView is not a full embedded browser in ETUI; it is a platform-backed slot/placeholder.
- Accessibility has code-level audit coverage; full screen-reader manual audit is still recommended.
- Release publishing is workflow-documented but crates.io publish is dry-run/manual-token by default.
- Fuzz targets exist but long-running fuzz campaigns are not executed in normal CI.
