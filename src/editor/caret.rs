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

/// The largest column a caret may take on a row.
fn max_col(row: &ShapedLine) -> usize {
    if row.wrapped { row.glyphs.len().saturating_sub(1) } else { row.glyphs.len() }
}

/// Distance from the left edge of the row to the caret at `col`.
pub fn caret_x(row: &ShapedLine, col: usize) -> f32 {
    row.advances[..col.min(row.advances.len())].iter().sum()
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
    let mut left = 0.0;
    for (i, adv) in row.advances.iter().enumerate().take(max_col(row)) {
        if x < left + adv / 2.0 {
            return i;
        }
        left += adv;
    }
    max_col(row)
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
                if col > 0 {
                    self.caret.col = col - 1;
                } else if row > 0 {
                    self.caret = Caret { row: row - 1, col: max_col(&rows[row - 1]) };
                }
            }
            CaretKey::Right => {
                self.goal_x = None;
                if col < max_col(&rows[row]) {
                    self.caret.col = col + 1;
                } else if row + 1 < rows.len() {
                    self.caret = Caret { row: row + 1, col: 0 };
                }
            }
            CaretKey::Home => {
                self.goal_x = None;
                self.caret.col = 0;
            }
            CaretKey::End => {
                self.goal_x = None;
                self.caret.col = max_col(&rows[row]);
            }
            CaretKey::DocStart => {
                self.goal_x = None;
                self.caret = Caret::default();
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
