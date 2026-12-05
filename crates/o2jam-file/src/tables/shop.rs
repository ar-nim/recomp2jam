//! Avatar outfit sets, avatar shop items, and the jam gauge thresholds.
//!
//! Verified on real 7.55 files (docs/file-formats/opi.md).

use crate::{read_u32le, unknown_format, FileError};

/// Item ids per avatar set row.
pub const SET_INFO_ITEMS: usize = 5;

/// Untagged stat `u32`s per avatar set row (prices/bonuses TBD).
pub const SET_INFO_STATS: usize = 10;

/// Fixed `u32` block per avatar set row: id + group + items + stats.
const SET_INFO_FIXED_U32S: usize = 17;

/// Bytes before the first set row: `u32` count + reserved zeros.
const SET_INFO_ROWS_AT: usize = 81;

/// One avatar outfit set (`SetInfodata.ojs` row): set metadata plus
/// Korean name/description. Item ids reference the shop database
/// (`Itemdata_Korea.dat` — join TBD); stat semantics are OPEN.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetInfoRow {
    /// Set id (1-based on the real file).
    pub set_id: u32,
    /// Group word (high byte varies, low 3 bytes constant-ish; TBD).
    pub group: u32,
    /// Item ids in this set (0 = no item).
    pub items: [u32; SET_INFO_ITEMS],
    /// Untagged stat words.
    pub stats: [u32; SET_INFO_STATS],
    /// Korean set name (EUC-KR).
    pub name: String,
    /// Korean set description (EUC-KR).
    pub description: String,
}

/// A parsed `SetInfodata.ojs` table: set rows plus the unconsumed
/// tail. The real 7.55 file declares count 210 but holds 209 set
/// rows and a 260-byte promo footer of a different shape, so the
/// walk stops at the first row that no longer parses and the rest
/// stays available (docs/file-formats/opi.md).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetInfoTable {
    /// Set rows in file order.
    pub rows: Vec<SetInfoRow>,
    /// Bytes after the last parsed row.
    pub trailer_len: usize,
}

/// Decode one EUC-KR text field (`u32` byte length + bytes) at `off`;
/// returns the text and the offset after it.
fn read_table_text(bytes: &[u8], off: usize) -> Result<(String, usize), FileError> {
    let len = read_u32le(bytes, off)? as usize;
    let end = off.checked_add(4 + len).ok_or(FileError::Truncated {
        need: usize::MAX,
        have: bytes.len(),
    })?;
    if end > bytes.len() {
        return Err(FileError::Truncated {
            need: end,
            have: bytes.len(),
        });
    }
    let (text, _, had_errors) = encoding_rs::EUC_KR.decode(&bytes[off + 4..end]);
    if had_errors {
        return Err(unknown_format(&bytes[off..end.min(off + 64)]));
    }
    Ok((text.into_owned(), end))
}

/// Parse a `SetInfodata.ojs` avatar-set table with exact row
/// accounting: `u32` count, rows of 17 `u32` + pad byte + two
/// length-prefixed strings, ids expected 1-based in order.
/// Stops (instead of erroring) where the footer starts so the
/// declared-count overstatement stays representable.
///
/// # Errors
///
/// `FileError::TooShort` when no row parses at all, `FileError::UnknownFormat`
/// on undecodable text.
pub fn parse_set_info_table(bytes: &[u8]) -> Result<SetInfoTable, FileError> {
    let count = read_u32le(bytes, 0)? as usize;
    let mut rows = Vec::new();
    let mut off = SET_INFO_ROWS_AT;
    for expected in 1..=count {
        let row_end = off + SET_INFO_FIXED_U32S * 4 + 1;
        if row_end > bytes.len() {
            break;
        }
        let mut fixed = [0u32; SET_INFO_FIXED_U32S];
        for (i, slot) in fixed.iter_mut().enumerate() {
            *slot = read_u32le(bytes, off + i * 4)?;
        }
        if fixed[0] != expected as u32 {
            break;
        }
        let (name, after_name) = read_table_text(bytes, row_end)?;
        let (description, after_desc) = read_table_text(bytes, after_name)?;
        let mut items = [0u32; SET_INFO_ITEMS];
        items.copy_from_slice(&fixed[2..7]);
        let mut stats = [0u32; SET_INFO_STATS];
        stats.copy_from_slice(&fixed[7..17]);
        rows.push(SetInfoRow {
            set_id: fixed[0],
            group: fixed[1],
            items,
            stats,
            name,
            description,
        });
        off = after_desc;
    }
    if rows.is_empty() {
        return Err(FileError::TooShort(bytes.len()));
    }
    Ok(SetInfoTable {
        rows,
        trailer_len: bytes.len() - off,
    })
}

/// Sprite filename slots per avatar item row (variants across
/// genders/parts; per-slot meaning TBD).
pub const AVATAR_SPRITE_SLOTS: usize = 42;

/// Rows start after the header (`u32` count-plus-one + zeros).
const AVATAR_ROWS_AT: usize = 84;

/// Fixed bytes per avatar item row before the name.
const AVATAR_FIXED_LEN: usize = 30;

/// Purchase-currency class of one avatar shop row: the 7.55 catalog
/// record's byte `+0xd`, which the `Itemdata_Korea.dat` loader copies
/// from file row byte `+12` (`FUN_0052cff0` VA `0x52cff0` / file
/// `0x12cff0`, one-byte read into record `+0xd` at VA `0x52d249` /
/// file `0x12d249`, evidence
/// `ev_575d9d19e827b0a79ce6fc76d0cbed39853de577019c9b5be512c2f43733c442`).
/// The class names which of the record's two price words a cart record
/// may use: the row-table walk confirms it on all 1541 shipped rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemPurchaseKind {
    /// Both price words are zero: the row is not sold, no cart record.
    Unpriced,
    /// Gem price word only: a row pick adds a gem (`0x47`) cart record.
    GemOnly,
    /// Won price word only: a row pick adds a cash (`0x43`) record.
    CashOnly,
    /// Both price words set: a row pick opens the cart-add sheet, which
    /// asks gem or cash before any record is added.
    GemOrCash,
}

impl ItemPurchaseKind {
    /// Class of one catalog record byte `+0xd`; `None` for a byte the
    /// shipped table never uses, so an unknown class is never guessed.
    #[must_use]
    pub const fn from_catalog_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Unpriced),
            1 => Some(Self::GemOnly),
            2 => Some(Self::CashOnly),
            3 => Some(Self::GemOrCash),
            _ => None,
        }
    }
}

/// One avatar shop item (`Itemdata_Korea.dat` row): stats plus
/// Korean name/description plus 42 sprite filename slots. Sprite
/// stems resolve to `.ojs` bodies in `avatar.opa` (the table spells
/// `.oji`); per-slot selection semantics are OPEN.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvatarItemRow {
    /// Item id (1-based on the real file).
    pub item_id: u32,
    /// Item type code.
    pub item_type: u32,
    /// Price.
    pub price: u32,
    /// Raw param words (TBD).
    pub params: [u32; 4],
    /// Raw flag bytes (TBD).
    pub flags: (u8, u8),
    /// Korean item name (EUC-KR).
    pub name: String,
    /// Korean item description (EUC-KR).
    pub description: String,
    /// `(flag, filename)` sprite slots in file order.
    pub sprites: Vec<(u8, String)>,
}

impl AvatarItemRow {
    /// Currency class of the exe catalog record's byte `+0xd`; `None`
    /// when the row carries a class byte the shipped table never uses.
    #[must_use]
    pub const fn purchase_kind(&self) -> Option<ItemPurchaseKind> {
        ItemPurchaseKind::from_catalog_byte(self.flags.0)
    }

    /// Gem price word: catalog record `+0x10`, copied from file row
    /// bytes `+13..+16`. The 7.55 cart helper `FUN_0053ad10` (VA
    /// `0x53ad10`, file `0x13ad10`, evidence
    /// `ev_69e97f81ad5218f1d8c7e5a0056dcfd580bd127f4eb93eae6b06d4ff178e9f40`)
    /// writes it into the cart record's `+0x10` for currency `0x47`.
    #[must_use]
    pub const fn gem_price_word(&self) -> u32 {
        self.price
    }

    /// Won price word: catalog record `+0x14`, copied from file row
    /// bytes `+17..+20` (the row's second parsed param word). The same
    /// cart helper writes it into the cart record's `+0xc` for currency
    /// `0x43`.
    #[must_use]
    pub const fn won_price_word(&self) -> u32 {
        self.params[1]
    }

    /// Ring kind the 7.55 skill rings read as the owned record's first
    /// byte: `Itemdata_Korea.dat` row byte `+10`, the second byte of
    /// `params[0]`. The loader copies file bytes `+8`/`+9` then `+10`
    /// and `+11` into the in-memory record at `+8`, `+9`, `+10`, `+11`
    /// (`FUN_0052cff0` VA `0x52cff0`, file `0x12cff0`, evidence
    /// `ev_575d9d19e827b0a79ce6fc76d0cbed39853de577019c9b5be512c2f43733c442`), and the 2001 filler stores that byte as the
    /// owned record's `+0` (`FUN_0055a350` VA `0x55a350`, file
    /// `0x15a350`, evidence
    /// `ev_92deb3c524c55a5963b50f188fed61d9591a8e13bf404bb4ff1d25b665f9a1db`). Kind `8` is the
    /// super-manager ring whose selector notice is pinned at VA
    /// `0x649a58`.
    #[must_use]
    pub const fn ring_kind(&self) -> u8 {
        ((self.params[0] >> 16) & 0xFF) as u8
    }

    /// Ring category that picks the owned vector: `Itemdata_Korea.dat`
    /// row byte `+11`, the top byte of `params[0]`. The 2001 filler
    /// shifts it by four and adds the vector base `0x7795fc`, so only
    /// `0..=3` address a real list (`FUN_0055a350` file `0x15a350`);
    /// the shipped table uses `1..=3` for the three skill rings and
    /// `0` for every other item.
    #[must_use]
    pub const fn ring_category(&self) -> u8 {
        ((self.params[0] >> 24) & 0xFF) as u8
    }

    /// Costume bonuses inked by the 7.55 set-item card renderer.
    ///
    /// `FUN_00529230` prints record words `+0x24` and `+0x28` as the
    /// experience and jam-money percentages (REA `ev_ee6fcc7…fb`, file
    /// offsets `0x5294a0`/`0x5294ff`). The parser stores file bytes
    /// `+22` and `+26` inside the legacy `params`/`flags` fields, so
    /// rebuild those two words from the preserved prefix bytes.
    #[must_use]
    pub fn costume_bonus_percent(&self) -> (u32, u32) {
        let experience = (self.params[2] >> 8) | ((self.params[3] & 0xff) << 24);
        let jam_money = (self.params[3] >> 8) | (u32::from(self.flags.1) << 24);
        (experience, jam_money)
    }
}

/// A parsed `Itemdata_Korea.dat` table: item rows in file order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvatarItemTable {
    /// Item rows in file order.
    pub rows: Vec<AvatarItemRow>,
}

/// Parse an `Itemdata_Korea.dat` avatar-item table with exact
/// accounting: header (`u32` rows-plus-one, zeros), then rows of
/// 30 fixed bytes + two length-prefixed strings + 42 counted
/// filename slots, ids 1-based in order, landing exactly at EOF
/// (docs/file-formats/opi.md).
///
/// # Errors
///
/// `FileError::TooShort`/`Truncated` when rows overrun, `UnknownFormat`
/// when the row ids or declared count break sequence.
pub fn parse_avatar_item_table(bytes: &[u8]) -> Result<AvatarItemTable, FileError> {
    let mut rows = Vec::new();
    let mut off = AVATAR_ROWS_AT;
    while off < bytes.len() {
        if off + AVATAR_FIXED_LEN > bytes.len() {
            return Err(FileError::Truncated {
                need: off + AVATAR_FIXED_LEN,
                have: bytes.len(),
            });
        }
        let item_id = read_u32le(bytes, off)?;
        if item_id != rows.len() as u32 + 1 {
            return Err(unknown_format(&bytes[off..off + 4]));
        }
        let item_type = read_u32le(bytes, off + 4)?;
        let flag_a = bytes[off + 12];
        let price = read_u32le(bytes, off + 13)?;
        let params = [
            read_u32le(bytes, off + 8)?,
            read_u32le(bytes, off + 17)?,
            read_u32le(bytes, off + 21)?,
            read_u32le(bytes, off + 25)?,
        ];
        let flag_b = bytes[off + 29];
        let (name, after_name) = read_table_text(bytes, off + AVATAR_FIXED_LEN)?;
        let (description, after_desc) = read_table_text(bytes, after_name)?;
        let mut sprites = Vec::with_capacity(AVATAR_SPRITE_SLOTS);
        let mut cursor = after_desc;
        for _ in 0..AVATAR_SPRITE_SLOTS {
            if cursor + 5 > bytes.len() {
                return Err(FileError::Truncated {
                    need: cursor + 5,
                    have: bytes.len(),
                });
            }
            let flag = bytes[cursor];
            let (filename, next) = read_table_text(bytes, cursor + 1)?;
            sprites.push((flag, filename));
            cursor = next;
        }
        rows.push(AvatarItemRow {
            item_id,
            item_type,
            price,
            params,
            flags: (flag_a, flag_b),
            name,
            description,
            sprites,
        });
        off = cursor;
    }
    if rows.is_empty() {
        return Err(FileError::TooShort(bytes.len()));
    }
    let declared = read_u32le(bytes, 0)?;
    if declared != rows.len() as u32 + 1 {
        return Err(unknown_format(&bytes[..4.min(bytes.len())]));
    }
    Ok(AvatarItemTable { rows })
}

/// Parse a `JamTable.dat` gauge table: flat little-endian `u16`
/// combo thresholds (54 entries, `25..4800`, on the real 7.55 file;
/// docs/file-formats/opi.md). Requires a non-empty even length.
///
/// # Errors
///
/// `FileError::TooShort` on empty input, `FileError::UnknownFormat`
/// on odd lengths.
pub fn parse_jam_thresholds(bytes: &[u8]) -> Result<Vec<u16>, FileError> {
    if bytes.len() < 2 {
        return Err(FileError::TooShort(bytes.len()));
    }
    if !bytes.len().is_multiple_of(2) {
        return Err(unknown_format(bytes));
    }
    Ok(bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|w| u16::from_le_bytes(*w))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row_with_prefix_bytes(prefix: [u8; 30]) -> AvatarItemRow {
        AvatarItemRow {
            item_id: 1,
            item_type: 0,
            price: 0,
            params: [
                read_u32le(&prefix, 8).unwrap(),
                read_u32le(&prefix, 17).unwrap(),
                read_u32le(&prefix, 21).unwrap(),
                read_u32le(&prefix, 25).unwrap(),
            ],
            flags: (prefix[12], prefix[29]),
            name: String::new(),
            description: String::new(),
            sprites: Vec::new(),
        }
    }

    /// One parsed row through the real parser, so the file offsets the
    /// accessors claim are the offsets the parser reads.
    fn one_row_table(prefix: [u8; AVATAR_FIXED_LEN]) -> AvatarItemTable {
        let mut blob = 2u32.to_le_bytes().to_vec(); // rows-plus-one
        blob.extend_from_slice(&[0u8; 80]);
        blob.extend_from_slice(&prefix);
        blob.extend_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(&0u32.to_le_bytes());
        for _ in 0..AVATAR_SPRITE_SLOTS {
            blob.push(0);
            blob.extend_from_slice(&0u32.to_le_bytes());
        }
        parse_avatar_item_table(&blob).expect("synthetic single-row table parses")
    }

    fn prefix_with_id() -> [u8; AVATAR_FIXED_LEN] {
        let mut prefix = [0u8; AVATAR_FIXED_LEN];
        prefix[0..4].copy_from_slice(&1u32.to_le_bytes());
        prefix
    }

    #[test]
    fn purchase_kind_reads_the_class_byte_and_never_guesses() {
        // The class lives in the row's byte `+12`, which the loader
        // copies to catalog record `+0xd`.
        for (byte, kind) in [
            (0, ItemPurchaseKind::Unpriced),
            (1, ItemPurchaseKind::GemOnly),
            (2, ItemPurchaseKind::CashOnly),
            (3, ItemPurchaseKind::GemOrCash),
        ] {
            let mut prefix = prefix_with_id();
            prefix[12] = byte;
            assert_eq!(one_row_table(prefix).rows[0].purchase_kind(), Some(kind));
        }
        let mut prefix = prefix_with_id();
        prefix[12] = 4;
        assert_eq!(one_row_table(prefix).rows[0].purchase_kind(), None);
    }

    #[test]
    fn price_words_read_the_two_exe_record_offsets() {
        // Catalog record `+0x10` (gem) is file bytes `+13..+16`; record
        // `+0x14` (won) is file bytes `+17..+20`.
        let mut prefix = prefix_with_id();
        prefix[13..17].copy_from_slice(&9_500u32.to_le_bytes());
        prefix[17..21].copy_from_slice(&4_500u32.to_le_bytes());
        let table = one_row_table(prefix);
        assert_eq!(table.rows[0].gem_price_word(), 9_500);
        assert_eq!(table.rows[0].won_price_word(), 4_500);
    }

    #[test]
    fn installed_purchase_kinds_pair_with_exactly_one_price_word() {
        let Some(data_dir) = crate::data_root::pack_dir_for_test(
            &crate::data_root::install_root(),
            stringify!(installed_purchase_kinds_pair_with_exactly_one_price_word),
        ) else {
            return; // gate printed SKIP
        };
        let archive_path = data_dir.join("Image/avatar.opa");
        let archive = std::fs::read(&archive_path)
            .unwrap_or_else(|error| panic!("{}: {error}", archive_path.display()));
        let entries = crate::parse_opi(&archive).expect("installed avatar archive parses");
        let table_entry = crate::find_opi_entry(&entries, "Itemdata_Korea.dat")
            .expect("installed avatar archive carries the item table");
        let body = crate::opi_entry_body(&archive, table_entry).expect("item table in bounds");
        let table = parse_avatar_item_table(body).expect("item table parses");
        let mut counts = [0usize; 4];
        for row in &table.rows {
            let kind = row.purchase_kind().expect("shipped rows use a known kind");
            let (gem, won) = (row.gem_price_word(), row.won_price_word());
            let priced = (gem != 0, won != 0);
            let expected = match kind {
                ItemPurchaseKind::Unpriced => (false, false),
                ItemPurchaseKind::GemOnly => (true, false),
                ItemPurchaseKind::CashOnly => (false, true),
                ItemPurchaseKind::GemOrCash => (true, true),
            };
            assert_eq!(priced, expected, "item {} price words", row.item_id);
            counts[usize::from(row.flags.0)] += 1;
        }
        assert_eq!(table.rows.len(), 1541, "shipped item rows");
        assert_eq!(
            counts,
            [94, 351, 58, 1038],
            "unpriced / gem-only / cash-only / both rows on the shipped table"
        );
    }

    #[test]
    fn installed_new_arrival_rows_carry_the_exe_card_percentages() {
        let Some(data_dir) = crate::data_root::pack_dir_for_test(
            &crate::data_root::install_root(),
            stringify!(installed_new_arrival_rows_carry_the_exe_card_percentages),
        ) else {
            return; // gate printed SKIP
        };
        let archive_path = data_dir.join("Image/avatar.opa");
        let archive = std::fs::read(&archive_path)
            .unwrap_or_else(|error| panic!("{}: {error}", archive_path.display()));
        let entries = crate::parse_opi(&archive).expect("installed avatar archive parses");
        let table_entry = crate::find_opi_entry(&entries, "Itemdata_Korea.dat")
            .expect("installed avatar archive carries the item table");
        let body = crate::opi_entry_body(&archive, table_entry).expect("item table in bounds");
        let table = parse_avatar_item_table(body).expect("item table parses");
        for item_id in [1535, 1536, 1537, 1539, 1540, 1541] {
            let row = table
                .rows
                .iter()
                .find(|row| row.item_id == item_id)
                .expect("new-arrival row");
            assert_eq!(row.costume_bonus_percent(), (10, 10), "item {item_id}");
        }
    }

    #[test]
    fn costume_bonus_words_read_the_exe_pinned_prefix_offsets() {
        // The exe card renderer reads record `+0x24`/`+0x28`, which are
        // file bytes `+22`/`+26` of the 30-byte item prefix.
        let mut prefix = [0u8; 30];
        prefix[22] = 10; // experience percent
        prefix[26] = 20; // jam-money percent
        let row = row_with_prefix_bytes(prefix);
        assert_eq!(row.costume_bonus_percent(), (10, 20));
    }
}
