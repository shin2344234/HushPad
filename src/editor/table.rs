//! Tables as grids for the new editor (F31, HP-27). A table's source lines stay
//! in the text, hidden, so the caret and the offsets keep working. `build`
//! shapes each cell once into glyph data, and `draw` paints the grid over the
//! source lines' rows. Cells hold `ShapedLine` values, never text.

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{ID2D1Brush, ID2D1RenderTarget};
use windows::core::Result;

use super::render::{BOLD, Brushes, Renderer, ShapedLine};
use crate::markdown::{self, Align};

/// Space left and right of a cell's text, and the narrowest a column gets.
pub const PAD: f32 = 10.0;
pub const MIN_COL: f32 = 40.0;

pub struct Row {
    /// Byte offsets of the source line, without its line break.
    pub start: usize,
    /// The `|---|---|` line under the header, drawn as a rule.
    pub delimiter: bool,
    pub cells: Vec<ShapedLine>,
}

pub struct Table {
    /// Byte offsets of the table's source, first line start to last line end.
    pub start: usize,
    pub end: usize,
    pub rows: Vec<Row>,
    pub aligns: Vec<Align>,
    /// Each column's width, padding included.
    pub widths: Vec<f32>,
    /// True while the grid draws, which hides the source. False while the caret is in the table.
    pub grid: bool,
}

impl Table {
    /// Total width of the grid.
    pub fn width(&self) -> f32 {
        self.widths.iter().sum()
    }
}

/// The colors a grid draws with.
pub struct GridBrushes<'a> {
    pub text: &'a ID2D1Brush,
    pub bg: &'a ID2D1Brush,
    pub header: &'a ID2D1Brush,
    pub line: &'a ID2D1Brush,
}

/// Shapes the cells of every table in `doc`. `bytes` maps a UTF-16 offset of the
/// parse to a byte offset of `text` (see `inline::byte_map`). Every table starts
/// with `grid` set.
pub fn build(renderer: &Renderer, doc: &markdown::Doc, bytes: &[usize]) -> Result<Vec<Table>> {
    let at = |u: u32| bytes[(u as usize).min(bytes.len() - 1)];
    let mut out = Vec::with_capacity(doc.tables.len());
    for t in &doc.tables {
        let ncols = t.rows.iter().filter(|r| !r.delimiter).map(|r| r.cells.len()).max().unwrap_or(0).max(1);
        let mut widths = vec![MIN_COL; ncols];
        let mut rows = Vec::with_capacity(t.rows.len());
        for (i, r) in t.rows.iter().enumerate() {
            let mut cells = Vec::new();
            if !r.delimiter {
                for (c, (_, text)) in r.cells.iter().enumerate().take(ncols) {
                    // The header is bold.
                    let looks = if i == 0 { vec![BOLD; text.len()] } else { Vec::new() };
                    let cell = renderer.shape_styled(text, &looks, &(0..0))?.into_iter().next().unwrap_or_default();
                    widths[c] = widths[c].max(cell.width() + PAD * 2.0);
                    cells.push(cell);
                }
            }
            rows.push(Row { start: at(r.start), delimiter: r.delimiter, cells });
        }
        out.push(Table { start: at(t.start), end: at(t.end), rows, aligns: t.aligns.clone(), widths, grid: true });
    }
    Ok(out)
}

fn rect(l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: l, top: t, right: r, bottom: b }
}

/// The top and bottom of each grid row, from those of the source rows. The
/// delimiter row takes no height: its row is split at the middle between the
/// row above and the row below, so they touch there. The grid's total height
/// is unchanged, and so is every source row's place in the text.
pub fn layout(table: &Table, rows: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = rows.to_vec();
    for (k, row) in table.rows.iter().enumerate().take(rows.len()) {
        if !row.delimiter {
            continue;
        }
        let (t, b) = rows[k];
        let mid = if k + 1 < rows.len() { (t + b) / 2.0 } else { b };
        out[k] = (mid, mid);
        if k > 0 {
            out[k - 1].1 = mid;
        }
        if k + 1 < rows.len() {
            out[k + 1].0 = mid;
        }
    }
    out
}

/// Draws the grid with its left edge at `x`. `rows` holds the top and bottom of
/// each source row in the same pixels as `x`, from `Document::table_rows`.
pub fn draw(target: &ID2D1RenderTarget, renderer: &Renderer, x: f32, table: &Table, rows: &[(f32, f32)], b: &GridBrushes) {
    let rows = &layout(table, rows)[..];
    let (Some(first), Some(last)) = (rows.first(), rows.last()) else { return };
    let (top, bottom) = (first.0, last.1);
    let right = x + table.width();
    let lh = renderer.line_height();
    let mut edges = vec![x];
    for w in &table.widths {
        edges.push(edges.last().unwrap() + w);
    }
    unsafe {
        target.FillRectangle(&rect(x, top, right, bottom), b.bg);
        for (i, (row, &(t, bt))) in table.rows.iter().zip(rows).enumerate() {
            if row.delimiter {
                // A rule on the seam between the rows above and below.
                target.FillRectangle(&rect(x, t - 1.0, right, t + 1.0), b.line);                continue;
            }
            if i == 0 {
                target.FillRectangle(&rect(x, t, right, bt), b.header);
            }
            for (c, cell) in row.cells.iter().enumerate() {
                let (l, r) = (edges[c], edges[c + 1]);
                let w = cell.width();
                let cx = match table.aligns.get(c) {
                    Some(Align::Center) => l + (r - l - w) / 2.0,
                    Some(Align::Right) => r - PAD - w,
                    _ => l + PAD,
                };
                let cy = t + (bt - t - lh) / 2.0;
                renderer.draw(target, cx, cy, std::slice::from_ref(cell), &Brushes { text: b.text, dim: b.text, link: b.text });
            }
            if i > 0 {
                target.FillRectangle(&rect(x, bt - 1.0, right, bt), b.line);
            }
        }
        // Outer border and column dividers.
        for &e in &edges {
            let e = e.min(right - 1.0);
            target.FillRectangle(&rect(e, top, e + 1.0, bottom), b.line);
        }
        target.FillRectangle(&rect(x, top, right, top + 1.0), b.line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::inline;
    use windows::Win32::Graphics::Direct2D::Common::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT};
    use windows::Win32::Graphics::Direct2D::{
        D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_RENDER_TARGET_PROPERTIES,
        D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE, D2D1CreateFactory, ID2D1Factory,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory, WICBitmapCacheOnDemand,
        WICBitmapLockRead, WICRect,
    };
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};
    use windows::core::{Interface, w};

    const SRC: &str = "| a | bb |\n|---|---:|\n| 1 | 22 |";

    fn renderer() -> Renderer {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        Renderer::new(w!("Segoe UI"), 20.0).unwrap()
    }

    fn tables(r: &Renderer, text: &str) -> Vec<Table> {
        let doc = markdown::parse(text);
        build(r, &doc, &inline::byte_map(text)).unwrap()
    }

    #[test]
    fn builds_cells_widths_and_byte_ranges() {
        let r = renderer();
        let t = &tables(&r, SRC)[0];
        assert_eq!((t.start, t.end), (0, SRC.len()));
        assert_eq!(t.rows.len(), 3);
        assert!(t.rows[1].delimiter && t.rows[1].cells.is_empty());
        assert_eq!(t.rows[0].cells.len(), 2);
        assert_eq!(t.rows[2].start, SRC.find("| 1").unwrap());
        // Short cells get the minimum width. A long one is its text plus padding.
        assert_eq!(t.widths[0], MIN_COL);
        let long = &tables(&r, "| a long header cell here |\n|---|\n| x |")[0];
        assert!(long.widths[0] > MIN_COL && long.widths[0] > long.rows[2].cells[0].width());
        assert_eq!(t.aligns, [Align::Left, Align::Right]);
    }

    /// Dark pixels after drawing the grid, or `None` for a table with no rows.
    fn ink(text: &str, rows: &[(f32, f32)]) -> usize {
        unsafe {
            let r = renderer();
            let t = &tables(&r, text)[0];
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).unwrap();
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).unwrap();
            let bmp = wic.CreateBitmap(200, 120, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnDemand).unwrap();
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            let rt = d2d.CreateWicBitmapRenderTarget(&bmp, &props).unwrap();
            let white = D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
            let black = D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
            let brush = |c: &D2D1_COLOR_F| -> ID2D1Brush { rt.CreateSolidColorBrush(c, None).unwrap().cast().unwrap() };
            let (w_b, k_b) = (brush(&white), brush(&black));
            rt.BeginDraw();
            rt.Clear(Some(&white));
            draw(&rt, &r, 4.0, t, rows, &GridBrushes { text: &k_b, bg: &w_b, header: &w_b, line: &k_b });
            rt.EndDraw(None, None).unwrap();
            let rect = WICRect { X: 0, Y: 0, Width: 200, Height: 120 };
            let lock = bmp.Lock(&rect, WICBitmapLockRead.0 as u32).unwrap();
            let (mut size, mut p) = (0u32, std::ptr::null_mut());
            lock.GetDataPointer(&mut size, &mut p).unwrap();
            std::slice::from_raw_parts(p, size as usize).chunks(4).filter(|c| c[0] < 128).count()
        }
    }

    #[test]
    fn delimiter_row_takes_no_height_and_neighbours_touch() {
        let r = renderer();
        let lh = r.line_height();
        let t = &tables(&r, SRC)[0];
        let src = [(0.0, lh), (lh, 2.0 * lh), (2.0 * lh, 3.0 * lh)];
        let g = layout(t, &src);
        assert_eq!(g[1].0, g[1].1);
        assert_eq!(g[0].1, g[1].0);
        assert_eq!(g[1].1, g[2].0);
        assert_eq!((g[0].0, g[2].1), (0.0, 3.0 * lh));
        assert_eq!(g[1].0, 1.5 * lh);
        // A table with nothing under the delimiter gives its height to the header.
        let head = &tables(&r, "| a |\n|---|")[0];
        let g = layout(head, &[(0.0, lh), (lh, 2.0 * lh)]);
        assert_eq!(g, [(0.0, 2.0 * lh), (2.0 * lh, 2.0 * lh)]);
    }

    #[test]
    fn draws_borders_rules_and_cell_text() {
        let r = renderer();
        let lh = r.line_height();
        let rows = [(2.0, 2.0 + lh), (2.0 + lh, 2.0 + 2.0 * lh), (2.0 + 2.0 * lh, 2.0 + 3.0 * lh)];
        let full = ink(SRC, &rows);
        // Borders and rules alone are far less ink than the grid with its text.
        let empty = ink("| |\n|---|\n| |", &rows);
        assert!(empty > 100, "{empty}");
        assert!(full > empty + 100, "{full} vs {empty}");
        assert_eq!(ink(SRC, &[]), 0);
    }
}
