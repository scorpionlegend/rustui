# Implementation Status

Snapshot of the current foundation. "Contract" means the public abstraction
exists and is tested; "planned" means the milestone is in
[ROADMAP.md](../ROADMAP.md).

## Framework capabilities

| Capability | Status | Where |
| --- | --- | --- |
| Window management / native integration | winit backend implemented | `rustui-backend-winit` (M1) |
| Rendering and drawing | Contracts + scene recorder + CPU software rasterizer with clip and layer stacks and partial repaint | `rustui-render`, `rustui-render-software` (M2) |
| Damage tracking | `DamageRegion`, per-dispatch damage from widgets, caret blink, `SoftwareRenderer::render_damaged` | `rustui-render`, `rustui-widgets`, `rustui-render-software` (M2) |
| Text shaping and fonts | Font discovery, shaping, fallback, Unicode line breaking, font metrics | `rustui-text` (M2) |
| Flexible layout | Constraints model, Column/Row/Stack/Panel | `rustui-widgets`; flex/grid/split planned (M4) |
| Widget and component system | Retained tree, object-safe `Widget` trait | `rustui-widgets` |
| Event handling and propagation | Capture / target / bubble, result flags | `rustui-widgets::tree` |
| Focus management | Single focus, Tab cycling, focus callbacks | `rustui-widgets::tree` |
| Keyboard and text input | Key events, text events, built-in `TextInput` | `rustui-core`, `rustui-widgets`, winit backend |
| Native IME integration | Preedit/commit/cancel mapping, cursor-area updates, TSF text store with composition sink, and legacy winit IME events when TSF owns no composition | `rustui-backend-winit` (M1) |
| Clipboard | Trait, event-context service and arboard backend | `rustui-core`, `rustui-backend-winit` |
| Drag and drop | Event/payload types; file hover/drop mapped in winit | Generic payload routing planned (M4) |
| Accessibility | Neutral `AccessNode` tree, adapter contract and AccessKit adapter in the winit backend | Action routing into widgets planned (M4) |
| Styling and theming | `Theme` tokens, per-widget overrides | Token style system planned (M4) |
| Custom widgets | Same trait as built-ins | `rustui-widgets` |
| Custom rendering | `Painter` trait, paths, glyph runs, layers | `rustui-render` |
| Declarative `.rui` | Parser, element registry and lowering implemented; capability semantics designed | [rui-format.md](rui-format.md), [rui-capabilities.md](rui-capabilities.md) (M5) |
| Programmatic `.rs` | Implemented | `rustui` and `rustui-backend-winit` examples |

## OpenWrite integration

| Requirement | Status |
| --- | --- |
| OpenWrite remains independent | Enforced: only the separate `rustui-openwrite` adapter crate depends on it |
| Custom text-input clients | `TextInputClient` implemented and tested; `OpenWriteEditor` in `rustui-openwrite` hosts an OpenWrite editor |
| Native keyboard input | Event contract exists; backend planned |
| IME composition events | `ImeEvent::{Preedit, Commit, Cancel}` from the TSF composition sink, text-store writes, or legacy winit IME events; implementation complete and routing covered by synthetic tests; real-IME validation is tracked in M7 because it needs a machine with an enabled CJK IME |
| Preedit text / commit / cancel | Contract; built-in `TextInput` demonstrates it |
| Caret geometry for candidate window | `ImeContext::cursor_area` |
| Selection and surrounding text | `SurroundingText` with byte selection |
| Custom rendering | `Painter` + `GlyphRun` + `FontRegistry` |
| Text selection / cursor positioning | Owned by OpenWrite; adapter design |
| Clipboard integration | `Clipboard` trait and `EventServices` |
| Keyboard navigation / shortcuts | Event model; adapter mapping designed |
| No forced built-in `TextInput` | Documented and enforced by the trait boundary |

The `rustui-openwrite` adapter implements the editor widget plus the paint,
font, unit and IME bridges; M3 is complete. See
[openwrite-integration.md](openwrite-integration.md).

## SparkPC Mail / IncrediMail Reborn

| Need | Status |
| --- | --- |
| Multi-panel layouts | Basic containers now; application shell planned (M4) |
| Resizable panels | Planned (M4) |
| Toolbars and menus | Planned (M4) |
| Message lists / navigation | Lists and virtualization planned (M4) |
| Themes and skins | Basic theme now; skin tokens planned (M4) |
| Custom drawing | Implemented contract |
| Images / multimedia | `ImageRegistry` decodes PNG/JPEG/GIF/WebP and registers `ImageId`s; `Image` and `MediaPlaceholder` widgets; video/audio playback still planned |
| Animation | Planned (M4) |
| Embedded web content | Platform widget planned (M6) |
| Flexible styling | Basic theme; token system planned (M4) |
| OpenWrite composer without a new rich-text engine | Integration designed (M3) |

SparkPC Mail currently uses Slint; migration is M6. No mail-specific code
exists in RustUI.
