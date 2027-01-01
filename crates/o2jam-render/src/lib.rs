//! `o2jam-render` — software sprite compositor for the game client.
//!
//! Pure pixel math, no GPU: RGB555 sprites (see `o2jam-file`) blit
//! into XRGB8888 frames that a backend (later: wgpu) uploads.
//! Everything here is headless-testable with synthetic pixels. Text
//! rasterizes through the embedded TTF in [`font`], with the bitmap
//! faces here as the missing-font fallback.

pub mod font;
pub mod png;

/// Expand one little-endian RGB555 pixel to 24-bit RGB (direct 15bpp
/// expansion). OPEN: the exe's 16bpp upload path converts every word to
/// 565 first (`FUN_0042a970`, VA `0x42a970`, file `0x2a970`, ev
/// `ev_bfe617d846d7e051fdf455597a3e7cabbee35069d8afa17406fdf0741b465ea0`),
/// while the 15bpp path copies raw 555; the port composes in 888 with the
/// 15bpp expansion pending a rendered-oracle depth decision.
#[must_use]
pub const fn expand_rgb555(pixel: u16) -> (u8, u8, u8) {
    let r = ((pixel >> 10) & 31) as u8;
    let g = ((pixel >> 5) & 31) as u8;
    let b = (pixel & 31) as u8;
    (
        (r << 3) | (r >> 2),
        (g << 3) | (g >> 2),
        (b << 3) | (b >> 2),
    )
}

/// Pack 8-bit RGB into an XRGB8888 framebuffer word.
#[must_use]
pub const fn pack_xrgb(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

/// Mutable XRGB8888 framebuffer view.
pub struct Frame<'a> {
    /// Row-major pixels, `w * h` long.
    pub buf: &'a mut [u32],
    /// Width in pixels.
    pub w: usize,
    /// Height in pixels.
    pub h: usize,
}

/// Integer rectangle (position + size).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    /// Left edge (may be negative = off-frame).
    pub x: i32,
    /// Top edge (may be negative = off-frame).
    pub y: i32,
    /// Width in pixels.
    pub w: u32,
    /// Height in pixels.
    pub h: u32,
}

/// RGB555 sprite view: row-major pixels with a per-row stride.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sprite<'a> {
    /// Raw little-endian RGB555 words.
    pub pixels: &'a [u16],
    /// Visible width in pixels.
    pub w: usize,
    /// Visible height in pixels.
    pub h: usize,
    /// Words per row (>= `w`; NPOT rows may pad).
    pub stride: usize,
}

/// Clamp a rect to a `w * h` frame; `None` when fully off-frame.
fn clip(rect: &Rect, w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    let x0 = rect.x.max(0) as usize;
    let y0 = rect.y.max(0) as usize;
    let x1 = (i64::from(rect.x) + i64::from(rect.w)).min(w as i64).max(0) as usize;
    let y1 = (i64::from(rect.y) + i64::from(rect.h)).min(h as i64).max(0) as usize;
    (x0 < x1 && y0 < y1).then_some((x0, y0, x1, y1))
}

/// Fill a clipped rectangle with a solid color.
pub fn fill_rect(frame: &mut Frame<'_>, rect: &Rect, color: u32) {
    if frame.buf.len() < frame.w * frame.h {
        return;
    }
    let Some((x0, y0, x1, y1)) = clip(rect, frame.w, frame.h) else {
        return;
    };
    let w = frame.w;
    for row in &mut frame.buf[y0 * w..y1 * w].chunks_exact_mut(w) {
        row[x0..x1].fill(color);
    }
}

/// Owned raw RGB555 image: the blittable form of one sprite-55 body
/// (see `o2jam-file`). Words are native-endian decoded from the
/// little-endian container bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rgb555Image {
    /// Width in pixels.
    pub w: usize,
    /// Height in pixels.
    pub h: usize,
    /// Row-major pixels, `w * h` long.
    pub words: Vec<u16>,
}

impl Rgb555Image {
    /// Decode `w*h` little-endian pixels; `None` on size mismatch.
    #[must_use]
    pub fn decode(bytes: &[u8], w: usize, h: usize) -> Option<Self> {
        if bytes.len() != w * h * 2 {
            return None;
        }
        let (chunks, _) = bytes.as_chunks::<2>();
        let words = chunks
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        Some(Self { w, h, words })
    }

    /// Borrow as a blit-ready sprite (dense stride).
    #[must_use]
    pub fn view(&self) -> Sprite<'_> {
        Sprite {
            pixels: &self.words,
            w: self.w,
            h: self.h,
            stride: self.w,
        }
    }
}

/// Nearest-neighbor source coordinate for one destination coordinate.
fn stretch_index(dst: usize, dst_len: usize, src_len: usize) -> usize {
    dst * src_len / dst_len
}

/// Stretch `src` (`src_w` x `src_h`) over `dst` (`dst_w` x `dst_h`).
pub fn stretch_blit(
    dst: &mut [u32],
    dst_w: usize,
    dst_h: usize,
    src: &[u32],
    src_w: usize,
    src_h: usize,
) {
    if dst_w == 0 || dst_h == 0 || src_w == 0 || src_h == 0 {
        return;
    }
    if dst.len() < dst_w * dst_h || src.len() < src_w * src_h {
        return;
    }
    for y in 0..dst_h {
        for x in 0..dst_w {
            dst[y * dst_w + x] =
                src[stretch_index(y, dst_h, src_h) * src_w + stretch_index(x, dst_w, src_w)];
        }
    }
}

/// Blit a sprite at `(dx, dy)`, skipping `colorkey` pixels when set
/// (the sprite's u16 key field, compared after decode). A stored key of
/// `0` means no colorkey in 7.55, so black pixels stay opaque. Output
/// clips to the frame.
pub fn blit_rgb555(
    frame: &mut Frame<'_>,
    sprite: &Sprite<'_>,
    dx: i32,
    dy: i32,
    colorkey: Option<u16>,
) {
    blit_rgb555_clipped(frame, sprite, dx, dy, colorkey, None);
}

/// Blit a sprite, additionally dropping pixels outside `clip`.
/// Skill-ring curtains (hidden/sudden/dark) render notes through the
/// spans from [`visible_spans`]; pass `None` for an uncurtained blit.
pub fn blit_rgb555_clipped(
    frame: &mut Frame<'_>,
    sprite: &Sprite<'_>,
    dx: i32,
    dy: i32,
    colorkey: Option<u16>,
    clip: Option<&Rect>,
) {
    if sprite.stride == 0
        || frame.buf.len() < frame.w * frame.h
        || sprite.pixels.len() < sprite.stride * sprite.h
    {
        return;
    }
    let key = colorkey.and_then(transparent_rgb);
    for row in 0..sprite.h {
        let dest_y = dy + row as i32;
        if dest_y < 0 || dest_y >= frame.h as i32 || is_clipped_y(clip, dest_y) {
            continue;
        }
        for col in 0..sprite.w {
            let dest_x = dx + col as i32;
            if dest_x < 0 || dest_x >= frame.w as i32 || is_clipped_x(clip, dest_x) {
                continue;
            }
            let rgb = decoded_xrgb(sprite.pixels[row * sprite.stride + col]);
            if key == Some(rgb) {
                continue;
            }
            frame.buf[dest_y as usize * frame.w + dest_x as usize] = rgb;
        }
    }
}

/// Blit a sprite through the exe's layer-3 half-average kernel
/// (`FUN_00421690`, VA `0x421690`, file `0x21690`): every covered
/// pixel becomes `blend_half_average_565(word, dst)` — the masked
/// 50/50 average in display space, never an opaque copy and never a
/// colour-key skip. `covered` carries the source row-group span
/// membership (`None` = every pixel covered, the flat-body case);
/// uncovered pixels leave the frame untouched. `zero_alias` names
/// the stored word that stands for the exe's zero source word (the
/// prefixed zero-key alias), so those pixels average from black
/// exactly as the stored zero words do in the exe; `None` averages
/// every stored word as itself. Output clips to the frame.
pub fn blit_rgb555_half_average(
    frame: &mut Frame<'_>,
    sprite: &Sprite<'_>,
    covered: Option<&[bool]>,
    zero_alias: Option<u16>,
    dx: i32,
    dy: i32,
) {
    if sprite.stride == 0
        || frame.buf.len() < frame.w * frame.h
        || sprite.pixels.len() < sprite.stride * sprite.h
        || covered.is_some_and(|mask| mask.len() < sprite.stride * sprite.h)
    {
        return;
    }
    for row in 0..sprite.h {
        let dest_y = dy + row as i32;
        if dest_y < 0 || dest_y >= frame.h as i32 {
            continue;
        }
        for col in 0..sprite.w {
            let index = row * sprite.stride + col;
            if covered.is_some_and(|mask| !mask[index]) {
                continue;
            }
            let dest_x = dx + col as i32;
            if dest_x < 0 || dest_x >= frame.w as i32 {
                continue;
            }
            let at = dest_y as usize * frame.w + dest_x as usize;
            let word = sprite.pixels[index];
            let src = if zero_alias == Some(word) { 0 } else { word };
            frame.buf[at] = blend_half_average_565(src, frame.buf[at]);
        }
    }
}

/// Stretch one RGB555 sprite over a destination rect, keeping the
/// source colorkey transparent. Used for shop card portraits, where
/// the exe draws the same item body into a card-sized cell.
pub fn stretch_blit_rgb555(
    frame: &mut Frame<'_>,
    sprite: &Sprite<'_>,
    dx: i32,
    dy: i32,
    dst_w: u32,
    dst_h: u32,
    colorkey: Option<u16>,
) {
    if sprite.stride == 0
        || sprite.w == 0
        || sprite.h == 0
        || dst_w == 0
        || dst_h == 0
        || frame.buf.len() < frame.w * frame.h
        || sprite.pixels.len() < sprite.stride * sprite.h
    {
        return;
    }
    let key = colorkey.and_then(transparent_rgb);
    for row in 0..dst_h as usize {
        let dest_y = dy + i32::try_from(row).unwrap_or(i32::MAX);
        if dest_y < 0 || dest_y >= frame.h as i32 {
            continue;
        }
        let source_y = stretch_index(row, dst_h as usize, sprite.h);
        let source_y = source_y.min(sprite.h - 1);
        for col in 0..dst_w as usize {
            let dest_x = dx + i32::try_from(col).unwrap_or(i32::MAX);
            if dest_x < 0 || dest_x >= frame.w as i32 {
                continue;
            }
            let source_x = stretch_index(col, dst_w as usize, sprite.w);
            let source_x = source_x.min(sprite.w - 1);
            let rgb = decoded_xrgb(sprite.pixels[source_y * sprite.stride + source_x]);
            if key == Some(rgb) {
                continue;
            }
            frame.buf[dest_y as usize * frame.w + dest_x as usize] = rgb;
        }
    }
}

/// Whether a destination row falls outside the clip rect.
fn is_clipped_y(clip: Option<&Rect>, dest_y: i32) -> bool {
    clip.is_some_and(|rect| dest_y < rect.y || dest_y >= rect.y + rect.h as i32)
}

/// Whether a destination column falls outside the clip rect.
fn is_clipped_x(clip: Option<&Rect>, dest_x: i32) -> bool {
    clip.is_some_and(|rect| dest_x < rect.x || dest_x >= rect.x + rect.w as i32)
}

/// Intersection of two rects (`None` when disjoint or empty).
///
/// A dimension past `i32` saturates its far edge at `i32::MAX`
/// rather than collapsing it to 0: an over-wide rect must read as
/// reaching the far edge, never as disjoint at every offset.
#[must_use]
pub fn intersect_rect(a: &Rect, b: &Rect) -> Option<Rect> {
    let x = a.x.max(b.x);
    let y = a.y.max(b.y);
    let right = far_edge(a.x, a.w).min(far_edge(b.x, b.w));
    let bottom = far_edge(a.y, a.h).min(far_edge(b.y, b.h));
    let w64 = right.saturating_sub(i64::from(x));
    let h64 = bottom.saturating_sub(i64::from(y));
    (w64 > 0 && h64 > 0).then(|| Rect {
        x,
        y,
        w: u32::try_from(w64).unwrap_or(u32::MAX),
        h: u32::try_from(h64).unwrap_or(u32::MAX),
    })
}

/// Far edge of one rect axis, widened to `i64` so the sum cannot
/// overflow: a dimension that does not fit `i32` saturates outward.
fn far_edge(start: i32, len: u32) -> i64 {
    i64::from(start) + i64::from(i32::try_from(len).unwrap_or(i32::MAX))
}

/// Exe note-row curtain thresholds on the 480-row note canvas
/// (`FUN_0056eca0`, VA `0x56eca0`, file `0x16eca0`, ev
/// `ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1`):
/// mode 1 (hidden) admits rows `<= 0xf0`, mode 2 (sudden) admits rows
/// `>= 0xf0`, mode 3 (dark) admits rows `0xcc..=0x113`. Modes 0 and
/// 4..=6 pass the band switch untouched.
const CURTAIN_BAND_EDGE_ROW: i64 = 0xf0;
/// Low row of the mode 3 (dark) band, inclusive.
const CURTAIN_DARK_LOW_ROW: i64 = 0xcc;
/// High row of the mode 3 (dark) band, inclusive.
const CURTAIN_DARK_HIGH_ROW: i64 = 0x113;

/// Note-highway curtain worn by a skill ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneCurtain {
    /// Whole highway visible (no ring).
    Full,
    /// Hidden ring: item mode 1 keeps note rows `<= 0xf0`.
    Hidden,
    /// Sudden ring: item mode 2 keeps note rows `>= 0xf0`.
    Sudden,
    /// Dark ring: item mode 3 keeps note rows `0xcc..=0x113`.
    Dark,
    /// Reverse-dark ring: item mode 4 passes every note row through
    /// the band switch; its effect overlay is untraced.
    ReverseDark,
}

/// Visible spans of a note `highway` under a curtain, top to bottom.
///
/// Bands are the exe's absolute note-row thresholds on the 480-row
/// canvas (`FUN_0056eca0`, `FUN_0056f900` maps item kinds 5/6/7 to
/// modes 1/2/3, ev
/// `ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1`),
/// intersected with `highway`. Hidden and Sudden share row `0xf0`
/// (inclusive on both sides of the exe switch). Reverse-dark is mode
/// 4, which the band switch does not cull; its effect overlay stays
/// OPEN (next step: trace the mode 4/6/5 effect sub-object paint).
/// An empty highway yields no spans.
#[must_use]
pub fn visible_spans(curtain: LaneCurtain, highway: &Rect) -> Vec<Rect> {
    if highway.w == 0 || highway.h == 0 {
        return Vec::new();
    }
    let top = i64::from(highway.y);
    let bottom = top + i64::from(highway.h);
    let clipped_span = |band_start: i64, band_end_exclusive: i64| -> Option<Rect> {
        let y0 = top.max(band_start);
        let y1 = bottom.min(band_end_exclusive);
        (y1 > y0).then(|| Rect {
            x: highway.x,
            y: i32::try_from(y0).unwrap_or(i32::MAX),
            w: highway.w,
            h: u32::try_from(y1 - y0).unwrap_or(u32::MAX),
        })
    };
    match curtain {
        LaneCurtain::Full | LaneCurtain::ReverseDark => vec![*highway],
        LaneCurtain::Hidden => clipped_span(i64::MIN, CURTAIN_BAND_EDGE_ROW + 1)
            .into_iter()
            .collect(),
        LaneCurtain::Sudden => clipped_span(CURTAIN_BAND_EDGE_ROW, i64::MAX)
            .into_iter()
            .collect(),
        LaneCurtain::Dark => clipped_span(CURTAIN_DARK_LOW_ROW, CURTAIN_DARK_HIGH_ROW + 1)
            .into_iter()
            .collect(),
    }
}

/// Micro-font glyph width in pixels (the bitmap fallback face; live
/// text rasterizes through the embedded TTF in [`font`]).
pub const GLYPH_W: usize = 3;
/// Micro-font glyph height in pixels.
pub const GLYPH_H: usize = 5;
/// Horizontal advance per digit: glyph plus 1 px spacing.
pub const GLYPH_ADVANCE: usize = GLYPH_W + 1;

/// 3x5 bitmap rows for one decimal digit (bit 2 = left pixel).
/// `None` when out of range — callers draw nothing.
#[must_use]
pub const fn digit_glyph(digit: u8) -> Option<[u8; GLYPH_H]> {
    match digit {
        0 => Some([0b111, 0b101, 0b101, 0b101, 0b111]),
        1 => Some([0b010, 0b110, 0b010, 0b010, 0b111]),
        2 => Some([0b111, 0b001, 0b111, 0b100, 0b111]),
        3 => Some([0b111, 0b001, 0b111, 0b001, 0b111]),
        4 => Some([0b101, 0b101, 0b111, 0b001, 0b001]),
        5 => Some([0b111, 0b100, 0b111, 0b001, 0b111]),
        6 => Some([0b111, 0b100, 0b111, 0b101, 0b111]),
        7 => Some([0b111, 0b001, 0b010, 0b010, 0b010]),
        8 => Some([0b111, 0b101, 0b111, 0b101, 0b111]),
        9 => Some([0b111, 0b101, 0b111, 0b001, 0b111]),
        _ => None,
    }
}

/// 3x5 bitmap rows for one ASCII letter or mark (bit 2 = left pixel).
/// Lowercase maps to upper; `None` means undrawable (drawn blank).
#[must_use]
pub const fn letter_glyph(ch: u8) -> Option<[u8; GLYPH_H]> {
    match ch {
        b'A' => Some([0b010, 0b101, 0b111, 0b101, 0b101]),
        b'B' => Some([0b110, 0b101, 0b110, 0b101, 0b110]),
        b'C' => Some([0b011, 0b100, 0b100, 0b100, 0b011]),
        b'D' => Some([0b110, 0b101, 0b101, 0b101, 0b110]),
        b'E' => Some([0b111, 0b100, 0b110, 0b100, 0b111]),
        b'F' => Some([0b111, 0b100, 0b110, 0b100, 0b100]),
        b'G' => Some([0b011, 0b100, 0b101, 0b101, 0b011]),
        b'H' => Some([0b101, 0b101, 0b111, 0b101, 0b101]),
        b'I' => Some([0b111, 0b010, 0b010, 0b010, 0b111]),
        b'J' => Some([0b001, 0b001, 0b001, 0b101, 0b010]),
        b'K' => Some([0b101, 0b101, 0b110, 0b101, 0b101]),
        b'L' => Some([0b100, 0b100, 0b100, 0b100, 0b111]),
        b'M' => Some([0b101, 0b111, 0b111, 0b101, 0b101]),
        b'N' => Some([0b110, 0b101, 0b101, 0b101, 0b101]),
        b'O' => Some([0b010, 0b101, 0b101, 0b101, 0b010]),
        b'P' => Some([0b110, 0b101, 0b110, 0b100, 0b100]),
        b'Q' => Some([0b010, 0b101, 0b101, 0b110, 0b011]),
        b'R' => Some([0b110, 0b101, 0b110, 0b101, 0b101]),
        b'S' => Some([0b011, 0b100, 0b010, 0b001, 0b110]),
        b'T' => Some([0b111, 0b010, 0b010, 0b010, 0b010]),
        b'U' => Some([0b101, 0b101, 0b101, 0b101, 0b111]),
        b'V' => Some([0b101, 0b101, 0b101, 0b101, 0b010]),
        b'W' => Some([0b101, 0b101, 0b111, 0b111, 0b101]),
        b'X' => Some([0b101, 0b101, 0b010, 0b101, 0b101]),
        b'Y' => Some([0b101, 0b101, 0b010, 0b010, 0b010]),
        b'Z' => Some([0b111, 0b001, 0b010, 0b100, 0b111]),
        b' ' => Some([0b000, 0b000, 0b000, 0b000, 0b000]),
        b'-' => Some([0b000, 0b000, 0b111, 0b000, 0b000]),
        b'.' => Some([0b000, 0b000, 0b000, 0b000, 0b010]),
        b':' => Some([0b000, 0b010, 0b000, 0b010, 0b000]),
        b'!' => Some([0b010, 0b010, 0b010, 0b000, 0b010]),
        b'/' => Some([0b001, 0b001, 0b010, 0b100, 0b100]),
        _ => None,
    }
}

/// Bitmap rows for one ASCII byte: digits, letters (either case),
/// space, and `-.:!/`. Anything else draws blank but still advances.
#[must_use]
pub const fn glyph_for(ch: u8) -> Option<[u8; GLYPH_H]> {
    if ch.is_ascii_digit() {
        return digit_glyph(ch - b'0');
    }
    letter_glyph(ch.to_ascii_uppercase())
}

/// Blit glyph rows at `(x, y)`; clips to the frame.
fn draw_rows(frame: &mut Frame<'_>, x: i32, y: i32, rows: [u8; GLYPH_H], color: u32) {
    if frame.buf.len() < frame.w * frame.h {
        return;
    }
    for (row, bits) in rows.iter().enumerate() {
        for col in 0..GLYPH_W {
            if bits & (1 << (GLYPH_W - 1 - col)) == 0 {
                continue;
            }
            let (dx, dy) = (x + col as i32, y + row as i32);
            if dx < 0 || dy < 0 || dx >= frame.w as i32 || dy >= frame.h as i32 {
                continue;
            }
            frame.buf[dy as usize * frame.w + dx as usize] = color;
        }
    }
}

/// Draw one digit with its top-left at `(x, y)`; clips to the frame,
/// draws nothing for out-of-range digits.
pub fn draw_digit(frame: &mut Frame<'_>, x: i32, y: i32, digit: u8, color: u32) {
    let Some(rows) = digit_glyph(digit) else {
        return;
    };
    draw_rows(frame, x, y, rows, color);
}

/// Draw one ASCII character of the bitmap micro face (`glyph_for`
/// coverage) at `(x, y)`; undrawable bytes leave a blank advance so
/// layout stays stable. This is the missing-font fallback face —
/// live text goes through [`draw_text`]/[`font::draw_text_cell`].
pub fn draw_char(frame: &mut Frame<'_>, x: i32, y: i32, ch: u8, color: u32) {
    if let Some(rows) = glyph_for(ch) {
        draw_rows(frame, x, y, rows, color);
    }
}

/// Decimal digit count of `value` (`0` counts as one digit).
#[must_use]
fn digit_count(mut value: u32) -> usize {
    let mut digits = 1;
    while value >= 10 {
        value /= 10;
        digits += 1;
    }
    digits
}

/// Pixel width of `text` in the bitmap micro face (no trailing
/// spacing): the missing-font fallback of [`text_width`].
#[must_use]
pub(crate) fn bitmap_micro_text_width(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    text.len() * GLYPH_ADVANCE - 1
}

/// Draw ASCII `text` in the bitmap micro face — the missing-font
/// fallback body of [`draw_text`] — and return the x edge after it.
pub(crate) fn draw_bitmap_micro_line(
    frame: &mut Frame<'_>,
    x: i32,
    y: i32,
    text: &str,
    color: u32,
) -> i32 {
    for (i, byte) in text.bytes().enumerate() {
        draw_char(frame, x + (i * GLYPH_ADVANCE) as i32, y, byte, color);
    }
    x + (text.len() * GLYPH_ADVANCE) as i32
}

/// Pixel width of `value` in bitmap micro digits (no trailing
/// spacing): the missing-font fallback of [`number_width`].
#[must_use]
pub(crate) fn bitmap_micro_number_width(value: u32) -> usize {
    digit_count(value) * GLYPH_ADVANCE - 1
}

/// Pixel width of `text` with the embedded TTF at
/// [`font::Cell::Box`] (the exe's Gulimche 6x12 box cell), the
/// bitmap micro width when the font asset is missing.
#[must_use]
pub fn text_width(text: &str) -> usize {
    font::text_width_cell(text, font::Cell::Box)
}

/// Draw `text` from `x` (top-left) with the embedded TTF at
/// [`font::Cell::Box`], bitmap micro fallback when the font asset is
/// missing; returns the x edge after the last glyph.
pub fn draw_text(frame: &mut Frame<'_>, x: i32, y: i32, text: &str, color: u32) -> i32 {
    font::draw_text_cell(frame, x, y, text, color, font::Cell::Box)
}

/// Pixel width of `value` in decimal at [`font::Cell::Box`] (bitmap
/// micro width when the font asset is missing).
#[must_use]
pub fn number_width(value: u32) -> usize {
    font::number_width_cell(value, font::Cell::Box)
}

/// Draw `value` in decimal from `x` (top-left) with the embedded TTF
/// at [`font::Cell::Box`]; returns the x edge after the last digit.
pub fn draw_number(frame: &mut Frame<'_>, x: i32, y: i32, value: u32, color: u32) -> i32 {
    font::draw_number_cell(frame, x, y, value, color, font::Cell::Box)
}

/// Native 7.55 canvas every `.bnd` rect addresses (see
/// `docs/file-formats/opi.md`): 800x600 fullscreen.
pub const NATIVE_WIDTH: u32 = 800;
/// Native canvas height in pixels.
pub const NATIVE_HEIGHT: u32 = 600;

/// One `ControlList` entry bound to its `.bnd` rect on the native
/// canvas. The exe does not pair by file position: each entry's
/// rect record is `(entry.code & 0xFFF) − 1`, bounds-checked, with
/// an all-zero rect on a miss (exe `0x548640`, dossier
/// `ev_3a869bb7…`). Callers must already have selected rects that
/// way before handing them here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedControl {
    /// Control code (`IDC_` second word, top byte names the state).
    pub code: u32,
    /// Native-canvas layout rect from the `.bnd` file.
    pub rect: Rect,
    /// Whether the entry names a sprite body.
    pub has_sprite: bool,
}

/// Zip caller-supplied codes with caller-supplied rects
/// positionally, truncating to the shortest input. This is only a
/// bridge, not the pairing mechanism: the exe selects each entry's
/// rect by code ordinal `(code & 0xFFF) − 1` with an all-zero rect
/// on a miss (exe `0x548640`, dossier `ev_3a869bb7…`), so callers
/// must resolve rects by ordinal before calling.
#[must_use]
pub fn bind_controls(codes: &[u32], has_sprite: &[bool], rects: &[Rect]) -> Vec<PlacedControl> {
    codes
        .iter()
        .zip(has_sprite.iter())
        .zip(rects.iter())
        .map(|((code, sprite), rect)| PlacedControl {
            code: *code,
            rect: *rect,
            has_sprite: *sprite,
        })
        .collect()
}

/// Build a frame rect from absolute corners, saturating inverted
/// edges to an empty rect at the top-left corner.
#[must_use]
pub fn rect_from_corners(x1: u32, y1: u32, x2: u32, y2: u32) -> Rect {
    let (x, y) = (x1.min(x2), y1.min(y2));
    Rect {
        x: x.min(i32::MAX as u32) as i32,
        y: y.min(i32::MAX as u32) as i32,
        w: x2.saturating_sub(x1),
        h: y2.saturating_sub(y1),
    }
}

/// Native destination for a layout rect: a verbatim copy.
///
/// Scenes compose at 800x600, so a `.bnd` rect addresses the frame
/// directly: no per-axis stretch, no origin-only scaling that drops
/// `w`/`h`. Only the finished native frame scales, once, at present
/// (see [`present_native_frame`]).
///
/// Kept as a named step so call sites read as intent ("place this
/// rect verbatim") instead of copying fields by hand.
#[must_use]
pub fn native_dest(rect: &Rect) -> Rect {
    *rect
}

/// Whether `w` x `h` is the native 800x600 canvas.
#[must_use]
pub fn is_native_frame(frame_w: usize, frame_h: usize) -> bool {
    u64::try_from(frame_w).unwrap_or(u64::MAX) == u64::from(NATIVE_WIDTH)
        && u64::try_from(frame_h).unwrap_or(u64::MAX) == u64::from(NATIVE_HEIGHT)
}

/// Scale one native axis into frame pixels.
///
/// Legacy per-axis layout scaler: kept so existing painters keep
/// compiling while they migrate to native compose + [`native_dest`].
/// Do not use it for new layout work; it stretches aspect on any
/// non-native frame instead of letterboxing at present.
fn scale_axis(value: i32, frame_len: usize, native_len: u32) -> i32 {
    (i64::from(value) * frame_len as i64 / i64::from(native_len)) as i32
}

/// Scale a native-canvas rect into frame pixels (identity on
/// 800x600, proportional on headless test buffers).
///
/// Legacy layout scaler (see [`scale_axis`]): prefer composing at
/// native with [`native_dest`] and scaling the finished frame once
/// with [`present_native_frame`].
#[must_use]
pub fn scale_rect_to_frame(rect: &Rect, frame_w: usize, frame_h: usize) -> Rect {
    Rect {
        x: scale_axis(rect.x, frame_w, NATIVE_WIDTH),
        y: scale_axis(rect.y, frame_h, NATIVE_HEIGHT),
        w: scale_extent(rect.w, frame_w, NATIVE_WIDTH),
        h: scale_extent(rect.h, frame_h, NATIVE_HEIGHT),
    }
}

/// Scale one native extent into frame pixels.
fn scale_extent(value: u32, frame_len: usize, native_len: u32) -> u32 {
    (u64::from(value) * frame_len as u64 / u64::from(native_len)) as u32
}

/// Center an `inner_w` x `inner_h` box in the frame.
#[must_use]
pub fn center_rect(inner_w: usize, inner_h: usize, frame_w: usize, frame_h: usize) -> Rect {
    Rect {
        x: frame_w.saturating_sub(inner_w) as i32 / 2,
        y: frame_h.saturating_sub(inner_h) as i32 / 2,
        w: inner_w.min(frame_w) as u32,
        h: inner_h.min(frame_h) as u32,
    }
}

/// Centered uniform-scale draw rect of the native frame inside a
/// window: the single place where display scaling happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativePresent {
    /// Left offset of the scaled image inside the window.
    pub offset_x: usize,
    /// Top offset of the scaled image inside the window.
    pub offset_y: usize,
    /// Scaled image width (uniform scale, aspect preserved).
    pub draw_w: usize,
    /// Scaled image height (uniform scale, aspect preserved).
    pub draw_h: usize,
}

/// Uniform-scale present geometry for a `window_w` x `window_h`
/// window: largest aspect-preserving fit of 800x600, centered.
/// `None` on zero sides or overflowing geometry.
#[must_use]
pub fn native_present(window_w: usize, window_h: usize) -> Option<NativePresent> {
    if window_w == 0 || window_h == 0 {
        return None;
    }
    let wide = u64::try_from(window_w).unwrap_or(u64::MAX) * u64::from(NATIVE_HEIGHT)
        >= u64::try_from(window_h).unwrap_or(u64::MAX) * u64::from(NATIVE_WIDTH);
    let native_w = u64::from(NATIVE_WIDTH);
    let native_h = u64::from(NATIVE_HEIGHT);
    let (draw_w, draw_h) = if wide {
        let scaled_w = native_w
            .checked_mul(u64::try_from(window_h).unwrap_or(0))?
            .checked_div(native_h)?;
        (scaled_w, u64::try_from(window_h).unwrap_or(0))
    } else {
        let scaled_h = native_h
            .checked_mul(u64::try_from(window_w).unwrap_or(0))?
            .checked_div(native_w)?;
        (u64::try_from(window_w).unwrap_or(0), scaled_h)
    };
    let draw_w = usize::try_from(draw_w).ok()?;
    let draw_h = usize::try_from(draw_h).ok()?;
    if draw_w == 0 || draw_h == 0 || draw_w > window_w || draw_h > window_h {
        return None;
    }
    Some(NativePresent {
        offset_x: window_w.saturating_sub(draw_w) / 2,
        offset_y: window_h.saturating_sub(draw_h) / 2,
        draw_w,
        draw_h,
    })
}

/// Scale one finished native frame into a window buffer, once.
///
/// Fills the whole window with `background` (the letterbox bars),
/// then nearest-neighbor scales the 800x600 `native` image into the
/// centered [`native_present`] rect. Returns `false` (leaving
/// `window` untouched) on bad geometry so callers skip the frame
/// instead of showing a torn one.
#[must_use]
pub fn present_native_frame(
    window: &mut [u32],
    window_w: usize,
    window_h: usize,
    native: &[u32],
    background: u32,
) -> bool {
    let Some(layout) = native_present(window_w, window_h) else {
        return false;
    };
    let Some(window_len) = window_w.checked_mul(window_h) else {
        return false;
    };
    let Ok(native_expected) = usize::try_from(NATIVE_WIDTH)
        .and_then(|w| usize::try_from(NATIVE_HEIGHT).map(|h| w.checked_mul(h).unwrap_or(0)))
    else {
        return false;
    };
    if window.len() < window_len || native.len() < native_expected {
        return false;
    }
    window[..window_len].fill(background);
    paint_present_rows(window, window_w, native, &layout);
    true
}

/// Nearest-neighbor rows of the scaled native image.
fn paint_present_rows(window: &mut [u32], window_w: usize, native: &[u32], layout: &NativePresent) {
    let Ok(native_w) = usize::try_from(NATIVE_WIDTH) else {
        return;
    };
    let Ok(native_h) = usize::try_from(NATIVE_HEIGHT) else {
        return;
    };
    for row in 0..layout.draw_h {
        let src_row = stretch_index(row, layout.draw_h, native_h);
        let Some(window_row) = layout.offset_y.checked_add(row) else {
            continue;
        };
        for col in 0..layout.draw_w {
            let src_col = stretch_index(col, layout.draw_w, native_w);
            let Some(window_col) = layout.offset_x.checked_add(col) else {
                continue;
            };
            let Some(at) = window_row
                .checked_mul(window_w)
                .and_then(|base| base.checked_add(window_col))
            else {
                continue;
            };
            let Some(pixel) = native.get(src_row * native_w + src_col) else {
                continue;
            };
            if let Some(slot) = window.get_mut(at) {
                *slot = *pixel;
            }
        }
    }
}

/// Blit an RGB555 image stretched into `dest`, skipping decoded
/// `colorkey` words (the sprite file's u16 key field; `0` means no
/// colorkey). A size match is a plain 1:1 blit; otherwise each dest
/// pixel samples its nearest source pixel.
#[allow(clippy::cast_possible_wrap)]
pub fn blit_image_in_rect(frame: &mut Frame<'_>, image: &Rgb555Image, colorkey: u16, dest: &Rect) {
    if !blit_target_ready(frame, image, dest) {
        return;
    }
    let key = transparent_rgb(colorkey);
    for row in 0..dest.h as usize {
        for col in 0..dest.w as usize {
            blit_cover_pixel(frame, image, key, dest, row, col);
        }
    }
}

/// Whether a cover blit has nonzero geometry and backing stores.
fn blit_target_ready(frame: &Frame<'_>, image: &Rgb555Image, dest: &Rect) -> bool {
    image.w > 0
        && image.h > 0
        && dest.w > 0
        && dest.h > 0
        && frame.buf.len() >= frame.w * frame.h
        && image.words.len() >= image.w * image.h
}

/// Blit one cover-blit pixel with nearest-neighbor sampling.
#[allow(clippy::cast_possible_wrap)]
fn blit_cover_pixel(
    frame: &mut Frame<'_>,
    image: &Rgb555Image,
    key: Option<u32>,
    dest: &Rect,
    row: usize,
    col: usize,
) {
    let dest_x = dest.x + col as i32;
    let dest_y = dest.y + row as i32;
    if dest_x < 0 || dest_y < 0 || dest_x >= frame.w as i32 || dest_y >= frame.h as i32 {
        return;
    }
    let rgb = decoded_xrgb(
        image.words[stretch_index(row, dest.h as usize, image.h) * image.w
            + stretch_index(col, dest.w as usize, image.w)],
    );
    if key == Some(rgb) {
        return;
    }
    frame.buf[dest_y as usize * frame.w + dest_x as usize] = rgb;
}

/// Rect of a sprite body placed at its record anchor (`ax`, `ay` top-left,
/// `w` x `h` extent): the native-space footprint one `.ojs` image covers
/// when blitted 1:1 (recipe step 7). Single-image bodies duplicate their
/// `.bnd` rect byte-exact here (`Dialog_Information.ojs` at `(241,206)`
/// 318x187 == rect 0), so callers can compare this against the bound rect
/// directly. Saturates absurd extents instead of wrapping. The rect
/// pairs at load time only; draws clip to the viewport, not the rect
/// (see `blit_anchor_in_rect`).
#[must_use]
pub fn rect_at_anchor(ax: i32, ay: i32, w: usize, h: usize) -> Rect {
    Rect {
        x: ax,
        y: ay,
        w: u32::try_from(w).unwrap_or(u32::MAX),
        h: u32::try_from(h).unwrap_or(u32::MAX),
    }
}

/// Target-space color of one source word: pixel words and the sprite
/// file's u16 colorkey field both decode through here before the
/// transparency compare — 7.55 compares after the 555-to-target
/// decode, never against a raw-space literal such as `0x7D5F`. The
/// decode is injective, so the match set equals raw word equality.
fn decoded_xrgb(word: u16) -> u32 {
    let (r, g, b) = expand_rgb555(word);
    pack_xrgb(r, g, b)
}

/// Target-space colorkey of one stored u16 field, or `None` when the
/// sprite has no colorkey. 7.55's `DXSurface::Load` (file `0x4249F0`,
/// docs/claims-render.md rule 4) installs a DirectDraw source colorkey
/// only when the stored key is nonzero, so key `0` must paint black
/// pixels instead of skipping them.
fn transparent_rgb(word: u16) -> Option<u32> {
    (word != 0).then(|| decoded_xrgb(word))
}

/// Compat anchored draw under the old name: the 7.55 draw adds the
/// record anchor to the staged position, so this blits `image` 1:1
/// with its top-left at `(ax, ay)` — the offset from the staged
/// `(0, 0)` a CCImageBox-style control uses — skipping decoded
/// `colorkey` words (zero = no key) and clipping to the frame only.
/// `rect` is the bound `.bnd` rect, kept in the signature for callers:
/// the draw never reads it, so pixels beyond the rect now paint and an
/// empty rect no longer suppresses the blit. Coordinates are native
/// pixels, top-left origin.
pub fn blit_anchor_in_rect(
    frame: &mut Frame<'_>,
    image: &Rgb555Image,
    ax: i32,
    ay: i32,
    colorkey: u16,
    _rect: &Rect,
) {
    blit_image_at(frame, image, ax, ay, colorkey);
}

/// Blit `image` 1:1 with its top-left at the destination
/// `position + anchor`: the anchor is a per-frame signed offset added
/// to the staged position (frame-record words +0/+2), never an
/// absolute spot. Clips to the frame only — the viewport is the only
/// draw bound. `colorkey` is the sprite file's u16 key field,
/// compared after decode (zero = no key; see `transparent_rgb`);
/// empty images draw nothing.
pub fn blit_image_anchored(
    frame: &mut Frame<'_>,
    image: &Rgb555Image,
    position_x: i32,
    position_y: i32,
    anchor_x: i16,
    anchor_y: i16,
    colorkey: u16,
) {
    let Some(dx) = position_x.checked_add(i32::from(anchor_x)) else {
        return;
    };
    let Some(dy) = position_y.checked_add(i32::from(anchor_y)) else {
        return;
    };
    blit_image_at(frame, image, dx, dy, colorkey);
}

/// Blit `image` 1:1 with its top-left at `(dx, dy)`, frame-clipped,
/// skipping pixels whose decoded color equals `transparent_rgb(colorkey)`
/// (zero = no key). Shared core of the anchored draws.
fn blit_image_at(frame: &mut Frame<'_>, image: &Rgb555Image, dx: i32, dy: i32, colorkey: u16) {
    if !anchored_image_ready(frame, image) {
        return;
    }
    let key = transparent_rgb(colorkey);
    for row in 0..image.h {
        paint_anchored_row(frame, image, dx, dy, row, key);
    }
}

/// Whether an anchored blit has nonempty geometry and backing stores.
fn anchored_image_ready(frame: &Frame<'_>, image: &Rgb555Image) -> bool {
    image.w > 0
        && image.h > 0
        && frame.buf.len() >= frame.w.saturating_mul(frame.h)
        && image.words.len() >= image.w.saturating_mul(image.h)
}

/// Blit one source row at its frame destination row.
fn paint_anchored_row(
    frame: &mut Frame<'_>,
    image: &Rgb555Image,
    dx: i32,
    dy: i32,
    row: usize,
    key: Option<u32>,
) {
    let Ok(row_offset) = i32::try_from(row) else {
        return;
    };
    let Some(dest_y) = dy.checked_add(row_offset) else {
        return;
    };
    for col in 0..image.w {
        paint_anchored_pixel(frame, image, dx, dest_y, row, col, key);
    }
}

/// Blit one anchored pixel when it lands inside the frame.
fn paint_anchored_pixel(
    frame: &mut Frame<'_>,
    image: &Rgb555Image,
    dx: i32,
    dest_y: i32,
    row: usize,
    col: usize,
    key: Option<u32>,
) {
    let Ok(col_offset) = i32::try_from(col) else {
        return;
    };
    let Some(dest_x) = dx.checked_add(col_offset) else {
        return;
    };
    if !dest_in_frame(frame, dest_x, dest_y) {
        return;
    }
    let Some(rgb) = image
        .words
        .get(row.saturating_mul(image.w).saturating_add(col))
        .copied()
        .map(decoded_xrgb)
    else {
        return;
    };
    if key == Some(rgb) {
        return;
    }
    write_anchored_pixel(frame, dest_x, dest_y, rgb);
}

/// Store one anchored pixel in the frame.
fn write_anchored_pixel(frame: &mut Frame<'_>, dest_x: i32, dest_y: i32, rgb: u32) {
    let Ok(frame_x) = usize::try_from(dest_x) else {
        return;
    };
    let Ok(frame_y) = usize::try_from(dest_y) else {
        return;
    };
    if let Some(at) = frame_y
        .checked_mul(frame.w)
        .and_then(|base| base.checked_add(frame_x))
    {
        if let Some(slot) = frame.buf.get_mut(at) {
            *slot = rgb;
        }
    }
}

/// Owned RGB888 image: the decoded form of one JPEG album-art body
/// (`o2jam_file::decode_jpeg_body`). JPEG has no alpha, so blits are
/// opaque; pixels pack into XRGB8888 frames through [`pack_xrgb`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rgb888Image {
    /// Width in pixels.
    pub w: usize,
    /// Height in pixels.
    pub h: usize,
    /// Row-major RGB bytes, 3 per pixel, `w * h * 3` long.
    pub pixels: Vec<u8>,
}

/// Bytes per RGB888 pixel.
const RGB888_BYTES_PER_PIXEL: usize = 3;

impl Rgb888Image {
    /// Adopt `w*h*3` RGB bytes; `None` on size mismatch.
    #[must_use]
    pub fn from_rgb888(bytes: &[u8], w: usize, h: usize) -> Option<Self> {
        let expected = w
            .checked_mul(h)
            .and_then(|pixels| pixels.checked_mul(RGB888_BYTES_PER_PIXEL))?;
        (bytes.len() == expected).then(|| Self {
            w,
            h,
            pixels: bytes.to_vec(),
        })
    }

    /// 8-bit channels of the pixel at `(x, y)`; `(0, 0, 0)` when the
    /// coordinates fall outside the image.
    #[must_use]
    pub fn rgb(&self, x: usize, y: usize) -> (u8, u8, u8) {
        let base = match y
            .checked_mul(self.w)
            .and_then(|row| row.checked_add(x))
            .and_then(|pixel| pixel.checked_mul(RGB888_BYTES_PER_PIXEL))
        {
            Some(base) => base,
            None => return (0, 0, 0),
        };
        match [
            self.pixels.get(base),
            self.pixels.get(base + 1),
            self.pixels.get(base + 2),
        ] {
            [Some(&r), Some(&g), Some(&b)] => (r, g, b),
            _ => (0, 0, 0),
        }
    }
}

/// Whether an RGB888 blit has geometry and backing stores.
fn rgb888_blit_ready(frame: &Frame<'_>, image: &Rgb888Image) -> bool {
    image.w > 0
        && image.h > 0
        && frame.buf.len() >= frame.w.saturating_mul(frame.h)
        && image.pixels.len()
            >= image
                .w
                .saturating_mul(image.h)
                .saturating_mul(RGB888_BYTES_PER_PIXEL)
}

/// Blit an RGB888 image 1:1 with its top-left at `(dx, dy)`, opaque,
/// frame-clipped. The JPEG album-art panels are 800x600 bodies, so an
/// anchor at `(0, 0)` covers the native canvas exactly.
pub fn blit_rgb888(frame: &mut Frame<'_>, image: &Rgb888Image, dx: i32, dy: i32) {
    if !rgb888_blit_ready(frame, image) {
        return;
    }
    for row in 0..image.h {
        for col in 0..image.w {
            paint_rgb888_pixel(frame, image, dx, dy, row, col);
        }
    }
}

/// Blit one RGB888 pixel when it lands inside the frame.
fn paint_rgb888_pixel(
    frame: &mut Frame<'_>,
    image: &Rgb888Image,
    dx: i32,
    dy: i32,
    row: usize,
    col: usize,
) {
    let Some(dest_x) = dx.checked_add(i32::try_from(col).unwrap_or(i32::MAX)) else {
        return;
    };
    let Some(dest_y) = dy.checked_add(i32::try_from(row).unwrap_or(i32::MAX)) else {
        return;
    };
    if !dest_in_frame(frame, dest_x, dest_y) {
        return;
    }
    let (r, g, b) = image.rgb(col, row);
    write_anchored_pixel(frame, dest_x, dest_y, pack_xrgb(r, g, b));
}

/// Fill `background`, then paint `layers` back to front in file order
/// over the native 800x600 canvas (recipe step 8): the fullscreen back
/// art enters first, so later layers cover it. Each layer blits 1:1 at
/// its `dest` position — the 7.55 draw never stretches into the dest
/// extents and never clips to a layout rect; the frame (viewport) is
/// the only bound. Returns `false` (leaving `frame` untouched) when
/// the frame is not native, so callers never compose at the wrong size.
pub fn paint_native_scene(
    frame: &mut Frame<'_>,
    background: u32,
    layers: &[SceneLayer<'_>],
) -> bool {
    if !is_native_frame(frame.w, frame.h) {
        return false;
    }
    fill_frame(frame, background);
    for layer in layers {
        blit_image_at(
            frame,
            layer.image,
            layer.dest.x,
            layer.dest.y,
            layer.colorkey,
        );
    }
    true
}

/// One sprite layer painted into a scene frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneLayer<'a> {
    /// Decoded sprite pixels.
    pub image: &'a Rgb555Image,
    /// Transparent word of the source body: the sprite file's u16 key
    /// field, compared after decode (`transparent_rgb`; zero = no key).
    pub colorkey: u16,
    /// Frame-space position (top-left). Extents stay in the shape for
    /// callers, but the draw never reads them: 1:1 blit at
    /// `dest.x`/`dest.y`, viewport clipping only.
    pub dest: Rect,
}

/// Fill `background`, then paint layers back to front through the
/// legacy rect-cover blit (stretch into `dest`, viewport clipping).
/// Kept for callers of the old shape; `paint_native_scene` is the
/// exe-faithful scene painter.
pub fn paint_scene_layers(frame: &mut Frame<'_>, background: u32, layers: &[SceneLayer<'_>]) {
    fill_frame(frame, background);
    for layer in layers {
        blit_image_in_rect(frame, layer.image, layer.colorkey, &layer.dest);
    }
}

/// Fill the whole frame when it has backing pixels.
fn fill_frame(frame: &mut Frame<'_>, background: u32) {
    let (w, h) = (frame.w, frame.h);
    fill_rect(
        frame,
        &Rect {
            x: 0,
            y: 0,
            w: w as u32,
            h: h as u32,
        },
        background,
    );
}

/// Maximum alpha for blending: fully opaque source.
const ALPHA_OPAQUE: u16 = 255;

/// Unpack an XRGB8888 word into 8-bit channels.
fn unpack_xrgb(pixel: u32) -> (u8, u8, u8) {
    (
        u8::try_from((pixel >> 16) & 0xFF).unwrap_or(u8::MAX),
        u8::try_from((pixel >> 8) & 0xFF).unwrap_or(u8::MAX),
        u8::try_from(pixel & 0xFF).unwrap_or(u8::MAX),
    )
}

/// Blend one 8-bit channel: alpha 0 keeps dst, 255 takes src.
fn blend_channel(src: u8, dst: u8, alpha: u8) -> u8 {
    let mixed = u16::from(src) * u16::from(alpha)
        + u16::from(dst) * (ALPHA_OPAQUE - u16::from(alpha))
        + 127;
    u8::try_from(mixed / ALPHA_OPAQUE).unwrap_or(u8::MAX)
}

/// Blend src over dst with byte alpha (0 = transparent, 255 = opaque).
#[must_use]
pub fn blend_xrgb(src: u32, dst: u32, alpha: u8) -> u32 {
    if alpha == u8::MAX {
        return src;
    }
    if alpha == 0 {
        return dst;
    }
    let (sr, sg, sb) = unpack_xrgb(src);
    let (dr, dg, db) = unpack_xrgb(dst);
    pack_xrgb(
        blend_channel(sr, dr, alpha),
        blend_channel(sg, dg, alpha),
        blend_channel(sb, db, alpha),
    )
}

/// The exe's layer-3 half-average blend (`FUN_00421690`, VA
/// `0x421690`, file `0x21690`, evidence `ev_ee0f99f8…`): in 16-bit
/// display space, `((src & 0xf7de) >> 1) + ((dst & 0xf7de) >> 1)`
/// per pixel, where the source RGB555 word first expands to 565
/// exactly as the exe loader expands it
/// (`(w & 0x1f) | ((w & 0x7fe0) << 1)`) and the mask clears each
/// channel's low bit (and the sign bit) so the whole-word halves
/// never carry across channels. The 15bpp twin masks `0x7bde`; the
/// reference captures are 565, so this kernel is the 16bpp form.
/// A zero source word therefore leaves `(dst565 & 0xf7de) >> 1`
/// expanded back to 8888 — the venue halved, lane by lane.
#[must_use]
pub fn blend_half_average_565(src555: u16, dst: u32) -> u32 {
    const LAYER3_MASK: u16 = 0xf7de;
    let src565 = (src555 & 0x001f) | ((src555 & 0x7fe0) << 1);
    let (dr, dg, db) = unpack_xrgb(dst);
    let dst565 = (u16::from(dr >> 3) << 11) | (u16::from(dg >> 2) << 5) | u16::from(db >> 3);
    let mixed = ((src565 & LAYER3_MASK) >> 1) + ((dst565 & LAYER3_MASK) >> 1);
    let r5 = (mixed >> 11) & 0x1f;
    let g6 = (mixed >> 5) & 0x3f;
    let b5 = mixed & 0x1f;
    pack_xrgb(
        ((r5 << 3) | (r5 >> 2)) as u8,
        ((g6 << 2) | (g6 >> 4)) as u8,
        ((b5 << 3) | (b5 >> 2)) as u8,
    )
}

/// Per-channel tolerance of [`near_xrgb`]: a pixel whose channels all
/// sit within `NEAR_INK_TOLERANCE` of the ink counts as glyph ink.
/// Glyph-edge coverage blends ink into the backdrop (the bitmap face
/// painted 1-bit ink), so ink-presence probes need a band.
const NEAR_INK_TOLERANCE: u8 = 64;

/// Whether every channel of `pixel` sits within
/// [`NEAR_INK_TOLERANCE`] of `ink`: the ink-presence probe for
/// antialiased text (for tests and HUD checks).
#[must_use]
pub fn near_xrgb(pixel: u32, ink: u32) -> bool {
    let (pr, pg, pb) = unpack_xrgb(pixel);
    let (ir, ig, ib) = unpack_xrgb(ink);
    pr.abs_diff(ir) <= NEAR_INK_TOLERANCE
        && pg.abs_diff(ig) <= NEAR_INK_TOLERANCE
        && pb.abs_diff(ib) <= NEAR_INK_TOLERANCE
}

/// Whether any pixel of `buf` is [`near_xrgb`] ink: glyph ink
/// presence on an antialiased draw.
#[must_use]
pub fn has_ink_near(buf: &[u32], ink: u32) -> bool {
    buf.iter().any(|pixel| near_xrgb(*pixel, ink))
}

/// Whether a rect holds one point (right and bottom edges excluded).
fn rect_holds(rect: &Rect, x: i32, y: i32) -> bool {
    i64::from(x) >= i64::from(rect.x)
        && i64::from(x) < far_edge(rect.x, rect.w)
        && i64::from(y) >= i64::from(rect.y)
        && i64::from(y) < far_edge(rect.y, rect.h)
}

/// Pixels of one `w`-wide frame inside `rect`, row-major (the part
/// clipped off-frame is dropped). Lets a guard read one control's own
/// pixels — a caption rect, for example — without a literal copy.
#[must_use]
pub fn pixels_in_rect(buf: &[u32], w: usize, rect: Rect) -> Vec<u32> {
    let mut inside = Vec::new();
    let height = buf.len().checked_div(w.max(1)).unwrap_or(0);
    let Some((x0, y0, x1, y1)) = clip(&rect, w, height) else {
        return inside;
    };
    for y in y0..y1 {
        inside.extend_from_slice(&buf[y * w + x0..y * w + x1]);
    }
    inside
}

/// First pixel (x, y) where two `w`-wide frames differ outside
/// `allowed`; `None` when every changed pixel sits inside the rect.
/// A guard uses it to say "nothing but this control re-inked".
#[must_use]
pub fn first_change_outside(
    before: &[u32],
    after: &[u32],
    w: usize,
    allowed: Rect,
) -> Option<(usize, usize)> {
    let width = w.max(1);
    let height = before.len().min(after.len()) / width;
    for y in 0..height {
        let row = y * width;
        for x in 0..width {
            let (Ok(px), Ok(py)) = (i32::try_from(x), i32::try_from(y)) else {
                continue;
            };
            if rect_holds(&allowed, px, py) {
                continue;
            }
            if before[row + x] != after[row + x] {
                return Some((x, y));
            }
        }
    }
    None
}

/// Fill a clipped rectangle with a translucent color.
/// Alpha 0 paints nothing; 255 is a solid fill_rect.
pub fn fill_rect_alpha(frame: &mut Frame<'_>, rect: &Rect, color: u32, alpha: u8) {
    if alpha == 0 {
        return;
    }
    if alpha == u8::MAX {
        fill_rect(frame, rect, color);
        return;
    }
    if frame.buf.len() < frame.w * frame.h {
        return;
    }
    let Some((x0, y0, x1, y1)) = clip(rect, frame.w, frame.h) else {
        return;
    };
    for row in frame.buf[y0 * frame.w..y1 * frame.w].chunks_exact_mut(frame.w) {
        for pixel in &mut row[x0..x1] {
            *pixel = blend_xrgb(color, *pixel, alpha);
        }
    }
}

/// Whether a scaled sprite blit has geometry and backing pixels.
fn scaled_blit_ready(frame: &Frame<'_>, sprite: &Sprite<'_>, dest: &Rect) -> bool {
    dest.w > 0
        && dest.h > 0
        && sprite.w > 0
        && sprite.h > 0
        && sprite.stride >= sprite.w
        && frame.buf.len() >= frame.w * frame.h
        && sprite.pixels.len() >= sprite.stride * sprite.h
}

/// One nearest-neighbor sample of a scaled sprite blit.
#[derive(Debug, Clone, Copy)]
struct ScaledPixel {
    col: usize,
    row: usize,
    dest_w: usize,
    dest_h: usize,
    /// Decoded key color, `None` for an opaque blit.
    key: Option<u32>,
}

/// Frame position of one scaled sample, or None on overflow.
fn scaled_dest_xy(dest: &Rect, col: usize, row: usize) -> Option<(i32, i32)> {
    let x = dest.x.checked_add(i32::try_from(col).unwrap_or(i32::MAX))?;
    let y = dest.y.checked_add(i32::try_from(row).unwrap_or(i32::MAX))?;
    Some((x, y))
}

/// Whether a frame position lies inside the frame.
fn dest_in_frame(frame: &Frame<'_>, dest_x: i32, dest_y: i32) -> bool {
    dest_x >= 0 && dest_y >= 0 && dest_x < frame.w as i32 && dest_y < frame.h as i32
}

/// Paint one nearest-neighbor pixel of a scaled sprite blit.
fn paint_scaled_pixel(frame: &mut Frame<'_>, sprite: &Sprite<'_>, dest: &Rect, pixel: ScaledPixel) {
    let Some((dest_x, dest_y)) = scaled_dest_xy(dest, pixel.col, pixel.row) else {
        return;
    };
    if !dest_in_frame(frame, dest_x, dest_y) {
        return;
    }
    let rgb = decoded_xrgb(
        sprite.pixels[stretch_index(pixel.row, pixel.dest_h, sprite.h) * sprite.stride
            + stretch_index(pixel.col, pixel.dest_w, sprite.w)],
    );
    if pixel.key == Some(rgb) {
        return;
    }
    frame.buf[dest_y as usize * frame.w + dest_x as usize] = rgb;
}

/// Blit a sprite stretched over dest, skipping colorkey pixels.
/// Same-size dest is a plain blit; otherwise nearest-neighbor scale.
pub fn blit_rgb555_scaled(
    frame: &mut Frame<'_>,
    sprite: &Sprite<'_>,
    dest: &Rect,
    colorkey: Option<u16>,
) {
    if !scaled_blit_ready(frame, sprite, dest) {
        return;
    }
    let key = colorkey.and_then(transparent_rgb);
    let dest_w = usize::try_from(dest.w).unwrap_or(0);
    let dest_h = usize::try_from(dest.h).unwrap_or(0);
    for row in 0..dest_h {
        for col in 0..dest_w {
            paint_scaled_pixel(
                frame,
                sprite,
                dest,
                ScaledPixel {
                    col,
                    row,
                    dest_w,
                    dest_h,
                    key,
                },
            );
        }
    }
}

/// Paint one scaled sprite pixel blended over the frame.
fn paint_scaled_alpha_pixel(
    frame: &mut Frame<'_>,
    sprite: &Sprite<'_>,
    dest: &Rect,
    pixel: ScaledPixel,
    alpha: u8,
) {
    let Some((dest_x, dest_y)) = scaled_dest_xy(dest, pixel.col, pixel.row) else {
        return;
    };
    if !dest_in_frame(frame, dest_x, dest_y) {
        return;
    }
    let rgb = decoded_xrgb(
        sprite.pixels[stretch_index(pixel.row, pixel.dest_h, sprite.h) * sprite.stride
            + stretch_index(pixel.col, pixel.dest_w, sprite.w)],
    );
    if pixel.key == Some(rgb) {
        return;
    }
    let at = dest_y as usize * frame.w + dest_x as usize;
    frame.buf[at] = blend_xrgb(rgb, frame.buf[at], alpha);
}

/// Blit a sprite stretched over dest with global alpha over the frame.
/// Alpha 0 paints nothing; 255 is opaque.
pub fn blit_rgb555_scaled_alpha(
    frame: &mut Frame<'_>,
    sprite: &Sprite<'_>,
    dest: &Rect,
    colorkey: Option<u16>,
    alpha: u8,
) {
    if alpha == 0 || !scaled_blit_ready(frame, sprite, dest) {
        return;
    }
    if alpha == u8::MAX {
        blit_rgb555_scaled(frame, sprite, dest, colorkey);
        return;
    }
    let key = colorkey.and_then(transparent_rgb);
    let dest_w = usize::try_from(dest.w).unwrap_or(0);
    let dest_h = usize::try_from(dest.h).unwrap_or(0);
    for row in 0..dest_h {
        for col in 0..dest_w {
            paint_scaled_alpha_pixel(
                frame,
                sprite,
                dest,
                ScaledPixel {
                    col,
                    row,
                    dest_w,
                    dest_h,
                    key,
                },
                alpha,
            );
        }
    }
}

/// Blit an image stretched into dest with decoded-colorkey skip and
/// global alpha. Alpha 0 paints nothing; 255 matches blit_image_in_rect.
pub fn blit_image_in_rect_alpha(
    frame: &mut Frame<'_>,
    image: &Rgb555Image,
    colorkey: u16,
    dest: &Rect,
    alpha: u8,
) {
    if alpha == 0 || !blit_target_ready(frame, image, dest) {
        return;
    }
    if alpha == u8::MAX {
        blit_image_in_rect(frame, image, colorkey, dest);
        return;
    }
    let key = transparent_rgb(colorkey);
    let dest_w = usize::try_from(dest.w).unwrap_or(0);
    let dest_h = usize::try_from(dest.h).unwrap_or(0);
    for row in 0..dest_h {
        for col in 0..dest_w {
            let Some(dest_x) = dest.x.checked_add(i32::try_from(col).unwrap_or(i32::MAX)) else {
                continue;
            };
            let Some(dest_y) = dest.y.checked_add(i32::try_from(row).unwrap_or(i32::MAX)) else {
                continue;
            };
            if dest_x < 0 || dest_y < 0 || dest_x >= frame.w as i32 || dest_y >= frame.h as i32 {
                continue;
            }
            let rgb = decoded_xrgb(
                image.words[stretch_index(row, dest_h, image.h) * image.w
                    + stretch_index(col, dest_w, image.w)],
            );
            if key == Some(rgb) {
                continue;
            }
            let at = dest_y as usize * frame.w + dest_x as usize;
            frame.buf[at] = blend_xrgb(rgb, frame.buf[at], alpha);
        }
    }
}

/// Large glyph width in pixels: 5-wide titles and HUD digits (the
/// bitmap fallback face; live text rasterizes through the embedded
/// TTF in [`font`]).
pub const BIG_GLYPH_W: usize = 5;
/// Large glyph height in pixels.
pub const BIG_GLYPH_H: usize = 7;
/// Horizontal advance per large glyph: glyph plus 1 px spacing.
pub const BIG_GLYPH_ADVANCE: usize = BIG_GLYPH_W + 1;

/// 5x7 bitmap rows for one decimal digit (bit 4 = left pixel).
#[must_use]
pub const fn big_digit_glyph(digit: u8) -> Option<[u8; BIG_GLYPH_H]> {
    match digit {
        0 => Some([
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ]),
        1 => Some([
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ]),
        2 => Some([
            0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111,
        ]),
        3 => Some([
            0b01110, 0b10001, 0b00001, 0b00110, 0b00001, 0b10001, 0b01110,
        ]),
        4 => Some([
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ]),
        5 => Some([
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ]),
        6 => Some([
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ]),
        7 => Some([
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ]),
        8 => Some([
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ]),
        9 => Some([
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ]),
        _ => None,
    }
}

/// 5x7 bitmap rows for one ASCII letter or mark (bit 4 = left pixel).
#[must_use]
pub const fn big_letter_glyph(ch: u8) -> Option<[u8; BIG_GLYPH_H]> {
    match ch {
        b'A' => Some([
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ]),
        b'B' => Some([
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ]),
        b'C' => Some([
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ]),
        b'D' => Some([
            0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100,
        ]),
        b'E' => Some([
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ]),
        b'F' => Some([
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ]),
        b'G' => Some([
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111,
        ]),
        b'H' => Some([
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ]),
        b'I' => Some([
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ]),
        b'J' => Some([
            0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
        ]),
        b'K' => Some([
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ]),
        b'L' => Some([
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10001, 0b11111,
        ]),
        b'M' => Some([
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ]),
        b'N' => Some([
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ]),
        b'O' => Some([
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ]),
        b'P' => Some([
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ]),
        b'Q' => Some([
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ]),
        b'R' => Some([
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ]),
        b'S' => Some([
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ]),
        b'T' => Some([
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ]),
        b'U' => Some([
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ]),
        b'V' => Some([
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ]),
        b'W' => Some([
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001,
        ]),
        b'X' => Some([
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ]),
        b'Y' => Some([
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ]),
        b'Z' => Some([
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ]),
        b' ' => Some([
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000,
        ]),
        b'-' => Some([
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ]),
        b'.' => Some([
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100,
        ]),
        b':' => Some([
            0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000,
        ]),
        b'!' => Some([
            0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100,
        ]),
        b'/' => Some([
            0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000,
        ]),
        _ => None,
    }
}

/// Bitmap rows for one ASCII byte in the large face: digits, letters
/// (either case), space, and marks. Else blank-but-advancing.
#[must_use]
pub const fn big_glyph_for(ch: u8) -> Option<[u8; BIG_GLYPH_H]> {
    if ch.is_ascii_digit() {
        return big_digit_glyph(ch - b'0');
    }
    big_letter_glyph(ch.to_ascii_uppercase())
}

/// Blit large glyph rows at (x, y); clips to the frame.
fn draw_big_rows(frame: &mut Frame<'_>, x: i32, y: i32, rows: [u8; BIG_GLYPH_H], color: u32) {
    if frame.buf.len() < frame.w * frame.h {
        return;
    }
    for (row, bits) in rows.iter().enumerate() {
        for col in 0..BIG_GLYPH_W {
            if bits & (1 << (BIG_GLYPH_W - 1 - col)) == 0 {
                continue;
            }
            let Some(dx) = x.checked_add(i32::try_from(col).unwrap_or(i32::MAX)) else {
                continue;
            };
            let Some(dy) = y.checked_add(i32::try_from(row).unwrap_or(i32::MAX)) else {
                continue;
            };
            if dx < 0 || dy < 0 || dx >= frame.w as i32 || dy >= frame.h as i32 {
                continue;
            }
            frame.buf[dy as usize * frame.w + dx as usize] = color;
        }
    }
}

/// Draw one large digit of the bitmap fallback face; out-of-range
/// digits draw nothing.
pub fn draw_big_digit(frame: &mut Frame<'_>, x: i32, y: i32, digit: u8, color: u32) {
    let Some(rows) = big_digit_glyph(digit) else {
        return;
    };
    draw_big_rows(frame, x, y, rows, color);
}

/// Draw one large ASCII character of the bitmap fallback face
/// (`big_glyph_for` coverage).
pub fn draw_big_char(frame: &mut Frame<'_>, x: i32, y: i32, ch: u8, color: u32) {
    if let Some(rows) = big_glyph_for(ch) {
        draw_big_rows(frame, x, y, rows, color);
    }
}

/// Pixel width of `text` in the bitmap large face (no trailing
/// spacing): the missing-font fallback of [`big_text_width`].
#[must_use]
pub(crate) fn bitmap_big_text_width(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    text.len() * BIG_GLYPH_ADVANCE - 1
}

/// Draw ASCII `text` in the bitmap large face — the missing-font
/// fallback body of [`draw_big_text`] — and return the x edge.
pub(crate) fn draw_bitmap_big_line(
    frame: &mut Frame<'_>,
    x: i32,
    y: i32,
    text: &str,
    color: u32,
) -> i32 {
    for (i, byte) in text.bytes().enumerate() {
        let Some(dx) = x.checked_add(i32::try_from(i * BIG_GLYPH_ADVANCE).unwrap_or(i32::MAX))
        else {
            break;
        };
        draw_big_char(frame, dx, y, byte, color);
    }
    x.checked_add(i32::try_from(text.len() * BIG_GLYPH_ADVANCE).unwrap_or(i32::MAX))
        .unwrap_or(i32::MAX)
}

/// Pixel width of `value` in bitmap large digits (no trailing
/// spacing): the missing-font fallback of [`big_number_width`].
#[must_use]
pub(crate) fn bitmap_big_number_width(value: u32) -> usize {
    digit_count(value) * BIG_GLYPH_ADVANCE - 1
}

/// Pixel width of `text` with the embedded TTF at
/// [`font::Cell::Result`] (the exe's 8x16 result cell), the bitmap
/// large width when the font asset is missing.
#[must_use]
pub fn big_text_width(text: &str) -> usize {
    font::text_width_cell(text, font::Cell::Result)
}

/// Draw `text` with the embedded TTF at [`font::Cell::Result`],
/// bitmap large fallback when the font asset is missing; returns the
/// x edge after it.
pub fn draw_big_text(frame: &mut Frame<'_>, x: i32, y: i32, text: &str, color: u32) -> i32 {
    font::draw_text_cell(frame, x, y, text, color, font::Cell::Result)
}

/// Pixel width of `value` in decimal at [`font::Cell::Result`] (bitmap
/// large width when the font asset is missing).
#[must_use]
pub fn big_number_width(value: u32) -> usize {
    font::number_width_cell(value, font::Cell::Result)
}

/// Draw `value` in decimal with the embedded TTF at
/// [`font::Cell::Result`]; returns the x edge after the last digit.
pub fn draw_big_number(frame: &mut Frame<'_>, x: i32, y: i32, value: u32, color: u32) -> i32 {
    font::draw_number_cell(frame, x, y, value, color, font::Cell::Result)
}

/// Interior of a panel: rect inset by border_width on every side.
/// Oversized borders collapse to an empty rect at the panel origin.
#[must_use]
pub fn panel_content_rect(rect: &Rect, border_width: u32) -> Rect {
    let inset = i32::try_from(border_width).unwrap_or(i32::MAX);
    let shrink = border_width.saturating_mul(2);
    let Some(x) = rect.x.checked_add(inset) else {
        return Rect {
            x: rect.x,
            y: rect.y,
            w: 0,
            h: 0,
        };
    };
    let Some(y) = rect.y.checked_add(inset) else {
        return Rect {
            x: rect.x,
            y: rect.y,
            w: 0,
            h: 0,
        };
    };
    Rect {
        x,
        y,
        w: rect.w.saturating_sub(shrink),
        h: rect.h.saturating_sub(shrink),
    }
}

/// Paint a border ring of border_width px over rect.
/// Width 0 paints nothing; oversized widths fill the whole rect.
pub fn draw_rect_border(frame: &mut Frame<'_>, rect: &Rect, color: u32, border_width: u32) {
    if border_width == 0 || rect.w == 0 || rect.h == 0 {
        return;
    }
    let edge = border_width.min(rect.w).min(rect.h);
    let Some(bottom_y) = rect
        .y
        .checked_add(i32::try_from(rect.h - edge).unwrap_or(0))
    else {
        return;
    };
    let Some(right_x) = rect
        .x
        .checked_add(i32::try_from(rect.w - edge).unwrap_or(0))
    else {
        return;
    };
    let sides = [
        Rect {
            x: rect.x,
            y: rect.y,
            w: rect.w,
            h: edge,
        },
        Rect {
            x: rect.x,
            y: bottom_y,
            w: rect.w,
            h: edge,
        },
        Rect {
            x: rect.x,
            y: rect.y,
            w: edge,
            h: rect.h,
        },
        Rect {
            x: right_x,
            y: rect.y,
            w: edge,
            h: rect.h,
        },
    ];
    for side in &sides {
        fill_rect(frame, side, color);
    }
}

/// Paint a panel: optional solid fill plus an opaque border ring.
pub fn draw_panel(
    frame: &mut Frame<'_>,
    rect: &Rect,
    fill: Option<u32>,
    border: u32,
    border_width: u32,
) {
    if let Some(color) = fill {
        fill_rect(frame, rect, color);
    }
    draw_rect_border(frame, rect, border, border_width);
}

/// Paint a panel with a translucent fill plus an opaque border ring.
/// Fill alpha 0 skips the fill; 255 is a solid draw_panel.
pub fn draw_panel_alpha(
    frame: &mut Frame<'_>,
    rect: &Rect,
    fill: u32,
    alpha: u8,
    border: u32,
    border_width: u32,
) {
    if alpha == u8::MAX {
        draw_panel(frame, rect, Some(fill), border, border_width);
        return;
    }
    if alpha != 0 {
        fill_rect_alpha(frame, rect, fill, alpha);
    }
    draw_rect_border(frame, rect, border, border_width);
}

// STAND-IN: the exe takes the kind-three draw source
// (docs/pins/ui-draw-1.md:454-455) and the control draw branch
// (`:26-42`, `:459-466`, ev `ecd7.c85c.1d0e.7f0a`...) from the image
// mode word. This client still derives its decoded image form from the
// parsed body layout (`crates/o2jam-file/src/sprites.rs`).
// [`control_image_draw_branch_from_mode_word`] models only the pinned
// mask split and has no live caller; the visible art change on a mode
// switch stays OPEN until the Tier 3 mode-change capture in #1056.

/// One recorded pixel run in a packed image body: a signed offset from
/// the body origin plus consecutive RGB555 words (exe `0x416410`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackedRun<'a> {
    /// Horizontal offset from the staged origin, in native pixels.
    pub offset_x: i16,
    /// Vertical offset from the staged origin, in native pixels.
    pub offset_y: i16,
    /// Consecutive pixels; an empty slice terminates the run list.
    pub pixels: &'a [u16],
}

/// Paint a terminated packed run list at `origin` (exe `0x416410`, VA
/// `0x416410`, file `0x16410`, ev
/// `ev_7075da36700db6a8566838eb8fa08ec252338d71483c2b2c340699edbe48f762`).
/// Each record is `(word_count, offset_x, offset_y, words...)`; the exe
/// copies the run words raw (`memcpy`) with no colour-key test, and a
/// zero word count ends the list. The frame clip is the port's memory
/// bound; `_colorkey` stays in the signature only for callers' sprite
/// key field and is never tested here.
pub fn blit_packed_runs(
    frame: &mut Frame<'_>,
    origin_x: i32,
    origin_y: i32,
    runs: &[PackedRun<'_>],
    _colorkey: u16,
) {
    for run in runs {
        if run.pixels.is_empty() {
            return;
        }
        let Some((x, y)) = add_run_origin(origin_x, origin_y, run.offset_x, run.offset_y) else {
            continue;
        };
        let width = run.pixels.len();
        let sprite = Sprite {
            pixels: run.pixels,
            w: width,
            h: 1,
            stride: width,
        };
        blit_rgb555(frame, &sprite, x, y, None);
    }
}

/// Origin of one run: the staged origin plus its recorded signed offsets.
fn add_run_origin(
    origin_x: i32,
    origin_y: i32,
    offset_x: i16,
    offset_y: i16,
) -> Option<(i32, i32)> {
    let x = origin_x.checked_add(i32::from(offset_x))?;
    let y = origin_y.checked_add(i32::from(offset_y))?;
    Some((x, y))
}

/// Frame selected by the exe's current-frame word (`+0x134`) and
/// bounded by its frame-count word (`+0x11c`, exe `0x41e120`/`0x41e140`).
#[must_use]
pub fn frame_image_for_words(
    frames: &[Rgb555Image],
    index_word: u16,
    count_word: u16,
) -> Option<&Rgb555Image> {
    let count = usize::from(count_word).min(frames.len());
    let index = usize::from(index_word);
    if index < count {
        frames.get(index)
    } else {
        None
    }
}

/// Frames a staged control may animate, bounded by its count word
/// (`+0x148`, exe `0x42f760`). A zero count stages no frames.
#[must_use]
pub fn staged_frame_table_for_count(frames: &[Rgb555Image], count_word: u16) -> &[Rgb555Image] {
    let count = usize::from(count_word).min(frames.len());
    &frames[..count]
}

/// Control image draw branch selected by the exe's mode word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlImageDrawBranch {
    /// Mask clear: ASSUMED to be the first virtual control query in
    /// `0x415730`; next step is the Tier 3 mode-change capture.
    FirstControlQuery,
    /// Mask set: ASSUMED to be the lost-surface fallback query in
    /// `0x415730`; next step is the Tier 3 mode-change capture.
    LostSurfaceFallback,
}

impl ControlImageDrawBranch {
    /// The pinned 4-mask value that selects this branch.
    #[must_use]
    pub const fn selector_word(self) -> u32 {
        match self {
            Self::FirstControlQuery => 0x0000,
            Self::LostSurfaceFallback => 0x0004,
        }
    }
}

/// The only mask the exe keeps from the control mode word (`0x4160e0`).
const IMAGE_MODE_FOUR_MASK: u32 = 0x0004;

/// Select the control draw branch from an exe image mode word.
///
/// `0x42eba0` writes that word at control `+0x54` (ev
/// `ecd7.c85c.1d0e.7f0a.3c06.cae3.0d74.62f1.de57.a716.4a11.46e0.c914.3f3d.92f1.6e77`).
/// `0x4160e0` keeps its 4-mask (ev
/// `7e13.9e65.75d7.62fc.856f.c258.e948.c85c.598e.065d.67ab.75df.f733.6b26.e079.81ad`),
/// and `0x415730` tests that mask (ev
/// `2af6.d9d3.95a1.9654.0503.71a5.d25f.4df9.849a.f0e3.2e13.8ee9.6f54.7030.83d1.d863`).
/// The branch names are ASSUMED from that function's own heading; the
/// Tier 3 mode-change capture is the next step. Mask 0 maps to
/// [`ControlImageDrawBranch::FirstControlQuery`]; mask 4 maps to
/// [`ControlImageDrawBranch::LostSurfaceFallback`]. Other word
/// bits are ignored by the mask getter. The pin names a word, not a
/// width; `u32` carries it without narrowing.
#[must_use]
pub const fn control_image_draw_branch_from_mode_word(mode_word: u32) -> ControlImageDrawBranch {
    if mode_word & IMAGE_MODE_FOUR_MASK == 0 {
        ControlImageDrawBranch::FirstControlQuery
    } else {
        ControlImageDrawBranch::LostSurfaceFallback
    }
}

#[cfg(test)]
mod fidelity_tests {
    use super::*;

    /// seam: port-only alpha helper; the exe control draw arms carry no
    /// blend (OTwo 7.55 identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn blend_edges_keep_endpoints() {
        let src = pack_xrgb(0xFF, 0x00, 0x00);
        let dst = pack_xrgb(0x00, 0x00, 0xFF);
        assert_eq!(blend_xrgb(src, dst, 0), dst);
        assert_eq!(blend_xrgb(src, dst, 255), src);
    }

    /// seam: port-only ink-presence probe tolerance; no exe counterpart
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn near_ink_bands_antialiased_coverage() {
        let ink = pack_xrgb(0xFF, 0xFF, 0xFF);
        assert!(near_xrgb(ink, ink));
        assert!(
            near_xrgb(pack_xrgb(0xC0, 0xC0, 0xC0), ink),
            "75% coverage counts"
        );
        assert!(near_xrgb(pack_xrgb(0xBF, 0xBF, 0xBF), ink));
        assert!(
            !near_xrgb(pack_xrgb(0x80, 0x80, 0x80), ink),
            "half coverage is outside the band"
        );
        assert!(
            !near_xrgb(pack_xrgb(0x00, 0x00, 0x00), ink),
            "black vs white"
        );
        assert!(
            !near_xrgb(pack_xrgb(0xFF, 0x00, 0xFF), ink),
            "channel mismatch"
        );
        let buf = [0u32, 0x0040_4040, pack_xrgb(0xC0, 0xC0, 0xC0)];
        assert!(has_ink_near(&buf, ink));
        assert!(!has_ink_near(&[0u32, 0x0010_2010], ink));
    }

    /// seam: port-only alpha helper; exe has no alpha arm on the control
    /// path (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn blend_half_mixes_channels() {
        let src = pack_xrgb(0xFF, 0xFF, 0xFF);
        assert_eq!(blend_xrgb(src, 0x000000, 128), pack_xrgb(0x80, 0x80, 0x80));
    }

    /// Layer-3 kernel pins (`FUN_00421690`, VA `0x421690`, file `0x21690`,
    /// ev `ev_805e23a6031cfff24161739b8c823345bac1c6c8e0e4c30680ca395cd11478f2`):
    /// 16bpp mask `0xf7de` (15bpp twin `0x7bde`), each half shifted after
    /// masking, source 555->565 (`0x42a970`, ev
    /// `ev_bfe617d846d7e051fdf455597a3e7cabbee35069d8afa17406fdf0741b465ea0`).
    #[test]
    fn layer3_half_average_matches_the_exe_kernel() {
        assert_eq!(
            blend_half_average_565(0x0000, pack_xrgb(255, 255, 255)),
            pack_xrgb(123, 125, 123)
        );
        assert_eq!(
            blend_half_average_565(0x0000, pack_xrgb(100, 150, 200)),
            pack_xrgb(49, 73, 99)
        );
        assert_eq!(
            blend_half_average_565(0x7C00, 0x000000),
            pack_xrgb(123, 0, 0)
        );
        assert_eq!(
            blend_half_average_565(0x001F, 0x000000),
            pack_xrgb(0, 0, 123)
        );
        assert_eq!(
            blend_half_average_565(0x7FFF, pack_xrgb(255, 255, 255)),
            pack_xrgb(247, 251, 247)
        );
    }

    /// The half-average blit touches covered pixels only: the
    /// uncovered middle pixel keeps the venue word, the aliased
    /// zero word averages from black, and a frame-edge column clips.
    /// Exe kernel `FUN_00421690` (ev
    /// `ev_805e23a6031cfff24161739b8c823345bac1c6c8e0e4c30680ca395cd11478f2`).
    #[test]
    fn half_average_blit_inks_only_covered_pixels() {
        let venue = pack_xrgb(100, 150, 200);
        let mut buf = vec![venue; 4 * 2];
        let image = Rgb555Image {
            w: 3,
            h: 1,
            words: vec![0x7D5F, 0x7D5F, 0x7D5F],
        };
        let covered = [false, true, false];
        blit_rgb555_half_average(
            &mut Frame {
                buf: &mut buf,
                w: 4,
                h: 2,
            },
            &image.view(),
            Some(&covered),
            Some(0x7D5F),
            0,
            0,
        );
        assert_eq!(buf[0], venue, "uncovered pixel keeps the venue");
        assert_eq!(buf[1], pack_xrgb(49, 73, 99), "covered pixel halves");
        assert_eq!(buf[2], venue, "uncovered pixel keeps the venue");
        assert_eq!(buf[4], venue, "next row untouched");
    }

    /// seam: port-only translucent fill helper; no exe control-path alpha
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn translucent_fill_blends_inside_only() {
        let mut buf = vec![pack_xrgb(0x00, 0x00, 0xFF); 4 * 4];
        let mut frame = Frame {
            buf: &mut buf,
            w: 4,
            h: 4,
        };
        fill_rect_alpha(
            &mut frame,
            &Rect {
                x: 1,
                y: 1,
                w: 2,
                h: 2,
            },
            pack_xrgb(0xFF, 0x00, 0x00),
            255,
        );
        assert_eq!(frame.buf[5], pack_xrgb(0xFF, 0x00, 0x00));
        assert_eq!(frame.buf[0], pack_xrgb(0x00, 0x00, 0xFF));
        fill_rect_alpha(
            &mut frame,
            &Rect {
                x: 0,
                y: 0,
                w: 4,
                h: 4,
            },
            pack_xrgb(0x00, 0x00, 0x00),
            0,
        );
        assert_eq!(frame.buf[0], pack_xrgb(0x00, 0x00, 0xFF));
    }

    /// seam: port-only blend math (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn half_fill_blends_toward_source() {
        let mut buf = vec![0x000000u32; 1];
        let mut frame = Frame {
            buf: &mut buf,
            w: 1,
            h: 1,
        };
        fill_rect_alpha(
            &mut frame,
            &Rect {
                x: 0,
                y: 0,
                w: 1,
                h: 1,
            },
            pack_xrgb(0xFF, 0xFF, 0xFF),
            128,
        );
        assert_eq!(frame.buf[0], pack_xrgb(0x80, 0x80, 0x80));
    }

    /// seam: port nearest-neighbour scaled blitter (no exe static stretch
    /// kernel; OTwo 7.55 identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn scaled_blit_upscales_single_pixel() {
        let sprite = Sprite {
            pixels: &[0x7C00],
            w: 1,
            h: 1,
            stride: 1,
        };
        let mut buf = vec![0u32; 2 * 2];
        blit_rgb555_scaled(
            &mut Frame {
                buf: &mut buf,
                w: 2,
                h: 2,
            },
            &sprite,
            &Rect {
                x: 0,
                y: 0,
                w: 2,
                h: 2,
            },
            None,
        );
        assert_eq!(buf, vec![pack_xrgb(255, 0, 0); 4]);
    }

    /// Exe colorkey installs only for a nonzero sprite key (`FUN_004249f0`,
    /// VA `0x4249f0`, ev `ev_7075da36700db6a8566838eb8fa08ec252338d71483c2b2c340699edbe48f762`)
    /// and blits clip to the viewport (`FUN_0042b5e0`, ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    /// Seam: scaled blit is port nearest-neighbour.
    #[test]
    fn scaled_blit_skips_colorkey_and_clips() {
        let sprite = Sprite {
            pixels: &[0x7C00, 0x7D5F],
            w: 2,
            h: 1,
            stride: 2,
        };
        let mut buf = vec![0x123456u32; 4];
        blit_rgb555_scaled(
            &mut Frame {
                buf: &mut buf,
                w: 4,
                h: 1,
            },
            &sprite,
            &Rect {
                x: 0,
                y: 0,
                w: 4,
                h: 1,
            },
            Some(0x7D5F),
        );
        let red = pack_xrgb(255, 0, 0);
        assert_eq!(buf, vec![red, red, 0x123456, 0x123456]);
    }

    /// seam: port scaled-blit geometry guard; no exe counterpart
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn scaled_blit_ignores_empty_geometry() {
        let sprite = Sprite {
            pixels: &[0x7C00],
            w: 1,
            h: 1,
            stride: 1,
        };
        let mut buf = vec![0x123456u32; 1];
        blit_rgb555_scaled(
            &mut Frame {
                buf: &mut buf,
                w: 1,
                h: 1,
            },
            &sprite,
            &Rect {
                x: 0,
                y: 0,
                w: 0,
                h: 1,
            },
            None,
        );
        assert_eq!(buf, vec![0x123456u32]);
    }

    /// seam: port scaled alpha blend helper (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn scaled_alpha_blends_toward_sprite() {
        let sprite = Sprite {
            pixels: &[0x7FFF],
            w: 1,
            h: 1,
            stride: 1,
        };
        let mut buf = vec![0x000000u32; 1];
        blit_rgb555_scaled_alpha(
            &mut Frame {
                buf: &mut buf,
                w: 1,
                h: 1,
            },
            &sprite,
            &Rect {
                x: 0,
                y: 0,
                w: 1,
                h: 1,
            },
            None,
            128,
        );
        assert_eq!(buf[0], pack_xrgb(0x80, 0x80, 0x80));
    }

    /// seam: port alpha contract, alpha 0 paints nothing; exe control path
    /// has no alpha arm (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn scaled_alpha_zero_paints_nothing() {
        let sprite = Sprite {
            pixels: &[0x7FFF],
            w: 1,
            h: 1,
            stride: 1,
        };
        let mut buf = vec![0x123456u32; 1];
        blit_rgb555_scaled_alpha(
            &mut Frame {
                buf: &mut buf,
                w: 1,
                h: 1,
            },
            &sprite,
            &Rect {
                x: 0,
                y: 0,
                w: 1,
                h: 1,
            },
            None,
            0,
        );
        assert_eq!(buf, vec![0x123456u32]);
    }

    /// seam: port alpha 255 equals the opaque cover blit; no exe alpha arm
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn cover_alpha_matches_opaque_cover() {
        let image = Rgb555Image::decode(&[0x00, 0x7C, 0xE0, 0x03], 2, 1).unwrap();
        let mut plain = vec![0u32; 2];
        let mut faded = vec![0u32; 2];
        let dest = Rect {
            x: 0,
            y: 0,
            w: 2,
            h: 1,
        };
        blit_image_in_rect(
            &mut Frame {
                buf: &mut plain,
                w: 2,
                h: 1,
            },
            &image,
            0xFFFF,
            &dest,
        );
        blit_image_in_rect_alpha(
            &mut Frame {
                buf: &mut faded,
                w: 2,
                h: 1,
            },
            &image,
            0xFFFF,
            &dest,
            255,
        );
        assert_eq!(plain, faded);
    }

    /// seam: port bitmap fallback face (5x7); exe text uses GDI
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn big_digits_match_their_bitmaps() {
        for digit in 0..10u8 {
            let mut buf = vec![0u32; BIG_GLYPH_W * BIG_GLYPH_H];
            let mut frame = Frame {
                buf: &mut buf,
                w: BIG_GLYPH_W,
                h: BIG_GLYPH_H,
            };
            draw_big_digit(&mut frame, 0, 0, digit, 0xFFFFFF);
            let rows = big_digit_glyph(digit).unwrap();
            for (y, bits) in rows.iter().enumerate() {
                for x in 0..BIG_GLYPH_W {
                    let lit = bits & (1 << (BIG_GLYPH_W - 1 - x)) != 0;
                    assert_eq!(frame.buf[y * BIG_GLYPH_W + x] != 0, lit);
                }
            }
        }
        assert_eq!(big_digit_glyph(10), None);
    }

    /// seam: port bitmap fallback face (5x7)
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn big_letters_match_their_bitmaps() {
        for ch in b'A'..=b'Z' {
            let mut buf = vec![0u32; BIG_GLYPH_W * BIG_GLYPH_H];
            let mut frame = Frame {
                buf: &mut buf,
                w: BIG_GLYPH_W,
                h: BIG_GLYPH_H,
            };
            draw_big_char(&mut frame, 0, 0, ch, 0xFFFFFF);
            let rows = big_letter_glyph(ch).unwrap();
            for (y, bits) in rows.iter().enumerate() {
                for x in 0..BIG_GLYPH_W {
                    let lit = bits & (1 << (BIG_GLYPH_W - 1 - x)) != 0;
                    assert_eq!(frame.buf[y * BIG_GLYPH_W + x] != 0, lit);
                }
            }
        }
    }

    /// seam: port bitmap fallback layout (5x7 advance 6)
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn big_text_lays_out_with_spacing() {
        // Bitmap large face: the missing-font fallback layout.
        let hi = [72u8, 73u8, 33u8];
        let text = core::str::from_utf8(&hi).unwrap();
        assert_eq!(bitmap_big_text_width(text), 3 * BIG_GLYPH_ADVANCE - 1);
        let mut buf = vec![0u32; 20 * BIG_GLYPH_H];
        let mut frame = Frame {
            buf: &mut buf,
            w: 20,
            h: BIG_GLYPH_H,
        };
        let end = font::draw_text_with(None, &mut frame, 0, 0, text, 0xFFFFFF, font::Cell::Result);
        assert_eq!(end, 18);
        assert_eq!(frame.buf[0], 0xFFFFFF);
        assert_eq!(big_glyph_for(97), big_glyph_for(65));
        assert_eq!(big_glyph_for(64), None);
    }

    /// seam: port bitmap fallback decimal layout
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn big_number_renders_without_leading_zeros() {
        assert_eq!(bitmap_big_number_width(0), BIG_GLYPH_W);
        assert_eq!(bitmap_big_number_width(507), 3 * BIG_GLYPH_ADVANCE - 1);
        let mut buf = vec![0u32; 20 * BIG_GLYPH_H];
        let mut frame = Frame {
            buf: &mut buf,
            w: 20,
            h: BIG_GLYPH_H,
        };
        let end = font::draw_number_with(None, &mut frame, 0, 0, 507, 0xFFFFFF, font::Cell::Result);
        assert_eq!(end, 18);
        assert_eq!(frame.buf[0], 0xFFFFFF);
    }

    /// seam: port rect-border helper; no exe counterpart
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn rect_border_paints_only_the_ring() {
        let mut buf = vec![0u32; 4 * 4];
        let mut frame = Frame {
            buf: &mut buf,
            w: 4,
            h: 4,
        };
        draw_rect_border(
            &mut frame,
            &Rect {
                x: 0,
                y: 0,
                w: 4,
                h: 4,
            },
            0xFFFFFF,
            1,
        );
        assert_eq!(frame.buf[0], 0xFFFFFF);
        assert_eq!(frame.buf[5], 0);
        assert_eq!(frame.buf[3 * 4 + 3], 0xFFFFFF);
        draw_rect_border(
            &mut frame,
            &Rect {
                x: 0,
                y: 0,
                w: 4,
                h: 4,
            },
            0xFFFFFF,
            0,
        );
        assert_eq!(frame.buf[5], 0);
    }

    /// seam: port panel inset helper
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn panel_content_insets_by_border() {
        let rect = Rect {
            x: 2,
            y: 2,
            w: 10,
            h: 8,
        };
        assert_eq!(
            panel_content_rect(&rect, 1),
            Rect {
                x: 3,
                y: 3,
                w: 8,
                h: 6
            }
        );
        assert_eq!(panel_content_rect(&rect, 99).w, 0);
    }

    /// seam: port panel paint helper
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn panel_paints_fill_with_opaque_border() {
        let mut buf = vec![0u32; 5 * 5];
        let mut frame = Frame {
            buf: &mut buf,
            w: 5,
            h: 5,
        };
        draw_panel(
            &mut frame,
            &Rect {
                x: 0,
                y: 0,
                w: 5,
                h: 5,
            },
            Some(0x112233),
            0xFFFFFF,
            1,
        );
        assert_eq!(frame.buf[0], 0xFFFFFF);
        assert_eq!(frame.buf[2 * 5 + 2], 0x112233);
    }

    /// seam: port panel alpha helper; no exe alpha arm
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn translucent_panel_blends_fill_keeps_border() {
        let mut buf = vec![0x000000u32; 3 * 3];
        let mut frame = Frame {
            buf: &mut buf,
            w: 3,
            h: 3,
        };
        draw_panel_alpha(
            &mut frame,
            &Rect {
                x: 0,
                y: 0,
                w: 3,
                h: 3,
            },
            pack_xrgb(0xFF, 0xFF, 0xFF),
            128,
            pack_xrgb(0xFF, 0x00, 0x00),
            1,
        );
        assert_eq!(frame.buf[0], pack_xrgb(0xFF, 0x00, 0x00));
        assert_eq!(frame.buf[4], pack_xrgb(0x80, 0x80, 0x80));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// OPEN DEVIATION: primaries agree, but the exe's 16bpp upload path
    /// converts 555 words to 565 (`FUN_0042a970`, VA `0x42a970`, file
    /// `0x2a970`, ev
    /// `ev_bfe617d846d7e051fdf455597a3e7cabbee35069d8afa17406fdf0741b465ea0`),
    /// so 0x03e0 becomes 565 0x07c0 (green 251 under 565->888 expansion); the
    /// port currently uses the 15bpp direct expansion (raw copy path). Next
    /// evidence step: a rendered diff of a green sprite against the 16bpp exe
    /// capture to settle the display path before changing `expand_rgb555`.
    #[test]
    fn expand_maps_primaries() {
        assert_eq!(expand_rgb555(0x7C00), (255, 0, 0));
        assert_eq!(expand_rgb555(0x03E0), (0, 255, 0));
        assert_eq!(expand_rgb555(0x001F), (0, 0, 255));
        assert_eq!(expand_rgb555(0x0000), (0, 0, 0));
    }

    /// seam: port rect-overflow guard; no exe counterpart
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn intersect_rect_treats_over_wide_rect_as_reaching_the_far_edge() {
        // Audit #102-era: a dimension past i32 must not read as
        // disjoint — the wide rect covers the narrow one wherever
        // their spans overlap.
        let wide = Rect {
            x: 0,
            y: 0,
            w: u32::MAX,
            h: 10,
        };
        let narrow = Rect {
            x: 5,
            y: 2,
            w: 8,
            h: 4,
        };
        assert_eq!(
            intersect_rect(&wide, &narrow),
            Some(Rect {
                x: 5,
                y: 2,
                w: 8,
                h: 4,
            }),
            "an over-wide rect intersects every rect inside its span"
        );
        let beyond = Rect {
            x: 5,
            y: 20,
            w: 8,
            h: 4,
        };
        assert!(
            intersect_rect(&wide, &beyond).is_none(),
            "a fully past rect stays disjoint"
        );
    }

    /// seam: port frame-clip helper; exe blits clip to the viewport
    /// (`FUN_0042b5e0`, ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    #[test]
    fn fill_clips_to_frame() {
        let mut buf = vec![0u32; 4 * 4];
        let mut frame = Frame {
            buf: &mut buf,
            w: 4,
            h: 4,
        };
        fill_rect(
            &mut frame,
            &Rect {
                x: -1,
                y: -1,
                w: 3,
                h: 3,
            },
            0xFFFFFF,
        );
        assert_eq!(frame.buf[0], 0xFFFFFF);
        assert_eq!(frame.buf[5], 0xFFFFFF);
        assert_eq!(frame.buf[10], 0);
        assert_eq!(frame.buf[15], 0);
    }

    /// Exe colorkey is installed for a nonzero key only and compared on
    /// the converted pixels (`FUN_004249f0` / `FUN_00422f60` / `FUN_0042ba00`,
    /// ev `ev_7075da36700db6a8566838eb8fa08ec252338d71483c2b2c340699edbe48f762`),
    /// and blits clip to the viewport (`FUN_0042b5e0`, ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    #[test]
    fn blit_skips_colorkey_and_clips() {
        // 2x2 sprite: red, key / green, blue.
        let sprite = Sprite {
            pixels: &[0x7C00, 0x7D5F, 0x03E0, 0x001F],
            w: 2,
            h: 2,
            stride: 2,
        };
        let mut buf = vec![0x123456u32; 3 * 3];
        let mut frame = Frame {
            buf: &mut buf,
            w: 3,
            h: 3,
        };
        blit_rgb555(&mut frame, &sprite, 1, 1, Some(0x7D5F));
        assert_eq!(frame.buf[4], pack_xrgb(255, 0, 0));
        assert_eq!(frame.buf[5], 0x123456);
        assert_eq!(frame.buf[7], pack_xrgb(0, 255, 0));
        assert_eq!(frame.buf[8], pack_xrgb(0, 0, 255));
    }

    /// Exe `FUN_004249f0` installs a DirectDraw source colorkey only when
    /// the stored u16 key field at `+0x11e` is nonzero (`FUN_00422f60` calls
    /// `FUN_0042ba00` only for nonzero keys), so key 0 leaves black opaque
    /// (ev `ev_7075da36700db6a8566838eb8fa08ec252338d71483c2b2c340699edbe48f762`).
    #[test]
    fn zero_color_key_leaves_black_pixels_opaque() {
        // 7.55 installs a source colorkey only for a nonzero stored
        // key (docs/claims-render.md rule 4); key 0 must cover the
        // frame with black, not reveal the earlier layer.
        let sprite = Sprite {
            pixels: &[0x0000, 0x7C00],
            w: 2,
            h: 1,
            stride: 2,
        };
        let mut buf = vec![pack_xrgb(0xFF, 0xFF, 0xFF); 2];
        blit_rgb555(
            &mut Frame {
                buf: &mut buf,
                w: 2,
                h: 1,
            },
            &sprite,
            0,
            0,
            Some(0x0000),
        );
        assert_eq!(buf[0], pack_xrgb(0, 0, 0));
        assert_eq!(buf[1], pack_xrgb(255, 0, 0));
    }

    /// seam: port geometry guard; no exe counterpart
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn blit_rejects_bad_geometry() {
        let mut buf = vec![0u32; 4];
        let mut frame = Frame {
            buf: &mut buf,
            w: 2,
            h: 2,
        };
        let empty = Sprite {
            pixels: &[0u16; 2],
            w: 2,
            h: 2,
            stride: 0,
        };
        blit_rgb555(&mut frame, &empty, 0, 0, None);
        let short = Sprite {
            pixels: &[0u16; 1],
            w: 1,
            h: 1,
            stride: 1,
        };
        blit_rgb555(&mut frame, &short, 5, 5, None);
        assert_eq!(frame.buf, vec![0u32; 4]);
    }

    /// The exe's 480-row note canvas (rows `0..=0x1df`).
    fn highway() -> Rect {
        Rect {
            x: 10,
            y: 0,
            w: 70,
            h: 480,
        }
    }

    /// Exe `FUN_0056eca0` has no cull arm for mode 0 (Full, no ring), file
    /// `0x16eca0`, ev
    /// `ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1`.
    /// seam: pure band helper call; `visible_spans` has no live caller in
    /// the shell now (shell admission uses `exe_curtain_admits` in
    /// `o2jam-shell/src/playing.rs`, covered by
    /// `reverse_dark_mode_four_passes_the_band_switch` and the mode 1/2/3 test).
    #[test]
    fn full_curtain_keeps_the_whole_highway() {
        assert_eq!(
            visible_spans(LaneCurtain::Full, &highway()),
            vec![highway()]
        );
    }

    /// Exe `FUN_0056eca0` mode 1 (hidden ring, `FUN_0056f900` kind 5 -> 1)
    /// returns early only when the note row `> 0xf0`; rows `0..=0xf0` stay
    /// (ev `ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1`).
    #[test]
    fn hidden_curtain_keeps_rows_through_the_240_line() {
        assert_eq!(
            visible_spans(LaneCurtain::Hidden, &highway()),
            vec![Rect {
                x: 10,
                y: 0,
                w: 70,
                h: 241,
            }]
        );
    }

    /// Exe `FUN_0056eca0` mode 2 (sudden ring, kind 6 -> 2) culls when the
    /// note row `< 0xf0`; rows `0xf0..` stay (ev
    /// `ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1`).
    #[test]
    fn sudden_curtain_keeps_rows_from_the_240_line() {
        assert_eq!(
            visible_spans(LaneCurtain::Sudden, &highway()),
            vec![Rect {
                x: 10,
                y: 240,
                w: 70,
                h: 240,
            }]
        );
    }

    /// Exe `FUN_0056eca0` mode 3 (dark ring, kind 7 -> 3) culls `< 0xcc`
    /// and `> 0x113`; rows `204..=275` stay (ev
    /// `ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1`).
    #[test]
    fn dark_curtain_keeps_rows_204_through_275() {
        assert_eq!(
            visible_spans(LaneCurtain::Dark, &highway()),
            vec![Rect {
                x: 10,
                y: 204,
                w: 70,
                h: 72,
            }]
        );
    }

    /// Exe `FUN_0056f900` maps reverse-dark kind 9 to mode 4, and the
    /// `FUN_0056eca0` band switch tests modes 1/2/3 only, so the note draw
    /// keeps the whole highway (ev
    /// `ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1`).
    /// OPEN (overlay only, separate from this note-admission row): the
    /// effect sub-object `FUN_00582980` (modes 5/6) is untraced; next
    /// evidence step: trace the effect overlay and a matched capture.
    #[test]
    fn reverse_dark_mode_is_not_band_culled_by_the_note_dispatcher() {
        assert_eq!(
            visible_spans(LaneCurtain::ReverseDark, &highway()),
            vec![highway()]
        );
    }

    /// Exe bands are absolute note-row thresholds, not fractional heights:
    /// a partial highway intersects each band by the same 0xf0 / 0xcc..=0x113
    /// edges (ev `ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1`).
    #[test]
    fn curtain_bands_pin_the_480_row_thresholds() {
        let partial = Rect {
            x: 10,
            y: 200,
            w: 70,
            h: 100,
        };
        assert_eq!(
            visible_spans(LaneCurtain::Hidden, &partial),
            vec![Rect {
                x: 10,
                y: 200,
                w: 70,
                h: 41,
            }]
        );
        assert_eq!(
            visible_spans(LaneCurtain::Sudden, &partial),
            vec![Rect {
                x: 10,
                y: 240,
                w: 70,
                h: 60,
            }]
        );
        assert_eq!(
            visible_spans(LaneCurtain::Dark, &partial),
            vec![Rect {
                x: 10,
                y: 204,
                w: 70,
                h: 72,
            }]
        );
        assert_eq!(
            visible_spans(LaneCurtain::ReverseDark, &partial),
            vec![partial]
        );
    }

    /// The helper keeps the staged highway extent (lanes 5..193, bottom
    /// 487) and applies the same absolute 480-row boundaries; the shell
    /// maps native rows through `exe_canvas_row` before the band test
    /// (`FUN_0056eca0`, ev
    /// `ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1`).
    #[test]
    fn curtain_spans_keep_the_staged_487_row_highway_extent() {
        let highway = Rect {
            x: 5,
            y: 0,
            w: 188,
            h: 487,
        };
        assert_eq!(
            visible_spans(LaneCurtain::Hidden, &highway),
            vec![Rect {
                x: 5,
                y: 0,
                w: 188,
                h: 241,
            }]
        );
        assert_eq!(
            visible_spans(LaneCurtain::Sudden, &highway),
            vec![Rect {
                x: 5,
                y: 240,
                w: 188,
                h: 247,
            }]
        );
        assert_eq!(
            visible_spans(LaneCurtain::Dark, &highway),
            vec![Rect {
                x: 5,
                y: 204,
                w: 188,
                h: 72,
            }]
        );
        assert_eq!(
            visible_spans(LaneCurtain::ReverseDark, &highway),
            vec![highway]
        );
    }

    /// Seam: an empty highway has no span; the exe canvas is never empty, so
    /// this is the port helper's input guard (seam suffices). The band constants
    /// are `FUN_0056eca0` (ev
    /// `ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1`).
    #[test]
    fn empty_highway_has_no_visible_spans() {
        let flat = Rect {
            x: 0,
            y: 0,
            w: 70,
            h: 0,
        };
        assert!(visible_spans(LaneCurtain::Sudden, &flat).is_empty());
    }

    /// Seam: clip-span blitter guard. The exe blit clips to the viewport
    /// (`FUN_0042b5e0`, file `0x2b5e0`, ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`);
    /// the clip rect rides the optional argument. Sudden span starts at row
    /// 240 and the dark span is 204..=275 (`FUN_0056eca0`).
    #[test]
    fn clipped_blit_drops_pixels_outside_the_curtain() {
        // 1x4 red note strip blitted across the Sudden span's top edge.
        let sprite = Sprite {
            pixels: &[0x7C00, 0x7C00, 0x7C00, 0x7C00],
            w: 1,
            h: 4,
            stride: 1,
        };
        let red = pack_xrgb(255, 0, 0);
        let span = visible_spans(
            LaneCurtain::Sudden,
            &Rect {
                x: 0,
                y: 0,
                w: 1,
                h: 480,
            },
        );
        assert_eq!(span.len(), 1);
        let mut buf = vec![0u32; 480];
        let mut frame = Frame {
            buf: &mut buf,
            w: 1,
            h: 480,
        };
        blit_rgb555_clipped(&mut frame, &sprite, 0, 238, None, span.first());
        let lit: Vec<usize> = frame
            .buf
            .iter()
            .enumerate()
            .filter(|(_, pixel)| **pixel == red)
            .map(|(row, _)| row)
            .collect();
        assert_eq!(lit, vec![240, 241]);
    }

    /// seam: clip argument absent equals plain viewport blit; exe viewport
    /// clip `FUN_0042b5e0` (ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    #[test]
    fn clipped_blit_without_clip_matches_plain_blit() {
        let sprite = Sprite {
            pixels: &[0x7C00, 0x03E0],
            w: 2,
            h: 1,
            stride: 2,
        };
        let mut plain = vec![0u32; 2];
        let mut clipped = vec![0u32; 2];
        blit_rgb555(
            &mut Frame {
                buf: &mut plain,
                w: 2,
                h: 1,
            },
            &sprite,
            0,
            0,
            None,
        );
        blit_rgb555_clipped(
            &mut Frame {
                buf: &mut clipped,
                w: 2,
                h: 1,
            },
            &sprite,
            0,
            0,
            None,
            None,
        );
        assert_eq!(plain, clipped);
    }

    /// seam: port bitmap micro fallback face (3x5)
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn all_digits_match_their_bitmaps() {
        for digit in 0..10u8 {
            let mut buf = vec![0u32; GLYPH_W * GLYPH_H];
            let mut frame = Frame {
                buf: &mut buf,
                w: GLYPH_W,
                h: GLYPH_H,
            };
            draw_digit(&mut frame, 0, 0, digit, 0xFFFFFF);
            let rows = digit_glyph(digit).unwrap();
            for (y, bits) in rows.iter().enumerate() {
                for x in 0..GLYPH_W {
                    let lit = bits & (1 << (GLYPH_W - 1 - x)) != 0;
                    assert_eq!(frame.buf[y * GLYPH_W + x] != 0, lit, "{digit} at {x},{y}");
                }
            }
        }
        assert_eq!(digit_glyph(10), None);
    }

    /// seam: port bitmap micro glyph frame clip
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn digit_draw_clips_off_frame() {
        let mut buf = vec![0u32; 2 * 2];
        let mut frame = Frame {
            buf: &mut buf,
            w: 2,
            h: 2,
        };
        draw_digit(&mut frame, -1, -1, 8, 0xFFFFFF);
        draw_digit(&mut frame, 0, 0, 10, 0xFFFFFF);
        assert_eq!(frame.buf, vec![0, 0xFFFFFF, 0xFFFFFF, 0xFFFFFF]);
    }

    /// seam: port bitmap micro decimal layout
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn number_renders_decimal_without_leading_zeros() {
        // Bitmap micro face: the missing-font fallback layout.
        let mut buf = vec![0u32; 12 * GLYPH_H];
        let mut frame = Frame {
            buf: &mut buf,
            w: 12,
            h: GLYPH_H,
        };
        let end = font::draw_number_with(None, &mut frame, 0, 0, 507, 0xFFFFFF, font::Cell::Box);
        assert_eq!(end, 12);
        assert_eq!(bitmap_micro_number_width(507), 11);
        assert_eq!(bitmap_micro_number_width(0), GLYPH_W);
        // '5' top bar, gap column, '0' top-left pixel.
        assert_eq!(frame.buf[0], 0xFFFFFF);
        assert_eq!(frame.buf[3], 0);
        assert_eq!(frame.buf[4], 0xFFFFFF);
        assert_eq!(frame.buf[8], 0xFFFFFF);
    }

    /// seam: port bitmap micro letter face
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn all_letters_match_their_bitmaps() {
        for ch in b'A'..=b'Z' {
            let mut buf = vec![0u32; GLYPH_W * GLYPH_H];
            let mut frame = Frame {
                buf: &mut buf,
                w: GLYPH_W,
                h: GLYPH_H,
            };
            draw_char(&mut frame, 0, 0, ch, 0xFFFFFF);
            let rows = letter_glyph(ch).unwrap();
            for (y, bits) in rows.iter().enumerate() {
                for x in 0..GLYPH_W {
                    let lit = bits & (1 << (GLYPH_W - 1 - x)) != 0;
                    assert_eq!(frame.buf[y * GLYPH_W + x] != 0, lit, "{ch} at {x},{y}");
                }
            }
        }
    }

    /// seam: port bitmap face lowercase folding and undrawable mark
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn lowercase_maps_to_upper() {
        assert_eq!(glyph_for(b'a'), glyph_for(b'A'));
        assert_eq!(glyph_for(b'z'), glyph_for(b'Z'));
        assert_eq!(glyph_for(b'5'), digit_glyph(5));
        assert_eq!(glyph_for(b'@'), None);
    }

    /// seam: port bitmap micro line layout (3 px glyph + 1 px gap)
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn text_lays_out_with_spacing() {
        // Bitmap micro face: the missing-font fallback layout.
        let mut buf = vec![0u32; 16 * GLYPH_H];
        let mut frame = Frame {
            buf: &mut buf,
            w: 16,
            h: GLYPH_H,
        };
        let end = font::draw_text_with(None, &mut frame, 0, 0, "HI!", 0xFFFFFF, font::Cell::Box);
        assert_eq!(end, 12);
        assert_eq!(bitmap_micro_text_width("HI!"), 11);
        assert_eq!(bitmap_micro_text_width(""), 0);
        // 'H' stems, gap column, 'I' top bar.
        assert_eq!(frame.buf[0], 0xFFFFFF);
        assert_eq!(frame.buf[3], 0);
        assert_eq!(frame.buf[4], 0xFFFFFF);
        assert_eq!(frame.buf[5], 0xFFFFFF);
        assert_eq!(frame.buf[6], 0xFFFFFF);
    }

    /// seam: port modern rasterizer contract (owner decision: GDI replaced
    /// by embedded Noto subset; exe pins cells only, `FUN_0041c860` /
    /// `FUN_004e47a0` ev
    /// `ev_8b8272876a80635d75b9019784167cb8fcb68df97f25682447a13ced45302ef0`).
    #[test]
    fn text_draws_through_the_embedded_ttf() {
        let mut buf = vec![0u32; 32 * 24];
        let mut frame = Frame {
            buf: &mut buf,
            w: 32,
            h: 24,
        };
        let end = draw_text(&mut frame, 0, 0, "OK", 0xFFFFFF);
        assert_eq!(
            end,
            i32::try_from(font::text_width_cell("OK", font::Cell::Box)).unwrap_or(0)
        );
        assert!(buf.iter().any(|pixel| *pixel != 0));
    }

    /// seam: port rasterizer undrawable byte advances blank
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn text_skips_undrawable_bytes_blank() {
        let mut buf = vec![0u32; 8 * GLYPH_H];
        let mut frame = Frame {
            buf: &mut buf,
            w: 8,
            h: GLYPH_H,
        };
        font::draw_text_with(None, &mut frame, 0, 0, "A@", 0xFFFFFF, font::Cell::Box);
        assert_eq!(frame.buf[0], 0);
        assert_eq!(frame.buf[1], 0xFFFFFF);
        assert!(frame.buf[4..8].iter().all(|pixel| *pixel == 0));
    }

    /// Exe reads sprite frames as little-endian 16-bit words
    /// (`FUN_004249f0`, ev
    /// `ev_7075da36700db6a8566838eb8fa08ec252338d71483c2b2c340699edbe48f762`);
    /// the RGB555 enum decode is the port frame codec.
    #[test]
    fn rgb555_image_decodes_and_blits() {
        // 2x1: red, green (little-endian words).
        let image = Rgb555Image::decode(&[0x00, 0x7C, 0xE0, 0x03], 2, 1).unwrap();
        assert_eq!(image.words, vec![0x7C00, 0x03E0]);
        let mut buf = vec![0u32; 2];
        let mut frame = Frame {
            buf: &mut buf,
            w: 2,
            h: 1,
        };
        blit_rgb555(&mut frame, &image.view(), 0, 0, None);
        assert_eq!(frame.buf, vec![pack_xrgb(255, 0, 0), pack_xrgb(0, 255, 0)]);
    }

    /// seam: port frame-size guard; no exe counterpart
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn rgb555_image_rejects_size_mismatch() {
        assert_eq!(Rgb555Image::decode(&[0x00, 0x00], 2, 1), None);
        assert_eq!(
            Rgb555Image::decode(&[], 0, 0).unwrap().words,
            Vec::<u16>::new()
        );
    }

    /// seam: port JPEG album-art RGB888 holder; no exe counterpart
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn rgb888_image_requires_exact_byte_count() {
        assert!(Rgb888Image::from_rgb888(&[1, 2, 3, 4, 5], 2, 1).is_none());
        let image = Rgb888Image::from_rgb888(&[10, 20, 30, 40, 50, 60], 2, 1).unwrap();
        assert_eq!(image.rgb(0, 0), (10, 20, 30));
        assert_eq!(image.rgb(1, 0), (40, 50, 60));
        assert_eq!(image.rgb(9, 9), (0, 0, 0));
    }

    /// seam: port RGB888 cover blit
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn rgb888_blit_lands_and_clips() {
        // 2x1: red, green — blitted at (1, 0) over a 3x1 frame.
        let image = Rgb888Image::from_rgb888(&[0xFF, 0, 0, 0, 0xFF, 0], 2, 1).unwrap();
        let mut buf = vec![0x123456u32; 3];
        let mut frame = Frame {
            buf: &mut buf,
            w: 3,
            h: 1,
        };
        blit_rgb888(&mut frame, &image, 1, 0);
        assert_eq!(
            buf,
            vec![0x123456, pack_xrgb(255, 0, 0), pack_xrgb(0, 255, 0)]
        );
    }

    /// seam: port RGB888 geometry guard
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn rgb888_blit_ignores_empty_geometry() {
        let image = Rgb888Image::from_rgb888(&[1, 2, 3], 1, 1).unwrap();
        let mut buf = vec![0x123456u32; 4];
        let mut frame = Frame {
            buf: &mut buf,
            w: 2,
            h: 2,
        };
        blit_rgb888(&mut frame, &image, 5, 5);
        let empty = Rgb888Image::from_rgb888(&[], 0, 0).unwrap();
        blit_rgb888(&mut frame, &empty, 0, 0);
        assert_eq!(buf, vec![0x123456u32; 4]);
    }

    /// seam: port nearest-neighbour stretch helper
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn stretch_doubles_each_pixel() {
        let src = vec![0xAA, 0xBB, 0xCC, 0xDD];
        let mut dst = vec![0u32; 4 * 4];
        stretch_blit(&mut dst, 4, 4, &src, 2, 2);
        assert_eq!(
            dst,
            vec![
                0xAA, 0xAA, 0xBB, 0xBB, 0xAA, 0xAA, 0xBB, 0xBB, 0xCC, 0xCC, 0xDD, 0xDD, 0xCC, 0xCC,
                0xDD, 0xDD,
            ]
        );
    }

    /// seam: port nearest-neighbour stretch helper
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn stretch_shrinks_from_top_left_samples() {
        let src: Vec<u32> = (0..16).collect();
        let mut dst = vec![0u32; 2 * 2];
        stretch_blit(&mut dst, 2, 2, &src, 4, 4);
        assert_eq!(dst, vec![0, 2, 8, 10]);
    }

    /// seam: port stretch geometry guard
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn stretch_ignores_bad_geometry() {
        let mut dst = vec![0u32; 4];
        stretch_blit(&mut dst, 0, 2, &[1, 2, 3, 4], 2, 2);
        stretch_blit(&mut dst, 2, 2, &[1, 2], 2, 2);
        assert_eq!(dst, vec![0u32; 4]);
    }

    /// seam: port bitmap micro zero glyph
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn number_zero_renders_single_glyph() {
        let mut buf = vec![0u32; GLYPH_W * GLYPH_H];
        let mut frame = Frame {
            buf: &mut buf,
            w: GLYPH_W,
            h: GLYPH_H,
        };
        font::draw_number_with(None, &mut frame, 0, 0, 0, 0xFFFFFF, font::Cell::Box);
        assert_eq!(frame.buf[0], 0xFFFFFF);
        assert_eq!(frame.buf[1], 0xFFFFFF);
        assert_eq!(frame.buf[2], 0xFFFFFF);
        assert_eq!(frame.buf[4], 0);
    }

    /// seam: port bridge only; the exe pairs each entry's rect by
    /// ordinal `(code & 0xfff) - 1` (`FUN_00548640`, dossier
    /// `ev_3a869bb7…`), never by position (docs/claims-render.md verdict 5).
    #[test]
    fn bind_bridges_codes_sprites_and_rects_in_order() {
        let rects = vec![
            Rect {
                x: 0,
                y: 0,
                w: 10,
                h: 10,
            },
            Rect {
                x: 20,
                y: 20,
                w: 10,
                h: 10,
            },
        ];
        let bound = bind_controls(&[0x20, 0x50], &[true, false], &rects);
        assert_eq!(bound.len(), 2);
        assert_eq!(bound[0].code, 0x20);
        assert!(bound[0].has_sprite);
        assert_eq!(bound[0].rect, rects[0]);
        assert_eq!(bound[1].rect, rects[1]);
    }

    /// seam: port bridge truncates to the shortest input; the exe ordinal
    /// pairing is `FUN_00548640` (ev_3a869bb7…), not positional.
    #[test]
    fn bind_bridges_inputs_positionally_truncating_short() {
        // Positional bridge: zip stops at the shortest input, so
        // fewer rects than entries leaves extras unlaid-out.
        let rects = vec![Rect {
            x: 1,
            y: 2,
            w: 3,
            h: 4,
        }];
        let bound = bind_controls(&[1, 2, 3], &[true, true, true], &rects);
        assert_eq!(bound.len(), 1);
        assert_eq!(bound[0].code, 1);
    }

    /// seam: port corner-to-rect helper
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn corners_build_sized_rects() {
        let rect = rect_from_corners(30, 3, 612, 595);
        assert_eq!(
            rect,
            Rect {
                x: 30,
                y: 3,
                w: 582,
                h: 592
            }
        );
        assert_eq!(rect_from_corners(5, 5, 5, 9).w, 0);
        assert_eq!(rect_from_corners(9, 9, 5, 5).w, 0);
    }

    /// seam: port legacy scaler identity at 800x600; the exe canvas is
    /// native 800x600 (`FUN_00415c80`/`FUN_00415ca0`, ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    #[test]
    fn scale_keeps_native_identity() {
        let rect = Rect {
            x: 100,
            y: 150,
            w: 200,
            h: 120,
        };
        assert_eq!(scale_rect_to_frame(&rect, 800, 600), rect);
    }

    /// seam: port legacy scaler
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn scale_shrinks_proportionally() {
        let rect = Rect {
            x: 400,
            y: 300,
            w: 800,
            h: 600,
        };
        assert_eq!(
            scale_rect_to_frame(&rect, 80, 60),
            Rect {
                x: 40,
                y: 30,
                w: 80,
                h: 60
            }
        );
    }

    /// seam: port native compose keeps the rect verbatim
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn native_dest_keeps_verbatim_rect() {
        let rect = Rect {
            x: 100,
            y: 150,
            w: 200,
            h: 120,
        };
        assert_eq!(native_dest(&rect), rect);
    }

    /// Exe canvas is 800x600 (`FUN_00415c80` width / `FUN_00415ca0` height,
    /// ev `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    #[test]
    fn native_frame_detection_matches_800x600() {
        assert!(is_native_frame(800, 600));
        assert!(!is_native_frame(80, 60));
    }

    /// seam: port window presentation geometry; exe is fixed 800x600
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn native_present_fits_wide_window_with_side_bars() {
        assert_eq!(
            native_present(1600, 900),
            Some(NativePresent {
                offset_x: 200,
                offset_y: 0,
                draw_w: 1200,
                draw_h: 900,
            })
        );
    }

    /// seam: port window presentation geometry
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn native_present_fits_tall_window_with_top_bars() {
        assert_eq!(
            native_present(600, 800),
            Some(NativePresent {
                offset_x: 0,
                offset_y: 175,
                draw_w: 600,
                draw_h: 450,
            })
        );
    }

    /// seam: port presentation geometry guard
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn native_present_rejects_zero_window() {
        assert_eq!(native_present(0, 600), None);
        assert_eq!(native_present(800, 0), None);
    }

    /// seam: port window presentation scaler
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn present_native_frame_letterboxes_and_scales_content() {
        let native_w = usize::try_from(NATIVE_WIDTH).unwrap();
        let native_h = usize::try_from(NATIVE_HEIGHT).unwrap();
        let mut native = vec![0x111111u32; native_w * native_h];
        native[0] = 0xFF0000;
        let mut window = vec![0x222222u32; 1600 * 900];
        assert!(present_native_frame(
            &mut window,
            1600,
            900,
            &native,
            0x000000
        ));
        assert_eq!(window[0], 0x000000);
        assert_eq!(window[200], 0xFF0000);
        assert!(!present_native_frame(
            &mut window,
            0,
            900,
            &native,
            0x000000
        ));
    }

    /// Presenter seam (`docs/channel-fill.md`): the exe issues no backbuffer
    /// clear, so stale native pixels stay visible and present copies them
    /// verbatim (OTwo 7.55 identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn present_native_frame_preserves_stale_pixels_verbatim() {
        // Pinned presenter policy (`docs/channel-fill.md`): the exe
        // issues no backbuffer clear, so a stale frame stays visible
        // and present must copy it exactly instead of clearing it.
        let native_w = usize::try_from(NATIVE_WIDTH).unwrap();
        let native_h = usize::try_from(NATIVE_HEIGHT).unwrap();
        let native: Vec<u32> = (0..native_w * native_h)
            .map(|index| u32::try_from(index).unwrap_or(u32::MAX) | 0x00C0_C0C0)
            .collect();
        let mut window = vec![0x00DE_AD00u32; native_w * native_h];
        assert!(present_native_frame(
            &mut window,
            native_w,
            native_h,
            &native,
            0x000000
        ));
        assert_eq!(window, native);
    }

    /// seam: port centering helper
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn center_places_box_mid_frame() {
        assert_eq!(
            center_rect(4, 2, 10, 8),
            Rect {
                x: 3,
                y: 3,
                w: 4,
                h: 2
            }
        );
        assert_eq!(
            center_rect(20, 20, 10, 8),
            Rect {
                x: 0,
                y: 0,
                w: 10,
                h: 8
            }
        );
    }

    /// seam: port cover blit equals plane blit at same size
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn cover_matches_plain_blit_at_same_size() {
        let image = Rgb555Image::decode(&[0x00, 0x7C, 0xE0, 0x03], 2, 1).unwrap();
        let mut buf = vec![0u32; 2];
        blit_image_in_rect(
            &mut Frame {
                buf: &mut buf,
                w: 2,
                h: 1,
            },
            &image,
            0xFFFF,
            &Rect {
                x: 0,
                y: 0,
                w: 2,
                h: 1,
            },
        );
        assert_eq!(buf, vec![pack_xrgb(255, 0, 0), pack_xrgb(0, 255, 0)]);
    }

    /// seam: port nearest-neighbour cover blit; nonzero key rule
    /// `FUN_004249f0`/`FUN_0042ba00` (ev
    /// `ev_7075da36700db6a8566838eb8fa08ec252338d71483c2b2c340699edbe48f762`).
    #[test]
    fn cover_stretches_and_skips_colorkey() {
        // 2x1 red/key stretched over 4x1: key columns stay background.
        let image = Rgb555Image::decode(&[0x00, 0x7C, 0x5F, 0x7D], 2, 1).unwrap();
        let mut buf = vec![0x123456u32; 4];
        blit_image_in_rect(
            &mut Frame {
                buf: &mut buf,
                w: 4,
                h: 1,
            },
            &image,
            0x7D5F,
            &Rect {
                x: 0,
                y: 0,
                w: 4,
                h: 1,
            },
        );
        let red = pack_xrgb(255, 0, 0);
        assert_eq!(buf, vec![red, red, 0x123456, 0x123456]);
    }

    /// seam: port cover geometry guard
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn cover_ignores_empty_targets() {
        let image = Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap();
        let mut buf = vec![0x123456u32; 4];
        blit_image_in_rect(
            &mut Frame {
                buf: &mut buf,
                w: 2,
                h: 2,
            },
            &image,
            0xFFFF,
            &Rect {
                x: 0,
                y: 0,
                w: 0,
                h: 2,
            },
        );
        assert_eq!(buf, vec![0x123456u32; 4]);
    }

    /// Scene layers paint file order back to front; the exe child-array
    /// walk ascends index 0..count-1 (`FUN_0050dea0`, file `0x50dea0`, ev
    /// `ev_9bb9528191b0391234fc9c4f954deba06f59830735dae32c735105fc174127b9`).
    #[test]
    fn scene_layers_paint_back_to_front() {
        let red = Rgb555Image::decode(&[0x00, 0x7C, 0x00, 0x7C], 2, 1).unwrap();
        let green = Rgb555Image::decode(&[0xE0, 0x03, 0xE0, 0x03], 2, 1).unwrap();
        let mut buf = vec![0u32; 2];
        paint_scene_layers(
            &mut Frame {
                buf: &mut buf,
                w: 2,
                h: 1,
            },
            0x000000,
            &[
                SceneLayer {
                    image: &red,
                    colorkey: 0xFFFF,
                    dest: Rect {
                        x: 0,
                        y: 0,
                        w: 2,
                        h: 1,
                    },
                },
                SceneLayer {
                    image: &green,
                    colorkey: 0xFFFF,
                    dest: Rect {
                        x: 1,
                        y: 0,
                        w: 1,
                        h: 1,
                    },
                },
            ],
        );
        assert_eq!(buf[0], pack_xrgb(255, 0, 0));
        assert_eq!(buf[1], pack_xrgb(0, 255, 0));
    }

    /// seam: port anchor-footprint helper
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn anchor_rect_marks_native_footprint() {
        assert_eq!(
            rect_at_anchor(241, 206, 318, 187),
            Rect {
                x: 241,
                y: 206,
                w: 318,
                h: 187,
            }
        );
        assert_eq!(
            rect_at_anchor(751, 554, 42, 42),
            rect_from_corners(751, 554, 793, 596)
        );
    }

    /// Exe anchored draw adds the frame-record signed offsets at +0/+2 to
    /// the staged position (`FUN_0041df80`, file `0x1df80`, ev
    /// `ev_58a98252c65476253d78c6be1980c4a6155d59f547f31d90fda44547c8d9b64c`),
    /// clips to the viewport (`FUN_0042b5e0`, ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    #[test]
    fn anchor_blit_lands_byte_exact_on_matching_rect() {
        let image = Rgb555Image::decode(&[0x00, 0x7C, 0xE0, 0x03], 2, 1).unwrap();
        let mut buf = vec![0u32; 4 * 2];
        blit_anchor_in_rect(
            &mut Frame {
                buf: &mut buf,
                w: 4,
                h: 2,
            },
            &image,
            1,
            0,
            0xFFFF,
            &Rect {
                x: 1,
                y: 0,
                w: 2,
                h: 1,
            },
        );
        assert_eq!(buf[1], pack_xrgb(255, 0, 0));
        assert_eq!(buf[2], pack_xrgb(0, 255, 0));
        assert_eq!(buf[0], 0);
        assert_eq!(buf[3], 0);
    }

    /// Exe blit clips to the viewport bounds, never the bound `.bnd` rect
    /// (`FUN_0042b5e0`, file `0x2b5e0`, ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    #[test]
    fn anchor_blit_clips_to_viewport_not_rect() {
        // The exe draw has no rect bound: the green pixel beyond the
        // bound rect paints, and only the frame edge clips.
        let image = Rgb555Image::decode(&[0x00, 0x7C, 0x5F, 0x7D, 0xE0, 0x03], 3, 1).unwrap();
        let mut buf = vec![0x123456u32; 4];
        blit_anchor_in_rect(
            &mut Frame {
                buf: &mut buf,
                w: 4,
                h: 1,
            },
            &image,
            0,
            0,
            0x7D5F,
            &Rect {
                x: 0,
                y: 0,
                w: 2,
                h: 1,
            },
        );
        assert_eq!(buf[0], pack_xrgb(255, 0, 0));
        assert_eq!(buf[1], 0x123456);
        assert_eq!(buf[2], pack_xrgb(0, 255, 0));
        assert_eq!(buf[3], 0x123456);
    }

    /// Exe draw never reads the bound rect; viewport-only clip
    /// (`FUN_0041df80` ev
    /// `ev_58a98252c65476253d78c6be1980c4a6155d59f547f31d90fda44547c8d9b64c`,
    /// `FUN_0042b5e0` ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    #[test]
    fn anchor_blit_paints_even_with_empty_bound_rect() {
        let image = Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap();
        let mut buf = vec![0x123456u32; 4];
        blit_anchor_in_rect(
            &mut Frame {
                buf: &mut buf,
                w: 2,
                h: 2,
            },
            &image,
            0,
            0,
            0xFFFF,
            &Rect {
                x: 0,
                y: 0,
                w: 0,
                h: 2,
            },
        );
        assert_eq!(buf[0], pack_xrgb(255, 0, 0));
        assert_eq!(buf[1], 0x123456);
    }

    /// seam: port anchored-blit geometry guard
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn anchor_blit_ignores_empty_geometry() {
        let image = Rgb555Image::decode(&[], 0, 0).unwrap();
        let mut buf = vec![0x123456u32; 4];
        blit_anchor_in_rect(
            &mut Frame {
                buf: &mut buf,
                w: 2,
                h: 2,
            },
            &image,
            0,
            0,
            0xFFFF,
            &Rect {
                x: 0,
                y: 0,
                w: 2,
                h: 2,
            },
        );
        assert_eq!(buf, vec![0x123456u32; 4]);
    }

    /// Exe `FUN_0041df80` adds the frame record's signed x/y offsets
    /// (`+0x0`/`+0x2`, stride `0x14`) to the staged position (ev
    /// `ev_58a98252c65476253d78c6be1980c4a6155d59f547f31d90fda44547c8d9b64c`).
    #[test]
    fn anchored_blit_adds_signed_anchor_to_position() {
        // Frame-record +0/+2 anchors are signed offsets from the
        // staged position, not absolute coordinates.
        let image = Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap();
        let mut buf = vec![0x123456u32; 5 * 5];
        blit_image_anchored(
            &mut Frame {
                buf: &mut buf,
                w: 5,
                h: 5,
            },
            &image,
            3,
            3,
            -2,
            1,
            0xFFFF,
        );
        assert_eq!(buf[4 * 5 + 1], pack_xrgb(255, 0, 0));
        assert_eq!(buf[3 * 5 + 3], 0x123456);
    }

    /// Exe blit clips to the viewport only (`FUN_0042b5e0`, ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    #[test]
    fn anchored_blit_clips_to_frame_only() {
        let image = Rgb555Image::decode(&[0x00, 0x7C, 0xE0, 0x03], 2, 1).unwrap();
        let mut buf = vec![0x123456u32; 2];
        blit_image_anchored(
            &mut Frame {
                buf: &mut buf,
                w: 2,
                h: 1,
            },
            &image,
            1,
            0,
            0,
            0,
            0xFFFF,
        );
        assert_eq!(buf[0], 0x123456);
        assert_eq!(buf[1], pack_xrgb(255, 0, 0));
    }

    /// Exe converts every 16bpp pixel and the stored key 555->565
    /// (`FUN_0042a970` ev
    /// `ev_bfe617d846d7e051fdf455597a3e7cabbee35069d8afa17406fdf0741b465ea0`;
    /// `FUN_004249f0` ev
    /// `ev_7075da36700db6a8566838eb8fa08ec252338d71483c2b2c340699edbe48f762`),
    /// so the compare is on decoded pixels; both encodes are injective on
    /// 555 words; the port's direct 555 expansion is the OPEN display-depth
    /// convention noted on `expand_maps_primaries`.
    #[test]
    fn anchor_blit_compares_colorkey_after_decode() {
        // The authored key 0x7D5F is the file's u16 field: the compare
        // runs on decoded colors, so the 565 re-encode 0xFA9F never
        // matches the 555 key while the raw 0x7D5F word does.
        let image = Rgb555Image::decode(&[0x5F, 0x7D, 0x9F, 0xFA, 0x5F, 0x7D], 3, 1).unwrap();
        let mut buf = vec![0x123456u32; 3];
        blit_anchor_in_rect(
            &mut Frame {
                buf: &mut buf,
                w: 3,
                h: 1,
            },
            &image,
            0,
            0,
            0x7D5F,
            &Rect {
                x: 0,
                y: 0,
                w: 3,
                h: 1,
            },
        );
        assert_eq!(buf[0], 0x123456);
        assert_ne!(buf[1], 0x123456, "the raw 565-shaped word stays opaque");
        assert_eq!(buf[1] >> 16, 247, "red is stable across 555/565 expansion");
        assert_eq!(
            buf[1] & 0xFF,
            255,
            "blue is stable across 555/565 expansion"
        );
        assert_eq!(buf[2], 0x123456);
    }

    /// Exe anchored draw paints 1:1 at the staged position (anchor offsets
    /// added, no stretch; `FUN_0041df80`, ev
    /// `ev_58a98252c65476253d78c6be1980c4a6155d59f547f31d90fda44547c8d9b64c`)
    /// and clips to the viewport (`FUN_0042b5e0`, ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    #[test]
    fn native_scene_paints_layers_one_to_one_at_positions() {
        // Scene layers draw 1:1 at dest.x/dest.y: a 3x1 layer over a
        // 1x1 dest extent paints all three pixels, unstretched.
        let native_w = usize::try_from(NATIVE_WIDTH).unwrap();
        let native_h = usize::try_from(NATIVE_HEIGHT).unwrap();
        let strip = Rgb555Image::decode(&[0x00, 0x7C, 0x00, 0x7C, 0xE0, 0x03], 3, 1).unwrap();
        let mut buf = vec![0u32; native_w * native_h];
        paint_native_scene(
            &mut Frame {
                buf: &mut buf,
                w: native_w,
                h: native_h,
            },
            0x000000,
            &[SceneLayer {
                image: &strip,
                colorkey: 0xFFFF,
                dest: Rect {
                    x: 10,
                    y: 20,
                    w: 1,
                    h: 1,
                },
            }],
        );
        assert_eq!(buf[20 * native_w + 10], pack_xrgb(255, 0, 0));
        assert_eq!(buf[20 * native_w + 11], pack_xrgb(255, 0, 0));
        assert_eq!(buf[20 * native_w + 12], pack_xrgb(0, 255, 0));
    }

    /// Exe paints layers in file order (child array 0..count-1,
    /// `FUN_0050dea0`, ev
    /// `ev_9bb9528191b0391234fc9c4f954deba06f59830735dae32c735105fc174127b9`).
    #[test]
    fn native_scene_paints_file_order_over_background() {
        let native_w = usize::try_from(NATIVE_WIDTH).unwrap_or(0);
        let native_h = usize::try_from(NATIVE_HEIGHT).unwrap_or(0);
        let red = Rgb555Image::decode(&[0x00, 0x7C, 0x00, 0x7C], 2, 1).unwrap();
        let green = Rgb555Image::decode(&[0xE0, 0x03, 0xE0, 0x03], 2, 1).unwrap();
        let mut buf = vec![0u32; native_w * native_h];
        let painted = paint_native_scene(
            &mut Frame {
                buf: &mut buf,
                w: native_w,
                h: native_h,
            },
            0x000000,
            &[
                SceneLayer {
                    image: &red,
                    colorkey: 0xFFFF,
                    dest: Rect {
                        x: 0,
                        y: 0,
                        w: 2,
                        h: 1,
                    },
                },
                SceneLayer {
                    image: &green,
                    colorkey: 0xFFFF,
                    dest: Rect {
                        x: 1,
                        y: 0,
                        w: 1,
                        h: 1,
                    },
                },
            ],
        );
        assert!(painted);
        assert_eq!(buf[0], pack_xrgb(255, 0, 0));
        assert_eq!(buf[1], pack_xrgb(0, 255, 0));
        assert_eq!(buf[native_w], 0x000000);
    }

    /// Exe colorkey skip is installed only for a nonzero stored key
    /// (`FUN_004249f0` ev
    /// `ev_7075da36700db6a8566838eb8fa08ec252338d71483c2b2c340699edbe48f762`);
    /// the stretch sampler is the port nearest-neighbour helper.
    #[test]
    fn stretch_blit_rgb555_skips_the_staged_portrait_backdrop_key() {
        let key = 0x5294_u16;
        let ink_word = 0x1234_u16;
        let ink = decoded_xrgb(ink_word);
        let src = vec![key, ink_word];
        let sprite = Sprite {
            pixels: &src,
            w: 2,
            h: 1,
            stride: 2,
        };
        let mut buf = vec![0x0102_0304_u32; 4];
        stretch_blit_rgb555(
            &mut Frame {
                buf: &mut buf,
                w: 2,
                h: 2,
            },
            &sprite,
            0,
            0,
            2,
            2,
            Some(key),
        );
        assert_eq!(buf[0], 0x0102_0304, "key pixel leaves the card face");
        assert_eq!(buf[1], ink);
        assert_eq!(buf[2], 0x0102_0304);
        assert_eq!(buf[3], ink);
    }

    /// seam: port native-canvas guard (exe canvas 800x600 via `FUN_00415c80`/
    /// `FUN_00415ca0`, ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    #[test]
    fn native_scene_rejects_off_size_frames() {
        let mut buf = vec![0x123456u32; 8 * 8];
        let painted = paint_native_scene(
            &mut Frame {
                buf: &mut buf,
                w: 8,
                h: 8,
            },
            0x000000,
            &[],
        );
        assert!(!painted);
        assert_eq!(buf, vec![0x123456u32; 8 * 8]);
    }

    /// Exe `FUN_00416410` (VA `0x416410`, file `0x16410`, ev
    /// `ev_7075da36700db6a8566838eb8fa08ec252338d71483c2b2c340699edbe48f762`):
    /// each run record is `(word_count, offset_x, offset_y, words...)`;
    /// the record copy is a raw `memcpy` with no colour-key test and a zero
    /// word count ends the list. Caller `FUN_00416250` (file `0x16250`) adds
    /// the signed offsets to the point; frame clipping is the port bound.
    /// Seam: pure pixel copy; no live caller in this crate.
    #[test]
    fn packed_run_blit_lands_each_run_at_its_recorded_offsets() {
        let runs = [
            PackedRun {
                offset_x: 1,
                offset_y: 2,
                pixels: &[0x7C00, 0x7D5F],
            },
            PackedRun {
                offset_x: -1,
                offset_y: 1,
                pixels: &[0x03E0],
            },
            PackedRun {
                offset_x: 9,
                offset_y: 9,
                pixels: &[],
            },
            PackedRun {
                offset_x: 5,
                offset_y: 5,
                pixels: &[0x001F],
            },
        ];
        let mut buf = vec![0x123456u32; 16 * 16];
        blit_packed_runs(
            &mut Frame {
                buf: &mut buf,
                w: 16,
                h: 16,
            },
            3,
            3,
            &runs,
            0x7D5F,
        );
        assert_eq!(buf[5 * 16 + 4], pack_xrgb(255, 0, 0));
        assert_eq!(
            buf[5 * 16 + 5],
            pack_xrgb(255, 82, 255),
            "the raw run copies the stored word without a colour-key test"
        );
        assert_eq!(buf[4 * 16 + 2], pack_xrgb(0, 255, 0));
        assert_eq!(
            buf[8 * 16 + 8],
            0x123456,
            "a zero-length record ends the list"
        );
    }

    /// Exe `FUN_0041e120` (VA `0x41e120`, file `0x1e120`, ev
    /// `ev_58a98252c65476253d78c6be1980c4a6155d59f547f31d90fda44547c8d9b64c`)
    /// returns the current-frame word at `+0x134`; `FUN_0041e0f0` writes it
    /// only when `index < FUN_0041e140` (`+0x11c` frame count).
    /// Seam: frame selection is pure arithmetic; no live caller here.
    #[test]
    fn exe_frame_index_word_selects_the_painted_frame() {
        let first = Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap();
        let second = Rgb555Image::decode(&[0xE0, 0x03], 1, 1).unwrap();
        let frames = [first, second];
        let selected = frame_image_for_words(&frames, 1, 2).unwrap();
        assert_eq!(selected.words, vec![0x03E0]);

        let mut buf = vec![0x123456u32; 1];
        blit_image_at(
            &mut Frame {
                buf: &mut buf,
                w: 1,
                h: 1,
            },
            selected,
            0,
            0,
            0xFFFF,
        );
        assert_eq!(buf[0], pack_xrgb(0, 255, 0));
    }

    /// Exe `FUN_0041e140` reads the u16 frame count at `+0x11c`; the index
    /// write `FUN_0041e0f0` admits only `index < count` (fresh batch ev
    /// `ev_58a98252c65476253d78c6be1980c4a6155d59f547f31d90fda44547c8d9b64c`).
    /// Seam: the count bound is pure arithmetic; no live caller here.
    #[test]
    fn frame_count_word_clamps_the_animation_to_the_staged_bodies() {
        let frames = [Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap()];
        assert_eq!(
            frame_image_for_words(&frames, 0, 1).map(|image| image.words[0]),
            Some(0x7C00)
        );
        assert_eq!(frame_image_for_words(&frames, 7, 1), None);
        assert_eq!(frame_image_for_words(&frames, 0, 0), None);
    }

    /// Exe control staging `FUN_0042fcd0` (VA `0x42fcd0`, file `0x2fcd0`)
    /// copies the body frame count (`FUN_0041e140`) into control `+0x148`
    /// through `FUN_0042f760`; `FUN_0042f870`/`FUN_0042f040` clamp and wrap
    /// the current frame against `+0x148` (fresh batch ev
    /// `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7`).
    /// Seam: the count bound is pure arithmetic; no live caller here.
    #[test]
    fn control_count_word_bounds_the_staged_frame_table() {
        let frames: Vec<Rgb555Image> = (0..3)
            .map(|_| Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap())
            .collect();
        assert_eq!(staged_frame_table_for_count(&frames, 2).len(), 2);
        assert!(staged_frame_table_for_count(&frames, 0).is_empty());
    }
}

#[cfg(test)]
mod image_draw_mode_tests {
    use super::*;

    /// Exe keeps only the 4-bit of control `+0x54` (`FUN_004160e0`, file
    /// `0x160e0`) and branches on it in `FUN_00415730` (fresh batch ev
    /// `ev_7075da36700db6a8566838eb8fa08ec252338d71483c2b2c340699edbe48f762`).
    /// The branch names stay OPEN until the Tier 3 mode-change capture.
    #[test]
    fn mode_word_four_mask_split_is_pinned_and_branch_names_are_assumed() {
        // Tier 0: this exercises only the pure mask-to-branch seam.
        // It does not prove a booted control reaches the branch; the
        // Tier 3 mode-change capture in #1056 is the next step.
        // Docs/pins/ui-draw-1.md:26-42,459-466: `0x42eba0` writes
        // +0x54, `0x4160e0` keeps the 4-mask, and `0x415730` tests it.
        // The pins establish that the word at +0x54 is tested
        // through its 4-mask and that two branches are keyed on it.
        // The NAME given to each mask value is ASSUMED from
        // `0x415730`'s own heading and stays OPEN until the Tier 3
        // mode-change capture. The mask yields only 0 and 4; no
        // other value is invented. Full-word values with other bits
        // set collapse onto those two masks; their art effect stays
        // OPEN until that capture.
        let pinned_cases = [
            (0x0000_u32, 0x0000_u32),
            (0x0004_u32, 0x0004_u32),
            (0x0104_u32, 0x0004_u32),
            (0x0007_u32, 0x0004_u32),
        ];
        for (mode_word, expected_selector_word) in pinned_cases {
            assert_eq!(
                control_image_draw_branch_from_mode_word(mode_word).selector_word(),
                expected_selector_word,
                "wrong branch for mode word {mode_word:#06x}"
            );
        }
    }
}
