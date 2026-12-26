//! Recursive-descent parser for the XML/HTML-inspired `.etui` grammar.
//!
//! Supported syntax:
//!
//! - opening tags `<column spacing="8">`
//! - closing tags `</column>`
//! - self-closing tags `<label text="Hi" />`
//! - attributes separated by whitespace, with double-quoted, single-quoted or
//!   bare values, or no value
//! - bare binding references `@name` / `@user.field`
//! - quoted-value escapes: `\\`, `\"`, `\\'`, `\n`, `\r` and `\t`
//! - comments `<!-- ... -->` and text content
//!
//! Whitespace, including newlines, is allowed between attributes, which makes
//! multiline attributes natural. Unknown escapes and missing separators are
//! diagnostics. The parser recovers from errors: it always
//! returns a [`Document`] plus every [`Error`] it found.

use std::fmt;

use crate::ast::{Attribute, AttributeValue, Comment, Document, Element, Node, Text};
use crate::span::Span;

/// A parse diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    /// What went wrong.
    pub message: String,
    /// Where it went wrong.
    pub span: Span,
}

impl Error {
    /// Creates an error.
    #[must_use]
    pub fn new(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span,
        }
    }

    /// One-based line and column of the error.
    #[must_use]
    pub fn line_column(&self, source: &str) -> (usize, usize) {
        self.span.line_column(source)
    }

    /// Renders the error with the offending source line and a caret underline.
    ///
    /// ```text
    /// error: mismatched closing tag: expected `</a>`, found `</b>`
    ///   --> 2:1
    ///    |
    ///  2 | </b>
    ///    | ^^^^
    /// ```
    #[must_use]
    pub fn render(&self, source: &str) -> String {
        let (line, column) = self.line_column(source);
        let line_text = source.lines().nth(line - 1).unwrap_or("");
        let line_start = source
            .split_inclusive('\n')
            .take(line - 1)
            .map(str::len)
            .sum::<usize>();
        let line_end = line_start + line_text.len();
        let start = self.span.start.clamp(line_start, line_end);
        let end = self.span.end.clamp(start, line_end);
        let skip = source
            .get(line_start..start)
            .map_or(0, |prefix| prefix.chars().count());
        let width = source
            .get(start..end)
            .map_or(0, |text| text.chars().count())
            .max(1);
        let caret = format!("{}{}", " ".repeat(skip), "^".repeat(width));
        let number_width = line.to_string().len();
        let gutter = " ".repeat(number_width);
        format!(
            "error: {}\n{gutter}  --> {line}:{column}\n{gutter}   |\n{line:>number_width$} | {line_text}\n{gutter}   | {caret}",
            self.message
        )
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.message)
    }
}

impl std::error::Error for Error {}

/// A parsed document together with any diagnostics.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParseResult {
    /// The recovered syntax tree.
    pub document: Document,
    /// Diagnostics in source order.
    pub errors: Vec<Error>,
}

impl ParseResult {
    /// Whether parsing produced no diagnostics.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Parses `.etui` source.
#[must_use]
pub fn parse(source: &str) -> ParseResult {
    Parser::new(source).parse()
}

struct Parser<'a> {
    source: &'a str,
    position: usize,
    errors: Vec<Error>,
}

impl<'a> Parser<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            position: 0,
            errors: Vec::new(),
        }
    }

    fn parse(mut self) -> ParseResult {
        let mut nodes = Vec::new();
        while !self.eof() {
            let before = self.position;
            if let Some(node) = self.parse_node() {
                nodes.push(node);
            }
            if self.position == before {
                self.bump();
            }
        }
        ParseResult {
            document: Document { nodes },
            errors: self.errors,
        }
    }

    fn eof(&self) -> bool {
        self.position >= self.source.len()
    }

    fn rest(&self) -> &'a str {
        &self.source[self.position..]
    }

    fn starts_with(&self, pattern: &str) -> bool {
        self.rest().starts_with(pattern)
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn bump(&mut self) {
        if let Some(character) = self.peek() {
            self.position += character.len_utf8();
        }
    }

    fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.bump();
        }
    }

    fn error(&mut self, message: impl Into<String>, span: Span) {
        self.errors.push(Error::new(message, span));
    }

    // -- nodes -------------------------------------------------------------

    fn parse_node(&mut self) -> Option<Node> {
        if self.starts_with("<!--") {
            return self.parse_comment().map(Node::Comment);
        }
        if self.starts_with("</") {
            let start = self.position;
            self.position += 2;
            let name = self.parse_name().unwrap_or_default();
            self.skip_whitespace();
            if self.starts_with(">") {
                self.position += 1;
            }
            self.error(
                format!("unexpected closing tag `</{name}>`"),
                Span::new(start, self.position),
            );
            return None;
        }
        if self.starts_with("<") {
            return self.parse_element().map(Node::Element);
        }
        self.parse_text().map(Node::Text)
    }

    fn parse_text(&mut self) -> Option<Text> {
        let start = self.position;
        while !self.eof() && !self.starts_with("<") {
            self.bump();
        }
        let span = Span::new(start, self.position);
        let text = span.text(self.source).to_string();
        if text.trim().is_empty() {
            None
        } else {
            Some(Text { text, span })
        }
    }

    fn parse_comment(&mut self) -> Option<Comment> {
        let start = self.position;
        self.position += "<!--".len();
        match self.rest().find("-->") {
            Some(index) => {
                let text_end = self.position + index;
                let text = self.source[self.position..text_end].to_string();
                self.position = text_end + "-->".len();
                Some(Comment {
                    text,
                    span: Span::new(start, self.position),
                })
            }
            None => {
                self.position = self.source.len();
                self.error("unterminated comment", Span::new(start, self.position));
                None
            }
        }
    }

    // -- elements ----------------------------------------------------------

    fn parse_element(&mut self) -> Option<Element> {
        let start = self.position;
        self.position += 1; // '<'
        let name_start = self.position;
        let Some(name) = self.parse_name() else {
            self.error("expected a tag name", Span::new(start, self.position));
            return None;
        };
        let name_span = Span::new(name_start, self.position);

        let mut attributes = Vec::new();
        loop {
            let before_whitespace = self.position;
            self.skip_whitespace();
            if self.eof() {
                self.error(
                    format!("unterminated tag `<{name}>`"),
                    Span::new(start, self.position),
                );
                return None;
            }
            if self.starts_with("/>") {
                self.position += 2;
                return Some(Element {
                    name,
                    name_span,
                    attributes,
                    children: Vec::new(),
                    self_closing: true,
                    span: Span::new(start, self.position),
                });
            }
            if self.starts_with(">") {
                self.position += 1;
                break;
            }
            let had_separator = self.position > before_whitespace;
            if !had_separator {
                self.error(
                    "attributes must be separated by whitespace",
                    Span::empty(self.position),
                );
            }
            let before = self.position;
            if let Some(attribute) = self.parse_attribute() {
                attributes.push(attribute);
            }
            if self.position == before {
                self.error(
                    "expected an attribute or the end of the tag",
                    Span::empty(self.position),
                );
                self.bump();
            }
        }

        let mut children = Vec::new();
        loop {
            if self.eof() {
                self.error(
                    format!("unclosed element `<{name}>`"),
                    Span::new(start, self.position),
                );
                break;
            }
            if self.starts_with("</") {
                let close_start = self.position;
                self.position += 2;
                let close_name = self.parse_name().unwrap_or_default();
                self.skip_whitespace();
                if self.starts_with(">") {
                    self.position += 1;
                } else {
                    self.error(
                        "expected `>` to end the closing tag",
                        Span::new(close_start, self.position),
                    );
                }
                if close_name != name {
                    self.error(
                        format!("mismatched closing tag: expected `</{name}>`, found `</{close_name}>`"),
                        Span::new(close_start, self.position),
                    );
                }
                break;
            }
            let before = self.position;
            if let Some(node) = self.parse_node() {
                children.push(node);
            }
            if self.position == before {
                self.bump();
            }
        }

        Some(Element {
            name,
            name_span,
            attributes,
            children,
            self_closing: false,
            span: Span::new(start, self.position),
        })
    }

    fn parse_attribute(&mut self) -> Option<Attribute> {
        let start = self.position;
        let name = self.parse_name()?;
        let name_span = Span::new(start, self.position);
        self.skip_whitespace();
        if !self.starts_with("=") {
            return Some(Attribute {
                name,
                name_span,
                value: None,
                value_span: None,
                span: name_span,
            });
        }
        self.position += 1;
        self.skip_whitespace();
        let (value, value_span) = self.parse_value()?;
        Some(Attribute {
            name,
            name_span,
            value: Some(value),
            value_span: Some(value_span),
            span: Span::new(start, self.position),
        })
    }

    fn parse_value(&mut self) -> Option<(AttributeValue, Span)> {
        let Some(first) = self.peek() else {
            self.error("expected an attribute value", Span::empty(self.position));
            return None;
        };
        if first == '"' || first == '\'' {
            let quote = first;
            let quote_start = self.position;
            self.bump();
            let mut value = String::new();
            loop {
                let Some(character) = self.peek() else {
                    self.error(
                        "unterminated attribute value",
                        Span::new(quote_start, self.position),
                    );
                    return None;
                };
                if character == quote {
                    self.bump();
                    break;
                }
                if character == '\\' {
                    let escape_start = self.position;
                    self.bump();
                    let Some(escaped) = self.peek() else {
                        self.error(
                            "unterminated escape sequence",
                            Span::new(escape_start, self.position),
                        );
                        return None;
                    };
                    self.bump();
                    match escaped {
                        '\\' => value.push('\\'),
                        '"' => value.push('"'),
                        '\'' => value.push('\''),
                        'n' => value.push('\n'),
                        'r' => value.push('\r'),
                        't' => value.push('\t'),
                        _ => {
                            self.error(
                                format!("unsupported escape sequence `\\{escaped}`"),
                                Span::new(escape_start, self.position),
                            );
                            value.push(escaped);
                        }
                    }
                } else {
                    value.push(character);
                    self.bump();
                }
            }
            Some((
                AttributeValue::parse(&value, true),
                Span::new(quote_start, self.position),
            ))
        } else {
            let start = self.position;
            while let Some(character) = self.peek() {
                if character.is_whitespace() || matches!(character, '>' | '/') {
                    break;
                }
                self.bump();
            }
            if start == self.position {
                self.error(
                    "expected an attribute value",
                    Span::empty(self.position),
                );
                None
            } else {
                let raw = &self.source[start..self.position];
                let value = AttributeValue::parse(raw, false);
                let span = Span::new(start, self.position);
                if raw.starts_with('@') && !matches!(value, AttributeValue::Binding(_)) {
                    self.error("malformed binding reference", span);
                }
                Some((value, span))
            }
        }
    }

    fn parse_name(&mut self) -> Option<String> {
        let start = self.position;
        while let Some(character) = self.peek() {
            if character.is_whitespace()
                || matches!(character, '<' | '>' | '/' | '=' | '"' | '\'')
            {
                break;
            }
            self.bump();
        }
        if start == self.position {
            None
        } else {
            Some(self.source[start..self.position].to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document(source: &str) -> Document {
        let result = parse(source);
        assert!(result.is_ok(), "unexpected errors: {:?}", result.errors);
        result.document
    }

    #[test]
    fn parses_nested_elements() {
        let document = document(
            r#"<window title="Main"><column><label text="Hi" /></column></window>"#,
        );
        let window = document.element("window").expect("window");
        assert_eq!(window.string("title"), Some("Main"));
        assert!(!window.self_closing);
        let column = window.elements().next().expect("column");
        let label = column.elements().next().expect("label");
        assert_eq!(label.name, "label");
        assert!(label.self_closing);
        assert!(document.element("missing").is_none());
    }

    #[test]
    fn parses_multiline_attributes() {
        let document = document(
            "<button\n    label=\"Send\"\n    enabled = \"false\"\n    primary\n/>",
        );
        let button = document.element("button").expect("button");
        assert_eq!(button.attributes.len(), 3);
        assert_eq!(button.string("label"), Some("Send"));
        assert_eq!(button.string("enabled"), Some("false"));
        assert_eq!(button.attribute("primary").expect("primary").value(), None);
        assert!(button.self_closing);
    }

    #[test]
    fn attributes_require_whitespace_separators() {
        let result = parse(r#"<a first="1"second="2" />"#);
        assert!(!result.is_ok());
        assert!(result.errors.iter().any(|error| error.message.contains("separated by whitespace")));
    }

    #[test]
    fn classifies_numbers_and_booleans() {
        let document = document(
            r#"<a int=12 float=-3.5 exp=1e2 yes=true no=false word=main quoted="42" nan=NaN inf=inf />"#,
        );
        let element = document.element("a").expect("a");
        assert_eq!(element.number("int"), Some(12.0));
        assert_eq!(element.number("float"), Some(-3.5));
        assert_eq!(element.number("exp"), Some(100.0));
        assert_eq!(element.boolean("yes"), Some(true));
        assert_eq!(element.boolean("no"), Some(false));
        assert_eq!(element.string("word"), Some("main"));
        assert_eq!(
            element.string("quoted"),
            Some("42"),
            "quoted numbers stay strings"
        );
        assert_eq!(element.string("nan"), Some("NaN"), "non-finite is a string");
        assert_eq!(element.string("inf"), Some("inf"));
        assert_eq!(element.number("word"), None);
        assert_eq!(element.boolean("int"), None);
        assert_eq!(element.string("int"), None);
    }

    #[test]
    fn quoted_booleans_are_strings() {
        let document = document(r#"<a flag="true" /><b flag=true />"#);
        assert_eq!(document.element("a").expect("a").string("flag"), Some("true"));
        assert_eq!(
            document.element("b").expect("b").boolean("flag"),
            Some(true)
        );
    }

    #[test]
    fn bare_bindings_are_typed_and_quoted_at_signs_stay_strings() {
        let document = document(r#"<a value=@user.name literal="@user.name" />"#);
        let element = document.element("a").expect("element");
        assert_eq!(
            element.attribute_value("value"),
            Some(&AttributeValue::Binding(crate::BindingRef {
                path: vec!["user".into(), "name".into()],
            }))
        );
        assert_eq!(element.string("literal"), Some("@user.name"));
    }

    #[test]
    fn malformed_bare_bindings_are_diagnosed() {
        for source in ["<a value=@ />", "<a value=@user..name />", "<a value=@1user />"] {
            let result = parse(source);
            assert!(
                result.errors.iter().any(|error| error.message.contains("malformed binding reference")),
                "source {source:?} should be rejected: {:?}", result.errors
            );
        }
    }

    #[test]
    fn parses_both_quote_styles() {
        let document = document("<a one='single' two=\"double\" />");
        let element = document.element("a").expect("a");
        assert_eq!(element.string("one"), Some("single"));
        assert_eq!(element.string("two"), Some("double"));
    }

    #[test]
    fn parses_quoted_escape_sequences() {
        let document = document(
            r#"<a double="say \"hello\"" single='it\'s' controls="line\nnext\t\\end" />"#,
        );
        let element = document.element("a").expect("element");
        assert_eq!(element.string("double"), Some("say \"hello\""));
        assert_eq!(element.string("single"), Some("it's"));
        assert_eq!(element.string("controls"), Some("line\nnext\t\\end"));
    }

    #[test]
    fn unsupported_escape_sequences_are_diagnosed() {
        let result = parse(r#"<a value="bad\q" />"#);
        assert!(!result.is_ok());
        assert!(result.errors[0].message.contains("unsupported escape sequence"));
    }

    #[test]
    fn parses_bare_values() {
        let document = document("<a width=100 count=3 />");
        let element = document.element("a").expect("a");
        assert_eq!(element.number("width"), Some(100.0));
        assert_eq!(element.number("count"), Some(3.0));
    }

    #[test]
    fn parses_comments() {
        let document = document("<!-- hello <not a tag> --><a />");
        assert_eq!(document.nodes.len(), 2);
        match &document.nodes[0] {
            Node::Comment(comment) => assert_eq!(comment.text, " hello <not a tag> "),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn parses_text_content() {
        let document = document("<label>hello world</label>");
        let label = document.element("label").expect("label");
        assert_eq!(label.text(), "hello world");
        assert!(matches!(&label.children[0], Node::Text(text) if text.text == "hello world"));
    }

    #[test]
    fn skips_whitespace_only_text() {
        let document = document("<column>\n    <a />\n    <b />\n</column>");
        let column = document.element("column").expect("column");
        assert_eq!(column.children.len(), 2, "only elements: {:?}", column.children);
        assert_eq!(column.elements().count(), 2);
    }

    #[test]
    fn spans_cover_the_source() {
        let source = "<a x=\"1\" />";
        let document = document(source);
        let element = document.element("a").expect("a");
        assert_eq!(element.span.text(source), source);
        assert_eq!(element.name_span.text(source), "a");
        let attribute = element.attribute("x").expect("x");
        assert_eq!(attribute.name_span.text(source), "x");
        assert_eq!(attribute.value_span.expect("value").text(source), "\"1\"");
        assert_eq!(attribute.span.text(source), "x=\"1\"");
    }

    #[test]
    fn reports_mismatched_closing_tags() {
        let result = parse("<a><b></a>");
        assert!(!result.is_ok());
        assert!(
            result.errors.iter().any(|error| error.message.contains("mismatched")),
            "errors: {:?}",
            result.errors
        );
        assert!(result.document.element("a").is_some(), "recovers");
    }

    #[test]
    fn reports_unterminated_comment() {
        let result = parse("<a /><!-- oops");
        assert!(!result.is_ok());
        assert!(result.errors[0].message.contains("unterminated comment"));
    }

    #[test]
    fn reports_unterminated_tag() {
        let result = parse("<a x=\"1\"");
        assert!(!result.is_ok());
        assert!(
            result.errors.iter().any(|error| error.message.contains("unterminated")),
            "errors: {:?}",
            result.errors
        );
    }

    #[test]
    fn reports_unclosed_element() {
        let result = parse("<a><b />");
        assert!(!result.is_ok());
        assert!(
            result.errors.iter().any(|error| error.message.contains("unclosed")),
            "errors: {:?}",
            result.errors
        );
    }

    #[test]
    fn reports_unterminated_attribute_value() {
        let result = parse("<a x=\"oops />");
        assert!(!result.is_ok());
        assert!(
            result.errors.iter().any(|error| error.message.contains("unterminated attribute")),
            "errors: {:?}",
            result.errors
        );
    }

    #[test]
    fn errors_report_line_and_column() {
        let source = "<a>\n  <b>\n</a>";
        let result = parse(source);
        let error = result
            .errors
            .iter()
            .find(|error| error.message.contains("mismatched"))
            .expect("mismatch error");
        assert_eq!(error.line_column(source), (3, 1));
    }

    #[test]
    fn diagnostics_render_with_a_source_excerpt() {
        let source = "<a>\n</b>\n";
        let result = parse(source);
        let error = result.errors.first().expect("an error");
        let rendered = error.render(source);
        assert!(rendered.starts_with("error: mismatched closing tag"), "{rendered}");
        assert!(rendered.contains("--> 2:1"), "{rendered}");
        assert!(rendered.contains("2 | </b>"), "{rendered}");
        assert!(rendered.contains("| ^^^^"), "{rendered}");
    }

    #[test]
    fn rendered_diagnostics_point_at_the_first_line_of_a_span() {
        let source = "<a x=\"oops />\n<b>";
        let result = parse(source);
        let error = result
            .errors
            .iter()
            .find(|error| error.message.contains("unterminated attribute"))
            .expect("an error");
        assert_eq!(error.line_column(source).0, 1);
        assert!(error.render(source).contains("1 | <a x=\"oops />"));
    }


    #[test]
    fn malformed_input_does_not_panic() {
        for input in ["", "<", "<panel", "<panel ", "<panel x=\">", "</>", "<a><b></a>", "<<<", "\0", "<panel label=\"\\u{ffff}\">"] {
            let _ = parse(input);
        }
    }
    #[test]
    fn unexpected_closing_tag_is_an_error() {
        let result = parse("</a>");
        assert!(!result.is_ok());
        assert!(result.errors[0].message.contains("unexpected closing tag"));
        assert!(result.document.nodes.is_empty());
    }

    #[test]
    fn empty_input_is_an_empty_document() {
        let result = parse("   \n  ");
        assert!(result.is_ok());
        assert!(result.document.is_empty());
        assert!(result.document.nodes.is_empty());
    }
}


