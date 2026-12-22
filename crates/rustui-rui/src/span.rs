//! Byte spans into a source file.

use std::ops::Range;

/// A half-open byte range in a source string.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Span {
    /// First byte.
    pub start: usize,
    /// One past the last byte.
    pub end: usize,
}

impl Span {
    /// A span from `start` to `end`.
    #[must_use]
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// An empty span at `at`.
    #[must_use]
    pub const fn empty(at: usize) -> Self {
        Self { start: at, end: at }
    }

    /// Length in bytes.
    #[must_use]
    pub const fn len(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Whether the span covers no bytes.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.start >= self.end
    }

    /// The covered source text, or `""` when out of range.
    #[must_use]
    pub fn text(self, source: &str) -> &str {
        source.get(self.start..self.end).unwrap_or("")
    }

    /// One-based line and character column of the span's start.
    #[must_use]
    pub fn line_column(self, source: &str) -> (usize, usize) {
        let before = &source[..self.start.min(source.len())];
        let line = before.matches('\n').count() + 1;
        let column = before
            .rsplit('\n')
            .next()
            .map_or(1, |line| line.chars().count() + 1);
        (line, column)
    }
}

impl From<Range<usize>> for Span {
    fn from(range: Range<usize>) -> Self {
        Self::new(range.start, range.end)
    }
}

impl From<Span> for Range<usize> {
    fn from(span: Span) -> Self {
        span.start..span.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slices_text() {
        let span = Span::new(2, 5);
        assert_eq!(span.text("abcdef"), "cde");
        assert_eq!(span.len(), 3);
        assert!(!span.is_empty());
        assert!(Span::empty(2).is_empty());
        assert_eq!(Span::new(9, 20).text("abc"), "", "out of range is empty");
    }

    #[test]
    fn reports_line_and_column() {
        let source = "one\ntwo\nthree";
        assert_eq!(Span::empty(0).line_column(source), (1, 1));
        assert_eq!(Span::new(4, 7).line_column(source), (2, 1));
        assert_eq!(Span::new(9, 12).line_column(source), (3, 2));
    }

    #[test]
    fn converts_to_and_from_ranges() {
        let span: Span = (1..3).into();
        assert_eq!(span, Span::new(1, 3));
        let range: Range<usize> = span.into();
        assert_eq!(range, 1..3);
    }
}
