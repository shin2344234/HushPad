use std::cell::{Cell, RefCell};

use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateCompatibleBitmap,
    CreateCompatibleDC, CreateFontW, CreateSolidBrush, DEFAULT_CHARSET, DT_LEFT, DT_NOPREFIX,
    DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, EndPaint, FW_NORMAL, FW_SEMIBOLD,
    FillRect, GetDC, GetMonitorInfoW, HBRUSH, HDC, HFONT, InvalidateRect, ReleaseDC, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    GetTextFaceW, ClientToScreen, MonitorFromPoint, MonitorFromWindow, OUT_DEFAULT_PRECIS, PAINTSTRUCT, SRCCOPY, SelectObject, SetBkColor, SetBkMode,
    SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentProcessId, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    WTS_CONSOLE_DISCONNECT, WTS_REMOTE_DISCONNECT, WTS_SESSION_LOCK, WTS_SESSION_LOGOFF,
};
use windows::Win32::UI::Controls::{
    ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx, TOOLTIPS_CLASSW, TTF_SUBCLASS,
    TTM_ADDTOOLW, TTM_NEWTOOLRECTW, TTM_UPDATETIPTEXTW, TTS_ALWAYSTIP, TTS_NOPREFIX, TTTOOLINFOW,
};
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, GetKeyState, HOT_KEY_MODIFIERS, VK_F11, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, VK_OEM_COMMA, RegisterHotKey, ReleaseCapture, SetCapture, SetFocus,
    TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, UnregisterHotKey, VIRTUAL_KEY, VK_CONTROL, VK_DOWN, VK_ESCAPE, VK_F3,
    VK_NEXT, VK_PRIOR, VK_RETURN, VK_SHIFT, VK_TAB, VK_UP,
};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, CS_HREDRAW, CS_VREDRAW, CreateWindowExW, DefWindowProcW, DestroyWindow, ES_AUTOHSCROLL,
    GetClientRect, GetCursorPos, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, GetWindowTextLengthW, GetWindowTextW, HTBOTTOM,
    HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT,
    IDC_ARROW, IDYES, IsChild, IsWindowVisible, KillTimer, LoadCursorW, MB_ICONERROR, MB_ICONWARNING, PostMessageW,
    MB_OK, MB_YESNO, MB_YESNOCANCEL, MB_ICONQUESTION, MB_DEFBUTTON1, IDNO, MINMAXINFO, MessageBoxW, MoveWindow, PostQuitMessage, RegisterClassExW,
    RegisterWindowMessageW, SW_HIDE, SW_SHOW, SW_SHOWNORMAL, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SendMessageW, SetForegroundWindow, SetTimer, SetWindowPos, ShowWindow, WA_INACTIVE, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_ACTIVATE, WM_APP, WM_CHAR, WM_CLOSE, WM_COMMAND, WM_CTLCOLOREDIT, WM_CTLCOLORSTATIC, WM_DESTROY, WM_NOTIFY,
    WM_DPICHANGED, WM_ERASEBKGND, WM_GETMINMAXINFO, WM_HOTKEY, WM_KEYDOWN, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCACTIVATE, WM_NCCALCSIZE, WM_NCHITTEST,
    WM_NCLBUTTONDBLCLK, WM_EXITSIZEMOVE, WM_PAINT, WM_RBUTTONUP, WM_SETFOCUS, WM_SETFONT, WM_SIZE,
    WM_TIMER, WNDCLASSEXW, WS_CHILD, WS_CLIPCHILDREN, WS_EX_TOOLWINDOW, WS_POPUP, WS_THICKFRAME, AppendMenuW, CreatePopupMenu, DestroyMenu, ES_PASSWORD, MF_GRAYED, MF_SEPARATOR,
    MF_STRING, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, MF_CHECKED, SetWindowDisplayAffinity,
    WDA_EXCLUDEFROMCAPTURE, WDA_NONE, WM_SYSKEYDOWN, IsZoomed, NCCALCSIZE_PARAMS, SIZE_MAXIMIZED, SIZE_RESTORED, SM_CXPADDEDBORDER, SM_CXSIZEFRAME, SM_CYSIZEFRAME, SW_MAXIMIZE, SW_RESTORE, WS_CAPTION, WS_MAXIMIZEBOX, WS_SYSMENU, WS_EX_TOPMOST, WindowFromPoint,
    CallNextHookEx, HCBT_ACTIVATE, MESSAGEBOX_RESULT, MESSAGEBOX_STYLE, SetWindowsHookExW, UnhookWindowsHookEx, WH_CBT,
    PBT_APMSUSPEND, WM_POWERBROADCAST, WM_QUERYENDSESSION,
    WM_WTSSESSION_CHANGE, WM_SETTINGCHANGE, WM_SYSCOLORCHANGE, WM_THEMECHANGED,
};
use windows::core::{PCWSTR, PWSTR, w};

use crate::editor::{self, Editor};
use crate::screens::{self, Screen};
use crate::tabs::{self, Geometry, Hit, STRIP_H};
use crate::vault::{Hotkey, Settings, Vault};
use crate::{clipboard, images, tray};

mod export;
mod find_all;
mod library_dialog;
mod library_panel;
mod note_lock;
mod placement;
mod rollback;
mod session;
mod settings;

pub use session::{note_input, start};
#[cfg(debug_assertions)]
pub use session::{start_sample, use_test_vault};

// Debug builds get their own instance lock and window class, so they run
// beside an installed release copy instead of handing off to it.
#[cfg(not(debug_assertions))]
pub const CLASS_NAME: PCWSTR = w!("Hushpad.Main");
#[cfg(not(debug_assertions))]
pub const INSTANCE_LOCK: PCWSTR = w!("Local\\Hushpad.SingleInstance");
#[cfg(debug_assertions)]
pub const CLASS_NAME: PCWSTR = w!("Hushpad.Debug");
#[cfg(debug_assertions)]
pub const INSTANCE_LOCK: PCWSTR = w!("Local\\Hushpad.Debug.SingleInstance");
pub const WM_SHOW_REQUEST: u32 = WM_APP + 2;
const WM_TRAY: u32 = WM_APP + 1;
/// A background job (Argon2, Windows Hello) finished.
const WM_WORK_DONE: u32 = WM_APP + 3;
/// Files were dropped on the editor and some were skipped. lParam owns a boxed
/// `String` with the warning. Posted so the drag source isn't held up by the box.
const WM_SKIP_NOTICE: u32 = WM_APP + 14;
/// Debug builds: lock now, for scripts that check what locking leaves behind.
#[cfg(debug_assertions)]
const WM_DEBUG_LOCK: u32 = WM_APP + 9;
const HOTKEY_TOGGLE: i32 = 1;
const TIMER_FORMAT: usize = 1;
const TIMER_SAVE: usize = 2;
const TIMER_LOCK: usize = 3;
const TIMER_CLIPBOARD: usize = 4;
const FORMAT_DELAY_MS: u32 = 30;
const SAVE_DELAY_MS: u32 = 500;
// F12 and the F31 editor (HP-14): a note saves 500 ms after the last edit. Each edit's
// EN_CHANGE restarts TIMER_SAVE through `schedule_save`, so the delay counts from the last one.
const _: () = assert!(SAVE_DELAY_MS == 500);
/// How long after a failed save the next try runs.
const SAVE_RETRY_MS: u32 = 5000;
/// HIWORD of WM_COMMAND's wParam when an edit control's text changes.
const EN_CHANGE: usize = 0x0300;
const EM_SETSEL: u32 = 0x00B1;
const WM_MOUSELEAVE: u32 = 0x02A3;

// COLORREF is 0x00BBGGRR.
pub const BG: COLORREF = COLORREF(0x0022_1F1E);
pub const TEXT: COLORREF = COLORREF(0x00DE_DDDC);
pub const MUTED: COLORREF = COLORREF(0x0085_7E7A);

// Sizes in pixels at 96 DPI.
const DEFAULT_W: i32 = 760;
const DEFAULT_H: i32 = 540;
const MIN_W: i32 = 320;
const MIN_H: i32 = 200;
const PAD: i32 = 14;
const GRIP: i32 = 6;
const BAR_H: i32 = 36;
const FIELD_W: i32 = 280;
const FIELD_H: i32 = 26;
const FIELD_INSET: i32 = 8;
const UI_PT: i32 = 9;
const FIELD_PT: i32 = 10;
/// Table cells match the editor's 11 pt body text.
const TITLE_PT: i32 = 16;
const DRAG_THRESHOLD: i32 = 4;

/// Win32 handles shared by the window procedure. Plain cells, so reading
/// them never conflicts with the tab state below.
struct Handles {
    hwnd: Cell<HWND>,
    find_edit: Cell<HWND>,
    bg_brush: Cell<HBRUSH>,
    field_brush: Cell<HBRUSH>,
    ui_font: Cell<HFONT>,
    field_font: Cell<HFONT>,
    title_font: Cell<HFONT>,
    /// The lock screen's recovery key field.
    recovery_edit: Cell<HWND>,
    /// A protected note's password field and its confirmation field.
    pw_edit: Cell<HWND>,
    pw_confirm: Cell<HWND>,
    /// Segoe Fluent Icons, for the lock on protected tabs.
    icon_font: Cell<HFONT>,
    /// The clipboard's sequence number after Hushpad's last copy.
    clip_seq: Cell<u32>,
    /// A save is failing, so the red bar shows.
    save_failing: Cell<bool>,
    /// The value of `save_failing` the layout was last built for.
    save_bar_laid_out: Cell<bool>,
    /// Hover text for the strip buttons.
    tooltips: Cell<HWND>,
    /// Where the window was before maximizing, while it's maximized.
    /// Maximized as of the last WM_SIZE, to spot a change.
    zoomed: Cell<bool>,
    last_focus: Cell<HWND>,
    placed: Cell<bool>,
    taskbar_created: Cell<u32>,
    /// GetTickCount64 at the last key press, click or scroll.
    last_input: Cell<u64>,
}

#[derive(Clone, Copy)]
enum Press {
    Tab { index: usize, x: i32, dragging: bool },
    Close(usize),
}

struct App {
    /// Open notes. Empty while locked.
    tabs: Vec<Editor>,
    active: usize,
    hover: Hit,
    press: Option<Press>,
    find_open: bool,
    find_status: String,
    /// Set while the find bar searches every note (Ctrl+Shift+F).
    find_all: Option<find_all::FindAll>,
    /// A note's password panel state: its id and what the panel shows.
    note_panel: Option<(String, screens::Panel)>,
    /// Set while the settings page shows.
    settings_page: Option<settings::Page>,
    /// The unlocked vault. Exactly one of `vault` and `screen` is set once
    /// `start` has run.
    vault: Option<Vault>,
    /// The setup or lock screen.
    screen: Option<Screen>,
    screen_hover: Option<screens::Action>,
    settings: Settings,
    /// Tab order or the active tab changed since the last save.
    order_dirty: bool,
}

thread_local! {
    /// Skip notices waiting to be shown by `WM_SKIP_NOTICE`, oldest first.
    static NOTICES: RefCell<std::collections::VecDeque<String>> = const { RefCell::new(std::collections::VecDeque::new()) };
}

thread_local! {
    static H: Handles = Handles {
        hwnd: Cell::new(HWND::default()),
        find_edit: Cell::new(HWND::default()),
        bg_brush: Cell::new(HBRUSH::default()),
        field_brush: Cell::new(HBRUSH::default()),
        ui_font: Cell::new(HFONT::default()),
        field_font: Cell::new(HFONT::default()),
        title_font: Cell::new(HFONT::default()),
        recovery_edit: Cell::new(HWND::default()),
        pw_edit: Cell::new(HWND::default()),
        pw_confirm: Cell::new(HWND::default()),
        icon_font: Cell::new(HFONT::default()),
        clip_seq: Cell::new(0),
        save_failing: Cell::new(false),
        save_bar_laid_out: Cell::new(false),
        tooltips: Cell::new(HWND::default()),
        zoomed: Cell::new(false),
        last_focus: Cell::new(HWND::default()),
        placed: Cell::new(false),
        taskbar_created: Cell::new(0),
        last_input: Cell::new(0),
    };
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Runs `f` on the tab state. Returns None when the state is already borrowed,
/// which happens when a Win32 call made inside `f` sends a message back here.
fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

fn main_hwnd() -> HWND {
    H.with(|h| h.hwnd.get())
}

pub fn scale(px: i32, dpi: u32) -> i32 {
    px * dpi as i32 / 96
}

fn dpi_of(hwnd: HWND) -> u32 {
    match unsafe { GetDpiForWindow(hwnd) } {
        0 => 96,
        d => d,
    }
}

fn lparam_point(lparam: LPARAM) -> (i32, i32) {
    ((lparam.0 & 0xFFFF) as i16 as i32, ((lparam.0 >> 16) & 0xFFFF) as i16 as i32)
}

pub fn fatal(text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    unsafe {
        capture_box(None, PCWSTR(wide.as_ptr()), w!("Hushpad"), MB_OK | MB_ICONERROR);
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
            hIcon: tray::app_icon(false),
            hIconSm: tray::app_icon(true),
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        if RegisterClassExW(&class) == 0 {
            return None;
        }

        H.with(|h| {
            crate::theme::refresh();
            h.bg_brush.set(CreateSolidBrush(crate::theme::bg()));
            h.field_brush.set(CreateSolidBrush(crate::theme::field_bg()));
            h.taskbar_created.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        });

        // WS_THICKFRAME keeps the DWM shadow and edge resizing. WM_NCCALCSIZE
        // then removes the visible frame so the window is borderless. The
        // caption styles are never drawn, but they make maximize a real one
        // and keep other apps from mistaking the window for a fullscreen game.
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            CLASS_NAME,
            w!("Hushpad"),
            WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_MAXIMIZEBOX | WS_THICKFRAME | WS_CLIPCHILDREN,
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
        H.with(|h| h.hwnd.set(hwnd));
        // CreateWindowExW sizes the frame with a WM_NCCALCSIZE whose wParam is
        // FALSE, which keeps the caption. A window later placed at that same
        // size never gets another, so ask for one now.
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );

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
            &crate::theme::border() as *const _ as _,
            size_of::<COLORREF>() as u32,
        );

        let find_edit = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("EDIT"),
            None,
            WS_CHILD | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            0,
            0,
            0,
            0,
            Some(hwnd),
            None,
            Some(instance.into()),
            None,
        )
        .ok()?;
        let _ = SetWindowSubclass(find_edit, Some(find_proc), 1, 0);
        H.with(|h| h.find_edit.set(find_edit));

        let recovery_edit = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("EDIT"),
            None,
            WS_CHILD | WINDOW_STYLE((ES_AUTOHSCROLL | ES_PASSWORD) as u32),
            0,
            0,
            0,
            0,
            Some(hwnd),
            None,
            Some(instance.into()),
            None,
        )
        .ok()?;
        let _ = SetWindowSubclass(recovery_edit, Some(session::recovery_proc), 1, 0);
        H.with(|h| h.recovery_edit.set(recovery_edit));

        for slot in [0, 1] {
            let edit = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("EDIT"),
                None,
                WS_CHILD | WINDOW_STYLE((ES_AUTOHSCROLL | ES_PASSWORD) as u32),
                0,
                0,
                0,
                0,
                Some(hwnd),
                None,
                Some(instance.into()),
                None,
            )
            .ok()?;
            let _ = SetWindowSubclass(edit, Some(note_lock::field_proc), 1, 0);
            H.with(|h| if slot == 0 { h.pw_edit.set(edit) } else { h.pw_confirm.set(edit) });
        }
        note_lock::init_fields();
        library_panel::create(hwnd, instance);

        APP.with(|a| {
            *a.borrow_mut() = Some(App {
                tabs: Vec::new(),
                active: 0,
                hover: Hit::None,
                press: None,
                find_open: false,
                find_status: String::new(),
                find_all: None,
                note_panel: None,
                settings_page: None,
                vault: None,
                screen: None,
                screen_hover: None,
                settings: Settings::default(),
                order_dirty: false,
            })
        });

        update_fonts(hwnd);
        layout(hwnd);
        session::register(hwnd);

        create_tooltips(hwnd, instance.into());

        // Out of screenshots and screen sharing from the first frame. The
        // vault's settings can turn this off once they're read.
        let _ = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);

        tray::add(hwnd, WM_TRAY);
        // A debug build next to a running release copy finds the hotkey taken.
        if !register_hotkey(hwnd, Hotkey::default()) && !cfg!(debug_assertions) {
            capture_box(
                Some(hwnd),
                w!("Ctrl+Alt+D is already taken by another app. Use the tray icon to open Hushpad."),
                w!("Hushpad"),
                MB_OK | MB_ICONWARNING,
            );
        }
        Some(hwnd)
    }
}

const TIP_SETTINGS: usize = 1;
const TIP_MAXIMIZE: usize = 2;
const TIP_LIBRARY: usize = 3;

/// Hover text naming each strip button and its shortcut.
unsafe fn create_tooltips(hwnd: HWND, instance: HINSTANCE) {
    unsafe {
        let icc = INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_WIN95_CLASSES,
        };
        let _ = InitCommonControlsEx(&icc);
        let Ok(tips) = CreateWindowExW(
            WS_EX_TOPMOST,
            TOOLTIPS_CLASSW,
            None,
            WS_POPUP | WINDOW_STYLE(TTS_ALWAYSTIP | TTS_NOPREFIX),
            0,
            0,
            0,
            0,
            Some(hwnd),
            None,
            Some(instance),
            None,
        ) else {
            return;
        };
        H.with(|h| h.tooltips.set(tips));
        for (id, text) in [
            (TIP_LIBRARY, w!("Library (Ctrl+O)")),
            (TIP_SETTINGS, w!("Settings (Ctrl+,)")),
            (TIP_MAXIMIZE, w!("Maximize (F11)")),
        ] {
            let info = TTTOOLINFOW {
                cbSize: size_of::<TTTOOLINFOW>() as u32,
                uFlags: TTF_SUBCLASS,
                hwnd,
                uId: id,
                lpszText: PWSTR(text.as_ptr() as *mut u16),
                ..Default::default()
            };
            SendMessageW(tips, TTM_ADDTOOLW, None, Some(LPARAM(&info as *const _ as isize)));
        }
    }
}

/// Points each tooltip at its button, or at nothing while the strip is hidden.
fn place_tooltips(hwnd: HWND) {
    let tips = H.with(|h| h.tooltips.get());
    if tips.is_invalid() {
        return;
    }
    let unlocked = with_app(|app| app.screen.is_none()).unwrap_or(false);
    let geo = geometry(hwnd, with_app(|app| app.tabs.len()).unwrap_or(0));
    for (id, button) in [
        (TIP_LIBRARY, tabs::LIBRARY_BUTTON),
        (TIP_SETTINGS, tabs::SETTINGS_BUTTON),
        (TIP_MAXIMIZE, tabs::MAXIMIZE_BUTTON),
    ] {
        let info = TTTOOLINFOW {
            cbSize: size_of::<TTTOOLINFOW>() as u32,
            hwnd,
            uId: id,
            rect: if unlocked { geo.button_rect(button) } else { RECT::default() },
            ..Default::default()
        };
        unsafe {
            SendMessageW(tips, TTM_NEWTOOLRECTW, None, Some(LPARAM(&info as *const _ as isize)));
        }
    }
}

fn is_maximized() -> bool {
    unsafe { IsZoomed(main_hwnd()) }.as_bool()
}

/// Maximizes or restores through Windows' own maximized state, which fits
/// the window to the work area and leaves the taskbar visible. Apps that
/// watch for fullscreen games treat a captionless window resized to fill
/// the screen as one, and a real maximized window as an ordinary app.
fn toggle_maximized(hwnd: HWND) {
    unsafe {
        let _ = ShowWindow(hwnd, if is_maximized() { SW_RESTORE } else { SW_MAXIMIZE });
    }
}

unsafe extern "system" fn repaint_child(child: HWND, _: LPARAM) -> windows::core::BOOL {
    unsafe {
        let _ = InvalidateRect(Some(child), None, false);
    }
    windows::core::BOOL(1)
}

/// Re-reads the Windows high-contrast setting and the system colors, then
/// rebuilds what holds a color: the two brushes and the DWM border.
fn apply_theme(hwnd: HWND) {
    crate::theme::refresh();
    unsafe {
        H.with(|h| {
            for (cell, color) in [(&h.bg_brush, crate::theme::bg()), (&h.field_brush, crate::theme::field_bg())] {
                let old = cell.replace(CreateSolidBrush(color));
                let _ = DeleteObject(windows::Win32::Graphics::Gdi::HGDIOBJ(old.0));
            }
        });
    }
    if !is_maximized() {
        let border = crate::theme::border();
        unsafe {
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, &border as *const _ as _, size_of::<COLORREF>() as u32);
        }
    }
    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
    // Every editor repaints with the new colors, the hidden tabs too.
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::EnumChildWindows(Some(hwnd), Some(repaint_child), LPARAM(0));
    }
    library_panel::apply_theme();
    // The find bar and the lock-screen fields are child controls.
    let (find, recovery, pw, pw2) = H.with(|h| (h.find_edit.get(), h.recovery_edit.get(), h.pw_edit.get(), h.pw_confirm.get()));
    for edit in [find, recovery, pw, pw2, library_panel::search_edit()] {
        if !edit.0.is_null() {
            unsafe {
                let _ = InvalidateRect(Some(edit), None, true);
            }
        }
    }
}

/// Matches the frame and the button's tooltip to a maximize or restore,
/// however it happened: the button, F11, Win+Up, or a drag to the top edge.
/// Maximized drops the rounded corners and the border.
fn on_maximize_changed(hwnd: HWND, maximized: bool) {
    // DWMWA_COLOR_NONE hides the border.
    let (corner, border) = if maximized { (DWMWCP_DONOTROUND, COLORREF(0xFFFF_FFFE)) } else { (DWMWCP_ROUND, crate::theme::border()) };
    unsafe {
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &corner as *const _ as _, size_of_val(&corner) as u32);
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, &border as *const _ as _, size_of::<COLORREF>() as u32);
        let tip = if maximized { w!("Restore (F11)") } else { w!("Maximize (F11)") };
        let info = TTTOOLINFOW {
            cbSize: size_of::<TTTOOLINFOW>() as u32,
            hwnd,
            uId: TIP_MAXIMIZE,
            lpszText: PWSTR(tip.as_ptr() as *mut u16),
            ..Default::default()
        };
        SendMessageW(H.with(|h| h.tooltips.get()), TTM_UPDATETIPTEXTW, None, Some(LPARAM(&info as *const _ as isize)));
    }
    placement::save(hwnd);
}

/// Registers the show-or-hide shortcut in place of the current one.
/// Returns false when another app holds it.
fn register_hotkey(hwnd: HWND, hk: Hotkey) -> bool {
    unsafe {
        let _ = UnregisterHotKey(Some(hwnd), HOTKEY_TOGGLE);
        RegisterHotKey(Some(hwnd), HOTKEY_TOGGLE, HOT_KEY_MODIFIERS(hk.mods) | MOD_NOREPEAT, hk.vk).is_ok()
    }
}

/// Applies the screen capture setting to the window.
fn apply_capture() {
    apply_capture_to(main_hwnd());
}

/// Applies the screen capture setting to any top-level window of ours. When
/// the settings are busy, it hides the window, the safer choice.
fn apply_capture_to(hwnd: HWND) {
    let hide = with_app(|app| app.settings.hide_from_capture).unwrap_or(true);
    unsafe {
        let _ = SetWindowDisplayAffinity(hwnd, if hide { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE });
    }
}

/// CBT hook for `capture_box`: hides each message box as it activates.
unsafe extern "system" fn capture_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HCBT_ACTIVATE as i32 {
        apply_capture_to(HWND(wparam.0 as *mut _));
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// MessageBoxW that follows the "hide from screenshots" setting. A message
/// box is its own top-level window, so it needs the affinity set itself.
unsafe fn capture_box(owner: Option<HWND>, text: PCWSTR, title: PCWSTR, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    unsafe {
        let hook = SetWindowsHookExW(WH_CBT, Some(capture_hook), None, GetCurrentThreadId()).ok();
        let r = MessageBoxW(owner, text, title, style);
        if let Some(h) = hook {
            let _ = UnhookWindowsHookEx(h);
        }
        r
    }
}

/// Applies settings read from the vault: screen capture and the shortcut.
/// A shortcut another app took since falls back to the default.
fn apply_window_settings() {
    apply_capture();
    let hk = with_app(|app| app.settings.hotkey).unwrap_or_default();
    if !register_hotkey(main_hwnd(), hk) {
        register_hotkey(main_hwnd(), Hotkey::default());
    }
}

fn make_font(pt: i32, dpi: u32, weight: u32) -> HFONT {
    make_font_named(pt, dpi, weight, "Segoe UI")
}

fn make_font_named(pt: i32, dpi: u32, weight: u32, face: &str) -> HFONT {
    let face: Vec<u16> = face.encode_utf16().chain(Some(0)).collect();
    unsafe {
        CreateFontW(
            -(pt * dpi as i32 / 72),
            0,
            0,
            0,
            weight as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            PCWSTR(face.as_ptr()),
        )
    }
}

/// The Windows 11 icon font, or the Windows 10 one where it's missing.
fn make_icon_font(pt: i32, dpi: u32) -> HFONT {
    let installed = |name: &str| unsafe {
        let mut face = [0u16; 32];
        let font = make_font_named(pt, dpi, FW_NORMAL.0, name);
        let hdc = GetDC(None);
        let old = SelectObject(hdc, font.into());
        let n = GetTextFaceW(hdc, Some(&mut face));
        SelectObject(hdc, old);
        ReleaseDC(None, hdc);
        let matched = String::from_utf16_lossy(&face[..n.max(1) as usize - 1]) == name;
        if !matched {
            let _ = DeleteObject(font.into());
        }
        matched.then_some(font)
    };
    installed("Segoe Fluent Icons")
        .or_else(|| installed("Segoe MDL2 Assets"))
        .unwrap_or_else(|| make_font(pt, dpi, FW_NORMAL.0))
}

fn update_fonts(hwnd: HWND) {
    let dpi = dpi_of(hwnd);
    let ui = make_font(UI_PT, dpi, FW_NORMAL.0);
    let field = make_font(FIELD_PT, dpi, FW_NORMAL.0);
    let title = make_font(TITLE_PT, dpi, FW_SEMIBOLD.0);
    let icon = make_icon_font(UI_PT, dpi);
    H.with(|h| unsafe {
        for old in [
            h.icon_font.replace(icon),
            h.ui_font.replace(ui),
            h.field_font.replace(field),
            h.title_font.replace(title),
        ] {
            if !old.is_invalid() {
                let _ = DeleteObject(old.into());
            }
        }
        for edit in [h.find_edit.get(), h.recovery_edit.get(), h.pw_edit.get(), h.pw_confirm.get(), library_panel::search_edit()] {
            SendMessageW(edit, WM_SETFONT, Some(WPARAM(field.0 as usize)), Some(LPARAM(1)));
        }
        library_panel::set_font(ui);
    });
}

fn client_rect(hwnd: HWND) -> RECT {
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    rc
}

fn geometry(hwnd: HWND, count: usize) -> Geometry {
    let dpi = dpi_of(hwnd);
    let rc = client_rect(hwnd);
    Geometry {
        dpi,
        left: scale(PAD, dpi),
        width: rc.right - scale(PAD, dpi) * 2 - tabs::buttons_width(dpi),
        count,
    }
}

/// The find bar's text field, in client coordinates.
/// Height of the red not-saved bar along the bottom edge, 0 while saves work.
fn save_bar_h(dpi: u32) -> i32 {
    if H.with(|h| h.save_failing.get()) { scale(BAR_H, dpi) } else { 0 }
}

fn field_rect(hwnd: HWND) -> RECT {
    let dpi = dpi_of(hwnd);
    let rc = client_rect(hwnd);
    let pad = scale(PAD, dpi);
    let bar_top = rc.bottom - pad - scale(BAR_H, dpi) - save_bar_h(dpi);
    let h = scale(FIELD_H, dpi);
    let top = bar_top + (scale(BAR_H, dpi) - h) / 2;
    RECT {
        left: pad,
        top,
        right: pad + scale(FIELD_W, dpi).min(rc.right - pad * 2),
        bottom: top + h,
    }
}

fn layout(hwnd: HWND) {
    let dpi = dpi_of(hwnd);
    let rc = client_rect(hwnd);
    let pad = scale(PAD, dpi);
    let top = scale(STRIP_H, dpi);
    let find_open = with_app(|app| app.find_open).unwrap_or(false);
    let panel = library_panel::reserved(dpi);
    let bottom = rc.bottom - pad - if find_open { scale(BAR_H, dpi) } else { 0 } - save_bar_h(dpi);

    with_app(|app| {
        for ed in &app.tabs {
            unsafe {
                let _ = MoveWindow(ed.hwnd, pad, top, (rc.right - pad * 2 - panel).max(0), (bottom - top).max(0), true);
            }
        }
        // Search results and password panels take the editor's place.
        if let Some(ed) = app.tabs.get(app.active) {
            let show = app.find_all.is_none() && app.settings_page.is_none() && note_lock::current(app).is_none();
            unsafe {
                let _ = ShowWindow(ed.hwnd, if show { SW_SHOW } else { SW_HIDE });
            }
        }
    });

    let field = field_rect(hwnd);
    let inset = scale(FIELD_INSET, dpi);
    // An EDIT control has no vertical centering, so size it to one line of text.
    let line = scale(FIELD_PT * 96 / 72 + 6, dpi);
    unsafe {
        let _ = MoveWindow(
            H.with(|h| h.find_edit.get()),
            field.left + inset,
            field.top + (field.bottom - field.top - line) / 2,
            field.right - field.left - inset * 2,
            line,
            true,
        );
    }
    library_panel::place(hwnd, top, bottom);
    session::place_recovery_edit(hwnd);
    note_lock::place_fields(hwnd);
    place_tooltips(hwnd);
    invalidate();
}

/// Puts the window where it was last run, or else centers it on the monitor
/// under the mouse, sized for that monitor's DPI.
fn place(hwnd: HWND) {
    if placement::restore(hwnd) {
        return;
    }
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

fn active_editor_hwnd() -> Option<HWND> {
    with_app(|app| app.tabs.get(app.active).map(|e| e.hwnd)).flatten()
}

/// Puts focus back where it was when the window last lost it, or on the
/// editor. On the lock screen, focus goes to the recovery field when it's
/// showing and to the window itself otherwise, so Enter reaches it.
fn restore_focus() {
    let hwnd = main_hwnd();
    let (find_open, field) = with_app(|app| (app.find_open, app.screen.as_ref().map(Screen::wants_field)))
        .unwrap_or((false, None));
    let target = match field {
        Some(true) => Some(H.with(|h| h.recovery_edit.get())),
        Some(false) => Some(hwnd),
        // The settings page takes keys itself, for Esc and shortcut capture.
        None if settings::is_open() => Some(hwnd),
        None if note_lock::is_showing() => note_lock::focus_target(),
        None => {
            let last = H.with(|h| h.last_focus.get());
            let last_ok = !last.is_invalid()
                && unsafe { IsChild(hwnd, last) }.as_bool()
                && unsafe { IsWindowVisible(last) }.as_bool()
                && last != H.with(|h| h.recovery_edit.get())
                && last != H.with(|h| h.pw_edit.get())
                && last != H.with(|h| h.pw_confirm.get())
                && (last != H.with(|h| h.find_edit.get()) || find_open);
            if last_ok { Some(last) } else { active_editor_hwnd() }
        }
    };
    unsafe {
        let _ = SetFocus(target);
    }
}

pub fn show(hwnd: HWND) {
    H.with(|h| {
        if !h.placed.replace(true) {
            place(hwnd);
        }
    });
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
    }
    bring_to_front(hwnd);
    restore_focus();
    session::on_shown();
}

/// Windows only lets the foreground process hand out the foreground, so a
/// launch from a terminal opens behind whatever has focus. Sharing the
/// foreground thread's input state for a moment lets the window come forward.
fn bring_to_front(hwnd: HWND) {
    unsafe {
        if SetForegroundWindow(hwnd).as_bool() {
            return;
        }
        let me = GetCurrentThreadId();
        let front = GetWindowThreadProcessId(GetForegroundWindow(), None);
        if front != 0 && front != me && AttachThreadInput(me, front, true).as_bool() {
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
            let _ = AttachThreadInput(me, front, false);
        }
    }
}

pub fn is_foreground() -> bool {
    unsafe { GetForegroundWindow() == main_hwnd() }
}

pub fn hide() {
    placement::save(main_hwnd());
    unsafe {
        let _ = ShowWindow(main_hwnd(), SW_HIDE);
    }
}

/// The hotkey and the tray icon hide the window when it's in view, even
/// without focus, and bring it forward when other windows cover it.
fn toggle(hwnd: HWND) {
    let visible = unsafe { IsWindowVisible(hwnd) }.as_bool();
    if visible && (is_foreground() || !is_covered(hwnd)) {
        hide();
    } else {
        show(hwnd);
    }
}

/// True when other apps' windows are on top of most of this one. Samples
/// the center and the middle of each quarter.
fn is_covered(hwnd: HWND) -> bool {
    let mut rc = RECT::default();
    unsafe {
        let _ = GetWindowRect(hwnd, &mut rc);
    }
    let (w, h) = (rc.right - rc.left, rc.bottom - rc.top);
    let points = [(2, 2), (1, 1), (3, 1), (1, 3), (3, 3)].map(|(fx, fy)| POINT {
        x: rc.left + w * fx / 4,
        y: rc.top + h * fy / 4,
    });
    let mine = unsafe { GetCurrentProcessId() };
    let hidden = points
        .iter()
        .filter(|&&pt| {
            let top = unsafe { WindowFromPoint(pt) };
            let mut pid = 0;
            unsafe {
                GetWindowThreadProcessId(top, Some(&mut pid));
            }
            pid != mine
        })
        .count();
    hidden >= 3
}

fn invalidate() {
    unsafe {
        let _ = InvalidateRect(Some(main_hwnd()), None, false);
    }
}

fn schedule_format() {
    unsafe {
        SetTimer(Some(main_hwnd()), TIMER_FORMAT, FORMAT_DELAY_MS, None);
    }
}

/// Tries again after `SAVE_RETRY_MS` instead of the usual short delay.
fn schedule_save_retry() {
    unsafe {
        SetTimer(Some(main_hwnd()), TIMER_SAVE, SAVE_RETRY_MS, None);
    }
}

fn schedule_save() {
    // While saves fail, edits wait for the retry rather than hammering the disk.
    let delay = if H.with(|h| h.save_failing.get()) { SAVE_RETRY_MS } else { SAVE_DELAY_MS };
    unsafe {
        SetTimer(Some(main_hwnd()), TIMER_SAVE, delay, None);
    }
}

// ---- Tabs ----

fn activate(app: &mut App, index: usize) {
    if app.tabs.is_empty() {
        return;
    }
    let index = index.min(app.tabs.len() - 1);
    let previous = app.active;
    if index != app.active {
        app.order_dirty = true;
        schedule_save();
    }
    unsafe {
        if index != app.active
            && let Some(old) = app.tabs.get(app.active)
        {
            let _ = ShowWindow(old.hwnd, SW_HIDE);
        }
        app.active = index;
        let ed = &mut app.tabs[index];
        if ed.dirty {
            ed.format();
        }
    }
    // A password note shows its panel, not its editor (HP-62). The fields move
    // here because `with_app` can't be entered again from inside this call.
    let panel = note_lock::current(app).map(|(_, p)| p);
    if index != previous {
        note_lock::clear_fields();
    }
    unsafe {
        let ed = &app.tabs[index];
        if panel.is_none() {
            let _ = ShowWindow(ed.hwnd, SW_SHOW);
            let _ = SetFocus(Some(ed.hwnd));
        } else {
            let _ = ShowWindow(ed.hwnd, SW_HIDE);
        }
    }
    note_lock::place_fields_for(main_hwnd(), panel.as_ref());
    if panel.is_some() {
        unsafe {
            let _ = SetFocus(note_lock::focus_target_for_panel());
        }
    }
    app.find_status.clear();
    invalidate();
}

/// Text dragged out of a note was let go at a screen point (packed in
/// `lparam`) over the window. Over a tab, that tab becomes current and its
/// editor takes the text at its caret (F31, HP-22).
fn drop_tab(hwnd: HWND, lparam: isize) -> Option<HWND> {
    let mut at = POINT {
        x: i32::from(lparam as u16 as i16),
        y: i32::from((lparam >> 16) as u16 as i16),
    };
    unsafe {
        let _ = windows::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut at);
    }
    with_app(|app| match strip_hit(hwnd, app, at.x, at.y) {
        Hit::Tab(i) | Hit::Close(i) => {
            activate(app, i);
            app.tabs.get(i).map(|t| t.hwnd)
        }
        _ => None,
    })
    .flatten()
}

/// An editor for a new, empty note, able to show images pasted into it.
fn new_editor(hwnd: HWND) -> Option<Editor> {
    let id = crate::vault::new_note_id();
    let source = with_app(|app| app.vault.as_ref().and_then(|v| v.image_source(&id))).flatten();
    let wrap = with_app(|app| app.settings.wrap_long_lines).unwrap_or(true);
    let mut ed = Editor::new(hwnd, id, wrap)?;
    ed.set_images(source);
    ed.unsaved = true;
    Some(ed)
}

fn new_tab() {
    let hwnd = main_hwnd();
    if with_app(|app| app.vault.is_none()).unwrap_or(true) {
        return;
    }
    let Some(ed) = new_editor(hwnd) else {
        return;
    };
    with_app(|app| {
        // Insert after the active tab, so the active index stays valid.
        let at = if app.tabs.is_empty() { 0 } else { app.active + 1 };
        app.tabs.insert(at, ed);
        app.order_dirty = true;
        activate(app, at);
    });
    schedule_save();
    layout(hwnd);
}

/// Ctrl+W, the x button and a middle click. An empty note closes at once. A
/// note with text asks first: Yes moves it to the library, No deletes it.
fn close_tab(index: usize) {
    let hwnd = main_hwnd();
    let Some(empty) = with_app(|app| app.tabs.get(index).map(Editor::is_empty)).flatten() else {
        return;
    };
    if empty {
        delete_tab(index);
        return;
    }
    let answer = unsafe {
        capture_box(
            Some(hwnd),
            w!("Move this note to the library?

Yes moves it to the library.
No deletes it, and that can't be undone.
Cancel keeps it open."),
            w!("Hushpad"),
            MB_YESNOCANCEL | MB_ICONQUESTION | MB_DEFBUTTON1,
        )
    };
    if answer == IDYES {
        move_to_library(index);
    } else if answer == IDNO {
        delete_tab(index);
    }
}

/// The tab menu's Delete. Asks once, then deletes the note.
fn confirm_delete_tab(index: usize) {
    let hwnd = main_hwnd();
    let answer = unsafe {
        capture_box(
            Some(hwnd),
            w!("Delete this note? This can't be undone."),
            w!("Hushpad"),
            MB_YESNO | MB_ICONWARNING,
        )
    };
    if answer == IDYES {
        delete_tab(index);
    }
}

/// Deletes tab `index` and its note with no question.
fn delete_tab(index: usize) {
    let hwnd = main_hwnd();
    let replacement = with_app(|app| app.tabs.len() == 1)
        .unwrap_or(false)
        .then(|| new_editor(hwnd))
        .flatten();
    with_app(|app| {
        let Some(closed) = take_tab(app, index, replacement) else {
            return;
        };
        if let Some(vault) = app.vault.as_mut()
            && let Err(e) = vault.delete_note(&closed.note_id)
        {
            session::report_save_error(app, &e);
        }
        closed.wipe();
        schedule_save();
    });
    layout(hwnd);
}

/// Takes tab `index` out of the strip and shows a neighbor. A `replacement`
/// editor goes in first, so the strip is never empty. Returns the tab's editor
/// for the caller to wipe, or None when `index` is past the end.
fn take_tab(app: &mut App, index: usize, replacement: Option<Editor>) -> Option<Editor> {
    if index >= app.tabs.len() {
        return None;
    }
    let was_active = index == app.active;
    let closed = app.tabs.remove(index);
    app.order_dirty = true;
    if let Some(ed) = replacement {
        app.tabs.push(ed);
    }
    if app.tabs.is_empty() {
        return Some(closed);
    }
    if !was_active && index < app.active {
        app.active -= 1;
    }
    let target = if was_active { index.min(app.tabs.len() - 1) } else { app.active };
    // Every other tab is already hidden, so point `active` at the target
    // first and activate won't try to hide anything.
    app.active = target;
    activate(app, target);
    Some(closed)
}

/// Asks for a name and a shelf, then puts tab `index`'s note away in the
/// library and closes the tab. The note's file stays. When it was the only
/// tab, one new empty note is left.
fn move_to_library(index: usize) {
    let hwnd = main_hwnd();
    if with_app(|app| app.tabs.get(index).is_none() || app.vault.is_none()).unwrap_or(true) {
        return;
    }
    // Save first, so the sealed file holds the latest text.
    session::save_all();
    let Some(note_id) = with_app(|app| app.tabs.get(index).map(|e| e.note_id.clone())).flatten() else {
        return;
    };
    let was = with_app(|app| app.vault.as_ref().and_then(|v| v.was_in_library(&note_id).cloned())).flatten();
    let Some(pick) = library_dialog::ask(hwnd, was) else {
        return;
    };
    let replacement = with_app(|app| app.tabs.len() == 1)
        .unwrap_or(false)
        .then(|| new_editor(hwnd))
        .flatten();
    let spare = std::cell::RefCell::new(replacement);
    let failure = with_app(|app| {
        // The tab may have moved or gone while the dialog was open.
        let at = app.tabs.iter().position(|e| e.note_id == note_id)?;
        let vault = app.vault.as_mut()?;
        let replacement = &spare;
        let mut order: Vec<String> = app.tabs.iter().map(|e| e.note_id.clone()).collect();
        order.remove(at);
        if let Some(ed) = replacement.borrow().as_ref() {
            // The new note's file must exist before the index lists it.
            if let Err(e) = vault.save_note(&ed.note_id, "") {
                return Some(e.to_string());
            }
            order.push(ed.note_id.clone());
        }
        let was_active = at == app.active;
        let mut active = app.active;
        if !was_active && at < active {
            active -= 1;
        }
        let active = if was_active { at.min(order.len().saturating_sub(1)) } else { active };
        if let Err(e) =
            vault.move_to_library(&note_id, &pick.name, pick.shelf.as_deref(), session::now_secs(), &order, active)
        {
            return Some(e.to_string());
        }
        vault.close_note(&note_id);
        let replacement = replacement.borrow_mut().take().map(|mut ed| {
            ed.unsaved = false;
            ed
        });
        if let Some(closed) = take_tab(app, at, replacement) {
            closed.wipe();
        }
        app.order_dirty = false;
        None
    })
    .flatten();
    // A spare editor still here means nothing moved, so it has no place.
    if let Some(ed) = spare.into_inner() {
        ed.wipe();
    }
    if let Some(reason) = failure {
        let text = format!("The library couldn't be saved: {reason}. Nothing was moved.");
        let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
        unsafe {
            capture_box(Some(hwnd), PCWSTR(wide.as_ptr()), w!("Hushpad"), MB_OK | MB_ICONWARNING);
        }
    }
    library_panel::refresh();
    layout(hwnd);
}

/// Takes a note out of the library into a tab after the active one, so only
/// one copy exists. A note with a password opens as a locked tab and asks for
/// it there. If the index write fails, nothing moves and a message says so.
fn open_from_library(note_id: &str) {
    use zeroize::Zeroize;
    let hwnd = main_hwnd();
    let wrap = with_app(|app| app.settings.wrap_long_lines).unwrap_or(true);
    let read = with_app(|app| app.vault.as_ref().map(|v| v.read_library_note(note_id))).flatten();
    let fail = |reason: String| {
        let text = format!("The note couldn't be opened: {reason}. It stays in the library.");
        let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
        unsafe {
            capture_box(Some(hwnd), PCWSTR(wide.as_ptr()), w!("Hushpad"), MB_OK | MB_ICONWARNING);
        }
    };
    let mut text = match read {
        Some(Ok(text)) => text,
        Some(Err(e)) => return fail(e.to_string()),
        None => return,
    };
    let Some(mut ed) = Editor::new(hwnd, note_id.to_string(), wrap) else {
        text.zeroize();
        return fail("no editor could be made".into());
    };
    match &text {
        Some(t) => {
            ed.set_images(with_app(|app| app.vault.as_ref().and_then(|v| v.image_source(note_id))).flatten());
            ed.set_text(t);
        }
        None => ed.set_locked(),
    }
    if let Some(t) = text.as_mut() {
        t.zeroize();
    }
    let spare = std::cell::RefCell::new(Some(ed));
    let failure = with_app(|app| {
        let at = if app.tabs.is_empty() { 0 } else { app.active + 1 };
        let mut order: Vec<String> = app.tabs.iter().map(|e| e.note_id.clone()).collect();
        order.insert(at, note_id.to_string());
        let vault = app.vault.as_mut()?;
        if let Err(e) = vault.move_from_library(note_id, &order, at) {
            return Some(e.to_string());
        }
        let ed = spare.borrow_mut().take()?;
        app.tabs.insert(at, ed);
        activate(app, at);
        app.order_dirty = false;
        None
    })
    .flatten();
    if let Some(ed) = spare.into_inner() {
        ed.wipe();
    }
    if let Some(reason) = failure {
        fail(reason);
    }
    library_panel::refresh();
    layout(hwnd);
    restore_focus();
}

/// Moves the active tab one slot left or right. It stops at either end.
fn move_active(delta: isize) {
    let moved = with_app(|app| {
        let Some(target) = tabs::moved_slot(app.active, app.tabs.len(), delta) else {
            return false;
        };
        app.tabs.swap(app.active, target);
        app.active = target;
        app.order_dirty = true;
        schedule_save();
        true
    });
    if moved == Some(true) {
        invalidate();
    }
}

fn cycle(delta: isize) {
    with_app(|app| {
        let n = app.tabs.len() as isize;
        if n == 0 {
            return;
        }
        let next = ((app.active as isize + delta) % n + n) % n;
        activate(app, next as usize);
    });
}

// ---- Find bar ----

fn find_text() -> Vec<u16> {
    let edit = H.with(|h| h.find_edit.get());
    unsafe {
        let len = GetWindowTextLengthW(edit);
        let mut buf = vec![0u16; len as usize + 1];
        let n = GetWindowTextW(edit, &mut buf);
        buf.truncate(n.max(0) as usize);
        buf
    }
}

fn open_find() {
    if find_all::is_open() {
        find_all::to_single_note();
        return;
    }
    let hwnd = main_hwnd();
    let edit = H.with(|h| h.find_edit.get());
    with_app(|app| app.find_open = true);
    layout(hwnd);
    unsafe {
        let _ = ShowWindow(edit, SW_SHOW);
        let _ = SetFocus(Some(edit));
        SendMessageW(edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
    }
    find_step(FindMode::FromSelectionStart);
}

fn close_find() {
    let hwnd = main_hwnd();
    with_app(|app| {
        app.find_open = false;
        app.find_all = None;
        app.find_status.clear();
    });
    unsafe {
        let _ = ShowWindow(H.with(|h| h.find_edit.get()), SW_HIDE);
    }
    layout(hwnd);
    unsafe {
        let _ = SetFocus(active_editor_hwnd());
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FindMode {
    FromSelectionStart,
    Next,
    Previous,
}

fn find_step(mode: FindMode) {
    let needle = find_text();
    with_app(|app| {
        if needle.is_empty() {
            app.find_status.clear();
            return;
        }
        let Some(ed) = app.tabs.get_mut(app.active) else {
            return;
        };
        let (start, end) = ed.selection();
        let (from, forward) = match mode {
            FindMode::FromSelectionStart => (start, true),
            FindMode::Next => (end, true),
            FindMode::Previous => (start, false),
        };
        app.find_status = match ed.find(&needle, from, forward) {
            Some((a, b)) => {
                ed.select_and_reveal(a, b);
                let (total, index) = ed.count_matches(&needle, a);
                format!("{index} of {total}")
            }
            None => "No matches".into(),
        };
    });
    invalidate();
}

unsafe extern "system" fn find_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match msg {
        WM_KEYDOWN => {
            let vk = VIRTUAL_KEY(wparam.0 as u16);
            let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
            let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
            let all = find_all::is_open();
            match vk {
                _ if ctrl && vk.0 == u16::from(b'F') => {
                    if shift { find_all::open() } else { open_find() }
                    return LRESULT(0);
                }
                VK_RETURN if all => {
                    find_all::open_selected();
                    return LRESULT(0);
                }
                VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT if all => {
                    let page = find_all::page();
                    find_all::move_selection(match vk {
                        VK_UP => -1,
                        VK_DOWN => 1,
                        VK_PRIOR => -page,
                        _ => page,
                    });
                    return LRESULT(0);
                }
                VK_RETURN | VK_F3 => {
                    find_step(if shift { FindMode::Previous } else { FindMode::Next });
                    return LRESULT(0);
                }
                VK_ESCAPE => {
                    close_find();
                    return LRESULT(0);
                }
                _ => {}
            }
        }
        // Enter, Esc and Ctrl+F would beep in a single-line EDIT.
        WM_CHAR if wparam.0 == 0x0D || wparam.0 == 0x1B || wparam.0 == 0x06 => return LRESULT(0),
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

// ---- Called from the editor's subclass procedure ----

/// Empties the clipboard if it still holds Hushpad's last copy.
fn clear_clipboard() {
    let sequence = H.with(|h| h.clip_seq.replace(0));
    clipboard::clear_if_unchanged(main_hwnd(), sequence);
}

/// Ctrl+V on an image: the image goes into the vault and its markdown into the note.
/// Returns false when the clipboard holds more than an image, so the editor pastes text.
fn paste_image(edit: HWND) -> bool {
    if !images::clipboard_has_only_image() {
        return false;
    }
    if let Some(bytes) = images::clipboard_image(edit) {
        insert_image(&bytes);
    }
    true
}

/// Encrypts an image into the vault and puts its markdown on a line of its
/// own at the caret.
fn insert_image(bytes: &[u8]) {
    let inserted = with_app(|app| {
        let note_id = app.tabs.get(app.active)?.note_id.clone();
        let saved = app.vault.as_mut()?.save_image(&note_id, bytes);
        let id = match saved {
            Ok(id) => id,
            Err(e) => {
                session::report_save_error(app, &e);
                return None;
            }
        };
        app.tabs.get_mut(app.active)?.insert_image(&id);
        Some(())
    })
    .flatten();
    if inserted.is_some() {
        schedule_format();
    }
}

/// Image files dropped on the editor go in as images, in order, at the caret.
/// Files that aren't images, or are over the limit, are skipped with a warning.
fn on_drop_files(files: &[std::path::PathBuf]) {
    let (mut too_big, mut not_image) = (0, 0);
    for path in files {
        match images::load_drop(path) {
            Ok(bytes) => insert_image(&bytes),
            Err(images::Skip::TooBig) => too_big += 1,
            Err(images::Skip::NotImage) => not_image += 1,
        }
    }
    if let Some(text) = images::skip_message(too_big, not_image) {
        NOTICES.with(|n| n.borrow_mut().push_back(text));
        // The message carries no data. A copy posted from another program finds
        // the queue empty and does nothing.
        if unsafe { PostMessageW(Some(main_hwnd()), WM_SKIP_NOTICE, WPARAM(0), LPARAM(0)) }.is_err() {
            NOTICES.with(|n| n.borrow_mut().pop_back());
        }
    }
}

fn on_editor_key(vk: VIRTUAL_KEY, ctrl: bool, shift: bool) -> bool {
    let letter = |c: u8| ctrl && vk.0 == u16::from(c);
    if vk == VK_ESCAPE {
        if with_app(|app| app.find_open).unwrap_or(false) {
            close_find();
        } else {
            hide();
        }
    } else if letter(b'T') {
        new_tab();
    } else if letter(b'W') {
        if let Some(i) = with_app(|app| app.active) {
            close_tab(i);
        }
    } else if letter(b'O') {
        library_panel::toggle();
    } else if letter(b'N') && shift {
        library_panel::new_shelf();
    } else if letter(b'F') && shift {
        find_all::open();
    } else if letter(b'F') {
        open_find();
    } else if ctrl && vk == VK_TAB {
        cycle(if shift { -1 } else { 1 });
    } else if ctrl && vk == VK_NEXT {
        if shift { move_active(1) } else { cycle(1) }
    } else if ctrl && vk == VK_PRIOR {
        if shift { move_active(-1) } else { cycle(-1) }
    } else if vk == VK_F11 {
        toggle_maximized(main_hwnd());
    } else if vk == VK_F3 {
        find_step(if shift { FindMode::Previous } else { FindMode::Next });
    } else if letter(b'L') {
        session::lock_asking();
    } else if ctrl && vk == VK_OEM_COMMA {
        settings::open();
    } else {
        return false;
    }
    true
}

const MENU_EXPORT: usize = 1;
const MENU_SET_PASSWORD: usize = 2;
const MENU_LOCK_NOTE: usize = 3;
const MENU_REMOVE_PASSWORD: usize = 4;
const MENU_DELETE: usize = 5;
const MENU_LIBRARY: usize = 6;

/// The right-click menu on a tab.
fn tab_menu(hwnd: HWND, index: usize) {
    let Some((locked, protected)) = with_app(|app| app.tabs.get(index).map(|e| (e.is_locked(), e.protected))).flatten()
    else {
        return;
    };
    let cmd = unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let item = |id: usize, text: PCWSTR, enabled: bool| {
            let flags = if enabled { MF_STRING } else { MF_STRING | MF_GRAYED };
            let _ = AppendMenuW(menu, flags, id, text);
        };
        item(MENU_EXPORT, w!("Export as Markdown\u{2026}"), !locked);
        item(MENU_LIBRARY, w!("Move to library\u{2026}"), true);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        if !protected {
            item(MENU_SET_PASSWORD, w!("Set a password\u{2026}"), true);
        } else if !locked {
            item(MENU_LOCK_NOTE, w!("Lock this note"), true);
            item(MENU_REMOVE_PASSWORD, w!("Remove password"), true);
        }
        if !protected || !locked {
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        }
        item(MENU_DELETE, w!("Delete note"), true);
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, None, hwnd, None);
        let _ = DestroyMenu(menu);
        cmd.0 as usize
    };
    match cmd {
        MENU_EXPORT => export::export_note(index),
        MENU_SET_PASSWORD => note_lock::begin_set_password(index),
        MENU_LOCK_NOTE => note_lock::relock(index),
        MENU_REMOVE_PASSWORD => note_lock::remove_password(index),
        MENU_LIBRARY => move_to_library(index),
        MENU_DELETE => {
            if with_app(|app| app.tabs.get(index).map(Editor::is_empty)).flatten() == Some(true) {
                delete_tab(index);
            } else {
                confirm_delete_tab(index);
            }
        },
        _ => {}
    }
}

// ---- Window procedure ----

fn hit_test(hwnd: HWND, lparam: LPARAM) -> LRESULT {
    let (x, y) = lparam_point(lparam);
    // The client area on screen. It matches the window except while
    // maximized, when the hidden frame hangs off the screen edges.
    let mut rc = client_rect(hwnd);
    let mut origin = POINT::default();
    unsafe {
        let _ = ClientToScreen(hwnd, &mut origin);
    }
    rc.left += origin.x;
    rc.right += origin.x;
    rc.top += origin.y;
    rc.bottom += origin.y;
    let dpi = dpi_of(hwnd);
    // A maximized window has no edges to resize.
    let grip = if is_maximized() { 0 } else { scale(GRIP, dpi) };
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
        _ if y < rc.top + scale(STRIP_H, dpi) => {
            let over_tab = with_app(|app| strip_hit(hwnd, app, x - rc.left, y - rc.top) != Hit::None).unwrap_or(false);
            if over_tab { HTCLIENT } else { HTCAPTION }
        }
        _ => HTCLIENT,
    };
    LRESULT(code as isize)
}

fn paint(hwnd: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let rc = client_rect(hwnd);
        // Draw off-screen and copy once, so tabs don't flicker while dragging.
        let mem = CreateCompatibleDC(Some(hdc));
        let bmp = CreateCompatibleBitmap(hdc, rc.right, rc.bottom);
        let old_bmp = SelectObject(mem, bmp.into());
        paint_into(hwnd, mem, rc);
        let _ = BitBlt(hdc, 0, 0, rc.right, rc.bottom, Some(mem), 0, 0, SRCCOPY);
        SelectObject(mem, old_bmp);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        let _ = EndPaint(hwnd, &ps);
    }
}

/// What's under a point in the tab strip. Nothing while the lock screen shows.
fn strip_hit(hwnd: HWND, app: &App, x: i32, y: i32) -> Hit {
    if app.screen.is_some() {
        return Hit::None;
    }
    geometry(hwnd, app.tabs.len()).hit(x, y)
}

fn paint_into(hwnd: HWND, hdc: HDC, rc: RECT) {
    let (bg, field_brush, ui_font) = H.with(|h| (h.bg_brush.get(), h.field_brush.get(), h.ui_font.get()));
    unsafe {
        FillRect(hdc, &rc, bg);
    }
    // If the state is busy, the background alone is still a valid paint.
    with_app(|app| {
        if let Some(screen) = &app.screen {
            session::paint_screen(hwnd, hdc, rc, screen, app.screen_hover);
            return;
        }
        let titles: Vec<&str> = app.tabs.iter().map(|e| e.title.as_str()).collect();
        // A closed padlock on locked notes, an open one on protected notes that are open.
        let icons: Vec<Option<char>> = app
            .tabs
            .iter()
            .map(|e| match (e.protected, e.is_locked()) {
                (false, _) => None,
                (true, true) => Some('\u{E72E}'),
                (true, false) => Some('\u{E785}'),
            })
            .collect();
        let geo = geometry(hwnd, titles.len());
        let icon_font = H.with(|h| h.icon_font.get());
        tabs::paint(hdc, &geo, &titles, &icons, app.active, app.hover, ui_font, icon_font, is_maximized());
        note_lock::paint(hwnd, hdc, app);
        settings::paint(hwnd, hdc, app);

        find_all::paint(hwnd, hdc, app);
        if app.find_open {
            let dpi = dpi_of(hwnd);
            let field = field_rect(hwnd);
            unsafe {
                FillRect(hdc, &field, field_brush);
                if crate::theme::high_contrast() {
                    // The field matches the page, so a text-colored outline marks it.
                    let outline = CreateSolidBrush(crate::theme::text());
                    windows::Win32::Graphics::Gdi::FrameRect(hdc, &field, outline);
                    let _ = DeleteObject(outline.into());
                }
                let old = SelectObject(hdc, ui_font.into());
                SetBkMode(hdc, TRANSPARENT);
                SetTextColor(hdc, crate::theme::muted());
                let mut status: Vec<u16> = app.find_status.encode_utf16().collect();
                let mut r = RECT {
                    left: field.right + scale(12, dpi),
                    right: rc.right - scale(PAD, dpi),
                    ..field
                };
                // An empty slice reaches Windows as a dangling pointer, which DrawTextW reads.
                if !status.is_empty() {
                    DrawTextW(hdc, &mut status, &mut r, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                }
                SelectObject(hdc, old);
            }
        }
        if H.with(|h| h.save_failing.get()) {
            session::paint_save_bar(hwnd, hdc, rc, ui_font);
        }
    });
}

fn on_mouse_move(hwnd: HWND, x: i32, y: i32) {
    unsafe {
        let mut tme = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: hwnd,
            dwHoverTime: 0,
        };
        let _ = TrackMouseEvent(&mut tme);
    }
    let page = settings::is_open() && settings::on_mouse_move(hwnd, x, y);
    if page || session::on_screen_mouse_move(hwnd, x, y) || note_lock::on_mouse_move(hwnd, x, y) {
        return;
    }
    let changed = with_app(|app| {
        let geo = geometry(hwnd, app.tabs.len());
        let hit = strip_hit(hwnd, app, x, y);
        let mut changed = hit != app.hover;
        app.hover = hit;

        if let Some(Press::Tab { index, x: x0, dragging }) = app.press {
            let dragging = dragging || (x - x0).abs() > scale(DRAG_THRESHOLD, geo.dpi);
            let mut index = index;
            if dragging {
                let target = geo.slot_at(x);
                if target != index {
                    let tab = app.tabs.remove(index);
                    app.tabs.insert(target, tab);
                    app.active = target;
                    index = target;
                    changed = true;
                    app.order_dirty = true;
                    schedule_save();
                }
            }
            app.press = Some(Press::Tab { index, x: x0, dragging });
        }
        changed
    });
    if changed == Some(true) {
        invalidate();
    }
}

fn on_left_down(hwnd: HWND, x: i32, y: i32) {
    if find_all::click(hwnd, x, y) {
        return;
    }
    let hit = with_app(|app| strip_hit(hwnd, app, x, y)).unwrap_or(Hit::None);
    match hit {
        Hit::Tab(i) => {
            with_app(|app| {
                activate(app, i);
                app.press = Some(Press::Tab {
                    index: i,
                    x,
                    dragging: false,
                });
            });
            unsafe {
                SetCapture(hwnd);
            }
        }
        Hit::Close(i) => {
            with_app(|app| app.press = Some(Press::Close(i)));
            unsafe {
                SetCapture(hwnd);
            }
        }
        Hit::Plus => new_tab(),
        Hit::Button(tabs::LIBRARY_BUTTON) => library_panel::toggle(),
        Hit::Button(tabs::SETTINGS_BUTTON) => {
            if settings::is_open() {
                settings::close();
            } else {
                settings::open();
            }
        }
        Hit::Button(_) => toggle_maximized(hwnd),
        Hit::None => {}
    }
}

fn on_left_up(hwnd: HWND, x: i32, y: i32) {
    unsafe {
        let _ = ReleaseCapture();
    }
    let page = settings::is_open() && settings::on_click(hwnd, x, y);
    if page || session::on_screen_click(hwnd, x, y) || note_lock::on_click(hwnd, x, y) {
        return;
    }
    let close = with_app(|app| {
        let press = app.press.take();
        let hit = strip_hit(hwnd, app, x, y);
        match press {
            Some(Press::Close(i)) if hit == Hit::Close(i) => Some(i),
            _ => None,
        }
    })
    .flatten();
    if let Some(i) = close {
        close_tab(i);
    }
    invalidate();
}

fn shutdown(hwnd: HWND) {
    placement::save(hwnd);
    session::save_all();
    clear_clipboard();
    session::unregister(hwnd);
    unsafe {
        let _ = UnregisterHotKey(Some(hwnd), HOTKEY_TOGGLE);
        tray::remove(hwnd);
        if let Some(Some(app)) = APP.with(|a| a.try_borrow_mut().ok().map(|mut g| g.take())) {
            for ed in app.tabs {
                ed.wipe();
            }
        }
        H.with(|h| {
            for obj in [
                h.bg_brush.get().0,
                h.field_brush.get().0,
                h.ui_font.get().0,
                h.field_font.get().0,
                h.title_font.get().0,
            ] {
                let _ = DeleteObject(windows::Win32::Graphics::Gdi::HGDIOBJ(obj));
            }
        });
        PostQuitMessage(0);
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_NCCALCSIZE if wparam.0 != 0 => {
            // A maximized window hangs its resize border off the screen
            // edges. Trimming that much keeps the content on screen.
            if unsafe { IsZoomed(hwnd) }.as_bool() {
                let params = unsafe { &mut *(lparam.0 as *mut NCCALCSIZE_PARAMS) };
                let dpi = dpi_of(hwnd);
                let pad = unsafe { GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi) };
                let x = unsafe { GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) } + pad;
                let y = unsafe { GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) } + pad;
                let r = &mut params.rgrc[0];
                r.left += x;
                r.right -= x;
                r.top += y;
                r.bottom -= y;
            }
            return LRESULT(0);
        }
        WM_NCHITTEST => return hit_test(hwnd, lparam),
        // A drag or resize just ended.
        WM_EXITSIZEMOVE => {
            placement::save(hwnd);
            return LRESULT(0);
        }
        // Double-clicking the drag area would otherwise try to maximize.
        // Double-clicking the drag area maximizes or restores, as on a framed window.
        WM_NCLBUTTONDBLCLK => {
            if wparam.0 as u32 == HTCAPTION {
                toggle_maximized(hwnd);
            }
            return LRESULT(0);
        }
        // An lParam of -1 stops Windows from painting the hidden frame on activation.
        WM_NCACTIVATE => return unsafe { DefWindowProcW(hwnd, msg, wparam, LPARAM(-1)) },
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            paint(hwnd);
            return LRESULT(0);
        }
        WM_SIZE => {
            let kind = wparam.0 as u32;
            if kind == SIZE_MAXIMIZED || kind == SIZE_RESTORED {
                let maximized = kind == SIZE_MAXIMIZED;
                if H.with(|h| h.zoomed.replace(maximized)) != maximized {
                    on_maximize_changed(hwnd, maximized);
                }
            }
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
            // Maximized fills the work area of the window's monitor, so the
            // taskbar stays visible, with the hidden frame just past its edges.
            // The position is relative to that monitor's top-left corner.
            unsafe {
                let mut mon = MONITORINFO {
                    cbSize: size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mon).as_bool() {
                    let pad = GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
                    let fx = GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) + pad;
                    let fy = GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + pad;
                    let (work, whole) = (mon.rcWork, mon.rcMonitor);
                    info.ptMaxPosition = POINT {
                        x: work.left - whole.left - fx,
                        y: work.top - whole.top - fy,
                    };
                    info.ptMaxSize = POINT {
                        x: work.right - work.left + 2 * fx,
                        y: work.bottom - work.top + 2 * fy,
                    };
                }
            }
            return LRESULT(0);
        }
        WM_DPICHANGED => {
            let suggested = unsafe { &*(lparam.0 as *const RECT) };
            update_fonts(hwnd);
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
            }
            layout(hwnd);
            return LRESULT(0);
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE {
                H.with(|h| h.last_focus.set(unsafe { GetFocus() }));
            } else {
                restore_focus();
                session::on_activated();
            }
            return LRESULT(0);
        }
        WM_SETFOCUS => {
            restore_focus();
            return LRESULT(0);
        }
        WM_MOUSEMOVE => {
            let (x, y) = lparam_point(lparam);
            on_mouse_move(hwnd, x, y);
            return LRESULT(0);
        }
        WM_MOUSEWHEEL if find_all::is_open() => {
            find_all::wheel((wparam.0 >> 16) as u16 as i16);
            return LRESULT(0);
        }
        WM_MOUSELEAVE => {
            if with_app(|app| std::mem::replace(&mut app.hover, Hit::None) != Hit::None) == Some(true) {
                invalidate();
            }
            return LRESULT(0);
        }
        WM_LBUTTONDOWN => {
            let (x, y) = lparam_point(lparam);
            on_left_down(hwnd, x, y);
            return LRESULT(0);
        }
        WM_LBUTTONUP => {
            let (x, y) = lparam_point(lparam);
            on_left_up(hwnd, x, y);
            return LRESULT(0);
        }
        WM_RBUTTONUP => {
            let (x, y) = lparam_point(lparam);
            if let Some(Hit::Tab(i) | Hit::Close(i)) = with_app(|app| strip_hit(hwnd, app, x, y)) {
                tab_menu(hwnd, i);
            }
            return LRESULT(0);
        }
        WM_MBUTTONUP => {
            let (x, y) = lparam_point(lparam);
            let hit = with_app(|app| strip_hit(hwnd, app, x, y));
            if let Some(Hit::Tab(i) | Hit::Close(i)) = hit {
                close_tab(i);
            }
            return LRESULT(0);
        }
        WM_COMMAND if (wparam.0 >> 16) & 0xFFFF == EN_CHANGE => {
            let source = HWND(lparam.0 as _);
            if source == H.with(|h| h.find_edit.get()) {
                if find_all::is_open() {
                    find_all::update();
                } else {
                    find_step(FindMode::FromSelectionStart);
                }
            } else if source == library_panel::search_edit() {
                library_panel::on_search_changed();
            } else if ![H.with(|h| h.recovery_edit.get()), H.with(|h| h.pw_edit.get()), H.with(|h| h.pw_confirm.get())]
                .contains(&source)
            {
                with_app(|app| {
                    if let Some(ed) = app.tabs.iter_mut().find(|e| e.hwnd == source) {
                        ed.dirty = true;
                        ed.unsaved = true;
                    }
                });
                schedule_format();
            }
            return LRESULT(0);
        }
        WM_TIMER if wparam.0 == TIMER_FORMAT => {
            unsafe {
                let _ = KillTimer(Some(hwnd), TIMER_FORMAT);
            }
            let retitled = with_app(|app| {
                if app.tabs.iter().any(|e| e.unsaved) {
                    schedule_save();
                }
                let ed = app.tabs.get_mut(app.active)?;
                let before = zeroize::Zeroizing::new(std::mem::take(&mut ed.title));
                ed.format();
                Some(ed.title.as_str() != before.as_str())
            });
            match retitled {
                Some(Some(true)) => invalidate(),
                Some(_) => {}
                // The state was busy. Try again shortly.
                None => schedule_format(),
            }
            return LRESULT(0);
        }
        WM_TIMER if wparam.0 == TIMER_SAVE => {
            unsafe {
                let _ = KillTimer(Some(hwnd), TIMER_SAVE);
            }
            session::save_all();
            return LRESULT(0);
        }
        WM_TIMER if wparam.0 == TIMER_CLIPBOARD => {
            unsafe {
                let _ = KillTimer(Some(hwnd), TIMER_CLIPBOARD);
            }
            clear_clipboard();
            return LRESULT(0);
        }
        WM_TIMER if wparam.0 == TIMER_LOCK => {
            session::check_inactivity();
            return LRESULT(0);
        }
        WM_WORK_DONE => {
            session::on_work_done();
            return LRESULT(0);
        }
        WM_KEYDOWN => {
            let vk = VIRTUAL_KEY(wparam.0 as u16);
            if session::on_screen_key(vk) || settings::on_key(vk) {
                return LRESULT(0);
            }
            if vk == VK_F11 {
                toggle_maximized(hwnd);
                return LRESULT(0);
            }
        }
        // Alt combinations arrive as system keys. Only shortcut capture wants them.
        WM_SYSKEYDOWN if settings::is_open() => {
            if settings::on_key(VIRTUAL_KEY(wparam.0 as u16)) {
                return LRESULT(0);
            }
        }
        WM_WTSSESSION_CHANGE => {
            // Lock, log off, disconnect, or another user taking the console.
            if matches!(wparam.0 as u32, WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT | WTS_SESSION_LOGOFF | WTS_SESSION_LOCK) {
                session::lock_for_system_event();
            }
            return LRESULT(0);
        }
        WM_POWERBROADCAST => {
            // Sleep and hibernate both send PBT_APMSUSPEND.
            if wparam.0 as u32 == PBT_APMSUSPEND {
                session::lock_for_system_event();
            }
            return LRESULT(1);
        }
        WM_QUERYENDSESSION => {
            placement::save(hwnd);
            session::save_all();
            return LRESULT(1);
        }
        WM_SETTINGCHANGE | WM_SYSCOLORCHANGE | WM_THEMECHANGED => {
            apply_theme(hwnd);
        }
        WM_NOTIFY if library_panel::on_notify(lparam) => return LRESULT(library_panel::notify_result()),
        library_panel::WM_PANEL_RENAME => {
            library_panel::finish_rename();
            return LRESULT(0);
        }
        WM_CTLCOLORSTATIC => {
            if let Some(brush) = library_panel::ctl_color(HDC(wparam.0 as _), HWND(lparam.0 as _)) {
                return brush;
            }
        }
        WM_CTLCOLOREDIT
            if H.with(|h| [h.find_edit.get(), h.recovery_edit.get(), h.pw_edit.get(), h.pw_confirm.get(), library_panel::search_edit()])
                .contains(&HWND(lparam.0 as _)) =>
        {
            let hdc = HDC(wparam.0 as _);
            unsafe {
                SetTextColor(hdc, crate::theme::text());
                SetBkColor(hdc, crate::theme::field_bg());
            }
            return LRESULT(H.with(|h| h.field_brush.get()).0 as isize);
        }
        WM_HOTKEY if wparam.0 as i32 == HOTKEY_TOGGLE => {
            toggle(hwnd);
            return LRESULT(0);
        }
        WM_SHOW_REQUEST => {
            show(hwnd);
            return LRESULT(0);
        }
        #[cfg(debug_assertions)]
        WM_DEBUG_LOCK => {
            session::lock();
            return LRESULT(0);
        }
        editor::control::WM_EDITOR_KEY => {
            let (ctrl, shift) = (lparam.0 & 1 != 0, lparam.0 & 2 != 0);
            return LRESULT(isize::from(on_editor_key(VIRTUAL_KEY(wparam.0 as u16), ctrl, shift)));
        }
        editor::control::WM_EDITOR_PASTE_IMAGE => {
            let focus = with_app(|app| app.tabs.get(app.active).map(|e| e.hwnd)).flatten().unwrap_or(hwnd);
            return LRESULT(isize::from(paste_image(focus)));
        }
        editor::control::WM_EDITOR_DROP_FILES => {
            let Some(files) = editor::control::take_dropped_files() else { return LRESULT(0) };
            on_drop_files(&files);
            return LRESULT(1);
        }
        WM_SKIP_NOTICE => {
            let Some(text) = NOTICES.with(|n| n.borrow_mut().pop_front()) else { return LRESULT(0) };
            let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
            unsafe {
                capture_box(Some(hwnd), PCWSTR(wide.as_ptr()), w!("Hushpad"), MB_OK | MB_ICONWARNING);
            }
            return LRESULT(0);
        }
        editor::control::WM_EDITOR_DROP => {
            return LRESULT(drop_tab(hwnd, lparam.0).map_or(0, |t| t.0 as isize));
        }
        WM_TRAY => {
            match (lparam.0 & 0xFFFF) as u32 {
                WM_LBUTTONUP => toggle(hwnd),
                WM_RBUTTONUP => {
                    let state = with_app(|app| tray::MenuState {
                        unlocked: app.vault.is_some(),
                        lock_after: app.settings.lock_after,
                        lock_on_sleep: app.settings.lock_on_sleep,
                        hotkey: settings::hotkey_text(app.settings.hotkey),
                    });
                    let Some(state) = state else {
                        return LRESULT(0);
                    };
                    match tray::menu(hwnd, &state) {
                        tray::CMD_TOGGLE => toggle(hwnd),
                        tray::CMD_SETTINGS => {
                            show(hwnd);
                            settings::open();
                        }
                        tray::CMD_LOCK => session::lock_asking(),
                        tray::CMD_LOCK_ON_SLEEP => session::toggle_lock_on_sleep(),
                        tray::CMD_EXIT => unsafe {
                            let _ = DestroyWindow(hwnd);
                        },
                        cmd => {
                            if let Some(step) = tray::lock_step(cmd) {
                                session::set_lock_after(step);
                            }
                        }
                    }
                }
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
            let taskbar_created = H.with(|h| h.taskbar_created.get());
            if msg == taskbar_created && msg != 0 {
                // Explorer restarted and dropped every tray icon.
                tray::add(hwnd, WM_TRAY);
                return LRESULT(0);
            }
        }
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

#[cfg(test)]
mod capture_tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetWindowDisplayAffinity, WM_CLOSE};

    /// A message box shown through `capture_box` is excluded from capture
    /// (no vault state here, so the setting defaults to hidden).
    #[test]
    fn message_box_is_hidden_from_capture() {
        let checker = std::thread::spawn(|| {
            for _ in 0..200 {
                std::thread::sleep(std::time::Duration::from_millis(25));
                if let Ok(w) = unsafe { FindWindowW(w!("#32770"), w!("Hushpad capture test")) } {
                    let mut affinity = 0u32;
                    unsafe {
                        let _ = GetWindowDisplayAffinity(w, &mut affinity);
                        let _ = PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                    return Some(affinity);
                }
            }
            None
        });
        unsafe { capture_box(None, w!("body"), w!("Hushpad capture test"), MB_OK) };
        assert_eq!(checker.join().unwrap(), Some(WDA_EXCLUDEFROMCAPTURE.0));
    }
}
