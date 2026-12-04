# Second ten re-scoped rig stories: static reads

Backlog row 3, rows 11–20 of `docs/parity/rig-rescope.md`. Method:
`docs/parity-method.md`. Oracle: OTwo.exe 7.55, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
File offsets are VA − `0x400000`. A full static export lives at
`~/scratch/re/rig-ports2/functions` (Ghidra 12.2 / REA 6.10.1,
`ev_90ba5ea8848960964049ef80985de0dafa880698a2b117bbf14eefa4a5c56e1e`);
the seven cited functions were re-read in one batch
(`ev_c2ba44b56459b497b5e2a7880b7901186b3977de468b4f73e7244895f54196e3`).
No pixel or wire frame is an oracle here; rig frames remain a regression net.

## Read ledger

| row / story | exe read and behavior in our words | evidence | guard | landing |
|---|---|---|---|---|
| 11 / #605 | `FUN_005718b0` file `0x1718b0`: rejects a select shorter than `0x12c` bytes, copies the header into state `+0x6f8`, case-folds the tag at `+4` against `"ojn"`, compares the id dword at `+0` masked `0x0fffffff` with the requested id, bounds the last-measure dword at `+0x34 + level*4` by `0x12d`, and derives a value from the version float at `+8` (`round(v*10−0.9)`, floor `0x1b`). Below that floor it also walks a `0x6d`-stride song table; the table match and the refusal dialog remain unpinned. | `ev_66e60d16…`, batch `ev_c2ba44b5…` | `loading_refusal_comes_from_the_pinned_chart_gate` | `afdae23e`, fixed `f8f01cca` |
| 12 / #611 | Tick `FUN_004ea8b0` file `0xea8b0` posts command `0x67` when display `+0x14` is zero, display `+0x1c` has bit `2`, and mode byte `0x77cd33` is neither `0` nor `8`. `FUN_004de400` file `0xde400` clears note/audio slots, then sends wire `0xbbd` (3005) with a two-byte body taken from state `+0x6d2` and zeroes that word (`FUN_004dd460`, file `0xdd460`). No 2021/2022 is read on this arm. | `ev_93dcdf06…`, `ev_b5c931fc…`, batch `ev_c2ba44b5…` | `loading_back_uses_the_pinned_edge_not_an_invented_exit` | `37e49f40` |
| 13 / #623 | READ is the 4037/4039/`07E8` wire rule in `docs/music-availability.md`, not an exe function. The gate already stages every phase through the catalog caption from boot. | `docs/music-availability.md` | `loading_stage_drives_all_gate_phases_with_catalog_caption` | `f9227209` (guard already pinned) |
| 14 / #559 | READ is the 4026/4037/3009 wire cells and `07E8` badge slice in `docs/music-availability.md`, not an exe function. Ready clears the seats' progress and opens START. | `docs/music-availability.md` | `ready_state_clears_the_seats_download_progress_and_opens_start` | `e19c90cb` (guard already pinned) |
| 15 / #686 | READ is the eight-zero 4011 body plus the installed chart's cover JPEG and baked credits, not an exe function. The live 4011 chain stages the walked cover; the credits are in the JPEG, not runtime text. | `~/scratch/live-lane-1/t1b-loading`, `docs/captures/journey-audit/294-result-story-matrix.md` | `solo_host_start_paints_the_staged_song_cover_full_bleed` | `5a1f4d74` (guard already pinned) |
| 16 / #773 | READ is the 4037/4039 shapes and 5012/4026 wire cells, not an exe function. Confirm sends 4012 and enters Playing. | `docs/music-availability.md`, `docs/net-protocol.md` §4 | `loading_confirm_sends_4012_then_enters_playing` | `7e08396d` (guard already pinned) |
| 17 / #1156 | `FUN_00491af0` file `0x91af0` reads the 99-entry threshold table at file `0x24776c` for level < 99 and prints its own past-table literal; the experience field is a different well. | `ev_50cbe6c7…` | `room_next_up_prints_the_exe_level_threshold_not_the_experience` | `8005f4c0` (guard already pinned) |
| 18 / #962 | `FUN_0055a9a0` file `0x15a9a0` reads a u32 row count and seven-byte rows, then compares global `0x768b34` by **equality** (not bit test) against `0`, `1`, `2`, `4`, `8`, `0x10`, `0x20`, `0x40`, `0x80`, `0x100`, `0x200` and `0x800`; each case posts zero, one, two, three or five text lines at ink 2, then posts opcode `0x7d1` (2001). A `0x768b80` flag adds two ring lines. | `ev_ddf4.92e9…`, batch `ev_c2ba44b5…` | `premium_rows_format_the_pinned_2026_bits` | `51baf8c8` |
| 19 / #657 | `FUN_00493a50` file `0x93a50` is the row gate: refuses unregistered songs, 7Key level-4 gate, full room, loading game info, PT shortfall, level window, password; caller `FUN_0048fd20` posts `0xbba` only on a passing row. | `ev_92af29ed…`, `ev_fc7dd4fc…` | `click_selects_room_row_and_enters_waiting` | `380e57c7` (guard already pinned) |
| 20 / #927 | `FUN_004bcaa0` file `0xbcaa0` sets `CHCATEGORY 0x16500049` to frame `DAT_0076fc38 + 1`, the five-emblem family index; the song-table join is staged from `planet_selection()`. | `ev_6b57088a…`, `docs/parity/waiting-chrome-dossier.md` §2.3 | `the_picked_planet_family_inks_only_its_waiting_category_plate` | `c554fb9a` (guard already pinned) |

## Ports and guards in this lane

- #605 `afdae23e`, fixed `f8f01cca`:
  `o2jam_file::check_exe_select_header` replays the size, case-folded
  tag, masked id, last-measure bound and version floor on the
  **decrypted** header, as the exe does; `recomp2jam::loading::prepare_chart`
  is the non-test caller. The first pass read raw new-format bytes and
  failed eight installed-chart tests; the fix was caught by the local
  acceptance run before this lane reported. Guard
  `loading::tests::loading_refusal_comes_from_the_pinned_chart_gate`
  pins `0x12c`, `0x0fffffff`, `0x12d`, `0x1b` and `0x6d`. Mutation
  `0x12d -> 0x12c`:
  `GUARD FAILED AS INTENDED: loading::tests::loading_refusal_comes_from_the_pinned_chart_gate`,
  `MUTATION EXIT: 101 (intended guard failure, non-zero for accept-lane.sh)`,
  tree restored clean.
- #611 `37e49f40`: `OnlineSession::menu_key` sends the pinned
  `ExitWaiting` 3005 leave on a joined Loading BACK before the shell's
  local transition. Guard
  `session::session_tests::loading_back_uses_the_pinned_edge_not_an_invented_exit`
  walks `menu_key` -> `send_waiting_leave` -> gateway and asserts the
  two-byte zero body and no 2021/2022. Mutation `Request::ExitWaiting`
  -> `Request::ChannelLogout` in the production send:
  `GUARD FAILED AS INTENDED: session::session_tests::loading_back_uses_the_pinned_edge_not_an_invented_exit`,
  `MUTATION EXIT: 101`, tree restored clean.
- #962 `51baf8c8`: `premium_description_line_count` now matches the
  exe word by equality. The old port put `0x20` in the premium arm and
  claimed two/five lines; the exe falls through to zero lines there.
  Guard `relay::commands::seat_format_tests::premium_rows_format_the_pinned_2026_bits`
  pins all twelve mode cases. Mutation `0x20 => 2`:
  `assertion left == right failed: mode 0x020, premium false`,
  `GUARD FAILED AS INTENDED`,
  `MUTATION EXIT: 101`, tree restored clean.

Seven rows (13–17, 19, 20) had a pinned read and named guard at
`origin/main`; no new port was invented for them. Their guard names and
landing commits are in the ledger above.

## What stays OPEN

- #605: the `0x6d`-stride song-table match under the version floor and
  the two dead refusal captions are still unpinned; the validator is a
  rejection rule, not a dialog painter
  (`docs/parity/loading-statics-dossier.md`).
- #611: the shell still moves Loading BACK to Waiting locally; the exe's
  follow-on scene after 3005 has no pinned frame. The display `+0x14`
  and `+0x1c` gate is named by the guard but our shell has no analogue,
  so no 2021/2022 is sent from this arm.
- #962: the Korean description text and the `0x768b80` ring flag's
  source stay OPEN (the exe's format strings were read, not staged).
- Frames named in the rescope rows remain a regression net only; no
  scene parity number is claimed in this lane.
