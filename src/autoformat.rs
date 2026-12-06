//! Markdown the editor writes for you: list and table continuation on Enter,
//! cell and indent moves on Tab, and formatting shortcuts.
//!
//! Every function takes the note as UTF-16 with `\r` between paragraphs, the
//! way the editor stores it, and returns the edit to make. Positions are UTF-16.

#[derive(Debug, PartialEq, Eq)]
pub struct Edit {
    /// Replace `[start, end)` with `insert`.
    pub start: u32,
    pub end: u32,
    pub insert: String,
    /// Selection to set afterwards, in positions after the edit.
    pub select: (u32, u32),
}

impl Edit {
    fn replace(start: usize, end: usize, insert: impl Into<String>, select: (usize, usize)) -> Self {
        Self {
            start: start as u32,
            end: end as u32,
            insert: insert.into(),
            select: (select.0 as u32, select.1 as u32),
        }
    }

    fn caret_only(start: usize, end: usize) -> Self {
        Self::replace(start, start, "", (start, end))
    }
}

const CR: u16 = b'\r' as u16;

fn u16len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Start and end of the paragraph holding `pos`, the end being its `\r` or the text end.
fn line_at(text: &[u16], pos: usize) -> (usize, usize) {
    let pos = pos.min(text.len());
    let start = text[..pos].iter().rposition(|&c| c == CR).map_or(0, |i| i + 1);
    let end = text[pos..].iter().position(|&c| c == CR).map_or(text.len(), |i| pos + i);
    (start, end)
}

fn line_text(text: &[u16], (s, e): (usize, usize)) -> String {
    String::from_utf16_lossy(&text[s..e])
}

fn next_line(text: &[u16], (_, e): (usize, usize)) -> Option<(usize, usize)> {
    (e < text.len()).then(|| line_at(text, e + 1))
}

fn prev_line(text: &[u16], (s, _): (usize, usize)) -> Option<(usize, usize)> {
    (s > 0).then(|| line_at(text, s - 1))
}

fn indent_of(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

fn is_fence(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("```") || t.starts_with("~~~")
}

fn fences_in(text: &[u16]) -> usize {
    crate::secret::from_utf16(text).split('\r').filter(|l| is_fence(l)).count()
}

struct ListPrefix {
    indent: String,
    /// The marker for the next item: same bullet, or the next number.
    next_marker: String,
    task: bool,
    /// Width of the marker plus its space, the indent a nested item needs.
    marker_width: usize,
    /// Length of the whole prefix, task box included.
    len: usize,
}

fn list_prefix(line: &str) -> Option<ListPrefix> {
    let indent = indent_of(line);
    let rest = &line[indent.len()..];
    let bytes = rest.as_bytes();
    let (marker_len, next_marker) = match bytes.first()? {
        b'-' | b'*' | b'+' => (1, rest[..1].to_string()),
        b'0'..=b'9' => {
            let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
            let delim = *bytes.get(digits)?;
            if digits > 9 || !matches!(delim, b'.' | b')') {
                return None;
            }
            let n: u64 = rest[..digits].parse().ok()?;
            (digits + 1, format!("{}{}", n + 1, delim as char))
        }
        _ => return None,
    };
    if bytes.get(marker_len) != Some(&b' ') {
        return None;
    }
    let mut len = indent.len() + marker_len + 1;
    let after = &rest[marker_len + 1..];
    let task = ["[ ] ", "[x] ", "[X] "].iter().any(|t| after.starts_with(t));
    if task {
        len += 4;
    }
    Some(ListPrefix {
        indent: indent.to_string(),
        next_marker,
        task,
        marker_width: marker_len + 1,
        len,
    })
}

/// The `> ` run at the start of a quoted line.
fn quote_prefix(line: &str) -> Option<&str> {
    let indent = indent_of(line).len();
    let mut end = indent;
    let bytes = line.as_bytes();
    while bytes.get(end) == Some(&b'>') {
        end += 1;
        if bytes.get(end) == Some(&b' ') {
            end += 1;
        }
    }
    (end > indent).then(|| &line[..end])
}

fn is_table_row(line: &str) -> bool {
    line.trim_start().starts_with('|')
}

fn is_delimiter_row(line: &str) -> bool {
    let t = line.trim();
    is_table_row(t) && t.contains('-') && t.chars().all(|c| matches!(c, '|' | ':' | '-' | ' '))
}

/// Byte ranges between the pipes of a table row, honoring `\|`.
fn cell_segments(line: &str) -> Vec<(usize, usize)> {
    let bytes = line.as_bytes();
    let mut pipes = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            b'|' => pipes.push(i),
            _ => {}
        }
        i += 1;
    }
    let mut segs: Vec<(usize, usize)> = pipes.windows(2).map(|w| (w[0] + 1, w[1])).collect();
    // A row may omit its closing pipe.
    if let Some(&last) = pipes.last()
        && !line[last + 1..].trim().is_empty()
    {
        segs.push((last + 1, line.len()));
    }
    segs
}

/// Where the caret goes for a cell: its text selected, or inside the blanks.
fn cell_target(line: &str, (a, b): (usize, usize)) -> (usize, usize) {
    let cell = &line[a..b];
    let lead = cell.len() - cell.trim_start().len();
    let content = cell.trim();
    if content.is_empty() {
        // One character in, so a multi-byte blank is never split.
        let at = (a + cell.chars().next().map_or(0, char::len_utf8)).min(b);
        (at, at)
    } else {
        (a + lead, a + lead + content.len())
    }
}

/// UTF-16 offset of byte offset `byte` in `line`.
fn col(line: &str, byte: usize) -> usize {
    u16len(&line[..byte])
}

fn new_row(indent: &str, cells: usize) -> String {
    format!("{indent}|{}", "  |".repeat(cells.max(1)))
}

pub fn on_enter(text: &[u16], (sel_start, sel_end): (u32, u32), shift: bool) -> Option<Edit> {
    let (s, e) = (sel_start as usize, sel_end as usize);
    if shift {
        // A plain paragraph break, since markdown doesn't know a soft
        // line break character.
        return Some(Edit::replace(s, e, "\r", (s + 1, s + 1)));
    }
    if s != e {
        return None;
    }
    let pos = s;
    let line_range = line_at(text, pos);
    let (ls, le) = line_range;
    let line = line_text(text, line_range);
    let at_end = String::from_utf16_lossy(&text[pos..le]).trim().is_empty();

    // Inside a fenced code block: keep the indentation, nothing else.
    if fences_in(&text[..ls]) % 2 == 1 {
        if is_fence(&line) {
            return None;
        }
        let indent = indent_of(&line);
        let caret = pos + 1 + u16len(indent);
        return Some(Edit::replace(pos, pos, format!("\r{indent}"), (caret, caret)));
    }

    // An opening fence with no closing one: add it.
    if is_fence(&line) && at_end && fences_in(text) % 2 == 1 {
        let indent = indent_of(&line);
        let t = line.trim_start();
        let fence: String = t.chars().take_while(|&c| c == t.chars().next().unwrap_or('`')).collect();
        let caret = le + 1 + u16len(indent);
        return Some(Edit::replace(le, le, format!("\r{indent}\r{indent}{fence}"), (caret, caret)));
    }

    // Enter anywhere in a row adds a row instead of splitting this one.
    if is_table_row(&line) {
        let indent = indent_of(&line);
        let segs = cell_segments(&line);
        let empty = !is_delimiter_row(&line) && segs.iter().all(|&(a, b)| line[a..b].trim().is_empty());
        if empty {
            return Some(leave_block(line_range));
        }
        // From the header, the new row goes below the delimiter row.
        let after = match next_line(text, line_range) {
            Some(next) if is_delimiter_row(&line_text(text, next)) => next.1,
            _ => le,
        };
        // From the end of the row, start the new one in its first cell.
        // Otherwise land in the same column. Each blank cell is "  |".
        let last_pipe = line.rfind('|').map_or(ls, |b| ls + col(&line, b));
        let column = if pos > last_pipe {
            0
        } else {
            segs.iter()
                .rposition(|&(a, _)| ls + col(&line, a) <= pos)
                .unwrap_or(0)
                .min(segs.len().saturating_sub(1))
        };
        let row = new_row(indent, segs.len());
        let caret = after + 1 + u16len(indent) + 2 + 3 * column;
        return Some(Edit::replace(after, after, format!("\r{row}"), (caret, caret)));
    }

    if let Some(p) = list_prefix(&line)
        && pos >= ls + u16len(&line[..p.len])
    {
        if line[p.len..].trim().is_empty() && at_end {
            // Enter on an empty item: outdent a nested item, end a top-level list.
            if !p.indent.is_empty() {
                return outdent(ls, &line, p.marker_width, (pos, pos));
            }
            return Some(leave_block(line_range));
        }
        let next = format!("{}{} {}", p.indent, p.next_marker, if p.task { "[ ] " } else { "" });
        let caret = pos + 1 + u16len(&next);
        return Some(Edit::replace(pos, pos, format!("\r{next}"), (caret, caret)));
    }

    if let Some(prefix) = quote_prefix(&line)
        && pos >= ls + u16len(prefix)
    {
        if line[prefix.len()..].trim().is_empty() && at_end {
            return Some(leave_block(line_range));
        }
        let caret = pos + 1 + u16len(prefix);
        return Some(Edit::replace(pos, pos, format!("\r{prefix}"), (caret, caret)));
    }
    None
}

/// Replaces an empty row, item or quote line with a blank line and puts the
/// caret on a fresh line under it. Markdown needs that blank line: text typed
/// straight under a table, list or quote would join it.
fn leave_block((ls, le): (usize, usize)) -> Edit {
    Edit::replace(ls, le, "\r", (ls + 1, ls + 1))
}

/// Removes up to `width` leading spaces, or one leading tab.
fn outdent(ls: usize, line: &str, width: usize, (s, e): (usize, usize)) -> Option<Edit> {
    let spaces = line.bytes().take_while(|&b| b == b' ').count().min(width);
    let n = if spaces == 0 && line.starts_with('\t') { 1 } else { spaces };
    if n == 0 {
        return Some(Edit::caret_only(s, e));
    }
    Some(Edit::replace(ls, ls + n, "", (s.saturating_sub(n).max(ls), e.saturating_sub(n).max(ls))))
}

pub fn on_tab(text: &[u16], (sel_start, sel_end): (u32, u32), shift: bool) -> Option<Edit> {
    let (s, e) = (sel_start as usize, sel_end as usize);
    let line_range = line_at(text, s);
    let (ls, le) = line_range;
    if e > le {
        // Multi-line selections keep the editor's own Tab.
        return None;
    }
    let line = line_text(text, line_range);

    if is_table_row(&line) && !is_delimiter_row(&line) {
        return Some(table_tab(text, line_range, &line, s, shift));
    }

    if let Some(p) = list_prefix(&line) {
        if shift {
            return outdent(ls, &line, p.marker_width, (s, e));
        }
        let pad = " ".repeat(p.marker_width);
        return Some(Edit::replace(ls, ls, pad, (s + p.marker_width, e + p.marker_width)));
    }
    None
}

fn table_tab(text: &[u16], line_range: (usize, usize), line: &str, pos: usize, shift: bool) -> Edit {
    let (ls, le) = line_range;
    let segs = cell_segments(line);
    let starts: Vec<usize> = segs.iter().map(|&(a, _)| ls + col(line, a)).collect();
    // The cell holding the caret: the last one starting at or before it.
    let current = starts.iter().rposition(|&st| st <= pos);

    let select_cell = |range: (usize, usize), line: &str, seg: (usize, usize)| {
        let (a, b) = cell_target(line, seg);
        Edit::caret_only(range.0 + col(line, a), range.0 + col(line, b))
    };

    if !shift {
        let next = current.map_or(0, |c| c + 1);
        if let Some(&seg) = segs.get(next) {
            return select_cell(line_range, line, seg);
        }
        // Past the last cell: first cell of the next row, skipping the delimiter row.
        let mut below = next_line(text, line_range);
        while let Some(r) = below {
            let t = line_text(text, r);
            if !is_table_row(&t) {
                break;
            }
            if !is_delimiter_row(&t) {
                return match cell_segments(&t).first() {
                    Some(&seg) => select_cell(r, &t, seg),
                    None => Edit::caret_only(r.0, r.0),
                };
            }
            below = next_line(text, r);
        }
        // Last row: add one, like Enter does.
        let indent = indent_of(line);
        let caret = le + 1 + u16len(indent) + 2;
        return Edit::replace(le, le, format!("\r{}", new_row(indent, segs.len())), (caret, caret));
    }

    if let Some(prev) = current.and_then(|c| c.checked_sub(1))
        && let Some(&seg) = segs.get(prev)
    {
        return select_cell(line_range, line, seg);
    }
    let mut above = prev_line(text, line_range);
    while let Some(r) = above {
        let t = line_text(text, r);
        if !is_table_row(&t) {
            break;
        }
        if !is_delimiter_row(&t)
            && let Some(&seg) = cell_segments(&t).last() {
                return select_cell(r, &t, seg);
            }
        above = prev_line(text, r);
    }
    Edit::caret_only(pos, pos)
}

/// Adds or removes `marker` around the selection, or inserts an empty pair.
pub fn wrap(text: &[u16], (sel_start, sel_end): (u32, u32), marker: &str) -> Edit {
    let (s, e) = (sel_start as usize, sel_end as usize);
    let m: Vec<u16> = marker.encode_utf16().collect();
    let n = m.len();
    let selected = String::from_utf16_lossy(&text[s..e]);

    let wrapped_outside = s >= n && e + n <= text.len() && text[s - n..s] == m[..] && text[e..e + n] == m[..];
    if wrapped_outside {
        return Edit::replace(s - n, e + n, selected, (s - n, e - n));
    }
    let wrapped_inside = e - s >= 2 * n && text[s..s + n] == m[..] && text[e - n..e] == m[..];
    if wrapped_inside {
        let inner = String::from_utf16_lossy(&text[s + n..e - n]);
        return Edit::replace(s, e, inner, (s, e - 2 * n));
    }
    Edit::replace(s, e, format!("{marker}{selected}{marker}"), (s + n, e + n))
}

pub fn is_url(s: &str) -> bool {
    let t = s.trim();
    let lower = t.to_ascii_lowercase();
    ["http://", "https://", "mailto:"].iter().any(|p| lower.starts_with(p) && t.len() > p.len())
        && !t.contains(char::is_whitespace)
}

/// Ctrl+K: wraps the selection as a link label, or a selected URL as the target.
pub fn link(text: &[u16], (sel_start, sel_end): (u32, u32)) -> Edit {
    let (s, e) = (sel_start as usize, sel_end as usize);
    let selected = String::from_utf16_lossy(&text[s..e]);
    if is_url(&selected) {
        let insert = format!("[]({})", selected.trim());
        return Edit::replace(s, e, insert, (s + 1, s + 1));
    }
    let caret = s + 1 + u16len(&selected) + 2;
    Edit::replace(s, e, format!("[{selected}]()"), (caret, caret))
}

/// Pasting a URL over selected text on one line makes `[text](url)`.
pub fn paste_link(text: &[u16], (sel_start, sel_end): (u32, u32), clip: &str) -> Option<Edit> {
    let (s, e) = (sel_start as usize, sel_end as usize);
    if s == e || !is_url(clip) || text[s..e].contains(&CR) {
        return None;
    }
    let selected = String::from_utf16_lossy(&text[s..e]);
    if is_url(&selected) {
        return None;
    }
    let insert = format!("[{selected}]({})", clip.trim());
    let end = s + u16len(&insert);
    Some(Edit::replace(s, e, insert, (end, end)))
}

/// Ctrl+1 to Ctrl+6 set the caret line's heading level. Ctrl+0, or the same
/// level again, makes it a plain paragraph.
pub fn heading(text: &[u16], (sel_start, sel_end): (u32, u32), level: usize) -> Edit {
    let (s, e) = (sel_start as usize, sel_end as usize);
    let line_range = line_at(text, s);
    let (ls, _) = line_range;
    let line = line_text(text, line_range);
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    let old_len = if hashes > 0 && line.as_bytes().get(hashes) == Some(&b' ') {
        hashes + 1
    } else if hashes > 0 && hashes == line.len() {
        hashes
    } else {
        0
    };
    let current = if old_len > 0 { hashes } else { 0 };
    let new_level = if level == current { 0 } else { level };
    let prefix = if new_level == 0 { String::new() } else { format!("{} ", "#".repeat(new_level)) };
    let shift = |p: usize| (p.max(ls + old_len) - old_len + prefix.len()).max(ls);
    Edit::replace(ls, ls + old_len, prefix.clone(), (shift(s), shift(e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    /// Applies an edit and returns the text with `|` marking the caret, or
    /// `[...]` around a selection.
    fn run(text: &str, edit: Option<Edit>) -> String {
        let Some(edit) = edit else {
            return "<default>".into();
        };
        let mut t = w(text);
        t.splice(edit.start as usize..edit.end as usize, edit.insert.encode_utf16());
        let (a, b) = (edit.select.0 as usize, edit.select.1 as usize);
        let mut out = String::from_utf16_lossy(&t[..a]);
        if a == b {
            out.push('|');
        } else {
            out.push('[');
            out.push_str(&String::from_utf16_lossy(&t[a..b]));
            out.push(']');
        }
        out.push_str(&String::from_utf16_lossy(&t[b..]));
        out.replace('\r', "\n")
    }

    fn enter(text_with_caret: &str) -> String {
        let pos = text_with_caret.find('^').unwrap();
        let text = text_with_caret.replacen('^', "", 1).replace('\n', "\r");
        let p = u16len(&text[..pos]) as u32;
        run(&text, on_enter(&w(&text), (p, p), false))
    }

    fn tab(text_with_caret: &str, shift: bool) -> String {
        let pos = text_with_caret.find('^').unwrap();
        let text = text_with_caret.replacen('^', "", 1).replace('\n', "\r");
        let p = u16len(&text[..pos]) as u32;
        run(&text, on_tab(&w(&text), (p, p), shift))
    }

    #[test]
    fn bullets_continue_and_end() {
        assert_eq!(enter("- milk^"), "- milk\n- |");
        assert_eq!(enter("* a^"), "* a\n* |");
        // Leaving a list keeps a blank line so new text doesn't join the last item.
        assert_eq!(enter("- a\n- ^"), "- a\n\n|");
        assert_eq!(enter("plain^"), "<default>");
    }

    #[test]
    fn numbers_increment() {
        assert_eq!(enter("1. one^"), "1. one\n2. |");
        assert_eq!(enter("9) nine^"), "9) nine\n10) |");
    }

    #[test]
    fn tasks_continue_unchecked() {
        assert_eq!(enter("- [x] done^"), "- [x] done\n- [ ] |");
        assert_eq!(enter("- [ ] ^"), "\n|");
    }

    #[test]
    fn nested_empty_item_outdents() {
        assert_eq!(enter("- a\n  - ^"), "- a\n- |");
    }

    #[test]
    fn enter_mid_item_splits_it() {
        assert_eq!(enter("- milk^ and eggs"), "- milk\n- | and eggs");
    }

    #[test]
    fn quotes_continue() {
        assert_eq!(enter("> said^"), "> said\n> |");
        assert_eq!(enter("> > deep^"), "> > deep\n> > |");
        assert_eq!(enter("> ^"), "\n|");
    }

    #[test]
    fn table_rows_continue_and_exit() {
        assert_eq!(enter("| a | b |\n|---|---|\n| 1 | 2 |^"), "| a | b |\n|---|---|\n| 1 | 2 |\n| | |  |");
        assert_eq!(enter("| a | b |\n|---|---|\n|  |  |^"), "| a | b |\n|---|---|\n\n|");
    }

    #[test]
    fn second_enter_leaves_table_from_inside_the_blank_row() {
        // After the first Enter the caret sits in the new row's first cell.
        assert_eq!(enter("| a | b |\n|---|---|\n| 1 | 2 |\n| ^ |  |"), "| a | b |\n|---|---|\n| 1 | 2 |\n\n|");
    }

    #[test]
    fn enter_mid_row_adds_row_in_same_column() {
        assert_eq!(enter("| a | b |\n|---|---|\n| 1^ | 2 |"), "| a | b |\n|---|---|\n| 1 | 2 |\n| | |  |");
        assert_eq!(enter("| a | b |\n|---|---|\n| 1 | ^2 |"), "| a | b |\n|---|---|\n| 1 | 2 |\n|  | | |");
    }

    #[test]
    fn enter_on_header_adds_row_below_delimiter() {
        assert_eq!(enter("| a | b |^\n|---|---|"), "| a | b |\n|---|---|\n| | |  |");
    }

    #[test]
    fn fences_close_themselves() {
        assert_eq!(enter("```rust^"), "```rust\n|\n```");
        assert_eq!(enter("```rust^\nx\n```"), "<default>");
    }

    #[test]
    fn code_blocks_keep_indent_and_skip_lists() {
        assert_eq!(enter("```\n    let x;^\n```"), "```\n    let x;\n    |\n```");
        assert_eq!(enter("```\n- not a list^\n```"), "```\n- not a list\n|\n```");
    }

    #[test]
    fn shift_enter_is_plain() {
        let text = w("- a");
        assert_eq!(run("- a", on_enter(&text, (3, 3), true)), "- a\n|");
    }

    #[test]
    fn tab_moves_through_cells() {
        assert_eq!(tab("| a^ | bb |\n|---|---|", false), "| a | [bb] |\n|---|---|");
        assert_eq!(tab("| a | bb^ |\n|---|---|\n| 1 | 2 |", false), "| a | bb |\n|---|---|\n| [1] | 2 |");
        assert_eq!(tab("| a | bb |\n|---|---|\n| 1 | ^2 |", true), "| a | bb |\n|---|---|\n| [1] | 2 |");
        assert_eq!(tab("| a | bb |\n|---|---|\n| ^1 | 2 |", true), "| a | [bb] |\n|---|---|\n| 1 | 2 |");
    }

    #[test]
    fn tab_past_last_cell_adds_row() {
        assert_eq!(tab("| a | b^ |", false), "| a | b |\n| | |  |");
    }

    #[test]
    fn tab_indents_list_items() {
        assert_eq!(tab("- a^", false), "  - a|");
        assert_eq!(tab("1. a^", false), "   1. a|");
        assert_eq!(tab("  - a^", true), "- a|");
        assert_eq!(tab("plain^", false), "<default>");
    }

    #[test]
    fn wrap_toggles() {
        let t = w("a word b");
        assert_eq!(run("a word b", Some(wrap(&t, (2, 6), "**"))), "a **[word]** b");
        let t = w("a **word** b");
        assert_eq!(run("a **word** b", Some(wrap(&t, (4, 8), "**"))), "a [word] b");
        assert_eq!(run("a **word** b", Some(wrap(&t, (2, 10), "**"))), "a [word] b");
        let t = w("ab");
        assert_eq!(run("ab", Some(wrap(&t, (1, 1), "_"))), "a_|_b");
    }

    #[test]
    fn links() {
        let t = w("see docs");
        assert_eq!(run("see docs", Some(link(&t, (4, 8)))), "see [docs](|)");
        let t = w("https://a.io");
        assert_eq!(run("https://a.io", Some(link(&t, (0, 12)))), "[|](https://a.io)");
        let t = w("see docs");
        assert_eq!(run("see docs", paste_link(&t, (4, 8), "https://a.io")), "see [docs](https://a.io)|");
        assert!(paste_link(&t, (4, 8), "not a url").is_none());
        assert!(paste_link(&t, (4, 4), "https://a.io").is_none());
    }

    #[test]
    fn headings() {
        let t = w("Title");
        assert_eq!(run("Title", Some(heading(&t, (5, 5), 2))), "## Title|");
        let t = w("## Title");
        assert_eq!(run("## Title", Some(heading(&t, (8, 8), 1))), "# Title|");
        assert_eq!(run("## Title", Some(heading(&t, (8, 8), 2))), "Title|");
        assert_eq!(run("## Title", Some(heading(&t, (8, 8), 0))), "Title|");
    }

    #[test]
    fn tab_into_a_cell_of_one_wide_blank() {
        for blank in ['\u{a0}', '\u{3000}', '\u{2028}'] {
            let text = format!("|a|{blank}|");
            let e = on_tab(&w(&text), (2, 2), false).expect("tab edit");
            // The caret sits after the blank, still inside the second cell.
            let caret = (3 + blank.len_utf16()) as u32;
            assert_eq!(e.select, (caret, caret), "{blank:?}");
        }
    }

    #[test]
    fn random_text_never_panics() {
        const POOL: [u16; 16] = [
            0x7c, 0x20, 0x0d, 0x61, 0x2d, 0x3a, 0xa0, 0x3000, 0x2028, 0x5b, 0x5d, 0x28, 0x29,
            0xd83d, 0xde00, 0xdc00,
        ];
        let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for _ in 0..20_000 {
            let n = (next() % 40) as usize;
            let t: Vec<u16> = (0..n).map(|_| POOL[(next() % 16) as usize]).collect();
            let a = (next() % (n as u64 + 1)) as u32;
            let b = (next() % (n as u64 + 1)) as u32;
            let sel = (a.min(b), a.max(b));
            let _ = on_enter(&t, sel, false);
            let _ = on_enter(&t, sel, true);
            let _ = on_tab(&t, sel, false);
            let _ = on_tab(&t, sel, true);
            let _ = paste_link(&t, sel, "https://a.io");
        }
    }
}
