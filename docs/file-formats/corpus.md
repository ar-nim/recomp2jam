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

- **OPI/archive open**: `FUN_0040a5e0` (VA `0x40a5e0`, file `0xa5e0`) calls
  `FUN_005a35c0` (`0x32`, `PackingFile.cpp`) ONLY when the path string's first byte is
  NUL (empty filename). On a non-empty filename whose `FUN_004068b0` open fails, it
  takes basename (`FUN_0040b440`), `stricmp`s `Avatar.opa`/`Interface1.opi`/`Playing1.opi`
  -> `FUN_005a8840(2/3/4, 0)` on match, then `FUN_00478c50(0x10)` — no `FUN_005a35c0`
  popup (`ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba`).
  `FUN_004069b0` is a plain `ReadFile` wrapper returning bytes read (`0` on failure),
  never throwing (`ev_184f6c2203acd3eb4cb26a574ffaf53539e5fe65d9d7b4ca0f94273b7c572477`);
  `FUN_0040a5e0` ignores that count for the `0x10` header read and returns `void` (an
  8-byte file is not rejected at open). Table-load bounds after that header and
  downstream of `FUN_005a8840`/`FUN_00478c50(0x10)` remain untraced.
- **OJN**: validator `FUN_005718b0` (`0x5718b0`/`0x1718b0`) returns `1` on size
  `<300`, `stricmp` magic mismatch, song-id mismatch or level checks; loader
  `FUN_00571d60` (`0x571d60`/`0x171d60`) frees the buffer and exits mid-walk on
  `kind > 0x21` or `count > 0xc0` (`ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99`,
  `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97`).
- **OJM**: sniffer `FUN_0054e7c0` returns descriptor `0` on unknown tag (`FUN_0054ea90`
  closes and returns `0` with no popup, `ev_882a1bb77135b9531f1863be005ed4fa067719a71005cb66c43ef8e93e99cb0a`).
  `FUN_00412620` requires exact length (`bytes_read == requested`) and returns `0` on
  failure (`ev_d61587610d1c26b280550a4f2656a39e7a773a3ef61363adb60db0061f38fc18`) for
  header/entry reads and for audio bodies in `FUN_0054ef60`
  (`ev_40b1f8420ff2143530dc7f4f0b38ad42c1b92cfd9f55533a8ff22f9b54d5e6a5`); on body read
  failure `FUN_005734e0` closes the OJM and aborts loading
  (`ev_984e0c048fa73a3be2576c81eb75d87179ed262a9114788c4efb2e8dbecf0899`). Return shape
  is `0`/`void` abort, not `FileError`. Also: only one OMC loader path exists
  (`FUN_0054ea90`->`FUN_0054e930` 20-byte header -> `FUN_0054ebe0`/`FUN_0054eca0` mode-3
  36-byte entries bounded by u16 count at `+6`); our `parse_omc` (`ojm.rs:779`) differs
  by allowing a 16-byte header and walking to EOF ignoring `+6` (WRONG CODE follow-up).
- **BND**: `FUN_00548450` (`0x548450`/`0x148450`) pops `FUN_005a35c0` on missing
  resource, requires 4-byte sentinel `-1`, then mallocs `count*0x10` and reads
  `count<<4` bytes via `FUN_004069b0` and ignores the returned byte count
  (`ev_1c6bdce33f724aa4b6c1f3ecc7beea4ad1113b0fbc39a77687cad50ccf6c471e`,
  `ev_e3d2a87f9aa690e8f14383f40c8e110c93e7b09655d8a160c04152ddfcc658c2`).
- **OJNList.dat**: `FUN_00479f90` (`0x479f90`/`0x79f90`) posts
  `FUN_00478c90(1,0xffe,…)` on open failure, then reads u32 count and that many
  300-byte records with ignored short reads into `FUN_0047dd60` (vector push,
  `ev_2d672f40af43a8aad30303a8249ebf57701cc91eeedfc33d042f255b380a85f5`) and
  `FUN_00484650` (raw `0x6d`-dword copy, no `ojn` magic check,
  `ev_48c7123571191ed4a6066e1eb6b6f8b891986f6de09f8111b337556c881a46e4`). Non-rejection
  of flipped magic and short tails is statically settled.
- **Item table**: `FUN_0052cff0` (`0x52cff0`/`0x12cff0`) aborts with return `0`
  when a row's id word exceeds the declared count, but mallocs and reads declared
  string lengths with ignored read counts (`FUN_00406af0` ignores short read,
  `ev_5531e729774a5e830dc8b8bd36d66bd444fccb49098e51ecb30bdc0d23a198ca`)
  (`ev_d1666820f36e13b9b51c3de5b1bc1a02816792536eb70407277c327b2e2a87e9`).
- **ControlList**: literal `"ControlList_"` search found no string object
  (`ev_e30b8e7ba4261ff8b5ca72fba3f28259ebc51dcdcfb7d93b25b00e79136d8e4a`);
  parser not yet located (next: byte-search `"NUMBER_OF_"`).

Then trace `PackingFile`'s post-header directory reader, downstream of
`FUN_005a8840`/`FUN_00478c50(0x10)` and the ControlList parser (`NUMBER_OF_` byte
search), and place synthetic truncated/flipped files in a scratch install root,
launch that build under Wine with a fresh prefix, capture the visible failure and
any log, and record version/hash/tool versions + evidence IDs here. Until then the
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
