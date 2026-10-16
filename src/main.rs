#![windows_subsystem = "windows"]

mod editor;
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
