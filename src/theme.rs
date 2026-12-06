//! Colors for the tab strip, find bar, settings page and lock screen.
//! With a Windows high-contrast theme on, every color comes from the
//! theme's system colors. With it off, the dark palette applies.

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::COLORREF;
use windows::Win32::Graphics::Gdi::{GetSysColor, SYS_COLOR_INDEX};
use windows::Win32::UI::WindowsAndMessaging::{SYSTEM_PARAMETERS_INFO_ACTION, SystemParametersInfoW};

use crate::window::{BG, MUTED, TEXT};

static HIGH_CONTRAST: AtomicBool = AtomicBool::new(false);

const SPI_GETHIGHCONTRAST: SYSTEM_PARAMETERS_INFO_ACTION = SYSTEM_PARAMETERS_INFO_ACTION(0x0042);
const HCF_HIGHCONTRASTON: u32 = 1;

const COLOR_WINDOW: i32 = 5;
const COLOR_WINDOWTEXT: i32 = 8;
const COLOR_HIGHLIGHT: i32 = 13;
const COLOR_HIGHLIGHTTEXT: i32 = 14;
const COLOR_BTNFACE: i32 = 15;
const COLOR_GRAYTEXT: i32 = 17;
const COLOR_HOTLIGHT: i32 = 26;

/// The HIGHCONTRASTW struct, declared here so no extra windows crate
/// feature is needed.
#[repr(C)]
struct HighContrast {
    size: u32,
    flags: u32,
    default_scheme: *mut u16,
}

/// Reads the Windows setting. Returns true when it changed.
pub fn refresh() -> bool {
    let mut hc = HighContrast { size: size_of::<HighContrast>() as u32, flags: 0, default_scheme: std::ptr::null_mut() };
    let ok = unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.size, Some(&mut hc as *mut _ as *mut _), Default::default()) };
    let on = ok.is_ok() && hc.flags & HCF_HIGHCONTRASTON != 0;
    // A debug build can fake the flag to screenshot the system-color path without changing the desktop theme.
    #[cfg(debug_assertions)]
    let on = on || std::env::var_os("NM_FORCE_HC").is_some();
    HIGH_CONTRAST.swap(on, Ordering::Relaxed) != on
}

pub fn high_contrast() -> bool {
    HIGH_CONTRAST.load(Ordering::Relaxed)
}

fn sys(index: i32) -> COLORREF {
    COLORREF(unsafe { GetSysColor(SYS_COLOR_INDEX(index)) })
}

fn pick(normal: COLORREF, index: i32) -> COLORREF {
    if high_contrast() { sys(index) } else { normal }
}

pub fn bg() -> COLORREF {
    pick(BG, COLOR_WINDOW)
}

pub fn text() -> COLORREF {
    pick(TEXT, COLOR_WINDOWTEXT)
}

/// Secondary text. High contrast has no dimmer shade, so it matches text.
pub fn muted() -> COLORREF {
    pick(MUTED, COLOR_WINDOWTEXT)
}

/// Text of a disabled control. GRAYTEXT is the one dim color Windows allows.
pub fn disabled_text() -> COLORREF {
    pick(MUTED, COLOR_GRAYTEXT)
}

pub fn border() -> COLORREF {
    pick(COLORREF(0x0042_3D3A), COLOR_WINDOWTEXT)
}

pub fn field_bg() -> COLORREF {
    pick(COLORREF(0x0031_2D2B), COLOR_WINDOW)
}

/// Background of a filled button, a checked box and the active tab.
pub fn accent() -> COLORREF {
    pick(COLORREF(0x00F7_A27A), COLOR_HIGHLIGHT)
}

pub fn accent_hover() -> COLORREF {
    pick(COLORREF(0x00FB_B996), COLOR_BTNFACE)
}

/// Text on `accent()`, or on `accent_hover()` when `hover` is set.
pub fn on_accent(hover: bool) -> COLORREF {
    if high_contrast() { if hover { sys(COLOR_WINDOWTEXT) } else { sys(COLOR_HIGHLIGHTTEXT) } } else { BG }
}

/// Link text, and the hit inside a find-all snippet.
pub fn link() -> COLORREF {
    pick(COLORREF(0x00F7_A27A), COLOR_HOTLIGHT)
}

pub fn disabled_bg() -> COLORREF {
    pick(COLORREF(0x0042_3D3A), COLOR_WINDOW)
}

pub fn error() -> COLORREF {
    pick(COLORREF(0x0075_6CE0), COLOR_WINDOWTEXT)
}

pub fn tab_active() -> COLORREF {
    pick(COLORREF(0x0031_2D2B), COLOR_HIGHLIGHT)
}

pub fn tab_active_text() -> COLORREF {
    pick(TEXT, COLOR_HIGHLIGHTTEXT)
}

pub fn tab_hover() -> COLORREF {
    pick(COLORREF(0x002B_2725), COLOR_BTNFACE)
}

pub fn close_hover() -> COLORREF {
    pick(COLORREF(0x0042_3D3A), COLOR_BTNFACE)
}

pub fn selected_bg() -> COLORREF {
    pick(COLORREF(0x0031_2D2B), COLOR_BTNFACE)
}

pub fn save_bar_bg() -> COLORREF {
    pick(COLORREF(0x0032_32B4), COLOR_HIGHLIGHT)
}

pub fn save_bar_text() -> COLORREF {
    pick(COLORREF(0x00FF_FFFF), COLOR_HIGHLIGHTTEXT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_follows_the_flag() {
        HIGH_CONTRAST.store(false, Ordering::Relaxed);
        assert_eq!(bg(), BG);
        assert_eq!(tab_active_text(), TEXT);
        HIGH_CONTRAST.store(true, Ordering::Relaxed);
        assert_eq!(bg(), sys(COLOR_WINDOW));
        assert_eq!(text(), sys(COLOR_WINDOWTEXT));
        assert_eq!(tab_active(), sys(COLOR_HIGHLIGHT));
        assert_eq!(tab_active_text(), sys(COLOR_HIGHLIGHTTEXT));
        assert_eq!(on_accent(true), sys(COLOR_WINDOWTEXT));
        assert_eq!(disabled_text(), sys(COLOR_GRAYTEXT));
        HIGH_CONTRAST.store(false, Ordering::Relaxed);
    }
}
