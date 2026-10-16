//! Ctrl+Shift+F: one search over every open note, with a results list in
//! place of the editor. The find bar at the bottom holds the search text.
//! Matching runs on the text already in memory and writes nothing to disk.

use windows::Win32::Graphics::Gdi::{DT_END_ELLIPSIS, GetTextExtentPoint32W};

use super::*;
use crate::search;

/// Results kept per note and overall, so a one-letter search stays quick.
const PER_NOTE: usize = 50;
const TOTAL: usize = 500;
const SNIPPET_LEN: usize = 120;
// Pixels at 96 DPI.
const ROW_H: i32 = 50;
const HEADER_H: i32 = 30;
const ROW_INSET: i32 = 10;
const WHEEL_ROWS: i32 = 3;

const SELECTED_BG: COLORREF = COLORREF(0x0031_2D2B);
const HIT_FG: COLORREF = COLORREF(0x00F7_A27A);

struct Hit {
    note_id: String,
    title: String,
    range: (u32, u32),
    snippet: search::Snippet,
}

impl Drop for Hit {
    fn drop(&mut self) {
        zeroize::Zeroize::zeroize(&mut self.title);
    }
}

#[derive(Default)]
pub(super) struct FindAll {
    hits: Vec<Hit>,
    notes: usize,
    /// More matches exist than the list holds.
    capped: bool,
    selected: usize,
    /// Index of the first row on screen.
    scroll: usize,
}

pub(super) fn is_open() -> bool {
    with_app(|app| app.find_all.is_some()).unwrap_or(false)
}

/// Opens the find bar in all-notes mode, keeping any text already typed.
pub(super) fn open() {
    let hwnd = main_hwnd();
    let edit = H.with(|h| h.find_edit.get());
    with_app(|app| {
        app.settings_page = None;
        app.find_open = true;
        app.find_all = Some(FindAll::default());
        app.find_status.clear();
    });
    layout(hwnd);
    unsafe {
        let _ = ShowWindow(edit, SW_SHOW);
        let _ = SetFocus(Some(edit));
        SendMessageW(edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
    }
    update();
}

/// Back to searching the open note only.
pub(super) fn to_single_note() {
    with_app(|app| app.find_all = None);
    layout(main_hwnd());
    find_step(FindMode::FromSelectionStart);
}

/// Runs the search again for the text in the find bar.
pub(super) fn update() {
    let needle = find_text();
    with_app(|app| {
        let Some(state) = app.find_all.as_mut() else {
            return;
        };
        *state = FindAll::default();
        if needle.is_empty() {
            return;
        }
        for ed in app.tabs.iter().filter(|e| !e.is_locked()) {
            if state.hits.len() >= TOTAL {
                state.capped = true;
                break;
            }
            let text = ed.read_text();
            let found = search::find_all(&text, &needle, PER_NOTE + 1);
            if found.is_empty() {
                continue;
            }
            state.notes += 1;
            state.capped |= found.len() > PER_NOTE;
            for range in found.into_iter().take(PER_NOTE.min(TOTAL - state.hits.len())) {
                state.hits.push(Hit {
                    note_id: ed.note_id.clone(),
                    title: ed.title.clone(),
                    range,
                    snippet: search::snippet(&text, range, SNIPPET_LEN),
                });
            }
        }
    });
    invalidate();
}

/// The results list's area: under the tab strip, above the find bar.
fn area(hwnd: HWND) -> RECT {
    let dpi = dpi_of(hwnd);
    let rc = client_rect(hwnd);
    let pad = scale(PAD, dpi);
    RECT {
        left: pad,
        top: scale(STRIP_H, dpi),
        right: rc.right - pad,
        bottom: rc.bottom - pad - scale(BAR_H, dpi),
    }
}

fn visible_rows(hwnd: HWND) -> usize {
    let dpi = dpi_of(hwnd);
    let r = area(hwnd);
    ((r.bottom - r.top - scale(HEADER_H, dpi)) / scale(ROW_H, dpi)).max(1) as usize
}

fn keep_selection_visible(state: &mut FindAll, rows: usize) {
    if state.selected < state.scroll {
        state.scroll = state.selected;
    } else if state.selected >= state.scroll + rows {
        state.scroll = state.selected + 1 - rows;
    }
}

pub(super) fn move_selection(delta: isize) {
    let rows = visible_rows(main_hwnd());
    with_app(|app| {
        let Some(state) = app.find_all.as_mut() else {
            return;
        };
        if state.hits.is_empty() {
            return;
        }
        let last = state.hits.len() as isize - 1;
        state.selected = (state.selected as isize + delta).clamp(0, last) as usize;
        keep_selection_visible(state, rows);
    });
    invalidate();
}

pub(super) fn page() -> isize {
    visible_rows(main_hwnd()).saturating_sub(1).max(1) as isize
}

pub(super) fn wheel(delta: i16) {
    let rows = visible_rows(main_hwnd());
    let steps = -(delta as i32) / 120 * WHEEL_ROWS;
    with_app(|app| {
        if let Some(state) = app.find_all.as_mut() {
            let max = state.hits.len().saturating_sub(rows) as i32;
            state.scroll = (state.scroll as i32 + steps).clamp(0, max) as usize;
        }
    });
    invalidate();
}

/// Opens the selected result: switches to its note, selects the match, and
/// leaves the find bar searching that note.
pub(super) fn open_selected() {
    let target = with_app(|app| {
        let state = app.find_all.as_ref()?;
        let hit = state.hits.get(state.selected)?;
        Some((hit.note_id.clone(), hit.range))
    })
    .flatten();
    let Some((note_id, (start, end))) = target else {
        return;
    };
    with_app(|app| {
        app.find_all = None;
        if let Some(i) = app.tabs.iter().position(|e| e.note_id == note_id) {
            activate(app, i);
        }
    });
    layout(main_hwnd());
    let needle = find_text();
    with_app(|app| {
        let Some(ed) = app.tabs.get_mut(app.active) else {
            return;
        };
        ed.select_and_reveal(start, end);
        let (total, index) = ed.count_matches(&needle, start);
        app.find_status = format!("{index} of {total}");
    });
    unsafe {
        let _ = SetFocus(active_editor_hwnd());
    }
    invalidate();
}

/// A click on the list opens the result under it. Returns false outside the list.
pub(super) fn click(hwnd: HWND, x: i32, y: i32) -> bool {
    let r = area(hwnd);
    if !is_open() || x < r.left || x >= r.right || y < r.top || y >= r.bottom {
        return false;
    }
    let dpi = dpi_of(hwnd);
    let top = r.top + scale(HEADER_H, dpi);
    if y < top {
        return true;
    }
    let row = ((y - top) / scale(ROW_H, dpi)) as usize;
    let picked = with_app(|app| {
        let state = app.find_all.as_mut()?;
        let index = state.scroll + row;
        (index < state.hits.len()).then(|| state.selected = index)
    })
    .flatten();
    if picked.is_some() {
        open_selected();
    }
    true
}

fn text_width(hdc: HDC, text: &[u16]) -> i32 {
    if text.is_empty() {
        return 0;
    }
    let mut size = windows::Win32::Foundation::SIZE::default();
    unsafe {
        let _ = GetTextExtentPoint32W(hdc, text, &mut size);
    }
    size.cx
}

unsafe fn draw(hdc: HDC, text: &str, r: &mut RECT, color: COLORREF) {
    // An empty slice reaches Windows as a dangling pointer, which DrawTextW reads.
    if text.is_empty() {
        return;
    }
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    unsafe {
        SetTextColor(hdc, color);
        DrawTextW(hdc, &mut wide, r, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS);
    }
}

pub(super) fn paint(hwnd: HWND, hdc: HDC, app: &App) {
    let Some(state) = &app.find_all else {
        return;
    };
    let dpi = dpi_of(hwnd);
    let r = area(hwnd);
    let px = |v: i32| scale(v, dpi);
    let (ui_font, field_font) = H.with(|h| (h.ui_font.get(), h.field_font.get()));
    unsafe {
        SetBkMode(hdc, TRANSPARENT);
        let old = SelectObject(hdc, ui_font.into());
        let summary = match (state.hits.len(), state.notes) {
            (0, _) if find_text().is_empty() => "Type to search every open note.".to_string(),
            (0, _) => "No matches in your open notes.".to_string(),
            (n, notes) => format!(
                "{}{n} match{} in {notes} note{}",
                if state.capped { "First " } else { "" },
                if n == 1 { "" } else { "es" },
                if notes == 1 { "" } else { "s" },
            ),
        };
        let mut header = RECT {
            left: r.left + px(ROW_INSET),
            bottom: r.top + px(HEADER_H),
            ..r
        };
        draw(hdc, &summary, &mut header, MUTED);

        SelectObject(hdc, field_font.into());
        let line_h = px(ROW_H) / 2 - px(3);
        let mut top = r.top + px(HEADER_H);
        for (i, hit) in state.hits.iter().enumerate().skip(state.scroll) {
            if top + px(ROW_H) > r.bottom {
                break;
            }
            let row = RECT {
                top,
                bottom: top + px(ROW_H),
                ..r
            };
            if i == state.selected {
                let brush = CreateSolidBrush(SELECTED_BG);
                FillRect(hdc, &row, brush);
                let _ = DeleteObject(brush.into());
            }
            let left = row.left + px(ROW_INSET);
            let right = row.right - px(ROW_INSET);
            let mut title = RECT {
                left,
                right,
                top: top + px(4),
                bottom: top + px(4) + line_h,
            };
            draw(hdc, &hit.title, &mut title, TEXT);

            // The snippet in three runs so the match stands out.
            let mut x = left;
            let line = |x: i32| RECT {
                left: x,
                right,
                top: title.bottom,
                bottom: title.bottom + line_h,
            };
            for (text, color) in [(&hit.snippet.before, MUTED), (&hit.snippet.hit, HIT_FG), (&hit.snippet.after, MUTED)] {
                if x >= right {
                    break;
                }
                let mut rr = line(x);
                draw(hdc, text, &mut rr, color);
                let wide: Vec<u16> = text.encode_utf16().collect();
                x += text_width(hdc, &wide);
            }
            top += px(ROW_H);
        }
        SelectObject(hdc, old);
    }
}
