//! Pretty printer for `.ojm` music containers.
//!
//! Uses only the verified `o2jam-file` parsers (`parse_m30`,
//! `parse_new_variant_entries`, `parse_omc`); no new parsing logic
//! lives here. Each parser that succeeds contributes one section, so
//! ambiguous files show every coherent view instead of guessing.

use o2jam_file::{OjmSample, OjmTables};

/// Render a full `dump-ojm` report for one file's bytes.
pub fn format_ojm_report(file_label: &str, bytes: &[u8]) -> anyhow::Result<String> {
    let mut lines = vec![format!(
        "{file_label}: OJM container magic=\"{}\" file_bytes={}",
        magic_token(bytes),
        bytes.len()
    )];
    let mut showed_any_section = false;
    if let Ok(samples) = o2jam_file::parse_m30(bytes) {
        lines.extend(m30_section_lines(&samples));
        showed_any_section = true;
    }
    if let Ok(tables) = o2jam_file::parse_new_variant_entries(bytes) {
        if !tables.mode2.is_empty() || !tables.mode3.is_empty() {
            lines.extend(new_variant_section_lines(&tables));
            showed_any_section = true;
        }
    }
    match o2jam_file::parse_omc(bytes) {
        Ok(samples) => {
            if !showed_any_section || !samples.is_empty() {
                lines.extend(old_omc_section_lines(&samples));
                showed_any_section = true;
            }
        }
        Err(parse_error) => {
            if !showed_any_section {
                return Err(anyhow::anyhow!("no OJM view parsed: {parse_error}"));
            }
        }
    }
    if !showed_any_section {
        lines.push("variant: unrecognised (no parser accepted the bytes)".to_string());
    }
    lines.push(String::new());
    Ok(lines.join("\n"))
}

/// First up-to-four bytes as lossy text, for the header line.
/// Trailing NUL padding (`M30\0`, `OMC\0`) is stripped so the
/// label reads as the bare container tag.
fn magic_token(bytes: &[u8]) -> String {
    let end = bytes.len().min(4);
    let prefix = match bytes.get(..end) {
        Some(window) => window,
        None => &[],
    };
    String::from_utf8_lossy(prefix)
        .trim_end_matches('\0')
        .to_owned()
}

/// Section for M30 inline entries with sample ids.
fn m30_section_lines(samples: &[OjmSample<'_>]) -> Vec<String> {
    let mut lines = vec![
        "variant: M30 inline entries (52-byte entries, OGG bodies)".to_string(),
        format!(
            "samples: {} ({}B total)",
            samples.len(),
            stream_total(samples)
        ),
    ];
    for sample in samples {
        lines.push(format!(
            "  id={} size={}B codec=ogg name={}",
            sample_id_token(sample.sample_id),
            sample.data.len(),
            sample.name
        ));
    }
    lines
}

/// Section for new-variant mode-2/mode-3 entry tables.
fn new_variant_section_lines(tables: &OjmTables) -> Vec<String> {
    let mut lines = vec![
        "variant: new-variant tables (mode2 0x38-byte / mode3 0x24-byte)".to_string(),
        format!("mode2 entries: {}", tables.mode2.len()),
    ];
    for (index, entry) in tables.mode2.iter().enumerate() {
        lines.push(format!(
            "  [mode2 {index}] name={} size={}B off={} fmt={} ch={} rate={} bitrate={} align={} bits={} codec=pcm16",
            entry.name,
            entry.size,
            entry.data_offset,
            entry.audio_format,
            entry.num_channels,
            entry.sample_rate,
            entry.bit_rate,
            entry.block_align,
            entry.bits_per_sample
        ));
    }
    lines.push(format!("mode3 entries: {}", tables.mode3.len()));
    for (index, entry) in tables.mode3.iter().enumerate() {
        lines.push(format!(
            "  [mode3 {index}] name={} size={}B off={} codec=ogg",
            entry.name, entry.size, entry.data_offset
        ));
    }
    lines.push(format!(
        "stream inventory: {} entries ({}B declared)",
        tables.mode2.len().saturating_add(tables.mode3.len()),
        declared_total(tables)
    ));
    lines
}

/// Section for old-variant OMC inline entries (no sample ids).
fn old_omc_section_lines(samples: &[OjmSample<'_>]) -> Vec<String> {
    let mut lines = vec![
        "variant: old OMC inline entries (36-byte entries, OGG bodies)".to_string(),
        format!(
            "samples: {} ({}B total)",
            samples.len(),
            stream_total(samples)
        ),
    ];
    for sample in samples {
        lines.push(format!(
            "  size={}B codec=ogg name={}",
            sample.data.len(),
            sample.name
        ));
    }
    lines
}

/// Printable sample id (`-` when the variant carries none).
fn sample_id_token(sample_id: Option<u32>) -> String {
    match sample_id {
        Some(id) => id.to_string(),
        None => "-".to_string(),
    }
}

/// Summed OGG body bytes across parsed samples.
fn stream_total(samples: &[OjmSample<'_>]) -> usize {
    samples.iter().map(|s| s.data.len()).sum()
}

/// Summed declared body bytes across both new-variant tables.
fn declared_total(tables: &OjmTables) -> u64 {
    let mut total: u64 = 0;
    for entry in tables.mode2.iter().chain(tables.mode3.iter()) {
        total = total.saturating_add(u64::from(entry.size));
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m30_entry_bytes(name: &str, size: u32, sample_id: u16) -> Vec<u8> {
        let mut entry = vec![0u8; 52];
        entry[..name.len()].copy_from_slice(name.as_bytes());
        entry[32..36].copy_from_slice(&size.to_le_bytes());
        entry[44..46].copy_from_slice(&sample_id.to_le_bytes());
        entry
    }

    fn m30_fixture() -> Vec<u8> {
        let mut blob = vec![0u8; 28];
        blob[..4].copy_from_slice(b"M30\0");
        blob[12..16].copy_from_slice(&2u32.to_le_bytes());
        blob[16..20].copy_from_slice(&28u32.to_le_bytes());
        blob.extend_from_slice(&m30_entry_bytes("kick", 8, 3));
        blob.extend_from_slice(b"OggSdata");
        blob.extend_from_slice(&m30_entry_bytes("mr1", 8, 980));
        blob.extend_from_slice(b"OggSmore");
        blob
    }

    fn omc_entry_bytes(name: &str, size: u32) -> Vec<u8> {
        let mut entry = vec![0u8; 36];
        entry[..name.len()].copy_from_slice(name.as_bytes());
        entry[32..36].copy_from_slice(&size.to_le_bytes());
        entry
    }

    fn old_omc_fixture() -> Vec<u8> {
        // Exe OMC 20-byte header: u16 mode-2 count at +4, u16 mode-3 count at +6,
        // u32 mode-2 offset at +8, u32 mode-3 offset at +12 (real BGM.ojm uses
        // counts 0 / 10 and offsets 20 / 20).
        let mut blob = vec![0u8; 20];
        blob[..4].copy_from_slice(b"OMC\0");
        blob[4..6].copy_from_slice(&0u16.to_le_bytes());
        blob[6..8].copy_from_slice(&2u16.to_le_bytes());
        blob[8..12].copy_from_slice(&20u32.to_le_bytes());
        blob[12..16].copy_from_slice(&20u32.to_le_bytes());
        blob.extend_from_slice(&omc_entry_bytes("bgRoom", 8));
        blob.extend_from_slice(b"OggSdata");
        blob.extend_from_slice(&omc_entry_bytes("bgLogo", 8));
        blob.extend_from_slice(b"OggSlogo");
        blob
    }

    fn mode2_entry_bytes(name: &[u8], size: u32, channels: u16, rate: u32) -> Vec<u8> {
        let mut entry = vec![0u8; o2jam_file::MODE2_ENTRY_LEN];
        entry[..name.len()].copy_from_slice(name);
        entry[o2jam_file::MODE2_FORMAT_OFF..o2jam_file::MODE2_FORMAT_OFF + 2]
            .copy_from_slice(&1u16.to_le_bytes());
        entry[o2jam_file::MODE2_CHANNELS_OFF..o2jam_file::MODE2_CHANNELS_OFF + 2]
            .copy_from_slice(&channels.to_le_bytes());
        entry[o2jam_file::MODE2_RATE_OFF..o2jam_file::MODE2_RATE_OFF + 4]
            .copy_from_slice(&rate.to_le_bytes());
        let bitrate = rate
            .checked_mul(u32::from(channels))
            .and_then(|v| v.checked_mul(2))
            .unwrap_or(0);
        entry[o2jam_file::MODE2_BITRATE_OFF..o2jam_file::MODE2_BITRATE_OFF + 4]
            .copy_from_slice(&bitrate.to_le_bytes());
        entry[o2jam_file::MODE2_ALIGN_OFF..o2jam_file::MODE2_ALIGN_OFF + 2]
            .copy_from_slice(&channels.checked_mul(2).unwrap_or(0).to_le_bytes());
        entry[o2jam_file::MODE2_BITS_OFF..o2jam_file::MODE2_BITS_OFF + 2]
            .copy_from_slice(&16u16.to_le_bytes());
        entry[o2jam_file::MODE2_SIZE_OFF..o2jam_file::MODE2_SIZE_OFF + 4]
            .copy_from_slice(&size.to_le_bytes());
        entry
    }

    fn mode3_entry_bytes(name: &[u8], size: u32) -> Vec<u8> {
        let mut entry = vec![0u8; o2jam_file::MODE3_ENTRY_LEN];
        entry[..name.len()].copy_from_slice(name);
        entry[o2jam_file::MODE3_SIZE_OFF..o2jam_file::MODE3_SIZE_OFF + 4]
            .copy_from_slice(&size.to_le_bytes());
        entry
    }

    fn new_variant_fixture() -> Vec<u8> {
        let mut blob = vec![0u8; 20];
        blob[..4].copy_from_slice(b"OMC\0");
        blob[o2jam_file::MODE2_COUNT_OFF..o2jam_file::MODE2_COUNT_OFF + 2]
            .copy_from_slice(&1u16.to_le_bytes());
        blob[o2jam_file::MODE3_COUNT_OFF..o2jam_file::MODE3_COUNT_OFF + 2]
            .copy_from_slice(&1u16.to_le_bytes());
        blob[o2jam_file::MODE2_ENTRIES_OFF..o2jam_file::MODE2_ENTRIES_OFF + 4]
            .copy_from_slice(&20u32.to_le_bytes());
        let mode3_off = 20 + o2jam_file::MODE2_ENTRY_LEN + 16;
        let mode3_off_u32 = u32::try_from(mode3_off).unwrap_or(0);
        blob[o2jam_file::MODE3_ENTRIES_OFF..o2jam_file::MODE3_ENTRIES_OFF + 4]
            .copy_from_slice(&mode3_off_u32.to_le_bytes());
        blob.extend_from_slice(&mode2_entry_bytes(b"s1", 16, 1, 22050));
        blob.extend_from_slice(&[0xAA; 16]);
        blob.extend_from_slice(&mode3_entry_bytes(b"s2", 8));
        blob.extend_from_slice(&[0xBB; 8]);
        blob
    }

    /// OPEN DEVIATION (asserts our `o2jam-dump` report strings, not exe output).
    /// Fixture geometry is exe-consistent: `FUN_0054e930` (VA `0x54e930`, file `0x14e930`)
    /// reads `0x1c` (28) bytes of M30 header (first entry at byte 28 as here) and
    /// `FUN_0054eca0` (VA `0x54eca0`, file `0x14eca0`) reads `0x34` (52)-byte mode-1
    /// entries; sample slot field at `+0x2c` (44) is used by `FUN_005734e0` (file `0x1734e0`)
    /// (ev_06a7089a04d6da31d927af0c8aae37fba60279715564a916f9b8aad2127e3c23,
    /// ev_c707839c1b09a5d252df10e084f7eb6e9e68677360d6d2a83f7dc5c5a69bad5b). But strings
    /// like `"variant: M30"` and `"samples: 2 (16B total)"` are our CLI formatter's output.
    /// Live chain: `o2jam-dump` binary `main` (`src/main.rs:156`) -> `format_ojm_report`;
    /// `seam: pure diagnostic report formatter`.
    /// next evidence step: to pin loader parity rather than report text, assert parsed
    /// sample fields/slots from `parse_m30` against `FUN_005734e0`/`FUN_005703f0` slot rules (#916).
    #[test]
    fn m30_fixture_lists_ids_sizes_and_stream_total() {
        let report = format_ojm_report("m30.ojm", &m30_fixture()).unwrap();
        assert!(report.contains("magic=\"M30\""), "{report}");
        assert!(report.contains("variant: M30"), "{report}");
        assert!(report.contains("id=3"), "{report}");
        assert!(report.contains("id=980"), "{report}");
        assert!(report.contains("codec=ogg name=kick"), "{report}");
        assert!(report.contains("samples: 2 (16B total)"), "{report}");
    }

    /// WRONG TEST (fixed): there is only one OMC loader path in the exe —
    /// `FUN_0054ea90` -> `FUN_0054e7c0` (`OMC` at version 0 -> `0x20009`) ->
    /// `FUN_0054e930` -> `FUN_0054ebe0` / `FUN_0054eca0` (ev_882a1bb77135b9531f1863be005ed4fa067719a71005cb66c43ef8e93e99cb0a,
    /// ev_a5817cb713f962c1b1461a073ea3f4f17918c8b9867ecaa885c0e7384a0c3b26,
    /// ev_a45953a6bbf0f6042ba107783b935c5ebd06235f774f4fc817c08b1669dbfdc2,
    /// ev_fbc4570477b2c9c3c43033e5c916f0b8dd5bab17c9c1c4e77471eca77e129605,
    /// ev_92439b55fdcea23671b0a7c857fed430fe61224e509a91c340cf70eb7b1c532a).
    /// `FUN_0054e930` seeks to file offset 0 (`FUN_00412120(0)`, `FILE_BEGIN`,
    /// ev_5679dc94434bb9a199d0d38c348d6c3c0600661880be952e4a6afb0083a4f595) and
    /// exact-reads 20 (`0x14`) bytes: u16 mode-2 count at `+4`, u16 mode-3 count at `+6`,
    /// u32 offsets at `+8` and `+12`. `FUN_0054ebe0` seeks to the `+8` offset first
    /// (mode 2); mode-2 exhaustion seeks to `+12` and mode 3 reads 36-byte (`0x24`)
    /// entries — that stride is mode 3, not a separate legacy reader. `FUN_0054f7f0`
    /// only skips non-zero stream byte counts (`+0x144`); it reads no entries
    /// (ev_d5ff8e07ed08bb0edb3c62af0a23b02ccecdca8be6a74a9cbe8eefcd01999979,
    /// fresh re-read `ev_00ed63765d8e42057cef58960b8ea0cf413efff3b8c28f828d95ff32b90293b1`).
    /// The old 16-byte fixture had u16 `+4` = 0 and u16 `+6` = 0, so the exe reads
    /// ZERO samples from it while the test asserted 2. Rebuilt with the 20-byte
    /// header (mode-3 count 2 at `+6`, offsets 20 at `+8`/`+12`); mode-3 entries
    /// chain inline `[entry, body]` with `FUN_0054f7f0` skipping each body.
    /// Real `BGM.ojm` has counts `0`/`10`, offsets `20`/`20` and ten 36-byte mode-3
    /// slots at offset 20 (blank 36-byte size-0 slots included; size-0 slots carry
    /// no body bytes).
    /// Production WRONG CODE follow-up (explicit deviation, NOT fixed in this audit):
    /// `parse_omc` (`crates/o2jam-file/src/ojm.rs:779`, `check_omc_header` at `721-738`)
    /// accepts a 16-byte minimum (`off < 16`) where the exe requires a full 20-byte
    /// exact read (`FUN_00412620`, `bytes_read == requested`), and ignores the mode-3
    /// count at `+6`, walking entries to EOF instead of the exe's `index < count` loop.
    /// Next code step: pin `parse_omc` to a 20-byte header and mode-3 count bound (or
    /// record an ADR if `parse_omc` intentionally serves a non-exe legacy format).
    /// Report labels remain our tool's strings (`seam: pure diagnostic report formatter`).
    /// Live chain: `o2jam-dump` binary `main` (`src/main.rs:156`) -> `format_ojm_report`.
    /// next evidence step: fix or ADR-record the `parse_omc` header/count deviation above
    /// and add a `parse_omc` guard on a 16-byte-short header and a count-vs-EOF mismatch (#916).
    #[test]
    fn old_omc_fixture_lists_names_without_ids() {
        let report = format_ojm_report("bgm.ojm", &old_omc_fixture()).unwrap();
        assert!(report.contains("magic=\"OMC\""), "{report}");
        assert!(report.contains("variant: old OMC"), "{report}");
        assert!(report.contains("mode2 entries: 0"), "{report}");
        assert!(report.contains("mode3 entries: 2"), "{report}");
        assert!(report.contains("codec=ogg name=bgRoom"), "{report}");
        assert!(report.contains("codec=ogg name=bgLogo"), "{report}");
        assert!(report.contains("samples: 2 (16B total)"), "{report}");
    }

    /// OPEN DEVIATION (asserts our report text labels, not exe strings).
    /// Fixture geometry matches fresh `FUN_0054e930`/`FUN_0054eca0` reads (VA `0x54e930`/
    /// `0x54eca0`, files `0x14e930`/`0x14eca0`): u16 mode-2/mode-3 counts at header `+4`/`+6`
    /// (`+0x16c`/`+0x16e` from `+0x168` buffer), table offsets at `+8`/`+12` (exe seeks
    /// `+0x174` = buffer `+12` when switching from mode 2 to mode 3), mode-2 stride `0x38`
    /// (56) and mode-3 stride `0x24` (36) (ev_06a7089a04d6da31d927af0c8aae37fba60279715564a916f9b8aad2127e3c23).
    /// WAV param offsets (`rate=22050` etc.) come from `docs/file-formats/ojm.md` layout;
    /// the printed strings `"mode2 entries: 1"` and `"stream inventory: ..."` are ours.
    /// Live chain: `o2jam-dump` binary `main` (`src/main.rs:156`) -> `format_ojm_report`;
    /// `seam: pure diagnostic report formatter`.
    /// next evidence step: pin PCM16 decode parameters (`decode_new_variant_pcm` rate/channel
    /// fields) against a shipped mode-2 entry's audio output (or exe `FUN_0054d320` PCM path)
    /// instead of report substrings (#916).
    #[test]
    fn new_variant_fixture_lists_both_tables_with_audio_params() {
        let report = format_ojm_report("new.ojm", &new_variant_fixture()).unwrap();
        assert!(report.contains("variant: new-variant tables"), "{report}");
        assert!(report.contains("mode2 entries: 1"), "{report}");
        assert!(report.contains("mode3 entries: 1"), "{report}");
        assert!(report.contains("rate=22050"), "{report}");
        assert!(report.contains("name=s2"), "{report}");
        assert!(
            report.contains("stream inventory: 2 entries (24B declared)"),
            "{report}"
        );
    }

    /// OPEN DEVIATION (tool `anyhow::Result` error contract only; exe silent abort is settled).
    /// `format_ojm_report(b"ZZZZ....")` returns `Err(anyhow!("no OJM view parsed: ..."))`
    /// because our three Rust parsers reject 8-byte bytes. In the exe, sniffer
    /// `FUN_0054e7c0` (VA `0x54e7c0`, file `0x14e7c0`) returns descriptor `0` on unknown
    /// tag at version 0; `FUN_0054ea90` on sniffer `0` calls `FUN_0054eb10()` and returns
    /// `0` with NO popup (ev_882a1bb77135b9531f1863be005ed4fa067719a71005cb66c43ef8e93e99cb0a,
    /// fresh re-read `ev_00ed63765d8e42057cef58960b8ea0cf413efff3b8c28f828d95ff32b90293b1`).
    /// Both `FUN_0054ea90` callers (`FUN_005734e0` and `0x550db0`) close and return on `0`
    /// with no popup — silent load abort is statically pinned. The exe never returns
    /// `anyhow::Error` (`ev_06a7089a04d6da31d927af0c8aae37fba60279715564a916f9b8aad2127e3c23`).
    /// Live chain: `o2jam-dump` binary `main` (`src/main.rs:156`) -> `format_ojm_report` -> Err.
    /// next evidence step: pin the `o2jam-dump` CLI exit-code/stderr contract on
    /// `format_ojm_report` returning `Err` in `src/main.rs` (exe silent abort is settled, #916).
    #[test]
    fn garbage_bytes_report_an_error() {
        assert!(format_ojm_report("bad.ojm", b"ZZZZ....").is_err());
    }
}
