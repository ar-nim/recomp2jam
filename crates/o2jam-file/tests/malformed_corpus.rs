//! Deterministic malformed-data corpus for the shipped file parsers (#905).
//!
//! Every case starts from a small synthetic but valid file, then applies
//! one named mutation: truncation, an over-long length/count, or a
//! bit-flipped structural marker. Each case must return a named
//! `FileError`; a panic or an `Ok` result fails the guard.
//!
//! No game data is read, so CI runs the corpus with `install-root/`
//! absent. Live caller chain: `cargo test --workspace` -> this test ->
//! the public parser entry points used by boot-time asset loading.
//! Exe failure behavior on corrupt data stays OPEN; see
//! `docs/file-formats/corpus.md` for the next evidence step.

use std::panic::{catch_unwind, AssertUnwindSafe};

use o2jam_file::{
    parse_avatar_item_table, parse_bnd, parse_control_list, parse_ojm, parse_ojn, parse_ojn_levels,
    parse_ojn_list, parse_opi, parse_set_info_table, FileError, OPI_ENTRY_LEN, OPI_HEADER_LEN,
    OPI_NAME_OFF, OPI_OFFSET_OFF, OPI_RESERVED_OFF, OPI_SIZE_OFF,
};

type ParseFn = fn(&[u8]) -> Result<(), FileError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mutation {
    Truncated,
    OverlongLength,
    BitFlippedMarker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NamedError {
    TooShort,
    UnknownFormat,
    Truncated,
}

impl NamedError {
    fn matches(self, error: &FileError) -> bool {
        matches!(
            (self, error),
            (Self::TooShort, FileError::TooShort(_))
                | (Self::UnknownFormat, FileError::UnknownFormat { .. })
                | (Self::Truncated, FileError::Truncated { .. })
        )
    }
}

struct MalformedCase {
    parser: &'static str,
    mutation: Mutation,
    bytes: Vec<u8>,
    parse: ParseFn,
    expected: NamedError,
}

impl MalformedCase {
    fn new(
        parser: &'static str,
        mutation: Mutation,
        bytes: Vec<u8>,
        parse: ParseFn,
        expected: NamedError,
    ) -> Self {
        Self {
            parser,
            mutation,
            bytes,
            parse,
            expected,
        }
    }

    fn assert_rejected(self) {
        let outcome = catch_unwind(AssertUnwindSafe(|| (self.parse)(&self.bytes)));
        let result =
            outcome.unwrap_or_else(|_| panic!("{} panicked on {:?}", self.parser, self.mutation));
        let error = match result {
            Ok(()) => panic!("{} silently accepted {:?}", self.parser, self.mutation),
            Err(error) => error,
        };
        assert!(
            self.expected.matches(&error),
            "{} on {:?} expected {:?}, got {error}",
            self.parser,
            self.mutation,
            self.expected
        );
    }
}

fn assert_accepted(parser: &'static str, bytes: &[u8], parse: ParseFn) {
    let outcome = catch_unwind(AssertUnwindSafe(|| parse(bytes)));
    let result = outcome.unwrap_or_else(|_| panic!("{parser} panicked on valid seed"));
    assert!(
        result.is_ok(),
        "{parser} rejected its valid seed: {result:?}"
    );
}

fn assert_all_rejected(cases: impl IntoIterator<Item = MalformedCase>) {
    for case in cases {
        case.assert_rejected();
    }
}

fn write_u16(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

fn write_u32(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

fn text_field(value: &[u8]) -> Vec<u8> {
    let length = u32::try_from(value.len()).expect("synthetic text field");
    let mut field = length.to_le_bytes().to_vec();
    field.extend_from_slice(value);
    field
}

fn parse_as_unit<T>(result: Result<T, FileError>) -> Result<(), FileError> {
    result.map(|_| ())
}

fn parse_control_bytes(bytes: &[u8]) -> Result<(), FileError> {
    let text = std::str::from_utf8(bytes).map_err(|_| FileError::UnknownFormat {
        magic: bytes.to_vec(),
    })?;
    parse_as_unit(parse_control_list(text))
}

fn opi_seed() -> Vec<u8> {
    let body = b"hello";
    let table_at = OPI_HEADER_LEN + body.len();
    let mut bytes = vec![0u8; table_at + OPI_ENTRY_LEN];
    write_u32(&mut bytes, 0, 2);
    write_u32(&mut bytes, 4, 1);
    bytes[OPI_HEADER_LEN..table_at].copy_from_slice(body);
    bytes[table_at] = 1;
    bytes[table_at + OPI_NAME_OFF..table_at + OPI_NAME_OFF + 5].copy_from_slice(b"a.ojs");
    write_u32(
        &mut bytes,
        table_at + OPI_OFFSET_OFF,
        u32::try_from(OPI_HEADER_LEN).expect("small fixture"),
    );
    write_u32(
        &mut bytes,
        table_at + OPI_SIZE_OFF,
        u32::try_from(body.len()).expect("small fixture"),
    );
    write_u32(
        &mut bytes,
        table_at + OPI_RESERVED_OFF,
        u32::try_from(body.len()).expect("small fixture"),
    );
    bytes
}

fn ojn_seed() -> Vec<u8> {
    let mut bytes = vec![0u8; 300];
    bytes[4..8].copy_from_slice(b"ojn\0");
    for offset in [284, 288, 292, 296] {
        write_u32(&mut bytes, offset, 300);
    }
    bytes
}

fn ojm_seed() -> Vec<u8> {
    let mut bytes = vec![0u8; 20 + 52 + 4];
    bytes[0..4].copy_from_slice(b"M30\0");
    write_u32(&mut bytes, 12, 1);
    write_u32(&mut bytes, 16, 20);
    bytes[24..28].copy_from_slice(b"key\0");
    write_u32(&mut bytes, 20 + 32, 4);
    bytes[72..76].copy_from_slice(b"OggS");
    bytes
}

fn omc_seed() -> Vec<u8> {
    let mut bytes = vec![0u8; 16 + 36 + 4];
    bytes[0..4].copy_from_slice(b"OMC\0");
    write_u32(&mut bytes, 12, 16);
    bytes[24..28].copy_from_slice(b"bgm\0");
    write_u32(&mut bytes, 16 + 32, 4);
    bytes[52..56].copy_from_slice(b"OggS");
    bytes
}

fn bnd_seed() -> Vec<u8> {
    let mut bytes = vec![0u8; 6];
    bytes[0..4].copy_from_slice(&[0xFF; 4]);
    bytes
}

fn control_list_seed() -> Vec<u8> {
    b"NUMBER_OF_STATE 0x01\nSTATE_OK 0x01\n{\nBOUND \"ok.bnd\"\nIDC_OK 0X00000001 \"ok.ojs\"\n}\n"
        .to_vec()
}

fn item_table_seed() -> Vec<u8> {
    let mut bytes = vec![0u8; 84];
    write_u32(&mut bytes, 0, 2);
    let mut row = vec![0u8; 30];
    write_u32(&mut row, 0, 1);
    row.extend(text_field(b"A"));
    row.extend(text_field(b"B"));
    for _ in 0..42 {
        row.push(0);
        row.extend(text_field(b""));
    }
    bytes.extend(row);
    bytes
}

fn set_info_seed() -> Vec<u8> {
    let mut bytes = vec![0u8; 81];
    write_u32(&mut bytes, 0, 1);
    let mut row = vec![0u8; 17 * 4 + 1];
    write_u32(&mut row, 0, 1);
    row.extend(text_field(b"A"));
    row.extend(text_field(b"B"));
    bytes.extend(row);
    bytes
}

fn song_list_seed() -> Vec<u8> {
    let mut bytes = vec![0u8; 300];
    bytes[8..11].copy_from_slice(b"ojn");
    bytes
}

/// OPEN DEVIATION (synthetic corpus pinning our `FileError` variants, not exe behavior).
/// Exe `FUN_0040a5e0` (`PackingFile.cpp`, VA `0x40a5e0`, file `0xa5e0`) calls `FUN_005a35c0`
/// (`0x32`) ONLY when the path string's first byte is NUL (empty filename). With a
/// non-empty filename whose `FUN_004068b0` open fails, it takes basename (`FUN_0040b440`),
/// `stricmp`s `Avatar.opa`/`Interface1.opi`/`Playing1.opi` -> `FUN_005a8840(2/3/4, 0)` on
/// match, then `FUN_00478c50(0x10)` — NO `FUN_005a35c0` popup. On success it ignores the
/// byte count from `FUN_004069b0` for the `0x10` header read (`ReadFile` wrapper returning
/// bytes read, 0 on failure) and returns `void` (ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba,
/// ev_184f6c2203acd3eb4cb26a574ffaf53539e5fe65d9d7b4ca0f94273b7c572477). Our `parse_opi`
/// bounds checks and `FileError` variants are a Rust seam (callers like
/// `load_archive_sprite_for_stage` collapse them via `.ok()?`).
/// seam: `docs/file-formats/corpus.md` (#905) parser `FileError` contract on synthetic seeds.
/// next evidence step: trace the directory/table read after `FUN_0040a5e0`'s `0x10` header
/// read (slot-count and entry-size fields) and the downstream of `FUN_005a8840`/`FUN_00478c50(0x10)`
/// on open failure, plus boot mutated `.opi` files in a scratch Wine install (#905, #916).
#[test]
fn opi_parser_rejects_corpus_mutations() {
    let seed = opi_seed();
    assert_accepted("opi", &seed, |bytes| parse_as_unit(parse_opi(bytes)));

    let table_at = OPI_HEADER_LEN + 5;
    let overlong = {
        let mut bytes = seed.clone();
        write_u32(&mut bytes, table_at + OPI_SIZE_OFF, 999);
        bytes
    };
    let flipped_count = {
        let mut bytes = seed.clone();
        write_u32(&mut bytes, 4, u32::MAX);
        bytes
    };
    assert_all_rejected([
        MalformedCase::new(
            "opi",
            Mutation::Truncated,
            seed[..seed.len() - 1].to_vec(),
            |bytes| parse_as_unit(parse_opi(bytes)),
            NamedError::Truncated,
        ),
        MalformedCase::new(
            "opi",
            Mutation::OverlongLength,
            overlong,
            |bytes| parse_as_unit(parse_opi(bytes)),
            NamedError::Truncated,
        ),
        MalformedCase::new(
            "opi",
            Mutation::BitFlippedMarker,
            flipped_count,
            |bytes| parse_as_unit(parse_opi(bytes)),
            NamedError::Truncated,
        ),
    ]);
}

/// OPEN DEVIATION (our `TooShort`/`UnknownFormat`/`Truncated` taxonomy on synthetic `.ojn`).
/// Exe validator `FUN_005718b0` (VA `0x5718b0`, file `0x1718b0`) returns integer `1` (not
/// `FileError`) when size `< 300`, `stricmp` magic differs, or slice values fail checks
/// (ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99); parser `FUN_00571d60`
/// aborts mid-walk on kind `> 0x21` or count `> 0xc0` by freeing the buffer and exiting
/// (ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97). Neither is pinned
/// to map to our exact `TooShort`/`Truncated` variants.
/// seam: `docs/file-formats/corpus.md` (#905) parser `FileError` contract on synthetic seeds.
/// next evidence step: compare `parse_ojn_levels` slice-end checks with `FUN_005718b0` offset
/// fields (`+0x814` array in `FUN_00571d60`) and run the mutated `.ojn` files in a scratch Wine
/// install to capture the client-visible failure mode (#905, #916).
#[test]
fn ojn_parser_rejects_corpus_mutations() {
    let seed = ojn_seed();
    assert_accepted("ojn header", &seed, |bytes| parse_as_unit(parse_ojn(bytes)));
    assert_accepted("ojn levels", &seed, |bytes| {
        parse_as_unit(parse_ojn_levels(bytes))
    });

    let flipped_magic = {
        let mut bytes = seed.clone();
        bytes[4] = b'X';
        bytes
    };
    let overlong_slice = {
        let mut bytes = seed.clone();
        write_u32(&mut bytes, 288, u32::MAX);
        bytes
    };
    assert_all_rejected([
        MalformedCase::new(
            "ojn header",
            Mutation::Truncated,
            seed[..16].to_vec(),
            |bytes| parse_as_unit(parse_ojn(bytes)),
            NamedError::TooShort,
        ),
        MalformedCase::new(
            "ojn header",
            Mutation::BitFlippedMarker,
            flipped_magic,
            |bytes| parse_as_unit(parse_ojn(bytes)),
            NamedError::UnknownFormat,
        ),
        MalformedCase::new(
            "ojn levels",
            Mutation::OverlongLength,
            overlong_slice,
            |bytes| parse_as_unit(parse_ojn_levels(bytes)),
            NamedError::Truncated,
        ),
    ]);
}

/// OPEN DEVIATION (strictly our Rust `FileError` error-type seam on synthetic `.ojm`/`.omc`).
/// The four cases do NOT mutate `OggS` bytes: (1) cut last payload byte of M30 body,
/// (2) set M30 body size to 999, (3) flip magic `M` -> `X`, (4) cut last payload byte of
/// OMC body. Cases 1/2/4 hit our parser's `end > bytes.len()` bounds (`Truncated`) and
/// `check_ogg` is not what rejects them; case 3 hits magic (`UnknownFormat`).
/// Exe sniffer `FUN_0054e7c0` (file `0x14e7c0`) rejects flipped tag -> `X` at descriptor
/// level (`0` -> silent abort). Header/entry reads in `FUN_0054e930`/`FUN_0054eca0` use
/// `FUN_00412620`, which requires EXACT length (`bytes_read == requested`) and returns `0`
/// on failure (ev_d61587610d1c26b280550a4f2656a39e7a773a3ef61363adb60db0061f38fc18).
/// Audio bodies are read later by `FUN_0054ef60`, also exact `FUN_00412620(size)` returning
/// `0` on short read (ev_40b1f8420ff2143530dc7f4f0b38ad42c1b92cfd9f55533a8ff22f9b54d5e6a5);
/// `FUN_005734e0` then closes the OJM and aborts loading (ev_984e0c048fa73a3be2576c81eb75d87179ed262a9114788c4efb2e8dbecf0899).
/// So exe short-body rejection at sample-load time IS pinned; what differs is return shape
/// (`0`/`void` silent abort vs our `FileError` enum) — no exe parity claim on `FileError`.
/// seam: `docs/file-formats/corpus.md` (#905) parser `FileError` contract on synthetic seeds.
/// next evidence step: ADR whether our loader adapter should surface OJM short-body aborts
/// at load time as a non-fatal skip (mirroring `FUN_005734e0` close+abort) instead of a
/// parse-time `FileError`, and record that seam contract (#905, #916).
#[test]
fn ojm_parser_rejects_corpus_mutations() {
    let seed = ojm_seed();
    let omc = omc_seed();
    assert_accepted("ojm m30", &seed, |bytes| parse_as_unit(parse_ojm(bytes)));
    assert_accepted("ojm omc", &omc, |bytes| parse_as_unit(parse_ojm(bytes)));

    let overlong = {
        let mut bytes = seed.clone();
        write_u32(&mut bytes, 20 + 32, 999);
        bytes
    };
    let flipped_magic = {
        let mut bytes = seed.clone();
        bytes[0] = b'X';
        bytes
    };
    let omc_truncated = omc[..omc.len() - 1].to_vec();
    assert_all_rejected([
        MalformedCase::new(
            "ojm m30",
            Mutation::Truncated,
            seed[..seed.len() - 1].to_vec(),
            |bytes| parse_as_unit(parse_ojm(bytes)),
            NamedError::Truncated,
        ),
        MalformedCase::new(
            "ojm m30",
            Mutation::OverlongLength,
            overlong,
            |bytes| parse_as_unit(parse_ojm(bytes)),
            NamedError::Truncated,
        ),
        MalformedCase::new(
            "ojm m30",
            Mutation::BitFlippedMarker,
            flipped_magic,
            |bytes| parse_as_unit(parse_ojm(bytes)),
            NamedError::UnknownFormat,
        ),
        MalformedCase::new(
            "ojm omc",
            Mutation::Truncated,
            omc_truncated,
            |bytes| parse_as_unit(parse_ojm(bytes)),
            NamedError::Truncated,
        ),
    ]);
}

/// OPEN DEVIATION (synthetic `.bnd` cuts pinned to Rust `FileError` variants).
/// Fresh read of exe `.bnd` loader `FUN_00548450` (VA `0x548450`, file `0x148450`): on missing
/// resource it pops `FUN_005a35c0` (`InputManager.cpp` line `0x273`); otherwise it reads a
/// 4-byte word and only proceeds when it equals `-1` (`0xFFFFFFFF`), reads a u16 count, mallocs
/// `count * 0x10` bytes and reads `count << 4` bytes via `FUN_004069b0` — which is a plain
/// `ReadFile` wrapper returning bytes read (`0` on failure), never throwing
/// (ev_184f6c2203acd3eb4cb26a574ffaf53539e5fe65d9d7b4ca0f94273b7c572477) — and `FUN_00548450`
/// IGNORES that return count (ev_1c6bdce33f724aa4b6c1f3ecc7beea4ad1113b0fbc39a77687cad50ccf6c471e),
/// never returning `TooShort`/`Truncated` (batch `ev_e3d2a87f9aa690e8f14383f40c8e110c93e7b09655d8a160c04152ddfcc658c2`).
/// seam: `docs/file-formats/corpus.md` (#905) parser `FileError` contract on synthetic seeds.
/// next evidence step: pin downstream handling of the partially filled BND rect buffer
/// (control rect consumer `FUN_00548640` reads the malloc'd buffer) or
/// run count-2-on-6-bytes `.bnd` in a scratch Wine install to capture visible behavior (#905, #916).
#[test]
fn bnd_parser_rejects_corpus_mutations() {
    let seed = bnd_seed();
    assert_accepted("bnd", &seed, |bytes| parse_as_unit(parse_bnd(bytes)));

    let overlong_count = {
        let mut bytes = seed.clone();
        write_u16(&mut bytes, 4, 2);
        bytes
    };
    let flipped_magic = {
        let mut bytes = seed.clone();
        bytes[0] = 0xFE;
        bytes
    };
    assert_all_rejected([
        MalformedCase::new(
            "bnd",
            Mutation::Truncated,
            seed[..5].to_vec(),
            |bytes| parse_as_unit(parse_bnd(bytes)),
            NamedError::TooShort,
        ),
        MalformedCase::new(
            "bnd",
            Mutation::OverlongLength,
            overlong_count,
            |bytes| parse_as_unit(parse_bnd(bytes)),
            NamedError::Truncated,
        ),
        MalformedCase::new(
            "bnd",
            Mutation::BitFlippedMarker,
            flipped_magic,
            |bytes| parse_as_unit(parse_bnd(bytes)),
            NamedError::UnknownFormat,
        ),
    ]);
}

/// OPEN DEVIATION (our text grammar rejects on hex prefix/braces with `UnknownFormat`).
/// Fresh ControlList loader trace: the `NUMBER_OF_` / `NUMBER_OF_STATE` literals at
/// 0x643f28/0x643f34 xref FUN_00410f40 (ev_36d3124fd2bbcf0489c753d2ca3ce52064ffbd3e7b139a0a9edcb0aac36f3649);
/// it reads lines via FUN_0040ab40, parses block lines with `sscanf("%s%x")` and
/// dispatches to FUN_00411310 (ev_34f77c1899b55c9e0ff6671a802e5a9901ebef29fb1828e1aad19d729a1d1707);
/// FUN_004115f0 parses entries via FUN_0040ade0 `%s%x%s`, whose `%x` arm runs
/// `sscanf("%x")` into a pointer with no error return (ev_d6f8cdef15a337bcd5f7962b8dad2c21eb5777925ce6ba3fb662142735441353).
/// Bad hex therefore leaves the zeroed field/value, and an extra `}` line at
/// top level is ignored; the exe never raises a text error (its rect consumer
/// FUN_00548640, fresh ev_ed97717dfef6bb4c2e8dca16f56b5020ce75d7916d702776f64798f0bf83ba75,
/// still returns the all-zero rect on a bad ordinal). Our `UnknownFormat`
/// choices on `"0X"`, extra `"}"`, and `"0Z"` are strict-parser policy, not exe-pinned.
/// seam: `docs/file-formats/corpus.md` (#905) parser `FileError` contract on synthetic seeds.
/// Policy note: keep strict rejection until an owner ADR chooses exe leniency vs
/// corpus strictness; next evidence step is that policy ruling (#905, #916).
#[test]
fn control_list_parser_rejects_corpus_mutations() {
    let seed = control_list_seed();
    assert_accepted("control list", &seed, parse_control_bytes);

    let truncated_code = String::from_utf8(seed.clone())
        .expect("ascii seed")
        .replace("0X00000001", "0X")
        .into_bytes();
    let overlong_braces = {
        let mut bytes = seed.clone();
        bytes.extend_from_slice(b"}\n");
        bytes
    };
    let flipped_prefix = {
        let text = String::from_utf8(seed.clone()).expect("ascii seed");
        text.replace("0X00000001", "0Z00000001").into_bytes()
    };
    assert_all_rejected([
        MalformedCase::new(
            "control list",
            Mutation::Truncated,
            truncated_code,
            parse_control_bytes,
            NamedError::UnknownFormat,
        ),
        MalformedCase::new(
            "control list",
            Mutation::OverlongLength,
            overlong_braces,
            parse_control_bytes,
            NamedError::UnknownFormat,
        ),
        MalformedCase::new(
            "control list",
            Mutation::BitFlippedMarker,
            flipped_prefix,
            parse_control_bytes,
            NamedError::UnknownFormat,
        ),
    ]);
}

/// OPEN DEVIATION (our `TooShort`/`Truncated`/`UnknownFormat` mapping of synthetic table rows).
/// Fresh read of exe item-table loader `FUN_0052cff0` (VA `0x52cff0`, file `0x12cff0`):
/// reads a length-prefixed name checked with `stricmp` against `"Itemdata_Korea.dat"`, then a
/// u32 row count and per-row u32 row id; if `row_id > count` it closes the file and returns `0`
/// (early abort, not a typed error). It mallocs declared string lengths and reads them via
/// `FUN_004069b0` (and has 42 `0x2a` counted filename slots and `0x184`-byte records), so a
/// declared text length `999` is not a checked `Truncated` return
/// (ev_d1666820f36e13b9b51c3de5b1bc1a02816792536eb70407277c327b2e2a87e9). `parse_set_info_table`'s
/// `TooShort` on flipped id `2` is our stop-and-rewrap mapping. Short-read statics are
/// settled: `FUN_00406af0` ignores the read count and returns `local_8` even on short read
/// (ev_5531e729774a5e830dc8b8bd36d66bd444fccb49098e51ecb30bdc0d23a198ca) and string bodies
/// read via `FUN_004069b0` (`ReadFile` bytes-read return, ignored; never throws,
/// ev_184f6c2203acd3eb4cb26a574ffaf53539e5fe65d9d7b4ca0f94273b7c572477).
/// seam: `docs/file-formats/corpus.md` (#905) parser `FileError` contract on synthetic seeds.
/// next evidence step: confirm whether `SetInfo` and avatar item tables share `FUN_0052cff0`
/// or a sibling reader (for `SetInfo`'s stop-and-rewrap parity), and observe Wine behavior
/// on an overstated text length (#905, #916).
#[test]
fn item_table_parsers_reject_corpus_mutations() {
    let items = item_table_seed();
    let sets = set_info_seed();
    assert_accepted("item table", &items, |bytes| {
        parse_as_unit(parse_avatar_item_table(bytes))
    });
    assert_accepted("set info table", &sets, |bytes| {
        parse_as_unit(parse_set_info_table(bytes))
    });

    let items_overlong = {
        let mut bytes = items.clone();
        write_u32(&mut bytes, 0, 99);
        bytes
    };
    let items_flipped = {
        let mut bytes = items.clone();
        bytes[84 + 30 + 4] = 0xFF;
        bytes
    };
    let sets_truncated_text = {
        let mut bytes = sets.clone();
        write_u32(&mut bytes, 81 + 17 * 4 + 1, 999);
        bytes
    };
    let sets_flipped_id = {
        let mut bytes = sets.clone();
        write_u32(&mut bytes, 81, 2);
        bytes
    };
    assert_all_rejected([
        MalformedCase::new(
            "item table",
            Mutation::Truncated,
            items[..items.len() - 1].to_vec(),
            |bytes| parse_as_unit(parse_avatar_item_table(bytes)),
            NamedError::Truncated,
        ),
        MalformedCase::new(
            "item table",
            Mutation::OverlongLength,
            items_overlong,
            |bytes| parse_as_unit(parse_avatar_item_table(bytes)),
            NamedError::UnknownFormat,
        ),
        MalformedCase::new(
            "item table",
            Mutation::BitFlippedMarker,
            items_flipped,
            |bytes| parse_as_unit(parse_avatar_item_table(bytes)),
            NamedError::UnknownFormat,
        ),
        MalformedCase::new(
            "set info table",
            Mutation::Truncated,
            sets[..sets.len() - 1].to_vec(),
            |bytes| parse_as_unit(parse_set_info_table(bytes)),
            NamedError::Truncated,
        ),
        MalformedCase::new(
            "set info table",
            Mutation::OverlongLength,
            sets_truncated_text,
            |bytes| parse_as_unit(parse_set_info_table(bytes)),
            NamedError::Truncated,
        ),
        MalformedCase::new(
            "set info table",
            Mutation::BitFlippedMarker,
            sets_flipped_id,
            |bytes| parse_as_unit(parse_set_info_table(bytes)),
            NamedError::TooShort,
        ),
    ]);
}

/// OPEN DEVIATION (our `FileError` + `bytes[8..11]` magic gate; exe non-rejection is settled).
/// The seed sets word 0 to `0` and puts `b"ojn"` at `+8`, taking `parse_ojn_list`'s fallback
/// arm — but the non-exe magic gate is NOT only there: the count path at `ojn.rs:390` ALSO
/// checks `bytes[8..11].eq_ignore_ascii_case(b"ojn")` (`crates/o2jam-file/src/ojn.rs:390-411`).
/// Exe `OJNList.dat` reader `FUN_00479f90` (VA `0x479f90`, file `0x79f90`) posts
/// `FUN_00478c90(1, 0xffe, &DAT_006479c0, 0)` on open failure; otherwise loops u32 count
/// `local_260` times calling `FUN_004069b0(local_3a8, 300)` (short reads return fewer bytes,
/// return value ignored by loop) then `FUN_0047dd60`, which is a plain vector push
/// (ev_2d672f40af43a8aad30303a8249ebf57701cc91eeedfc33d042f255b380a85f5) into `FUN_00484650`
/// copying `0x6d` dwords (`0x1b4` bytes) raw with NO magic check
/// (ev_48c7123571191ed4a6066e1eb6b6f8b891986f6de09f8111b337556c881a46e4). So exe acceptance
/// of flipped `ojn` bytes and non-erroring short record reads is statically settled
/// (batch `ev_e3d2a87f9aa690e8f14383f40c8e110c93e7b09655d8a160c04152ddfcc658c2`).
/// seam: `docs/file-formats/corpus.md` (#905) `FileError` contract on synthetic bytes.
/// next evidence step: remove or ADR-scope `parse_ojn_list`'s `bytes[8..11]` magic gates and
/// non-exe fallback layout to match `FUN_00479f90` count-driven raw record ingest (#905, #916).
#[test]
fn song_list_parser_rejects_corpus_mutations() {
    let seed = song_list_seed();
    assert_accepted("song list", &seed, |bytes| {
        parse_as_unit(parse_ojn_list(bytes))
    });

    let flipped_magic = {
        let mut bytes = seed.clone();
        bytes[8] = b'X';
        bytes
    };
    assert_all_rejected([
        MalformedCase::new(
            "song list",
            Mutation::Truncated,
            seed[..299].to_vec(),
            |bytes| parse_as_unit(parse_ojn_list(bytes)),
            NamedError::UnknownFormat,
        ),
        MalformedCase::new(
            "song list",
            Mutation::BitFlippedMarker,
            flipped_magic,
            |bytes| parse_as_unit(parse_ojn_list(bytes)),
            NamedError::UnknownFormat,
        ),
    ]);
}
