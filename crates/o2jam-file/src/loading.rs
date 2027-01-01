//! File-side of the lifecycle §9 loading gate (7.55).
//!
//! Thin wrappers over the verified parsers, one per exe gate step:
//! select validation (`0x5718b0`, file `0x1718b0`, ev `66e60d16…`),
//! staging (`0x4f8b80`, file `0xf8b80`, ev `d2a69b45…`),
//! OJN open/decrypt (`0x412180`, file `0x12180`, ev `011eab73…`),
//! codec format check (part of `0x54db40`/`0x54d460`, ev `0ee1373d…`/
//! `3f154198…`). The loading-screen handoff (`0x4e47a0`) lives in the
//! CLI layer (`recomp2jam::loading`), which arms the song clock.
//! Behavior only; no disassembly reproduced.

use std::path::{Path, PathBuf};

use super::{FileError, OjmEntry, OjnChartFile, OjnLevelSlice, OjnListEntry, OJN_LEVEL_COUNT};

/// In-exe song-table stride walked by the loading screen
/// (`0x4e47a0` song vector stride `0x1b4`).
pub const SONG_TABLE_STRIDE: usize = 0x1b4;

/// Staging root the exe creates (`.\Music`).
pub const MUSIC_DIR_NAME: &str = "Music";

/// Staging temp dir the exe creates (`.\Music\TEMP`).
pub const MUSIC_TEMP_DIR_NAME: &str = "TEMP";

/// Smallest select header the exe validator copies (file `0x1718b0`,
/// `ev_66e60d16…`; the size compare is against `0x12c`).
pub const EXE_SELECT_HEADER_LEN: usize = 0x12c;
/// Song id mask applied before the id compare (`and 0x0fffffff`).
pub const EXE_SELECT_ID_MASK: u32 = 0x0fff_ffff;
/// Exclusive bound on the last-measure dword at `+0x34 + level*4`.
pub const EXE_LAST_MEASURE_BOUND: u32 = 0x12d;
/// Version floor derived from the chart float (`+8`).
pub const EXE_OLD_FORMAT_VERSION_FLOOR: u16 = 0x1b;
/// Which of the exe's two validation arms a select lands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExeSelectVersion {
    /// `FUN_005718b0` returns 1 (refusal): derived >= `0x1b` and
    /// `FUN_005758e0` accepted the key field. `FUN_00571d60` frees the
    /// chart on this arm.
    Refused,
    /// `FUN_005718b0` takes its `0x6d`-stride song-table/Tutorial walk
    /// (the only arm that stores `+0x830` and returns 0): either the
    /// derived word is below `0x1b` or `FUN_005758e0` rejected the key
    /// field. Our caller has no copy of that table, so it stays OPEN.
    TableCheckOpen,
}

/// The eight-word table at VA `0x680104` read by FUN_005758e0
/// (ev_2f008b1b…).
const EXE_KEY_CHECK_TABLE: [u16; 8] = [
    0x35e7, 0xe57b, 0x69b3, 0xc67d, 0xebe3, 0x6bd7, 0xd395, 0xbdec,
];

/// Replay `FUN_005758e0` (ev_7777e704…, assembly ev_fa9db9df…): the
/// key field at +76 must agree with the derived version word and the
/// id-indexed table xor. True makes `FUN_005718b0` return 1 (refusal).
fn exe_key_check_passes(bytes: &[u8], derived: u16) -> Result<bool, FileError> {
    let key = super::read_u32le(bytes, 76)?;
    let low = (key & 0xffff) as u16;
    if (0x1b..=0x1c).contains(&derived) {
        if low != 0x1b {
            return Ok(false);
        }
    } else if derived >= 0x1d && low != derived {
        return Ok(false);
    }
    let id = super::read_u32le(bytes, 0)? as usize;
    let high = (key >> 16) as u16;
    Ok(high ^ EXE_KEY_CHECK_TABLE[id % 8] == low)
}

/// Replay the validator's header gates on raw chart bytes before a
/// file opens (`FUN_005718b0`, file `0x1718b0`, ev_1a58ed8f…).
///
/// Fresh exe read: the validator rejects a short header, a tag at +4
/// that is not `"ojn"`, an id mismatch (it masks the REQUESTED id only
/// and compares the stored id raw), or a last measure at or past
/// `0x12d`. It derives `ceil(version*10 - 0.9)` (FUN_005f7b40,
/// ev_da428251…; FISTP then truncates an already-integer value) and
/// walks its song table when that word is below `0x1b` or
/// `FUN_005758e0` fails. When derived >= `0x1b` and the key check
/// passes, `FUN_005718b0` returns 1 (refusal; `FUN_00571d60` frees the
/// chart) — the keyed arm is not a success arm (ev_e2c24017…,
/// ev_f6c96b0e…). The refusal dialog itself is not reached from this
/// call on the pinned chain (`docs/parity/loading-statics-dossier.md`).
///
/// # Errors
///
/// `FileError::Truncated` for a short header, `FileError::UnknownFormat`
/// for a bad tag or id.
pub fn check_exe_select_header(
    bytes: &[u8],
    requested_id: u32,
    level: usize,
) -> Result<ExeSelectVersion, FileError> {
    // New-format charts arrive reversed and XORed; the exe checks the
    // decrypted header, as `parse_ojn` does.
    let plain = super::decrypt_ojn_new_format(bytes)?;
    let bytes = plain.as_slice();
    if bytes.len() < EXE_SELECT_HEADER_LEN {
        return Err(FileError::Truncated {
            need: EXE_SELECT_HEADER_LEN,
            have: bytes.len(),
        });
    }
    if !bytes[4..8].eq_ignore_ascii_case(b"ojn\0") {
        return Err(FileError::UnknownFormat {
            magic: bytes[4..8].to_vec(),
        });
    }
    let stored_id = super::read_u32le(bytes, 0)?;
    if stored_id != requested_id & EXE_SELECT_ID_MASK {
        return Err(FileError::UnknownFormat {
            magic: stored_id.to_le_bytes().to_vec(),
        });
    }
    if level >= OJN_LEVEL_COUNT {
        return Err(FileError::Truncated {
            need: level + 1,
            have: OJN_LEVEL_COUNT,
        });
    }
    let last_measure = super::read_u32le(bytes, 0x34 + level * 4)?;
    if last_measure >= EXE_LAST_MEASURE_BOUND {
        return Err(FileError::Truncated {
            need: last_measure as usize,
            have: EXE_LAST_MEASURE_BOUND as usize,
        });
    }
    let version = super::read_f32le(bytes, 8)?;
    let derived = (f64::from(version) * 10.0 - 0.9).ceil() as i64 as i32 as u16;
    if derived < EXE_OLD_FORMAT_VERSION_FLOOR || !exe_key_check_passes(bytes, derived)? {
        Ok(ExeSelectVersion::TableCheckOpen)
    } else {
        Ok(ExeSelectVersion::Refused)
    }
}

/// Validate a song select against the song table.
///
/// Mirrors `0x5718b0`: the candidate must name a real song entry
/// (id mask) and a real difficulty slot; anything else is rejected
/// before any file opens.
///
/// # Errors
///
/// `FileError::UnknownFormat` for song id `0` or no table match,
/// `FileError::Truncated` for a difficulty slot outside
/// `0..OJN_LEVEL_COUNT`.
pub fn validate_selection<'a>(
    song_id: u32,
    level: usize,
    catalog: &'a [OjnListEntry<'a>],
) -> Result<&'a OjnListEntry<'a>, FileError> {
    if level >= OJN_LEVEL_COUNT {
        return Err(FileError::Truncated {
            need: level,
            have: OJN_LEVEL_COUNT,
        });
    }
    if song_id == 0 {
        return Err(FileError::UnknownFormat {
            magic: song_id.to_le_bytes().to_vec(),
        });
    }
    catalog
        .iter()
        .find(|entry| entry.song_id == song_id && entry.is_song())
        .ok_or_else(|| FileError::UnknownFormat {
            magic: song_id.to_le_bytes().to_vec(),
        })
}

/// Build the staged extract name for a selected song.
///
/// `FUN_004f8b80` (ev_0d44ad69…) formats `"%s%d_%d"` with the
/// literal `"o2ma"` at `0x64ba00`, the low word of the queue entry,
/// and its high word when nonzero; the path prefix is the literal
/// `"MUSIC\Temp\"` at `0x64ba38` (ev_62b1d516…).
#[must_use]
pub fn stage_extract_name(_ojm_file: &str, song_id: u32, level: usize) -> String {
    let stem = format!("o2ma{song_id}");
    if level == 0 {
        format!("MUSIC\\Temp\\{stem}")
    } else {
        format!("MUSIC\\Temp\\{stem}_{level}")
    }
}

/// Staging directories the exe ensures exist (`.\Music` +
/// `.\Music\TEMP`, `0x4f8b80`). Pure paths; creation stays caller-side.
#[must_use]
pub fn stage_dirs(base: &Path) -> (PathBuf, PathBuf) {
    let music = base.join(MUSIC_DIR_NAME);
    let temp = music.join(MUSIC_TEMP_DIR_NAME);
    (music, temp)
}

/// Open an `.ojn` chart buffer: decrypt plus header plus slice walk.
///
/// Mirrors `0x412180` with its guarded wrappers (`0x412890` /
/// `0x412a50`): the `parse_ojn` header read must agree with the
/// `parse_ojn_levels` slice walk or the open fails.
///
/// # Errors
///
/// Whatever `parse_ojn` / `parse_ojn_levels` report on bad input.
pub fn open_chart(bytes: &[u8]) -> Result<(OjnChartFile, Vec<OjnLevelSlice>), FileError> {
    let header = super::parse_ojn(bytes)?;
    let slices = super::parse_ojn_levels(bytes)?;
    Ok((header, slices))
}

/// Check one bank entry's sample format before decode.
///
/// Mirrors the `0x54d460` gate: only 8/16-bit mono/stereo streams
/// enter the decoder (`DISTRIBUTOR`-tagged path).
///
/// # Errors
///
/// `FileError::UnknownFormat` (entry bytes as context) when the
/// channel count or bit depth falls outside the exe's `1/2` and
/// `8/16` checks.
pub fn validate_sample_format(entry: &OjmEntry) -> Result<(), FileError> {
    if entry.num_channels != 1 && entry.num_channels != 2 {
        return Err(FileError::UnknownFormat {
            magic: entry.name.bytes().take(4).collect(),
        });
    }
    if entry.bits_per_sample != 8 && entry.bits_per_sample != 16 {
        return Err(FileError::UnknownFormat {
            magic: entry.name.bytes().take(4).collect(),
        });
    }
    Ok(())
}

/// Check decoded PCM channel count before it enters the bank.
///
/// Mirrors the `0x54d460` post-decode gate: only mono/stereo
/// streams play. Mode-3 splits and OGG bodies carry no header
/// params, so they gate here instead of at [`validate_sample_format`].
///
/// # Errors
///
/// `FileError::UnknownFormat` when `channels` is not 1 or 2.
pub fn validate_decoded_channels(channels: u8) -> Result<(), FileError> {
    if channels == 1 || channels == 2 {
        Ok(())
    } else {
        Err(FileError::UnknownFormat {
            magic: vec![channels],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog_blob() -> Vec<u8> {
        // OJNList.dat exe layout: count word + `.ojn`-header record.
        let mut blob = 1u32.to_le_bytes().to_vec();
        let mut record = vec![0u8; 300];
        record[0..4].copy_from_slice(&757u32.to_le_bytes());
        record[4..7].copy_from_slice(b"ojn");
        record[8..12].copy_from_slice(&2.9f32.to_le_bytes());
        record[16..20].copy_from_slice(&124f32.to_le_bytes());
        record[236..247].copy_from_slice(b"o2ma757.ojm");
        blob.extend_from_slice(&record);
        blob
    }

    fn catalog() -> Vec<OjnListEntry<'static>> {
        // Leak-free: parse from a leaked blob so entries borrow static.
        let owned: &'static [u8] = Box::leak(catalog_blob().into_boxed_slice());
        super::super::parse_ojn_list(owned).unwrap()
    }

    fn exe_select_header() -> Vec<u8> {
        let mut bytes = vec![0u8; EXE_SELECT_HEADER_LEN];
        bytes[0..4].copy_from_slice(&757u32.to_le_bytes());
        bytes[4..8].copy_from_slice(b"ojn\0");
        bytes[8..12].copy_from_slice(&2.9f32.to_le_bytes());
        bytes[0x34..0x38].copy_from_slice(&100u32.to_le_bytes());
        bytes
    }

    // Fresh exe reads: FUN_005718b0 (ev_1a58ed8f…) rejects a short
    // header, the tag at +4, an id mismatch (the REQUESTED id is
    // masked, the stored id is compared raw), and last measure >=0x12d;
    // it derives ceil(version*10-0.9) and calls FUN_005758e0
    // (ev_7777e704…, assembly ev_fa9db9df…): a passing key check returns
    // refusal, and the table/Tutorial walk is the only success arm.
    // seam: pure header gate before any file opens; the song-table walk
    // itself stays OPEN here (TableCheckOpen).
    #[test]
    fn loading_refusal_comes_from_the_pinned_chart_gate() {
        assert_eq!(EXE_SELECT_HEADER_LEN, 0x12c);
        assert_eq!(EXE_SELECT_ID_MASK, 0x0fff_ffff);
        assert_eq!(EXE_LAST_MEASURE_BOUND, 0x12d);
        assert_eq!(EXE_OLD_FORMAT_VERSION_FLOOR, 0x1b);
        // A 2.9 header with key field 0 fails FUN_005758e0's key check,
        // so the exe walks its song table.
        assert_eq!(
            check_exe_select_header(&exe_select_header(), 757, 0).unwrap(),
            ExeSelectVersion::TableCheckOpen
        );
        // ceil(2.9*10 - 0.9) = ceil(28.1) = 29 = 0x1d, so a key low of
        // 0x1b no longer passes the key check and the validator takes
        // the table walk.
        let mut old_word = exe_select_header();
        old_word[76..80].copy_from_slice(&0x6bcc_001bu32.to_le_bytes());
        assert_eq!(
            check_exe_select_header(&old_word, 757, 0).unwrap(),
            ExeSelectVersion::TableCheckOpen
        );
        // A header that really passes FUN_005758e0: derived 0x1d,
        // key low 0x1d, high 0x6bd7 ^ 0x1d = 0x6bca. The validator
        // returns 1 (refusal), not a slice-index store.
        let mut keyed = exe_select_header();
        keyed[76..80].copy_from_slice(&0x6bca_001du32.to_le_bytes());
        assert_eq!(
            check_exe_select_header(&keyed, 757, 0).unwrap(),
            ExeSelectVersion::Refused
        );
        // ceil(2.95*10 - 0.9) = ceil(28.6) = 29 = 0x1d too; the 0x1c-keyed
        // header (which truncation would have accepted) fails the key
        // check and takes the table walk.
        let mut truncated = old_word.clone();
        truncated[8..12].copy_from_slice(&2.95f32.to_le_bytes());
        assert_eq!(
            check_exe_select_header(&truncated, 757, 0).unwrap(),
            ExeSelectVersion::TableCheckOpen
        );

        let mut old = exe_select_header();
        old[8..12].copy_from_slice(&2.7f32.to_le_bytes());
        assert_eq!(
            check_exe_select_header(&old, 757, 0).unwrap(),
            ExeSelectVersion::TableCheckOpen
        );

        let mut past = exe_select_header();
        past[0x34..0x38].copy_from_slice(&0x12du32.to_le_bytes());
        assert!(check_exe_select_header(&past, 757, 0).is_err());

        // Only the requested id is masked; a high bit in the stored id
        // is a raw mismatch, while a high bit on the request is masked off.
        let mut masked = exe_select_header();
        masked[0..4].copy_from_slice(&(757u32 | 0x1000_0000).to_le_bytes());
        assert!(check_exe_select_header(&masked, 757, 0).is_err());
        assert!(check_exe_select_header(&exe_select_header(), 757 | 0x1000_0000, 0).is_ok());
        assert!(check_exe_select_header(&exe_select_header(), 758, 0).is_err());
        assert!(check_exe_select_header(&exe_select_header()[..299], 757, 0).is_err());
    }

    #[test]
    fn validation_accepts_a_known_song_and_slot() {
        let entries = catalog();
        let entry = validate_selection(757, 2, &entries).unwrap();
        assert_eq!(entry.song_id, 757);
    }

    #[test]
    fn validation_rejects_a_bad_difficulty_slot() {
        let entries = catalog();
        assert!(matches!(
            validate_selection(757, 3, &entries),
            Err(FileError::Truncated { .. })
        ));
    }

    #[test]
    fn validation_rejects_an_unknown_song_id() {
        let entries = catalog();
        assert!(matches!(
            validate_selection(9999, 0, &entries),
            Err(FileError::UnknownFormat { .. })
        ));
        assert!(matches!(
            validate_selection(0, 0, &entries),
            Err(FileError::UnknownFormat { .. })
        ));
    }

    #[test]
    fn staging_formats_the_temp_extract_name() {
        // FUN_004f8b80 (ev_0d44ad69…) formats "o2ma" + id + "_" +
        // variant under the literal "MUSIC\Temp\" (0x64ba38,
        // ev_62b1d516…).
        assert_eq!(
            stage_extract_name("o2ma757.ojm", 757, 2),
            "MUSIC\\Temp\\o2ma757_2"
        );
        assert_eq!(
            stage_extract_name("o2ma757.ojm", 757, 0),
            "MUSIC\\Temp\\o2ma757"
        );
    }

    #[test]
    fn staging_dirs_nest_temp_under_music() {
        let (music, temp) = stage_dirs(Path::new("base"));
        assert_eq!(music, Path::new("base").join("Music"));
        assert_eq!(temp, music.join("TEMP"));
    }

    #[test]
    fn open_parses_a_minimal_old_format_chart() {
        let mut blob = vec![0u8; 300];
        blob[0..4].copy_from_slice(&8888u32.to_le_bytes());
        blob[4..8].copy_from_slice(b"ojn\0");
        blob[8..12].copy_from_slice(&2.7f32.to_le_bytes());
        blob[64..68].copy_from_slice(&0u32.to_le_bytes());
        blob[68..72].copy_from_slice(&0u32.to_le_bytes());
        blob[72..76].copy_from_slice(&0u32.to_le_bytes());
        blob[284..288].copy_from_slice(&300u32.to_le_bytes());
        blob[288..292].copy_from_slice(&300u32.to_le_bytes());
        blob[292..296].copy_from_slice(&300u32.to_le_bytes());
        blob[296..300].copy_from_slice(&300u32.to_le_bytes());
        let (header, slices) = open_chart(&blob).unwrap();
        assert_eq!(header.song_id, 8888);
        assert_eq!(slices.len(), OJN_LEVEL_COUNT);
    }

    // OPEN: the exe's header gate at 0x54d460 checks channels 1/2 and
    // bits 8/16 (ev_5fdebaf6…); no post-decode channel gate was found in
    // the Vorbis path (ev_5e57f602…), so this check is our seam guard.
    // next evidence step: locate any post-decode channel rejection in the
    // sample dispatch or leave the guard labelled OPEN (#916).
    #[test]
    fn decoded_channels_accept_mono_and_stereo() {
        assert!(validate_decoded_channels(1).is_ok());
        assert!(validate_decoded_channels(2).is_ok());
        assert!(validate_decoded_channels(6).is_err());
    }

    #[test]
    fn codec_check_accepts_shipped_pcm_shapes() {
        let entry = OjmEntry {
            name: "s1".to_owned(),
            size: 8,
            data_offset: 0,
            audio_format: 1,
            num_channels: 2,
            sample_rate: 44100,
            bit_rate: 176400,
            block_align: 4,
            bits_per_sample: 16,
        };
        assert!(validate_sample_format(&entry).is_ok());
    }

    #[test]
    fn codec_check_rejects_surround_and_float_depths() {
        let base = OjmEntry {
            name: "s1".to_owned(),
            size: 8,
            data_offset: 0,
            audio_format: 1,
            num_channels: 1,
            sample_rate: 44100,
            bit_rate: 88200,
            block_align: 2,
            bits_per_sample: 16,
        };
        let surround = OjmEntry {
            num_channels: 6,
            ..base.clone()
        };
        assert!(validate_sample_format(&surround).is_err());
        let depth = OjmEntry {
            bits_per_sample: 24,
            ..base
        };
        assert!(validate_sample_format(&depth).is_err());
    }
}
