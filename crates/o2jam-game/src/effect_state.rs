//! Per-lane effect/dance state computed at chart load.
//!
//! Mirrors the exe's chart-load scans (FUN_0056f900 / FUN_0056ffa0,
//! FUN_00571d60): type-3 (long) note values map through
//! `5/6/7/9/10/0xb -> 1..6` (mode word, +300 in the exe's record),
//! type-2 note values map `2/3/4 -> 1/2/3`, and the per-lane record's
//! state byte (record+4) drives the paint layer selection
//! (FUN_0052b9b0): `0xf/0x10/0x11/0x12 -> layer group 4/1/3/2`
//! into `UNK_0064c770` (36 bytes per group).
//!
//! Behavior paraphrased from the executable; never original code.

/// Number of highway lanes the per-lane state is tracked for.
pub const LANE_COUNT: usize = 7;

/// Type-3 (long) note value -> mode word (1..=6).
/// Pinned: switch(value) 5/6/7/9/10/0xb.
pub fn type3_mode(value: u32) -> Option<u8> {
    match value {
        5 => Some(1),
        6 => Some(2),
        7 => Some(3),
        9 => Some(4),
        10 => Some(5),
        0xb => Some(6),
        _ => None,
    }
}

/// Type-2 note value -> mode word (1..=3).
/// Pinned: 2/3/4 -> 1/2/3.
pub fn type2_mode(value: u32) -> Option<u8> {
    match value {
        2 => Some(1),
        3 => Some(2),
        4 => Some(3),
        _ => None,
    }
}

/// Paint switch (FUN_0052b9b0): record state byte -> layer group
/// (1..=4) into UNK_0064c770.
pub fn layer_group_for_state(state: u8) -> Option<usize> {
    match state {
        0x0f => Some(4),
        0x10 => Some(1),
        0x11 => Some(3),
        0x12 => Some(2),
        _ => None,
    }
}

/// UNK_0064c770 part-index table: 4 groups x 36 bytes.
pub const UNK_0064C770: [[u8; 36]; 4] = [
    [
        35, 11, 30, 20, 34, 0, 14, 13, 10, 1, 32, 19, 16, 31, 3, 2, 33, 9, 12, 5, 8, 7, 6, 28, 21,
        22, 23, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    ],
    [
        35, 11, 30, 20, 34, 0, 14, 13, 10, 1, 3, 2, 19, 32, 33, 9, 12, 5, 8, 7, 6, 28, 21, 22, 23,
        31, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    ],
    [
        35, 11, 30, 20, 34, 0, 14, 13, 10, 1, 32, 19, 18, 31, 3, 2, 33, 9, 12, 5, 8, 7, 6, 28, 21,
        22, 23, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    ],
    [
        35, 11, 30, 20, 34, 0, 14, 13, 10, 1, 3, 2, 19, 32, 33, 9, 12, 5, 8, 7, 6, 4, 28, 21, 17,
        31, 22, 23, 255, 255, 255, 255, 255, 255, 255, 255,
    ],
];

/// Compute the per-lane state byte from a chart's onset list.
/// `onsets` is `(lane, _tick, value)`. Lanes with no matching note keep 0.
pub fn compute_lane_states(onsets: &[(u8, u64, u32)]) -> [u8; LANE_COUNT] {
    let mut states = [0u8; LANE_COUNT];
    for (lane, _tick, value) in onsets {
        if (*lane as usize) >= LANE_COUNT {
            continue;
        }
        let mode = type3_mode(*value).or_else(|| type2_mode(*value));
        if let Some(m) = mode {
            // mode 1..=4 -> 0xf..=0x12; modes >4 clamp to 0x12.
            let state = 0x0e + m.min(4);
            states[*lane as usize] = state;
        }
    }
    states
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type3_constants() {
        assert_eq!(type3_mode(5), Some(1));
        assert_eq!(type3_mode(6), Some(2));
        assert_eq!(type3_mode(7), Some(3));
        assert_eq!(type3_mode(9), Some(4));
        assert_eq!(type3_mode(10), Some(5));
        assert_eq!(type3_mode(0xb), Some(6));
        assert_eq!(type3_mode(2), None);
    }

    #[test]
    fn type2_constants() {
        assert_eq!(type2_mode(2), Some(1));
        assert_eq!(type2_mode(3), Some(2));
        assert_eq!(type2_mode(4), Some(3));
        assert_eq!(type2_mode(5), None);
    }

    #[test]
    fn layer_group_switch() {
        assert_eq!(layer_group_for_state(0x0f), Some(4));
        assert_eq!(layer_group_for_state(0x10), Some(1));
        assert_eq!(layer_group_for_state(0x11), Some(3));
        assert_eq!(layer_group_for_state(0x12), Some(2));
        assert_eq!(layer_group_for_state(0x00), None);
    }

    #[test]
    fn unk_table_group0_first() {
        assert_eq!(UNK_0064C770[0][0], 35);
        assert_eq!(UNK_0064C770[3][24], 17);
    }

    #[test]
    fn compute_produces_states() {
        let onsets = vec![(0u8, 0u64, 5u32), (1, 0, 2), (2, 0, 7)];
        let s = compute_lane_states(&onsets);
        assert_eq!(s[0], 0x0f);
        assert_eq!(s[1], 0x0f);
        assert_eq!(s[2], 0x11);
    }

    #[test]
    fn non_uniform_layers_across_lanes() {
        // A chart with mixed note values must yield non-uniform layer groups.
        let onsets = vec![
            (0u8, 0u64, 5u32),
            (1, 0, 6u32),
            (2, 0, 7u32),
            (3, 0, 9u32),
            (4, 0, 2u32),
            (5, 0, 3u32),
            (6, 0, 4u32),
        ];
        let s = compute_lane_states(&onsets);
        let groups: Vec<Option<usize>> = s.iter().map(|&st| layer_group_for_state(st)).collect();
        // not all the same
        let first = groups[0];
        assert!(groups.iter().any(|g| *g != first));
    }
}
