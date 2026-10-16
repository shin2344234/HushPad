//! Draws markdown tables as grids over their invisible source text.

use windows::Win32::Foundation::{COLORREF, RECT, SIZE};
use zeroize::Zeroizing;
use windows::Win32::Graphics::Gdi::{
    CreateSolidBrush, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE,
    DT_VCENTER, DeleteObject, DrawTextW, FillRect, GetTextExtentPoint32W, HDC, HFONT, SelectObject,
    SetBkMode, SetTextColor, TRANSPARENT,
};

use crate::editor::{Editor, TABLE_ROW_PT};
use crate::markdown::{Align, Table};
use crate::window::{BG, TEXT, scale};

const CELL_PAD: i32 = 10;
const MIN_COL: i32 = 40;
const HEADER_BG: COLORREF = COLORREF(0x0031_2D2B);
const LINE: COLORREF = COLORREF(0x0042_3D3A);

pub struct Fonts {
    pub body: HFONT,
    pub header: HFONT,
}

pub struct Layout {
    /// Column edges, one more than the column count.
    pub cols: Vec<i32>,
    /// Top and bottom of each source row, delimiter row included.
    pub rows: Vec<(i32, i32)>,
}

impl Layout {
    pub fn bounds(&self) -> RECT {
        RECT {
            left: self.cols[0],
            top: self.rows.first().map_or(0, |r| r.0),
            right: *self.cols.last().unwrap_or(&0),
            bottom: self.rows.last().map_or(0, |r| r.1),
        }
    }

    /// The source row and column under a point.
    pub fn hit(&self, x: i32, y: i32) -> Option<(usize, usize)> {
        let row = self.rows.iter().position(|&(t, b)| y >= t && y < b)?;
        let col = self.cols.windows(2).position(|w| x >= w[0] && x < w[1])?;
        Some((row, col))
    }
}

fn text_width(hdc: HDC, text: &str) -> i32 {
    // Cell text is note text, so the copy is wiped once Windows has it.
    let wide = Zeroizing::new(text.encode_utf16().collect::<Vec<u16>>());
    // An empty slice reaches Windows as a dangling pointer.
    if wide.is_empty() {
        return 0;
    }
    let mut size = SIZE::default();
    unsafe {
        let _ = GetTextExtentPoint32W(hdc, &wide, &mut size);
    }
    size.cx
}

pub fn layout(hdc: HDC, ed: &Editor, table: &Table, fonts: &Fonts, dpi: u32) -> Layout {
    let ncols = table.rows.iter().filter(|r| !r.delimiter).map(|r| r.cells.len()).max().unwrap_or(0).max(1);
    let mut widths = vec![scale(MIN_COL, dpi); ncols];
    unsafe {
        for (i, row) in table.rows.iter().enumerate().filter(|(_, r)| !r.delimiter) {
            let old = SelectObject(hdc, if i == 0 { fonts.header } else { fonts.body }.into());
            for (c, (_, text)) in row.cells.iter().enumerate().take(ncols) {
                widths[c] = widths[c].max(text_width(hdc, text) + scale(CELL_PAD, dpi) * 2);
            }
            SelectObject(hdc, old);
        }
    }

    let (left, _) = ed.pos_from_char(table.start);
    let mut cols = vec![left];
    for w in widths {
        cols.push(cols.last().unwrap() + w);
    }

    // Rows tile from one line's top to the next. RichEdit lays them out at
    // TABLE_ROW_PT, so the last row borrows that height.
    let tops: Vec<i32> = table.rows.iter().map(|r| ed.pos_from_char(r.start).1).collect();
    let row_px = (TABLE_ROW_PT * dpi as f32 / 72.0).round() as i32;
    let rows = tops
        .iter()
        .enumerate()
        .map(|(i, &top)| (top, tops.get(i + 1).copied().unwrap_or(top + row_px)))
        .collect();
    Layout { cols, rows }
}

unsafe fn fill(hdc: HDC, r: RECT, color: COLORREF) {
    unsafe {
        let brush = CreateSolidBrush(color);
        FillRect(hdc, &r, brush);
        let _ = DeleteObject(brush.into());
    }
}

pub fn paint(hdc: HDC, table: &Table, layout: &Layout, fonts: &Fonts, dpi: u32) {
    let bounds = layout.bounds();
    let pad = scale(CELL_PAD, dpi);
    unsafe {
        fill(hdc, bounds, BG);
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, TEXT);

        for (i, (row, &(top, bottom))) in table.rows.iter().zip(&layout.rows).enumerate() {
            let band = RECT { top, bottom, ..bounds };
            if row.delimiter {
                fill(hdc, band, LINE);
                continue;
            }
            if i == 0 {
                fill(hdc, band, HEADER_BG);
            }
            let old = SelectObject(hdc, if i == 0 { fonts.header } else { fonts.body }.into());
            for (c, (_, text)) in row.cells.iter().enumerate().take(layout.cols.len() - 1) {
                let mut r = RECT {
                    left: layout.cols[c] + pad,
                    right: layout.cols[c + 1] - pad,
                    top,
                    bottom,
                };
                let align = match table.aligns.get(c) {
                    Some(Align::Center) => DT_CENTER,
                    Some(Align::Right) => DT_RIGHT,
                    _ => DT_LEFT,
                };
                let mut wide = Zeroizing::new(text.encode_utf16().collect::<Vec<u16>>());
                if wide.is_empty() {
                    continue;
                }
                DrawTextW(hdc, &mut wide, &mut r, align | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS);
            }
            SelectObject(hdc, old);
            // Line under each body row.
            if i > 0 {
                fill(hdc, RECT { top: bottom - 1, ..band }, LINE);
            }
        }

        // Outer border and column dividers.
        for &x in &layout.cols {
            let x = x.min(bounds.right - 1);
            fill(hdc, RECT { left: x, right: x + 1, ..bounds }, LINE);
        }
        fill(hdc, RECT { bottom: bounds.top + 1, ..bounds }, LINE);
    }
}
