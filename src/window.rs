use std::cell::Cell;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateFontW, CreateSolidBrush,
    DEFAULT_CHARSET, DT_LEFT, DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW, EndPaint,
    FW_SEMIBOLD, FillRect, GetMonitorInfoW, HBRUSH, HFONT, InvalidateRect,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, OUT_DEFAULT_PRECIS, PAINTSTRUCT,
    SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, SetFocus, UnregisterHotKey, VK_N,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect,
    GetCursorPos, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTCLIENT,
    HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, IDC_ARROW, IsWindowVisible, LoadCursorW,
    MB_ICONERROR, MB_ICONWARNING, MB_OK, MINMAXINFO, MessageBoxW, MoveWindow, PostQuitMessage,
    RegisterClassExW, RegisterWindowMessageW, SW_HIDE, SW_SHOW, SWP_NOACTIVATE, SWP_NOSIZE,
    SWP_NOZORDER, SetForegroundWindow, SetWindowPos, ShowWindow, WA_INACTIVE,
    WM_ACTIVATE, WM_APP, WM_CLOSE, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND,
    WM_GETMINMAXINFO, WM_HOTKEY, WM_LBUTTONUP, WM_NCCALCSIZE, WM_NCHITTEST, WM_PAINT,
    WM_RBUTTONUP, WM_SETFOCUS, WM_SIZE, WNDCLASSEXW, WS_EX_TOOLWINDOW, WS_POPUP, WS_THICKFRAME,
};
use windows::core::{PCWSTR, w};

use crate::{editor, tray};

pub const CLASS_NAME: PCWSTR = w!("NoteMaster.Main");
pub const WM_SHOW_REQUEST: u32 = WM_APP + 2;
const WM_TRAY: u32 = WM_APP + 1;
const HOTKEY_TOGGLE: i32 = 1;

// COLORREF is 0x00BBGGRR.
pub const BG: COLORREF = COLORREF(0x0022_1F1E);
pub const TEXT: COLORREF = COLORREF(0x00DE_DDDC);
const MUTED: COLORREF = COLORREF(0x0085_7E7A);
const BORDER: COLORREF = COLORREF(0x0042_3D3A);

// Sizes in pixels at 96 DPI.
const DEFAULT_W: i32 = 760;
const DEFAULT_H: i32 = 540;
const MIN_W: i32 = 320;
const MIN_H: i32 = 200;
const STRIP_H: i32 = 36;
const PAD: i32 = 14;
const GRIP: i32 = 6;
const TITLE_PT: i32 = 9;

struct State {
    hwnd: Cell<HWND>,
    edit: Cell<HWND>,
    bg_brush: Cell<HBRUSH>,
    title_font: Cell<HFONT>,
    placed: Cell<bool>,
    taskbar_created: Cell<u32>,
}

thread_local! {
    static STATE: State = State {
        hwnd: Cell::new(HWND::default()),
        edit: Cell::new(HWND::default()),
        bg_brush: Cell::new(HBRUSH::default()),
        title_font: Cell::new(HFONT::default()),
        placed: Cell::new(false),
        taskbar_created: Cell::new(0),
    };
}

fn scale(px: i32, dpi: u32) -> i32 {
    px * dpi as i32 / 96
}

fn dpi_of(hwnd: HWND) -> u32 {
    match unsafe { GetDpiForWindow(hwnd) } {
        0 => 96,
        d => d,
    }
}

pub fn fatal(text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(None, PCWSTR(wide.as_ptr()), w!("Note Master"), MB_OK | MB_ICONERROR);
    }
}

pub fn create() -> Option<HWND> {
    unsafe {
        let instance = GetModuleHandleW(None).ok()?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            hInstance: instance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        if RegisterClassExW(&class) == 0 {
            return None;
        }

        STATE.with(|s| {
            s.bg_brush.set(CreateSolidBrush(BG));
            s.taskbar_created.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        });

        // WS_THICKFRAME keeps the DWM shadow and edge resizing. WM_NCCALCSIZE
        // then removes the visible frame so the window is borderless.
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            CLASS_NAME,
            w!("Note Master"),
            WS_POPUP | WS_THICKFRAME,
            0,
            0,
            DEFAULT_W,
            DEFAULT_H,
            None,
            None,
            Some(instance.into()),
            None,
        )
        .ok()?;
        STATE.with(|s| s.hwnd.set(hwnd));

        let corner = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as _,
            size_of_val(&corner) as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &BORDER as *const _ as _,
            size_of::<COLORREF>() as u32,
        );

        let edit = editor::create(hwnd)?;
        STATE.with(|s| s.edit.set(edit));
        update_font(hwnd);
        layout(hwnd);

        tray::add(hwnd, WM_TRAY);
        if RegisterHotKey(Some(hwnd), HOTKEY_TOGGLE, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_N.0 as u32)
            .is_err()
        {
            MessageBoxW(
                Some(hwnd),
                w!("Ctrl+Alt+N is already taken by another app. Use the tray icon to open Note Master."),
                w!("Note Master"),
                MB_OK | MB_ICONWARNING,
            );
        }
        Some(hwnd)
    }
}

fn update_font(hwnd: HWND) {
    let dpi = dpi_of(hwnd);
    unsafe {
        let font = CreateFontW(
            -(TITLE_PT * dpi as i32 / 72),
            0,
            0,
            0,
            FW_SEMIBOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            w!("Segoe UI"),
        );
        let old = STATE.with(|s| s.title_font.replace(font));
        if !old.is_invalid() {
            let _ = DeleteObject(old.into());
        }
    }
}

fn layout(hwnd: HWND) {
    let dpi = dpi_of(hwnd);
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
        let edit = STATE.with(|s| s.edit.get());
        let pad = scale(PAD, dpi);
        let top = scale(STRIP_H, dpi);
        let _ = MoveWindow(
            edit,
            pad,
            top,
            (rc.right - pad * 2).max(0),
            (rc.bottom - top - pad).max(0),
            true,
        );
    }
}

/// Centers the window on the monitor under the mouse, sized for that monitor's DPI.
fn place(hwnd: HWND) {
    unsafe {
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let monitor = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return;
        }
        let work = info.rcWork;
        let cx = (work.left + work.right) / 2;
        let cy = (work.top + work.bottom) / 2;
        // Move first so the window picks up the target monitor's DPI, then size it.
        let _ = SetWindowPos(hwnd, None, cx, cy, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        let dpi = dpi_of(hwnd);
        let w = scale(DEFAULT_W, dpi);
        let h = scale(DEFAULT_H, dpi);
        let _ = SetWindowPos(hwnd, None, cx - w / 2, cy - h / 2, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

pub fn show(hwnd: HWND) {
    STATE.with(|s| {
        if !s.placed.replace(true) {
            place(hwnd);
        }
    });
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(STATE.with(|s| s.edit.get())));
    }
}

pub fn hide() {
    let hwnd = STATE.with(|s| s.hwnd.get());
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}

fn toggle(hwnd: HWND) {
    if unsafe { IsWindowVisible(hwnd) }.as_bool() {
        hide();
    } else {
        show(hwnd);
    }
}

fn hit_test(hwnd: HWND, lparam: LPARAM) -> LRESULT {
    let x = (lparam.0 & 0xFFFF) as i16 as i32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
    let mut rc = RECT::default();
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut rc);
    }
    let grip = scale(GRIP, dpi_of(hwnd));
    let left = x < rc.left + grip;
    let right = x >= rc.right - grip;
    let top = y < rc.top + grip;
    let bottom = y >= rc.bottom - grip;
    let code = match (left, right, top, bottom) {
        (true, _, true, _) => HTTOPLEFT,
        (_, true, true, _) => HTTOPRIGHT,
        (true, _, _, true) => HTBOTTOMLEFT,
        (_, true, _, true) => HTBOTTOMRIGHT,
        (true, ..) => HTLEFT,
        (_, true, ..) => HTRIGHT,
        (_, _, true, _) => HTTOP,
        (.., true) => HTBOTTOM,
        _ if y < rc.top + scale(STRIP_H, dpi_of(hwnd)) => HTCAPTION,
        _ => HTCLIENT,
    };
    LRESULT(code as isize)
}

fn paint(hwnd: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        let (brush, font) = STATE.with(|s| (s.bg_brush.get(), s.title_font.get()));
        FillRect(hdc, &rc, brush);

        let dpi = dpi_of(hwnd);
        let mut strip = RECT {
            left: scale(PAD, dpi),
            top: 0,
            right: rc.right - scale(PAD, dpi),
            bottom: scale(STRIP_H, dpi),
        };
        let old = SelectObject(hdc, font.into());
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, MUTED);
        let mut title: Vec<u16> = "Note Master".encode_utf16().collect();
        DrawTextW(hdc, &mut title, &mut strip, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        SelectObject(hdc, old);
        let _ = EndPaint(hwnd, &ps);
    }
}

fn shutdown(hwnd: HWND) {
    unsafe {
        let _ = UnregisterHotKey(Some(hwnd), HOTKEY_TOGGLE);
        tray::remove(hwnd);
        STATE.with(|s| {
            let _ = DeleteObject(s.bg_brush.get().into());
            let _ = DeleteObject(s.title_font.get().into());
        });
        PostQuitMessage(0);
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_NCCALCSIZE if wparam.0 != 0 => return LRESULT(0),
        WM_NCHITTEST => return hit_test(hwnd, lparam),
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            paint(hwnd);
            return LRESULT(0);
        }
        WM_SIZE => {
            layout(hwnd);
            return LRESULT(0);
        }
        WM_GETMINMAXINFO => {
            let dpi = dpi_of(hwnd);
            let info = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
            info.ptMinTrackSize = POINT {
                x: scale(MIN_W, dpi),
                y: scale(MIN_H, dpi),
            };
            return LRESULT(0);
        }
        WM_DPICHANGED => {
            let suggested = unsafe { &*(lparam.0 as *const RECT) };
            update_font(hwnd);
            unsafe {
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                let _ = InvalidateRect(Some(hwnd), None, true);
            }
            return LRESULT(0);
        }
        WM_ACTIVATE | WM_SETFOCUS => {
            let active = msg == WM_SETFOCUS || (wparam.0 & 0xFFFF) as u32 != WA_INACTIVE;
            if active {
                unsafe {
                    let _ = SetFocus(Some(STATE.with(|s| s.edit.get())));
                }
            }
            return LRESULT(0);
        }
        WM_HOTKEY if wparam.0 as i32 == HOTKEY_TOGGLE => {
            toggle(hwnd);
            return LRESULT(0);
        }
        WM_SHOW_REQUEST => {
            show(hwnd);
            return LRESULT(0);
        }
        WM_TRAY => {
            match (lparam.0 & 0xFFFF) as u32 {
                WM_LBUTTONUP => toggle(hwnd),
                WM_RBUTTONUP => match tray::menu(hwnd) {
                    tray::CMD_TOGGLE => toggle(hwnd),
                    tray::CMD_EXIT => unsafe {
                        let _ = DestroyWindow(hwnd);
                    },
                    _ => {}
                },
                _ => {}
            }
            return LRESULT(0);
        }
        // Closing the popup hides it. Exit lives in the tray menu.
        WM_CLOSE => {
            hide();
            return LRESULT(0);
        }
        WM_DESTROY => {
            shutdown(hwnd);
            return LRESULT(0);
        }
        _ => {
            let taskbar_created = STATE.with(|s| s.taskbar_created.get());
            if msg == taskbar_created && msg != 0 {
                // Explorer restarted and dropped every tray icon.
                tray::add(hwnd, WM_TRAY);
                return LRESULT(0);
            }
        }
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
