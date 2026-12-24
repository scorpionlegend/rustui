//! The element and attribute registry.
//!
//! `.rui` element and attribute names are kebab-case (`text-input`,
//! `font-size`). The registry is the vocabulary the lowering step validates
//! against: which elements exist, which attributes each accepts, their value
//! kinds and whether children or text content are allowed.
//!
//! Names are normalized on lookup, so `TextInput`, `text_input` and
//! `text-input` all resolve to the same element.
//!
//! ```
//! use rustui_rui::registry::{Registry, ValueKind};
//!
//! let registry = Registry::builtin();
//! let input = registry.element("TextInput").expect("text input");
//! assert_eq!(input.name, "text-input");
//! let placeholder = input.attribute_named("placeholder").expect("attribute");
//! assert_eq!(placeholder.kind, ValueKind::String);
//! ```

use crate::ast::AttributeValue;

/// Normalizes a name to kebab-case for registry lookup.
///
/// ASCII and Unicode uppercase characters are lowercased. `_`, `-` and spaces
/// become one hyphen, with repeated separators collapsed and edge hyphens
/// trimmed. A hyphen is inserted before an uppercase character after a
/// lowercase/digit, and at the end of an acronym before its following lowercase
/// word. Other characters are preserved.
///
/// Examples: `TextInput` and `text_input` become `text-input`, `paddingTop`
/// becomes `padding-top`, `XMLHttpRequest` becomes `xml-http-request`, and
/// `État` becomes `état`.
#[must_use]
pub fn kebab_case(name: &str) -> String {
    let characters: Vec<char> = name.chars().collect();
    let mut output = String::with_capacity(name.len());
    for (index, character) in characters.iter().copied().enumerate() {
        if matches!(character, '_' | ' ' | '-') {
            if !output.is_empty() && !output.ends_with('-') {
                output.push('-');
            }
            continue;
        }
        if character.is_uppercase() {
            let previous = index.checked_sub(1).and_then(|i| characters.get(i)).copied();
            let next = characters.get(index + 1).copied();
            let boundary = match previous {
                Some(previous) if previous.is_lowercase() || previous.is_ascii_digit() => true,
                Some(previous) if previous.is_uppercase() => {
                    next.is_some_and(|next| next.is_lowercase())
                }
                _ => false,
            };
            if boundary && !output.is_empty() && !output.ends_with('-') {
                output.push('-');
            }
            output.extend(character.to_lowercase());
        } else {
            output.extend(character.to_lowercase());
        }
    }
    output.trim_matches('-').to_string()
}

/// The kind of value an attribute accepts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ValueKind {
    /// Quoted or bare text.
    #[default]
    String,
    /// A finite number.
    Number,
    /// `true` or `false`.
    Boolean,
    /// Any value.
    Any,
}

impl ValueKind {
    /// Whether `value` fits this kind. Bindings are provisionally accepted for
    /// every kind; a binding context must validate the resolved value.
    #[must_use]
    pub fn accepts(self, value: &AttributeValue) -> bool {
        match self {
            Self::String => matches!(value, AttributeValue::String(_) | AttributeValue::Binding(_)),
            Self::Number => matches!(value, AttributeValue::Number(_) | AttributeValue::Binding(_)),
            Self::Boolean => matches!(value, AttributeValue::Boolean(_) | AttributeValue::Binding(_)),
            Self::Any => true,
        }
    }
}

/// One attribute an element accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AttributeDef {
    /// Kebab-case name.
    pub name: &'static str,
    /// Accepted value kind.
    pub kind: ValueKind,
    /// Whether the attribute must be present.
    pub required: bool,
}

impl AttributeDef {
    /// An optional attribute.
    #[must_use]
    pub const fn new(name: &'static str, kind: ValueKind) -> Self {
        Self {
            name,
            kind,
            required: false,
        }
    }

    /// Makes the attribute required.
    #[must_use]
    pub const fn required(mut self) -> Self {
        self.required = true;
        self
    }
}

/// What an element may contain.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChildPolicy {
    /// Nothing; the element is a leaf.
    #[default]
    None,
    /// Child elements.
    Elements,
    /// Text content.
    Text,
    /// Both elements and text.
    Any,
}

impl ChildPolicy {
    /// Whether child elements are allowed.
    #[must_use]
    pub fn allows_elements(self) -> bool {
        matches!(self, Self::Elements | Self::Any)
    }

    /// Whether text content is allowed.
    #[must_use]
    pub fn allows_text(self) -> bool {
        matches!(self, Self::Text | Self::Any)
    }
}

/// One registered element and its attributes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementDef {
    /// Kebab-case name.
    pub name: &'static str,
    /// Accepted attributes.
    pub attributes: Vec<AttributeDef>,
    /// What the element may contain.
    pub children: ChildPolicy,
}

impl ElementDef {
    /// An element with no attributes and no children.
    #[must_use]
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            attributes: Vec::new(),
            children: ChildPolicy::None,
        }
    }

    /// Adds an attribute.
    #[must_use]
    pub fn attribute(mut self, name: &'static str, kind: ValueKind) -> Self {
        self.attributes.push(AttributeDef::new(name, kind));
        self
    }

    /// Adds a required attribute.
    #[must_use]
    pub fn required(mut self, name: &'static str, kind: ValueKind) -> Self {
        self.attributes.push(AttributeDef::new(name, kind).required());
        self
    }

    /// Sets what the element may contain.
    #[must_use]
    pub fn children(mut self, children: ChildPolicy) -> Self {
        self.children = children;
        self
    }

    /// Looks up an attribute by name, normalizing to kebab-case.
    #[must_use]
    pub fn attribute_named(&self, name: &str) -> Option<&AttributeDef> {
        let wanted = kebab_case(name);
        self.attributes
            .iter()
            .find(|attribute| kebab_case(attribute.name) == wanted)
    }
}

/// The set of known elements.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registry {
    elements: Vec<ElementDef>,
}

impl Registry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `definition` and returns the registry for chaining.
    pub fn register(&mut self, definition: ElementDef) -> &mut Self {
        if let Some(existing) = self
            .elements
            .iter_mut()
            .find(|element| kebab_case(element.name) == kebab_case(definition.name))
        {
            *existing = definition;
        } else {
            self.elements.push(definition);
        }
        self
    }

    /// Every registered element.
    #[must_use]
    pub fn elements(&self) -> &[ElementDef] {
        &self.elements
    }

    /// Looks up an element by name, normalizing to kebab-case.
    #[must_use]
    pub fn element(&self, name: &str) -> Option<&ElementDef> {
        let wanted = kebab_case(name);
        self.elements
            .iter()
            .find(|element| kebab_case(element.name) == wanted)
    }

    /// Whether an element is registered.
    #[must_use]
    pub fn contains(&self, name: &str) -> bool {
        self.element(name).is_some()
    }

    /// Number of registered elements.
    #[must_use]
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// Whether the registry is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// The registry of RustUI's built-in widgets.
    #[must_use]
    pub fn builtin() -> Self {
        use ChildPolicy::{Elements, None as Leaf, Text};
        use ValueKind::{Boolean, Number, String};

        let mut registry = Self::new();
        registry
            .register(
                ElementDef::new("window")
                    .attribute("title", String)
                    .attribute("width", Number)
                    .attribute("height", Number)
                    .children(Elements),
            )
            .register(
                ElementDef::new("panel")
                    .attribute("padding", Number)
                    .attribute("background", String)
                    .attribute("border", String)
                    .attribute("radius", Number)
                    .children(Elements),
            )
            .register(
                ElementDef::new("column")
                    .attribute("spacing", Number)
                    .attribute("align", String)
                    .children(Elements),
            )
            .register(
                ElementDef::new("row")
                    .attribute("spacing", Number)
                    .attribute("align", String)
                    .children(Elements),
            )
            .register(ElementDef::new("stack").children(Elements))
            .register(
                ElementDef::new("sized-box")
                    .attribute("width", Number)
                    .attribute("height", Number)
                    .children(Elements),
            )
            .register(
                ElementDef::new("flex")
                    .attribute("direction", String)
                    .attribute("justify", String)
                    .attribute("align", String)
                    .attribute("spacing", Number)
                    .children(Elements),
            )
            .register(
                ElementDef::new("overlay")
                    .attribute("justify", String)
                    .attribute("align", String)
                    .attribute("inset", Number)
                    .attribute("scrim", String)
                    .children(Elements),
            )
            .register(
                ElementDef::new("popup")
                    .attribute("open", Boolean)
                    .attribute("above", Boolean)
                    .attribute("offset", Number)
                    .children(Elements),
            )
            .register(
                ElementDef::new("scroll-view")
                    .attribute("direction", String)
                    .attribute("scrollbar", Boolean)
                    .children(Elements),
            )
            .register(
                ElementDef::new("split-pane")
                    .attribute("direction", String)
                    .attribute("fraction", Number)
                    .attribute("divider", Number)
                    .attribute("min-first", Number)
                    .attribute("min-second", Number)
                    .attribute("resizable", Boolean)
                    .children(Elements),
            )
            .register(
                ElementDef::new("label")
                    .attribute("text", String)
                    .attribute("wrap", Boolean)
                    .attribute("size", Number)
                    .attribute("color", String)
                    .children(Text),
            )
            .register(
                ElementDef::new("button")
                    .attribute("label", String)
                    .attribute("enabled", Boolean)
                    .children(Text),
            )
            .register(
                ElementDef::new("text-input")
                    .attribute("placeholder", String)
                    .attribute("value", String)
                    .attribute("font-size", Number),
            )
            .register(
                ElementDef::new("list")
                    .attribute("spacing", Number)
                    .attribute("selected", Number)
                    .children(Elements),
            )
            .register(
                ElementDef::new("table")
                    .required("columns", Number)
                    .attribute("spacing", Number)
                    .attribute("header-rows", Number)
                    .children(Elements),
            )
            .register(
                ElementDef::new("tabs")
                    .attribute("titles", String)
                    .attribute("selected", Number)
                    .attribute("tab-height", Number)
                    .children(Elements),
            )
            .register(ElementDef::new("tree").children(Elements))
            .register(
                ElementDef::new("tree-node")
                    .required("label", String)
                    .attribute("expanded", Boolean)
                    .attribute("indent", Number)
                    .children(Elements),
            )
            .register(
                ElementDef::new("dialog")
                    .required("title", String)
                    .attribute("open", Boolean)
                    .attribute("width", Number)
                    .attribute("height", Number)
                    .children(Elements),
            )
            .register(
                ElementDef::new("menu")
                    .attribute("spacing", Number)
                    .children(Elements),
            )
            .register(
                ElementDef::new("menu-item")
                    .required("label", String)
                    .attribute("shortcut", String)
                    .attribute("enabled", Boolean),
            )
            .register(ElementDef::new("context-menu").children(Elements))
            .register(
                ElementDef::new("toolbar")
                    .attribute("spacing", Number)
                    .attribute("align", String)
                    .children(Elements),
            )
            .register(
                ElementDef::new("image")
                    .required("image", Number)
                    .attribute("fit", String)
                    .attribute("opacity", Number),
            )
            .register(
                ElementDef::new("media-placeholder")
                    .attribute("kind", String)
                    .attribute("width", Number)
                    .attribute("height", Number),
            )
            .register(
                ElementDef::new("virtual-list")
                    .required("stride", Number)
                    .required("count", Number)
                    .attribute("offset", Number),
            )
            .register(
                ElementDef::new("drop-target")
                    .attribute("accepts-text", Boolean)
                    .attribute("accepts-files", Boolean)
                    .children(Elements),
            )
            .register(
                ElementDef::new("open-write-editor")
                    .attribute("text", String)
                    .attribute("padding", Number)
                    .children(Leaf),
            );
        registry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kebab_case_converts_every_convention() {
        assert_eq!(kebab_case("TextInput"), "text-input");
        assert_eq!(kebab_case("text_input"), "text-input");
        assert_eq!(kebab_case("text-input"), "text-input");
        assert_eq!(kebab_case("paddingTop"), "padding-top");
        assert_eq!(kebab_case("XMLHttpRequest"), "xml-http-request");
        assert_eq!(kebab_case("A"), "a");
        assert_eq!(kebab_case("h1"), "h1");
        assert_eq!(kebab_case("already kebab"), "already-kebab");
        assert_eq!(kebab_case("__leading__"), "leading");
        assert_eq!(kebab_case("MiXeD--word"), "mi-xe-d-word");
        assert_eq!(kebab_case("État"), "état");
    }

    #[test]
    fn lookups_normalize_names() {
        let registry = Registry::builtin();
        for spelling in ["TextInput", "text_input", "text-input", "TEXT-INPUT"] {
            let element = registry.element(spelling).unwrap_or_else(|| panic!("{spelling}"));
            assert_eq!(element.name, "text-input");
        }
        assert!(registry.contains("SplitPane"));
        assert!(!registry.contains("mail-client"));
    }

    #[test]
    fn attributes_normalize_and_know_their_kind() {
        let registry = Registry::builtin();
        let label = registry.element("Label").expect("label");
        assert_eq!(
            label.attribute_named("Text").expect("text").kind,
            ValueKind::String
        );
        assert_eq!(label.attribute_named("Wrap").expect("wrap").kind, ValueKind::Boolean);
        let input = registry.element("text-input").expect("input");
        assert_eq!(
            input.attribute_named("font_size").expect("font size").kind,
            ValueKind::Number
        );
        assert!(input.attribute_named("missing").is_none());
    }

    #[test]
    fn every_typed_attribute_kind_accepts_deferred_bindings() {
        let binding = AttributeValue::parse("@user.name", false);
        assert!(ValueKind::String.accepts(&binding));
        assert!(ValueKind::Number.accepts(&binding));
        assert!(ValueKind::Boolean.accepts(&binding));
        assert!(ValueKind::Any.accepts(&binding));
    }

    #[test]
    fn value_kinds_accept_matching_values() {
        assert!(ValueKind::String.accepts(&AttributeValue::String("x".into())));
        assert!(!ValueKind::String.accepts(&AttributeValue::Number(1.0)));
        assert!(ValueKind::Number.accepts(&AttributeValue::Number(1.0)));
        assert!(ValueKind::Boolean.accepts(&AttributeValue::Boolean(true)));
        assert!(ValueKind::Any.accepts(&AttributeValue::Boolean(false)));
    }

    #[test]
    fn child_policies_describe_content() {
        let registry = Registry::builtin();
        assert!(registry.element("column").expect("column").children.allows_elements());
        assert!(registry.element("label").expect("label").children.allows_text());
        assert!(!registry.element("text-input").expect("input").children.allows_elements());
        assert!(ChildPolicy::Any.allows_text());
        assert!(ChildPolicy::Any.allows_elements());
    }

    #[test]
    fn every_registered_name_is_kebab_case() {
        let registry = Registry::builtin();
        assert!(registry.len() > 20);
        for element in registry.elements() {
            assert_eq!(element.name, kebab_case(element.name), "{}", element.name);
            for attribute in &element.attributes {
                assert_eq!(
                    attribute.name,
                    kebab_case(attribute.name),
                    "{} on {}",
                    attribute.name,
                    element.name
                );
            }
        }
    }

    #[test]
    fn custom_registry_definitions_and_lookups_normalize_aliases() {
        let mut registry = Registry::new();
        registry.register(
            ElementDef::new("CustomPanel")
                .attribute("backgroundColor", ValueKind::String),
        );
        let element = registry.element("custom_panel").expect("custom element");
        assert_eq!(element.attribute_named("background-color").unwrap().kind, ValueKind::String);
    }

    #[test]
    fn registering_the_same_element_replaces_it_by_normalized_name() {
        let mut registry = Registry::new();
        registry.register(ElementDef::new("box").attribute("a", ValueKind::String));
        registry.register(ElementDef::new("box").attribute("b", ValueKind::Number));
        assert_eq!(registry.len(), 1);
        assert!(registry.element("box").expect("box").attribute_named("a").is_none());
        assert!(registry.element("box").expect("box").attribute_named("b").is_some());
    }
}
