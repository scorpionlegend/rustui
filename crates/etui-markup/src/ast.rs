//! The `.etui` syntax tree.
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

/// A parsed `.etui` file.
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

/// A Rust-provided binding reference such as `@draft` or `@user.name`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BindingRef {
    /// Path segments after the `@` sigil.
    pub path: Vec<String>,
}

impl BindingRef {
    /// Parses `@identifier(.identifier)*`; identifiers use ASCII letters,
    /// digits and underscores, and must start with a letter or underscore.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let path = raw.strip_prefix('@')?;
        let segments: Vec<_> = path.split('.').collect();
        let valid_identifier = |segment: &str| {
            let mut chars = segment.chars();
            chars
                .next()
                .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
                && chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
        };
        if segments.is_empty() || !segments.iter().all(|segment| valid_identifier(segment)) {
            return None;
        }
        Some(Self {
            path: segments.into_iter().map(str::to_owned).collect(),
        })
    }

    /// The source-level reference, including its leading `@`.
    #[must_use]
    pub fn as_reference(&self) -> String {
        format!("@{}", self.path.join("."))
    }
}

/// A typed attribute value.
///
/// Quoted values are always strings. Bare `true` and `false` are booleans;
/// finite Rust `f32` numeric tokens are numbers; `@identifier(.identifier)*`
/// is a [`BindingRef`]; other bare tokens are strings. Binding resolution is
/// intentionally separate from parsing.
///
/// ```
/// use etui_markup::{AttributeValue, parse};
///
/// let result = parse(r#"<a x="42" y=42 z=true name=main value=@user.name />"#);
/// let a = result.document.element("a").expect("a");
/// assert_eq!(a.string("x"), Some("42"), "quoted stays a string");
/// assert_eq!(a.number("y"), Some(42.0));
/// assert_eq!(a.boolean("z"), Some(true));
/// assert_eq!(a.string("name"), Some("main"));
/// assert!(matches!(a.attribute_value("value"), Some(AttributeValue::Binding(_))));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum AttributeValue {
    /// A quoted value or an unrecognized bare token.
    String(String),
    /// A finite bare number.
    Number(f32),
    /// A bare `true` or `false`.
    Boolean(bool),
    /// A typed reference to a Rust-provided value.
    Binding(BindingRef),
}

impl AttributeValue {
    /// Classifies a raw value. Quoted values never undergo special
    /// interpretation. Bare values are classified in order: booleans, finite
    /// numbers, binding references, then strings.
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
                _ => BindingRef::parse(raw).map_or_else(
                    || Self::String(raw.to_string()),
                    Self::Binding,
                ),
            },
        }
    }

    /// The string value, if this is a string.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(text) => Some(text),
            Self::Number(_) | Self::Boolean(_) | Self::Binding(_) => None,
        }
    }

    /// The number, if this is a number.
    #[must_use]
    pub fn as_number(&self) -> Option<f32> {
        match self {
            Self::Number(number) => Some(*number),
            Self::String(_) | Self::Boolean(_) | Self::Binding(_) => None,
        }
    }

    /// The boolean, if this is a boolean.
    #[must_use]
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Boolean(value) => Some(*value),
            Self::String(_) | Self::Number(_) | Self::Binding(_) => None,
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
