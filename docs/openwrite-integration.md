# OpenWrite Integration Design

This document defines how OpenWrite plugs into RustUI. It is a design, not an
implementation. The guiding rule is that **OpenWrite stays an independent
engine** and RustUI stays independent of OpenWrite; a thin adapter depends on
both.

## 1. Boundary

```text
SparkPC Mail / any editor application
        │
        ├── rustui-openwrite adapter ──> OpenWrite
        │          │
        │          └──> RustUI public API
        │
        └── RustUI runtime
```

Ownership:

| Concern | Owner |
| --- | --- |
| Document model, formatting, media, HTML | OpenWrite |
| Text shaping, bidi, line breaking, document layout | OpenWrite |
| Caret/selection semantics, hit testing, editing commands, undo | OpenWrite |
| IME composition state and commit/cancel | OpenWrite (`Composition`) |
| Window, DPI, events, focus, IME plumbing, clipboard plumbing | RustUI |
| Paint target, glyph rendering, font resources | RustUI |
| Mapping between the two | Adapter |

No RustUI crate may depend on `openwrite`. The adapter crate may depend on both
and should be released separately.

## 2. Adapter shape

```text
rustui-openwrite/
├── Cargo.toml        # depends on rustui and openwrite only
└── src/
    ├── lib.rs
    ├── editor.rs     # OpenWriteEditor: Widget + TextInputClient
    ├── paint.rs      # OpenWrite RenderBackend -> RustUI Painter
    ├── fonts.rs      # FontFaceId -> FontId bridge
    ├── input.rs      # key events -> OpenWrite commands
    ├── ime.rs        # ImeEvent <-> Composition
    ├── clipboard.rs  # platform clipboard <-> OpenWrite payloads
    └── units.rs      # points <-> logical pixels
```

The adapter uses only RustUI's public API. If it needs a private API, that is a
sign the public extension model is incomplete.

## 3. The editor widget

`OpenWriteEditor` is an ordinary RustUI widget that happens to own an
OpenWrite editor state:

```rust
pub struct OpenWriteEditor {
    document: openwrite::Document,
    selection: openwrite::Selection,
    history: openwrite::History,
    shaper: openwrite::TextShaper,
    composition: Option<openwrite::Composition>,
    layout: Option<openwrite::DocumentLayout>,
    layout_width_pt: f32,
    fonts: FontBridge,
    caret_rect: rustui::Rect,
    scroll: rustui::Point,
}
```

It implements:

- `Widget`: measure, layout, paint, event, focus, accessibility, `text_input`.
- `TextInputClient`: `ime_context`, `ime_event`, `key_event`, `text_event`,
  `focus_changed`.

RustUI never sees the document. It sees a widget with a rectangle, paint
commands and an input client.

## 4. Units

RustUI uses logical pixels (DIPs). OpenWrite uses typographic points.

```rust
pub struct UnitScale {
    /// Logical pixels per typographic point.
    pub points_to_logical: f32,
}

impl Default for UnitScale {
    fn default() -> Self {
        // 96 DPI logical baseline: 1 pt = 96/72 px.
        Self { points_to_logical: 4.0 / 3.0 }
    }
}
```

- Widget width in DIP / factor = OpenWrite layout width in points.
- OpenWrite glyph positions, caret rects and line heights in points × factor =
  DIP.
- Pointer positions in DIP / factor = points for hit testing.
- The factor is configurable; `1.0` reproduces the current SparkPC Mail
  behavior where Slint logical units were passed as points.

Conversion must happen in one place. A single missed conversion shifts text,
carets and hit testing relative to each other.

## 5. Paint bridge

OpenWrite's `RenderBackend` receives a `DisplayList` of `DisplayCommand`s.
RustUI's `Painter` is the target.

| OpenWrite `DisplayCommand` | RustUI `Painter` |
| --- | --- |
| `FillRect { rect, color }` | `fill_rect` |
| `DrawBorder { rect, width, color, .. }` | `stroke_rect` (style simplified initially) |
| `PushClip { rect }` | `push_clip` |
| `PopClip` | `pop_clip` |
| `DrawText(DisplayText)` | `draw_text` with a mapped `GlyphRun` |
| `DrawBackgroundImage { .. }` | resolved through an application media resolver, then `draw_image` |
| `DrawMedia { .. }` | resolved media, then `draw_image` or a placeholder |

Sketch:

```rust
struct PaintBridge<'a> {
    painter: &'a mut dyn rustui::Painter,
    fonts: &'a mut FontBridge,
    media: &'a mut dyn MediaResolver,
    origin: rustui::Point,   // editor content origin in window DIP
    units: UnitScale,
}

impl openwrite::RenderBackend for PaintBridge<'_> {
    type Error = std::convert::Infallible;

    fn draw(
        &mut self,
        command: &openwrite::DisplayCommand,
    ) -> Result<(), Self::Error> {
        match command {
            openwrite::DisplayCommand::FillRect { rect, color } => {
                self.painter.fill_rect(self.map_rect(*rect), map_color(*color));
            }
            openwrite::DisplayCommand::PushClip { rect } => {
                self.painter.push_clip(self.map_rect(*rect));
            }
            openwrite::DisplayCommand::PopClip => self.painter.pop_clip(),
            // Media, borders and background images are mapped here.
            _ => {}
        }
        Ok(())
    }

    fn draw_text(
        &mut self,
        text: &openwrite::DisplayText,
        source: &str,
    ) -> Result<(), Self::Error> {
        let font = self.fonts.resolve(text.font, self.font_manager);
        let run = rustui::GlyphRun {
            font,
            size: text.size_pt * self.units.points_to_logical,
            color: map_color(text.color),
            glyphs: text.glyphs.iter().map(|glyph| rustui::Glyph {
                glyph_id: glyph.glyph_id,
                cluster: glyph.cluster,
                x: glyph.x * self.units.points_to_logical,
                y: glyph.y * self.units.points_to_logical,
                advance: glyph.advance * self.units.points_to_logical,
            }).collect(),
        };
        self.painter.draw_text(self.origin, &run);
        let _ = source;
        Ok(())
    }
}
```

Notes:

- `DisplayCommand` is non-exhaustive, so the adapter uses a wildcard and can
  gain new commands without breaking.
- Underline, strikethrough and hyperlinks are metadata on `DisplayText`.
  RustUI's current `GlyphRun` does not carry decorations; the adapter draws the
  underline/strikethrough as rectangles (or RustUI later gains a decoration
  field). Hyperlink hit testing is handled by the adapter through OpenWrite's
  layout.
- `source` is the original text of the run. It is useful for accessibility and
  debugging but is not needed to draw glyphs.
- Media references are OpenWrite-specific. The application supplies a
  `MediaResolver` that turns them into RustUI `ImageId`s; unresolved media
  paints a placeholder with alternative text.

## 6. Font bridge

OpenWrite identifies fonts with `FontFaceId`, an opaque `fontdb` ID. Its
`FontManager::with_face_data(id, |data, index| ...)` exposes the bytes and face
index.

```rust
pub struct FontBridge {
    map: std::collections::HashMap<openwrite::FontFaceId, rustui::FontId>,
}

impl FontBridge {
    fn resolve(
        &mut self,
        face: openwrite::FontFaceId,
        fonts: &openwrite::FontManager,
        registry: &mut rustui::FontRegistry,
    ) -> Option<rustui::FontId> {
        if let Some(font) = self.map.get(&face) {
            return Some(*font);
        }
        let (data, index) = fonts.with_face_data(face, |data, index| {
            (data.to_vec(), index)
        })?;
        let font = registry.register(data, index);
        self.map.insert(face, font);
        Some(font)
    }
}
```

Policy:

- Copy the bytes once into `FontRegistry`; do not hold a borrow into OpenWrite's
  font database.
- Cache by `FontFaceId` for the lifetime of the editor.
- If the application reloads OpenWrite's font database, clear the mapping or
  key it by database generation to avoid stale face IDs.
- The face index matters for `.ttc` collections.

RustUI's renderer resolves `FontId` through `ResourceProvider`, so the same
mechanism works for any external engine, not just OpenWrite.

## 7. Keyboard and text input

RustUI delivers native `KeyEvent`s and committed text to the focused
`TextInputClient`.

Mapping rules:

| RustUI input | OpenWrite action |
| --- | --- |
| Character text, no Ctrl/Alt, no active preedit | insert text using the typing format |
| Backspace / Delete | `KeyboardCommand::Backspace` / `Delete` |
| Enter | `InsertParagraphBreak` |
| Arrows | `Move` / `Extend` with `Movement::Char/Word/Paragraph` |
| Home / End | paragraph start/end |
| Ctrl/Cmd+A | select all |
| Ctrl/Cmd+Z / Y or Shift+Z | undo / redo |
| Ctrl/Cmd+B / I / U | toggle bold / italic / underline |
| Ctrl/Cmd+C / X / V | copy / cut / paste through the platform clipboard |

OpenWrite's `History::apply_keyboard(&mut document, selection, command)`
returns the new selection for document-changing commands. Formatting commands
operate on the document and selection directly. The adapter keeps the
selection and invalidates layout after every change.

Rules:

- While a composition is active, do not insert key text into the document;
  let the IME own the preedit. Escape cancels.
- Do not map Ctrl/Cmd shortcuts when the platform IME is composing unless the
  IME explicitly releases them.
- Tab policy: route Tab to the editor first; if it does not consume it, RustUI
  moves focus. An editor that wants indentation returns handled.
- Clipboard shortcuts are handled by the adapter because RustUI exposes the
  clipboard through the event context, not through OpenWrite.

## 8. IME bridge

This is the critical path for international input.

RustUI events:

```rust
pub enum ImeEvent {
    Enabled,
    Preedit { text: String, cursor: Option<Range<usize>> },
    Commit(String),
    Cancel,
    Disabled,
}
```

OpenWrite composition:

```text
Composition::start(document, selection)
Composition::set_text(text, cursor)
Composition::preview(document) -> Document
Composition::caret() -> Selection
Composition::commit(document, history) -> Selection
Composition::cancel() -> Selection
```

Mapping:

```text
ImeEvent::Enabled
    -> composition = Some(Composition::start(&document, selection))

ImeEvent::Preedit { text, cursor }
    -> composition.set_text(&text, cursor.map(|range| range.start))
    -> return InputResult::IME_UPDATED

ImeEvent::Commit(text)
    -> if composition exists: composition.commit(&mut document, &mut history)
       else: insert text through the normal editing command
    -> composition = None
    -> return InputResult::IME_UPDATED

ImeEvent::Cancel
    -> composition.cancel()
    -> composition = None
    -> return InputResult::IME_UPDATED

ImeEvent::Disabled
    -> cancel or commit according to platform policy (default: cancel)
    -> composition = None
```

Important details:

- The document is never modified during preedit. `preview` is used for layout
  and painting only.
- `Composition::set_text` takes an optional byte cursor, while RustUI's
  `Preedit` carries an optional byte range. The platform adapter must document
  what the range means for the backend (cursor or selection) and map it
  consistently. This is an open item to verify against `winit` semantics.
- Preedit is painted underlined by OpenWrite's preview document; the adapter
  must not commit it to the document to get the visual effect.
- On focus loss, cancel the composition unless the platform already delivered a
  commit. Never leave a preedit in the document.

### Caret geometry and surrounding text

`ime_context` must return the caret rectangle in window logical pixels and the
surrounding text with selection.

```rust
fn ime_context(&self) -> rustui::ImeContext {
    rustui::ImeContext {
        allowed: self.focused,
        cursor_area: self.caret_rect_in_window(),
        surrounding_text: Some(self.surrounding_text()),
        kind: rustui::TextInputKind::Multiline,
    }
}
```

Caret rectangle:

1. If composing, layout `composition.preview(&document)`; otherwise layout the
   document.
2. Use `composition.caret()` or `selection.focus()`.
3. `DocumentLayout::caret_rect(position)` returns a `Rect` in points.
4. Convert to DIP, add the editor's content origin, and subtract the scroll
   offset so the rectangle is in window coordinates.
5. Clamp to the editor's visible rectangle; an IME candidate window should not
   be placed outside it.

Surrounding text:

1. `document.plain_text()`.
2. `document.offset_of(selection.start())` and `offset_of(selection.end())`.
3. If the platform limits surrounding text, keep a window around the selection
   (for example, 1000 bytes) and rebase the selection offsets.
4. `SurroundingText::new(window_text, rebased_selection)`.

Ordering:

```text
IME event -> update composition -> repaint/layout -> caret rect fresh
          -> ime_context() -> WindowBackend::set_ime_cursor_area
                           -> WindowBackend::set_ime_surrounding_text
```

RustUI's `InputResult::ime_update` and `EventResult::ime_update` exist to make
this ordering explicit. The runtime must not query the caret before the
editor has laid out the latest preedit.

## 9. Selection, caret and pointer input

- Convert pointer DIP to editor-local points.
- Use `DocumentLayout::position_at(x, y)` for hit testing; it is bidi-aware.
- Pointer down sets the caret; drag extends the selection; double/triple click
  word/paragraph selection is an adapter feature.
- Shift-click extends.
- The selection rectangles are painted by the adapter (fill rects) or by a
  dedicated selection command; OpenWrite exposes `selection_rects`.
- Caret blink is driven by a RustUI timer/animation clock, not by OpenWrite.
- When the editor is inside a scroll view, the adapter must account for scroll
  offset in caret, hit testing and IME coordinates.

## 10. Clipboard

| Direction | Mapping |
| --- | --- |
| Copy | `document.copy_selection(selection)` -> write plain text and HTML |
| Cut | copy, then delete the selection as one undo transaction |
| Paste text | platform text -> `ClipboardContent::from_plain_text` |
| Paste HTML | platform HTML -> sanitized OpenWrite HTML import, if available |
| Drag and drop | payload -> same clipboard conversion |

RustUI supplies `&mut dyn Clipboard` through `EventServices`. OpenWrite
supplies `ClipboardContent` and its plain-text conversion. The adapter owns the
mapping and must not put platform-specific types into OpenWrite.

## 11. Accessibility

The editor should appear as a document or multi-line text input:

- role: `Document` or `MultilineTextInput`;
- value: the document's plain text, possibly windowed for large documents;
- selection and caret information where the accessibility API supports it;
- actions: focus, set value, and later selection movement.

RustUI's current `AccessNode` is intentionally small. Rich-text accessibility
will require extending the neutral model (text selection, text ranges,
hyperlinks) rather than adding OpenWrite types to RustUI.

## 12. Focus

- The editor is focusable and returns itself from `Widget::text_input`.
- On focus gained: set `focused = true`, report the IME context.
- On focus lost: cancel any composition, clear preedit visuals, report the
  disabled context.
- RustUI's `set_focus` calls `Widget::focus_changed`; the adapter forwards it to
  both its widget state and its OpenWrite composition handling.

## 13. Media and images

OpenWrite display lists contain `MediaRef` values and background image
references. They are not RustUI image handles. The adapter requires an
application-provided resolver:

```rust
pub trait MediaResolver {
    fn resolve(&mut self, media: &openwrite::MediaRef) -> Option<rustui::ImageId>;
}
```

Unresolved media paints a placeholder (and alternative text is exposed to
accessibility). Animated media is driven by the application's animation clock;
RustUI only exposes the image and layer primitives.

## 14. Caching and performance

- Cache the OpenWrite layout keyed by editor width, document revision and
  composition text. Invalidate on every edit, format change, undo or resize.
- Cache the display list derived from the layout.
- Cache font mappings.
- Avoid laying out on every `ime_context` query; `ime_update` should be
  coalesced with the frame that already laid out.
- The composition preview clones the document. Measure this on large documents;
  if it is too expensive, OpenWrite can add a preview-layout API that lays out
  preedit without cloning the whole document.
- Repaint only the editor's damage rectangle where possible; caret blink should
  not invalidate the whole window.

## 15. Testing strategy

Unit tests:

- unit conversion round-trips (points <-> DIP);
- font mapping returns the same `FontId` for the same face and preserves the
  face index;
- display-command mapping produces expected RustUI commands;
- key mapping for each command and modifier combination;
- IME mapping: enabled -> preedit -> commit, preedit -> cancel, disabled;
- surrounding text windowing and selection rebasing.

Integration tests:

- headless editor with a fake clipboard and `DebugRenderer`;
- a golden command list for a small formatted document;
- IME sequence: preedit does not change the document, commit does, undo
  restores;
- caret rectangle is inside the editor and follows the selection;
- copy/cut/paste round-trips plain text and HTML;
- RustUI dependency check: `cargo tree -p rustui` contains no `openwrite`.

Manual platform tests:

- CJK IME candidate window placement at different DPI scales;
- multi-monitor scale changes;
- clipboard HTML between the editor and other applications.

## 16. Open questions

1. Does `winit`'s preedit cursor range mean cursor position, selection, or
   both? The adapter must document its interpretation per platform.
2. Where does the adapter live: OpenWrite's repository, its own repository, or
   an optional RustUI integration crate? It must never be a RustUI Core
   dependency.
3. What is the media resolver API, and who owns animation timing?
4. How should HTML paste be sanitized and mapped into OpenWrite documents?
5. How do scroll offsets interact with caret and hit-testing coordinates?
6. When the font database is reloaded, how are `FontFaceId`s invalidated?
7. What accessibility extensions does rich text need beyond the current
   `AccessNode`?
8. Can OpenWrite expose a document revision or layout key to make caching
   exact rather than heuristic?
