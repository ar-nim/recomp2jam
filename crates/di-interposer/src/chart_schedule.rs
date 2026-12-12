//! Compile a decoded OJN level chart into a note-head schedule.
//!
//! The schedule text is the existing `<song_ms>:<dik>[,<dik>...]`
//! format [`parse_schedule`](super::parse_schedule) consumes, so the
//! rig drive can stamp it on the first-4014 cue exactly like the
//! blind rotation feed. Onsets come from the repo's own readers:
//! event ticks from `o2jam-file`, milliseconds from
//! `o2jam-game`'s [`TempoMap::ms_at_tick`]. The inverse
//! [`TempoMap::tick_at_ms`] round-trip is pinned in tests so a
//! tempo-map regression cannot silently shift the schedule.

use std::collections::BTreeMap;

use o2jam_game::LevelChart;

use super::KeyGroup;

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
        .map(|(time_ms, diks)| KeyGroup { time_ms, diks })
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
        for (index, dik) in group.diks.iter().enumerate() {
            if index > 0 {
                text.push(',');
            }
            text.push_str(&format!("{dik:02x}"));
        }
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use o2jam_file::OjnEvent;
    use o2jam_game::{build_level_chart, LevelChart};

    use super::{groups_from_chart, schedule_text_from_chart, LANE_DIKS};
    use crate::{parse_schedule, KeyGroup};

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
                    diks: vec![LANE_DIKS[0]],
                },
                KeyGroup {
                    time_ms: 2400,
                    diks: vec![LANE_DIKS[5], LANE_DIKS[6]],
                },
                KeyGroup {
                    time_ms: 3000,
                    diks: vec![LANE_DIKS[5]],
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
                diks: vec![LANE_DIKS[5], LANE_DIKS[6]],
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

    #[test]
    fn schedule_text_round_trips_through_parse_schedule() {
        let chart = synthetic_147_like_chart();

        let text = schedule_text_from_chart(&chart, 0, 10_000);
        let parsed = parse_schedule(&text).expect("generated schedule must parse");

        assert_eq!(text, "0:1f\n2400:25,26\n3000:25\n");
        assert_eq!(parsed.groups, groups_from_chart(&chart, 0, 10_000));
    }
}
