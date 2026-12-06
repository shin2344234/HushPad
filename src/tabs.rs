//! Tab strip geometry and drawing. Sizes are pixels at 96 DPI, scaled on use.

use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    CreateSolidBrush, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
    DeleteObject, DrawTextW, GetStockObject, HDC, HFONT, NULL_PEN, RoundRect, SelectObject, SetBkMode,
    SetTextColor, TRANSPARENT,
};

use crate::theme;
use crate::window::scale;

pub const STRIP_H: i32 = 36;
const TAB_TOP: i32 = 5;
const TAB_H: i32 = 28;
const TAB_MIN_W: i32 = 90;
const TAB_MAX_W: i32 = 200;
const GAP: i32 = 4;
const CLOSE: i32 = 18;
const TEXT_INSET: i32 = 10;
pub const RADIUS: i32 = 8;
const ICON_W: i32 = 18;
const BUTTON_W: i32 = 30;

/// Buttons right of the tabs, left to right.
pub const LIBRARY_BUTTON: usize = 0;
pub const SETTINGS_BUTTON: usize = 1;
pub const MAXIMIZE_BUTTON: usize = 2;
const BUTTONS: usize = 3;

/// Strip width the buttons take, for sizing the tab area beside them.
pub fn buttons_width(dpi: u32) -> i32 {
    scale((BUTTON_W + GAP) * BUTTONS as i32, dpi)
}
/// Strip width kept free on the right so the window can always be dragged.
const DRAG_ROOM: i32 = 60;


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    None,
    Tab(usize),
    Close(usize),
    Plus,
    /// One of the buttons right of the tabs.
    Button(usize),
}

pub struct Geometry {
    pub dpi: u32,
    pub left: i32,
    pub width: i32,
    pub count: usize,
}

impl Geometry {
    fn px(&self, v: i32) -> i32 {
        scale(v, self.dpi)
    }

    fn tab_w(&self) -> i32 {
        let n = self.count.max(1) as i32;
        let avail = self.width - self.px(TAB_H + GAP) - self.px(DRAG_ROOM) - self.px(GAP) * (n - 1);
        (avail / n).clamp(self.px(TAB_MIN_W), self.px(TAB_MAX_W))
    }

    pub fn tab_rect(&self, i: usize) -> RECT {
        let w = self.tab_w();
        let left = self.left + (w + self.px(GAP)) * i as i32;
        RECT {
            left,
            top: self.px(TAB_TOP),
            right: left + w,
            bottom: self.px(TAB_TOP + TAB_H),
        }
    }

    pub fn close_rect(&self, i: usize) -> RECT {
        let tab = self.tab_rect(i);
        let size = self.px(CLOSE);
        let right = tab.right - self.px(5);
        let top = tab.top + (tab.bottom - tab.top - size) / 2;
        RECT {
            left: right - size,
            top,
            right,
            bottom: top + size,
        }
    }

    pub fn plus_rect(&self) -> RECT {
        let left = if self.count == 0 { self.left } else { self.tab_rect(self.count - 1).right + self.px(GAP) };
        RECT {
            left,
            top: self.px(TAB_TOP),
            right: left + self.px(TAB_H),
            bottom: self.px(TAB_TOP + TAB_H),
        }
    }

    /// Button `i` right of the tab area, which `width` doesn't include.
    pub fn button_rect(&self, i: usize) -> RECT {
        let w = self.px(BUTTON_W);
        let left = self.left + self.width + self.px(GAP) + (w + self.px(GAP)) * i as i32;
        RECT {
            left,
            top: self.px(TAB_TOP),
            right: left + w,
            bottom: self.px(TAB_TOP + TAB_H),
        }
    }

    pub fn hit(&self, x: i32, y: i32) -> Hit {
        let inside = |r: RECT| x >= r.left && x < r.right && y >= r.top && y < r.bottom;
        if let Some(i) = (0..BUTTONS).find(|&i| inside(self.button_rect(i))) {
            return Hit::Button(i);
        }
        for i in 0..self.count {
            if inside(self.close_rect(i)) {
                return Hit::Close(i);
            }
            if inside(self.tab_rect(i)) {
                return Hit::Tab(i);
            }
        }
        if inside(self.plus_rect()) { Hit::Plus } else { Hit::None }
    }

    /// The tab slot under `x`, for drag reordering.
    pub fn slot_at(&self, x: i32) -> usize {
        let step = self.tab_w() + self.px(GAP);
        (((x - self.left) / step.max(1)).max(0) as usize).min(self.count.saturating_sub(1))
    }
}

pub unsafe fn fill_round(hdc: HDC, r: RECT, color: COLORREF, radius: i32) {
    unsafe {
        let brush = CreateSolidBrush(color);
        let old_brush = SelectObject(hdc, brush.into());
        let old_pen = SelectObject(hdc, GetStockObject(NULL_PEN));
        // A null pen leaves the right and bottom edge unpainted, hence the +1.
        let _ = RoundRect(hdc, r.left, r.top, r.right + 1, r.bottom + 1, radius, radius);
        SelectObject(hdc, old_pen);
        SelectObject(hdc, old_brush);
        let _ = DeleteObject(brush.into());
    }
}

unsafe fn draw_text(hdc: HDC, text: &str, mut r: RECT, color: COLORREF, center: bool) {
    // Tab titles are note text.
    let mut wide = crate::secret::to_utf16(text);
    let align = if center { DT_CENTER } else { DT_LEFT };
    // An empty slice reaches Windows as a dangling pointer, which DrawTextW reads.
    if wide.is_empty() {
        return;
    }
    unsafe {
        SetTextColor(hdc, color);
        DrawTextW(hdc, &mut wide, &mut r, align | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS);
    }
}

/// Draws the strip. `icons` holds an optional glyph per tab, drawn in
/// `icon_font` before its title.
#[allow(clippy::too_many_arguments)]
pub fn paint(
    hdc: HDC,
    geo: &Geometry,
    titles: &[&str],
    icons: &[Option<char>],
    active: usize,
    hover: Hit,
    font: HFONT,
    icon_font: HFONT,
    maximized: bool,
) {
    unsafe {
        let old_font = SelectObject(hdc, font.into());
        SetBkMode(hdc, TRANSPARENT);
        let radius = geo.px(RADIUS);

        for (i, title) in titles.iter().enumerate() {
            let tab = geo.tab_rect(i);
            let hovered = matches!(hover, Hit::Tab(h) | Hit::Close(h) if h == i);
            if i == active {
                fill_round(hdc, tab, theme::tab_active(), radius);
            } else if hovered {
                fill_round(hdc, tab, theme::tab_hover(), radius);
            }

            let show_close = i == active || hovered;
            let close = geo.close_rect(i);
            let mut text_rect = RECT {
                left: tab.left + geo.px(TEXT_INSET),
                right: if show_close { close.left - geo.px(2) } else { tab.right - geo.px(TEXT_INSET) },
                ..tab
            };
            let color = if i == active { theme::tab_active_text() } else { theme::muted() };
            if let Some(Some(icon)) = icons.get(i) {
                let icon_rect = RECT {
                    right: text_rect.left + geo.px(ICON_W),
                    ..text_rect
                };
                SelectObject(hdc, icon_font.into());
                draw_text(hdc, &icon.to_string(), icon_rect, color, false);
                SelectObject(hdc, font.into());
                text_rect.left = icon_rect.right;
            }
            draw_text(hdc, title, text_rect, color, false);

            if show_close {
                if hover == Hit::Close(i) {
                    fill_round(hdc, close, theme::close_hover(), radius / 2);
                }
                let x_color = if hover == Hit::Close(i) { theme::text() } else { color };
                draw_text(hdc, "\u{00D7}", close, x_color, true);
            }
        }

        let plus = geo.plus_rect();
        if hover == Hit::Plus {
            fill_round(hdc, plus, theme::tab_hover(), radius);
        }
        draw_text(hdc, "+", plus, if hover == Hit::Plus { theme::text() } else { theme::muted() }, true);

        // Segoe Fluent Icons: Library, Settings, and Maximize or Restore.
        SelectObject(hdc, icon_font.into());
        let glyphs = ['\u{E8F1}', '\u{E713}', if maximized { '\u{E923}' } else { '\u{E922}' }];
        for (i, glyph) in glyphs.into_iter().enumerate() {
            let r = geo.button_rect(i);
            let hovered = hover == Hit::Button(i);
            if hovered {
                fill_round(hdc, r, theme::tab_hover(), radius);
            }
            draw_text(hdc, &glyph.to_string(), r, if hovered { theme::text() } else { theme::muted() }, true);
        }
        SelectObject(hdc, old_font);
    }
}

/// The slot the active tab moves to when shifted by `delta`, or `None` at an end.
pub fn moved_slot(active: usize, len: usize, delta: isize) -> Option<usize> {
    let target = active.checked_add_signed(delta)?;
    (active < len && target < len).then_some(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_sit_right_of_the_tab_area() {
        let g = geo(1);
        let b = g.button_rect(SETTINGS_BUTTON);
        assert!(b.left > g.left + g.width);
        assert_eq!(g.hit(b.left + 2, b.top + 2), Hit::Button(SETTINGS_BUTTON));
        let f = g.button_rect(MAXIMIZE_BUTTON);
        assert!(f.left >= b.right);
        assert_eq!(g.hit(f.left + 2, f.top + 2), Hit::Button(MAXIMIZE_BUTTON));
    }

    fn geo(count: usize) -> Geometry {
        Geometry {
            dpi: 96,
            left: 14,
            width: 732,
            count,
        }
    }

    #[test]
    fn tabs_shrink_to_fit_and_stop_at_minimum() {
        assert_eq!(geo(1).tab_w(), TAB_MAX_W);
        let five = geo(5).tab_w();
        assert!(five < TAB_MAX_W && five > TAB_MIN_W, "{five}");
        assert_eq!(geo(20).tab_w(), TAB_MIN_W);
    }

    #[test]
    fn hits() {
        let g = geo(2);
        let t1 = g.tab_rect(1);
        assert_eq!(g.hit(t1.left + 3, t1.top + 3), Hit::Tab(1));
        let c0 = g.close_rect(0);
        assert_eq!(g.hit(c0.left + 2, c0.top + 2), Hit::Close(0));
        let p = g.plus_rect();
        assert_eq!(g.hit(p.left + 2, p.top + 2), Hit::Plus);
        assert_eq!(g.hit(p.right + 50, p.top + 2), Hit::None);
        assert_eq!(g.hit(t1.left + 3, 1), Hit::None);
    }

    #[test]
    fn drag_slots() {
        let g = geo(3);
        assert_eq!(g.slot_at(0), 0);
        assert_eq!(g.slot_at(g.tab_rect(1).left + 1), 1);
        assert_eq!(g.slot_at(5000), 2);
    }

    #[test]
    fn moved_slot_stops_at_the_ends() {
        assert_eq!(moved_slot(1, 3, -1), Some(0));
        assert_eq!(moved_slot(1, 3, 1), Some(2));
        assert_eq!(moved_slot(0, 3, -1), None);
        assert_eq!(moved_slot(2, 3, 1), None);
        assert_eq!(moved_slot(0, 1, 1), None);
        assert_eq!(moved_slot(0, 0, 1), None);
    }
}
