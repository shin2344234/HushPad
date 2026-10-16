//! Copies note text to the clipboard as plain text, kept out of Windows
//! clipboard history and cloud clipboard, and clears it later if nothing
//! else has replaced it.

use windows::Win32::Foundation::{GlobalFree, HANDLE, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardSequenceNumber, OpenClipboard, RegisterClipboardFormatW,
    SetClipboardData,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::core::{PCWSTR, w};
use zeroize::Zeroizing;

const CF_UNICODETEXT: u32 = 13;

/// How long copied text stays on the clipboard.
pub const CLEAR_AFTER_MS: u32 = 30_000;

/// Moves `bytes` into a global memory block the clipboard can own.
unsafe fn global(bytes: &[u8]) -> Option<HANDLE> {
    unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).ok()?;
        let ptr = GlobalLock(mem) as *mut u8;
        if ptr.is_null() {
            let _ = GlobalFree(Some(mem));
            return None;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
        let _ = GlobalUnlock(mem);
        Some(HANDLE(mem.0))
    }
}

/// Formats that ask Windows to keep this copy out of clipboard history,
/// out of cloud clipboard, and away from clipboard monitors that honor it.
const PRIVATE_FORMATS: [PCWSTR; 3] = [
    w!("ExcludeClipboardContentFromMonitorProcessing"),
    w!("CanIncludeInClipboardHistory"),
    w!("CanUploadToCloudClipboard"),
];

/// Puts `text` on the clipboard. Returns the clipboard's sequence number
/// afterwards, to tell later whether it still holds this copy.
pub fn copy_private(owner: HWND, text: &str) -> Option<u32> {
    // Sized up front, since growing would free unwiped copies.
    let mut bytes = Zeroizing::new(Vec::with_capacity(text.len() * 2 + 2));
    bytes.extend(text.encode_utf16().chain(Some(0)).flat_map(u16::to_le_bytes));
    unsafe {
        OpenClipboard(Some(owner)).ok()?;
        let _ = EmptyClipboard();
        let ok = global(&bytes).is_some_and(|h| SetClipboardData(CF_UNICODETEXT, Some(h)).is_ok());
        // A DWORD of zero means "no" for the history and cloud formats.
        for format in PRIVATE_FORMATS {
            let id = RegisterClipboardFormatW(format);
            if id != 0
                && let Some(h) = global(&0u32.to_le_bytes())
            {
                let _ = SetClipboardData(id, Some(h));
            }
        }
        let _ = CloseClipboard();
        ok.then(|| GetClipboardSequenceNumber())
    }
}

/// Empties the clipboard if it still holds the copy made at `sequence`.
pub fn clear_if_unchanged(owner: HWND, sequence: u32) {
    unsafe {
        if sequence == 0 || GetClipboardSequenceNumber() != sequence {
            return;
        }
        if OpenClipboard(Some(owner)).is_ok() {
            let _ = EmptyClipboard();
            let _ = CloseClipboard();
        }
    }
}
