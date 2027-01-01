//! Local music availability (`docs/music-availability.md` §1).
//!
//! A song is available when its `o2ma<id>.ojn` file exists under the
//! install's `Music\` folder. The 7.55 client learns this from one
//! directory scan while it loads `OJNList.dat` (`FUN_0047c510`,
//! `FindFirstFileA` `\music\*.ojn`, VA `0x47c8ce`), stores ids through
//! `FUN_00540150` with bit `0x8000` (`FUN_00540130` stores the count),
//! and compares the catalog list with `DAT_0077cd38` in `FUN_0047ce40`
//! to write record `+0x12c`/`+0x130`
//! (`ev_87b21e7a071de2db46e9a992c94d0643fcd9fcf47e4b7b960d18ba89023497f6`,
//! `ev_600fbae7c2abdf151739de6a2d878db358f920a900a3093e7547dcd3726634a9`).
//! It never learns this from a server flag: the server can only
//! annotate a song the client already knows.
//!
//! [`installed_music`] is the pure half of that scan — a list of file
//! names in, the packed seat entries out. The `read_dir` adapter lives
//! at the shell edge (`o2jam_shell::music_install`).

use crate::ojn::OJN_LEVEL_COUNT;

/// Extension the scan matches (pattern VA `0x647a44`).
const CHART_EXT: &str = ".ojn";
/// Installed marker the scan ORs into the packed id (VA `0x47cbec`).
const INSTALLED_MARK: u16 = 0x8000;
/// Low 12 bits hold the music id (`seat+0x38+idx*4`, VA `0x540150`).
const ID_MASK: u16 = 0x0fff;
/// High-nibble shift of the variant/flag word (`seat+0x1038+idx*4`).
const VARIANT_SHIFT: u32 = 12;
/// Installed flag bit inside the variant nibble (§1: "installed flag
/// value is therefore `0x8`").
pub const INSTALLED_VARIANT_BIT: u8 = 0x8;
/// Tutorial's id, explicitly excluded by the exe scan (FUN_0047c510).
const TUTORIAL_SONG_ID: u32 = 0x22b8;

/// One entry of the local music seat, in the two-slot shape the exe
/// stores (§1): the id word and the variant/flag nibble.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstalledSong {
    /// Music id (`packed & 0x0fff`).
    pub id: u16,
    /// Variant nibble (`(packed & 0xf000) >> 12`). A file the scan
    /// found sets bit [`INSTALLED_VARIANT_BIT`], so its nibble is `8`.
    pub variant: u8,
}

impl InstalledSong {
    /// Seat entry for a music id the scan found on disk: the id packed
    /// with the installed mark, split back into its two seat slots.
    ///
    /// The id keeps only its low 12 bits — the exe's seat field is 12
    /// bits wide, so a larger number aliases onto the truncated id.
    #[must_use]
    pub fn installed(id: u16) -> Self {
        let packed = id | INSTALLED_MARK;
        Self {
            id: packed & ID_MASK,
            variant: u8::try_from(u32::from(packed & !ID_MASK) >> VARIANT_SHIFT).unwrap_or(0),
        }
    }

    /// Whether the entry carries the installed mark. Every entry a
    /// directory scan produces does; the flag is read back rather than
    /// assumed because the seat also holds entries from other sources.
    #[must_use]
    pub fn is_installed(self) -> bool {
        self.variant & INSTALLED_VARIANT_BIT != 0
    }
}

/// The local music seat (§1): one entry per `*.ojn` file the scan
/// found, in scan order, duplicates included — the exe appends one
/// entry per directory hit (`seat+0x34` count, VA `0x540130`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstalledMusic {
    songs: Vec<InstalledSong>,
}

impl InstalledMusic {
    /// Seat entries in scan order.
    #[must_use]
    pub fn songs(&self) -> &[InstalledSong] {
        &self.songs
    }

    /// Number of entries (the exe's seat count).
    #[must_use]
    pub fn len(&self) -> usize {
        self.songs.len()
    }

    /// Whether the scan found no chart file at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.songs.is_empty()
    }

    /// First seat entry for one music id, if the scan found it.
    #[must_use]
    pub fn entry(&self, id: u16) -> Option<InstalledSong> {
        self.songs.iter().copied().find(|song| song.id == id)
    }

    /// Whether a chart file for this song id is installed: the song
    /// table's `entry+0x15c` bit `0x8` (§1) in our terms.
    #[must_use]
    pub fn is_installed(&self, id: u16) -> bool {
        self.entry(id).is_some_and(InstalledSong::is_installed)
    }
}

/// Pack one directory listing of `Music\` into the seat (§1) without a
/// song-table range gate. Callers that mirror the 7.55 scan should use
/// [`installed_music_in_song_range`] with the loaded song table's
/// min/max ids (`FUN_0047c510`).
///
/// Names are matched like the Windows scan's `\music\*.ojn` pattern:
/// the `.ojn` extension is case-blind; the exe splits at the first
/// `.`, erases the first four characters, and parses the remainder with
/// `_atol` (ev_b08d678f…). Everything else (sound containers, a name
/// with no leading digits after the strip) stays out of the seat.
#[must_use]
pub fn installed_music<I, S>(names: I) -> InstalledMusic
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    pack_songs(names, None)
}

/// Exe-range variant of [`installed_music`]: `FUN_0047c510` accepts a
/// parsed id only when `min_id <= id <= max_id` and it is not the
/// Tutorial id `0x22b8` (ev_06489cc9…, ev_b08d678f…). The real caller
/// takes `min_id`/`max_id` from the loaded song table.
#[must_use]
pub fn installed_music_in_song_range<I, S>(names: I, min_id: u32, max_id: u32) -> InstalledMusic
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    pack_songs(names, Some((min_id, max_id)))
}

fn pack_songs<I, S>(names: I, range: Option<(u32, u32)>) -> InstalledMusic
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    InstalledMusic {
        songs: names
            .into_iter()
            .filter_map(|name| chart_id(name.as_ref(), range))
            .map(InstalledSong::installed)
            .collect(),
    }
}

/// Music id a file name names: extension `.ojn`, stem before the first
/// `.`, first four characters erased, then C `_atol` leading-digit parse
/// (FUN_0047c510, ev_b08d678f…). The range gate is applied when given.
fn chart_id(name: &str, range: Option<(u32, u32)>) -> Option<u16> {
    let plain = name.rsplit(['/', '\\']).next()?;
    if !plain
        .get(plain.len().saturating_sub(CHART_EXT.len())..)
        .is_some_and(|ext| ext.eq_ignore_ascii_case(CHART_EXT))
    {
        return None;
    }
    let stem = plain.split('.').next()?;
    let rest = stem.as_bytes().get(4..)?;
    let rest = core::str::from_utf8(rest).ok()?;
    let parsed = c_atol_prefix(rest)?;
    if let Some((min_id, max_id)) = range {
        if parsed < i64::from(min_id)
            || parsed > i64::from(max_id)
            || parsed == i64::from(TUTORIAL_SONG_ID)
        {
            return None;
        }
    }
    if !(0..=i64::from(u32::MAX)).contains(&parsed) {
        return None;
    }
    Some(parsed as u32 as u16)
}

/// C `atol` leading-number parse: skip ASCII whitespace, accept one
/// optional sign, consume decimal digits, and return `None` when no
/// digit was consumed.
fn c_atol_prefix(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    let mut negative = false;
    if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
        negative = bytes[index] == b'-';
        index += 1;
    }
    let start = index;
    let mut value = 0i64;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        value = value
            .saturating_mul(10)
            .saturating_add(i64::from(bytes[index] - b'0'));
        index += 1;
    }
    if index == start {
        return None;
    }
    Some(if negative { -value } else { value })
}

/// Per-difficulty chart presence, the song table's `entry+0x15c` bits
/// 0-2 (§1; mask table VA `0x680724` = `1`/`2`/`4` =
/// Easy/Normal/Hard).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChartMask(u8);

impl ChartMask {
    /// No playable chart (a song the install does not carry).
    pub const NONE: Self = Self(0);
    /// All three charts, the value the music-list handler stamps for a
    /// song the server lists (VA `0x561080`), and the set a local
    /// chart file provides.
    pub const ALL: Self = Self(0x7);

    /// Mask the low three bits (the reader's field is three bits wide).
    #[must_use]
    pub const fn from_bits(bits: u8) -> Self {
        Self(bits & 0x7)
    }

    /// Raw `entry+0x15c` chart bits.
    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// Whether the song has no chart at all.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Whether the chart at one difficulty slot is present.
    #[must_use]
    pub const fn has_chart(self, slot: usize) -> bool {
        slot < OJN_LEVEL_COUNT && self.0 & (1 << slot) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mixed listing the real `Music\` folder carries: charts plus
    /// sound containers and a non-chart sheet.
    fn listing() -> Vec<&'static str> {
        vec![
            "bgEffect.ojm",
            "o2ma757.ojn",
            "o2ma757.ojm",
            "o2ma758.ojn",
            "O2MA885.OJN",
            "O2MA999.OJN",
            "BGM.ojm",
        ]
    }

    #[test]
    fn scan_pattern_names_pack_the_installed_seat() {
        // §1 and FUN_0047c510 (ev_06489cc9…): each `*.ojn` hit in the
        // song-table id range packs its id with `or $0x8000`, the low
        // 12 bits land in `seat+0x38` and the high nibble in
        // `seat+0x1038`, so id 757 reads back as variant 8. Out-of-range
        // ids (999 > 887) are skipped by the exe's range gate.
        let seat = installed_music_in_song_range(listing(), 100, 887);
        assert_eq!(seat.len(), 3);
        assert_eq!(
            seat.songs(),
            [
                InstalledSong {
                    id: 757,
                    variant: 8
                },
                InstalledSong {
                    id: 758,
                    variant: 8
                },
                InstalledSong {
                    id: 885,
                    variant: 8
                },
            ]
        );
        assert!(seat.is_installed(757));
        assert!(seat.is_installed(885), "the pattern match is case-blind");
        assert!(!seat.is_installed(999), "outside the song table range");
        assert!(!seat.is_installed(760));
        assert_eq!(seat.entry(758).map(|song| song.id), Some(758));
        // The exe strips the first four stem bytes and uses _atol:
        // an arbitrary four-char prefix still yields the leading id.
        let odd = installed_music_in_song_range(["xxxx757.ojn", "o2ma758_9.ojn"], 100, 887);
        assert_eq!(
            odd.songs().iter().map(|s| s.id).collect::<Vec<_>>(),
            [757, 758]
        );
    }

    #[test]
    fn non_chart_names_stay_out_of_the_seat() {
        // The scan matches `\music\*.ojn` only: sound containers, an
        // id-less name, and a directory-prefixed miss contribute no
        // entry.
        let seat = installed_music(vec![
            "bgEffect.ojm",
            "o2ma.ojn",
            "o2maabc.ojn",
            "o2ma757.bnd",
            "",
        ]);
        assert!(seat.is_empty());
        assert!(!seat.is_installed(757));
    }

    #[test]
    fn variant_suffix_and_directory_prefix_keep_the_same_id() {
        // §4 names a downloaded chart `o2ma<id>_<variant>.ojn`; the id
        // comes from the digits before the underscore, and a full path
        // reduces to its file name first. Ids stay in the 7.55 song
        // table range (100..=887, ev_06489cc9…).
        let seat = installed_music_in_song_range(
            vec![r"Music\o2ma885_2.ojn", "Music/o2ma100_0.ojn"],
            100,
            887,
        );
        assert_eq!(seat.songs().len(), 2);
        assert_eq!(seat.songs()[0].id, 885);
        assert_eq!(seat.songs()[1].id, 100);
        assert!(seat.songs().iter().all(|song| song.is_installed()));
    }

    #[test]
    fn seat_holds_one_entry_per_file_and_masks_the_id_to_twelve_bits() {
        // The exe appends one seat entry per directory hit (count at
        // `seat+0x34` via FUN_00540130, ev_db70117e…), so duplicates
        // stay; out-of-range names (4096 > 887) are skipped by the scan
        // range gate. The seat packer itself masks to twelve bits
        // (FUN_00540150, ev_96ba577d…): 4096 packs to id 0 / variant 9.
        let seat = installed_music_in_song_range(
            vec!["o2ma757.ojn", "o2ma757.ojn", "o2ma4096.ojn"],
            100,
            887,
        );
        assert_eq!(seat.len(), 2);
        assert_eq!(seat.songs()[0], seat.songs()[1]);
        let aliased = InstalledSong::installed(4096);
        assert_eq!(aliased.id, 0);
        assert_eq!(aliased.variant, 9);
        assert!(aliased.is_installed());
    }

    #[test]
    fn seat_lookup_answers_by_id_not_by_position() {
        // Availability is a lookup by song id, not "the first entry":
        // a scan that finds 758 first still answers for 757, and an
        // empty listing answers no id at all.
        let seat = installed_music_in_song_range(vec!["o2ma758.ojn", "o2ma757.ojn"], 100, 887);
        assert_eq!(seat.songs()[0].id, 758, "scan order is kept");
        assert!(seat.is_installed(757));
        assert!(seat.is_installed(758));
        assert!(!seat.is_installed(759));
        let empty = installed_music(Vec::<String>::new());
        assert_eq!(empty, InstalledMusic::default());
        assert!(!empty.is_installed(757));
    }

    #[test]
    fn chart_mask_reads_the_three_difficulty_bits() {
        // §1's mask table: 1 = Easy, 2 = Normal, 4 = Hard; an
        // uninstalled song carries no chart bit at all.
        let all = ChartMask::ALL;
        assert_eq!(all.bits(), 0x7);
        assert!((0..OJN_LEVEL_COUNT).all(|slot| all.has_chart(slot)));
        assert!(!all.has_chart(OJN_LEVEL_COUNT));
        assert!(ChartMask::NONE.is_empty());
        let easy_only = ChartMask::from_bits(0xff);
        assert_eq!(easy_only.bits(), 0x7, "the reader's field is three bits");
        let normal = ChartMask::from_bits(2);
        assert!(normal.has_chart(1));
        assert!(!normal.has_chart(0));
    }
}
