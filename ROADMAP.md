# RustUI Roadmap

The roadmap is ordered by architectural risk, not by feature count. Each
milestone is a vertical slice that leaves the workspace compiling and tested.

## Milestone overview

| Milestone | Focus | Status | Depends on |
| --- | --- | --- | --- |
| M0 | Foundation and architecture | Done | - |
| M1 | Native window and input backend | Planned | M0 |
| M2 | Rendering and production text | Planned | M1 for windows; mostly headless-capable |
| M3 | OpenWrite vertical slice | Planned | M1, minimum of M2 |
| M4 | Layout and widget breadth | Planned | M0, M2; can overlap M3 |
| M5 | Declarative `.rui` frontend | Planned | M4 |
| M6 | SparkPC Mail migration readiness | Planned | M3, M4, optional M5, M1/M2 |
| M7 | Hardening and release | Planned | M1-M6 |

## M0 - Foundation and architecture

| Field | Details |
| --- | --- |
| Status | Done in the initial scaffold |
| Goal | Establish the architecture and a compiling, tested foundation. |
| Deliverables | • Workspace and crate boundaries (`rustui-core`, `rustui-render`, `rustui-widgets`, `rustui-platform`, `rustui`).<br>• Core vocabulary: geometry, colors, IDs, events, keyboard, IME, `TextInputClient`, clipboard and accessibility data.<br>• Render contracts: `Painter`, `Scene`, `PaintCommand`, `GlyphRun`, `TextSystem`, `FontRegistry`, `Renderer`.<br>• Widget tree with measure/layout passes, capture/target/bubble routing, focus, Tab navigation and accessibility serialization.<br>• Foundational widgets: `Column`, `Row`, `Stack`, `Panel`, `Label`, `Button`, `TextInput`.<br>• Platform contracts for windows, events, clipboard and accessibility.<br>• Headless example and unit tests.<br>• `ARCHITECTURE.md`, this roadmap, OpenWrite integration design and `.rui` format design. |
| Exit criteria | `cargo test --workspace` passes and the headless example paints a scene. Both are met. |
| Dependencies | None |

## M1 - Native window and input backend

| Field | Details |
| --- | --- |
| Status | Planned |
| Goal | A real desktop window on Windows first, then macOS and Linux. |
| Deliverables | • `rustui-backend-winit` crate implementing `Platform` and `WindowBackend`.<br>• Event loop, window lifecycle, logical/physical sizing and DPI changes.<br>• Pointer, wheel, keyboard and text events.<br>• IME enable/disable, preedit, commit and cancel; cursor-area and surrounding-text updates on Windows.<br>• Clipboard through `arboard` or an equivalent backend.<br>• Cursor icons and window close behavior.<br>• A first accessibility adapter (likely AccessKit).<br>• An example that opens a window and hosts the existing `TextInput`. |
| Exit criteria | • Typing, selection, clipboard shortcuts and IME composition work in a real window on Windows, including a CJK IME.<br>• The IME candidate window follows the caret.<br>• Resizing and scale-factor changes do not break hit testing.<br>• No `winit` type appears in RustUI's public widget or core API. |
| Dependencies | M0 |

## M2 - Rendering and production text

| Field | Details |
| --- | --- |
| Status | Planned |
| Goal | Draw the recorded scene into a real surface, with correct glyph output. |
| Deliverables | • `rustui-render-software` (or an equivalent software backend) rasterizing rectangles, paths, clips and glyph runs.<br>• Production `TextSystem` for built-in widgets: font discovery, shaping, fallback, line breaking and metrics.<br>• Font registry integration: register faces once, stable `FontId`s, face index support for collections.<br>• Image decoding and `ImageId` registration; media placeholders.<br>• Layer and clip support in the renderer.<br>• Golden-image and command-level tests.<br>• Basic damage tracking so caret blink does not repaint the whole window. |
| Exit criteria | • A scene containing panels, labels, buttons and a text field renders correctly at 1x and 2x scale.<br>• Fonts from an external engine can be registered and drawn by glyph ID.<br>• Software output is deterministic enough for golden tests. |
| Dependencies | M1 for a window; most work can proceed headlessly |

## M3 - OpenWrite vertical slice

| Field | Details |
| --- | --- |
| Status | Planned |
| Goal | Prove the integration contract early, before the widget set grows. |
| Deliverables | • A separate `rustui-openwrite` adapter crate depending on `rustui` and `openwrite`; no OpenWrite dependency in RustUI crates.<br>• `OpenWriteEditor` implementing `Widget` and `TextInputClient`.<br>• Paint bridge implementing OpenWrite's `RenderBackend` on top of RustUI's `Painter`.<br>• Font bridge from `FontFaceId` through `FontManager::with_face_data` to `FontRegistry`.<br>• Unit conversion (OpenWrite points to RustUI DIPs).<br>• Keyboard command mapping, clipboard text/HTML, selection, caret geometry and hit testing.<br>• IME bridge using `Composition` for preedit, commit and cancel, with caret-area and surrounding-text reporting.<br>• A sample editor demo and integration tests using a fake clipboard and a headless renderer. |
| Exit criteria | • A small document can be edited, formatted, undone/redone, copied and pasted.<br>• IME preedit appears without modifying the document, and commit is atomic.<br>• The candidate window follows the caret in the platform demo.<br>• RustUI Core still has no OpenWrite types.<br>• OpenWrite's document, layout, rendering and undo ownership is unchanged. |
| Dependencies | M1 and a minimum of M2 (glyph drawing). This is the highest-risk integration and should be validated before building many widgets. |

## M4 - Layout and widget breadth

| Field | Details |
| --- | --- |
| Status | Planned |
| Goal | The reusable UI vocabulary desktop applications need. |
| Deliverables | • Flex layout, intrinsic sizing, alignment and baselines.<br>• Scroll views with clipping and virtualization.<br>• Split panes and resizable panels.<br>• Overlays, popups, menus, context menus and toolbars.<br>• Lists, tables, tabs, trees and dialogs.<br>• Pointer capture, hover tracking, drag-and-drop payload handling and keyboard accelerators.<br>• A token-based style system with state selectors and theme switching.<br>• Animation primitives (timeline, easing, transitions) with a pluggable clock.<br>• Accessibility actions routed back to widgets.<br>• Widget tests for focus order, event propagation and layout invariants. |
| Exit criteria | • A mock mail-style shell can be assembled from general-purpose widgets: header, toolbar, folder sidebar, message list, reading pane, composer panel and status bar.<br>• Panels resize correctly and the layout remains stable.<br>• Light and dark themes switch without rebuilding the tree.<br>• No mail-specific widget exists in RustUI. |
| Dependencies | M0 and M2; can overlap with M3 |

## M5 - Declarative `.rui` frontend

| Field | Details |
| --- | --- |
| Status | Planned |
| Goal | An optional markup frontend with the same semantics as `.rs`. |
| Deliverables | • `rustui-rui` parser producing a span-preserving AST.<br>• Lowering from AST to the same `WidgetNode` tree.<br>• Component declarations and registration of Rust widget constructors.<br>• Typed properties, children, bindings and named event handlers.<br>• Build-time integration (proc macro and/or build script) plus a runtime parser for tooling and optional hot reload.<br>• Diagnostics with file/line/column spans.<br>• Examples showing the same interface in `.rs` and `.rui`. |
| Exit criteria | • The same sample produces an equivalent widget tree through both paths.<br>• Applications that do not use `.rui` do not depend on the parser.<br>• The format cannot introduce a parallel runtime, layout engine or widget set.<br>• Arbitrary Rust logic is not embedded in markup; logic stays in Rust. |
| Dependencies | M4 for a useful widget set |

## M6 - SparkPC Mail migration readiness

| Field | Details |
| --- | --- |
| Status | Planned |
| Goal | Everything SparkPC Mail needs to replace Slint, without mail logic in RustUI. |
| Deliverables | • Migrate the composer to `OpenWriteEditor` first.<br>• Migrate the application shell: panels, message list, reading pane, toolbar, menus, dialogs and status bar.<br>• Theme/skin switching compatible with the application's existing palettes.<br>• Image, media and animation presentation.<br>• Embedded web content behind an optional platform-backed widget where needed.<br>• Accessibility for the shell and composer.<br>• Performance work for large mailboxes and documents. |
| Exit criteria | • SparkPC Mail runs on RustUI with OpenWrite composition and no Slint dependency.<br>• Multi-account, multi-panel workflows remain usable.<br>• The composer supports rich text, IME, formatting, undo/redo and clipboard round-trips.<br>• RustUI contains no account, mail, OAuth or message-store code. |
| Dependencies | M3, M4, M5 (optional), M1/M2 across all target platforms |

## M7 - Hardening and release

| Field | Details |
| --- | --- |
| Status | Planned |
| Goal | A dependable framework release. |
| Deliverables | • Cross-platform testing (Windows, macOS, Linux) and high-DPI validation.<br>• Accessibility audits.<br>• Performance benchmarks and regression tracking.<br>• Fuzzing for parsers (`.rui`, HTML clipboard, malformed input).<br>• API review, semver policy, migration guides and docs.<br>• Packaging and release automation.<br>• Security review for clipboard, drag-and-drop, web content and file handling. |
| Exit criteria | • Documented support matrix and known limitations.<br>• No critical accessibility or input regressions in the supported applications.<br>• The OpenWrite adapter is released independently from RustUI Core. |
| Dependencies | M1-M6 |

## Cross-cutting tracks

These run through every milestone:

- **Testing:** unit tests for contracts, golden paint tests, IME/input tests,
  integration tests with OpenWrite, and benchmarks.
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
- A browser engine or JavaScript runtime.
- A scripting language for `.rui`.
- Forcing every application into one widget set or one visual style.
