//! The `.rui` syntax tree.
//!
//! The grammar is XML/HTML-inspired: elements with opening, closing and
//! self-closing tags, attributes, comments and text content. Every node keeps
//! its source [`Span`] so diagnostics and tooling can point at exact text.
//!
//! ```text
//! <window title="Mail">
//!     <!-- the shell -->
//!     <column spacing="8">
//!         <label text="Hello" />
//!     </column>
//! </window>
//! ```

use crate::span::Span;

/// A parsed `.rui` file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Document {
    /// Top-level nodes in source order.
    pub nodes: Vec<Node>,
}

impl Document {
    /// Top-level elements.
    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.nodes.iter().filter_map(Node::as_element)
    }

    /// The first top-level element named `name`.
    #[must_use]
    pub fn element(&self, name: &str) -> Option<&Element> {
        self.elements().find(|element| element.name == name)
    }

    /// Whether the document contains no elements.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.elements().next().is_none()
    }
}

/// One node in the document.
#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    /// An element.
    Element(Element),
    /// Text content between elements.
    Text(Text),
    /// A `<!-- -->` comment.
    Comment(Comment),
}

impl Node {
    /// The element, if this is one.
    #[must_use]
    pub fn as_element(&self) -> Option<&Element> {
        match self {
            Self::Element(element) => Some(element),
            Self::Text(_) | Self::Comment(_) => None,
        }
    }

    /// The source span of this node.
    #[must_use]
    pub fn span(&self) -> Span {
        match self {
            Self::Element(node) => node.span,
            Self::Text(node) => node.span,
            Self::Comment(node) => node.span,
        }
    }
}

/// An element: `<name ...>children</name>` or `<name ... />`.
#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    /// Tag name as written.
    pub name: String,
    /// Span of the tag name.
    pub name_span: Span,
    /// Attributes in source order.
    pub attributes: Vec<Attribute>,
    /// Child nodes.
    pub children: Vec<Node>,
    /// Whether the element used the `/>` form.
    pub self_closing: bool,
    /// Span from `<` to the end of the closing tag.
    pub span: Span,
}

impl Element {
    /// The attribute named `name`.
    #[must_use]
    pub fn attribute(&self, name: &str) -> Option<&Attribute> {
        self.attributes.iter().find(|attribute| attribute.name == name)
    }

    /// The value of the attribute named `name`.
    #[must_use]
    pub fn attribute_value(&self, name: &str) -> Option<&str> {
        self.attribute(name).and_then(Attribute::value)
    }

    /// Child elements.
    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(Node::as_element)
    }

    /// The concatenated text content of the direct children.
    #[must_use]
    pub fn text(&self) -> String {
        self.children
            .iter()
            .filter_map(|node| match node {
                Node::Text(text) => Some(text.text.as_str()),
                _ => None,
            })
            .collect()
    }
}

/// One `name="value"` attribute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribute {
    /// Attribute name.
    pub name: String,
    /// Span of the name.
    pub name_span: Span,
    /// The value, already unquoted; `None` for boolean attributes.
    pub value: Option<String>,
    /// Span of the value including quotes.
    pub value_span: Option<Span>,
    /// Span from the name to the end of the value.
    pub span: Span,
}

impl Attribute {
    /// The value as a string slice.
    #[must_use]
    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }
}

/// Text content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    /// The text, preserving inner whitespace.
    pub text: String,
    /// Source span.
    pub span: Span,
}

/// A comment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comment {
    /// Text between `<!--` and `-->`, untrimmed.
    pub text: String,
    /// Source span including the delimiters.
    pub span: Span,
}
