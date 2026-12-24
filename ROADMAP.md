# RustUI Roadmap

The roadmap is ordered by architectural risk, not by feature count. Each
milestone is a vertical slice that leaves the workspace compiling and tested.

## Foundational principle: Complete Rust Development and Feature Parity

RustUI must support building complete applications entirely in Rust without
requiring `.rui`, external markup, HTML, JavaScript or another UI language. The
`.rui` declarative markup format is an optional convenience layer, not a
requirement.

| Requirement | Status |
| --- | --- |
| Every built-in widget available through `.rui` is also constructible and configurable through Rust APIs | [ ] Planned |
| Every layout capability is accessible through Rust | [ ] Planned |
| Every styling and theming capability is accessible through Rust | [ ] Planned |
| Every event, interaction and data-binding capability has a Rust equivalent | [ ] Planned |
| Custom widgets, controls, layouts, rendering and animations can be implemented entirely in Rust | [ ] Planned |
| Applications can combine `.rui` and `.rs` freely | [ ] Planned |
| No feature exists exclusively in `.rui` | [ ] Planned |
| Both approaches use the same RustUI Core and rendering architecture | [ ] Planned |

### Pure Rust requirement

The framework implementation and public application-development APIs are
written in Rust. Platform-specific functionality uses Rust bindings or Rust
implementations that interact with native operating-system APIs.

Core framework functionality must not require HTML, CSS, JavaScript or a web
runtime. Embedded web content may be offered as an optional integration, but it
must never be required to build a complete RustUI application.

### Testing requirement

Feature-parity testing is part of the roadmap. For representative UI features,
developers must be able to construct equivalent interfaces through both `.rui`
and `.rs`, and the resulting widget tree, layout, styling, event behavior and
accessibility must be verified as equivalent. A `.rui` capability is not
complete unless its Rust equivalent exists and is covered by a parity test.

## Milestone overview

| Milestone | Focus | Status | Depends on |
| --- | --- | --- | --- |
| M0 | Foundation and architecture | [x] Finished | - |
| M1 | Native window and input backend | [x] Finished | M0 |
| M2 | Rendering and production text | [x] Finished | M1 for windows; mostly headless-capable |
| M3 | OpenWrite vertical slice | [x] Finished | M1, minimum of M2 |
| M4 | Layout and widget breadth | [x] Finished | M0, M2; can overlap M3 |
| M5 | XML/HTML-inspired `.rui` frontend | [x] Finished | M4 |
| M6 | SparkPC Mail migration readiness | [ ] Planned | M3, M4, optional M5, M1/M2 |
| M7 | Hardening and release | [ ] Planned | M1-M6 |

## M0 - Foundation and architecture

Goal: establish the architecture and a compiling, tested foundation.

Depends on: nothing.

| Item | Status |
| --- | --- |
| Workspace and crate boundaries (`rustui-core`, `rustui-render`, `rustui-widgets`, `rustui-platform`, `rustui`) | [x] Finished |
| Core vocabulary: geometry, colors, IDs, events, keyboard, IME, `TextInputClient`, clipboard and accessibility data | [x] Finished |
| Render contracts: `Painter`, `Scene`, `PaintCommand`, `GlyphRun`, `TextSystem`, `FontRegistry`, `Renderer` | [x] Finished |
| Widget tree with measure/layout passes, capture/target/bubble routing, focus, Tab navigation and accessibility serialization | [x] Finished |
| Foundational widgets: `Column`, `Row`, `Stack`, `Panel`, `Label`, `Button`, `TextInput` | [x] Finished |
| Platform contracts for windows, events, clipboard and accessibility | [x] Finished |
| Headless example and unit tests | [x] Finished |
| `ARCHITECTURE.md`, this roadmap, OpenWrite integration design and `.rui` format design | [x] Finished |
| Exit criterion: `cargo test --workspace` passes | [x] Finished |
| Exit criterion: the headless example paints a scene | [x] Finished |

## M1 - Native window and input backend

Goal: a real desktop window on Windows first, then macOS and Linux.

Depends on: M0.

| Item | Status |
| --- | --- |
| `rustui-backend-winit` crate implementing `Platform` and `WindowBackend` | [x] Finished |
| Event loop, window lifecycle, logical/physical sizing and DPI changes | [x] Finished |
| Pointer, wheel, keyboard and text events | [x] Finished |
| IME enable/disable, preedit and commit mapping; cursor-area updates | [x] Finished |
| Surrounding-text updates on Windows | [x] Finished |
| Clipboard through `arboard` or an equivalent backend | [x] Finished |
| Cursor icons and window close behavior | [x] Finished |
| First accessibility adapter (AccessKit) | [x] Finished |
| Example that opens a window and hosts the existing `TextInput` | [x] Finished |
| Exit criterion: typing, selection and clipboard shortcuts work in a real window on Windows | [x] Finished |
| Exit criterion: IME plumbing works in a real window on Windows (context, caret, surrounding text, focus) | [x] Finished |
| CJK IME composition implementation (TSF composition sink, text-store writes, legacy winit fallback, preedit/commit/cancel semantics) | [x] Finished |
| Exit criterion: resizing and scale-factor changes do not break hit testing | [x] Finished (unit tests at 1.0-2.0x plus a real-window resize round-trip in `scripts/winit_resize_rounds.ps1`) |
| Exit criterion: no `winit` type appears in RustUI's public widget or core API | [x] Finished |

## M2 - Rendering and production text

Goal: draw the recorded scene into a real surface, with correct glyph output.

Depends on: M1 for a window; most work can proceed headlessly.

| Item | Status |
| --- | --- |
| `rustui-render-software` (or an equivalent software backend) rasterizing rectangles, paths, clips and glyph runs | [x] Finished |
| Production `TextSystem` for built-in widgets: font discovery, shaping, fallback, line breaking and metrics | [x] Finished (`rustui-text`) |
| Font registry integration: register faces once, stable `FontId`s, face index support for collections | [x] Finished (`rustui-text` registers lazily into `FontRegistry`) |
| Image decoding and `ImageId` registration; media placeholders | [x] Finished (`rustui-image`: PNG/JPEG/GIF/WebP, `ImageRegistry`, placeholder painting and widgets) |
| Layer and clip support in the renderer | [x] Finished (`SoftwareRenderer` clip and layer stacks, opacity and affine layer transforms) |
| Golden-image and command-level tests | [x] Finished (text-encoded goldens in `rustui-render-software`; widget command-sequence tests in `rustui-widgets`) |
| Basic damage tracking so caret blink does not repaint the whole window | [x] Finished (`DamageRegion`, per-dispatch damage, caret blink, partial `render_damaged`) |
| Exit criterion: a scene containing panels, labels, buttons and a text field renders correctly at 1x and 2x scale | [x] Finished (`scene_scale` integration test with 1x/2x goldens and scale-invariance checks) |
| Exit criterion: software backend can rasterize rectangles, paths, clips and glyph runs (unit-tested at 1.0-2.0x scale) | [x] Finished |
| Exit criterion: fonts from an external engine can be registered and drawn by glyph ID | [x] Finished (`FontRegistry` bytes rasterized as real outlines by glyph ID) |
| Exit criterion: software output is deterministic enough for golden tests | [x] Finished (golden files for shapes, clips, layers, text, images and scaled output) |

## M3 - OpenWrite vertical slice

Goal: prove the integration contract early, before the widget set grows.

Depends on: M1 and a minimum of M2 (glyph drawing). This is the highest-risk integration and should be validated before building many widgets.

| Item | Status |
| --- | --- |
| Separate `rustui-openwrite` adapter crate depending on `rustui` and `openwrite`; no OpenWrite dependency in RustUI crates | [x] Finished (`rustui-openwrite`; only that crate depends on `openwrite`) |
| `OpenWriteEditor` implementing `Widget` and `TextInputClient` | [x] Finished (`rustui-openwrite::OpenWriteEditor`) |
| Paint bridge implementing OpenWrite's `RenderBackend` on top of RustUI's `Painter` | [x] Finished (`PaintBridge` with font and media resolver seams) |
| Font bridge from `FontFaceId` through `FontManager::with_face_data` to `FontRegistry` | [x] Finished (`rustui-openwrite::FontBridge`) |
| Unit conversion (OpenWrite points to RustUI DIPs) | [x] Finished (`rustui-openwrite::UnitScale`, used by the paint bridge) |
| Keyboard command mapping, clipboard text/HTML, selection, caret geometry and hit testing | [x] Finished (OpenWrite `KeyboardCommand`s, text+HTML clipboard, layout selection rects, layout caret geometry and pointer hit testing) |
| IME bridge using `Composition` for preedit, commit and cancel, with caret-area and surrounding-text reporting | [x] Finished (`rustui-openwrite::ImeBridge`; caret follows the composition cursor) |
| Sample editor demo and integration tests using a fake clipboard and a headless renderer | [x] Finished (headless `editor_demo` example and 9 integration tests with a fake clipboard and `SoftwareRenderer`) |
| Exit criterion: a small document can be edited, formatted, undone/redone, copied and pasted | [x] Finished (integration workflow test) |
| Exit criterion: IME preedit appears without modifying the document, and commit is atomic | [x] Finished (`ImeBridge` tests and integration rendering test) |
| Exit criterion: RustUI Core still has no OpenWrite types | [x] Finished (verified: only `rustui-openwrite` depends on `openwrite`) |
| Exit criterion: OpenWrite's document, layout, rendering and undo ownership is unchanged | [x] Finished (the adapter wraps `Editor` and only calls OpenWrite APIs) |

## M4 - Layout and widget breadth

Goal: the reusable UI vocabulary desktop applications need.

Depends on: M0 and M2; can overlap with M3.

| Item | Status |
| --- | --- |
| Flex layout, intrinsic sizing, alignment and baselines | [x] Finished (`Flex` with `Justify`, `AlignItems` including baseline alignment, and intrinsic measurement) |
| Scroll views with clipping and virtualization | [x] Finished (`ScrollView` with clipped viewport and scrollbars; `VirtualList` paints only visible rows) |
| Split panes and resizable panels | [x] Finished (`SplitPane` with horizontal/vertical dividers, minimum sizes and pointer dragging) |
| Overlays, popups, menus, context menus and toolbars | [x] Finished (`Overlay` with scrim, anchored `Popup`, keyboard-navigable `Menu`/`MenuItem`, pointer-opened `ContextMenu`, `Toolbar`) |
| Lists, tables, tabs, trees and dialogs | [x] Finished (`List`, `Table`, `Tabs`, `Tree`/`TreeNode`, `Dialog`) |
| Pointer capture, hover tracking, drag-and-drop payload handling and keyboard accelerators | [x] Finished (`EventCtx` capture, tree hover Enter/Leave, `DropTarget`, and parsed `Accelerator` routing) |
| Token-based style system with state selectors and theme switching | [x] Finished (`TokenSet`, `StateSet` selectors, `StyleSheet` rules, `StyleTheme` light/dark switching) |
| Animation primitives (timeline, easing, transitions) with a pluggable clock | [x] Finished (`Easing`, `Timeline`, `Transition`, `Clock` with `RealClock`/`ManualClock`) |
| Accessibility actions routed back to widgets | [x] Finished (`Widget::access_action`, `WidgetTree::dispatch_accessibility`, handled by buttons, text inputs, menu items, tree nodes, scroll views and the OpenWrite editor) |
| Widget tests for focus order, event propagation and layout invariants | [x] Finished (`crates/rustui-widgets/tests/invariants.rs`: depth-first focus and wrapping, capture/target/bubble order, stop-propagation, root fallback, containment and determinism) |
| Exit criterion: a mock mail-style shell can be assembled from general-purpose widgets: header, toolbar, folder sidebar, message list, reading pane, composer panel and status bar | [x] Finished (`crates/rustui-widgets/tests/mail_shell.rs` assembles and paints all seven regions with general-purpose widgets) |
| Exit criterion: panels resize correctly and the layout remains stable | [x] Finished (`crates/rustui-widgets/tests/resizable.rs`: dragging nested divides, window resize without stale rects, minimum sizes and idempotent layout) |
| Exit criterion: light and dark themes switch without rebuilding the tree | [x] Finished (`crates/rustui-widgets/tests/themes.rs`: identical widget IDs, rects and command kinds; only colors change, plus `Ui::set_theme`) |
| Exit criterion: no mail-specific widget exists in RustUI | [x] Finished (`tests/no_mail_widgets.rs` guards the public inventory and the shell imports) |

## M5 - XML/HTML-inspired `.rui` frontend

Goal: an optional declarative frontend with the same semantics as `.rs`.

Depends on: M4 for a useful widget set.

`.rui` uses an XML/HTML-inspired markup syntax with opening and closing tags,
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
`.rui` design notes will be revised during the design phase.

### Milestone work

| Item | Status |
| --- | --- |
| XML/HTML-inspired grammar covering opening, closing and self-closing tags, attributes, comments and multiline attributes | [x] Finished (`rustui-rui`: span-preserving AST and recovering parser) |
| Attribute value model: quoted strings, numbers and booleans | [x] Finished (`AttributeValue::{String, Number, Boolean}` with typed element accessors) |
| Element and attribute registry with kebab-case naming | [x] Finished (`Registry::builtin` with `ElementDef`/`AttributeDef`, `ValueKind`, `ChildPolicy` and `kebab_case` normalization) |
| Span-preserving AST parser with diagnostics | [x] Finished (`rustui-rui`: span-preserving AST and recovering parser) |
| Lowering to the same `WidgetNode` tree | [ ] Planned |
| Capability design for windows and layouts, labels and text, buttons and inputs, lists and collections, event handlers, data bindings, conditional rendering, repeated components, reusable custom components, styling and themes, and Rust application integration | [ ] Planned |
| Investigation of compilation strategies: lower `.rui` to Rust code or to an intermediate representation consumed by RustUI | [ ] Planned |
| Optional crate boundary so applications not using `.rui` do not depend on the parser | [ ] Planned |
| Rust API parity: every `.rui` capability has an equivalent Rust API | [ ] Planned |
| Feature-parity tests building representative interfaces through both `.rui` and `.rs` | [ ] Planned |
| Examples showing the same interface in `.rs` and `.rui` | [ ] Planned |
| Exit criterion: the syntax accepts tags, attributes, self-closing elements, comments and multiline attributes | [ ] Planned |
| Exit criterion: the same sample produces an equivalent widget tree through both paths | [ ] Planned |
| Exit criterion: no feature exists exclusively in `.rui` | [ ] Planned |
| Exit criterion: applications that do not use `.rui` do not depend on the parser | [ ] Planned |
| Exit criterion: the format cannot introduce a parallel runtime, layout engine or widget set | [ ] Planned |
| Exit criterion: arbitrary Rust logic is not embedded in markup; logic stays in Rust | [ ] Planned |
| Exit criterion: feature-parity tests pass for representative UI features | [ ] Planned |

### Language design before implementation

| Design task | Status |
| --- | --- |
| Finalize the grammar: tag names, attribute syntax, quoting, escapes, comments, whitespace and multiline attributes | [ ] Planned |
| Define the value model and type conversion rules for strings, numbers, booleans and bindings | [ ] Planned |
| Define kebab-case naming and the element/attribute registry | [ ] Planned |
| Decide how event handlers, data bindings, conditionals and repetition are expressed without becoming a second programming language | [ ] Planned |
| Decide how reusable `.rui` components declare parameters, children and slots | [ ] Planned |
| Decide how styling, themes and class-like references map to RustUI's style system | [ ] Planned |
| Decide how `.rui` and `.rs` compose in one application | [ ] Planned |
| Choose the compilation strategy: Rust code generation or a runtime/intermediate representation | [ ] Planned |
| Define diagnostics, spans, recovery and error codes | [ ] Planned |
| Define the parity test corpus and equivalence criteria | [ ] Planned |
| Treat the reference example as illustrative until the grammar is frozen | [ ] Planned |

### Developer tooling (future)

| Tooling | Status |
| --- | --- |
| VS Code syntax highlighting | [ ] Planned |
| Autocomplete for elements and attributes | [ ] Planned |
| Formatter | [ ] Planned |
| Diagnostics and error reporting | [ ] Planned |
| Component navigation | [ ] Planned |
| Live preview and reload | [ ] Planned |

## M6 - SparkPC Mail migration readiness

Goal: everything SparkPC Mail needs to replace Slint, without mail logic in RustUI.

Depends on: M3, M4, M5 (optional), M1/M2 across all target platforms.

| Item | Status |
| --- | --- |
| Migrate the composer to `OpenWriteEditor` first | [ ] Planned |
| Migrate the application shell: panels, message list, reading pane, toolbar, menus, dialogs and status bar | [ ] Planned |
| Theme/skin switching compatible with the application's existing palettes | [ ] Planned |
| Image, media and animation presentation | [ ] Planned |
| Embedded web content behind an optional platform-backed widget where needed | [ ] Planned |
| Accessibility for the shell and composer | [ ] Planned |
| Performance work for large mailboxes and documents | [ ] Planned |
| Exit criterion: SparkPC Mail runs on RustUI with OpenWrite composition and no Slint dependency | [ ] Planned |
| Exit criterion: multi-account, multi-panel workflows remain usable | [ ] Planned |
| Exit criterion: the composer supports rich text, IME, formatting, undo/redo and clipboard round-trips | [ ] Planned |
| Exit criterion: RustUI contains no account, mail, OAuth or message-store code | [ ] Planned |

## M7 - RustCraft Foundation

Goal: define core state management, reactivity model, test strategy, and project structure
for a RustCraft application on top of RustUI.

Depends on: M1-M6 (stable RustUI foundation).

| Item | Status |
| --- | --- |
| Define core state management approach (signals, signals-based, pub-sub, etc.) | [ ] Planned |
| Set up project structure for UI framework | [ ] Planned |
| Decide on reactivity model (signals, observers, manual update cycles) | [ ] Planned |
| Choose test strategy (UI state→visual, integration, golden files, etc.) | [ ] Planned |
| Migrate or replicate existing 28 UI test scenarios as baseline | [ ] Planned |

## M8 - Core UI Components

Goal: build the primary UI components for a RustCraft application on top of RustUI.

Depends on: M7 (RustCraft Foundation).

| Item | Status |
| --- | --- |
| Chat panel: message rendering, activity logs, send input | [ ] Planned |
| Model picker: recent groups, provider groupings, live search, Free badges, selection | [ ] Planned |
| Bottom panel: tabbed interface (Output/Problems/Tests/Git/Terminal/Debug) | [ ] Planned |
| ModelRow component: kind (0=heading, 1=model), key, label, detail, badge, selected | [ ] Planned |
| Project root display: link chat to filesystem path | [ ] Planned |

## M9 - Backend Integration

Goal: integrate backends (OpenCode, RustCraft, Git) into the RustCraft application.

Depends on: M8 (Core UI Components).

| Item | Status |
| --- | --- |
| OpenCode HTTP Basic auth (username `opencode`, password from env/keychain) | [ ] Planned |
| OpenCode model fetch + catalogue rendering | [ ] Planned |
| RustCraft native agent + API key keychain storage | [ ] Planned |
| Git panel: repo browsing, file tree, authenticated cloning via libgit2 | [ ] Planned |
| Permission broker + proposal workflow | [ ] Planned |

## M10 - Configuration & Persistence

Goal: configuration, persistence, and environment integration for the RustCraft application.

Depends on: M9 (Backend Integration).

| Item | Status |
| --- | --- |
| `config.toml` structure: `preferred_backend`, `recent_opencode_models`, `recent_rustcraft_models`, `provider` definitions | [ ] Planned |
| Persistence round-trip: save/reload recent models, settings across app launches | [ ] Planned |
| Keyring integration: Windows native backend, store/retrieve passwords | [ ] Planned |
| Environment variable priority over keychain | [ ] Planned |

## M11 - Polish & Verify

Goal: polishing, testing, and cross-backend verification for the RustCraft application.

Depends on: M10 (Configuration & Persistence).

| Item | Status |
| --- | --- |
| All 28 UI tests pass (baseline regression check) | [ ] Planned |
| All 27 core tests pass + 1 keychain ignored | [ ] Planned |
| Manual testing: chat messaging, model selection, project root linking | [ ] Planned |
| Manual testing: GitHub login, token storage, authenticated clone | [ ] Planned |
| Cross-backend: switch between OpenCode/RustCraft seamlessly | [ ] Planned |

## M12 - Roadmap Checkoff

Goal: final sign-off and incremental feature readiness for the RustCraft application.

Depends on: M11 (Polish & Verify).

| Item | Status |
| --- | --- |
| "Migrate one real RustCraft plugin end to end" documented and tested | [ ] Planned |
| Roadmap item marked complete in PL wiki | [ ] Planned |
| No open blockers for core functionality | [ ] Planned |
| Framework ready for incremental feature addition | [ ] Planned |
| Exit criterion: RustCraft application runs on RustUI with OpenWrite composition and no Slint dependency | [ ] Planned |
| Exit criterion: multi-account, multi-panel workflows remain usable | [ ] Planned |
| Exit criterion: the composer supports rich text, IME, formatting, undo/redo and clipboard round-trips | [ ] Planned |
| Exit criterion: RustUI contains no account, mail, OAuth or message-store code | [ ] Planned |

## M13 - Hardening and release

Goal: a dependable framework release.

Depends on: M1-M12.

| Item | Status |
| --- | --- |
| Cross-platform testing (Windows, macOS, Linux) and high-DPI validation | [ ] Planned |
| Real-IME composition validation on machines with enabled CJK IMEs (Windows TSF, macOS NSTextInputClient, Linux IMContext); moved from M1 because it needs an enabled system IME | [ ] Planned |
| IME candidate window placement validation (candidate follows `caret_rect()`); moved from M1 and the M3 OpenWrite platform demo because it needs an enabled system IME | [ ] Planned |
| Accessibility audits | [ ] Planned |
| Performance benchmarks and regression tracking | [ ] Planned |
| Fuzzing for parsers (`.rui`, HTML clipboard, malformed input) | [ ] Planned |
| API review, semver policy, migration guides and docs | [ ] Planned |
| Packaging and release automation | [ ] Planned |
| Security review for clipboard, drag-and-drop, web content and file handling | [ ] Planned |
| Exit criterion: documented support matrix and known limitations | [ ] Planned |
| Exit criterion: no critical accessibility or input regressions in the supported applications | [ ] Planned |
| Exit criterion: the OpenWrite adapter is released independently from RustUI Core | [ ] Planned |

## Cross-cutting tracks

These run through every milestone:

- **Testing:** unit tests for contracts, golden paint tests, IME/input tests,
  integration tests with OpenWrite, and benchmarks.
- **Feature parity:** every `.rui` capability must have a Rust equivalent, and
  representative features get paired `.rui`/`.rs` tests that compare the
  resulting tree, layout, styling and behavior.
- **Pure Rust:** core functionality must never require HTML, CSS, JavaScript or
  a web runtime; embedded web content remains an optional integration.
- **Accessibility:** every new widget describes a role, label, state and actions.
- **Documentation:** architecture decisions are recorded when made, not after.
- **Performance:** measure the editor hot path, list virtualization, layout
  caching and paint reuse before choosing a GPU strategy.
- **Independence checks:** CI must verify that `rustui` does not depend on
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
| Scope creep | Many features, one framework | Milestones with exit criteria; no mail or document logic in RustUI |

## Explicitly out of scope

- A rich-text document model or editing engine (OpenWrite's job).
- Mail accounts, IMAP/SMTP, OAuth, storage or message parsing.
- A browser engine or JavaScript runtime for core framework functionality.
- Requiring `.rui`, HTML, CSS, JavaScript or a web runtime to build a complete
  RustUI application.
- A feature or widget that exists only in `.rui`.
- A scripting language for `.rui`.
- Forcing every application into one widget set or one visual style.
