//! One RichEdit control per note, restyled from its markdown after each edit.

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::c_void;

use windows::Win32::Foundation::{HGLOBAL, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{HDC, InvalidateRect, ScreenToClient};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::RichEdit::{
    CHARRANGE, EM_EXGETSEL, EM_EXLIMITTEXT, EM_EXSETSEL, EM_FINDTEXTEXW, EM_GETOLEINTERFACE,
    EM_PASTESPECIAL, EM_SETBKGNDCOLOR, EM_SETEVENTMASK, EM_SETTARGETDEVICE, ENM_CHANGE,
    ENM_DROPFILES, ENM_SELCHANGE, FINDTEXTEXW, IRichEditOle, ITextDocument, ITextFont, ITextPara, MSFTEDIT_CLASS,
    tomAutoColor, tomFalse, tomLineSpaceExactly, tomLineSpaceSingle, tomNone, tomResume, tomSingle, tomSuspend, tomTrue,
    tomUndefined,
};
use windows::Win32::UI::Controls::{EM_CHARFROMPOS, EM_POSFROMCHAR, EM_SCROLLCARET, SetWindowTheme};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VIRTUAL_KEY, VK_CONTROL, VK_DELETE, VK_INSERT, VK_SHIFT};
use windows::Win32::UI::Shell::{DefSubclassProc, DragAcceptFiles, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, ES_AUTOVSCROLL, GetClientRect, ES_MULTILINE, ES_NOHIDESEL, ES_WANTRETURN,
    GetCursorPos, IDC_HAND, LoadCursorW, SendMessageW, SetCursor, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_CHAR, WM_COPY, WM_CUT, WM_KEYDOWN, WM_LBUTTONDOWN, WM_PAINT, WM_PASTE, WM_SETCURSOR, WS_CHILD, WS_VSCROLL,
};
use windows::core::{BSTR, Interface, PCWSTR, w};

mod buffer;
mod caret;
pub(crate) mod control;
mod doc;
mod image;
mod inline;
mod paint;
mod render;
mod scroll;
mod table;
mod undo;

use zeroize::{Zeroize, Zeroizing};

use crate::autoformat::Edit;
use crate::images::{self, Picture};
use crate::markdown::{self, Style};
use crate::secret;
use crate::vault::ImageSource;
use crate::window;

thread_local! {
    /// Set when a WM_KEYDOWN was handled here, so the WM_CHAR that
    /// TranslateMessage already queued for it (Enter, Tab) gets dropped.
    static SKIP_CHAR: Cell<bool> = const { Cell::new(false) };
}

const CF_UNICODETEXT: usize = 13;
const EM_EMPTYUNDOBUFFER: u32 = 0x00CD;
const MAX_CHARS: isize = 16 * 1024 * 1024;
const MK_CONTROL: usize = 0x0008;
const FR_DOWN: usize = 1;

const BODY_FONT: &str = "Segoe UI";
const MONO_FONT: &str = "Consolas";
const BODY_PT: f32 = 11.0;
const MONO_PT: f32 = 10.5;
const HEADING_PT: [f32; 6] = [20.0, 16.0, 14.0, 12.5, 11.5, 11.0];
/// Row heights for a drawn table. The grid reads them back from RichEdit's layout.
pub const TABLE_ROW_PT: f32 = 21.0;
const TABLE_DELIMITER_PT: f32 = 2.0;
/// Image size limits and spacing, in pixels at 96 DPI.
const IMAGE_MAX_H: i32 = 420;
const IMAGE_SIDE_ROOM: i32 = 24;
const IMAGE_GAP: i32 = 8;

// TOM colors are COLORREF values, 0x00BBGGRR.
const HEADING_FG: i32 = 0x00F5_F3F2;
const ACCENT: i32 = 0x00F7_A27A;
const DIM: i32 = 0x0070_635C;
const QUOTE_FG: i32 = 0x00AB_A4A0;
const DONE_FG: i32 = 0x0076_6F6B;
const CODE_FG: i32 = 0x007B_C0E5;
const CODE_BG: i32 = 0x0031_2D2B;

/// Template fonts and paragraph formats. Each sets only the properties it
/// defines, so several can stack on one range.
struct Styles {
    base: ITextFont,
    heading: Vec<ITextFont>,
    bold: ITextFont,
    italic: ITextFont,
    strike: ITextFont,
    code: ITextFont,
    code_block: ITextFont,
    quote: ITextFont,
    link: ITextFont,
    accent: ITextFont,
    task_done: ITextFont,
    mono: ITextFont,
    dim: ITextFont,
    hidden: ITextFont,
    /// Table source under a drawn grid: body-sized, same color as the background.
    invisible: ITextFont,
    tiny: ITextFont,
    base_para: ITextPara,
    heading_para: ITextPara,
    quote_para: ITextPara,
    code_para: ITextPara,
    row_para: ITextPara,
    delimiter_para: ITextPara,
}

impl Styles {
    unsafe fn new(doc: &ITextDocument) -> windows::core::Result<Self> {
        unsafe {
            let range = doc.Range(0, 0)?;
            let font = || -> windows::core::Result<ITextFont> {
                let f = range.GetFont()?.GetDuplicate()?;
                f.Reset(tomUndefined)?;
                Ok(f)
            };
            let para = || -> windows::core::Result<ITextPara> {
                let p = range.GetPara()?.GetDuplicate()?;
                p.Reset(tomUndefined.0)?;
                Ok(p)
            };

            let base = font()?;
            base.SetName(&BSTR::from(BODY_FONT))?;
            base.SetSize(BODY_PT)?;
            base.SetForeColor(window::TEXT.0 as i32)?;
            base.SetBackColor(tomAutoColor.0)?;
            base.SetBold(tomFalse.0)?;
            base.SetItalic(tomFalse.0)?;
            base.SetStrikeThrough(tomFalse.0)?;
            base.SetUnderline(tomNone.0)?;
            base.SetHidden(tomFalse.0)?;

            let mut heading = Vec::new();
            for pt in HEADING_PT {
                let f = font()?;
                f.SetSize(pt)?;
                f.SetBold(tomTrue.0)?;
                f.SetForeColor(HEADING_FG)?;
                heading.push(f);
            }

            let bold = font()?;
            bold.SetBold(tomTrue.0)?;
            let italic = font()?;
            italic.SetItalic(tomTrue.0)?;
            let strike = font()?;
            strike.SetStrikeThrough(tomTrue.0)?;

            let code = font()?;
            code.SetName(&BSTR::from(MONO_FONT))?;
            code.SetSize(MONO_PT)?;
            code.SetForeColor(CODE_FG)?;
            code.SetBackColor(CODE_BG)?;

            let code_block = font()?;
            code_block.SetName(&BSTR::from(MONO_FONT))?;
            code_block.SetSize(MONO_PT)?;
            code_block.SetBackColor(CODE_BG)?;

            let quote = font()?;
            quote.SetItalic(tomTrue.0)?;
            quote.SetForeColor(QUOTE_FG)?;

            let link = font()?;
            link.SetForeColor(ACCENT)?;
            link.SetUnderline(tomSingle.0)?;

            let accent = font()?;
            accent.SetForeColor(ACCENT)?;

            let task_done = font()?;
            task_done.SetForeColor(DONE_FG)?;
            task_done.SetStrikeThrough(tomTrue.0)?;

            let mono = font()?;
            mono.SetName(&BSTR::from(MONO_FONT))?;
            mono.SetSize(MONO_PT)?;

            let dim = font()?;
            dim.SetForeColor(DIM)?;
            let hidden = font()?;
            hidden.SetHidden(tomTrue.0)?;

            let base_para = para()?;
            base_para.SetIndents(0.0, 0.0, 0.0)?;
            base_para.SetSpaceBefore(0.0)?;
            base_para.SetSpaceAfter(0.0)?;
            // Undo a table's fixed row height once the caret enters it.
            base_para.SetLineSpacing(tomLineSpaceSingle.0, 0.0)?;
            let heading_para = para()?;
            heading_para.SetSpaceBefore(8.0)?;
            heading_para.SetSpaceAfter(2.0)?;
            let quote_para = para()?;
            quote_para.SetIndents(0.0, 10.0, 0.0)?;
            let code_para = para()?;
            code_para.SetIndents(0.0, 6.0, 0.0)?;

            let invisible = font()?;
            invisible.SetName(&BSTR::from(BODY_FONT))?;
            invisible.SetSize(BODY_PT)?;
            invisible.SetForeColor(window::BG.0 as i32)?;
            invisible.SetBackColor(window::BG.0 as i32)?;
            let tiny = font()?;
            tiny.SetSize(1.0)?;
            let row_para = para()?;
            row_para.SetLineSpacing(tomLineSpaceExactly.0, TABLE_ROW_PT)?;
            let delimiter_para = para()?;
            delimiter_para.SetLineSpacing(tomLineSpaceExactly.0, TABLE_DELIMITER_PT)?;

            Ok(Self {
                base,
                heading,
                bold,
                italic,
                strike,
                code,
                code_block,
                quote,
                link,
                accent,
                task_done,
                mono,
                dim,
                hidden,
                invisible,
                tiny,
                base_para,
                heading_para,
                quote_para,
                code_para,
                row_para,
                delimiter_para,
            })
        }
    }
}

pub struct Editor {
    pub hwnd: HWND,
    doc: ITextDocument,
    styles: Styles,
    /// Text as of the last format pass, `\r` between paragraphs.
    text: Zeroizing<Vec<u16>>,
    parsed: markdown::Doc,
    /// Paragraph range, `[start, end]` with `end` on its `\r`, shown as raw markdown.
    active: (u32, u32),
    /// True between an edit and the format pass that follows it.
    pub dirty: bool,
    pub title: String,
    /// Indexes into `parsed.tables` drawn as grids, which is every table
    /// the caret isn't in.
    rendered: Vec<usize>,
    /// The vault's id for this note.
    pub note_id: String,
    /// True between an edit and the save that writes it to the vault.
    pub unsaved: bool,
    /// A password-protected note whose text isn't loaded.
    pub locked: bool,
    /// The note has its own password, whether or not it's open.
    pub protected: bool,
    /// Reads this note's encrypted images. None while the note is locked.
    images: Option<ImageSource>,
    /// Decoded images by id. None marks one that failed to load, so it
    /// shows as markdown instead of being retried on every keystroke.
    pictures: HashMap<String, Option<Picture>>,
    /// Image blocks drawn as pictures: index into `parsed.images` and size in pixels.
    shown: Vec<(usize, i32, i32)>,
    /// Control width the shown images were sized for.
    sized_for: i32,
}

impl Editor {
    pub fn new(parent: HWND, note_id: String) -> Option<Self> {
        unsafe {
            let instance = GetModuleHandleW(None).ok()?;
            let style = WS_CHILD
                | WS_VSCROLL
                | WINDOW_STYLE((ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN | ES_NOHIDESEL) as u32);
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                MSFTEDIT_CLASS,
                None,
                style,
                0,
                0,
                0,
                0,
                Some(parent),
                None,
                Some(instance.into()),
                None,
            )
            .ok()?;

            SendMessageW(hwnd, EM_EXLIMITTEXT, Some(WPARAM(0)), Some(LPARAM(MAX_CHARS)));
            SendMessageW(hwnd, EM_SETBKGNDCOLOR, Some(WPARAM(0)), Some(LPARAM(window::BG.0 as isize)));
            // A null target device wraps lines at the control's width.
            SendMessageW(hwnd, EM_SETTARGETDEVICE, Some(WPARAM(0)), Some(LPARAM(0)));
            let _ = SetWindowTheme(hwnd, w!("DarkMode_Explorer"), None);
            let _ = SetWindowSubclass(hwnd, Some(edit_proc), 1, 0);

            let mut raw: *mut c_void = std::ptr::null_mut();
            SendMessageW(hwnd, EM_GETOLEINTERFACE, Some(WPARAM(0)), Some(LPARAM(&mut raw as *mut _ as isize)));
            if raw.is_null() {
                let _ = DestroyWindow(hwnd);
                return None;
            }
            let ole = IRichEditOle::from_raw(raw);
            let Ok(doc) = ole.cast::<ITextDocument>() else {
                let _ = DestroyWindow(hwnd);
                return None;
            };
            let Ok(styles) = Styles::new(&doc) else {
                let _ = DestroyWindow(hwnd);
                return None;
            };

            let mut editor = Self {
                hwnd,
                doc,
                styles,
                text: Zeroizing::new(Vec::new()),
                parsed: markdown::Doc::default(),
                active: (0, 0),
                dirty: false,
                title: "Untitled".into(),
                rendered: Vec::new(),
                note_id,
                unsaved: false,
                locked: false,
                protected: false,
                images: None,
                pictures: HashMap::new(),
                shown: Vec::new(),
                sized_for: 0,
            };
            editor.format();
            // Dropped files arrive as EN_DROPFILES, which the window turns into images.
            DragAcceptFiles(hwnd, true);
            SendMessageW(
                hwnd,
                EM_SETEVENTMASK,
                Some(WPARAM(0)),
                Some(LPARAM((ENM_CHANGE | ENM_SELCHANGE | ENM_DROPFILES) as isize)),
            );
            Some(editor)
        }
    }

    /// Overwrites the note's text, clears undo history, and destroys the
    /// control. RichEdit frees its internal buffers without wiping them, so
    /// this is best effort: it removes the live copies this process can reach.
    pub fn wipe(mut self) {
        unsafe {
            let _ = self.doc.Undo(tomSuspend.0);
            let len = self.read_text().len();
            if let Ok(range) = self.doc.Range(0, i32::MAX) {
                let _ = range.SetText(&BSTR::from(" ".repeat(len).as_str()));
                let _ = range.SetText(&BSTR::new());
            }
            SendMessageW(self.hwnd, EM_EMPTYUNDOBUFFER, None, None);
            self.text.zeroize();
            self.title.zeroize();
            let _ = DestroyWindow(self.hwnd);
        }
    }

    /// The note as stored in the vault: `\n` line breaks, and without the
    /// paragraph mark RichEdit always keeps at the end.
    pub fn text_for_save(&self) -> Zeroizing<String> {
        let mut text = self.read_text();
        if text.last() == Some(&(b'\r' as u16)) {
            text.pop();
        }
        secret::replace(&secret::from_utf16(&text), "\r", "\n")
    }

    /// Replaces a range and sets the selection, as one undoable step.
    pub fn apply_edit(&mut self, edit: &Edit) {
        if !edit.changes_text() {
            self.select_and_reveal(edit.select.0, edit.select.1);
            return;
        }
        unsafe {
            if let Ok(range) = self.doc.Range(edit.start as i32, edit.end as i32) {
                let _ = range.SetText(&BSTR::from(edit.insert.as_str()));
            }
        }
        self.dirty = true;
        self.unsaved = true;
        self.select(edit.select.0, edit.select.1);
    }

    /// The selected text, `\r` between paragraphs.
    pub fn selected_text(&self) -> Zeroizing<String> {
        let (start, end) = self.selection();
        unsafe {
            self.doc
                .Range(start as i32, end as i32)
                .and_then(|r| r.GetText())
                .map(|b| secret::from_utf16(&b))
                .unwrap_or_default()
        }
    }

    pub fn read_text(&self) -> Zeroizing<Vec<u16>> {
        unsafe {
            self.doc
                .Range(0, i32::MAX)
                .and_then(|r| r.GetText())
                .map(|b| Zeroizing::new(b.to_vec()))
                .unwrap_or_default()
        }
    }

    /// Loads a note's text, with `\n` or `\r` line breaks, outside the undo
    /// history so Ctrl+Z can't empty a freshly opened note.
    pub fn set_text(&mut self, text: &str) {
        let crlf = secret::replace(text, "\r\n", "\r");
        let text = secret::replace(&crlf, "\n", "\r");
        unsafe {
            let mask = SendMessageW(self.hwnd, EM_SETEVENTMASK, Some(WPARAM(0)), Some(LPARAM(0)));
            let _ = self.doc.Undo(tomSuspend.0);
            if let Ok(r) = self.doc.Range(0, i32::MAX) {
                let _ = r.SetText(&BSTR::from(text.as_str()));
            }
            let _ = self.doc.Undo(tomResume.0);
            SendMessageW(self.hwnd, EM_SETEVENTMASK, Some(WPARAM(0)), Some(LPARAM(mask.0)));
        }
        self.select(0, 0);
        self.format();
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
        self.images = source;
        self.pictures.clear();
    }

    /// The bytes of one of this note's images, for export.
    pub fn image_bytes(&self, id: &str) -> Option<zeroize::Zeroizing<Vec<u8>>> {
        self.images.as_ref()?.load(id)
    }

    /// Image ids this note shows, in order.
    pub fn image_ids(&self) -> Vec<String> {
        crate::vault::image_refs(&self.text_for_save())
    }

    /// True for a note with nothing in it. A protected note never counts,
    /// since a locked one has no text loaded.
    pub fn is_empty(&self) -> bool {
        !self.protected
            && self.read_text().iter().all(|&c| c == b'\r' as u16 || c == b'\n' as u16 || c == b' ' as u16)
    }

    pub fn selection(&self) -> (u32, u32) {
        let mut cr = CHARRANGE::default();
        unsafe {
            SendMessageW(self.hwnd, EM_EXGETSEL, Some(WPARAM(0)), Some(LPARAM(&mut cr as *mut _ as isize)));
        }
        (cr.cpMin.max(0) as u32, cr.cpMax.max(0) as u32)
    }

    pub fn select(&self, start: u32, end: u32) {
        let cr = CHARRANGE {
            cpMin: start as i32,
            cpMax: end as i32,
        };
        unsafe {
            SendMessageW(self.hwnd, EM_EXSETSEL, Some(WPARAM(0)), Some(LPARAM(&cr as *const _ as isize)));
            SendMessageW(self.hwnd, EM_SCROLLCARET, None, None);
        }
    }

    /// The paragraphs touched by the selection, as `[start, end]` with `end` on the closing `\r`.
    fn paragraphs_of(&self, (from, to): (u32, u32)) -> (u32, u32) {
        let text = &self.text;
        let len = text.len() as u32;
        let from = from.min(len);
        let to = to.min(len);
        let start = text[..from as usize]
            .iter()
            .rposition(|&c| c == b'\r' as u16)
            .map_or(0, |i| i as u32 + 1);
        let end = text[to as usize..]
            .iter()
            .position(|&c| c == b'\r' as u16)
            .map_or(len, |i| to + i as u32);
        (start, end)
    }

    /// Re-reads the text, re-parses it, and restyles everything.
    pub fn format(&mut self) {
        if self.locked {
            return;
        }
        self.text = self.read_text();
        let source = secret::from_utf16(&self.text);
        self.parsed = markdown::parse(&source);
        self.title.zeroize();
        self.title = markdown::title(&source);
        self.load_pictures();
        self.active = self.paragraphs_of(self.selection());
        self.dirty = false;
        self.apply();
    }

    /// Restyles when the caret moves to another paragraph. Skipped while an
    /// edit is waiting for its format pass, since the cached text is stale.
    pub fn on_selection_change(&mut self) {
        if self.dirty {
            return;
        }
        let active = self.paragraphs_of(self.selection());
        if active != self.active {
            self.active = active;
            self.apply();
        }
    }

    /// Selects a range, restyles for the new caret line, then scrolls to it.
    /// Restyling changes line heights, so the scroll has to come last.
    pub fn select_and_reveal(&mut self, start: u32, end: u32) {
        self.select(start, end);
        self.on_selection_change();
        unsafe {
            SendMessageW(self.hwnd, EM_SCROLLCARET, None, None);
        }
    }

    /// Decodes images the note refers to that aren't decoded yet.
    fn load_pictures(&mut self) {
        let Some(source) = &self.images else {
            return;
        };
        for image in &self.parsed.images {
            if !self.pictures.contains_key(&image.id) {
                let picture = source.load(&image.id).and_then(|bytes| images::decode(&bytes));
                self.pictures.insert(image.id.clone(), picture);
            }
        }
        // Forget images the note no longer shows, so their pixels get wiped.
        let used: Vec<&str> = self.parsed.images.iter().map(|i| i.id.as_str()).collect();
        self.pictures.retain(|id, _| used.contains(&id.as_str()));
    }

    fn dpi(&self) -> i32 {
        match unsafe { GetDpiForWindow(self.hwnd) } {
            0 => 96,
            d => d as i32,
        }
    }

    fn width(&self) -> i32 {
        let mut rc = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut rc);
        }
        rc.right
    }

    /// An image's on-screen size: its own pixel size, shrunk to fit the
    /// editor's width and a maximum height.
    fn image_size(&self, pic: &Picture) -> (i32, i32) {
        let dpi = self.dpi();
        let max_w = (self.width() - window::scale(IMAGE_SIDE_ROOM, dpi as u32)).max(window::scale(40, dpi as u32));
        let max_h = window::scale(IMAGE_MAX_H, dpi as u32);
        let (nw, nh) = (pic.width as i64, pic.height as i64);
        let mut w = nw.min(max_w as i64);
        let mut h = nh * w / nw;
        if h > max_h as i64 {
            h = max_h as i64;
            w = nw * h / nh;
        }
        (w.max(1) as i32, h.max(1) as i32)
    }

    /// Restyles after the control changed width, so images fit again.
    pub fn reflow(&mut self) {
        if !self.locked && !self.dirty && !self.parsed.images.is_empty() && self.width() != self.sized_for {
            self.apply();
        }
    }

    fn apply(&mut self) {
        let (act_start, act_end) = self.active;
        let off_caret = |start: u32, end: u32| !(start <= act_end && end >= act_start);
        self.rendered = (0..self.parsed.tables.len())
            .filter(|&i| off_caret(self.parsed.tables[i].start, self.parsed.tables[i].end))
            .collect();
        self.sized_for = self.width();
        self.shown = (0..self.parsed.images.len())
            .filter_map(|i| {
                let image = &self.parsed.images[i];
                if !off_caret(image.start, image.end) {
                    return None;
                }
                let pic = self.pictures.get(&image.id)?.as_ref()?;
                let (w, h) = self.image_size(pic);
                Some((i, w, h))
            })
            .collect();
        let inside_rendered = |start: u32, end: u32| {
            self.rendered.iter().any(|&i| {
                let t = &self.parsed.tables[i];
                start >= t.start && end <= t.end
            }) || self.shown.iter().any(|&(i, ..)| {
                let image = &self.parsed.images[i];
                start >= image.start && end <= image.end
            })
        };

        let s = &self.styles;
        let doc = &self.doc;
        unsafe {
            let mask = SendMessageW(self.hwnd, EM_SETEVENTMASK, Some(WPARAM(0)), Some(LPARAM(0)));
            let _ = doc.Freeze();
            // Formatting must not land in the undo history, or Ctrl+Z would undo styles.
            let _ = doc.Undo(tomSuspend.0);

            if let Ok(all) = doc.Range(0, i32::MAX) {
                let _ = all.SetFont(&s.base);
                let _ = all.SetPara(&s.base_para);
            }

            // Block styles first, then inline, then syntax markers on top.
            let rank = |style: Style| match style {
                Style::Heading(_) | Style::Quote | Style::CodeBlock | Style::Table => 0,
                Style::Dim | Style::Marker => 2,
                _ => 1,
            };
            let mut spans: Vec<_> = self.parsed.spans.iter().collect();
            spans.sort_by_key(|sp| rank(sp.style));

            for sp in spans {
                if inside_rendered(sp.start, sp.end) {
                    continue;
                }
                let Ok(range) = doc.Range(sp.start as i32, sp.end as i32) else {
                    continue;
                };
                let font = match sp.style {
                    Style::Heading(level) => {
                        let _ = range.SetPara(&s.heading_para);
                        &s.heading[(level as usize).clamp(1, 6) - 1]
                    }
                    Style::Quote => {
                        let _ = range.SetPara(&s.quote_para);
                        &s.quote
                    }
                    Style::CodeBlock => {
                        let _ = range.SetPara(&s.code_para);
                        &s.code_block
                    }
                    Style::Table => &s.mono,
                    Style::Bold => &s.bold,
                    Style::Italic => &s.italic,
                    Style::Strike => &s.strike,
                    Style::Code => &s.code,
                    Style::Link => &s.link,
                    Style::Bullet => &s.accent,
                    Style::TaskBox => {
                        let _ = range.SetFont(&s.mono);
                        &s.accent
                    }
                    Style::TaskDone => &s.task_done,
                    Style::Rule | Style::Dim => &s.dim,
                    Style::Marker => {
                        let on_caret_line = sp.start <= act_end && sp.end > act_start;
                        if on_caret_line { &s.dim } else { &s.hidden }
                    }
                };
                let _ = range.SetFont(font);
            }

            // Drawn tables keep their text for caret and click mapping, but
            // invisible and at fixed row heights the grid can line up with.
            for &i in &self.rendered {
                let table = &self.parsed.tables[i];
                if let Ok(range) = doc.Range(table.start as i32, table.end as i32) {
                    let _ = range.SetFont(&s.invisible);
                }
                for row in &table.rows {
                    let Ok(range) = doc.Range(row.start as i32, row.end as i32) else {
                        continue;
                    };
                    if row.delimiter {
                        let _ = range.SetPara(&s.delimiter_para);
                        let _ = range.SetFont(&s.tiny);
                    } else {
                        let _ = range.SetPara(&s.row_para);
                    }
                }
            }

            // A drawn image's line keeps its markdown, invisible, at the
            // picture's height plus a gap.
            let dpi = self.dpi() as f32;
            for &(i, _, h) in &self.shown {
                let image = &self.parsed.images[i];
                let Ok(range) = doc.Range(image.start as i32, image.end as i32) else {
                    continue;
                };
                let _ = range.SetFont(&s.invisible);
                if let Ok(para) = s.base_para.GetDuplicate() {
                    let px = h + window::scale(IMAGE_GAP, dpi as u32);
                    let _ = para.SetLineSpacing(tomLineSpaceExactly.0, px as f32 * 72.0 / dpi);
                    let _ = range.SetPara(&para);
                }
            }

            let _ = doc.Undo(tomResume.0);
            let _ = doc.Unfreeze();
            SendMessageW(self.hwnd, EM_SETEVENTMASK, Some(WPARAM(0)), Some(LPARAM(mask.0)));
            // Repaint after this borrow ends so the grid gets drawn.
            if !self.rendered.is_empty() || !self.shown.is_empty() {
                let _ = InvalidateRect(Some(self.hwnd), None, false);
            }
        }
    }

    pub fn rendered_tables(&self) -> impl Iterator<Item = &markdown::Table> {
        self.rendered.iter().filter(move |_| !self.dirty).map(|&i| &self.parsed.tables[i])
    }

    /// Draws each shown image over its invisible line. The line's height
    /// is the picture plus a gap, and RichEdit puts the extra height above
    /// the text, so the picture ends a gap above the line's baseline.
    pub fn paint_images(&self, hdc: HDC) {
        if self.dirty {
            return;
        }
        let gap = window::scale(IMAGE_GAP, self.dpi() as u32);
        for &(i, w, h) in &self.shown {
            let image = &self.parsed.images[i];
            let Some(Some(pic)) = self.pictures.get(&image.id) else {
                continue;
            };
            let (x, y) = self.pos_from_char(image.start);
            let top = self.line_top(image.start, image.end, y, h + gap);
            images::paint(hdc, pic, RECT { left: x, top, right: x + w, bottom: top + h });
        }
    }

    /// The top of the line holding `start..end`, given its height. The next
    /// line's top is exact. The last line falls back to the caret position.
    fn line_top(&self, _start: u32, end: u32, y: i32, height: i32) -> i32 {
        let next = end + 1;
        if (next as usize) < self.text.len() {
            self.pos_from_char(next).1 - height
        } else {
            y
        }
    }

    /// Top-left of the character at `pos`, in the control's client coordinates.
    pub fn pos_from_char(&self, pos: u32) -> (i32, i32) {
        let mut pt = POINT::default();
        unsafe {
            SendMessageW(self.hwnd, EM_POSFROMCHAR, Some(WPARAM(&mut pt as *mut _ as usize)), Some(LPARAM(pos as isize)));
        }
        (pt.x, pt.y)
    }

    pub fn char_at_point(&self, x: i32, y: i32) -> u32 {
        let pt = POINT { x, y };
        let cp = unsafe {
            SendMessageW(self.hwnd, EM_CHARFROMPOS, Some(WPARAM(0)), Some(LPARAM(&pt as *const _ as isize)))
        };
        cp.0.max(0) as u32
    }

    pub fn link_at(&self, pos: u32) -> Option<String> {
        if self.dirty {
            return None;
        }
        self.parsed.link_at(pos).map(|l| l.url.clone())
    }

    pub fn has_task_at(&self, pos: u32) -> bool {
        !self.dirty && self.parsed.task_at(pos).is_some()
    }

    /// Flips `[ ]` and `[x]` at `pos`, as an undoable edit. Returns true if the text changed.
    pub fn toggle_task_at(&mut self, pos: u32) -> bool {
        match self.parsed.task_at(pos) {
            Some(task) if !self.dirty => self.set_task(task),
            _ => false,
        }
    }

    /// Flips the first task in the caret's paragraph.
    pub fn toggle_task_on_caret_line(&mut self) -> bool {
        if self.dirty {
            return false;
        }
        let (start, end) = self.active;
        match self.parsed.tasks.iter().find(|t| t.open >= start && t.open <= end) {
            Some(&task) => self.set_task(task),
            None => false,
        }
    }

    fn set_task(&mut self, task: markdown::Task) -> bool {
        let mark = if task.checked { " " } else { "x" };
        let changed = unsafe {
            self.doc
                .Range(task.open as i32 + 1, task.open as i32 + 2)
                .and_then(|r| r.SetText(&BSTR::from(mark)))
                .is_ok()
        };
        // The change notification can't reach the window from here, so
        // record the edit directly.
        if changed {
            self.dirty = true;
            self.unsaved = true;
        }
        changed
    }

    /// Finds `needle` after `from` (or before it when `forward` is false),
    /// wrapping around the end. Returns the match range.
    pub fn find(&self, needle: &[u16], from: u32, forward: bool) -> Option<(u32, u32)> {
        let len = self.read_text().len() as i32;
        let attempts = if forward { [(from as i32, len), (0, len)] } else { [(from as i32, 0), (len, 0)] };
        attempts.into_iter().find_map(|range| self.find_in(needle, range, forward))
    }

    fn find_in(&self, needle: &[u16], (min, max): (i32, i32), forward: bool) -> Option<(u32, u32)> {
        let mut z: Vec<u16> = needle.to_vec();
        z.push(0);
        let mut ft = FINDTEXTEXW {
            chrg: CHARRANGE { cpMin: min, cpMax: max },
            lpstrText: PCWSTR(z.as_ptr()),
            chrgText: CHARRANGE::default(),
        };
        let flags = if forward { FR_DOWN } else { 0 };
        let found = unsafe {
            SendMessageW(self.hwnd, EM_FINDTEXTEXW, Some(WPARAM(flags)), Some(LPARAM(&mut ft as *mut _ as isize)))
        };
        (found.0 >= 0).then_some((ft.chrgText.cpMin as u32, ft.chrgText.cpMax as u32))
    }

    /// Counts matches and reports which one starts at `at`, 1-based.
    pub fn count_matches(&self, needle: &[u16], at: u32) -> (usize, usize) {
        let len = self.read_text().len() as i32;
        let (mut total, mut index, mut pos) = (0, 0, 0);
        while let Some((a, b)) = self.find_in(needle, (pos, len), true) {
            total += 1;
            if a == at {
                index = total;
            }
            pos = b.max(a + 1) as i32;
            if total > 9999 {
                break;
            }
        }
        (total, index)
    }
}

/// Pastes clipboard text only, so rich text from browsers and Word arrives unformatted.
fn paste_plain(edit: HWND) {
    unsafe {
        SendMessageW(edit, EM_PASTESPECIAL, Some(WPARAM(CF_UNICODETEXT)), Some(LPARAM(0)));
    }
}

fn paste(edit: HWND) {
    if !window::on_paste(edit) {
        paste_plain(edit);
    }
}

pub fn clipboard_text(owner: HWND) -> Option<String> {
    unsafe {
        OpenClipboard(Some(owner)).ok()?;
        let text = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT as u32).ok()?;
            let global = HGLOBAL(handle.0);
            let ptr = GlobalLock(global) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
            let _ = GlobalUnlock(global);
            Some(s)
        })();
        let _ = CloseClipboard();
        text
    }
}

fn key_down(vk: VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(vk.0 as i32) < 0 }
}

fn lparam_point(lparam: LPARAM) -> (i32, i32) {
    ((lparam.0 & 0xFFFF) as i16 as i32, ((lparam.0 >> 16) & 0xFFFF) as i16 as i32)
}

unsafe extern "system" fn edit_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match msg {
        WM_KEYDOWN => {
            SKIP_CHAR.set(false);
            let vk = VIRTUAL_KEY(wparam.0 as u16);
            let ctrl = key_down(VK_CONTROL);
            let shift = key_down(VK_SHIFT);
            if (ctrl && vk.0 == u16::from(b'V')) || (shift && vk == VK_INSERT) {
                paste(hwnd);
                return LRESULT(0);
            }
            let copy = (ctrl && vk.0 == u16::from(b'C')) || (ctrl && vk == VK_INSERT);
            let cut = (ctrl && vk.0 == u16::from(b'X')) || (shift && vk == VK_DELETE);
            if copy || cut {
                window::on_copy(hwnd, cut);
                SKIP_CHAR.set(true);
                return LRESULT(0);
            }
            if window::on_editor_key(vk, ctrl, shift) {
                SKIP_CHAR.set(true);
                return LRESULT(0);
            }
        }
        // Control characters from shortcuts (Ctrl+T, Ctrl+Enter, Esc and so
        // on) would otherwise beep or insert junk. Keep Backspace, Tab and Enter.
        WM_CHAR => {
            if SKIP_CHAR.replace(false) {
                return LRESULT(0);
            }
            let c = wparam.0;
            let tab_ok = c == 0x09 && !key_down(VK_CONTROL);
            if c < 0x20 && c != 0x08 && c != 0x0D && !tab_ok {
                return LRESULT(0);
            }
        }
        WM_PASTE => {
            paste(hwnd);
            return LRESULT(0);
        }
        // Copies go through the window, as plain text kept out of history.
        WM_COPY | WM_CUT => {
            window::on_copy(hwnd, msg == WM_CUT);
            return LRESULT(0);
        }
        WM_PAINT => {
            let result = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
            window::paint_overlays(hwnd);
            return result;
        }
        WM_LBUTTONDOWN => {
            let (x, y) = lparam_point(lparam);
            if window::on_editor_click(hwnd, x, y, wparam.0 & MK_CONTROL != 0) {
                return LRESULT(0);
            }
        }
        // Only over the text area, not the scrollbar.
        WM_SETCURSOR if lparam.0 & 0xFFFF == 1 => {
            let mut pt = POINT::default();
            unsafe {
                let _ = GetCursorPos(&mut pt);
                let _ = ScreenToClient(hwnd, &mut pt);
            }
            if window::wants_hand_cursor(hwnd, pt.x, pt.y, key_down(VK_CONTROL)) {
                unsafe {
                    SetCursor(LoadCursorW(None, IDC_HAND).ok());
                }
                return LRESULT(1);
            }
        }
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::LibraryLoader::LoadLibraryW;

    const EM_CANUNDO: u32 = 0x00C6;

    fn parent() -> HWND {
        unsafe {
            LoadLibraryW(w!("Msftedit.dll")).unwrap();
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                None,
                WINDOW_STYLE(0),
                0,
                0,
                400,
                300,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        }
    }

    #[test]
    fn text_survives_save_and_load_unchanged() {
        let p = parent();
        for original in ["", "a", "a\n", "line one\n\n- item\n", "😀 **x**\n| a | b |"] {
            let mut ed = Editor::new(p, "t".into()).unwrap();
            ed.set_text(original);
            let saved = ed.text_for_save();
            assert_eq!(saved.as_str(), original);
            ed.set_text(&saved);
            assert_eq!(ed.text_for_save().as_str(), original);
            ed.wipe();
        }
    }

    #[test]
    fn loading_a_note_leaves_nothing_to_undo() {
        let mut ed = Editor::new(parent(), "t".into()).unwrap();
        ed.set_text("# loaded");
        let can_undo = unsafe { SendMessageW(ed.hwnd, EM_CANUNDO, None, None) };
        assert_eq!(can_undo.0, 0);
        ed.wipe();
    }
}
