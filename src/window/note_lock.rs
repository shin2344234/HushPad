//! Per-note passwords: the panel a protected note shows in place of its
//! text, setting and removing a password, and relocking an open note.
//!
//! Argon2 runs on a worker thread through `session::spawn`, and the result
//! comes back through `on_note_key` or `on_new_lock`.

use windows::Win32::UI::Input::KeyboardAndMouse::VK_TAB;
use windows::Win32::UI::WindowsAndMessaging::{MB_OKCANCEL, IDOK, SetWindowTextW};
use zeroize::Zeroize;

use super::session::{self, Work, now_secs, parse_recovery, read_edit, spawn};
use super::*;
use crate::screens::{Action, Panel, Status};
use crate::vault::{self, Error as VaultError, Key32, NoteLock};

/// Passwords shorter than this are refused. The Argon2 cost and the retry
/// delays slow guessing, but can't make a three-letter password strong.
const MIN_PASSWORD: usize = 4;
const EM_SETCUEBANNER: u32 = 0x1501;

/// The panel for the active tab, if it shows one: a locked note always
/// does, and an open note does while someone is choosing its password.
pub(super) fn current(app: &App) -> Option<(String, Panel)> {
    if app.find_all.is_some() || app.settings_page.is_some() {
        return None;
    }
    let ed = app.tabs.get(app.active)?;
    match &app.note_panel {
        Some((id, panel)) if *id == ed.note_id => Some((id.clone(), panel.clone())),
        _ if ed.is_locked() => Some((
            ed.note_id.clone(),
            Panel::Unlock {
                busy: false,
                status: Status::default(),
            },
        )),
        _ => None,
    }
}

pub(super) fn is_showing() -> bool {
    with_app(|app| current(app).is_some()).unwrap_or(false)
}

fn fields() -> [HWND; 2] {
    H.with(|h| [h.pw_edit.get(), h.pw_confirm.get()])
}

/// Sets the field hints. Called once the fields exist.
pub(super) fn init_fields() {
    let [pw, confirm] = fields();
    for (edit, cue) in [(pw, w!("Password")), (confirm, w!("Type the password again"))] {
        unsafe {
            SendMessageW(edit, EM_SETCUEBANNER, Some(WPARAM(1)), Some(LPARAM(cue.as_ptr() as isize)));
        }
    }
}

pub(super) fn clear_fields() {
    for edit in fields() {
        unsafe {
            let _ = SetWindowTextW(edit, w!(""));
        }
    }
}

fn set_panel(note_id: &str, panel: Option<Panel>) {
    with_app(|app| app.note_panel = panel.map(|p| (note_id.to_string(), p)));
}

fn set_status(note_id: &str, busy: bool, status: Status) {
    with_app(|app| {
        let panel = match &mut app.note_panel {
            Some((id, panel)) if id == note_id => panel,
            _ => {
                app.note_panel = Some((
                    note_id.to_string(),
                    Panel::Unlock {
                        busy,
                        status: status.clone(),
                    },
                ));
                return;
            }
        };
        panel.set_busy(busy, status);
    });
    // A status line changes the panel's height, which moves the fields.
    place_fields(main_hwnd());
    invalidate();
}

// ---- Layout and painting ----

fn area(hwnd: HWND) -> RECT {
    let dpi = dpi_of(hwnd);
    let rc = client_rect(hwnd);
    RECT {
        top: scale(STRIP_H, dpi),
        ..rc
    }
}

fn panel_layout(hwnd: HWND, panel: &Panel) -> screens::Layout {
    let fonts = screens::Fonts {
        title: H.with(|h| h.title_font.get()),
        body: H.with(|h| h.field_font.get()),
    };
    unsafe {
        let hdc = GetDC(Some(hwnd));
        let layout = screens::panel_layout(panel, hdc, area(hwnd), dpi_of(hwnd), &fonts);
        ReleaseDC(Some(hwnd), hdc);
        layout
    }
}

/// Moves the password fields into the panel, or hides them.
pub(super) fn place_fields(hwnd: HWND) {
    let panel = with_app(|app| current(app).map(|(_, p)| p)).flatten();
    place_fields_for(hwnd, panel.as_ref());
}

/// `place_fields` for a caller that already holds the app and the panel.
pub(super) fn place_fields_for(hwnd: HWND, panel: Option<&Panel>) {
    let rects = panel.map(|p| panel_layout(hwnd, p).fields).unwrap_or_default();
    let dpi = dpi_of(hwnd);
    let inset = scale(10, dpi);
    let line = scale(FIELD_PT * 96 / 72 + 6, dpi);
    for (i, edit) in fields().into_iter().enumerate() {
        unsafe {
            match rects.get(i) {
                Some(r) => {
                    let top = r.top + (r.bottom - r.top - line) / 2;
                    let _ = MoveWindow(edit, r.left + inset, top, r.right - r.left - inset * 2, line, true);
                    let _ = ShowWindow(edit, SW_SHOW);
                }
                None => {
                    let _ = ShowWindow(edit, SW_HIDE);
                }
            }
        }
    }
}

pub(super) fn paint(hwnd: HWND, hdc: HDC, app: &App) {
    let Some((_, panel)) = current(app) else {
        return;
    };
    let fonts = screens::Fonts {
        title: H.with(|h| h.title_font.get()),
        body: H.with(|h| h.field_font.get()),
    };
    let layout = screens::panel_layout(&panel, hdc, area(hwnd), dpi_of(hwnd), &fonts);
    screens::paint(hdc, &layout, &fonts, app.screen_hover, dpi_of(hwnd));
}

pub(super) fn on_mouse_move(hwnd: HWND, x: i32, y: i32) -> bool {
    let Some(panel) = with_app(|app| current(app).map(|(_, p)| p)).flatten() else {
        return false;
    };
    let hit = panel_layout(hwnd, &panel).hit(x, y);
    if with_app(|app| std::mem::replace(&mut app.screen_hover, hit) != hit) == Some(true) {
        invalidate();
    }
    // The tab strip still needs its own hover handling.
    y >= area(hwnd).top
}

pub(super) fn on_click(hwnd: HWND, x: i32, y: i32) -> bool {
    let Some(panel) = with_app(|app| current(app).map(|(_, p)| p)).flatten() else {
        return false;
    };
    if y < area(hwnd).top {
        return false;
    }
    if let Some(action) = panel_layout(hwnd, &panel).hit(x, y) {
        on_action(action);
    }
    true
}

/// Where focus goes while a panel shows: the first field.
pub(super) fn focus_target() -> Option<HWND> {
    is_showing().then(|| fields()[0])
}

/// The first field, for a caller that already holds the app and knows a panel shows.
pub(super) fn focus_target_for_panel() -> Option<HWND> {
    Some(fields()[0])
}

// ---- Actions ----

pub(super) fn on_action(action: Action) {
    let Some((note_id, panel)) = with_app(|app| current(app)).flatten() else {
        return;
    };
    if panel.busy() {
        return;
    }
    match action {
        Action::UnlockNote => submit_unlock(&note_id),
        Action::SetPassword => submit_password(&note_id),
        Action::CancelPassword => {
            set_panel(&note_id, None);
            clear_fields();
            layout(main_hwnd());
            restore_focus();
        }
        _ => {}
    }
    invalidate();
}

fn submit_unlock(note_id: &str) {
    let typed = read_edit(fields()[0]);
    if typed.trim().is_empty() {
        set_status(note_id, false, Status::error("Type the note's password."));
        return;
    }
    let found = with_app(|app| {
        let v = app.vault.as_ref()?;
        Some((v.note_lock(note_id)?.clone(), v.header.clone()))
    })
    .flatten();
    let Some((lock, header)) = found else {
        return;
    };
    let id = note_id.to_string();

    // Twenty-four words is the recovery key. Nobody's note password is that.
    if typed.split_whitespace().count() == 24 {
        let entropy = match parse_recovery(&typed) {
            Ok(e) => e,
            Err(message) => {
                set_status(note_id, false, Status::error(message));
                return;
            }
        };
        set_status(note_id, true, Status::info("Checking the recovery key…"));
        spawn(move || Work::NoteKey {
            result: vault::note_key_from_recovery(&header, &lock, &id, &entropy),
            note_id: id,
            recovery: true,
        });
        return;
    }

    let now = now_secs();
    if lock.failures.until > now {
        let wait = lock.failures.until - now;
        set_status(note_id, false, Status::error(format!("Too many wrong passwords. Try again in {wait} seconds.")));
        return;
    }
    set_status(note_id, true, Status::info("Unlocking…"));
    spawn(move || Work::NoteKey {
        result: vault::note_key_from_password(&lock, &id, &typed),
        note_id: id,
        recovery: false,
    });
}

pub(super) fn on_note_key(note_id: &str, recovery: bool, result: Result<Key32, VaultError>) {
    let key = match result {
        Ok(key) => key,
        Err(VaultError::WrongKey) if recovery => {
            set_status(note_id, false, Status::error("That recovery key doesn't open this note."));
            return;
        }
        Err(VaultError::WrongKey) => {
            let delay = with_app(|app| app.vault.as_mut().map(|v| v.note_failure(note_id, now_secs())))
                .flatten()
                .and_then(Result::ok)
                .unwrap_or(1);
            let message = format!(
                "That password doesn't open this note. Wait {delay} second{} before the next try.",
                if delay == 1 { "" } else { "s" }
            );
            set_status(note_id, false, Status::error(message));
            return;
        }
        Err(VaultError::NoEscrow) => {
            set_status(note_id, false, Status::error("This note was locked before recovery keys could open notes. Use its password."));
            return;
        }
        Err(e) => {
            set_status(note_id, false, Status::error(format!("The note couldn't be opened: {e}.")));
            return;
        }
    };

    let opened = with_app(|app| {
        let vault = app.vault.as_mut()?;
        let mut text = match vault.open_note(note_id, key) {
            Ok(t) => t,
            Err(e) => return Some(Err(e)),
        };
        let source = vault.image_source(note_id);
        let ed = app.tabs.iter_mut().find(|e| e.note_id == note_id)?;
        ed.locked = false;
        ed.set_images(source);
        ed.set_text(&text);
        text.zeroize();
        app.note_panel = None;
        // The cleared failure count reaches disk with the next index save.
        app.order_dirty = true;
        Some(Ok(()))
    })
    .flatten();
    match opened {
        Some(Err(e)) => set_status(note_id, false, Status::error(format!("The note couldn't be opened: {e}."))),
        _ => {
            clear_fields();
            schedule_save();
            layout(main_hwnd());
            restore_focus();
        }
    }
}

fn submit_password(note_id: &str) {
    let [pw, confirm] = fields();
    let password = read_edit(pw);
    let again = read_edit(confirm);
    let problem = if password.chars().count() < MIN_PASSWORD {
        Some(format!("Use at least {MIN_PASSWORD} characters."))
    } else if *password != *again {
        Some("The two passwords don't match.".to_string())
    } else {
        None
    };
    if let Some(message) = problem {
        set_status(note_id, false, Status::error(message));
        return;
    }
    let escrow = with_app(|app| app.vault.as_ref().and_then(|v| v.escrow_public())).flatten();
    let Some(escrow) = escrow else {
        set_status(
            note_id,
            false,
            Status::error(
                "Note passwords need a one-time step first: lock Hushpad with Ctrl+L, unlock it \
                 with your recovery key, then try again.",
            ),
        );
        return;
    };
    set_status(note_id, true, Status::info("Setting the password…"));
    let id = note_id.to_string();
    spawn(move || {
        let (key, lock) = vault::new_note_lock(&escrow, &id, &password);
        Work::NoteLock { note_id: id, key, lock }
    });
}

pub(super) fn on_new_lock(note_id: &str, key: Key32, lock: NoteLock) {
    let result = with_app(|app| {
        let ed = app.tabs.iter_mut().find(|e| e.note_id == note_id && !e.is_locked())?;
        let text = ed.text_for_save();
        let vault = app.vault.as_mut()?;
        if let Err(e) = vault.protect_note(note_id, key, lock, &text) {
            return Some(Err(e));
        }
        ed.protected = true;
        ed.unsaved = false;
        // Later images get sealed with the note's own key.
        ed.set_images(vault.image_source(note_id));
        ed.format();
        app.note_panel = None;
        Some(Ok(()))
    })
    .flatten();
    match result {
        Some(Err(e)) => set_status(note_id, false, Status::error(format!("The password couldn't be saved: {e}."))),
        _ => {
            clear_fields();
            layout(main_hwnd());
            restore_focus();
        }
    }
}

// ---- The tab menu's password items ----

/// Shows the set-password panel for tab `index`.
pub(super) fn begin_set_password(index: usize) {
    let id = with_app(|app| {
        activate(app, index);
        app.tabs.get(index).map(|e| e.note_id.clone())
    })
    .flatten();
    let Some(id) = id else {
        return;
    };
    set_panel(
        &id,
        Some(Panel::SetPassword {
            busy: false,
            status: Status::default(),
        }),
    );
    clear_fields();
    layout(main_hwnd());
    restore_focus();
}

/// Removes tab `index`'s password after a warning.
pub(super) fn remove_password(index: usize) {
    let answer = unsafe {
        capture_box(
            Some(main_hwnd()),
            w!("Remove this note's password?\n\nAnyone who unlocks Hushpad will be able to read it."),
            w!("Hushpad"),
            MB_OKCANCEL | MB_ICONWARNING,
        )
    };
    if answer != IDOK {
        return;
    }
    let result = with_app(|app| {
        let ed = app.tabs.get_mut(index)?;
        let text = ed.text_for_save();
        let vault = app.vault.as_mut()?;
        if let Err(e) = vault.unprotect_note(&ed.note_id, &text) {
            return Some(Err(e));
        }
        ed.protected = false;
        ed.unsaved = false;
        ed.set_images(vault.image_source(&ed.note_id));
        ed.format();
        Some(Ok(()))
    })
    .flatten();
    if let Some(Err(e)) = result {
        session::info_box(&format!("The password couldn't be removed: {e}."));
    }
    invalidate();
}

/// Saves tab `index`, wipes its text from memory, and forgets its key, so
/// it needs the password again.
pub(super) fn relock(index: usize) {
    session::save_all();
    let still_unsaved = with_app(|app| app.tabs.get(index).is_some_and(|e| e.unsaved)).unwrap_or(true);
    if still_unsaved {
        session::info_box("The note couldn't be saved, so it stays open.");
        return;
    }
    let Some(id) = with_app(|app| app.tabs.get(index).map(|e| e.note_id.clone())).flatten() else {
        return;
    };
    let Some(mut placeholder) = Editor::new(main_hwnd(), id.clone(), with_app(|app| app.settings.wrap_long_lines).unwrap_or(true)) else {
        return;
    };
    placeholder.set_locked();
    let old = with_app(|app| {
        if let Some(v) = app.vault.as_mut() {
            v.close_note(&id);
        }
        let slot = app.tabs.get_mut(index)?;
        Some(std::mem::replace(slot, placeholder))
    })
    .flatten();
    if let Some(old) = old {
        old.wipe();
    }
    clear_fields();
    layout(main_hwnd());
    restore_focus();
}

/// The password fields: Enter runs the panel's main button, Tab moves
/// between the two fields, Esc cancels setting a password or hides the window.
pub(super) unsafe extern "system" fn field_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match msg {
        WM_KEYDOWN => match VIRTUAL_KEY(wparam.0 as u16) {
            VK_RETURN => {
                let action = with_app(|app| current(app).map(|(_, p)| p)).flatten().map(|p| match p {
                    Panel::Unlock { .. } => Action::UnlockNote,
                    Panel::SetPassword { .. } => Action::SetPassword,
                });
                if let Some(action) = action {
                    on_action(action);
                }
                return LRESULT(0);
            }
            VK_TAB => {
                let [pw, confirm] = fields();
                let next = if hwnd == pw { confirm } else { pw };
                if unsafe { IsWindowVisible(next) }.as_bool() {
                    unsafe {
                        let _ = SetFocus(Some(next));
                    }
                }
                return LRESULT(0);
            }
            VK_ESCAPE => {
                let setting = with_app(|app| matches!(current(app), Some((_, Panel::SetPassword { .. })))).unwrap_or(false);
                if setting {
                    on_action(Action::CancelPassword);
                } else {
                    hide();
                }
                return LRESULT(0);
            }
            _ => {}
        },
        // Enter, Esc and Tab would otherwise beep.
        WM_CHAR if matches!(wparam.0, 0x0D | 0x1B | 0x09) => return LRESULT(0),
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}
