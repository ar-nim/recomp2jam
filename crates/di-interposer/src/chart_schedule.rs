//! Compile a decoded OJN level chart into a note-head schedule.
//!
//! The schedule text is the `<song_ms>:<dik>[@<hold_ms>][,...]`
//! format [`parse_schedule`](super::parse_schedule) consumes, so the
//! rig drive can stamp it on the first-4014 cue exactly like the
//! blind rotation feed. Onsets come from the repo's own readers:
//! event ticks from `o2jam-file`, milliseconds from
//! `o2jam-game`'s [`TempoMap::ms_at_tick`]. The inverse
//! [`TempoMap::tick_at_ms`] round-trip is pinned in tests so a
//! tempo-map regression cannot silently shift the schedule.
//!
//! Long notes pair positionally, as the exe latches them: a record
//! whose payload marks a hold head ([`HoldSpan::marks_hold_head`])
//! pairs with the next record on the same lane when that record
//! marks the paired tail ([`HoldSpan::marks_hold_tail`]). The head
//! stroke then carries the head-to-tail span as its explicit hold
//! and the tail record gets no stroke of its own — its judgement
//! rides the release at the tail onset. An unpaired head stays a
//! tap. [`groups_from_chart`] keeps the legacy all-taps shape.

use std::collections::BTreeMap;

use o2jam_game::{HoldSpan, LevelChart, TimedHit};

use super::{KeyGroup, KeyStroke};

/// One chart long note: a hold head and its paired tail on one lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChartHold {
    /// Lane 0..=6.
    pub lane: u8,
    /// Head onset in song milliseconds.
    pub head_ms: u64,
    /// Tail record time in song milliseconds.
    pub tail_ms: u64,
}

/// Rebuild the full payload word the exe judge tests from a chart
/// hit's `(flags << 16) | (sample_id + 1)` encoding.
fn payload_of(hit: &TimedHit) -> u32 {
    (u32::from(hit.flags) << 16) | hit.sample_id.saturating_add(1)
}

/// One lane stroke before grouping: a tap, or a hold head carrying
/// its head-to-tail span.
struct LaneStroke {
    lane: u8,
    ms: u64,
    stroke: KeyStroke,
}

/// Per-lane strokes in chart order, pairing each hold head with the
/// next same-lane record when it marks the paired tail. The tail
/// record is consumed (no stroke of its own); every other record
/// is a tap.
fn strokes_from_chart(chart: &LevelChart) -> Vec<LaneStroke> {
    let mut strokes = Vec::new();
    for lane in 0..LANE_COUNT {
        let lane_hits: Vec<&TimedHit> = chart.hits.iter().filter(|hit| hit.lane == lane).collect();
        let mut index = 0;
        while index < lane_hits.len() {
            let hit = lane_hits[index];
            let ms = chart.tempo.ms_at_tick(hit.tick);
            let Some(&dik) = LANE_DIKS.get(usize::from(lane)) else {
                break;
            };
            let paired_tail_ms = lane_hits
                .get(index + 1)
                .filter(|next| {
                    HoldSpan::marks_hold_head(payload_of(hit))
                        && HoldSpan::marks_hold_tail(payload_of(next))
                })
                .map(|next| chart.tempo.ms_at_tick(next.tick))
                .filter(|&tail_ms| tail_ms > ms);
            match paired_tail_ms {
                Some(tail_ms) => {
                    strokes.push(LaneStroke {
                        lane,
                        ms,
                        stroke: KeyStroke::held(dik, tail_ms - ms),
                    });
                    index += 2;
                }
                None => {
                    strokes.push(LaneStroke {
                        lane,
                        ms,
                        stroke: KeyStroke::tap(dik),
                    });
                    index += 1;
                }
            }
        }
    }
    strokes
}

/// Playable lane count (`kind - 2` for kinds 2..=8).
const LANE_COUNT: u8 = 7;

/// The chart's long-note spans, paired positionally per lane (see
/// the module note), ordered by head onset then lane.
#[must_use]
pub fn hold_spans_from_chart(chart: &LevelChart) -> Vec<ChartHold> {
    let mut spans: Vec<ChartHold> = strokes_from_chart(chart)
        .into_iter()
        .filter_map(|lane_stroke| {
            lane_stroke.stroke.hold_ms.map(|hold_ms| ChartHold {
                lane: lane_stroke.lane,
                head_ms: lane_stroke.ms,
                tail_ms: lane_stroke.ms + hold_ms,
            })
        })
        .collect();
    spans.sort_by_key(|span| (span.head_ms, span.lane));
    spans
}

/// DirectInput keyboard codes for lanes 0..=6, the pinned runtime
/// key table (claims B37; the raw-DIK poster `FUN_00544b50`, file
/// `0x144b50`, scans this table in the exe).
pub const LANE_DIKS: [u8; 7] = [0x1f, 0x20, 0x21, 0x39, 0x24, 0x25, 0x26];

/// One schedule group per chart onset (all lanes struck at the same
/// millisecond share a group), restricted to the inclusive
/// `[start_ms, end_ms]` window. A repeated head on one lane at one
/// millisecond collapses to a single DIK, because the schedule
/// format (and the exe's edge-triggered poster) cannot press the
/// same key twice at one instant.
#[must_use]
pub fn groups_from_chart(chart: &LevelChart, start_ms: u64, end_ms: u64) -> Vec<KeyGroup> {
    let mut by_ms: BTreeMap<u64, Vec<u8>> = BTreeMap::new();
    for hit in &chart.hits {
        let ms = chart.tempo.ms_at_tick(hit.tick);
        if !(start_ms..=end_ms).contains(&ms) {
            continue;
        }
        let Some(&dik) = LANE_DIKS.get(usize::from(hit.lane)) else {
            continue;
        };
        let diks = by_ms.entry(ms).or_default();
        if !diks.contains(&dik) {
            diks.push(dik);
        }
    }
    by_ms
        .into_iter()
        .map(|(time_ms, diks)| KeyGroup {
            time_ms,
            strokes: diks.into_iter().map(KeyStroke::tap).collect(),
        })
        .collect()
}

/// One schedule group per chart stroke with long-note heads held to
/// their paired tails, restricted to the inclusive `[start_ms,
/// end_ms]` window on the stroke onset. Pairing is derived from the
/// full chart; a head inside the window keeps its full span even
/// when the tail falls past `end_ms`. A repeated DIK at one
/// millisecond collapses to the first stroke, as in
/// [`groups_from_chart`].
#[must_use]
pub fn groups_with_holds_from_chart(
    chart: &LevelChart,
    start_ms: u64,
    end_ms: u64,
) -> Vec<KeyGroup> {
    let mut strokes = strokes_from_chart(chart);
    strokes.sort_by_key(|lane_stroke| (lane_stroke.ms, lane_stroke.lane));
    let mut by_ms: BTreeMap<u64, Vec<KeyStroke>> = BTreeMap::new();
    for lane_stroke in strokes {
        if !(start_ms..=end_ms).contains(&lane_stroke.ms) {
            continue;
        }
        let group = by_ms.entry(lane_stroke.ms).or_default();
        if !group
            .iter()
            .any(|stroke| stroke.dik == lane_stroke.stroke.dik)
        {
            group.push(lane_stroke.stroke);
        }
    }
    by_ms
        .into_iter()
        .map(|(time_ms, strokes)| KeyGroup { time_ms, strokes })
        .collect()
}

/// The schedule text for [`groups_from_chart`]: one
/// `<song_ms>:<dik>[,<dik>...]` line per group, DIKs in hex as
/// [`parse_schedule`](super::parse_schedule) reads them.
#[must_use]
pub fn schedule_text_from_chart(chart: &LevelChart, start_ms: u64, end_ms: u64) -> String {
    let mut text = String::new();
    for group in groups_from_chart(chart, start_ms, end_ms) {
        text.push_str(&group.time_ms.to_string());
        text.push(':');
        for (index, dik) in group.diks().iter().enumerate() {
            if index > 0 {
                text.push(',');
            }
            text.push_str(&format!("{dik:02x}"));
        }
        text.push('\n');
    }
    text
}

/// The duration-aware schedule text for
/// [`groups_with_holds_from_chart`]: a hold head renders as
/// `<dik>@<span_ms>`, a tap as a bare `<dik>`.
#[must_use]
pub fn schedule_text_with_holds_from_chart(
    chart: &LevelChart,
    start_ms: u64,
    end_ms: u64,
) -> String {
    let mut text = String::new();
    for group in groups_with_holds_from_chart(chart, start_ms, end_ms) {
        text.push_str(&group.time_ms.to_string());
        text.push(':');
        for (index, stroke) in group.strokes.iter().enumerate() {
            if index > 0 {
                text.push(',');
            }
            text.push_str(&format!("{:02x}", stroke.dik));
            if let Some(hold_ms) = stroke.hold_ms {
                text.push_str(&format!("@{hold_ms}"));
            }
        }
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use o2jam_file::OjnEvent;
    use o2jam_game::{build_level_chart, LevelChart};

    use super::{
        groups_from_chart, groups_with_holds_from_chart, hold_spans_from_chart,
        schedule_text_from_chart, schedule_text_with_holds_from_chart, ChartHold, LANE_DIKS,
    };
    use crate::{parse_schedule, KeyGroup, KeyStroke};

    /// Synthetic two-measure level at 100 BPM (one measure = 2400 ms):
    /// a lane-0 head at tick 0, lane-5 heads at measure 1 subs 0/1
    /// of 4 (ticks 192/240 -> 2400/3000 ms), and a lane-6 head
    /// sharing the 2400 ms onset.
    fn synthetic_147_like_chart() -> LevelChart {
        let events = vec![
            OjnEvent {
                measure: 0,
                kind: 2,
                values: vec![1, 0, 0, 0],
            },
            OjnEvent {
                measure: 1,
                kind: 7,
                values: vec![14, 14, 0, 0],
            },
            OjnEvent {
                measure: 1,
                kind: 8,
                values: vec![3, 0, 0, 0],
            },
        ];
        build_level_chart(100.0, &events)
    }

    /// CONFIRMED for lane DIKs and measure/tick onset ms; ms-bucketing is our adapter.
    /// `LANE_DIKS` `[1f,20,21,39,24,25,26]` are `KEY_1..KEY_7` defaults in `FUN_00543290`
    /// (VA `0x543290`, file `0x143290`); `FUN_00571d60` uses 192 (`0xc0`) ticks per measure,
    /// `240000/BPM` per measure and f32 `240000/(bpm*192)` steps floored via `OR 0xc00`
    /// (file `0x171d60`/`0x1722a8`, ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30,
    /// ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97,
    /// ev_bbb15496d8b7998bb34190e920de87205cc06a13722c73d0312dd5441b2560ae). Lane index
    /// `kind - 2` for kinds `2..=8` is `o2jam_file::ojn_lane_of_kind`. Lane 5 kind 7 -> DIK `0x25`.
    /// Live chain: `di-chart-schedule` `main` (src/bin/di-chart-schedule.rs) -> `groups_from_chart`.
    #[test]
    fn groups_land_on_exact_tempo_map_ms_with_lane_diks() {
        let chart = synthetic_147_like_chart();

        let groups = groups_from_chart(&chart, 0, 10_000);

        assert_eq!(
            groups,
            vec![
                KeyGroup {
                    time_ms: 0,
                    strokes: vec![KeyStroke::tap(LANE_DIKS[0])],
                },
                KeyGroup {
                    time_ms: 2400,
                    strokes: vec![KeyStroke::tap(LANE_DIKS[5]), KeyStroke::tap(LANE_DIKS[6]),],
                },
                KeyGroup {
                    time_ms: 3000,
                    strokes: vec![KeyStroke::tap(LANE_DIKS[5])],
                },
            ]
        );
        // Lane 5 is kind 7 (the slot-13 triple's lane): DIK 0x25.
        assert_eq!(LANE_DIKS[5], 0x25);
    }

    /// OPEN DEVIATION (inclusive window filter of our schedule generator, not an exe rule).
    /// Tempo conversion uses the exe's 192-tick / `240000/BPM` f32 accumulation (`FUN_00571d60`,
    /// file `0x171d60`, ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97),
    /// but `[start_ms, end_ms]` selection is the `di-chart-schedule` `--start-ms`/`--end-ms`
    /// CLI contract, not a constant in `OTwo.exe` (sha256 `83a04541…72c823b`, 7.55).
    /// Live chain: `di-chart-schedule` `main` (src/bin/di-chart-schedule.rs, clap `--start-ms`/`--end-ms`)
    /// -> `groups_from_chart`; seam: pure range filter on computed stroke ms.
    /// next evidence step: run `di-chart-schedule --start-ms 2400 --end-ms 2400` on a synthetic
    /// `.ojn` CLI fixture to pin the clap-to-group wiring end-to-end (#916).
    #[test]
    fn window_keeps_only_inclusive_bounds() {
        let chart = synthetic_147_like_chart();

        let groups = groups_from_chart(&chart, 2400, 2400);

        assert_eq!(
            groups,
            vec![KeyGroup {
                time_ms: 2400,
                strokes: vec![KeyStroke::tap(LANE_DIKS[5]), KeyStroke::tap(LANE_DIKS[6]),],
            }]
        );
    }

    /// CONFIRMED at exact onsets (0, 192, 240 ticks -> 0, 2400, 3000 ms at 100 BPM).
    /// Exe `FUN_00571d60` (VA `0x571d60`, file `0x171d60`) accumulates measure bases
    /// `240000.0/BPM` and per-tick `f32` steps `240000.0/(bpm*192.0)`, flooring with `OR 0xc00`
    /// and `FISTP` (sites VA `0x57211b`/`0x5722a8`/`0x57230b`, file `0x17211b` etc.)
    /// (ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97,
    /// ev_bbb15496d8b7998bb34190e920de87205cc06a13722c73d0312dd5441b2560ae). `tick_at_ms` is
    /// our Rust inverse (the exe scrolls in tick space); this pins round-trip at exact onsets.
    /// seam: pure tempo-map math with exe-derived step constants.
    #[test]
    fn tick_at_ms_inverts_every_emitted_onset() {
        let chart = synthetic_147_like_chart();

        for hit in &chart.hits {
            let ms = chart.tempo.ms_at_tick(hit.tick);
            assert_eq!(
                chart.tempo.tick_at_ms(ms),
                hit.tick,
                "tick {} at {} ms must round-trip through tick_at_ms",
                hit.tick,
                ms,
            );
        }
    }

    /// Synthetic long-note chart at 100 BPM (600 ms per 4-sub slot):
    /// a lane-6 head (flags 0x0200) at 0 ms paired with its tail
    /// (flags 0x0300) at 1200 ms, a lane-1 head whose next same-lane
    /// record is a plain tap at 600 ms (unpaired), and a lane-0 tap
    /// at 0 ms.
    fn synthetic_hold_chart() -> LevelChart {
        let head = (0x0200_u32 << 16) | 1;
        let tail = (0x0300_u32 << 16) | 1;
        let events = vec![
            OjnEvent {
                measure: 0,
                kind: 2,
                values: vec![1, 0, 0, 0],
            },
            OjnEvent {
                measure: 0,
                kind: 3,
                values: vec![head | 1, 2, 0, 0],
            },
            OjnEvent {
                measure: 0,
                kind: 8,
                values: vec![head, 0, tail, 0],
            },
        ];
        build_level_chart(100.0, &events)
    }

    /// CONFIRMED for head/tail payload bits and 0..1200 ms span (100 BPM, 48 ticks = 600 ms).
    /// Head `0x0200_0001` sets bit 25 with bit 24 clear: exe head test `(p & 0x3000000) == 0x2000000`
    /// at VA `0x5760ff` (`FUN_00575fa0`, file `0x1760ff`); tail `0x0300_0001` sets bit 24
    /// (`0x1000000`), the tail marker tested in `FUN_005772f0`/`FUN_00576540` (file `0x1774b4` /
    /// keyup tail arm near file `0x176c3b`) (ev_4f694453e94287bfe1df9d5b2073edda5c46f74c6947940b94b3bcebf5b57771,
    /// ev_96ed83352c49cfa06f2c6fa6ad1e6a29c65efdcb28bd5fc3a61444f60e34a353,
    /// ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97). The lane-1 head
    /// whose next same-lane record is a tap stays unpaired.
    /// Live chain: `di-chart-schedule` `main` -> `hold_spans_from_chart` (and `--holds` path).
    #[test]
    fn hold_head_pairs_with_next_same_lane_tail_record() {
        let chart = synthetic_hold_chart();

        assert_eq!(
            hold_spans_from_chart(&chart),
            vec![ChartHold {
                lane: 6,
                head_ms: 0,
                tail_ms: 1200,
            }]
        );
    }

    /// CONFIRMED that hold heads hold to tail onset and tails get no second press; group
    /// sort order `(ms, lane)` is our adapter's deterministic order.
    /// Exe mode-0 keydown candidate walk in `FUN_00576540` (VA `0x576540`, file `0x176540`)
    /// skips bit-24 (`0x1000000`) records, while the keyup branch (`local_a == 1`) tiers bit-24
    /// tail records on release within `<7/<0x13/<0x1a` ms (ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97);
    /// head mask `(p & 0x3000000) == 0x2000000` also in `FUN_00575fa0` (file `0x1760ff`,
    /// ev_4f694453e94287bfe1df9d5b2073edda5c46f74c6947940b94b3bcebf5b57771). So a player holds
    /// head to tail and never presses again at tail onset; the unpaired lane-1 head is a tap.
    /// Live chain: `di-chart-schedule` `main` -> `--holds` -> `schedule_text_with_holds_from_chart`
    /// -> `groups_with_holds_from_chart`.
    #[test]
    fn hold_groups_hold_the_head_and_consume_the_tail_record() {
        let chart = synthetic_hold_chart();

        let groups = groups_with_holds_from_chart(&chart, 0, 10_000);

        // Lane-6 tail at 1200 ms has no group of its own; the
        // unpaired lane-1 head stays a tap at 0 ms and 600 ms.
        assert_eq!(
            groups,
            vec![
                KeyGroup {
                    time_ms: 0,
                    strokes: vec![
                        KeyStroke::tap(LANE_DIKS[0]),
                        KeyStroke::tap(LANE_DIKS[1]),
                        KeyStroke::held(LANE_DIKS[6], 1200),
                    ],
                },
                KeyGroup {
                    time_ms: 600,
                    strokes: vec![KeyStroke::tap(LANE_DIKS[1])],
                },
            ]
        );
    }

    /// OPEN DEVIATION (`<ms>:<hex dik>@<ms>` text grammar is our rig tool format, not exe syntax).
    /// Underlying hold span (`1200` ms) and lane DIK `0x26` (`KEY_7` default) trace to the exe:
    /// fresh FUN_00543290 (ev_1757a30bef10ce803ea425f663d5510f8180acf6e7691aa77de0d80c83e1b975)
    /// fixes KEY_7 default 0x26, and FUN_00575fa0 (ev_ed97717dfef6bb4c2e8dca16f56b5020ce75d7916d702776f64798f0bf83ba75)
    /// tests `(payload & 0x3000000) == 0x2000000` for the hold-head arm. The `@`
    /// text syntax is our serializer's contract.
    /// Live chain: `di-chart-schedule` `main` (`--holds`) -> `schedule_text_with_holds_from_chart`
    /// -> schedule text -> `di-interposer` `main` -> `parse_schedule`; seam: text codec round-trip.
    /// Policy note: tool grammar only; next evidence step remains piping
    /// `di-chart-schedule --holds` into `di-interposer` and the C interposer DLL on
    /// a long-note rig pack, checking hold release stamps reach `GetDeviceData`
    /// with tail judgements (registration leg OPEN in `docs/di-interposer.md`, #699, #916).
    #[test]
    fn hold_schedule_text_carries_the_span_and_round_trips() {
        let chart = synthetic_hold_chart();

        let text = schedule_text_with_holds_from_chart(&chart, 0, 10_000);
        let parsed = parse_schedule(&text).expect("generated schedule must parse");

        assert_eq!(text, "0:1f,20,26@1200\n600:20\n");
        assert_eq!(
            parsed.groups,
            groups_with_holds_from_chart(&chart, 0, 10_000)
        );
    }

    /// OPEN DEVIATION (`<ms>:<hex>,<hex>` schedule text syntax is our rig tool grammar).
    /// Fresh FUN_00543290 (ev_1757a30bef10ce803ea425f663d5510f8180acf6e7691aa77de0d80c83e1b975)
    /// fixes the DIK defaults 0x1f/0x25/0x26 and FUN_00571d60 tempo math matches
    /// 0/2400/3000 ms; the text layout is ours.
    /// Live chain: `di-chart-schedule` `main` (default no-`--holds` arm) -> `schedule_text_from_chart`
    /// -> schedule text -> `di-interposer` `main` -> `parse_schedule`; seam: text codec round-trip.
    /// Policy note: tool grammar only; next evidence step remains running
    /// `di-chart-schedule` output through the `di-interposer` binary and checking the
    /// C DLL `feed loaded count=` log equals `2 * total DIKs` on a Wine pack (#699, #916).
    #[test]
    fn schedule_text_round_trips_through_parse_schedule() {
        let chart = synthetic_147_like_chart();

        let text = schedule_text_from_chart(&chart, 0, 10_000);
        let parsed = parse_schedule(&text).expect("generated schedule must parse");

        assert_eq!(text, "0:1f\n2400:25,26\n3000:25\n");
        assert_eq!(parsed.groups, groups_from_chart(&chart, 0, 10_000));
    }
}
