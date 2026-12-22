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

    /// The typed value of the attribute named `name`.
    #[must_use]
    pub fn attribute_value(&self, name: &str) -> Option<&AttributeValue> {
        self.attribute(name).and_then(Attribute::value)
    }

    /// The string value of the attribute named `name`.
    #[must_use]
    pub fn string(&self, name: &str) -> Option<&str> {
        self.attribute_value(name).and_then(AttributeValue::as_str)
    }

    /// The numeric value of the attribute named `name`.
    #[must_use]
    pub fn number(&self, name: &str) -> Option<f32> {
        self.attribute_value(name).and_then(AttributeValue::as_number)
    }

    /// The boolean value of the attribute named `name`.
    #[must_use]
    pub fn boolean(&self, name: &str) -> Option<bool> {
        self.attribute_value(name).and_then(AttributeValue::as_bool)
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
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    /// Attribute name.
    pub name: String,
    /// Span of the name.
    pub name_span: Span,
    /// The typed value; `None` for valueless attributes like `disabled`.
    pub value: Option<AttributeValue>,
    /// Span of the value including quotes.
    pub value_span: Option<Span>,
    /// Span from the name to the end of the value.
    pub span: Span,
}

impl Attribute {
    /// The typed value.
    #[must_use]
    pub fn value(&self) -> Option<&AttributeValue> {
        self.value.as_ref()
    }
}

/// A typed attribute value.
///
/// Quoted values are always strings. Bare values are booleans (`true`,
/// `false`), finite numbers (`12`, `-3.5`) or strings for anything else.
///
/// ```
/// use rustui_rui::parse;
///
/// let result = parse(r#"<a x="42" y=42 z=true name=main />"#);
/// let a = result.document.element("a").expect("a");
/// assert_eq!(a.string("x"), Some("42"), "quoted stays a string");
/// assert_eq!(a.number("y"), Some(42.0));
/// assert_eq!(a.boolean("z"), Some(true));
/// assert_eq!(a.string("name"), Some("main"));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum AttributeValue {
    /// A quoted value or a bare word.
    String(String),
    /// A finite bare number.
    Number(f32),
    /// A bare `true` or `false`.
    Boolean(bool),
}

impl AttributeValue {
    /// Classifies a raw value.
    ///
    /// `quoted` values are always strings; bare values become booleans for
    /// `true`/`false`, numbers for finite numeric tokens and strings
    /// otherwise.
    #[must_use]
    pub fn parse(raw: &str, quoted: bool) -> Self {
        if quoted {
            return Self::String(raw.to_string());
        }
        match raw {
            "true" => Self::Boolean(true),
            "false" => Self::Boolean(false),
            _ => match raw.parse::<f32>() {
                Ok(number) if number.is_finite() => Self::Number(number),
                _ => Self::String(raw.to_string()),
            },
        }
    }

    /// The string value, if this is a string.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(text) => Some(text),
            Self::Number(_) | Self::Boolean(_) => None,
        }
    }

    /// The number, if this is a number.
    #[must_use]
    pub fn as_number(&self) -> Option<f32> {
        match self {
            Self::Number(number) => Some(*number),
            Self::String(_) | Self::Boolean(_) => None,
        }
    }

    /// The boolean, if this is a boolean.
    #[must_use]
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Boolean(value) => Some(*value),
            Self::String(_) | Self::Number(_) => None,
        }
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
