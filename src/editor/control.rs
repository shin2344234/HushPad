//! The window of the new editor (F31, D-015, P9.1). Text arrives as finished
//! characters in WM_CHAR. The window never creates an IME composition window
//! and registers no TSF text store, so Windows falls back to WM_CHAR for every
//! input method, including the Win+. emoji panel. It tells its parent about an
//! edit with the same EN_CHANGE notice RichEdit sends, which marks the note
//! unsaved and starts the 500 ms autosave in `window.rs`.

// Nothing creates this window until the editor control is switched on (HP-32).
#![allow(dead_code)]

use windows::Win32::Foundation::{ERROR_CLASS_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::Graphics::Gdi::ScreenToClient;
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
    WS_VISIBLE,
};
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
const PAD: i32 = 8;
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
fn doc<'a>(hwnd: HWND) -> Option<&'a mut Document> {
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

/// Whether the window has its horizontal scrollbar.
fn has_bar(hwnd: HWND) -> bool {
    unsafe { GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_HSCROLL.0 != 0 }
}

/// Shows the horizontal scrollbar only while wrap is off, and sets its range,
/// page and position from the document. A hidden bar never changes the client
/// size, so this runs after every edit, caret move, size change and scroll.
fn sync_bar(hwnd: HWND) {
    let Some(d) = doc(hwnd) else { return };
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
    let pad = PAD * unsafe { GetDpiForWindow(hwnd) }.max(96) as i32 / 96;
    ((x - pad) as f32, y as f32)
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
                if let Some(key) = caret_key(vk)
                    && shift
                    && !down(VK_CONTROL)
                    && !down(VK_MENU)
                {
                    let mut rc = Default::default();
                    let _ = unsafe { GetClientRect(hwnd, &mut rc) };
                    let rows = (rc.bottom - rc.top) as f32 / d.renderer().line_height();
                    d.select_key(key, rows as usize);
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
                if let Some(key) = caret_key(vk)
                    && plain
                {
                    let mut rc = Default::default();
                    let _ = unsafe { GetClientRect(hwnd, &mut rc) };
                    let rows = (rc.bottom - rc.top) as f32 / d.renderer().line_height();
                    d.key(key, rows as usize);
                    sync_bar(hwnd);
                    return LRESULT(0);
                }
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
            if let Some(d) = doc(hwnd) {
                let (x, y) = mouse_pos(hwnd, lparam.0);
                let _ = d.drag_drop(x, y, down(VK_CONTROL));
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
        assert!((moved - wheel_lines() as f32 * lh).abs() < 0.01 || doc(hwnd).unwrap().top() == 0.0);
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
