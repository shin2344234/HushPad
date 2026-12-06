//! The library panel (F33): the shelf tree and its notes, docked on the right
//! of the main window. It is a tree view child. Each note shows by name, and
//! resting the pointer on one shows the date it was put away.
//!
//! An empty library shows a message in a static control in place of the tree.

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, SYSTEMTIME, WPARAM};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{
    CreateFontIndirectW, CreatePen, DT_END_ELLIPSIS, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW, GetObjectW, HDC, HFONT, InvalidateRect, LOGFONTW, LineTo, MoveToEx,
    PS_SOLID, SelectObject, SetBkColor, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
use windows::Win32::UI::Controls::{
    HTREEITEM, NMHDR, NMTVDISPINFOW, NMTVGETINFOTIPW, NM_DBLCLK, NM_RCLICK, TVE_EXPAND, TVGN_CARET, TVHITTESTINFO, TVI_LAST,
    TVM_EDITLABELW, TVM_GETITEMRECT, TVM_GETITEMW, TVM_GETNEXTITEM, TVM_HITTEST, TVM_SELECTITEM, TVI_ROOT, TVIF_PARAM, TVIF_STATE,
    TVIF_TEXT, TVINSERTSTRUCTW, TVINSERTSTRUCTW_0, TVIS_BOLD, TVITEMW, TVM_DELETEITEM, TVM_EXPAND, TVM_INSERTITEMW,
    TVM_SETBKCOLOR, TVM_SETTEXTCOLOR, TVN_BEGINDRAGW, TVN_ENDLABELEDITW, TVN_GETINFOTIPW, NMTREEVIEWW, TVGN_DROPHILITE, TVS_EDITLABELS, TVS_HASBUTTONS, NM_CUSTOMDRAW, NMTVCUSTOMDRAW, TVIF_CHILDREN, TVIS_DROPHILITED, TVIS_EXPANDED, SetWindowTheme,
    TVS_INFOTIP, TVS_LINESATROOT, TVS_SHOWSELALWAYS, WC_TREEVIEWW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, GetKeyState, SetFocus, VIRTUAL_KEY, VK_CONTROL, VK_DELETE, ReleaseCapture, SetCapture, VK_ESCAPE, VK_DOWN, VK_F2, VK_LBUTTON, VK_RETURN, VK_SHIFT};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, ES_AUTOHSCROLL, GetCursorPos, GetWindowTextW, SetWindowTextW, MoveWindow, PostMessageW, SendMessageW, ShowWindow, SW_HIDE, SW_SHOW, WINDOW_EX_STYLE, WM_CAPTURECHANGED, WM_KEYDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_SETFONT,
    WS_CHILD, WS_TABSTOP,
};
use windows::core::{PCWSTR, PWSTR, w};
use zeroize::Zeroize;

use super::*;

/// Panel width at 96 DPI.
const PANEL_W: i32 = 280;
const NO_MATCH_TEXT: &str = "Nothing in the library matches.";
/// Search box height at 96 DPI.
const SEARCH_H: i32 = 26;
const EMPTY_TEXT: &str = "The library is empty. To put a note here, right-click its tab and choose Move to library.";

struct State {
    /// The search box above the tree.
    search: HWND,
    tree: HWND,
    empty: HWND,
    open: bool,
    /// Put-away date by tree item `lParam`: None for a shelf, Some(unix seconds) for a note.
    dates: Vec<Option<u64>>,
    /// Note id by tree item `lParam`, None for a shelf.
    ids: Vec<Option<String>>,
    /// Shelf id by tree item `lParam`, None for a note.
    shelf_ids: Vec<Option<String>>,
    /// Tree item handle by tree item `lParam`.
    items: Vec<isize>,
    /// A finished label edit waiting for `finish_rename`.
    pending: Option<(Sel, String)>,
    /// The row cut with Ctrl+X, waiting for Ctrl+V.
    cut: Option<Sel>,
    /// The row being dragged.
    drag: Option<Sel>,
    /// True once the tree has capture for the drag.
    captured: bool,
    /// The row under the pointer, as a tree item handle, or 0.
    hover: isize,
    /// The tree's font in bold, for shelf names.
    bold: HFONT,
}

impl State {
    /// Drops every name and id the panel holds, zeroing the text first.
    fn wipe_names(&mut self) {
        for id in self.ids.iter_mut().chain(self.shelf_ids.iter_mut()).flatten() {
            id.zeroize();
        }
        if let Some((sel, typed)) = &mut self.pending {
            typed.zeroize();
            match sel {
                Sel::Shelf(id) | Sel::Note(id) => id.zeroize(),
            }
        }
        self.dates.clear();
        self.ids.clear();
        self.shelf_ids.clear();
        self.items.clear();
        self.pending = None;
        self.cut = None;
        self.drag = None;
        self.captured = false;
    }
}

/// What a tree row stands for.
#[derive(Clone, Debug, PartialEq)]
enum Sel {
    Shelf(String),
    Note(String),
}

/// Posted to the main window when a label edit ends, so the rows are rebuilt
/// after the tree has finished with the item.
pub(super) const WM_PANEL_RENAME: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 15;

/// Posted to the tree by a drag start, so the tree takes the mouse once it has finished with it.
const EM_SETCUEBANNER: u32 = 0x1501;
const WM_DRAG_CAPTURE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 16;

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
            | WS_TABSTOP
            | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                TVS_LINESATROOT | TVS_HASBUTTONS | TVS_SHOWSELALWAYS | TVS_INFOTIP | TVS_EDITLABELS,
            );
        let search = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("EDIT"),
            None,
            WS_CHILD | WS_TABSTOP | windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(ES_AUTOHSCROLL as u32),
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
        let hint: Vec<u16> = "Search the library".encode_utf16().chain(Some(0)).collect();
        SendMessageW(search, EM_SETCUEBANNER, Some(WPARAM(1)), Some(LPARAM(hint.as_ptr() as isize)));
        let _ = SetWindowSubclass(search, Some(search_proc), 2, 0);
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
                search,
                tree,
                empty,
                open: false,
                dates: Vec::new(),
                ids: Vec::new(),
                shelf_ids: Vec::new(),
                items: Vec::new(),
                pending: None,
                cut: None,
                drag: None,
                captured: false,
                hover: 0,
                bold: HFONT::default(),
            })
        });
        // The double buffer stops a row repaint from flickering.
        SendMessageW(tree, TVM_SETEXTENDEDSTYLE, Some(WPARAM(TVS_EX_DOUBLEBUFFER)), Some(LPARAM(TVS_EX_DOUBLEBUFFER as isize)));
        apply_look();
    }
}

const TVM_SETEXTENDEDSTYLE: u32 = 0x1100 + 44;
const TVS_EX_DOUBLEBUFFER: usize = 4;
const CDDS_PREPAINT: u32 = 1;
const CDDS_ITEMPREPAINT: u32 = 0x0001_0001;
const CDRF_SKIPDEFAULT: isize = 4;
const CDRF_NOTIFYITEMDRAW: isize = 0x20;
const WM_MOUSELEAVE: u32 = 0x02A3;

thread_local! {
    static NOTIFY_RESULT: std::cell::Cell<isize> = const { std::cell::Cell::new(0) };
}

/// The value the window procedure returns for the notification `on_notify` just took.
pub(super) fn notify_result() -> isize {
    NOTIFY_RESULT.with(|r| r.replace(0))
}

/// Gives the tree the dark scroll bars and the window's popup menus the dark look, or
/// the system look under a high-contrast theme.
fn apply_look() {
    let hc = crate::theme::high_contrast();
    let class = if hc { w!("Explorer") } else { w!("DarkMode_Explorer") };
    if let Some(tree) = with_state(|st| st.tree) {
        unsafe {
            let _ = SetWindowTheme(tree, class, PCWSTR::null());
        }
    }
    set_menu_mode(if hc { 0 } else { 2 });
}

/// Sets uxtheme's preferred app mode (0 default, 2 force dark) through its ordinals 135 and
/// 136, which Windows has no named export for.
fn set_menu_mode(mode: i32) {
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    if !uxtheme_ordinals_known(windows_build()) {
        return;
    }
    type SetMode = unsafe extern "system" fn(i32) -> i32;
    type Flush = unsafe extern "system" fn();
    unsafe {
        let Ok(lib) = LoadLibraryW(w!("uxtheme.dll")) else {
            return;
        };
        if let Some(f) = GetProcAddress(lib, windows::core::PCSTR(135 as *const u8)) {
            let f: SetMode = std::mem::transmute(f);
            f(mode);
        }
        if let Some(f) = GetProcAddress(lib, windows::core::PCSTR(136 as *const u8)) {
            let f: Flush = std::mem::transmute(f);
            f();
        }
    }
}

/// The first Windows 10 build (1903) where uxtheme ordinal 135 is SetPreferredAppMode and 136
/// is FlushMenuThemes. Build 1809 has AllowDarkModeForApp at 135, which takes a bool.
const MIN_UXTHEME_BUILD: u32 = 18362;

fn uxtheme_ordinals_known(build: u32) -> bool {
    build >= MIN_UXTHEME_BUILD
}

/// The Windows build number from RtlGetVersion, which is not subject to the manifest lies of
/// GetVersionEx. Returns 0 when it cannot be read, which keeps the ordinal calls off.
fn windows_build() -> u32 {
    use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    #[repr(C)]
    struct OsVersion {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        csd: [u16; 128],
    }
    type RtlGetVersion = unsafe extern "system" fn(*mut OsVersion) -> i32;
    unsafe {
        let Ok(ntdll) = GetModuleHandleW(w!("ntdll.dll")) else {
            return 0;
        };
        let Some(f) = GetProcAddress(ntdll, windows::core::s!("RtlGetVersion")) else {
            return 0;
        };
        let f: RtlGetVersion = std::mem::transmute(f);
        let mut v = OsVersion { size: std::mem::size_of::<OsVersion>() as u32, major: 0, minor: 0, build: 0, platform: 0, csd: [0; 128] };
        if f(&mut v) == 0 { v.build } else { 0 }
    }
}

/// The panel's controls, to give the UI font.
pub(super) fn controls() -> [HWND; 2] {
    with_state(|st| [st.tree, st.empty]).unwrap_or_default()
}

/// The search box, which takes the field font and colors like the find bar.
pub(super) fn search_edit() -> HWND {
    with_state(|st| st.search).unwrap_or_default()
}

/// The text in the search box.
fn query() -> String {
    let edit = search_edit();
    let mut buf = [0u16; 256];
    let n = unsafe { GetWindowTextW(edit, &mut buf) }.max(0) as usize;
    let text = String::from_utf16_lossy(&buf[..n]);
    buf.zeroize();
    text
}

/// The search text changed: shows the rows that match it.
pub(super) fn on_search_changed() {
    refresh();
    layout(main_hwnd());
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
            let _ = SetWindowTextW(st.search, w!(""));
            SendMessageW(st.tree, TVM_DELETEITEM, None, Some(LPARAM(TVI_ROOT.0)));
        }
        st.wipe_names();
    });
}

/// Rebuilds the rows from the vault. A no-op while the panel is closed.
pub(super) fn refresh() {
    let keep = selected().map(|(_, sel)| sel);
    refresh_select(keep);
}

/// Rebuilds the rows and selects `keep` when it is still there.
fn refresh_select(keep: Option<Sel>) {
    if !with_state(|st| st.open).unwrap_or(false) {
        return;
    }
    let query = query();
    let searching = !query.trim().is_empty();
    let Some((shelves, library)) = with_app(|app| {
        let v = app.vault.as_ref()?;
        let (mut shelves, mut library) = (v.shelves().to_vec(), v.library().to_vec());
        if searching {
            let needle: Vec<u16> = query.trim().encode_utf16().collect();
            let (keep_shelves, keep_notes) = crate::search::library_filter(&shelves, &library, &query, |id| {
                // A note with its own password reads as None, so it matches by name only.
                let Ok(Some(mut text)) = v.read_library_note(id) else {
                    return false;
                };
                let mut wide: Vec<u16> = text.encode_utf16().collect();
                let found = !crate::search::find_all(&wide, &needle, 1).is_empty();
                text.zeroize();
                wide.zeroize();
                found
            });
            shelves.retain(|s| keep_shelves.contains(&s.id));
            library.retain(|e| keep_notes.contains(&e.id));
        }
        Some((shelves, library))
    })
    .flatten() else {
        return;
    };
    with_state(|st| {
        unsafe {
            let message = if searching { NO_MATCH_TEXT } else { EMPTY_TEXT };
            let wide: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
            let _ = SetWindowTextW(st.empty, PCWSTR(wide.as_ptr()));
            SendMessageW(st.tree, TVM_DELETEITEM, None, Some(LPARAM(TVI_ROOT.0)));
            st.hover = 0;
            let (bg, fg) = (crate::theme::bg().0 as isize, crate::theme::text().0 as isize);
            SendMessageW(st.tree, TVM_SETBKCOLOR, None, Some(LPARAM(bg)));
            SendMessageW(st.tree, TVM_SETTEXTCOLOR, None, Some(LPARAM(fg)));
            st.dates.clear();
            st.ids.clear();
            st.shelf_ids.clear();
            st.items.clear();
            fill(st, TVI_ROOT, None, &shelves, &library);
            let at = keep.and_then(|k| {
                (0..st.items.len()).find(|&i| match &k {
                    Sel::Shelf(id) => st.shelf_ids[i].as_deref() == Some(id.as_str()),
                    Sel::Note(id) => st.ids[i].as_deref() == Some(id.as_str()),
                })
            });
            if let Some(i) = at {
                SendMessageW(st.tree, TVM_SELECTITEM, Some(WPARAM(TVGN_CARET as usize)), Some(LPARAM(st.items[i])));
            }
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
            let item = insert(st, parent_item, &shelf.name, None, None, Some(shelf.id.clone()));
            if depth_of(shelves, &shelf.id) < 64 {
                fill(st, item, Some(&shelf.id), shelves, library);
            }
            SendMessageW(st.tree, TVM_EXPAND, Some(WPARAM(TVE_EXPAND.0 as usize)), Some(LPARAM(item.0)));
        }
        let mut notes: Vec<&crate::vault::LibraryEntry> =
            library.iter().filter(|e| e.shelf.as_deref() == parent).collect();
        notes.sort_by_key(|e| e.name.to_lowercase());
        for note in notes {
            insert(st, parent_item, &note.name, Some(note.date), Some(note.id.clone()), None);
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

unsafe fn insert(
    st: &mut State,
    parent: HTREEITEM,
    name: &str,
    date: Option<u64>,
    id: Option<String>,
    shelf_id: Option<String>,
) -> HTREEITEM {
    unsafe {
        let mut text: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let index = st.dates.len();
        st.dates.push(date);
        st.ids.push(id);
        let shelf = shelf_id.is_some();
        st.shelf_ids.push(shelf_id);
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
        st.items.push(item);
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
            let bar = scale(SEARCH_H, dpi).min(h);
            let (rows_top, rows_h) = (top + bar, h - bar);
            let _ = MoveWindow(st.search, left, top, w, bar, true);
            let _ = ShowWindow(st.search, if open { SW_SHOW } else { SW_HIDE });
            let _ = MoveWindow(st.tree, left, rows_top, w, rows_h, true);
            let _ = MoveWindow(st.empty, left + scale(8, dpi), rows_top + scale(8, dpi), w - scale(16, dpi), rows_h.min(scale(120, dpi)), true);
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
    apply_look();
    refresh();
}

/// Answers the tooltip request for a hovered row: the date a note was put away.
pub(super) fn on_notify(lparam: LPARAM) -> bool {
    let hdr = unsafe { &*(lparam.0 as *const NMHDR) };
    let from_tree = hdr.hwndFrom == with_state(|st| st.tree).unwrap_or_default();
    NOTIFY_RESULT.with(|r| r.set(0));
    if hdr.code == NM_CUSTOMDRAW && from_tree {
        let cd = unsafe { &*(lparam.0 as *const NMTVCUSTOMDRAW) };
        let result = match cd.nmcd.dwDrawStage.0 {
            CDDS_PREPAINT => CDRF_NOTIFYITEMDRAW,
            CDDS_ITEMPREPAINT => {
                unsafe { draw_row(cd) };
                CDRF_SKIPDEFAULT
            }
            _ => 0,
        };
        NOTIFY_RESULT.with(|r| r.set(result));
        return true;
    }
    if hdr.code == NM_DBLCLK && from_tree {
        open_selected();
        return true;
    }
    if hdr.code == NM_RCLICK && from_tree {
        context_menu();
        return true;
    }
    if hdr.code == TVN_BEGINDRAGW && from_tree {
        let nm = unsafe { &*(lparam.0 as *const NMTREEVIEWW) };
        if let Some(sel) = sel_of_item(nm.itemNew.hItem) {
            with_state(|st| unsafe {
                st.drag = Some(sel);
                SendMessageW(st.tree, TVM_SELECTITEM, Some(WPARAM(TVGN_CARET as usize)), Some(LPARAM(nm.itemNew.hItem.0)));
                // The tree lets go of the mouse after this notification, so take it afterwards.
                let _ = PostMessageW(Some(st.tree), WM_DRAG_CAPTURE, WPARAM(0), LPARAM(0));
            });
        }
        return true;
    }
    if hdr.code == TVN_ENDLABELEDITW && from_tree {
        let info = unsafe { &*(lparam.0 as *const NMTVDISPINFOW) };
        if !info.item.pszText.is_null() {
            let text = unsafe { info.item.pszText.to_string() }.unwrap_or_default();
            let sel = sel_of_item(info.item.hItem);
            with_state(|st| st.pending = sel.map(|s| (s, text)));
            unsafe {
                let _ = PostMessageW(Some(main_hwnd()), WM_PANEL_RENAME, WPARAM(0), LPARAM(0));
            }
        }
        // The rows are rebuilt from the vault, so the tree keeps its own text.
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

/// Paints one row the way the tab strip paints a tab: a rounded fill for the selected row
/// and for the hovered one, the name in the UI font, and a chevron for a shelf.
unsafe fn draw_row(cd: &NMTVCUSTOMDRAW) {
    let Some((tree, hover, bold, caret)) = with_state(|st| unsafe {
        let caret = SendMessageW(st.tree, TVM_GETNEXTITEM, Some(WPARAM(TVGN_CARET as usize)), None).0;
        (st.tree, st.hover, st.bold, caret)
    }) else {
        return;
    };
    let hdc = cd.nmcd.hdc;
    let item = cd.nmcd.dwItemSpec as isize;
    let dpi = dpi_of(main_hwnd());
    unsafe {
        let mut slot = [item, 0];
        SendMessageW(tree, TVM_GETITEMRECT, Some(WPARAM(1)), Some(LPARAM(slot.as_mut_ptr() as isize)));
        let text_rc: RECT = std::mem::transmute(slot);
        let mut client = RECT::default();
        let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(tree, &mut client);
        let mut buf = [0u16; 260];
        let mut it = TVITEMW {
            mask: TVIF_TEXT | TVIF_STATE | TVIF_CHILDREN,
            hItem: HTREEITEM(item),
            stateMask: windows::Win32::UI::Controls::TREE_VIEW_ITEM_STATE_FLAGS(TVIS_BOLD.0 | TVIS_EXPANDED.0 | TVIS_DROPHILITED.0),
            pszText: PWSTR(buf.as_mut_ptr()),
            cchTextMax: buf.len() as i32,
            ..Default::default()
        };
        SendMessageW(tree, TVM_GETITEMW, None, Some(LPARAM(&mut it as *mut _ as isize)));
        let row = RECT {
            left: client.left + scale(4, dpi),
            right: client.right - scale(4, dpi),
            top: text_rc.top,
            bottom: text_rc.bottom,
        };
        let drop = it.state.0 & TVIS_DROPHILITED.0 != 0;
        let selected = caret == item;
        let color = if drop {
            crate::tabs::fill_round(hdc, row, crate::theme::accent(), scale(crate::tabs::RADIUS, dpi));
            crate::theme::on_accent(false)
        } else if selected {
            crate::tabs::fill_round(hdc, row, crate::theme::selected_bg(), scale(crate::tabs::RADIUS, dpi));
            crate::theme::text()
        } else if hover == item {
            crate::tabs::fill_round(hdc, row, crate::theme::tab_hover(), scale(crate::tabs::RADIUS, dpi));
            crate::theme::text()
        } else {
            crate::theme::muted()
        };
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, color);
        let is_bold = it.state.0 & TVIS_BOLD.0 != 0 && !bold.is_invalid();
        let old = if is_bold { Some(SelectObject(hdc, bold.into())) } else { None };
        let n = buf.iter().position(|&c| c == 0).unwrap_or(0);
        let mut label = RECT { left: text_rc.left, right: row.right - scale(6, dpi), top: row.top, bottom: row.bottom };
        if n > 0 {
            DrawTextW(hdc, &mut buf[..n], &mut label, DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS);
        }
        if let Some(old) = old {
            SelectObject(hdc, old);
        }
        buf.zeroize();
        if it.cChildren.0 > 0 {
            let pen = CreatePen(PS_SOLID, scale(1, dpi).max(1), color);
            let old_pen = SelectObject(hdc, pen.into());
            let (cx, cy, a) = (text_rc.left - scale(11, dpi), (row.top + row.bottom) / 2, scale(3, dpi));
            let expanded = it.state.0 & TVIS_EXPANDED.0 != 0;
            let pts = if expanded { [(cx - a, cy - a / 2), (cx, cy + a / 2 + 1), (cx + a, cy - a / 2)] } else { [(cx - a / 2, cy - a), (cx + a / 2 + 1, cy), (cx - a / 2, cy + a)] };
            let _ = MoveToEx(hdc, pts[0].0, pts[0].1, None);
            let _ = LineTo(hdc, pts[1].0, pts[1].1);
            let _ = LineTo(hdc, pts[2].0, pts[2].1);
            SelectObject(hdc, old_pen);
            let _ = DeleteObject(pen.into());
        }
    }
}

/// The row for tree item `item`, as a shelf or a note.
fn sel_of_item(item: HTREEITEM) -> Option<Sel> {
    with_state(|st| unsafe {
        let mut it = TVITEMW {
            mask: TVIF_PARAM,
            hItem: item,
            ..Default::default()
        };
        SendMessageW(st.tree, TVM_GETITEMW, None, Some(LPARAM(&mut it as *mut _ as isize)));
        let at = it.lParam.0 as usize;
        match (st.shelf_ids.get(at)?, st.ids.get(at)?) {
            (Some(id), _) => Some(Sel::Shelf(id.clone())),
            (None, Some(id)) => Some(Sel::Note(id.clone())),
            _ => None,
        }
    })
    .flatten()
}

/// The selected row and its tree item.
fn selected() -> Option<(HTREEITEM, Sel)> {
    let item = with_state(|st| unsafe {
        SendMessageW(st.tree, TVM_GETNEXTITEM, Some(WPARAM(TVGN_CARET as usize)), None).0
    })?;
    if item == 0 {
        return None;
    }
    let item = HTREEITEM(item);
    sel_of_item(item).map(|sel| (item, sel))
}

fn message(text: &str, flags: windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE) -> windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_RESULT {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    unsafe { capture_box(Some(main_hwnd()), PCWSTR(wide.as_ptr()), w!("Hushpad"), flags) }
}

fn save_failed(reason: &str, what: &str) {
    message(&format!("The library couldn't be saved: {reason}. Nothing was {what}."), MB_OK | MB_ICONWARNING);
}

/// F2: opens the selected row's name for typing.
pub(super) fn begin_rename() {
    let Some((item, _)) = selected() else {
        return;
    };
    if let Some(tree) = with_state(|st| st.tree) {
        unsafe {
            let _ = SetFocus(Some(tree));
            SendMessageW(tree, TVM_EDITLABELW, None, Some(LPARAM(item.0)));
        }
    }
}

/// Applies the name typed in a label edit. An empty or unchanged name keeps the old one.
pub(super) fn finish_rename() {
    let Some((sel, typed)) = with_state(|st| st.pending.take()).flatten() else {
        return;
    };
    let name: String = typed.trim().chars().take(120).collect();
    let mut failure = None;
    if !name.is_empty() {
        let outcome = with_app(|app| {
            let vault = app.vault.as_mut()?;
            Some(match &sel {
                Sel::Shelf(id) => vault.rename_shelf(id, &name).map_err(|e| e.to_string()),
                Sel::Note(id) => {
                    let shelf = vault.library().iter().find(|e| &e.id == id).map(|e| e.shelf.clone());
                    let others: Vec<_> = vault.library().iter().filter(|e| &e.id != id).cloned().collect();
                    if shelf.is_some_and(|s| super::library_dialog::name_taken(&others, s.as_deref(), &name)) {
                        Err("\u{1}".to_string())
                    } else {
                        vault.rename_library_note(id, &name).map_err(|e| e.to_string())
                    }
                }
            })
        })
        .flatten();
        if let Some(Err(reason)) = outcome {
            failure = Some(reason);
        }
    }
    refresh_select(Some(sel));
    match failure.as_deref() {
        Some("\u{1}") => {
            message("That name is already used on this shelf. Pick another.", MB_OK | MB_ICONWARNING);
        }
        Some(reason) => save_failed(reason, "renamed"),
        None => {}
    }
}

/// Del: deletes the selected row. A note asks first. A shelf asks with a count when it holds anything.
pub(super) fn delete_selected() {
    let Some((_, sel)) = selected() else {
        return;
    };
    let info = with_app(|app| {
        let v = app.vault.as_ref()?;
        Some(match &sel {
            Sel::Note(id) => (v.library().iter().find(|e| &e.id == id)?.name.clone(), 0, 0),
            Sel::Shelf(id) => {
                let (shelves, notes) = v.shelf_counts(id);
                (v.shelves().iter().find(|s| &s.id == id)?.name.clone(), shelves, notes)
            }
        })
    })
    .flatten();
    let Some((name, shelves, notes)) = info else {
        return;
    };
    let question = match &sel {
        Sel::Note(_) => Some(format!("Delete \"{name}\"? This can't be undone.")),
        Sel::Shelf(_) if shelves + notes == 0 => None,
        Sel::Shelf(_) => Some(format!("Delete {name} and its {}? This can't be undone.", holds(shelves, notes))),
    };
    if let Some(q) = question
        && message(&q, MB_YESNO | MB_ICONWARNING | windows::Win32::UI::WindowsAndMessaging::MB_DEFBUTTON2) != IDYES
    {
        return;
    }
    let outcome = with_app(|app| {
        let vault = app.vault.as_mut()?;
        Some(match &sel {
            Sel::Note(id) => vault.delete_library_note(id),
            Sel::Shelf(id) => vault.delete_shelf(id),
        })
    })
    .flatten();
    if let Some(Err(e)) = outcome {
        save_failed(&e.to_string(), "deleted");
    }
    refresh_select(None);
    layout(main_hwnd());
}

/// "12 notes", "1 note and 2 shelves", for the delete question.
fn holds(shelves: usize, notes: usize) -> String {
    let plural = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    match (notes, shelves) {
        (n, 0) => plural(n, "note", "notes"),
        (0, s) => plural(s, "shelf", "shelves"),
        (n, s) => format!("{} and {}", plural(n, "note", "notes"), plural(s, "shelf", "shelves")),
    }
}

/// The tree row under the client point (x, y), or 0.
fn row_at(x: i32, y: i32) -> isize {
    with_state(|st| unsafe {
        let mut hit = TVHITTESTINFO {
            pt: POINT { x, y },
            ..Default::default()
        };
        SendMessageW(st.tree, TVM_HITTEST, None, Some(LPARAM(&mut hit as *mut _ as isize)));
        hit.hItem.0
    })
    .unwrap_or(0)
}

/// Ends a drag. A drop on a row goes to that shelf, or the shelf of that note; a drop
/// on empty space goes to the top. `at` is None when the drag was cancelled.
fn end_drag(at: Option<(i32, i32)>) {
    let Some(sel) = with_state(|st| unsafe {
        SendMessageW(st.tree, TVM_SELECTITEM, Some(WPARAM(TVGN_DROPHILITE as usize)), Some(LPARAM(0)));
        st.captured = false;
        st.drag.take()
    })
    .flatten() else {
        return;
    };
    unsafe {
        let _ = ReleaseCapture();
    }
    if let Some((x, y)) = at {
        let item = row_at(x, y);
        let target = if item == 0 { Some(None) } else { drop_shelf(sel_of_item(HTREEITEM(item))) };
        if let Some(target) = target {
            move_into(sel, target);
        }
    }
}

/// The shelf a row stands for as a drop target: a shelf is itself, a note is its shelf.
fn drop_shelf(row: Option<Sel>) -> Option<Option<String>> {
    match row? {
        Sel::Shelf(id) => Some(Some(id)),
        Sel::Note(id) => with_app(|app| app.vault.as_ref()?.library().iter().find(|e| e.id == id).map(|e| e.shelf.clone())).flatten(),
    }
}

/// Ctrl+X: marks the selected row to move.
fn cut_selected() {
    let sel = selected().map(|(_, sel)| sel);
    with_state(|st| st.cut = sel);
}

/// Ctrl+V: moves the cut row onto the selected shelf (or the selected note's shelf, or the top).
fn paste_cut() {
    let Some(sel) = with_state(|st| st.cut.clone()).flatten() else {
        return;
    };
    let target = match selected() {
        Some((_, row)) => match drop_shelf(Some(row)) {
            Some(t) => t,
            None => return,
        },
        None => None,
    };
    if move_into(sel, target) {
        with_state(|st| st.cut = None);
    }
}

/// Moves a note or shelf onto `target` (None for the top). Returns true when the
/// library was changed. A name already on that shelf asks to rename: Yes moves it
/// under a free name and opens the name for typing.
fn move_into(sel: Sel, target: Option<String>) -> bool {
    enum Verdict {
        Gone,
        Loop,
        Same,
        Free,
        Taken(String, String),
    }
    let verdict = with_app(|app| {
        let v = app.vault.as_ref()?;
        let to_name = |t: &Option<String>| match t {
            Some(id) => v.shelves().iter().find(|s| &s.id == id).map(|s| s.name.clone()).unwrap_or_default(),
            None => "The library".to_string(),
        };
        Some(match &sel {
            Sel::Note(id) => {
                let Some(note) = v.library().iter().find(|e| &e.id == id) else {
                    return Some(Verdict::Gone);
                };
                if note.shelf == target {
                    return Some(Verdict::Same);
                }
                let others: Vec<_> = v.library().iter().filter(|e| &e.id != id).cloned().collect();
                if super::library_dialog::name_taken(&others, target.as_deref(), &note.name) {
                    let free = free_name(&note.name, |n| super::library_dialog::name_taken(&others, target.as_deref(), n));
                    Verdict::Taken(to_name(&target), free)
                } else {
                    Verdict::Free
                }
            }
            Sel::Shelf(id) => {
                let Some(shelf) = v.shelves().iter().find(|s| &s.id == id) else {
                    return Some(Verdict::Gone);
                };
                if target.as_ref().is_some_and(|t| v.shelf_subtree(id).contains(t)) {
                    return Some(Verdict::Loop);
                }
                if shelf.parent == target {
                    return Some(Verdict::Same);
                }
                let taken = |n: &str| {
                    v.shelves().iter().any(|s| &s.id != id && s.parent == target && s.name.trim().to_lowercase() == n.trim().to_lowercase())
                };
                if taken(&shelf.name) {
                    Verdict::Taken(to_name(&target), free_name(&shelf.name, taken))
                } else {
                    Verdict::Free
                }
            }
        })
    })
    .flatten();
    let (new_name, rename) = match verdict {
        None | Some(Verdict::Gone) | Some(Verdict::Same) => return false,
        Some(Verdict::Loop) => {
            message("A shelf can't be moved into itself or one of its own shelves.", MB_OK | MB_ICONWARNING);
            return false;
        }
        Some(Verdict::Free) => (None, false),
        Some(Verdict::Taken(shelf, free)) => {
            let what = if matches!(sel, Sel::Note(_)) { "a note" } else { "a shelf" };
            let ask = format!("{shelf} already holds {what} with that name. Move it and rename it?");
            if message(&ask, MB_YESNO | MB_ICONQUESTION) != IDYES {
                return false;
            }
            (Some(free), true)
        }
    };
    let outcome = with_app(|app| {
        let vault = app.vault.as_mut()?;
        Some(match &sel {
            Sel::Note(id) => vault.move_library_note(id, target.as_deref(), new_name.as_deref()),
            Sel::Shelf(id) => vault.move_shelf(id, target.as_deref(), new_name.as_deref()),
        })
    })
    .flatten();
    match outcome {
        Some(Ok(())) => {
            refresh_select(Some(sel));
            layout(main_hwnd());
            if rename {
                begin_rename();
            }
            true
        }
        Some(Err(e)) => {
            save_failed(&e.to_string(), "moved");
            false
        }
        None => false,
    }
}

/// `name` with " (2)", " (3)" and so on added until `taken` says no.
fn free_name(name: &str, taken: impl Fn(&str) -> bool) -> String {
    (2..)
        .map(|n| format!("{name} ({n})"))
        .find(|candidate| !taken(candidate))
        .unwrap_or_else(|| name.to_string())
}

/// Ctrl+Shift+N: adds a shelf named "New shelf" inside the selected shelf (or the
/// selected note's shelf, or the top) and opens its name for typing.
pub(super) fn new_shelf() {
    if !is_open() {
        return;
    }
    let parent = with_app(|app| {
        let v = app.vault.as_ref()?;
        match selected()?.1 {
            Sel::Shelf(id) => Some(id),
            Sel::Note(id) => v.library().iter().find(|e| e.id == id)?.shelf.clone(),
        }
    })
    .flatten();
    let made = with_app(|app| app.vault.as_mut().map(|v| v.add_shelf("New shelf", parent.as_deref()))).flatten();
    match made {
        Some(Ok(id)) => {
            refresh_select(Some(Sel::Shelf(id)));
            layout(main_hwnd());
            begin_rename();
        }
        Some(Err(e)) => save_failed(&e.to_string(), "added"),
        None => {}
    }
}

const CMD_RENAME: usize = 1;
const CMD_DELETE: usize = 2;
const CMD_NEW_SHELF: usize = 3;

/// The right-click menu: selects the row under the pointer, then offers the three commands.
fn context_menu() {
    let Some(tree) = with_state(|st| st.tree) else {
        return;
    };
    let cmd = unsafe {
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let mut local = pt;
        let _ = windows::Win32::Graphics::Gdi::ScreenToClient(tree, &mut local);
        let mut hit = TVHITTESTINFO {
            pt: local,
            ..Default::default()
        };
        SendMessageW(tree, TVM_HITTEST, None, Some(LPARAM(&mut hit as *mut _ as isize)));
        if hit.hItem.0 != 0 {
            SendMessageW(tree, TVM_SELECTITEM, Some(WPARAM(TVGN_CARET as usize)), Some(LPARAM(hit.hItem.0)));
            let _ = SetFocus(Some(tree));
        }
        let has = selected().is_some() && hit.hItem.0 != 0;
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let item = |id: usize, text: PCWSTR, enabled: bool| {
            let flags = if enabled { MF_STRING } else { MF_STRING | MF_GRAYED };
            let _ = AppendMenuW(menu, flags, id, text);
        };
        item(CMD_RENAME, w!("Rename\tF2"), has);
        item(CMD_DELETE, w!("Delete\tDel"), has);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        item(CMD_NEW_SHELF, w!("New shelf\tCtrl+Shift+N"), true);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, None, main_hwnd(), None);
        let _ = DestroyMenu(menu);
        cmd.0 as usize
    };
    match cmd {
        CMD_RENAME => begin_rename(),
        CMD_DELETE => delete_selected(),
        CMD_NEW_SHELF => new_shelf(),
        _ => {}
    }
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
    if msg == WM_DRAG_CAPTURE {
        let held = unsafe { GetKeyState(VK_LBUTTON.0 as i32) } < 0;
        with_state(|st| unsafe {
            if st.drag.is_some() && held {
                SetCapture(st.tree);
                st.captured = true;
            } else {
                st.drag = None;
            }
        });
        return LRESULT(0);
    }
    if with_state(|st| st.drag.is_some()).unwrap_or(false) {
        let at = ((lparam.0 & 0xFFFF) as i16 as i32, ((lparam.0 >> 16) & 0xFFFF) as i16 as i32);
        match msg {
            WM_MOUSEMOVE => {
                let item = row_at(at.0, at.1);
                with_state(|st| unsafe {
                    SendMessageW(st.tree, TVM_SELECTITEM, Some(WPARAM(TVGN_DROPHILITE as usize)), Some(LPARAM(item)));
                });
                return LRESULT(0);
            }
            WM_LBUTTONUP => {
                end_drag(Some(at));
                return LRESULT(0);
            }
            WM_CAPTURECHANGED if with_state(|st| st.captured).unwrap_or(false) => end_drag(None),
            WM_KEYDOWN if wparam.0 as u16 == VK_ESCAPE.0 => {
                end_drag(None);
                return LRESULT(0);
            }
            _ => {}
        }
    }
    if msg == WM_MOUSEMOVE || msg == WM_MOUSELEAVE {
        let at = ((lparam.0 & 0xFFFF) as i16 as i32, ((lparam.0 >> 16) & 0xFFFF) as i16 as i32);
        let item = if msg == WM_MOUSELEAVE { 0 } else { row_at(at.0, at.1) };
        if with_state(|st| std::mem::replace(&mut st.hover, item) != item).unwrap_or(false) {
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, true);
            }
        }
        if msg == WM_MOUSEMOVE {
            let mut track = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
            unsafe {
                let _ = TrackMouseEvent(&mut track);
            }
        }
    }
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
        if vk == VK_F2 {
            begin_rename();
            return LRESULT(0);
        }
        if vk == VK_DELETE {
            delete_selected();
            return LRESULT(0);
        }
        let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        if down(VK_CONTROL) && !down(VK_SHIFT) && vk == VIRTUAL_KEY(b'X' as u16) {
            cut_selected();
            return LRESULT(0);
        }
        if down(VK_CONTROL) && !down(VK_SHIFT) && vk == VIRTUAL_KEY(b'V' as u16) {
            paste_cut();
            return LRESULT(0);
        }
        if down(VK_CONTROL) && on_editor_key(vk, true, down(VK_SHIFT)) {
            return LRESULT(0);
        }
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

/// Esc clears the search, or closes the panel when it is already empty. Down and Enter
/// go to the rows.
unsafe extern "system" fn search_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    if msg == WM_KEYDOWN {
        let vk = VIRTUAL_KEY(wparam.0 as u16);
        if vk == VK_ESCAPE {
            if query().is_empty() {
                toggle();
            } else {
                unsafe {
                    let _ = SetWindowTextW(hwnd, w!(""));
                }
            }
            return LRESULT(0);
        }
        if vk == VK_DOWN || vk == VK_RETURN {
            if let Some(tree) = with_state(|st| st.tree) {
                unsafe {
                    let _ = SetFocus(Some(tree));
                }
            }
            return LRESULT(0);
        }
        // The window's shortcuts (Ctrl+L to lock, Ctrl+O to close the panel) work from the
        // box too. Select all, copy, cut, paste, undo and redo stay with the box.
        let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        let own = [b'A', b'C', b'V', b'X', b'Y', b'Z'].iter().any(|c| vk == VIRTUAL_KEY(u16::from(*c)));
        if down(VK_CONTROL) && !own && on_editor_key(vk, true, down(VK_SHIFT)) {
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
    unsafe {
        let mut face = LOGFONTW::default();
        if GetObjectW(font.into(), size_of::<LOGFONTW>() as i32, Some(&mut face as *mut _ as *mut _)) == 0 {
            return;
        }
        face.lfWeight = 700;
        let bold = CreateFontIndirectW(&face);
        if let Some(old) = with_state(|st| std::mem::replace(&mut st.bold, bold)) {
            if !old.is_invalid() {
                let _ = DeleteObject(old.into());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uxtheme_ordinals_need_build_1903() {
        assert!(!uxtheme_ordinals_known(0));
        assert!(!uxtheme_ordinals_known(17763));
        assert!(uxtheme_ordinals_known(18362));
        assert!(uxtheme_ordinals_known(26200));
    }

    #[test]
    fn this_windows_build_is_readable() {
        assert!(windows_build() >= 10240);
    }

    #[test]
    fn civil_dates_round_trip() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(days_from_civil(2026, 12, 6)), (2026, 12, 6));
        assert_eq!(civil_from_days(days_from_civil(2024, 2, 29)), (2024, 2, 29));
        assert_eq!(days_from_civil(2000, 3, 1) - days_from_civil(2000, 2, 28), 2);
    }

    #[test]
    fn locking_wipes_every_name_and_pending_action() {
        let mut st = State {
            search: HWND::default(),
            tree: HWND::default(),
            empty: HWND::default(),
            open: true,
            dates: vec![None, Some(5)],
            ids: vec![None, Some("note-1".into())],
            shelf_ids: vec![Some("shelf-1".into()), None],
            items: vec![1, 2],
            pending: Some((Sel::Note("note-1".into()), "New name".into())),
            cut: Some(Sel::Shelf("shelf-1".into())),
            drag: Some(Sel::Note("note-1".into())),
            captured: true,
            hover: 0,
            bold: HFONT::default(),
        };
        st.wipe_names();
        assert!(st.dates.is_empty() && st.ids.is_empty() && st.shelf_ids.is_empty() && st.items.is_empty());
        assert!(st.pending.is_none() && st.cut.is_none() && st.drag.is_none() && !st.captured);
    }
}
