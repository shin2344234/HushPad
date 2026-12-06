//! Case-insensitive matching over a note's text, for Ctrl+Shift+F.
//!
//! Text here is the editor's: UTF-16 with `\r` between paragraphs. Folding
//! case one code unit at a time keeps every offset valid in the original.

use std::collections::HashSet;

use zeroize::Zeroize;

use crate::secret;
use crate::vault::{LibraryEntry, Shelf};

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

/// The shelves and notes the library panel keeps for `query`, as id sets. A note
/// stays when its name or its text has the query, or a shelf above it has the
/// query in its name. A shelf stays when its name has the query, when it sits in
/// such a shelf, or when it holds a kept note. `text_has` is asked only for a
/// note whose name and shelves did not match, so a note with its own password,
/// which it answers false for, matches by name alone.
pub fn library_filter(
    shelves: &[Shelf],
    entries: &[LibraryEntry],
    query: &str,
    mut text_has: impl FnMut(&str) -> bool,
) -> (HashSet<String>, HashSet<String>) {
    let q = query.trim().to_lowercase();
    let has = |name: &str| name.to_lowercase().contains(&q);
    // A shelf and every shelf above it, nearest first. A damaged index that loops stops at 64.
    let chain = |start: Option<&str>| {
        let mut out: Vec<&Shelf> = Vec::new();
        let mut at = start;
        while let Some(shelf) = at.and_then(|id| shelves.iter().find(|s| s.id == id)) {
            if out.len() >= 64 {
                break;
            }
            out.push(shelf);
            at = shelf.parent.as_deref();
        }
        out
    };
    let mut keep_shelves = HashSet::new();
    let mut keep_notes = HashSet::new();
    for shelf in shelves {
        let above = chain(Some(&shelf.id));
        if above.iter().any(|s| has(&s.name)) {
            keep_shelves.insert(shelf.id.clone());
        }
    }
    for note in entries {
        let above = chain(note.shelf.as_deref());
        if has(&note.name) || above.iter().any(|s| has(&s.name)) || text_has(&note.id) {
            keep_notes.insert(note.id.clone());
            for s in above {
                keep_shelves.insert(s.id.clone());
            }
        }
    }
    (keep_shelves, keep_notes)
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

    #[test]
    fn library_filter_matches_names_shelves_and_text() {
        let shelf = |id: &str, name: &str, parent: Option<&str>| Shelf {
            id: id.into(),
            name: name.into(),
            parent: parent.map(String::from),
        };
        let note = |id: &str, name: &str, shelf: Option<&str>| LibraryEntry {
            id: id.into(),
            name: name.into(),
            shelf: shelf.map(String::from),
            date: 0,
        };
        let shelves = [shelf("a", "Work", None), shelf("b", "Deep", Some("a")), shelf("c", "Home", None)];
        let notes = [note("1", "Plans", Some("b")), note("2", "Budget", Some("c")), note("3", "Sealed", None)];
        let ids = |s: HashSet<String>| {
            let mut v: Vec<String> = s.into_iter().collect();
            v.sort();
            v.join(",")
        };
        // A name match keeps the note and the shelves above it.
        let (s, n) = library_filter(&shelves, &notes, "plan", |_| false);
        assert_eq!((ids(s), ids(n)), ("a,b".to_string(), "1".to_string()));
        // A shelf name keeps what is under it.
        let (s, n) = library_filter(&shelves, &notes, "WORK", |_| false);
        assert_eq!((ids(s), ids(n)), ("a,b".to_string(), "1".to_string()));
        // Text matches only where the closure says so, and a closure answer of false (a locked note) means name only.
        let (s, n) = library_filter(&shelves, &notes, "milk", |id| id == "2");
        assert_eq!((ids(s), ids(n)), ("c".to_string(), "2".to_string()));
        let (s, n) = library_filter(&shelves, &notes, "milk", |_| false);
        assert!(s.is_empty() && n.is_empty());
        // The text is not read for a note whose name matched.
        let mut asked = Vec::new();
        library_filter(&shelves, &notes, "budget", |id| {
            asked.push(id.to_string());
            false
        });
        assert_eq!(asked, vec!["1".to_string(), "3".to_string()]);
    }
}
