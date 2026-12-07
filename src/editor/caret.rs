//! Caret placement, hit testing and caret keys for the new editor (F31, D-015).
//! Pure logic over shaped rows: it reads glyph advances and never sees note
//! text. A caret is a row and a glyph column. Column `c` sits before glyph `c`.
//! A row that ends in a wrap has no caret after its last glyph, because that
//! spot is column 0 of the next row. Mapping a glyph column to a buffer offset
//! belongs to typing (HP-14).

use super::render::ShapedLine;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Caret {
    pub row: usize,
    pub col: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaretKey {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    /// Ctrl+Home: the start of the note.
    DocStart,
    /// Ctrl+End: the end of the note.
    DocEnd,
    PageUp,
    PageDown,
}

/// The largest logical position a caret may take on a row.
fn max_pos(row: &ShapedLine) -> usize {
    if row.wrapped { row.glyphs.len().saturating_sub(1) } else { row.glyphs.len() }
}

/// True when the row holds a right-to-left glyph, so glyph order and text order differ.
fn mixed(row: &ShapedLine) -> bool {
    row.rtl.iter().any(|r| *r)
}

/// The glyph indices in text order. On a row with right-to-left glyphs the glyphs are in
/// drawing order, so this sorts them by the byte each starts at. A caret `col` is a glyph
/// index, or the glyph count for the spot after the last one in text order.
fn text_order(row: &ShapedLine) -> Vec<usize> {
    let mut order: Vec<usize> = (0..row.glyphs.len()).collect();
    if mixed(row) {
        order.sort_by_key(|i| row.starts[*i]);
    }
    order
}

/// The column at logical position `pos` (0 is before the first glyph in text order).
fn col_of(row: &ShapedLine, order: &[usize], pos: usize) -> usize {
    order.get(pos).copied().unwrap_or(row.glyphs.len())
}

/// The logical position of `col`.
fn pos_of(row: &ShapedLine, order: &[usize], col: usize) -> usize {
    if col >= row.glyphs.len() { row.glyphs.len() } else { order.iter().position(|c| *c == col).unwrap_or(col) }
}

/// The last column a caret may take on a row, in text order.
fn max_col(row: &ShapedLine) -> usize {
    col_of(row, &text_order(row), max_pos(row))
}

/// Distance from the left edge of the row to the caret at `col`. Before a right-to-left
/// glyph the caret sits at its right edge, and after the last glyph in text order it sits at
/// that glyph's far side.
pub fn caret_x(row: &ShapedLine, col: usize) -> f32 {
    if !mixed(row) {
        return row.advances[..col.min(row.advances.len())].iter().sum();
    }
    let n = row.glyphs.len();
    let glyph = if col < n { col } else { text_order(row).last().copied().unwrap_or(0) };
    if glyph >= n {
        return 0.0;
    }
    let left: f32 = row.advances[..glyph].iter().sum();
    let right = left + row.advances[glyph];
    // `col < n` is the spot before the glyph in text order, the other is the spot after it.
    if (col < n) == row.rtl[glyph] { right } else { left }
}

/// The column of the caret spot that sits at text offset `at` on `row`: the first glyph in
/// text order that starts at or after it, or the glyph count past the last.
pub fn col_for_offset(row: &ShapedLine, at: u32) -> usize {
    if !mixed(row) {
        return row.starts.partition_point(|s| *s < at);
    }
    let order = text_order(row);
    order.iter().copied().find(|i| row.starts[*i] >= at).unwrap_or(row.glyphs.len())
}

/// Pixel spans (left, right) of the glyphs that start inside `from..to`, neighbours merged.
/// On a row with right-to-left glyphs one selection can cover several separate spans.
pub fn glyph_spans(row: &ShapedLine, from: usize, to: usize) -> Vec<(f32, f32)> {
    let mut out: Vec<(f32, f32)> = Vec::new();
    let mut left = 0.0;
    let mut last_hit = false;
    for (i, adv) in row.advances.iter().enumerate() {
        let s = row.starts[i] as usize;
        let hit = s >= from && s < to;
        if hit {
            match out.last_mut() {
                Some(span) if last_hit => span.1 = left + adv,
                _ => out.push((left, left + adv)),
            }
        }
        last_hit = hit;
        left += adv;
    }
    out
}

/// Top-left corner of the caret. `tops` is the top of each row plus the last row's bottom.
pub fn caret_pos(rows: &[ShapedLine], tops: &[f32], caret: Caret) -> (f32, f32) {
    (caret_x(&rows[caret.row], caret.col), tops[caret.row])
}

/// The row that covers height `y`. A point above the first row gives 0 and one below the last gives the last row.
pub fn row_at(tops: &[f32], y: f32) -> usize {
    let n = tops.len().saturating_sub(1);
    if y <= 0.0 || n == 0 {
        return 0;
    }
    tops[..n].partition_point(|t| *t <= y).saturating_sub(1)
}

/// The column on `row` whose edge is nearest to `x`.
fn col_at(row: &ShapedLine, x: f32) -> usize {
    if mixed(row) {
        return col_at_mixed(row, x);
    }
    let mut left = 0.0;
    for (i, adv) in row.advances.iter().enumerate().take(max_col(row)) {
        if x < left + adv / 2.0 {
            return i;
        }
        left += adv;
    }
    max_col(row)
}

/// `col_at` for a row with right-to-left glyphs: find the glyph under `x`, then take the
/// caret spot on the nearer edge. A glyph's left edge is before it when it reads left to
/// right and after it when it reads right to left.
fn col_at_mixed(row: &ShapedLine, x: f32) -> usize {
    let n = row.glyphs.len();
    if n == 0 {
        return 0;
    }
    let (mut i, mut left) = (0, 0.0);
    while i + 1 < n && x >= left + row.advances[i] {
        left += row.advances[i];
        i += 1;
    }
    let near_left = x < left + row.advances[i] / 2.0;
    let order = text_order(row);
    if near_left != row.rtl[i] {
        i
    } else {
        col_of(row, &order, (pos_of(row, &order, i) + 1).min(max_pos(row)))
    }
}

/// Maps a click at (`x`, `y`) in the text area, measured from its top-left
/// corner, to a caret. A point above or below the text lands on the first or
/// last row, and a point left or right of a row lands at its start or end.
pub fn hit_test(rows: &[ShapedLine], tops: &[f32], x: f32, y: f32) -> Caret {
    if rows.is_empty() {
        return Caret::default();
    }
    let row = row_at(tops, y);
    Caret { row, col: col_at(&rows[row], x) }
}

/// Caret state for one note: the caret and the x that Up, Down, PageUp and
/// PageDown try to keep, so a short row does not drag the caret leftward.
#[derive(Clone, Copy, Debug, Default)]
pub struct CaretState {
    pub caret: Caret,
    goal_x: Option<f32>,
}

impl CaretState {
    pub fn at(caret: Caret) -> Self {
        CaretState { caret, goal_x: None }
    }

    /// Moves the caret. `page_rows` is how many rows fit in the view.
    pub fn press(&mut self, rows: &[ShapedLine], key: CaretKey, page_rows: usize) {
        if rows.is_empty() {
            return;
        }
        let Caret { row, col } = self.caret;
        let vertical = |s: &mut Self, target: usize| {
            let x = s.goal_x.unwrap_or_else(|| caret_x(&rows[row], col));
            s.caret = Caret { row: target, col: col_at(&rows[target], x) };
            s.goal_x = Some(x);
        };
        match key {
            CaretKey::Left => {
                self.goal_x = None;
                let order = text_order(&rows[row]);
                let pos = pos_of(&rows[row], &order, col);
                if pos > 0 {
                    self.caret.col = col_of(&rows[row], &order, pos - 1);
                } else if row > 0 {
                    self.caret = Caret { row: row - 1, col: max_col(&rows[row - 1]) };
                }
            }
            CaretKey::Right => {
                self.goal_x = None;
                let order = text_order(&rows[row]);
                let pos = pos_of(&rows[row], &order, col);
                if pos < max_pos(&rows[row]) {
                    self.caret.col = col_of(&rows[row], &order, pos + 1);
                } else if row + 1 < rows.len() {
                    self.caret = Caret { row: row + 1, col: 0 };
                }
            }
            CaretKey::Home => {
                self.goal_x = None;
                self.caret.col = col_of(&rows[row], &text_order(&rows[row]), 0);
            }
            CaretKey::End => {
                self.goal_x = None;
                self.caret.col = max_col(&rows[row]);
            }
            CaretKey::DocStart => {
                self.goal_x = None;
                self.caret = Caret { row: 0, col: col_of(&rows[0], &text_order(&rows[0]), 0) };
            }
            CaretKey::DocEnd => {
                self.goal_x = None;
                let last = rows.len() - 1;
                self.caret = Caret { row: last, col: max_col(&rows[last]) };
            }
            CaretKey::Up => {
                if row > 0 {
                    vertical(self, row - 1);
                }
            }
            CaretKey::Down => {
                if row + 1 < rows.len() {
                    vertical(self, row + 1);
                }
            }
            CaretKey::PageUp => vertical(self, row.saturating_sub(page_rows.max(1))),
            CaretKey::PageDown => vertical(self, (row + page_rows.max(1)).min(rows.len() - 1)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::render::Renderer;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    use windows::core::w;

    /// A row of `n` glyphs, each 10 wide.
    fn row(n: usize, wrapped: bool) -> ShapedLine {
        ShapedLine {
            look: vec![0; n],
            glyphs: vec![1; n],
            advances: vec![10.0; n],
            offsets: vec![Default::default(); n],
            blank: vec![false; n],
            wrapped,
            starts: (0..n as u32).collect(),
            end: n as u32,
            ..Default::default()
        }
    }

    const LH: f32 = 20.0;

    /// The tops of rows that are all `LH` high.
    fn uniform(rows: &[ShapedLine]) -> Vec<f32> {
        (0..=rows.len()).map(|i| i as f32 * LH).collect()
    }

    #[test]
    fn click_goes_to_the_nearest_glyph_edge() {
        let rows = [row(5, false), row(0, false), row(3, false)];
        let tops = uniform(&rows);
        let hit = |x, y| hit_test(&rows, &tops, x, y);
        assert_eq!(hit(0.0, 5.0), Caret { row: 0, col: 0 });
        assert_eq!(hit(4.0, 5.0), Caret { row: 0, col: 0 });
        assert_eq!(hit(6.0, 5.0), Caret { row: 0, col: 1 });
        assert_eq!(hit(23.0, 5.0), Caret { row: 0, col: 2 });
        assert_eq!(hit(500.0, 5.0), Caret { row: 0, col: 5 });
        assert_eq!(hit(-9.0, 5.0), Caret { row: 0, col: 0 });
        assert_eq!(hit(30.0, 25.0), Caret { row: 1, col: 0 });
        assert_eq!(hit(500.0, 45.0), Caret { row: 2, col: 3 });
        // Above and below the text.
        assert_eq!(hit(10.0, -30.0), Caret { row: 0, col: 1 });
        assert_eq!(hit(10.0, 900.0), Caret { row: 2, col: 1 });
        // The caret x round-trips through a click.
        for col in 0..=5 {
            assert_eq!(hit(caret_x(&rows[0], col), 0.0).col, col);
        }
        assert_eq!(caret_pos(&rows, &tops, Caret { row: 2, col: 2 }), (20.0, 40.0));
    }

    #[test]
    fn a_wrapped_row_has_no_caret_after_its_last_glyph() {
        let rows = [row(4, true), row(2, false)];
        let tops = uniform(&rows);
        assert_eq!(hit_test(&rows, &tops, 500.0, 5.0), Caret { row: 0, col: 3 });
        let mut s = CaretState::at(Caret { row: 0, col: 3 });
        s.press(&rows, CaretKey::End, 5);
        assert_eq!(s.caret.col, 3);
        s.press(&rows, CaretKey::Right, 5);
        assert_eq!(s.caret, Caret { row: 1, col: 0 });
        s.press(&rows, CaretKey::Left, 5);
        assert_eq!(s.caret, Caret { row: 0, col: 3 });
    }

    #[test]
    fn doc_start_and_doc_end_jump_to_the_first_and_last_caret_spots() {
        let rows = [row(2, false), row(0, false), row(3, false)];
        let mut s = CaretState::at(Caret { row: 1, col: 0 });
        s.press(&rows, CaretKey::DocEnd, 5);
        assert_eq!(s.caret, Caret { row: 2, col: 3 });
        s.press(&rows, CaretKey::DocStart, 5);
        assert_eq!(s.caret, Caret { row: 0, col: 0 });
        // A wrapped last row has no caret after its last glyph.
        let wrapped = [row(2, false), row(4, true)];
        let mut s = CaretState::default();
        s.press(&wrapped, CaretKey::DocEnd, 5);
        assert_eq!(s.caret, Caret { row: 1, col: 3 });
    }

    #[test]
    fn left_right_home_end_cross_rows_and_stop_at_the_ends() {
        let rows = [row(2, false), row(0, false), row(3, false)];
        let mut s = CaretState::default();
        s.press(&rows, CaretKey::Left, 5);
        assert_eq!(s.caret, Caret { row: 0, col: 0 });
        s.press(&rows, CaretKey::End, 5);
        assert_eq!(s.caret, Caret { row: 0, col: 2 });
        s.press(&rows, CaretKey::Right, 5);
        assert_eq!(s.caret, Caret { row: 1, col: 0 });
        s.press(&rows, CaretKey::Right, 5);
        assert_eq!(s.caret, Caret { row: 2, col: 0 });
        s.press(&rows, CaretKey::End, 5);
        s.press(&rows, CaretKey::Right, 5);
        assert_eq!(s.caret, Caret { row: 2, col: 3 });
        s.press(&rows, CaretKey::Home, 5);
        assert_eq!(s.caret.col, 0);
        s.press(&rows, CaretKey::Left, 5);
        assert_eq!(s.caret, Caret { row: 1, col: 0 });
        s.press(&rows, CaretKey::Left, 5);
        assert_eq!(s.caret, Caret { row: 0, col: 2 });
    }

    #[test]
    fn up_and_down_keep_the_goal_x_across_a_short_row() {
        let rows = [row(8, false), row(2, false), row(8, false)];
        let mut s = CaretState::at(Caret { row: 0, col: 6 });
        s.press(&rows, CaretKey::Down, 5);
        assert_eq!(s.caret, Caret { row: 1, col: 2 });
        s.press(&rows, CaretKey::Down, 5);
        assert_eq!(s.caret, Caret { row: 2, col: 6 });
        s.press(&rows, CaretKey::Down, 5);
        assert_eq!(s.caret, Caret { row: 2, col: 6 });
        s.press(&rows, CaretKey::Up, 5);
        s.press(&rows, CaretKey::Up, 5);
        assert_eq!(s.caret, Caret { row: 0, col: 6 });
        s.press(&rows, CaretKey::Up, 5);
        assert_eq!(s.caret, Caret { row: 0, col: 6 });
        // A sideways move forgets the goal.
        s.press(&rows, CaretKey::Down, 5);
        s.press(&rows, CaretKey::Left, 5);
        s.press(&rows, CaretKey::Down, 5);
        assert_eq!(s.caret, Caret { row: 2, col: 1 });
    }

    #[test]
    fn a_taller_row_moves_the_rows_below_it() {
        // Rows 20, 20, 50, 20 high: tops 0, 20, 40, 90 and the bottom 110.
        let rows: Vec<ShapedLine> = (0..4).map(|_| row(4, false)).collect();
        let tops = [0.0, 20.0, 40.0, 90.0, 110.0];
        assert_eq!(row_at(&tops, -5.0), 0);
        assert_eq!(row_at(&tops, 19.9), 0);
        assert_eq!(row_at(&tops, 20.0), 1);
        assert_eq!(row_at(&tops, 89.0), 2);
        assert_eq!(row_at(&tops, 90.0), 3);
        assert_eq!(row_at(&tops, 500.0), 3);
        // A click under the tall row's first 20 pixels is still on it, and one below it is on the next row.
        assert_eq!(hit_test(&rows, &tops, 5.0, 75.0).row, 2);
        assert_eq!(hit_test(&rows, &tops, 5.0, 95.0).row, 3);
        assert_eq!(caret_pos(&rows, &tops, Caret { row: 3, col: 2 }), (20.0, 90.0));
    }

    #[test]
    fn page_keys_move_a_page_and_stop_at_the_first_and_last_row() {
        let rows: Vec<ShapedLine> = (0..10).map(|_| row(4, false)).collect();
        let mut s = CaretState::at(Caret { row: 1, col: 3 });
        s.press(&rows, CaretKey::PageDown, 4);
        assert_eq!(s.caret, Caret { row: 5, col: 3 });
        s.press(&rows, CaretKey::PageDown, 4);
        s.press(&rows, CaretKey::PageDown, 4);
        assert_eq!(s.caret, Caret { row: 9, col: 3 });
        s.press(&rows, CaretKey::PageUp, 4);
        assert_eq!(s.caret, Caret { row: 5, col: 3 });
        s.press(&rows, CaretKey::PageUp, 100);
        assert_eq!(s.caret, Caret { row: 0, col: 3 });
    }

    /// "ab" then three right-to-left letters then "cd", in drawing order, each glyph 10 wide.
    /// Text offsets: a0 b1, letters 2 3 4 (drawn 4 3 2), c5 d6, end 7.
    fn mixed_row() -> ShapedLine {
        let mut r = row(7, false);
        r.starts = vec![0, 1, 4, 3, 2, 5, 6];
        r.rtl = vec![false, false, true, true, true, false, false];
        r.end = 7;
        r
    }

    #[test]
    fn the_caret_draws_at_the_right_edge_before_a_right_to_left_glyph() {
        let r = mixed_row();
        // Columns in text order: offsets 0 1 2 3 4 5 6 7.
        let cols = [0, 1, 4, 3, 2, 5, 6, 7];
        let xs: Vec<f32> = cols.iter().map(|c| caret_x(&r, *c)).collect();
        assert_eq!(xs, [0.0, 10.0, 50.0, 40.0, 30.0, 50.0, 60.0, 70.0]);
        for (off, col) in cols.iter().enumerate() {
            assert_eq!(col_for_offset(&r, off as u32), *col);
        }
    }

    #[test]
    fn arrow_keys_step_through_text_order_across_a_right_to_left_run() {
        let rows = [mixed_row()];
        let mut s = CaretState::at(Caret { row: 0, col: 0 });
        let mut seen = vec![rows[0].starts.get(s.caret.col).copied().unwrap_or(7)];
        for _ in 0..7 {
            s.press(&rows, CaretKey::Right, 1);
            seen.push(rows[0].starts.get(s.caret.col).copied().unwrap_or(7));
        }
        assert_eq!(seen, [0, 1, 2, 3, 4, 5, 6, 7]);
        s.press(&rows, CaretKey::Right, 1);
        assert_eq!(s.caret.col, 7);
        for want in (0..7).rev() {
            s.press(&rows, CaretKey::Left, 1);
            assert_eq!(rows[0].starts.get(s.caret.col).copied().unwrap_or(7), want);
        }
        s.press(&rows, CaretKey::End, 1);
        assert_eq!(s.caret.col, 7);
        s.press(&rows, CaretKey::Home, 1);
        assert_eq!(s.caret.col, 0);
    }

    #[test]
    fn a_click_in_a_right_to_left_glyph_takes_the_nearer_edge() {
        let rows = [mixed_row()];
        let tops = uniform(&rows);
        let off = |x: f32| {
            let c = hit_test(&rows, &tops, x, 5.0);
            rows[0].starts.get(c.col).copied().unwrap_or(7)
        };
        // The glyph drawn at 40..50 starts at offset 2: its right edge is before it, its left edge after it.
        assert_eq!(off(48.0), 2);
        assert_eq!(off(42.0), 3);
        // Latin glyphs still pick their left edge on the left half.
        assert_eq!(off(3.0), 0);
        assert_eq!(off(57.0), 6);
        assert_eq!(off(-20.0), 0);
        assert_eq!(off(900.0), 7);
        // The caret x of every offset clicks back to that offset, bar the shared junctions.
        for o in [0u32, 1, 3, 4, 6, 7] {
            let x = caret_x(&rows[0], col_for_offset(&rows[0], o));
            assert_eq!(off(x), o, "offset {o}");
        }
    }

    #[test]
    fn a_selection_across_a_direction_change_covers_the_right_glyphs() {
        let r = mixed_row();
        // Offsets 1..4 are b, then the first two letters in text order, drawn at 20..40 and 30..40.
        assert_eq!(glyph_spans(&r, 1, 4), [(10.0, 20.0), (30.0, 50.0)]);
        // Offsets 3..6 are two letters and c: one span from the letters into the Latin glyph.
        assert_eq!(glyph_spans(&r, 3, 6), [(20.0, 40.0), (50.0, 60.0)]);
        assert_eq!(glyph_spans(&r, 0, 7), [(0.0, 70.0)]);
        assert!(glyph_spans(&r, 7, 9).is_empty());
    }

    #[test]
    fn works_on_rows_shaped_and_wrapped_by_the_renderer() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let r = Renderer::new(w!("Segoe UI"), 20.0).unwrap();
        let text = "alpha beta gamma delta epsilon zeta";
        let total: f32 = r.shape(text).unwrap()[0].advances.iter().sum();
        let rows = r.shape_wrapped(text, total * 0.4).unwrap();
        assert!(rows.len() >= 3);
        assert!(rows[..rows.len() - 1].iter().all(|l| l.wrapped) && !rows.last().unwrap().wrapped);
        // Clicking the middle of each row's last glyph lands before that glyph.
        for (i, l) in rows.iter().enumerate() {
            let c = max_col(l);
            let x = caret_x(l, c) + 1.0;
            let tops = r.row_tops(&rows);
            let (cx, cy) = caret_pos(&rows, &tops, hit_test(&rows, &tops, x, i as f32 * r.line_height() + 1.0));
            assert_eq!((cx, cy), (caret_x(l, c), i as f32 * r.line_height()));
        }
        // Walking right from the start visits every glyph boundary once.
        let mut s = CaretState::default();
        let glyphs: usize = rows.iter().map(|l| l.glyphs.len()).sum();
        for _ in 0..glyphs {
            s.press(&rows, CaretKey::Right, 5);
        }
        let last = rows.len() - 1;
        assert_eq!(s.caret, Caret { row: last, col: rows[last].glyphs.len() });
    }
}
