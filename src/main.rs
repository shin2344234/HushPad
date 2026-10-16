#![windows_subsystem = "windows"]

mod autoformat;
mod editor;
mod grid;
mod hello;
mod markdown;
mod screens;
mod tabs;
mod tray;
mod vault;
mod window;

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::LoadLibraryW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, DispatchMessageW, FindWindowW, GetMessageW, GetWindowThreadProcessId, MSG, PostMessageW,
    TranslateMessage,
};
use windows::core::w;

#[cfg(debug_assertions)]
const SAMPLE: &str = "# Note Master\r\
Some **bold**, some _italic_, some ~~struck~~ text and `inline code`.\r\
\r\
| Name | Qty | Notes |\r\
|------|----:|:-----:|\r\
| Milk | 2   | whole |\r\
| Bread with a long name | 10 | rye |\r\
Line right after the table.\r\
\r\
## Lists\r\
- first item\r\
- second with a [link](https://example.com)\r\
1. numbered\r\
\r\
- [ ] open task\r\
- [x] finished task\r\
\r\
> A quoted line\r\
> that continues\r\
\r\
```rust\r\
fn main() {}\r\
```\r\
\r\
| Name | Qty |\r\
|------|-----|\r\
| Milk | 2   |\r\
\r\
---\r\
### Smaller heading\r\
caret line with **raw** markers";

/// Key presses, clicks and scrolls reset the inactivity lock. Mouse
/// movement alone doesn't.
fn is_user_input(msg: u32) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{
        WM_KEYFIRST, WM_KEYLAST, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_MOUSEHWHEEL, WM_MOUSEWHEEL, WM_NCLBUTTONDOWN,
        WM_RBUTTONDOWN,
    };
    (WM_KEYFIRST..=WM_KEYLAST).contains(&msg)
        || matches!(
            msg,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_MOUSEWHEEL | WM_MOUSEHWHEEL | WM_NCLBUTTONDOWN
        )
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        // A second launch shows the running instance instead of starting another.
        let _mutex = CreateMutexW(None, true, w!("Local\\NoteMaster.SingleInstance"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(existing) = FindWindowW(window::CLASS_NAME, None) {
                // This launch may hold the foreground. Pass it on so the
                // running instance can come to the front.
                let mut pid = 0;
                GetWindowThreadProcessId(existing, Some(&mut pid));
                let _ = AllowSetForegroundWindow(pid);
                let _ = PostMessageW(Some(existing), window::WM_SHOW_REQUEST, WPARAM(0), LPARAM(0));
            }
            return;
        }

        if LoadLibraryW(w!("Msftedit.dll")).is_err() {
            window::fatal("Could not load Msftedit.dll, the RichEdit control.");
            return;
        }

        if window::create().is_none() {
            window::fatal("Could not create the main window.");
            return;
        }

        #[cfg(debug_assertions)]
        let sample = std::env::args().any(|a| a == "--sample");
        #[cfg(not(debug_assertions))]
        let sample = false;

        #[cfg(debug_assertions)]
        {
            let args: Vec<String> = std::env::args().collect();
            if let Some(i) = args.iter().position(|a| a == "--vault")
                && let Some(path) = args.get(i + 1)
            {
                window::use_test_vault(path.into());
            }
        }

        if sample {
            #[cfg(debug_assertions)]
            window::start_sample(&[SAMPLE, "## Groceries\r- [ ] milk\r- [x] eggs", "Plain first line\rsecond"]);
        } else {
            window::start(std::env::args().any(|a| a == "--hidden"));
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if is_user_input(msg.message) {
                window::note_input();
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
