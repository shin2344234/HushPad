//! Vertical scrolling of the editor (F31, P9.6). The view is a pixel offset
//! from the top of the text. The wheel moves it by the Windows lines-per-notch
//! setting, and typing or a caret move scrolls just far enough to show the caret.

/// SPI_GETWHEELSCROLLLINES value that means "one page per notch".
pub const PAGE_SCROLL: u32 = u32::MAX;
/// One wheel notch in the WM_MOUSEWHEEL delta.
const NOTCH: i32 = 120;

use super::caret::row_at;

#[derive(Clone, Copy, Debug, Default)]
pub struct Scroll {
    /// Pixels of text above the top edge of the view.
    pub top: f32,
    /// Wheel delta not yet worth a whole line, so a smooth wheel still adds up.
    rest: i32,
    /// Pixels of text left of the view's left edge. Stays 0 while lines wrap.
    pub left: f32,
}

impl Scroll {
    /// The largest offset: the last row's bottom meets the view's bottom.
    fn max_top(content_h: f32, view_h: f32) -> f32 {
        (content_h - view_h).max(0.0)
    }

    /// Keeps `top` inside the text after the text or the view changed size.
    pub fn clamp(&mut self, content_h: f32, view_h: f32) {
        self.top = self.top.clamp(0.0, Self::max_top(content_h, view_h));
    }

    /// Applies a wheel turn over rows whose boundaries are `tops` (one more entry
    /// than rows). `delta` is the signed WM_MOUSEWHEEL delta (positive is away
    /// from the user, which scrolls up). `lines` is the Windows lines-per-notch
    /// setting, counted in rows, or `PAGE_SCROLL`. The view always lands on a
    /// row top, so a tall heading row scrolls by its own height.
    pub fn wheel(&mut self, delta: i32, lines: u32, tops: &[f32], view_h: f32) {
        let content_h = tops.last().copied().unwrap_or(0.0);
        let total = self.rest + delta;
        if lines == PAGE_SCROLL {
            self.rest = 0;
            for _ in 0..(total.abs() / NOTCH).max(1) {
                self.page(total < 0, tops, view_h);
            }
            self.clamp(content_h, view_h);
            return;
        }
        let rows = (total as f32 / NOTCH as f32 * lines as f32).trunc() as i32;
        // Less than one row of wheel keeps adding up until it is worth a row.
        self.rest = if rows == 0 { total } else { 0 };
        self.step(-rows, tops);
        self.clamp(content_h, view_h);
    }

    /// Moves `rows` rows down (negative: up) from the row at the top of the view.
    /// A row cut off at the top counts as the first step up.
    pub fn step(&mut self, rows: i32, tops: &[f32]) {
        if rows == 0 || tops.len() < 2 {
            return;
        }
        let last = tops.len() - 2;
        let r = row_at(tops, self.top);
        let cut = self.top > tops[r];
        let to = if rows > 0 {
            (r + rows as usize).min(last)
        } else {
            r.saturating_sub((rows.unsigned_abs() as usize).saturating_sub(usize::from(cut)))
        };
        self.top = tops[to];
    }

    /// Scrolls down (or up) by at most the view's height and lands on a row top.
    /// Going down, the row cut off at the bottom becomes the top row, so a page
    /// overlaps the last by that row and a tall row is never skipped.
    pub fn page(&mut self, down: bool, tops: &[f32], view_h: f32) {
        if tops.len() < 2 {
            return;
        }
        let r = row_at(tops, self.top);
        if down {
            let to = tops[row_at(tops, self.top + view_h)];
            self.top = if to > self.top { to } else { tops[(r + 1).min(tops.len() - 2)] };
        } else {
            let y = self.top - view_h;
            let q = row_at(tops, y);
            let to = if tops[q] >= y { tops[q] } else { tops[q + 1] };
            self.top = if to < self.top { to } else { tops[r.saturating_sub(1)] };
        }
    }

    /// Keeps `left` inside the text after the text or the view changed width.
    pub fn clamp_x(&mut self, content_w: f32, view_w: f32) {
        self.left = self.left.clamp(0.0, (content_w - view_w).max(0.0));
    }

    /// Scrolls sideways the least that shows the caret at `caret_x`. The caret
    /// is `caret_w` wide, so one past the last glyph still fits.
    pub fn reveal_x(&mut self, caret_x: f32, caret_w: f32, content_w: f32, view_w: f32) {
        if caret_x < self.left {
            self.left = caret_x;
        } else if caret_x + caret_w > self.left + view_w {
            self.left = caret_x + caret_w - view_w;
        }
        self.clamp_x(content_w, view_w);
    }

    /// Scrolls the least that shows the caret row `caret_y .. caret_y + line_height`.
    pub fn reveal(&mut self, caret_y: f32, line_height: f32, content_h: f32, view_h: f32) {
        if caret_y < self.top {
            self.top = caret_y;
        } else if caret_y + line_height > self.top + view_h {
            self.top = caret_y + line_height - view_h;
        }
        self.clamp(content_h, view_h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten rows of 20 pixels, a 60 pixel heading row (200..260), then ten more rows.
    fn tops() -> Vec<f32> {
        let mut t = vec![0.0];
        for h in std::iter::repeat_n(20.0, 10).chain([60.0]).chain(std::iter::repeat_n(20.0, 10)) {
            t.push(t.last().unwrap() + h);
        }
        t
    }

    #[test]
    fn a_notch_moves_by_rows_and_down_is_negative_delta() {
        let t: Vec<f32> = (0..=50).map(|i| i as f32 * 20.0).collect();
        let mut s = Scroll::default();
        s.wheel(-120, 3, &t, 200.0);
        assert_eq!(s.top, 60.0);
        s.wheel(-240, 5, &t, 200.0);
        assert_eq!(s.top, 260.0);
        s.wheel(120, 1, &t, 200.0);
        assert_eq!(s.top, 240.0);
    }

    #[test]
    fn a_notch_over_a_tall_row_moves_by_its_height() {
        let t = tops();
        let mut s = Scroll { top: 160.0, ..Scroll::default() };
        s.wheel(-120, 1, &t, 200.0);
        assert_eq!(s.top, 180.0);
        s.wheel(-120, 1, &t, 200.0);
        assert_eq!(s.top, 200.0);
        // The next notch passes the whole 60 pixel row.
        s.wheel(-120, 1, &t, 200.0);
        assert_eq!(s.top, 260.0);
        s.wheel(120, 1, &t, 200.0);
        assert_eq!(s.top, 200.0);
        // Three rows up from the heading row's top is three rows, not 60 pixels.
        s.wheel(120, 3, &t, 200.0);
        assert_eq!(s.top, 140.0);
    }

    #[test]
    fn a_cut_off_top_row_counts_as_the_first_step_up() {
        let t = tops();
        let mut s = Scroll { top: 230.0, ..Scroll::default() };
        s.wheel(120, 1, &t, 200.0);
        assert_eq!(s.top, 200.0);
    }

    #[test]
    fn a_small_wheel_turn_adds_up_to_a_row() {
        let t = tops();
        let mut s = Scroll::default();
        s.wheel(-60, 1, &t, 200.0);
        assert_eq!(s.top, 0.0);
        s.wheel(-60, 1, &t, 200.0);
        assert_eq!(s.top, 20.0);
    }

    #[test]
    fn the_wheel_stops_at_both_ends() {
        let t = tops();
        let mut s = Scroll::default();
        s.wheel(120, 3, &t, 200.0);
        assert_eq!(s.top, 0.0);
        s.wheel(-12000, 3, &t, 200.0);
        assert_eq!(s.top, 260.0);
        // Text shorter than the view never scrolls.
        let mut u = Scroll::default();
        u.wheel(-120, 3, &[0.0, 20.0, 40.0], 200.0);
        assert_eq!(u.top, 0.0);
    }

    #[test]
    fn a_page_lands_on_a_row_top_within_the_view_height() {
        let t = tops();
        let mut s = Scroll::default();
        // The view ends at 200, where the heading row starts.
        s.page(true, &t, 200.0);
        assert_eq!(s.top, 200.0);
        s.page(true, &t, 200.0);
        assert_eq!(s.top, 400.0);
        s.page(false, &t, 200.0);
        assert_eq!(s.top, 200.0);
        s.page(false, &t, 200.0);
        assert_eq!(s.top, 0.0);
        // A view that ends inside the tall row starts the next page on that row.
        s.top = 60.0;
        s.page(true, &t, 180.0);
        assert_eq!(s.top, 200.0);
        // Up from a cut off row never lands above the view's height.
        s.top = 230.0;
        s.page(false, &t, 100.0);
        assert_eq!(s.top, 140.0);
    }

    #[test]
    fn the_page_setting_pages_by_the_view_height() {
        let t = tops();
        let mut s = Scroll::default();
        s.wheel(-120, PAGE_SCROLL, &t, 200.0);
        assert_eq!(s.top, 200.0);
    }

    #[test]
    fn a_caret_below_or_above_the_view_scrolls_just_enough() {
        let mut s = Scroll::default();
        s.reveal(300.0, 20.0, 1000.0, 200.0);
        assert_eq!(s.top, 120.0);
        s.reveal(130.0, 20.0, 1000.0, 200.0);
        assert_eq!(s.top, 120.0);
        s.reveal(40.0, 20.0, 1000.0, 200.0);
        assert_eq!(s.top, 40.0);
    }

    #[test]
    fn a_caret_left_or_right_of_the_view_scrolls_sideways_just_enough() {
        let mut s = Scroll::default();
        s.reveal_x(500.0, 1.0, 1000.0, 200.0);
        assert_eq!(s.left, 301.0);
        s.reveal_x(350.0, 1.0, 1000.0, 200.0);
        assert_eq!(s.left, 301.0);
        s.reveal_x(100.0, 1.0, 1000.0, 200.0);
        assert_eq!(s.left, 100.0);
        // Never past the end of the text.
        s.reveal_x(2000.0, 1.0, 1000.0, 200.0);
        assert_eq!(s.left, 800.0);
        s.clamp_x(100.0, 200.0);
        assert_eq!(s.left, 0.0);
    }
}
