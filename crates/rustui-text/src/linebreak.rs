//! Paragraph splitting and greedy line wrapping with Unicode break
//! opportunities (UAX #14 via `unicode-linebreak`).
//!
//! ```no_run
//! use rustui_text::linebreak;
//! let lines = linebreak::wrap("hello world", Some(50.0), |range| range.len() as f32 * 10.0);
//! assert_eq!(lines.len(), 2);
//! ```

use std::ops::Range;

use unicode_linebreak::BreakOpportunity;

/// Splits `text` into paragraph ranges at mandatory breaks.
///
/// The line terminator is excluded from each range. A trailing newline
/// produces a final empty paragraph, matching editor conventions.
#[must_use]
pub fn paragraphs(text: &str) -> Vec<Range<usize>> {
    let mut breaks: Vec<usize> = unicode_linebreak::linebreaks(text)
        .filter(|(_, opportunity)| matches!(opportunity, BreakOpportunity::Mandatory))
        .map(|(at, _)| at)
        .collect();
    if breaks.last() != Some(&text.len()) {
        breaks.push(text.len());
    }
    let mut ranges = Vec::with_capacity(breaks.len());
    let mut start = 0;
    for at in breaks {
        ranges.push(start..trim_end(text, start, at));
        start = at;
    }
    if text.ends_with('\n') || text.ends_with('\r') {
        ranges.push(text.len()..text.len());
    }
    ranges
}

/// Greedy line wrapping.
///
/// `measure` returns the width of a byte range. With no `max_width` each
/// paragraph is one line. Lines never break inside a grapheme when a break
/// opportunity fits; when a single word is too long it is broken at the
/// furthest character boundary that fits.
pub fn wrap(
    text: &str,
    max_width: Option<f32>,
    mut measure: impl FnMut(Range<usize>) -> f32,
) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    for paragraph in paragraphs(text) {
        if paragraph.is_empty() {
            lines.push(paragraph);
            continue;
        }
        match max_width {
            None => lines.push(paragraph),
            Some(max) => wrap_paragraph(text, paragraph, max, &mut measure, &mut lines),
        }
    }
    lines
}

fn wrap_paragraph(
    text: &str,
    paragraph: Range<usize>,
    max: f32,
    measure: &mut impl FnMut(Range<usize>) -> f32,
    lines: &mut Vec<Range<usize>>,
) {
    let slice = &text[paragraph.clone()];
    let mut line_start = paragraph.start;
    let mut last_break: Option<usize> = None;
    for (offset, opportunity) in unicode_linebreak::linebreaks(slice) {
        let at = paragraph.start + offset;
        while line_start < at && measure(line_start..at) > max {
            let break_at = last_break
                .take()
                .filter(|&b| b > line_start && b < at)
                .unwrap_or_else(|| emergency_break(text, line_start, at, max, measure));
            lines.push(line_start..break_at);
            line_start = break_at;
        }
        if matches!(opportunity, BreakOpportunity::Mandatory) {
            break;
        }
        last_break = Some(at);
    }
    if line_start < paragraph.end {
        lines.push(line_start..paragraph.end);
    }
}

fn emergency_break(
    text: &str,
    start: usize,
    end: usize,
    max: f32,
    measure: &mut impl FnMut(Range<usize>) -> f32,
) -> usize {
    let mut best = None;
    let mut first = None;
    for (offset, _) in text[start..end].char_indices() {
        let boundary = start + offset;
        if boundary == start {
            continue;
        }
        first.get_or_insert(boundary);
        if measure(start..boundary) <= max {
            best = Some(boundary);
        } else {
            break;
        }
    }
    best.or(first).unwrap_or(end)
}

fn trim_end(text: &str, start: usize, end: usize) -> usize {
    let mut end = end.max(start);
    while end > start {
        let previous = text[..end].chars().next_back().map_or(0, char::len_utf8);
        if text.as_bytes()[end - 1] == b'\n' || text.as_bytes()[end - 1] == b'\r' {
            end -= previous;
        } else {
            break;
        }
    }
    end
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ten_per_char(range: Range<usize>) -> f32 {
        range.len() as f32 * 10.0
    }

    #[test]
    fn paragraphs_split_on_newlines() {
        assert_eq!(paragraphs("a\nb\r\nc"), vec![0..1, 2..3, 5..6]);
    }

    #[test]
    fn trailing_newline_adds_an_empty_paragraph() {
        assert_eq!(paragraphs("a\n"), vec![0..1, 2..2]);
        assert_eq!(paragraphs("a"), vec![0..1]);
    }

    #[test]
    fn wraps_at_spaces() {
        let lines = wrap("hello world", Some(80.0), ten_per_char);
        assert_eq!(lines, vec![0..6, 6..11]);
    }

    #[test]
    fn no_limit_keeps_paragraphs_whole() {
        let lines = wrap("hello world", None, ten_per_char);
        assert_eq!(lines, vec![0..11]);
    }

    #[test]
    fn long_words_break_at_a_fitting_boundary() {
        let lines = wrap("abcdefghij", Some(45.0), ten_per_char);
        assert_eq!(lines, vec![0..4, 4..8, 8..10]);
    }

    #[test]
    fn newlines_are_hard_breaks() {
        let lines = wrap("aa\nbb", Some(1000.0), ten_per_char);
        assert_eq!(lines, vec![0..2, 3..5]);
    }

    #[test]
    fn empty_text_is_one_empty_line() {
        assert_eq!(wrap("", Some(10.0), ten_per_char), vec![0..0]);
    }
}
