# Residual "other crates" test audit

Oracle: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). VA = file offset + `0x400000`.
Method: `docs/parity-method.md` (static-first) and
`docs/live-path-reachability.md`. Fresh REA reads were made in this session
(Ghidra 12.2 through REA). Docs and prior evidence comments were treated as
pointers, never as the oracle.

Scope: every `#[test]` in the assigned files that is not already a row in an
existing ledger (`docs/parity/audit-*.md`, `docs/parity/playing-test-audit*.md`).
Assigned total: **78** tests (the brief's per-file estimates sum to **76**; two
extra uncovered tests have ordinary `//` lines between `#[test]` and `fn`, so
they were missed by a `#\[test\]\s*fn` enumeration: `absent_pack_reports_skip_and_returns_no_directory`
in `real_data_gate.rs` and `no_coords_on_unknown` in `rect_query.rs`). Every
assigned test is enumerated below. Name matching against prior ledgers was by
string presence: `pill_saved_bad_scores_cool_base_and_continues_combo` matched
rename prose (`playing-test-audit-live-1.md:184`) and thus is outside the 78 (its
pre-rename name is a table row in `playing-test-audit-game.md:111`); see the
`o2jam-game/src/lib.rs` section note for the exact 91 = 88 + 2 + 1 breakdown.

## Fresh evidence legend (all from fresh REA calls on the pinned exe)

Full evidence IDs are also written directly in every row and doc comment.

- `EV_DI` = `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30`
  — batch `0x406360`/`0x5441b0`/`0x543290`/`0x544a40`: `MultiByteToWideChar(0x3b5, 8, …)`
  then `WideCharToMultiByte(0x551, 0, …)` with unchecked return; `GetDeviceState`
  vtable `+0x24` `0x100` bytes into `+0x88` indexed by key table `+0x344`;
  `KEY_1..KEY_7` defaults `1f 20 21 39 24 25 26` and global map `0x67ebb0`;
  edge scan `(byte & 0x80)` press/release state transitions.
- `EV_DI2` = `ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99`
  — batch `0x4063e0`/`0x544ca0`/`0x5718b0`: `0x551` -> wide -> `0x3b5`; input
  thread `GetDeviceData` (vtable `+0x28`, 16-byte records, count `0x20`) and
  `dwData & 0x80` press/release edge gating at `+0x188`; OJN validator size `>=300`,
  magic `stricmp`, returns `0`/`1` with no `FileError` channel.
- `EV_MB2WC` = `ev_25f42fe7e735903cab846a91860c7e0a6d101954cdfbdf7c8045933e96017cc9`
  — scalar `0x3b5` push sites at VA `0x40639a` (file `0x639a`) and `0x40643c`
  (file `0x643c`); `EV_CALLERS` = `ev_71acfa2b6fb1348ac7ca89558d605e9b217d87a377dc396b308554986a09e3b8`
  — `0x406360` callers `0x406100`/`0x4064a0`.
- `EV_TEXT` = `ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826`
  — batch `0x42c532`/`0x42c7df`/`0x4e47f1`/`0x406100`: `FUN_0042c4c0` `SetBkMode(hdc,1)`
  + `SetTextColor` + single `TextOutA` with `_strlen` (no LF row handling, NULL
  string only rejected); `FUN_0042c730` halo `TextOutA` loops; `FUN_004e47a0`
  font creation `Trebuchet MS`/`Arial`/`굴림체` via `FUN_0041c860(..., 400)`;
  `FUN_00406100` `IsDBCSLeadByte`/Jamo composer calling the converters.
- `EV_GRADE` = `ev_4f694453e94287bfe1df9d5b2073edda5c46f74c6947940b94b3bcebf5b57771`
  — `0x4c22c0` (grade max reference) and `0x575fa0` (head test `(p & 0x3000000) == 0x2000000`
  at VA `0x5760ff`, file `0x1760ff`); `EV_GRADE_ASM` = `ev_8898753f241603563edae16e9078306b4c15d1da7dac801eaef11398a69d8d2f`
  — `0x4c22c0` assembly (`MOVZX` u16 `[0x778a00]`, `SUB EAX,0x1a` file `0xc22f2`,
  `XOR EDX,EDX` + `DIV 0x19` at files `0xc22f5`/`0xc230a`, `IMUL 0xc8` at `0xc2319`,
  32-bit wrapping loop).
- `EV_CHOOSER` = `ev_96ed83352c49cfa06f2c6fa6ad1e6a29c65efdcb28bd5fc3a61444f60e34a353`
  — `0x4c4dd0` (grade chooser ladder, `DAT_0077ee50` zero -> frame 1, 0.3/0.5/0.7/0.8/0.9/0.95
  bands, combo `DAT_0077ee5c == DAT_00778a00 - 1`) and `0x5772f0` (expiry scan tail bit `0x1000000`).
- `EV_JUDGE` = `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97`
  — batch `0x576c3b`/`0x558080`/`0x571d60`: `FUN_00576540` keydown candidate walk
  skipping bit-24 (`0x1000000`) records and keyup tail branch tiering bit-24 records
  at `<7/<0x13/<0x1a` ms; `FUN_00558080` opcode dispatch comparisons/switch tables;
  `FUN_00571d60` chart loader lane arm vs value-class arm (`kind >= key_count+2`,
  max kind `0x21`, count `<=0xc0`, `uVar4 = 0xc0/count` slot step, f32 `240000/(bpm*192)`
  step, value-class array `+0x504 + (kind-9)*0xc` (`0x19` vectors), 1000-byte flag
  table `local_704[(raw & 0xfff) - 1] = 1` on `raw & 0x4000000` in value-class arm only).
- `EV_FLOOR` = `ev_bbb15496d8b7998bb34190e920de87205cc06a13722c73d0312dd5441b2560ae`
  — `OR EAX, 0xc00` floor-mode sites inside `FUN_00571d60` (VA `0x57211b`/`0x5722a8`/`0x57230b` etc.).
- `EV_BIT26` = `ev_7527d751018b9b6be8f1e16b2a68c9aba2007d035e8569bf5b8fb9e8996dd86a`
  — scalar `0x4000000` search in `FUN_00571d60`: sole `AND` site VA `0x572a4f` (file `0x172a4f`).
- `EV_LOADER` = `ev_c707839c1b09a5d252df10e084f7eb6e9e68677360d6d2a83f7dc5c5a69bad5b`
  — batch `0x5734e0`/`0x548640`/`0x4068b0`/`0x40b440`: sample loader `FUN_005734e0`
  reads the 1000-byte flag table (`param_2 + slot`) and registers flagged samples at
  id `+ 1000`; rect pairing `FUN_00548640` ordinal `(code & 0xfff) - 1` into 4-dword
  (`0x10` stride) rect records with all-zero fallback.
- `EV_OJM` = `ev_06a7089a04d6da31d927af0c8aae37fba60279715564a916f9b8aad2127e3c23`
  — `0x54e7c0` sniffer (`M30`->`0x30000`, `OMC`->`0x20009`, `OJM`->`0x20000` at version
  arg `0.0`, else version-derived from float in `[2.0, 2.9]`), `0x54e930` init
  (`0x1c` header for `>=0x30000`, else `0x14` header, u16 counts at buffer `+4`/`+6`),
  `0x54eca0` fetcher (`0x34`/`0x38`/`0x24` entry reads, `0x20` name).
- `EV_PACK` = `ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3`
  — `0x475990` (`Image\Avatar.opa`, `Image\Interface1.opi`, `Image\Playing1.opi` opened)
  and `0x40a5e0` (`PackingFile.cpp` open; corrected detail also in
  `ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba` below).
- `EV_PACK_OPEN` = `ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba`
  — `FUN_0040a5e0` corrected open-failure semantics: `FUN_005a35c0` (`0x32`) popup ONLY
  when path string's first byte is NUL (empty filename); on non-empty `FUN_004068b0`
  open failure -> basename `FUN_0040b440` + `stricmp` -> `FUN_005a8840(2/3/4, 0)` for
  `Avatar.opa`/`Interface1.opi`/`Playing1.opi`, then `FUN_00478c50(0x10)` (no
  `FUN_005a35c0`); `0x10` header read ignores `FUN_004069b0` count and returns `void`.
- `EV_READ` = `ev_184f6c2203acd3eb4cb26a574ffaf53539e5fe65d9d7b4ca0f94273b7c572477`
  — `FUN_004069b0` plain `ReadFile` wrapper returning bytes read (`0` on failure),
  never throwing.
- `EV_READERS` = `ev_e3d2a87f9aa690e8f14383f40c8e110c93e7b09655d8a160c04152ddfcc658c2`
  — `0x548450` BND loader (4-byte `-1` magic check, u16 count, malloc `count*0x10`, read
  `count<<4` without short-read error return, `FUN_005a35c0` popup on missing resource),
  `0x479f90` `OJNList.dat` reader (u32 count + `count` 300-byte records with NO per-record
  `ojn` magic check; open failure posts `FUN_00478c90(1, 0xffe, …)`), `0x408940` path setter.
- `EV_ITEM` = `ev_d1666820f36e13b9b51c3de5b1bc1a02816792536eb70407277c327b2e2a87e9`
  — `0x52cff0` item table loader (`Itemdata_Korea.dat` length-prefixed name `stricmp`,
  u32 row count, row id `> count` closes file and aborts with `0`, 42 (`0x2a`) filename
  slots, `0x184` record stride, length-prefixed strings via `malloc` + `FUN_004069b0`).
- `EV_OTHER` = `ev_e30b8e7ba4261ff8b5ca72fba3f28259ebc51dcdcfb7d93b25b00e79136d8e4a`
  — `ControlList_` string search returned 0 Ghidra string objects (dynamic names).

## Counts

Final totals over all **78** assigned tests (re-derived from the rows below).

| verdict | count |
|---|---:|
| CONFIRMED | 18 |
| WRONG TEST | 2 |
| WRONG CODE | 0 |
| FIXED CODE | 1 |
| OPEN DEVIATION | 57 |
| **total** | **78** |

## `crates/di-interposer/tests/schedule_to_dik_feed.rs` (12)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `parse_schedule_reads_synthetic_chart_groups` | Tool schedule grammar (not an exe format); lane DIK defaults in `FUN_00543290` VA `0x543290` (file `0x143290`); `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30` | OPEN DEVIATION | Doc comment above `#[test]` labels tool-format/synthetic-fixture scope, chain and next step. |
| `parse_schedule_rejects_duplicate_dik_in_one_group` | Fresh `ev_1757a30bef10ce803ea425f663d5510f8180acf6e7691aa77de0d80c83e1b975`: `FUN_00543290` fills `KEY_1..KEY_7` allowing duplicate values (DIK maps to lowest matching slot 1..7); `FUN_00544b50` scans `+0x344` first match | OPEN DEVIATION | Tool policy (schedule text is ours); next step checks Option.ini key-bind UI writer for duplicate handling. |
| `build_feed_emits_press_before_release_for_each_dik` | Fresh `ev_1757a30bef10ce803ea425f663d5510f8180acf6e7691aa77de0d80c83e1b975`: `FUN_00544ca0` press iff `dwData & 0x80`, release clear; no tap timer; 80 ms fallback ours | OPEN DEVIATION | Tool policy; next step rig run with life/Bonus witnesses (#699, #916). |
| `build_feed_releases_a_held_stroke_after_its_explicit_span` | Fresh `ev_1757a30bef10ce803ea425f663d5510f8180acf6e7691aa77de0d80c83e1b975`: `FUN_00576540` keyup tiers bit-24 tails at `<7/<0x13/<0x1a` ms; 80 ms fallback ours | OPEN DEVIATION | Tail-onset release matches judge; 80 ms tap is tool policy; next rig run (#699, #916). |
| `parse_schedule_rejects_an_invalid_hold_duration` | Exe reads DirectInput records, not schedule text (`FUN_00544ca0` file `0x144ca0`); `ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99` | OPEN DEVIATION | Comment marks `InvalidHold` as our tool parser contract; next step checks C binary-feed reader. |
| `keyboard_state_at_sets_only_the_scheduled_dik_bytes` | `FUN_005441b0` (`0x5441b0`/`0x1441b0`) `GetDeviceState` `0x100` bytes at `+0x88` indexed by `+0x344` DIK; `FUN_00544a40` (`0x544a40`) `byte & 0x80`; `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30` | CONFIRMED | Doc comment cites bit-7 state rule, EV and reference-model seam. |
| `keyboard_state_at_clears_the_dik_after_hold` | `FUN_00544a40` release arm on `(byte & 0x80) == 0` and `FUN_005441b0` (`0x5441b0`/`0x544a40`); `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30` | CONFIRMED | Doc comment cites release bit clear, EV and reference-model seam. |
| `events_until_marks_a_press_with_the_exe_flag` | `FUN_00544ca0` buffered arms `(dwData & 0x80) != 0` on second dword of 16-byte records (VA `0x544ca0`, file `0x144ca0`); `ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99` | CONFIRMED | Doc comment cites `dwData` bit-7 press flag, EV and seam. |
| `events_until_marks_a_release_without_the_exe_flag` | `FUN_00544ca0` release arm `(dwData & 0x80) == 0` (VA `0x544ca0`, file `0x144ca0`); `ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99` | CONFIRMED | Doc comment cites release flag clear, EV and seam. |
| `encode_feed_writes_the_little_endian_header_and_first_record` | `O2DI1701` container is Rust-to-C only; exe `GetDeviceData` record is `dwOfs/dwData/…` (`FUN_00544ca0` file `0x144ca0`); `ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99` | OPEN DEVIATION | Comment distinguishes feed.bin layout from DirectInput records; next step audits C translation. |
| `encode_feed_writes_release_with_pressed_bit_clear` | Code bit `0x100` is C-reader convention; exe tests `dwData & 0x80` (`FUN_00544ca0` file `0x144ca0`); `ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99` | OPEN DEVIATION | Comment notes bit 8 -> bit 7 translation happens in C DLL; next step verifies it. |
| `pinned_chart_feed_compiles_when_the_local_schedule_is_present` | `KEY_7` default `0x26` in `FUN_00543290` (file `0x143290`); 403/`2400`/`90240` are external file pins; `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30` | OPEN DEVIATION | Comment labels external schedule counts/times non-exe with regeneration next step. |

## `crates/di-interposer/src/chart_schedule.rs` (7)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `groups_land_on_exact_tempo_map_ms_with_lane_diks` | `FUN_00543290` KEY defaults (file `0x143290`); `FUN_00571d60` 192-tick `240000/BPM` f32 tempo (file `0x171d60`) and `OR 0xc00` floor sites (`0x1722a8` etc.); `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30`, `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97`, `ev_bbb15496d8b7998bb34190e920de87205cc06a13722c73d0312dd5441b2560ae` | CONFIRMED | Doc comment cites DIK/tempo EVs, `di-chart-schedule` live chain and lane mapping seam. |
| `window_keeps_only_inclusive_bounds` | Tempo math `FUN_00571d60` (file `0x171d60`) exe-pinned; `[start_ms, end_ms]` window is CLI-only; `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97` | OPEN DEVIATION | Comment marks inclusive window filter as our CLI contract with a CLI end-to-end next step. |
| `tick_at_ms_inverts_every_emitted_onset` | `FUN_00571d60` f32 `240000/(bpm*192)` accumulation + `OR 0xc00` floor (VA `0x57211b`/`0x5722a8`/`0x57230b`, file `0x17211b` etc.); `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97`, `ev_bbb15496d8b7998bb34190e920de87205cc06a13722c73d0312dd5441b2560ae` | CONFIRMED | Doc comment cites tempo step/floor EVs and inverse-math seam. |
| `hold_head_pairs_with_next_same_lane_tail_record` | `FUN_00575fa0` `(p & 0x3000000) == 0x2000000` (VA `0x5760ff` file `0x1760ff`); `FUN_005772f0`/`FUN_00576540` bit-24 tail; `ev_4f694453e94287bfe1df9d5b2073edda5c46f74c6947940b94b3bcebf5b57771`, `ev_96ed83352c49cfa06f2c6fa6ad1e6a29c65efdcb28bd5fc3a61444f60e34a353`, `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97` | CONFIRMED | Doc comment cites head/tail mask EVs, exact span math and `di-chart-schedule` chain. |
| `hold_groups_hold_the_head_and_consume_the_tail_record` | `FUN_00576540` keydown skips bit-24 records and keyup tiers tails (VA `0x576540` file `0x176540`); head mask in `FUN_00575fa0`; `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97`, `ev_4f694453e94287bfe1df9d5b2073edda5c46f74c6947940b94b3bcebf5b57771` | CONFIRMED | Comment pins hold-to-tail/no-repress at tail against exe judge; notes group sort order is ours. |
| `hold_schedule_text_carries_the_span_and_round_trips` | Fresh `ev_1757a30bef10ce803ea425f663d5510f8180acf6e7691aa77de0d80c83e1b975` (`FUN_00543290` KEY_7 0x26) + `ev_ed97717dfef6bb4c2e8dca16f56b5020ce75d7916d702776f64798f0bf83ba75` (`FUN_00575fa0` head mask `(p & 0x3000000)==0x2000000`); `@` text syntax ours | OPEN DEVIATION | Tool grammar policy; next step pipe `di-chart-schedule --holds` to C feed on rig (#699, #916). |
| `schedule_text_round_trips_through_parse_schedule` | Fresh `ev_1757a30bef10ce803ea425f663d5510f8180acf6e7691aa77de0d80c83e1b975` (`FUN_00543290` DIK defaults); bare-tap text syntax ours | OPEN DEVIATION | Tool grammar policy; next step CLI-to-C feed count on Wine pack (#699, #916). |

## `crates/o2jam-text/src/font.rs` (11)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `garbage_bytes_are_not_a_font` | Exe creates fonts by name via `FUN_004e47a0`/`FUN_0041c860` (file `0xe47a0`), never parses font bytes; `ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826` | OPEN DEVIATION | Comment marks ab_glyph input validation as non-exe with `FUN_0041c860` failure next step. |
| `stand_in_text_preserves_non_ascii_without_question_marks` (was `ascii_stand_in_maps_non_ascii_to_question_marks`) | Fresh `ev_47e3cda706ae2a298c7ef4f0a4433f82d1acc88cb6384bf984d9da67ec776ae3` (`FUN_0042c4c0` passes raw bytes to `TextOutA`, never `?`-substitutes) | FIXED CODE | Root fix: `ascii_stand_in` renamed `stand_in_text` and preserves every character verbatim; test rewritten/red-proved (old mapped `한글` to `??`). |
| `absent_font_draws_the_ascii_stand_in_cells` | Fresh `ev_47e3cda706ae2a298c7ef4f0a4433f82d1acc88cb6384bf984d9da67ec776ae3` (`FUN_0042c4c0`/`FUN_0041c860`/`FUN_004e47a0`) + `ev_67fd0c9a2ad94715a28190aa557116856ba77c0fd9d4de7c8759910d9d7ad555` (`FUN_0041c620` retries Gulimche then error, no box glyph fallback) | OPEN DEVIATION | Owner fallback policy: cells/0.6 em are ours; next rendered diff vs 7.55 or ADR (#916). |
| `stand_in_measure_counts_every_character` | Fresh `ev_67fd0c9a2ad94715a28190aa557116856ba77c0fd9d4de7c8759910d9d7ad555` (`FUN_0041c7e0` GetTextExtentPoint32A on `A`, cached `+0x124/+0x128`) + `ev_47e3cda7…` (`FUN_0042c360` whole-string measure); no 0.6 em in exe | OPEN DEVIATION | Fallback metric policy; next rendered diff/ADR (#916). |
| `newline_starts_a_new_row_without_the_system_face` | `FUN_0042c4c0` passes `_strlen` to one `TextOutA` with no LF split (VA `0x42c4c0`, file `0x2c4c0`); `ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826` | OPEN DEVIATION | Comment corrects implied exe newline claim: `TextOutA` has no LF handling here; `paint_text_into_rect` splits on shell side. |
| `stand_in_measure_uses_the_widest_line_for_multiline_text` | Fresh `ev_47e3cda706ae2a298c7ef4f0a4433f82d1acc88cb6384bf984d9da67ec776ae3` (`FUN_0042c360` measures whole string once, DrawTextA flag `0x10` `DT_WORDBREAK`); widest-row rule is our fitter | OPEN DEVIATION | Fitter policy; next rendered diff of multiline notice/ADR (#916). |
| `cp949_draw_without_font_reaches_the_stand_in` | `FUN_00406360` unchecked `MultiByteToWideChar` result vs our lossy decode; `TextOutA` `FUN_0042c4c0`; `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30`, `ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826` | OPEN DEVIATION | Comment notes test compares `draw_text_cp949` with its own inner call (self-consistency), test-only helper. |
| `system_face_rasterizes_latin_and_hangul_when_present` | Exe uses GDI `Trebuchet MS`/`Arial`/`굴림체` via `TextOutA` (`FUN_0042c4c0`/`FUN_004e47a0`); owner ADR uses ab_glyph; `ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826` | OPEN DEVIATION | Comment labels owner-approved ab_glyph substitution and cites rendered-compare next step. |
| `system_face_draws_shaped_text_when_present` | Fresh `ev_47e3cda706ae2a298c7ef4f0a4433f82d1acc88cb6384bf984d9da67ec776ae3` (`FUN_0042c4c0`/`FUN_0042c730` TextOutA/halo loops, page DC); ab_glyph advances ours | OPEN DEVIATION | Test now computes expected edge from face `h_advance` independently; owner-approved rasterizer substitution stays OPEN to rendered diff (#916). |
| `system_face_cp949_draw_matches_decoded_draw_when_present` | CP949 codepage `0x3b5` in `FUN_00406360` (file `0x639a`); test RHS calls same `draw_text` inner fn; `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30` | OPEN DEVIATION | Comment flags self-comparison seam and cites rendered caption comparison next step. |
| `shaped_text_clips_at_image_edges` | Fresh `ev_47e3cda706ae2a298c7ef4f0a4433f82d1acc88cb6384bf984d9da67ec776ae3`: `FUN_0042c4c0` draws into page DC from `FUN_0042c0a0` (page vtable +0x44), GDI clips to surface bounds; `Image::paint` bounds are the canvas surface | CONFIRMED | Strengthened test: fully-outside draws nothing; negative and right/bottom partial draws equal exact crops of an unclipped reference (no production change). |

## `crates/o2jam-text/src/decode.rs` (6)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `korean_syllables_decode_as_cp949` | `FUN_00406360` CP949 `0x3b5` at VA `0x40639a` (file `0x639a`), `FUN_004063e0` WCTMB `0x3b5` (file `0x63e0`); `C7D1`=`U+D55C`, `B1DB`=`U+AE00`; `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30`, `ev_25f42fe7e735903cab846a91860c7e0a6d101954cdfbdf7c8045933e96017cc9` | CONFIRMED | Doc comment cites codepage 949 EVs, syllable mapping and test-only strict-codec seam. |
| `ascii_runs_mixed_with_korean_decode_verbatim` | `FUN_00406360` codepage `0x3b5` MB2WC (file `0x639a`); `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30`, `ev_25f42fe7e735903cab846a91860c7e0a6d101954cdfbdf7c8045933e96017cc9` | CONFIRMED | Doc comment cites CP949 codepage EVs and ASCII/two-byte pairing seam. |
| `empty_input_decodes_to_empty_text` | `FUN_0042c4c0` `_strlen` convention, rejects NULL only (file `0x2c4c0`); `FUN_00406360` CP949 call; `ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826`, `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30` | CONFIRMED | Doc comment cites NUL-terminated convention and empty-input codec identity. |
| `unpaired_lead_byte_is_an_error_not_lossy_text` | `FUN_00406360` uses `MB_ERR_INVALID_CHARS` (`8`) at `0x40639a` but ignores `MultiByteToWideChar` return and returns `void`; `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30`, `ev_71acfa2b6fb1348ac7ca89558d605e9b217d87a377dc396b308554986a09e3b8` | OPEN DEVIATION | Comment pins flag `8` yet unchecked return: exe has no `Err`/`sample` channel; next step traces callers. |
| `lossy_decode_replaces_unmappable_bytes` | `FUN_00406360`/`FUN_004063e0` pass `lpDefaultChar = NULL` (`0`) to `WideCharToMultiByte` (files `0x6360`/`0x63e0`); `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30` | OPEN DEVIATION | Comment notes U+FFFD is WHATWG policy, cites live `paint_cp949_into_rect` lossy chain and Wine probe next step. |
| `malformed_sample_truncates_to_four_bytes` | Exe converter returns `void` (`FUN_00406360` file `0x6360`); client errors use `FUN_005a35c0` popups; `ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30`, `ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3` | OPEN DEVIATION | Comment marks 4-byte head and Display string as Rust-only diagnostic contract. |

## `crates/o2jam-file/tests/malformed_corpus.rs` (7)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `opi_parser_rejects_corpus_mutations` | `FUN_0040a5e0` (VA `0x40a5e0` file `0xa5e0`): `0x32` `FUN_005a35c0` only on empty filename; non-empty open fail -> `FUN_005a8840(2/3/4,0)` + `FUN_00478c50(0x10)`; `0x10` header `FUN_004069b0` count ignored, returns `void`; `ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba`, `ev_184f6c2203acd3eb4cb26a574ffaf53539e5fe65d9d7b4ca0f94273b7c572477` | OPEN DEVIATION | Fixed false open-failure `FUN_005a35c0` popup claim; next step traces post-header table read and `FUN_005a8840`/`FUN_00478c50` downstream. |
| `ojn_parser_rejects_corpus_mutations` | `FUN_005718b0` returns `1` on `<300`/bad magic/song id (VA `0x5718b0` file `0x1718b0`); `FUN_00571d60` aborts walk on kind `>0x21`/count `>0xc0`; `ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99`, `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97` | OPEN DEVIATION | Comment cites integer-return validator/loader abort vs `FileError` variants. |
| `ojm_parser_rejects_corpus_mutations` | `FUN_00412620` exact-length (`bytes_read == requested`, else `0`) in header/entry reads and `FUN_0054ef60` body reads (`ev_d61587610d1c26b280550a4f2656a39e7a773a3ef61363adb60db0061f38fc18`, `ev_40b1f8420ff2143530dc7f4f0b38ad42c1b92cfd9f55533a8ff22f9b54d5e6a5`); short body aborts in `FUN_005734e0` close+return (`ev_984e0c048fa73a3be2576c81eb75d87179ed262a9114788c4efb2e8dbecf0899`); sniffer `0` silent abort `ev_882a1bb77135b9531f1863be005ed4fa067719a71005cb66c43ef8e93e99cb0a` | OPEN DEVIATION | Rewrote comment: none of 4 cases mutates `OggS` (2 short body cuts, size 999, `M`->`X`); exe short-body rejection at sample load IS pinned — OPEN only for Rust `FileError` vs `0`/`void` return shape. |
| `bnd_parser_rejects_corpus_mutations` | `FUN_00548450` (`0x548450`/`0x148450`) `-1` magic, u16 count, malloc `count*0x10`, ignores `FUN_004069b0` (`ReadFile` bytes-read wrapper, never throws) count; `ev_184f6c2203acd3eb4cb26a574ffaf53539e5fe65d9d7b4ca0f94273b7c572477`, `ev_1c6bdce33f724aa4b6c1f3ecc7beea4ad1113b0fbc39a77687cad50ccf6c471e` | OPEN DEVIATION | Dropped settled `FUN_004069b0` short-read next step (pinned: no throw, return ignored); OPEN kept strictly as `FileError` seam. |
| `control_list_parser_rejects_corpus_mutations` | Fresh `ev_36d3124fd2bbcf0489c753d2ca3ce52064ffbd3e7b139a0a9edcb0aac36f3649` (`FUN_00410f40` loader), `ev_34f77c1899b55c9e0ff6671a802e5a9901ebef29fb1828e1aad19d729a1d1707` (`FUN_0040ab40`/`FUN_00411310`), `ev_d6f8cdef15a337bcd5f7962b8dad2c21eb5777925ce6ba3fb662142735441353` (`FUN_004115f0`/`FUN_0040ade0` sscanf `%x` no error return) | OPEN DEVIATION | Exe leniently yields zero/default and ignores extra `}`; our `UnknownFormat` is strict-parser policy. Next: owner ADR (#905, #916). |
| `item_table_parsers_reject_corpus_mutations` | `FUN_0052cff0` (`0x52cff0`/`0x12cff0`) `row_id > count` abort `0` + `FUN_00406af0` ignores short-read count returning `local_8`; `ev_d1666820f36e13b9b51c3de5b1bc1a02816792536eb70407277c327b2e2a87e9`, `ev_5531e729774a5e830dc8b8bd36d66bd444fccb49098e51ecb30bdc0d23a198ca`, `ev_184f6c2203acd3eb4cb26a574ffaf53539e5fe65d9d7b4ca0f94273b7c572477` | OPEN DEVIATION | Dropped settled `FUN_00406af0`/short-read next step; next steps keep only `SetInfo` sibling-reader check and Wine visible outcome. |
| `song_list_parser_rejects_corpus_mutations` | `FUN_00479f90` (`0x479f90`/`0x79f90`) count loop `FUN_004069b0(…,300)` ignored short reads -> `FUN_0047dd60` vector push (`ev_2d672f40af43a8aad30303a8249ebf57701cc91eeedfc33d042f255b380a85f5`) -> `FUN_00484650` raw `0x6d`-dword copy no magic check (`ev_48c7123571191ed4a6066e1eb6b6f8b891986f6de09f8111b337556c881a46e4`); `ev_e3d2a87f9aa690e8f14383f40c8e110c93e7b09655d8a160c04152ddfcc658c2` | OPEN DEVIATION | Dropped settled `FUN_0047dd60` next step; compat fallback arm removed, but `parse_ojn_list` still checks `bytes[8..11]` `ojn` magic gate in count path (`ojn.rs:390`); exe acceptance of flipped magic/short tails pinned. |

## `crates/o2jam-file/tests/archive_reader.rs` (5)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `valid_archive_lists_chosen_entries_with_bodies` | `FUN_00475990`/`FUN_0040a5e0` archive open (files `0x75990`/`0xa5e0`), `FUN_00408940` path setter (file `0x8940`); `ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3`, `ev_e3d2a87f9aa690e8f14383f40c8e110c93e7b09655d8a160c04152ddfcc658c2` | OPEN DEVIATION | Comment notes synthetic `test_archive` builder checked through our own reader with pack trace next step. |
| `truncated_header_fails_as_too_short` | `FUN_0040a5e0` ignores `FUN_004069b0` count on `0x10` read and returns `void` (8-byte file not rejected at open); `FUN_005a35c0` only on empty filename; `ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba`, `ev_184f6c2203acd3eb4cb26a574ffaf53539e5fe65d9d7b4ca0f94273b7c572477` | OPEN DEVIATION | Fixed `FUN_005a35c0` popup error and dropped settled `FUN_004069b0` next step; next step traces post-header reader/Wine outcome. |
| `slot_count_past_end_fails_as_truncated` | Fresh `ev_1757a30bef10ce803ea425f663d5510f8180acf6e7691aa77de0d80c83e1b975` (`FUN_0040a5e0` ignores header read count) + `ev_a349f31c1b8617627af317031d4941634ef3d006d35ad26c86595f6d4ab22b1e` (`FUN_00406ca0` seek / `FUN_004069b0` short reads) + `ev_7a686bdeb57cbe4f7eb5239afa21e117a15381af621dfb634c0721be3fe1e6a2` (`FUN_0040a9c0` `-0x98*count` seek, unchecked rows) | OPEN DEVIATION | Exe has no bounds/error path; our checked `Truncated` is strict-parser policy. Next: owner ADR (#905, #916). |
| `body_size_past_end_fails_as_truncated` | Exe `PackingFile` entry read path not pinned to `data_offset+size` error return; `FUN_0040a5e0` returns `void` / `FUN_00478c50(0x10)`; `ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3`, `ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba` | OPEN DEVIATION | Replaced wrong `FUN_005a35c0` popup mention with `FUN_005a8840`/`FUN_00478c50(0x10)`; rest unchanged. |
| `corrupt_variant_fails_to_parse` | `build_corrupt_archive` internal mutation unspecified in test (`.is_err()` only); `ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3` | OPEN DEVIATION | Comment flags opaque helper/weak `.is_err()` and next step to name mutation or dedup. |

## `crates/o2jam-file/tests/full_pack_sample.rs` (4)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `full_pack_sample_manifest_pins_twelve_charts` | `12` is a #737 sampling quota on test-local `PinnedChart`; exe loads paths in `FUN_00475990` (file `0x75990`); `ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3` | OPEN DEVIATION | Comment notes test-local helper, 12-quota origin and gate next step. |
| `sample_manifest_digests_are_full_length_hex` | SHA-256 not used by exe chart validator `FUN_005718b0` (file `0x1718b0`); test-local string check; `ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99` | OPEN DEVIATION | Comment notes `is_ascii_hexdigit` also allows uppercase vs lowercase doc; next step tightens hex case. |
| `full_pack_sample_compares_every_pinned_chart_hash` | Shipped chart SHA-256 digests are install-data pins; `FUN_005718b0`/`FUN_00571d60` check size/magic/events only; `ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99` | OPEN DEVIATION | Comment labels data-hash pins and cites `Music_Full.exe` clean-extraction manifest cross-check. |
| `full_pack_sample_rejects_a_changed_chart_hash` | Test-local `verify_charts` self-test; no exe/production SHA-256 check; `ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99` | OPEN DEVIATION | Comment notes self-test of test-local helper and fixed pid-less temp dir collision risk. |

## `crates/o2jam-file/tests/real_data_gate.rs` (5; brief estimated 4)

Extra uncovered test: `absent_pack_reports_skip_and_returns_no_directory` had `//` lines between `#[test]` and `fn`.

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `fixture_roots_do_not_collide_for_repeated_calls` | Temp root naming is test hygiene; exe loads fixed `Image\...` paths in `FUN_00475990` (file `0x75990`); `ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3` | OPEN DEVIATION | Doc comment added above `#[test]` with EV, test-hygiene seam and note. |
| `absent_pack_reports_skip_and_returns_no_directory` | Exe missing-data uses `FUN_00478c90(1,0xffe,…)` (`FUN_00479f90`) or `FUN_0040a5e0` non-empty open-fail `FUN_005a8840(2/3/4,0)` + `FUN_00478c50(0x10)` (no `FUN_005a35c0`); `ev_e3d2a87f9aa690e8f14383f40c8e110c93e7b09655d8a160c04152ddfcc658c2`, `ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba` | OPEN DEVIATION | Fixed `FUN_0040a5e0` `FUN_005a35c0` claim to `FUN_005a8840`/`FUN_00478c50(0x10)`; proper `///` doc above `#[test]` with `#916`. |
| `present_pack_with_missing_archive_fails_instead_of_skipping` | `pack_dir_for_test` panic-on-gap is test gate #906; `FUN_0040a5e0` missing `Avatar.opa` path -> `FUN_005a8840(2,0)` then `FUN_00478c50(0x10)` (no `FUN_005a35c0`); `ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba` | OPEN DEVIATION | Corrected open-failure behavior; next step decompiles `FUN_005a8840` and `FUN_00478c50` downstream. |
| `present_pack_with_all_artifacts_returns_the_data_directory` | 3-archive/14-chart floor is #906 test gate rule; exe `FUN_00475990` loads directly (file `0x75990`); `ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3`, `ev_e3d2a87f9aa690e8f14383f40c8e110c93e7b09655d8a160c04152ddfcc658c2` | OPEN DEVIATION | Doc comment marks gate floor non-exe and cites `OJNList` count read for follow-up. |
| `real_install_root_gate_does_not_skip_when_archives_are_present` | `pack_dir_for_test` is test-only seam; `FUN_0040a5e0` missing `Interface1.opi` -> `FUN_005a8840(3,0)` then `FUN_00478c50(0x10)` (no `FUN_005a35c0`); `ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba` | OPEN DEVIATION | Dropped next step asserting `FUN_005a35c0` on missing `Interface1.opi`; next step traces `FUN_00478c50(0x10)`/`FUN_005a8840(3,0)`. |

## `crates/o2jam-file/tests/ojn_effect_flags.rs` (2)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `o2ma757_value_class_counts_and_empty_flag_table` | `FUN_00571d60` value-class branch `9..=33` (max `0x21`) `+0x504`, sole `0x4000000` test VA `0x572a4f` (file `0x172a4f`), 1000-byte `local_704[(raw&0xfff)-1]=1`; `FUN_005734e0` `+1000` staging (file `0x1734e0`); `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97`, `ev_7527d751018b9b6be8f1e16b2a68c9aba2007d035e8569bf5b8fb9e8996dd86a`, `ev_c707839c1b09a5d252df10e084f7eb6e9e68677360d6d2a83f7dc5c5a69bad5b` | CONFIRMED | Replaced bare `ev_583c01f2…` comment with fresh full EVs; separates rule from shipped `307/247/234` vectors and names `effect_state.rs` seam. |
| `tutorial_flag_table_marks_intro_slots_zero_through_eleven` | `FUN_00571d60` 1000-byte flag table store; `FUN_005734e0` (`0x5734e0`/`0x1734e0`) reads `param_2[slot]` and registers `slot + 1000`; `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97`, `ev_c707839c1b09a5d252df10e084f7eb6e9e68677360d6d2a83f7dc5c5a69bad5b` | CONFIRMED | Replaced `ev_129849d1…` shorthand with fresh full `FUN_005734e0` EV; labels `13`/`0..=11` shipped vectors and notes `<1000` guard not exercised. |

## `crates/o2jam-file/tests/ojn_bit26_sweep.rs` (1)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `shipped_charts_set_bit26_only_on_tutorial_bgm_records` | `FUN_00571d60` (VA `0x571d60` file `0x171d60`) value-class kinds `9..=0x21` (7-key, max kind `0x21`, lane kinds `2..=8` excluded) + 1000-byte `local_704[(raw&0xfff)-1]` table; `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97`, `ev_7527d751018b9b6be8f1e16b2a68c9aba2007d035e8569bf5b8fb9e8996dd86a` | WRONG TEST | Replaced two tautological non-Tutorial asserts (both entailed by `sweep_chart` filter) with red-capable kind `9..=0x21` and low-12 slot `1..=1000` asserts; name kept unchanged for `scripts/gate-check.sh`. Red-proved by temporary range/kind mutations (both FAIL, restored PASS). Updated `docs/ojn-bit26.md`. Fixed inline comment label `Non-exe per-hit rules` -> `Exe-derived per-hit rules`. |

## `crates/o2jam-dump/src/dump_ojm.rs` (4)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `m30_fixture_lists_ids_sizes_and_stream_total` | `FUN_0054e930` `0x1c` M30 header and `FUN_0054eca0` `0x34` entries (files `0x14e930`/`0x14eca0`), slot field `+0x2c` in `FUN_005734e0`; `ev_06a7089a04d6da31d927af0c8aae37fba60279715564a916f9b8aad2127e3c23`, `ev_c707839c1b09a5d252df10e084f7eb6e9e68677360d6d2a83f7dc5c5a69bad5b` | OPEN DEVIATION | Comment separates exe-consistent fixture strides from tool-only report strings; next step asserts struct fields. |
| `old_omc_fixture_lists_names_without_ids` | Single OMC loader `FUN_0054ea90`->`FUN_0054e7c0` (`OMC`->`0x20009` at version 0)->`FUN_0054e930` (seek 0, exact 20-byte read via `FUN_00412620`)->`FUN_0054ebe0`/`FUN_0054eca0` (u16 counts at `+4`/`+6`, offsets at `+8`/`+12`, mode-3 `0x24` entries; `FUN_0054f7f0` only skips body bytes); `ev_882a1bb77135b9531f1863be005ed4fa067719a71005cb66c43ef8e93e99cb0a`, `ev_a5817cb713f962c1b1461a073ea3f4f17918c8b9867ecaa885c0e7384a0c3b26`, `ev_a45953a6bbf0f6042ba107783b935c5ebd06235f774f4fc817c08b1669dbfdc2`, `ev_fbc4570477b2c9c3c43033e5c916f0b8dd5bab17c9c1c4e77471eca77e129605`, `ev_92439b55fdcea23671b0a7c857fed430fe61224e509a91c340cf70eb7b1c532a`, `ev_5679dc94434bb9a199d0d38c348d6c3c0600661880be952e4a6afb0083a4f595`, `ev_d5ff8e07ed08bb0edb3c62af0a23b02ccecdca8be6a74a9cbe8eefcd01999979` | WRONG TEST | Old 16-byte fixture had u16 `+4`/`+6` = 0 so the exe reads 0 samples while test asserted 2. Rebuilt with 20-byte header (mode-3 count 2 at `+6`, offsets 20 at `+8`/`+12`) and added `mode2 entries: 0`/`mode3 entries: 2` asserts. Red-proved by setting fixture `+6` count to 0 (FAIL, restored PASS). **Production WRONG CODE follow-up (not fixed here):** `parse_omc` (`ojm.rs:779`, `check_omc_header` at `721-738`) allows 16 bytes (`off < 16`) vs exe 20-byte exact read and ignores mode-3 count at `+6` (walks to EOF); real `BGM.ojm` has 20-byte header (`u16+4=0, u16+6=10, u32+8=20, u32+12=20`). Next code step: fix or ADR-record `parse_omc` (#916). |
| `new_variant_fixture_lists_both_tables_with_audio_params` | `FUN_0054e930` u16 counts at buffer `+4`/`+6`, `FUN_0054eca0` `0x38`/`0x24` strides and mode-3 seek at buffer `+12` (`+0x174`); `ev_06a7089a04d6da31d927af0c8aae37fba60279715564a916f9b8aad2127e3c23` | OPEN DEVIATION | Comment cites verified table geometry vs our report labels; next step pins PCM decode params. |
| `garbage_bytes_report_an_error` (dump_ojm) | Sniffer `0` -> `FUN_0054ea90` calls `FUN_0054eb10` and returns `0` with no popup; both callers (`FUN_005734e0` and `0x550db0`) close and return on `0` with no popup (silent abort pinned); `ev_882a1bb77135b9531f1863be005ed4fa067719a71005cb66c43ef8e93e99cb0a`, `ev_00ed63765d8e42057cef58960b8ea0cf413efff3b8c28f828d95ff32b90293b1` | OPEN DEVIATION | Comment states exe silent abort is settled; OPEN only as dump-tool `anyhow::Err` contract with CLI exit-code/stderr next step. |

## `crates/o2jam-dump/src/dump_ojn.rs` (3)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `tutorial_fixture_shows_header_map_and_level_ranges` | `FUN_00571d60` slice start at header `+284` (`+0x814` - `+0x6f8`) and event counts at `+64` (`+0x738` - `+0x6f8`); `FUN_005718b0` `>=300` check (file `0x1718b0`); `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97`, `ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99` | OPEN DEVIATION | Comment maps fixture offsets to fresh loader reads but marks report lines tool-only. |
| `tutorial_fixture_counts_kinds_and_note_totals` | `FUN_00571d60` lane kinds `2..key_count+2` (`2..=8`) vs value class `>=9`, both accept full dword `!= 0` (file `0x171d60`); `ev_60fab9f3923357051a15a66a11c300394aa60d9c85c60648b5fafd8c2a43e79b`, `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97` | OPEN DEVIATION | Comment distinguishes matching kind split from differing value filter (`decode_note_value` requires `raw & 0xffff != 0`, exe requires `raw != 0`); next step ADRs the value filter. |
| `garbage_bytes_report_an_error` (dump_ojn) | `FUN_005718b0` returns `1` on `<300` (`ev_49beb0b012b0bbc26a5f0a536536350caabd12d26086989cf9d48cac4513ce99`); on validator `1` `FUN_00571d60` frees `local_a54` and returns `void` with no popup (silent abort pinned, `ev_60fab9f3923357051a15a66a11c300394aa60d9c85c60648b5fafd8c2a43e79b`) | OPEN DEVIATION | Dropped false implication that `parse_ojn` checks size first (`decrypt_ojn_new_format` + `detect_kind` run before `plain.len() < 300`); dropped settled validator-1 next step; next step pins CLI exit/stderr contract. |

## `crates/o2jam-dump/src/rect_query.rs` (3; brief estimated 2)

Extra uncovered test: `no_coords_on_unknown` had `//` lines between `#[test]` and `fn`.

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `resolves_known_control_rect` | `FUN_00548640` (VA `0x548640`, file `0x48640`) ordinal `(code & 0xfff) - 1` into `0x10`-stride 4-dword rect copy; `ev_c707839c1b09a5d252df10e084f7eb6e9e68677360d6d2a83f7dc5c5a69bad5b` | CONFIRMED | Doc comment cites ordinal/rect EV, `o2jam-dump` `main` chain, and notes `min` vs `saturating_sub` asymmetry on inverted rects. |
| `unknown_control_fails_loudly` | Fresh `ev_d6f8cdef…` (`FUN_004115f0` stores code at record +0, id at +4), `ev_36d3124f…` (`FUN_00410f40`/`FUN_00411310` path), `ev_ed97717dfef6bb4c2e8dca16f56b5020ce75d7916d702776f64798f0bf83ba75` (`FUN_00548640` numeric `(code&0xfff)-1`, zero-rect miss) | OPEN DEVIATION | Stage-1 name bail is tool contract; stage-2 numeric fallback pinned. Next: locate exe name-to-code consumer or ADR (#916). |
| `no_coords_on_unknown` | Same stage-1 string-name bail vs `FUN_00548640` numeric out-of-range ordinal zero rect; `ev_c707839c1b09a5d252df10e084f7eb6e9e68677360d6d2a83f7dc5c5a69bad5b`, `ev_faa168c38351cb5b5dd8c7c34904694a769970060c3ce32d86128cc0e525b482` | OPEN DEVIATION | Proper `///` doc above `#[test]` (`#916` + next step); body asserts error names `IDC_MISSING`; comment separates stage 1 from `FUN_00548640` stage 2. |

## `crates/o2jam-game/src/lib.rs` (2)

`lib.rs` has **91** `#[test]`s: **88** match a row in prior ledger tables (counting table
rows with `(was ...)` in the first cell, e.g. `jam_gauge_bar_wraps_at_the_exact_threshold`
at `playing-test-audit-game.md:134`), **2** are the assigned rows below, and **1** —
`pill_saved_bad_scores_cool_base_and_continues_combo` — matches only rename prose
(`docs/parity/playing-test-audit-live-1.md:184`, renamed from
`pill_saved_bad_scores_cool_base_and_freezes_combo` which IS a row at
`docs/parity/playing-test-audit-game.md:111`). That last test was outside this pass's
assigned list because its current name matched prose rather than a table row; it is
noted here for a follow-up row rather than counted as an assigned row.

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `grade_max_reference_subtracts_26_and_wraps_below` | `FUN_004c22c0` (VA `0x4c22c0` file `0xc22c0`): `SUB EAX,0x1a` at file `0xc22f2`, unsigned `XOR EDX,EDX`/`DIV 0x19` at `0xc22f5`/`0xc230a`, `IMUL 0xc8` at `0xc2319`, 32-bit wrap; `ev_8898753f241603563edae16e9078306b4c15d1da7dac801eaef11398a69d8d2f`, `ev_4f694453e94287bfe1df9d5b2073edda5c46f74c6947940b94b3bcebf5b57771` | CONFIRMED | Replaced `ev_dd250fed…` shorthand and false "word 0 defensive guard" claim with fresh assembly EVs, exact wrap math and verified live chain through `paint_result` -> `ScreenGame::grade`. |
| `grade_plate_uses_the_wrapped_reference_below_26` | `FUN_004c4dd0` (VA `0x4c4dd0` file `0xc4dd0`): life `DAT_0077ee50==0` -> 1 (here full life), first band `score < 0.30*ref` -> 2; `FUN_004c22c0` wrap refs; `ev_96ed83352c49cfa06f2c6fa6ad1e6a29c65efdcb28bd5fc3a61444f60e34a353`, `ev_8898753f241603563edae16e9078306b4c15d1da7dac801eaef11398a69d8d2f` | CONFIRMED | Replaced shorthand EV and false "defensive off arm" claim with fresh chooser/reference EVs and live chain. |

## `crates/o2jam-game/tests/ojn_bit26_pipeline.rs` (1)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `synthetic_bit26_lane_note_is_preserved_and_never_arms_hold` | `FUN_00571d60` lane arm stores raw word verbatim into `+0x42c` without bit-26 test (kinds 2/3 -> hits; kind 9 -> value-class `+0x504`); hold masks `(p&0x3000000)==0x2000000` (`FUN_00575fa0`) and `0x1000000` (`FUN_005772f0`/`FUN_00576540`) exclude bit 26; `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97`, `ev_7527d751018b9b6be8f1e16b2a68c9aba2007d035e8569bf5b8fb9e8996dd86a`, `ev_4f694453e94287bfe1df9d5b2073edda5c46f74c6947940b94b3bcebf5b57771`, `ev_96ed83352c49cfa06f2c6fa6ad1e6a29c65efdcb28bd5fc3a61444f60e34a353` | CONFIRMED | Added full fresh EVs and `stage_chart_bytes` live chain. Renamed test from `..._judge_invisible` to `..._never_arms_hold` because exe's lane arm still admits a bit-26-only note as a tap candidate — only hold masks are avoided. |

## `crates/o2jam-net/tests/dispatch_inventory.rs` (3)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `every_dispatched_id_has_an_inventory_entry` | `FUN_00558080` (VA `0x558080` file `0x158080`) dispatches explicit opcode compares/switch cases, whereas test scrapes our Rust source + `net-protocol.md`; `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97` | OPEN DEVIATION | Doc comment above `#[test]` names exe switch-table gap (exe-only opcodes missing from Rust pass) and next step to derive required set from switch tables. |
| `every_inventory_row_names_a_codec_or_an_open_status` | Exe binds opcodes to handler functions (`FUN_00558080` file `0x158080`), not string prefixes; test checks `contains("OPEN")` or `starts_with("o2jam-net::")` only; `ev_bc015cb593c0999433a0212a3b279103ab842c7de988d9b65605e4fc9b667f97` | OPEN DEVIATION | Doc comment notes substring/prefix laxity and next step resolving codec paths to real symbols. |
| `every_inventory_row_cites_evidence` | Fresh `ev_ed97717dfef6bb4c2e8dca16f56b5020ce75d7916d702776f64798f0bf83ba75` (`FUN_00558080` switch-table dispatch to handlers); test checks only non-empty/`!= "-"` | OPEN DEVIATION | Doc lint policy; next: derive required opcode set from switch tables and require ev_/FUN_ citations cross-checked to targets (#916). |

## `crates/wl-smoke-compositor/src/driver.rs` (1)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `smoke_game_args_never_opt_into_hardware_audio` | `--no-sound` is our #283 harness fence, not an exe CLI flag (exe sha256 `83a04541…72c823b`); `ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8` | OPEN DEVIATION | Added EV, live example chain (`frame_callback_smoke:126`/`input_smoke:176`) and next step; notes `spawn_game` appends `extra_args` after `GAME_ARGS` (unchecked here). |

## `crates/wl-smoke-compositor/src/state.rs` (1)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `click_sequence_is_enter_motion_button_button_leave` | Wayland `wl_pointer`/`BTN_LEFT 0x110` contract is Linux client-side, not exe Win32/DI input; `ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8` | OPEN DEVIATION | Platform seam policy; `click_at` has no production/example caller. Next: wire into `input_smoke` or remove (#916). |

## OPEN deviations and next evidence steps (57 OPEN DEVIATION tests)

No OPEN item below claims exe parity. Each test's doc comment also carries its
specific `next evidence step:`. Summary by family:

1. **DI feed container, schedule grammar and fallback timings (11 OPEN in `di-interposer`)**
   (`schedule_to_dik_feed` 8 OPEN: parse groups/dup DIK/80 ms build/80 ms-vs-span mix/invalid hold/encode header/encode release bit 8/pinned 403 groups; `chart_schedule` 3 OPEN: window bounds + 2 text round-trips): the `<ms>:<hex>@hold` grammar, `O2DI1701` binary header, packed `DIK | pressed<<8` bit 8, 80 ms tap fallback and inclusive window filter are our rig tool contracts, never parsed by `OTwo.exe`.
   - Next evidence steps: (a) trace `tools/di-interposer/dinput-interposer.c` `read_feed_entries` -> `GetDeviceData` to prove packed bit `0x100` maps to DirectInput `dwData` bit `0x80` and release to `0`; (b) check Option.ini key-bind UI for duplicate `KEY_n` handling (fresh `FUN_00543290` confirms it allows duplicates: each DIK maps to the lowest matching slot 1..7; `FUN_00544b50` first match); (c) run `di-chart-schedule [--holds]` -> `di-interposer` -> C DLL on a Wine pack and close the judge-registration gap documented in `docs/di-interposer.md` (#699, #916).
2. **ASCII stand-in and modern ab_glyph font pipeline (9 OPEN in `o2jam-text/src/font.rs`)**
   - Closed in this pass: `stand_in_text` preserves characters (no `?` substitution; `FIXED CODE`) and `shaped_text_clips_at_image_edges` pins exact surface-bounds clipping against an unclipped reference (`CONFIRMED`).
   - Exe draws via GDI `TextOutA` (`FUN_0042c4c0`) with `Trebuchet MS`/`Arial`/`굴림체`, no `?` substitution, no box cells, and no LF row loop inside `TextOutA`. ab_glyph + Noto is the owner-approved replacement (`docs/gdi-text.md`), so font metrics, stand-in `0.6` em advance and row steps are not exe-pinned.
   - Remaining internal-consistency tests: `cp949_draw_without_font_reaches_the_stand_in` and `system_face_cp949_draw_matches_decoded_draw_when_present`; `system_face_draws_shaped_text_when_present` now computes its edge from the face `h_advance` directly.
   - Fresh statics: `FUN_0041c620` retries `CreateFontA` with Gulimche then returns error 1; `FUN_0041c860` ignores the error; `FUN_0041c7e0` caches 'A' GetTextExtentPoint32A metrics; `FUN_0042c360` measures the whole string once and selects `DrawTextA` flag `0x10` (`DT_WORDBREAK`) when wider than the rect.
   - Next evidence steps: run `scripts/check-rendered-compare.py` on Latin/Hangul and clipped captions against 7.55 reference frames; ADR the stand-in cell metrics; trace `DrawTextA` multiline flags on the relay-down notice (#916).
3. **Rust codec error/replacement policy (3 OPEN in `o2jam-text/src/decode.rs`)**
   - `DecodeError::Malformed` `sample` (4 bytes) and Display string are Rust-only. Exe `FUN_00406360` passes flag `8` (`MB_ERR_INVALID_CHARS`) to `MultiByteToWideChar(949)` but ignores its return and calls `WideCharToMultiByte` with `lpDefaultChar = NULL`, so neither strict `Err` nor `U+FFFD` lossy replacement is exe-pinned.
   - Next evidence steps: trace `0x406360` callers `0x406100`/`0x4064a0` on conversion failure and run a Windows/Wine `MultiByteToWideChar`/`WideCharToMultiByte` probe on `[0x61, 0x81]` to record actual lossy output bytes (or ADR-pin `U+FFFD`) (#916).
4. **Parser `FileError` taxonomy on malformed synthetic files (12 OPEN in `malformed_corpus.rs` and `archive_reader.rs`)**
   - Exe readers return `0`/`1` or void, `FUN_00478c90` notices or `FUN_00478c50(0x10)` after `FUN_005a8840`, or ignore `ReadFile` byte counts (`FUN_004069b0` returns bytes read, never throws; `FUN_00406af0` also returns `local_8` on short read) — never our `FileError` variants. Statically settled non-rejections/short reads: BND `FUN_00548450` ignores `count*0x10` read count; `OJNList.dat` `FUN_00479f90` -> `FUN_0047dd60` vector push -> `FUN_00484650` raw copy has no magic check (and our `parse_ojn_list` still checks `bytes[8..11]` `ojn` in the count path `ojn.rs:390`; legacy fallback arm removed); OJM `FUN_00412620` exact reads reject short headers/bodies at sample-load time in `FUN_0054ef60` -> `FUN_005734e0` abort (only the `0`/`void` vs `FileError` return shape is unpinned; none of the 4 corpus cases mutates `OggS`); `FUN_0040a5e0` ignores `0x10` header read count (`0x32` popup only on empty filename). `corrupt_variant_fails_to_parse` only asserts `.is_err()` on an opaque helper.
   - Resolved in this pass: the `PackingFile` table reader is `FUN_0040a9c0` — it seeks `-0x98*count` from end and streams `count` rows via `FUN_004069b0`, both ignoring short reads, with no error return; the ControlList parser is `FUN_00410f40`/`FUN_00411310`/`FUN_004115f0`/`FUN_0040ade0`, where `sscanf("%x")` writes zero on bad hex and extra lines are ignored. Both stay OPEN as documented strict-parser policy; next step is owner ADR choosing strict rejection vs exe leniency (#905, #916).
   - Remaining next evidence steps: confirm `SetInfo`/avatar item-table reader sharing; trace downstream of `FUN_005a8840`/`FUN_00478c50(0x10)`; then run mutated files in a scratch Wine install for client-visible outcomes (#905, #916). Production follow-up candidates to ADR/fix: drop `parse_ojn_list`'s non-exe `bytes[8..11]` magic gates and reconcile `parse_ojn` error taxonomy.
5. **Test-local manifest/verifier self-checks and test-data gate policy (9 OPEN in `full_pack_sample.rs` and `real_data_gate.rs`)**
   - Manifest parsing/digest check/`verify_charts` live inside `full_pack_sample.rs` itself; `real_data_gate.rs` pins our `pack_dir_for_test` SKIP/panic policy (#906), not client behavior. `sample_manifest_digests_are_full_length_hex` allows uppercase hex despite doc; `full_pack_sample_rejects_a_changed_chart_hash` uses a shared pid-less temp dir.
   - Next evidence steps: cross-check the 12 SHA-256 digests against the clean 7.55 `Music_Full.exe` manifest; tighten lowercase hex + unique temp dirs; decompile `FUN_005a8840` and `FUN_00478c50` downstream of the already-pinned non-empty `FUN_0040a5e0` open-failure arm (or `FUN_00479f90`'s `FUN_00478c90(1,0xffe,…)` notice target) (#737, #906, #916).
6. **Dump report strings and rect-query errors (9 OPEN: 7 in `dump_ojm.rs`/`dump_ojn.rs`, 2 in `rect_query.rs`)**
   - Tests assert our CLI's English report substrings, which do not exist in the exe; error tests assert `anyhow::Result::is_err()` where exe silent abort is statically pinned (`FUN_0054ea90` sniffer-`0` close + return `0` with no popup, callers return on `0`; `FUN_00571d60` validator-`1` `_free` + `void` return with no popup). OPEN verdicts are only the tool `anyhow` contracts.
   - `old_omc_fixture` has been rebuilt to the 20-byte OMC header and moved to WRONG TEST. **`parse_omc` WRONG CODE follow-up (explicit deviation):** `check_omc_header` (`ojm.rs:721-738`) accepts a 16-byte header vs the exe's exact 20-byte read, and `parse_omc` (`ojm.rs:779`) ignores the mode-3 count at `+6` and walks to EOF instead of the exe's count-bounded loop. Next code step: fix `parse_omc` to a 20-byte header + mode-3 count bound (or ADR an intentional legacy format) with count-mismatch tests (#916). Other next steps: ADR `count_walked_notes` low-16 vs exe full-dword `!= 0` filter, and pin `o2jam-dump` CLI exit/stderr on `Err`.
   - Also `rect_query` has 2 OPEN (`unknown_control_fails_loudly` and `no_coords_on_unknown`): duplicate stage-1 unknown STRING-name `Err` checks in our tool (bail before `.bnd` load), distinct from stage-2 `FUN_00548640` returning a zero rect for an out-of-range numeric `(code & 0xfff)-1` ordinal. Fresh parser trace: `FUN_004115f0` stores code at record `+0` and id at `+4` through `FUN_0040ade0`; the loader has no error channel. Next step: locate the exe consumer name lookup (if any) and decide whether to keep the CLI loud error or return the zero rect (#916).
7. **Dispatch inventory doc lint (3 OPEN in `dispatch_inventory.rs`)**
   - Tests scrape our Rust/doc ids rather than exe `FUN_00558080` switch tables (fresh `ev_ed97717d…`); codec check is a string prefix test; evidence check only requires non-`-` text.
   - Next evidence steps: build required opcode set from `FUN_00558080` (+ C2S/relay switches) case tables and check inventory `o2jam-net::` symbols resolve and carry real `ev_`/`FUN_` citations matching case handler VAs (#916).
8. **Smoke compositor helpers (2 OPEN in `wl-smoke-compositor`)**
   - `smoke_game_args_never_opt_into_hardware_audio` checks `GAME_ARGS` contains `--no-sound` but `spawn_game` appends `extra_args` afterwards. `click_at` is only called by its own test (`input_smoke` uses `wire_events_for` + manual Enter/Leave).
   - Next evidence steps: inspect live child `/proc/<pid>/cmdline` and audio streams for both smoke examples, and wire `click_at` into `input_smoke` (or remove it) then run the example (#283, #916).
