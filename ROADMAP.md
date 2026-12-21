# RustUI Roadmap

The roadmap is ordered by architectural risk, not by feature count. Each
milestone is a vertical slice that leaves the workspace compiling and tested.

## M0 - Foundation and architecture

**Status: done in the initial scaffold.**

Deliverables:

- Workspace and crate boundaries (`rustui-core`, `rustui-render`,
  `rustui-widgets`, `rustui-platform`, `rustui`).
- Core vocabulary: geometry, colors, IDs, events, keyboard, IME,
  `TextInputClient`, clipboard, accessibility data.
- Render contracts: `Painter`, `Scene`, `PaintCommand`, `GlyphRun`,
  `TextSystem`, `FontRegistry`, `Renderer`.
- Widget tree with measure/layout passes, capture/target/bubble routing,
  focus, Tab navigation and accessibility serialization.
- Foundational widgets: `Column`, `Row`, `Stack`, `Panel`, `Label`, `Button`,
  `TextInput`.
- Platform contracts for windows, events, clipboard and accessibility.
- Headless example and unit tests.
- `ARCHITECTURE.md`, this roadmap, OpenWrite integration design and `.rui`
  format design.

Exit criteria: `cargo test --workspace` passes and the headless example paints a
scene. Both are met.

## M1 - Native window and input backend

Goal: a real desktop window on Windows first, then macOS and Linux.

Deliverables:

- `rustui-backend-winit` crate implementing `Platform` and `WindowBackend`.
- Event loop, window lifecycle, logical/physical sizing and DPI changes.
- Pointer, wheel, keyboard and text events.
- IME enable/disable, preedit, commit and cancel; cursor-area and surrounding
  text updates on Windows.
- Clipboard through `arboard` or an equivalent backend.
- Cursor icons and window close behavior.
- A first accessibility adapter (likely AccessKit).
- An example that opens a window and hosts the existing `TextInput`.

Exit criteria:

- Typing, selection, clipboard shortcuts and IME composition work in a real
  window on Windows (including a CJK IME).
- The IME candidate window follows the caret.
- Resizing and scale-factor changes do not break hit testing.
- No `winit` type appears in RustUI's public widget or core API.

Dependencies: M0.

## M2 - Rendering and production text

Goal: draw the recorded scene into a real surface, with correct glyph output.

Deliverables:

- `rustui-render-software` (or an equivalent software backend) rasterizing
  rectangles, paths, clips and glyph runs.
- Production `TextSystem` for built-in widgets: font discovery, shaping,
  fallback, line breaking and metrics.
- Font registry integration: register faces once, stable `FontId`s, face index
  support for collections.
- Image decoding and `ImageId` registration; media placeholders.
- Layer and clip support in the renderer.
- Golden-image and command-level tests.
- Basic damage tracking so caret blink does not repaint the whole window.

Exit criteria:

- A scene containing panels, labels, buttons and a text field renders
  correctly at 1x and 2x scale.
- Fonts from an external engine can be registered and drawn by glyph ID.
- Software output is deterministic enough for golden tests.

Dependencies: M1 for a window, but most work can proceed headlessly.

## M3 - OpenWrite vertical slice

Goal: prove the integration contract early, before the widget set grows.

Deliverables:

- A separate `rustui-openwrite` adapter crate depending on `rustui` and
  `openwrite`; no OpenWrite dependency in RustUI crates.
- `OpenWriteEditor` implementing `Widget` and `TextInputClient`.
- Paint bridge implementing OpenWrite's `RenderBackend` on top of RustUI's
  `Painter`.
- Font bridge from `FontFaceId` through `FontManager::with_face_data` to
  `FontRegistry`.
- Unit conversion (OpenWrite points to RustUI DIPs).
- Keyboard command mapping, clipboard text/HTML, selection, caret geometry and
  hit testing.
- IME bridge using `Composition` for preedit, commit and cancel, with caret-area
  and surrounding-text reporting.
- A sample editor demo and integration tests using a fake clipboard and a
  headless renderer.

Exit criteria:

- A small document can be edited, formatted, undone/redone, copied and pasted.
- IME preedit appears without modifying the document, and commit is atomic.
- The candidate window follows the caret in the platform demo.
- RustUI Core still has no OpenWrite types.
- OpenWrite's document, layout, rendering and undo ownership is unchanged.

Dependencies: M1 and a minimum of M2 (glyph drawing). This is the highest-risk
integration and should be validated before building many widgets.

## M4 - Layout and widget breadth

Goal: the reusable UI vocabulary desktop applications need.

Deliverables:

- Flex layout, intrinsic sizing, alignment and baselines.
- Scroll views with clipping and virtualization.
- Split panes and resizable panels.
- Overlays, popups, menus, context menus and toolbars.
- Lists, tables, tabs, trees and dialogs.
- Pointer capture, hover tracking, drag-and-drop payload handling and keyboard
  accelerators.
- A token-based style system with state selectors and theme switching.
- Animation primitives (timeline, easing, transitions) with a pluggable clock.
- Accessibility actions routed back to widgets.
- Widget tests for focus order, event propagation and layout invariants.

Exit criteria:

- A mock mail-style shell can be assembled from general-purpose widgets:
  header, toolbar, folder sidebar, message list, reading pane, composer panel
  and status bar.
- Panels resize correctly and the layout remains stable.
- Light and dark themes switch without rebuilding the tree.
- No mail-specific widget exists in RustUI.

Dependencies: M0 and M2; can overlap with M3.

## M5 - Declarative `.rui` frontend

Goal: an optional markup frontend with the same semantics as `.rs`.

Deliverables:

- `rustui-rui` parser producing a span-preserving AST.
- Lowering from AST to the same `WidgetNode` tree.
- Component declarations and registration of Rust widget constructors.
- Typed properties, children, bindings and named event handlers.
- Build-time integration (proc macro and/or build script) plus a runtime parser
  for tooling and optional hot reload.
- Diagnostics with file/line/column spans.
- Examples showing the same interface in `.rs` and `.rui`.

Exit criteria:

- The same sample produces an equivalent widget tree through both paths.
- Applications that do not use `.rui` do not depend on the parser.
- The format cannot introduce a parallel runtime, layout engine or widget set.
- Arbitrary Rust logic is not embedded in markup; logic stays in Rust.

Dependencies: M4 for a useful widget set.

## M6 - SparkPC Mail migration readiness

Goal: everything SparkPC Mail needs to replace Slint, without mail logic in
RustUI.

Deliverables:

- Migrate the composer to `OpenWriteEditor` first.
- Migrate the application shell: panels, message list, reading pane, toolbar,
  menus, dialogs and status bar.
- Theme/skin switching compatible with the application's existing palettes.
- Image, media and animation presentation.
- Embedded web content behind an optional platform-backed widget where needed.
- Accessibility for the shell and composer.
- Performance work for large mailboxes and documents.

Exit criteria:

- SparkPC Mail runs on RustUI with OpenWrite composition and no Slint
  dependency.
- Multi-account, multi-panel workflows remain usable.
- The composer supports rich text, IME, formatting, undo/redo and clipboard
  round-trips.
- RustUI contains no account, mail, OAuth or message-store code.

Dependencies: M3, M4, M5 (optional), M1/M2 across all target platforms.

## M7 - Hardening and release

Goal: a dependable framework release.

Deliverables:

- Cross-platform testing (Windows, macOS, Linux) and high-DPI validation.
- Accessibility audits.
- Performance benchmarks and regression tracking.
- Fuzzing for parsers (`.rui`, HTML clipboard, malformed input).
- API review, semver policy, migration guides and docs.
- Packaging and release automation.
- Security review for clipboard, drag-and-drop, web content and file handling.

Exit criteria:

- Documented support matrix and known limitations.
- No critical accessibility or input regressions in the supported applications.
- The OpenWrite adapter is released independently from RustUI Core.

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
