//! Copies note text to the clipboard as plain text, kept out of Windows
//! clipboard history and cloud clipboard, and clears it later if nothing
//! else has replaced it.

use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard,
    RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use windows::core::{PCWSTR, w};
use zeroize::Zeroizing;

const CF_UNICODETEXT: u32 = 13;

/// How long copied text stays on the clipboard.
pub const CLEAR_AFTER_MS: u32 = 30_000;

/// Moves `bytes` into a global memory block the clipboard can own.
#[cfg_attr(test, allow(dead_code))] // the editor's tests use a fake clipboard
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
#[cfg_attr(test, allow(dead_code))] // the editor's tests use a fake clipboard
const PRIVATE_FORMATS: [PCWSTR; 3] = [
    w!("ExcludeClipboardContentFromMonitorProcessing"),
    w!("CanIncludeInClipboardHistory"),
    w!("CanUploadToCloudClipboard"),
];

/// The staging copy: UTF-16 with a terminator, in a buffer sized up front
/// (growing would free unwiped copies). It is overwritten when dropped.
fn encode(text: &str) -> Zeroizing<Vec<u8>> {
    let mut bytes = Zeroizing::new(Vec::with_capacity(text.len() * 2 + 2));
    bytes.extend(text.encode_utf16().chain(Some(0)).flat_map(u16::to_le_bytes));
    bytes
}

/// The units before the first zero, or all of them when there is none.
fn until_nul(units: &[u16]) -> &[u16] {
    let len = units.iter().position(|&u| u == 0).unwrap_or(units.len());
    &units[..len]
}

/// Reads the clipboard's plain text, with line breaks as the clipboard holds
/// them. The result is overwritten when dropped.
#[cfg_attr(test, allow(dead_code))] // the editor's tests use a fake clipboard
pub fn read_text(owner: HWND) -> Option<Zeroizing<String>> {
    unsafe {
        OpenClipboard(Some(owner)).ok()?;
        let text = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let global = HGLOBAL(handle.0);
            let ptr = GlobalLock(global) as *const u16;
            if ptr.is_null() {
                return None;
            }
            // Another program's block need not end in a zero, so never read
            // past the block's own size.
            let units = std::slice::from_raw_parts(ptr, GlobalSize(global) / 2);
            let s = String::from_utf16_lossy(until_nul(units));
            let _ = GlobalUnlock(global);
            Some(Zeroizing::new(s))
        })();
        let _ = CloseClipboard();
        text
    }
}

/// Puts `text` on the clipboard. Returns the clipboard's sequence number
/// afterwards, to tell later whether it still holds this copy.
#[cfg_attr(test, allow(dead_code))] // the editor's tests use a fake clipboard
pub fn copy_private(owner: HWND, text: &str) -> Option<u32> {
    let bytes = encode(text);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_without_a_terminator_yields_only_its_contents() {
        let block: Vec<u16> = "abc".encode_utf16().collect();
        assert_eq!(until_nul(&block), &block[..]);
        let terminated: Vec<u16> = "ab\0cd".encode_utf16().collect();
        assert_eq!(until_nul(&terminated), &terminated[..2]);
        assert!(until_nul(&[]).is_empty());
    }

    #[test]
    fn the_staging_copy_is_utf16_sized_up_front() {
        let b = encode("a😀");
        assert_eq!(b.len(), 2 + 4 + 2);
        assert_eq!(b.capacity(), "a😀".len() * 2 + 2);
        assert_eq!(&b[b.len() - 2..], &[0, 0]);
    }
}
