//! Windows Hello unlock through KeyCredentialManager.
//!
//! Hushpad asks Windows Hello to sign a fixed 32-byte challenge with a
//! TPM-backed key. Hello keys sign with RSA PKCS#1 v1.5, which gives the same
//! signature every time, so the signature's SHA-256 works as a wrapping key
//! for the vault key. KeePassXC's Windows Hello unlock uses the same scheme.
//!
//! Every call here blocks while the Hello prompt is up, so run them off the
//! UI thread.

use std::ffi::c_void;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use windows_future::IAsyncOperation;
use windows::Security::Credentials::{
    KeyCredential, KeyCredentialCreationOption, KeyCredentialManager, KeyCredentialOperationResult,
    KeyCredentialRetrievalResult, KeyCredentialStatus,
};
use windows::Security::Cryptography::CryptographicBuffer;
use windows::Storage::Streams::IBuffer;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::WinRT::RoGetActivationFactory;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    ASFW_ANY, AllowSetForegroundWindow, FindWindowExW, GetForegroundWindow, GetWindowThreadProcessId, IsWindowVisible,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetForegroundWindow, SetWindowPos,
};
use windows::core::{Array, GUID, HRESULT, HSTRING, IInspectable, Interface, s, w};

use crate::vault::{self, Key32};

/// Creating the key replaces any key of the same name, so debug builds use
/// their own. Otherwise a test vault would take over the real vault's key.
/// Their vault folder differs too, in `vault::default_dir`.
#[cfg(not(debug_assertions))]
const KEY_NAME: &str = "Hushpad.Vault";
#[cfg(debug_assertions)]
const KEY_NAME: &str = "Hushpad.Debug.Vault";

/// The key from before the rename to Hushpad. Vaults made then sealed their
/// Hello copy with it, so unlocking falls back to it until Hello is set up
/// again under the new name.
#[cfg(not(debug_assertions))]
const OLD_KEY_NAME: &str = "NoteMaster.Vault";
#[cfg(debug_assertions)]
const OLD_KEY_NAME: &str = "NoteMaster.Debug.Vault";

#[derive(Debug)]
pub enum HelloError {
    Unsupported,
    Canceled,
    /// The Hello key for Hushpad is gone, for example after a PIN reset.
    NotFound,
    DeviceLocked,
    Failed(String),
}

impl fmt::Display for HelloError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HelloError::Unsupported => f.write_str("Windows Hello isn't set up on this PC. A PIN is enough, in Settings > Accounts > Sign-in options."),
            HelloError::Canceled => f.write_str("Windows Hello was canceled."),
            HelloError::NotFound => f.write_str("Windows Hello no longer has Hushpad's key. Use your recovery key, and Hello will be set up again."),
            HelloError::DeviceLocked => f.write_str("Windows Hello is locked after too many attempts. Try again later or use your recovery key."),
            HelloError::Failed(msg) => write!(f, "Windows Hello failed: {msg}"),
        }
    }
}

impl From<windows::core::Error> for HelloError {
    fn from(e: windows::core::Error) -> Self {
        HelloError::Failed(e.message())
    }
}

fn check(status: KeyCredentialStatus) -> Result<(), HelloError> {
    match status {
        KeyCredentialStatus::Success => Ok(()),
        KeyCredentialStatus::UserCanceled | KeyCredentialStatus::UserPrefersPassword => Err(HelloError::Canceled),
        KeyCredentialStatus::NotFound => Err(HelloError::NotFound),
        KeyCredentialStatus::SecurityDeviceLocked => Err(HelloError::DeviceLocked),
        other => Err(HelloError::Failed(format!("status {}", other.0))),
    }
}

pub fn is_supported() -> bool {
    KeyCredentialManager::IsSupportedAsync().and_then(|op| op.join()).unwrap_or(false)
}

// ---- Window-aware calls ----
//
// Without an owner window, Windows opens the Hello prompt on the primary
// monitor, full screen, and nothing outside the system can move it. Windows
// 11 24H2 added overloads that take the app's window, which put the prompt
// on that window's monitor. The `windows` crate's metadata predates them, so
// they're declared here from the Windows SDK's windows.security.credentials.h.

/// Windows.UI.WindowId.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct WindowId {
    value: u64,
}

/// IKeyCredentialManagerCreateWithWindowStatics.
const IID_CREATE_WITH_WINDOW: GUID = GUID::from_u128(0x30b1b9c9_61ef_43e8_88ac_cc433b38d1a6);
/// IKeyCredentialWithWindow.
const IID_SIGN_WITH_WINDOW: GUID = GUID::from_u128(0x050deb3b_b19c_4635_9df6_5650d66c62b1);

/// Both interfaces derive from IInspectable (six slots) and add one method.
#[repr(C)]
struct CreateWithWindowVtbl {
    inspectable: [usize; 6],
    request_create_for_window_async:
        unsafe extern "system" fn(*mut c_void, WindowId, *mut c_void, i32, *mut *mut c_void) -> HRESULT,
}

#[repr(C)]
struct SignWithWindowVtbl {
    inspectable: [usize; 6],
    request_sign_for_window_async:
        unsafe extern "system" fn(*mut c_void, WindowId, *mut c_void, *mut *mut c_void) -> HRESULT,
}

/// Converts a window handle with GetWindowIdFromWindow, which Windows exports
/// through an API set rather than a named DLL, so look it up at run time.
fn window_id(owner: Option<usize>) -> Option<WindowId> {
    type GetWindowIdFromWindow = unsafe extern "system" fn(HWND, *mut WindowId) -> HRESULT;
    let hwnd = HWND(owner? as *mut c_void);
    unsafe {
        for dll in [w!("ext-ms-win-windowing-external-l1-1-0.dll"), w!("windows.ui.dll")] {
            let Ok(module) = LoadLibraryW(dll) else {
                continue;
            };
            let Some(proc) = GetProcAddress(module, s!("GetWindowIdFromWindow")) else {
                continue;
            };
            let get: GetWindowIdFromWindow = std::mem::transmute(proc);
            let mut id = WindowId::default();
            if get(hwnd, &mut id).is_ok() {
                return Some(id);
            }
        }
    }
    None
}

/// Queries `object` for `iid` and returns the raw interface pointer, owned.
fn query(object: &impl Interface, iid: &GUID) -> Option<windows::core::IUnknown> {
    let mut raw = std::ptr::null_mut();
    unsafe {
        if object.query(iid, &mut raw).is_ok() && !raw.is_null() {
            Some(windows::core::IUnknown::from_raw(raw))
        } else {
            None
        }
    }
}

fn create_for_window(window: WindowId) -> Option<IAsyncOperation<KeyCredentialRetrievalResult>> {
    let class = HSTRING::from("Windows.Security.Credentials.KeyCredentialManager");
    let factory: IInspectable = unsafe { RoGetActivationFactory(&class) }.ok()?;
    let statics = query(&factory, &IID_CREATE_WITH_WINDOW)?;
    let name = HSTRING::from(KEY_NAME);
    let mut op = std::ptr::null_mut();
    unsafe {
        let vtbl = &**(statics.as_raw() as *const *const CreateWithWindowVtbl);
        let hr = (vtbl.request_create_for_window_async)(
            statics.as_raw(),
            window,
            std::mem::transmute_copy(&name),
            KeyCredentialCreationOption::ReplaceExisting.0,
            &mut op,
        );
        (hr.is_ok() && !op.is_null()).then(|| IAsyncOperation::from_raw(op))
    }
}

fn sign_for_window(
    credential: &KeyCredential,
    window: WindowId,
    data: &IBuffer,
) -> Option<IAsyncOperation<KeyCredentialOperationResult>> {
    let with_window = query(credential, &IID_SIGN_WITH_WINDOW)?;
    let mut op = std::ptr::null_mut();
    unsafe {
        let vtbl = &**(with_window.as_raw() as *const *const SignWithWindowVtbl);
        let hr = (vtbl.request_sign_for_window_async)(with_window.as_raw(), window, data.as_raw(), &mut op);
        (hr.is_ok() && !op.is_null()).then(|| IAsyncOperation::from_raw(op))
    }
}

/// Watches for the prompt while a Hello request runs and brings it in
/// front once it appears. The watch ends when this is dropped, which is
/// when the request finishes.
struct PromptRaiser(Arc<AtomicBool>);

impl Drop for PromptRaiser {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// The prompt belongs to Windows' credential broker, a separate process,
/// so Hushpad first lets that process take the foreground. The broker
/// can take several seconds to start, so the watch lasts as long as the
/// request rather than a fixed time.
///
/// The broker places the prompt just under its owner window even while it
/// holds the foreground, so Hushpad also moves its own window (`owner`)
/// below the prompt. Windows always allows that, unlike moving the prompt.
fn raise_prompt(owner: Option<usize>) -> PromptRaiser {
    unsafe {
        let _ = AllowSetForegroundWindow(ASFW_ANY);
    }
    let done = Arc::new(AtomicBool::new(false));
    let finished = done.clone();
    thread::spawn(move || {
        let prompt = loop {
            if finished.load(Ordering::Relaxed) {
                return;
            }
            if let Some(p) = visible_prompt() {
                break p;
            }
            thread::sleep(Duration::from_millis(50));
        };
        // Keep at it for a second while the prompt finishes appearing, then
        // stop, so switching to another app afterwards stays possible.
        for _ in 0..20 {
            if finished.load(Ordering::Relaxed) {
                return;
            }
            if let Some(owner) = owner {
                unsafe {
                    let _ = SetWindowPos(
                        HWND(owner as *mut c_void),
                        Some(prompt),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
            }
            if unsafe { GetForegroundWindow() } != prompt {
                bring_forward(prompt);
            }
            thread::sleep(Duration::from_millis(50));
        }
    });
    PromptRaiser(done)
}

/// Makes `prompt` the foreground window. When Hushpad no longer holds
/// the foreground itself, sharing the foreground thread's input state for
/// a moment lets the call through.
fn bring_forward(prompt: HWND) {
    unsafe {
        if SetForegroundWindow(prompt).as_bool() {
            return;
        }
        let me = GetCurrentThreadId();
        let front = GetWindowThreadProcessId(GetForegroundWindow(), None);
        if front != 0 && front != me && AttachThreadInput(me, front, true).as_bool() {
            let _ = SetForegroundWindow(prompt);
            let _ = AttachThreadInput(me, front, false);
        }
    }
}

/// The broker keeps hidden prompt windows around, so skip past those.
fn visible_prompt() -> Option<HWND> {
    let mut after = None;
    loop {
        let prompt = unsafe { FindWindowExW(None, after, w!("Credential Dialog Xaml Host"), None) }.ok()?;
        if unsafe { IsWindowVisible(prompt) }.as_bool() {
            return Some(prompt);
        }
        after = Some(prompt);
    }
}

fn sign(credential: &KeyCredential, challenge: &[u8; 32], owner: Option<usize>) -> Result<Key32, HelloError> {
    let buffer = CryptographicBuffer::CreateFromByteArray(challenge)?;
    let raiser = raise_prompt(owner);
    let op = match window_id(owner).and_then(|id| sign_for_window(credential, id, &buffer)) {
        Some(op) => op,
        None => credential.RequestSignAsync(&buffer)?,
    };
    let result = op.join()?;
    drop(raiser);
    check(result.Status()?)?;
    let mut signature = Array::<u8>::new();
    CryptographicBuffer::CopyToByteArray(&result.Result()?, &mut signature)?;
    Ok(vault::hello_wrapping_key(&signature))
}

/// Creates Hushpad's Hello key, replacing any old one, and returns the
/// wrapping key along with the challenge that produced it. `owner` is the
/// window the prompt belongs to.
pub fn enroll(owner: Option<usize>) -> Result<(Key32, [u8; 32]), HelloError> {
    if !is_supported() {
        return Err(HelloError::Unsupported);
    }
    let raiser = raise_prompt(owner);
    let op = match window_id(owner).and_then(create_for_window) {
        Some(op) => op,
        None => KeyCredentialManager::RequestCreateAsync(&HSTRING::from(KEY_NAME), KeyCredentialCreationOption::ReplaceExisting)?,
    };
    let result = op.join()?;
    drop(raiser);
    check(result.Status()?)?;
    let challenge: [u8; 32] = vault::random();
    let key = sign(&result.Credential()?, &challenge, owner)?;
    // The caller reseals the vault's Hello copy with this key, so the old
    // one has nothing left to open. Fails harmlessly when there is none.
    if let Ok(op) = KeyCredentialManager::DeleteAsync(&HSTRING::from(OLD_KEY_NAME)) {
        let _ = op.join();
    }
    Ok((key, challenge))
}

/// Asks Hello to sign the stored challenge and returns the wrapping key.
pub fn unlock_key(challenge: &[u8; 32], owner: Option<usize>) -> Result<Key32, HelloError> {
    if !is_supported() {
        return Err(HelloError::Unsupported);
    }
    // Opening the key doesn't prompt. Only signing does.
    let mut result = KeyCredentialManager::OpenAsync(&HSTRING::from(KEY_NAME))?.join()?;
    if result.Status()? == KeyCredentialStatus::NotFound {
        result = KeyCredentialManager::OpenAsync(&HSTRING::from(OLD_KEY_NAME))?.join()?;
    }
    check(result.Status()?)?;
    sign(&result.Credential()?, challenge, owner)
}
