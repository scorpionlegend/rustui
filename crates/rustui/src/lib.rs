//! RustUI: a pure-Rust UI framework for desktop applications.
//!
//! RustUI is layered so applications and components can choose how much of it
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
//! optional declarative `.rui` frontend can target the same widget tree.
//!
//! Advanced components such as rich-text editors are not forced into
//! RustUI's built-in widgets: they implement
//! [`core::text_input::TextInputClient`] and keep their own document model,
//! rendering and undo history.

#![forbid(unsafe_code)]

pub use rustui_core as core;
pub use rustui_platform as platform;
pub use rustui_render as render;
pub use rustui_widgets as widgets;

/// Image decoding and placeholders, enabled by the `images` feature.
#[cfg(feature = "images")]
pub use rustui_image as image;
/// CPU software rasterizer, enabled by the `software` feature.
#[cfg(feature = "software")]
pub use rustui_render_software as render_software;
/// Production text shaping with system fonts, enabled by the `text` feature.
#[cfg(feature = "text")]
pub use rustui_text as text;

pub mod ui;

pub use ui::Ui;

/// Commonly used RustUI types.
pub mod prelude {
    pub use crate::Ui;
    pub use rustui_core::accessibility::{AccessAction, AccessNode, Role};
    pub use rustui_core::clipboard::{Clipboard, ClipboardError};
    pub use rustui_core::color::Color;
    pub use rustui_core::event::{
        Event, EventPhase, EventResult, FocusEvent, PointerButton, PointerEvent, PointerKind,
        WheelEvent,
    };
    pub use rustui_core::geometry::{Constraints, Edges, Point, Rect, Size};
    pub use rustui_core::id::{WidgetId, WindowId};
    pub use rustui_core::ime::{ImeContext, ImeEvent, SurroundingText, TextInputKind};
    pub use rustui_core::keyboard::{Key, KeyEvent, KeyState, Modifiers, NamedKey};
    pub use rustui_core::text_input::{InputResult, TextInputClient};
    pub use rustui_render::command::{FontId, Glyph, GlyphRun, ImageFit, ImageId, LayerId, Path};
    pub use rustui_render::painter::{Layer, Painter};
    pub use rustui_render::renderer::{RenderTarget, Renderer};
    pub use rustui_render::scene::{PaintCommand, Scene};
    pub use rustui_render::text::{
        ShapedText, SimpleTextSystem, TextMetrics, TextStyle, TextSystem,
    };
    pub use rustui_widgets::{
        Align, Border, Button, Column, DispatchOutcome, EventCtx, EventServices, Image, Label,
        LayoutCtx, MeasureCtx, MediaPlaceholder, PaintCtx, Panel, Row, Stack, TextInput, Theme,
        Widget, WidgetNode, WidgetTree,
    };
}
