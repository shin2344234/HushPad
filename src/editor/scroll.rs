//! Vertical scrolling of the editor (F31, P9.6). The view is a pixel offset
//! from the top of the text. The wheel moves it by the Windows lines-per-notch
//! setting, and typing or a caret move scrolls just far enough to show the caret.

/// SPI_GETWHEELSCROLLLINES value that means "one page per notch".
pub const PAGE_SCROLL: u32 = u32::MAX;
/// One wheel notch in the WM_MOUSEWHEEL delta.
const NOTCH: i32 = 120;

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

    /// Applies a wheel turn. `delta` is the signed WM_MOUSEWHEEL delta (positive
    /// is away from the user, which scrolls up). `lines` is the Windows
    /// lines-per-notch setting or `PAGE_SCROLL`.
    pub fn wheel(&mut self, delta: i32, lines: u32, line_height: f32, content_h: f32, view_h: f32) {
        let total = self.rest + delta;
        let step = if lines == PAGE_SCROLL {
            // A page per notch, leaving one row of overlap.
            (view_h - line_height).max(line_height)
        } else {
            lines as f32 * line_height
        };
        self.top -= total as f32 / NOTCH as f32 * step;
        self.rest = 0;
        self.clamp(content_h, view_h);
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

    #[test]
    fn a_notch_moves_by_the_lines_setting_and_down_is_negative_delta() {
        let mut s = Scroll::default();
        s.wheel(-120, 3, 20.0, 1000.0, 200.0);
        assert_eq!(s.top, 60.0);
        s.wheel(-240, 5, 20.0, 1000.0, 200.0);
        assert_eq!(s.top, 260.0);
        s.wheel(120, 1, 20.0, 1000.0, 200.0);
        assert_eq!(s.top, 240.0);
    }

    #[test]
    fn the_wheel_stops_at_both_ends() {
        let mut s = Scroll::default();
        s.wheel(120, 3, 20.0, 1000.0, 200.0);
        assert_eq!(s.top, 0.0);
        s.wheel(-12000, 3, 20.0, 1000.0, 200.0);
        assert_eq!(s.top, 800.0);
        // Text shorter than the view never scrolls.
        let mut t = Scroll::default();
        t.wheel(-120, 3, 20.0, 100.0, 200.0);
        assert_eq!(t.top, 0.0);
    }

    #[test]
    fn page_setting_scrolls_a_page_less_one_row() {
        let mut s = Scroll::default();
        s.wheel(-120, PAGE_SCROLL, 20.0, 1000.0, 200.0);
        assert_eq!(s.top, 180.0);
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
