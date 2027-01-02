//! Chart assembly: raw OJN level events become timed lane hits,
//! backing-track notes, and a tempo map.
//!
//! Mapping verified against all 14 shipped 7.55 charts
//! (`docs/file-formats/ojn.md`): kinds 2-8 are lanes (`lane = kind -
//! 2`), kinds 9+ are autoplay/BGM, kinds 0/1 carry `f32` BPM data, and
//! nonzero values store `sample_id + 1` with flags in the high word.
//! Per-note flag semantics (hold/expression) are UNVERIFIED: flags are
//! carried opaquely and every flagged note is emitted as a tap.

use std::collections::BTreeMap;

use o2jam_file::{
    decode_note_value, ojn_lane_of_kind, ojn_sub_position, OjnEvent, OJN_TICKS_PER_MEASURE,
};
use serde::{Deserialize, Serialize};

use super::Lane;

/// Default tick length of one measure (192).
const DEFAULT_MEASURE_TICKS: u64 = OJN_TICKS_PER_MEASURE as u64;

/// One playable hit on a lane, at an absolute song position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimedHit {
    /// Lane 0..=6 (`kind - 2`).
    pub lane: Lane,
    /// Absolute position in 192nds of a measure from song start.
    pub tick: u64,
    /// Key-sound sample id (`value - 1`; UNVERIFIED dangling refs
    /// possible where the `.ojm` pruned a sample).
    pub sample_id: u32,
    /// Raw high word of the note value (hold/expression — UNVERIFIED).
    pub flags: u16,
}

/// One automatically-played backing note (kinds 9+), same encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackingNote {
    /// Absolute position in 192nds of a measure from song start.
    pub tick: u64,
    /// Key-sound sample id (`value - 1`).
    pub sample_id: u32,
    /// Raw high word of the note value (UNVERIFIED).
    pub flags: u16,
}

/// A tempo override starting at an absolute tick.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TempoChange {
    /// Absolute tick (192nds) the BPM applies from.
    pub tick: u64,
    /// New tempo in BPM.
    pub bpm: f32,
}

/// A meter override: tick length of the measure starting at a tick.
///
/// From kind-0 single-float events (e.g. `0.75` -> `round(0.75 * 192 +
/// 0.5) = 144` ticks on o2ma769). The exe uses the value only as the
/// measure's tick length for the next measure's tick base; measure time
/// stays `240000 / BPM`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MeterChange {
    /// Absolute tick of the measure start.
    pub tick: u64,
    /// Tick length of that measure (default 192).
    pub tick_length: u64,
}

/// One entry of the loader's per-measure tuple list (`+0x4f0`).
///
/// `FUN_00571d60` (VA `0x571d60`, fresh decompile
/// `ev_d739eedf3a690f285440a91c44c1ab079f1bdd2f5998b5026a00e1cb55f1ac67`,
/// assembly `ev_c008f77ee08d23644ab39734925f0f0c8f6710717a96cffb048a723b3c3e9c13`)
/// pushes one triple for every measure from measure 0 through the
/// closing entry one measure past the last event record's measure:
/// measure index, whole-ms start, and whole-tick start. Skipped
/// measures are inserted with the default tick step `0xc0` (192).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeasureTick {
    /// Zero-based measure index (the loader's running measure counter).
    pub measure: u32,
    /// Whole-ms start of the measure (loader f32 accumulator truncated).
    pub ms: u64,
    /// Whole-tick start of the measure (loader `local_5bc` accumulator).
    pub tick: u64,
}

/// Song tempo over time: header BPM plus kind-0/1 overrides.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TempoMap {
    /// Header tempo (`f32` at +16).
    pub base_bpm: f32,
    /// BPM overrides in tick order.
    pub changes: Vec<TempoChange>,
    /// Meter overrides in tick order.
    pub meters: Vec<MeterChange>,
    /// Per-measure tuple list built by the chart loader (`FUN_00571d60`,
    /// `+0x4f0`). Parsed charts always carry at least the closing
    /// measure-0 entry; hand-built tempo maps without a parsed chart
    /// leave it empty (the shell's synthetic-chart fallback).
    #[serde(default)]
    pub measure_ticks: Vec<MeasureTick>,
}

impl TempoMap {
    /// Per-measure tuple list `FUN_00571d60` pushes to `+0x4f0`:
    /// measure starts from measure 0 through the closing entry one
    /// measure past `last_measure`, or one measure-0 entry when the
    /// chart carries no event records. Tick starts accumulate the
    /// meter tick length (`0xc0` default); ms starts accumulate the
    /// loader's measure duration (`240000 / BPM`, or the kind-1
    /// tick-fill delta).
    fn build_measure_ticks(&self, last_measure: Option<i32>) -> Vec<MeasureTick> {
        let closing = last_measure
            .and_then(|measure| u32::try_from(measure).ok())
            .map_or(0, |measure| measure.saturating_add(1));
        let mut entries = Vec::new();
        let mut tick = 0u64;
        let mut ms = 0.0f32;
        for measure in 0..=closing {
            entries.push(MeasureTick {
                measure,
                ms: ms.floor() as u64,
                tick,
            });
            if measure == closing {
                break;
            }
            let measure_ticks = self
                .meter_tick_length_at(tick)
                .unwrap_or(DEFAULT_MEASURE_TICKS);
            ms = self.next_measure_base(tick, ms, measure_ticks);
            tick = tick.saturating_add(measure_ticks);
        }
        entries
    }

    /// Tempo active at an absolute tick.
    #[must_use]
    pub fn bpm_at(&self, tick: u64) -> f32 {
        let mut bpm = self.base_bpm;
        for change in &self.changes {
            if change.tick <= tick {
                bpm = change.bpm;
            } else {
                break;
            }
        }
        bpm
    }

    /// Tick length of the measure starting at `tick`, when a kind-0
    /// override sits on that measure start.
    #[must_use]
    pub fn meter_tick_length_at(&self, tick: u64) -> Option<u64> {
        self.meters
            .iter()
            .rev()
            .find(|meter| meter.tick == tick)
            .map(|meter| meter.tick_length)
    }

    /// Per-tick f32 step active at an absolute tick. The exe multiplies
    /// the float BPM by double 192.0 and divides double 240000 by it,
    /// then stores f32 (FLD/FMUL double/FDIVR double/FSTP float,
    /// `0x572219`-`0x57222b`,
    /// ev_c008f77ee08d23644ab39734925f0f0c8f6710717a96cffb048a723b3c3e9c13),
    /// so the product stays exact until the final f32 store.
    fn tick_step(&self, tick: u64) -> f32 {
        (240_000.0f64 / (f64::from(self.bpm_at(tick)) * 192.0f64)) as f32
    }

    /// Exe next-measure base: no tempo event in the measure uses the exact
    /// `240000 / BPM` float; a measure with a kind-1 event uses the f32
    /// accumulated tick-time delta (`local_a5c - local_310`, files
    /// `0x57271b`-`0x572727`, then FADD at `0x572ad1`,
    /// ev_c008f77ee08d23644ab39734925f0f0c8f6710717a96cffb048a723b3c3e9c13).
    fn next_measure_base(&self, measure_start: u64, base: f32, measure_ticks: u64) -> f32 {
        let bpm = self.bpm_at(measure_start);
        let has_tempo_event = self.changes.iter().any(|change| {
            change.tick >= measure_start && change.tick < measure_start + measure_ticks
        });
        if has_tempo_event {
            let mut cur = base;
            // The kind-1 fill runs over the measure's default 192 tick
            // slots (local_d68 starts at 0xc0 before events), updating
            // the step at each slot's change tick. OPEN: a kind-0 event
            // ordered before kind-1 in the same measure would shrink this
            // loop; not modelled.
            for offset in 0..DEFAULT_MEASURE_TICKS {
                cur += self.tick_step(measure_start + offset);
            }
            base + (cur - base)
        } else {
            base + (240_000.0f64 / f64::from(bpm)) as f32
        }
    }

    /// Song time of an absolute tick in whole milliseconds.
    ///
    /// The exe accumulates measure bases and per-tick times in `f32`
    /// (`FADD float`, files `0x5720d6`-`0x572138` and `0x57222b`-
    /// `0x5722d9`) and floors each tick value (floor helper `OR 0xc00`
    /// plus `FISTP`). Measure duration stays `240000 / BPM`; a measure with
    /// a tempo event uses the accumulated tick-time delta. Kind-0 changes
    /// only the measure tick length (`floor(value * 192 + 0.5)`, exact
    /// bit +0.0 -> 1.0 -> 192).
    #[must_use]
    pub fn ms_at_tick(&self, tick: u64) -> u64 {
        let mut base = 0.0f32;
        let mut measure_start = 0u64;
        loop {
            let measure_ticks = self
                .meter_tick_length_at(measure_start)
                .unwrap_or(DEFAULT_MEASURE_TICKS);
            if measure_ticks == 0 {
                // OPEN: a zero tick length (kind-0 -0.0) collapses tick
                // space; the exe still advances measure time. Keep the
                // current base to avoid a non-advancing loop.
                return base.floor() as u64;
            }
            if tick < measure_start + measure_ticks {
                break;
            }
            base = self.next_measure_base(measure_start, base, measure_ticks);
            measure_start += measure_ticks;
        }
        let into_measure = tick - measure_start;
        let mut value = base;
        for offset in 0..into_measure {
            value += self.tick_step(measure_start + offset);
        }
        value.floor() as u64
    }

    /// Absolute tick of a song time in whole milliseconds: the
    /// largest tick whose [`Self::ms_at_tick`] does not pass `ms`.
    /// The exe scrolls notes in tick space (the draw dispatcher's
    /// tick field against this clock, `docs/scroll-map.md`), so the
    /// shell needs the inverse map at paint time. Whole measures
    /// accumulate exactly as in [`Self::ms_at_tick`]; the in-measure
    /// estimate is then walked onto the rounded boundary, so the
    /// pair round-trips by construction.
    #[must_use]
    pub fn tick_at_ms(&self, ms: u64) -> u64 {
        let mut acc_ms = 0.0f32;
        let mut measure_start = 0u64;
        loop {
            let measure_ticks = self
                .meter_tick_length_at(measure_start)
                .unwrap_or(DEFAULT_MEASURE_TICKS);
            if measure_ticks == 0 {
                // OPEN: zero tick length collapses tick space (same guard
                // as `ms_at_tick`).
                return measure_start;
            }
            let next_base = self.next_measure_base(measure_start, acc_ms, measure_ticks);
            if (ms as f32) < next_base {
                break;
            }
            acc_ms = next_base;
            measure_start += measure_ticks;
        }
        let measure_ticks = self
            .meter_tick_length_at(measure_start)
            .unwrap_or(DEFAULT_MEASURE_TICKS);
        let step_ms = 240_000.0f32 / (self.bpm_at(measure_start) * DEFAULT_MEASURE_TICKS as f32);
        let into_measure = if step_ms > 0.0 {
            (((ms as f32 - acc_ms) / step_ms).floor() as u64).min(measure_ticks.saturating_sub(1))
        } else {
            0
        };
        let mut tick = measure_start + into_measure;
        while tick > 0 && self.ms_at_tick(tick) > ms {
            tick -= 1;
        }
        while self.ms_at_tick(tick + 1) <= ms {
            tick += 1;
        }
        tick
    }

    /// Fractional position inside the tick containing `ms`, in
    /// `0.0..1.0`: the in-tick remainder between the whole-tick
    /// boundaries [`Self::ms_at_tick`] assigns. The draw
    /// dispatcher's refresh arm (`FUN_0056e170` case 8, file
    /// `0x16e170`, ev_5c32b60485039c86f5b22c8af760619c38882772382bed526a1d4601aa859c40)
    /// derives its per-lane height word from exactly this
    /// remainder of the float song clock, so the shell needs the
    /// fraction, not only the whole tick. A zero-width tick
    /// (degenerate tempo) reads as fraction 0.
    #[must_use]
    pub fn tick_fraction_at_ms(&self, ms: u64) -> f64 {
        let tick = self.tick_at_ms(ms);
        let start = self.ms_at_tick(tick);
        let step = self.ms_at_tick(tick + 1).saturating_sub(start);
        if step == 0 {
            return 0.0;
        }
        let frac = (ms.saturating_sub(start)) as f64 / step as f64;
        frac.clamp(0.0, 1.0)
    }
}

/// One difficulty level as timed notes: playable hits, backing notes,
/// and the tempo map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelChart {
    /// Playable lane hits, sorted by tick.
    pub hits: Vec<TimedHit>,
    /// Autoplay/backing notes (kinds 9+), sorted by tick.
    pub backing: Vec<BackingNote>,
    /// Tempo/meter map for tick-to-time conversion.
    pub tempo: TempoMap,
}

impl LevelChart {
    /// Playable hit count (mirrors header +40/+44/+48 on real charts).
    #[must_use]
    pub fn hit_count(&self) -> usize {
        self.hits.len()
    }

    /// Total note count incl. backing (mirrors header +28/+32/+36).
    #[must_use]
    pub fn total_count(&self) -> usize {
        self.hits.len() + self.backing.len()
    }

    /// Playable onsets as `(lane, ms, sample_id)` for autoplay parity.
    #[must_use]
    pub fn hit_onsets_ms(&self) -> Vec<(Lane, u64, u32)> {
        self.hits
            .iter()
            .map(|hit| (hit.lane, self.tempo.ms_at_tick(hit.tick), hit.sample_id))
            .collect()
    }

    /// Playable onsets with their raw flag words: `(lane, ms,
    /// sample_id, flags)`. The strike path (`FUN_005703f0`, file
    /// `0x1703f0`) derives the played slot, the pan step, the volume
    /// step, and the tail gate from the full payload word, so the
    /// live song path carries `flags` (the payload high word) beside
    /// the sample id (`docs/audio-playing-cues-statics.md`).
    #[must_use]
    pub fn hit_onsets_with_flags_ms(&self) -> Vec<(Lane, u64, u32, u16)> {
        self.hits
            .iter()
            .map(|hit| {
                (
                    hit.lane,
                    self.tempo.ms_at_tick(hit.tick),
                    hit.sample_id,
                    hit.flags,
                )
            })
            .collect()
    }

    /// Backing/autoplay onsets as `(ms, sample_id)`: the samples the
    /// exe plays at their own time with no key press, through the
    /// autoplay BGM scan (file `0x1764ed`) into the same sound path a
    /// struck note uses (file `0x1703f0`, `docs/gameplay.md:923`).
    /// These are the song's music: `o2ma757` carries its BGM on
    /// `981-992`, one sample per four measures.
    #[must_use]
    pub fn backing_onsets_ms(&self) -> Vec<(u64, u32)> {
        self.backing
            .iter()
            .map(|note| (self.tempo.ms_at_tick(note.tick), note.sample_id))
            .collect()
    }

    /// Backing onsets with raw flag words: `(ms, sample_id, flags)`.
    /// The autoplay scan dispatches the full payload word (event 2,
    /// file `0x1764ed` scan in `FUN_005763d0`), so the tail gate and
    /// the per-note volume step ride along (`docs/audio-playing-cues-statics.md`).
    #[must_use]
    pub fn backing_onsets_with_flags_ms(&self) -> Vec<(u64, u32, u16)> {
        self.backing
            .iter()
            .map(|note| (self.tempo.ms_at_tick(note.tick), note.sample_id, note.flags))
            .collect()
    }
}

/// Kind-0 tick length: exact bit +0.0 loads 1.0 (`CMP dword [EAX],0` at
/// `0x572462`-`0x57247d`, ev_c008f77ee08d23644ab39734925f0f0c8f6710717a96cffb048a723b3c3e9c13;
/// constants ev_318b6a12e6ff20ca183ca23047d4e56a2fc2b49c59192692cf2f50108cf7a88c,
/// so -0.0 takes the normal path), then computes `value * 192.0 + 0.5`
/// in double (FMUL/FADD double at `0x57248b`/`0x572491`), floors it via
/// the floor helper (ev_d6130ef15d7d1de8ac95997f3e086b6ad07227a108b9f359f68a51f1fbd17a82),
/// and stores the low 16 bits of the FISTP dword. OPEN: non-finite
/// floats are not modelled.
fn meter_tick_length(value: f32) -> u64 {
    let value = if value.to_bits() == 0 { 1.0 } else { value };
    let scaled = f64::from(value) * DEFAULT_MEASURE_TICKS as f64 + 0.5f64;
    let floored = scaled.floor();
    if floored.is_finite() {
        u64::from(floored as i64 as u16)
    } else {
        0
    }
}

/// Last kind-0 tick length per measure index, from each kind-0 event's
/// first payload float only (`*local_a50`, `FUN_00571d60`).
fn measure_lengths(events: &[OjnEvent]) -> BTreeMap<i32, u64> {
    let mut lengths = BTreeMap::new();
    for event in events {
        if event.kind == 0 && event.measure >= 0 {
            if let Some(raw) = event.values.first() {
                let value = f32::from_le_bytes(raw.to_le_bytes());
                lengths.insert(event.measure, meter_tick_length(value));
            }
        }
    }
    lengths
}

/// Tick base of a measure: sum of all earlier measures' tick lengths.
fn measure_tick_base(measure: i32, lengths: &BTreeMap<i32, u64>) -> u64 {
    let mut base = 0u64;
    for m in 0..measure {
        base = base.saturating_add(lengths.get(&m).copied().unwrap_or(DEFAULT_MEASURE_TICKS));
    }
    base
}

/// Absolute tick of a payload slot: measure base plus subdivision offset.
fn absolute_tick(
    measure: i32,
    sub_index: usize,
    sub_count: usize,
    lengths: &BTreeMap<i32, u64>,
) -> Option<u64> {
    if measure < 0 {
        return None;
    }
    measure_tick_base(measure, lengths)
        .checked_add(u64::from(ojn_sub_position(sub_index, sub_count)?))
}

/// Collect kind-0/1 tempo and meter overrides from raw events.
fn collect_tempo(base_bpm: f32, events: &[OjnEvent]) -> TempoMap {
    let lengths = measure_lengths(events);
    let mut changes = Vec::new();
    let mut meters = Vec::new();
    for event in events {
        if event.measure < 0 {
            continue;
        }
        let measure_tick = measure_tick_base(event.measure, &lengths);
        match event.kind {
            0 => {
                if let Some(raw) = event.values.first() {
                    let value = f32::from_le_bytes(raw.to_le_bytes());
                    meters.push(MeterChange {
                        tick: measure_tick,
                        tick_length: meter_tick_length(value),
                    });
                }
            }
            1 => {
                for (i, raw) in event.values.iter().enumerate() {
                    let bpm = f32::from_le_bytes(raw.to_le_bytes());
                    if bpm > 0.0 {
                        let slots = event.values.len().max(1) as u64;
                        let slot_width = u64::from(OJN_TICKS_PER_MEASURE) / slots;
                        let offset = (i as u64) * slot_width;
                        changes.push(TempoChange {
                            tick: measure_tick + offset,
                            bpm,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    changes.sort_by_key(|change| change.tick);
    meters.sort_by_key(|meter| meter.tick);
    let last_measure = events
        .iter()
        .filter(|event| event.measure >= 0)
        .map(|event| event.measure)
        .max();
    let mut tempo = TempoMap {
        base_bpm,
        changes,
        meters,
        measure_ticks: Vec::new(),
    };
    tempo.measure_ticks = tempo.build_measure_ticks(last_measure);
    tempo
}

/// Build a timed level chart from decoded events plus header tempo.
///
/// Kinds 2-8 with nonzero values become [`TimedHit`]s; kinds 9+
/// become [`BackingNote`]s; kinds 0/1 feed the [`TempoMap`].
/// Flagged notes are emitted as taps (hold semantics UNVERIFIED).
#[must_use]
pub fn build_level_chart(header_bpm: f32, events: &[OjnEvent]) -> LevelChart {
    let lengths = measure_lengths(events);
    let mut hits = Vec::new();
    let mut backing = Vec::new();
    for event in events {
        for (i, raw) in event.values.iter().enumerate() {
            let Some(value) = decode_note_value(*raw) else {
                continue;
            };
            let Some(tick) = absolute_tick(event.measure, i, event.values.len(), &lengths) else {
                continue;
            };
            if let Some(lane) = ojn_lane_of_kind(event.kind) {
                hits.push(TimedHit {
                    lane,
                    tick,
                    sample_id: value.sample_id,
                    flags: value.flags,
                });
            } else if event.kind >= 9 {
                backing.push(BackingNote {
                    tick,
                    sample_id: value.sample_id,
                    flags: value.flags,
                });
            }
        }
    }
    hits.sort_by_key(|hit| (hit.tick, hit.lane));
    backing.sort_by_key(|note| note.tick);
    LevelChart {
        hits,
        backing,
        tempo: collect_tempo(header_bpm, events),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use o2jam_file::OjnEvent;

    /// Synthetic two-measure level: lane taps, a tempo lift, a meter
    /// cut, and a flagged backing note.
    fn synthetic_events() -> Vec<OjnEvent> {
        vec![
            OjnEvent {
                measure: 0,
                kind: 2,
                values: vec![3, 0, 0, 0],
            },
            OjnEvent {
                measure: 0,
                kind: 4,
                values: vec![0, 0, 5, 0],
            },
            OjnEvent {
                measure: 1,
                kind: 1,
                values: vec![200f32.to_bits(), 0, 0, 0],
            },
            OjnEvent {
                measure: 1,
                kind: 0,
                values: vec![0.75f32.to_bits()],
            },
            OjnEvent {
                measure: 1,
                kind: 10,
                values: vec![0x00D0_0002, 0],
            },
        ]
    }

    /// `FUN_00571d60` loader stores kinds 9+ in the backing array
    /// `+0x504` (batch ev_d032553f…); the autoplay scan `FUN_005763d0`
    /// (file `0x1763d0`, ev_17a908d02cb74587e554d82ffad1f893f54e8cf53a00dcba0320c8b09e07cf39)
    /// dispatches each due backing record through the sink with the
    /// channel track `local_8 + 9`. The synthetic kind-10 event sits at
    /// measure 1 tick 192; at header BPM 100 the exe measure accumulator
    /// `240000 / BPM` gives 2400 ms (independent hand oracle, not
    /// `ms_at_tick` itself).
    #[test]
    fn backing_onsets_name_the_song_music_at_its_chart_times() {
        let chart = build_level_chart(100.0, &synthetic_events());
        let onsets = chart.backing_onsets_ms();
        assert_eq!(onsets, vec![(2_400, 1)]);
        assert_eq!(onsets.len(), chart.backing.len());
    }

    /// `FUN_00571d60` loader (file `0x171d60`, batch
    /// ev_d032553f0a4584b6eea5398f538c8c0bb75c8653f68cc69e62e1f98e18fa86c5):
    /// kinds below the lane+2 cutoff (2..=8) enter the lane lists;
    /// kinds 9+ enter the backing array `+0x504`; payload id is low12-1.
    #[test]
    fn build_level_chart_splits_lanes_from_backing() {
        let chart = build_level_chart(100.0, &synthetic_events());
        assert_eq!(chart.hit_count(), 2);
        assert_eq!(chart.total_count(), 3);
        assert_eq!(
            chart.hits[0],
            TimedHit {
                lane: 0,
                tick: 0,
                sample_id: 2,
                flags: 0,
            }
        );
        assert_eq!(chart.hits[1].lane, 2);
        assert_eq!(chart.hits[1].tick, 2 * 48);
        assert_eq!(chart.hits[1].sample_id, 4);
        assert_eq!(
            chart.backing[0],
            BackingNote {
                tick: 192,
                sample_id: 1,
                flags: 0xD0,
            }
        );
    }

    /// `FUN_00571d60` kind-1 BPM slots and kind-0 meter values store the
    /// float in measure order (file `0x171d60`, ev_d032553f0…). The exe
    /// kind-0 consumer sets the measure's tick length
    /// `round(value * 192 + 0.5)` (`local_d68`), not a beats-per-minute
    /// time factor
    /// (ev_60fab9f3923357051a15a66a11c300394aa60d9c85c60648b5fafd8c2a43e79b).
    #[test]
    fn tempo_map_applies_bpm_and_meter_overrides_in_order() {
        let chart = build_level_chart(100.0, &synthetic_events());
        assert_eq!(chart.tempo.bpm_at(0), 100.0);
        assert_eq!(chart.tempo.bpm_at(192), 200.0);
        assert_eq!(chart.tempo.meter_tick_length_at(0), None);
        assert_eq!(chart.tempo.meter_tick_length_at(192), Some(144));
        // Kind-0 changes only measure tick length; measure time stays
        // 240000 / BPM: measure 0 = 2400 ms at 100 BPM, measure 1 =
        // 1200 ms at 200 BPM, so measure 2 starts at tick 192 + 144 = 336
        // and time 3600 ms.
        assert_eq!(chart.tempo.ms_at_tick(192), 2_400);
        assert_eq!(chart.tempo.ms_at_tick(336), 3_600);
    }

    /// `FUN_00571d60` kind-0 zero rule: exact +0.0 bits load 1.0
    /// (file `0x172462`-`0x17247d`,
    /// ev_c008f77ee08d23644ab39734925f0f0c8f6710717a96cffb048a723b3c3e9c13),
    /// so the measure length is `floor(1.0 * 192 + 0.5) = 192`, not 0.
    #[test]
    fn kind0_zero_value_uses_the_192_tick_default() {
        let events = vec![OjnEvent {
            measure: 0,
            kind: 0,
            values: vec![0.0f32.to_bits()],
        }];
        let chart = build_level_chart(120.0, &events);
        assert_eq!(chart.tempo.meter_tick_length_at(0), Some(192));
        assert_eq!(chart.tempo.ms_at_tick(192), 2_000);
    }

    /// `FUN_00571d60` kind-0 arm reads only the first payload float
    /// (`*local_a50`); a second value in the same event is not used.
    #[test]
    fn kind0_reads_only_the_first_payload_float() {
        let events = vec![OjnEvent {
            measure: 0,
            kind: 0,
            values: vec![0.75f32.to_bits(), 0.5f32.to_bits()],
        }];
        let chart = build_level_chart(100.0, &events);
        assert_eq!(chart.tempo.meters.len(), 1);
        assert_eq!(chart.tempo.meter_tick_length_at(0), Some(144));
    }

    /// `FUN_00571d60` kind-0 `-0.0` is not the +0.0 bit pattern: it
    /// takes the normal path and maps to 0 ticks (floor 0.5); negative
    /// values floor and store the FISTP low 16 bits (`-0.1` -> -19 ->
    /// 65517), per `0x572462`-`0x5724d6` and the floor helper.
    #[test]
    fn kind0_minus_zero_and_negative_follow_bit_and_low16_rules() {
        let minus_zero = vec![OjnEvent {
            measure: 0,
            kind: 0,
            values: vec![(-0.0f32).to_bits()],
        }];
        assert_eq!(
            build_level_chart(120.0, &minus_zero)
                .tempo
                .meter_tick_length_at(0),
            Some(0)
        );
        let negative = vec![OjnEvent {
            measure: 0,
            kind: 0,
            values: vec![(-0.1f32).to_bits()],
        }];
        assert_eq!(
            build_level_chart(120.0, &negative)
                .tempo
                .meter_tick_length_at(0),
            Some(65_517)
        );
    }

    /// Kind-0 arithmetic is double: `value * 192.0 + 0.5` in f64
    /// (FMUL/FADD double at `0x57248b`/`0x572491`). f32 value bits
    /// `0x3b2aaaaa` gives 0.99999997 in double -> floor 0 ticks, while
    /// f32 rounding would give 1.0 -> 1 tick.
    #[test]
    fn kind0_product_is_computed_in_double_not_f32() {
        let events = vec![OjnEvent {
            measure: 0,
            kind: 0,
            values: vec![0x3b2a_aaaa],
        }];
        let chart = build_level_chart(120.0, &events);
        assert_eq!(chart.tempo.meter_tick_length_at(0), Some(0));
    }

    /// Kind-1 slot walk (`0x572579`-`0x572716`): values `[0, 240, 0, 0]`
    /// at base 120 BPM change at tick 48; tick 48 is floor(48 f32 adds
    /// at 120 BPM) = 499, tick 96 is floor(48 at 120 + 48 at 240) = 749,
    /// and `tick_at_ms` inverts both.
    #[test]
    fn kind1_mid_measure_change_walks_each_slot_block() {
        let events = vec![OjnEvent {
            measure: 0,
            kind: 1,
            values: vec![0, 240f32.to_bits(), 0, 0],
        }];
        let chart = build_level_chart(120.0, &events);
        assert_eq!(chart.tempo.ms_at_tick(48), 499);
        assert_eq!(chart.tempo.ms_at_tick(96), 749);
        assert_eq!(chart.tempo.tick_at_ms(749), 96);
        assert_eq!(chart.tempo.tick_at_ms(750), 96);
    }

    /// Non-dyadic BPM step stays exact in double before the f32 store
    /// (`0x572219`-`0x57222b`): `f32(102.3)` gives step f32
    /// `12.218963623046875` (bits `0x414380e0`), so tick 137 = 1674 ms
    /// (f32 product path would give 1673).
    #[test]
    fn tick_step_uses_double_product_for_f32_bpm() {
        let tempo = TempoMap {
            base_bpm: 102.3,
            changes: Vec::new(),
            meters: Vec::new(),
            measure_ticks: Vec::new(),
        };
        assert_eq!(tempo.tick_step(0).to_bits(), 0x4143_80e0);
        assert_eq!(tempo.ms_at_tick(137), 1_674);
        assert_eq!(tempo.tick_at_ms(1_674), 137);
    }

    /// Exe f32 accumulation and floor (`FADD float` + floor helper):
    /// 120 BPM tick 2 is `floor(2 * f32(10.41666698)) = 20` (not round
    /// 21); 140 BPM after 2 measures is `floor(f32(1714.2858) * 2) =
    /// 3428` (not round 3429).
    #[test]
    fn ms_at_tick_uses_f32_accumulation_and_floor() {
        let t120 = TempoMap {
            base_bpm: 120.0,
            changes: Vec::new(),
            meters: Vec::new(),
            measure_ticks: Vec::new(),
        };
        assert_eq!(t120.ms_at_tick(2), 20);
        let t140 = TempoMap {
            base_bpm: 140.0,
            changes: Vec::new(),
            meters: Vec::new(),
            measure_ticks: Vec::new(),
        };
        assert_eq!(t140.ms_at_tick(384), 3_428);
    }

    /// `FUN_00571d60` per-measure accumulator `240000 / BPM` and per-tick
    /// step `240000 / (BPM * 192)` with default 192-tick measures
    /// (file `0x171d60`, ev_d032553f…).
    #[test]
    fn ms_at_tick_accumulates_whole_measures_first() {
        let tempo = TempoMap {
            base_bpm: 120.0,
            changes: Vec::new(),
            meters: Vec::new(),
            measure_ticks: Vec::new(),
        };
        assert_eq!(tempo.ms_at_tick(0), 0);
        assert_eq!(tempo.ms_at_tick(192), 2000);
        assert_eq!(tempo.ms_at_tick(768), 8000);
        assert_eq!(tempo.ms_at_tick(96), 1000);
    }

    /// seam: pure inverse model over `ms_at_tick` (same `FUN_00571d60`
    /// constants, ev_d032553f…).
    #[test]
    fn tick_at_ms_inverts_ms_at_tick_at_measure_and_half_measure() {
        let tempo = TempoMap {
            base_bpm: 120.0,
            changes: Vec::new(),
            meters: Vec::new(),
            measure_ticks: Vec::new(),
        };
        assert_eq!(tempo.tick_at_ms(0), 0);
        assert_eq!(tempo.tick_at_ms(1000), 96);
        assert_eq!(tempo.tick_at_ms(2000), 192);
        assert_eq!(tempo.tick_at_ms(5000), 480);
        assert_eq!(tempo.tick_at_ms(8000), 768);
    }

    /// `FUN_0056e170` case 8 refresh arm (file `0x16e170`,
    /// ev_d032553f…): height term is `trunc(frac(now_tick)*rate+0.5)-6`;
    /// the fraction here is the model's whole-ms remainder between the
    /// rounded tick boundaries.
    #[test]
    fn tick_fraction_at_ms_is_zero_on_a_tick_boundary_and_half_mid_tick() {
        // 120 BPM: one tick spans 2000/192 ms in exact terms, and
        // `ms_at_tick` rounds each boundary, so tick 96 sits at
        // 1000 ms exactly while tick 97 sits at 1010 ms. The
        // fraction is the dispatcher's in-tick clock remainder
        // (`FUN_0056e170` case 8, ev_5c32b60485039c86f5b22c8af760619c38882772382bed526a1d4601aa859c40).
        let tempo = TempoMap {
            base_bpm: 120.0,
            changes: Vec::new(),
            meters: Vec::new(),
            measure_ticks: Vec::new(),
        };
        assert_eq!(tempo.tick_fraction_at_ms(0), 0.0);
        assert_eq!(tempo.tick_fraction_at_ms(1000), 0.0);
        let mid = tempo.tick_fraction_at_ms(1005);
        assert!(
            (0.4..0.6).contains(&mid),
            "mid-tick fraction must sit near 0.5, got {mid}"
        );
        assert_eq!(tempo.tick_fraction_at_ms(1010), 0.0);
    }

    /// `FUN_00571d60` kind-1 BPM change at measure 1: measure 0 stays
    /// 2000 ms, measure 1 halves at 240 BPM (file `0x171d60`,
    /// ev_d032553f…).
    #[test]
    fn tick_at_ms_follows_a_bpm_change() {
        // 120 BPM for one measure (2000 ms), then 240 BPM: the second
        // measure runs 1000 ms. Exe f32 accumulation floors tick 288
        // at 2499 (96 * f32(5.2083335) added to 2000).
        let tempo = TempoMap {
            base_bpm: 120.0,
            changes: vec![TempoChange {
                tick: 192,
                bpm: 240.0,
            }],
            meters: Vec::new(),
            measure_ticks: Vec::new(),
        };
        assert_eq!(tempo.ms_at_tick(288), 2_499);
        assert_eq!(tempo.ms_at_tick(384), 2_999);
        assert_eq!(tempo.tick_at_ms(2_500), 288);
        assert_eq!(tempo.tick_at_ms(2_999), 384);
        assert_eq!(tempo.tick_at_ms(2_000), 192);
    }

    /// FIXED CODE — the loader's per-measure tuple list (`+0x4f0`,
    /// `FUN_00571d60`; fresh assembly
    /// `ev_c008f77ee08d23644ab39734925f0f0c8f6710717a96cffb048a723b3c3e9c13`,
    /// batch `ev_d739eedf3a690f285440a91c44c1ab079f1bdd2f5998b5026a00e1cb55f1ac67`):
    /// one `(measure, ms, tick)` triple per measure from 0 through the
    /// closing entry one measure past the last event record's measure.
    /// Skipped measures carry the `0xc0` tick step; kind-0 lengths and
    /// kind-1 tempo deltas feed the later measure starts. A chart slice
    /// with zero event records still pushes the closing measure-0 tuple
    /// `(0, 0, 0)` at the loader's final push `0x572b47`. Seam: pure
    /// parser/codec math with no runtime caller beyond the seam (the
    /// measure-tick assembly runs inside `collect_tempo` on parsed OJN
    /// events, and this guard calls `build_level_chart` directly).
    #[test]
    fn measure_tick_list_matches_the_loader_measure_tuples() {
        let chart = build_level_chart(100.0, &synthetic_events());
        assert_eq!(
            chart.tempo.measure_ticks,
            vec![
                MeasureTick {
                    measure: 0,
                    ms: 0,
                    tick: 0,
                },
                MeasureTick {
                    measure: 1,
                    ms: 2_400,
                    tick: 192,
                },
                MeasureTick {
                    measure: 2,
                    ms: 3_600,
                    tick: 336,
                },
            ]
        );
        let skipped = build_level_chart(
            120.0,
            &[OjnEvent {
                measure: 2,
                kind: 2,
                values: vec![3],
            }],
        );
        assert_eq!(
            skipped.tempo.measure_ticks,
            vec![
                MeasureTick {
                    measure: 0,
                    ms: 0,
                    tick: 0,
                },
                MeasureTick {
                    measure: 1,
                    ms: 2_000,
                    tick: 192,
                },
                MeasureTick {
                    measure: 2,
                    ms: 4_000,
                    tick: 384,
                },
                MeasureTick {
                    measure: 3,
                    ms: 6_000,
                    tick: 576,
                },
            ]
        );
        let empty = build_level_chart(120.0, &[]);
        assert_eq!(
            empty.tempo.measure_ticks,
            vec![MeasureTick {
                measure: 0,
                ms: 0,
                tick: 0,
            }]
        );
    }

    /// Onsets use the loader's slot tick positions and ms array
    /// (`FUN_00571d60`, ev_d032553f…).
    #[test]
    fn hit_onsets_convert_ticks_through_tempo_map() {
        let chart = build_level_chart(120.0, &synthetic_events());
        let onsets = chart.hit_onsets_ms();
        assert_eq!(onsets[0], (0, 0, 2));
        assert_eq!(onsets[1].0, 2);
        assert!(onsets[1].1 > 0);
    }

    /// seam: pure parser tolerance; the exe loader skips zero payload
    /// slots and reads kind-1 BPM floats in measure order (`FUN_00571d60`,
    /// ev_d032553f…); malformed negative-measure events are rejected at
    /// this seam.
    #[test]
    fn build_level_chart_ignores_empty_and_unaligned_slots() {
        let events = vec![
            OjnEvent {
                measure: -1,
                kind: 2,
                values: vec![3],
            },
            OjnEvent {
                measure: 0,
                kind: 3,
                values: vec![0, 0],
            },
            OjnEvent {
                measure: 0,
                kind: 1,
                values: vec![120f32.to_bits()],
            },
        ];
        let chart = build_level_chart(120.0, &events);
        assert!(chart.hits.is_empty());
        assert!(chart.backing.is_empty());
        assert_eq!(chart.tempo.bpm_at(0), 120.0);
    }
}
