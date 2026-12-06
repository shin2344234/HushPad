//! The library panel (F33): the shelf tree and its notes, docked on the right
//! of the main window. It is a tree view child. Each note shows by name, and
//! resting the pointer on one shows the date it was put away.
//!
//! An empty library shows a message in a static control in place of the tree.

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, SYSTEMTIME, WPARAM};
use windows::Win32::Graphics::Gdi::{HDC, SetBkColor, SetTextColor};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
use windows::Win32::UI::Controls::{
    HTREEITEM, NMHDR, NMTVGETINFOTIPW, NM_DBLCLK, TVE_EXPAND, TVGN_CARET, TVI_LAST, TVM_GETITEMW, TVM_GETNEXTITEM, TVI_ROOT, TVIF_PARAM, TVIF_STATE, TVIF_TEXT,
    TVINSERTSTRUCTW, TVINSERTSTRUCTW_0, TVIS_BOLD, TVITEMW, TVM_DELETEITEM, TVM_EXPAND, TVM_INSERTITEMW,
    TVM_SETBKCOLOR, TVM_SETTEXTCOLOR, TVN_GETINFOTIPW, TVS_HASBUTTONS, TVS_HASLINES, TVS_INFOTIP,
    TVS_LINESATROOT, TVS_SHOWSELALWAYS, WC_TREEVIEWW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, SetFocus, VIRTUAL_KEY, VK_CONTROL, VK_ESCAPE, VK_RETURN, VK_SHIFT};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, MoveWindow, SendMessageW, ShowWindow, SW_HIDE, SW_SHOW, WINDOW_EX_STYLE, WM_KEYDOWN, WM_SETFONT,
    WS_BORDER, WS_CHILD, WS_TABSTOP,
};
use windows::core::{PWSTR, w};
use zeroize::Zeroize;

use super::*;

/// Panel width at 96 DPI.
const PANEL_W: i32 = 280;
const EMPTY_TEXT: &str = "The library is empty. To put a note here, right-click its tab and choose Move to library.";

struct State {
    tree: HWND,
    empty: HWND,
    open: bool,
    /// Put-away date by tree item `lParam`: None for a shelf, Some(unix seconds) for a note.
    dates: Vec<Option<u64>>,
    /// Note id by tree item `lParam`, None for a shelf.
    ids: Vec<Option<String>>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    STATE.with(|s| s.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

/// Makes the two child controls, hidden. Called once when the main window is built.
pub(super) unsafe fn create(parent: HWND, instance: windows::Win32::Foundation::HMODULE) {
    unsafe {
        let style = WS_CHILD
            | WS_BORDER
            | WS_TABSTOP
            | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                TVS_HASLINES | TVS_LINESATROOT | TVS_HASBUTTONS | TVS_SHOWSELALWAYS | TVS_INFOTIP,
            );
        let tree = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            WC_TREEVIEWW,
            None,
            style,
            0,
            0,
            0,
            0,
            Some(parent),
            None,
            Some(instance.into()),
            None,
        )
        .unwrap_or_default();
        let empty = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            None,
            WS_CHILD,
            0,
            0,
            0,
            0,
            Some(parent),
            None,
            Some(instance.into()),
            None,
        )
        .unwrap_or_default();
        let wide: Vec<u16> = EMPTY_TEXT.encode_utf16().chain(Some(0)).collect();
        let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowTextW(empty, windows::core::PCWSTR(wide.as_ptr()));
        let _ = SetWindowSubclass(tree, Some(tree_proc), 1, 0);
        STATE.with(|s| {
            *s.borrow_mut() = Some(State {
                tree,
                empty,
                open: false,
                dates: Vec::new(),
                ids: Vec::new(),
            })
        });
    }
}

/// The panel's controls, to give the UI font.
pub(super) fn controls() -> [HWND; 2] {
    with_state(|st| [st.tree, st.empty]).unwrap_or_default()
}

/// Whether the panel shows right now. A locked or still-locking window shows none.
pub(super) fn is_open() -> bool {
    let unlocked = with_app(|app| app.screen.is_none() && app.vault.is_some()).unwrap_or(false);
    unlocked && with_state(|st| st.open).unwrap_or(false)
}

/// Width the panel and the gap before it take from the editor, in pixels.
pub(super) fn reserved(dpi: u32) -> i32 {
    if is_open() { scale(PANEL_W + PAD, dpi) } else { 0 }
}

/// Opens or closes the panel. Does nothing while locked.
pub(super) fn toggle() {
    if with_app(|app| app.screen.is_some() || app.vault.is_none()).unwrap_or(true) {
        return;
    }
    let open = with_state(|st| {
        st.open = !st.open;
        st.open
    })
    .unwrap_or(false);
    if open {
        refresh();
    } else {
        clear();
    }
    layout(main_hwnd());
    if open {
        if let Some(tree) = with_state(|st| st.tree) {
            unsafe {
                let _ = SetFocus(Some(tree));
            }
        }
    } else {
        restore_focus();
    }
}

/// Closes the panel and drops its rows, as locking does.
pub(super) fn close() {
    if with_state(|st| std::mem::replace(&mut st.open, false)).unwrap_or(false) {
        clear();
    }
}

fn clear() {
    with_state(|st| {
        unsafe {
            SendMessageW(st.tree, TVM_DELETEITEM, None, Some(LPARAM(TVI_ROOT.0)));
        }
        st.dates.clear();
        st.ids.clear();
    });
}

/// Rebuilds the rows from the vault. A no-op while the panel is closed.
pub(super) fn refresh() {
    if !with_state(|st| st.open).unwrap_or(false) {
        return;
    }
    let Some((shelves, library)) =
        with_app(|app| app.vault.as_ref().map(|v| (v.shelves().to_vec(), v.library().to_vec()))).flatten()
    else {
        return;
    };
    with_state(|st| {
        unsafe {
            SendMessageW(st.tree, TVM_DELETEITEM, None, Some(LPARAM(TVI_ROOT.0)));
            let (bg, fg) = (crate::theme::field_bg().0 as isize, crate::theme::text().0 as isize);
            SendMessageW(st.tree, TVM_SETBKCOLOR, None, Some(LPARAM(bg)));
            SendMessageW(st.tree, TVM_SETTEXTCOLOR, None, Some(LPARAM(fg)));
            st.dates.clear();
            st.ids.clear();
            fill(st, TVI_ROOT, None, &shelves, &library);
        }
    });
}

/// Adds the shelves under `parent` and then its notes, each sorted by name.
unsafe fn fill(
    st: &mut State,
    parent_item: HTREEITEM,
    parent: Option<&str>,
    shelves: &[crate::vault::Shelf],
    library: &[crate::vault::LibraryEntry],
) {
    unsafe {
        let mut kids: Vec<&crate::vault::Shelf> =
            shelves.iter().filter(|s| s.parent.as_deref() == parent).collect();
        kids.sort_by_key(|s| s.name.to_lowercase());
        // A shelf that holds itself, which a damaged index could make, ends the walk at depth 64.
        for shelf in kids {
            let item = insert(st, parent_item, &shelf.name, None, None, true);
            if depth_of(shelves, &shelf.id) < 64 {
                fill(st, item, Some(&shelf.id), shelves, library);
            }
            SendMessageW(st.tree, TVM_EXPAND, Some(WPARAM(TVE_EXPAND.0 as usize)), Some(LPARAM(item.0)));
        }
        let mut notes: Vec<&crate::vault::LibraryEntry> =
            library.iter().filter(|e| e.shelf.as_deref() == parent).collect();
        notes.sort_by_key(|e| e.name.to_lowercase());
        for note in notes {
            insert(st, parent_item, &note.name, Some(note.date), Some(note.id.clone()), false);
        }
    }
}

fn depth_of(shelves: &[crate::vault::Shelf], id: &str) -> usize {
    let mut depth = 0;
    let mut at = id;
    while let Some(parent) = shelves.iter().find(|s| s.id == at).and_then(|s| s.parent.as_deref()) {
        depth += 1;
        if depth >= 64 {
            break;
        }
        at = parent;
    }
    depth
}

unsafe fn insert(st: &mut State, parent: HTREEITEM, name: &str, date: Option<u64>, id: Option<String>, shelf: bool) -> HTREEITEM {
    unsafe {
        let mut text: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let index = st.dates.len();
        st.dates.push(date);
        st.ids.push(id);
        let insert = TVINSERTSTRUCTW {
            hParent: parent,
            hInsertAfter: TVI_LAST,
            Anonymous: TVINSERTSTRUCTW_0 {
                item: TVITEMW {
                    mask: TVIF_TEXT | TVIF_PARAM | TVIF_STATE,
                    pszText: PWSTR(text.as_mut_ptr()),
                    lParam: LPARAM(index as isize),
                    state: if shelf { TVIS_BOLD } else { Default::default() },
                    stateMask: TVIS_BOLD,
                    ..Default::default()
                },
            },
        };
        let item = SendMessageW(st.tree, TVM_INSERTITEMW, None, Some(LPARAM(&insert as *const _ as isize))).0;
        text.zeroize();
        HTREEITEM(item)
    }
}

/// Puts the controls in the panel's place, or hides them. `top` and `bottom` are the
/// editor's, so the panel lines up with it.
pub(super) fn place(hwnd: HWND, top: i32, bottom: i32) {
    let open = is_open();
    if !open {
        // Locking closes the panel from here, since the lock screen has no hook of its own.
        if with_state(|st| st.open).unwrap_or(false) {
            close();
        }
    }
    let dpi = dpi_of(hwnd);
    let rc = client_rect(hwnd);
    let pad = scale(PAD, dpi);
    let left = rc.right - pad - scale(PANEL_W, dpi);
    let (w, h) = (scale(PANEL_W, dpi), (bottom - top).max(0));
    with_state(|st| {
        let has_rows = !st.dates.is_empty();
        unsafe {
            let _ = MoveWindow(st.tree, left, top, w, h, true);
            let _ = MoveWindow(st.empty, left + scale(8, dpi), top + scale(8, dpi), w - scale(16, dpi), h.min(scale(120, dpi)), true);
            let _ = ShowWindow(st.tree, if open && has_rows { SW_SHOW } else { SW_HIDE });
            let _ = ShowWindow(st.empty, if open && !has_rows { SW_SHOW } else { SW_HIDE });
        }
    });
}

/// Colors the empty message to match the page.
pub(super) fn ctl_color(hdc: HDC, control: HWND) -> Option<LRESULT> {
    if control != with_state(|st| st.empty)? {
        return None;
    }
    unsafe {
        SetTextColor(hdc, crate::theme::muted());
        SetBkColor(hdc, crate::theme::bg());
    }
    Some(LRESULT(H.with(|h| h.bg_brush.get()).0 as isize))
}

/// Repaints with new theme colors.
pub(super) fn apply_theme() {
    refresh();
}

/// Answers the tooltip request for a hovered row: the date a note was put away.
pub(super) fn on_notify(lparam: LPARAM) -> bool {
    let hdr = unsafe { &*(lparam.0 as *const NMHDR) };
    if hdr.code == NM_DBLCLK && hdr.hwndFrom == with_state(|st| st.tree).unwrap_or_default() {
        open_selected();
        return true;
    }
    if hdr.code != TVN_GETINFOTIPW {
        return false;
    }
    let tree = with_state(|st| st.tree).unwrap_or_default();
    if hdr.hwndFrom != tree {
        return false;
    }
    let tip = unsafe { &mut *(lparam.0 as *mut NMTVGETINFOTIPW) };
    let date = with_state(|st| st.dates.get(tip.lParam.0 as usize).copied().flatten()).flatten();
    if let (Some(secs), false) = (date, tip.pszText.is_null()) {
        let text = format!("Put away on {}", date_text(secs));
        let wide: Vec<u16> = text.encode_utf16().collect();
        let n = wide.len().min((tip.cchTextMax.max(1) as usize) - 1);
        unsafe {
            std::ptr::copy_nonoverlapping(wide.as_ptr(), tip.pszText.0, n);
            *tip.pszText.0.add(n) = 0;
        }
    } else if !tip.pszText.is_null() && tip.cchTextMax > 0 {
        unsafe { *tip.pszText.0 = 0 };
    }
    true
}

/// Opens the selected note into a tab. A shelf row does nothing.
fn open_selected() {
    let id = with_state(|st| unsafe {
        let item = SendMessageW(st.tree, TVM_GETNEXTITEM, Some(WPARAM(TVGN_CARET as usize)), None).0;
        if item == 0 {
            return None;
        }
        let mut it = TVITEMW {
            mask: TVIF_PARAM,
            hItem: HTREEITEM(item),
            ..Default::default()
        };
        SendMessageW(st.tree, TVM_GETITEMW, None, Some(LPARAM(&mut it as *mut _ as isize)));
        st.ids.get(it.lParam.0 as usize).cloned().flatten()
    })
    .flatten();
    if let Some(id) = id {
        open_from_library(&id);
    }
}

/// Days since 1970-01-01 for a civil date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The civil date for a day count since 1970-01-01.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// The calendar date of Unix `secs`, as year-month-day, shifted by the offset
/// between local time and UTC right now.
pub(crate) fn date_text(secs: u64) -> String {
    let st_secs = |s: &SYSTEMTIME| {
        days_from_civil(i64::from(s.wYear), i64::from(s.wMonth), i64::from(s.wDay)) * 86_400
            + i64::from(s.wHour) * 3600
            + i64::from(s.wMinute) * 60
            + i64::from(s.wSecond)
    };
    let offset = unsafe { st_secs(&GetLocalTime()) - st_secs(&GetSystemTime()) };
    let (y, m, d) = civil_from_days((secs as i64 + offset).div_euclid(86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

/// Passes shortcuts typed in the tree to the window's own handler, and closes on Esc.
unsafe extern "system" fn tree_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    if msg == WM_KEYDOWN {
        let vk = VIRTUAL_KEY(wparam.0 as u16);
        if vk == VK_RETURN {
            open_selected();
            return LRESULT(0);
        }
        if vk == VK_ESCAPE {
            toggle();
            return LRESULT(0);
        }
        let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        if down(VK_CONTROL) && on_editor_key(vk, true, down(VK_SHIFT)) {
            return LRESULT(0);
        }
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

/// Gives the controls the UI font.
pub(super) fn set_font(font: windows::Win32::Graphics::Gdi::HFONT) {
    for c in controls() {
        unsafe {
            SendMessageW(c, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates_round_trip() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(days_from_civil(2026, 12, 6)), (2026, 12, 6));
        assert_eq!(civil_from_days(days_from_civil(2024, 2, 29)), (2024, 2, 29));
        assert_eq!(days_from_civil(2000, 3, 1) - days_from_civil(2000, 2, 28), 2);
    }
}
