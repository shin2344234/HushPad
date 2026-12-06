//! Inline markdown for the new editor (F31, HP-25). `looks` turns the parse of
//! a note into one flag byte per byte of the note. The renderer reads the
//! flags to pick a face for each run and to hide or dim the syntax marks.
//! Block syntax (headings, quotes, lists) is left alone until HP-26.

// Nothing calls this until the editor control is switched on (HP-32).
#![allow(dead_code)]

use super::render::{BOLD, CODE, ITALIC, LINK, MARKER, STRIKE};
use crate::markdown::{self, Style};

/// One flag byte per byte of `text`: BOLD, ITALIC, STRIKE, CODE and LINK where
/// those spans cover it, and MARKER on the `**`, `` ` ``, `[`, `](url)` and
/// similar syntax around them.
pub fn looks(text: &str, doc: &markdown::Doc) -> Vec<u8> {
    // The byte offset of each UTF-16 unit, which is what the parse counts in.
    let mut at = Vec::with_capacity(text.len() + 1);
    for (b, c) in text.char_indices() {
        for _ in 0..c.len_utf16() {
            at.push(b);
        }
    }
    at.push(text.len());
    let range = |s: &markdown::Span| {
        let end = (s.end as usize).min(at.len() - 1);
        at[(s.start as usize).min(end)]..at[end]
    };
    let bit = |style: Style| match style {
        Style::Bold => BOLD,
        Style::Italic => ITALIC,
        Style::Strike => STRIKE,
        Style::Code => CODE,
        Style::Link => LINK,
        _ => 0,
    };
    let mut out = vec![0u8; text.len()];
    for s in &doc.spans {
        let flag = bit(s.style);
        if flag != 0 {
            for b in &mut out[range(s)] {
                *b |= flag;
            }
        }
    }
    // A mark belongs to inline syntax when an inline span holds it, or it sits
    // against a link's label. Heading hashes and task bullets stay as they are.
    for m in doc.spans.iter().filter(|s| s.style == Style::Marker) {
        let inline = doc.spans.iter().any(|s| match s.style {
            Style::Bold | Style::Italic | Style::Strike | Style::Code => s.start <= m.start && m.end <= s.end,
            Style::Link => s.start == m.end || s.end == m.start,
            _ => false,
        });
        if inline {
            for b in &mut out[range(m)] {
                *b |= MARKER;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags(text: &str) -> Vec<u8> {
        looks(text, &markdown::parse(text))
    }

    /// The flags of the first occurrence of `part` in `text`.
    fn of(text: &str, part: &str) -> Vec<u8> {
        let at = text.find(part).unwrap();
        flags(text)[at..at + part.len()].to_vec()
    }

    #[test]
    fn marks_each_inline_style_and_its_syntax() {
        let t = "a **b** _i_ ~~s~~ `c` [l](http://u) z";
        assert_eq!(of(t, "**"), [BOLD | MARKER; 2]);
        assert_eq!(of(t, "b"), [BOLD]);
        assert_eq!(of(t, "_"), [ITALIC | MARKER]);
        assert_eq!(of(t, "i"), [ITALIC]);
        assert_eq!(of(t, "~~"), [STRIKE | MARKER; 2]);
        assert_eq!(of(t, "s"), [STRIKE]);
        assert_eq!(of(t, "`"), [CODE | MARKER]);
        assert_eq!(of(t, "c"), [CODE]);
        assert_eq!(of(t, "["), [MARKER]);
        assert_eq!(of(t, "l"), [LINK]);
        assert_eq!(of(t, "](http://u)"), [MARKER; 11]);
        assert_eq!(of(t, "a"), [0]);
        assert_eq!(of(t, "z"), [0]);
    }

    #[test]
    fn nested_styles_add_up_and_block_syntax_is_left_alone() {
        let t = "***both***";
        assert_eq!(of(t, "both"), [BOLD | ITALIC; 4]);
        assert_eq!(flags("# **h**")[0], 0, "heading hashes are not inline syntax");
        assert_eq!(of("- [x] t", "- "), [0, 0]);
        assert_eq!(flags("plain"), [0; 5]);
    }

    #[test]
    fn offsets_follow_multibyte_text() {
        let t = "é😀 **b**";
        let at = t.find("**").unwrap();
        assert_eq!(flags(t)[at], BOLD | MARKER);
        assert_eq!(flags(t)[..at], vec![0; at]);
    }
}
