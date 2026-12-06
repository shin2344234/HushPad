//! Turns markdown source into styled ranges for the editor.
//!
//! Positions are UTF-16 code units, which is what the editor counts. The
//! editor's text uses `\r` between paragraphs. The caller passes it in
//! unchanged and this module treats `\r` as a line break.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use zeroize::Zeroize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Heading(u8),
    Bold,
    Italic,
    Strike,
    Code,
    CodeBlock,
    Quote,
    Link,
    Bullet,
    TaskBox,
    TaskDone,
    Rule,
    Table,
    /// Syntax that hides on other lines and shows dimmed on the caret's line.
    Marker,
    /// Syntax that always shows, dimmed.
    Dim,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: u32,
    pub end: u32,
    pub style: Style,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub start: u32,
    pub end: u32,
    pub url: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Task {
    /// Position of the `[` in `[ ]` or `[x]`.
    pub open: u32,
    pub checked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableRow {
    /// First and last position of the source line.
    pub start: u32,
    pub end: u32,
    /// Each cell's position in the source and its display text.
    pub cells: Vec<(u32, String)>,
    /// The `|---|:---:|` line under the header.
    pub delimiter: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub start: u32,
    pub end: u32,
    pub rows: Vec<TableRow>,
    pub aligns: Vec<Align>,
}

/// A vault image alone on its line, which the editor draws in place of the line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// The line's first position and the position of its line break.
    pub start: u32,
    pub end: u32,
    pub id: String,
}

#[derive(Default, Debug)]
pub struct Doc {
    pub spans: Vec<Span>,
    pub links: Vec<Link>,
    pub tasks: Vec<Task>,
    pub tables: Vec<Table>,
    pub images: Vec<Image>,
}

/// Table cells and link targets are copies of note text, so they're wiped
/// when the parse is replaced or the editor goes away.
impl Drop for Doc {
    fn drop(&mut self) {
        for link in &mut self.links {
            link.url.zeroize();
        }
        for cell in self.tables.iter_mut().flat_map(|t| &mut t.rows).flat_map(|r| &mut r.cells) {
            cell.1.zeroize();
        }
    }
}

// The F31 editor keeps its own copies of the links and tasks, so only the parser's tests read these.
#[cfg(test)]
impl Doc {
    pub fn link_at(&self, pos: u32) -> Option<&Link> {
        self.links.iter().find(|l| l.start <= pos && pos < l.end)
    }

    pub fn task_at(&self, pos: u32) -> Option<Task> {
        self.tasks.iter().copied().find(|t| t.open <= pos && pos < t.open + 3)
    }
}

enum Frame {
    Link {
        start: usize,
        end: usize,
        url: String,
        inner: Option<(usize, usize)>,
    },
    Item {
        done_from: Option<usize>,
        end: usize,
    },
    Other,
}

/// Maps each UTF-8 byte offset in `src` to its UTF-16 offset.
fn utf16_map(src: &str) -> Vec<u32> {
    let mut map = vec![0u32; src.len() + 1];
    let mut u = 0u32;
    for (i, c) in src.char_indices() {
        for b in 0..c.len_utf8() {
            map[i + b] = u;
        }
        u += c.len_utf16() as u32;
    }
    map[src.len()] = u;
    map
}

fn run_len(s: &str, ch: u8) -> usize {
    s.bytes().take_while(|&b| b == ch).count()
}

fn trim_end_newlines(src: &str, start: usize, mut end: usize) -> usize {
    while end > start && matches!(src.as_bytes()[end - 1], b'\n' | b'\r') {
        end -= 1;
    }
    end
}

/// Byte ranges of each line in `src[start..end]`, without the line break.
fn lines(src: &str, start: usize, end: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut line_start = start;
    for (i, b) in src[start..end].bytes().enumerate() {
        if b == b'\n' || b == b'\r' {
            out.push((line_start, start + i));
            line_start = start + i + 1;
        }
    }
    if line_start < end {
        out.push((line_start, end));
    }
    out
}

/// Splits one table line into cells, returning each cell's trimmed byte
/// offset within the line and its text. Handles `\|` escapes.
fn split_cells(line: &str) -> Vec<(usize, &str)> {
    let bytes = line.as_bytes();
    let trimmed = |a: usize, b: usize| {
        let cell = &line[a..b];
        let lead = cell.len() - cell.trim_start().len();
        (a + lead, cell.trim())
    };
    let mut i = bytes.iter().take_while(|&&b| b == b' ').count();
    if bytes.get(i) == Some(&b'|') {
        i += 1;
    }
    let mut cells = Vec::new();
    let mut start = i;
    let mut j = i;
    while j < bytes.len() {
        match bytes[j] {
            b'\\' => j += 1,
            b'|' => {
                cells.push(trimmed(start, j));
                start = j + 1;
            }
            _ => {}
        }
        j += 1;
    }
    let tail = trimmed(start.min(line.len()), line.len());
    if !tail.1.is_empty() {
        cells.push(tail);
    }
    cells
}

/// Cell text without escapes or inline markdown syntax.
fn cell_text(raw: &str) -> String {
    // Built at full size, since growing would free unwiped copies.
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {}
            '*' | '_' | '~' | '`' => {}
            c => out.push(c),
        }
    }
    out
}

fn parse_table(src: &str, map: &[u32], start: usize, end: usize) -> Table {
    let mut rows = Vec::new();
    let mut aligns = Vec::new();
    for (i, (a, b)) in lines(src, start, end).into_iter().enumerate() {
        let line = &src[a..b];
        let parts = split_cells(line);
        let delimiter = i == 1;
        if delimiter {
            aligns = parts
                .iter()
                .map(|(_, c)| match (c.starts_with(':'), c.ends_with(':')) {
                    (true, true) => Align::Center,
                    (false, true) => Align::Right,
                    _ => Align::Left,
                })
                .collect();
        }
        rows.push(TableRow {
            start: map[a],
            end: map[b],
            cells: parts.into_iter().map(|(off, c)| (map[a + off], cell_text(c))).collect(),
            delimiter,
        });
    }
    Table {
        start: map[start],
        end: map[end],
        rows,
        aligns,
    }
}

pub fn parse(text: &str) -> Doc {
    // CommonMark accepts a lone \r as a line ending, but normalizing keeps
    // every scan below to one character.
    let src = crate::secret::replace(text, "\r", "\n");
    let map = utf16_map(&src);
    let mut doc = Doc::default();
    let push = |doc: &mut Doc, start: usize, end: usize, style: Style| {
        if start < end {
            doc.spans.push(Span {
                start: map[start],
                end: map[end],
                style,
            });
        }
    };

    let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES;
    let mut stack: Vec<Frame> = Vec::new();

    for (event, range) in Parser::new_ext(&src, options).into_offset_iter() {
        let (s, e) = (range.start, range.end);

        // Track the label extent of the innermost open link.
        if !matches!(event, Event::End(TagEnd::Link))
            && let Some(Frame::Link { inner, .. }) = stack.iter_mut().rev().find(|f| matches!(f, Frame::Link { .. }))
        {
            *inner = Some(match *inner {
                Some((a, b)) => (a.min(s), b.max(e)),
                None => (s, e),
            });
        }

        match event {
            Event::Start(tag) => {
                let frame = match tag {
                    Tag::Heading { level, .. } => {
                        let end = trim_end_newlines(&src, s, e);
                        push(&mut doc, s, end, Style::Heading(level as u8));
                        let hashes = run_len(&src[s..], b'#');
                        if hashes > 0 {
                            let spaces = run_len(&src[s + hashes..end], b' ');
                            push(&mut doc, s, s + hashes + spaces, Style::Marker);
                        } else if let Some(&(a, b)) = lines(&src, s, end).last() {
                            // Setext heading: the === or --- underline line.
                            if a > s {
                                push(&mut doc, a, b, Style::Marker);
                            }
                        }
                        Frame::Other
                    }
                    Tag::Strong | Tag::Emphasis | Tag::Strikethrough => {
                        let (style, n) = match tag {
                            Tag::Strong => (Style::Bold, 2),
                            Tag::Emphasis => (Style::Italic, 1),
                            _ => (Style::Strike, run_len(&src[s..e], b'~').clamp(1, 2)),
                        };
                        push(&mut doc, s, e, style);
                        if e - s >= n * 2 {
                            push(&mut doc, s, s + n, Style::Marker);
                            push(&mut doc, e - n, e, Style::Marker);
                        }
                        Frame::Other
                    }
                    Tag::CodeBlock(kind) => {
                        let end = trim_end_newlines(&src, s, e);
                        push(&mut doc, s, end, Style::CodeBlock);
                        if let CodeBlockKind::Fenced(_) = kind {
                            let ls = lines(&src, s, end);
                            if let Some(&(a, b)) = ls.first() {
                                push(&mut doc, a, b, Style::Dim);
                            }
                            if ls.len() > 1
                                && let Some(&(a, b)) = ls.last()
                            {
                                let t = src[a..b].trim_start();
                                if t.starts_with("```") || t.starts_with("~~~") {
                                    push(&mut doc, a, b, Style::Dim);
                                }
                            }
                        }
                        Frame::Other
                    }
                    Tag::BlockQuote(_) => {
                        let end = trim_end_newlines(&src, s, e);
                        push(&mut doc, s, end, Style::Quote);
                        for (a, b) in lines(&src, s, end) {
                            let line = &src[a..b];
                            let indent = line.len() - line.trim_start().len();
                            if line[indent..].starts_with('>') {
                                let n = if line[indent + 1..].starts_with(' ') { 2 } else { 1 };
                                push(&mut doc, a + indent, a + indent + n, Style::Dim);
                            }
                        }
                        Frame::Other
                    }
                    Tag::Item => {
                        let line = &src[s..e];
                        let n = match line.as_bytes().first() {
                            Some(b'-' | b'*' | b'+') => 1,
                            _ => {
                                let digits = line.bytes().take_while(u8::is_ascii_digit).count();
                                if digits > 0 { digits + 1 } else { 0 }
                            }
                        };
                        let spaces = run_len(&line[n..], b' ');
                        push(&mut doc, s, s + n + spaces.min(1), Style::Bullet);
                        Frame::Item {
                            done_from: None,
                            end: trim_end_newlines(&src, s, e),
                        }
                    }
                    Tag::Link { dest_url, .. } => Frame::Link {
                        start: s,
                        end: e,
                        url: dest_url.into_string(),
                        inner: None,
                    },
                    Tag::Image { dest_url, .. } => {
                        push(&mut doc, s, e, Style::Dim);
                        // Only an image with its line to itself gets drawn.
                        let line_start = src[..s].rfind('\n').map_or(0, |i| i + 1);
                        let line_end = src[e..].find('\n').map_or(src.len(), |i| e + i);
                        let alone = src[line_start..s].trim().is_empty() && src[e..line_end].trim().is_empty();
                        if alone && let Some(id) = dest_url.strip_prefix("nm:") {
                            doc.images.push(Image {
                                start: map[line_start],
                                end: map[line_end],
                                id: id.to_string(),
                            });
                        }
                        Frame::Other
                    }
                    Tag::Table(_) => {
                        let end = trim_end_newlines(&src, s, e);
                        push(&mut doc, s, end, Style::Table);
                        doc.tables.push(parse_table(&src, &map, s, end));
                        for (i, b) in src[s..end].bytes().enumerate() {
                            if b == b'|' {
                                push(&mut doc, s + i, s + i + 1, Style::Dim);
                            }
                        }
                        Frame::Other
                    }
                    Tag::TableHead => {
                        // The delimiter row (|---|:---:|) follows the head row.
                        let end = trim_end_newlines(&src, s, e);
                        let rest = &src[end..];
                        let next = rest.trim_start_matches('\n');
                        let a = end + (rest.len() - next.len());
                        let b = a + next.find('\n').unwrap_or(next.len());
                        push(&mut doc, a, b, Style::Dim);
                        Frame::Other
                    }
                    _ => Frame::Other,
                };
                stack.push(frame);
            }
            Event::End(_) => match stack.pop() {
                Some(Frame::Link { start, end, url, inner }) => match inner {
                    Some((a, b)) if a > start && b < end => {
                        push(&mut doc, start, a, Style::Marker);
                        push(&mut doc, a, b, Style::Link);
                        push(&mut doc, b, end, Style::Marker);
                        doc.links.push(Link {
                            start: map[start],
                            end: map[end],
                            url,
                        });
                    }
                    _ => push(&mut doc, start, end, Style::Dim),
                },
                Some(Frame::Item { done_from: Some(from), end }) => push(&mut doc, from, end, Style::TaskDone),
                _ => {}
            },
            Event::Code(_) => {
                let n = run_len(&src[s..e], b'`');
                push(&mut doc, s, e, Style::Code);
                if e - s > n * 2 {
                    push(&mut doc, s, s + n, Style::Marker);
                    push(&mut doc, e - n, e, Style::Marker);
                }
            }
            Event::TaskListMarker(checked) => {
                push(&mut doc, s, e, Style::TaskBox);
                doc.tasks.push(Task { open: map[s], checked });
                // A task's bullet hides like other syntax so the box leads the line.
                if let Some(span) = doc.spans.iter_mut().rev().find(|sp| sp.style == Style::Bullet) {
                    span.style = Style::Marker;
                }
                if checked
                    && let Some(Frame::Item { done_from, .. }) =
                        stack.iter_mut().rev().find(|f| matches!(f, Frame::Item { .. }))
                {
                    *done_from = Some(e);
                }
            }
            Event::Rule => push(&mut doc, s, trim_end_newlines(&src, s, e), Style::Rule),
            _ => {}
        }
    }
    doc
}

/// A short tab title from the first non-empty line, with markdown syntax removed.
pub fn title(text: &str) -> String {
    const MAX: usize = 32;
    let is_image = |l: &str| l.starts_with("![") && l.ends_with(')');
    let line = text
        .split(['\r', '\n'])
        .map(str::trim)
        .find(|l| !l.is_empty() && !is_image(l))
        .unwrap_or("");
    let mut rest = line;
    loop {
        let before = rest.len();
        rest = rest.trim_start_matches(['#', '>', '-', '*', '+', ' ']);
        for prefix in ["[ ]", "[x]", "[X]"] {
            rest = rest.strip_prefix(prefix).unwrap_or(rest);
        }
        if rest.len() == before {
            break;
        }
    }
    // Built at full size, since growing would free unwiped copies.
    let mut cleaned = zeroize::Zeroizing::new(String::with_capacity(rest.len()));
    cleaned.extend(rest.chars().filter(|c| !matches!(c, '*' | '_' | '~' | '`')));
    let cleaned = cleaned.trim();
    if cleaned.is_empty() {
        return "Untitled".into();
    }
    if cleaned.chars().count() > MAX {
        let end = cleaned.char_indices().nth(MAX - 1).map_or(cleaned.len(), |(i, _)| i);
        let cut = cleaned[..end].trim_end();
        let mut title = String::with_capacity(cut.len() + 3);
        title.push_str(cut);
        title.push('…');
        title
    } else {
        cleaned.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn styles(doc: &Doc, style: Style) -> Vec<(u32, u32)> {
        doc.spans.iter().filter(|s| s.style == style).map(|s| (s.start, s.end)).collect()
    }

    #[test]
    fn images_alone_on_their_line_are_blocks() {
        let id = "0123456789abcdef0123456789abcdef";
        let d = parse(&format!("intro\r![shot](nm:{id})\rtext ![inline](nm:{id})\r  ![web](https://x.test/a.png)"));
        assert_eq!(d.images, vec![Image { start: 6, end: 50, id: id.into() }]);
    }

    #[test]
    fn title_skips_image_lines() {
        assert_eq!(title("![image](nm:abc)\rShopping"), "Shopping");
    }

    #[test]
    fn heading_hides_hashes() {
        let d = parse("## Title\rbody");
        assert_eq!(styles(&d, Style::Heading(2)), vec![(0, 8)]);
        assert_eq!(styles(&d, Style::Marker), vec![(0, 3)]);
    }

    #[test]
    fn bold_and_italic_markers() {
        let d = parse("a **b** _c_");
        assert_eq!(styles(&d, Style::Bold), vec![(2, 7)]);
        assert_eq!(styles(&d, Style::Italic), vec![(8, 11)]);
        assert_eq!(styles(&d, Style::Marker), vec![(2, 4), (5, 7), (8, 9), (10, 11)]);
    }

    #[test]
    fn nested_bold_italic() {
        let d = parse("***x***");
        assert_eq!(styles(&d, Style::Italic), vec![(0, 7)]);
        assert_eq!(styles(&d, Style::Bold), vec![(1, 6)]);
    }

    #[test]
    fn strikethrough_and_code() {
        let d = parse("~~gone~~ `x`");
        assert_eq!(styles(&d, Style::Strike), vec![(0, 8)]);
        assert_eq!(styles(&d, Style::Code), vec![(9, 12)]);
        assert_eq!(styles(&d, Style::Marker), vec![(0, 2), (6, 8), (9, 10), (11, 12)]);
    }

    #[test]
    fn link_shows_label_only() {
        let d = parse("see [docs](https://example.com) now");
        assert_eq!(styles(&d, Style::Link), vec![(5, 9)]);
        assert_eq!(styles(&d, Style::Marker), vec![(4, 5), (9, 31)]);
        assert_eq!(d.links[0].url, "https://example.com");
        assert_eq!(d.link_at(6).map(|l| l.url.as_str()), Some("https://example.com"));
        assert!(d.link_at(2).is_none());
    }

    #[test]
    fn autolink() {
        let d = parse("<https://a.io>");
        assert_eq!(styles(&d, Style::Link), vec![(1, 13)]);
        assert_eq!(styles(&d, Style::Marker), vec![(0, 1), (13, 14)]);
    }

    #[test]
    fn tasks() {
        let d = parse("- [ ] open\r- [x] done");
        assert_eq!(d.tasks, vec![Task { open: 2, checked: false }, Task { open: 13, checked: true }]);
        assert_eq!(styles(&d, Style::TaskBox), vec![(2, 5), (13, 16)]);
        assert_eq!(styles(&d, Style::Marker), vec![(0, 2), (11, 13)]);
        assert_eq!(styles(&d, Style::TaskDone), vec![(16, 21)]);
        assert!(styles(&d, Style::Bullet).is_empty());
        assert_eq!(d.task_at(3).map(|t| t.checked), Some(false));
    }

    #[test]
    fn plain_list_keeps_bullets() {
        let d = parse("- one\r10. ten");
        // Two separate lists because the marker type changes.
        assert_eq!(styles(&d, Style::Bullet), vec![(0, 2), (6, 10)]);
    }

    #[test]
    fn fenced_code_dims_fences() {
        let d = parse("```rust\rlet x;\r```\rafter");
        assert_eq!(styles(&d, Style::CodeBlock), vec![(0, 18)]);
        assert_eq!(styles(&d, Style::Dim), vec![(0, 7), (15, 18)]);
    }

    #[test]
    fn quote_dims_marker() {
        let d = parse("> quoted\r> more");
        assert_eq!(styles(&d, Style::Quote), vec![(0, 15)]);
        assert_eq!(styles(&d, Style::Dim), vec![(0, 2), (9, 11)]);
    }

    #[test]
    fn table_dims_pipes_and_delimiter_row() {
        let d = parse("| a | b |\r|---|---|\r| 1 | 2 |");
        assert_eq!(styles(&d, Style::Table), vec![(0, 29)]);
        let dims = styles(&d, Style::Dim);
        assert!(dims.contains(&(10, 19)), "{dims:?}");
        assert!(dims.contains(&(0, 1)));
    }

    #[test]
    fn table_rows_cells_and_alignment() {
        let d = parse("| Name | **Qty** |\r|:---|---:|\r| a\\|b | 2 |");
        let t = &d.tables[0];
        assert_eq!((t.start, t.end), (0, 43));
        assert_eq!(t.aligns, vec![Align::Left, Align::Right]);
        assert_eq!(t.rows.len(), 3);
        assert!(t.rows[1].delimiter && !t.rows[0].delimiter);
        assert_eq!(t.rows[0].cells, vec![(2, "Name".into()), (9, "Qty".into())]);
        assert_eq!(t.rows[2].start, 31);
        assert_eq!(t.rows[2].cells, vec![(33, "a|b".into()), (40, "2".into())]);
    }

    #[test]
    fn utf16_offsets_past_emoji() {
        // The emoji is 4 UTF-8 bytes and 2 UTF-16 units.
        let d = parse("😀 **b**");
        assert_eq!(styles(&d, Style::Bold), vec![(3, 8)]);
    }

    #[test]
    fn titles() {
        assert_eq!(title("\r\r## My **plan**\rbody"), "My plan");
        assert_eq!(title("- [ ] buy milk"), "buy milk");
        assert_eq!(title("   "), "Untitled");
        assert_eq!(title(&"a".repeat(50)).chars().count(), 32);
    }
}
