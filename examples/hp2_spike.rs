//! HP-2 throwaway spike. Not part of the app: it lives under examples/ and only
//! builds with `cargo build --example hp2_spike`, which `cargo build --release`
//! does not touch.
//!
//! Question (D-015): after IDWriteTextAnalyzer shapes a string and Direct2D draws
//! the glyph run, does any copy of the text stay in this process?
//!
//! The marker text is never a literal. It is XOR-encoded in the binary, decoded
//! into buffers whose addresses the scan skips (the needles), and into one text
//! buffer that is shaped and then wiped. Scans run before the wipe (positive
//! control, must find the text buffer) and after it (the answer).
//!
//!   cargo run --example hp2_spike

use std::ffi::c_void;
use std::mem::size_of;

use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::core::*;

const KEY: u8 = 0x5a;
// "Zebra crossing at noon 7431" XOR 0x5a, so the literal is not in the image.
const ENC: [u8; 27] = [
    0x00, 0x3f, 0x38, 0x28, 0x3b, 0x7a, 0x39, 0x28, 0x35, 0x29, 0x29, 0x33, 0x34, 0x3d, 0x7a, 0x3b,
    0x2e, 0x7a, 0x34, 0x35, 0x35, 0x34, 0x7a, 0x6d, 0x6e, 0x69, 0x6b,
];

fn decode() -> String {
    ENC.iter().map(|b| (b ^ KEY) as char).collect()
}

/// Counts occurrences of each needle in all committed, readable memory of this
/// process. Hits that start inside one of `skip` (address, length) are ignored.
/// Returns (hits outside the image, hits inside the image, list of hit regions).
fn scan(needles: &[(&str, Vec<u8>)], skip: &[(usize, usize)]) -> Vec<String> {
    let mut out = Vec::new();
    let proc = unsafe { GetCurrentProcess() };
    let mut addr = 0usize;
    loop {
        let mut mbi = MEMORY_BASIC_INFORMATION::default();
        let got = unsafe {
            VirtualQuery(
                Some(addr as *const c_void),
                &mut mbi,
                size_of::<MEMORY_BASIC_INFORMATION>(),
            )
        };
        if got == 0 {
            break;
        }
        let base = mbi.BaseAddress as usize;
        let size = mbi.RegionSize;
        addr = base + size;
        let readable = mbi.State == MEM_COMMIT
            && (mbi.Protect.0 & (PAGE_GUARD.0 | PAGE_NOACCESS.0)) == 0
            && mbi.Protect.0 != 0;
        if !readable {
            continue;
        }
        let mut buf = vec![0u8; size];
        let mut read = 0usize;
        let ok = unsafe {
            ReadProcessMemory(
                proc,
                base as *const c_void,
                buf.as_mut_ptr() as *mut c_void,
                size,
                Some(&mut read),
            )
        };
        if ok.is_err() && read == 0 {
            continue;
        }
        let kind = match mbi.Type {
            MEM_IMAGE => "image",
            MEM_MAPPED => "mapped",
            _ => "private",
        };
        for (name, needle) in needles {
            let mut i = 0;
            while i + needle.len() <= read {
                if buf[i] == needle[0] && &buf[i..i + needle.len()] == needle.as_slice() {
                    let a = base + i;
                    let skipped = skip.iter().any(|&(s, l)| a >= s && a < s + l);
                    if !skipped {
                        out.push(format!("{name} at {a:#x} in {kind} region {base:#x}+{size:#x}"));
                    }
                    i += needle.len();
                } else {
                    i += 1;
                }
            }
        }
        // The scan buffer itself holds a copy of the region. Wipe it so it
        // cannot be found by a later pass through freed heap.
        buf.fill(0);
    }
    out
}

fn main() -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;

        // Needles: kept in buffers the scan skips by address.
        let marker = decode();
        let needle16: Vec<u16> = marker.encode_utf16().collect();
        let n16: Vec<u8> = needle16.iter().flat_map(|c| c.to_le_bytes()).collect();
        let n8: Vec<u8> = marker.as_bytes().to_vec();
        let mut marker = marker.into_bytes();
        marker.fill(0);
        let needles = vec![("utf16", n16.clone()), ("utf8", n8.clone())];
        let skip = vec![
            (needles[0].1.as_ptr() as usize, n16.len()),
            (needles[1].1.as_ptr() as usize, n8.len()),
            (needle16.as_ptr() as usize, needle16.len() * 2),
            (n16.as_ptr() as usize, n16.len()),
            (n8.as_ptr() as usize, n8.len()),
        ];

        // The note text: one UTF-16 buffer, shaped, then wiped.
        let mut text: Vec<u16> = ENC.iter().map(|b| (b ^ KEY) as u16).collect();
        let text_ptr = text.as_ptr() as usize;

        let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let mut coll: Option<IDWriteFontCollection> = None;
        dwrite.GetSystemFontCollection(&mut coll, false)?;
        let coll = coll.unwrap();
        let mut idx = 0u32;
        let mut exists = BOOL(0);
        coll.FindFamilyName(w!("Segoe UI"), &mut idx, &mut exists)?;
        let family = coll.GetFontFamily(idx)?;
        let font = family.GetFirstMatchingFont(
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            DWRITE_FONT_STYLE_NORMAL,
        )?;
        let face = font.CreateFontFace()?;
        let analyzer = dwrite.CreateTextAnalyzer()?;

        let len = text.len() as u32;
        // AnalyzeScript needs a COM callback object, which needs the windows-core
        // crate for #[implement]. Not added (P9.14), so the script analysis is the
        // default one, which is right for the Latin marker text.
        let analysis = DWRITE_SCRIPT_ANALYSIS::default();

        let max = (len * 3 / 2 + 16) as usize;
        let mut cluster = vec![0u16; len as usize];
        let mut tprops = vec![DWRITE_SHAPING_TEXT_PROPERTIES::default(); len as usize];
        let mut glyphs = vec![0u16; max];
        let mut gprops = vec![DWRITE_SHAPING_GLYPH_PROPERTIES::default(); max];
        let mut count = 0u32;
        analyzer.GetGlyphs(
            PCWSTR(text.as_ptr()),
            len,
            &face,
            false,
            false,
            &analysis,
            w!("en-US"),
            None,
            None,
            None,
            0,
            max as u32,
            cluster.as_mut_ptr(),
            tprops.as_mut_ptr(),
            glyphs.as_mut_ptr(),
            gprops.as_mut_ptr(),
            &mut count,
        )?;
        let em = 24.0f32;
        let mut advances = vec![0f32; count as usize];
        let mut offsets = vec![DWRITE_GLYPH_OFFSET::default(); count as usize];
        analyzer.GetGlyphPlacements(
            PCWSTR(text.as_ptr()),
            cluster.as_ptr(),
            tprops.as_mut_ptr(),
            len,
            glyphs.as_ptr(),
            gprops.as_ptr(),
            count,
            &face,
            em,
            false,
            false,
            &analysis,
            w!("en-US"),
            None,
            None,
            0,
            advances.as_mut_ptr(),
            offsets.as_mut_ptr(),
        )?;
        println!("shaped {len} UTF-16 units into {count} glyphs");

        // Positive control: the live text buffer must be found now.
        let before = scan(&needles, &skip);
        println!("scan after shaping, text buffer still live: {} hits", before.len());
        for h in &before {
            println!("  {h}");
        }

        // Draw the glyph run with Direct2D onto a WIC bitmap target.
        let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let bmp = wic.CreateBitmap(420, 60, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnDemand)?;
        let props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            usage: D2D1_RENDER_TARGET_USAGE_NONE,
            minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
        };
        let rt = d2d.CreateWicBitmapRenderTarget(&bmp, &props)?;
        let white = D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
        let black = D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
        let brush = rt.CreateSolidColorBrush(&black, None)?;
        let run = DWRITE_GLYPH_RUN {
            fontFace: std::mem::ManuallyDrop::new(Some(face.clone())),
            fontEmSize: em,
            glyphCount: count,
            glyphIndices: glyphs.as_ptr(),
            glyphAdvances: advances.as_ptr(),
            glyphOffsets: offsets.as_ptr(),
            isSideways: BOOL(0),
            bidiLevel: 0,
        };
        rt.BeginDraw();
        rt.Clear(Some(&white));
        rt.DrawGlyphRun(
            std::mem::transmute([8.0f32, 36.0f32]), // windows_numerics::Vector2, not re-exported
            &run,
            &brush,
            DWRITE_MEASURING_MODE_NATURAL,
        );
        rt.EndDraw(None, None)?;
        let _ = std::mem::ManuallyDrop::into_inner(run.fontFace);

        // Check pixels were drawn, so the draw call was real.
        let rect = WICRect { X: 0, Y: 0, Width: 420, Height: 60 };
        let lock = bmp.Lock(&rect, WICBitmapLockRead.0 as u32)?;
        let mut sz = 0u32;
        let mut p: *mut u8 = std::ptr::null_mut();
        lock.GetDataPointer(&mut sz, &mut p)?;
        let px = std::slice::from_raw_parts(p, sz as usize);
        let dark = px.chunks(4).filter(|c| c[0] < 128).count();
        println!("drawn: {dark} dark pixels of {}", sz / 4);
        drop(lock);

        // Wipe the text buffer and every shaping buffer that held text-derived data.
        text.fill(0);
        cluster.fill(0);
        println!("text buffer wiped (was at {text_ptr:#x})");

        let after = scan(&needles, &skip);
        println!("scan after draw and wipe: {} hits", after.len());
        for h in &after {
            println!("  {h}");
        }

        // Keep COM objects alive through the scan, then release and scan once more.
        drop((brush, rt, bmp, wic, d2d, analyzer, face, font, family, coll, dwrite));
        let released = scan(&needles, &skip);
        println!("scan after releasing every COM object: {} hits", released.len());
        for h in &released {
            println!("  {h}");
        }
        CoUninitialize();
    }
    Ok(())
}
