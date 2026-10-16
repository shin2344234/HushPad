use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::RichEdit::{
    CFM_COLOR, CFM_FACE, CFM_SIZE, CHARFORMAT2W, CHARFORMATW, EM_EXLIMITTEXT, EM_PASTESPECIAL,
    EM_SETBKGNDCOLOR, EM_SETCHARFORMAT, EM_SETTARGETDEVICE, MSFTEDIT_CLASS, SCF_ALL, SCF_DEFAULT,
};
use windows::Win32::UI::Controls::SetWindowTheme;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_ESCAPE, VK_INSERT, VK_SHIFT};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, ES_AUTOVSCROLL, ES_MULTILINE, ES_WANTRETURN, SendMessageW, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_CHAR, WM_KEYDOWN, WM_PASTE, WS_CHILD, WS_VISIBLE, WS_VSCROLL,
};
use windows::core::w;

use crate::window;

const CF_UNICODETEXT: usize = 13;
const MAX_CHARS: isize = 16 * 1024 * 1024;
// 11 pt in twips.
const FONT_TWIPS: i32 = 220;

pub fn create(parent: HWND) -> Option<HWND> {
    unsafe {
        let instance = GetModuleHandleW(None).ok()?;
        let style = WS_CHILD
            | WS_VISIBLE
            | WS_VSCROLL
            | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32);
        let edit = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            MSFTEDIT_CLASS,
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
        .ok()?;

        SendMessageW(edit, EM_EXLIMITTEXT, Some(WPARAM(0)), Some(LPARAM(MAX_CHARS)));
        SendMessageW(edit, EM_SETBKGNDCOLOR, Some(WPARAM(0)), Some(LPARAM(window::BG.0 as isize)));
        // A null target device wraps lines at the control's width.
        SendMessageW(edit, EM_SETTARGETDEVICE, Some(WPARAM(0)), Some(LPARAM(0)));
        set_default_format(edit);
        let _ = SetWindowTheme(edit, w!("DarkMode_Explorer"), None);
        let _ = SetWindowSubclass(edit, Some(edit_proc), 1, 0);
        Some(edit)
    }
}

fn set_default_format(edit: HWND) {
    let mut face = [0u16; 32];
    for (dst, src) in face.iter_mut().zip("Segoe UI".encode_utf16()) {
        *dst = src;
    }
    let cf = CHARFORMAT2W {
        Base: CHARFORMATW {
            cbSize: size_of::<CHARFORMAT2W>() as u32,
            dwMask: CFM_COLOR | CFM_FACE | CFM_SIZE,
            yHeight: FONT_TWIPS,
            crTextColor: window::TEXT,
            szFaceName: face,
            ..Default::default()
        },
        ..Default::default()
    };
    let ptr = LPARAM(&cf as *const _ as isize);
    unsafe {
        SendMessageW(edit, EM_SETCHARFORMAT, Some(WPARAM(SCF_DEFAULT as usize)), Some(ptr));
        SendMessageW(edit, EM_SETCHARFORMAT, Some(WPARAM(SCF_ALL as usize)), Some(ptr));
    }
}

/// Pastes clipboard text only, so rich text from browsers and Word arrives unformatted.
fn paste_plain(edit: HWND) {
    unsafe {
        SendMessageW(edit, EM_PASTESPECIAL, Some(WPARAM(CF_UNICODETEXT)), Some(LPARAM(0)));
    }
}

fn key_down(vk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(vk.0 as i32) < 0 }
}

unsafe extern "system" fn edit_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match msg {
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            if vk == VK_ESCAPE.0 {
                window::hide();
                return LRESULT(0);
            }
            let ctrl_v = key_down(VK_CONTROL) && vk == u16::from(b'V');
            let shift_insert = key_down(VK_SHIFT) && vk == VK_INSERT.0;
            if ctrl_v || shift_insert {
                paste_plain(hwnd);
                return LRESULT(0);
            }
        }
        // Ctrl+V and Esc also arrive as control characters. Drop them.
        WM_CHAR if wparam.0 == 0x16 || wparam.0 == 0x1B => return LRESULT(0),
        WM_PASTE => {
            paste_plain(hwnd);
            return LRESULT(0);
        }
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}
