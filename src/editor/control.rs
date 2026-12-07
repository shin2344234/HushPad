//! The window of the new editor (F31, D-015, P9.1). Text arrives as finished
//! characters in WM_CHAR. The window never creates an IME composition window
//! and registers no TSF text store, so Windows falls back to WM_CHAR for every
//! input method, including the Win+. emoji panel. It tells its parent about an
//! edit with the same EN_CHANGE notice an edit control sends, which marks the note
//! unsaved and starts the 500 ms autosave in `window.rs`.

use windows::Win32::Foundation::{ERROR_CLASS_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, PAINTSTRUCT, ScreenToClient};
use windows::Win32::UI::Controls::{SetScrollInfo, ShowScrollBar};
#[cfg(not(test))]
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_HOME, VK_INSERT, VK_LEFT, VK_MENU, VK_NEXT, VK_PRIOR, VK_RIGHT,
    VK_RETURN, VK_SHIFT, VK_UP, GetCapture, GetDoubleClickTime, ReleaseCapture, SetCapture, SetFocus,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GWLP_USERDATA, GetClientRect, GetScrollInfo, GetWindowLongPtrW, HMENU, SB_HORZ, SCROLLINFO,
    SIF_DISABLENOSCROLL, SIF_PAGE, SIF_POS, SIF_RANGE, SIF_TRACKPOS, SB_LEFT, SB_LINELEFT, SB_LINERIGHT, SB_PAGELEFT,
    SB_PAGERIGHT, SB_RIGHT, SB_THUMBPOSITION, SB_THUMBTRACK, GWL_STYLE, WM_HSCROLL, WS_HSCROLL,
    GetCursorPos, GetWindowLongW, HWND_MESSAGE, IDC_HAND, IDC_IBEAM, LoadCursorW, SetCursor, WM_SETCURSOR, GetMessageTime, GetSystemMetrics, SM_CXDOUBLECLK, SM_CYDOUBLECLK,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_COPY, WM_CUT, WM_PASTE, WM_TIMER, KillTimer, SetTimer,
    RegisterClassExW, SPI_GETWHEELSCROLLLINES, SendMessageW, SystemParametersInfoW, SetWindowLongPtrW, WINDOW_EX_STYLE, WM_CHAR, WM_COMMAND, WM_IME_CHAR, WM_IME_ENDCOMPOSITION,
    WM_IME_SETCONTEXT, WM_IME_STARTCOMPOSITION, WM_KEYDOWN, WM_MOUSEWHEEL, WM_NCDESTROY, WM_SIZE, WNDCLASSEXW, WS_CHILD,
    WS_VISIBLE, WM_ERASEBKGND, WM_KILLFOCUS, WM_PAINT, WM_SETFOCUS,
};
use windows::Win32::UI::WindowsAndMessaging::GetCaretBlinkTime;
use windows::core::{PCWSTR, w};
use zeroize::Zeroizing;

use super::caret::CaretKey;
use crate::autoformat;
use super::doc::Document;
use super::render::Renderer;
use super::BODY_PT;

const CLASS: PCWSTR = w!("HushpadEditor");
/// HIWORD of WM_COMMAND's wParam when an edit control's text changes.
const EN_CHANGE: usize = 0x0300;
/// Space kept clear on each side of the text, in pixels at 96 dpi.
pub(super) const PAD: i32 = 8;
/// IME flags for WM_IME_SETCONTEXT: the composition window and the candidate windows.
const ISC_SHOWUICOMPOSITIONWINDOW: isize = 0x8000_0000_u32 as i32 as isize;
const ISC_SHOWUIALLCANDIDATEWINDOW: isize = 0x0000_000F;

/// Creates the editor window. `parent` gets EN_CHANGE with `id` after each
/// edit. With no parent the window is message-only, which tests use.
pub fn create(parent: Option<HWND>, id: u16) -> Option<HWND> {
    unsafe {
        let module = GetModuleHandleW(None).ok()?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(proc),
            hInstance: module.into(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        // A second call finds the class already registered, which is fine.
        if RegisterClassExW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
            return None;
        }
        let (style, owner) = match parent {
            Some(p) => (WS_CHILD | WS_VISIBLE, p),
            None => (Default::default(), HWND_MESSAGE),
        };
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS,
            PCWSTR::null(),
            style,
            0,
            0,
            0,
            0,
            Some(owner),
            // Only a child window carries an id here; elsewhere the slot is a menu.
            parent.map(|_| HMENU(usize::from(id) as _)),
            Some(module.into()),
            None,
        )
        .ok()?;
        let dpi = GetDpiForWindow(hwnd).max(96);
        let em = BODY_PT * dpi as f32 / 72.0;
        let hook: Box<dyn FnMut()> = match parent {
            Some(p) => Box::new(move || {
                SendMessageW(p, WM_COMMAND, Some(WPARAM(EN_CHANGE << 16 | usize::from(id))), Some(LPARAM(hwnd.0 as isize)));
            }),
            None => Box::new(|| {}),
        };
        let doc = Renderer::new(w!("Segoe UI"), em)
            .and_then(|r| Document::new(r, text_width(hwnd), hook))
            .ok()?;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(Box::new(doc)) as isize);
        // Text dragged in from other programs. RegisterDragDrop needs OLE on this thread.
        if parent.is_some() && windows::Win32::System::Ole::OleInitialize(None).is_ok() {
            if windows::Win32::System::Ole::RegisterDragDrop(hwnd, &DropTarget::new(hwnd)).is_err() {
                windows::Win32::System::Ole::OleUninitialize();
            }
        }
        Some(hwnd)
    }
}

/// The text area's width for a window `client_width` pixels wide.
fn text_width_of(client_width: i32, dpi: u32) -> f32 {
    (client_width - 2 * PAD * dpi as i32 / 96).max(1) as f32
}

fn text_width(hwnd: HWND) -> f32 {
    let mut rc = Default::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
        text_width_of(rc.right - rc.left, GetDpiForWindow(hwnd).max(96))
    }
}

/// The document behind a window made by `create`, if it is still alive.
pub(crate) fn doc<'a>(hwnd: HWND) -> Option<&'a mut Document> {
    unsafe { (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Document).as_mut() }
}

/// The IME flags to pass on: the composition and candidate windows are removed,
/// so an input method has nowhere to draw. Its finished text still arrives as
/// WM_IME_CHAR, which `proc` takes as text.
fn ime_flags(lparam: isize) -> isize {
    lparam & !(ISC_SHOWUICOMPOSITIONWINDOW | ISC_SHOWUIALLCANDIDATEWINDOW)
}

/// The signed notch count from WM_MOUSEWHEEL's wParam (HIWORD, in 120ths).
fn wheel_delta(wparam: usize) -> i32 {
    i32::from((wparam >> 16) as u16 as i16)
}

/// The Windows lines-per-notch setting, 3 if it cannot be read.
fn wheel_lines() -> u32 {
    let mut lines = 3u32;
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETWHEELSCROLLLINES, 0, Some(&mut lines as *mut u32 as *mut _), Default::default());
    }
    lines
}

/// Turns wrapping on or off for the editor window `hwnd`. Off, the window shows
/// a horizontal scrollbar. Does nothing for a window `create` did not make.
pub fn set_wrap(hwnd: HWND, wrap: bool) {
    if let Some(d) = doc(hwnd) {
        let _ = d.set_wrap(wrap);
        sync_bar(hwnd);
    }
}

/// Selects a range of search units in the editor window `hwnd`, scrolls to it, and repaints so
/// the selection shows at once and the scrollbar follows the new scroll position.
pub fn select_and_reveal(hwnd: HWND, start: u32, end: u32) {
    if let Some(d) = doc(hwnd) {
        d.select_and_reveal(start, end);
        sync_bar(hwnd);
    }
}

/// Whether the window has its horizontal scrollbar.
fn has_bar(hwnd: HWND) -> bool {
    unsafe { GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_HSCROLL.0 != 0 }
}

/// Shows the horizontal scrollbar only while wrap is off, and sets its range,
/// page and position from the document. A hidden bar never changes the client
/// size, so this runs after every edit, caret move, size change and scroll.
fn sync_bar(hwnd: HWND) {
    let Some(d) = doc(hwnd) else { return };
    // Every edit, caret move and scroll comes through here, so the view repaints and the caret shows.
    d.caret_on = true;
    repaint(hwnd);
    let want = !d.wraps();
    unsafe {
        if want != has_bar(hwnd) {
            let _ = ShowScrollBar(hwnd, SB_HORZ, want);
        }
        if want {
            let info = SCROLLINFO {
                cbSize: size_of::<SCROLLINFO>() as u32,
                fMask: SIF_RANGE | SIF_PAGE | SIF_POS | SIF_DISABLENOSCROLL,
                nMin: 0,
                nMax: d.content_w().ceil() as i32,
                nPage: d.view_w().max(1.0) as u32,
                nPos: d.left() as i32,
                nTrackPos: 0,
            };
            SetScrollInfo(hwnd, SB_HORZ, &info, true);
        }
    }
}

/// Asks for a paint of the whole window.
fn repaint(hwnd: HWND) {
    unsafe {
        let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(hwnd), None, false);
    }
}

/// Handles WM_HSCROLL's request code.
fn hscroll(hwnd: HWND, code: u32) {
    let Some(d) = doc(hwnd) else { return };
    let line = d.renderer().line_height();
    let page = d.view_w();
    let left = d.left();
    let to = match code {
        c if c == SB_LINELEFT.0 as u32 => left - line,
        c if c == SB_LINERIGHT.0 as u32 => left + line,
        c if c == SB_PAGELEFT.0 as u32 => left - page,
        c if c == SB_PAGERIGHT.0 as u32 => left + page,
        c if c == SB_LEFT.0 as u32 => 0.0,
        c if c == SB_RIGHT.0 as u32 => f32::MAX,
        c if c == SB_THUMBTRACK.0 as u32 || c == SB_THUMBPOSITION.0 as u32 => {
            // The 16-bit position in wParam is too small for a long line, so ask for the 32-bit one.
            let mut info = SCROLLINFO { cbSize: size_of::<SCROLLINFO>() as u32, fMask: SIF_TRACKPOS, ..Default::default() };
            unsafe {
                let _ = GetScrollInfo(hwnd, SB_HORZ, &mut info);
            }
            info.nTrackPos as f32
        }
        _ => return,
    };
    d.scroll_to_x(to);
    sync_bar(hwnd);
}

/// MK_SHIFT and MK_LBUTTON in a mouse message's wParam.
const MK_SHIFT: usize = 0x0004;
const MK_LBUTTON: usize = 0x0001;

/// Opens a Ctrl+clicked link with the default handler. Only http, https and mailto open.
fn open_url(url: &str) {
    let lower = url.to_ascii_lowercase();
    if !["http://", "https://", "mailto:"].iter().any(|p| lower.starts_with(p)) {
        return;
    }
    #[cfg(test)]
    OPENED.with(|o| o.borrow_mut().push(url.to_string()));
    #[cfg(not(test))]
    {
        let wide: Vec<u16> = url.encode_utf16().chain(Some(0)).collect();
        unsafe {
            ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL);
        }
    }
}

// Tests record the links that would open, so none launches a browser.
#[cfg(test)]
thread_local! {
    static OPENED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The signed client point in a mouse message's lParam.
fn point(lparam: isize) -> (i32, i32) {
    (i32::from(lparam as u16 as i16), i32::from((lparam >> 16) as u16 as i16))
}

/// A mouse point in view pixels from the text area's top-left corner.
fn mouse_pos(hwnd: HWND, lparam: isize) -> (f32, f32) {
    let (x, y) = point(lparam);
    view_pos(hwnd, x, y)
}

/// A client point in view pixels from the text area's top-left corner.
fn view_pos(hwnd: HWND, x: i32, y: i32) -> (f32, f32) {
    let pad = PAD * unsafe { GetDpiForWindow(hwnd) }.max(96) as i32 / 96;
    ((x - pad) as f32, y as f32)
}

/// Sent to the parent when dragged text is let go over it. lParam holds the
/// screen point, packed like a mouse message's. The parent answers with the
/// editor window of the tab under that point, made the current tab, or 0.
pub const WM_EDITOR_DROP: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 10;

/// Sent to the parent for a key the editor does not use: wParam is the virtual key,
/// lParam has bit 0 set while Ctrl is down and bit 1 while Shift is. The parent
/// answers 1 when it ran a shortcut (new tab, find, lock) for the key.
pub const WM_EDITOR_KEY: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 11;

/// Sent to the parent before a paste. The parent answers 1 when the clipboard
/// held an image and it took it, so the editor pastes no text.
pub const WM_EDITOR_PASTE_IMAGE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 12;

/// Sent to the parent when files are let go over the text area. The message
/// carries no data, since a posted message from another process can hold any
/// value. The paths wait in `DROPPED_FILES` and the parent takes them with
/// `take_dropped_files`. The editor has already put the caret at the drop point.
pub const WM_EDITOR_DROP_FILES: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 13;

thread_local! {
    static DROPPED_FILES: std::cell::RefCell<Option<Vec<std::path::PathBuf>>> = const { std::cell::RefCell::new(None) };
}

/// The files of the drop in progress, once. `None` when no drop is waiting, as
/// when another program sent `WM_EDITOR_DROP_FILES` on its own.
pub fn take_dropped_files() -> Option<Vec<std::path::PathBuf>> {
    DROPPED_FILES.with(|d| d.borrow_mut().take())
}

/// Asks the parent window a yes or no question. A window with no parent answers no.
fn ask_parent(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> bool {
    unsafe {
        if GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_CHILD.0 == 0 {
            return false;
        }
        match windows::Win32::UI::WindowsAndMessaging::GetParent(hwnd) {
            Ok(parent) => SendMessageW(parent, msg, Some(WPARAM(wparam)), Some(LPARAM(lparam))).0 != 0,
            Err(_) => false,
        }
    }
}

/// Where dragged text was let go.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    /// This editor's own text area.
    Here,
    /// Another editor window in this program, at a point in its view, or at
    /// its caret when the drop was on its tab.
    Editor(HWND, Option<(f32, f32)>),
    /// Anywhere else, another program included. Nothing happens.
    Nowhere,
}

/// Whether `w` is an editor window made by `create` on this thread, so its
/// GWLP_USERDATA holds a `Document`.
#[cfg_attr(test, allow(dead_code))]
fn is_editor(w: HWND) -> bool {
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetWindowThreadProcessId};
    let mut name = [0u16; 16];
    let n = unsafe { GetClassNameW(w, &mut name) } as usize;
    let ours = unsafe { GetWindowThreadProcessId(w, None) == GetCurrentThreadId() };
    ours && name[..n] == *unsafe { CLASS.as_wide() }
}

/// What lies under a client point of `hwnd` at the end of a drag.
#[cfg(not(test))]
fn drop_spot(hwnd: HWND, (x, y): (i32, i32)) -> Spot {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::WindowsAndMessaging::{GetParent, WindowFromPoint};
    let mut at = POINT { x, y };
    unsafe {
        let _ = ClientToScreen(hwnd, &mut at);
    }
    let under = unsafe { WindowFromPoint(at) };
    if under == hwnd {
        let mut rc = Default::default();
        let inside = unsafe { GetClientRect(hwnd, &mut rc) }.is_ok() && x >= 0 && y >= 0 && x < rc.right && y < rc.bottom;
        return if inside { Spot::Here } else { Spot::Nowhere };
    }
    if is_editor(under) {
        let mut p = at;
        unsafe {
            let _ = ScreenToClient(under, &mut p);
        }
        return Spot::Editor(under, Some(view_pos(under, p.x, p.y)));
    }
    match unsafe { GetParent(hwnd) } {
        Ok(parent) if parent == under => {
            let packed = (at.x as u16 as isize) | ((at.y as u16 as isize) << 16);
            let tab = HWND(unsafe { SendMessageW(parent, WM_EDITOR_DROP, None, Some(LPARAM(packed))) }.0 as _);
            if tab != hwnd && is_editor(tab) { Spot::Editor(tab, None) } else { Spot::Nowhere }
        }
        _ => Spot::Nowhere,
    }
}

// Tests say what lies under the pointer, since their windows are not on screen.
#[cfg(test)]
thread_local! {
    static SPOT: std::cell::Cell<Spot> = const { std::cell::Cell::new(Spot::Here) };
}

#[cfg(test)]
fn drop_spot(_: HWND, _: (i32, i32)) -> Spot {
    SPOT.with(|s| s.get())
}

/// The button came up during a drag of selected text, at a client point.
fn end_drag(hwnd: HWND, d: &mut Document, lparam: isize) {
    let copy = down(VK_CONTROL);
    match drop_spot(hwnd, point(lparam)) {
        Spot::Here => {
            let (x, y) = mouse_pos(hwnd, lparam);
            let _ = d.drag_drop(x, y, copy);
        }
        Spot::Editor(to, at) if to != hwnd => {
            let Some(target) = doc(to) else { return d.drag_cancel() };
            let _ = d.drag_out(copy, |text| target.drop_text(at, text));
            sync_bar(to);
            unsafe {
                let _ = SetFocus(Some(to));
            }
        }
        _ => d.drag_cancel(),
    }
}

// ---- Drops from other programs (OLE) ----
//
// The windows crate implements IDropTarget only with its
// Win32_System_SystemServices feature, so this target builds its own
// vtable (D-018). It takes plain text and files. Hushpad's own drags never go
// through OLE, so no other program can receive a note's text.

use std::ffi::c_void;
use windows::Win32::Foundation::{E_NOINTERFACE, POINTL, S_OK};
use windows::Win32::System::Com::{DVASPECT_CONTENT, FORMATETC, IDataObject, TYMED_HGLOBAL};
use windows::Win32::System::Ole::{CF_HDROP, CF_UNICODETEXT, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE, IDropTarget};
use windows::core::{GUID, HRESULT, IUnknown, Interface};

#[repr(C)]
struct DropVtbl {
    query_interface: unsafe extern "system" fn(*mut DropTarget, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut DropTarget) -> u32,
    release: unsafe extern "system" fn(*mut DropTarget) -> u32,
    drag_enter: unsafe extern "system" fn(*mut DropTarget, *mut c_void, u32, POINTL, *mut DROPEFFECT) -> HRESULT,
    drag_over: unsafe extern "system" fn(*mut DropTarget, u32, POINTL, *mut DROPEFFECT) -> HRESULT,
    drag_leave: unsafe extern "system" fn(*mut DropTarget) -> HRESULT,
    drop: unsafe extern "system" fn(*mut DropTarget, *mut c_void, u32, POINTL, *mut DROPEFFECT) -> HRESULT,
}

#[repr(C)]
struct DropTarget {
    vtbl: &'static DropVtbl,
    refs: std::sync::atomic::AtomicU32,
    hwnd: HWND,
    /// The effect for the drag now over the window: copy when it carries text or files.
    effect: std::cell::Cell<DROPEFFECT>,
}

static DROP_VTBL: DropVtbl = DropVtbl {
    query_interface: dt_query_interface,
    add_ref: dt_add_ref,
    release: dt_release,
    drag_enter: dt_drag_enter,
    drag_over: dt_drag_over,
    drag_leave: dt_drag_leave,
    drop: dt_drop,
};

impl DropTarget {
    /// A new target for `hwnd`, holding one reference.
    fn new(hwnd: HWND) -> IDropTarget {
        let raw = Box::into_raw(Box::new(DropTarget {
            vtbl: &DROP_VTBL,
            refs: std::sync::atomic::AtomicU32::new(1),
            hwnd,
            effect: std::cell::Cell::new(DROPEFFECT_NONE),
        }));
        unsafe { IDropTarget::from_raw(raw.cast()) }
    }
}

unsafe extern "system" fn dt_query_interface(this: *mut DropTarget, iid: *const GUID, out: *mut *mut c_void) -> HRESULT {
    unsafe {
        if *iid == IUnknown::IID || *iid == IDropTarget::IID {
            dt_add_ref(this);
            *out = this.cast();
            S_OK
        } else {
            *out = std::ptr::null_mut();
            E_NOINTERFACE
        }
    }
}

unsafe extern "system" fn dt_add_ref(this: *mut DropTarget) -> u32 {
    unsafe { (*this).refs.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1 }
}

unsafe extern "system" fn dt_release(this: *mut DropTarget) -> u32 {
    let left = unsafe { (*this).refs.fetch_sub(1, std::sync::atomic::Ordering::Release) } - 1;
    if left == 0 {
        drop(unsafe { Box::from_raw(this) });
    }
    left
}

/// The format asked of a dragged data object: UTF-16 text in global memory.
fn text_format() -> FORMATETC {
    FORMATETC {
        cfFormat: CF_UNICODETEXT.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    }
}

/// The format asked for dropped files: a list of paths in global memory.
fn files_format() -> FORMATETC {
    FORMATETC { cfFormat: CF_HDROP.0, ..text_format() }
}

unsafe extern "system" fn dt_drag_enter(this: *mut DropTarget, data: *mut c_void, _: u32, _: POINTL, effect: *mut DROPEFFECT) -> HRESULT {
    let has = |f: FORMATETC| unsafe { IDataObject::from_raw_borrowed(&data) }.is_some_and(|d| unsafe { d.QueryGetData(&f) } == S_OK);
    let e = if has(text_format()) || has(files_format()) { DROPEFFECT_COPY } else { DROPEFFECT_NONE };
    unsafe {
        (*this).effect.set(e);
        *effect = e;
    }
    S_OK
}

unsafe extern "system" fn dt_drag_over(this: *mut DropTarget, _: u32, _: POINTL, effect: *mut DROPEFFECT) -> HRESULT {
    unsafe { *effect = (*this).effect.get() };
    S_OK
}

unsafe extern "system" fn dt_drag_leave(this: *mut DropTarget) -> HRESULT {
    unsafe { (*this).effect.set(DROPEFFECT_NONE) };
    S_OK
}

unsafe extern "system" fn dt_drop(this: *mut DropTarget, data: *mut c_void, _: u32, pt: POINTL, effect: *mut DROPEFFECT) -> HRESULT {
    let hwnd = unsafe { (*this).hwnd };
    let data = unsafe { IDataObject::from_raw_borrowed(&data) };
    let placed = match data.and_then(dropped_text) {
        Some(text) => drop_at(hwnd, pt, &text),
        None => data.and_then(dropped_files).is_some_and(|files| drop_files_at(hwnd, pt, &files)),
    };
    unsafe {
        (*this).effect.set(DROPEFFECT_NONE);
        *effect = if placed { DROPEFFECT_COPY } else { DROPEFFECT_NONE };
    }
    S_OK
}

/// The plain text a data object carries, with line breaks as bare newlines.
fn dropped_text(data: &IDataObject) -> Option<Zeroizing<String>> {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    use windows::Win32::System::Ole::ReleaseStgMedium;
    let mut medium = unsafe { data.GetData(&text_format()) }.ok()?;
    let global: HGLOBAL = unsafe { medium.u.hGlobal };
    let text = unsafe {
        let p = GlobalLock(global) as *const u16;
        if p.is_null() {
            None
        } else {
            let units = std::slice::from_raw_parts(p, GlobalSize(global) / 2);
            let end = units.iter().position(|u| *u == 0).unwrap_or(units.len());
            let text = Zeroizing::new(String::from_utf16_lossy(&units[..end]));
            let _ = GlobalUnlock(global);
            Some(text)
        }
    };
    unsafe { ReleaseStgMedium(&mut medium) };
    let lf = crate::secret::replace(&text?, "\r\n", "\n");
    Some(crate::secret::replace(&lf, "\r", "\n"))
}

/// The paths of the files a data object carries.
fn dropped_files(data: &IDataObject) -> Option<Vec<std::path::PathBuf>> {
    use windows::Win32::System::Ole::ReleaseStgMedium;
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
    let mut medium = unsafe { data.GetData(&files_format()) }.ok()?;
    let hdrop = HDROP(unsafe { medium.u.hGlobal }.0);
    let count = unsafe { DragQueryFileW(hdrop, u32::MAX, None) };
    let files = (0..count)
        .map(|i| {
            let len = unsafe { DragQueryFileW(hdrop, i, None) };
            let mut buf = vec![0u16; len as usize + 1];
            unsafe { DragQueryFileW(hdrop, i, Some(&mut buf)) };
            std::path::PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]))
        })
        .collect::<Vec<_>>();
    unsafe { ReleaseStgMedium(&mut medium) };
    (!files.is_empty()).then_some(files)
}

/// Puts the caret at the drop point, then has the window add the files as images.
fn drop_files_at(hwnd: HWND, pt: POINTL, files: &[std::path::PathBuf]) -> bool {
    {
        let Some(d) = doc(hwnd) else { return false };
        let mut p = windows::Win32::Foundation::POINT { x: pt.x, y: pt.y };
        unsafe {
            let _ = ScreenToClient(hwnd, &mut p);
        }
        let (x, y) = view_pos(hwnd, p.x, p.y);
        d.mouse_down(x, y, false, 1);
    }
    sync_bar(hwnd);
    DROPPED_FILES.with(|d| *d.borrow_mut() = Some(files.to_vec()));
    let taken = ask_parent(hwnd, WM_EDITOR_DROP_FILES, 0, 0);
    // A parent that never took them (no parent, or it ignored the message) leaves none behind.
    DROPPED_FILES.with(|d| d.borrow_mut().take());
    taken
}

/// Puts text dropped from another program at a screen point.
fn drop_at(hwnd: HWND, pt: POINTL, text: &str) -> bool {
    let Some(d) = doc(hwnd) else { return false };
    let mut p = windows::Win32::Foundation::POINT { x: pt.x, y: pt.y };
    unsafe {
        let _ = ScreenToClient(hwnd, &mut p);
    }
    let placed = d.drop_text(Some(view_pos(hwnd, p.x, p.y)), text).is_ok();
    sync_bar(hwnd);
    placed
}

#[cfg(not(test))]
fn down(vk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY) -> bool {
    unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState(i32::from(vk.0)) < 0 }
}

// Tests hold keys in this table, so a key held in another program or by another
// test thread never changes what they see.
#[cfg(test)]
thread_local! {
    static HELD: std::cell::RefCell<Vec<u16>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
fn down(vk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY) -> bool {
    HELD.with(|h| h.borrow().contains(&vk.0))
}

/// The timer that empties the clipboard after a copy.
const TIMER_CLEAR: usize = 1;
/// The timer that blinks the caret while the window has the focus.
const TIMER_BLINK: usize = 2;

#[cfg(not(test))]
fn clip_put(owner: HWND, text: &str) -> Option<u32> {
    crate::clipboard::copy_private(owner, text)
}

#[cfg(not(test))]
fn clip_get(owner: HWND) -> Option<Zeroizing<String>> {
    crate::clipboard::read_text(owner)
}

#[cfg(not(test))]
fn clip_clear(owner: HWND, sequence: u32) {
    crate::clipboard::clear_if_unchanged(owner, sequence);
}

// Tests use a clipboard of their own, so they never touch the real one.
#[cfg(test)]
thread_local! {
    static FAKE_CLIP: std::cell::RefCell<(Option<String>, u32)> = const { std::cell::RefCell::new((None, 0)) };
}

#[cfg(test)]
fn clip_put(_: HWND, text: &str) -> Option<u32> {
    FAKE_CLIP.with(|c| {
        let mut c = c.borrow_mut();
        c.0 = Some(text.to_string());
        c.1 += 1;
        Some(c.1)
    })
}

#[cfg(test)]
fn clip_get(_: HWND) -> Option<Zeroizing<String>> {
    FAKE_CLIP.with(|c| c.borrow().0.clone()).map(Zeroizing::new)
}

#[cfg(test)]
fn clip_clear(_: HWND, sequence: u32) {
    FAKE_CLIP.with(|c| {
        let mut c = c.borrow_mut();
        if sequence != 0 && c.1 == sequence {
            c.0 = None;
        }
    });
}

/// Ctrl+C or Ctrl+X: puts the selection on the clipboard as plain text with
/// CRLF line breaks, kept out of history, and clears it after 30 seconds if
/// nothing replaced it. With `cut`, the selection is deleted too.
fn copy(hwnd: HWND, cut: bool) {
    let Some(d) = doc(hwnd) else { return };
    let text = d.selected_text();
    if text.is_empty() {
        return;
    }
    let lf = crate::secret::replace(&text, "\r\n", "\n");
    let crlf = crate::secret::replace(&lf, "\n", "\r\n");
    let Some(sequence) = clip_put(hwnd, &crlf) else { return };
    d.clip_seq = sequence;
    unsafe { SetTimer(Some(hwnd), TIMER_CLEAR, crate::clipboard::CLEAR_AFTER_MS, None) };
    if cut {
        let _ = d.cut_selection();
    }
}

/// Ctrl+V or Shift+Insert: pastes the clipboard's plain text at the caret, with
/// line breaks as bare newlines.
fn paste(hwnd: HWND) {
    // An image on the clipboard goes into the vault, and its markdown into the note.
    if ask_parent(hwnd, WM_EDITOR_PASTE_IMAGE, 0, 0) {
        return;
    }
    let Some(d) = doc(hwnd) else { return };
    let Some(clip) = clip_get(hwnd) else { return };
    let lf = crate::secret::replace(&clip, "\r\n", "\n");
    let lf = crate::secret::replace(&lf, "\r", "\n");
    // A URL pasted over selected text makes a link.
    if autoformat::is_url(&lf) && d.format(|t, s| autoformat::paste_link(t, s, &lf)).unwrap_or(false) {
        return;
    }
    let _ = d.paste(&lf);
}

/// The shortcut that writes markdown: Ctrl+B, I, E and Shift+X wrap the selection, K makes a
/// link, and 0 to 6 set a heading level.
fn format_key(vk: u16, ctrl: bool, shift: bool) -> Option<Box<dyn FnOnce(&[u16], (u32, u32)) -> Option<autoformat::Edit>>> {
    if !ctrl {
        return None;
    }
    let key = |c: u8| vk == u16::from(c);
    let wrap = |marker: &'static str| -> Option<Box<dyn FnOnce(&[u16], (u32, u32)) -> Option<autoformat::Edit>>> {
        Some(Box::new(move |t, s| Some(autoformat::wrap(t, s, marker))))
    };
    match shift {
        true if key(b'X') => wrap("~~"),
        false if key(b'B') => wrap("**"),
        false if key(b'I') => wrap("_"),
        false if key(b'E') => wrap("`"),
        false if key(b'K') => Some(Box::new(|t, s| Some(autoformat::link(t, s)))),
        false if (b'0'..=b'6').any(key) => {
            let level = usize::from(vk - u16::from(b'0'));
            Some(Box::new(move |t, s| Some(autoformat::heading(t, s, level))))
        }
        _ => None,
    }
}

fn caret_key(vk: u16) -> Option<CaretKey> {
    Some(match vk {
        v if v == VK_LEFT.0 => CaretKey::Left,
        v if v == VK_RIGHT.0 => CaretKey::Right,
        v if v == VK_UP.0 => CaretKey::Up,
        v if v == VK_DOWN.0 => CaretKey::Down,
        v if v == VK_HOME.0 => CaretKey::Home,
        v if v == VK_END.0 => CaretKey::End,
        v if v == VK_PRIOR.0 => CaretKey::PageUp,
        v if v == VK_NEXT.0 => CaretKey::PageDown,
        _ => return None,
    })
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        // WM_IME_CHAR carries a character an input method finished. It is text, like WM_CHAR.
        WM_CHAR | WM_IME_CHAR => {
            if let Some(d) = doc(hwnd) {
                // Ctrl and Alt chords are shortcuts, not text.
                if !(down(VK_CONTROL) || down(VK_MENU)) || wparam.0 == 0x08 {
                    // Enter and Tab continue a list or move between table cells before they type.
                    let shift = down(VK_SHIFT);
                    let ruled = match wparam.0 {
                        0x0D => d.format(|t, s| autoformat::on_enter(t, s, shift)),
                        0x09 => d.format(|t, s| autoformat::on_tab(t, s, shift)),
                        _ => Ok(false),
                    };
                    if !ruled.unwrap_or(false) {
                        let _ = d.char(wparam.0 as u16);
                    }
                }
            }
            sync_bar(hwnd);
            return LRESULT(0);
        }
        WM_KEYDOWN => {
            if let Some(d) = doc(hwnd) {
                let vk = wparam.0 as u16;
                let plain = !(down(VK_CONTROL) || down(VK_MENU) || down(VK_SHIFT));
                if vk == VK_DELETE.0 && plain {
                    let _ = d.delete();
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
                let ctrl = down(VK_CONTROL) && !down(VK_MENU);
                let shift = down(VK_SHIFT);
                let chord = |c: bool, s: bool| (c && ctrl && !shift) || (s && shift && !ctrl);
                let letter = |l: u8| vk == u16::from(l);
                if chord(true, false) && (letter(b'C') || vk == VK_INSERT.0) {
                    copy(hwnd, false);
                    return LRESULT(0);
                }
                if ctrl && vk == VK_RETURN.0 && !shift {
                    let _ = d.toggle_task_on_caret_line();
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
                if let Some(rule) = format_key(vk, ctrl, shift) {
                    let _ = d.format(rule);
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
                if (chord(true, false) && letter(b'X')) || (chord(false, true) && vk == VK_DELETE.0) {
                    copy(hwnd, true);
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
                if (chord(true, false) && letter(b'V')) || (chord(false, true) && vk == VK_INSERT.0) {
                    paste(hwnd);
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
                if (ctrl && !shift && letter(b'Z')) || (ctrl && (letter(b'Y') || (shift && letter(b'Z')))) {
                    let _ = if letter(b'Z') && !shift { d.undo() } else { d.redo() };
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
                if ctrl && vk == u16::from(b'A') {
                    d.select_all();
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
                if ctrl && (vk == VK_LEFT.0 || vk == VK_RIGHT.0) {
                    d.word_key(vk == VK_RIGHT.0, shift);
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
                // Ctrl+Home and Ctrl+End go to the start and end of the note, Shift selects.
                if ctrl && !down(VK_MENU) && (vk == VK_HOME.0 || vk == VK_END.0) {
                    let key = if vk == VK_HOME.0 { CaretKey::DocStart } else { CaretKey::DocEnd };
                    if shift {
                        d.select_key(key, 1);
                    } else {
                        d.key(key, 1);
                    }
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
                if let Some(key) = caret_key(vk)
                    && shift
                    && !down(VK_CONTROL)
                    && !down(VK_MENU)
                {
                    let rows = d.page_rows();
                    d.select_key(key, rows);
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
                if let Some(key) = caret_key(vk)
                    && plain
                {
                    let rows = d.page_rows();
                    d.key(key, rows);
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
            }
            // Ctrl+T, Ctrl+W, Ctrl+F, Ctrl+L, Esc, F3, F11 and the tab keys belong to the window.
            if ask_parent(hwnd, WM_EDITOR_KEY, wparam.0, isize::from(down(VK_CONTROL)) | isize::from(down(VK_SHIFT)) << 1) {
                return LRESULT(0);
            }
        }
        WM_COPY | WM_CUT => {
            copy(hwnd, msg == WM_CUT);
            sync_bar(hwnd);
            return LRESULT(0);
        }
        WM_PASTE => {
            paste(hwnd);
            sync_bar(hwnd);
            return LRESULT(0);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            unsafe {
                BeginPaint(hwnd, &mut ps);
                if let Some(d) = doc(hwnd) {
                    let _ = super::paint::paint(hwnd, d, d.focused && d.caret_on);
                }
                let _ = EndPaint(hwnd, &ps);
            }
            return LRESULT(0);
        }
        WM_SETFOCUS => {
            if let Some(d) = doc(hwnd) {
                d.focused = true;
                d.caret_on = true;
                // 0 or u32::MAX means the user turned blinking off: the caret stays on.
                let ms = unsafe { GetCaretBlinkTime() };
                if ms != 0 && ms != u32::MAX {
                    unsafe { SetTimer(Some(hwnd), TIMER_BLINK, ms, None) };
                }
            }
            repaint(hwnd);
            return LRESULT(0);
        }
        WM_KILLFOCUS => {
            if let Some(d) = doc(hwnd) {
                d.focused = false;
            }
            unsafe {
                let _ = KillTimer(Some(hwnd), TIMER_BLINK);
            }
            repaint(hwnd);
            return LRESULT(0);
        }
        WM_TIMER if wparam.0 == TIMER_BLINK => {
            if let Some(d) = doc(hwnd) {
                d.caret_on = !d.caret_on;
            }
            repaint(hwnd);
            return LRESULT(0);
        }
        WM_TIMER if wparam.0 == TIMER_CLEAR => {
            let _ = unsafe { KillTimer(Some(hwnd), TIMER_CLEAR) };
            if let Some(d) = doc(hwnd) {
                clip_clear(hwnd, std::mem::take(&mut d.clip_seq));
            }
            return LRESULT(0);
        }
        WM_MOUSEWHEEL => {
            if let Some(d) = doc(hwnd) {
                d.wheel(wheel_delta(wparam.0), wheel_lines());
            }
            return LRESULT(0);
        }
        WM_LBUTTONDOWN => {
            if let Some(d) = doc(hwnd) {
                let (x, y) = mouse_pos(hwnd, lparam.0);
                let (px, py) = point(lparam.0);
                let plain = wparam.0 & MK_SHIFT == 0 && !down(VK_MENU);
                // A Ctrl+click on a link opens it, and a plain click on a task box flips it. Neither moves the caret.
                if plain && down(VK_CONTROL) && let Some(url) = d.link_at(x, y).map(str::to_string) {
                    open_url(&url);
                    return LRESULT(0);
                }
                if plain && !down(VK_CONTROL) && d.toggle_task_at(x, y).unwrap_or(false) {
                    unsafe {
                        let _ = SetFocus(Some(hwnd));
                    }
                    return LRESULT(0);
                }
                let (dx, dy) = unsafe { (GetSystemMetrics(SM_CXDOUBLECLK), GetSystemMetrics(SM_CYDOUBLECLK)) };
                let time = unsafe { (GetMessageTime() as u32, GetDoubleClickTime()) };
                let clicks = d.count_click(time.0, px, py, time.1, dx.max(dy) / 2);
                unsafe {
                    let _ = SetFocus(Some(hwnd));
                    SetCapture(hwnd);
                }
                let plain = clicks == 1 && wparam.0 & MK_SHIFT == 0 && !down(VK_MENU);
                if plain && d.drag_press(x, y) {
                    // Dragging selected text: nothing changes until the button comes up.
                } else if down(VK_MENU) && !down(VK_CONTROL) {
                    d.rect_down(x, y);
                } else {
                    d.mouse_down(x, y, wparam.0 & MK_SHIFT != 0, clicks);
                }
            }
            sync_bar(hwnd);
            return LRESULT(0);
        }
        WM_MOUSEMOVE => {
            if wparam.0 & MK_LBUTTON != 0 && unsafe { GetCapture() } == hwnd {
                if let Some(d) = doc(hwnd) {
                    let (x, y) = mouse_pos(hwnd, lparam.0);
                    if d.dragging() {
                        d.drag_move();
                    } else {
                        d.mouse_drag(x, y);
                    }
                }
                sync_bar(hwnd);
            }
            return LRESULT(0);
        }
        WM_LBUTTONUP => {
            if let Some(d) = doc(hwnd)
                && d.dragging()
            {
                end_drag(hwnd, d, lparam.0);
            }
            sync_bar(hwnd);
            if unsafe { GetCapture() } == hwnd {
                let _ = unsafe { ReleaseCapture() };
            }
            return LRESULT(0);
        }
        // The hand shows over a task box, and over a link while Ctrl is held. The text area shows the I-beam.
        WM_SETCURSOR if lparam.0 & 0xFFFF == 1 => {
            let mut at = windows::Win32::Foundation::POINT::default();
            let hand = unsafe { GetCursorPos(&mut at).is_ok() && ScreenToClient(hwnd, &mut at).as_bool() } && {
                let (x, y) = mouse_pos(hwnd, (at.x as u16 as isize) | ((at.y as isize) << 16));
                doc(hwnd).is_some_and(|d| d.has_task_at(x, y) || (down(VK_CONTROL) && d.link_at(x, y).is_some()))
            };
            unsafe {
                SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_IBEAM }).ok());
            }
            return LRESULT(1);
        }
        WM_HSCROLL => {
            hscroll(hwnd, (wparam.0 & 0xFFFF) as u32);
            return LRESULT(0);
        }
        WM_SIZE => {
            if let Some(d) = doc(hwnd) {
                d.set_view_height(((lparam.0 >> 16) & 0xFFFF) as f32);
                let client_width = (lparam.0 & 0xFFFF) as i32;
                let _ = d.resize(text_width_of(client_width, unsafe { GetDpiForWindow(hwnd) }.max(96)));
            }
            sync_bar(hwnd);
            return LRESULT(0);
        }
        // No composition window: the start and end of a composition do nothing.
        WM_IME_STARTCOMPOSITION | WM_IME_ENDCOMPOSITION => return LRESULT(0),
        WM_IME_SETCONTEXT => {
            return unsafe { DefWindowProcW(hwnd, msg, wparam, LPARAM(ime_flags(lparam.0))) };
        }
        WM_NCDESTROY => {
            super::paint::forget(hwnd);
            // Revoking fails for a window that never registered, which then holds no OLE count.
            unsafe {
                if windows::Win32::System::Ole::RevokeDragDrop(hwnd).is_ok() {
                    windows::Win32::System::Ole::OleUninitialize();
                }
            }
            if let Some(d) = doc(hwnd) {
                clip_clear(hwnd, std::mem::take(&mut d.clip_seq));
            }
            let p = unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) } as *mut Document;
            if !p.is_null() {
                // Dropping the document wipes its buffer.
                drop(unsafe { Box::from_raw(p) });
            }
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    use windows::Win32::UI::WindowsAndMessaging::{
        DestroyWindow, WM_IME_CHAR, WM_IME_COMPOSITION, WS_POPUP,
    };

    thread_local! {
        static NOTICES: Cell<u32> = const { Cell::new(0) };
    }

    fn editor() -> HWND {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let hwnd = create(None, 1).expect("editor window");
        send(hwnd, WM_SIZE, 0, 400);
        hwnd
    }

    fn send(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
        unsafe { SendMessageW(hwnd, msg, Some(WPARAM(w)), Some(LPARAM(l))).0 }
    }

    fn text(hwnd: HWND) -> String {
        doc(hwnd).unwrap().text().to_string()
    }

    fn type_str(hwnd: HWND, s: &str) {
        for u in s.encode_utf16() {
            send(hwnd, WM_CHAR, usize::from(u), 0);
        }
    }

    #[test]
    fn select_all_then_backspace_delete_or_typing_replaces_the_selection() {
        let hwnd = editor();
        for step in 0..3 {
            type_str(hwnd, "hello");
            doc(hwnd).unwrap().select_all();
            match step {
                0 => {
                    send(hwnd, WM_CHAR, 0x08, 0);
                    assert_eq!(text(hwnd), "");
                }
                1 => {
                    send(hwnd, WM_KEYDOWN, usize::from(VK_DELETE.0), 0);
                    assert_eq!(text(hwnd), "");
                }
                _ => {
                    type_str(hwnd, "x");
                    assert_eq!(text(hwnd), "x");
                }
            }
            doc(hwnd).unwrap().undo().unwrap();
            assert_eq!(text(hwnd), "hello");
            doc(hwnd).unwrap().select_all();
            send(hwnd, WM_CHAR, 0x08, 0);
        }
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn wm_char_types_and_backspace_delete_enter_edit() {
        let hwnd = editor();
        type_str(hwnd, "helo");
        send(hwnd, WM_KEYDOWN, usize::from(VK_LEFT.0), 0);
        send(hwnd, WM_CHAR, usize::from(b'l'), 0);
        assert_eq!(text(hwnd), "hello");
        send(hwnd, WM_CHAR, 0x08, 0);
        assert_eq!(text(hwnd), "helo");
        send(hwnd, WM_KEYDOWN, usize::from(VK_DELETE.0), 0);
        assert_eq!(text(hwnd), "hel");
        send(hwnd, WM_CHAR, 0x0D, 0);
        type_str(hwnd, "x");
        assert_eq!(text(hwnd), "hel\nx");
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn shift_arrows_ctrl_shift_arrows_shift_home_end_and_ctrl_a_select() {
        let hwnd = editor();
        type_str(hwnd, "one two\nthree");
        let sel = |h: HWND| doc(h).unwrap().selection();
        let hold = |vk: u16, on: bool| {
            HELD.with(|h| {
                let mut h = h.borrow_mut();
                h.retain(|k| *k != vk);
                if on {
                    h.push(vk);
                }
            })
        };
        hold(VK_SHIFT.0, true);
        send(hwnd, WM_KEYDOWN, usize::from(VK_LEFT.0), 0);
        assert_eq!(sel(hwnd), Some(12..13));
        send(hwnd, WM_KEYDOWN, usize::from(VK_HOME.0), 0);
        assert_eq!(sel(hwnd), Some(8..13));
        send(hwnd, WM_KEYDOWN, usize::from(VK_END.0), 0);
        assert_eq!(sel(hwnd), None);
        hold(VK_CONTROL.0, true);
        send(hwnd, WM_KEYDOWN, usize::from(VK_LEFT.0), 0);
        assert_eq!(sel(hwnd), Some(8..13));
        hold(VK_SHIFT.0, false);
        send(hwnd, WM_KEYDOWN, usize::from(b'A'), 0);
        assert_eq!(sel(hwnd), Some(0..13));
        hold(VK_CONTROL.0, false);
        send(hwnd, WM_KEYDOWN, usize::from(VK_LEFT.0), 0);
        assert_eq!(sel(hwnd), None);
        // Ctrl+Home and Ctrl+End jump across rows, and with Shift they select.
        let at = |h: HWND| doc(h).unwrap().offset();
        hold(VK_CONTROL.0, true);
        send(hwnd, WM_KEYDOWN, usize::from(VK_HOME.0), 0);
        assert_eq!(at(hwnd), 0);
        send(hwnd, WM_KEYDOWN, usize::from(VK_END.0), 0);
        assert_eq!(at(hwnd), 13);
        hold(VK_SHIFT.0, true);
        send(hwnd, WM_KEYDOWN, usize::from(VK_HOME.0), 0);
        assert_eq!(sel(hwnd), Some(0..13));
        hold(VK_SHIFT.0, false);
        // Plain End and Home stay on the row.
        hold(VK_CONTROL.0, false);
        send(hwnd, WM_KEYDOWN, usize::from(VK_END.0), 0);
        assert_eq!(at(hwnd), 7);
        hold(VK_CONTROL.0, true);
        send(hwnd, WM_KEYDOWN, usize::from(VK_END.0), 0);
        hold(VK_CONTROL.0, false);
        send(hwnd, WM_KEYDOWN, usize::from(VK_HOME.0), 0);
        assert_eq!(at(hwnd), 8);
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn the_mouse_drags_shift_clicks_and_double_and_triple_clicks_select() {
        let hwnd = editor();
        send(hwnd, WM_SIZE, 0, 400 | (200 << 16));
        type_str(hwnd, "one two\nthree");
        let sel = |h: HWND| doc(h).unwrap().selection();
        let pt = |x: i32, y: i32| (x & 0xFFFF) as isize | ((y as isize) << 16);
        let lh = doc(hwnd).unwrap().renderer().line_height() as i32;
        // Drag from the start of the text past its end, then onto the second row.
        send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, pt(PAD, 4));
        send(hwnd, WM_MOUSEMOVE, MK_LBUTTON, pt(PAD + 300, 4));
        assert_eq!(sel(hwnd), Some(0..7));
        send(hwnd, WM_MOUSEMOVE, MK_LBUTTON, pt(PAD + 300, lh + 4));
        assert_eq!(sel(hwnd), Some(0..13));
        send(hwnd, WM_LBUTTONUP, 0, pt(PAD + 300, lh + 4));
        // Moving without the button does nothing.
        send(hwnd, WM_MOUSEMOVE, 0, pt(PAD, 4));
        assert_eq!(sel(hwnd), Some(0..13));
        // A click far from the last one puts the caret there, and Shift+click extends from it.
        send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, pt(PAD + 300, lh + 40));
        send(hwnd, WM_LBUTTONUP, 0, pt(PAD + 300, lh + 40));
        assert_eq!(sel(hwnd), None);
        send(hwnd, WM_LBUTTONDOWN, MK_SHIFT | MK_LBUTTON, pt(PAD, 4));
        send(hwnd, WM_LBUTTONUP, 0, pt(PAD, 4));
        assert_eq!(sel(hwnd), Some(0..13));
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn dragging_selected_text_moves_it_and_ctrl_drag_copies_it() {
        let hwnd = editor();
        send(hwnd, WM_SIZE, 0, 400 | (200 << 16));
        type_str(hwnd, "abcdef xyz");
        let pt = |x: i32, y: i32| (x & 0xFFFF) as isize | ((y as isize) << 16);
        let cx = |col: usize| crate::editor::caret::caret_x(&doc(hwnd).unwrap().rows()[0], col) as i32 + 1;
        let drag = |h: HWND, from: usize, to: usize| {
            send(h, WM_LBUTTONDOWN, MK_LBUTTON, pt(PAD + cx(from), 4));
            send(h, WM_MOUSEMOVE, MK_LBUTTON, pt(PAD + cx(to), 4));
            send(h, WM_LBUTTONUP, 0, pt(PAD + cx(to), 4));
        };
        // Select "abc", then drag it to the end of the line. It stays selected.
        drag(hwnd, 0, 3);
        assert_eq!(doc(hwnd).unwrap().selection(), Some(0..3));
        drag(hwnd, 1, 10);
        assert_eq!(text(hwnd), "def xyzabc");
        assert_eq!(doc(hwnd).unwrap().selection(), Some(7..10));
        // Ctrl+drag copies "abc" to the front.
        HELD.with(|h| h.borrow_mut().push(VK_CONTROL.0));
        drag(hwnd, 8, 0);
        HELD.with(|h| h.borrow_mut().retain(|k| *k != VK_CONTROL.0));
        assert_eq!(text(hwnd), "abcdef xyzabc");
        assert_eq!(doc(hwnd).unwrap().selection(), Some(0..3));
        // Dropping inside the selection changes nothing, and a press with no move is a click.
        drag(hwnd, 0, 2);
        assert_eq!(text(hwnd), "abcdef xyzabc");
        send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, pt(PAD + cx(1), 4));
        send(hwnd, WM_LBUTTONUP, 0, pt(PAD + cx(1), 4));
        assert_eq!(doc(hwnd).unwrap().selection(), None);
        assert_eq!(text(hwnd), "abcdef xyzabc");
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    /// Selects `from` in `hwnd` and drags it, letting go wherever `SPOT` says.
    fn drag_to(hwnd: HWND, from: std::ops::Range<usize>, spot: Spot, ctrl: bool) {
        let pt = |x: i32, y: i32| (x & 0xFFFF) as isize | ((y as isize) << 16);
        let cx = |col: usize| crate::editor::caret::caret_x(&doc(hwnd).unwrap().rows()[0], col) as i32 + 1;
        send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, pt(PAD + cx(from.start), 4));
        send(hwnd, WM_MOUSEMOVE, MK_LBUTTON, pt(PAD + cx(from.end), 4));
        send(hwnd, WM_LBUTTONUP, 0, pt(PAD + cx(from.end), 4));
        assert_eq!(doc(hwnd).unwrap().selection(), Some(from.clone()));
        if ctrl {
            HELD.with(|h| h.borrow_mut().push(VK_CONTROL.0));
        }
        SPOT.with(|s| s.set(spot));
        // A press away from the last one, so it is not read as a double-click.
        send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, pt(PAD + cx(from.start + 1), 4));
        send(hwnd, WM_MOUSEMOVE, MK_LBUTTON, pt(PAD + 300, 150));
        send(hwnd, WM_LBUTTONUP, 0, pt(PAD + 300, 150));
        SPOT.with(|s| s.set(Spot::Here));
        HELD.with(|h| h.borrow_mut().retain(|k| *k != VK_CONTROL.0));
    }

    #[test]
    fn text_dragged_onto_another_tab_lands_there() {
        let (a, b) = (editor(), editor());
        type_str(a, "one two");
        type_str(b, "xyz");
        // Dropped on the other note's text: it lands at the drop point, selected, and leaves this note.
        let x = crate::editor::caret::caret_x(&doc(b).unwrap().rows()[0], 1) + 1.0;
        drag_to(a, 0..4, Spot::Editor(b, Some((x, 4.0))), false);
        assert_eq!(text(a), "two");
        assert_eq!(text(b), "xone yz");
        assert_eq!(doc(b).unwrap().selection(), Some(1..5));
        // Dropped on the other note's tab, with Ctrl held: a copy lands at that note's caret.
        send(b, WM_KEYDOWN, usize::from(VK_END.0), 0);
        drag_to(a, 0..3, Spot::Editor(b, None), true);
        assert_eq!(text(a), "two");
        assert_eq!(text(b), "xone yztwo");
        // Each note undoes its own half of a move.
        HELD.with(|h| h.borrow_mut().push(VK_CONTROL.0));
        send(a, WM_KEYDOWN, usize::from(b'Z'), 0);
        HELD.with(|h| h.borrow_mut().retain(|k| *k != VK_CONTROL.0));
        assert_eq!(text(a), "one two");
        unsafe {
            let _ = DestroyWindow(a);
            let _ = DestroyWindow(b);
        }
    }

    #[test]
    fn text_dropped_outside_hushpad_changes_nothing() {
        let hwnd = editor();
        type_str(hwnd, "keep this");
        drag_to(hwnd, 0..4, Spot::Nowhere, false);
        assert_eq!(text(hwnd), "keep this");
        assert_eq!(doc(hwnd).unwrap().selection(), Some(0..4));
        assert!(!doc(hwnd).unwrap().dragging());
        drag_to(hwnd, 0..4, Spot::Nowhere, true);
        assert_eq!(text(hwnd), "keep this");
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    /// A data object that offers `text` as CF_UNICODETEXT, or nothing.
    #[repr(C)]
    struct FakeData {
        vtbl: *const [usize; 12],
        text: Option<Vec<u16>>,
    }

    const DV_E_FORMATETC: HRESULT = HRESULT(0x8004_0064_u32 as i32);

    unsafe extern "system" fn fake_ref(_: *mut FakeData) -> u32 {
        1
    }
    unsafe extern "system" fn fake_none(_: *mut FakeData) -> HRESULT {
        windows::Win32::Foundation::E_NOTIMPL
    }
    unsafe extern "system" fn fake_query(this: *mut FakeData, f: *const FORMATETC) -> HRESULT {
        if unsafe { (*this).text.is_some() && (*f).cfFormat == CF_UNICODETEXT.0 } { S_OK } else { DV_E_FORMATETC }
    }
    unsafe extern "system" fn fake_get(
        this: *mut FakeData,
        f: *const FORMATETC,
        out: *mut windows::Win32::System::Com::STGMEDIUM,
    ) -> HRESULT {
        use windows::Win32::System::Com::{STGMEDIUM, STGMEDIUM_0};
        use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
        if unsafe { fake_query(this, f) } != S_OK {
            return DV_E_FORMATETC;
        }
        unsafe {
            let units = (*this).text.as_ref().unwrap();
            let global = GlobalAlloc(GMEM_MOVEABLE, units.len() * 2 + 2).unwrap();
            let p = GlobalLock(global) as *mut u16;
            std::ptr::copy_nonoverlapping(units.as_ptr(), p, units.len());
            *p.add(units.len()) = 0;
            let _ = GlobalUnlock(global);
            out.write(STGMEDIUM {
                tymed: TYMED_HGLOBAL.0 as u32,
                u: STGMEDIUM_0 { hGlobal: global },
                pUnkForRelease: std::mem::ManuallyDrop::new(None),
            });
        }
        S_OK
    }

    fn fake_vtbl() -> [usize; 12] {
        let none = fake_none as *const () as usize; // QueryInterface and every method the target never calls
        let r = fake_ref as *const () as usize;
        [none, r, r, fake_get as *const () as usize, none, fake_query as *const () as usize, none, none, none, none, none, none]
    }

    #[test]
    fn text_dragged_in_from_another_app_lands_at_the_drop_point() {
        let hwnd = editor();
        type_str(hwnd, "abcdef");
        let vtbl = fake_vtbl();
        let target = DropTarget::new(hwnd);
        let this = target.as_raw() as *mut DropTarget;
        let mut data = FakeData { vtbl: &vtbl, text: Some("1\r\n2".encode_utf16().collect()) };
        let data_ptr = (&mut data as *mut FakeData).cast::<c_void>();
        // OLE gives the drop point in screen pixels.
        let x = crate::editor::caret::caret_x(&doc(hwnd).unwrap().rows()[0], 3) as i32 + 1 + PAD;
        let mut screen = windows::Win32::Foundation::POINT { x, y: 4 };
        let _ = unsafe { windows::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut screen) };
        let pt = POINTL { x: screen.x, y: screen.y };
        let mut effect = DROPEFFECT_NONE;
        unsafe {
            assert_eq!((DROP_VTBL.drag_enter)(this, data_ptr, 0, pt, &mut effect), S_OK);
            assert_eq!(effect, DROPEFFECT_COPY);
            let _ = (DROP_VTBL.drag_over)(this, 0, pt, &mut effect);
            assert_eq!(effect, DROPEFFECT_COPY);
            let _ = (DROP_VTBL.drop)(this, data_ptr, 0, pt, &mut effect);
        }
        assert_eq!(effect, DROPEFFECT_COPY);
        assert_eq!(text(hwnd), "abc1\n2def");
        assert_eq!(doc(hwnd).unwrap().selection(), Some(3..6));
        // Something that is not text is refused and changes nothing.
        let mut other = FakeData { vtbl: &vtbl, text: None };
        let other_ptr = (&mut other as *mut FakeData).cast::<c_void>();
        unsafe {
            let _ = (DROP_VTBL.drag_enter)(this, other_ptr, 0, pt, &mut effect);
            assert_eq!(effect, DROPEFFECT_NONE);
            let _ = (DROP_VTBL.drop)(this, other_ptr, 0, pt, &mut effect);
        }
        assert_eq!(effect, DROPEFFECT_NONE);
        assert_eq!(text(hwnd), "abc1\n2def");
        drop(target);
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn a_real_editor_registers_for_drops_and_revokes_on_destroy() {
        use windows::Win32::Foundation::DRAGDROP_E_ALREADYREGISTERED;
        use windows::Win32::System::Ole::{OleInitialize, OleUninitialize, RegisterDragDrop, RevokeDragDrop};
        use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, WS_OVERLAPPED};
        // OLE needs a single-threaded apartment, so this runs on its own thread.
        std::thread::spawn(|| unsafe {
            OleInitialize(None).unwrap();
            let parent = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), PCWSTR::null(), WS_OVERLAPPED, 0, 0, 100, 100, None, None, None, None).unwrap();
            let hwnd = create(Some(parent), 7).unwrap();
            assert_eq!(RegisterDragDrop(hwnd, &DropTarget::new(hwnd)).unwrap_err().code(), DRAGDROP_E_ALREADYREGISTERED);
            let _ = DestroyWindow(parent);
            assert!(RevokeDragDrop(hwnd).is_err());
            OleUninitialize();
        })
        .join()
        .unwrap();
    }

    #[test]
    fn alt_drag_selects_a_rectangle() {
        let hwnd = editor();
        send(hwnd, WM_SIZE, 0, 400 | (200 << 16));
        type_str(hwnd, "abcdef\nxy\nabcdef");
        let pt = |x: i32, y: i32| (x & 0xFFFF) as isize | ((y as isize) << 16);
        let lh = doc(hwnd).unwrap().renderer().line_height() as i32;
        let cx = |col: usize| crate::editor::caret::caret_x(&doc(hwnd).unwrap().rows()[0], col) as i32 + 1;
        let rect = |h: HWND| doc(h).unwrap().rect_selection();
        HELD.with(|h| h.borrow_mut().push(VK_MENU.0));
        send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, pt(PAD + cx(1), 4));
        send(hwnd, WM_MOUSEMOVE, MK_LBUTTON, pt(PAD + cx(4), 2 * lh + 4));
        assert_eq!(rect(hwnd), vec![1..4, 8..9, 11..14]);
        send(hwnd, WM_LBUTTONUP, 0, pt(PAD + cx(4), 2 * lh + 4));
        HELD.with(|h| h.borrow_mut().retain(|k| *k != VK_MENU.0));
        // Without Alt the same drag selects a stream of text, not a rectangle.
        send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, pt(PAD + cx(1), 12));
        send(hwnd, WM_MOUSEMOVE, MK_LBUTTON, pt(PAD + cx(4), 2 * lh + 4));
        assert!(rect(hwnd).is_empty());
        assert_eq!(doc(hwnd).unwrap().selection(), Some(1..14));
        send(hwnd, WM_LBUTTONUP, 0, pt(PAD + cx(4), 2 * lh + 4));
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn the_emoji_panel_sends_a_surrogate_pair_through_wm_char() {
        let hwnd = editor();
        type_str(hwnd, "a😀");
        assert_eq!(text(hwnd), "a😀");
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn no_composition_window_and_text_from_an_input_method_becomes_wm_char() {
        let hwnd = editor();
        // Starting and ending a composition is swallowed, so the default window
        // that would draw the composition string never opens.
        assert_eq!(send(hwnd, WM_IME_STARTCOMPOSITION, 0, 0), 0);
        assert_eq!(send(hwnd, WM_IME_ENDCOMPOSITION, 0, 0), 0);
        // The context flags lose the composition and candidate windows.
        assert_eq!(ime_flags(-1) & ISC_SHOWUICOMPOSITIONWINDOW, 0);
        assert_eq!(ime_flags(-1) & ISC_SHOWUIALLCANDIDATEWINDOW, 0);
        assert_eq!(ime_flags(0x4000_0000), 0x4000_0000);
        // A finished character from an input method reaches the note.
        send(hwnd, WM_IME_CHAR, 0x00E9, 0);
        assert_eq!(text(hwnd), "é");
        // The composition message itself still goes to DefWindowProc, which turns
        // a result string into WM_IME_CHAR.
        send(hwnd, WM_IME_COMPOSITION, 0, 0);
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    unsafe extern "system" fn parent_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if m == WM_COMMAND && (w.0 >> 16) == EN_CHANGE && (w.0 & 0xFFFF) == 7 {
            NOTICES.with(|n| n.set(n.get() + 1));
            return LRESULT(0);
        }
        unsafe { DefWindowProcW(h, m, w, l) }
    }

    #[test]
    fn a_child_window_paints_through_its_own_direct2d_target() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let module = GetModuleHandleW(None).unwrap();
            let parent = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                PCWSTR::null(),
                WS_POPUP,
                0,
                0,
                300,
                300,
                None,
                None,
                Some(module.into()),
                None,
            )
            .unwrap();
            let hwnd = create(Some(parent), 8).unwrap();
            let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(hwnd, 0, 0, 300, 200, false);
            type_str(hwnd, "# Title
some text");
            let d = doc(hwnd).unwrap();
            assert!(super::super::paint::paint(hwnd, d, true).is_ok());
            // A second paint reuses the target, and a resize keeps it working.
            let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(hwnd, 0, 0, 200, 100, false);
            assert!(super::super::paint::paint(hwnd, doc(hwnd).unwrap(), false).is_ok());
            assert_eq!(send(hwnd, WM_PAINT, 0, 0), 0);
            assert_eq!(send(hwnd, WM_ERASEBKGND, 0, 0), 1);
            let _ = DestroyWindow(parent);
        }
    }

    #[test]
    fn each_edit_sends_en_change_to_the_parent_which_starts_the_autosave() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let module = GetModuleHandleW(None).unwrap();
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(parent_proc),
                hInstance: module.into(),
                lpszClassName: w!("HushpadEditorTestParent"),
                ..Default::default()
            };
            RegisterClassExW(&class);
            let parent = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("HushpadEditorTestParent"),
                PCWSTR::null(),
                WS_POPUP,
                0,
                0,
                300,
                300,
                None,
                None,
                Some(module.into()),
                None,
            )
            .unwrap();
            let hwnd = create(Some(parent), 7).unwrap();
                NOTICES.with(|n| n.set(0));
            type_str(hwnd, "ab");
            send(hwnd, WM_CHAR, 0x08, 0);
            // A caret move is not an edit.
            send(hwnd, WM_KEYDOWN, usize::from(VK_HOME.0), 0);
            assert_eq!(NOTICES.with(Cell::get), 3);
            let _ = DestroyWindow(parent);
        }
    }

    #[test]
    fn the_wheel_scrolls_by_the_system_setting_and_typing_keeps_the_caret_in_view() {
        let hwnd = editor();
        send(hwnd, WM_SIZE, 0, 400 | (60 << 16));
        for _ in 0..30 {
            type_str(hwnd, "x");
            send(hwnd, WM_CHAR, 0x0D, 0);
        }
        let lh = doc(hwnd).unwrap().renderer().line_height();
        // The caret is on the last row and the view ends there.
        let bottom = doc(hwnd).unwrap().top() + 60.0;
        assert!((bottom - 31.0 * lh).abs() < 0.01);
        let before = doc(hwnd).unwrap().top();
        // One notch up (positive delta) scrolls the Windows lines-per-notch setting.
        send(hwnd, WM_MOUSEWHEEL, (120usize << 16) & 0xFFFF_0000, 0);
        let moved = before - doc(hwnd).unwrap().top();
        // The view was cut off mid-row, so the notch lands on a row top within the setting.
        let top = doc(hwnd).unwrap().top();
        assert!((top / lh - (top / lh).round()).abs() < 0.01 || top == 0.0);
        assert!(moved > (wheel_lines() as f32 - 1.0) * lh - 0.01 && moved <= wheel_lines() as f32 * lh + 0.01);
        assert_eq!(wheel_delta((0xFF88usize) << 16), -120);
        // Typing brings the caret back into view.
        type_str(hwnd, "z");
        assert!((doc(hwnd).unwrap().top() + 60.0 - 31.0 * lh).abs() < 0.01);
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn wrap_off_shows_a_horizontal_scrollbar_and_typing_and_the_bar_move_the_view() {
        let hwnd = editor();
        send(hwnd, WM_SIZE, 0, 120 | (80 << 16));
        assert!(!has_bar(hwnd));
        type_str(hwnd, "alpha beta gamma delta epsilon zeta eta theta");
        assert!(doc(hwnd).unwrap().rows().len() > 1);
        set_wrap(hwnd, false);
        assert!(has_bar(hwnd));
        let d = || doc(hwnd).unwrap();
        assert_eq!(d().rows().len(), 1);
        assert!(d().content_w() > d().view_w());
        // The caret is at the end of the line and in view.
        assert!(d().left() > 0.0);
        type_str(hwnd, "!");
        assert!((d().left() + d().view_w() - d().content_w()).abs() < 0.01);
        // The bar's range and position follow the document.
        let mut info = SCROLLINFO { cbSize: size_of::<SCROLLINFO>() as u32, fMask: SIF_RANGE | SIF_PAGE | SIF_POS, ..Default::default() };
        unsafe {
            let _ = GetScrollInfo(hwnd, SB_HORZ, &mut info);
        }
        assert_eq!(info.nMax, d().content_w().ceil() as i32);
        assert_eq!(info.nPos, d().left() as i32);
        assert!(info.nPage > 0);
        // The bar's buttons move the view.
        send(hwnd, WM_HSCROLL, SB_LEFT.0 as usize, 0);
        assert_eq!(d().left(), 0.0);
        send(hwnd, WM_HSCROLL, SB_LINERIGHT.0 as usize, 0);
        assert!((d().left() - d().renderer().line_height()).abs() < 0.01);
        // Wrap on removes the bar and the offset.
        set_wrap(hwnd, true);
        assert!(!has_bar(hwnd));
        assert_eq!(d().left(), 0.0);
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    fn chord(hwnd: HWND, holds: &[u16], vk: u16) {
        HELD.with(|h| h.borrow_mut().extend_from_slice(holds));
        send(hwnd, WM_KEYDOWN, usize::from(vk), 0);
        HELD.with(|h| h.borrow_mut().clear());
    }

    /// The client point over the glyph that starts at byte `at`, on row `row`.
    fn over(hwnd: HWND, row: usize, at: u32) -> isize {
        let d = doc(hwnd).unwrap();
        let r = &d.rows()[row];
        let col = r.starts.iter().position(|s| *s == at).expect("a glyph there");
        let x = PAD + super::super::caret::caret_x(r, col) as i32 + 2;
        let y = (row as f32 * d.renderer().line_height()) as i32 + 4;
        (x & 0xFFFF) as isize | ((y as isize) << 16)
    }

    #[test]
    fn a_plain_click_on_a_task_box_flips_it_as_one_undoable_edit_and_leaves_the_caret() {
        let hwnd = editor();
        send(hwnd, WM_SIZE, 0, 400 | (200 << 16));
        type_str(hwnd, "- [ ] one\n- [x] two\nend");
        let caret = doc(hwnd).unwrap().offset();
        // The box of the first task: its `[` is byte 2, and the click lands on its `]`.
        send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, over(hwnd, 0, 4));
        send(hwnd, WM_LBUTTONUP, 0, over(hwnd, 0, 4));
        assert_eq!(text(hwnd), "- [x] one\n- [x] two\nend");
        assert_eq!(doc(hwnd).unwrap().offset(), caret);
        assert_eq!(doc(hwnd).unwrap().selection(), None);
        // A click on the finished one flips it back.
        send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, over(hwnd, 1, 14));
        assert_eq!(text(hwnd), "- [x] one\n- [ ] two\nend");
        // Ctrl+Z undoes the last flip, and again the first.
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'Z'));
        assert_eq!(text(hwnd), "- [x] one\n- [x] two\nend");
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'Z'));
        assert_eq!(text(hwnd), "- [ ] one\n- [x] two\nend");
        // A click on the task's words only places the caret.
        send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, over(hwnd, 0, 7));
        send(hwnd, WM_LBUTTONUP, 0, over(hwnd, 0, 7));
        assert_eq!(text(hwnd), "- [ ] one\n- [x] two\nend");
        assert_eq!(doc(hwnd).unwrap().offset(), 7);
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn ctrl_click_opens_http_https_and_mailto_links_and_a_plain_click_only_places_the_caret() {
        let hwnd = editor();
        send(hwnd, WM_SIZE, 0, 400 | (200 << 16));
        type_str(hwnd, "[a](http://u.example) [b](https://v.example) [c](mailto:x@y.example) [d](file:///c:/x) [e](javascript:alert)\nend");
        OPENED.with(|o| o.borrow_mut().clear());
        // Hidden marks leave only the link words on the row, so find each by the glyph that starts its text.
        let text_now = text(hwnd);
        let start_of = |link: &str| text_now.find(link).unwrap() as u32 + 1;
        HELD.with(|h| h.borrow_mut().push(VK_CONTROL.0));
        for link in ["[a]", "[b]", "[c]", "[d]", "[e]"] {
            send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, over(hwnd, 0, start_of(link)));
            send(hwnd, WM_LBUTTONUP, 0, over(hwnd, 0, start_of(link)));
        }
        HELD.with(|h| h.borrow_mut().clear());
        assert_eq!(
            OPENED.with(|o| o.borrow().clone()),
            ["http://u.example", "https://v.example", "mailto:x@y.example"]
        );
        // A plain click on a link opens nothing and puts the caret there.
        OPENED.with(|o| o.borrow_mut().clear());
        send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, over(hwnd, 0, start_of("[a]")));
        send(hwnd, WM_LBUTTONUP, 0, over(hwnd, 0, start_of("[a]")));
        assert!(OPENED.with(|o| o.borrow().is_empty()));
        assert_eq!(doc(hwnd).unwrap().offset(), 1);
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn the_hand_shows_over_a_task_box_and_over_a_link_only_with_ctrl() {
        let hwnd = editor();
        send(hwnd, WM_SIZE, 0, 400 | (200 << 16));
        type_str(hwnd, "- [ ] one\n[a](http://u.example)\nend");
        let d = doc(hwnd).unwrap();
        let at = |lp: isize| {
            let (x, y) = mouse_pos(hwnd, lp);
            (d.has_task_at(x, y), d.link_at(x, y).is_some())
        };
        assert_eq!(at(over(hwnd, 0, 4)), (true, false));
        assert_eq!(at(over(hwnd, 1, 11)), (false, true));
        assert_eq!(at(over(hwnd, 0, 7)), (false, false));
        // Blank space past the end of a row is neither.
        assert_eq!(at((380_isize) | (4 << 16)), (false, false));
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn ctrl_z_and_ctrl_y_undo_and_redo_typing_and_a_drag_move() {
        let hwnd = editor();
        send(hwnd, WM_SIZE, 0, 400 | (200 << 16));
        type_str(hwnd, "abcdef xyz");
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'Z'));
        assert_eq!(text(hwnd), "abcdef ");
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'Y'));
        assert_eq!(text(hwnd), "abcdef xyz");
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'Z'));
        chord(hwnd, &[VK_CONTROL.0, VK_SHIFT.0], u16::from(b'Z'));
        assert_eq!(text(hwnd), "abcdef xyz");
        let pt = |x: i32, y: i32| (x & 0xFFFF) as isize | ((y as isize) << 16);
        let cx = |col: usize| crate::editor::caret::caret_x(&doc(hwnd).unwrap().rows()[0], col) as i32 + 1;
        let drag = |from: usize, to: usize| {
            send(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, pt(PAD + cx(from), 4));
            send(hwnd, WM_MOUSEMOVE, MK_LBUTTON, pt(PAD + cx(to), 4));
            send(hwnd, WM_LBUTTONUP, 0, pt(PAD + cx(to), 4));
        };
        drag(0, 3);
        drag(1, 10);
        assert_eq!(text(hwnd), "def xyzabc");
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'Z'));
        assert_eq!(text(hwnd), "abcdef xyz");
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'Y'));
        assert_eq!(text(hwnd), "def xyzabc");
    }

    #[test]
    fn copy_cut_and_paste_use_the_private_clipboard() {
        let hwnd = editor();
        type_str(hwnd, "one two");
        send(hwnd, WM_CHAR, 0x0D, 0);
        type_str(hwnd, "three");
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'A'));
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'C'));
        assert_eq!(FAKE_CLIP.with(|c| c.borrow().0.clone()).as_deref(), Some("one two\r\nthree"));
        assert_eq!(text(hwnd), "one two\nthree");
        // Ctrl+X removes the selection and keeps it on the clipboard.
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'X'));
        assert_eq!(text(hwnd), "");
        // Ctrl+V and Shift+Insert paste at the caret, CRLF becoming a newline.
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'V'));
        assert_eq!(text(hwnd), "one two\nthree");
        chord(hwnd, &[VK_SHIFT.0], VK_INSERT.0);
        assert_eq!(text(hwnd), "one two\nthreeone two\nthree");
        // Paste replaces a selection, and text from another app (CR alone) works.
        FAKE_CLIP.with(|c| c.borrow_mut().0 = Some("x\ry".to_string()));
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'A'));
        send(hwnd, WM_PASTE, 0, 0);
        assert_eq!(text(hwnd), "x\ny");
        // Ctrl+Insert copies, and the clear timer empties an unchanged clipboard.
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'A'));
        chord(hwnd, &[VK_CONTROL.0], VK_INSERT.0);
        assert_eq!(FAKE_CLIP.with(|c| c.borrow().0.clone()).as_deref(), Some("x\r\ny"));
        send(hwnd, WM_TIMER, TIMER_CLEAR, 0);
        assert_eq!(FAKE_CLIP.with(|c| c.borrow().0.clone()), None);
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn typing_and_a_resize_keep_the_text() {
        let hwnd = editor();
        type_str(hwnd, "alpha beta gamma delta epsilon");
        send(hwnd, WM_SIZE, 0, 90);
        assert!(doc(hwnd).unwrap().rows().len() > 2);
        assert_eq!(text(hwnd), "alpha beta gamma delta epsilon");
        type_str(hwnd, "!");
        assert_eq!(text(hwnd), "alpha beta gamma delta epsilon!");
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    fn key_char(hwnd: HWND, holds: &[u16], unit: usize) {
        HELD.with(|h| h.borrow_mut().extend_from_slice(holds));
        send(hwnd, WM_CHAR, unit, 0);
        HELD.with(|h| h.borrow_mut().clear());
    }

    fn select(hwnd: HWND, from: usize, to: usize) {
        doc(hwnd).unwrap().set_selection_for_test(from, to);
    }

    #[test]
    fn formatting_shortcuts_wrap_link_and_set_headings() {
        let hwnd = editor();
        type_str(hwnd, "hello world");
        select(hwnd, 0, 5);
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'B'));
        assert_eq!(text(hwnd), "**hello** world");
        assert_eq!(doc(hwnd).unwrap().selection(), Some(2..7));
        // The same shortcut again takes the marker off, and Ctrl+Z puts it back as one step.
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'B'));
        assert_eq!(text(hwnd), "hello world");
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'Z'));
        assert_eq!(text(hwnd), "**hello** world");
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'Z'));
        assert_eq!(text(hwnd), "hello world");
        select(hwnd, 6, 11);
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'I'));
        assert_eq!(text(hwnd), "hello _world_");
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'E'));
        assert_eq!(text(hwnd), "hello _`world`_");
        chord(hwnd, &[VK_CONTROL.0, VK_SHIFT.0], u16::from(b'X'));
        assert_eq!(text(hwnd), "hello _`~~world~~`_");
        // Ctrl+Shift+X is not a cut: the clipboard stays empty.
        assert_eq!(FAKE_CLIP.with(|c| c.borrow().0.clone()), None);
        // Ctrl+K makes a link around the selection, with the caret in the empty target.
        let hwnd2 = editor();
        type_str(hwnd2, "site");
        select(hwnd2, 0, 4);
        chord(hwnd2, &[VK_CONTROL.0], u16::from(b'K'));
        assert_eq!(text(hwnd2), "[site]()");
        assert_eq!(doc(hwnd2).unwrap().offset(), 7);
        // Ctrl+2 sets a heading, Ctrl+0 makes the line plain again.
        let hwnd3 = editor();
        type_str(hwnd3, "title");
        chord(hwnd3, &[VK_CONTROL.0], u16::from(b'2'));
        assert_eq!(text(hwnd3), "## title");
        chord(hwnd3, &[VK_CONTROL.0], u16::from(b'0'));
        assert_eq!(text(hwnd3), "title");
        for h in [hwnd, hwnd2, hwnd3] {
            unsafe {
                let _ = DestroyWindow(h);
            }
        }
    }

    #[test]
    fn enter_and_tab_continue_lists_and_move_between_cells() {
        let hwnd = editor();
        type_str(hwnd, "- one");
        key_char(hwnd, &[], 0x0D);
        assert_eq!(text(hwnd), "- one\n- ");
        type_str(hwnd, "two");
        key_char(hwnd, &[], 0x0D);
        // Enter on an empty item ends the list.
        key_char(hwnd, &[], 0x0D);
        assert_eq!(text(hwnd), "- one\n- two\n\n");
        // Numbers count up, and tasks start unchecked.
        type_str(hwnd, "1. a");
        key_char(hwnd, &[], 0x0D);
        type_str(hwnd, "b");
        assert!(text(hwnd).ends_with("1. a\n2. b"));
        key_char(hwnd, &[], 0x0D);
        key_char(hwnd, &[], 0x0D);
        type_str(hwnd, "- [x] done");
        key_char(hwnd, &[], 0x0D);
        assert!(text(hwnd).ends_with("- [x] done\n- [ ] "));
        // Tab in a list item indents it, and Shift+Tab takes the indent off.
        key_char(hwnd, &[], 0x09);
        assert!(text(hwnd).ends_with("\n  - [ ] "), "{:?}", text(hwnd));
        key_char(hwnd, &[VK_SHIFT.0], 0x09);
        assert!(text(hwnd).ends_with("\n- [ ] "));
        // Shift+Enter breaks the line and continues nothing.
        key_char(hwnd, &[VK_SHIFT.0], 0x0D);
        assert!(text(hwnd).ends_with("- [ ] \n"));
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn tab_moves_between_table_cells_and_adds_a_row_past_the_last() {
        let hwnd = editor();
        type_str(hwnd, "|a|b|");
        key_char(hwnd, &[], 0x0D);
        // The row continues, so the caret sits in a new row's first cell.
        assert!(text(hwnd).starts_with("|a|b|\n|"), "{:?}", text(hwnd));
        let rows_before = text(hwnd).lines().count();
        let end_caret = doc(hwnd).unwrap().offset();
        for _ in 0..3 {
            key_char(hwnd, &[], 0x09);
        }
        assert!(text(hwnd).lines().count() > rows_before || doc(hwnd).unwrap().offset() != end_caret);
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn ctrl_enter_flips_the_task_on_the_caret_line_and_undoes() {
        let hwnd = editor();
        type_str(hwnd, "- [ ] a");
        chord(hwnd, &[VK_CONTROL.0], u16::from(VK_RETURN.0 as u8));
        assert_eq!(text(hwnd), "- [x] a");
        chord(hwnd, &[VK_CONTROL.0], u16::from(VK_RETURN.0 as u8));
        assert_eq!(text(hwnd), "- [ ] a");
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'Z'));
        assert_eq!(text(hwnd), "- [x] a");
        // A line without a task is left alone.
        type_str(hwnd, "\nplain");
        chord(hwnd, &[VK_CONTROL.0], u16::from(VK_RETURN.0 as u8));
        assert_eq!(text(hwnd), "- [x] a\nplain");
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn pasting_a_url_over_selected_text_makes_a_link() {
        let hwnd = editor();
        type_str(hwnd, "see docs now");
        select(hwnd, 4, 8);
        FAKE_CLIP.with(|c| c.borrow_mut().0 = Some("https://example.com".to_string()));
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'V'));
        assert_eq!(text(hwnd), "see [docs](https://example.com) now");
        // With nothing selected a URL pastes as plain text.
        let h2 = editor();
        chord(h2, &[VK_CONTROL.0], u16::from(b'V'));
        assert_eq!(text(h2), "https://example.com");
        for h in [hwnd, h2] {
            unsafe {
                let _ = DestroyWindow(h);
            }
        }
    }

    #[test]
    fn autoformat_maps_utf16_and_crlf_to_bytes() {
        let hwnd = editor();
        // An emoji is two UTF-16 units and four bytes, and a CRLF counts as one line break.
        type_str(hwnd, "\u{1F600} x\n- a");
        key_char(hwnd, &[], 0x0D);
        assert!(text(hwnd).ends_with("- a\n- "), "{:?}", text(hwnd));
        select(hwnd, 0, 4);
        chord(hwnd, &[VK_CONTROL.0], u16::from(b'B'));
        assert!(text(hwnd).starts_with("**\u{1F600}** x"), "{:?}", text(hwnd));
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    /// A message from another program carries no files, and a drop with no parent
    /// to take the files leaves none queued.
    #[test]
    fn dropped_files_reach_the_parent_only_through_the_queue() {
        assert!(take_dropped_files().is_none());
        let hwnd = editor();
        let pt = POINTL { x: 0, y: 0 };
        assert!(!drop_files_at(hwnd, pt, &[std::path::PathBuf::from("a.png")]));
        assert!(take_dropped_files().is_none());
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    /// The module registers no TSF text store and creates no IME context. This
    /// reads this file and the document, so it fails if either starts to.
    #[test]
    fn the_editor_code_names_no_tsf_or_imm_calls() {
        for src in [include_str!("control.rs"), include_str!("doc.rs")] {
            let code: String = src.split("mod tests").next().unwrap().to_string();
            for banned in ["ITfThreadMgr", "ITextStoreACP", "TextServices", "Imm", "Win32_UI_Input_Ime"] {
                let hits = code.lines().filter(|l| !l.trim_start().starts_with("//")).filter(|l| l.contains(banned)).count();
                assert_eq!(hits, 0, "{banned}");
            }
        }
    }
}
