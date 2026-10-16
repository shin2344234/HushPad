//! Remembers where the window was between runs: its normal rectangle, which
//! also says which monitor it was on, and whether it was maximized. This
//! lives in the registry rather than the vault, so it saves while the vault
//! is locked. It holds no note text.

use windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONULL;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegGetValueW, RegSetKeyValueW};
use windows::Win32::UI::WindowsAndMessaging::{GetWindowPlacement, WINDOWPLACEMENT};

use super::*;

#[cfg(not(debug_assertions))]
const KEY: PCWSTR = w!("Software\\Hushpad");
#[cfg(debug_assertions)]
const KEY: PCWSTR = w!("Software\\Hushpad.Debug");
const VALUE: PCWSTR = w!("Window");

#[derive(Clone, Copy, Debug, PartialEq)]
struct Saved {
    rect: RECT,
    maximized: bool,
}

fn to_text(s: Saved) -> String {
    let r = s.rect;
    format!("{} {} {} {} {}", r.left, r.top, r.right, r.bottom, u8::from(s.maximized))
}

fn from_text(text: &str) -> Option<Saved> {
    let n: Vec<i32> = text.split_whitespace().map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let [left, top, right, bottom, maximized] = n[..] else {
        return None;
    };
    (right > left && bottom > top).then_some(Saved {
        rect: RECT { left, top, right, bottom },
        maximized: maximized != 0,
    })
}

/// Records the window's place. While maximized, the rectangle saved is the
/// one it goes back to on restore.
pub(super) fn save(hwnd: HWND) {
    // Before the first show, the window still sits where it was created.
    if !H.with(|h| h.placed.get()) {
        return;
    }
    let mut rect = RECT::default();
    unsafe {
        if is_maximized() {
            // A tool window's normal position is in screen coordinates.
            let mut wp = WINDOWPLACEMENT {
                length: size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            if GetWindowPlacement(hwnd, &mut wp).is_ok() {
                rect = wp.rcNormalPosition;
            }
        } else {
            let _ = GetWindowRect(hwnd, &mut rect);
        }
    }
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return;
    }
    let saved = Saved { rect, maximized: is_maximized() };
    let wide: Vec<u16> = to_text(saved).encode_utf16().chain(Some(0)).collect();
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, KEY, VALUE, REG_SZ.0, Some(wide.as_ptr().cast()), (wide.len() * 2) as u32);
    }
}

fn load() -> Option<Saved> {
    let mut buf = [0u16; 128];
    let mut size = (buf.len() * 2) as u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, KEY, VALUE, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut size)) }
        .ok()
        .ok()?;
    // The size counts the closing null.
    let len = (size as usize / 2).saturating_sub(1).min(buf.len());
    from_text(&String::from_utf16_lossy(&buf[..len]))
}

/// Puts the window back where it was last time. Returns false when nothing
/// was saved, or when the tab strip, which the window is dragged by, would
/// land off every monitor, as after unplugging the one it was on.
pub(super) fn restore(hwnd: HWND) -> bool {
    let Some(saved) = load() else {
        return false;
    };
    let r = saved.rect;
    let grip = POINT {
        x: (r.left + r.right) / 2,
        y: r.top + STRIP_H / 2,
    };
    if unsafe { MonitorFromPoint(grip, MONITOR_DEFAULTTONULL) }.is_invalid() {
        return false;
    }
    unsafe {
        // Move first so the window takes on that monitor's DPI, then size
        // it, so the DPI change doesn't rescale the saved size.
        let _ = SetWindowPos(hwnd, None, r.left, r.top, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        let _ = SetWindowPos(hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
    }
    if saved.maximized && !is_maximized() {
        toggle_maximized(hwnd);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_round_trips_and_rejects_junk() {
        let s = Saved {
            rect: RECT { left: -1920, top: 40, right: -1100, bottom: 640 },
            maximized: true,
        };
        assert_eq!(from_text(&to_text(s)), Some(s));
        assert_eq!(from_text("1 2 3"), None);
        assert_eq!(from_text("10 10 5 20 0"), None);
        assert_eq!(from_text("a b c d e"), None);
        assert_eq!(from_text("0 0 100 100 0 9"), None);
    }
}
