//! One editor window per note (F31, D-012). The window and its text live in
//! `control.rs` and `doc.rs`. This file holds what the app tracks about each
//! tab: its note id, its title, and whether it has unsaved edits or is locked.

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{DestroyWindow, SW_HIDE, ShowWindow};
use zeroize::{Zeroize, Zeroizing};

mod buffer;
mod caret;
pub mod control;
mod doc;
mod image;
mod inline;
mod paint;
mod render;
mod scroll;
mod table;
mod undo;

use crate::markdown;
use crate::vault::{ImageSource, Vault};

pub use undo::Sealed;

/// The body font's size in points.
const BODY_PT: f32 = 11.0;

/// The id every editor window sends with its EN_CHANGE notice. The window finds the tab by handle.
const CONTROL_ID: u16 = 1;

fn history_aad(note_id: &str) -> String {
    format!("undo:{note_id}")
}

pub struct Editor {
    pub hwnd: HWND,
    /// True between an edit and the pass that refreshes the title.
    pub dirty: bool,
    pub title: String,
    /// The vault's id for this note.
    pub note_id: String,
    /// True between an edit and the save that writes it to the vault.
    pub unsaved: bool,
    /// A password-protected note whose text isn't loaded.
    pub locked: bool,
    /// The note has its own password, whether or not it's open.
    pub protected: bool,
}

impl Editor {
    pub fn new(parent: HWND, note_id: String, wrap: bool) -> Option<Self> {
        let hwnd = control::create(Some(parent), CONTROL_ID)?;
        control::set_wrap(hwnd, wrap);
        // The window shows the active tab's editor and hides the rest.
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
        Some(Self {
            hwnd,
            dirty: false,
            title: "Untitled".into(),
            note_id,
            unsaved: false,
            locked: false,
            protected: false,
        })
    }

    fn doc(&self) -> Option<&mut doc::Document> {
        control::doc(self.hwnd)
    }

    /// Wipes the note's text and undo history, and destroys the window.
    pub fn wipe(mut self) {
        if let Some(d) = self.doc() {
            d.wipe();
        }
        self.title.zeroize();
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }

    /// The note as stored in the vault, with `\n` line breaks.
    pub fn text_for_save(&self) -> Zeroizing<String> {
        Zeroizing::new(self.doc().map(|d| d.text().to_string()).unwrap_or_default())
    }

    /// The note as the search code reads it: UTF-16 with `\r` between paragraphs.
    pub fn read_text(&self) -> Zeroizing<Vec<u16>> {
        self.doc().map(|d| d.search_units()).unwrap_or_default()
    }

    /// Loads a note's text, outside the undo history so Ctrl+Z can't empty a freshly opened note.
    pub fn set_text(&mut self, text: &str) {
        if let Some(d) = self.doc() {
            d.load(text);
        }
        self.format();
    }

    /// Locking: seals the undo and redo steps under the vault key and drops the plaintext. The
    /// note's id is the associated data, so a history opens only for its own note. None when the
    /// note has nothing to undo or redo, or no text loaded.
    pub fn seal_history(&self, vault: &Vault) -> Option<Sealed> {
        if self.locked {
            return None;
        }
        let aad = history_aad(&self.note_id);
        self.doc()?.seal_history(|plain| vault.seal_blob(aad.as_bytes(), plain))
    }

    /// Unlocking: puts a sealed history back, after `set_text`. One that does not open leaves it empty.
    pub fn restore_history(&self, vault: &Vault, sealed: Sealed) {
        let aad = history_aad(&self.note_id);
        if let Some(d) = self.doc() {
            d.restore_history(sealed, |blob| vault.open_blob(aad.as_bytes(), blob));
        }
    }

    pub fn is_locked(&self) -> bool {
        self.locked
    }

    /// Turns this tab into a placeholder for a protected note that isn't open.
    pub fn set_locked(&mut self) {
        self.locked = true;
        self.protected = true;
        self.title = "Locked note".into();
    }

    pub fn set_images(&mut self, source: Option<ImageSource>) {
        if let Some(d) = self.doc() {
            let _ = d.set_images(source);
        }
    }

    /// The bytes of one of this note's images, for export.
    pub fn image_bytes(&self, id: &str) -> Option<Zeroizing<Vec<u8>>> {
        self.doc()?.image_bytes(id)
    }

    /// Image ids this note shows, in order.
    pub fn image_ids(&self) -> Vec<String> {
        crate::vault::image_refs(&self.text_for_save())
    }

    /// True for a note with nothing in it. A protected note never counts,
    /// since a locked one has no text loaded.
    pub fn is_empty(&self) -> bool {
        !self.protected && self.doc().is_none_or(|d| d.text().chars().all(|c| matches!(c, '\r' | '\n' | ' ')))
    }

    /// The selection as UTF-16 units of `read_text`, the caret twice when nothing is selected.
    pub fn selection(&self) -> (u32, u32) {
        self.doc().map_or((0, 0), |d| d.selection_units())
    }

    /// Selects a range of `read_text` units and scrolls to show it.
    pub fn select_and_reveal(&mut self, start: u32, end: u32) {
        control::select_and_reveal(self.hwnd, start, end);
    }

    /// Puts an image of this note on a line of its own at the caret.
    pub fn insert_image(&mut self, id: &str) {
        if self.doc().is_some_and(|d| d.insert_image(id).is_ok()) {
            // The change notice can't reach the window from inside its own borrow, so record the edit here.
            self.dirty = true;
            self.unsaved = true;
        }
    }

    /// Refreshes the title from the text.
    pub fn format(&mut self) {
        if self.locked {
            return;
        }
        self.title.zeroize();
        self.title = self.doc().map(|d| markdown::title(d.text())).unwrap_or_default();
        self.dirty = false;
    }

    /// Finds `needle` after `from` (or before it when `forward` is false),
    /// wrapping around the end. Returns the match range.
    pub fn find(&self, needle: &[u16], from: u32, forward: bool) -> Option<(u32, u32)> {
        self.doc()?.find(needle, from, forward)
    }

    /// Counts matches and reports which one starts at `at`, 1-based.
    pub fn count_matches(&self, needle: &[u16], at: u32) -> (usize, usize) {
        self.doc().map_or((0, 0), |d| d.count_matches(needle, at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, WINDOW_EX_STYLE, WINDOW_STYLE};
    use windows::core::w;

    fn parent() -> HWND {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), None, WINDOW_STYLE(0), 0, 0, 400, 300, None, None, None, None).unwrap()
        }
    }

    #[test]
    fn wrap_setting_decides_the_horizontal_scrollbar() {
        use windows::Win32::UI::WindowsAndMessaging::{GWL_STYLE, GetWindowLongW, WS_HSCROLL};
        let p = parent();
        let bar = |h: HWND| unsafe { GetWindowLongW(h, GWL_STYLE) as u32 & WS_HSCROLL.0 != 0 };
        let ed = Editor::new(p, "t".into(), false).unwrap();
        assert!(bar(ed.hwnd));
        control::set_wrap(ed.hwnd, true);
        assert!(!bar(ed.hwnd));
        ed.wipe();
        let ed = Editor::new(p, "t".into(), true).unwrap();
        assert!(!bar(ed.hwnd));
        ed.wipe();
    }

    #[test]
    fn text_survives_save_and_load_unchanged() {
        let p = parent();
        for original in ["", "a", "a\n", "line one\n\n- item\n", "😀 **x**\n| a | b |"] {
            let mut ed = Editor::new(p, "t".into(), true).unwrap();
            ed.set_text(original);
            let saved = ed.text_for_save();
            assert_eq!(saved.as_str(), original);
            ed.set_text(&saved);
            assert_eq!(ed.text_for_save().as_str(), original);
            ed.wipe();
        }
    }

    #[test]
    fn loading_a_note_leaves_nothing_to_undo_and_sets_the_title() {
        let mut ed = Editor::new(parent(), "t".into(), true).unwrap();
        ed.set_text("# loaded\r\nline two");
        assert_eq!(ed.text_for_save().as_str(), "# loaded\nline two");
        assert_eq!(ed.title, "loaded");
        let d = ed.doc().unwrap();
        assert!(!d.undo().unwrap());
        assert_eq!(ed.text_for_save().as_str(), "# loaded\nline two");
        ed.wipe();
    }

    #[test]
    fn find_and_selection_use_the_search_units() {
        let mut ed = Editor::new(parent(), "t".into(), true).unwrap();
        ed.set_text("one two\nthree two");
        let needle: Vec<u16> = "two".encode_utf16().collect();
        assert_eq!(ed.find(&needle, 0, true), Some((4, 7)));
        ed.select_and_reveal(4, 7);
        assert_eq!(ed.selection(), (4, 7));
        assert_eq!(ed.count_matches(&needle, 4), (2, 1));
        assert!(!ed.is_empty());
        ed.wipe();
    }

    #[test]
    fn selecting_a_match_invalidates_the_window() {
        use windows::Win32::Graphics::Gdi::{GetUpdateRect, ValidateRect};
        use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWNA, ShowWindow};
        let p = parent();
        let mut ed = Editor::new(p, "t".into(), true).unwrap();
        ed.set_text("one two\nthree two");
        unsafe {
            // A hidden window never keeps an update region.
            let _ = ShowWindow(p, SW_SHOWNA);
            let _ = ShowWindow(ed.hwnd, SW_SHOWNA);
            let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(ed.hwnd, 0, 0, 300, 200, false);
            let _ = ValidateRect(Some(ed.hwnd), None);
            assert!(!GetUpdateRect(ed.hwnd, None, false).as_bool());
        }
        ed.select_and_reveal(4, 7);
        assert!(unsafe { GetUpdateRect(ed.hwnd, None, false).as_bool() });
        ed.wipe();
    }

    #[test]
    fn an_image_goes_on_its_own_line_and_marks_the_note_unsaved() {
        let mut ed = Editor::new(parent(), "t".into(), true).unwrap();
        ed.set_text("abc");
        ed.select_and_reveal(3, 3);
        ed.insert_image("0123456789abcdef");
        assert_eq!(ed.text_for_save().as_str(), "abc\n![image](nm:0123456789abcdef)\n");
        assert!(ed.unsaved && ed.dirty);
        ed.wipe();
    }
}
