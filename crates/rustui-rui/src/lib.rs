//! The `.rui` markup frontend for RustUI.
//!
//! This crate holds the syntax tree, parser and diagnostics for `.rui`, an
//! XML/HTML-inspired declarative format. It is optional: `rustui` never
//! depends on it.
//!
//! ```
//! use rustui_rui::parse;
//!
//! let result = parse(r#"<column spacing="8"><label text="Hi" /></column>"#);
//! assert!(result.is_ok());
//! let column = result.document.element("column").expect("column");
//! assert_eq!(column.string("spacing"), Some("8"));
//! assert_eq!(column.elements().count(), 1);
//! ```

#![forbid(unsafe_code)]

pub mod ast;
pub mod lower;
pub mod parser;
pub mod registry;
pub mod span;

pub use ast::{Attribute, AttributeValue, BindingRef, Comment, Document, Element, Node, Text};
pub use lower::{LowerResult, lower, parse_color};
pub use parser::{Error, ParseResult, parse};
pub use registry::{
    AttributeDef, ChildPolicy, ElementDef, Registry, ValueKind, kebab_case,
};
pub use span::Span;
