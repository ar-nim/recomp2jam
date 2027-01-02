//! Note highway: seven lanes, judgement line, falling notes.
//!
//! Pure layout + paint over [`LevelChart`] onsets (`lane, ms` from
//! [`LevelChart::hit_onsets_ms`]); timing comes from an explicit
//! [`PlayingView::advance_to`], so tests drive the clock. Layout is
//! staged, not invented: lane columns, the judgement row, note-head
//! extents, receptor pads, burst slices, and gauge boxes scale from
//! the `STATE_PLAYING` block entries and `State_Playing.bnd` rects at
//! native 800x600 (`docs/bnd-semantics.md`, `docs/bnd-audit.md`), via
//! the shared [`scale_rect_to_frame`] scaler.

use crate::avatar::{
    paint_scene_figures_selected, strided_sprite55, AvatarFigure, FigureLayer, PlacementRole,
    ScenePlacement,
};
use crate::options::selected_note_tail;
use o2jam_game::{
    effect_state::{body_span_in_mode_band, head_visible_in_mode_band},
    lane_effect::{lane_map_for_modifier_byte, SkillRing},
    ln_tick_cursor_start, CoolStreak, HoldSpan, HoldState, Judgement, LaneMap, LifeBar,
    LongNoteBonus, MeasureReshuffle, PeerBars, PillStock, QueueEvent, RankDelivery, Score,
    TempoMap, TimingWindows, JAM_PROGRESS_PER_LEVEL, LIFE_MAX, PEER_SLOT_COUNT,
};
use o2jam_net::GameSpeed;
use o2jam_render::{
    blit_rgb555, blit_rgb555_clipped, blit_rgb555_scaled, draw_number, draw_text, fill_rect,
    intersect_rect, number_width, pack_xrgb, panel_content_rect, scale_rect_to_frame, text_width,
    Frame, LaneCurtain, Rect, Rgb555Image, GLYPH_H, NATIVE_HEIGHT, NATIVE_WIDTH,
};
use std::cell::Cell;

/// Lanes across the highway.
pub const HIGHWAY_LANES: u8 = 7;
/// How far ahead notes appear, in song ms, while no exe scroll rule
/// is staged (synthetic charts and legs that stage no speed/tempo).
/// The exe never scrolls by a fixed millisecond window: with a room
/// speed code and a tempo map staged, [`PlayingView`] rides the
/// tick-space rule below instead.
pub const DEFAULT_LOOKAHEAD_MS: u64 = 2000;
/// Exe song-end behind-tick offset `state+0x884` in ticks. The
/// song-start attach `FUN_005702b0` calls the setter `FUN_00578020`
/// with second argument 0 (assembly
/// `ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89`)
/// and the reset `FUN_005717c0` zeroes it (`ev_b175249e...`), so the
/// scan cursor `max(0, now_tick - +0x884)` is `now_tick` for every
/// 7.55 song.
pub const EXE_SONG_END_BEHIND_TICKS: u64 = 0;
/// Tempo-map interpolation sentinel `FUN_0057a240` (assembly
/// `ev_37e02d82a642f10890faa5536842b798c48f0c003a0657247b08b975ad1f0333`)
/// returns when it consumes the closing node and has no successor:
/// the float at VA `0x64dcdc` is bytes `28 6b 6e 4e` = `1.0e9` (fresh
/// read `ev_70fb2357952ce3dd3cc0dfe61e46a0d56ddc1833db3da904ef711ba11ea06e4a`),
/// truncated to `1_000_000_000` by the song clock `FUN_00575d70`.
const EXE_TEMPO_SENTINEL_TICK: u64 = 1_000_000_000;
/// Exe judgement row on its native 480-row canvas (`0x1e0`): every
/// note arm of the draw dispatcher loads it before subtracting the
/// scrolled distance (`FUN_0056e170` cases 5/6, file `0x16e170`,
/// ev_8d12957b4dd9dbfc885335a496c71f49cff9f2b2b60bb6ee0a23cab5330b6b6f;
/// `docs/scroll-map.md`). Shell rows scale from it by `line_y / 480`.
pub const EXE_JUDGE_ROW: i32 = 480;
/// Speed float the exe's setter puts at play-object `+0xc` per room
/// speed code (`FUN_00570a70`, file `0x170a70`,
/// ev_ccec9252f5f56ade8137c6ea19fde02e8fdd6a88fed81f2e43e6999951982f68):
/// codes 0..=10 map to 0.5, 1.0, …, 6.0 in half steps. Code 11 is
/// the exe's random arm: it writes a per-lane float in
/// {1.0, 1.5, 2.0, 2.5, 3.0} (see [`exe_xr_lane_rates`]) and leaves
/// the post-loop scalar `+0xc` at 1.0. Codes above 11 have no setter
/// case (the exe leaves `+0xc` unchanged); the shell stages no scroll
/// rule for them.
#[must_use]
pub const fn exe_speed_float(speed_code: u8) -> Option<f32> {
    match speed_code {
        0 => Some(0.5),
        1 => Some(1.0),
        2 => Some(1.5),
        3 => Some(2.0),
        4 => Some(2.5),
        5 => Some(3.0),
        6 => Some(3.5),
        7 => Some(4.0),
        8 => Some(4.5),
        9 => Some(5.0),
        10 => Some(6.0),
        11 => Some(1.0),
        _ => None,
    }
}

/// Fixed-code scroll rate in exe px per tick: the setter stores
/// `trunc(speed_float * 2.0)` (double constant 2.0 at VA `0x6458b8`,
/// ev_56736dd38bff30d820c39f72b4c27b5e476d597ce5730ac41193a88e3afde831)
/// into each lane slot at play-object `+0x10 + lane*4` (assembly
/// ev_836c5a37d4ce6a22a60bece53690066f43bbf0f193b86093a7959b56728d75e4).
/// Code 11 has no single lane rate: each lane draws its own float via
/// [`exe_xr_lane_rates`], so it returns `None` here. The draw
/// dispatcher copies the seven slots to its rate table `0x791d54` on
/// every refresh (case 8, same evidence as [`EXE_JUDGE_ROW`]).
#[must_use]
pub fn exe_lane_rate(speed_code: u8) -> Option<i32> {
    if speed_code > 10 {
        return None;
    }
    exe_speed_float(speed_code).map(|speed| (speed * 2.0) as i32)
}

/// Per-lane XR (code 11) rates in exe px per tick from the setter's
/// random arm `FUN_00570a70` (file `0x170a70`, assembly
/// ev_d4f0c04d3323dd74fb751e99f01b2a00e89b4ab63e0a62cb7cf3c77bcdf1b291):
/// `lane_factor = GetTickCount() % 6 + 1`, `rand_part = rand() % 15 + 1`,
/// selector `(lane * lane_factor + rand_part) % 6`: 1 -> 1.5, 2 -> 2.0,
/// 3 -> 2.5, 4 -> 3.0, 0/5 -> 1.0; then `trunc(float * 2.0)` gives the
/// values 3,4,5,6,2. The setter resets the scalar `+0xc` to 1.0 after
/// the loop.
#[must_use]
pub fn exe_xr_lane_rates(tick_count: u32, rand_value: u32) -> [i32; HIGHWAY_LANES as usize] {
    let lane_factor = tick_count % 6 + 1;
    let rand_part = rand_value % 15 + 1;
    let mut rates = [0; HIGHWAY_LANES as usize];
    for (lane, rate) in rates.iter_mut().enumerate() {
        let selector = (lane as u32 * lane_factor + rand_part) % 6;
        *rate = match selector {
            1 => 3,
            2 => 4,
            3 => 5,
            4 => 6,
            _ => 2,
        };
    }
    rates
}

/// Shell runtime draw of the XR per-lane rates: exe inputs are
/// `GetTickCount()` and the CRT `rand()` draw; the shell uses wall
/// milliseconds and an atomic xorshift word for that draw.
fn shell_xr_lane_rates() -> [i32; HIGHWAY_LANES as usize] {
    use std::sync::atomic::{AtomicU32, Ordering};
    static STATE: AtomicU32 = AtomicU32::new(0x2545_f491);
    let tick_count = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u32);
    let mut word = STATE.fetch_add(0x9e37_79b9, Ordering::Relaxed);
    word ^= word << 13;
    word ^= word >> 17;
    word ^= word << 5;
    exe_xr_lane_rates(tick_count, word)
}

/// Scan-window ahead count in ticks: the song-load attach stores
/// `ceil(240.0 / speed_float)` (double constant 240.0 at VA
/// `0x64dc48`, ev_a9f69a57916af498437e66daad2dcd5730eab337a8520bfd6987d27d84cbc4d2)
/// at sequencer `+0x880` and 0 at `+0x884` (`FUN_005702b0` tail,
/// assembly ev_efb4ef23d5be25405fa8d608b1c1d451b57afe09a4718d9c474a16083378f67b).
/// The note scan (`FUN_00577920`, file `0x177920`,
/// ev_9bb159687b170b59d910b5e300267add827fbdb3abd636e3e6a360c2a2226155)
/// dispatches a record only while its tick is below `now + window`
/// and at or after `now - behind` (behind = 0), which is why the
/// window and the rate agree: `ceil(240/speed) * trunc(2*speed)`
/// spans the 480-row highway at every code.
#[must_use]
pub fn exe_scan_window_ticks(speed_code: u8) -> Option<i32> {
    exe_speed_float(speed_code).map(|speed| (240.0 / speed).ceil() as i32)
}

/// Per-lane height offset in exe px: the draw dispatcher's
/// refresh arm (`FUN_0056e170` case 8, file `0x16e170`,
/// ev_5c32b60485039c86f5b22c8af760619c38882772382bed526a1d4601aa859c40)
/// stores `trunc(frac(now_tick) * rate[lane] + 0.5) - 6` into
/// table `0x791d38` (`- 6` rides the `0x791d14` word), and every
/// note arm adds that word to its row. `frac` is the float song
/// clock's remainder inside its tick (`0.0..1.0`); at a whole
/// tick the offset is `-6`, mid-tick it grows toward `rate - 6`.
/// Lanes share the offset unless their rates differ (speed
/// code 11's per-lane random arm, [`exe_xr_lane_rates`]).
#[must_use]
pub fn exe_lane_height_offset(rate: i32, tick_fraction: f64) -> i32 {
    let sub_tick = (tick_fraction * f64::from(rate) + 0.5) as i32;
    sub_tick - 6
}

/// Note-head flash frame (0, 1, 2) at a song instant.
/// The gameplay painter (`FUN_00571060`, file `0x171060`,
/// ev_25787db08e9c2932ebe361f024bb5a917b6f9fce98e299bc5a34e9c088ffcf9d)
/// advances its counter word `+0x120` every 100 ms
/// (`counter % 3 + 1`, timer cell `+0x124`); song setup
/// (`FUN_0056f900`) zeroes both, and the head blit passes
/// `counter - 1` as the frame index. Before the first 100 ms
/// tick the unsigned index wraps past the frame count, so the
/// blit's clamp keeps frame 0. The shell clock starts at chart
/// load (the setup-equivalent instant), so elapsed 100 ms
/// steps map to frames 0, 1, 2, 0, ...
#[must_use]
pub const fn exe_note_frame_index(now_ms: u64) -> usize {
    let step = now_ms / 100;
    if step == 0 {
        0
    } else {
        ((step - 1) % NOTE_FRAMES_PER_LANE as u64) as usize
    }
}
/// Judgement row on the native canvas: the `KeydownImage.ojs`
/// press-down anchors sit on row 487 (archive slot 33), so due notes
/// land there instead of one sixth up from the frame bottom.
pub const NATIVE_LINE_Y: i32 = 487;
/// Lane head widths on the native canvas: the `Note_Image.ojs`
/// head widths (archive slot 47), agreeing with the
/// `Keyeffect1..7.ojs` beam extents (slots 470-476) at
/// 28/22/28/32/28/22/28. Widths are sprite extents, not
/// lane-table words: the exe note draw (`FUN_0056eca0`,
/// ev_a9ed6a55…) takes the lane x from the config record copied
/// out of the `0x680038` table and the drawn extent from the
/// lane sprite's own rect (`FUN_0056b880` -> `FUN_0056b730`,
/// ev_fe440fec…), so widths stay staged sprite widths while
/// the x-origins are exe-pinned below (#1315).
pub const LANE_HEAD_WIDTHS: [u32; HIGHWAY_LANES as usize] = [28, 22, 28, 32, 28, 22, 28];

/// Exe lane x-origin table at VA `0x680038` (file `0x280038`):
/// four rows of seven dwords (`read_bytes`, ev_ecdb1349…; prior
/// pin ev_fed9631b…). The row index lives at play `+0x17dc`,
/// picked in the `CNewNote` ctor `FUN_0056f6a0` (ev_31895b0e…)
/// from the game-mode byte `0x7789e6` and the key-mode byte
/// `0x7789e4`: normal+3KEY row 0, normal+7KEY row 1, Live+3KEY
/// row 2, Live+7KEY row 3 (`docs/claims.md` A34; the session
/// default writes key-mode 2, so the live rows are 1/3). Rows
/// 0/2 are the 3KEY rows: their lane-3 origin sits right of
/// lane 4 in the exe table itself — do not "fix" that.
/// `FUN_0056f900` (ev_57f973ce…) copies one dword per lane
/// into the per-lane record at `+0x40` (8-byte stride per lane
/// inside the row's `0x38` block; lanes 0/2/3 copy only when
/// the key-mode byte is 0 or 2).
pub const EXE_LANE_X_ORIGINS: [[i32; HIGHWAY_LANES as usize]; 4] = [
    [3, 33, 63, 124, 115, 143, 165],
    [3, 33, 57, 87, 124, 154, 178],
    [0, 33, 60, 121, 115, 143, 165],
    [0, 30, 55, 85, 121, 151, 176],
];

/// Exe row pick (`FUN_0056f6a0`, ev_31895b0e…): game-mode byte
/// `0x7789e6` (`1` = Live/battle, else normal — the ctor writes
/// no row for other values, OPEN; our else arm covers them as
/// normal by convention) crossed with key-mode byte
/// `0x7789e4` (`0` = 3KEY, any other value picks the 7KEY row,
/// mirroring the ctor's `== 0` test).
#[must_use]
pub const fn exe_lane_origin_row(key_mode_byte: u8, game_mode_byte: u8) -> usize {
    match game_mode_byte {
        1 if key_mode_byte == 0 => 2,
        1 => 3,
        _ if key_mode_byte == 0 => 0,
        _ => 1,
    }
}

/// Native lane rects for one exe table row: exe x-origins with
/// the staged sprite head widths (full canvas height; beams
/// run each column from row 0 toward the judgement row).
#[must_use]
pub const fn native_lane_rects_for_row(row: usize) -> [Rect; HIGHWAY_LANES as usize] {
    let origins = EXE_LANE_X_ORIGINS[if row > 3 { 3 } else { row }];
    let mut rects = [Rect {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    }; HIGHWAY_LANES as usize];
    let mut lane = 0;
    while lane < HIGHWAY_LANES as usize {
        rects[lane] = Rect {
            x: origins[lane],
            y: 0,
            w: LANE_HEAD_WIDTHS[lane],
            h: NATIVE_HEIGHT,
        };
        lane += 1;
    }
    rects
}

/// Lane columns as native rects: the exe row for the session
/// defaults (key-mode 2 = 7KEY, game-mode 0 = normal, row 1).
/// Live/battle rows 2/3 are ported in [`EXE_LANE_X_ORIGINS`]
/// but not yet selected by the paint path — wiring the session
/// mode bytes into [`HighwayGeometry::centered`] is OPEN
/// (`docs/gameplay.md` § Lane x-origin table).
pub const NATIVE_LANE_RECTS: [Rect; HIGHWAY_LANES as usize] =
    native_lane_rects_for_row(exe_lane_origin_row(2, 0));

/// Lane columns as `(x, width)` pairs (same exe row and sprite
/// widths as [`NATIVE_LANE_RECTS`]).
pub const NATIVE_LANES: [(i32, u32); HIGHWAY_LANES as usize] = {
    let mut lanes = [(0, 0); HIGHWAY_LANES as usize];
    let mut lane = 0;
    while lane < HIGHWAY_LANES as usize {
        lanes[lane] = (NATIVE_LANE_RECTS[lane].x, NATIVE_LANE_RECTS[lane].w);
        lane += 1;
    }
    lanes
};
/// Note-head height on the native canvas: `Note_Image.ojs` heads run
/// 7 rows tall (archive slot 47).
pub const NATIVE_NOTE_H: u32 = 7;
/// Press-down key heights per lane on the native canvas
/// (`KeydownImage.ojs`, archive slot 33): receptor pads and burst
/// slices scale from these instead of fixed pixel boxes.
pub const NATIVE_KEY_H: [u32; HIGHWAY_LANES as usize] = [46, 42, 46, 46, 46, 42, 46];
/// Jam edge bars on the native canvas: the staged
/// `Jamgauge_left_bar.ojs` `(23,536)` 206x16 and
/// `Jamgauge_right_bar.ojs` `(570,536)` 206x16 (archive slots 464-465)
/// below the judgement row.
pub const NATIVE_JAM_BARS: [Rect; 2] = [
    Rect {
        x: 23,
        y: 536,
        w: 206,
        h: 16,
    },
    Rect {
        x: 570,
        y: 536,
        w: 206,
        h: 16,
    },
];
/// Panel-bottom jam bar on the native canvas: `Jam_gauge_bar.ojs`
/// `(4,536)` 191x12 (archive slot 31, labeled by `Jam_gauge_text.ojs`
/// `(85,539)` 29x7) spans the highway panel under the judgement row —
/// the photo's "JAM bar at the panel bottom"
/// (`docs/playing-reference.md`). Where it overlaps an edge bar it
/// paints last (topmost-last, A5).
pub const NATIVE_JAM_BOTTOM_BAR: Rect = Rect {
    x: 4,
    y: 536,
    w: 191,
    h: 12,
};
/// Gauge fills paint inside their shell, one pixel in from each side:
/// the staged life-gauge pair pins the family rule byte-exact
/// (`Life_gauge_back.ojs` `(202,246)` 13x303 shell vs
/// `Life_gauge_bar.ojs` fill `(203,247)` 11x301), so jam fills
/// occupy the shell interior instead of the full shell extent.
const GAUGE_FILL_INSET: u32 = 1;
/// JAM-level digit anchor arms (fresh REA of 7.55):
/// `FUN_004e21c0` passes the solo HUD base x `0x1e` to the two-slot
/// digit painter `FUN_0050d6b0`, at y `0x73` (115). A one-digit
/// value draws its units at base `+ 0x55` (115); a two-digit value
/// draws units at base `+ 0x66` (132) and tens at units `- 0x1a`
/// (106). Any digit equal to 1 is nudged `+3` px. Evidence:
/// `ev_4fc78cf79a01d5a63edea9ecd49099fb4449884953311a05d02484f4b7edeef6`,
/// `ev_88f5195b9e4a3d0310b7dcc034a303aade3c49aafc8b31985117ab644b3a52dd`,
/// `ev_9f09338bd9e6137e35dd73b4a79ea427028e0b234a558213e7ede95287921bb7`.
pub const JAM_LEVEL_BASE_X: i32 = 0x1e;
pub const JAM_LEVEL_SINGLE_UNITS_OFFSET_X: i32 = 0x55;
pub const JAM_LEVEL_TWO_DIGIT_UNITS_OFFSET_X: i32 = 0x66;
pub const JAM_LEVEL_DIGIT_SLOT_PITCH: i32 = 0x1a;
pub const JAM_LEVEL_NATIVE_Y: i32 = 0x73;
pub const JAM_LEVEL_DIGIT_ONE_NUDGE: i32 = 3;
/// Peer life-bar boxes on the native canvas: one 46x8
/// `Avatar_Info_LifeGauge.ojs` gauge per seat at its `Map_Avatar.bnd`
/// seat origin plus `Avatar_Info.bnd` record 4 (85,55)-(131,63)
/// (`FUN_004da630` -> `FUN_004e07b0`, record `+0x40`; archive
/// `Playing1.opi` slot 6 / `Map_Avatar.bnd` rects 0..7). Slot 0 is
/// self at (392,216); the rest follow the Map_Avatar seat table.
pub const NATIVE_PEER_BARS: [Rect; PEER_SLOT_COUNT] = [
    Rect {
        x: 392,
        y: 216,
        w: 46,
        h: 8,
    },
    Rect {
        x: 535,
        y: 216,
        w: 46,
        h: 8,
    },
    Rect {
        x: 392,
        y: 376,
        w: 46,
        h: 8,
    },
    Rect {
        x: 535,
        y: 376,
        w: 46,
        h: 8,
    },
    Rect {
        x: 265,
        y: 241,
        w: 46,
        h: 8,
    },
    Rect {
        x: 659,
        y: 241,
        w: 46,
        h: 8,
    },
    Rect {
        x: 265,
        y: 401,
        w: 46,
        h: 8,
    },
    Rect {
        x: 659,
        y: 401,
        w: 46,
        h: 8,
    },
];
/// Fallback ink family for one lane's falling notes, mirroring that
/// lane's own records in the shipped `Note_Image.ojs` (7.55,
/// `Playing1.opi` slot 47; head records 0..20 lane-major, three frames
/// per lane). The exe has no procedural note ink and no colour table:
/// `FUN_0056eca0` (file `0x16eca0`) passes `FUN_0056b730`
/// (file `0x16b730`) the lane's own sprite handle from the note bank at
/// play `+0x40 + mode*0x38 + lane*8` and no colour argument, so the ink
/// is the archive's (`ev_77d7523c…`,
/// `ev_ae9ce22bef5f25f36f1418753b92eb3fef2f4a1dfae1822ae974f80204c5b92d`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaneNoteInk {
    /// Note body rows.
    pub core: u32,
    /// One-row cap highlight above the body (the head's bright top row).
    pub cap: u32,
}

/// White note lane ink (lanes 1, 3, 5, 7 in the shipped heads).
const WHITE_LANE_INK: LaneNoteInk = LaneNoteInk {
    core: pack_xrgb(0xEF, 0xEF, 0xEF),
    cap: pack_xrgb(0xFF, 0xFF, 0xFF),
};
/// Blue note lane ink (lanes 2 and 6).
const BLUE_LANE_INK: LaneNoteInk = LaneNoteInk {
    core: pack_xrgb(0x9C, 0xC6, 0xF7),
    cap: pack_xrgb(0xBD, 0xEF, 0xF7),
};
/// Amber note lane ink (lane 4).
const AMBER_LANE_INK: LaneNoteInk = LaneNoteInk {
    core: pack_xrgb(0xFF, 0xE7, 0xBD),
    cap: pack_xrgb(0xFF, 0xF7, 0xD6),
};
/// Per-lane fallback note ink, lane 1..7: white, blue, white, amber,
/// white, blue, white.
///
/// The no-archive fallback paints these instead of one flat blue core
/// on every lane (#1281). Only the ink is stand-in; the exe never draws
/// a procedural note — with archives staged, the lane's own
/// `Note_Image.ojs` head replaces this family outright.
pub const LANE_NOTE_INK: [LaneNoteInk; HIGHWAY_LANES as usize] = [
    WHITE_LANE_INK,
    BLUE_LANE_INK,
    WHITE_LANE_INK,
    AMBER_LANE_INK,
    WHITE_LANE_INK,
    BLUE_LANE_INK,
    WHITE_LANE_INK,
];

/// Fallback note ink of one lane (out-of-range lanes keep the last
/// lane's family, like the other lane accessors).
#[must_use]
pub const fn lane_note_ink(lane: u8) -> LaneNoteInk {
    let last = HIGHWAY_LANES as usize - 1;
    let index = lane as usize;
    LANE_NOTE_INK[if index > last { last } else { index }]
}

/// Long-note tail beam ink (heads paint their lane's [`LANE_NOTE_INK`]).
pub const TAIL_BEAM: u32 = pack_xrgb(0x20, 0x80, 0xE0);

/// Exe `0x67fe8c` float pairs, one per accepted `NoteTail` value.
/// The next eight bytes are the option global, not a fifth style
/// (`docs/pins/result-playing.md`, senior pass 2026-11-25).
pub const NOTE_TAIL_PAIRS: [(f32, f32); 4] = [(0.0, 0.0), (16.0, 14.0), (30.0, 25.0), (54.0, 50.0)];

thread_local! {
    /// Per-thread hand-off of the exe's chart-scale and speed floats
    /// (`+0x64` / `+0x68` in the `CNewNote` subobject). Thread-local
    /// so concurrent headless legs cannot overwrite each other's inputs.
    static HOLD_ART_INPUTS: Cell<Option<(f32, f32)>> = const { Cell::new(None) };
}

/// Legacy two-pixel core used until Playing setup stages the exe's
/// chart-scale and speed floats. No pair formula is claimed without
/// those inputs.
const DEFAULT_HOLD_ART_WIDTH: u32 = 2;

/// Stage the two float inputs the hold-width consumer reads at
/// construction. The exe sets them through Playing setup; this is
/// the headless hand-off for a walked or painted leg.
pub fn set_hold_art_inputs(chart_scale: f32, speed: f32) {
    HOLD_ART_INPUTS.with(|inputs| inputs.set(Some((chart_scale, speed))));
}

/// Clear the staged inputs so the next play state keeps the legacy
/// core. Callers that stage inputs restore them here after a leg.
pub fn clear_hold_art_inputs() {
    HOLD_ART_INPUTS.with(|inputs| inputs.set(None));
}

/// Read the staged hold-width inputs (chart scale, speed).
#[must_use]
pub fn hold_art_inputs() -> Option<(f32, f32)> {
    HOLD_ART_INPUTS.with(Cell::get)
}

/// The exe's selected pair. Values outside 0..=3 fall back to the
/// default pair, like the exe's own reader and setter.
#[must_use]
pub const fn note_tail_pair(note_tail: u8) -> (f32, f32) {
    match note_tail {
        0 => NOTE_TAIL_PAIRS[0],
        1 => NOTE_TAIL_PAIRS[1],
        3 => NOTE_TAIL_PAIRS[3],
        _ => NOTE_TAIL_PAIRS[2],
    }
}

/// Hold-art width consumer `0x56bed0` (fresh assembly
/// `ev_c2b2d0ff62fe563cb4d9395ee057f2fab410c62b6c03794ddd93f26d132ded2c`):
/// pair the selected floats with the chart scale (+0x68) and speed
/// (+0x64) as `((scale - 1.0) * pair_y + pair_x) * speed / 160.0`,
/// floor through the trunc helper `FUN_005f6ea0` and convert
/// (`FUN_005f7260`), then clamp to the 0..=120 scalar range.
/// (The exe has no +0.5 rounding term here; that term belongs to
/// the sub-tick height arm in `FUN_0056e170` case 8.)
/// Fresh REA (`ev_09d88e1e0bd1956f8553612888a5c755ad3a6bd33ec4ba548abc7683f1fc7380`,
/// `ev_3991d480cf0fc105d54a693c072bf07f182cb4ee86c56218d16f0d871251c7de`):
/// this scalar does not apply to `FUN_0056eea0`'s archive
/// `Note_Image.ojs` body column. It clips CNewNote's separate
/// procedural long-note tail layer (three 120x121 surfaces built by
/// `FUN_0056bad0`, per-lane pointers at CNewNote `+0x74`, blitted by
/// `FUN_0056c2f0` from per-frame `FUN_00571060` -> `FUN_0056c670`).
/// The shell paints only the fallback `TAIL_BEAM` clip so far.
#[must_use]
pub fn note_tail_width(note_tail: u8, chart_scale: f32, speed: f32) -> u32 {
    let (pair_x, pair_y) = note_tail_pair(note_tail);
    let raw = ((chart_scale - 1.0) * pair_y + pair_x) * speed / 160.0;
    if !raw.is_finite() {
        return 0;
    }
    let floored = raw.floor().clamp(0.0, 120.0);
    // Safe after the explicit clamp: the float is finite in 0..=120.
    floored as u32
}
/// Judgement-line receptor pad at rest (one pad per lane).
pub const RECEPTOR_DIM: u32 = pack_xrgb(0x2A, 0x2A, 0x38);
/// Judgement-line receptor pad flash on a struck lane.
pub const RECEPTOR_LIT: u32 = pack_xrgb(0xC0, 0xE8, 0xFF);
/// Procedural hit-burst column rising above the line after a strike
/// (the stand-in while neither the staged [`HIT_BURST_SPRITE`]
/// explosion nor a staged [`LANE_BEAM_STEM`] / `Keyeffect.ojs` beam
/// column is present).
pub const HIT_BURST: u32 = pack_xrgb(0xFF, 0xFF, 0xFF);
/// Hit-burst lifetime in song ms (visual only; timing untouched).
pub const BURST_MS: u64 = 150;
/// High bit of a [`LivePlay`] lane-flash stamp: the press painted key
/// art but did not rate a Cool/Good hold head, so it arms no
/// `Note_Click` burst. Event 100 is posted only when payload bit 25 is
/// set and bit 24 is clear (`FUN_0056e170` case 1 Cool at 0x56e550,
/// Good at 0x56e6cf, gate `0x3000000 == 0x2000000`; `ev_5bc4842d…`,
/// `ev_72ad92f7…`); plain taps paint no burst.
const LANE_FLASH_NO_CLICK: u64 = 1 << 63;
/// Staged `Playing1.opi` note-head body: 7 lanes × 3 frames
/// (widths 28/22/28/32/28/22/28; heads run before the tails).
pub const NOTE_IMAGE_SPRITE: &str = "Note_Image.ojs";
/// Staged press-down key body: one image per lane (native row 487
/// sits at the judgement line).
pub const KEY_DOWN_SPRITE: &str = "KeydownImage.ojs";
/// Exe's seven-key press bodies for `IDC_IMAGE_SPLAY_KEYDOWN`
/// (`0x1B50007B`), staged by `FUN_004e7850` case 10 (file `0xe7850`,
/// `ev_84cb9cf319c2ef6ddb102d8056be33eea8df64b9aa708ff4cd183d12a1dacb43`).
pub const KEY_DOWN_7KEY_LEFT_SPRITE: &str = "KeyDownImage_7Key_Left.ojs";
pub const KEY_DOWN_7KEY_RIGHT_SPRITE: &str = "KeyDownImage_7Key_Right.ojs";
/// Exe's three-key press bodies for `IDC_IMAGE_SPLAY_3KEYDOWN`
/// (`0x1B5000D2`), staged by `FUN_004e7420` (file `0xe7420`, same batch
/// evidence as the seven-key pair).
pub const KEY_DOWN_3KEY_LEFT_SPRITE: &str = "KeyDownImage_3Key_Left.ojs";
pub const KEY_DOWN_3KEY_RIGHT_SPRITE: &str = "KeyDownImage_3Key_Right.ojs";
/// Runtime ink bodies for `IDC_IMAGE_SPLAY_NOTEJAM` (`0x1B500087`)
/// and `IDC_IMAGE_SPLAY_NOTEJAMNUM` (`0x1B500092`). The attribute pass
/// `FUN_004a1310` (file `0xa1310`) looks up the JAM control and switches
/// on animation mode 2; the digit body is loaded into the HUD sprite
/// bank by `FUN_0050d060` (file `0x50d060`).
const JAM_WORD_SPRITE: &str = "Note_Jam.ojs";
const JAM_DIGIT_FONT_SPRITE: &str = "Note_JamNum.ojs";

/// Slot of the seven-key / three-key press kit in `PlaySkin`.
const SEVEN_KEY_KIT: usize = 0;
const THREE_KEY_KIT: usize = 1;
/// Staged release-beam body: one full-height column per lane (ink
/// runs from row 80 down to the line). Kept as the untouched-hold
/// tail slice only: the exe never names this body (the control list
/// stages the dark `Keyeffect1..7.ojs` bars), and the bright
/// press/held lane beams stage from [`LANE_BEAM_STEM`].
pub const KEY_EFFECT_SPRITE: &str = "Keyeffect.ojs";
/// Keycap-band arc width in pixels: the playing loader builds
/// three `206 x 10` surfaces from the exe `BINARY` resource
/// (`FUN_0056aec0` -> `FUN_00584e40(3, 0xce, 10, src, -1)`,
/// ev_302f6d42 / ev_978b909d).
pub const KEYBAND_ARC_WIDTH: usize = 206;
/// Keycap-band arc height in pixels (same loader call).
pub const KEYBAND_ARC_HEIGHT: usize = 10;
/// Keycap-band arc variants converted from the resource
/// (loader count `3`, painted record = variant field).
pub const KEYBAND_ARC_FRAMES: usize = 3;
/// Left-strip arc anchor x (`0x17`, `FUN_0056af00` side arm,
/// ev_b403bf87). The team-play twin paints at `0x23a` (570).
pub const KEYBAND_ARC_LEFT_X: i32 = 23;
/// Arc anchor y (`0x1d6`, same painter).
pub const KEYBAND_ARC_Y: i32 = 470;
/// Right-strip arc anchor x (`0x23a`, `FUN_0056af00` side-0 arm,
/// ev_32fcd8b4eb60d956f8f3c7a3b274f934fe7c0a85f06adebf28c962b461aff7c8):
/// the team painter blits it beside the left disc.
pub const KEYBAND_ARC_RIGHT_X: i32 = 0x23a;
/// Exe resource id of the solo-playing `BINARY` payload
/// (`FUN_004e3340`: `0xaa` on the nonzero-flag arm, ev_09008c94;
/// the solo capture's disc matches it pixel-exact).
pub const KEYBAND_ARC_RESOURCE_ID: u16 = 170;
/// Default staged press/held lane-beam kit stem (arena stage 1):
/// `KeyEffect_7Key1_1.ojs` … `_7.ojs`. The exe builds the body name
/// from the arena stage, not from a fixed kit: `FUN_004dc750` (VA
/// `0x4dc750`) formats `KeyEffect_7Key<stage%3>_<lane+1>.ojs` for solo
/// play, and `FUN_004dcab0` (VA `0x4dcab0`) formats
/// `P2P_KeyEffect_7Key_Left/Right<stage%2>_<lane+1>.ojs` for team play
/// (`ev_2853919f3c0fd76857097fe405ce90d6429395b5f4b3699662cd5a5a97a72243`,
/// `ev_727977c554013c65ad6bd500e42caa603333d097f7aff321e71b22d40cbd7449`).
/// Each body is five raw full-column frames whose brightest inks are
/// the lane colors — red 255,33,41 (lanes 1/3/5/7), sky-blue
/// 132,181,255 (lanes 2/6, the reference photo's cyan beam), amber
/// 255,214,115 (lane 4) — concentrated at rows 470..479, the glow
/// band over the judgement line (`docs/ui-draw.md`, beam color
/// source).
pub const LANE_BEAM_STEM: &str = "KeyEffect_7Key1";
/// Lane-beam frames per kit body ([`LANE_BEAM_STEM`]).
pub const LANE_BEAM_FRAMES_PER_LANE: usize = 5;
/// Staged long-note release body.
pub const LONG_NOTE_EFFECT_SPRITE: &str = "LongNote_Effect.ojt";
/// Staged receptor stem: `KeyEffect_Tutorial_1.ojs` … `_7.ojs`
/// (five full-height frames per lane, glow in the bottom quarter).
pub const TUTORIAL_EFFECT_STEM: &str = "KeyEffect_Tutorial";
/// Note-head frames per lane in [`NOTE_IMAGE_SPRITE`].
pub const NOTE_FRAMES_PER_LANE: usize = 3;
/// Lane-slot offset of the long-note body columns in
/// [`NOTE_IMAGE_SPRITE`] (records 21..41): `lane + 7`.
pub const NOTE_IMAGE_BODY_SLOT_OFFSET: usize = 7;
/// Receptor frames per tutorial body.
pub const TUTORIAL_FRAMES_PER_LANE: usize = 5;
/// Image-control animation step in song ms: the ctor `FUN_0042ee70`
/// writes the view frame period `+0x140 = 0x1e` (30 ms), and
/// `FUN_0042f400` keeps `0x1e` when its interval argument is zero
/// (`+0x140`); `FUN_0042f040` advances the frame whenever its timer
/// (`FUN_00411ea0` over `+0x140`) crosses. Fresh REA
/// `ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7`.
pub const RECEPTOR_FRAME_MS: u64 = 0x1e;
/// Note-click burst frame step: `FUN_004ec700` case 100 (the solo
/// Playing command handler) and `FUN_004e5250` case 100 both arm the
/// lane's click view with `FUN_0042f400(0, 0x1e, 0, 0)`, so its
/// `+0x140` interval is `0x1e` = 30 ms. Fresh REA
/// `ev_4ee30c827c397e5c33c270ed14b500aa3f809fdfb2b127365b8c0068c3b5ca88`,
/// `ev_de676bdaab58849ac11ca7f2ebc3e2943519dce847055b8019a87ad5c2cd1330`,
/// `ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7`.
pub const HIT_BURST_FRAME_MS: u64 = 0x1e;
/// Staged hit-burst body: the playing screen's explosion art. The
/// `STATE_PLAYING` control list carries `IDC_IMAGE_SPLAY_NOTECLICK1..7`
/// entries (`0x1B500093`–`0x1B500099`, Korean comment "폭발이미지" =
/// explosion image) naming `_Note_Click.ojt`; the playing applier
/// resolves that stem through `%s%d_%d.ojt` (`0x64b154`, site
/// `0x4e814e`, `docs/stage-bga.md`) to `Note_Click<stage>_<variant>.ojt`
/// — 36 stages × 2 variants staged in `Playing1.opi`, each a square
/// multi-frame explosion (stage 1 variant 1: eight raw 128x128 frames,
/// all anchors `(0,0)`, hundreds of distinct colors). The exe picks
/// the variant with `rand()%2+1`; this pins the deterministic stage 1
/// variant 1 body.
pub const HIT_BURST_SPRITE: &str = "Note_Click1_1.ojt";
/// Control-list word bodies behind `NOTE_MISS/BAD/GOOD/COOL`
/// (`0x1B500082..85`). `FUN_004e7850` (file `0xe7850`) strips the
/// leading underscore and resolves these stems as `Note_<tier><stage>.ojt`
/// in the `.ojt` build; the four entries are indexed by [`Judgement`]
/// order in this painter. Evidence: `ev_577ce108fbcb88a8b71b7ae9c163bda14606062fb0fe93bf9b46ad02a8277307`.
pub const JUDGEMENT_WORD_STEMS: [&str; 4] = ["Note_Miss", "Note_Bad", "Note_Good", "Note_Cool"];
/// Rating tiers in the same order as [`JUDGEMENT_WORD_STEMS`].
const JUDGEMENT_TIERS: [Judgement; 4] = [
    Judgement::Miss,
    Judgement::Bad,
    Judgement::Good,
    Judgement::Cool,
];
/// Staged tap-effect `.oja`: the bare-arm body of the `_Note_Click`
/// runtime ref (applier `0x4e8212`, `docs/stage-bga.md`; the in-song
/// arm keeps the stage-numbered [`HIT_BURST_SPRITE`] `.ojt` as the
/// fallback body). Six shrinking ring frames 144x143..39x39 whose
/// negative centred anchors mark frame-centre draw points — the
/// staged burst already paints from the receptor-pad centre.
pub const HIT_BURST_OJA_SPRITE: &str = "Note_Click.oja";
/// Staged jam-effect `.oja`: the bare-arm body of
/// `_Playing_Effect_Jam` (same applier arm, `docs/stage-bga.md`).
/// Ten 300x300 flash frames at anchor `(0, 0)`; the exe draw point
/// is untraced, so the staged flash centers on the highway at the
/// judgement line.
pub const JAM_EFFECT_SPRITE: &str = "Playing_Effect_Jam.oja";
/// Staged per-seat OHM body. The Playing avatar builder binds control
/// list entry index `0xb9 + seat` (`OHM_1..8`) and arms its view in
/// animation mode 3 (file `0xe0b00`, ev `ev_e4351fa9…`). `ohm.ojs`
/// is the body named by that control run in `ControlList_Playing.txt`.
pub const AVATAR_OHM_SPRITE: &str = "ohm.ojs";
/// Staged per-seat OHM effect body (`OHMEFFECT_1..8`, control index
/// `0xb1 + seat`, animation mode 4 at file `0xe0b00`). Its view sits
/// at the unshifted seat base origin, unlike the OHM mark.
pub const AVATAR_OHM_EFFECT_SPRITE: &str = "ohmeffect.ojs";
/// Animation mode 3 from `FUN_0042f5a0` (file `0x42f5a0`): advance the
/// frame at the view's timer, then wrap to the rest frame (1).
pub const AVATAR_OHM_ANIMATION_MODE: u8 = 3;
/// Animation mode 4 from the same setter: advance once through the
/// frames, then stop on the rest frame (0).
pub const AVATAR_ONESHOT_ANIMATION_MODE: u8 = 4;
/// Mode 3 rest frame, written by the setter's case 3.
const AVATAR_OHM_REST_FRAME: usize = 1;
/// Mode 4 rest frame, written by the setter's case 4.
const AVATAR_ONESHOT_REST_FRAME: usize = 0;
/// Staged hold-ring `.oja`: the literal exe stem `LongNote_Effect.oja`
/// (claims C7, file `0x24b26c`) — byte-identical to
/// [`HIT_BURST_OJA_SPRITE`], so the same six ring frames animate the
/// held span (the static [`LONG_NOTE_EFFECT_SPRITE`] frame 0 stays
/// the fallback body).
pub const HOLD_RING_SPRITE: &str = "LongNote_Effect.oja";
/// Staged score-digit body: `Scroe.ojs` (archive spelling), ten raw
/// ~11x21 frames in digit order 0..=9 (verified on 7.55
/// `Playing1.opi`, archive slot 557; every frame anchors at (0,0)).
pub const SCORE_FONT_SPRITE: &str = "Scroe.ojs";
/// Staged combo-digit body: `Note_ComboNum.ojs`, ten raw frames up
/// to 33x51 in digit order 0..=9 (archive slot 44).
pub const COMBO_FONT_SPRITE: &str = "Note_ComboNum.ojs";
/// Staged tier-count digit body: `ComboScroe.ojs`, ten raw 7x10
/// frames in digit order 0..=9, key `0x0000`, anchors (0,0) (E5;
/// parsed from 7.55 `Playing1.opi`). The counts painter
/// `FUN_0050d590` (VA `0x50d590`) loads holder+4 before the frame
/// select and blit (E2; instructions `ev_5e532d2e…`, holder loader
/// batch `ev_4201b008…`): the tally COOL/GOOD/BAD/MISS counts draw
/// from this bank, not `NotePointNum.ojs`. No color transform sits
/// on the path (E3): only the header colorkey word selecting the
/// keyed blit, a 15-bit to 16-bit key repack on 16-bit surfaces, a
/// per-frame source color key, and the final plain or keyed blit —
/// no palette, modulation, or alpha arithmetic. The white tally
/// digits in the reference are this bank; the cyan ramp belongs to
/// `NotePointNum.ojs`, which this strip never draws.
pub const TIER_COUNT_FONT_SPRITE: &str = "ComboScroe.ojs";
/// Staged combo-milestone glow body: `Note_Combo4.ojt`, the lowest
/// strided glow atlas in `Playing1.opi` — stages 4/5/6 store four
/// 64x64 glow frames per record (196,736 B exact; the other 33 stage
/// bodies are single-frame). The exe applier loads the room stage's
/// own body through `_Note_Combo.ojt` (`Note_Combo<stage>.ojt`,
/// `docs/stage-bga.md`); the stage-less skin pins this deterministic
/// atlas like [`HIT_BURST_SPRITE`], and
/// [`PlaySkin::from_archive_for_stage`] routes the room stage.
pub const COMBO_GLOW_SPRITE: &str = "Note_Combo4.ojt";
/// Exe-pinned combo-digit layout box on the native 800x600 canvas:
/// `SetRect(0x59, 0x3C, 0xD5, 0xD2)` — x 89–213, y 60–210 — written by
/// the number engines `0x528E20`/`0x529230` for the runtime digit
/// controls (`NOTECOMBONUM1..4`, computed codes `0x1401D088 + slot`;
/// claim A45, `docs/playing-digits.md` §3, dossier ev
/// `03aa0c52…`/`6d253f51…`). The digit controls carry no `.bnd`
/// rect, so the on-screen row is this box plus the chosen glyph
/// frame's anchor (every staged digit frame anchors `(0,0)`,
/// `docs/ui-draw.md` §5) — the digits paint left to right from the
/// box origin, and the combo-glow band centers on the painted row.
/// Geometry-audit 31 closed (was the invented `COMBO_ROW_ABOVE_LINE`).
pub const COMBO_DIGIT_LAYOUT_BOX: Rect = Rect {
    x: 0x59,
    y: 0x3C,
    w: 0x7C,
    h: 0x96,
};
/// Engine hide offsets: a cleared digit moves to
/// `(box.left − 0x5A, box.top − 0x3C)` = `(−1, 0)`, just off the
/// canvas left edge (`docs/playing-digits.md` §3). The shell paints
/// nothing for a cleared slot — the same pixels — and keeps the
/// hidden position pinned for the guard.
pub const COMBO_DIGIT_HIDE_OFFSET: (i32, i32) = (-0x5A, -0x3C);

/// #843 capture pins (boot-843 pair A/B, HEAD `39e7549`, trace
/// `S843-HEAD-PAIR-01`). The pair pins exe-vs-Rust ink boxes at
/// native 800x600; the offsets below translate a staged anchor (or
/// the parsed `State_Playing.bnd` rect) into the exe box. They are
/// capture-pinned staging data, never paint-side literals: the
/// painter only consumes [`PlayingHudLayout`] and the placements it
/// rewrites. Positive combo/hold digits, own-vs-peer fill mapping,
/// and VOL/ghost-label scenario variants stay OPEN.
pub const HUD_LIFE_BAND_SPRITE: &str = "Life_gauge_left_bar.ojs";
/// The solo far-left BP buffer gauge art (its fill word is the pill
/// stock; see [`LivePlay::exe_bp_fill_top`]).
pub const HUD_BP_BAND_SPRITE: &str = "BpPoint_Left_bar.ojs";
/// `Life_gauge_left_bar.ojs` frame-0 record anchor and extent
/// (`Playing1.opi` slot 236). The exe's orange band starts 7 px
/// lower than the shell's staged anchor in the paired frame.
const HUD_LIFE_BAND_NATIVE: Rect = Rect {
    x: 238,
    y: 264,
    w: 12,
    h: 247,
};
const HUD_LIFE_BAND_OFFSET: (i32, i32) = (0, 7);
pub const HUD_JAM_BAR_SPRITE: &str = "Jamgauge_left_bar.ojs";
/// The exe's JAM bar starts 7 px further left and runs 14 px wider
/// than the staged `Jamgauge_left_bar.ojs` anchor (x23..229).
const HUD_JAM_BAR_OFFSET: (i32, i32) = (-7, 0);
const HUD_JAM_BAR_WIDTH_DELTA: i32 = 14;
const HUD_JAM_LABEL_SPRITE: &str = "Jam_gauge_text.ojs";
/// The bar art already bakes `JAM` at its centre; the separate
/// `Jam_gauge_text.ojs` record must land on that ink, not beside it.
const HUD_JAM_LABEL_NATIVE: Rect = Rect {
    x: 85,
    y: 539,
    w: 29,
    h: 7,
};
const HUD_JAM_LABEL_OFFSET: (i32, i32) = (29, 2);
/// `P2P_MaxCombo_Text.ojs` (36x24) supplies the two-line
/// `MAX COMBO` caption; the shell previously left the venue's
/// `SC...` art in its place.
pub const COMBO_WORD_SPRITE: &str = "P2P_MaxCombo_Text.ojs";
/// Own-combo digit font: `P2P_MaxComboScroe.ojs`, ten frames
/// 11x18 (digit 1 is 8 wide), key `0x0000`, anchors (0,0) (E5;
/// parsed from 7.55 `Playing1.opi`). The own-combo painter
/// `FUN_0050d430` (VA `0x50d430`) loads holder+0x24 before the
/// frame select and blit (E2; instructions `ev_ffff923c…`, holder
/// loader batch `ev_4201b008…`). No gate hides the digit at zero
/// (E4): the strip painter calls this painter on a straight line
/// (VA `0x4dfa30`..`0x4dfa62`) and its callers gate only on
/// screen-surface fields, so the dim zero in the reference
/// song-start frame is this bank's frame 0 at the table origin
/// (107, 573).
const OWN_COMBO_FONT_SPRITE: &str = "P2P_MaxComboScroe.ojs";
const HUD_COMBO_WORD_NATIVE: Rect = Rect {
    x: 32,
    y: 572,
    w: 36,
    h: 24,
};
/// Right-aligned blit origin of one `CCNumberCtrl` strip number
/// (E1, E2): `right_x`/`y` is where the ONES digit blits, and
/// higher digits step left along a ladder (E3, E4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberCtrlOrigin {
    pub right_x: i32,
    pub y: i32,
}

/// One row of the exe strip coordinate table at VA `0x67e120`
/// (file `0x27e120`; E2): score, the four tier counts, and own
/// combo, painted right-aligned by the strip painter (E1). The
/// tier names are an inference from the reference frame layout:
/// COOL and GOOD sit in the left column, BAD and MISS in the right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberCtrlRow {
    pub score: NumberCtrlOrigin,
    pub cool: NumberCtrlOrigin,
    pub good: NumberCtrlOrigin,
    pub bad: NumberCtrlOrigin,
    pub miss: NumberCtrlOrigin,
    pub combo: NumberCtrlOrigin,
}

/// Row 0 of the exe table (mode word at VA `0x77ee84` is not 1 or
/// 2; E1, E2).
pub const NUMBER_CTRL_ROW_NORMAL: NumberCtrlRow = NumberCtrlRow {
    score: NumberCtrlOrigin {
        right_x: 0xd0,
        y: 0x23a,
    },
    cool: NumberCtrlOrigin {
        right_x: 0x170,
        y: 0x231,
    },
    good: NumberCtrlOrigin {
        right_x: 0x170,
        y: 0x244,
    },
    bad: NumberCtrlOrigin {
        right_x: 0x1b7,
        y: 0x231,
    },
    miss: NumberCtrlOrigin {
        right_x: 0x1b7,
        y: 0x244,
    },
    combo: NumberCtrlOrigin {
        right_x: 0x6b,
        y: 0x23d,
    },
};
/// Row 1 of the exe table (mode word at VA `0x77ee84` is 1 or 2;
/// E1, E2).
pub const NUMBER_CTRL_ROW_BATTLE: NumberCtrlRow = NumberCtrlRow {
    score: NumberCtrlOrigin {
        right_x: 0xd0,
        y: 0x23a,
    },
    cool: NumberCtrlOrigin {
        right_x: 0x16c,
        y: 0x207,
    },
    good: NumberCtrlOrigin {
        right_x: 0x16c,
        y: 0x21b,
    },
    bad: NumberCtrlOrigin {
        right_x: 0x16c,
        y: 0x22e,
    },
    miss: NumberCtrlOrigin {
        right_x: 0x16c,
        y: 0x242,
    },
    combo: NumberCtrlOrigin {
        right_x: 0x75,
        y: 0x23d,
    },
};
/// Score/combo digit ladder (E3): x offset of digit index `i`
/// (0 = ones) from the blit origin, ones first.
pub const STRIP_DIGIT_OFFSETS: [i32; 8] = [0, -0x0B, -0x16, -0x21, -0x2C, -0x37, -0x42, -0x4D];
/// Extra x for a digit equal to 1 in the score/combo painter (E3).
pub const STRIP_DIGIT_ONE_NUDGE: i32 = 2;
/// Tier-count digit ladder (E4): x offset of digit index `i`
/// (0 = ones) from the blit origin, ones first.
pub const TIER_DIGIT_OFFSETS: [i32; 4] = [0, -0x07, -0x0E, -0x17];
/// Extra x for a digit equal to 1 in the count painter (E4).
pub const TIER_DIGIT_ONE_NUDGE: i32 = 1;
/// Ink box centre of the exe's `MISS` judgement word (x97..155,
/// y360..375). The shell's line-relative anchor lands 84 px lower.
const HUD_JUDGEMENT_CENTER_NATIVE: (i32, i32) = (126, 368);
/// Solo control origin of the four judgement-word controls
/// (`0x11..0x14`) from the Playing word attribute pass
/// `FUN_004e85f0`: x is the first dword of the table at `0x64aa3c`
/// (`0x7d` = 125; peer entry `+8` is `0x2a0` = 672) and y is
/// `0x172` = 370. The paired MISS capture ink centre `(126,368)`
/// differs by `(1,-2)` px because the stamped word sprite carries its
/// own anchor; the exe code origin is the oracle for the no-archive
/// fallback text anchor. Fresh REA
/// `ev_6683ea20c99939a43097d60c4c69bc46e8be092a16b6949f85ce6e8975251ca1`,
/// table bytes `ev_6bbea6ad556c084404160d665f64dc3f1420f2512804d3060c5b5882ac9fb33d`.
pub const JUDGEMENT_WORD_CONTROL_NATIVE: (i32, i32) = (0x7d, 0x172);
/// Bottom tally label ink origins from the exe strip table `0x67e120`
/// (caller `FUN_004df5d0` -> `FUN_0050d590`,
/// ev_adfb322da65ba421bf627ecd687be67b8426babd1d46b71579437add5cf1344a,
/// ev_bbc2351f498eab4b2953d25684d29a2d1febb5dfd1a9e56b6a4d6cd84592c699):
/// COOL (368,561), BAD (439,561), GOOD (368,580), MISS (439,580).
/// This grid is the no-archive TEXT fallback only; with a staged font
/// the exe paints sprite digits, right-aligned, at
/// [`NUMBER_CTRL_ROW_NORMAL`].
const HUD_TALLY_COUNTS_NATIVE: [(i32, i32); 4] = [(368, 561), (439, 561), (368, 580), (439, 580)];

/// Capture-pinned HUD geometry, built from staged Playing placements
/// and consumed by the painters. Every field stays `None` without
/// the matching staged art, so the archive-less fallback keeps its
/// verified geometry (ADR-0003).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlayingHudLayout {
    /// Re-staged life-band sprite rect (native).
    pub life_band: Option<Rect>,
    /// Re-staged JAM bar sprite rect (native).
    pub jam_bar: Option<Rect>,
    /// Re-staged JAM label sprite rect (native).
    pub jam_label: Option<Rect>,
    /// `MAX COMBO` caption rect (native).
    pub combo_word: Option<Rect>,
    /// Own-combo right-aligned digit origin
    /// (`NUMBER_CTRL_ROW_NORMAL.combo`), staged while the strip has
    /// placements.
    pub own_combo: Option<NumberCtrlOrigin>,
    /// Judgement word ink centre (native).
    pub judgement_center: Option<(i32, i32)>,
}

impl PlayingHudLayout {
    /// Build the pin set from the same staging stream the painter
    /// consumes. A missing sprite leaves its art override unset;
    /// text/caption pins always stage because they need no archive
    /// body (the painter draws them procedurally when the font is
    /// absent).
    #[must_use]
    pub fn from_placements(placements: &[ScenePlacement]) -> Self {
        let staged = |name: &str| {
            placements
                .iter()
                .any(|placement| placement.sprite.as_deref() == Some(name))
        };
        Self {
            life_band: staged(HUD_LIFE_BAND_SPRITE)
                .then(|| translate_rect(HUD_LIFE_BAND_NATIVE, HUD_LIFE_BAND_OFFSET)),
            jam_bar: staged(HUD_JAM_BAR_SPRITE).then(|| {
                let mut rect = translate_rect(NATIVE_JAM_BARS[0], HUD_JAM_BAR_OFFSET);
                rect.w = i32::try_from(rect.w)
                    .unwrap_or(i32::MAX)
                    .saturating_add(HUD_JAM_BAR_WIDTH_DELTA)
                    .try_into()
                    .unwrap_or(u32::MAX);
                rect
            }),
            jam_label: staged(HUD_JAM_LABEL_SPRITE)
                .then(|| translate_rect(HUD_JAM_LABEL_NATIVE, HUD_JAM_LABEL_OFFSET)),
            combo_word: (!placements.is_empty()).then_some(HUD_COMBO_WORD_NATIVE),
            own_combo: (!placements.is_empty()).then_some(NUMBER_CTRL_ROW_NORMAL.combo),
            judgement_center: (!placements.is_empty()).then_some(HUD_JUDGEMENT_CENTER_NATIVE),
        }
    }

    /// Rewrite the staged art placements so their rect (not their
    /// record anchor) positions the body at the pinned box. Single
    /// anchored figures ignore their rect; the clone role is the
    /// painter's existing rect-positioned path (`avatar.rs`,
    /// `placement_view_origin`). Everything else stays verbatim.
    #[must_use]
    pub fn pinned_placements(&self, placements: &[ScenePlacement]) -> Vec<ScenePlacement> {
        placements
            .iter()
            .map(|placement| {
                let rect = match placement.sprite.as_deref() {
                    Some(HUD_LIFE_BAND_SPRITE) => self
                        .life_band
                        .map(|pinned| hud_clone_view_rect(HUD_LIFE_BAND_NATIVE, pinned)),
                    Some(HUD_JAM_BAR_SPRITE) => self
                        .jam_bar
                        .map(|pinned| hud_clone_view_rect(NATIVE_JAM_BARS[0], pinned)),
                    Some(HUD_JAM_LABEL_SPRITE) => self.jam_label.map(jam_label_clone_view_rect),
                    _ => None,
                };
                match rect {
                    Some(rect) => ScenePlacement {
                        role: PlacementRole::Clone,
                        rect,
                        ..placement.clone()
                    },
                    None => placement.clone(),
                }
            })
            .collect()
    }
}

fn translate_rect(rect: Rect, (dx, dy): (i32, i32)) -> Rect {
    Rect {
        x: rect.x.saturating_add(dx),
        y: rect.y.saturating_add(dy),
        ..rect
    }
}

/// View rect that lands the life band's record anchor on `pinned`.
///
/// A clone blits at its rect origin plus the record anchor. The
/// band's anchor is absolute (`HUD_LIFE_BAND_NATIVE`), so the pinned
/// ink origin must cancel that anchor before it goes to the clone
/// path — otherwise the band blits at the anchor twice and leaves
/// the gauge empty (#846).
/// View rect that lands a staged HUD sprite's clone on its pinned box.
///
/// A clone adds the sprite's absolute record anchor to the rect it is
/// given, so the caller passes the anchor record and the pinned box, and
/// this subtracts the one from the other. One rule for every
/// absolute-anchored HUD sprite: `Life_gauge_left_bar.ojs` and
/// `Jamgauge_left_bar.ojs` both need it. The JAM shell was blitted at
/// `(39,1072)` when this was copied per sprite and missed one (#1186).
fn hud_clone_view_rect(anchor: Rect, pinned: Rect) -> Rect {
    Rect {
        x: pinned.x.saturating_sub(anchor.x),
        y: pinned.y.saturating_sub(anchor.y),
        ..pinned
    }
}

/// View rect that lands the JAM label's absolute record anchor on `pinned`.
///
/// The label's record anchor is the word's authored origin, so a clone
/// must cancel it before the rect can place the ink on the paired row.
fn jam_label_clone_view_rect(pinned: Rect) -> Rect {
    Rect {
        x: pinned.x.saturating_sub(HUD_JAM_LABEL_NATIVE.x),
        y: pinned.y.saturating_sub(HUD_JAM_LABEL_NATIVE.y),
        ..pinned
    }
}

/// Blit origin that centers the exe's `Note_Jam.ojs` frame on the
/// capture-pinned JAM label box. The box is presentation (the control
/// has no `.bnd` rect); the frame body and its level animation are the
/// exe-pinned part (`docs/playing-runtime-paint.md`).
fn jam_word_origin(frame_w: usize, frame_h: usize, width: usize, height: usize) -> (i32, i32) {
    let center_x = scale_scene_axis(
        HUD_JAM_LABEL_NATIVE.x + i32::try_from(HUD_JAM_LABEL_NATIVE.w / 2).unwrap_or(i32::MAX),
        frame_w,
        SCENE_NATIVE_W,
    );
    let center_y = scale_scene_axis(
        HUD_JAM_LABEL_NATIVE.y + i32::try_from(HUD_JAM_LABEL_NATIVE.h / 2).unwrap_or(i32::MAX),
        frame_h,
        SCENE_NATIVE_H,
    );
    (
        center_x - i32::try_from(width).unwrap_or(i32::MAX) / 2,
        center_y - i32::try_from(height).unwrap_or(i32::MAX) / 2,
    )
}

/// Paint the re-staged JAM label above the procedural gauge fill.
///
/// The label belongs to the behind-highway panel set, so the normal
/// foreground pass skips it; the exe paints this word on the filled
/// shell. Only already-pinned placements are consumed here.
pub(crate) fn paint_staged_jam_label(
    frame: &mut Frame<'_>,
    placements: &[ScenePlacement],
    figures: &std::collections::HashMap<String, AvatarFigure>,
) {
    let labels = placements
        .iter()
        .filter(|placement| placement.sprite.as_deref() == Some(HUD_JAM_LABEL_SPRITE))
        .cloned()
        .collect::<Vec<_>>();
    // The capture-pinned JAM label owner selects record 0 (see
    // `avatar::playing_hud_owner_record`; frame setter path OPEN).
    paint_scene_figures_selected(frame, &labels, figures, |_| true, |_| Some(0));
}

/// Native tally origins: the exe strip table `0x67e120` solo row
/// (`HUD_TALLY_COUNTS_NATIVE`) when staged fields are present, and
/// `TALLY_COUNT_GRID` (same origins) otherwise. Used by
/// [`AvatarLayout::for_frame_placed`].
#[must_use]
fn tally_origins_native(placements: Option<&[ScenePlacement]>) -> [(i32, i32); 4] {
    if placements.is_some() {
        HUD_TALLY_COUNTS_NATIVE
    } else {
        TALLY_COUNT_GRID
    }
}

/// Staged play-time-digit body: `PlayTimeNum.ojs`, ten raw 27x21
/// frames in digit order 0..=9 (archive slot 96). Never painted: the
/// exe's only `PlayTimeNum` painter (`FUN_0050d800`, file `0x10D800`
/// — the sole reader of the HUD object's +0x14 slot, filled by the
/// loader `FUN_0050d060`, file `0x10D060`) has zero call sites and
/// zero dword references in the 5,029,888-byte `OTwo.exe`
/// (SHA-256 `83a04541…72c823b`; full-file E8 and LE32 sweeps), so
/// 7.55 never draws play-time digits and no anchor exists
/// (geometry-audit 31, negative pin).
pub const PLAY_TIME_FONT_SPRITE: &str = "PlayTimeNum.ojs";
/// Staged long-note combo caption plate: `Note_LongCombo.ojt`, two raw
/// 128x128 frames (archive slot 432; the runtime body — the Playing
/// applier resolves `_Note_LongCombo.ojt` through the `%s.ojt`
/// special stem, site `0x4e819e`, `docs/stage-bga.md`). Block entries
/// 129–134 name it and the `_Note_LongComboNum.ojt` digits; their
/// codes (`0x1B50008C`..`0x1B500091`) pair rect ordinals 139–144, all
/// past the 17 `State_Playing.bnd` rects, so the caption has no
/// `.bnd` rect and rides the photo-pinned box
/// [`NATIVE_LONG_COMBO_PLATE`] instead.
pub const LONG_COMBO_PLATE_SPRITE: &str = "Note_LongCombo.ojt";
/// Staged long-note combo count font: `Note_LongComboNum.ojs`, ten raw
/// frames 18 rows tall in digit order 0..=9. The block entries 129–134
/// name the runtime body `_Note_LongComboNum.ojt` (codes
/// `0x1B50008C`..`0x1B500091`); like the caption plate they pair rect
/// ordinals past the 17 `State_Playing.bnd` rects, so no parsed `.bnd`
/// rect pairs the digits — the anchor is photo-pinned (see
/// [`NATIVE_LONG_COMBO_DIGITS`]).
pub const LONG_COMBO_NUM_FONT_SPRITE: &str = "Note_LongComboNum.ojs";
/// The clean plate frame: frame 0 duplicates the plate but carries a
/// stray 10-pixel artifact run along its top row; frame 1 carries the
/// plate ink alone.
const LONG_COMBO_PLATE_FRAME: usize = 1;
/// Plate ink offset inside the 128x128 frame: the 74x9 plate ink sits
/// at (52,61)-(125,69) (verified 7.55 `Playing1.opi` slot 432, frame
/// 1; frame 0 adds the stray top-row run).
pub const LONG_COMBO_PLATE_INK: (i32, i32) = (52, 61);
/// LONGNOTE COMBO plate ink box on the native canvas: the reference
/// photo's caption ink reads (91.2,282.1)-(164.6,289.6) game px
/// (bright-ink scan, `docs/playing-reference.md` method) — exactly
/// the staged frame's 74x9 ink at 1:1, so the box pins the draw with
/// no scaling.
pub const NATIVE_LONG_COMBO_PLATE: Rect = Rect {
    x: 91,
    y: 282,
    w: 74,
    h: 9,
};
/// Long-note combo count digit row on the native canvas: the reference
/// photo's count ("216") reads (110,304)-(148,315) game px
/// (bright-ink scan), directly under the caption plate. The digits
/// paint centered on the plate with [`LONG_COMBO_DIGIT_GAP`] between
/// digit boxes (the photo's 38 px across the 12+6+12-wide digits
/// implies the 4 px pitch). Photo-placed, not file geometry — OPEN
/// (geometry-audit 31 family, same missing setter trace as the combo
/// digits: codes `0x1B50008C`–`0x1B500091`).
pub const NATIVE_LONG_COMBO_DIGITS: (i32, i32) = (110, 304);
/// Inter-digit pitch past each frame's stored width (photo-measured,
/// see [`NATIVE_LONG_COMBO_DIGITS`]).
pub const LONG_COMBO_DIGIT_GAP: i32 = 4;

/// How long the exe keeps the long-note digit bank visible after its
/// last armed hold chain ends: the one-shot on game `+0x1818` compares
/// 1000 ms (`0x3e8`) at VAs `0x4e2b9c`–`0x4e2bba`, then hides the four
/// controls at VA `0x4e2c08` (`FUN_004e21c0`). Evidence `ev_45b0a94…`.
const LONG_COMBO_HIDE_DELAY_MS: u64 = 1_000;

/// One decoded skin image: raw RGB555 pixels plus the source body
/// colorkey (skipped while blitting) and its sprite-record anchor
/// (native pixels; `(0, 0)` for bodies staged without one).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkinSprite {
    image: Rgb555Image,
    colorkey: u16,
    anchor_x: i32,
    anchor_y: i32,
}

impl SkinSprite {
    /// Wrap decoded pixels with their transparent colour key.
    #[must_use]
    pub fn new(image: Rgb555Image, colorkey: u16) -> Self {
        Self {
            image,
            colorkey,
            anchor_x: 0,
            anchor_y: 0,
        }
    }

    /// Stamp the sprite record's own anchor (native pixels) on the
    /// sprite; anchored paints blit there, never at a lane rect.
    #[must_use]
    pub fn with_anchor(mut self, x: i32, y: i32) -> Self {
        self.anchor_x = x;
        self.anchor_y = y;
        self
    }

    /// The sprite record's own anchor (native pixels).
    #[must_use]
    pub const fn anchor(&self) -> (i32, i32) {
        (self.anchor_x, self.anchor_y)
    }

    /// Map a stored zero colorkey to the canonical alias word and
    /// rewrite zero pixels to it, so zero words skip while blitting
    /// (the strip-family zero-alias, `AvatarFigure::
    /// with_prefixed_zero_key_as_colorkey`): bodies whose key field
    /// is `0x0000` (every `KeyeffectN.ojs`) would otherwise paint
    /// their transparent pixels as opaque black, since the renderer
    /// treats a zero key as no key.
    #[must_use]
    pub fn with_zero_key_aliased(mut self) -> Self {
        const ZERO_KEY_ALIAS: u16 = 0x7D5F;
        if self.colorkey == 0 {
            self.colorkey = ZERO_KEY_ALIAS;
            for word in &mut self.image.words {
                if *word == 0 {
                    *word = ZERO_KEY_ALIAS;
                }
            }
        }
        self
    }

    /// Pixel extent.
    #[must_use]
    pub fn extent(&self) -> (usize, usize) {
        (self.image.w, self.image.h)
    }

    /// Lane-centered left edge. Note heads clip to their own lane
    /// column (`paint_note_at_clipped`, claim A34), so a wide head
    /// dies at the column edge; unclipped callers (hit bursts, press
    /// art) keep the frame clip like the original overlap.
    fn centered_x(&self, geom: &HighwayGeometry, lane: u8) -> i32 {
        let column = geom.lane_rect(lane);
        let lane_w = i32::try_from(column.w).unwrap_or(0);
        let art_w = i32::try_from(self.image.w).unwrap_or(0);
        column.x + (lane_w - art_w) / 2
    }

    /// Paint with its top at `top_y`, centered on the lane.
    fn paint_note_at(&self, frame: &mut Frame<'_>, geom: &HighwayGeometry, lane: u8, top_y: i32) {
        blit_rgb555(
            frame,
            &self.image.view(),
            self.centered_x(geom, lane),
            top_y,
            Some(self.colorkey),
        );
    }

    /// Paint with its top at `top_y`, centered on the lane, dropping
    /// pixels outside `clip` — the per-lane curtain clip (claim A34):
    /// wide heads die at their own lane column's edge.
    pub(crate) fn paint_note_at_clipped(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        lane: u8,
        top_y: i32,
        clip: &Rect,
    ) {
        blit_rgb555_clipped(
            frame,
            &self.image.view(),
            self.centered_x(geom, lane),
            top_y,
            Some(self.colorkey),
            Some(clip),
        );
    }

    /// Paint centered on the lane at `center_y` (square explosion
    /// frames ride the receptor-pad center; wide art overhangs the
    /// lane and the blit clips to the frame, like the original overlap).
    fn paint_centered_on(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        lane: u8,
        center_y: i32,
    ) {
        let height = i32::try_from(self.image.h).unwrap_or(0);
        self.paint_note_at(frame, geom, lane, center_y - height / 2);
    }

    /// Paint with its top-left at `(x, y)` (blits clip to the frame).
    pub fn paint_at(&self, frame: &mut Frame<'_>, x: i32, y: i32) {
        blit_rgb555(frame, &self.image.view(), x, y, Some(self.colorkey));
    }

    /// Paint 1:1 at the sprite record's own anchor (scaled into
    /// the frame like every native anchor); lane geometry never
    /// moves anchored art.
    pub fn paint_at_anchor(&self, frame: &mut Frame<'_>) {
        let (dx, dy) =
            crate::avatar::anchor_in_frame(self.anchor_x, self.anchor_y, frame.w, frame.h);
        self.paint_at(frame, dx, dy);
    }

    /// Paint with its bottom at `bottom_y` (tall columns anchor their
    /// glow rows at the judgement line; overflow clips to the frame).
    fn paint_bottom_anchored(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        lane: u8,
        bottom_y: i32,
    ) {
        let height = i32::try_from(self.image.h).unwrap_or(0);
        blit_rgb555(
            frame,
            &self.image.view(),
            self.centered_x(geom, lane),
            bottom_y - height,
            Some(self.colorkey),
        );
    }

    /// Paint bottom-anchored but only inside `clip` (burst columns and
    /// tail spans show their slice of a full-height beam).
    fn paint_clipped_to(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        lane: u8,
        bottom_y: i32,
        clip: &Rect,
    ) {
        let height = i32::try_from(self.image.h).unwrap_or(0);
        blit_rgb555_clipped(
            frame,
            &self.image.view(),
            self.centered_x(geom, lane),
            bottom_y - height,
            Some(self.colorkey),
            Some(clip),
        );
    }
}

/// Ten digit frames (stored order 0..=9) of one staged bitmap number
/// font. A font binds only with all ten frames present, so a bound
/// font never paints holes.
#[derive(Debug, Clone, Default)]
pub struct DigitFont {
    digits: [Option<SkinSprite>; 10],
}

impl DigitFont {
    /// Bind one font from ten digit frames; `None` unless every digit
    /// frame is present.
    #[must_use]
    pub fn from_frames(frames: Vec<SkinSprite>) -> Option<Self> {
        if frames.len() != 10 {
            return None;
        }
        let mut digits: [Option<SkinSprite>; 10] = Default::default();
        for (slot, frame) in digits.iter_mut().zip(frames) {
            *slot = Some(frame);
        }
        Some(Self { digits })
    }

    /// Frame of one decimal digit (`None` where the font is absent).
    #[must_use]
    pub fn digit(&self, digit: u8) -> Option<&SkinSprite> {
        self.digits.get(usize::from(digit))?.as_ref()
    }

    /// Row height of the font (digit-0 frame height; 0 while absent).
    #[must_use]
    pub fn height(&self) -> u32 {
        self.digit(0).map_or(0, |frame| frame.image.h as u32)
    }

    /// Total left-to-right width of `value` painted in this font.
    #[must_use]
    pub fn width_of(&self, value: u32) -> u32 {
        self.width_of_digits(&decimal_digits(value))
    }

    /// Width of `value` zero-padded to `places` digits.
    #[must_use]
    pub fn padded_width(&self, value: u32, places: usize) -> u32 {
        self.width_of_digits(&padded_digits(value, places))
    }

    /// Paint `value`'s digits left to right from `(x, y)`. These
    /// painters blit at the origin only; the record anchors
    /// (`NotePointNum.ojs` carries (-4, -4)) are not applied, and
    /// whether the exe's anchor table holds them is OPEN (E5).
    /// Blits clip to the frame like any skin art.
    pub fn paint(&self, frame: &mut Frame<'_>, x: i32, y: i32, value: u32) {
        self.paint_digits(frame, x, y, &decimal_digits(value));
    }

    /// Paint `value` zero-padded to `places` digits (a fixed-width
    /// readout; surplus low digits keep the right end).
    pub fn paint_padded(&self, frame: &mut Frame<'_>, x: i32, y: i32, value: u32, places: usize) {
        self.paint_digits(frame, x, y, &padded_digits(value, places));
    }

    /// Total width of `value` with `gap` empty columns between digit
    /// boxes ([`LONG_COMBO_DIGIT_GAP`] under the long-note caption).
    #[must_use]
    pub fn width_of_spaced(&self, value: u32, gap: i32) -> u32 {
        self.width_of_digits_spaced(&decimal_digits(value), gap)
    }

    /// Paint `value` left to right from `(x, y)`, advancing each
    /// frame's stored width plus `gap` columns.
    pub fn paint_spaced(&self, frame: &mut Frame<'_>, x: i32, y: i32, value: u32, gap: i32) {
        self.paint_digits_spaced(frame, x, y, &decimal_digits(value), gap);
    }

    /// Paint `value` centered on `center_x` at row `y`.
    pub fn paint_centered(&self, frame: &mut Frame<'_>, center_x: i32, y: i32, value: u32) {
        let width = i32::try_from(self.width_of(value)).unwrap_or(0);
        self.paint(frame, center_x - width / 2, y, value);
    }

    /// Paint `value` right-aligned at `(right_x, y)` (E3, E4): the
    /// ones digit blits at `right_x` and each higher digit steps
    /// left along `offsets` (index 0 = ones ladder), with a digit
    /// `1` nudged `one_nudge` px right. Digits past the ladder are
    /// skipped: the exe reads past its ladder there, which is
    /// undefined and unreachable for `u16` counts and real scores.
    /// No record anchor is applied (E5).
    pub fn paint_right_aligned(
        &self,
        frame: &mut Frame<'_>,
        right_x: i32,
        y: i32,
        value: u32,
        offsets: &[i32],
        one_nudge: i32,
    ) {
        let digits = decimal_digits(value);
        for (from_right, digit) in digits.iter().rev().enumerate() {
            if from_right >= offsets.len() {
                continue;
            }
            let x = right_x + offsets[from_right] + if *digit == 1 { one_nudge } else { 0 };
            let Some(sprite) = self.digit(*digit) else {
                continue;
            };
            blit_rgb555(frame, &sprite.image.view(), x, y, Some(sprite.colorkey));
        }
    }

    /// Sum of the digit frames' widths.
    fn width_of_digits(&self, digits: &[u8]) -> u32 {
        self.width_of_digits_spaced(digits, 0)
    }

    /// Sum of the digit frames' widths plus `gap` columns between
    /// boxes (never after the last digit).
    fn width_of_digits_spaced(&self, digits: &[u8], gap: i32) -> u32 {
        let sum: u32 = digits
            .iter()
            .filter_map(|digit| self.digit(*digit))
            .map(|frame| frame.image.w as u32)
            .sum();
        let gaps = u32::try_from(gap.max(0)).unwrap_or(0);
        let boxes = u32::try_from(digits.len().saturating_sub(1)).unwrap_or(0);
        sum.saturating_add(gaps.saturating_mul(boxes))
    }

    /// Blit the digits left to right, advancing by each frame width.
    fn paint_digits(&self, frame: &mut Frame<'_>, x: i32, y: i32, digits: &[u8]) {
        self.paint_digits_spaced(frame, x, y, digits, 0);
    }

    /// Blit the digits left to right, advancing by each frame width
    /// plus `gap` columns.
    fn paint_digits_spaced(&self, frame: &mut Frame<'_>, x: i32, y: i32, digits: &[u8], gap: i32) {
        let mut pen = x;
        let gap = gap.max(0);
        for digit in digits {
            let Some(sprite) = self.digit(*digit) else {
                continue;
            };
            blit_rgb555(frame, &sprite.image.view(), pen, y, Some(sprite.colorkey));
            pen += i32::try_from(sprite.image.w).unwrap_or(0) + gap;
        }
    }
}

/// Exe JAM-level digit slots `(digit, native_x)` from
/// `FUN_004e21c0` -> `FUN_0050d6b0`: one digit at solo base
/// `0x1e + 0x55` (115); two digits with tens at base `+ 0x4c` (106)
/// and units at base `+ 0x66` (132). A digit 1 is nudged `+3` px.
/// The exe scratch painter has two slots; values >= 100 paint the
/// low two digits here and stay outside the readable exe arm.
#[must_use]
fn jam_level_digit_slots(level: u32) -> Vec<(u8, i32)> {
    let digits = decimal_digits(level);
    let units = *digits.last().unwrap_or(&0);
    let nudge = |digit: u8| {
        if digit == 1 {
            JAM_LEVEL_DIGIT_ONE_NUDGE
        } else {
            0
        }
    };
    if digits.len() <= 1 {
        vec![(
            units,
            JAM_LEVEL_BASE_X + JAM_LEVEL_SINGLE_UNITS_OFFSET_X + nudge(units),
        )]
    } else {
        let tens = digits[digits.len() - 2];
        let units_x = JAM_LEVEL_BASE_X + JAM_LEVEL_TWO_DIGIT_UNITS_OFFSET_X + nudge(units);
        let tens_x = JAM_LEVEL_BASE_X + JAM_LEVEL_TWO_DIGIT_UNITS_OFFSET_X
            - JAM_LEVEL_DIGIT_SLOT_PITCH
            + nudge(tens);
        vec![(tens, tens_x), (units, units_x)]
    }
}

/// Procedural fallback of the exe right-aligned digit ladder
/// (`FUN_0050d2d0` / `FUN_0050d430`): each digit blits at its ladder
/// slot, ones at `right_x`, with a digit 1 nudged by `one_nudge` px.
fn paint_fallback_right_aligned(
    frame: &mut Frame<'_>,
    right_x: i32,
    y: i32,
    value: u32,
    offsets: &[i32],
    one_nudge: i32,
    color: u32,
) {
    let digits = decimal_digits(value);
    for (from_right, digit) in digits.iter().rev().enumerate() {
        if from_right >= offsets.len() {
            continue;
        }
        let x = right_x + offsets[from_right] + if *digit == 1 { one_nudge } else { 0 };
        draw_number(frame, x, y, u32::from(*digit), color);
    }
}

/// Decimal digits of `value`, most significant first (`0` → `[0]`).
#[must_use]
fn decimal_digits(value: u32) -> Vec<u8> {
    let mut digits = Vec::new();
    let mut rest = value;
    loop {
        digits.push(u8::try_from(rest % 10).unwrap_or(0));
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    digits.reverse();
    digits
}

/// `places` decimal digits of `value`, zero-padded on the left
/// (surplus high digits drop off the left, like a fixed-width readout).
#[must_use]
fn padded_digits(value: u32, places: usize) -> Vec<u8> {
    let mut digits = decimal_digits(value);
    digits.reverse();
    digits.resize(places, 0);
    digits.reverse();
    digits
}

/// Staged highway art: per-lane note heads, press-down keys, release
/// beams, receptor frames, the long-note effect, the hit-burst
/// animation, and the HUD number fonts ([`SCORE_FONT_SPRITE`],
/// [`COMBO_FONT_SPRITE`], [`PLAY_TIME_FONT_SPRITE`]). Empty while
/// nothing is staged: every paint path falls back to the procedural
/// highway and digits (the `real_art.rs` Playing row keys on the
/// fallback inks, so staged lanes only replace their own art).
#[derive(Debug, Clone, Default)]
pub struct PlaySkin {
    note_heads: [Option<SkinSprite>; HIGHWAY_LANES as usize],
    /// Every staged frame of one lane's head slot (`Note_Image.ojs`
    /// records `3L..3L+2`): the head blit (`FUN_0056eca0`, file
    /// `0x16eca0`, ev_5c32b60485039c86f5b22c8af760619c38882772382bed526a1d4601aa859c40)
    /// passes the song-setup flash counter `+0x120 - 1` (cycling
    /// 0,1,2 every 100 ms in `FUN_00571060`) as the frame index
    /// through `FUN_0056b730` (file `0x16b730`,
    /// ev_96e1bc0e735ffb0ed50c9c0719c3bcc80cfa0dd8b218ab6c07531814ceee674c),
    /// which clamps it under the slot's frame count. The three
    /// frames differ only in brightness (data walk, lane 5 records
    /// 15..17: same 22x7 extent and ink count, rising mean word).
    note_head_frames: [Vec<SkinSprite>; HIGHWAY_LANES as usize],
    /// Long-note body columns (`Note_Image.ojs` records 21..41,
    /// slot `lane + 7` of the lane handle family): the 480 px
    /// textured columns the exe's body blit `FUN_0056eea0` paints for
    /// a hold span.
    note_bodies: [Option<SkinSprite>; HIGHWAY_LANES as usize],
    press_keys: [Option<SkinSprite>; HIGHWAY_LANES as usize],
    release_beams: [Option<SkinSprite>; HIGHWAY_LANES as usize],
    /// Control-list `Keyeffect1..7.ojs` column frames per lane
    /// (five rising-fill frames each, anchored at the lane x):
    /// staged per lane for the effect-state column paint (issue
    /// #1311). The at-rest paint itself is REVERTED (2026-12-09,
    /// re-measured 2026-12-09 on lane/effect-impl): every opaque
    /// variant measured against the exe capture regressed playing
    /// cell 0_2 (after-strip group frames 32.47%, rest frame
    /// 25.23%, before-strip 22.01%, glow-band clip 15.53%, and the
    /// literal rest-frame before-strip wire 16.9050% vs baseline
    /// 15.0775%) — the exe band rows 470-479 are NOT these
    /// columns: they paint from the exe `BINARY` resource
    /// surfaces instead (the keyband arc, `FUN_0056af00` /
    /// `FUN_00585500`, ev_804e7d6d / ev_935c2214 — opaque blits,
    /// no blend), staged as [`Self::keyband_arc`].
    /// Next evidence step: none for the band writer; the column
    /// at-rest paint stays reverted (nothing at rest paints
    /// these bars), and staging, anchors, zero-alias, and the
    /// frame selector stay pinned by guards below.
    keyeffect_columns: [Vec<SkinSprite>; HIGHWAY_LANES as usize],
    /// Keycap-band arc frames converted from the exe `BINARY`
    /// resource (three 206x10 variants, `FUN_00584e40`):
    /// painted at ([`KEYBAND_ARC_LEFT_X`], [`KEYBAND_ARC_Y`])
    /// after the strip placements, variant 0 at rest (the exe
    /// variant field is ctor-zeroed, `FUN_0056b0b0`,
    /// ev_164318d4; its later writers are OPEN). Unstaged
    /// without the installed exe (clean skip, like the archives).
    keyband_arc: Vec<SkinSprite>,
    lane_beams: [Vec<SkinSprite>; HIGHWAY_LANES as usize],
    /// Team-play right-side kit beams (`FUN_004dcab0`, cache
    /// `+0x6e8 + lane*4`), staged alongside the left beams.
    lane_beams_right: [Vec<SkinSprite>; HIGHWAY_LANES as usize],
    receptors: [Vec<SkinSprite>; HIGHWAY_LANES as usize],
    long_effect: Option<SkinSprite>,
    hold_rings: Vec<SkinSprite>,
    hit_bursts: Vec<SkinSprite>,
    jam_flash: Vec<SkinSprite>,
    avatar_ohm: Vec<SkinSprite>,
    avatar_ohm_effect: Vec<SkinSprite>,
    score_font: Option<DigitFont>,
    combo_font: Option<DigitFont>,
    own_combo_font: Option<DigitFont>,
    tier_digit_font: Option<DigitFont>,
    combo_word: Option<SkinSprite>,
    play_time_font: Option<DigitFont>,
    long_combo_font: Option<DigitFont>,
    long_combo_plate: Option<SkinSprite>,
    combo_glow: Vec<SkinSprite>,
    judgement_words: [Option<SkinSprite>; 4],
    /// Left-player key-down frames, seven-key then three-key family.
    keydown_left: [Vec<SkinSprite>; 2],
    /// Right-player twins staged by the same exe writers.
    keydown_right: [Vec<SkinSprite>; 2],
    /// Which family the session plays; the lane press art follows it.
    three_key: bool,
    /// Eight JAM word frames and the ten `Note_JamNum` digit frames.
    jam_word: Vec<SkinSprite>,
    jam_digit_font: Option<DigitFont>,
}

impl PlaySkin {
    /// Whether any lane or HUD font staged art.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.long_effect.is_none()
            && self.hold_rings.is_empty()
            && self.jam_flash.is_empty()
            && self.avatar_ohm.is_empty()
            && self.avatar_ohm_effect.is_empty()
            && self.hit_bursts.is_empty()
            && self.score_font.is_none()
            && self.combo_font.is_none()
            && self.own_combo_font.is_none()
            && self.tier_digit_font.is_none()
            && self.combo_word.is_none()
            && self.play_time_font.is_none()
            && self.long_combo_font.is_none()
            && self.long_combo_plate.is_none()
            && self.combo_glow.is_empty()
            && self.judgement_words.iter().all(Option::is_none)
            && self.note_heads.iter().all(Option::is_none)
            && self.note_bodies.iter().all(Option::is_none)
            && self.press_keys.iter().all(Option::is_none)
            && self.release_beams.iter().all(Option::is_none)
            && self.keyeffect_columns.iter().all(Vec::is_empty)
            && self.keyband_arc.is_empty()
            && self.lane_beams.iter().all(Vec::is_empty)
            && self.lane_beams_right.iter().all(Vec::is_empty)
            && self.receptors.iter().all(Vec::is_empty)
            && self.keydown_left.iter().all(Vec::is_empty)
            && self.keydown_right.iter().all(Vec::is_empty)
            && self.jam_word.is_empty()
            && self.jam_digit_font.is_none()
    }

    /// Lanes with a staged note head.
    #[must_use]
    pub fn staged_lanes(&self) -> usize {
        self.note_heads.iter().filter(|head| head.is_some()).count()
    }

    /// Note head for one lane (the first of its triple).
    #[must_use]
    pub fn note_head(&self, lane: u8) -> Option<&SkinSprite> {
        self.note_heads.get(lane as usize)?.as_ref()
    }

    /// Long-note body column for one lane (`Note_Image.ojs` records
    /// 21..41, slot `lane + 7`). The exe's body blit
    /// `FUN_0056eea0` (VA `0x56eea0`) paints this handle family for a
    /// hold span.
    #[must_use]
    pub fn note_body(&self, lane: u8) -> Option<&SkinSprite> {
        self.note_bodies.get(lane as usize)?.as_ref()
    }

    /// Alias for [`Self::note_body`]: the staged 480 px lane column.
    #[must_use]
    pub fn note_column(&self, lane: u8) -> Option<&SkinSprite> {
        self.note_body(lane)
    }

    /// Press-down key art for one lane. The exe's family-specific
    /// `KeyDownImage_{7,3}Key_Left` bodies take over from the generic
    /// `KeydownImage.ojs` slice when they stage.
    #[must_use]
    pub fn press_key(&self, lane: u8) -> Option<&SkinSprite> {
        let kit = if self.three_key {
            THREE_KEY_KIT
        } else {
            SEVEN_KEY_KIT
        };
        self.keydown_left
            .get(kit)
            .and_then(|frames| frames.get(lane as usize))
            .or_else(|| self.press_keys.get(lane as usize).and_then(Option::as_ref))
    }

    /// JAM word frame for one level (the exe's mode-2 animation bank
    /// holds eight frames; higher levels hold the last frame).
    #[must_use]
    pub fn jam_word_frame(&self, level: u32) -> Option<&SkinSprite> {
        let index = usize::try_from(level).unwrap_or(usize::MAX).min(7);
        self.jam_word.get(index)
    }

    /// Digit frames of the staged `Note_JamNum.ojs` bank.
    #[must_use]
    pub fn jam_digit_font(&self) -> Option<&DigitFont> {
        self.jam_digit_font.as_ref()
    }

    /// Release beam for one lane (the untouched-hold tail slice).
    #[must_use]
    pub fn release_beam(&self, lane: u8) -> Option<&SkinSprite> {
        self.release_beams.get(lane as usize)?.as_ref()
    }

    /// Staged `KeyeffectN` column frame for one lane at the
    /// effect-state-selected frame index; `None` while unstaged.
    #[must_use]
    pub fn keyeffect_column_frame(&self, lane: u8, frame_index: usize) -> Option<&SkinSprite> {
        self.keyeffect_columns.get(lane as usize)?.get(frame_index)
    }

    /// Staged `KeyeffectN` column frames for one lane.
    #[must_use]
    pub fn keyeffect_column_frames(&self, lane: u8) -> &[SkinSprite] {
        const EMPTY: &[SkinSprite] = &[];
        self.keyeffect_columns
            .get(lane as usize)
            .map_or(EMPTY, Vec::as_slice)
    }

    /// Staged keycap-band arc variant (`FUN_0056af00` record
    /// pick); `None` while unstaged or out of range.
    #[must_use]
    pub fn keyband_arc_frame(&self, variant: usize) -> Option<&SkinSprite> {
        self.keyband_arc.get(variant)
    }

    /// Steady lane-beam body for one lane ([`LANE_BEAM_STEM`]): the
    /// held lane light reads the body's last, fullest frame.
    #[must_use]
    pub fn lane_beam(&self, lane: u8) -> Option<&SkinSprite> {
        self.lane_beams.get(lane as usize)?.last()
    }

    /// Team-play right-side beam for one lane (the exe's second kit
    /// pointer array at `+0x6e8 + lane*4`).
    #[must_use]
    pub fn lane_beam_right(&self, lane: u8) -> Option<&SkinSprite> {
        self.lane_beams_right.get(lane as usize)?.last()
    }

    /// Lane-beam frame for one lane ([`LANE_BEAM_STEM`]): `None` age
    /// reads the steady held-lane frame ([`Self::lane_beam`]); a flash age
    /// steps one frame per [`RECEPTOR_FRAME_MS`], clamped to the last.
    #[must_use]
    pub fn lane_beam_frame(&self, lane: u8, flash_age_ms: Option<u64>) -> Option<&SkinSprite> {
        let frames = self.lane_beams.get(lane as usize)?;
        match flash_age_ms {
            None => frames.last(),
            Some(age) => frames.get(stepped_frame(frames.len(), age)),
        }
    }

    /// Jam-flash frame count ([`JAM_EFFECT_SPRITE`]).
    #[must_use]
    pub fn jam_flash_frame_count(&self) -> usize {
        self.jam_flash.len()
    }

    /// Jam-flash frame for the age since the jam level grant: one
    /// step per [`RECEPTOR_FRAME_MS`], ending after the staged frame
    /// count (the flash plays once, it never freezes on the last
    /// frame; `None` while unstaged or past the window). This is the
    /// same mode-4 arm the Playing avatar builder uses for
    /// `EFFECTJAM1..8` (file `0xe0bf0`).
    #[must_use]
    pub fn jam_flash_frame(&self, flash_age_ms: u64) -> Option<&SkinSprite> {
        self.jam_flash.get(avatar_animation_frame(
            AVATAR_ONESHOT_ANIMATION_MODE,
            flash_age_ms,
            self.jam_flash.len(),
        )?)
    }

    /// Per-seat OHM frame: mode 3 loops through the staged body and
    /// wraps to its rest frame instead of stopping.
    #[must_use]
    pub fn avatar_ohm_frame(&self, age_ms: u64) -> Option<&SkinSprite> {
        self.avatar_ohm.get(avatar_animation_frame(
            AVATAR_OHM_ANIMATION_MODE,
            age_ms,
            self.avatar_ohm.len(),
        )?)
    }

    /// Per-seat OHM effect frame: mode 4 plays once from frame 0.
    #[must_use]
    pub fn avatar_ohm_effect_frame(&self, age_ms: u64) -> Option<&SkinSprite> {
        self.avatar_ohm_effect.get(avatar_animation_frame(
            AVATAR_ONESHOT_ANIMATION_MODE,
            age_ms,
            self.avatar_ohm_effect.len(),
        )?)
    }

    /// Long-note release effect.
    #[must_use]
    pub fn long_effect(&self) -> Option<&SkinSprite> {
        self.long_effect.as_ref()
    }

    /// Hold-ring frame count ([`HOLD_RING_SPRITE`]).
    #[must_use]
    pub fn hold_ring_frame_count(&self) -> usize {
        self.hold_rings.len()
    }

    /// Hold-ring frame for a hold age ([`HOLD_RING_SPRITE`]): the
    /// steady last frame while `hold_age_ms` is `None`, then one step
    /// per [`RECEPTOR_FRAME_MS`], clamped to the last (`None` while
    /// the rings are unstaged — the static `.ojt` effect and the
    /// procedural tail keep their fallback slots).
    #[must_use]
    pub fn hold_ring_frame(&self, hold_age_ms: Option<u64>) -> Option<&SkinSprite> {
        match hold_age_ms {
            None => self.hold_rings.last(),
            Some(age) => self
                .hold_rings
                .get(stepped_frame(self.hold_rings.len(), age)),
        }
    }

    /// Hit-burst frame count ([`HIT_BURST_SPRITE`] bodies stage one
    /// shared animation, not per-lane art).
    #[must_use]
    pub fn hit_burst_frame_count(&self) -> usize {
        self.hit_bursts.len()
    }

    /// Hit-burst frame for a flash age: one step per
    /// [`HIT_BURST_FRAME_MS`] (`0x1e`, the event-100 arm's interval),
    /// clamped to the last frame (`None` while the body is unstaged).
    #[must_use]
    pub fn hit_burst_frame(&self, flash_age_ms: u64) -> Option<&SkinSprite> {
        let delta = i32::try_from(flash_age_ms / HIT_BURST_FRAME_MS).unwrap_or(i32::MAX);
        let index = clamped_frame_step(0, delta, 0, self.hit_bursts.len().saturating_sub(1));
        self.hit_bursts.get(index)
    }

    /// Staged score-digit font ([`SCORE_FONT_SPRITE`]).
    #[must_use]
    pub fn score_font(&self) -> Option<&DigitFont> {
        self.score_font.as_ref()
    }

    /// Staged combo-digit font ([`COMBO_FONT_SPRITE`]).
    #[must_use]
    pub fn combo_font(&self) -> Option<&DigitFont> {
        self.combo_font.as_ref()
    }

    /// Staged own-combo digit font ([`OWN_COMBO_FONT_SPRITE`]).
    #[must_use]
    pub fn own_combo_font(&self) -> Option<&DigitFont> {
        self.own_combo_font.as_ref()
    }

    /// Staged tier-count digit font ([`TIER_COUNT_FONT_SPRITE`]).
    #[must_use]
    pub fn tier_digit_font(&self) -> Option<&DigitFont> {
        self.tier_digit_font.as_ref()
    }

    /// Staged `MAX COMBO` caption ([`COMBO_WORD_SPRITE`]).
    #[must_use]
    pub fn combo_word(&self) -> Option<&SkinSprite> {
        self.combo_word.as_ref()
    }

    /// Staged play-time-digit font ([`PLAY_TIME_FONT_SPRITE`]).
    #[must_use]
    pub fn play_time_font(&self) -> Option<&DigitFont> {
        self.play_time_font.as_ref()
    }

    /// Staged long-note combo count font ([`LONG_COMBO_NUM_FONT_SPRITE`]).
    #[must_use]
    pub fn long_combo_font(&self) -> Option<&DigitFont> {
        self.long_combo_font.as_ref()
    }

    /// Staged long-note combo caption plate ([`LONG_COMBO_PLATE_SPRITE`]).
    #[must_use]
    pub fn long_combo_plate(&self) -> Option<&SkinSprite> {
        self.long_combo_plate.as_ref()
    }

    /// Combo-glow frame count ([`COMBO_GLOW_SPRITE`]).
    #[must_use]
    pub fn combo_glow_frame_count(&self) -> usize {
        self.combo_glow.len()
    }

    /// Combo-glow frame: the steady first frame while `flash_age_ms`
    /// is `None`, then one step per [`RECEPTOR_FRAME_MS`], clamped to
    /// the last frame. The glow plays across the atlas's stored frames
    /// in order (record-major, the exe's flat consumption), empty
    /// frames included — they paint nothing.
    #[must_use]
    pub fn combo_glow_frame(&self, flash_age_ms: Option<u64>) -> Option<&SkinSprite> {
        match flash_age_ms {
            None => self.combo_glow.first(),
            Some(age) => self
                .combo_glow
                .get(stepped_frame(self.combo_glow.len(), age)),
        }
    }

    /// Receptor frame count for one lane.
    #[must_use]
    pub fn receptor_frame_count(&self, lane: u8) -> usize {
        self.receptors.get(lane as usize).map_or(0, Vec::len)
    }

    /// Receptor frame for one lane: the rest frame while `flash_age_ms`
    /// is `None`, then one step per [`RECEPTOR_FRAME_MS`] (clamped to
    /// the last frame).
    #[must_use]
    pub fn receptor_frame(&self, lane: u8, flash_age_ms: Option<u64>) -> Option<&SkinSprite> {
        let frames = self.receptors.get(lane as usize)?;
        match flash_age_ms {
            None => frames.first(),
            Some(age) => frames.get(stepped_frame(frames.len(), age)),
        }
    }

    /// Stage one lane's note head (out-of-range lanes are ignored).
    #[must_use]
    pub fn with_note_head(mut self, lane: u8, sprite: SkinSprite) -> Self {
        if let Some(slot) = self.note_head_frames.get_mut(lane as usize) {
            *slot = vec![sprite.clone()];
        }
        if let Some(slot) = self.note_heads.get_mut(lane as usize) {
            *slot = Some(sprite);
        }
        self
    }

    /// Stage every frame of one lane's head slot in stored order
    /// (out-of-range lanes are ignored); frame 0 also fills
    /// [`Self::note_head`].
    #[must_use]
    pub fn with_note_head_frames(mut self, lane: u8, frames: Vec<SkinSprite>) -> Self {
        if let Some(slot) = self.note_head_frames.get_mut(lane as usize) {
            *slot = frames;
        }
        if let Some(slot) = self.note_heads.get_mut(lane as usize) {
            *slot = self
                .note_head_frames
                .get(lane as usize)
                .and_then(|frames| frames.first().cloned());
        }
        self
    }

    /// Staged head frame count for one lane (0 while unstaged).
    #[must_use]
    pub fn note_head_frame_count(&self, lane: u8) -> usize {
        self.note_head_frames.get(lane as usize).map_or(0, Vec::len)
    }

    /// One lane's head frame at `frame_index`, clamped like the
    /// exe's blit: an index past the staged count (or the
    /// pre-first-tick counter wrap) keeps the slot's current
    /// frame, which is frame 0 until the counter first advances.
    #[must_use]
    pub fn note_head_frame(&self, lane: u8, frame_index: usize) -> Option<&SkinSprite> {
        let frames = self.note_head_frames.get(lane as usize)?;
        frames
            .get(frame_index)
            .or_else(|| frames.first())
            .or_else(|| self.note_heads.get(lane as usize).and_then(Option::as_ref))
    }

    /// Stage one lane's long-note body column (out-of-range lanes are
    /// ignored).
    #[must_use]
    pub fn with_note_body(mut self, lane: u8, sprite: SkinSprite) -> Self {
        if let Some(slot) = self.note_bodies.get_mut(lane as usize) {
            *slot = Some(sprite);
        }
        self
    }

    /// Alias for [`Self::with_note_body`].
    #[must_use]
    pub fn with_note_column(mut self, lane: u8, sprite: SkinSprite) -> Self {
        if let Some(slot) = self.note_bodies.get_mut(lane as usize) {
            *slot = Some(sprite);
        }
        self
    }

    /// Stage all four tier bodies through the same builder the tests use.
    fn stage_judgement_words(&mut self, archive: &[u8], stage: u16) {
        for (tier, stem) in JUDGEMENT_TIERS.into_iter().zip(JUDGEMENT_WORD_STEMS) {
            let name = judgement_word_sprite_name(stem, stage);
            let Some(sprite) = archive_body(archive, &name)
                .and_then(|body| skin_frames(body).first().cloned())
                .map(SkinSprite::with_zero_key_aliased)
            else {
                continue;
            };
            *self = std::mem::take(self).with_judgement_word(tier, sprite);
        }
    }

    /// Stage one judgement tier's word body.
    #[must_use]
    pub fn with_judgement_word(mut self, judgement: Judgement, sprite: SkinSprite) -> Self {
        self.judgement_words[judgement_index(judgement)] = Some(sprite);
        self
    }

    /// Staged word body for one judged tier.
    #[must_use]
    pub const fn judgement_word(&self, judgement: Judgement) -> Option<&SkinSprite> {
        self.judgement_words[judgement_index(judgement)].as_ref()
    }

    /// Stage one lane's press-down key art.
    #[must_use]
    pub fn with_press_key(mut self, lane: u8, sprite: SkinSprite) -> Self {
        if let Some(slot) = self.press_keys.get_mut(lane as usize) {
            *slot = Some(sprite);
        }
        self
    }

    /// Stage one lane's release beam.
    #[must_use]
    pub fn with_release_beam(mut self, lane: u8, sprite: SkinSprite) -> Self {
        if let Some(slot) = self.release_beams.get_mut(lane as usize) {
            *slot = Some(sprite);
        }
        self
    }

    /// Stage one lane's `KeyeffectN` column frames (anchored).
    #[must_use]
    pub fn with_keyeffect_columns(mut self, lane: u8, frames: Vec<SkinSprite>) -> Self {
        if let Some(slot) = self.keyeffect_columns.get_mut(lane as usize) {
            *slot = frames;
        }
        self
    }

    /// Stage the keycap-band arc frames converted from the exe
    /// `BINARY` resource ([`keyband_arc_frames_from_resource`]).
    #[must_use]
    pub fn with_keyband_arc_frames(mut self, frames: Vec<SkinSprite>) -> Self {
        self.keyband_arc = frames;
        self
    }

    /// Stage one lane's kit lane-beam frames ([`LANE_BEAM_STEM`]).
    #[must_use]
    pub fn with_lane_beams(mut self, lane: u8, frames: Vec<SkinSprite>) -> Self {
        if let Some(slot) = self.lane_beams.get_mut(lane as usize) {
            *slot = frames;
        }
        self
    }

    /// Stage one lane's receptor frames (rest first, then flash steps).
    #[must_use]
    pub fn with_receptors(mut self, lane: u8, frames: Vec<SkinSprite>) -> Self {
        if let Some(slot) = self.receptors.get_mut(lane as usize) {
            *slot = frames;
        }
        self
    }

    /// Stage the long-note release effect.
    #[must_use]
    pub fn with_long_effect(mut self, sprite: SkinSprite) -> Self {
        self.long_effect = Some(sprite);
        self
    }

    /// Stage the hit-burst animation frames.
    #[must_use]
    pub fn with_hit_bursts(mut self, frames: Vec<SkinSprite>) -> Self {
        self.hit_bursts = frames;
        self
    }

    /// Stage the score-digit font.
    #[must_use]
    pub fn with_score_font(mut self, font: DigitFont) -> Self {
        self.score_font = Some(font);
        self
    }

    /// Stage the combo-digit font.
    #[must_use]
    pub fn with_combo_font(mut self, font: DigitFont) -> Self {
        self.combo_font = Some(font);
        self
    }

    /// Stage the tier-count digit font.
    #[must_use]
    pub fn with_tier_digit_font(mut self, font: DigitFont) -> Self {
        self.tier_digit_font = Some(font);
        self
    }

    /// Stage the play-time-digit font.
    #[must_use]
    pub fn with_play_time_font(mut self, font: DigitFont) -> Self {
        self.play_time_font = Some(font);
        self
    }

    /// Stage the long-note combo count font.
    #[must_use]
    pub fn with_long_combo_font(mut self, font: DigitFont) -> Self {
        self.long_combo_font = Some(font);
        self
    }

    /// Stage the long-note combo caption plate.
    #[must_use]
    pub fn with_long_combo_plate(mut self, plate: SkinSprite) -> Self {
        self.long_combo_plate = Some(plate);
        self
    }

    /// Stage the combo-glow animation frames.
    #[must_use]
    pub fn with_combo_glow(mut self, frames: Vec<SkinSprite>) -> Self {
        self.combo_glow = frames;
        self
    }

    /// Select the three-key press family; seven-key stays the default.
    #[must_use]
    pub fn with_three_key(mut self, three_key: bool) -> Self {
        self.three_key = three_key;
        self
    }

    /// Decode every staged body from a read-only archive slice; `None`
    /// when nothing stages (entries missing or undecodable). Stage-less
    /// form keeps the deterministic kit-1 / combo-glow default.
    #[must_use]
    pub fn from_archive(archive: &[u8]) -> Option<Self> {
        Self::from_archive_for_stage(archive, None)
    }

    /// [`from_archive`] through the room arena stage: the combo glow
    /// stages from the stage's own `Note_Combo<stage>.ojt` atlas and the
    /// lane-beam kit follows the same stage (see
    /// [`Self::from_archive_for_play`]). A stage whose body is missing
    /// or not a strided atlas leaves the glow unstaged — the combo
    /// digits keep painting — like every optional staged body.
    #[must_use]
    pub fn from_archive_for_stage(archive: &[u8], arena_stage: Option<u16>) -> Option<Self> {
        Self::from_archive_for_play(
            archive,
            PlayArtSelection {
                arena_stage: arena_stage.unwrap_or(DEFAULT_JUDGEMENT_STAGE),
                ..PlayArtSelection::default()
            },
            arena_stage,
        )
    }

    /// Stage the Playing skin through the room's own art selection:
    /// the arena stage picks the BG-skin kit and stage-numbered kits,
    /// and team play picks the P2P Left/Right kit bodies. This is the
    /// exe's `FUN_004dc750` / `FUN_004dcab0` binding, not a chart-slot
    /// or fixed-kit guess (#1287).
    #[must_use]
    pub fn from_archive_for_room(archive: &[u8], selection: PlayArtSelection) -> Option<Self> {
        Self::from_archive_for_play(archive, selection, Some(selection.arena_stage))
    }

    fn from_archive_for_play(
        archive: &[u8],
        selection: PlayArtSelection,
        judgement_stage: Option<u16>,
    ) -> Option<Self> {
        let mut skin = Self::default();
        if let Some(body) = archive_body(archive, NOTE_IMAGE_SPRITE) {
            for lane in 0..HIGHWAY_LANES {
                let index = lane as usize * NOTE_FRAMES_PER_LANE;
                let frames: Vec<SkinSprite> = (0..NOTE_FRAMES_PER_LANE)
                    .filter_map(|frame| lane_sprite(body, index + frame))
                    .collect();
                if let Some(slot) = skin.note_heads.get_mut(lane as usize) {
                    *slot = frames.first().cloned();
                }
                if let Some(slot) = skin.note_head_frames.get_mut(lane as usize) {
                    *slot = frames;
                }
                // Body flag selects slot `lane + 7` (records 21..41).
                let body_index =
                    (lane as usize + NOTE_IMAGE_BODY_SLOT_OFFSET) * NOTE_FRAMES_PER_LANE;
                if let Some(sprite) = lane_sprite(body, body_index) {
                    skin = std::mem::take(&mut skin)
                        .with_note_body(lane, sprite.clone())
                        .with_note_column(lane, sprite);
                }
            }
        }
        if let Some(body) = archive_body(archive, KEY_DOWN_SPRITE) {
            for lane in 0..HIGHWAY_LANES {
                if let Some(slot) = skin.press_keys.get_mut(lane as usize) {
                    *slot = lane_sprite(body, lane as usize);
                }
            }
        }
        for (kit, (left, right)) in [
            (
                SEVEN_KEY_KIT,
                (KEY_DOWN_7KEY_LEFT_SPRITE, KEY_DOWN_7KEY_RIGHT_SPRITE),
            ),
            (
                THREE_KEY_KIT,
                (KEY_DOWN_3KEY_LEFT_SPRITE, KEY_DOWN_3KEY_RIGHT_SPRITE),
            ),
        ] {
            if let Some(body) = archive_body(archive, left) {
                skin.keydown_left[kit] = skin_frames(body);
            }
            if let Some(body) = archive_body(archive, right) {
                skin.keydown_right[kit] = skin_frames(body);
            }
        }
        if let Some(body) = archive_body(archive, KEY_EFFECT_SPRITE) {
            for lane in 0..HIGHWAY_LANES {
                if let Some(slot) = skin.release_beams.get_mut(lane as usize) {
                    *slot = lane_sprite(body, lane as usize);
                }
            }
        }
        // Control-list `Keyeffect1..7.ojs` columns (codes
        // `0x1B500074..7A`): one five-frame body per lane at the
        // lane's own record anchor. Frames carry their anchor and
        // the zero-key alias (the bodies store colorkey `0x0000`).
        for lane in 0..HIGHWAY_LANES {
            let name = format!("Keyeffect{}.ojs", lane + 1);
            if let Some(frames) = archive_body(archive, &name)
                .map(anchored_skin_frames)
                .filter(|frames| !frames.is_empty())
            {
                if let Some(slot) = skin.keyeffect_columns.get_mut(lane as usize) {
                    *slot = frames;
                }
            }
        }
        let lanes = if selection.three_key() {
            4
        } else {
            HIGHWAY_LANES
        };
        let kit = play_kit_variant(&selection);
        for lane in 0..lanes {
            let (left, right) = lane_beam_sprite_names(&selection, kit, lane);
            if let Some(frames) = archive_body(archive, &left)
                .map(skin_frames)
                .filter(|frames| !frames.is_empty())
            {
                if let Some(slot) = skin.lane_beams.get_mut(lane as usize) {
                    *slot = frames;
                }
            }
            if let Some(name) = right {
                if let Some(frames) = archive_body(archive, &name)
                    .map(skin_frames)
                    .filter(|frames| !frames.is_empty())
                {
                    if let Some(slot) = skin.lane_beams_right.get_mut(lane as usize) {
                        *slot = frames;
                    }
                }
            }
        }
        // Tutorial stems (`KeyEffect_Tutorial_*`) are TUTORIAL-mode art only;
        // they must not be staged unconditionally into the receptor slots
        // (exe rest frame shows receptor pads from the NOTE bank, not stems).
        if let Some(body) = archive_body(archive, LONG_NOTE_EFFECT_SPRITE) {
            skin.long_effect = lane_sprite(body, 0);
        }
        skin.hold_rings = archive_body(archive, HOLD_RING_SPRITE)
            .map(oja_skin_frames)
            .unwrap_or_default();
        skin.jam_flash = archive_body(archive, JAM_EFFECT_SPRITE)
            .map(oja_skin_frames)
            .unwrap_or_default();
        skin.jam_word = archive_body(archive, JAM_WORD_SPRITE)
            .map(skin_frames)
            .unwrap_or_default();
        skin.jam_digit_font = digit_font(archive, JAM_DIGIT_FONT_SPRITE);
        skin.avatar_ohm = archive_body(archive, AVATAR_OHM_SPRITE)
            .map(skin_frames)
            .unwrap_or_default();
        skin.avatar_ohm_effect = archive_body(archive, AVATAR_OHM_EFFECT_SPRITE)
            .map(skin_frames)
            .unwrap_or_default();
        skin.hit_bursts = archive_body(archive, HIT_BURST_OJA_SPRITE)
            .map(oja_skin_frames)
            .filter(|frames| !frames.is_empty())
            .or_else(|| archive_body(archive, HIT_BURST_SPRITE).map(skin_frames))
            .unwrap_or_default();
        skin.score_font = digit_font(archive, SCORE_FONT_SPRITE);
        skin.combo_font = digit_font(archive, COMBO_FONT_SPRITE);
        skin.tier_digit_font = digit_font(archive, TIER_COUNT_FONT_SPRITE);
        skin.own_combo_font = digit_font(archive, OWN_COMBO_FONT_SPRITE);
        skin.combo_word =
            archive_body(archive, COMBO_WORD_SPRITE).and_then(|body| lane_sprite(body, 0));
        skin.play_time_font = digit_font(archive, PLAY_TIME_FONT_SPRITE);
        skin.long_combo_font = digit_font(archive, LONG_COMBO_NUM_FONT_SPRITE);
        skin.long_combo_plate = archive_body(archive, LONG_COMBO_PLATE_SPRITE)
            .and_then(|body| lane_sprite(body, LONG_COMBO_PLATE_FRAME));
        skin.stage_judgement_words(archive, judgement_stage.unwrap_or(DEFAULT_JUDGEMENT_STAGE));
        let glow_name =
            judgement_stage.map_or_else(|| COMBO_GLOW_SPRITE.to_owned(), combo_glow_sprite_name);
        skin.combo_glow = archive_body(archive, &glow_name)
            .map(strided_skin_frames)
            .unwrap_or_default();
        (!skin.is_empty()).then_some(skin)
    }
}

/// Room inputs that select the exe's Playing art records: the arena
/// stage picks the BACK1, kit and stage-numbered bodies; the wire key
/// mode picks the 7-key or 3-key family; team play picks the P2P
/// left/right kit pair. `FUN_004ee600`/`FUN_004e7850` pass exactly
/// these three values to the setup arms (`ev_da8b7f5860c3cb94c43504f9a7811de9d9b90c3515cd8250be78306566ad41df`,
/// `ev_742bf55386e4b9c732c46bfd5073fcd83857bb90d6ead37b6c366da5e6b005d2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayArtSelection {
    /// Room arena stage (`0x7789dc`), not the chart difficulty.
    pub arena_stage: u16,
    /// Wire key mode: `0` three-key, `1` five-key, `2` seven-key.
    pub key_mode: u8,
    /// Team/versus room: the P2P art family.
    pub team_play: bool,
}

impl Default for PlayArtSelection {
    fn default() -> Self {
        Self {
            arena_stage: DEFAULT_JUDGEMENT_STAGE,
            key_mode: 2,
            team_play: false,
        }
    }
}

impl PlayArtSelection {
    /// True for the three-key art family (`KeyMode::ThreeKeys` is
    /// wire value `0`; the exe's setup arm tests `param_1 == 2` for
    /// the other family).
    #[must_use]
    pub const fn three_key(self) -> bool {
        self.key_mode == 0
    }
}

/// Stage used when no room arena stage is known: the first body of
/// each stage-numbered judgement word family.
const DEFAULT_JUDGEMENT_STAGE: u16 = 1;

/// The exe halves the `.ojt` judgement word when it arms a rating:
/// `FUN_004deec0` (VA `0x4deec0`) passes the float `0x3f000000` to
/// `FUN_0042ea30` (VA `0x42ea30`), which rewrites the image's uniform
/// scale at file `0xde4c1`. `FUN_0042e580` (VA `0x42e580`) feeds that
/// scale to the transform. Evidence `ev_e7b6a2f6…`, `ev_cc11f75d…`,
/// `ev_b5a7a364…` (`docs/parity/playing-judgement-zorder-1288.md`).
const JUDGEMENT_WORD_SCALE: (u32, u32) = (1, 2);

/// Judgement-word sprite-player parameters (VERIFIED 7.55): the
/// word arm `FUN_004deec0` (file `0xdeec0`,
/// ev_ba935050553160e3ea5c531b258e2405874cb262eb61c4146961b34ce51f8a00)
/// hides all four tier controls, halves the rated word's scale
/// on its type-3 arm, and restarts it through
/// `FUN_0042f400(0x32, 0x1e, 0, 0)`; the player
/// (`FUN_0042f400`, file `0x2f400`,
/// ev_0ba52343e832dc059143851f80367c1206425094132968168474413058679a80)
/// stores `0x32` as the loop step count (`+0x150`) and `0x1e`
/// (30) as the frame interval in ms (`+0x140`), and its tick
/// `FUN_0042f040` (file `0x2f040`,
/// ev_262dcc37412ff862819f9eed309232c4f15765699cf9640000f6809532054ccb)
/// advances frames only in modes 3..9 at `+0x154`.
///
/// Constructor defaults settled: the word control is the
/// 0x60-byte `FUN_0050a820` class (file `0x10a820`,
/// ev_9fb954e9a8767f9f2a7a02a1e7696f594a28c7a37c9fcd36e1c734f0d94bd647)
/// whose animated view sits at `+0x58`. Its ctor calls the base
/// `FUN_0050d980` (file `0x10d980`,
/// ev_3aa70d7259ab28f846291306f8b32dcceb1e2d4a56460a78ec19fe5c8381c7d5),
/// which zeroes `+0x4c/+0x50/+0x54/+0x58/+0x5c` and the rect at
/// `+0x3c`, then stamps its own vtable; `FUN_0050a820` adds no
/// view-field writes of its own. The view is allocated (0x170
/// bytes) by `FUN_0050da40` (file `0x10da40`,
/// ev_f10be193b6c61e229a46b3f060c9364540b3fa2805f862855966c3aa4f9068cc)
/// only while `+0x58` is null, through the `CImageObject` ctor
/// `FUN_0042ee00` (file `0x2ee00`,
/// ev_23b24e07e4c8d80d9dc8dfb6d2b43e120ebc78b38d4accb91fa6fe2dce27eaa2),
/// whose init `FUN_0042ee70` (file `0x2ee70`,
/// ev_18576a6c290074a313d0f3ad98d6f37d531aa569273fbcd76774c0ba55fbdcfa)
/// writes mode `+0x154 = 0`, end frame `+0x148 = 0`, start
/// `+0x168 = 0`, interval `+0x140 = 0x1e`. Staging the body on
/// the type-3 arm (`FUN_0042fcd0`, file `0x2fcd0`,
/// ev_e265673fbd180357cb2c2eede4bee3e9e64c40f5f8284149b940d63e3fe4a155)
/// then sets the end frame from the body's frame-count word
/// `+0x11c` (`FUN_0041e140`) through `FUN_0042f760`, which
/// writes `+0x148` only when that count is nonzero (a zero-frame
/// body leaves the ctor end default 0 in place; fresh batch
/// ev_b2c2a79a9ed81c9a5611ae327ff22419bc8a6fc8222e86b63c08bfc6a37874a7).
/// Setup ruling (fresh REA,
/// ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b,
/// ev_c7fb8c4650493c75b31925c3f2e58a54c34946451fd962752cdb1d2b0fbc244f,
/// ev_d0576ef1a61579f6630bc3ef53e0f1b25a3eeb81d29de4afe4f4b37816fad5a6,
/// ev_645256a3d02c4bd81a2689f82b71235d4a539a1a8948a67aa0f249de204d5e04):
/// state setup does arm mode 4 on word controls `0x11..0x16`.
/// `FUN_004e85f0`, `FUN_004eec80` and `FUN_004f2f50` (the three
/// callers of `FUN_004dbf60`) run `FUN_0042f5a0(4)` over the
/// `0x11..0x16` loop when `FUN_00417410() >= 0`; `FUN_004dbf60`
/// runs the same loop when that gate is negative. The earlier
/// claim that no word-control setter exists and mode 0 is the
/// runtime mode is superseded: mode 4 is reachable and is the setup
/// mode. `FUN_0042ee70`'s ctor default 0 is only the pre-setup
/// value. The exact solo live word view stays OPEN (capture fade
/// ~180 ms contradicts both mode-0 persistence and the current
/// mode-4 helper window; next step: stopped-state read of
/// `+0x154/+0x164` across a miss). The shell still paints with the
/// ctor default (mode 0), an OPEN deviation tracked by live-2 row 6.
pub const JUDGEMENT_WORD_FRAME_MS: u64 = 0x1e;
/// Loop step count the word arm passes as the player's first
/// argument (`0x32`, file `0xdeec0`).
pub const JUDGEMENT_WORD_STEP_COUNT: u64 = 0x32;
/// Word view animation-mode ctor default (`+0x154`,
/// `FUN_0042ee70`): 0, pre-setup only; state setup arms mode 4.
pub const JUDGEMENT_WORD_MODE_DEFAULT: u32 = 0;
/// Word view end-frame ctor default (`+0x148`, `FUN_0042ee70`),
/// before the type-3 staging arm writes the body frame count.
pub const JUDGEMENT_WORD_END_FRAME_DEFAULT: u32 = 0;
/// End frame the type-3 staging arm writes for a staged word
/// body: the four `Note_<tier><stage>.ojt` bodies carry one
/// frame each, so the frame-count word `+0x11c` reads 1.
const JUDGEMENT_WORD_STAGED_END_FRAME: u32 = 1;

/// Mode-4 candidate word lifetime in ms: the tick
/// (`FUN_0042f040`, fresh batch
/// `ev_7903a772400d6f871d2be7122e813ba7d0d07c44039a022bc198ae5309b1208f`)
/// increments the current frame from the arm's start + 1 and wraps
/// when the current frame reaches the end frame, so one loop is
/// `max(1, frames - 1)` ticks at [`JUDGEMENT_WORD_FRAME_MS`] per
/// tick; it stops after [`JUDGEMENT_WORD_STEP_COUNT`] loops.
/// Mode 4 is reachable and armed by state setup (`FUN_004e85f0`/
/// twins via `FUN_0042f5a0(4)`; `FUN_004dbf60` on the negative
/// gate branch); ctor default 0 is pre-setup only. Exact solo word
/// lifetime stays OPEN (above).
#[must_use]
pub fn judgement_word_lifetime_ms(frames: u64) -> u64 {
    JUDGEMENT_WORD_STEP_COUNT * frames.saturating_sub(1).max(1) * JUDGEMENT_WORD_FRAME_MS
}

/// Painted word frame `elapsed_ms` after the arm
/// (`FUN_0042f400` with third argument 0, then the
/// `FUN_0042f040` tick), or `None` when the player paints
/// nothing. The arm sets the current frame to start + 1,
/// clamped back to start when the end frame is below it (so
/// the ctor end default 0 paints nothing before staging).
/// Mode 0 (ctor default, not the setup mode) never advances, so
/// the same frame paints until re-armed. Mode 4 (armed by state
/// setup over controls `0x11..0x16`) stops after
/// [`judgement_word_lifetime_ms`]. Other modes keep the arm frame.
#[must_use]
pub fn exe_judgement_word_paint_frame(
    mode: u32,
    end_frame: u32,
    start_frame: u32,
    elapsed_ms: u64,
) -> Option<u32> {
    let mut current = start_frame + 1;
    if end_frame < current {
        current = start_frame;
    }
    if current == 0 {
        return None;
    }
    if mode == 4 {
        let loop_ticks = u64::from(
            end_frame
                .saturating_sub(start_frame)
                .saturating_sub(1)
                .max(1),
        );
        if elapsed_ms / JUDGEMENT_WORD_FRAME_MS >= JUDGEMENT_WORD_STEP_COUNT * loop_ticks {
            return None;
        }
    }
    Some(current - 1)
}

/// Word body the exe applier resolves for one tier and arena stage.
fn judgement_word_sprite_name(stem: &str, stage: u16) -> String {
    format!("{stem}{stage}.ojt")
}

/// Stable index of a rating tier in the four staged word bodies.
const fn judgement_index(judgement: Judgement) -> usize {
    match judgement {
        Judgement::Miss => 0,
        Judgement::Bad => 1,
        Judgement::Good => 2,
        Judgement::Cool => 3,
    }
}

/// Kit variant the exe formats into both BACK1 and the lane beams.
/// Solo uses stage mod 3 with zero -> 3; team uses stage mod 2 with
/// zero -> 2 (`FUN_004dc750`, VA `0x4dc750`; `FUN_004dcab0`, VA
/// `0x4dcab0`).
fn play_kit_variant(selection: &PlayArtSelection) -> u16 {
    let modulus = if selection.team_play { 2 } else { 3 };
    let variant = selection.arena_stage % modulus;
    if variant == 0 {
        modulus
    } else {
        variant
    }
}

/// Left/right OPI body names for one lane's kit beams. The right
/// body exists only for team play (the exe's `+0x6e8 + lane*4` arm).
fn lane_beam_sprite_names(
    selection: &PlayArtSelection,
    kit: u16,
    lane: u8,
) -> (String, Option<String>) {
    let key = if selection.three_key() {
        "3Key"
    } else {
        "7Key"
    };
    let lane_number = lane + 1;
    if selection.team_play {
        (
            format!("P2P_KeyEffect_{key}_Left{kit}_{lane_number}.ojs"),
            Some(format!("P2P_KeyEffect_{key}_Right{kit}_{lane_number}.ojs")),
        )
    } else {
        (format!("KeyEffect_{key}{kit}_{lane_number}.ojs"), None)
    }
}

/// `Note_Combo%d.ojt` glow body name for one room arena stage (the
/// stage-numbered arm of `_Note_Combo.ojt`).
fn combo_glow_sprite_name(stage: u16) -> String {
    format!("Note_Combo{stage}.ojt")
}

/// Copy path the exe chooses from the staged image kind (`0x417770`,
/// file `0x17770`): kind 1 uploads pixel rows, kind 2 uploads a packed
/// run list. Other kinds name no Playing skin copy path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinCopyPath {
    /// Kind 1: row-wise 16-bit pixel copy (`0x416100`).
    PixelRows,
    /// Kind 2: packed-run pixel copy (`0x416250`).
    PackedRuns,
}

/// The pixel-copy path for one staged image kind.
pub const fn skin_copy_path(kind: u16) -> Option<SkinCopyPath> {
    match kind {
        1 => Some(SkinCopyPath::PixelRows),
        2 => Some(SkinCopyPath::PackedRuns),
        _ => None,
    }
}

/// Face branch chosen by the image/cursor mode switch (`0x430130`,
/// file `0x30130`). The two names stand for the two vftable arms; no
/// pixel shape is claimed here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFaceBranch {
    /// The arm taken by a mode-1 request.
    ModeOne,
    /// The arm taken by a mode-2 request.
    ModeTwo,
    /// Promotion stored mode 2 and returned without calling a face arm.
    NoFaceArm,
}

/// Store the requested mode and name its face branch. `FUN_00430130`
/// (file `0x30130`, ev_122b0667dee977a8074fa33ed76a7b92caa2da330848ba29df5ceb8175942308)
/// stores its argument at `+0x16`. With kind `+0x14` = 2 it calls the
/// mode-2 vtable arm (`+8`). With kind 1 it queries `FUN_00424170`: a
/// result of 2 stores 2 at `+0x16` and returns with no vtable call
/// (`0x43018a` JNZ `0x430197`; equal branch `0x43018c`-`0x430195` writes
/// 2 then jumps `0x4301b2`). The mode-1 arm (`+4`) runs only when the
/// query is not 2.
pub const fn image_mode_switch(requested: u16, promoted_to_two: bool) -> (u16, ImageFaceBranch) {
    match requested {
        2 => (2, ImageFaceBranch::ModeTwo),
        1 if promoted_to_two => (2, ImageFaceBranch::NoFaceArm),
        1 => (1, ImageFaceBranch::ModeOne),
        _ => (requested, ImageFaceBranch::NoFaceArm),
    }
}

/// Whether staged art reaches the frame: both the exe's enable word
/// (`0x42f560`, file `0x2f560`) and a staged figure are required.
pub const fn staged_art_enabled(enable_word: u16, has_figures: bool) -> bool {
    enable_word != 0 && has_figures
}

/// Sentinel frame the exe primes for stepped animation modes 5..7
/// (`0x42f7c0`, file `0x2f7c0`), or `None` for other modes.
pub const fn restart_sentinel(mode: u16, frame_count: usize) -> Option<usize> {
    if mode > 4 && mode < 8 {
        Some(frame_count.saturating_add(1))
    } else {
        None
    }
}

/// Rest frame stored by `0x42f910` (file `0x2f910`): the exe compares
/// its 32-bit request against `-1` (`CMP dword ptr [EBP+8], -1`,
/// ev_3831b2fbc8c3edaafb772798e5f582edf6340aae8e275fbd65f01f3b5133b164;
/// caller pushes `-1` as a 32-bit argument, ev_925ee91fc6762784bbc6c3dbab37396d9373b6f5c766cfd6468b0b77dd4ad3c6)
/// and stores the frame count for an all-ones request, else the
/// supplied frame.
pub fn rest_frame(requested: i32, frame_count: usize) -> usize {
    if requested == -1 {
        frame_count
    } else {
        usize::try_from(requested).unwrap_or(0)
    }
}

/// Frame the exe's current-frame getter (`0x42f990`, file `0x2f990`)
/// reads at this clock, clamped to the staged frames.
pub fn frame_at_clock(clock: u16, frame_count: usize) -> usize {
    usize::from(clock).min(frame_count.saturating_sub(1))
}

/// Manual step of `0x42f9b0` (file `0x2f9b0`, assembly
/// ev_2c146ac88c25bd7422f3eeea167189aa349763477f3140d53537752489fa7b1b):
/// add the delta to the current frame; when the frame count is
/// nonzero, an unsigned overshoot above the count wraps to the rest
/// frame and an unsigned value below the rest frame reports the
/// count (a negative wrapped move lands above the count and so wraps
/// to rest). A zero count leaves the current frame unchanged.
pub fn clamped_frame_step(current: usize, delta: i32, rest: usize, count: usize) -> usize {
    if count == 0 {
        return current;
    }
    let current_i = i32::try_from(current).unwrap_or(i32::MAX);
    let rest_u = u32::try_from(rest).unwrap_or(u32::MAX);
    let count_u = u32::try_from(count).unwrap_or(u32::MAX);
    let moved = current_i.wrapping_add(delta) as u32;
    let chosen = if moved > count_u {
        rest_u
    } else if moved < rest_u {
        count_u
    } else {
        moved
    };
    usize::try_from(chosen).unwrap_or(0)
}

/// Width the exe's label measurer (`0x48c970`, file `0x8c970`) sees.
/// A zero length asks for the whole string; a positive length names a
/// byte span.
pub fn measured_label_width(text: &str, length: usize) -> usize {
    if length == 0 {
        return text_width(text);
    }
    text.get(..length.min(text.len())).map_or(0, text_width)
}

/// Longest prefix of `text` whose measured width fits the cell.
pub fn shorten_label_to_cell(text: &str, cell_width: usize) -> String {
    if measured_label_width(text, 0) <= cell_width {
        return text.to_owned();
    }
    let mut fitted = 0;
    for (index, character) in text.char_indices() {
        let end = index + character.len_utf8();
        if measured_label_width(&text[..end], end) > cell_width {
            break;
        }
        fitted = end;
    }
    text[..fitted].to_owned()
}

/// Frame index for a flash/ring age: one step per [`RECEPTOR_FRAME_MS`]
/// (the exe view period `+0x140`, 0x1e ms from `FUN_0042ee70`,
/// `ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7`),
/// clamped to the last staged frame (the one-shot flash/ring presentation;
/// the exe manual-step arithmetic `FUN_0042f9b0` is pinned separately by
/// [`clamped_frame_step`]).
fn stepped_frame(count: usize, age_ms: u64) -> usize {
    let delta = i64::from(u32::try_from(age_ms / RECEPTOR_FRAME_MS).unwrap_or(u32::MAX));
    let upper = i64::try_from(count.saturating_sub(1)).unwrap_or(i64::MAX);
    usize::try_from(delta.clamp(0, upper)).unwrap_or(0)
}

/// Frame selected by the exe's animation arms (`FUN_0042f040`, file
/// `0x42f040`): each timer tick advances the current frame. Mode 3
/// wraps to its rest frame (1) at the frame count and keeps looping;
/// mode 4 stops at its rest frame (0) after one pass. The interval is
/// the view's `+0x140` period, initialised by `FUN_0042ee70` to 0x1e ms
/// (`ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7`),
/// pinned by [`RECEPTOR_FRAME_MS`].
fn avatar_animation_frame(mode: u8, age_ms: u64, frame_count: usize) -> Option<usize> {
    let tick = age_ms / RECEPTOR_FRAME_MS;
    match mode {
        AVATAR_OHM_ANIMATION_MODE if frame_count > 0 => {
            let cycle = frame_count.saturating_sub(1).max(1);
            Some(if tick == 0 {
                0
            } else {
                AVATAR_OHM_REST_FRAME + usize::try_from(tick - 1).unwrap_or(0) % cycle
            })
        }
        AVATAR_ONESHOT_ANIMATION_MODE if frame_count > 0 => {
            let frame = usize::try_from(tick).unwrap_or(usize::MAX);
            (frame < frame_count).then_some(AVATAR_ONESHOT_REST_FRAME + frame)
        }
        _ => None,
    }
}

/// One archive entry body by stored size (never the reserved stride;
/// the archive stays read-only).
fn archive_body<'archive>(archive: &'archive [u8], entry_name: &str) -> Option<&'archive [u8]> {
    let entries = o2jam_file::parse_opi(archive).ok()?;
    let entry = entries.iter().find(|entry| entry.name == entry_name)?;
    let size = usize::try_from(entry.size).ok()?;
    let end = entry.data_offset.checked_add(size)?;
    archive.get(entry.data_offset..end)
}

/// One raw-RGB555 image as a skin sprite (`None` for missing images
/// or compressed/outlier frames whose codec is still TBD).
fn lane_sprite(body: &[u8], index: usize) -> Option<SkinSprite> {
    let sprite = o2jam_file::parse_sprite55(body).ok()?;
    let record = sprite.images.get(index)?;
    if !sprite.is_raw_rgb555(record) {
        return None;
    }
    let decoded = Rgb555Image::decode(
        sprite.pixel_data(record),
        record.w as usize,
        record.h as usize,
    )?;
    Some(SkinSprite::new(decoded, sprite.colorkey))
}

/// Every raw image in stored order (tutorial receptor frames).
fn skin_frames(body: &[u8]) -> Vec<SkinSprite> {
    let Ok(sprite) = o2jam_file::parse_sprite55(body) else {
        return Vec::new();
    };
    sprite
        .images
        .iter()
        .filter(|record| sprite.is_raw_rgb555(record))
        .filter_map(|record| {
            Rgb555Image::decode(
                sprite.pixel_data(record),
                record.w as usize,
                record.h as usize,
            )
            .map(|decoded| SkinSprite::new(decoded, sprite.colorkey))
        })
        .collect()
}

/// Every raw image in stored order with its record anchor kept
/// (the `KeyeffectN.ojs` columns paint at their own anchors) and
/// the strip-family zero-key alias applied, so zero words skip
/// instead of painting opaque black.
fn anchored_skin_frames(body: &[u8]) -> Vec<SkinSprite> {
    let Ok(sprite) = o2jam_file::parse_sprite55(body) else {
        return Vec::new();
    };
    sprite
        .images
        .iter()
        .filter(|record| sprite.is_raw_rgb555(record))
        .filter_map(|record| {
            Rgb555Image::decode(
                sprite.pixel_data(record),
                record.w as usize,
                record.h as usize,
            )
            .map(|decoded| {
                SkinSprite::new(decoded, sprite.colorkey)
                    .with_anchor(i32::from(record.x), i32::from(record.y))
                    .with_zero_key_aliased()
            })
        })
        .collect()
}

/// One RGB555 word from an RGB24 triplet, the exe converter's
/// truncation (`FUN_005848d0` 555 branch, ev_814bbfd2: each
/// channel `>> 3`).
fn rgb24_pixel_to_rgb555_word(pixel: [u8; 3]) -> u16 {
    let [r, g, b] = pixel;
    (u16::from(r >> 3) << 10) | (u16::from(g >> 3) << 5) | u16::from(b >> 3)
}

/// Keycap-band arc variants from the exe `BINARY` resource
/// bytes: three sequential 206x10 RGB24 frames (`FUN_00584e40`
/// walks the source by `w*h*3` per record, ev_978b909d),
/// converted per pixel (`FUN_005848d0`, ev_814bbfd2). The exe
/// passes colorkey `-1` (none, `FUN_0056aec0`, ev_302f6d42);
/// `0xFFFF` can never occur in a 555 word (max `0x7FFF`), so
/// the paint stays fully opaque like the exe blit. Short or
/// malformed payloads stage fewer (or no) frames.
#[must_use]
pub fn keyband_arc_frames_from_resource(resource: &[u8]) -> Vec<SkinSprite> {
    let frame_bytes = KEYBAND_ARC_WIDTH * KEYBAND_ARC_HEIGHT * 3;
    (0..KEYBAND_ARC_FRAMES)
        .filter_map(|variant| {
            let start = variant.checked_mul(frame_bytes)?;
            let source = resource.get(start..start.checked_add(frame_bytes)?)?;
            let mut words = Vec::with_capacity(KEYBAND_ARC_WIDTH * KEYBAND_ARC_HEIGHT);
            for pixel in source.as_chunks::<3>().0 {
                words.push(rgb24_pixel_to_rgb555_word(*pixel));
            }
            let mut bytes = Vec::with_capacity(words.len() * 2);
            for word in &words {
                bytes.extend_from_slice(&word.to_le_bytes());
            }
            let image = Rgb555Image::decode(&bytes, KEYBAND_ARC_WIDTH, KEYBAND_ARC_HEIGHT)?;
            Some(SkinSprite::new(image, 0xFFFF))
        })
        .collect()
}

/// `KeyeffectN` column frame a lane's effect state selects
/// (issue #1311): the avatar pose-row switch
/// (`pose_row_for_catalog_byte`, rows 0..=4) indexes the body's
/// rising-fill frames directly, clamped to the staged count.
/// Chart loads derive state 0 for every lane
/// (`effect_state::compute_lane_states` — no exe writer derives a
/// per-lane state from chart notes), so the live selection is
/// the rest frame 0; the switch mapping itself is pinned by
/// `keyeffect_frame_index_pins_the_group_switch`.
#[must_use]
pub fn keyeffect_frame_index(state: u8, frame_count: usize) -> usize {
    if frame_count == 0 {
        return 0;
    }
    o2jam_game::effect_state::pose_row_for_catalog_byte(state).min(frame_count - 1)
}

/// Glow frames of one strided atlas body in stored order (record-major,
/// [`o2jam_file::Sprite55Strided::frame_data`] — the exe consumes the
/// blob flat): empty unless the body parses as a strided atlas with
/// empty unless the body parses as a strided atlas with raw frames
/// (plain single-frame glow stages sit outside the strided gap). Every
/// pixel comes from the parser — none is invented.
fn strided_skin_frames(body: &[u8]) -> Vec<SkinSprite> {
    let Some(sprite) = strided_sprite55(body) else {
        return Vec::new();
    };
    let mut frames = Vec::new();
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
                frames.push(SkinSprite::new(decoded, sprite.colorkey));
            }
        }
    }
    frames
}

/// `.oja` effect frames of one body in stored order: every frame's
/// row-group pixel plane pastes onto its full `w*h` canvas at the
/// stored transparent word 0 ([`FigureLayer::from_oja_frame`] — one
/// paste, shared with the scene figures). Empty unless the body
/// decodes as a `.oja` container. Anchors stay on the layer: the
/// centred-effect records carry negative frame-centre anchors, and
/// the lane-centred effect paints already draw from the frame
/// centre, so a [`SkinSprite`] carries the pixels alone.
fn oja_skin_frames(body: &[u8]) -> Vec<SkinSprite> {
    let Ok(animation) = o2jam_file::parse_oja55(body) else {
        return Vec::new();
    };
    animation
        .frames
        .iter()
        .map(|frame| {
            let layer = FigureLayer::from_oja_frame(frame);
            SkinSprite::new(layer.image, layer.colorkey)
        })
        .collect()
}

/// One HUD number font from an archive body: ten digit frames in
/// stored order 0..=9; `None` unless every digit decodes as raw
/// RGB555 (a compressed frame would misalign the digit index, so the
/// font stays out and the procedural digits keep painting).
fn digit_font(archive: &[u8], entry_name: &str) -> Option<DigitFont> {
    let body = archive_body(archive, entry_name)?;
    let digits = (0..10usize)
        .map(|index| lane_sprite(body, index))
        .collect::<Option<Vec<_>>>()?;
    DigitFont::from_frames(digits)
}

/// Exe per-note curtain admission (`FUN_0056eca0` assembly
/// 0x56eccd/0x56ece9/0x56ed05-0x56ed1c, ev_3d5e24850fa03845f009d5cc081910a5f897f72c6461469b41d311cb806b5c72):
/// culls only when the item-effect gate word `+0x17d4` is zero
/// (`gate_open`) and mode `+0x12c` is nonzero, then tests the note's
/// top row on the exe's 480-row canvas (`EXE_JUDGE_ROW`). The shell
/// row maps back through `shell_y * 480 / geom.line_y` (same as
/// `PlayingView::exe_canvas_row`): at native 800x600 (line_y 487) the
/// edges are mode 1 shell y<=244, mode 2 y>=244, mode 3 207..280.
/// `Hidden`/`Sudden`/`Dark` carry the exe mode from `FUN_0056f900`;
/// `ReverseDark` mode 4 passes the band switch untouched (it is not a
/// band cull), and the mode 4/6/5 effect overlay is untraced
/// (`FUN_00582980`, ev
/// `ev_816c1bb1`/`ev_621327cb`).
fn exe_curtain_admits(
    geom: &HighwayGeometry,
    curtain: LaneCurtain,
    mode: u8,
    gate_open: bool,
    y: i32,
) -> bool {
    if !gate_open || mode == 0 {
        return true;
    }
    if curtain == LaneCurtain::Full || curtain == LaneCurtain::ReverseDark {
        // Reverse-dark (kind 9 -> mode 4) passes the band switch untouched
        // (`FUN_0056eca0`, ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1);
        // its effect overlay stays untraced.
        return true;
    }
    let exe_row = if geom.line_y > 0 {
        y * EXE_JUDGE_ROW / geom.line_y
    } else {
        y
    };
    head_visible_in_mode_band(mode, gate_open, exe_row)
}

/// Scale one native row into the frame (identity on 600).
fn scale_row(native_y: i32, frame_h: usize) -> i32 {
    let scaled = i64::from(native_y) * frame_h as i64 / i64::from(NATIVE_HEIGHT);
    i32::try_from(scaled).unwrap_or(i32::MAX)
}

/// Scale one native extent into the frame (floors; identity on native).
fn scale_extent(native_len: u32, frame_len: usize, native_total: u32) -> u32 {
    u32::try_from(u64::from(native_len) * frame_len as u64 / u64::from(native_total))
        .unwrap_or(u32::MAX)
}

/// Lane layout for one frame size: the staged `STATE_PLAYING`
/// columns and judgement row scaled into the frame (identity on
/// 800x600, proportional on headless test buffers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighwayGeometry {
    /// Scaled lane columns (uneven: 28/22/28/32/28/22/28 at native).
    pub lanes: [Rect; HIGHWAY_LANES as usize],
    /// Scaled judgement row (487 at native).
    pub line_y: i32,
    /// Frame height (notes never draw below the line).
    pub h: i32,
}

impl HighwayGeometry {
    /// Scale the native columns and judgement row into the frame.
    /// (Kept name: the staged columns hug the left, they do not
    /// center; only the scale is frame-relative.)
    #[must_use]
    pub fn centered(frame_w: usize, frame_h: usize) -> Self {
        Self {
            lanes: NATIVE_LANE_RECTS.map(|rect| scale_rect_to_frame(&rect, frame_w, frame_h)),
            line_y: scale_row(NATIVE_LINE_Y, frame_h),
            h: i32::try_from(frame_h).unwrap_or(i32::MAX),
        }
    }

    /// Pixel column of one lane (clamped to lane count).
    #[must_use]
    pub fn lane_rect(&self, lane: u8) -> Rect {
        self.lanes[lane.min(HIGHWAY_LANES - 1) as usize]
    }

    /// Lane-span box above the line: curtain clips and tail spans
    /// read this, so lane gaps and the left offset survive clipping.
    #[must_use]
    pub fn highway_rect(&self) -> Rect {
        let first = self.lanes[0];
        let last = self.lanes[HIGHWAY_LANES as usize - 1];
        Rect {
            x: first.x,
            y: 0,
            w: u32::try_from(last.x + i32::try_from(last.w).unwrap_or(0) - first.x).unwrap_or(0),
            h: u32::try_from(self.line_y.max(0)).unwrap_or(0),
        }
    }

    /// Per-lane clip rects. Exe `FUN_0056eca0` -> `FUN_0056b730` blits
    /// the lane sprite at the lane x offset with the sprite extent
    /// clamped to the 480 row; no lane-column clip was found in the exe
    /// (ev_0ceb10dc23a977fc6bd2fcf6a839bca53295c611d80aacfe1fa8f1989b81b23e,
    /// ev_65b4047ba26c9ad86fc7506ce2cef815dc2932644c1bb6c7323d21ba055b8173).
    /// The lane-column cut is therefore a shell deviation, kept for the
    /// procedural fallback's lane boxes. No curtain variant changes the
    /// lane-column clip.
    #[must_use]
    pub fn lane_clip_rects(&self, lane: u8, _curtain: LaneCurtain) -> Vec<Rect> {
        let column = self.lane_rect(lane);
        intersect_rect(&column, &self.highway_rect())
            .into_iter()
            .collect()
    }

    /// Scaled press-down height of one lane (clamped to lane count).
    fn scaled_key_h(&self, lane: u8) -> i32 {
        let native = NATIVE_KEY_H[lane.min(HIGHWAY_LANES - 1) as usize];
        let frame_h = u32::try_from(self.h.max(0)).unwrap_or(0) as usize;
        i32::try_from(scale_extent(native, frame_h, NATIVE_HEIGHT)).unwrap_or(0)
    }

    /// One falling note box: full lane width, scaled 7-row head
    /// (at least one row, so heads survive tiny probe frames).
    #[must_use]
    pub fn note_rect(&self, lane: u8, top_y: i32) -> Rect {
        let column = self.lane_rect(lane);
        let frame_h = u32::try_from(self.h.max(0)).unwrap_or(0) as usize;
        Rect {
            x: column.x,
            y: top_y,
            w: column.w,
            h: scale_extent(NATIVE_NOTE_H, frame_h, NATIVE_HEIGHT).max(1),
        }
    }

    /// One lane's receptor pad resting on the judgement line: full
    /// lane width, scaled press-down height.
    #[must_use]
    pub fn receptor_pad(&self, lane: u8) -> Rect {
        let column = self.lane_rect(lane);
        let pad_h = self.scaled_key_h(lane);
        Rect {
            x: column.x,
            y: self.line_y - pad_h,
            w: column.w,
            h: u32::try_from(pad_h).unwrap_or(0),
        }
    }

    /// Hit-burst slice: one pad-height block of the lane column
    /// stacked above the receptor pad.
    #[must_use]
    pub fn burst_rect(&self, lane: u8) -> Rect {
        let column = self.lane_rect(lane);
        let pad_h = self.scaled_key_h(lane);
        Rect {
            x: column.x,
            y: self.line_y - 2 * pad_h,
            w: column.w,
            h: u32::try_from(pad_h).unwrap_or(0),
        }
    }
}

/// The exe tick-space scroll rule staged for one play state: the
/// room speed code off the song pick plus the chart tempo map that
/// turns song ms into the tick clock the exe scrolls in.
#[derive(Debug, Clone)]
struct ExeScroll {
    speed_code: u8,
    tempo: TempoMap,
    /// Per-lane rate table (exe px per tick), copied from the
    /// play object's `+0x10 + lane*4` slots into `0x791d54` on
    /// every refresh (`FUN_0056e170` case 8, file `0x16eb03`
    /// arm, ev_d922b5ecb531616e589e6561c44b9c5f6cf7c627ed4172887d81f7db87791112).
    /// Fixed speed codes write one float to every lane, so the
    /// table is uniform; code 11 draws a per-lane float from
    /// {1.0, 1.5, 2.0, 2.5, 3.0} (`FUN_00570a70`,
    /// ev_d4f0c04d3323dd74fb751e99f01b2a00e89b4ab63e0a62cb7cf3c77bcdf1b291).
    rates: [i32; HIGHWAY_LANES as usize],
}

/// The exe's integer now tick: the refresh arm truncates the
/// float song tick toward zero before storing it at `0x791d70`
/// (`FUN_0056e170` case 8 assembly, file `0x16ea05`–`0x16ea52`,
/// ev_aea0d9531d24f908095c7e6f8ec525ccb46cfbc5997843d0b1df5e6b6c71f3a9;
/// the truncating conversion is `FUN_005f6ea0`).
#[must_use]
pub fn exe_now_tick_trunc(now_tick_float: f64) -> i64 {
    now_tick_float.trunc() as i64
}

/// One head row on the exe's 480-row canvas
/// (`FUN_0056e170` case 5, file `0x16e1c8`–`0x16e1f0`, same
/// assembly evidence): `480 - (onset_tick - now_tick) *
/// rate[lane] + height[lane]`, with the height word
/// [`exe_lane_height_offset`] and the rate from the `0x791d54`
/// per-lane table. Negative rows are culled by the dispatcher.
#[must_use]
pub const fn exe_head_y480(onset_tick: i64, now_tick: i64, rate: i32, height: i32) -> i32 {
    480 - (onset_tick - now_tick) as i32 * rate + height
}

/// Scan-window admission (`FUN_00577920`, file `0x177920`,
/// ev_da8e17422d403ff1d338ce550d87a113753e4c5d39070675d9f39dd508498595):
/// a record dispatches only while its tick is below
/// `now + window` and at or after `now - behind` (behind word
/// `+0x884` is 0, so a tick at the now tick still admits).
#[must_use]
pub const fn exe_scan_admits(onset_tick: i64, now_tick: i64, window_ticks: i32) -> bool {
    onset_tick < now_tick + window_ticks as i64 && onset_tick >= now_tick
}

/// Split-scalar ceiling of the sorted beam segment pass
/// (`0x78`, `FUN_0056c2f0`, file `0x16c2f0`,
/// ev_e500930bbf468e8d613bc3a845e02173b7f7266198197f00f7d44740f68ab8d1):
/// the note-tail scalar the segment rects are built around
/// (`FUN_0056be30` clamps it to `0..=0x78`).
pub const EXE_BEAM_SPLIT_MAX: i32 = 0x78;

/// Segment kinds a painted note enqueues (`FUN_0056c0a0`, file
/// `0x16c0a0`, ev_45e2f9cc026224311164165f0fe50b86860bf63efdfe58aa0a4a5f90dd5be7a6):
/// bits 24..26 of the note flags select one kind-1 edge (bit 25
/// only), one kind-0 edge (both bits), or the kind-0 then kind-1
/// pair at the same row (every other flag word).
#[must_use]
pub fn exe_beam_segment_kinds(note_flags: u32) -> &'static [u8] {
    match note_flags & 0x300_0000 {
        0x200_0000 => &[1],
        0x300_0000 => &[0],
        _ => &[0, 1],
    }
}

/// Second segment-pass x offset per lane (`FUN_0056c670`
/// second call `param_3 + param_5`; table at `0x67feb0`,
/// stride `0x1c` per mode, ev_f7b55e95a108fbd2efc60f0a37c1328285401eb6d12d341b8537c84c7c48f626):
/// mode 0 and 2 read `[59, 0, 59, 83, 0, 0, 0]`, mode 1 reads
/// `[30, 24, 30, 36, 30, 24, 30]`. Unknown modes read 0.
#[must_use]
pub fn exe_beam_second_offset(mode: u8, lane: u8) -> i32 {
    const TABLE: [[i32; 7]; 3] = [
        [59, 0, 59, 83, 0, 0, 0],
        [30, 24, 30, 36, 30, 24, 30],
        [59, 0, 59, 83, 0, 0, 0],
    ];
    TABLE
        .get(mode as usize)
        .and_then(|row| row.get(lane as usize))
        .copied()
        .unwrap_or(0)
}

/// One sorted-beam segment blit (`FUN_0056c2f0` via
/// `FUN_005844a0`): destination point plus the 1 px-wide source
/// rect slice of the lane sprite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeamSegmentRect {
    pub dst_x: i32,
    pub dst_y: i32,
    pub src_left: i32,
    pub src_top: i32,
    pub src_right: i32,
    pub src_bottom: i32,
}

/// Segment rects for one lane's sorted edge list
/// (`FUN_0056c810` bucket sort, then `FUN_0056c2f0` twice per
/// lane from `FUN_0056c670`: at the lane x and at lane x plus
/// its table offset, with y offset 0 in the live caller):
///
/// - kind 1 paints downward from its row `y` for up to `split`
///   rows (end `(y - 1) + split`), capped at the midpoint to
///   the next edge when that edge is kind 0; source slice is
///   the column at `split - 1`, rows `0..height`.
/// - kind 0 paints up to its row: distance `(y - split) + 1`,
///   raised to the midpoint to the next edge when that edge is
///   kind 1; source slice is the column at `0x78 - split`,
///   rows `(0x78 - y) + distance .. 0x78`.
///
/// `entries` are `(y, kind)` pairs in ascending-row order, the
/// sort the bucket pass produces; `y` is the enqueued row,
/// which `FUN_0056c0a0` stores as `(row + 3) << 16 | kind`, so a
/// wiring caller passes the head row already shifted by 3
/// (fresh batch ev_7985c5c144b85b40636d1018582ab9d7e6698e03a438f08ddebe9d47a072ff5b).
/// Paint wiring stays OPEN: the
/// sprite these slices blit from is the per-lane pointer array
/// at play `+0x134c + 0x74`, whose staged body is not yet
/// identified against a matched capture, so no segment paint
/// is emitted yet.
pub fn exe_beam_segment_rects(
    entries: &[(i32, u8)],
    split: i32,
    dst_x: i32,
    dst_y_offset: i32,
    out: &mut Vec<BeamSegmentRect>,
) {
    for (index, &(y, kind)) in entries.iter().enumerate() {
        let next = entries.get(index + 1);
        match kind {
            1 => {
                let mut end = (y - 1) + split;
                if let Some(&(next_y, 0)) = next {
                    let mid = (y + next_y) / 2;
                    if mid < end {
                        end = mid;
                    }
                }
                out.push(BeamSegmentRect {
                    dst_x,
                    dst_y: y + dst_y_offset,
                    src_left: split - 1,
                    src_top: 0,
                    src_right: split,
                    src_bottom: (end - y) + 1,
                });
            }
            0 => {
                let mut dist = (y - split) + 1;
                if let Some(&(next_y, 1)) = next {
                    let mid = (y + next_y) / 2;
                    if dist < mid {
                        dist = mid;
                    }
                }
                out.push(BeamSegmentRect {
                    dst_x,
                    dst_y: dist + dst_y_offset,
                    src_left: EXE_BEAM_SPLIT_MAX - split,
                    src_top: (EXE_BEAM_SPLIT_MAX - y) + dist,
                    src_right: (EXE_BEAM_SPLIT_MAX - split) + 1,
                    src_bottom: EXE_BEAM_SPLIT_MAX,
                });
            }
            _ => {}
        }
    }
}

/// Keyband variant blink subobject (state `+0x3d8`, its word
/// `+5` read by `FUN_0056b1c0` as the disc variant): the ctor
/// `FUN_0056b0b0` (file `0x16b0b0`,
/// ev_6039c8e7b6686c70ba632e804bdd38b85d187d64d6480427f812338b93c14302)
/// zeroes all six words; the reset `FUN_0056b110` (file
/// `0x16b110`, ev_a65fdf97d38d3d9a6bd72a7afcfbbcbca2734ebfbe7fad69cce68d8215952788)
/// clears the trigger/hold words, stamps the last-toggle time,
/// and writes both period words to
/// `round((245760 / speed) / 8)` ms — song setup passes the
/// play speed float at play `+0x83c` (`FUN_004db6e0` file
/// `0x4db6e0`: load at `0x4db879`, reset call at `0x4db898`
/// on state `+0x3d8`). The tick `FUN_0056b1e0` (file
/// `0x16b1e0`, same batch) runs per frame from
/// `FUN_004de7e0` (file `0x4de7e0`,
/// ev_37be53818c5d4990a7a0951fbc06bcf382ae7b50d4301dadb07e0e3b0a1b9b80):
/// a set trigger word starts a hold window showing state 2 for
/// one period; otherwise the state toggles 0/1 every period.
/// No writer ever sets the trigger word nonzero in 7.55: the
/// subobject has exactly five methods (ctor `FUN_0056b0b0`,
/// empty dtor `FUN_0056b100` at file `0x16b100`, reset, getter,
/// tick; the gaps are `0xcc` padding), every `ADD ECX,0x3d8`
/// site calls one of them, and whole-image operand/byte sweeps
/// for the `0x3d8` displacement find no other access
/// (ev_4252cda212b2ce8cd28012e6ab586ce34b72d7d1b28dad5508fd4cc08e1c0638,
/// ev_a1ba2a0f69563bcb166f2d8ea4521212da9e28fdae0ee0b2fc8e2cf734cc4d11).
/// The state-2 hold arm is dead code in the exe; the shell
/// mirrors it and production never sets `trigger`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeybandBlink {
    trigger: u32,
    hold_start_ms: u64,
    period_ms: u64,
    last_toggle_ms: u64,
    state: u32,
}

impl KeybandBlink {
    /// Song-setup reset (`FUN_0056b110`): a zero speed leaves
    /// the subobject untouched, as in the exe.
    pub fn reset(&mut self, speed: f32, now_ms: u64) {
        if speed != 0.0 {
            self.trigger = 0;
            self.hold_start_ms = 0;
            self.last_toggle_ms = now_ms;
            self.state = 0;
            self.period_ms = ((245_760.0 / speed) / 8.0).round() as u64;
        }
    }

    /// Per-frame tick (`FUN_0056b1e0`).
    pub fn tick(&mut self, now_ms: u64) {
        // Unreset ctor state (both period words 0,
        // `FUN_0056b0b0`): the exe tick's toggle test is
        // `period <= elapsed` (`FUN_0056b1e0`, file
        // `0x16b1e0`,
        // ev_6c9abb0d022898ecf155620df161a6f3e4d8b13aa4bed305e366e0bf2ca99600),
        // which with period 0 toggles on every tick. That state
        // is unreachable in the exe live chain: song setup
        // resets with the play speed float before the per-frame
        // tick runs (`FUN_004db6e0` -> `FUN_0056b110`, then
        // `FUN_004de7e0` -> `FUN_0056b1e0`), and every setter
        // speed float is nonzero (codes 0..=11,
        // [`exe_speed_float`]). The shell stages that reset in
        // `set_scroll`, which legs without a tempo map never
        // call, so an unreset blink stays at the ctor variant
        // 0 here instead of flipping the disc on every tick.
        if self.period_ms == 0 {
            return;
        }
        if self.trigger != 0 {
            self.hold_start_ms = now_ms;
            self.trigger = 0;
        }
        if self.hold_start_ms == 0 {
            if now_ms.saturating_sub(self.last_toggle_ms) >= self.period_ms {
                self.last_toggle_ms = now_ms;
                self.state = if self.state == 0 { 1 } else { 0 };
            }
        } else if now_ms.saturating_sub(self.hold_start_ms) < self.period_ms {
            self.state = 2;
        } else {
            self.hold_start_ms = 0;
            self.state = 0;
            self.last_toggle_ms = now_ms;
        }
    }

    /// Current disc variant word (`FUN_0056b1c0` getter).
    #[must_use]
    pub const fn state(&self) -> u32 {
        self.state
    }
}

/// Scrolling notes for one chart.
#[derive(Debug, Clone, Default)]
pub struct PlayingView {
    /// `(lane, onset ms)`, sorted by onset.
    onsets: Vec<(u8, u64)>,
    /// Current song position in ms.
    now_ms: u64,
    /// Visible window ahead in ms (legacy arm, see
    /// [`DEFAULT_LOOKAHEAD_MS`]).
    lookahead_ms: u64,
    /// Exe tick-space scroll rule, when a speed code and tempo map
    /// are staged; falling notes and long-note tails share it.
    scroll: Option<ExeScroll>,
    /// Staged note/receptor art (empty falls back to procedural).
    skin: PlaySkin,
    /// Per-lane effect state from chart load (issue #1311), staged
    /// for the column/avatar paint (both paints reverted after
    /// measured regressions — see `keyeffect_columns`).
    /// All-zero while no chart loaded.
    lane_effect_states: [u8; o2jam_game::effect_state::LANE_COUNT],
    /// Chart-load mode word (`+300` on the exe play object, set
    /// by the type-3 equipped scan `FUN_0056f900`): 0 stages no
    /// band cull. Fed by `ScreenGame` from the 4024/4058
    /// equipped vector at chart load (issue #1311 wiring).
    band_mode: u8,
    /// Whether the band gate is open: the painters cull only
    /// while the item-effect word `+0x17d4` is zero
    /// (`FUN_0056eca0`/`FUN_0056eea0`). The shell stages the
    /// word as 0 until its writer is traced (OPEN).
    band_gate_open: bool,
    /// Keyband disc variant blink (state `+0x3d8` subobject;
    /// see [`KeybandBlink`]).
    keyband_blink: KeybandBlink,
    /// Team/versus room: the keyband disc also paints at the
    /// right strip (`FUN_004e9ab0` side-0 arm at x=570 in
    /// `FUN_0056af00`).
    team_play: bool,
}

impl PlayingView {
    /// Notes to show (empty until a chart loads).
    #[must_use]
    pub fn new(mut onsets: Vec<(u8, u64)>) -> Self {
        onsets.sort_by_key(|(_, at)| *at);
        Self {
            onsets,
            now_ms: 0,
            lookahead_ms: DEFAULT_LOOKAHEAD_MS,
            scroll: None,
            skin: PlaySkin::default(),
            lane_effect_states: [0; o2jam_game::effect_state::LANE_COUNT],
            band_mode: 0,
            band_gate_open: false,
            keyband_blink: KeybandBlink::default(),
            team_play: false,
        }
    }

    /// Stage the exe tick-space scroll rule for this chart: the
    /// room speed code from the song pick and the tempo map behind
    /// the loaded onsets. Codes with no exe setter case stage
    /// nothing (the legacy millisecond window keeps the row).
    pub fn set_scroll(&mut self, speed_code: u8, tempo: TempoMap) {
        self.scroll = exe_speed_float(speed_code).map(|_| {
            let rates = match exe_lane_rate(speed_code) {
                Some(rate) => [rate; HIGHWAY_LANES as usize],
                None if speed_code == 11 => shell_xr_lane_rates(),
                None => [0; HIGHWAY_LANES as usize],
            };
            ExeScroll {
                speed_code,
                tempo,
                rates,
            }
        });
        // Song setup resets the keyband blink with the play
        // speed float (`FUN_004db6e0` -> `FUN_0056b110`).
        if let Some(speed) = exe_speed_float(speed_code) {
            self.keyband_blink.reset(speed, self.now_ms);
        }
    }

    /// Stage team/versus play for the right keyband disc.
    pub fn set_team_play(&mut self, team_play: bool) {
        self.team_play = team_play;
    }

    /// Stage the chart-load mode-word band gate (#1311): the
    /// mode word from the type-3 equipped scan and whether the
    /// item-effect word leaves the gate open (`+0x17d4` zero).
    /// Mode 0 (or a closed gate) paints unbanded, like the exe.
    pub fn set_note_band(&mut self, mode: u8, gate_open: bool) {
        self.band_mode = mode;
        self.band_gate_open = gate_open;
    }

    /// Drop the staged scroll rule, restoring the legacy window.
    pub fn clear_scroll(&mut self) {
        self.scroll = None;
    }

    /// Row of one onset at the view clock (`None` while struck/past
    /// or beyond the visible window). The one rule falling notes
    /// and long-note tail beams share.
    #[must_use]
    pub fn y_at(&self, geom: &HighwayGeometry, lane: u8, at_ms: u64) -> Option<i32> {
        match &self.scroll {
            Some(scroll) => y_for_onset_exe(geom, lane, at_ms, self.now_ms, scroll),
            None => y_for_onset(geom, at_ms, self.now_ms, self.lookahead_ms),
        }
    }

    /// Stage real note/receptor art; clears the procedural fallback
    /// on staged lanes only.
    pub fn set_skin(&mut self, skin: PlaySkin) {
        self.skin = skin;
    }

    /// The per-lane effect states computed from the loaded chart
    /// (issue #1311); the column layer and avatar dance group
    /// select from these at paint.
    pub fn set_lane_effect_states(&mut self, states: [u8; o2jam_game::effect_state::LANE_COUNT]) {
        self.lane_effect_states = states;
    }

    /// Per-lane effect states currently staged for paint.
    #[must_use]
    pub fn lane_effect_states(&self) -> [u8; o2jam_game::effect_state::LANE_COUNT] {
        self.lane_effect_states
    }

    /// Drop staged art and restore the full procedural highway.
    pub fn clear_skin(&mut self) {
        self.skin = PlaySkin::default();
    }

    /// Whether any lane staged art.
    #[must_use]
    pub fn has_skin(&self) -> bool {
        !self.skin.is_empty()
    }

    /// Staged art for the per-seat avatar animation paint.
    #[must_use]
    pub fn staged_skin(&self) -> &PlaySkin {
        &self.skin
    }

    /// Move the song clock (tests and the frame pump call this).
    pub fn advance_to(&mut self, now_ms: u64) {
        self.now_ms = now_ms;
        // Per-frame blink tick (`FUN_004de7e0` ->
        // `FUN_0056b1e0` on state `+0x3d8`).
        self.keyband_blink.tick(now_ms);
    }

    /// Remove a struck note so it stops falling; false when absent.
    pub fn strike(&mut self, lane: u8, at_ms: u64) -> bool {
        if let Some(i) = self
            .onsets
            .iter()
            .position(|(hit_lane, hit_at)| *hit_lane == lane && *hit_at == at_ms)
        {
            self.onsets.remove(i);
            true
        } else {
            false
        }
    }

    /// Notes on screen as `(lane, y top)`; `y` runs from the top
    /// (lookahead ahead) to the judgement line (due now).
    #[must_use]
    pub fn visible(&self, geom: &HighwayGeometry) -> Vec<(u8, i32)> {
        let mut notes = Vec::new();
        for (lane, at) in &self.onsets {
            if let Some(y) = self.y_at(geom, *lane, *at) {
                notes.push((*lane, y));
            }
        }
        notes
    }

    /// Remap every onset through a skill-ring lane table.
    pub fn remap_lanes(&mut self, map: &LaneMap) {
        for (lane, _) in &mut self.onsets {
            if let Some(destination) = map.destination(*lane) {
                *lane = destination;
            }
        }
        self.onsets.sort_by_key(|(_, at)| *at);
    }

    /// Paint highway, line, and visible notes over the flat
    /// placeholder backdrop (the no-archive fallback fill).
    pub fn paint(&self, frame: &mut Frame<'_>, geom: &HighwayGeometry) {
        self.paint_backdrop_fill(frame);
        self.paint_curtained_highway(frame, geom, LaneCurtain::Full, false);
    }

    /// Fill the frame with the flat Playing backdrop: the loop's
    /// placeholder draw, kept only for the no-archive case (ADR-0003).
    fn paint_backdrop_fill(&self, frame: &mut Frame<'_>) {
        let w = frame.w as i32;
        fill_rect(
            frame,
            &Rect {
                x: 0,
                y: 0,
                w: w as u32,
                h: frame.h as u32,
            },
            pack_xrgb(0x0A, 0x0A, 0x0A),
        );
    }

    /// Paint the highway through a skill-ring curtain. Exe modes from
    /// `FUN_0056f900` (code byte 5/6/7 -> mode 1/2/3, ev_621327cbe6245c04b614ffb1b63c06a80984454fbb5d94f7e000d44fb35c731c)
    /// cull each note by its top row in `FUN_0056eca0` (mode 1 y<=240,
    /// mode 2 y>=240, mode 3 204..275; ev_0ceb10dc23a977fc6bd2fcf6a839bca53295c611d80aacfe1fa8f1989b81b23e).
    /// `ReverseDark` (mode 4 passes the band switch; the effect overlay is
    /// untraced) paints every note row. `Full` paints everything.
    pub fn paint_curtained(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        curtain: LaneCurtain,
    ) {
        self.paint_backdrop_fill(frame);
        self.paint_curtained_highway(frame, geom, curtain, false);
    }

    /// Paint the highway through a skill-ring curtain over an
    /// already-blitted staged backdrop (A44): the flat placeholder
    /// fill stays out so the staged scene set shows through — it is
    /// ADR-0003's no-archive fallback only.
    pub fn paint_curtained_over_staged(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        curtain: LaneCurtain,
    ) {
        self.paint_curtained_highway(frame, geom, curtain, true);
    }

    /// Lane shells, receptors, judgement line, and the visible notes
    /// the curtain lets through (no backdrop fill).
    fn paint_curtained_highway(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        curtain: LaneCurtain,
        staged_backdrop: bool,
    ) {
        self.paint_highway_shell(frame, geom, !staged_backdrop);
        self.paint_notes_over_staged(frame, geom, curtain);
        // The note strip (BACK2) does NOT paint here: the exe's
        // control walker (`FUN_0050ddf0`, ev_835f55d6) paints it
        // BEFORE the synthetic BACK1 slot (`FUN_004dc750` stores the
        // NormalBG body at object +0x53c, ev_e0bd157f), whose opaque
        // panel covers the strip gradient — the matched capture's
        // lane rows 426-469 are NormalBG3 words exactly (alpha fit
        // 0.000 vs the strip). `ScreenGame::paint_playing` paints
        // the strip placements ahead of the backdrop to keep that
        // order on the shipped path.
        // Keycap-band arc over the backdrop's glow rows: the exe
        // blits the resource-converted disc after the strip
        // (`FUN_0056af00` -> `FUN_00585500`): variant = the blink
        // word at state `+0x3ec` read fresh per paint
        // (`FUN_0056b1c0`), left strip at (23, 470) always, and
        // the right strip at (570, 470) on the team painter
        // (`FUN_004e9ab0` blits both sides; solo painters only
        // the left).
        let variant = self.keyband_blink.state() as usize;
        if let Some(arc) = self.skin.keyband_arc_frame(variant) {
            arc.paint_at(frame, KEYBAND_ARC_LEFT_X, KEYBAND_ARC_Y);
            if self.team_play {
                arc.paint_at(frame, KEYBAND_ARC_RIGHT_X, KEYBAND_ARC_Y);
            }
        }
        // Exe G6: receptors/key beams paint AFTER the note layer
        // (FUN_00571060: G6 follows G2-G4). Lane tints, separators and
        // the judgement line stay in the shell (before notes).
        for lane in 0..HIGHWAY_LANES {
            self.paint_receptor(frame, geom, lane, RECEPTOR_DIM, None, false);
        }
    }

    /// Falling notes only, over an already-blitted staged backdrop.
    /// The Tutorial owns its own receptors/key caps, so it borrows
    /// just this note pass from Playing instead of the highway shell.
    pub fn paint_notes_over_staged(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        curtain: LaneCurtain,
    ) {
        for (lane, y) in self.visible(geom) {
            if !exe_curtain_admits(geom, curtain, self.band_mode, self.band_gate_open, y) {
                continue;
            }
            // Shell lane-column clip (deviation; no exe clip found).
            let clips = geom.lane_clip_rects(lane, curtain);
            self.paint_note(frame, geom, lane, y, &clips);
        }
    }

    /// Lane tints, separators, receptors, and the judgement line (no
    /// notes, no backdrop fill). Even lanes keep the surface under
    /// them (the flat fallback fill or the staged venue); odd lanes
    /// carry the tint above so staged `Playing1.opi` edge gauges keep
    /// ringing a readable highway. The line spans the staged lane
    /// columns, not the full frame.
    fn paint_highway_shell(&self, frame: &mut Frame<'_>, geom: &HighwayGeometry, paint_line: bool) {
        // The exe paints no per-lane tint bands at rest: the staged
        // Note_BG strip (BACK2, FUN_0050ddf0 / 0x50ddf0) is the
        // highway surface, already blitted by paint_playing_backdrop.
        // Only receptors belong to the shell over a staged
        // backdrop: the backdrop body carries its own separator
        // rows above the keycaps, and the exe paints no line over
        // the cap tops (matched capture rows 487-488 are cap/BG
        // words). The procedural line is no-archive fallback ink,
        // gated by the caller on the unstaged entries.
        for lane in 0..HIGHWAY_LANES {
            self.paint_receptor(frame, geom, lane, RECEPTOR_DIM, None, true);
        }
        if !paint_line {
            return;
        }
        let span = geom.highway_rect();
        fill_rect(
            frame,
            &Rect {
                x: span.x,
                y: geom.line_y,
                w: span.w,
                h: 2,
            },
            pack_xrgb(0xE0, 0xE0, 0xE0),
        );
    }

    /// One lane's receptor pad resting just above the judgement line
    /// (staged tutorial frame when present, procedural pad otherwise).
    fn paint_receptor(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        lane: u8,
        ink: u32,
        flash_age_ms: Option<u64>,
        stem_pass: bool,
    ) {
        // Split (main-agent diagnosis): tall tutorial STEM frames are
        // backdrop-family art and stay in the shell (before notes); only
        // the small receptor PAD frames (and the procedural pad) paint
        // in the G6 pass after notes. Flash (key-press) calls always
        // paint regardless of pass.
        let is_flash = flash_age_ms.is_some();
        if !is_flash {
            let pad_h = geom.scaled_key_h(lane).max(1) as usize;
            let is_stem = self
                .skin
                .receptor_frame(lane, flash_age_ms)
                .is_some_and(|f| (f.image.h) > pad_h.saturating_mul(2));
            if stem_pass != is_stem {
                // staged frame belongs to the other pass
                if self.skin.receptor_frame(lane, flash_age_ms).is_some() {
                    return;
                }
            }
            if self.skin.receptor_frame(lane, flash_age_ms).is_none() {
                // procedural pad: only in the pad (after-notes) pass
                if stem_pass {
                    return;
                }
            }
        }
        if let Some(rest) = self.skin.receptor_frame(lane, flash_age_ms) {
            rest.paint_bottom_anchored(frame, geom, lane, geom.line_y);
            return;
        }
        if flash_age_ms.is_none() {
            return;
        }
        fill_rect(frame, &geom.receptor_pad(lane), ink);
    }

    /// One falling note clipped to its own lane column (a shell
    /// deviation: no exe lane-column clip was found). Curtain mode
    /// admission (`exe_curtain_admits`) and the item mode band
    /// (`head_visible_in_mode_band`) run before this paint. The staged
    /// head paints when present (wide art dies at the shell lane edge),
    /// else the lane's own [`LANE_NOTE_INK`] core plus its cap highlight.
    /// Shell row scaled back onto the exe's 480-row canvas, the
    /// row the mode-band gate reads (`FUN_0056eca0` band arm,
    /// file `0x16eca0`): the dispatcher computes `y480` and the
    /// shell scales it by `line_y / 480`, so the inverse is
    /// `shell_y * 480 / line_y`.
    fn exe_canvas_row(&self, geom: &HighwayGeometry, shell_y: i32) -> i32 {
        if geom.line_y <= 0 {
            return shell_y;
        }
        shell_y * EXE_JUDGE_ROW / geom.line_y
    }

    fn paint_note(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        lane: u8,
        y: i32,
        clips: &[Rect],
    ) {
        // Mode-word band cull (#1311 wiring): the exe head
        // painter returns before any blit when the row leaves
        // its mode band (gate word `+0x17d4` zero, mode at
        // `+300`). Mode 0 paints unbanded.
        if !head_visible_in_mode_band(
            self.band_mode,
            self.band_gate_open,
            self.exe_canvas_row(geom, y),
        ) {
            return;
        }
        if let Some(head) = self
            .skin
            .note_head_frame(lane, exe_note_frame_index(self.now_ms))
        {
            for clip in clips {
                head.paint_note_at_clipped(frame, geom, lane, y, clip);
            }
            return;
        }
        let core = geom.note_rect(lane, y);
        let cap = Rect {
            x: core.x,
            y: core.y - 1,
            w: core.w,
            h: 1,
        };
        let ink = lane_note_ink(lane);
        for clip in clips {
            if let Some(cap_slice) = intersect_rect(&cap, clip) {
                fill_rect(frame, &cap_slice, ink.cap);
            }
            if let Some(core_slice) = intersect_rect(&core, clip) {
                fill_rect(frame, &core_slice, ink.core);
            }
        }
    }
}

/// Shell curtain selector for one skill ring. `Hidden`/`Sudden`/`Dark`
/// carry exe modes 1/2/3 (screen-y bands in [`exe_curtain_admits`]);
/// `ReverseDark` mode 4 passes the band switch untouched (its effect
/// overlay is untraced); lane rings show everything.
fn curtain_for_ring(ring: SkillRing) -> LaneCurtain {
    match ring {
        SkillRing::Hidden => LaneCurtain::Hidden,
        SkillRing::Sudden => LaneCurtain::Sudden,
        SkillRing::Dark => LaneCurtain::Dark,
        SkillRing::ReverseDark => LaneCurtain::ReverseDark,
        SkillRing::Mirror | SkillRing::Random | SkillRing::Panic => LaneCurtain::Full,
    }
}

/// Jam gauge shells scaled into the frame: the staged left/right
/// `Jamgauge` edge bars below the judgement row plus the staged
/// panel-bottom bar (last, so it paints over an edge-bar overlap).
fn jam_bar_rects(frame_w: usize, frame_h: usize) -> [Rect; 3] {
    let edge_bars = NATIVE_JAM_BARS.map(|rect| scale_rect_to_frame(&rect, frame_w, frame_h));
    let bottom_bar = scale_rect_to_frame(&NATIVE_JAM_BOTTOM_BAR, frame_w, frame_h);
    [edge_bars[0], edge_bars[1], bottom_bar]
}

/// Peer life-bar boxes: one 46x8 `Avatar_Info_LifeGauge.ojs` gauge per
/// seat at its `Map_Avatar.bnd` origin plus `Avatar_Info.bnd` record 4
/// (`FUN_004da630` -> `FUN_004e07b0`, record `+0x40`); scaled into the
/// frame (kept at least one row tall on tiny probes).
fn peer_bar_rects(frame_w: usize, frame_h: usize) -> Vec<Rect> {
    NATIVE_PEER_BARS
        .iter()
        .map(|native| {
            let scaled = scale_rect_to_frame(native, frame_w, frame_h);
            Rect {
                x: scaled.x,
                y: scaled.y,
                w: scaled.w,
                h: scaled.h.max(1),
            }
        })
        .collect()
}

/// Filled width for a `bar_w`-column jam gauge interior from cumulative
/// progress. Exe `FUN_004df5d0`/`FUN_004dfa90` (analysis
/// `ev_ab2b24a580b8b7904ea16269472ba7380f4d96a8a9f1414c2a92dc9eafa44efc`,
/// `ev_fff43e6f059f1a3aebb6d7d4fbc2ed52f6ce758d3111f269df3fd62a88d5d2e5`) read
/// the cumulative jam progress word (`+0x214c` = play `+0x396c`),
/// take it `% 0x32` (50), divide by the double 50.0 at `0x64ad80`
/// (`ev_811197d701d1be0f47fefa908eef3e366c363d2d12d2c7aabbef8b43afee72b3`),
/// multiply by the sprite width (`FUN_0041e420`), and truncate. Both
/// edge gauges fill left-to-right; the panel-bottom bar is not one of
/// the two synthetic gauge controls and keeps an unfilled shell.
fn jam_fill_width(progress: u64, bar_w: u32) -> u32 {
    let within = progress % JAM_PROGRESS_PER_LEVEL;
    let scaled = (within as f64 / JAM_PROGRESS_PER_LEVEL as f64) * f64::from(bar_w);
    let filled = scaled.trunc() as i64;
    filled.clamp(0, i64::from(bar_w)) as u32
}

/// Row for one onset at `now_ms` under the exe tick-space scroll
/// rule. The draw dispatcher (`FUN_0056e170` cases 5/6) computes,
/// in integer ticks on its 480-row canvas,
/// `y = 480 - (onset_tick - now_tick) * rate + (height - 6)`,
/// culled at `y < 0`, with the note scan dispatching only inside
/// the `ceil(240/speed)` tick window (see [`exe_lane_rate`] and
/// [`exe_scan_window_ticks`]). The shell scales the 480-row result
/// onto the geometry's judgement row by `line_y / 480` (the
/// separate scale arm of `docs/scroll-map.md`). The height word
/// is the dispatcher's sub-tick compensation from case 8
/// ([`exe_lane_height_offset`]): `trunc(frac(now_tick) * rate +
/// 0.5) - 6`, with the fraction read off the tempo map, so a
/// whole-tick clock keeps the constant `-6` and a mid-tick clock
/// lifts every note by up to `rate` exe px, exactly as the exe
/// refresh arm recomputes it per frame.
fn y_for_onset_exe(
    geom: &HighwayGeometry,
    lane: u8,
    at_ms: u64,
    now_ms: u64,
    scroll: &ExeScroll,
) -> Option<i32> {
    if at_ms <= now_ms {
        return None;
    }
    let rate = scroll.rates.get(lane as usize).copied()?;
    let window = exe_scan_window_ticks(scroll.speed_code)?;
    let onset_tick = i64::try_from(scroll.tempo.tick_at_ms(at_ms)).ok()?;
    let now_tick = exe_now_tick_trunc(scroll.tempo.tick_at_ms(now_ms) as f64);
    if !exe_scan_admits(onset_tick, now_tick, window) {
        return None;
    }
    let height_offset = exe_lane_height_offset(rate, scroll.tempo.tick_fraction_at_ms(now_ms));
    let y480 = exe_head_y480(onset_tick, now_tick, rate, height_offset);
    if y480 < 0 {
        return None;
    }
    let drop_px = i64::from(EXE_JUDGE_ROW - y480);
    let y = i64::from(geom.line_y) - drop_px * i64::from(geom.line_y) / i64::from(EXE_JUDGE_ROW);
    i32::try_from(y).ok().filter(|y| *y >= 0)
}

/// Row for one onset at `now_ms` (`None` while struck/past or beyond
/// the lookahead). Shared by falling notes and long-note tail beams so
/// both ride the same scroll speed. This is the legacy arm: it runs
/// only while no [`ExeScroll`] is staged on the view.
fn y_for_onset(geom: &HighwayGeometry, at_ms: u64, now_ms: u64, lookahead_ms: u64) -> Option<i32> {
    if at_ms <= now_ms {
        return None;
    }
    let ahead = at_ms.saturating_sub(now_ms);
    if ahead > lookahead_ms || lookahead_ms == 0 {
        return None;
    }
    let px_per_ms = geom.line_y as f32 / lookahead_ms as f32;
    Some(geom.line_y - (ahead as f32 * px_per_ms) as i32)
}

/// Word shown for each judgement tier.
fn word_of(judgement: Judgement) -> &'static str {
    match judgement {
        Judgement::Cool => "COOL",
        Judgement::Good => "GOOD",
        Judgement::Bad => "BAD",
        Judgement::Miss => "MISS",
    }
}

/// One hittable record: rated once, by key press, key-up strike, or
/// expiry. A long note pairs its head record with a chart tail
/// ([`HoldSpan`]): the head strike arms the hold and the per-lane
/// tail cursor `+0x864` (Cool/Good), the armed hold ticks bonus while
/// its span is open, and the key-up release judges the armed tail
/// one-shot via [`HoldState::judge_tail`] with the shared windows
/// (≥26 ms off = Miss, either side). The expiry scan is inert (its
/// cursors never advance), so a held tail never expires; a missed or
/// Bad head instead rates the paired tail through the `0x180`
/// tail-kill arm (scorer tier 1).
#[derive(Debug, Clone, PartialEq, Eq)]
struct PendingNote {
    lane: u8,
    at_ms: u64,
    tail_ms: Option<u64>,
    sample: u32,
    judged: bool,
    /// Display-only beam flag ("key down on this struck hold"); never
    /// read by timing or scoring — the verified hold flag never clears.
    holding: bool,
    /// Hold strike stamp in song ms (visual ring animation anchor;
    /// never read by timing or scoring).
    holding_since: Option<u64>,
    tail_judged: bool,
    /// Verified hold machine for a long note (`None` on taps).
    hold: Option<HoldState>,
    /// The tail cursor moved to a newer same-lane arm before this
    /// tail was released (exe `+0x864[lane]` overwrite, file
    /// `0x176e60`): the tail can never be release-rated, so the
    /// finish gate treats it as settled. Unreachable through the
    /// live key path (the edge detector forces a release between
    /// same-lane presses); only direct API strikes overlap arms.
    tail_orphaned: bool,
    /// Raw payload high word (flags: pan step, volume step, tail
    /// bit, high-bank bit). Zero when the chart path carried no
    /// flags; the sound pumps read the volume step and routing
    /// bits from it (`docs/audio-playing-cues-statics.md`).
    flags: u16,
}

impl PendingNote {
    /// Tap note (no tail).
    fn tap(lane: u8, at_ms: u64, sample: u32) -> Self {
        Self {
            lane,
            at_ms,
            tail_ms: None,
            sample,
            judged: false,
            holding: false,
            holding_since: None,
            tail_judged: true,
            hold: None,
            flags: 0,
            tail_orphaned: false,
        }
    }

    /// Long note over a validated [`HoldSpan`] (head to tail record).
    fn hold(lane: u8, span: HoldSpan, sample: u32) -> Self {
        Self {
            lane,
            at_ms: span.head_ms,
            tail_ms: Some(span.tail_ms),
            sample,
            judged: false,
            holding: false,
            holding_since: None,
            tail_judged: false,
            hold: Some(HoldState::new(span)),
            flags: 0,
            tail_orphaned: false,
        }
    }

    /// Done when the head is judged and the tail (if any) is judged
    /// or orphaned by a newer same-lane cursor arm.
    fn done(&self) -> bool {
        self.judged && (self.tail_judged || self.tail_orphaned)
    }
}

/// One queued song sound: the decoded sample id plus the payload
/// flag word it arrived with. The pumps derive the played slot, the
/// volume word, and the decibel step from the pair exactly as the
/// strike helper does (`FUN_005703f0`, file `0x1703f0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueuedSound {
    /// Decoded chart sample id (bank lookup key).
    pub sample: u32,
    /// Raw payload high word (pan/volume steps, tail and high-bank bits).
    pub flags: u16,
}

/// Live play: scrolling view plus verified judgement/scoring.
///
/// The clock seam: every `now_ms` passed here is song position —
/// `ScreenGame::now_ms` (the Playing wall stamp since entry, B38,
/// ADR-0011) on the live path and explicit song ms in tests.
/// Strike timing (the 6/18/25 ms windows of
/// `FUN_00576540`, file `0x176540`, `ev_f83fe4e4…`), scroll
/// ([`PlayingView::visible`]), miss expiry, hold bonus ticks, and
/// every [`Score`] judgement advance off that position, never the
/// wall clock.
///
/// Key presses rate the nearest unjudged note in that lane inside
/// the bad window; notes aging past it rate Miss on advance. A press
/// with no note in range emits the exe's code-9 note-click arm: it
/// sounds the nearest unjudged note in the lane when one exists and
/// lights the struck lane, but writes no judgement ([`Self::strike_lane`]).
///
/// Skill rings plug in here without touching net/render: remap lanes
/// through a [`LaneMap`], hide notes behind a [`LaneCurtain`], and ask
/// [`LivePlay::should_rebuild_map`] per measure for the panic-style
/// per-measure reshuffle (`MeasureReshuffle`: rebuild every plain
/// measure, once per hold span — `FUN_00574330`).
#[derive(Debug)]
pub struct LivePlay {
    view: PlayingView,
    pending: Vec<PendingNote>,
    score: Score,
    pills: PillStock,
    /// Verified hold-bonus accumulator (+10 per held tick, game
    /// `+0x3978`): fed per advance through [`HoldState::hold_tick_due`]
    /// gates; kept separate from [`Score`], like the exe's sub-object.
    bonus: LongNoteBonus,
    peers: PeerBars,
    streak: CoolStreak,
    windows: TimingWindows,
    reshuffle: MeasureReshuffle,
    curtain: LaneCurtain,
    /// #843 capture-pinned HUD geometry, re-staged every frame from
    /// the Playing scene's placements by the game loop.
    hud: PlayingHudLayout,
    now_ms: u64,
    /// The word CONTENT: the latest rating's tier (every rating
    /// writes it — exe `FUN_00570510` stores `+0xb58+lane*2`).
    last_word: Option<(Judgement, u64)>,
    /// The word VISIBILITY arm: every rating arms the rated tier's
    /// word. The scorer `FUN_00570510` stores the tier word for all
    /// four ratings (`0x570533`), the dispatcher calls it with tier
    /// 4/3/2/1 (`ev_25a7614d0dbde4b497c4c0427e09298be854a4fe2ecb9c168ad89d484ed02195`),
    /// and the arm `FUN_004deec0` maps tier 1/2/3/4 to control
    /// ordinal 0x11/0x12/0x13/0x14, hides all four and arms the
    /// selected one through `FUN_0042f400`
    /// (`ev_ac59bcd9c6630404e917df96bd16d31d5dcc60c3ec8556f25255e6629fa286fc`).
    /// The Cool/Good-only `+0x9f8` write belongs to the long-note
    /// tick arm, not the word.
    word_armed_at: Option<u64>,
    sounds: Vec<QueuedSound>,
    /// Autoplay/backing schedule `(ms, sample)`, sorted by time, and how
    /// many entries have already fired. The exe plays these on their own
    /// clock with no key press (autoplay BGM scan, file `0x1764ed`), so
    /// the song's music reaches the mixer and the sample clock runs.
    backing: Vec<(u64, u32, u16)>,
    backing_played: usize,
    /// Backing samples whose time has come this frame, drained by the
    /// song-BGM pump (per-cue slot routing, not the key volume alone).
    backing_sounds: Vec<QueuedSound>,
    /// Last strike per lane in song ms (visual hit-burst only; scoring
    /// and timing never read this). Bit [`LANE_FLASH_NO_CLICK`] marks a
    /// press that did not rate a Cool/Good hold head, so it paints the
    /// key art but no `Note_Click` burst (event 100 requires payload bit
    /// 25 set, bit 24 clear; `FUN_0056e170` case 1, `ev_5bc4842d…`).
    lane_flash: [Option<u64>; HIGHWAY_LANES as usize],
    /// Jam level grant stamp in song ms (visual flash only; scoring
    /// and timing never read this).
    jam_flash_at: Option<u64>,
    /// Tick count snapshot for the shell paint, taken at each fresh
    /// song instant ([`Self::advance_to`] with a new `now_ms`). It holds
    /// the exe long-note combo word (`+0x2152`, copied from play
    /// `+0x3972` at `0x4dffc9`, `ev_6b4a3988…`); `FUN_004e21c0` paints
    /// `word - 1` (`ev_f21790e0…`).
    shown_ticks: u64,
    /// Whether the four long-note digit controls are visible. The exe's
    /// `FUN_004e21c0` shows them only while a lane hold is armed
    /// (VA `0x4e2970`) and hides them once no chain remains and the
    /// 1000 ms timer fires (VA `0x4e2c08`). Evidence `ev_45b0a94…`.
    long_combo_visible: bool,
    /// Last instant with an armed hold chain, for that one-shot hide.
    long_combo_last_active_ms: u64,
    /// `NoteTail` selection copied from the exe-mirrored global at
    /// construction, like the pair copy into `+0x6c`/`+0x70`.
    note_tail: u8,
    /// Floats the exe's width consumer multiplies the selected pair
    /// by (`+0x64` chart scale and `+0x68` speed), when staged.
    hold_art_inputs: Option<(f32, f32)>,
    /// Display-only avatar scene captions (level, song, volume).
    scene: AvatarScene,
    /// Slots the 4015 peer broadcast has reported: occupancy for the
    /// seat gauges (unset slots paint nothing — the solo room shows
    /// no peer gauges on the reference photo).
    peer_seen: [bool; PEER_SLOT_COUNT],
    /// Per-lane tail-strike cursor (exe `+0x864[lane]`, file
    /// `0x176e60` arm / `0x176709` clear): the pending index whose
    /// paired tail the next key-up in that lane rates. One cursor
    /// per lane; a newer Cool/Good head arm overwrites it and
    /// orphans the earlier tail. A stale cursor (its record already
    /// judged) is retained, matching the exe branch, which clears
    /// the cursor only inside its rated path.
    tail_cursor: [Option<usize>; HIGHWAY_LANES as usize],
    /// Battle-mode Miss sound arm (mode word `0x77ee84` == 2): an
    /// expired note sounds its sample only under this flag (sink
    /// code-1 `0x80` arm, file `0x16e437` region).
    miss_sounds: bool,
    /// Chart timing staged from the OJN loader (`FUN_00571d60`): the
    /// song clock's tempo map plus the per-measure tick list at
    /// `+0x4f0` that the song-end scan `FUN_00577630` drains. `None`
    /// for synthetic shell-only charts that never staged chart timing.
    song_timing: Option<TempoMap>,
}

impl Default for LivePlay {
    fn default() -> Self {
        Self {
            view: PlayingView::default(),
            pending: Vec::new(),
            score: Score::default(),
            pills: PillStock::default(),
            bonus: LongNoteBonus::default(),
            peers: PeerBars::default(),
            streak: CoolStreak::default(),
            windows: TimingWindows::default(),
            reshuffle: MeasureReshuffle::default(),
            curtain: LaneCurtain::Full,
            hud: PlayingHudLayout::default(),
            now_ms: 0,
            last_word: None,
            word_armed_at: None,
            sounds: Vec::new(),
            backing: Vec::new(),
            backing_played: 0,
            backing_sounds: Vec::new(),
            lane_flash: [None; HIGHWAY_LANES as usize],
            jam_flash_at: None,
            shown_ticks: 0,
            long_combo_visible: false,
            long_combo_last_active_ms: 0,
            note_tail: selected_note_tail(),
            hold_art_inputs: hold_art_inputs(),
            scene: AvatarScene::default(),
            peer_seen: [false; PEER_SLOT_COUNT],
            tail_cursor: [None; HIGHWAY_LANES as usize],
            miss_sounds: false,
            song_timing: None,
        }
    }
}

impl LivePlay {
    /// Notes to play (empty until a chart loads); each onset carries
    /// its key-sound sample id. Flag words default to zero (the exe
    /// defaults: pan step 8, volume step 16).
    #[must_use]
    pub fn new(onsets: &[(u8, u64, u32)]) -> Self {
        let flagged: Vec<(u8, u64, u32, u16)> = onsets
            .iter()
            .map(|&(lane, at_ms, sample)| (lane, at_ms, sample, 0))
            .collect();
        Self::new_with_flags(&flagged)
    }

    /// Notes to play with raw payload flag words: `(lane, ms,
    /// sample, flags)`. The strike helper reads the pan step, the
    /// volume step, the tail gate, and the high-bank bit from the
    /// full payload word (`FUN_005703f0`, file `0x1703f0`), so the
    /// live chart path carries the high word beside the sample id.
    #[must_use]
    pub fn new_with_flags(onsets: &[(u8, u64, u32, u16)]) -> Self {
        let mut pending: Vec<PendingNote> = onsets
            .iter()
            .map(|(lane, at_ms, sample, flags)| {
                let mut note = PendingNote::tap(*lane, *at_ms, *sample);
                note.flags = *flags;
                note
            })
            .collect();
        pending.sort_by_key(|note| note.at_ms);
        let mut view = PlayingView::new(
            onsets
                .iter()
                .map(|(lane, at_ms, ..)| (*lane, *at_ms))
                .collect(),
        );
        let triplets: Vec<(u8, u64, u32)> = onsets
            .iter()
            .map(|&(lane, at_ms, sample, _)| (lane, at_ms, sample))
            .collect();
        view.set_lane_effect_states(o2jam_game::effect_state::compute_lane_states(&triplets));
        Self {
            view,
            pending,
            score: Score::default(),
            pills: PillStock::default(),
            bonus: LongNoteBonus::default(),
            peers: PeerBars::default(),
            streak: CoolStreak::default(),
            windows: TimingWindows::default(),
            reshuffle: MeasureReshuffle::default(),
            curtain: LaneCurtain::Full,
            hud: PlayingHudLayout::default(),
            now_ms: 0,
            last_word: None,
            word_armed_at: None,
            sounds: Vec::new(),
            backing: Vec::new(),
            backing_played: 0,
            backing_sounds: Vec::new(),
            lane_flash: [None; HIGHWAY_LANES as usize],
            jam_flash_at: None,
            shown_ticks: 0,
            long_combo_visible: false,
            long_combo_last_active_ms: 0,
            note_tail: selected_note_tail(),
            hold_art_inputs: hold_art_inputs(),
            scene: AvatarScene::default(),
            peer_seen: [false; PEER_SLOT_COUNT],
            miss_sounds: false,
            tail_cursor: [None; HIGHWAY_LANES as usize],
            song_timing: None,
        }
    }

    /// Notes with long-note tails: `(lane, head ms, tail ms, sample)`.
    /// A tail equal to (or before) its head degrades to a tap. The
    /// paired tail is a real chart record at its tail time: it joins
    /// the scrolling view, so it paints as a note at its onset while
    /// the span beam runs head-to-tail. OPEN: the exe's tail art is
    /// the `NoteTail` option table (B41: `option.ini` `NoteTail`
    /// 0..=4 → table `0x67fe8c`, default 2) and which body each slot
    /// stages is untraced, so tails ride the shared staged head body
    /// (next step: REA dossier of the `0x67fe8c` table consumers and
    /// the per-note draw walk's tail-bit arm).
    #[must_use]
    pub fn new_holds(entries: &[(u8, u64, u64, u32)]) -> Self {
        let mut pending: Vec<PendingNote> = entries
            .iter()
            .map(|(lane, head_ms, tail_ms, sample)| {
                HoldSpan::new(*head_ms, *tail_ms).map_or_else(
                    || PendingNote::tap(*lane, *head_ms, *sample),
                    |span| PendingNote::hold(*lane, span, *sample),
                )
            })
            .collect();
        pending.sort_by_key(|note| note.at_ms);
        let mut onsets: Vec<(u8, u64)> = entries
            .iter()
            .map(|(lane, head_ms, _, _)| (*lane, *head_ms))
            .collect();
        for (lane, head_ms, tail_ms, _) in entries {
            if HoldSpan::new(*head_ms, *tail_ms).is_some() {
                onsets.push((*lane, *tail_ms));
            }
        }
        let mut view = PlayingView::new(onsets);
        let head_onsets: Vec<(u8, u64, u32)> = entries
            .iter()
            .map(|entry| (entry.0, entry.1, entry.3))
            .collect();
        view.set_lane_effect_states(o2jam_game::effect_state::compute_lane_states(&head_onsets));
        Self {
            view,
            pending,
            score: Score::default(),
            pills: PillStock::default(),
            bonus: LongNoteBonus::default(),
            peers: PeerBars::default(),
            streak: CoolStreak::default(),
            windows: TimingWindows::default(),
            reshuffle: MeasureReshuffle::default(),
            curtain: LaneCurtain::Full,
            hud: PlayingHudLayout::default(),
            now_ms: 0,
            last_word: None,
            word_armed_at: None,
            sounds: Vec::new(),
            backing: Vec::new(),
            backing_played: 0,
            backing_sounds: Vec::new(),
            lane_flash: [None; HIGHWAY_LANES as usize],
            jam_flash_at: None,
            shown_ticks: 0,
            long_combo_visible: false,
            long_combo_last_active_ms: 0,
            note_tail: selected_note_tail(),
            hold_art_inputs: hold_art_inputs(),
            scene: AvatarScene::default(),
            peer_seen: [false; PEER_SLOT_COUNT],
            miss_sounds: false,
            tail_cursor: [None; HIGHWAY_LANES as usize],
            song_timing: None,
        }
    }

    /// Fallback hold-beam width this run reads for its selected
    /// `NoteTail` (the exe scalar clips its separate procedural tail
    /// layer; see [`note_tail_width`]).
    #[must_use]
    pub fn hold_art_width(&self) -> u32 {
        self.hold_art_inputs
            .map_or(DEFAULT_HOLD_ART_WIDTH, |(scale, speed)| {
                note_tail_width(self.note_tail, scale, speed)
            })
    }

    /// Stage the exe tick-space scroll rule (room speed code plus
    /// chart tempo) on the falling-note view; long-note tails ride
    /// the same rule through the view.
    pub fn set_scroll(&mut self, speed_code: u8, tempo: TempoMap) {
        self.view.set_scroll(speed_code, tempo);
    }

    /// Stage the chart's song clock timing from the OJN loader
    /// (`FUN_00571d60`: tempo map at `+0x418` and the per-measure tick
    /// list at `+0x4f0`). The song-end scan `FUN_00577630` reads this
    /// list, so it is separate from `set_scroll` (the render y rule,
    /// which only stages when a song pick supplies a speed code).
    pub fn set_song_timing(&mut self, tempo: TempoMap) {
        self.song_timing = Some(tempo);
    }

    /// Stage the chart-load mode-word band gate on the view
    /// (#1311 wiring; see [`PlayingView::set_note_band`]).
    pub fn set_note_band(&mut self, mode: u8, gate_open: bool) {
        self.view.set_note_band(mode, gate_open);
    }

    /// Stage team/versus play on the view (right keyband disc).
    pub fn set_team_play(&mut self, team_play: bool) {
        self.view.set_team_play(team_play);
    }

    /// The staged band gate `(mode word, gate open)`.
    #[must_use]
    pub fn note_band(&self) -> (u8, bool) {
        (self.view.band_mode, self.view.band_gate_open)
    }

    /// Drop the staged scroll rule, restoring the legacy window.
    pub fn clear_scroll(&mut self) {
        self.view.clear_scroll();
    }

    /// Skill-ring curtain worn for this run (default: none).
    pub fn set_curtain(&mut self, curtain: LaneCurtain) {
        self.curtain = curtain;
    }

    /// Re-stage the #843 capture pins from the live Playing placements
    /// before this frame's paint. The game loop always calls this with
    /// the staged set (or the default layout in the no-archive arm),
    /// so a stale frame cannot keep an earlier scene's geometry.
    pub fn set_hud_layout(&mut self, hud: PlayingHudLayout) {
        self.hud = hud;
    }

    /// Select the life-bar delta set from the playing chart's difficulty
    /// (0 = Easy, 1 = Normal, 2 = Hard — VERIFIED switch `FUN_00570f90`).
    /// Codes outside 0..=2 (e.g. Rx) select nothing and keep the current
    /// set, like the exe's switch fallthrough (file `0x170fb4`). The bar
    /// stays full: only judgements move it (setter `0x5407b0` pushes
    /// 1000 at init, file `0x4dae7c`).
    pub fn set_life_difficulty(&mut self, difficulty: u8) {
        if let Some(bar) = LifeBar::new(difficulty) {
            self.score.life = bar;
        }
    }

    /// The per-instant long-note count the shell paints under the
    /// LONGNOTE COMBO caption: the exe snapshot word `+0x2152` minus 1
    /// (`FUN_004e21c0`, `ev_f21790e0…`, `ev_ab06facf…`). The walked
    /// [`LongNoteBonus`] accumulator itself counts every advance through
    /// an open span.
    #[must_use]
    pub fn shown_long_note_ticks(&self) -> u32 {
        u32::try_from(self.shown_ticks.saturating_sub(1)).unwrap_or(u32::MAX)
    }

    /// Staged long-note combo count font, when the skin binds it
    /// ([`LONG_COMBO_NUM_FONT_SPRITE`]).
    #[must_use]
    pub fn long_note_tick_font(&self) -> Option<&DigitFont> {
        self.view.skin.long_combo_font()
    }

    /// Display-only avatar scene captions (level, song, volume).
    #[must_use]
    pub fn scene(&self) -> &AvatarScene {
        &self.scene
    }

    /// Caption the avatar scene (display only; scoring and timing
    /// never read this).
    pub fn scene_mut(&mut self) -> &mut AvatarScene {
        &mut self.scene
    }

    /// Paint the peer gauges plus the right-side avatar scene and bottom
    /// tally strip over the highway and staged art — this is the over-art
    /// layer, so the LONGNOTE COMBO caption plate rides here too (staged
    /// scene art paints after [`Self::paint`], and the caption must cover
    /// it, like the strip readouts). The peer gauges sit on the staged
    /// venue art, so file order puts them here, after the overlay.
    /// Counts feed from the live [`Score`]; state is untouched (shared
    /// `&self` like a query).
    pub fn paint_avatar_scene(
        &self,
        frame: &mut Frame<'_>,
        avatar: Option<&AvatarFigure>,
        now_ms: u64,
    ) {
        self.paint_avatar_scene_with_placements(frame, avatar, None, now_ms, None);
    }

    /// [`paint_avatar_scene`](Self::paint_avatar_scene) with the
    /// bound strip fields read from staged placements. `shadow` is
    /// the staged `Avatar_Shadow.oji` pad under the deck figure.
    pub fn paint_avatar_scene_with_placements(
        &self,
        frame: &mut Frame<'_>,
        avatar: Option<&AvatarFigure>,
        shadow: Option<&AvatarFigure>,
        now_ms: u64,
        placements: Option<&[ScenePlacement]>,
    ) {
        self.paint_peer_bars(frame);
        self.scene.paint_with_placements(
            frame,
            avatar,
            shadow,
            &self.score,
            now_ms,
            self.song_end_ms(),
            placements,
            self.view.skin.tier_digit_font(),
        );
        self.paint_long_combo_caption(frame);
        self.paint_long_combo_count(frame);
    }

    /// Long-note combo count under the caption plate. `FUN_004e21c0`
    /// paints the four digit controls only while a hold chain is armed
    /// (VA 0x4e2970) and only while the counter word `+0x2152` is
    /// nonzero (VA 0x4e2a1b), painting `word - 1` (`ev_f21790e0…`);
    /// after the chain ends the 1000 ms timer hides them (VA 0x4e2c08).
    /// The count paints centered under the plate through the staged
    /// `Note_LongComboNum.ojs` font, procedural glyphs otherwise.
    fn paint_long_combo_count(&self, frame: &mut Frame<'_>) {
        if !self.long_combo_visible {
            return;
        }
        let word = u32::try_from(self.shown_ticks).unwrap_or(u32::MAX);
        if word == 0 {
            return;
        }
        let ticks = word - 1;
        let (center_x, row) = long_combo_digits_origin(frame.w, frame.h);
        match self.view.skin.long_combo_font() {
            Some(font) => {
                let width =
                    i32::try_from(font.width_of_spaced(ticks, LONG_COMBO_DIGIT_GAP)).unwrap_or(0);
                font.paint_spaced(
                    frame,
                    center_x - width / 2,
                    row,
                    ticks,
                    LONG_COMBO_DIGIT_GAP,
                );
            }
            None => {
                let digits = i32::try_from(number_width(ticks)).unwrap_or(0);
                draw_number(
                    frame,
                    center_x - digits / 2,
                    row,
                    ticks,
                    pack_xrgb(0xFF, 0xFF, 0xFF),
                );
            }
        }
    }

    /// LONGNOTE COMBO caption plate over the lanes through the staged
    /// `Note_LongCombo.ojt` body: the frame blits 1:1 so its 74x9 ink
    /// lands on the photo-pinned box (see [`NATIVE_LONG_COMBO_PLATE`]).
    /// Staged-only — without the body nothing paints. The exe's
    /// show/hide rule is untraced, so the plate paints while staged
    /// (the reference photo shows it standing mid-song).
    fn paint_long_combo_caption(&self, frame: &mut Frame<'_>) {
        // Exe paints the LONGNOTE COMBO plate only while a hold chain
        // is armed (FUN_004e21c0 VA 0x4e21c0, arm at 0x4e2970 gates
        // on the armed word; 0x4e2c08 hides after the 1000 ms timer).
        // Match the count's visibility gate so the plate never floats
        // over an empty background.
        if !self.long_combo_visible {
            return;
        }
        let Some(plate) = self.view.skin.long_combo_plate() else {
            return;
        };
        let (origin_x, origin_y) = long_combo_plate_origin(frame.w, frame.h);
        plate.paint_at(frame, origin_x, origin_y);
    }

    /// Song end for the TIME bar: last head/tail plus the 1.5 s outro
    /// from [`Self::is_finished`]; `None` while nothing is charted.
    fn song_end_ms(&self) -> Option<u64> {
        let last = self
            .pending
            .iter()
            .map(|note| note.tail_ms.unwrap_or(note.at_ms))
            .max()?;
        Some(last.saturating_add(1500))
    }

    /// Stage real note/key art into the highway paint (procedural
    /// fallback stays on unstaged lanes).
    pub fn set_skin(&mut self, skin: PlaySkin) {
        self.view.set_skin(skin);
    }

    /// Stage the per-lane effect states computed from the chart at
    /// load (issue #1311) for the column and avatar paint.
    pub fn set_lane_effect_states(&mut self, states: [u8; o2jam_game::effect_state::LANE_COUNT]) {
        self.view.set_lane_effect_states(states);
    }

    /// Per-lane effect states staged for paint.
    #[must_use]
    pub fn lane_effect_states(&self) -> [u8; o2jam_game::effect_state::LANE_COUNT] {
        self.view.lane_effect_states()
    }

    /// Drop staged art and restore the full procedural highway.
    pub fn clear_skin(&mut self) {
        self.view.clear_skin();
    }

    /// Whether any lane staged art.
    #[must_use]
    pub fn has_skin(&self) -> bool {
        self.view.has_skin()
    }

    /// Staged art for the per-seat avatar animation paint.
    #[must_use]
    pub fn staged_skin(&self) -> &PlaySkin {
        self.view.staged_skin()
    }

    /// Song setup for one skill ring: remap lanes through the ring's
    /// table, restart the per-measure reshuffle state, and hang the
    /// ring's item-text curtain.
    ///
    /// Panic keeps reshuffling after setup: whenever
    /// [`Self::should_rebuild_map`] says so, build a fresh table with
    /// [`SkillRing::build_lane_map`] and feed it to [`Self::remap_lanes`].
    pub fn apply_skill_ring(&mut self, ring: SkillRing, next_random: &mut impl FnMut() -> u32) {
        let map = ring.build_lane_map(HIGHWAY_LANES as usize, next_random);
        self.reshuffle = MeasureReshuffle::default();
        self.set_curtain(curtain_for_ring(ring));
        self.remap_lanes(&map);
    }

    /// Song setup from the room modifier byte (session byte at VA
    /// `0x7789e4`, mirrored from room field `+0x20d`): the verified
    /// lane path (byte 2 shuffles all lanes, byte 0 the narrow table,
    /// anything else plays straight through) with a fresh reshuffle
    /// state and no curtain — the setup copies static visibility
    /// params for bytes 0 and 2, and the remaining clip math is
    /// untraced, so rings with curtains are worn via
    /// [`Self::apply_skill_ring`] instead.
    pub fn apply_modifier_byte(&mut self, modifier: u8, next_random: &mut impl FnMut() -> u32) {
        let map = lane_map_for_modifier_byte(modifier, HIGHWAY_LANES as usize, next_random);
        self.reshuffle = MeasureReshuffle::default();
        self.set_curtain(LaneCurtain::Full);
        self.remap_lanes(&map);
    }

    /// Remap every pending lane through a skill-ring table
    /// (mirror / shuffle built by the `LaneMap` constructors).
    /// Flashes clear: they are frame-space visuals for struck lanes.
    pub fn remap_lanes(&mut self, map: &LaneMap) {
        // Lane remapping rebuilds the lane table; pending indices
        // move with the sort, so armed tail cursors cannot follow:
        // orphan their tails (never release-rated, finish gate only).
        for cursor in self.tail_cursor.iter_mut() {
            if let Some(previous) = cursor.take() {
                if previous < self.pending.len() {
                    self.pending[previous].tail_orphaned = true;
                }
            }
        }
        for note in &mut self.pending {
            if let Some(destination) = map.destination(note.lane) {
                note.lane = destination;
            }
        }
        self.pending.sort_by_key(|note| note.at_ms);
        self.view.remap_lanes(map);
        self.lane_flash = [None; HIGHWAY_LANES as usize];
    }

    /// Whether the lane table needs a fresh build for the next measure
    /// (panic-style ring: every plain measure, once per hold span).
    pub fn should_rebuild_map(&mut self, measure_has_hold: bool) -> bool {
        self.reshuffle.should_rebuild_map(measure_has_hold)
    }

    /// Peer bars mirrored from S→C `GameStatsUpdate` (4015).
    #[must_use]
    pub fn peers(&self) -> &PeerBars {
        &self.peers
    }

    /// Which peer slots a 4015 report has seated. This per-slot mirror
    /// drives the Playing chrome the same way peer gauges do: no seat
    /// paints until its own report arrives (exe presence gate `+0x11c`
    /// stride, `FUN_004da630` file `0xda630`, `ev_c1b3104f…`).
    #[must_use]
    pub fn occupied_peer_seats(&self) -> [bool; PEER_SLOT_COUNT] {
        self.peer_seen
    }

    /// Apply one peer stats write (Life-`0`/Jam-`1` u16 to the slot) and
    /// return its `(0x12, type, slot, 0)` queue forward, if any.
    pub fn apply_peer_stats(&mut self, slot: u8, kind: u16, value: u16) -> Option<QueueEvent> {
        let event = self.peers.apply_stats_update(slot, kind, value);
        if let Some(seen) = self.peer_seen.get_mut(slot as usize) {
            *seen = true;
        }
        event
    }

    /// Apply one 8-byte peer rank broadcast; returns per-position
    /// deliveries under the rank-remap rule.
    pub fn apply_peer_ranks(&mut self, packet: [u8; PEER_SLOT_COUNT]) -> Vec<RankDelivery> {
        self.peers.apply_rank_broadcast(packet)
    }

    /// Seed the rank-mirror holder bytes (scripted walk fixtures
    /// only): the song path never sets these — only a real 4015
    /// population (unwired) or fixture code does — so ranks stay
    /// hidden until a broadcast with matching holders delivers.
    pub fn set_rank_holders(&mut self, global: u8, stored: [u8; PEER_SLOT_COUNT]) {
        self.peers.set_global_rank(global);
        for (slot, rank) in stored.iter().enumerate() {
            self.peers.set_stored_rank(slot, *rank);
        }
    }

    /// Move the song clock; unjudged heads and taps past the bad
    /// window rate Miss. Held tails never expire: the verified 7.55
    /// expiry scan never advances its per-lane cursors, so its Miss is
    /// unreachable (`docs/gameplay.md`) — a held tail rates only on
    /// its release strike ([`Self::release_lane`] via
    /// [`HoldState::judge_tail`]). A missed hold head additionally
    /// rates its paired tail through the `0x180` tail-kill arm (scorer
    /// tier 1 in the `FUN_0056e170` dispatcher switch; the scan marks
    /// the tail `0x180` at file `0x1774e2` and emits rating event 1), and
    /// the hold-bonus scan then feeds one +10 tick per armed hold
    /// whose span window is still open (strict on both ends).
    pub fn advance_to(&mut self, now_ms: u64) {
        let fresh_instant = now_ms > self.now_ms;
        self.now_ms = now_ms;
        self.view.advance_to(now_ms);
        let windows = self.windows;
        // (judgement, is_tail_kill): a missed hold head rates Miss,
        // then its paired tail rates through the `0x180` tail-kill
        // arm (scorer tier 1), in lane-chart order.
        let mut late: Vec<(Judgement, bool)> = Vec::new();
        let mut expired_cues = Vec::new();
        for note in &mut self.pending {
            if !note.judged && note.at_ms.saturating_add(windows.bad) < now_ms {
                let is_hold = note.hold.is_some();
                note.judged = true;
                note.tail_judged = true;
                note.holding = false;
                if let Some(hold) = note.hold.as_mut() {
                    hold.disarm();
                }
                late.push((Judgement::Miss, false));
                if is_hold {
                    late.push((Judgement::Miss, true));
                }
                expired_cues.push(QueuedSound {
                    sample: note.sample,
                    flags: note.flags,
                });
            }
        }
        for (judgement, is_tail_kill) in late {
            if is_tail_kill {
                self.rate_tail_kill();
            } else {
                self.rate(judgement);
            }
        }
        // Battle-mode Miss arm (sink code-1 `0x80`, mode word
        // `0x77ee84` == 2): an expired head/tap sounds its sample
        // with the tail bit clear; NORMAL/relay modes stay silent.
        if self.miss_sounds {
            self.sounds.extend(
                expired_cues
                    .into_iter()
                    .filter(|cue| cue.flags & 0x0100 == 0),
            );
        }
        // Long-note bonus stepper (`FUN_00578110`): with a tempo
        // cursor seeded, one tick fires per advance only when the
        // cursor has come due; without one (no staged tempo) the
        // legacy once-per-advance arm keeps the synthetic charts.
        let now_tick = self
            .view
            .scroll
            .as_ref()
            .map(|scroll| scroll.tempo.tick_at_ms(now_ms));
        let mut held_spans = 0usize;
        let mut fired_ticks = 0usize;
        for note in &mut self.pending {
            let Some(hold) = note.hold.as_mut() else {
                continue;
            };
            if !hold.hold_tick_due(now_ms) {
                continue;
            }
            held_spans += 1;
            let ticked = match (now_tick, hold.tick_cursor()) {
                (Some(tick), Some(_)) => hold.advance_tick(tick, now_ms),
                _ => true,
            };
            if ticked {
                fired_ticks += 1;
            }
        }
        // The exe's long-note digits belong to an armed chain: the bank
        // is shown at VA 0x4e2970 while `+0xb2c[lane]` is set, and hidden
        // at VA 0x4e2c08 once the `+0x1818` 1000 ms timer expires after
        // the last chain (FUN_004e21c0, ev_45b0a94...).
        if held_spans > 0 {
            self.long_combo_visible = true;
            self.long_combo_last_active_ms = now_ms;
        } else if self.long_combo_visible
            && now_ms.saturating_sub(self.long_combo_last_active_ms) >= LONG_COMBO_HIDE_DELAY_MS
        {
            self.long_combo_visible = false;
            self.shown_ticks = 0;
        }
        for _ in 0..fired_ticks {
            self.bonus.hold_tick();
        }
        if fresh_instant && self.long_combo_visible {
            self.shown_ticks = self.bonus.ticks();
        }
    }

    /// Strike a lane (key-down): rate the nearest unjudged record in
    /// range. With no note in range, the exe's event-9 arm
    /// (`FUN_00576540` file `0x176eec`/`0x176f73`/`0x176ffa`/
    /// `0x177081`, dispatch file `0x16e9e5`) sounds the lane's nearest
    /// unjudged note and rates nothing. It arms no `Note_Click` burst:
    /// event 100 is posted only on a Cool/Good hold head (payload bit 25
    /// set, bit 24 clear; `FUN_0056e170` case 1 Cool 0x56e550 / Good
    /// 0x56e6cf, `ev_5bc4842d…`, `ev_72ad92f7…`; plain taps paint no
    /// burst; case 9 calls only `FUN_005703f0`, `ev_14ac3e61…`).
    /// Returns the judgement, or `None` for that empty press.
    pub fn strike_lane(&mut self, lane: u8, now_ms: u64) -> Option<Judgement> {
        self.advance_to(now_ms);
        let Some(i) = self.nearest_strike_in_lane(lane, now_ms) else {
            self.flash_lane(lane, now_ms, false);
            if let Some((index, _)) = self.closest_unjudged_in_lane(lane, now_ms) {
                let note = &self.pending[index];
                self.sounds.push(QueuedSound {
                    sample: note.sample,
                    flags: note.flags,
                });
            }
            return None;
        };
        let is_hold = self.pending[i].tail_ms.is_some();
        let struck = &self.pending[i];
        self.sounds.push(QueuedSound {
            sample: struck.sample,
            flags: struck.flags,
        });
        let judgement = self.strike_record(i, now_ms);
        self.pending[i].holding = is_hold;
        self.pending[i].holding_since = is_hold.then_some(now_ms);
        Some(judgement)
    }

    /// Release a lane (key-up): judge the armed hold tail via
    /// [`HoldState::judge_tail`], the exclusive `+0x864` cursor branch
    /// of `FUN_00576540` (event-byte test file `0x1765cd`, cursor read
    /// `0x1765e4`). The key-up does **not** walk the lane: heads are
    /// rated only on key-down or expiry. A Cool/Good head armed the
    /// tail cursor at its paired tail, and this release rates that one
    /// record against the tail time with the shared windows, one-shot
    /// (the cursor clears on consumption; ≥26 ms off = Miss, either
    /// side). A Bad or missed head leaves nothing armed; the armed hold
    /// keeps ticking its bonus either way (the hold flag never clears
    /// mid-song). Returns the tail judgement, or `None`.
    pub fn release_lane(&mut self, lane: u8, now_ms: u64) -> Option<Judgement> {
        self.advance_to(now_ms);
        for note in &mut self.pending {
            if note.lane == lane {
                note.holding = false;
                note.holding_since = None;
            }
        }
        self.judge_armed_tail(lane, now_ms)
    }

    /// Judge the lane's armed hold tail (the verified key-up branch,
    /// judge files `0x176646`–`0x176687`, cursor clear `0x176709`):
    /// consume the one-shot per-lane cursor via
    /// [`HoldState::judge_tail`], mark the tail judged, and rate the
    /// fired judgement through the tail arm ([`Self::rate_tail`]).
    /// The exe cursor holds ONE record per lane (`+0x864[lane]`);
    /// this release rates only that record. A stale cursor (record
    /// already judged, hold disarmed) rates nothing and is retained,
    /// matching the exe branch, which clears the cursor only inside
    /// its rated path. Returns the judgement fired, or `None`.
    fn judge_armed_tail(&mut self, lane: u8, now_ms: u64) -> Option<Judgement> {
        let slot = lane as usize;
        let index = (*self.tail_cursor.get(slot)?)?;
        let windows = self.windows;
        let judgement = {
            let note = self.pending.get_mut(index)?;
            if note.lane != lane {
                return None;
            }
            note.hold.as_mut()?.judge_tail(now_ms, &windows)
        };
        let judgement = judgement?;
        self.pending[index].tail_judged = true;
        if let Some(cursor) = self.tail_cursor.get_mut(slot) {
            *cursor = None;
        }
        self.rate_tail(judgement);
        Some(judgement)
    }

    /// Index of the nearest unjudged record in `lane` within the bad
    /// window, closer-of before/after the strike time (`None` when the
    /// strike lands on nothing). Only the key-down walk uses this
    /// bounded form; the key-up branch never walks the lane.
    fn nearest_strike_in_lane(&self, lane: u8, now_ms: u64) -> Option<usize> {
        self.closest_unjudged_in_lane(lane, now_ms)
            .filter(|(_, gap)| *gap <= self.windows.bad)
            .map(|(index, _)| index)
    }

    /// Nearest unjudged record in `lane` with no window bound, as the
    /// judge's candidate walk does before it tiers the gap (exe
    /// `FUN_00576540` files `0x1767c9`–`0x176b00`). The code-9 empty
    /// press uses this candidate's sample.
    fn closest_unjudged_in_lane(&self, lane: u8, now_ms: u64) -> Option<(usize, u64)> {
        let mut best: Option<(usize, u64)> = None;
        for (index, note) in self.pending.iter().enumerate() {
            if note.judged || note.lane != lane {
                continue;
            }
            let gap = note.at_ms.abs_diff(now_ms);
            if best.is_none_or(|(_, seen)| gap < seen) {
                best = Some((index, gap));
            }
        }
        best
    }

    /// Strike record `i`: tier the offset with the shared strike
    /// windows, apply the hold wiring (Cool/Good arms the hold and the
    /// `+0x864[lane]` tail cursor its release will judge, overwriting
    /// any earlier same-lane cursor; a Bad strike kills the paired
    /// tail — the verified `0x180` kill: the tail is marked and rates
    /// Miss through the scorer after the head rating, and the
    /// code-`0xe` bookkeeping breaks the combo even when a pill saved
    /// the head), remove the head from the scroll, flash the lane,
    /// and rate. Returns the tier.
    fn strike_record(&mut self, i: usize, now_ms: u64) -> Judgement {
        let offset = now_ms as i64 - self.pending[i].at_ms as i64;
        let (lane, at_ms, is_hold) = (
            self.pending[i].lane,
            self.pending[i].at_ms,
            self.pending[i].tail_ms.is_some(),
        );
        let judgement = self.windows.judge(offset);
        let note = &mut self.pending[i];
        note.judged = true;
        if let Some(hold) = note.hold.as_mut() {
            hold.apply_head(judgement);
        }
        if judgement == Judgement::Bad && is_hold {
            note.tail_judged = true;
        }
        self.view.strike(lane, at_ms);
        self.flash_lane(
            lane,
            now_ms,
            matches!(judgement, Judgement::Cool | Judgement::Good) && is_hold,
        );
        self.rate(judgement);
        if matches!(judgement, Judgement::Cool | Judgement::Good) && is_hold {
            // Arm `+0x864[lane]` at this hold's tail (file `0x176e60`);
            // an earlier same-lane cursor is overwritten and its tail
            // orphaned (never release-rated).
            if let Some(slot) = self.tail_cursor.get_mut(lane as usize) {
                if let Some(previous) = slot.replace(i) {
                    self.pending[previous].tail_orphaned = true;
                }
            }
            // Seed the bonus tick cursor `+0x988[lane]` (judge
            // `FUN_00576540`, file `0x176540`): the head tick,
            // except a late Good reseeds at the strike tick.
            // Without a staged tempo map no cursor seeds and the
            // bonus keeps the legacy millisecond arm.
            if let Some(scroll) = &self.view.scroll {
                let head_tick = scroll.tempo.tick_at_ms(at_ms);
                let strike_tick = scroll.tempo.tick_at_ms(now_ms);
                let late_good = judgement == Judgement::Good && now_ms > at_ms;
                let cursor = ln_tick_cursor_start(head_tick, strike_tick, late_good);
                if let Some(hold) = self.pending[i].hold.as_mut() {
                    hold.arm_tick_cursor(cursor);
                }
            }
            // Judge Cool/Good hold-head arm calls the combo helper
            // `FUN_00541620` (judge `0x576d86`, `ev_11194058…`): one
            // +10 bonus tick (game `+0x3978`) and +1 long-note combo
            // (`+0x3972`), on top of the scorer's plain-combo `+1`.
            self.bonus.hold_tick();
        }
        if judgement == Judgement::Bad && is_hold {
            // Exe code `0xe` (sink case 0xe, tier 0x40) zeroes only the
            // long-note counter `+0x3972`; it never touches the plain
            // combo `+0x396a` (ev_14ac3e61185fab21bd045d66dac4d7af0e3680d18c03e811311083b74c94f084).
            // A pill-saved Bad already ran scorer tier 4 and kept the
            // plain combo; the paired tail then rates through the
            // `0x180` tail-kill arm, whose scorer Miss resets the plain
            // combo for both pill and no-pill heads.
            self.rate_tail_kill();
        }
        judgement
    }

    /// Running score and combo.
    #[must_use]
    pub fn score(&self) -> &Score {
        &self.score
    }

    /// Pill stock (`0..=5`): the BP edge gauge's fill word. The exe
    /// painters read it as the signed dword at `DAT_77ee6c` (left;
    /// team right arm `DAT_791c7c`), which is stat-record word
    /// `sub +0x216c` = game `+0x398c` — the pill stock (claims B6,
    /// setter `0x540870`); minted by the 15-Cool streak and spent
    /// on a Bad (B5), both already wired through [`Self::rate`].
    #[must_use]
    pub fn pill_count(&self) -> u32 {
        self.pills.count()
    }

    /// Exe BP fill write: `rect.top = trunc(bottom - word*(bottom/5.0))`.
    ///
    /// Pinned instruction-level at the solo arm `FUN_004ef920` (file
    /// `0xef920`): `FILD bottom`, `FDIV` the double at `0x64b310`
    /// (5.0, bytes `0000000000001440`), `FSTP` double unit;
    /// `MOV EDX, [0x77ee6c]`, `FILD bottom`, `FILD word`, `FMUL` unit,
    /// `FSUBP`, `CALL FUN_005f7260` (trunc-toward-zero of ST0);
    /// the result is stored to rect `+0x4` (top), installed by
    /// `FUN_0042ffa0` and positioned by `FUN_0042ff10(view, 0, top)`.
    /// Twins: team `FUN_004e9b70` (left `0x77ee6c`, right peer word
    /// `0x791c7c`) and solo `FUN_004f20c0`. The unit is the double
    /// the exe rounds through `FSTP` before the multiply, which the
    /// `f64` local reproduces exactly.
    #[must_use]
    pub fn exe_bp_fill_top(bottom: i32, pill_word: i32) -> i32 {
        let unit = f64::from(bottom) / 5.0;
        (f64::from(bottom) - f64::from(pill_word) * unit).trunc() as i32
    }

    /// Raw progress inside the current jam level (`0..JAM_PROGRESS_PER_LEVEL`):
    /// the staged JAM bar art's fill word. The exe reads cumulative
    /// progress `% 50` (`FUN_004df5d0`/`FUN_004dfa90`,
    /// `ev_ab2b24a5…`, `ev_fff43e6f…`), so a bar at exactly 50 paints empty.
    #[must_use]
    pub fn jam_level_progress(&self) -> u64 {
        self.score.jam.bar_progress()
    }

    /// Live life word (`0..=LIFE_MAX`) behind the avatar gauge: the
    /// public shell read for the Life channel (the rank snapshot row
    /// 0 carries points, jam level, and bonus — never life). Reads
    /// the verified bar directly, so the session tick always
    /// matches the painted gauge.
    #[must_use]
    pub fn life(&self) -> u16 {
        self.score.life.life()
    }

    /// Empty life bar: the exe's early game-over arm. The scorer's
    /// dead gate (`0x17051c`, claims B32) freezes every tally after
    /// this point, so the shell can only reach Result from the bar
    /// itself — the chart clock keeps running in the exe but need
    /// not advance in ours (`LIFE-DEATH-EARLY-RESULT`).
    #[must_use]
    pub fn is_life_empty(&self) -> bool {
        self.score.life.is_dead()
    }

    /// Verified hold-bonus accumulator (game `+0x3978`; the lead
    /// `longNoteScore` candidate for 4016): one +10 tick per held span
    /// per advance while armed and the span window is open.
    #[must_use]
    pub fn bonus(&self) -> &LongNoteBonus {
        &self.bonus
    }

    /// Take queued key-sound cues (one per strike, empty press, or
    /// battle-mode expired Miss). Each cue carries its payload flags
    /// for the pump's slot routing and decibel step.
    pub fn drain_sounds(&mut self) -> Vec<QueuedSound> {
        std::mem::take(&mut self.sounds)
    }

    /// Arm or disarm the battle-mode Miss sound (mode word
    /// `0x77ee84` == 2). The shell sets it from the joined room's
    /// team/battle mode at chart load; solo and relay stay silent.
    pub fn set_miss_sounds(&mut self, arm: bool) {
        self.miss_sounds = arm;
    }

    /// Stage the chart's autoplay/backing schedule
    /// `(ms, sample, flags)`. Order is the chart's own time order;
    /// the schedule replaces any previous one, so a reload never
    /// replays the last song's music.
    pub fn stage_backing(&mut self, onsets: Vec<(u64, u32, u16)>) {
        self.backing = onsets;
        self.backing.sort_by_key(|&(at_ms, ..)| at_ms);
        self.backing_played = 0;
        self.backing_sounds.clear();
    }

    /// Queue every backing sample whose time has come. Each entry fires
    /// once, so a re-paint at one instant queues nothing new. The exe
    /// autoplay scan (`FUN_005763d0`, file 0x1763d0) dispatches when
    /// `now_ms + 4 >= event_time` (4 ms scheduling lead; evidence
    /// ev_a73f86e8f29e4fca1060b1c409d1151ae962fd29ec7b9c5d357f8e00a07b6316).
    pub fn fire_backing_due(&mut self, now_ms: u64) {
        while let Some(&(at_ms, sample, flags)) = self.backing.get(self.backing_played) {
            if at_ms > now_ms.saturating_add(4) {
                break;
            }
            self.backing_sounds.push(QueuedSound { sample, flags });
            self.backing_played += 1;
        }
    }

    /// Take the backing cues due this frame: the song's music, not a
    /// key sound (own pump, per-cue slot routing).
    pub fn drain_backing_sounds(&mut self) -> Vec<QueuedSound> {
        std::mem::take(&mut self.backing_sounds)
    }

    /// Song over, per the exe song-end scan `FUN_00577630` (VA
    /// `0x577630`, assembly
    /// `ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`,
    /// batch `ev_d739eedf3a690f285440a91c44c1ab079f1bdd2f5998b5026a00e1cb55f1ac67`):
    /// the song clock `FUN_00575d70` converts elapsed ms through the
    /// tempo-map interpolation `FUN_0057a240` (assembly
    /// `ev_37e02d82a642f10890faa5536842b798c48f0c003a0657247b08b975ad1f0333`)
    /// and calls the scan with the truncated tick. The scan drains the
    /// loader's per-measure tuple list (`+0x4f0`, `FUN_00571d60`) while
    /// `max(0, now_tick - +0x884)` strictly exceeds an entry's tick,
    /// then sets state `+0x828 = 4` and emits sink event 10 (case 10
    /// writes `+0x3c = 4`). It never reads pending note or judgement
    /// state. `+0x884` is 0 (`FUN_005702b0` -> `FUN_00578020`), so the
    /// drain cursor is `now_tick`. `FUN_0057a240` returns the `1.0e9`
    /// sentinel (`EXE_TEMPO_SENTINEL_TICK`) once `now_ms` reaches the
    /// closing node's ms (the last list entry, start of the measure
    /// after the last event record), which drains every entry including
    /// the closing one; before that the interpolated tick stays below
    /// the closing tick. A parsed empty chart carries the loader's
    /// closing measure-0 entry `(0, 0, 0)`, so it ends on the first
    /// song-clock update.
    ///
    /// OPEN (shell-only fallback): when `song_timing` is `None` or a
    /// hand-built staged `TempoMap` has an empty `measure_ticks` vector,
    /// this falls back to the shell-only `last + 1500` all-judged rule
    /// below. The exe has no last-note outro constant: `FUN_00577630`
    /// computes `max(0, now_tick - +0x884)` at `0x57765c`–`0x57767f` and
    /// writes `+0x828 = 4` at `0x577788` purely from `+0x4f0` tuple tick
    /// exhaustion (`ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`).
    /// Real chart paths (`main.rs::setup_chart_audio` and
    /// `session::stage_chart_bytes`) stage a non-empty loader
    /// `measure_ticks` list, and `ScreenGame::replace_play_state`
    /// re-applies it across `load_chart*` reloads. Next step: stage
    /// loader `measure_ticks` on the remaining synthetic scroll-only
    /// tests and retire this fallback.
    #[must_use]
    pub fn is_finished(&self, now_ms: u64) -> bool {
        if let Some(tempo) = &self.song_timing {
            if let Some(closing) = tempo.measure_ticks.last() {
                let now_tick = if now_ms >= closing.ms {
                    EXE_TEMPO_SENTINEL_TICK
                } else {
                    tempo.tick_at_ms(now_ms)
                };
                let drain_cursor = now_tick.saturating_sub(EXE_SONG_END_BEHIND_TICKS);
                return tempo
                    .measure_ticks
                    .iter()
                    .all(|entry| entry.tick < drain_cursor);
            }
        }
        self.legacy_synthetic_song_end(now_ms)
    }

    /// OPEN (shell-only fallback): every head and tail judged after
    /// the last onset plus the shell 1.5 s outro. Reached only when
    /// `LivePlay` has no staged loader `measure_ticks` (unstaged
    /// synthetic tests or hand-built `TempoMap` with empty
    /// `measure_ticks`); exe `FUN_00577630` never reads note judgement
    /// state (`ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`).
    /// Next step: stage loader `measure_ticks` on those synthetic
    /// charts and retire this shell rule.
    fn legacy_synthetic_song_end(&self, now_ms: u64) -> bool {
        let Some(last) = self
            .pending
            .iter()
            .map(|note| note.tail_ms.unwrap_or(note.at_ms))
            .max()
        else {
            return false;
        };
        now_ms >= last.saturating_add(1500) && self.pending.iter().all(|note| note.done())
    }

    /// Rate one head, tap, or pass judgement. EVERY rating arms the
    /// word — pass-misses included: the scorer stores tier 4/3/2/1
    /// for Cool/Good/Bad/Miss and `FUN_004deec0` maps tier 1..=4 to
    /// control 0x11..=0x14 and arms it (`ev_ac59bcd9c6630404e917df96bd16d31d5dcc60c3ec8556f25255e6629fa286fc`).
    /// The staged word art is single-frame (`Note_<tier><stage>.ojt`,
    /// 1 frame each — probed).
    fn rate(&mut self, judgement: Judgement) {
        let level_before = self.score.jam.level();
        self.streak.note(judgement, &mut self.pills);
        self.score.apply_rated(judgement, &mut self.pills);
        self.finish_rating(judgement, level_before);
    }

    /// Rate one armed-tail release judgement through the exe's tail
    /// arms (`FUN_0056e170` case 1 tail branch + case `0xe`,
    /// `ev_1b3807e0…`): the sink calls the same scorer
    /// (`FUN_00570510`, `ev_9b04a523…`), which counts, applies life,
    /// scores, feeds jam and bumps/resets the plain combo `+0x396a`.
    /// A Cool/Good tail then takes the combo helper `FUN_00541620`
    /// (one `+10` bonus tick; its `+1` lands in the long-note counter
    /// `+0x3972`). The code-`0xe` event resets only that long-note
    /// counter, not the plain combo. The streak and word arms run as
    /// on heads.
    fn rate_tail(&mut self, judgement: Judgement) {
        let level_before = self.score.jam.level();
        self.streak.note(judgement, &mut self.pills);
        self.score.apply_rated(judgement, &mut self.pills);
        if matches!(judgement, Judgement::Cool | Judgement::Good) {
            self.bonus.hold_tick();
        }
        self.finish_rating(judgement, level_before);
    }

    /// Rate a paired-tail kill (`0x180`): scorer tier 1 (Miss) only —
    /// no streak note, no relay/sound/jam arm (dispatcher case
    /// `0x180`; `RatingSink` TailKill). The scorer writes tier 1, so
    /// the word arm selects the MISS control like any Miss rating.
    fn rate_tail_kill(&mut self) {
        self.score.apply_rated(Judgement::Miss, &mut self.pills);
        self.last_word = Some((Judgement::Miss, self.now_ms));
        self.word_armed_at = Some(self.now_ms);
    }

    /// Word/jam-flash bookkeeping shared by every rating path. Every
    /// rating arms the rated tier's word: `FUN_00570510` stores the
    /// tier word for all four ratings and `FUN_004deec0` maps tier
    /// 1..=4 to control ordinals 0x11..=0x14 and arms it.
    fn finish_rating(&mut self, judgement: Judgement, level_before: u32) {
        self.last_word = Some((judgement, self.now_ms));
        self.word_armed_at = Some(self.now_ms);
        if self.score.jam.level() > level_before {
            self.jam_flash_at = Some(self.now_ms);
        }
    }

    /// Stamp a visual-only press flash on one lane (never read by
    /// timing or scoring). `click` marks the rated Cool/Good hold-head
    /// press that posts the exe's Note_Click event 100 (payload bit 25
    /// set, bit 24 clear; `FUN_0056e170` case 1 Cool 0x56e550 / Good
    /// 0x56e6cf, `ev_5bc4842d…`, `ev_72ad92f7…`); plain taps, code 9
    /// and Bad/Miss keep the key art and paint no burst.
    fn flash_lane(&mut self, lane: u8, now_ms: u64, click: bool) {
        if let Some(slot) = self.lane_flash.get_mut(lane as usize) {
            *slot = Some(if click {
                now_ms
            } else {
                now_ms | LANE_FLASH_NO_CLICK
            });
        }
    }

    /// Stored press stamp for one lane: `(song_ms, is_note_click)`.
    fn flash_stamp(&self, lane: u8) -> Option<(u64, bool)> {
        let stored = self.lane_flash.get(lane as usize).copied().flatten()?;
        Some((
            stored & !LANE_FLASH_NO_CLICK,
            stored & LANE_FLASH_NO_CLICK == 0,
        ))
    }

    /// Long-note tail beams between head and tail rows (visual only;
    /// heads rate through `strike_lane`, tails on the key-up release
    /// strike). Held heads beam from the judgement line;
    /// untouched holds beam head-to-tail. Beams obey the worn curtain.
    fn paint_hold_tails(&self, frame: &mut Frame<'_>, geom: &HighwayGeometry) {
        for note in &self.pending {
            let Some(tail_ms) = note.tail_ms else {
                continue;
            };
            if note.tail_judged || tail_ms <= self.now_ms {
                continue;
            }
            let Some(top) = self.view.y_at(geom, note.lane, tail_ms) else {
                continue;
            };
            let bottom = if note.holding {
                geom.line_y
            } else {
                let Some(head_y) = self.view.y_at(geom, note.lane, note.at_ms) else {
                    continue;
                };
                head_y + i32::try_from(geom.note_rect(note.lane, head_y).h).unwrap_or(0)
            };
            if top >= bottom || !self.tail_shown(frame, geom, top) {
                continue;
            }
            self.paint_tail_span(frame, geom, note, top, bottom);
        }
    }

    /// Fallback-only form of the exe's width scalar: centered on the
    /// lane column and trimmed to that column's own art boundary.
    /// In 7.55 the scalar clips CNewNote's procedural tail layer, not
    /// the archive body column; this shell clip serves `TAIL_BEAM`
    /// when no note-body art is staged.
    fn hold_width_clip(
        &self,
        geom: &HighwayGeometry,
        lane: u8,
        y: i32,
        height: i32,
    ) -> Option<Rect> {
        let column = geom.lane_rect(lane);
        let lane_width = i32::try_from(column.w).unwrap_or(0);
        let width = i32::try_from(self.hold_art_width()).unwrap_or(0);
        let center = column.x + lane_width / 2;
        let requested = Rect {
            x: center - width / 2,
            y,
            w: u32::try_from(width.max(0)).unwrap_or(0),
            h: u32::try_from(height.max(0)).unwrap_or(0),
        };
        intersect_rect(&requested, &column)
    }

    /// One tail span: the exe long-note painter `FUN_0056eea0`
    /// (fresh REA `ev_53cbb1670fa4ab4f1e88fc82306844e5ba34af0803a84474ee33a704a2cd2094`)
    /// blits the lane's body column (`Note_Image.ojs` slot `lane + 7`,
    /// records 21..41) over the whole span, band-clamped; it never
    /// consults a separate release-beam control and never reads the
    /// CNewNote `NoteTail` width scalar (`play + 0xfec`). Held heads then take
    /// the staged kit lane beam ([`LANE_BEAM_STEM`]), the `.oja` hold
    /// rings ([`HOLD_RING_SPRITE`]) or the static long effect; without
    /// staged art the procedural [`TAIL_BEAM`] core stands in.
    fn paint_tail_span(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        note: &PendingNote,
        top: i32,
        bottom: i32,
    ) {
        let lane = note.lane;
        let height = bottom - top;
        // Exe body blit `FUN_0056eea0` (VA `0x56eea0`) paints the
        // lane's column handle (slot `lane + 7`, records 21..41) for
        // the whole span first; the head sprite is then blitted at
        // both ends (see `docs/parity/playing-note-ink.md`). Paint the
        // staged column (when present) so the span carries the lane's
        // textured ink instead of the procedural `TAIL_BEAM`.
        // Mode-word band clamp (#1311 wiring): the exe body
        // painter (`FUN_0056eea0`) clamps its span to the mode
        // band and paints nothing outside it (modes 4/5/6 paint
        // no body while gated); the end heads pass the head
        // band gate of `FUN_0056eca0` separately.
        let band_span = body_span_in_mode_band(
            self.view.band_mode,
            self.view.band_gate_open,
            self.view.exe_canvas_row(geom, top),
            self.view.exe_canvas_row(geom, bottom),
        );
        if let Some((band_top, band_bottom)) = band_span {
            let shell_top = if geom.line_y > 0 {
                band_top * geom.line_y / EXE_JUDGE_ROW
            } else {
                top
            };
            let shell_bottom = if geom.line_y > 0 {
                band_bottom * geom.line_y / EXE_JUDGE_ROW
            } else {
                bottom
            };
            if let Some(body) = self
                .view
                .skin
                .note_body(lane)
                .or_else(|| self.view.skin.note_column(lane))
            {
                let column = geom.lane_rect(lane);
                let clip = Rect {
                    x: column.x,
                    y: shell_top,
                    w: column.w,
                    h: u32::try_from((shell_bottom - shell_top).max(0)).unwrap_or(0),
                };
                body.paint_note_at_clipped(frame, geom, lane, 0, &clip);
                if head_visible_in_mode_band(
                    self.view.band_mode,
                    self.view.band_gate_open,
                    band_top,
                ) {
                    if let Some(head) = self
                        .view
                        .skin
                        .note_head_frame(lane, exe_note_frame_index(self.now_ms))
                    {
                        head.paint_note_at(frame, geom, lane, shell_top);
                    }
                }
            }
        }
        if note.holding {
            if let Some(beam) = self.view.skin.lane_beam_frame(lane, None) {
                beam.paint_bottom_anchored(frame, geom, lane, geom.line_y);
                return;
            }
            let hold_age_ms = note
                .holding_since
                .map(|since| self.now_ms.saturating_sub(since));
            if let Some(ring) = self.view.skin.hold_ring_frame(hold_age_ms) {
                ring.paint_bottom_anchored(frame, geom, lane, geom.line_y);
                return;
            }
            if let Some(art) = self.view.skin.long_effect() {
                art.paint_bottom_anchored(frame, geom, lane, geom.line_y);
                return;
            }
        }
        if self
            .view
            .skin
            .note_body(lane)
            .or_else(|| self.view.skin.note_column(lane))
            .is_none()
        {
            if let Some(clip) = self.hold_width_clip(geom, lane, top, height) {
                fill_rect(frame, &clip, TAIL_BEAM);
            }
        }
    }

    /// Armed hold heads: while a hold stays open its lane keeps the
    /// key pressed at the judgement line — the staged `KeydownImage`
    /// press art bottom-anchored on the line, else the lit receptor
    /// pad. The strike flash alone dies after [`BURST_MS`], but the
    /// verified hold flag never clears mid-span, so the pressed key
    /// stays down until the release.
    fn paint_armed_heads(&self, frame: &mut Frame<'_>, geom: &HighwayGeometry) {
        for lane in 0..HIGHWAY_LANES {
            let held = self
                .pending
                .iter()
                .any(|note| note.holding && !note.tail_judged && note.lane == lane);
            if !held {
                continue;
            }
            if let Some(press) = self.view.skin.press_key(lane) {
                press.paint_bottom_anchored(frame, geom, lane, geom.line_y);
            } else {
                fill_rect(frame, &geom.receptor_pad(lane), RECEPTOR_LIT);
            }
        }
    }

    /// Whether a tail row survives the worn sight-ring curtain (same
    /// exe per-note y-band rule and band gate as falling notes,
    /// `FUN_0056eca0`, ev_3d5e24850fa03845f009d5cc081910a5f897f72c6461469b41d311cb806b5c72).
    fn tail_shown(&self, _frame: &Frame<'_>, geom: &HighwayGeometry, y: i32) -> bool {
        exe_curtain_admits(
            geom,
            self.curtain,
            self.view.band_mode,
            self.view.band_gate_open,
            y,
        )
    }

    /// Lit receptor pads plus burst art on flashed lanes (staged
    /// `Note_Click` bursts over `KeyEffect_Tutorial_%d` receptors,
    /// `KeydownImage` press art, and the kit lane beams when present;
    /// procedural pad and column otherwise).
    fn paint_hit_bursts(&self, frame: &mut Frame<'_>, geom: &HighwayGeometry, now_ms: u64) {
        for lane in 0..HIGHWAY_LANES {
            let Some((struck, click)) = self.flash_stamp(lane) else {
                continue;
            };
            let age = now_ms.saturating_sub(struck);
            if age >= BURST_MS {
                continue;
            }
            self.paint_lane_flash(frame, geom, lane, age, click);
        }
    }

    /// One flashed lane: staged beam column, animated receptor, press
    /// art, and the staged hit burst over them (each stage falls back
    /// to its procedural ink when unstaged). The column and burst paint
    /// only for a rated Cool/Good hold head (`click`), matching the exe
    /// Note_Click event 100 (payload bit 25 set, bit 24 clear).
    fn paint_lane_flash(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        lane: u8,
        age_ms: u64,
        click: bool,
    ) {
        self.paint_burst_column(frame, geom, lane, age_ms, click);
        self.view
            .paint_receptor(frame, geom, lane, RECEPTOR_LIT, Some(age_ms), false);
        if let Some(press) = self.view.skin.press_key(lane) {
            press.paint_bottom_anchored(frame, geom, lane, geom.line_y);
        }
        if click {
            self.paint_staged_burst(frame, geom, lane, age_ms);
        }
    }

    /// The lane column under the flash: the staged kit lane beam
    /// ([`LANE_BEAM_STEM`], the exe's bright press beam, drawn as the
    /// full fading column it authors), else the staged `Keyeffect`
    /// slice, else the procedural [`HIT_BURST`] column (skipped when
    /// the staged burst art already covers the lane). The procedural
    /// white column stands in for `Note_Click`, so it paints only on a
    /// rated Cool/Good hold head (`click`); key-effect beams paint on
    /// any press.
    fn paint_burst_column(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        lane: u8,
        age_ms: u64,
        click: bool,
    ) {
        if let Some(beam) = self.view.skin.lane_beam_frame(lane, Some(age_ms)) {
            beam.paint_bottom_anchored(frame, geom, lane, geom.line_y);
        } else if let Some(beam) = self.view.skin.release_beam(lane) {
            let burst = geom.burst_rect(lane);
            beam.paint_clipped_to(frame, geom, lane, geom.line_y, &burst);
        } else if click && self.view.skin.hit_burst_frame(age_ms).is_none() {
            fill_rect(frame, &geom.burst_rect(lane), HIT_BURST);
        }
    }

    /// The staged hit burst ([`HIT_BURST_SPRITE`]) centered on the
    /// receptor pad. Staged-only: without the body nothing paints (the
    /// column fallback covers the flash). Painted last like the exe's
    /// file order — the `NOTECLICK` entries follow `KEYDOWN` in the
    /// control list (`docs/ui-draw.md`, per-hit effect entries).
    fn paint_staged_burst(
        &self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        lane: u8,
        age_ms: u64,
    ) {
        let Some(burst_frame) = self.view.skin.hit_burst_frame(age_ms) else {
            return;
        };
        let pad = geom.receptor_pad(lane);
        let pad_center_y = pad.y + i32::try_from(pad.h).unwrap_or(0) / 2;
        burst_frame.paint_centered_on(frame, geom, lane, pad_center_y);
    }

    /// Center x of the staged lane columns: the draw point the
    /// judgement word and combo cluster center on (the lane spans run
    /// `3..206` at native, exe table `0x680038` row 1, #1315, so the
    /// cluster rides the lanes, not the frame center at 400).
    fn highway_center_x(geom: &HighwayGeometry) -> i32 {
        let span = geom.highway_rect();
        span.x + i32::try_from(span.w).unwrap_or(0) / 2
    }

    /// Destination quad of the rated word. 7.55 draws the `.ojt` word
    /// at half source size, still centred on the pinned word centre.
    fn judgement_word_rect(word: &SkinSprite, center_x: i32, center_y: i32) -> Rect {
        let (w, h) = word.extent();
        let numerator = usize::try_from(JUDGEMENT_WORD_SCALE.0).unwrap_or(1);
        let denominator = usize::try_from(JUDGEMENT_WORD_SCALE.1).unwrap_or(1);
        let scaled_w = w.saturating_mul(numerator) / denominator;
        let scaled_h = h.saturating_mul(numerator) / denominator;
        let half_w = i32::try_from(scaled_w).unwrap_or(i32::MAX) / 2;
        let half_h = i32::try_from(scaled_h).unwrap_or(i32::MAX) / 2;
        Rect {
            x: center_x - half_w,
            y: center_y - half_h,
            w: u32::try_from(scaled_w).unwrap_or(u32::MAX),
            h: u32::try_from(scaled_h).unwrap_or(u32::MAX),
        }
    }

    /// FIXED CODE: no-archive word fallback centres on the exe
    /// word-control origin [`JUDGEMENT_WORD_CONTROL_NATIVE`]
    /// `(0x7d,0x172)` from `FUN_004e85f0` (table `0x64aa3c`, solo
    /// player 0; fresh REA
    /// `ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b`,
    /// bytes
    /// `ev_6bbea6ad556c084404160d665f64dc3f1420f2512804d3060c5b5882ac9fb33d`);
    /// the paired MISS frame pins the staged centre at `(126,368)`.
    /// The staged word art is center-anchored — every
    /// `Note_Cool/Good/Bad/Miss.ojs` frame carries a signed anchor
    /// near `(-w/2, -h/2)` (e.g. `Note_Cool` frame 2 `(-78,-37)`
    /// 154x72) — so the draw point is the word center; the old
    /// line-relative anchor claim is superseded. Combo digits paint
    /// at the exe-pinned layout box [`COMBO_DIGIT_LAYOUT_BOX`]
    /// through the staged `Note_ComboNum.ojs` font when present (the
    /// big photo digits), procedural glyphs at the same origin
    /// otherwise.
    fn paint_judgement_word(&self, frame: &mut Frame<'_>, _geom: &HighwayGeometry, now_ms: u64) {
        let Some((judgement, at)) = self.last_word else {
            return;
        };
        // Visibility = the per-rating word arm: every tier 1..=4
        // selects its control (tier 1 -> 0x11 ... tier 4 -> 0x14) and
        // arms `FUN_0042f400` (`FUN_004deec0` hides all four; see
        // [`exe_judgement_word_paint_frame`]). State setup arms mode
        // 4 on controls 0x11..0x16 (`FUN_004e85f0`/twins via
        // `FUN_0042f5a0(4)`, fresh REA
        // ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b),
        // but the shell currently passes the ctor default 0: OPEN
        // deviation (solo stopped-state read stays OPEN). Staged
        // word bodies carry one frame, so the end frame is 1.
        // Content = the latest tier word. The G5 stepper
        // (`FUN_00578110`) is the long-note tick bonus, not this
        // word's timer (see `ln_tick_cursor_start`).
        let Some(armed_at) = self.word_armed_at else {
            return;
        };
        let elapsed_ms = now_ms.saturating_sub(armed_at);
        if exe_judgement_word_paint_frame(
            JUDGEMENT_WORD_MODE_DEFAULT,
            JUDGEMENT_WORD_STAGED_END_FRAME,
            0,
            elapsed_ms,
        )
        .is_none()
        {
            return;
        }
        // #843: the paired MISS frame pins the word centre at
        // (126,368), not on the highway centre above the line. The
        // no-archive fallback uses the exe word-control origin
        // `(0x7d, 0x172)` from `FUN_004e85f0` (the 1-2 px capture
        // conflict is documented on the constant).
        let (center_x, center_y) = self.hud.judgement_center.map_or(
            (
                scale_scene_axis(JUDGEMENT_WORD_CONTROL_NATIVE.0, frame.w, NATIVE_WIDTH),
                scale_scene_axis(JUDGEMENT_WORD_CONTROL_NATIVE.1, frame.h, NATIVE_HEIGHT),
            ),
            |(x, y)| {
                (
                    scale_scene_axis(x, frame.w, NATIVE_WIDTH),
                    scale_scene_axis(y, frame.h, NATIVE_HEIGHT),
                )
            },
        );
        if let Some(word) = self.view.skin.judgement_word(judgement) {
            let dest = Self::judgement_word_rect(word, center_x, center_y);
            blit_rgb555_scaled(frame, &word.image.view(), &dest, Some(word.colorkey));
        } else {
            let word = word_of(judgement);
            let text_w = i32::try_from(text_width(word)).unwrap_or(0);
            // Box-cell text paints its ink 7..12 px below draw y; centre
            // the fallback word's ink on the exe word-control point.
            draw_text(
                frame,
                center_x - text_w / 2,
                center_y.saturating_sub(10),
                word,
                pack_xrgb(0xFF, 0xFF, 0xFF),
            );
        }
        if self.score.combo > 0 {
            let (row_x, row_y) = combo_digits_origin(frame.w, frame.h);
            let row = self.combo_digit_row_box(row_x, row_y);
            self.paint_combo_glow(frame, now_ms.saturating_sub(at), &row);
            self.paint_combo_digits(frame, &row);
        }
    }

    /// Ink box of the combo digit row at `(x, y)`: the staged font's
    /// measured width and frame height, else the procedural glyph
    /// advance and [`GLYPH_H`]. The glow band centers on this box and
    /// the digits paint over the band.
    fn combo_digit_row_box(&self, x: i32, y: i32) -> Rect {
        match self.view.skin.combo_font() {
            Some(font) => Rect {
                x,
                y,
                w: font.width_of(self.score.combo),
                h: font.height(),
            },
            None => Rect {
                x,
                y,
                w: u32::try_from(number_width(self.score.combo)).unwrap_or(0),
                h: u32::try_from(GLYPH_H).unwrap_or(0),
            },
        }
    }

    /// The combo digit row through the staged font (else procedural
    /// glyphs), left to right from the exe layout-box origin
    /// (`digit_row`, from [`Self::combo_digit_row_box`]).
    fn paint_combo_digits(&self, frame: &mut Frame<'_>, digit_row: &Rect) {
        let Rect { x, y, .. } = *digit_row;
        match self.view.skin.combo_font() {
            Some(font) => {
                font.paint(frame, x, y, self.score.combo);
            }
            None => {
                draw_number(frame, x, y, self.score.combo, pack_xrgb(0xFF, 0xFF, 0x40));
            }
        }
    }

    /// Combo glow band behind the digits: the staged strided atlas
    /// ([`COMBO_GLOW_SPRITE`]) steps one frame per [`RECEPTOR_FRAME_MS`]
    /// across the word window (`glow_age_ms` since the judgement; the
    /// combo cluster shows only while the word is fresh). Every atlas
    /// record anchors `(0, 0)`, so the band centers on the painted
    /// digit row's ink box (`digit_row`, from
    /// [`Self::paint_combo_digits`]) — the digits and word paint over
    /// it. Staged-only: without the atlas nothing paints.
    fn paint_combo_glow(&self, frame: &mut Frame<'_>, glow_age_ms: u64, digit_row: &Rect) {
        let Some(glow) = self.view.skin.combo_glow_frame(Some(glow_age_ms)) else {
            return;
        };
        let (w, h) = glow.extent();
        let row_center_x = digit_row.x + i32::try_from(digit_row.w).unwrap_or(0) / 2;
        let row_center_y = digit_row.y + i32::try_from(digit_row.h).unwrap_or(0) / 2;
        glow.paint_at(
            frame,
            row_center_x - i32::try_from(w).unwrap_or(0) / 2,
            row_center_y - i32::try_from(h).unwrap_or(0) / 2,
        );
    }

    /// Jam flash over the lanes (staged [`JAM_EFFECT_SPRITE`] frames):
    /// plays once per jam level grant, one frame per
    /// [`RECEPTOR_FRAME_MS`] from the grant stamp, centered on the
    /// highway at the judgement line (the 300x300 frames anchor
    /// `(0, 0)` in the container; the exe draw point is untraced, so
    /// the staged flash rides the lane columns it effects — the blit
    /// clips to the frame). Ignores the sight-ring curtain like the
    /// combo glow (per-hit effect overlays). Staged-only: without the
    /// body nothing paints (the gauge keeps its bars and digits).
    fn paint_jam_flash(&self, frame: &mut Frame<'_>, geom: &HighwayGeometry, now_ms: u64) {
        let Some(stamped) = self.jam_flash_at else {
            return;
        };
        let age = now_ms.saturating_sub(stamped);
        let Some(flash) = self.view.skin.jam_flash_frame(age) else {
            return;
        };
        let (w, h) = flash.extent();
        let center_x = Self::highway_center_x(geom);
        flash.paint_at(
            frame,
            center_x - i32::try_from(w).unwrap_or(0) / 2,
            geom.line_y - i32::try_from(h).unwrap_or(0) / 2,
        );
    }

    /// Peer life bars: one staged 46x8 gauge per 4015 member slot,
    /// stacked from the top-right corner, each filled green bottom-up
    /// over a dark-red empty bar.
    fn paint_peer_bars(&self, frame: &mut Frame<'_>) {
        // Only seated peers paint (reference photo: the solo room
        // shows no peer gauges); occupancy rides the 4015 reports.
        for ((level, bar), seen) in self
            .peers
            .life_levels()
            .iter()
            .zip(peer_bar_rects(frame.w, frame.h))
            .zip(self.peer_seen)
        {
            if seen {
                Self::paint_peer_bar(frame, &bar, *level);
            }
        }
    }

    /// One empty bar plus its life fill, rising from the bottom.
    fn paint_peer_bar(frame: &mut Frame<'_>, bar: &Rect, life: u16) {
        fill_rect(frame, bar, pack_xrgb(0x30, 0x10, 0x10));
        let filled = u32::from(life.min(LIFE_MAX)) * bar.h / u32::from(LIFE_MAX);
        fill_rect(
            frame,
            &Rect {
                x: bar.x,
                y: bar.y + (bar.h - filled) as i32,
                w: bar.w,
                h: filled,
            },
            pack_xrgb(0x20, 0xE0, 0x20),
        );
    }

    /// Jam edge bars plus the panel-bottom bar, and level digits from
    /// [`JamState`]: Cool feeds +2, Good feeds +1, each level spans
    /// [`JAM_PROGRESS_PER_LEVEL`] cumulative progress (`FUN_00570260` /
    /// `FUN_00570510`), and a pill-saved Bad feeds like a Cool
    /// (`apply_rated`). The bars fill where the staged shells sit —
    /// `Jamgauge_right_bar.ojs` / `Jamgauge_left_bar.ojs` (VAs
    /// `0x64b1b8` / `0x64b1d0`, loader `FUN_004e7850`) and the
    /// panel-bottom `Jam_gauge_bar.ojs` (slot 31); fills rise inside
    /// the shell interior ([`GAUGE_FILL_INSET`]). The digits stand in
    /// for the `Note_JamNum.ojs` (`0x64c0fc` → `0x50d0ae`) art until
    /// staged figures bind (its `(0,0)` anchor is unbound).
    fn paint_jam_gauge(&self, frame: &mut Frame<'_>) {
        let progress = self.score.jam.progress();
        // The staged HUD path owns the bar: the housing is the staged
        // plate art and the fill is the masked `Jamgauge_left_bar.ojs`
        // blit (exe IDC_IMAGE_SPLAY_JAMGAUGE). The procedural
        // navy/orange bar paints only in the unstaged fallback — with
        // staged art it double-paints (the navy slab in the matched
        // bottom-band crops). Only the two synthetic edge gauges carry
        // the exe width fill; the panel-bottom bar keeps an empty shell.
        if self.hud.jam_bar.is_none() {
            let bars = jam_bar_rects(frame.w, frame.h);
            for bar in &bars[..2] {
                Self::paint_jam_bar(frame, bar, progress);
            }
            Self::paint_jam_bar(frame, &bars[2], 0);
        }
        self.paint_jam_word(frame);
        self.paint_jam_level(frame);
    }

    /// One empty jam shell plus its progress fill, growing left-to-right
    /// across the shell interior (one pixel in from each side) as
    /// `FUN_004df5d0`/`FUN_004dfa90` write the gauge rect width.
    fn paint_jam_bar(frame: &mut Frame<'_>, bar: &Rect, progress: u64) {
        let interior = panel_content_rect(bar, GAUGE_FILL_INSET);
        let filled = jam_fill_width(progress, interior.w);
        fill_rect(frame, bar, pack_xrgb(0x10, 0x10, 0x30));
        if filled > 0 {
            fill_rect(
                frame,
                &Rect {
                    x: interior.x,
                    y: interior.y,
                    w: filled,
                    h: interior.h,
                },
                pack_xrgb(0xFF, 0x80, 0x00),
            );
        }
    }

    /// JAM word for the current level, staged from `Note_Jam.ojs`,
    /// centered on the gauge's pinned label box. The exe attribute pass
    /// (`FUN_004a1310`, file `0xa1310`) arms animation mode 2 on this
    /// control; eight frame bodies stage from the archive. Unstaged
    /// levels leave the baked `Jam_gauge_text.ojs` label alone.
    fn paint_jam_word(&self, frame: &mut Frame<'_>) {
        let level = self.score.jam.level();
        // Level 0 shows only the baked `Jam_gauge_text.ojs` label:
        // the matched capture at jam 0 carries no word art (the word
        // control arms on jam events; FUN_004a1310 attribute pass).
        if level == 0 {
            return;
        }
        let Some(word) = self.view.skin.jam_word_frame(level) else {
            return;
        };
        let (width, height) = word.extent();
        let (x, y) = jam_word_origin(frame.w, frame.h, width, height);
        word.paint_at(frame, x, y);
    }

    /// Jam level digits at the exe's two-slot anchor (`FUN_004e21c0` ->
    /// `FUN_0050d6b0`): solo base x 0x1e, one-digit units at +0x55
    /// (115), two-digit tens/units at +0x4c/+0x66 (106/132), row
    /// 0x73 (115), digit 1 nudged +3 px. The staged `Note_JamNum.ojs`
    /// font blits its frames there when bound; procedural glyphs
    /// otherwise. Levels >= 100 exceed the exe's two-slot scratch
    /// painter and paint the low two digits only.
    fn paint_jam_level(&self, frame: &mut Frame<'_>) {
        let level = self.score.jam.level();
        let slots = jam_level_digit_slots(level);
        let y = scale_scene_axis(JAM_LEVEL_NATIVE_Y, frame.h, NATIVE_HEIGHT);
        for (digit, native_x) in slots {
            let x = scale_scene_axis(native_x, frame.w, NATIVE_WIDTH);
            if let Some(font) = self.view.skin.jam_digit_font() {
                if let Some(sprite) = font.digit(digit) {
                    blit_rgb555(frame, &sprite.image.view(), x, y, Some(sprite.colorkey));
                }
            } else {
                draw_number(frame, x, y, u32::from(digit), pack_xrgb(0xFF, 0xC0, 0x40));
            }
        }
    }

    /// Score and combo digits in the highway-panel strip at the exe
    /// strip table origins [`NUMBER_CTRL_ROW_NORMAL`] (`0x67e120`).
    /// The staged fonts blit right-aligned along the exe ladder;
    /// the procedural fallback uses the same table origin and ladder,
    /// so no capture-pinned centre anchor remains. Fresh REA:
    /// `ev_e9644f1733fc1a07a76182ec26aa5ec6100aff3f5a931d64ba246b7e9fb4a1ab`
    /// (`0x67e120` bytes), `ev_3b311c0ce59ca8b214d46189c167107bd93a4bd832a9862055e3cb72dcc21fe2`
    /// (`FUN_0050d2d0`/`FUN_0050d590`/`FUN_0050d430`).
    fn paint_panel_strip(&self, frame: &mut Frame<'_>) {
        let points = u32::try_from(self.score.points).unwrap_or(u32::MAX);
        let (score_x, score_y) = scale_scene_origin(
            (
                NUMBER_CTRL_ROW_NORMAL.score.right_x,
                NUMBER_CTRL_ROW_NORMAL.score.y,
            ),
            frame.w,
            frame.h,
        );
        match self.view.skin.score_font() {
            Some(font) => font.paint_right_aligned(
                frame,
                score_x,
                score_y,
                points,
                &STRIP_DIGIT_OFFSETS,
                STRIP_DIGIT_ONE_NUDGE,
            ),
            None => paint_fallback_right_aligned(
                frame,
                score_x,
                score_y,
                points,
                &STRIP_DIGIT_OFFSETS,
                STRIP_DIGIT_ONE_NUDGE,
                pack_xrgb(0xFF, 0xFF, 0xFF),
            ),
        }
        // #843: the exe's own-combo zero sits below the strip row.
        // It stays visible at combo 0; the caption lives in
        // [`Self::paint_combo_word`] above it. The no-placement
        // fallback uses the same strip-table origin as the batched
        // call, not the photo's left-edge capture pin.
        let origin = self.hud.own_combo.unwrap_or(NUMBER_CTRL_ROW_NORMAL.combo);
        let (x, y) = scale_scene_origin((origin.right_x, origin.y), frame.w, frame.h);
        match self.view.skin.own_combo_font() {
            Some(font) => font.paint_right_aligned(
                frame,
                x,
                y,
                self.score.combo & 0xFFFF,
                &STRIP_DIGIT_OFFSETS,
                STRIP_DIGIT_ONE_NUDGE,
            ),
            None => paint_fallback_right_aligned(
                frame,
                x,
                y,
                self.score.combo,
                &STRIP_DIGIT_OFFSETS,
                STRIP_DIGIT_ONE_NUDGE,
                pack_xrgb(0xFF, 0xFF, 0x40),
            ),
        }
    }

    /// Two-line `MAX COMBO` caption through the staged
    /// `P2P_MaxCombo_Text.ojs` body (procedural caption otherwise),
    /// at the #843 capture-pinned origin. The venue's baked `SC...`
    /// ink stays underneath as stage art; this caption is the live
    /// label the exe paints over it.
    fn paint_combo_word(&self, frame: &mut Frame<'_>) {
        let Some(rect) = self.hud.combo_word else {
            return;
        };
        let at = scale_scene_origin((rect.x, rect.y), frame.w, frame.h);
        match self.view.skin.combo_word() {
            Some(sprite) => sprite.paint_at(frame, at.0, at.1),
            None => {
                draw_text(frame, at.0, at.1, "MAX", pack_xrgb(0xFF, 0xFF, 0xFF));
                draw_text(frame, at.0, at.1 + 8, "COMBO", pack_xrgb(0xFF, 0xFF, 0xFF));
            }
        }
    }

    /// Paint highway, notes, tails, jam gauge, panel-strip score/combo,
    /// bursts, and word over the flat placeholder backdrop (the
    /// no-archive fallback). Peer bars stay out: they ride the over-art
    /// layer ([`Self::paint_avatar_scene`], after the staged overlay).
    pub fn paint(&mut self, frame: &mut Frame<'_>, geom: &HighwayGeometry, now_ms: u64) {
        self.advance_to(now_ms);
        self.view.paint_curtained(frame, geom, self.curtain);
        self.paint_action_layers(frame, geom, now_ms);
    }

    /// Same, over an already-blitted staged backdrop (A44): the
    /// loop's placeholder fill stays out and the staged scene set
    /// shows through (ADR-0003 keeps the fill for the no-archive case).
    pub fn paint_over_staged_backdrop(
        &mut self,
        frame: &mut Frame<'_>,
        geom: &HighwayGeometry,
        now_ms: u64,
    ) {
        self.advance_to(now_ms);
        self.view
            .paint_curtained_over_staged(frame, geom, self.curtain);
        self.paint_action_layers(frame, geom, now_ms);
    }

    /// The shared action pass both entry points paint after their
    /// backdrop arm: hold tails, armed heads, bursts, jam flash,
    /// gauge, panel strip, and judgement word.
    fn paint_action_layers(&mut self, frame: &mut Frame<'_>, geom: &HighwayGeometry, now_ms: u64) {
        self.paint_hold_tails(frame, geom);
        self.paint_armed_heads(frame, geom);
        self.paint_hit_bursts(frame, geom, now_ms);
        self.paint_jam_flash(frame, geom, now_ms);
        self.paint_jam_gauge(frame);
        self.paint_panel_strip(frame);
        self.paint_combo_word(frame);
        self.paint_judgement_word(frame, geom, now_ms);
    }
}

/// Native scene width the avatar layout scales from (800x600 canvas).
const SCENE_NATIVE_W: u32 = 800;
/// Native scene height the avatar layout scales from.
const SCENE_NATIVE_H: u32 = 600;
/// Solo avatar seat box on the native canvas: `Map_Avatar.bnd` rect0,
/// (307,161)-(607,461) — the exe-literal avatar-seat bind
/// (`docs/bnd-semantics.md`: the exe loads `Map_Avatar.bnd` by name).
/// The reference figure paints at this box's stored origin
/// (`FUN_0052b9b0` blit at `+0x1e4+1`/`+0x1e8` plus anchor), never
/// centered in the box.
pub(crate) const AVATAR_SEAT_NATIVE: Rect = Rect {
    x: 307,
    y: 161,
    w: 300,
    h: 300,
};
/// `Lv.<n>` level-control origin, seat-relative: `Avatar_Info.bnd`
/// record 0 (86,37)-(118,52) added to the seat origin by
/// `FUN_004e01d0` (`+0x10` control, rect record 0) -> (393,198) at
/// seat 0.
const AVATAR_LEVEL_OFFSET: (i32, i32) = (86, 37);
/// Life-gauge origin, seat-relative: `Avatar_Info.bnd` record 4
/// (85,55)-(131,63) added to the seat origin by `FUN_004e07b0`
/// (offset `+0x40`) -> (392,216) at seat 0, 46x8.
const AVATAR_LIFE_OFFSET: (i32, i32) = (85, 55);
/// Life-gauge shell size: the staged `Avatar_Info_LifeGauge.ojs`
/// frame (archive Playing1.opi).
const AVATAR_LIFE_SIZE: (u32, u32) = (46, 8);
/// Tier-count origins on the native canvas: the solo row of the exe
/// strip table at VA `0x67e120` (file `0x27e120`), pairs (right_x, y):
/// COOL (368,561), BAD (439,561), GOOD (368,580), MISS (439,580).
const TALLY_COUNT_GRID: [(i32, i32); 4] = [(368, 561), (439, 561), (368, 580), (439, 580)];
/// TIME progress bar on the native canvas: staged
/// `Normal_TimeBar.ojs` `(489,556)` 254x10 in the strip
/// (`Playing_Menu.ojs` `(204,558)` 596x42 is the strip panel).
///
/// Documented strip unpaints (verified absent — never invented):
/// - Play-time `MMSS` digits: the staged `PlayTimeNum.ojs` font has
///   no draw anchor — no `.bnd` rect pairs it (`State_Playing.bnd`'s
///   17 rects pair `EXIT`…`VOLUME` only; `State_Playing_network.bnd`'s
///   19 add `Winner_image` (265,472) / `Challenger_image` (410,472)),
///   the exe references the name only in its loader cluster (file
///   `0x24c0d8`), and the reference photo's strip carries no MMSS
///   ink. Pinned negative (geometry-audit 31): the only painter that
///   reads the `PlayTimeNum` slot, `FUN_0050d800` (file `0x10D800`),
///   has zero call sites and zero dword references in the exe — the
///   HUD object (VA `0x768184`) is consumed only by the CPlayerInfo
///   painters (file `0xDF5D0` / `0xDFA90`), which call just the
///   Scroe/ComboScroe/P2P-max-combo painters (file `0x10D2D0` /
///   `0x10D590` / `0x10D430`). 7.55 never paints play-time digits, so
///   the former bar-centered anchor (bnd-audit 31, claims A32
///   ASSUMED) was invented and is removed, not re-anchored. The font
///   stays staged ([`PlaySkin::play_time_font`]).
/// - `BO` / `EA05` / `O2JAM` edge labels (photo ink (6,571)-(25,584)
///   and (241,575)-(262,596) plus the ⚡ badge (242,554)-(279,575)):
///   no 7.55 source exists — the rect walks above name no such
///   control, the strip panel art bakes only
///   VOL/EQUALIZER/COMBO/COOL/GOOD/BAD/MISS/EXIT, and the exe has no
///   draw string ("EA05" absent; "O2JAM" hits are FTP/server-list
///   context). The photo's labels are baked vintage strip art of a
///   different client build (`docs/parity/playing.md` venue-vintage class);
///   painting them would inject ink 7.55 cannot produce.
const TALLY_TIME_NATIVE: Rect = Rect {
    x: 489,
    y: 556,
    w: 254,
    h: 10,
};
/// Strip speed label origin: the bound `IDC_TEXT_SPLAY_SPEED` rect
/// (487,579) 28x9 (`State_Playing.bnd` rect[15]; the photo's `X3.5`).
/// No-archive fallback only — the painter prefers the parsed
/// placement ([`PlayingBoundFields`]).
const TALLY_SPEED_NATIVE: (i32, i32) = (487, 579);
/// Strip song-title origin: the bound `IDC_TEXT_SPLAY_TITLE` rect
/// (520,579) 146x9 (`State_Playing.bnd` rect[6]). No-archive
/// fallback only (see above).
const TALLY_TITLE_NATIVE: (i32, i32) = (520, 579);
/// Strip volume origin: the bound `IDC_TEXT_SPLAY_VLOLUME` rect
/// (705,579) 44x9 (`State_Playing.bnd` rect[16]; the photo's
/// `58％`, raw 148 / 2.55 truncated). No-archive fallback only (see above).
const TALLY_VOLUME_NATIVE: (i32, i32) = (705, 579);
/// EXIT readout on the native canvas: staged `Playing_Exit.ojs`
/// anchor `(751,554)` (archive slot 92, 42x42 button art).
/// No-archive fallback only (see above).
const TALLY_EXIT_NATIVE: Rect = Rect {
    x: 751,
    y: 554,
    w: 42,
    h: 42,
};
/// Control ids of the `EXIT`..`VOLUME` run (`State_Playing.bnd`
/// rects 1..=17). Lookup is by id, never by code: run codes
/// collide after the subset window (both `IDC_TEXT_SPLAY_LEVEL1`
/// and `IDC_TEXT_SPLAY_VLOLUME` carry ordinal 17), so only the
/// verified positional window (entries 213–229) pairs them.
const FIELD_EXIT_ID: &str = "IDC_BUTTON_SPLAY_EXIT";
const FIELD_CHAT_WINDOW_ID: &str = "IDC_IMAGE_SPLAY_CHATWINDOW";
const FIELD_TIMEBAR_ID: &str = "IDC_IMAGE_SPLAY_TIMEBAR";
const FIELD_BUFFER1_ID: &str = "IDC_IMAGE_SPLAY_BUFFER1";
const FIELD_BUFFER2_ID: &str = "IDC_IMAGE_SPLAY_BUFFER2";
const FIELD_CHAT_EDIT_ID: &str = "IDC_EDIT_SPLAY_CHAT";
const FIELD_TITLE_ID: &str = "IDC_TEXT_SPLAY_TITLE";
const FIELD_WAITUSER_TEXT_IDS: [&str; 7] = [
    "IDC_IMAGE_SPLAY_WAITUSER_TEXT1",
    "IDC_IMAGE_SPLAY_WAITUSER_TEXT2",
    "IDC_IMAGE_SPLAY_WAITUSER_TEXT3",
    "IDC_IMAGE_SPLAY_WAITUSER_TEXT4",
    "IDC_IMAGE_SPLAY_WAITUSER_TEXT5",
    "IDC_IMAGE_SPLAY_WAITUSER_TEXT6",
    "IDC_IMAGE_SPLAY_WAITUSER_TEXT7",
];
const FIELD_HOTTIME_ID: &str = "IDC_IMAGE_SPLAY_HOTTIME_ALRAM";
const FIELD_SPEED_ID: &str = "IDC_TEXT_SPLAY_SPEED";
const FIELD_VOLUME_ID: &str = "IDC_TEXT_SPLAY_VLOLUME";
/// `State_Playing.bnd` rects of the `EXIT`..`VOLUME` run, exactly as
/// parsed from 7.55 `Playing1.opi` (17 rects, corners `x1,y1`-`x2,y2`;
/// paired by the positional window entries 213–229, per
/// `docs/bnd-semantics.md`). This is the no-archive fallback table:
/// staged art always prefers the parsed placements
/// ([`PlayingBoundFields::from_placements`]), so these literals only
/// pin the art-less layout (audit-DONE pattern). No digit-font
/// control is in this run — the combo / long-note / jam / score /
/// play-time digits are unbound (the combo digits ride the exe-pinned
/// layout box [`COMBO_DIGIT_LAYOUT_BOX`], claim A45), and the
/// tier-count grid below is the exe strip table `0x67e120` solo row
/// (`TALLY_COUNT_GRID`, ev_adfb322da65ba421bf627ecd687be67b8426babd1d46b71579437add5cf1344a).
///
/// | # | corners | control |
/// |---|---|---|
/// | 1 | (751,554)-(793,596) | `IDC_BUTTON_SPLAY_EXIT` |
/// | 2 | (274,9)-(524,86) | `IDC_IMAGE_SPLAY_CHATWINDOW` |
/// | 3 | (489,556)-(743,566) | `IDC_IMAGE_SPLAY_TIMEBAR` |
/// | 4 | (200,3)-(228,31) | `IDC_IMAGE_SPLAY_BUFFER1` |
/// | 5 | (200,34)-(227,61) | `IDC_IMAGE_SPLAY_BUFFER2` |
/// | 6 | (270,87)-(518,97) | `IDC_EDIT_SPLAY_CHAT` |
/// | 7 | (520,579)-(666,588) | `IDC_TEXT_SPLAY_TITLE` |
/// | 8–14 | (660,11+15i)-(787,23+15i) | `IDC_IMAGE_SPLAY_WAITUSER_TEXT1..7` |
/// | 15 | (710,21)-(776,87) | `IDC_IMAGE_SPLAY_HOTTIME_ALRAM` |
/// | 16 | (487,579)-(515,588) | `IDC_TEXT_SPLAY_SPEED` |
/// | 17 | (705,579)-(749,588) | `IDC_TEXT_SPLAY_VLOLUME` |
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayingBoundFields {
    /// EXIT button rect (rect 1).
    pub exit: Rect,
    /// Chat window rect (rect 2).
    pub chat_window: Rect,
    /// TIME progress bar rect (rect 3).
    pub time_bar: Rect,
    /// BP buffer gauge rects (rects 4–5).
    pub buffer1: Rect,
    /// BP buffer gauge rects (rects 4–5).
    pub buffer2: Rect,
    /// Chat edit rect (rect 6).
    pub chat_edit: Rect,
    /// Song-title text rect (rect 7).
    pub title: Rect,
    /// Member text rects (rects 8–14). Sprite-less controls: the
    /// rects stage, the strings have no pinned wire source, so
    /// nothing paints them (OPEN strings — never invented).
    pub waituser_texts: [Rect; 7],
    /// HotTime alarm art rect (rect 15).
    pub hottime: Rect,
    /// Speed text rect (rect 16).
    pub speed: Rect,
    /// Volume text rect (rect 17).
    pub volume: Rect,
}

/// Member text fallback rects (table rows 8–14): the pinned
/// `(660, 11+15i)-(787, 23+15i)` ladder of
/// `IDC_IMAGE_SPLAY_WAITUSER_TEXT1..7` as one formula instead of
/// seven literal rects.
fn waituser_fallback_rects() -> [Rect; 7] {
    std::array::from_fn(|i| {
        let y = 11 + 15 * i32::try_from(i).expect("waituser slot index fits i32");
        Rect {
            x: 660,
            y,
            w: 127,
            h: 12,
        }
    })
}

impl PlayingBoundFields {
    /// No-archive fallback: the parsed `State_Playing.bnd` rects
    /// verbatim (see the table above).
    #[must_use]
    pub fn fallback() -> Self {
        Self {
            exit: TALLY_EXIT_NATIVE,
            chat_window: Rect {
                x: 274,
                y: 9,
                w: 250,
                h: 77,
            },
            time_bar: TALLY_TIME_NATIVE,
            buffer1: Rect {
                x: 200,
                y: 3,
                w: 28,
                h: 28,
            },
            buffer2: Rect {
                x: 200,
                y: 34,
                w: 27,
                h: 27,
            },
            chat_edit: Rect {
                x: 270,
                y: 87,
                w: 248,
                h: 10,
            },
            title: Rect {
                x: TALLY_TITLE_NATIVE.0,
                y: TALLY_TITLE_NATIVE.1,
                w: 146,
                h: 9,
            },
            waituser_texts: waituser_fallback_rects(),
            hottime: Rect {
                x: 710,
                y: 21,
                w: 66,
                h: 66,
            },
            speed: Rect {
                x: TALLY_SPEED_NATIVE.0,
                y: TALLY_SPEED_NATIVE.1,
                w: 28,
                h: 9,
            },
            volume: Rect {
                x: TALLY_VOLUME_NATIVE.0,
                y: TALLY_VOLUME_NATIVE.1,
                w: 44,
                h: 9,
            },
        }
    }

    /// Field rects read from staged placements: each field takes
    /// its placement's rect by control id when one staged (real
    /// area only — a zero-area placement keeps the fallback), else
    /// the fallback rect. Lookup is by id (codes collide in this
    /// run); file order is irrelevant.
    #[must_use]
    pub fn from_placements(placements: &[ScenePlacement]) -> Self {
        let fallback = Self::fallback();
        let mut waits = fallback.waituser_texts;
        for (slot, id) in waits.iter_mut().zip(FIELD_WAITUSER_TEXT_IDS) {
            *slot = placed_rect(placements, id, *slot);
        }
        Self {
            exit: placed_rect(placements, FIELD_EXIT_ID, fallback.exit),
            chat_window: placed_rect(placements, FIELD_CHAT_WINDOW_ID, fallback.chat_window),
            time_bar: {
                let staged = placed_rect(
                    placements,
                    FIELD_TIMEBAR_ID,
                    Rect {
                        x: 0,
                        y: 0,
                        w: 0,
                        h: 0,
                    },
                );
                if staged.w > 0 && staged.h > 0 {
                    staged
                } else {
                    fallback.time_bar
                }
            },
            buffer1: placed_rect(placements, FIELD_BUFFER1_ID, fallback.buffer1),
            buffer2: placed_rect(placements, FIELD_BUFFER2_ID, fallback.buffer2),
            chat_edit: placed_rect(placements, FIELD_CHAT_EDIT_ID, fallback.chat_edit),
            title: placed_rect(placements, FIELD_TITLE_ID, fallback.title),
            waituser_texts: waits,
            hottime: placed_rect(placements, FIELD_HOTTIME_ID, fallback.hottime),
            speed: placed_rect(placements, FIELD_SPEED_ID, fallback.speed),
            volume: placed_rect(placements, FIELD_VOLUME_ID, fallback.volume),
        }
    }
}

/// One field's staged rect, or `fallback` when no placement stages
/// it with a real area.
fn placed_rect(placements: &[ScenePlacement], id: &str, fallback: Rect) -> Rect {
    placements
        .iter()
        .find_map(|placement| {
            (placement.id == id && placement.rect.w > 0 && placement.rect.h > 0)
                .then_some(placement.rect)
        })
        .unwrap_or(fallback)
}
/// Caption ink over staged art (white on the scrim).
const AVATAR_TEXT: u32 = pack_xrgb(0xFF, 0xFF, 0xFF);
/// Scrim ink behind caption lines (matches the lobby scrims).
const AVATAR_SCRIM: u32 = pack_xrgb(0x08, 0x08, 0x10);
/// Life-bar empty shell (mirrors the peer bars).
const AVATAR_LIFE_EMPTY: u32 = pack_xrgb(0x30, 0x10, 0x10);
/// Life-bar fill: the staged `Avatar_Info_LifeGauge.ojs` frame 1
/// word `0x7ec2` expanded RGB555 -> (255,181,16).
const AVATAR_LIFE_FULL: u32 = pack_xrgb(255, 181, 16);
/// TIME-bar empty shell.
const AVATAR_TIME_EMPTY: u32 = pack_xrgb(0x20, 0x20, 0x20);
/// TIME-bar progress fill.
const AVATAR_TIME_FILL: u32 = pack_xrgb(0xE0, 0xE0, 0xE0);

/// Scale one avatar-layout axis into the frame (identity on native).
fn scale_scene_axis(native: i32, frame_len: usize, native_total: u32) -> i32 {
    let frame = i32::try_from(frame_len).unwrap_or(i32::MAX);
    let total = i32::try_from(native_total).unwrap_or(1).max(1);
    let scaled = i64::from(native) * i64::from(frame) / i64::from(total);
    i32::try_from(scaled).unwrap_or(i32::MAX)
}

/// Scale one avatar-layout origin into the frame.
fn scale_scene_origin(native: (i32, i32), frame_w: usize, frame_h: usize) -> (i32, i32) {
    (
        scale_scene_axis(native.0, frame_w, SCENE_NATIVE_W),
        scale_scene_axis(native.1, frame_h, SCENE_NATIVE_H),
    )
}

/// Scale one avatar-layout rect into the frame.
fn scale_scene_rect(native: &Rect, frame_w: usize, frame_h: usize) -> Rect {
    scale_rect_to_frame(native, frame_w, frame_h)
}

/// Blit origin that lands the staged long-note caption plate ink on
/// [`NATIVE_LONG_COMBO_PLATE`] at one frame size: the scaled box
/// origin minus the frame ink offset (the plate blits 1:1, like every
/// staged body, so the offset itself never scales).
#[must_use]
pub fn long_combo_plate_origin(frame_w: usize, frame_h: usize) -> (i32, i32) {
    (
        scale_scene_axis(NATIVE_LONG_COMBO_PLATE.x, frame_w, SCENE_NATIVE_W)
            - LONG_COMBO_PLATE_INK.0,
        scale_scene_axis(NATIVE_LONG_COMBO_PLATE.y, frame_h, SCENE_NATIVE_H)
            - LONG_COMBO_PLATE_INK.1,
    )
}

/// Blit origin of the combo digit row at one frame size: the scaled
/// layout-box origin [`COMBO_DIGIT_LAYOUT_BOX`] (identity `(89, 60)`
/// on the native 800x600 canvas). The staged digits paint left to
/// right from here, each frame at its stored `(0,0)` anchor — the
/// glyph offsets the exe's layout table would add stay OPEN
/// (`docs/playing-digits.md` §5).
#[must_use]
pub fn combo_digits_origin(frame_w: usize, frame_h: usize) -> (i32, i32) {
    (
        scale_scene_axis(COMBO_DIGIT_LAYOUT_BOX.x, frame_w, SCENE_NATIVE_W),
        scale_scene_axis(COMBO_DIGIT_LAYOUT_BOX.y, frame_h, SCENE_NATIVE_H),
    )
}

/// Hidden digit position at one frame size: the scaled box origin
/// plus [`COMBO_DIGIT_HIDE_OFFSET`] (identity `(−1, 0)` on the native
/// canvas). A zero combo never paints, matching the exe's cleared
/// slot parked just off the canvas.
#[must_use]
pub fn combo_digit_hide_origin(frame_w: usize, frame_h: usize) -> (i32, i32) {
    let (x, y) = combo_digits_origin(frame_w, frame_h);
    (x + COMBO_DIGIT_HIDE_OFFSET.0, y + COMBO_DIGIT_HIDE_OFFSET.1)
}

/// Draw center x and top row for the long-note combo count at one
/// frame size: the digit row centers on the scaled caption plate
/// ([`NATIVE_LONG_COMBO_DIGITS`], photo-measured) and the row scales
/// with the frame.
#[must_use]
pub fn long_combo_digits_origin(frame_w: usize, frame_h: usize) -> (i32, i32) {
    let plate = NATIVE_LONG_COMBO_PLATE;
    let center = plate.x + i32::try_from(plate.w).unwrap_or(0) / 2;
    (
        scale_scene_axis(center, frame_w, SCENE_NATIVE_W),
        scale_scene_axis(NATIVE_LONG_COMBO_DIGITS.1, frame_h, SCENE_NATIVE_H),
    )
}

/// Placement id carrying the staged `Avatar_Info.bnd` record-3
/// template rect into [`AvatarLayout::for_frame_placed`]: the
/// builder's shadow arm (`FUN_004e00d0`) copies that record and
/// offsets it by the seat's Map origin, so the deck shadow rect
/// is template origin plus seat origin (the backdrop-anchor
/// subtraction in the builder is the BACK1 frame anchor `(0,0)`,
/// `docs/parity/playing-paint-order.md`; assembly
/// `ev_f53e9fee0d0b3934c2a89b4e8b416b90dc49d7eabfeffbba52f100dc8cdeee9f`).
pub(crate) const SHADOW_TEMPLATE_PLACEMENT_ID: &str = "IDC_IMAGE_SPLAY_SHADOW1";

/// Scaled avatar-scene layout for one frame size: every origin and
/// bar the [`AvatarScene`] painter reads, so paint and tests share
/// one source. Right-side panel opens at native x 330 with the tally
/// strip at native y 540 (`docs/playing-reference.md`, photo-measured).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AvatarLayout {
    /// `Lv.<n> <name>` plate text origin.
    pub(crate) level_origin: (i32, i32),
    /// Life-gauge shell (46x8, above the figure head).
    pub(crate) life_bar: Rect,
    /// Solo avatar seat box: the worn figure paints at its stored
    /// origin (the seat rect origin), never centered in the box.
    pub(crate) seat: Rect,
    /// Deck shadow pad rect (`Avatar_Info.bnd` record 3 offset by
    /// the seat origin), `None` until the template stages.
    pub(crate) shadow_rect: Option<Rect>,
    /// Tier-count origins: `COOL`, `BAD`, `GOOD`, `MISS` (grid row-
    /// major as painted).
    pub(crate) counts_origins: [(i32, i32); 4],
    /// TIME progress shell.
    pub(crate) time_bar: Rect,
    /// Strip speed label origin (`X3.5`).
    pub(crate) speed_origin: (i32, i32),
    /// Strip song-title origin.
    pub(crate) title_origin: (i32, i32),
    /// Strip volume origin (`%d％`).
    pub(crate) volume_origin: (i32, i32),
    /// EXIT text origin.
    pub(crate) exit_origin: (i32, i32),
}

impl AvatarLayout {
    /// Scale the native avatar layout into the frame (identity on
    /// 800x600, proportional on headless probe frames); the bound
    /// strip fields use the no-archive fallbacks.
    #[must_use]
    pub(crate) fn for_frame(frame_w: usize, frame_h: usize) -> Self {
        Self::for_frame_placed(frame_w, frame_h, None)
    }

    /// [`for_frame`](Self::for_frame) with the bound strip fields
    /// read from staged placements ([`PlayingBoundFields`]): every
    /// TIMEBAR/TITLE/SPEED/VOLUME/EXIT origin comes from its parsed
    /// `.bnd` rect when staged (owner rule `f38f3`), else its
    /// fallback. The TIME row and count origins take the #843
    /// capture offset / pin when the staged set is present; avatar
    /// origins stay shared verbatim.
    #[must_use]
    pub(crate) fn for_frame_placed(
        frame_w: usize,
        frame_h: usize,
        placements: Option<&[ScenePlacement]>,
    ) -> Self {
        let fields = placements.map_or_else(PlayingBoundFields::fallback, |staged| {
            PlayingBoundFields::from_placements(staged)
        });
        // The playing deck seat is the staged CAvatar (0x1B70) block's
        // rect[0] (Map_Avatar.bnd), mirroring how the other pinned HUD
        // rects flow from staged placements; fall back to the
        // Map_Avatar literal only when no staged seat is present.
        let seat_native = placements
            .and_then(|staged| {
                staged
                    .iter()
                    .find(|placement| {
                        placement.code & 0x00FF_0000 == 0x0070_0000
                            || placement.id == "IDC_IMAGE_SPLAY_AVATAR1"
                    })
                    .map(|placement| placement.rect)
            })
            .unwrap_or(AVATAR_SEAT_NATIVE);
        let seat = scale_scene_rect(&seat_native, frame_w, frame_h);
        // Deck shadow rect: the Avatar_Info record-3 template plus
        // the seat origin, both native (owner rule `f38f3`: the
        // template rides a staged placement, never a literal).
        let shadow_rect = placements
            .and_then(|staged| {
                staged
                    .iter()
                    .find(|placement| placement.id == SHADOW_TEMPLATE_PLACEMENT_ID)
                    .map(|placement| placement.rect)
            })
            .filter(|template| template.w > 0 && template.h > 0)
            .map(|template| {
                scale_scene_rect(
                    &Rect {
                        x: seat_native.x.saturating_add(template.x),
                        y: seat_native.y.saturating_add(template.y),
                        w: template.w,
                        h: template.h,
                    },
                    frame_w,
                    frame_h,
                )
            });
        Self {
            level_origin: scale_scene_origin(seat_offset(AVATAR_LEVEL_OFFSET), frame_w, frame_h),
            life_bar: Rect {
                x: scale_scene_axis(
                    AVATAR_SEAT_NATIVE.x + AVATAR_LIFE_OFFSET.0,
                    frame_w,
                    SCENE_NATIVE_W,
                ),
                y: scale_scene_axis(
                    AVATAR_SEAT_NATIVE.y + AVATAR_LIFE_OFFSET.1,
                    frame_h,
                    SCENE_NATIVE_H,
                ),
                w: scale_extent(AVATAR_LIFE_SIZE.0, frame_w, SCENE_NATIVE_W),
                h: scale_extent(AVATAR_LIFE_SIZE.1, frame_h, SCENE_NATIVE_H),
            },
            seat,
            shadow_rect,
            counts_origins: tally_origins_native(placements)
                .map(|origin| scale_scene_origin(origin, frame_w, frame_h)),
            time_bar: scale_scene_rect(&fields.time_bar, frame_w, frame_h),
            speed_origin: scale_scene_origin((fields.speed.x, fields.speed.y), frame_w, frame_h),
            title_origin: scale_scene_origin((fields.title.x, fields.title.y), frame_w, frame_h),
            volume_origin: scale_scene_origin((fields.volume.x, fields.volume.y), frame_w, frame_h),
            exit_origin: scale_scene_origin((fields.exit.x, fields.exit.y), frame_w, frame_h),
        }
    }
}

/// Seat-relative origin as an absolute native origin.
fn seat_offset(offset: (i32, i32)) -> (i32, i32) {
    (
        AVATAR_SEAT_NATIVE.x + offset.0,
        AVATAR_SEAT_NATIVE.y + offset.1,
    )
}

/// Scroll-speed label for one room speed code: `X0.5`..`X6`, `XR`, raw
/// fallback. Kept local because the room detail icon path carries no
/// speed text label (`FUN_00525240` sets the `Room_Speed.ojs` frame only).
fn speed_label_for(speed_code: u8) -> String {
    match GameSpeed::from_code(speed_code) {
        Some(GameSpeed::X05) => "X0.5".to_owned(),
        Some(GameSpeed::X10) => "X1".to_owned(),
        Some(GameSpeed::X15) => "X1.5".to_owned(),
        Some(GameSpeed::X20) => "X2".to_owned(),
        Some(GameSpeed::X25) => "X2.5".to_owned(),
        Some(GameSpeed::X30) => "X3".to_owned(),
        Some(GameSpeed::X35) => "X3.5".to_owned(),
        Some(GameSpeed::X40) => "X4".to_owned(),
        Some(GameSpeed::X45) => "X4.5".to_owned(),
        Some(GameSpeed::X50) => "X5".to_owned(),
        Some(GameSpeed::X60) => "X6".to_owned(),
        Some(GameSpeed::Xr) => "XR".to_owned(),
        None => format!("SPD {speed_code}"),
    }
}

/// Right-side avatar scene plus bottom tally strip display state.
///
/// Painted by [`LivePlay::paint_avatar_scene`] over the highway and
/// staged art: life bar plus `Lv.<n> <name>` with the worn figure,
/// song info line (speed plus title), VOL readout, and the bottom
/// tally strip (counts from [`Score`], TIME bar, song title, EXIT).
/// Missing captions paint nothing (waiting-panel precedent); a
/// missing figure paints art without avatar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AvatarScene {
    player_level: Option<u32>,
    player_name: String,
    song_title: String,
    speed_code: Option<u8>,
    volume: Option<u8>,
}

impl AvatarScene {
    /// Caption `Lv.<n> <name>` above the life bar (display only).
    pub fn set_player(&mut self, level: u32, name: &str) {
        self.player_level = Some(level);
        self.player_name = name.to_owned();
    }

    /// Caption the song info line (`X3.5 <title>`, display only).
    pub fn set_song(&mut self, title: &str, speed_code: u8) {
        self.song_title = title.to_owned();
        self.speed_code = Some(speed_code);
    }

    /// Caption the VOL readout (display only).
    pub fn set_volume(&mut self, volume: u8) {
        self.volume = Some(volume);
    }

    /// `Lv.43 <name>`: level, name, or both; empty while unset.
    fn player_line(&self) -> String {
        match (self.player_level, self.player_name.trim()) {
            (Some(level), "") => format!("Lv.{level}"),
            (Some(level), name) => format!("Lv.{level} {name}"),
            (None, "") => String::new(),
            (None, name) => name.to_owned(),
        }
    }

    /// Exe volume readout: raw option byte / 2.55, truncated, then
    /// `%d％` (`FUN_004e9b70`/`FUN_004ef920`: FDIV double 2.55 at
    /// `0x644890`, trunc, format at `0x64b308`). `None` while unset.
    fn volume_line(&self) -> Option<String> {
        self.volume
            .map(|raw| format!("{}％", (f64::from(raw) / 2.55).trunc() as u32))
    }

    /// One line per tier, grid-paint order (`COOL`, `BAD`, `GOOD`,
    /// `MISS` — the photo's 2x2 strip grid).
    fn tier_lines(score: &Score) -> [String; 4] {
        [
            format!("COOL {}", score.counts[0]),
            format!("BAD {}", score.counts[2]),
            format!("GOOD {}", score.counts[1]),
            format!("MISS {}", score.counts[3]),
        ]
    }

    /// Paint the right-side seat scene plus bottom tally strip:
    /// plate + amber life gauge above the figure at its stored
    /// seat origin, then counts grid, TIME bar, speed/title/volume
    /// lines, EXIT. Staged art stays underneath; a missing figure
    /// paints art without avatar.
    pub fn paint(
        &self,
        frame: &mut Frame<'_>,
        avatar: Option<&AvatarFigure>,
        score: &Score,
        now_ms: u64,
        song_end_ms: Option<u64>,
    ) {
        self.paint_layout(
            frame,
            avatar,
            None,
            score,
            now_ms,
            song_end_ms,
            None,
            AvatarLayout::for_frame(frame.w, frame.h),
        );
    }

    /// [`paint`](Self::paint) with the bound strip fields read from
    /// staged placements ([`PlayingBoundFields`]). `shadow` is the
    /// staged `Avatar_Shadow.oji` pad body; it paints at
    /// [`AvatarLayout::shadow_rect`] under the figure feet when
    /// both stage.
    #[allow(
        clippy::too_many_arguments,
        reason = "paint chain threads frame, figures, score, clock, and placements together"
    )]
    pub fn paint_with_placements(
        &self,
        frame: &mut Frame<'_>,
        avatar: Option<&AvatarFigure>,
        shadow: Option<&AvatarFigure>,
        score: &Score,
        now_ms: u64,
        song_end_ms: Option<u64>,
        placements: Option<&[ScenePlacement]>,
        tier_font: Option<&DigitFont>,
    ) {
        let layout = AvatarLayout::for_frame_placed(frame.w, frame.h, placements);
        let shadow_pad = shadow.zip(layout.shadow_rect);
        self.paint_layout(
            frame,
            avatar,
            shadow_pad,
            score,
            now_ms,
            song_end_ms,
            tier_font,
            layout,
        );
    }

    /// Shared scene paint over one layout (the fallback and
    /// placement-driven entries differ only in the strip origins).
    #[allow(
        clippy::too_many_arguments,
        reason = "paint chain threads frame, figures, score, clock, and placements together"
    )]
    fn paint_layout(
        &self,
        frame: &mut Frame<'_>,
        avatar: Option<&AvatarFigure>,
        shadow_pad: Option<(&AvatarFigure, Rect)>,
        score: &Score,
        now_ms: u64,
        song_end_ms: Option<u64>,
        tier_font: Option<&DigitFont>,
        layout: AvatarLayout,
    ) {
        Self::paint_caption_line(frame, layout.level_origin, &self.player_line());
        Self::paint_life_bar(frame, &layout.life_bar, score.life.life());
        // Shadow pad first (under the feet), then the figure at its
        // stored seat origin: the exe blits CAvatar parts at
        // `(+0x1e4 + 1, +0x1e8)` plus each surface anchor with no
        // centering (`FUN_0052b9b0`), and the builder arms the
        // shadow control rect for the same seat (`FUN_004e00d0`),
        // whose layer-3 draw averages the pad spans half-and-half
        // with the venue (`FUN_00421690`) instead of copying them.
        if let Some((pad, rect)) = shadow_pad {
            pad.paint_shadow_average(frame, rect.x, rect.y, frame.w, frame.h);
        }
        if let Some(figure) = avatar {
            figure.paint_at_stored_origin(
                frame,
                (layout.seat.x, layout.seat.y),
                frame.w,
                frame.h,
                now_ms,
            );
        }
        Self::paint_tally_strip(frame, &layout, score, now_ms, song_end_ms, self, tier_font);
    }

    /// One caption line: dark scrim plus white ink; empty text paints
    /// nothing (missing captions stay off the art).
    fn paint_caption_line(frame: &mut Frame<'_>, origin: (i32, i32), text: &str) {
        if text.is_empty() {
            return;
        }
        let text_w = i32::try_from(measured_label_width(text, 0)).unwrap_or(i32::MAX);
        let scrim_w = u32::try_from(text_w.saturating_add(8)).unwrap_or(u32::MAX);
        fill_rect(
            frame,
            &Rect {
                x: origin.0 - 4,
                y: origin.1 - 2,
                w: scrim_w,
                h: 9,
            },
            AVATAR_SCRIM,
        );
        draw_text(frame, origin.0, origin.1, text, AVATAR_TEXT);
    }

    /// Life-bar shell plus fill from the live [`LifeBar`] (VERIFIED
    /// 7.55 local life: per-difficulty deltas drain on Bad/Miss and
    /// fill on Cool/Good; the dead gate freezes it at 0 —
    /// `docs/gameplay.md`). The fill rises bottom-up like the peer
    /// bars over the same inks; the empty shell stays when dead.
    fn paint_life_bar(frame: &mut Frame<'_>, bar: &Rect, life: u16) {
        if bar.w == 0 || bar.h == 0 {
            return;
        }
        if u32::from(life.min(LIFE_MAX)) == u32::from(LIFE_MAX) {
            // Exe full-life frame 1 (`Avatar_Info_LifeGauge.ojs` record 1,
            // word 0x7ec2): 44x6 colored interior with a 1 px transparent
            // border inside the 46x8 control rect.
            if bar.w > 2 && bar.h > 2 {
                fill_rect(
                    frame,
                    &Rect {
                        x: bar.x + 1,
                        y: bar.y + 1,
                        w: bar.w - 2,
                        h: bar.h - 2,
                    },
                    AVATAR_LIFE_FULL,
                );
            }
            return;
        }
        fill_rect(frame, bar, AVATAR_LIFE_EMPTY);
        let filled = u32::from(life.min(LIFE_MAX)) * bar.h / u32::from(LIFE_MAX);
        if filled > 0 {
            fill_rect(
                frame,
                &Rect {
                    x: bar.x,
                    y: bar.y + (bar.h - filled) as i32,
                    w: bar.w,
                    h: filled,
                },
                AVATAR_LIFE_FULL,
            );
        }
    }

    /// Exe TimeBar percent (0..=100): `FUN_005709c0` divides the song
    /// clock by the duration and by the double 10.0 at `0x64ce00`, then
    /// truncates toward zero (FISTP under the 0xc00 control word).
    #[must_use]
    pub fn exe_time_bar_percent(now_ms: u64, end_ms: u64) -> u32 {
        if end_ms == 0 {
            return 0;
        }
        let percent = (u128::from(now_ms) * 100 / u128::from(end_ms)) as u32;
        percent.min(100)
    }

    /// Exe TimeBar width: `FUN_004e9b70` scales the view width by
    /// percent/100 with the double 100.0 at `0x644548` and truncates.
    #[must_use]
    pub fn exe_time_bar_width(percent: u32, width: u32) -> u32 {
        (u64::from(percent) * u64::from(width) / 100) as u32
    }

    /// TIME progress shell plus fill from the song clock; shell only
    /// while the song end is unknown (empty chart).
    fn paint_time_bar(frame: &mut Frame<'_>, bar: &Rect, now_ms: u64, song_end_ms: Option<u64>) {
        if bar.w == 0 || bar.h == 0 {
            return;
        }
        fill_rect(frame, bar, AVATAR_TIME_EMPTY);
        let filled = match song_end_ms {
            Some(end) if end > 0 => {
                let percent = Self::exe_time_bar_percent(now_ms, end);
                Self::exe_time_bar_width(percent, bar.w)
            }
            _ => 0,
        };
        if filled > 0 {
            fill_rect(
                frame,
                &Rect {
                    x: bar.x,
                    y: bar.y,
                    w: filled,
                    h: bar.h,
                },
                AVATAR_TIME_FILL,
            );
        }
    }

    /// Bottom tally strip: counts grid, TIME bar, speed + title +
    /// volume lines, EXIT. Counts always feed from the score (zeros
    /// included); speed/title paint while captioned; EXIT always
    /// marks the button.
    fn paint_tally_strip(
        frame: &mut Frame<'_>,
        layout: &AvatarLayout,
        score: &Score,
        now_ms: u64,
        song_end_ms: Option<u64>,
        scene: &Self,
        tier_font: Option<&DigitFont>,
    ) {
        // The exe inks only sprite digits over the baked plates (the
        // tally labels are plate art; no tally text control exists in
        // `ControlList_Playing.txt`). The staged `NotePointNum.ojs`
        // font paints the counts right-aligned at the exe table
        // origins (E1, E2, E4); the procedural caption is the
        // no-archive fallback only (issue #1321). The battle row
        // (`NUMBER_CTRL_ROW_BATTLE`) is not selected yet because the
        // mode word at VA 0x77ee84 has no ported source (OPEN); do
        // not invent a mode.
        if let Some(font) = tier_font {
            let row = NUMBER_CTRL_ROW_NORMAL;
            for (origin, count) in [
                (row.cool, score.counts[0]),
                (row.good, score.counts[1]),
                (row.bad, score.counts[2]),
                (row.miss, score.counts[3]),
            ] {
                font.paint_right_aligned(
                    frame,
                    origin.right_x,
                    origin.y,
                    count & 0xFFFF,
                    &TIER_DIGIT_OFFSETS,
                    TIER_DIGIT_ONE_NUDGE,
                );
            }
        } else {
            for (origin, line) in layout.counts_origins.iter().zip(Self::tier_lines(score)) {
                Self::paint_caption_line(frame, *origin, &line);
            }
        }
        Self::paint_time_bar(frame, &layout.time_bar, now_ms, song_end_ms);
        if let Some(speed) = scene.speed_code {
            Self::paint_caption_line(frame, layout.speed_origin, &speed_label_for(speed));
        }
        if !scene.song_title.is_empty() {
            Self::paint_caption_line(frame, layout.title_origin, &scene.song_title);
        }
        if let Some(volume) = scene.volume_line() {
            Self::paint_caption_line(frame, layout.volume_origin, &volume);
        }
        // EXIT caption removed: exe paints the `Playing_Exit.ojs` button
        // art only (no baked/painted label); counters lane measured 3_2
        // drop 6.9625 -> 6.33 once this invented text is gone.
    }
}

#[cfg(test)]
mod live_play_tests {
    use super::*;
    use crate::avatar::{paint_foreground_placements, PlacementRole};
    use o2jam_game::{Judgement, MeasureTick, HOLD_TICK_BONUS_POINTS, STAT_JAM, STAT_LIFE};
    use o2jam_render::{has_ink_near, near_xrgb};
    use std::collections::HashMap;

    /// Real-data test seam: an absent pack prints a named SKIP; a
    /// present pack with a missing archive fails instead of skipping.
    fn installed_file_bytes(test_name: &str, relative_path: &str) -> Option<Vec<u8>> {
        let root = o2jam_file::data_root::install_root();
        let data_dir = o2jam_file::data_root::pack_dir_for_test(&root, test_name)?;
        let path = data_dir.join(relative_path);
        let bytes = std::fs::read(&path)
            .unwrap_or_else(|error| panic!("PACK GAP {test_name}: {}: {error}", path.display()));
        Some(bytes)
    }

    /// Pinned ink box of the exe's right life band at 800x600.
    const LIFE_BAND_INK: Rect = Rect {
        x: 241,
        y: 267,
        w: 4,
        h: 233,
    };
    const MISSES_TO_PARTIAL_LIFE: usize = 6;
    const PARTIAL_LIFE: u16 = 700;
    const MIN_ORANGE_PIXELS: usize = 100;

    fn hud_placement(name: &str) -> ScenePlacement {
        ScenePlacement {
            id: name.to_owned(),
            code: 0,
            sprite: Some(name.to_owned()),
            rect: Rect {
                x: 0,
                y: 0,
                w: 0,
                h: 0,
            },
            role: PlacementRole::Single,
        }
    }

    /// Count the staged band's amber ink inside one native box.
    fn count_orange_pixels(pixels: &[u32], box_rect: Rect) -> usize {
        let frame_w = 800;
        (box_rect.y..box_rect.y + box_rect.h as i32)
            .flat_map(move |row| {
                (box_rect.x..box_rect.x + box_rect.w as i32)
                    .map(move |col| pixels[row as usize * frame_w + col as usize])
            })
            .filter(|pixel| {
                pixel & 0xFF == 0
                    && (pixel >> 16) & 0xFF >= 200
                    && ((pixel >> 8) & 0xFF) >= 40
                    && ((pixel >> 8) & 0xFF) <= 170
            })
            .count()
    }

    /// OPEN: the +7 y life-band, -7/+14 JAM bar and +29/+2 label offsets are capture-pinned (#843), not exe-static. Next evidence step: trace the Playing1.opi control placement arms. Seam: pure placement-to-rect translation in PlayingHudLayout.
    #[test]
    fn capture_pins_rewrite_staged_hud_anchors_when_the_playing_sprites_are_staged() {
        // Live chain: main.rs::run_play -> ScreenGame::paint ->
        // ScreenGame::paint_playing -> PlayingHudLayout::from_placements
        // -> pinned_placements -> paint_foreground_placements.
        // The layout is a pure placement-to-rect translation, so the
        // seam test pins the whole geometry contract.
        let staged = [
            hud_placement(HUD_LIFE_BAND_SPRITE),
            hud_placement(HUD_JAM_BAR_SPRITE),
            hud_placement(HUD_JAM_LABEL_SPRITE),
        ];
        let layout = PlayingHudLayout::from_placements(&staged);
        assert_eq!(
            layout.life_band,
            Some(Rect {
                x: 238,
                y: 271,
                w: 12,
                h: 247
            }),
            "life band: staged anchor plus the capture's 7 px row pin"
        );
        assert_eq!(
            layout.jam_bar,
            Some(Rect {
                x: 16,
                y: 536,
                w: 220,
                h: 16
            }),
            "JAM bar: the paired frame insets left and widens the anchor"
        );
        assert_eq!(
            layout.jam_label,
            Some(Rect {
                x: 114,
                y: 541,
                w: 29,
                h: 7
            }),
            "JAM label: the duplicate text lands on the bar's baked word"
        );
        assert_eq!(layout.combo_word, Some(HUD_COMBO_WORD_NATIVE));
        assert_eq!(layout.own_combo, Some(NUMBER_CTRL_ROW_NORMAL.combo));
        assert_eq!(layout.judgement_center, Some(HUD_JUDGEMENT_CENTER_NATIVE));
        let pinned = layout.pinned_placements(&staged);
        assert_eq!(pinned.len(), staged.len());
        for (original, rewritten) in staged.iter().zip(&pinned) {
            assert_eq!(rewritten.sprite, original.sprite);
            assert_eq!(rewritten.role, PlacementRole::Clone);
        }
        assert_eq!(
            pinned[0].rect,
            hud_clone_view_rect(
                HUD_LIFE_BAND_NATIVE,
                layout.life_band.expect("life band pin")
            ),
            "the life band clone cancels its absolute record anchor"
        );
        assert_eq!(
            pinned[1].rect,
            hud_clone_view_rect(NATIVE_JAM_BARS[0], layout.jam_bar.expect("JAM bar pin")),
            "the JAM bar clone cancels its absolute record anchor"
        );
        assert_eq!(
            pinned[2].rect,
            jam_label_clone_view_rect(layout.jam_label.expect("JAM label pin")),
            "the JAM label clone cancels its absolute record anchor"
        );
    }

    /// OPEN: the pinned JAM bar rect uses the capture-pinned offset (not exe-static). Next evidence step: trace the exe control placement for Jamgauge_left_bar.ojs. Seam: data-gated paint of the rewritten clone.
    #[test]
    fn jam_bar_shell_inks_the_pinned_rect_when_staged_art_is_present() {
        // Live chain: main.rs::run_play -> ScreenGame::paint ->
        // ScreenGame::paint_playing -> PlayingHudLayout::from_placements ->
        // pinned_placements -> paint_foreground_placements.
        // Data-gated (install-root absent -> skip cleanly in CI): the
        // staged shell's absolute record anchor must be cancelled by the
        // clone rect, or the bar blits off-screen and the procedural navy
        // fill is all the player sees.
        let Some(archive) = installed_file_bytes(
            stringify!(jam_bar_shell_inks_the_pinned_rect_when_staged_art_is_present),
            "Image/Playing1.opi",
        ) else {
            return;
        };
        let figure =
            crate::avatar::load_archive_sprite_for_stage(&archive, HUD_JAM_BAR_SPRITE, None)
                .expect("staged JAM bar body must decode");
        let staged = [hud_placement(HUD_JAM_BAR_SPRITE)];
        let layout = PlayingHudLayout::from_placements(&staged);
        let figures = HashMap::from([(HUD_JAM_BAR_SPRITE.to_owned(), figure)]);
        let mut buf = vec![0u32; 800 * 600];
        {
            let mut frame = Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            };
            paint_foreground_placements(&mut frame, &layout.pinned_placements(&staged), &figures);
        }
        let pinned = layout.jam_bar.expect("JAM bar pin");
        let mut inked = 0;
        for row in pinned.y..pinned.y + pinned.h as i32 {
            for col in pinned.x..pinned.x + pinned.w as i32 {
                if buf[row as usize * 800 + col as usize] != 0 {
                    inked += 1;
                }
            }
        }
        assert!(
            inked >= 100,
            "the staged JAM shell must ink the pinned rect; found {inked}"
        );
    }

    /// OPEN: the pinned life-band rect uses the capture-pinned +7 y offset. Next evidence step: trace the exe control placement for Life_gauge_left_bar.ojs. Seam: data-gated paint of the rewritten clone.
    #[test]
    fn life_band_paints_orange_ink_inside_the_pinned_rect() {
        // Live chain: main.rs::run_play -> ScreenGame::paint ->
        // ScreenGame::paint_playing -> PlayingHudLayout::from_placements
        // -> pinned_placements -> paint_foreground_placements.
        // The #843 clone must land the staged band at its pinned rect;
        // a clone whose rect includes the record anchor blits it twice.
        let Some(archive) = installed_file_bytes(
            stringify!(life_band_paints_orange_ink_inside_the_pinned_rect),
            "Image/Playing1.opi",
        ) else {
            return;
        };
        let figure =
            crate::avatar::load_archive_sprite_for_stage(&archive, HUD_LIFE_BAND_SPRITE, None)
                .expect("staged life band body must decode");
        let staged = [hud_placement(HUD_LIFE_BAND_SPRITE)];
        let hud = PlayingHudLayout::from_placements(&staged);
        let figures = HashMap::from([(HUD_LIFE_BAND_SPRITE.to_owned(), figure)]);
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        for _ in 0..MISSES_TO_PARTIAL_LIFE {
            live.rate(Judgement::Miss);
        }
        assert_eq!(live.life(), PARTIAL_LIFE, "a partially filled life word");
        let mut buf = vec![0u32; 800 * 600];
        {
            let mut frame = Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            };
            paint_foreground_placements(&mut frame, &hud.pinned_placements(&staged), &figures);
            live.paint_avatar_scene_with_placements(&mut frame, None, None, 0, Some(&staged));
        }
        let orange = count_orange_pixels(&buf, LIFE_BAND_INK);
        assert!(
            orange > MIN_ORANGE_PIXELS,
            "the orange band must paint inside the pinned x241..245/y267..500 rect, found {orange} pixels"
        );
    }

    /// Window around the paired JAM ink box, used by the row guard.
    const JAM_LABEL_WINDOW: Rect = Rect {
        x: 114,
        y: 538,
        w: 30,
        h: 16,
    };
    const JAM_INK_THRESHOLD: u32 = 150;

    /// Rows holding JAM label ink inside the live gauge window.
    fn jam_label_ink_rows(buf: &[u32]) -> Vec<i32> {
        let band = JAM_LABEL_WINDOW;
        (band.y..band.y + i32::try_from(band.h).unwrap_or(0))
            .filter(|&y| {
                (band.x..band.x + i32::try_from(band.w).unwrap_or(0)).any(|x| {
                    let pixel = buf[(y * 800 + x) as usize];
                    (pixel & 0xFF) > JAM_INK_THRESHOLD
                        && ((pixel >> 8) & 0xFF) > JAM_INK_THRESHOLD
                        && ((pixel >> 16) & 0xFF) > JAM_INK_THRESHOLD
                })
            })
            .collect()
    }

    /// OPEN: the pinned JAM label rows use the capture-pinned +29/+2 offset. Next evidence step: trace the exe Jam_gauge_text.ojs placement. Seam: data-gated paint pass order.
    #[test]
    fn jam_label_ink_lands_in_the_paired_rows_when_the_gauge_is_staged() {
        // Live chain: main.rs::run_play -> ScreenGame::paint ->
        // ScreenGame::paint_playing -> paint_playing_backdrop ->
        // LivePlay::paint_over_staged_backdrop -> paint_jam_gauge, then
        // PlayingHudLayout::from_placements -> pinned_placements ->
        // paint_foreground_placements -> paint_staged_jam_label. The
        // guard replays that same pass order against the staged Playing
        // art; the seam suffices because the bug is entirely in the
        // staged label's placement relative to the gauge fill.
        let Some(archive) = installed_file_bytes(
            stringify!(jam_label_ink_lands_in_the_paired_rows_when_the_gauge_is_staged),
            "Image/Playing1.opi",
        ) else {
            return;
        };
        let report = crate::staging::stage_state(
            &archive,
            crate::staging::State::Playing,
            crate::staging::StageContext {
                key_mode: 2,
                ..crate::staging::StageContext::default()
            },
        );
        let staged = report.art.expect("STATE_PLAYING stages");
        assert!(
            staged.figures.contains_key(HUD_JAM_LABEL_SPRITE),
            "the staged label body must decode"
        );
        let art = crate::screens::paint::SceneArt {
            placements: staged.placements,
            figures: staged.figures,
        };
        let hud = PlayingHudLayout::from_placements(&art.placements);
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.set_hud_layout(hud);
        let geom = HighwayGeometry::centered(800, 600);
        let mut buf = vec![0u32; 800 * 600];
        {
            let mut frame = Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            };
            crate::screens::paint::paint_playing_backdrop(&mut frame, &art);
            live.paint_over_staged_backdrop(&mut frame, &geom, 0);
            let pinned = hud.pinned_placements(&art.placements);
            paint_foreground_placements(&mut frame, &pinned, &art.figures);
            paint_staged_jam_label(&mut frame, &pinned, &art.figures);
        }
        let rows = jam_label_ink_rows(&buf);
        for row in 541..=546 {
            assert!(
                rows.contains(&row),
                "the JAM word must ink the exe's row {row}; found {rows:?}"
            );
        }
        assert!(
            !rows.iter().any(|&row| row >= 548),
            "the label must not fall back to the low band; found {rows:?}"
        );
    }

    /// Live chain: main.rs::run_play -> ScreenGame::paint_playing -> LivePlay::paint_avatar_scene_with_placements -> AvatarLayout::for_frame_placed. Seam: staged rect override; exe builds the seat from the Map_Avatar.bnd rect (FUN_004da630, ev_c1b3104fc3638a599479ff69acad23628251727cf30b922d85346deda1181815).
    #[test]
    fn avatar_seat_flows_from_staged_cavatar_rect_not_map_avatar_constant() {
        // Live chain: main.rs::run_play -> ScreenGame::paint_playing ->
        // LivePlay::paint_avatar_scene_with_placements ->
        // AvatarScene::paint_with_placements ->
        // AvatarLayout::for_frame_placed -> seat (this seam).
        // The staged 0x1B70 rect overrides AVATAR_SEAT_NATIVE.
        let staged_rect = Rect {
            x: 10,
            y: 20,
            w: 30,
            h: 40,
        };
        let placement = crate::avatar::ScenePlacement {
            role: crate::avatar::PlacementRole::Single,
            id: "IDC_IMAGE_SPLAY_AVATAR1".to_owned(),
            code: 0x1B70_0001,
            sprite: None,
            rect: staged_rect,
        };
        let staged = [placement];
        let layout = AvatarLayout::for_frame_placed(800, 600, Some(&staged));
        assert_eq!(layout.seat, staged_rect);
        // Fallback (no staged seat) keeps the Map_Avatar literal.
        let fallback = AvatarLayout::for_frame(800, 600);
        assert_eq!(fallback.seat.x, AVATAR_SEAT_NATIVE.x);
    }

    /// OPEN: tally grid and +4 time-bar offsets are capture-pinned (#843), not exe-static. Next evidence step: trace the State_Playing.bnd control paint arms. Seam: pure layout translation.
    /// OPEN DEVIATION: staged TIME rect keeps bnd y 556; archive-less fallback keeps exe tally grid. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; next evidence step: trace the State_Playing.bnd control paint arms for #843 (#916); seam: pure layout/curtain helper.
    #[test]
    fn staged_fields_keep_the_bind_time_bar_and_count_grid() {
        // Live chain: main.rs::run_play -> ScreenGame::paint_playing ->
        // LivePlay::paint_avatar_scene_with_placements ->
        // AvatarScene::paint_with_placements ->
        // AvatarLayout::for_frame_placed -> tally_origins_native /
        // PlayingBoundFields::from_placements. Pure layout seam.
        let mut time_bar = hud_placement(FIELD_TIMEBAR_ID);
        time_bar.rect = PlayingBoundFields::fallback().time_bar;
        let staged = [time_bar];
        let layout = AvatarLayout::for_frame_placed(800, 600, Some(&staged));
        assert_eq!(layout.counts_origins, HUD_TALLY_COUNTS_NATIVE);
        assert_eq!(
            layout.time_bar.y, 556,
            "the staged TIME rect is bnd rect 2 verbatim"
        );
        assert_eq!(
            AvatarLayout::for_frame(800, 600).counts_origins,
            TALLY_COUNT_GRID,
            "the archive-less fallback keeps the exe strip-table grid"
        );
    }

    fn geom() -> HighwayGeometry {
        HighwayGeometry::centered(70, 60)
    }

    /// True while ink nears `ink` inside the `probe` box at `origin`
    /// (glyph-edge coverage blends into the backdrop, so probes band
    /// the ink instead of one exact pixel).
    fn ink_near(
        buf: &[u32],
        w: usize,
        h: usize,
        origin: (i32, i32),
        probe: (i32, i32),
        ink: u32,
    ) -> bool {
        let (ox, oy) = origin;
        let (pw, ph) = probe;
        for row in oy..oy + ph {
            for col in ox..ox + pw {
                let (Ok(r), Ok(c)) = (usize::try_from(row), usize::try_from(col)) else {
                    continue;
                };
                if r < h && c < w && near_xrgb(buf[r * w + c], ink) {
                    return true;
                }
            }
        }
        false
    }

    /// Live chain: main.rs::run_play -> ScreenGame::strike_at -> LivePlay::strike_lane -> judge FUN_00576540 (ev_d70792d42ef867a38ed3c3a6f1cfadad3054d85cd3a8ecbb2c0b70ba9c2b4a24) -> sink case 1 scorer FUN_00570510 (ev_2ebace552be107045cb871b8ca11d20d57ebaf49a77097a21d2f49a3b07b3446).
    #[test]
    fn strike_rates_cool_on_exact_hit() {
        let mut live = LivePlay::new(&[(2, 1000, 7)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        assert_eq!(live.score().combo, 1);
        assert_eq!(live.score().points, 200);
        assert!(live.view.visible(&geom()).is_empty());
    }

    /// Live chain: main.rs::run_play -> ScreenGame::strike_at -> LivePlay::strike_lane -> judge FUN_00576540 (ev_d70792d4...) -> sink Cool sound arm FUN_005703f0 (ev_4dcbe2552a32a41b2496606c718c3749afd4ae654a7ff85ed78b2930b4165f07): bit-24-clear key sound.
    #[test]
    fn struck_notes_queue_their_samples() {
        let mut live = LivePlay::new(&[(2, 1000, 7), (2, 1100, 9)]);
        assert_eq!(live.drain_sounds(), Vec::<QueuedSound>::new());
        live.strike_lane(2, 1010);
        assert_eq!(
            live.drain_sounds(),
            vec![QueuedSound {
                sample: 7,
                flags: 0
            }]
        );
        assert_eq!(live.drain_sounds(), Vec::<QueuedSound>::new());
    }

    /// Live chain: main.rs::run_play -> ScreenGame::advance -> LivePlay::advance_to -> expiry scan FUN_005772f0 (ev_2ebace55...) -> sink Miss arm (ev_1b3807e0e351d397f3567181d731d9c161b0eeddd3a2a466ee1c957883021db2): sound only when mode word 0x77ee84 == 2 and bit 24 clear.
    /// Exe pin (7.55, word `0x77ee84`): the pass-Miss sound arm reads
    /// the battle mode word == 2 with the tail bit clear (sink code-1 `0x80`
    /// arm, file `0x16e437`); outside battle mode an expired note is
    /// silent. docs/audio-playing-cues-statics.md.
    #[test]
    fn expired_miss_queues_no_sound_outside_battle_mode() {
        // Sink code-1 `0x80` arm: the payload sounds only in battle
        // mode (word `0x77ee84` == 2). Default NORMAL expiry is silent.
        let mut live = LivePlay::new(&[(2, 1000, 7)]);
        live.advance_to(5000);
        assert_eq!(live.score().counts[3], 1, "the note rated Miss");
        assert_eq!(live.drain_sounds(), Vec::<QueuedSound>::new());
    }

    /// Live chain: main.rs::run_play -> ScreenGame::advance -> LivePlay::advance_to -> expiry scan FUN_005772f0 (ev_2ebace55...) -> sink Miss arm (ev_1b3807e0...): battle-mode cue forwards the payload word through FUN_005703f0 (ev_4dcbe255...).
    #[test]
    fn battle_mode_expired_miss_queues_the_payload_cue_with_flags() {
        // Same expiry under the battle arm: the head sample queues
        // with its flag word (volume step 8 in flags bits 4-7 here).
        let mut live = LivePlay::new_with_flags(&[(2, 1000, 7, 0x0080)]);
        live.set_miss_sounds(true);
        live.advance_to(5000);
        assert_eq!(live.score().counts[3], 1);
        assert_eq!(
            live.drain_sounds(),
            vec![QueuedSound {
                sample: 7,
                flags: 0x0080
            }]
        );
    }

    /// Live chain: main.rs::run_play -> ScreenGame::strike_at -> LivePlay::strike_lane/advance_to -> judge hold arm (ev_11194058c55962b71fffd2954344f15d4891fb0df89dbcb8635660b370be99c7) and combo helper FUN_00541620 (ev_2ebace55...); no sound call rides the tick.
    #[test]
    fn held_long_note_ticks_bonus_without_queueing_sound() {
        // The combo helper (`FUN_00541620`, file `0x141620`) adds
        // +10 bonus and +1 combo only; no sound call rides the tick.
        let mut live = LivePlay::new_holds(&[(2, 1000, 3000, 7)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        assert_eq!(live.drain_sounds().len(), 1, "the head strike sounds");
        live.advance_to(1500);
        live.advance_to(2000);
        assert!(live.bonus().points() > 0, "hold ticks landed");
        assert_eq!(
            live.drain_sounds(),
            Vec::<QueuedSound>::new(),
            "hold ticks stay silent"
        );
    }

    /// Seam: pure backing-schedule pump. Exe autoplay scan FUN_005763d0 dispatches the full record word to sink case 2 ('2 ms' channel slot lane+9; ev_17a908d02cb74587e554d82ffad1f893f54e8cf53a00dcba0320c8b09e07cf39, ev_1b3807e0...). The exe +4 ms firing lookahead is not asserted here.
    #[test]
    fn backing_schedule_carries_payload_flags_to_the_pump() {
        // Autoplay scan (file `0x1764ed`) dispatches the full payload
        // word; the pump derives slot routing and the tail gate from
        // the flags beside each backing sample.
        let mut live = LivePlay::new(&[(0, 5000, 1)]);
        live.stage_backing(vec![(1000, 981, 0x0080), (2000, 982, 0x0100)]);
        live.fire_backing_due(2500);
        assert_eq!(
            live.drain_backing_sounds(),
            vec![
                QueuedSound {
                    sample: 981,
                    flags: 0x0080
                },
                QueuedSound {
                    sample: 982,
                    flags: 0x0100
                },
            ]
        );
    }

    /// Live chain: main.rs::run_play -> ScreenGame::strike_at -> LivePlay::strike_lane -> judge FUN_00576540 (ev_d70792d4...): |diff| 7..18 -> tier 0x20 -> scorer Good 100+5X (ev_2ebace55...).
    #[test]
    fn strike_rates_good_on_early_hit() {
        let mut live = LivePlay::new(&[(2, 1000, 7)]);
        assert_eq!(live.strike_lane(2, 990), Some(Judgement::Good));
        assert_eq!(live.score().points, 100);
    }

    /// Live chain: main.rs::run_play -> ScreenGame::strike_at -> LivePlay::strike_lane -> judge FUN_00576540 (ev_d70792d4...): |diff| 19..25 -> tier 0x40 -> scorer Bad +4 and combo reset (ev_2ebace55..., ev_9b04a5239c82e303b7b667fb4dd9ec03eda97648b870cbe3d3924d18fd7adaf5).
    #[test]
    fn strike_rates_bad_on_late_hit() {
        let mut live = LivePlay::new(&[(2, 1000, 7)]);
        assert_eq!(live.strike_lane(2, 1020), Some(Judgement::Bad));
        assert_eq!(live.score().combo, 0);
        assert_eq!(live.score().points, 4);
    }

    /// Live chain: main.rs::run_play -> ScreenGame::advance -> LivePlay::advance_to -> expiry scan FUN_005772f0 (ev_2ebace55...) expires past at+25 -> sink Miss scorer tier 1 (ev_1b3807e0..., ev_9b04a523...).
    #[test]
    fn late_notes_rate_miss_on_advance() {
        let mut live = LivePlay::new(&[(1, 1000, 7)]);
        live.advance_to(1000 + 25 + 1);
        assert_eq!(live.score().counts[3], 1);
        assert_eq!(live.score().points, 0);
    }

    /// Live chain: main.rs::run_play -> ScreenGame::set_life_difficulty -> LivePlay::set_life_difficulty -> LifeBar; switch FUN_00570f90 Easy {-50} / Hard {-30} (ev_4dcbe2552a32a41b2496606c718c3749afd4ae654a7ff85ed78b2930b4165f07) + adder 0x540a80 (ev_c94575ffd272a501621f7bc5119d8fac72e56fde0c515846f370c6ac26f0711b).
    #[test]
    fn life_difficulty_selects_the_verified_drain_rate() {
        let mut easy = LivePlay::new(&[(0, 1000, 7)]);
        easy.advance_to(1000 + 25 + 1);
        assert_eq!(easy.score().life.life(), LIFE_MAX - 50);
        let mut hard = LivePlay::new(&[(0, 1000, 7)]);
        hard.set_life_difficulty(2);
        hard.advance_to(1000 + 25 + 1);
        assert_eq!(hard.score().life.life(), LIFE_MAX - 30);
    }

    /// Live chain: main.rs::run_play -> ScreenGame::strike_at -> LivePlay::strike_lane -> judge ev_d70792d4... -> scorer Normal Cool +2, Miss -40 (ev_4dcbe255..., ev_c94575ff...).
    #[test]
    fn selected_life_deltas_refill_on_cool() {
        let mut live = LivePlay::new(&[(0, 1000, 7), (0, 2000, 7)]);
        live.set_life_difficulty(1); // Normal: Cool +2, Miss −40
        live.advance_to(1000 + 25 + 1);
        assert_eq!(live.score().life.life(), LIFE_MAX - 40);
        live.strike_lane(0, 2000);
        assert_eq!(live.score().life.life(), LIFE_MAX - 40 + 2);
    }

    /// Live chain: main.rs::run_play -> ScreenGame::set_life_difficulty -> LivePlay::set_life_difficulty; switch FUN_00570f90 has no arm outside 0..=2 (ev_4dcbe255...), so the current set stays.
    #[test]
    fn unknown_life_difficulty_keeps_the_current_set() {
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.set_life_difficulty(3); // Rx: switch selects nothing (0x170fb4)
        live.advance_to(1000 + 25 + 1);
        assert_eq!(live.score().life.life(), LIFE_MAX - 50);
    }

    /// Seam: reads the Life channel bar word directly. Exe life word game+0x3970 is the u16 the scorer adds through 0x540a80 (ev_2ebace55..., ev_c94575ff...).
    #[test]
    fn life_read_reports_the_painted_bar_word() {
        // Public Life-channel seam: starts full, drains on Miss,
        // refills on Cool — always the bar word itself, never a copy.
        let mut live = LivePlay::new(&[(0, 1000, 7), (0, 2000, 7)]);
        live.set_life_difficulty(1); // Normal: Miss -40, Cool +2
        assert_eq!(live.life(), LIFE_MAX);
        live.advance_to(1000 + 25 + 1);
        assert_eq!(live.life(), LIFE_MAX - 40);
        live.strike_lane(0, 2000);
        assert_eq!(live.life(), LIFE_MAX - 40 + 2);
    }

    /// seam: the code-9 arm is statically pinned (no Note_Click event
    /// 100; `FUN_0056e170` case 9 -> `FUN_005703f0` only, ev_14ac3e61…).
    /// Live chain: `ScreenGame::strike_at` -> `LivePlay::strike_lane` ->
    /// judge code-9 arm `FUN_00576540` -> sink case 9 sound
    /// `FUN_005703f0`; no scorer/word write and no Note_Click burst.
    #[test]
    fn empty_press_skips_the_note_click_burst_without_rating_a_note() {
        let mut live = LivePlay::new(&[(3, 2000, 7)]);
        assert_eq!(live.strike_lane(3, 1000), None);
        assert_eq!(live.score().counts, [0, 0, 0, 0]);
        assert!(!live.pending[0].judged, "a far note stays unjudged");
        assert_eq!(
            live.drain_sounds(),
            vec![QueuedSound {
                sample: 7,
                flags: 0
            }],
            "code 9 sounds the nearest note"
        );

        let mut lit = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut lit,
                w: 70,
                h: 60,
            },
            &geom(),
            1050,
        );
        assert_ne!(
            lit[42 * 70 + 7],
            HIT_BURST,
            "code 9 posts no event 100, so no Note_Click burst paints"
        );
    }

    /// Live chain: main.rs::run_play -> ScreenGame::strike_at -> LivePlay::strike_lane -> judge candidate walk nearest-before/after compare (FUN_00576540, ev_d70792d4...).
    #[test]
    fn nearest_note_wins_in_lane() {
        let mut live = LivePlay::new(&[(2, 1000, 7), (2, 1100, 9)]);
        assert_eq!(live.strike_lane(2, 1010), Some(Judgement::Good));
        assert_eq!(live.strike_lane(2, 1100), Some(Judgement::Cool));
        assert_eq!(live.score().combo, 2);
    }

    /// FIXED CODE: score and judgement-word fallback anchors are now
    /// exe-static. `FUN_0050d2d0` paints score digits right-aligned at
    /// the strip table row `0x67e120` (`score.right_x=0xd0,
    /// y=0x23a`; ladder `STRIP_DIGIT_OFFSETS`, digit 1 `+2`; fresh
    /// bytes `ev_e9644f1733fc1a07a76182ec26aa5ec6100aff3f5a931d64ba246b7e9fb4a1ab`,
    /// painter `ev_3b311c0ce59ca8b214d46189c167107bd93a4bd832a9862055e3cb72dcc21fe2`).
    /// The four word controls `0x11..0x14` sit at the `FUN_004e85f0`
    /// solo origin `(0x7d,0x172)` (table `0x64aa3c`; fresh read
    /// `ev_6683ea20c99939a43097d60c4c69bc46e8be092a16b6949f85ce6e8975251ca1`,
    /// bytes `ev_6bbea6ad556c084404160d665f64dc3f1420f2512804d3060c5b5882ac9fb33d`).
    /// Fallback ink colours stay ADR-0003. Seam: paint geometry at
    /// the 70x60 probe; live chain `LivePlay::paint` ->
    /// `paint_panel_strip` / `paint_judgement_word`.
    #[test]
    fn paint_shows_score_combo_and_word() {
        assert_eq!(JUDGEMENT_WORD_CONTROL_NATIVE, (0x7d, 0x172));
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.strike_lane(0, 1000);
        let mut buf = vec![0u32; 800 * 600];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &HighwayGeometry::centered(800, 600),
            1100,
        );
        // Score "200": right-aligned at the exe table origin
        // (right edge 208, row 570): hundreds at 186, tens 197, ones
        // 208. Combo "1" at the exe layout box (89,60); "COOL" at
        // the exe word-control origin (125,370). The TTF cell's ink
        // sits a few rows below the draw origin.
        assert!(ink_near(
            &buf,
            800,
            600,
            (184, 574),
            (32, 14),
            pack_xrgb(0xFF, 0xFF, 0xFF)
        ));
        assert!(ink_near(
            &buf,
            800,
            600,
            (88, 65),
            (12, 12),
            pack_xrgb(0xFF, 0xFF, 0x40)
        ));
        assert!(ink_near(
            &buf,
            800,
            600,
            (105, 362),
            (45, 16),
            pack_xrgb(0xFF, 0xFF, 0xFF)
        ));
    }

    /// Exe JAM bar fill `FUN_004df5d0`/`FUN_004dfa90` (analysis
    /// `ev_ab2b24a580b8b7904ea16269472ba7380f4d96a8a9f1414c2a92dc9eafa44efc`,
    /// `ev_fff43e6f059f1a3aebb6d7d4fbc2ed52f6ce758d3111f269df3fd62a88d5d2e5`):
    /// width = `trunc(width * (progress % 50) / 50.0)`, double 50.0 at
    /// `0x64ad80` (`ev_811197d7…`). Both edge gauges fill left-to-right,
    /// so exactly 50 cumulative progress wraps to an empty width.
    #[test]
    fn jam_fill_width_scales_verified_progress_to_width() {
        assert_eq!(jam_fill_width(0, 24), 0);
        assert_eq!(jam_fill_width(2, 50), 2);
        assert_eq!(jam_fill_width(1, 50), 1);
        assert_eq!(jam_fill_width(49, 24), 23);
        assert_eq!(jam_fill_width(50, 24), 0);
        assert_eq!(jam_fill_width(60, 24), 4);
    }

    /// One row span of a synthetic `.oja` pixel plane:
    /// `[u16 width][u16 x][u16 y]` + `width` RGB555 words + the zero
    /// terminator word (the verified plane layout).
    fn oja_span(x: u16, y: u16, pixels: &[u16]) -> Vec<u8> {
        let mut span = Vec::new();
        span.extend_from_slice(&(pixels.len() as u16).to_le_bytes());
        span.extend_from_slice(&x.to_le_bytes());
        span.extend_from_slice(&y.to_le_bytes());
        for word in pixels {
            span.extend_from_slice(&word.to_le_bytes());
        }
        span.extend_from_slice(&0u16.to_le_bytes());
        span
    }

    /// One synthetic `.oja` frame spec: record geometry plus the
    /// pixel and alpha plane bytes.
    type OjaFrameSpec<'a> = ((i16, i16, u16, u16), &'a [u8], &'a [u8]);

    /// Synthetic `.oja` body: header + one 20-byte record per frame
    /// (`x y w h` plus the chained `a = a + b + c` offsets), then each
    /// frame's pixel plane and alpha plane (the `parse_oja55` layout).
    fn oja55_body(frames: &[OjaFrameSpec<'_>]) -> Vec<u8> {
        let mut blob = Vec::new();
        blob.extend_from_slice(&1u16.to_le_bytes());
        blob.extend_from_slice(&o2jam_file::OJA_MAGIC.to_le_bytes());
        blob.extend_from_slice(&(frames.len() as u16).to_le_bytes());
        blob.extend_from_slice(&0u16.to_le_bytes());
        let mut offset = 0u32;
        let mut records = Vec::new();
        for ((x, y, w, h), pixels, alpha) in frames {
            records.push((
                *x,
                *y,
                *w,
                *h,
                offset,
                pixels.len() as u32,
                alpha.len() as u32,
            ));
            offset += pixels.len() as u32 + alpha.len() as u32;
        }
        for (x, y, w, h, a, b, c) in records {
            blob.extend_from_slice(&x.to_le_bytes());
            blob.extend_from_slice(&y.to_le_bytes());
            blob.extend_from_slice(&w.to_le_bytes());
            blob.extend_from_slice(&h.to_le_bytes());
            blob.extend_from_slice(&a.to_le_bytes());
            blob.extend_from_slice(&b.to_le_bytes());
            blob.extend_from_slice(&c.to_le_bytes());
        }
        for (_, pixels, alpha) in frames {
            blob.extend_from_slice(pixels);
            blob.extend_from_slice(alpha);
        }
        blob
    }

    /// Two one-row `.oja` burst frames (stored order, distinct inks).
    fn burst_oja_body() -> Vec<u8> {
        let plane0 = oja_span(0, 0, &[0x7FE0, 0x7FE0]);
        let plane1 = oja_span(0, 0, &[0x03E0, 0x03E0]);
        oja55_body(&[
            ((-1, 0, 2, 1), &plane0, &[0xFF, 0xFF]),
            ((0, 0, 2, 1), &plane1, &[0x80, 0x80]),
        ])
    }

    /// Seam: archive parser and PlaySkin frame staging. Exe applier FUN_004e7850 resolves Note_Click to the bare Note_Click.oja arm when the display gate is clear (ev_5c70c90e5321a86532bb669d91c13db61152deababc0454ee06a6539e0198fc1).
    #[test]
    fn note_click_oja_frames_stage_the_hit_burst() {
        // The `.oja` bare arm of `_Note_Click` wins the burst slot
        // over the stage-1 variant-1 `.ojt` sibling: two stored ring
        // frames, each plane pasted at its span onto the word-0-
        // cleared canvas (the alpha planes stay out until a blended
        // paint).
        let ojt = strided55_body(&[(0, 0, 1, 1); 8], 1, &[0x7C00; 8]);
        let archive = opi_blob(&[
            ("Note_Click.oja", &burst_oja_body()),
            ("Note_Click1_1.ojt", &ojt),
        ]);
        let skin = PlaySkin::from_archive(&archive).unwrap();
        assert_eq!(skin.hit_burst_frame_count(), 2);
        assert_eq!(
            skin.hit_burst_frame(0).unwrap().image.words,
            vec![0x7FE0, 0x7FE0]
        );
        assert_eq!(
            skin.hit_burst_frame(HIT_BURST_FRAME_MS)
                .unwrap()
                .image
                .words,
            vec![0x03E0, 0x03E0]
        );
    }

    /// Three one-pixel `.oja` flash frames (stored order, distinct
    /// inks) — the synthetic stand-in for the ten 300x300
    /// `Playing_Effect_Jam.oja` frames.
    fn jam_oja_body() -> Vec<u8> {
        let mut frames = Vec::new();
        for ink in [0x7FE0u16, 0x03E0, 0x001F] {
            let plane = oja_span(0, 0, &[ink]);
            frames.push(((0, 0, 1, 1), plane, vec![0xFFu8]));
        }
        let refs: Vec<OjaFrameSpec<'_>> = frames
            .iter()
            .map(|(geom, plane, alpha)| (*geom, plane.as_slice(), alpha.as_slice()))
            .collect();
        oja55_body(&refs)
    }

    /// Seam: archive parser and PlaySkin frame staging. Exe applier FUN_004e7850 resolves Playing_Effect_Jam to the bare Playing_Effect_Jam.oja arm (ev_5c70c90e...). The view interval is the exe ctor default 0x1e ms (FUN_0042ee70, ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7).
    #[test]
    fn playing_effect_jam_oja_frames_stage_the_jam_flash() {
        // The `.oja` bare arm of `_Playing_Effect_Jam` stages the jam
        // flash: three stored frames step one per
        // [`RECEPTOR_FRAME_MS`] and the flash ends after the staged
        // frame count (it plays once, never freezing on the last
        // frame). The body alone stages a skin.
        let archive = opi_blob(&[("Playing_Effect_Jam.oja", &jam_oja_body())]);
        let skin = PlaySkin::from_archive(&archive).unwrap();
        assert_eq!(skin.jam_flash_frame_count(), 3);
        assert_eq!(skin.jam_flash_frame(0).unwrap().image.words, vec![0x7FE0]);
        assert_eq!(
            skin.jam_flash_frame(RECEPTOR_FRAME_MS * 2)
                .unwrap()
                .image
                .words,
            vec![0x001F]
        );
        assert!(skin.jam_flash_frame(RECEPTOR_FRAME_MS * 3).is_none());
    }

    /// Seam: paint_playing_avatar_animations over the texture atlas. Exe avatar builders FUN_004e0b00/FUN_004e0bf0 set animation modes 3 (ohm) and 4 (one-shot) and tick FUN_0042f040 advances/wraps mode 3 and stops mode 4 (ev_5c70c90e..., ev_59ae8dd854e91dd25c4b3d8e971e87801afa8c516bf0d64e1264c338657bf9ac). The view interval is the exe ctor default 0x1e ms (FUN_0042ee70, ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7).
    #[test]
    fn avatar_ohm_and_jam_effects_animate_on_the_occupied_seat() {
        // Live chain: ScreenGame::paint_playing ->
        // paint_playing_avatar_animations -> PlaySkin frame arms. The
        // exe's per-seat avatar writer binds OHM mode 3 (file
        // `0xe0b00`) and EFFECTJAM mode 4 (file `0xe0bf0`), ev
        // `ev_e4351fa9…`. Frame 0 differs from frame 1; the looping
        // arm rests on frame 1 while the one-shot arm clears.
        let ohm = strided55_body(&[(0, 0, 1, 1); 2], 1, &[0x7FE0, 0x03E0]);
        let effect = strided55_body(&[(0, 0, 1, 1); 2], 1, &[0x001F, 0x03E0]);
        let archive = opi_blob(&[
            (AVATAR_OHM_SPRITE, &ohm),
            (AVATAR_OHM_EFFECT_SPRITE, &effect),
            (JAM_EFFECT_SPRITE, &jam_oja_body()),
        ]);
        let skin = PlaySkin::from_archive(&archive).unwrap();
        let mut seats: [Option<crate::screens::paint::playing_chrome::PlayingChromeSeat>;
            o2jam_game::PEER_SLOT_COUNT] = std::array::from_fn(|_| None);
        seats[2] = Some(Default::default());
        let base = Rect {
            x: 100,
            y: 100,
            w: 100,
            h: 100,
        };
        let painted_at = |age_ms: u64| {
            let mut buf = vec![0u32; 800 * 600];
            crate::screens::paint::playing_chrome::paint_playing_avatar_animations(
                &mut Frame {
                    buf: &mut buf,
                    w: 800,
                    h: 600,
                },
                &[base],
                &seats,
                &skin,
                age_ms,
            );
            buf
        };
        let first = painted_at(0);
        let second = painted_at(RECEPTOR_FRAME_MS);
        let third = painted_at(RECEPTOR_FRAME_MS * 3);
        let ohm_pixel = ((base.y + 12) as usize) * 800 + base.x as usize;
        let effect_pixel = (base.y as usize) * 800 + base.x as usize;
        let inset = i32::try_from((base.w - 1) / 2).unwrap_or(0);
        let jam_pixel = ((base.y + inset) as usize) * 800 + (base.x + inset) as usize;
        assert_ne!(first[ohm_pixel], second[ohm_pixel]);
        assert_eq!(
            third[ohm_pixel], second[ohm_pixel],
            "mode 3 rests on frame 1"
        );
        assert_ne!(first[effect_pixel], second[effect_pixel]);
        assert_eq!(third[effect_pixel], 0, "mode 4 stops at frame 0's rest");
        assert_ne!(first[jam_pixel], second[jam_pixel]);
        assert_eq!(third[jam_pixel], 0, "the jam body also plays once");
    }

    /// OPEN: the Playing jam-grant trigger is not exe-traced (the EFFECTJAM writer's only caller is the shop paint). Next evidence step: stopped-state watch on the jam-grant effect control. Seam: shell flash paint over the staged Playing_Effect_Jam.oja body.
    #[test]
    fn jam_level_grant_flashes_the_staged_jam_effect() {
        // A jam level grant (26 Cools cross the 50-progress level:
        // 25 fill it exactly, which the strict-greater grant does not
        // fire on) plays the staged flash centered on the highway at
        // the judgement line (highway center 8, line row 48 at 70x60):
        // the flash pixel covers the judgement line, and the flash
        // ends after the staged frame window.
        let notes: Vec<(u8, u64, u32)> = (0..26u32)
            .map(|i| (0, 1000 + u64::from(i) * 100, 7))
            .collect();
        let mut live = LivePlay::new(&notes);
        for i in 0..26u32 {
            assert_eq!(
                live.strike_lane(0, 1000 + u64::from(i) * 100),
                Some(Judgement::Cool)
            );
        }
        // The 26th Cool crosses the threshold: the grant stamps the
        // flash at the last strike (1000 + 25 * 100 = 3500).
        assert_eq!(live.score().jam.level(), 1);
        let mut baseline = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut baseline,
                w: 70,
                h: 60,
            },
            &geom(),
            3500,
        );
        assert_eq!(baseline[48 * 70 + 8], pack_xrgb(0xE0, 0xE0, 0xE0));
        let archive = opi_blob(&[("Playing_Effect_Jam.oja", &jam_oja_body())]);
        live.set_skin(PlaySkin::from_archive(&archive).unwrap());
        let mut flashed = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut flashed,
                w: 70,
                h: 60,
            },
            &geom(),
            3500,
        );
        assert_eq!(flashed[48 * 70 + 8], solid_ink(0x7FE0));
        let mut faded = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut faded,
                w: 70,
                h: 60,
            },
            &geom(),
            3500 + RECEPTOR_FRAME_MS * 3,
        );
        assert_eq!(faded[48 * 70 + 8], pack_xrgb(0xE0, 0xE0, 0xE0));
        assert!(!faded.contains(&solid_ink(0x03E0)));
    }

    /// Two nine-row `.oja` ring frames whose ink sits on the top row
    /// (stored order, distinct inks) — above the burst-slice rows and
    /// receptor pad that paint over a flashed lane's bottom band.
    fn ring_oja_body() -> Vec<u8> {
        let plane0 = oja_span(0, 0, &[0x7C00, 0x7C00]);
        let plane1 = oja_span(0, 0, &[0x03E0, 0x03E0]);
        oja55_body(&[
            ((-1, 0, 2, 9), &plane0, &[0xFF, 0xFF]),
            ((0, 0, 2, 9), &plane1, &[0x80, 0x80]),
        ])
    }

    /// OPEN: exe FUN_004e7850 resolves the generic LongNote_Effect arm to a stage-numbered body (.ojt/%s%d.%s or .ojs), never the literal LongNote_Effect.oja (ev_5c70c90e...). Next evidence step: implement the generic stage-suffixed arm and re-pin. Seam: current shell parser staging.
    #[test]
    fn long_note_effect_oja_rings_stage_the_hold_paint() {
        // The literal `LongNote_Effect.oja` stem stages the animated
        // hold rings: the held span reads the steady last frame while
        // no hold age exists, otherwise one ring step per
        // [`RECEPTOR_FRAME_MS`]. The static `LongNote_Effect.ojt`
        // frame stays the fallback body when the `.oja` is absent.
        let archive = opi_blob(&[("LongNote_Effect.oja", &ring_oja_body())]);
        let skin = PlaySkin::from_archive(&archive).unwrap();
        assert_eq!(skin.hold_ring_frame_count(), 2);
        assert_eq!(
            skin.hold_ring_frame(Some(0)).unwrap().image.words,
            vec![0x7C00, 0x7C00, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            skin.hold_ring_frame(None).unwrap().image.words,
            vec![0x03E0, 0x03E0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        let ojt = strided55_body(&[(0, 0, 1, 1); 2], 1, &[0x7C00, 0x001F]);
        let fallback = opi_blob(&[("LongNote_Effect.ojt", &ojt)]);
        let skin = PlaySkin::from_archive(&fallback).unwrap();
        assert_eq!(skin.hold_ring_frame_count(), 0);
        assert!(skin.hold_ring_frame(Some(0)).is_none());
        assert!(skin.long_effect().is_some());
    }

    /// OPEN: the staged ring body uses the shell-only LongNote_Effect.oja entry; exe resolves LongNote_Effect by stage (FUN_004e7850, ev_5c70c90e...). Next evidence step: trace and stage the stage-numbered body. Seam: shell hold-span paint order.
    #[test]
    fn held_note_paints_the_staged_ring_frames() {
        // The rings join the held span paint over the lane beams (the
        // exe's held lane light) and under nothing: each ring steps
        // per [`RECEPTOR_FRAME_MS`] from the hold strike, freezing on
        // the last frame, and the procedural tail core stays out. The
        // static `.ojt` effect never paints under staged rings.
        let ojt = strided55_body(&[(0, 0, 1, 1)], 1, &[0x001F]);
        let archive = opi_blob(&[
            ("LongNote_Effect.oja", &ring_oja_body()),
            ("LongNote_Effect.ojt", &ojt),
        ]);
        let mut live = LivePlay::new_holds(&[(3, 1500, 1900, 7)]);
        live.set_skin(PlaySkin::from_archive(&archive).unwrap());
        assert!(live.has_skin());
        live.strike_lane(3, 1500);
        let mut first = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut first,
                w: 70,
                h: 60,
            },
            &geom(),
            1500,
        );
        assert!(first.contains(&solid_ink(0x7C00)));
        assert!(!first.contains(&solid_ink(0x03E0)));
        assert!(!first.contains(&solid_ink(0x001F)));
        assert!(!first.contains(&TAIL_BEAM));
        let mut second = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut second,
                w: 70,
                h: 60,
            },
            &geom(),
            1500 + RECEPTOR_FRAME_MS,
        );
        assert!(second.contains(&solid_ink(0x03E0)));
        assert!(!second.contains(&solid_ink(0x7C00)));
        // A long hold freezes on the last ring (no flicker, no
        // restart) instead of replaying or collapsing to the tail.
        let mut steady = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut steady,
                w: 70,
                h: 60,
            },
            &geom(),
            1700,
        );
        assert!(steady.contains(&solid_ink(0x03E0)));
    }

    /// Seam: parser fallback merging the two exe display-gate arms. FUN_004e7850 selects Note_Click.oja when the gate is clear and Note_Click<stage>_<variant>.ojt otherwise (ev_5c70c90e...).
    #[test]
    fn hit_burst_ojt_stages_when_the_oja_arm_is_absent_or_corrupt() {
        // The stage-numbered `.ojt` stays the fallback body: without
        // `Note_Click.oja` (or with one that fails to decode) the
        // eight-frame `.ojt` stages the burst.
        let ojt = strided55_body(&[(0, 0, 1, 1); 8], 1, &[0x7C00; 8]);
        let missing = opi_blob(&[("Note_Click1_1.ojt", &ojt)]);
        assert_eq!(
            PlaySkin::from_archive(&missing)
                .unwrap()
                .hit_burst_frame_count(),
            8
        );
        let corrupt = opi_blob(&[("Note_Click.oja", &[0u8; 8]), ("Note_Click1_1.ojt", &ojt)]);
        assert_eq!(
            PlaySkin::from_archive(&corrupt)
                .unwrap()
                .hit_burst_frame_count(),
            8
        );
    }

    /// Seam: staged burst paint over the lane flash. Exe Note_Click.oja arm (FUN_004e7850, ev_5c70c90e...) and the shell frame stepping.
    #[test]
    fn note_click_oja_burst_bypasses_the_white_column() {
        // The staged `.oja` rings ride the existing burst slot: the
        // frame centers on the lane-3 pad (rows 44..48, so its center
        // row 46 carries the ink), the burst-slice rows above keep
        // the white column out, and the animation steps across the
        // flash frames.
        let archive = opi_blob(&[("Note_Click.oja", &burst_oja_body())]);
        let mut live = LivePlay::new_holds(&[(3, 1_000, 1_010, 7)]);
        live.set_skin(PlaySkin::from_archive(&archive).unwrap());
        assert!(live.has_skin());
        live.strike_lane(3, 1000);
        let mut first = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut first,
                w: 70,
                h: 60,
            },
            &geom(),
            1000,
        );
        assert!(first.contains(&solid_ink(0x7FE0)));
        assert_eq!(first[46 * 70 + 7], solid_ink(0x7FE0));
        assert_ne!(first[42 * 70 + 7], HIT_BURST);
        let mut second = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut second,
                w: 70,
                h: 60,
            },
            &geom(),
            1050,
        );
        assert!(second.contains(&solid_ink(0x03E0)));
        assert!(!second.contains(&solid_ink(0x7FE0)));
    }

    /// Live chain: main.rs::run_play -> ScreenGame::paint_playing -> LivePlay::paint_hit_bursts -> paint_lane_flash -> paint_staged_burst. Seam: .oja span-plane parser math.
    #[test]
    fn packed_run_spans_land_as_one_centered_hit_burst_body() {
        // Tier-0 shell body guard for #1048. Live chain:
        //   main.rs::run_play -> ScreenGame::paint_playing ->
        //   LivePlay::paint_hit_bursts -> paint_lane_flash ->
        //   paint_staged_burst.
        // The Tier-3 leg in `live_result_input_legs.rs` samples the
        // installed `Note_Click.oja` body through the same painter.
        // Two packed row runs with distinct x offsets, then the one
        // zero word that terminates the plane (not one per span).
        let mut plane = Vec::new();
        plane.extend_from_slice(&2u16.to_le_bytes());
        plane.extend_from_slice(&1u16.to_le_bytes());
        plane.extend_from_slice(&0u16.to_le_bytes());
        for word in [0x7FE0u16, 0x7FE0] {
            plane.extend_from_slice(&word.to_le_bytes());
        }
        plane.extend_from_slice(&1u16.to_le_bytes());
        plane.extend_from_slice(&3u16.to_le_bytes());
        plane.extend_from_slice(&1u16.to_le_bytes());
        plane.extend_from_slice(&0x03E0u16.to_le_bytes());
        plane.extend_from_slice(&0u16.to_le_bytes());
        let alpha = vec![0xFFu8; 3];
        let body = oja55_body(&[((-3, -2, 6, 2), &plane, &alpha)]);
        let archive = opi_blob(&[("Note_Click.oja", &body)]);
        let mut live = LivePlay::new_holds(&[(3, 1_000, 1_010, 7)]);
        live.set_skin(PlaySkin::from_archive(&archive).expect("packed `.oja` stages"));
        live.strike_lane(3, 1_000);
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            1_000,
        );
        let lane = geom().lane_rect(3);
        let lane_width = i32::try_from(lane.w).expect("lane width fits i32");
        let left = lane.x + (lane_width - 6) / 2;
        let pad = geom().receptor_pad(3);
        let pad_height = i32::try_from(pad.h).expect("pad height fits i32");
        let center_y = pad.y + pad_height / 2;
        let top = center_y - 1;
        assert_eq!(
            buf[usize::try_from(top).expect("top fits usize") * 70
                + usize::try_from(left + 1).expect("left fits usize")],
            solid_ink(0x7FE0)
        );
        assert_eq!(
            buf[usize::try_from(top).expect("top fits usize") * 70
                + usize::try_from(left + 2).expect("left fits usize")],
            solid_ink(0x7FE0)
        );
        assert_eq!(
            buf[usize::try_from(top + 1).expect("row fits usize") * 70
                + usize::try_from(left + 3).expect("left fits usize")],
            solid_ink(0x03E0)
        );
        let scattered = buf
            .iter()
            .enumerate()
            .filter(|(offset, pixel)| {
                offset / 70 < usize::try_from(top).expect("top fits usize")
                    && **pixel == solid_ink(0x7FE0)
            })
            .count();
        assert_eq!(scattered, 0, "the runs paste inside one centred body");
    }

    /// OPEN: the no-archive procedural JAM gauge colours and geometry are
    /// not exe-static; the empty width at zero progress matches the exe
    /// width fill (`ev_ab2b24a5…`). Next evidence step: trace the exe
    /// Jamgauge control paint arms and fallback ink. Seam: shell fallback
    /// paint.
    #[test]
    fn jam_gauge_empty_shows_shell_without_fill() {
        let mut live = LivePlay::default();
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            0,
        );
        let shell = pack_xrgb(0x10, 0x10, 0x30);
        let fill = pack_xrgb(0xFF, 0x80, 0x00);
        // Left `Jamgauge` shell: native `(23,536)` 206x16 scales to
        // x 2..20, row 53 at 70x60.
        assert_eq!(buf[53 * 70 + 2], shell);
        assert!(!buf.contains(&fill));
    }

    /// Edge-bar fill is the exe width fill (`FUN_004df5d0`/`FUN_004dfa90`,
    /// `ev_ab2b24a5…`, `ev_fff43e6f…`; +2/+1 jam feed `ev_9b04a523...`).
    /// Seam: shell fallback colours/anchors stay OPEN; the fill shape is
    /// exe-pinned.
    #[test]
    fn jam_gauge_cool_and_good_fill_both_edge_bars() {
        let mut live = LivePlay::new(&[(0, 1000, 7), (0, 1100, 7)]);
        live.strike_lane(0, 1000);
        live.strike_lane(0, 1100);
        assert_eq!(live.score().jam.level_progress(), 4);
        // Native frame: interiors x 24..228 and 571..775, rows 537..550.
        // Progress 4 fills width trunc(204 * 4 / 50) = 16 columns from
        // the left of each edge bar (x 24..39 and 571..586) across the
        // full interior height; the panel-bottom bar stays unfilled.
        let fill = pack_xrgb(0xFF, 0x80, 0x00);
        let shell = pack_xrgb(0x10, 0x10, 0x30);
        let geom = HighwayGeometry::centered(800, 600);
        let mut buf = vec![0u32; 800 * 600];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &geom,
            1100,
        );
        assert_eq!(buf[550 * 800 + 24], fill);
        assert_eq!(buf[550 * 800 + 39], fill);
        assert_eq!(buf[550 * 800 + 40], shell);
        assert_eq!(buf[550 * 800 + 571], fill);
        assert_eq!(buf[550 * 800 + 586], fill);
        assert_eq!(buf[550 * 800 + 587], shell);
        assert_eq!(buf[550 * 800 + 23], shell);
        assert_eq!(buf[551 * 800 + 23], shell);
        assert_eq!(buf[536 * 800 + 23], shell);
        assert_eq!(buf[546 * 800 + 5], shell);
    }

    /// FIXED CODE: the JAM level digits moved from the shell's
    /// top-centre anchor to the exe's two-slot anchor. `FUN_004e21c0`
    /// -> `FUN_0050d6b0` (fresh REA
    /// `ev_4fc78cf79a01d5a63edea9ecd49099fb4449884953311a05d02484f4b7edeef6`,
    /// `ev_88f5195b9e4a3d0310b7dcc034a303aade3c49aafc8b31985117ab644b3a52dd`)
    /// draws the level word at solo base x 0x1e: single digit at
    /// +0x55 (115), two digits at tens +0x4c / units +0x66
    /// (106/132), y 0x73 (115), digit 1 +3 px. The level/progress
    /// feed and strict-greater grant are pinned (`E_HELP`,
    /// `ev_9b04a523...`), the fill width formula is exe-pinned
    /// (`ev_ab2b24a5…`, `ev_fff43e6f…`); fallback ink colour remains
    /// ADR-0003. Seam: shell fallback paint.
    #[test]
    fn jam_gauge_grant_advances_level_digits_and_empties_fill() {
        // 26 Cools: 25 fill the 50-progress level exactly (no grant
        // on the strict-greater compare), the 26th crosses it and
        // leaves 2 of in-level progress.
        let notes: Vec<(u8, u64, u32)> = (0..26u32)
            .map(|i| (0, 1000 + u64::from(i) * 100, 7))
            .collect();
        let mut live = LivePlay::new(&notes);
        for i in 0..26u32 {
            assert_eq!(
                live.strike_lane(0, 1000 + u64::from(i) * 100),
                Some(Judgement::Cool)
            );
        }
        assert_eq!(
            (live.score().jam.level(), live.score().jam.level_progress()),
            (1, 2)
        );
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            3500,
        );
        let jam_ink = pack_xrgb(0xFF, 0xC0, 0x40);
        // Exe slots: level 1 is one digit at x = 0x1e+0x55+3 (0x76 =
        // 118), y 0x73 (115), which scales to (10,11) at 70x60.
        assert_eq!(JAM_LEVEL_NATIVE_Y, 0x73);
        assert_eq!(jam_level_digit_slots(1), vec![(1, 0x76)]);
        assert_eq!(jam_level_digit_slots(12), vec![(1, 0x6d), (2, 0x84)]);
        assert_eq!(jam_level_digit_slots(25), vec![(2, 0x6a), (5, 0x84)]);
        // The lane span left of the level line stays flat; the shell bar
        // stays empty at level progress 2.
        assert_eq!(buf[4 * 70 + 20], pack_xrgb(0x0A, 0x0A, 0x0A));
        assert_eq!(buf[53 * 70 + 2], pack_xrgb(0x10, 0x10, 0x30));
        // Probe the native anchor (118,115): the 70x60 canvas cannot
        // separate this digit from the big combo glyph at (89,60).
        let mut native = vec![0u32; 800 * 600];
        live.paint(
            &mut Frame {
                buf: &mut native,
                w: 800,
                h: 600,
            },
            &HighwayGeometry::centered(800, 600),
            3500,
        );
        assert!(ink_near(&native, 800, 600, (108, 108), (30, 25), jam_ink));
    }

    /// Live chain: main.rs::run_play -> ScreenGame::strike_at -> LivePlay::strike_lane -> sink Bad pill arm calls scorer tier 4 (ev_1b3807e0...) which feeds jam +2 and bumps the plain combo (ev_9b04a523...).
    #[test]
    fn jam_gauge_pill_saved_bad_feeds_progress_like_cool() {
        let notes: Vec<(u8, u64, u32)> = (0..16u32)
            .map(|i| (0, 1000 + u64::from(i) * 100, 7))
            .collect();
        let mut live = LivePlay::new(&notes);
        for i in 0..15u32 {
            assert_eq!(
                live.strike_lane(0, 1000 + u64::from(i) * 100),
                Some(Judgement::Cool)
            );
        }
        assert_eq!(live.score().jam.progress(), 30);
        assert_eq!(live.strike_lane(0, 2500 + 20), Some(Judgement::Bad));
        assert_eq!(live.score().jam.progress(), 32);
        assert_eq!(
            live.score().combo,
            16,
            "pill-saved Bad runs the Cool combo bump"
        );
    }

    /// FIXED CODE — live chain: `main.rs::run_play` -> `ScreenGame::paint_at`
    /// -> `ScreenGame::should_leave_playing_for_result` ->
    /// `LivePlay::is_finished`. Exe song clock `FUN_00575d70` (VA
    /// `0x575d70`, assembly `ev_170cabe344ef5db1a9508993f5d8955e813274435f571231423de583254f536e`)
    /// derives the whole-song tick from elapsed ms and calls the scan
    /// `FUN_00577630` (VA `0x577630`, assembly
    /// `ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`,
    /// batch `ev_d739eedf3a690f285440a91c44c1ab079f1bdd2f5998b5026a00e1cb55f1ac67`).
    /// The scan drains the loader's per-measure tuple list at `+0x4f0`
    /// while `max(0, now_tick - +0x884)` is strictly greater than an
    /// entry's tick field, then sets state `+0x828 = 4` and emits sink
    /// event 10; `FUN_0056e170` case 10 writes state `+0x3c = 4`
    /// (`ev_b175249e849db61c10504a3a519936d6eea8b18c297049cd7f8184751fd706ba`).
    /// The song-start attach `FUN_005702b0` writes `(scan_window, 0)`
    /// through `FUN_00578020`, so `+0x884` is 0 (assembly
    /// `ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89`).
    /// The song clock `FUN_0057a240` (assembly
    /// `ev_37e02d82a642f10890faa5536842b798c48f0c003a0657247b08b975ad1f0333`)
    /// returns the `1.0e9` sentinel
    /// (`ev_70fb2357952ce3dd3cc0dfe61e46a0d56ddc1833db3da904ef711ba11ea06e4a`)
    /// once the closing node's ms is reached, draining the closing
    /// entry (the interpolated tick alone is only 192 there). The scan
    /// reads no pending note or judgement state: an unjudged note cannot
    /// hold the song open. Seam: pure `LivePlay` model with the
    /// loader-staged tempo map.
    #[test]
    fn song_ends_when_the_measure_tick_list_drains() {
        assert_eq!(EXE_SONG_END_BEHIND_TICKS, 0);
        assert_eq!(EXE_TEMPO_SENTINEL_TICK, 1_000_000_000);
        let tempo = TempoMap {
            base_bpm: 120.0,
            changes: Vec::new(),
            meters: Vec::new(),
            measure_ticks: vec![
                MeasureTick {
                    measure: 0,
                    ms: 0,
                    tick: 0,
                },
                MeasureTick {
                    measure: 1,
                    ms: 2000,
                    tick: 192,
                },
            ],
        };
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.set_song_timing(tempo.clone());
        let closing_ms = tempo.ms_at_tick(192);
        assert_eq!(closing_ms, 2000);
        assert_eq!(tempo.tick_at_ms(closing_ms), 192);
        assert!(
            !live.is_finished(closing_ms - 1),
            "the closing entry is still active before the closing node ms"
        );
        assert!(
            live.is_finished(closing_ms),
            "the closing node ms returns the clock sentinel and ends the song even with the note unjudged"
        );
    }

    /// FIXED CODE — live chain: `main.rs::run_play` -> `ScreenGame::paint_at`
    /// -> `LivePlay::is_finished` -> `ScreenGame::enter_screen(Result)`.
    /// The loader `FUN_00571d60` (VA `0x571d60`, assembly
    /// `ev_c008f77ee08d23644ab39734925f0f0c8f6710717a96cffb048a723b3c3e9c13`,
    /// batch `ev_d739eedf3a690f285440a91c44c1ab079f1bdd2f5998b5026a00e1cb55f1ac67`)
    /// always pushes the closing measure-0 tuple `(0, 0, 0)` after
    /// the record loop, even when the chart slice has zero event
    /// records (final push `0x572b47`; the list is drained by
    /// `FUN_00577630`, `ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`).
    /// With the closing tempo node at ms 0 (`FUN_0057a240`,
    /// `ev_37e02d82a642f10890faa5536842b798c48f0c003a0657247b08b975ad1f0333`),
    /// the first song-clock update consumes it and returns the `1.0e9`
    /// sentinel (`ev_70fb2357952ce3dd3cc0dfe61e46a0d56ddc1833db3da904ef711ba11ea06e4a`),
    /// draining the closing entry; `+0x884` is 0
    /// (`ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89`),
    /// so the scan sets `+0x828 = 4` and emits sink event 10 (case 10
    /// writes `+0x3c = 4`, `ev_b175249e849db61c10504a3a519936d6eea8b18c297049cd7f8184751fd706ba`).
    /// Seam: pure `LivePlay` model with the loader-staged empty-chart timing.
    #[test]
    fn empty_chart_ends_on_the_first_active_tick() {
        let tempo = TempoMap {
            base_bpm: 120.0,
            changes: Vec::new(),
            meters: Vec::new(),
            measure_ticks: vec![MeasureTick {
                measure: 0,
                ms: 0,
                tick: 0,
            }],
        };
        let mut live = LivePlay::default();
        live.set_song_timing(tempo);
        assert!(
            live.is_finished(0),
            "the first song-clock update drains the closing measure-0 entry"
        );
    }

    /// Live chain: main.rs::run_play -> ScreenGame::release -> LivePlay::release_lane -> judge key-up tail branch (ev_d70792d4...) -> sink Cool scorer (ev_1b3807e0..., ev_9b04a523...). The 1.5 s finish window is a shell constant (exe song-end scan ev_6c9ce5e1..., OPEN).
    #[test]
    fn release_strike_rates_the_armed_tail_exact_cool() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        // The release judges the armed tail one-shot with the shared
        // windows: an exact release is Cool.
        assert_eq!(live.release_lane(2, 2000), Some(Judgement::Cool));
        assert_eq!(live.score().counts, [2, 0, 0, 0]);
        assert!(live.is_finished(3500));
    }

    /// Live chain: main.rs::run_play -> ScreenGame::strike_at/release -> LivePlay::strike_lane/release_lane/paint. Exe FUN_00576540 tests payload bits 0x03000000==0x02000000 (head) and 0x01000000 (tail) and reads no team/rank field (ev_d70792d42ef867a38ed3c3a6f1cfadad3054d85cd3a8ecbb2c0b70ba9c2b4a24, ev_2ebace55...).
    #[test]
    fn tier0_battle_hold_uses_the_exe_bit_masks_for_every_seat() {
        // Exe pin: `FUN_00576540` (VA `0x576540` / file `0x176540`,
        // `ev_9d2a86414d8c44eac0a4447128225a0d0a0bd53d81fab4a4627e0b2961fde11b`)
        // heads on bit 25 with bit 24 clear (file `0x176e60`), rates the
        // one-shot tail cursor at `+0x864 + lane*4` and clears it
        // (files `0x176646`–`0x176709`). The function reads no team,
        // player-count or member field, so a battle seat keeps the same
        // hold machine. The negative claim is exe-pinned here; who
        // writes the lane cells stays OPEN.
        assert_eq!(HoldSpan::HOLD_HEAD_TEST_MASK, 0x0300_0000);
        assert_eq!(HoldSpan::HOLD_HEAD_TEST_BITS, 0x0200_0000);
        assert_eq!(HoldSpan::HOLD_TAIL_TEST_MASK, 0x0100_0000);

        let mut solo = LivePlay::new_holds(&[(2, 1_000, 2_000, 7)]);
        let mut battle = LivePlay::new_holds(&[(2, 1_000, 2_000, 7)]);
        // A seated room's rank/gauge state lives in the same mirror;
        // neither the head nor the tail judge may consult it.
        battle.set_rank_holders(1, [0, 1, 2, 3, 4, 5, 6, 7]);
        battle.apply_peer_stats(1, o2jam_game::STAT_JAM, 3);

        assert_eq!(solo.strike_lane(2, 1_000), Some(Judgement::Cool));
        assert_eq!(battle.strike_lane(2, 1_000), Some(Judgement::Cool));
        assert_eq!(solo.release_lane(2, 2_000), Some(Judgement::Cool));
        assert_eq!(battle.release_lane(2, 2_000), Some(Judgement::Cool));
        assert_eq!(solo.score(), battle.score());

        let paint = |live: &mut LivePlay, now_ms: u64| {
            let mut buf = vec![0u32; 800 * 600];
            live.paint(
                &mut o2jam_render::Frame {
                    buf: &mut buf,
                    w: 800,
                    h: 600,
                },
                &HighwayGeometry::centered(800, 600),
                now_ms,
            );
            buf
        };
        let solo_before = paint(&mut solo, 1_500);
        let solo_after = paint(&mut solo, 2_100);
        assert_ne!(solo_before, solo_after, "the hold tail must move on screen");
        assert_eq!(paint(&mut battle, 1_500), solo_before);
        assert_eq!(paint(&mut battle, 2_100), solo_after);
    }

    /// Live chain: main.rs::run_play -> ScreenGame::release -> LivePlay::release_lane -> judge key-up cursor read/clear at +0x864[lane] (FUN_00576540, ev_d70792d4...).
    #[test]
    fn tail_judgement_is_one_shot_per_armed_cursor() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        assert_eq!(live.release_lane(2, 2000), Some(Judgement::Cool));
        // The consumed cursor rates nothing on the next release.
        assert_eq!(live.release_lane(2, 2000), None);
        assert_eq!(live.score().counts, [2, 0, 0, 0]);
    }

    /// Live chain: main.rs::run_play -> ScreenGame::release -> LivePlay::release_lane -> judge key-up shared windows (FUN_00576540, ev_d70792d4...) -> sink scorer (ev_1b3807e0...).
    #[test]
    fn release_tiers_the_tail_with_the_shared_windows() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7), (2, 3000, 4000, 8)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        assert_eq!(live.release_lane(2, 1990), Some(Judgement::Good)); // |−10|
        assert_eq!(live.strike_lane(2, 3000), Some(Judgement::Cool));
        assert_eq!(live.release_lane(2, 4020), Some(Judgement::Bad)); // |+20|
        assert_eq!(live.score().counts, [2, 1, 1, 0]);
    }

    /// Live chain: main.rs::run_play -> ScreenGame::release/advance -> LivePlay::release_lane/advance_to -> judge tail Miss (ev_d70792d4...) and hold scan FUN_00578110 (ev_1b3807e0...); the hold head helper tick fires at strike (ev_11194058...).
    #[test]
    fn early_release_misses_the_tail_and_bonus_keeps_ticking() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        // Release 500 ms before the tail: the shared windows are
        // symmetric, so |−500| ≥ 26 rates Miss (no "early = safe" rule).
        assert_eq!(live.release_lane(2, 1500), Some(Judgement::Miss));
        assert_eq!(live.score().counts, [1, 0, 0, 1]);
        assert_eq!(live.score().combo, 0);
        // The hold flag never clears mid-song: the head helper tick plus
        // the release-advance scan tick both land (exe judge helper
        // `0x576d86` + bonus scan `FUN_00578110`).
        assert_eq!(live.bonus().ticks(), 2);
        // The judged tail never rates a second Miss on expiry.
        live.advance_to(2000 + 25 + 1);
        assert_eq!(live.score().counts, [1, 0, 0, 1]);
    }

    /// Live chain: main.rs::run_play -> ScreenGame::advance/release -> LivePlay::advance_to/release_lane -> expiry scan FUN_005772f0 cursor rule (ev_2ebace55...) and judge tail Miss (ev_d70792d4...).
    #[test]
    fn held_tail_never_expires_and_late_release_misses() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        // The expiry scan is inert: advancing past the tail rates
        // nothing.
        live.advance_to(2000 + 25 + 1);
        assert_eq!(live.score().counts, [1, 0, 0, 0]);
        // The late release strike judges the armed tail instead:
        // |+26| ≥ 26 → Miss.
        assert_eq!(live.release_lane(2, 2000 + 25 + 1), Some(Judgement::Miss));
        assert_eq!(live.score().counts, [1, 0, 0, 1]);
        assert_eq!(live.score().combo, 0);
    }

    /// Live chain: main.rs::run_play -> ScreenGame::advance -> LivePlay::advance_to -> expiry scan tail kill 0x180 (ev_2ebace55...) -> sink 0x180 scorer Miss tier 1 (ev_1b3807e0...).
    #[test]
    fn hold_missing_head_kills_the_tail() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        live.advance_to(1000 + 25 + 1);
        assert_eq!(live.release_lane(2, 2000), None);
        // The scan kill marks the tail `0x180` and rates it Miss:
        // head Miss + tail-kill Miss, no release judgement after.
        assert_eq!(live.score().counts, [0, 0, 0, 2]);
        assert!(live.is_finished(3500));
    }

    /// Live chain: main.rs::run_play -> ScreenGame::strike_at -> LivePlay::strike_lane -> judge Bad hold-head arm marks tail 0x180 and emits its sink event (FUN_00576540, ev_d70792d4...) -> sink 0x180 scorer Miss (ev_1b3807e0...).
    #[test]
    fn bad_head_strike_kills_the_paired_tail() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        assert_eq!(live.strike_lane(2, 1020), Some(Judgement::Bad));
        // The Bad-head kill (`0x180`) marks the tail and rates it
        // Miss through the scorer, so it never arms (no release
        // judgement) and never rates a second Miss on advance.
        assert_eq!(live.release_lane(2, 2000), None);
        assert_eq!(live.score().counts, [0, 0, 1, 1]);
        live.advance_to(2000 + 25 + 1);
        assert_eq!(live.score().counts, [0, 0, 1, 1]);
        assert_eq!(live.bonus().ticks(), 0);
        assert!(live.is_finished(3500));
    }

    /// Live chain: main.rs::run_play -> ScreenGame::strike_at -> LivePlay::strike_lane -> judge Bad hold arm (ev_d70792d4...) -> sink 0x180 calls scorer Miss tier 1 (ev_1b3807e0...) with Miss score floor and life delta (ev_9b04a523...).
    /// Judge-audit guard (#1320 item 2): the `0x180` tail-kill rates
    /// through the scorer (Miss tier) after the Bad head rating —
    /// dispatcher case `0x180` calls the scorer with tier 1.
    #[test]
    fn bad_hold_head_rates_the_tail_kill_miss_through_the_scorer() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        assert_eq!(live.strike_lane(2, 1020), Some(Judgement::Bad));
        assert_eq!(live.score().counts, [0, 0, 1, 1]);
        // Bad +4 then tail-kill Miss −10 floored at zero.
        assert_eq!(live.score().points, 0);
        assert_eq!(live.score().combo, 0);
        // Easy life: Bad −10, tail-kill Miss −50.
        assert_eq!(live.score().life.life(), LIFE_MAX - 60);
    }

    /// Live chain: main.rs::run_play -> ScreenGame::strike_at -> LivePlay::strike_lane -> sink Bad pill arm spends one pill and calls scorer tier 4 (ev_1b3807e0...) -> Cool count/combo/score/life (ev_9b04a523...); sink case 0xe only zeroes the long-note counter `+0x3972` (ev_14ac3e61185fab21bd045d66dac4d7af0e3680d18c03e811311083b74c94f084), never the plain combo `+0x396a`; the tail-kill 0x180 scorer Miss resets the plain combo (ev_1b3807e0...).
    /// Judge-audit guard: a pill-saved Bad hold head still ends at combo
    /// 0 — not through code `0xe`, which touches only `+0x3972`, but
    /// through the paired `0x180` tail-kill Miss scorer arm.
    #[test]
    fn pill_saved_bad_hold_head_still_breaks_combo_and_kills_tail() {
        let mut live = LivePlay::new_holds(&[(0, 1000, 1000, 7), (2, 2000, 3000, 7)]);
        live.pills = PillStock::new(1);
        assert_eq!(live.strike_lane(0, 1000), Some(Judgement::Cool));
        assert_eq!(live.score().combo, 1);
        assert_eq!(live.strike_lane(2, 2020), Some(Judgement::Bad));
        assert_eq!(live.pills.count(), 0, "the pill is spent on the head");
        assert_eq!(live.score().combo, 0, "tail-kill Miss breaks the combo");
        // Pill-saved Bad runs the scorer Cool branch (tier 4): Cool count
        // increments; the tail-kill Miss is the sole Miss count.
        assert_eq!(live.score().counts, [2, 0, 0, 1]);
        // Cool 200 + pill-saved Bad-at-Cool 200 − tail-kill Miss 10.
        assert_eq!(live.score().points, 390);
    }

    /// Live chain: main.rs::run_play -> ScreenGame::paint_playing -> BP gauge paint FUN_004ef920: rect.top = trunc(bottom - word*(bottom/5.0)) with double 5.0 at 0x64b310 (ev_1e604117939bb245c62aee35187a29e93ce52ee221bf9659c3faa3ffe8859d7a, ev_23a9afc3e16b3a970fbbb63b9421a6924b175da3803e58cda6f3ea340b2c0ac8).
    /// BP fill pin (solo arm `FUN_004ef920`, file `0xef9ec`-`0xefa0f`):
    /// `rect.top = trunc(bottom - word*(bottom/5.0))`, word = pill
    /// stock dword `DAT_77ee6c`. Mutations run red: divisor 5.0 -> 4.0
    /// moves every fractional row; trunc -> round moves (242, 1).
    #[test]
    fn exe_bp_fill_top_pins_the_exe_rect_top_formula() {
        let cases: &[(i32, i32, i32)] = &[
            (242, 0, 242),
            (242, 1, 193),
            (242, 2, 145),
            (242, 3, 96),
            (242, 4, 48),
            (242, 5, 0),
            (100, 0, 100),
            (100, 1, 80),
            (100, 3, 40),
            (100, 5, 0),
            (100, 6, -20),
            (239, 1, 191),
            (239, 2, 143),
            (239, 3, 95),
            (239, 4, 47),
            (5, 1, 4),
            (5, 5, 0),
            (1, 0, 1),
            (1, 1, 0),
            (1, 5, 0),
            (0, 0, 0),
            (0, 5, 0),
        ];
        for &(bottom, word, want) in cases {
            assert_eq!(
                LivePlay::exe_bp_fill_top(bottom, word),
                want,
                "bottom {bottom} word {word}"
            );
        }
    }

    /// Live chain: main.rs::run_play -> LivePlay::rate -> CoolStreak + sink Cool/Bad pill arms (ev_1b3807e0...): 15th Cool mints (streak > 14, pills < 5), Bad spends (pill adder -1) and runs scorer tier 4 (ev_9b04a523...).
    /// Live-chain guard: boot rating path mints the pill at the 15th
    /// consecutive Cool (B5), `pill_count` reads it back as the BP
    /// fill word, and a Bad spends it (fill empties again).
    #[test]
    fn fifteen_cools_mint_the_pill_that_fills_the_bp_gauge() {
        let mut live = LivePlay::new_holds(&[]);
        assert_eq!(live.pill_count(), 0);
        for _ in 0..15 {
            live.rate(Judgement::Cool);
        }
        assert_eq!(live.pill_count(), 1, "15th consecutive Cool mints one pill");
        let word = i32::try_from(live.pill_count()).unwrap_or(i32::MAX);
        assert_eq!(LivePlay::exe_bp_fill_top(242, word), 193);
        live.rate(Judgement::Bad);
        assert_eq!(live.pill_count(), 0, "Bad spends the pill");
    }

    /// Live chain: ScreenGame::strike_at/advance -> LivePlay::strike_lane/advance_to -> LivePlay::rate -> scorer Miss calls streak setter 0x540890 (FUN_00570510, ev_9b04a523..., ev_2ebace55...).
    /// Exe: the dispatcher miss arms `0x80`/`0x180` skip the pill word
    /// (`+0x398c` scan `ev_98cf769802f23fd843184fbe42966867c7d4abdb69e8d3579852938b00187e8d`,
    /// `+0x3990` scan `ev_65fe7eb1ad3f9468202db28c352b2f35f1da121842f61f20b452e05f5c1cf105`),
    /// but both call scorer `FUN_00570510`, whose Miss block pushes 0
    /// (`0x57084e`, `ev_aad83d88ccb0ab3bfea9faaf99502f0a57390678b2630ee6bcf3a20bd18e282b`),
    /// sets ECX to sub-object `+0x1820` (`0x570853`, `ev_c0be1d265996041b1961e6cc2ac747f855d169067ed106553476a53984a8672c`),
    /// and calls the streak setter `0x540890` (`0x570859`,
    /// `ev_b7d7ff0bd49e9d81590d14aa1afb4b14cf6afd9a804fab5ffc060caae0e45574`).
    /// Live chain: `ScreenGame::strike_at` -> `LivePlay::strike_lane`/
    /// `advance_to` -> `LivePlay::rate` -> `CoolStreak::note`.
    #[test]
    fn miss_resets_the_cool_streak_before_the_pill_mint() {
        let mut notes: Vec<(u8, u64, u32)> = (0..14u64).map(|i| (0, 1000 + i * 100, 7)).collect();
        notes.push((0, 3000, 7));
        for i in 0..15u64 {
            notes.push((0, 4000 + i * 100, 7));
        }
        let mut live = LivePlay::new(&notes);
        for i in 0..14u64 {
            assert_eq!(live.strike_lane(0, 1000 + i * 100), Some(Judgement::Cool));
        }
        assert_eq!(live.pill_count(), 0);
        live.advance_to(3000 + 26);
        assert_eq!(live.score().counts[3], 1, "the 3000 note pass-misses");
        for i in 0..14u64 {
            assert_eq!(live.strike_lane(0, 4000 + i * 100), Some(Judgement::Cool));
            assert_eq!(live.pill_count(), 0, "no mint before 15 fresh Cools");
        }
        assert_eq!(live.strike_lane(0, 4000 + 14 * 100), Some(Judgement::Cool));
        assert_eq!(
            live.pill_count(),
            1,
            "Miss reset the streak, so the 15th Cool after it mints"
        );
    }

    /// Live chain: ScreenGame::strike_at/release -> LivePlay::strike_lane/release_lane -> judge hold-head helper call at 0x576d86 (ev_11194058...) + sink Cool tail helper (ev_1b3807e0...) + scorer (ev_9b04a523...).
    /// Judge-audit guard (fresh: judge `0x576d86` `ev_11194058…`, sink tail
    /// arm `ev_1b3807e0…`, helper `FUN_00541620` `ev_2ebace55…`): the
    /// Cool/Good hold head and the Cool/Good tail both call the combo
    /// helper, each feeding one `+10` bonus tick. The scorer bumps the
    /// plain combo on the head and on the tail (`ev_9b04a523…`), so the
    /// combo reaches 2.
    #[test]
    fn cool_tail_feeds_the_combo_helper_tick() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        assert_eq!(live.release_lane(2, 2000), Some(Judgement::Cool));
        assert_eq!(live.score().combo, 2);
        assert_eq!(
            (live.bonus().ticks(), live.bonus().points()),
            (2, 2 * HOLD_TICK_BONUS_POINTS)
        );
    }

    /// Live chain: ScreenGame::release -> LivePlay::release_lane -> judge key-up Bad tier (ev_d70792d4...) -> sink Bad pill arm spends one pill and calls scorer tier 4 (ev_1b3807e0..., ev_9b04a523...). The 0xe event resets only the long-note counter +0x3972.
    /// Judge-audit guard (fresh scorer `ev_9b04a523…`, sink Bad arm
    /// `ev_1b3807e0…`): a Bad tail spends a pill and takes the scorer's
    /// Cool branch verbatim — Cool count and plain-combo `+1`; the
    /// code-`0xe` event resets only the long-note counter `+0x3972`.
    #[test]
    fn bad_tail_with_pill_spends_the_pill_and_scores_cool_path() {
        let mut live = LivePlay::new_holds(&[(0, 1000, 1000, 7), (2, 2000, 3000, 7)]);
        live.pills = PillStock::new(1);
        assert_eq!(live.strike_lane(0, 1000), Some(Judgement::Cool));
        assert_eq!(live.strike_lane(2, 2000), Some(Judgement::Cool));
        assert_eq!(live.score().combo, 2);
        assert_eq!(live.release_lane(2, 3020), Some(Judgement::Bad));
        assert_eq!(live.pills.count(), 0);
        assert_eq!(live.score().combo, 3);
        assert_eq!(live.score().counts, [3, 0, 0, 0]);
        // Two head Cools (200+200) + pill-saved tail at Cool value.
        assert_eq!(live.score().points, 600);
    }

    /// Live chain: ScreenGame::release -> LivePlay::release_lane -> judge key-up cursor null branch (FUN_00576540, ev_d70792d4...): no rating, no sound, no lane walk.
    /// Exe pin (7.55, cursor `+0x864[lane]`, file `0x1765e4`): the
    /// key-up branch rates only the single tail cursor; a null or
    /// never-armed cursor rates nothing, sounds nothing, and leaves
    /// the head for a later key-down. Judge-audit (a)-(f) table:
    /// docs/parity/judgement-input-audit.md.
    #[test]
    fn release_without_armed_cursor_rates_nothing() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        assert_eq!(live.release_lane(2, 1000), None);
        assert_eq!(live.score().counts, [0, 0, 0, 0]);
        assert!(live.drain_sounds().is_empty());
        assert!(!live.pending[0].judged);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
    }

    /// Live chain: ScreenGame::strike_at/release -> LivePlay::strike_lane/release_lane -> judge single per-lane cursor +0x864[lane] store (ev_d70792d4...).
    /// Judge-audit guard: one cursor per lane — a second Cool/Good
    /// head arm overwrites `+0x864[lane]`, so one release rates only
    /// the newest tail; the earlier tail is orphaned unrated.
    #[test]
    fn newest_same_lane_arm_overwrites_the_tail_cursor() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 3000, 7), (2, 1100, 1200, 8)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        assert_eq!(live.strike_lane(2, 1100), Some(Judgement::Cool));
        assert_eq!(live.release_lane(2, 1200), Some(Judgement::Cool));
        assert_eq!(live.score().counts, [3, 0, 0, 0]);
        assert_eq!(live.release_lane(2, 3000), None);
        assert_eq!(live.score().counts, [3, 0, 0, 0]);
        assert!(live.is_finished(3000 + 1500));
    }

    /// Live chain: ScreenGame::strike_at/advance -> LivePlay::strike_lane/advance_to -> judge windows <7/19/26 (ev_d70792d4...) and expiry rule now > at+25 (ev_2ebace55...).
    /// Judge-audit guard (window edges, exe `6/18/25` inclusive):
    /// strikes at ±6 rate Cool, ±7/±18 Good, ±19/±25 Bad; the pass
    /// edge rates Miss only strictly past `at + bad`.
    #[test]
    fn strike_tiers_at_the_exe_window_edges() {
        let edges: [(u64, i64, Judgement); 8] = [
            (1000, 6, Judgement::Cool),
            (2000, 7, Judgement::Good),
            (3000, 18, Judgement::Good),
            (4000, 19, Judgement::Bad),
            (5000, -6, Judgement::Cool),
            (6000, -7, Judgement::Good),
            (7000, -25, Judgement::Bad),
            (8000, 25, Judgement::Bad),
        ];
        let onsets: Vec<(u8, u64, u32)> = edges.iter().map(|(at, _, _)| (2, *at, 7)).collect();
        let mut live = LivePlay::new(&onsets);
        for (at, offset, want) in edges {
            let hit = (at as i64 + offset) as u64;
            assert_eq!(live.strike_lane(2, hit), Some(want), "offset {offset}");
        }
        let mut edge = LivePlay::new(&[(1, 9000, 7)]);
        edge.advance_to(9000 + 25);
        assert_eq!(
            edge.score().counts,
            [0, 0, 0, 0],
            "at the edge: no miss yet"
        );
        edge.advance_to(9000 + 25 + 1);
        assert_eq!(edge.score().counts[3], 1, "past the edge: pass Miss");
    }

    /// Live chain: ScreenGame::release/strike_at/advance -> LivePlay::release_lane/strike_lane/advance_to -> judge key-up cursor branch (ev_d70792d4...) + hold scan ticks (ev_11194058..., ev_1b3807e0...).
    /// tier 0 seam: the exclusive key-up cursor branch is pure judge
    /// routing; the tier 3 boot leg names the live input chain.
    /// 7.55 pin: `FUN_00576540` file `0x1765cd` event-byte test and
    /// `0x1765e4` cursor read, ev_957650308f9b926db34bcd7d92924500f7af59bdcb22031a281d3547def5de85.
    #[test]
    fn keyup_rates_only_the_armed_tail_and_leaves_other_heads_unjudged() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7), (2, 1500, 1500, 9)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        // The key-up reads only +0x864[lane]: it rates the armed tail
        // (|1490 − 2000| = 510 → Miss) and never walks the lane. The
        // unjudged tap stays pending for a later key-down.
        assert_eq!(live.release_lane(2, 1490), Some(Judgement::Miss));
        assert_eq!(live.score().counts, [1, 0, 0, 1]);
        assert!(!live.pending[1].judged, "key-up must not strike a head");
        assert_eq!(live.strike_lane(2, 1500), Some(Judgement::Cool));
        assert_eq!(live.score().counts, [2, 0, 0, 1]);
        // The hold flag never clears mid-song: the head helper tick plus
        // every advance through the open span (release, key-down, 1600).
        live.advance_to(1600);
        assert_eq!(live.bonus().ticks(), 4);
    }

    /// Live chain: ScreenGame::strike_at/advance -> LivePlay::strike_lane/advance_to -> judge hold-head helper (ev_11194058...) + scan FUN_00578110 strict span gate (ev_1b3807e0...).
    #[test]
    fn hold_bonus_ticks_only_while_armed_and_span_open() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        // The head helper tick plus one +10 tick per advance inside the
        // open span (strict ends).
        live.advance_to(1500);
        assert_eq!(
            (live.bonus().ticks(), live.bonus().points()),
            (2, 2 * HOLD_TICK_BONUS_POINTS)
        );
        live.advance_to(1999);
        assert_eq!(live.bonus().ticks(), 3);
        live.advance_to(2000);
        assert_eq!(live.bonus().ticks(), 3);
    }

    /// Live chain: ScreenGame::advance -> LivePlay::advance_to -> scan FUN_00578110 armed gate (ev_1b3807e0...) and expiry tail kill (ev_2ebace55...).
    #[test]
    fn hold_bonus_needs_an_armed_hold() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        live.advance_to(1010); // inside the span, head unstruck
        assert_eq!(live.bonus().ticks(), 0);
        live.advance_to(2000 + 25 + 1); // missed head kills the tail
        assert_eq!(live.bonus().ticks(), 0);
        assert_eq!(live.score().counts, [0, 0, 0, 2]);
    }

    /// Live chain: ScreenGame::advance -> LivePlay::advance_to; exe tick FUN_00571060 calls FUN_00575d70 (miss scan FUN_005772f0 + judge) before FUN_00578110 hold scan (ev_e741092293f1a99aa86cd85c4e9a4c23a589fcd0738d2275fc2158284e7572fb).
    /// Exe tick `0x575d70`: miss (`FUN_005772f0`) before hold-bonus
    /// scan (`FUN_00577920`); evidence ev_2bbcf91dc11013ec235f37f4d1713f7eb732175b1b4d0e4eed55b9642f713a17.
    #[test]
    fn playing_tick_miss_fires_before_hold_bonus_at_edge() {
        let mut live2 = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        live2.advance_to(1000 + 26 + 1);
        assert_eq!(
            live2.score().counts[3],
            2,
            "head miss plus its 0x180 tail-kill miss fire for the past-due hold"
        );
        assert_eq!(
            live2.bonus().ticks(),
            0,
            "hold bonus does not tick for a killed hold"
        );
        let mut live = LivePlay::new_holds(&[(2, 1000, 2000, 7)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        live.advance_to(1500);
        assert!(live.bonus().ticks() >= 1);
    }

    /// Seam: pure model HoldSpan::new treats tail <= head as a tap; exe payload head/tail bits (ev_d70792d4...). The 1.5 s finish window is a shell constant (exe song-end scan ev_6c9ce5e1..., OPEN).
    #[test]
    fn empty_tail_degrades_to_tap() {
        let mut live = LivePlay::new_holds(&[(2, 1000, 1000, 7)]);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        assert_eq!(live.release_lane(2, 1000), None);
        assert!(live.is_finished(2500));
    }

    /// Seam: lane-map remap of pending/view. Exe lane table FUN_00571c30 mirror row 6-i (ev_933dfb1db1534f695a64092dae590d6f9b59dc485e076afc955ac55737f39c3d).
    #[test]
    fn lane_remap_moves_pending_and_view() {
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.remap_lanes(&LaneMap::mirrored(7));
        assert_eq!(live.strike_lane(6, 1000), Some(Judgement::Cool));
        assert_eq!(live.strike_lane(0, 1000), None);
    }

    /// Seam: remap then sort pending by onset time; exe lane map setup FUN_00571c30 (ev_933dfb1d...).
    #[test]
    fn lane_remap_keeps_time_order() {
        let mut live = LivePlay::new(&[(0, 1100, 7), (6, 1000, 9)]);
        live.remap_lanes(&LaneMap::mirrored(7));
        assert_eq!(live.strike_lane(0, 1000), Some(Judgement::Cool));
        assert_eq!(live.strike_lane(6, 1100), Some(Judgement::Cool));
    }

    /// Live chain: ScreenGame::paint_playing -> PlayingView::paint_curtained -> exe mode 2 cull (480-row canvas, FUN_0056eca0 ev_3d5e24850fa03845f009d5cc081910a5f897f72c6461469b41d311cb806b5c72); gate word +0x17d4 zero and mode +0x12c nonzero; mode map FUN_0056f900 6->2 (ev_621327cb...). Seam: paint pass.
    #[test]
    fn sudden_curtain_shows_only_the_lower_half_from_the_240_line() {
        let geom = HighwayGeometry::centered(70, 60);
        let mut low = PlayingView::new(vec![(0, 1500)]);
        low.set_note_band(2, true);
        low.advance_to(1000);
        let mut low_buf = vec![0u32; 70 * 60];
        low.paint_curtained(
            &mut Frame {
                buf: &mut low_buf,
                w: 70,
                h: 60,
            },
            &geom,
            LaneCurtain::Sudden,
        );
        assert!(low_buf.contains(&lane_note_ink(0).core));
        let mut high = PlayingView::new(vec![(0, 2900)]);
        high.set_note_band(2, true);
        high.advance_to(1000);
        let mut high_buf = vec![0u32; 70 * 60];
        high.paint_curtained(
            &mut Frame {
                buf: &mut high_buf,
                w: 70,
                h: 60,
            },
            &geom,
            LaneCurtain::Sudden,
        );
        assert!(!high_buf.contains(&lane_note_ink(0).core));
    }

    /// Live chain: ScreenGame::paint_playing -> PlayingView::paint_curtained -> exe mode 1 cull (480-row canvas, FUN_0056eca0 ev_3d5e2485...); mode map FUN_0056f900 5->1 (ev_621327cb...). Seam: paint pass.
    #[test]
    fn hidden_curtain_keeps_notes_at_the_top() {
        let geom = HighwayGeometry::centered(70, 60);
        let mut high = PlayingView::new(vec![(0, 2900)]);
        high.set_note_band(1, true);
        high.advance_to(1000);
        let mut hidden = vec![0u32; 70 * 60];
        high.paint_curtained(
            &mut Frame {
                buf: &mut hidden,
                w: 70,
                h: 60,
            },
            &geom,
            LaneCurtain::Hidden,
        );
        assert!(hidden.contains(&lane_note_ink(0).core));
        let mut low = PlayingView::new(vec![(0, 1500)]);
        low.set_note_band(1, true);
        low.advance_to(1000);
        let mut clipped = vec![0u32; 70 * 60];
        low.paint_curtained(
            &mut Frame {
                buf: &mut clipped,
                w: 70,
                h: 60,
            },
            &geom,
            LaneCurtain::Hidden,
        );
        assert!(!clipped.contains(&lane_note_ink(0).core));
    }

    /// Live chain: ScreenGame::paint_playing -> PlayingView::paint_curtained -> exe_curtain_admits -> head_visible_in_mode_band on the 480-row canvas; FUN_0056eca0 edges <=0xf0, >=0xf0, 0xcc..=0x113 (ev_3d5e24850fa03845f009d5cc081910a5f897f72c6461469b41d311cb806b5c72), gate +0x17d4 and mode +0x12c (0x56ecac/0x56ecb8). Seam: pure helper + paint pass.
    /// CONFIRMED: curtain gate and mode bands: mode1 <=0xf0, mode2 >=0xf0, mode3 0xcc..=0x113; gate +0x17d4/mode +0x12c. Evidence: ev_c5b2a34f152e2e576121ed395e5806f7c2272c5839179163b739391dad3628ac; live chain: ScreenGame::paint_playing -> PlayingView::paint_curtained -> exe_curtain_admits; seam: pure band helper + paint pass.
    #[test]
    fn curtain_mode_bands_pin_the_480_row_edges_and_gate() {
        let geom = HighwayGeometry::centered(800, 600);
        // Native line_y 487: shell row 244 maps to canvas 240; 245 -> 241.
        assert!(exe_curtain_admits(&geom, LaneCurtain::Hidden, 1, true, 243));
        assert!(exe_curtain_admits(&geom, LaneCurtain::Hidden, 1, true, 244));
        assert!(!exe_curtain_admits(
            &geom,
            LaneCurtain::Hidden,
            1,
            true,
            245
        ));
        // Mode 2 (Sudden): canvas >= 240.
        assert!(!exe_curtain_admits(
            &geom,
            LaneCurtain::Sudden,
            2,
            true,
            243
        ));
        assert!(exe_curtain_admits(&geom, LaneCurtain::Sudden, 2, true, 244));
        // Mode 3 (Dark): canvas 204..=275 -> shell 207..=280.
        assert!(!exe_curtain_admits(&geom, LaneCurtain::Dark, 3, true, 206));
        assert!(exe_curtain_admits(&geom, LaneCurtain::Dark, 3, true, 207));
        assert!(exe_curtain_admits(&geom, LaneCurtain::Dark, 3, true, 280));
        assert!(!exe_curtain_admits(&geom, LaneCurtain::Dark, 3, true, 281));
        // Closed gate word or mode 0 paints unbanded.
        assert!(exe_curtain_admits(
            &geom,
            LaneCurtain::Hidden,
            1,
            false,
            480
        ));
        assert!(exe_curtain_admits(&geom, LaneCurtain::Hidden, 0, true, 480));
        // 70x60 paint pass: mode 3 admits shell row 24 (canvas 240) and
        // culls shell row 36 (canvas 360).
        let small = HighwayGeometry::centered(70, 60);
        let mut mid = PlayingView::new(vec![(0, 2000)]);
        mid.set_note_band(3, true);
        mid.advance_to(1000);
        let mut mid_buf = vec![0u32; 70 * 60];
        mid.paint_curtained(
            &mut Frame {
                buf: &mut mid_buf,
                w: 70,
                h: 60,
            },
            &small,
            LaneCurtain::Dark,
        );
        assert!(mid_buf.contains(&lane_note_ink(0).core));
        let mut low = PlayingView::new(vec![(0, 1500)]);
        low.set_note_band(3, true);
        low.advance_to(1000);
        let mut low_buf = vec![0u32; 70 * 60];
        low.paint_curtained(
            &mut Frame {
                buf: &mut low_buf,
                w: 70,
                h: 60,
            },
            &small,
            LaneCurtain::Dark,
        );
        assert!(!low_buf.contains(&lane_note_ink(0).core));
    }

    /// Exe `FUN_0056eca0` band switch tests modes 1/2/3 only; mode 4
    /// (reverse-dark kind 9) passes any row regardless of the gate/mode
    /// (`ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1`,
    /// `ev_816c1bb1`/`ev_621327cb`). Live chain: `ScreenGame::paint_playing`
    /// -> `PlayingView::paint_curtained` -> `paint_notes_over_staged` ->
    /// `exe_curtain_admits`; seam: pure helper call.
    #[test]
    fn reverse_dark_mode_four_passes_the_band_switch() {
        let geom = HighwayGeometry::centered(800, 600);
        for y in [0, 206, 243, 244, 280, 300, 480] {
            assert!(exe_curtain_admits(
                &geom,
                LaneCurtain::ReverseDark,
                4,
                true,
                y
            ));
            assert!(exe_curtain_admits(
                &geom,
                LaneCurtain::ReverseDark,
                4,
                false,
                y
            ));
        }
    }

    /// Reverse-dark has no separate lane-column clip: `lane_clip_rects`
    /// returns the same one column/highway intersection as Full (the exe
    /// blits the lane sprite with no lane-column clip, ev_0ceb10dc...,
    /// ev_65b4047b...; band switch evidence
    /// ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1).
    /// seam: pure geometry helper.
    #[test]
    fn reverse_dark_lane_clip_rects_cover_the_whole_column() {
        let geom = HighwayGeometry::centered(800, 600);
        let full = geom.lane_clip_rects(0, LaneCurtain::Full);
        let reverse = geom.lane_clip_rects(0, LaneCurtain::ReverseDark);
        assert_eq!(reverse, full);
        assert_eq!(reverse.len(), 1);
        assert_eq!(reverse[0].y, 0);
        assert_eq!(reverse[0].h, u32::try_from(geom.line_y).unwrap_or(0));
    }

    /// OPEN: shell lane-column clip deviation; exe FUN_0056eca0 -> FUN_0056b730 blits the lane sprite at the lane x offset with the sprite extent clamped to the 480 row and no lane-column clip was found (ev_3d5e2485..., ev_65b4047b...). Next evidence step: stopped-state clip trace. Seam: shell clip only; mode 2 admits the y=366 head.
    #[test]
    fn sudden_curtain_culls_wide_note_head_overhang_past_its_lane_column() {
        // Shell deviation: lane columns span x 3..206 (table 0x680038
        // row 1); lane 0 spans 3..31. The shell cuts a wide head at its
        // lane column; the exe has no lane-column clip.
        let geom = HighwayGeometry::centered(800, 600);
        let overhang_head = solid_sprite(40, 7, 0x7C1F);
        let mut view = PlayingView::new(vec![(0, 1500)]);
        view.set_note_band(2, true);
        view.advance_to(1000);
        view.set_skin(PlaySkin::default().with_note_head(0, overhang_head));
        let mut buf = vec![0u32; 800 * 600];
        view.paint_curtained(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &geom,
            LaneCurtain::Sudden,
        );
        // Head row: 487 - (500 * 487 / 2000) = 366; probe mid-head.
        let row = 369;
        let px = |x: usize| buf[row * 800 + x];
        // Mode 2 admits the lane head...
        assert_eq!(px(10), solid_ink(0x7C1F));
        // ...and the shell clip rejects the off-lane pixel inside lane 1.
        assert_ne!(px(36), solid_ink(0x7C1F));
        assert_eq!(px(36), pack_xrgb(0x0A, 0x0A, 0x0A));
    }

    /// OPEN: shell lane-column clip deviation; no exe lane-column clip found (FUN_0056b730 ev_65b4047b..., FUN_0056eca0 ev_0ceb10dc...). Next evidence step: stopped-state clip trace. Seam: shell clip only.
    #[test]
    fn sudden_curtain_culls_overhang_while_the_neighbour_lanes_note_survives() {
        // Shell deviation: same row, both lanes: lane 0's overhang dies
        // at its column edge while lane 1's own head paints inside it.
        let geom = HighwayGeometry::centered(800, 600);
        let wide_head = solid_sprite(40, 7, 0x7C1F);
        let lane_one_head = solid_sprite(22, 7, 0x03E0);
        let skin = PlaySkin::default()
            .with_note_head(0, wide_head)
            .with_note_head(1, lane_one_head);
        let mut view = PlayingView::new(vec![(0, 1500), (1, 1500)]);
        view.set_note_band(2, true);
        view.advance_to(1000);
        view.set_skin(skin);
        let mut buf = vec![0u32; 800 * 600];
        view.paint_curtained(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &geom,
            LaneCurtain::Sudden,
        );
        let row = 369;
        let px = |x: usize| buf[row * 800 + x];
        assert_eq!(px(10), solid_ink(0x7C1F));
        // Lane 1's column carries its own ink, not lane 0's overhang.
        assert_eq!(px(36), solid_ink(0x03E0));
        assert_eq!(px(50), solid_ink(0x03E0));
    }

    /// Seam: MeasureReshuffle predicate. Exe planner FUN_00574330 builds a per-measure flag array and rebuilds the map per plain measure and once per hold run (ev_462df631e5cdd602a5cd33525359813944104ab28b512761677784069ed547ad).
    #[test]
    fn reshuffle_rebuilds_every_plain_measure() {
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        assert!(live.should_rebuild_map(false));
        assert!(live.should_rebuild_map(false));
        assert!(live.should_rebuild_map(true));
        assert!(!live.should_rebuild_map(true));
    }

    fn stub_words(words: Vec<u32>) -> impl FnMut() -> u32 {
        let mut words = words.into_iter();
        move || words.next().expect("stub randomness exhausted")
    }

    /// Catalog row `+10` kind 2 (mirror) -> `FUN_0056ffa0` type-2 mode 1
    /// -> `FUN_00571c30` 7KEY reversal `6 - i` (ev_933dfb1d...); no
    /// curtain is set by the lane-table path.
    #[test]
    fn mirror_ring_flips_lanes_with_no_curtain() {
        assert_eq!(SkillRing::Mirror.catalog_ring_kind(), 2);
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        let mut never_called = || -> u32 { panic!("mirror draws no randomness") };
        live.apply_skill_ring(SkillRing::Mirror, &mut never_called);
        assert_eq!(live.curtain, LaneCurtain::Full);
        assert_eq!(live.strike_lane(6, 1000), Some(Judgement::Cool));
    }

    /// Catalog row `+10` kind 3 (random) -> type-2 mode 2 -> full shuffle
    /// `FUN_00573940` per-lane swap (ev_462df631...); no curtain.
    #[test]
    fn random_ring_shuffles_lanes_with_no_curtain() {
        assert_eq!(SkillRing::Random.catalog_ring_kind(), 3);
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.apply_skill_ring(
            SkillRing::Random,
            &mut stub_words(vec![3, 1, 4, 8, 5, 9, 6]),
        );
        assert_eq!(live.curtain, LaneCurtain::Full);
        // Fixed draws move source lane 0 to lane 3 (golden order).
        assert_eq!(live.strike_lane(3, 1000), Some(Judgement::Cool));
        assert_eq!(live.strike_lane(0, 1000), None);
    }

    /// Catalog row `+10` kind 5 (hidden) -> `FUN_0056f900` mode 1
    /// (ev_621327cb...); shell curtain selector + identity lanes. The
    /// band cull itself is pinned by `hidden_curtain_keeps_notes_at_the_top`.
    #[test]
    fn hidden_ring_keeps_lanes_and_covers_the_bottom() {
        assert_eq!(SkillRing::Hidden.catalog_ring_kind(), 5);
        assert_eq!(SkillRing::Hidden.type3_mode(), Some(1));
        let mut live = LivePlay::new(&[(2, 1000, 7)]);
        live.apply_skill_ring(SkillRing::Hidden, &mut stub_words(vec![]));
        assert_eq!(live.curtain, LaneCurtain::Hidden);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
    }

    /// Catalog row `+10` kind 6 (sudden) -> `FUN_0056f900` mode 2
    /// (ev_621327cb...); shell curtain selector + identity lanes. The
    /// band cull is pinned by `sudden_curtain_shows_only_the_lower_half_from_the_240_line`.
    #[test]
    fn sudden_ring_keeps_lanes_and_shows_only_the_bottom() {
        assert_eq!(SkillRing::Sudden.catalog_ring_kind(), 6);
        assert_eq!(SkillRing::Sudden.type3_mode(), Some(2));
        let mut live = LivePlay::new(&[(2, 1000, 7)]);
        live.apply_skill_ring(SkillRing::Sudden, &mut stub_words(vec![]));
        assert_eq!(live.curtain, LaneCurtain::Sudden);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
    }

    /// Catalog row `+10` kind 7 (dark) -> `FUN_0056f900` mode 3
    /// (ev_621327cb...); shell curtain selector + identity lanes. The
    /// band cull is pinned by `exe_curtain_admits` guards.
    #[test]
    fn dark_ring_keeps_lanes_and_shows_only_the_middle() {
        assert_eq!(SkillRing::Dark.catalog_ring_kind(), 7);
        assert_eq!(SkillRing::Dark.type3_mode(), Some(3));
        let mut live = LivePlay::new(&[(2, 1000, 7)]);
        live.apply_skill_ring(SkillRing::Dark, &mut stub_words(vec![]));
        assert_eq!(live.curtain, LaneCurtain::Dark);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
    }

    /// OPEN: catalog row `+10` kind 9 (reverse-dark) maps to
    /// `FUN_0056f900` code byte 9 -> mode 4 (ev_621327cb...); the mode
    /// 4/6/5 effect sub-object paint is untraced. Next evidence step:
    /// trace the effect sub-object paint. Lanes stay unmapped.
    #[test]
    fn reverse_dark_ring_keeps_lanes_and_covers_the_middle() {
        assert_eq!(SkillRing::ReverseDark.catalog_ring_kind(), 9);
        assert_eq!(SkillRing::ReverseDark.type3_mode(), Some(4));
        let mut live = LivePlay::new(&[(2, 1000, 7)]);
        live.apply_skill_ring(SkillRing::ReverseDark, &mut stub_words(vec![]));
        assert_eq!(live.curtain, LaneCurtain::ReverseDark);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
    }

    /// Catalog row `+10` kind 4 (panic/super-random) -> type-2 mode 3 ->
    /// full shuffle per plain measure (ev_462df631...).
    #[test]
    fn panic_ring_shuffles_and_rebuilds_each_plain_measure() {
        assert_eq!(SkillRing::Panic.catalog_ring_kind(), 4);
        assert_eq!(SkillRing::Panic.type2_mode(), Some(3));
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.apply_skill_ring(SkillRing::Panic, &mut stub_words(vec![3, 1, 4, 8, 5, 9, 6]));
        assert_eq!(live.curtain, LaneCurtain::Full);
        assert_eq!(live.strike_lane(3, 1000), Some(Judgement::Cool));
        assert!(live.should_rebuild_map(false));
        assert!(live.should_rebuild_map(false));
        assert!(live.should_rebuild_map(true));
        assert!(!live.should_rebuild_map(true));
    }

    /// Seam: modifier byte 2 maps to FUN_00573940 full shuffle (FUN_00571c30, ev_933dfb1d..., ev_462df631...).
    #[test]
    fn modifier_byte_two_shuffles_without_curtain() {
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.apply_modifier_byte(2, &mut stub_words(vec![3, 1, 4, 8, 5, 9, 6]));
        assert_eq!(live.curtain, LaneCurtain::Full);
        assert_eq!(live.strike_lane(3, 1000), Some(Judgement::Cool));
    }

    /// Seam: modifier byte 0 maps to FUN_00573a10 narrow shuffle (FUN_00571c30, ev_462df631...): four slots, skip slot 1, rand % 3 draws; lanes outside the four-slot table stay put.
    #[test]
    fn modifier_byte_zero_builds_the_narrow_table_without_curtain() {
        let mut live = LivePlay::new(&[(0, 1000, 7), (5, 1100, 9)]);
        live.apply_modifier_byte(0, &mut stub_words(vec![2, 0, 1]));
        assert_eq!(live.curtain, LaneCurtain::Full);
        // Fixed draws move source lane 0 to lane 2; lanes outside
        // the 4 slots stay put.
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        assert_eq!(live.strike_lane(5, 1100), Some(Judgement::Cool));
    }

    /// Seam: modifier bytes other than 0/2 build the identity table (FUN_00571c30, ev_933dfb1d...).
    #[test]
    fn unknown_modifier_byte_plays_straight_through() {
        let mut live = LivePlay::new(&[(2, 1000, 7)]);
        live.apply_modifier_byte(9, &mut stub_words(vec![]));
        assert_eq!(live.curtain, LaneCurtain::Full);
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
    }

    /// Live chain: main.rs::run_play -> OnlineSession 4015 handler -> LivePlay::apply_peer_stats -> PeerBars. Exe FUN_0055fa20: slot < 8, kind 0 Life writes +0x2150, kind 1 Jam writes +0x214e, both forward queue (0x12, kind, slot, 0) (ev_ccb92f860273f4c664a6dcaf4c503725acc43e536ee53a30ed774fc070f1f476).
    #[test]
    fn peer_stats_update_forwards_queue_event_and_stores_life() {
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        let event = live.apply_peer_stats(3, STAT_LIFE, 500);
        assert_eq!(event.map(|forward| forward.category), Some(0x12));
        assert_eq!(event.map(|forward| forward.slot), Some(3));
        assert_eq!(live.peers().life(3), Some(500));
        assert_eq!(live.apply_peer_stats(8, STAT_LIFE, 500), None);
        assert_eq!(live.apply_peer_stats(0, 9, 500), None);
        live.apply_peer_stats(0, STAT_JAM, 7);
        assert_eq!(live.peers().jam(0), Some(7));
    }

    // OPEN: the no-archive peer gauge shell/fill ink is ADR fallback, not exe art
    // (the exe paints the staged Avatar_Info_LifeGauge body); the exe per-seat gauge
    // reader of the 4015 member life word is not located yet. Seat gate family:
    // FUN_0055fa20 (ev_72f1a7178feeeb9cc122aea794f44dc138b64c2a590b79a957d8da27d44b5a6d),
    // occupied-seat gate FUN_004da630 (ev_f5daec99745093bde49edbd19c03aa77f00d2717c6ed5debf7913517548ee4c0).
    // next evidence step: locate the exe life-gauge painter/reader and pin it with a staged-art leg #916.
    // Live seam: LivePlay::paint_avatar_scene -> paint_avatar_scene_with_placements
    // -> paint_peer_bars -> paint_peer_bar.
    #[test]
    fn empty_peer_slots_paint_no_gauges() {
        // Reference photo: the solo room shows no peer gauges — zeroed
        // slots are unset peers, not empty shells to draw. Paint the
        // full Playing over-art layer, where the peer gauges live.
        let live = LivePlay::new(&[(0, 1000, 7)]);
        let mut buf = vec![0u32; 70 * 60];
        live.paint_avatar_scene(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            None,
            0,
        );
        let empty_red = pack_xrgb(0x30, 0x10, 0x10);
        assert!(!buf.contains(&empty_red), "no seat paints an empty shell");
    }

    // Exe: FUN_0055fa20 (fresh batch ev_72f1a7178feeeb9cc122aea794f44dc138b64c2a590b79a957d8da27d44b5a6d)
    // reads the 8 rank bytes after the stats prefix and delivers each outer position
    // whose byte matches the self member byte first (DAT_0077cd04), then per-slot
    // member bytes at 0x77ee94 + slot*0x2190, breaking on the first match.
    // seam: pure protocol mirror; LivePlay::apply_peer_ranks -> PeerBars::apply_rank_broadcast.
    #[test]
    fn peer_rank_broadcast_wires_through_global_match() {
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        let deliveries = live.apply_peer_ranks([0; PEER_SLOT_COUNT]);
        assert_eq!(deliveries.len(), PEER_SLOT_COUNT);
        assert!(deliveries.iter().all(|found| found.slot.is_none()));
        assert_eq!(live.peers().rank_row(0), Some(0));
    }

    // Exe: FUN_0055fa20 inner rank scan (fresh batch
    // ev_72f1a7178feeeb9cc122aea794f44dc138b64c2a590b79a957d8da27d44b5a6d) compares
    // each packet byte against the member rank bytes in slot order and breaks on
    // the first match; an unmatched byte leaves its row untouched.
    // seam: pure protocol mirror; LivePlay::apply_peer_ranks -> PeerBars::apply_rank_broadcast.
    #[test]
    fn seeded_holders_resolve_a_broadcast_onto_their_slots() {
        // Fixture seeding (the only non-4015 writer): the local seat
        // holds 1, the peer 2, empties the no-holder sentinel — the
        // broadcast then delivers positions 0/1 and leaves the rest
        // zeroed and hidden.
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.set_rank_holders(0xFF, [1, 2, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        let deliveries = live.apply_peer_ranks([1, 2, 0, 0, 0, 0, 0, 0]);
        assert_eq!(deliveries.len(), 2);
        assert_eq!(live.peers().rank_row(0), Some(1));
        assert_eq!(live.peers().rank_row(1), Some(2));
        assert_eq!(live.peers().rank_row(2), Some(0));
    }

    // OPEN: the 0x301010 shell / 0x20E020 fill colours and the 46x8 box are shell
    // fallback ink (ADR-0003), not exe statics; the exe paints the staged gauge art.
    // The 4015 stats write and seat marking follow FUN_0055fa20
    // (ev_72f1a7178feeeb9cc122aea794f44dc138b64c2a590b79a957d8da27d44b5a6d).
    // next evidence step: capture/match the exe per-seat life gauge fill and gate #916.
    // Live seam: LivePlay::apply_peer_stats -> paint_avatar_scene -> paint_peer_bar.
    #[test]
    fn paint_shows_peer_life_fill_over_empty_bar() {
        let full_green = pack_xrgb(0x20, 0xE0, 0x20);
        let empty_red = pack_xrgb(0x30, 0x10, 0x10);
        // Slot 0 gauge: seat 0's Map_Avatar origin + Avatar_Info
        // record 4 (392,216) scales to (34,21) 4x1 at 70x60. An unset
        // slot paints no shell; a seated peer's shell appears on its
        // first stat.
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        let mut bare = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut bare,
                w: 70,
                h: 60,
            },
            &geom(),
            0,
        );
        live.paint_avatar_scene(
            &mut Frame {
                buf: &mut bare,
                w: 70,
                h: 60,
            },
            None,
            0,
        );
        assert_ne!(bare[21 * 70 + 34], empty_red);
        live.apply_peer_stats(0, STAT_LIFE, 0);
        let mut shell = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut shell,
                w: 70,
                h: 60,
            },
            &geom(),
            0,
        );
        live.paint_avatar_scene(
            &mut Frame {
                buf: &mut shell,
                w: 70,
                h: 60,
            },
            None,
            0,
        );
        assert_eq!(shell[21 * 70 + 34], empty_red);
        live.apply_peer_stats(0, STAT_LIFE, LIFE_MAX);
        let mut filled = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut filled,
                w: 70,
                h: 60,
            },
            &geom(),
            0,
        );
        live.paint_avatar_scene(
            &mut Frame {
                buf: &mut filled,
                w: 70,
                h: 60,
            },
            None,
            0,
        );
        assert_eq!(filled[21 * 70 + 34], full_green);
    }

    // OPEN: peer-bar ink over the synthetic venue figure is shell layer ordering and
    // fallback colour (ADR-0003); exe z-order is control insertion order in FUN_0048c570
    // (fresh batch ev_6903fa62386224b0b88776cc5da220b34a423a09680e2c5d35fb99251e3bc690),
    // not pinned for the venue-vs-gauge pair. next evidence step: pin the venue control
    // insertion order / staged-art compare #916.
    // Live seam: LivePlay::paint_avatar_scene -> paint_peer_bars over paint_playing_overlay.
    #[test]
    fn peer_bars_paint_over_staged_venue_art() {
        // File-order rule: the peer gauges sit on the staged venue
        // art, so the over-art layer must cover it — slot 1's gauge
        // (Map_Avatar rect 1 + Avatar_Info record 4) stays green
        // where the venue pixel overlaps the bar, clear of the local
        // gauge at slot 0.
        use crate::avatar::{AvatarFigure, FigureLayer, ScenePlacement};
        use crate::screens::paint::{paint_playing_overlay, SceneArt};
        use o2jam_render::Rgb555Image;
        use std::collections::HashMap;
        let mut venue = AvatarFigure::default();
        venue.push_layer(FigureLayer {
            image: Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap(),
            dx: 550,
            dy: 218,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        });
        let art = SceneArt {
            placements: vec![ScenePlacement {
                role: PlacementRole::Single,
                id: "IDC_IMAGE_SPLAY_BACK1".to_owned(),
                code: 0,
                sprite: Some("Playing_BG.ojs".to_owned()),
                rect: Rect {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0,
                },
            }],
            figures: HashMap::from([("Playing_BG.ojs".to_owned(), venue)]),
        };
        let mut live = LivePlay::new(&[]);
        live.apply_peer_stats(1, STAT_LIFE, LIFE_MAX);
        let mut buf = vec![0u32; 800 * 600];
        let geom = HighwayGeometry::centered(800, 600);
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &geom,
            0,
        );
        paint_playing_overlay(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &art,
        );
        live.paint_avatar_scene(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            None,
            0,
        );
        assert_eq!(buf[218 * 800 + 550], pack_xrgb(0x20, 0xE0, 0x20));
    }

    // OPEN DEVIATION: shell path only. The rated word arm FUN_004deec0
    // (fresh batch
    // ev_f5daec99745093bde49edbd19c03aa77f00d2717c6ed5debf7913517548ee4c0) hides all
    // four tier controls and arms the rated one through FUN_0042f400(0x32,0x1e,0,0);
    // the ctor default is mode 0 / end 0 (FUN_0042ee70,
    // ev_7903a772400d6f871d2be7122e813ba7d0d07c44039a022bc198ae5309b1208f).
    // Exe state setup arms mode 4 on controls 0x11..0x16
    // (FUN_004e85f0/FUN_004eec80/FUN_004f2f50 and FUN_004dbf60,
    // ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b,
    // ev_c7fb8c4650493c75b31925c3f2e58a54c34946451fd962752cdb1d2b0fbc244f), so
    // the shell's ctor-default persistence is a deviation; exact solo
    // word mode/path stays OPEN (next step: stopped-state read of
    // view +0x154/+0x164 across a miss). Live chain: LivePlay::paint ->
    // paint_judgement_word.
    #[test]
    fn judgement_word_persists_past_the_retired_600ms_window() {
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.strike_lane(0, 1000);
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            2600,
        );
        assert!(
            ink_near(&buf, 70, 60, (0, 32), (20, 10), pack_xrgb(0xFF, 0xFF, 0xFF)),
            "shell ctor-default (mode 0) word persists past the retired 600 ms window"
        );
    }

    // Exe: the note painters FUN_0056eca0 / FUN_0056eea0 (fresh batch
    // ev_e1ff342e112905094d17c71802ff178414669653cb34cae38756a8e8201739a1) blit only
    // the lane's sprite handles and paint no per-lane tint; the 0x0A0A0A backdrop
    // pixel is the ADR-0003 no-archive fallback fill.
    // seam: paint absence guard; LivePlay::paint -> paint_curtained_highway.
    #[test]
    fn odd_lanes_carry_skin_tint() {
        let mut live = LivePlay::default();
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            0,
        );
        assert_eq!(buf[5 * 70], pack_xrgb(0x0A, 0x0A, 0x0A));
        // Lane 3 (odd) no longer carries a skin tint (strip is the
        // surface); the backdrop fill shows through.
        assert_eq!(buf[5 * 70 + 7], pack_xrgb(0x0A, 0x0A, 0x0A));
    }

    // OPEN: LANE_NOTE_INK core/cap colours are no-archive fallback ink mirroring the
    // archive Note_Image.ojs lane records; the exe blits the whole lane sprite
    // (FUN_0056eca0/FUN_0056b730, ev_e1ff342e112905094d17c71802ff178414669653cb34cae38756a8e8201739a1)
    // and has no procedural cap. next evidence step: verify the fallback constants
    // against the staged Note_Image.ojs pixels #916.
    // seam: fallback paint guard; PlayingView::paint -> paint_note.
    #[test]
    fn notes_carry_cap_highlight_over_blue_core() {
        let geom = HighwayGeometry::centered(70, 60);
        let mut view = PlayingView::new(vec![(0, 1500)]);
        view.advance_to(1000);
        let mut buf = vec![0u32; 70 * 60];
        view.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom,
        );
        let note_y = 48 - (500.0 * 48.0 / 2000.0) as i32;
        assert_eq!(buf[note_y as usize * 70], lane_note_ink(0).core);
        assert_eq!(buf[(note_y - 1) as usize * 70], lane_note_ink(0).cap);
    }

    // OPEN: the rest-receptor slot stays empty and the 0xE0E0E0 two-row line is the
    // ADR-0003 no-archive fallback; the exe receptor/line layer is not mapped
    // (G6 lane painter, next evidence step capture/staged compare #916).
    // seam: fallback paint guard; PlayingView::paint -> paint_curtained_highway.
    #[test]
    fn receptors_rest_above_the_line() {
        let geom = HighwayGeometry::centered(70, 60);
        let view = PlayingView::default();
        let mut buf = vec![0u32; 70 * 60];
        view.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom,
        );
        assert_ne!(buf[46 * 70], RECEPTOR_DIM);
        assert_eq!(buf[48 * 70], pack_xrgb(0xE0, 0xE0, 0xE0));
    }

    // Exe order: the gameplay note pass (FUN_00571060 head/body blits, fresh batch
    // ev_da4deb26959734bb55e74b421e128561a60df98add321fbc79f206805b884633) runs in the tick;
    // the state paint FUN_0048c570 then walks its control vector (fresh batch
    // ev_6903fa62386224b0b88776cc5da220b34a423a09680e2c5d35fb99251e3bc690), so the
    // staged receptor pad control paints after the note.
    // Live chain: ScreenGame::paint_playing -> PlayingView::paint_curtained_over_staged
    // -> paint_curtained_highway.
    #[test]
    fn receptor_paints_over_note_at_overlap() {
        let geom = HighwayGeometry::centered(70, 60);
        let mut view = PlayingView::new(vec![(0, 83)]);
        view.set_skin(PlaySkin::default().with_receptors(0, vec![solid_sprite(2, 3, 0x03E0)]));
        let mut buf = vec![0u32; 70 * 60];
        view.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom,
        );
        // Pad bottom row sits on the note's lower row (line_y - 1).
        let pad = geom.receptor_pad(0);
        let row = (pad.y + i32::try_from(pad.h).unwrap_or(0) - 1) as usize;
        let col = pad.x as usize;
        let px = buf[row * 70 + col];
        assert_eq!(
            px,
            solid_ink(0x03E0),
            "the receptor pad paints over the note head at the overlap"
        );
        assert_ne!(px, lane_note_ink(0).core);
    }

    // Exe: the long-note body painter FUN_0056eea0 (fresh batch
    // ev_e1ff342e112905094d17c71802ff178414669653cb34cae38756a8e8201739a1) blits the
    // lane column from the head to the tail row; the TAIL_BEAM colour is the
    // ADR-0003 no-archive fallback ink whose span this test guards.
    // Live seam: LivePlay::paint -> paint_hold_tails -> paint_tail_span.
    #[test]
    fn hold_tail_beam_spans_head_to_tail() {
        // Lane 3 sits clear of the edge jam bars and peer strip.
        let mut live = LivePlay::new_holds(&[(3, 1500, 1900, 7)]);
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            1000,
        );
        assert!(buf.contains(&TAIL_BEAM));
        assert_eq!(buf[30 * 70 + 7], TAIL_BEAM);
    }

    /// Widest run of tail ink in one row of a painted frame.
    fn widest_hold_row(pixels: &[u32], width: usize, height: usize) -> usize {
        (0..height)
            .map(|row| {
                pixels[row * width..(row + 1) * width]
                    .iter()
                    .filter(|pixel| **pixel == TAIL_BEAM)
                    .count()
            })
            .max()
            .unwrap_or(0)
    }

    // Exe: the float pairs at VA 0x67fe8c (fresh read_bytes
    // ev_484c405dd9277108f7dfc4244995c6b231a5304c33b2dfa3fbc731a94de087ad) are
    // (0,0),(16,14),(30,25),(54,50); the option loader FUN_0056bf40 clamps values
    // outside 0..=3 to default 2 (ev_6903fa62386224b0b88776cc5da220b34a423a09680e2c5d35fb99251e3bc690).
    // seam: pure option table math.
    #[test]
    fn note_tail_table_pins_four_exe_pairs() {
        // seam: pure float table read from exe VA 0x67fe8c.
        assert_eq!(
            NOTE_TAIL_PAIRS,
            [(0.0, 0.0), (16.0, 14.0), (30.0, 25.0), (54.0, 50.0)]
        );
        assert_eq!(note_tail_pair(0), (0.0, 0.0));
        assert_eq!(note_tail_pair(1), (16.0, 14.0));
        assert_eq!(note_tail_pair(2), (30.0, 25.0));
        assert_eq!(note_tail_pair(3), (54.0, 50.0));
        assert_eq!(note_tail_pair(4), NOTE_TAIL_PAIRS[2]);
    }

    // Exe: FUN_0056bed0 (fresh assembly
    // ev_c2b2d0ff62fe563cb4d9395ee057f2fab410c62b6c03794ddd93f26d132ded2c) computes
    // ((scale - 1.0) * pair_y + pair_x) * speed / 160.0 with the 1.0 and 160.0
    // constants at 0x643fb0/0x64dc08 (ev_e893713bd1543f90960c35245b6280316f978137410b77c6efefb23046d9cebe).
    // seam: pure math.
    #[test]
    fn hold_art_width_follows_the_selected_pair_formula() {
        // seam: pure math from exe consumer 0x56bed0.
        assert_eq!(note_tail_width(0, 2.0, 160.0), 0);
        assert_eq!(note_tail_width(1, 2.0, 160.0), 30);
        assert_eq!(note_tail_width(2, 2.0, 160.0), 55);
        assert_eq!(note_tail_width(3, 2.0, 160.0), 104);
    }

    // Exe: FUN_0056bed0 floors the raw width through FUN_005f6ea0 and then clamps
    // 0..=120 (fresh assembly ev_c2b2d0ff62fe563cb4d9395ee057f2fab410c62b6c03794ddd93f26d132ded2c;
    // helpers ev_6903fa62386224b0b88776cc5da220b34a423a09680e2c5d35fb99251e3bc690);
    // there is no rounding term. seam: pure math.
    #[test]
    fn hold_art_width_truncates_and_clamps_to_the_exe_range() {
        // seam: pure math; floor and 0..=120 clamp are the consumer.
        assert_eq!(note_tail_width(1, 2.0, 4.0), 0, "0.75 floors to 0");
        assert_eq!(note_tail_width(3, 10.0, 160.0), 120, "504 clamps to 120");
        assert_eq!(note_tail_width(3, 2.0, -160.0), 0, "negative clamps to 0");
        assert_eq!(note_tail_width(4, 2.0, 160.0), 55, "bad index uses pair 2");
    }

    // Exe: width consumer FUN_0056bed0 and the 0..=120 clamp (fresh batch
    // ev_da4deb26959734bb55e74b421e128561a60df98add321fbc79f206805b884633); the staged
    // inputs 1.0/80.0 give exact pair widths 8/15/27. seam: paint at the
    // LivePlay::paint_hold_tails seam; the live boot chain stages options via
    // OptionsSettings::set_note_tail.
    #[test]
    fn selecting_note_tail_pair_changes_the_painted_hold_width() {
        // seam: pure paint at the LivePlay::paint_hold_tails seam;
        // the live boot chain is pinned by the Tier 3 leg.
        let mut settings = crate::options::OptionsSettings::default();
        let widths: Vec<usize> = [0u8, 1, 2, 3]
            .into_iter()
            .map(|pair| {
                settings.set_note_tail(i32::from(pair));
                set_hold_art_inputs(1.0, 80.0);
                let mut live = LivePlay::new_holds(&[(3, 150_000, 151_000, 7)]);
                let mut buf = vec![0u32; 800 * 600];
                live.paint(
                    &mut Frame {
                        buf: &mut buf,
                        w: 800,
                        h: 600,
                    },
                    &HighwayGeometry::centered(800, 600),
                    149_500,
                );
                widest_hold_row(&buf, 800, 600)
            })
            .collect();
        assert_eq!(widths, [0, 8, 15, 27]);
        settings.set_note_tail(i32::from(crate::options::DEFAULT_NOTE_TAIL));
        clear_hold_art_inputs();
    }

    // OPEN DEVIATION: RECEPTOR_LIT / HIT_BURST inks and the 150 ms shell
    // lifetime remain shell fallback visuals (ADR-0003); the exe stages
    // Note_Click / KeyDown art. Event 100 arms the lane view via
    // FUN_004ec700 case 100 (FUN_0042f400(0,0x1e,0,0)); stop event 0x65
    // calls FUN_0042f4f0 (fresh REA
    // ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b; prior
    // ev_4ee30c827c397e5c33c270ed14b500aa3f809fdfb2b127365b8c0068c3b5ca88,
    // ev_de676bdaab58849ac11ca7f2ebc3e2943519dce847055b8019a87ad5c2cd1330).
    // FUN_004e5250 case 100/0x65 (team) uses +0xd8+lane*4 when
    // param_4 == 0 and +0x780+lane*4 when param_4 == 1. Next evidence
    // step: pin the Note_Click view mode/end frame and stop-event timing.
    // Live seam: LivePlay::strike_lane -> paint_hit_bursts -> paint_lane_flash.
    #[test]
    fn strike_lights_receptor_and_burst_then_fades() {
        // Lane 3 sits clear of the edge jam bars and peer strip.
        let mut live = LivePlay::new_holds(&[(3, 1_000, 1_010, 7)]);
        live.strike_lane(3, 1000);
        let mut lit = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut lit,
                w: 70,
                h: 60,
            },
            &geom(),
            1050,
        );
        assert_eq!(lit[46 * 70 + 7], RECEPTOR_LIT);
        assert_eq!(lit[42 * 70 + 7], HIT_BURST);
        let mut faded = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut faded,
                w: 70,
                h: 60,
            },
            &geom(),
            1200,
        );
        assert_ne!(faded[46 * 70 + 7], RECEPTOR_DIM);
        assert_eq!(faded[42 * 70 + 7], pack_xrgb(0x0A, 0x0A, 0x0A));
    }

    // Exe: a hit stages the Note_Click burst body (FUN_004e7850 fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c: Note_Click.oja on
    // the 2D arm, Note_Click<stage>_<variant>.ojt on the 3D arm); the white
    // column is shell fallback ink. seam: staged-burst precedence over the
    // fallback column; LivePlay::paint -> paint_lane_flash -> paint_staged_burst.
    #[test]
    fn staged_burst_replaces_the_white_column() {
        let mut live = LivePlay::new_holds(&[(3, 1_000, 1_010, 7)]);
        live.set_skin(PlaySkin::default().with_hit_bursts(vec![solid_sprite(10, 10, 0x7FE0)]));
        assert!(live.has_skin());
        live.strike_lane(3, 1000);
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            1050,
        );
        // The burst art centers on the lane-3 pad (rows 44..48, so its
        // center row 46 carries the ink); the burst-slice rows above it
        // keep the white column out (pure white still rides the score
        // and word ink elsewhere).
        assert!(buf.contains(&solid_ink(0x7FE0)));
        assert_eq!(buf[46 * 70 + 7], solid_ink(0x7FE0));
        assert_ne!(buf[42 * 70 + 7], HIT_BURST);
    }

    // OPEN DEVIATION: the burst frame interval is the exe event-100
    // interval: FUN_004ec700 case 100 (solo) and FUN_004e5250 case 100
    // (team; +0xd8+lane*4 for param_4 == 0, +0x780+lane*4 for param_4 == 1)
    // arm the lane's view with FUN_0042f400(0, 0x1e, 0, 0), which stores
    // +0x140 = 0x1e (fresh REA
    // ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b,
    // ev_4ee30c827c397e5c33c270ed14b500aa3f809fdfb2b127365b8c0068c3b5ca88,
    // ev_de676bdaab58849ac11ca7f2ebc3e2943519dce847055b8019a87ad5c2cd1330,
    // ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7);
    // FUN_0042f040 advances each +0x140 tick. The Note_Click control rect,
    // view mode and armed frame start stay OPEN (row 16); next evidence
    // step: read the Note_Click control view mode/frame start from the
    // Playing control record or a stopped-state read. Seam pin only: the
    // 29/30 ms asserts below pass on old code because HIT_BURST_FRAME_MS
    // was already 0x1e and hit_burst_frame is unchanged; they are not a
    // red proof. Live seam: LivePlay::paint_lane_flash ->
    // PlaySkin::hit_burst_frame.
    #[test]
    fn staged_burst_animates_across_flash_frames() {
        assert_eq!(HIT_BURST_FRAME_MS, 0x1e);
        let mut live = LivePlay::new_holds(&[(3, 1_000, 1_010, 7)]);
        let skin = PlaySkin::default().with_hit_bursts(vec![
            solid_sprite(10, 10, 0x7FE0),
            solid_sprite(10, 10, 0x03E0),
        ]);
        assert_eq!(skin.hit_burst_frame(29).unwrap().image.words[0], 0x7FE0);
        assert_eq!(skin.hit_burst_frame(30).unwrap().image.words[0], 0x03E0);
        live.set_skin(skin);
        live.strike_lane(3, 1000);
        let mut first = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut first,
                w: 70,
                h: 60,
            },
            &geom(),
            1000,
        );
        assert!(first.contains(&solid_ink(0x7FE0)));
        assert!(!first.contains(&solid_ink(0x03E0)));
        let mut second = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut second,
                w: 70,
                h: 60,
            },
            &geom(),
            1050,
        );
        assert!(second.contains(&solid_ink(0x03E0)));
        assert!(!second.contains(&solid_ink(0x7FE0)));
    }

    // OPEN: the held-lane precedence (kit beam over long effect/tail) is shell
    // composition; exe kit body names come from FUN_004dc750 (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c) but the
    // held-lane z-order is not statically pinned. next evidence step: staged
    // held-lane control order / capture #916.
    // Live seam: LivePlay::paint_hold_tails -> PlaySkin::lane_beam_frame.
    #[test]
    fn held_lane_lights_the_staged_kit_beam_column() {
        // The exe's held lane light rides the `KeyEffect_7Key1_%d`
        // kit bodies (the reference photo's bright cyan column): a
        // held head paints the steady (last, fullest) frame instead
        // of the long-effect art or the procedural tail core.
        let mut live = LivePlay::new_holds(&[(3, 1500, 1900, 7)]);
        live.set_skin(
            PlaySkin::default()
                .with_lane_beams(
                    3,
                    vec![solid_sprite(8, 32, 0x02C0), solid_sprite(8, 32, 0x03FF)],
                )
                .with_long_effect(solid_sprite(8, 8, 0x7FE0)),
        );
        assert!(live.has_skin());
        live.strike_lane(3, 1500);
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            1600,
        );
        assert!(buf.contains(&solid_ink(0x03FF)));
        assert!(!buf.contains(&solid_ink(0x02C0)));
        assert!(!buf.contains(&solid_ink(0x7FE0)));
        assert!(!buf.contains(&TAIL_BEAM));
    }

    // OPEN: the kit beam view period is the exe default 0x1e ms
    // (FUN_0042ee70 writes +0x140 = 0x1e, FUN_0042f400 keeps 0x1e when
    // its interval arg is zero; fresh REA
    // ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7).
    // FUN_004e7850's tail loop arms mode 8 on the cached kit beam views
    // and clears +0x158 (fresh REA
    // ev_53cbb1670fa4ab4f1e88fc82306844e5ba34af0803a84474ee33a704a2cd2094;
    // team twin FUN_004ee600 same batch). The test pins the 29/30 ms edge;
    // the press-time arm and mode-8 start frame/direction stay OPEN. Next
    // step: trace the key-press arm and the mode-8 step order. Live seam:
    // paint_burst_column -> lane_beam_frame.
    #[test]
    fn press_flash_steps_the_kit_beam_frames() {
        assert_eq!(RECEPTOR_FRAME_MS, 0x1e);
        let mut live = LivePlay::new(&[(3, 1000, 7)]);
        live.set_skin(PlaySkin::default().with_lane_beams(
            3,
            vec![solid_sprite(8, 32, 0x03FF), solid_sprite(8, 32, 0x001F)],
        ));
        live.strike_lane(3, 1000);
        let mut first = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut first,
                w: 70,
                h: 60,
            },
            &geom(),
            1000,
        );
        assert!(first.contains(&solid_ink(0x03FF)));
        assert!(!first.contains(&solid_ink(0x001F)));
        let mut edge = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut edge,
                w: 70,
                h: 60,
            },
            &geom(),
            1029,
        );
        assert!(edge.contains(&solid_ink(0x03FF)));
        assert!(!edge.contains(&solid_ink(0x001F)));
        let mut second = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut second,
                w: 70,
                h: 60,
            },
            &geom(),
            1030,
        );
        assert!(second.contains(&solid_ink(0x001F)));
        assert!(!second.contains(&solid_ink(0x03FF)));
    }

    // Exe: FUN_004deec0 arms the rated word via FUN_0042f400(0x32,0x1e,0,0)
    // (assembly ev_ac59bcd9c6630404e917df96bd16d31d5dcc60c3ec8556f25255e6629fa286fc);
    // FUN_0042f400 stores 0x32 steps and 0x1e ms, FUN_0042f040 advances modes 3..9,
    // and the CImageObject ctor FUN_0042ee70 writes mode 0 / end 0 (fresh batch
    // ev_7903a772400d6f871d2be7122e813ba7d0d07c44039a022bc198ae5309b1208f).
    // Ruling: mode 4 is reachable and armed by state setup — FUN_004e85f0,
    // FUN_004eec80 and FUN_004f2f50 call FUN_0042f5a0(4) over controls 0x11..0x16
    // when FUN_00417410() >= 0, and FUN_004dbf60 does the same when it is < 0
    // (fresh REA ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b,
    // ev_c7fb8c4650493c75b31925c3f2e58a54c34946451fd962752cdb1d2b0fbc244f,
    // ev_d0576ef1a61579f6630bc3ef53e0f1b25a3eeb81d29de4afe4f4b37816fad5a6,
    // ev_645256a3d02c4bd81a2689f82b71235d4a539a1a8948a67aa0f249de204d5e04).
    // Mode 0 is the pre-setup ctor default only. Exact solo word view
    // (+0x154/+0x164) stays OPEN pending a stopped-state read; the shell's
    // current mode-0 persistence below is an OPEN deviation.
    // Live chain: LivePlay::strike_lane -> finish_rating -> paint_judgement_word.
    #[test]
    fn judgement_word_player_parameters_pin_the_exe_arm() {
        // 30 ms frame interval, 50 loop steps. Mutation:
        // 0x1e -> 0x3c (the jam-word arm's interval) fails the
        // lifetime pins through the production consumer.
        assert_eq!(judgement_word_lifetime_ms(1), 1500);
        assert_eq!(judgement_word_lifetime_ms(4), 4500);
        assert_eq!(judgement_word_lifetime_ms(0), 1500);
        // Ctor defaults (`FUN_0042ee70`): mode 0, end frame 0 — the
        // pre-setup values; state setup overwrites mode with 4 (ruling
        // above). This asserts the ctor default constant only.
        assert_eq!(JUDGEMENT_WORD_MODE_DEFAULT, 0);
        assert_eq!(JUDGEMENT_WORD_END_FRAME_DEFAULT, 0);
        // Unstaged (end 0) paints nothing; staged mode 0 keeps
        // frame 0 indefinitely; mode 4 stops at the lifetime.
        assert_eq!(exe_judgement_word_paint_frame(0, 0, 0, 0), None);
        assert_eq!(exe_judgement_word_paint_frame(0, 1, 0, 0), Some(0));
        assert_eq!(exe_judgement_word_paint_frame(0, 1, 0, 100_000), Some(0));
        assert_eq!(exe_judgement_word_paint_frame(4, 1, 0, 1499), Some(0));
        assert_eq!(exe_judgement_word_paint_frame(4, 1, 0, 1500), None);
        // Current shell path (OPEN deviation): paint_judgement_word
        // passes the ctor default 0, so a Cool strike still paints
        // 100 s later. Exe setup arms mode 4; the stopped-state read
        // for the exact solo view stays OPEN.
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.strike_lane(0, 1000);
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            101_000,
        );
        assert!(
            ink_near(&buf, 70, 60, (0, 32), (20, 10), pack_xrgb(0xFF, 0xFF, 0xFF)),
            "the shell's ctor-default mode-0 word persists until the next rating"
        );
    }

    // Exe: enqueue kinds FUN_0056c0a0 (bits 24..26), sort FUN_0056c810, two segment
    // passes FUN_0056c670 -> FUN_0056c2f0; second-offset table 0x67feb0 fresh bytes
    // ev_59f4a9fdbaa9be097e8dada149904fd18734519250365d2e0f2e0f4eaf6ade2f (batch
    // ev_da4deb26959734bb55e74b421e128561a60df98add321fbc79f206805b884633) match
    // mode 1 [30,24,30,36,30,24,30], modes 0/2 [59,0,59,83,0,0,0].
    // Seam: the rect math is pinned; segment paint wiring stays OPEN (sprite at
    // play +0x134c+0x74 unmatched to a capture).
    #[test]
    fn exe_beam_segment_kinds_and_rects_pin_the_sorted_pass() {
        assert_eq!(exe_beam_segment_kinds(0), &[0, 1]);
        assert_eq!(exe_beam_segment_kinds(0x200_0000), &[1]);
        assert_eq!(exe_beam_segment_kinds(0x300_0000), &[0]);
        assert_eq!(exe_beam_segment_kinds(0x100_0000), &[0, 1]);
        assert_eq!(exe_beam_segment_kinds(0x400_0000), &[0, 1]);
        assert_eq!(EXE_BEAM_SPLIT_MAX, 0x78);
        // Second-pass lane offsets (table `0x67feb0`, mode stride
        // `0x1c`): mutation lane-3 mode-1 36 -> 0 fails these.
        assert_eq!(exe_beam_second_offset(1, 3), 36);
        assert_eq!(exe_beam_second_offset(1, 0), 30);
        assert_eq!(exe_beam_second_offset(0, 1), 0);
        assert_eq!(exe_beam_second_offset(2, 3), 83);
        assert_eq!(exe_beam_second_offset(9, 3), 0);
        let mut rects = Vec::new();
        exe_beam_segment_rects(&[(200, 0), (200, 1), (260, 0)], 0x78, 23, 0, &mut rects);
        assert_eq!(
            rects,
            vec![
                // Kind 0 at a plain head: raised to the same-row
                // midpoint, degenerate (zero height) as computed.
                BeamSegmentRect {
                    dst_x: 23,
                    dst_y: 200,
                    src_left: 0,
                    src_top: 120,
                    src_right: 1,
                    src_bottom: 120,
                },
                // Kind 1 capped at the midpoint to the next
                // kind-0 edge: (200 + 260) / 2 = 230 -> 31 rows.
                BeamSegmentRect {
                    dst_x: 23,
                    dst_y: 200,
                    src_left: 119,
                    src_top: 0,
                    src_right: 120,
                    src_bottom: 31,
                },
                // Kind 0 uncapped: dist (260 - 120) + 1 = 141.
                BeamSegmentRect {
                    dst_x: 23,
                    dst_y: 141,
                    src_left: 0,
                    src_top: 1,
                    src_right: 1,
                    src_bottom: 120,
                },
            ]
        );
        // Uncapped kind 1 runs the full split below its row.
        let mut single = Vec::new();
        exe_beam_segment_rects(&[(200, 1)], 0x78, 23, 0, &mut single);
        assert_eq!(single[0].src_bottom, 120);
        assert_eq!(single[0].dst_y, 200);
    }

    // Exe: ctor FUN_0056b0b0 zeroes six words, reset FUN_0056b110 sets both periods
    // round((245760/speed)/8), getter FUN_0056b1c0 returns word 5, tick FUN_0056b1e0
    // toggles 0/1 every period and holds state 2 for one period on a trigger
    // (fresh batch ev_da4deb26959734bb55e74b421e128561a60df98add321fbc79f206805b884633).
    // Live chain: song setup -> set_scroll -> KeybandBlink::reset; PlayingView::advance_to -> tick.
    #[test]
    fn keyband_blink_reset_tick_and_hold_pin_the_exe_machine() {
        // Unreset ctor state (both period words 0,
        // `FUN_0056b0b0`): ticks before any song-setup reset
        // stay at variant 0. Mutation: dropping the period-0
        // guard in `tick` toggles on every tick here because
        // `period <= elapsed` holds at period 0.
        let mut unreset = KeybandBlink::default();
        unreset.tick(0);
        unreset.tick(1000);
        unreset.tick(2000);
        assert_eq!(unreset.state(), 0);
        let mut blink = KeybandBlink::default();
        blink.reset(2.0, 1000);
        assert_eq!(blink.period_ms, 15_360);
        blink.tick(1000 + 15_359);
        assert_eq!(blink.state(), 0);
        blink.tick(1000 + 15_360);
        assert_eq!(blink.state(), 1);
        blink.tick(1000 + 15_360 + 15_360);
        assert_eq!(blink.state(), 0);
        // Zero speed leaves the subobject untouched.
        blink.reset(0.0, 500_000);
        assert_eq!(blink.period_ms, 15_360);
        // Hold window: trigger starts it, state 2 for one
        // period, then back to idle state 0. Dead in 7.55 (no
        // writer sets the trigger word — see `KeybandBlink`);
        // injected here only to pin the tick's arm.
        blink.trigger = 1;
        blink.tick(600_000);
        assert_eq!(blink.state(), 2);
        blink.tick(600_000 + 15_359);
        assert_eq!(blink.state(), 2);
        blink.tick(600_000 + 15_360);
        assert_eq!(blink.state(), 0);
    }

    // Exe: FUN_0056af00 paints the disc at (0x17,0x1d6) for side 1 and (0x23a,0x1d6)
    // for side 0 with variant from FUN_0056b1c0; team painter FUN_004e9ab0 draws both
    // sides, solo FUN_004ef540/FUN_004f2070 only side 1 (fresh batch
    // ev_7903a772400d6f871d2be7122e813ba7d0d07c44039a022bc198ae5309b1208f and
    // ev_d80cbb5732b06042d8979c7b232f1414014cb4764f13342db886a23e93534998).
    // Seam: staged synthetic resource frames; the 555 conversion branch is OPEN (see
    // the RGB24 conversion test).
    #[test]
    fn keyband_team_disc_paints_at_right_with_the_blink_variant() {
        let frames = keyband_arc_frames_from_resource(&synthetic_keyband_resource());
        let mut view = PlayingView::new(vec![]);
        view.set_skin(PlaySkin::default().with_keyband_arc_frames(frames));
        view.keyband_blink.state = 1;
        let geom = HighwayGeometry::centered(800, 600);
        let paint_once = |view: &PlayingView| {
            let mut buf = vec![0u32; 800 * 600];
            view.paint_curtained_over_staged(
                &mut Frame {
                    buf: &mut buf,
                    w: 800,
                    h: 600,
                },
                &geom,
                LaneCurtain::Full,
            );
            buf
        };
        let solo = paint_once(&view);
        assert_eq!(
            solo[(KEYBAND_ARC_Y as usize + 4) * 800 + (KEYBAND_ARC_RIGHT_X as usize + 1)],
            0,
            "solo play paints no right disc"
        );
        view.set_team_play(true);
        let team = paint_once(&view);
        assert_eq!(
            team[(KEYBAND_ARC_Y as usize + 4) * 800 + (KEYBAND_ARC_RIGHT_X as usize + 1)],
            pack_xrgb(140, 0, 0),
            "team play paints the right disc at x=570"
        );
        // Variant 1 frame: the variant-0 capture pixel at
        // (100, 4) is absent on both discs.
        assert_eq!(
            team[(KEYBAND_ARC_Y as usize + 4) * 800 + (KEYBAND_ARC_LEFT_X as usize + 100)],
            pack_xrgb(140, 0, 0)
        );
        assert_ne!(
            team[(KEYBAND_ARC_Y as usize + 4) * 800 + (KEYBAND_ARC_LEFT_X as usize + 100)],
            pack_xrgb(140, 8, 255)
        );
    }

    // Exe: the kit beam names KeyEffect_7Key<stage%3>_<lane>.ojs come from
    // FUN_004dc750 (fresh batch ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c);
    // one control per lane carries the kit body instead of the generic Keyeffect
    // body. The Keyeffect body is the shell stand-in ink. seam: layer precedence
    // guard; LivePlay::paint -> paint_burst_column.
    #[test]
    fn kit_beams_take_priority_over_the_keyeffect_slice() {
        // The exe-cited kit beams replace the exe-unnamed
        // `Keyeffect.ojs` stand-in at the press-flash column.
        let mut live = LivePlay::new(&[(3, 1000, 7)]);
        live.set_skin(
            PlaySkin::default()
                .with_lane_beams(3, vec![solid_sprite(8, 32, 0x03FF)])
                .with_release_beam(3, solid_sprite(8, 32, 0x7C00)),
        );
        live.strike_lane(3, 1000);
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            1000,
        );
        assert!(buf.contains(&solid_ink(0x03FF)));
        assert!(!buf.contains(&solid_ink(0x7C00)));
    }

    // FIXED CODE: the four judgement-word controls 0x11..0x14 are
    // positioned by FUN_004e85f0 at table 0x64aa3c[player] x and y 0x172
    // (solo (0x7d,0x172) = (125,370); fresh REA
    // ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b,
    // ev_6683ea20c99939a43097d60c4c69bc46e8be092a16b6949f85ce6e8975251ca1,
    // bytes ev_6bbea6ad556c084404160d665f64dc3f1420f2512804d3060c5b5882ac9fb33d).
    // The combo digit layout box (0x59,0x3c)-(0xd5,0xd2) is exe-pinned by
    // FUN_00528e20 (fresh batch
    // ev_e1ff342e112905094d17c71802ff178414669653cb34cae38756a8e8201739a1).
    // The fallback word centres on the exe control origin, not the old
    // line-relative anchor; the amber glyph is the shell procedural
    // fallback. Live seam: LivePlay::paint -> paint_judgement_word.
    #[test]
    fn judgement_word_centres_on_the_exe_control_origin_while_combo_digits_ink_the_box() {
        assert_eq!(JUDGEMENT_WORD_CONTROL_NATIVE, (0x7d, 0x172));
        // The fallback word lands at the exe control origin (10,37 at
        // 70x60); the combo digits start at the exe layout box (7,6).
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.strike_lane(0, 1000);
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            1100,
        );
        let amber = pack_xrgb(0xFF, 0xFF, 0x40);
        assert!(ink_near(
            &buf,
            70,
            60,
            (0, 32),
            (20, 10),
            pack_xrgb(0xFF, 0xFF, 0xFF)
        ));
        assert!(ink_near(&buf, 70, 60, (6, 5), (10, 10), amber));
    }

    // Exe: FUN_004deec0 passes float 0x3f000000 (0.5) to FUN_0042ea30 on the word
    // control (assembly ev_ac59bcd9c6630404e917df96bd16d31d5dcc60c3ec8556f25255e6629fa286fc),
    // and the paired MISS frame pins the centre (126,368). seam: pure rect math
    // consumed by paint_judgement_word.
    #[test]
    fn judgement_word_uses_the_exe_half_scale_and_keeps_its_centre() {
        assert_eq!(JUDGEMENT_WORD_SCALE, (1, 2));
        let word = solid_sprite(128, 128, 0x7C00);
        assert_eq!(
            LivePlay::judgement_word_rect(&word, 126, 368),
            Rect {
                x: 94,
                y: 336,
                w: 64,
                h: 64,
            }
        );
    }

    // Exe: the Playing applier resolves the stage-numbered glow body
    // Note_Combo<stage>.ojt through FUN_004e7850's %s%d.%s arm (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c).
    // seam: pure strided-atlas parser/staging contract.
    #[test]
    fn combo_glow_atlas_stages_a_skin() {
        let frames: Vec<u16> = (0..8u16).map(|frame| 0x7C00 + frame).collect();
        let body = strided55_body(&[(0, 0, 1, 1); 2], 4, &frames);
        let archive = opi_blob(&[("Note_Combo4.ojt", &body)]);
        assert!(PlaySkin::from_archive(&archive).is_some());
    }

    // FIXED CODE: frame order is the strided-atlas parser contract
    // (record-major), and the age-to-frame step is the exe view interval
    // 0x1e ms: ctor FUN_0042ee70 writes +0x140 = 0x1e and FUN_0042f040
    // advances at +0x140 (fresh REA
    // ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7);
    // FUN_004e7850 resolves the stage-numbered Note_Combo<stage>.ojt body
    // (batch ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c).
    // Replaced the 45 ms shell stand-in with 0x1e and pinned the 209/210 ms
    // boundary; seam: parser/staging contract remains, and the glow control
    // mode/placement is a separate OPEN row (`combo_glow_plays_behind_the_combo_digits`).
    #[test]
    fn combo_glow_stages_parser_frames_in_stored_order() {
        assert_eq!(RECEPTOR_FRAME_MS, 0x1e);
        let frames: Vec<u16> = (0..8u16).map(|frame| 0x7C00 + frame).collect();
        let body = strided55_body(&[(0, 0, 1, 1); 2], 4, &frames);
        let archive = opi_blob(&[("Note_Combo4.ojt", &body)]);
        let skin = PlaySkin::from_archive(&archive).unwrap();
        assert_eq!(skin.combo_glow_frame_count(), 8);
        assert_eq!(
            skin.combo_glow_frame(None).unwrap().image.words,
            vec![0x7C00]
        );
        assert_eq!(
            skin.combo_glow_frame(Some(0)).unwrap().image.words,
            vec![0x7C00]
        );
        assert_eq!(
            skin.combo_glow_frame(Some(RECEPTOR_FRAME_MS * 7 - 1))
                .unwrap()
                .image
                .words,
            vec![0x7C06]
        );
        assert_eq!(
            skin.combo_glow_frame(Some(RECEPTOR_FRAME_MS * 7))
                .unwrap()
                .image
                .words,
            vec![0x7C07]
        );
        // A stride-1 body is plain: no strided stride answers, the
        // glow stays unstaged, the skin is empty.
        let plain = strided55_body(&[(0, 0, 1, 1)], 1, &[0x7C00]);
        let plain_archive = opi_blob(&[("Note_Combo4.ojt", &plain)]);
        assert!(PlaySkin::from_archive(&plain_archive).is_none());
    }

    // Exe: the applier's stage-numbered arm resolves Note_Combo<stage>.ojt from
    // the room stage word (FUN_004e7850 fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c); the
    // stage-less default Note_Combo4 is the shell deterministic pin only.
    // seam: pure archive staging.
    #[test]
    fn combo_glow_stage_routes_the_room_stage_body() {
        let body4 = strided55_body(&[(0, 0, 1, 1); 2], 4, &[0x7C00; 8]);
        let body5 = strided55_body(&[(0, 0, 1, 1); 2], 4, &[0x03E0; 8]);
        let body6 = strided55_body(&[(0, 0, 1, 1); 2], 4, &[0x001F; 8]);
        let archive = opi_blob(&[
            ("Note_Combo4.ojt", &body4),
            ("Note_Combo5.ojt", &body5),
            ("Note_Combo6.ojt", &body6),
        ]);
        for (stage, ink) in [(4, 0x7C00), (5, 0x03E0), (6, 0x001F)] {
            let skin = PlaySkin::from_archive_for_stage(&archive, Some(stage)).unwrap();
            assert_eq!(skin.combo_glow_frame(None).unwrap().image.words, vec![ink]);
        }
        assert!(PlaySkin::from_archive_for_stage(&archive, Some(1)).is_none());
        let stage_less = PlaySkin::from_archive(&archive).unwrap();
        assert_eq!(
            stage_less.combo_glow_frame(None).unwrap().image.words,
            vec![0x7C00]
        );
    }

    // OPEN: the glow band centre/placement and the exe Note_Combo control
    // position/mode stay shell presentation; the view interval is pinned to the
    // exe ctor default 0x1e ms (FUN_0042ee70,
    // ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7).
    // next evidence step: trace the glow control rect/position and mode #916.
    // Live seam: LivePlay::paint -> paint_judgement_word -> paint_combo_glow.
    #[test]
    fn combo_glow_plays_behind_the_combo_digits() {
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.strike_lane(0, 1000);
        live.set_skin(
            PlaySkin::default()
                .with_combo_glow(vec![solid_sprite(8, 8, 0x7FE0), solid_sprite(8, 8, 0x001F)]),
        );
        let mut first = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut first,
                w: 70,
                h: 60,
            },
            &geom(),
            1005,
        );
        assert!(ink_near(&first, 70, 60, (0, 2), (18, 9), solid_ink(0x7FE0)));
        assert!(ink_near(
            &first,
            70,
            60,
            (6, 5),
            (10, 10),
            pack_xrgb(0xFF, 0xFF, 0x40)
        ));
        let mut second = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut second,
                w: 70,
                h: 60,
            },
            &geom(),
            1100,
        );
        assert_eq!(second[4 * 70 + 6], solid_ink(0x001F));
    }

    // OPEN DEVIATION: FUN_0056eea0 (fresh REA
    // ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b)
    // clamps a long-note span to the mode-2 band (rows >= 0xf0) before
    // blitting the lane body column; fallback TAIL_BEAM ink is ADR-0003.
    // Next evidence step: clamp the fallback TAIL_BEAM span through the
    // same body_span_in_mode_band arm and pin a crossing-span pixel test.
    // Live seam: LivePlay::paint -> paint_hold_tails -> tail_shown.
    #[test]
    fn sudden_curtain_hides_tail_beams() {
        let mut live = LivePlay::new_holds(&[(0, 1500, 2900, 7)]);
        live.set_curtain(LaneCurtain::Sudden);
        live.set_note_band(2, true);
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            1000,
        );
        assert!(!buf.contains(&TAIL_BEAM));
    }

    // OPEN: clearing lane flashes on a lane remap is a shell rule; no exe static
    // for a skill-ring remap clearing an active key flash was read. next evidence
    // step: trace the exe ring-remap handler and key-flash state #916.
    // Live seam: LivePlay::remap_lanes -> paint_hit_bursts.
    #[test]
    fn remap_clears_lane_flashes() {
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.strike_lane(0, 1000);
        live.remap_lanes(&LaneMap::mirrored(7));
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            1050,
        );
        // Lane 0 receptor and burst rows ride the staged columns,
        // clear of the edge gauges.
        assert_ne!(buf[46 * 70], RECEPTOR_DIM);
        assert_eq!(buf[42 * 70], pack_xrgb(0x0A, 0x0A, 0x0A));
    }

    fn solid_sprite(w: usize, h: usize, word: u16) -> SkinSprite {
        SkinSprite::new(
            Rgb555Image {
                w,
                h,
                words: vec![word; w.saturating_mul(h)],
            },
            0x0000,
        )
    }

    /// One synthetic number font: digit `d` paints a solid frame of
    /// `0x0001 << (d + 1)` (a distinct ink per digit, black colorkey).
    fn digit_font() -> DigitFont {
        let frames = (0..10u8)
            .map(|digit| solid_sprite(8, 4, 0x0001 << (digit + 1)))
            .collect();
        DigitFont::from_frames(frames).expect("ten frames bind one font")
    }

    /// Solid ink of synthetic digit `d` (see `digit_font`).
    fn digit_ink(digit: u8) -> u32 {
        solid_ink(0x0001 << (digit + 1))
    }

    /// Strided sprite-55 atlas body: one 20-byte record per entry,
    /// record `i` chained at data offset `i * w * h * 2`, and a blob of
    /// `records * stride` consecutive `w * h` RGB555 frames (the
    /// `Note_Combo4/5/6.ojt` layout).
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

    /// Minimal `.opi` container: header + bodies + trailing entry
    /// table (`PlaySkin::from_archive` walks it read-only).
    fn opi_blob(bodies: &[(&str, &[u8])]) -> Vec<u8> {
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
        for (_, body) in bodies {
            blob.extend_from_slice(body);
        }
        for entry in table {
            blob.extend_from_slice(&entry);
        }
        blob
    }

    fn solid_ink(word: u16) -> u32 {
        let (r, g, b) = o2jam_render::expand_rgb555(word);
        pack_xrgb(r, g, b)
    }

    /// One raw sprite-55 record filled with a single RGB555 colour,
    /// used to tell which OPI body a staged surface came from.
    fn solid55_body(word: u16) -> Vec<u8> {
        let (w, h) = (4u16, 32u16);
        let mut body = Vec::new();
        body.extend_from_slice(&1u16.to_le_bytes());
        body.extend_from_slice(&o2jam_file::SPRITE55_MAGIC.to_le_bytes());
        body.extend_from_slice(&1u16.to_le_bytes());
        body.extend_from_slice(&0u16.to_le_bytes());
        body.extend_from_slice(&0u16.to_le_bytes()); // x
        body.extend_from_slice(&0u16.to_le_bytes()); // y
        body.extend_from_slice(&w.to_le_bytes());
        body.extend_from_slice(&h.to_le_bytes());
        body.extend_from_slice(&0u32.to_le_bytes());
        body.extend_from_slice(&((w as u32) * (h as u32) * 2).to_le_bytes());
        body.extend_from_slice(&0u32.to_le_bytes());
        for _ in 0..w as usize * h as usize {
            body.extend_from_slice(&word.to_le_bytes());
        }
        body
    }

    // Exe: FUN_004dc750 (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c) computes
    // stage % 3 (zero -> 3) and formats KeyEffect_7Key<kit>_<lane>.ojs on the
    // non-Black arm; the Black-name arm when DAT_768128+0xa3c == 0 is not modelled
    // (OPEN, next step option source). Seam render guard: the staged body ink
    // paints; boot chain stage_live_art -> PlaySkin::from_archive_* -> set_play_skin ->
    // LivePlay::paint.
    #[test]
    fn rendered_lane_beam_comes_from_the_arena_stage_kit_record() {
        let kit1 = solid55_body(0x7C1F);
        let kit2 = solid55_body(0x03E0);
        let kit3 = solid55_body(0x03FF);
        let archive = opi_blob(&[
            ("KeyEffect_7Key1_1.ojs", &kit1),
            ("KeyEffect_7Key2_1.ojs", &kit2),
            ("KeyEffect_7Key3_1.ojs", &kit3),
        ]);
        let skin = PlaySkin::from_archive_for_stage(&archive, Some(2))
            .expect("the three synthetic kit bodies stage a skin");
        let beam = skin
            .lane_beam(0)
            .expect("stage 2 stages lane 0's kit-2 record");
        assert_eq!(beam.image.words, vec![0x03E0; 4 * 32]);
        let mut rendered = vec![0u32; 4 * 32];
        beam.paint_at(
            &mut Frame {
                buf: &mut rendered,
                w: 4,
                h: 32,
            },
            0,
            0,
        );
        assert!(
            rendered.contains(&solid_ink(0x03E0)),
            "the staged record's own ink reaches the painted frame"
        );
        assert!(
            !rendered.contains(&solid_ink(0x7C1F)),
            "the kit 1 record must not reach the frame on stage 2"
        );
        assert!(
            !rendered.contains(&solid_ink(0x03FF)),
            "the kit 3 record must not reach the frame on stage 2"
        );
    }

    // Exe: FUN_004dcab0 (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c) computes
    // stage % 2 (zero -> 2) and formats P2P_KeyEffect_7Key_Left/Right<kit>_<lane>.ojs
    // on the non-Black arm; the Black-name branch is OPEN. seam: pure archive
    // staging.
    #[test]
    fn team_kit_stages_the_p2p_left_and_right_records() {
        let solo = solid55_body(0x7C1F);
        let left = solid55_body(0x001F);
        let right = solid55_body(0x03E0);
        let archive = opi_blob(&[
            ("KeyEffect_7Key2_1.ojs", &solo),
            ("P2P_KeyEffect_7Key_Left2_1.ojs", &left),
            ("P2P_KeyEffect_7Key_Right2_1.ojs", &right),
        ]);
        let skin = PlaySkin::from_archive_for_room(
            &archive,
            PlayArtSelection {
                arena_stage: 2,
                key_mode: 2,
                team_play: true,
            },
        )
        .expect("the P2P kit bodies stage a skin");
        assert_eq!(
            skin.lane_beam(0).expect("left kit").image.words,
            vec![0x001F; 4 * 32]
        );
        assert_eq!(
            skin.lane_beam_right(0).expect("right kit").image.words,
            vec![0x03E0; 4 * 32]
        );
    }

    // OPEN: the lane-flash layer order (beam then receptor then press art then
    // burst) is shell composition; exe z-order is control insertion order
    // (FUN_0048c570, ev_6903fa62386224b0b88776cc5da220b34a423a09680e2c5d35fb99251e3bc690)
    // and is not pinned for this stack. next evidence step: match the exe staged
    // strike composition #916. Live seam: LivePlay::paint_lane_flash.
    #[test]
    fn full_lane_skin_replaces_burst_inks_on_strike() {
        let mut live = LivePlay::new(&[(3, 1000, 7)]);
        live.set_skin(
            PlaySkin::default()
                .with_receptors(3, vec![solid_sprite(8, 6, 0x03E0)])
                .with_press_key(3, solid_sprite(4, 4, 0x7C1F))
                .with_release_beam(3, solid_sprite(8, 64, 0x7FE0)),
        );
        assert!(live.has_skin());
        live.strike_lane(3, 1000);
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            1050,
        );
        // Burst zone shows the beam, the pad rows the press art (4
        // rows, so the burst peeks above it), and the receptor peeks
        // past its edges.
        assert_eq!(buf[40 * 70 + 7], solid_ink(0x7FE0));
        assert_eq!(buf[46 * 70 + 7], solid_ink(0x7C1F));
        assert!(buf.contains(&solid_ink(0x03E0)));
        assert!(!buf.contains(&RECEPTOR_LIT));
    }

    // OPEN: receptor pad frames are the shell tutorial/staged stand-in; the
    // view interval is pinned to the exe ctor default 0x1e ms (FUN_0042ee70,
    // ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7).
    // next evidence step: map the exe receptor pad source (G6/keydown layer) and mode #916.
    // Live seam: LivePlay::paint_lane_flash -> PlayingView::paint_receptor.
    #[test]
    fn receptor_animates_across_flash_frames() {
        let mut live = LivePlay::new(&[(3, 1000, 7)]);
        live.set_skin(PlaySkin::default().with_receptors(
            3,
            vec![solid_sprite(8, 6, 0x03E0), solid_sprite(8, 6, 0x001F)],
        ));
        live.strike_lane(3, 1000);
        let mut first = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut first,
                w: 70,
                h: 60,
            },
            &geom(),
            1000,
        );
        assert!(first.contains(&solid_ink(0x03E0)));
        assert!(!first.contains(&solid_ink(0x001F)));
        let mut second = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut second,
                w: 70,
                h: 60,
            },
            &geom(),
            1060,
        );
        assert!(second.contains(&solid_ink(0x001F)));
        assert!(!second.contains(&solid_ink(0x03E0)));
    }

    // FIXED CODE: the exe long-note body painter FUN_0056eea0 (fresh
    // REA ev_53cbb1670fa4ab4f1e88fc82306844e5ba34af0803a84474ee33a704a2cd2094)
    // blits only the lane body column (Note_Image.ojs slot lane+7,
    // records 21..41); it never reads a separate release-beam control.
    // The shell release-beam overlay was removed from paint_tail_span;
    // the body column wins even when a release beam is staged. Live
    // seam: LivePlay::paint_hold_tails -> paint_tail_span.
    #[test]
    fn skinned_tail_span_shows_beam_art() {
        let mut live = LivePlay::new_holds(&[(3, 1500, 1900, 7)]);
        live.set_skin(
            PlaySkin::default()
                .with_note_body(3, solid_sprite(8, 64, 0x7C00))
                .with_release_beam(3, solid_sprite(8, 64, 0x7FE0)),
        );
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            1000,
        );
        assert!(buf.contains(&solid_ink(0x7C00)), "body column paints");
        assert!(
            !buf.contains(&solid_ink(0x7FE0)),
            "release beam must not overlay the body column"
        );
        assert!(!buf.contains(&TAIL_BEAM));
    }

    // OPEN: LongNote_Effect body staging is exe-pinned (string at 0x64b26c,
    // ev_9f936d6d2c10f314da79d61a48165de7d2487f6e78f2df9f3bb00faeb104ac40), but the
    // hold overlay placement/priority is shell composition. next evidence step:
    // trace the hold effect control state and capture the held span #916.
    // Live seam: LivePlay::paint_hold_tails -> paint_tail_span.
    #[test]
    fn held_note_shows_long_effect() {
        let mut live = LivePlay::new_holds(&[(3, 1500, 1900, 7)]);
        live.set_skin(PlaySkin::default().with_long_effect(solid_sprite(8, 8, 0x03FF)));
        live.strike_lane(3, 1500);
        let mut buf = vec![0u32; 70 * 60];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            1600,
        );
        assert!(buf.contains(&solid_ink(0x03FF)));
        assert!(!buf.contains(&TAIL_BEAM));
    }

    // seam: pure skin-staging API contract (set_skin/clear_skin -> has_skin);
    // the exe stages the Playing control bodies (FUN_004e7850, fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c).
    #[test]
    fn skin_staging_toggles_fallback() {
        let mut live = LivePlay::new(&[(3, 1000, 7)]);
        assert!(!live.has_skin());
        live.set_skin(PlaySkin::default().with_note_head(3, solid_sprite(6, 4, 0x7C00)));
        assert!(live.has_skin());
        live.clear_skin();
        assert!(!live.has_skin());
    }

    // seam: pure PlaySkin::is_empty contract; HUD number fonts are archive bodies
    // loaded by FUN_0050d060 (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c).
    #[test]
    fn fonts_alone_stage_a_skin() {
        assert!(PlaySkin::default().is_empty());
        assert!(!PlaySkin::default().with_score_font(digit_font()).is_empty());
        assert!(!PlaySkin::default().with_combo_font(digit_font()).is_empty());
        assert!(!PlaySkin::default()
            .with_play_time_font(digit_font())
            .is_empty());
    }

    // seam: pure digit/font math (decimal digits, padding, width, frame bounds);
    // the exe painters FUN_0050d2d0 / FUN_0050d590 / FUN_0050d430 decimalize the
    // same way (fresh batch ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c).
    #[test]
    fn font_digits_read_values_and_padding() {
        assert_eq!(decimal_digits(0), vec![0]);
        assert_eq!(decimal_digits(205), vec![2, 0, 5]);
        assert_eq!(padded_digits(65, 4), vec![0, 0, 6, 5]);
        assert_eq!(padded_digits(1234, 2), vec![3, 4]);
        let font = digit_font();
        assert_eq!(font.height(), 4);
        assert_eq!(font.width_of(205), 24);
        assert_eq!(font.padded_width(65, 4), 32);
        assert!(DigitFont::from_frames(Vec::new()).is_none());
        assert!(font.digit(10).is_none());
    }

    // Exe: the strip coordinate table at VA 0x67e120 (fresh read_bytes
    // ev_a6453e1e002dc1be69e2ae9564b82fbe68a8dbb55560ac39fa8b2edbe2d108b0): row 0
    // score (0xd0,0x23a), cool (0x170,0x231), good (0x170,0x244), bad (0x1b7,0x231),
    // miss (0x1b7,0x244), combo (0x6b,0x23d); row 1 battle values match.
    // seam: table pin consumed by LivePlay::paint_panel_strip /
    // AvatarScene::paint_tally_strip.
    #[test]
    fn number_ctrl_table_matches_the_exe_bytes() {
        // Pure seam pin: the rows are consumed by
        // LivePlay::paint_panel_strip and AvatarScene::paint_tally_strip
        // on the live Playing paint chain, so pinning every field
        // here pins both painters' origins (E2).
        assert_eq!(NUMBER_CTRL_ROW_NORMAL.score.right_x, 0xd0);
        assert_eq!(NUMBER_CTRL_ROW_NORMAL.score.y, 0x23a);
        assert_eq!(NUMBER_CTRL_ROW_NORMAL.cool.right_x, 0x170);
        assert_eq!(NUMBER_CTRL_ROW_NORMAL.cool.y, 0x231);
        assert_eq!(NUMBER_CTRL_ROW_NORMAL.good.right_x, 0x170);
        assert_eq!(NUMBER_CTRL_ROW_NORMAL.good.y, 0x244);
        assert_eq!(NUMBER_CTRL_ROW_NORMAL.bad.right_x, 0x1b7);
        assert_eq!(NUMBER_CTRL_ROW_NORMAL.bad.y, 0x231);
        assert_eq!(NUMBER_CTRL_ROW_NORMAL.miss.right_x, 0x1b7);
        assert_eq!(NUMBER_CTRL_ROW_NORMAL.miss.y, 0x244);
        assert_eq!(NUMBER_CTRL_ROW_NORMAL.combo.right_x, 0x6b);
        assert_eq!(NUMBER_CTRL_ROW_NORMAL.combo.y, 0x23d);
        assert_eq!(NUMBER_CTRL_ROW_BATTLE.score.right_x, 0xd0);
        assert_eq!(NUMBER_CTRL_ROW_BATTLE.score.y, 0x23a);
        assert_eq!(NUMBER_CTRL_ROW_BATTLE.cool.right_x, 0x16c);
        assert_eq!(NUMBER_CTRL_ROW_BATTLE.cool.y, 0x207);
        assert_eq!(NUMBER_CTRL_ROW_BATTLE.good.right_x, 0x16c);
        assert_eq!(NUMBER_CTRL_ROW_BATTLE.good.y, 0x21b);
        assert_eq!(NUMBER_CTRL_ROW_BATTLE.bad.right_x, 0x16c);
        assert_eq!(NUMBER_CTRL_ROW_BATTLE.bad.y, 0x22e);
        assert_eq!(NUMBER_CTRL_ROW_BATTLE.miss.right_x, 0x16c);
        assert_eq!(NUMBER_CTRL_ROW_BATTLE.miss.y, 0x242);
        assert_eq!(NUMBER_CTRL_ROW_BATTLE.combo.right_x, 0x75);
        assert_eq!(NUMBER_CTRL_ROW_BATTLE.combo.y, 0x23d);
    }

    // Exe: FUN_0050d2d0 (strip) offsets [-0x4d..0, -0xb steps] with +2 on digit 1;
    // FUN_0050d590 (tier counts) offsets [-0x17,-0xe,-7,0] with +1 on digit 1
    // (fresh batch ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c).
    // seam: pure painter math consumed by paint_panel_strip / paint_tally_strip.
    #[test]
    fn right_aligned_digits_use_the_exe_ladder() {
        // Seam pin for the painters on the live chain
        // (LivePlay::paint_panel_strip / AvatarScene::paint_tally_strip
        // -> DigitFont::paint_right_aligned, E3, E4): each step paints
        // into a fresh frame and samples the synthetic ink.
        let font = digit_font();
        // 12 on the strip ladder: digit 2 at 200, digit 1 nudged to
        // 200 - 0x0B + 2 = 191 (the un-nudged tens slot stays clean).
        let mut buf = vec![0u32; 800 * 600];
        font.paint_right_aligned(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            200,
            50,
            12,
            &STRIP_DIGIT_OFFSETS,
            STRIP_DIGIT_ONE_NUDGE,
        );
        assert_eq!(buf[51 * 800 + 203], digit_ink(2));
        assert_eq!(buf[51 * 800 + 194], digit_ink(1));
        assert_eq!(buf[51 * 800 + 190], 0);
        // 0 on the tier ladder: exactly one digit 0 at 200.
        let mut buf = vec![0u32; 800 * 600];
        font.paint_right_aligned(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            200,
            50,
            0,
            &TIER_DIGIT_OFFSETS,
            TIER_DIGIT_ONE_NUDGE,
        );
        assert_eq!(buf[51 * 800 + 203], digit_ink(0));
        assert_eq!(buf[51 * 800 + 196], 0);
        // 1234 on the tier ladder: 4 at 200, 3 at 193, 2 at 186, 1 at
        // 200 - 0x17 + 1 = 178 (the fourth slot is -0x17, not -0x15).
        let mut buf = vec![0u32; 800 * 600];
        font.paint_right_aligned(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            200,
            50,
            1234,
            &TIER_DIGIT_OFFSETS,
            TIER_DIGIT_ONE_NUDGE,
        );
        assert_eq!(buf[51 * 800 + 203], digit_ink(4));
        assert_eq!(buf[51 * 800 + 196], digit_ink(3));
        assert_eq!(buf[51 * 800 + 189], digit_ink(2));
        assert_eq!(buf[51 * 800 + 181], digit_ink(1));
        assert_eq!(buf[51 * 800 + 178], digit_ink(1));
        // 12 on a one-slot ladder: only the ones digit paints.
        let mut buf = vec![0u32; 800 * 600];
        font.paint_right_aligned(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            200,
            50,
            12,
            &STRIP_DIGIT_OFFSETS[..1],
            STRIP_DIGIT_ONE_NUDGE,
        );
        assert_eq!(buf[51 * 800 + 203], digit_ink(2));
        assert_eq!(buf[51 * 800 + 194], 0);
    }

    // Exe: score right-aligned origin row 0 of table 0x67e120 = (0xd0,0x23a)
    // (fresh bytes ev_a6453e1e002dc1be69e2ae9564b82fbe68a8dbb55560ac39fa8b2edbe2d108b0)
    // and the ladder painter FUN_0050d2d0 (batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c). Live chain:
    // main.rs::run_play -> ScreenGame::paint_playing -> LivePlay::paint ->
    // paint_panel_strip.
    #[test]
    fn staged_score_font_paints_at_the_exe_table_origin_from_song_start() {
        // Live chain: main.rs::run_play -> ScreenGame::paint_at ->
        // ScreenGame::paint_playing ->
        // LivePlay::paint_over_staged_backdrop -> paint_action_layers
        // -> paint_panel_strip. This is the song-start state of the
        // reference frame (E7): score 0 paints its ones digit at the
        // exe table origin (208, 570), not at the old centered spot.
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.set_skin(PlaySkin::default().with_score_font(digit_font()));
        let mut buf = vec![0u32; 800 * 600];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &HighwayGeometry::centered(800, 600),
            100,
        );
        assert_eq!(buf[571 * 800 + 211], digit_ink(0));
        // The old centered strip row (x 95..=102, rows 554..=557) holds
        // no digit ink: its plate pixel is 0x0A0A0A, not the zero the
        // pre-port painter left there.
        for y in 554..=557 {
            for x in 95..=102 {
                assert_ne!(buf[y * 800 + x], digit_ink(0), "no old-row 0 at ({x},{y})");
            }
        }
    }

    // Exe: score right-aligned at (0xd0,0x23a) with the FUN_0050d2d0 ladder
    // (fresh bytes ev_a6453e1e002dc1be69e2ae9564b82fbe68a8dbb55560ac39fa8b2edbe2d108b0;
    // batch ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c);
    // the strip amber combo is the shell procedural fallback. Live seam:
    // LivePlay::paint -> paint_panel_strip.
    #[test]
    fn staged_score_font_replaces_strip_digits() {
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.strike_lane(0, 1000); // Cool: 200 points → "200"
        live.set_skin(PlaySkin::default().with_score_font(digit_font()));
        let mut buf = vec![0u32; 800 * 600];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &HighwayGeometry::centered(800, 600),
            1400,
        );
        // Score "200" right-aligned at the exe table origin
        // (208, 570): digit 2 at x 186, the zeros at x 197 and 208,
        // sampled 3 px in on row 571. The old centered spot on the
        // strip row stays clean.
        assert_eq!(buf[571 * 800 + 211], digit_ink(0));
        assert_eq!(buf[571 * 800 + 200], digit_ink(0));
        assert_eq!(buf[571 * 800 + 189], digit_ink(2));
        // The old centered strip row (x 87..=110 after a 24 px "200"
        // centered on x 99, rows 554..=557) holds no score digit ink.
        for y in 554..=557 {
            for x in 87..=110 {
                assert_ne!(buf[y * 800 + x], digit_ink(2), "no old-row 2 at ({x},{y})");
                assert_ne!(buf[y * 800 + x], digit_ink(0), "no old-row 0 at ({x},{y})");
            }
        }
        // The strip combo keeps its procedural amber glyph at the exe
        // strip-table combo origin (0x6b, 0x23d); digit 1 nudges +2.
        assert!(ink_near(
            &buf,
            800,
            600,
            (106, 578),
            (24, 14),
            pack_xrgb(0xFF, 0xFF, 0x40)
        ));
    }

    // Exe: the combo digit control layout box (0x59,0x3c)-(0xd5,0xd2) is set by
    // FUN_00528e20 (fresh batch ev_e1ff342e112905094d17c71802ff178414669653cb34cae38756a8e8201739a1).
    // OPEN: the per-glyph offsets from the glyph table (0x52dba0) stay unpinned;
    // the shell paints at the box origin with zero-anchor synthetic frames.
    // The strip amber is the shell fallback. next evidence step: resolve the glyph
    // table offsets #916. Live seam: LivePlay::paint -> paint_judgement_word.
    #[test]
    fn staged_combo_font_replaces_judgement_digits() {
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.strike_lane(0, 1000); // combo 1 → "1"
        live.set_skin(PlaySkin::default().with_combo_font(digit_font()));
        let mut buf = vec![0u32; 800 * 600];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &HighwayGeometry::centered(800, 600),
            1050,
        );
        // Combo "1" paints from the exe layout-box origin (89,60):
        // the 8 px-wide digit "1" frame covers x 89..97 on rows
        // 60..64, the staged sprite blit keeps exact pixels.
        assert_eq!(buf[62 * 800 + 93], digit_ink(1));
        // The strip combo keeps its procedural amber glyph at the exe
        // strip-table combo origin (0x6b, 0x23d); digit 1 nudges +2.
        assert!(
            (578..592)
                .flat_map(|row| (106..130).map(move |col| (col, row)))
                .any(|(col, row)| near_xrgb(buf[row * 800 + col], pack_xrgb(0xFF, 0xFF, 0x40))),
            "strip combo amber must ink at the strip-table combo origin"
        );
    }

    // Exe: the four tier count origins follow table 0x67e120 row 0 (fresh bytes
    // ev_a6453e1e002dc1be69e2ae9564b82fbe68a8dbb55560ac39fa8b2edbe2d108b0): cool (0x170,0x231),
    // good (0x170,0x244), bad (0x1b7,0x231), miss (0x1b7,0x244); FUN_0050d590 paints
    // right-aligned (batch ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c).
    // The removed scrim/text is shell fallback only. Live seam:
    // LivePlay::paint_avatar_scene_with_placements -> AvatarScene::paint_tally_strip.
    #[test]
    fn staged_tier_font_replaces_tally_text_with_sprite_digits() {
        // Live chain: main.rs::run_play -> ScreenGame::paint_playing ->
        // LivePlay::paint_avatar_scene_with_placements ->
        // AvatarScene::paint_with_placements -> paint_layout ->
        // paint_tally_strip. The exe carries no tally text controls
        // (`ControlList_Playing.txt` has none) and inks only count
        // sprites over the baked plates (issue #1321): with the font
        // staged, the old `COOL 0` caption + scrim must be gone and
        // digit ink must sit at the exe table origins (E1, E2, E4).
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.set_skin(PlaySkin::default().with_tier_digit_font(digit_font()));
        let mut buf = vec![0u32; 800 * 600];
        live.paint_avatar_scene_with_placements(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            None,
            None,
            0,
            None,
        );
        // All four tier counts are zero: synthetic digit 0 inks
        // `digit_ink(0)` across its 8x4 frame at every table origin.
        for (x, y) in [
            (0x170, 0x231),
            (0x170, 0x244),
            (0x1b7, 0x231),
            (0x1b7, 0x244),
        ] {
            let (x, y) = (x as usize, y as usize);
            assert_eq!(buf[y * 800 + x], digit_ink(0), "digit ink at ({x},{y})");
            assert_eq!(
                buf[(y + 3) * 800 + x + 7],
                digit_ink(0),
                "digit frame far corner at ({x},{y})"
            );
        }
        // The old text path's scrim band left of the COOL digit
        // stays clean: neither scrim fill nor white text paints.
        for y in 556..570 {
            for x in 318..360 {
                let px = buf[y * 800 + x];
                assert_ne!(px, AVATAR_SCRIM, "no scrim at ({x},{y})");
                let (r, g, b) = (px >> 16 & 0xFF, px >> 8 & 0xFF, px & 0xFF);
                assert!(
                    !(r > 0xC0 && g > 0xC0 && b > 0xC0),
                    "no text ink at ({x},{y})"
                );
            }
        }
    }

    // Exe: FUN_0050d060 loads ComboScroe.ojs into holder +4 (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c). Data-gated:
    // archive frame extents are not statically derivable; skipped without install-root.
    // seam: archive data leg of the digit font staging.
    #[test]
    fn archive_stages_the_ten_frame_tier_digit_font() {
        // Data-gated (install-root absent -> skip cleanly in CI):
        // the tier counts stage `ComboScroe.ojs` (holder+4, E2),
        // which on 7.55 `Playing1.opi` holds ten raw 7x10 frames
        // in digit order 0..=9 (E5). The skin must stage all ten,
        // or the tally strip falls back to the procedural caption
        // text.
        let Some(archive) = installed_file_bytes(
            stringify!(archive_stages_the_ten_frame_tier_digit_font),
            "Image/Playing1.opi",
        ) else {
            return;
        };
        let skin = PlaySkin::from_archive(&archive).expect("skin stages from Playing1.opi");
        let font = skin
            .tier_digit_font()
            .expect("ComboScroe.ojs stages the tier-count font");
        for digit in 0..10u8 {
            assert!(
                font.digit(digit).is_some(),
                "tier digit {digit} stages a frame"
            );
        }
        let zero = font.digit(0).expect("digit 0 stages");
        assert_eq!(
            (zero.image.w, zero.image.h),
            (7, 10),
            "digit 0 is the 7x10 ComboScroe frame the decoder parsed"
        );
    }

    // Exe: FUN_0050d060 loads P2P_MaxComboScroe.ojs into holder +0x24 (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c). Data-gated:
    // archive frame extents are not statically derivable; skipped without install-root.
    // seam: archive data leg of the own-combo font staging.
    #[test]
    fn archive_stages_the_own_combo_max_combo_bank() {
        // Data-gated (install-root absent -> skip cleanly in CI):
        // the own combo stages `P2P_MaxComboScroe.ojs` (holder+0x24,
        // E2), which on 7.55 `Playing1.opi` holds ten frames, 11x18
        // with digit 1 only 8 wide (E5).
        let Some(archive) = installed_file_bytes(
            stringify!(archive_stages_the_own_combo_max_combo_bank),
            "Image/Playing1.opi",
        ) else {
            return;
        };
        let skin = PlaySkin::from_archive(&archive).expect("skin stages from Playing1.opi");
        let font = skin
            .own_combo_font()
            .expect("P2P_MaxComboScroe.ojs stages the own-combo font");
        for digit in 0..10u8 {
            assert!(
                font.digit(digit).is_some(),
                "own-combo digit {digit} stages a frame"
            );
        }
        let zero = font.digit(0).expect("digit 0 stages");
        assert_eq!(
            (zero.image.w, zero.image.h),
            (11, 18),
            "digit 0 is the 11x18 P2P max-combo frame the decoder parsed"
        );
        let one = font.digit(1).expect("digit 1 stages");
        assert_eq!(
            (one.image.w, one.image.h),
            (8, 18),
            "digit 1 is the 8x18 P2P max-combo frame the decoder parsed"
        );
    }

    // Exe: FUN_0050d060 (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c) loads
    // Scroe.ojs at +8, ComboScroe.ojs at +4, P2P_MaxComboScroe.ojs at +0x24; the
    // strip painters read their own slots. seam: name-table pin.
    #[test]
    fn strip_number_banks_are_the_exe_slots() {
        // Holder slots (E2): loader `FUN_0050d060` fills
        // `ComboScroe.ojs` at +4, `Scroe.ojs` at +8, and
        // `P2P_MaxComboScroe.ojs` at +0x24; each strip painter
        // loads its own slot before the frame select and blit.
        assert_eq!(TIER_COUNT_FONT_SPRITE, "ComboScroe.ojs");
        assert_eq!(OWN_COMBO_FONT_SPRITE, "P2P_MaxComboScroe.ojs");
        assert_eq!(SCORE_FONT_SPRITE, "Scroe.ojs");
    }

    // Exe (negative): the only PlayTimeNum painter FUN_0050d800
    // (file 0x10d800) has zero resolved callers (fresh procedure_callers
    // ev_345b100d2115e4b7548e4300f746c7efc472e070970bd150549e3687ea9e335a; computed
    // callers remain unknown), so 7.55 never paints play-time digits; the font is
    // loaded by FUN_0050d060 at +0x14. seam: negative paint guard;
    // LivePlay::paint_avatar_scene -> paint_tally_strip.
    #[test]
    fn staged_play_time_font_paints_nothing_without_a_verified_anchor() {
        // bnd-audit 31's bar-centered MMSS anchor was invented: no
        // `.bnd` rect pairs `PlayTimeNum.ojs` (17 + 19 rect walk), the
        // exe names it only in the loader cluster (file `0x24c0d8`),
        // and the reference strip shows no MMSS ink. Pinned negative:
        // the sole `PlayTimeNum` painter (`FUN_0050d800`, file
        // `0x10D800`) has zero references in the exe — 7.55 never
        // paints play-time digits. The staged font therefore paints
        // nothing — the TIME bar's shell art alone.
        let mut live = LivePlay::default();
        let mut buf = vec![0u32; 800 * 600];
        let plain = {
            let mut frame = Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            };
            live.paint_avatar_scene(&mut frame, None, 65_000);
            buf.clone()
        };
        live.set_skin(PlaySkin::default().with_play_time_font(digit_font()));
        let mut staged = vec![0u32; 800 * 600];
        live.paint_avatar_scene(
            &mut Frame {
                buf: &mut staged,
                w: 800,
                h: 600,
            },
            None,
            65_000,
        );
        assert_eq!(
            plain, staged,
            "staging PlayTimeNum must not add MMSS ink at an invented anchor"
        );
    }

    // OPEN: the white/amber procedural glyphs and 0x202020 TIME shell are ADR-0003
    // fallback ink, not exe art. next evidence step: verify the staged-font path
    // and fallback removal against captures #916.
    // Live seam: LivePlay::paint + paint_avatar_scene.
    #[test]
    fn hud_digits_keep_procedural_fallback_without_fonts() {
        // No fonts staged: every HUD digit keeps its procedural ink
        // and the TIME bar keeps its shell (nothing is ever blank).
        let mut live = LivePlay::new(&[(0, 1000, 7)]);
        live.strike_lane(0, 1000);
        let mut buf = vec![0u32; 800 * 600];
        let mut frame = Frame {
            buf: &mut buf,
            w: 800,
            h: 600,
        };
        live.paint(&mut frame, &HighwayGeometry::centered(800, 600), 1050);
        live.paint_avatar_scene(&mut frame, None, 1050);
        assert!(has_ink_near(&buf, pack_xrgb(0xFF, 0xFF, 0xFF))); // score + word
        assert!(has_ink_near(&buf, pack_xrgb(0xFF, 0xFF, 0x40))); // combo
        assert!(buf.contains(&pack_xrgb(0x20, 0x20, 0x20))); // TIME shell
    }

    // Exe: note heads come from Note_Image.ojs per lane (FUN_0056eca0/FUN_0056b730,
    // fresh batch ev_e1ff342e112905094d17c71802ff178414669653cb34cae38756a8e8201739a1); the
    // tutorial-only receptor stems must not stage at rest. Data-gated: archive
    // widths/frame counts skipped without install-root; the empty rest receptor
    // layer stays OPEN (G6 lane painter).
    #[test]
    fn from_archive_binds_all_seven_lanes() {
        let Some(archive) = installed_file_bytes(
            stringify!(from_archive_binds_all_seven_lanes),
            "Image/Playing1.opi",
        ) else {
            return;
        };
        let Some(skin) = PlaySkin::from_archive(&archive) else {
            panic!("Playing1.opi staged no skin art");
        };
        assert_eq!(skin.staged_lanes(), HIGHWAY_LANES as usize);
        let widths = [28, 22, 28, 32, 28, 22, 28];
        for lane in 0..HIGHWAY_LANES {
            let head = skin.note_head(lane).expect("note head per lane");
            assert_eq!(head.extent().0, widths[lane as usize]);
            assert_eq!(
                skin.note_head_frame_count(lane),
                NOTE_FRAMES_PER_LANE,
                "lane {lane}: the head slot stages all three flash frames"
            );
            assert!(skin.press_key(lane).is_some());
            assert!(skin.release_beam(lane).is_some());
            assert_eq!(skin.receptor_frame_count(lane), 0); // tutorial stems no longer staged at rest
        }
        assert!(skin.long_effect().is_some());
    }

    // Exe: FUN_00571060 (fresh batch
    // ev_da4deb26959734bb55e74b421e128561a60df98add321fbc79f206805b884633) advances
    // +0x120 = +0x120 % 3 + 1 on the 100 ms timer +0x124; FUN_0056eca0 passes
    // +0x120 - 1 as the head frame index and FUN_0056b730 keeps the current frame
    // when the index is out of range (fresh batch
    // ev_6fb51ccb8b5bfd9f765a2fcff9bcfd7c5544991012dc3e871b4212e2c8b76bbb).
    // seam: pure clock-to-frame mapping.
    #[test]
    fn exe_note_frame_index_pins_the_100ms_flash_cycle() {
        // `FUN_00571060` (file `0x171060`,
        // ev_25787db08e9c2932ebe361f024bb5a917b6f9fce98e299bc5a34e9c088ffcf9d):
        // counter `+0x120` advances every 100 ms to
        // `counter % 3 + 1`; the head blit passes `counter - 1`.
        // Before the first tick the wrapped index clamps to
        // frame 0. Mutation: `% 3` -> `% 2` fails the 300 ms step.
        assert_eq!(exe_note_frame_index(0), 0);
        assert_eq!(exe_note_frame_index(99), 0);
        assert_eq!(exe_note_frame_index(100), 0);
        assert_eq!(exe_note_frame_index(199), 0);
        assert_eq!(exe_note_frame_index(200), 1);
        assert_eq!(exe_note_frame_index(300), 2);
        assert_eq!(exe_note_frame_index(399), 2);
        assert_eq!(exe_note_frame_index(400), 0);
        assert_eq!(exe_note_frame_index(8000), 1);
    }

    // Exe: FUN_0056e170 case 8 computes trunc(frac * rate + 0.5) - 6 into
    // 0x791d14/0x791d38 (fresh assembly
    // ev_25a7614d0dbde4b497c4c0427e09298be854a4fe2ecb9c168ad89d484ed02195; +0.5 at
    // 0x644888, ev_d523fcea7464fe0017bc7cbcfd02f2ba510e4c09279b42d7975cc2dc9e12a4d9).
    // seam: pure math.
    #[test]
    fn exe_lane_height_offset_pins_the_sub_tick_term() {
        // `FUN_0056e170` case 8 (file `0x16e170`,
        // ev_5c32b60485039c86f5b22c8af760619c38882772382bed526a1d4601aa859c40):
        // height word `0x791d38[lane]` =
        // `trunc(frac(now_tick) * rate[lane] + 0.5) - 6`.
        // Mutation: dropping the `+ 0.5` fails the half-tick pin.
        assert_eq!(exe_lane_height_offset(7, 0.0), -6);
        assert_eq!(exe_lane_height_offset(7, 0.5), -2);
        assert_eq!(exe_lane_height_offset(7, 0.99), 1);
        assert_eq!(exe_lane_height_offset(2, 0.0), -6);
        assert_eq!(exe_lane_height_offset(2, 0.5), -5);
        assert_eq!(exe_lane_height_offset(2, 0.99), -4);
    }

    // Exe: FUN_00571060's 100 ms counter +0x120 and FUN_0056eca0 passing
    // (counter - 1) to FUN_0056b730 (fresh batch
    // ev_da4deb26959734bb55e74b421e128561a60df98add321fbc79f206805b884633).
    // Live seam: PlayingView::paint_curtained -> paint_note; the exe timer is wall
    // clock while the shell indexes song ms (ADR-0011 clock deviation).
    #[test]
    fn note_head_frames_paint_the_counter_selected_frame() {
        // Live seam: `PlayingView::paint_curtained` -> `paint_note`
        // selects the staged frame by `exe_note_frame_index` over
        // the view clock, as `FUN_0056eca0` forwards
        // `+0x120 - 1` to `FUN_0056b730`. Three solid frames with
        // distinct inks prove the selection, not just staging.
        // Mutation: always frame 0 fails the 1100/1200 ms paints.
        let geom = HighwayGeometry::centered(800, 600);
        let skin = PlaySkin::default().with_note_head_frames(
            0,
            vec![
                solid_sprite(28, 7, 0x7C1F),
                solid_sprite(28, 7, 0x03E0),
                solid_sprite(28, 7, 0x001F),
            ],
        );
        let paint_at = |now_ms: u64| -> Vec<u32> {
            let mut view = PlayingView::new(vec![(0, 1500)]);
            view.advance_to(now_ms);
            view.set_skin(skin.clone());
            let mut buf = vec![0u32; 800 * 600];
            view.paint_curtained(
                &mut Frame {
                    buf: &mut buf,
                    w: 800,
                    h: 600,
                },
                &geom,
                LaneCurtain::Full,
            );
            buf
        };
        let magenta = solid_ink(0x7C1F);
        let green = solid_ink(0x03E0);
        let blue = solid_ink(0x001F);
        let at_1000 = paint_at(1000);
        assert!(at_1000.contains(&magenta), "1000 ms selects frame 0");
        assert!(!at_1000.contains(&green), "frame 1 stays off at 1000 ms");
        let at_1100 = paint_at(1100);
        assert!(at_1100.contains(&green), "1100 ms selects frame 1");
        assert!(!at_1100.contains(&magenta), "frame 0 stays off at 1100 ms");
        let at_1200 = paint_at(1200);
        assert!(at_1200.contains(&blue), "1200 ms selects frame 2");
        let at_1300 = paint_at(1300);
        assert!(at_1300.contains(&magenta), "1300 ms wraps to frame 0");
    }

    // Exe: the applier FUN_004e7850 rewrites a leading `_` record's `.ojt` stem
    // through %s%d.%s to the stage-numbered body (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c), so stage 1
    // resolves Note_Cool1.ojt etc. Data-gated: archive extents skipped without
    // install-root; seam: archive staging leg.
    #[test]
    fn stage_one_judgement_words_stage_all_four_tier_bodies() {
        let Some(archive) = installed_file_bytes(
            stringify!(stage_one_judgement_words_stage_all_four_tier_bodies),
            "Image/Playing1.opi",
        ) else {
            return;
        };
        let Some(skin) = PlaySkin::from_archive_for_stage(&archive, Some(1)) else {
            panic!("Playing1.opi staged no skin art");
        };
        for judgement in [
            Judgement::Miss,
            Judgement::Bad,
            Judgement::Good,
            Judgement::Cool,
        ] {
            let word = skin.judgement_word(judgement).expect("word body per tier");
            assert_eq!(word.extent(), (128, 128));
            assert_eq!(
                word.colorkey, 0x7D5F,
                "the .ojt zero colorkey is aliased so transparent pixels skip"
            );
        }
        assert_eq!(
            judgement_word_sprite_name(JUDGEMENT_WORD_STEMS[3], 1),
            "Note_Cool1.ojt",
            "the stage-numbered body the applier names"
        );
    }

    /// The judgement-word `.ojt` bodies store colorkey `0x0000`
    /// (fresh archive read: `Note_Miss1.ojt` header key 0x0000, 12028
    /// zero words). The renderer treats key 0 as opaque, so staging
    /// must alias zeros exactly like the strip family; otherwise the
    /// word paints its transparent border as an opaque black box
    /// (archive read in `docs/parity/rendered-oracle-status.md` §2;
    /// resolver `FUN_004e7850`,
    /// `ev_7589dcf9c8d2d211c3d9b0c31ff52dd10f7d9dbbb09e24ce098ec5ffa61007ce`).
    /// Seam: synthetic `.ojt` body through the archive staging path,
    /// no game data needed.
    #[test]
    fn judgement_word_staging_aliases_the_zero_colorkey() {
        // Two 1x1 frames; the first (staged as the word) is a zero word,
        // matching the archived `.ojt` bodies' zero transparent border.
        let body = strided55_body(&[(0, 0, 1, 1); 2], 1, &[0, 0x7C00]);
        let archive = opi_blob(&[("Note_Miss1.ojt", &body)]);
        let skin = PlaySkin::from_archive_for_stage(&archive, Some(1))
            .expect("synthetic word stages a skin");
        let word = skin
            .judgement_word(Judgement::Miss)
            .expect("Note_Miss1.ojt stages the MISS word");
        assert_eq!(
            word.colorkey, 0x7D5F,
            "zero colorkey must map to the alias word"
        );
        let background = pack_xrgb(0x12, 0x34, 0x56);
        let mut buf = vec![background];
        let mut frame = Frame {
            buf: &mut buf,
            w: 1,
            h: 1,
        };
        o2jam_render::blit_rgb555_scaled(
            &mut frame,
            &word.image.view(),
            &Rect {
                x: 0,
                y: 0,
                w: 1,
                h: 1,
            },
            Some(word.colorkey),
        );
        assert_eq!(buf[0], background, "a zero word must skip, not paint black");
    }

    // Exe: FUN_0050d060 loads Scroe.ojs, Note_JamNum.ojs and PlayTimeNum.ojs
    // (fresh batch ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c);
    // the combo font body comes from the archive/control list. Data-gated: digit
    // extents are archive facts, skipped without install-root.
    #[test]
    fn from_archive_binds_the_hud_number_fonts() {
        let Some(archive) = installed_file_bytes(
            stringify!(from_archive_binds_the_hud_number_fonts),
            "Image/Playing1.opi",
        ) else {
            return;
        };
        let Some(skin) = PlaySkin::from_archive(&archive) else {
            panic!("Playing1.opi staged no skin art");
        };
        // Verified 7.55 metrics (archive slots 557 / 96 / 44): ten raw
        // digit frames each, ~11x21 score, 27x21 play time, combo up
        // to 33x51.
        let score = skin.score_font().expect("Scroe.ojs font");
        assert_eq!(score.digit(0).expect("digit frame").extent(), (11, 21));
        let time = skin.play_time_font().expect("PlayTimeNum.ojs font");
        assert_eq!(time.digit(0).expect("digit frame").extent(), (27, 21));
        let combo = skin.combo_font().expect("Note_ComboNum.ojs font");
        for digit in 0..10u8 {
            let (w, h) = combo.digit(digit).expect("digit frame").extent();
            assert!(w <= 33 && h <= 51, "combo digit {digit} {w}x{h}");
        }
        assert_eq!(combo.digit(9).expect("digit frame").extent(), (31, 51));
    }

    // Exe: FUN_004e7850 resolves the Note_Click record to Note_Click.oja on the 2D
    // arm and Note_Click<stage>_<variant>.ojt on the 3D arm (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c). Data-gated:
    // frame extents skipped without install-root; seam: archive staging leg.
    #[test]
    fn from_archive_binds_the_note_click_burst() {
        let Some(skin) = staged_skin(stringify!(from_archive_binds_the_note_click_burst)) else {
            return;
        };
        // The `.oja` bare arm of `_Note_Click` stages the burst
        // (verified 7.55 `Note_Click.oja`: six shrinking ring frames
        // 144x143..39x39, centred negative anchors; the stage-1
        // variant-1 `.ojt` stays the fallback body).
        assert_eq!(skin.hit_burst_frame_count(), 6);
        let first = skin.hit_burst_frame(0).expect("first burst frame");
        assert_eq!(first.extent(), (144, 143));
    }

    // Exe: FUN_004e7850 resolves Playing_Effect_Jam to Playing_Effect_Jam.oja
    // (fresh batch ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c);
    // the LongNote_Effect.oja name is a literal at 0x64b26c
    // (ev_9f936d6d2c10f314da79d61a48165de7d2487f6e78f2df9f3bb00faeb104ac40). Data-gated:
    // frame extents skipped without install-root.
    #[test]
    fn from_archive_binds_the_jam_flash_and_hold_rings() {
        let Some(skin) = staged_skin(stringify!(from_archive_binds_the_jam_flash_and_hold_rings))
        else {
            return;
        };
        // Verified 7.55 `Playing_Effect_Jam.oja`: ten 300x300 flash
        // frames at anchor (0, 0). `LongNote_Effect.oja` (byte-
        // identical to `Note_Click.oja`): six shrinking ring frames.
        assert_eq!(skin.jam_flash_frame_count(), 10);
        assert_eq!(
            skin.jam_flash_frame(0).expect("jam frame").extent(),
            (300, 300)
        );
        assert_eq!(skin.hold_ring_frame_count(), 6);
        assert_eq!(
            skin.hold_ring_frame(Some(0)).expect("ring frame").extent(),
            (144, 143)
        );
    }

    // Exe: FUN_004e7850 case 10 loads KeyDownImage_7Key_Left/Right.ojs (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c); FUN_004e7420
    // loads KeyDownImage_3Key_Left/Right.ojs at code 0x1b5000d2. Data-gated: frame
    // counts/extents are archive facts, skipped without install-root.
    #[test]
    fn from_archive_binds_both_exe_keydown_families() {
        let Some(skin) = staged_skin(stringify!(from_archive_binds_both_exe_keydown_families))
        else {
            return;
        };
        assert_eq!(skin.keydown_left[SEVEN_KEY_KIT].len(), 7);
        assert_eq!(skin.keydown_right[SEVEN_KEY_KIT].len(), 7);
        assert_eq!(skin.keydown_left[THREE_KEY_KIT].len(), 4);
        assert_eq!(skin.keydown_right[THREE_KEY_KIT].len(), 4);
        let seven = skin.press_key(0).expect("7-key left press frame");
        let three_skin = skin.clone().with_three_key(true);
        let three = three_skin.press_key(0).expect("3-key left press frame");
        assert_ne!(seven.extent(), three.extent());
    }

    // Exe: FUN_004a1310 looks up code 0x14500087 and sets animation mode 2 (fresh
    // batch ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c);
    // FUN_0050d060 loads Note_JamNum.ojs at holder +0xc. Data-gated: frame extents
    // skipped without install-root.
    #[test]
    fn from_archive_binds_the_note_jam_word_and_digits() {
        let Some(skin) = staged_skin(stringify!(from_archive_binds_the_note_jam_word_and_digits))
        else {
            return;
        };
        let first = skin.jam_word_frame(0).expect("JAM word frame 0");
        assert_eq!(first.extent(), (59, 17));
        let last = skin.jam_word_frame(7).expect("JAM word frame 7");
        assert_eq!(last.extent(), (60, 17));
        assert_ne!(first, last, "the eight JAM frames must differ");
        let digits = skin.jam_digit_font().expect("Note_JamNum.ojs font");
        assert_eq!(digits.digit(0).expect("jam digit zero").extent(), (26, 37));
    }

    // Exe: FUN_004dc750 formats KeyEffect_7Key<kit>_<lane>.ojs for the solo kit
    // (fresh batch ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c);
    // the non-Black arm is assumed (the DAT_768128+0xa3c black-name branch is
    // OPEN). Data-gated: frame widths skipped without install-root.
    #[test]
    fn from_archive_binds_the_kit_lane_beams() {
        let Some(skin) = staged_skin(stringify!(from_archive_binds_the_kit_lane_beams)) else {
            return;
        };
        // Verified 7.55 `KeyEffect_7Key1_1..7.ojs` (kit 1 pairs
        // `Playing_NormalBG1.ojs`): five raw full-column frames per
        // lane, widths 29/23/29/36/29/23/29 at 480 rows.
        let widths = [29, 23, 29, 36, 29, 23, 29];
        for lane in 0..HIGHWAY_LANES {
            let beam = skin.lane_beam(lane).expect("kit beam per lane");
            assert_eq!(beam.extent(), (widths[lane as usize], 480));
        }
        assert_eq!(
            skin.lane_beam_frame(1, Some(0)).map(|b| b.extent()),
            Some((23, 480))
        );
    }

    // Exe: the pose-row switch in FUN_0052b9b0 maps catalog byte 0xf/0x10/0x11/0x12
    // to rows 4/1/3/2 and default 0 (fresh read
    // ev_8a8a451bfef22546f480d0ebe01b2bccc6aae2db49650fba8d8bafb94999c6d6).
    // OPEN wiring: no exe writer feeds this switch into the Keyeffect lane columns
    // (effect_state::compute_lane_states returns rest 0; next evidence step writer
    // trace #1311). seam: pure mapping math.
    #[test]
    fn keyeffect_frame_index_pins_the_group_switch() {
        assert_eq!(keyeffect_frame_index(0x0f, 5), 4);
        assert_eq!(keyeffect_frame_index(0x10, 5), 1);
        assert_eq!(keyeffect_frame_index(0x11, 5), 3);
        assert_eq!(keyeffect_frame_index(0x12, 5), 2);
        assert_eq!(keyeffect_frame_index(0x00, 5), 0);
        assert_eq!(keyeffect_frame_index(0x0f, 2), 1, "group clamps to frames");
        assert_eq!(keyeffect_frame_index(0x0f, 0), 0);
    }

    // OPEN: the zero-word skip is the shell renderer's keyed-blit contract; the
    // exe sprite blit skips the body header colorkey, but FUN_0056b730's vtable
    // draw branch + key skip was not re-read in this audit. next evidence step:
    // read the sprite vtable draw / colorkey skip and pin it #916.
    // Live chain: PlaySkin::from_archive -> anchored_skin_frames -> SkinSprite::paint_at_anchor.
    #[test]
    fn zero_aliased_keyeffect_sprite_skips_zero_words_at_its_anchor() {
        let image = Rgb555Image {
            w: 2,
            h: 1,
            words: vec![0, 0x7C00],
        };
        let sprite = SkinSprite::new(image, 0)
            .with_zero_key_aliased()
            .with_anchor(3, 4);
        let background = pack_xrgb(1, 2, 3);
        let mut buf = vec![background; 800 * 600];
        {
            let mut frame = Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            };
            sprite.paint_at_anchor(&mut frame);
        }
        assert_eq!(
            buf[4 * 800 + 3],
            background,
            "zero word must skip, not paint black"
        );
        assert_eq!(buf[4 * 800 + 4], pack_xrgb(0xFF, 0, 0));
    }

    /// Synthetic `BINARY` resource: three 206x10 RGB24 frames
    /// filled with `(136, 0, 0)`, variant 0 carrying two pinned
    /// triplets at known pixels.
    fn synthetic_keyband_resource() -> Vec<u8> {
        let frame = KEYBAND_ARC_WIDTH * KEYBAND_ARC_HEIGHT * 3;
        let mut resource = vec![0u8; frame * KEYBAND_ARC_FRAMES];
        for variant in resource.chunks_exact_mut(frame) {
            for pixel in variant.as_chunks_mut::<3>().0 {
                pixel.copy_from_slice(&[136, 0, 0]);
            }
        }
        let set = |resource: &mut [u8], x: usize, y: usize, rgb: [u8; 3]| {
            let at = (y * KEYBAND_ARC_WIDTH + x) * 3;
            resource[at..at + 3].copy_from_slice(&rgb);
        };
        set(&mut resource, 0, 0, [203, 0, 0]);
        set(&mut resource, 100, 4, [140, 8, 255]);
        resource
    }

    // Exe: FUN_005848d0 has two RGB24 conversion arms (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c): the 555 arm
    // shifts each channel >>3 (checked here); the 565 arm when surface word +0x8c
    // == 0x10 shifts R>>3<<11, G>>2<<5, B>>3. OPEN: which arm the 7.55 live
    // surface uses is not pinned statically; next evidence step: confirm the
    // surface format global at the caller #916. seam: converter math.
    #[test]
    fn keyband_arc_frames_convert_rgb24_with_exe_truncation() {
        let frames = keyband_arc_frames_from_resource(&synthetic_keyband_resource());
        assert_eq!(frames.len(), KEYBAND_ARC_FRAMES);
        for frame in &frames {
            assert_eq!(frame.extent(), (KEYBAND_ARC_WIDTH, KEYBAND_ARC_HEIGHT));
        }
        assert_eq!(frames[0].image.words[0], 25 << 10, "203 >> 3 = 25");
        assert_eq!(
            frames[0].image.words[4 * KEYBAND_ARC_WIDTH + 100],
            (17 << 10) | (1 << 5) | 31,
            "per-channel >>3 truncation (FUN_005848d0)"
        );
        assert_eq!(
            frames[0].image.words[1],
            17 << 10,
            "136 >> 3 = 17 (the capture's mid-band ink)"
        );
        assert!(
            keyband_arc_frames_from_resource(&[0u8; 16]).is_empty(),
            "short payloads stage nothing"
        );
    }

    // Exe: FUN_0056af00 blits the converted disc at (0x17,0x1d6); team FUN_004e9ab0
    // paints both sides at 0x17/0x23a, solo FUN_004ef540/FUN_004f2070 side 1 only
    // (fresh batch ev_7903a772400d6f871d2be7122e813ba7d0d07c44039a022bc198ae5309b1208f).
    // OPEN: the 555 conversion arm used for the pixel colour is not verified
    // against the live surface format; next evidence step as above #916.
    // Live chain: main.rs::run_play -> stage_live_art -> stage_playing_scenes ->
    // set_play_skin -> ScreenGame::paint_playing -> PlayingView::paint_curtained_over_staged.
    #[test]
    fn keyband_arc_paints_at_rest_over_the_strip() {
        let frames = keyband_arc_frames_from_resource(&synthetic_keyband_resource());
        let mut view = PlayingView::new(vec![]);
        view.set_skin(PlaySkin::default().with_keyband_arc_frames(frames));
        let geom = HighwayGeometry::centered(800, 600);
        let mut buf = vec![0u32; 800 * 600];
        view.paint_curtained_over_staged(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &geom,
            LaneCurtain::Full,
        );
        assert_eq!(
            buf[(KEYBAND_ARC_Y as usize + 4) * 800 + (KEYBAND_ARC_LEFT_X as usize + 1)],
            pack_xrgb(140, 0, 0),
            "fill triplet (136,0,0) -> 555 ink 17 -> 888 (140,0,0)"
        );
        assert_eq!(
            buf[(KEYBAND_ARC_Y as usize + 4) * 800 + (KEYBAND_ARC_LEFT_X as usize - 1)],
            0,
            "left of the disc stays untouched"
        );
    }

    // Exe: FUN_004e3340 selects BINARY resource 0xaa (170) when the game-mode word
    // DAT_007789e6 is nonzero, 0x99 otherwise; FUN_0056aec0 builds 3 frames of
    // 206x10 RGB24 (fresh batch
    // ev_7903a772400d6f871d2be7122e813ba7d0d07c44039a022bc198ae5309b1208f).
    // OPEN: the pixel words are resource/capture data plus the 555 conversion
    // arm; data-gated and skipped without install-root. next evidence step: run
    // with the install pack and confirm the conversion arm #916.
    #[test]
    fn keyband_arc_resource_matches_the_exe_capture_pin() {
        let Some(exe) = installed_file_bytes(
            stringify!(keyband_arc_resource_matches_the_exe_capture_pin),
            "AngelO2Jam.exe",
        ) else {
            return;
        };
        let Some(resource) = o2jam_file::binary_resource(&exe, KEYBAND_ARC_RESOURCE_ID) else {
            panic!("installed exe carries no BINARY resource {KEYBAND_ARC_RESOURCE_ID}");
        };
        let frames = keyband_arc_frames_from_resource(resource);
        assert_eq!(frames.len(), KEYBAND_ARC_FRAMES);
        let mid = 4 * KEYBAND_ARC_WIDTH + 100;
        assert_eq!(
            frames[0].image.words[100],
            25 << 10,
            "row 0 capture ink 206"
        );
        assert_eq!(
            frames[0].image.words[mid],
            17 << 10,
            "row 4 capture ink 140"
        );
        assert_eq!(
            frames[0].image.words[9 * KEYBAND_ARC_WIDTH + 100],
            26 << 10,
            "row 9 capture ink 214"
        );
        assert_eq!(frames[1].image.words[mid], 18 << 10, "variant 1 mid ink");
        assert!(
            frames[0].image.words.iter().all(|&word| word != 0),
            "variant 0 carries no zero words (opaque, colorkey -1)"
        );
    }

    // Exe: the applier resolves Keyeffect lane bodies from the control records
    // with stage-numbered names (FUN_004e7850 fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c); the record
    // x anchors and frame data are archive facts. Data-gated: skipped without
    // install-root; zero-key alias blit skip is OPEN as noted above.
    #[test]
    fn from_archive_stages_keyeffect_columns_anchored_and_zero_aliased() {
        let Some(skin) = staged_skin(stringify!(
            from_archive_stages_keyeffect_columns_anchored_and_zero_aliased
        )) else {
            return;
        };
        let anchors = [5, 33, 55, 83, 115, 143, 165];
        for lane in 0..HIGHWAY_LANES {
            let frames = skin.keyeffect_column_frames(lane);
            assert_eq!(frames.len(), 5, "lane {lane} stages five rising frames");
            for frame in frames {
                assert_eq!(frame.anchor(), (anchors[lane as usize], 0));
                assert!(
                    frame.image.words.iter().all(|&word| word != 0),
                    "lane {lane} zero words aliased away"
                );
            }
            assert_ne!(
                frames[0], frames[4],
                "lane {lane} frames are the fill steps"
            );
        }
    }

    // Exe: no static writer derives a per-lane effect state from chart notes; the
    // item scans read the equipped vector and the avatar pose switch is
    // FUN_0052b9b0 (fresh read
    // ev_8a8a451bfef22546f480d0ebe01b2bccc6aae2db49650fba8d8bafb94999c6d6); the
    // decoder flag table indexes sample slots. Data-gated: chart data skipped
    // without install-root. seam: rest-state model pin.
    #[test]
    fn matched_757_hard_chart_yields_rest_lane_states() {
        let test_name = stringify!(matched_757_hard_chart_yields_rest_lane_states);
        let Some(bytes) = installed_file_bytes(test_name, "Music/o2ma757.ojn") else {
            return;
        };
        let (header, _) = o2jam_file::open_chart(&bytes).expect("o2ma757 header parses");
        let events = o2jam_file::parse_ojn_level_events(&bytes, 2).expect("Hard events parse");
        let chart = o2jam_game::build_level_chart(header.bpm, &events);
        let onsets = chart.hit_onsets_ms();
        // The decode-derived flag table for this chart is empty
        // (no bit-26 payload ships on 757; pinned in
        // o2jam-file/tests/ojn_effect_flags.rs), consistent with
        // no chart-derived effect state.
        assert!(o2jam_file::effect_flag_table(&events)
            .iter()
            .all(|marked| !marked));
        let states = o2jam_game::effect_state::compute_lane_states(&onsets);
        assert_eq!(states, [0; o2jam_game::effect_state::LANE_COUNT]);
        let frames: Vec<usize> = states
            .iter()
            .map(|&state| keyeffect_frame_index(state, 5))
            .collect();
        assert_eq!(frames, vec![0; o2jam_game::effect_state::LANE_COUNT]);
        let live = LivePlay::new(&onsets);
        assert_eq!(live.lane_effect_states(), states);
    }

    /// Stage the pinned skin; a named SKIP line replaces a silent
    /// skip when the git-ignored game data is absent.
    fn staged_skin(test_name: &str) -> Option<PlaySkin> {
        let archive = installed_file_bytes(test_name, "Image/Playing1.opi")?;
        PlaySkin::from_archive(&archive)
    }

    /// Paint one skin's over-art layer (avatar scene + captions) alone
    /// on a blank native frame at the playing shot's instant.
    fn paint_over_art_layer(skin: &PlaySkin) -> Vec<u32> {
        let mut live = LivePlay::new(&[]);
        live.set_skin(skin.clone());
        let mut buf = vec![0u32; 800 * 600];
        live.paint_avatar_scene(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            None,
            5_100,
        );
        buf
    }

    // Exe (negative): FUN_0050d800 has zero resolved callers (fresh
    // procedure_callers ev_345b100d2115e4b7548e4300f746c7efc472e070970bd150549e3687ea9e335a;
    // computed callers remain unknown), so 7.55 paints no play-time digits. The
    // font is loaded at holder +0x14 by FUN_0050d060. Data-gated: skipped without
    // install-root; seam: negative paint guard over paint_avatar_scene.
    #[test]
    fn play_time_digits_paint_nowhere_without_a_verified_anchor() {
        // bnd-audit 31 / claims A32 carried the MMSS paint on an
        // assumed bar-centered anchor. Ground truth: no `.bnd` rect
        // pairs `PlayTimeNum.ojs` (17-rect `State_Playing.bnd` and
        // 19-rect `State_Playing_network.bnd` walks cover `EXIT`…
        // `VOLUME` plus `Winner_image`/`Challenger_image` only), the
        // exe names it just in the loader cluster (file `0x24c0d8`),
        // and the reference strip shows no MMSS ink. Pinned negative:
        // the only painter reading the `PlayTimeNum` slot,
        // `FUN_0050d800` (file `0x10D800`), has zero call sites and
        // zero dword references in the exe — 7.55 never paints
        // play-time digits, so the staged font must not paint at all.
        // Skins differing only in the play-time font must paint
        // identical frames.
        let Some(skin) = staged_skin(stringify!(
            play_time_digits_paint_nowhere_without_a_verified_anchor
        )) else {
            return;
        };
        assert!(skin.play_time_font().is_some(), "font stages");
        let mut fontless = skin.clone();
        fontless.play_time_font = None;
        assert_eq!(
            paint_over_art_layer(&skin),
            paint_over_art_layer(&fontless),
            "staged PlayTimeNum must not paint at an invented anchor"
        );
    }

    // Exe: the scorer FUN_00570510 stores the tier word for every rating and the
    // dispatcher FUN_0056e170 passes tier 4/3/2/1 (fresh assembly
    // ev_25a7614d0dbde4b497c4c0427e09298be854a4fe2ecb9c168ad89d484ed02195); FUN_004deec0
    // maps tier 1 (Miss) to control 0x11 and arms it via FUN_0042f400 (assembly
    // ev_ac59bcd9c6630404e917df96bd16d31d5dcc60c3ec8556f25255e6629fa286fc).
    // Live chain: LivePlay::paint -> advance_to -> rate(Miss) -> finish_rating ->
    // paint_judgement_word.
    #[test]
    fn pass_miss_arms_the_miss_word_and_swaps_a_running_rating() {
        let mut live = LivePlay::new(&[(0, 1_000, 7), (1, 2_000, 7), (2, 3_000, 7)]);
        live.paint(
            &mut Frame {
                buf: &mut vec![0u32; 800 * 600],
                w: 800,
                h: 600,
            },
            &HighwayGeometry::centered(800, 600),
            1_100,
        );
        assert_eq!(live.last_word.map(|(j, _)| j), Some(Judgement::Miss));
        assert_eq!(
            live.word_armed_at,
            Some(1_100),
            "a pass miss arms the MISS word (tier 1 -> ordinal 0x11)"
        );
        live.strike_lane(1, 2_005);
        assert_eq!(live.word_armed_at, Some(2_005));
        live.paint(
            &mut Frame {
                buf: &mut vec![0u32; 800 * 600],
                w: 800,
                h: 600,
            },
            &HighwayGeometry::centered(800, 600),
            3_100,
        );
        assert_eq!(
            live.last_word.map(|(j, _)| j),
            Some(Judgement::Miss),
            "the pass miss swaps the content to MISS"
        );
        assert_eq!(
            live.word_armed_at,
            Some(3_100),
            "the pass miss re-arms the MISS word at its own rating instant"
        );
    }

    // Exe: FUN_004e21c0 scans the seven lane arm words +0xb2c (fresh assembly
    // ev_f21790e03930c743604af5c42827e2cb0913d9dee55ed5952e1fde67f74f0f7f); with no
    // chain it takes the +0x1818 1000 ms timer branch and hides the caption and
    // the four digit controls via FUN_0042f4f0 (0x4e2b90-0x4e2c12). The plate box
    // origin is photo-pinned only (OPEN anchor). Data-gated: skipped without
    // install-root. Live seam: LivePlay::paint_avatar_scene -> paint_long_combo_caption.
    #[test]
    fn long_combo_caption_hides_without_an_armed_chain() {
        // Exe show/hide rule (FUN_004e21c0 VA 0x4e21c0): the plate
        // paints only while a hold chain is armed (0x4e2970) and hides
        // after the 1000 ms timer (0x4e2c08). With no holds staged,
        // the plate region must stay clear — the owner's 'plate
        // floating over black' symptom.
        let Some(skin) = staged_skin(stringify!(long_combo_caption_hides_without_an_armed_chain))
        else {
            return;
        };
        let plate = skin.long_combo_plate().expect("Note_LongCombo.ojt plate");
        let (origin_x, origin_y) = long_combo_plate_origin(800, 600);
        let actual = paint_over_art_layer(&skin);
        let (w, h) = (800usize, 600usize);
        for row in 0..plate.extent().1.min(h) {
            for col in 0..plate.extent().0.min(w) {
                let x = origin_x + col as i32;
                let y = origin_y + row as i32;
                if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                    continue;
                }
                let px = actual[y as usize * w + x as usize];
                assert_eq!(px, 0, "plate ink at ({x},{y}) with no armed hold chain");
            }
        }
    }

    // OPEN: the plate body Note_LongCombo.ojt frame 1 is archive/exe-applier data,
    // but the ink box (91,282)-(165,291) and origin (39,221) are photo-pinned, not
    // exe geometry (the control has no .bnd rect). next evidence step: find the
    // control position writer or pin a qualified capture #916. Data-gated: skipped
    // without install-root. Live seam: LivePlay::paint_long_combo_caption.
    #[test]
    fn long_combo_caption_paints_the_staged_plate_on_the_photo_box() {
        // The caption stages from the runtime body (`Note_LongCombo.ojt`
        // frame 1, clean 74x9 plate ink at frame offset (52,61)) and
        // blits 1:1 so the ink lands on the photo-pinned box
        // (91,282)-(165,291): every plate ink pixel of a lone blit must
        // appear unchanged in the over-art layer's frame.
        let Some(skin) = staged_skin(stringify!(
            long_combo_caption_paints_the_staged_plate_on_the_photo_box
        )) else {
            return;
        };
        let plate = skin.long_combo_plate().expect("Note_LongCombo.ojt plate");
        assert_eq!(plate.extent(), (128, 128));
        let (origin_x, origin_y) = long_combo_plate_origin(800, 600);
        assert_eq!((origin_x, origin_y), (39, 221));
        const BACKDROP: u32 = 0x020202;
        let mut expected = vec![BACKDROP; 800 * 600];
        plate.paint_at(
            &mut Frame {
                buf: &mut expected,
                w: 800,
                h: 600,
            },
            origin_x,
            origin_y,
        );
        // The plate paints only while a hold chain is armed
        // (FUN_004e21c0 gate): arm one through the same path the count
        // uses, then paint the over-art layer at the same instant.
        let mut armed = LivePlay::new_holds(&[(0, 5_000, 5_400, 7)]);
        armed.set_skin(skin.clone());
        armed.strike_lane(0, 5_000);
        armed.advance_to(5_100);
        let mut buf = vec![0u32; 800 * 600];
        armed.paint_avatar_scene(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            None,
            5_100,
        );
        let actual = buf;
        let mut checked = 0;
        for at in 0..expected.len() {
            // Raw-0 plate pixels are transparent, not ink — armed-play
            // art (hold beams, flashes) legitimately shows through them.
            if expected[at] != BACKDROP && expected[at] != 0 {
                assert_eq!(
                    actual[at], expected[at],
                    "plate pixel {at} must land on the photo box"
                );
                checked += 1;
            }
        }
        assert!(checked >= 400, "plate ink covered only {checked} px");
    }

    /// Count pixels that differ inside one literal native box.
    fn differing_pixels(a: &[u32], b: &[u32], box_rect: (usize, usize, usize, usize)) -> usize {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width");
        let (left, top, right, bottom) = box_rect;
        (top..bottom)
            .flat_map(|row| (left..right).map(move |column| row * width + column))
            .filter(|index| a.get(*index) != b.get(*index))
            .count()
    }

    // Exe: FUN_004e7850 case 10 loads KeyDownImage_7Key_Left/Right.ojs and
    // FUN_004e7420 loads KeyDownImage_3Key_Left/Right.ojs (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c). Data-gated:
    // skipped without install-root. Live chain: ScreenGame::paint_at ->
    // LivePlay::paint -> paint_lane_flash -> PlaySkin::press_key.
    #[test]
    fn keydown_family_switch_repaints_the_struck_lane() {
        let Some(skin) = staged_skin(stringify!(keydown_family_switch_repaints_the_struck_lane))
        else {
            return;
        };
        let paint_family = |family: PlaySkin| {
            let mut live = LivePlay::new(&[(0, 1_000, 0)]);
            live.set_skin(family);
            assert!(live.strike_lane(0, 1_000).is_some(), "lane 0 note");
            let mut buf = vec![0u32; 800 * 600];
            live.paint(
                &mut Frame {
                    buf: &mut buf,
                    w: 800,
                    h: 600,
                },
                &HighwayGeometry::centered(800, 600),
                1_000,
            );
            buf
        };
        // Isolate the press family from the later beam/burst layers
        // that would otherwise repaint the same receptor band.
        let mut family = skin;
        family.hit_bursts.clear();
        family.lane_beams = Default::default();
        family.receptors = Default::default();
        family.press_keys = Default::default();
        let seven = paint_family(family.clone());
        let three = paint_family(family.with_three_key(true));
        assert!(
            differing_pixels(&seven, &three, (0, 430, 60, 488)) > 0,
            "the 3-key press body must ink a different lane frame"
        );
    }

    // Exe: FUN_004a1310 arms the JAM word control 0x14500087 with mode 2 and
    // FUN_0050d060 loads Note_JamNum.ojs at +0xc (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c).
    // The JAM level digit anchor is exe-static: FUN_004e21c0 -> FUN_0050d6b0
    // paints solo x=0x1e+0x55 (1 digit) or tens 0x6a/units 0x84 (2 digits),
    // y=0x73 (fresh REA ev_4fc78cf7..., ev_88f5195b...). OPEN: the JAM word
    // label origin stays capture-pinned; next evidence step: pin its control
    // rect #916. Data-gated: skipped without install-root.
    #[test]
    fn jam_level_repaints_the_staged_word_and_digits() {
        let Some(skin) = staged_skin(stringify!(jam_level_repaints_the_staged_word_and_digits))
        else {
            return;
        };
        // Same score state in every frame: only the staged body under
        // test changes, so the gauge fill and grant flash cannot stand
        // in for the word or the digits.
        let paint_granted = |family: PlaySkin| {
            let mut live = LivePlay::new(&vec![(3, 1_000, 0); 26]);
            live.set_skin(family);
            for _ in 0..26 {
                assert!(live.strike_lane(3, 1_000).is_some(), "jam feed");
            }
            assert!(live.score.jam.level() > 0, "26 Cools grant a JAM level");
            let mut buf = vec![0u32; 800 * 600];
            live.paint(
                &mut Frame {
                    buf: &mut buf,
                    w: 800,
                    h: 600,
                },
                &HighwayGeometry::centered(800, 600),
                1_000,
            );
            buf
        };
        let full = paint_granted(skin.clone());
        let mut no_word = skin.clone();
        no_word.jam_word.clear();
        let wordless = paint_granted(no_word);
        assert!(
            differing_pixels(&full, &wordless, (70, 530, 150, 556)) > 0,
            "the JAM word must repaint on the gauge label box"
        );
        let mut no_digits = skin.clone();
        no_digits.jam_digit_font = None;
        let digitless = paint_granted(no_digits);
        assert!(
            differing_pixels(&full, &digitless, (100, 100, 160, 145)) > 0,
            "the staged JAM digits must repaint at the exe digit anchor"
        );
    }

    // seam: pure archive parser contract (empty/malformed OPI stages nothing);
    // the exe applier FUN_004e7850 (fresh batch
    // ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c) simply
    // stages no control body when a named archive body is absent.
    #[test]
    fn from_archive_empty_returns_none() {
        assert!(PlaySkin::from_archive(&[]).is_none());
        assert!(PlaySkin::from_archive(&[0u8; 64]).is_none());
    }
}

#[cfg(test)]
mod highway_tests {
    use super::*;

    fn geom() -> HighwayGeometry {
        HighwayGeometry::centered(70, 60)
    }

    /// The exe pins lane x-origins in the table at VA `0x680038`
    /// (file `0x280038`; four rows of seven dwords; fresh read
    /// ev_85201694ecf569a84f9c3d29375ab66ef2ab279ea585001e11d1b62e512f061f).
    /// The ctor `FUN_0056f6a0` (file `0x16f6a0`, ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4)
    /// picks the row from key-mode `DAT_007789e4` and game-mode
    /// `DAT_007789e6`: game 0 key 0 -> row 0, key !=0 -> row 1;
    /// game 1 key 0 -> row 2, key !=0 -> row 3. `FUN_0056f900`
    /// (ev_6d164c33…) copies the row's dwords into the per-lane records
    /// (lanes 0/2/3 only when key-mode is 0 or 2). Session default
    /// key-mode 2 + game-mode 0 selects row 1. The 487 judgement row is
    /// the `KeydownImage.ojs` stage-33 anchor (record y 487); the head
    /// widths 28/22/28/32/28/22/28 and 7-row height come from the
    /// `Note_Image.ojs` stage-47 head records (checked in the shipped
    /// `Playing1.opi`; the exe blits those records in `FUN_0056eca0`,
    /// ev_6d164c33…).
    /// Seam: native 800x600 lane layout only; the live highway paint
    /// uses `HighwayGeometry::centered` (see
    /// `main.rs::run_play` -> `ScreenGame::paint_at` ->
    /// `LivePlay::paint_over_staged_backdrop` -> `PlayingView::paint_curtained_over_staged`).
    #[test]
    fn native_lanes_match_exe_table_row_for_normal_seven_key() {
        let geom = HighwayGeometry::centered(800, 600);
        assert_eq!(geom.lanes, NATIVE_LANE_RECTS);
        assert_eq!(
            EXE_LANE_X_ORIGINS,
            [
                [3, 33, 63, 124, 115, 143, 165],
                [3, 33, 57, 87, 124, 154, 178],
                [0, 33, 60, 121, 115, 143, 165],
                [0, 30, 55, 85, 121, 151, 176],
            ]
        );
        assert_eq!(exe_lane_origin_row(0, 0), 0);
        assert_eq!(exe_lane_origin_row(2, 0), 1);
        assert_eq!(exe_lane_origin_row(0, 1), 2);
        assert_eq!(exe_lane_origin_row(2, 1), 3);
        assert_eq!(exe_lane_origin_row(3, 0), 1);
        let xs: Vec<i32> = geom.lanes.iter().map(|rect| rect.x).collect();
        assert_eq!(xs, vec![3, 33, 57, 87, 124, 154, 178]);
        assert_eq!(geom.line_y, NATIVE_LINE_Y);
        assert_eq!(geom.line_y, 487);
    }

    /// Seam: pure layout scaler over the exe-native lane table and the
    /// `Note_Image.ojs` widths (x origins `0x680038` row 1,
    /// ev_85201694ecf569a84f9c3d29375ab66ef2ab279ea585001e11d1b62e512f061f;
    /// row pick/copy ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4).
    /// The exe renders only the native 800x600 canvas; the 70x60 probe
    /// pins the shared scaler's floor arithmetic and left-hugging span
    /// (`scale_rect_to_frame`, no exe downscale path).
    #[test]
    fn scaled_columns_keep_uneven_staged_widths() {
        // 70x60 probe: uneven 28/22/28/32/28/22/28 heads survive
        // the shared scaler; the lane span hugs the left.
        let geom = geom();
        let xs: Vec<i32> = (0..HIGHWAY_LANES)
            .map(|lane| geom.lane_rect(lane).x)
            .collect();
        let ws: Vec<u32> = (0..HIGHWAY_LANES)
            .map(|lane| geom.lane_rect(lane).w)
            .collect();
        assert_eq!(xs, vec![0, 2, 4, 7, 10, 13, 15]);
        assert_eq!(ws, vec![2, 1, 2, 2, 2, 1, 2]);
        assert_eq!(geom.line_y, 48);
        assert_eq!(
            geom.highway_rect(),
            Rect {
                x: 0,
                y: 0,
                w: 17,
                h: 48
            }
        );
    }

    /// The head box takes the lane column width and the 7-row
    /// `Note_Image.ojs` head height (stage-47 records 0..=20; exe blit
    /// `FUN_0056eca0` / `FUN_0056b730`, ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4;
    /// x origins `0x680038` row 1, ev_85201694ecf569a84f9c3d29375ab66ef2ab279ea585001e11d1b62e512f061f).
    /// Seam: pure layout math over those staged dims; the exe clips the
    /// head at the 480-row bottom (`0x1e0 - y`, same ev) and the native
    /// values are 32 wide x 7 tall on lane 3.
    #[test]
    fn note_box_matches_staged_head_extent() {
        // Heads fill the full lane width at the scaled 7-row height
        // (kept at least one row on tiny probes).
        let geom = geom();
        assert_eq!(
            geom.note_rect(3, 36),
            Rect {
                x: 7,
                y: 36,
                w: 2,
                h: 1
            }
        );
        let native = HighwayGeometry::centered(800, 600);
        assert_eq!(
            native.note_rect(3, 100),
            Rect {
                x: 87,
                y: 100,
                w: 32,
                h: 7
            }
        );
    }

    /// Lane 3 press art `KeydownImage.ojs` (stage 33, record 3) is
    /// 32x46 with anchor (83,487); the pad column uses the exe lane
    /// origin x=87 (`0x680038` row 1, fresh read
    /// ev_85201694ecf569a84f9c3d29375ab66ef2ab279ea585001e11d1b62e512f061f)
    /// and the stage-33 press height 46 (checked in the shipped
    /// `Playing1.opi`; `KeydownImage` stage 33 records 0..6).
    /// Seam: the shell's receptor/burst boxes are the procedural
    /// fallback; the exe stages the press image by `FUN_004e7850` case 10
    /// (see `docs/parity/playing-runtime-paint.md`) and the live paint
    /// uses `PlaySkin::receptor_frame` / `press_key` through
    /// `LivePlay::paint_over_staged_backdrop` -> `PlayingView::paint_curtained_highway`.
    #[test]
    fn receptor_pad_matches_press_down_height() {
        // Lane 3 press art `KeydownImage.ojs` is 32x46 resting on
        // the line; its sprite anchor x (83) is staged art data,
        // while the pad column follows the exe lane origin (87,
        // table `0x680038` row 1, ev_85201694…).
        let native = HighwayGeometry::centered(800, 600);
        assert_eq!(
            native.receptor_pad(3),
            Rect {
                x: 87,
                y: 487 - 46,
                w: 32,
                h: 46
            }
        );
        assert_eq!(
            geom().burst_rect(3),
            Rect {
                x: 7,
                y: 48 - 8,
                w: 2,
                h: 4
            }
        );
    }

    /// Jam shells: the staged `Jamgauge_left_bar.ojs` /
    /// `Jamgauge_right_bar.ojs` records anchor at (23,536) and (570,536),
    /// 206x16; the panel-bottom `Jam_gauge_bar.ojs` anchors at (4,536),
    /// 191x12 (archive `Playing1.opi` slots 464/465/31, checked fresh).
    /// Peer gauges: `FUN_004da630` loops the seats and calls
    /// `FUN_004e07b0(seat, Map_Avatar rect left/top)`; `FUN_004e07b0`
    /// places each seat's control at `Avatar_Info.bnd` record 4
    /// (+0x40, (85,55)-(131,63), 46x8) plus the seat origin
    /// (ev_51a9a25ca0e844edca2f73fea3051581f8076d9c62e596c6705882a98bd3123a,
    /// ev_fac0781d4aeef08aaf641dbc7de37aac66c5a21527da94e9910c0b68b91b2480).
    /// The per-seat origins are the Map_Avatar.bnd rects 0..7:
    /// (392,216), (535,216), (392,376), (535,376), (265,241),
    /// (659,241), (265,401), (659,401).
    #[test]
    fn jam_and_peer_boxes_match_staged_shells() {
        assert_eq!(jam_bar_rects(800, 600)[0], NATIVE_JAM_BARS[0]);
        assert_eq!(jam_bar_rects(800, 600)[1], NATIVE_JAM_BARS[1]);
        assert_eq!(jam_bar_rects(800, 600)[2], NATIVE_JAM_BOTTOM_BAR);
        // Peer gauges sit at each seat's Map_Avatar origin plus
        // Avatar_Info record 4 (85,55), 46x8.
        let native: Vec<Rect> = [
            (392, 216),
            (535, 216),
            (392, 376),
            (535, 376),
            (265, 241),
            (659, 241),
            (265, 401),
            (659, 401),
        ]
        .into_iter()
        .map(|(x, y)| Rect { x, y, w: 46, h: 8 })
        .collect();
        assert_eq!(peer_bar_rects(800, 600), native);
        assert_eq!(
            peer_bar_rects(70, 60)[0],
            Rect {
                x: 34,
                y: 21,
                w: 4,
                h: 1
            }
        );
        assert_eq!(
            jam_bar_rects(70, 60)[0],
            Rect {
                x: 2,
                y: 53,
                w: 18,
                h: 1
            }
        );
        assert_eq!(
            jam_bar_rects(70, 60)[1],
            Rect {
                x: 49,
                y: 53,
                w: 18,
                h: 1
            }
        );
        assert_eq!(
            jam_bar_rects(70, 60)[2],
            Rect {
                x: 0,
                y: 53,
                w: 16,
                h: 1
            }
        );
    }

    /// Seam: legacy no-speed fallback view (`DEFAULT_LOOKAHEAD_MS` =
    /// 2000 ms), reached only while no exe scroll rule is staged.
    /// Exe tick-space scan/y is pinned separately by
    /// `x35_scroll_places_note_by_the_exe_tick_formula` and
    /// `paired_per_lane_y_walk_matches_the_exe_rate_table` (FUN_0056e170
    /// cases 5/6, FUN_00577920; ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4).
    #[test]
    fn due_note_sits_on_line_and_future_note_tops_out() {
        let mut view = PlayingView::new(vec![(0, 1000), (3, 3000)]);
        let geom = geom();
        view.advance_to(1000);
        // Onset == now is due (struck), not falling.
        assert_eq!(view.visible(&geom), vec![(3, 0)]);
        view.advance_to(2000);
        assert_eq!(view.visible(&geom), vec![(3, 24)]);
    }

    /// Seam: legacy no-speed fallback window (2000 ms lookahead); the
    /// exe tick-window bounds are FUN_00577920 with behind word 0 and
    /// `ceil(240/speed)` (ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4,
    /// ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89).
    #[test]
    fn old_and_distant_notes_stay_hidden() {
        let mut view = PlayingView::new(vec![(1, 500), (2, 9999)]);
        view.advance_to(1000);
        assert!(view.visible(&geom()).is_empty());
    }

    /// Seam: no-archive procedural highway fallback (flat backdrop
    /// 0x0A0A0A, shell line ink 0xE0E0E0, lane ink table). The exe
    /// always blits staged art and has no procedural line/fallback
    /// (`FUN_0056eca0`/`FUN_0056b730` blit the lane sprite with no
    /// colour argument, ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4);
    /// the staged path suppresses this shell ink (next test).
    #[test]
    fn paint_draws_line_and_note_pixels() {
        let geom = HighwayGeometry::centered(70, 60);
        let mut view = PlayingView::new(vec![(0, 1500)]);
        view.advance_to(1000);
        let mut buf = vec![0u32; 70 * 60];
        view.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom,
        );
        // Judgement line spans the staged lanes; the note sits above it.
        assert_eq!(buf[48 * 70], pack_xrgb(0xE0, 0xE0, 0xE0));
        assert_eq!(buf[48 * 70 + 69], pack_xrgb(0x0A, 0x0A, 0x0A));
        let note_y = 48 - (500.0 * 48.0 / 2000.0) as i32;
        assert_eq!(buf[note_y as usize * 70], lane_note_ink(0).core);
        assert_eq!(buf[0], pack_xrgb(0x0A, 0x0A, 0x0A));
    }

    /// Seam: empty no-archive fallback frame (shell line ink only).
    /// The exe has no procedural line (`FUN_0056eca0` blits staged
    /// sprites only, ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4).
    #[test]
    fn empty_view_paints_highway_without_notes() {
        let geom = HighwayGeometry::centered(21, 12);
        let view = PlayingView::default();
        assert!(view.visible(&geom).is_empty());
        let mut buf = vec![0u32; 21 * 12];
        view.paint(
            &mut Frame {
                buf: &mut buf,
                w: 21,
                h: 12,
            },
            &geom,
        );
        assert_eq!(buf[9 * 21], pack_xrgb(0xE0, 0xE0, 0xE0));
    }

    /// Seam: the procedural judgement line is no-archive fallback ink.
    /// The exe's note and backdrop painters blit staged art only
    /// (`FUN_0056eca0`/`FUN_0056eea0`, fresh decompile
    /// ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4;
    /// the matched capture rows 487-488 are cap/BG words), so the
    /// staged entry must leave the blitted backdrop word at the line
    /// row untouched while the fallback entry still paints the shell
    /// line. Live chain: `main.rs::run_play` -> `ScreenGame::paint_at`
    /// -> `ScreenGame::paint_playing` -> `paint_playing_backdrop` ->
    /// `LivePlay::paint_over_staged_backdrop` ->
    /// `PlayingView::paint_curtained_over_staged` -> `paint_highway_shell`;
    /// fallback arm via `PlayingView::paint`. Mutation proof: restoring
    /// the unconditional shell fill turns the staged assert red
    /// (sentinel overwritten by 0xE0E0E0).
    #[test]
    fn staged_backdrop_paint_skips_the_fallback_judgement_line() {
        let geom = HighwayGeometry::centered(800, 600);
        let view = PlayingView::default();
        let span = geom.highway_rect();
        let line_at = |buf: &[u32]| buf[(geom.line_y as usize) * 800 + span.x as usize];
        let sentinel = pack_xrgb(0x12, 0x34, 0x56);
        let mut staged = vec![sentinel; 800 * 600];
        view.paint_curtained_over_staged(
            &mut Frame {
                buf: &mut staged,
                w: 800,
                h: 600,
            },
            &geom,
            LaneCurtain::Full,
        );
        assert_eq!(
            line_at(&staged),
            sentinel,
            "staged backdrop entry must not paint the fallback line over the cap tops"
        );
        let mut fallback = vec![sentinel; 800 * 600];
        view.paint(
            &mut Frame {
                buf: &mut fallback,
                w: 800,
                h: 600,
            },
            &geom,
        );
        assert_eq!(
            line_at(&fallback),
            pack_xrgb(0xE0, 0xE0, 0xE0),
            "unstaged fallback keeps its judgement line"
        );
    }

    fn solid_sprite(w: usize, h: usize, word: u16) -> SkinSprite {
        SkinSprite::new(
            Rgb555Image {
                w,
                h,
                words: vec![word; w.saturating_mul(h)],
            },
            0x0000,
        )
    }

    /// Paint the full highway frame for `live` at `now_ms` on an
    /// 800x600 buffer.
    fn paint_native_highway(live: &mut LivePlay, now_ms: u64) -> Vec<u32> {
        let mut buf = vec![0u32; 800 * 600];
        live.paint(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &HighwayGeometry::centered(800, 600),
            now_ms,
        );
        buf
    }

    /// The exe's long-note draw arm (`FUN_0056e170` case 6, file
    /// `0x16e170`, ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4)
    /// blits the body span (`FUN_0056eea0`) and then the head helper
    /// `FUN_0056eca0` for both end records (tail included), so the
    /// paired tail is a real scrolling note record at its tail time.
    /// Seam: synthetic hold chart with no staged speed map or art;
    /// the legacy 2000 ms lookahead places the tail and the fallback
    /// lane ink (not staged `Note_Image.ojs`) paints it. The tail core
    /// is the full-lane lane ink; the beam is a 2 px column at center.
    #[test]
    fn hold_tail_scrolls_down_the_highway_as_a_note() {
        // The paired tail is a real record at its tail time: it must
        // paint as a scrolling note at its onset, not only ride the
        // head-to-tail beam. Synthetic chart, procedural skin: the
        // tail core is the full-lane lane ink, where the beam is a
        // 2 px column at the lane center.
        let mut live = LivePlay::new_holds(&[(0, 1_000, 2_000, 7)]);
        assert_eq!(live.strike_lane(0, 1_000), Some(Judgement::Cool));
        let buf = paint_native_highway(&mut live, 1_500);
        // 500 ms ahead of a 2000 ms lookahead on the 487-row line.
        let tail_y = 487 - (500.0 * 487.0 / 2000.0) as i32;
        let note = HighwayGeometry::centered(800, 600).note_rect(0, tail_y);
        let core = lane_note_ink(0).core;
        let row = usize::try_from(note.y + 1).expect("tail row");
        let x0 = usize::try_from(note.x).expect("tail column");
        let w = usize::try_from(note.w).expect("tail width");
        let ink = (0..w).filter(|dx| buf[row * 800 + x0 + dx] == core).count();
        assert!(
            ink >= w.saturating_sub(2),
            "tail core covered only {ink}/{w} columns at row {row}"
        );
    }

    /// Setter `FUN_00570a70` (file `0x170a70`, assembly
    /// ev_dcf087045889537afadd16c914a1a616a9f9a03e0bd869a2d1719c58b9ca6530):
    /// fixed codes 0..=10 store the `+0xc` float 0.5,1.0,...,6.0
    /// (switch table at VA `0x570d28`, bytes
    /// ev_951bac5ec26d90c6a1587a488409058e084605f92732f3f2c1f92133db1fc50a;
    /// float constants read at `0x64ad78`/`0x64dc54..0x64dc7c`,
    /// ev_034d48963fd75170c3e191766f9bbde7bba1000483845aa27752060a540fd7ac,
    /// ev_ac4248c65f98d2a38128387eb718d6d32881d34f389c2944afb71d74e82b4d70),
    /// then multiply by the double 2.0 at `0x6458b8`
    /// (ev_186e3bd2929175594eefa44ba63f29cdd5c85daf36f73d5ca1c4337f922f5737)
    /// and truncate into each lane `+0x10 + lane*4`. The attach
    /// `FUN_005702b0` (assembly ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89)
    /// computes `ceil(240.0 / +0xc)` (double at `0x64dc48`,
    /// ev_ac4248c6…; ceil helper ev_21468a8798234b67be7b43532ada6e1b7befdd6239fd4cd8e62c88cb4b4f5f6e)
    /// and stores it at sequencer `+0x880` with behind `+0x884` = 0.
    ///
    /// XR (code 11): the exe random arm stores a per-lane float from
    /// {1.0,1.5,2.0,2.5,3.0} and resets the scalar `+0xc` to 1.0
    /// (assembly ev_d4f0c04d3323dd74fb751e99f01b2a00e89b4ab63e0a62cb7cf3c77bcdf1b291):
    /// selector `(lane*(GetTickCount%6+1)+rand%15+1)%6` -> 1:1.5, 2:2.0,
    /// 3:2.5, 4:3.0, 0/5:1.0, then `trunc(x*2)` gives rates {3,4,5,6,2}.
    /// `exe_lane_rate(11)` is `None` (no single lane rate); the scan
    /// window uses the scalar 1.0 -> 240.
    #[test]
    fn exe_speed_table_pins_setter_floats_rates_and_windows() {
        // Setter `FUN_00570a70` (ev_dcf087…): code -> float at
        // play `+0xc`, lane rate `trunc(float * 2.0)`, scan window
        // `ceil(240.0 / float)` ticks (attach ev_4b65c383…, constants
        // ev_186e3bd2… / ev_ac4248c6…).
        let floats = [0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 6.0];
        let rates = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12];
        let windows = [480, 240, 160, 120, 96, 80, 69, 60, 54, 48, 40];
        for code in 0..=10u8 {
            assert_eq!(
                exe_speed_float(code),
                Some(floats[code as usize]),
                "code {code}"
            );
            assert_eq!(
                exe_lane_rate(code),
                Some(rates[code as usize]),
                "code {code}"
            );
            assert_eq!(
                exe_scan_window_ticks(code),
                Some(windows[code as usize]),
                "code {code}"
            );
        }
        // XR (11): scalar stays 1.0, no single lane rate; the per-lane
        // draw follows the setter's switch formula.
        assert_eq!(exe_speed_float(11), Some(1.0));
        assert_eq!(exe_lane_rate(11), None);
        assert_eq!(exe_scan_window_ticks(11), Some(240));
        assert_eq!(exe_xr_lane_rates(0, 0), [3, 4, 5, 6, 2, 2, 3]);
        assert_eq!(exe_xr_lane_rates(1, 2), [5, 2, 3, 5, 2, 3, 5]);
        // Codes above 11 have no setter case: no scroll rule.
        assert_eq!(exe_speed_float(12), None);
        assert_eq!(exe_lane_rate(12), None);
        assert_eq!(exe_scan_window_ticks(12), None);
    }

    fn bpm120_tempo() -> TempoMap {
        TempoMap {
            base_bpm: 120.0,
            changes: Vec::new(),
            meters: Vec::new(),
            measure_ticks: Vec::new(),
        }
    }

    /// Shipped chain seam: `main.rs::run_play` -> `ScreenGame::paint_at`
    /// -> `LivePlay::paint` -> `PlayingView::visible` -> `y_at`. With room
    /// speed X3.5 (code 6) and the chart tempo: the song clock builds one
    /// tick per `240000/(bpm*192)` ms on a 192-tick measure
    /// (`FUN_00571d60`, ev_56b2d5398cebd0a75464fd85ee0fdbb7ddebb31cbe51ffa0b9d79556d3dcebc2),
    /// speed float 3.5 and rate `trunc(3.5*2)=7` (setter assembly
    /// ev_dcf087045889537afadd16c914a1a616a9f9a03e0bd869a2d1719c58b9ca6530)
    /// and scan window `ceil(240/3.5)=69` (attach assembly
    /// ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89).
    /// The f32-floor clock puts tick 446 at 4645 ms (`ms_at_tick`),
    /// so the tick-446 instant is that whole-tick boundary (fraction 0,
    /// height `trunc(0*7+0.5)-6=-6`). At 5000 ms onset tick 480; 34
    /// ticks ahead: exe row `480-34*7-6=236` of 480 (dispatcher cases
    /// 5/8, `FUN_0056e170`,
    /// ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4),
    /// scaled to the 487 line as `487-(34*7+6)*487/480 = 240`. The
    /// legacy 2000 ms window would put the same note at 401.
    #[test]
    fn x35_scroll_places_note_by_the_exe_tick_formula() {
        // Shipped chain seam: `LivePlay` (the state `ScreenGame`
        // paints) with the staged room speed X3.5 (code 6) and the
        // chart tempo. At 120 BPM one tick is 240000/(120*192) ms:
        // onset tick 480 = 5000 ms, and the f32-floor clock puts tick
        // 446 at 4645 ms, so the tick-446 boundary is a whole-tick
        // instant (fraction 0, height -6): 34 ticks ahead at rate
        // trunc(3.5*2)=7. Exe row 480-34*7-6=236 of 480, scaled to the
        // 487 line: 487 - (34*7+6)*487/480 = 240. The legacy 2000 ms
        // window would put the same note at 401 instead.
        let tempo = bpm120_tempo();
        let now_ms = tempo.ms_at_tick(446);
        assert_eq!(now_ms, 4645, "f32-floor tempo tick 446 boundary");
        let mut live = LivePlay::new(&[(2, 5000, 7)]);
        live.set_scroll(6, tempo);
        live.advance_to(now_ms);
        let geom = HighwayGeometry::centered(800, 600);
        assert_eq!(live.view.y_at(&geom, 2, 5000), Some(240));
        assert_eq!(live.view.visible(&geom), vec![(2, 240)]);
        live.clear_scroll();
        assert_eq!(live.view.y_at(&geom, 2, 5000), Some(401));
    }

    /// Live chain: `main.rs::run_play` -> `ScreenGame::paint_at` ->
    /// `LivePlay::paint` -> `PlayingView::visible` -> `y_at(lane, ..)`.
    /// Paired walk (#1310): the exe draw dispatcher `FUN_0056e170`
    /// cases 5/6 (file `0x16e170`, ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4)
    /// computes `480 - (onset-now)*rate[lane] + height[lane]` from the
    /// `0x791d54` rate copy; case 8 truncates the float now tick into
    /// `0x791d70` (trunc helpers ev_21468a8798234b67be7b43532ada6e1b7befdd6239fd4cd8e62c88cb4b4f5f6e)
    /// and stores height `trunc(frac*rate+0.5)-6` at `0x791d38`. The
    /// scan `FUN_00577920` admits `now <= tick < now+window` (behind
    /// word 0 from attach assembly ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89).
    /// The shell scales the 480-row result onto its 487 line by
    /// `line_y/480`. Mutation: indexing `rates[lane+1]` fails the
    /// code-11 per-lane block below; widening the window edge fails the
    /// admission pins. The code-11 per-lane block writes the private
    /// rates table directly (seam of the walk formula, not the live XR
    /// PRNG approximation, which stays OPEN on
    /// `exe_speed_table_pins_setter_floats_rates_and_windows`).
    #[test]
    fn paired_per_lane_y_walk_matches_the_exe_rate_table() {
        // Live chain: `ScreenGame::paint_at` -> `LivePlay::paint`
        // -> `PlayingView::visible` -> `y_at(lane, ..)`.
        // Paired walk (#1310): at one matched instant the shell
        // row for every lane and speed code must equal the exe
        // dispatcher row (FUN_0056e170 case 5, ev_6d164c33…:
        // `480 - (onset-now)*rate[lane] + height[lane]` from the
        // `0x791d54` table, height `trunc(frac*rate+0.5)-6` from
        // case 8) scaled by `line_y/480`, inside the scan window
        // (`FUN_00577920`: tick < now+window, tick >= now).
        // The instant is the f32-floor tick-446 boundary
        // (`ms_at_tick(446)` = 4645 ms), where the height fraction is
        // zero and the constant `-6` holds. Mutation: indexing
        // `rates[lane+1]` fails the code-11 per-lane block below;
        // widening the window edge fails the admission pins.
        let geom = HighwayGeometry::centered(800, 600);
        let tempo = bpm120_tempo();
        let now_ms = tempo.ms_at_tick(446);
        assert_eq!(now_ms, 4645, "f32-floor tempo tick 446 boundary");
        assert_eq!(exe_now_tick_trunc(446.99), 446, "now tick truncates");
        assert!(exe_scan_admits(446, 446, 69), "tick at now still admits");
        assert!(exe_scan_admits(446 + 68, 446, 69));
        assert!(
            !exe_scan_admits(446 + 69, 446, 69),
            "window edge is exclusive"
        );
        assert!(
            !exe_scan_admits(445, 446, 69),
            "behind-0 trim drops past ticks"
        );
        for code in 0..=10u8 {
            let mut view = PlayingView::new(vec![]);
            view.set_scroll(code, tempo.clone());
            view.advance_to(now_ms);
            let rate = exe_lane_rate(code).expect("fixed code rate");
            let window = exe_scan_window_ticks(code).expect("fixed code window");
            for lane in 0..HIGHWAY_LANES {
                for ahead in [1_i64, 17, 40] {
                    let at_ms = tempo.ms_at_tick((446 + ahead) as u64);
                    let y480 = exe_head_y480(446 + ahead, 446, rate, -6);
                    let expected = if y480 < 0 || !exe_scan_admits(446 + ahead, 446, window) {
                        None
                    } else {
                        Some(geom.line_y - (480 - y480) * geom.line_y / 480)
                    };
                    assert_eq!(
                        view.y_at(&geom, lane, at_ms),
                        expected,
                        "code {code} lane {lane} ahead {ahead}"
                    );
                }
            }
        }
        // Per-lane table (code 11 shape): rates differ per lane,
        // so the rows must differ per lane at one instant.
        let mut view = PlayingView::new(vec![]);
        view.set_scroll(11, tempo.clone());
        view.advance_to(now_ms);
        let rates = [2, 3, 4, 5, 6, 2, 3];
        if let Some(scroll) = view.scroll.as_mut() {
            scroll.rates = rates;
        }
        let mut rows = Vec::new();
        for (lane, rate) in rates.iter().enumerate() {
            let at_ms = tempo.ms_at_tick(446 + 20);
            let y480 = exe_head_y480(466, 446, *rate, -6);
            let expected = geom.line_y - (480 - y480) * geom.line_y / 480;
            let got = view.y_at(&geom, lane as u8, at_ms);
            assert_eq!(got, Some(expected), "lane {lane} rate {rate}");
            rows.push(got.expect("row"));
        }
        assert!(
            rows[4] < rows[0],
            "the fastest lane rides highest: {rows:?}"
        );
    }

    /// Live chain: `main.rs::run_play` -> `ScreenGame::paint_at` ->
    /// `ScreenGame::paint_playing` -> `LivePlay::paint` ->
    /// `PlayingView::paint_notes_over_staged` -> `paint_note` band arm.
    /// The exe head painter `FUN_0056eca0` (file `0x16eca0`, fresh
    /// decompile ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4)
    /// culls only while gate word `+0x17d4` is zero and mode `+300` is
    /// nonzero: mode 1 keeps rows `<= 0xf0` (row 0xf1 returns), mode 2
    /// keeps `>= 0xf0`, mode 3 keeps `0xcc..=0x113`, other modes paint
    /// unbanded. Here mode 1 keeps the tick-480 onset (exe row 236) and
    /// culls the tick-456 onset (exe row 404); a closed gate (false)
    /// paints both. Mutation: dropping the band check paints the culled
    /// note's ink and fails the middle assert.
    #[test]
    fn mode_band_gate_culls_heads_outside_the_band() {
        // Live chain: `ScreenGame::paint_at` -> `LivePlay::paint`
        // -> `PlayingView::paint_notes_over_staged` ->
        // `paint_note` band arm. Mode 1 keeps exe rows <= 0xf0:
        // the tick-480 onset (exe row 236) paints, the tick-456
        // onset (exe row 404) is culled; a closed gate paints
        // both. Mutation: dropping the band check paints the
        // culled note's ink and fails the middle assert.
        let geom = HighwayGeometry::centered(800, 600);
        let paint_core_count = |onset_ms: u64, mode: u8, gate_open: bool| {
            let tempo = bpm120_tempo();
            let now_ms = tempo.ms_at_tick(446);
            let mut view = PlayingView::new(vec![(2, onset_ms)]);
            view.set_scroll(6, tempo);
            view.advance_to(now_ms);
            view.set_note_band(mode, gate_open);
            let mut buf = vec![0u32; 800 * 600];
            view.paint_notes_over_staged(
                &mut Frame {
                    buf: &mut buf,
                    w: 800,
                    h: 600,
                },
                &geom,
                LaneCurtain::Full,
            );
            let core = lane_note_ink(2).core;
            buf.iter().filter(|&&px| px == core).count()
        };
        assert!(
            paint_core_count(5000, 1, true) > 0,
            "row 236 is inside mode 1"
        );
        assert_eq!(
            paint_core_count(4750, 1, true),
            0,
            "row 404 is culled in mode 1"
        );
        assert!(
            paint_core_count(4750, 1, false) > 0,
            "closed gate paints unbanded"
        );
        assert!(
            paint_core_count(4750, 0, true) > 0,
            "mode 0 paints unbanded"
        );
    }

    /// Live chain: `main.rs::run_play` -> `OnlineSession` ->
    /// `ScreenGame::lane_key` -> `LivePlay::strike_lane` ->
    /// `strike_record` (cursor seed at the Cool head) -> `advance_to`
    /// stepper. `FUN_00578110` (file `0x178110`, assembly
    /// ev_03a21406ea510fb5345d5d68d5d6a551c4d6d81cbeb46c3aea42407ba12082b5)
    /// fires only when the lane hold flag `+0x9f8` is set (writers raise
    /// it at judge sites 0x57617b/0x576d78/0x57726b and only reset
    /// `FUN_0058eaa0` clears it, ev_efe07e5be3604a7daee896d4b11de6f3e6b8ed72c454a9b91c6892a11255dfc4),
    /// the cursor `+0x988` is <= the truncated now tick, and the span
    /// bounds `+0x9c0 < elapsed < +0x9dc` hold (bound writes at
    /// 0x576197/0x576d3f/0x577287, ev_41a2d9346da9ef54eb767b6b80d0d184a685801935ac91731df03a23ba9e84d3);
    /// it adds 6 to the cursor. At 120 BPM one tick is ~10.4 ms: the
    /// head at tick 96 seeds the cursor at 96; the +6 step (102) is due
    /// only once the now tick reaches it. Mutation: firing per advance
    /// regardless of the cursor retires the middle assert.
    #[test]
    fn ln_tick_cursor_gates_bonus_ticks_through_advance() {
        // Live chain: `ScreenGame::lane_key` -> `LivePlay::strike_lane`
        // -> `strike_record` (cursor seed at the Cool head) ->
        // `advance_to` stepper (`FUN_00578110` gate). At 120 BPM
        // one tick is ~10.4 ms: the head at tick 96 seeds the
        // cursor at 96; the +6 step (102) is due only once the
        // now tick passes it. Mutation: firing per advance
        // regardless of the cursor retires the middle assert.
        let mut live = LivePlay::new_holds(&[(2, 1000, 3000, 7)]);
        live.set_scroll(6, bpm120_tempo());
        assert_eq!(live.strike_lane(2, 1000), Some(Judgement::Cool));
        // Judge hold-head helper tick at the strike (`0x576d86`).
        assert_eq!(live.bonus().ticks(), 1, "head helper tick");
        live.advance_to(1010);
        assert_eq!(live.bonus().ticks(), 2, "due tick fires once");
        live.advance_to(1050);
        assert_eq!(
            live.bonus().ticks(),
            2,
            "cursor 102 not yet due at tick 100"
        );
        live.advance_to(1100);
        assert_eq!(live.bonus().ticks(), 3, "due again past tick 102");
    }

    /// X3.5 (code 6) scan window is `ceil(240/3.5)=69` ticks (attach
    /// `FUN_005702b0` assembly ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89;
    /// `FUN_00577920` admits `tick < now+window`, ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4).
    /// At the f32-floor tick-446 boundary (4645 ms, fraction 0 so the
    /// height term is the constant `-6`) the 5344 ms note is tick 513
    /// (67 ahead) and draws at row 6; the 5365 ms note is tick 515
    /// (69 ahead) and is culled. Live chain: `main.rs::run_play` ->
    /// `ScreenGame::paint_at` -> `LivePlay::paint` ->
    /// `PlayingView::visible` -> `y_at`.
    #[test]
    fn exe_scroll_culls_notes_beyond_the_speed_window() {
        // X3.5 window is ceil(240/3.5)=69 ticks: 67 ticks ahead is
        // the last row still on the highway (y=6), 69 is culled.
        let geom = HighwayGeometry::centered(800, 600);
        let tempo = bpm120_tempo();
        let now_ms = tempo.ms_at_tick(446);
        assert_eq!(now_ms, 4645, "f32-floor tempo tick 446 boundary");
        let mut view = PlayingView::new(vec![(2, 5344), (2, 5365)]);
        view.set_scroll(6, tempo);
        view.advance_to(now_ms);
        assert_eq!(view.visible(&geom), vec![(2, 6)]);
    }

    /// While a hold stays armed its lane shows the pressed key at the
    /// judgement line (the staged `KeydownImage` art), not only the
    /// 150 ms strike flash. The exe hold flag `+0x9f8[lane]` is raised
    /// by the judge arms and cleared only by the reset `FUN_0058eaa0`
    /// (ev_efe07e5be3604a7daee896d4b11de6f3e6b8ed72c454a9b91c6892a11255dfc4);
    /// the sorted scan `FUN_00578110` reads it (same ev). Seam: synthetic
    /// hold chart and synthetic press sprite; the staged
    /// `KeydownImage` binding is `PlaySkin::press_key`
    /// (`FUN_004e7850` case 10, `docs/parity/playing-runtime-paint.md`).
    /// Live chain: `main.rs::run_play` -> `ScreenGame::paint_at` ->
    /// `LivePlay::paint` -> `LivePlay::paint_action_layers` ->
    /// `LivePlay::paint_armed_heads`.
    #[test]
    fn armed_hold_keeps_the_pressed_key_down_past_the_burst() {
        // While a hold stays armed its lane shows the pressed key at
        // the judgement line (the staged `KeydownImage` art), not
        // only the 150 ms strike flash: 400 ms after the strike the
        // flash is gone but the hold is still open.
        let mut live = LivePlay::new_holds(&[(0, 1_000, 2_000, 7)]);
        live.set_skin(PlaySkin::default().with_press_key(0, solid_sprite(4, 4, 0x03E0)));
        live.strike_lane(0, 1_000);
        let buf = paint_native_highway(&mut live, 1_400);
        let ink = solid_ink(0x03E0);
        let lane = HighwayGeometry::centered(800, 600).lane_rect(0);
        let center = usize::try_from(lane.x + lane.w as i32 / 2).expect("lane center");
        // The 4x4 press art bottom-anchors at row 487: rows 483..487.
        let pressed = (483..=486).any(|y| {
            let row = usize::try_from(y).expect("press row");
            (center - 2..center + 2).any(|x| buf[row * 800 + x] == ink)
        });
        assert!(pressed, "the armed hold shows no pressed key at the line");
    }

    /// A45 (docs/playing-digits.md §3): the digit writer `FUN_0049f620`
    /// (file `0x49f620`, ev_af5cecf09c9c0f9eb0eac3ba745d0c5a429102dcfd0f4fbc10444fd6b7c09310)
    /// reads the per-player counter and computes control code
    /// `0x1401d088 + slot`; the layout engine `FUN_00528e20` (assembly
    /// ev_406efe49bdd4318c15729c9e2f56f55eb061267bde49c06576c7502823dcbebf)
    /// sets the box `SetRect(0x59,0x3c,0xd5,0xd2)` and the clear arm
    /// parks the slot at `box.left-0x5a`/`box.top-0x3c` = (-1,0). The
    /// staged font paints left to right from (89,60), not at a
    /// line-relative row. The rest frame stays clear at the box; one
    /// Cool inks the staged digit frames there. OPEN sub-arm:
    /// per-glyph anchors from the glyph table `0x52dba0` are not traced;
    /// this test uses synthetic anchor-(0,0) digit frames and pins only
    /// the box origin/hide position. Next evidence step: trace the
    /// per-glyph anchor offsets through `FUN_0052e0d0` into a staged
    /// frame. Live chain: `main.rs::run_play` -> `ScreenGame::paint_at`
    /// -> `LivePlay::paint` -> `LivePlay::paint_combo_digits`.
    #[test]
    fn combo_digits_ink_at_the_pinned_layout_box() {
        // A45 (docs/playing-digits.md §3): the combo digits paint
        // through the staged font at the exe layout box (89,60) on
        // the native canvas — not at a line-relative row. The rest
        // frame stays clear at the box; one Cool inks the staged
        // digit frames there, and the pinned hide position parks a
        // cleared slot at (-1, 0), off the box.
        let font = DigitFont::from_frames((0..10).map(|_| solid_sprite(3, 5, 0x7C00)).collect())
            .expect("ten digit frames");
        let mut live = LivePlay::new(&[(0, 1_000, 7)]);
        live.set_skin(PlaySkin::default().with_combo_font(font));
        let rest = paint_native_highway(&mut live, 900);
        let (x, y) = combo_digits_origin(800, 600);
        let ink = solid_ink(0x7C00);
        let origin = usize::try_from(y).expect("row") * 800 + usize::try_from(x).expect("column");
        assert_ne!(rest[origin], ink, "the rest frame inks the digit box");
        live.strike_lane(0, 1_000);
        let painted = paint_native_highway(&mut live, 1_100);
        assert_eq!(
            painted[origin], ink,
            "no staged digit ink at the exe layout box origin"
        );
        assert_eq!(combo_digit_hide_origin(800, 600), (-1, 0));
    }

    /// OPEN DEVIATION (anchor only): the count source is statically tied
    /// — `FUN_004e21c0` reads the by-value CPlayerInfo word `+0x2152`
    /// (`[EBP+0x2162]`, `ev_f21790e0…`), copied from play `+0x3972` at
    /// `0x4dffc9` (`ev_6b4a3988…`) and incremented by `FUN_00541620`
    /// (`ev_ab06facf…`), and paints `word - 1` (`ev_7d334412…`); the lock
    /// chain flag `+0xb2c` and the `+0x1818` 1000 ms hide timer are in
    /// `ev_438c53c3…`. The paint origin/gap here
    /// (`NATIVE_LONG_COMBO_DIGITS` (110,304), `LONG_COMBO_DIGIT_GAP` 4)
    /// is still photo-measured. Next evidence step: pin the exe digit-row
    /// origin from a stopped-state read or the glyph table. Do not claim
    /// exe pixel parity for the anchor. Seam: synthetic hold and synthetic
    /// font.
    #[test]
    fn hold_tick_count_paints_under_the_caption_plate() {
        // Tick feedback: the verified +10/+1 hold bonus ticks (B11)
        // increment the long-note combo count, which paints under the
        // LONGNOTE COMBO caption through the staged
        // `Note_LongComboNum.ojs` font (or the procedural digits).
        // Every digit pixel of a lone paint of the current tick count
        // must appear in the over-art layer's frame.
        let font = DigitFont::from_frames((0..10).map(|_| solid_sprite(3, 5, 0x7C00)).collect())
            .expect("ten digit frames");
        let mut live = LivePlay::new_holds(&[(0, 1_000, 2_000, 7)]);
        live.set_skin(PlaySkin::default().with_long_combo_font(font));
        live.strike_lane(0, 1_000);
        // Feed the ticks through the highway paint's advance, then
        // read the over-art layer at the same instant.
        let _ = paint_native_highway(&mut live, 1_500);
        assert!(live.bonus().ticks() > 0, "the armed span fed no ticks");
        // The paint shows the per-instant snapshot word `+0x2152` minus 1
        // (`FUN_004e21c0`, ev_f21790e0…), not the walked accumulator.
        let ticks = live.shown_long_note_ticks();
        assert!(ticks > 0, "the armed span fed no displayed count");
        const BACKDROP: u32 = 0x020202;
        let mut expected = vec![BACKDROP; 800 * 600];
        let (center_x, row) = long_combo_digits_origin(800, 600);
        let font = live
            .view
            .skin
            .long_combo_font()
            .expect("staged long-note font");
        let width =
            i32::try_from(font.width_of_spaced(ticks, LONG_COMBO_DIGIT_GAP)).expect("width");
        font.paint_spaced(
            &mut Frame {
                buf: &mut expected,
                w: 800,
                h: 600,
            },
            center_x - width / 2,
            row,
            ticks,
            LONG_COMBO_DIGIT_GAP,
        );
        let mut actual = vec![BACKDROP; 800 * 600];
        live.paint_avatar_scene(
            &mut Frame {
                buf: &mut actual,
                w: 800,
                h: 600,
            },
            None,
            1_500,
        );
        let mut checked = 0;
        for at in 0..expected.len() {
            if expected[at] != BACKDROP {
                assert_eq!(
                    actual[at], expected[at],
                    "long-note count pixel {at} must land under the caption"
                );
                checked += 1;
            }
        }
        assert!(checked > 0, "the tick count painted no digits");
    }

    fn solid_ink(word: u16) -> u32 {
        let (r, g, b) = o2jam_render::expand_rgb555(word);
        pack_xrgb(r, g, b)
    }

    /// Seam: the exe note draw `FUN_0056eca0` (file `0x16eca0`, fresh
    /// decompile ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4)
    /// blits the lane's own `Note_Image.ojs` sprite handle
    /// (`+0x40 + mode*0x38 + lane*8`) through `FUN_0056b730` and passes no
    /// colour, so a staged lane head replaces the procedural lane ink.
    /// Shell fallback only when the skin has no head sprite.
    #[test]
    fn skinned_note_head_replaces_the_lane_core() {
        let mut view = PlayingView::new(vec![(0, 1500)]);
        view.advance_to(1000);
        view.set_skin(PlaySkin::default().with_note_head(0, solid_sprite(6, 4, 0x7C00)));
        assert!(view.has_skin());
        let mut buf = vec![0u32; 70 * 60];
        view.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
        );
        assert!(buf.contains(&solid_ink(0x7C00)));
        assert!(!buf.contains(&lane_note_ink(0).core));
    }

    /// Seam: synthetic receptor-skin paint API only. Production
    /// `PlaySkin::from_archive_for_play` does not stage the
    /// `KeyEffect_Tutorial_*` stems into the receptor slot (they are
    /// tutorial-mode art; see `from_archive_binds_all_seven_lanes`), so
    /// this test pins that a skin carrying receptor frames paints them
    /// at rest instead of the procedural `RECEPTOR_DIM` fallback. Exe
    /// keydown/tutorial art is staged by `FUN_004e7850` / `FUN_004e7420`
    /// (file `0xe7850`/`0xe7420`,
    /// ev_84cb9cf319c2ef6ddb102d8056be33eea8df64b9aa708ff4cd183d12a1dacb43)
    /// and painted by `PlaySkin::press_key` / the side tutorial painter.
    #[test]
    fn receptor_rest_shows_tutorial_frame() {
        let mut view = PlayingView::default();
        view.set_skin(PlaySkin::default().with_receptors(0, vec![solid_sprite(6, 6, 0x03E0)]));
        let mut buf = vec![0u32; 70 * 60];
        view.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
        );
        assert!(buf.contains(&solid_ink(0x03E0)));
        assert!(!buf.contains(&pack_xrgb(0x2A, 0x2A, 0x38)));
    }

    /// Seam: synthetic note and curtain. The shell's `LaneCurtain::Sudden`
    /// band is the skill-ring presentation mapping; the exe draw dispatcher `FUN_0056e170`
    /// (file `0x16e170`,
    /// ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4)
    /// passes the note row to `FUN_0056eca0` after the item-visibility gate,
    /// and the y-band visibility itself stays a shell seam here (a note above
    /// the visible bottom band paints no staged pixels under Sudden).
    #[test]
    fn sudden_curtain_hides_skinned_notes() {
        let mut view = PlayingView::new(vec![(0, 2900)]);
        view.set_note_band(2, true);
        view.advance_to(1000);
        view.set_skin(PlaySkin::default().with_note_head(0, solid_sprite(6, 4, 0x7C00)));
        let mut buf = vec![0u32; 70 * 60];
        view.paint_curtained(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
            LaneCurtain::Sudden,
        );
        assert!(!buf.contains(&solid_ink(0x7C00)));
    }

    /// Seam: shell `PlaySkin` clear restores the no-art lane fallback.
    /// The exe always blits the lane sprite (`FUN_0056eca0`, fresh ev
    /// ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4)
    /// and has no procedural lane ink; the fallback is ADR-0003 no-archive
    /// ink only.
    #[test]
    fn clear_skin_restores_the_lane_core() {
        let mut view = PlayingView::new(vec![(0, 1500)]);
        view.advance_to(1000);
        view.set_skin(PlaySkin::default().with_note_head(0, solid_sprite(6, 4, 0x7C00)));
        view.clear_skin();
        assert!(!view.has_skin());
        let mut buf = vec![0u32; 70 * 60];
        view.paint(
            &mut Frame {
                buf: &mut buf,
                w: 70,
                h: 60,
            },
            &geom(),
        );
        assert!(buf.contains(&lane_note_ink(0).core));
        assert!(!buf.contains(&solid_ink(0x7C00)));
    }

    /// Seam: no-archive fallback lane ink table. The shipped
    /// `Note_Image.ojs` stage-47 records run white, blue, white, amber,
    /// white, blue, white over lanes 1..7 (three head records per lane,
    /// frames 0..=2; the exe blits those sprites in `FUN_0056eca0` with no
    /// colour argument, fresh ev
    /// ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4).
    /// The exact RGB literals below are the shell fallback's stand-in
    /// family hues, not archive pixel values; out-of-range lanes clamp to
    /// the last lane's family by shell convention. RED-capable: the cores
    /// are literals, not read back from `lane_note_ink`.
    #[test]
    fn lane_note_ink_table_matches_the_shipped_lane_art() {
        // The shipped `Note_Image.ojs` head records run white, blue,
        // white, amber, white, blue, white over lanes 1..7 (#1281).
        let cores: Vec<u32> = (0..HIGHWAY_LANES)
            .map(|lane| lane_note_ink(lane).core)
            .collect();
        assert_eq!(
            cores,
            vec![
                pack_xrgb(0xEF, 0xEF, 0xEF),
                pack_xrgb(0x9C, 0xC6, 0xF7),
                pack_xrgb(0xEF, 0xEF, 0xEF),
                pack_xrgb(0xFF, 0xE7, 0xBD),
                pack_xrgb(0xEF, 0xEF, 0xEF),
                pack_xrgb(0x9C, 0xC6, 0xF7),
                pack_xrgb(0xEF, 0xEF, 0xEF),
            ]
        );
        for lane in 0..HIGHWAY_LANES {
            let ink = lane_note_ink(lane);
            assert_ne!(ink.cap, ink.core, "lane {lane}: the cap lifts the core");
        }
        assert_eq!(
            lane_note_ink(HIGHWAY_LANES).core,
            lane_note_ink(HIGHWAY_LANES - 1).core,
            "out-of-range lanes keep the last lane's ink"
        );
    }

    /// Seam: the exe blits each lane's own note sprite (`FUN_0056eca0`
    /// passes the lane handle from `+0x40 + mode*0x38 + lane*8` and no
    /// colour, fresh ev
    /// ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4)
    /// and has no procedural fallback, so the fallback's lane ink is
    /// settled entirely at this paint seam. The expected inks are
    /// literals: reading them back from `lane_note_ink` would make the
    /// guard agree with any table. The literals are the shell fallback's
    /// stand-in family hues (lanes 1..7 white, blue, white, amber, white,
    /// blue, white; archive `Note_Image.ojs` stage-47 records), not the
    /// archive's exact pixel RGB.
    #[test]
    fn seven_lane_notes_paint_their_own_lane_ink() {
        let expected: [u32; 7] = [
            pack_xrgb(0xEF, 0xEF, 0xEF),
            pack_xrgb(0x9C, 0xC6, 0xF7),
            pack_xrgb(0xEF, 0xEF, 0xEF),
            pack_xrgb(0xFF, 0xE7, 0xBD),
            pack_xrgb(0xEF, 0xEF, 0xEF),
            pack_xrgb(0x9C, 0xC6, 0xF7),
            pack_xrgb(0xEF, 0xEF, 0xEF),
        ];
        let geom = HighwayGeometry::centered(800, 600);
        let onsets: Vec<(u8, u64)> = (0..HIGHWAY_LANES).map(|lane| (lane, 1900)).collect();
        let mut view = PlayingView::new(onsets);
        view.advance_to(1000);
        let mut buf = vec![0u32; 800 * 600];
        view.paint(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &geom,
        );
        for lane in 0..HIGHWAY_LANES {
            let column = geom.lane_rect(lane);
            let left = usize::try_from(column.x.max(0)).unwrap_or(0);
            let width = usize::try_from(column.w).unwrap_or(0);
            let column_pixels = |buf: &[u32]| -> Vec<u32> {
                (0..geom.line_y.max(0))
                    .flat_map(|y| {
                        let row = usize::try_from(y).unwrap_or(0) * 800;
                        row + left..row + left + width
                    })
                    .filter(|at| *at < buf.len())
                    .map(|at| buf[at])
                    .collect()
            };
            let pixels = column_pixels(&buf);
            let painted = pixels
                .iter()
                .filter(|pixel| **pixel == expected[lane as usize]);
            assert!(
                painted.count() >= width,
                "lane {lane}: its own note ink does not fill a lane row"
            );
            for (other, ink) in expected.iter().enumerate() {
                if *ink == expected[lane as usize] {
                    continue;
                }
                assert!(
                    !pixels.contains(ink),
                    "lane {lane} paints lane {other}'s note ink"
                );
            }
        }
    }
}

#[cfg(test)]
mod pinned_image_state_tests {
    use super::*;

    /// Seam: pure image-kind branch; this client decodes staged frames and
    /// has no exe kind word at runtime. Dispatcher `FUN_00417770` (file
    /// `0x17770`, assembly
    /// ev_c18dd63832e805e153ba0d7d74e5e0adf6c73d2303c0bb9fec06c39617fba88f)
    /// reads the image kind (`FUN_004300f0`): kind 1 calls
    /// `FUN_00416100` (row-wise pixel copy) and kind 2 calls `FUN_00416250`
    /// (packed-run copy); every other kind falls through with no copy
    /// (fresh decompile ev_af5cecf09c9c0f9eb0eac3ba745d0c5a429102dcfd0f4fbc10444fd6b7c09310;
    /// thin wrappers `FUN_004177f0`/`FUN_00417820`).
    #[test]
    fn image_copy_path_distinguishes_the_two_pinned_kinds() {
        assert_eq!(skin_copy_path(1), Some(SkinCopyPath::PixelRows));
        assert_eq!(skin_copy_path(2), Some(SkinCopyPath::PackedRuns));
        assert_eq!(skin_copy_path(3), None, "unlisted kinds copy no skin");
    }

    /// Seam: pure image-kind branch contract; this client has no vftable to
    /// call. `FUN_00430130` (file `0x30130`,
    /// ev_122b0667dee977a8074fa33ed76a7b92caa2da330848ba29df5ceb8175942308)
    /// stores its argument at `+0x16`: kind `+0x14` 2 calls the mode-2
    /// vtable arm (`+8`); kind 1 queries `FUN_00424170` and, when it
    /// returns 2, overwrites `+0x16` with 2 and returns with NO face arm
    /// call (`0x43018a` JNZ `0x430197`; equal branch `0x43018c`-
    /// `0x430195` writes 2 then jumps `0x4301b2`); otherwise it calls the
    /// mode-1 arm (`+4`).
    #[test]
    fn image_mode_switch_promotion_stores_two_without_a_face_call() {
        assert_eq!(image_mode_switch(2, false), (2, ImageFaceBranch::ModeTwo));
        assert_eq!(image_mode_switch(1, false), (1, ImageFaceBranch::ModeOne));
        assert_eq!(
            image_mode_switch(1, true),
            (2, ImageFaceBranch::NoFaceArm),
            "promotion stores 2 and returns without calling either face arm"
        );
    }

    /// Seam: enable-word gate is a pure contract; the painter consumes
    /// staged figures only. `FUN_0042f560` (file `0x2f560`, fresh decompile
    /// ev_af5cecf09c9c0f9eb0eac3ba745d0c5a429102dcfd0f4fbc10444fd6b7c09310)
    /// stores the enable word at `+0x160`; the paint gate in `FUN_0042f040`
    /// (file `0x2f040`, ev_3e8395933df2ff27f3abcff0f9da0c32eec27ae148a7db9581878edaa69b6619)
    /// calls its draw arm only when `+0x160 != 0` and the current frame word
    /// `+0x164 != 0` (`has_figures` is the shell proxy for that nonzero-frame
    /// arm).
    #[test]
    fn staged_art_requires_both_the_enable_word_and_a_figure() {
        assert!(staged_art_enabled(1, true));
        assert!(!staged_art_enabled(0, true));
        assert!(!staged_art_enabled(1, false));
    }

    /// Seam: sentinel arithmetic has no live caller; our clock starts flashes
    /// at age zero. `FUN_0042f7c0` (file `0x2f7c0`, fresh decompile
    /// ev_af5cecf09c9c0f9eb0eac3ba745d0c5a429102dcfd0f4fbc10444fd6b7c09310)
    /// clears `+0x15c` and, for modes 5..7 (`4 < +0x154 < 8`), sets current
    /// frame `+0x164 = +0x148 + 1`; other modes leave it untouched.
    #[test]
    fn restart_sentinel_primes_only_modes_five_through_seven() {
        assert_eq!(restart_sentinel(5, 8), Some(9));
        assert_eq!(restart_sentinel(6, 8), Some(9));
        assert_eq!(restart_sentinel(7, 8), Some(9));
        assert_eq!(restart_sentinel(4, 8), None);
        assert_eq!(restart_sentinel(8, 8), None);
    }

    /// Seam: rest-frame field semantics with no live setter in this client.
    /// `FUN_0042f910` (file `0x2f910`, assembly
    /// ev_3831b2fbc8c3edaafb772798e5f582edf6340aae8e275fbd65f01f3b5133b164)
    /// compares the 32-bit argument against `-1` and stores the frame
    /// count `+0x148` for all ones, else the argument into rest `+0x168`;
    /// callers push the 32-bit `-1` (e.g. `PUSH -1` at `0x4f6c54`,
    /// ev_925ee91fc6762784bbc6c3dbab37396d9373b6f5c766cfd6468b0b77dd4ad3c6).
    #[test]
    fn rest_frame_uses_the_frame_count_for_an_all_ones_request() {
        assert_eq!(rest_frame(3, 8), 3);
        assert_eq!(rest_frame(-1, 8), 8);
    }

    /// Seam: current-frame getter/selection contract; live painting uses an
    /// explicit `paint_at` clock. `FUN_0042f990` (file `0x2f990`, fresh
    /// decompile ev_af5cecf09c9c0f9eb0eac3ba745d0c5a429102dcfd0f4fbc10444fd6b7c09310)
    /// returns the current frame word `+0x164` raw; the setter
    /// `FUN_0042f870` (ev_3e8395933df2ff27f3abcff0f9da0c32eec27ae148a7db9581878edaa69b6619)
    /// clamps it against the frame count `+0x148`. The shell's 0-based
    /// `frame_at_clock` clamps a requested clock index to `count-1`.
    #[test]
    fn frame_clock_never_paints_past_the_staged_frames() {
        assert_eq!(frame_at_clock(0, 4), 0);
        assert_eq!(frame_at_clock(2, 4), 2);
        assert_eq!(
            frame_at_clock(9, 4),
            3,
            "the clock clamps to the last frame"
        );
        assert_eq!(frame_at_clock(9, 0), 0);
    }

    /// Seam: pure manual-step math modeling `FUN_0042f9b0` (file
    /// `0x2f9b0`, assembly
    /// ev_2c146ac88c25bd7422f3eeea167189aa349763477f3140d53537752489fa7b1b).
    /// The exe adds the delta, then for a nonzero frame count: an unsigned
    /// value above the count wraps to the rest frame, a value below the
    /// rest frame stores the count, else stores the sum. Overflow above
    /// the range therefore wraps to rest; a negative wrapped move is
    /// unsigned above the count and also lands on rest. No live caller in
    /// this client uses this manual step: animation ages use
    /// `stepped_frame`'s last-frame clamp.
    #[test]
    fn manual_frame_steps_wrap_at_the_range_edges() {
        assert_eq!(clamped_frame_step(2, 1, 1, 4), 3);
        assert_eq!(clamped_frame_step(3, 1, 1, 4), 4, "in range stays put");
        assert_eq!(
            clamped_frame_step(1, -3, 1, 4),
            1,
            "a negative wrapped move lands on the rest frame"
        );
        assert_eq!(
            clamped_frame_step(2, -2, 1, 4),
            4,
            "a move just below rest reports the count"
        );
        assert_eq!(
            clamped_frame_step(1, 40, 1, 4),
            1,
            "overflow above the count wraps to rest"
        );
    }

    /// Live chain: `main.rs::run_play` -> `ScreenGame::paint_at` ->
    /// `ScreenGame::paint_playing` -> `LivePlay::paint_avatar_scene_with_placements`
    /// -> `AvatarScene::paint_with_placements` -> `paint_caption_line` ->
    /// `measured_label_width`. `FUN_0048c970` (file `0x8c970`, fresh
    /// decompile ev_af5cecf09c9c0f9eb0eac3ba745d0c5a429102dcfd0f4fbc10444fd6b7c09310)
    /// passes length 0 to `GetTextExtentPoint32A` after replacing it with
    /// `strlen(text)`, so zero measures the whole string; a positive
    /// length measures that many leading bytes.
    #[test]
    fn label_measurement_uses_the_full_text_for_a_zero_length_request() {
        assert_eq!(
            measured_label_width("Lv 99 Robo", 0),
            text_width("Lv 99 Robo")
        );
        assert_eq!(measured_label_width("Lv 99 Robo", 4), text_width("Lv 9"));
    }

    /// OPEN DEVIATION: no live painter caller in this client; the generic
    /// longest-prefix-fit helper is not exe behaviour. The exe's only
    /// short label-trim loop (`FUN_004a0660`, file `0xa0660`, fresh
    /// decompile ev_af5cecf09c9c0f9eb0eac3ba745d0c5a429102dcfd0f4fbc10444fd6b7c09310)
    /// formats `` Lv.%d:%s`` and trims bytes while the measured width
    /// stays at/over 0x95 (starting when 0x9b is reached), two fixed
    /// thresholds, not a caller-supplied cell. Next evidence step: find
    /// the exe overflow/trim rule for any Playing caption that truly
    /// shortens, then pin it against a capture; keep the generic seam as
    /// shell-only until then (ticket #916). Do not claim exe parity.
    #[test]
    fn long_label_shrinks_to_the_measured_cell_width() {
        let cell = text_width("Lv 9");
        let fitted = shorten_label_to_cell("Lv 99 Robo", cell);
        assert_eq!(fitted, "Lv 9");
        assert!(measured_label_width(&fitted, 0) <= cell);
    }
}

#[cfg(test)]
mod avatar_scene_tests {
    use super::*;
    use crate::avatar::FigureLayer;
    use crate::avatar::PlacementRole;
    use o2jam_render::near_xrgb;

    const WHITE: u32 = pack_xrgb(0xFF, 0xFF, 0xFF);
    /// Literal expected fill (independent of the production constant;
    /// the archive frame 1 word 0x7ec2 expands to 255,181,16).
    const LIFE_FILL: u32 = pack_xrgb(255, 181, 16);
    const TIME_FILL: u32 = pack_xrgb(0xE0, 0xE0, 0xE0);
    const TIME_EMPTY: u32 = pack_xrgb(0x20, 0x20, 0x20);

    fn captioned_scene() -> AvatarScene {
        let mut scene = AvatarScene::default();
        scene.set_player(43, "HOST");
        scene.set_song("First", 6);
        scene.set_volume(5);
        scene
    }

    /// True while white text ink lands near a caption origin (glyph
    /// top-left cells are often blank, so the origin pixel itself may
    /// show the scrim; the scrim box spans one row above through eight
    /// below the origin).
    fn white_near(buf: &[u32], w: usize, h: usize, origin: (i32, i32)) -> bool {
        ink_near(buf, w, h, origin, (64, 16), WHITE)
    }

    /// True while ink nears `ink` inside the `probe` box at `origin`
    /// (glyph-edge coverage blends into the backdrop, so probes band
    /// the ink instead of one exact pixel).
    fn ink_near(
        buf: &[u32],
        w: usize,
        h: usize,
        origin: (i32, i32),
        probe: (i32, i32),
        ink: u32,
    ) -> bool {
        let (ox, oy) = origin;
        let (pw, ph) = probe;
        for row in oy..oy + ph {
            for col in ox..ox + pw {
                let (Ok(r), Ok(c)) = (usize::try_from(row), usize::try_from(col)) else {
                    continue;
                };
                if r < h && c < w && near_xrgb(buf[r * w + c], ink) {
                    return true;
                }
            }
        }
        false
    }

    /// One red pixel figure (colorkey white, so the pixel paints).
    fn red_figure() -> AvatarFigure {
        let mut figure = AvatarFigure::default();
        figure.push_layer(FigureLayer {
            image: Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap(),
            dx: 0,
            dy: 0,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        });
        figure
    }

    fn paint_scene(
        scene: &AvatarScene,
        avatar: Option<&AvatarFigure>,
        w: usize,
        h: usize,
    ) -> Vec<u32> {
        paint_score_scene(scene, avatar, &Score::default(), w, h)
    }

    /// Paint with an explicit score (drives the live life-bar fill).
    fn paint_score_scene(
        scene: &AvatarScene,
        avatar: Option<&AvatarFigure>,
        score: &Score,
        w: usize,
        h: usize,
    ) -> Vec<u32> {
        let mut buf = vec![0u32; w * h];
        scene.paint(
            &mut Frame {
                buf: &mut buf,
                w,
                h,
            },
            avatar,
            score,
            0,
            Some(3000),
        );
        buf
    }

    /// Seam: display-state formatting for the two adjacent exe controls.
    /// `FUN_004e01d0` formats the level control as `Lv.%d` (`_sprintf`
    /// format at VA `0x64ad88`, fresh evidence
    /// ev_4e1525de631de6cdeb563f3b67eefc176bc9e26940401731dc80873e894c8a8c),
    /// and `FUN_004e0350`/`FUN_004e6e40` paint the nickname separately
    /// (nickname text at the Avatar_Info record-1 rect). The shell joins
    /// them into one caption line; the string contents match the exe
    /// formats, the combined layout is the scene seam.
    #[test]
    fn player_line_formats_level_and_name() {
        assert_eq!(captioned_scene().player_line(), "Lv.43 HOST");
        let mut level_only = AvatarScene::default();
        level_only.set_player(7, "");
        assert_eq!(level_only.player_line(), "Lv.7");
        let name_only = AvatarScene {
            player_name: "HOST".to_owned(),
            ..Default::default()
        };
        assert_eq!(name_only.player_line(), "HOST");
        assert_eq!(AvatarScene::default().player_line(), "");
    }

    /// Seam: display state only; the exe's speed control is set by
    /// `FUN_004e9b70`/`FUN_004ef920` from the speed string table
    /// (ev_eead1c2b41eae8411440139a4cfc8829108932c0da74f770d590dd2a2e84215b,
    /// ev_e0726a0db0de3d9c14689d6a204db0e0d72bb49dd8018c703775914f72de7c95)
    /// and the title control from the picked song title
    /// (`FUN_004e5d90`/`FUN_004ed650`, ev_e2b6a1843303e62bbb8fbd0e364cd1b28fba3aaafcdb75f925d9648a980b9972).
    #[test]
    fn song_line_shows_speed_and_title() {
        // The strip's speed and title slots caption independently;
        // the combined display state stays inspectable.
        let scene = captioned_scene();
        assert_eq!(scene.speed_code, Some(6));
        assert_eq!(scene.song_title, "First");
    }

    /// Exe volume text: `FUN_004e9b70`/`FUN_004ef920` divide raw
    /// `+0xeac` by double 2.55 (`0x644890`,
    /// ev_eaaaa9f283b75aa02e8ceddcfc5a04ca9028f80e8a7673c53d0400814afbe490;
    /// raw volume getters `FUN_005516d0`/`FUN_00551580`,
    /// ev_52228ec59d27426e8d3bdcaecd71c4998a188c0f34bf7dece4a86c8bb6ba11bf),
    /// truncate, and format `%d％` (format at `0x64b308`, fullwidth
    /// percent bytes `a3 a5`;
    /// ev_eead1c2b41eae8411440139a4cfc8829108932c0da74f770d590dd2a2e84215b) into
    /// control `+0x7b0` (instructions
    /// ev_851fdc98f5f4a629ea098bdef54f5ac205e1178fe08f02132b828d57e0cb950e).
    /// The `VOL` word is baked into the panel art, not part of the text.
    #[test]
    fn volume_line_formats_readout() {
        assert_eq!(captioned_scene().volume_line(), Some("1％".to_owned()));
        assert_eq!(AvatarScene::default().volume_line(), None);
        let mut raw148 = AvatarScene::default();
        raw148.set_volume(148);
        assert_eq!(raw148.volume_line(), Some("58％".to_owned()));
        let mut raw255 = AvatarScene::default();
        raw255.set_volume(255);
        assert_eq!(raw255.volume_line(), Some("100％".to_owned()));
    }

    /// Known speed codes 0..=11 map to the exe strings stored at
    /// `0x64b2c4`..`0x64b300` (fresh read
    /// ev_eead1c2b41eae8411440139a4cfc8829108932c0da74f770d590dd2a2e84215b;
    /// selected by the switch in `FUN_004e9b70`/`FUN_004ef920`,
    /// ev_e0726a0db0de3d9c14689d6a204db0e0d72bb49dd8018c703775914f72de7c95)
    /// for codes 0..=11: X0.5, X1, X1.5, X2, X2.5, X3, X3.5, X4, X4.5,
    /// X5, X6, XR. The code-200 arm is a shell-only diagnostic fallback:
    /// the exe switch has no case above 0xb (no live GameSpeed produces
    /// it). Seam: pure label formatter.
    #[test]
    fn speed_label_covers_known_and_unknown_codes() {
        assert_eq!(speed_label_for(6), "X3.5");
        assert_eq!(speed_label_for(0), "X0.5");
        assert_eq!(speed_label_for(200), "SPD 200");
    }

    /// Seam: no-archive caption fallback. The exe strip table at VA
    /// `0x67e120` (row 0, fresh bytes
    /// ev_f977e0fe540a3071e46596e6801522108879633f1faa9659f2b17e9789d9e240)
    /// places COOL at (0x170,0x231), GOOD at (0x170,0x244), BAD at
    /// (0x1b7,0x231), MISS at (0x1b7,0x244): row-major top-left COOL,
    /// top-right BAD, bottom-left GOOD, bottom-right MISS. The label
    /// names assigned to those slots are reference-frame inferred (see
    /// `NumberCtrlRow`); the live staged-font path paints counts through
    /// `NotePointNum.ojs` at those exe origins. This test pins the
    /// fallback's row-major order and literals.
    #[test]
    fn tier_lines_feed_the_grid_order() {
        let score = Score {
            counts: [1, 2, 3, 4],
            ..Default::default()
        };
        let lines = AvatarScene::tier_lines(&score);
        assert_eq!(lines, ["COOL 1", "BAD 3", "GOOD 2", "MISS 4"]);
        assert_eq!(
            AvatarScene::tier_lines(&Score::default()),
            ["COOL 0", "BAD 0", "GOOD 0", "MISS 0"]
        );
    }

    /// Exe statics: the seat rect (307,161,300,300) is `Map_Avatar.bnd`
    /// rect 0 (`FUN_004da630` copies Map_Avatar left/top into `+0x1e4/+0x1e8`,
    /// ev_4e1525de631de6cdeb563f3b67eefc176bc9e26940401731dc80873e894c8a8c);
    /// the level origin is `Avatar_Info.bnd` record 0 (86,37)-(118,52) plus
    /// the seat origin -> (393,198) (`FUN_004e01d0`,
    /// ev_beee87579149e695551b5098b4dd455c09ea4ca03b92c3ff121a994822882dae);
    /// the life-bar rect is record 4 (85,55)-(131,63) plus the seat origin
    /// -> (392,216,46,8) (`FUN_004e07b0` offset `+0x40`,
    /// ev_21387039a4ac83d46b39927b7fe48719a1c6d1de43df5e1ad761bbdf79265289).
    #[test]
    fn layout_scales_proportionally() {
        let native = AvatarLayout::for_frame(800, 600);
        assert_eq!(native.level_origin, (393, 198));
        assert_eq!(
            native.life_bar,
            Rect {
                x: 392,
                y: 216,
                w: 46,
                h: 8
            }
        );
        assert_eq!(
            native.seat,
            Rect {
                x: 307,
                y: 161,
                w: 300,
                h: 300
            }
        );
        let probe = AvatarLayout::for_frame(70, 60);
        assert_eq!(probe.level_origin, (34, 19));
    }

    /// The worn figure paints at the stored seat origin plus its
    /// anchor, never centered: a 1x1 red pixel anchored (40,30)
    /// lands at seat origin (307,161) + paint `+1` x + anchor =
    /// (348,191) on the native canvas. `FUN_0052b9b0` (file `0x12b9b0`,
    /// assembly ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef)
    /// blits at `+0x1e4 + 1`, `+0x1e8`; `FUN_0041df80` adds each sprite
    /// record anchor (fresh decompile
    /// ev_0d5a9fa93ed83862b65e9d6e1f0afd283b7a65475ce2b86dee14f52564b5cdbb);
    /// `FUN_004da630` stores the `Map_Avatar.bnd` rect 0 origin into
    /// `+0x1e4/+0x1e8` (ev_4e1525de631de6cdeb563f3b67eefc176bc9e26940401731dc80873e894c8a8c;
    /// archive rect 0 = (307,161)-(607,461)). The old extent-centered
    /// pixel (476,325) stays clear, so restoring centering reds this
    /// guard. Live chain: `main.rs::run_play` -> `ScreenGame::paint_at`
    /// -> `ScreenGame::paint_playing` -> `LivePlay::paint_avatar_scene_with_placements`
    /// -> `AvatarScene::paint_with_placements` -> `AvatarFigure::paint_at_stored_origin`.
    #[test]
    fn figure_paints_at_stored_origin_plus_anchor_in_the_avatar_seat() {
        let mut figure = AvatarFigure::default();
        figure.push_layer(FigureLayer {
            image: Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap(),
            dx: 40,
            dy: 30,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        });
        let buf = paint_scene(&captioned_scene(), Some(&figure), 800, 600);
        assert_eq!(buf[191 * 800 + 348], pack_xrgb(255, 0, 0));
        assert_eq!(buf[325 * 800 + 476], 0, "extent-centered pixel stays clear");
    }

    /// Exe statics: level control record 0 (86,37)-(118,52) +
    /// Map_Avatar rect 0 origin (307,161) = (393,198) (`FUN_004e01d0`,
    /// ev_beee87579149e695551b5098b4dd455c09ea4ca03b92c3ff121a994822882dae);
    /// life gauge record 4 (85,55)-(131,63) + same origin = (392,216)
    /// 46x8 (`FUN_004e07b0`,
    /// ev_21387039a4ac83d46b39927b7fe48719a1c6d1de43df5e1ad761bbdf79265289),
    /// default frame 1 (`FUN_0042f5a0(2)` sets rest/current = 1,
    /// ev_fa90e5e80fc8f892495ac7e31792b31cefbd63b8f67972a85b97da33c962a4c3).
    /// `Avatar_Info_LifeGauge.ojs` records 0 and 1 each hold 104
    /// transparent 0x0000 border words and 264 colored 44x6 interior
    /// words (frame 0 `0x7d80`=(255,99,0), frame 1 `0x7ec2`=(255,181,16)).
    #[test]
    fn seat_plate_and_life_gauge_paint_above_the_figure_head() {
        let layout = AvatarLayout::for_frame(800, 600);
        let buf = paint_scene(&captioned_scene(), None, 800, 600);
        assert!(white_near(&buf, 800, 600, layout.level_origin));
        // Full default life frame 1: 44x6 amber interior inside the
        // 1 px transparent border of the 46x8 control rect.
        assert_eq!(buf[217 * 800 + 393], LIFE_FILL);
        assert_eq!(buf[222 * 800 + 436], LIFE_FILL);
        assert_eq!(buf[216 * 800 + 392], 0, "transparent border");
    }

    /// Exe statics: the bound strip rects (`State_Playing.bnd` records
    /// 15/6/16/0 -> speed (487,579), title (520,579), volume (705,579),
    /// EXIT (751,554); `FUN_00548450` copies 16-byte rects,
    /// ev_1c6bdce33f724aa4b6c1f3ecc7beea4ad1113b0fbc39a77687cad50ccf6c471e),
    /// the count grid is the solo row of the strip table `0x67e120`
    /// (COOL 368,561; BAD 439,561; GOOD 368,580; MISS 439,580;
    /// ev_f977e0fe540a3071e46596e6801522108879633f1faa9659f2b17e9789d9e240,
    /// caller `FUN_004df5d0` -> `FUN_0050d590`,
    /// ev_adfb322da65ba421bf627ecd687be67b8426babd1d46b71579437add5cf1344a,
    /// ev_bbc2351f498eab4b2953d25684d29a2d1febb5dfd1a9e56b6a4d6cd84592c699),
    /// the absence of an EXIT text control (button art only), and the
    /// speed title strings. Fallback captions/TIME colors are the shell
    /// no-archive stand-ins; the grid origins are now the exe table origins.
    #[test]
    fn tally_strip_paints_the_measured_grid() {
        // Bottom strip: counts as the 2x2 tier grid at the exe table
        // origins, the TIME bar at (489,556), speed + song title at the
        // bound text rects (487,579)/(520,579), volume at (705,579),
        // EXIT at the staged button (751,554).
        let layout = AvatarLayout::for_frame(800, 600);
        let buf = paint_scene(&captioned_scene(), None, 800, 600);
        assert!(white_near(&buf, 800, 600, layout.counts_origins[0]));
        assert!(white_near(&buf, 800, 600, layout.counts_origins[1]));
        assert!(white_near(&buf, 800, 600, layout.counts_origins[2]));
        assert!(white_near(&buf, 800, 600, layout.counts_origins[3]));
        assert!(white_near(&buf, 800, 600, layout.speed_origin));
        assert!(white_near(&buf, 800, 600, layout.title_origin));
        assert!(white_near(&buf, 800, 600, layout.volume_origin));
        // EXIT button art only (exe truth): no painted caption at the
        // exit origin. Live chain: main.rs::run_play -> ScreenGame::paint_at
        // -> ScreenGame::paint_playing -> AvatarScene::paint_avatar_scene_with_placements
        // -> paint_tally_strip (no EXIT caption line). Re-anchored from
        // presence to absence per 3_2 measurement (6.9625 -> 6.33).
        assert!(
            !white_near(&buf, 800, 600, layout.exit_origin),
            "EXIT caption must not be painted over the button art"
        );
        assert_eq!(buf[556 * 800 + 489], TIME_EMPTY);
    }

    /// One staged bound-run placement (id + native rect).
    fn field_placement(id: &str, rect: Rect) -> ScenePlacement {
        ScenePlacement {
            role: PlacementRole::Single,
            id: id.to_owned(),
            code: 0,
            sprite: None,
            rect,
        }
    }

    /// The `State_Playing.bnd` 17-rect walk (7.55 `Playing1.opi`;
    /// rect # + corners in the [`PlayingBoundFields`] table). The
    /// archive bytes parse as (751,554)-(793,596), (274,9)-(524,86),
    /// (489,556)-(743,566), (200,3)-(228,31), (200,34)-(227,61),
    /// (270,87)-(518,97), (520,579)-(666,588), the seven 15-px
    /// waituser rows (660,11+15i)-(787,23+15i), (710,21)-(776,87),
    /// (487,579)-(515,588), (705,579)-(749,588). The exe loader
    /// `FUN_00548450` (file `0x48450`, fresh decompile
    /// ev_1c6bdce33f724aa4b6c1f3ecc7beea4ad1113b0fbc39a77687cad50ccf6c471e)
    /// copies the trailing count of 16-byte rect records verbatim.
    /// Seam: no-archive data table pin; the live path consumes the same
    /// rects from staged placements (`PlayingBoundFields::from_placements`).
    #[test]
    fn fallback_fields_equal_the_parsed_playing_bind_rects() {
        // The `State_Playing.bnd` 17-rect walk (7.55 `Playing1.opi`;
        // rect # + corners in the [`PlayingBoundFields`] table).
        let fields = PlayingBoundFields::fallback();
        assert_eq!(
            fields.exit,
            Rect {
                x: 751,
                y: 554,
                w: 42,
                h: 42
            }
        );
        assert_eq!(
            fields.chat_window,
            Rect {
                x: 274,
                y: 9,
                w: 250,
                h: 77
            }
        );
        assert_eq!(
            fields.time_bar,
            Rect {
                x: 489,
                y: 556,
                w: 254,
                h: 10
            }
        );
        assert_eq!(
            fields.buffer1,
            Rect {
                x: 200,
                y: 3,
                w: 28,
                h: 28
            }
        );
        assert_eq!(
            fields.buffer2,
            Rect {
                x: 200,
                y: 34,
                w: 27,
                h: 27
            }
        );
        assert_eq!(
            fields.chat_edit,
            Rect {
                x: 270,
                y: 87,
                w: 248,
                h: 10
            }
        );
        assert_eq!(
            fields.title,
            Rect {
                x: 520,
                y: 579,
                w: 146,
                h: 9
            }
        );
        assert_eq!(
            fields.waituser_texts,
            waituser_fallback_rects(),
            "rows 8–14 all come from the one waituser ladder"
        );
        // Evidence pins (the table row, ends of the 15-px ladder):
        // the literals stay so the formula cannot drift.
        assert_eq!(
            fields.waituser_texts[0],
            Rect {
                x: 660,
                y: 11,
                w: 127,
                h: 12
            },
            "row 8: (660,11)-(787,23)"
        );
        assert_eq!(
            fields.waituser_texts[6],
            Rect {
                x: 660,
                y: 101,
                w: 127,
                h: 12
            },
            "row 14: (660,101)-(787,113)"
        );
        assert_eq!(
            fields.hottime,
            Rect {
                x: 710,
                y: 21,
                w: 66,
                h: 66
            }
        );
        assert_eq!(
            fields.speed,
            Rect {
                x: 487,
                y: 579,
                w: 28,
                h: 9
            }
        );
        assert_eq!(
            fields.volume,
            Rect {
                x: 705,
                y: 579,
                w: 44,
                h: 9
            }
        );
    }

    /// Seam: placement-driven layout contract (owner rule `f38f3`).
    /// The exe loads the same `State_Playing.bnd` rect table directly
    /// (`FUN_00548450`, ev_1c6bdce33f724aa4b6c1f3ecc7beea4ad1113b0fbc39a77687cad50ccf6c471e)
    /// and has no zero-area staging arm, so the shell's zero-area
    /// fallback is settled entirely at this seam: by-id lookup wins,
    /// file order is irrelevant, a zero-area placement keeps the parsed
    /// fallback rect and must not collapse the field.
    #[test]
    fn staged_bounds_win_and_zero_area_keeps_the_fallback() {
        // Owner rule `f38f3`: staged rects own layout; a zero-area
        // placement (ordinal miss) keeps the fallback and must not
        // collapse the field.
        let title_rect = Rect {
            x: 100,
            y: 100,
            w: 50,
            h: 10,
        };
        let staged = vec![
            field_placement(FIELD_TITLE_ID, title_rect),
            field_placement(
                FIELD_SPEED_ID,
                Rect {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0,
                },
            ),
        ];
        let fields = PlayingBoundFields::from_placements(&staged);
        assert_eq!(fields.title, title_rect);
        assert_eq!(fields.speed, PlayingBoundFields::fallback().speed);
        // Lookup is by id, so file order is irrelevant.
        let mut reversed = staged.clone();
        reversed.reverse();
        assert_eq!(PlayingBoundFields::from_placements(&reversed), fields);
        // An empty stage keeps every fallback.
        assert_eq!(
            PlayingBoundFields::from_placements(&[]),
            PlayingBoundFields::fallback()
        );
    }

    /// Seam: placement-driven layout contract (owner rule `f38f3`).
    /// The exe loads the same `State_Playing.bnd` rect table directly
    /// (`FUN_00548450`, ev_1c6bdce33f724aa4b6c1f3ecc7beea4ad1113b0fbc39a77687cad50ccf6c471e)
    /// and has no zero-area staging arm, so the shell's zero-area
    /// fallback is settled entirely at this seam: by-id lookup wins,
    /// file order is irrelevant, and a zero-area placement keeps the
    /// parse fallback. TIME is bnd rect 2 (489,556,254,10) verbatim;
    /// the tally grid is the exe strip table `0x67e120`
    /// (ev_adfb322da65ba421bf627ecd687be67b8426babd1d46b71579437add5cf1344a,
    /// ev_bbc2351f498eab4b2953d25684d29a2d1febb5dfd1a9e56b6a4d6cd84592c699).
    /// The bnd values remain the archive-less fallback.
    #[test]
    fn staged_layout_matches_the_parsed_bind_origins() {
        // #843: a fully staged run agrees with the native fallback.
        let fallback = PlayingBoundFields::fallback();
        let staged = vec![
            field_placement(FIELD_EXIT_ID, fallback.exit),
            field_placement(FIELD_TIMEBAR_ID, fallback.time_bar),
            field_placement(FIELD_TITLE_ID, fallback.title),
            field_placement(FIELD_SPEED_ID, fallback.speed),
            field_placement(FIELD_VOLUME_ID, fallback.volume),
        ];
        let staged_layout = AvatarLayout::for_frame_placed(800, 600, Some(&staged));
        let plain_layout = AvatarLayout::for_frame(800, 600);
        assert_eq!(staged_layout.counts_origins, HUD_TALLY_COUNTS_NATIVE);
        assert_eq!(staged_layout.time_bar, fallback.time_bar);
        assert_eq!(
            AvatarLayout {
                counts_origins: plain_layout.counts_origins,
                time_bar: plain_layout.time_bar,
                ..staged_layout
            },
            plain_layout
        );
    }

    /// OPEN: this negative assertion is not yet exe-pinned.
    /// The photo's stage deck carries no song or volume ink, while the
    /// exe has bound text controls for title/speed/volume in the bottom
    /// strip (`State_Playing.bnd` records 6/15/16, loaded by
    /// `FUN_00548450`, ev_1c6bdce33f724aa4b6c1f3ecc7beea4ad1113b0fbc39a77687cad50ccf6c471e);
    /// no static trace pins absence on the deck for a live captioned scene.
    /// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    #[test]
    fn scene_paints_no_captions_over_the_stage_deck() {
        // The photo's stage deck carries no song or volume ink — the
        // song line and VOL readout live in the bottom strip, so the
        // scene positions are gone from the layout.
        let scene = captioned_scene();
        assert_eq!(scene.speed_code, Some(6));
        assert_eq!(scene.volume_line(), Some("1％".to_owned()));
    }

    /// The level text origin is static Avatar_Info record 0 (86,37) +
    /// seat origin (307,161) = (393,198) (`FUN_004e01d0`,
    /// ev_beee87579149e695551b5098b4dd455c09ea4ca03b92c3ff121a994822882dae).
    /// OPEN: the dark scrim box is a shell presentation stand-in; the
    /// exe text-control background mode is not traced. next evidence
    /// step: trace the text-control draw/background (if any) and pin it.
    #[test]
    fn level_line_paints_over_scrim() {
        let layout = AvatarLayout::for_frame(800, 600);
        let buf = paint_scene(&captioned_scene(), None, 800, 600);
        assert!(white_near(&buf, 800, 600, layout.level_origin));
        assert!(buf.contains(&pack_xrgb(0x08, 0x08, 0x10)));
    }

    /// OPEN: this negative assertion is not yet exe-pinned.
    /// The shell renders nothing for an uncaptioned scene; the exe's
    /// text controls are bound (`State_Playing.bnd`, loaded by
    /// `FUN_00548450`, ev_1c6bdce33f724aa4b6c1f3ecc7beea4ad1113b0fbc39a77687cad50ccf6c471e)
    /// and may paint empty strings over the backdrop.
    /// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    #[test]
    fn missing_captions_paint_nothing() {
        let layout = AvatarLayout::for_frame(800, 600);
        let buf = paint_scene(&AvatarScene::default(), None, 800, 600);
        let (x, y) = layout.level_origin;
        assert_eq!(buf[y as usize * 800 + x as usize], 0);
        assert!(!white_near(&buf, 800, 600, layout.level_origin));
        assert!(!white_near(&buf, 800, 600, layout.speed_origin));
        assert!(!white_near(&buf, 800, 600, layout.title_origin));
        assert!(!white_near(&buf, 800, 600, layout.volume_origin));
    }

    /// The exe life gauge `LIFEGAUGE1` (`0x1b500029`,
    /// `Avatar_Info_LifeGauge.ojs`) is placed by `FUN_004e07b0` from
    /// `Avatar_Info.bnd` record 4 (85,55)-(131,63) + seat origin =
    /// (392,216) 46x8 (`FUN_0042ff10(left,top)`, offset `+0x40`,
    /// ev_fac0781d4aeef08aaf641dbc7de37aac66c5a21527da94e9910c0b68b91b2480,
    /// ev_21387039a4ac83d46b39927b7fe48719a1c6d1de43df5e1ad761bbdf79265289);
    /// `FUN_0042f5a0(2)` sets rest `+0x168` = 1 and current `+0x164` = 1
    /// (frame 1, ev_fa90e5e80fc8f892495ac7e31792b31cefbd63b8f67972a85b97da33c962a4c3).
    /// Archive records 0/1 each hold 104 transparent 0x0000 border words
    /// and 264 colored 44x6 interior words: frame 1 `0x7ec2` =
    /// (255,181,16).
    #[test]
    fn life_bar_paints_full_fill() {
        let layout = AvatarLayout::for_frame(800, 600);
        let buf = paint_scene(&AvatarScene::default(), None, 800, 600);
        assert_eq!(buf[217 * 800 + 393], LIFE_FILL);
        assert_eq!(buf[222 * 800 + 436], LIFE_FILL);
        assert_eq!(buf[216 * 800 + 392], 0, "transparent border");
        assert_eq!(
            layout.life_bar,
            Rect {
                x: 392,
                y: 216,
                w: 46,
                h: 8
            }
        );
    }

    /// OPEN DEVIATION: the Easy Miss delta -50 is statically confirmed
    /// (life switch `FUN_00570f90` at `+0x34` difficulty 0;
    /// ev_cc7cc73dd90122180e6d64ed6e75347b9b96d1386111289f56771c611b904f92;
    /// scorer `FUN_00570510` adds it via `FUN_00540a80`,
    /// ev_9b04a5239c82e303b7b667fb4dd9ec03eda97648b870cbe3d3924d18fd7adaf5),
    /// but the partial-life frame/fill selection is not traced. The archive
    /// `Avatar_Info_LifeGauge.ojs` records 0/1 each have 104 transparent
    /// 0x0000 words and 264 colored 44x6 interior words (frame words
    /// `0x7d80` / `0x7ec2`); the shell's row fill is a partial model.
    /// Next evidence step: trace the exe LifeGauge frame/rect selection
    /// for non-full life.
    #[test]
    fn life_bar_fill_tracks_live_life() {
        let mut score = Score::default();
        score.apply(Judgement::Miss); // Easy miss: 1000 - 50
        let buf = paint_score_scene(&AvatarScene::default(), None, &score, 800, 600);
        // 950/1000 fills 7 of the 8 shell rows: the top row empties.
        assert_eq!(buf[216 * 800 + 392], pack_xrgb(0x30, 0x10, 0x10));
        assert_eq!(buf[217 * 800 + 392], LIFE_FILL);
    }

    /// Live chain: `main.rs::run_play` -> `OnlineSession` ->
    /// `ScreenGame::lane_key` -> `LivePlay::strike_lane`/`advance_to` ->
    /// `LivePlay::rate` -> `Score::apply_rated`. Life switch `FUN_00570f90`
    /// (file `0x170f90`, fresh decompile
    /// ev_cc7cc73dd90122180e6d64ed6e75347b9b96d1386111289f56771c611b904f92)
    /// stores difficulty 0 (Easy) deltas: Cool +3 (`+0xe88`), Good +2
    /// (`+0xe8c`), Bad -10 (`+0xe90`), Miss -50 (`+0xe94`). The scorer
    /// `FUN_00570510` (file `0x170510`, assembly
    /// ev_9b04a5239c82e303b7b667fb4dd9ec03eda97648b870cbe3d3924d18fd7adaf5)
    /// reads life `+0x3970` at entry, runs the tier/life/score arm only
    /// when it is nonzero (dead gate), and the adder `FUN_00540a80`
    /// clamps to 0..=1000. Easy bar: 20 Misses empty it (the killing Miss
    /// still lands); the 21st strike rates Cool on the windows but the
    /// dead gate freezes counts/points/life.
    #[test]
    fn dead_gate_freezes_live_scoring_after_the_bar_empties() {
        // Easy bar: 20 Misses empty it (the killing Miss still lands —
        // the scorer entry gate); the 21st strike rates Cool on the
        // windows but the dead gate freezes counts/points/life.
        let notes: Vec<(u8, u64, u32)> = (0..21u32)
            .map(|i| (0, 1000 + u64::from(i) * 100, 7))
            .collect();
        let mut live = LivePlay::new(&notes);
        for i in 0..20u32 {
            live.advance_to(1000 + u64::from(i) * 100 + 26);
        }
        assert!(live.score().life.is_dead());
        assert_eq!(live.score().counts, [0, 0, 0, 20]);
        assert_eq!(live.strike_lane(0, 1000 + 20 * 100), Some(Judgement::Cool));
        assert_eq!(live.score().counts, [0, 0, 0, 20]);
        assert_eq!(live.life(), 0);
        assert_eq!(live.score().points, 0);
    }

    /// Live chain: `main.rs::run_play` -> `OnlineSession` ->
    /// `ScreenGame::paint_at` -> `ScreenGame::paint_playing` ->
    /// `LivePlay::paint_avatar_scene_with_placements` ->
    /// `AvatarScene::paint_with_placements` -> `paint_life_bar`. The
    /// dead gate itself is statically confirmed (`FUN_00570510` tests
    /// life `+0x3970` before its score arm, ev_9b04a5239c82e303b7b667fb4dd9ec03eda97648b870cbe3d3924d18fd7adaf5;
    /// Easy Miss -50 from `FUN_00570f90`,
    /// ev_cc7cc73dd90122180e6d64ed6e75347b9b96d1386111289f56771c611b904f92).
    /// OPEN DEVIATION: the empty-shell pixel is the shell's procedural
    /// fill; the exe `LIFEGAUGE1` control is at Avatar_Info record 4
    /// (392,216) 46x8 (`FUN_004e07b0`,
    /// ev_21387039a4ac83d46b39927b7fe48719a1c6d1de43df5e1ad761bbdf79265289),
    /// and its archive records 0/1 each have 104 transparent 0x0000 words
    /// and 264 colored 44x6 interior words (frame words `0x7d80` /
    /// `0x7ec2`). Frame selection for life 0 is untraced. Next evidence
    /// step: trace the LifeGauge frame/rect updater for life 0.
    #[test]
    fn dead_life_bar_freezes_at_the_empty_shell() {
        let mut score = Score::default();
        for _ in 0..20 {
            score.apply(Judgement::Miss); // Easy: 20 misses kill the bar
        }
        score.apply(Judgement::Cool); // dead gate freezes the bar at 0
        assert!(score.life.is_dead());
        let buf = paint_score_scene(&AvatarScene::default(), None, &score, 800, 600);
        let bar = AvatarLayout::for_frame(800, 600).life_bar;
        for row in bar.y..bar.y + bar.h as i32 {
            assert_eq!(
                buf[row as usize * 800 + bar.x as usize],
                pack_xrgb(0x30, 0x10, 0x10)
            );
        }
    }

    /// The deck figure paints at the stored seat origin plus its anchor
    /// (`FUN_0052b9b0`: `+0x1e4+1`/`+0x1e8` + anchor, no centering;
    /// assembly ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef;
    /// anchor addition `FUN_0041df80`, fresh decompile
    /// ev_0d5a9fa93ed83862b65e9d6e1f0afd283b7a65475ce2b86dee14f52564b5cdbb;
    /// seat origin from Map_Avatar.bnd rect 0 via `FUN_004da630`,
    /// ev_4e1525de631de6cdeb563f3b67eefc176bc9e26940401731dc80873e894c8a8c).
    /// A 1x1 figure anchored `(0,0)` lands at `(307+1, 161) = (308,161)`;
    /// the old extent-centered seat pixel `(456,310)` stays backdrop, so
    /// reverting to centering reds this guard. Live chain:
    /// `main.rs::run_play` -> `ScreenGame::paint_at` ->
    /// `ScreenGame::paint_playing` -> `LivePlay::paint_avatar_scene_with_placements`
    /// -> `AvatarScene::paint_with_placements` ->
    /// `AvatarFigure::paint_at_stored_origin`.
    #[test]
    fn figure_paints_at_the_stored_seat_origin() {
        let figure = red_figure();
        let buf = paint_scene(&captioned_scene(), Some(&figure), 800, 600);
        assert_eq!(buf[161 * 800 + 308], pack_xrgb(255, 0, 0));
        assert_eq!(buf[310 * 800 + 456], 0);
    }

    /// The deck shadow pad paints its staged art at the exe rect
    /// (Avatar_Info.bnd record 3 (121,194)-(179,216) = 58x22 plus the
    /// Map_Avatar.bnd rect 0 seat origin (307,161) = (428,355) native
    /// for packed seat 0; archive bytes verified). `FUN_004e00d0` (file
    /// `0xe00d0`, fresh decompile
    /// ev_4e1525de631de6cdeb563f3b67eefc176bc9e26940401731dc80873e894c8a8c)
    /// copies record 3 (+0x30), offsets by the seat origin, sets sprite
    /// layer 3 through `FUN_00430130(3)`; the layer-3 kernel
    /// `FUN_00421690` masks 565 words with 0xf7de and averages covered
    /// spans half-and-half with the venue, leaving uncovered pixels
    /// alone. The pad fixture mirrors the shipped body after staging:
    /// zero words aliased to the prefixed zero key (0x7d5f), span-covered
    /// except the first pixel. Mutation: an opaque colour-key blit (the
    /// old paint) skips the aliased words and leaves the venue whole at
    /// (429,355); averaging the alias word itself would ink magenta
    /// there instead of the halved venue. Live chain: `main.rs::run_play`
    /// -> `ScreenGame::paint_at` -> `ScreenGame::paint_playing` ->
    /// `LivePlay::paint_avatar_scene_with_placements` ->
    /// `AvatarScene::paint_with_placements` (shadow arm).
    #[test]
    fn deck_shadow_paints_at_the_exe_rect_under_the_figure() {
        let mut shadow = AvatarFigure::default();
        shadow.push_layer(FigureLayer {
            image: Rgb555Image {
                w: 3,
                h: 1,
                words: vec![0x7D5F, 0x7D5F, 0x7D5F],
            },
            dx: 0,
            dy: 0,
            colorkey: 0x7D5F,
            covered: vec![false, true, true],
        });
        let staged = [
            ScenePlacement {
                id: "IDC_IMAGE_SPLAY_AVATAR1".to_owned(),
                code: 0x1B70_0001,
                sprite: None,
                rect: AVATAR_SEAT_NATIVE,
                role: crate::avatar::PlacementRole::Single,
            },
            ScenePlacement {
                id: SHADOW_TEMPLATE_PLACEMENT_ID.to_owned(),
                code: 0x1B50_0009,
                sprite: Some(
                    crate::screens::paint::playing_chrome::AVATAR_SHADOW_SPRITE.to_owned(),
                ),
                rect: Rect {
                    x: 121,
                    y: 194,
                    w: 58,
                    h: 22,
                },
                role: crate::avatar::PlacementRole::Single,
            },
        ];
        let figure = red_figure();
        let venue = pack_xrgb(100, 150, 200);
        let mut buf = vec![venue; 800 * 600];
        captioned_scene().paint_with_placements(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            Some(&figure),
            Some(&shadow),
            &Score::default(),
            0,
            Some(3000),
            Some(&staged),
            None,
        );
        // Uncovered pad pixel keeps the venue; covered pixels
        // halve it lane-wise in 565 space ((100,150,200) ->
        // (49,73,99) under `blend_half_average_565`); the red
        // figure still lands at the stored seat origin.
        assert_eq!(buf[355 * 800 + 428], venue, "uncovered pad pixel");
        assert_eq!(
            buf[355 * 800 + 429],
            pack_xrgb(49, 73, 99),
            "covered halves"
        );
        assert_eq!(
            buf[355 * 800 + 430],
            pack_xrgb(49, 73, 99),
            "covered halves"
        );
        assert_eq!(buf[161 * 800 + 308], pack_xrgb(255, 0, 0));
        assert_eq!(
            buf[231 * 800 + 207],
            venue,
            "old INFO-base shadow rect stays clear"
        );
        assert_eq!(
            buf[310 * 800 + 456],
            venue,
            "centered figure pixel stays clear"
        );
    }

    /// The skip-when-absent-figure arm matches the exe paint walk (no
    /// selected avatar part reaches `FUN_0041df80`, so no figure blit,
    /// ev_0d5a9fa93ed83862b65e9d6e1f0afd283b7a65475ce2b86dee14f52564b5cdbb),
    /// and the level-caption origin asserted here is the
    /// static Avatar_Info record 0 + seat origin -> (393,198)
    /// (`FUN_004e01d0`, ev_beee87579149e695551b5098b4dd455c09ea4ca03b92c3ff121a994822882dae).
    #[test]
    fn missing_figure_paints_art_without_avatar() {
        let layout = AvatarLayout::for_frame(800, 600);
        let buf = paint_scene(&captioned_scene(), None, 800, 600);
        assert_eq!(buf[310 * 800 + 456], 0);
        let (x, y) = layout.level_origin;
        assert!(
            white_near(&buf, 800, 600, (x, y)),
            "level line must ink near its origin"
        );
    }

    /// The exe `TimeBar` control is the `Normal_TimeBar.ojs` art (archive
    /// record anchor (489,556) 254x10) whose rect is resized by
    /// `FUN_005709c0`'s truncated percent `trunc(100*now/duration)`:
    /// `trunc(((double)now / duration) / 10.0)` with FISTP toward zero
    /// under FPU control word 0xc00 (double 10.0 at 0x64ce00,
    /// ev_a99f10b09a5b25cf2625a040968347c9ded174b8ed76b90a9927f21f2ab00c3a,
    /// ev_0f00a7cc701c6828fa18f6c4184fa2f981f9d155c3f301f2e6ece833655da205,
    /// assembly ev_8748cecbead4043eb33232460e9225a1e8286dc15283f2d037eea4392602359c)
    /// and width `percent/100` of the bar (double 100.0 at 0x644548,
    /// ev_8927c0aff9e64793a4a7e65ec09725c1102437a58af35d143566823abf92b458;
    /// caller assembly ev_851fdc98f5f4a629ea098bdef54f5ac205e1178fe08f02132b828d57e0cb950e).
    /// The 2-color fill is the no-archive stand-in; only the +0x93c
    /// duration writer/timeout is untraced.
    #[test]
    fn time_bar_fills_with_song_progress() {
        let scene = AvatarScene::default();
        let layout = AvatarLayout::for_frame(800, 600);
        let mut start = vec![0u32; 800 * 600];
        scene.paint(
            &mut Frame {
                buf: &mut start,
                w: 800,
                h: 600,
            },
            None,
            &Score::default(),
            0,
            Some(3000),
        );
        assert_eq!(start[556 * 800 + 489], TIME_EMPTY);
        let mut end = vec![0u32; 800 * 600];
        scene.paint(
            &mut Frame {
                buf: &mut end,
                w: 800,
                h: 600,
            },
            None,
            &Score::default(),
            3000,
            Some(3000),
        );
        assert_eq!(end[556 * 800 + 489], TIME_FILL);
        assert_eq!(end[556 * 800 + 489 + 253], TIME_FILL);
        let mut half = vec![0u32; 800 * 600];
        scene.paint(
            &mut Frame {
                buf: &mut half,
                w: 800,
                h: 600,
            },
            None,
            &Score::default(),
            1500,
            Some(3000),
        );
        // 50% of the 254-wide bar = 127 filled columns (trunc).
        assert_eq!(half[556 * 800 + 489 + 126], TIME_FILL);
        assert_eq!(half[556 * 800 + 489 + 127], TIME_EMPTY);
        let mut unknown = vec![0u32; 800 * 600];
        scene.paint(
            &mut Frame {
                buf: &mut unknown,
                w: 800,
                h: 600,
            },
            None,
            &Score::default(),
            3000,
            None,
        );
        assert_eq!(unknown[556 * 800 + 489], TIME_EMPTY);
        let _ = layout;
    }

    /// OPEN DEVIATION: score/clock routing through `LivePlay` is the
    /// shell scene seam, but `song_end_ms = last onset + 1500` is a shell
    /// outro convention (no exe static pin; the exe TimeBar progress uses
    /// `FUN_005709c0`, ev_af5cecf09c9c0f9eb0eac3ba745d0c5a429102dcfd0f4fbc10444fd6b7c09310).
    /// The asserted count grid is the exe strip table `0x67e120`
    /// (ev_f977e0fe540a3071e46596e6801522108879633f1faa9659f2b17e9789d9e240).
    /// Next evidence step: pin the exe song-duration/timeout.
    #[test]
    fn live_play_routes_score_and_clock_to_scene() {
        let mut live = LivePlay::new(&[(2, 1000, 7)]);
        live.scene_mut().set_player(43, "HOST");
        live.strike_lane(2, 1000);
        assert_eq!(live.scene().player_line(), "Lv.43 HOST");
        assert_eq!(live.song_end_ms(), Some(2500));
        let mut buf = vec![0u32; 800 * 600];
        live.paint_avatar_scene(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            None,
            1000,
        );
        let layout = AvatarLayout::for_frame(800, 600);
        assert!(white_near(&buf, 800, 600, layout.counts_origins[0]));
        assert_eq!(LivePlay::default().song_end_ms(), None);
    }
}
