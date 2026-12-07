//! Typing into the new editor (F31, D-015). A `Document` owns the text buffer,
//! the shaped rows and the caret. Characters arrive as finished WM_CHAR units,
//! so there is no composition state. After every edit it reshapes, puts the
//! caret back, and calls the change hook. The control points the hook at the
//! parent's EN_CHANGE, which marks the note unsaved and starts the autosave.

use windows::core::Result;
use zeroize::Zeroizing;

use super::buffer::Buffer;
use super::caret::{Caret, CaretKey, CaretState, caret_pos, caret_x, col_for_offset, glyph_spans, hit_test, row_at};
use super::image::{self, Pictures, Shown};
use super::inline;
use super::render::{HIDE, MARKER, Renderer, ShapedLine};
use super::scroll::Scroll;
use super::table::{self, Table};
use super::undo::{Edit, History, Kind, Sealed};
use crate::images::{self, Picture};
use crate::vault::ImageSource;

/// Joins the UTF-16 units of WM_CHAR into characters. A character outside the
/// basic plane, such as an emoji from the Win+. panel, arrives as two units.
#[derive(Default)]
pub struct CharDecoder {
    high: Option<u16>,
}

impl CharDecoder {
    /// Returns the character once it is complete. A lone surrogate is dropped.
    pub fn feed(&mut self, unit: u16) -> Option<char> {
        match unit {
            0xD800..=0xDBFF => {
                self.high = Some(unit);
                None
            }
            0xDC00..=0xDFFF => {
                let high = self.high.take()?;
                char::decode_utf16([high, unit]).next()?.ok()
            }
            _ => {
                self.high = None;
                char::from_u32(u32::from(unit))
            }
        }
    }
}

pub struct Document {
    buf: Buffer,
    rows: Vec<ShapedLine>,
    /// The top of each row and the bottom of the last, in pixels of text. One longer than `rows`.
    tops: Vec<f32>,
    /// Inline style flags for each byte of the text, from the last parse.
    looks: Vec<u8>,
    /// The byte range and level of each heading, from the last parse.
    heads: Vec<(usize, usize, u8)>,
    /// The caret's line, as byte offsets. Markdown syntax shows dimmed there and hides elsewhere.
    reveal: std::ops::Range<usize>,
    /// The tables of the last parse. A table draws as a grid, its source hidden, unless the caret is in it.
    tables: Vec<Table>,
    /// The images alone on their line that have a picture. Each draws as a picture, its source hidden, unless the caret is on its line.
    images: Vec<Shown>,
    /// The task boxes of the last parse. A plain click on one flips it.
    tasks: Vec<crate::markdown::Task>,
    /// The links of the last parse as start, end and target. A Ctrl+click on one opens it. Targets are note text, so they wipe on drop.
    links: Vec<(usize, usize, Zeroizing<String>)>,
    /// Reads this note's encrypted images. None while the note is locked.
    source: Option<ImageSource>,
    /// Decoded pictures by id, at most 2560 pixels on the longest side.
    pictures: Pictures,
    caret: CaretState,
    scroll: Scroll,
    view_h: f32,
    view_w: f32,
    wrap: bool,
    renderer: Renderer,
    width: f32,
    decoder: CharDecoder,
    /// The fixed end of a selection, as a byte offset. The caret is the other end.
    anchor: Option<usize>,
    clicks: Clicks,
    /// What the mouse button now held selects and grows by.
    unit: Unit,
    /// The text the press selected. A drag keeps all of it selected.
    origin: std::ops::Range<usize>,
    /// The corners of an Alt+drag rectangle, in text pixels: press, then pointer.
    rect: Option<[(f32, f32); 2]>,
    /// The clipboard's sequence number after this note's last copy, or 0.
    pub clip_seq: u32,
    /// True while the window has the focus and the blink is in its on half, so the caret draws.
    pub focused: bool,
    pub caret_on: bool,
    /// A press inside the selection: the selected range, and whether the pointer has moved since.
    drag: Option<(std::ops::Range<usize>, bool)>,
    /// This note's undo and redo steps.
    history: History,
    on_change: Box<dyn FnMut()>,
}

impl Document {
    pub fn new(renderer: Renderer, width: f32, on_change: Box<dyn FnMut()>) -> Result<Self> {
        let rows = renderer.shape_wrapped("", width)?;
        let tops = renderer.row_tops(&rows);
        Ok(Document {
            buf: Buffer::new(),
            rows,
            tops,
            looks: Vec::new(),
            heads: Vec::new(),
            reveal: 0..1,
            tables: Vec::new(),
            images: Vec::new(),
            tasks: Vec::new(),
            links: Vec::new(),
            source: None,
            pictures: Pictures::new(),
            caret: CaretState::default(),
            scroll: Scroll::default(),
            view_h: 0.0,
            view_w: width,
            wrap: true,
            renderer,
            width,
            decoder: CharDecoder::default(),
            anchor: None,
            clicks: Clicks::default(),
            unit: Unit::Char,
            origin: 0..0,
            rect: None,
            clip_seq: 0,
            focused: false,
            caret_on: true,
            drag: None,
            history: History::default(),
            on_change,
        })
    }

    pub fn text(&self) -> &str {
        self.buf.as_str()
    }

    pub fn rows(&self) -> &[ShapedLine] {
        &self.rows
    }

    /// The top of each row and the bottom of the last, in pixels of text.
    pub fn tops(&self) -> &[f32] {
        &self.tops
    }

    fn set_rows(&mut self, rows: Vec<ShapedLine>) {
        self.tops = self.renderer.row_tops(&rows);
        self.rows = rows;
    }

    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }

    /// The note's tables. Draw the ones whose `grid` is set with `table::draw`.
    pub fn tables(&self) -> &[Table] {
        &self.tables
    }

    /// The top and bottom of each source row of table `i`, in pixels of text above the view's top edge.
    pub fn table_rows(&self, i: usize) -> Vec<(f32, f32)> {
        let t = &self.tables[i];
        let firsts: Vec<usize> = t.rows.iter().map(|r| self.locate(r.start).row).collect();
        let after = self.locate(t.end).row + 1;
        (0..firsts.len())
            .map(|k| (self.tops[firsts[k]], self.tops[firsts.get(k + 1).copied().unwrap_or(after)]))
            .collect()
    }

    /// The note's images that have a picture. Draw the ones whose `grid` is set with `image::draw`.
    #[cfg(test)]
    pub fn picture_count(&self) -> usize {
        self.pictures.len()
    }

    pub fn images(&self) -> &[Shown] {
        &self.images
    }

    /// The decoded picture for image `i`.
    pub fn picture(&self, i: usize) -> Option<&Picture> {
        self.pictures.get(&self.images[i].id)?.as_ref()
    }

    /// Where image `i` draws: its top in pixels of text above the view's top edge.
    pub fn image_top(&self, i: usize) -> f32 {
        self.tops[self.locate(self.images[i].start).row]
    }

    /// Sets where this note's images are read from, and draws the ones it finds.
    pub fn set_images(&mut self, source: Option<ImageSource>) -> Result<()> {
        self.source = source;
        self.pictures.clear();
        let at = self.offset();
        self.reshape(at)
    }

    /// The caret's top-left corner in pixels of text, from the text's top-left corner.
    pub fn caret_point(&self) -> (f32, f32) {
        caret_pos(&self.rows, &self.tops, self.caret.caret)
    }

    /// The height of the caret's row.
    pub fn caret_height(&self) -> f32 {
        let row = self.caret.caret.row;
        self.tops[row + 1] - self.tops[row]
    }

    /// The selection as rectangles (left, top, right, bottom) in pixels of text, one per row it touches.
    /// A selection that runs past a row's end covers a space's width beyond it, so a line break shows.
    pub fn selection_rects(&self) -> Vec<(f32, f32, f32, f32)> {
        let mut out = Vec::new();
        for range in self.selected_ranges() {
            for (i, row) in self.rows.iter().enumerate() {
                let (first, end) = (row.first() as usize, row.end as usize);
                // A row that ends a line owns the line break after it.
                let broken = !row.wrapped && i + 1 < self.rows.len();
                let owned = end + usize::from(broken);
                if range.start >= owned.max(first + 1) || range.end <= first {
                    continue;
                }
                if !row.rtl.is_empty() {
                    // Glyphs run out of text order here, so one selection can be several spans.
                    let top = self.tops[i];
                    let bottom = self.tops[i + 1];
                    out.extend(glyph_spans(row, range.start, range.end).into_iter().map(|(l, r)| (l, top, r, bottom)));
                    if broken && range.start <= end && range.end > end {
                        let w = row.width();
                        out.push((w, top, w + self.renderer.em() * 0.3, bottom));
                    }
                    continue;
                }
                let col = |at: usize| row.starts.partition_point(|s| (*s as usize) < at);
                let from = if range.start <= first { 0.0 } else { caret_x(row, col(range.start)) };
                let to = if range.end >= owned {
                    row.width() + if broken { self.renderer.em() * 0.3 } else { 0.0 }
                } else {
                    caret_x(row, col(range.end))
                };
                if to > from {
                    out.push((from, self.tops[i], to, self.tops[i + 1]));
                }
            }
        }
        out
    }

    /// Pixels of text above the top of the view.
    pub fn top(&self) -> f32 {
        self.scroll.top
    }

    /// Pixels of text left of the view's left edge. Always 0 while lines wrap.
    pub fn left(&self) -> f32 {
        self.scroll.left
    }

    /// The scrollable width when wrap is off: the widest row plus one pixel,
    /// so the caret after its last glyph fits in the view.
    pub fn content_w(&self) -> f32 {
        self.rows.iter().map(ShapedLine::width).fold(0.0, f32::max) + 1.0
    }

    pub fn view_w(&self) -> f32 {
        self.view_w
    }

    pub fn wraps(&self) -> bool {
        self.wrap
    }

    /// Turns wrapping on or off and reshapes. Off, a line stays one row and the
    /// view scrolls sideways.
    pub fn set_wrap(&mut self, wrap: bool) -> Result<()> {
        if wrap != self.wrap {
            self.wrap = wrap;
            let at = self.offset();
            self.reshape(at)?;
        }
        Ok(())
    }

    /// Scrolls sideways to `left` pixels, within the text. Does nothing while lines wrap.
    pub fn scroll_to_x(&mut self, left: f32) {
        if !self.wrap {
            self.scroll.left = left;
            self.scroll.clamp_x(self.content_w(), self.view_w);
        }
    }

    fn content_h(&self) -> f32 {
        self.tops.last().copied().unwrap_or(0.0)
    }

    /// Sets the view's height and keeps the caret in view.
    pub fn set_view_height(&mut self, h: f32) {
        self.view_h = h;
        self.reveal();
    }

    /// Scrolls the least that shows the caret.
    fn reveal(&mut self) {
        self.show_syntax();
        let row = self.caret.caret.row;
        self.scroll.reveal(self.tops[row], self.tops[row + 1] - self.tops[row], self.content_h(), self.view_h);
        if self.wrap {
            self.scroll.left = 0.0;
        } else {
            let x = caret_x(&self.rows[self.caret.caret.row], self.caret.caret.col);
            self.scroll.reveal_x(x, 1.0, self.content_w(), self.view_w);
        }
    }

    /// Reshapes when the caret has moved to another line and some syntax would
    /// show or hide: markdown marks show dimmed on the caret's line only.
    /// The caret, the selection and the offsets stay on the same text.
    fn show_syntax(&mut self) {
        let at = self.offset();
        let moved = self.sync_tables(at) | self.sync_images(at);
        let line = line_span(self.buf.as_str(), at);
        if line == self.reveal && !moved {
            return;
        }
        self.reveal = line;
        let restyle = moved || self.looks.iter().any(|l| l & MARKER != 0);
        if restyle && let Ok(rows) = self.shape_rows() {
            self.set_rows(rows);
            self.caret = CaretState::at(self.locate(at));
        }
    }

    /// Hides each table's source while its grid draws, and shows it while the caret is in the table.
    /// Returns true when a table changed between the two.
    fn sync_tables(&mut self, at: usize) -> bool {
        let mut changed = false;
        for t in &mut self.tables {
            let grid = !(t.start <= at && at <= t.end);
            changed |= grid != t.grid;
            t.grid = grid;
            for l in &mut self.looks[t.start.min(t.end)..t.end] {
                *l = if grid { *l | HIDE } else { *l & !HIDE };
            }
        }
        changed
    }

    /// Hides each image line's source while its picture draws, and shows it while the caret is on the line.
    /// Returns true when an image changed between the two.
    fn sync_images(&mut self, at: usize) -> bool {
        let mut changed = false;
        for i in &mut self.images {
            let grid = !(i.start <= at && at <= i.end);
            changed |= grid != i.grid;
            i.grid = grid;
            for l in &mut self.looks[i.start.min(i.end)..i.end] {
                *l = if grid { *l | HIDE } else { *l & !HIDE };
            }
        }
        changed
    }

    /// Decodes the pictures the note refers to that are not decoded yet, and forgets the rest so their pixels get wiped.
    fn load_pictures(source: &Option<ImageSource>, pictures: &mut Pictures, parsed: &crate::markdown::Doc) {
        let Some(source) = source else {
            pictures.clear();
            return;
        };
        for image in &parsed.images {
            if !pictures.contains_key(&image.id) {
                let picture = source.load(&image.id).and_then(|bytes| images::decode(&bytes));
                pictures.insert(image.id.clone(), picture);
            }
        }
        pictures.retain(|id, _| parsed.images.iter().any(|i| &i.id == id));
    }

    /// Turns the wheel by `delta` (WM_MOUSEWHEEL units) at `lines` per notch.
    pub fn wheel(&mut self, delta: i32, lines: u32) {
        self.scroll.wheel(delta, lines, &self.tops, self.view_h);
    }

    /// How many rows fit in the view when counted down from the caret row, at
    /// least one. Rows differ in height, so this is not the view over the line height.
    pub fn page_rows(&self) -> usize {
        let from = self.tops[self.caret.caret.row];
        let fit = self.tops.partition_point(|t| *t <= from + self.view_h);
        fit.saturating_sub(self.caret.caret.row + 1).max(1)
    }

    /// The caret as a byte offset into the text.
    pub fn offset(&self) -> usize {
        self.offset_of(self.caret.caret)
    }

    fn offset_of(&self, c: Caret) -> usize {
        let r = &self.rows[c.row];
        r.starts.get(c.col).copied().unwrap_or(r.end) as usize
    }

    /// The row and column that show byte offset `at`.
    fn locate(&self, at: usize) -> Caret {
        let at = at as u32;
        let row = self.rows.partition_point(|r| r.first() <= at).saturating_sub(1);
        let col = col_for_offset(&self.rows[row], at);
        Caret { row, col }
    }

    /// Rewraps to a new width, keeping the caret on the same text.
    pub fn resize(&mut self, width: f32) -> Result<()> {
        let at = self.offset();
        self.width = width;
        self.view_w = width;
        self.reshape(at)
    }

    /// Shapes the rows from the text, the style flags and the revealed line.
    fn shape_rows(&self) -> Result<Vec<ShapedLine>> {
        let text = self.buf.as_str();
        let mut rows = if self.wrap {
            self.renderer.shape_wrapped_styled(text, &self.looks, &self.reveal, &self.heads, self.width)
        } else {
            self.renderer.shape_headed(text, &self.looks, &self.reveal, &self.heads)
        }?;
        // A drawn picture is taller than its hidden line, so blank rows under the line make room.
        // A blank row's offset is its line's end, so a caret that lands in one is on the image line.
        for img in self.images.iter().filter(|i| i.grid).rev() {
            let first = rows.partition_point(|r| r.first() <= img.start as u32).saturating_sub(1);
            let last = rows.partition_point(|r| r.first() <= img.end as u32).saturating_sub(1);
            let spare = img.rows.saturating_sub(last - first + 1);
            let at = last + 1;
            rows.splice(at..at, (0..spare).map(|_| ShapedLine { end: img.end as u32, ..ShapedLine::default() }));
        }
        Ok(rows)
    }

    fn reshape(&mut self, caret_at: usize) -> Result<()> {
        let text = self.buf.as_str();
        // A CRLF becomes a space and a line feed, so a line break never reads as a blank line.
        let source = crate::secret::replace(text, "\r\n", " \n");
        let parsed = crate::markdown::parse(&source);
        self.looks = inline::looks(text, &parsed);
        self.heads = inline::heads(text, &parsed);
        self.tasks = parsed.tasks.clone();
        self.links = parsed.links.iter().map(|l| (l.start as usize, l.end as usize, Zeroizing::new(l.url.clone()))).collect();
        let bytes = inline::byte_map(text);
        self.tables = table::build(&self.renderer, &parsed, text, &bytes)?;
        Self::load_pictures(&self.source, &mut self.pictures, &parsed);
        let (em, lh) = (self.renderer.em(), self.renderer.line_height());
        self.images = image::build(&parsed, &bytes, &self.pictures, self.width, em, lh);
        self.reveal = line_span(text, caret_at);
        self.sync_tables(caret_at);
        self.sync_images(caret_at);
        let rows = self.shape_rows()?;
        self.set_rows(rows);
        self.caret = CaretState::at(self.locate(caret_at));
        self.anchor = None;
        self.rect = None;
        self.reveal();
        Ok(())
    }

    fn changed(&mut self, caret_at: usize) -> Result<()> {
        self.reshape(caret_at)?;
        (self.on_change)();
        Ok(())
    }

    /// Handles one WM_CHAR unit: text, Tab, Backspace and Enter. Other control
    /// characters do nothing.
    pub fn char(&mut self, unit: u16) -> Result<()> {
        match unit {
            0x08 => return self.backspace(),
            0x0D | 0x0A => return self.insert("\n"),
            _ => {}
        }
        match self.decoder.feed(unit) {
            Some(c) if c == '\t' || !c.is_control() => {
                let mut tmp = [0u8; 4];
                self.insert(c.encode_utf8(&mut tmp))
            }
            _ => Ok(()),
        }
    }

    pub fn insert(&mut self, text: &str) -> Result<()> {
        // Typing over a selection removes it and types in one undo step.
        if let Some((mut edits, first, before)) = self.remove_selection() {
            self.buf.insert(first, text);
            edits.push(Edit::insert(first, text));
            self.history.record(Kind::Other, edits, before, first + text.len());
            return self.changed(first + text.len());
        }
        let at = self.offset();
        self.buf.insert(at, text);
        self.history.record(Kind::Type, vec![Edit::insert(at, text)], at, at + text.len());
        self.changed(at + text.len())
    }

    pub fn backspace(&mut self) -> Result<()> {
        if self.cut_selection()? {
            return Ok(());
        }
        let at = self.offset();
        let before = &self.buf.as_str()[..at];
        let n = if before.ends_with("\r\n") { 2 } else { before.chars().next_back().map_or(0, char::len_utf8) };
        if n == 0 {
            return Ok(());
        }
        let gone = Edit::remove(at - n, &self.buf.as_str()[at - n..at]);
        self.buf.delete(at - n..at);
        self.history.record(Kind::Back, vec![gone], at, at - n);
        self.changed(at - n)
    }

    pub fn delete(&mut self) -> Result<()> {
        if self.cut_selection()? {
            return Ok(());
        }
        let at = self.offset();
        let after = &self.buf.as_str()[at..];
        let n = if after.starts_with("\r\n") { 2 } else { after.chars().next().map_or(0, char::len_utf8) };
        if n == 0 {
            return Ok(());
        }
        let gone = Edit::remove(at, &self.buf.as_str()[at..at + n]);
        self.buf.delete(at..at + n);
        self.history.record(Kind::Forward, vec![gone], at, at);
        self.changed(at)
    }

    /// Moves the caret. `page_rows` is how many rows fit in the view.
    pub fn key(&mut self, key: CaretKey, page_rows: usize) {
        self.anchor = None;
        self.rect = None;
        self.caret.press(&self.rows, key, page_rows);
        self.reveal();
    }

    /// The selected byte range, if any.
    pub fn selection(&self) -> Option<std::ops::Range<usize>> {
        let a = self.anchor?;
        let c = self.offset();
        (a != c).then(|| a.min(c)..a.max(c))
    }

    /// Moves the caret with Shift held: the selection grows from where the caret was.
    pub fn select_key(&mut self, key: CaretKey, page_rows: usize) {
        self.rect = None;
        let from = self.anchor.unwrap_or_else(|| self.offset());
        self.caret.press(&self.rows, key, page_rows);
        self.anchor = Some(from);
        self.reveal();
    }

    /// Ctrl+Left or Ctrl+Right: moves by word. With `extend` (Shift held) it selects.
    pub fn word_key(&mut self, forward: bool, extend: bool) {
        self.rect = None;
        let from = self.anchor.filter(|_| extend).unwrap_or_else(|| self.offset());
        let to = word_edge(self.buf.as_str(), self.offset(), forward);
        self.caret = CaretState::at(self.locate(to));
        self.anchor = extend.then_some(from);
        self.reveal();
    }

    #[cfg(test)]
    pub fn set_selection_for_test(&mut self, from: usize, to: usize) {
        self.rect = None;
        self.anchor = Some(from);
        self.caret = CaretState::at(self.locate(to));
    }

    /// Ctrl+A: selects the whole note.
    pub fn select_all(&mut self) {
        self.rect = None;
        self.anchor = Some(0);
        self.caret = CaretState::at(self.locate(self.buf.as_str().len()));
        self.reveal();
    }

    /// The selected byte ranges: the Alt+drag rectangle's rows, or the one range
    /// between the anchor and the caret. Empty when nothing is selected.
    fn selected_ranges(&self) -> Vec<std::ops::Range<usize>> {
        if self.rect.is_some() {
            return self.rect_selection();
        }
        self.selection().into_iter().collect()
    }

    /// The selected text, with a rectangle's rows joined by newlines. Wiped on drop.
    pub fn selected_text(&self) -> Zeroizing<String> {
        let ranges = self.selected_ranges();
        let n = ranges.iter().map(|r| r.len() + 1).sum();
        let mut out = Zeroizing::new(String::with_capacity(n));
        for (i, r) in ranges.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            out.push_str(&self.buf.as_str()[r.clone()]);
        }
        out
    }

    /// Deletes the selection, if any. Returns whether it deleted anything.
    pub fn cut_selection(&mut self) -> Result<bool> {
        let Some((edits, first, before)) = self.remove_selection() else { return Ok(false) };
        self.history.record(Kind::Other, edits, before, first);
        self.changed(first)?;
        Ok(true)
    }

    /// Takes the selected text out of the buffer. Returns the removal edits, where the
    /// caret should land, and where it was, or None when nothing is selected. The caller
    /// records the history entry and reshapes.
    fn remove_selection(&mut self) -> Option<(Vec<Edit>, usize, usize)> {
        let ranges = self.selected_ranges();
        let first = ranges.first().map(|r| r.start)?;
        let before = self.offset();
        let mut edits = Vec::new();
        for r in ranges.into_iter().rev() {
            edits.push(Edit::remove(r.start, &self.buf.as_str()[r.clone()]));
            self.buf.delete(r);
        }
        Some((edits, first, before))
    }

    /// Pastes `text` at the caret, in place of a selected range.
    pub fn paste(&mut self, text: &str) -> Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        let before = self.offset();
        let mut at = before;
        let mut edits = Vec::new();
        if self.rect.is_none()
            && let Some(r) = self.selection()
        {
            at = r.start;
            edits.push(Edit::remove(at, &self.buf.as_str()[r.clone()]));
            self.buf.delete(r);
        }
        self.buf.insert(at, text);
        edits.push(Edit::insert(at, text));
        self.history.record(Kind::Other, edits, before, at + text.len());
        self.changed(at + text.len())
    }

    /// Puts `![image](nm:id)` on a line of its own at the caret, in place of a selected range.
    /// The caret ends on the line after it.
    pub fn insert_image(&mut self, id: &str) -> Result<()> {
        let at = self.selection().map_or(self.offset(), |r| r.start);
        let lead = if at > 0 && !self.buf.as_str()[..at].ends_with('\n') { "\n" } else { "" };
        self.paste(&format!("{lead}![image](nm:{id})\n"))
    }

    /// The byte offset nearest to a point, given in view pixels from the text
    /// area's top-left corner.
    fn hit(&self, x: f32, y: f32) -> usize {
        // Over a drawn grid, the cell's own text answers, since the hidden source sits elsewhere.
        let (px, py) = (x + self.scroll.left, y + self.scroll.top);
        for (i, t) in self.tables.iter().enumerate().filter(|(_, t)| t.grid) {
            if let Some(at) = table::hit(t, self.buf.as_str(), 0.0, &self.table_rows(i), px, py) {
                return at;
            }
        }
        let c = hit_test(&self.rows, &self.tops, x + self.scroll.left, y + self.scroll.top);
        self.offset_of(c)
    }

    /// The byte offset of the character drawn under a point in view pixels, or None over blank space.
    /// Hidden marks have no glyph, so they never answer.
    fn glyph_at(&self, x: f32, y: f32) -> Option<usize> {
        let (x, y) = (x + self.scroll.left, y + self.scroll.top);
        if x < 0.0 || y < 0.0 {
            return None;
        }
        let row = self.rows.get(row_at(&self.tops, y))?;
        let mut left = 0.0;
        for (i, adv) in row.advances.iter().enumerate() {
            left += adv;
            if x < left {
                return row.starts.get(i).map(|s| *s as usize);
            }
        }
        None
    }

    /// The target of the link drawn at a point in view pixels.
    pub fn link_at(&self, x: f32, y: f32) -> Option<&str> {
        let at = self.glyph_at(x, y)?;
        self.links.iter().find(|l| l.0 <= at && at < l.1).map(|l| l.2.as_str())
    }

    fn task_at(&self, x: f32, y: f32) -> Option<crate::markdown::Task> {
        let at = self.glyph_at(x, y)? as u32;
        self.tasks.iter().copied().find(|t| t.open <= at && at < t.open + 3)
    }

    pub fn has_task_at(&self, x: f32, y: f32) -> bool {
        self.task_at(x, y).is_some()
    }

    /// Flips the task box drawn at a point between `[ ]` and `[x]`, as one undoable edit.
    /// The caret stays where it was. Returns whether there was a box.
    pub fn toggle_task_at(&mut self, x: f32, y: f32) -> Result<bool> {
        let Some(task) = self.task_at(x, y) else { return Ok(false) };
        self.flip_task(task)?;
        Ok(true)
    }

    fn flip_task(&mut self, task: crate::markdown::Task) -> Result<()> {
        let at = task.open as usize + 1;
        let new = if task.checked { " " } else { "x" };
        // A box the text no longer matches (an uppercase X) flips by its real letter.
        let old = self.buf.as_str()[at..at + 1].to_string();
        let keep = self.offset();
        self.buf.delete(at..at + 1);
        self.buf.insert(at, new);
        self.history.record(Kind::Other, vec![Edit::remove(at, &old), Edit::insert(at, new)], keep, keep);
        self.changed(keep)
    }

    /// Runs an autoformat rule on the text and the selection. The rules read the note as UTF-16
    /// with a lone CR between lines, so the text is converted for them and the edit is mapped
    /// back to bytes. The edit is one undo step. Returns false when the rule declined.
    pub fn format(&mut self, rule: impl FnOnce(&[u16], (u32, u32)) -> Option<crate::autoformat::Edit>) -> Result<bool> {
        let (units, at) = rule_units(self.buf.as_str());
        let unit_of = |byte: usize| at.partition_point(|b| *b < byte).min(units.len()) as u32;
        let (from, to) = match self.rect {
            Some(_) => (self.offset(), self.offset()),
            None => self.selection().map_or((self.offset(), self.offset()), |r| (r.start, r.end)),
        };
        let Some(edit) = rule(&units, (unit_of(from), unit_of(to))) else { return Ok(false) };
        let (start, end) = (at[edit.start as usize], at[edit.end as usize]);
        let insert = edit.insert.replace('\r', "\n");
        let before = self.offset();
        let mut edits = Vec::new();
        if start != end {
            edits.push(Edit::remove(start, &self.buf.as_str()[start..end]));
            self.buf.delete(start..end);
        }
        if !insert.is_empty() {
            self.buf.insert(start, &insert);
            edits.push(Edit::insert(start, &insert));
        }
        let (_, after) = rule_units(self.buf.as_str());
        let pick = |u: u32| after[(u as usize).min(after.len() - 1)];
        let (anchor, caret) = (pick(edit.select.0), pick(edit.select.1));
        if !edits.is_empty() {
            self.history.record(Kind::Other, edits, before, caret);
        }
        self.changed(caret)?;
        if anchor != caret {
            self.anchor = Some(anchor);
        }
        Ok(true)
    }

    /// Ctrl+Enter: checks or unchecks the task on the caret's line, as one undoable edit.
    /// Returns whether the line had a task.
    pub fn toggle_task_on_caret_line(&mut self) -> Result<bool> {
        let line = line_span(self.buf.as_str(), self.offset());
        let Some(task) = self.tasks.iter().copied().find(|t| line.contains(&(t.open as usize))) else {
            return Ok(false);
        };
        self.flip_task(task)?;
        Ok(true)
    }

    /// The note as find and Search all read it: UTF-16 with one CR for each line break, the same
    /// units `search::find_all` and `search::snippet` take. The copy wipes on drop.
    pub fn search_units(&self) -> Zeroizing<Vec<u16>> {
        Zeroizing::new(rule_units(self.buf.as_str()).0)
    }

    /// The selection as `(start, end)` in UTF-16 units of `search_units`, the caret twice when
    /// nothing is selected.
    pub fn selection_units(&self) -> (u32, u32) {
        let (units, at) = rule_units(self.buf.as_str());
        let units = Zeroizing::new(units);
        let unit_of = |byte: usize| at.partition_point(|b| *b < byte).min(units.len()) as u32;
        let (a, b) = self.selection().map_or((self.offset(), self.offset()), |r| (r.start, r.end));
        (unit_of(a), unit_of(b))
    }

    /// Selects a range given in UTF-16 units of `search_units` and scrolls to show it.
    /// The caret ends at `end`, so Shift+arrows grow the match from there.
    pub fn select_and_reveal(&mut self, start: u32, end: u32) {
        let (units, at) = rule_units(self.buf.as_str());
        let _wipe = Zeroizing::new(units);
        let byte = |u: u32| at[(u as usize).min(at.len() - 1)];
        let (from, to) = (byte(start), byte(end));
        self.rect = None;
        self.caret = CaretState::at(self.locate(to));
        self.anchor = (from != to).then_some(from);
        self.reveal();
    }

    /// Finds `needle`, ignoring case, after `from` (or before it when `forward` is false), in
    /// units of `search_units`. It wraps around the end of the note. Returns the match range.
    pub fn find(&self, needle: &[u16], from: u32, forward: bool) -> Option<(u32, u32)> {
        let units = self.search_units();
        let all = crate::search::find_all(&units, needle, usize::MAX);
        if forward {
            all.iter().find(|m| m.0 >= from).or(all.first()).copied()
        } else {
            all.iter().rev().find(|m| m.1 <= from).or(all.last()).copied()
        }
    }

    /// Counts the matches of `needle` and says which one starts at `at`, 1-based, 0 for none.
    /// The count stops at 10000.
    pub fn count_matches(&self, needle: &[u16], at: u32) -> (usize, usize) {
        let units = self.search_units();
        let all = crate::search::find_all(&units, needle, 10_000);
        (all.len(), all.iter().position(|m| m.0 == at).map_or(0, |i| i + 1))
    }

    /// Counts a left press toward a double or triple click. `time` is in ms.
    pub fn count_click(&mut self, time: u32, x: i32, y: i32, max_ms: u32, max_dist: i32) -> u32 {
        self.clicks.register(time, x, y, max_ms, max_dist)
    }

    /// A left press at a point in view pixels. One click puts the caret there,
    /// or with `shift` extends the selection to it. Two select the word, three
    /// the paragraph.
    pub fn mouse_down(&mut self, x: f32, y: f32, shift: bool, clicks: u32) {
        self.rect = None;
        let at = self.hit(x, y);
        let text = self.buf.as_str();
        self.unit = match clicks {
            2 => Unit::Word,
            3.. => Unit::Para,
            _ => Unit::Char,
        };
        if shift && self.unit == Unit::Char {
            let from = self.anchor.unwrap_or_else(|| self.offset());
            self.origin = from..from;
            self.anchor = Some(from);
            self.caret = CaretState::at(self.locate(at));
        } else {
            self.origin = match self.unit {
                Unit::Char => at..at,
                Unit::Word => word_range(text, at),
                Unit::Para => para_range(text, at),
            };
            self.anchor = Some(self.origin.start);
            self.caret = CaretState::at(self.locate(self.origin.end));
        }
        self.reveal();
    }

    /// An Alt+left press: starts a rectangle at a point in view pixels. Dragging
    /// then grows it, and `rect_selection` lists the text inside.
    pub fn rect_down(&mut self, x: f32, y: f32) {
        let p = (x + self.scroll.left, y + self.scroll.top);
        self.anchor = None;
        self.unit = Unit::Char;
        self.rect = Some([p, p]);
        let at = self.hit(x, y);
        self.caret = CaretState::at(self.locate(at));
        self.reveal();
    }

    /// The text inside the Alt+drag rectangle, one byte range per row it
    /// crosses. A row too short to reach the rectangle's left edge, and a
    /// rectangle with no width, give no range.
    pub fn rect_selection(&self) -> Vec<std::ops::Range<usize>> {
        let Some([a, b]) = self.rect else { return Vec::new() };
        let (r0, r1) = (row_at(&self.tops, a.1.min(b.1)), row_at(&self.tops, a.1.max(b.1)));
        let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
        (r0..=r1)
            .filter_map(|row| {
                let y = self.tops[row];
                let from = self.offset_of(hit_test(&self.rows, &self.tops, x0, y));
                let to = self.offset_of(hit_test(&self.rows, &self.tops, x1, y));
                (from < to).then_some(from..to)
            })
            .collect()
    }

    /// The pointer moved with the left button held: grows the selection from
    /// the press, by whole words or paragraphs after a double or triple click.
    pub fn mouse_drag(&mut self, x: f32, y: f32) {
        if let Some(r) = &mut self.rect {
            r[1] = (x + self.scroll.left, y + self.scroll.top);
            let at = self.hit(x, y);
            self.caret = CaretState::at(self.locate(at));
            self.reveal();
            return;
        }
        let at = self.hit(x, y);
        let text = self.buf.as_str();
        let grown = match self.unit {
            Unit::Char => at..at,
            Unit::Word => word_range(text, at),
            Unit::Para => para_range(text, at),
        };
        let (anchor, to) = if grown.start < self.origin.start {
            (self.origin.end, grown.start)
        } else {
            (self.origin.start, grown.end)
        };
        self.anchor = Some(anchor);
        self.caret = CaretState::at(self.locate(to));
        self.reveal();
    }

    /// A plain left press at a point. When the press lands on selected text it
    /// starts a drag of that text and returns true; the selection stays.
    pub fn drag_press(&mut self, x: f32, y: f32) -> bool {
        let Some(r) = self.selection() else { return false };
        if self.rect.is_some() {
            return false;
        }
        let at = self.hit(x, y);
        if at < r.start || at >= r.end {
            return false;
        }
        self.drag = Some((r, false));
        true
    }

    /// Whether a drag of selected text is in progress.
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// The pointer moved during a drag of selected text.
    pub fn drag_move(&mut self) {
        if let Some(d) = &mut self.drag {
            d.1 = true;
        }
    }

    /// The button came up. A press that never moved is a click and puts the
    /// caret there. Otherwise the selected text moves to the point, or with
    /// `copy` a copy goes there, and the placed text ends up selected. A drop
    /// inside the selection itself changes nothing.
    pub fn drag_drop(&mut self, x: f32, y: f32, copy: bool) -> Result<()> {
        let Some((r, moved)) = self.drag.take() else { return Ok(()) };
        let at = self.hit(x, y);
        if !moved {
            self.anchor = None;
            self.caret = CaretState::at(self.locate(at));
            self.reveal();
            return Ok(());
        }
        if at >= r.start && at <= r.end {
            return Ok(());
        }
        let text = Zeroizing::new(self.buf.as_str()[r.clone()].to_owned());
        let n = text.len();
        let before = self.offset();
        let mut edits = Vec::new();
        let start = if copy {
            self.buf.insert(at, &text);
            edits.push(Edit::insert(at, &text));
            at
        } else if at > r.end {
            self.buf.insert(at, &text);
            edits.push(Edit::insert(at, &text));
            self.buf.delete(r.clone());
            edits.push(Edit::remove(r.start, &text));
            at - n
        } else {
            self.buf.delete(r.clone());
            edits.push(Edit::remove(r.start, &text));
            self.buf.insert(at, &text);
            edits.push(Edit::insert(at, &text));
            at
        };
        self.history.record(Kind::Other, edits, before, start + n);
        self.changed(start + n)?;
        self.anchor = Some(start);
        Ok(())
    }

    /// The button came up outside this text area. Ends the drag with nothing
    /// changed, and the selection stays.
    pub fn drag_cancel(&mut self) {
        self.drag = None;
    }

    /// The button came up over another note. Ends the drag and hands the
    /// dragged text to `put`, unless the press never moved. When `put`
    /// succeeds and `copy` is false, the text leaves this note as one
    /// undoable step.
    pub fn drag_out(&mut self, copy: bool, put: impl FnOnce(&str) -> Result<()>) -> Result<()> {
        let Some((r, true)) = self.drag.take() else { return Ok(()) };
        let text = Zeroizing::new(self.buf.as_str()[r.clone()].to_owned());
        put(&text)?;
        if !copy {
            let before = self.offset();
            self.buf.delete(r.clone());
            self.history.record(Kind::Other, vec![Edit::remove(r.start, &text)], before, r.start);
            self.changed(r.start)?;
        }
        Ok(())
    }

    /// Puts dropped text at a point in view pixels, or at the caret when
    /// `at` is None, as one undoable step. The placed text ends up selected.
    pub fn drop_text(&mut self, at: Option<(f32, f32)>, text: &str) -> Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        let before = self.offset();
        let at = at.map_or(before, |(x, y)| self.hit(x, y));
        self.buf.insert(at, text);
        self.history.record(Kind::Other, vec![Edit::insert(at, text)], before, at + text.len());
        self.changed(at + text.len())?;
        self.anchor = Some(at);
        Ok(())
    }

    /// Ctrl+Z: undoes the newest step and puts the caret where it began.
    /// Returns whether there was a step.
    pub fn undo(&mut self) -> Result<bool> {
        let Some(step) = self.history.take_undo() else { return Ok(false) };
        for e in step.edits.iter().rev() {
            self.splice(e.at, e.new.len(), e.old.as_str());
        }
        let caret = step.before.min(self.buf.len());
        self.history.done_undo(step);
        self.changed(caret)?;
        Ok(true)
    }

    /// Ctrl+Y: redoes the step Ctrl+Z took back. Returns whether there was one.
    pub fn redo(&mut self) -> Result<bool> {
        let Some(step) = self.history.take_redo() else { return Ok(false) };
        for e in &step.edits {
            self.splice(e.at, e.old.len(), e.new.as_str());
        }
        let caret = step.after.min(self.buf.len());
        self.history.done_redo(step);
        self.changed(caret)?;
        Ok(true)
    }

    fn splice(&mut self, at: usize, remove: usize, text: &str) {
        self.buf.delete(at..at + remove);
        self.buf.insert(at, text);
    }

    /// Locking: hands the undo and redo steps to `seal` (the vault key's cipher) and drops the
    /// plaintext. Keep the result in memory only. None when there is nothing to undo or redo.
    pub fn seal_history(&mut self, seal: impl FnOnce(&[u8]) -> Vec<u8>) -> Option<Sealed> {
        self.history.seal(seal)
    }

    /// Unlocking: puts a sealed history back. One that does not open leaves the history empty.
    pub fn restore_history(&mut self, sealed: Sealed, open: impl FnOnce(&[u8]) -> Option<Zeroizing<Vec<u8>>>) {
        self.history = History::open(sealed, open);
    }

    /// Replaces the note with `text` (line breaks as LF, CRLF or CR) as a fresh load: no undo step,
    /// no change notice, the caret and the view at the top. The old text is wiped.
    pub fn load(&mut self, text: &str) {
        let lf = crate::secret::replace(text, "\r\n", "\n");
        let lf = crate::secret::replace(&lf, "\r", "\n");
        self.history.clear();
        self.buf.clear();
        self.buf.insert(0, &lf);
        self.scroll = Scroll::default();
        let _ = self.reshape(0);
    }

    /// The bytes of one of this note's images, for export.
    pub fn image_bytes(&self, id: &str) -> Option<Zeroizing<Vec<u8>>> {
        self.source.as_ref()?.load(id)
    }

    /// Wipes the text, the undo steps and the shaped rows' offsets, as the note closes or locks.
    pub fn wipe(&mut self) {
        self.history.clear();
        self.buf.clear();
        self.set_rows(vec![ShapedLine::default()]);
        self.looks = Vec::new();
        self.heads = Vec::new();
        self.tables = Vec::new();
        self.images = Vec::new();
        self.tasks = Vec::new();
        self.links = Vec::new();
        self.source = None;
        self.pictures.clear();
        self.reveal = 0..1;
        self.caret = CaretState::default();
        self.scroll = Scroll::default();
    }
}

/// The byte range of the line that holds `at`, one past its line break, so a
/// line's start is in the range only for that line.
/// The note as the autoformat rules read it: UTF-16 with one CR for each line break, and the
/// byte offset of each unit and of the end.
fn rule_units(text: &str) -> (Vec<u16>, Vec<usize>) {
    let mut units = Vec::with_capacity(text.len());
    let mut at = Vec::with_capacity(text.len() + 1);
    let mut chars = text.char_indices().peekable();
    while let Some((b, c)) = chars.next() {
        if c == '\r' && chars.peek().is_some_and(|n| n.1 == '\n') {
            chars.next();
        }
        let mut buf = [0u16; 2];
        let encoded: &[u16] = if c == '\n' || c == '\r' { &[b'\r' as u16] } else { c.encode_utf16(&mut buf) };
        for u in encoded {
            units.push(*u);
            at.push(b);
        }
    }
    at.push(text.len());
    (units, at)
}

fn line_span(text: &str, at: usize) -> std::ops::Range<usize> {
    let at = at.min(text.len());
    let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let end = text[at..].find('\n').map_or(text.len(), |i| at + i);
    start..end + 1
}

/// What a mouse press selects: a point, a word or a paragraph.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Unit {
    Char,
    Word,
    Para,
}

/// Counts left presses that land close together in time and place.
#[derive(Default)]
struct Clicks {
    last: Option<(u32, i32, i32)>,
    count: u32,
}

impl Clicks {
    /// 1 for a lone press, then 2, then 3. A fourth starts over at 1.
    fn register(&mut self, time: u32, x: i32, y: i32, max_ms: u32, max_dist: i32) -> u32 {
        let near = self.last.is_some_and(|(t, lx, ly)| {
            time.wrapping_sub(t) <= max_ms && (x - lx).abs() <= max_dist && (y - ly).abs() <= max_dist
        });
        self.count = if near { self.count % 3 + 1 } else { 1 };
        self.last = Some((time, x, y));
        self.count
    }
}

#[derive(PartialEq)]
enum Class {
    Space,
    Word,
    Other,
}

fn class(c: char) -> Class {
    if c.is_whitespace() {
        Class::Space
    } else if c.is_alphanumeric() || c == '_' {
        Class::Word
    } else {
        Class::Other
    }
}

/// The byte offset a word jump from `at` lands on. Forward skips the rest of
/// the current word, then the spaces after it. Backward skips the spaces
/// before the caret, then the word.
fn word_edge(text: &str, at: usize, forward: bool) -> usize {
    if forward {
        let mut it = text[at..].char_indices().peekable();
        let first = it.peek().map(|&(_, c)| class(c));
        if first.is_none() {
            return at;
        }
        if first != Some(Class::Space) {
            while it.next_if(|&(_, c)| Some(class(c)) == first).is_some() {}
        }
        while it.next_if(|&(_, c)| class(c) == Class::Space).is_some() {}
        at + it.peek().map_or(text.len() - at, |&(i, _)| i)
    } else {
        let mut it = text[..at].char_indices().rev().peekable();
        while it.next_if(|&(_, c)| class(c) == Class::Space).is_some() {}
        let kind = it.peek().map(|&(_, c)| class(c));
        while it.next_if(|&(_, c)| Some(class(c)) == kind).is_some() {}
        it.peek().map_or(0, |&(i, c)| i + c.len_utf8())
    }
}

/// The word, or the run of spaces or punctuation, that holds byte offset `at`.
/// A line break is a run of its own.
fn word_range(text: &str, at: usize) -> std::ops::Range<usize> {
    let next = text[at..].chars().next();
    let Some(c) = next.or_else(|| text[..at].chars().next_back()) else { return at..at };
    let pivot = if next.is_some() { at } else { at - c.len_utf8() };
    if c == '\r' || c == '\n' {
        let start = if c == '\n' && text[..pivot].ends_with('\r') { pivot - 1 } else { pivot };
        let end = if c == '\r' && text[pivot + 1..].starts_with('\n') { pivot + 2 } else { pivot + 1 };
        return start..end;
    }
    let kind = class(c);
    let same = |c: char| class(c) == kind && c != '\r' && c != '\n';
    let start = text[..pivot].char_indices().rev().take_while(|&(_, c)| same(c)).last().map_or(pivot, |(i, _)| i);
    let end = pivot + text[pivot..].char_indices().find(|&(_, c)| !same(c)).map_or(text.len() - pivot, |(i, _)| i);
    start..end
}

/// The line, up to and including its break, that holds byte offset `at`.
fn para_range(text: &str, at: usize) -> std::ops::Range<usize> {
    let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let end = text[at..].find('\n').map_or(text.len(), |i| at + i + 1);
    start..end
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    use windows::core::w;

    thread_local! {
        static CHANGES: Cell<u32> = const { Cell::new(0) };
    }

    fn bump() {
        CHANGES.with(|c| c.set(c.get() + 1));
    }

    fn doc(width: f32) -> Document {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        CHANGES.with(|c| c.set(0));
        Document::new(Renderer::new(w!("Segoe UI"), 20.0).unwrap(), width, Box::new(bump)).unwrap()
    }

    fn type_str(d: &mut Document, s: &str) {
        for u in s.encode_utf16() {
            d.char(u).unwrap();
        }
    }

    fn find_text(d: &Document, needle: &str, from: u32, forward: bool) -> Option<(u32, u32)> {
        let n: Vec<u16> = needle.encode_utf16().collect();
        d.find(&n, from, forward)
    }

    #[test]
    fn find_steps_forward_and_back_and_wraps() {
        let mut d = doc(400.0);
        type_str(&mut d, "Cat sat\nthe CAT\ncat");
        // 0..3, 12..15, 16..19 in units, with a CR for each line break.
        assert_eq!(find_text(&d, "cat", 0, true), Some((0, 3)));
        assert_eq!(find_text(&d, "cat", 3, true), Some((12, 15)));
        assert_eq!(find_text(&d, "cat", 15, true), Some((16, 19)));
        // F3 on the last match goes to the first.
        assert_eq!(find_text(&d, "cat", 19, true), Some((0, 3)));
        // Shift+F3 goes back, and from the first match wraps to the last.
        assert_eq!(find_text(&d, "cat", 16, false), Some((12, 15)));
        assert_eq!(find_text(&d, "cat", 0, false), Some((16, 19)));
        assert_eq!(find_text(&d, "dog", 0, true), None);
        assert_eq!(find_text(&d, "dog", 0, false), None);
    }

    #[test]
    fn find_with_no_match_leaves_the_selection_alone() {
        let mut d = doc(400.0);
        type_str(&mut d, "one two three");
        d.select_and_reveal(4, 7);
        let n: Vec<u16> = "zzz".encode_utf16().collect();
        assert_eq!(d.find(&n, 7, true), None);
        assert_eq!(d.find(&n, 4, false), None);
        assert_eq!(d.selection_units(), (4, 7));
        assert_eq!(d.count_matches(&n, 4), (0, 0));
    }

    #[test]
    fn count_matches_says_which_one_is_selected() {
        let mut d = doc(400.0);
        type_str(&mut d, "a b a b a");
        let n: Vec<u16> = "a".encode_utf16().collect();
        assert_eq!(d.count_matches(&n, 4), (3, 2));
        assert_eq!(d.count_matches(&n, 8), (3, 3));
        assert_eq!(d.count_matches(&n, 0), (3, 1));
        assert_eq!(d.count_matches(&n, 1), (3, 0));
        let none: Vec<u16> = "z".encode_utf16().collect();
        assert_eq!(d.count_matches(&none, 0), (0, 0));
    }

    #[test]
    fn select_and_reveal_works_in_utf16_units_past_emoji() {
        let mut d = doc(400.0);
        type_str(&mut d, "😀 one\ntwo");
        // The emoji is two units and four bytes; "one" is units 3..6, bytes 5..8; "two" is units 7..10.
        d.select_and_reveal(3, 6);
        assert_eq!(d.selection(), Some(5..8));
        assert_eq!(d.selection_units(), (3, 6));
        assert_eq!(d.offset(), 8);
        d.select_and_reveal(7, 10);
        assert_eq!(d.selection(), Some(9..12));
        // A collapsed range puts the caret there and selects nothing.
        d.select_and_reveal(3, 3);
        assert_eq!(d.selection(), None);
        assert_eq!(d.selection_units(), (3, 3));
    }

    #[test]
    fn find_scrolls_to_a_match_below_the_view() {
        let mut d = doc(400.0);
        d.set_view_height(100.0);
        let lines: Vec<String> = (0..60).map(|i| format!("line {i}")).collect();
        type_str(&mut d, &lines.join("\n"));
        d.select_and_reveal(0, 0);
        let top = d.top();
        let n: Vec<u16> = "line 55".encode_utf16().collect();
        let (a, b) = d.find(&n, 0, true).unwrap();
        d.select_and_reveal(a, b);
        assert!(d.top() > top, "the view scrolled down to the match");
    }

    #[test]
    fn decoder_joins_surrogate_pairs_and_drops_strays() {
        let mut d = CharDecoder::default();
        let units: Vec<u16> = "😀".encode_utf16().collect();
        assert_eq!(d.feed(units[0]), None);
        assert_eq!(d.feed(units[1]), Some('😀'));
        assert_eq!(d.feed(0xDC00), None);
        assert_eq!(d.feed(0xD83D), None);
        assert_eq!(d.feed(u16::from(b'a')), Some('a'));
        assert_eq!(d.feed(0xDE00), None);
    }

    #[test]
    fn typing_backspace_delete_and_enter_edit_the_text() {
        let mut d = doc(400.0);
        type_str(&mut d, "helo");
        d.key(CaretKey::Left, 10);
        d.char(u16::from(b'l')).unwrap();
        assert_eq!(d.text(), "hello");
        assert_eq!(d.offset(), 4);
        d.char(0x08).unwrap();
        assert_eq!(d.text(), "helo");
        d.delete().unwrap();
        assert_eq!(d.text(), "hel");
        d.char(0x0D).unwrap();
        type_str(&mut d, "x");
        assert_eq!(d.text(), "hel\nx");
        assert_eq!(d.rows().len(), 2);
        assert_eq!(d.offset(), 5);
        // Backspace at the start of a row joins the lines; at the very start it does nothing.
        d.char(0x08).unwrap();
        d.char(0x08).unwrap();
        assert_eq!(d.text(), "hel");
        for _ in 0..5 {
            d.char(0x08).unwrap();
        }
        assert_eq!(d.text(), "");
        d.delete().unwrap();
        assert_eq!(d.text(), "");
    }

    #[test]
    fn emoji_and_other_non_ascii_go_into_the_note() {
        let mut d = doc(400.0);
        type_str(&mut d, "a😀é");
        assert_eq!(d.text(), "a😀é");
        assert_eq!(d.offset(), d.text().len());
        // One Backspace removes the whole emoji, not half of it.
        d.key(CaretKey::Left, 10);
        d.char(0x08).unwrap();
        assert_eq!(d.text(), "aé");
        // Control characters other than Tab, Backspace and Enter are ignored.
        d.char(0x01).unwrap();
        d.char(0x7F).unwrap();
        d.char(0x09).unwrap();
        assert_eq!(d.text(), "a\té");
    }

    #[test]
    fn every_edit_calls_the_save_hook_and_moves_nothing_else() {
        let mut d = doc(400.0);
        type_str(&mut d, "ab");
        d.char(0x08).unwrap();
        d.delete().unwrap();
        assert_eq!(CHANGES.with(Cell::get), 3);
        // A key that changes nothing, or a caret move, does not call it.
        d.char(0x08).unwrap();
        d.char(0x08).unwrap();
        let before = CHANGES.with(Cell::get);
        d.char(0x08).unwrap();
        d.key(CaretKey::Home, 10);
        assert_eq!(CHANGES.with(Cell::get), before);
    }

    #[test]
    fn the_caret_stays_on_its_text_across_wraps_and_resizes() {
        let mut d = doc(400.0);
        type_str(&mut d, "alpha beta gamma delta epsilon zeta eta theta");
        assert_eq!(d.offset(), d.text().len());
        d.resize(120.0).unwrap();
        assert!(d.rows().len() > 2);
        assert_eq!(d.offset(), d.text().len());
        // Click-free navigation: Home then typing lands at the start of the last row.
        d.key(CaretKey::Home, 10);
        let at = d.offset();
        d.char(u16::from(b'#')).unwrap();
        assert_eq!(d.text().as_bytes()[at], b'#');
        assert_eq!(d.offset(), at + 1);
        d.resize(400.0).unwrap();
        assert_eq!(d.offset(), at + 1);
        // Wrapped text maps every column to an offset that is a char boundary.
        d.resize(100.0).unwrap();
        for row in 0..d.rows().len() {
            d.caret = CaretState::at(Caret { row, col: 0 });
            assert!(d.text().is_char_boundary(d.offset()));
        }
    }

    #[test]
    fn offsets_follow_multibyte_text_and_crlf() {
        let mut d = doc(400.0);
        d.insert("é😀b\r\nline two").unwrap();
        assert_eq!(d.offset(), d.text().len());
        d.key(CaretKey::Up, 10);
        d.key(CaretKey::End, 10);
        assert_eq!(d.offset(), "é😀b".len());
        d.key(CaretKey::Left, 10);
        assert_eq!(d.offset(), "é😀".len());
        d.key(CaretKey::Left, 10);
        assert_eq!(d.offset(), "é".len());
        // Delete and Backspace take a CRLF pair as one.
        d.key(CaretKey::End, 10);
        d.delete().unwrap();
        assert_eq!(d.text(), "é😀bline two");
    }

    #[test]
    fn typing_past_the_bottom_scrolls_and_the_wheel_moves_by_lines() {
        let mut d = doc(300.0);
        let lh = d.renderer().line_height();
        d.set_view_height(lh * 3.0);
        for _ in 0..10 {
            type_str(&mut d, "x\r");
        }
        // 11 rows, caret on the last, so the view ends at the last row.
        assert_eq!(d.rows().len(), 11);
        assert!((d.top() - lh * 8.0).abs() < 0.01);
        d.wheel(120, 3);
        assert!((d.top() - lh * 5.0).abs() < 0.01);
        // Typing again brings the caret back into view.
        type_str(&mut d, "y");
        assert!((d.top() - lh * 8.0).abs() < 0.01);
        d.wipe();
        assert_eq!(d.top(), 0.0);
    }

    #[test]
    fn a_taller_row_moves_the_rows_under_it() {
        let mut d = doc(300.0);
        d.load("one\ntwo\nthree");
        let lh = d.renderer().line_height();
        // Every row the same height: the tops are multiples of it.
        assert_eq!(d.tops(), &[0.0, lh, 2.0 * lh, 3.0 * lh][..]);
        d.set_view_height(lh * 100.0);
        let mut rows = std::mem::take(&mut d.rows);
        rows[1].height = lh * 3.0;
        d.set_rows(rows);
        assert_eq!(d.tops(), &[0.0, lh, 4.0 * lh, 5.0 * lh][..]);
        // A click two lines into the tall row is on it, and one below it is on the last row.
        d.mouse_down(1.0, 3.0 * lh, false, 1);
        assert_eq!(d.caret.caret.row, 1);
        d.mouse_down(1.0, 4.5 * lh, false, 1);
        assert_eq!(d.caret.caret.row, 2);
        // The caret draws at the top of its row, with that row's height.
        assert_eq!(d.caret_point().1, 4.0 * lh);
        d.mouse_down(1.0, 2.0 * lh, false, 1);
        assert_eq!(d.caret_point().1, lh);
        assert_eq!(d.caret_height(), 3.0 * lh);
        // The selection of the tall row covers its whole height, and the content is taller.
        d.key(CaretKey::End, 10);
        d.select_key(CaretKey::Home, 10);
        let rects = d.selection_rects();
        assert_eq!((rects[0].1, rects[0].3), (lh, 4.0 * lh));
        assert_eq!(d.content_h(), 5.0 * lh);
    }

    #[test]
    fn the_caret_and_selection_follow_text_order_through_a_hebrew_word() {
        let mut d = doc(600.0);
        // a0 b1 space2, letters at 3 5 7, space 9, c10 d11.
        type_str(&mut d, "ab \u{5E9}\u{5DC}\u{5D5} cd");
        d.key(CaretKey::DocStart, 10);
        let mut seen = vec![d.offset()];
        for _ in 0..9 {
            d.key(CaretKey::Right, 10);
            seen.push(d.offset());
        }
        assert_eq!(seen, [0, 1, 2, 3, 5, 7, 9, 10, 11, 12]);
        // The caret before the first Hebrew letter sits at its right edge, past the other two.
        d.key(CaretKey::DocStart, 10);
        for _ in 0..3 {
            d.key(CaretKey::Right, 10);
        }
        let row = &d.rows()[0];
        let word: f32 = row.advances[3..6].iter().sum();
        let before_word = row.advances[..3].iter().sum::<f32>();
        assert!((d.caret_point().0 - (before_word + word)).abs() < 0.01);
        // Selecting the first two letters in text order covers one box of exactly their width.
        d.select_key(CaretKey::Right, 10);
        d.select_key(CaretKey::Right, 10);
        assert_eq!(d.selection(), Some(3..7));
        let rects = d.selection_rects();
        assert_eq!(rects.len(), 1);
        let (l, _, r, _) = rects[0];
        let w: f32 = d.rows()[0].advances[4..6].iter().sum();
        assert!((r - l - w).abs() < 0.01 && (r - (before_word + word)).abs() < 0.01);
        // A click on the left half of the leftmost drawn letter puts the caret after it.
        d.mouse_down(before_word + 1.0, 1.0, false, 1);
        assert_eq!(d.offset(), 9);
    }

    #[test]
    fn wrap_off_keeps_one_row_per_line_and_scrolls_sideways_to_the_caret() {
        let mut d = doc(120.0);
        type_str(&mut d, "alpha beta gamma delta epsilon zeta eta theta");
        assert!(d.rows().len() > 1);
        d.set_wrap(false).unwrap();
        assert_eq!(d.rows().len(), 1);
        assert!(d.content_w() > 120.0);
        // The caret is at the end, so the view moved right to show it.
        assert!(d.left() > 0.0);
        assert!((d.left() + d.view_w() - d.content_w()).abs() < 0.01);
        assert_eq!(d.offset(), d.text().len());
        // Home brings the caret and the view back to the start.
        d.key(CaretKey::Home, 10);
        assert_eq!(d.left(), 0.0);
        // Typing at the end scrolls right again.
        d.key(CaretKey::End, 10);
        type_str(&mut d, "!");
        assert!(d.left() > 0.0);
        // The scrollbar sets the offset, kept inside the text.
        d.scroll_to_x(10_000.0);
        assert!((d.left() - (d.content_w() - d.view_w())).abs() < 0.01);
        // Wrap on again: rows wrap, and the view is back at the left edge.
        d.set_wrap(true).unwrap();
        assert!(d.rows().len() > 1);
        assert_eq!(d.left(), 0.0);
        assert_eq!(d.offset(), d.text().len());
    }

    #[test]
    fn wipe_clears_the_text() {
        let mut d = doc(400.0);
        type_str(&mut d, "secret");
        d.wipe();
        assert_eq!(d.text(), "");
        assert_eq!(d.offset(), 0);
    }

    #[test]
    fn word_jumps_skip_a_word_and_its_trailing_spaces() {
        let t = "one  two.three\nfour";
        assert_eq!(word_edge(t, 0, true), 5);
        assert_eq!(word_edge(t, 5, true), 8);
        assert_eq!(word_edge(t, 8, true), 9);
        assert_eq!(word_edge(t, 9, true), 15);
        assert_eq!(word_edge(t, 19, true), 19);
        assert_eq!(word_edge(t, 19, false), 15);
        assert_eq!(word_edge(t, 15, false), 9);
        assert_eq!(word_edge(t, 9, false), 8);
        assert_eq!(word_edge(t, 5, false), 0);
        assert_eq!(word_edge(t, 0, false), 0);
    }

    #[test]
    fn doc_start_and_end_move_and_select_across_the_whole_note() {
        let mut d = doc(600.0);
        type_str(&mut d, "alpha beta
gamma
delta");
        d.key(CaretKey::DocStart, 5);
        assert_eq!(d.offset(), 0);
        d.key(CaretKey::DocEnd, 5);
        assert_eq!(d.offset(), d.text().len());
        d.key(CaretKey::DocStart, 5);
        d.select_key(CaretKey::DocEnd, 5);
        assert_eq!(d.selection(), Some(0..d.text().len()));
        d.select_key(CaretKey::DocStart, 5);
        assert_eq!(d.selection(), None);
        d.key(CaretKey::Right, 5);
        d.key(CaretKey::Right, 5);
        d.select_key(CaretKey::DocEnd, 5);
        assert_eq!(d.selection(), Some(2..d.text().len()));
    }

    #[test]
    fn shift_keys_and_ctrl_a_extend_the_selection() {
        let mut d = doc(600.0);
        type_str(&mut d, "alpha beta\ngamma");
        assert_eq!(d.selection(), None);
        d.select_key(CaretKey::Left, 5);
        d.select_key(CaretKey::Left, 5);
        assert_eq!(d.selection(), Some(14..16));
        d.select_key(CaretKey::Home, 5);
        assert_eq!(d.selection(), Some(11..16));
        d.select_key(CaretKey::End, 5);
        assert_eq!(d.selection(), None);
        d.word_key(false, true);
        assert_eq!(d.selection(), Some(11..16));
        d.select_key(CaretKey::Up, 5);
        assert_eq!(d.selection(), Some(0..16));
        d.key(CaretKey::Right, 5);
        assert_eq!(d.selection(), None);
        d.select_all();
        assert_eq!(d.selection(), Some(0..16));
        d.word_key(false, false);
        assert_eq!(d.selection(), None);
        assert_eq!(d.offset(), 11);
        d.select_all();
        type_str(&mut d, "x");
        assert_eq!(d.selection(), None);
    }

    #[test]
    fn the_mouse_selects_by_drag_shift_click_word_and_paragraph() {
        let mut d = doc(600.0);
        type_str(&mut d, "one two\nthree four");
        d.set_view_height(200.0);
        // x of the left edge of column 5 ("two" starts at byte 4, "t" is column 4) plus a little.
        let x4 = caret_x(&d.rows()[0], 4) + 2.0;
        d.mouse_down(x4, 2.0, false, 1);
        assert_eq!(d.selection(), None);
        assert_eq!(d.offset(), 4);
        d.mouse_drag(900.0, 2.0);
        assert_eq!(d.selection(), Some(4..7));
        // Dragging back past the press flips the ends.
        d.mouse_drag(0.0, 2.0);
        assert_eq!(d.selection(), Some(0..4));
        // Shift+click extends from the existing anchor, and from the caret when none exists.
        d.key(CaretKey::End, 5);
        d.mouse_down(0.0, 2.0, true, 1);
        assert_eq!(d.selection(), Some(0..7));
        // A double click selects the word, and a drag then grows by words.
        let lh = d.renderer().line_height();
        d.mouse_down(x4, 2.0, false, 2);
        assert_eq!(d.selection(), Some(4..7));
        d.mouse_drag(0.0, 2.0);
        assert_eq!(d.selection(), Some(0..7));
        d.mouse_drag(900.0, lh + 2.0);
        assert_eq!(d.selection(), Some(4..18));
        // A triple click selects the line with its break, and a drag grows by lines.
        d.mouse_down(x4, 2.0, false, 3);
        assert_eq!(d.selection(), Some(0..8));
        d.mouse_drag(2.0, lh + 2.0);
        assert_eq!(d.selection(), Some(0..18));
    }

    #[test]
    fn alt_drag_selects_a_rectangle_across_rows() {
        let mut d = doc(600.0);
        type_str(&mut d, "abcdef\nxy\nabcdef");
        d.set_view_height(200.0);
        let lh = d.renderer().line_height();
        let x = |col: usize, row: usize| caret_x(&d.rows()[row], col) + 1.0;
        let (x1, x4) = (x(1, 0), x(4, 0));
        d.rect_down(x1, 2.0);
        assert!(d.rect_selection().is_empty());
        d.mouse_drag(x4, 2.0 * lh + 2.0);
        // Columns 1 to 4 on rows 0 and 2. Row 1 ("xy") ends at column 2, so it gives 1 to 2.
        assert_eq!(d.rect_selection(), vec![1..4, 8..9, 11..14]);
        // Dragging left of the press gives the same rectangle shape the other way.
        d.mouse_drag(0.0, 2.0);
        assert_eq!(d.rect_selection(), vec![0..1]);
        assert_eq!(d.selection(), None);
        // A plain press or a key drops the rectangle.
        d.mouse_drag(x4, lh + 2.0);
        assert_eq!(d.rect_selection().len(), 2);
        d.mouse_down(x1, 2.0, false, 1);
        assert!(d.rect_selection().is_empty());
        d.rect_down(x1, 2.0);
        d.mouse_drag(x4, lh + 2.0);
        d.key(CaretKey::End, 5);
        assert!(d.rect_selection().is_empty());
    }

    #[test]
    fn ctrl_z_undoes_a_word_at_a_time_and_ctrl_y_redoes_it() {
        let mut d = doc(300.0);
        type_str(&mut d, "one two three");
        assert!(d.undo().unwrap());
        assert_eq!(d.text(), "one two ");
        assert!(d.undo().unwrap());
        assert_eq!(d.text(), "one ");
        assert_eq!(d.offset(), 4);
        assert!(d.redo().unwrap());
        assert_eq!(d.text(), "one two ");
        assert!(d.redo().unwrap());
        assert_eq!(d.text(), "one two three");
        assert!(!d.redo().unwrap());
        while d.undo().unwrap() {}
        assert_eq!(d.text(), "");
        assert!(!d.undo().unwrap());
    }

    #[test]
    fn backspace_delete_and_typing_replace_a_selection_in_one_undo_step() {
        let mut d = doc(300.0);
        type_str(&mut d, "abcdef");
        for key in 0..3 {
            d.select_all();
            match key {
                0 => d.backspace().unwrap(),
                1 => d.delete().unwrap(),
                _ => d.insert("x").unwrap(),
            }
            assert_eq!(d.text(), if key == 2 { "x" } else { "" });
            assert_eq!(d.selection(), None);
            assert_eq!(d.offset(), usize::from(key == 2));
            d.undo().unwrap();
            assert_eq!(d.text(), "abcdef");
        }
        // A partial selection leaves the caret at its start.
        d.set_selection_for_test(4, 1);
        d.backspace().unwrap();
        assert_eq!((d.text(), d.offset()), ("aef", 1));
        d.undo().unwrap();
        assert_eq!(d.text(), "abcdef");
        // Without a selection each key still removes one character.
        d.key(CaretKey::End, 5);
        d.backspace().unwrap();
        assert_eq!(d.text(), "abcde");
        d.key(CaretKey::Home, 5);
        d.delete().unwrap();
        assert_eq!(d.text(), "bcde");
    }

    #[test]
    fn backspace_delete_and_typing_replace_an_alt_drag_rectangle() {
        let mut d = doc(600.0);
        type_str(&mut d, "abcdef\nxy\nabcdef");
        d.set_view_height(200.0);
        let lh = d.renderer().line_height();
        let x = |col: usize, row: usize| caret_x(&d.rows()[row], col) + 1.0;
        let (x1, x4) = (x(1, 0), x(4, 0));
        for key in 0..2 {
            d.rect_down(x1, 2.0);
            d.mouse_drag(x4, 2.0 * lh + 2.0);
            assert_eq!(d.rect_selection(), vec![1..4, 8..9, 11..14]);
            if key == 0 {
                d.backspace().unwrap();
                assert_eq!(d.text(), "aef\nx\naef");
            } else {
                d.insert("z").unwrap();
                assert_eq!(d.text(), "azef\nx\naef");
            }
            assert!(d.rect_selection().is_empty());
            d.undo().unwrap();
            assert_eq!(d.text(), "abcdef\nxy\nabcdef");
        }
    }

    #[test]
    fn backspace_delete_cut_and_paste_each_undo_as_one_step() {
        let mut d = doc(300.0);
        d.insert("abcdef").unwrap();
        d.backspace().unwrap();
        d.backspace().unwrap();
        assert_eq!(d.text(), "abcd");
        d.undo().unwrap();
        assert_eq!(d.text(), "abcdef");
        d.redo().unwrap();
        d.key(CaretKey::Home, 5);
        d.delete().unwrap();
        d.delete().unwrap();
        assert_eq!(d.text(), "cd");
        d.undo().unwrap();
        assert_eq!(d.text(), "abcd");
        d.select_all();
        assert!(d.cut_selection().unwrap());
        assert_eq!(d.text(), "");
        d.undo().unwrap();
        assert_eq!(d.text(), "abcd");
        d.select_all();
        d.paste("xyz").unwrap();
        assert_eq!(d.text(), "xyz");
        d.undo().unwrap();
        assert_eq!(d.text(), "abcd");
        d.redo().unwrap();
        assert_eq!(d.text(), "xyz");
        assert_eq!(d.offset(), 3);
    }

    #[test]
    fn each_note_has_its_own_history_and_a_new_edit_drops_redo() {
        let mut a = doc(300.0);
        let mut b = doc(300.0);
        type_str(&mut a, "alpha");
        type_str(&mut b, "beta");
        a.undo().unwrap();
        assert_eq!((a.text(), b.text()), ("", "beta"));
        type_str(&mut a, "x");
        assert!(!a.redo().unwrap());
        b.wipe();
        assert!(!b.undo().unwrap());
    }

    #[test]
    fn a_lock_seals_the_history_and_ctrl_z_still_works_after_the_unlock() {
        let mut d = doc(300.0);
        type_str(&mut d, "one two");
        d.undo().unwrap();
        let sealed = d.seal_history(|p| p.iter().map(|b| b ^ 9).collect()).unwrap();
        d.wipe();
        assert!(!d.undo().unwrap());
        // The note's text comes back from the vault; the history comes back from the seal.
        type_str(&mut d, "one ");
        d.restore_history(sealed, |c| Some(Zeroizing::new(c.iter().map(|b| b ^ 9).collect())));
        assert!(d.redo().unwrap());
        assert_eq!(d.text(), "one two");
        assert!(d.undo().unwrap() && d.undo().unwrap());
        assert_eq!(d.text(), "");
    }

    #[test]
    fn inline_markdown_renders_while_typing_with_marks_hidden_off_the_caret_line() {
        use super::super::render::{BOLD, CODE, DIM, ITALIC, LINK, STRIKE};
        let mut d = doc(600.0);
        // Typed one character at a time, so each keystroke reparses.
        type_str(&mut d, "x\r**b** _i_ ~~s~~ `c` [l](http://u)\ry");
        assert_eq!(d.text(), "x\n**b** _i_ ~~s~~ `c` [l](http://u)\ny");
        // The caret is on the last line: line 2 shows b, i, s, c and l with spaces, no marks.
        let row = &d.rows()[1];
        assert_eq!(row.glyphs.len(), "b i s c l".len());
        assert!(row.look.iter().all(|l| l & DIM == 0));
        let want = [BOLD, 0, ITALIC, 0, STRIKE, 0, CODE, 0, LINK];
        assert_eq!(row.look, want);
        // Offsets still count the source bytes, so the caret maps onto hidden text.
        assert_eq!(row.starts[0], 4);
        assert_eq!(row.end as usize, 2 + "**b** _i_ ~~s~~ `c` [l](http://u)".len());
        // Moving the caret up shows the marks, dimmed, and the caret keeps its text.
        let at = d.offset();
        d.key(CaretKey::Up, 3);
        // Column 1 of the hidden row sits on the space after b, byte 7 of the text.
        assert_eq!(d.offset(), 7);
        assert!(at > d.offset());
        let row = &d.rows()[1];
        assert_eq!(row.glyphs.len(), "**b** _i_ ~~s~~ `c` [l](http://u)".len());
        assert!(row.look[..2].iter().all(|l| l & DIM != 0 && l & BOLD != 0));
        assert_eq!(row.look[2], BOLD);
        // Typing on that line keeps the marks shown, and the text is untouched by styling.
        d.key(CaretKey::Home, 3);
        type_str(&mut d, "z");
        assert_eq!(d.text(), "x\nz**b** _i_ ~~s~~ `c` [l](http://u)\ny");
        assert_eq!(d.rows()[1].glyphs.len(), "z**b** _i_ ~~s~~ `c` [l](http://u)".len());
        // Back down: hidden again, selection state survives the reshape.
        d.select_key(CaretKey::Down, 3);
        assert!(d.selection().is_some());
        assert_eq!(d.rows()[1].glyphs.len(), "zb i s c l".len());
        // An unmatched mark is plain text and always shows.
        d.select_all();
        d.cut_selection().unwrap();
        type_str(&mut d, "a **b\rc");
        assert_eq!(d.rows()[0].glyphs.len(), "a **b".len());
    }

    #[test]
    fn block_markdown_renders_while_typing_and_the_caret_line_shows_raw() {
        use super::super::render::{BOLD, CODE, DIM, ITALIC, STRIKE};
        let mut d = doc(600.0);
        type_str(&mut d, "# Head\r> q\r- [x] t\r```\rcode\r```\r---\rend");
        // The caret is on the last line, so every block above shows rendered.
        let rows = d.rows();
        assert_eq!(rows[0].glyphs.len(), "Head".len(), "hashes hidden");
        assert!(rows[0].look.iter().all(|l| *l == BOLD));
        assert_eq!(rows[1].glyphs.len(), "> q".len(), "quote arrow stays, dimmed");
        assert_eq!(rows[1].look, [ITALIC | DIM, ITALIC | DIM, ITALIC]);
        assert_eq!(rows[2].glyphs.len(), "[x] t".len(), "task bullet hidden");
        assert_eq!(rows[2].look[4], STRIKE | DIM);
        assert_eq!(rows[3].look, [CODE | DIM; 3]);
        assert_eq!(rows[4].look, [CODE; 4]);
        assert_eq!(rows[6].look, [DIM; 3]);
        // Moving the caret onto the heading shows its raw markdown, hashes dimmed.
        for _ in 0..7 {
            d.key(CaretKey::Up, 3);
        }
        let row = &d.rows()[0];
        assert_eq!(row.glyphs.len(), "# Head".len());
        assert_eq!(row.look[0], BOLD | DIM);
        assert_eq!(row.look[2], BOLD);
    }

    #[test]
    fn headings_take_taller_rows_by_level() {
        use super::super::render::heading_scale;
        let mut d = doc(600.0);
        type_str(&mut d, "# One\r## Two\r###### Six\rbody");
        let lh = d.renderer.line_height();
        let tops = d.tops().to_vec();
        let h = |i: usize| tops[i + 1] - tops[i];
        assert!((h(0) - lh * heading_scale(1)).abs() < 0.01);
        assert!((h(1) - lh * heading_scale(2)).abs() < 0.01);
        assert!(h(0) > h(1) && h(1) > h(2), "a lower level draws taller");
        assert!((h(2) - lh).abs() < 0.01, "level 6 keeps the body height");
        assert!((h(3) - lh).abs() < 0.01);
        // The caret line shows its raw markdown at the same size.
        for _ in 0..3 {
            d.key(CaretKey::Up, 3);
        }
        assert!((d.tops()[1] - d.tops()[0] - lh * heading_scale(1)).abs() < 0.01);
    }

    #[test]
    fn a_click_on_a_drawn_cell_puts_the_caret_in_that_cells_text() {
        // The click shows the table's source, so each click gets its own note.
        let click = |right: bool| {
            let mut d = doc(600.0);
            type_str(&mut d, "top\r\r| a | bb |\r|---|---|\r| 1 | 22 |\r\rend");
            assert!(d.tables()[0].grid);
            let lh = d.renderer().line_height();
            let x = if right { d.tables()[0].width() } else { d.tables()[0].widths[0] } - 2.0;
            d.mouse_down(x - d.left(), 4.5 * lh - d.top(), false, 1);
            (d.offset(), d.text().to_string())
        };
        // Past the text of the last row's first cell: the end of "1".
        let (at, text) = click(false);
        assert_eq!(at, text.find("| 1").unwrap() + 3);
        // Far right of the second column: the end of "22".
        let (at, text) = click(true);
        assert_eq!(at, text.find("22").unwrap() + 2);
    }

    #[test]
    fn a_table_draws_as_a_grid_until_the_caret_enters_it() {
        let mut d = doc(600.0);
        type_str(&mut d, "top\r\r| a | b |\r|---|---|\r| 1 | 2 |\r\rend");
        let lh = d.renderer().line_height();
        // The caret is on the last line: the table is a grid, its source hidden but still shaped.
        assert_eq!(d.tables().len(), 1);
        assert!(d.tables()[0].grid);
        let hidden = |d: &Document, row: usize| d.rows()[row].look.iter().all(|l| l & HIDE != 0);
        assert!(hidden(&d, 2) && hidden(&d, 3) && hidden(&d, 4));
        assert!(!hidden(&d, 0) && !hidden(&d, 6));
        assert_eq!(d.rows()[2].glyphs.len(), "| a | b |".len());
        // Each source row is one text row tall, and the grid starts under the blank line.
        let rows = d.table_rows(0);
        assert_eq!(rows, vec![(2.0 * lh, 3.0 * lh), (3.0 * lh, 4.0 * lh), (4.0 * lh, 5.0 * lh)]);
        assert_eq!(d.tables()[0].rows[2].cells.len(), 2);
        // Moving the caret into the table shows its raw source.
        d.key(CaretKey::Up, 3);
        assert!(d.tables()[0].grid, "the blank line below is outside");
        d.key(CaretKey::Up, 3);
        assert!(!d.tables()[0].grid);
        assert!(!hidden(&d, 4) && !hidden(&d, 2));
        // Typing in it keeps the source raw and the grid follows the new text.
        type_str(&mut d, "9");
        assert!(!d.tables()[0].grid);
        assert_eq!(d.text().matches('9').count(), 1);
        // Leaving it draws the grid again.
        d.key(CaretKey::Down, 3);
        d.key(CaretKey::Down, 3);
        assert!(d.tables()[0].grid && hidden(&d, 3));
        d.wipe();
        assert!(d.tables().is_empty());
    }

    /// A vault in a temporary folder holding one image of `w` by `h`, and a source that reads it.
    fn vault_with_image(w: i32, h: i32) -> (std::path::PathBuf, String, ImageSource) {
        use crate::vault::{KdfParams, Vault};
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let note = "a".repeat(32);
        let dir = std::env::temp_dir().join(format!("hp28-{}-{w}x{h}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut vault = Vault::create(&dir, &[1u8; 32], KdfParams { m_kib: 64, t: 1, p: 1 }).unwrap();
        let id = vault.save_image(&note, &crate::images::test_png(w, h)).unwrap();
        let source = vault.image_source(&note).unwrap();
        (dir, id, source)
    }

    #[test]
    fn an_image_line_draws_as_a_picture_until_the_caret_is_on_it() {
        let (dir, id, source) = vault_with_image(100, 60);
        let mut d = doc(600.0);
        d.set_images(Some(source)).unwrap();
        type_str(&mut d, &format!("top\r![image](nm:{id})\rend"));
        let lh = d.renderer().line_height();
        // The caret is on the last line: the picture draws over its hidden line, which keeps its glyphs.
        assert_eq!(d.images().len(), 1);
        let img = &d.images()[0];
        assert!(img.grid);
        assert_eq!((img.w, img.h), (100.0, 60.0));
        assert!(d.picture(0).is_some());
        assert!(d.rows()[1].look.iter().all(|l| l & HIDE != 0));
        assert_eq!(d.rows()[1].glyphs.len(), format!("![image](nm:{id})").len());
        // Blank rows under the line make room for the picture and its gap, and the text below follows them.
        let room = img.rows;
        assert!(room >= 3 && room as f32 * lh >= 60.0);
        assert_eq!(d.rows().len(), 1 + room + 1);
        assert_eq!(d.image_top(0), lh);
        let end = d.rows().last().unwrap();
        assert_eq!(&d.text()[end.first() as usize..], "end");
        // Moving the caret onto the line shows its markdown and drops the picture's room.
        d.key(CaretKey::Up, 3);
        assert!(!d.images()[0].grid);
        assert_eq!(d.rows().len(), 3);
        assert!(d.rows()[1].look.iter().all(|l| l & HIDE == 0));
        // Moving off draws it again.
        d.key(CaretKey::Down, 3);
        assert!(d.images()[0].grid && d.rows().len() > 3);
        // Walking down into the picture's blank rows puts the caret on the image line.
        d.key(CaretKey::Up, 3);
        d.key(CaretKey::Up, 3);
        d.key(CaretKey::Down, 3);
        assert!(!d.images()[0].grid);
        d.wipe();
        assert!(d.images().is_empty() && d.picture_count() == 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_missing_or_locked_picture_leaves_the_line_as_text() {
        let (dir, id, source) = vault_with_image(10, 10);
        let mut d = doc(600.0);
        type_str(&mut d, &format!("![image](nm:{id})\rx"));
        assert!(d.images().is_empty(), "no source while locked");
        assert!(d.rows()[0].look.iter().all(|l| l & HIDE == 0));
        d.set_images(Some(source)).unwrap();
        assert_eq!(d.images().len(), 1);
        // An image that is not in the vault is not drawn either.
        type_str(&mut d, &format!("\r![image](nm:{})\rz", "b".repeat(32)));
        assert_eq!(d.images().len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_pasted_image_goes_on_a_line_of_its_own_and_shows() {
        let (dir, id, source) = vault_with_image(50, 40);
        let mut d = doc(600.0);
        d.set_images(Some(source)).unwrap();
        type_str(&mut d, "before");
        d.insert_image(&id).unwrap();
        assert_eq!(d.text(), format!("before\n![image](nm:{id})\n"));
        assert_eq!(d.images().len(), 1);
        assert!(d.images()[0].grid, "the caret is on the line below");
        // On an empty line it needs no extra break.
        d.insert_image(&id).unwrap();
        assert_eq!(d.text(), format!("before\n![image](nm:{id})\n![image](nm:{id})\n"));
        assert_eq!(d.images().len(), 2);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_big_image_is_decoded_at_2560_pixels_at_most_and_shown_to_fit() {
        let (dir, id, source) = vault_with_image(5000, 1);
        let mut d = doc(600.0);
        d.set_images(Some(source)).unwrap();
        type_str(&mut d, &format!("![image](nm:{id})\rx"));
        let (pw, ph, pixels) = d.picture(0).unwrap().bgra();
        assert_eq!((pw, ph, pixels.len()), (2560, 1, 2560 * 4));
        // Shown no wider than the view less its side room.
        assert!(d.images()[0].w <= 600.0);
        // A narrower view shrinks it again.
        d.resize(300.0).unwrap();
        assert!(d.images()[0].w <= 300.0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn words_and_paragraphs_found_around_an_offset() {
        let t = "ab  cd\r\n\r\nx.y";
        assert_eq!(word_range(t, 1), 0..2);
        assert_eq!(word_range(t, 2), 2..4);
        assert_eq!(word_range(t, 4), 4..6);
        assert_eq!(word_range(t, 6), 6..8);
        assert_eq!(word_range(t, t.len()), 12..13);
        assert_eq!(word_range(t, 11), 11..12);
        assert_eq!(word_range("", 0), 0..0);
        assert_eq!(para_range("a\nbc\nd", 3), 2..5);
        assert_eq!(para_range("a\nbc\nd", 6), 5..6);
        let mut c = Clicks::default();
        assert_eq!(c.register(1000, 5, 5, 500, 2), 1);
        assert_eq!(c.register(1200, 6, 5, 500, 2), 2);
        assert_eq!(c.register(1300, 6, 5, 500, 2), 3);
        assert_eq!(c.register(1400, 6, 5, 500, 2), 1);
        assert_eq!(c.register(2500, 6, 5, 500, 2), 1);
        assert_eq!(c.register(2600, 20, 5, 500, 2), 1);
    }
}
