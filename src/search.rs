//! Case-insensitive matching over a note's text, for Ctrl+Shift+F.
//!
//! Text here is RichEdit's: UTF-16 with `\r` between paragraphs. Folding
//! case one code unit at a time keeps every offset valid in the original.

use zeroize::Zeroize;

use crate::secret;

const CR: u16 = b'\r' as u16;

/// Lowercases one UTF-16 code unit when its lowercase form is a single unit.
fn fold(unit: u16) -> u16 {
    match char::from_u32(unit as u32) {
        Some(c) => {
            let mut lower = c.to_lowercase();
            match (lower.next(), lower.next()) {
                (Some(l), None) if (l as u32) <= 0xFFFF => l as u16,
                _ => unit,
            }
        }
        // Half of a surrogate pair.
        None => unit,
    }
}

/// Every non-overlapping match of `needle` in `text`, as UTF-16 ranges,
/// up to `limit` of them.
pub fn find_all(text: &[u16], needle: &[u16], limit: usize) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    if needle.is_empty() || needle.len() > text.len() {
        return out;
    }
    let needle: Vec<u16> = needle.iter().map(|&u| fold(u)).collect();
    let mut i = 0;
    while i + needle.len() <= text.len() && out.len() < limit {
        if text[i..i + needle.len()].iter().zip(&needle).all(|(&t, &n)| fold(t) == n) {
            out.push((i as u32, (i + needle.len()) as u32));
            i += needle.len();
        } else {
            i += 1;
        }
    }
    out
}

/// The paragraph around a match, cut to about `max` units, split into the
/// text before the match, the match, and the text after it.
pub struct Snippet {
    pub before: String,
    pub hit: String,
    pub after: String,
}

pub fn snippet(text: &[u16], (start, end): (u32, u32), max: usize) -> Snippet {
    let (start, end) = (start as usize, end as usize);
    let line_start = text[..start].iter().rposition(|&c| c == CR).map_or(0, |i| i + 1);
    let line_end = text[end..].iter().position(|&c| c == CR).map_or(text.len(), |i| end + i);

    // Leave room for some context before the match, more after it.
    let room = max.saturating_sub(end - start);
    let lead = room / 3;
    let mut from = start.saturating_sub(lead).max(line_start);
    let to = (end + room - (start - from)).min(line_end);
    from = from.max(line_start);
    // Never start or end in the middle of a surrogate pair.
    let is_low = |i: usize| i < text.len() && (0xDC00..0xE000).contains(&text[i]);
    if is_low(from) && from > line_start {
        from -= 1;
    }
    let to = if is_low(to) { to + 1 } else { to };

    // Sized up front with room for an ellipsis, so nothing reallocates.
    let lead = secret::from_utf16(&text[from..start]);
    let mut before = String::with_capacity(lead.len() + 3);
    if from > line_start {
        before.push('\u{2026}');
    }
    before.push_str(lead.trim_start());
    let tail = secret::from_utf16(&text[end..to]);
    let mut after = String::with_capacity(tail.len() + 3);
    after.push_str(&tail);
    if to < line_end {
        after.push('\u{2026}');
    }
    Snippet {
        before,
        hit: secret::from_utf16(&text[start..end]).as_str().to_owned(),
        after,
    }
}

/// Snippets are note text.
impl Drop for Snippet {
    fn drop(&mut self) {
        self.before.zeroize();
        self.hit.zeroize();
        self.after.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn matches_ignore_case_and_dont_overlap() {
        assert_eq!(find_all(&w("Milk milk MILK"), &w("milk"), 10), vec![(0, 4), (5, 9), (10, 14)]);
        assert_eq!(find_all(&w("aaaa"), &w("aa"), 10), vec![(0, 2), (2, 4)]);
        assert_eq!(find_all(&w("Ärger ärger"), &w("ÄRGER"), 10), vec![(0, 5), (6, 11)]);
        assert!(find_all(&w("abc"), &w(""), 10).is_empty());
        assert!(find_all(&w("ab"), &w("abc"), 10).is_empty());
    }

    #[test]
    fn offsets_count_utf16_units() {
        // The emoji is two units, so "x" starts at 3.
        assert_eq!(find_all(&w("a😀x"), &w("X"), 10), vec![(3, 4)]);
    }

    #[test]
    fn limit_caps_results() {
        assert_eq!(find_all(&w("a a a a"), &w("a"), 2).len(), 2);
    }

    #[test]
    fn snippet_stays_on_the_matching_paragraph() {
        let text = w("first line\r  buy milk today\rlast");
        let hits = find_all(&text, &w("milk"), 1);
        let s = snippet(&text, hits[0], 80);
        assert_eq!((s.before.as_str(), s.hit.as_str(), s.after.as_str()), ("buy ", "milk", " today"));
    }

    #[test]
    fn long_paragraphs_get_cut_with_ellipses() {
        let long = format!("{}needle{}", "a".repeat(100), "b".repeat(100));
        let text = w(&long);
        let s = snippet(&text, find_all(&text, &w("needle"), 1)[0], 40);
        assert!(s.before.starts_with('\u{2026}'));
        assert!(s.after.ends_with('\u{2026}'));
        assert_eq!(s.hit, "needle");
        assert!(s.before.chars().count() + s.after.chars().count() <= 40);
    }
}
