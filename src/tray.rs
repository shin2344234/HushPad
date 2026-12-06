use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{LIM_LARGE, LIM_SMALL, LoadIconMetric};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, HICON, HMENU, IDI_APPLICATION, LoadIconW, MENU_ITEM_FLAGS,
    MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING, PostMessageW, SetForegroundWindow, TPM_RETURNCMD,
    TPM_RIGHTBUTTON, TrackPopupMenu, WM_NULL,
};
use windows::core::{PCWSTR, w};

use crate::vault::LOCK_STEPS;

pub const CMD_TOGGLE: i32 = 1;
pub const CMD_EXIT: i32 = 2;
pub const CMD_LOCK: i32 = 3;
pub const CMD_LOCK_ON_SLEEP: i32 = 4;
pub const CMD_SETTINGS: i32 = 5;
const CMD_LOCK_STEP_BASE: i32 = 100;

const TRAY_ID: u32 = 1;

pub struct MenuState {
    pub unlocked: bool,
    pub lock_after: usize,
    pub lock_on_sleep: bool,
    /// The show-or-hide shortcut as text, such as "Ctrl+Alt+D".
    pub hotkey: String,
}

/// The `LOCK_STEPS` index a "Lock after" menu command picks.
pub fn lock_step(cmd: i32) -> Option<usize> {
    let i = cmd.checked_sub(CMD_LOCK_STEP_BASE)?;
    (0..LOCK_STEPS.len() as i32).contains(&i).then_some(i as usize)
}

/// The Hushpad icon from the executable's resources, at the system's small
/// or large icon size for the current DPI. Falls back to the generic icon.
pub fn app_icon(small: bool) -> HICON {
    // Resource id 1, from hushpad.rc.
    let id = PCWSTR(std::ptr::without_provenance(1));
    let metric = if small { LIM_SMALL } else { LIM_LARGE };
    unsafe {
        let instance = GetModuleHandleW(None).ok();
        LoadIconMetric(instance.map(Into::into), id, metric)
            .or_else(|_| LoadIconW(None, IDI_APPLICATION))
            .unwrap_or_default()
    }
}

fn base_data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ID,
        ..Default::default()
    }
}

pub fn add(hwnd: HWND, callback_msg: u32) {
    let mut nid = base_data(hwnd);
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = callback_msg;
    nid.hIcon = app_icon(true);
    let tip: Vec<u16> = "Hushpad".encode_utf16().collect();
    nid.szTip[..tip.len()].copy_from_slice(&tip);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

pub fn remove(hwnd: HWND) {
    let nid = base_data(hwnd);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

fn append(menu: HMENU, flags: MENU_ITEM_FLAGS, id: usize, label: &str) {
    let wide: Vec<u16> = label.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let _ = AppendMenuW(menu, flags, id, PCWSTR(wide.as_ptr()));
    }
}

fn checked(on: bool) -> MENU_ITEM_FLAGS {
    if on { MF_CHECKED } else { MENU_ITEM_FLAGS(0) }
}

/// Shows the right-click menu at the cursor and returns the chosen command, or 0.
pub fn menu(hwnd: HWND, state: &MenuState) -> i32 {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return 0;
        };
        let Ok(steps) = CreatePopupMenu() else {
            let _ = DestroyMenu(menu);
            return 0;
        };
        for (i, (_, label)) in LOCK_STEPS.iter().enumerate() {
            append(steps, MF_STRING | checked(i == state.lock_after), CMD_LOCK_STEP_BASE as usize + i, label);
        }

        append(menu, MF_STRING, CMD_TOGGLE as usize, &format!("Show or hide\t{}", state.hotkey));
        let lock_flags = if state.unlocked { MF_STRING } else { MF_STRING | MF_GRAYED };
        let _ = AppendMenuW(menu, lock_flags, CMD_LOCK as usize, w!("Lock now\tCtrl+L"));
        let _ = AppendMenuW(menu, lock_flags, CMD_SETTINGS as usize, w!("Settings\u{2026}\tCtrl+,"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let current = LOCK_STEPS.get(state.lock_after).map_or("", |s| s.1);
        append(menu, MF_STRING | MF_POPUP, steps.0 as usize, &format!("Lock after: {current}"));
        // Timed settings always lock with Windows. Only "Never" makes it a choice.
        if LOCK_STEPS.get(state.lock_after).is_some_and(|s| s.0.is_none()) {
            append(
                menu,
                MF_STRING | checked(state.lock_on_sleep),
                CMD_LOCK_ON_SLEEP as usize,
                "Lock on Windows lock and sleep",
            );
        }
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, CMD_EXIT as usize, w!("Exit"));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        // Without this the menu stays open after clicking elsewhere.
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, None, hwnd, None);
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        // Destroying the menu also destroys the attached submenu.
        let _ = DestroyMenu(menu);
        cmd.0
    }
}
