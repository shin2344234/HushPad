#![windows_subsystem = "windows"]

mod autoformat;
mod editor;
mod grid;
mod markdown;
mod tabs;
mod tray;
mod window;

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::LoadLibraryW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, FindWindowW, GetMessageW, MSG, PostMessageW, TranslateMessage,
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

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        // A second launch shows the running instance instead of starting another.
        let _mutex = CreateMutexW(None, true, w!("Local\\NoteMaster.SingleInstance"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(existing) = FindWindowW(window::CLASS_NAME, None) {
                let _ = PostMessageW(Some(existing), window::WM_SHOW_REQUEST, WPARAM(0), LPARAM(0));
            }
            return;
        }

        if LoadLibraryW(w!("Msftedit.dll")).is_err() {
            window::fatal("Could not load Msftedit.dll, the RichEdit control.");
            return;
        }

        let Some(hwnd) = window::create() else {
            window::fatal("Could not create the main window.");
            return;
        };

        #[cfg(debug_assertions)]
        if std::env::args().any(|a| a == "--sample") {
            window::load_samples(&[SAMPLE, "## Groceries\r- [ ] milk\r- [x] eggs", "Plain first line\rsecond"]);
        }

        let start_hidden = std::env::args().any(|a| a == "--hidden");
        if !start_hidden {
            window::show(hwnd);
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
