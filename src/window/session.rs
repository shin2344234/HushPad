//! Vault sessions: first-run setup, unlocking, locking, saving, and the
//! inactivity timer. A child of `window` so it can use the window's state.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use bip39::Mnemonic;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_SPACE;
use windows::Win32::UI::WindowsAndMessaging::{MB_DEFBUTTON2, MB_ICONINFORMATION, PostMessageW, SetWindowTextW};
use zeroize::{Zeroize, Zeroizing};

use super::*;
use crate::hello::{self, HelloError};
use crate::editor::Sealed;
use crate::screens::{Action, Status};
use crate::vault::{self, Error as VaultError, Key32, LOCK_STEPS, RECOVERY_KDF};

thread_local! {
    static DIR: RefCell<PathBuf> = RefCell::new(vault::default_dir());
    /// Hello is waiting for the window to come to the foreground.
    static HELLO_ON_ACTIVATE: Cell<bool> = const { Cell::new(false) };
    /// Each note's undo history, sealed under the vault key at a lock (D-314). It lives outside the
    /// tabs because unlock builds new editors. Ciphertext only, never written to disk.
    static SEALED_HISTORY: RefCell<HashMap<String, Sealed>> = RefCell::new(HashMap::new());
}

fn dir() -> PathBuf {
    DIR.with(|d| d.borrow().clone())
}

pub(super) fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub(super) fn info_box(text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    unsafe {
        capture_box(Some(main_hwnd()), PCWSTR(wide.as_ptr()), w!("Hushpad"), MB_OK | MB_ICONINFORMATION);
    }
}

// ---- Background jobs ----

pub(super) struct HelloFailure {
    message: String,
    /// Hello's key is gone or no longer matches, so set it up again after
    /// the next recovery unlock.
    broken: bool,
}

pub(super) enum Work {
    Setup {
        vault: Result<Vault, String>,
        hello: Result<(), HelloError>,
    },
    Hello(Result<Vault, HelloFailure>),
    /// The outcome, and whether Hello's key was missing so it needs setting up again.
    Recovery(vault::Recovery, bool),
    /// Recovery didn't run, and no wrong key was counted.
    RecoveryStopped(String),
    Reenroll(Result<(Key32, [u8; 32]), HelloError>),
    /// A protected note's key, from its password or the recovery key.
    NoteKey {
        note_id: String,
        recovery: bool,
        result: Result<Key32, VaultError>,
    },
    /// A new password lock for a note.
    NoteLock {
        note_id: String,
        key: Key32,
        lock: vault::NoteLock,
    },
}

static WORK: Mutex<Vec<Work>> = Mutex::new(Vec::new());

/// A vault made at first run whose Windows Hello step failed. It stays here,
/// closed, until Hello enrolls.
static PENDING: Mutex<Option<Vault>> = Mutex::new(None);

/// What first-run setup does once Hello has answered.
#[derive(Debug, PartialEq)]
enum SetupNext {
    Unlock,
    NeedsHello(String),
}

fn setup_next(hello: Result<(), HelloError>) -> SetupNext {
    match hello {
        Ok(()) => SetupNext::Unlock,
        Err(HelloError::Canceled) => SetupNext::NeedsHello("Windows Hello was cancelled.".into()),
        Err(e) => SetupNext::NeedsHello(e.to_string()),
    }
}

/// Runs `job` on its own thread and hands the result back through
/// WM_WORK_DONE. Argon2 takes about a second, and Windows Hello blocks
/// until the person answers its prompt.
pub(super) fn spawn(job: impl FnOnce() -> Work + Send + 'static) {
    let hwnd = main_hwnd().0 as usize;
    std::thread::spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let result = job();
        WORK.lock().expect("no thread panics while holding this lock").push(result);
        unsafe {
            let _ = PostMessageW(Some(HWND(hwnd as _)), WM_WORK_DONE, WPARAM(0), LPARAM(0));
        }
    });
}

fn set_busy(busy: bool, status: Status) {
    with_app(|app| {
        if let Some(screen) = &mut app.screen {
            screen.set_busy(busy, status);
        }
    });
    // A status line changes the screen's height, which moves the field.
    place_recovery_edit(main_hwnd());
    invalidate();
}

fn fail(status: Status) {
    set_busy(false, status);
}

pub(super) fn on_work_done() {
    let jobs = std::mem::take(&mut *WORK.lock().expect("no thread panics while holding this lock"));
    for job in jobs {
        match job {
            Work::Setup { vault: Ok(mut v), hello } => match setup_next(hello) {
                SetupNext::Unlock => {
                    // Settings picked from the tray during setup apply now.
                    if let Some(settings) = with_app(|app| app.settings.clone()) {
                        v.header.settings = settings;
                        let _ = v.write_header();
                    }
                    unlock(v);
                }
                SetupNext::NeedsHello(message) => {
                    *PENDING.lock().expect("no thread panics while holding this lock") = Some(v);
                    with_app(|app| app.screen = Some(Screen::NeedsHello { busy: false, status: Status::error(message) }));
                    layout(main_hwnd());
                    invalidate();
                }
            },
            Work::Setup { vault: Err(e), .. } => fail(Status::error(format!("The vault couldn't be created: {e}"))),
            Work::Hello(Ok(v)) => unlock(v),
            Work::Hello(Err(f)) => {
                with_app(|app| {
                    if let Some(Screen::Locked { hello_broken, .. }) = &mut app.screen {
                        *hello_broken |= f.broken;
                    }
                });
                fail(Status::error(f.message));
            }
            Work::Recovery(vault::Recovery::Opened(v), hello_gone) => {
                let v = *v;
                let broken = with_app(|app| matches!(app.screen, Some(Screen::Locked { hello_broken: true, .. })))
                    .unwrap_or(false);
                let reenroll = broken || hello_gone || v.header.hello_challenge().is_none();
                unlock(v);
                if reenroll {
                    let owner = prompt_owner();
                    spawn(move || Work::Reenroll(hello::enroll(owner)));
                }
            }
            Work::Recovery(vault::Recovery::Wrong(outcome), _) => wrong_recovery_key(outcome),
            Work::Recovery(vault::Recovery::Wait(secs), _) => {
                fail(Status::error(format!("Too many wrong keys. Try again in {secs} seconds.")))
            }
            Work::Recovery(vault::Recovery::Failed(e), _) => fail(Status::error(e.to_string())),
            Work::RecoveryStopped(message) => fail(Status::error(message)),
            Work::Reenroll(Ok((key, challenge))) => {
                if let Some(Some(Err(e))) = with_app(|app| app.vault.as_mut().map(|v| v.set_hello(&key, &challenge))) {
                    info_box(&format!("Windows Hello couldn't be saved for next time: {e}"));
                }
            }
            Work::Reenroll(Err(HelloError::Unsupported)) => {}
            Work::Reenroll(Err(e)) => {
                info_box(&format!("Windows Hello couldn't be set up again. {e}\n\nYou can keep using your recovery key."))
            }
            Work::NoteKey { note_id, recovery, result } => note_lock::on_note_key(&note_id, recovery, result),
            Work::NoteLock { note_id, key, lock } => note_lock::on_new_lock(&note_id, key, lock),
        }
    }
}

// ---- Starting up ----

fn setup_screen() -> Screen {
    let entropy = Zeroizing::new(vault::random::<32>());
    let mnemonic = Mnemonic::from_entropy(entropy.as_ref()).expect("32 bytes is a valid BIP-39 entropy length");
    Screen::Setup {
        words: Zeroizing::new(mnemonic.words().map(String::from).collect()),
        entropy,
        confirmed: false,
        busy: false,
        status: Status::default(),
    }
}

fn locked_screen(hello: bool, status: Status) -> Screen {
    Screen::Locked {
        // Without Hello the recovery key is the only way in, so show its field.
        recovery: !hello,
        busy: false,
        status,
        hello,
        hello_broken: false,
    }
}

/// Picks the first screen: setup on first run, the lock screen after that.
pub fn start(hidden: bool) {
    #[cfg(not(debug_assertions))]
    super::settings::move_old_startup_entry();
    let dir = dir();
    // A vault.json lost from a folder that still has notes comes back from the
    // copy kept at the last unlock. Without one the folder is damaged, and
    // setup there would orphan the notes (SR-12).
    let restored = vault::restore_backup(&dir);
    let screen = if !restored && vault::damaged(&dir) {
        locked_screen(
            false,
            Status::error(
                "This vault folder has notes but no vault.json, so Hushpad can't open it. Restore vault.json from a backup or from your sync client's trash. Hushpad won't set up a new vault over these notes."
                    .to_string(),
            ),
        )
    } else if vault::exists(&dir) {
        match vault::read_header(&dir) {
            Ok(header) => {
                with_app(|app| app.settings = header.settings.clone());
                apply_window_settings();
                locked_screen(header.hello_challenge().is_some(), Status::default())
            }
            Err(e) => locked_screen(false, Status::error(format!("Hushpad can't read its vault: {e}."))),
        }
    } else {
        setup_screen()
    };
    let setup = matches!(screen, Screen::Setup { .. });
    with_app(|app| app.screen = Some(screen));
    layout(main_hwnd());
    if setup || !hidden {
        show(main_hwnd());
    }
}

/// Debug builds: use a vault folder other than %APPDATA%\Hushpad, and keep
/// the window on top so a background launch stays visible for screenshots.
#[cfg(debug_assertions)]
pub fn use_test_vault(path: PathBuf) {
    DIR.with(|d| *d.borrow_mut() = path);
    float_on_top();
}

#[cfg(debug_assertions)]
fn float_on_top() {
    unsafe {
        let _ = SetWindowPos(
            main_hwnd(),
            Some(windows::Win32::UI::WindowsAndMessaging::HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOSIZE | windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE | SWP_NOACTIVATE,
        );
    }
}

/// The sample note's password, "sample" unless NM_SAMPLE_PW sets another for
/// tools\memscan.ps1. The variable is removed once read, so the environment
/// block does not keep a copy for the scan to find.
#[cfg(debug_assertions)]
fn sample_password() -> Zeroizing<String> {
    let password = std::env::var("NM_SAMPLE_PW").unwrap_or_else(|_| "sample".into());
    // SAFETY: the sample starts before any other thread reads the environment.
    unsafe { std::env::remove_var("NM_SAMPLE_PW") };
    Zeroizing::new(password)
}

/// Debug builds: a throwaway vault in the temp folder with sample notes,
/// already unlocked. For checking rendering without touching real notes.
#[cfg(debug_assertions)]
pub fn start_sample(samples: &[&str]) {
    let dir = std::env::temp_dir().join("Hushpad-sample");
    let _ = vault::wipe(&dir);
    DIR.with(|d| *d.borrow_mut() = dir.clone());
    let fast = vault::KdfParams { m_kib: 64, t: 1, p: 1 };
    let Ok(mut v) = Vault::create(&dir, &[0u8; 32], fast) else {
        return;
    };
    let ids: Vec<String> = samples.iter().map(|_| vault::new_note_id()).collect();
    for (i, (id, raw)) in ids.iter().zip(samples).enumerate() {
        // Wiped like real note text, so memory checks see only what the app
        // leaves. The room for an image line keeps it from growing, which
        // would free an unwiped copy.
        let mut text = Zeroizing::new(String::with_capacity(raw.len() + 128));
        text.extend(raw.chars().map(|c| if c == '\r' { '\n' } else { c }));
        // The first note gets an image under its first line.
        if i == 0
            && let Ok(image) = v.save_image(id, &crate::images::sample_png())
            && let Some(at) = text.find('\n')
        {
            text.insert_str(at + 1, &format!("![image](nm:{image})\nText under the image.\n"));
        }
        // The last note ends on an image, the case with no line below it.
        if i == samples.len() - 1
            && let Ok(image) = v.save_image(id, &crate::images::sample_png())
        {
            text.push_str(&format!("\n![image](nm:{image})"));
        }
        let _ = v.save_note(id, &text);
    }
    // Sample notes hold nothing private, and screenshots of them are the point.
    v.header.settings.hide_from_capture = false;
    // unlock() writes the in-memory settings over the header when they
    // differ, so they start as the sample's, as they do after read_header.
    let settings = v.header.settings.clone();
    with_app(|app| app.settings = settings);
    // NM_SAMPLE_TAB picks which sample opens, for screenshots of the others.
    let active = std::env::var("NM_SAMPLE_TAB").ok().and_then(|t| t.parse().ok()).unwrap_or(0);
    let _ = v.save_index(&ids, active);
    // The second note has a password, "sample".
    if let (Some(id), Some(escrow)) = (ids.get(1), v.escrow_public()) {
        let (key, lock) = vault::sample_note_lock(&escrow, id, &sample_password());
        let _ = v.protect_note(id, key, lock, &Zeroizing::new(samples[1].replace('\r', "\n")));
        v.close_note(id);
    }
    unlock(v);
    show(main_hwnd());
    with_app(|app| {
        // Park the caret on the first blank line so the top of the note renders.
        if let Some(blank) = samples[0].find("\r\r")
            && let Some(ed) = app.tabs.get_mut(0)
        {
            ed.select_and_reveal(blank as u32 + 1, blank as u32 + 1);
            unsafe {
                // WM_VSCROLL with SB_TOP.
                SendMessageW(ed.hwnd, 0x0115, Some(WPARAM(6)), Some(LPARAM(0)));
            }
        }
    });
    float_on_top();
    if std::env::var_os("NM_SAMPLE_SETTINGS").is_some() {
        super::settings::open();
    }
    // NM_SAMPLE_FIND opens Ctrl+Shift+F searching for its value.
    if let Ok(needle) = std::env::var("NM_SAMPLE_FIND") {
        super::find_all::open();
        let wide: Vec<u16> = needle.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let _ = SetWindowTextW(H.with(|h| h.find_edit.get()), PCWSTR(wide.as_ptr()));
        }
    }
}

pub(super) fn register(hwnd: HWND) {
    unsafe {
        let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
        SetTimer(Some(hwnd), TIMER_LOCK, 1000, None);
    }
    note_input();
}

pub(super) fn unregister(hwnd: HWND) {
    unsafe {
        let _ = WTSUnRegisterSessionNotification(hwnd);
    }
}

/// Showing the lock screen starts Windows Hello right away, as long as Note
/// Master is the foreground window. Windows opens the prompt behind the
/// foreground app otherwise, so wait for the window to be activated.
pub(super) fn on_shown() {
    let ready = with_app(|app| {
        matches!(
            app.screen,
            Some(Screen::Locked {
                recovery: false,
                busy: false,
                hello: true,
                hello_broken: false,
                ..
            })
        )
    })
    .unwrap_or(false);
    if !ready {
        return;
    }
    if super::is_foreground() {
        HELLO_ON_ACTIVATE.with(|h| h.set(false));
        begin_hello();
    } else {
        HELLO_ON_ACTIVATE.with(|h| h.set(true));
    }
}

pub(super) fn on_activated() {
    if HELLO_ON_ACTIVATE.with(|h| h.replace(false)) {
        on_shown();
    }
}

// ---- Unlocking ----

/// The window Hello's prompt belongs to, as a plain number so it can cross threads.
fn prompt_owner() -> Option<usize> {
    Some(main_hwnd().0 as usize)
}

fn begin_hello() {
    let dir = dir();
    let owner = prompt_owner();
    set_busy(true, Status::info("Waiting for Windows Hello…"));
    spawn(move || Work::Hello(hello_unlock(&dir, owner)));
}

fn hello_unlock(dir: &std::path::Path, owner: Option<usize>) -> Result<Vault, HelloFailure> {
    let failure = |message: String, broken: bool| HelloFailure { message, broken };
    let header = vault::read_header(dir).map_err(|e| failure(e.to_string(), false))?;
    let challenge = header
        .hello_challenge()
        .ok_or_else(|| failure("Windows Hello isn't set up for this vault. Use your recovery key.".into(), true))?;
    let key = hello::unlock_key(&challenge, owner).map_err(|e| {
        let broken = matches!(e, HelloError::NotFound);
        failure(e.to_string(), broken)
    })?;
    Vault::open_with_hello(dir, header, &key).map_err(|e| match e {
        VaultError::WrongKey => failure(
            "Windows Hello's key no longer matches this vault. Use your recovery key, and Hello will be set up again. If you didn't change your Windows Hello PIN, someone may have edited vault.json."
                .into(),
            true,
        ),
        other => failure(other.to_string(), false),
    })
}

fn retry_hello() {
    let Some(mut vault) = PENDING.lock().expect("no thread panics while holding this lock").take() else {
        return;
    };
    set_busy(true, Status::info("Windows Hello will ask you to confirm it's you."));
    let owner = prompt_owner();
    spawn(move || {
        let hello = hello::enroll(owner).and_then(|(key, challenge)| {
            vault.set_hello(&key, &challenge).map_err(|e| HelloError::Failed(e.to_string()))
        });
        Work::Setup { vault: Ok(vault), hello }
    });
}

fn open_sign_in_settings() {
    unsafe {
        ShellExecuteW(None, w!("open"), w!("ms-settings:signinoptions"), None, None, SW_SHOWNORMAL);
    }
}

fn begin_setup() {
    let entropy = with_app(|app| match &app.screen {
        Some(Screen::Setup {
            entropy,
            confirmed: true,
            busy: false,
            ..
        }) => Some(Zeroizing::new(**entropy)),
        _ => None,
    })
    .flatten();
    let Some(entropy) = entropy else {
        return;
    };
    set_busy(true, Status::info("Creating your vault. Windows Hello will ask you to confirm it's you."));
    let dir = dir();
    let owner = prompt_owner();
    spawn(move || {
        let mut vault = match Vault::create(&dir, &entropy, RECOVERY_KDF) {
            Ok(v) => v,
            Err(e) => {
                return Work::Setup {
                    vault: Err(e.to_string()),
                    hello: Ok(()),
                };
            }
        };
        let hello = hello::enroll(owner).and_then(|(key, challenge)| {
            vault.set_hello(&key, &challenge).map_err(|e| HelloError::Failed(e.to_string()))
        });
        Work::Setup { vault: Ok(vault), hello }
    });
}

pub(super) fn read_edit(edit: HWND) -> Zeroizing<String> {
    unsafe {
        let len = GetWindowTextLengthW(edit);
        let mut buf = Zeroizing::new(vec![0u16; len as usize + 1]);
        let n = GetWindowTextW(edit, &mut buf);
        Zeroizing::new(String::from_utf16_lossy(&buf[..n.max(0) as usize]))
    }
}

fn clear_recovery_edit() {
    unsafe {
        let _ = SetWindowTextW(H.with(|h| h.recovery_edit.get()), w!(""));
    }
}

/// Turns typed recovery words into the key's 32 bytes, or a message saying
/// what's wrong with them.
pub(super) fn parse_recovery(typed: &str) -> Result<Zeroizing<[u8; 32]>, String> {
    let words: Zeroizing<Vec<String>> = Zeroizing::new(typed.split_whitespace().map(str::to_lowercase).collect());
    if words.len() != 24 {
        let n = words.len();
        return Err(format!("That's {n} word{}. The recovery key has 24.", if n == 1 { "" } else { "s" }));
    }
    let phrase = Zeroizing::new(words.join(" "));
    match Mnemonic::parse_normalized(&phrase) {
        Ok(m) => {
            let bytes = Zeroizing::new(m.to_entropy());
            <[u8; 32]>::try_from(bytes.as_slice())
                .map(Zeroizing::new)
                .map_err(|_| "That doesn't look like a recovery key.".to_string())
        }
        Err(bip39::Error::UnknownWord(i)) => Err(format!("Word {} isn't in the recovery word list. Check its spelling.", i + 1)),
        Err(bip39::Error::InvalidChecksum) => {
            Err("Those are all recovery words, but not a valid key. Check for a swapped or mistyped word.".into())
        }
        Err(_) => Err("That doesn't look like a recovery key.".into()),
    }
}

fn submit_recovery() {
    let typed = read_edit(H.with(|h| h.recovery_edit.get()));
    let entropy = match parse_recovery(&typed) {
        Ok(e) => e,
        Err(message) => {
            fail(Status::error(message));
            return;
        }
    };

    let dir = dir();
    let owner = prompt_owner();
    set_busy(true, Status::info("Unlocking. Windows Hello may ask you to confirm it's you."));
    spawn(move || recovery_unlock(&dir, &entropy, owner));
}

/// Windows Hello holds the key to the wrong-key counter (D-030), so the
/// recovery key needs a Hello prompt first. A canceled prompt stops here and
/// counts nothing. A Hello that is gone or unsupported counts under D-031.
fn recovery_unlock(dir: &std::path::Path, entropy: &[u8; 32], owner: Option<usize>) -> Work {
    let header = match vault::read_header(dir) {
        Ok(h) => h,
        Err(e) => return Work::RecoveryStopped(format!("Hushpad can't read its vault: {e}.")),
    };
    let mut hello_gone = false;
    let hello_key = match header.hello_challenge() {
        None => {
            hello_gone = true;
            None
        }
        Some(challenge) => match hello::unlock_key(&challenge, owner) {
            Ok(key) => Some(key),
            Err(HelloError::Unsupported | HelloError::NotFound) => {
                hello_gone = true;
                None
            }
            Err(e) => {
                return Work::RecoveryStopped(format!(
                    "{e} The recovery key needs Windows Hello to check how many wrong keys were tried."
                ));
            }
        },
    };
    Work::Recovery(vault::recover(dir, entropy, hello_key.as_deref(), now_secs()), hello_gone)
}

/// A valid recovery key that isn't this vault's. Delays grow from 1 second
/// to 5 minutes. The opt-in wipe, or the three tries allowed without Hello,
/// erase the vault once their limit is reached.
fn wrong_recovery_key(outcome: vault::RecoveryFailure) {
    match outcome {
        vault::RecoveryFailure::Erased => {
            with_app(|app| {
                app.settings = Settings::default();
                app.screen = Some(setup_screen());
            });
            layout(main_hwnd());
            info_box("That was the last wrong recovery key allowed, so Hushpad deleted the vault.");
        }
        vault::RecoveryFailure::Wait(delay) => fail(Status::error(format!(
            "That recovery key doesn't open this vault. Wait {delay} second{} before the next try.",
            if delay == 1 { "" } else { "s" }
        ))),
        vault::RecoveryFailure::TriesLeft(n) => fail(Status::error(format!(
            "That recovery key doesn't open this vault. Windows Hello isn't available to check the count, so {n} more wrong key{} will delete the vault.",
            if n == 1 { "" } else { "s" }
        ))),
    }
}

fn unlock(mut v: Vault) {
    let hwnd = main_hwnd();
    // The header was checked when the vault opened. A setting changed on the
    // lock screen waited in memory for this moment, because the header's tag
    // needs the vault key.
    if let Some(chosen) = with_app(|app| app.settings.clone())
        && chosen != v.header.settings
    {
        v.header.settings = chosen;
        let _ = v.write_header();
    }
    v.set_floor_store(Box::new(super::rollback::Registry));
    let mut loaded = match v.load() {
        Ok(l) => l,
        Err(e) => {
            fail(Status::error(format!("Your notes couldn't be opened: {e}.")));
            return;
        }
    };
    let wrap = v.header.settings.wrap_long_lines;
    let mut editors = Vec::new();
    // A history for a note that is gone, or that does not open, is dropped here.
    let mut sealed = SEALED_HISTORY.with(|m| std::mem::take(&mut *m.borrow_mut()));
    for (id, text) in &loaded.notes {
        if let Some(mut ed) = Editor::new(hwnd, id.clone(), wrap) {
            match text {
                Some(text) => {
                    ed.set_images(v.image_source(id));
                    ed.set_text(text);
                    if let Some(sealed) = sealed.remove(id) {
                        ed.restore_history(&v, sealed);
                    }
                }
                None => ed.set_locked(),
            }
            editors.push(ed);
        }
    }
    for text in loaded.notes.iter_mut().filter_map(|(_, t)| t.as_mut()) {
        text.zeroize();
    }
    let fresh = editors.is_empty();
    if fresh {
        let id = vault::new_note_id();
        if let Some(mut ed) = Editor::new(hwnd, id.clone(), wrap) {
            ed.set_images(v.image_source(&id));
            ed.unsaved = true;
            editors.push(ed);
        }
    }

    let settings = v.header.settings.clone();
    with_app(|app| {
        app.tabs = editors;
        app.vault = Some(v);
        app.screen = None;
        app.screen_hover = None;
        app.settings = settings;
        app.order_dirty = fresh;
        let target = loaded.active.min(app.tabs.len().saturating_sub(1));
        // Point `active` at the target first so activate only shows it.
        app.active = target;
        activate(app, target);
    });
    apply_window_settings();
    clear_recovery_edit();
    note_input();
    layout(hwnd);
    restore_focus();
    if fresh {
        schedule_save();
    }
    if !loaded.warnings.is_empty() {
        info_box(&loaded.warnings.join("\n\n"));
    }
}

// ---- Locking ----

/// Saves, wipes every open note from memory, drops the vault key, and
/// shows the lock screen.
pub fn lock() {
    lock_with(false);
}

/// Whether a lock goes ahead. A failing save holds every lock unless the
/// person chose to lose the unsaved edits.
pub(super) fn lock_allowed(save_failing: bool, forced: bool) -> bool {
    forced || !save_failing
}

/// Ctrl+L and the tray's Lock now. While a save is failing it asks first,
/// with Stay open as the default button.
pub fn lock_asking() {
    if with_app(|app| app.vault.is_none()).unwrap_or(true) {
        return;
    }
    save_all();
    if H.with(|h| h.save_failing.get()) {
        let answer = unsafe {
            capture_box(
                Some(main_hwnd()),
                w!("Your notes aren't saved yet. Lock anyway and lose the unsaved edits, or stay open and keep trying to save?\n\nYes locks and loses the edits. No stays open."),
                w!("Hushpad"),
                MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
            )
        };
        if answer != IDYES {
            return;
        }
        lock_with(true);
        return;
    }
    lock_with(false);
}

fn lock_with(forced: bool) {
    if with_app(|app| app.vault.is_none()).unwrap_or(true) {
        return;
    }
    save_all();
    if !lock_allowed(H.with(|h| h.save_failing.get()), forced) {
        return;
    }
    if with_app(|app| app.find_open).unwrap_or(false) {
        close_find();
    }
    super::library_panel::close();
    let taken = with_app(|app| {
        let hello = app.vault.as_ref().is_some_and(|v| v.header.hello_challenge().is_some());
        let vault = app.vault.take();
        let tabs = std::mem::take(&mut app.tabs);
        app.active = 0;
        app.hover = Hit::None;
        app.press = None;
        app.note_panel = None;
        app.settings_page = None;
        app.screen = Some(locked_screen(hello, Status::default()));
        (tabs, vault)
    });
    let Some((tabs, vault)) = taken else {
        return;
    };
    let histories: HashMap<String, Sealed> = match &vault {
        Some(v) => tabs.iter().filter_map(|ed| Some((ed.note_id.clone(), ed.seal_history(v)?))).collect(),
        None => HashMap::new(),
    };
    SEALED_HISTORY.with(|m| *m.borrow_mut() = histories);
    for ed in tabs {
        ed.wipe();
    }
    // Dropping the vault zeroes its key and every opened note's key.
    drop(vault);
    clear_clipboard();
    note_lock::clear_fields();
    layout(main_hwnd());
    restore_focus();
}

/// Windows is locking, sleeping, or switching users.
pub(super) fn lock_for_system_event() {
    let should = with_app(|app| {
        let timed = LOCK_STEPS.get(app.settings.lock_after).is_some_and(|s| s.0.is_some());
        app.vault.is_some() && (timed || app.settings.lock_on_sleep)
    })
    .unwrap_or(false);
    if should {
        lock();
    }
}

pub fn note_input() {
    let now = unsafe { GetTickCount64() };
    H.with(|h| h.last_input.set(now));
}

pub(super) fn check_inactivity() {
    let idle_ms = unsafe { GetTickCount64() }.saturating_sub(H.with(|h| h.last_input.get()));
    let due = with_app(|app| {
        app.vault.is_some()
            && LOCK_STEPS
                .get(app.settings.lock_after)
                .and_then(|s| s.0)
                .is_some_and(|secs| idle_ms >= secs * 1000)
    })
    .unwrap_or(false);
    if due {
        lock();
    }
}

// ---- Saving ----

/// What the window does after a save attempt.
#[derive(Debug, PartialEq)]
pub(super) struct SaveNext {
    /// The red not-saved bar shows.
    pub bar: bool,
    /// Milliseconds until the next try, or None when nothing is left to retry.
    pub retry_ms: Option<u32>,
}

pub(super) fn save_next(ok: bool) -> SaveNext {
    if ok {
        SaveNext { bar: false, retry_ms: None }
    } else {
        SaveNext { bar: true, retry_ms: Some(SAVE_RETRY_MS) }
    }
}

/// A write failed. Show the bar. `save_all` keeps retrying.
pub(super) fn report_save_error(_app: &mut App, _e: &VaultError) {
    H.with(|h| h.save_failing.set(true));
    invalidate();
}

/// Rebuilds the layout when the bar appeared or went away.
fn sync_save_bar() {
    let on = H.with(|h| h.save_failing.get());
    if H.with(|h| h.save_bar_laid_out.replace(on)) != on {
        layout(main_hwnd());
    }
}

pub(super) fn paint_save_bar(hwnd: HWND, hdc: HDC, rc: RECT, font: HFONT) {
    let dpi = dpi_of(hwnd);
    let bar = RECT { top: rc.bottom - scale(BAR_H, dpi), ..rc };
    let brush = unsafe { CreateSolidBrush(crate::theme::save_bar_bg()) };
    let mut text: Vec<u16> = "Your notes aren't saved yet. Hushpad will keep trying every 5 seconds.".encode_utf16().collect();
    let mut r = RECT { left: bar.left + scale(PAD, dpi), right: bar.right - scale(PAD, dpi), ..bar };
    unsafe {
        FillRect(hdc, &bar, brush);
        let _ = DeleteObject(brush.into());
        let old = SelectObject(hdc, font.into());
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, crate::theme::save_bar_text());
        DrawTextW(hdc, &mut text, &mut r, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(hdc, old);
    }
}

/// Writes every changed note, then the note list.
pub fn save_all() {
    let result = with_app(|app| {
        let outcome = (|| -> Result<(), VaultError> {
            let Some(vault) = app.vault.as_mut() else {
                return Ok(());
            };
            let mut wrote = app.order_dirty;
            for ed in app.tabs.iter_mut().filter(|e| e.unsaved) {
                let text = ed.text_for_save();
                vault.save_note(&ed.note_id, &text)?;
                ed.unsaved = false;
                wrote = true;
            }
            if wrote {
                let order: Vec<String> = app.tabs.iter().map(|e| e.note_id.clone()).collect();
                vault.save_index(&order, app.active)?;
                app.order_dirty = false;
            }
            Ok(())
        })();
        match save_next(outcome.is_ok()) {
            SaveNext { bar: false, .. } => H.with(|h| h.save_failing.set(false)),
            SaveNext { retry_ms: Some(_), .. } => {
                if let Err(e) = &outcome {
                    report_save_error(app, e);
                }
                schedule_save_retry();
            }
            SaveNext { .. } => {}
        }
    });
    sync_save_bar();
    if result.is_none() {
        // The state was busy. Try again shortly.
        schedule_save();
    }
}

// ---- Settings ----

pub(super) fn update_settings(change: impl FnOnce(&mut Settings)) {
    let result = with_app(|app| {
        change(&mut app.settings);
        let settings = app.settings.clone();
        if let Some(v) = app.vault.as_mut() {
            v.header.settings = settings;
            v.write_header()
        } else {
            // Locked, or first run: the header's tag needs the vault key, so
            // the setting goes in at the next unlock or when the vault is created.
            Ok(())
        }
    });
    // A new timer setting counts from now.
    note_input();
    if let Some(Err(e)) = result {
        info_box(&format!("The setting couldn't be saved: {e}"));
    }
}

pub(super) fn set_lock_after(step: usize) {
    update_settings(|s| s.lock_after = step);
}

pub(super) fn toggle_lock_on_sleep() {
    update_settings(|s| s.lock_on_sleep = !s.lock_on_sleep);
}

// ---- The setup and lock screens ----

fn screen_fonts() -> screens::Fonts {
    H.with(|h| screens::Fonts {
        title: h.title_font.get(),
        body: h.field_font.get(),
    })
}

fn screen_area(hwnd: HWND) -> RECT {
    RECT {
        top: scale(STRIP_H, dpi_of(hwnd)),
        ..client_rect(hwnd)
    }
}

fn screen_layout(hwnd: HWND) -> Option<screens::Layout> {
    let fonts = screen_fonts();
    let dpi = dpi_of(hwnd);
    let area = screen_area(hwnd);
    unsafe {
        let hdc = GetDC(Some(hwnd));
        let layout = with_app(|app| app.screen.as_ref().map(|s| screens::layout(s, hdc, area, dpi, &fonts))).flatten();
        ReleaseDC(Some(hwnd), hdc);
        layout
    }
}

pub(super) fn paint_screen(hwnd: HWND, hdc: HDC, _rc: RECT, screen: &Screen, hover: Option<Action>) {
    let fonts = screen_fonts();
    let dpi = dpi_of(hwnd);
    let layout = screens::layout(screen, hdc, screen_area(hwnd), dpi, &fonts);
    screens::paint(hdc, &layout, &fonts, hover, dpi);
}

/// Moves the recovery field into place, or hides it.
pub(super) fn place_recovery_edit(hwnd: HWND) {
    let edit = H.with(|h| h.recovery_edit.get());
    let field = screen_layout(hwnd).and_then(|l| l.fields.first().copied());
    unsafe {
        match field {
            Some(r) => {
                let dpi = dpi_of(hwnd);
                let inset = scale(10, dpi);
                let line = scale(FIELD_PT * 96 / 72 + 6, dpi);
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

fn set_recovery_mode(on: bool) {
    with_app(|app| {
        if let Some(Screen::Locked { recovery, status, .. }) = &mut app.screen {
            *recovery = on;
            *status = Status::default();
        }
    });
    clear_recovery_edit();
    layout(main_hwnd());
    restore_focus();
}

fn on_action(action: Action) {
    if with_app(|app| app.screen.as_ref().is_some_and(Screen::busy)).unwrap_or(true) {
        return;
    }
    match action {
        Action::ToggleConfirm => {
            with_app(|app| {
                if let Some(Screen::Setup { confirmed, .. }) = &mut app.screen {
                    *confirmed = !*confirmed;
                }
            });
        }
        Action::Continue => begin_setup(),
        Action::RetryHello => retry_hello(),
        Action::OpenSignInSettings => open_sign_in_settings(),
        Action::Hello => begin_hello(),
        Action::ShowRecovery => set_recovery_mode(true),
        Action::Back => set_recovery_mode(false),
        Action::SubmitRecovery => submit_recovery(),
        Action::UnlockNote | Action::SetPassword | Action::CancelPassword => note_lock::on_action(action),
        // The settings page handles its own actions.
        _ => {}
    }
    invalidate();
}

pub(super) fn on_screen_mouse_move(hwnd: HWND, x: i32, y: i32) -> bool {
    let Some(layout) = screen_layout(hwnd) else {
        return false;
    };
    let hit = layout.hit(x, y);
    if with_app(|app| std::mem::replace(&mut app.screen_hover, hit) != hit) == Some(true) {
        invalidate();
    }
    true
}

pub(super) fn on_screen_click(hwnd: HWND, x: i32, y: i32) -> bool {
    let Some(layout) = screen_layout(hwnd) else {
        return false;
    };
    if let Some(action) = layout.hit(x, y) {
        on_action(action);
    }
    true
}

/// Keys on the screen itself: Enter for the main button, Space for the
/// checkbox, Esc to hide.
pub(super) fn on_screen_key(vk: VIRTUAL_KEY) -> bool {
    let hwnd = main_hwnd();
    let Some(layout) = screen_layout(hwnd) else {
        return false;
    };
    match vk {
        VK_RETURN => {
            if let Some(action) = layout.primary() {
                on_action(action);
            }
        }
        VK_SPACE => {
            if with_app(|app| matches!(app.screen, Some(Screen::Setup { .. }))).unwrap_or(false) {
                on_action(Action::ToggleConfirm);
            }
        }
        VK_ESCAPE => hide(),
        _ => return false,
    }
    true
}

/// The recovery field: Enter unlocks, Esc goes back to Windows Hello.
pub(super) unsafe extern "system" fn recovery_proc(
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
                on_action(Action::SubmitRecovery);
                return LRESULT(0);
            }
            VK_ESCAPE => {
                let hello = with_app(|app| matches!(app.screen, Some(Screen::Locked { hello: true, .. }))).unwrap_or(false);
                if hello {
                    on_action(Action::Back);
                } else {
                    hide();
                }
                return LRESULT(0);
            }
            _ => {}
        },
        // Enter and Esc would otherwise insert a line break or beep.
        WM_CHAR if wparam.0 == 0x0D || wparam.0 == 0x1B || wparam.0 == 0x0A => return LRESULT(0),
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn failing_saves_hold_locks_unless_forced() {
        assert!(super::lock_allowed(false, false));
        assert!(!super::lock_allowed(true, false));
        assert!(super::lock_allowed(true, true));
    }

    use super::*;

    #[test]
    fn enrolled_hello_unlocks() {
        assert_eq!(setup_next(Ok(())), SetupNext::Unlock);
    }

    #[test]
    fn failed_or_cancelled_hello_keeps_notes_closed() {
        for e in [HelloError::Unsupported, HelloError::Canceled, HelloError::DeviceLocked, HelloError::Failed("x".into())] {
            assert!(matches!(setup_next(Err(e)), SetupNext::NeedsHello(m) if !m.is_empty()));
        }
    }
    #[test]
    fn failing_saves_show_the_bar_and_retry_every_5_s_until_one_works() {
        // Two failed saves, then a good one.
        let attempts = [false, false, true];
        let mut bar = false;
        let mut delays = Vec::new();
        for ok in attempts {
            let next = save_next(ok);
            bar = next.bar;
            if let Some(ms) = next.retry_ms {
                delays.push(ms);
                assert!(bar, "the bar stays up while saves fail");
            }
        }
        assert_eq!(delays, [5000, 5000]);
        assert!(!bar, "a save that works removes the bar");
        assert_eq!(save_next(true), SaveNext { bar: false, retry_ms: None });
    }
}
