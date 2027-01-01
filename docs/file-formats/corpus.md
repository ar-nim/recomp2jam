# Malformed-input corpus — synthetic, CI-safe (#905)

`crates/o2jam-file/tests/malformed_corpus.rs` builds a small valid file
for each shipped parser, then applies named mutations. Every case must
return a named `FileError` through the public parser entry point; a
panic or an `Ok` fails the guard via `catch_unwind`. No game data is
read, so the corpus runs with `install-root/` absent.

| Parser | Valid seed | Corpus mutations (expected error) |
|---|---|---|
| OPI | one 152-byte table entry | truncated table (`Truncated`), size 999 (`Truncated`), flipped slot count (`Truncated`) |
| OJN header / level walk | 300-byte `ojn` header, empty slices | 16-byte cut (`TooShort`), flipped magic (`UnknownFormat`), end offset `u32::MAX` (`Truncated`) |
| OJM M30 / OMC | inline 4-byte `OggS` stream in each variant | truncated body (`Truncated`) x2, size 999 (`Truncated`), flipped magic (`UnknownFormat`) |
| BND | magic + zero rects | 5-byte cut (`TooShort`), count 2 over 6 bytes (`Truncated`), flipped magic byte (`UnknownFormat`) |
| ControlList | one `STATE_OK` block | cut hex code (`UnknownFormat`), extra closing brace (`UnknownFormat`), flipped hex prefix (`UnknownFormat`) |
| Item tables | one item row / one set row | truncated row (`Truncated`) x2, declared count 99 (`UnknownFormat`), flipped name byte / set id (`UnknownFormat`, `TooShort`), text length 999 (`Truncated`) |
| Song list (`OJNList.dat`) | one 300-byte `ojn` record | 299-byte cut and flipped record magic (`UnknownFormat`) |

The "over-long" category is expressed as an overstated field where the
format has one (OPI size, BND count, OJM size, OJN slice end, item
text length). `OJNList.dat` has no length field; its partial-record
tail is documented tolerated data, not a corpus mutation.

## Red proof

On 2026-11-24, temporarily removing the `BND_MAGIC` check in
`parse_bnd` made
`cargo test -p o2jam-file --test malformed_corpus bnd_parser_rejects_corpus_mutations`
fail with `bnd silently accepted BitFlippedMarker`. The check was
restored before commit; the corpus passes again.

## Exe failure behavior — OPEN (static entry points read; dynamic outcome unpinned)

Dynamic behavior of OTwo.exe on corrupt archives (exact dialog text, crash vs
partial load) is still unpinned. Target build: OTwo.exe 7.55, 5,029,888 bytes,
SHA-256 `83a04541…72c823b`. Fresh REA statics (audit
`docs/parity/audit-residual-other.md`) pin what the entry points actually check
— none of them return a Rust-style `TooShort`/`Truncated`/`UnknownFormat` enum:

- **OPI/archive open**: `FUN_0040a5e0` (VA `0x40a5e0`, file `0xa5e0`) pops
  `FUN_005a35c0` on file-open failure (`PackingFile.cpp:0x32`) and otherwise reads
  `0x10` header bytes via `FUN_004069b0`; table-load bounds after that header are
  still untraced (`ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3`).
- **OJN**: validator `FUN_005718b0` (`0x5718b0`/`0x1718b0`) returns `1` on size
  `<300`, `stricmp` magic mismatch, song-id mismatch or level checks; loader
  `FUN_00571d60` (`0x571d60`/`0x171d60`) frees the buffer and exits mid-walk on
  `kind > 0x21` or `count > 0xc0` (`ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99`,
  `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97`).
- **OJM**: sniffer `FUN_0054e7c0` returns descriptor `0` on unknown tag; init
  `FUN_0054e930` and fetcher `FUN_0054eca0` return `0` on failed fixed-size
  `FUN_00412620` reads and never check `OggS` at fetch time
  (`ev_06a7089a04d6da31d927af0c8aae37fba60279715564a916f9b8aad2127e3c23`).
- **BND**: `FUN_00548450` (`0x548450`/`0x148450`) pops `FUN_005a35c0` on missing
  resource, requires 4-byte sentinel `-1`, then mallocs `count*0x10` and reads
  `count<<4` bytes via `FUN_004069b0` with no short-read length check
  (`ev_e3d2a87f9aa690e8f14383f40c8e110c93e7b09655d8a160c04152ddfcc658c2`).
- **OJNList.dat**: `FUN_00479f90` (`0x479f90`/`0x79f90`) posts
  `FUN_00478c90(1,0xffe,…)` on open failure, then reads u32 count and that many
  300-byte records with no per-record `ojn` magic check (same evidence batch).
- **Item table**: `FUN_0052cff0` (`0x52cff0`/`0x12cff0`) aborts with return `0`
  when a row's id word exceeds the declared count, but mallocs and reads declared
  string lengths without a remaining-file check
  (`ev_d1666820f36e13b9b51c3de5b1bc1a02816792536eb70407277c327b2e2a87e9`).
- **ControlList**: literal `"ControlList_"` search found no string object
  (`ev_e30b8e7ba4261ff8b5ca72fba3f28259ebc51dcdcfb7d93b25b00e79136d8e4a`);
  parser not yet located (next: byte-search `"NUMBER_OF_"`).

Also read `FUN_004069b0` (the `CFile::Read` wrapper) to settle short-read behavior,
then place synthetic truncated/flipped files in a scratch install root, launch
that build under Wine with a fresh prefix, capture the visible failure and any
log, and record version/hash/tool versions + evidence IDs here. Until then the
corpus pins only our parser behavior; it does not claim exe parity.

## Real-data pack gate (#906)

`data_root::pack_dir_for_test` is the single seam for the eight
real-data tests in `o2jam-file`. When `install-root/` is absent it
prints `SKIP <test>: install-root absent (<root>)` and returns `None`.
When the data folder is present it requires `Interface1.opi`,
`Playing1.opi`, `avatar.opa`, a `Music` folder and at least 14 `.ojn`
charts; a gap panics with `PACK GAP <test>: missing <path>`. The gate
uses `O2JAM_INSTALL_ROOT` at runtime, so no test bakes in a worktree
path.

Red proof, 2026-11-24: temporarily disabling `require_pack_artifacts`
made `present_pack_with_missing_archive_fails_instead_of_skipping` fail
with `present pack missing avatar.opa must fail loudly`; the check was
restored. A present-but-gapped root passed through
`O2JAM_INSTALL_ROOT=<root> cargo test -p o2jam-file --test real_data_gate`
and failed with `PACK GAP ... missing .../Image/avatar.opa`.
With the main checkout's real install root the whole `o2jam-file` suite
passed; with no install root all eight tests printed SKIP and the suite
passed.
