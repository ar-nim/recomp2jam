//! PE resource-directory reader for the exe `BINARY` payloads.
//!
//! Verified on `OTwo.exe` 7.55 (5,029,888 B, SHA-256
//! `83a04541…72c823b`): the playing screen loads raw pixel
//! payloads from resources of type name `"BINARY"` by numeric id
//! (`FUN_004e3340`, ev_09008c94: `FindResourceA(NULL, 0xaa,
//! "BINARY")` / `0x99`). This reader walks the same three-level
//! directory (type name -> id -> language -> data entry) over the
//! installed exe bytes; every offset is bounds-checked and any
//! malformed shape yields `None`.

use super::{read_u16le, read_u32le};

/// Resource type name the playing loader passes to
/// `FindResourceA` (`FUN_004e3340`, ev_09008c94).
pub const BINARY_RESOURCE_TYPE: &str = "BINARY";

/// Length of the `IMAGE_RESOURCE_DIRECTORY` header in bytes
/// (named/id entry counts at +12/+14).
const RESOURCE_DIR_HEADER_LEN: usize = 16;

/// One `IMAGE_DIRECTORY_ENTRY_RESOURCE` slot in the optional
/// header (RVA + size), after the PE32/PE32+ fixed part.
fn resource_directory_range(pe: &[u8], opt: usize) -> Option<(u32, u32)> {
    let magic = read_u16le(pe, opt).ok()?;
    let dirs_at = match magic {
        0x10b => opt.checked_add(96)?,  // PE32
        0x20b => opt.checked_add(112)?, // PE32+
        _ => return None,
    };
    let entry_at = dirs_at.checked_add(2 * 8)?;
    let rva = read_u32le(pe, entry_at).ok()?;
    let size = read_u32le(pe, entry_at.checked_add(4)?).ok()?;
    Some((rva, size))
}

/// Section table rows (`name`, virtual address, virtual size,
/// raw offset, raw size) starting at `at`.
fn sections(pe: &[u8], at: usize, count: u16) -> Option<Vec<(u32, u32, u32, u32)>> {
    let mut rows = Vec::with_capacity(usize::from(count));
    for index in 0..usize::from(count) {
        let row = at.checked_add(index.checked_mul(40)?)?;
        let vsize = read_u32le(pe, row.checked_add(8)?).ok()?;
        let vaddr = read_u32le(pe, row.checked_add(12)?).ok()?;
        let raw_size = read_u32le(pe, row.checked_add(16)?).ok()?;
        let raw_at = read_u32le(pe, row.checked_add(20)?).ok()?;
        rows.push((vaddr, vsize, raw_size, raw_at));
    }
    Some(rows)
}

/// File offset of `rva` under the section table, or `None` when
/// no section covers it.
fn rva_to_offset(rows: &[(u32, u32, u32, u32)], rva: u32) -> Option<usize> {
    for &(vaddr, vsize, raw_size, raw_at) in rows {
        let span = vsize.max(raw_size);
        if (vaddr..vaddr.checked_add(span)?).contains(&rva) {
            let delta = rva.checked_sub(vaddr)?;
            return usize::try_from(raw_at.checked_add(delta)?).ok();
        }
    }
    None
}

/// UTF-16LE name string at file offset `at` (length word first),
/// narrowed to ASCII; non-ASCII names never match `"BINARY"`.
fn resource_name(pe: &[u8], at: usize) -> Option<String> {
    let len = usize::from(read_u16le(pe, at).ok()?);
    let mut name = String::with_capacity(len);
    for index in 0..len {
        let unit = read_u16le(pe, at.checked_add(2)?.checked_add(index.checked_mul(2)?)?).ok()?;
        name.push(char::from_u32(u32::from(unit))?);
    }
    Some(name)
}

/// Directory entries at `dir_at` (absolute file offset):
/// `(named/id word, target word)` pairs.
fn directory_entries(pe: &[u8], dir_at: usize) -> Option<Vec<(u32, u32)>> {
    let named = usize::from(read_u16le(pe, dir_at.checked_add(12)?).ok()?);
    let ids = usize::from(read_u16le(pe, dir_at.checked_add(14)?).ok()?);
    let mut entries = Vec::with_capacity(named.checked_add(ids)?);
    for index in 0..named.checked_add(ids)? {
        let row = dir_at
            .checked_add(RESOURCE_DIR_HEADER_LEN)?
            .checked_add(index.checked_mul(8)?)?;
        let name = read_u32le(pe, row).ok()?;
        let target = read_u32le(pe, row.checked_add(4)?).ok()?;
        entries.push((name, target));
    }
    Some(entries)
}

/// The data payload of PE resource `(type name "BINARY", id)`,
/// first language entry — the same slice the exe's
/// `LockResource` hands its loaders (`FUN_004e3340`,
/// ev_09008c94). `None` for any malformed or absent shape.
#[must_use]
pub fn binary_resource(pe: &[u8], id: u16) -> Option<&[u8]> {
    let pe_at = usize::try_from(read_u32le(pe, 0x3c).ok()?).ok()?;
    if pe.get(pe_at..pe_at.checked_add(4)?)? != b"PE\0\0" {
        return None;
    }
    let coff = pe_at.checked_add(4)?;
    let section_count = read_u16le(pe, coff.checked_add(2)?).ok()?;
    let opt_size = usize::from(read_u16le(pe, coff.checked_add(16)?).ok()?);
    let opt = coff.checked_add(20)?;
    let (rsrc_rva, _rsrc_size) = resource_directory_range(pe, opt)?;
    let rows = sections(pe, opt.checked_add(opt_size)?, section_count)?;
    let rsrc_at = rva_to_offset(&rows, rsrc_rva)?;
    let type_entries = directory_entries(pe, rsrc_at)?;
    let type_entry = type_entries.iter().find(|&&(name, _)| {
        // A named type carries the high bit; its low bits are the
        // offset of the name string from the resource base.
        name & 0x8000_0000 != 0
            && rsrc_at
                .checked_add((name & 0x7fff_ffff) as usize)
                .and_then(|at| resource_name(pe, at))
                .is_some_and(|found| found.eq_ignore_ascii_case(BINARY_RESOURCE_TYPE))
    })?;
    let id_dir_at = rsrc_at.checked_add((type_entry.1 & 0x7fff_ffff) as usize)?;
    let id_entries = directory_entries(pe, id_dir_at)?;
    let id_entry = id_entries
        .iter()
        .find(|&&(name, _)| name & 0xffff == u32::from(id) && name & 0x8000_0000 == 0)?;
    let lang_dir_at = rsrc_at.checked_add((id_entry.1 & 0x7fff_ffff) as usize)?;
    let lang_entries = directory_entries(pe, lang_dir_at)?;
    let &(_, data_entry) = lang_entries.first()?;
    let data_at = rsrc_at.checked_add((data_entry & 0x7fff_ffff) as usize)?;
    let data_rva = read_u32le(pe, data_at).ok()?;
    let data_size = usize::try_from(read_u32le(pe, data_at.checked_add(4)?).ok()?).ok()?;
    let start = rva_to_offset(&rows, data_rva)?;
    pe.get(start..start.checked_add(data_size)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_u16(buf: &mut [u8], at: usize, value: u16) {
        buf[at..at + 2].copy_from_slice(&value.to_le_bytes());
    }

    fn put_u32(buf: &mut [u8], at: usize, value: u32) {
        buf[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }

    /// Minimal PE32 with one `.rsrc` section (RVA 0x1000, raw at
    /// 0x200): type name `"BINARY"`, id 170, one language, and a
    /// four-byte payload `DE AD BE EF` at RVA 0x10c0.
    fn synthetic_pe() -> Vec<u8> {
        let mut pe = vec![0u8; 0x400];
        put_u32(&mut pe, 0x3c, 0x80);
        pe[0x80..0x84].copy_from_slice(b"PE\0\0");
        let coff = 0x84;
        put_u16(&mut pe, coff + 2, 1); // one section
        put_u16(&mut pe, coff + 16, 0xe0); // opt header size
        let opt = coff + 20;
        put_u16(&mut pe, opt, 0x10b); // PE32
        let dirs = opt + 96;
        put_u32(&mut pe, dirs + 16, 0x1000); // resource RVA
        put_u32(&mut pe, dirs + 20, 0x100); // resource size
        let sec = opt + 0xe0;
        put_u32(&mut pe, sec + 8, 0x100); // virtual size
        put_u32(&mut pe, sec + 12, 0x1000); // virtual address
        put_u32(&mut pe, sec + 16, 0x100); // raw size
        put_u32(&mut pe, sec + 20, 0x200); // raw offset
                                           // Resource tree at file offset 0x200 (RVA 0x1000).
        let base = 0x200usize;
        put_u16(&mut pe, base + 12, 1); // one named type entry
        put_u32(&mut pe, base + 16, 0x8000_0080); // name string at +0x80
        put_u32(&mut pe, base + 20, 0x8000_0020); // id dir at +0x20
                                                  // "BINARY" UTF-16 at +0x80.
        put_u16(&mut pe, base + 0x80, 6);
        for (index, unit) in "BINARY".encode_utf16().enumerate() {
            put_u16(&mut pe, base + 0x82 + 2 * index, unit);
        }
        // Id dir at +0x20: one entry, id 170 -> lang dir at +0x40.
        put_u16(&mut pe, base + 0x20 + 14, 1);
        put_u32(&mut pe, base + 0x20 + 16, 170);
        put_u32(&mut pe, base + 0x20 + 20, 0x8000_0040);
        // Lang dir at +0x40: one entry -> data entry at +0x60.
        put_u16(&mut pe, base + 0x40 + 14, 1);
        put_u32(&mut pe, base + 0x40 + 16, 0x409);
        put_u32(&mut pe, base + 0x40 + 20, 0x60);
        // Data entry at +0x60: RVA 0x10c0, size 4.
        put_u32(&mut pe, base + 0x60, 0x10c0);
        put_u32(&mut pe, base + 0x64, 4);
        pe[0x2c0..0x2c4].copy_from_slice(&[0xDE, 0xAD, 0xBE, 0xEF]);
        pe
    }

    #[test]
    fn binary_resource_reads_the_synthetic_payload() {
        let pe = synthetic_pe();
        assert_eq!(
            binary_resource(&pe, 170),
            Some(&[0xDE, 0xAD, 0xBE, 0xEF][..])
        );
    }

    #[test]
    fn binary_resource_rejects_wrong_id_and_truncation() {
        let pe = synthetic_pe();
        assert_eq!(binary_resource(&pe, 153), None);
        assert_eq!(binary_resource(&pe[..0x40], 170), None);
        assert_eq!(binary_resource(&[], 170), None);
    }
}
