//! The first-run recovery key screen, the lock screen, the settings page,
//! and the panels a password-protected note shows in place of its text.
//!
//! Layout and painting live here. The window owns the state and the text
//! field, and asks this module where things go and what a click hit.

use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    CreatePen, CreateSolidBrush, DT_CALCRECT, DT_LEFT, DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE, DT_VCENTER,
    DT_WORDBREAK, DeleteObject, DrawTextW, GetStockObject, HDC, HFONT, LineTo, MoveToEx, NULL_PEN, PS_SOLID,
    RoundRect, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use zeroize::Zeroizing;

use crate::theme;
use crate::window::scale;

const COL_W: i32 = 440;
const SIDE: i32 = 24;
const GAP_S: i32 = 8;
const GAP_M: i32 = 16;
const GAP_L: i32 = 24;
const WORD_COLS: usize = 4;
const WORD_ROW_H: i32 = 26;
const NUMBER_W: i32 = 22;
const FIELD_H: i32 = 96;
const LINE_FIELD_H: i32 = 36;
const BUTTON_H: i32 = 36;
const BUTTON_PAD: i32 = 20;
const BUTTON_MIN_W: i32 = 150;
const CHECK: i32 = 16;
const RADIUS: i32 = 8;


#[derive(Clone, Default)]
pub struct Status {
    pub text: String,
    pub error: bool,
}

impl Status {
    pub fn info(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            error: false,
        }
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            error: true,
        }
    }
}

pub enum Screen {
    /// First run: show the recovery key once, then create the vault.
    Setup {
        words: Zeroizing<Vec<String>>,
        entropy: Zeroizing<[u8; 32]>,
        confirmed: bool,
        busy: bool,
        status: Status,
    },
    /// First run, and Windows Hello did not enroll. The notes stay closed
    /// until it does.
    NeedsHello {
        busy: bool,
        status: Status,
    },
    Locked {
        /// Typing the recovery key instead of using Windows Hello.
        recovery: bool,
        busy: bool,
        status: Status,
        /// The vault has a Windows Hello copy of its key.
        hello: bool,
        /// Hello's key went missing or stopped matching. Set Hello up again
        /// after the next recovery unlock.
        hello_broken: bool,
    },
}

impl Screen {
    pub fn busy(&self) -> bool {
        match self {
            Screen::Setup { busy, .. } | Screen::NeedsHello { busy, .. } | Screen::Locked { busy, .. } => *busy,
        }
    }

    pub fn set_busy(&mut self, value: bool, new_status: Status) {
        match self {
            Screen::Setup { busy, status, .. }
            | Screen::NeedsHello { busy, status }
            | Screen::Locked { busy, status, .. } => {
                *busy = value;
                *status = new_status;
            }
        }
    }

    /// True when the recovery key text field should be on screen.
    pub fn wants_field(&self) -> bool {
        matches!(self, Screen::Locked { recovery: true, .. })
    }
}

/// What the editor area shows for a password-protected note.
#[derive(Clone)]
pub enum Panel {
    /// The note is locked: one field for its password or the recovery key.
    Unlock { busy: bool, status: Status },
    /// Choosing a password: a field and a confirmation field.
    SetPassword { busy: bool, status: Status },
}

impl Panel {
    pub fn busy(&self) -> bool {
        match self {
            Panel::Unlock { busy, .. } | Panel::SetPassword { busy, .. } => *busy,
        }
    }

    pub fn set_busy(&mut self, value: bool, new_status: Status) {
        match self {
            Panel::Unlock { busy, status } | Panel::SetPassword { busy, status } => {
                *busy = value;
                *status = new_status;
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Hello,
    ShowRecovery,
    Back,
    SubmitRecovery,
    ToggleConfirm,
    Continue,
    OpenSignInSettings,
    RetryHello,
    UnlockNote,
    SetPassword,
    CancelPassword,
    LockMenu,
    ToggleLockOnSleep,
    ToggleCapture,
    ToggleWrap,
    ToggleStartup,
    ChangeHotkey,
    WipeMenu,
    CloseSettings,
}

/// What the settings page shows, already turned into text.
pub struct SettingsView {
    pub lock_after: String,
    /// Shown only when the timer is set to never.
    pub lock_on_sleep: Option<bool>,
    pub hide_from_capture: bool,
    pub wrap_long_lines: bool,
    pub start_at_login: bool,
    pub hotkey: String,
    pub wipe_after: String,
    pub status: Status,
}

enum Kind {
    Filled,
    Link,
    Check(bool),
}

pub struct Button {
    rect: RECT,
    label: String,
    kind: Kind,
    enabled: bool,
    action: Action,
}

enum Item {
    Title(String),
    Body(String),
    /// A settings row's name: one line, full brightness.
    Label(String),
    Word(usize, String),
    Status(Status),
}

pub struct Fonts {
    pub title: HFONT,
    pub body: HFONT,
}

pub struct Layout {
    items: Vec<(RECT, Item)>,
    buttons: Vec<Button>,
    /// Where the text fields go, top to bottom.
    pub fields: Vec<RECT>,
}

impl Layout {
    pub fn hit(&self, x: i32, y: i32) -> Option<Action> {
        self.buttons
            .iter()
            .find(|b| b.enabled && x >= b.rect.left && x < b.rect.right && y >= b.rect.top && y < b.rect.bottom)
            .map(|b| b.action)
    }

    /// What Enter does: the filled button, if it's enabled.
    pub fn primary(&self) -> Option<Action> {
        self.buttons.iter().find(|b| matches!(b.kind, Kind::Filled) && b.enabled).map(|b| b.action)
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

// DrawTextW gets the slice's pointer even when it's empty, and for an empty
// Vec that pointer dangles. Windows reads it, so every caller skips empty text.

/// Height of `text` wrapped to `width`.
fn text_height(hdc: HDC, font: HFONT, text: &str, width: i32) -> i32 {
    let mut r = RECT {
        left: 0,
        top: 0,
        right: width,
        bottom: 0,
    };
    let mut w = wide(text);
    if w.is_empty() {
        return 0;
    }
    unsafe {
        let old = SelectObject(hdc, font.into());
        DrawTextW(hdc, &mut w, &mut r, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
        SelectObject(hdc, old);
    }
    r.bottom
}

fn text_width(hdc: HDC, font: HFONT, text: &str) -> i32 {
    let mut r = RECT::default();
    let mut w = wide(text);
    if w.is_empty() {
        return 0;
    }
    unsafe {
        let old = SelectObject(hdc, font.into());
        DrawTextW(hdc, &mut w, &mut r, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(hdc, old);
    }
    r.right
}

/// Stacks items top to bottom in a centered column, then centers the stack.
struct Builder<'a> {
    hdc: HDC,
    fonts: &'a Fonts,
    dpi: u32,
    left: i32,
    width: i32,
    y: i32,
    out: Layout,
}

impl Builder<'_> {
    fn px(&self, v: i32) -> i32 {
        scale(v, self.dpi)
    }

    fn gap(&mut self, v: i32) {
        self.y += self.px(v);
    }

    fn row(&self, h: i32) -> RECT {
        RECT {
            left: self.left,
            top: self.y,
            right: self.left + self.width,
            bottom: self.y + h,
        }
    }

    fn title(&mut self, text: &str) {
        let h = text_height(self.hdc, self.fonts.title, text, self.width);
        self.out.items.push((self.row(h), Item::Title(text.into())));
        self.y += h;
    }

    fn body(&mut self, text: &str) {
        let h = text_height(self.hdc, self.fonts.body, text, self.width);
        self.out.items.push((self.row(h), Item::Body(text.into())));
        self.y += h;
    }

    fn status(&mut self, status: &Status) {
        if status.text.is_empty() {
            return;
        }
        self.gap(GAP_M);
        let h = text_height(self.hdc, self.fonts.body, &status.text, self.width);
        self.out.items.push((self.row(h), Item::Status(status.clone())));
        self.y += h;
    }

    fn words(&mut self, words: &[String]) {
        let col_w = self.width / WORD_COLS as i32;
        let row_h = self.px(WORD_ROW_H);
        for (i, word) in words.iter().enumerate() {
            let (row, col) = (i / WORD_COLS, i % WORD_COLS);
            let left = self.left + col_w * col as i32;
            let top = self.y + row_h * row as i32;
            let rect = RECT {
                left,
                top,
                right: left + col_w,
                bottom: top + row_h,
            };
            self.out.items.push((rect, Item::Word(i + 1, word.clone())));
        }
        self.y += row_h * words.len().div_ceil(WORD_COLS) as i32;
    }

    fn field(&mut self) {
        let h = self.px(FIELD_H);
        self.out.fields.push(self.row(h));
        self.y += h;
    }

    fn line_field(&mut self) {
        let h = self.px(LINE_FIELD_H);
        self.out.fields.push(self.row(h));
        self.y += h;
    }

    fn check(&mut self, label: &'static str, checked: bool, enabled: bool, action: Action) {
        let h = self.px(BUTTON_H - 8);
        let w = self.px(CHECK) + self.px(10) + text_width(self.hdc, self.fonts.body, label);
        let rect = RECT {
            right: self.left + w,
            ..self.row(h)
        };
        self.out.buttons.push(Button {
            rect,
            label: label.into(),
            kind: Kind::Check(checked),
            enabled,
            action,
        });
        self.y += h;
    }

    /// A filled button with an optional text link beside it.
    fn buttons(&mut self, primary: (&'static str, bool, Action), link: Option<(&'static str, Action)>, link_enabled: bool) {
        let h = self.px(BUTTON_H);
        let w = (text_width(self.hdc, self.fonts.body, primary.0) + self.px(BUTTON_PAD) * 2).max(self.px(BUTTON_MIN_W));
        let rect = RECT {
            right: self.left + w,
            ..self.row(h)
        };
        self.out.buttons.push(Button {
            rect,
            label: primary.0.into(),
            kind: Kind::Filled,
            enabled: primary.1,
            action: primary.2,
        });
        if let Some((label, action)) = link {
            let left = rect.right + self.px(GAP_M);
            let lw = text_width(self.hdc, self.fonts.body, label) + self.px(8);
            self.out.buttons.push(Button {
                rect: RECT {
                    left,
                    right: left + lw,
                    ..rect
                },
                label: label.into(),
                kind: Kind::Link,
                enabled: link_enabled,
                action,
            });
        }
        self.y += h;
    }

    /// A settings row: its name on the left, its current value on the right
    /// as a link that changes it.
    fn choice(&mut self, label: &str, value: &str, action: Action) {
        let h = self.px(BUTTON_H - 8);
        let row = self.row(h);
        let w = text_width(self.hdc, self.fonts.body, value) + self.px(8);
        self.out.items.push((RECT { right: row.right - w - self.px(GAP_M), ..row }, Item::Label(label.into())));
        self.out.buttons.push(Button {
            rect: RECT { left: row.right - w, ..row },
            label: value.into(),
            kind: Kind::Link,
            enabled: true,
            action,
        });
        self.y += h;
    }

    fn finish(mut self, area: RECT) -> Layout {
        let height = self.y;
        let shift = area.top + ((area.bottom - area.top - height) / 2).max(self.px(GAP_M));
        let move_rect = |r: &mut RECT| {
            r.top += shift;
            r.bottom += shift;
        };
        for (r, _) in &mut self.out.items {
            move_rect(r);
        }
        for b in &mut self.out.buttons {
            move_rect(&mut b.rect);
        }
        for r in &mut self.out.fields {
            move_rect(r);
        }
        self.out
    }
}

fn builder<'a>(hdc: HDC, area: RECT, dpi: u32, fonts: &'a Fonts) -> Builder<'a> {
    let width = scale(COL_W, dpi).min(area.right - area.left - scale(SIDE, dpi) * 2).max(scale(160, dpi));
    Builder {
        hdc,
        fonts,
        dpi,
        left: area.left + (area.right - area.left - width) / 2,
        width,
        y: 0,
        out: Layout {
            items: Vec::new(),
            buttons: Vec::new(),
            fields: Vec::new(),
        },
    }
}

pub fn panel_layout(panel: &Panel, hdc: HDC, area: RECT, dpi: u32, fonts: &Fonts) -> Layout {
    let mut b = builder(hdc, area, dpi, fonts);
    match panel {
        Panel::Unlock { busy, status } => {
            b.title("This note is locked");
            b.gap(GAP_S);
            b.body("Type its password. If you forgot it, type your 24-word recovery key instead.");
            b.gap(GAP_M);
            b.line_field();
            b.gap(GAP_M);
            let label = if *busy { "Unlocking…" } else { "Unlock note" };
            b.buttons((label, !busy, Action::UnlockNote), None, false);
            b.status(status);
        }
        Panel::SetPassword { busy, status } => {
            b.title("Set a password for this note");
            b.gap(GAP_S);
            b.body(
                "Unlocking Hushpad won't open this note on its own. It will ask for this password, \
                 or your recovery key if you forget it.",
            );
            b.gap(GAP_M);
            b.line_field();
            b.gap(GAP_S);
            b.line_field();
            b.gap(GAP_M);
            let label = if *busy { "Setting password…" } else { "Set password" };
            b.buttons((label, !busy, Action::SetPassword), Some(("Cancel", Action::CancelPassword)), !busy);
            b.status(status);
        }
    }
    b.finish(area)
}

pub fn settings_layout(view: &SettingsView, hdc: HDC, area: RECT, dpi: u32, fonts: &Fonts) -> Layout {
    let mut b = builder(hdc, area, dpi, fonts);
    b.title("Settings");
    b.gap(GAP_L);
    b.choice("Lock after inactivity", &format!("{} \u{25BE}", view.lock_after), Action::LockMenu);
    if let Some(on) = view.lock_on_sleep {
        b.gap(GAP_S);
        b.check("Lock when Windows locks or sleeps", on, true, Action::ToggleLockOnSleep);
    }
    b.gap(GAP_S);
    b.check("Hide from screenshots and screen sharing", view.hide_from_capture, true, Action::ToggleCapture);
    b.gap(GAP_S);
    b.check("Wrap long lines", view.wrap_long_lines, true, Action::ToggleWrap);
    b.gap(GAP_S);
    b.check("Start Hushpad when I sign in", view.start_at_login, true, Action::ToggleStartup);
    b.gap(GAP_S);
    b.choice("Show or hide shortcut", &view.hotkey, Action::ChangeHotkey);
    b.gap(GAP_S);
    b.choice("Delete the vault after wrong recovery keys", &format!("{} \u{25BE}", view.wipe_after), Action::WipeMenu);
    b.gap(GAP_S);
    b.body(
        "Deleting stops guessing inside Hushpad. The files are removed, not overwritten, so someone \
         who copied the vault files beforehand can keep guessing on their own PC.",
    );
    b.gap(GAP_L);
    b.buttons(("Done", true, Action::CloseSettings), None, false);
    b.status(&view.status);
    b.finish(area)
}

pub fn layout(screen: &Screen, hdc: HDC, area: RECT, dpi: u32, fonts: &Fonts) -> Layout {
    let mut b = builder(hdc, area, dpi, fonts);

    match screen {
        Screen::Setup {
            words,
            confirmed,
            busy,
            status,
            ..
        } => {
            b.title("Save your recovery key");
            b.gap(GAP_S);
            b.body(
                "These 24 words unlock your notes if Windows Hello stops working, for example after \
                 a reinstall or on a new PC. Write them down and keep them somewhere safe. Hushpad \
                 shows them only now, and nobody can recover them for you.",
            );
            b.gap(GAP_L);
            b.words(words);
            b.gap(GAP_L);
            b.check("I wrote down all 24 words", *confirmed, !busy, Action::ToggleConfirm);
            b.gap(GAP_M);
            let label = if *busy { "Setting up…" } else { "Continue" };
            b.buttons((label, *confirmed && !busy, Action::Continue), None, false);
            b.status(status);
        }
        Screen::NeedsHello { busy, status } => {
            b.title("Hushpad needs Windows Hello");
            b.gap(GAP_S);
            b.body(
                "Hushpad opens your notes with Windows Hello, and it couldn't set that up. Add a                  PIN, fingerprint or face in Settings > Accounts > Sign-in options, then try again.                  Your notes stay closed until it works.",
            );
            b.gap(GAP_L);
            let label = if *busy { "Waiting for Windows Hello…" } else { "Try again" };
            b.buttons(
                (label, !busy, Action::RetryHello),
                Some(("Open sign-in options", Action::OpenSignInSettings)),
                !busy,
            );
            b.status(status);
        }
        Screen::Locked {
            recovery: false,
            busy,
            status,
            hello,
            ..
        } => {
            b.title("Hushpad is locked");
            b.gap(GAP_S);
            b.body("Your notes are encrypted on this PC.");
            b.gap(GAP_L);
            if *hello {
                b.buttons(
                    ("Unlock with Windows Hello", !busy, Action::Hello),
                    Some(("Use recovery key", Action::ShowRecovery)),
                    !busy,
                );
            } else {
                b.buttons(("Use recovery key", !busy, Action::ShowRecovery), None, false);
            }
            b.status(status);
        }
        Screen::Locked {
            recovery: true,
            busy,
            status,
            hello,
            ..
        } => {
            b.title("Unlock with your recovery key");
            b.gap(GAP_S);
            b.body("Type your 24 words in order, separated by spaces.");
            b.gap(GAP_M);
            b.field();
            b.gap(GAP_M);
            let label = if *busy { "Unlocking…" } else { "Unlock" };
            let back = hello.then_some(("Back", Action::Back));
            b.buttons((label, !busy, Action::SubmitRecovery), back, !busy);
            b.status(status);
        }
    }
    b.finish(area)
}

unsafe fn fill_round(hdc: HDC, r: RECT, color: COLORREF, radius: i32) {
    unsafe {
        let brush = CreateSolidBrush(color);
        let old_brush = SelectObject(hdc, brush.into());
        let old_pen = SelectObject(hdc, GetStockObject(NULL_PEN));
        let _ = RoundRect(hdc, r.left, r.top, r.right + 1, r.bottom + 1, radius, radius);
        SelectObject(hdc, old_pen);
        SelectObject(hdc, old_brush);
        let _ = DeleteObject(brush.into());
    }
}

unsafe fn draw(hdc: HDC, font: HFONT, text: &str, mut r: RECT, color: COLORREF, flags: windows::Win32::Graphics::Gdi::DRAW_TEXT_FORMAT) {
    let mut w = wide(text);
    if w.is_empty() {
        return;
    }
    unsafe {
        let old = SelectObject(hdc, font.into());
        SetTextColor(hdc, color);
        DrawTextW(hdc, &mut w, &mut r, flags | DT_NOPREFIX);
        SelectObject(hdc, old);
    }
}

pub fn paint(hdc: HDC, layout: &Layout, fonts: &Fonts, hover: Option<Action>, dpi: u32) {
    let px = |v: i32| scale(v, dpi);
    unsafe {
        SetBkMode(hdc, TRANSPARENT);
        for (r, item) in &layout.items {
            match item {
                Item::Title(t) => draw(hdc, fonts.title, t, *r, theme::text(), DT_WORDBREAK),
                Item::Body(t) => draw(hdc, fonts.body, t, *r, theme::muted(), DT_WORDBREAK),
                Item::Label(t) => draw(hdc, fonts.body, t, *r, theme::text(), DT_SINGLELINE | DT_VCENTER | DT_LEFT),
                Item::Status(s) => draw(hdc, fonts.body, &s.text, *r, if s.error { theme::error() } else { theme::muted() }, DT_WORDBREAK),
                Item::Word(n, word) => {
                    let num = RECT {
                        right: r.left + px(NUMBER_W),
                        ..*r
                    };
                    draw(hdc, fonts.body, &n.to_string(), num, theme::muted(), DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
                    let text = RECT {
                        left: r.left + px(NUMBER_W + 8),
                        ..*r
                    };
                    draw(hdc, fonts.body, word, text, theme::text(), DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                }
            }
        }

        for &field in &layout.fields {
            if theme::high_contrast() {
                // Same color as the page, so an outline marks the field.
                fill_round(hdc, field, theme::text(), px(RADIUS));
                let inner = RECT { left: field.left + 2, top: field.top + 2, right: field.right - 2, bottom: field.bottom - 2 };
                fill_round(hdc, inner, theme::field_bg(), px(RADIUS));
            } else {
                fill_round(hdc, field, theme::field_bg(), px(RADIUS));
            }
        }

        for b in &layout.buttons {
            let hovered = hover == Some(b.action) && b.enabled;
            match b.kind {
                Kind::Filled => {
                    let bg = match (b.enabled, hovered) {
                        (false, _) => theme::disabled_bg(),
                        (true, true) => theme::accent_hover(),
                        (true, false) => theme::accent(),
                    };
                    fill_round(hdc, b.rect, bg, px(RADIUS));
                    let fg = if b.enabled { theme::on_accent(hovered) } else { theme::disabled_text() };
                    draw(hdc, fonts.body, &b.label, b.rect, fg, DT_SINGLELINE | DT_VCENTER | windows::Win32::Graphics::Gdi::DT_CENTER);
                }
                Kind::Link => {
                    let fg = match (b.enabled, hovered) {
                        (false, _) => theme::disabled_text(),
                        (true, true) => theme::text(),
                        (true, false) => theme::link(),
                    };
                    draw(hdc, fonts.body, &b.label, b.rect, fg, DT_SINGLELINE | DT_VCENTER | DT_LEFT);
                }
                Kind::Check(checked) => {
                    let size = px(CHECK);
                    let top = b.rect.top + (b.rect.bottom - b.rect.top - size) / 2;
                    let bx = RECT {
                        left: b.rect.left,
                        top,
                        right: b.rect.left + size,
                        bottom: top + size,
                    };
                    let border = if hovered { theme::text() } else { theme::muted() };
                    fill_round(hdc, bx, if checked { theme::accent() } else { border }, px(4));
                    if !checked {
                        let inner = RECT {
                            left: bx.left + 1,
                            top: bx.top + 1,
                            right: bx.right - 1,
                            bottom: bx.bottom - 1,
                        };
                        fill_round(hdc, inner, theme::bg(), px(4));
                    } else {
                        // A check mark from two strokes.
                        let pen = CreatePen(PS_SOLID, px(2).max(2), theme::on_accent(false));
                        let old = SelectObject(hdc, pen.into());
                        let _ = MoveToEx(hdc, bx.left + size * 3 / 13, bx.top + size * 7 / 13, None);
                        let _ = LineTo(hdc, bx.left + size * 6 / 13, bx.top + size * 10 / 13);
                        let _ = LineTo(hdc, bx.left + size * 10 / 13, bx.top + size * 4 / 13);
                        SelectObject(hdc, old);
                        let _ = DeleteObject(pen.into());
                    }
                    let label = RECT {
                        left: bx.right + px(10),
                        ..b.rect
                    };
                    let fg = if b.enabled { theme::text() } else { theme::disabled_text() };
                    draw(hdc, fonts.body, &b.label, label, fg, DT_SINGLELINE | DT_VCENTER | DT_LEFT);
                }
            }
        }
    }
}
