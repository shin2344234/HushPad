//! Image decoding, PNG encoding, clipboard images and painting, all through
//! WIC (Windows Imaging Component), which ships with Windows.
//!
//! Decoded pixels count as note content: they live in zeroizing buffers so
//! closing a tab or locking wipes them.

use windows::Win32::Foundation::{HGLOBAL, HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, HALFTONE, HDC, SRCCOPY, SetBrushOrgEx,
    SetStretchBltMode, StretchDIBits,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatPng, GUID_WICPixelFormat32bppBGRA, GUID_WICPixelFormat32bppPBGRA,
    IWICBitmapSource, IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapEncoderNoCache,
    WICBitmapInterpolationModeFant, WICBitmapPaletteTypeMedianCut, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::StructuredStorage::{CreateStreamOnHGlobal, GetHGlobalFromStream};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, STREAM_SEEK_CUR};
use windows::Win32::System::DataExchange::{
    CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW,
};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::core::{Interface, w};
use zeroize::Zeroizing;

use crate::window::BG;

/// Pasted and dropped images up to this size keep their original bytes.
/// Larger ones get re-encoded as PNG at a reduced size.
pub const KEEP_ORIGINAL_MAX: usize = 20 * 1024 * 1024;
/// The longest side a re-encoded image keeps.
const REENCODE_MAX_SIDE: u32 = 4096;
/// Files bigger than this aren't read at all.
pub const DROP_MAX: u64 = 200 * 1024 * 1024;
/// Decoded pixels never exceed this on their longest side. The editor shows
/// images at most window-sized, so more would only cost memory.
const DECODE_MAX_SIDE: u32 = 2560;
const CF_DIB: u32 = 8;

pub struct Picture {
    /// The image's own size in pixels, before any decode scaling.
    pub width: u32,
    pub height: u32,
    /// Decoded size and pixels: 32-bit BGR, top-down, already composited
    /// over the editor background so transparent parts match it.
    pix_w: u32,
    pix_h: u32,
    pixels: Zeroizing<Vec<u8>>,
}

impl Picture {
    /// The decoded pixels as premultiplied 32-bit BGRA, top-down: width, height, bytes.
    pub fn bgra(&self) -> (u32, u32, &[u8]) {
        (self.pix_w, self.pix_h, &self.pixels)
    }
}

fn factory() -> Option<IWICImagingFactory> {
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok() }
}

/// The first frame of an encoded image, as a WIC bitmap source.
fn source(f: &IWICImagingFactory, bytes: &[u8]) -> Option<(IWICBitmapSource, u32, u32)> {
    unsafe {
        let stream = f.CreateStream().ok()?;
        stream.InitializeFromMemory(bytes).ok()?;
        let decoder = f.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand).ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h).ok()?;
        if w == 0 || h == 0 {
            return None;
        }
        Some((frame.cast().ok()?, w, h))
    }
}

/// Scales `src` down so its longest side is at most `max`.
fn fit(f: &IWICImagingFactory, src: IWICBitmapSource, w: u32, h: u32, max: u32) -> Option<(IWICBitmapSource, u32, u32)> {
    let longest = w.max(h);
    if longest <= max {
        return Some((src, w, h));
    }
    let nw = ((w as u64 * max as u64) / longest as u64).max(1) as u32;
    let nh = ((h as u64 * max as u64) / longest as u64).max(1) as u32;
    unsafe {
        let scaler = f.CreateBitmapScaler().ok()?;
        scaler.Initialize(&src, nw, nh, WICBitmapInterpolationModeFant).ok()?;
        Some((scaler.cast().ok()?, nw, nh))
    }
}

fn convert(f: &IWICImagingFactory, src: &IWICBitmapSource, format: &windows::core::GUID) -> Option<IWICBitmapSource> {
    unsafe {
        let conv = f.CreateFormatConverter().ok()?;
        conv.Initialize(src, format, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeMedianCut).ok()?;
        conv.cast().ok()
    }
}

/// Decodes any format WIC knows (PNG, JPEG, GIF, BMP, TIFF, WebP, HEIC with
/// its codec installed) for display.
pub fn decode(bytes: &[u8]) -> Option<Picture> {
    let f = factory()?;
    let (src, width, height) = source(&f, bytes)?;
    let (src, pix_w, pix_h) = fit(&f, src, width, height, DECODE_MAX_SIDE)?;
    let src = convert(&f, &src, &GUID_WICPixelFormat32bppPBGRA)?;
    let stride = pix_w * 4;
    let mut pixels = Zeroizing::new(vec![0u8; (stride * pix_h) as usize]);
    unsafe {
        src.CopyPixels(std::ptr::null(), stride, &mut pixels).ok()?;
    }
    // Premultiplied alpha over the background: out = color + bg * (1 - alpha).
    let bg = [(BG.0 >> 16) as u8, (BG.0 >> 8) as u8, BG.0 as u8];
    for px in pixels.as_chunks_mut::<4>().0 {
        let keep = 255 - px[3] as u32;
        for c in 0..3 {
            px[c] = (px[c] as u32 + bg[c] as u32 * keep / 255).min(255) as u8;
        }
        px[3] = 255;
    }
    Some(Picture {
        width,
        height,
        pix_w,
        pix_h,
        pixels,
    })
}

/// Re-encodes an image as PNG, shrinking it to at most `max_side`.
fn to_png(bytes: &[u8], max_side: u32) -> Option<Vec<u8>> {
    let f = factory()?;
    let (src, w, h) = source(&f, bytes)?;
    let (src, w, h) = fit(&f, src, w, h, max_side)?;
    let src = convert(&f, &src, &GUID_WICPixelFormat32bppBGRA)?;
    unsafe {
        let stream = CreateStreamOnHGlobal(HGLOBAL::default(), true).ok()?;
        let encoder = f.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()).ok()?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache).ok()?;
        let mut frame = None;
        let mut options = None;
        encoder.CreateNewFrame(&mut frame, &mut options).ok()?;
        let frame = frame?;
        frame.Initialize(options.as_ref()).ok()?;
        frame.SetSize(w, h).ok()?;
        let mut format = GUID_WICPixelFormat32bppBGRA;
        frame.SetPixelFormat(&mut format).ok()?;
        frame.WriteSource(&src, std::ptr::null()).ok()?;
        frame.Commit().ok()?;
        encoder.Commit().ok()?;

        let mut len = 0u64;
        stream.Seek(0, STREAM_SEEK_CUR, Some(&mut len)).ok()?;
        let global = GetHGlobalFromStream(&stream).ok()?;
        read_global(global, Some(len as usize))
    }
}

/// Copies a global memory block, or its first `len` bytes.
unsafe fn read_global(global: HGLOBAL, len: Option<usize>) -> Option<Vec<u8>> {
    unsafe {
        let size = GlobalSize(global);
        let len = len.unwrap_or(size).min(size);
        let ptr = GlobalLock(global) as *const u8;
        if ptr.is_null() {
            return None;
        }
        let bytes = std::slice::from_raw_parts(ptr, len).to_vec();
        let _ = GlobalUnlock(global);
        Some(bytes)
    }
}

/// Checks that `bytes` is an image and returns what to store: the original
/// bytes when they're small enough, otherwise a smaller PNG.
pub fn prepare(bytes: Vec<u8>) -> Option<Vec<u8>> {
    let f = factory()?;
    source(&f, &bytes)?;
    if bytes.len() <= KEEP_ORIGINAL_MAX {
        Some(bytes)
    } else {
        to_png(&bytes, REENCODE_MAX_SIDE)
    }
}

/// Why a dropped file was not added.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Skip {
    TooBig,
    NotImage,
}

/// Reads a dropped file and prepares it for the vault, or says why not.
pub fn load_drop(path: &std::path::Path) -> Result<Vec<u8>, Skip> {
    match std::fs::metadata(path) {
        Ok(m) if m.is_file() && m.len() > DROP_MAX => return Err(Skip::TooBig),
        Ok(m) if m.is_file() => {}
        _ => return Err(Skip::NotImage),
    }
    std::fs::read(path).ok().and_then(prepare).ok_or(Skip::NotImage)
}

/// The warning for a drop that skipped files, or None when nothing was skipped.
pub fn skip_message(too_big: usize, not_image: usize) -> Option<String> {
    let big = match too_big {
        0 => None,
        1 => Some("That file is over 200 MB, so it was skipped.".to_string()),
        n => Some(format!("{n} files are over 200 MB, so they were skipped.")),
    };
    let other = match not_image {
        0 => None,
        1 => Some("That file isn't an image Hushpad can show, so it was skipped.".to_string()),
        n => Some(format!("{n} files aren't images Hushpad can show, so they were skipped.")),
    };
    match (big, other) {
        (Some(a), Some(b)) => Some(format!("{a}

{b}")),
        (a, b) => a.or(b),
    }
}

/// A file name extension for exported images, from their first bytes.
pub fn extension(bytes: &[u8]) -> &'static str {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => "png",
        [0xFF, 0xD8, 0xFF, ..] => "jpg",
        [b'G', b'I', b'F', b'8', ..] => "gif",
        [b'B', b'M', ..] => "bmp",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "webp",
        [b'I', b'I', 42, 0, ..] | [b'M', b'M', 0, 42, ..] => "tif",
        _ => "img",
    }
}

/// Builds a BMP file from a CF_DIB block, so WIC can decode it.
fn bmp_from_dib(dib: &[u8]) -> Option<Vec<u8>> {
    let u32_at = |i: usize| dib.get(i..i + 4).map(|b| u32::from_le_bytes(b.try_into().expect("4 bytes")));
    let header = u32_at(0)? as usize;
    let bits = u16::from_le_bytes(dib.get(14..16)?.try_into().ok()?) as u32;
    let compression = u32_at(16)?;
    let used = u32_at(32)?;
    let colors = if used > 0 {
        used
    } else if bits <= 8 {
        1 << bits
    } else {
        0
    };
    // BI_BITFIELDS (3) and BI_ALPHABITFIELDS (6) put their masks after a
    // plain 40-byte header. Larger headers hold them inside.
    let masks = if header == 40 && matches!(compression, 3 | 6) { if compression == 3 { 12 } else { 16 } } else { 0 };
    let offset = 14 + header + masks + colors as usize * 4;
    let total = 14 + dib.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(offset as u32).to_le_bytes());
    out.extend_from_slice(dib);
    Some(out)
}

/// An image on the clipboard, as file bytes ready to store. Apps that
/// offer PNG (browsers, Snipping Tool) keep it. Plain bitmaps become PNG.
pub fn clipboard_image(owner: HWND) -> Option<Vec<u8>> {
    unsafe {
        let png_format = RegisterClipboardFormatW(w!("PNG"));
        let has_png = png_format != 0 && IsClipboardFormatAvailable(png_format).is_ok();
        let has_dib = IsClipboardFormatAvailable(CF_DIB).is_ok();
        if !has_png && !has_dib {
            return None;
        }
        OpenClipboard(Some(owner)).ok()?;
        let read = |format: u32| GetClipboardData(format).ok().and_then(|h| read_global(HGLOBAL(h.0), None));
        let png = if has_png { read(png_format) } else { None };
        let dib = if png.is_none() && has_dib { read(CF_DIB) } else { None };
        let _ = CloseClipboard();
        match (png, dib) {
            (Some(png), _) => prepare(png),
            (None, Some(dib)) => to_png(&bmp_from_dib(&dib)?, REENCODE_MAX_SIDE),
            _ => None,
        }
    }
}

/// True when the clipboard holds an image and no text, which is when a
/// paste should insert the image.
pub fn clipboard_has_only_image() -> bool {
    const CF_UNICODETEXT: u32 = 13;
    unsafe {
        let png = RegisterClipboardFormatW(w!("PNG"));
        let image = IsClipboardFormatAvailable(CF_DIB).is_ok() || (png != 0 && IsClipboardFormatAvailable(png).is_ok());
        image && IsClipboardFormatAvailable(CF_UNICODETEXT).is_err()
    }
}

/// A 480x200 gradient as PNG, for the debug sample notes.
#[cfg(debug_assertions)]
pub fn sample_png() -> Vec<u8> {
    let (w, h) = (480i32, 200i32);
    let mut dib = Vec::new();
    dib.extend_from_slice(&40u32.to_le_bytes());
    dib.extend_from_slice(&w.to_le_bytes());
    dib.extend_from_slice(&h.to_le_bytes());
    dib.extend_from_slice(&1u16.to_le_bytes());
    dib.extend_from_slice(&32u16.to_le_bytes());
    dib.extend_from_slice(&[0; 24]);
    for y in 0..h {
        for x in 0..w {
            dib.extend_from_slice(&[(x * 255 / w) as u8, (y * 255 / h) as u8, 160, 0]);
        }
    }
    bmp_from_dib(&dib).and_then(|bmp| to_png(&bmp, 4096)).unwrap_or_default()
}

/// A `w` by 1 gray PNG, for tests of how a picture is sized and shown.
#[cfg(test)]
pub fn test_png(w: i32, h: i32) -> Vec<u8> {
    let mut dib = Vec::new();
    dib.extend_from_slice(&40u32.to_le_bytes());
    dib.extend_from_slice(&w.to_le_bytes());
    dib.extend_from_slice(&h.to_le_bytes());
    dib.extend_from_slice(&1u16.to_le_bytes());
    dib.extend_from_slice(&32u16.to_le_bytes());
    dib.extend_from_slice(&[0; 24]);
    dib.extend(std::iter::repeat_n(0x80u8, (w * h * 4) as usize));
    bmp_from_dib(&dib).and_then(|bmp| to_png(&bmp, 8192)).unwrap_or_default()
}

/// Draws `pic` scaled into `r`.
pub fn paint(hdc: HDC, pic: &Picture, r: RECT) {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: pic.pix_w as i32,
            // Negative height means the rows run top to bottom.
            biHeight: -(pic.pix_h as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        SetStretchBltMode(hdc, HALFTONE);
        let _ = SetBrushOrgEx(hdc, 0, 0, None);
        StretchDIBits(
            hdc,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            0,
            0,
            pic.pix_w as i32,
            pic.pix_h as i32,
            Some(pic.pixels.as_ptr().cast()),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn com() {
        use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
    }

    /// A 2x1 bitmap as CF_DIB would hold it: one red and one transparent-ish pixel.
    fn dib() -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&40u32.to_le_bytes());
        d.extend_from_slice(&2i32.to_le_bytes());
        d.extend_from_slice(&1i32.to_le_bytes());
        d.extend_from_slice(&1u16.to_le_bytes());
        d.extend_from_slice(&32u16.to_le_bytes());
        d.extend_from_slice(&[0; 24]);
        d.extend_from_slice(&[0, 0, 255, 0, 0, 255, 0, 0]);
        d
    }

    #[test]
    fn dib_round_trips_through_png() {
        com();
        let png = to_png(&bmp_from_dib(&dib()).unwrap(), 4096).unwrap();
        assert_eq!(extension(&png), "png");
        let pic = decode(&png).unwrap();
        assert_eq!((pic.width, pic.height), (2, 1));
        // BGR order: the first pixel is red.
        assert_eq!(&pic.pixels[..3], &[0, 0, 255]);
    }

    #[test]
    fn large_images_decode_scaled_but_keep_their_size() {
        com();
        let mut d = dib();
        d[4..8].copy_from_slice(&5000i32.to_le_bytes());
        d.truncate(40);
        d.extend(std::iter::repeat_n(0x80, 5000 * 4));
        let png = to_png(&bmp_from_dib(&d).unwrap(), 6000).unwrap();
        let pic = decode(&png).unwrap();
        assert_eq!((pic.width, pic.height), (5000, 1));
        assert_eq!(pic.pix_w, DECODE_MAX_SIDE);
    }

    #[test]
    fn garbage_is_not_an_image() {
        com();
        assert!(decode(b"not an image").is_none());
        assert!(prepare(b"still not".to_vec()).is_none());
    }

    #[test]
    fn skip_messages() {
        assert_eq!(skip_message(0, 0), None);
        assert_eq!(skip_message(1, 0).unwrap(), "That file is over 200 MB, so it was skipped.");
        assert_eq!(skip_message(0, 1).unwrap(), "That file isn't an image Hushpad can show, so it was skipped.");
        assert_eq!(skip_message(2, 0).unwrap(), "2 files are over 200 MB, so they were skipped.");
        assert!(skip_message(1, 3).unwrap().contains("

3 files aren't images"));
    }

    #[test]
    fn load_drop_classifies_files() {
        com();
        let dir = std::env::temp_dir().join(format!("hushpad-hp42-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let text = dir.join("a.txt");
        std::fs::write(&text, b"hello").unwrap();
        assert_eq!(load_drop(&text), Err(Skip::NotImage));
        assert_eq!(load_drop(&dir), Err(Skip::NotImage));
        assert_eq!(load_drop(&dir.join("missing.png")), Err(Skip::NotImage));
        let big = dir.join("big.bin");
        let f = std::fs::File::create(&big).unwrap();
        f.set_len(DROP_MAX + 1).unwrap();
        assert_eq!(load_drop(&big), Err(Skip::TooBig));
        let png = dir.join("p.png");
        std::fs::write(&png, sample_png()).unwrap();
        assert!(load_drop(&png).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
