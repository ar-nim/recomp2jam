//! Synthetic bit-26 chart through the implemented pipeline
//! (claim B50, issue #83): `o2jam-file` decode into
//! `o2jam-game::build_level_chart`, proving the flag survives
//! end-to-end and naming what the current decoder maps it to.

use o2jam_file::parse_ojn_level_events;
use o2jam_game::{build_level_chart, HoldSpan};

/// Build a minimal old-format `.ojn` image (Tutorial-shaped: one
/// populated Easy slice, two empty trailing slices) holding the given
/// framed level-0 events.
fn synthetic_chart(level0_events: &[u8], level0_event_count: u32) -> Vec<u8> {
    const HEADER_LEN: usize = 300;
    let mut blob = vec![0u8; HEADER_LEN];
    blob[0..4].copy_from_slice(&8888u32.to_le_bytes());
    blob[4..8].copy_from_slice(b"ojn\0");
    blob[8..12].copy_from_slice(&2.7f32.to_le_bytes());
    blob[16..20].copy_from_slice(&100f32.to_le_bytes());
    // total/playable counts are not asserted by the pipeline; the
    // slice geometry is what decode validates.
    blob[64..68].copy_from_slice(&level0_event_count.to_le_bytes());
    blob[284..288].copy_from_slice(&(HEADER_LEN as u32).to_le_bytes());
    let end0 = HEADER_LEN + level0_events.len();
    for off in [288usize, 292, 296] {
        blob[off..off + 4].copy_from_slice(&(end0 as u32).to_le_bytes());
    }
    blob.extend_from_slice(level0_events);
    blob
}

fn framed_event(measure: i32, kind: u16, payload: &[u32]) -> Vec<u8> {
    let mut event = Vec::with_capacity(8 + payload.len() * 4);
    event.extend_from_slice(&measure.to_le_bytes());
    event.extend_from_slice(&kind.to_le_bytes());
    event.extend_from_slice(&(payload.len() as u16).to_le_bytes());
    for unit in payload {
        event.extend_from_slice(&unit.to_le_bytes());
    }
    event
}

/// CONFIRMED for decode preservation, lane/backing split and hold-head/tail masks only
/// (NOT tap judging — the exe's lane arm still admits a bit-26-only note as a tap).
/// Fresh `FUN_00571d60` (VA `0x571d60`, file `0x171d60`): lane kinds `2..key_count+2`
/// (`2..=8` on 7-key, so kinds 2 and 3 here) go to the `+0x42c` lane arm storing the
/// raw payload verbatim (`local_724 = local_304[local_da8]`) with NO bit-26 mask test,
/// while kind 9 (`>= key_count + 2`, `<= 0x21`) goes to value-class `+0x504` — matching
/// `level.hits.len() == 2` and `backing.len() == 1`. The sole `0x4000000` test in the
/// loader is in the value-class arm (`0x572a4f`), and `FUN_005734e0` consumes that
/// table for `+1000` staging (ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97,
/// ev_7527d751018b9b6be8f1e16b2a68c9aba2007d035e8569bf5b8fb9e8996dd86a,
/// ev_c707839c1b09a5d252df10e084f7eb6e9e68677360d6d2a83f7dc5c5a69bad5b). Hold masks
/// `(p & 0x3000000) == 0x2000000` (head, `FUN_00575fa0` file `0x1760ff`) and bit 24
/// `0x1000000` (tail, `FUN_005772f0`/`FUN_00576540`) both miss bit 26 (ev_4f694453e94287bfe1df9d5b2073edda5c46f74c6947940b94b3bcebf5b57771,
/// ev_96ed83352c49cfa06f2c6fa6ad1e6a29c65efdcb28bd5fc3a61444f60e34a353). Scope note: exe's
/// lane arm and `FUN_00576540` tap candidate walk do NOT drop bit-26 lane notes from tap
/// judging — the name is narrowed from `..._judge_invisible` to `..._never_arms_hold` to
/// state hold-mask classification only.
/// Live chain: `main.rs::run_online`/`run_play` -> `OnlineSession::stage_chart_bytes`
/// (`recomp2jam/src/session.rs:1396`) -> `parse_ojn_level_events` + `build_level_chart`.
#[test]
fn synthetic_bit26_lane_note_is_preserved_and_never_arms_hold() {
    // flags word 0x0400 (payload bit 26), sample id 0.
    const BIT26_LANE: u32 = 0x0400_0001;
    const PLAIN_TAP: u32 = 0x0000_0001;
    const BIT26_BGM: u32 = 0x0400_0002;
    let level0 = [
        framed_event(0, 2, &[BIT26_LANE]),
        framed_event(4, 3, &[PLAIN_TAP]),
        framed_event(8, 9, &[BIT26_BGM]),
    ]
    .concat();
    let chart = synthetic_chart(&level0, 3);

    let events = parse_ojn_level_events(&chart, 0).expect("decode level 0");
    assert_eq!(events.len(), 3);
    assert_eq!(events[0].values[0], BIT26_LANE);

    let level = build_level_chart(100.0, &events);
    assert_eq!(level.hits.len(), 2, "one lane note per kind-2/3 event");
    let flagged = level
        .hits
        .iter()
        .find(|hit| hit.flags != 0)
        .expect("the bit-26 hit keeps its flags");
    assert_eq!(flagged.flags, 0x0400, "bit 26 survives as flags bit 10");
    assert_eq!(flagged.sample_id, 0);
    for hit in &level.hits {
        let payload = (u32::from(hit.flags) << 16) | (hit.sample_id + 1);
        assert!(!HoldSpan::marks_hold_head(payload));
        assert!(!HoldSpan::marks_hold_tail(payload));
    }
    let backing = &level.backing;
    assert_eq!(backing.len(), 1, "the kind-9 event is backing");
    assert_eq!(backing[0].flags, 0x0400);
    assert_eq!(backing[0].sample_id, 1);
}
