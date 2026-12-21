# RustUI Roadmap

The roadmap is ordered by architectural risk, not by feature count. Each
milestone is a vertical slice that leaves the workspace compiling and tested.

## Milestone overview

| Milestone | Focus | Status | Depends on |
| --- | --- | --- | --- |
| M0 | Foundation and architecture | 🟩 Finished | - |
| M1 | Native window and input backend | 🟥 Planned | M0 |
| M2 | Rendering and production text | 🟥 Planned | M1 for windows; mostly headless-capable |
| M3 | OpenWrite vertical slice | 🟥 Planned | M1, minimum of M2 |
| M4 | Layout and widget breadth | 🟥 Planned | M0, M2; can overlap M3 |
| M5 | Declarative `.rui` frontend | 🟥 Planned | M4 |
| M6 | SparkPC Mail migration readiness | 🟥 Planned | M3, M4, optional M5, M1/M2 |
| M7 | Hardening and release | 🟥 Planned | M1-M6 |

## M0 - Foundation and architecture

Goal: establish the architecture and a compiling, tested foundation.

Depends on: nothing.

| Item | Status |
| --- | --- |
| Workspace and crate boundaries (`rustui-core`, `rustui-render`, `rustui-widgets`, `rustui-platform`, `rustui`) | 🟩 Finished |
| Core vocabulary: geometry, colors, IDs, events, keyboard, IME, `TextInputClient`, clipboard and accessibility data | 🟩 Finished |
| Render contracts: `Painter`, `Scene`, `PaintCommand`, `GlyphRun`, `TextSystem`, `FontRegistry`, `Renderer` | 🟩 Finished |
| Widget tree with measure/layout passes, capture/target/bubble routing, focus, Tab navigation and accessibility serialization | 🟩 Finished |
| Foundational widgets: `Column`, `Row`, `Stack`, `Panel`, `Label`, `Button`, `TextInput` | 🟩 Finished |
| Platform contracts for windows, events, clipboard and accessibility | 🟩 Finished |
| Headless example and unit tests | 🟩 Finished |
| `ARCHITECTURE.md`, this roadmap, OpenWrite integration design and `.rui` format design | 🟩 Finished |
| Exit criterion: `cargo test --workspace` passes | 🟩 Finished |
| Exit criterion: the headless example paints a scene | 🟩 Finished |

## M1 - Native window and input backend

Goal: a real desktop window on Windows first, then macOS and Linux.

Depends on: M0.

| Item | Status |
| --- | --- |
| `rustui-backend-winit` crate implementing `Platform` and `WindowBackend` | 🟩 Finished |
| Event loop, window lifecycle, logical/physical sizing and DPI changes | 🟩 Finished |
| Pointer, wheel, keyboard and text events | 🟩 Finished |
| IME enable/disable, preedit and commit mapping; cursor-area updates | 🟩 Finished |
| Surrounding-text updates on Windows | 🟩 Finished |
| Clipboard through `arboard` or an equivalent backend | 🟩 Finished |
| Cursor icons and window close behavior | 🟩 Finished |
| First accessibility adapter (likely AccessKit) | 🟥 Planned |
| Example that opens a window and hosts the existing `TextInput` | 🟩 Finished |
| Exit criterion: typing, selection, clipboard shortcuts and IME composition work in a real window on Windows, including a CJK IME | 🟥 Planned |
| Exit criterion: the IME candidate window follows the caret | 🟥 Planned |
| Exit criterion: resizing and scale-factor changes do not break hit testing | 🟥 Planned |
| Exit criterion: no `winit` type appears in RustUI's public widget or core API | 🟩 Finished |

## M2 - Rendering and production text

Goal: draw the recorded scene into a real surface, with correct glyph output.

Depends on: M1 for a window; most work can proceed headlessly.

| Item | Status |
| --- | --- |
| `rustui-render-software` (or an equivalent software backend) rasterizing rectangles, paths, clips and glyph runs | 🟥 Planned |
| Production `TextSystem` for built-in widgets: font discovery, shaping, fallback, line breaking and metrics | 🟥 Planned |
| Font registry integration: register faces once, stable `FontId`s, face index support for collections | 🟥 Planned |
| Image decoding and `ImageId` registration; media placeholders | 🟥 Planned |
| Layer and clip support in the renderer | 🟥 Planned |
| Golden-image and command-level tests | 🟥 Planned |
| Basic damage tracking so caret blink does not repaint the whole window | 🟥 Planned |
| Exit criterion: a scene containing panels, labels, buttons and a text field renders correctly at 1x and 2x scale | 🟥 Planned |
| Exit criterion: fonts from an external engine can be registered and drawn by glyph ID | 🟥 Planned |
| Exit criterion: software output is deterministic enough for golden tests | 🟥 Planned |

## M3 - OpenWrite vertical slice

Goal: prove the integration contract early, before the widget set grows.

Depends on: M1 and a minimum of M2 (glyph drawing). This is the highest-risk integration and should be validated before building many widgets.

| Item | Status |
| --- | --- |
| Separate `rustui-openwrite` adapter crate depending on `rustui` and `openwrite`; no OpenWrite dependency in RustUI crates | 🟥 Planned |
| `OpenWriteEditor` implementing `Widget` and `TextInputClient` | 🟥 Planned |
| Paint bridge implementing OpenWrite's `RenderBackend` on top of RustUI's `Painter` | 🟥 Planned |
| Font bridge from `FontFaceId` through `FontManager::with_face_data` to `FontRegistry` | 🟥 Planned |
| Unit conversion (OpenWrite points to RustUI DIPs) | 🟥 Planned |
| Keyboard command mapping, clipboard text/HTML, selection, caret geometry and hit testing | 🟥 Planned |
| IME bridge using `Composition` for preedit, commit and cancel, with caret-area and surrounding-text reporting | 🟥 Planned |
| Sample editor demo and integration tests using a fake clipboard and a headless renderer | 🟥 Planned |
| Exit criterion: a small document can be edited, formatted, undone/redone, copied and pasted | 🟥 Planned |
| Exit criterion: IME preedit appears without modifying the document, and commit is atomic | 🟥 Planned |
| Exit criterion: the candidate window follows the caret in the platform demo | 🟥 Planned |
| Exit criterion: RustUI Core still has no OpenWrite types | 🟥 Planned |
| Exit criterion: OpenWrite's document, layout, rendering and undo ownership is unchanged | 🟥 Planned |

## M4 - Layout and widget breadth

Goal: the reusable UI vocabulary desktop applications need.

Depends on: M0 and M2; can overlap with M3.

| Item | Status |
| --- | --- |
| Flex layout, intrinsic sizing, alignment and baselines | 🟥 Planned |
| Scroll views with clipping and virtualization | 🟥 Planned |
| Split panes and resizable panels | 🟥 Planned |
| Overlays, popups, menus, context menus and toolbars | 🟥 Planned |
| Lists, tables, tabs, trees and dialogs | 🟥 Planned |
| Pointer capture, hover tracking, drag-and-drop payload handling and keyboard accelerators | 🟥 Planned |
| Token-based style system with state selectors and theme switching | 🟥 Planned |
| Animation primitives (timeline, easing, transitions) with a pluggable clock | 🟥 Planned |
| Accessibility actions routed back to widgets | 🟥 Planned |
| Widget tests for focus order, event propagation and layout invariants | 🟥 Planned |
| Exit criterion: a mock mail-style shell can be assembled from general-purpose widgets: header, toolbar, folder sidebar, message list, reading pane, composer panel and status bar | 🟥 Planned |
| Exit criterion: panels resize correctly and the layout remains stable | 🟥 Planned |
| Exit criterion: light and dark themes switch without rebuilding the tree | 🟥 Planned |
| Exit criterion: no mail-specific widget exists in RustUI | 🟥 Planned |

## M5 - Declarative `.rui` frontend

Goal: an optional markup frontend with the same semantics as `.rs`.

Depends on: M4 for a useful widget set.

| Item | Status |
| --- | --- |
| `rustui-rui` parser producing a span-preserving AST | 🟥 Planned |
| Lowering from AST to the same `WidgetNode` tree | 🟥 Planned |
| Component declarations and registration of Rust widget constructors | 🟥 Planned |
| Typed properties, children, bindings and named event handlers | 🟥 Planned |
| Build-time integration (proc macro and/or build script) plus a runtime parser for tooling and optional hot reload | 🟥 Planned |
| Diagnostics with file/line/column spans | 🟥 Planned |
| Examples showing the same interface in `.rs` and `.rui` | 🟥 Planned |
| Exit criterion: the same sample produces an equivalent widget tree through both paths | 🟥 Planned |
| Exit criterion: applications that do not use `.rui` do not depend on the parser | 🟥 Planned |
| Exit criterion: the format cannot introduce a parallel runtime, layout engine or widget set | 🟥 Planned |
| Exit criterion: arbitrary Rust logic is not embedded in markup; logic stays in Rust | 🟥 Planned |

## M6 - SparkPC Mail migration readiness

Goal: everything SparkPC Mail needs to replace Slint, without mail logic in RustUI.

Depends on: M3, M4, M5 (optional), M1/M2 across all target platforms.

| Item | Status |
| --- | --- |
| Migrate the composer to `OpenWriteEditor` first | 🟥 Planned |
| Migrate the application shell: panels, message list, reading pane, toolbar, menus, dialogs and status bar | 🟥 Planned |
| Theme/skin switching compatible with the application's existing palettes | 🟥 Planned |
| Image, media and animation presentation | 🟥 Planned |
| Embedded web content behind an optional platform-backed widget where needed | 🟥 Planned |
| Accessibility for the shell and composer | 🟥 Planned |
| Performance work for large mailboxes and documents | 🟥 Planned |
| Exit criterion: SparkPC Mail runs on RustUI with OpenWrite composition and no Slint dependency | 🟥 Planned |
| Exit criterion: multi-account, multi-panel workflows remain usable | 🟥 Planned |
| Exit criterion: the composer supports rich text, IME, formatting, undo/redo and clipboard round-trips | 🟥 Planned |
| Exit criterion: RustUI contains no account, mail, OAuth or message-store code | 🟥 Planned |

## M7 - Hardening and release

Goal: a dependable framework release.

Depends on: M1-M6.

| Item | Status |
| --- | --- |
| Cross-platform testing (Windows, macOS, Linux) and high-DPI validation | 🟥 Planned |
| Accessibility audits | 🟥 Planned |
| Performance benchmarks and regression tracking | 🟥 Planned |
| Fuzzing for parsers (`.rui`, HTML clipboard, malformed input) | 🟥 Planned |
| API review, semver policy, migration guides and docs | 🟥 Planned |
| Packaging and release automation | 🟥 Planned |
| Security review for clipboard, drag-and-drop, web content and file handling | 🟥 Planned |
| Exit criterion: documented support matrix and known limitations | 🟥 Planned |
| Exit criterion: no critical accessibility or input regressions in the supported applications | 🟥 Planned |
| Exit criterion: the OpenWrite adapter is released independently from RustUI Core | 🟥 Planned |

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
