//! Avatar figure: decoded sprite-55 images, drawable on results.
//!
//! One parsed body becomes one figure: every raw-RGB555 image is
//! decoded at its record anchor, strided atlases contribute their
//! animation frames (see [`AvatarFigure::from_sprite55_strided`]),
//! prefixed `.oji` bodies compose their row spans onto full frames
//! (see [`AvatarFigure::from_sprite55_prefixed`]), `.oja` effect
//! animations decode their row-group planes per frame — tabulated
//! records plus the recordless trailing frames (see
//! [`AvatarFigure::from_oja55`]) — and anything else (the compressed
//! `.oji` outlier frames) is skipped — their codec is still TBD in
//! `o2jam-file`. Equipped parts stack on as extra bodies; which
//! filenames those are comes from [`pick_wear_sprites`].

use std::collections::HashMap;

use o2jam_file::{
    classify_sprite, find_opi_entry, opi_entry_body, pair_entries_with_rects,
    resolve_sprite_entry_with_variant, AvatarItemTable, Bnd, BndRect, ControlBlock, ControlEntry,
    ControlList, Oja55, Oja55Frame, Oja55TrailingFrame, OpiEntry, PlacedControl, Sprite55,
    Sprite55Prefixed, Sprite55RowSpan, Sprite55Strided, SpriteResolution,
};
use o2jam_net::CharacterInfo;
use o2jam_render::{
    blit_rgb555, blit_rgb555_clipped, blit_rgb555_half_average, rect_from_corners,
    scale_rect_to_frame, stretch_blit_rgb555, Frame, Rect, Rgb555Image,
};

/// Canonical colour-key word the prefixed zero key aliases to at
/// staging ([`AvatarFigure::with_prefixed_zero_key_as_colorkey`]).
const PREFIXED_ZERO_ALIAS: u16 = 0x7D5F;

/// Archive body name for a table filename: same stem, `.ojs`
/// container (the table spells `.oji`).
fn archive_name(filename: &str) -> String {
    match filename.rsplit_once('.') {
        Some((stem, _)) => format!("{stem}.ojs"),
        None => filename.to_owned(),
    }
}

/// Frames of the common breathing body shape (12 chained frames,
/// `docs/equip.md`: face, hair, base body, bottom, and shoes carry 12;
/// the instrument poses carry 12 as well).
pub const AVATAR_BREATHING_FRAME_COUNT: usize = 12;
/// Paint-clock ms per worn-avatar animation step. Pinned from the exe
/// (`docs/equip.md`): CAvatar's constructor (VA `0x52b290`) stores
/// `0x42` = 66 ms at `+0x1f0`, and its paint (VA `0x52b9b0`) advances
/// the phase by `elapsed / 66`. A 12-frame body therefore advances one
/// frame per 66 ms (792 ms per breathing cycle).
pub const AVATAR_BREATHING_TICK_MS: u64 = 66;
/// Steps of the worn-avatar animation phase: the exe wraps the counter
/// at `0x30` = 48 (`docs/equip.md`), so one full phase cycle is
/// 48 * 66 ms = 3168 ms.
pub const AVATAR_ANIMATION_PHASE_COUNT: usize = 48;

/// Animation phase for a paint instant: one step per
/// [`AVATAR_BREATHING_TICK_MS`] of paint-clock time, wrapping over
/// [`AVATAR_ANIMATION_PHASE_COUNT`]. Every worn part reads this one
/// phase, so all parts advance together (`docs/equip.md`).
#[must_use]
pub fn avatar_animation_phase(now_ms: u64) -> usize {
    (usize::try_from(now_ms / AVATAR_BREATHING_TICK_MS).unwrap_or(0)) % AVATAR_ANIMATION_PHASE_COUNT
}

/// Frame one worn part body shows at `phase`, mirroring the exe's
/// frame rule (paint VA `0x52b9b0`, REA asm ev_52f016af…): the count
/// word (`FUN_0041e140`, `+0x11c`) above the phase shows the phase;
/// otherwise only 12- and 24-frame bodies wrap (`phase % count`),
/// the frame variable then bumps 0 -> 1 before the setter
/// (`FUN_0041e0f0`, clamp-reject at `+0x134`), and every other
/// length asks for frame 1 — accepted above count 1, rejected for a
/// one-image body (`I` idle sleeves and torso), which holds frame 0.
#[must_use]
fn worn_part_frame(phase: usize, frame_count: usize) -> usize {
    if frame_count > phase {
        phase
    } else if frame_count == AVATAR_BREATHING_FRAME_COUNT
        || frame_count == 2 * AVATAR_BREATHING_FRAME_COUNT
    {
        let remainder = phase % frame_count;
        if remainder == 0 {
            1
        } else {
            remainder
        }
    } else if frame_count > 1 {
        1
    } else {
        0
    }
}

/// One composited part: image plus its record anchor offset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FigureLayer {
    /// Decoded pixels.
    pub image: Rgb555Image,
    /// Placement anchor from the sprite record.
    pub dx: i32,
    /// Placement anchor from the sprite record.
    pub dy: i32,
    /// Transparent colour key of the source body.
    pub colorkey: u16,
    /// Row-group span membership, row-major over the canvas
    /// (`w * h` long when present): the prefixed and `.oja`
    /// decoders fill it from their stored spans, because the exe's
    /// span kernels (`FUN_00421ed0`/`FUN_00421690`/`FUN_004219d0`,
    /// evidence `ev_ee0f99f8…`) paint covered pixels only and the
    /// canvas word alone cannot tell a covered zero from an
    /// uncovered one. Empty means every pixel is covered (flat
    /// bodies store no spans).
    pub covered: Vec<bool>,
}

impl FigureLayer {
    /// One `.oja` animation frame pasted onto its full `w*h` canvas:
    /// the stored transparent word 0 clears the canvas (`.oja`
    /// headers carry no colour-key word; claims A12 key `0x0000`),
    /// and each pixel-plane row span pastes at its `(x, y)` — the
    /// plane layout chains through the container parser
    /// ([`o2jam_file::parse_oja55`]). The record anchor becomes the
    /// layer anchor (negative anchors mark centred effects). The
    /// per-pixel alpha plane (claims C7: read straight after the
    /// pixels, uploaded raw) stays out — the layer model has no alpha
    /// channel yet, so frames paste opaque like the prefixed bodies
    /// and the intensity pass rides
    /// [`o2jam_file::Oja55Frame::alpha`] for a blended paint.
    #[must_use]
    pub(crate) fn from_oja_frame(frame: &Oja55Frame<'_>) -> Self {
        let (image, covered) = oja_canvas(frame.w, frame.h, &frame.rows);
        Self {
            image,
            dx: i32::from(frame.x),
            dy: i32::from(frame.y),
            colorkey: 0x0000,
            covered,
        }
    }

    /// One recordless `.oja` trailing frame (frames past the record
    /// table; `Playing_Effect_Jam.oja` frames 10..15) pasted like a
    /// tabulated frame. No record exists, so the layer anchor is the
    /// body-wide `(0, 0)` every tabulated Jam record carries —
    /// inherited, never invented. The canvas-row mask plane rides
    /// [`o2jam_file::Oja55TrailingFrame::alpha`] unblended, like the
    /// tabulated alpha.
    #[must_use]
    pub(crate) fn from_oja_trailing_frame(frame: &Oja55TrailingFrame<'_>) -> Self {
        let (image, covered) = oja_canvas(frame.w, frame.h, &frame.rows);
        Self {
            image,
            dx: 0,
            dy: 0,
            colorkey: 0x0000,
            covered,
        }
    }
}

/// Paste `.oja` row spans onto a zero-cleared `w*h` canvas: the
/// stored transparent word 0 clears the canvas (`.oja` headers carry
/// no colour-key word; claims A12 key `0x0000`) and each row span
/// pastes at its `(x, y)`. The parser guarantees spans stay inside
/// their row, so uncovered pixels stay transparent — nothing is
/// invented. Returns the canvas plus its span-membership mask.
fn oja_canvas(w: u16, h: u16, rows: &[Sprite55RowSpan<'_>]) -> (Rgb555Image, Vec<bool>) {
    let mut words = vec![0u16; usize::from(w) * usize::from(h)];
    let mut covered = vec![false; usize::from(w) * usize::from(h)];
    for span in rows {
        let base = usize::from(span.y) * usize::from(w) + usize::from(span.x);
        let (pairs, _) = span.pixels.as_chunks::<2>();
        for (index, pair) in pairs.iter().enumerate() {
            words[base + index] = u16::from_le_bytes(*pair);
            covered[base + index] = true;
        }
    }
    (
        Rgb555Image {
            w: usize::from(w),
            h: usize::from(h),
            words,
        },
        covered,
    )
}

/// Drawable decoded sprite-55 body: layers painted back to front at
/// their anchors (single-image bodies are unaffected; whether
/// multi-image plain bodies are layers or animation frames is OPEN —
/// true animation lives in the strided/`.oja` types).
#[derive(Debug, Clone, Default)]
pub struct AvatarFigure {
    /// Layers in paint order.
    layers: Vec<FigureLayer>,
    /// Contiguous layer runs stacked per source body, in paint order:
    /// one entry per body the figure stacked (ticket #193 — the live
    /// kit mixes 12-frame breathing bodies with single-frame bodies,
    /// so the painter selects the breathing frame per run instead of
    /// gating on the flat layer count). Empty runs never appear.
    part_lens: Vec<usize>,
    /// Paint-clock ms at which this figure was constructed (the exe's
    /// CAvatar ctor stores `global_now` at `+0x1f4`). The breathing
    /// phase reads elapsed since this instant. Defaults to 0 for
    /// figures staged at boot. ev_0354fb65 (FUN_0052b180).
    pub(crate) born_ms: u64,
}

impl PartialEq for AvatarFigure {
    fn eq(&self, other: &Self) -> bool {
        self.layers == other.layers && self.part_lens == other.part_lens
    }
}

impl Eq for AvatarFigure {}

impl AvatarFigure {
    /// Record the paint-clock ms at which this figure was constructed
    /// (the exe's CAvatar ctor stores `global_now` at `+0x1f4`,
    /// ev_0354fb65). Returns self for chaining at the load seam.
    #[must_use]
    pub fn with_born_ms(mut self, born_ms: u64) -> Self {
        self.born_ms = born_ms;
        self
    }
}

impl AvatarFigure {
    /// Decode every raw image at its record anchor; empty when none
    /// decodes.
    #[must_use]
    pub fn from_sprite55(sprite: &Sprite55<'_>) -> Self {
        let layers = sprite
            .images
            .iter()
            .filter(|image| sprite.is_raw_rgb555(image))
            .filter_map(|image| {
                Rgb555Image::decode(sprite.pixel_data(image), image.w as usize, image.h as usize)
                    .map(|decoded| FigureLayer {
                        image: decoded,
                        dx: i32::from(image.x),
                        dy: i32::from(image.y),
                        colorkey: sprite.colorkey,
                        covered: Vec::new(),
                    })
            })
            .collect();
        Self::from_layers(layers)
    }

    /// Decode one animation frame of a sprite-55 body as a single
    /// layer. Set-item cards show one pose frame, not the whole
    /// breathing run that [`Self::from_sprite55`] stacks.
    #[must_use]
    fn from_sprite55_frame(sprite: &Sprite55<'_>, frame: usize) -> Self {
        let Some(image) = sprite.images.get(frame) else {
            return Self::default();
        };
        if !sprite.is_raw_rgb555(image) {
            return Self::default();
        }
        let Some(decoded) =
            Rgb555Image::decode(sprite.pixel_data(image), image.w as usize, image.h as usize)
        else {
            return Self::default();
        };
        Self::from_layers(vec![FigureLayer {
            image: decoded,
            dx: i32::from(image.x),
            dy: i32::from(image.y),
            colorkey: sprite.colorkey,
            covered: Vec::new(),
        }])
    }

    /// Decode one pose frame with its anchor relative to a reference
    /// frame. The set-card painter pins the reference frame's image
    /// origin; another phase moves by the difference between the two
    /// records' anchors, as the exe's anchor-additive blit does
    /// (`docs/parity/shop-cart-pose.md`).
    #[must_use]
    fn from_sprite55_frame_relative_to(
        sprite: &Sprite55<'_>,
        frame: usize,
        reference: usize,
    ) -> Self {
        let mut figure = Self::from_sprite55_frame(sprite, frame);
        if let (Some(layer), Some(reference_image)) =
            (figure.layers.first_mut(), sprite.images.get(reference))
        {
            layer.dx -= i32::from(reference_image.x);
            layer.dy -= i32::from(reference_image.y);
        }
        figure
    }

    /// Stack decoded layers as one body run: single-frame bodies stay
    /// one entry, 12-frame breathing bodies stay twelve. Empty bodies
    /// stage nothing, never an empty run.
    fn from_layers(layers: Vec<FigureLayer>) -> Self {
        Self {
            part_lens: if layers.is_empty() {
                Vec::new()
            } else {
                vec![layers.len()]
            },
            layers,
            born_ms: 0,
        }
    }

    /// Decode every animation frame of a strided atlas: one layer per
    /// parser frame in stored order (record-major,
    /// [`Sprite55Strided::frame_data`]), each at its record anchor
    /// under the atlas colour key. Records sharing an anchor are
    /// animation frames — the `Note_Click` bodies pin that reading —
    /// so a single-frame view cuts through [`Self::layers_through`]
    /// (the exe image control paints one frame per view, loader
    /// default frame 0).
    #[must_use]
    pub fn from_sprite55_strided(sprite: &Sprite55Strided<'_>) -> Self {
        let mut layers = Vec::new();
        for image in &sprite.images {
            if !sprite.is_raw_rgb555(image) {
                continue;
            }
            for frame in 0..sprite.frames_per_image {
                if let Some(decoded) = Rgb555Image::decode(
                    sprite.frame_data(image, frame),
                    image.w as usize,
                    image.h as usize,
                ) {
                    layers.push(FigureLayer {
                        image: decoded,
                        dx: i32::from(image.x),
                        dy: i32::from(image.y),
                        colorkey: sprite.colorkey,
                        covered: Vec::new(),
                    });
                }
            }
        }
        Self::from_layers(layers)
    }

    /// Decode every frame of a `.oja` effect animation (codec gap ⑤):
    /// one layer per tabulated frame at its record anchor, then one
    /// layer per recordless trailing frame at the body-wide `(0, 0)`
    /// anchor — the tap/hold/jam frames chain through the container's
    /// plane layout ([`o2jam_file::parse_oja55`]); the paste helpers
    /// carry the canvas and the alpha caveats. For
    /// `Playing_Effect_Jam.oja` this yields all sixteen stored
    /// frames (ten tabulated + six recordless); gameplay consumers
    /// that stage the record table only (the Playing skin) keep the
    /// ten exe-visible frames.
    #[must_use]
    pub fn from_oja55(animation: &Oja55<'_>) -> Self {
        let mut layers: Vec<FigureLayer> = animation
            .frames
            .iter()
            .map(FigureLayer::from_oja_frame)
            .collect();
        layers.extend(
            animation
                .trailing_frames
                .iter()
                .map(FigureLayer::from_oja_trailing_frame),
        );
        Self::from_layers(layers)
    }

    /// Decode every image of a prefixed body onto its full `w*h`
    /// canvas: the container colour key clears the canvas, then each
    /// row span pastes at its `(x, y)` — the parser guarantees spans
    /// stay inside their rows, and pixels no span covers stay
    /// colour-key (`Playing_Loding_Lankview.oji` trims both sides of
    /// its bottom rows for rounded corners; nothing is invented). One
    /// layer per image (a frame is one surface) at its record anchor
    /// under the container colour key.
    #[must_use]
    pub fn from_sprite55_prefixed(sprite: &Sprite55Prefixed<'_>) -> Self {
        let layers = sprite
            .images
            .iter()
            .zip(&sprite.rows)
            .map(|(image, rows)| {
                let mut words = vec![sprite.colorkey; image.w as usize * image.h as usize];
                let mut covered = vec![false; image.w as usize * image.h as usize];
                for span in rows {
                    let base = span.y as usize * image.w as usize + span.x as usize;
                    let (pairs, _) = span.pixels.as_chunks::<2>();
                    for (index, pair) in pairs.iter().enumerate() {
                        words[base + index] = u16::from_le_bytes(*pair);
                        covered[base + index] = true;
                    }
                }
                FigureLayer {
                    image: Rgb555Image {
                        w: image.w as usize,
                        h: image.h as usize,
                        words,
                    },
                    dx: i32::from(image.x),
                    dy: i32::from(image.y),
                    colorkey: sprite.colorkey,
                    covered,
                }
            })
            .collect();
        Self::from_layers(layers)
    }

    /// Map a prefixed body's zero transparent word to the canonical
    /// colorkey word before staging. All ten shipped `.oji` bodies store
    /// key `0` and use zero words for transparent pixels; the renderer's
    /// load-time source-key rule (7.55 `DXSurface::Load`, nonzero keys
    /// only) would otherwise paint those pixels as opaque black.
    #[must_use]
    pub fn with_prefixed_zero_key_as_colorkey(mut self) -> Self {
        for layer in &mut self.layers {
            if layer.colorkey == 0 {
                layer.colorkey = PREFIXED_ZERO_ALIAS;
                for word in &mut layer.image.words {
                    if *word == 0 {
                        *word = PREFIXED_ZERO_ALIAS;
                    }
                }
            }
        }
        self
    }

    /// Stack an extra layer on top (equipped parts resolve here).
    /// The layer joins the topmost body run, so a lone stack keeps
    /// the flat selection shape it always had.
    pub fn push_layer(&mut self, layer: FigureLayer) {
        self.layers.push(layer);
        if let Some(top) = self.part_lens.last_mut() {
            *top += 1;
        } else {
            self.part_lens.push(1);
        }
    }

    /// Stack a decoded body on top as its own run (worn parts resolve
    /// here): its layers keep their frame count apart from the bodies
    /// below, so mixed 12-frame and single-frame kits animate per
    /// part. Empty bodies stage nothing.
    pub fn push_body(&mut self, body: AvatarFigure) {
        if body.layers.is_empty() {
            return;
        }
        let mut offset = 0;
        for &run in &body.part_lens {
            self.layers
                .extend_from_slice(&body.layers[offset..offset + run]);
            self.part_lens.push(run);
            offset += run;
        }
        debug_assert_eq!(offset, body.layers.len());
    }

    /// Decoded layer count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.layers.len()
    }

    /// Contiguous body-run lengths in paint order (one per stacked
    /// body). Exposed for kit-structure diagnostics and guards.
    #[must_use]
    pub fn part_lens(&self) -> &[usize] {
        &self.part_lens
    }

    /// One decoded layer in paint order (`None` past the end).
    /// Number-font bodies decode one layer per digit, so digit
    /// painters index here instead of re-stacking the whole body.
    #[must_use]
    pub fn layer(&self, index: usize) -> Option<&FigureLayer> {
        self.layers.get(index)
    }

    /// Layer indices for one record of each stacked body run. A
    /// single-body sprite yields one index (`record`, clamped inside
    /// the run); a multi-body kit keeps one frame per body run. The
    /// exe image control paints one current frame
    /// (`FUN_0042f040`, record `frame - 1` through `FUN_0042fff0` →
    /// `FUN_0041df80`, REA `ev_3006426f6d677debba6410989ea02ae8389aadfa634b3a260d54022e0ae43682`),
    /// and a frame of 0 skips the draw entirely.
    #[must_use]
    pub fn body_frame_layers(&self, record: usize) -> Vec<usize> {
        if self.part_lens.is_empty() {
            if self.layers.is_empty() {
                return Vec::new();
            }
            return vec![record.min(self.layers.len() - 1)];
        }
        let mut indices = Vec::with_capacity(self.part_lens.len());
        let mut offset = 0usize;
        for &len in &self.part_lens {
            if len > 0 {
                indices.push(offset + record.min(len - 1));
            }
            offset += len;
        }
        indices
    }

    /// One selected record cut as a one-layer figure: the caller has
    /// already resolved the exe frame `record + 1`, so the shared
    /// default-frame painter blits only that record. An out-of-range
    /// index returns an empty figure (never invented art).
    #[must_use]
    pub fn only_frame(&self, index: usize) -> Self {
        let Some(layer) = self.layers.get(index) else {
            return Self {
                layers: Vec::new(),
                part_lens: Vec::new(),
                born_ms: self.born_ms,
            };
        };
        Self {
            layers: vec![layer.clone()],
            part_lens: vec![1],
            born_ms: self.born_ms,
        }
    }

    /// The single-frame view of a multi-frame body: layers `0..=last`
    /// only. The exe image control paints one frame per view (the view
    /// draws the current frame's surface, `docs/ui-draw.md` steps 3–6;
    /// a frame setter swaps the image, it never stacks frames), so a
    /// mode-family frame cut loads through this
    /// ([`playing_member_frame`]).
    #[must_use]
    pub fn layers_through(&self, last: usize) -> Self {
        let take = last.saturating_add(1);
        let mut layers = Vec::new();
        let mut part_lens = Vec::new();
        let mut offset = 0;
        for &run in &self.part_lens {
            if offset >= take {
                break;
            }
            let len = run.min(take - offset);
            if len > 0 {
                layers.extend_from_slice(&self.layers[offset..offset + len]);
                part_lens.push(len);
            }
            offset += run;
        }
        Self {
            layers,
            part_lens,
            born_ms: self.born_ms,
        }
    }

    /// Whether any layer carries a nonzero record anchor. Such a body
    /// authors its own absolute position (see
    /// [`placement_view_origin`]), so a bound rect never moves it;
    /// bodies without any anchor take their position from their
    /// placement's rect alone.
    #[must_use]
    pub fn has_anchor_offset(&self) -> bool {
        self.layers
            .iter()
            .any(|layer| layer.dx != 0 || layer.dy != 0)
    }

    /// Whether any layer decoded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    /// Pixel extent covering every layer anchor plus size.
    #[must_use]
    pub fn extent(&self) -> (usize, usize) {
        let (mut w, mut h) = (0usize, 0usize);
        for layer in &self.layers {
            w = w.max(layer.dx.max(0) as usize + layer.image.w);
            h = h.max(layer.dy.max(0) as usize + layer.image.h);
        }
        (w, h)
    }

    /// Anchored-extent top-left: the smallest layer anchor per axis
    /// (`(0, 0)` for an empty figure). Together with [`Self::extent`]
    /// this is the on-canvas box the layered body covers, so seat-
    /// based painters can center the whole figure, not its first
    /// layer.
    ///
    /// Visible-box origin: the smallest layer anchor per axis with
    /// no `(0, 0)` floor, so painters hanging the figure somewhere
    /// new (the result row slot) land its drawn pixels, not the
    /// canvas origin its layers were authored against. `(0, 0)` for
    /// an empty figure.
    #[must_use]
    pub fn visible_origin(&self) -> (i32, i32) {
        let mut origin: Option<(i32, i32)> = None;
        for layer in &self.layers {
            origin = Some(match origin {
                Some((x, y)) => (x.min(layer.dx), y.min(layer.dy)),
                None => (layer.dx, layer.dy),
            });
        }
        origin.unwrap_or((0, 0))
    }
    /// Paint so the visible box centers in `seat`: the drawn-content
    /// box ([`Self::visible_origin`]..[`Self::extent`]) centers per
    /// axis on the native canvas, and every layer blits 1:1 at its
    /// anchor offset from the visible origin. Empty figures paint
    /// nothing. The Room panel and the waiting seats use this — the
    /// worn figure's layers carry `avatar.opa` canvas anchors with
    /// all-positive minima, so centering the whole authoring canvas
    /// shoved the figure past the slot's edges (ticket #171); the
    /// content box lands the head-to-feet stack inside its slot.
    /// Non-positive anchor minima keep the extent-centered box
    /// exactly, like [`Self::paint_extent_centered`].
    pub fn paint_visible_centered(
        &self,
        frame: &mut Frame<'_>,
        seat: &Rect,
        frame_w: usize,
        frame_h: usize,
        now_ms: u64,
    ) {
        if self.layers.is_empty() {
            return;
        }
        let (extent_w, extent_h) = self.extent();
        let (origin_x, origin_y) = self.visible_origin();
        // Visible box centered in the seat, on the native canvas:
        // the layers span `origin..extent`, so all-positive anchors
        // shrink the centered box to the drawn content.
        self.paint_box_centered(
            frame,
            seat,
            frame_w,
            frame_h,
            now_ms,
            (origin_x, origin_y),
            (
                u64::try_from(extent_w)
                    .unwrap_or(0)
                    .saturating_sub(u64::try_from(origin_x.max(0)).unwrap_or(0)),
                u64::try_from(extent_h)
                    .unwrap_or(0)
                    .saturating_sub(u64::try_from(origin_y.max(0)).unwrap_or(0)),
            ),
        );
    }

    /// Paint the visible figure box stretched over `seat`.
    ///
    /// The 7.55 set-item cards draw the same catalog portrait body
    /// into a card-sized cell (`FUN_0052e730(id,1)` -> the staged
    /// `SET_AVATAR` rect). Unlike the 1:1 room/waiting painters, this
    /// cell is a destination rect, so nearest-neighbor stretch keeps
    /// the source colorkey while filling the staged geometry.
    pub fn paint_visible_stretched(
        &self,
        frame: &mut Frame<'_>,
        seat: &Rect,
        now_ms: u64,
        colorkey: Option<u16>,
    ) {
        if self.layers.is_empty() || seat.w == 0 || seat.h == 0 {
            return;
        }
        let (extent_w, extent_h) = self.extent();
        let (origin_x, origin_y) = self.visible_origin();
        let box_w = extent_w.saturating_sub(usize::try_from(origin_x.max(0)).unwrap_or(0));
        let box_h = extent_h.saturating_sub(usize::try_from(origin_y.max(0)).unwrap_or(0));
        if box_w == 0 || box_h == 0 {
            return;
        }
        let scale_x = seat.w as f32 / box_w as f32;
        let scale_y = seat.h as f32 / box_h as f32;
        let mut selected: Vec<&FigureLayer> = Vec::new();
        let mut offset = 0;
        for &run in &self.part_lens {
            let part = &self.layers[offset..offset + run];
            if let Some(layer) = part.get(worn_part_frame(
                avatar_animation_phase(now_ms.saturating_sub(self.born_ms)),
                run,
            )) {
                selected.push(layer);
            }
            offset += run;
        }
        for layer in selected {
            let view = layer.image.view();
            let left =
                seat.x + ((f64::from(layer.dx - origin_x) * f64::from(scale_x)).round() as i32);
            let top =
                seat.y + ((f64::from(layer.dy - origin_y) * f64::from(scale_y)).round() as i32);
            let width = ((view.w as f64 * f64::from(scale_x)).round() as u32).max(1);
            let height = ((view.h as f64 * f64::from(scale_y)).round() as u32).max(1);
            stretch_blit_rgb555(
                frame,
                &view,
                left,
                top,
                width,
                height,
                colorkey.or(Some(layer.colorkey)),
            );
        }
    }

    /// The one frame each body run shows at `now_ms`: every run is
    /// one worn part carrying its own frames, and the exe paint
    /// (`FUN_0052b9b0`) sets exactly one frame per part from the
    /// shared phase (`worn_part_frame`), whatever the run length,
    /// so no run falls through to painting all frames at once
    /// (ticket #222).
    fn selected_layers(&self, now_ms: u64) -> Vec<&FigureLayer> {
        let phase = avatar_animation_phase(now_ms.saturating_sub(self.born_ms));
        let mut selected: Vec<&FigureLayer> = Vec::new();
        let mut offset = 0;
        for &run in &self.part_lens {
            let part = &self.layers[offset..offset + run];
            if let Some(layer) = part.get(worn_part_frame(phase, run)) {
                selected.push(layer);
            }
            offset += run;
        }
        debug_assert_eq!(offset, self.layers.len());
        selected
    }

    /// Stored-origin offset of a `.bnd` avatar control: the exe's
    /// control setter `FUN_0048c8c0` (VA `0x48c8c0`, file `0x8c8c0`,
    /// REA `ev_ed1f329819665b1a92a30203e2e1d81f051dcb036661f1dc978c970626084723`)
    /// writes `rect.x - 0x5A` / `rect.y - 0x3C` into the CAvatar
    /// origin words `+0x1e4`/`+0x1e8`. Pixel-pinned on both avatar
    /// panes: room rect (649,117) and shop rect (35,79) minus
    /// (90,60) place the capture-kit face layers exactly on the exe
    /// frames (0 diff over the opaque face pixels).
    pub const AVATAR_CONTROL_ORIGIN_OFFSET: (i32, i32) = (-0x5A, -0x3C);

    /// Paint the worn figure for one native `.bnd` avatar control
    /// rect at the exe stored origin (`FUN_0048c8c0` minus
    /// [`Self::AVATAR_CONTROL_ORIGIN_OFFSET`], then
    /// [`Self::paint_at_stored_origin`]). The room user panel and
    /// the shop avatar pane mount through this setter; the waiting
    /// seats' `Map_Avatar.bnd` rects already carry canvas coords
    /// and keep their own path.
    pub fn paint_at_control_rect(
        &self,
        frame: &mut Frame<'_>,
        rect: &Rect,
        frame_w: usize,
        frame_h: usize,
        now_ms: u64,
    ) {
        let origin = anchor_in_frame(
            rect.x.saturating_add(Self::AVATAR_CONTROL_ORIGIN_OFFSET.0),
            rect.y.saturating_add(Self::AVATAR_CONTROL_ORIGIN_OFFSET.1),
            frame_w,
            frame_h,
        );
        self.paint_at_stored_origin(frame, origin, frame_w, frame_h, now_ms);
    }

    /// Paint the worn figure at its stored CAvatar origin, the exe
    /// way (`FUN_0052b9b0`, VA `0x52b9b0`, file `0x12b9b0`, REA
    /// `ev_c4c9cde90b3890d46a316fae7e0cc380d81929dc3835d144a8ce4ccbea21b23c`):
    /// each selected part blits at the stored origin plus the
    /// paint's literal `+1` on x (`+0x1e4 + 1`, `+0x1e8` on y) plus
    /// its surface record anchor (signed shorts added by the draw
    /// helper `FUN_0041df80`, `ev_c1604201bf64fa5f644c629f65a8387f6f47ab16b1b5bbb750deaa17e2903a30`).
    /// There is no extent or visible-box centering anywhere in the
    /// exe path: the seat rect contributes its origin alone (the
    /// builder writes only the rect's left/top into `+0x1e4`/`+0x1e8`,
    /// `FUN_004da630` first loop, assembly
    /// `ev_f53e9fee0d0b3934c2a89b4e8b416b90dc49d7eabfeffbba52f100dc8cdeee9f`).
    /// `origin` is the frame-space stored origin (the caller scales
    /// the native seat origin into the frame); anchors scale into
    /// the frame like every record anchor.
    pub fn paint_at_stored_origin(
        &self,
        frame: &mut Frame<'_>,
        origin: (i32, i32),
        frame_w: usize,
        frame_h: usize,
        now_ms: u64,
    ) {
        if self.layers.is_empty() {
            return;
        }
        for layer in self.selected_layers(now_ms) {
            let (dx, dy) = anchor_in_frame(layer.dx.saturating_add(1), layer.dy, frame_w, frame_h);
            blit_rgb555(
                frame,
                &layer.image.view(),
                origin.0.saturating_add(dx),
                origin.1.saturating_add(dy),
                Some(layer.colorkey),
            );
        }
    }

    /// Blit every layer with the box centered in `seat`: each layer
    /// lands at its anchor offset from the box origin under its own
    /// source colorkey.
    #[allow(
        clippy::too_many_arguments,
        reason = "paint chain threads frame, seat, dims, clock, and box together"
    )]
    fn paint_box_centered(
        &self,
        frame: &mut Frame<'_>,
        seat: &Rect,
        frame_w: usize,
        frame_h: usize,
        now_ms: u64,
        origin: (i32, i32),
        box_size: (u64, u64),
    ) {
        let center_native = |offset: u64, span: u32, start: i32| -> i32 {
            i32::try_from(i64::from(start) + (i64::from(span) - offset as i64) / 2).unwrap_or(0)
        };
        let left = center_native(box_size.0, seat.w, seat.x);
        let top = center_native(box_size.1, seat.h, seat.y);
        let (origin_x, origin_y) = origin;
        // No clear here: `paint_at` fills the whole backbuffer with
        // FRAME_CLEAR_COLOR at frame start and the scene backdrop
        // repaints every frame, so the previous figure is already
        // erased by the device-black + full-repaint model (the exe
        // no-fill pin stands). A box clear mixes frame pixels with
        // native extents (unit mismatch) and overpaints the backdrop
        // plate inked just before the figure. Transparent colour-key
        // pixels skip, so a backdrop pixel survives the figure paint.
        for layer in self.selected_layers(now_ms) {
            let (dx, dy) = anchor_in_frame(
                left.saturating_add(layer.dx.saturating_sub(origin_x)),
                top.saturating_add(layer.dy.saturating_sub(origin_y)),
                frame_w,
                frame_h,
            );
            blit_rgb555(frame, &layer.image.view(), dx, dy, Some(layer.colorkey));
        }
    }

    /// Paint every layer with its top-left at `(x, y)` plus anchor,
    /// each under its own source colorkey.
    pub fn paint(&self, frame: &mut Frame<'_>, x: i32, y: i32) {
        for layer in &self.layers {
            blit_rgb555(
                frame,
                &layer.image.view(),
                x + layer.dx,
                y + layer.dy,
                Some(layer.colorkey),
            );
        }
    }

    /// Paint every layer with its top-left at `(x, y)` plus anchor,
    /// each under its own source colorkey, dropping pixels outside
    /// `clip` — the result row-slot clip (652×22 at the row
    /// origin); the frame clips every blit regardless.
    pub fn paint_clipped(&self, frame: &mut Frame<'_>, x: i32, y: i32, clip: &Rect) {
        for layer in &self.layers {
            blit_rgb555_clipped(
                frame,
                &layer.image.view(),
                x + layer.dx,
                y + layer.dy,
                Some(layer.colorkey),
                Some(clip),
            );
        }
    }

    /// Paint every stored layer with its top-left at the view origin
    /// `(x, y)` plus its record anchor scaled into the frame, each
    /// under its own source colorkey. This raw helper paints all
    /// layers; scene/dialog image controls must select their exe
    /// current frame first through [`exe_setup_frame`] or a pinned
    /// caller frame.
    pub fn paint_scaled_anchors(
        &self,
        frame: &mut Frame<'_>,
        x: i32,
        y: i32,
        frame_w: usize,
        frame_h: usize,
    ) {
        for index in 0..self.layers.len() {
            self.paint_scaled_anchor(frame, index, x, y, frame_w, frame_h);
        }
    }

    /// [`Self::paint_scaled_anchors`] for one record: the exe's image
    /// controls show exactly one frame, so a sheet whose records are
    /// mode or selection frames must paint the chosen one alone.
    pub fn paint_scaled_anchor(
        &self,
        frame: &mut Frame<'_>,
        index: usize,
        x: i32,
        y: i32,
        frame_w: usize,
        frame_h: usize,
    ) {
        let Some(layer) = self.layers.get(index) else {
            return;
        };
        let (dx, dy) = anchor_in_frame(layer.dx, layer.dy, frame_w, frame_h);
        blit_rgb555(
            frame,
            &layer.image.view(),
            x + dx,
            y + dy,
            Some(layer.colorkey),
        );
    }

    /// Paint every layer through the exe's layer-3 half-average
    /// kernel (`FUN_00421690`, VA `0x421690`): covered span pixels
    /// average masked-half with the venue (`blend_half_average_565`),
    /// uncovered canvas pixels stay untouched. Placement matches
    /// [`Self::paint_scaled_anchors`] (view origin plus scaled
    /// record anchor); only the pixel op differs. The Playing
    /// shadow pad is the live consumer: its painter `FUN_004e00d0`
    /// (VA `0x4e00d0`) sets sprite layer 3 via `FUN_00430130(3)`
    /// and draws through `FUN_00422040` case 3, so the all-zero
    /// `Avatar_Shadow.oji` spans halve the venue under the feet
    /// (evidence `ev_ee0f99f8…`, `ev_cf753a86…`). The prefixed
    /// zero-key alias un-reverses here: staging maps stored zero
    /// words to [`PREFIXED_ZERO_ALIAS`] for colour-key blits, but
    /// the exe kernel averages the stored zero words themselves.
    pub fn paint_shadow_average(
        &self,
        frame: &mut Frame<'_>,
        x: i32,
        y: i32,
        frame_w: usize,
        frame_h: usize,
    ) {
        for layer in &self.layers {
            let (dx, dy) = anchor_in_frame(layer.dx, layer.dy, frame_w, frame_h);
            let zero_alias = (layer.colorkey == PREFIXED_ZERO_ALIAS).then_some(PREFIXED_ZERO_ALIAS);
            blit_rgb555_half_average(
                frame,
                &layer.image.view(),
                (!layer.covered.is_empty()).then_some(&layer.covered),
                zero_alias,
                x + dx,
                y + dy,
            );
        }
    }
}

/// Frame-space offset of one record anchor: native anchors scale
/// with the frame through the same ratios [`scale_rect_to_frame`]
/// applies to `.bnd` origins, so art keeps its exe proportions at
/// any frame size (a zero-size rect moves the origin without sizing
/// anything).
#[must_use]
pub fn anchor_in_frame(dx: i32, dy: i32, frame_w: usize, frame_h: usize) -> (i32, i32) {
    let moved = scale_rect_to_frame(
        &Rect {
            x: dx,
            y: dy,
            w: 0,
            h: 0,
        },
        frame_w,
        frame_h,
    );
    (moved.x, moved.y)
}

/// Highest frame-per-image stride the body parser searches: the 7.55
/// combo atlases store ×4 (`Note_Combo4/5/6.ojt`, 196,736 B exact),
/// and the parser's exact blob accounting rejects every wrong
/// candidate, so the bound only caps wasted attempts.
const STRIDED_STRIDE_SEARCH_MAX: usize = 16;

/// Parse one archive body as a strided sprite-55 atlas: search the
/// frames-per-image stride whose exact accounting matches the body,
/// `None` when none does. Plain bodies account at stride 1 and never
/// reach the search; unknown bodies (the `.oji` outlier classes) fail
/// every candidate.
#[must_use]
pub(crate) fn strided_sprite55(body: &[u8]) -> Option<Sprite55Strided<'_>> {
    (2..=STRIDED_STRIDE_SEARCH_MAX)
        .map(|stride| o2jam_file::parse_sprite55_strided(body, stride))
        .find_map(Result::ok)
}

/// Decode one archive body as a figure: the plain sprite-55 layout
/// first, then — when the accounting holds but no frame decodes raw —
/// the prefixed `.oji` row layout (codec gap ③), and the strided-atlas
/// layout for plain-miss bodies (the combo glow atlases; exact blob
/// accounting separates all three). `.oja` effect animations decode
/// through the frame-plane reader (codec gap ⑤). `None` when no
/// layout decodes — unknown bodies (the compressed `.oji` outlier
/// frames) keep their codec gap.
fn sprite55_figure(body: &[u8]) -> Option<AvatarFigure> {
    if let Ok(sprite) = o2jam_file::parse_sprite55(body) {
        let figure = AvatarFigure::from_sprite55(&sprite);
        if !figure.is_empty() {
            return Some(figure);
        }
        let prefixed = o2jam_file::parse_sprite55_prefixed(body).ok()?;
        let figure = AvatarFigure::from_sprite55_prefixed(&prefixed);
        return (!figure.is_empty()).then_some(figure);
    }
    if let Ok(animation) = o2jam_file::parse_oja55(body) {
        let figure = AvatarFigure::from_oja55(&animation);
        return (!figure.is_empty()).then_some(figure);
    }
    strided_sprite55(body).map(|atlas| AvatarFigure::from_sprite55_strided(&atlas))
}

/// Load one named sprite body from an OPI/OPA archive as a figure.
/// Returns `None` when the entry is missing or undecodable (callers
/// fall back to placeholder art). Lookup is exact first, then one
/// ASCII-case fallback (recipe step 6): 7.55 spells four bodies
/// differently from their block refs (`Main_level.ojs` vs
/// `main_level.ojs`, plus three Interface case-only refs;
/// docs/file-formats/opi.md). A leading `_` falls back to its bare
/// stem (`_Playing_BG.ojs` loads through `Playing_BG.ojs`): the
/// underscore marks runtime resolution, and the bare stem is the
/// stage-less arm (UI-preview contexts, exe archive flag clear).
/// The body slices `size`, never `reserved_size` (step 6; the
/// patcher keeps stale allocation bytes past `size`).
#[must_use]
pub fn load_archive_sprite(archive: &[u8], entry_name: &str) -> Option<AvatarFigure> {
    load_archive_sprite_for_stage(archive, entry_name, None)
}

/// [`load_archive_sprite`] through the room arena stage: a `_`
/// runtime ref resolves through [`resolve_sprite_entry_with_variant`] with the
/// stage (applier `0x4e7850`) — the numbered sibling when the
/// archive names it (`_Playing_BG.ojs` + stage 7 → `Playing_BG7.ojs`),
/// an empty slot on a miss (the exe's slot loader leaves the slot
/// empty), and the bare `%s.ojt` / `%s.ojs` names for arms whose
/// stage-less preview fallback applies. `Note_Click` needs the click
/// variant; use [`load_archive_sprite_for_stage_with_variant`] when
/// it is staged.
#[must_use]
pub fn load_archive_sprite_for_stage(
    archive: &[u8],
    entry_name: &str,
    arena_stage: Option<u16>,
) -> Option<AvatarFigure> {
    load_archive_sprite_for_stage_with_variant(archive, entry_name, arena_stage, None)
}

/// [`load_archive_sprite_for_stage`] with the in-song click variant
/// (`note_click_variant`): selects `Note_Click<stage>_<variant>.ojt`.
/// No production caller supplies a variant yet (staging and `PlaySkin`
/// call the wrapper); this variant-aware seam stays ledger-OPEN until
/// the waiting-effect/random variant source is wired.
#[must_use]
pub fn load_archive_sprite_for_stage_with_variant(
    archive: &[u8],
    entry_name: &str,
    arena_stage: Option<u16>,
    click_variant: Option<u32>,
) -> Option<AvatarFigure> {
    let entries = o2jam_file::parse_opi(archive).ok()?;
    let entry = resolved_archive_entry(&entries, entry_name, arena_stage, click_variant)?;
    let body = opi_entry_body(archive, &entry).ok()?;
    let figure = sprite55_figure(body)?;
    if figure.is_empty() {
        return None;
    }
    Some(figure)
}

/// One staged body, with the `.oji` zero-transparent-word rule applied.
/// The renderer keys only nonzero stored words (7.55 `DXSurface::Load`),
/// so prefixed bodies with a zero key field need their zero words mapped
/// to the canonical colorkey before they reach a scene painter; `.ojs`
/// key-0 plates stay opaque (#371/#373).
#[must_use]
pub fn load_staged_figure(
    archive: &[u8],
    entry_name: &str,
    arena_stage: Option<u16>,
) -> Option<AvatarFigure> {
    let figure = load_archive_sprite_for_stage(archive, entry_name, arena_stage)?;
    if entry_name.to_ascii_lowercase().ends_with(".oji") {
        Some(figure.with_prefixed_zero_key_as_colorkey())
    } else {
        Some(figure)
    }
}

/// The archive entry one sprite reference loads through: exact
/// match first, then one ASCII-case pass (recipe step 6); a `_`
/// runtime ref settles through the exe applier rule
/// ([`resolve_sprite_entry_with_variant`]) with the caller's stage
/// and optional click variant. Owned so the synthetic reference can
/// drop before the body loads.
fn resolved_archive_entry(
    entries: &[OpiEntry],
    entry_name: &str,
    arena_stage: Option<u16>,
    click_variant: Option<u32>,
) -> Option<OpiEntry> {
    if let Some(entry) = find_opi_entry(entries, entry_name) {
        return Some(entry.clone());
    }
    let stem = entry_name.strip_prefix('_')?;
    let reference = ControlEntry {
        id: String::new(),
        code: 0,
        sprite: Some(entry_name.to_owned()),
    };
    match resolve_sprite_entry_with_variant(&reference, entries, arena_stage, click_variant) {
        SpriteResolution::Found(entry) => Some(entry.clone()),
        // A missed numbered name leaves the slot empty (exe slot
        // loader; no default-stage fallback image exists).
        SpriteResolution::Missing { .. } => None,
        // Stage-less callers and stage-unsettled arms take the bare
        // stem beside the numbered siblings.
        SpriteResolution::RuntimeDeferred { .. } => find_opi_entry(entries, stem).cloned(),
        // A `_`-prefixed scrollbar parameter names no file.
        SpriteResolution::NoArt | SpriteResolution::ScrollbarParams => None,
    }
}

/// Item type word of the base body (local `Itemdata_Korea.dat`:
/// only rows 30 `몸통` and 761 `초록몬스터몸통` carry it).
#[cfg(test)]
const BODY_ITEM_TYPE: u32 = 0x0100_0000;
/// Default base body-kit item ids indexed by the item category byte
/// (`item_type & 0xff`, `FUN_00540e40` VA `0x540e40`, file `0x140e40`,
/// ev `ev_e745df128098894bb6140c0ad4b996072c4bcd11504dbe992db27d63a1ecffa6`):
/// type 0 = 30 (body), 1 = 31 (left arm), 2 = 33 (right arm),
/// 3 = 32 (left hand), 4 = 34 (right hand). The exe overwrites these
/// five type slots after decoding the 17 wire equipment words, so a
/// worn body-category item is replaced by the base kit.
const DEFAULT_BASE_KIT_IDS: [u32; 5] = [30, 31, 33, 32, 34];
/// Base kit used when the type-5 face row is special item 0x2fd or
/// 0x2fe (`FUN_00540e40`): types 0/1/3/2 become 0x2f9/0x2fa/0x2fb/
/// 0x2fc and type 4 stays 34.
const SPECIAL_BASE_KIT_IDS: [u32; 5] = [0x2f9, 0x2fa, 0x2fc, 0x2fb, 34];
/// Special faces that switch the base kit (`FUN_00540e40` compares
/// the type-5 slot against both dwords).
const SPECIAL_FACE_ITEM_IDS: [u32; 2] = [0x2fd, 0x2fe];
/// Face category byte (`FUN_0053fe50` stores the gender default at
/// item-type index 5, VA `0x53fe50`, file `0x13fe50`,
/// ev `ev_e0e0390067552fb4ff7957af58ad0357c996a2eaf6b0f0c9810db363897d4971`).
const FACE_ITEM_CATEGORY: u32 = 5;
/// Smallest id the exe accepts as a wire face item (`FUN_00540e40`
/// rejects ids below 0x23 and rows whose type byte is not 5, then uses
/// 35 when the gender byte is 1 and 36 otherwise; `FUN_0053fe50`).
const MIN_EQUIPPED_FACE_ITEM_ID: u32 = 0x23;
/// Default male face of that kit (`01M160000001.ojs`, anchor `(134,81)`).
const DEFAULT_MALE_FACE_ITEM_ID: u32 = 35;
/// Female parity of the default face (local `Itemdata_Korea.dat` row
/// `여자얼굴 기본`, item id 36; the body row stages female art itself).
const DEFAULT_FEMALE_FACE_ITEM_ID: u32 = 36;

fn item_category(row: &o2jam_file::AvatarItemRow) -> u32 {
    row.item_type & 0xFF
}

/// Rows the shared stacker composes, in exe order: the base body kit
/// (types 0..4, always overwritten by 30/31/33/32/34 or the special
/// 0x2f9..0x2fc set), the type-5 face (the worn face when it is a
/// valid type-5 row with id >= 0x23, else the gender default 35/36),
/// then every other worn row. Missing table rows are skipped like any
/// other unresolved item. Pinned by `FUN_00540e40`/`FUN_0053fe50`
/// (ev `ev_e745df128098894bb6140c0ad4b996072c4bcd11504dbe992db27d63a1ecffa6`,
/// ev `ev_e0e0390067552fb4ff7957af58ad0357c996a2eaf6b0f0c9810db363897d4971`).
fn compose_worn_rows<'a>(
    equipped: Vec<&'a o2jam_file::AvatarItemRow>,
    rows: &HashMap<u32, &'a o2jam_file::AvatarItemRow>,
    male: bool,
) -> Vec<&'a o2jam_file::AvatarItemRow> {
    let mut face: Option<&'a o2jam_file::AvatarItemRow> = None;
    let mut others = Vec::new();
    for row in equipped {
        let category = item_category(row);
        if category < FACE_ITEM_CATEGORY {
            // Types 0..4 are overwritten by the base kit below.
            continue;
        }
        if category == FACE_ITEM_CATEGORY {
            if row.item_id >= MIN_EQUIPPED_FACE_ITEM_ID {
                face = Some(row);
            }
            continue;
        }
        others.push(row);
    }
    let special = face.is_some_and(|row| SPECIAL_FACE_ITEM_IDS.contains(&row.item_id));
    let base_ids = if special {
        SPECIAL_BASE_KIT_IDS
    } else {
        DEFAULT_BASE_KIT_IDS
    };
    let mut composed = Vec::with_capacity(base_ids.len() + 1 + others.len());
    for id in base_ids {
        if let Some(row) = rows.get(&id) {
            composed.push(*row);
        }
    }
    if let Some(row) = face {
        composed.push(row);
    } else {
        let default_face = if male {
            DEFAULT_MALE_FACE_ITEM_ID
        } else {
            DEFAULT_FEMALE_FACE_ITEM_ID
        };
        if let Some(row) = rows.get(&default_face) {
            composed.push(*row);
        }
    }
    composed.extend(others);
    composed
}

/// Large shop-portrait filename of one item row (slot 0 of its sprite
/// table). `None` when the row declares no icon; the two icon slots are
/// never worn ([`pick_wear_sprites`] starts at slot 2).
#[must_use]
pub fn shop_portrait_name(row: &o2jam_file::AvatarItemRow) -> Option<&str> {
    let (_, name) = row.sprites.get(SHOP_PORTRAIT_SLOT)?;
    (!name.is_empty()).then_some(name.as_str())
}

/// Shop portraits for every catalog row that resolves, keyed by item id
/// so the painter can follow the catalog across pages. One archive parse
/// serves all rows; unresolved rows simply have no entry.
#[must_use]
pub fn load_shop_portraits(archive: &[u8], table: &AvatarItemTable) -> HashMap<u32, AvatarFigure> {
    let Ok(entries) = o2jam_file::parse_opi(archive) else {
        return HashMap::new();
    };
    table
        .rows
        .iter()
        .filter_map(|row| {
            let filename = shop_portrait_name(row)?;
            let entry = find_opi_entry(&entries, &archive_name(filename))?;
            let figure = sprite55_figure(opi_entry_body(archive, entry).ok()?)?;
            (!figure.is_empty()).then_some((row.item_id, figure))
        })
        .collect()
}

/// Find one avatar-shop row by id (file order; `None` when unknown).
/// Single-lookup companion to the bulk map inside [`load_worn_figure`];
/// side screens list equipment through it.
#[must_use]
pub fn avatar_item_by_id(
    table: &AvatarItemTable,
    item_id: u32,
) -> Option<&o2jam_file::AvatarItemRow> {
    table.rows.iter().find(|row| row.item_id == item_id)
}

/// Build the worn figure for an equipment table: fix the kit's pose
/// family (instrument or idle, [`worn_pose`]), then per nonzero item id
/// (in slot order) resolve the item row, pick its wear bodies (one per
/// part block in that pose, [`pick_wear_sprites`]), and stack every
/// decodable body as layers. `FUN_00540e40` overwrites item-type
/// slots 0..4 with base kit ids 30/31/33/32/34 (or 0x2f9/0x2fa/0x2fc/
/// 0x2fb/34 for faces 0x2fd/0x2fe), keeps a valid type-5 face, or
/// fills default male/female 35/36; remaining worn rows follow (see
/// [`compose_worn_rows`]). Unresolvable pieces — unknown ids, missing archive entries,
/// non-sprite or undecodable bodies — are skipped, never fatal: one
/// bad sprite must not blank the whole avatar.
#[must_use]
pub fn load_worn_figure(
    archive: &[u8],
    table: &AvatarItemTable,
    equipment: &[i32],
    male: bool,
) -> AvatarFigure {
    let rows: HashMap<u32, _> = table.rows.iter().map(|row| (row.item_id, row)).collect();
    let entries = o2jam_file::parse_opi(archive).unwrap_or_default();
    let equipped_rows: Vec<&o2jam_file::AvatarItemRow> = equipment
        .iter()
        .copied()
        .filter(|id| *id != 0)
        .filter_map(|id| rows.get(&(id as u32)).copied())
        .collect();
    let worn_rows = compose_worn_rows(equipped_rows, &rows, male);
    let pose = worn_pose(worn_rows.iter().copied());
    let mut figure = AvatarFigure::default();
    for row in worn_rows {
        for filename in pick_wear_sprites(row, male, pose) {
            let wanted = archive_name(&filename);
            let Some(entry) = entries.iter().find(|entry| entry.name == wanted) else {
                continue;
            };
            let Some(body) =
                archive.get(entry.data_offset..entry.data_offset + entry.size as usize)
            else {
                continue;
            };
            let Ok(sprite) = o2jam_file::parse_sprite55(body) else {
                continue;
            };
            // One body, one run: 12-frame breathing bodies and
            // single-frame bodies keep their own frame counts, so the
            // mixed live kit animates per part (ticket #193).
            figure.push_body(AvatarFigure::from_sprite55(&sprite));
        }
    }
    figure
}

/// My-room figure from fetched character data (`GetCharacterInfo`
/// 2001): the server's 17-slot equipment table composited exactly
/// like [`load_worn_figure`]. Unresolvable pieces are skipped, never
/// fatal; empty when nothing resolves.
#[must_use]
pub fn load_my_room_figure(
    archive: &[u8],
    table: &AvatarItemTable,
    character: &CharacterInfo,
    male: bool,
) -> AvatarFigure {
    load_worn_figure(archive, table, &character.equipment, male)
}

/// ControlList block per lobby scene (see `docs/file-formats/opi.md`).
pub const AVI_BLOCK: &str = "STATE_AVI";
/// Splash logo sprite bound by `STATE_AVI` (`IDC_BACK_LOGO`).
///
/// Kept as the archive name the bound record carries; bodies load
/// through the staging declaration, never through this const alone.
pub const AVI_LOGO_SPRITE: &str = "O2mediaLogo.ojs";
/// Channel-select block (no `.bnd` bind file: bare `BOUND` line).
/// `STATE_CHANNEL` names zero sprites on 7.55, so the shared
/// [`anchor_placements`] path stages nothing for it: sprite-less entries
/// draw no art (recipe step 6) and the scene keeps its flat background
/// plus the live channel list.
pub const CHANNEL_BLOCK: &str = "STATE_CHANNEL";
/// Multiplayer-lobby block laid out by `State_Room.bnd`.
pub const ROOM_BLOCK: &str = "STATE_ROOM";
/// Room layout bind file (75 rects for 76 entries minus self).
pub const ROOM_BIND_FILE: &str = "State_Room.bnd";
/// Pre-game room block laid out by `State_Waiting.bnd`.
pub const WAITING_BLOCK: &str = "STATE_WAITING";
/// Pre-game room bind file (116 rects for 117 entries minus self).
pub const WAITING_BIND_FILE: &str = "State_Waiting.bnd";
/// Solo-mission block laid out by `State_Planet.bnd`.
pub const PLANET_BLOCK: &str = "STATE_PLANET";
/// Solo-mission bind file (17 rects, `docs/planet.md`).
pub const PLANET_BIND_FILE: &str = "State_Planet.bnd";
/// Rankings block (display-only, no state class).
pub const LANKING_BLOCK: &str = "STATE_LANKING";
/// Rankings bind file (73 rects, `docs/lanking.md`).
pub const LANKING_BIND_FILE: &str = "State_Lanking.bnd";
/// Item-shop block (gapless codes `0x01..0xBA`, 186 rects).
pub const SHOP_BLOCK: &str = "STATE_SHOP";
/// Item-shop bind file (186 rects, `docs/shop.md`).
pub const SHOP_BIND_FILE: &str = "State_ItemShop.bnd";
/// Song-shop block (shop/owned/cart row SETs).
pub const MUSICSHOP_BLOCK: &str = "STATE_MUSICSHOP";
/// Avatar-room block (bind file declared but absent — anchor paint).
pub const MYROOM_BLOCK: &str = "STATE_MYROOM";
/// Waiting seat-cover body: one `Wait_Cover_Avatar.ojs` per seat
/// (`IDC_IMAGE_SWAIT_COVERAVATAR1..8`, codes `0x1650003D..44`,
/// `.bnd` rects 60..67), anchored at `(0,0)` so each bound rect
/// positions its own seat.
pub const WAIT_COVER_SPRITE: &str = "Wait_Cover_Avatar.ojs";
/// Waiting team-button bodies in seat order (`IDC_BUTTON_SWAIT_TEAMA..H`,
/// codes `0x16201004..0B`, `.bnd` rects 3..10).
pub const WAIT_TEAM_SPRITES: [&str; 8] = [
    "Wait_TeamA.ojs",
    "Wait_TeamB.ojs",
    "Wait_TeamC.ojs",
    "Wait_TeamD.ojs",
    "Wait_TeamE.ojs",
    "Wait_TeamF.ojs",
    "Wait_TeamG.ojs",
    "Wait_TeamH.ojs",
];
/// Loading-gate block probed before the single-sprite fallback: no
/// 7.55 `ControlList` carries it, so the scene stages the genuine
/// `MusicLoading.ojs` body through the fallback.
pub const LOADING_BLOCK: &str = "STATE_LOADING";
/// Loading-gate art shown while the song table stages.
pub const LOADING_SPRITE: &str = "MusicLoading.ojs";
/// Loading-gate song illustration slot: the walked chart's OJN cover
/// section (`o2jam_file::ojn_cover_jpeg`, docs/file-formats/ojn.md),
/// staged under this synthetic name — never an archive body, named by
/// no `ControlList` block. The Wine loading capture pins it: the
/// full-bleed woman/beads illustration with the baked `3-KEY` badge
/// and Artist/Remix/Pattern credits is byte-composition-identical to
/// the decoded OJN cover (`extracted/cover757-view.jpg`, 800x600),
/// while `MusicLoading.ojs` is the planet fallback the exe mounts only
/// when the song load returns 0 (file `0xe47a0`, ev `68d920c2…`).
pub const LOADING_COVER_SPRITE: &str = "OJN_COVER";
/// Results block (`Result_WinLose.ojs`, number fonts, avatar).
pub const RESULT_BLOCK: &str = "STATE_RESULT";

/// Empty `0x00` stub blocks: present in `ControlList_Interface.txt`
/// with no body (`PLAYING`, `TUTORIAL`, `DRUM_PLAYING`, `EXIT`).
/// They draw nothing (recipe step 3); the real `STATE_PLAYING`
/// lives in `Playing1.opi`.
const STUB_BLOCK_NAMES: [&str; 4] = [
    "STATE_PLAYING",
    "STATE_TUTORIAL",
    "STATE_DRUM_PLAYING",
    "STATE_EXIT",
];

/// True for an empty stub block header (recipe step 3: draws nothing).
/// Only the bare `0x00` stubs match: a real block that happens to
/// share the name but carries entries still stages.
#[must_use]
pub fn is_stub_block(block: &ControlBlock) -> bool {
    block.all_entries().is_empty() && STUB_BLOCK_NAMES.contains(&block.name.as_str())
}

/// State id of one entry: the top byte of its `IDC_` code
/// (lifecycle §2: `0x12` channel … `0x1B` playing … `0x52` ranking).
/// The second byte names the `CC*` control class; exact dispatch is
/// TBD, so the composer only reads the state byte, never branches
/// on the class.
#[must_use]
pub fn entry_state_id(code: u32) -> u8 {
    (code >> 24) as u8
}

/// Class bits the state-open gate tests before it creates a control.
/// Exe `FUN_0048a060` (file `0x8a060`,
/// ev_9c996398c9028316ba60ddf5d8356f6cfafdef263afb6b7ea004985e5b6d766d`)
/// skips records whose `code & 0xff0000` is zero, which removes the
/// block-self row while keeping every declared paint id.
pub const CONTROL_CLASS_MASK: u32 = 0x00FF_0000;

/// True when an entry's code leaves it a paintable control: the low
/// 12 bits name the control instance (verified pairing mask
/// `0x548640`: ordinal = `(code & 0xFFF) − 1`), so a zero low word
/// marks a scene/container row (entry 0 of every real block) that
/// takes no rect and draws nothing (recipe: entry codes gate
/// visibility). Verified on 7.55: the only zero-low-word rows in
/// either control list are the block self rows, so genuine art never
/// drops here while container rows stay unplaced even outside
/// position 0.
#[must_use]
pub fn entry_takes_rect(entry: &ControlEntry) -> bool {
    entry.code & 0xFFF != 0
}

/// Placements for blocks without a `.bnd` (recipe steps 4 + 7): a
/// bare `BOUND` line means no layout to claim, so each entry that
/// names loadable art paints 1:1 at its own record anchor (empty
/// rect, never full-bleed). Sprite-less entries draw no art (step
/// 6); scrollbar parameters draw no art either (step 9). Runtime-
/// deferred (`_`-prefix) and archive-missing names still stage:
/// the loader skips what it cannot decode.
#[must_use]
pub fn anchor_placements(block: &ControlBlock) -> Vec<ScenePlacement> {
    block
        .all_entries()
        .into_iter()
        .filter(|entry| entry_takes_rect(entry))
        .filter_map(anchor_placement)
        .collect()
}

/// Every class-coded entry of a bare-`BOUND` block, including the
/// sprite-less ones: the exe creates a control for each (`FUN_0048a060`,
/// file `0x8a060`) and leaves its rect zero because the bind flag at
/// descriptor `+0x18` is clear. `SET` members expand under their
/// parents as on the bound arm. Unlike [`anchor_placements`], no
/// sprite check drops an art-less entry.
#[must_use]
pub fn control_only_placements(block: &ControlBlock) -> Vec<ScenePlacement> {
    let mut placed: Vec<ScenePlacement> = block
        .all_entries()
        .into_iter()
        .filter(|entry| entry_takes_rect(entry) && entry.code & CONTROL_CLASS_MASK != 0)
        .map(|entry| place_entry(entry, unplaced_rect()))
        .collect();
    expand_set_clones(block, &mut placed);
    placed
}

/// The all-zero rect an entry carries when no `.bnd` rect claims it
/// (verified pairing: a miss stores `(0,0,0,0)` instead of skipping
/// the entry): the draw origin stays at the frame origin, so the
/// sprite's record anchor positions the art alone.
fn unplaced_rect() -> Rect {
    Rect {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    }
}

/// One anchor placement for an unbound entry: real id and code,
/// all-zero rect (the sprite's own record anchor positions it).
/// Sprite-less entries and scrollbar parameters stage nothing.
fn anchor_placement(entry: &ControlEntry) -> Option<ScenePlacement> {
    match classify_sprite(entry) {
        SpriteResolution::NoArt | SpriteResolution::ScrollbarParams => None,
        SpriteResolution::RuntimeDeferred { .. }
        | SpriteResolution::Found(_)
        | SpriteResolution::Missing { .. } => Some(ScenePlacement {
            role: PlacementRole::Single,
            id: entry.id.clone(),
            code: entry.code,
            sprite: entry.sprite.clone(),
            rect: unplaced_rect(),
        }),
    }
}

/// How one placement reaches the frame: painted once at its own
/// record, or as the expanded clone of a `SET`-group template member.
///
/// The exe instantiates `SET` children per parent control and writes
/// back parent-offset rects (`docs/ui-loader.md` step 8: the loader
/// matches a group by `code & 0xFF000`, recurses for its children, and
/// helper `0x5487B0` persists the adjusted rects). Staging expands the
/// same way: a clone's `rect` already carries its parent's origin, and
/// its record anchors stay template-local, so the body paints at
/// `rect + anchor` instead of at the anchors alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PlacementRole {
    /// Painted once: anchored bodies at their record anchors,
    /// anchor-free bodies at their rect origin (verified draw chain).
    #[default]
    Single,
    /// Expanded `SET` clone under one parent instance.
    Clone,
}

/// One `ControlList` entry with its `.bnd` layout rect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenePlacement {
    /// Control id (`IDC_...`); a clone carries its parent's id so the
    /// scene can tell which instance owns it.
    pub id: String,
    /// Control code (top byte names the state).
    pub code: u32,
    /// Linked sprite body, when the entry names one.
    pub sprite: Option<String>,
    /// Native-canvas layout rect: positions the draw origin, never
    /// clips (verified draw path).
    pub rect: Rect,
    /// Whether this placement paints once or as a `SET` clone.
    pub role: PlacementRole,
}

/// Frame record a control setup leaves visible before any owner
/// `FUN_0042f870` call, derived from the exe class setup:
/// - CCBackground (`code & 0xff0000 == 0x100000`) setup `0x4f5d70`
///   ends with `FUN_0042f5a0(2)` (rest/current 1) -> record 0
///   (`ev_0ee9684989d86aaf9db81f0fee339c5b519cb4e55281439edca7c94b2f988449`);
/// - CCButton (`0x200000`) setup `0x4f60c0` calls `FUN_0042f5a0`
///   with the `code & 0xf000` style: styles `0x4`/`0xc` select mode 2
///   and style `0xb` selects mode 7, which leave rest/current 1 ->
///   record 0
///   (`ev_d309f32577e5bfe355b807c79a55abf85b004926b8451a091c13a2f88b4ec5c5`,
///   mode setter `ev_fa90e5e80fc8f892495ac7e31792b31cefbd63b8f67972a85b97da33c962a4c3`);
/// - CCImageBox (`0x500000`) setup `0x50a890` calls
///   `FUN_0042f5a0(1)` (rest/current 0, the draw gate skips frame 0;
///   `FUN_0042ee70` ctor default 0 as well,
///   `ev_11dcf79dce57275b43029bca7b0f1eb58c658d9cd234dd821eff85a1d7ff61dc`);
/// - toggle classes (`0x01`, CCBtnRoom ctor `0x524dd0` -> base
///   `0x4f6040`) install no mode setter and leave current 0
///   (`ev_fbde9e8269758ecb5ddd8870d95b247fd4b64cb2292bb91e6b4d7e2a5359ca77`,
///   `ev_6649fc2d313126b9d8140cae92cab064e278c67ce7ba14e85f2f0ea8b5c6537d`);
/// - every other style/class leaves current 0 -> no draw until an
///   owner calls `FUN_0042f870`.
#[must_use]
pub const fn exe_setup_frame(code: u32) -> Option<usize> {
    match (code >> 16) & 0xff {
        0x10 => Some(0),
        0x20 if matches!((code >> 12) & 0xf, 0x4 | 0xb | 0xc) => Some(0),
        _ => None,
    }
}

impl ScenePlacement {
    /// Exe initial visible record for this control, `None` when the
    /// setup leaves current frame 0 (nothing paints until an owner
    /// frame setter).
    #[must_use]
    pub const fn setup_frame(&self) -> Option<usize> {
        exe_setup_frame(self.code)
    }
}

/// Find a `STATE_`/`DIALOG_` block by name.
#[must_use]
pub fn scene_block<'a>(list: &'a ControlList, name: &str) -> Option<&'a ControlBlock> {
    list.blocks.iter().find(|block| block.name == name)
}

/// Sprite bodies one block references, in file order without repeats.
#[must_use]
pub fn scene_sprite_names(block: &ControlBlock) -> Vec<String> {
    let mut names = Vec::new();
    for entry in block.all_entries() {
        push_unique_name(&mut names, entry.sprite.clone());
    }
    names
}

/// Push a sprite name once, skipping missing refs.
fn push_unique_name(names: &mut Vec<String>, sprite: Option<String>) {
    if let Some(name) = sprite {
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
}

/// First `STATE_PLAYING` entry of the bound run (`EXIT`): the
/// 17-rect `.bnd` window pairs entries 213–229 by code ordinal —
/// `EXIT` carries ordinal 1 and `VOLUME` ordinal 17, verified on
/// 7.55 (`ControlList_Playing.txt` bound run, decl `0xE6` loads
/// entries 0–229 including self; the last 5 ride unloaded).
const PLAYING_SUBSET_FIRST_ENTRY: usize = 213;

/// Static Playing backdrop panels and gauge shells that paint over
/// the highway without hiding it, in file order (back-to-front):
/// the bottom menu strip plus the life/jam edge gauges and the
/// level plate. Every name is a `STATE_PLAYING` entries 0–212
/// sprite, decodes as raw RGB555 in 7.55, and anchors clear of the
/// note lanes (native `x3..206 × y0..487`, exe table `0x680038`
/// row 1, #1315), the score digits at
/// `(16, 16)`/`(16, 32)`, and the judgement word under the
/// judgement row — so falling notes and live UI ink stay visible.
/// Lane-covering panels stay out on purpose: they belong to the
/// behind-highway scene below, never to this overlay set.
/// Right-hand gauge bars ride unreferenced by the block (only the
/// left shells are named), so only staged — never invented — art
/// appears below.
// Playing_Menu.ojs (BACK3 0x1B500073) stages NOWHERE: its decoded
// art is the blue O2Jam swoosh (596x42 at (204,558), fully opaque),
// but the exe's matched capture shows the dark counter band there —
// the exe's BACK3 control does not paint its rest state (hidden
// until the menu opens, or a runtime-swapped body; OPEN, next
// evidence: the BACK3 control's visible word at rest).
pub const PLAYING_BACKDROP_PANELS: [&str; 5] = [
    "Life_gauge_back.ojs",
    "Life_gauge_left_bar.ojs",
    "Jamgauge_left_bar.ojs",
    "Jam_gauge_text.ojs",
    "Main_level.ojs",
];

/// True for a static Playing backdrop panel sprite.
fn is_playing_backdrop_panel(sprite: &str) -> bool {
    PLAYING_BACKDROP_PANELS.contains(&sprite)
}

/// Behind-highway scene: the venue `BACK1` runtime ref plus the
/// note-background `BACK2`/`3Key`/`P2P` siblings (`STATE_PLAYING`
/// entries 113–114 and 209–212, quoted names in file order).
/// `_Playing_BG.ojs` resolves through the room arena stage at load
/// (`Playing_BG<stage>.ojs`, [`load_archive_sprite_for_stage`]) and
/// anchors at native `(204, 0)`, 2px inside lane 6's exe span
/// (`178..206`, table `0x680038` row 1, #1315 — the behind
/// painters clip the lane columns, so the overlap is covered),
/// so the right side shows the room's venue art; the exe paints it
/// first of all (file order `BACK1`), so it sits behind every later
/// pass. The `Note_BG` siblings overlap the lanes on some layers, so
/// behind painters clip the lane columns the caller passes (see
/// `paint_behind_placements`), and `Note_BG.ojs` rides its
/// exe-selected frame only (`playing_member_frame` — image 0, the
/// left strip; the right strip never paints on any Playing family).
/// Every name resolves in `Playing1.opi`. Couple-mode variants ride
/// unreferenced by the block, so only these five stage here — never
/// invented art.
pub const PLAYING_BEHIND_SPRITES: [&str; 2] = ["Playing_BG.ojs", PLAYING_VENUE_THEME_SPRITE];

/// The note-strip family (BACK2): the exe paints it in the CONTROL
/// pass, AFTER the gameplay surface (the census C-chain: BACK2 follows
/// BACK1 and the whole G-chain — the strip's opaque top gradient dims
/// the falling notes as they enter, the exe's fade-in). Painted over
/// the note layer, never behind it.
pub const PLAYING_STRIP_SPRITES: [&str; 4] = [
    "Note_BG.ojs",
    "3Key_Note_BG.ojs",
    "P2P3KeyNote_BG.ojs",
    "P2P7KeyNote_BG.ojs",
];

/// Waiting preview body that carries the arena's three venue themes
/// (`IDC_IMAGE_SWAIT_NORMAL_MAP` `0x16500071`). The Playing stage
/// re-hangs this staged figure in place of the numbered venue when the
/// joined room's arena word names a theme frame (#848).
pub const PLAYING_VENUE_THEME_SPRITE: &str = "Wait_NormaMap.ojs";

/// The BACK1 control code (`IDC_IMAGE_SPLAY_BACK1`, `0x1B500071`):
/// the Playing setup re-stages this control onto a mode-family
/// full-screen backdrop at runtime (the synthetic staging records
/// built on the stack through the factory `0x48B2D0`,
/// `docs/playing-backdrop.md`), so the shell synthesizes its
/// placement with the same code.
pub const PLAYING_BACKDROP_CODE: u32 = 0x1B500071;

/// Runtime-built BACK1 backdrop name for the room mode and arena
/// stage: the exe setup sprintf's `Playing_NormalBG%d.ojs` (solo,
/// `FUN_004dc750`, VA `0x4dc750`) or `Playing_P2PBG%d.ojs` (team,
/// `FUN_004dcab0`, VA `0x4dcab0`). The `%d` is the arena stage from
/// global `0x7789dc` passed by the applier's case 0
/// (`FUN_004ee600` / `FUN_004e7850`, batch
/// `ev_da8b7f5860c3cb94c43504f9a7811de9d9b90c3515cd8250be78306566ad41df`),
/// not the chart difficulty: solo takes `stage % 3` (zero -> 3),
/// team takes `stage % 2` (zero -> 2). The archive families number
/// 1..=3 / 1..=2; the shell has no tutorial arm.
#[must_use]
pub fn playing_backdrop_sprite(team_play: bool, arena_stage: u16) -> String {
    let variant = if team_play {
        match arena_stage % 2 {
            0 => 2,
            remainder => remainder,
        }
    } else {
        match arena_stage % 3 {
            0 => 3,
            remainder => remainder,
        }
    };
    if team_play {
        format!("Playing_P2PBG{variant}.ojs")
    } else {
        format!("Playing_NormalBG{variant}.ojs")
    }
}

/// True for a runtime-built BACK1 backdrop body: the solo/team
/// numbered families plus the tutorial body. These names appear in
/// no ControlList — the exe builds them at runtime — so membership
/// is by shape, like `is_playing_behind_sprite`.
#[must_use]
pub fn is_playing_backdrop_sprite(sprite: &str) -> bool {
    sprite == "Playing_TutorialBG.ojs"
        || is_numbered_family(sprite, "Playing_NormalBG")
        || is_numbered_family(sprite, "Playing_P2PBG")
}

/// True for a `<family><digits>.ojs` body name: the runtime-built
/// BACK1 backdrops number their family members (`Playing_NormalBG1..3`,
/// `Playing_P2PBG1..2`), and no other archive body shares the shape.
fn is_numbered_family(sprite: &str, family: &str) -> bool {
    sprite.starts_with(family)
        && sprite.ends_with(".ojs")
        && sprite[family.len()..sprite.len() - 4]
            .bytes()
            .all(|byte| byte.is_ascii_digit())
}

/// True for a behind-highway scene sprite, quoted or resolved: the
/// `_Playing_BG.ojs` block ref and its bare `Playing_BG.ojs` stem
/// both match.
#[must_use]
pub fn is_playing_behind_sprite(sprite: &str) -> bool {
    PLAYING_BEHIND_SPRITES.contains(&sprite)
        || sprite
            .strip_prefix('_')
            .is_some_and(|stem| PLAYING_BEHIND_SPRITES.contains(&stem))
}

/// Room mode the Playing art families select through: the Playing
/// applier (`0x4e7850`'s case table) loads only the family member the
/// joined room names, and the reference photo pins the solo 7-key set
/// (`docs/stage-bga.md`, `docs/playing-reference.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayingArtMode {
    /// Wire key mode (`0` 3-key, `1` 5-key, `2` 7-key;
    /// `o2jam_net::KeyMode`). Non-3-key rooms take the 7-key family
    /// member — the wider art — where the family splits by key mode.
    pub key_mode: u8,
    /// Team/versus room (`Live`); solo rooms stage the left/single
    /// member of every mirrored pair.
    pub team_play: bool,
}

/// True while a Playing sprite names the family member the room mode
/// selects; unselected members leave empty slots (the exe slot loader
/// loads nothing on a miss and an empty slot paints nothing).
/// Families (`ControlList_Playing.txt` entries + archive anchors;
/// solo set verified against the reference photo):
/// - note backgrounds: solo `Note_BG.ojs` (3-key rooms take
///   `3Key_Note_BG.ojs`), team `P2P{3,7}KeyNote_BG.ojs`; `Note_BG.ojs`
///   loads its exe-selected frame only (`playing_member_frame` —
///   image 0, the left strip; image 1 never paints on any family);
/// - life gauges: `Life_gauge_left_bar.ojs` always, the
///   `Life_gauge_back.ojs` shell team-only (the photo hides it);
/// - BP buffer bars: `BpPoint_Left_bar.ojs` solo (the photo's
///   far-left edge gauge), `BpPoint_Right_bar.ojs` team-only.
///
/// Every other sprite stages regardless.
#[must_use]
pub fn playing_member_selected(sprite: &str, mode: &PlayingArtMode) -> bool {
    let three_key = o2jam_net::KeyMode::from_u8(mode.key_mode)
        .is_ok_and(|key| key == o2jam_net::KeyMode::ThreeKeys);
    match sprite {
        "Note_BG.ojs" => !mode.team_play && !three_key,
        "3Key_Note_BG.ojs" => !mode.team_play && three_key,
        "P2P3KeyNote_BG.ojs" => mode.team_play && three_key,
        "P2P7KeyNote_BG.ojs" => mode.team_play && !three_key,
        "BpPoint_Left_bar.ojs" | "Life_gauge_left_bar.ojs" => !mode.team_play,
        "BpPoint_Right_bar.ojs" | "Life_gauge_back.ojs" => mode.team_play,
        _ => true,
    }
}

/// Frame the exe view paints of a note-background or BACK1 backdrop
/// body: `Some(0)` for `Note_BG.ojs`, `Some(1)` for the
/// runtime-built BACK1 backdrop, `None` for every other sprite.
///
/// `IDC_IMAGE_SPLAY_BACK2` (code `0x1B500072`, `Note_BG.ojs`) stores
/// two 213x484 raw strips — image 0 at anchor (20,0), image 1 at
/// (567,0), byte-identical pixels (Playing1.opi body walk, 412,416 B,
/// records at body +8/+28; `docs/notebg-cover.md`). The exe image
/// control paints one frame per view (`docs/ui-draw.md` steps 3–6;
/// setter `0x2f870` swaps images, file `0x2f891`–`0x2f8f7`), and a
/// frame change needs an exe writer for that control code — a
/// whole-image dword sweep finds none (`0x1B500072`: zero hits; the
/// only BACK-family literals are BACK1 `0x1B500071` at VA
/// `0x4dc822`/`0x4dcb8c`/`0x4dd2ec` and `0x1B5000D2` at
/// `0x4e7525`/`0x4e7577`). BACK2 therefore keeps its loader-default
/// image 0 — the left strip — on every Playing mode family; image 1
/// is authored but unselected, and the reference photo pins venue
/// deck over its band (`docs/playing-reference.md`).
///
/// The BACK1 backdrop bodies store two full-screen 800x600 frames;
/// the solo `Playing_NormalBG1..3.ojs` frames differ only inside
/// x 21..=230, y 0..=530 — the lane-panel band the staged
/// `Note_BG.ojs` strip covers — so the cut is invisible in the
/// settled scene; the P2P pair differs across the full panel
/// (x 21..=778). The exe setup drives the frame by mode arm
/// (`SetFrame 0x42f870`, frame 2 on the mode-0 arm at file
/// `0x4dc7f2` → image 1, frame 1 on the mode-2 arm at file
/// `0x4dc7dc` → image 0; which arm maps to which room mode stays
/// OPEN — `docs/playing-backdrop.md`), and the shell rides the
/// mode-0 arm's image 1. The unselected note-background family
/// members (`3Key_Note_BG.ojs`, the `P2P*Note_BG.ojs` bodies) are
/// single-frame full-screen bodies, so their cut is a no-op
/// (`docs/notebg-cover.md`).
#[must_use]
pub fn playing_member_frame(sprite: &str) -> Option<usize> {
    if sprite == "Note_BG.ojs" {
        return Some(0);
    }
    if is_playing_backdrop_sprite(sprite) {
        return Some(1);
    }
    None
}

/// [`load_scene_figures_for_stage`] through the room mode: family
/// members the room does not select (see [`playing_member_selected`])
/// never load, leaving their slots empty, and the selected
/// `Note_BG.ojs` member loads its exe-selected frame only (see
/// [`playing_member_frame`] — the view paints image 0, the left
/// strip; the right strip never covers the venue).
#[must_use]
pub fn load_scene_figures_for_room(
    archive: &[u8],
    names: &[String],
    arena_stage: Option<u16>,
    mode: &PlayingArtMode,
) -> HashMap<String, AvatarFigure> {
    let selected: Vec<String> = names
        .iter()
        .filter(|name| playing_member_selected(name, mode))
        .cloned()
        .collect();
    let mut figures = load_scene_figures_for_stage(archive, &selected, arena_stage);
    for (name, figure) in figures.iter_mut() {
        if let Some(frame) = playing_member_frame(name) {
            *figure = figure.only_frame(frame);
        }
        // The strip family paints through the exe's sprite-player
        // chain (control vtable -> FUN_0042f040 -> FUN_0041df80 draw
        // ptr), which skips zero words: the exe's rendered strip band
        // shows the venue through 86% of the sprite (Note_BG.ojs,
        // key 0x0000). .ojs key-0 PLATES stay opaque (#371/#373) —
        // they ride DXSurface::Load, a different blit path. A
        // scene-wide alias was measured WRONG (the venue's black sky
        // words must stay opaque; cells 0_0/0_1/0_2/1_2 regressed).
        if PLAYING_STRIP_SPRITES.contains(&name.as_str()) {
            *figure = std::mem::take(figure).with_prefixed_zero_key_as_colorkey();
        }
    }
    figures
}

/// Anchor placement for one static backdrop entry: no `.bnd` rect
/// covers entries 0–212, so the sprite paints 1:1 at its own
/// record anchor (all-zero rect, never full-bleed).
fn place_backdrop_panel(entry: &ControlEntry, sprite: &str) -> ScenePlacement {
    ScenePlacement {
        role: PlacementRole::Single,
        id: entry.id.clone(),
        code: entry.code,
        sprite: Some(sprite.to_owned()),
        rect: unplaced_rect(),
    }
}

/// Anchor placements for the static Playing backdrop panels among
/// entries `0..213`, in file order. Entries without a panel sprite
/// contribute nothing, so short or sprite-less blocks stage no
/// backdrop; container-coded entries stay out like the bound runs.
fn bind_playing_backdrops(entries: &[&ControlEntry]) -> Vec<ScenePlacement> {
    entries
        .iter()
        .take(PLAYING_SUBSET_FIRST_ENTRY)
        .filter(|entry| entry_takes_rect(entry))
        .filter_map(|entry| {
            let sprite = entry.sprite.as_deref()?;
            is_playing_backdrop_panel(sprite).then(|| place_backdrop_panel(entry, sprite))
        })
        .collect()
}

/// The member life-gauge body the eight peer-slot entries
/// reference: `Avatar_Info_LifeGauge.ojs` (46x8, `Playing1.opi`
/// slot 6). Its record anchor is the frame corner (0,0), clear of
/// the note lanes (they open at row 28).
pub const PLAYING_PEER_GAUGE_SPRITE: &str = "Avatar_Info_LifeGauge.ojs";

/// Anchor placement for the corner member life gauge (bnd-audit 16,
/// ticket #102): the first `Avatar_Info_LifeGauge.ojs` entry
/// (`IDC_IMAGE_SPLAY_LIFEGAUGE1`, entry 41 — before every behind and
/// backdrop entry) rides its own record anchor through the unplaced
/// rect, never an appended full-canvas placement over the 17-rect
/// bound window (ADR-0003: the painter consumes the staged rect,
/// never a canvas stretch). The sibling `LIFEGAUGE2..8` entries
/// reference the same body; the peer bars place it per seat at each
/// `Map_Avatar.bnd` rect origin + `Avatar_Info.bnd` record 4
/// (`NATIVE_PEER_BARS`), so one placement stages the body's static
/// anchor.
fn bind_playing_corner_gauge(entries: &[&ControlEntry]) -> Vec<ScenePlacement> {
    entries
        .iter()
        .copied()
        .take(PLAYING_SUBSET_FIRST_ENTRY)
        .filter(|entry| entry_takes_rect(entry))
        .find(|entry| entry.sprite.as_deref() == Some(PLAYING_PEER_GAUGE_SPRITE))
        .map(|entry| place_backdrop_panel(entry, PLAYING_PEER_GAUGE_SPRITE))
        .into_iter()
        .collect()
}

/// Anchor placements for the behind-highway scene among entries
/// `0..213`, in file order. Staging keeps the quoted block ref
/// (`_Playing_BG.ojs` resolves at load through
/// [`load_archive_sprite`]); container-coded entries stay out like
/// the bound runs.
fn bind_playing_behind(entries: &[&ControlEntry]) -> Vec<ScenePlacement> {
    // Stage the behind backdrops AND the strip family (BACK2): the
    // strip placements ride the same anchor staging but paint in the
    // C-chain pass over the notes (placement_is_behind stays false
    // for them, so the behind pass skips them).
    entries
        .iter()
        .take(PLAYING_SUBSET_FIRST_ENTRY)
        .filter(|entry| entry_takes_rect(entry))
        .filter_map(|entry| {
            let sprite = entry.sprite.as_deref()?;
            (is_playing_behind_sprite(sprite) || PLAYING_STRIP_SPRITES.contains(&sprite))
                .then(|| place_backdrop_panel(entry, sprite))
        })
        .collect()
}

/// Pair block entries with `.bnd` rects by code ordinal on the
/// native 800x600 canvas (verified pairing): rect index
/// `(code & 0xFFF) − 1` per entry; a zero low word underflows and an
/// out-of-range ordinal misses, both staging the all-zero rect
/// (anchor draw from the origin, never a skip). Stub blocks stage
/// nothing (step 3); container-coded entries (zero low word) stay
/// unplaced. `STATE_PLAYING` keeps the verified window: its 17 rects
/// lay out the `EXIT`..`VOLUME` run (entries 213–229, ordinals
/// 1–17); the corner member gauge (entry 41) and the static backdrop
/// panels among entries 0–212 stage as anchor placements ahead of
/// them, and the behind-highway scene stages first of the file-order
/// art. Rects no entry claims are ignored (the
/// Playing tail past `VOLUME` rides unloaded).
#[must_use]
pub fn bind_scene_rects(block: &ControlBlock, bnd: &Bnd) -> Vec<ScenePlacement> {
    if is_stub_block(block) {
        return Vec::new();
    }
    if block.name == "STATE_PLAYING" {
        return bind_playing_subset(block, bnd);
    }
    let mut placed = bind_entries_by_ordinal(block, bnd);
    expand_set_clones(block, &mut placed);
    placed
}

/// `SET`-group match key of an entry: the exe's clone rule reads
/// `code & 0xFF000` against the group's `+0x04` word (`docs/ui-loader.md`
/// step 8), which is the second number on the `SET` line.
#[must_use]
pub fn set_group_key(code: u32) -> u32 {
    code & 0xFF_000
}

/// The `SET` group code a block line declares, if it declares one
/// (`SET 0x11 0x00012000` → `Some(0x12000)`; a parameter-less `SET`
/// run declares none).
#[must_use]
fn declared_set_code(params: &[u32]) -> Option<u32> {
    params.get(1).copied().filter(|code| *code != 0)
}

/// Expand every `SET` group under its parent instances (exe loader
/// step 8 + write-back helper `0x5487B0`): a group's members are
/// template-local — their `.bnd` rects sit inside one parent's box —
/// and each parent entry whose code carries the group key clones them
/// with the parent's origin added to the rect. Members that no parent
/// hosts stay single (a group without an instance paints nowhere in
/// the exe either, but dropping art on a rule miss is worse than
/// keeping it visible).
///
/// Verified against 7.55: `STATE_ROOM` parents `EXBUTTON1..6`
/// (`0x1301201B..20`, group `0x12000`) and `SET 0x11 0x00012000`
/// members `Room_Om.ojs (56,62)` / `Room_State.ojs (203,63)` /
/// `Room_Number.ojs (16,14)` land at panel `(26,82)` + rect in the
/// Wine capture `/home/arnim/scratch/ac-room.png` (correlation best
/// match `+0,+0` each); `STATE_WAITING` parents `EXTEND1..8`
/// (`0x16015022..29`, group `0x15000`) put `Wait_BossMark.ojs` at
/// `(37,55)+(1,1) = (38,56)` and `Wait_PCRoomMark.ojs` at
/// `(37,55)+(94,1) = (131,56)`, both within 1 px of
/// `/home/arnim/scratch/ad-wait.png`.
fn expand_set_clones(block: &ControlBlock, placements: &mut Vec<ScenePlacement>) {
    for set in &block.sets {
        let Some(code) = declared_set_code(&set.params) else {
            continue;
        };
        let member_codes: Vec<u32> = set
            .entries
            .iter()
            .filter(|entry| entry_takes_rect(entry) && entry.sprite.is_some())
            .map(|entry| entry.code)
            .collect();
        let parents: Vec<(String, Rect)> = placements
            .iter()
            .filter(|placed| set_group_key(placed.code) == code)
            .map(|placed| (placed.id.clone(), placed.rect))
            .collect();
        let members: Vec<ScenePlacement> = placements
            .iter()
            .filter(|placed| member_codes.contains(&placed.code))
            .cloned()
            .collect();
        if parents.is_empty() || members.is_empty() {
            continue;
        }
        placements.retain(|placed| !member_codes.contains(&placed.code));
        let mut clones = Vec::with_capacity(parents.len() * members.len());
        for (parent_id, parent_rect) in &parents {
            for member in &members {
                clones.push(ScenePlacement {
                    role: PlacementRole::Clone,
                    id: parent_id.clone(),
                    code: member.code,
                    sprite: member.sprite.clone(),
                    rect: Rect {
                        x: parent_rect.x.saturating_add(member.rect.x),
                        y: parent_rect.y.saturating_add(member.rect.y),
                        w: member.rect.w,
                        h: member.rect.h,
                    },
                });
            }
        }
        placements.extend(clones);
    }
}

/// Every paintable entry paired with its ordinal rect through the
/// shared [`pair_entries_with_rects`] pairing (verified, exe
/// `0x548640`): ordinal misses stage the all-zero rect (anchor draw
/// from the origin), and container-coded entries (zero low word)
/// stay out. Paint stays in file order, so `all_entries` order is
/// the order that matters.
fn bind_entries_by_ordinal(block: &ControlBlock, bnd: &Bnd) -> Vec<ScenePlacement> {
    pair_entries_with_rects(block, bnd)
        .into_iter()
        .filter(|placed| entry_takes_rect(placed.entry))
        .map(entry_placement)
        .collect()
}

/// Native rect of one exe-paired entry: the `.bnd` corners, or the
/// all-zero rect on the never-expected missing pair.
fn paired_rect(rect: Option<&BndRect>) -> Rect {
    rect.map(|corners| rect_from_corners(corners.x1, corners.y1, corners.x2, corners.y2))
        .unwrap_or_else(unplaced_rect)
}

/// One scene placement from a shared-pairing result.
fn entry_placement(placed: PlacedControl<'_>) -> ScenePlacement {
    place_entry(placed.entry, paired_rect(placed.rect))
}

/// Playing subset: behind-highway scene first (entries 0–212,
/// anchor-placed, clipped clear of the lane columns at paint), then
/// the static backdrop panels, then the bound run (entries 213–229)
/// paired with the 17 rects by code ordinal (`EXIT` = ordinal 1 →
/// rect 0; the run is capped at the rect count, so the tail past
/// `VOLUME` rides unloaded). Backdrops paint first so the bound
/// gauges and buttons keep their top slot. Container-coded entries
/// stay out in every run; a window ordinal missing the table stages
/// the all-zero rect (anchor draw), like the bound path.
///
/// The eight shadow controls (`IDC_IMAGE_SPLAY_SHADOW1..8`, entries
/// 9..16) deliberately stage no placement here: their `.bnd` pairing
/// would land them on the top-right wait-user strips (rects 8..15),
/// but the exe never paints them there — the seat builder overwrites
/// each shadow control's rect at build time (`FUN_004e00d0` copies
/// `Avatar_Info.bnd` record 3, offsets it by the seat's Map origin
/// minus the backdrop anchor, and stores the rect on the control;
/// assembly `ev_f53e9fee0d0b3934c2a89b4e8b416b90dc49d7eabfeffbba52f100dc8cdeee9f`).
/// The shell paints the pad at paint time from the staged sheets
/// (`paint_playing_slot_chrome`, the deck shadow in `AvatarScene`),
/// where the packed occupied-only ordinal is known.
fn bind_playing_subset(block: &ControlBlock, bnd: &Bnd) -> Vec<ScenePlacement> {
    let entries = block.all_entries();
    let mut placed = bind_playing_corner_gauge(&entries);
    placed.extend(bind_playing_behind(&entries));
    placed.extend(bind_playing_backdrops(&entries));
    placed.extend(
        pair_entries_with_rects(block, bnd)
            .into_iter()
            .skip(PLAYING_SUBSET_FIRST_ENTRY)
            .take(bnd.rects.len())
            .filter(|bound| entry_takes_rect(bound.entry))
            .map(entry_placement),
    );
    placed
}

/// One placement from an entry plus its native layout rect.
fn place_entry(entry: &ControlEntry, rect: Rect) -> ScenePlacement {
    ScenePlacement {
        role: PlacementRole::Single,
        id: entry.id.clone(),
        code: entry.code,
        sprite: entry.sprite.clone(),
        rect,
    }
}

/// Load every named sprite body, skipping missing or undecodable
/// bodies (one bad sprite never blanks the scene). Names that miss
/// the archive — including scrollbar parameters, which are never
/// files (recipe step 9) — or fail to decode contribute nothing.
/// Stage-less form: `_` runtime refs take the bare stem (see
/// [`load_archive_sprite_for_stage`]).
#[must_use]
pub fn load_scene_figures(archive: &[u8], names: &[String]) -> HashMap<String, AvatarFigure> {
    load_scene_figures_for_stage(archive, names, None)
}

/// [`load_scene_figures`] through the room arena stage: `_` runtime
/// refs resolve their stage-numbered siblings (applier `0x4e7850`,
/// [`load_archive_sprite_for_stage`]) — `Playing_BG<stage>.ojs` and
/// the stage-keyed judgement/combo/click/jam kits — while every
/// other name loads verbatim.
#[must_use]
pub fn load_scene_figures_for_stage(
    archive: &[u8],
    names: &[String],
    arena_stage: Option<u16>,
) -> HashMap<String, AvatarFigure> {
    let mut figures = HashMap::new();
    for name in names {
        if figures.contains_key(name) {
            continue;
        }
        if let Some(figure) = load_staged_figure(archive, name, arena_stage) {
            figures.insert(name.clone(), figure);
        }
    }
    figures
}

/// Decode the walked chart's OJN cover section as the loading-gate
/// song illustration, staged under [`LOADING_COVER_SPRITE`]. The JPEG
/// stream runs from the last level slice end to end of file with no
/// EOI marker on every shipped 7.55 chart (14/14 decode 800x600 per
/// `o2jam_file`'s `real_ojn_covers_extract_and_decode`); extraction
/// plus decode plus the RGB888→RGB555 fold all flow through the
/// verified `o2jam_file` readers. One opaque layer at anchor `(0,0)`:
/// the loading painter stretches it full-frame with no colour key
/// (the JPEG carries none — every pixel is art). `None` on any miss
/// — non-chart bytes, unknown magic, undecodable stream — and the
/// loading gate keeps its planet fallback then; nothing is invented.
#[must_use]
pub fn ojn_cover_figure(ojn_bytes: &[u8]) -> Option<AvatarFigure> {
    let stream = o2jam_file::ojn_cover_jpeg(ojn_bytes).ok()?;
    let decoded = o2jam_file::decode_ojn_cover(&stream).ok()?;
    let image = rgb888_to_rgb555(&decoded)?;
    let mut figure = AvatarFigure::default();
    figure.push_layer(FigureLayer {
        image,
        dx: 0,
        dy: 0,
        // Ignored by the opaque loading-cover paint; kept only so
        // the layer stays a well-formed figure member.
        colorkey: 0x0000,
        covered: Vec::new(),
    });
    Some(figure)
}

/// Fold one decoded OJN cover to RGB555 words (5-bit channels; the
/// frame blit composes in RGB555 words). `None` when the pixel
/// buffer does not tile the claimed dimensions.
#[must_use]
fn rgb888_to_rgb555(decoded: &o2jam_file::JpegRgbImage) -> Option<Rgb555Image> {
    let pixels = decoded.width.checked_mul(decoded.height)?.checked_mul(3)?;
    if decoded.pixels.len() != pixels {
        return None;
    }
    let words = decoded
        .pixels
        .as_chunks::<3>()
        .0
        .iter()
        .map(|pixel| {
            let [r, g, b] = *pixel;
            (u16::from(r) >> 3) << 10 | (u16::from(g) >> 3) << 5 | u16::from(b) >> 3
        })
        .collect();
    Some(Rgb555Image {
        w: decoded.width,
        h: decoded.height,
        words,
    })
}

/// Staged view position of one placement (`docs/ui-draw.md`): the
/// exe's image boxes stage view `(0, 0)` and the blit adds the
/// per-frame record anchor, so an anchor offset is the body's
/// authored absolute position — the reference photo pins the
/// disagreeing pair: `BpPoint_Left_bar.ojs` anchor `(2,266)` shows at
/// the far-left edge while its bound rect is `(200,3)`. A zero anchor
/// contributes no position, though, and then the bound rect is the
/// only authored placement data: its scaled origin stages the view
/// (the view-from-rect question `docs/ui-draw.md` leaves open — the
/// eight `Wait_Cover_Avatar.ojs` covers carry anchor `(0,0)` while
/// their eight `State_Waiting.bnd` rects name the seats, and the
/// `Room_*.ojs` lobby icons anchor at `(0,0)` inside their row
/// template). Unbound rects scale to the frame origin, so unbound art
/// still draws at its anchors alone.
fn placement_view_origin(
    figure: &AvatarFigure,
    placement: &ScenePlacement,
    frame: &Frame<'_>,
    shares_body: bool,
) -> (i32, i32) {
    // A `SET` clone's record anchors stay template-local, so its rect
    // positions the body even when the layers carry anchors (exe
    // loader writes back parent-offset rects, `docs/ui-loader.md`
    // step 8). Single placements keep the verified rule: anchored
    // bodies author their own absolute position and ignore the rect.
    if placement.role == PlacementRole::Clone || shares_body || !figure.has_anchor_offset() {
        let scaled = scale_rect_to_frame(&placement.rect, frame.w, frame.h);
        return (scaled.x, scaled.y);
    }
    (0, 0)
}

/// Paint every placed figure in file order (verified step 8: the
/// background lands first and later entries cover it). Each layer
/// blits 1:1 at its record anchor scaled into the frame, over the
/// staged view position of its placement
/// ([`placement_view_origin`]): anchored bodies draw at their
/// anchors, anchor-free bodies at their bound rect origins. Most
/// bound bodies duplicate their rect origins byte-exact
/// (`Normal_TimeBar.ojs` (489,556) == rect[2]), so anchored art lands
/// where its rect bounds it anyway. Placements without a loaded
/// figure are skipped, and live UI ink paints on top in the callers.
pub fn paint_scene_figures(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
) {
    paint_scene_figures_live(frame, placements, figures, |_| true);
}

/// [`paint_scene_figures`] behind a per-placement filter: the scene
/// decides which `SET` clones are live (populated rows and seats
/// paint, empty slots keep their bare plate). Single placements pass
/// any filter that accepts [`PlacementRole::Clone`] filtering only
/// when the caller opts in — see [`clone_instance_live`].
pub fn paint_scene_figures_live(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
    keep: impl Fn(&ScenePlacement) -> bool,
) {
    paint_scene_figures_selected(frame, placements, figures, keep, |_| None);
}

/// [`paint_scene_figures_live`] with one state frame selected per body.
/// A `Some(index)` means the exe's image control shows that frame only
/// (the frame setter swaps surfaces instead of stacking them); `None`
/// keeps the verified all-layers stack for backdrops and stacked kits.
pub fn paint_scene_figures_selected(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
    keep: impl Fn(&ScenePlacement) -> bool,
    frame_index: impl Fn(&ScenePlacement) -> Option<usize>,
) {
    let shared = shared_sprite_names(placements);
    for placement in placements.iter().filter(|placement| keep(placement)) {
        let shares_body = placement
            .sprite
            .as_deref()
            .is_some_and(|sprite| shared.contains(sprite));
        match frame_index(placement) {
            Some(index) => {
                paint_placement_layer(frame, placement, figures, index, shares_body, None);
            }
            None => paint_placed_figure(frame, placement, figures, shares_body),
        }
    }
}

/// Sprite bodies referenced by more than one placement of a scene.
///
/// One record's anchors cannot be the absolute screen position for two
/// instances, so a shared body's anchors stay frame-internal and its
/// placements' rects position it. Verified on 7.55: `Wait_RoomNumber.ojs`
/// serves five top-bar digit wells (`CHNUM_10/01`, `RMNUM_100/010/001`,
/// rects `(100,19)…(193,19)`) with one anchor `(3,0)` — the exe paints
/// the digits in the wells, not at the frame corner — while single-use
/// bodies like `Playing_Exit.ojs` (anchor `(751,554)` == its rect)
/// author their own position.
#[must_use]
pub fn shared_sprite_names(placements: &[ScenePlacement]) -> std::collections::HashSet<&str> {
    let mut seen = std::collections::HashSet::new();
    let mut shared = std::collections::HashSet::new();
    for placement in placements {
        let Some(sprite) = placement.sprite.as_deref() else {
            continue;
        };
        if !seen.insert(sprite) {
            shared.insert(sprite);
        }
    }
    shared
}

/// Liveness of one staged placement for the `SET` clone model: a
/// clone paints only while its owner sits among the first `live`
/// entries of `instances` (the exe clones a row template per
/// populated row and leaves the rest as bare plates). Owners the
/// scene does not list are chrome (scroll tracks, chat lines) and
/// always paint; single placements always paint.
#[must_use]
pub fn clone_instance_live(placed: &ScenePlacement, instances: &[&str], live: usize) -> bool {
    if placed.role != PlacementRole::Clone {
        return true;
    }
    match instances.iter().position(|id| *id == placed.id) {
        Some(index) => index < live,
        None => true,
    }
}

/// The placement's loaded figure: every paint entry opens with
/// this guard (a missing sprite or figure paints nothing).
fn resolve_figure<'a>(
    placement: &ScenePlacement,
    figures: &'a HashMap<String, AvatarFigure>,
) -> Option<&'a AvatarFigure> {
    figures.get(placement.sprite.as_ref()?)
}

/// The placement's loaded figure and its layer `index`: the full
/// sprite -> figure -> layer guard chain as one question, asked by
/// the single-layer paint entries (a missing sprite, figure, or
/// layer paints nothing).
fn resolve_layer<'a>(
    placement: &ScenePlacement,
    figures: &'a HashMap<String, AvatarFigure>,
    index: usize,
) -> Option<(&'a AvatarFigure, &'a FigureLayer)> {
    let figure = resolve_figure(placement, figures)?;
    let layer = figure.layer(index)?;
    Some((figure, layer))
}

/// Paint one layer of a placed figure at its staged view position
/// (the same origin rule as [`paint_placed_figure`], clones included):
/// the hover pass repaints a single frame over the stacked rest paint,
/// so the frame index — not the whole stack — answers the pointer.
/// `clip` optionally narrows the repaint to a native rect (the planet
/// emblem plate reveal), scaled into the frame like every origin.
/// A missing sprite, figure, or layer paints nothing.
pub fn paint_placement_layer(
    frame: &mut Frame<'_>,
    placement: &ScenePlacement,
    figures: &HashMap<String, AvatarFigure>,
    layer_index: usize,
    shares_body: bool,
    clip: Option<Rect>,
) {
    let Some((figure, layer)) = resolve_layer(placement, figures, layer_index) else {
        return;
    };
    let (frame_w, frame_h) = (frame.w, frame.h);
    let clip = clip.map(|rect| scale_rect_to_frame(&rect, frame_w, frame_h));
    if placement.role == PlacementRole::Clone {
        let dest = scale_rect_to_frame(&placement.rect, frame_w, frame_h);
        blit_rgb555_clipped(
            frame,
            &layer.image.view(),
            dest.x + layer.dx,
            dest.y + layer.dy,
            Some(layer.colorkey),
            clip.as_ref(),
        );
        return;
    }
    let (view_x, view_y) = placement_view_origin(figure, placement, frame, shares_body);
    let (dx, dy) = anchor_in_frame(layer.dx, layer.dy, frame_w, frame_h);
    blit_rgb555_clipped(
        frame,
        &layer.image.view(),
        view_x + dx,
        view_y + dy,
        Some(layer.colorkey),
        clip.as_ref(),
    );
}

/// Paint one placed figure, if its sprite loaded: every layer blits
/// 1:1 at its record anchor scaled into the frame, over the staged
/// view position (see [`paint_scene_figures`] for the draw chain),
/// unclipped.
/// Paint one staged strip placement (the C-chain pass; the figure
/// blits skip zero words like every other colorkey blit).
pub fn paint_strip_placement(
    frame: &mut Frame<'_>,
    placement: &ScenePlacement,
    figures: &HashMap<String, AvatarFigure>,
) {
    paint_placed_figure(frame, placement, figures, false);
}

fn paint_placed_figure(
    frame: &mut Frame<'_>,
    placement: &ScenePlacement,
    figures: &HashMap<String, AvatarFigure>,
    shares_body: bool,
) {
    paint_placed_figure_with_record(frame, placement, figures, shares_body, None);
}

/// Paint one placement with an optional owner-selected record. When no
/// owner record is supplied, `ScenePlacement::setup_frame` decides:
/// one placement is one exe image control, so it paints its setup
/// frame per body run, or nothing while setup leaves current frame 0
/// (`FUN_0042f040` skips frame 0).
fn paint_placed_figure_with_record(
    frame: &mut Frame<'_>,
    placement: &ScenePlacement,
    figures: &HashMap<String, AvatarFigure>,
    shares_body: bool,
    owner_record: Option<usize>,
) {
    let Some(figure) = resolve_figure(placement, figures) else {
        return;
    };
    let Some(record) = owner_record.or_else(|| placement.setup_frame()) else {
        return;
    };
    let (view_x, view_y) = placement_view_origin(figure, placement, frame, shares_body);
    for index in figure.body_frame_layers(record) {
        figure.paint_scaled_anchor(frame, index, view_x, view_y, frame.w, frame.h);
    }
}

/// Playing foreground owner records, pinned by setup/capture evidence:
/// - `Normal_TimeBar.ojs`: `FUN_004ed650` sets the time bar frame to
///   its frame-count word via `FUN_0042f780` (count 1) +
///   `FUN_0042f870` (`ev_33d90edf979d864af4ef36bf1485953129b9e73dd11211a883fe813801bfdc00`),
///   so the one-record body paints record 0;
/// - `Life_gauge_left_bar.ojs`, `Jamgauge_left_bar.ojs`,
///   `Jam_gauge_text.ojs`: the 7.55 matched capture (`playing/exe.png`)
///   and paired HUD anchors pin these visible at rest
///   (`docs/playing-runtime-paint.md`). Their frame setter path stays
///   OPEN; the owner selects record 0 for these three sprites only.
///
/// Every other control, including `Playing_Exit.ojs` (created without a
/// `FUN_0042f870` call in `FUN_004ed650`), keeps the strict setup rule
/// and paints nothing while current frame 0 stands.
fn playing_hud_owner_record(sprite: &str) -> Option<usize> {
    matches!(
        sprite,
        "Normal_TimeBar.ojs"
            | "Life_gauge_left_bar.ojs"
            | "Jamgauge_left_bar.ojs"
            | "Jam_gauge_text.ojs"
    )
    .then_some(0)
}

/// True for a behind-highway placement: its sprite names the venue
/// or a note background, quoted or resolved (see
/// [`is_playing_behind_sprite`)).
pub(crate) fn placement_is_behind(placement: &ScenePlacement) -> bool {
    placement.sprite.as_deref().is_some_and(|sprite| {
        is_playing_behind_sprite(sprite) || is_playing_backdrop_sprite(sprite)
    })
}

/// Paint the behind-highway placements, skipping every pixel inside
/// `exclusions` (the lane columns the Playing caller passes): the
/// exe paints the backdrop first of all and later passes cover it,
/// so the art fills the frame whole and only the falling lanes stay
/// uncovered. Like every painter, the rect only positions; the
/// clip comes from the exclusions and the frame alone.
pub fn paint_behind_placements(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
    exclusions: &[Rect],
) {
    let shared = shared_sprite_names(placements);
    for placement in placements
        .iter()
        .filter(|placed| placement_is_behind(placed))
    {
        paint_behind_placement(frame, placement, figures, exclusions, &shared);
    }
}

/// Paint every placement except the behind-highway scene, verbatim
/// in file order: overlay panels and bound gauges keep their top
/// slot over the clipped scene below.
pub fn paint_foreground_placements(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
) {
    let shared = shared_sprite_names(placements);
    for placement in placements.iter().filter(|placed| {
        // The strip family paints in the mid-pipe C-chain slot
        // (paint_curtained_highway, between notes and receptors),
        // never in the generic foreground pass.
        !placement_is_behind(placed)
            && !placed
                .sprite
                .as_deref()
                .is_some_and(|sprite| PLAYING_STRIP_SPRITES.contains(&sprite))
    }) {
        let shares_body = placement
            .sprite
            .as_deref()
            .is_some_and(|sprite| shared.contains(sprite));
        let owner = placement
            .sprite
            .as_deref()
            .and_then(playing_hud_owner_record);
        paint_placed_figure_with_record(frame, placement, figures, shares_body, owner);
    }
}

/// Paint one behind-highway figure, if its sprite loaded: each layer
/// blits 1:1 at its record anchor (scaled into the frame — the same
/// verified draw chain as every painter, over the staged view
/// position), clipped to the fragments outside `exclusions`.
fn paint_behind_placement(
    frame: &mut Frame<'_>,
    placement: &ScenePlacement,
    figures: &HashMap<String, AvatarFigure>,
    exclusions: &[Rect],
    shared: &std::collections::HashSet<&str>,
) {
    let Some(figure) = resolve_figure(placement, figures) else {
        return;
    };
    let frame_record = if placement.sprite.as_deref().is_some_and(|sprite| {
        is_playing_backdrop_sprite(sprite) || matches!(sprite, "Playing_BG.ojs" | "_Playing_BG.ojs")
    }) {
        // `FUN_004dc750` sets the runtime BACK1 body to frame 2
        // (record 1) on the mode-0 arm; the room loader cuts the
        // figure to that frame, and `body_frame_layers(1)` selects it
        // whether or not the cut ran.
        1
    } else {
        match placement.setup_frame() {
            Some(record) => record,
            None => return,
        }
    };
    let shares_body = shared.contains(placement.sprite.as_deref().expect("sprite resolved"));
    let (view_x, view_y) = placement_view_origin(figure, placement, frame, shares_body);
    paint_behind_layers(frame, figure, view_x, view_y, exclusions, frame_record);
}

/// Paint one selected record of each body run through its visible
/// fragments: the layer box (view origin plus frame-scaled anchor)
/// minus the exclusion zones.
fn paint_behind_layers(
    frame: &mut Frame<'_>,
    figure: &AvatarFigure,
    origin_x: i32,
    origin_y: i32,
    exclusions: &[Rect],
    frame_record: usize,
) {
    for index in figure.body_frame_layers(frame_record) {
        if let Some(layer) = figure.layer(index) {
            let (dx, dy) = anchor_in_frame(layer.dx, layer.dy, frame.w, frame.h);
            let layer_box = Rect {
                x: origin_x + dx,
                y: origin_y + dy,
                w: u32::try_from(layer.image.w).unwrap_or(u32::MAX),
                h: u32::try_from(layer.image.h).unwrap_or(u32::MAX),
            };
            for fragment in subtract_rect(&layer_box, exclusions) {
                blit_rgb555_clipped(
                    frame,
                    &layer.image.view(),
                    origin_x + dx,
                    origin_y + dy,
                    Some(layer.colorkey),
                    Some(&fragment),
                );
            }
        }
    }
}

/// Left/top/right/bottom edges of one rect in `i64` space (widths
/// add without overflowing `i32`).
fn rect_edges(rect: &Rect) -> (i64, i64, i64, i64) {
    let left = i64::from(rect.x);
    let top = i64::from(rect.y);
    (left, top, left + i64::from(rect.w), top + i64::from(rect.h))
}

/// Intersection of two rects (`None` when they do not overlap).
fn intersect_rects(first: &Rect, second: &Rect) -> Option<Rect> {
    let (first_left, first_top, first_right, first_bottom) = rect_edges(first);
    let (second_left, second_top, second_right, second_bottom) = rect_edges(second);
    let (left, top) = (first_left.max(second_left), first_top.max(second_top));
    let (right, bottom) = (
        first_right.min(second_right),
        first_bottom.min(second_bottom),
    );
    if right <= left || bottom <= top {
        return None;
    }
    Some(Rect {
        x: i32::try_from(left).unwrap_or(i32::MAX),
        y: i32::try_from(top).unwrap_or(i32::MAX),
        w: u32::try_from(right - left).unwrap_or(0),
        h: u32::try_from(bottom - top).unwrap_or(0),
    })
}

/// Fragments of `rect` outside every exclusion, in row order (top
/// strip, middle sides, bottom strip per cut).
fn subtract_rect(rect: &Rect, exclusions: &[Rect]) -> Vec<Rect> {
    let mut visible = vec![*rect];
    for cut in exclusions {
        visible = visible
            .into_iter()
            .flat_map(|kept| subtract_cut(&kept, cut))
            .collect();
    }
    visible
}

/// Fragments of `kept` outside one cut: the top strip above the
/// overlap, the bottom strip below it, and the middle row split
/// into left/right (empty pieces dropped).
fn subtract_cut(kept: &Rect, cut: &Rect) -> Vec<Rect> {
    let Some(overlap) = intersect_rects(kept, cut) else {
        return vec![*kept];
    };
    let (kept_left, kept_top, kept_right, kept_bottom) = rect_edges(kept);
    let (cut_left, cut_top, cut_right, cut_bottom) = rect_edges(&overlap);
    let mut fragments = Vec::new();
    push_fragment(&mut fragments, kept_left, kept_top, kept_right, cut_top);
    push_fragment(
        &mut fragments,
        kept_left,
        cut_bottom,
        kept_right,
        kept_bottom,
    );
    push_fragment(&mut fragments, kept_left, cut_top, cut_left, cut_bottom);
    push_fragment(&mut fragments, cut_right, cut_top, kept_right, cut_bottom);
    fragments
}

/// Push one edge-box fragment unless it is empty (coordinates stay
/// inside `i32` range: every edge comes from an input rect edge).
fn push_fragment(fragments: &mut Vec<Rect>, left: i64, top: i64, right: i64, bottom: i64) {
    if right <= left || bottom <= top {
        return;
    }
    fragments.push(Rect {
        x: i32::try_from(left).unwrap_or(i32::MAX),
        y: i32::try_from(top).unwrap_or(i32::MAX),
        w: u32::try_from(right - left).unwrap_or(0),
        h: u32::try_from(bottom - top).unwrap_or(0),
    });
}

/// Shop-portrait slots leading every item row's sprite table (never
/// worn, `docs/file-formats/opi.md`).
const ITEM_ICON_SLOTS: usize = 2;
/// Large shop portrait of the two icon slots. `State_ItemShop.bnd` pairs
/// `ITEMSHOW1..8` with 109x81 rects and the small `MYBAGITEM1..10` with
/// 73x57 rects; the installed table's slot 0 holds the 109x81-size family,
/// so slot 0 is the goods-card source (#363). Slot 1 stays the bag source.
const SHOP_PORTRAIT_SLOT: usize = 0;
/// Full-body sprite slot of an item row. The card figures in the v3
/// 7.55 entry frame match this family, not the slot-0 thumbnails.
const SHOP_FEATURED_FIGURE_SLOT: usize = 2;
/// Pose frame the exe's set-item cards hold on the v3 entry capture.
/// Pixel-matched exactly on all four full bodies in frame
/// `060ab2af…de680`. This is the anchor reference for every other
/// card phase, not a fixed pose for all captures.
pub const SHOP_FEATURED_FIGURE_FRAME: usize = 21;
/// Pose frame the exe's set-item cards hold on the v3 cart capture.
/// The two cards not covered by BUYITEM's MESSAGE sheet (`SA0401.ojs`
/// and `SA0302.ojs`) match frame 9 word-for-word in frame
/// `c2e056b8…03e45`. The source is CAvatar's phase counter at
/// `+0x1ec`, 66 ms per step and 48 steps per wrap (paint file
/// `0x12b9b0`, ev `4b2486be…f23df3`; `docs/parity/shop-cart-pose.md`).
pub const SHOP_CART_FEATURED_FIGURE_FRAME: usize = 9;

/// Full-body sprite name of one item row (slot 2 of its sprite table).
#[must_use]
pub fn shop_featured_figure_name(row: &o2jam_file::AvatarItemRow) -> Option<&str> {
    let (_, name) = row.sprites.get(SHOP_FEATURED_FIGURE_SLOT)?;
    (!name.is_empty()).then_some(name.as_str())
}

/// Full-body card figures for every catalog row that resolves, keyed
/// by item id. Only the entry phase ([`SHOP_FEATURED_FIGURE_FRAME`])
/// is decoded per body.
#[must_use]
pub fn load_shop_featured_figures(
    archive: &[u8],
    table: &AvatarItemTable,
) -> HashMap<u32, AvatarFigure> {
    load_shop_featured_figures_at_frame(archive, table, SHOP_FEATURED_FIGURE_FRAME)
}

/// Full-body card figures at one sampled pose phase. The decoded
/// layer's anchor is relative to the entry reference frame, so the
/// painter can hold the pinned card origin while the exe's own frame
/// anchor shifts the image (file `0x12b9b0`, ev `4b2486be…f23df3`).
#[must_use]
pub fn load_shop_featured_figures_at_frame(
    archive: &[u8],
    table: &AvatarItemTable,
    frame: usize,
) -> HashMap<u32, AvatarFigure> {
    let Ok(entries) = o2jam_file::parse_opi(archive) else {
        return HashMap::new();
    };
    table
        .rows
        .iter()
        .filter_map(|row| {
            let filename = shop_featured_figure_name(row)?;
            let entry = find_opi_entry(&entries, &archive_name(filename))?;
            let sprite = o2jam_file::parse_sprite55(opi_entry_body(archive, entry).ok()?).ok()?;
            let figure = AvatarFigure::from_sprite55_frame_relative_to(
                &sprite,
                frame,
                SHOP_FEATURED_FIGURE_FRAME,
            );
            (!figure.is_empty()).then_some((row.item_id, figure))
        })
        .collect()
}
/// Five pose variants per part block, each declaring one male and one
/// female slot.
const PART_VARIANT_SLOTS: usize = 5;
/// Male and female slot per variant: even slots male, odd female.
const SEX_SLOTS: usize = 2;
/// Slot parity of the male body and of the female one.
const MALE_SLOT_OFFSET: usize = 0;
const FEMALE_SLOT_OFFSET: usize = 1;
/// Part blocks per row: everything the row's slots carry after the
/// icons splits into blocks of male/female variant pairs.
const ITEM_PART_BLOCKS: usize =
    (o2jam_file::AVATAR_SPRITE_SLOTS - ITEM_ICON_SLOTS) / (PART_VARIANT_SLOTS * SEX_SLOTS);

/// Pose family a worn avatar kit draws its part blocks in.
///
/// The five variant slots of a part block are the idle pose plus the
/// four instrument-playing poses, and the 7.55 exe picks ONE of them
/// for the whole avatar from the instrument it wears: the paint's
/// pose-row switch on catalog record byte `+4` (`FUN_0052b9b0` at VA
/// `0x52ba28`, landed as `effect_state::pose_row_for_catalog_byte`,
/// ev_d9197fff…) maps `0xf/0x10/0x11/0x12` to rows `4/1/3/2`, and
/// row indices share the variant numbering in [`AvatarPose::variant`].
/// A kit with no instrument wears the idle pose `I`. All parts
/// advance together on the paint clock inside that pose; the pose
/// itself never changes while the kit stays the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvatarPose {
    /// Idle pose (`I` slots): a one-image still for most garments.
    Idle,
    /// Guitar-playing pose (`G` slots).
    Guitar,
    /// Bass-playing pose (`B` slots).
    Bass,
    /// Keyboard-playing pose (`K` slots).
    Keyboard,
    /// Drum-playing pose (`D` slots).
    Drum,
}

/// Item-row type byte of the instrument skins that select a playing
/// pose (`docs/equip.md`: `0x0f..0x12` = keyboard/guitar/drum/bass).
const INSTRUMENT_TYPES: std::ops::RangeInclusive<u32> = 0x0F..=0x12;

impl AvatarPose {
    /// Pose one item row declares (`Idle` for every non-instrument row).
    #[must_use]
    pub fn of_item(row: &o2jam_file::AvatarItemRow) -> Self {
        // Paint pose-row switch on record byte `+4` (VA `0x52ba28` in
        // `FUN_0052b9b0`; the byte is the row's item type, `docs/equip.md`):
        // `0xf/0x10/0x11/0x12 -> rows 4/1/3/2`, default row 0. Routed
        // through the landed effect-state machine so the switch lives
        // in one place (`o2jam_game::effect_state`, ev_d9197fff…).
        Self::from_pose_row(o2jam_game::effect_state::pose_row_for_catalog_byte(
            u8::try_from(row.item_type & 0xFF).unwrap_or(0),
        ))
    }

    /// Pose family for a pose-row index — the `0x64c770` row order:
    /// 0 idle, 1 guitar, 2 bass, 3 keyboard, 4 drum.
    #[must_use]
    fn from_pose_row(row: usize) -> Self {
        match row {
            1 => Self::Guitar,
            2 => Self::Bass,
            3 => Self::Keyboard,
            4 => Self::Drum,
            _ => Self::Idle,
        }
    }

    /// Variant slot index of this pose inside a part block.
    #[must_use]
    fn variant(self) -> usize {
        match self {
            Self::Idle => 0,
            Self::Guitar => 1,
            Self::Bass => 2,
            Self::Keyboard => 3,
            Self::Drum => 4,
        }
    }
}

/// Pose family a worn kit draws: the instrument pose when the kit
/// carries an instrument skin, else the idle pose (`docs/equip.md`).
#[must_use]
pub fn worn_pose<'a>(rows: impl IntoIterator<Item = &'a o2jam_file::AvatarItemRow>) -> AvatarPose {
    rows.into_iter()
        .find(|row| INSTRUMENT_TYPES.contains(&(row.item_type & 0xFF)))
        .map_or(AvatarPose::Idle, AvatarPose::of_item)
}

/// Body a part block declares for one sex parity and pose variant
/// (`None` when the block holds no slot for it).
fn body_in_part(
    row: &o2jam_file::AvatarItemRow,
    part: usize,
    variant: usize,
    sex_offset: usize,
) -> Option<&str> {
    let (_, name) = row
        .sprites
        .get(part_variant_slot(part, variant, sex_offset))?;
    (!name.is_empty()).then_some(name.as_str())
}

/// Slot index of one part variant: the part blocks start after the two
/// shop icons, and inside a block the variants alternate male/female.
fn part_variant_slot(part: usize, variant: usize, sex_offset: usize) -> usize {
    ITEM_ICON_SLOTS + part * PART_VARIANT_SLOTS * SEX_SLOTS + variant * SEX_SLOTS + sex_offset
}

/// The bodies the wearer draws from one item row: one per part block
/// the row declares, in block order, in the kit's pose (`docs/equip.md`).
///
/// A row spreads its parts across four blocks of five male plus five
/// female variant slots (`docs/file-formats/opi.md`): a plain garment
/// fills block 0, a jacket adds its sleeves in blocks 1 and 2. The
/// five variants of a block are five poses of the SAME part — the
/// unisex items repeat one file across their slots, and item 376
/// (`마이콜잭손 상의`) carries five jacket poses per block. Wearing
/// every slot painted those poses on top of each other at one anchor:
/// the stacked ghost hands of ticket #222.
///
/// Pinned selection (`docs/equip.md`, ADR-0016): the exe reads the
/// pose variant the kit's instrument declares for every block, in the
/// wearer's parity, and returns null when that exact slot is empty.
/// No other parity or pose stands in, so a block can draw nothing.
#[must_use]
pub fn pick_wear_sprites(
    row: &o2jam_file::AvatarItemRow,
    male: bool,
    pose: AvatarPose,
) -> Vec<String> {
    let wearer_parity = if male {
        MALE_SLOT_OFFSET
    } else {
        FEMALE_SLOT_OFFSET
    };
    let variant = pose.variant();
    (0..ITEM_PART_BLOCKS)
        .filter_map(|part| body_in_part(row, part, variant, wearer_parity))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod avatar_figure_tests {
    use super::*;
    use o2jam_file::parse_sprite55;
    use std::path::Path;

    /// CONFIRMED: CCBackground 0x10 setup mode2 -> record0; CCButton 0x20 styles 4/b/c -> record0; other classes leave current frame0. Evidence: ev_ce8ab7ee10e41e689fcec0491a974ed25b9c2a7a5aa761fd974be82fa65cf038, ev_d309f32577e5bfe355b807c79a55abf85b004926b8451a091c13a2f88b4ec5c5, ev_9855f50702aab35125682dec7da720f1259f33ce88e493d78da5f2ba4c23b48e; seam: class setup frame table.
    #[test]
    fn setup_frame_follows_the_exe_class_style_rules() {
        // CCBackground (`0x10` class): setup mode 2 leaves rest/current
        // 1 -> record 0 (`ev_0ee96849…`).
        assert_eq!(exe_setup_frame(0x1310_0001), Some(0));
        // CCButton (`0x20`) styles `4`, `b`, and `c` leave rest/current 1
        // (`ev_d309f325…`, `ev_fa90e5e8…`).
        assert_eq!(exe_setup_frame(0x1320_4001), Some(0));
        assert_eq!(exe_setup_frame(0x1320_B001), Some(0));
        assert_eq!(exe_setup_frame(0x1320_C001), Some(0));
        assert_eq!(exe_setup_frame(0x2520_0002), None); // style 0
        assert_eq!(exe_setup_frame(0x2520_A005), None); // style a
        assert_eq!(exe_setup_frame(0x2520_900C), None); // style 9
                                                        // CCImageBox (`0x50`): setup mode 1 leaves current 0, and the
                                                        // draw gate skips frame 0 (`ev_36b64015…`, `ev_59ae8dd8…`).
        assert_eq!(exe_setup_frame(0x1B50_0001), None);
        assert_eq!(exe_setup_frame(0x1B20_0001), None);
        // Toggle (`0x01`), text (`0x40`), and tab (`0x60`) families
        // leave no image frame at setup.
        assert_eq!(exe_setup_frame(0x1301_201B), None);
        assert_eq!(exe_setup_frame(0x1A40_001B), None);
        assert_eq!(exe_setup_frame(0x2550_0002), None);
    }

    /// OPEN DEVIATION: featured card uses SA0501.ojs frame 21 full-body sprite (127x168 at 81,40). Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: trace the exe featured-card pose/frame selector and capture; seam: v3 capture-pinned frame mapping.
    #[test]
    fn featured_card_figure_uses_the_full_body_sprite_at_the_exe_pose() {
        // Live caller chain: `stage_online_identity` -> `set_avatar_source`
        // -> `paint_shop_featured_icons` -> this loader. The v3 exe entry
        // frame (sha256 `060ab2af…de680`) matches slot 2 frame 21 of
        // `SA0501.ojs` pixel-for-pixel, not the stretched slot-0 thumbnail.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
        let Some(source) = super::super::avatar_source::read_installed_avatar(&root) else {
            println!("SKIP featured_card_figure_uses_the_full_body_sprite_at_the_exe_pose: missing install-root avatar archive");
            return;
        };
        let row = source
            .table()
            .rows
            .iter()
            .find(|row| row.item_id == 1541)
            .expect("installed table carries the new-arrival row");
        let name = shop_featured_figure_name(row).expect("row declares a full body sprite");
        assert_eq!(name, "SA0501.ojs");
        let entries = o2jam_file::parse_opi(source.archive()).expect("archive directory");
        let entry = o2jam_file::find_opi_entry(&entries, &archive_name(name))
            .expect("full body sprite in archive");
        let body = o2jam_file::opi_entry_body(source.archive(), entry).expect("sprite in bounds");
        let sprite = parse_sprite55(body).expect("sprite parses");
        let figure = AvatarFigure::from_sprite55_frame(&sprite, SHOP_FEATURED_FIGURE_FRAME);
        let layer = figure.layer(0).expect("one pose layer");
        assert_eq!((layer.image.w, layer.image.h), (127, 168));
        assert_eq!((layer.dx, layer.dy), (81, 40));
        assert_eq!(layer.colorkey, 0x7d5f);
    }

    /// OPEN DEVIATION: cart card uses SA0302.ojs frame 9 (69x144 anchor 0,-2) vs entry frame (72x141). Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: trace the exe cart-card frame/phase selector; seam: v3 capture-pinned cart phase.
    #[test]
    fn cart_card_figure_uses_the_exe_cart_phase_and_relative_anchor() {
        // Live caller chain: `write_shots` -> `shoot_shop_cart` ->
        // `stage_shop_cart_game` -> `load_shop_featured_figures_at_frame`
        // -> `paint_shop_featured_icons`. The v3 cart frame
        // `c2e056b8…03e45` matches `SA0302.ojs` frame 9, whose record
        // anchor is two rows above the entry reference frame 21.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../install-root");
        let Some(source) = super::super::avatar_source::read_installed_avatar(&root) else {
            println!("SKIP cart_card_figure_uses_the_exe_cart_phase_and_relative_anchor: missing install-root avatar archive");
            return;
        };
        let row = source
            .table()
            .rows
            .iter()
            .find(|row| shop_featured_figure_name(row) == Some("SA0302.ojs"))
            .expect("installed table carries the fourth new-arrival row");
        let cart = load_shop_featured_figures_at_frame(
            source.archive(),
            source.table(),
            SHOP_CART_FEATURED_FIGURE_FRAME,
        );
        let cart_layer = cart
            .get(&row.item_id)
            .and_then(|figure| figure.layer(0))
            .expect("cart phase decodes the fourth card body");
        assert_eq!((cart_layer.image.w, cart_layer.image.h), (69, 144));
        assert_eq!((cart_layer.dx, cart_layer.dy), (0, -2));

        let entry = load_shop_featured_figures(source.archive(), source.table());
        let entry_layer = entry
            .get(&row.item_id)
            .and_then(|figure| figure.layer(0))
            .expect("entry phase decodes the fourth card body");
        assert_eq!((entry_layer.image.w, entry_layer.image.h), (72, 141));
        assert_eq!((entry_layer.dx, entry_layer.dy), (0, 0));
    }

    /// Minimal container: header + one record + blob (mirrors the
    /// `o2jam-file` synthetic builders).
    fn sprite55_blob(tag: u16, colorkey: u16, w: u16, h: u16, pixels: &[u8]) -> Vec<u8> {
        let mut blob = Vec::new();
        blob.extend_from_slice(&tag.to_le_bytes());
        blob.extend_from_slice(&o2jam_file::SPRITE55_MAGIC.to_le_bytes());
        blob.extend_from_slice(&1u16.to_le_bytes());
        blob.extend_from_slice(&colorkey.to_le_bytes());
        blob.extend_from_slice(&0u16.to_le_bytes());
        blob.extend_from_slice(&0u16.to_le_bytes());
        blob.extend_from_slice(&w.to_le_bytes());
        blob.extend_from_slice(&h.to_le_bytes());
        blob.extend_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(&(pixels.len() as u32).to_le_bytes());
        blob.extend_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(pixels);
        blob
    }

    /// CONFIRMED: raw sprite55 2x1 decodes with magenta colorkey and opaque red pixel. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure sprite55 codec.
    #[test]
    fn decodes_first_image_with_colorkey() {
        // 2x1: magenta colorkey, then red.
        let blob = sprite55_blob(1, 0x7D5F, 2, 1, &[0x5F, 0x7D, 0x00, 0x7C]);
        let sprite = parse_sprite55(&blob).unwrap();
        let figure = AvatarFigure::from_sprite55(&sprite);
        assert_eq!(figure.len(), 1);
        let mut buf = vec![0x123456u32; 2];
        figure.paint(
            &mut Frame {
                buf: &mut buf,
                w: 2,
                h: 1,
            },
            0,
            0,
        );
        assert_eq!(buf, vec![0x123456, o2jam_render::pack_xrgb(255, 0, 0)]);
    }

    /// CONFIRMED: a sprite image whose byte size is not raw is skipped. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure sprite55 codec.
    #[test]
    fn skips_non_raw_images() {
        // Claims 2x2 but stores 2 bytes: not raw, skipped.
        let blob = sprite55_blob(0, 0x0000, 2, 2, &[0xAA, 0xBB]);
        let sprite = parse_sprite55(&blob).unwrap();
        assert!(AvatarFigure::from_sprite55(&sprite).is_empty());
    }

    fn wear_row(sprites: Vec<(u8, &str)>) -> o2jam_file::AvatarItemRow {
        o2jam_file::AvatarItemRow {
            item_id: 1,
            item_type: 0,
            price: 0,
            params: [0; 4],
            flags: (0, 0),
            name: String::new(),
            description: String::new(),
            sprites: sprites
                .into_iter()
                .map(|(flag, name)| (flag, name.to_owned()))
                .collect(),
        }
    }

    /// CONFIRMED: wearer parity selects male even / female odd slot and one body per part. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: selector 0x52e730 parity + pose slot model.
    #[test]
    fn wear_picks_one_body_per_part_from_the_wearer_parity() {
        // Even slots are male, odd female; the five variants of a part
        // are poses of one body, so one of them is worn (ticket #222:
        // wearing all five stacked ghost hands at one anchor).
        let row = wear_row(vec![
            (1, "icon.oji"),
            (1, "icon.oji"),
            (1, "27M23001.oji"),
            (1, "27F23001.oji"),
            (1, "27M23001.oji"),
            (1, "27F23001.oji"),
        ]);
        assert_eq!(
            pick_wear_sprites(&row, true, AvatarPose::Idle),
            vec!["27M23001.oji".to_owned()]
        );
        assert_eq!(
            pick_wear_sprites(&row, false, AvatarPose::Idle),
            vec!["27F23001.oji".to_owned()]
        );
    }

    /// CONFIRMED: each part block yields one body (torso + two sleeves), not fifteen. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: selector 0x52e730 per-block pick.
    #[test]
    fn wear_picks_one_body_for_each_part_block() {
        // A jacket declares a torso in block 0 and its two sleeves in
        // blocks 1 and 2 (item 376 shape): three bodies, never fifteen.
        let mut sprites: Vec<(u8, &str)> = vec![(1, "icon.oji"), (1, "icon.oji")];
        sprites.extend(std::iter::repeat_n((1, ""), 40));
        sprites[2].1 = "torso-I.oji";
        sprites[4].1 = "torso-G.oji";
        sprites[12].1 = "arml-I.oji";
        sprites[22].1 = "armr-I.oji";
        let row = wear_row(sprites);
        assert_eq!(
            pick_wear_sprites(&row, true, AvatarPose::Idle),
            vec![
                "torso-I.oji".to_owned(),
                "arml-I.oji".to_owned(),
                "armr-I.oji".to_owned()
            ]
        );
    }

    /// CONFIRMED: one kit pose letter applies to every block; missing kit pose draws nothing. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: selector 0x52e730 pose switch (ADR-0016).
    #[test]
    fn wear_follows_the_kit_pose_in_every_block() {
        // Pinned exe rule (`docs/equip.md`): the pose letter is ONE
        // choice for the whole avatar, so every block wears the same
        // letter — a guitar kit wears the `G` torso with its `G`
        // sleeves, never the idle `I` pose of a block that has it.
        let mut sprites: Vec<(u8, &str)> = vec![(1, "icon.oji"), (1, "icon.oji")];
        sprites.extend(std::iter::repeat_n((1, ""), 40));
        sprites[2].1 = "torso-I.oji";
        sprites[4].1 = "torso-G.oji";
        sprites[12].1 = "arml-I.oji";
        sprites[14].1 = "arml-G.oji";
        sprites[22].1 = "armr-I.oji";
        sprites[24].1 = "armr-G.oji";
        let row = wear_row(sprites);
        assert_eq!(
            pick_wear_sprites(&row, true, AvatarPose::Guitar),
            vec![
                "torso-G.oji".to_owned(),
                "arml-G.oji".to_owned(),
                "armr-G.oji".to_owned()
            ]
        );
        assert!(
            pick_wear_sprites(&row, true, AvatarPose::Drum).is_empty(),
            "a block without the kit pose draws nothing (ADR-0016)"
        );
    }

    /// CONFIRMED: instrument row type 0xf/0x10/0x11/0x12 selects pose rows 4/1/3/2. Evidence: ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef; seam: pose-row switch 0x52b9b0; pure kit mapping.
    #[test]
    fn worn_pose_reads_the_instrument_row_type() {
        // Live caller chain: `load_worn_figure` -> `worn_pose` ->
        // `AvatarPose::of_item` -> `pick_wear_sprites` (every block
        // wears the one kit pose). Paint pose-row switch on record
        // byte `+4` (VA `0x52ba28`, ev_d9197fff…): `0xf -> row 4`,
        // `0x10 -> row 1`, `0x11 -> row 3`, `0x12 -> row 2`; any other
        // row type keeps the idle pose.
        let mut guitar = wear_row(Vec::new());
        guitar.item_type = 16;
        let mut bass = wear_row(Vec::new());
        bass.item_type = 18;
        let mut row_type_0f = wear_row(Vec::new());
        row_type_0f.item_type = 15;
        let mut row_type_11 = wear_row(Vec::new());
        row_type_11.item_type = 17;
        let top = wear_row(Vec::new());
        assert_eq!(worn_pose([&top]), AvatarPose::Idle);
        assert_eq!(worn_pose([&top, &guitar]), AvatarPose::Guitar);
        assert_eq!(worn_pose([&bass]), AvatarPose::Bass);
        assert_eq!(worn_pose([&row_type_0f]), AvatarPose::Drum, "0xf -> row 4");
        assert_eq!(
            worn_pose([&row_type_11]),
            AvatarPose::Keyboard,
            "0x11 -> row 3"
        );
    }

    /// 7.55 selector VA `0x52e730` returns null on an empty exact slot
    /// (ADR-0016); no other parity or pose stands in.
    /// CONFIRMED: empty exact pose/parity slot returns no body. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: selector 0x52e730 null return (ADR-0016).
    #[test]
    fn empty_pose_slot_selector_returns_no_body() {
        // seam: ADR-0016 defines this picker contract; `load_worn_figure`
        // stacks only the bodies returned here, so no body means no
        // substitute pixels from any other parity or pose.
        let row = wear_row(vec![
            (1, "icon.oji"),
            (1, "icon.oji"),
            (1, ""),
            (1, "other-parity.oji"),
            (1, "other-pose.oji"),
        ]);
        assert!(
            pick_wear_sprites(&row, true, AvatarPose::Idle).is_empty(),
            "an empty idle male slot must not draw the female or guitar body"
        );
    }

    /// Ticket #913: the worn figure must not paint a stand-in body when
    /// the item row has no sprite in the kit's pose and wearer parity.
    /// The 7.55 selector at VA `0x52e730` returns null there (ADR-0016).
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> stage_online_identity
    ///   -> connect::stack_worn_figure -> o2jam_shell::load_worn_figure
    ///   -> compose_worn_rows -> pick_wear_sprites -> AvatarFigure::paint.
    /// Archives absent -> N/A (synthetic archive and table).
    /// CONFIRMED: empty exact slot stages no substitute body from other parity/pose. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: selector 0x52e730 null return (ADR-0016).
    #[test]
    fn empty_pose_slot_stages_no_substitute_body() {
        let other_parity = sprite55_blob(1, 0, 1, 1, &[0xE0, 0x03]);
        let other_pose = sprite55_blob(1, 0, 1, 1, &[0x1F, 0x00]);
        let archive = opa_blob(&[
            ("other-parity.ojs", &other_parity),
            ("other-pose.ojs", &other_pose),
        ]);
        let table = o2jam_file::AvatarItemTable {
            rows: vec![item_row(
                5,
                &[
                    "icon.oji",
                    "icon.oji",
                    "",
                    "other-parity.oji",
                    "other-pose.oji",
                ],
            )],
        };

        let figure = load_worn_figure(&archive, &table, &[5], true);

        assert!(
            figure.is_empty(),
            "the empty idle male slot stages no body at all"
        );
    }

    /// CONFIRMED: female wearer with empty idle slot does not draw the male body. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: selector 0x52e730 parity split.
    #[test]
    fn empty_pose_slot_ignores_the_male_parity_for_a_female_wearer() {
        // seam: ADR-0016 defines this picker contract; no caller
        // substitutes a body when the exact slot is empty.
        let row = wear_row(vec![
            (1, "icon.oji"),
            (1, "icon.oji"),
            (1, "male-body.oji"),
            (1, ""),
        ]);
        assert!(
            pick_wear_sprites(&row, false, AvatarPose::Idle).is_empty(),
            "a female wearer must not draw the male body from that pose"
        );
    }

    /// CONFIRMED: layers composite in push order at their record anchors with colorkey skip. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure figure painter.
    #[test]
    fn layers_composite_at_anchors_in_order() {
        use o2jam_render::Rgb555Image;
        let mut figure = AvatarFigure::default();
        figure.push_layer(FigureLayer {
            image: Rgb555Image::decode(&[0x00, 0x7C, 0x00, 0x7C], 2, 1).unwrap(),
            dx: 0,
            dy: 0,
            colorkey: 0x0000,
            covered: Vec::new(),
        });
        figure.push_layer(FigureLayer {
            image: Rgb555Image::decode(&[0xE0, 0x03, 0xE0, 0x03], 2, 1).unwrap(),
            dx: 1,
            dy: 0,
            colorkey: 0x0000,
            covered: Vec::new(),
        });
        let mut buf = vec![0u32; 3];
        figure.paint(
            &mut Frame {
                buf: &mut buf,
                w: 3,
                h: 1,
            },
            0,
            0,
        );
        // Red base, then green over x 1..3 (colorkey black skips nothing here).
        assert_eq!(buf[0], o2jam_render::pack_xrgb(255, 0, 0));
        assert_eq!(buf[1], o2jam_render::pack_xrgb(0, 255, 0));
        assert_eq!(buf[2], o2jam_render::pack_xrgb(0, 255, 0));
    }

    /// Minimal `.opa`: header + bodies + trailing entry table.
    fn opa_blob(bodies: &[(&str, &[u8])]) -> Vec<u8> {
        use o2jam_file::{
            OPI_ENTRY_LEN, OPI_HEADER_LEN, OPI_NAME_OFF, OPI_OFFSET_OFF, OPI_RESERVED_OFF,
            OPI_SIZE_OFF,
        };
        let mut blob = vec![0u8; OPI_HEADER_LEN];
        blob[..4].copy_from_slice(&1u32.to_le_bytes());
        blob[4..8].copy_from_slice(&(bodies.len() as u32).to_le_bytes());
        let mut off = OPI_HEADER_LEN as u32;
        let mut table = Vec::new();
        for (name, body) in bodies {
            let mut entry = vec![0u8; OPI_ENTRY_LEN];
            entry[..4].copy_from_slice(&1u32.to_le_bytes());
            entry[OPI_NAME_OFF..OPI_NAME_OFF + name.len()].copy_from_slice(name.as_bytes());
            entry[OPI_OFFSET_OFF..OPI_OFFSET_OFF + 4].copy_from_slice(&off.to_le_bytes());
            entry[OPI_SIZE_OFF..OPI_SIZE_OFF + 4]
                .copy_from_slice(&(body.len() as u32).to_le_bytes());
            entry[OPI_RESERVED_OFF..OPI_RESERVED_OFF + 4]
                .copy_from_slice(&(body.len() as u32).to_le_bytes());
            table.push(entry);
            off += body.len() as u32;
        }
        for (name, body) in bodies {
            let _ = name;
            blob.extend_from_slice(body);
        }
        for entry in table {
            blob.extend_from_slice(&entry);
        }
        blob
    }

    fn item_row(id: u32, slots: &[&str]) -> o2jam_file::AvatarItemRow {
        typed_item_row(id, 6, slots)
    }

    fn typed_item_row(id: u32, item_type: u32, slots: &[&str]) -> o2jam_file::AvatarItemRow {
        o2jam_file::AvatarItemRow {
            item_id: id,
            item_type,
            price: 0,
            params: [0; 4],
            flags: (0, 0),
            name: String::new(),
            description: String::new(),
            sprites: slots.iter().map(|name| (1u8, (*name).to_owned())).collect(),
        }
    }

    /// CONFIRMED: worn figure resolves male/female slots from the sprite names and stacks them. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: model fixture over worn-row composer.
    #[test]
    fn worn_figure_stacks_resolved_sprites() {
        let red = sprite55_blob(1, 0x0000, 2, 1, &[0x00, 0x00, 0x00, 0x7C]);
        let green = sprite55_blob(1, 0x0000, 1, 1, &[0xE0, 0x03]);
        let archive = opa_blob(&[("01F01001.ojs", &red), ("01F01002.ojs", &green)]);
        let table = o2jam_file::AvatarItemTable {
            rows: vec![item_row(
                5,
                &["icon.oji", "icon.oji", "01F01001.oji", "01F01002.oji"],
            )],
        };
        let male = load_worn_figure(&archive, &table, &[5], true);
        assert_eq!(male.len(), 1);
        let female = load_worn_figure(&archive, &table, &[5], false);
        assert_eq!(female.len(), 1);
        let mut buf = vec![0u32; 2];
        male.paint(
            &mut Frame {
                buf: &mut buf,
                w: 2,
                h: 1,
            },
            0,
            0,
        );
        assert_eq!(buf[1], o2jam_render::pack_xrgb(255, 0, 0));
        let mut buf = vec![0u32; 1];
        female.paint(
            &mut Frame {
                buf: &mut buf,
                w: 1,
                h: 1,
            },
            0,
            0,
        );
        assert_eq!(buf[0], o2jam_render::pack_xrgb(0, 255, 0));
    }

    /// Ticket #243: empty equipment stages the exe's naked default
    /// body and face (#336 EV-336-A..D, `docs/equip.md`), not an empty
    /// figure. Synthetic sprites stand in for the pinned ids 30/35/36.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> stage_online_identity
    ///   -> connect::stack_worn_figure -> o2jam_shell::load_worn_figure
    ///   (also ScreenGame::stage_seat_figures and restage_shop_avatar).
    /// Archives absent -> N/A (synthetic archive and table).
    /// CONFIRMED: `FUN_00540e40` (`ev_e745df128098894bb6140c0ad4b996072c4bcd11504dbe992db27d63a1ecffa6`) writes base kit
    /// 30/31/33/32/34 into types 0..4 and `FUN_0053fe50`
    /// (`ev_e0e0390067552fb4ff7957af58ad0357c996a2eaf6b0f0c9810db363897d4971`)
    /// fills default face 35/36; absent rows in this synthetic table are
    /// skipped, leaving body 30 + face.
    #[test]
    fn empty_equipment_stages_the_pinned_default_naked_kit() {
        let body = sprite55_blob(1, 0, 2, 1, &[0, 0, 0, 0x7C]);
        let male_face = sprite55_blob(1, 0, 1, 1, &[0xE0, 0x03]);
        let female_face = sprite55_blob(1, 0, 1, 1, &[0x1F, 0x00]);
        let archive = opa_blob(&[
            ("default-body.ojs", &body),
            ("male-face.ojs", &male_face),
            ("female-face.ojs", &female_face),
        ]);
        let table = o2jam_file::AvatarItemTable {
            rows: vec![
                typed_item_row(
                    30,
                    0x0100_0000,
                    &[
                        "icon.oji",
                        "icon.oji",
                        "default-body.oji",
                        "default-body.oji",
                    ],
                ),
                typed_item_row(35, 0x0080_0105, &["icon.oji", "icon.oji", "male-face.oji"]),
                typed_item_row(
                    36,
                    0x0080_0105,
                    &["icon.oji", "icon.oji", "", "female-face.oji"],
                ),
            ],
        };

        let male = load_worn_figure(&archive, &table, &[0; 17], true);
        assert_eq!(male.len(), 2, "default body and male face are staged");
        assert_eq!(male.layer(0).unwrap().image.words, vec![0, 0x7C00]);
        assert_eq!(male.layer(1).unwrap().image.words, vec![0x03E0]);

        let female = load_worn_figure(&archive, &table, &[0; 17], false);
        assert_eq!(female.len(), 2, "default body and female face are staged");
        assert_eq!(female.layer(1).unwrap().image.words, vec![0x001F]);

        // The live tester's 2001 wire carries the default face and no
        // body cell (#336 EV-336-B, `Equip12 = 35`, slot 11). The exe
        // paints the pinned body under that face.
        let mut face_only = [0; 17];
        face_only[11] = 35;
        let face_only = load_worn_figure(&archive, &table, &face_only, true);
        assert_eq!(face_only.len(), 2, "face-only wire gains the default body");
        assert_eq!(face_only.layer(0).unwrap().image.words, vec![0, 0x7C00]);
        assert_eq!(face_only.layer(1).unwrap().image.words, vec![0x03E0]);
    }

    /// Ticket #375: user 1's face-only wire kit must paint the exe's
    /// bare arms and hands. Item 30 has no arm pixels in any of its 12
    /// frames; item 31 (`왼팔`) idle slot 2 holds both arms in one
    /// image. The #243 fallback must stage that companion row as well
    /// as the body and the face.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> stage_online_identity
    ///   -> connect::stack_worn_figure -> o2jam_shell::load_worn_figure
    ///   -> compose_worn_rows -> pick_wear_sprites -> AvatarFigure::paint.
    /// Archives absent -> N/A (synthetic archive and table).
    /// CONFIRMED: base kit id 31 is written into item-type slot 1 by
    /// `FUN_00540e40` (`ev_e745df128098894bb6140c0ad4b996072c4bcd11504dbe992db27d63a1ecffa6`)
    /// even for a face-only wire kit, so the arm body resolves between
    /// body 30 and face 35.
    #[test]
    fn face_only_wire_kit_stages_the_default_bare_arms() {
        let body = sprite55_blob(1, 0, 1, 1, &[0, 0x7C]);
        let arms = sprite55_blob(1, 0, 2, 1, &[0, 0, 0xE0, 0x03]);
        let face = sprite55_blob(1, 0, 1, 1, &[0x1F, 0]);
        let archive = opa_blob(&[
            ("default-body.ojs", &body),
            ("default-arms.ojs", &arms),
            ("male-face.ojs", &face),
        ]);
        let table = o2jam_file::AvatarItemTable {
            rows: vec![
                typed_item_row(
                    30,
                    0x0100_0000,
                    &[
                        "icon.oji",
                        "icon.oji",
                        "default-body.oji",
                        "default-body.oji",
                    ],
                ),
                typed_item_row(
                    31,
                    0x0100_0001,
                    &["icon.oji", "icon.oji", "default-arms.oji"],
                ),
                typed_item_row(35, 0x0080_0105, &["icon.oji", "icon.oji", "male-face.oji"]),
            ],
        };
        let mut wire = [0; 17];
        wire[11] = 35;

        let figure = load_worn_figure(&archive, &table, &wire, true);

        assert_eq!(
            figure.part_lens(),
            &[1, 1, 1],
            "the default kit stages body, bare arms, and face"
        );
        assert_eq!(
            figure.layer(1).map(|layer| layer.image.words.clone()),
            Some(vec![0, 0x03E0]),
            "the face-only kit paints the item 31 arm body"
        );
    }

    /// Ticket #375: live 7.55 sprite check for the same user-1 wire
    /// (`Equip12 = 35`, all other equip cells zero). The exe's arm/hand
    /// pixels match `01MI13LA0000001.ojs` at anchor `(128, 121)`,
    /// 43x43, one image (p375 exe-crop pixel diff, mean per-channel
    /// error 0.9 over 298 arm pixels).
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> stage_online_identity
    ///   -> connect::stack_worn_figure -> o2jam_shell::load_worn_figure
    ///   -> compose_worn_rows -> pick_wear_sprites.
    /// Archives absent -> skipped (CI has no game data).
    /// CONFIRMED: base kit item 31 from `FUN_00540e40`
    /// (`ev_e745df128098894bb6140c0ad4b996072c4bcd11504dbe992db27d63a1ecffa6`)
    /// resolves the installed `avatar.opa` arm sprite
    /// `01MI13LA0000001.ojs` at `(128,121)` 43x43 between body 30 and
    /// face 35.
    #[test]
    fn live_face_only_kit_stages_the_pinned_arm_sprite() {
        let archive_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Image/avatar.opa");
        let Ok(archive) = std::fs::read(&archive_path) else {
            println!("SKIP live_face_only_kit_stages_the_pinned_arm_sprite: install-root absent");
            return;
        };
        let entries = o2jam_file::parse_opi(&archive).unwrap();
        let entry = entries
            .iter()
            .find(|entry| entry.name == "Itemdata_Korea.dat")
            .expect("avatar.opa carries the item table");
        let table_bytes = &archive[entry.data_offset..entry.data_offset + entry.size as usize];
        let table = o2jam_file::parse_avatar_item_table(table_bytes).unwrap();
        let mut wire = [0; 17];
        wire[11] = 35;

        let figure = load_worn_figure(&archive, &table, &wire, true);

        assert_eq!(
            figure.part_lens(),
            &[12, 1, 12],
            "body 30, one-image arms 31, face 35"
        );
        let arm_layer = figure.layer(12).expect("bare arm body run");
        assert_eq!(
            (
                arm_layer.dx,
                arm_layer.dy,
                arm_layer.image.w,
                arm_layer.image.h
            ),
            (128, 121, 43, 43),
            "bare arm sprite at its pinned anchor"
        );
        assert!(
            arm_layer
                .image
                .words
                .iter()
                .any(|&word| word != arm_layer.colorkey),
            "the bare arm sprite carries visible pixels"
        );
    }

    /// FIXED CODE: exe `FUN_00540e40` (VA `0x540e40`, file `0x140e40`, ev
    /// `ev_e745df128098894bb6140c0ad4b996072c4bcd11504dbe992db27d63a1ecffa6`)
    /// reads the 17 wire equipment words into item-type slots, then
    /// overwrites types 0..4 with the base kit 30/31/33/32/34 (or
    /// 0x2f9/0x2fa/0x2fc/0x2fb/34 when the face is 0x2fd/0x2fe) and
    /// replaces only an absent or non-type-5 face with 35 (gender 1)
    /// or 36 (gender 0). A worn body-category row is therefore replaced
    /// by the base kit, and a valid worn face is kept without a default
    /// face layer.
    ///
    /// Live caller chain:
    ///   main.rs::run_play -> setup_online -> stage_online_identity
    ///   -> connect::stack_worn_figure -> o2jam_shell::load_worn_figure
    ///   -> compose_worn_rows.
    /// Archives absent -> N/A (synthetic archive and table).
    #[test]
    fn base_kit_overwrites_body_slots_and_keeps_valid_face() {
        let hair = sprite55_blob(1, 0, 1, 1, &[0, 0x7C]);
        let worn_body = sprite55_blob(1, 0, 1, 1, &[0x1F, 0x00]);
        let default_body = sprite55_blob(1, 0, 1, 1, &[0xE0, 0x03]);
        let default_arm = sprite55_blob(1, 0, 1, 1, &[0x00, 0x7C]);
        let default_face = sprite55_blob(1, 0, 1, 1, &[0x1F, 0x00]);
        let worn_face = sprite55_blob(1, 0, 1, 1, &[0x7E, 0x00]);
        let special_body = sprite55_blob(1, 0, 1, 1, &[0x55, 0x55]);
        let archive = opa_blob(&[
            ("hair.ojs", &hair),
            ("worn-body.ojs", &worn_body),
            ("default-body.ojs", &default_body),
            ("default-arm.ojs", &default_arm),
            ("default-face.ojs", &default_face),
            ("worn-face.ojs", &worn_face),
            ("special-body.ojs", &special_body),
        ]);
        let table = o2jam_file::AvatarItemTable {
            rows: vec![
                typed_item_row(5, 6, &["icon.oji", "icon.oji", "hair.oji"]),
                typed_item_row(
                    99,
                    BODY_ITEM_TYPE,
                    &["icon.oji", "icon.oji", "worn-body.oji"],
                ),
                typed_item_row(
                    30,
                    BODY_ITEM_TYPE,
                    &["icon.oji", "icon.oji", "default-body.oji"],
                ),
                typed_item_row(
                    31,
                    0x0100_0001,
                    &["icon.oji", "icon.oji", "default-arm.oji"],
                ),
                typed_item_row(
                    35,
                    0x0080_0105,
                    &["icon.oji", "icon.oji", "default-face.oji"],
                ),
                typed_item_row(37, 0x0080_0105, &["icon.oji", "icon.oji", "worn-face.ojs"]),
                typed_item_row(
                    0x2f9,
                    BODY_ITEM_TYPE,
                    &["icon.oji", "icon.oji", "special-body.ojs"],
                ),
                typed_item_row(
                    0x2fd,
                    0x0080_0105,
                    &["icon.oji", "icon.oji", "worn-face.ojs"],
                ),
            ],
        };

        // Body-category item 99 is overwritten by base item 30, while the
        // non-base hair row 5 stays. Default male face 35 fills the empty
        // type-5 slot.
        let replaced = load_worn_figure(&archive, &table, &[5, 99], true);
        let words: Vec<_> = (0..replaced.len())
            .map(|i| replaced.layer(i).unwrap().image.words[0])
            .collect();
        assert_eq!(
            replaced.len(),
            4,
            "base body, base arm, default face, and hair"
        );
        assert_eq!(words[0], 0x03E0, "base body 30 replaces worn body 99");
        assert_eq!(words[1], 0x7C00, "base arm 31 is staged");
        assert_eq!(words[2], 0x1F, "default male face 35 fills the slot");
        assert_eq!(words[3], 0x7C00, "non-base hair row 5 is kept");

        // A valid type-5 face is kept and suppresses the default face.
        let kept_face = load_worn_figure(&archive, &table, &[37, 5], true);
        let face_words: Vec<_> = (0..kept_face.len())
            .map(|i| kept_face.layer(i).unwrap().image.words[0])
            .collect();
        assert!(face_words.contains(&0x7E), "worn face 37 is kept");
        assert!(
            !face_words.contains(&0x1F),
            "valid worn face suppresses default face 35"
        );

        // Special face 0x2fd switches base types 0..3 to 0x2f9..0x2fc.
        let special = load_worn_figure(&archive, &table, &[0x2fd, 5], true);
        let special_words: Vec<_> = (0..special.len())
            .map(|i| special.layer(i).unwrap().image.words[0])
            .collect();
        assert_eq!(
            special_words[0], 0x5555,
            "special face 0x2fd selects base item 0x2f9"
        );
        assert!(
            !special_words.contains(&0x03E0),
            "special base kit replaces default body 30"
        );
    }

    /// CONFIRMED: unknown ids, missing entries and invalid bodies are skipped. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure worn-figure resolver.
    #[test]
    fn worn_figure_skips_unresolvable_pieces() {
        let archive = opa_blob(&[("real.ojs", &sprite55_blob(1, 0, 1, 1, &[0x00, 0x00]))]);
        let table = o2jam_file::AvatarItemTable {
            rows: vec![
                item_row(5, &["x.oji", "x.oji", "missing.oji", "real.oji"]),
                item_row(6, &["x.oji", "x.oji", "junk.oji"]),
            ],
        };
        // Unknown id 999 skipped; missing entry skipped; junk.oji has
        // no archive body so id 6 contributes nothing either.
        let junk_archive = opa_blob(&[("junk.ojs", b"not a sprite")]);
        assert!(load_worn_figure(&archive, &table, &[999], true).is_empty());
        assert!(load_worn_figure(&junk_archive, &table, &[6], true).is_empty());
    }

    /// CONFIRMED: my-room figure reads character equipment through load_worn_figure; unresolvable default ids skip. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure figure composition.
    #[test]
    fn my_room_figure_reads_fetched_character_equipment() {
        let red = sprite55_blob(1, 0x0000, 2, 1, &[0x00, 0x00, 0x00, 0x7C]);
        let archive = opa_blob(&[("01F01001.ojs", &red)]);
        let table = o2jam_file::AvatarItemTable {
            rows: vec![item_row(
                5,
                &["icon.oji", "icon.oji", "01F01001.oji", "01F01001.oji"],
            )],
        };
        let mut equipment = [0i32; 17];
        equipment[0] = 5;
        let character = CharacterInfo {
            equipment,
            ..CharacterInfo::default()
        };
        assert_eq!(
            load_my_room_figure(&archive, &table, &character, true).len(),
            1
        );
        let bare = CharacterInfo::default();
        assert!(load_my_room_figure(&archive, &table, &bare, true).is_empty());
    }

    /// CONFIRMED: archive sprite loads by name and rejects missing/garbage bodies. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure OPI/sprite loader.
    #[test]
    fn archive_sprite_loads_by_name() {
        let red = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        let archive = opa_blob(&[("Logo.ojs", &red)]);
        let figure = load_archive_sprite(&archive, "Logo.ojs").unwrap();
        assert_eq!(figure.len(), 1);
        assert!(load_archive_sprite(&archive, "Missing.ojs").is_none());
        assert!(load_archive_sprite(b"garbage", "Logo.ojs").is_none());
    }

    /// CONFIRMED: ojn_cover_figure rejects garbage, empty and OJM bytes. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure OJN cover parser.
    #[test]
    fn ojn_cover_rejects_non_chart_bytes() {
        assert!(ojn_cover_figure(b"garbage").is_none());
        assert!(ojn_cover_figure(&[]).is_none());
        assert!(ojn_cover_figure(b"OJM\0payload").is_none());
    }

    /// CONFIRMED: installed o2ma757.ojn cover decodes as one 800x600 layer at origin. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: install-data parser proof.
    #[test]
    fn ojn_cover_stage_names_the_song_illustration() {
        // Install-guarded: the 7.55 `Music` folder carries the song
        // whose cover the loading capture shows (song 757). Skips
        // when `install-root` is absent.
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Music/o2ma757.ojn");
        let Ok(bytes) = std::fs::read(&path) else {
            println!("SKIP ojn_cover_stage_names_the_song_illustration: install-root absent");
            return;
        };
        let figure =
            ojn_cover_figure(&bytes).unwrap_or_else(|| panic!("{}: cover decodes", path.display()));
        assert_eq!(figure.len(), 1);
        let layer = figure.layer(0).unwrap();
        assert_eq!((layer.image.w, layer.image.h), (800, 600));
        assert_eq!((layer.dx, layer.dy), (0, 0));
    }

    /// Strided sprite-55 atlas body: one 20-byte record per entry,
    /// record `i` chained at data offset `i * w * h * 2`, and a blob of
    /// `records * stride` consecutive `w * h` RGB555 frames (the
    /// `Note_Combo4/5/6.ojt` layout; `parse_sprite55_strided` accepts
    /// only the stride that accounts exactly).
    fn strided55_body(
        records: &[(i16, i16, u16, u16)],
        stride: usize,
        frame_words: &[u16],
    ) -> Vec<u8> {
        assert_eq!(records.len() * stride, frame_words.len());
        let frame_bytes = frame_words.len() * 2 / (records.len() * stride);
        let mut blob = Vec::new();
        blob.extend_from_slice(&1u16.to_le_bytes());
        blob.extend_from_slice(&o2jam_file::SPRITE55_MAGIC.to_le_bytes());
        blob.extend_from_slice(&(records.len() as u16).to_le_bytes());
        blob.extend_from_slice(&0x0000u16.to_le_bytes());
        for (index, (x, y, w, h)) in records.iter().enumerate() {
            blob.extend_from_slice(&x.to_le_bytes());
            blob.extend_from_slice(&y.to_le_bytes());
            blob.extend_from_slice(&w.to_le_bytes());
            blob.extend_from_slice(&h.to_le_bytes());
            blob.extend_from_slice(&((index * frame_bytes) as u32).to_le_bytes());
            blob.extend_from_slice(&(frame_bytes as u32).to_le_bytes());
            blob.extend_from_slice(&0u32.to_le_bytes());
        }
        for word in frame_words {
            blob.extend_from_slice(&word.to_le_bytes());
        }
        blob
    }

    /// Codec gap ①: the stage-resolved combo glow body
    /// (`_Note_Combo.ojt` + room stage 4 → the strided
    /// `Note_Combo4.ojt` atlas) routes through the archive loader
    /// instead of dropping (the plain layout accounting rejects it).
    /// CONFIRMED: _Note_Combo.ojt routes to stage-strided Note_Combo4.ojt atlas with 8 frames. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure archive routing codec.
    #[test]
    fn combo_runtime_ref_routes_the_stage_atlas() {
        let frames: Vec<u16> = (0..8u16).map(|frame| 0x7C00 + frame).collect();
        let body = strided55_body(&[(0, 0, 1, 1); 2], 4, &frames);
        let archive = opa_blob(&[("Note_Combo4.ojt", &body)]);
        let figure = load_archive_sprite_for_stage(&archive, "_Note_Combo.ojt", Some(4)).unwrap();
        assert_eq!(figure.len(), 8);
    }

    /// Every strided layer carries the parser's own frame pixels
    /// (`frame_data`, record-major), its record anchor, and the atlas
    /// colour key — no invented pixels.
    /// CONFIRMED: strided sprite decodes record-major frames at each record anchor/key. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure strided codec.
    #[test]
    fn strided_figure_decodes_parser_frames_at_record_anchors() {
        let frames: Vec<u16> = (0..8u16).map(|frame| 0x7C00 + frame).collect();
        let body = strided55_body(&[(0, 0, 1, 1), (3, 4, 1, 1)], 4, &frames);
        let atlas = strided_sprite55(&body).unwrap();
        assert_eq!(atlas.frames_per_image, 4);
        let figure = AvatarFigure::from_sprite55_strided(&atlas);
        assert_eq!(figure.len(), 8);
        for index in 0..8 {
            let (record, frame) = (index / 4, index % 4);
            let layer = figure.layer(index).unwrap();
            assert_eq!(layer.image.words, vec![0x7C00 + index as u16]);
            assert_eq!(layer.image.w, 1);
            assert_eq!(layer.image.h, 1);
            let (dx, dy) = if record == 0 { (0, 0) } else { (3, 4) };
            assert_eq!((layer.dx, layer.dy), (dx, dy));
            assert_eq!(layer.colorkey, 0x0000);
            assert_eq!(atlas.frame_data(&atlas.images[record], frame).len(), 2);
        }
    }

    /// The stride search accepts only the accounting-exact stride, so
    /// plain bodies and unknown bodies never route as strided.
    /// CONFIRMED: only accounting-exact stride routes; plain/truncated/unknown do not. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure strided codec guard.
    #[test]
    fn strided_search_accounts_exactly_or_not_at_all() {
        let plain = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        assert!(strided_sprite55(&plain).is_none());
        assert!(strided_sprite55(b"not a sprite").is_none());
        let frames: Vec<u16> = (0..8u16).map(|frame| 0x03E0 + frame).collect();
        let body = strided55_body(&[(0, 0, 1, 1); 2], 4, &frames);
        assert_eq!(strided_sprite55(&body).unwrap().frames_per_image, 4);
        // One byte short of the strided accounting: both layouts miss.
        let truncated: &[u8] = &body[..body.len() - 2];
        assert!(strided_sprite55(truncated).is_none());
        let archive = opa_blob(&[("Truncated.ojt", truncated)]);
        assert!(load_archive_sprite(&archive, "Truncated.ojt").is_none());
    }

    /// Prefixed sprite-55 body (the `.oji` row-group layout):
    /// header + one record per image, each image storing row groups
    /// `[u16 width][u16 x][u16 y]` + pixels plus a zero terminator
    /// word (the `SelectAlbum_Bar.oji` shape).
    fn prefixed_row_group(width: u16, x: u16, y: u16, words: &[u16]) -> Vec<u8> {
        assert_eq!(words.len(), width as usize);
        let mut group = Vec::new();
        group.extend_from_slice(&width.to_le_bytes());
        group.extend_from_slice(&x.to_le_bytes());
        group.extend_from_slice(&y.to_le_bytes());
        for word in words {
            group.extend_from_slice(&word.to_le_bytes());
        }
        group
    }

    fn prefixed_frame(row0: &[u16], row1: &[u16]) -> Vec<u8> {
        let mut data = prefixed_row_group(4, 0, 0, row0);
        data.extend_from_slice(&prefixed_row_group(2, 1, 1, row1));
        data.extend_from_slice(&0u16.to_le_bytes());
        data
    }

    fn prefixed55_body(images: &[(u16, u16, u16, u16, Vec<u8>)]) -> Vec<u8> {
        let mut blob = Vec::new();
        blob.extend_from_slice(&1u16.to_le_bytes());
        blob.extend_from_slice(&o2jam_file::SPRITE55_MAGIC.to_le_bytes());
        blob.extend_from_slice(&(images.len() as u16).to_le_bytes());
        blob.extend_from_slice(&0x0000u16.to_le_bytes());
        let mut run = 0u32;
        for (x, y, w, h, data) in images {
            blob.extend_from_slice(&x.to_le_bytes());
            blob.extend_from_slice(&y.to_le_bytes());
            blob.extend_from_slice(&w.to_le_bytes());
            blob.extend_from_slice(&h.to_le_bytes());
            blob.extend_from_slice(&run.to_le_bytes());
            blob.extend_from_slice(&(data.len() as u32).to_le_bytes());
            blob.extend_from_slice(&0u32.to_le_bytes());
            run += data.len() as u32;
        }
        for (_, _, _, _, data) in images {
            blob.extend_from_slice(data);
        }
        blob
    }

    /// Codec gap ③: a prefixed `.oji` body routes through the archive
    /// loader into composed layers — the plain layout decodes none of
    /// its frames, and before the gap it dropped the body whole.
    /// Each layer pastes the row spans onto its `w×h` canvas; the
    /// trimmed-row gaps stay colour-key (never invented pixels).
    /// CONFIRMED: prefixed .oji body composes one layer per frame with row spans and key-zero gaps. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure prefixed-oji codec.
    #[test]
    fn prefixed_oji_body_routes_to_composed_layers() {
        let body = prefixed55_body(&[
            (
                0,
                0,
                4,
                2,
                prefixed_frame(&[0x7C00, 0x7C01, 0x7C02, 0x7C03], &[0x7C04, 0x7C05]),
            ),
            (
                1,
                0,
                4,
                2,
                prefixed_frame(&[0x03E0, 0x03E1, 0x03E2, 0x03E3], &[0x03E4, 0x03E5]),
            ),
        ]);
        let archive = opa_blob(&[("SelectAlbum_Bar.oji", &body)]);
        let figure = load_archive_sprite(&archive, "SelectAlbum_Bar.oji").unwrap();
        assert_eq!(figure.len(), 2, "one composed layer per stored frame");
        let layer = figure.layer(0).unwrap();
        assert_eq!((layer.dx, layer.dy), (0, 0));
        assert_eq!(layer.colorkey, 0x0000);
        assert_eq!(
            layer.image.words,
            vec![0x7C00, 0x7C01, 0x7C02, 0x7C03, 0x0000, 0x7C04, 0x7C05, 0x0000]
        );
        let layer = figure.layer(1).unwrap();
        assert_eq!((layer.dx, layer.dy), (1, 0));
        assert_eq!(layer.image.words[0], 0x03E0);
    }

    /// Codec gap ⑤: a `.oja` effect animation routes through the
    /// archive loader into one layer per stored frame — each layer
    /// pastes its row-group pixel plane onto the colour-key-cleared
    /// canvas at the record anchor (stored word 0 is the transparent
    /// colour; `.oja` headers carry no colour key).
    /// CONFIRMED: .oja animation routes to one layer per stored frame with pasted row groups. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure OJA codec.
    #[test]
    fn oja_animation_routes_to_frame_layers() {
        // Frame 0: full 4x1 row of two words at anchor (0, 0); its
        // plane is one row group plus the zero terminator (16 B),
        // alpha one byte per covered pixel. Frame 1: a trimmed row at
        // anchor (2, 1). Frame 1's record `a` chains a0 + b0 + c0.
        let mut plane0 = 4u16.to_le_bytes().to_vec();
        plane0.extend_from_slice(&0u16.to_le_bytes());
        plane0.extend_from_slice(&0u16.to_le_bytes());
        plane0.extend_from_slice(&0x7C00u16.to_le_bytes());
        plane0.extend_from_slice(&0x03E0u16.to_le_bytes());
        plane0.extend_from_slice(&0x7C02u16.to_le_bytes());
        plane0.extend_from_slice(&0x7C03u16.to_le_bytes());
        plane0.extend_from_slice(&0u16.to_le_bytes());
        let mut plane1 = 2u16.to_le_bytes().to_vec();
        plane1.extend_from_slice(&1u16.to_le_bytes());
        plane1.extend_from_slice(&1u16.to_le_bytes());
        plane1.extend_from_slice(&0x001Fu16.to_le_bytes());
        plane1.extend_from_slice(&0x7C01u16.to_le_bytes());
        plane1.extend_from_slice(&0u16.to_le_bytes());
        let mut body = Vec::new();
        body.extend_from_slice(&1u16.to_le_bytes());
        body.extend_from_slice(&0x555Au16.to_le_bytes());
        body.extend_from_slice(&2u16.to_le_bytes());
        body.extend_from_slice(&0u16.to_le_bytes());
        for (frame, (a, b, c)) in [
            ((0i16, 0i16, 4u16, 3u16), (0u32, 16u32, 4u32)),
            ((2, 1, 4, 3), (20, 12, 2)),
        ] {
            body.extend_from_slice(&frame.0.to_le_bytes());
            body.extend_from_slice(&frame.1.to_le_bytes());
            body.extend_from_slice(&frame.2.to_le_bytes());
            body.extend_from_slice(&frame.3.to_le_bytes());
            body.extend_from_slice(&a.to_le_bytes());
            body.extend_from_slice(&b.to_le_bytes());
            body.extend_from_slice(&c.to_le_bytes());
        }
        body.extend_from_slice(&plane0);
        body.extend_from_slice(&[0x40, 0x80, 0xFF, 0x40]);
        body.extend_from_slice(&plane1);
        body.extend_from_slice(&[0xFF, 0xFF]);
        let archive = opa_blob(&[("Note_Click.oja", &body)]);
        let figure = load_archive_sprite(&archive, "Note_Click.oja").unwrap();
        assert_eq!(figure.len(), 2, "one layer per stored frame");
        let layer = figure.layer(0).unwrap();
        assert_eq!((layer.dx, layer.dy), (0, 0));
        assert_eq!(layer.colorkey, 0x0000);
        assert_eq!(
            layer.image.words,
            vec![
                0x7C00, 0x03E0, 0x7C02, 0x7C03, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000, 0x0000,
                0x0000, 0x0000
            ]
        );
        let layer = figure.layer(1).unwrap();
        assert_eq!((layer.dx, layer.dy), (2, 1));
        assert_eq!(layer.image.words[5], 0x001F);
        assert_eq!(layer.image.words[6], 0x7C01);
    }

    /// All three 7.55 `.oja` bodies load and render (skips without
    /// `install-root`): the tap and long-note click rings decode six
    /// shrinking centred frames each, the jam flash all sixteen
    /// stored frames — ten tabulated 300x300 flash frames plus the
    /// six recordless trailing frames at the inherited `(0, 0)`
    /// anchor. Their alpha/mask planes ride the parser for a future
    /// blended paint; the figures paste the pixel planes opaque.
    /// CONFIRMED: three Playing1.opi .oja bodies decode 6/6/16 frames; jam tail is 300x300 at 0,0. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: install-data codec proof.
    #[test]
    fn oja_bodies_render_from_the_archive() {
        let Some(archive) = install_archive("Playing1.opi") else {
            println!("SKIP oja_bodies_render_from_the_archive: install-root absent");
            return;
        };
        for (name, frames) in [
            ("Note_Click.oja", 6),
            ("LongNote_Effect.oja", 6),
            ("Playing_Effect_Jam.oja", 16),
        ] {
            let figure = load_archive_sprite(&archive, name)
                .unwrap_or_else(|| panic!("{name} must route to a figure"));
            assert_eq!(figure.len(), frames, "{name} stored frames");
            let layer = figure.layer(0).unwrap();
            assert!(layer.image.w > 0 && layer.image.h > 0, "{name} frame size");
        }
        let jam = load_archive_sprite(&archive, "Playing_Effect_Jam.oja").unwrap();
        let tail = jam.layer(15).expect("recordless trailing frame");
        assert_eq!((tail.dx, tail.dy), (0, 0), "inherited body anchor");
        assert_eq!((tail.image.w, tail.image.h), (300, 300));
    }

    /// All ten 7.55 prefixed `.oji` bodies load and render (skips
    /// without `install-root`): one composed layer per stored frame —
    /// `SelectAlbum_Bar` 15, `SelectMusic_Bar` 10, the notice boards
    /// and loading rank view one each, the four `BG_Ani` background
    /// frames and the shadow, plus the three repeated-y bodies
    /// (gap ④). The full-row bodies ride the positive deltas
    /// codec-coverage pinned (+92..+902); `BG_Ani`/`Avatar_Shadow`
    /// walk the same row groups with narrower spans (transparent
    /// margins skipped, negative deltas); the repeated-y trio stores
    /// frame outlines only, sharing rows by repeating the `y` word.
    /// CONFIRMED: ten 7.55 prefixed .oji bodies decode with their stored frame counts. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: install-data codec proof.
    #[test]
    fn oji_prefixed_bodies_render_from_the_archives() {
        let Some(interface) = install_archive("Interface1.opi") else {
            println!("SKIP oji_prefixed_bodies_render_from_the_archives: install-root absent");
            return;
        };
        let Some(playing) = install_archive("Playing1.opi") else {
            println!("SKIP oji_prefixed_bodies_render_from_the_archives: install-root absent");
            return;
        };
        for (archive, name, frames) in [
            (&interface, "SelectAlbum_Bar.oji", 15),
            (&interface, "SelectMusic_Bar.oji", 10),
            (&interface, "Lanking_NoticeBoard.oji", 1),
            (&playing, "Lanking_NoticeBoard_Playing.oji", 1),
            (&playing, "Playing_Loding_Lankview.oji", 1),
            (&playing, "BG_Ani.oji", 4),
            (&playing, "Avatar_Shadow.oji", 1),
            (&playing, "Playing_ChatWindow.oji", 1),
            (&interface, "Myroom_MybagSelect.oji", 1),
            (&interface, "Shop_MybagSelect.oji", 1),
        ] {
            let figure = load_archive_sprite(archive, name)
                .unwrap_or_else(|| panic!("{name} must route to a figure"));
            assert_eq!(figure.len(), frames, "{name} stored frames");
        }
    }

    /// The three repeated-y `.oji` bodies (codec gap ④) load and
    /// render (skips without `install-root`): their stored bytes
    /// repeat the row-group `y` word to keep outline rows shared, and
    /// the strict in-order walk accepts exactly that — rows stay
    /// ordered, every row carried at least once, the walk ends on row
    /// `h − 1`.
    /// CONFIRMED: three repeated-y .oji bodies decode as one-frame figures. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: install-data codec proof.
    #[test]
    fn oji_repeated_y_bodies_render_from_the_archives() {
        let Some(interface) = install_archive("Interface1.opi") else {
            println!("SKIP oji_repeated_y_bodies_render_from_the_archives: install-root absent");
            return;
        };
        let Some(playing) = install_archive("Playing1.opi") else {
            println!("SKIP oji_repeated_y_bodies_render_from_the_archives: install-root absent");
            return;
        };
        for (archive, name, frames) in [
            (&playing, "Playing_ChatWindow.oji", 1),
            (&interface, "Myroom_MybagSelect.oji", 1),
            (&interface, "Shop_MybagSelect.oji", 1),
        ] {
            let figure = load_archive_sprite(archive, name)
                .unwrap_or_else(|| panic!("{name} must route to a figure"));
            assert_eq!(figure.len(), frames, "{name} stored frames");
        }
    }

    /// CONFIRMED: avatar_item_by_id returns the first matching row and None for unknown. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure table lookup.
    #[test]
    fn avatar_item_by_id_finds_rows_in_file_order() {
        let table = o2jam_file::AvatarItemTable {
            rows: vec![
                item_row(5, &["icon.oji", "icon.oji"]),
                item_row(6, &["icon.oji", "icon.oji"]),
            ],
        };
        assert_eq!(avatar_item_by_id(&table, 6).unwrap().item_id, 6);
        assert!(avatar_item_by_id(&table, 999).is_none());
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn empty_figure_paints_nothing() {
        let figure = AvatarFigure::default();
        let mut buf = vec![0x123456u32; 4];
        figure.paint(
            &mut Frame {
                buf: &mut buf,
                w: 2,
                h: 2,
            },
            0,
            0,
        );
        assert_eq!(buf, vec![0x123456u32; 4]);
    }

    /// One red 1x1 layer carrying a nonzero record anchor (the 7.55
    /// corpus stores absolute placement anchors).
    fn anchored_red_figure(dx: i32, dy: i32) -> AvatarFigure {
        let mut figure = AvatarFigure::default();
        figure.push_layer(FigureLayer {
            image: Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap(),
            dx,
            dy,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        });
        figure
    }

    fn timebar_like_placement(rect: Rect) -> ScenePlacement {
        ScenePlacement {
            role: PlacementRole::Single,
            id: "IDC_IMAGE_SPLAY_TIMEBAR".to_owned(),
            code: 0x1310_0003,
            sprite: Some("Normal_TimeBar.ojs".to_owned()),
            rect,
        }
    }

    /// One red pixel at a native anchor plus a bound placement whose
    /// rect DISAGREES with the anchor (`BpPoint_Left_bar.ojs`: anchor
    /// `(2,266)` vs `State_Playing.bnd` rect[3] `(200,3)`), so the
    /// draw chain is observable: art lands on the record anchor alone
    /// (verified draw path: the blit adds the per-frame anchor to the
    /// view position; `.bnd` rects are input bounds, never read at
    /// draw), and the reference photo pins it — the BP gauge shows at
    /// the far-left edge (2,266), not mid-screen (200,3).
    /// CONFIRMED: anchored body paints at its record anchor, never at the bound rect. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: anchor add 0x41df80; placement view model.
    #[test]
    fn bound_art_paints_at_its_record_anchor_not_its_rect() {
        let figure = anchored_red_figure(2, 266);
        let figures = HashMap::from([("BpPoint_Left_bar.ojs".to_owned(), figure)]);
        let placement = ScenePlacement {
            role: PlacementRole::Single,
            id: "IDC_IMAGE_SPLAY_BUFFER1".to_owned(),
            code: 0x1310_0004,
            sprite: Some("BpPoint_Left_bar.ojs".to_owned()),
            rect: Rect {
                x: 200,
                y: 3,
                w: 28,
                h: 28,
            },
        };
        let mut buf = vec![0u32; 800 * 600];
        paint_placed_figure(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &placement,
            &figures,
            false,
        );
        let ink = o2jam_render::pack_xrgb(255, 0, 0);
        assert_eq!(buf[266 * 800 + 2], ink, "art lands on the record anchor");
        assert_ne!(buf[3 * 800 + 200], ink, "the rect never positions art");
    }

    /// CONFIRMED: when anchor equals rect origin the art lands on the shared pixel. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: anchor add 0x41df80; placement view model.
    #[test]
    fn duplicated_anchor_and_rect_agree_on_one_pixel() {
        // Verified duplication on 7.55: bound bodies carry absolute
        // record anchors equal to their rect origins
        // (`Normal_TimeBar.ojs` (489,556) == `State_Playing.bnd`
        // rect[2], `Playing_Exit.ojs` (751,554) == rect[0],
        // `Wait_TeamA.ojs` (652,65) == `State_Waiting.bnd` rect[3]),
        // so anchor-drawn art sits exactly where the rect bounds it.
        let figure = anchored_red_figure(489, 556);
        let figures = HashMap::from([("Normal_TimeBar.ojs".to_owned(), figure)]);
        let placement = timebar_like_placement(Rect {
            x: 489,
            y: 556,
            w: 254,
            h: 10,
        });
        let mut buf = vec![0u32; 800 * 600];
        paint_placed_figure(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &placement,
            &figures,
            false,
        );
        assert_eq!(buf[556 * 800 + 489], o2jam_render::pack_xrgb(255, 0, 0));
    }

    /// CONFIRMED: all-zero rect leaves the record anchor as the only placement. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: anchor add 0x41df80; placement view model.
    #[test]
    fn unbound_placements_still_paint_at_record_anchors() {
        // The all-zero rect leaves the origin at the frame corner, so
        // the record anchor alone positions the art (verified:
        // `Playing_Menu.ojs` (204,558), `Playing_BG.ojs` (204,0)).
        // Native frames scale anchors 1:1.
        let figure = anchored_red_figure(489, 556);
        let figures = HashMap::from([("Normal_TimeBar.ojs".to_owned(), figure)]);
        let placement = timebar_like_placement(Rect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        });
        let mut buf = vec![0u32; 800 * 600];
        paint_placed_figure(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &placement,
            &figures,
            false,
        );
        assert_eq!(buf[556 * 800 + 489], o2jam_render::pack_xrgb(255, 0, 0));
    }

    /// CONFIRMED: native anchors scale proportionally on a 400x300 frame. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure anchor scaler.
    #[test]
    fn unbound_anchors_scale_with_the_frame() {
        // Native anchors keep exe proportions on scaled frames: the
        // venue anchor (204,0) lands at (102,0) on a 400x300 frame —
        // the same frame-relative spot the exe draws at 800x600.
        let figure = anchored_red_figure(204, 0);
        let figures = HashMap::from([("Normal_TimeBar.ojs".to_owned(), figure)]);
        let placement = timebar_like_placement(Rect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        });
        let mut buf = vec![0u32; 400 * 300];
        paint_placed_figure(
            &mut Frame {
                buf: &mut buf,
                w: 400,
                h: 300,
            },
            &placement,
            &figures,
            false,
        );
        assert_eq!(buf[102], o2jam_render::pack_xrgb(255, 0, 0));
        assert_eq!(buf[0], 0);
        assert_eq!(anchor_in_frame(204, 0, 400, 300), (102, 0));
        assert_eq!(anchor_in_frame(204, 558, 800, 600), (204, 558));
    }

    /// The `Wait_Cover_Avatar.ojs` shape: one 1x1 layer anchored
    /// `(0, 0)`, bound to a seat rect away from the origin. The rect
    /// stages the view position (ui-draw.md's open view-from-rect
    /// role); the anchor adds nothing — the art lands on the rect
    /// origin, never on the frame corner.
    /// OPEN DEVIATION: zero-anchor body stages its view at the bound rect origin. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; next evidence step: static the exe control view origin for zero-anchor bound bodies (#916); seam: ui-draw view-from-rect role OPEN.
    #[test]
    fn zero_anchor_body_paints_at_its_bound_rect_origin() {
        let figure = anchored_red_figure(0, 0);
        let figures = HashMap::from([("Wait_Cover_Avatar.ojs".to_owned(), figure)]);
        let placement = ScenePlacement {
            role: PlacementRole::Single,
            id: "IDC_IMAGE_SWAIT_COVERAVATAR1".to_owned(),
            code: 0x1610_003D,
            sprite: Some("Wait_Cover_Avatar.ojs".to_owned()),
            rect: Rect {
                x: 300,
                y: 200,
                w: 141,
                h: 175,
            },
        };
        let mut buf = vec![0u32; 800 * 600];
        paint_placed_figure(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &placement,
            &figures,
            false,
        );
        assert_eq!(
            buf[200 * 800 + 300],
            o2jam_render::pack_xrgb(255, 0, 0),
            "the bound rect stages the view position"
        );
        assert_ne!(
            buf[0],
            o2jam_render::pack_xrgb(255, 0, 0),
            "a zero anchor leaves the art off the frame corner"
        );
    }

    /// One 1x1 record layer in a test colour at an anchor: the
    /// synthetic image-control frames below.
    fn record_layer(word: u16, dx: i32, dy: i32) -> FigureLayer {
        FigureLayer {
            image: Rgb555Image::decode(&word.to_le_bytes(), 1, 1).unwrap(),
            dx,
            dy,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        }
    }

    /// CONFIRMED: one image-control body paints only its current frame (record 0); explicit selector paints record 1. Evidence: ev_9855f50702aab35125682dec7da720f1259f33ce88e493d78da5f2ba4c23b48e; seam: one-frame rule 0x42f040/0x42fff0/0x41e0f0.
    #[test]
    fn scene_placement_paints_one_frame_of_a_single_body() {
        // Exe painter rule: one CCImageBox body has one current frame
        // (draw tick gate nonzero frame, record index frame - 1). A
        // two-record body at distinct anchors (`Option_Sound_BarEdge`
        // shape) must paint record 0 alone, never both anchors.
        let mut figure = AvatarFigure::default();
        figure.push_layer(record_layer(0x7C00, 2, 0));
        figure.push_layer(record_layer(0x001F, 6, 0));
        let figures = HashMap::from([("Room_Mode.ojs".to_owned(), figure)]);
        let placement = ScenePlacement {
            role: PlacementRole::Single,
            id: "IDC_IMAGE_SROOM_MODE".to_owned(),
            code: 0x1310_0028,
            sprite: Some("Room_Mode.ojs".to_owned()),
            rect: Rect {
                x: 500,
                y: 400,
                w: 44,
                h: 18,
            },
        };
        let mut buf = vec![0u32; 800 * 600];
        paint_scene_figures(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            std::slice::from_ref(&placement),
            &figures,
        );
        assert_eq!(
            buf[2],
            o2jam_render::pack_xrgb(255, 0, 0),
            "record 0 paints at its own anchor"
        );
        assert_ne!(
            buf[6],
            o2jam_render::pack_xrgb(0, 0, 255),
            "record 1 must not stack over record 0"
        );
        // An explicit frame selector paints only the chosen record, at
        // that record's own anchor.
        let mut selected = vec![0u32; 800 * 600];
        paint_scene_figures_selected(
            &mut Frame {
                buf: &mut selected,
                w: 800,
                h: 600,
            },
            &[placement],
            &figures,
            |_| true,
            |_| Some(1),
        );
        assert_eq!(selected[6], o2jam_render::pack_xrgb(0, 0, 255));
        assert_ne!(selected[2], o2jam_render::pack_xrgb(255, 0, 0));
    }

    /// CONFIRMED: stacked bodies each paint one frame at their own anchors. Evidence: ev_9855f50702aab35125682dec7da720f1259f33ce88e493d78da5f2ba4c23b48e; seam: per-body one-frame rule.
    #[test]
    fn scene_placement_keeps_one_frame_per_stacked_body() {
        // Genuinely multi-body kits (worn avatar parts, each built as a
        // separate body through `push_body`) keep painting one frame
        // per body at that body's anchor; the one-frame rule is per
        // image control body, not per scene placement.
        let mut kit = AvatarFigure::default();
        let mut first = AvatarFigure::default();
        first.push_layer(record_layer(0x7C00, 0, 0));
        let mut second = AvatarFigure::default();
        second.push_layer(record_layer(0x001F, 3, 0));
        kit.push_body(first);
        kit.push_body(second);
        let figures = HashMap::from([("Kit.ojs".to_owned(), kit)]);
        let placement = ScenePlacement {
            role: PlacementRole::Single,
            id: "IDC_KIT".to_owned(),
            code: 0x1310_0100,
            sprite: Some("Kit.ojs".to_owned()),
            rect: Rect {
                x: 10,
                y: 0,
                w: 10,
                h: 1,
            },
        };
        let mut buf = vec![0u32; 800];
        paint_scene_figures(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 1,
            },
            &[placement],
            &figures,
        );
        assert_eq!(buf[0], o2jam_render::pack_xrgb(255, 0, 0));
        assert_eq!(
            buf[3],
            o2jam_render::pack_xrgb(0, 0, 255),
            "both stacked bodies paint"
        );
    }

    /// CONFIRMED: SET clone placement positions rect+anchor and paints one record. Evidence: ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485, ev_9855f50702aab35125682dec7da720f1259f33ce88e493d78da5f2ba4c23b48e; seam: parent-relative attach 0x50dcc0 + one-frame rule.
    #[test]
    fn clone_placement_paints_one_frame_at_its_rect_plus_anchor() {
        // A `SET` clone is one instance of a template image control:
        // the shared painter keeps its rect-plus-anchor position and
        // paints one default record, and an explicit frame selector
        // overrides that record alone.
        let mut figure = AvatarFigure::default();
        figure.push_layer(record_layer(0x7C00, 0, 0));
        figure.push_layer(record_layer(0x001F, 3, 0));
        let figures = HashMap::from([("Clone.ojs".to_owned(), figure)]);
        let placement = ScenePlacement {
            role: PlacementRole::Clone,
            id: "IDC_CLONE".to_owned(),
            code: 0x1510_0001,
            sprite: Some("Clone.ojs".to_owned()),
            rect: Rect {
                x: 50,
                y: 10,
                w: 10,
                h: 1,
            },
        };
        let mut buf = vec![0u32; 800 * 600];
        paint_scene_figures(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            std::slice::from_ref(&placement),
            &figures,
        );
        assert_eq!(
            buf[10 * 800 + 50],
            o2jam_render::pack_xrgb(255, 0, 0),
            "clone record 0 lands at its rect origin"
        );
        assert_eq!(
            buf[10 * 800 + 53],
            0,
            "clone record 1 must not stack at its template anchor"
        );
        let mut selected = vec![0u32; 800 * 600];
        paint_scene_figures_selected(
            &mut Frame {
                buf: &mut selected,
                w: 800,
                h: 600,
            },
            std::slice::from_ref(&placement),
            &figures,
            |_| true,
            |_| Some(1),
        );
        assert_eq!(
            selected[10 * 800 + 53],
            o2jam_render::pack_xrgb(0, 0, 255),
            "an explicit frame selector paints the clone's chosen record"
        );
    }

    /// CONFIRMED: any anchor offset self-positions the body and paints only record 0. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724, ev_9855f50702aab35125682dec7da720f1259f33ce88e493d78da5f2ba4c23b48e; seam: anchor add 0x41df80 + one-frame rule.
    #[test]
    fn anchored_record_ignores_bound_rect_and_paints_one_frame() {
        // Any anchor offset makes the body self-positioned: the record
        // draws at its anchor from the frame origin, the bound rect
        // never moves it, and only the current frame (record 0) paints.
        let mut figure = AvatarFigure::default();
        figure.push_layer(record_layer(0x7C00, 2, 0));
        figure.push_layer(record_layer(0x001F, 5, 0));
        let figures = HashMap::from([("Room_Mode.ojs".to_owned(), figure)]);
        let placement = ScenePlacement {
            role: PlacementRole::Single,
            id: "IDC_IMAGE_SROOM_MODE".to_owned(),
            code: 0x1310_0028,
            sprite: Some("Room_Mode.ojs".to_owned()),
            rect: Rect {
                x: 500,
                y: 400,
                w: 44,
                h: 18,
            },
        };
        let mut buf = vec![0u32; 800 * 600];
        paint_placed_figure(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &placement,
            &figures,
            false,
        );
        assert_eq!(buf[2], o2jam_render::pack_xrgb(255, 0, 0));
        assert_ne!(buf[5], o2jam_render::pack_xrgb(0, 0, 255));
        assert_ne!(buf[400 * 800 + 500], o2jam_render::pack_xrgb(255, 0, 0));
    }

    /// OPEN DEVIATION: the per-mode family selection table is not
    /// fully statically traceable. Exe statics pin only parts:
    /// `FUN_004ed650` creates `BpPoint_Left_bar.ojs` at code
    /// `0x1b500004` (file `0xed650`) and `FUN_004e5d90` creates both
    /// `BpPoint_Left_bar.ojs` and `BpPoint_Right_bar.ojs`
    /// (ev_da4f4cc21bc03c7e034696d90764709700c880856d2364163c1ab37ba6230b5e);
    /// the team applier `FUN_004e7850` binds slots 0xd/0xe to the
    /// left/right life and jam gauges (ev_fb117f88015988db940fe699f47ea40ee453df6c21e4ae6c830ce3ffcd6b1f17).
    /// The `Note_BG`/`3Key_Note_BG`/`P2P*KeyNote_BG`/`Life_gauge_back`
    /// names are not exe literals; they are ControlList/archive data
    /// and the solo photo (`docs/playing-reference.md`). Next
    /// evidence step: read `ControlList_Playing.txt` entries and
    /// trace the control-list loader plus the room-mode arms. Seam:
    /// pure predicate over a fixed table.
    #[test]
    fn playing_members_select_by_room_mode() {
        let solo7 = PlayingArtMode {
            key_mode: 2,
            team_play: false,
        };
        // Solo 7-key set, verified against the reference photo: the
        // 7-key note background, the left life gauge, the left BP
        // buffer — never the 3-key/P2P note backgrounds, the right
        // buffer, or the unused gauge back shell.
        assert!(playing_member_selected("Note_BG.ojs", &solo7));
        assert!(playing_member_selected("BpPoint_Left_bar.ojs", &solo7));
        assert!(playing_member_selected("Life_gauge_left_bar.ojs", &solo7));
        assert!(!playing_member_selected("3Key_Note_BG.ojs", &solo7));
        assert!(!playing_member_selected("P2P3KeyNote_BG.ojs", &solo7));
        assert!(!playing_member_selected("P2P7KeyNote_BG.ojs", &solo7));
        assert!(!playing_member_selected("BpPoint_Right_bar.ojs", &solo7));
        assert!(!playing_member_selected("Life_gauge_back.ojs", &solo7));
        // The stage body and every non-family sprite stage regardless.
        assert!(playing_member_selected("_Playing_BG.ojs", &solo7));
        assert!(playing_member_selected("Playing_Menu.ojs", &solo7));
        assert!(playing_member_selected("Normal_TimeBar.ojs", &solo7));
        // Team play flips the family to the P2P members.
        let team7 = PlayingArtMode {
            key_mode: 2,
            team_play: true,
        };
        assert!(playing_member_selected("P2P7KeyNote_BG.ojs", &team7));
        assert!(playing_member_selected("BpPoint_Right_bar.ojs", &team7));
        assert!(playing_member_selected("Life_gauge_back.ojs", &team7));
        assert!(!playing_member_selected("Note_BG.ojs", &team7));
        assert!(!playing_member_selected("BpPoint_Left_bar.ojs", &team7));
        // Solo 3-key rooms take the 3-key note background.
        let solo3 = PlayingArtMode {
            key_mode: 0,
            team_play: false,
        };
        assert!(playing_member_selected("3Key_Note_BG.ojs", &solo3));
        assert!(!playing_member_selected("Note_BG.ojs", &solo3));
    }

    /// OPEN DEVIATION: the frame cut rides the family table, but the
    /// `Some(0)` arm (image 0 selected for `Note_BG.ojs`) is
    /// capture-backed, not statically pinned. Statics pin only the
    /// image-control ctor `FUN_0042ee70` writing current frame
    /// `+0x164 = 0` and `FUN_0042f040` skipping a zero current frame
    /// (ev_5c4d7cfbf69e12e6b78d529d63fd01d215d615b60ab56a7a476f94bf34c3632a);
    /// no exe writer sets BACK2's control (`docs/notebg-cover.md`
    /// sweep, not re-run). Next evidence step: pin the BACK2 frame
    /// word at rest with a stopped-state read, or a matched capture
    /// showing image 0 ink. Other members' single-frame bodies are
    /// archive data. Seam: pure table function.
    #[test]
    fn note_bg_frame_cut_selects_image_zero() {
        assert_eq!(playing_member_frame("Note_BG.ojs"), Some(0));
        assert_eq!(playing_member_frame("3Key_Note_BG.ojs"), None);
        assert_eq!(playing_member_frame("P2P7KeyNote_BG.ojs"), None);
        assert_eq!(playing_member_frame("Playing_BG.ojs"), None);
    }

    /// OPEN DEVIATION: the slot-empty rule is exe-static - the
    /// appliers store the loader return (0 on a miss) straight into
    /// the control slot with no fallback (`FUN_004e7850`/`FUN_004ee600`,
    /// ev_fb117f88015988db940fe699f47ea40ee453df6c21e4ae6c830ce3ffcd6b1f17) -
    /// but which family member is unselected rests on the OPEN
    /// member-selection table (`playing_members_select_by_room_mode`).
    /// Next evidence step: same ControlList/room-mode trace as that
    /// test. Seam: pure archive loader predicate.
    #[test]
    fn room_mode_loads_leave_unselected_slots_empty() {
        let red = sprite55_blob(1, 0xFFFF, 1, 1, &[0x00, 0x7C]);
        let archive = opa_blob(&[
            ("Note_BG.ojs", &red),
            ("P2P7KeyNote_BG.ojs", &red),
            ("Playing_BG.ojs", &red),
        ]);
        let solo7 = PlayingArtMode {
            key_mode: 2,
            team_play: false,
        };
        let names = [
            "_Playing_BG.ojs".to_owned(),
            "Note_BG.ojs".to_owned(),
            "P2P7KeyNote_BG.ojs".to_owned(),
        ];
        let figures = load_scene_figures_for_room(&archive, &names, None, &solo7);
        assert!(figures.contains_key("Note_BG.ojs"));
        assert!(figures.contains_key("_Playing_BG.ojs"));
        assert!(!figures.contains_key("P2P7KeyNote_BG.ojs"));
    }

    /// Two-frame body shaped like the real `Note_BG.ojs` (Playing1.opi
    /// body walk, `docs/notebg-cover.md`): two identical 213x484 raw
    /// RGB555 strips, image 0 anchored (20,0), image 1 anchored
    /// (567,0), colorkey `0x0000`.
    fn two_strip_note_bg() -> Vec<u8> {
        let (w, h) = (213u16, 484u16);
        let psize = u32::from(w) * u32::from(h) * 2;
        let mut blob = Vec::new();
        blob.extend_from_slice(&1u16.to_le_bytes());
        blob.extend_from_slice(&o2jam_file::SPRITE55_MAGIC.to_le_bytes());
        blob.extend_from_slice(&2u16.to_le_bytes());
        blob.extend_from_slice(&0x0000u16.to_le_bytes());
        for (index, (ax, ay)) in [(20u16, 0u16), (567u16, 0u16)].into_iter().enumerate() {
            let index = u32::try_from(index).unwrap_or(0);
            blob.extend_from_slice(&ax.to_le_bytes());
            blob.extend_from_slice(&ay.to_le_bytes());
            blob.extend_from_slice(&w.to_le_bytes());
            blob.extend_from_slice(&h.to_le_bytes());
            blob.extend_from_slice(&(index * psize).to_le_bytes());
            blob.extend_from_slice(&psize.to_le_bytes());
            blob.extend_from_slice(&0u32.to_le_bytes());
        }
        let red = [0x00u8, 0x7C];
        blob.extend(std::iter::repeat_n(red, psize as usize).flatten());
        blob
    }

    /// The parity residual (docs/parity/playing.md): our shot
    /// painted the `Note_BG.ojs` right strip at (570,458)–(774,478)
    /// over the venue deck. The exe paints BACK2 as a single-frame
    /// view — image 0, the left strip — because no exe writer selects
    /// image 1 (whole-image dword sweep: zero `0x1B500072` hits; the
    /// view draws one frame, `docs/ui-draw.md` steps 3–6), and the
    /// reference photo pins venue over that band. The room-mode load
    /// must cut the figure to the selected frame. OPEN DEVIATION:
    /// statics pin only the image-control ctor leaving current frame
    /// 0 (`FUN_0042ee70`) and `FUN_0042f040` skipping a zero current
    /// frame; the frame setter is `FUN_0042f870`
    /// (ev_5c4d7cfbf69e12e6b78d529d63fd01d215d615b60ab56a7a476f94bf34c3632a).
    /// Image 0's paint in play is not statically pinned. Next
    /// evidence step: a stopped-state read of the BACK2 frame word at
    /// rest (or a matched capture of the image-0 strip). Seam: pure
    /// archive loader + painter seam.
    #[test]
    fn note_bg_room_load_keeps_only_the_left_strip() {
        let archive = opa_blob(&[("Note_BG.ojs", &two_strip_note_bg())]);
        let solo7 = PlayingArtMode {
            key_mode: 2,
            team_play: false,
        };
        let figures =
            load_scene_figures_for_room(&archive, &["Note_BG.ojs".to_owned()], None, &solo7);
        assert_eq!(
            figures.get("Note_BG.ojs").map(AvatarFigure::len),
            Some(1),
            "the exe view paints image 0; image 1 stays unloaded"
        );
        let placed = [ScenePlacement {
            role: PlacementRole::Single,
            id: "IDC_IMAGE_SPLAY_BACK2".to_owned(),
            code: 0x1B50_0072,
            sprite: Some("Note_BG.ojs".to_owned()),
            rect: Rect {
                x: 0,
                y: 0,
                w: 0,
                h: 0,
            },
        }];
        let mut buf = vec![0u32; 800 * 600];
        // The strip rides the C-chain pass now (over the notes):
        // paint each staged strip placement through the public seam.
        for placed in placed
            .iter()
            .filter(|p| PLAYING_STRIP_SPRITES.contains(&p.sprite.as_deref().unwrap_or("")))
        {
            paint_placed_figure(
                &mut Frame {
                    buf: &mut buf,
                    w: 800,
                    h: 600,
                },
                placed,
                &figures,
                false,
            );
        }
        // `FUN_0042f040` skips frame 0, and the tiny view setup has
        // no frame setter for 0x1B500072 (or any sibling), so the
        // control paints nothing until an owner selects a record.
        assert_eq!(buf[20], 0, "unset image control paints nothing");
        assert_eq!(buf[567], 0, "record 1 never paints either");
        assert_eq!(buf[458 * 800 + 570], 0, "the checked band stays venue");
        assert_eq!(buf[477 * 800 + 773], 0, "band bottom-right corner too");
    }

    fn room_control_text() -> String {
        [
            "NUMBER_OF_STATE 0x01",
            "STATE_ROOM 0x02",
            "{",
            "BOUND \"State_Room.bnd\"",
            "IDC_ROOM 0X13000000",
            "IDC_LIST 0X13100001 \"Room_List.ojs\"",
            "IDC_BUTTON 0X1320C002 \"Room_Button.ojs\"",
            "}",
            "",
        ]
        .join("\n")
    }

    fn bnd_blob(rects: &[(u32, u32, u32, u32)]) -> Vec<u8> {
        let mut blob = vec![0xFF; 4];
        blob.extend_from_slice(&(rects.len() as u16).to_le_bytes());
        for (x1, y1, x2, y2) in rects {
            blob.extend_from_slice(&x1.to_le_bytes());
            blob.extend_from_slice(&y1.to_le_bytes());
            blob.extend_from_slice(&x2.to_le_bytes());
            blob.extend_from_slice(&y2.to_le_bytes());
        }
        blob
    }

    /// CONFIRMED: scene_block finds STATE_ROOM and misses absent blocks. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure control-list lookup.
    #[test]
    fn scene_block_finds_room_by_name() {
        let list = o2jam_file::parse_control_list(&room_control_text()).unwrap();
        assert_eq!(scene_block(&list, ROOM_BLOCK).unwrap().name, ROOM_BLOCK);
        assert!(scene_block(&list, RESULT_BLOCK).is_none());
    }

    /// CONFIRMED: scene sprite names keep file order and drop duplicates. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure control-list walk.
    #[test]
    fn scene_sprite_names_keep_file_order_without_repeats() {
        let list = o2jam_file::parse_control_list(&room_control_text()).unwrap();
        let block = scene_block(&list, ROOM_BLOCK).unwrap();
        assert_eq!(
            scene_sprite_names(block),
            vec!["Room_List.ojs".to_owned(), "Room_Button.ojs".to_owned()]
        );
    }

    /// CONFIRMED: rect pairing uses ordinal (code & 0xfff)-1; self row stays out. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: exe rect getter 0x548640.
    #[test]
    fn scene_rects_pair_entries_with_bnd_corners() {
        // Verified pairing: rect index `(code & 0xFFF) − 1`. The
        // block-self row (low word 0) stays out; IDC_LIST (ordinal 1)
        // takes rect 0 and IDC_BUTTON (ordinal 2) takes rect 1.
        let list = o2jam_file::parse_control_list(&room_control_text()).unwrap();
        let block = scene_block(&list, ROOM_BLOCK).unwrap();
        let bnd =
            o2jam_file::parse_bnd(&bnd_blob(&[(0, 0, 400, 300), (400, 0, 800, 600)])).unwrap();
        let placed = bind_scene_rects(block, &bnd);
        assert_eq!(placed.len(), 2);
        assert_eq!(placed[0].id, "IDC_LIST");
        assert_eq!(placed[0].sprite.as_deref(), Some("Room_List.ojs"));
        assert_eq!(
            placed[0].rect,
            o2jam_render::Rect {
                x: 0,
                y: 0,
                w: 400,
                h: 300
            }
        );
        assert_eq!(placed[1].id, "IDC_BUTTON");
        assert_eq!(placed[1].rect.x, 400);
    }

    // Evidence: the exe rect pairing `FUN_00548640` (file `0x148640`)
    // computes `(code & 0xfff) - 1`; an ordinal at or past the sheet
    // count (or the zero low-word underflow) writes the all-zero
    // rect (ev_fb117f88015988db940fe699f47ea40ee453df6c21e4ae6c830ce3ffcd6b1f17).
    // Seam: pure rect-pairing function.
    #[test]
    fn scene_rect_misses_stage_the_all_zero_rect() {
        // Verified pairing: ordinal 2 misses the 1-rect table, and a
        // miss stores the all-zero rect instead of skipping the entry
        // — the sprite draws at its record anchor from the origin.
        let list = o2jam_file::parse_control_list(&room_control_text()).unwrap();
        let block = scene_block(&list, ROOM_BLOCK).unwrap();
        let bnd = o2jam_file::parse_bnd(&bnd_blob(&[(8, 8, 16, 16)])).unwrap();
        let placed = bind_scene_rects(block, &bnd);
        assert_eq!(placed.len(), 2);
        assert_eq!(placed[0].id, "IDC_LIST");
        assert_eq!(
            placed[0].rect,
            o2jam_render::Rect {
                x: 8,
                y: 8,
                w: 8,
                h: 8
            }
        );
        assert_eq!(placed[1].id, "IDC_BUTTON");
        assert_eq!(
            placed[1].rect,
            o2jam_render::Rect {
                x: 0,
                y: 0,
                w: 0,
                h: 0
            }
        );
    }

    /// Playing-shaped block: 235 entries in file order with the
    /// bound run at 213-229 (`EXIT`..`VOLUME`) carrying code
    /// ordinals 1-17, like the real block.
    fn playing_block() -> ControlBlock {
        let mut bound = Vec::new();
        bound.push(ControlEntry {
            id: "IDC_STATE_PLAY".to_owned(),
            code: 0x1B00_0000,
            sprite: None,
        });
        for index in 1..235 {
            bound.push(ControlEntry {
                id: format!("IDC_FILL_{index:03}"),
                code: 0x1B50_0000 + index,
                sprite: None,
            });
        }
        bound[213] = ControlEntry {
            id: "IDC_BUTTON_SPLAY_EXIT".to_owned(),
            code: 0x1B20_0001,
            sprite: Some("Playing_Exit.ojs".to_owned()),
        };
        for (index, entry) in bound.iter_mut().enumerate().take(229).skip(214) {
            *entry = ControlEntry {
                id: format!("IDC_BOUND_{index:03}"),
                code: 0x1B50_0000 + u32::try_from(index - 212).unwrap_or(0),
                sprite: None,
            };
        }
        bound[229] = ControlEntry {
            id: "IDC_TEXT_SPLAY_VLOLUME".to_owned(),
            code: 0x1B40_0011,
            sprite: None,
        };
        ControlBlock {
            name: "STATE_PLAYING".to_owned(),
            number: 0xE6,
            extra: Vec::new(),
            bound_file: Some("State_Playing.bnd".to_owned()),
            bound,
            sets: Vec::new(),
        }
    }

    // Evidence: the exe rect pairing `FUN_00548640` (file `0x148640`)
    // picks sheet rect `(code & 0xfff) - 1` (EXIT ordinal 1 -> rect
    // 0, VOLUME ordinal 17 -> rect 16); the appliers create slots in
    // ascending order (`FUN_004e7850`/`FUN_004ee600`),
    // ev_fb117f88015988db940fe699f47ea40ee453df6c21e4ae6c830ce3ffcd6b1f17.
    // Seam: pure rect-pairing function.
    #[test]
    fn playing_rects_map_the_bound_run_by_ordinal() {
        // Verified pairing: the run's codes carry ordinals 1-17, so
        // ordinal rect lookup lays out entries 213-229 over the 17
        // rects in file order — never the fill entries before them.
        let block = playing_block();
        let corners: Vec<(u32, u32, u32, u32)> =
            (0..17).map(|i| (751 + i, 554, 793 + i, 596)).collect();
        let bnd = o2jam_file::parse_bnd(&bnd_blob(&corners)).unwrap();
        let placed = bind_scene_rects(&block, &bnd);
        assert_eq!(placed.len(), 17);
        assert_eq!(placed[0].id, "IDC_BUTTON_SPLAY_EXIT");
        assert_eq!(placed[0].sprite.as_deref(), Some("Playing_Exit.ojs"));
        assert_eq!(placed[16].id, "IDC_TEXT_SPLAY_VLOLUME");
        assert_eq!(placed[0].rect.x, 751);
        assert_eq!(placed[1].rect.x, 752);
        assert!(block.all_entries()[1].id.starts_with("IDC_FILL_"));
        assert_ne!(placed[0].id, block.all_entries()[1].id);
    }

    // OPEN DEVIATION: the file-order staging rule is static (the
    // control walker `FUN_0050ddf0` walks the vector in order and
    // the appliers create slots ascending), but the panel set and
    // the BACK3 (`Playing_Menu.ojs`) non-paint rest on the matched
    // capture and archive data. Next evidence step: stopped-state
    // watch on the BACK3 control `0x1B500073` visible/frame word at
    // rest (no immediate reference in the exe,
    // ev_433124d3068a3572634dad3c93c1d389b15ca8ce479c74425c7e7d6b9b2fbe9c) and the
    // ControlList entry list. Seam: pure block-binder test.
    #[test]
    fn playing_backdrops_stage_ahead_of_bound_rects() {
        // Static edge panels among entries 0-212 stage as anchor
        // placements ahead of the 17 bound rects; the behind scene
        // (`_Playing_BG.ojs`, `Note_BG.ojs`) stages first of all and
        // paints clipped clear of lanes at paint time.
        let mut block = playing_block();
        block.bound[113].sprite = Some("_Playing_BG.ojs".to_owned());
        block.bound[114].sprite = Some("Note_BG.ojs".to_owned());
        block.bound[115].sprite = Some("Playing_Menu.ojs".to_owned());
        block.bound[125].sprite = Some("Life_gauge_back.ojs".to_owned());
        block.bound[126].sprite = Some("Life_gauge_left_bar.ojs".to_owned());
        block.bound[127].sprite = Some("Jamgauge_left_bar.ojs".to_owned());
        block.bound[128].sprite = Some("Jam_gauge_text.ojs".to_owned());
        block.bound[129].sprite = Some("Main_level.ojs".to_owned());
        let corners: Vec<(u32, u32, u32, u32)> =
            (0..17).map(|i| (751 + i, 554, 793 + i, 596)).collect();
        let bnd = o2jam_file::parse_bnd(&bnd_blob(&corners)).unwrap();
        let placed = bind_scene_rects(&block, &bnd);
        // The strip family rides the C-chain pass now (over the
        // notes, census BACK2); only the venue backdrop stages in the
        // behind prefix. BACK3 (Playing_Menu.ojs) stages nowhere —
        // the exe does not paint its rest state (see the panels
        // list's gap note).
        assert_eq!(placed.len(), 2 + PLAYING_BACKDROP_PANELS.len() + 17);
        let behind = &placed[..2];
        assert_eq!(behind[0].sprite.as_deref(), Some("_Playing_BG.ojs"));
        assert_eq!(behind[1].sprite.as_deref(), Some("Note_BG.ojs"));
        assert!(is_playing_behind_sprite(
            behind[0].sprite.as_deref().unwrap()
        ));
        assert!(!is_playing_behind_sprite(
            behind[1].sprite.as_deref().unwrap()
        ));
        for staged in behind {
            assert_eq!(
                staged.rect,
                o2jam_render::Rect {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0
                }
            );
        }
        let backdrops = &placed[2..2 + PLAYING_BACKDROP_PANELS.len()];
        for (backdrop, panel) in backdrops.iter().zip(PLAYING_BACKDROP_PANELS) {
            assert_eq!(backdrop.sprite.as_deref(), Some(panel));
            assert_eq!(
                backdrop.rect,
                o2jam_render::Rect {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0
                }
            );
        }
        assert!(!backdrops
            .iter()
            .any(|backdrop| is_playing_behind_sprite(backdrop.sprite.as_deref().unwrap_or(""))));
        assert_eq!(
            placed[2 + PLAYING_BACKDROP_PANELS.len()].id,
            "IDC_BUTTON_SPLAY_EXIT"
        );
    }

    /// CONFIRMED: diagnostic probe prints staged anchors in the box; no assertion. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: install-data probe.
    #[test]
    fn probe_staged_anchor_in_box() {
        let archive_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Image/Playing1.opi");
        let Ok(archive) = std::fs::read(&archive_path) else {
            println!("SKIP probe_staged_anchor_in_box: install-root absent");
            return;
        };
        let solo7 = PlayingArtMode {
            key_mode: 2,
            team_play: false,
        };
        let entries = o2jam_file::parse_opi(&archive).expect("opi");
        let names: Vec<String> = entries
            .iter()
            .filter(|e| {
                let l = e.name.to_ascii_lowercase();
                l.ends_with(".ojs") || l.ends_with(".oji") || l.ends_with(".ojt")
            })
            .map(|e| e.name.clone())
            .collect();
        let figures = load_scene_figures_for_room(&archive, &names, None, &solo7);
        for (name, figure) in &figures {
            for i in 0..figure.len() {
                let Some(layer) = figure.layer(i) else {
                    continue;
                };
                let (x, y, w, h): (i32, i32, i32, i32) = (
                    layer.dx,
                    layer.dy,
                    layer.image.w as i32,
                    layer.image.h as i32,
                );
                if x < 760 && x + w > 600 && y < 545 && y + h > 440 && w < 400 && h < 200 {
                    println!(
                        "{name} layer {i}: {w}x{h} at ({x},{y}) key={:#06x}",
                        layer.colorkey
                    );
                }
            }
        }
    }

    /// CONFIRMED: diagnostic probe prints venue layer geometry; no assertion. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: install-data probe.
    #[test]
    fn probe_venue_layers() {
        let archive_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Image/Playing1.opi");
        let Ok(archive) = std::fs::read(&archive_path) else {
            println!("SKIP probe_venue_layers: install-root absent");
            return;
        };
        for name in [
            "BG_Ani.oji",
            "BG_Ani02.oji",
            "BG_Ani03.oji",
            "BG_Ani04.oji",
            "BG_Ani01.oji",
            "Guide_Ani.ojs",
        ] {
            let Some(figure) = load_archive_sprite_for_stage(&archive, name, None) else {
                println!("{name}: absent");
                continue;
            };
            for i in 0..figure.len() {
                let Some(layer) = figure.layer(i) else {
                    continue;
                };
                println!(
                    "{name} layer {i}: {}x{} at ({},{}) key={:#06x}",
                    layer.image.w, layer.image.h, layer.dx, layer.dy, layer.colorkey
                );
            }
        }
    }

    /// CONFIRMED: diagnostic probe prints venue layer pixels; no assertion. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: install-data probe.
    #[test]
    fn probe_venue_layer_content() {
        let archive_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Image/Playing1.opi");
        let Ok(archive) = std::fs::read(&archive_path) else {
            println!("SKIP probe_venue_layer_content: install-root absent");
            return;
        };
        let figure = load_archive_sprite_for_stage(&archive, "Playing_NormalBG3.ojs", None)
            .expect("venue loads");
        for i in 0..figure.len() {
            let layer = figure.layer(i).expect("layer");
            // count non-key pixels in the miniature box (610,455)-(750,540)
            for (cx, cy) in [(520usize, 350usize), (500, 380)] {
                let view = layer.image.view();
                let at = cy * view.stride + cx;
                println!(
                    "venue layer {i} word at ({cx},{cy}): {:#06x}",
                    view.pixels.get(at).copied().unwrap_or(0xffff)
                );
            }
            let mut inked = 0usize;
            let view = layer.image.view();
            for y in 455..540usize {
                for x in 610..750usize {
                    let at = y * view.stride + x;
                    if view.pixels.get(at).is_some_and(|&px| px != 0) {
                        inked += 1;
                    }
                }
            }
            println!("venue layer {i}: {inked} non-zero words in the miniature box");
        }
        let a = figure.layer(0).expect("layer 0");
        let b = figure.layer(1).expect("layer 1");
        let (va, vb) = (a.image.view(), b.image.view());
        let (mut diff, mut min_x, mut min_y, mut max_x, mut max_y) =
            (0usize, usize::MAX, usize::MAX, 0usize, 0usize);
        for y in 0..600usize {
            for x in 0..800usize {
                let at = y * va.stride + x;
                if va.pixels.get(at) != vb.pixels.get(at) {
                    diff += 1;
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }
        println!("layers differ at {diff} px, box ({min_x},{min_y})-({max_x},{max_y})");
    }

    /// CONFIRMED: diagnostic probe prints picture prop samples; no assertion. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: install-data probe.
    #[test]
    fn probe_picture_prop_owner() {
        let archive_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Image/Playing1.opi");
        let Ok(archive) = std::fs::read(&archive_path) else {
            println!("SKIP probe_picture_prop_owner: install-root absent");
            return;
        };
        // the picture box on canvas: (610,455)-(750,540)
        for (name, ox, oy) in [
            ("Playing_NormalBG3.ojs", 0i32, 0i32),
            ("Playing_BG3.ojs", 204i32, 0i32),
        ] {
            let Some(figure) = load_archive_sprite_for_stage(&archive, name, None) else {
                println!("{name}: absent");
                continue;
            };
            for i in 0..figure.len() {
                let layer = figure.layer(i).expect("layer");
                let view = layer.image.view();
                // sample a few pixels inside the box, in LOCAL coords
                let mut sample = Vec::new();
                for (cx, cy) in [(650, 500), (700, 480), (620, 520)] {
                    let (lx, ly) = ((cx - ox) as usize, (cy - oy) as usize);
                    let at = ly * view.stride + lx;
                    sample.push(view.pixels.get(at).copied().unwrap_or(0xFFFF));
                }
                println!("{name} layer {i} samples: {sample:04x?}");
            }
        }
    }

    /// CONFIRMED: diagnostic probe prints miniature-box images; no assertion. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: install-data probe.
    #[test]
    fn probe_miniature_box() {
        let archive_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Image/Playing1.opi");
        let Ok(archive) = std::fs::read(&archive_path) else {
            println!("SKIP probe_miniature_box: install-root absent");
            return;
        };
        let entries = o2jam_file::parse_opi(&archive).expect("opi");
        for entry in &entries {
            let lower = entry.name.to_ascii_lowercase();
            if !lower.ends_with(".ojs") && !lower.ends_with(".oji") && !lower.ends_with(".ojt") {
                continue;
            }
            let bytes = &archive[entry.data_offset..entry.data_offset + entry.size as usize];
            let Ok(sprite) = o2jam_file::parse_sprite55(bytes) else {
                continue;
            };
            for (i, image) in sprite.images.iter().enumerate() {
                let (x, y, w, h) = (
                    i32::from(image.x),
                    i32::from(image.y),
                    i32::from(image.w),
                    i32::from(image.h),
                );
                if x < 760 && x + w > 600 && y < 545 && y + h > 450 && w < 400 && h < 200 {
                    println!("{} image {i}: {}x{} at ({},{})", entry.name, w, h, x, y);
                }
            }
        }
    }

    /// CONFIRMED: behind-sprite predicate accepts quoted/resolved venue names; strip family stays in strips. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: shell sprite partition lists.
    #[test]
    fn behind_names_match_quoted_and_resolved_forms() {
        assert!(is_playing_behind_sprite("_Playing_BG.ojs"));
        assert!(is_playing_behind_sprite("Playing_BG.ojs"));
        // The strip family moved to the C-chain pass (over the notes,
        // census BACK2); only the venue backdrops stay behind.
        assert!(!is_playing_behind_sprite("Note_BG.ojs"));
        assert!(PLAYING_STRIP_SPRITES.contains(&"Note_BG.ojs"));
        assert!(!is_playing_behind_sprite("3Key_Note_BG.ojs"));
        assert!(!is_playing_behind_sprite("P2P3KeyNote_BG.ojs"));
        assert!(!is_playing_behind_sprite("P2P7KeyNote_BG.ojs"));
        assert!(PLAYING_STRIP_SPRITES.contains(&"3Key_Note_BG.ojs"));
        assert!(PLAYING_STRIP_SPRITES.contains(&"P2P3KeyNote_BG.ojs"));
        assert!(PLAYING_STRIP_SPRITES.contains(&"P2P7KeyNote_BG.ojs"));
        assert!(!is_playing_behind_sprite("Playing_Menu.ojs"));
        assert!(!is_playing_behind_sprite("Missing.ojs"));
    }

    /// CONFIRMED: ASCII case fallback loads main_level.ojs for Main_level.ojs. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure archive loader.
    #[test]
    fn archive_sprite_load_ignores_ascii_case() {
        // 7.55 spells the level plate `main_level.ojs` while the
        // block names `Main_level.ojs`: the case fallback still
        // stages it, and true misses still return `None`.
        let red = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        let archive = opa_blob(&[("main_level.ojs", &red)]);
        assert_eq!(
            load_archive_sprite(&archive, "Main_level.ojs")
                .unwrap()
                .len(),
            1
        );
        assert!(load_archive_sprite(&archive, "Missing.ojs").is_none());
    }

    /// CONFIRMED: _Playing_BG.ojs falls back to Playing_BG.ojs; true misses stay None. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure archive loader.
    #[test]
    fn runtime_behind_ref_loads_through_its_bare_stem() {
        // The `_Playing_BG.ojs` block ref is runtime-deferred, never
        // an archive miss: the stage-less loader falls back to the
        // bare stem beside its numbered siblings (the exe's flag-clear
        // bare arm). True misses stay `None`.
        let red = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        let archive = opa_blob(&[("Playing_BG.ojs", &red)]);
        assert_eq!(
            load_archive_sprite(&archive, "_Playing_BG.ojs")
                .unwrap()
                .len(),
            1
        );
        assert!(load_archive_sprite(&archive, "_Missing.ojs").is_none());
        assert!(load_archive_sprite(&archive, "Missing.ojs").is_none());
    }

    // Evidence: the `_`-name appliers (`FUN_004ee600` file `0xee600`,
    // `FUN_004e7850` file `0xe7850`) build `%s%d.ojs` from the
    // underscore stem with the applier stage word and store the
    // loader result (0 on a miss) with no bare-stem fallback;
    // ev_fb117f88015988db940fe699f47ea40ee453df6c21e4ae6c830ce3ffcd6b1f17.
    // Seam: pure archive loader.
    #[test]
    fn arena_stage_loads_the_numbered_backdrop_sibling() {
        // With the room stage, `_Playing_BG.ojs` resolves through the
        // applier rule to `Playing_BG7.ojs` — the numbered body wins,
        // the bare stem is never consulted.
        let bare = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        let numbered = sprite55_blob(1, 0x0000, 1, 1, &[0xE0, 0x03]);
        let archive = opa_blob(&[("Playing_BG.ojs", &bare), ("Playing_BG7.ojs", &numbered)]);
        let figure = load_archive_sprite_for_stage(&archive, "_Playing_BG.ojs", Some(7)).unwrap();
        let mut buf = vec![0u32; 1];
        figure.paint(
            &mut Frame {
                buf: &mut buf,
                w: 1,
                h: 1,
            },
            0,
            0,
        );
        assert_eq!(buf[0], o2jam_render::pack_xrgb(0, 255, 0));
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn stage_resolved_backdrop_miss_leaves_the_slot_empty() {
        // Only stage 1 exists: stage 7's numbered name misses and the
        // exe's slot loader leaves the slot empty — no bare-stem
        // fallback once a stage names the sibling.
        let red = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        let archive = opa_blob(&[("Playing_BG.ojs", &red), ("Playing_BG1.ojs", &red)]);
        assert!(load_archive_sprite_for_stage(&archive, "_Playing_BG.ojs", Some(7)).is_none());
        assert!(load_archive_sprite_for_stage(&archive, "_Playing_BG.ojs", Some(1)).is_some());
    }

    /// OPEN DEVIATION (variant source not wired to production): fresh
    /// FUN_004e7850 read (ev_6b78c673b98a921aa59ad51054015ebfab84e371017103aa1293446d9e853d4d):
    /// gate-set names `Note_Click<stage>_<variant>.ojt`, keeps
    /// `Note_LongCombo`/`Note_LongComboNum` bare `%s.ojt`, names an `ojs`
    /// extension `%s%d.ojs` and other extensions `%s%d.%s`; gate-clear
    /// names `Note_Click`/`Playing_Effect_Jam` `%s.oja`, names `ojs`
    /// extension `%s%d.ojs`, and names `LongCombo`/`LongComboNum` (or any
    /// other non-`ojs` extension) bare `%s.ojs`. The loader now rejects a
    /// bare `Note_Click.ojs` for a staged ref (negative assertion below);
    /// `load_archive_sprite_for_stage_with_variant` has no non-test caller
    /// yet, so this row stays OPEN; next evidence step: wire the
    /// note_click_variant source into staging/PlaySkin.
    /// Seam: pure archive loader.
    #[test]
    fn stage_kit_arms_follow_the_variant_and_bare_ojt_formats() {
        let red = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        let archive = opa_blob(&[
            ("Note_Click7_2.ojt", &red),
            ("Note_LongCombo.ojt", &red),
            ("Note_LongCombo.ojs", &red),
        ]);
        assert!(load_archive_sprite_for_stage_with_variant(
            &archive,
            "_Note_Click.ojs",
            Some(7),
            Some(2)
        )
        .is_some());
        assert!(load_archive_sprite_for_stage_with_variant(
            &archive,
            "_Note_Click.ojs",
            Some(7),
            Some(1)
        )
        .is_none());
        assert!(load_archive_sprite_for_stage(&archive, "_Note_LongCombo.ojs", Some(7)).is_some());
        // The old `.ojs` body is not the in-song LongCombo name.
        let only_ojs = opa_blob(&[("Note_LongCombo.ojs", &red)]);
        assert!(load_archive_sprite_for_stage(&only_ojs, "_Note_LongCombo.ojs", Some(7)).is_none());
        // Staged Note_Click never falls back to bare `Note_Click.ojs`:
        // the exe has no such arm (gate-set is `%s%d_%d.ojt`, gate-clear
        // is `%s.oja`). Even when the bare body exists, the staged load
        // leaves the slot empty.
        let bare_click = opa_blob(&[("Note_Click.ojs", &red)]);
        assert!(load_archive_sprite_for_stage(&bare_click, "_Note_Click.ojs", Some(7)).is_none());
        assert!(load_archive_sprite_for_stage_with_variant(
            &bare_click,
            "_Note_Click.ojs",
            Some(7),
            Some(2)
        )
        .is_none());
    }

    // Evidence: the `_`-name applier rule (`FUN_004ee600`/`FUN_004e7850`)
    // resolves `_Playing_BG.ojs` to `Playing_BG<stage>.ojs`
    // (ev_fb117f88015988db940fe699f47ea40ee453df6c21e4ae6c830ce3ffcd6b1f17).
    // Seam: pure archive scene loader.
    #[test]
    fn scene_figures_resolve_stage_numbered_names() {
        // The scene loader passes the stage through: the venue entry
        // stages the numbered sibling's body under the written ref.
        let bare = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        let numbered = sprite55_blob(1, 0x0000, 1, 1, &[0x1F, 0x00]);
        let archive = opa_blob(&[("Playing_BG.ojs", &bare), ("Playing_BG5.ojs", &numbered)]);
        let figures =
            load_scene_figures_for_stage(&archive, &["_Playing_BG.ojs".to_owned()], Some(5));
        let figure = figures.get("_Playing_BG.ojs").unwrap();
        let mut buf = vec![0u32; 1];
        figure.paint(
            &mut Frame {
                buf: &mut buf,
                w: 1,
                h: 1,
            },
            0,
            0,
        );
        assert_eq!(buf[0], o2jam_render::pack_xrgb(0, 0, 255));
    }

    /// CONFIRMED: behind pass clips excluded rect columns. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure placement painter.
    #[test]
    fn behind_paint_clips_exclusion_zones() {
        // One 4-wide red layer at the origin with the middle two
        // columns excluded: only the outer pixels paint.
        let red = sprite55_blob(
            1,
            0xFFFF,
            4,
            1,
            &[0x00, 0x7C, 0x00, 0x7C, 0x00, 0x7C, 0x00, 0x7C],
        );
        let archive = opa_blob(&[("Playing_NormalBG2.ojs", &red)]);
        let figures = load_scene_figures(&archive, &["Playing_NormalBG2.ojs".to_owned()]);
        let placed = vec![ScenePlacement {
            role: PlacementRole::Single,
            id: "IDC_IMAGE_SPLAY_BACK1".to_owned(),
            code: 0x1B50_0071,
            sprite: Some("Playing_NormalBG2.ojs".to_owned()),
            rect: Rect {
                x: 0,
                y: 0,
                w: 0,
                h: 0,
            },
        }];
        let exclusions = vec![Rect {
            x: 1,
            y: 0,
            w: 2,
            h: 1,
        }];
        let mut buf = vec![0u32; 4];
        paint_behind_placements(
            &mut Frame {
                buf: &mut buf,
                w: 4,
                h: 1,
            },
            &placed,
            &figures,
            &exclusions,
        );
        let red_ink = o2jam_render::pack_xrgb(255, 0, 0);
        assert_eq!(buf, vec![red_ink, 0, 0, red_ink]);
    }

    /// CONFIRMED: foreground and behind passes paint disjoint sprite sets. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure placement painter.
    #[test]
    fn foreground_paint_skips_behind_sprites() {
        // The split paints disjoint sets: foreground paints the
        // overlay sprite only, behind paints the scene sprite only.
        let mut behind = AvatarFigure::default();
        behind.push_layer(FigureLayer {
            image: o2jam_render::Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap(),
            dx: 0,
            dy: 0,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        });
        let mut overlay = AvatarFigure::default();
        overlay.push_layer(FigureLayer {
            image: o2jam_render::Rgb555Image::decode(&[0x1F, 0x00], 1, 1).unwrap(),
            dx: 0,
            dy: 0,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        });
        let placed = vec![
            ScenePlacement {
                role: PlacementRole::Single,
                id: "IDC_IMAGE_SPLAY_BACK1".to_owned(),
                code: 0x1B50_0071,
                sprite: Some("_Playing_BG.ojs".to_owned()),
                rect: Rect {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0,
                },
            },
            ScenePlacement {
                role: PlacementRole::Single,
                id: "IDC_IMAGE_SPLAY_BACK3".to_owned(),
                code: 0x1310_0005,
                sprite: Some("Vol_Mark.ojs".to_owned()),
                rect: Rect {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0,
                },
            },
        ];
        let figures = HashMap::from([
            ("_Playing_BG.ojs".to_owned(), behind),
            ("Vol_Mark.ojs".to_owned(), overlay),
        ]);
        let mut foreground = vec![0u32; 1];
        paint_foreground_placements(
            &mut Frame {
                buf: &mut foreground,
                w: 1,
                h: 1,
            },
            &placed,
            &figures,
        );
        assert_eq!(foreground, vec![o2jam_render::pack_xrgb(0, 0, 255)]);
        let mut behind_buf = vec![0u32; 1];
        paint_behind_placements(
            &mut Frame {
                buf: &mut behind_buf,
                w: 1,
                h: 1,
            },
            &placed,
            &figures,
            &[],
        );
        assert_eq!(behind_buf, vec![o2jam_render::pack_xrgb(255, 0, 0)]);
    }

    /// OPEN DEVIATION: zero-anchor body paints at the scaled bound rect origin, not frame corner. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; next evidence step: static the exe view origin for zero-anchor bound controls (#916); seam: view-from-rect role OPEN.
    #[test]
    fn scene_figures_paint_zero_anchor_body_at_its_bound_rect() {
        // The verified draw chain, refined for zero anchors: the
        // record anchor (0,0) contributes no position, so the bound
        // rect stages the view — the body lands on the scaled rect
        // origin (400,0) → (40,0) on an 80-wide frame, not the frame
        // corner; ordinal pairing still binds the rect.
        let red = sprite55_blob(1, 0xFFFF, 1, 1, &[0x00, 0x7C]);
        let archive = opa_blob(&[("Room_List.ojs", &red)]);
        let figures = load_scene_figures(&archive, &["Room_List.ojs".to_owned()]);
        let list = o2jam_file::parse_control_list(&room_control_text()).unwrap();
        let block = scene_block(&list, ROOM_BLOCK).unwrap();
        let bnd = o2jam_file::parse_bnd(&bnd_blob(&[(400, 0, 800, 600), (0, 0, 8, 8)])).unwrap();
        let placed = bind_scene_rects(block, &bnd);
        assert_eq!(
            (
                placed[0].rect.x,
                placed[0].rect.y,
                placed[0].rect.w,
                placed[0].rect.h
            ),
            (400, 0, 400, 600),
            "ordinal pairing still binds the rect"
        );
        let mut buf = vec![0u32; 80 * 60];
        paint_scene_figures(
            &mut Frame {
                buf: &mut buf,
                w: 80,
                h: 60,
            },
            &placed,
            &figures,
        );
        assert_eq!(
            buf[40],
            o2jam_render::pack_xrgb(255, 0, 0),
            "the bound rect origin stages the view"
        );
        assert_ne!(
            buf[0],
            o2jam_render::pack_xrgb(255, 0, 0),
            "the zero anchor leaves the body off the frame corner"
        );
    }

    /// CONFIRMED: scene painter leaves the buffer untouched when no figure resolves. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure placement painter.
    #[test]
    fn scene_figures_skip_missing_sprites() {
        let list = o2jam_file::parse_control_list(&room_control_text()).unwrap();
        let block = scene_block(&list, ROOM_BLOCK).unwrap();
        let bnd = o2jam_file::parse_bnd(&bnd_blob(&[(0, 0, 8, 8), (0, 0, 8, 8)])).unwrap();
        let placed = bind_scene_rects(block, &bnd);
        let mut buf = vec![0x123456u32; 8 * 8];
        paint_scene_figures(
            &mut Frame {
                buf: &mut buf,
                w: 8,
                h: 8,
            },
            &placed,
            &std::collections::HashMap::new(),
        );
        assert_eq!(buf, vec![0x123456u32; 8 * 8]);
    }

    /// CONFIRMED: figure extent measures anchors plus sizes without centering. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure figure helper.
    #[test]
    fn figure_extent_covers_anchors_and_sizes() {
        // No centering: extent only measures native anchors plus
        // sizes; placement origins come from `.bnd` rects verbatim.
        assert_eq!(AvatarFigure::default().extent(), (0, 0));
        let red = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        let sprite = o2jam_file::parse_sprite55(&red).unwrap();
        let figure = AvatarFigure::from_sprite55(&sprite);
        assert_eq!(figure.extent(), (1, 1));
    }

    fn stub_block_text() -> String {
        [
            "NUMBER_OF_STATE 0x01",
            "STATE_PLAYING 0x00",
            "STATE_TUTORIAL 0x00",
            "STATE_ROOM 0x01",
            "{",
            "BOUND \"State_Room.bnd\"",
            "IDC_ROOM 0X13000000",
            "}",
            "",
        ]
        .join("\n")
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn stub_blocks_stage_nothing() {
        // Recipe step 3: the bare `0x00` stubs draw nothing, even
        // with a bind section on hand.
        let list = o2jam_file::parse_control_list(&stub_block_text()).unwrap();
        let bnd = o2jam_file::parse_bnd(&bnd_blob(&[(0, 0, 800, 600)])).unwrap();
        for stub in ["STATE_PLAYING", "STATE_TUTORIAL"] {
            let block = scene_block(&list, stub).unwrap();
            assert!(is_stub_block(block));
            assert!(bind_scene_rects(block, &bnd).is_empty());
            assert!(anchor_placements(block).is_empty());
        }
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn named_block_with_entries_is_no_stub() {
        let list = o2jam_file::parse_control_list(&stub_block_text()).unwrap();
        let block = scene_block(&list, ROOM_BLOCK).unwrap();
        assert!(!is_stub_block(block));
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn container_coded_rows_take_no_rect() {
        // Entry codes gate visibility: a zero low word marks a
        // scene/container row, so it stays unplaced even with a
        // sprite and a spare rect.
        let list = o2jam_file::parse_control_list(
            &[
                "NUMBER_OF_STATE 0x01",
                "STATE_ROOM 0x02",
                "{",
                "BOUND \"State_Room.bnd\"",
                "IDC_ROOM 0X13000000",
                "IDC_LIST 0X13500001 \"Room_List.ojs\"",
                "IDC_CONTAINER 0X13000000 \"Room_List.ojs\"",
                "}",
                "",
            ]
            .join("\n"),
        )
        .unwrap();
        let block = scene_block(&list, ROOM_BLOCK).unwrap();
        let bnd =
            o2jam_file::parse_bnd(&bnd_blob(&[(0, 0, 400, 300), (400, 0, 800, 600)])).unwrap();
        let placed = bind_scene_rects(block, &bnd);
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].id, "IDC_LIST");
        assert!(entry_state_id(0x1B20_0001) == 0x1B);
        assert!(entry_takes_rect(block.all_entries()[1]));
    }

    /// OPEN DEVIATION: bound zero-anchor list paints from rect origin; anchored button paints at its anchor. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; next evidence step: static the exe view origin for zero-anchor bound controls (#916); seam: zero-anchor view-from-rect role OPEN.
    #[test]
    fn bound_layers_paint_at_their_authored_positions() {
        // Verified draw math (draw-chain audit): each layer blits at
        // its own record anchor scaled into the frame; a body with no
        // anchor offset takes the bound rect origin as its view. The
        // anchor-free 2-wide list body (rect 10,20) paints both pixels
        // from the rect origin; the button pixel lands at its record
        // anchor (2,3), never steered by its rect (40,30).
        let wide = sprite55_blob(1, 0xFFFF, 2, 1, &[0x00, 0x7C, 0x00, 0x7C]);
        let archive = opa_blob(&[("Room_List.ojs", &wide)]);
        let mut figures = load_scene_figures(&archive, &["Room_List.ojs".to_owned()]);
        let mut button = AvatarFigure::default();
        button.push_layer(FigureLayer {
            image: o2jam_render::Rgb555Image::decode(&[0x1F, 0x00], 1, 1).unwrap(),
            dx: 2,
            dy: 3,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        });
        figures.insert("Room_Button.ojs".to_owned(), button);
        let list = o2jam_file::parse_control_list(&room_control_text()).unwrap();
        let block = scene_block(&list, ROOM_BLOCK).unwrap();
        let bnd = o2jam_file::parse_bnd(&bnd_blob(&[(10, 20, 11, 21), (40, 30, 44, 34)])).unwrap();
        let placed = bind_scene_rects(block, &bnd);
        let mut buf = vec![0u32; 800 * 600];
        paint_scene_figures(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &placed,
            &figures,
        );
        let red_ink = o2jam_render::pack_xrgb(255, 0, 0);
        let blue_ink = o2jam_render::pack_xrgb(0, 0, 255);
        assert_eq!(buf[20 * 800 + 10], red_ink);
        assert_eq!(buf[20 * 800 + 11], red_ink);
        assert_eq!(buf[0], 0);
        assert_eq!(buf[3 * 800 + 2], blue_ink);
        assert_eq!(buf[30 * 800 + 40], 0);
    }

    /// CONFIRMED: without .bnd the sprite anchor positions art 1:1. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: anchor add 0x41df80.
    #[test]
    fn unbound_layers_paint_at_the_record_anchor() {
        // No `.bnd`: the sprite's own anchor positions it, 1:1.
        let mut figure = AvatarFigure::default();
        figure.push_layer(FigureLayer {
            image: o2jam_render::Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap(),
            dx: 5,
            dy: 7,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        });
        let placed = anchor_placements(
            &o2jam_file::parse_control_list(
                &[
                    "NUMBER_OF_STATE 0x01",
                    "STATE_CHANNEL 0x01",
                    "{",
                    "BOUND",
                    "IDC_STATE_CHANNEL 0X12000000",
                    "IDC_BAR 0X12000000",
                    "IDC_SELECT 0X12100001 \"Dialog_ChannelSelectBar.ojs\"",
                    "}",
                    "",
                ]
                .join("\n"),
            )
            .unwrap()
            .blocks
            .pop()
            .unwrap(),
        );
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].id, "IDC_SELECT");
        assert_eq!(placed[0].code, 0x1210_0001);
        let mut buf = vec![0u32; 800 * 600];
        paint_scene_figures(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &placed,
            &std::collections::HashMap::from([("Dialog_ChannelSelectBar.ojs".to_owned(), figure)]),
        );
        assert_eq!(buf[7 * 800 + 5], o2jam_render::pack_xrgb(255, 0, 0));
        assert_eq!(buf[0], 0);
    }

    /// CONFIRMED: anchor_placements skips art-less and scrollbar rows and keeps deferred names. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure control-list placement.
    #[test]
    fn anchor_placements_skip_artless_and_scrollbar_entries() {
        // Sprite-less text rows and scrollbar parameters draw no
        // art; runtime-deferred names still stage for the loader.
        let block = o2jam_file::parse_control_list(
            &[
                "NUMBER_OF_STATE 0x01",
                "STATE_CHANNEL 0x27",
                "{",
                "BOUND",
                "IDC_STATE_CHANNEL 0X12000000",
                "IDC_BACK 0X12100001",
                "IDC_SCROLL 0X12021002 \"O2_SBS_VERT\t4\t\t100\"",
                "IDC_BG 0X12500003 \"_Playing_BG.ojs\"",
                "}",
                "",
            ]
            .join("\n"),
        )
        .unwrap()
        .blocks
        .pop()
        .unwrap();
        let placed = anchor_placements(&block);
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].sprite.as_deref(), Some("_Playing_BG.ojs"));
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn spriteless_channel_block_stages_no_placements() {
        // Structural parity: the real 7.55 `STATE_CHANNEL` shape (bare
        // `BOUND`, zero quoted sprites) stages nothing through the shared
        // anchor path — the scene is flat background plus live rows.
        let block = o2jam_file::parse_control_list(
            &[
                "NUMBER_OF_STATE 0x01",
                "STATE_CHANNEL 0x27",
                "{",
                "BOUND",
                "IDC_STATE_CHANNEL 0X12000000",
                "IDC_BACK_SCHANNEL_1 0X12100001",
                "IDC_BUTTON_SCHANNEL_BACK 0X12200002",
                "}",
                "",
            ]
            .join("\n"),
        )
        .unwrap()
        .blocks
        .pop()
        .unwrap();
        assert!(scene_sprite_names(&block).is_empty());
        assert!(anchor_placements(&block).is_empty());
    }

    /// CONFIRMED: layers index in paint order and empty figures have no layer. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: pure figure helper.
    #[test]
    fn figure_layers_index_in_paint_order() {
        let red = sprite55_blob(1, 0x0000, 1, 1, &[0x00, 0x7C]);
        let sprite = o2jam_file::parse_sprite55(&red).unwrap();
        let figure = AvatarFigure::from_sprite55(&sprite);
        assert_eq!(figure.layer(0).unwrap().dx, 0);
        assert!(figure.layer(1).is_none());
        assert!(AvatarFigure::default().layer(0).is_none());
    }

    /// Archive bytes under git-ignored `install-root` (`None` skips).
    fn install_archive(name: &str) -> Option<Vec<u8>> {
        std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../install-root/O2Jam/Image")
                .join(name),
        )
        .ok()
    }

    /// Parse a `ControlList_*.txt` entry out of an archive.
    fn archive_control_list(archive: &[u8], name: &str) -> Option<o2jam_file::ControlList> {
        let entries = o2jam_file::parse_opi(archive).ok()?;
        let entry = entries.iter().find(|entry| entry.name == name)?;
        let size = usize::try_from(entry.size).ok()?;
        let end = entry.data_offset.checked_add(size)?;
        let body = archive.get(entry.data_offset..end)?;
        let text = o2jam_file::decode_control_text(body).ok()?;
        o2jam_file::parse_control_list(&text).ok()
    }

    /// Parse a `.bnd` layout entry out of an archive.
    fn archive_bind(archive: &[u8], name: &str) -> Option<o2jam_file::Bnd> {
        let entries = o2jam_file::parse_opi(archive).ok()?;
        let entry = entries.iter().find(|entry| entry.name == name)?;
        let size = usize::try_from(entry.size).ok()?;
        let end = entry.data_offset.checked_add(size)?;
        let body = archive.get(entry.data_offset..end)?;
        o2jam_file::parse_bnd(body).ok()
    }

    /// First opaque pixel of one layer plus its decoded color
    /// (colorkey-transparent pixels skipped). `None` when the layer is
    /// fully transparent.
    fn first_opaque_pixel(layer: &FigureLayer) -> Option<(i32, i32, u32)> {
        let at = (0..layer.image.w * layer.image.h)
            .find(|at| layer.image.words[*at] != layer.colorkey)?;
        let ink = layer.image.words[at];
        let (r, g, b) = o2jam_file::rgb555_to_rgb888(ink);
        Some((
            (at % layer.image.w) as i32,
            (at / layer.image.w) as i32,
            o2jam_render::pack_xrgb(r, g, b),
        ))
    }

    /// OPEN DEVIATION: every decodable bound body paints on its anchor/rect authored position. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; next evidence step: static zero-anchor view origin and re-run the 40+ entry proof (#916); seam: install-data placement proof; zero-anchor view role OPEN.
    #[test]
    fn every_bound_body_paints_on_its_authored_position() {
        // Multi-entry proof of the shared placement rule on real 7.55
        // bytes (skips without `install-root`): every decodable
        // `.bnd`-claimed placement lands its first opaque pixel on its
        // authored position — the record anchor when the body carries
        // one (the verified draw chain: blit adds the anchor to the
        // view position), the bound rect origin when the body anchors
        // at (0,0) and the rect is its only placement data. Most bound
        // anchors duplicate their rect origins byte-exact
        // (docs/bnd-semantics.md; pairing `0x548640`, ev `3a869bb7…`),
        // and the reference photo pins the disagreeing pair
        // (`BpPoint_Left_bar.ojs` (2,266) vs rect[3] (200,3)).
        let Some(interface) = install_archive("Interface1.opi") else {
            println!("SKIP every_bound_body_paints_on_its_authored_position: install-root absent");
            return;
        };
        let Some(playing) = install_archive("Playing1.opi") else {
            println!("SKIP every_bound_body_paints_on_its_authored_position: install-root absent");
            return;
        };
        let Some(interface_list) = archive_control_list(&interface, "ControlList_Interface.txt")
        else {
            return;
        };
        let Some(playing_list) = archive_control_list(&playing, "ControlList_Playing.txt") else {
            return;
        };
        let scenes = [
            (&interface, &interface_list, "STATE_ROOM", "State_Room.bnd"),
            (
                &playing,
                &playing_list,
                "STATE_PLAYING",
                "State_Playing.bnd",
            ),
        ];
        let mut proven = 0usize;
        for (archive, list, block_name, bind_name) in scenes {
            let Some(block) = scene_block(list, block_name) else {
                continue;
            };
            let Some(bind) = archive_bind(archive, bind_name) else {
                continue;
            };
            for placed in o2jam_file::pair_entries_with_rects(block, &bind) {
                let Some(sprite) = placed.entry.sprite.as_deref() else {
                    continue;
                };
                let Some(figure) = load_archive_sprite(archive, sprite) else {
                    continue;
                };
                if figure.is_empty() {
                    continue;
                }
                let Some(rect) = placed.rect else {
                    continue;
                };
                let width = rect.x2.saturating_sub(rect.x1);
                let height = rect.y2.saturating_sub(rect.y1);
                if width == 0 || height == 0 {
                    continue;
                }
                let Some(layer) = figure.layer(0) else {
                    continue;
                };
                let Some((px, py, ink)) = first_opaque_pixel(layer) else {
                    continue;
                };
                let anchor = (layer.dx, layer.dy);
                let anchored = figure.has_anchor_offset();
                let placement = ScenePlacement {
                    role: PlacementRole::Single,
                    id: placed.entry.id.clone(),
                    code: placed.entry.code,
                    sprite: Some(sprite.to_owned()),
                    rect: Rect {
                        x: i32::try_from(rect.x1).unwrap_or(0),
                        y: i32::try_from(rect.y1).unwrap_or(0),
                        w: width,
                        h: height,
                    },
                };
                let mut buf = vec![0u32; 800 * 600];
                let figures = HashMap::from([(sprite.to_owned(), figure)]);
                paint_placement_layer(
                    &mut Frame {
                        buf: &mut buf,
                        w: 800,
                        h: 600,
                    },
                    &placement,
                    &figures,
                    0,
                    false,
                    None,
                );
                let (ax, ay) = if anchored {
                    anchor_in_frame(anchor.0, anchor.1, 800, 600)
                } else {
                    (placement.rect.x, placement.rect.y)
                };
                let at = (ay + py) as usize * 800 + (ax + px) as usize;
                assert_eq!(
                    buf[at], ink,
                    "{} ({sprite}) must paint on its authored position",
                    placed.entry.id
                );
                proven += 1;
            }
        }
        assert!(
            proven >= 40,
            "expected the bound-run proof to cover 40+ entries, got {proven}"
        );
    }

    /// One 1x1 layer with an exact RGB555 word at `(dx, 0)`, opaque
    /// under the zero colorkey (synthetic breathing analog: no
    /// archive needed, so CI without game data still runs it).
    fn breathing_test_layer(word: u16, dx: i32) -> FigureLayer {
        FigureLayer {
            image: Rgb555Image::decode(&word.to_le_bytes(), 1, 1).unwrap(),
            dx,
            dy: 0,
            colorkey: 0x0000,
            covered: Vec::new(),
        }
    }

    /// Framebuffer word one RGB555 word paints as.
    fn breathing_test_ink(word: u16) -> u32 {
        let (r, g, b) = o2jam_file::rgb555_to_rgb888(word);
        o2jam_render::pack_xrgb(r, g, b)
    }

    /// Paint one figure through the room-panel path at one paint
    /// instant and return the framebuffer (the clock threads through
    /// the paint chain — no shared state, so parallel tests stay
    /// deterministic).
    fn paint_centered_pixels(figure: &AvatarFigure, now_ms: u64) -> Vec<u32> {
        let mut buf = vec![0u32; 800 * 600];
        let mut frame = Frame {
            buf: &mut buf,
            w: 800,
            h: 600,
        };
        figure.paint_visible_centered(
            &mut frame,
            &Rect {
                x: 0,
                y: 0,
                w: 800,
                h: 600,
            },
            800,
            600,
            now_ms,
        );
        buf
    }

    /// CONFIRMED: a 12-frame part paints one paint-clock frame while a single-frame body paints every frame. Evidence: ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef; seam: synthetic painting fixture over the exe frame rule.
    #[test]
    fn kitted_figure_breathes_one_frame_per_part() {
        // Live caller chain:
        //   main.rs::run_play -> GameLoop paint -> ScreenGame::paint
        //   -> ScreenGame::paint_at -> ScreenGame::paint_room
        //   -> paint_room_user_panel -> AvatarFigure::paint_visible_centered
        //   -> AvatarFigure::paint_box_centered
        // The live kit stages 8 bodies / 63 layers through the shared
        // stacker (items 16/30/376/383/389/35; item 376 contributes a
        // still torso and still sleeves beside its breathing ones):
        // every 12-frame part must still paint its paint-clock frame
        // while single-frame bodies paint every frame. Synthetic analog
        // (one 12-frame run plus one single-frame run = 13 layers): no
        // archive needed.
        let mut figure = AvatarFigure::default();
        for part_frame in 0..12u16 {
            // One 12-frame body: twelve 1x1 layers at dx 0..12.
            figure.push_layer(breathing_test_layer(
                0x0001 + part_frame,
                i32::from(part_frame),
            ));
        }
        // One single-frame body stacked on top: white at dx 12.
        let mut single = AvatarFigure::default();
        single.push_layer(breathing_test_layer(0x7FFF, 12));
        figure.push_body(single);
        assert_eq!(figure.len(), 13);
        // 13 layers centered in 800x600 land at x 393..406, y 299.
        let pixel = |buf: &[u32], dx: usize| buf[299 * 800 + 393 + dx];
        let parked = paint_centered_pixels(&figure, 0);
        assert_eq!(pixel(&parked, 0), breathing_test_ink(0x0001));
        assert_eq!(
            pixel(&parked, 1),
            0,
            "frame 1 of the 12-run must not paint while frame 0 is selected"
        );
        assert_eq!(pixel(&parked, 12), breathing_test_ink(0x7FFF));
        let ticked = paint_centered_pixels(&figure, AVATAR_BREATHING_TICK_MS);
        assert_eq!(pixel(&ticked, 1), breathing_test_ink(0x0002));
        assert_eq!(
            pixel(&ticked, 0),
            0,
            "frame 0 of the 12-run must not paint while frame 1 is selected"
        );
        assert_eq!(pixel(&ticked, 12), breathing_test_ink(0x7FFF));
    }
    /// CONFIRMED: phase is (ms/66)%48; 66 ms tick and 48 steps. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724, ev_7894ffc02d7667eb9a4861c66d945bb97740baac970707ace5cbc977649c84ac; seam: CAvatar ctor + paint phase constants.
    #[test]
    fn avatar_animation_phase_clock_guard() {
        // Live caller chain:
        //   main.rs::run_play -> GameLoop paint -> ScreenGame::paint
        //   -> ScreenGame::paint_at(now_ms) -> paint_room
        //   -> paint_room_user_panel -> AvatarFigure::paint_visible_centered
        //   -> paint_box_centered -> avatar_animation_phase(now_ms.saturating_sub(self.born_ms)).
        // Pinned numbers (`docs/equip.md`, CAvatar ctor VA `0x52b290`
        // stores 0x42 at +0x1f0): one step per 66 ms, 48 steps per
        // phase cycle (paint VA `0x52b9b0` wraps at 0x30).
        assert_eq!(AVATAR_BREATHING_TICK_MS, 66);
        assert_eq!(AVATAR_ANIMATION_PHASE_COUNT, 48);
        assert_eq!(avatar_animation_phase(0), 0);
        assert_eq!(avatar_animation_phase(65), 0);
        assert_eq!(avatar_animation_phase(66), 1);
        assert_eq!(avatar_animation_phase(12 * 66), 12);
        assert_eq!(avatar_animation_phase(48 * 66), 0);
        assert_eq!(avatar_animation_phase(47 * 66), 47);
        // 1000 ms at the 66 ms phase: fifteen whole steps.
        assert_eq!(avatar_animation_phase(1000), 15);
    }

    /// CONFIRMED: born_ms stamps construction and phase derives from now-born. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724, ev_7894ffc02d7667eb9a4861c66d945bb97740baac970707ace5cbc977649c84ac; seam: CAvatar ctor +0x1f4 global clock.
    #[test]
    fn avatar_construction_clock_phase_guard() {
        // Live caller chain:
        //   ScreenGame::load_avatar(figure, now_ms) records born_ms
        //   (exe CAvatar ctor, ev_0354fb65, stores global_now at +0x1f4)
        //   -> ScreenGame::paint_playing(now_ms) -> AvatarScene ->
        //   AvatarFigure::paint_extent_centered(now_ms) ->
        //   avatar_animation_phase(now_ms.saturating_sub(born_ms)).
        // Two avatars constructed at different paint-clock instants
        // show different phases at the same paint instant:
        // phase = (now - born) / 66 % 48.
        let early = AvatarFigure::default().with_born_ms(0);
        let late = AvatarFigure::default().with_born_ms(66);
        let now = 66u64;
        let phase_early = avatar_animation_phase(now.saturating_sub(early.born_ms));
        let phase_late = avatar_animation_phase(now.saturating_sub(late.born_ms));
        assert_ne!(phase_early, phase_late);
        assert_eq!(phase_early, 1);
        assert_eq!(phase_late, 0);
    }

    /// CONFIRMED: frame rule: phase below count shows phase; 12/24-frame bodies wrap with zero bump to 1; others hold frame 1 or 0. Evidence: ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef; seam: pure frame helper from 0x52b9b0 assembly.
    #[test]
    fn avatar_part_frame_follows_the_exe_frame_rule() {
        // Exe frame rule (paint VA `0x52b9b0`, REA asm ev_52f016af…):
        // count above the phase shows the phase; in the else arm only
        // 12- and 24-frame bodies wrap (`phase % count`), then a zero
        // frame variable bumps to 1 before the clamp-reject setter —
        // so a 12-frame body shows frame 1 at phases 12 and 13, never
        // frame 0 again in that cycle. Every other length asks for
        // frame 1: accepted above count 1 (a 5-, 11- or 13-frame body
        // freezes on frame 1 once the phase passes its count), rejected
        // for a one-image body, which holds frame 0.
        assert_eq!(worn_part_frame(0, 1), 0);
        assert_eq!(worn_part_frame(47, 1), 0);
        let twelve: Vec<usize> = (0..24).map(|phase| worn_part_frame(phase, 12)).collect();
        assert_eq!(
            twelve,
            vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 1, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
        );
        assert_eq!(worn_part_frame(30, 24), 6);
        assert_eq!(worn_part_frame(24, 24), 1, "24-frame wrap bumps 0 -> 1");
        assert_eq!(worn_part_frame(0, 24), 0);
        assert_eq!(worn_part_frame(4, 5), 4);
        assert_eq!(worn_part_frame(5, 5), 1, "else arm asks frame 1");
        assert_eq!(worn_part_frame(47, 11), 1);
        assert_eq!(worn_part_frame(47, 13), 1);
    }

    /// CONFIRMED: one 66 ms step advances the 12-frame part; phase 12 asks frame 1, never frame 0. Evidence: ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef; seam: synthetic painting fixture over the exe frame rule.
    #[test]
    fn tt222d_breathing_body_advances_between_animation_steps() {
        // MOTION ACROSS TICKS (ticket #222d): two paints of the same
        // figure one animation step apart must differ in the worn-part
        // region, so a breathing body is seen to move with no input.
        // Synthetic analog of the live kit's 12-frame base body (no
        // archive read). Live caller chain: see
        // avatar_animation_phase_clock_guard.
        let mut figure = AvatarFigure::default();
        for part_frame in 0..12u16 {
            figure.push_layer(breathing_test_layer(
                0x0001 + part_frame,
                i32::from(part_frame),
            ));
        }
        let parked = paint_centered_pixels(&figure, 0);
        let stepped = paint_centered_pixels(&figure, AVATAR_BREATHING_TICK_MS);
        assert_ne!(
            parked, stepped,
            "one animation step must advance the worn part's frame"
        );
        let wrapped = paint_centered_pixels(
            &figure,
            u64::try_from(AVATAR_BREATHING_FRAME_COUNT).unwrap() * AVATAR_BREATHING_TICK_MS,
        );
        assert_ne!(
            wrapped, parked,
            "a 12-frame body never returns to frame 0 at phase 12 (exe zero bump)"
        );
        assert_eq!(
            wrapped, stepped,
            "at phase 12 the else arm asks frame 1, the stepped frame"
        );
    }

    /// CONFIRMED: one-image body holds frame 0 across all 48 phases. Evidence: ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef; seam: synthetic painting fixture over the exe frame rule.
    #[test]
    fn tt222d_still_part_holds_its_pose_and_never_blanks() {
        // STILL-VARIANT GUARD (ticket #222d): the idle pose (`I`) of the
        // live kit's sleeves and torso is a one-image body. The exe
        // holds frame 0 there (`docs/equip.md`), so the part must paint
        // the same pose at every phase of the 48-step cycle and must
        // never drop out of the paint. Red-prove by asking
        // `worn_part_frame` for a frame outside the run: the part paints
        // nothing and the guard fails.
        // Live caller chain: see avatar_animation_phase_clock_guard.
        let mut figure = AvatarFigure::default();
        let mut sleeve = AvatarFigure::default();
        sleeve.push_layer(breathing_test_layer(0x7FFF, 0));
        figure.push_body(sleeve);
        let parked = paint_centered_pixels(&figure, 0);
        assert_eq!(
            parked.iter().filter(|pixel| **pixel != 0).count(),
            1,
            "the one-image sleeve inks its single pixel"
        );
        for step in 0..u64::try_from(AVATAR_ANIMATION_PHASE_COUNT).unwrap() {
            let later = paint_centered_pixels(&figure, step * AVATAR_BREATHING_TICK_MS);
            assert_eq!(
                parked, later,
                "a one-image body holds its pose at step {step}"
            );
        }
    }

    /// CONFIRMED: 12-frame instrument pose advances one frame per step and never stacks. Evidence: ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef; seam: synthetic painting fixture.
    #[test]
    fn tt222d_instrument_pose_animates_the_sleeves() {
        // INSTRUMENT POSE (ticket #222d): the `G`/`B`/`K`/`D` variants
        // are 12-frame playing poses (`docs/equip.md`), so once the kit
        // wears an instrument the sleeves advance frames between steps
        // like the breathing bodies do.
        // Live caller chain: see avatar_animation_phase_clock_guard.
        let mut figure = AvatarFigure::default();
        for part_frame in 0..12u16 {
            figure.push_layer(breathing_test_layer(
                0x0001 + part_frame,
                i32::from(part_frame),
            ));
        }
        let parked = paint_centered_pixels(&figure, 0);
        let stepped = paint_centered_pixels(&figure, AVATAR_BREATHING_TICK_MS);
        let nonzero = |buf: &[u32]| buf.iter().filter(|pixel| **pixel != 0).count();
        assert_eq!(nonzero(&parked), 1, "one pose per paint, never the stack");
        assert_eq!(nonzero(&stepped), 1, "one pose per paint, never the stack");
        assert_ne!(
            parked, stepped,
            "the playing pose advances its frame per step"
        );
    }

    /// CONFIRMED: a 5-frame run paints one frame per tick, never all five. Evidence: ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef; seam: synthetic painting fixture.
    #[test]
    fn tt222_selection_path_paints_one_frame_per_run() {
        // Ticket #222 round 2 selection-path guard: a body whose run
        // length is not a multiple of 12 (here 5) must paint exactly one
        // frame per paint tick, never all frames stacked. Red-prove by
        // forcing the stack-all branch: the guard fails (5 nonzero
        // pixels) and passes again once restored.
        // Live caller chain: see kitted_figure_breathes_one_frame_per_part.
        let mut figure = AvatarFigure::default();
        for frame in 0..5u16 {
            figure.push_layer(breathing_test_layer(0x0001 + frame, i32::from(frame)));
        }
        assert_eq!(figure.len(), 5);
        let parked = paint_centered_pixels(&figure, 0);
        let ticked = paint_centered_pixels(&figure, AVATAR_BREATHING_TICK_MS);
        let nonzero = |buf: &[u32]| buf.iter().filter(|p| **p != 0).count();
        assert_eq!(
            nonzero(&parked),
            1,
            "non-conforming run must paint one frame"
        );
        assert_eq!(
            nonzero(&ticked),
            1,
            "non-conforming run must paint one frame"
        );
        assert_ne!(parked, ticked, "the clock advances the selected frame");
    }

    /// CONFIRMED: a 24-frame hand run paints one frame per tick, never all 24. Evidence: ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef; seam: synthetic painting fixture.
    #[test]
    fn tt222_hand_run_paints_one_frame_per_run() {
        // Ticket #222 hand leg: a 24-frame body (the hand's multi-block
        // run shape, like the live kit's 24-layer hand bodies) must
        // paint exactly one frame per paint tick through the shared
        // centered path — never all 24 frames stacked. Red-prove by
        // forcing the stack-all branch: the guard fails and passes
        // again once restored.
        // Live caller chain: see kitted_figure_breathes_one_frame_per_part.
        let mut figure = AvatarFigure::default();
        for frame in 0..24u16 {
            figure.push_layer(breathing_test_layer(0x0001 + frame, i32::from(frame % 12)));
        }
        assert_eq!(figure.len(), 24);
        let parked = paint_centered_pixels(&figure, 0);
        let ticked = paint_centered_pixels(&figure, AVATAR_BREATHING_TICK_MS);
        let nonzero = |buf: &[u32]| buf.iter().filter(|p| **p != 0).count();
        assert_eq!(
            nonzero(&parked),
            1,
            "24-frame hand run must paint one frame"
        );
        assert_eq!(
            nonzero(&ticked),
            1,
            "24-frame hand run must paint one frame"
        );
        assert_ne!(parked, ticked, "the clock advances the selected frame");
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn tt222_hand_run_no_clear_preserves_backdrop_pixel() {
        // Ticket #222 root-cause leg (no-clear contract): the shared
        // centered figure painter must NOT clear the avatar box. A
        // backdrop pixel present before the figure paint survives the
        // figure paint, because transparent colour-key pixels skip and
        // there is no fill_rect erase. Red-proof: reintroducing the
        // box clear zeroes the backdrop pixel and this assertion fails.
        // Live caller chain: main::run_play -> WindowHandler::paint
        //   -> Shell::paint_backbuffer -> ScreenGame::paint
        //   -> paint_at (frame clear) -> paint_room -> paint_backdrop_live
        //   -> paint_room_user_panel -> AvatarFigure::paint_visible_centered
        //   -> paint_box_centered (no fill).
        use crate::avatar::AVATAR_BREATHING_TICK_MS;
        let mut figure = AvatarFigure::default();
        for frame in 0..24u16 {
            figure.push_layer(breathing_test_layer(0x0001 + frame, i32::from(frame % 12)));
        }
        let seat = Rect {
            x: 0,
            y: 0,
            w: 800,
            h: 600,
        };
        // Backdrop pixel at a column the selected frame never paints
        // (dx 12 is outside the 0..12 frame columns): a non-zero ink.
        const BACKDROP: u32 = 0x00ABCDEF;
        let mut buf = vec![0u32; 800 * 600];
        // seed the whole backdrop with BACKDROP so any clear is visible
        for p in buf.iter_mut() {
            *p = BACKDROP;
        }
        let mut frame = Frame {
            buf: &mut buf,
            w: 800,
            h: 600,
        };
        figure.paint_visible_centered(&mut frame, &seat, 800, 600, 0);
        // The no-clear contract: a backdrop pixel sitting inside
        // the avatar box but at a column the selected frame does not
        // paint (transparent key pixels skip, no fill_rect erase)
        // survives the figure paint. With a box clear reintroduced
        // that pixel becomes 0 and this assertion fails.
        let painted_idx = buf
            .iter()
            .enumerate()
            .find(|(_, p)| **p != BACKDROP && **p != 0)
            .map(|(i, _)| i)
            .expect("figure must paint one pixel");
        // neighbour to the right is inside the box but transparent in
        // the selected frame, so it must keep the backdrop ink.
        let neighbour = painted_idx + 1;
        assert_eq!(
            buf[neighbour], BACKDROP,
            "backdrop pixel inside the box was erased (clear reintroduced?)"
        );
        // Sanity: exactly one pixel painted by the figure.
        let painted = buf.iter().filter(|p| **p != BACKDROP && **p != 0).count();
        assert_eq!(painted, 1, "figure must paint exactly one pixel");
        let _ = AVATAR_BREATHING_TICK_MS;
    }

    /// OPEN DEVIATION: live tester kit stages one pose per anchor in a single paint. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: trace the exe variant-per-anchor selection gate; seam: exe equipment-to-run selection gate OPEN.
    #[test]
    fn tt222_single_paint_blits_one_pose_per_hand_anchor() {
        // Ticket #222 within-paint ghost guard: a single paint of the
        // shared centered figure painter must not blit several poses at
        // the same anchor. The real tester2 kit (items 16/30/376/383/
        // 389/35) stages 40 runs that collapse into 8 anchor groups of
        // 5 runs each; the selector blits all 5 per paint, so 5 poses
        // land on one anchor in a single frame - the owner's ghost
        // hands. This guard fails on current main because those groups
        // exist (group size 5 > 1).
        // Live caller chain:
        //   main.rs::run_play -> WindowHandler::paint -> Shell::paint_backbuffer
        //   -> ScreenGame::paint -> ScreenGame::paint_at (frame clear)
        //   -> paint_room -> paint_room_user_panel
        //   -> AvatarFigure::paint_visible_centered -> paint_box_centered.
        // OPEN (not pinned): the exe's equipment-to-run selection gate
        // (which variant per anchor the exe actually paints) is
        // unpinned; this guard pins OUR observed failure mechanism
        // through the live painter and does not invent exe semantics.
        // Close still requires owner live-confirm (close-discipline 8).
        let archive_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Image/avatar.opa");
        let Ok(archive) = std::fs::read(&archive_path) else {
            // CI has no game data: skip cleanly.
            println!("SKIP tt222_single_paint_blits_one_pose_per_hand_anchor: install-root absent");
            return;
        };
        let entries = o2jam_file::parse_opi(&archive).unwrap();
        let entry = entries
            .iter()
            .find(|e| e.name == "Itemdata_Korea.dat")
            .expect("avatar.opa carries the item table");
        let table_bytes = &archive[entry.data_offset..entry.data_offset + entry.size as usize];
        let table = o2jam_file::parse_avatar_item_table(table_bytes).unwrap();
        let eq = [
            16i32, 30, 376, 383, 389, 0, 0, 0, 0, 0, 0, 35, 0, 0, 0, 0, 0,
        ];
        let figure = load_worn_figure(&archive, &table, &eq, true);
        // Group runs by the anchor the selector picks at tick 0.
        let mut offset = 0usize;
        let mut groups: std::collections::BTreeMap<(i32, i32), usize> =
            std::collections::BTreeMap::new();
        for &run in figure.part_lens() {
            let sel = 0usize % run;
            let layer = figure.layer(offset + sel).unwrap();
            *groups.entry((layer.dx, layer.dy)).or_insert(0) += 1;
            offset += run;
        }
        // No anchor may host more than one run in a single paint.
        let duplicate: Vec<((i32, i32), usize)> = groups
            .iter()
            .filter(|&(_, n)| *n > 1)
            .map(|(k, v)| (*k, *v))
            .collect();
        assert!(
            duplicate.is_empty(),
            "single paint blits duplicate-anchor hands: {:?}",
            duplicate
        );
    }

    /// Paint the live worn kit through the shared centered painter at
    /// one paint instant (800x600 seat, 1:1 scale).
    fn paint_live_kit(figure: &AvatarFigure, now_ms: u64) -> Vec<u32> {
        let mut buf = vec![0u32; 800 * 600];
        let mut frame = Frame {
            buf: &mut buf,
            w: 800,
            h: 600,
        };
        figure.paint_visible_centered(
            &mut frame,
            &Rect {
                x: 0,
                y: 0,
                w: 800,
                h: 600,
            },
            800,
            600,
            now_ms,
        );
        buf
    }

    /// CONFIRMED: live kit stages 12-frame and 1-frame parts; one step moves it and phase 12 equals frame 1. Evidence: ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef; seam: install-data fixture over the exe frame rule.
    #[test]
    fn tt222d_live_kit_moves_between_animation_steps() {
        // MOTION-ACROSS-TICKS guard on the live kit (ticket #222d): two
        // paints one animation step apart (66 ms, `docs/equip.md`) must
        // differ, so the worn figure is seen to move with no input.
        // After 12 steps the exe else arm (paint VA `0x52b9b0`, REA asm
        // ev_52f016af…) asks frame 1 for every run of 12 or fewer frames
        // (modulo-zero bump; one-image bodies hold frame 0), so the
        // figure equals the one-step paint — it does NOT return to its
        // first frames. The idle sleeves and jacket torso are one-image
        // bodies, so they hold their pose (guard
        // tt222d_idle_hand_body_stays_still_across_steps pins that half).
        // Live caller chain:
        //   main.rs::run_play -> WindowHandler::paint
        //   -> Shell::paint_backbuffer -> ScreenGame::paint
        //   -> ScreenGame::paint_at (frame clear) -> paint_room
        //   -> paint_backdrop_live -> paint_room_user_panel
        //   -> AvatarFigure::paint_visible_centered -> paint_box_centered
        //   -> avatar_animation_phase -> worn_part_frame.
        let archive_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Image/avatar.opa");
        let Ok(archive) = std::fs::read(&archive_path) else {
            // CI has no game data: skip cleanly.
            println!("SKIP tt222d_live_kit_moves_between_animation_steps: install-root absent");
            return;
        };
        let entries = o2jam_file::parse_opi(&archive).unwrap();
        let entry = entries
            .iter()
            .find(|e| e.name == "Itemdata_Korea.dat")
            .expect("avatar.opa carries the item table");
        let table_bytes = &archive[entry.data_offset..entry.data_offset + entry.size as usize];
        let table = o2jam_file::parse_avatar_item_table(table_bytes).unwrap();
        let eq = [
            16i32, 30, 376, 383, 389, 0, 0, 0, 0, 0, 0, 35, 0, 0, 0, 0, 0,
        ];
        let figure = load_worn_figure(&archive, &table, &eq, true);
        assert!(
            figure.part_lens().contains(&AVATAR_BREATHING_FRAME_COUNT),
            "the live kit stages a 12-frame breathing body: {:?}",
            figure.part_lens()
        );
        assert!(
            figure.part_lens().contains(&1),
            "the live kit stages the idle one-image sleeves/torso: {:?}",
            figure.part_lens()
        );
        let parked = paint_live_kit(&figure, 0);
        let stepped = paint_live_kit(&figure, AVATAR_BREATHING_TICK_MS);
        let moved = parked
            .iter()
            .zip(stepped.iter())
            .filter(|(before, after)| before != after)
            .count();
        assert!(moved > 0, "one animation step must move the worn figure");
        let wrapped = paint_live_kit(
            &figure,
            u64::try_from(AVATAR_BREATHING_FRAME_COUNT).unwrap() * AVATAR_BREATHING_TICK_MS,
        );
        assert_eq!(
            wrapped, stepped,
            "at phase 12 the else arm asks frame 1 (exe zero bump, ev_52f016af…)"
        );
        assert_ne!(
            wrapped, parked,
            "the figure never returns to its first frames at phase 12"
        );
    }
}
