//! System-font rasterization with an ASCII stand-in fallback.
//!
//! The face is the system Noto Sans CJK KR (OFL, never vendored):
//! `/usr/share/fonts/noto-cjk/NotoSansCJK-*.ttc`, whose KR face is
//! index 1 (verified by walking the collection name table — face 0
//! is JP, face 1 is KR). When the collection is absent the loader
//! returns `None` and every draw/measure entry point degrades to
//! the ASCII stand-in: non-ASCII characters become `?` and layout
//! uses a fixed advance, so text still lands somewhere legible
//! instead of vanishing. Tests that need the real face skip
//! cleanly when it is missing.

use std::path::PathBuf;
use std::sync::OnceLock;

use ab_glyph::{Font as FontTrait, FontArc, FontVec, GlyphId, PxScale, PxScaleFont, ScaleFont};

/// Directory holding the system Noto Sans CJK collections.
pub const FONT_DIR: &str = "/usr/share/fonts/noto-cjk";

/// Preferred collection file (its KR face is the client face).
pub const FONT_FILENAME: &str = "NotoSansCJK-Regular.ttc";

/// Face index of the KR face inside a Noto Sans CJK collection
/// (name-table walk: 0 = JP, 1 = KR, 2 = SC, 3 = TC, 4 = HK).
pub const KR_FACE_INDEX: u32 = 1;

/// Advance of one stand-in character, as an em fraction.
pub const ASCII_ADVANCE_EM: f32 = 0.6;

/// Vertical step of an explicit line break, in em. The exe stores
/// `0x0A` breaks in its CP949 strings; each break starts the next
/// line one character cell below the previous one.
pub const NEWLINE_STEP_EM: f32 = 1.0;

/// One parsed TrueType/OpenType face ready to rasterize.
#[derive(Debug, Clone)]
pub struct RasterFont {
    /// Parsed face (`ab_glyph`'s owned wrapper).
    face: FontArc,
    /// Cap height (`H`) as an em fraction: the cell-top anchor the
    /// exe's bitmap cells fill from (`docs/gdi-text.md`).
    cap_height_em: f32,
}

impl RasterFont {
    /// Parse font bytes at face index 0; `None` when the bytes are
    /// not a loadable font.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        Self::from_bytes_at_face(bytes, 0)
    }

    /// Parse font bytes at one face index (collections are parsed
    /// with [`FontVec::try_from_vec_and_index`]); `None` when the
    /// bytes or the index do not resolve.
    #[must_use]
    pub fn from_bytes_at_face(bytes: &[u8], index: u32) -> Option<Self> {
        let vec = FontVec::try_from_vec_and_index(bytes.to_vec(), index).ok()?;
        let face = FontArc::from(vec);
        let cap_height_em = cap_height_em(&face);
        Some(Self {
            face,
            cap_height_em,
        })
    }

    /// Whether the face maps `character` to a real glyph (not the
    /// notdef placeholder).
    #[must_use]
    pub fn has_glyph(&self, character: char) -> bool {
        self.face.glyph_id(character).0 != 0
    }

    /// The parsed face.
    #[must_use]
    pub fn face(&self) -> &FontArc {
        &self.face
    }

    /// Cap height in em: the `H` advance the shaped-text baseline
    /// and the room row fitter size from.
    #[must_use]
    pub fn cap_height_em(&self) -> f32 {
        self.cap_height_em
    }
}

/// Lazily loaded system face: `None` only when the Noto Sans CJK
/// collection is absent or unparseable, not an error path.
static SYSTEM_FONT: OnceLock<Option<RasterFont>> = OnceLock::new();

/// The system [`RasterFont`], parsed once, or `None` when the
/// collection is absent (callers then take the ASCII stand-in).
#[must_use]
pub fn system_font() -> Option<&'static RasterFont> {
    SYSTEM_FONT.get_or_init(load_system_font).as_ref()
}

/// Parse the KR face of the system collection, if present.
fn load_system_font() -> Option<RasterFont> {
    let bytes = std::fs::read(system_font_path()?).ok()?;
    parse_kr_face(&bytes)
}

/// Parse the KR face of collection `bytes`, falling back to face 0
/// when the KR index does not resolve (or carries no Hangul).
fn parse_kr_face(bytes: &[u8]) -> Option<RasterFont> {
    match RasterFont::from_bytes_at_face(bytes, KR_FACE_INDEX) {
        Some(font) if font.has_glyph('\u{AC00}') => Some(font),
        _ => RasterFont::from_bytes(bytes),
    }
}

/// The collection path to load: the preferred file first, then any
/// `NotoSansCJK-*.ttc` in [`FONT_DIR`], sorted by name.
#[must_use]
pub fn system_font_path() -> Option<PathBuf> {
    let preferred = PathBuf::from(FONT_DIR).join(FONT_FILENAME);
    if preferred.is_file() {
        return Some(preferred);
    }
    let mut names: Vec<String> = std::fs::read_dir(FONT_DIR)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("NotoSansCJK-") && name.ends_with(".ttc"))
        .collect();
    names.sort();
    names
        .into_iter()
        .next()
        .map(|name| PathBuf::from(FONT_DIR).join(name))
}

/// `H` cap height as an em fraction at a probe scale; `0.7` (close
/// to most sans caps) when the face lacks the glyph or outline.
#[must_use]
fn cap_height_em(face: &FontArc) -> f32 {
    const PROBE_PX_PER_EM: f32 = 100.0;
    let glyph = face
        .glyph_id('H')
        .with_scale(PxScale::from(PROBE_PX_PER_EM));
    match face.outline_glyph(glyph) {
        Some(outlined) if outlined.px_bounds().height() > 0.0 => {
            outlined.px_bounds().height() / PROBE_PX_PER_EM
        }
        _ => 0.7,
    }
}

/// One rasterized glyph: coverage bytes (`0..=255`, one per pixel,
/// row-major) plus the placement of the mask origin relative to
/// the baseline position it was rasterized at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mask {
    /// Mask width in pixels.
    pub width: u32,
    /// Mask height in pixels.
    pub height: u32,
    /// Pixels from the baseline position to the mask's left edge.
    pub offset_x: i32,
    /// Pixels from the baseline position to the mask's top edge
    /// (negative above the baseline).
    pub offset_y: i32,
    /// Coverage bytes, row-major, `width * height` entries.
    pub coverage: Vec<u8>,
}

impl Mask {
    /// Lit-pixel count (coverage above the half-ink threshold).
    #[must_use]
    pub fn lit_pixels(&self) -> usize {
        self.coverage.iter().filter(|it| **it >= 128).count()
    }
}

/// Rasterize one character at `px_scale` px/em; `None` for
/// unsupported characters (notdef) or outline-less glyphs.
#[must_use]
pub fn rasterize(font: &RasterFont, character: char, px_scale: f32) -> Option<Mask> {
    let scaled = scaled_font(font, px_scale);
    let id = scaled.glyph_id(character);
    if id.0 == 0 {
        return None;
    }
    rasterize_glyph(font, id, scaled)
}

/// Rasterize one glyph id at its scaled size, at the origin.
fn rasterize_glyph(font: &RasterFont, id: GlyphId, scaled: PxScaleFont<&FontArc>) -> Option<Mask> {
    let glyph = id.with_scale(scaled.scale);
    let outlined = font.face.outline_glyph(glyph)?;
    let bounds = outlined.px_bounds();
    let width = non_negative(bounds.width())?;
    let height = non_negative(bounds.height())?;
    let mut coverage = vec![0_u8; (width * height) as usize];
    outlined.draw(|column, row, value| {
        let index = (usize::try_from(row).unwrap_or(0) * width as usize)
            .saturating_add(usize::try_from(column).unwrap_or(0));
        if let Some(cell) = coverage.get_mut(index) {
            *cell = coverage_byte(value);
        }
    });
    Some(Mask {
        width,
        height,
        offset_x: px_i32(bounds.min.x),
        offset_y: px_i32(bounds.min.y),
        coverage,
    })
}

/// Round a glyph metric to pixels: NaN becomes 0, everything else
/// saturates. Float-to-int `as` is total in Rust, the defined
/// tool here.
fn px_i32(value: f32) -> i32 {
    if value.is_nan() {
        0
    } else {
        value.round() as i32
    }
}

/// A non-negative pixel extent (`u32`), or `None` when the float
/// extent is negative or non-finite.
fn non_negative(extent: f32) -> Option<u32> {
    if extent.is_finite() && extent >= 0.0 {
        Some(extent.round() as u32)
    } else {
        None
    }
}

/// Quantize rasterizer coverage (`0.0..=1.0`) to a byte.
#[must_use]
fn coverage_byte(coverage: f32) -> u8 {
    coverage.clamp(0.0, 1.0).mul_add(255.0, 0.5) as u8
}

/// Scaled font view at `px_scale` pixels per em.
fn scaled_font(font: &RasterFont, px_scale: f32) -> PxScaleFont<&FontArc> {
    font.face.as_scaled(PxScale::from(px_scale))
}

/// Scaled advance of one glyph id (notdef takes the space width,
/// so unsupported characters still advance layout).
fn advance_of(scaled: &PxScaleFont<&FontArc>, id: GlyphId) -> f32 {
    if id.0 == 0 {
        scaled.h_advance(scaled.glyph_id(' '))
    } else {
        scaled.h_advance(id)
    }
}

/// Pixel advance of the widest row of `text` with `font` at
/// `px_scale` px/em.
#[must_use]
pub fn measure_text(font: &RasterFont, text: &str, px_scale: f32) -> f32 {
    let scaled = scaled_font(font, px_scale);
    widest_row(text, |character| {
        advance_of(&scaled, scaled.glyph_id(character))
    })
}

/// Widest advance between explicit line breaks.
fn widest_row(text: &str, advance: impl Fn(char) -> f32) -> f32 {
    let mut row = 0.0_f32;
    let mut widest = 0.0_f32;
    for character in text.chars() {
        if character == '\n' {
            widest = widest.max(row);
            row = 0.0;
        } else {
            row += advance(character);
        }
    }
    widest.max(row)
}

/// Text used by the font-absent stand-in layout: every character is
/// preserved as written (the exe painter passes raw bytes to
/// `TextOutA` without `?` substitution; fresh
/// `ev_47e3cda706ae2a298c7ef4f0a4433f82d1acc88cb6384bf984d9da67ec776ae3`).
#[must_use]
pub fn stand_in_text(text: &str) -> String {
    text.to_string()
}

/// Pixel advance of `text` under the ASCII stand-in (fixed
/// [`ASCII_ADVANCE_EM`] advance per character).
#[must_use]
pub fn measure_text_stand_in(text: &str, px_scale: f32) -> f32 {
    widest_row(text, |_| ASCII_ADVANCE_EM * px_scale)
}

/// An RGBA8 image that [`draw_text`] paints into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// RGBA bytes, row-major, `width * height * 4` entries.
    pub rgba: Vec<u8>,
}

impl Image {
    /// A blank (transparent-black) image of `width` by `height`.
    #[must_use]
    pub fn blank(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            rgba: vec![0; (width * height * 4) as usize],
        }
    }

    /// Paint one coverage cell with `color`, blended over the
    /// existing bytes. Coordinates outside the image clip away.
    fn paint(&mut self, x: i32, y: i32, coverage: u8, color: [u8; 4]) {
        if coverage == 0 {
            return;
        }
        let (Some(column), Some(row)) = (usize::try_from(x).ok(), usize::try_from(y).ok()) else {
            return;
        };
        if column >= self.width as usize || row >= self.height as usize {
            return;
        }
        let at = (row * self.width as usize + column) * 4;
        blend_rgba(&mut self.rgba[at..at + 4], color, coverage);
    }
}

/// Blend `coverage`-weighted `color` over one RGBA cell.
fn blend_rgba(cell: &mut [u8], color: [u8; 4], coverage: u8) {
    let weight = usize::from(coverage);
    for index in 0..4 {
        let ink = usize::from(color[index]);
        let back = usize::from(cell[index]);
        cell[index] = ((ink * weight + back * (255 - weight)) / 255) as u8;
    }
}

/// Draw `text` with `font` on `image` at `(x, y)` (left/top
/// anchored, like `TextOutA` origins in `docs/gdi-text.md`) at
/// `px_scale` px/em. An embedded `\n` starts a new row at `x`;
/// returns the x edge after the last glyph of the final row.
/// With `font = None` the ASCII stand-in paints fixed cells so
/// layout survives without the system face.
pub fn draw_text(
    image: &mut Image,
    font: Option<&RasterFont>,
    x: i32,
    y: i32,
    text: &str,
    color: [u8; 4],
    px_scale: f32,
) -> i32 {
    match font {
        Some(font) => draw_shaped_text(image, font, x, y, text, color, px_scale),
        None => draw_stand_in_text(image, x, y, text, color, px_scale),
    }
}

/// Draw `cp949_bytes` (decoded lossily when malformed) with
/// [`draw_text`].
pub fn draw_text_cp949(
    image: &mut Image,
    font: Option<&RasterFont>,
    x: i32,
    y: i32,
    cp949_bytes: &[u8],
    color: [u8; 4],
    px_scale: f32,
) -> i32 {
    let text = crate::decode::decode_cp949_lossy(cp949_bytes);
    draw_text(image, font, x, y, &text, color, px_scale)
}

/// Draw shaped text: each glyph rasterized at the running cursor,
/// cap top pinned to the cell top.
fn draw_shaped_text(
    image: &mut Image,
    font: &RasterFont,
    x: i32,
    y: i32,
    text: &str,
    color: [u8; 4],
    px_scale: f32,
) -> i32 {
    let scaled = scaled_font(font, px_scale);
    let mut baseline = y as f32 + font.cap_height_em * px_scale;
    let mut cursor = x as f32;
    for character in text.chars() {
        if character == '\n' {
            cursor = x as f32;
            baseline += NEWLINE_STEP_EM * px_scale;
            continue;
        }
        let id = scaled.glyph_id(character);
        paint_mask_at(image, font, id, scaled.scale, cursor, baseline, color);
        cursor += advance_of(&scaled, id);
    }
    px_i32(cursor)
}

/// Paint glyph `id`'s mask with its origin at `(cursor, baseline)`.
fn paint_mask_at(
    image: &mut Image,
    font: &RasterFont,
    id: GlyphId,
    scale: PxScale,
    cursor: f32,
    baseline: f32,
    color: [u8; 4],
) {
    let glyph = id.with_scale_and_position(scale, ab_glyph::point(cursor, baseline));
    let Some(outlined) = font.face.outline_glyph(glyph) else {
        return;
    };
    let bounds = outlined.px_bounds();
    let left = px_i32(bounds.min.x);
    let top = px_i32(bounds.min.y);
    outlined.draw(|column, row, value| {
        image.paint(
            left.saturating_add(px_i32(column as f32)),
            top.saturating_add(px_i32(row as f32)),
            coverage_byte(value),
            color,
        );
    });
}

/// Draw the font-absent stand-in: one fixed cell per character of
/// [`stand_in_text`], filled where the character stands in for
/// visible ink and blank for the space cell.
fn draw_stand_in_text(
    image: &mut Image,
    x: i32,
    y: i32,
    text: &str,
    color: [u8; 4],
    px_scale: f32,
) -> i32 {
    let advance = (ASCII_ADVANCE_EM * px_scale).round() as i32;
    let height = px_i32(px_scale);
    let line_step = px_i32(NEWLINE_STEP_EM * px_scale);
    let mut cursor = x;
    let mut row_top = y;
    for character in stand_in_text(text).chars() {
        if character == '\n' {
            cursor = x;
            row_top = row_top.saturating_add(line_step);
            continue;
        }
        if character != ' ' {
            paint_stand_in_cell(image, cursor, row_top, advance, height, color);
        }
        cursor = cursor.saturating_add(advance);
    }
    cursor
}

/// Paint one stand-in cell: an ink border around a blank interior.
fn paint_stand_in_cell(image: &mut Image, x: i32, y: i32, width: i32, height: i32, color: [u8; 4]) {
    for row in 0..height {
        for column in 0..width {
            if row == 0 || column == 0 || row == height - 1 || column == width - 1 {
                image.paint(x + column, y + row, u8::MAX, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The system face, or `None` when this machine has no Noto
    /// Sans CJK collection (font-dependent scenarios skip).
    fn system_face() -> Option<&'static RasterFont> {
        system_font()
    }

    /// Lit (non-blank) pixel count of an image.
    fn lit_image_pixels(image: &Image) -> usize {
        image
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|cell| **cell != [0, 0, 0, 0])
            .count()
    }

    /// OPEN DEVIATION (ab_glyph TrueType/TTC parser validation, not an exe code path).
    /// The exe never parses font files: `FUN_004e47a0` (VA `0x4e47a0`, file `0xe47a0`) creates
    /// `Trebuchet MS`/`Arial`/`굴림체` via `FUN_0041c860(..., 400)` (`CreateFontA`), and text painters
    /// call GDI `TextOutA` (`FUN_0042c4c0`, file `0x2c4c0`)
    /// (ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826).
    /// Live chain: `main.rs::run_play` -> `paint_cp949_into_rect` -> `system_font` ->
    /// `load_system_font` -> `parse_kr_face` -> `RasterFont::from_bytes`/`from_bytes_at_face`.
    /// seam: pure parser input validation on synthetic bytes.
    /// next evidence step: decompile `FUN_0041c860` to pin what the exe does when `CreateFontA`
    /// fails (stock-font fallback vs NULL), for font-failure parity #916.
    #[test]
    fn garbage_bytes_are_not_a_font() {
        assert!(RasterFont::from_bytes(&[]).is_none());
        assert!(RasterFont::from_bytes(&[0x00, 0x01, 0x02, 0x03]).is_none());
        assert!(RasterFont::from_bytes_at_face(&[0x00; 64], 99).is_none());
    }

    #[test]
    fn stand_in_text_preserves_non_ascii_without_question_marks() {
        // Fresh read of FUN_0042c4c0 (ev_47e3cda706ae2a298c7ef4f0a4433f82d1acc88cb6384bf984d9da67ec776ae3):
        // the plain painter passes the raw NUL-terminated bytes to
        // TextOutA with _strlen and never maps non-ASCII to `?`. Our
        // font-absent layout therefore keeps every character as-is
        // (one stand-in cell each) and only substitutes glyph ink.
        assert_eq!(stand_in_text("Lv.43 한글"), "Lv.43 한글");
        assert_eq!(stand_in_text("한글"), "한글");
        assert_eq!(stand_in_text("abc XYZ 09"), "abc XYZ 09");
        assert_eq!(stand_in_text(""), "");
    }

    /// OPEN DEVIATION (synthetic hollow-box stand-in cells and `0.6` em advance are our fallback).
    /// Fresh reads: exe `FUN_0042c4c0` paints raw bytes with GDI `TextOutA`
    /// (`ev_47e3cda706ae2a298c7ef4f0a4433f82d1acc88cb6384bf984d9da67ec776ae3`), never box
    /// cells; fonts come from `FUN_0041c860` (`FUN_004e47a0` tables), whose creator
    /// `FUN_0041c620` retries `CreateFontA` with Gulimche and returns error 1 if both fail
    /// (`ev_67fd0c9a2ad94715a28190aa557116856ba77c0fd9d4de7c8759910d9d7ad555`), with no
    /// hollow-box glyph fallback. Our box cells are an owner-approved font-absent policy, not
    /// exe behavior.
    /// Live chain: `main.rs::run_play` -> `paint_cp949_into_rect` -> `paint_text_into_rect`
    /// -> `draw_text(None, ...)` (`system_font()` absent) -> `draw_stand_in_text`.
    /// Policy note: the fallback keeps one cell per character and blanks the space cell;
    /// next evidence step is a rendered diff of a non-ASCII caption with the system face
    /// hidden versus a 7.55 frame, or an ADR fixing the stand-in cell metrics (#916).
    #[test]
    fn absent_font_draws_the_ascii_stand_in_cells() {
        let mut image = Image::blank(64, 32);
        let end = draw_text(&mut image, None, 2, 2, "한글", [255, 255, 255, 255], 16.0);
        assert!(end > 2, "stand-in layout must advance");
        assert!(lit_image_pixels(&image) > 0, "stand-in cells must paint");
        // Spaces stay blank cells (no ink, same advance).
        let mut spaced = Image::blank(64, 32);
        let spaced_end = draw_text(&mut spaced, None, 2, 2, " ", [255, 255, 255, 255], 16.0);
        assert_eq!(spaced_end, 2 + (ASCII_ADVANCE_EM * 16.0).round() as i32);
        assert_eq!(lit_image_pixels(&spaced), 0, "space paints nothing");
    }

    /// OPEN DEVIATION (`ASCII_ADVANCE_EM = 0.6` fixed advance is our stand-in metric).
    /// Fresh reads: exe font cells are GDI-measured from `'A'` via
    /// `GetTextExtentPoint32A` (`FUN_0041c7e0`, cached at descriptor `+0x124`/`+0x128`;
    /// `ev_67fd0c9a2ad94715a28190aa557116856ba77c0fd9d4de7c8759910d9d7ad555`), and the fit
    /// painter measures the whole string with `GetTextExtentPoint32A` (`FUN_0042c360`,
    /// `ev_47e3cda706ae2a298c7ef4f0a4433f82d1acc88cb6384bf984d9da67ec776ae3`); the font table
    /// slots are Trebuchet MS 27x65 / Arial 7x14 / Gulimche 6x12 weight 400 (`FUN_004e47a0`,
    /// same batch). No 0.6-em constant exists in the exe.
    /// Live chain: `main.rs::run_play` -> text paint -> `cp949_text_width_at_scale` (`paint.rs:2923`)
    /// or `cp949_width_at_scale` (`paint.rs:3209`) -> `measure_text_stand_in` when `system_font()` is `None`.
    /// Policy note: the 0.6-em stand-in advance stays our fallback only; next evidence step is
    /// a rendered diff plus ADR for the stand-in metrics (#916).
    #[test]
    fn stand_in_measure_counts_every_character() {
        assert_eq!(measure_text_stand_in("한글", 10.0), 2.0 * 0.6 * 10.0);
        assert_eq!(measure_text_stand_in("", 10.0), 0.0);
    }

    /// OPEN DEVIATION (`\n` row break with `NEWLINE_STEP_EM = 1.0` is our layout contract).
    /// Fresh read of `FUN_0042c4c0` (VA `0x42c4c0`, file `0x2c4c0`): it calls `TextOutA` once
    /// with `_strlen` bytes and has NO LF-to-new-row loop
    /// (ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826). Our shell does
    /// split CP949 strings on `\n` (`paint_text_into_rect` at `paint.rs:3352` also splits rows),
    /// so the row-start behavior is our multiline layout seam, not `TextOutA` behavior.
    /// Live chain: `main.rs::run_play` -> `paint_cp949_into_rect` -> `paint_text_into_rect`
    /// -> `draw_text(None, ...)` -> `draw_stand_in_text` (`\n` row advance).
    /// next evidence step: trace which exe dialog painters use `DrawTextA` (IAT `0x63f468`) with
    /// `DT_*` flags on `RELAY_DOWN_MESSAGE_CP949` to pin real row height (#916).
    #[test]
    fn newline_starts_a_new_row_without_the_system_face() {
        let mut image = Image::blank(64, 40);
        draw_text(&mut image, None, 2, 2, "AB\nCD", [255, 255, 255, 255], 10.0);
        let lit_in_rows = |from: usize, to: usize| -> usize {
            let stride = image.width as usize * 4;
            (from..to.min(image.height as usize))
                .flat_map(|row| {
                    image.rgba[row * stride..(row + 1) * stride]
                        .as_chunks::<4>()
                        .0
                })
                .filter(|cell| cell[3] != 0)
                .count()
        };
        assert!(
            lit_in_rows(12, 22) > 0,
            "the second line must paint below the first"
        );
    }

    /// OPEN DEVIATION (widest-row measure + `0.6` em advance are our stand-in layout rule).
    /// Fresh read of `FUN_0042c360` (`ev_47e3cda706ae2a298c7ef4f0a4433f82d1acc88cb6384bf984d9da67ec776ae3`):
    /// the exe fit painter measures the whole string once with `GetTextExtentPoint32A` and
    /// picks `FUN_0042c650` (`DrawTextA`) with flag `0x10` (`DT_WORDBREAK`) when the width
    /// exceeds the rect, else the plain `TextOutA` painter. It has no per-line widest-row
    /// measure; that rule belongs to our multiline box fitter (`paint_text_into_rect` row
    /// split at `paint.rs:3352`).
    /// Live chain: `main.rs::run_play` -> text paint -> `cp949_text_width_at_scale` /
    /// `cp949_width_at_scale` -> `measure_text_stand_in` -> `widest_row` (font absent).
    /// Policy note: widest-row is our fitter policy; next evidence step is a rendered diff of
    /// a multi-line relay/billing notice against the 7.55 frame and an ADR for the fitter (#916).
    #[test]
    fn stand_in_measure_uses_the_widest_line_for_multiline_text() {
        assert_eq!(
            measure_text_stand_in("AB\nLONG", 10.0),
            measure_text_stand_in("LONG", 10.0)
        );
    }

    /// OPEN DEVIATION (tests equality of our two stand-in helpers, not exe pixels).
    /// `draw_text_cp949` uses `decode_cp949_lossy` (WHATWG `euc-kr`, replaces bad bytes with
    /// U+FFFD) whereas exe `FUN_00406360` calls `MultiByteToWideChar(0x3b5, 8, ...)` then
    /// `WideCharToMultiByte` without checking the return value
    /// (ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30), and draws via
    /// `TextOutA` (`FUN_0042c4c0`, ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826).
    /// seam: `draw_text_cp949` has test callers only (production `paint_cp949_into_rect` decodes
    /// with `decode_cp949_lossy` then calls `draw_text`); also checks `end == plain_end` against
    /// code, but both sides advance `2 * round(0.6 * 16)` for two stand-in cells.
    /// next evidence step: add a caller-chain or direct glyph assertion for the stand-in cells'
    /// positions (x offsets) and compare `paint_cp949_into_rect` rendered output to the 7.55 frame (#916).
    #[test]
    fn cp949_draw_without_font_reaches_the_stand_in() {
        let mut image = Image::blank(64, 32);
        let end = draw_text_cp949(
            &mut image,
            None,
            2,
            2,
            &[0xC7, 0xD1, 0xB1, 0xDB],
            [255, 255, 255, 255],
            16.0,
        );
        let mut plain = Image::blank(64, 32);
        let plain_end = draw_text(&mut plain, None, 2, 2, "한글", [255, 255, 255, 255], 16.0);
        assert_eq!(end, plain_end);
        assert_eq!(lit_image_pixels(&image), lit_image_pixels(&plain));
    }

    /// OPEN DEVIATION (owner-approved modern ab_glyph rasterizer, not exe GDI font output).
    /// Owner ruling in `docs/gdi-text.md` replaces GDI rasterization with ab_glyph + OFL Noto
    /// Sans CJK; exe itself rasterizes `Trebuchet MS`/`Arial`/`굴림체` through `TextOutA` (`FUN_0042c4c0`,
    /// file `0x2c4c0`; font ctors in `FUN_004e47a0`, file `0xe47a0`, weight `400`)
    /// (ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826). Notdef `0`
    /// convention and glyph outline metrics come from ab_glyph/Noto, not OTwo.exe.
    /// Live chain: `main.rs::run_play` -> `paint_cp949_into_rect` -> `paint_text_into_rect`
    /// -> `system_font()` -> `draw_text(Some(font), ...)` (rasterization seam tested here).
    /// next evidence step: run `scripts/check-rendered-compare.py` on a Latin+Hangul caption
    /// region against a 7.55 reference frame to gate perceived placement/ink parity (#916).
    #[test]
    fn system_face_rasterizes_latin_and_hangul_when_present() {
        let Some(font) = system_face() else {
            return;
        };
        assert!(font.has_glyph('A'));
        assert!(font.has_glyph('한'));
        // U+10FFFF is unassigned in every font (notdef wherever it lands).
        assert!(!font.has_glyph('\u{10FFFF}'));
        let latin = rasterize(font, 'A', 32.0).unwrap();
        assert!(latin.lit_pixels() > 20, "A must rasterize ink");
        let hangul = rasterize(font, '한', 32.0).unwrap();
        assert!(hangul.lit_pixels() > 20, "한 must rasterize ink");
        assert_ne!(rasterize(font, '한', 32.0), rasterize(font, '글', 32.0));
    }

    /// OPEN DEVIATION (ab_glyph shaped advance/cap-height baseline is our approved port layout).
    /// Exe draws via `TextOutA` on a page DC (`FUN_0042c4c0`, VA `0x42c4c0`, file `0x2c4c0`) and
    /// outlines/halos via offset `TextOutA` loops (`FUN_0042c730`, file `0x2c730`), not our
    /// cap-height top anchor or single-pass ab_glyph advance
    /// (ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826). Note the test's
    /// The expected edge is computed directly from the parsed face's scaled h_advance
    /// (not through the production `advance_of`/`measure_text` helpers), so a changed
    /// advance path goes red; glyph outlines and advances still belong to the owner-approved
    /// ab_glyph + OFL face substitution, not GDI.
    /// Live chain: `main.rs::run_play` -> `paint_cp949_into_rect` -> `paint_text_into_rect` -> `draw_text`.
    /// Policy note: next evidence step is a rendered diff of caption advance/right edge
    /// against 7.55 `GetTextExtentPoint32A` output (`scripts/check-rendered-compare.py`, #916).
    #[test]
    fn system_face_draws_shaped_text_when_present() {
        let Some(font) = system_face() else {
            return;
        };
        let mut image = Image::blank(128, 64);
        let end = draw_text(
            &mut image,
            Some(font),
            4,
            4,
            "한글 OK",
            [255, 255, 255, 255],
            32.0,
        );
        assert!(end > 4, "shaped layout must advance");
        assert!(lit_image_pixels(&image) > 100, "shaped text must paint ink");
        let scaled = font.face().as_scaled(PxScale::from(32.0));
        let expected: f32 = "한글 OK"
            .chars()
            .map(|character| {
                let id = scaled.glyph_id(character);
                scaled.h_advance(id)
            })
            .sum();
        assert_eq!(end - 4, px_i32(expected));
    }

    /// OPEN DEVIATION (checks our CP949 decode + draw pipeline agrees with itself).
    /// `draw_text_cp949` calls `decode_cp949_lossy` (`C7D1 B1DB` -> `한글` in WHATWG `euc-kr`,
    /// matching CP949 codepage `0x3b5` used by `FUN_00406360` at file `0x639a`) and then calls
    /// the exact `draw_text` function the test passes on the right-hand side
    /// (ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30). Exe `TextOutA`
    /// output on GDI fonts is not the oracle here
    /// (ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826).
    /// seam: `draw_text_cp949` boundary helper (test callers only); production chain is
    /// `paint_cp949_into_rect` -> `decode_cp949_lossy` -> `draw_text`.
    /// next evidence step: compare a CP949 caption drawn through `paint_cp949_into_rect` with
    /// the 7.55 rendered frame via `scripts/check-rendered-compare.py` (#916).
    #[test]
    fn system_face_cp949_draw_matches_decoded_draw_when_present() {
        let Some(font) = system_face() else {
            return;
        };
        let mut cp949 = Image::blank(128, 64);
        let cp949_end = draw_text_cp949(
            &mut cp949,
            Some(font),
            4,
            4,
            &[0xC7, 0xD1, 0xB1, 0xDB],
            [255, 255, 255, 255],
            32.0,
        );
        let mut text = Image::blank(128, 64);
        let text_end = draw_text(
            &mut text,
            Some(font),
            4,
            4,
            "한글",
            [255, 255, 255, 255],
            32.0,
        );
        assert_eq!(cp949_end, text_end);
        assert_eq!(cp949.rgba, text.rgba);
    }

    /// OPEN DEVIATION (software RGBA buffer bounds clipping is our canvas contract).
    /// `Image::paint` drops pixels outside `0..width`/`0..height` (`font.rs` `Image::paint`);
    /// the test asserts only `lit_image_pixels > 0` after drawing twice partially off-canvas.
    /// Exe clips at the DirectDraw page DC in GDI (`FUN_0042c0a0` DC getter called by
    /// `FUN_0042c4c0` at VA `0x42c4c0`, file `0x2c4c0`,
    /// ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826), not `Image::paint`.
    /// Live chain: `main.rs::run_play` -> `paint_cp949_into_rect` -> `paint_text_into_rect`
    /// -> `draw_text` -> `paint_mask_at` -> `Image::paint`.
    /// next evidence step: assert exact expected lit-pixel set for one clipped glyph and run a
    /// rendered diff of a caption clipped by its cell rect against 7.55 (#916).
    /// CONFIRMED for the surface-bounds clip rule: exe `FUN_0042c4c0`
    /// draws through the page DC returned by `FUN_0042c0a0` (fresh batch
    /// ev_47e3cda706ae2a298c7ef4f0a4433f82d1acc88cb6384bf984d9da67ec776ae3:
    /// page-vtable +0x44 GetDC on the surface backed by the page), so GDI
    /// clips every TextOutA pixel to the surface rectangle. Our software
    /// canvas drops out-of-bounds pixels in `Image::paint`; this test pins
    /// the exact clipped image against an unclipped reference render on
    /// both left/top and right/bottom edges plus the fully-outside case.
    /// Live chain: `main.rs::run_play` -> `paint_cp949_into_rect` ->
    /// `paint_text_into_rect` -> `draw_text` -> `paint_mask_at` ->
    /// `Image::paint`.
    #[test]
    fn shaped_text_clips_at_image_edges() {
        let Some(font) = system_face() else {
            return;
        };
        const REF_X: usize = 32;
        const REF_Y: usize = 32;
        let mut reference = Image::blank(128, 96);
        draw_text(
            &mut reference,
            Some(font),
            REF_X as i32,
            REF_Y as i32,
            "한글",
            [255, 255, 255, 255],
            32.0,
        );
        assert!(lit_image_pixels(&reference) > 0, "reference must paint");
        // Fully outside the canvas: no pixel may land.
        let mut outside = Image::blank(16, 16);
        draw_text(
            &mut outside,
            Some(font),
            -64,
            -64,
            "한글",
            [255, 255, 255, 255],
            32.0,
        );
        assert_eq!(lit_image_pixels(&outside), 0, "outside draws nothing");
        // Left/top overflow at (-8,-8): canvas pixel (i,j) must equal
        // reference pixel (i+8,j+8).
        let mut top_left = Image::blank(16, 16);
        draw_text(
            &mut top_left,
            Some(font),
            -8,
            -8,
            "한글",
            [255, 255, 255, 255],
            32.0,
        );
        for row in 0..16usize {
            for column in 0..16usize {
                let got = pixel(&top_left, column, row);
                let want = pixel(&reference, REF_X + column + 8, REF_Y + row + 8);
                assert_eq!(got, want, "top-left clip at ({column},{row})");
            }
        }
        // Right/bottom overflow at (8,8): canvas pixel (i,j) for i,j >= 8
        // equals reference (i-8,j-8); pixels outside the draw are blank.
        let mut bottom_right = Image::blank(16, 16);
        draw_text(
            &mut bottom_right,
            Some(font),
            8,
            8,
            "한글",
            [255, 255, 255, 255],
            32.0,
        );
        for row in 0..16usize {
            for column in 0..16usize {
                let got = pixel(&bottom_right, column, row);
                let want = pixel(&reference, REF_X + column - 8, REF_Y + row - 8);
                assert_eq!(got, want, "bottom-right clip at ({column},{row})");
            }
        }
    }

    /// One RGBA pixel of an [`Image`].
    fn pixel(image: &Image, x: usize, y: usize) -> [u8; 4] {
        let at = (y * image.width as usize + x) * 4;
        image.rgba[at..at + 4].try_into().expect("four bytes")
    }
}
