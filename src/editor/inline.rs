//! Inline markdown for the new editor (F31, HP-25). `looks` turns the parse of
//! a note into one flag byte per byte of the note. The renderer reads the
//! flags to pick a face for each run and to hide or dim the syntax marks.
//! HP-26 adds block syntax: headings, quotes, lists, tasks, rules and code.

use super::render::{BOLD, CODE, DIM, ITALIC, LINK, MARKER, STRIKE};
use crate::markdown::{self, Style};

/// The byte offset of each UTF-16 unit of `text`, and of its end, which is what the parse counts in.
pub fn byte_map(text: &str) -> Vec<usize> {
    let mut at = Vec::with_capacity(text.len() + 1);
    for (b, c) in text.char_indices() {
        for _ in 0..c.len_utf16() {
            at.push(b);
        }
    }
    at.push(text.len());
    at
}

/// The byte range and level (1 to 6) of each heading, so the renderer can size its lines.
pub fn heads(text: &str, doc: &markdown::Doc) -> Vec<(usize, usize, u8)> {
    let at = byte_map(text);
    let last = at.len() - 1;
    doc.spans
        .iter()
        .filter_map(|s| match s.style {
            Style::Heading(level) => Some((at[(s.start as usize).min(last)], at[(s.end as usize).min(last)], level)),
            _ => None,
        })
        .collect()
}

/// One flag byte per byte of `text`: BOLD, ITALIC, STRIKE, CODE and LINK where
/// those spans cover it, and MARKER on the `**`, `` ` ``, `[`, `](url)` and
/// similar syntax around them.
pub fn looks(text: &str, doc: &markdown::Doc) -> Vec<u8> {
    let at = byte_map(text);
    let range = |s: &markdown::Span| {
        let end = (s.end as usize).min(at.len() - 1);
        at[(s.start as usize).min(end)]..at[end]
    };
    let mut out = vec![0u8; text.len()];
    let mut add = |s: &markdown::Span, flag: u8| {
        for b in &mut out[range(s)] {
            *b |= flag;
        }
    };
    for s in &doc.spans {
        match s.style {
            Style::Bold | Style::Heading(_) => add(s, BOLD),
            Style::Italic | Style::Quote => add(s, ITALIC),
            Style::Strike => add(s, STRIKE),
            Style::Code | Style::CodeBlock => add(s, CODE),
            Style::Link => add(s, LINK),
            // A finished task's text, a list bullet and a rule draw dimmed.
            Style::TaskDone => add(s, STRIKE | DIM),
            Style::Bullet | Style::Rule => add(s, DIM),
            _ => {}
        }
    }
    // Syntax the parser marks to always show, dimmed: quote arrows and code fences.
    for d in doc.spans.iter().filter(|s| s.style == Style::Dim) {
        let inside = |s: &markdown::Span| matches!(s.style, Style::Quote | Style::CodeBlock) && s.start <= d.start && d.end <= s.end;
        if doc.spans.iter().any(inside) {
            add(d, DIM);
        }
    }
    // Syntax the parser marks to hide: `**`, backticks, link brackets, heading
    // hashes and the bullet of a task.
    for m in doc.spans.iter().filter(|s| s.style == Style::Marker) {
        add(m, MARKER);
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
    fn nested_styles_add_up() {
        let t = "***both***";
        assert_eq!(of(t, "both"), [BOLD | ITALIC; 4]);
        assert_eq!(flags("plain"), [0; 5]);
    }

    #[test]
    fn heads_give_each_heading_its_level_in_bytes() {
        let t = "é\n## Title\nbody\n# Big";
        let h = heads(t, &markdown::parse(t));
        assert_eq!(h.iter().map(|x| x.2).collect::<Vec<_>>(), [2, 1]);
        assert_eq!(&t[h[0].0..h[0].1], "## Title");
        assert_eq!(&t[h[1].0..h[1].1], "# Big");
    }

    #[test]
    fn headings_are_bold_with_hidden_hashes() {
        let t = "## Title\nbody";
        assert_eq!(of(t, "## "), [BOLD | MARKER; 3]);
        assert_eq!(of(t, "Title"), [BOLD; 5]);
        assert_eq!(of(t, "body"), [0; 4]);
    }

    #[test]
    fn quotes_lists_and_rules() {
        let q = "> said";
        assert_eq!(of(q, "> "), [ITALIC | DIM; 2]);
        assert_eq!(of(q, "said"), [ITALIC; 4]);
        assert_eq!(of("- one\n1. two", "- "), [DIM; 2]);
        assert_eq!(of("1. two", "1. "), [DIM; 3]);
        assert_eq!(of("a\n\n---\n\nb", "---"), [DIM; 3]);
    }

    #[test]
    fn tasks_hide_the_bullet_and_strike_finished_text() {
        let t = "- [ ] open\n- [x] done";
        assert_eq!(flags(t)[..2], [MARKER; 2]);
        assert_eq!(of(t, "[ ]"), [0; 3]);
        assert_eq!(of(t, "open"), [0; 4]);
        assert_eq!(of(t, "done"), [STRIKE | DIM; 4]);
    }

    #[test]
    fn fenced_code_is_monospace_with_dim_fences() {
        let t = "```rust\nlet x;\n```";
        assert_eq!(of(t, "let x;"), [CODE; 6]);
        assert_eq!(of(t, "```rust"), [CODE | DIM; 7]);
        assert_eq!(flags(t).last(), Some(&(CODE | DIM)));
    }

    #[test]
    fn offsets_follow_multibyte_text() {
        let t = "é😀 **b**";
        let at = t.find("**").unwrap();
        assert_eq!(flags(t)[at], BOLD | MARKER);
        assert_eq!(flags(t)[..at], vec![0; at]);
    }
}
