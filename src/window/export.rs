//! Exports a note as a plain .md file, after warning that the copy isn't
//! encrypted. Images go in a folder beside it, with the links rewritten.

use std::path::{Path, PathBuf};

use windows::Win32::UI::Controls::Dialogs::{
    GetSaveFileNameW, OFN_EXPLORER, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows::Win32::UI::WindowsAndMessaging::{IDOK, MB_OKCANCEL};
use windows::core::PWSTR;

use super::*;
use crate::images;

const MAX_PATH_CHARS: usize = 1024;

/// A file name from a note title, without the characters Windows refuses.
fn file_stem(title: &str) -> String {
    let cleaned: String = title
        .chars()
        .map(|c| if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || c.is_control() { ' ' } else { c })
        .collect();
    let cleaned = cleaned.trim().trim_end_matches(['.', '\u{2026}']).trim().to_string();
    if cleaned.is_empty() { "Note".into() } else { cleaned }
}

/// Asks where to save, starting with `suggested`. None if canceled.
fn ask_path(suggested: &str) -> Option<PathBuf> {
    let mut buf = vec![0u16; MAX_PATH_CHARS];
    for (i, c) in suggested.encode_utf16().take(MAX_PATH_CHARS - 1).enumerate() {
        buf[i] = c;
    }
    let mut ofn = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: main_hwnd(),
        lpstrFilter: w!("Markdown (*.md)\0*.md\0All files (*.*)\0*.*\0"),
        lpstrFile: PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        lpstrDefExt: w!("md"),
        lpstrTitle: w!("Export note"),
        Flags: OFN_EXPLORER | OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if !unsafe { GetSaveFileNameW(&mut ofn) }.as_bool() {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
}

/// Writes the note and its images. Image links point into a folder named
/// after the file, with spaces escaped so every markdown app follows them.
fn write(path: &Path, text: &str, images: &[(String, zeroize::Zeroizing<Vec<u8>>)]) -> std::io::Result<()> {
    let mut text = text.to_string();
    if !images.is_empty() {
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("note");
        let folder = format!("{stem} images");
        let dir = path.with_file_name(&folder);
        std::fs::create_dir_all(&dir)?;
        for (n, (id, bytes)) in images.iter().enumerate() {
            let name = format!("image-{}.{}", n + 1, images::extension(bytes));
            std::fs::write(dir.join(&name), bytes.as_slice())?;
            let link = format!("{}/{name}", folder.replace(' ', "%20"));
            text = text.replace(&format!("(nm:{id})"), &format!("({link})"));
        }
    }
    std::fs::write(path, text)
}

/// Exports tab `index`. Locked notes can't be exported.
pub(super) fn export_note(index: usize) {
    let answer = unsafe {
        MessageBoxW(
            Some(main_hwnd()),
            w!("The exported file isn't encrypted. Anyone who can open the folder you save it in can read it, \
                and so can any backup or sync app that copies that folder.\n\nExport anyway?"),
            w!("Export note"),
            MB_OKCANCEL | MB_ICONWARNING,
        )
    };
    if answer != IDOK {
        return;
    }
    let note = with_app(|app| {
        let ed = app.tabs.get(index).filter(|e| !e.is_locked())?;
        let images: Vec<_> = ed.image_ids().into_iter().filter_map(|id| ed.image_bytes(&id).map(|b| (id, b))).collect();
        Some((ed.title.clone(), ed.text_for_save(), images))
    })
    .flatten();
    let Some((title, text, images)) = note else {
        return;
    };
    let Some(path) = ask_path(&format!("{}.md", file_stem(&title))) else {
        return;
    };
    if let Err(e) = write(&path, &text, &images) {
        session::info_box(&format!("The note couldn't be exported: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stems_drop_forbidden_characters() {
        assert_eq!(file_stem("Plans: Q3/Q4?"), "Plans  Q3 Q4");
        assert_eq!(file_stem("Long title cut short…"), "Long title cut short");
        assert_eq!(file_stem("***"), "Note");
    }

    #[test]
    fn images_land_beside_the_file_with_working_links() {
        let dir = std::env::temp_dir().join(format!("nm-export-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("My note.md");
        let id = "0123456789abcdef0123456789abcdef".to_string();
        let png = zeroize::Zeroizing::new(b"\x89PNG data".to_vec());
        write(&path, &format!("# Hi\n![image](nm:{id})\n"), &[(id, png)]).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "# Hi\n![image](My%20note%20images/image-1.png)\n");
        assert_eq!(std::fs::read(dir.join("My note images/image-1.png")).unwrap(), b"\x89PNG data");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
