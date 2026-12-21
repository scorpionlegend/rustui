# RustUI Architecture

This document records the architecture RustUI is being built around. It is
intentionally written before most features exist so later work extends the
design instead of replacing it.

## 1. Goals

RustUI is a pure-Rust UI framework for modern desktop applications:

- One shared engine for windows, rendering, layout, widgets, events, focus,
  keyboard and text input, IME, clipboard, drag and drop, accessibility,
  styling and theming.
- Custom widgets and custom rendering are first-class, not escape hatches.
- Applications choose their own level of use: a small utility can use the
  built-in controls, while a rich editor can own its document, layout,
  rendering and input semantics.
- Interfaces can be built programmatically in Rust (`.rs`) or, optionally,
  with the declarative RustUI markup format (`.rui`).
- Platform-specific code stays behind Rust abstractions.

RustUI is not a rich-text engine, an email client, a browser engine or a
scripting language. It is the UI substrate those applications build on.

## 2. Constraints from the consumers

### OpenWrite

OpenWrite is an independent, GUI-independent rich-text editing engine. It
already owns:

- the document model, formatting, media and HTML import/export;
- text shaping, bidirectional analysis, line breaking and document layout;
- cursor/selection model, hit testing, keyboard commands and undo/redo;
- display lists (`DisplayList` / `DisplayCommand`) and a `RenderBackend` trait;
- IME composition (`Composition`) that keeps preedit text outside the document
  until an atomic commit or cancel.

RustUI must not absorb or reimplement those responsibilities. It must provide
the native services OpenWrite cannot provide on its own: a window, input
events, IME, clipboard, focus, accessibility and a drawing target.

### SparkPC Mail / IncrediMail Reborn

SparkPC Mail is currently a Slint application using OpenWrite for its
composer. The RustUI migration needs:

- complex multi-panel layouts and resizable panes;
- toolbars, menus, message lists, navigation and dialogs;
- light/dark themes and eventually skin packages;
- images, media, animation and occasional embedded web content;
- a rich composer surface where OpenWrite keeps its document and editing
  behavior.

None of that belongs in RustUI Core as mail-specific code.

## 3. Principles

1. **Keep the center small.** `rustui-core` knows nothing about windows, GPUs,
   widgets, applications or OpenWrite.
2. **Put variance behind traits.** Platform, renderer, text shaping,
   accessibility, clipboard and media decoding are all replaceable boundaries.
3. **Make custom widgets equal to built-ins.** The same `Widget` trait,
   contexts and rendering API are used everywhere.
4. **Compose, do not embed.** OpenWrite is an external component plugged into a
   RustUI widget, never a RustUI dependency.
5. **Optional layers are optional.** Declarative `.rui`, GPU rendering,
   platform backends and integrations are separate crates.
6. **Measure before optimizing, but leave room.** Retained state, caching
   boundaries and damage tracking are designed in; concrete optimizations come
   with benchmarks.
7. **Rust at the boundary.** The framework and its public developer API are
   Rust. Markup, if used, lowers into Rust data structures.

## 4. Layering and crates

```text
Applications (SparkPC Mail, editors, tools)
        │
        ├── rustui-openwrite adapter (external, optional) ── OpenWrite
        │
        └── rustui (facade, Ui runtime)
              ├── rustui-widgets   widgets, layout, focus, event routing
              ├── rustui-platform  window / input / accessibility contracts
              │     └── backend crates (winit, native Windows, ...)
              └── rustui-render    painter, scene, glyphs, text contracts
                    └── rustui-core  geometry, events, IME, clipboard, a11y data
```

Current workspace:

| Crate | Responsibility | External dependencies |
| --- | --- | --- |
| `rustui-core` | Vocabulary shared by every layer | none |
| `rustui-render` | Drawing and text contracts, scene recording, font registry | `rustui-core` |
| `rustui-widgets` | Retained tree, layout, focus, event routing, built-in controls | `rustui-core`, `rustui-render` |
| `rustui-platform` | Native backend contracts and platform services | `rustui-core`, `rustui-render` |
| `rustui-backend-winit` | winit event loop, windows, input, clipboard and IME backend | `rustui-core`, `rustui-platform`, `rustui-render`, `winit`, `arboard` |
| `rustui` | Facade and convenience runtime | all of the above |

Planned optional crates, none required by the core:

- `rustui-render-software` - CPU rasterizer.
- `rustui-render-wgpu` - GPU renderer.
- `rustui-text` - production shaping and font handling for built-in widgets.
- `rustui-rui` / `rustui-rui-macro` - declarative frontend.
- `rustui-openwrite` - OpenWrite integration adapter.
- `rustui-webview` - embedded web content where a platform supports it.

## 5. Ownership and independence

The boundary is:

```text
RustUI owns:   windows, events, focus, IME plumbing, clipboard plumbing,
               accessibility plumbing, painting, layout of UI chrome.
OpenWrite owns: documents, rich-text formatting, text layout, caret and
               selection semantics, editing commands, composition, undo/redo.
Adapter owns:  mapping between the two, including units, fonts, paint
               commands, key commands and clipboard payloads.
```

Dependency direction is one-way:

```text
rustui-openwrite ──> rustui
        └───────────> openwrite
```

Neither `rustui` nor any of its core crates depends on `openwrite`,
`sparkpc-mail` or Slint. The adapter can live in its own crate, in OpenWrite's
repository, or as an optional integration in a RustUI workspace without
changing this rule.

## 6. Coordinates, units and DPI

- RustUI geometry is `f32` logical pixels (device-independent pixels, DIPs).
- Origin is top-left, `x` grows right, `y` grows down.
- `Rect` is half-open: the left/top edges are inclusive, right/bottom exclusive.
- Platform backends expose a scale factor. Physical pixels appear only in
  render targets and platform calls.
- OpenWrite works in typographic points. At the conventional 96 DPI logical
  baseline, `1 pt = 4/3 DIP`. The adapter owns this conversion and exposes it as
  a configurable factor so applications can opt into a different mapping.
- Glyph coordinates in `GlyphRun` are relative to the run origin. OpenWrite's
  display glyphs are absolute in the document, so the adapter chooses an origin
  and translates them.

Mixing units silently is one of the easiest ways to make later integration
impossible. The conversion belongs in one adapter type, not scattered through
widgets.

## 7. Widget model

RustUI uses a retained tree.

```text
WidgetTree
└── WidgetNode { id, widget: Box<dyn Widget>, children: Vec<WidgetNode>, rect }
    └── ...
```

- `WidgetNode` owns the boxed widget and its children.
- `Widget` is object-safe and `'static`.
- Widget methods receive `&mut [WidgetNode]` children, so a widget controls how
  its subtree is measured, arranged, painted and (if it wants) dispatched.
- `WidgetNode` supplies IDs, cached measurement, final rectangles, hit testing,
  path lookup, focus collection and accessibility serialization.
- `Widget::text_input` returns an optional `TextInputClient`; this is how an
  editor receives native input without RustUI knowing what the editor is.
- `Widget::accessibility` describes the widget; the node adds identity and
  bounds and recursively builds the accessibility tree.

Built-in and custom widgets use exactly the same trait. A widget that does not
override `layout` stacks its children in its rectangle; containers such as
`Column`, `Row`, `Stack` and `Panel` override it.

Widget state lives in the widget. Application state can be owned by callbacks,
shared handles or whatever mechanism the application chooses; RustUI does not
impose a reactive state model yet.

## 8. Layout

Layout uses a constraints box model:

- `Constraints { min, max }` flows down the tree.
- `measure` returns a desired size under those constraints.
- `layout` assigns a final `Rect` and arranges children.
- `Size::clamp` enforces the constraints.

The current containers are deliberately simple: vertical, horizontal, stacked
and padded panels. The architecture leaves room for:

- flex and grid constraints;
- split panes and resizable panels (required by SparkPC Mail);
- scroll views and virtualized lists;
- overlays, popups and floating panels;
- intrinsic sizing and baseline alignment;
- layout caching keyed by constraints and content version.

Text measurement is delegated to `TextSystem` for RustUI's own widgets.
External rich-text engines lay out their documents themselves and report only
their resulting size to RustUI.

## 9. Events, propagation and focus

`Event` covers window resize/scale, redraw requests, pointer, wheel, keyboard,
committed text, IME, focus and drag-and-drop.

Dispatch follows capture/target/bubble:

1. Resolve a target:
   - pointer/wheel/drag events: deepest node whose rectangle contains the point;
   - keyboard/text/IME/focus events: the focused widget.
2. Capture from the root down to the target's parent.
3. Deliver to the target.
4. Bubble from the target's parent back to the root.

`EventResult` reports `handled`, `stop_propagation`, `redraw` and `ime_update`.
`EventCtx` exposes the phase, the target, the current rectangle, clipboard
access, focus requests, redraw requests and IME-context requests.

Focus is single-valued per window. `Widget::focusable` opts a widget in. Tab
moves to the next focusable widget unless the focused client consumed the key
first, so an editor can use Tab for indentation when appropriate.
`DispatchOutcome` tells the application whether to repaint, refresh the IME
context or update accessibility/focus state.

Still to design: pointer capture, hover tracking across targets, gesture
recognition, keyboard accelerators and menu routing.

## 10. Text input and IME contract

This is the most important contract for OpenWrite.

```rust
pub trait TextInputClient {
    fn ime_context(&self) -> ImeContext;
    fn ime_event(&mut self, event: ImeEvent) -> InputResult;
    fn key_event(&mut self, event: &KeyEvent) -> InputResult;
    fn text_event(&mut self, text: &str) -> InputResult;
    fn focus_changed(&mut self, focused: bool);
}
```

- `ImeContext` carries `allowed`, the caret rectangle in window coordinates,
  optional surrounding text with a byte selection, and the input kind.
- `ImeEvent` carries IME lifecycle (`Enabled`, `Disabled`), `Preedit` with an
  optional cursor range, `Commit(text)` and `Cancel`.
- `InputResult` reports whether the event was handled, whether a repaint is
  needed and whether the IME context changed.
- The client owns the preedit. RustUI never inserts preedit text into a
  document. OpenWrite's `Composition` is kept outside its document and commits
  atomically; that is exactly the model RustUI supports.
- Surrounding text and selection are UTF-8 byte offsets. Clients are expected
  to clamp them to character boundaries and to limit very large documents to a
  window around the selection where the platform requires it.

The platform sequence is:

```text
native key / IME event
        │
        ▼
RustUI Event ──> WidgetTree ──> focused TextInputClient
                                      │
                                InputResult
                                      │
                    redraw? ──────────┴── ime_update?
                       │                     │
                       ▼                     ▼
                    paint              ime_context()
                       │                     │
                       └─────────► WindowBackend::set_ime_cursor_area
                                   WindowBackend::set_ime_surrounding_text
```

Caret geometry must be fresh before the IME context is pushed. The application
runtime therefore paints (or at least lays out) first when `ime_update` is set,
then queries `ime_context`. This ordering is part of the platform contract, not
an implementation detail.

RustUI's built-in `TextInput` is intentionally minimal. Advanced editing must
not be forced through it; OpenWrite implements `TextInputClient` directly.

## 11. Rendering

Widgets paint into `&mut dyn Painter`:

- `fill_rect`, `stroke_rect`;
- `fill_path`, `stroke_path`;
- `draw_text(origin, &GlyphRun)`;
- `draw_image`;
- `push_clip` / `pop_clip`;
- `push_layer` / `pop_layer`.

`Scene` is the recording implementation: it stores a non-exhaustive
`PaintCommand` list. A renderer consumes a `Scene` for a `RenderTarget`.

`GlyphRun` contains a `FontId`, size in logical pixels, color and positioned
glyphs with glyph ID, source cluster, position and advance. This is the common
language between RustUI's own text widgets and external engines such as
OpenWrite.

Resources are opaque handles:

- `FontId` maps to bytes and a face index through `FontRegistry` /
  `ResourceProvider`.
- `ImageId` will map to decoded images through the same provider model.
- `LayerId` identifies compositing layers for caching and animation.

The `FontRegistry` is deliberately shaping-library agnostic. An adapter can
resolve an external engine's face ID to bytes, register them once and cache the
returned `FontId`.

Renderers are replaceable: a software renderer for correctness and headless
tests, a GPU renderer for production. Neither the widget layer nor the core
knows which one is in use.

## 12. Text-system boundary

`TextSystem` measures and shapes text for RustUI's built-in widgets. It is a
trait so applications can bring their own font stack.

`SimpleTextSystem` is a deterministic fallback used by tests and the headless
example. It is not a production shaper.

External engines are not required to use `TextSystem` at all. OpenWrite already
shapes and lays out its text; its adapter emits `GlyphRun`s directly. RustUI
must never force a rich-text engine through the built-in text pipeline.

## 13. Platform abstraction

`rustui-platform` defines:

- `Platform`: owns the event loop and runs the application.
- `PlatformApp`: receives lifecycle callbacks (`resumed`, `suspended`), input
  events, redraw requests and optional IME context queries.
- `PlatformCtx`: services available during a callback - clipboard,
  accessibility adapter, and `WindowHost`.
- `WindowHost`: creates windows and resolves `WindowId` to a
  `WindowBackend`.
- `WindowBackend`: logical size, scale factor, redraw, title, IME allowed /
  cursor area / surrounding text, cursor icon, close.

`rustui-backend-winit` implements this contract with winit 0.30 and arboard.
It owns the event loop, converts winit input into RustUI events, routes IME
preedit/commit/disable events, pushes IME cursor areas after redraw, and keeps
window state in the backend. On Windows it subclasses the window procedure to
answer `WM_IME_REQUEST` surrounding-text and character-position queries; on
other platforms winit 0.30 has no surrounding-text setter, so the value is
retained for a future native extension.

A native Windows backend can be added later if IME, accessibility or window
features need closer control. No application code depends on `winit` types;
they are confined to the backend crate.

Threading model:

- The UI thread owns the widget tree, focus and platform window handles.
- Background work (mail sync, OAuth, file loading) runs on worker threads and
  sends owned messages back to the UI thread.
- No `Rc`, `RefCell` or widget reference crosses a thread boundary.
- Renderers may own GPU resources on the UI thread; a separate render thread is
  a later optimization.

## 14. Accessibility

Widgets describe themselves into `AccessNode`s (role, label, value, bounds,
state, actions, children). `WidgetTree::accessibility_tree` builds the full
tree and marks the focused widget. A platform `AccessibilityAdapter` publishes
it to the native API and returns requested actions.

The winit backend implements this with AccessKit (`accesskit` and
`accesskit_winit`). Each window owns an AccessKit adapter; the RustUI tree is
translated to AccessKit nodes with widget IDs preserved as node IDs, logical
bounds are converted to physical pixels, and action requests are queued with
their target widget ID. RustUI Core only owns the neutral data model.

Accessibility actions must eventually route back as events to the target
widget, the same way pointer and keyboard input does. That routing is not
implemented yet.

## 15. Styling and theming

The current `Theme` is a set of colors and metrics used by built-in widgets.
Applications can replace it, keep light and dark instances, or derive their
own. Widgets also accept per-instance overrides (for example a `Label` style or
`Panel` background).

The intended direction is a token-based style system with:

- global themes and per-application skins;
- scoped overrides and state selectors (`hover`, `focus`, `disabled`);
- reusable style classes;
- theme switching without rebuilding the widget tree.

OpenWrite's rich-text formatting is separate: it belongs to the document, not
to RustUI's chrome theme.

## 16. Two ways to build interfaces

### Programmatic `.rs`

Widgets are composed directly:

```rust
let root = WidgetNode::new(Panel::new().padding(Edges::all(16.0)))
    .child(WidgetNode::new(Column::new(8.0))
        .child(WidgetNode::new(Label::new("Hello")))
        .child(WidgetNode::new(TextInput::new())));
```

This is implemented today and is the reference semantics.

### Declarative `.rui`

The optional declarative frontend parses RustUI markup and lowers it into the
same `WidgetNode` tree, using the same widgets, layout, theme and event system.
It is a frontend, not a second framework. Logic stays in Rust: expressions are
deliberately restricted to literals, bindings and named handlers.

See [docs/rui-format.md](docs/rui-format.md).

## 17. OpenWrite integration boundary

The adapter is a RustUI widget plus a set of bridges:

- `OpenWriteEditor: Widget + TextInputClient`;
- OpenWrite `DisplayCommand`s implement RustUI's `Painter` calls;
- `FontFaceId` resolves through `FontManager::with_face_data` into
  `FontRegistry`;
- `Composition` handles preedit, commit and cancel;
- caret/selection geometry comes from OpenWrite's layout and is converted to
  window logical pixels;
- keyboard events map to OpenWrite commands;
- clipboard text/HTML maps between the platform clipboard and OpenWrite's
  clipboard payloads.

RustUI supplies infrastructure only. OpenWrite retains its document model,
editing operations, rendering, composition and undo/redo.

The detailed design is in [docs/openwrite-integration.md](docs/openwrite-integration.md).

## 18. What SparkPC Mail needs from RustUI

RustUI should eventually provide, as reusable general-purpose pieces:

- multi-panel application shells and split panes;
- resizable sidebars, message lists and reading panes;
- toolbars, menus, context menus and keyboard accelerators;
- virtualized lists and tables;
- dialogs, overlays, toasts and status bars;
- theme switching and skin-friendly tokens;
- image, media and animation primitives;
- a web-content widget backed by an optional platform integration;
- accessibility and high-DPI support;
- a composer surface that hosts OpenWrite as a custom widget.

Mail accounts, IMAP/SMTP, OAuth, storage and message models stay in SparkPC Mail.

## 19. Performance model

The architecture is designed for:

- retained state instead of rebuilding the tree every frame;
- cached measurement and layout invalidation by content version;
- recording paint commands once and reusing them;
- damage regions so a caret blink does not repaint the window;
- layer caching for expensive subtrees;
- glyph atlases and font/image resource caches;
- virtualized lists for mailboxes and documents;
- avoiding document clones in the editor hot path (OpenWrite's composition
  preview is an integration concern to measure);
- a software renderer first for correctness, then a GPU renderer driven by the
  same scene format.

None of these beyond the basic retained tree are implemented yet. They are
architectural commitments, not claims.

## 20. Dependency policy

- `rustui-core` has no dependencies.
- `rustui-render` depends only on `rustui-core`.
- `rustui-widgets` depends only on `rustui-core` and `rustui-render`.
- `rustui-platform` depends only on `rustui-core` and `rustui-render`.
- `rustui-backend-winit` may depend on `winit`, `arboard` and the platform
  crates; native types stay inside it.
- External crates are confined to backend, renderer, text, markup, webview and
  integration crates.
- Prefer pure-Rust crates; platform bindings stay behind adapters.
- No Slint dependency in RustUI. SparkPC Mail may keep Slint until migration.
- No OpenWrite dependency in RustUI. The adapter depends on both.

## 21. Key decisions

| Decision | Choice | Rationale |
| --- | --- | --- |
| Widget model | Retained tree with node-owned children | Focus, IME, accessibility and incremental updates need stable identity |
| Event model | Capture / target / bubble with explicit result flags | Matches DOM expectations and lets editors consume input before chrome |
| External editors | `TextInputClient` trait | RustUI provides IME/clipboard/focus without owning documents |
| Units | Logical pixels in RustUI; points in OpenWrite; conversion in adapter | Avoids silent unit drift |
| Text | Trait boundary; external engines may bypass it | No forced built-in text pipeline |
| Rendering | Painter -> Scene -> Renderer | CPU/GPU/debug backends are interchangeable |
| Fonts | Opaque `FontId` + `FontRegistry` | Bridges external font databases without coupling |
| Platform | Trait-first; winit adapter later | No application-level lock-in |
| Declarative UI | Optional compiler to the same tree | One semantics for `.rs` and `.rui` |
| OpenWrite | Separate adapter crate | Keeps RustUI application-agnostic |
| Dependencies | Minimal core, optional layers | Extensibility without a monolithic framework |

## 22. Deferred decisions

These are intentionally open until their milestone:

- exact windowing backend and whether a native Windows path is needed for IME
  or accessibility;
- software renderer technology and GPU renderer choice;
- production text shaping/font stack for built-in widgets;
- image and media decoding;
- animation model and clock ownership;
- embedded web-content strategy per platform;
- pointer capture, drag payload negotiation and gesture recognition;
- accessibility action routing;
- style-system syntax and `.rui` compilation strategy;
- multi-window and multi-viewport support;
- caret blink and IME update scheduling.
