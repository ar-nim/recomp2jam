# OJN (note chart) — loader located, format partially understood

## The two generations (verified)

- **Old format** (`Tutorial.ojn`, 118738 bytes): header starts
  `B8 22 00 00 6F 6A 6E 00` (`"ojn\0"` magic at offset 4). This is the
  community-documented layout (~300-byte header + note blocks).
  Verified by walking: the `0x571d60` event layout
  (`i32 measure` + `u16 kind` + `u16 count` + payload) parses 43 clean
  events from offset 300, landing exactly on an embedded JPEG
  (`FFD8FFE0…JFIF`) at offset 11784 — the album art. Header offsets
  288/292/296 all read `11784` (image offset per level); offset 284
  reads `300` (header size); offset 64 reads `43` = the walked event
  count. Other header fields: id@0 (`8888`), `"ojn"`@4, version
  (`2.7f`)@8 — the float the song-bank loader derives its OJM
  descriptor from (new-variant lane count; `2.9f` on decrypted
  o2ma charts, matching `OJNList.dat` +12 per record) — BPM
  (`100.0f`)@16. FULL 300-byte header map VERIFIED (every offset
  below read byte-exact off the real file; the layout is the
  `OJNList.dat` 300-byte record minus its leading `u32` — all record
  offsets shift by 4, and the list's third slice end has no slot
  while the header carries all three):

  | Off | Field | Tutorial value |
  |---|---|---|
  | 0 | song id (`u32`) | 8888 |
  | 4 | magic (`"ojn\0"`) | `ojn` |
  | 8 | container version (`f32`) | 2.7 (loader derives its OJM descriptor from this float: new-variant lane count; `2.9f` on decrypted o2ma charts) |
  | 12 | genre (`u32`) | 10 (new songs use single bits 1/2/4/8; Tutorial 10 = 8\|2). Chart path ignores it: validator `FUN_005718b0` (file `0x1718b0`) checks id/magic/version/last-measure/counts only, parser `FUN_00571d60` (file `0x171d60`) reads slices/counts/BPM only. Song-select tests a song bitmask at `song+0x15c` (`and $0x7` file `0xbe79f`, `and $0x8` file `0x36f4f`, `and [0x680724]` file `0x36fb2`), but the header+12 to song-slot transfer is unpinned — OPEN (bitmask-shaped, unproven) |
  | 16 | BPM (`f32`) | 100.0 |
  | 20 | level flags (`u32`) | 1 (new songs pack `(hi, lo)`: lo 1..5, hi 4..10). Difficulty mapping VERIFIED, not positional: the select-entry builder reads `u16[difficulty]` over the song-record words {+24 lo, +26 hi, +28} into `entry+0x212` — the STEP1 band input (file `0x44268`, ev `b5c3094a…` local-static) — so slot 0 = low half = Easy, slot 1 = high half = Normal (see the mapping section below). `OJNList.dat` `@24` matches disk 13/13; Tutorial edge (0,1,0 = Easy only) |
  | 24 | stable minor (`u32`) | 0 (5..19 on new songs). Hard level, VERIFIED as slot 2 of the same difficulty-indexed read (file `0x44268`, ev `b5c3094a…`; exe reads the low `u16`); 13/13 ascending, `OJNList.dat` `@28` matches disk 13/13 |
  | 28/32/36 | total notes per level (`u32`, kinds 2+ nonzero) | 51/0/0 |
  | 40/44/48 | playable notes per level (`u32`, kinds 2..=8 nonzero) | 38/0/0 |
  | 52/56/60 | last measure index per level (`u32`) | 102/0/0 |
  | 64/68/72 | event counts per level (`u32`) | 43/0/0 |
  | 76 | key field (`u32`: hi tracks song id, lo 27 old / 29 new) | `0x22B8001B` |
  | 80..92 | pad (`4x u32`) | 0 |
  | 96 | flag (`u32`; `0x01000000` on song 770) | 0 |
  | 100 | const (`u32`) | 0 (19256 on every new-format song). No `19256`/`0x4B38` immediate in `.text` (byte scan; lone hit at file `0xd2094` is a `call` rel32 coincidence); validator/parser never read +100 — OPEN |
  | 104 | tune (`f32`) | 0.0 (0.0..0.03 on new songs) |
  | 108 | title (64 B, CP949 Korean) | 튜토리얼 |
  | 172 | artist (32 B) | 뷰티풀데이 |
  | 204 | label (32 B) | `nao.paradigm` |
  | 236 | container filename (32 B) | `Tutorial.ojm` |
  | 268 | unknown (`u32`) | 106954 |
  | 272/276/280 | durations (`u32`, seconds-shaped) | 247/0/0 |
  | 284 | first slice start (`u32`) | 300 |
  | 288/292/296 | slice end offsets (`u32`) | 11784/11784/11784 |

  Walked cross-checks (real bytes through
  `o2jam-file::parse_ojn_levels` / `parse_ojn_level_events`): level
  slices 43/0/0 with ranges 300..11784 (empty trailing slices have
  `start == end`); 38 lane notes == +40, 51 kind-2+ notes == +28,
  last measure 102 == +52; kinds seen 2..=8 (3/5/3/5/3/7/4 notes) +
  13 kind-9 BGM events (192-slot opener through closing 1-slot
  `0x1F`). `parse_ojn` + `parse_ojn_levels` +
  `parse_ojn_level_events` open an old-format song exactly like a
  decrypted new-format one (`open_chart` parity; header counts agree
  with the slice walk), so old-format charts flow into timed hits
  through the same path. Implemented as `o2jam-file::OjnChartFile`
  (full map) with per-field and per-kind synthetic tests.
- **New format** (`o2ma*.ojn`, 13 files, 179–1037 KB): header starts
  `"new\x06…"`, high-entropy afterwards, NO `"ojn"` anywhere (except one
  incidental hit in `o2ma770.ojn` at 435160). Byte-period analysis shows a
  6-byte structural rhythm — consistent with either a repeating-key XOR or
  6-byte note records, TBD.

## Loader in `AngelO2Jam.exe` (file offsets, v7.55 sha256 `83a04541…`)

Evidence: `ev_66e97a17…` (loader dossier), `ev_68d920c2…` (dispatch).

- Old-format loader `FUN_004dc390` (file offset `0x9c390`): builds
  `MUSIC\<id>.ojn` + `MUSIC\TMP_<id>.ojn` (strings at file offsets
  `0x24abd0`/`0x24abc0`), stages a TMP copy, reads 300 bytes and
  `__stricmp`s header+4 against `"ojn"`. Equal → malloc, full read,
  `DeleteFileA(TMP)` (IAT `0x63f264` = `KERNEL32!DeleteFileA`),
  parse via `FUN_0041e830`. Not equal (the 13 `"new"` files) → close,
  return, **no parse**. So the new generation loads elsewhere.
- Dispatch `FUN_004e47a0` (file offset `0x8e47a0`) is the song-select
  flow (Trebuchet MS/Arial font setup, song vector stride `0x1b4`): it
  calls the old loader per song id and falls back to a
  `"MusicLoading.ojs"` overlay when the load returns 0. No new-format
  branch here either.
- Per-difficulty loader near file offset `0x170000`: builds
  `MUSIC\%s` (string at `0x24dc38`) + id, appends extension
  (`strcat`, `0x5f2800`), then calls the real chart parser
  `FUN_00571d60(chart+0x134, path, song_id, difficulty, pattern, mask)`
  (push order, files `0x170222`–`0x17024b`). The chart slice comes
  from the difficulty byte at global `0x7789e7` (stored to
  `chart+0x34` at file `0x1701e5`; parser arg 3, range-checked
  0..2 at file `0x171d91`), NOT from the queue element: the byte
  `+6` there (`2/3/4` mapped to `1/2/3` at files
  `0x17014d`–`0x17017c`, forced to 0 when word `+4` reads 0 at file
  `0x170183`) is the lane-PATTERN arg — 1 = mirror, 2/3 = random
  variants via `0x173a10`/`0x173940`, keyed on the key-mode byte
  `0x7789e4` (B23 dossiers; ev `ca263d2a…` local-static). Earlier
  notes calling those bytes difficulties are wrong. Ghidra dossier
  for `0x571d60` in progress — that function (plus the `0x1731b0`
  validator with its BPM float math) is where the `"new"` decode
  must live, if it exists.

## Difficulty ↔ slice mapping — VERIFIED (exe chain)

The Easy/Normal/Hard assignment of the header triplets (+20 lo/hi,
+24; totals +28/32/36; playable +40/44/48; last measures +52/56/60;
counts +64/68/72; slice ends +288/292/296) is exe-consumed, not a
positional guess. One difficulty byte drives the whole chain:

- Song records (`0x1b4` stride, vector at `0x779528`) are verbatim
  300-byte `OJNList.dat` rows copied after the leading count word
  (record fill at files `0x7a100`–`0x7a18b`, ev `b38af2da…`
  local-static), so record `+N` = row `+N+4`.
- The select-entry builder (VA `0x4441f0`) stores the chosen
  difficulty (arg word) to `entry+0x210` (file `0x4425d`) and reads
  the level as `u16[difficulty]` over record words {+24 lo, +26 hi,
  +28} (file `0x44268`, ev `b5c3094a…`) into `entry+0x212` — the
  STEP1 band input (file `0x46bb7`, thresholds 1/8/19/27). Slot 0 =
  +20 low half (Easy), slot 1 = +20 high half (Normal), slot 2 =
  +24 (Hard).
- At song start `entry+0x210` lands in the global byte `0x7789e7`
  (writers: files `0xbf4a1` with mode clamps `0xbf4bb`/`0xbf4d9`,
  `0x3f3f7`, `0x3f25c`, `0xbeb58`; init 0 at file `0x9515c`; ev
  `ddac906f…`). The same byte selects the per-difficulty
  life/judgement constants (`FUN_00570f90`, files
  `0x170fa2`–`0x171056`: arms {+3/+2/−10/−50}, {+2/+1/−7/−40},
  {+1/0/−5/−30} — the B32 sets in ascending order; ev
  `feebe490…`) and becomes the chart slice index: parser arg 3,
  range-checked 0..2 (file `0x171d91`), stored to `chart+0x830` by
  the validator (file `0x171c18`), then indexing the header tables —
  playable-count cross-check vs the record +44/+48/+52 words (file
  `0x171bfe`, dossier `ev_66e60d16…`), last-measure bound ≤ 300
  (file `0x17193b`), slice offsets `+0x814[idx]` and event counts
  `+0x738[idx]` (files `0x171e5f`/`0x171ee9`, dossier
  `ev_c0325c85…`).

Verdicts: C34/C35 EXE-proven (+20 lo = difficulty 0/Easy, +20 hi =
difficulty 1/Normal, +24 = difficulty 2/Hard); slice `i` =
difficulty `i`. The slot *names* stay label-level (icon-driven per
`docs/room-enums.md`); the exe pins the ascending order via the
life sets above. Implemented as
`o2jam-file::OjnChartFile::level_for_difficulty` with slot tests.

## OJNList.dat (song index + patch tables — VERIFIED layout)

`Image/OJNList.dat` (215848 bytes) holds four back-to-back sections
that add up exactly (`168600 + 27016 + 4488 + 28 + 561*28 + 8`).
The old "719 rows + 148 B tail" framing was wrong: row 0 is song 100's
own record, and the `;HD` entries start mid-file, not after row 719.

Song records `[0, 168600)`: 562 × 300-byte records (rows 0..561;
last row carrying `"ojn"` magic is 561). Record 0 is song 100
(`o2ma100.ojm`), *not* a header — its `@0 = 562` is the record count.
Per-song entries carry title, artist, level tag and `o2ma###.ojm`
filename (e.g. `<Bach Alive` / `s.Doma` / `o2ma100.ojm`). Cross-check:
`o2ma757` → record 437, `o2ma770` → 450, `o2ma860` → 537. First decode
of record 437 (offsets in-record): `@4 id=757`, `@8 "ojn"`,
`@20 f32 BPM=124.0`, `@24 `0x50003`` (level flags?), `@32…` note
counts per difficulty (`3594/3679/3700`, then `312/401/505`,
`69/69/…`), `@112` Korean title + `" (O2 Ver.)[3K]"`, `@176–193`
Korean artist + `"Penny)"`, `@208 "NoteFactory"`, `@240 "o2ma757.ojm"`,
tail has `129/129/129` (per-difficulty levels? TBD), `300` (= record
size) and two unknown u32s. Cross-song check: song 770 reads BPM
`168.0`, song 860 `103.0` — the BPM field hypothesis holds.

Middle region `[168600, 195616)` (27016 bytes) — DECODED (shape;
field semantics OPEN). Seven parts add up exactly:
`8 + 3264 + 11244 + 6516 + 1440 + 4504 + 40`. Implemented as
`o2jam-file::parse_ojn_mid_region` (exact-length, validated by the
real 7.55 file end to end).

| Part | Words | Shape |
|---|---|---|
| Header | 2 | magic `63540` (`0xF834`), count `204` |
| Table 1 | 204 × 4 | `(song_id, 0, group, 0)`, group 1 (ids 887..774) then 2 (506..100) |
| Table 2 | 1 + 562 × 5 | count `562`, then `(song_id, listing∈{1,2}, 0, param_b∈{0,1}, 0)` — `listing` is the selection class (consumer-proven, see below); `param_b` OPEN |
| Table 3 | 1 + 407 × 4 | count `407`, then `(song_id, param_a, param_b, 0x77D2E4B7)` — `param_a` is a nonzero-gated feature switch (consumer-proven, see below); `param_b` + anchor OPEN |
| Table 4 | 120 × 3 | raw triples; triple 0 = `(120, 246, 2)`, rest 39/40/40 runs over one 40-song set |
| Table 5 | 2 + 562 × 2 | head `(1, 562)`, then `(song_id, category∈1..=5)` — the song-wheel label bucket (consumer-proven, see below): 78x1 GOLD, 82x2 BLACK, 157x3 BLUE, 52x4 RED, 193x5 SILVER |
| Footer | 10 | 8 open words, then `(562, 887)` echo |

Cross-checks (real file): table-2 ids equal table-5 ids and the
song-record id set in reverse record order (562 ids, 887..100
sparse, strictly descending); table-1 (204) and table-3 (407,
ids 887..102) id sets are subsets; table 4 covers 40 songs
(174..501 plus 870..873). Table-3 params read like round money
(`param_a` 0..5000, `param_b` 0..30000) and every 4th word repeats
`0x77D2E4B7` (heap-address range — residue, not exe pointers).
No `"ojn"` magic anywhere inside.

Exe consumers (7.55, `sha256 83a04541…`; static disassembly survey,
REA dossiers TBD — file offsets = VA − `0x400000`). The loader
(files `0x7a390`–`0x7b25b`) files each table into song-record slots
(stride `0x1b4`): table 1 → `+0x144/+0x148/+0x14c`, table 2 →
`+0x16c/+0x170/+0x174/+0x178`, table 3 → `+0x150/+0x154/+0x158`,
table 4 → `+0x184/+0x188/+0x18c`, table 5 → `+0x190` (id echo) /
`+0x194`.

- Table 5 `category` = song-wheel label bucket. Four exe sites
  jump-table on `song+0x194 − 1` (range-check `> 4`) and append the
  song-record pointer into parallel wheel lists (vectors of song
  pointers over `0x1b4`-stride records — not the `0x238` select
  entries): file `0xbfa5c` (VA `0x4bfa5c`, 5-arm table at file
  `0xbff7c`) and VA `0x493409` (file `0x93409`, read at VA
  `0x4933ee`/file `0x933ee`, table at VA `0x493a3c`/file `0x93a3c`)
  append via `0x47dd60` (file `0x7dd60`) into the global heads at VAs
  `0x77953c`/`0x77954c`/`0x77955c`/`0x77956c`/`0x77957c` in category
  order (writable-data region, no file image); file `0x16121e` (VA
  `0x56121e`, table at file `0x162e2c`) id-matches then appends via
  `0x454b90`/`0x4552b0`; VA `0x4cc82f` (file `0x8c82f`, table at VA
  `0x4cc964`/file `0x8c964`) into dialog-relative pointer lists
  (`+0x1d0`/`+0x1e0`/`+0x1f0` family, same add-displacement idiom).
  Each wheel list is later walked/emptied (e.g. VA `0x492a3c`/file
  `0x92a3c` region clears all five via `0x47de70`). The per-filter
  result lists are a different world: inline `0x238`-byte entries
  (count = `(end − begin) / 0x238`, element access via `imul $0x238`,
  whole-entry copies via `0x452850`, clears via `0x452a00`) chained
  master `+0x640` → STEP1 level bands (`+0x212`, VA `0x446950`/file
  `0x46950`, 5-arm table VA `0x447038`/file `0x47038`, level ranges
  1/8/19/27) → `+0x650` → STEP2 labels (`+0x4`, VA `0x447050`/file
  `0x47050`, 6-arm table VA `0x447718`/file `0x47718`, ALL arm plus
  arms at VAs `0x4472c1`/`0x4472fa`/`0x447333`/`0x447369`/`0x44739f`
  (files `0x472c1`/`0x472fa`/`0x47333`/`0x47369`/`0x4739f`) testing
  `entry+0x4 == 1..=5`) → `+0x660` → STEP3 genre (`+0x214`, VA
  `0x447730`/file `0x47730`, table VA `0x447e50`/file `0x47e50`)
  → `+0x670`; `+0x680`/`+0x690` are auxiliary pre-filter outputs
  (producers below). Per-column rules (level bands, label buckets,
  genre id sets), the click cascade, and what the client implements:
  `docs/select-filters.md` (ticket #273).
  The STEP2 label buttons (`DAILOG_SELECTMUSIC` in
  `install-root/Image/Interface1.opi`: `STEP2_ALL`/`GOLD`/`BLACK`/
  `BLUE`/`RED`/`SILVER`, codes `0x2720B021..0x2720B026`, art
  `SelectMusic_Btn_Step2_{all,Gold,Black,Blue,Red,Silver}.ojs`;
  ControlList file offsets `0x470be28`, `0x470be76`, `0x470bec6`,
  `0x470bf18`, `0x470bf68`, `0x470bfb6`) feed the STEP2 handler (VA
  `0x43f7e3`/file `0x3f7e3`: `sub code, 0x2720B021`, index → dialog
  `+0x6c0`). So category 1..5 = GOLD/BLACK/BLUE/RED/SILVER in index
  order. Band strings at file offsets `0x245781…0x2457d9`, range rows
  at `0x24582c…0x245850`. The select-entry `+0x4` writer is pinned:
  the `0x4441f0` entry builder (file `0x441f0`) stores
  `entry+0x4 = song+0x194` (Table 5 category 1..=5) at VA `0x44422e`
  (file `0x4422e`: `mov [ebp-0x23c], edx`, `edx = [ebp+0x19c]`).
  The value arrives by value, not by register copy: each `0x441ac0`
  caller copies the full `0x1b4`-byte song record onto the stack
  (`rep movs`, `0x6d` dwords, e.g. file `0x41b08`), so callee struct
  base `[ebp+8]` plus `0x194` lands exactly at `[ebp+0x19c]`; no
  binary-wide direct `0x194`-to-`0x4` register copy exists because
  none is needed. Companion store `entry+0 = song id` at VA
  `0x444222` (file `0x44222`). The builder appends the stack-built
  `0x238` entry via `0x452850` into dialog `+0x640` at VA `0x4445cd`
  (file `0x445cd`) when flag `[ebp+0x1c0] == 0`, else into dialog
  `+0x680` at VA `0x4445e7` (file `0x445e7`) — the `+0x680`
  seed producer. The `+0x680` filter chain rebuilds that list from
  `+0x640` in two keyed functions: VA `0x444630` (file `0x44630`;
  clear via `0x452a00` at file `0x446c0`) fans out through `0x452850`
  at files `0x44957` (name-keyed first pass), `0x44a08` (index 0),
  `0x44abe` (index 2), `0x44b74` (index 5), `0x44c2a` (index 6),
  `0x44ce6` (index 8), and `0x44f61` (second loop), each guarded by
  a byte-range check plus a 2-byte `strncmp` against the key-name
  table (indexed `0x6454d8`, fixed `0x645510`/`0x645514`/`0x645518`/
  `0x64551c`/`0x645520`) under the dialog-mode dispatch on `+0x188`
  (0/1/else). The arm is `code - 0x27200058` (`sub` at file `0x4464c`;
  codes `0x27200058..0x27200065` reach this rebuild through jump-table
  entry 8 at VA `0x43fa45`/file `0x3fa45`, `call` at file `0x3fa99`).
  The five fixed arms are the doublable Korean initials: arm 0 selects
  `ㄲ` (U+3132, EUC-KR `A4 A2` at file `0x245498` via slot file `0x245510`;
  `cmp` at file `0x44962`, load at file `0x44971`, append at file `0x44a08`),
  arm 2 selects `ㄸ` (U+3138, `A4 A8` at file `0x245494` via slot file `0x245514`;
  `cmp` at file `0x44a18`, load at file `0x44a27`, append at file `0x44abe`),
  arm 5 selects `ㅃ` (U+3143, `A4 B3` at file `0x245490` via slot file `0x245518`;
  `cmp` at file `0x44ace`, load at file `0x44add`, append at file `0x44b74`),
  arm 6 selects `ㅆ` (U+3146, `A4 B6` at file `0x24548c` via slot file `0x24551c`;
  `cmp` at file `0x44b84`, load at file `0x44b93`, append at file `0x44c2a`),
  arm 8 selects `ㅉ` (U+3149, `A4 B9` at file `0x245488` via slot file `0x245520`;
  `cmp` at file `0x44c3a`, load at file `0x44c49`, append at file `0x44ce6`).
  Each pairs with its base initial from the indexed row (arm 0 `ㄱ` at file
  `0x2454d0`, arm 2 `ㄷ` at file `0x2454c8`, arm 5 `ㅂ` at file `0x2454bc`,
  arm 6 `ㅅ` at file `0x2454b8`, arm 8 `ㅈ` at file `0x2454b0`); the other
  arms (1/3/4/7/9..13) have no doubled form and fall through with only the
  indexed appends (files `0x44957`/`0x44f61`). Implemented as
  `o2jam-file::ojn_search_doubled_initial` with per-arm synthetic tests; VA
  `0x444fe0` (file `0x44fe0`; clear at file `0x45070`)
  appends at files `0x4528b` and `0x454fa` with the same keyed shape.
  Dialog `+0x690` holds inline `0x238` entries, not retained
  pointers: five `0x452850` appends copy one entry each from a
  source address returned by `0x453780` in the song-entry builder
  (`0x441d10` region): file `0x4298d` (`song+0x16c == 1` arm,
  `entry+0x210 == 0`), file `0x429e3` (`song+0x178 == 0` and
  `song+0x16c == 2`), file `0x42c05` (mode `0x76fc38 == 1`, level
  `+0x210 == 1`, `song+0x178 == 0`, `song+0x16c == 1`),
  file `0x42de8` (mode 0/4 path, same song guards), file `0x42e13`
  (mode 3, unconditional). The `+0x690` copy is synchronous, so
  each source pointer lifetime ends at return; `+0x690` is
  `0x238`-stride inline storage (count at file `0x42f8f`), while the
  global `0x7797e0` list appended at file `0x42f4f` (cleared at file
  `0x42e63`) is a different list. Two dialog `+0x690` clears use the same
  empty-guarded count idiom (`(end − begin) / 0x238`, skip `0x452a00` when
  zero): file `0x468b8` (VA `0x4468b8`, dialog function `0x446630`) and
  file `0x4de57` (VA `0x44de57`, dialog function `0x44d500`); modeled as
  `o2jam-file::ojn_inline_list_count`.
  Relation: the five wheel lists and the `+0x650` / `+0x670` / `+0x690`
  result lists share no storage. Wheel lists hold song-record pointers
  (dispatches at files `0xbfa5c` and `0x16121e`); result lists hold
  inline `0x238` copies built by the entry builder (file `0x441f0`).
  Only the bucket value crosses over: `song+0x194` is copied to
  `entry+0x4` (VA `0x44422e` / file `0x4422e`), and the STEP2 filter
  (VA `0x447050` / file `0x47050`) tests `entry+0x4 == 1..=5`.
  `+0x650` is the STEP1 output (producer VA `0x446950` / file `0x46950`),
  `+0x660` the STEP2 output feeding STEP3, `+0x670` the STEP3 output
  (producer VA `0x447730` / file `0x47730`); `+0x690` is a pre-filter
  auxiliary built synchronously in the entry builder (the five appends
  above), not downstream of the STEP chain. (Static disassembly
  survey; REA dossier TBD.)
- Table 2 `listing` = selection class. A song filter branches on
  `song+0x16c == 1` versus the rest (file offset `0x3706f`), and
  several passes skip songs whose word reads zero (e.g. file offset
  `0xadc68`). Class 2 covers 17 songs (ids 385..395, 426, 427,
  693..700 — all tag-5, none in table 3); the non-1 arm additionally
  requires `+0x178 != 0` (file offset `0x37261`), which never holds
  on real data (both reserved words validate zero), so class 2 never
  passes that selector.
- Table 3 `param_a` = nonzero-gated per-song switch. Sites test
  `song+0x150 != 0` (e.g. file offsets `0xdd6b6`, `0xe54f0`,
  `0xeca0c`, `0xecb38`): nonzero enables a per-song feature call,
  zero — all 155 row-less songs and rows with `param_a == 0` such as
  song 887 (`(0, 3000)`) — skips it. The gated feature's meaning
  stays OPEN.
- Table 1 groups (1 = newer era 887..774 over 108 rows, 2 = older era
  506..100 over 96 rows) are NOT write-only. The loader stores the
  group at catalog `+0x148` (file `0x7a3ed`), and the `NEW` select
  button's row-copy arm reads that word at file `0x4518d3`, comparing
  it with `1` before copying the matching row into the playlist
  (`FUN_004515a0`; `ev_7080f79e6a9358be33188dc69138faccce3c501fb0ede413d7f7df02a19bf833`).
  The earlier objdump survey missed the read because it looked for a
  scaled `imul 0x1b4` address; the arm walks the catalog vector by an
  `int*` step of `0x6d` words (0x1b4 bytes). The contradiction is
  recorded, not silently replaced: `docs/select-chrome.md` §Row data
  writers is the current oracle read.
- Still write-only in this survey: table 4 (triple words →
  `+0x184/+0x188/+0x18c`; stores at file offsets `0x7aa6d`/`0x7aacd`/
  `0x7ab2d`). Same-displacement hits elsewhere are byte/word accesses
  on smaller structs (e.g. `movb` at file `0x38e51`) — bases
  unattributed, so no value is pinned. Re-surveyed this pass:
  song-stride accesses outside the loader touch only
  `+0x134`/`+0x150` (table-3 `param_a` gate)/`+0x15c`/`+0x17c..0x180`/
  `+0x194` (table-5 bucket). (Static disassembly survey; REA dossier
  TBD.)
- OPEN (stored, never read back through the song base): table 2
  `param_b`, table 3 `param_b` + anchor.

Patch index `[195616, 200104)`: 561 × 8-byte pairs (`u32` marker +
`u32` song id). Markers are `0x43f403` (74×) / `0x43f407` (487× +
header); ids run 886..100 sparse (same gaps and order as the patch
records below). DEAD DATA (C40, `docs/ojnlist-trailer.md`): the only
reader is the reader-district pair loop, whose count is the mid-region
footer's 8th word — `0` on the shipped file — so the body never
executes; marker semantics are retired with it. Implemented as
`o2jam-file::parse_ojn_patch_index` (format documentation).

Patch section `[200104, 215848)`: 28-byte header `{marker 0x43f407,
count 562, top id 887, date "2009-10-29", tag}` then 561 × 28-byte
records `{magic `;HD\0`, const `0xbd11` (48401), patch id,
`YYYY-MM-DD\0`, 5-byte tag `77 30 f7 12 00`}` (ids 886..100, dates
2003-10-31..2009-10-21, 222 distinct), then an 8-byte truncated tail
(the 562nd slot: magic + const only, file ends mid-record).
`count = full records + 1` for the partial slot. DEAD DATA (C40,
`docs/ojnlist-trailer.md`): the reader-district record loop reads its
count from the footer echo word (`562`), starts at file offset 195612
(12 bytes before the pairs), expects an older `{u32 id; char date[]}`
record layout (per-record callee `FUN_0047b370` id-matches `record+0`
then `strtol`-parses `record+4` into `song+0x164..+0x168`), passes its
own gates zero times against the shipped bytes, and stops 500 bytes
short of EOF — vestigial patch-apply code, the `;HD` manifest is
updater-authored and never consumed by the 7.55 client. Implemented as
`o2jam-file::parse_ojn_patch_section` (validates magic, const, date
shape, tag, and the count; format documentation).

Key-name table (exe `.rdata`, file `0x2454d8..0x2455dc`, 260 bytes) —
DECODED (correction: not codes). It is 65 × `u32` VA pointers to
NUL-terminated CP949 names, *not* `?Td/?Sd/?Bd` codes: those readings
are a VA-range coincidence (every pointer shares bytes `0x54`/`0x64`
from the `0x645xxx` range). 63 unique targets; entries 19/50/57 alias
one string. Decoded names: A–Z letters, KS X 1001 jamo
(`0xA4A1…` = ㄱㄴ…), and words (`전체`, `초급`, `신곡`, `골드`,
`블랙`, `레드`, `실버`, `발라드`, `락`, `댄스`, `힙합/R&B`,
`재즈/펑크`, `클래식`, `기타`) — a genre/difficulty name table.
Evidence (15 code refs): indexed loads `[edx*4+0x6454d8]` (file
`0x448c2`, `0x44ecc`) and `[edx*4+0x645538]` (`0x451f0`, `0x4545f`),
fixed loads of entries 14–18 (`0x44973…0x44c4b`) and entry 24
(`0x451f0`, `0x4545f`), sub-range bases `0x645524`/`0x6455a0` with
struct index `+0x6bc` (`0x46fef`, `0x476b9`, `0x476cd`, `0x47dea`,
`0x47dfe`, `0x47e12`); byte-wise `strncmp` (`FUN_005f3f0c`) with `n`
2 (jamo entries) / 1 (letter entries); first-byte `A`–`Z` range check
(`0x4451af`); CP949→WCHAR converter `FUN_00406100` (`strlen`, `×3`
buffer, DBCS lead-byte combine). Implemented as
`o2jam-file::parse_key_name_table` plus `key_name_filter_entry` /
`key_name_letter_entry` with per-arm synthetic tests.

Role: song filter (search input), PINNED. The table-base consumer is the
`+0x680` keyed rebuild: `mov 0x6454d8(,%edx,4),%eax` at file `0x448c2`
(VA `0x4448c2`; second loop at file `0x44ecc`) loads entry `[arm]` for
arms 0..=13 (the fourteen chosung initials), `strncmp`s it
(`n = 2`) against the CP949-converted (`FUN_00406100`) song title, and
appends matches via `0x452850` into dialog `+0x680`; arms 0/2/5/6/8 then
test their fixed `ssang` partner slot (`0x645510`/`0x645514`/`0x645518`/
`0x64551c`/`0x645520`). The A–Z row is the letter-search counterpart
(first-byte `A`–`Z` range check at file `0x4451af`, indexed load
`mov 0x645538(,%ecx,4),%edx` at file `0x451ed`, `strncmp` `n = 1`; second
site at file `0x4545f` in VA `0x444fe0`). The same names render the result
banner downstream — note these are `DAILOG_SELECTMUSIC` dialog fields,
not inline `0x238` select-entry fields (each offset exceeds the `0x238`
entry stride, and every writer uses the dialog base next to the
`+0x640`-family lists). Value domains (one writer each; sentinels skip
their filters, so no banner formats with a sentinel):

- `+0x6bc` in 0..=4, sentinel 5: writer `code - 0x2720101C` at file
  `0x3f6c2` (VA `0x43f6c2`; five `STEP1_ALL/EASY/INTERMEDIATE/HIGH/`
  `HIGHEST` buttons `0x2720101C..0x27201020`); inits to 5 at files
  `0x3d324`/`0x5156b`; filter gate `> 4` at file `0x46b67` (5-arm table
  file `0x47038`); highlight check at file `0x4fad2`.
  Implemented as `o2jam-file::ojn_step1_banner_entry`.
- `+0x6c0` in 0..=5, sentinel 6: writer `code - 0x2720B021` at file
  `0x3f7ee` (VA `0x43f7ee`; six `STEP2_ALL/GOLD/BLACK/BLUE/RED/SILVER`
  buttons `0x2720B021..0x2720B026`); inits to 6 at files `0x3d331`/
  `0x51578`; filter gate `> 5` at file `0x47274` (6-arm table file
  `0x47718`: arm 0 copies all, arms 1..=5 test `entry+0x4 == 1..=5`);
  caller skips the filter on 6 (file `0x46d06`). MISMATCH (OPEN): the
  entry-50 row holds seven names, so buttons 1..5 banner one row early
  and row 56 (`실버`) is unreachable (details below).
  Implemented as `o2jam-file::ojn_step2_banner_entry`.
- `+0x6c4` in 0..=7, sentinel 8: writer `code - 0x2720B027` at file
  `0x3f91b` (VA `0x43f91b`; eight `STEP3_ALL/BALLAD/ROCK/DANCE/`
  `HIPHOP_SOUL/JAZZ_FUNK/CLASSIC/ETC` buttons `0x2720B027..0x2720B02E`);
  inits to 8 at files `0x3d33e`/`0x51585`; filter gate `> 7` at file
  `0x47958` (8-arm table file `0x47e50`); caller skips the filter on 8
  (file `0x473ca`). Implemented as
  `o2jam-file::ojn_step3_banner_entry`.

Button-highlight sync loops the same three code ranges and compares
`code - base` against the stored value (STEP1 files `0x4fa95`/`0x4fae4`,
STEP2 files `0x4fb07`/`0x4fb90`, STEP3 files `0x4fbc8`/`0x4fc51`), with
sentinel checks at files `0x4fad2`/`0x4fb42` (`cmpl $5`), `0x4fb84`/
`0x4fc03` (`cmpl $6`), `0x4fc45` (`cmpl $8`). The three levels format
through
`"%s 검색 결과입니다."` / `"%s -> %s ..."` / `"%s -> %s -> %s ..."`
(VAs `0x645a50`/`0x645a64`/`0x645a80`): one key at file `0x46fec` (VA
`0x446fec`: `mov 0x645524(,%edx,4)` on `+0x6bc`), two keys at files
`0x476b6`/`0x476ca` (`+0x6c0` via `0x6455a0`, `+0x6bc` via `0x645524`),
three keys at files `0x47de7`/`0x47dfb`/`0x47e0f` (`+0x6c4` via `0x6455bc`
first). Sub-range bases are key-name entries 19/50/57: entry 19 row
(`전체/초급/중급/고급/최고급`, 5 rows) matches STEP1 0..4 identity;
entry 57 row (`전체/발라드/락/댄스/힙합/R&B/재즈/펑크/클래식/기타`,
8 rows) matches STEP3 0..7 identity; entry 50 row holds seven names
(`전체/신곡/골드/블랙/블루/레드/실버`) against six STEP2 buttons, so
GOLD banners `신곡`, BLACK banners `골드`, BLUE banners `블랙`, RED
banners `블루`, SILVER banners `레드`, and `실버` (row 6) is
unreachable — OPEN whether the `신곡` row is a stale insert or an
unmapped seventh state. The sentinel would index past its row
(`+0x6bc = 5` reads entry 24 `A`; `+0x6c4 = 8` reads past entry 64
into non-name VAs such as `0x6667e0`), but sentinels skip their
filters, so no banner formats with them. So the table keys the song
filter; the banner display reuses the selected keys.

## Chart parser `FUN_00571d60` (file offset `0x171d60`) — REA dossier `ev_c0325c85…`

Signature `(song_id, ?, level 0..2)`. Flow, in own words:

- Reads the whole file (`FUN_00412890`), gates on the validator
  (`FUN_005718b0` — the `"ojn"` memcmp + BPM float check). Invalid →
  free, no parse.
- Per-difficulty slice: data offset from table `+0x814[level]`, event
  count from `+0x738[level]`, song BPM from `+0x708`. `level` is the
  difficulty byte (`chart+0x830`, set by the validator from arg 3 —
  see the mapping section above), so slice 0/1/2 = Easy/Normal/Hard.
- Event stream is measure-anchored: each event = `i32 measure_tick` +
  `u16 kind` + `u16 count` + `count` payload `u32`s; pointer advances
  in 4-byte units. (The head word is an integer measure index, not a
  float beat: Tutorial.ojn ticks read 0/12/17/… as ints, new-format
  ticks run 1..~100 per slice. Kinds up to 30 observed.)
  - `kind == 0`: meter event (single `f32`, e.g. `0.75` = 3/4 time on
    o2ma769 at measure 21 — TENTATIVE, one float per song observed).
  - `kind == 1`: BPM list for tempo changes inside the slice — single
    `f32` = new BPM from that measure (o2ma765: `290.0` at 62 then
    `145.0` at 64; o2ma770: `100.0`/`75.0` at 70), or one `f32` per
    subdivision with `0.0` = keep (o2ma769 at 21: `67.0` then `134.0`
    at 16th 4). `999.0` terminators on o2ma770 (measures 71-72) TBD.
  - `kinds 2-8`: playable lane notes; lane index is `kind - 2`
    (7 lanes). Songs use either lanes {0, 2, 3} (10 songs) or all
    seven (o2ma860/864 and, per-level, neither 861/865 — same `.ojm`,
    3-lane charts). Max lane tracked at `+0x838`.
  - `kinds 9+`: autoplay/BGM channels, same value encoding (e.g.
    o2ma757 kind 19: BGM samples `981-992`, one per 4 measures;
    o2ma860 kind 23: `988-993`; dense 16th backing on kind 11).
  - Values: `0` = empty slot; else `(flags << 16) | (sample_id + 1)`.
    `value - 1` lands in the song `.ojm` sample-id set for every lane
    note on 12/13 new-format charts (one dangling ref on o2ma765:
    value 35, id 34 absent from the `.ojm`) and for autoplay notes
    modulo a few dangling high refs (`999`/`1000`-class on
    768/769/770/860/861/864/865, `0`/`1` on 770 whose `.ojm` starts
    at id 3). Counts: kinds 2-8 nonzero values per level equal the
    header counts at +40/+44/+48 on 13/13 charts × 3 levels (39/39),
    and all-nonzero (excl. kinds 0/1) equal +28/+32/+36 (39/39) — so
    +40-group = playable notes, +28-group = playable + autoplay.
    Observed subdivision counts are 1/16/32/192 (192 = full
    resolution, e.g. Tutorial BGM channel).
  - Flags (high word) semantics UNVERIFIED: observed `0x00`,
    `0xC0-0xF0`, `0x70/0xB0`, `0x200/0x300`, `0x400` (Tutorial BGM
    only). Bit 25 (`0x2000000`) is the leading hold-pattern
    candidate (paired `0x200`→`0x300` same-sample notes), but flagged
    spans routinely overlap the next same-lane note, so duration
    encoding is ruled out and pairing is unproven.
- Timing: 192 ticks per beat (`0xC0`); milliseconds via `240000 / BPM`
  accumulators, float-rounded per event. Parsed notes land in the
  `+0x42c` / `+0x504` object arrays (stride `0xC`); scalar payloads
  are staged in a stack array at the `8 + count * 4` walk.
- Hold marking in-exe (objdump survey, dossier TBD): the parser tests
  each staged payload word with `and eax, 0x4000000` (file offsets
  `0x172a4f` and, in the post-parse fix-up `FUN_00572f50` at file
  offset `0x172f50`, `0x173061`), masks `and edx, 0xFFF` (file offset
  `0x172a64`), and sets byte `id` in a 1000-byte stack flag table
  (store at file offset `0x172a6a`). Shipped note payloads never set
  bit 26 (only Tutorial-BGM `0x0400000N` words and kind-0/1 `f32`
  bit patterns do), so this path is live code whose on-disk trigger
  is essentially absent — hold decoding stays UNVERIFIED.
- Effect-flag extraction, RE-READ 2026-12-09 (`FUN_00571d60`
  ev_43266f41…, `FUN_005734e0` ev_fb7bb172…, issue #1311): the
  bit-26 test sits ONLY in the backing arm (kinds >= 9, `+0x504`
  array, 25 entries, index `kind - 9`), and the table index
  `(value & 0xfff) - 1` is a SAMPLE SLOT, not a lane. The loader
  stages a second copy of each flagged entry at id +1000 (entries
  with `+0x28` bit31 set and the flag byte set). Port:
  `o2jam_file::extract_value_class_notes` /
  `effect_flag_table` / `OJN_EFFECT_FLAG_*`; real-chart pins:
  o2ma757 value-class 307/247/234 with an all-zero table,
  Tutorial level 0 marks slots 0..=11 (`ojn_effect_flags.rs`).
  The mode scans (`FUN_0056f900`/`FUN_0056ffa0`, ev_d9197fff…)
  and the avatar pose-row paint (`FUN_0052b9b0`) read the
  equipped-items vector and the item catalog — no statics read
  derives a per-lane state from chart notes (contradiction with
  #1311's derived rule kept in `effect_state.rs`).

Validator `FUN_005718b0` (file offset `0x1718b0`) — dossier `ev_66e60d16…`:
returns 0 = valid, 1 = invalid. Requires size ≥ 300, `__stricmp(buf+4,
"ojn") == 0`, `u32(buf+0) == (song_id & 0xfffffff)`, per-level bound
`< 301`, a float check (`ROUND(x*10 - 0.9) < 27`), then a song-vector
scan (stride `0x1b4`) matching id + name + level field. (Fast path when
global id == `0x22b8` = 8888 = Tutorial's song id.) Filled in this pass:
it first `memcpy`s the 300-byte header to `chart+0x6f8` (file
`0x1718de`, so header `+N` = chart `+0x6f8+N`); the per-level bound is
`last_measures[difficulty] ≤ 300` (file `0x17193b`) and the scan
cross-checks `playable_counts[difficulty]` against the matched record's
+44/+48/+52 words (file `0x171bfe`), both indexed by arg 3 — the
difficulty byte, which it stores to `chart+0x830`, the parser's slice
index (file `0x171c18`). Pure validation + table lookup — **no
transform**. So the `"new"` decrypt, if any, is between file read and
parse: the other pre-parse call, `FUN_00570f90`, is now identified as
the per-difficulty life/judgement arm selector (files
`0x170fa2`–`0x171056`, ev `feebe490…` local-static), not a decrypt.

## New-format decrypt — CRACKED (`FUN_00412180`, dossier `ev_011eab73…`)

The parser's read helper decrypts in place before returning the
buffer (old-format files pass through when byte 0 is not `n`):

1. Whole file is stored byte-reversed (`out[len-1-i] = in[i]`).
2. From the reversed tail: `period = rev[len-4]` (byte), keys
   `k1 = rev[len-7]`, `k2 = rev[len-6]`, `k3 = rev[len-5]`.
3. For each byte `i`: `i % period == 0` → XOR `k1`;
   `i % period == period/2` → XOR `k2`; else XOR `k3`.

Verified: `o2ma757.ojn` decrypts to `"ojn\0"` magic at offset 4,
song id `757`, BPM `124.0f`, and a 580-event walk from offset 300
lands exactly on an embedded JPEG at 40020 (Photoshop blob to
46530). o2jam-file implements this as `decrypt_ojn_new_format`
with an encoder-accurate round-trip test; `parse_ojn` decrypts and
validates the magic (note-table parsing next). The independent
CXO2 spec phrases the same transform as a 7-byte header
(`new` + block-size byte + primary/middle/initial keys) plus
reversed-payload block XOR — byte-identical output on 7.55
files, so the formulations are equivalent; ours matches the exe
and stays.

## Per-level segmentation — VERIFIED (all 14 `.ojn` files)

The decrypted header (300 bytes) locates three concatenated level
slices (offsets are file bytes):

- Event counts: `u32` at +64/+68/+72.
- Slice end offsets: `u32` at +288/+292/+296 (first slice starts at
  the `u32` at +284, which reads 300 on every file).
- Each slice head is `u32` tick + `u16` kind + `u16` count, then
  `count` payload `u32`s (`8 + count * 4` framing); walking
  `event_count` events lands exactly on the slice end.
- The last slice ends exactly on the first embedded JPEG (`end2 ==
  jpeg0`) on every file; empty trailing slices (`start == end`,
  count 0) cover Tutorial.ojn levels 1–2.

Verified end-to-end (walk lands exactly, counts match) on all 13
new-format files plus Tutorial.ojn:

| Song | Counts +64/+68/+72 | Ends +288/+292/+296 |
|---|---|---|
| 757 | 208/180/192 | 15036/27036/40020 |
| 758 | 168/171/176 | 21008/41932/63216 |
| 763 | 739/724/717 | 84356/152112/218984 |
| 765 | 579/582/552 | 41868/83652/123276 |
| 766 | 195/205/196 | 22732/45180/66732 |
| 767 | 197/175/161 | 13824/25764/36696 |
| 768 | 284/264/217 | 54092/119948/178324 |
| 769 | 310/295/289 | 36196/71012/105456 |
| 770 | 350/358/363 | 197256/392928/589244 |
| 860 | 321/375/426 | 22752/48792/78924 |
| 861 | 315/326/373 | 22320/45792/72168 |
| 864 | 396/459/462 | 28392/61020/93924 |
| 865 | 393/378/394 | 28176/54912/82800 |
| Tutorial | 43/0/0 | 11784/11784/11784 |

OJNList cross-check (13/13): decrypted file bytes +40/+44/+48 equal
the song's `OJNList.dat` record bytes +44/+48/+52 (list records carry
a leading field, shifting them 4 bytes; e.g. 757 reads 312/401/505
on both sides). The +28/+32/+36 group differs from the list +32/+36/+40
group (semantics TBD — not event counts). o2jam-file implements this
as `parse_ojn_levels` with walk-exact validation and synthetic-
fixture tests.

## Open questions (in priority order)

1. Per-note flag (high word) semantics: hold vs expression/volume.
   Bit 25 is the hold-pattern candidate; the in-exe bit-26 path
   (`0x172a4f`/`0x173061`) never fires on shipped payloads.
   Needs the `+0x42c`/`+0x504` object consumer + gameplay hold logic.
2. Judgement, combo, pills, jam gauge, scoring — moved to
   `docs/gameplay.md` (behavior verified in-exe lives with behavior,
   not with the file layout). This doc keeps the event encoding
   (kinds, flags, counts) and the decode path only.

3. Kind-0 meter semantics (single `0.75` float) and kind-1 `999.0`
   terminators — one song each so far.
