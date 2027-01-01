//! The `OJNList.dat` tail tables read by `FUN_00479f90`
//! (ev_4f54f38f…): table 8 (per-song marker word) and table 9
//! (per-song date records parsed by `FUN_0047b370`, ev_5275ebd1…).

use crate::{read_u32le, unknown_format, FileError};

/// Bytes per table-8 entry (`song_id` + marker word).
pub const OJN_PATCH_INDEX_ENTRY_LEN: usize = 8;

/// Bytes per table-9 date record.
pub const OJN_PATCH_RECORD_LEN: usize = 28;

/// 5-byte tag stored in every table-9 record (`+15..+20`).
pub const OJN_PATCH_TAG: [u8; 5] = [0x77, 0x30, 0xf7, 0x12, 0x00];

/// 4-byte magic in every table-9 record tail (`+20..+24`).
pub const OJN_PATCH_TAIL_MAGIC: [u8; 4] = *b";HD\0";

/// Constant word after the tail magic (`+24..+28`, 48401).
pub const OJN_PATCH_TAIL_CONST: u32 = 0xbd11;

/// One table-8 entry: song id plus its marker word. The loader
/// (`FUN_00479f90`, file `0x47b1fb`/`0x47b25b`) files the id at
/// song-record `+0x1ac` and the marker's low byte at `+0x1b0`; it does
/// not validate the marker value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OjnPatchIndexEntry {
    /// Song id this table row belongs to.
    pub song_id: u32,
    /// Raw marker word (`0x43f403`/`0x43f407` on the 7.55 file).
    pub marker: u32,
}

/// One table-9 date record: song id, `YYYY-MM-DD\0` date, the tag,
/// and the 8-byte tail (`;HD\0` + `0xbd11`). `FUN_0047b370`
/// (ev_5275ebd1…) tokenizes the date on `-` and stores the three
/// numbers as shorts at song-record `+0x164/+0x166/+0x168`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OjnPatchRecord {
    /// Song id this record belongs to.
    pub song_id: u32,
    /// Date text (up to the NUL in the 11-byte field).
    pub date: String,
    /// 5-byte tag at `+15`.
    pub tag: [u8; 5],
    /// 4-byte tail magic at `+20` (`;HD\0`).
    pub tail_magic: [u8; 4],
    /// Constant word at `+24` (`0xbd11`).
    pub tail_const: u32,
}

/// The table-9 date table in file order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OjnPatchSection {
    /// Date records in file order.
    pub records: Vec<OjnPatchRecord>,
}

/// Read one table-9 date record at `off`.
fn read_patch_record(bytes: &[u8], off: usize) -> Result<OjnPatchRecord, FileError> {
    let raw = bytes
        .get(off..off + OJN_PATCH_RECORD_LEN)
        .ok_or(FileError::Truncated {
            need: off + OJN_PATCH_RECORD_LEN,
            have: bytes.len(),
        })?;
    let date_bytes = &raw[4..15];
    let end = date_bytes
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(date_bytes.len());
    let date = core::str::from_utf8(&date_bytes[..end])
        .map(str::to_owned)
        .map_err(|_| unknown_format(raw))?;
    Ok(OjnPatchRecord {
        song_id: read_u32le(raw, 0)?,
        date,
        tag: raw[15..20].try_into().map_err(|_| unknown_format(raw))?,
        tail_magic: raw[20..24].try_into().map_err(|_| unknown_format(raw))?,
        tail_const: read_u32le(raw, 24)?,
    })
}

/// Parse table 8: `u32` count then `count` entries of
/// (`song_id`, `marker`). The count is the loader's loop bound.
///
/// # Errors
///
/// `FileError::TooShort` on empty input, `FileError::Truncated` on a
/// partial entry, `FileError::UnknownFormat` on trailing bytes.
pub fn parse_ojn_patch_index(bytes: &[u8]) -> Result<Vec<OjnPatchIndexEntry>, FileError> {
    if bytes.len() < 4 {
        return Err(FileError::TooShort(bytes.len()));
    }
    let count = read_u32le(bytes, 0)? as usize;
    let need =
        4usize
            .checked_add(count.checked_mul(OJN_PATCH_INDEX_ENTRY_LEN).ok_or(
                FileError::Truncated {
                    need: usize::MAX,
                    have: bytes.len(),
                },
            )?)
            .ok_or(FileError::Truncated {
                need: usize::MAX,
                have: bytes.len(),
            })?;
    if bytes.len() < need {
        return Err(FileError::Truncated {
            need,
            have: bytes.len(),
        });
    }
    if bytes.len() > need {
        return Err(unknown_format(bytes));
    }
    let mut entries = Vec::with_capacity(count.min(4096));
    let mut off = 4;
    for _ in 0..count {
        entries.push(OjnPatchIndexEntry {
            song_id: read_u32le(bytes, off)?,
            marker: read_u32le(bytes, off + 4)?,
        });
        off += OJN_PATCH_INDEX_ENTRY_LEN;
    }
    Ok(entries)
}

/// Parse table 9: `u32` count then `count` 28-byte date records.
///
/// # Errors
///
/// `FileError::TooShort` on a short count, `FileError::Truncated` on a
/// short record, `FileError::UnknownFormat` on trailing bytes or
/// non-UTF-8 date text.
pub fn parse_ojn_patch_section(bytes: &[u8]) -> Result<OjnPatchSection, FileError> {
    if bytes.len() < 4 {
        return Err(FileError::TooShort(bytes.len()));
    }
    let count = read_u32le(bytes, 0)? as usize;
    let need = 4usize
        .checked_add(
            count
                .checked_mul(OJN_PATCH_RECORD_LEN)
                .ok_or(FileError::Truncated {
                    need: usize::MAX,
                    have: bytes.len(),
                })?,
        )
        .ok_or(FileError::Truncated {
            need: usize::MAX,
            have: bytes.len(),
        })?;
    if bytes.len() < need {
        return Err(FileError::Truncated {
            need,
            have: bytes.len(),
        });
    }
    if bytes.len() > need {
        return Err(unknown_format(bytes));
    }
    let mut records = Vec::with_capacity(count.min(4096));
    let mut off = 4;
    for _ in 0..count {
        records.push(read_patch_record(bytes, off)?);
        off += OJN_PATCH_RECORD_LEN;
    }
    Ok(OjnPatchSection { records })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn patch_pair(song_id: u32, marker: u32) -> Vec<u8> {
        let mut pair = Vec::with_capacity(OJN_PATCH_INDEX_ENTRY_LEN);
        pair.extend_from_slice(&song_id.to_le_bytes());
        pair.extend_from_slice(&marker.to_le_bytes());
        pair
    }

    fn patch_record_bytes(song_id: u32, date: &str) -> Vec<u8> {
        let mut record = Vec::with_capacity(OJN_PATCH_RECORD_LEN);
        record.extend_from_slice(&song_id.to_le_bytes());
        let mut date_field = [0u8; 11];
        let bytes = date.as_bytes();
        let len = bytes.len().min(11);
        date_field[..len].copy_from_slice(&bytes[..len]);
        record.extend_from_slice(&date_field);
        record.extend_from_slice(&OJN_PATCH_TAG);
        record.extend_from_slice(&OJN_PATCH_TAIL_MAGIC);
        record.extend_from_slice(&OJN_PATCH_TAIL_CONST.to_le_bytes());
        record
    }

    fn date_table_blob(entries: &[(u32, &str)]) -> Vec<u8> {
        let mut blob = (entries.len() as u32).to_le_bytes().to_vec();
        for (song_id, date) in entries {
            blob.extend_from_slice(&patch_record_bytes(*song_id, date));
        }
        blob
    }

    #[test]
    fn patch_index_parses_markers_and_ids() {
        let mut blob = 2u32.to_le_bytes().to_vec();
        blob.extend_from_slice(&patch_pair(887, 0x43f403));
        blob.extend_from_slice(&patch_pair(886, 0x43f407));
        let entries = parse_ojn_patch_index(&blob).unwrap();
        assert_eq!(
            entries,
            vec![
                OjnPatchIndexEntry {
                    song_id: 887,
                    marker: 0x43f403
                },
                OjnPatchIndexEntry {
                    song_id: 886,
                    marker: 0x43f407
                },
            ]
        );
    }

    #[test]
    fn patch_index_keeps_unknown_marker_word() {
        // FUN_00479f90 stores the marker's low byte without validating
        // the marker value (ev_c4d3f92d…), so an unknown marker parses.
        let mut blob = 1u32.to_le_bytes().to_vec();
        blob.extend_from_slice(&patch_pair(886, 0x43f400));
        let entries = parse_ojn_patch_index(&blob).unwrap();
        assert_eq!(entries[0].marker, 0x43f400);
        assert_eq!(entries[0].song_id, 886);
    }

    #[test]
    fn patch_index_rejects_empty_and_partial_input() {
        assert!(matches!(
            parse_ojn_patch_index(&[]),
            Err(FileError::TooShort(_))
        ));
        let mut blob = 1u32.to_le_bytes().to_vec();
        blob.extend_from_slice(&[0x07; 7]);
        assert!(matches!(
            parse_ojn_patch_index(&blob),
            Err(FileError::Truncated { .. })
        ));
    }

    #[test]
    fn patch_section_parses_id_date_and_tail_words() {
        let blob = date_table_blob(&[(887, "2009-10-29"), (886, "2005-08-01")]);
        let section = parse_ojn_patch_section(&blob).unwrap();
        assert_eq!(section.records.len(), 2);
        assert_eq!(section.records[0].song_id, 887);
        assert_eq!(section.records[0].date, "2009-10-29");
        assert_eq!(section.records[0].tag, OJN_PATCH_TAG);
        assert_eq!(section.records[0].tail_magic, OJN_PATCH_TAIL_MAGIC);
        assert_eq!(section.records[0].tail_const, OJN_PATCH_TAIL_CONST);
        assert_eq!(section.records[1].date, "2005-08-01");
    }

    #[test]
    fn patch_section_requires_exact_count() {
        let blob = date_table_blob(&[(100, "2004-04-09")]);
        let section = parse_ojn_patch_section(&blob).unwrap();
        assert_eq!(section.records.len(), 1);
        assert_eq!(section.records[0].date, "2004-04-09");
    }

    #[test]
    fn patch_section_mirrors_real_record_shape() {
        // Real 7.55 shape: table 9 has 562 count-prefixed 28-byte date
        // records; every record carries the tag and the ;HD\0/0xbd11
        // tail bytes.
        let mut blob = 562u32.to_le_bytes().to_vec();
        for patch_id in (326..=887u32).rev() {
            blob.extend_from_slice(&patch_record_bytes(patch_id, "2004-04-09"));
        }
        let section = parse_ojn_patch_section(&blob).unwrap();
        assert_eq!(section.records.len(), 562);
        assert_eq!(section.records[0].song_id, 887);
        assert_eq!(section.records[561].song_id, 326);
        assert!(section
            .records
            .iter()
            .all(|record| record.tail_const == OJN_PATCH_TAIL_CONST));
    }

    #[test]
    fn patch_section_rejects_count_mismatch() {
        let mut blob = 9u32.to_le_bytes().to_vec();
        blob.extend_from_slice(&patch_record_bytes(886, "2009-10-29"));
        assert!(parse_ojn_patch_section(&blob).is_err());
    }

    #[test]
    fn patch_section_reads_tail_magic_and_const() {
        let mut blob = 1u32.to_le_bytes().to_vec();
        let mut record = patch_record_bytes(100, "2004-04-09");
        record[20..24].copy_from_slice(b"XXXX");
        record[24..28].copy_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(&record);
        let section = parse_ojn_patch_section(&blob).unwrap();
        assert_eq!(&section.records[0].tail_magic, b"XXXX");
        assert_eq!(section.records[0].tail_const, 0);
    }

    #[test]
    fn patch_section_preserves_non_constant_words() {
        // FUN_0047b370 tokenizes the date only and ignores the tail
        // (ev_0865e602…), so a non-constant tail word must parse and be
        // preserved rather than rejected.
        let mut blob = 1u32.to_le_bytes().to_vec();
        let mut record = patch_record_bytes(100, "2004-04-09");
        record[24..28].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        blob.extend_from_slice(&record);
        let section = parse_ojn_patch_section(&blob).unwrap();
        assert_eq!(section.records[0].tail_const, 0x1234_5678);
    }

    #[test]
    fn patch_section_preserves_date_and_tag_text() {
        let mut blob = 1u32.to_le_bytes().to_vec();
        let mut record = patch_record_bytes(100, "2004-04-09");
        record[15] = 0x00;
        blob.extend_from_slice(&record);
        let section = parse_ojn_patch_section(&blob).unwrap();
        assert_eq!(section.records[0].date, "2004-04-09");
        assert_eq!(section.records[0].tag[0], 0x00);
    }
}
