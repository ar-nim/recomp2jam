//! Modern cross-platform TTF text rasterizer for the shell ink.
//!
//! Owner decision (repo memory + `docs/gdi-text.md`): the exe pins
//! placement, cell size, and ink color; glyph rasterization is
//! presentation, so a modern rasterizer replaces GDI parity. The
//! embedded OFL Noto Sans KR subset (`assets/`, Latin + Hangul) is
//! the one face every cell draws with, covering CP949-sourced Korean
//! (chat, captions, map names — strings are UTF-8 our-side, claim D4
//! in `docs/claims.md`). A parsed-font miss falls back to the legacy
//! bitmap faces in the crate root, so text never blanks.
//!
//! Scale mapping: each [`Cell`] pins one GDI character cell from the
//! exe's font tables (6x12 boxes, 8x16 result, 27x65 loading). The
//! rasterizer spans the cell height across the bitmap-font cell
//! extent — cap height at the cell top, descender depth at the
//! bottom — so glyphs fill their cell like the exe's Gulimche
//! bitmap faces did, and left/top anchoring matches
//! `TextOutA`/`DrawTextA` origins. Coverage snaps to 1-bit ink: the
//! exe's Gulimche/Arial cells are GDI bitmap faces drawn opaque, so
//! glyph pixels carry the pure ink color over any backdrop.

use std::cell::RefCell;
use std::ptr;
use std::sync::OnceLock;

use ab_glyph::{Font as FontTrait, FontArc, FontVec, GlyphId, PxScale, PxScaleFont, ScaleFont};
use freetype::freetype::{
    FT_Done_Face, FT_Done_FreeType, FT_F26Dot6, FT_Face, FT_Fixed, FT_Get_Char_Index, FT_GlyphSlot,
    FT_Init_FreeType, FT_Int32, FT_Library, FT_Load_Glyph, FT_Long, FT_Matrix, FT_New_Memory_Face,
    FT_Pixel_Mode_, FT_Render_Glyph, FT_Render_Mode_, FT_Set_Char_Size, FT_Set_Transform, FT_UInt,
    FT_ULong, FT_Vector, FT_LOAD_DEFAULT,
};

use crate::{blend_channel, blend_xrgb, pack_xrgb, unpack_xrgb, Frame};

/// Bytes of the embedded OFL Noto Sans KR subset (see
/// `assets/README.md` for provenance and the subsetting recipe).
pub const EMBEDDED_FONT_TTF: &[u8] = include_bytes!("../assets/NotoSansKR-Regular-subset.ttf");

/// Lazily parsed embedded face: `None` only when the asset bytes fail
/// to parse, after which every draw takes the bitmap fallback.
static EMBEDDED: OnceLock<Option<RasterFont>> = OnceLock::new();

/// One parsed TrueType/OpenType face ready to rasterize.
#[derive(Debug, Clone)]
pub struct RasterFont {
    /// Parsed face (`ab_glyph`'s owned wrapper).
    face: FontArc,
    /// Measured flat-top cap height (`H`) as an em fraction — the
    /// bitmap-cell scale anchor (Gulimche-style cells fill from the
    /// cap top).
    cap_height_em: f32,
}

impl RasterFont {
    /// Parse font bytes; `None` when they are not a loadable font.
    /// The bytes are copied into the owned face, so any lifetime
    /// parses (`PERF` note: one copy per parse, parses are once-per
    /// face).
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let face = FontArc::from(FontVec::try_from_vec(bytes.to_vec()).ok()?);
        let cap_height_em = cap_height_em(&face);
        Some(Self {
            face,
            cap_height_em,
        })
    }

    /// The parsed face.
    #[must_use]
    pub fn face(&self) -> &FontArc {
        &self.face
    }
}

/// The embedded [`RasterFont`], parsed once, or `None` when the
/// asset failed to parse (callers then draw the bitmap fallback).
#[must_use]
pub fn embedded() -> Option<&'static RasterFont> {
    EMBEDDED
        .get_or_init(|| RasterFont::from_bytes(EMBEDDED_FONT_TTF))
        .as_ref()
}

/// One exe-pinned GDI character cell (`docs/gdi-text.md` pinned font
/// tables). The cell height drives glyph scale; the width stays
/// pinned for callers, while advances follow the face (the exe draws
/// proportional `TextOutA`/`DrawTextA` runs, not fixed-pitch cells).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// Gulimche 6x12 w400: TEXT controls, lists, chat, captions
    /// (`0x50f280`, control `+0x164`); also the loading gate's small
    /// face (gate `+0x52c`, `0x4e47e8`-`0x4e483a`, `docs/gdi-text.md`).
    Box,
    /// Gulimche/Arial 8x16 w400: result readouts and rank rows
    /// (builder `+0x64`/`+0x68`, `0x4c2871`-`0x4c289b`).
    Result,
    /// Trebuchet MS 27x65 w400: loading-gate display text (gate
    /// `+0x524`, `0x4e47e8`-`0x4e483a`); `CreateFontA` width 27,
    /// height 65 maps to this cell's `(27, 65)` one-to-one. The
    /// gate's Arial 7x14 (`+0x528`) has no dedicated cell and its
    /// Gulimche 6x12 (`+0x52c`) shares [`Cell::Box`].
    Loading,
}

impl Cell {
    /// Pinned `(width, height)` of the GDI character cell in pixels.
    #[must_use]
    pub const fn size(self) -> (u32, u32) {
        match self {
            Cell::Box => (6, 12),
            Cell::Result => (8, 16),
            Cell::Loading => (27, 65),
        }
    }

    /// Bitmap fallback face for this cell: the micro 3x5 glyphs for
    /// the small box cell, the 5x7 glyphs for the larger cells (the
    /// Loading 27x65 Trebuchet face falls back to the 5x7 bitmap —
    /// an approximation only while the TTF asset is missing).
    #[must_use]
    pub const fn bitmap_micro(self) -> bool {
        matches!(self, Cell::Box)
    }
}

/// Round a glyph-space metric to a pixel coordinate: NaN becomes 0,
/// everything else saturates. Float-to-int `as` is total (saturating)
/// in Rust and no `TryFrom` exists for that direction, so the cast is
/// the defined tool here (a `PERF-07` carve-out).
fn px_i32(value: f32) -> i32 {
    if value.is_nan() {
        0
    } else {
        value.round() as i32
    }
}

/// Measure the flat-top cap height (`H`) as an em fraction at a
/// probe scale; `0.7` when the face lacks the glyph or outline (a
/// sane default close to most sans caps).
#[must_use]
fn cap_height_em(face: &FontArc) -> f32 {
    const PROBE_PX_PER_EM: f32 = 100.0;
    let glyph = face
        .glyph_id('H')
        .with_scale(PxScale::from(PROBE_PX_PER_EM));
    let Some(outlined) = face.outline_glyph(glyph) else {
        return 0.7;
    };
    let height = outlined.px_bounds().height();
    if height > 0.0 {
        height / PROBE_PX_PER_EM
    } else {
        0.7
    }
}

/// Pixels per em that spans the pinned cell height across the
/// bitmap-font cell extent: cap height (the cell top) plus
/// descender depth (the cell bottom). Gulimche-style bitmap cells
/// draw caps from the cell top with descenders at the bottom — the
/// exe's 6x12 look — instead of floating small glyphs inside Noto's
/// tall vertical metrics.
#[must_use]
fn cell_px_per_em(font: &RasterFont, cell: Cell) -> f32 {
    let (_, cell_h) = cell.size();
    let descent_em =
        font.face.descent_unscaled().abs() / font.face.units_per_em().unwrap_or(1000.0);
    let denom = font.cap_height_em + descent_em;
    if denom <= 0.0 {
        return cell_h as f32;
    }
    cell_h as f32 / denom
}

/// Scaled font view at a cell's raster size.
fn scaled_at(font: &RasterFont, cell: Cell) -> PxScaleFont<&FontArc> {
    let scale = PxScale::from(cell_px_per_em(font, cell));
    font.face.as_scaled(scale)
}

/// Scaled advance of `id`, or the blank advance for unsupported chars
/// (glyph 0 = notdef): space width keeps layout stable like the
/// bitmap face's blank-but-advancing bytes.
#[must_use]
fn advance_of(scaled: &PxScaleFont<&FontArc>, id: GlyphId) -> f32 {
    if id.0 == 0 {
        scaled.h_advance(scaled.glyph_id(' '))
    } else {
        scaled.h_advance(id)
    }
}

/// Lay `text` out and return the running cursor after it.
#[must_use]
fn cursor_after(font: &RasterFont, text: &str, cell: Cell) -> f32 {
    let scaled = scaled_at(font, cell);
    let mut cursor = 0.0;
    for ch in text.chars() {
        cursor += advance_of(&scaled, scaled.glyph_id(ch));
    }
    cursor
}

/// Draw `text` with a parsed font at `(x, y)`, cell-anchored
/// top-left; returns the x edge after the last glyph. Off-frame
/// glyphs clip per pixel, mirroring the viewport-bound GDI draws.
fn draw_ttf_text(
    font: &RasterFont,
    frame: &mut Frame<'_>,
    x: i32,
    y: i32,
    text: &str,
    color: u32,
    cell: Cell,
) -> i32 {
    if frame.buf.len() < frame.w * frame.h {
        return x;
    }
    let scaled = scaled_at(font, cell);
    // i32 origin to f32 glyph space: anchor pixels are exact in f32
    // at every pinned cell size. The baseline pins the cap top to
    // the cell top (bitmap-cell anchoring, like the exe's draws).
    let baseline = y as f32 + font.cap_height_em * cell_px_per_em(font, cell);
    let mut cursor = x as f32;
    for ch in text.chars() {
        let id = scaled.glyph_id(ch);
        if id.0 != 0 {
            paint_glyph(
                frame,
                font.face(),
                id,
                scaled.scale,
                cursor,
                baseline,
                color,
            );
        }
        cursor += advance_of(&scaled, id);
    }
    px_i32(cursor)
}

/// Rasterize one glyph at a baseline position, blending coverage
/// into the frame.
fn paint_glyph(
    frame: &mut Frame<'_>,
    face: &FontArc,
    id: GlyphId,
    scale: PxScale,
    cursor: f32,
    baseline: f32,
    color: u32,
) {
    let glyph = id.with_scale_and_position(scale, ab_glyph::point(cursor, baseline));
    let Some(outlined) = face.outline_glyph(glyph) else {
        return;
    };
    let bounds = outlined.px_bounds();
    let left = px_i32(bounds.min.x);
    let top = px_i32(bounds.min.y);
    outlined.draw(|column, row, coverage| {
        let px = left.saturating_add(i32::try_from(column).unwrap_or(i32::MAX));
        let py = top.saturating_add(i32::try_from(row).unwrap_or(i32::MAX));
        paint_coverage(frame, px, py, coverage, color);
    });
}

/// Paint one glyph pixel with its quantized ink ([`coverage_alpha`],
/// 1-bit). Coordinates were verified non-negative before the call.
fn paint_coverage(frame: &mut Frame<'_>, x: i32, y: i32, coverage: f32, color: u32) {
    let alpha = coverage_alpha(coverage);
    if alpha == 0 || x < 0 || y < 0 || x >= frame.w as i32 || y >= frame.h as i32 {
        return;
    }
    let Ok(row) = usize::try_from(y) else {
        return;
    };
    let Ok(column) = usize::try_from(x) else {
        return;
    };
    let at = row * frame.w + column;
    frame.buf[at] = blend_xrgb(color, frame.buf[at], alpha);
}

/// Quantize rasterizer coverage to 1-bit ink: coverage ≥ 0.5 paints
/// the pure ink color, everything below paints nothing. The exe's
/// Gulimche/Arial cells are GDI bitmap faces (drawn opaque, no
/// antialiasing), so glyph pixels are pure ink — backdrop-
/// independent, like the bitmap faces this rasterizer replaces.
#[must_use]
fn coverage_alpha(coverage: f32) -> u8 {
    if coverage >= 0.5 {
        u8::MAX
    } else {
        0
    }
}

/// Square char size for the 6x12 Box descriptor, in 26.6 points:
/// 8 px on both axes at 72 dpi (E1, `docs/gdi-text.md` recipe).
const BOX_CHAR_SIZE_26_6: FT_F26Dot6 = 8 * 64;

/// Resolution for [`BOX_CHAR_SIZE_26_6`] (E1).
const BOX_DPI: FT_UInt = 72;

/// Horizontal condense of the Box descriptor as a 16.16 transform:
/// `0.75 * 65536`, so the effective x size is 6.0 px (E1).
const BOX_CONDENSE_XX: FT_Fixed = 49_152;

/// Identity transform scale on the untouched axes (16.16 one).
const TRANSFORM_IDENTITY: FT_Fixed = 65_536;

/// Pixel mode of a grayscale-rendered bitmap (E2): one coverage
/// byte per pixel, equal in every channel. The exe reference
/// tally pixels are neutral gray with no color fringe, so the
/// Box path renders grayscale antialiasing, not LCD subpixel.
const BOX_GRAY_PIXEL_MODE: u8 = FT_Pixel_Mode_::FT_PIXEL_MODE_GRAY as u8;

/// One loaded FreeType face for [`Cell::Box`], owning its library.
/// The face is mutated by glyph loads, so one instance serves one
/// thread; the thread-local cache below enforces that.
struct FreeTypeBoxFace {
    library: FT_Library,
    face: FT_Face,
    /// Baseline offset below the call y, in whole pixels: the
    /// face ascender at [`BOX_CHAR_SIZE_26_6`] (E3).
    baseline_offset_px: i32,
}

impl Drop for FreeTypeBoxFace {
    fn drop(&mut self) {
        // SAFETY: both handles are owned by this value, released
        // exactly once here, and never aliased elsewhere.
        unsafe {
            if !self.face.is_null() {
                FT_Done_Face(self.face);
            }
            if !self.library.is_null() {
                FT_Done_FreeType(self.library);
            }
        }
    }
}

/// Load the [`Cell::Box`] FreeType face from font `bytes`: square
/// 8 px char size and 0.75 horizontal condense transform (E1, E2).
/// `None` on any failure; callers then take
/// the `ab_glyph` path, so a bad asset never blanks text.
fn load_box_face(bytes: &[u8]) -> Option<FreeTypeBoxFace> {
    let file_size = FT_Long::try_from(bytes.len()).ok()?;
    let mut library: FT_Library = ptr::null_mut();
    let mut face: FT_Face = ptr::null_mut();
    // SAFETY: every call below receives only the handles this
    // function just created (or null out-parameters it owns), plus
    // `bytes`, which outlives the load; the embedded bytes are
    // `static`, so the memory face stays valid for its lifetime.
    let loaded = unsafe {
        freetype::succeeded(FT_Init_FreeType(&mut library))
            && !library.is_null()
            && freetype::succeeded(FT_New_Memory_Face(
                library,
                bytes.as_ptr(),
                file_size,
                0,
                &mut face,
            ))
            && !face.is_null()
            && freetype::succeeded(FT_Set_Char_Size(
                face,
                BOX_CHAR_SIZE_26_6,
                BOX_CHAR_SIZE_26_6,
                BOX_DPI,
                BOX_DPI,
            ))
    };
    if !loaded {
        // SAFETY: handles not yet owned by a `FreeTypeBoxFace` are
        // released here, once, and never used again.
        unsafe {
            if !face.is_null() {
                FT_Done_Face(face);
            }
            if !library.is_null() {
                FT_Done_FreeType(library);
            }
        }
        return None;
    }
    let mut matrix = FT_Matrix {
        xx: BOX_CONDENSE_XX,
        xy: 0,
        yx: 0,
        yy: TRANSFORM_IDENTITY,
    };
    let mut delta = FT_Vector { x: 0, y: 0 };
    // SAFETY: `face` is the live face loaded above; the transform
    // and delta are owned locals read during the call. Pens are
    // integer pixels (phase 0), so the delta stays zero (E3).
    unsafe {
        FT_Set_Transform(face, &mut matrix, &mut delta);
    }
    // SAFETY: `face` is the live face loaded above.
    let baseline = unsafe { box_baseline_offset_px(face) };
    let Some(baseline_offset_px) = baseline else {
        // SAFETY: the loaded handles are released here, once.
        unsafe {
            FT_Done_Face(face);
            FT_Done_FreeType(library);
        }
        return None;
    };
    Some(FreeTypeBoxFace {
        library,
        face,
        baseline_offset_px,
    })
}

/// Baseline offset in whole pixels from the face size ascender
/// (26.6 fixed point, rounded to the nearest pixel).
///
/// # Safety
/// `face` must be a live FreeType face handle.
unsafe fn box_baseline_offset_px(face: FT_Face) -> Option<i32> {
    if face.is_null() {
        return None;
    }
    // SAFETY: `face` is live by the caller contract; its size
    // handle was installed by the successful char-size call.
    let size = unsafe { (*face).size };
    if size.is_null() {
        return None;
    }
    // SAFETY: `size` is the live size handle of the same face.
    let ascender = unsafe { (*size).metrics.ascender };
    // `FT_Pos` is `c_long`: `i64` on Linux, `i32` on Windows.
    // The conversion normalizes the width cross-platform; the
    // lint is expected, not allowed: on a 32-bit `c_long` target
    // it stops being useless and this attribute must go away.
    #[expect(clippy::useless_conversion)]
    let offset_26_6 = i64::from(ascender);
    let offset_px = (offset_26_6 + 32) / 64;
    i32::try_from(offset_px).ok()
}

// Lazily loaded Box face per thread: outer `None` means not yet
// tried, inner `None` means the load failed and stays failed.
thread_local! {
    static FREE_TYPE_BOX_FACE: RefCell<Option<Option<FreeTypeBoxFace>>> =
        const { RefCell::new(None) };
}

/// Run `action` with the cached Box face, or `None` when it did
/// not load (the embedded bytes are the load source).
fn with_box_face<R>(action: impl FnOnce(Option<&mut FreeTypeBoxFace>) -> R) -> R {
    FREE_TYPE_BOX_FACE.with(|slot| {
        let mut cached = slot.borrow_mut();
        if cached.is_none() {
            *cached = Some(load_box_face(EMBEDDED_FONT_TTF));
        }
        match cached.as_mut() {
            Some(face) => action(face.as_mut()),
            None => action(None),
        }
    })
}

/// Load `ch` into the face slot and report its integer pen step:
/// `ceil` of the 26.6 advance after the condense transform, which
/// the transform already folds into the loaded advance (E3).
/// Unsupported chars load the space glyph for its advance and
/// report `paintable: false`, like the `ab_glyph` path. `None`
/// when no glyph could be loaded (step 0 for callers).
fn load_box_glyph(face: &mut FreeTypeBoxFace, ch: char) -> Option<LoadedBoxGlyph> {
    // SAFETY: `face.face` is the live loaded face.
    let glyph_index = unsafe { char_glyph_index(face.face, ch) };
    let paintable = glyph_index != 0;
    let load_index = if paintable {
        glyph_index
    } else {
        // SAFETY: `face.face` is the live loaded face.
        unsafe { char_glyph_index(face.face, ' ') }
    };
    if load_index == 0 {
        return None;
    }
    // SAFETY: `face.face` is the live loaded face; the load flags
    // are the hinted default (E2).
    let loaded = unsafe {
        freetype::succeeded(FT_Load_Glyph(
            face.face,
            load_index,
            FT_Int32::try_from(FT_LOAD_DEFAULT).unwrap_or(0),
        ))
    };
    if !loaded {
        return None;
    }
    // SAFETY: `face.face` is the live loaded face.
    let loaded_slot = unsafe { glyph_slot(face.face) };
    let slot = loaded_slot?;
    // SAFETY: the slot is the face glyph slot just loaded above.
    let advance_26_6 = unsafe { (*slot).advance.x };
    // Same `FT_Pos` width normalization as above: expected on
    // Linux, required on Windows.
    #[expect(clippy::useless_conversion)]
    let advance = i64::from(advance_26_6);
    Some(LoadedBoxGlyph {
        step: ceil_advance_step(advance),
        paintable,
    })
}

/// Glyph index of `ch` in `face`, or 0 (notdef) when unmapped.
///
/// # Safety
/// `face` must be a live FreeType face handle.
unsafe fn char_glyph_index(face: FT_Face, ch: char) -> FT_UInt {
    if face.is_null() {
        return 0;
    }
    let code = FT_ULong::from(u32::from(ch));
    // SAFETY: `face` is live by the caller contract.
    unsafe { FT_Get_Char_Index(face, code) }
}

/// The glyph slot of a live face, or `None` when absent.
///
/// # Safety
/// `face` must be a live FreeType face handle.
unsafe fn glyph_slot(face: FT_Face) -> Option<FT_GlyphSlot> {
    if face.is_null() {
        return None;
    }
    // SAFETY: `face` is live by the caller contract.
    let slot = unsafe { (*face).glyph };
    if slot.is_null() {
        None
    } else {
        Some(slot)
    }
}

/// `ceil` of a 26.6 advance in whole pixels (E3). Negative
/// advances truncate toward zero, which is their ceiling here.
#[must_use]
fn ceil_advance_step(advance_26_6: i64) -> i32 {
    let step = if advance_26_6 >= 0 {
        (advance_26_6 + 63) / 64
    } else {
        advance_26_6 / 64
    };
    i32::try_from(step.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).unwrap_or(0)
}

/// One loaded Box glyph: its integer pen step and whether it
/// paints ink (unsupported chars advance blank).
struct LoadedBoxGlyph {
    step: i32,
    paintable: bool,
}

/// Integer pen step of `ch` on the Box face (E3).
#[must_use]
fn freetype_box_step(face: &mut FreeTypeBoxFace, ch: char) -> i32 {
    load_box_glyph(face, ch).map_or(0, |glyph| glyph.step)
}

/// Paint one Box glyph at integer pen `pen` over `baseline` and
/// return the next integer pen (E3, E4).
fn paint_box_glyph(
    face: &mut FreeTypeBoxFace,
    frame: &mut Frame<'_>,
    pen: i32,
    baseline: i32,
    ch: char,
    color: u32,
) -> i32 {
    let Some(loaded) = load_box_glyph(face, ch) else {
        return pen;
    };
    let next_pen = pen.saturating_add(loaded.step);
    if !loaded.paintable {
        return next_pen;
    }
    // SAFETY: `face.face` is the live loaded face.
    let loaded_slot = unsafe { glyph_slot(face.face) };
    let Some(slot) = loaded_slot else {
        return next_pen;
    };
    // SAFETY: the slot holds the glyph loaded just above; the
    // normal render replaces its outline with grayscale coverage
    // (E2). Grayscale, not LCD: exe reference text pixels are
    // neutral, and LCD subpixel fringe paints false color ink
    // (red/orange edges) around white glyphs.
    let rendered = unsafe {
        freetype::succeeded(FT_Render_Glyph(
            slot,
            FT_Render_Mode_::FT_RENDER_MODE_NORMAL,
        ))
    };
    if rendered {
        // SAFETY: the slot was just rendered above on this face,
        // and no further load happens until the blit is done.
        unsafe { blit_box_gray_bitmap(frame, slot, pen, baseline, color) };
    }
    next_pen
}

/// Blit the slot grayscale bitmap at `(pen + bitmap_left,
/// baseline - bitmap_top)`, compositing per channel (E3, E4).
///
/// # Safety
/// `slot` must hold a glyph just rendered on its owning face;
/// the bitmap buffer stays valid until the next load on it.
unsafe fn blit_box_gray_bitmap(
    frame: &mut Frame<'_>,
    slot: FT_GlyphSlot,
    pen: i32,
    baseline: i32,
    color: u32,
) {
    // SAFETY: the caller guarantees the slot holds a freshly
    // rendered glyph; only stable bitmap fields are read here.
    let bitmap = unsafe { (*slot).bitmap };
    if bitmap.pixel_mode != BOX_GRAY_PIXEL_MODE || bitmap.pitch <= 0 || bitmap.buffer.is_null() {
        return;
    }
    // SAFETY: same caller guarantee as above.
    let (bitmap_left, bitmap_top) = unsafe { ((*slot).bitmap_left, (*slot).bitmap_top) };
    let origin_x = pen.saturating_add(bitmap_left);
    let origin_y = baseline.saturating_sub(bitmap_top);
    let Ok(stride) = usize::try_from(bitmap.pitch) else {
        return;
    };
    let Ok(rows) = usize::try_from(bitmap.rows) else {
        return;
    };
    let Ok(width) = usize::try_from(bitmap.width) else {
        return;
    };
    let Some(total) = stride.checked_mul(rows) else {
        return;
    };
    // SAFETY: a positive pitch over `rows` rows bounds the buffer
    // FreeType just rendered into, per the caller guarantee.
    let buffer = unsafe { core::slice::from_raw_parts(bitmap.buffer, total) };
    let pixel_columns = width;
    for row in 0..rows {
        let y = origin_y.saturating_add(i32::try_from(row).unwrap_or(i32::MAX));
        let Some(row_start) = row.checked_mul(stride) else {
            continue;
        };
        let Some(row_bytes) = buffer.get(row_start..row_start + stride) else {
            continue;
        };
        for column in 0..pixel_columns {
            let Some(coverage) = row_bytes.get(column) else {
                continue;
            };
            let x = origin_x.saturating_add(i32::try_from(column).unwrap_or(i32::MAX));
            paint_coverage_gray(frame, x, y, color, *coverage);
        }
    }
}

/// Blend one grayscale pixel: per-channel `out = bg + cov * (ink - bg)`
/// (E4), reusing the channel blender of [`blend_xrgb`]. The same
/// coverage applies to every channel, so no color fringe forms.
#[must_use]
fn blend_xrgb_gray(dst: u32, ink: u32, coverage: u8) -> u32 {
    let (ink_r, ink_g, ink_b) = unpack_xrgb(ink);
    let (dst_r, dst_g, dst_b) = unpack_xrgb(dst);
    pack_xrgb(
        blend_channel(ink_r, dst_r, coverage),
        blend_channel(ink_g, dst_g, coverage),
        blend_channel(ink_b, dst_b, coverage),
    )
}

/// Paint one grayscale coverage byte at `(x, y)`, clipped to the
/// frame like [`paint_coverage`].
fn paint_coverage_gray(frame: &mut Frame<'_>, x: i32, y: i32, color: u32, coverage: u8) {
    if coverage == 0 || x < 0 || y < 0 || x >= frame.w as i32 || y >= frame.h as i32 {
        return;
    }
    let Ok(row) = usize::try_from(y) else {
        return;
    };
    let Ok(column) = usize::try_from(x) else {
        return;
    };
    let at = row * frame.w + column;
    frame.buf[at] = blend_xrgb_gray(frame.buf[at], color, coverage);
}

/// Draw `text` with the FreeType Box face at `(x, y)`, integer
/// pens from `x`, baseline `y + ascent`; returns the end x.
fn draw_box_freetype(
    face: &mut FreeTypeBoxFace,
    frame: &mut Frame<'_>,
    x: i32,
    y: i32,
    text: &str,
    color: u32,
) -> i32 {
    if frame.buf.len() < frame.w * frame.h {
        return x;
    }
    let baseline = y.saturating_add(face.baseline_offset_px);
    let mut pen = x;
    for ch in text.chars() {
        pen = paint_box_glyph(face, frame, pen, baseline, ch, color);
    }
    pen
}

/// Draw `text` for [`Cell::Box`]: the FreeType grayscale path
/// when
/// `face` loaded, today's `ab_glyph` path otherwise (E2).
fn draw_box_text(
    font: &RasterFont,
    face: Option<&mut FreeTypeBoxFace>,
    frame: &mut Frame<'_>,
    x: i32,
    y: i32,
    text: &str,
    color: u32,
) -> i32 {
    match face {
        Some(face) => draw_box_freetype(face, frame, x, y, text, color),
        None => draw_ttf_text(font, frame, x, y, text, color, Cell::Box),
    }
}

/// Pixel width of `text` for [`Cell::Box`]: the sum of the same
/// integer steps the painter advances by, or the `ab_glyph`
/// cursor when no FreeType face loaded (E3).
#[must_use]
fn text_width_box(font: &RasterFont, face: Option<&mut FreeTypeBoxFace>, text: &str) -> usize {
    match face {
        Some(face) => {
            let mut width: i32 = 0;
            for ch in text.chars() {
                width = width.saturating_add(freetype_box_step(face, ch));
            }
            usize::try_from(width).unwrap_or(0)
        }
        None => usize::try_from(px_i32(cursor_after(font, text, Cell::Box))).unwrap_or(0),
    }
}

/// Decimal ASCII bytes of `value`, most-significant first (no
/// leading zeros). Returns the buffer and its used length.
#[must_use]
fn decimal_ascii(value: u32) -> ([u8; 10], usize) {
    let mut bytes = [0u8; 10];
    let mut count = 0;
    let mut rest = value;
    loop {
        bytes[count] = b'0' + u8::try_from(rest % 10).unwrap_or(0);
        count += 1;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    bytes[..count].reverse();
    (bytes, count)
}

/// ASCII text view of a decimal digit buffer (the decode is
/// infallible for ASCII; `unwrap_or` guards instead of panicking,
/// `ERRORS-06`).
#[must_use]
fn decimal_view(digits: &[u8]) -> &str {
    core::str::from_utf8(digits).unwrap_or("")
}

/// Draw `text` with `font` when parsed, the bitmap faces otherwise.
/// Box maps to the micro 3x5 face; Result/Loading to the 5x7 face.
pub fn draw_text_with(
    font: Option<&RasterFont>,
    frame: &mut Frame<'_>,
    x: i32,
    y: i32,
    text: &str,
    color: u32,
    cell: Cell,
) -> i32 {
    match font {
        // Cell::Box paints the FreeType grayscale recipe when
        // the face loads, today's path otherwise (E1-E4).
        Some(font) if cell == Cell::Box => {
            with_box_face(|face| draw_box_text(font, face, frame, x, y, text, color))
        }
        Some(font) => draw_ttf_text(font, frame, x, y, text, color, cell),
        None if cell.bitmap_micro() => crate::draw_bitmap_micro_line(frame, x, y, text, color),
        None => crate::draw_bitmap_big_line(frame, x, y, text, color),
    }
}

/// Draw `value` in decimal with `font` or the bitmap fallback.
pub fn draw_number_with(
    font: Option<&RasterFont>,
    frame: &mut Frame<'_>,
    x: i32,
    y: i32,
    value: u32,
    color: u32,
    cell: Cell,
) -> i32 {
    let (digits, count) = decimal_ascii(value);
    draw_text_with(
        font,
        frame,
        x,
        y,
        decimal_view(&digits[..count]),
        color,
        cell,
    )
}

/// Pixel width of `text` with `font`, or the bitmap face width.
#[must_use]
pub fn text_width_with(font: Option<&RasterFont>, text: &str, cell: Cell) -> usize {
    match font {
        Some(font) if cell == Cell::Box => with_box_face(|face| text_width_box(font, face, text)),
        Some(font) => usize::try_from(px_i32(cursor_after(font, text, cell))).unwrap_or(0),
        None if cell.bitmap_micro() => crate::bitmap_micro_text_width(text),
        None => crate::bitmap_big_text_width(text),
    }
}

/// Pixel width of `value` in decimal with `font`, or bitmap width.
#[must_use]
pub fn number_width_with(font: Option<&RasterFont>, value: u32, cell: Cell) -> usize {
    match font {
        Some(_) => {
            let (digits, count) = decimal_ascii(value);
            text_width_with(font, decimal_view(&digits[..count]), cell)
        }
        None if cell.bitmap_micro() => crate::bitmap_micro_number_width(value),
        None => crate::bitmap_big_number_width(value),
    }
}

/// Draw `text` at `(x, y)` with the embedded font (bitmap fallback
/// when the asset is missing) at `cell`; returns the x edge.
pub fn draw_text_cell(
    frame: &mut Frame<'_>,
    x: i32,
    y: i32,
    text: &str,
    color: u32,
    cell: Cell,
) -> i32 {
    draw_text_with(embedded(), frame, x, y, text, color, cell)
}

/// Draw `value` in decimal with the embedded font at `cell`.
pub fn draw_number_cell(
    frame: &mut Frame<'_>,
    x: i32,
    y: i32,
    value: u32,
    color: u32,
    cell: Cell,
) -> i32 {
    draw_number_with(embedded(), frame, x, y, value, color, cell)
}

/// Pixel width of `text` with the embedded font at `cell`.
#[must_use]
pub fn text_width_cell(text: &str, cell: Cell) -> usize {
    text_width_with(embedded(), text, cell)
}

/// Pixel width of `value` in decimal with the embedded font at `cell`.
#[must_use]
pub fn number_width_cell(value: u32, cell: Cell) -> usize {
    number_width_with(embedded(), value, cell)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Blank XRGB background the draw tests start from.
    const BG: u32 = 0;

    /// Draw `text` at (4, 4) on a `w` x `h` buffer; returns the
    /// buffer (blank `BG` background) and the layout end x.
    fn drawn(text: &str, cell: Cell, w: usize, h: usize) -> (Vec<u32>, i32) {
        let mut buf = vec![BG; w * h];
        let mut frame = Frame {
            buf: &mut buf,
            w,
            h,
        };
        let end = draw_text_cell(&mut frame, 4, 4, text, 0xFF_FF_FF, cell);
        (buf, end)
    }

    /// Lit-pixel count of a drawn buffer.
    fn lit_pixels(buf: &[u32]) -> usize {
        buf.iter().filter(|pixel| **pixel != BG).count()
    }

    /// First row of a drawn buffer holding any non-background
    /// pixel, or `None` when the buffer stayed blank.
    fn first_inked_row(buf: &[u32], w: usize, h: usize) -> Option<usize> {
        (0..h).find(|row| buf[row * w..(row + 1) * w].iter().any(|pixel| *pixel != BG))
    }

    /// Distinct non-background channel byte values in a buffer.
    fn distinct_non_background_channel_values(buf: &[u32]) -> usize {
        use std::collections::HashSet;
        let mut values = HashSet::new();
        for pixel in buf.iter().filter(|pixel| **pixel != BG) {
            let (r, g, b) = unpack_xrgb(*pixel);
            values.insert(r);
            values.insert(g);
            values.insert(b);
        }
        values.len()
    }

    /// seam: port modern-rasterizer asset parse (owner decision in
    /// `docs/gdi-text.md`); exe draws via GDI TextOutA/DrawTextA
    /// (OTwo 7.55 identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn embedded_asset_parses_with_latin_and_hangul_coverage() {
        let Some(font) = embedded() else {
            panic!("the committed font asset must parse");
        };
        let scaled = scaled_at(font, Cell::Box);
        for ch in ['A', 'z', '0', '한', '글', 'ㄱ', 'ㅎ'] {
            assert_ne!(scaled.glyph_id(ch).0, 0, "{ch} must map a real glyph");
        }
        assert_eq!(scaled.glyph_id('★').0, 0, "unsupported chars map notdef");
    }

    /// seam: port font-parser rejection contract
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn font_from_bytes_rejects_garbage() {
        assert!(RasterFont::from_bytes(&[]).is_none());
        assert!(RasterFont::from_bytes(&[0x00, 0x01, 0x02, 0x03]).is_none());
    }

    /// seam: port rasterizer ink, Cell::Box 6x12 (`FUN_0050f280` Gulimche
    /// 6x12, ev `ev_fd03a96be0921b089ebddc6816cc57167fa62fec37f171baae1df977ab396e0b`).
    #[test]
    fn latin_draws_ink_at_the_box_cell() {
        let (buf, end) = drawn("OK", Cell::Box, 32, 24);
        assert!(lit_pixels(&buf) > 10, "O and K must light pixels");
        assert!(end > 4, "layout must advance past the origin");
    }

    /// seam: port rasterizer UTF-8 Hangul coverage (claim D4; exe GDI
    /// covers the same glyphs through its CP949 font faces, ev
    /// `ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8`).
    #[test]
    fn hangul_renders_real_glyphs_not_blanks() {
        // CP949-sourced chat/caption text arrives as UTF-8 (claim D4):
        // each syllable must rasterize real ink, and different
        // syllables must rasterize different ink.
        let (han, _) = drawn("한", Cell::Box, 32, 24);
        let (geul, _) = drawn("글", Cell::Box, 32, 24);
        let han_lit = lit_pixels(&han);
        let geul_lit = lit_pixels(&geul);
        assert!(han_lit >= 8, "한 must rasterize, not blank: {han_lit} px");
        assert!(geul_lit >= 8, "글 must rasterize, not blank: {geul_lit} px");
        assert_ne!(han, geul, "한 and 글 draw distinct glyphs");
    }

    /// seam: port rasterizer jamo coverage (ev
    /// `ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8`).
    #[test]
    fn jamo_cells_draw_for_the_chosung_grid() {
        // The sort-grid initial consonants (U+3131..) closed their
        // documented blank gap with this face.
        let (buf, _) = drawn("ㄱ", Cell::Box, 32, 24);
        assert!(lit_pixels(&buf) >= 4, "ㄱ must rasterize");
    }

    /// seam: port missing-font bitmap fallback (micro 3x5 / big 5x7)
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn missing_font_falls_back_to_the_bitmap_faces() {
        let mut buf = vec![BG; 32 * 16];
        let mut frame = Frame {
            buf: &mut buf,
            w: 32,
            h: 16,
        };
        let end = draw_text_with(None, &mut frame, 0, 0, "HI!", 0xFF_FF_FF, Cell::Box);
        assert_eq!(end, i32::try_from(3 * crate::GLYPH_ADVANCE).unwrap_or(0));
        assert_eq!(frame.buf[0], 0xFF_FF_FF, "'H' stem paints");
        // The big fallback face serves the larger cells.
        let mut big = vec![BG; 48 * 16];
        let mut big_frame = Frame {
            buf: &mut big,
            w: 48,
            h: 16,
        };
        let big_end = draw_text_with(None, &mut big_frame, 0, 0, "HI!", 0xFF_FF_FF, Cell::Result);
        assert_eq!(
            big_end,
            i32::try_from(3 * crate::BIG_GLYPH_ADVANCE).unwrap_or(0)
        );
        assert_eq!(big_frame.buf[0], 0xFF_FF_FF);
    }

    /// seam: port bitmap fallback width formulas
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn missing_font_widths_fall_back_to_bitmap_formulas() {
        assert_eq!(
            text_width_with(None, "HI!", Cell::Box),
            3 * crate::GLYPH_ADVANCE - 1
        );
        assert_eq!(
            text_width_with(None, "HI!", Cell::Result),
            3 * crate::BIG_GLYPH_ADVANCE - 1
        );
        assert_eq!(
            number_width_with(None, 507, Cell::Box),
            3 * crate::GLYPH_ADVANCE - 1
        );
    }

    /// Exe loading gate `FUN_004e47a0` (VA `0x4e47a0`, file `0x4e47a0`, ev
    /// `ev_8b8272876a80635d75b9019784167cb8fcb68df97f25682447a13ced45302ef0`)
    /// creates Trebuchet MS 27x65 (`+0x524`), Arial 7x14 (`+0x528`) and
    /// Gulimche 6x12 (`+0x52c`); `FUN_0050f280` (ev
    /// `ev_fd03a96be0921b089ebddc6816cc57167fa62fec37f171baae1df977ab396e0b`)
    /// gives Box the 6x12 face. Bitmap-face selection is the port fallback.
    #[test]
    fn loading_cell_pins_the_gate_trebuchet_face() {
        // Gate `0x4e47a0` (`0x4e47e8`-`0x4e483a`, `docs/gdi-text.md`):
        // Trebuchet MS 27x65 w400 at `+0x524` maps one-to-one to
        // this cell; Arial 7x14 (`+0x528`) has no dedicated cell and
        // Gulimche 6x12 (`+0x52c`) shares Box.
        assert_eq!(Cell::Loading.size(), (27, 65));
        assert_eq!(Cell::Box.size(), (6, 12));
        assert!(!Cell::Loading.bitmap_micro());
        assert!(Cell::Box.bitmap_micro());
    }

    /// Exe font tables: Gulimche 6x12 (`FUN_004e47a0`, ev
    /// `ev_8b8272876a80635d75b9019784167cb8fcb68df97f25682447a13ced45302ef0`),
    /// result Gulimche/Arial 8x16 (`FUN_004c2390`, ev
    /// `ev_1f46aed94068dd8b774203c254e7ad50e6b42962d2e7c3527a64f0c41985cce6`),
    /// gate Trebuchet MS 27x65 (`FUN_004e47a0`).
    #[test]
    fn cells_map_to_pinned_gdi_sizes() {
        assert_eq!(Cell::Box.size(), (6, 12));
        assert_eq!(Cell::Result.size(), (8, 16));
        assert_eq!(Cell::Loading.size(), (27, 65));
        // The same string must scale strictly with the pinned cell.
        let box_w = text_width_cell("OK", Cell::Box);
        let result_w = text_width_cell("OK", Cell::Result);
        let loading_w = text_width_cell("OK", Cell::Loading);
        assert!(box_w > 0);
        assert!(result_w > box_w, "{result_w} must exceed {box_w}");
        assert!(loading_w > result_w, "{loading_w} must exceed {result_w}");
    }

    /// seam: port rasterizer advances an unsupported glyph blank
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn unsupported_char_advances_blank() {
        let (blank, _) = drawn("★", Cell::Box, 32, 24);
        assert_eq!(lit_pixels(&blank), 0, "notdef draws nothing");
        // The blank advance keeps mixed-script layout stable: the
        // run with the unsupported char must lay out wider than the
        // run without it.
        let plain_w = text_width_cell("AB", Cell::Box);
        let with_blank_w = text_width_cell("A★B", Cell::Box);
        assert!(
            with_blank_w > plain_w,
            "{with_blank_w} must exceed {plain_w}"
        );
    }

    /// seam: port decimal text formatting (no leading zeros)
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn numbers_render_decimal_without_leading_zeros() {
        let (buf, _) = drawn("0", Cell::Box, 32, 24);
        assert!(lit_pixels(&buf) > 4, "zero must draw its glyph");
        let (_, end) = drawn("507", Cell::Result, 48, 32);
        assert_eq!(
            end - 4,
            i32::try_from(number_width_cell(507, Cell::Result)).unwrap_or(0)
        );
    }

    /// seam: port rasterizer per-pixel frame clip
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn glyphs_clip_at_frame_edges() {
        let mut buf = vec![BG; 12 * 12];
        let mut frame = Frame {
            buf: &mut buf,
            w: 12,
            h: 12,
        };
        // A partially off-frame origin clips per pixel without
        // panicking and still paints the in-frame half of the glyph.
        draw_text_cell(&mut frame, -3, -3, "한", 0xFF_FF_FF, Cell::Box);
        draw_text_cell(&mut frame, 10, 10, "한글", 0xFF_FF_FF, Cell::Box);
        assert!(frame.buf.iter().any(|pixel| pixel != &BG));
        // Fully off-frame draws leave the frame untouched.
        let mut clean = vec![BG; 12 * 12];
        let mut clean_frame = Frame {
            buf: &mut clean,
            w: 12,
            h: 12,
        };
        draw_text_cell(&mut clean_frame, 900, 900, "한", 0xFF_FF_FF, Cell::Box);
        assert!(clean_frame.buf.iter().all(|pixel| pixel == &BG));
    }

    /// OPEN DEVIATION: the advance pairs are measured on the bundled Noto
    /// subset through the Wine-GDI FreeType recipe (E1/E3, `docs/gdi-text.md`),
    /// not read from exe code; exe creates Gulimche 6x12 through GDI
    /// (`FUN_0050f280`, ev
    /// `ev_fd03a96be0921b089ebddc6816cc57167fa62fec37f171baae1df977ab396e0b`).
    /// ADR-0017 ruling 5 keeps GDI pitch-table parity as the endgame
    /// workstream; next evidence step: pin GDI advance/pitch tables as data.
    #[test]
    fn freetype_box_advances_match_the_measured_recipe() {
        // E3 step table (recipe in `docs/gdi-text.md`). The table
        // was measured on NotoSansCJK-Regular.ttc; the embedded
        // subset face shares these pinned pairs, so the guard
        // asserts them against the loaded advance (already
        // carrying the 0.75 transform, E1/E3).
        let Some(mut face) = load_box_face(EMBEDDED_FONT_TTF) else {
            panic!("the embedded face must load in FreeType");
        };
        for (ch, step) in [(' ', 2), ('t', 3), ('M', 6), ('[', 3), ('1', 3), ('한', 6)] {
            assert_eq!(freetype_box_step(&mut face, ch), step, "advance of {ch:?}");
        }
        // pinned subset-measured steps; where they differ from the recipe TTC table the deviation is recorded here and the rendered oracle judges.
        for (ch, step) in [
            ('F', 4), // F 4 (recipe 3)
            ('u', 5), // u 5 (recipe 4)
            ('h', 5), // h 5 (recipe 4)
            ('o', 3), // o 3 (recipe 4)
            ('k', 4), // k 4 (recipe 3)
            ('I', 3), // I 3 (recipe 2)
            ('D', 4), // D 4 (recipe 5)
            ('l', 3), // l 3 (recipe 2)
            ('i', 3), // i 3 (recipe 2)
            ('n', 5), // n 5 (recipe 4)
            ('m', 7), // m 7 (recipe 6)
            ('s', 4), // s 4 (recipe 3)
        ] {
            assert_eq!(freetype_box_step(&mut face, ch), step, "advance of {ch:?}");
        }
    }

    /// OPEN DEVIATION: subset-measured H/bracket top rows via the Wine-GDI
    /// recipe; exe glyph pixel rows are GDI-rasterized (`FUN_0042c4c0`
    /// TextOutA, ev
    /// `ev_3a2dfab9dff2c77f5a1b8302d01672cb2e372e8d12a3f806894b74bd3562a313`).
    /// ADR-0017 ruling 5; next evidence step: GDI pitch/metrics tables.
    #[test]
    fn freetype_box_cap_and_bracket_tops_match_the_measured_recipe() {
        // Subset-measured: H top 7 rows and bracket top 7 rows
        // above the baseline the painter uses
        // (`baseline_offset_px`). Subset-measured 7; the recipe
        // table measured 6 on the system TTC; the bracket [ is
        // 7 on both.
        let Some(face) = load_box_face(EMBEDDED_FONT_TTF) else {
            panic!("the embedded face must load in FreeType");
        };
        let baseline_row = face.baseline_offset_px;
        for (ch, rows_above) in [('H', 7), ('[', 7)] {
            let mut buf = vec![BG; 32 * 24];
            let mut frame = Frame {
                buf: &mut buf,
                w: 32,
                h: 24,
            };
            draw_text_cell(&mut frame, 0, 0, &ch.to_string(), 0xFF_FF_FF, Cell::Box);
            let Some(first_row) = first_inked_row(frame.buf, 32, 24) else {
                panic!("{ch} must ink a row");
            };
            let first_row = i32::try_from(first_row).unwrap_or(0);
            assert_eq!(
                baseline_row - first_row,
                rows_above,
                "first inked row of {ch:?} vs baseline"
            );
        }
    }

    /// OPEN DEVIATION: grayscale coverage levels are a capture-pinned
    /// reference-frame tally (E2, `docs/gdi-text.md`), not exe code; the exe
    /// draws text with GDI `TextOutA` (`FUN_0042c4c0`, ev
    /// `ev_3a2dfab9dff2c77f5a1b8302d01672cb2e372e8d12a3f806894b74bd3562a313`).
    /// Next evidence step: rendered oracle diff for the Box font.
    #[test]
    fn freetype_box_inks_antialiased_not_1bit() {
        // Grayscale coverage (E2): the Box path blends many
        // coverage levels, where the old 1-bit path holds only
        // ink and background values.
        let (buf, _) = drawn("MINUS 5", Cell::Box, 96, 24);
        let levels = distinct_non_background_channel_values(&buf);
        assert!(levels > 2, "grayscale coverage must blend levels: {levels}");
    }

    /// seam: port fallback contract when the FreeType face refuses bytes
    /// (`FUN_0041c620` has a GDI face fallback; modern rasterizer seam,
    /// ev `ev_3a2dfab9dff2c77f5a1b8302d01672cb2e372e8d12a3f806894b74bd3562a313`).
    #[test]
    fn freetype_missing_face_falls_back() {
        // The production load helper rejects garbage bytes, and
        // the production routing helper then takes today's path
        // (same helper `draw_text_with` uses), inking normally.
        assert!(load_box_face(&[0x00, 0x01, 0x02, 0x03]).is_none());
        let Some(font) = embedded() else {
            panic!("the committed font asset must parse");
        };
        let mut buf = vec![BG; 32 * 16];
        let mut frame = Frame {
            buf: &mut buf,
            w: 32,
            h: 16,
        };
        let end = draw_box_text(font, None, &mut frame, 0, 0, "HI", 0xFF_FF_FF);
        assert!(end > 0, "fallback layout must advance");
        assert!(lit_pixels(frame.buf) > 0, "fallback must ink");
    }
}
