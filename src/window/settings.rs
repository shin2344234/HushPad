//! The settings page, shown in the editor's place while the vault is open.
//! Ctrl+, or the tray menu opens it, Esc or Done closes it.

use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyNameTextW, MAPVK_VK_TO_VSC, MOD_SHIFT, MOD_WIN, MapVirtualKeyW, VK_LWIN, VK_MENU, VK_RWIN,
};

use super::session::{self, update_settings};
use super::*;
use crate::screens::{Action, SettingsView, Status};
use crate::vault::{Hotkey, LOCK_STEPS, WIPE_STEPS};

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: PCWSTR = w!("Hushpad");

#[derive(Default)]
pub(super) struct Page {
    status: Status,
    /// Waiting for the new show-or-hide shortcut.
    capturing: bool,
}

pub(super) fn is_open() -> bool {
    with_app(|app| app.settings_page.is_some()).unwrap_or(false)
}

pub(super) fn open() {
    if with_app(|app| app.vault.is_none()).unwrap_or(true) {
        return;
    }
    if find_all::is_open() {
        close_find();
    }
    with_app(|app| app.settings_page = Some(Page::default()));
    layout(main_hwnd());
    restore_focus();
}

pub(super) fn close() {
    cancel_capture();
    with_app(|app| app.settings_page = None);
    layout(main_hwnd());
    restore_focus();
}

fn set_status(status: Status) {
    with_app(|app| {
        if let Some(page) = &mut app.settings_page {
            page.status = status;
        }
    });
    invalidate();
}

// ---- Start at sign-in ----

/// The sign-in entry from before the rename to Hushpad. It points at the old
/// executable, so it's replaced with one that points at this one.
#[cfg(not(debug_assertions))]
pub(super) fn move_old_startup_entry() {
    const OLD_RUN_VALUE: PCWSTR = w!("Note Master");
    let found = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, OLD_RUN_VALUE, RRF_RT_REG_SZ, None, None, None) };
    if found.is_ok() && set_start_at_login(true) {
        unsafe {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, OLD_RUN_VALUE);
        }
    }
}

fn starts_at_login() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE, RRF_RT_REG_SZ, None, None, None) }.is_ok()
}

fn set_start_at_login(on: bool) -> bool {
    unsafe {
        if !on {
            let result = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE);
            return result.is_ok() || !starts_at_login();
        }
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        // Starts hidden: the shortcut or the tray icon brings it up.
        let command = format!("\"{}\" --hidden", exe.display());
        let wide: Vec<u16> = command.encode_utf16().chain(Some(0)).collect();
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            RUN_VALUE,
            REG_SZ.0,
            Some(wide.as_ptr().cast()),
            (wide.len() * 2) as u32,
        )
        .is_ok()
    }
}

// ---- Shortcut text ----

fn key_name(vk: u32) -> String {
    let scan = unsafe { MapVirtualKeyW(vk, MAPVK_VK_TO_VSC) };
    // Arrow keys, Insert, Delete and the like need the extended-key bit.
    let extended = matches!(vk, 0x21..=0x2E | 0x5B | 0x5C);
    let lparam = ((scan as i32) << 16) | if extended { 1 << 24 } else { 0 };
    let mut buf = [0u16; 64];
    let n = unsafe { GetKeyNameTextW(lparam, &mut buf) };
    if n > 0 {
        String::from_utf16_lossy(&buf[..n as usize])
    } else {
        format!("Key {vk}")
    }
}

/// Text for a shortcut, such as "Ctrl+Alt+D".
pub(super) fn hotkey_text(hk: Hotkey) -> String {
    let mut parts = Vec::new();
    for (flag, name) in [(MOD_CONTROL.0, "Ctrl"), (MOD_ALT.0, "Alt"), (MOD_SHIFT.0, "Shift"), (MOD_WIN.0, "Win")] {
        if hk.mods & flag != 0 {
            parts.push(name.to_string());
        }
    }
    parts.push(key_name(hk.vk));
    parts.join("+")
}

fn cancel_capture() {
    let was = with_app(|app| app.settings_page.as_mut().is_some_and(|p| std::mem::take(&mut p.capturing))).unwrap_or(false);
    if was {
        let current = with_app(|app| app.settings.hotkey).unwrap_or_default();
        register_hotkey(main_hwnd(), current);
    }
}

/// While capturing, the next key with Ctrl, Alt or Win held becomes the shortcut.
fn capture(vk: VIRTUAL_KEY) -> bool {
    if vk == VK_ESCAPE {
        cancel_capture();
        set_status(Status::default());
        return true;
    }
    let modifier = matches!(vk, VK_SHIFT | VK_CONTROL | VK_MENU | VK_LWIN | VK_RWIN) || (0xA0..=0xA5).contains(&vk.0);
    if modifier {
        return true;
    }
    let down = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
    let mut mods = 0;
    if down(VK_CONTROL) {
        mods |= MOD_CONTROL.0;
    }
    if down(VK_MENU) {
        mods |= MOD_ALT.0;
    }
    if down(VK_SHIFT) {
        mods |= MOD_SHIFT.0;
    }
    if down(VK_LWIN) || down(VK_RWIN) {
        mods |= MOD_WIN.0;
    }
    if mods & (MOD_CONTROL.0 | MOD_ALT.0 | MOD_WIN.0) == 0 {
        set_status(Status::error("Hold Ctrl, Alt or the Windows key with it, so typing doesn't trigger it."));
        return true;
    }
    let chosen = Hotkey { mods, vk: vk.0 as u32 };
    with_app(|app| {
        if let Some(page) = &mut app.settings_page {
            page.capturing = false;
        }
    });
    if register_hotkey(main_hwnd(), chosen) {
        update_settings(|s| s.hotkey = chosen);
        set_status(Status::info(format!("{} now shows and hides Hushpad.", hotkey_text(chosen))));
    } else {
        let current = with_app(|app| app.settings.hotkey).unwrap_or_default();
        register_hotkey(main_hwnd(), current);
        set_status(Status::error(format!("{} is taken by another app. Try another.", hotkey_text(chosen))));
    }
    true
}

/// Keys while the page shows. Returns false for keys it leaves alone.
pub(super) fn on_key(vk: VIRTUAL_KEY) -> bool {
    if !is_open() {
        return false;
    }
    let capturing = with_app(|app| app.settings_page.as_ref().is_some_and(|p| p.capturing)).unwrap_or(false);
    if capturing {
        return capture(vk);
    }
    match vk {
        VK_ESCAPE | VK_RETURN => close(),
        _ => return false,
    }
    true
}

// ---- Layout, painting, clicks ----

fn view(app: &App) -> Option<SettingsView> {
    let page = app.settings_page.as_ref()?;
    let s = &app.settings;
    let never = LOCK_STEPS.get(s.lock_after).is_some_and(|step| step.0.is_none());
    Some(SettingsView {
        lock_after: LOCK_STEPS.get(s.lock_after).map_or("", |step| step.1).to_string(),
        lock_on_sleep: never.then_some(s.lock_on_sleep),
        hide_from_capture: s.hide_from_capture,
        wrap_long_lines: s.wrap_long_lines,
        start_at_login: starts_at_login(),
        hotkey: if page.capturing { "Press the new shortcut\u{2026}".into() } else { hotkey_text(s.hotkey) },
        wipe_after: match s.wipe_after {
            Some(n) => format!("After {n}"),
            None => "Never".into(),
        },
        status: page.status.clone(),
    })
}

fn area(hwnd: HWND) -> RECT {
    RECT {
        top: scale(STRIP_H, dpi_of(hwnd)),
        ..client_rect(hwnd)
    }
}

fn fonts() -> screens::Fonts {
    H.with(|h| screens::Fonts {
        title: h.title_font.get(),
        body: h.field_font.get(),
    })
}

fn page_layout(hwnd: HWND) -> Option<screens::Layout> {
    let view = with_app(|app| view(app)).flatten()?;
    unsafe {
        let hdc = GetDC(Some(hwnd));
        let layout = screens::settings_layout(&view, hdc, area(hwnd), dpi_of(hwnd), &fonts());
        ReleaseDC(Some(hwnd), hdc);
        Some(layout)
    }
}

pub(super) fn paint(hwnd: HWND, hdc: HDC, app: &App) {
    let Some(view) = view(app) else {
        return;
    };
    let layout = screens::settings_layout(&view, hdc, area(hwnd), dpi_of(hwnd), &fonts());
    screens::paint(hdc, &layout, &fonts(), app.screen_hover, dpi_of(hwnd));
}

pub(super) fn on_mouse_move(hwnd: HWND, x: i32, y: i32) -> bool {
    if y < area(hwnd).top {
        return false;
    }
    let Some(layout) = page_layout(hwnd) else {
        return false;
    };
    let hit = layout.hit(x, y);
    if with_app(|app| std::mem::replace(&mut app.screen_hover, hit) != hit) == Some(true) {
        invalidate();
    }
    true
}

pub(super) fn on_click(hwnd: HWND, x: i32, y: i32) -> bool {
    if y < area(hwnd).top {
        return false;
    }
    let Some(layout) = page_layout(hwnd) else {
        return false;
    };
    if let Some(action) = layout.hit(x, y) {
        on_action(action);
    }
    true
}

/// A menu of choices at the cursor. Returns the picked index.
fn pick(labels: &[String], current: usize) -> Option<usize> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        for (i, label) in labels.iter().enumerate() {
            let wide: Vec<u16> = label.encode_utf16().chain(Some(0)).collect();
            let flags = if i == current { MF_STRING | MF_CHECKED } else { MF_STRING };
            let _ = AppendMenuW(menu, flags, i + 1, PCWSTR(wide.as_ptr()));
        }
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, None, main_hwnd(), None);
        let _ = DestroyMenu(menu);
        (cmd.0 as usize).checked_sub(1)
    }
}

fn on_action(action: Action) {
    cancel_capture();
    set_status(Status::default());
    match action {
        Action::LockMenu => {
            let labels: Vec<String> = LOCK_STEPS.iter().map(|s| s.1.to_string()).collect();
            let current = with_app(|app| app.settings.lock_after).unwrap_or(0);
            if let Some(i) = pick(&labels, current) {
                session::set_lock_after(i);
            }
        }
        Action::ToggleLockOnSleep => session::toggle_lock_on_sleep(),
        Action::ToggleCapture => {
            update_settings(|s| s.hide_from_capture = !s.hide_from_capture);
            apply_capture();
        }
        Action::ToggleWrap => {
            update_settings(|s| s.wrap_long_lines = !s.wrap_long_lines);
            let wrap = with_app(|app| app.settings.wrap_long_lines).unwrap_or(true);
            let tabs: Vec<HWND> = with_app(|app| app.tabs.iter().map(|e| e.hwnd).collect()).unwrap_or_default();
            for h in tabs {
                crate::editor::control::set_wrap(h, wrap);
            }
        }
        Action::ToggleStartup => {
            let want = !starts_at_login();
            if !set_start_at_login(want) {
                set_status(Status::error("Windows didn't accept the change. Try again."));
            }
        }
        Action::ChangeHotkey => {
            with_app(|app| {
                if let Some(page) = &mut app.settings_page {
                    page.capturing = true;
                }
            });
            // Free the current shortcut so pressing it again can pick it.
            unsafe {
                let _ = UnregisterHotKey(Some(main_hwnd()), HOTKEY_TOGGLE);
            }
            set_status(Status::info("Press the new shortcut, or Esc to keep the current one."));
            unsafe {
                let _ = SetFocus(Some(main_hwnd()));
            }
        }
        Action::WipeMenu => {
            let labels: Vec<String> = WIPE_STEPS
                .iter()
                .map(|w| match w {
                    Some(n) => format!("After {n} wrong keys in a row"),
                    None => "Never".into(),
                })
                .collect();
            let current = with_app(|app| WIPE_STEPS.iter().position(|w| *w == app.settings.wipe_after)).flatten().unwrap_or(0);
            if let Some(i) = pick(&labels, current) {
                update_settings(|s| s.wipe_after = WIPE_STEPS[i]);
            }
        }
        Action::CloseSettings => close(),
        _ => {}
    }
    invalidate();
}
