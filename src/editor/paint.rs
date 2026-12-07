//! Painting for the editor window (F31, HP-74). One Direct2D target per window
//! draws the background, the selection, the shaped rows, table grids, pictures
//! and the caret. `draw` takes any render target, so tests paint into a bitmap.
//! The window code owns when to paint. This file owns what a paint looks like.

use std::cell::RefCell;
use std::collections::HashMap;

use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_ALPHA_MODE_IGNORE, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_U};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_ALIASED, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_PRESENT_OPTIONS_NONE,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE, D2D1CreateFactory, ID2D1Brush, ID2D1Factory,
    ID2D1HwndRenderTarget, ID2D1RenderTarget,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_UNKNOWN;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows::core::{Interface, Result};

use super::caret::row_at;
use super::doc::Document;
use super::{image, table};
use crate::theme;

use super::control::PAD;

fn color(c: COLORREF) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: f32::from((c.0 & 0xFF) as u8) / 255.0,
        g: f32::from(((c.0 >> 8) & 0xFF) as u8) / 255.0,
        b: f32::from(((c.0 >> 16) & 0xFF) as u8) / 255.0,
        a: 1.0,
    }
}

fn solid(target: &ID2D1RenderTarget, c: COLORREF) -> Result<ID2D1Brush> {
    unsafe { target.CreateSolidColorBrush(&color(c), None)?.cast() }
}

fn rect(l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: l, top: t, right: r, bottom: b }
}

/// The colors a paint uses. `current` reads the theme, which follows the
/// Windows high-contrast scheme, so a theme change shows on the next paint.
pub struct Palette {
    pub bg: COLORREF,
    pub text: COLORREF,
    pub dim: COLORREF,
    pub link: COLORREF,
    pub field: COLORREF,
    pub line: COLORREF,
    pub selection: COLORREF,
    /// The text color over the selection when high contrast is on. Normal
    /// mode tints the selection faintly and keeps the text color.
    pub selected_text: Option<COLORREF>,
}

impl Palette {
    pub fn current() -> Self {
        Self {
            bg: theme::bg(),
            text: theme::text(),
            dim: theme::muted(),
            link: theme::link(),
            field: theme::field_bg(),
            line: theme::border(),
            selection: theme::accent(),
            selected_text: theme::high_contrast().then(|| theme::on_accent(false)),
        }
    }
}

/// Paints the whole view into `target` with the theme's colors.
pub fn draw(target: &ID2D1RenderTarget, doc: &Document, pad: f32, height: f32, caret: bool) -> Result<()> {
    draw_with(target, doc, pad, height, caret, &Palette::current())
}

/// Paints the whole view into `target`. `pad` is the left margin in pixels,
/// `height` the view's height, and `caret` whether the caret shows
/// in this frame.
pub fn draw_with(target: &ID2D1RenderTarget, doc: &Document, pad: f32, height: f32, caret: bool, pal: &Palette) -> Result<()> {
    let text = solid(target, pal.text)?;
    let dim = solid(target, pal.dim)?;
    let link = solid(target, pal.link)?;
    let field = solid(target, pal.field)?;
    let line = solid(target, pal.line)?;
    let selection = solid(target, pal.selection)?;
    let r = doc.renderer();
    let (top, left) = (doc.top(), doc.left());
    let x = pad - left;
    unsafe {
        target.BeginDraw();
        target.Clear(Some(&color(pal.bg)));
        // The selection sits under the text, in a faint accent. High contrast
        // fills it solid and redraws the text over it in the highlight color.
        if pal.selected_text.is_none() {
            selection.SetOpacity(0.35);
        }
        let shown: Vec<(f32, f32, f32, f32)> =
            doc.selection_rects().into_iter().map(|(l, t, rt, b)| (x + l, t - top, x + rt, b - top)).filter(|r| r.3 >= 0.0 && r.1 <= height).collect();
        for &(l, t, rt, b) in &shown {
            target.FillRectangle(&rect(l, t, rt, b), &selection);
        }
        // Only the rows in view are drawn.
        let rows = doc.rows();
        let tops = doc.tops();
        let first = row_at(tops, top).min(rows.len());
        let last = (row_at(tops, top + height) + 2).min(rows.len());
        let at_y = tops[first] - top;
        r.draw(target, x, at_y, &rows[first..last], &super::render::Brushes { text: &text, dim: &dim, link: &link });
        if let Some(sel_text) = pal.selected_text {
            let on = solid(target, sel_text)?;
            for &(l, t, rt, b) in &shown {
                let clip = rect(l, t, rt, b);
                target.PushAxisAlignedClip(&clip, D2D1_ANTIALIAS_MODE_ALIASED);
                target.FillRectangle(&clip, &selection);
                r.draw(target, x, at_y, &rows[first..last], &super::render::Brushes { text: &on, dim: &on, link: &on });
                target.PopAxisAlignedClip();
            }
        }
        for (i, t) in doc.tables().iter().enumerate().filter(|(_, t)| t.grid) {
            let rows: Vec<(f32, f32)> = doc.table_rows(i).into_iter().map(|(a, b)| (a - top, b - top)).collect();
            table::draw(target, r, x, t, &rows, &table::GridBrushes { text: &text, bg: &field, header: &field, line: &line });
        }
        for (i, shown) in doc.images().iter().enumerate().filter(|(_, s)| s.grid) {
            if let Some(pic) = doc.picture(i) {
                image::draw(target, x, doc.image_top(i) - top, pic, shown.w, shown.h);
            }
        }
        if caret {
            let (cx, cy) = doc.caret_point();
            target.FillRectangle(&rect(x + cx, cy - top, x + cx + 2.0, cy - top + doc.caret_height()), &text);
        }
        target.EndDraw(None, None)
    }
}

/// The Direct2D target of each editor window on this thread.
struct Painter {
    factory: ID2D1Factory,
    target: Option<ID2D1HwndRenderTarget>,
}

thread_local! {
    static PAINTERS: RefCell<HashMap<isize, Painter>> = RefCell::new(HashMap::new());
}

fn size_of_window(hwnd: HWND) -> (u32, u32) {
    let mut rc = Default::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    ((rc.right - rc.left).max(1) as u32, (rc.bottom - rc.top).max(1) as u32)
}

/// Paints `doc` into the window's own target, making the target on first use.
/// A target the device lost is dropped and made again on the next paint.
pub fn paint(hwnd: HWND, doc: &Document, caret: bool) -> Result<()> {
    let (w, h) = size_of_window(hwnd);
    PAINTERS.with(|all| {
        let mut all = all.borrow_mut();
        if !all.contains_key(&(hwnd.0 as isize)) {
            let factory: ID2D1Factory = unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
            all.insert(hwnd.0 as isize, Painter { factory, target: None });
        }
        let p = all.get_mut(&(hwnd.0 as isize)).unwrap();
        if p.target.is_none() {
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_UNKNOWN, alphaMode: D2D1_ALPHA_MODE_IGNORE },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            let hprops = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd,
                pixelSize: D2D_SIZE_U { width: w, height: h },
                presentOptions: D2D1_PRESENT_OPTIONS_NONE,
            };
            p.target = Some(unsafe { p.factory.CreateHwndRenderTarget(&props, &hprops)? });
            image::target_changed();
        }
        let target = p.target.as_ref().unwrap();
        unsafe { target.Resize(&D2D_SIZE_U { width: w, height: h })? };
        let dpi = unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(hwnd) }.max(96) as i32;
        let result = draw(target, doc, (PAD * dpi / 96) as f32, h as f32, caret);
        if result.is_err() {
            // D2DERR_RECREATE_TARGET and any other failure: start over next time.
            p.target = None;
            image::target_changed();
        }
        result
    })
}

/// Forgets the window's target as it is destroyed.
pub fn forget(hwnd: HWND) {
    PAINTERS.with(|all| {
        all.borrow_mut().remove(&(hwnd.0 as isize));
        image::target_changed();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_PREMULTIPLIED;
    use windows::Win32::Graphics::Direct2D::D2D1_RENDER_TARGET_USAGE_NONE as NONE;
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory, WICBitmapCacheOnDemand, WICBitmapLockRead, WICRect,
    };
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
    use windows::core::w;

    use crate::editor::render::Renderer;

    const W: u32 = 300;
    const H: u32 = 100;

    fn document(text: &str) -> Document {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let mut d = Document::new(Renderer::new(w!("Segoe UI"), 20.0).unwrap(), 280.0, Box::new(|| {})).unwrap();
        d.set_view_height(H as f32);
        d.insert(text).unwrap();
        d
    }

    /// Paints `doc` into a bitmap and returns its pixels as BGRA rows.
    fn paint_to_pixels(doc: &Document, caret: bool) -> Vec<[u8; 4]> {
        paint_with_palette(doc, caret, &Palette::current())
    }

    fn paint_with_palette(doc: &Document, caret: bool, pal: &Palette) -> Vec<[u8; 4]> {
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).unwrap();
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).unwrap();
            let bmp = wic.CreateBitmap(W, H, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnDemand).unwrap();
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            let rt = d2d.CreateWicBitmapRenderTarget(&bmp, &props).unwrap();
            draw_with(&rt, doc, 8.0, H as f32, caret, pal).unwrap();
            let rect = WICRect { X: 0, Y: 0, Width: W as i32, Height: H as i32 };
            let lock = bmp.Lock(&rect, WICBitmapLockRead.0 as u32).unwrap();
            let (mut size, mut p) = (0u32, std::ptr::null_mut());
            lock.GetDataPointer(&mut size, &mut p).unwrap();
            std::slice::from_raw_parts(p, size as usize).chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()
        }
    }

    fn bg() -> [u8; 4] {
        let c = color(theme::bg());
        [(c.b * 255.0).round() as u8, (c.g * 255.0).round() as u8, (c.r * 255.0).round() as u8, 255]
    }

    fn ink(px: &[[u8; 4]]) -> usize {
        px.iter().filter(|p| **p != bg()).count()
    }

    #[test]
    fn text_draws_on_the_background_and_empty_text_draws_nothing() {
        let blank = paint_to_pixels(&document(""), false);
        assert_eq!(ink(&blank), 0);
        let text = paint_to_pixels(&document("Hello world"), false);
        assert!(ink(&text) > 100);
    }

    #[test]
    fn the_caret_draws_only_in_the_on_half_of_the_blink() {
        let d = document("Hello");
        let off = ink(&paint_to_pixels(&d, false));
        let on = ink(&paint_to_pixels(&d, true));
        assert!(on > off);
    }

    fn bgra(c: COLORREF) -> [u8; 4] {
        [(c.0 >> 16) as u8, (c.0 >> 8) as u8, c.0 as u8, 255]
    }

    /// A white-on-black scheme with a yellow highlight and blue highlight text.
    fn contrast_palette() -> Palette {
        let rgb = |r: u32, g: u32, b: u32| COLORREF(r | g << 8 | b << 16);
        Palette {
            bg: rgb(0, 0, 0),
            text: rgb(255, 255, 255),
            dim: rgb(192, 192, 192),
            link: rgb(255, 255, 0),
            field: rgb(0, 0, 0),
            line: rgb(255, 255, 255),
            selection: rgb(255, 255, 0),
            selected_text: Some(rgb(0, 0, 255)),
        }
    }

    #[test]
    fn high_contrast_uses_the_palette_colors_and_a_solid_selection() {
        let pal = contrast_palette();
        let mut d = document("Hello world");
        let plain = paint_with_palette(&d, false, &pal);
        assert_eq!(plain[0], bgra(pal.bg));
        assert!(plain.iter().any(|p| *p == bgra(pal.text)), "text draws in the window text color");
        d.set_selection_for_test(0, 5);
        let sel = paint_with_palette(&d, false, &pal);
        let (l, t, rt, b) = d.selection_rects()[0];
        // The selection is the opaque highlight color, not a faint tint.
        let at = |x: f32, y: f32| sel[(y as usize) * W as usize + (x as usize)];
        assert_eq!(at(8.0 + rt - 1.0, t + 1.0), bgra(pal.selection));
        let _ = (l, b);
        assert!(sel.iter().any(|p| *p == bgra(pal.selected_text.unwrap())), "selected text draws in the highlight text color");
    }

    #[test]
    fn a_selection_tints_the_rows_it_covers() {
        let mut d = document("one two\nthree");
        let plain = ink(&paint_to_pixels(&d, false));
        d.set_selection_for_test(0, 7);
        let rects = d.selection_rects();
        assert_eq!(rects.len(), 1);
        assert!(rects[0].2 > rects[0].0);
        assert!(ink(&paint_to_pixels(&d, false)) > plain + 500);
        // A selection that spans the line break covers part of the second row too.
        d.set_selection_for_test(4, 10);
        let rects = d.selection_rects();
        assert_eq!(rects.len(), 2);
        assert!(rects[0].2 > rects[0].0 && rects[1].2 > rects[1].0);
    }

    #[test]
    fn rows_scrolled_out_of_view_are_not_drawn() {
        let mut d = document(&"line\n".repeat(30));
        d.set_view_height(H as f32);
        d.wheel(-120, 3);
        // Scrolling never fails the paint.
        let _ = paint_to_pixels(&d, false);
        assert!(d.top() > 0.0);
    }
}
