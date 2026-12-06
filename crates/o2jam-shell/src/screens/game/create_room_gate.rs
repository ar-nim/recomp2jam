//! The song-record scan the Room CREATE press runs before it mounts the
//! create-room sheet.
//!
//! Oracle: OTwo.exe 7.55, sha256
//! `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
//! Ghidra 12.2 via REA. The arm is case `0x13200007` of `FUN_0048fd20`
//! (VA `0x48fdd7`, file `0x8fdd7`); the instruction listing is
//! `ev_82127e1c6a3204659978bcd65db3abcb240dc96c24b108282b7bbb7203b8965a`,
//! the decompiled view
//! `ev_6cd1a0c49edb031afaf295c1ab2c78d7b552ce56efa9978bc7bcc464cada1ecc`.
//! The prose spec is `docs/parity/room-live-input-statics.md` §
//! Create-room button.

use super::super::side::SelectMusicSong;

/// Availability bit `3`: the chart file is installed
/// (`docs/music-availability.md` §1; the scan's first AND, file
/// `0x8feab`).
pub const INSTALLED_FLAG: u32 = 0x8;

/// Chart bit the scan demands: the difficulty table's first entry, the
/// dword at VA `0x680724` (file `0x280724`), which reads `1` (Easy) in
/// the shipped image (read
/// `ev_5b0d959f1569c17677435d86a006230bf2c210bcf0565f4b4f684afc1d9e606d`;
/// the neighbouring entries are `2` and `4`). The scan ANDs the record
/// word with this single dword, so a record carrying only the Normal or
/// Hard chart bit is refused.
pub const CREATE_ROOM_CHART_MASK: u32 = 0x1;

/// Availability dword one staged catalog row stands for. The exe keeps
/// one word per record; our model splits it into the install scan's
/// answer (`installed`, bit `3`) and the chart bits (`charts`, bits
/// `0`-`2`).
fn record_flags(song: &SelectMusicSong) -> u32 {
    let installed = if song.installed { INSTALLED_FLAG } else { 0 };
    installed | u32::from(song.charts.bits())
}

/// Whether one song record passes the scan: installed **and** carrying
/// the demanded chart bit. The exe tests the two bits as separate ANDs
/// on the same word, so neither half alone opens the sheet.
fn record_opens_create_room(song: &SelectMusicSong) -> bool {
    let flags = record_flags(song);
    flags & INSTALLED_FLAG != 0 && flags & CREATE_ROOM_CHART_MASK != 0
}

/// Whether any staged catalog record passes the scan. The exe walks the
/// whole container and stops at the first match; a container with no
/// record refuses, which is the case the refusal notice covers.
pub(crate) fn catalog_opens_create_room(songs: &[SelectMusicSong]) -> bool {
    songs.iter().any(record_opens_create_room)
}

#[cfg(test)]
mod scan_tests {
    use o2jam_file::{ChartMask, SONG_TABLE_STRIDE};

    use super::super::super::side::{staged_song, MyRoomNotice};
    use super::*;

    /// The exe's record geometry: the divide literal `0x1b4` at file
    /// `0x8fe23` (the song table's stride, `docs/music-availability.md`
    /// §1 — not the room list's `0xb4`) and the availability dword at
    /// record `+0x15c` (load VA `0x48fea4`, file `0x8fea4`). Our rows
    /// carry the two halves of that word, not the container bytes, so
    /// nothing in the port walks records; the geometry is pinned here
    /// for any port that later reads the container itself.
    const SONG_RECORD_STRIDE: usize = SONG_TABLE_STRIDE;
    const SONG_RECORD_FLAGS_OFFSET: usize = 0x15c;

    /// One catalog row with the two availability halves staged
    /// independently, the shape the exe packs into one word.
    fn record(installed: bool, charts: ChartMask) -> SelectMusicSong {
        let mut song = staged_song(757);
        song.installed = installed;
        song.charts = charts;
        song
    }

    /// The scan's constants as the shipped image states them. A port
    /// that widens the mask to "any chart", moves the flags offset or
    /// walks the room list's stride fails here.
    #[test]
    fn the_song_record_constants_match_the_exe_scan() {
        assert_eq!(
            SONG_RECORD_STRIDE, 0x1b4,
            "the divide literal at file 0x8fe23"
        );
        assert_eq!(SONG_RECORD_STRIDE, 436, "one record is 436 bytes");
        assert_eq!(
            SONG_RECORD_FLAGS_OFFSET, 0x15c,
            "the availability dword sits at record + 0x15c"
        );
        assert_eq!(INSTALLED_FLAG, 0x8, "bit 3 is the installed flag");
        assert_eq!(INSTALLED_FLAG.trailing_zeros(), 3, "bit 3, not bit 0");
        assert_eq!(
            CREATE_ROOM_CHART_MASK, 0x1,
            "the dword at VA 0x680724 reads 1 in the image"
        );
    }

    /// The per-record truth table: the exe demands both bits, and the
    /// chart half is the Easy bit alone.
    #[test]
    fn only_an_installed_easy_chart_record_opens_the_create_sheet() {
        assert!(
            record_opens_create_room(&record(true, ChartMask::ALL)),
            "installed with all three charts passes"
        );
        assert!(
            record_opens_create_room(&record(true, ChartMask::from_bits(0x1))),
            "the Easy chart bit alone passes"
        );
        assert!(
            !record_opens_create_room(&record(false, ChartMask::ALL)),
            "a record whose files are missing is refused"
        );
        assert!(
            !record_opens_create_room(&record(true, ChartMask::NONE)),
            "an installed record with no chart bit is refused"
        );
        assert!(
            !record_opens_create_room(&record(true, ChartMask::from_bits(0x2))),
            "Normal-only is refused: the mask is the Easy entry, not 0x7"
        );
        assert!(
            !record_opens_create_room(&record(false, ChartMask::from_bits(0x2))),
            "neither half alone opens the sheet"
        );
    }

    /// The catalog walk: one passing record is enough, an empty or
    /// unplayable container refuses.
    #[test]
    fn the_scan_opens_only_when_one_staged_record_passes() {
        let playable = record(true, ChartMask::ALL);
        let missing = record(false, ChartMask::ALL);
        assert!(!catalog_opens_create_room(&[]), "an empty list refuses");
        assert!(
            !catalog_opens_create_room(&[missing.clone(), missing.clone()]),
            "no passing record refuses"
        );
        assert!(
            catalog_opens_create_room(&[missing, playable]),
            "the scan stops at the first passing record"
        );
    }

    /// The refusal caption is the 34 CP949 bytes at file `0x247e58`
    /// (read `ev_52f757c5a1c7f790d2c172f3fb7d7d994bd8fba2de3c7a07c2e9df075e577587`),
    /// with the terminator left out.
    #[test]
    fn the_refusal_notice_carries_the_exe_literal() {
        let message = MyRoomNotice::CreateRoomWithoutSong.message();
        let literal: [u8; 34] = [
            0xB0, 0xEE, 0xC0, 0xCC, 0x20, 0xBE, 0xF8, 0xC0, 0xCC, 0xB4, 0xC2, 0x20, 0xB0, 0xD4,
            0xC0, 0xD3, 0xC0, 0xBB, 0x20, 0xC7, 0xD2, 0x20, 0xBC, 0xF6, 0x20, 0xBE, 0xF8, 0xBD,
            0xC0, 0xB4, 0xCF, 0xB4, 0xD9, 0x2E,
        ];
        assert_eq!(
            message, literal,
            "the caption is the exe literal byte for byte"
        );
        assert_eq!(message.len(), 34, "34 bytes, no terminator");
    }
}
