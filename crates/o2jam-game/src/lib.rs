//! Core gameplay logic: chart model, song clock, judgement, score.
//!
//! Pure logic, no OS calls — the parity-test home for 7.55 behavior.
//! Timing windows VERIFIED against 7.55 (`FUN_00576540`); score bases
//! plus jam level `X` VERIFIED (`FUN_00570510` / `FUN_00570260`);
//! long-note hold machine traced in-exe (head hit arms the hold, bonus
//! ticks over the span, the tail rates on the release strike through the
//! armed per-lane cursor — [`HoldState`]). The per-lane note list pins
//! the walks' end-marker discipline: iteration ends at the
//! first-inserted note, refused before read ([`LaneNoteList`]).
//!
//! Life bar VERIFIED end to end: the difficulty switch `FUN_00570f90`
//! (files `0x170fa2`–`0x171056`, ev `feebe490…`) selects per-difficulty
//! deltas, and the scorer `FUN_00570510` applies them per judgement to
//! the u16 life word at game `+0x3970` via adder `0x540a80` — modeled as
//! [`LifeBar`]. The jam gauge (threshold table fill `FUN_00570260`,
//! scorer feeds and strict-greater grants `FUN_00570510`) is modeled
//! as [`JamGauge`] over the level/progress counters [`JamState`].
//! The 4015 peer-life/rank mirror lives in [`PeerBars`]
//! (VERIFIED handler shape, dossier `rea-4015-ghidra`). VERIFIED anchors
//! live in `docs/gameplay.md`: `Life_gauge_*_bar.ojs` art, level-up Jam
//! (4014 arg 1, scorer return 1) vs tick-driven Life (4014 arg 0),
//! `SubmitScore` (4016) field layout. The rating-event sink dispatch
//! lives in [`rating_sink`] (codes 1/9/14).

use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

pub mod chart;
pub mod chart_replay;
pub mod effect_state;
pub mod lane_effect;
pub mod peer;
pub mod rating_sink;
pub use chart::{
    build_level_chart, BackingNote, LevelChart, MeterChange, TempoChange, TempoMap, TimedHit,
};
pub use chart_replay::{ChartPress, ChartReplay};
pub use lane_effect::{measure_index_of_tick, LaneMap, MeasureReshuffle};
pub use peer::{
    PeerBars, QueueEvent, RankDelivery, LIFE_MAX, PEER_SLOT_COUNT, QUEUE_CATEGORY_PEER, STAT_JAM,
    STAT_LIFE,
};
pub use rating_sink::{
    JamLocalQueue, JamReport, RatingClass, RatingOutcome, RatingSink, RelayComboState, RelayEdge,
    SoundTrigger, HOLD_EVENT, JUDGEMENT_EVENT, RATING_BAD, RATING_COOL, RATING_GOOD, RATING_MISS,
    RATING_TAIL_KILL, RELAY_SELECTOR_BAD, RELAY_SELECTOR_COOL, RELAY_SELECTOR_GOOD,
    RELAY_SELECTOR_MISS, SOLO_PLAYER_COUNT, SOUND_EVENT,
};

/// One triggered sound: a lane hit or a backing note whose onset
/// time has been reached by the song clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strike {
    /// Lane for playable hits; `None` for backing tracks.
    pub lane: Option<Lane>,
    /// Key-sound sample id to play.
    pub sample_id: u32,
    /// Onset time in ms from song start.
    pub at_ms: u64,
}

/// Autoplay scheduler: turns a [`LevelChart`] into clock-ordered
/// sound triggers. Pure logic — the player maps `sample_id` to
/// decoded PCM and feeds its audio backend.
#[derive(Debug, Default)]
pub struct Sequencer {
    pending: std::collections::VecDeque<Strike>,
}

impl Sequencer {
    /// Load every hit and backing onset, sorted by time.
    #[must_use]
    pub fn new(chart: &LevelChart) -> Self {
        let mut pending: Vec<Strike> = chart
            .hits
            .iter()
            .map(|hit| Strike {
                lane: Some(hit.lane),
                sample_id: hit.sample_id,
                at_ms: chart.tempo.ms_at_tick(hit.tick),
            })
            .chain(chart.backing.iter().map(|note| Strike {
                lane: None,
                sample_id: note.sample_id,
                at_ms: chart.tempo.ms_at_tick(note.tick),
            }))
            .collect();
        pending.sort_by_key(|strike| strike.at_ms);
        Self {
            pending: pending.into(),
        }
    }

    /// Remaining scheduled triggers.
    #[must_use]
    pub fn len(&self) -> usize {
        self.pending.len()
    }

    /// Whether every trigger has fired.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    /// Drain every trigger with `at_ms <= now_ms`, in time order.
    pub fn pop_due(&mut self, now_ms: u64) -> Vec<Strike> {
        let mut due = Vec::new();
        while self
            .pending
            .front()
            .is_some_and(|next| next.at_ms <= now_ms)
        {
            if let Some(strike) = self.pending.pop_front() {
                due.push(strike);
            }
        }
        due
    }
}

/// A lane index for 7-key play (0..7).
pub type Lane = u8;

/// One hittable note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    /// Lane 0..7.
    pub lane: Lane,
    /// Time from song start.
    pub time_ms: u64,
    /// Long-note tail length; 0 = tap.
    pub duration_ms: u64,
}

/// A single difficulty chart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chart {
    /// Notes sorted by time.
    pub notes: Vec<Note>,
}

impl Chart {
    /// Create a chart, sorting notes by time.
    #[must_use]
    pub fn new(mut notes: Vec<Note>) -> Self {
        notes.sort_by_key(|n| n.time_ms);
        Self { notes }
    }

    /// Note count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.notes.len()
    }

    /// Whether the chart is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.notes.is_empty()
    }
}

/// Judgement tiers. Windows VERIFIED against 7.55 (see `TimingWindows`);
/// point values VERIFIED against 7.55 (`FUN_00570510`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Judgement {
    /// Best window.
    Cool,
    /// Good window.
    Good,
    /// Bad breaks combo, like Miss (VERIFIED: `FUN_00576540` only continues
    /// combo on tiers `0x10`/`0x20`; user-confirmed).
    Bad,
    /// Missed entirely.
    Miss,
}

/// Jam threshold table: `FUN_00570260` (file `0x170260`) fills
/// `+0xb66[i] = (i + 1) * 50` for `i = 0..400` at game init — first
/// jam level needs 50 progress, then 100, 150, … cumulative with no
/// reset on level-up. Identical for every difficulty.
pub const JAM_LEVEL_COUNT: usize = 400;
/// Progress one Cool feeds (`push $0x2`, file `0x1705b0`).
pub const JAM_PROGRESS_PER_COOL: u64 = 2;
/// Progress one Good feeds (`push $0x1`, file `0x170628`).
pub const JAM_PROGRESS_PER_GOOD: u64 = 1;
/// Progress one jam level spans: successive thresholds differ by 50
/// (`(i + 1) * 50`, `FUN_00570260`), so each level needs 50 more
/// cumulative progress.
pub const JAM_PROGRESS_PER_LEVEL: u64 = 50;
/// Note-scan arming constants, VERIFIED 7.55 (`FUN_00575fa0`, file
/// `0x175fa0`, REA `ev_2eeb8afc…` / `ev_45b72a30…`): a note arms when
/// its time has come and `(flags & NOTE_ARMING_MASK) == 0`, then sets
/// `flags |= NOTE_ARMING_TIER` and emits rating event code 1 with tier
/// `NOTE_ARMING_TIER` through the sink at game `+0xa14`.
pub const NOTE_ARMING_MASK: u16 = 0x00f0;
/// Arming tier word (Cool, `0x10`).
pub const NOTE_ARMING_TIER: u16 = 0x0010;
/// Lane-record stride in the note scan (8 bytes per lane).
pub const LANE_RECORD_STRIDE: usize = 8;
/// Note-record field offset of the note time word (`+8`).
pub const NOTE_RECORD_TIME_OFFSET: usize = 8;
/// Note-record field offset of the flags word (`+0xe`).
pub const NOTE_RECORD_FLAGS_OFFSET: usize = 0x0e;

/// Cumulative progress needed to reach `level` (threshold table entry).
///
/// VERIFIED (`FUN_00570260`): threshold is `(level + 1) * 50`.
#[must_use]
pub fn jam_threshold_for(level: u32) -> u64 {
    (u64::from(level) + 1) * 50
}

/// Jam level `X` (word at game object `+0x396e`, sub `+0x214e`) plus its
/// `PROGRESS` counter (`+0x396c`, sub `+0x214c`) — VERIFIED 7.55:
/// Cool feeds +2, Good feeds +1 (both via adder `0x5409f0`);
/// Bad/Miss reset progress to `0` (setter `0x540770` on the shared
/// low-branch tail, file `0x1708dd`) and level to `0` (setter
/// `0x540790`, file `0x170936`, after a maxJam snapshot to
/// `+0x397e` via setter `0x5407f0`); crossing the threshold grants
/// `X += 1` (adder `0x140a20`, no progress reset — cumulative) only
/// when progress *strictly exceeds* the level's table entry
/// (`threshold < progress` compare, files `0x1706f9`–`0x170727`): a
/// bar sitting exactly on its threshold is full but ungranted until
/// the next feed. The grant check runs once per Cool/Good;
/// one level per feed is the most it can grant because a feed adds
/// at most 2 against 50-step thresholds. A pill-saved Bad takes the
/// Cool path verbatim, so it feeds like a Cool.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JamState {
    level: u32,
    progress: u64,
    max_level: u32,
}

impl JamState {
    /// Empty jam: level 0, no progress.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Current jam level `X` (score multiplier input).
    #[must_use]
    pub fn level(&self) -> u32 {
        self.level
    }

    /// Cumulative progress toward the next level (never reset on grant).
    #[must_use]
    pub fn progress(&self) -> u64 {
        self.progress
    }

    /// Highest level reached (snapshot kept across Bad/Miss resets).
    #[must_use]
    pub fn max_level(&self) -> u32 {
        self.max_level
    }

    /// Progress needed to leave the current level.
    #[must_use]
    pub fn threshold(&self) -> u64 {
        jam_threshold_for(self.level)
    }

    /// Fill of the current level in permille (progress within the
    /// level over the level's span; 0 at an empty gauge — the exe's
    /// all-miss state).
    #[must_use]
    pub fn progress_permille(&self) -> u16 {
        let span = self
            .threshold()
            .saturating_sub(jam_threshold_for(self.level.saturating_sub(1)));
        if span == 0 {
            return 0;
        }
        let within = self
            .progress
            .saturating_sub(jam_threshold_for(self.level.saturating_sub(1)));
        u16::try_from(within.saturating_mul(1_000) / span).unwrap_or(0)
    }

    /// Progress inside the current level (`0..50`): cumulative progress
    /// minus the base the level started from (level * 50, since every
    /// threshold step spans [`JAM_PROGRESS_PER_LEVEL`]).
    #[must_use]
    pub fn level_progress(&self) -> u64 {
        self.progress
            .saturating_sub(u64::from(self.level) * JAM_PROGRESS_PER_LEVEL)
    }

    /// Feed one judgement into progress, granting levels while covered.
    pub fn note(&mut self, judgement: Judgement) {
        match judgement {
            Judgement::Cool => self.feed(JAM_PROGRESS_PER_COOL),
            Judgement::Good => self.feed(JAM_PROGRESS_PER_GOOD),
            Judgement::Bad | Judgement::Miss => self.reset(),
        }
    }

    /// A pill-saved Bad runs the Cool branch, so it feeds like a Cool.
    pub fn note_pill_saved(&mut self) {
        self.feed(JAM_PROGRESS_PER_COOL);
    }

    fn feed(&mut self, amount: u64) {
        self.progress = self.progress.saturating_add(amount);
        self.grant_while_covered();
    }

    fn grant_while_covered(&mut self) {
        // The scorer grants only past the entry (strict greater);
        // progress exactly on the threshold does not grant.
        while usize::try_from(self.level).unwrap_or(usize::MAX) < JAM_LEVEL_COUNT
            && self.progress > self.threshold()
        {
            self.level += 1;
            self.max_level = self.max_level.max(self.level);
        }
    }

    fn reset(&mut self) {
        self.max_level = self.max_level.max(self.level);
        self.level = 0;
        self.progress = 0;
    }
}

/// Local jam gauge, VERIFIED 7.55 end to end.
///
/// Counters: the level word `X` at game `+0x396e` (sub `+0x214e`) and
/// the cumulative progress word at game `+0x396c` (sub `+0x214c`)
/// of [`JamState`]. Fill: the position of progress inside the current
/// level's 50-wide step — the threshold table the gauge fills toward
/// is computed at game init by `FUN_00570260` (file `0x170260`,
/// VA `0x570260`), which writes `(i + 1) * 50` into the 400 entries
/// at `+0xb66` — identical for every difficulty. The scorer
/// `FUN_00570510` (file `0x170510`) feeds progress per judgement
/// (Cool +2 at file `0x1705b0`, Good +1 at file `0x170628`, both via
/// adder `0x5409f0`) and grants one level per feed once progress
/// strictly exceeds the current entry (files `0x1706f9`–`0x170727`,
/// via adder `0x540a20`), never resetting progress on grant —
/// crossing a threshold only advances the level while the remainder
/// beyond the level base stays earned. Bad/Miss clear both counters
/// (snapshot to maxJam, then level 0 and progress 0). A pill-saved
/// Bad feeds like a Cool through the same path.
///
/// REA verification, 7.55 `AngelO2Jam.exe` (sha256
/// `83a04541…72c823b`): threshold-fill dossier `ev_d54aa443…`
/// (parent `ev_93dc76a2…`); scorer dossier `ev_f86dc2e2…`; progress
/// adder `ev_4b5fd9d1…`; level adder `ev_730ad5ee…`; progress setter
/// `ev_da5f9848…`; level setter `ev_e3a7464a…`; maxJam setter
/// `ev_f020b3d8…`. The prior "30 per jam" report is refuted: no 30
/// compare exists in the judgement range, and the fill step is 50.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JamGauge {
    state: JamState,
}

impl JamGauge {
    /// An empty gauge: level 0, no progress — the exe's init state
    /// (threshold table filled, counters zeroed).
    #[must_use]
    pub fn starting() -> Self {
        Self::default()
    }

    /// Current jam level `X` (the level the score multiplier reads).
    #[must_use]
    pub fn level(&self) -> u32 {
        self.state.level()
    }

    /// Cumulative progress toward the next level (never reset on
    /// grant, cleared on Bad/Miss).
    #[must_use]
    pub fn progress(&self) -> u64 {
        self.state.progress()
    }

    /// Highest level reached (snapshot kept across Bad/Miss resets).
    #[must_use]
    pub fn max_level(&self) -> u32 {
        self.state.max_level()
    }

    /// Cumulative progress the next level requires
    /// (`(level + 1) * 50` from the threshold table).
    #[must_use]
    pub fn threshold(&self) -> u64 {
        self.state.threshold()
    }

    /// Progress inside the current level (`0..=50`) — the bar fill.
    #[must_use]
    pub fn level_progress(&self) -> u64 {
        self.state.level_progress()
    }

    /// Whether the bar sits exactly on its threshold: full, but the
    /// strict-greater grant has not fired until the next feed.
    #[must_use]
    pub fn is_at_threshold(&self) -> bool {
        self.progress() == self.threshold()
    }

    /// Bar fill in permille (`0..=1000`): in-level progress over the
    /// verified [`JAM_PROGRESS_PER_LEVEL`] step.
    #[must_use]
    pub fn fill_milli(&self) -> u32 {
        let scaled = self.level_progress() * 1000;
        let millis = scaled / JAM_PROGRESS_PER_LEVEL;
        u32::try_from(millis).unwrap_or(1000).min(1000)
    }

    /// Apply one judgement: feed on Cool/Good, clear on Bad/Miss.
    /// A pill-saved Bad feeds like a Cool via
    /// [`JamGauge::apply_pill_saved`].
    pub fn apply(&mut self, judgement: Judgement) {
        self.state.note(judgement);
    }

    /// A pill-saved Bad runs the Cool branch, so it feeds like a Cool.
    pub fn apply_pill_saved(&mut self) {
        self.state.note_pill_saved();
    }
}

/// Chart-data span of one long note, VERIFIED 7.55 (payload-bit rules,
/// claim B14): a same-lane record pair whose head payload tests
/// [`HoldSpan::marks_hold_head`] (bit 25 set, bit 24 clear) and whose
/// paired tail payload tests [`HoldSpan::marks_hold_tail`] (bit 24).
/// The pairing is positional — the span latch advances the lane list
/// once from the head to the next record (advance call at file
/// `0x17612c`, latch stores `0x176197`/`0x1761af`) — and the load-end
/// pairing sweep re-derives it from the same bits (bit-25 tests at
/// files `0x173c7f`/`0x173e23`, bit-24 test at file `0x173fd5`,
/// dossier `ev_edc4cc84…`). Bit 26 (`0x4000000`) never reaches any
/// judge or scan: its only payload consumers are parser-side (survey
/// `0x172a4f`, fix-up `0x173061`) plus the sample-slot bank `+0x3E8`
/// (files `0x170427`/`0x170431`, claim B17), so claim B14's "bit
/// 25/26" resolves to bit 25 = head / bit 24 = tail / bit 26 = parser
/// span marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldSpan {
    /// Head onset in ms.
    pub head_ms: u64,
    /// Tail record time in ms (span end for the bonus ticker).
    pub tail_ms: u64,
}

impl HoldSpan {
    /// Hold from head to tail; `None` when the span is empty (a tap).
    #[must_use]
    pub fn new(head_ms: u64, tail_ms: u64) -> Option<Self> {
        (tail_ms > head_ms).then_some(Self { head_ms, tail_ms })
    }

    /// Head arming test, VERIFIED 7.55: bit 25 (`0x2000000`) set with
    /// bit 24 (`0x1000000`) clear. The equality form runs in the second
    /// judge (files `0x1760ff`/`0x176105`, dossier `ev_3d707204…`), the
    /// keyup branch (files `0x176c3b`/`0x176c41`), the auto judge
    /// (files `0x1771ef`/`0x1771f5`), the expiry-scan head test
    /// (`0x17746d`) and the dead lane planner (`0x1748ce`); the mode-0
    /// keydown judge tests bit 25 alone (`and ecx, 0x2000000`, file
    /// `0x1766cb`) — that divergence cannot fire, because the candidate
    /// walk excludes bit-24 records first (files
    /// `0x176837`/`0x176906`/`0x176994`).
    pub const HOLD_HEAD_TEST_MASK: u32 = 0x0300_0000;
    /// The masked payload must equal this to mark a head (see
    /// [`Self::HOLD_HEAD_TEST_MASK`]).
    pub const HOLD_HEAD_TEST_BITS: u32 = 0x0200_0000;
    /// Tail marker test, VERIFIED 7.55: bit 24 set. The expiry pairing
    /// scan marks the first bit-24 record after an unjudged head
    /// `0x180` (test file `0x1774b4`, store `0x1774e2`, dossier
    /// `ev_0ece39cb…`), a Bad keyup head hit kills it (file
    /// `0x176dab`), the strike-slot computer forks the tail spawn call
    /// on it (files `0x17043d`/`0x170487`), and the pass-event scan
    /// re-tests the same bits (files `0x177bc0`–`0x177f5b`). Shipped
    /// tails keep bit 25 set too (flag word `0x300`, B16 data walk);
    /// no exe site requires bit 25 on a tail.
    pub const HOLD_TAIL_TEST_MASK: u32 = 0x0100_0000;

    /// Whether a chart payload word marks a hold head: bit 25 set with
    /// bit 24 clear (see [`Self::HOLD_HEAD_TEST_MASK`]).
    #[must_use]
    pub fn marks_hold_head(payload: u32) -> bool {
        payload & Self::HOLD_HEAD_TEST_MASK == Self::HOLD_HEAD_TEST_BITS
    }

    /// Whether a chart payload word marks the paired hold tail: bit 24
    /// set (see [`Self::HOLD_TAIL_TEST_MASK`]).
    #[must_use]
    pub fn marks_hold_tail(payload: u32) -> bool {
        payload & Self::HOLD_TAIL_TEST_MASK != 0
    }

    /// Judge a head strike with the shared strike windows: the key-down
    /// walk branch tiers |hit − record time| against the same 6/18/25
    /// bounds as taps (compare chain at files `0x176b7f`–`0x176ba7`).
    /// The strike rides the key-down: the input forward inversion
    /// (dossier `ev_cea19f7d…`) plus the pressed-flag init to 1 at file
    /// `0x179b61` put the byte-0 walk edge on the press (see
    /// [`HoldState`] item 5 and `docs/gameplay.md`).
    #[must_use]
    pub fn judge_head(&self, hit_ms: u64, windows: &TimingWindows) -> Judgement {
        windows.judge(saturating_offset_ms(hit_ms, self.head_ms))
    }

    /// Record-expiry rule of the scan `FUN_005772f0`: an unjudged record
    /// becomes a Miss once `now > record_ms + windows.bad` (grace add
    /// at file `0x1773bf`, Miss store at file `0x17740f`). The scan
    /// applies it to the head and — while the head is still unjudged —
    /// also marks the paired tail Miss (file `0x1774e2`). Its reach is
    /// bounded by the per-lane cursor pair `+0x480[lane]`/`+0x484[lane]`,
    /// loaded once as `{list head, list head}` at chart load (files
    /// `0x172d32`/`0x172d39`) and never advanced by any site — every
    /// in-exe walk advances stack copies only. The walk therefore always
    /// grace-breaks on the list-head node itself (its payload+8 field is
    /// a link pointer, far above any song time, files `0x1773bf`–
    /// `0x1773c5`), so this Miss store is unreachable on shipped cursors
    /// and a held tail can never be expired. The walk's own stop-marker
    /// `*(header+4)` is the lane's earliest real note — insert-before-
    /// tail pins it there and no terminator record exists (fourth
    /// trace, `docs/gameplay.md`) — and every walk breaks on the bound
    /// before reading that node; see `docs/gameplay.md`.
    #[must_use]
    pub fn is_expired(record_ms: u64, now_ms: u64, windows: &TimingWindows) -> bool {
        record_ms.saturating_add(windows.bad) < now_ms
    }
}

/// Per-lane long-note hold state, VERIFIED 7.55 (`FUN_00576540` /
/// `FUN_00575fa0` / `FUN_00578110`, dossier `ev_1baf7ef1…` for the
/// scan; binary md5 `34b789ff…`; second trace evidence `ev_9a80eb3b…`
/// decompile, `ev_9faabadd…` raw instructions).
///
/// The in-exe machine has no release gate on the hold flag — releasing
/// early stops nothing — but the tail itself is player-rated:
///
/// 1. A judged head raises the per-lane hold-active flag `+0x9f8` —
///    walk-branch write at file `0x176d78` gated to the Cool/Good tiers
///    (files `0x176c86`–`0x176c90`, `FUN_00576540`), second-judge
///    write at file `0x17617b` (hold-bit test `0x176105`,
///    `FUN_00575fa0`), auto-play write at file `0x17726b`. It also
///    latches the hold span `+0x9c0`/`+0x9dc` from the paired records
///    (files `0x176197`/`0x1761af`).
/// 2. The flag never clears mid-song: its only clear sites are the
///    start/restart loops (files `0x18ec0b`/`0x18ed25`/`0x18ee3b`), and
///    its only read is the bonus scan (file `0x178194`). Early releases
///    are not detected — the bonus keeps ticking to the span end.
/// 3. The per-frame scan `FUN_00578110` ticks the +10 bonus only while
///    the flag is set and `span_start < now < span_end` (both strict:
///    files `0x1781c1`/`0x1781d7`); it issues no judgement.
/// 4. The strike walk judges the nearest unjudged non-tail record with
///    the strike windows (candidate walk files `0x1767c9`–`0x176b00`,
///    bit-24 exclusions at files `0x176837`/`0x176994`). A Cool/Good
///    hit on a hold head arms the per-lane tail cursor `+0x864[lane]`
///    at the paired tail (file `0x176e60`); a Bad hit instead kills the
///    tail `0x180` (files `0x176dab`–`0x176df6`).
/// 5. The tail rates on the release strike: the other input branch
///    judges the record at `+0x864[lane]` against the tail time with
///    the shared windows (files `0x176646`–`0x176687`) and clears the
///    cursor (file `0x176709`) — modeled by [`HoldState::judge_tail`].
///    The press/release polarity is settled statically: the drained
///    queue's kind 1 (press, pushed at files `0xe17ae`/`0xe185f`, kept
///    to the in-play states) arrives as pressed argument 1 and kind 2
///    (release, file `0xe1afa`, ungated) as argument 0 (dossier
///    `ev_c01db4a8…`); the forward `FUN_005714b0` inverts it (pressed
///    ≠ 0 forwards 0, == 0 forwards 1, dossier `ev_cea19f7d…`); the
///    edge detector copies that value into the event byte (dossier
///    `ev_248c9713…`) with pressed flags `+0x408[lane]` initialized
///    to 1 (file `0x179b61`) — 'start released' under the inversion —
///    so byte 0 rides the key-down and byte 1 the key-up. Without the
///    inversion the flag-1 init would swallow every key-down edge.
///    The raw DirectInput pressed bit reaches the drain uninverted
///    (scancode→lane poster `FUN_00544b50` → `FUN_005429b0`, keyboard
///    device dossier `ev_eb523feb…`), so the single forward inversion
///    is the polarity point.
/// 6. The expiry scan cannot Miss a held tail: its walk runs on the
///    per-lane cursor pair `+0x480[lane]`/`+0x484[lane]`, loaded once
///    as `{list head, list head}` at chart load (files `0x172d32`/
///    `0x172d39`) and never advanced by any site (the judges and the
///    scan advance stack copies only). Its first record access lands on
///    the list-head node itself, whose payload+8 field holds a link
///    pointer far above any song time, so the grace test breaks the
///    walk at once (files `0x1773bf`–`0x1773c5`); the Miss store (file
///    `0x17740f`) and the paired-tail marking (files `0x177478`–
///    `0x1774e2`) are unreachable on shipped cursors. The scan's walk
///    bound `current == *(header+4)` targets the lane's earliest real
///    note — insert-before-tail (`FUN_00578990`, file `0x178990`)
///    pins the first-inserted note in that slot and no terminator
///    record exists (fourth trace, `docs/gameplay.md`) — and the walk
///    breaks on the bound before dereferencing it (bound file
///    `0x177393`, deref file `0x1773b1`). In assist modes
///    the auto judges instead rate every due record — tails included,
///    no bit-24 exclusion — Cool `0x10` (`FUN_00577090`/`FUN_00575fa0`,
///    evidence `ev_d6802fde…`/`ev_b83c2c24…`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldState {
    span: HoldSpan,
    /// Hold-active flag, VERIFIED: game `+0x9f8[lane]` — raised by a
    /// Cool/Good head, never cleared mid-song (see item 2 above).
    armed: bool,
    /// Tail-strike cursor armed, VERIFIED: game `+0x864[lane]` — armed
    /// at the paired tail by a Cool/Good head (file `0x176e60`),
    /// consumed by the next release strike (file `0x176709`).
    tail_armed: bool,
    /// Long-note bonus tick cursor, VERIFIED: game `+0x988[lane]` —
    /// seeded at the Cool/Good head (see [`ln_tick_cursor_start`])
    /// and advanced by [`LN_TICK_STEP_TICKS`] on each fired tick.
    tick_cursor: Option<u64>,
}

impl HoldState {
    /// Idle hold for one chart span: not armed, nothing judged.
    #[must_use]
    pub fn new(span: HoldSpan) -> Self {
        Self {
            span,
            armed: false,
            tail_armed: false,
            tick_cursor: None,
        }
    }

    /// Whether the per-lane hold-active flag `+0x9f8` is raised.
    #[must_use]
    pub fn is_armed(&self) -> bool {
        self.armed
    }

    /// Clear the armed flag after a missed head (scan kill).
    pub fn disarm(&mut self) {
        self.armed = false;
        self.tail_armed = false;
        self.tick_cursor = None;
    }

    /// Seed the bonus tick cursor at an armed head strike (game
    /// `+0x988[lane]`, stamped by the judge; see
    /// [`ln_tick_cursor_start`]).
    pub fn arm_tick_cursor(&mut self, cursor_tick: u64) {
        self.tick_cursor = Some(cursor_tick);
    }

    /// The bonus tick cursor, when seeded.
    #[must_use]
    pub fn tick_cursor(&self) -> Option<u64> {
        self.tick_cursor
    }

    /// Fire one bonus tick under the verified scan gate
    /// (`FUN_00578110`, file `0x178110`,
    /// ev_e5cc741ba21137b12191f1e201f1d64f069113b87dd14374f85c79468b5c588c):
    /// armed, cursor at or behind the now tick, and the song-ms
    /// instant strictly inside the span window. A fired tick
    /// advances the cursor by [`LN_TICK_STEP_TICKS`]; at most one
    /// tick fires per call, matching the exe's per-frame stepper.
    /// Returns whether a tick fired.
    pub fn advance_tick(&mut self, now_tick: u64, now_ms: u64) -> bool {
        let Some(cursor) = self.tick_cursor else {
            return false;
        };
        if !(self.armed && cursor <= now_tick && self.hold_tick_due(now_ms)) {
            return false;
        }
        self.tick_cursor = Some(ln_tick_cursor_advance(cursor));
        true
    }
    /// The chart span this state tracks.
    #[must_use]
    pub fn span(&self) -> HoldSpan {
        self.span
    }

    /// Apply a judged head strike. Cool/Good arm the hold (both tiers
    /// pass the verified gate) and arm the tail strike cursor at the
    /// paired tail (file `0x176e60`). Bad leaves both unarmed and — per
    /// the verified tail kill — the paired tail is rated `0x180` Miss
    /// by the caller.
    pub fn apply_head(&mut self, judgement: Judgement) {
        if matches!(judgement, Judgement::Cool | Judgement::Good) {
            self.armed = true;
            self.tail_armed = true;
        }
    }

    /// Judge the release strike on the tail, VERIFIED 7.55 (files
    /// `0x176646`–`0x176687`): while the tail cursor is armed, the next
    /// release event rates the tail record against the tail time with
    /// the shared strike windows — `Miss` once the release sits outside
    /// the Bad bound on either side — and consumes the cursor (file
    /// `0x176709`). Returns `None` when no strike is due: the head was
    /// never struck, hit Bad (tail killed `0x180`), or the strike was
    /// already consumed.
    pub fn judge_tail(&mut self, release_ms: u64, windows: &TimingWindows) -> Option<Judgement> {
        if !self.tail_armed {
            return None;
        }
        self.tail_armed = false;
        Some(windows.judge(saturating_offset_ms(release_ms, self.span.tail_ms)))
    }

    /// Whether this hold feeds one [`LongNoteBonus::hold_tick`] now:
    /// the verified scan gate — armed, and the span window open
    /// (`span_start < now < span_end`, strict on both ends).
    #[must_use]
    pub fn hold_tick_due(&self, now_ms: u64) -> bool {
        self.armed
            && now_ms.saturating_sub(self.span.head_ms) > 0
            && self.span.tail_ms.saturating_sub(now_ms) > 0
    }
}

/// Per-lane note list with the exe's end-marker discipline, VERIFIED 7.55
/// (fourth trace, `docs/gameplay.md` item 6(a); binary md5 `34b789ff…`).
///
/// The lane list is one circular doubly-linked list over an embedded
/// sentinel `{first=+0, last=+4, size=+8}`, and its only writer is the
/// loader's note loop: insert `FUN_00578990` (file `0x178990`, dossier
/// `ev_40f34b57…`) links each record immediately before its position
/// argument, and every lane-list caller passes the current `*(header+4)`
/// — the loader reads it at file `0x172866` for callsite `0x1728c3`
/// (dossier `ev_4b4ccad8…`, insert xrefs `ev_44c16d41…`). The loader
/// walks the OJN event stream in ascending measure order, so the first
/// insert — the lane's earliest note — takes the `*(header+4)` slot and
/// stays pinned forever: no terminator record exists, and that real
/// note IS the walks' end marker. Later inserts stack in front of it in
/// chart order, so iteration from the header runs ascending in time and
/// ends at the pinned note.
///
/// Every walk consumer honors the marker: the judge candidate walk and
/// the expiry scan test `cursor == *(header+4)` ahead of their first
/// dereference (judge seed files `0x17674e`–`0x176762`, bound
/// `0x1767e5` before deref `0x176805`, dossier `ev_14992eb2…`; scan
/// cursors `0x17732f`/`0x177336`, bound `0x177393` before deref
/// `0x1773b1`, dossier `ev_0ece39cb…`), and the iterator primitives
/// refuse the end node outright — `FUN_00578db0`/`FUN_00579590` fail
/// their `current == *(container+4)` check at files
/// `0x178dd6`–`0x178de6` and `0x1795b8`–`0x1795c8` (dossiers
/// `ev_87bd7178…`/`ev_7c82f55b…`). The model pins both halves:
/// [`LaneNoteList::insert_before_end_marker`] is the only write and
/// always keeps the first-inserted record in the end slot, and
/// [`LaneNoteList::walk`] yields the remaining records in insertion
/// (ascending) order without ever reading the end marker.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaneNoteList {
    /// Records in walk order from the header; the final slot mirrors
    /// `*(header+4)` — the first-inserted note, the walks' end marker.
    walk_order: Vec<u64>,
}

impl LaneNoteList {
    /// Empty lane list: the sentinel loops to itself, so a seed cursor
    /// already sits on the end marker and a walk reads nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The exe's only lane-list write (`FUN_00578990`): link one record
    /// immediately before the end-marker slot. The first insert into an
    /// empty list takes that slot itself and is pinned there forever;
    /// every later insert lands in front of it, after all earlier
    /// records.
    pub fn insert_before_end_marker(&mut self, record_ms: u64) {
        let end_marker_slot = self.walk_order.len().saturating_sub(1);
        self.walk_order.insert(end_marker_slot, record_ms);
    }

    /// The end-marker record `*(header+4)` — the lane's first-inserted
    /// (earliest) note, the bound every walk stops at; `None` while the
    /// list is empty and the slot is the sentinel itself.
    #[must_use]
    pub fn end_marker_record(&self) -> Option<u64> {
        self.walk_order.last().copied()
    }

    /// A candidate walk from the header (the `FUN_00576540` judge walk,
    /// the expiry scan), honoring the end-marker refusal.
    #[must_use]
    pub fn walk(&self) -> LaneWalk<'_> {
        LaneWalk {
            list: self,
            next_slot: 0,
        }
    }
}

/// Walking cursor over one [`LaneNoteList`], mirroring the exe's walk
/// primitives (`FUN_00578db0`/`FUN_00579590`).
///
/// [`LaneWalk::next`] refuses before it reads: once the cursor sits on
/// the end-marker slot (`current == *(container+4)`, the check at files
/// `0x178dd6`–`0x178de6`), it returns `None` without touching that
/// record, so the lane's first-inserted note is excluded structurally.
/// An empty list refuses at the seed — there `*(header+4)` is the
/// sentinel itself, exactly the exe's empty-list self-loop.
#[derive(Debug, Clone)]
pub struct LaneWalk<'a> {
    list: &'a LaneNoteList,
    /// Slot the cursor stands on: a walkable record, or the end-marker
    /// slot once every record in front of it was visited.
    next_slot: usize,
}

impl Iterator for LaneWalk<'_> {
    type Item = u64;

    /// Next record the walk may judge, in ascending time order; `None`
    /// once the cursor reaches the end marker — the first-inserted note
    /// — which is checked (and refused) before any record read.
    fn next(&mut self) -> Option<u64> {
        let end_marker_slot = self.list.walk_order.len().saturating_sub(1);
        if self.next_slot == end_marker_slot {
            return None;
        }
        let record_ms = self.list.walk_order[self.next_slot];
        self.next_slot += 1;
        Some(record_ms)
    }
}

/// Signed ms offset `later − earlier`, saturating at `i64` bounds so a
/// strike time can never wrap when fed to [`TimingWindows::judge`].
#[must_use]
fn saturating_offset_ms(later_ms: u64, earlier_ms: u64) -> i64 {
    let later = i64::try_from(later_ms).unwrap_or(i64::MAX);
    let earlier = i64::try_from(earlier_ms).unwrap_or(i64::MAX);
    later.saturating_sub(earlier)
}

/// Deprecated pre-trace long-note model, kept only until
/// `o2jam-shell`'s release path migrates to [`HoldState`].
///
/// `is_expired` matches the verified record-expiry rule
/// ([`HoldSpan::is_expired`]). `judge_release` matches the VERIFIED
/// release-strike arithmetic — the in-exe `+0x864` branch rates the
/// armed tail with the shared windows against the tail time (files
/// `0x176646`–`0x176687`) — but lacks its verified arming gate and
/// one-shot cursor semantics; [`HoldState::judge_tail`] models both.
/// `is_early` has no in-exe counterpart: the strike Misses on |offset|
/// alone, not on release-before-tail.
#[deprecated(
    since = "0.1.0",
    note = "superseded by `HoldState`; it lacks the verified +0x864 arming gate"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LongTail {
    /// Head onset in ms.
    pub head_ms: u64,
    /// Tail (release point) in ms.
    pub tail_ms: u64,
}

#[allow(deprecated)]
impl LongTail {
    /// Hold from head to tail; `None` when the span is empty (a tap).
    #[must_use]
    pub fn new(head_ms: u64, tail_ms: u64) -> Option<Self> {
        (tail_ms > head_ms).then_some(Self { head_ms, tail_ms })
    }

    /// A release before the window is mid-hold: Miss.
    /// REFUTED for 7.55 — kept for `o2jam-shell` compatibility only.
    #[must_use]
    pub fn is_early(&self, release_ms: u64, windows: &TimingWindows) -> bool {
        release_ms.saturating_add(windows.bad) < self.tail_ms
    }

    /// No release by the window end: Miss (caller rates it on advance).
    #[must_use]
    pub fn is_expired(&self, now_ms: u64, windows: &TimingWindows) -> bool {
        HoldSpan::is_expired(self.tail_ms, now_ms, windows)
    }

    /// Judge a release inside the window with the strike tiers.
    /// REFUTED for 7.55 — kept for `o2jam-shell` compatibility only.
    #[must_use]
    pub fn judge_release(&self, release_ms: u64, windows: &TimingWindows) -> Judgement {
        windows.judge(saturating_offset_ms(release_ms, self.tail_ms))
    }
}

/// Bonus one held long-note tick feeds (VERIFIED 7.55: `+10` to the hold
/// accumulator at game `+0x3978` on every tick while held — write at file
/// `0x14163c` via the combo helper, called at file `0x178200`).
pub const HOLD_TICK_BONUS_POINTS: u64 = 10;

/// Song-tick step of the long-note bonus cursor (VERIFIED 7.55:
/// the scan adds 6 at file `0x1781ed` to the per-lane cursor at
/// game `+0x988 + lane*4` on every frame the gate passes, in
/// `FUN_00578110` file `0x178110`,
/// ev_2fbdc90a02ab604ec2c2770fbcd2c2a24a5a38c5c47a5b2c746fbaba503094be).
/// The cursor is a tick, not a millisecond: the gate compares
/// it against the tempo-interpolated tick
/// (`FUN_0057a240`) while the span window compares song ms.
pub const LN_TICK_STEP_TICKS: u64 = 6;

/// First bonus-cursor value for an armed hold (VERIFIED 7.55:
/// the judge `FUN_00576540`, file `0x176540`,
/// ev_2fbdc90a02ab604ec2c2770fbcd2c2a24a5a38c5c47a5b2c746fbaba503094be,
/// stamps `+0x988[lane]` with the head record's tick, except a
/// late Good — tier `0x20` struck after the head tick — which
/// stamps the strike tick instead; the pass-scan arm
/// `FUN_00575fa0` (file `0x1760dc`, same evidence) always stamps
/// the head tick). Wiring OPEN: the shell's bonus tick still
/// fires once per paint advance while the span is open (ms
/// clock, no tempo cursor in `LivePlay`), so this pins the
/// cursor-start arithmetic only — next step is carrying a
/// per-hold tick cursor through the advance seam.
#[must_use]
pub const fn ln_tick_cursor_start(head_tick: u64, strike_tick: u64, late_good: bool) -> u64 {
    if late_good {
        strike_tick
    } else {
        head_tick
    }
}

/// Next bonus-cursor value after one fired tick: the stepper
/// adds [`LN_TICK_STEP_TICKS`] to the cursor at file `0x1781ed`
/// (`FUN_00578110`, ev_2fbdc90a02ab604ec2c2770fbcd2c2a24a5a38c5c47a5b2c746fbaba503094be).
#[must_use]
pub const fn ln_tick_cursor_advance(cursor_tick: u64) -> u64 {
    cursor_tick + LN_TICK_STEP_TICKS
}

/// Accumulated bonus for held long notes — VERIFIED 7.55.
///
/// While a hold stays active (per-lane flag at game `+0x9f8`, raised at
/// the Cool/Good hold head), the per-frame hold scan `FUN_00578110`
/// (file `0x178110`, dossier `ev_737dfe7b…`) advances each held lane
/// cursor by `+6` (file `0x1781f6`) and runs the combo helper
/// `FUN_00541620` (call at file `0x178200`), which adds
/// [`HOLD_TICK_BONUS_POINTS`] to the hold accumulator (game `+0x3978`,
/// sub-object `+0x2158`, write at file `0x14163c`) plus `+1` combo
/// (write at file `0x141652`; mode byte `6` exempts only the `+10`,
/// mode TBD so the exemption is not modeled — same as pills).
/// The accumulator is the lead candidate for the dedicated
/// `longNoteScore` slot in `SubmitScore` (4016) / `UpdateGameStats`
/// (4014) — layout in `net-protocol.md`; the submit-side read runs
/// through a vtable path, so that link is corroborated, not proven.
///
/// Gate [`LongNoteBonus::hold_tick`] with [`HoldState::hold_tick_due`],
/// mirroring the verified scan gate (flag check at file `0x178194`, span
/// window at files `0x1781c1`/`0x1781d7`): one call per held tick,
/// nothing on taps, before the head, or past the tail.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LongNoteBonus {
    points: u64,
    ticks: u64,
}

impl LongNoteBonus {
    /// Empty bonus: no held ticks yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Bonus points accumulated (`ticks * 10`).
    #[must_use]
    pub fn points(&self) -> u64 {
        self.points
    }

    /// Held ticks counted.
    #[must_use]
    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// Record one tick of an active hold: `+10` bonus points.
    pub fn hold_tick(&mut self) {
        self.ticks = self.ticks.saturating_add(1);
        self.points = self.points.saturating_add(HOLD_TICK_BONUS_POINTS);
    }
}

/// Most combo-saving pills a player can hold (verified in-exe:
/// the grant path checks `< 5` and the spend path checks `> 0`).
pub const MAX_PILLS: u32 = 5;

/// Combo-saving pill stock (VERIFIED earn + spend, 7.55).
///
/// A pill is spent instead of breaking the combo on a combo-breaking
/// judgement (Bad — Miss spends no pill; VERIFIED absence on its path).
/// Earned via [`CoolStreak`] (15 consecutive Cools mints one, max 5);
/// mode byte 6 exempts both earning and spending (mode TBD).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PillStock {
    /// Pills currently held (`<= MAX_PILLS`).
    pills: u32,
}

impl PillStock {
    /// Hold `count` pills, capped at `MAX_PILLS`.
    #[must_use]
    pub fn new(count: u32) -> Self {
        Self {
            pills: count.min(MAX_PILLS),
        }
    }

    /// Pills currently held.
    #[must_use]
    pub fn count(&self) -> u32 {
        self.pills
    }

    /// Add pills, capped at [`MAX_PILLS`]. The in-exe earn rule
    /// (15 consecutive Cools, [`CoolStreak`]) is VERIFIED (B5); the
    /// shop-side relay apply ([`EarnStats::apply`]) writes the stock
    /// word raw, exactly as the exe's setter `0x540870` does.
    pub fn add(&mut self, count: u32) {
        self.pills = self.pills.saturating_add(count).min(MAX_PILLS);
    }

    /// Spend one pill to keep the combo, if any is held.
    ///
    /// Returns true when a pill was spent (combo is kept).
    pub fn consume_to_keep_combo(&mut self) -> bool {
        if self.pills > 0 {
            self.pills -= 1;
            true
        } else {
            false
        }
    }
}

/// Consecutive-Cool streak that earns pills, exactly as the 7.55
/// client runs it (`FUN_00576540` score path, file `0x176540`,
/// dossier `ev_c168abac…`): while pills aren't full, each Cool adds
/// 1; crossing `> 14` (the 15th consecutive Cool) grants a pill
/// and resets; Good/Bad/Miss reset the streak. Mode byte `6`
/// exempts both earning and spending (mode TBD).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CoolStreak {
    count: u32,
}

impl CoolStreak {
    /// Longest streak that still grants nothing (grant at 15).
    pub const GRANT_AFTER: u32 = 14;

    /// Record one judgement for the streak; returns `true` when a
    /// pill is granted (caller adds it to [`PillStock`]).
    pub fn note(&mut self, judgement: Judgement, pills: &mut PillStock) -> bool {
        if judgement != Judgement::Cool {
            self.count = 0;
            return false;
        }
        if pills.count() < MAX_PILLS {
            self.count += 1;
            if self.count > Self::GRANT_AFTER {
                self.count = 0;
                pills.add(1);
                return true;
            }
        }
        false
    }
}

/// Stat words of one relay server-info earn packet (VERIFIED #82,
/// dossier `rea-score-handlers`): the exe's relay handler
/// (`CRelayServerInfoMsg` vtable slot 6, VA `0x58de60`, file
/// `0x18de60`) dispatches on the message subtype (getter `0x5a05d0`
/// − 1, seven cases, jump table file `0x18e09c`); subtype 5 reaches
/// VA `0x58e2d0` (file `0x18e2d0`), which deserializes the 62-byte
/// relay op-5 body into a 0x44-byte stat block (read from `+0x4`
/// through `+0x41` via `0x4ea3e0`; the setter-fed words sit at block
/// `+0x2a`, `+0x34`, `+0x38`, `+0x3c`, `+0x40` — body `0x26`, `0x30`,
/// `0x32`, `0x36`, `0x3a`; the block pads two bytes at `+0x36`).
/// Evidence: `ev_233583726ed6f5f1…`,
/// `ev_3871933d77f241…`, `ev_0d6f8718e351…`. It then — gated on the
/// shop state (getter `0x478a00`
/// == `0xA`), a member other than self (byte `0x77cd04`), and a
/// live manager (`[0x762b44+0xf6c]`) — copies every field into
/// BOTH the wallet stat object `0x78fb10` and the live game stat
/// block (`[X+0x6d8]+0x1820`) through one setter family: pill
/// stock setter `0x540870` (sub `+0x216c` = game `+0x398c`),
/// streak `0x540890` (`+0x2170` = `+0x3990`), jam level `0x540790`
/// (`+0x214e` = `+0x396e`), life `0x5407b0` (`+0x2150` = `+0x3970`),
/// score `0x540810` (`+0x2160` = `+0x3980`). One packet therefore
/// feeds the shop wallet readout and the in-game words with the
/// same values; the setters write raw (no cap — capping is the
/// in-play grant path's job, [`CoolStreak`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EarnStats {
    /// Combo-saving pill stock after the earn.
    pub pills: u32,
    /// Consecutive-Cool streak word carried with the packet.
    pub streak: u32,
    /// Jam level `X` after the earn.
    pub jam_level: u16,
    /// Life gauge word after the earn.
    pub life: u16,
    /// Played score after the earn.
    pub score: u32,
}

/// One earn-apply target. In-exe the wallet stat object (`0x78fb10`)
/// and the live game stat block are two instances of the same
/// member-stat class receiving the same setter writes, so the shell
/// models them as one type used twice ([`EarnStats::apply`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EarnTarget {
    pills: PillStock,
    streak: u32,
    jam_level: u16,
    life: u16,
    score: u32,
}

impl EarnTarget {
    /// Write every earn word raw, mirroring the exe's setters
    /// (`0x540870`/`0x540890`/`0x540790`/`0x5407b0`/`0x540810`):
    /// no clamping, no policy — the packet is the source.
    pub fn set_from(&mut self, stats: EarnStats) {
        self.pills = PillStock::new(stats.pills);
        self.streak = stats.streak;
        self.jam_level = stats.jam_level;
        self.life = stats.life;
        self.score = stats.score;
    }

    /// Combo-saving pill stock held by this target.
    #[must_use]
    pub fn pills(&self) -> u32 {
        self.pills.count()
    }

    /// Consecutive-Cool streak word held by this target.
    #[must_use]
    pub fn streak(&self) -> u32 {
        self.streak
    }

    /// Jam level `X` held by this target.
    #[must_use]
    pub fn jam_level(&self) -> u16 {
        self.jam_level
    }

    /// Life gauge word held by this target.
    #[must_use]
    pub fn life(&self) -> u16 {
        self.life
    }

    /// Played score held by this target.
    #[must_use]
    pub fn score(&self) -> u32 {
        self.score
    }
}

impl EarnStats {
    /// Apply one earn packet to the wallet AND the live game stat
    /// block in one pass — the exe's dual-target write (VA `0x58e2d0`,
    /// mode word `0x77ee84` arm 1): both targets receive the same
    /// words through the same setter family.
    pub fn apply(&self, wallet: &mut EarnTarget, game: &mut EarnTarget) {
        wallet.set_from(*self);
        game.set_from(*self);
    }
}

/// A waiting-room seat count, VERIFIED against 7.55: eight team buttons
/// `TEAMA..TEAMH` (`0x16201004..0x1620100B`) plus eight avatar covers and
/// eight extend slots in `STATE_WAITING`, and the S→C team-change handler
/// `FUN_0055f470` guards its slot index with `< 8`.
///
/// Assignment is per-seat: the client maps the pressed button to an index
/// (`button − 0x16201004`, see `FUN_004b22d0` / `FUN_0048c810`) and sends
/// `SetRoomTeam` (4004) with that index; the server rebroadcasts and each
/// client refreshes its 8-slot UI. Score aggregation and the winner live
/// server-side (per-member `UpdateGameStats` 4014 / `SubmitScore` 4016;
/// `Winner_image.ojs` in play, `Result_WinLose.ojs` on the result screen).
/// This type mirrors that room state: per-seat teams plus per-seat
/// submitted totals, so tests can pin the client-visible behavior
/// (assignment, totals, winner pick) without a server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomTeams {
    /// Team per seat (`None` = seat empty), index = seat 0..8.
    seats: [Option<u8>; MAX_SEATS],
    /// Submitted score total per seat.
    totals: [u64; MAX_SEATS],
}

/// Seats in a 7.55 waiting room (eight team buttons, eight avatar covers).
pub const MAX_SEATS: usize = 8;
/// Team ids are the 0..8 button indices (`TEAMA` = 0 … `TEAMH` = 7).
pub const MAX_TEAMS: u8 = 8;

impl Default for RoomTeams {
    fn default() -> Self {
        Self::new()
    }
}

impl RoomTeams {
    /// Empty room: every seat vacant, every total zero.
    #[must_use]
    pub fn new() -> Self {
        Self {
            seats: [None; MAX_SEATS],
            totals: [0; MAX_SEATS],
        }
    }

    /// Seat count (always [`MAX_SEATS`]).
    #[must_use]
    pub fn seats(&self) -> usize {
        MAX_SEATS
    }

    /// Assign `seat` to `team` (both range-checked; out-of-range is ignored).
    ///
    /// Mirrors the client send path: pressing `TEAMx` yields index
    /// `x − 'A'` which the client ships as `SetRoomTeam` (4004).
    pub fn set_team(&mut self, seat: usize, team: u8) {
        if seat < MAX_SEATS && team < MAX_TEAMS {
            self.seats[seat] = Some(team);
        }
    }

    /// Vacate `seat` (clears team and total; out-of-range is ignored).
    pub fn vacate(&mut self, seat: usize) {
        if seat < MAX_SEATS {
            self.seats[seat] = None;
            self.totals[seat] = 0;
        }
    }

    /// Team of `seat`, or `None` when the seat is empty/out of range.
    #[must_use]
    pub fn team_of(&self, seat: usize) -> Option<u8> {
        self.seats.get(seat).copied().flatten()
    }

    /// Record a member's submitted total (as the server would accumulate
    /// from `UpdateGameStats`/`SubmitScore`); ignored for empty seats.
    pub fn submit(&mut self, seat: usize, points: u64) {
        if seat < MAX_SEATS && self.seats[seat].is_some() {
            self.totals[seat] = self.totals[seat].saturating_add(points);
        }
    }

    /// Combined total of every seated member on `team`.
    #[must_use]
    pub fn team_total(&self, team: u8) -> u64 {
        self.seats
            .iter()
            .zip(self.totals.iter())
            .filter(|(seat, _)| **seat == Some(team))
            .map(|(_, total)| *total)
            .sum()
    }

    /// Winning team by combined total, `None` when no seat is filled.
    ///
    /// Ties break toward the lower team id — this model's documented
    /// ASSUMPTION (claim D26, OPEN), not exe behavior: the 7.55
    /// static sweep found no in-exe team-total comparison at all;
    /// the rendered winner follows the server-written per-member
    /// win-flag byte, so the real tie-break rule is server-side and
    /// unverified (live-relay step named in `docs/result-variants.md`).
    #[must_use]
    pub fn winner(&self) -> Option<u8> {
        (0..MAX_TEAMS)
            .filter(|team| self.seats.contains(&Some(*team)))
            .max_by_key(|team| (self.team_total(*team), MAX_TEAMS - team))
    }
}

/// (file `0x176540`, VA `0x576540`, dossier `ev_14992eb2…` /
/// decompile `ev_5ecb1ce8…`).
///
/// Timing windows in ms, VERIFIED against 7.55 `FUN_00576540`
/// (file `0x176540`, VA `0x576540`, dossier `ev_14992eb2…` /
/// decompile `ev_5ecb1ce8…`).
///
/// Both judgement sites in that function compare the absolute
/// `|song_ms - note_ms|` (song ms via `FUN_0057a240` tick→ms interpolation,
/// dossier `ev_9f8e1c2b…` / decompile `ev_f170d5f6…`) against inclusive
/// bounds 6 / 18 / 25 ms:
/// file `0x176646` (`ev_b492dfe0…`), `0x176655` (`ev_c9145d1a…`),
/// `0x176664` (`ev_da09b5c7…`) and key-press site file `0x176b7f`
/// (`ev_c31f6413…`), `0x176b8e` (`ev_7611dac8…`), `0x176b9d`
/// (`ev_3db1071b…`). Tiers emit flags `0x10`/`0x20`/`0x40`/`0x80`
/// (Cool/Good/Bad/Miss). Long-note combo ticks exist alongside this
/// path (hold-bit `0x2000000` handling in the same function) — OPEN.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimingWindows {
    /// |offset| <= cool = Cool.
    pub cool: u64,
    /// |offset| <= good = Good.
    pub good: u64,
    /// |offset| <= bad = Bad, else Miss.
    pub bad: u64,
}

impl Default for TimingWindows {
    fn default() -> Self {
        Self {
            cool: 6,
            good: 18,
            bad: 25,
        }
    }
}

impl TimingWindows {
    /// Judge a hit offset (hit_time - note_time, signed ms).
    #[must_use]
    pub fn judge(&self, offset_ms: i64) -> Judgement {
        let a = offset_ms.unsigned_abs();
        if a <= self.cool {
            Judgement::Cool
        } else if a <= self.good {
            Judgement::Good
        } else if a <= self.bad {
            Judgement::Bad
        } else {
            Judgement::Miss
        }
    }
}

/// Per-difficulty per-judgement life deltas, VERIFIED 7.55: the
/// difficulty switch `FUN_00570f90` (files `0x170fa2`–`0x171056`, ev
/// `feebe490…`, called at game init right after the difficulty byte is
/// stored to `this+0x34`, files `0x1701f2`/`0x170206`) loads one set of
/// four i32 immediates into the delta fields `+0xe88` (Cool), `+0xe8c`
/// (Good), `+0xe90` (Bad), `+0xe94` (Miss): Easy {+3, +2, −10, −50}
/// (files `0x170fbc`/`0x170fc9`/`0x170fd6`/`0x170fe3`), Normal {+2, +1,
/// −7, −40} (files `0x170ff2`/`0x170fff`/`0x17100c`/`0x171019`), Hard
/// {+1, 0, −5, −30} (files `0x171028`/`0x171035`/`0x171042`/`0x17104f`).
/// A difficulty outside 0..=2 takes the switch fallthrough and selects
/// nothing (file `0x170fb4`). Bad takes −10/−7/−5 — the player-reported
/// Bad=0 row was wrong (see `docs/gameplay.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifeDeltas {
    /// Per-Cool change (field `+0xe88`).
    cool: i32,
    /// Per-Good change (field `+0xe8c`).
    good: i32,
    /// Per-Bad change (field `+0xe90`).
    bad: i32,
    /// Per-Miss change (field `+0xe94`).
    miss: i32,
}

impl LifeDeltas {
    /// Easy arm {+3, +2, −10, −50} (files `0x170fbc`/`0x170fc9`/
    /// `0x170fd6`/`0x170fe3`).
    pub const EASY: Self = Self {
        cool: 3,
        good: 2,
        bad: -10,
        miss: -50,
    };

    /// Normal arm {+2, +1, −7, −40} (files `0x170ff2`/`0x170fff`/
    /// `0x17100c`/`0x171019`).
    pub const NORMAL: Self = Self {
        cool: 2,
        good: 1,
        bad: -7,
        miss: -40,
    };

    /// Hard arm {+1, 0, −5, −30} (files `0x171028`/`0x171035`/
    /// `0x171042`/`0x17104f`).
    pub const HARD: Self = Self {
        cool: 1,
        good: 0,
        bad: -5,
        miss: -30,
    };

    /// The set the switch arm selects; `None` outside 0..=2.
    #[must_use]
    pub fn for_difficulty(difficulty: u8) -> Option<Self> {
        match difficulty {
            0 => Some(Self::EASY),
            1 => Some(Self::NORMAL),
            2 => Some(Self::HARD),
            _ => None,
        }
    }

    /// The delta the scorer reads for one judgement tier.
    #[must_use]
    fn delta_for(&self, judgement: Judgement) -> i32 {
        match judgement {
            Judgement::Cool => self.cool,
            Judgement::Good => self.good,
            Judgement::Bad => self.bad,
            Judgement::Miss => self.miss,
        }
    }
}

/// Local life bar, VERIFIED 7.55 end to end.
///
/// Field: the u16 life word at game `+0x3970`, reached as word `+0x2150`
/// on the score sub-object `this+0x1820` (`0x1820 + 0x2150 = 0x3970`) —
/// which is why earlier whole-offset scans of `+0x3970` found reads
/// only. Application: the scorer `FUN_00570510` (file `0x170510`)
/// selects the tier's delta field per judgement (Cool/Good/Bad/Miss →
/// `+0xe88`/`+0xe8c`/`+0xe90`/`+0xe94`, files `0x17056c`/`0x1705e6`/
/// `0x170806`/`0x170861`) and calls adder `0x540a80` (files
/// `0x17057c`/`0x1705f6`/`0x170816`/`0x170871`).
///
/// Adder `0x540a80` (file `0x140a80`) adds the i32 delta into the u16
/// word (write `0x140a97`), clamps to [`LIFE_MAX`] when a positive delta
/// lands above 1000 (files `0x140ab6`–`0x140abf`), and snaps to 0 when a
/// negative delta's u16 wrap lands above 1000 — the wrap only happens on
/// underflow, so the range is saturating over `0..=[LIFE_MAX]`.
///
/// Death gate: the scorer snapshots the life word at entry (file
/// `0x17051c`) and skips every tier block while it is 0 (files
/// `0x170557`/`0x1705d1`/`0x1707f1`/`0x17083c`), so a dead bar ignores
/// further judgements; the killing judgement still applies its delta.
/// On any change the scorer fires the gauge UI event (files
/// `0x17097e`–`0x170997`). The bar starts full: 1000 is pushed into the
/// life setter `0x5407b0` on the global game object (file `0x4dae7c`,
/// re-verified from bytes; setter at file `0x1407b0`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifeBar {
    /// Life remaining (`0..=LIFE_MAX`; the exe's u16 field `+0x3970`).
    life: u16,
    /// Difficulty-selected per-judgement deltas.
    deltas: LifeDeltas,
}

impl LifeBar {
    /// A full bar on the Easy set — the exe's init state (difficulty
    /// byte defaults to 0, file `0x9515c`; life set to 1000, file
    /// `0x4dae7c`).
    #[must_use]
    pub fn starting() -> Self {
        Self {
            life: LIFE_MAX,
            deltas: LifeDeltas::EASY,
        }
    }

    /// A full bar on `difficulty`'s delta set (0 = Easy, 1 = Normal,
    /// 2 = Hard); `None` outside 0..=2, where the switch selects
    /// nothing (file `0x170fb4`).
    #[must_use]
    pub fn new(difficulty: u8) -> Option<Self> {
        Some(Self {
            life: LIFE_MAX,
            deltas: LifeDeltas::for_difficulty(difficulty)?,
        })
    }

    /// Life remaining (`0..=[LIFE_MAX]`).
    #[must_use]
    pub fn life(&self) -> u16 {
        self.life
    }

    /// Whether the bar is empty (the scorer's dead state).
    #[must_use]
    pub fn is_dead(&self) -> bool {
        self.life == 0
    }

    /// Apply one judgement's delta. No-op while dead, mirroring the
    /// scorer's entry gate (file `0x17051c`, tests `0x170557`/`0x1705d1`/
    /// `0x1707f1`/`0x17083c`) so the type is safe to drive directly.
    pub fn apply(&mut self, judgement: Judgement) {
        if self.is_dead() {
            return;
        }
        self.add(self.deltas.delta_for(judgement));
    }

    /// One pass of adder `0x540a80` (file `0x140a80`): absorb the i32
    /// delta into the u16 word, clamp positive overflow at [`LIFE_MAX`]
    /// (file `0x140ab9`), snap negative underflow to 0 (file `0x140adf`).
    fn add(&mut self, delta: i32) {
        let summed = i32::from(self.life) + delta;
        if delta > 0 && summed > i32::from(LIFE_MAX) {
            self.life = LIFE_MAX;
        } else if delta < 0 && summed < 0 {
            self.life = 0;
        } else {
            self.life = u16::try_from(summed).unwrap_or(LIFE_MAX);
        }
    }
}

impl Default for LifeBar {
    fn default() -> Self {
        Self::starting()
    }
}

/// Running score/combo/jam. VERIFIED 7.55 scorer `FUN_00570510`
/// (file `0x170510`): Cool `200 + 10*X`, Good `100 + 5*X`, Bad +4,
/// Miss −10 floored at zero (`-10` when the field exceeds `0x0a`).
/// Bad-with-pill takes the Cool path verbatim (BAD→COOL conversion).
/// Combo rule VERIFIED (Cool/Good continue, Bad/Miss reset —
/// `FUN_00576540` file `0x176c86` `ev_63f07dfc…` / `0x176c8c` `ev_b7f03b4d…`
/// vs Bad/Miss path `0x176d8b` `ev_55bfa19b…`; user-confirmed);
/// pill-save freezes the combo (no combo write on that path).
/// Per-judgement order VERIFIED in `FUN_00570510` (file `0x170510`,
/// REA `ev_ed3fbddbb6ac91c280b283895863db8bb043d925d6742217fd883b98241fed46`):
/// the life adder runs, then the score adder with the *current*
/// (pre-feed) `X`, then the jam feed, then the strict-greater grant
/// check — the granting note therefore scores at the old level.
/// (`Score::apply` / `Score::apply_rated` follow this order.)
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Score {
    /// Accumulated points.
    pub points: u64,
    /// Current combo.
    pub combo: u32,
    /// Best combo so far.
    pub max_combo: u32,
    /// Per-tier counts [cool, good, bad, miss].
    pub counts: [u32; 4],
    /// Jam level `X` plus progress (drives the `10*X` / `5*X` terms).
    pub jam: JamState,
    /// Life bar (u16 `+0x3970`, per-difficulty deltas — VERIFIED).
    pub life: LifeBar,
}

/// Count-bucket index for one tier: [cool, good, bad, miss].
fn tier_index(judgement: Judgement) -> usize {
    match judgement {
        Judgement::Cool => 0,
        Judgement::Good => 1,
        Judgement::Bad => 2,
        Judgement::Miss => 3,
    }
}

impl Score {
    /// Score one tier with the current jam level (`200 + 10*X` /
    /// `100 + 5*X` / `+4` / `−10` floored at zero): must run before
    /// the jam feed so the granting note reads the pre-grant `X`
    /// (scorer order, file `0x170510`).
    fn add_tier_points(&mut self, judgement: Judgement) {
        let level = u64::from(self.jam.level());
        match judgement {
            Judgement::Cool => self.points += 200 + 10 * level,
            Judgement::Good => self.points += 100 + 5 * level,
            Judgement::Bad => self.points += 4,
            Judgement::Miss => self.points = self.points.saturating_sub(10),
        }
    }

    /// Apply one judgement.
    ///
    /// Dead gate VERIFIED (`FUN_00570510` files `0x170557`/`0x1705d1`/
    /// `0x1707f1`/`0x17083c`): once the life word reads 0, every tier
    /// block is skipped, so counts, jam, combo, score and life all
    /// freeze; only a per-note display word clears (file `0x17099b`,
    /// out of model scope). The killing judgement still applies.
    pub fn apply(&mut self, j: Judgement) {
        if self.life.is_dead() {
            return;
        }
        self.counts[tier_index(j)] += 1;
        // Exe order: life adder, score adder with the pre-feed `X`,
        // jam feed, then the strict-greater grant check
        // (`Score::add_tier_points` must run before `self.jam.note`).
        self.life.apply(j);
        self.add_tier_points(j);
        self.jam.note(j);
        match j {
            Judgement::Cool | Judgement::Good => self.combo += 1,
            Judgement::Bad | Judgement::Miss => self.combo = 0,
        }
        self.max_combo = self.max_combo.max(self.combo);
    }

    /// Apply one judgement through the jam + pill path.
    ///
    /// Verified 7.55 (`FUN_00570510`, file `0x170510`): Cool
    /// `200 + 10*X`, Good `100 + 5*X`, Bad-with-pill the Cool value
    /// verbatim, Bad-without-pill +4, Miss −10 floored at zero.
    /// Bad with a pill held keeps the combo frozen (no increment, no
    /// reset — verified absence of combo writes on the pill-save
    /// path) and feeds jam AND life like a Cool (the dispatch calls
    /// the scorer with tier arg 4, file `0x16e880`, dossier
    /// `ev_c168abac…`, so the scorer's Cool life add runs verbatim);
    /// Bad with no pill and Miss break combo and reset jam (Miss
    /// spends no pill — verified absence of pill logic on its path).
    /// The same dead gate as [`Score::apply`] freezes everything; the
    /// pill dispatch runs upstream of the scorer and its dead-state
    /// behavior is untraced, so the model conservatively freezes pill
    /// spend too — an implementation choice, not an exe claim.
    pub fn apply_rated(&mut self, judgement: Judgement, pills: &mut PillStock) {
        self.apply_rated_inner(judgement, pills, true);
    }

    /// Apply one hold-tail rating through the jam + pill path with
    /// the combo counter untouched — VERIFIED 7.55 (`FUN_00570510`,
    /// file `0x170510`): the scorer carries no combo write on the
    /// tail arms; a rated tail's single `+1` comes solely from the
    /// combo helper `FUN_00541620` on the sink's Cool/Good tail arms
    /// (files `0x16e5c1`/`0x16e73e`, claim B46). The combo break on a
    /// Bad/Miss tail likewise does not happen here: the sink
    /// redispatches the code-14 bookkeeping event, which resets the
    /// counter (file `0x16ebcf`).
    pub fn apply_rated_without_combo(&mut self, judgement: Judgement, pills: &mut PillStock) {
        self.apply_rated_inner(judgement, pills, false);
    }

    /// Shared body of [`Score::apply_rated`] and
    /// [`Score::apply_rated_without_combo`]; `bump_combo` selects the
    /// tail variant's combo-silent scorer path.
    fn apply_rated_inner(&mut self, judgement: Judgement, pills: &mut PillStock, bump_combo: bool) {
        if self.life.is_dead() {
            return;
        }
        self.counts[tier_index(judgement)] += 1;
        // Same exe order as `apply`: life, score with the pre-feed
        // `X`, feed, grant. The pill-saved Bad runs the scorer's
        // Cool branch verbatim (dispatch with tier arg 4).
        if judgement == Judgement::Bad && pills.consume_to_keep_combo() {
            self.life.apply(Judgement::Cool);
            let level = u64::from(self.jam.level());
            self.points += 200 + 10 * level;
            self.jam.note_pill_saved();
            self.max_combo = self.max_combo.max(self.combo);
            return;
        }
        self.life.apply(judgement);
        self.add_tier_points(judgement);
        self.jam.note(judgement);
        if bump_combo {
            match judgement {
                Judgement::Cool | Judgement::Good => self.combo += 1,
                Judgement::Bad | Judgement::Miss => self.combo = 0,
            }
        }
        self.max_combo = self.max_combo.max(self.combo);
    }

    /// Points an all-Cool play of `note_count` notes earns through the
    /// verified scorer path above (score with the pre-feed `X`, then
    /// jam feed and grant — the granting note scores at the old
    /// level). The result grade does NOT use this as its
    /// denominator: the exe compares the played score against the pinned
    /// [`crate::grade_max_reference`] instead, which scores each 25-note
    /// group with its jam level and so sits above any live all-Cool
    /// total. The shell keeps this simulation for live-score estimates;
    /// grade bands come from [`crate::grade_max_reference`].
    #[must_use]
    pub fn all_cool_total(note_count: u32) -> u64 {
        let mut score = Self::default();
        for _ in 0..note_count {
            score.apply(Judgement::Cool);
        }
        score.grade_numerator()
    }

    /// Live played-score total the result numerator snapshots.
    ///
    /// VERIFIED 7.55: the scorer `FUN_00570510` (file `0x170510`)
    /// accumulates per judgement into the play-time word at game `+0x3980`
    /// (sub-object `+0x2160` at `this+0x1820`) through the adder
    /// `FUN_00540a50` (files `0x140a50`-`0x140a66`): Cool `200 + 10 * X`
    /// (files `0x17058f`-`0x1705ab`), Good `100 + 5 * X` (files
    /// `0x170609`-`0x170623`), Bad-without-pill `+4` (files
    /// `0x17081b`-`0x170826`), Miss `-10` floored at zero (files
    /// `0x170888`-`0x170893`). The hold scan only feeds the separate
    /// bonus word at game `+0x3978` (sub `+0x2158`), never this word.
    /// The member sync copies game `+0x3980` into the member slot `+0x2160`
    /// (setter `FUN_00540810`, files `0x4e0085`-`0x4e0095`); the submit
    /// builder and result painters only read the snapshotted global
    /// `0x77ee60` (files `0xc3928`/`0xc3afd`/`0xdda20`/`0xe9f78`/`0xea369`).
    #[must_use]
    pub fn grade_numerator(&self) -> u64 {
        self.points
    }

    /// Grade 6→7 promotion arm (PINNED `FUN_004c4dd0`, file `0xc4dd0`;
    /// instruction read `ev_828fd9ba14df6f2b6e6c6e14b0302473e6b6648c66c67517ddbaee8dbd8d590b`):
    /// max combo one under the note-count word
    /// (`0x77ee5c == 0x778a00 − 1`).
    #[must_use]
    pub fn is_combo_at_top(&self, note_count: u16) -> bool {
        u64::from(self.max_combo) + 1 == u64::from(note_count)
    }

    /// Grade plate frame 1..=8 for this finished play (grade chooser
    /// `FUN_004c4dd0`, file `0xc4dd0`, PINNED below): the live total
    /// climbs [`grade_frame`] against [`crate::grade_max_reference`];
    /// the combo-top arm and the zero life word (`0x77ee50`, the self
    /// record's `+0x2150`) feed its promotion and dead arguments.
    /// The exe chooser always selects a frame: `FUN_004c22c0` wraps
    /// unsigned below 26 records and at 26 returns `26 * 200 = 5 200`
    /// (no guard), so no u16 note word leaves a zero reference
    /// (`ev_c0f09e3dc4108654cf3ff28681e408f6497e593c1e08d22de7141ab22a481d3d`).
    /// `note_count` is the u16 word at `0x778a00` (unscored 26 included).
    #[must_use]
    pub fn grade_frame(&self, note_count: u16) -> Option<u8> {
        let reference = crate::grade_max_reference(note_count);
        let frame = grade_frame(
            self.grade_numerator(),
            reference,
            self.is_combo_at_top(note_count),
            self.life.is_dead(),
        );
        // The exe returns 100 above the reference and stores nothing;
        // its frame setter clamps the selection to the sprite's last
        // image — frame 8 on the eight-image plate.
        Some(u8::try_from(frame.min(8)).unwrap_or(8))
    }
}

/// Grade threshold constants of the chooser `FUN_004c4dd0` (file
/// `0xc4dd0`; instruction read
/// `ev_828fd9ba14df6f2b6e6c6e14b0302473e6b6648c66c67517ddbaee8dbd8d590b`):
/// the six f64 constants sit at
/// `0x64a500/0x644888/0x64a4f8/0x64a4f0/0x64a4e8/0x64a4e0` and hold
/// 0.30/0.50/0.70/0.80/0.90/0.95 (byte-verified 2026-11-12, #78, and
/// re-read this lane).
const GRADE_THRESHOLD_CONSTANTS: [f64; 6] = [0.30, 0.50, 0.70, 0.80, 0.90, 0.95];

/// One chooser threshold: the reference times the constant, truncated
/// toward zero. The exe loads the reference to an x87 register,
/// multiplies in extended precision, then stores with the rounding
/// control set to chop (`OR 0xc00` before `FISTP` at file `0xc5104`),
/// so the compared threshold is the exact product truncated — a plain
/// f64 product rounds first (10450 × 0.3 reads 3135.0 in f64 but the
/// exact product truncates to 3134). Decompose the constant and
/// multiply in integers to match.
fn grade_threshold(reference: u64, constant: f64) -> u64 {
    let bits = constant.to_bits();
    let exponent_field = i32::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
    let fraction = bits & ((1u64 << 52) - 1);
    let (mantissa, shift) = if exponent_field == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1u64 << 52), exponent_field - 1023 - 52)
    };
    let product = u128::from(reference) * u128::from(mantissa);
    if shift >= 0 {
        let shifted = u32::try_from(shift).unwrap_or(u32::MAX);
        u64::try_from(product << shifted).unwrap_or(u64::MAX)
    } else {
        let shifted = u32::try_from(-shift).unwrap_or(u32::MAX);
        u64::try_from(product >> shifted).unwrap_or(u64::MAX)
    }
}

/// Grade plate frame for one finished play (grade chooser
/// `FUN_004c4dd0`, file `0xc4dd0`, PINNED, rule 6 of
/// `docs/result-variants.md`; decompile
/// `ev_6977a027f183c3f19e4088b90758e90afafcff1f18597d7bb12ddf6a02370373`,
/// instructions
/// `ev_828fd9ba14df6f2b6e6c6e14b0302473e6b6648c66c67517ddbaee8dbd8d590b`).
/// The chooser's sole caller is the result top-panel painter
/// `FUN_004c38a0` (file `0xc38a0`, dossier
/// `ev_91c3319ba4bff7cdc9fa0121e610e67356091dacc09371bd8b096dcdd53fec53`),
/// which passes the score word `0x77ee60` and feeds the return value
/// straight to the grade-field setter `FUN_004c56a0` (file `0xc56a0`,
/// dossier `ev_9c30a85beeecd4da0c4523fed5ffd727a991ea8cd63ea0c31f44e38d9fed2b`):
/// frame *n* paints image *n−1* (`0x42f870`, dossier
/// `ev_5ce481b19cedfc77173eb562628599d0cb09e3dffe86654b272a3059f60e50d7`).
///
/// Ladder, in the exe's compare order (score below the truncated
/// threshold falls to that arm; the bands are half-open):
///
/// - life word zero (`0x77ee50` ≤ 0): frame 1;
/// - score below 0.30 × reference: frame 2;
/// - below 0.50: frame 3; below 0.70: frame 4; below 0.80: frame 5;
/// - below 0.90, 0.95, then the reference itself: frame 6, promoted
///   to 7 when the max combo sits one under the note-count word;
/// - score equal to the reference: frame 8;
/// - score above the reference: 100 (the setter clamps it to the
///   plate's last image; the exe stores no grade record on this arm).
///
/// The live wiring is [`Score::grade_frame`]; the shell paints the
/// selected frame at (395,531).
#[must_use]
pub fn grade_frame(score: u64, reference: u64, combo_at_top: bool, life_is_zero: bool) -> u16 {
    if life_is_zero {
        return 1;
    }
    let below = |index: usize| score < grade_threshold(reference, GRADE_THRESHOLD_CONSTANTS[index]);
    if below(0) {
        return 2;
    }
    if below(1) {
        return 3;
    }
    if below(2) {
        return 4;
    }
    if below(3) {
        return 5;
    }
    if below(4) || below(5) || score < reference {
        return if combo_at_top { 7 } else { 6 };
    }
    if score == reference {
        return 8;
    }
    100
}

/// Records in the note-count word the grade reference leaves unscored,
/// VERIFIED 7.55: `FUN_004c22c0` (file `0xc22c0`) subtracts `0x1a` from
/// the u16 at `0x778a00` (file `0xc22e5`) before the climb simulation.
/// What those 26 records are (headers? padding events?) stays OPEN.
pub const GRADE_REFERENCE_UNSCORED_RECORDS: u64 = 26;
/// Notes per jam level in the reference climb, VERIFIED 7.55: the same
/// function divides by `0x19` (file `0xc22fc`) — one level per 25 Cools,
/// matching the live `+2`-per-Cool feed over the 50-progress threshold.
pub const GRADE_REFERENCE_NOTES_PER_LEVEL: u64 = 25;
/// Base points per note in the reference climb, VERIFIED 7.55: the
/// accumulator starts at the FULL word `count * 200` (`mov` from the
/// parked full-count slot at file `0xc2316`, `imul $0xc8` at file
/// `0xc2319`) — never the minus-26 scored split, so the base always
/// runs 26 notes (`5_200` points) above a scored-only climb.
pub const GRADE_REFERENCE_COOL_BASE: u64 = 200;
/// Bonus step per level in the reference climb, VERIFIED 7.55: full
/// groups feed `(level + 1) * 10 * 25` (`imul $0xa` + `imul $0x19`,
/// files `0xc234d`/`0xc2350`); the trailing group feeds
/// `(groups + 1) * 10 * remainder` (file `0xc2375`).
pub const GRADE_REFERENCE_LEVEL_STEP: u64 = 10;

/// Max-score reference the result grade chooser scales by
/// 0.30/0.50/0.70/0.80/0.90/0.95, VERIFIED 7.55.
///
/// Denominator half PINNED. Writer: the result-state setup path (call at
/// file `0xc1821`, store `mov %eax,0x10d14(%edx)` at file `0xc1829`)
/// keeps the return of `FUN_004c22c0` in `this+0x10d14` — once, before
/// the builder mounts art (the builder later claims `+0x10d10`, which
/// this path zeroes first), so not per judgement and not at song end.
/// The computation reads only the u16 note-count word at `0x778a00`:
/// the accumulator opens at the full word `note_count * 200` (the feed
/// slot parked at file `0xc22ec` still holds the un-subtracted word when
/// file `0xc2316` loads it into the `imul $0xc8` at file `0xc2319`),
/// then climbs the scored `note_count − 26` split all-Cool, granting one
/// jam level per 25 notes and scoring each full group with its level
/// (`10 * level` bonus per note), plus a pro-rated trailing group.
/// Readers: the six threshold multiplies in the grade chooser
/// (files `0xc50cc`–`0xc53ea`, `fmul` against the constants at
/// `0x64a500`/`0x644888`/`0x64a4f8`/`0x64a4f0`/`0x64a4e8`/`0x64a4e0`;
/// dossiers `ev_c61d99f8…`, `ev_615e034c…`).
///
/// The reference overestimates a live all-Cool play (compare
/// [`Score::all_cool_total`]): the base already scores the 26 unscored
/// records at 200 each, and the live scorer grants the level mid-group
/// while the reference scores the whole group with it — so the top
/// grade band can sit above any played score.
/// `FUN_004c22c0` subtracts `0x1a` (26) from the u16 note count in
/// 32-bit unsigned arithmetic: at 26 the split is zero and the function
/// returns `26 * 200 = 5 200`; below 26 the subtraction wraps unsigned
/// (`sub 0x1a`, files `0xc22f2`/`0xc2307`;
/// `ev_c0f09e3dc4108654cf3ff28681e408f6497e593c1e08d22de7141ab22a481d3d`).
/// The loop accumulates in 32-bit wrapping arithmetic, so the closed form
/// below wraps the same way.
#[must_use]
pub fn grade_max_reference(note_count: u16) -> u64 {
    let count = u32::from(note_count);
    let unscored = u32::try_from(GRADE_REFERENCE_UNSCORED_RECORDS).unwrap_or(26);
    let scored = count.wrapping_sub(unscored);
    let per_level = u32::try_from(GRADE_REFERENCE_NOTES_PER_LEVEL).unwrap_or(25);
    let full_groups = scored / per_level;
    let remainder = scored % per_level;
    let base = count.wrapping_mul(u32::try_from(GRADE_REFERENCE_COOL_BASE).unwrap_or(200));
    u64::from(
        base.wrapping_add(full_group_bonus(full_groups))
            .wrapping_add(grade_remainder_bonus(full_groups, remainder)),
    )
}

/// Bonus of every full 25-note group: levels `1..=full_groups` each feed
/// `10 * 25` per group, so `250 * g * (g + 1) / 2 = 125 * g * (g + 1)`,
/// evaluated in 32-bit wrapping arithmetic like the exe loop.
fn full_group_bonus(full_groups: u32) -> u32 {
    let half_step = u32::try_from(GRADE_REFERENCE_LEVEL_STEP * GRADE_REFERENCE_NOTES_PER_LEVEL / 2)
        .unwrap_or(125);
    half_step
        .wrapping_mul(full_groups)
        .wrapping_mul(full_groups.wrapping_add(1))
}

/// Bonus of the trailing partial group: nothing when the scored notes
/// split evenly (the exe skips the add on a zero remainder, files
/// `0xc2366`–`0xc236a`), else the next level's step per leftover note.
fn grade_remainder_bonus(full_groups: u32, remainder: u32) -> u32 {
    if remainder == 0 {
        return 0;
    }
    let step = u32::try_from(GRADE_REFERENCE_LEVEL_STEP).unwrap_or(10);
    full_groups
        .wrapping_add(1)
        .wrapping_mul(step)
        .wrapping_mul(remainder)
}

/// Song clock: elapsed time since song start.
///
/// Day-0 this is wall-clock; the real client anchors render positions to
/// the *audio* clock (sample count). Keep this type as the seam so the
/// swap is one constructor change.
#[derive(Debug, Clone)]
pub struct SongClock {
    start: Instant,
    offset: Duration,
}

impl SongClock {
    /// Start at zero.
    #[must_use]
    pub fn start() -> Self {
        Self {
            start: Instant::now(),
            offset: Duration::ZERO,
        }
    }

    /// Start with an offset (e.g. delayed audio start).
    #[must_use]
    pub fn start_with_offset(offset: Duration) -> Self {
        Self {
            start: Instant::now(),
            offset,
        }
    }

    /// Elapsed song time in ms (saturates instead of wrapping).
    #[must_use]
    pub fn now_ms(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis())
            .unwrap_or(u64::MAX)
            .saturating_add(u64::try_from(self.offset.as_millis()).unwrap_or(u64::MAX))
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_sorts_notes() {
        let c = Chart::new(vec![
            Note {
                lane: 1,
                time_ms: 300,
                duration_ms: 0,
            },
            Note {
                lane: 0,
                time_ms: 100,
                duration_ms: 0,
            },
        ]);
        assert_eq!(c.notes[0].time_ms, 100);
        assert_eq!(c.len(), 2);
        assert!(!c.is_empty());
    }

    #[test]
    fn windows_judge_verified_7_55_tiers() {
        let w = TimingWindows::default();
        assert_eq!((w.cool, w.good, w.bad), (6, 18, 25));
        assert_eq!(w.judge(0), Judgement::Cool);
        assert_eq!(w.judge(6), Judgement::Cool);
        assert_eq!(w.judge(7), Judgement::Good);
        assert_eq!(w.judge(-18), Judgement::Good);
        assert_eq!(w.judge(19), Judgement::Bad);
        assert_eq!(w.judge(-25), Judgement::Bad);
        assert_eq!(w.judge(26), Judgement::Miss);
        assert_eq!(w.judge(-26), Judgement::Miss);
    }

    #[test]
    fn note_scan_arming_constants_pinned() {
        assert_eq!(NOTE_ARMING_MASK, 0x00f0);
        assert_eq!(NOTE_ARMING_TIER, 0x0010);
        assert_eq!(LANE_RECORD_STRIDE, 8);
        assert_eq!(NOTE_RECORD_TIME_OFFSET, 8);
        assert_eq!(NOTE_RECORD_FLAGS_OFFSET, 0x0e);
    }

    #[test]
    fn score_combo_breaks_on_bad_and_miss() {
        let mut s = Score::default();
        s.apply(Judgement::Cool);
        s.apply(Judgement::Good);
        assert_eq!(s.combo, 2);
        assert_eq!(s.points, 300);
        s.apply(Judgement::Bad);
        assert_eq!(s.combo, 0);
        assert_eq!(s.points, 304);
        s.apply(Judgement::Cool);
        s.apply(Judgement::Miss);
        assert_eq!(s.combo, 0);
        assert_eq!(s.max_combo, 2);
        assert_eq!(s.points, 504 - 10);
        assert_eq!(s.counts, [2, 1, 1, 1]);
    }

    #[test]
    fn pill_saved_bad_scores_cool_base_and_freezes_combo() {
        let mut s = Score::default();
        let mut pills = PillStock::new(1);
        s.apply_rated(Judgement::Cool, &mut pills);
        assert_eq!((s.combo, s.points), (1, 200));
        s.apply_rated(Judgement::Bad, &mut pills);
        assert_eq!(pills.count(), 0);
        assert_eq!((s.combo, s.points), (1, 400));
        s.apply_rated(Judgement::Bad, &mut pills);
        assert_eq!((s.combo, s.points), (0, 404));
    }

    #[test]
    fn pill_stock_caps_at_five() {
        let overfull = PillStock::new(9);
        assert_eq!(overfull.count(), MAX_PILLS);
        let mut stock = PillStock::default();
        stock.add(3);
        stock.add(4);
        assert_eq!(stock.count(), 5);
    }

    #[test]
    fn pill_saves_combo_from_bad_only() {
        let mut score = Score::default();
        let mut pills = PillStock::new(1);
        score.apply_rated(Judgement::Cool, &mut pills);
        score.apply_rated(Judgement::Bad, &mut pills);
        assert_eq!(score.combo, 1);
        assert_eq!(pills.count(), 0);
        // Miss spends no pill (verified absence) but still breaks.
        score.apply_rated(Judgement::Cool, &mut pills);
        score.apply_rated(Judgement::Miss, &mut pills);
        assert_eq!(score.combo, 0);
        assert_eq!(pills.count(), 0);
        assert_eq!(score.counts, [2, 0, 1, 1]);
    }

    #[test]
    fn rated_uses_verified_score_bases() {
        let mut score = Score::default();
        let mut pills = PillStock::default();
        score.apply_rated(Judgement::Cool, &mut pills);
        score.apply_rated(Judgement::Good, &mut pills);
        assert_eq!((score.combo, score.points), (2, 300));
        score.apply_rated(Judgement::Bad, &mut pills);
        assert_eq!((score.combo, score.points), (0, 304));
    }

    #[test]
    fn rated_combo_breaks_without_pills() {
        let mut score = Score::default();
        let mut pills = PillStock::default();
        score.apply_rated(Judgement::Cool, &mut pills);
        score.apply_rated(Judgement::Miss, &mut pills);
        assert_eq!(score.combo, 0);
        assert_eq!(score.max_combo, 1);
    }

    #[test]
    fn eight_seats_take_teams_a_through_h() {
        let mut room = RoomTeams::new();
        assert_eq!(room.seats(), 8);
        assert_eq!(room.winner(), None);
        for seat in 0..8 {
            #[allow(clippy::cast_possible_truncation)]
            room.set_team(seat, seat as u8);
        }
        assert_eq!(room.team_of(0), Some(0));
        assert_eq!(room.team_of(7), Some(7));
        assert_eq!(room.team_of(8), None);
        room.set_team(8, 0);
        room.set_team(0, 8);
        assert_eq!(room.team_of(0), Some(0));
    }

    /// Tied totals fall back to the lowest team id in this model —
    /// the fallback is the ASSUMED rule (claim D26, OPEN), standing in
    /// for the server-side win-flag decision the client renders instead.
    #[test]
    fn tied_team_totals_fall_back_to_the_lowest_team_id() {
        let mut room = RoomTeams::new();
        room.set_team(0, 0);
        room.set_team(1, 1);
        room.set_team(2, 0);
        room.submit(0, 100_000);
        room.submit(1, 150_000);
        room.submit(2, 50_000);
        room.submit(3, 999_999);
        assert_eq!(room.team_total(0), 150_000);
        assert_eq!(room.team_total(1), 150_000);
        assert_eq!(room.winner(), Some(0));
    }

    #[test]
    fn vacated_seat_loses_team_and_total() {
        let mut room = RoomTeams::new();
        room.set_team(0, 3);
        room.submit(0, 10_000);
        room.vacate(0);
        assert_eq!(room.team_of(0), None);
        assert_eq!(room.team_total(3), 0);
        assert_eq!(room.winner(), None);
    }

    #[test]
    fn clock_moves_forward() {
        let c = SongClock::start();
        std::thread::sleep(Duration::from_millis(5));
        assert!(c.now_ms() < 10_000);
    }

    fn chart_two_hits_one_backing() -> LevelChart {
        let tempo = TempoMap {
            base_bpm: 120.0,
            changes: Vec::new(),
            meters: Vec::new(),
        };
        LevelChart {
            hits: vec![
                TimedHit {
                    lane: 3,
                    tick: 192,
                    sample_id: 7,
                    flags: 0,
                },
                TimedHit {
                    lane: 0,
                    tick: 0,
                    sample_id: 3,
                    flags: 0,
                },
            ],
            backing: vec![BackingNote {
                tick: 96,
                sample_id: 9,
                flags: 0,
            }],
            tempo,
        }
    }

    #[test]
    fn sequencer_fires_in_time_order() {
        let mut seq = Sequencer::new(&chart_two_hits_one_backing());
        assert_eq!(seq.len(), 3);
        let due = seq.pop_due(0);
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].lane, Some(0));
        assert_eq!(due[0].at_ms, 0);
        let due = seq.pop_due(999);
        assert!(due.is_empty());
        let due = seq.pop_due(1000);
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].lane, None);
        assert_eq!(due[0].sample_id, 9);
        let due = seq.pop_due(2000);
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].lane, Some(3));
        assert!(seq.is_empty());
    }

    #[test]
    fn cool_streak_grants_pill_every_fifteen_cools() {
        let mut pills = PillStock::new(0);
        let mut streak = CoolStreak::default();
        for _ in 0..14 {
            assert!(!streak.note(Judgement::Cool, &mut pills));
        }
        assert_eq!(pills.count(), 0);
        assert!(streak.note(Judgement::Cool, &mut pills));
        assert_eq!(pills.count(), 1);
        for _ in 0..14 {
            assert!(!streak.note(Judgement::Cool, &mut pills));
        }
        assert!(streak.note(Judgement::Cool, &mut pills));
        assert_eq!(pills.count(), 2);
    }

    #[test]
    fn shop_earn_packet_feeds_wallet_and_game_with_the_same_pinned_words() {
        // The shop-side relay apply (CRelayServerInfoMsg subtype 5 ->
        // VA 0x58e2d0, dossier rea-score-handlers) writes one packet
        // into BOTH the wallet object 0x78fb10 and the game stat
        // block ([X+0x6d8]+0x1820) through the same setters: pill
        // stock 0x540870 (+0x216c = +0x398c), streak 0x540890
        // (+0x2170 = +0x3990), jam 0x540790 (+0x214e = +0x396e),
        // life 0x5407b0 (+0x2150 = +0x3970), score 0x540810
        // (+0x2160 = +0x3980).
        let packet = EarnStats {
            pills: 2,
            streak: 3,
            jam_level: 7,
            life: 0x7f7f,
            score: 123_456,
        };
        let mut wallet = EarnTarget::default();
        let mut game = EarnTarget::default();
        packet.apply(&mut wallet, &mut game);
        for target in [&wallet, &game] {
            assert_eq!(target.pills(), 2);
            assert_eq!(target.streak(), 3);
            assert_eq!(target.jam_level(), 7);
            assert_eq!(target.life(), 0x7f7f);
            assert_eq!(target.score(), 123_456);
        }
    }

    #[test]
    fn pinned_earn_flow_reaches_the_wallet_through_one_packet() {
        // Replay the pinned earn flow end to end: 15 consecutive
        // Cools mint one pill in-play (B5, VERIFIED), and the shop
        // side carries the minted stock to the wallet through the
        // same dual-target packet the exe applies in the shop state.
        let mut pills = PillStock::new(0);
        let mut streak = CoolStreak::default();
        for _ in 0..15 {
            streak.note(Judgement::Cool, &mut pills);
        }
        assert_eq!(pills.count(), 1);
        let packet = EarnStats {
            pills: pills.count(),
            streak: 0,
            jam_level: 7,
            life: 0x7f7f,
            score: 200,
        };
        let mut wallet = EarnTarget::default();
        let mut game = EarnTarget::default();
        packet.apply(&mut wallet, &mut game);
        assert_eq!(wallet.pills(), 1, "the wallet shows the minted pill");
        assert_eq!(game.pills(), 1, "the game block carries the same stock");
    }

    #[test]
    fn cool_streak_breaks_on_good() {
        let mut pills = PillStock::new(0);
        let mut streak = CoolStreak::default();
        for _ in 0..14 {
            streak.note(Judgement::Cool, &mut pills);
        }
        streak.note(Judgement::Good, &mut pills);
        assert_eq!(pills.count(), 0);
        for _ in 0..15 {
            streak.note(Judgement::Cool, &mut pills);
        }
        assert_eq!(pills.count(), 1);
    }

    #[test]
    fn jam_threshold_table_matches_verified_fifties() {
        assert_eq!(jam_threshold_for(0), 50);
        assert_eq!(jam_threshold_for(1), 100);
        assert_eq!(jam_threshold_for(2), 150);
        assert_eq!(jam_threshold_for(399), 20_000);
        assert_eq!(JAM_LEVEL_COUNT, 400);
    }

    #[test]
    fn jam_feeds_two_per_cool_and_one_per_good() {
        let mut jam = JamState::new();
        jam.note(Judgement::Cool);
        assert_eq!((jam.level(), jam.progress()), (0, 2));
        jam.note(Judgement::Good);
        assert_eq!((jam.level(), jam.progress()), (0, 3));
    }

    #[test]
    fn jam_grants_level_without_resetting_progress() {
        // 25 Cools park progress exactly on the first threshold:
        // the strict-greater grant (files 0x1706f9-0x170727) has not
        // fired yet, so the level is still 0 with a full bar.
        let mut jam = JamState::new();
        for _ in 0..25 {
            jam.note(Judgement::Cool);
        }
        assert_eq!((jam.level(), jam.progress()), (0, 50));
        assert_eq!(jam.threshold(), 50);
        // The 26th Cool crosses it: level 1, cumulative progress kept.
        jam.note(Judgement::Cool);
        assert_eq!((jam.level(), jam.progress()), (1, 52));
        assert_eq!(jam.threshold(), 100);
        assert_eq!(jam.max_level(), 1);
    }

    #[test]
    fn jam_resets_level_and_progress_on_bad() {
        let mut jam = JamState::new();
        for _ in 0..26 {
            jam.note(Judgement::Cool);
        }
        jam.note(Judgement::Bad);
        assert_eq!((jam.level(), jam.progress()), (0, 0));
        assert_eq!(jam.max_level(), 1);
    }

    #[test]
    fn jam_resets_level_and_progress_on_miss() {
        let mut jam = JamState::new();
        jam.note(Judgement::Good);
        jam.note(Judgement::Miss);
        assert_eq!((jam.level(), jam.progress()), (0, 0));
    }

    #[test]
    fn jam_level_progress_tracks_position_inside_the_level() {
        let mut jam = JamState::new();
        assert_eq!(jam.level_progress(), 0);
        jam.note(Judgement::Cool);
        assert_eq!(jam.level_progress(), JAM_PROGRESS_PER_COOL);
        // 25 Cools fill the level exactly (50/50) without granting;
        // the next Good crosses into level 1 with 1 of in-level fill.
        for _ in 0..24 {
            jam.note(Judgement::Cool);
        }
        assert_eq!((jam.level(), jam.level_progress()), (0, 50));
        jam.note(Judgement::Good);
        assert_eq!((jam.level(), jam.level_progress()), (1, 1));
    }

    #[test]
    fn jam_level_span_matches_verified_threshold_step() {
        assert_eq!(JAM_PROGRESS_PER_LEVEL, 50);
        assert_eq!(jam_threshold_for(1) - jam_threshold_for(0), 50);
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn jam_gauge_empty_shows_no_fill() {
        let gauge = JamGauge::starting();
        assert_eq!(gauge.level(), 0);
        assert_eq!(gauge.progress(), 0);
        assert_eq!(gauge.fill_milli(), 0);
        assert!(!gauge.is_at_threshold());
    }

    #[test]
    fn jam_gauge_cool_and_good_fill_toward_the_first_threshold() {
        let mut gauge = JamGauge::starting();
        gauge.apply(Judgement::Cool);
        gauge.apply(Judgement::Good);
        // Cool +2 and Good +1: 3 of 50 earned = 60 permille.
        assert_eq!((gauge.level(), gauge.progress()), (0, 3));
        assert_eq!(gauge.fill_milli(), 60);
        assert_eq!(gauge.threshold(), 50);
    }

    #[test]
    fn jam_gauge_full_bar_grants_only_past_the_threshold() {
        let mut gauge = JamGauge::starting();
        for _ in 0..25 {
            gauge.apply(Judgement::Cool);
        }
        assert_eq!((gauge.level(), gauge.progress()), (0, 50));
        assert_eq!(gauge.fill_milli(), 1000);
        assert!(gauge.is_at_threshold());
        // One more Cool crosses it: level 1, 2 of the next 50 earned.
        gauge.apply(Judgement::Cool);
        assert_eq!((gauge.level(), gauge.progress()), (1, 52));
        assert_eq!(gauge.level_progress(), 2);
        assert_eq!(gauge.fill_milli(), 40);
        assert_eq!(gauge.threshold(), 100);
    }

    #[test]
    fn jam_gauge_bad_and_miss_clear_level_and_progress() {
        let mut bad = JamGauge::starting();
        for _ in 0..26 {
            bad.apply(Judgement::Cool);
        }
        assert_eq!(bad.level(), 1);
        bad.apply(Judgement::Bad);
        assert_eq!((bad.level(), bad.progress(), bad.max_level()), (0, 0, 1));
        assert_eq!(bad.fill_milli(), 0);
        let mut miss = JamGauge::starting();
        miss.apply(Judgement::Cool);
        miss.apply(Judgement::Miss);
        assert_eq!((miss.level(), miss.progress()), (0, 0));
    }

    #[test]
    fn jam_gauge_pill_saved_feeds_like_cool() {
        let mut gauge = JamGauge::starting();
        gauge.apply(Judgement::Cool);
        gauge.apply_pill_saved();
        assert_eq!((gauge.level(), gauge.progress()), (0, 4));
    }

    #[test]
    fn rated_scores_jam_multiplier_on_cool_and_good() {
        // 25 Cools sit exactly on the threshold (strict-greater
        // grant has not fired); the 26th grants level 1.
        let mut score = Score::default();
        let mut pills = PillStock::default();
        for _ in 0..26 {
            score.apply_rated(Judgement::Cool, &mut pills);
        }
        assert_eq!(score.jam.level(), 1);
        let before = score.points;
        score.apply_rated(Judgement::Cool, &mut pills);
        assert_eq!(score.points, before + 200 + 10);
        let before = score.points;
        score.apply_rated(Judgement::Good, &mut pills);
        assert_eq!(score.points, before + 100 + 5);
    }

    #[test]
    fn rated_pill_saved_bad_feeds_jam_like_cool() {
        let mut score = Score::default();
        let mut pills = PillStock::new(1);
        score.apply_rated(Judgement::Cool, &mut pills);
        let progress = score.jam.progress();
        score.apply_rated(Judgement::Bad, &mut pills);
        assert_eq!(score.jam.progress(), progress + JAM_PROGRESS_PER_COOL);
        assert_eq!(score.combo, 1);
    }

    // FUN_00576540 file `0x176540`,
    // ev_2fbdc90a02ab604ec2c2770fbcd2c2a24a5a38c5c47a5b2c746fbaba503094be;
    // step at file `0x1781ed`, assembly
    // ev_9280817f0deb43eb2775e17d3c2ab96d3079fb46efeda633b795cf8937409728.
    #[test]
    fn ln_tick_cursor_start_pins_the_late_good_rule() {
        // A Cool head (and any non-late strike) seeds the bonus
        // cursor at the head tick; only a late Good reseeds it
        // at the strike tick. Mutation: swapping the arms fails
        // both pins.
        assert_eq!(ln_tick_cursor_start(960, 963, false), 960);
        assert_eq!(ln_tick_cursor_start(960, 975, true), 975);
        assert_eq!(ln_tick_cursor_start(960, 960, true), 960);
        assert_eq!(ln_tick_cursor_advance(960), 966);
        assert_eq!(
            ln_tick_cursor_advance(ln_tick_cursor_start(960, 975, true)),
            981
        );
    }

    #[test]
    fn hold_span_rejects_empty_spans() {
        assert!(HoldSpan::new(1000, 1000).is_none());
        assert!(HoldSpan::new(1000, 999).is_none());
        assert!(HoldSpan::new(1000, 1500).is_some());
    }

    #[test]
    fn bit_25_only_payload_marks_hold_head() {
        // Head flag word `0x200` plus sample ref (B16 layout), bit 24 clear.
        let payload = 0x0200_0000 | 0x11;
        assert!(HoldSpan::marks_hold_head(payload));
        assert!(!HoldSpan::marks_hold_tail(payload));
    }

    #[test]
    fn bits_25_and_24_payload_marks_tail_not_head() {
        // Shipped tails keep the head bit set (flag word `0x300`); the
        // bit-24 test still claims it and the head equality rejects it.
        let payload = 0x0300_0000 | 0x22;
        assert!(HoldSpan::marks_hold_tail(payload));
        assert!(!HoldSpan::marks_hold_head(payload));
    }

    #[test]
    fn bit_24_only_payload_marks_tail() {
        let payload = 0x0100_0000 | 0x33;
        assert!(HoldSpan::marks_hold_tail(payload));
        assert!(!HoldSpan::marks_hold_head(payload));
    }

    #[test]
    fn bit_26_payload_marks_neither_head_nor_tail() {
        // Bit 26 is judge-invisible (negative sweep 0x5703f0–0x578300):
        // its only payload consumers are parser-side (survey 0x172a4f,
        // fix-up 0x173061) and the sample bank +0x3E8 (0x170427).
        let payload = 0x0400_0000;
        assert!(!HoldSpan::marks_hold_head(payload));
        assert!(!HoldSpan::marks_hold_tail(payload));
    }

    #[test]
    fn tap_payload_marks_neither_head_nor_tail() {
        assert!(!HoldSpan::marks_hold_head(0));
        assert!(!HoldSpan::marks_hold_tail(0));
    }

    #[test]
    fn head_strike_uses_shared_strike_windows() {
        let windows = TimingWindows::default();
        let span = HoldSpan::new(10_000, 12_000).expect("hold");
        assert_eq!(
            span.judge_head(10_000 + windows.cool, &windows),
            Judgement::Cool
        );
        assert_eq!(
            span.judge_head(10_000 + windows.good, &windows),
            Judgement::Good
        );
        assert_eq!(
            span.judge_head(10_000 + windows.bad, &windows),
            Judgement::Bad
        );
        assert_eq!(
            span.judge_head(10_000 + windows.bad + 1, &windows),
            Judgement::Miss
        );
        assert_eq!(
            span.judge_head(10_000 - windows.cool, &windows),
            Judgement::Cool
        );
    }

    #[test]
    fn cool_or_good_head_arms_hold_and_bad_does_not() {
        let span = HoldSpan::new(1000, 2000).expect("hold");
        let mut cool = HoldState::new(span);
        cool.apply_head(Judgement::Cool);
        assert!(cool.is_armed());
        let mut good = HoldState::new(span);
        good.apply_head(Judgement::Good);
        assert!(good.is_armed());
        let mut bad = HoldState::new(span);
        bad.apply_head(Judgement::Bad);
        assert!(!bad.is_armed());
        let mut missed = HoldState::new(span);
        missed.apply_head(Judgement::Miss);
        assert!(!missed.is_armed());
    }

    #[test]
    fn hold_tick_due_needs_armed_hold_and_open_span() {
        let span = HoldSpan::new(1000, 2000).expect("hold");
        let mut hold = HoldState::new(span);
        assert!(!hold.hold_tick_due(1500));
        hold.apply_head(Judgement::Good);
        assert!(!hold.hold_tick_due(999));
        assert!(!hold.hold_tick_due(1000));
        assert!(hold.hold_tick_due(1001));
        assert!(hold.hold_tick_due(1999));
        assert!(!hold.hold_tick_due(2000));
        assert!(!hold.hold_tick_due(2001));
    }

    #[test]
    fn tick_cursor_fires_once_per_six_tick_step_inside_the_span() {
        // FUN_00578110 (ev_e5cc741b…): cursor <= now tick and the
        // span window open fire one tick and step the cursor by
        // LN_TICK_STEP_TICKS (6, file 0x1781ed). Mutation: a step
        // of 0 would refire on the very next call at the same tick.
        let span = HoldSpan::new(1000, 2000).expect("hold");
        let mut hold = HoldState::new(span);
        hold.apply_head(Judgement::Cool);
        assert!(!hold.advance_tick(96, 1001), "no cursor seeded yet");
        hold.arm_tick_cursor(96);
        assert!(hold.advance_tick(96, 1001), "cursor at the now tick fires");
        assert_eq!(hold.tick_cursor(), Some(102));
        assert!(
            !hold.advance_tick(101, 1050),
            "cursor ahead of the now tick"
        );
        assert!(hold.advance_tick(102, 1060));
        assert_eq!(hold.tick_cursor(), Some(108));
        assert!(
            !hold.advance_tick(200, 2000),
            "span window closed at the tail"
        );
        assert!(
            !hold.advance_tick(200, 1000),
            "span window closed at the head"
        );
    }

    #[test]
    fn tail_strike_needs_a_cool_or_good_head() {
        let span = HoldSpan::new(1000, 2000).expect("hold");
        let windows = TimingWindows::default();
        let mut fresh = HoldState::new(span);
        assert_eq!(fresh.judge_tail(2000, &windows), None);
        let mut missed = HoldState::new(span);
        missed.apply_head(Judgement::Miss);
        assert_eq!(missed.judge_tail(2000, &windows), None);
        let mut bad = HoldState::new(span);
        bad.apply_head(Judgement::Bad);
        assert_eq!(bad.judge_tail(2000, &windows), None);
    }

    #[test]
    fn tail_strike_rates_release_offset_vs_tail_time_then_disarms() {
        let span = HoldSpan::new(1000, 2000).expect("hold");
        let windows = TimingWindows::default();
        let mut hold = HoldState::new(span);
        hold.apply_head(Judgement::Cool);
        assert_eq!(
            hold.judge_tail(2000 - windows.cool, &windows),
            Some(Judgement::Cool)
        );
        assert_eq!(hold.judge_tail(2000, &windows), None);
        let mut early = HoldState::new(span);
        early.apply_head(Judgement::Good);
        assert_eq!(
            early.judge_tail(2000 - windows.bad - 1, &windows),
            Some(Judgement::Miss)
        );
        let mut late = HoldState::new(span);
        late.apply_head(Judgement::Good);
        assert_eq!(
            late.judge_tail(2000 + windows.bad + 1, &windows),
            Some(Judgement::Miss)
        );
        let mut borderline = HoldState::new(span);
        borderline.apply_head(Judgement::Good);
        assert_eq!(
            borderline.judge_tail(2000 + windows.bad, &windows),
            Some(Judgement::Bad)
        );
    }

    #[test]
    fn tail_strike_keeps_the_hold_flag_and_bonus_ticking() {
        // +0x9f8 never clears mid-song; only the +0x864 cursor is
        // consumed by the release strike (files 0x176709 / 0x178194).
        let span = HoldSpan::new(1000, 2000).expect("hold");
        let windows = TimingWindows::default();
        let mut hold = HoldState::new(span);
        hold.apply_head(Judgement::Good);
        assert_eq!(hold.judge_tail(2000, &windows), Some(Judgement::Cool));
        assert!(hold.is_armed());
        assert!(hold.hold_tick_due(1500));
    }

    #[test]
    fn unjudged_record_expires_past_bad_window() {
        let windows = TimingWindows::default();
        assert!(!HoldSpan::is_expired(2000, 2000 + windows.bad, &windows));
        assert!(HoldSpan::is_expired(2000, 2000 + windows.bad + 1, &windows));
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn fresh_hold_bonus_holds_nothing() {
        let bonus = LongNoteBonus::new();
        assert_eq!(bonus.ticks(), 0);
        assert_eq!(bonus.points(), 0);
    }

    #[test]
    fn hold_tick_grants_ten_bonus_points() {
        let mut bonus = LongNoteBonus::new();
        bonus.hold_tick();
        assert_eq!(bonus.ticks(), 1);
        assert_eq!(bonus.points(), HOLD_TICK_BONUS_POINTS);
    }

    #[test]
    fn hold_bonus_accumulates_while_held() {
        let mut bonus = LongNoteBonus::new();
        for _ in 0..5 {
            bonus.hold_tick();
        }
        assert_eq!(bonus.ticks(), 5);
        assert_eq!(bonus.points(), 5 * HOLD_TICK_BONUS_POINTS);
    }

    #[test]
    fn cool_streak_freezes_when_pills_full() {
        let mut pills = PillStock::new(MAX_PILLS);
        let mut streak = CoolStreak::default();
        for _ in 0..30 {
            assert!(!streak.note(Judgement::Cool, &mut pills));
        }
        assert_eq!(pills.count(), MAX_PILLS);
        assert!(pills.consume_to_keep_combo());
        for _ in 0..14 {
            assert!(!streak.note(Judgement::Cool, &mut pills));
        }
        assert!(streak.note(Judgement::Cool, &mut pills));
        assert_eq!(pills.count(), MAX_PILLS);
    }

    #[test]
    fn life_delta_sets_match_the_verified_switch_arms() {
        let easy = LifeDeltas::for_difficulty(0).expect("easy");
        assert_eq!((easy.cool, easy.good), (3, 2));
        assert_eq!((easy.bad, easy.miss), (-10, -50));
        let normal = LifeDeltas::for_difficulty(1).expect("normal");
        assert_eq!((normal.cool, normal.good), (2, 1));
        assert_eq!((normal.bad, normal.miss), (-7, -40));
        let hard = LifeDeltas::for_difficulty(2).expect("hard");
        assert_eq!((hard.cool, hard.good), (1, 0));
        assert_eq!((hard.bad, hard.miss), (-5, -30));
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn unknown_difficulty_selects_no_life_set() {
        assert!(LifeDeltas::for_difficulty(3).is_none());
        assert!(LifeDeltas::for_difficulty(u8::MAX).is_none());
        assert!(LifeBar::new(3).is_none());
    }

    #[test]
    fn bar_starts_full_on_every_difficulty() {
        assert_eq!(LifeBar::default().life(), LIFE_MAX);
        for difficulty in 0..3 {
            let bar = LifeBar::new(difficulty).expect("set");
            assert_eq!(bar.life(), LIFE_MAX);
            assert!(!bar.is_dead());
        }
    }

    #[test]
    fn cool_on_a_full_bar_clamps_at_1000() {
        let mut bar = LifeBar::starting();
        bar.apply(Judgement::Cool);
        assert_eq!(bar.life(), LIFE_MAX);
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn hard_good_changes_nothing() {
        let mut bar = LifeBar::new(2).expect("hard");
        bar.apply(Judgement::Good);
        assert_eq!(bar.life(), LIFE_MAX);
    }

    #[test]
    fn easy_misses_drain_and_floor_at_zero() {
        let mut bar = LifeBar::starting();
        for _ in 0..19 {
            bar.apply(Judgement::Miss);
        }
        assert_eq!(bar.life(), 50);
        bar.apply(Judgement::Miss);
        assert_eq!(bar.life(), 0);
        assert!(bar.is_dead());
    }

    #[test]
    fn life_bar_refills_on_cool_and_ends_at_zero() {
        // Exe `FUN_00570510` (file `0x170510`): Cool/Good apply the
        // positive deltas (refill) and Bad/Miss the negative ones;
        // adder `0x540a80` (file `0x140a80`) clamps at 1000
        // (file `0x140ab9`) and snaps underflow to 0 (file `0x140adf`);
        // the bar starts full at 1000 (setter `0x5407b0`, file `0x4dae7c`).
        // Ending: the scorer's dead gate (file `0x17051c`) freezes
        // further judgements once the word reads 0, and the shell
        // enters Result on `is_life_empty` (`LIFE-DEATH-EARLY-RESULT`).
        let mut bar = LifeBar::new(0).expect("easy");
        bar.apply(Judgement::Bad);
        assert_eq!(bar.life(), 990);
        bar.apply(Judgement::Cool);
        assert_eq!(bar.life(), 993, "Cool refills by +3 on Easy");
        for _ in 0..20 {
            bar.apply(Judgement::Miss);
        }
        assert!(bar.is_dead());
        assert_eq!(bar.life(), 0);
        bar.apply(Judgement::Cool);
        assert_eq!(bar.life(), 0, "dead bar ignores further deltas");
    }

    #[test]
    fn dead_bar_ignores_further_deltas() {
        let mut bar = LifeBar::starting();
        for _ in 0..20 {
            bar.apply(Judgement::Miss);
        }
        bar.apply(Judgement::Cool);
        assert_eq!(bar.life(), 0);
    }

    #[test]
    fn normal_bar_drains_at_its_verified_rate() {
        let mut bar = LifeBar::new(1).expect("normal");
        for _ in 0..24 {
            bar.apply(Judgement::Miss);
        }
        assert_eq!(bar.life(), 40);
        bar.apply(Judgement::Good);
        assert_eq!(bar.life(), 41);
        bar.apply(Judgement::Miss);
        assert_eq!(bar.life(), 1);
        bar.apply(Judgement::Miss);
        assert_eq!(bar.life(), 0);
    }

    #[test]
    fn all_cool_total_tracks_the_jam_level_climb() {
        // Notes 1..25 score Cool at jam level 0: the 25th parks
        // progress exactly on the 50 threshold, and the
        // strict-greater grant (files 0x1706f9-0x170727) fires only
        // on the 26th — so note 26 still scores 200 (the grant lands
        // after the score adder) and note 27 is the first that
        // scores 210. Hand-computed from the verified score/feed/
        // grant order — not from the code under test.
        assert_eq!(Score::all_cool_total(0), 0);
        assert_eq!(Score::all_cool_total(1), 200);
        assert_eq!(Score::all_cool_total(24), 4_800);
        assert_eq!(Score::all_cool_total(25), 5_000);
        // Notes 27..50 sit at level 1 (210 each); note 51 grants level 2.
        assert_eq!(Score::all_cool_total(50), 10_240);
    }

    #[test]
    fn scorer_scores_the_granting_note_at_the_old_level() {
        // VERIFIED scorer order `FUN_00570510` (`0x170510`): the
        // score adder reads `X` before the feed
        // (`200 + 10*X` at `0x17058f`-`0x1705ab`, feed `+2` at
        // `0x1705b0`), so the 26th consecutive Cool (progress 50 -> 52,
        // past the entry) scores 200 and grants level 1 only for
        // the NEXT note.
        let mut score = Score::default();
        for _ in 0..25 {
            score.apply(Judgement::Cool);
        }
        assert_eq!((score.points, score.jam.level()), (5_000, 0));
        score.apply(Judgement::Cool);
        assert_eq!((score.points, score.jam.level()), (5_200, 1));
        score.apply(Judgement::Cool);
        assert_eq!(score.points, 5_200 + 210);
    }

    #[test]
    fn grade_max_reference_subtracts_26_and_wraps_below() {
        assert_eq!(grade_max_reference(26), 5_200);
        assert_eq!(grade_max_reference(25), 3_435_978_852);
        assert_eq!(grade_max_reference(0), 3_435_973_862);
    }

    #[test]
    fn grade_max_reference_scores_a_lone_note_with_first_level_bonus() {
        // 27 records = full-word base 27 * 200 plus 1 leftover note at
        // level 1 (+10): the trailing-group path with zero full groups
        // (files 0xc235b-0xc237c).
        assert_eq!(grade_max_reference(27), 5_410);
    }

    #[test]
    fn grade_max_reference_scores_a_full_group_with_its_level() {
        // 51 records = full-word base 51 * 200 plus the first group at
        // level 1 (+250, files 0xc2347-0xc2356): the whole first group
        // scores at level 1.
        assert_eq!(grade_max_reference(51), 10_450);
    }

    #[test]
    fn grade_max_reference_pro_rates_the_trailing_partial_group() {
        // 52 records = full-word base 52 * 200, one full group (250)
        // plus 1 leftover note at level 2 (20): 10400 + 250 + 20.
        assert_eq!(grade_max_reference(52), 10_670);
    }

    #[test]
    fn grade_max_reference_stacks_full_group_bonuses() {
        // 76 records = full-word base 76 * 200 plus groups at levels 1
        // and 2 (250 + 500): 15200 + 750.
        assert_eq!(grade_max_reference(76), 15_950);
    }

    #[test]
    fn grade_max_reference_base_scores_the_full_word_not_the_scored_split() {
        // Verdict pin: the accumulator feed (file 0xc2316) loads the
        // parked full-count slot, so every reference sits exactly
        // 26 * 200 above a scored-only climb — across the lone-note,
        // full-group, and trailing-note shapes.
        assert_eq!(grade_max_reference(27), 27 * 200 + 10);
        assert_eq!(grade_max_reference(51), 51 * 200 + 250);
        assert_eq!(grade_max_reference(52) - grade_max_reference(51), 200 + 20);
    }

    #[test]
    fn grade_max_reference_sits_above_a_live_all_cool_play() {
        // The reference scores each group with its level; the live scorer
        // grants mid-group — so the denominator exceeds any played total
        // and the top band can stay out of reach.
        assert!(grade_max_reference(51) > Score::all_cool_total(25));
    }

    #[test]
    fn grade_numerator_accumulates_per_judgement_at_zero_jam() {
        // Scorer FUN_00570510 via adder FUN_00540a50 (files
        // 0x1705ab/0x170623/0x170826/0x170893): Cool +200, Good +100,
        // Bad-without-pill +4, Miss -10 floored at zero.
        let mut score = Score::default();
        score.apply(Judgement::Cool);
        assert_eq!(score.grade_numerator(), 200);
        score.apply(Judgement::Good);
        assert_eq!(score.grade_numerator(), 300);
        score.apply(Judgement::Bad);
        assert_eq!(score.grade_numerator(), 304);
        score.apply(Judgement::Miss);
        assert_eq!(score.grade_numerator(), 294);
    }

    #[test]
    fn grade_numerator_tracks_the_jam_multiplier() {
        // 25 Cools park exactly on the threshold (progress 50): the
        // strict-greater grant fires only on the 26th, and the grant
        // lands after that note's score adder, so note 26 still
        // scores 200 with X = 0 and X = 1 applies from note 27.
        let mut score = Score::default();
        for _ in 0..25 {
            score.apply(Judgement::Cool);
        }
        assert_eq!(score.grade_numerator(), 5_000);
        score.apply(Judgement::Cool);
        assert_eq!(score.grade_numerator(), 5_000 + 200);
        score.apply(Judgement::Good);
        assert_eq!(score.grade_numerator(), 5_200 + 105);
    }

    // (7.55, word `0x778a00`)
    #[test]
    fn grade_reference_pins_the_full_word_base() {
        // Word 51 = full-word base 51 * 200 plus the first-group bonus
        // 250 (files 0xc2316-0xc2356), reference 10_450. Word 52 adds
        // the pro-rated trailing note at level 2 (10_670).
        assert_eq!(grade_max_reference(51), 10_450);
        assert_eq!(grade_max_reference(52), 10_670);
        assert_eq!(grade_max_reference(26), 5_200);
        assert_eq!(grade_max_reference(25), 3_435_978_852);
    }

    // (7.55, word `0x10d14`)
    #[test]
    fn grade_thresholds_pinned_to_production_chooser() {
        // Grade chooser `FUN_004c4dd0` (file `0xc4dd0`): reference
        // 10_450 truncates the six f64 constants at
        // `0x64a500/0x644888/0x64a4f8/0x64a4f0/0x64a4e8/0x64a4e0` to
        // 3134/5225/7314/8360/9405/9927; scores below each truncated
        // edge take that arm's frame in compare order.
        let reference = 10_450;
        let cases = [
            (0u64, 2u16),
            (3_133, 2),
            (3_134, 3),
            (5_224, 3),
            (5_225, 4),
            (7_313, 4),
            (7_314, 5),
            (8_359, 5),
            (8_360, 6),
            (9_404, 6),
            (9_405, 6),
            (9_926, 6),
            (9_927, 6),
            (10_449, 6),
            (10_450, 8),
            (10_451, 100),
        ];
        for (score, frame) in cases {
            assert_eq!(
                grade_frame(score, reference, false, false),
                frame,
                "{score}"
            );
        }
        // The combo-top promotion covers every top band from 0.80 up,
        // and no band below it; an exact-max score still takes 8.
        assert_eq!(grade_frame(8_360, reference, true, false), 7);
        assert_eq!(grade_frame(9_405, reference, true, false), 7);
        assert_eq!(grade_frame(9_927, reference, true, false), 7);
        assert_eq!(grade_frame(10_449, reference, true, false), 7);
        assert_eq!(grade_frame(5_225, reference, true, false), 4);
        assert_eq!(grade_frame(10_450, reference, true, false), 8);
        // A zero life word takes the dead arm outright, full score or not.
        assert_eq!(grade_frame(10_450, reference, true, true), 1);
        assert_eq!(grade_frame(0, reference, false, true), 1);
    }

    // (7.55, word `0x778a00`)
    #[test]
    fn grade_plate_uses_the_wrapped_reference_below_26() {
        // At 26 the split is zero and the reference is 5 200 (200/5 200
        // is below the 0.30 band -> frame 2); below 26 the subtraction
        // wraps unsigned, so the low score still takes frame 2.
        let score = Score {
            points: 200,
            ..Score::default()
        };
        assert_eq!(score.grade_frame(26), Some(2));
        assert_eq!(score.grade_frame(25), Some(2));
        assert_eq!(score.grade_frame(0), Some(2));
    }

    // (7.55, word `0x77ee5c`)
    #[test]
    fn combo_at_top_arms_only_one_under_the_word() {
        // Promotion arm `0x77ee5c == 0x778a00 - 1` (dossier
        // `ev_615e034c…`): word 51 arms at combo 50 only.
        let armed = Score {
            max_combo: 50,
            ..Score::default()
        };
        assert!(armed.is_combo_at_top(51));
        let short = Score {
            max_combo: 49,
            ..Score::default()
        };
        assert!(!short.is_combo_at_top(51));
    }

    // (7.55, word `0x77ee60`)
    #[test]
    fn grade_mapping_selects_the_pinned_frame_at_band_boundaries() {
        // Synthetic boundary sweep: the note word 51 pins the
        // reference at 10_450, so each point total below sits exactly
        // on a truncated band edge (3134/5225/7314/8360/9405/9927) —
        // frames 2..6 climb the chooser ladder, combo 50 (word − 1)
        // promotes every top band to 7, the exact max gives 8, and
        // an over-max total clamps to 8 through the setter rule.
        let cases = [
            (3_133, Some(2)),
            (3_134, Some(3)),
            (5_225, Some(4)),
            (7_314, Some(5)),
            (8_360, Some(6)),
            (9_405, Some(6)),
            (9_927, Some(6)),
            (10_449, Some(6)),
            (10_450, Some(8)),
            (10_451, Some(8)),
        ];
        for (points, frame) in cases {
            let score = Score {
                points,
                ..Score::default()
            };
            assert_eq!(score.grade_frame(51), frame, "{points} points");
        }
        let combo_top = Score {
            points: 9_928,
            max_combo: 50,
            ..Score::default()
        };
        assert_eq!(combo_top.grade_frame(51), Some(7));
        let combo_low_band = Score {
            points: 8_360,
            max_combo: 50,
            ..Score::default()
        };
        assert_eq!(combo_low_band.grade_frame(51), Some(7));
        // A zero life word takes the dead arm (frame 1) even at max.
        let dead = Score {
            points: 10_450,
            life: LifeBar {
                life: 0,
                deltas: LifeDeltas::EASY,
            },
            ..Score::default()
        };
        assert_eq!(dead.grade_frame(51), Some(1));
        // Below-26 words wrap unsigned; 26 returns the 5 200 base; both
        // land under the lowest band, so the frame is 2.
        assert_eq!(combo_top.grade_frame(0), Some(2));
        assert_eq!(Score::default().grade_frame(26), Some(2));
    }

    // (7.55, word `0x396e`)
    #[test]
    fn score_at_exact_jam_levels_adds_the_pinned_bases() {
        // Scorer `FUN_00570510` (file `0x170510`; decompile
        // `ev_683e20901dfffe0b9e8ecfd49679b25a29d84e913c22f5cbf50c240215c29d2c`):
        // the score adder reads the jam level word at game `+0x396e`
        // and adds X×10+200 for Cool, X×5+100 for Good, before the
        // jam feed can grant the next level.
        for (level, cool_points, good_points) in [
            (0u32, 200u64, 100u64),
            (1, 210, 105),
            (7, 270, 135),
            (399, 4_190, 2_095),
        ] {
            let preset = || Score {
                jam: JamState {
                    level,
                    progress: u64::from(level) * JAM_PROGRESS_PER_LEVEL,
                    max_level: level,
                },
                ..Score::default()
            };
            let mut cool_score = preset();
            cool_score.apply(Judgement::Cool);
            assert_eq!(cool_score.points, cool_points, "cool at jam {level}");
            let mut good_score = preset();
            good_score.apply(Judgement::Good);
            assert_eq!(good_score.points, good_points, "good at jam {level}");
        }
    }

    // (7.55, word `0x396c`)
    #[test]
    fn granting_note_scores_at_the_pre_feed_level() {
        // Progress sitting exactly on the level-0 threshold (50,
        // table `FUN_00570260` file `0x170260`): the strict-greater
        // grant has not fired, so the granting Cool still scores at
        // X=0; only the next Cool reads the granted level.
        let mut score = Score {
            jam: JamState {
                level: 0,
                progress: 50,
                max_level: 0,
            },
            ..Score::default()
        };
        score.apply(Judgement::Cool);
        assert_eq!(score.points, 200);
        assert_eq!((score.jam.level(), score.jam.progress()), (1, 52));
        score.apply(Judgement::Cool);
        assert_eq!(score.points, 410);
    }

    // (7.55, word `0x396e`)
    #[test]
    fn bad_resets_the_jam_level_word_and_pill_saved_bad_feeds_it() {
        // Bad tail of the scorer (file `0x170936` region): progress
        // and level clear to 0 after the maxJam snapshot; a
        // pill-saved Bad instead runs the Cool branch verbatim and
        // feeds like a Cool at the current level.
        let preset = || Score {
            jam: JamState {
                level: 7,
                progress: 350,
                max_level: 7,
            },
            ..Score::default()
        };
        let mut broken = preset();
        broken.apply(Judgement::Bad);
        assert_eq!(broken.points, 4);
        assert_eq!(
            (
                broken.jam.level(),
                broken.jam.progress(),
                broken.jam.max_level()
            ),
            (0, 0, 7)
        );
        let mut saved = preset();
        let mut pills = PillStock::new(1);
        saved.apply_rated(Judgement::Bad, &mut pills);
        assert_eq!(saved.points, 270);
        assert_eq!(pills.count(), 0);
        assert_eq!((saved.jam.level(), saved.jam.progress()), (7, 352));
    }

    #[test]
    fn grade_numerator_is_the_live_total_behind_the_snapshot() {
        // The global 0x77ee60 only ever reads (files
        // 0xc3928/0xc3afd/0xdda20/0xe9f78/0xea369); the exe accumulates
        // per judgement in game +0x3980 and snapshots once at song end.
        // The model keeps that live total as points.
        let mut score = Score::default();
        score.apply(Judgement::Cool);
        score.apply(Judgement::Cool);
        assert_eq!(score.grade_numerator(), score.points);
        assert!(score.grade_numerator() < grade_max_reference(51));
    }

    #[test]
    fn score_freezes_once_life_hits_zero() {
        let mut score = Score::default();
        for _ in 0..20 {
            score.apply(Judgement::Miss);
        }
        assert!(score.life.is_dead());
        let frozen = (score.points, score.combo, score.counts);
        score.apply(Judgement::Cool);
        score.apply(Judgement::Miss);
        assert_eq!((score.points, score.combo, score.counts), frozen);
    }

    #[test]
    fn killing_miss_still_applies_its_accounting() {
        let mut score = Score::default();
        for _ in 0..19 {
            score.apply(Judgement::Miss);
        }
        assert_eq!(score.life.life(), 50);
        let misses = score.counts[3];
        score.apply(Judgement::Miss);
        assert_eq!(score.life.life(), 0);
        assert_eq!(score.counts[3], misses + 1);
    }

    #[test]
    fn rated_pill_saved_bad_takes_the_cool_life_delta() {
        let mut score = Score::default();
        let mut pills = PillStock::new(1);
        for _ in 0..18 {
            score.apply_rated(Judgement::Miss, &mut pills);
        }
        assert_eq!(score.life.life(), 100);
        score.apply_rated(Judgement::Cool, &mut pills);
        assert_eq!((score.life.life(), score.combo), (103, 1));
        score.apply_rated(Judgement::Bad, &mut pills);
        assert_eq!(pills.count(), 0);
        assert_eq!((score.life.life(), score.combo), (106, 1));
        assert_eq!(score.counts, [1, 0, 1, 18]);
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn first_insert_becomes_the_end_marker_and_stays_pinned() {
        // Loader parity (fourth trace): chart order 4000/8000/12000
        // inserts ascending; the earliest note takes *(header+4) and
        // later inserts stack in front of it, so the walk visits 8000
        // and 12000 in ascending order and ends at 4000 — a real note,
        // not a terminator record.
        let mut lane = LaneNoteList::new();
        lane.insert_before_end_marker(4_000);
        assert_eq!(lane.end_marker_record(), Some(4_000));
        lane.insert_before_end_marker(8_000);
        lane.insert_before_end_marker(12_000);
        assert_eq!(lane.end_marker_record(), Some(4_000));
        assert_eq!(lane.walk().collect::<Vec<_>>(), [8_000, 12_000]);
    }

    #[test]
    fn walk_ends_at_the_end_marker_without_ever_reading_it() {
        // The refusal runs before the dereference (files
        // 0x178dd6–0x178de6): once the cursor lands on the
        // first-inserted note, next() yields None and that record's
        // value never comes out. The model never sorts: each insert
        // lands immediately before the end marker, so the walked order
        // is insertion order minus the first insert (the loader's
        // ascending chart order is what makes it ascending in time).
        let mut lane = LaneNoteList::new();
        lane.insert_before_end_marker(9_000);
        lane.insert_before_end_marker(3_000);
        lane.insert_before_end_marker(6_000);
        let mut walk = lane.walk();
        assert_eq!(walk.next(), Some(3_000));
        assert_eq!(walk.next(), Some(6_000));
        assert_eq!(walk.next(), None);
        assert_eq!(walk.next(), None);
        assert_eq!(lane.end_marker_record(), Some(9_000));
    }

    #[test]
    fn single_note_lane_sits_only_in_the_refused_end_marker_slot() {
        // A one-note lane: the sole record is the bound slot itself, so
        // a candidate walk visits nothing rather than reading it.
        let mut lane = LaneNoteList::new();
        lane.insert_before_end_marker(2_000);
        assert_eq!(lane.end_marker_record(), Some(2_000));
        assert_eq!(lane.walk().next(), None);
    }

    #[test]
    fn empty_lane_refuses_the_walk_at_the_seed() {
        // Empty exe list: *(header+4) is the sentinel itself, so the
        // seed cursor already sits on the end marker and reads nothing.
        let lane = LaneNoteList::new();
        assert_eq!(lane.end_marker_record(), None);
        assert_eq!(lane.walk().next(), None);
    }

    // FUN_00570510 (file 0x170510, REA ev_966d5800a4d21d559bad88f8ac27ceb430b236a5c27f6bf7cd98c3a947e25d8f):
    // score constants 200+10*X / 100+5*X / +4 / -10; combo continues on
    // Cool/Good (tier 4/3), resets on Bad/Miss (tier 2/1); jam feeds
    // Cool +2 / Good +1 and resets on Bad/Miss.
    #[test]
    fn scripted_tiers_yield_exe_score_combo_jam() {
        let mut score = Score::default();
        score.apply_rated(Judgement::Cool, &mut PillStock::default());
        assert_eq!(score.points, 200);
        assert_eq!(score.combo, 1);
        assert_eq!(score.jam.progress(), 2);
        score.apply_rated(Judgement::Good, &mut PillStock::default());
        assert_eq!(score.points, 300);
        assert_eq!(score.combo, 2);
        assert_eq!(score.jam.progress(), 3);
        score.apply_rated(Judgement::Bad, &mut PillStock::default());
        assert_eq!(score.points, 304);
        assert_eq!(score.combo, 0);
        assert_eq!(score.jam.progress(), 0);
        score.apply_rated(Judgement::Miss, &mut PillStock::default());
        assert_eq!(score.points, 294);
        assert_eq!(score.combo, 0);
        assert_eq!(score.counts, [1, 1, 1, 1]);
    }

    // FUN_00576540 (file 0x176540): 15 consecutive Cools mint one pill
    // (CoolStreak GRANT_AFTER = 14); max 5.
    // Pin the per-tier jam feed and pill threshold constants.
    #[test]
    fn jam_and_pill_thresholds_pinned() {
        assert_eq!(JAM_PROGRESS_PER_COOL, 2);
        assert_eq!(JAM_PROGRESS_PER_GOOD, 1);
        assert_eq!(JAM_PROGRESS_PER_LEVEL, 50);
        assert_eq!(CoolStreak::GRANT_AFTER, 14);
        assert_eq!(MAX_PILLS, 5);
    }

    #[test]
    fn fifteen_cools_mint_one_pill_end_to_end() {
        let mut pills = PillStock::default();
        let mut streak = CoolStreak::default();
        for _ in 0..15 {
            streak.note(Judgement::Cool, &mut pills);
        }
        assert_eq!(pills.count(), 1);
        assert_eq!(MAX_PILLS, 5);
    }

    // FUN_00570510 (file 0x170510): Miss applies -10 to the score word
    // (+0x3980) only when that word is >= 11; otherwise it zeroes it.
    // +0x3980 is the accumulated score (points), not a miss/counter, so
    // the floor-at-zero is exactly saturating_sub(10).
    #[test]
    fn miss_penalty_floors_at_zero_below_eleven_points() {
        let mut score = Score::default();
        score.apply(Judgement::Miss);
        assert_eq!(score.points, 0, "0 points -> 0");
        score.points = 5;
        score.apply(Judgement::Miss);
        assert_eq!(score.points, 0, "5 points -> 0");
        score.points = 10;
        score.apply(Judgement::Miss);
        assert_eq!(score.points, 0, "10 points -> 0");
        score.points = 11;
        score.apply(Judgement::Miss);
        assert_eq!(score.points, 1, "11 points -> 1");
    }
}
