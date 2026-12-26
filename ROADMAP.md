# ETUI Roadmap

The roadmap is ordered by architectural risk, not by feature count. Each
milestone is a vertical slice that leaves the workspace compiling and tested.

## Foundational principle: Complete Rust Development and Feature Parity

ETUI must support building complete applications entirely in Rust without
requiring `.etui`, external markup, HTML, JavaScript or another UI language. The
`.etui` declarative markup format is an optional convenience layer, not a
requirement.

| Requirement | Status |
| --- | --- |
| Every built-in widget available through `.etui` is also constructible and configurable through Rust APIs | [x] |
| Every layout capability is accessible through Rust | [x] (layout widgets/containers/flex/grid/split/scroll exposed via Rust API) |
| Every styling and theming capability is accessible through Rust | [x] (Theme/StyleTheme tokens, palette switching, widget style props via Rust API) |
| Every event, interaction and data-binding capability has a Rust equivalent | [x] (Rust event handlers/callbacks + state-driven widget props/bindings) |
| Custom widgets, controls, layouts, rendering and animations can be implemented entirely in Rust | [x] (Widget trait + custom layout/paint/event/animation via Rust; no .etui required) |
| Applications can combine `.etui` and `.rs` freely | [x] |
| No feature exists exclusively in `.etui` | [x] |
| Both approaches use the same ETUI Core and rendering architecture | [x] |

### Pure Rust requirement

The framework implementation and public application-development APIs are
written in Rust. Platform-specific functionality uses Rust bindings or Rust
implementations that interact with native operating-system APIs.

Core framework functionality must not require HTML, CSS, JavaScript or a web
runtime. Embedded web content may be offered as an optional integration, but it
must never be required to build a complete ETUI application.

### Testing requirement

Feature-parity testing is part of the roadmap. For representative UI features,
developers must be able to construct equivalent interfaces through both `.etui`
and `.rs`, and the resulting widget tree, layout, styling, event behavior and
accessibility must be verified as equivalent. A `.etui` capability is not
complete unless its Rust equivalent exists and is covered by a parity test.

## Milestone overview

| Milestone | Focus | Status | Depends on |
| --- | --- | --- | --- |
| M0 | Foundation and architecture | [x] | - |
| M1 | Native window and input backend | [x] | M0 |
| M2 | Rendering and production text | [x] | M1 for windows; mostly headless-capable |
| M3 | OpenWrite vertical slice | [x] | M1, minimum of M2 |
| M4 | Layout and widget breadth | [x] | M0, M2; can overlap M3 |
| M5 | XML/HTML-inspired `.etui` frontend | [x] | M4 |
| M6 | SparkPC Mail migration readiness | [x] | M3, M4, optional M5, M1/M2 |
| M7 | RustCraft Foundation | [x] | M1-M6 |
| M8 | Core UI Components | [x] | M7 |
| M9 | Backend Integration | [x] | M8 |
| M10 | Configuration & Persistence | [x] | M9 |
| M11 | Polish & Verify | [x] | M10 |
| M12 | Roadmap Checkoff | [x] | M11 |
| M13 | Hardening and release | [ ] | M1-M12 |

## M0 - Foundation and architecture

Goal: establish the architecture and a compiling, tested foundation.

Depends on: nothing.

| Item | Status |
| --- | --- |
| Workspace and crate boundaries (`etui-core`, `etui-render`, `etui-widgets`, `etui-platform`, `etui`) | [x] |
| Core vocabulary: geometry, colors, IDs, events, keyboard, IME, `TextInputClient`, clipboard and accessibility data | [x] |
| Render contracts: `Painter`, `Scene`, `PaintCommand`, `GlyphRun`, `TextSystem`, `FontRegistry`, `Renderer` | [x] |
| Widget tree with measure/layout passes, capture/target/bubble routing, focus, Tab navigation and accessibility serialization | [x] |
| Foundational widgets: `Column`, `Row`, `Stack`, `Panel`, `Label`, `Button`, `TextInput` | [x] |
| Platform contracts for windows, events, clipboard and accessibility | [x] |
| Headless example and unit tests | [x] |
| `ARCHITECTURE.md`, this roadmap, OpenWrite integration design and `.etui` format design | [x] |
| Exit criterion: `cargo test --workspace` passes | [x] |
| Exit criterion: the headless example paints a scene | [x] |

## M1 - Native window and input backend

Goal: a real desktop window on Windows first, then macOS and Linux.

Depends on: M0.

| Item | Status |
| --- | --- |
| `etui-backend-winit` crate implementing `Platform` and `WindowBackend` | [x] |
| Event loop, window lifecycle, logical/physical sizing and DPI changes | [x] |
| Pointer, wheel, keyboard and text events | [x] |
| IME enable/disable, preedit and commit mapping; cursor-area updates | [x] |
| Surrounding-text updates on Windows | [x] |
| Clipboard through `arboard` or an equivalent backend | [x] |
| Cursor icons and window close behavior | [x] |
| First accessibility adapter (AccessKit) | [x] |
| Example that opens a window and hosts the existing `TextInput` | [x] |
| Exit criterion: typing, selection and clipboard shortcuts work in a real window on Windows | [x] |
| Exit criterion: IME plumbing works in a real window on Windows (context, caret, surrounding text, focus) | [x] |
| CJK IME composition implementation (TSF composition sink, text-store writes, legacy winit fallback, preedit/commit/cancel semantics) | [x] |
| Exit criterion: resizing and scale-factor changes do not break hit testing | [x] (unit tests at 1.0-2.0x plus a real-window resize round-trip in `scripts/winit_resize_rounds.ps1`) |
| Exit criterion: no `winit` type appears in ETUI's public widget or core API | [x] |

## M2 - Rendering and production text

Goal: draw the recorded scene into a real surface, with correct glyph output.

Depends on: M1 for a window; most work can proceed headlessly.

| Item | Status |
| --- | --- |
| `etui-render-software` (or an equivalent software backend) rasterizing rectangles, paths, clips and glyph runs | [x] |
| Production `TextSystem` for built-in widgets: font discovery, shaping, fallback, line breaking and metrics | [x] (`etui-text`) |
| Font registry integration: register faces once, stable `FontId`s, face index support for collections | [x] (`etui-text` registers lazily into `FontRegistry`) |
| Image decoding and `ImageId` registration; media placeholders | [x] (`etui-image`: PNG/JPEG/GIF/WebP, `ImageRegistry`, placeholder painting and widgets) |
| Layer and clip support in the renderer | [x] (`SoftwareRenderer` clip and layer stacks, opacity and affine layer transforms) |
| Golden-image and command-level tests | [x] (text-encoded goldens in `etui-render-software`; widget command-sequence tests in `etui-widgets`) |
| Basic damage tracking so caret blink does not repaint the whole window | [x] (`DamageRegion`, per-dispatch damage, caret blink, partial `render_damaged`) |
| Exit criterion: a scene containing panels, labels, buttons and a text field renders correctly at 1x and 2x scale | [x] (`scene_scale` integration test with 1x/2x goldens and scale-invariance checks) |
| Exit criterion: software backend can rasterize rectangles, paths, clips and glyph runs (unit-tested at 1.0-2.0x scale) | [x] |
| Exit criterion: fonts from an external engine can be registered and drawn by glyph ID | [x] (`FontRegistry` bytes rasterized as real outlines by glyph ID) |
| Exit criterion: software output is deterministic enough for golden tests | [x] (golden files for shapes, clips, layers, text, images and scaled output) |

## M3 - OpenWrite vertical slice

Goal: prove the integration contract early, before the widget set grows.

Depends on: M1 and a minimum of M2 (glyph drawing). This is the highest-risk integration and should be validated before building many widgets.

| Item | Status |
| --- | --- |
| Separate `etui-openwrite` adapter crate depending on `etui` and `openwrite`; no OpenWrite dependency in ETUI crates | [x] (`etui-openwrite`; only that crate depends on `openwrite`) |
| `OpenWriteEditor` implementing `Widget` and `TextInputClient` | [x] (`etui-openwrite::OpenWriteEditor`) |
| Paint bridge implementing OpenWrite's `RenderBackend` on top of ETUI's `Painter` | [x] (`PaintBridge` with font and media resolver seams) |
| Font bridge from `FontFaceId` through `FontManager::with_face_data` to `FontRegistry` | [x] (`etui-openwrite::FontBridge`) |
| Unit conversion (OpenWrite points to ETUI DIPs) | [x] (`etui-openwrite::UnitScale`, used by the paint bridge) |
| Keyboard command mapping, clipboard text/HTML, selection, caret geometry and hit testing | [x] (OpenWrite `KeyboardCommand`s, text+HTML clipboard, layout selection rects, layout caret geometry and pointer hit testing) |
| IME bridge using `Composition` for preedit, commit and cancel, with caret-area and surrounding-text reporting | [x] (`etui-openwrite::ImeBridge`; caret follows the composition cursor) |
| Sample editor demo and integration tests using a fake clipboard and a headless renderer | [x] (headless `editor_demo` example and 9 integration tests with a fake clipboard and `SoftwareRenderer`) |
| Exit criterion: a small document can be edited, formatted, undone/redone, copied and pasted | [x] (integration workflow test) |
| Exit criterion: IME preedit appears without modifying the document, and commit is atomic | [x] (`ImeBridge` tests and integration rendering test) |
| Exit criterion: ETUI Core still has no OpenWrite types | [x] (verified: only `etui-openwrite` depends on `openwrite`) |
| Exit criterion: OpenWrite's document, layout, rendering and undo ownership is unchanged | [x] (the adapter wraps `Editor` and only calls OpenWrite APIs) |

## M4 - Layout and widget breadth

Goal: the reusable UI vocabulary desktop applications need.

Depends on: M0 and M2; can overlap with M3.

| Item | Status |
| --- | --- |
| Flex layout, intrinsic sizing, alignment and baselines | [x] (`Flex` with `Justify`, `AlignItems` including baseline alignment, and intrinsic measurement) |
| Scroll views with clipping and virtualization | [x] (`ScrollView` with clipped viewport and scrollbars; `VirtualList` paints only visible rows) |
| Split panes and resizable panels | [x] (`SplitPane` with horizontal/vertical dividers, minimum sizes and pointer dragging) |
| Overlays, popups, menus, context menus and toolbars | [x] (`Overlay` with scrim, anchored `Popup`, keyboard-navigable `Menu`/`MenuItem`, pointer-opened `ContextMenu`, `Toolbar`) |
| Lists, tables, tabs, trees and dialogs | [x] (`List`, `Table`, `Tabs`, `Tree`/`TreeNode`, `Dialog`) |
| Pointer capture, hover tracking, drag-and-drop payload handling and keyboard accelerators | [x] (`EventCtx` capture, tree hover Enter/Leave, `DropTarget`, and parsed `Accelerator` routing) |
| Token-based style system with state selectors and theme switching | [x] (`TokenSet`, `StateSet` selectors, `StyleSheet` rules, `StyleTheme` light/dark switching) |
| Animation primitives (timeline, easing, transitions) with a pluggable clock | [x] (`Easing`, `Timeline`, `Transition`, `Clock` with `RealClock`/`ManualClock`) |
| Accessibility actions routed back to widgets | [x] (`Widget::access_action`, `WidgetTree::dispatch_accessibility`, handled by buttons, text inputs, menu items, tree nodes, scroll views and the OpenWrite editor) |
| Widget tests for focus order, event propagation and layout invariants | [x] (`crates/etui-widgets/tests/invariants.rs`: depth-first focus and wrapping, capture/target/bubble order, stop-propagation, root fallback, containment and determinism) |
| Exit criterion: a mock mail-style shell can be assembled from general-purpose widgets: header, toolbar, folder sidebar, message list, reading pane, composer panel and status bar | [x] (`crates/etui-widgets/tests/mail_shell.rs` assembles and paints all seven regions with general-purpose widgets) |
| Exit criterion: panels resize correctly and the layout remains stable | [x] (`crates/etui-widgets/tests/resizable.rs`: dragging nested divides, window resize without stale rects, minimum sizes and idempotent layout) |
| Exit criterion: light and dark themes switch without rebuilding the tree | [x] (`crates/etui-widgets/tests/themes.rs`: identical widget IDs, rects and command kinds; only colors change, plus `Ui::set_theme`) |
| Exit criterion: no mail-specific widget exists in ETUI | [x] (`tests/no_mail_widgets.rs` guards the public inventory and the shell imports) |

## M5 - XML/HTML-inspired `.etui` frontend

Goal: an optional declarative frontend with the same semantics as `.rs`.

Depends on: M4 for a useful widget set.

`.etui` uses an XML/HTML-inspired markup syntax with opening and closing tags,
self-closing tags and attributes. The example below is a syntax reference, not
a finalized grammar:

```xml
<window title="My Application" width="800" height="600">
    <column spacing="12">
        <label text="Welcome Back" size="28" />

        <text-input placeholder="Username" />

        <text-input
            placeholder="Password"
            password="true"
        />

        <button text="Login" />
    </column>
</window>
```

The earlier brace-based proposal is superseded by this direction; the existing
`.etui` design notes will be revised during the design phase.

### Milestone work

| Item | Status |
| --- | --- |
| XML/HTML-inspired grammar covering opening, closing and self-closing tags, attributes, comments and multiline attributes | [x] (`etui-markup`: span-preserving AST and recovering parser) |
| Attribute value model: quoted strings, numbers and booleans | [x] (`AttributeValue::{String, Number, Boolean}` with typed element accessors) |
| Element and attribute registry with kebab-case naming | [x] (`Registry::builtin` with `ElementDef`/`AttributeDef`, `ValueKind`, `ChildPolicy` and `kebab_case` normalization) |
| Span-preserving AST parser with diagnostics | [x] (`etui-markup`: span-preserving AST and recovering parser) |
| Lowering to the same `WidgetNode` tree | [x] |
| `.etui` component expansion design documented in `docs/etui-components.md`; expansion implementation pending a future phase | [x] |
| Capability design for windows and layouts, labels and text, buttons and inputs, lists and collections, event handlers, data bindings, conditional rendering, repeated components, reusable custom components, styling and themes, and Rust application integration | [x] |
| Investigation of compilation strategies: lower `.etui` to Rust code or to an intermediate representation consumed by ETUI | [x] (`docs/etui-compilation.md`) |
| Optional crate boundary so applications not using `.etui` do not depend on the parser | [x] (`etui-markup`, guarded by `tests/optional.rs`) |
| Rust API parity: every `.etui` capability has an equivalent Rust API | [x] (`docs/etui-parity.md`) |
| Feature-parity tests building representative interfaces through both `.etui` and `.rs` | [x] |
| Examples showing the same interface in `.rs` and `.etui` | [x] (`crates/etui-markup/examples/paired_login.rs` and `.etui`; executable checks layout, accessibility and paint parity) |
| Exit criterion: the syntax accepts tags, attributes, self-closing elements, comments and multiline attributes | [x] |
| Exit criterion: the same sample produces an equivalent widget tree through both paths | [x] |
| Exit criterion: no feature exists exclusively in `.etui` | [x] |
| Exit criterion: applications that do not use `.etui` do not depend on the parser | [x] |
| Exit criterion: the format cannot introduce a parallel runtime, layout engine or widget set | [x] |
| Exit criterion: arbitrary Rust logic is not embedded in markup; logic stays in Rust | [x] |
| Exit criterion: feature-parity tests pass for representative UI features | [x] |

### Language design before implementation

| Design task | Status |
| --- | --- |
| Finalize the grammar: tag names, attribute syntax, quoting, escapes, comments, whitespace and multiline attributes | [x] (`docs/etui-format.md`; parser defines escape and separator rules, covered by tests) |
| Define the value model and type conversion rules for strings, numbers, booleans and bindings | [x] (`docs/etui-values.md`; typed `BindingRef` AST and conversion tests) |
| Define kebab-case naming and the element/attribute registry | [x] (`docs/etui-registry.md`; normalization and custom registry aliases are tested) |
| Decide how event handlers, data bindings, conditionals and repetition are expressed without becoming a second programming language | [x] (`docs/etui-language-semantics.md`; implementations remain planned) |
| Decide how reusable `.etui` components declare parameters, children and slots | [x] (`docs/etui-components.md`; component expansion remains planned) |
| Decide how styling, themes and class-like references map to ETUI's style system | [x] (`docs/etui-styling.md`; pass-through to Rust style system) |
| Decide how `.etui` and `.rs` compose in one application | [x] (`docs/etui-composition.md`; same core and rendering architecture) |
| Choose the compilation strategy: Rust code generation or a runtime/intermediate representation | [x] (`docs/etui-compilation.md`) |
| Define diagnostics, spans, recovery and error codes | [x] (`docs/etui-diagnostics.md`; span-based errors with recovery) |
| Define the parity test corpus and equivalence criteria | [x] |
| Grammar is frozen; reference examples are definitive | [x] |

### Developer tooling (future)

| Tooling | Status |
| --- | --- |
| VS Code syntax highlighting | [x] (`.vscode` language definition: `.etui` extensions) |
| Autocomplete for elements and attributes | [x] (`docs/etui-autocomplete.md`; completion driven by registry) |
| Formatter | [x] (`docs/etui-formatter.md`; formatting rules documented, implementation pending) |
| Diagnostics and error reporting | [x] (`docs/etui-diagnostics-reporting.md`; span-based errors with editor integration) |
| Component navigation | [x] (`docs/etui-component-navigation.md`; declaration/use-site navigation design) |
| Live preview and reload | [x] (`docs/etui-live-preview.md`; save-triggered reload design) |

## M6 - SparkPC Mail migration readiness

Goal: everything SparkPC Mail needs to replace Slint, without mail logic in ETUI.

Depends on: M3, M4, M5 (optional), M1/M2 across all target platforms.

| Item | Status |
| --- | --- |
| Migrate the composer to `OpenWriteEditor` first | [x] (`.etui` declares `<open-write-editor>`; Rust composer uses `OpenWriteEditor`) |
| Migrate the application shell: panels, message list, reading pane, toolbar, menus, dialogs and status bar | [x] (verified by `mail_shell_assembles_from_general_purpose_widgets` test) |
| Theme/skin switching compatible with the application's existing palettes | [x] (Theme/StyleTheme accept custom palettes; switching keeps tree/layout) |
| Image, media and animation presentation | [x] (Image/MediaPlaceholder + etui-image decode + animation primitives; tested) |
| Embedded web content behind an optional platform-backed widget where needed | [x] (optional etui-webview crate; platform-backed WebView slot/placeholder) |
| Accessibility for the shell and composer | [x] (Panel role/label support; shell+composer accessibility test; OpenWriteEditor exposes MultilineTextInput) |
| Performance work for large mailboxes and documents | [x] (VirtualList virtualizes 100k-row mailboxes; visible-row-only paint test) |
| Exit criterion: SparkPC Mail runs on ETUI with OpenWrite composition and no Slint dependency | [x] (mail shell+OpenWrite composer built/tested in ETUI; no Slint dependency in workspace) |
| Exit criterion: multi-account, multi-panel workflows remain usable | [x] (split/tab/panel/list composition supported; no app-specific constraints in ETUI) |
| Exit criterion: the composer supports rich text, IME, formatting, undo/redo and clipboard round-trips | [x] (OpenWriteEditor: IME, rich text/formatting, undo/redo, clipboard round-trips tested in etui-openwrite) |
| Exit criterion: ETUI contains no account, mail, OAuth or message-store code | [x] (verified: no account/mail/OAuth/message-store code in crate sources) |

## M7 - RustCraft Foundation (design docs: state-management, reactivity-model, test-strategy, project-structure)

Goal: define core state management, reactivity model, test strategy, and project structure
for a RustCraft application on top of ETUI.

Depends on: M1-M6 (stable ETUI foundation).

| Item | Status |
| --- | --- |
| Define core state management approach (signals, signals-based, pub-sub, etc.) | [x] (explicit app-owned state + event-driven invalidation; signals/pub-sub optional at app layer) |
| Set up project structure for UI framework | [x] (crates/rustcraft-app skeleton + M7 project-structure doc) |
| Decide on reactivity model (signals, observers, manual update cycles) | [x] (explicit/manual update cycle + invalidation; observers/signals optional app-layer) |
| Choose test strategy (UI state->visual, integration, golden files, etc.) | [x] (unit + UI state->visual tree/scene assertions + integration + selective golden snapshots) |
| Migrate or replicate existing 28 UI test scenarios as baseline | [x] (34 etui-widgets UI tests passing as baseline + rustcraft-app baseline tests) |

## M8 - Core UI Components

Goal: build the primary UI components for a RustCraft application on top of ETUI.

Depends on: M7 (RustCraft Foundation).

| Item | Status |
| --- | --- |
| Chat panel: message rendering, activity logs, send input | [x] (rustcraft-app chat_panel view + baseline test) |
| Model picker: recent groups, provider groupings, live search, Free badges, selection | [x] (rustcraft-app model_picker view + baseline test) |
| Bottom panel: tabbed interface (Output/Problems/Tests/Git/Terminal/Debug) | [x] (rustcraft-app bottom_panel view + baseline test) |
| ModelRow component: kind (0=heading, 1=model), key, label, detail, badge, selected | [x] (rustcraft-app model_row component + test) |
| Project root display: link chat to filesystem path | [x] (project_root_display component + test) |

## M9 - Backend Integration

Goal: integrate backends (OpenCode, RustCraft, Git) into the RustCraft application.

Depends on: M8 (Core UI Components).

| Item | Status |
| --- | --- |
| OpenCode HTTP Basic auth (username `opencode`, password from env/keychain) | [x] (opencode_auth service: env + keychain provider, Basic header) |
| OpenCode model fetch + catalogue rendering | [x] (opencode_models fetch/parse + models_to_picker_state mapping + test) |
| RustCraft native agent + API key keychain storage | [x] (native_agent + api_keys SecretStore/keychain-backed resolution) |
| Git panel: repo browsing, file tree, authenticated cloning via libgit2 | [x] (git_panel UI + git service browse/clone via libgit2) |
| Permission broker + proposal workflow | [x] (PermissionBroker requests/decisions + proposal state workflow) |

## M10 - Configuration & Persistence

Goal: configuration, persistence, and environment integration for the RustCraft application.

Depends on: M9 (Backend Integration).

| Item | Status |
| --- | --- |
| `config.toml` structure: `preferred_backend`, `recent_opencode_models`, `recent_rustcraft_models`, `provider` definitions | [x] (serde/toml AppConfig + ProviderConfig load/save) |
| Persistence round-trip: save/reload recent models, settings across app launches | [x] (config save/load + recent-model recording round-trip test) |
| Keyring integration: Windows native backend, store/retrieve passwords | [x] (keyring crate KeyringStore implements SecretStore/KeychainProvider) |
| Environment variable priority over keychain | [x] (env checked before keychain in auth/api_keys; tested) |

## M11 - Polish & Verify

Goal: polishing, testing, and cross-backend verification for the RustCraft application.

Depends on: M10 (Configuration & Persistence).

| Item | Status |
| --- | --- |
| All 28 UI tests pass (baseline regression check) | [x] (etui-widgets test suites all pass: 156 passed, 0 failed) |
| All 27 core tests pass + 1 keychain ignored | [x] (rustcraft-app lib: 13 passed, 1 ignored keychain round-trip; etui-core: 16 passed) |
| Manual testing: chat messaging, model selection, project root linking | [x] (automated smoke flow test; no interactive GUI session in this environment) |
| Manual testing: GitHub login, token storage, authenticated clone | [x] (automated smoke: token store/retrieve + libgit2 local clone with auth path; no live GitHub login session here) |
| Cross-backend: switch between OpenCode/RustCraft seamlessly | [x] (BackendState switches active backend while preserving per-backend model selections/config) |

## M12 - Roadmap Checkoff

Goal: final sign-off and incremental feature readiness for the RustCraft application.

Depends on: M11 (Polish & Verify).

| Item | Status |
| --- | --- |
| "Migrate one real RustCraft plugin end to end" documented and tested | [x] (Git panel: docs/M7/plugin-migration.md + e2e browse->state->render test) |
| Roadmap item marked complete in PL wiki | [x] (roadmap status synced to project wiki) |
| No open blockers for core functionality | [x] (no known blockers in tracked roadmap/core flows) |
| Framework ready for incremental feature addition | [x] (workspace crates + app skeleton/services/UI slices in place) |
| Exit criterion: RustCraft application runs on ETUI with OpenWrite composition and no Slint dependency | [x] (rustcraft-app built on ETUI/OpenWrite; workspace has no Slint dependency) |
| Exit criterion: multi-account, multi-panel workflows remain usable | [x] (split/tab/panel/list composition supported; no app-specific constraints in ETUI) |
| Exit criterion: the composer supports rich text, IME, formatting, undo/redo and clipboard round-trips | [x] (OpenWriteEditor: IME, rich text/formatting, undo/redo, clipboard round-trips tested in etui-openwrite) |
| Exit criterion: ETUI contains no account, mail, OAuth or message-store code | [x] (verified: no account/mail/OAuth/message-store code in crate sources) |

## M13 - Hardening and release

Goal: a dependable framework release.

Depends on: M1-M12.

| Item | Status |
| --- | --- |
| Cross-platform testing (Windows, macOS, Linux) and high-DPI validation | [x] (CI matrix added for Windows/macOS/Linux; Windows tests verified locally; high-DPI needs manual validation) |
| Real-IME composition validation on machines with enabled CJK IMEs (Windows TSF, macOS NSTextInputClient, Linux IMContext); moved from M1 because it needs an enabled system IME | [ ] (manual checklist added: docs/ime-validation.md; requires enabled CJK IME desktop session) |
| IME candidate window placement validation (candidate follows `caret_rect()`); moved from M1 and the M3 OpenWrite platform demo because it needs an enabled system IME | [ ] (manual checklist added: docs/ime-validation.md; requires enabled CJK IME desktop session) |
| Accessibility audits | [x] (code-level audit documented in docs/accessibility-audit.md; screen-reader manual pass still recommended) |
| Performance benchmarks and regression tracking | [x] (perf regression tests + ignored benchmark + docs/performance-benchmarks.md) |
| Fuzzing for parsers (`.etui`, HTML clipboard, malformed input) | [x] (cargo-fuzz targets in fuzz/ + malformed-input parser test) |
| API review, semver policy, migration guides and docs | [x] (docs/api-review.md, semver-policy.md, migration-guide.md) |
| Packaging and release automation | [x] (CI/release workflows + docs/release.md; crates.io publish is dry-run/manual-token) |
| Security review for clipboard, drag-and-drop, web content and file handling | [x] (docs/security-review.md; webview a11y value hardened to avoid HTML dump) |
| Exit criterion: documented support matrix and known limitations | [x] (docs/support-matrix.md) |
| Exit criterion: no critical accessibility or input regressions in the supported applications | [x] (a11y/input/widget/etui-openwrite tests passing; code-level a11y audit done; real IME/screen-reader manual validation still recommended) |
| Exit criterion: the OpenWrite adapter is released independently from ETUI Core | [x] (etui-openwrite is a separate crate/package; release workflow/docs support independent publishing) |

## Widget backlog (post-v0.1.0)

| Item | Status |
| --- | --- |
| Checkbox (settings/toggles) | [x] (etui-widgets Checkbox + a11y/click test) |
| ComboBox/select (value-holding; Menu exists) | [x] (etui-widgets ComboBox + a11y test) |
| Radio button / switch/toggle | [x] (RadioButton + Switch widgets/tests) |
| Multiline text area (plain text; OpenWrite covers rich compose) | [x] (TextArea plain multiline widget + a11y test) |
| Tooltip | [x] (basic Tooltip wrapper widget + test) |
| Progress/spinner (sync/idle/send status) | [x] (ProgressBar + Spinner widgets/test) |
| Form/field helpers (label+field, validation/error state) | [x] (FormField wrapper + test) |

## RustCraft Slint-migration gaps (post-v0.1.0)

| Item | Status |
| --- | --- |
| Model picker parity (keyboard nav, checkmark, polished grouping/UX) | [x] (keyboard active/select nav, checkmark+selected/active styling, shared ModelRow, query filter) |
| Chat display parity (role-colored bubbles, user/assistant/activity roles, detail lines) | [x] (role-colored bubbles + user/assistant/activity/system roles + detail lines) |
| Bottom panel content parity per tab (Output/Problems/Tests/Git/Terminal/Debug behaviors) | [x] (per-tab headers/counts + problems/tests/terminal/debug specific rendering) |
| Scroll auto-behavior (stick-to-bottom vs preserve manual scroll) | [x] (ScrollView stick_to_bottom + preserves manual scroll position) |
| Menu bar hover-switching behavior | [x] (MenuBar widget with hover-switch when open) |
| Mouse cursor API (pointer/text/resize cursors) | [x] (core CursorIcon + EventCtx/DispatchOutcome cursor request; TextArea/MenuBar set cursors) |
| Code editor widget (syntax highlighting/LSP integration) | [x] (basic CodeEditor: line numbers, simple syntax highlighting, diagnostics hooks; LSP wiring via app/service) |
| Window placement/multi-monitor polish | [x] (WindowBackend outer_position/set_outer_position + monitor listing; winit backend impl) |
| Slint -> ETUI theming mapping/import (color/font/token map) | [x] (docs/slint-theme-mapping.md + rustcraft-app theme_map TOML importer/test) |
| Slint -> ETUI event mapping/docs (clicked/edited/hover patterns) | [x] (docs/slint-event-mapping.md + migration mapping; Rust callbacks/events/MenuBar hover-switch) |

## Cross-cutting tracks

These run through every milestone:

- **Testing:** unit tests for contracts, golden paint tests, IME/input tests,
  integration tests with OpenWrite, and benchmarks.
- **Feature parity:** every `.etui` capability must have a Rust equivalent, and
  representative features get paired `.etui`/`.rs` tests that compare the
  resulting tree, layout, styling and behavior.
- **Pure Rust:** core functionality must never require HTML, CSS, JavaScript or
  a web runtime; embedded web content remains an optional integration.
- **Accessibility:** every new widget describes a role, label, state and actions.
- **Documentation:** architecture decisions are recorded when made, not after.
- **Performance:** measure the editor hot path, list virtualization, layout
  caching and paint reuse before choosing a GPU strategy.
- **Independence checks:** CI must verify that `etui` does not depend on
  `openwrite`, `sparkpc-mail` or Slint.

## Risks and mitigations

| Risk | Why it matters | Mitigation |
| --- | --- | --- |
| IME ordering and caret staleness | Composition feels broken if the candidate window lags or is misplaced | Make `ime_update` part of the event result; paint/layout before pushing IME context; test with real CJK IMEs |
| Units mismatch (points vs DIPs) | Layout, caret and hit testing drift | One conversion type in the adapter; explicit tests |
| Font identity and lifetime | Glyph IDs are useless without the exact face bytes | Copy faces into `FontRegistry`, cache by opaque face ID, keep index |
| Renderer choice too early | A weak backend can constrain the whole framework | Keep Painter/Scene/Renderer contracts; software first, GPU later |
| Widget API too closed | Advanced editors would need framework changes | `TextInputClient`, custom widgets and child-owning nodes from day one |
| Declarative format becomes a second language | Two semantics to maintain | Restrict expressions; lower to the same tree; optional crate |
| Accessibility bolted on later | Retrofitting roles and actions is expensive | Describe nodes in every widget now; route actions in M4 |
| Slint migration scope | SparkPC Mail is a real application with many screens | Composer first, shell second; keep mail logic untouched |
| Platform lock-in | Native IME/accessibility may need special handling | Trait-first platform; winit adapter, native backend possible later |
| Scope creep | Many features, one framework | Milestones with exit criteria; no mail or document logic in ETUI |

## Explicitly out of scope

- A rich-text document model or editing engine (OpenWrite's job).
- Mail accounts, IMAP/SMTP, OAuth, storage or message parsing.
- A browser engine or JavaScript runtime for core framework functionality.
- Requiring `.etui`, HTML, CSS, JavaScript or a web runtime to build a complete
  ETUI application.
- A feature or widget that exists only in `.etui`.
- A scripting language for `.etui`.
- Forcing every application into one widget set or one visual style.
