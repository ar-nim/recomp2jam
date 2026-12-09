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

/// o2ma757 (the matched-capture chart): value-class counts per level
/// are 307/247/234 and NO payload anywhere sets bit 26, so the
/// decoder's flag table stays all-zero — the effect-flag arm never
/// fires on this chart. Counts walked independently from the raw
/// decrypt (docs/file-formats/ojn.md framing).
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

/// Tutorial.ojn level 0: 13 value-class notes, the 12 kind-9 intro
/// notes set bit 26 with sample slots 0..=11, so the flag table
/// marks exactly slots 0..=11 (the loader then stages second copies
/// at ids +1000, `FUN_005734e0` ev_129849d1…).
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
