//! Read-only text drawing for the new editor (F31, D-015). Text is shaped
//! with IDWriteTextAnalyzer and drawn as Direct2D glyph runs. Shaping is the
//! only step that sees the note text, and it works on a UTF-16 copy that is
//! overwritten before it is freed. `draw` takes `ShapedLine` values, which hold
//! glyph indices and metrics and no text, so the renderer never receives the
//! note string.

use std::cell::RefCell;
use std::mem::{ManuallyDrop, size_of};
use std::ops::Range;

use windows::Win32::Foundation::{E_FAIL, E_OUTOFMEMORY};
use windows::Win32::Graphics::Direct2D::{ID2D1Brush, ID2D1RenderTarget};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_METRICS, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE, DWRITE_FONT_STYLE_ITALIC, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT,
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_GLYPH_OFFSET, DWRITE_GLYPH_RUN,
    DWRITE_LINE_BREAKPOINT, DWRITE_MEASURING_MODE_NATURAL, DWRITE_READING_DIRECTION,
    DWRITE_READING_DIRECTION_LEFT_TO_RIGHT, DWRITE_SCRIPT_ANALYSIS, DWRITE_SHAPING_GLYPH_PROPERTIES,
    DWRITE_SHAPING_TEXT_PROPERTIES, DWriteCreateFactory, IDWriteFactory, IDWriteFontCollection,
    IDWriteFontFace, IDWriteNumberSubstitution, IDWriteTextAnalysisSink, IDWriteTextAnalysisSink_Impl,
    IDWriteTextAnalysisSource, IDWriteTextAnalysisSource_Impl, IDWriteTextAnalyzer,
};
use windows::core::{BOOL, Error, HRESULT, PCWSTR, Ref, Result, w};
use windows_core::{ComObject, implement};
use zeroize::Zeroizing;

/// ERROR_INSUFFICIENT_BUFFER as an HRESULT: GetGlyphs wants a larger glyph array.
const E_NOT_SUFFICIENT_BUFFER: HRESULT = HRESULT(0x8007007A_u32 as i32);

/// Bits of a per-glyph look, and of the per-byte flags `inline::looks` builds.
pub const BOLD: u8 = 1;
pub const ITALIC: u8 = 2;
pub const STRIKE: u8 = 4;
pub const CODE: u8 = 8;
pub const LINK: u8 = 16;
/// Markdown syntax. It is hidden, or shown dimmed on the caret's line (then DIM replaces it).
pub const MARKER: u8 = 32;
pub const DIM: u8 = 64;
/// Text that keeps its glyphs and offsets but is not drawn: a table's source while its grid shows.
pub const HIDE: u8 = 128;

/// The faces: regular, bold, italic, bold italic, then the code face.
const CODE_FACE: usize = 4;

fn face_index(look: u8) -> usize {
    if look & CODE != 0 {
        CODE_FACE
    } else {
        usize::from(look & BOLD != 0) | usize::from(look & ITALIC != 0) << 1
    }
}

/// The text AnalyzeScript reads. It borrows the caller's UTF-16 buffer and keeps no copy,
/// so the buffer's zeroing after the call is the only cleanup the note text needs.
#[implement(IDWriteTextAnalysisSource)]
struct ScriptSource {
    text: *const u16,
    len: u32,
}

impl IDWriteTextAnalysisSource_Impl for ScriptSource_Impl {
    fn GetTextAtPosition(&self, at: u32, text: *mut *mut u16, len: *mut u32) -> Result<()> {
        let (ptr, n) = if at < self.len { (unsafe { self.text.add(at as usize) }, self.len - at) } else { (std::ptr::null(), 0) };
        unsafe {
            *text = ptr.cast_mut();
            *len = n;
        }
        Ok(())
    }

    fn GetTextBeforePosition(&self, at: u32, text: *mut *mut u16, len: *mut u32) -> Result<()> {
        let (ptr, n) = if at > 0 && at <= self.len { (self.text, at) } else { (std::ptr::null(), 0) };
        unsafe {
            *text = ptr.cast_mut();
            *len = n;
        }
        Ok(())
    }

    fn GetParagraphReadingDirection(&self) -> DWRITE_READING_DIRECTION {
        DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
    }

    fn GetLocaleName(&self, at: u32, len: *mut u32, name: *mut *mut u16) -> Result<()> {
        unsafe {
            *len = self.len.saturating_sub(at);
            *name = w!("en-US").as_ptr().cast_mut();
        }
        Ok(())
    }

    fn GetNumberSubstitution(
        &self,
        at: u32,
        len: *mut u32,
        _substitution: windows_core::OutRef<IDWriteNumberSubstitution>,
    ) -> Result<()> {
        // The out parameter stays null: no number substitution.
        unsafe { *len = self.len.saturating_sub(at) };
        Ok(())
    }
}

/// Collects the script runs AnalyzeScript reports: positions and script ids, never text.
#[implement(IDWriteTextAnalysisSink)]
#[derive(Default)]
struct ScriptSink {
    runs: RefCell<Vec<(u32, u32, DWRITE_SCRIPT_ANALYSIS)>>,
    /// AnalyzeBidi's resolved embedding levels: position, length, level.
    levels: RefCell<Vec<(u32, u32, u8)>>,
}

impl IDWriteTextAnalysisSink_Impl for ScriptSink_Impl {
    fn SetScriptAnalysis(&self, at: u32, len: u32, analysis: *const DWRITE_SCRIPT_ANALYSIS) -> Result<()> {
        if !analysis.is_null() {
            self.runs.borrow_mut().push((at, len, unsafe { *analysis }));
        }
        Ok(())
    }

    fn SetLineBreakpoints(&self, _at: u32, _len: u32, _points: *const DWRITE_LINE_BREAKPOINT) -> Result<()> {
        Ok(())
    }

    fn SetBidiLevel(&self, at: u32, len: u32, _explicit: u8, resolved: u8) -> Result<()> {
        self.levels.borrow_mut().push((at, len, resolved));
        Ok(())
    }

    fn SetNumberSubstitution(&self, _at: u32, _len: u32, _substitution: Ref<IDWriteNumberSubstitution>) -> Result<()> {
        Ok(())
    }
}

/// True when `units` holds anything that can resolve to a level above 0 in a left-to-right
/// paragraph: an RTL letter or a bidi control. Lines without one skip AnalyzeBidi.
fn needs_bidi(units: &[u16]) -> bool {
    units.iter().any(|u| {
        matches!(u, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x200E | 0x200F | 0x202A..=0x202E | 0x2066..=0x2069)
    })
}

/// Rule L2 of the Unicode bidi algorithm on whole pieces: from the highest level down to the
/// lowest odd one, reverse every run of pieces at that level or above. Returns the piece
/// indices in drawing order. Pieces at an odd level already hold their glyphs reversed.
fn visual_order(levels: &[u8]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..levels.len()).collect();
    let high = levels.iter().copied().max().unwrap_or(0);
    let low_odd = levels.iter().copied().filter(|l| l % 2 == 1).min().unwrap_or(high + 1);
    let mut level = high;
    while level >= low_odd && level > 0 {
        let mut i = 0;
        while i < order.len() {
            if levels[order[i]] >= level {
                let mut j = i;
                while j < order.len() && levels[order[j]] >= level {
                    j += 1;
                }
                order[i..j].reverse();
                i = j;
            } else {
                i += 1;
            }
        }
        level -= 1;
    }
    order
}

/// One line of a note after shaping. Glyph data only, no text.
#[derive(Default)]
pub struct ShapedLine {
    /// Per glyph: the BOLD, ITALIC, STRIKE, CODE, LINK and DIM bits it draws with.
    pub look: Vec<u8>,
    pub glyphs: Vec<u16>,
    pub advances: Vec<f32>,
    pub offsets: Vec<DWRITE_GLYPH_OFFSET>,
    /// True where the glyph is a blank, so a wrap may break after it.
    pub blank: Vec<bool>,
    /// True when the line continues on the next row because of a wrap.
    pub wrapped: bool,
    /// Byte offset in the note of the text each glyph starts at. Offsets, not text.
    pub starts: Vec<u32>,
    /// Per glyph: the UTF-16 code unit offset in the note of the text it starts at.
    /// Same length as `starts`; an astral character counts 2 here and 4 bytes there.
    pub units: Vec<u32>,
    /// Per glyph: true when it belongs to a right-to-left piece, so the caret sits at its right
    /// edge before it. Empty on a row with none, which keeps `starts` in ascending order.
    pub rtl: Vec<bool>,
    /// Byte offset one past the row's last character, or the line's start when the row is empty.
    pub end: u32,
    /// The row's height in pixels. 0 means the body line height.
    pub height: f32,
    /// The font size of the row's text as a multiple of the body size. 0 means 1.
    pub scale: f32,
}

/// How much larger than the body text a heading of `level` draws. Levels 5 and 6 stay body size, bold.
pub fn heading_scale(level: u8) -> f32 {
    match level {
        1 => 1.6,
        2 => 1.4,
        3 => 1.25,
        4 => 1.1,
        _ => 1.0,
    }
}

impl ShapedLine {
    /// The row's height, `body` where it has none of its own.
    pub fn height_or(&self, body: f32) -> f32 {
        if self.height > 0.0 { self.height } else { body }
    }

    pub fn scale_or_one(&self) -> f32 {
        if self.scale > 0.0 { self.scale } else { 1.0 }
    }

    pub fn width(&self) -> f32 {
        self.advances.iter().sum()
    }

    fn slice(&self, a: usize, b: usize) -> ShapedLine {
        ShapedLine {
            look: self.look[a..b].to_vec(),
            glyphs: self.glyphs[a..b].to_vec(),
            advances: self.advances[a..b].to_vec(),
            offsets: self.offsets[a..b].to_vec(),
            blank: self.blank[a..b].to_vec(),
            wrapped: false,
            starts: self.starts[a..b].to_vec(),
            units: self.units[a..b].to_vec(),
            rtl: if self.rtl.iter().any(|r| *r) { self.rtl[a..b].to_vec() } else { Vec::new() },
            end: if b < self.starts.len() { self.starts[b] } else { self.end },
            height: self.height,
            scale: self.scale,
        }
    }

    /// Moves the glyph ranges in `pieces` (start, end, bidi level), which tile the line in
    /// logical order, into drawing order.
    fn reorder(&mut self, pieces: &[(usize, usize, u8)]) {
        let order = visual_order(&pieces.iter().map(|p| p.2).collect::<Vec<_>>());
        if order.iter().enumerate().all(|(i, o)| i == *o) {
            return;
        }
        let old = std::mem::take(self);
        fn pick<T: Clone>(v: &[T], pieces: &[(usize, usize, u8)], order: &[usize]) -> Vec<T> {
            order.iter().flat_map(|o| v[pieces[*o].0..pieces[*o].1].iter().cloned()).collect()
        }
        *self = ShapedLine {
            look: pick(&old.look, pieces, &order),
            glyphs: pick(&old.glyphs, pieces, &order),
            advances: pick(&old.advances, pieces, &order),
            offsets: pick(&old.offsets, pieces, &order),
            blank: pick(&old.blank, pieces, &order),
            starts: pick(&old.starts, pieces, &order),
            units: pick(&old.units, pieces, &order),
            rtl: pick(&old.rtl, pieces, &order),
            ..old
        };
    }

    /// The byte offset where the row's text begins.
    pub fn first(&self) -> u32 {
        if self.rtl.is_empty() {
            return self.starts.first().copied().unwrap_or(self.end);
        }
        self.starts.iter().copied().min().unwrap_or(self.end)
    }

    /// Splits the line into rows no wider than `width`. A row breaks after the
    /// last blank that fits, or inside a word when the word is wider than the
    /// row. Every row holds at least one glyph, so the loop always ends.
    pub fn wrap(&self, width: f32) -> Vec<ShapedLine> {
        if self.glyphs.is_empty() || self.width() <= width {
            return vec![self.slice(0, self.glyphs.len())];
        }
        let mut rows = Vec::new();
        let mut start = 0;
        while start < self.glyphs.len() {
            let mut used = 0.0;
            let mut end = start;
            let mut last_blank = None;
            while end < self.glyphs.len() && (end == start || used + self.advances[end] <= width) {
                used += self.advances[end];
                if self.blank[end] {
                    last_blank = Some(end + 1);
                }
                end += 1;
            }
            // Break after the last blank unless the row ran to the end of the line.
            if end < self.glyphs.len() && !self.blank[end - 1] {
                if let Some(b) = last_blank {
                    end = b;
                }
            }
            rows.push(self.slice(start, end));
            start = end;
        }
        let last = rows.len() - 1;
        for row in &mut rows[..last] {
            row.wrapped = true;
        }
        rows
    }
}

/// The three colors a row draws with: body text, dimmed syntax, and links.
pub struct Brushes<'a> {
    pub text: &'a ID2D1Brush,
    pub dim: &'a ID2D1Brush,
    pub link: &'a ID2D1Brush,
}

pub struct Renderer {
    analyzer: IDWriteTextAnalyzer,
    faces: [IDWriteFontFace; 5],
    em: f32,
    ascent: f32,
    line_height: f32,
}

impl Renderer {
    /// Opens `family` (for example "Segoe UI") at `em` device-independent pixels.
    pub fn new(family: PCWSTR, em: f32) -> Result<Self> {
        unsafe {
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let mut coll: Option<IDWriteFontCollection> = None;
            dwrite.GetSystemFontCollection(&mut coll, false)?;
            let coll = coll.ok_or_else(|| Error::from(E_OUTOFMEMORY))?;
            let mut index = 0u32;
            let mut exists = BOOL(0);
            coll.FindFamilyName(family, &mut index, &mut exists)?;
            if !exists.as_bool() {
                return Err(Error::from(E_FAIL));
            }
            let open = |index: u32, weight: DWRITE_FONT_WEIGHT, style: DWRITE_FONT_STYLE| -> Result<IDWriteFontFace> {
                coll.GetFontFamily(index)?
                    .GetFirstMatchingFont(weight, DWRITE_FONT_STRETCH_NORMAL, style)?
                    .CreateFontFace()
            };
            let face = open(index, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL)?;
            let bold = open(index, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STYLE_NORMAL)?;
            let italic = open(index, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_ITALIC)?;
            let bold_italic = open(index, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STYLE_ITALIC)?;
            // Inline code uses Consolas, or the body face where it is missing.
            let mut code_at = 0u32;
            let mut has_code = BOOL(0);
            coll.FindFamilyName(w!("Consolas"), &mut code_at, &mut has_code)?;
            let code = if has_code.as_bool() {
                open(code_at, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL)?
            } else {
                face.clone()
            };
            let analyzer = dwrite.CreateTextAnalyzer()?;
            let mut m = DWRITE_FONT_METRICS::default();
            face.GetMetrics(&mut m);
            let scale = em / f32::from(m.designUnitsPerEm);
            let ascent = f32::from(m.ascent) * scale;
            let line_height = (f32::from(m.ascent) + f32::from(m.descent) + f32::from(m.lineGap)) * scale;
            Ok(Renderer { analyzer, faces: [face, bold, italic, bold_italic, code], em, ascent, line_height })
        }
    }

    pub fn em(&self) -> f32 {
        self.em
    }

    pub fn line_height(&self) -> f32 {
        self.line_height
    }

    /// Splits `text` at line feeds and shapes each line. The UTF-16 copy the
    /// analyzer reads is zeroed before it is freed.
    pub fn shape(&self, text: &str) -> Result<Vec<ShapedLine>> {
        self.shape_styled(text, &[], &(0..0))
    }

    /// Like `shape`, with one flag byte per byte of `text` (see `inline::looks`).
    /// Syntax flagged MARKER is dropped from the glyphs, except on a line that
    /// starts inside `reveal`, where it stays and draws dimmed. Glyph offsets
    /// still count bytes of `text`, so the caret maps as before.
    pub fn shape_styled(&self, text: &str, looks: &[u8], reveal: &Range<usize>) -> Result<Vec<ShapedLine>> {
        self.shape_headed(text, looks, reveal, &[])
    }

    /// `shape_styled` where a line that starts inside a `heads` range (bytes of `text` and a
    /// level, see `inline::heads`) draws at the heading's size and takes a taller row.
    pub fn shape_headed(
        &self,
        text: &str,
        looks: &[u8],
        reveal: &Range<usize>,
        heads: &[(usize, usize, u8)],
    ) -> Result<Vec<ShapedLine>> {
        let mut base = 0;
        let mut base16 = 0;
        text.split('\n')
            .map(|l| {
                let level = heads.iter().find(|h| h.0 <= base && base < h.1).map_or(0, |h| h.2);
                let line = self.shape_line(l.strip_suffix('\r').unwrap_or(l), base, base16, looks, reveal, heading_scale(level));
                base += l.len() + 1;
                base16 += l.encode_utf16().count() as u32 + 1;
                line
            })
            .collect()
    }

    /// Like `shape`, then wraps every line to `width`. Rewrapping on a resize
    /// means calling `ShapedLine::wrap` again with the new width.
    pub fn shape_wrapped(&self, text: &str, width: f32) -> Result<Vec<ShapedLine>> {
        Ok(self.shape(text)?.iter().flat_map(|l| l.wrap(width)).collect())
    }

    /// `shape_styled`, then wraps every line to `width`.
    pub fn shape_wrapped_styled(
        &self,
        text: &str,
        looks: &[u8],
        reveal: &Range<usize>,
        heads: &[(usize, usize, u8)],
        width: f32,
    ) -> Result<Vec<ShapedLine>> {
        Ok(self.shape_headed(text, looks, reveal, heads)?.iter().flat_map(|l| l.wrap(width)).collect())
    }

    /// Shapes one line as a run per stretch of equal look, skipping hidden syntax.
    fn shape_line(
        &self,
        line: &str,
        base: usize,
        base16: u32,
        looks: &[u8],
        reveal: &Range<usize>,
        scale: f32,
    ) -> Result<ShapedLine> {
        let shown = reveal.contains(&base);
        let mut out = ShapedLine { end: (base + line.len()) as u32, ..ShapedLine::default() };
        if scale != 1.0 {
            out.scale = scale;
            out.height = self.line_height * scale;
        }
        // The current run's start in the line and its look, None while syntax is hidden.
        let mut run: Option<(usize, Option<u8>)> = None;
        let levels = self.bidi_levels(line)?;
        let mut pieces = Vec::new();
        for at in line.char_indices().map(|(at, _)| at).chain(std::iter::once(line.len())) {
            let want = if at == line.len() {
                None
            } else {
                let raw = looks.get(base + at).copied().unwrap_or(0);
                if raw & MARKER == 0 {
                    Some(raw)
                } else {
                    shown.then_some((raw & !MARKER) | DIM)
                }
            };
            let end = at == line.len();
            let same = matches!(run, Some((_, l)) if l == want) && !end;
            if !same {
                if let Some((from, Some(look))) = run {
                    let from16 = base16 + line[..from].encode_utf16().count() as u32;
                    let lead = (from16 - base16) as usize;
                    self.shape_run(&line[from..at], base + from, from16, look, scale, &levels, lead, &mut pieces, &mut out)?;
                }
                run = Some((at, want));
            }
        }
        if pieces.iter().any(|p| p.2 > 0) {
            out.reorder(&pieces);
        }
        Ok(out)
    }

    /// The resolved bidi level of every UTF-16 unit of `line`, for a left-to-right paragraph.
    /// Empty when the line holds nothing that can leave level 0. The sink keeps levels only.
    fn bidi_levels(&self, line: &str) -> Result<Vec<u8>> {
        let utf16: Zeroizing<Vec<u16>> = Zeroizing::new(line.encode_utf16().collect());
        if !needs_bidi(&utf16) {
            return Ok(Vec::new());
        }
        let len = utf16.len();
        let source = ComObject::new(ScriptSource { text: utf16.as_ptr(), len: len as u32 });
        let sink = ComObject::new(ScriptSink::default());
        let source_if: IDWriteTextAnalysisSource = source.to_interface();
        let sink_if: IDWriteTextAnalysisSink = sink.to_interface();
        unsafe { self.analyzer.AnalyzeBidi(&source_if, 0, len as u32, &sink_if)? };
        let mut levels = vec![0u8; len];
        for (at, n, level) in sink.levels.borrow().iter() {
            let to = (*at as usize + *n as usize).min(len);
            if (*at as usize) < to {
                levels[*at as usize..to].fill(*level);
            }
        }
        Ok(levels)
    }

    /// Shapes `line`, which starts `base` bytes into the note and `lead` UTF-16 units into its
    /// line, and appends its glyphs to `out`. `levels` are the line's bidi levels (empty for
    /// all 0). Each shaped piece adds its glyph range and level to `pieces`.
    #[allow(clippy::too_many_arguments)]
    fn shape_run(
        &self,
        line: &str,
        base: usize,
        base16: u32,
        look: u8,
        scale: f32,
        levels: &[u8],
        lead: usize,
        pieces: &mut Vec<(usize, usize, u8)>,
        out: &mut ShapedLine,
    ) -> Result<()> {
        let em = self.em * scale;
        let face = &self.faces[face_index(look)];
        let utf16: Zeroizing<Vec<u16>> = Zeroizing::new(line.encode_utf16().collect());
        let len = utf16.len();
        if len == 0 {
            return Ok(());
        }
        // Byte offset of every UTF-16 unit.
        let mut unit_byte = Vec::with_capacity(len);
        for (at, c) in line.char_indices() {
            for _ in 0..c.len_utf16() {
                unit_byte.push((base + at) as u32);
            }
        }
        // One analysis per script run (D-405). The source borrows `utf16`; the sink keeps ids only.
        let source = ComObject::new(ScriptSource { text: utf16.as_ptr(), len: len as u32 });
        let sink = ComObject::new(ScriptSink::default());
        let source_if: IDWriteTextAnalysisSource = source.to_interface();
        let sink_if: IDWriteTextAnalysisSink = sink.to_interface();
        unsafe { self.analyzer.AnalyzeScript(&source_if, 0, len as u32, &sink_if)? };
        let mut found = std::mem::take(&mut *sink.runs.borrow_mut());
        found.sort_by_key(|r| r.0);
        // Walk the runs in order. Anything a run does not cover shapes with the default analysis.
        let mut at = 0usize;
        let mut scripts: Vec<(usize, usize, DWRITE_SCRIPT_ANALYSIS)> = Vec::new();
        for (from, n, analysis) in found {
            let (from, to) = (from as usize, (from as usize + n as usize).min(len));
            if from > at {
                scripts.push((at, from, DWRITE_SCRIPT_ANALYSIS::default()));
            }
            if to > from.max(at) {
                scripts.push((from.max(at), to, analysis));
                at = to;
            }
        }
        if at < len {
            scripts.push((at, len, DWRITE_SCRIPT_ANALYSIS::default()));
        }
        // Split each script run where the bidi level changes, so a piece has one direction.
        let level_at = |i: usize| levels.get(lead + i).copied().unwrap_or(0);
        for (a, b, analysis) in scripts {
            let mut from = a;
            while from < b {
                let level = level_at(from);
                let mut to = from + 1;
                while to < b && level_at(to) == level {
                    to += 1;
                }
                let first = out.glyphs.len();
                self.shape_piece(&utf16[from..to], &unit_byte[from..to], base16 + from as u32, &analysis, face, em, look, level % 2 == 1, out)?;
                pieces.push((first, out.glyphs.len(), level));
                from = to;
            }
        }
        Ok(())
    }

    /// Shapes one script run of `utf16`, whose units sit at the note byte offsets `unit_byte`
    /// and start `base16` UTF-16 units into the note, and appends its glyphs to `out`.
    #[allow(clippy::too_many_arguments)]
    fn shape_piece(
        &self,
        utf16: &[u16],
        unit_byte: &[u32],
        base16: u32,
        analysis: &DWRITE_SCRIPT_ANALYSIS,
        face: &IDWriteFontFace,
        em: f32,
        look: u8,
        rtl: bool,
        out: &mut ShapedLine,
    ) -> Result<()> {
        let len = utf16.len();
        let analysis: *const DWRITE_SCRIPT_ANALYSIS = analysis;
        let analysis = unsafe { &*analysis };
        let mut cluster = vec![0u16; len];
        let mut tprops = vec![DWRITE_SHAPING_TEXT_PROPERTIES::default(); len];
        let mut max = len * 3 / 2 + 16;
        loop {
            let mut glyphs = vec![0u16; max];
            let mut gprops = vec![DWRITE_SHAPING_GLYPH_PROPERTIES::default(); max];
            let mut count = 0u32;
            let r = unsafe {
                self.analyzer.GetGlyphs(
                    PCWSTR(utf16.as_ptr()),
                    len as u32,
                    face,
                    false,
                    rtl,
                    analysis,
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
                )
            };
            match r {
                Err(e) if e.code() == E_NOT_SUFFICIENT_BUFFER => {
                    max *= 2;
                    continue;
                }
                other => other?,
            }
            let n = count as usize;
            glyphs.truncate(n);
            gprops.truncate(n);
            let mut advances = vec![0f32; n];
            let mut offsets = vec![DWRITE_GLYPH_OFFSET::default(); n];
            unsafe {
                self.analyzer.GetGlyphPlacements(
                    PCWSTR(utf16.as_ptr()),
                    cluster.as_ptr(),
                    tprops.as_mut_ptr(),
                    len as u32,
                    glyphs.as_ptr(),
                    gprops.as_ptr(),
                    count,
                    face,
                    em,
                    false,
                    rtl,
                    analysis,
                    w!("en-US"),
                    None,
                    None,
                    0,
                    advances.as_mut_ptr(),
                    offsets.as_mut_ptr(),
                )?;
            }
            // The cluster map gives the first glyph of each UTF-16 unit. A glyph is
            // a blank when a space or tab unit starts it.
            let mut blank = vec![false; n];
            for (i, u) in utf16.iter().enumerate() {
                if *u == 0x20 || *u == 0x09 {
                    if let Some(b) = blank.get_mut(usize::from(cluster[i])) {
                        *b = true;
                    }
                }
            }
            // Byte offset of every glyph's first unit.
            let first = |of: &[u32], from: u32| {
                let mut out = vec![u32::MAX; n];
                for (i, v) in of.iter().enumerate() {
                    let g = usize::from(cluster[i]).min(n - 1);
                    if out[g] == u32::MAX {
                        out[g] = *v;
                    }
                }
                let mut prev = from;
                for s in &mut out {
                    if *s == u32::MAX {
                        *s = prev;
                    }
                    prev = *s;
                }
                out
            };
            let starts = first(unit_byte, unit_byte[0]);
            let unit_ids: Vec<u32> = (0..len as u32).map(|i| base16 + i).collect();
            let units = first(&unit_ids, base16);
            // DirectWrite returns glyphs in logical order. A right-to-left run draws left to
            // right here, so put it in visual order: the last letter first.
            let (mut glyphs, mut advances, mut offsets, mut blank, mut starts, mut units) =
                (glyphs, advances, offsets, blank, starts, units);
            if rtl {
                glyphs.reverse();
                advances.reverse();
                offsets.reverse();
                blank.reverse();
                starts.reverse();
                units.reverse();
            }
            out.look.extend(std::iter::repeat_n(look & !MARKER, n));
            out.glyphs.extend(glyphs);
            out.advances.extend(advances);
            out.offsets.extend(offsets);
            out.blank.extend(blank);
            out.starts.extend(starts);
            out.units.extend(units);
            if rtl || !out.rtl.is_empty() {
                out.rtl.resize(out.glyphs.len() - n, false);
                out.rtl.extend(std::iter::repeat_n(rtl, n));
            }
            return Ok(());
        }
    }

    /// The top of each row and the bottom of the last, so `n` rows give `n + 1` values.
    pub fn row_tops(&self, rows: &[ShapedLine]) -> Vec<f32> {
        let mut tops = Vec::with_capacity(rows.len() + 1);
        let mut at = 0.0;
        tops.push(at);
        for row in rows {
            at += row.height_or(self.line_height);
            tops.push(at);
        }
        tops
    }

    /// Draws the lines top to bottom with the top-left corner at (`x`, `y`).
    /// The only note-derived input is glyph data. Each stretch of glyphs with
    /// one look draws with its face and color. Struck text gets a line through
    /// it and links an underline.
    pub fn draw(&self, target: &ID2D1RenderTarget, x: f32, y: f32, lines: &[ShapedLine], brushes: &Brushes) {
        let mut top = y;
        for line in lines {
            let scale = line.scale_or_one();
            let baseline = top + self.ascent * scale;
            top += line.height_or(self.line_height);
            let mut px = x;
            let mut a = 0;
            while a < line.glyphs.len() {
                let key = line.look[a];
                let mut b = a + 1;
                while b < line.glyphs.len() && line.look[b] == key {
                    b += 1;
                }
                let run = DWRITE_GLYPH_RUN {
                    fontFace: ManuallyDrop::new(Some(self.faces[face_index(key)].clone())),
                    fontEmSize: self.em * scale,
                    glyphCount: (b - a) as u32,
                    glyphIndices: line.glyphs[a..b].as_ptr(),
                    glyphAdvances: line.advances[a..b].as_ptr(),
                    glyphOffsets: line.offsets[a..b].as_ptr(),
                    isSideways: BOOL(0),
                    bidiLevel: 0,
                };
                let brush = if key & DIM != 0 {
                    brushes.dim
                } else if key & LINK != 0 {
                    brushes.link
                } else {
                    brushes.text
                };
                let w: f32 = line.advances[a..b].iter().sum();
                if key & HIDE != 0 {
                    px += w;
                    a = b;
                    continue;
                }
                unsafe {
                    target.DrawGlyphRun(vector2(px, baseline), &run, brush, DWRITE_MEASURING_MODE_NATURAL);
                    for (on, at) in [(key & STRIKE != 0, baseline - self.ascent * scale * 0.3), (key & LINK != 0, baseline + 2.0)] {
                        if on {
                            target.DrawLine(vector2(px, at), vector2(px + w, at), brush, 1.0, None);
                        }
                    }
                }
                drop(ManuallyDrop::into_inner(run.fontFace));
                px += w;
                a = b;
            }
        }
    }
}

/// DrawGlyphRun takes a `windows_numerics::Vector2`, which the `windows` crate
/// does not re-export and which would be a new dependency. It is two f32 in a row.
fn vector2<T>(x: f32, y: f32) -> T {
    assert_eq!(size_of::<T>(), size_of::<[f32; 2]>());
    unsafe { std::mem::transmute_copy(&[x, y]) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Direct2D::Common::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT};
    use windows::Win32::Graphics::Direct2D::{
        D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_RENDER_TARGET_PROPERTIES,
        D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE, D2D1CreateFactory, ID2D1Factory,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::core::Interface;
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory, WICBitmapCacheOnDemand,
        WICBitmapLockRead, WICRect,
    };
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx};

    const W: u32 = 300;
    const H: u32 = 80;

    /// Shapes `text`, draws it black on white into a WIC bitmap, returns the
    /// count of dark pixels.
    fn ink(text: &str) -> usize {
        ink_styled(text, &[], &(0..0))
    }

    fn ink_styled(text: &str, looks: &[u8], reveal: &Range<usize>) -> usize {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let r = Renderer::new(w!("Segoe UI"), 20.0).unwrap();
            let lines = r.shape_styled(text, looks, reveal).unwrap();
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).unwrap();
            let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).unwrap();
            let bmp = wic.CreateBitmap(W, H, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnDemand).unwrap();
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
            let brush: ID2D1Brush = rt.CreateSolidColorBrush(&black, None).unwrap().cast().unwrap();
            rt.BeginDraw();
            rt.Clear(Some(&white));
            r.draw(&rt, 4.0, 4.0, &lines, &Brushes { text: &brush, dim: &brush, link: &brush });
            rt.EndDraw(None, None).unwrap();
            let rect = WICRect { X: 0, Y: 0, Width: W as i32, Height: H as i32 };
            let lock = bmp.Lock(&rect, WICBitmapLockRead.0 as u32).unwrap();
            let mut size = 0u32;
            let mut p: *mut u8 = std::ptr::null_mut();
            lock.GetDataPointer(&mut size, &mut p).unwrap();
            std::slice::from_raw_parts(p, size as usize).chunks(4).filter(|c| c[0] < 128).count()
        }
    }

    #[test]
    fn shapes_one_glyph_per_latin_letter() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let r = Renderer::new(w!("Segoe UI"), 20.0).unwrap();
        let lines = r.shape("Hello\n\nworld\r\n").unwrap();
        let counts: Vec<usize> = lines.iter().map(|l| l.glyphs.len()).collect();
        assert_eq!(counts, [5, 0, 5, 0]);
        assert!(lines[0].advances.iter().all(|a| *a > 0.0));
        assert!(r.line_height() > 20.0);
    }

    #[test]
    fn units_map_each_glyph_to_its_utf16_offset() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let r = Renderer::new(w!("Segoe UI"), 20.0).unwrap();
        let text = "caf\u{e9} \u{1F600} ok\r\nna\u{ef}ve \u{1F600}\u{1F600} end";
        // Expected UTF-16 offset of the character that starts at each byte offset.
        let expect = |byte: u32| text[..byte as usize].encode_utf16().count() as u32;
        let full = r.shape(text).unwrap();
        let wide = full.iter().map(ShapedLine::width).fold(0.0, f32::max);
        for rows in [full, r.shape_wrapped(text, wide * 0.4).unwrap()] {
            let mut astral_seen = false;
            for row in &rows {
                assert_eq!(row.units.len(), row.starts.len());
                for (s, u) in row.starts.iter().zip(&row.units) {
                    assert_eq!(*u, expect(*s));
                    astral_seen |= u != s;
                }
            }
            assert!(astral_seen);
        }
        // The second line starts after the first line and its CR LF: 12 units, 15 bytes.
        let second = &r.shape(text).unwrap()[1];
        assert_eq!((second.units[0], second.starts[0]), (12, 15));
    }

    #[test]
    fn wraps_at_the_width_and_rewraps_on_resize() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let r = Renderer::new(w!("Segoe UI"), 20.0).unwrap();
        let text = "alpha beta gamma delta epsilon zeta";
        let full = r.shape(text).unwrap();
        let total: f32 = full[0].advances.iter().sum();
        // Wide enough: one row. Narrower: more rows, none wider than the width.
        assert_eq!(r.shape_wrapped(text, total + 1.0).unwrap().len(), 1);
        let mut prev = 1;
        for w in [total * 0.6, total * 0.4, total * 0.25] {
            let rows = r.shape_wrapped(text, w).unwrap();
            assert!(rows.len() > prev, "{w}: {}", rows.len());
            prev = rows.len();
            for row in &rows {
                assert!(row.advances.iter().sum::<f32>() <= w || row.glyphs.len() == 1);
            }
            let glyphs: usize = rows.iter().map(|l| l.glyphs.len()).sum();
            assert_eq!(glyphs, full[0].glyphs.len());
        }
        // Breaks fall after blanks while a word still fits.
        let rows = r.shape_wrapped(text, total * 0.6).unwrap();
        assert!(rows.iter().take(rows.len() - 1).all(|l| *l.blank.last().unwrap()));
        // A word wider than the row breaks inside the word.
        let long = r.shape_wrapped("abcdefghijklmnopqrstuvwxyz", 50.0).unwrap();
        assert!(long.len() > 1);
        // Blank lines stay one row.
        assert_eq!(r.shape_wrapped("a

b", 100.0).unwrap().len(), 3);
    }

    #[test]
    fn styled_runs_pick_faces_hide_marks_and_draw_lines() {
        let text = "ab";
        let plain = ink(text);
        assert!(ink_styled(text, &[BOLD, BOLD], &(0..0)) > plain, "bold has more ink");
        assert!(ink_styled(text, &[STRIKE, STRIKE], &(0..0)) > plain, "strike adds a line");
        assert!(ink_styled(text, &[LINK, LINK], &(0..0)) > plain, "a link is underlined");
        assert_ne!(ink_styled(text, &[CODE, CODE], &(0..0)), plain);
        // A hidden mark leaves no glyph and no ink, and shows dimmed inside `reveal`.
        let marks = [MARKER, 0];
        assert_eq!(ink_styled(text, &marks, &(5..6)), ink("b"));
        assert_eq!(ink_styled(text, &marks, &(0..1)), plain);
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let r = Renderer::new(w!("Segoe UI"), 20.0).unwrap();
        let shown = r.shape_styled(text, &marks, &(0..1)).unwrap();
        assert_eq!(shown[0].look, [DIM, 0]);
        let hidden = r.shape_styled(text, &marks, &(5..6)).unwrap();
        assert_eq!((hidden[0].glyphs.len(), hidden[0].starts[0]), (1, 1));
    }

    #[test]
    fn a_heading_line_shapes_wider_and_taller_than_body_text() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let r = Renderer::new(w!("Segoe UI"), 20.0).unwrap();
        let text = "ab\nab";
        let lines = r.shape_headed(text, &[], &(0..0), &[(0, 2, 1)]).unwrap();
        assert_eq!(lines[0].height, r.line_height() * heading_scale(1));
        assert!(lines[0].width() > lines[1].width() * 1.4, "the heading's glyphs are larger");
        assert_eq!(lines[1].height, 0.0, "a body line keeps no height of its own");
        // A heading wraps into rows that keep its size.
        let rows = lines[0].wrap(lines[0].width() / 2.0);
        assert!(rows.len() > 1 && rows.iter().all(|r| r.scale == heading_scale(1)));
    }

    #[test]
    fn visual_order_reverses_runs_by_level() {
        assert_eq!(visual_order(&[0, 1, 0]), [0, 1, 2]);
        assert_eq!(visual_order(&[1, 2, 1]), [2, 1, 0]);
        assert_eq!(visual_order(&[0, 1, 2, 1, 0]), [0, 3, 2, 1, 4]);
        assert_eq!(visual_order(&[1, 1, 0, 1]), [1, 0, 2, 3]);
        assert_eq!(visual_order(&[0, 0]), [0, 1]);
    }

    #[test]
    fn mixed_direction_lines_draw_their_runs_in_visual_order() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let r = Renderer::new(w!("Segoe UI"), 20.0).unwrap();
        let one = |t: &str| r.shape(t).unwrap().remove(0);
        // English, Hebrew, English: the Hebrew word reads right to left between the Latin words.
        // Byte offsets: a0 b1 space2, four 2-byte letters at 3, 5, 7, 9, space 11, c12 d13.
        let l = one("ab \u{5E9}\u{5DC}\u{5D5}\u{5DD} cd");
        assert_eq!(l.starts, [0, 1, 2, 9, 7, 5, 3, 11, 12, 13]);
        // Hebrew, a number, Hebrew: the number stays left to right and the last Hebrew word draws first.
        let h = one("\u{5E9}\u{5DC} 12 \u{5E2}\u{5D5}");
        assert_eq!(h.starts, [10, 8, 7, 5, 6, 4, 2, 0]);
        // A pure left-to-right line keeps logical order.
        let la = one("abc def");
        assert_eq!(la.starts, [0, 1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn mixed_scripts_shape_per_script_run() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let r = Renderer::new(w!("Segoe UI"), 20.0).unwrap();
        let one = |t: &str| r.shape(t).unwrap().remove(0);
        // Hebrew shapes right to left: glyphs come in visual order, so offsets fall.
        let he = one("\u{5E9}\u{5DC}\u{5D5}\u{5DD}");
        assert_eq!(he.glyphs.len(), 4);
        assert!(he.starts.windows(2).all(|p| p[0] > p[1]), "{:?}", he.starts);
        // Latin keeps its logical order.
        let la = one("abc");
        assert!(la.starts.windows(2).all(|p| p[0] < p[1]));
        // Arabic letters take joined forms only under the Arabic script analysis.
        let iso = one("\u{628}").glyphs[0];
        let joined = one("\u{628}\u{628}").glyphs;
        assert!(joined[0] != iso && joined[1] != iso, "{joined:?} {iso}");
        // A mixed line keeps every character and the leading Latin run stays in order.
        let mixed = one("ab \u{5E9}\u{5DC}\u{5D5}\u{5DD} cd");
        assert_eq!(mixed.glyphs.len(), 10);
        assert_eq!(&mixed.starts[..3], &[0, 1, 2]);
        assert_eq!(mixed.look.len(), mixed.glyphs.len());
        assert_eq!(mixed.advances.len(), mixed.glyphs.len());
        assert!(mixed.advances.iter().all(|a| *a > 0.0));
        // Latin-only text still gives one glyph per letter.
        assert_eq!(one("hello world").glyphs.len(), 11);
    }

    #[test]
    fn hidden_text_keeps_its_glyphs_but_draws_nothing() {
        assert_eq!(ink_styled("ab", &[HIDE, HIDE], &(0..0)), 0);
        let one = ink_styled("ab", &[HIDE, 0], &(0..0));
        assert!(one > 0 && one < ink("ab"));
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let r = Renderer::new(w!("Segoe UI"), 20.0).unwrap();
        let lines = r.shape_styled("ab", &[HIDE, HIDE], &(0..0)).unwrap();
        assert_eq!((lines[0].glyphs.len(), lines[0].look.clone()), (2, vec![HIDE, HIDE]));
    }

    #[test]
    fn draws_glyph_runs_and_blank_text_draws_nothing() {
        assert!(ink("Hello world") > 50);
        assert_eq!(ink(""), 0);
        assert!(ink("one\ntwo") > ink("one"));
    }
}
