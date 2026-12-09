//! The exe's effect/dance selection, as three distinct machines
//! that issue #1311's first pass conflated into one. Fresh REA
//! reads (OTwo.exe 7.55, sha256 `83a04541…`) separate them:
//!
//! 1. **Chart decoder flag table** (`FUN_00571d60`, ev_43266f41…):
//!    backing-class payloads (kinds 9..=33, array `+0x504`) with
//!    bit 26 set mark `flags[(value & 0xfff) - 1] = 1` in a
//!    1000-byte table indexed by SAMPLE SLOT, not lane. The sample
//!    loader (`FUN_005734e0`, ev_fb7bb172…) then stages a second
//!    copy of each flagged entry at id +1000. Port surface:
//!    `o2jam_file::effect_flag_table` /
//!    `extract_value_class_notes` (o2jam-file/src/ojn.rs).
//! 2. **Equipped-item scans** (`FUN_0056f900` / `FUN_0056ffa0`,
//!    ev_d9197fff…): both walk the 8-byte equipped-items vector
//!    (id word +0, gate word +4, code byte +6), resolve each id
//!    through the item catalog (`FUN_0052dba0`, stride `0x184`),
//!    and stop at the FIRST entry whose catalog byte `+0xb` is 3
//!    (resp. 2). The code byte maps through a switch into ONE
//!    global mode word — never a per-lane state, and never fed by
//!    chart notes. The type-3 scan also reads Option.ini
//!    `[LONGNOTEMODE] LongnoteMode` (default 3) into `+0x17d8`;
//!    its consumer stays OPEN.
//! 3. **Avatar pose-row paint** (`FUN_0052b9b0`, ev_d9197fff…):
//!    the avatar's catalog record byte `+4` selects a pose row of
//!    the 5×36 table at VA `0x64c770` (ev_2608bebe…):
//!    `0xf/0x10/0x11/0x12 -> rows 4/1/3/2`, default row 0. The
//!    rows are instrument poses (docs/equip.md), consumed by the
//!    avatar figure painter — there is no exe writer from this
//!    switch to the `KeyeffectN` lane columns.
//!
//! CONTRADICTION with #1311's derived rule, kept explicit: no
//! statics read for this ticket derives a per-lane effect state
//! from chart notes. The earlier port fed chart SAMPLE IDS into
//! the item switches above, so lanes whose samples numbered
//! 5/6/7/9/10/11 lit up by coincidence. That mapping is removed:
//! [`compute_lane_states`] now returns the exe's actual chart-side
//! result (no per-lane state), and the fabricated non-uniform
//! lane layers are gone. The rendered Keyeffect band residual
//! (rows 470-479 arc, device-side composite) stays OPEN with its
//! writer untraced — see docs/equip.md and issue #1311.
//!
//! Behavior paraphrased from the executable; never original code.

/// Number of highway lanes (kept for the shell plumbing that
/// stages per-lane selectors).
pub const LANE_COUNT: usize = 7;

/// Option.ini `[LONGNOTEMODE] LongnoteMode` default
/// (`GetPrivateProfileIntA(..., 3, "Option.ini")` in
/// `FUN_0056f900`, ev_d9197fff…), stored at `+0x17d8`. Consumer
/// OPEN: no reader of that word is pinned yet.

/// Type-3 equipped-item code byte -> mode word.
/// Pinned switch (`FUN_0056f900`, ev_d9197fff…):
/// `5/6/7/9/10/0xb -> 1/2/3/4/6/5` — note the last pair is
/// SWAPPED (10 -> 6, 0xb -> 5), not sequential.
pub fn type3_mode(code: u8) -> Option<u8> {
    match code {
        5 => Some(1),
        6 => Some(2),
        7 => Some(3),
        9 => Some(4),
        10 => Some(6),
        0xb => Some(5),
        _ => None,
    }
}

/// Type-2 equipped-item code byte -> mode word.
/// Pinned (`FUN_0056ffa0`, ev_d9197fff…): `2/3/4 -> 1/2/3`.
pub fn type2_mode(code: u8) -> Option<u8> {
    match code {
        2 => Some(1),
        3 => Some(2),
        4 => Some(3),
        _ => None,
    }
}

/// One equipped-items vector entry as the two scans read it:
/// the catalog type byte (`catalog+0xb`, resolved by the caller
/// through the item catalog), the gate word (entry `+4`, must be
/// nonzero for a mode to latch), and the code byte (entry `+6`,
/// the switch input).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EquippedItem {
    /// Catalog byte `+0xb` of the entry's item id (2 or 3 select
    /// the scans; anything else is walked past).
    pub catalog_type: u8,
    /// Entry word at `+4`; the mode latches only when nonzero.
    pub gate_word: u16,
    /// Entry byte at `+6`; the mode switch input.
    pub code_byte: u8,
}

/// The type-3 scan result (`FUN_0056f900`, ev_d9197fff…): the
/// FIRST entry with catalog type 3 ends the scan; its mode word
/// latches only when its gate word is nonzero and its code byte
/// is in the switch. No type-3 entry -> 0.
#[must_use]
pub fn scan_type3_mode(items: &[EquippedItem]) -> u8 {
    for item in items {
        if item.catalog_type != 3 {
            continue;
        }
        return if item.gate_word != 0 {
            type3_mode(item.code_byte).unwrap_or(0)
        } else {
            0
        };
    }
    0
}

/// The type-2 scan result (`FUN_0056ffa0`, ev_d9197fff…): same
/// first-match shape over catalog type 2, mode `2/3/4 -> 1/2/3`,
/// 0 when the gate word is zero or no type-2 entry exists. The
/// exe passes this word onward as an extra argument beside
/// `FUN_00571d60`; what the decoder does with it is OPEN.
#[must_use]
pub fn scan_type2_mode(items: &[EquippedItem]) -> u8 {
    for item in items {
        if item.catalog_type != 2 {
            continue;
        }
        return if item.gate_word != 0 {
            type2_mode(item.code_byte).unwrap_or(0)
        } else {
            0
        };
    }
    0
}

/// Avatar pose row (0..=4) for a catalog record byte `+4`
/// (`FUN_0052b9b0` switch, ev_d9197fff…): `0xf -> 4` (drum),
/// `0x10 -> 1` (guitar), `0x11 -> 3` (keyboard), `0x12 -> 2`
/// (bass); every other byte keeps row 0 (idle).
#[must_use]
pub fn pose_row_for_catalog_byte(byte: u8) -> usize {
    match byte {
        0x0f => 4,
        0x10 => 1,
        0x11 => 3,
        0x12 => 2,
        _ => 0,
    }
}

/// The 5×36 pose-row part table at VA `0x64c770` (180 bytes,
/// sha256 `e2274af3…`; read back ev_2608bebe…). Row order:
/// 0 idle, 1 guitar, 2 bass, 3 keyboard, 4 drum (docs/equip.md).
/// `0xff` pads each row past its entry count.
pub const UNK_0064C770: [[u8; 36]; 5] = [
    [
        0x23, 0x0b, 0x1e, 0x14, 0x22, 0x00, 0x0e, 0x0d, 0x0a, 0x01, 0x03, 0x02, 0x13, 0x20, 0x21,
        0x09, 0x0c, 0x05, 0x08, 0x07, 0x06, 0x1c, 0x15, 0x16, 0x17, 0x1f, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    ],
    [
        0x23, 0x0b, 0x1e, 0x14, 0x22, 0x00, 0x0e, 0x0d, 0x0a, 0x01, 0x20, 0x13, 0x10, 0x1f, 0x03,
        0x02, 0x21, 0x09, 0x0c, 0x05, 0x08, 0x07, 0x06, 0x1c, 0x15, 0x16, 0x17, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    ],
    [
        0x23, 0x0b, 0x1e, 0x14, 0x22, 0x00, 0x0e, 0x0d, 0x0a, 0x01, 0x20, 0x13, 0x12, 0x1f, 0x03,
        0x02, 0x21, 0x09, 0x0c, 0x05, 0x08, 0x07, 0x06, 0x1c, 0x15, 0x16, 0x17, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    ],
    [
        0x23, 0x0b, 0x1e, 0x14, 0x22, 0x00, 0x0e, 0x0d, 0x0a, 0x01, 0x03, 0x02, 0x13, 0x20, 0x21,
        0x09, 0x0c, 0x05, 0x08, 0x07, 0x06, 0x04, 0x1c, 0x15, 0x11, 0x1f, 0x16, 0x17, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    ],
    [
        0x23, 0x0b, 0x1e, 0x14, 0x22, 0x00, 0x0e, 0x0d, 0x0a, 0x13, 0x0f, 0x1f, 0x01, 0x03, 0x02,
        0x20, 0x21, 0x09, 0x0c, 0x05, 0x08, 0x07, 0x06, 0x1c, 0x15, 0x16, 0x17, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    ],
];

/// Per-lane effect state derived from a chart load.
///
/// The exe derives NO such state from chart notes (see the module
/// doc): the decoder's bit-26 table is indexed by sample slot,
/// and the mode scans read the equipped-items vector. Every lane
/// therefore keeps state 0 (rest) at chart load; the input is
/// accepted so the shell plumbing keeps one call shape, and its
/// sample ids must NOT be fed to the item switches. OPEN: the
/// writer of the exe's rendered per-lane band variation (the
/// rows 470-479 arc) is untraced; until it is pinned, rest is
/// the literal port.
#[must_use]
pub fn compute_lane_states(_onsets: &[(u8, u64, u32)]) -> [u8; LANE_COUNT] {
    [0; LANE_COUNT]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(catalog_type: u8, gate_word: u16, code_byte: u8) -> EquippedItem {
        EquippedItem {
            catalog_type,
            gate_word,
            code_byte,
        }
    }

    #[test]
    fn type3_switch_pins_the_swapped_last_pair() {
        // ev_d9197fff…: case 10 -> 6, case 0xb -> 5 (NOT sequential).
        assert_eq!(type3_mode(5), Some(1));
        assert_eq!(type3_mode(6), Some(2));
        assert_eq!(type3_mode(7), Some(3));
        assert_eq!(type3_mode(9), Some(4));
        assert_eq!(type3_mode(10), Some(6));
        assert_eq!(type3_mode(0xb), Some(5));
        assert_eq!(type3_mode(8), None);
        assert_eq!(type3_mode(2), None);
    }

    #[test]
    fn type2_switch_pins() {
        assert_eq!(type2_mode(2), Some(1));
        assert_eq!(type2_mode(3), Some(2));
        assert_eq!(type2_mode(4), Some(3));
        assert_eq!(type2_mode(5), None);
    }

    #[test]
    fn type3_scan_stops_at_first_type3_entry() {
        let items = [item(2, 1, 2), item(3, 1, 0xb), item(3, 1, 5)];
        assert_eq!(scan_type3_mode(&items), 5, "first type-3 wins: 0xb -> 5");
        assert_eq!(
            scan_type2_mode(&items),
            1,
            "type-2 scan sees its own first match"
        );
    }

    #[test]
    fn scans_respect_the_gate_word() {
        // Gate zero latches no mode even on a listed code byte, and
        // the scan still stops at that first matching entry.
        let gated = [item(3, 0, 5), item(3, 1, 6)];
        assert_eq!(scan_type3_mode(&gated), 0);
        let gated2 = [item(2, 0, 4), item(2, 1, 2)];
        assert_eq!(scan_type2_mode(&gated2), 0);
        assert_eq!(scan_type3_mode(&[]), 0);
        assert_eq!(scan_type2_mode(&[item(7, 1, 3)]), 0);
    }

    #[test]
    fn pose_row_switch_pins() {
        assert_eq!(pose_row_for_catalog_byte(0x0f), 4);
        assert_eq!(pose_row_for_catalog_byte(0x10), 1);
        assert_eq!(pose_row_for_catalog_byte(0x11), 3);
        assert_eq!(pose_row_for_catalog_byte(0x12), 2);
        assert_eq!(pose_row_for_catalog_byte(0x00), 0, "default idle row");
        assert_eq!(pose_row_for_catalog_byte(0x13), 0);
    }

    #[test]
    fn pose_table_rows_match_the_exe_bytes() {
        // ev_2608bebe… spot pins per row, incl. row-distinguishing
        // entries: bass carries 0x12 where guitar carries 0x10;
        // keyboard alone carries 0x04/0x11; drum opens differently.
        assert_eq!(UNK_0064C770[0][10], 0x03);
        assert_eq!(UNK_0064C770[0][25], 0x1f);
        assert_eq!(UNK_0064C770[0][26], 0xff);
        assert_eq!(UNK_0064C770[1][12], 0x10);
        assert_eq!(UNK_0064C770[2][12], 0x12);
        assert_eq!(UNK_0064C770[3][21], 0x04);
        assert_eq!(UNK_0064C770[3][24], 0x11);
        assert_eq!(UNK_0064C770[4][9], 0x13);
        assert_eq!(UNK_0064C770[4][10], 0x0f);
        for row in UNK_0064C770 {
            assert_eq!(row[0], 0x23);
        }
    }

    #[test]
    fn chart_sample_ids_never_produce_lane_states() {
        // Regression pin for the removed fabrication: onsets whose
        // sample ids (5,6,7,9,10,11,2) hit every old switch value
        // still derive no per-lane state — no such writer exists and
        // the decoder flag table is slot-indexed, not lane-indexed
        // (FUN_00571d60 batch ev_43266f41c55550f9b0a2e4f2f2a0a53b4a2ecdb9607d46c52e8d0e2e0dbd0996,
        //  FUN_005734e0 batch ev_fb7bb1727f6cd3c9e9aa97c34c28e1131b79bd0d0e82fb447d24d69c45da83a8).
        let onsets: Vec<(u8, u64, u32)> = [5, 6, 7, 9, 10, 11, 2]
            .into_iter()
            .enumerate()
            .map(|(lane, sample)| (lane as u8, 0, sample))
            .collect();
        assert_eq!(compute_lane_states(&onsets), [0; LANE_COUNT]);
        assert_eq!(compute_lane_states(&[]), [0; LANE_COUNT]);
    }
}
