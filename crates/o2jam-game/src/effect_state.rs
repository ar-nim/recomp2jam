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
    /// Item id, the low 28 bits of the wire word (entry `+0`).
    pub item_id: u32,
    /// Catalog byte `+0xb` of the entry's item id (2 or 3 select
    /// the scans; anything else is walked past).
    pub catalog_type: u8,
    /// Entry word at `+4`; the mode latches only when nonzero.
    pub gate_word: u16,
    /// Entry byte at `+6`; the mode switch input.
    pub code_byte: u8,
}

/// One equipped-vector entry from a 4024/4058 wire word
/// (`FUN_005602a0`, file `0x1602a0`,
/// ev_3d1fcc3763ccc4bba00c9000f1719d00c00a4c4a200b2e3a29ecf5915dd7ac82;
/// the 4058 handler `FUN_00560600` is the same writer body):
/// the id is the low 28 bits, the gate word lands at entry `+4`
/// as 1 when the word's high nibble is zero and 0 when it is
/// set, the code byte at entry `+6` is catalog byte `+10`
/// (resolved by the caller through the item catalog, stride
/// `0x184`), and catalog byte `+0xb` is the scan type.
#[must_use]
pub fn equipped_item_from_wire(
    word: u32,
    catalog_byte_10: u8,
    catalog_byte_11: u8,
) -> EquippedItem {
    EquippedItem {
        item_id: word & 0x0fff_ffff,
        catalog_type: catalog_byte_11,
        gate_word: u16::from(word & 0xf000_0000 == 0),
        code_byte: catalog_byte_10,
    }
}

/// Merge one 4024/4058 batch into the equipped vector, the
/// writer's find-or-append rule (`FUN_005602a0`, same evidence):
/// an entry whose id already stands keeps its code and type
/// bytes and takes only the new gate word; a new nonzero id
/// appends in wire order; id zero never appends.
pub fn merge_equipped_wire(existing: &mut Vec<EquippedItem>, incoming: &[EquippedItem]) {
    for item in incoming {
        if let Some(standing) = existing.iter_mut().find(|e| e.item_id == item.item_id) {
            standing.gate_word = item.gate_word;
        } else if item.item_id != 0 {
            existing.push(*item);
        }
    }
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

/// Upper edge of the mode-1 band, exe px on the 480-row canvas:
/// the head painter keeps rows `<= 0xf0` and the body painter
/// clamps its span bottom to `0xf0` (`FUN_0056eca0` /
/// `FUN_0056eea0`, file `0x16eca0`,
/// ev_5c32b60485039c86f5b22c8af760619c38882772382bed526a1d4601aa859c40).
pub const MODE_BAND_SPLIT: i32 = 0xf0;
/// Lower edge of the mode-3 band (`0xcc`, file `0x16eca0`,
/// ev_5c32b60485039c86f5b22c8af760619c38882772382bed526a1d4601aa859c40):
/// the head painter keeps rows `>= 0xcc`.
pub const MODE_BAND3_LOW: i32 = 0xcc;
/// Upper edge of the mode-3 band (`0x113`, file `0x16eca0`,
/// ev_5c32b60485039c86f5b22c8af760619c38882772382bed526a1d4601aa859c40):
/// the head painter keeps rows `<= 0x113`.
pub const MODE_BAND3_HIGH: i32 = 0x113;

/// Whether a note head at exe-canvas row `y` paints under the
/// chart-load mode word (`FUN_0056eca0`, file `0x16eca0`,
/// ev_5c32b60485039c86f5b22c8af760619c38882772382bed526a1d4601aa859c40):
/// the band gate is open only while the mode word is nonzero
/// and the item-effect gate word (`+0x17d4` in the exe) is zero.
/// Mode 1 keeps `y <= 0xf0`, mode 2 keeps `y >= 0xf0`, mode 3
/// keeps `0xcc..=0x113`; every other mode (including 4/5/6 from
/// [`type3_mode`]) paints unbanded. OPEN wiring: the shell has
/// no equipped-effects source for the mode word yet (the exe
/// reads its 8-byte vector at `0x778a30`), so this pins the
/// arithmetic only — next step is tracing that vector's writer
/// to a shell-side equipment source.
#[must_use]
pub fn head_visible_in_mode_band(mode: u8, gated: bool, y: i32) -> bool {
    if !gated || mode == 0 {
        return true;
    }
    match mode {
        1 => y <= MODE_BAND_SPLIT,
        2 => y >= MODE_BAND_SPLIT,
        3 => (MODE_BAND3_LOW..=MODE_BAND3_HIGH).contains(&y),
        _ => true,
    }
}

/// The long-note body span that paints under the mode word
/// (`FUN_0056eea0`, file `0x16eea0`,
/// ev_5c32b60485039c86f5b22c8af760619c38882772382bed526a1d4601aa859c40):
/// mode 1 keeps the part above `0xf0` (nothing paints once the
/// span top reaches `0xf1`), mode 2 keeps the part below
/// `0xf0` (nothing paints until the span bottom passes
/// `0xef`), mode 3 clamps the span to `0xcc..=0x113`. Unlike
/// heads, modes 4/5/6 paint NO body while gated — the body
/// painter has no fall-through arm for them. An ungated or
/// mode-0 span paints whole.
#[must_use]
pub fn body_span_in_mode_band(mode: u8, gated: bool, top: i32, bottom: i32) -> Option<(i32, i32)> {
    if !gated || mode == 0 {
        return Some((top, bottom));
    }
    match mode {
        1 => {
            if top < MODE_BAND_SPLIT + 1 {
                Some((top, bottom.min(MODE_BAND_SPLIT)))
            } else {
                None
            }
        }
        2 => {
            if bottom > MODE_BAND_SPLIT - 1 {
                Some((top.max(MODE_BAND_SPLIT), bottom))
            } else {
                None
            }
        }
        3 => Some((top.max(MODE_BAND3_LOW), bottom.min(MODE_BAND3_HIGH))),
        _ => None,
    }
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
            item_id: 7,
            catalog_type,
            gate_word,
            code_byte,
        }
    }

    #[test]
    fn wire_word_splits_id_gate_and_catalog_bytes() {
        // FUN_005602a0 (ev_3d1fcc37…): high nibble set -> gate 0,
        // id is the low 28 bits; entry +6 takes catalog +10 and
        // the scan type is catalog +0xb. Mutation: masking the
        // id with 0xffff_ffff keeps the flag bits and fails here.
        let flagged = equipped_item_from_wire(0x8000_0012, 6, 3);
        assert_eq!(flagged.item_id, 0x12);
        assert_eq!(flagged.gate_word, 0);
        assert_eq!(flagged.code_byte, 6);
        assert_eq!(flagged.catalog_type, 3);
        let plain = equipped_item_from_wire(0x0123_4567, 5, 2);
        assert_eq!(plain.item_id, 0x0123_4567);
        assert_eq!(plain.gate_word, 1);
        assert_eq!(plain.code_byte, 5);
        assert_eq!(plain.catalog_type, 2);
    }

    #[test]
    fn merge_updates_gate_only_and_appends_new_ids() {
        // Find-or-append (same evidence): a standing id keeps its
        // code/type bytes and takes only the new gate word; a new
        // id appends in wire order; id zero never appends.
        let mut standing = vec![item(3, 1, 5)];
        let mut updated = item(2, 0, 9);
        updated.item_id = 7;
        let mut fresh = item(3, 1, 6);
        fresh.item_id = 8;
        let zero = EquippedItem {
            item_id: 0,
            ..fresh
        };
        merge_equipped_wire(&mut standing, &[updated, fresh, zero]);
        assert_eq!(standing.len(), 2);
        assert_eq!(
            standing[0].gate_word, 0,
            "standing entry takes the new gate"
        );
        assert_eq!(
            standing[0].code_byte, 5,
            "standing entry keeps its code byte"
        );
        assert_eq!(standing[0].catalog_type, 3, "standing entry keeps its type");
        assert_eq!(standing[1].item_id, 8);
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
    fn mode_band_head_edges_pin() {
        // FUN_0056eca0 band gate (ev_5c32b60485039c86f5b22c8af760619c38882772382bed526a1d4601aa859c40):
        // mode 1 keeps y <= 0xf0, mode 2 keeps y >= 0xf0, mode 3
        // keeps 0xcc..=0x113. Mutation: 0xf0 -> 0xef fails the
        // split-row pins on both sides.
        assert!(head_visible_in_mode_band(1, true, 0xf0));
        assert!(!head_visible_in_mode_band(1, true, 0xf1));
        assert!(head_visible_in_mode_band(2, true, 0xf0));
        assert!(!head_visible_in_mode_band(2, true, 0xef));
        assert!(head_visible_in_mode_band(3, true, 0xcc));
        assert!(head_visible_in_mode_band(3, true, 0x113));
        assert!(!head_visible_in_mode_band(3, true, 0xcb));
        assert!(!head_visible_in_mode_band(3, true, 0x114));
        assert!(head_visible_in_mode_band(4, true, 0));
        assert!(head_visible_in_mode_band(6, true, 480));
        assert!(head_visible_in_mode_band(1, false, 480));
        assert!(head_visible_in_mode_band(0, true, 480));
    }

    #[test]
    fn mode_band_body_spans_pin() {
        // FUN_0056eea0 span clamps (same evidence): mode 1
        // clamps the bottom to 0xf0 and drops spans starting at
        // 0xf1; mode 2 clamps the top to 0xf0 and drops spans
        // ending at 0xef; mode 3 clamps to 0xcc..=0x113; modes
        // 4/5/6 paint no body while gated (no fall-through arm).
        assert_eq!(body_span_in_mode_band(1, true, 100, 300), Some((100, 0xf0)));
        assert_eq!(body_span_in_mode_band(1, true, 0xf1, 300), None);
        assert_eq!(body_span_in_mode_band(2, true, 100, 300), Some((0xf0, 300)));
        assert_eq!(body_span_in_mode_band(2, true, 0, 0xef), None);
        assert_eq!(body_span_in_mode_band(3, true, 0, 480), Some((0xcc, 0x113)));
        assert_eq!(body_span_in_mode_band(4, true, 100, 300), None);
        assert_eq!(body_span_in_mode_band(5, true, 100, 300), None);
        assert_eq!(body_span_in_mode_band(4, false, 100, 300), Some((100, 300)));
        assert_eq!(body_span_in_mode_band(0, true, 100, 300), Some((100, 300)));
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
