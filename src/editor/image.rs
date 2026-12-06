//! Images in place for the new editor (F31, HP-28). An image alone on its line
//! keeps its `![image](nm:id)` text, hidden, and the picture draws over the
//! line's rows. `Document` adds blank rows under the hidden line so the picture
//! has room. While the caret is on the line the markdown shows and no picture draws.

use std::cell::Cell;
use std::collections::HashMap;

use windows::Win32::Graphics::Direct2D::Common::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D_RECT_F, D2D_SIZE_U};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_PROPERTIES, ID2D1Bitmap, ID2D1RenderTarget,
};
use windows::core::Interface;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT};

use crate::images::{Gpu, Picture};
use crate::markdown;

/// Sizes at the body font's em, which is 11 pt at 96 dpi.
const BODY_EM: f32 = 11.0 * 96.0 / 72.0;
const MAX_H: f32 = 420.0;
const SIDE_ROOM: f32 = 24.0;
const GAP: f32 = 8.0;
const MIN_W: f32 = 40.0;

/// An image line of the note whose picture is decoded.
pub struct Shown {
    /// Byte offsets of the line, without its line break.
    pub start: usize,
    pub end: usize,
    pub id: String,
    /// The picture's size on screen.
    pub w: f32,
    pub h: f32,
    /// How many rows the picture covers, its gap included.
    pub rows: usize,
    /// True while the picture draws, which hides the source. False while the caret is on the line.
    pub grid: bool,
}

/// The decoded pictures by id. None marks one that failed to load, so it is not tried again.
pub type Pictures = HashMap<String, Option<Picture>>;

/// A picture's on-screen size: its own pixel size, shrunk to fit the width and the maximum height.
pub fn size(pic: &Picture, width: f32, em: f32) -> (f32, f32) {
    let scale = em / BODY_EM;
    let max_w = (width - SIDE_ROOM * scale).max(MIN_W * scale);
    let max_h = MAX_H * scale;
    let (nw, nh) = (pic.width as f32, pic.height as f32);
    let mut w = nw.min(max_w);
    let mut h = nh * w / nw;
    if h > max_h {
        h = max_h;
        w = nw * h / nh;
    }
    (w.max(1.0), h.max(1.0))
}

/// The images of `doc` that have a picture. `bytes` maps a UTF-16 offset of the
/// parse to a byte offset of the text (see `inline::byte_map`). Every one starts with `grid` set.
pub fn build(doc: &markdown::Doc, bytes: &[usize], pictures: &Pictures, width: f32, em: f32, lh: f32) -> Vec<Shown> {
    let at = |u: u32| bytes[(u as usize).min(bytes.len() - 1)];
    let gap = GAP * em / BODY_EM;
    doc.images
        .iter()
        .filter_map(|image| {
            let pic = pictures.get(&image.id)?.as_ref()?;
            let (w, h) = size(pic, width, em);
            let rows = ((h + gap) / lh).ceil() as usize;
            Some(Shown { start: at(image.start), end: at(image.end), id: image.id.clone(), w, h, rows, grid: true })
        })
        .collect()
}

thread_local! {
    /// Counts the render targets made and dropped on this thread. A cached bitmap is
    /// good only for the target and epoch it was made under, so a new target can
    /// never pick up a bitmap of a dropped one that had the same address.
    static EPOCH: Cell<u64> = const { Cell::new(0) };
}

/// Call when a render target is made or dropped. Cached bitmaps rebuild on the next draw.
pub fn target_changed() {
    EPOCH.with(|e| e.set(e.get() + 1));
}

/// Uploads `pic` to `target`.
fn upload(target: &ID2D1RenderTarget, pic: &Picture) -> Option<ID2D1Bitmap> {
    let (pw, ph, pixels) = pic.bgra();
    let props = D2D1_BITMAP_PROPERTIES {
        pixelFormat: windows::Win32::Graphics::Direct2D::Common::D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT(DXGI_FORMAT_B8G8R8A8_UNORM.0),
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
    };
    unsafe { target.CreateBitmap(D2D_SIZE_U { width: pw, height: ph }, Some(pixels.as_ptr().cast()), pw * 4, &props).ok() }
}

/// Draws `pic` scaled into `w` by `h` with its top left corner at `x`, `top`.
/// The bitmap is built on the first draw for a target and kept in the picture.
pub fn draw(target: &ID2D1RenderTarget, x: f32, top: f32, pic: &Picture, w: f32, h: f32) {
    let key = (target.as_raw() as usize, EPOCH.with(Cell::get));
    let mut cache = pic.gpu.borrow_mut();
    if cache.as_ref().is_none_or(|g| g.key != key) {
        *cache = upload(target, pic).map(|bitmap| Gpu { key, bitmap });
    }
    let Some(gpu) = cache.as_ref() else {
        return;
    };
    let to = D2D_RECT_F { left: x, top, right: x + w, bottom: top + h };
    unsafe { target.DrawBitmap(&gpu.bitmap, Some(&to), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Direct2D::Common::{D2D1_COLOR_F, D2D1_PIXEL_FORMAT};
    use windows::Win32::Graphics::Direct2D::{
        D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_RENDER_TARGET_PROPERTIES,
        D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE, D2D1CreateFactory, ID2D1Factory,
    };
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory, WICBitmapCacheOnDemand,
        WICBitmapLockRead, WICRect,
    };
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};

    #[test]
    fn size_shrinks_to_the_width_and_the_maximum_height() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let em = BODY_EM;
        let pic = |w, h| crate::images::decode(&crate::images::test_png(w, h)).unwrap();
        assert_eq!(size(&pic(100, 50), 600.0, em), (100.0, 50.0));
        assert_eq!(size(&pic(1000, 500), 424.0, em), (400.0, 200.0));
        // Tall pictures stop at the maximum height, keeping their shape.
        assert_eq!(size(&pic(100, 840), 600.0, em), (50.0, 420.0));
        // A larger em scales the limits.
        assert_eq!(size(&pic(100, 840), 600.0, em * 2.0), (100.0, 840.0));
    }

    /// Counts the gray pixels (the test picture is 0x80 gray) after drawing it at 10, 5 at 60 by 40.
    #[test]
    fn draw_paints_the_picture_inside_its_rectangle() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let pic = crate::images::decode(&crate::images::test_png(20, 20)).unwrap();
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).unwrap();
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).unwrap();
            let bmp = wic.CreateBitmap(100, 80, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnDemand).unwrap();
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            let rt = d2d.CreateWicBitmapRenderTarget(&bmp, &props).unwrap();
            rt.BeginDraw();
            rt.Clear(Some(&D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }));
            draw(&rt, 10.0, 5.0, &pic, 60.0, 40.0);
            rt.EndDraw(None, None).unwrap();
            let rect = WICRect { X: 0, Y: 0, Width: 100, Height: 80 };
            let lock = bmp.Lock(&rect, WICBitmapLockRead.0 as u32).unwrap();
            let (mut size, mut p) = (0u32, std::ptr::null_mut());
            lock.GetDataPointer(&mut size, &mut p).unwrap();
            let px = std::slice::from_raw_parts(p, size as usize);
            let at = |x: usize, y: usize| px[(y * 100 + x) * 4];
            // Inside the rectangle is the picture's color, outside is the white background.
            assert!(at(40, 25) < 250, "{}", at(40, 25));
            assert_eq!((at(5, 25), at(40, 60), at(80, 25)), (255, 255, 255));
        }
    }

    /// The refcount of a COM object after one more AddRef, so it counts every holder plus one.
    fn holders(bitmap: &ID2D1Bitmap) -> u32 {
        unsafe {
            let u: windows::core::IUnknown = bitmap.cast().unwrap();
            let n = (Interface::vtable(&u).AddRef)(u.as_raw());
            (Interface::vtable(&u).Release)(u.as_raw());
            // `u` itself holds one reference.
            n - 1
        }
    }

    #[test]
    fn the_bitmap_is_built_once_per_target_and_drops_with_the_picture() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let pic = crate::images::decode(&crate::images::test_png(20, 20)).unwrap();
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).unwrap();
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).unwrap();
            let bmp = wic.CreateBitmap(100, 80, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnDemand).unwrap();
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            let rt = d2d.CreateWicBitmapRenderTarget(&bmp, &props).unwrap();
            let paint = |rt: &ID2D1RenderTarget| {
                rt.BeginDraw();
                draw(rt, 10.0, 5.0, &pic, 60.0, 40.0);
                rt.EndDraw(None, None).unwrap();
                pic.gpu.borrow().as_ref().unwrap().bitmap.clone()
            };
            // Paints on one target share one bitmap.
            let first = paint(&rt);
            let second = paint(&rt);
            assert_eq!(first.as_raw(), second.as_raw());
            // A new target epoch, as when the window's target is recreated, builds a new bitmap.
            target_changed();
            let third = paint(&rt);
            assert_ne!(first.as_raw(), third.as_raw());
            // Dropping the picture releases its reference to the bitmap.
            let before = holders(&third);
            drop(pic);
            assert_eq!(holders(&third), before - 1);
        }
    }
}
