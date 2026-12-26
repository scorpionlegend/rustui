//! Platform- and renderer-independent primitives for ETUI.
//!
//! This crate deliberately has no dependencies. It defines the vocabulary that
//! every other ETUI crate shares: geometry, colors, identifiers, input
//! events, the text-input/IME client contract, clipboard access and
//! accessibility data.
//!
//! Nothing here knows about windows, GPUs, widgets or application state.

#![forbid(unsafe_code)]

pub mod accessibility;
pub mod clipboard;
pub mod color;
pub mod cursor;
pub mod event;
pub mod geometry;
pub mod id;
pub mod ime;
pub mod keyboard;
pub mod text_input;
