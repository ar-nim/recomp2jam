//! Skill-ring lane effects: mirror, shuffle, per-measure reshuffle.
//!
//! How the 7.55 client applies them (behavior paraphrased from the
//! executable; never original code):
//! - The room key-mode byte lives at VA `0x7789e4` (file `0x3789e4`).
//!   It mirrors room field `+0x20d`, which the room message `0x24200002`
//!   handler syncs over the network (`FUN_00436360`, file `0x36360`,
//!   dossier `ev_6838819a…`). Session defaults (byte = 2, 7KEY) are
//!   written by `FUN_00495110` (file `0x95110`, dossier `ev_5b520d70…`).
//! - Lane-map setup `FUN_00571c30` (file `0x171c30`, dossier
//!   `ev_41695a9b…`) seeds the CRT generator (`_srand` at VA `0x5f7229`,
//!   file `0x1f7229`) and builds the source→destination lane table:
//!   full reversal for mirror, [`shuffled_full`] for the N-lane ring,
//!   [`shuffled_narrow`] for the 3-lane ring, identity otherwise.
//!   The shuffle width (`+0x82c`) is initialized to 7 at file `0x1717e3`.
//! - The gameplay planner `FUN_00574330` (file `0x174330`, dossier
//!   `ev_d880e00e…`) rebuilds the table at every plain measure and once
//!   per hold-note span, then spawns notes through it. It returns
//!   immediately unless its stack argument is 3 (`0x574374` CMP/JNZ,
//!   `ev_16ed5f7fe3cacacee1a92b0c71368147bc0f211ffa73c4021301bca2f1f13459`);
//!   the loader passes the type-2 mode from `FUN_0056ffa0`, so only
//!   Panic (kind 4 -> mode 3) enters the planner. Random (kind 3 ->
//!   mode 2) shuffles once at chart load.
//!
//! Ring items select these modes through shipped `Itemdata_Korea.dat`
//! row byte `+10` (`ring_kind`), copied into the equipped vector's byte
//! `+6`: mirror=2, random=3, panic=4, hidden=5, sudden=6, dark=7,
//! reverse-dark=9. The CRT generator itself is not reproduced here —
//! builders take any `next_random` word source, so tests pin the swap
//! algorithm with a stub instead of depending on CRT internals.

use super::Lane;
use crate::chart::LevelChart;
use o2jam_file::OJN_TICKS_PER_MEASURE;

/// Lane count the N-lane shuffle width starts at (7-key play).
pub const FULL_WIDTH_LANES: usize = 7;
/// Slot count of the narrow shuffle table (lanes 0..4, slot 1 unused).
pub const NARROW_SLOT_COUNT: usize = 4;
/// Narrow-table slot the builders never touch.
pub const NARROW_UNUSED_SLOT: usize = 1;
/// Modulus the narrow builder draws (`rand() % 3`).
pub const NARROW_DRAW_MODULUS: u32 = 3;

/// Source→destination lane table: `destination(source)` selects which
/// lane object plays a note read from `source`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaneMap {
    destinations: Vec<Lane>,
}

impl LaneMap {
    /// Straight-through map: every source plays its own lane.
    #[must_use]
    pub fn identity(width: usize) -> Self {
        Self {
            destinations: (0..width as Lane).collect(),
        }
    }

    /// Mirror map: lane `i` plays lane `width - 1 - i` (left-right flip,
    /// no randomness — the in-exe mirror path).
    #[must_use]
    pub fn mirrored(width: usize) -> Self {
        let width = width as Lane;
        Self {
            destinations: (0..width).map(|source| width - 1 - source).collect(),
        }
    }

    /// N-lane shuffle: identity fill, then one `rand() % width` swap per
    /// lane (`FUN_00573940`, file `0x173940`, dossier `ev_e65f8622…`).
    /// An empty width yields an empty map (the original divides by the
    /// width, so callers must pass the real lane count).
    pub fn shuffled_full(width: usize, next_random: &mut impl FnMut() -> u32) -> Self {
        let mut map = Self::identity(width);
        for source in 0..width {
            let drawn = (next_random() % width as u32) as usize;
            map.destinations.swap(source, drawn);
        }
        map
    }

    /// 3-lane shuffle over [`NARROW_SLOT_COUNT`] slots, skipping
    /// [`NARROW_UNUSED_SLOT`] (`FUN_00573a10`, file `0x173a10`, dossier
    /// `ev_327cea5d…`): each touched slot draws `rand() % 3`; a drawn 1
    /// swaps slot 2 with slot `i % 3`, any other draw swaps slot `drawn`
    /// with slot `i % width`. The exe has no zero-width guard: the else
    /// arm divides by the lane width (`+0x82c`, normally 7), so width 0
    /// divides by zero. The model keeps the same division (panic).
    pub fn shuffled_narrow(width: usize, next_random: &mut impl FnMut() -> u32) -> Self {
        let mut map = Self::identity(NARROW_SLOT_COUNT);
        for source in 0..NARROW_SLOT_COUNT {
            if source == NARROW_UNUSED_SLOT {
                continue;
            }
            let drawn = next_random() % NARROW_DRAW_MODULUS;
            if drawn == NARROW_UNUSED_SLOT as u32 {
                let other = source % NARROW_DRAW_MODULUS as usize;
                map.destinations.swap(2, other);
            } else {
                let other = source % width;
                map.destinations.swap(drawn as usize, other);
            }
        }
        map
    }

    /// Destination lane for a note read from `source`, or `None` when
    /// `source` is outside the table.
    #[must_use]
    pub fn destination(&self, source: Lane) -> Option<Lane> {
        self.destinations.get(usize::from(source)).copied()
    }

    /// Slot count of this table.
    #[must_use]
    pub fn width(&self) -> usize {
        self.destinations.len()
    }

    /// Spawn a chart through this map: every hit on a covered source
    /// lane moves to its destination lane (backing notes are untouched).
    pub fn apply_to_chart(&self, chart: &mut LevelChart) {
        for hit in &mut chart.hits {
            if let Some(destination) = self.destination(hit.lane) {
                hit.lane = destination;
            }
        }
        chart.hits.sort_by_key(|hit| hit.tick);
    }
}

/// Measure index of an absolute tick (192 ticks per measure).
#[must_use]
pub fn measure_index_of_tick(tick: u64) -> u64 {
    tick / u64::from(OJN_TICKS_PER_MEASURE)
}

/// Per-measure rebuild rule for the shuffle rings.
///
/// Mirrors the planner (`FUN_00574330`, file `0x174330`,
/// ev_4f0fbcb0b9e23b8b49036f2a78cd5a29f4a451dec214efdda44bdb8c4ec100ce):
/// the lane table is rebuilt at every plain measure and once at the
/// start of each hold-note span. Before grouping, the flag builder
/// extends a flagged hold run by one following measure, so that next
/// measure shares the span's map (`effective = raw || previous_raw`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MeasureReshuffle {
    hold_span_open: bool,
    previous_hold: bool,
}

impl MeasureReshuffle {
    /// Whether the next measure needs a freshly built table. The raw
    /// hold flag is extended by one measure after a flagged run before
    /// grouping, matching the exe flag-extension pass.
    pub fn should_rebuild_map(&mut self, measure_has_hold: bool) -> bool {
        let effective = measure_has_hold || self.previous_hold;
        let rebuild = !effective || !self.hold_span_open;
        self.hold_span_open = effective;
        self.previous_hold = measure_has_hold;
        rebuild
    }
}

/// Session modifier byte default (VA `0x7789e4`), written by
/// `FUN_00495110` (file `0x95110`): the N-lane shuffle builder.
///
/// The room message `0x24200002` handler mirrors room field `+0x20d`
/// into this byte; value 2 takes a player-count gate in one room path.
pub const MODIFIER_BYTE_DEFAULT: u8 = 2;
/// Modifier byte building the N-lane swap table (`FUN_00573940`).
pub const MODIFIER_BYTE_FULL_SHUFFLE: u8 = 2;
/// Modifier byte building the 3-lane table (`FUN_00573a10`).
pub const MODIFIER_BYTE_NARROW_SHUFFLE: u8 = 0;

/// Effect ring from the avatar-shop catalog (`Itemdata_Korea.dat` in
/// `Image/avatar.opa`): mirror flips left-right, random shuffles the
/// lanes, hidden covers the bottom fifth, sudden shows only it,
/// dark shows only the middle fifth, reverse-dark covers the middle
/// fifth, and panic (super-random) shuffles the same way.
///
/// Catalog row byte `+10` (`ring_kind`) is the ring code the exe reads
/// from the equipped vector's byte `+6`; the shipped `Itemdata_Korea.dat`
/// rows (locals read 2026-12-11 via `parse_avatar_item_table` on the
/// installed `avatar.opa`: ids 1495/1499/1503/1507/1511/1515/1519 and
/// their permanent twins) give mirror=2, random=3, panic=4, hidden=5,
/// sudden=6, dark=7, reverse-dark=9. Type-2 rings (2/3/4) reach
/// `FUN_0056ffa0` (type byte `+0xb == 2`) and map kind 2/3/4 to
/// type-2 mode 1/2/3 consumed by `FUN_00571c30`
/// (`ev_dda9185d01dfe9d9ce24d72d53bb1f39069dd860ab223e8a897ca943b46f173f`);
/// type-3 rings (5/6/7/9/10/11) reach `FUN_0056f900`'s mode switch
/// (`ev_621327cbe6245c04b614ffb1b63c06a80984454fbb5d94f7e000d44fb35c731c`).
/// The second selector in `FUN_00571c30` (`DAT_007789e4`) is the room
/// key mode (`0` 3KEY, `2` 7KEY), not a ring byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillRing {
    /// Left-right flip, no randomness.
    Mirror,
    /// Shuffles the full lane table once at chart load (type-2 mode 2;
    /// the planner gate rejects mode 2).
    Random,
    /// Bottom fifth covered (lanes untouched).
    Hidden,
    /// Only the bottom fifth visible (lanes untouched).
    Sudden,
    /// Only the middle fifth visible (lanes untouched).
    Dark,
    /// Middle fifth covered (lanes untouched).
    ReverseDark,
    /// Fresh full shuffle every plain measure (type-2 mode 3; the only
    /// mode that enters `FUN_00574330`).
    Panic,
}

impl SkillRing {
    /// Every effect ring, in shipped catalog row order (consumable rings
    /// ids 1495 mirror, 1499 random, 1503 hidden, 1507 sudden, 1511 dark,
    /// 1515 panic/super-random, 1519 reverse-dark).
    #[must_use]
    pub fn all() -> [Self; 7] {
        [
            Self::Mirror,
            Self::Random,
            Self::Hidden,
            Self::Sudden,
            Self::Dark,
            Self::Panic,
            Self::ReverseDark,
        ]
    }

    /// Shipped `Itemdata_Korea.dat` row byte `+10` (`ring_kind`) for this
    /// ring: mirror 2, random 3, panic 4, hidden 5, sudden 6, dark 7,
    /// reverse-dark 9 (read from the installed catalog rows).
    #[must_use]
    pub const fn catalog_ring_kind(self) -> u8 {
        match self {
            Self::Mirror => 2,
            Self::Random => 3,
            Self::Panic => 4,
            Self::Hidden => 5,
            Self::Sudden => 6,
            Self::Dark => 7,
            Self::ReverseDark => 9,
        }
    }

    /// `FUN_0056ffa0` type-2 mode for the lane-affecting rings: kind 2 ->
    /// mode 1, kind 3 -> mode 2, kind 4 -> mode 3. Curtain rings return
    /// `None` (they are type-3 entries).
    #[must_use]
    pub const fn type2_mode(self) -> Option<u8> {
        match self {
            Self::Mirror => Some(1),
            Self::Random => Some(2),
            Self::Panic => Some(3),
            Self::Hidden | Self::Sudden | Self::Dark | Self::ReverseDark => None,
        }
    }

    /// `FUN_0056f900` `+300` mode for the curtain rings: kind 5 -> 1
    /// (hidden), 6 -> 2 (sudden), 7 -> 3 (dark), 9 -> 4 (reverse-dark).
    /// Lane rings return `None`.
    #[must_use]
    pub const fn type3_mode(self) -> Option<u8> {
        match self {
            Self::Hidden => Some(1),
            Self::Sudden => Some(2),
            Self::Dark => Some(3),
            Self::ReverseDark => Some(4),
            Self::Mirror | Self::Random | Self::Panic => None,
        }
    }

    /// Lane table for this ring: mirror reversal, the verified N-lane
    /// swap builder for random/panic, identity for the curtain rings.
    ///
    /// Random (catalog kind 3 -> type-2 mode 2) runs the setup builder
    /// `FUN_00571c30` once at chart load; the planner `FUN_00574330`
    /// returns immediately unless its stack argument is 3 (`0x574374`
    /// CMP/JNZ, `ev_16ed5f7f…`). Panic (kind 4 -> mode 3) also builds
    /// at setup and is the only ring that enters the planner to rebuild
    /// every plain measure and once per hold-note span
    /// (`ev_4f0fbcb0b9e23b8b49036f2a78cd5a29f4a451dec214efdda44bdb8c4ec100ce`, `ev_a31fcadb…`,
    /// `ev_632dc2e0…`, `ev_73068d57…`). The item text's split (random
    /// once per chart, super-random every measure) is corroborated.
    #[must_use]
    pub fn build_lane_map(self, width: usize, next_random: &mut impl FnMut() -> u32) -> LaneMap {
        match self {
            Self::Mirror => LaneMap::mirrored(width),
            Self::Random | Self::Panic => LaneMap::shuffled_full(width, next_random),
            Self::Hidden | Self::Sudden | Self::Dark | Self::ReverseDark => {
                LaneMap::identity(width)
            }
        }
    }

    /// Only Panic (type-2 mode 3) rebuilds the table every plain measure
    /// and once per hold-note span (`FUN_00574330`, `ev_4f0fbcb0…`,
    /// gate `ev_16ed5f7f…`). Random builds once at chart load.
    #[must_use]
    pub fn reshuffles_each_measure(self) -> bool {
        matches!(self, Self::Panic)
    }
}

/// Song-setup lane table (`FUN_00571c30`, file `0x171c30`, fresh read
/// ev_35b5ddd9df413af484645fbb9ae252a0bac98c3069f1df86b75772b8b366b8ac):
/// the function branches on BOTH arguments — the caller's `type2_mode`
/// (`FUN_0056ffa0` result, passed from `FUN_00571d60` arg 4; see the
/// call at VA `0x571e42`, ev_bc99a170c2d456c8d7240038290eb2e01c8e70fdb502a498c82f1ea6f569efac)
/// and the room key-mode byte `DAT_007789e4` (`0` 3KEY, `2` 7KEY).
///
/// - `type2_mode == 1`: key mode 0 seeds the identity table then swaps
///   slots 0 and 3; any other key mode writes the reversal `6 - i`.
/// - `type2_mode` 2 or 3: key mode 0 builds the narrow 4-slot table
///   (`FUN_00573a10`), key mode 2 the full 7-lane table (`FUN_00573940`);
///   any other key-mode value leaves the caller's buffer untouched (OPEN:
///   the model returns identity for that arm).
/// - any other `type2_mode` (0, 4+): identity, regardless of key mode.
#[must_use]
pub fn lane_map_for_setup(
    type2_mode: u8,
    modifier: u8,
    width: usize,
    next_random: &mut impl FnMut() -> u32,
) -> LaneMap {
    match type2_mode {
        1 => {
            if modifier == 0 {
                let mut map = LaneMap::identity(width);
                if map.destinations.len() > 3 {
                    map.destinations.swap(0, 3);
                }
                map
            } else {
                LaneMap::mirrored(width)
            }
        }
        2 | 3 => match modifier {
            MODIFIER_BYTE_NARROW_SHUFFLE => LaneMap::shuffled_narrow(width, next_random),
            MODIFIER_BYTE_FULL_SHUFFLE => LaneMap::shuffled_full(width, next_random),
            _ => LaneMap::identity(width),
        },
        _ => LaneMap::identity(width),
    }
}

/// Lane table for one raw session modifier byte (VA `0x7789e4`), the
/// `type2_mode` 2/3 arm of `FUN_00571c30` (file `0x171c30`): byte 2
/// builds the N-lane swap table, byte 0 the 3-lane table, anything else
/// plays straight through. The exe also branches on the type-2 equipped
/// mode (0/1/4+ play straight through; mode 1 mirrors or swaps 0/3) —
/// use [`lane_map_for_setup`] where that mode is known.
///
/// The mirror reversal's selector byte is room-side OPEN, so mirror is
/// worn through [`SkillRing::Mirror`] instead of here.
#[must_use]
pub fn lane_map_for_modifier_byte(
    modifier: u8,
    width: usize,
    next_random: &mut impl FnMut() -> u32,
) -> LaneMap {
    lane_map_for_setup(2, modifier, width, next_random)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::{TempoMap, TimedHit};

    fn stub_random(words: Vec<u32>) -> impl FnMut() -> u32 {
        let mut words = words.into_iter();
        move || words.next().expect("stub randomness exhausted")
    }

    fn empty_tempo() -> TempoMap {
        TempoMap {
            base_bpm: 120.0,
            changes: Vec::new(),
            meters: Vec::new(),
            measure_ticks: Vec::new(),
        }
    }

    /// `FUN_00571c30` mirror arm (file `0x171c30`, batch
    /// ev_35b5ddd9df413af484645fbb9ae252a0bac98c3069f1df86b75772b8b366b8ac):
    /// mode 1 + nonzero modifier writes `6 - i`.
    #[test]
    fn mirror_reverses_seven_lanes() {
        let map = LaneMap::mirrored(FULL_WIDTH_LANES);
        assert_eq!(
            (0..7).map(|lane| map.destination(lane)).collect::<Vec<_>>(),
            [
                Some(6),
                Some(5),
                Some(4),
                Some(3),
                Some(2),
                Some(1),
                Some(0)
            ]
        );
    }

    /// Reversal `6 - i` is self-inverse (same `FUN_00571c30` arm,
    /// ev_35b5ddd9…).
    #[test]
    fn mirror_is_its_own_inverse() {
        let map = LaneMap::mirrored(FULL_WIDTH_LANES);
        for lane in 0..FULL_WIDTH_LANES as Lane {
            let there = map.destination(lane).expect("covered lane");
            assert_eq!(map.destination(there), Some(lane));
        }
    }

    /// `FUN_00573940` (file `0x173940`, ev_35b5ddd9…): identity fill then
    /// one `rand() % width` swap per lane; always a permutation.
    #[test]
    fn full_shuffle_keeps_a_permutation() {
        let mut random = stub_random(vec![3, 1, 4, 1, 5, 9, 2]);
        let map = LaneMap::shuffled_full(FULL_WIDTH_LANES, &mut random);
        let mut destinations: Vec<Lane> = (0..7)
            .map(|lane| map.destination(lane).expect("covered lane"))
            .collect();
        destinations.sort_unstable();
        assert_eq!(destinations, [0, 1, 2, 3, 4, 5, 6]);
    }

    /// `FUN_00573940` swap golden (ev_35b5ddd9…): draws 3,1,4,1,5,2,6.
    #[test]
    fn full_shuffle_matches_fixed_draw_golden() {
        // Draws are `word % 7` per lane 0..6: 3,1,4,1,5,2,6.
        let mut random = stub_random(vec![3, 1, 4, 8, 5, 9, 6]);
        let map = LaneMap::shuffled_full(FULL_WIDTH_LANES, &mut random);
        let destinations: Vec<Lane> = (0..7)
            .map(|lane| map.destination(lane).expect("covered lane"))
            .collect();
        assert_eq!(destinations, vec![3, 0, 2, 1, 5, 4, 6]);
    }

    /// `FUN_00573a10` (file `0x173a10`, ev_35b5ddd9…,
    /// ev_4f0fbcb0…): no zero-width guard — the else arm divides by the
    /// lane width (`+0x82c`). Width 0 therefore divides by zero, not
    /// identity. The test pins the divide-by-zero panic from the width
    /// remainder (draw 0 takes the `% width` arm).
    #[test]
    fn narrow_shuffle_zero_width_panics_on_width_division() {
        let mut random = stub_random(vec![0, 0, 0, 0]);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            LaneMap::shuffled_narrow(0, &mut random)
        }));
        let panic = result.expect_err("exe divides by width +0x82c; no identity guard");
        let message = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("");
        assert!(
            message.contains("remainder with a divisor of zero")
                || message.contains("divide by zero"),
            "unexpected panic: {message}"
        );
    }

    /// `FUN_00573a10` writes slots 0,2,3 only; slot 1 is never written
    /// (ev_35b5ddd9…). The model starts from identity, so slot 1 reads 1;
    /// the exe caller never reads slot 1.
    #[test]
    fn narrow_shuffle_leaves_slot_one_untouched() {
        let mut random = stub_random(vec![1, 2, 0, 1]);
        let map = LaneMap::shuffled_narrow(FULL_WIDTH_LANES, &mut random);
        assert_eq!(map.width(), NARROW_SLOT_COUNT);
        assert_eq!(map.destination(NARROW_UNUSED_SLOT as Lane), Some(1));
    }

    /// `FUN_00573a10` swaps over the four-slot table (ev_35b5ddd9…);
    /// touched slots stay a permutation.
    #[test]
    fn narrow_shuffle_stays_a_permutation_of_four_slots() {
        let mut random = stub_random(vec![2, 0, 1, 2, 0, 1]);
        let map = LaneMap::shuffled_narrow(FULL_WIDTH_LANES, &mut random);
        let mut destinations: Vec<Lane> = (0..4)
            .map(|lane| map.destination(lane).expect("covered slot"))
            .collect();
        destinations.sort_unstable();
        assert_eq!(destinations, [0, 1, 2, 3]);
    }

    /// seam: pure table lookup helper.
    #[test]
    fn destination_returns_none_outside_the_table() {
        let map = LaneMap::identity(4);
        assert_eq!(map.destination(4), None);
    }

    /// seam: model of `FUN_00574330` lane reinsertion through the table
    /// (ev_35b5ddd9…).
    #[test]
    fn remapped_chart_moves_hits_through_the_map() {
        let mut chart = LevelChart {
            hits: vec![
                TimedHit {
                    lane: 0,
                    tick: 0,
                    sample_id: 1,
                    flags: 0,
                },
                TimedHit {
                    lane: 6,
                    tick: 192,
                    sample_id: 2,
                    flags: 0,
                },
            ],
            backing: Vec::new(),
            tempo: empty_tempo(),
        };
        LaneMap::mirrored(FULL_WIDTH_LANES).apply_to_chart(&mut chart);
        assert_eq!(chart.hits[0].lane, 6);
        assert_eq!(chart.hits[1].lane, 0);
    }

    /// seam: table lookup leaves out-of-range lanes fixed.
    #[test]
    fn remapped_chart_keeps_uncovered_lanes_in_place() {
        let mut chart = LevelChart {
            hits: vec![TimedHit {
                lane: 6,
                tick: 0,
                sample_id: 1,
                flags: 0,
            }],
            backing: Vec::new(),
            tempo: empty_tempo(),
        };
        LaneMap::identity(4).apply_to_chart(&mut chart);
        assert_eq!(chart.hits[0].lane, 6);
    }

    /// Catalog row `+10` kind 2 (mirror) reaches `FUN_0056ffa0` type-2
    /// mode 1; `FUN_00571c30` mode 1 with 7KEY (`DAT_007789e4` != 0)
    /// writes the `6 - i` reversal (ev_35b5ddd9…).
    #[test]
    fn mirror_ring_reverses_without_randomness() {
        let mut never_called = || -> u32 { panic!("mirror draws no randomness") };
        let map = SkillRing::Mirror.build_lane_map(FULL_WIDTH_LANES, &mut never_called);
        assert_eq!(SkillRing::Mirror.catalog_ring_kind(), 2);
        assert_eq!(SkillRing::Mirror.type2_mode(), Some(1));
        assert_eq!(map, LaneMap::mirrored(FULL_WIDTH_LANES));
        assert!(!SkillRing::Mirror.reshuffles_each_measure());
    }

    /// Catalog row `+10` kind 3 (random) -> `FUN_0056ffa0` type-2 mode
    /// 2; `FUN_00571c30` mode 2 with 7KEY builds the full shuffle
    /// (`FUN_00573940`) once at chart load. `FUN_00574330` returns
    /// immediately unless its stack argument is 3 (`0x574374` CMP/JNZ,
    /// `ev_16ed5f7f…`), so Random never rebuilds per measure.
    #[test]
    fn random_ring_shuffles_once_for_the_chart() {
        let mut random = stub_random(vec![3, 1, 4, 8, 5, 9, 6]);
        let map = SkillRing::Random.build_lane_map(FULL_WIDTH_LANES, &mut random);
        let destinations: Vec<Lane> = (0..7)
            .map(|lane| map.destination(lane).expect("covered lane"))
            .collect();
        assert_eq!(destinations, vec![3, 0, 2, 1, 5, 4, 6]);
        assert_eq!(SkillRing::Random.catalog_ring_kind(), 3);
        assert_eq!(SkillRing::Random.type2_mode(), Some(2));
        assert!(!SkillRing::Random.reshuffles_each_measure());
    }

    /// Catalog row `+10` kind 5 (hidden) reaches `FUN_0056f900` mode 1
    /// (`ev_621327cb…`); the lane builder is not called, so lanes stay
    /// identity (ev_35b5ddd9…).
    #[test]
    fn hidden_ring_leaves_lanes_straight_through() {
        let mut random = stub_random(vec![]);
        let map = SkillRing::Hidden.build_lane_map(FULL_WIDTH_LANES, &mut random);
        assert_eq!(SkillRing::Hidden.catalog_ring_kind(), 5);
        assert_eq!(SkillRing::Hidden.type3_mode(), Some(1));
        assert_eq!(map, LaneMap::identity(FULL_WIDTH_LANES));
        assert!(!SkillRing::Hidden.reshuffles_each_measure());
    }

    /// Catalog row `+10` kind 6 (sudden) reaches `FUN_0056f900` mode 2
    /// (`ev_621327cb…`); lanes stay identity (ev_35b5ddd9…).
    #[test]
    fn sudden_ring_leaves_lanes_straight_through() {
        let mut random = stub_random(vec![]);
        let map = SkillRing::Sudden.build_lane_map(FULL_WIDTH_LANES, &mut random);
        assert_eq!(SkillRing::Sudden.catalog_ring_kind(), 6);
        assert_eq!(SkillRing::Sudden.type3_mode(), Some(2));
        assert_eq!(map, LaneMap::identity(FULL_WIDTH_LANES));
        assert!(!SkillRing::Sudden.reshuffles_each_measure());
    }

    /// Catalog row `+10` kind 7 (dark) reaches `FUN_0056f900` mode 3
    /// (`ev_621327cb…`); lanes stay identity (ev_35b5ddd9…).
    #[test]
    fn dark_ring_leaves_lanes_straight_through() {
        let mut random = stub_random(vec![]);
        let map = SkillRing::Dark.build_lane_map(FULL_WIDTH_LANES, &mut random);
        assert_eq!(SkillRing::Dark.catalog_ring_kind(), 7);
        assert_eq!(SkillRing::Dark.type3_mode(), Some(3));
        assert_eq!(map, LaneMap::identity(FULL_WIDTH_LANES));
        assert!(!SkillRing::Dark.reshuffles_each_measure());
    }

    /// Catalog row `+10` kind 9 (reverse-dark) reaches `FUN_0056f900`
    /// mode 4 (`ev_621327cb…`); lanes stay identity (ev_35b5ddd9…).
    #[test]
    fn reverse_dark_ring_leaves_lanes_straight_through() {
        let mut random = stub_random(vec![]);
        let map = SkillRing::ReverseDark.build_lane_map(FULL_WIDTH_LANES, &mut random);
        assert_eq!(SkillRing::ReverseDark.catalog_ring_kind(), 9);
        assert_eq!(SkillRing::ReverseDark.type3_mode(), Some(4));
        assert_eq!(map, LaneMap::identity(FULL_WIDTH_LANES));
        assert!(!SkillRing::ReverseDark.reshuffles_each_measure());
    }

    /// Catalog row `+10` kind 4 (super-random/panic) reaches
    /// `FUN_0056ffa0` type-2 mode 3; `FUN_00571c30` mode 3 with 7KEY
    /// builds the full shuffle (`FUN_00573940`, ev_35b5ddd9…) each plain
    /// measure.
    #[test]
    fn panic_ring_rebuilds_a_fresh_shuffle_each_measure() {
        assert!(SkillRing::Panic.reshuffles_each_measure());
        let mut first = stub_random(vec![3, 1, 4, 8, 5, 9, 6]);
        let mut second = stub_random(vec![6, 6, 6, 6, 6, 6, 0]);
        let one = SkillRing::Panic.build_lane_map(FULL_WIDTH_LANES, &mut first);
        let two = SkillRing::Panic.build_lane_map(FULL_WIDTH_LANES, &mut second);
        assert_ne!(one, two);
        assert_eq!(SkillRing::Panic.catalog_ring_kind(), 4);
        assert_eq!(SkillRing::Panic.type2_mode(), Some(3));
    }

    /// `FUN_00571c30` (file `0x171c30`, ev_35b5ddd9…): modifier 2
    /// builds the full shuffle only for type-2 mode 2/3; mode 0 (and
    /// mode 4+) ignores the modifier and stays identity.
    #[test]
    fn modifier_byte_two_builds_the_full_shuffle() {
        for mode in [2_u8, 3] {
            let mut random = stub_random(vec![3, 1, 4, 8, 5, 9, 6]);
            let map = lane_map_for_setup(
                mode,
                MODIFIER_BYTE_FULL_SHUFFLE,
                FULL_WIDTH_LANES,
                &mut random,
            );
            assert_eq!(map.width(), FULL_WIDTH_LANES);
            let destinations: Vec<Lane> = (0..7)
                .map(|lane| map.destination(lane).expect("covered lane"))
                .collect();
            assert_eq!(destinations, vec![3, 0, 2, 1, 5, 4, 6]);
        }
        let mut unused = stub_random(vec![]);
        assert_eq!(
            lane_map_for_setup(0, MODIFIER_BYTE_FULL_SHUFFLE, FULL_WIDTH_LANES, &mut unused),
            LaneMap::identity(FULL_WIDTH_LANES)
        );
    }

    /// `FUN_00571c30` (ev_35b5ddd9…): modifier 0 is the narrow table
    /// for type-2 mode 2/3; mode 1 swaps slots 0 and 3; other
    /// modifiers in mode 2/3 leave the caller buffer (model identity).
    #[test]
    fn modifier_byte_zero_builds_the_narrow_table() {
        let mut random = stub_random(vec![2, 0, 1]);
        let map = lane_map_for_setup(
            2,
            MODIFIER_BYTE_NARROW_SHUFFLE,
            FULL_WIDTH_LANES,
            &mut random,
        );
        assert_eq!(map.width(), NARROW_SLOT_COUNT);
        assert_eq!(map.destination(NARROW_UNUSED_SLOT as Lane), Some(1));
        let mut unused = stub_random(vec![]);
        let swapped = lane_map_for_setup(1, 0, FULL_WIDTH_LANES, &mut unused);
        assert_eq!(swapped.destination(0), Some(3));
        assert_eq!(swapped.destination(3), Some(0));
        let mirrored = lane_map_for_setup(1, 2, FULL_WIDTH_LANES, &mut unused);
        assert_eq!(mirrored, LaneMap::mirrored(FULL_WIDTH_LANES));
    }

    /// `FUN_00571c30` (ev_35b5ddd9…): a type-2 mode outside 2/3 (here
    /// 0) plays identity for any modifier; the mode 2/3 unknown-modifier
    /// arm leaves the caller buffer untouched (OPEN: model returns identity).
    #[test]
    fn unknown_modifier_byte_plays_straight_through() {
        let mut random = stub_random(vec![]);
        let map = lane_map_for_setup(0, 9, FULL_WIDTH_LANES, &mut random);
        assert_eq!(map, LaneMap::identity(FULL_WIDTH_LANES));
    }

    /// Shipped `Itemdata_Korea.dat` consumable-ring rows in file order:
    /// 1495 mirror (kind 2), 1499 random (3), 1503 hidden (5), 1507
    /// sudden (6), 1511 dark (7), 1515 super-random/panic (4), 1519
    /// reverse-dark (9). Data-gated (skips without install-root).
    #[test]
    fn every_ring_lists_exactly_once_in_catalog_order() {
        assert_eq!(
            SkillRing::all(),
            [
                SkillRing::Mirror,
                SkillRing::Random,
                SkillRing::Hidden,
                SkillRing::Sudden,
                SkillRing::Dark,
                SkillRing::Panic,
                SkillRing::ReverseDark,
            ]
        );
        let Some(data_dir) = o2jam_file::data_root::pack_dir_for_test(
            &o2jam_file::data_root::install_root(),
            stringify!(every_ring_lists_exactly_once_in_catalog_order),
        ) else {
            return;
        };
        let archive = std::fs::read(data_dir.join("Image/avatar.opa")).expect("avatar.opa");
        let entries = o2jam_file::parse_opi(&archive).expect("opi parses");
        let entry =
            o2jam_file::find_opi_entry(&entries, "Itemdata_Korea.dat").expect("item table entry");
        let body = o2jam_file::opi_entry_body(&archive, entry).expect("item table body");
        let table = o2jam_file::parse_avatar_item_table(body).expect("item table parses");
        let matches: Vec<(u32, u8)> = table
            .rows
            .iter()
            .filter(|row| matches!(row.ring_kind(), 2 | 3 | 4 | 5 | 6 | 7 | 9))
            .map(|row| (row.item_id, row.ring_kind()))
            .collect();
        for (id, kind) in [
            (1495, 2),
            (1499, 3),
            (1503, 5),
            (1507, 6),
            (1511, 7),
            (1515, 4),
            (1519, 9),
        ] {
            assert!(
                matches.contains(&(id, kind)),
                "shipped ring row {id} carries kind {kind}: {matches:?}"
            );
        }
    }

    /// seam: 192 ticks per measure (`0xc0` in `FUN_00571d60`, file
    /// `0x171d60`, ev_d032553f…).
    #[test]
    fn measure_index_groups_ticks_by_192() {
        assert_eq!(measure_index_of_tick(0), 0);
        assert_eq!(measure_index_of_tick(191), 0);
        assert_eq!(measure_index_of_tick(192), 1);
        assert_eq!(measure_index_of_tick(385), 2);
    }

    /// `FUN_00574330` (file `0x174330`, ev_35b5ddd9…): each zero-flag
    /// measure rebuilds its map.
    #[test]
    fn reshuffle_rebuilds_every_plain_measure() {
        let mut reshuffle = MeasureReshuffle::default();
        assert!(reshuffle.should_rebuild_map(false));
        assert!(reshuffle.should_rebuild_map(false));
        assert!(reshuffle.should_rebuild_map(false));
    }

    /// `FUN_00574330` (file `0x174330`, ev_35b5ddd9… / ev_4f0fbcb0…):
    /// a run of flagged (hold-span) measures shares one table, and the
    /// flag builder extends the flagged hold run by one following
    /// measure before the grouping loop, so that measure also shares the
    /// span map; the first plain measure after the extension rebuilds.
    #[test]
    fn reshuffle_shares_one_map_across_a_hold_span() {
        let mut reshuffle = MeasureReshuffle::default();
        assert!(reshuffle.should_rebuild_map(true));
        assert!(!reshuffle.should_rebuild_map(true));
        assert!(!reshuffle.should_rebuild_map(true));
        assert!(
            !reshuffle.should_rebuild_map(false),
            "extended hold measure"
        );
        assert!(reshuffle.should_rebuild_map(false), "first plain measure");
    }
}
