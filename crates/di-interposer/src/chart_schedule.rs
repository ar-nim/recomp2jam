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

    #[test]
    fn schedule_text_round_trips_through_parse_schedule() {
        let chart = synthetic_147_like_chart();

        let text = schedule_text_from_chart(&chart, 0, 10_000);
        let parsed = parse_schedule(&text).expect("generated schedule must parse");

        assert_eq!(text, "0:1f\n2400:25,26\n3000:25\n");
        assert_eq!(parsed.groups, groups_from_chart(&chart, 0, 10_000));
    }
}
