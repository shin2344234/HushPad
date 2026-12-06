//! Keeps the highest note list version this PC has seen in the registry, so
//! restoring a whole older copy of the vault folder shows a warning (SR-8).
//! The value is a number, one per vault, named from a hash of the vault key.
//! It holds no note text. A missing value, as on a new PC, warns nothing.

use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegGetValueW, RegSetKeyValueW};

use super::*;
use crate::vault::FloorStore;

#[cfg(not(debug_assertions))]
const KEY: PCWSTR = w!("Software\\Hushpad");
#[cfg(debug_assertions)]
const KEY: PCWSTR = w!("Software\\Hushpad.Debug");

pub struct Registry;

fn name(id: &str) -> Vec<u16> {
    format!("Index-{id}").encode_utf16().chain(Some(0)).collect()
}

impl FloorStore for Registry {
    fn get(&self, id: &str) -> Option<u64> {
        let name = name(id);
        let mut buf = [0u16; 32];
        let mut size = (buf.len() * 2) as u32;
        unsafe {
            RegGetValueW(HKEY_CURRENT_USER, KEY, PCWSTR(name.as_ptr()), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut size))
        }
        .ok()
        .ok()?;
        let len = (size as usize / 2).saturating_sub(1).min(buf.len());
        String::from_utf16_lossy(&buf[..len]).parse().ok()
    }

    fn set(&self, id: &str, version: u64) {
        let name = name(id);
        let wide: Vec<u16> = version.to_string().encode_utf16().chain(Some(0)).collect();
        unsafe {
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, KEY, PCWSTR(name.as_ptr()), REG_SZ.0, Some(wide.as_ptr().cast()), (wide.len() * 2) as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Registry::RegDeleteKeyValueW;

    #[test]
    fn a_stored_version_reads_back_and_a_missing_one_is_none() {
        let id = "0000test0000test";
        assert_eq!(Registry.get(id), None);
        Registry.set(id, 41);
        Registry.set(id, 42);
        assert_eq!(Registry.get(id), Some(42));
        let name = name(id);
        unsafe {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, KEY, PCWSTR(name.as_ptr()));
        }
        assert_eq!(Registry.get(id), None);
    }
}
