//! ETUI: a pure-Rust UI framework for desktop applications.
//!
//! ETUI is layered so applications and components can choose how much of it
//! they use:
//!
//! - [`core`] has no platform or rendering dependencies: geometry, events,
//!   IME/text-input contracts, clipboard and accessibility data.
//! - [`render`] defines painters, recorded scenes and text shaping contracts.
//! - [`widgets`] implements the retained widget tree, layout, focus, event
//!   routing and built-in controls.
//! - [`platform`] defines native window, input and accessibility contracts.
//!
//! Applications can build interfaces programmatically in Rust, and an
//! optional declarative `.etui` frontend can target the same widget tree.
//!
//! Advanced components such as rich-text editors are not forced into
//! ETUI's built-in widgets: they implement
//! [`core::text_input::TextInputClient`] and keep their own document model,
//! rendering and undo history.

#![forbid(unsafe_code)]

pub use etui_core as core;
pub use etui_platform as platform;
pub use etui_render as render;
pub use etui_widgets as widgets;

/// Image decoding and placeholders, enabled by the `images` feature.
#[cfg(feature = "images")]
pub use etui_image as image;
/// CPU software rasterizer, enabled by the `software` feature.
#[cfg(feature = "software")]
pub use etui_render_software as render_software;
/// Production text shaping with system fonts, enabled by the `text` feature.
#[cfg(feature = "text")]
pub use etui_text as text;

pub mod ui;

pub use ui::Ui;

/// Commonly used ETUI types.
pub mod prelude {
    pub use crate::Ui;
    pub use etui_core::accessibility::{AccessAction, AccessNode, Role};
    pub use etui_core::clipboard::{Clipboard, ClipboardError};
    pub use etui_core::cursor::CursorIcon;
    pub use etui_core::color::Color;
    pub use etui_core::event::{
        Event, EventPhase, EventResult, FocusEvent, PointerButton, PointerEvent, PointerKind,
        WheelEvent,
    };
    pub use etui_core::geometry::{Constraints, Edges, Point, Rect, Size};
    pub use etui_core::id::{WidgetId, WindowId};
    pub use etui_core::ime::{ImeContext, ImeEvent, SurroundingText, TextInputKind};
    pub use etui_core::keyboard::{Key, KeyEvent, KeyState, Modifiers, NamedKey};
    pub use etui_core::text_input::{InputResult, TextInputClient};
    pub use etui_render::command::{FontId, Glyph, GlyphRun, ImageFit, ImageId, LayerId, Path};
    pub use etui_render::painter::{Layer, Painter};
    pub use etui_render::renderer::{RenderTarget, Renderer};
    pub use etui_render::scene::{PaintCommand, Scene};
    pub use etui_render::text::{
        ShapedText, SimpleTextSystem, TextMetrics, TextStyle, TextSystem,
    };
    pub use etui_widgets::{
        Align, Border, Button, Checkbox, CodeEditor, Column, ComboBox, Diagnostic, DispatchOutcome, EventCtx, EventServices, FormField, Image, Label,
        LayoutCtx, MeasureCtx, MediaPlaceholder, MenuBar, PaintCtx, Panel, ProgressBar, RadioButton, Row, Spinner, Stack, Switch, TextArea, TextInput, Theme, Tooltip,
        Widget, WidgetNode, WidgetTree,
    };
}
