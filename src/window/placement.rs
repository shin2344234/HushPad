//! Remembers where the window was between runs: its normal rectangle, which
//! also says which monitor it was on, and whether it was maximized. This
//! lives in the registry rather than the vault, so it saves while the vault
//! is locked. It holds no note text.

use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromRect, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MONITORINFO};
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

/// Shifts `r` to sit inside `work`, keeping its size. A rectangle larger than
/// `work` is cut down to it.
fn clamp_into(r: RECT, work: RECT) -> RECT {
    let w = (r.right - r.left).min(work.right - work.left);
    let h = (r.bottom - r.top).min(work.bottom - work.top);
    let left = r.left.clamp(work.left, work.right - w);
    let top = r.top.clamp(work.top, work.bottom - h);
    RECT { left, top, right: left + w, bottom: top + h }
}

/// The work area of the monitor nearest to `r`.
fn nearest_work_area(r: RECT) -> Option<RECT> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let monitor = unsafe { MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST) };
    unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool().then_some(info.rcWork)
}

/// Puts the window back where it was last time. Returns false when nothing
/// was saved. When the tab strip, which the window is dragged by, would land
/// off every monitor, as after unplugging the one it was on, the window keeps
/// its saved size and moves onto the nearest monitor that is left.
pub(super) fn restore(hwnd: HWND) -> bool {
    let Some(saved) = load() else {
        return false;
    };
    let mut r = saved.rect;
    let grip = POINT {
        x: (r.left + r.right) / 2,
        y: r.top + STRIP_H / 2,
    };
    if unsafe { MonitorFromPoint(grip, MONITOR_DEFAULTTONULL) }.is_invalid() {
        let Some(work) = nearest_work_area(r) else {
            return false;
        };
        r = clamp_into(r, work);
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

    #[test]
    fn clamp_moves_a_gone_monitors_window_into_the_work_area() {
        let work = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
        let rect = |l, t, r, b| RECT { left: l, top: t, right: r, bottom: b };
        let size = |r: RECT| (r.right - r.left, r.bottom - r.top);
        // On a monitor to the left that is gone: size is kept, position moves in.
        let gone = rect(-1700, 100, -900, 700);
        let c = clamp_into(gone, work);
        assert_eq!((c.left, c.top), (0, 100));
        assert_eq!(size(c), (800, 600));
        // Hanging off the bottom right: pulled back by the overshoot.
        let c = clamp_into(rect(1500, 800, 2300, 1400), work);
        assert_eq!((c.right, c.bottom), (1920, 1040));
        assert_eq!(size(c), (800, 600));
        // Already inside: unchanged.
        let inside = rect(100, 100, 900, 700);
        assert_eq!(clamp_into(inside, work), inside);
        // Larger than the work area: cut down to it.
        assert_eq!(clamp_into(rect(-500, -500, 3000, 2000), work), work);
    }
}
