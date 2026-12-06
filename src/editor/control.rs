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
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_HOME, VK_LEFT, VK_MENU, VK_NEXT, VK_PRIOR, VK_RIGHT,
    VK_SHIFT, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GWLP_USERDATA, GetClientRect, GetWindowLongPtrW, HMENU, HWND_MESSAGE,
    RegisterClassExW, SPI_GETWHEELSCROLLLINES, SendMessageW, SystemParametersInfoW, SetWindowLongPtrW, WINDOW_EX_STYLE, WM_CHAR, WM_COMMAND, WM_IME_CHAR, WM_IME_ENDCOMPOSITION,
    WM_IME_SETCONTEXT, WM_IME_STARTCOMPOSITION, WM_KEYDOWN, WM_MOUSEWHEEL, WM_NCDESTROY, WM_SIZE, WNDCLASSEXW, WS_CHILD,
    WS_VISIBLE,
};
use windows::core::{PCWSTR, w};

use super::caret::CaretKey;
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

fn down(vk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(i32::from(vk.0)) < 0 }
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
                    let _ = d.char(wparam.0 as u16);
                }
            }
            return LRESULT(0);
        }
        WM_KEYDOWN => {
            if let Some(d) = doc(hwnd) {
                let vk = wparam.0 as u16;
                let plain = !(down(VK_CONTROL) || down(VK_MENU) || down(VK_SHIFT));
                if vk == VK_DELETE.0 && plain {
                    let _ = d.delete();
                    return LRESULT(0);
                }
                if let Some(key) = caret_key(vk)
                    && plain
                {
                    let mut rc = Default::default();
                    let _ = unsafe { GetClientRect(hwnd, &mut rc) };
                    let rows = (rc.bottom - rc.top) as f32 / d.renderer().line_height();
                    d.key(key, rows as usize);
                    return LRESULT(0);
                }
            }
        }
        WM_MOUSEWHEEL => {
            if let Some(d) = doc(hwnd) {
                d.wheel(wheel_delta(wparam.0), wheel_lines());
            }
            return LRESULT(0);
        }
        WM_SIZE => {
            if let Some(d) = doc(hwnd) {
                d.set_view_height(((lparam.0 >> 16) & 0xFFFF) as f32);
                let client_width = (lparam.0 & 0xFFFF) as i32;
                let _ = d.resize(text_width_of(client_width, unsafe { GetDpiForWindow(hwnd) }.max(96)));
            }
            return LRESULT(0);
        }
        // No composition window: the start and end of a composition do nothing.
        WM_IME_STARTCOMPOSITION | WM_IME_ENDCOMPOSITION => return LRESULT(0),
        WM_IME_SETCONTEXT => {
            return unsafe { DefWindowProcW(hwnd, msg, wparam, LPARAM(ime_flags(lparam.0))) };
        }
        WM_NCDESTROY => {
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
