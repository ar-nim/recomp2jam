//! Direct archive-reader tests over synthetic bytes (no game data).
//!
//! The reader seam is [`o2jam_file::parse_opi`] plus
//! [`o2jam_file::parse_opi_slots`] plus
//! [`o2jam_file::opi_entry_body`]; the bytes come from the
//! test-support builder [`o2jam_file::test_archive::build_archive`].

use o2jam_file::{opi_entry_body, parse_opi, parse_opi_slots, test_archive};

/// OPEN DEVIATION (synthetic `test_archive` builder checked through our own Rust reader).
/// Exe archive path `FUN_00475990` (VA `0x475990`, file `0x75990`) registers
/// `Image\Avatar.opa`, `Image\Interface1.opi`, `Image\Playing1.opi` via `FUN_00408940`
/// (path-string setter, file `0x8940`) and opens them in `FUN_0040a5e0` (`PackingFile.cpp`,
/// file `0xa5e0`, `0x10` header read); it does not call `parse_opi`/`test_archive` and its
/// `OpiEntry` fields are not proven equal to `test_archive::build_archive`'s synthetic layout.
/// Live chain: `main.rs::run_play` -> shell art load -> `load_archive_sprite_for_stage`
/// (`avatar.rs:1050`) -> `parse_opi` + `opi_entry_body`; here input bytes are synthetic builder output.
/// next evidence step: build a minimal `.opi` fixture from the exe's own `PackingFile` writer/reader
/// layout (trace the table reader after `FUN_0040a5e0`'s `0x10` header read) and confirm the exe
/// reads `a.ojs`/`b.txt` bodies at the same offsets (#905, #916).
/// Evidence: ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3,
/// ev_e3d2a87f9aa690e8f14383f40c8e110c93e7b09655d8a160c04152ddfcc658c2.
#[test]
fn valid_archive_lists_chosen_entries_with_bodies() {
    let archive = test_archive::build_archive(&[
        ("a.ojs", b"hello".as_slice()),
        ("b.txt", b"world!".as_slice()),
    ]);
    let entries = parse_opi(&archive).unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].name, "a.ojs");
    assert_eq!(entries[1].name, "b.txt");
    assert_eq!(opi_entry_body(&archive, &entries[0]).unwrap(), b"hello");
    assert_eq!(opi_entry_body(&archive, &entries[1]).unwrap(), b"world!");
}

/// OPEN DEVIATION (`TooShort` error variant is our Rust bounds check, not exe's).
/// Exe open routine `FUN_0040a5e0` (VA `0x40a5e0`, file `0xa5e0`) ignores the byte count from
/// `FUN_004069b0` (`ReadFile` wrapper returning bytes read, `0` on failure, never throwing)
/// for its `0x10` header read and returns `void` — an 8-byte file is NOT rejected at open.
/// Its `0x32` `FUN_005a35c0` popup fires ONLY on an empty filename string (first byte NUL);
/// open failure of a non-empty filename goes via `FUN_005a8840`/`FUN_00478c50(0x10)` with
/// no `FUN_005a35c0` popup. Both `parse_opi` and `parse_opi_slots` return our `TooShort` `<16`.
/// Live chain: `main.rs::run_play` -> `load_archive_sprite_for_stage` (`avatar.rs:1050`, uses
/// `parse_opi` and discards error detail via `.ok()?`) -> `parse_opi_slots`.
/// Evidence: ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba,
/// ev_184f6c2203acd3eb4cb26a574ffaf53539e5fe65d9d7b4ca0f94273b7c572477.
/// next evidence step: trace how the post-`0x10` directory reader consumes a short/unfilled
/// header buffer and run an 8-byte `Interface1.opi` in a scratch Wine root to record the
/// downstream `FUN_00478c50(0x10)`/crash outcome (#905, #916).
#[test]
fn truncated_header_fails_as_too_short() {
    let archive = test_archive::build_archive(&[("a.ojs", b"hello".as_slice())]);
    let cut = &archive[..8];
    assert!(matches!(
        parse_opi(cut),
        Err(o2jam_file::FileError::TooShort(_))
    ));
    assert!(matches!(
        parse_opi_slots(cut),
        Err(o2jam_file::FileError::TooShort(_))
    ));
}

/// OPEN DEVIATION (`Truncated` on u32::MAX slot count is our checked-mul/add guard).
/// Fresh trace: `FUN_0040a5e0` reads the 0x10 header via `FUN_004069b0`, which ignores
/// the returned byte count (ev_1757a30bef10ce803ea425f663d5510f8180acf6e7691aa77de0d80c83e1b975).
/// The 0x98-stride table is not loaded at open: `FUN_0040a9c0` seeks
/// `count * -0x98` from the end with `FUN_00406ca0` (SetFilePointer) and streams `count`
/// rows via `FUN_004069b0`, again ignoring short reads (ev_a349f31c1b8617627af317031d4941634ef3d006d35ad26c86595f6d4ab22b1e).
/// A corrupt count has no error return; it makes lookups miss (or loop). Our
/// `parse_opi_slots` multiplies slot count by 152 (`0x98`) with checked math and
/// returns `Truncated` before reading rows.
/// Live chain: `main.rs::run_play` -> `load_archive_sprite_for_stage` (`avatar.rs:1050`) -> `parse_opi`.
/// Policy note: keep the strict parser guard unless an ADR chooses exe-style streaming;
/// next evidence step is that policy ruling (#905, #916).
#[test]
fn slot_count_past_end_fails_as_truncated() {
    let mut archive = test_archive::build_archive(&[("a.ojs", b"hello".as_slice())]);
    test_archive::set_slot_count(&mut archive, u32::MAX);
    assert!(matches!(
        parse_opi(&archive),
        Err(o2jam_file::FileError::Truncated { .. })
    ));
}

/// OPEN DEVIATION (`Truncated` on `size = u32::MAX` body extent is our Rust bounds guard).
/// Exe entry read path is not shown to check `data_offset + size <= file_len` or to surface a
/// `FileError::Truncated`; `FUN_0040a5e0` (VA `0x40a5e0`, file `0xa5e0`) returns `void` and
/// signals non-empty open failure via `FUN_005a8840`/`FUN_00478c50(0x10)` (no `FUN_005a35c0`)
/// (ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3). Note our
/// `read_opi_slot` also checks `reserved_size` bounds — a rule of our parser not pinned here.
/// Live chain: `main.rs::run_play` -> `load_archive_sprite_for_stage` (`avatar.rs:1050`) -> `parse_opi`.
/// next evidence step: decompile `PackingFile`'s entry-read/seek helper (called by archive sprite
/// loads after `FUN_004797d0`/`FUN_0040a5e0`) and pin its `data_offset`/`size` handling (#905, #916).
#[test]
fn body_size_past_end_fails_as_truncated() {
    let mut archive = test_archive::build_archive(&[("a.ojs", b"hello".as_slice())]);
    test_archive::set_first_entry_size(&mut archive, u32::MAX);
    assert!(matches!(
        parse_opi(&archive),
        Err(o2jam_file::FileError::Truncated { .. })
    ));
}

/// OPEN DEVIATION (`build_corrupt_archive` is our own test helper; `.is_err()` is weak).
/// Asserts only `parse_opi(...).is_err()` on whatever `test_archive::build_corrupt_archive()`
/// mutates — no named field or error variant is pinned, and no exe function is called.
/// Exe archive open path (`FUN_0040a5e0` at VA `0x40a5e0`, file `0xa5e0`, non-empty open
/// failure via `FUN_005a8840`/`FUN_00478c50(0x10)`) is the relevant exe context
/// (ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3).
/// Live chain: `main.rs::run_play` -> `load_archive_sprite_for_stage` (`avatar.rs:1050`) -> `parse_opi`.
/// next evidence step: make `build_corrupt_archive` corruption explicit in this test (name the
/// exact mutated field and expected `FileError` variant, or drop as redundant with
/// `slot_count_past_end_fails_as_truncated`) and trace the exe directory reader (#905, #916).
#[test]
fn corrupt_variant_fails_to_parse() {
    let archive = test_archive::build_corrupt_archive();
    assert!(parse_opi(&archive).is_err());
}
