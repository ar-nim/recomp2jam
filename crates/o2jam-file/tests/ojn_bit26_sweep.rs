//! Structural bit-26 sweep over the shipped 7.55 `.ojn` charts
//! (claim B50, issue #83).
//!
//! Parser-independent by construction: the only transform applied is
//! the byte-level new-format decrypt ([`o2jam_file::decrypt_ojn_new_format`]);
//! slice offsets (+284/+288/+292/+296), event counts (+64/+68/+72),
//! and the `8 + count * 4` event framing are re-read here as raw
//! little-endian words, so the sweep does not depend on the semantic
//! decoder it is auditing.
//!
//! Skips cleanly when the git-ignored `install-root` is absent (CI).

use std::path::PathBuf;

use o2jam_file::data_root::{install_root, pack_dir_for_test};
use o2jam_file::decrypt_ojn_new_format;

/// Runtime `Music` folder, or `None` after the gate prints SKIP.
fn music_dir(test_name: &str) -> Option<PathBuf> {
    let data_dir = pack_dir_for_test(&install_root(), test_name)?;
    Some(data_dir.join("Music"))
}

fn u32le(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(bytes[off..off + 4].try_into().expect("u32le"))
}

fn u16le(bytes: &[u8], off: usize) -> u16 {
    u16::from_le_bytes(bytes[off..off + 2].try_into().expect("u16le"))
}

/// One bit-26-set note payload found in a chart.
#[derive(Debug, PartialEq, Eq)]
struct Bit26Hit {
    level: usize,
    measure: i32,
    kind: u16,
    raw: u32,
}

/// Walk every event of every level slice, collecting note payloads
/// (kinds 2+, nonzero low word) with bit 26 (`0x0400_0000`) set.
/// Panics when the manual framing walk does not land exactly on the
/// third slice end — the sweep must run over validated geometry.
fn sweep_chart(bytes: &[u8]) -> Vec<Bit26Hit> {
    const HEADER_LEN: usize = 300;
    let plain = decrypt_ojn_new_format(bytes).expect("decrypt");
    assert!(plain.len() >= HEADER_LEN, "header overrun");
    let mut start = u32le(&plain, 284) as usize;
    let mut hits = Vec::new();
    for level in 0..3 {
        let end = u32le(&plain, 288 + level * 4) as usize;
        let event_count = u32le(&plain, 64 + level * 4);
        let mut off = start;
        for _ in 0..event_count {
            let measure = i32::from_le_bytes(plain[off..off + 4].try_into().expect("measure"));
            let kind = u16le(&plain, off + 4);
            let count = u16le(&plain, off + 6) as usize;
            for i in 0..count {
                let raw = u32le(&plain, off + 8 + i * 4);
                if kind >= 2 && raw != 0 && raw & 0xFFFF != 0 && raw & 0x0400_0000 != 0 {
                    hits.push(Bit26Hit {
                        level,
                        measure,
                        kind,
                        raw,
                    });
                }
            }
            off += 8 + count * 4;
            assert!(off <= end, "event walk overran slice end");
        }
        assert_eq!(off, end, "event walk must land on the slice end");
        start = end;
    }
    hits
}

/// WRONG TEST (fixed): the old non-Tutorial loop asserted `hit.raw & 0x0400_0000 != 0`
/// and `hit.raw & !0x0400_0000 >= 1`, BOTH entailed by `sweep_chart`'s own filter
/// (`kind >= 2 && raw != 0 && raw & 0xFFFF != 0 && raw & 0x0400_0000 != 0`), so it could
/// never fail on any returned hit. Its name and old comment also implied kind-9-only
/// (`0x0400` flags) pack-wide, which a full-pack walk refutes (kinds `9..=23`, flag high
/// words `0x0400/0x04a0/0x04c0/0x04e0/0x04f0`).
/// Exe rule now pinned non-tautologically per non-Tutorial hit (`FUN_00571d60`, VA
/// `0x571d60`, file `0x171d60`): bit-26 flag-table marks happen ONLY on the value-class
/// branch (7-key kinds `9..=0x21` = `9..=33`, reaching `+0x504` array; lane kinds `2..=8`
/// never mark the table) and index `local_704[(raw & 0xfff) - 1]` in a 1000-byte table
/// with no bounds check, so valid slot indices require `(raw & 0xfff)` in `1..=1000`
/// (`0` wraps unchecked to `-1`) (ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97,
/// ev_7527d751018b9b6be8f1e16b2a68c9aba2007d035e8569bf5b8fb9e8996dd86a). `sweep_chart`
/// does not constrain kind to `>=9` or low-12 to `1..=1000`, so both checks are red-capable.
/// Data-pinned (shipped-file observation, not exe code constants): `>=14` install floor
/// and Tutorial's exact 12 level-0 kind-9 hits `0x0400_0000 | (id + 1)` for ids `0..=11`.
/// Live chain: `scripts/gate-check.sh` full-pack sweep (`--exact` in `run_full_pack_sweep_if_stale`)
/// -> `sweep_chart` (raw decrypt + manual framing) -> assertions; `seam: parser-independent
/// chart byte walk cross-checking the decoder's bit-26 rules`.
/// next evidence step: pin which emitter/game path consumes the `+1000` staged effect
/// copies for non-kind-9 bit-26 channels (`FUN_005734e0` registers by entry slot; sample
/// dispatch `FUN_005703f0` add `0x3e8` at file `0x170431`) via a rig slot sweep (#83, #916).
#[test]
fn shipped_charts_set_bit26_only_on_tutorial_bgm_records() {
    let Some(dir) = music_dir("shipped bit-26 sweep") else {
        return; // gate printed SKIP
    };
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("read Music dir")
        .map(|entry| entry.expect("dir entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "ojn"))
        .collect();
    files.sort();
    // Count is install-dependent (small install: 14; full music pack:
    // hundreds, ticket #286). The invariant below is what is pinned.
    assert!(
        files.len() >= 14,
        "expected at least 14 charts, found {}",
        files.len()
    );

    for path in &files {
        let bytes = std::fs::read(path).expect("read chart");
        let hits = sweep_chart(&bytes);
        let name = path.file_name().expect("file name").to_string_lossy();
        if name == "Tutorial.ojn" {
            assert_eq!(hits.len(), 12, "Tutorial BGM sets bit 26 twelve times");
            for (expected_sample, hit) in hits.iter().enumerate() {
                assert_eq!(hit.level, 0, "all hits on the Easy slice");
                assert_eq!(hit.kind, 9, "bit 26 ships only on BGM channel kind 9");
                assert_eq!(
                    hit.raw,
                    0x0400_0000 | (expected_sample as u32 + 1),
                    "flags 0x0400 + sample id {}",
                    expected_sample
                );
            }
        } else {
            // Exe-derived per-hit rules from FUN_00571d60: value-class
            // channels on 7-key are kinds 9..=33 (not lane kinds 2..=8),
            // and the 1000-byte flag table indexes `(raw & 0xfff) - 1`
            // without a bounds check, so the 1-based slot must be 1..=1000.
            // Neither condition is guaranteed by sweep_chart's filter.
            for hit in &hits {
                assert!(
                    (9..=0x21).contains(&hit.kind),
                    "{name}: bit-26 payload on kind {} outside exe value-class kinds 9..=33",
                    hit.kind
                );
                let slot_1_based = hit.raw & 0xfff;
                assert!(
                    (1..=1000).contains(&slot_1_based),
                    "{name}: bit-26 1-based slot {slot_1_based} outside 1000-byte flag table"
                );
            }
        }
    }
}
