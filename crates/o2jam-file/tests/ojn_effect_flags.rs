//! Real-chart pins for the decoder's effect-flag extraction
//! (`FUN_00571d60` backing arm, ev_583c01f2…): value-class note
//! counts and the 1000-byte flag table on shipped 7.55 charts.
//!
//! Live chain: `parse_ojn_level_events` -> value-class arm ->
//! `extract_value_class_notes` / `effect_flag_table`. Skips cleanly
//! when the git-ignored `install-root` is absent (CI).

use std::path::PathBuf;

use o2jam_file::data_root::{install_root, pack_dir_for_test};
use o2jam_file::{effect_flag_table, extract_value_class_notes, parse_ojn_level_events};

fn music_file(test_name: &str, file_name: &str) -> Option<PathBuf> {
    let data_dir = pack_dir_for_test(&install_root(), test_name)?;
    Some(data_dir.join("Music").join(file_name))
}

fn read_chart(test_name: &str, file_name: &str) -> Option<Vec<u8>> {
    let path = music_file(test_name, file_name)?;
    Some(std::fs::read(&path).expect("read shipped chart"))
}

/// CONFIRMED for the exe value-class/bit-26 flag-table rule; `307`/`247`/`234` are
/// shipped-data vectors on `o2ma757.ojn` (not exe immediates).
/// Fresh `FUN_00571d60` read (VA `0x571d60`, file `0x171d60`): on 7-key the value-class
/// branch takes kinds outside `2..key_count+2` up to max kind `0x21` (33), i.e. `9..=33`,
/// indexes `+0x504 + (kind-9)*0xc` for nonzero payloads, and only there marks the 1000-byte
/// flag table `local_704[(raw & 0xfff) - 1] = 1` when `raw & 0x4000000 != 0`; lane kinds
/// never touch that table (sole `0x4000000` test at VA `0x572a4f`, file `0x172a4f`)
/// (ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97,
/// ev_7527d751018b9b6be8f1e16b2a68c9aba2007d035e8569bf5b8fb9e8996dd86a). Sample loader
/// `FUN_005734e0` then stages flagged slots at id `+1000` (file `0x1734e0`,
/// ev_c707839c1b09a5d252df10e084f7eb6e9e68677360d6d2a83f7dc5c5a69bad5b). Skips cleanly
/// without install data (`pack_dir_for_test`).
/// seam: documented port surface of `effect_flag_table`/`extract_value_class_notes` in
/// `o2jam-game/src/effect_state.rs`; currently called at the decoder seam (tests) because
/// `compute_lane_states` intentionally has no per-lane state (#1311). Counts `307/247/234`
/// and empty flag table on `o2ma757.ojn` are shipped-file data facts walked from the files.
#[test]
fn o2ma757_value_class_counts_and_empty_flag_table() {
    let test_name = "o2ma757_value_class_counts_and_empty_flag_table";
    let Some(bytes) = read_chart(test_name, "o2ma757.ojn") else {
        return; // gate printed SKIP
    };
    for (level, expected_count) in [307usize, 247, 234].into_iter().enumerate() {
        let events = parse_ojn_level_events(&bytes, level).expect("757 level parses");
        let notes = extract_value_class_notes(&events);
        assert_eq!(
            notes.len(),
            expected_count,
            "level {level} value-class notes"
        );
        assert!(
            notes.iter().all(|note| !note.effect_flagged),
            "level {level}: no bit-26 backing payload ships on 757"
        );
        assert!(
            effect_flag_table(&events).iter().all(|marked| !marked),
            "level {level}: flag table stays empty on 757"
        );
    }
}

/// CONFIRMED for flag-table slot marking and `+1000` loader staging rule; `13` notes and
/// `0..=11` are shipped `Tutorial.ojn` level-0 data vectors.
/// Fresh `FUN_00571d60` (VA `0x571d60`, file `0x171d60`) marks `local_704[(raw & 0xfff) - 1] = 1`
/// on nonzero value-class payloads with bit 26 (`0x4000000`), leaving slot 12 false here;
/// `FUN_005734e0` (VA `0x5734e0`, file `0x1734e0`) checks `param_2[slot]` and registers
/// that entry at `slot + 1000` via `FUN_00551250` (replacing old abbreviated `ev_129849d1…`)
/// (ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97,
/// ev_c707839c1b09a5d252df10e084f7eb6e9e68677360d6d2a83f7dc5c5a69bad5b). Skips cleanly
/// without install data.
/// seam: documented decoder flag-table port surface in `o2jam-game/src/effect_state.rs`
/// (tested at the decoder seam; slots asserted are `0..=12`, far inside the exe's 1000-byte
/// table, so our Rust `< 1000` drop guard is not exercised here).
#[test]
fn tutorial_flag_table_marks_intro_slots_zero_through_eleven() {
    let test_name = "tutorial_flag_table_marks_intro_slots_zero_through_eleven";
    let Some(bytes) = read_chart(test_name, "Tutorial.ojn") else {
        return; // gate printed SKIP
    };
    let events = parse_ojn_level_events(&bytes, 0).expect("Tutorial level 0 parses");
    let notes = extract_value_class_notes(&events);
    assert_eq!(notes.len(), 13, "Tutorial level-0 value-class notes");
    let flagged: Vec<usize> = notes
        .iter()
        .filter(|note| note.effect_flagged)
        .map(|note| note.sample_slot.expect("flagged note carries a slot"))
        .collect();
    assert_eq!(flagged, (0..12).collect::<Vec<_>>());
    let flags = effect_flag_table(&events);
    assert!(
        flags[..12].iter().all(|marked| *marked),
        "slots 0..=11 marked"
    );
    assert!(!flags[12], "slot 12 unmarked");
    assert_eq!(flags.iter().filter(|marked| **marked).count(), 12);
}
