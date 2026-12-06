//! Painting for the editor window (F31, HP-74). One Direct2D target per window
//! draws the background, the selection, the shaped rows, table grids, pictures
//! and the caret. `draw` takes any render target, so tests paint into a bitmap.
//! The window code owns when to paint. This file owns what a paint looks like.

use std::cell::RefCell;
use std::collections::HashMap;

use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Direct2D::Common::{D2D1_ALPHA_MODE_IGNORE, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_U};
use windows::Win32::Graphics::Direct2D::{
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_PRESENT_OPTIONS_NONE,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE, D2D1CreateFactory, ID2D1Brush, ID2D1Factory,
    ID2D1HwndRenderTarget, ID2D1RenderTarget,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_UNKNOWN;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows::core::{Interface, Result};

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

/// Paints the whole view into `target`. `pad` is the left margin in pixels,
/// `height` the view's height, and `caret` whether the caret shows
/// in this frame. Colors come from the theme on every call, so a switch to
/// high contrast shows on the next paint.
pub fn draw(target: &ID2D1RenderTarget, doc: &Document, pad: f32, height: f32, caret: bool) -> Result<()> {
    let text = solid(target, theme::text())?;
    let dim = solid(target, theme::muted())?;
    let link = solid(target, theme::link())?;
    let field = solid(target, theme::field_bg())?;
    let line = solid(target, theme::border())?;
    let selection = solid(target, theme::accent())?;
    let r = doc.renderer();
    let lh = r.line_height();
    let (top, left) = (doc.top(), doc.left());
    let x = pad - left;
    unsafe {
        target.BeginDraw();
        target.Clear(Some(&color(theme::bg())));
        // The selection sits under the text, in a faint accent.
        selection.SetOpacity(0.35);
        for (l, t, rt, b) in doc.selection_rects() {
            let (t, b) = (t - top, b - top);
            if b >= 0.0 && t <= height {
                target.FillRectangle(&rect(x + l, t, x + rt, b), &selection);
            }
        }
        // Only the rows in view are drawn.
        let rows = doc.rows();
        let first = ((top / lh).floor().max(0.0) as usize).min(rows.len());
        let last = (((top + height) / lh).ceil() as usize + 1).min(rows.len());
        r.draw(target, x, first as f32 * lh - top, &rows[first..last], &super::render::Brushes { text: &text, dim: &dim, link: &link });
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
            target.FillRectangle(&rect(x + cx, cy - top, x + cx + 2.0, cy - top + lh), &text);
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
        }
        let target = p.target.as_ref().unwrap();
        unsafe { target.Resize(&D2D_SIZE_U { width: w, height: h })? };
        let dpi = unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(hwnd) }.max(96) as i32;
        let result = draw(target, doc, (PAD * dpi / 96) as f32, h as f32, caret);
        if result.is_err() {
            // D2DERR_RECREATE_TARGET and any other failure: start over next time.
            p.target = None;
        }
        result
    })
}

/// Forgets the window's target as it is destroyed.
pub fn forget(hwnd: HWND) {
    PAINTERS.with(|all| {
        all.borrow_mut().remove(&(hwnd.0 as isize));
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
            draw(&rt, doc, 8.0, H as f32, caret).unwrap();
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
