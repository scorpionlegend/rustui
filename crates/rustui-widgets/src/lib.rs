//! Widgets, layout, focus and event routing for RustUI.
//!
//! Custom widgets are first-class: applications implement [`widget::Widget`]
//! and plug them into the same [`node::WidgetNode`] tree as built-in controls.
//! Rich editors can additionally expose a
//! [`rustui_core::text_input::TextInputClient`] to receive native IME and
//! keyboard input.

#![forbid(unsafe_code)]

pub mod button;
pub mod containers;
pub mod context;
pub mod label;
pub mod media;
pub mod node;
pub mod scroll;
pub mod split;
pub mod text_input;
pub mod theme;
pub mod tree;
pub mod widget;

pub use button::Button;
pub use containers::{
    Align, AlignItems, Border, Column, Flex, FlexDirection, Justify, Panel, Row, Stack,
};
pub use context::{EventCtx, EventServices, LayoutCtx, MeasureCtx, PaintCtx};
pub use label::Label;
pub use media::{Image, MediaPlaceholder};
pub use node::WidgetNode;
pub use scroll::{ScrollDirection, ScrollView, VirtualList};
pub use split::{SplitDirection, SplitPane};
pub use text_input::TextInput;
pub use theme::Theme;
pub use tree::{DispatchOutcome, WidgetTree};
pub use widget::Widget;
