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
    /// Byte range of each cell's source text, without its padding. `cells[c]` shows `src[c]`.
    pub src: Vec<(usize, usize)>,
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
/// parse to a byte offset of `text`, the note (see `inline::byte_map`). Every table starts
/// with `grid` set.
pub fn build(renderer: &Renderer, doc: &markdown::Doc, text: &str, bytes: &[usize]) -> Result<Vec<Table>> {
    let at = |u: u32| bytes[(u as usize).min(bytes.len() - 1)];
    let mut out = Vec::with_capacity(doc.tables.len());
    for t in &doc.tables {
        let ncols = t.rows.iter().filter(|r| !r.delimiter).map(|r| r.cells.len()).max().unwrap_or(0).max(1);
        let mut widths = vec![MIN_COL; ncols];
        let mut rows = Vec::with_capacity(t.rows.len());
        for (i, r) in t.rows.iter().enumerate() {
            let mut cells = Vec::new();
            let mut src = Vec::new();
            if !r.delimiter {
                let line_end = at(r.end);
                for (c, (pos, shown)) in r.cells.iter().enumerate().take(ncols) {
                    // The header is bold.
                    let looks = if i == 0 { vec![BOLD; shown.len()] } else { Vec::new() };
                    let cell = renderer.shape_styled(shown, &looks, &(0..0))?.into_iter().next().unwrap_or_default();
                    widths[c] = widths[c].max(cell.width() + PAD * 2.0);
                    cells.push(cell);
                    let from = at(*pos).min(line_end);
                    src.push((from, from + cell_len(&text[from..line_end])));
                }
            }
            rows.push(Row { start: at(r.start), delimiter: r.delimiter, cells, src });
        }
        out.push(Table { start: at(t.start), end: at(t.end), rows, aligns: t.aligns.clone(), widths, grid: true });
    }
    Ok(out)
}

/// Length of the cell that starts `raw`: up to the next unescaped pipe or the end, without trailing blanks.
fn cell_len(raw: &str) -> usize {
    let mut end = raw.len();
    let mut skip = false;
    for (i, c) in raw.char_indices() {
        if skip {
            skip = false;
        } else if c == '\\' {
            skip = true;
        } else if c == '|' {
            end = i;
            break;
        }
    }
    raw[..end].trim_end().len()
}

/// Left edge of a cell's text, in a column that spans `l` to `r`.
fn text_left(align: Option<&Align>, l: f32, r: f32, w: f32) -> f32 {
    match align {
        Some(Align::Center) => l + (r - l - w) / 2.0,
        Some(Align::Right) => r - PAD - w,
        _ => l + PAD,
    }
}

/// The byte of `raw` that shows at byte `shown` of the cell's display text, which has no escapes
/// and no emphasis marks. A mark just before that character stays before the caret.
fn source_at(raw: &str, shown: usize) -> usize {
    let mut seen = 0;
    for (i, c) in raw.char_indices() {
        if matches!(c, '*' | '_' | '~' | '`') || (c == '\\' && raw[i + 1..].starts_with('|')) {
            continue;
        }
        if seen >= shown {
            return i;
        }
        seen += c.len_utf8();
    }
    raw.len()
}

/// The byte offset of the note under a point of a drawn grid whose left edge is at `x0`, or None
/// outside it. `rows` and the point share pixels, as in `draw`. The caret goes to the character
/// nearest the point in that cell's source text, and to its end past the text or in the padding.
/// A row with no cell in that column answers with the end of its last cell.
pub fn hit(table: &Table, text: &str, x0: f32, rows: &[(f32, f32)], x: f32, y: f32) -> Option<usize> {
    let rows = layout(table, rows);
    let (first, last) = (rows.first()?, rows.last()?);
    if x < x0 || x >= x0 + table.width() || y < first.0 || y >= last.1 {
        return None;
    }
    let k = rows.iter().position(|&(t, b)| t <= y && y < b)?;
    let row = &table.rows[k];
    let mut l = x0;
    let mut col = table.widths.len() - 1;
    for (c, w) in table.widths.iter().enumerate() {
        if x < l + w {
            col = c;
            break;
        }
        l += w;
    }
    let Some((cell, &(from, to))) = row.cells.get(col).zip(row.src.get(col)) else {
        return Some(row.src.last().map_or(row.start, |s| s.1));
    };
    let r = l + table.widths[col];
    let left = text_left(table.aligns.get(col), l, r, cell.width());
    // The nearest glyph edge, as the caret picks in running text.
    let mut edge = left;
    let mut at = cell.advances.len();
    for (i, adv) in cell.advances.iter().enumerate() {
        if x < edge + adv / 2.0 {
            at = i;
            break;
        }
        edge += adv;
    }
    let shown = cell.starts.get(at).map_or(cell.end as usize, |s| *s as usize);
    Some(from + source_at(&text[from..to], shown))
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
                let cx = text_left(table.aligns.get(c), l, r, w);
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
        build(r, &doc, text, &inline::byte_map(text)).unwrap()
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

    fn grid(r: &Renderer, text: &str) -> (Table, Vec<(f32, f32)>) {
        let lh = r.line_height();
        let t = tables(r, text).remove(0);
        let rows = (0..t.rows.len()).map(|k| (k as f32 * lh, (k + 1) as f32 * lh)).collect();
        (t, rows)
    }

    #[test]
    fn cells_remember_their_source_ranges() {
        let r = renderer();
        let t = &tables(&r, "| a | **b** |\n|---|---|\n| x\\|y | |")[0];
        let at = |row: usize, c: usize| &SRC2[t.rows[row].src[c].0..t.rows[row].src[c].1];
        const SRC2: &str = "| a | **b** |\n|---|---|\n| x\\|y | |";
        assert_eq!(at(0, 0), "a");
        assert_eq!(at(0, 1), "**b**");
        assert_eq!(at(2, 0), "x\\|y");
    }

    #[test]
    fn click_in_a_cell_lands_in_that_cells_source() {
        let r = renderer();
        let lh = r.line_height();
        let (t, rows) = grid(&r, SRC);
        let mid = |k: usize| rows[k].0 + lh / 2.0;
        // Left padding of the first cell: before its text. Far past the text: after it.
        assert_eq!(hit(&t, SRC, 0.0, &rows, 1.0, mid(0)), Some(2));
        assert_eq!(hit(&t, SRC, 0.0, &rows, t.widths[0] - 1.0, mid(0)), Some(3));
        // Second column, second row: cell "22", text right aligned.
        let x1 = t.widths[0] + t.widths[1] - 1.0;
        let end = SRC.len() - 2;
        assert_eq!(hit(&t, SRC, 0.0, &rows, x1, mid(2)), Some(end));
        let start = SRC.rfind("22").unwrap();
        assert_eq!(hit(&t, SRC, 0.0, &rows, t.widths[0] + 1.0, mid(2)), Some(start));
        // Between the two digits.
        let w = t.rows[2].cells[1].width();
        let left = t.widths[0] + t.widths[1] - PAD - w;
        assert_eq!(hit(&t, SRC, 0.0, &rows, left + w / 2.0 + 0.5, mid(2)), Some(start + 1));
    }

    #[test]
    fn click_outside_the_grid_or_on_the_seam_stays_in_the_table() {
        let r = renderer();
        let lh = r.line_height();
        let (t, rows) = grid(&r, SRC);
        assert_eq!(hit(&t, SRC, 0.0, &rows, -1.0, 5.0), None);
        assert_eq!(hit(&t, SRC, 0.0, &rows, t.width(), 5.0), None);
        assert_eq!(hit(&t, SRC, 0.0, &rows, 5.0, -1.0), None);
        assert_eq!(hit(&t, SRC, 0.0, &rows, 5.0, 3.0 * lh), None);
        // The seam is 1.5 rows down. Both sides land in a real cell row.
        let above = hit(&t, SRC, 0.0, &rows, 5.0, 1.5 * lh - 0.5).unwrap();
        let below = hit(&t, SRC, 0.0, &rows, 5.0, 1.5 * lh + 0.5).unwrap();
        assert!((0..SRC.find('\n').unwrap()).contains(&above), "{above}");
        assert!(below >= SRC.rfind('\n').unwrap(), "{below}");
    }

    #[test]
    fn hidden_marks_and_escapes_do_not_shift_the_caret() {
        let r = renderer();
        let lh = r.line_height();
        let text = "| **ab** | x\\|y |\n|---|---|\n| | |";
        let (t, rows) = grid(&r, text);
        let y = lh / 2.0;
        // Past the text of "**ab**": the end of the cell, after the closing marks.
        assert_eq!(hit(&t, text, 0.0, &rows, t.widths[0] - 1.0, y), Some(text.find(" |").unwrap()));
        // Between a and b of "ab": after the opening marks and one letter.
        let a = t.rows[0].cells[0].advances[0];
        assert_eq!(hit(&t, text, 0.0, &rows, PAD + a + 0.5, y), Some(5));
        // The cell with an escaped pipe maps to its raw text.
        let cell = text.find("x\\|y").unwrap();
        let x = t.widths[0] + t.widths[1] - 1.0;
        assert_eq!(hit(&t, text, 0.0, &rows, x, y), Some(cell + 4));
        // The "y" sits after the hidden backslash.
        let xw = t.rows[0].cells[1].advances[0];
        assert_eq!(hit(&t, text, 0.0, &rows, t.widths[0] + PAD + xw + 0.5 + t.rows[0].cells[1].advances[1] + 0.0, y), Some(cell + 3));
    }

    #[test]
    fn click_on_a_row_short_of_cells_goes_to_the_end_of_its_last_cell() {
        let r = renderer();
        let lh = r.line_height();
        let text = "| a | b |\n|---|---|\n| z |";
        let (t, rows) = grid(&r, text);
        assert_eq!(hit(&t, text, 0.0, &rows, t.widths[0] + 5.0, 2.0 * lh + 5.0), Some(text.len() - 2));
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
