# Room / Create-room shell test audit

Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). Method: `docs/parity-method.md`
(static-first) and `docs/live-path-reachability.md`. Every assigned test was
checked against fresh REA reads; existing docs and comments were not the
oracle. Verdicts:

- `CONFIRMED` — assertions match the exe static rule, constants, order,
  conditions, or edge behavior.
- `FIXED TEST` — the test contradicted the exe; the test/comment is corrected.
- `FIXED CODE` — production diverged from the exe; fixed at root cause and
  pinned by the test.
- `OPEN DEVIATION` — asserted behavior is not statically traceable (capture
  pinned, ADR/staging stand-in, shell key mapping, or unimplemented) and the
  next evidence step is named. No OPEN row claims exe parity.

## Scope and exclusions

Assigned: every Room/Create-room test in `crates/o2jam-shell`:

- `src/screens/game/mod.rs` — 111 tests (Room lobby, channel→room entry,
  create/change-title dialogs, room kill/title/password/start/ready related
  Room halves, fuse/refusal sheets, key-mode toggles and gates).
- `src/screens/game/create_room_gate.rs` — 4; `change_title_gate.rs` — 5;
  `room_fuse.rs` — 6; `channel.rs` — 2 (entry-adjacent Room behavior);
  `dialog_frame.rs` — 5 (shared dialog frame model, includes `RoomCreate`).
- `tests/real_art.rs` — 4 Room tests; `tests/scenes.rs` — 6 Room flow/art
  tests.

Cross-slice, kept in the Waiting audit: `password_dialog_commits_join_and_
enters_waiting` and `password_dialog_holds_ok_until_release_inside_and_cancel_
releases_off` (Room password sheet half: exe `CDInputPassword` release-inside
`FUN_00456ee0` opens `Dialog_Password` over Room and queues 3002), `click_
staged_back_returns_to_rooms` (Waiting back → Room), `waiting_dialog_up_
routes_rows_and_holds_chrome` (Waiting chrome), `change_title_and_emotion_
presses_record_pinned_dialog_messages` (Waiting press `(4<<16)|8`; Room half
is the type-4 create-sheet mount covered below), and all `waiting_*`,
`team_select`, `ready`, `start_gate`, `kick_caption` tests.

## Fresh evidence index

- `E1` `ev_e67a3939bb66db220975bcbea81c0d1422f2cae7d2c3cdb4ed1b44e42eefe3fa`
  — batch decompile: `FUN_00435aa0`, `FUN_00433af0`, `FUN_004337c0`,
  `FUN_004f72b0`, `FUN_004f6a30`, `FUN_00409bd0`, `FUN_00409bf0`,
  `FUN_004351e0`, `FUN_00436360`, `FUN_00436ac0`, `FUN_00493a50`.
- `E2` `ev_b3738178aff536f3ee068807256800dd97d25b9d6eb27fb32d49a39918cc7ea9`
  — `FUN_00435aa0` assembly (all toggle arms, file offsets `0x35b40`-
  `0x36317`).
- `E3` `ev_3f99aeb28630f3244f8a4c34a11e845e19c4137406222272f3f37e08c2671ade`
  — batch: `FUN_00474630`, `FUN_0048e280`, `FUN_0055a350`, `FUN_00559020`,
  `FUN_00540c50`, `FUN_0058c3d0`, `FUN_0058c640`, `FUN_0058ccf0`,
  `FUN_00437460`, `FUN_0048fd20`, `FUN_0048e990`.
- `E4` `ev_0c85915490f9c4467b22b1495aac5afe5b9afcc4fd690e303d364e619c05ced9`
  — `FUN_00437460` assembly (8-seat scan, stride `0x2190`, floor `4`).
- `E5` `ev_d5398e3fbed1e70c3544ce05f354f190f4da4e1abda4fde035ac71c41d51b6ee`
  — `FUN_00436360` assembly (sheet 7/8 CREATE and CANCEL arms).
- `E6` `ev_589c17fca9b13da8d0fc854fbb9fc489167544c82fb944d033dc9e26cbb15fb6`
  — batch: `FUN_00492300`, `FUN_004925a0`, `FUN_00495a80`, `FUN_0048ef00`,
  `FUN_00491af0`, `FUN_00495710`, `FUN_004944c0`, `FUN_0048bcf0`,
  `FUN_0048fb40`, `FUN_0048c810`, `FUN_00492940`, `FUN_00492960`,
  `FUN_0048f3a0`, `FUN_00491190`, `FUN_00490690`, `FUN_004906f0`.
- `E7` `ev_460d6e0e5b60fad0c8dbb1d5f3697182791b70ffe5fe7def91acbaba6c381e7a`
  — batch: `FUN_0050fcc0`, `FUN_0050efe0`, `FUN_0050edb0`, `FUN_0050ee50`,
  `FUN_0050e8d0`, `FUN_0050e7c0`, `FUN_0050ec20`, `FUN_00510730`,
  `FUN_004b2540`, `FUN_004b81e0`, `FUN_00476330`, `FUN_00435010`,
  `FUN_00436a00`, `FUN_0045f4e0`, `FUN_0045f5d0`.
- `E8` `ev_ab4dbb06bd0ea1871e33a9f64d7c5c519f8aaf3eaead891904e902ca40f740ca`
  — batch: `FUN_0042f5a0`, `FUN_0042f7c0`, `FUN_0042f810`, `FUN_0042f850`,
  `FUN_0042f040`, `FUN_0042f870`, `FUN_0042f990`, `FUN_004f72e0`,
  `FUN_004f6e20`, `FUN_004f6fd0`, `FUN_004f7130`, `FUN_00416250`,
  `FUN_00417770`, `FUN_00422660`, `FUN_004f69f0`, `FUN_004f6760`,
  `FUN_004f60c0`.
- `E9` `ev_72b035f2ead4acfe4265b08f086d720693ae4b2855546efbeea12944afdc2e64`
  — batch: `FUN_00409b30`, `FUN_00409b50`, `FUN_00409b90`, `FUN_00409bb0`,
  `FUN_00409c30`, `FUN_005468d0`, `FUN_00546bc0`, `FUN_0050ddf0`,
  `FUN_0050dea0`, `FUN_005474a0`, `FUN_00547940`, `FUN_005479c0`,
  `FUN_00433840`, `FUN_00434f10`, `FUN_00474800`.
- `E10` `ev_561e8122ddff3b8520b0f21e2ebc7b17b7a4e5466b5cd067c635314436b25331`
  — `FUN_00558b10` assembly (5 s walk `0x1388`, 20,000 ms node gate
  `0x4e20` at `0x558f6b`, type-1 notice `0x64d02c`).
- `E11` `ev_8a4161ac77f18e0ae9e6a86067cf10a882fda01e1c8299bafdfca1eedad6502f`
  — `FUN_00558b10` pseudocode (same).
- `E12` `ev_c3b59e2ef077350d1c8613639cda201264ec14b546ca3835ab594b095efaf259`
  + `ev_3905e0903130db0f5f8941bbf0147e3ba5598e7e4b4a7120688e28357cb995c9`
  — `FUN_00411ea0` pseudocode/assembly (strict `param_2 < now − stamp`,
  `CMP/JBE`).
- `E13` `ev_402465f5b7539f7ac435a13f0af8d798e1de77c744ad4996fdeb05d6fb2df32f`
  — `FUN_00433f50` (`0x21200002` posts type `100`).
- `E14` literals read: `0x644d50` `ev_a8fa2d11f340984a867c2f38bdc064a87701d2cab773fceb1840795f1f5fb140`
  (50 bytes); `0x644d98` `ev_e5f411b61af64bbb7ad38c86234c53dee0f55bbf761783af41b792081139f24f`
  (89); `0x644cc0` `ev_9ac4ca872828c82f8c608301c9755f05ff2fa5c6030600d7972864e5fb67e379`
  (141); `0x644e28` `ev_cbbd28ca7b19fc32970a482ed993bd7c3ad84b52d1a39b5c3625a5add425b6bf`
  (57); `0x680724` `ev_ee411e9ffc54faa5ba5a86396ca64c139352ca2562525f3e4e86a53fcc228e84`
  (`1,2,4`); `0x644df4` `ev_0587b361deb8ac156100bbb0fb31f8db93a1e2b86da8b74193eb7c696cdc6247`
  (50); `0x647e58` `ev_979bbe8ee86e2c5b8090f767ecc8675f5cf215d092eed863276ed369054faa45`
  (34); `0x647ca4` `ev_c0dc2ef105d5c785bcbe76460135827045f10c330f308e19e0889d3606d5130e`;
  `0x647c24` `ev_bb6b59a1b6d0d1c27765b58fb0cdbcb842b07662e7a175c97f6f71c7736f412b`.
- `E15` writer/global sweeps: `0x76fc38` `ev_8eec6fc55ec635741c4acf7aeb1843f24f3f7791c6de384f9c4dc06b07a4e39a`
  + bytes `ev_a294e8a7481458e630f55c62f5fc7a9a47af815829fac1da5311fb03eb9cfbc0`;
  `0x77cd20` `ev_60bc9681f0176598725d2ce906f5da36dac64059f54217416c87004a54dbe34b`;
  `[0x768358]+0x10410` `ev_0e88b7cd994193038687002af0f088110c4085481abc4f3f13891a3a3f9897e0`.
- `E16` `ev_3564260a6a749c3d1c527729c3f76cdc5941d9db3b6df12808a28df60b3db171`
  — `CDCreateRoom` vtable bytes at `0x644c3c` (`+0x24 = 0x435aa0`,
  `+0x28 = 0x436360`).
- `E17` `ev_38cd70ac729d3aa4671a943fdd6ea527b9824947ef7a46892a6c90a942dfb64d`
  — `FUN_00475260` (channel row gate: `DAT_00769e80` zero posts `0x647334`,
  else sends 1004 `0x3ec`).
- `E18` color immediates: `0x129fc9` `ev_a3e38d2c848a5f7d8c551daacc240d0859a136c708cdc597442943daeaa22198`;
  `0x71e6` `ev_80c948b2d3419190d9d48980aa62b655787f0d00b28bbb2873630ec18fc6fad7`;
  `0xdedede` `ev_1f58bca721558a06045a9879a48d4167cfdf1a6d8da431546b03f27067abe506`;
  `FUN_0048f090` `ev_6613d23d9c0660583e8c19c96a134791368a2787413cd9ce72ee711678a2626f`.
- `E19` `ev_24f355363d60d18f086b1805e183b528bc7a133ab49efbb26869abe1a7f97fe1`
  (`FUN_004b2540`), `ev_4bbb686c6ceade01f4e1806198221e16fbfd9dfcca8711647cfeb448c35adce9`
  (`FUN_004944c0`).
- `E20` `ev_bfd21cecaacbf83f4ed2f5111343412c9b0e7e6307354811a1cafe074b40131c`
  — batch `FUN_005251b0` (detail enable floor `0x64`), `FUN_00525240`,
  `FUN_0052b9b0`, `FUN_0048f360`, `FUN_00495b10`.
- `E21` `ev_671ce0e92513cb167d34aff70e8a113cc1421a19bf5053279479404ae91d0ee3`
  — `FUN_00505130` (thread-state branch in room entry).
- `E22` `ev_ca7447f0d3ddd4ecb19c1494d34e228758175269aa678288be995508beece152`
  — `FUN_00493a50` pseudocode (row-press gate, exact PT conjunction).
- `E23` `ev_8a4161ac77f18e0ae9e6a86067cf10a882fda01e1c8299bafdfca1eedad6502f`
  — `FUN_00558b10` pseudocode (global watchdog, scene gate 7/8).
- `E24` `ev_df13fd9cd450b54c41f61f7b793b84d5a5c3ae2f1517f2715a52f48fe4da6631`
  — `FUN_00474630` family-mode gate (all five codes, 1004 row hit).
- `E25` `ev_38cd70ac729d3aa4671a943fdd6ea527b9824947ef7a46892a6c90a942dfb64d`,
  `ev_ea36f1c3297d5f0dccf9ad90402ca7cb12d3cd891fa5a404175e8826a1878ccd`,
  `ev_55124e7a68cb4fc6d7f2c0c08549e0274717bfdd5346b62343867649fa562059`
  — `FUN_00475260` 1004 emit; `FUN_0055a110` 1005 case 0 posts 4030 only
  and never calls ChangeState or mounts CStateRoom.
- `E26` `ev_f9db15258a5cf288b34199ae2d4ebd8d7c9eb72f8edb6818e4309e6eda53b523`,
  `ev_77d4c89d81407145bce028712600f63a6a50be991c0e7afe642f655a3c42672f`,
  `ev_f98fdd92820681fd4066f861ee837c3c77b32bc2b418793f7d28a4f02c9a9517`
  — `FUN_00435aa0` refusal face unlight without byte writes.
- `E27` `ev_b57e9b4a8d145a5297167e773cf14f0044f016be7ed06f1e3f218fad764a13e5`
  — `FUN_00474630` row arm updates the row offset on down; `FUN_00475260`
  cues slot 9 via `FUN_00551870(9,0)` before sending 1004.

## #1331 — fresh create LIVE/7KEY refusal gates (implemented)

`FUN_00435aa0` (VA `0x435aa0`, file `0x35aa0`) fresh reads (`E1`, `E2`):

- LIVE `0x2420b005`: at `0x35cbf` tests `[0x768358] + 0x10410 == 1` **before**
  the sheet-word test `0x35d5d`. On `1`: posts `FUN_00478c90(1,0,0x644d98,0)`
  (file `0x244d98`, 89 bytes), calls `FUN_00433af0(LIVE, NORMAL, 2)` (unlights
  a lit NORMAL face), then `FUN_00409bd0(0)`/`FUN_00409bf0(0)` on both key
  controls (files `0x35d16`-`0x35d4d`); writes neither `+0x20e` nor `+0x20d`.
- 7KEY `0x2420b007`: at `0x36170` tests `DAT_0076fc38 == 4`; on 4 posts
  `0x644d50` (file `0x244d50`, 50 bytes, call at `0x361c1`). Else at
  `0x36205` loads `DAT_0077cd20`, signed `JGE 4` at `0x36210`; below 4 posts
  `0x644cc0` (file `0x244cc0`, 141 bytes). Each refusal looks up the pressed
  7KEY control and calls `FUN_004f72b0(0)` only when `FUN_004f72e0() != 0`
  (lit), and writes neither sheet byte. Success writes `+0x20d = 2`.
- Family writers: `FUN_0048e280` (Planet, file `0x48e2fb`) stores
  `code - 0x19201002`; `FUN_00474630` (ChannelInfo, file `0x47474d`) stores
  `code - 0x8c201011`; boot `FUN_005a5710` resets 0 (`E3`, `E15`). Level
  writer chain `FUN_0055a350` -> `FUN_00540c50` reads the 2001 identity word
  at `+0x20` (`0x77cd00 + 0x20 = 0x77cd20`, `E3`/`E15`).

Rust changes:

- `ScreenGame::room_family_index: u8` (default 0) written by
  `press_channel_mode` (`ChannelMode::family_index`, 0..4) and planet
  emblem dispatch (`planet_control_code_at` +
  `planet_family_index_for_code`).
- `CreateRoomForm` separates committed bytes (`live_battle`, `seven_key`;
  `None` is fresh sentinel) from lit-face words (`live_battle_lit`,
  `seven_key_lit`). Refusal clears only the lit face; `commit`/`validate`
  read committed bytes. `press_create_sheet_mode_face` checks
  `room_relay_down_observed()` before the sheet-word test; posts
  `MyRoomNotice::LiveBattleRelayDown`; clears `live_battle_lit` for a lit
  NORMAL sibling; clears `key_group_armed`; leaves both committed bytes
  unchanged. `press_create_sheet_seven_key` clears only `seven_key_lit` on a
  lit refusal and leaves committed `seven_key = Some(true)` (byte 2).
- Rework (QA 5 findings): (1) committed byte/face split above, tests assert
  NORMAL/3KEY and 7KEY commits survive refusal (`ev_f9db1525…`,
  `ev_77d4c89d…`, `ev_f98fdd92…`); (2) `press_channel_mode` refuses the whole
  five-code range only while `music_download.is_running()` (`FUN_004f7a10`
  download-manager path) with exact 69-byte `0x647210` caption and no
  family/host/list write; relay state does not gate it. New test
  `download_active_refuses_every_channel_family_press_without_writing_the_family`;
  (3) fuse gate is `Screen::fuse_watcher_watched` (`FUN_00478a00() != 7 &&
  != 8`, i.e. skips Avi/Planet/Channel only), node survives scene changes,
  session polls watched scenes, new test
  `fuse_watcher_skips_only_avi_and_planet_channel_scenes` and renamed
  `room_fuse.rs` test; (4) PT gate uses row skill scan (`myroom_items`
  `ring_kind` byte +10 == 1, high nibble 0), song charts `&7`,
  `pt_access_level_word` (`0x77ee28`, writer OPEN default 0),
  `myroom_pass.word` (`0x768b34`) and never `room.premium`
  (`ev_ca7447f0…`), new test
  `room_row_pt_refusal_follows_the_exe_conjunction_and_ignores_the_premium_flag`;
  (5) `click_channel_row` queues `ChannelLogin` 1004 on the outbox and stays
  Channel; `complete_channel_login` is the local Room-entry completion seam.
  Second QA rework: live `dispatch_channel_press` now runs
  `channel_face_press_feedback` (highlight + slot 9 cue, `ev_b57e9b4a…`);
  raw `GameLoop::ingest_snapshot` drains the offline queued login to the local
  Room entry (`main.rs::run_play` offline path, guard
  `offline_run_play_channel_face_click_enters_room`), and tests cover both
  resident/non-resident live presses. `FUN_0055a110` 1005 does NOT transition
  to Room (it posts 4030 only); the real Room-entry trigger after login is
  OPEN and the click rows stay OPEN DEVIATION.
- New `MyRoomNotice` literals: `LiveBattleRelayDown` (89 bytes, `E14`
  `0x644d98`) and `SevenKeyFamilyUnavailable` (50 bytes, `E14` `0x644d50`).
- New tests (all through snapshot click → `click_room_dialog`):
  `fresh_create_live_refuses_when_relay_down_and_disarms_normal`,
  `fresh_create_seven_key_refuses_on_family_index_four`,
  `fresh_create_seven_key_refuses_below_level_four`.
- Five existing toggle tests were **FIXED TEST** because they clicked 7KEY
  with no staged level (exe `0x77cd20` = 0 refuses): they now stage level 4.

Counts: assigned 143 tests (111 `mod.rs`, 4 `create_room_gate.rs`, 5
`change_title_gate.rs`, 6 `room_fuse.rs`, 2 `channel.rs`, 5 `dialog_frame.rs`,
4 `real_art.rs`, 6 `scenes.rs`).

| verdict | assigned rows |
|---|---:|
| CONFIRMED | 89 |
| FIXED TEST | 5 |
| FIXED CODE | 2 |
| OPEN DEVIATION | 47 |
| **assigned total** | **143** |

P1/P3 burndown (this lane): 8 rows moved out of OPEN DEVIATION (7 P1 +
1 P3) — 6 CONFIRMED (`app_wide_information_sheet_mounts_and_dismisses_without_a_cue`,
`click_staged_room_option_opens_options_over_room`,
`press_on_another_host_does_not_light_the_open_sheet`,
`upsert_room_inserts_a_created_row_in_number_order`,
`upsert_room_replaces_the_snapshot_for_the_created_slot`,
`room_back_cues_slot_0x23_and_paging_cues_slot_6`), 2 FIXED CODE
(`click_staged_room_back_returns_to_channel`, `room_chat_history_bounds_to_one_hundred_rows`
renamed from `..._fifty_rows`). All remaining OPEN rows carry a concrete
next evidence step; none claims exe parity.

`FIXED CODE` production fixes outside the assigned-row tally: #1331 fresh
create LIVE/7KEY refusal gates plus the QA rework code fixes for the byte/face
model, whole-range channel mode gate, global fuse watcher scene gate, PT
conjunction, channel click feedback/offline drain. New regression tests added
in the #1331/rework section are not counted in the assigned 143: 3 #1331 toggle tests + `download_active_refuses_every_channel_family_press_without_writing_the_family`,
`room_row_pt_refusal_follows_the_exe_conjunction_and_ignores_the_premium_flag`,
`fuse_watcher_skips_only_avi_and_planet_channel_scenes`,
`nonresident_live_channel_face_press_cues_slot_9_and_sets_highlight`,
`resident_live_channel_face_press_cues_slot_9_and_sets_highlight`, and
`offline_run_play_channel_face_click_enters_room`.

## `crates/o2jam-shell/src/screens/game/create_room_gate.rs` (4)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `the_song_record_constants_match_the_exe_scan` | `FUN_0048fd20` file `0x8fd20` create arm `0x8fdd7`: divides by `0x1b4`, tests `&8`, `&[0x680724]` (`1`); `E3`, `E14` | CONFIRMED | Comment updated with fresh batch/bytes (`SONG_TABLE_STRIDE` 0x1b4 = 436, bit 3, mask 1). |
| `only_an_installed_easy_chart_record_opens_the_create_sheet` | `FUN_0048fd20` two ANDs on one word (`&8` then `&1` at `0x680724`); `E3`, `E14` | CONFIRMED | Truth table matches; fresh ev IDs added. |
| `the_scan_opens_only_when_one_staged_record_passes` | `FUN_0048fd20` loop breaks on first passing record; empty list refuses and posts `0x647e58`; `E3`, `E14` | CONFIRMED | Comment updated with fresh scan read. |
| `the_refusal_notice_carries_the_exe_literal` | file `0x247e58` VA `0x647e58`, 34 CP949 bytes; `E14` `ev_979bbe8e…` | CONFIRMED | Comment cites fresh byte read; bytes exact (no terminator). |

## `crates/o2jam-shell/src/screens/game/change_title_gate.rs` (5)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `the_gate_constants_match_the_exe_compares` | `FUN_00436360` sheet-8 arm `0x436619` (`+0x20d == 2`), `0x436629` (`0x77cd20 < 4`), `FUN_00437460` files `0x37482`-`0x374ba` (8 seats, stride `0x2190`, floor 4); `E1`, `E3`, `E4`, `E5` | CONFIRMED | Fresh constants verified; ev IDs added. |
| `only_the_seven_key_byte_is_gated` | `FUN_00436360` compares only key byte 2 at `0x436620`; `E5` | CONFIRMED | Confirmed; gate scope matches. |
| `the_level_word_is_refused_before_the_member_scan` | `FUN_00436360` loads `0x77cd20` and branches before `FUN_00437460` call at `0x4366b7`; `E5` | CONFIRMED | Order matches (level caption `0x244cc0`, then scan `0x244e28`). |
| `the_level_floor_is_four_and_inclusive` | `FUN_00436360` file `0x436634` signed `JGE 4`; negative and unstaged 0 refuse; `E5` | CONFIRMED | Confirmed; comment cites fresh read. |
| `the_member_scan_skips_the_local_seat_and_vacant_seats` | `FUN_00437460` files `0x3748b` occupancy `==1`, `0x374a3` local-seat skip, `0x374b1` level `<4`; `E3`, `E4` | CONFIRMED | Confirmed; scan details match. |

## `crates/o2jam-shell/src/screens/game/room_fuse.rs` (6)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `fuse_uses_a_strict_twenty_second_wall_clock_gate` | `FUN_00558b10` `0x558f6b` pushes `0x4e20` (20,000 ms), `FUN_00411ea0` strict `param_2 < now-stamp` (`CMP/JBE`); `E10`, `E11`, `E12` | CONFIRMED | Strict `>` verified; shell wall-clock source is the seam; ev IDs added. |
| `fuse_waits_for_the_virtual_deadline_before_staging_a_sheet` | same 20,000 ms gate; `E10`, `E11` | CONFIRMED | Seam clock; confirmed. |
| `one_room_visit_requests_the_user_list_once_until_it_leaves_room` | shell 07DA/07DB latch (#858); no exe static for once-per-visit request | OPEN DEVIATION | Comment moved above `#[test]`; OPEN: static pin/live 07DA/07DB count next (#916/#858). |
| `fuse_watcher_fires_on_other_scenes_and_skips_the_two_gated_ones` | `FUN_00558b10` checks only `FUN_00478a00() != 7 && != 8` at `0x558c2c`/`0x558c4c` (`E10`, `E11`); scene 7 is Avi (`FUN_004f5630`), scene 8 is Planet (`FUN_0048db90`) which hosts Channel | CONFIRMED | Reworked from `fuse_ignores_a_starved_node_outside_room`: `scene_watched` bool now carries `Screen::fuse_watcher_watched`; watched scene fires, gated scene skips; ScreenGame and session use the gate globally. |
| `dismissal_queue_carries_only_type_100` | `FUN_00433f50` posts `(100,0,0,0)` on `0x21200002`; `E13` | CONFIRMED | Type-100 pin confirmed; shell queue seam noted. |
| `type_100_records_pop_the_fuse_before_its_covered_sheet` | `FUN_00476330` case `100` pops one dialog layer; `E7`; live two-tap in `recomp2jam::session_tests` | CONFIRMED | Seam: stack pop-one matches type-100; comment cites fresh pump. |

## `crates/o2jam-shell/src/screens/game/channel.rs` (2)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `highlighted_channel_names_the_confirm_target` | keyboard `MenuKey` mapping and body-click highlight are shell/capture pins; exe row arm `FUN_00474630`/`FUN_00475260` only supports the extend-cell contract | OPEN DEVIATION | Marked OPEN: key table and body-highlight split not freshly static; next step `SendInput` sweep + row-widget read. |
| `channel_enter_at_names_only_face_clicks` | face-vs-body split pinned by capture/geometry (`docs/channel-fill.md`), not static; exe hit handler `FUN_00475260` only shows the four extend rects; `E17` | OPEN DEVIATION | Marked OPEN: rect layout from live-memory/capture; next step stopped-state read of `this+0x188`/row controls. |

## `crates/o2jam-shell/src/screens/game/dialog_frame.rs` (5)

All five tests assert the generic two-face hover/active frame model over
`DialogHost::RoomCreate`/others; `docs/dialog-frame-states.md` records the
dialog frame states as a labelled stand-in with rest-only packs (exe kind
face-record tables `FUN_0042f5a0`/`FUN_0042f850`/`FUN_0042f7c0`, `E8`, give
per-style records, not one generic 0/1 pair).

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `rest_control_repaints_no_record` | `E8` record model; dialog frame stand-in | OPEN DEVIATION | OPEN: next step per-sheet dialog A/B capture; passed comment lacks ev ID. |
| `hovered_control_repaints_the_first_record` | `E8` style record selection; dialog stand-in | OPEN DEVIATION | OPEN: next step per-sheet capture. |
| `held_press_arms_the_active_record_over_hover` | `E8`; dialog stand-in | OPEN DEVIATION | OPEN: next step per-sheet capture. |
| `release_returns_the_control_to_hover` | `E8`; dialog stand-in | OPEN DEVIATION | OPEN: next step per-sheet capture. |
| `press_on_another_host_does_not_light_the_open_sheet` | `FUN_00476330` (VA `0x476330`) appends constructed dialogs to pointer vector `this+0xf70` (VA `0x4777bd`) and command 100 destroys/pops from it (VAs `0x4774f2`-`0x47758d`), so several dialogs stay open at once; `[EBP-0x128]` is a per-call stack local zeroed at VA `0x47636d` and `this+0x178` holds the last command code (VA `0x4766c0`) (assembly `ev_cf34a7fa7a8130cd9d5e122d6acb9f02d9ac0897a6f599c94c2b895b553b6cd1`); each control owns its `+0x60` press state, and the selector keys by `(host, code)` | CONFIRMED | Host key reflects per-control `+0x60` ownership and coexisting dialog objects, not a one-dialog pointer: a stale press on one sheet cannot light a different sheet's controls. Corrected the false `local_12c` comment. |

## `crates/o2jam-shell/tests/real_art.rs` (4)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `room_layers_rows_over_bound_room_art` | `FUN_00492300` clears six row bodies then binds rows; `E6`; real `STATE_ROOM` art gated | CONFIRMED | Art composition order matches exe row painter; archive-gated. |
| `room_chat_thumb_lifts_from_the_staged_sheet` | `FUN_0050fcc0`/`FUN_0050ee50` store lift and thumb layout; `E7` | CONFIRMED | Fresh formulas match (447 + trunc(5*71/5)=518); comment ev IDs added. |
| `room_stages_pinned_back_button` | `.bnd` parse seam (ID `IDC_BUTTON_SROOM_BACK`, rect `711,569,83,24`); `E3` code `0x13200002`; shipped archive data | CONFIRMED | Seam: parser output is the shipped `.bnd` data; archive-gated. |
| `room_stages_pinned_option_button` | `.bnd` parse seam (`IDC_BUTTON_SROOM_OPTION`, `727,1,60,32`); `E3` code `0x1320000b` opens options via type 6 | CONFIRMED | Seam: parser data; archive-gated. |

## `crates/o2jam-shell/tests/scenes.rs` (6)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `room_marks_locked_room_row` | flat fallback text row and `!` mark are shell fallback art (`ADR-0003`), no exe static | OPEN DEVIATION | Marked OPEN: next step stage real row art / read exe password marker. |
| `room_layers_rows_over_staged_art` | staged art + row ink composition; `FUN_00492300`/`FUN_00495a80`; `E6` | CONFIRMED | Painter seam: rows ink over staged sheet; synthetic art. |
| `result_retries_to_waiting_and_leaves_to_room` | Result BACK/RETRY to Room is a shell `MenuKey` edge; no exe Result-to-Room key pin | OPEN DEVIATION | Existing OPEN kept; next step trace Result back send/answer (4021/4022). |
| `waiting_backs_out_to_room_list` | Waiting menu Back to Room is ours-by-design (no exe Waiting key handler, #735) | OPEN DEVIATION | Existing note kept; next step key-handler static or ADR. |
| `flow_rejects_jumps_the_client_never_makes` | `docs/lifecycle.md` list, not fresh exe state table | OPEN DEVIATION | Existing OPEN kept; next step trace state-change call sites. |
| `flow_allows_every_documented_edge` | same lifecycle table | OPEN DEVIATION | Existing OPEN kept. |

## `crates/o2jam-shell/src/screens/game/mod.rs` (111)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `channel_confirm_enters_highlighted_channel` | `FUN_00475260` sends 1004 `0x3ec` after row hit; `FUN_0055a110` 1005 case 0 clamps + posts 4030; the 4031 answer handler `FUN_005593b0` calls `ChangeState(2)` (Room) at the end of its music-list walk (fresh REA `ev_458b7f328e4937ced379173a75bed72dede27c0c01a2a1ae5440c7f3dc9e7f0c`, `ev_7d523b1f1414e9e3b12721feab85217d6a35469ec52a0ddf582122254b0d28c3`). `MenuKey` Confirm mapping remains shell | OPEN DEVIATION | Room entry trigger is now pinned (1005 -> 4030 -> 4031 ChangeState(2)); the shell live login still completes after 2001 and the MenuKey Confirm mapping has no exe key table. Next step: pin the top-level key-to-control table or drop the scene key arm and drive the row face only. |
| `face_click_selects_channel_row_and_enters_rooms` | `FUN_00474630` row arm + `FUN_00475260` emits 1004 and cues slot 9 (`ev_38cd70ac…`, `ev_b57e9b4a…`); Room trigger after login OPEN | OPEN DEVIATION | Seam test drives `click_channel_row` directly for queue/feedback then local `complete_channel_login`; exe Room transition site stays OPEN. |
| `ch190_inactive_row_refuses_face_enter` | `FUN_00475260` tests `DAT_00769e80[idx]==0` -> notice, no 1004; `E17` | CONFIRMED | Inactive row stays Channel; fresh site added. |
| `face_click_enters_the_highlighted_channel` | same as face_click row | OPEN DEVIATION | Seam test queues 1004 via `click_channel_row` then local `complete_channel_login`; exe Room trigger OPEN. |
| `channel_enter_face_enters_room_on_down_and_release_dispatches_nothing_more` | `CDChannelInfo +0x24 = FUN_00474630` down (`E9`), row hit sends 1004 and cues slot 9 (`E17`, `ev_b57e9b4a…`); Room trigger after login OPEN | OPEN DEVIATION | Down queues one 1004 and cues slot 9; release emits nothing more; local completion enters Room; exe Room trigger OPEN. |
| `tt230_face_click_reaches_room_entry` | click arm sends 1004 + cue 9 (`ev_38cd70ac…`, `ev_b57e9b4a…`); offline raw `GameLoop` drains to local Room entry; exe Room trigger OPEN | OPEN DEVIATION | Guards the offline raw-ScreenGame local completion; exe Room state-change site stays OPEN. |
| `body_click_highlights_without_entering` | row face-vs-body split capture #56; exe extend rect hit path `FUN_00474570`/`00475260` | OPEN DEVIATION | Marked OPEN: body-highlight distinction not static; next step read row widget. |
| `click_with_slash_draft_consumes_without_advancing` | `FUN_0048f3a0` slash branches; draft-vs-enter gate shell | OPEN DEVIATION | Marked OPEN: next step trace draft gate around row send. |
| `click_selects_room_row_and_enters_waiting` | `FUN_00493a50` gates then 3002; Room->Waiting after 3003 answer | OPEN DEVIATION | Marked OPEN: direct `ScreenGame` local advance; next step 3002/3003 live chain. |
| `click_selects_staged_room_panel` | `FUN_00493a50` password arm posts type 8 dialog last; `E1`; staged row rect | CONFIRMED | Locked row opens Password over Room; matches gates. |
| `click_staged_room_back_returns_to_channel` | `FUN_0048fd20` case `0x13200002` cues `0x23` and sends 2021 `0x7e5` with no state change; `FUN_0055c660` reads the 2022 `i32` result and only on 0 calls `ChangeState(8)` (Planet state hosting the channel dialog, `FUN_0048db90` via `FUN_00477990`), then posts 1002 when authorized (`DAT_007685b0`), then clears `0x76fc3c`/`0x769e74`; non-zero leaves the screen. Fresh REA: `ev_ca39414449c75c0e812f83f56b50e8e4b44d1c09da2833a02b5f8ec479b2c54d`, `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`, `ev_7d523b1f1414e9e3b12721feab85217d6a35469ec52a0ddf582122254b0d28c3` | FIXED CODE | Root cause: `exit_room_to_channel` moved to Channel on the click. Now it queues 2021 and stays Room; new `ScreenGame::apply_channel_logout_result` enters Channel only on 2022 result 0, and `OnlineSession::apply_lobby_frame` dispatches the 2022 frame. Test rewritten to assert click -> Room + 2021 queued, result 1 -> Room, result 0 -> Channel. Red run (old immediate-transition mutation): `left: Channel, right: Room`; green `cargo test -p o2jam-shell --lib click_staged_room_back_returns_to_channel`. Conditional 1002 refetch and channel-list word clear stay OPEN. |
| `click_outside_room_back_keeps_room` | `FUN_0048fd20` control dispatch requires staged rect; off-control click no arm (`E3`) | CONFIRMED | No control selected -> no transition. |
| `hovered_room_control_resolves_the_staged_chrome_button` | hover arm `FUN_004f6fd0` -> record rest+1, paint `FUN_00416250`; `E8`; staged rect | CONFIRMED | Hover resolution and frame-0 record match. |
| `hovered_room_control_clears_off_the_room_scene` | state change drops scene hover; shell pointer gate; `E8`, `E3` | CONFIRMED | Leave scene clears hover. |
| `hovered_room_button_repaints_its_first_frame` | hover record model `FUN_004f6fd0`/`FUN_0042f850`/`FUN_00416250`; `E8` | CONFIRMED | Hover paints body index 0; leave restores. |
| `hovered_room_control_never_blanks_the_control` | same record model `E8` | CONFIRMED | No blank hover state. |
| `room_messenger_hover_repaints_the_pinned_body_frame` | hover record model `E8`; Room messenger code/rect staging pin (0x13200048) | CONFIRMED | Hover frame 0 confirmed; code/rect is staged sheet data. |
| `firststep_hover_repaints_its_staged_body_frame_on_the_room_board` | hover record model `E8`; FIRSTSTEP code 0x13200032 dispatch `E3` | CONFIRMED | Hover frame 0 confirmed; staged synthetic body. |
| `hovered_room_button_repaints_on_an_empty_room_list` | `FUN_00492300` early empty list then hover repaint path; `E6`, `E8` | CONFIRMED | Empty list still repaints hovered chrome. |
| `empty_room_list_hides_the_authored_row_template_clones` | no static read pinning clone visibility; row binder `FUN_004925a0` | OPEN DEVIATION | Marked OPEN: next step trace `.bnd` `0x1310002e` clone paint path. |
| `active_room_control_ignores_hover` | active tab frame 1 is capture/sheet state; hover record arm `E8` | OPEN DEVIATION | Marked OPEN: next step static active-filter hover gate. |
| `room_row_panels_stay_static_under_the_pointer` | capture sweeps say 0 changed px; conflicts with overlay test pin; no static hover panel path | OPEN DEVIATION | Marked OPEN: reconcile against `room_hover_outline…`; next step stopped-state panel hover read. |
| `room_hover_outline_paints_the_staged_overlay_on_the_hovered_panel` | A/B capture pin (live-lane-2 task3); no static paint path for `Room_MOver.ojs` yet | OPEN DEVIATION | Marked OPEN: capture-pinned, contradicts `docs/hover.md` zero-px sweep; next step exe paint read. |
| `room_hover_hides_behind_the_open_dialog` | modal pump owns input before scene `E7`, `E3`; hover gate mirrors clicks | CONFIRMED | Dialog blocks board hover; shell mirror of modal ownership. |
| `bundled_room_chrome_answers_no_click_or_hover` | `FUN_0048e990` zeroes `+0x20`/`+0x24` for `0x13200038/39/3a` (`E3`); hit/face gates `FUN_00546bc0`/`FUN_005468d0` require `+0x24` (`E9`) | CONFIRMED | Was OPEN; fresh statics pin always-hidden; comment updated. |
| `bundled_room_chrome_paints_no_pixels` | same gates; paint forwarding `FUN_0050ddf0`/`0050dea0` requires `+0x20` (`E9`) | CONFIRMED | Was OPEN; fresh statics pin withheld paint; comment updated. |
| `click_staged_room_option_opens_options_over_room` | `FUN_0048fd20` `0x1320000b` posts type 6 `FUN_00478c90(6,param,0,0)`; pump type 6 constructs `CDOptionSound` `FUN_0043adb0` (vtable `0x6452bc`); Esc handler `FUN_0043b660` (VA `0x43b660`, slot `+0x5c`) maps `0x1b` to control `0x26200012` (`IDC_BUTTON_DOPTIONSOUND_EXIT`) via owner slot `+0x28`, and `FUN_0043b2b0` (VA `0x43b2b0`, slot `+0x28`) handles it with `FUN_00551870(2,0)`, parent `(0xf, sheet[4], 1, 0)`, close event 100 and no state change; `FUN_00438df0`/`FUN_004383d0`/`0x25200017` belong to `CDOption` (pump case 5, Key tab). Fresh REA: `ev_ca39414449c75c0e812f83f56b50e8e4b44d1c09da2833a02b5f8ec479b2c54d`, `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`, `ev_a5f7efdcc0162e8a34a1e5522e6abfead323994e59e22c886b43d3d5fb23daae`, `ev_3c30ab90a3eda50aa4b97a8a8e28f542883963fcab262368eba9a23674119be7` | CONFIRMED | Test clicks OPTION and closes with `MenuKey::Back` (Escape), asserting modal None and Room kept; matches the pinned `CDOptionSound` ESC -> `0x26200012` close arm. Comment corrected. |
| `room_highlight_moves_with_bounds` | `MenuKey` Up/Down row highlight; no exe key handler pin | OPEN DEVIATION | Marked OPEN: keyboard mapping shell; next step key table static/capture. |
| `room_highlight_selects_details_panel` | `FUN_005251b0` enables and calls `FUN_00525240` text wells (`E20`); child 11 is the password icon frame only, no LOCK/OPEN text (`ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`) | CONFIRMED | Detail gate/text writer matches; assertion updated to require no red lock text ink. |
| `room_row_selection_gates_the_detail_readout_by_bound_name_and_word_floor` | `FUN_005251b0` (`0x5251b0`): title byte `+4` nonzero and `+0x88 >= 0x64` (`100`) enable, else `FUN_00409bd0(0)`; `E20` | CONFIRMED | Empty title and word 99 dark; 100/101 fill; matches. |
| `room_list_paints_rows_and_cursor` | flat 64x48 fallback text/cursor, ADR-0003 presentation | OPEN DEVIATION | Marked OPEN: fallback renderer not an exe static claim; next step staged frame. |
| `room_idle_pulse_arms_while_the_worn_figure_shows` | shell repaint pulse/breathing clock; no exe static cadence fresh read | OPEN DEVIATION | Marked OPEN: next step exe avatar animation clock read or matched capture. |
| `tt222_room_breathing_trail_diff` | diagnostic prints only, no assertion | OPEN DEVIATION | Marked OPEN: diagnostic, not a guard; next step replace with static pin or delete. |
| `tt222_room_breathing_no_stale_figure_pixels_across_ticks` | frame-clear paint behavior is shell renderer/ADR | OPEN DEVIATION | Comment moved above; OPEN: next step staged loop paint static. |
| `room_idle_pulse_parks_while_covered_or_figure_less` | shell loop idle policy; no exe static | OPEN DEVIATION | Marked OPEN: same loop-policy step. |
| `staged_room_art_paints_live_room_rows` | `FUN_00492300` clears/binds rows; `FUN_004925a0`/`FUN_00495a80`; `E6` | CONFIRMED | Staged panels keep row ink (rows painted after back). |
| `listed_rooms_keep_titled_zero_numbered_first_room` | 2003 `FUN_0055b710`/`FUN_0055b780` stages every row into `0x76fc9c + i*0xb4` with no number/title filter; panel enable `FUN_005251b0` requires state `+4 != 0` AND song word `+0x88 >= 0x64`, not title; shell still filters at staging (`number != 0 \|\| title nonempty`). Fresh REA: `ev_a02b754cbf440034c29f342b01617282a3b405782e374c0cbb08ce5e20b4172a`, `ev_458b7f328e4937ced379173a75bed72dede27c0c01a2a1ae5440c7f3dc9e7f0c`, `ev_a536825d3507b30b594b404e07fd2c61fb5cd8e6f3041e9bf76ce9cf7b11b091` | OPEN DEVIATION | Static divergence is now exact: exe keeps all rows in the 100-slot table and hides panels by state/song floor; shell filters rows by number/title. Next step: model the slot table and `FUN_005251b0` enable gate. |
| `upsert_room_inserts_a_created_row_in_number_order` | `FUN_0055b9a0` VA `0x55b9a0`/file `0x15b9a0` writes record `0x76fc9c + number*0xb4` directly (no insert); `FUN_00492300` resets all six panels then binds from pager word `+0x70` to `count-1` in slot order, so a created room at 5 shows between 3 and 7. Fresh REA: `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`, `ev_458b7f328e4937ced379173a75bed72dede27c0c01a2a1ae5440c7f3dc9e7f0c`, `ev_65b8903dddc6bf61982c9645455bc832f55f973116a37d4635932804036703a5`, `ev_ecb487b9d36178ec89090d4ebcfb4cb57469bcd76aeefbc3e9adebfe6d99d23c` | CONFIRMED | The shell's sorted-by-number list reproduces the exe slot display order; comment updated with the handler and repaint statics. (The shell does not carry the 0..count slot limit for out-of-range numbers.) |
| `upsert_room_replaces_the_snapshot_for_the_created_slot` | `FUN_0055b9a0` clears record `0x76fc9c + number*0xb4` via `FUN_00435010` then reads the new descriptor into the same slot (no duplicate row). Fresh REA: `ev_458b7f328e4937ced379173a75bed72dede27c0c01a2a1ae5440c7f3dc9e7f0c`, `ev_65b8903dddc6bf61982c9645455bc832f55f973116a37d4635932804036703a5` | CONFIRMED | Replacement of the snapshot at the numbered slot matches the handler; comment updated. |
| `room_entry_at_names_clicked_rows` | exe has no code row rects: `State_Room.bnd` rects 26..31 pair `0x1301201b..20` as a 2-column x 3-row grid `(26,82)-(314,173)` through `(317,272)-(605,363)`; the test guards only the no-art band fallback | OPEN DEVIATION | Legacy test-only fallback, not an exe static claim. Next step: retire the native-size band fallback or stage the `.bnd` grid in CI. |
| `quiet_server_slot_table_leaves_no_rows_to_click` | 2003 empty-slot filtering shell; no fresh exe filter pin | OPEN DEVIATION | Comment moved above; OPEN: next step 2003 slot-filter statics. |
| `room_lobby_session_replays_like_its_twin` | pure shell state-hash determinism; seam step | CONFIRMED | Seam: deterministic replay hash, no exe claim; comment states seam. |
| `bound_room_panels_paint_numbered_rows` | `FUN_00492300`/`FUN_004925a0`/`FUN_00495a80` bind row bodies to `0x1301201b+i`; `E6` | CONFIRMED | Panel/row binder matches; staged art geometry. |
| `room_back_cues_slot_0x23_and_paging_cues_slot_6` | `FUN_0048fd20` `0x13200002` cues `0x23` then 2021 with no state change; `0x1320000c/0d` cue `6`; `FUN_0055c660` on 2022 result 0 calls `ChangeState(8)`, then posts 1002 when authorized, then clears the channel-list words. Fresh REA: `ev_ca39414449c75c0e812f83f56b50e8e4b44d1c09da2833a02b5f8ec479b2c54d`, `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`, `ev_7d523b1f1414e9e3b12721feab85217d6a35469ec52a0ddf582122254b0d28c3` | CONFIRMED | Test asserts the slot cues, Room held after 2021, and Channel entered by `apply_channel_logout_result(0)`. Comment updated. |
| `room_itemshop_shortcut_cues_slot_0x0a` | `FUN_0048fd20` `0x13200008` cue `10`, `FUN_00478c50(3)`, send `0x138e`; `E3` | CONFIRMED | Cue 0x0a and side visit match; order pinned. |
| `room_create_mount_cues_slot_one_and_quickjoin_stays_silent` | `FUN_0048fd20` create arm cue `1` then post `(4,7)`; QUICKJOIN calls `FUN_004944c0` with no cue; `E3`, `E19` | CONFIRMED | Fresh cue split confirmed; comment has ev+chain added. |
| `staged_room_chrome_buttons_reach_their_side_views` | `FUN_0048fd20` cases `08/09/37` cue10 + `FUN_00478c50(3/4/9)` + send 0x138e; `0x48e990` zeros 38/39/3a gates; `E3` | CONFIRMED | Side arms and hidden trio match fresh reads. |
| `staged_firststep_button_enters_the_tutorial_flow` | `FUN_0048fd20` `0x13200032` calls `FUN_00495110`; pump state `0xb` builds `FUN_004f07f0` (`E3`, `E7`); docs tutorial state | CONFIRMED | FIRSTSTEP dispatch pinned; side state mapping documented. |
| `firststep_press_loses_to_an_armed_loading_gate` | statics do not pin start-vs-side priority in one frame (author note; `FUN_0048fd20`/`FUN_00495110`) | OPEN DEVIATION | Marked OPEN: next step qualified pack with both frames + shared trace id. |
| `room_pager_steps_six_rows_and_clamps_at_the_last_start` | `FUN_0048fd20` `0x1320000c/0d`: page ±6, clamp `0..count-1`, cue 6; `E3` | CONFIRMED | Comment corrected (was wrongly the filter-tab text); formula matches. |
| `room_filter_tabs_keep_only_their_family_of_rows` | filter tabs local family filter; 2002 wire body/parameter unpinned (`room_control_noop`) | OPEN DEVIATION | Marked OPEN with its own doc (moved from pager); next step pin 2002/control arm. |
| `firststep_tutorial_entry_cues_the_pinned_tutorial_ojm_record` | `FUN_00430130(1)` entry record selection not freshly read; comment admits N-AUDIO A/B OPEN | OPEN DEVIATION | Marked OPEN: next step read entry selector/record map and A/B capture. |
| `firststep_tutorial_exit_click_returns_to_room_and_recues_its_bgm` | boot1 click/frame capture Pin; exe tutorial exit control/state not static here | OPEN DEVIATION | Marked OPEN: next step trace tutorial exit control and room BGM re-cue. |
| `firststep_tutorial_exit_press_returns_the_open_room_board_without_modal` | capture-pinned exit press; no static control read | OPEN DEVIATION | Marked OPEN: same next step. |
| `music_shop_return_to_room_keeps_the_firststep_tutorial_leg_live` | B7/Boot1 capture chain; exit/return static from MusicShop back only | OPEN DEVIATION | Marked OPEN: next step trace tutorial leg return + music-shop state. |
| `staged_room_control_without_a_target_records_a_labelled_noop` | shell diagnostic contract for code `0x1320000a`; no exe arm in `FUN_0048fd20` switch (`E3`) | OPEN DEVIATION | Marked OPEN: next step map table case for 0x1320000A. |
| `room_quickjoin_queues_one_3002_for_an_eligible_row_and_nothing_for_none` | `FUN_004944c0` filters family/password/full/level, preferred list then random pick, sends 0xbba; no eligible posts `0x64835c` local notice; `E6`, `E19` | CONFIRMED | Wire/filter matches; note no-eligible caption stays unportable/OPEN (shell noop). |
| `staged_firststep_rect_matches_the_room_block_rect` | shipped `Interface1.opi` `.bnd` parse gives `(660,1,60,32)` for 0x13200032; archive gated | CONFIRMED | Seam: parser/staging data contract; archive-gated. |
| `click_away_from_every_room_control_stays_in_the_lobby` | `FUN_0048fd20` dispatch selects only staged control rect; off-rect no arm (`E3`) | CONFIRMED | Click outside controls/rows stays Room; fresh dispatch supports. |
| `unstaged_room_controls_stay_unanswered` | no-art fallback: no staged rect -> no control; exe always has `.bnd` rect | OPEN DEVIATION | Marked OPEN: ADR-0003 no-art seam; next step CI archive staging or ADR acceptance. |
| `room_typing_feeds_the_open_create_dialog_instead` | fresh open focuses title edit (`FUN_004351e0` -> `FUN_00514800` title), edit owns typed chars; `E1` | CONFIRMED | Typing routes to title edit, draft untouched; matches focus seed. |
| `room_confirm_with_a_draft_stays_in_the_lobby_and_clears_it` | Enter key mapping/draft clear shell; no fresh exe key pin | OPEN DEVIATION | Comment moved above; OPEN: next step key table + chat Enter arm. |
| `room_dialog_keeps_the_leftover_draft_out_of_the_enter` | modal dialog owns input (`FUN_00476330` pump) before state; `E7` | CONFIRMED | Open dialog holds keys; draft survives. |
| `room_chat_history_bounds_to_one_hundred_rows` (was `..._fifty_rows`) | `FUN_00510730` VA `0x510730`/file `0x110730`: 100-slot rings at `rows % 100`, range seeds only while below 100, ring offset clamps to `rows - 100`; fresh REA `ev_8b8c1ae7eaa400374b02f775e67944947c3b797a568c26dfcf3c835645431c9f`, assembly `ev_3b653e56d70b994a5eed699e8a6d8dc2e24562e9c75ac36fc481a9318442ec8f` | FIXED CODE | Root cause: shell capped lobby chat at 50 (`MAX_MAIN_ROOM_CHAT_ROWS`, `MAX_WAITING_CHAT_ROWS`); now 100 like the exe ring. Test renamed and asserts 100 rows with line5..line104 (red run on old 50 failed length/first row; green run passed). Channel history bound tests renamed to `channel_history_bounds_to_one_hundred_rows` / `channel_notices_share_the_one_hundred_row_bound` with the same 100 constant. |
| `room_chat_rows_paint_inside_the_staged_list_rect` | row ink clip to staged `IDC_LIST_SROOM_CHAT` rect; `FUN_00510730` appends; `E7` | CONFIRMED | Painter clip contract with staged rect; seam suffices. |
| `room_exit_closes_the_user_sheet_and_refreshes_its_gift_on_url` | exe `FUN_00495a30` close/rebuild not freshly read (old ev only) | OPEN DEVIATION | Marked OPEN: next step fresh read `FUN_00495a30` + 2011 sheet URL; older ev cited in comment. |
| `room_chat_rows_paint_user_gray_and_admin_amber_ink` | `FUN_0048f090` pushes `0xdedede` user, `0x71e6` admin, `0x129fc9` system; `E18` | CONFIRMED | Exact BGR->XRGB inks match fresh immediate sweep. |
| `room_entry_posts_the_four_hint_lines_as_system_rows` | `FUN_0048e990` calls `FUN_00479010` on `0x647ca4/7c78/7c54/7c24` in order; literal bytes `/w/F7/F8/F9`; `E3`, `E14` | CONFIRMED | Order/literals exact; fresh reads + `FUN_00505130` normal zero thread state (`E21`). |
| `room_entry_hints_paint_the_system_ink_inside_the_list_rect` | `FUN_0048f090` system 0x129fc9 (`E18`), paint clip contract | CONFIRMED | System ink and list rect match. |
| `room_chat_append_follows_the_tail_only_inside_the_band` | `FUN_0050fcc0`/`FUN_00510730` offset follow band `-2`; `E7` | CONFIRMED | Follow/freeze behavior matches fresh store code. |
| `room_chat_empty_announcement_appends_and_follows_the_tail` | Fresh REA: `0x48f360` only checks control `0x13800014` and calls `0x510730`; `0x510730` has no empty-string check (`ev_a49826d4`); 2016 `FUN_0055c0a0` calls `FUN_00479010` unconditionally (`ev_b000be4a…`) | CONFIRMED | Old row `room_chat_declined_append_leaves_the_viewport_alone` retired: its declined-empty-notice premise contradicted the fresh statics. The empty notice appends and follows the tail. |
| `room_chat_arrow_press_steps_the_staged_list_viewport` | parent notify `FUN_00490690/6f0` -> `FUN_0050fcc0` pixel delta; `E6`, `E7`; arrows step trunc(71/(rows-7)) | CONFIRMED | Arrow row step formula matches. |
| `room_chat_track_press_maps_pixels_to_rows` | `FUN_0050e8d0` track press, `FUN_0050e7c0` motion, `FUN_0050ed00`/`0050ec20` absolute setter (`E7`); one px one row | CONFIRMED | Track/pixel mapping matches fresh controls. |
| `tier1_room_chat_thumb_paints_at_the_store_lift` | `FUN_0050fcc0` lift -> `FUN_0050efe0` clamp -> `FUN_0050ee50` track-origin layout; `E7` | CONFIRMED | Store lift and thumb paint formula match. |
| `chat_thumb_lays_out_from_the_track_pair_not_the_thumb_face` | `FUN_0050ee50` uses track pair `+0xa8/+0xac`, not thumb rect; `E7` | CONFIRMED | Seam: distinct synthetic rects prove origin; fresh layout confirms. |
| `room_chat_all_friend_and_guild_presses_drop_the_staged_whisper_mode` | `FUN_0048fb40`/`FUN_0048c810`/`FUN_00492940` mode writer 0 for ALL/FRIEND/GUILD; `E6` | CONFIRMED | Tab mode writing matches; comment ev IDs added. |
| `pushing_a_room_whisper_formats_the_wire_sender` | `FUN_0055c280` (`ev_082c5e90dd44aafd998122cad8f3b040cf35e05494654c1600f1673d12486404`) | CONFIRMED | FIXED CODE/TEST: row renders `[%12s] >> %s` from wire sender/content and stores no recipient; renamed from addressee seam. |
| `change_title_press_mounts_the_create_sheet_prefilled_for_the_master` | `FUN_0044b2540` master `0x16200047` posts `(4,8)` (`E19`); pump type 4 opens `CDCreateRoom` (`E7`); `FUN_004351e0` sheet 8 seeds fields (`E1`) | CONFIRMED | Mount/seeding matches; trigger row Waiting-owned noted. |
| `change_title_sheet_commit_stages_the_3000_room_info_body` | `FUN_00436360` sheet 8 builds 3000 body order, `DAT_007789d8` word, closes 100; `E5` | CONFIRMED | Body byte order/fields match fresh assembly. |
| `create_room_sheet_paints_one_body_when_hovered_and_reopened` | one mounted dialog instance; pump type 4 single object `E7`; shell duplicate-paint guard | CONFIRMED | Seam: one body per open/hover/reopen; matches single CDCreateRoom. |
| `create_room_commit_stages_the_typed_title` | `FUN_00436360` 7 arm + `FUN_00436ac0` validator (`E1`, `E5`) | CONFIRMED | Typed title 2004 body matches; no password lock. |
| `create_room_fresh_open_keeps_key_plates_on_the_baked_disabled_faces` | `FUN_004351e0` sets +0x20e=2/+0x20d=3 and zeroes key gates (`E1`); `FUN_0050ddf0`/`0050dea0` gate paint (`E9`) | CONFIRMED | Baked disabled key plates match fresh gates. |
| `fresh_open_key_plates_stay_disabled_under_the_cursor` | `FUN_004351e0` gates zero (`E1`); hit walk `FUN_00546bc0` requires `+0x24 & +0x30`, face event `FUN_005468d0` requires `+0x24 & +0x2c & +0x30` (`E9`) | CONFIRMED | Hover cannot arm key plates. |
| `first_key_press_lifts_the_baked_disabled_faces` | `FUN_00435aa0` normal arms gates + resets keys; 7KEY level floor `0x77cd20>=4` (`E1`, `E2`) | FIXED TEST | Test staged level 4 before 7KEY (exe refuses level<4); now matches. |
| `fresh_open_key_click_selects_nothing_and_paints_no_held_face` | gates zero (`E1`) + hit walk `FUN_00546bc0`/face event (`E9`); no held record | CONFIRMED | Fresh key press/click cannot arm or paint held face. |
| `normal_mode_press_arms_both_key_rest_faces` | `FUN_00435aa0` NORMAL writes +0x20e=0, one-shot gates if +0x20==0, `FUN_004f72b0(0)` both keys + `+0x20d=3` (`E1`, `E2`) | CONFIRMED | Faces and sentinels match. |
| `selecting_seven_key_then_normal_clears_the_key_selection` | 7KEY writes +0x20d=2 (`E2`); NORMAL resets +0x20d=3 and key records (`E1`, `E8`) | FIXED TEST | staged level 4 before 7KEY; behavior matches. |
| `held_three_record_toggle_paints_the_third_record_while_mode_and_key_act_on_down` | style 7: `FUN_0042f5a0` sets rest 1/held base, `FUN_0042f7c0` sets +0x164=+0x148+1 (record 3), `FUN_00416250` converts record-1; `E8` | FIXED TEST | staged level 4; held/rest record mapping matches. |
| `create_room_mode_toggles_fire_on_down_and_up_only_clears_the_held_face` | `FUN_00433840` event1 -> vtable +0x24 `0x435aa0`, event2 -> +0x28 `0x436360`; vtable bytes `E16`; `E2` | FIXED TEST | staged level 4; down/up split matches. |
| `change_title_mode_refusal_keeps_restored_key_selection_and_key_clicks_work` | sheet 8 mode arm at `0x435b40`/`0x435d5d` writes neither byte, unlights face, posts `0x644df4`; `E1`, `E2`, `E14` | CONFIRMED | Bytes/hint/key face behavior confirmed; committed bytes and lit faces are now separate fields (`live_battle_lit`/`seven_key_lit`). |
| `choosing_normal_repaints_live_sibling_base_after_hover_clears` | sibling disarm `FUN_00433af0` -> `FUN_004f72b0(0)` rest face; `E1`, `E8` | CONFIRMED | Sibling base repaint matches. |
| `create_room_toggle_click_paints_the_selected_face_under_the_cursor` | `FUN_00435aa0` toggle bytes + `E8` record/paint selection | FIXED TEST | staged level 4; selection faces match. |
| `room_create_click_opens_the_dialog_with_an_exe_default_title` | `FUN_0048fd20` create arm cue1 + post `(4,7)` (`E3`); `FUN_00436a00` picks random of 8 titles + selects all (`E7`) | CONFIRMED | Open prefill matches. |
| `create_room_commit_takes_the_untouched_default_title` | `FUN_00436ac0` accepts nonempty title; `FUN_00436360` builds 2004 (`E1`, `E5`) | CONFIRMED | Untouched title commits. |
| `create_room_cleared_default_title_commits_nothing` | `FUN_00436ac0` empty title notice `0x644f04`, returns false; sheet stays (`E1`) | CONFIRMED | Was OPEN; fresh validator pins refusal; comment moved above. |
| `create_room_create_clicks_the_parent_offset_rect_with_real_bytes` | `.bnd` dialog origin + child rect geometry seam; archive gated; controls `FUN_00436360` (`E5`) | CONFIRMED | Seam: parsed dialog geometry; storage center miss matches parent-offset rule. |
| `staged_create_password_edit_feeds_the_committed_lock_flag` | `FUN_00436ac0` stamps `+0x205=1` when password text nonzero; `FUN_00436360` writes `0x31` ("1") when flag zero; `E1`, `E5` | CONFIRMED | Locked/unlocked wire bodies match fresh arm. |
| `create_click_without_staged_sheet_records_noop_and_keeps_lobby` | no-art gate is shell staging (exe posts type 4/7 regardless of art) | OPEN DEVIATION | Marked OPEN: ADR-0003 staging gate; next step keep as accepted deviation or require archive. |
| `locked_row_click_without_staged_sheet_records_noop` | same shell dialog-art gate for password sheet | OPEN DEVIATION | Marked OPEN: same ADR-0003 staging gate. |
| `conference_close_holds_until_release_inside_and_release_off_cancels` | `FUN_0045f4e0` closes `0x85200003` with 100; `FUN_00433840` event2 -> vtable +0x28; `E7`, `E9` | CONFIRMED | Release-inside close and release-off cancel match. |
| `create_room_click_without_a_song_posts_the_exe_notice_and_mounts_no_sheet` | `FUN_0048fd20` scan fails -> `FUN_00478c90(1,0,0x647e58,0)` (`E3`, `E14`) | CONFIRMED | Notice bytes/refusal match. |
| `create_room_click_with_a_song_mounts_the_sheet_and_posts_no_notice` | `FUN_0048fd20` passing record -> cue1 + post `(4,7)` (`E3`) | CONFIRMED | Mount/no notice matches. |
| `room_enter_with_an_open_dialog_stays_in_the_lobby` | Enter key + dialog ownership shell; no fresh key static | OPEN DEVIATION | Existing OPEN moved above; next step key table/dialog pump static. |
| `create_room_cancel_fires_on_release_inside_not_on_press` | vtable +0x28 `0x436360` (`E16`); router event2 only (`E9`); cancel code `0x24200003` close+focus chat (`E5`) | CONFIRMED | Press holds sheet/arms face; release inside closes; matches. |
| `create_room_cancel_release_off_every_control_cancels_the_arm` | same release-inside owner arm; release off never dispatches `E9`, `E5` | CONFIRMED | Release-off cancels, no stale commit. |
| `two_record_dialog_button_holds_its_active_face_until_release_off` | dialog frame two-face active model is stand-in; release-off revert from `FUN_004f6e20`/`E8` | OPEN DEVIATION | Marked OPEN: dialog frame states stand-in (rest/active capture gap); next step per-sheet A/B capture. |
| `room_row_press_refuses_each_pinned_gate_without_entering_waiting` | `FUN_00493a50` gates: password `0x248178`, level `0x248190`, full `0x248250`, loading `+4==3` `0x248208`, PT `0x6481e8`, 7Key floor `0x248280`, unregistered `0x248330`; `E1`, `ev_ca7447f0…` | CONFIRMED | PT arm now checks the exact exe conjunction (row skill scan, song flags `&7`, `0x77ee28 <10`, `0x768b34==0`) and ignores `room.premium`; `0x77ee28` writer stays OPEN (mirror default 0). |
| `room_row_press_gate_order_is_unregistered_then_sevenkey_full_level_password` | `FUN_00493a50` order: relay then unregistered, then key-mode 0/2 gate -> 7Key level, full, loading, PT, level window, password; 5Key skips all in-gate; `E1` | CONFIRMED | Order and 5Key/one-bound edge cases match fresh decompile. |
| `room_row_press_relay_down_refuses_live_rows_before_the_song_search` | `FUN_00493a50` first arm `[0x768358]+0x10410==1 && row+0x8e==1` -> `0x244d98`; `E1`, `E14`; `FUN_004944c0` uses same relay word in quickjoin `E6` | CONFIRMED | Relay word/notice/order with song search match. |
| `started_room_row_press_has_no_local_refusal_arm` | `FUN_00493a50` has no started-room state gate; only `+0x04==3` loading; `E1` | CONFIRMED | Local refusal absent; matches (also covered in playing-test-audit-screen #63). |
| `app_wide_information_sheet_mounts_and_dismisses_without_a_cue` | `FUN_00558b10` fuse posts type-1 with no cue in two arms: its 15,000 ms arm posts `(1,0xfff,0x647cf4,0)`, and its separate 20,000 ms node gate posts `(1,0xffd,0x64d02c,0)`; pump `FUN_00476330` type 1 builds `CDInformation` `FUN_00433ba0`, writes via `+0x68` `FUN_00433f20`, shows via `+0x58` `FUN_00433c90` with no `FUN_00551870`; OK `FUN_00433f50` posts close 100, down `FUN_00433f40` empty; type 100 destroys with no cue. Fresh REA: `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`, `ev_0ad10e31635e9b4c5bcf2a591f95487a3a546d9be5b369d61318158e8daeeed9`, `ev_1ddca37ec72fe8ad64377c33146c9b25ad7bb650bc8555c63a185164cc218173`, `ev_c77c86d49ba2d264a01a274cca14811d7f344203c2c2f63fb0e27ae11e4e1cbd`, `ev_0eb0b7369b8179cc3076ccaaf1c4ad045d9f074229d49356d780e4da322797db`, `ev_7b3c63654908c008dd60dcfd9942a90f4d613208414e226f196563220c591794`, `ev_8a4161ac77f18e0ae9e6a86067cf10a882fda01e1c8299bafdfca1eedad6502f` | CONFIRMED | Test already asserts the negative invariant; fresh statics pin no cue on mount/show/dismiss. Comment updated with the fresh evidence IDs. |

## OPEN next evidence steps

1. **Channel face/body, Room trigger, and keyboard Confirm timing**
   (`face_click_*`, `channel_enter_face_enters_room…`, `tt230_face_click…`,
   `channel_confirm…`, `body_click…`, `channel_enter_at…`, `highlighted_channel…`):
   the click arm cues slot 9, updates the highlight, and sends 1004
   (`FUN_00474630`/`FUN_00475260`, `ev_b57e9b4a…`). `FUN_0055a110` 1005 case 0
   posts 4030 (`0xfbe`); the 4031 answer handler `FUN_005593b0` walks the music
   list and calls `ChangeState(2)` (Room), posting 2000 when the nickname is
   empty (fresh REA `ev_458b7f328e4937ced379173a75bed72dede27c0c01a2a1ae5440c7f3dc9e7f0c`,
   `ev_7d523b1f1414e9e3b12721feab85217d6a35469ec52a0ddf582122254b0d28c3`).
   Shell completes locally offline (`GameLoop::ingest_snapshot` drain) and
   after 2001 identity in the session. Remaining OPEN: wiring the 4030/4031
   exchange, `MenuKey` Confirm mapping, and the body-highlight split. Next
   step: pin the key-to-control table or drop the scene key arm.
2. **Shell key mapping and local screen edges** (`channel_confirm…`,
   `room_highlight_moves_with_bounds`, `room_confirm_with_a_draft…`,
   `room_enter_with_an_open_dialog…`, `result_retries…`, `waiting_backs…`):
   the 2022 result edge is pinned (`FUN_0055c660` result 0 -> `ChangeState(8)`)
   and the Room options sheet ESC close is pinned (`FUN_0043b660` -> `0x26200012`, `FUN_0043b2b0` with cue slot 2 and close event 100); the
   remaining exe key tables and Result answer edge are not statically pinned.
   Next step: key-table/Result answer static reads or ADR acceptance.
3. **Capture-pinned hover/dialog/frame presentation**
   (`room_row_panels_stay_static…` vs `room_hover_outline…`,
   `active_room_control_ignores_hover`, `two_record_dialog_button…`,
   the 4 OPEN `dialog_frame.rs` frame-state tests, `room_marks_locked_room_row`,
   `room_list_paints_rows_and_cursor`, room idle/breathing pulses): matched
   A/B captures or static paint path reads; the two panel hover tests
   contradict and must be reconciled by a stopped-state read.
4. **Shell staging/diagnostic contracts** (`empty_room_list_hides…`,
   `room_filter_tabs…`, `staged_room_control_without_a_target…`,
   `unstaged_room_controls…`, `create_click_without_staged_sheet…`,
   `locked_row_click_without_staged_sheet…`,
   `tt222_room_breathing_trail_diff`): ADR-0003/ADR staging gates or missing
   statics; next step accept ADR or replace with exe-static pins; the trail
   diff test has no assertion and should be retired or given one.
5. **Wire/model edges** (`room_exit_closes…`, `listed_rooms_keep…`,
   `quiet_server_slot_table…`, `click_selects_room_row…`): 2003/2005
   room-table writers are now fresh (`FUN_0055b710`/`FUN_0055b780`/
   `FUN_0055b9a0`); `listed_rooms_keep…` stays OPEN on the shell's
   number/title staging filter vs the exe 100-slot table + `FUN_005251b0`
   enable gate. Still read 2011 sheet URL builder `FUN_00495a30` and 2002
   filter body.
6. **One-07DA-per-visit latch** (`one_room_visit_requests…`): the fuse watcher
   scene gate is now static (`Screen::fuse_watcher_watched` skips only
   Avi/Planet/Channel and fires on all other scenes, node survives scene
   changes); the per-visit request latch remains a shell stand-in with no
   static refresh trigger (#858/#916).
7. **Tutorial/Firststep audio and exit** (`firststep_tutorial_entry_cues…`,
   `…exit_click…`, `…exit_press…`, `music_shop_return…`,
   `firststep_press_loses…`): entry selector `FUN_00430130(1)`/record map and
   exit control are admitted OPEN; next step static selectors plus N-AUDIO
   A/B / qualified capture.
8. **PT `0x77ee28` writer**: the `FUN_00493a50` PT arm and its shell inputs
   (skill scan, song chart bits, `0x768b34`) are now static; only the writer
   of `DAT_0077ee28` stays OPEN (mirror default 0, explicit
   `set_pt_access_level_word` seam). Next step: writer sweep for `0x77ee28`.

## Verification status

- Freshly verified from exe statics in this audit: all CONFIRMED rows and
  all FIXED rows above; the #1331 gates; the notice/level/family literals.
- New #1331/rework regression tests and the five fixed toggle tests run
  green in `cargo test -p o2jam-shell --lib` (`2287 passed, 0 failed, 1 ignored`).
- `cargo test -p recomp2jam --bin recomp2jam` after the second rework:
  `1020 passed; 0 failed; 12 ignored` (live channel click feedback and offline
  run_play guards included).
- OPEN rows make no exe-parity claim.
