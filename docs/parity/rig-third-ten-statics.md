# Third ten re-scoped rig stories: static reads

Backlog row 3, rows 21–30 of `docs/parity/rig-rescope.md`, in file order.
Method: `docs/parity-method.md`. Oracle: OTwo.exe 7.55, 5,029,888 B,
SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
File offset = VA − `0x400000`. REA 6.10.1 / Ghidra 12.2 exports:
`~/scratch/re/rig-ports3/functions` (`ev_e3aa69e05623114c3229d03b26134d2324aeff23984e4fa63235ed52accffb55`)
and `~/scratch/re/rig-ports3/handlers` (`ev_4c775f79adb049622c94702ffbe5734cecdc97257a7df5d3b06089ab252e71d3`).
The format-string bytes were read under `ev_1bb5ef1a427e1f05152897afc81d4c27f7cd14d2f6abbfaebb53ab9ba2b7189e`.
No exe capture, real server or raw pixel compare was used; frames are a
regression net only.

## Read ledger

| row / story | exe read, in our words | evidence | port / guard | status |
|---|---|---|---|---|
| 21 / #928 | `FUN_0055d820` file `0x55d820`: byte 0 is the departing seat; its occupancy byte in the `DAT_00778a16` array is cleared. Byte 1 is compared with the local id `DAT_0077cd04` for the `+0x30` master marker; the tail sends `0xbbf` (3007). No readiness byte is read. | handler export `ev_4c775f79…` | `apply_user_left` already calls `clear_waiting_member_seat` then `promote_waiting_master`; new guard `a_promoted_master_leaves_the_departed_seat_empty_in_the_music_select_frame` | port + guard |
| 22 / #929 | `FUN_004ae350` file `0xae350` tests local master word `DAT_0077cd30`, not readiness. Its master arm enables `START 0x16202012`; the other arm enables `READY 0x16202013`. `FUN_004b4a00`/`FUN_004b4d30` files `0xb4a00`/`0xb4d30` carry the two arms. | batch `ev_e3aa69e0…` | new guard `the_promoted_master_inks_start_not_ready` | port + guard |
| 23 / #930 | Same two arms: master enables six arrows `0x16200050..55` and clears three covers `0x1650005b..5d`; guest sets cover frame 1 (or frames 2/0 when a skill is selected, whose source is still OPEN). | batch `ev_e3aa69e0…`, skill batch `ev_b401b64b…` | new guard `a_promoted_master_leaves_no_gray_skill_cover` | port + guard; skill-selected frames OPEN |
| 24 / #931 | `FUN_004bb6c0` file `0xbb6c0` appends only when `LIST_SWAIT_CHAT 0x1680002b` exists, via `FUN_00510730`. `FUN_004af3f0`/`FUN_004b59f0` files `0xaf3f0`/`0xb59f0` format seat `+ 0x2190` with the format at VA `0x649944`; resolved callers are the 3004 join dispatch (`FUN_004ab330`/`FUN_004b0a50`), not 3007. | batch `ev_e3aa69e0…`, bytes `ev_1bb5ef1a…`, callers `ev_ba324ce1…` / `ev_db1dacd4…` | `push_waiting_join_notice` on the 3004 path; new guard `five_joined_seats_ink_the_exe_notice_line` | port + guard; proposed `...five_leave_notices` name retired |
| 25 / #932 | `FUN_004b4a00` enables `MUSELECT 0x16200003` and clears covers `0x1650001d..1f`; `FUN_004b4d30` disables the button and sets cover frame 1. | batch `ev_e3aa69e0…`, dossier `ev_83d715f1…` | new guard `a_master_sees_the_song_button_not_the_bpm_cover` | port + guard |
| 26 / #933 | `FUN_004ae350` arms speed arrows `0x16200064/65` in the quiesced member-role branches; `FUN_004ad350` file `0xad350` mounts the Random effect bodies on the two spriteless effect rects. | batch `ev_e3aa69e0…`, applier `ev_2cb3a3c4…` | new guard `a_promoted_master_inks_bright_random_arrows` | port + guard; animation OPEN |
| 27 / #935 | `FUN_004bcaa0` file `0xbcaa0` sets `CHCATEGORY 0x16500049` to `DAT_0076fc38 + 1`. | `ev_6b57088a…` | already pinned: `the_picked_planet_family_inks_only_its_waiting_category_plate` | recorded, mutation proved |
| 28 / #884 | Declared paint ids must resolve to staged rects or a named OPEN reason; no new exe function is cited by the row. | `docs/parity/coverage/*.md` | already pinned: `paint_declared_ids_are_staged_or_documented_open` | recorded, mutation proved |
| 29 / #1202 | The gate's `PAIRS` table names seven states; `write_shots`/`capture_all` must emit a same-scenario native companion for each. | `scripts/check-scene-parity.py`, `docs/parity/scene-pairs.md` | new guard `has_native_companion` | port + guard |
| 30 / #672 | `FUN_005411a0` file `0x1411a0` writes the 4018 words at `+0x2142/44/46/48`, `+0x214c`, `+0x2158`, `+0x2160/64/66/68`, `+0x20/24/2c`, `+0x2128`; it never writes `+0x30`. `FUN_005400b0` file `0x5400b0` writes that marker from the announced master head byte. | batch `ev_e3aa69e0…`; prior `ev_4024211d…`, `ev_927ebe5e…` | already pinned: `result_music_pane_uses_staged_opi_not_the_walked_ojn_cover`, `both_result_rows_use_the_pinned_4018_fields`, `result_rows_read_the_two_staged_4018_member_records` | recorded, mutation proved |

## Gates read the exe's condition

The 3007 gate is **presence/announced id**, not readiness. Byte 0 chooses the
seat to clear; byte 1 chooses the master by equality with the local id; the
extended snapshot's occupancy byte only initialises a seat. The new guards
stage an unready peer, promote it by byte 1, and assert that START, arrows and
the song rect follow the announced master. A readiness-based port would pick
READY, covers and BPM here.

Row 24 needed a correction. The PNG bytes at VA `0x649944` decode (CP949) as
`[%s] %s님이 들어왔습니다.` — an **entered** notice. Both formatters' resolved
callers are 3004 join dispatch cases `0xbbc`; the 3007 case calls
`FUN_004ad940` and appends no formatter. The row label "five leave notices"
is therefore contradicted by the exe; the port emits five join notices from
the 3004 path and keeps the contradiction recorded instead of silently
renaming it as exe behavior.

## Mutations, one per row

All commands ran from this worktree with `scripts/mutate.sh`; each restored
with `git checkout`, touched and rebuilt, and left `TREE CLEAN` (empty
`git status --porcelain`). Exit 101 is the intended red.

| row | mutation (`--from` → `--to`) | observed |
|---|---|---|
| 21 | `room.clear_member(member_id)` → `room.clear_member(member_id.wrapping_add(1))` | `GUARD FAILED AS INTENDED: ...a_promoted_master_leaves_the_departed_seat_empty_in_the_music_select_frame`; `MUTATION EXIT: 101` |
| 22 | `if is_room_master` → `if !is_room_master` in `waiting_confirm_control_id` | `assertion left == right failed; left: 0, right: 255`; `GUARD FAILED AS INTENDED: ...the_promoted_master_inks_start_not_ready`; exit 101 |
| 23 | guest cover record `1` → `2` | `assertion failed: guest cover takes record 1; left: 0, right: 16711935`; `GUARD FAILED AS INTENDED: ...a_promoted_master_leaves_no_gray_skill_cover`; exit 101 |
| 24 | `님이 들어왔습니다.` → `님이 나갔습니다.` | `left: "p5님이 나갔습니다.", right: "p5님이 들어왔습니다."`; `GUARD FAILED AS INTENDED: ...five_joined_seats_ink_the_exe_notice_line`; exit 101 |
| 25 | `"IDC_BUTTON_SWAIT_MUSELECT" => is_room_master` → `=> !is_room_master` | `GUARD FAILED AS INTENDED: ...a_master_sees_the_song_button_not_the_bpm_cover`; exit 101 |
| 26 | `"IDC_BUTTON_SWAIT_SPEED_LEFT"` → `"...LEFTX"` in `WAITING_SPEED_ARROW_IDS` | `assertion failed; left: 16711935, right: 255`; `GUARD FAILED AS INTENDED: ...a_promoted_master_inks_bright_random_arrows`; exit 101 |
| 27 | `family.record()` → `0` for the category plate | `left: 16711680, right: 255`; `GUARD FAILED AS INTENDED: ...the_picked_planet_family_inks_only_its_waiting_category_plate`; exit 101 |
| 28 | `block: Some("STATE_MUSICSHOP")` → `"STATE_MUSICSHOPX"` in `STAGE_TABLE` | `GUARD FAILED AS INTENDED: paint_declared_ids_are_staged_or_documented_open`; exit 101 |
| 29 | `shop-cart-native` → `shop-cart-native-mutant` in the shot walk | `GUARD FAILED AS INTENDED: shots::tests::has_native_companion`; exit 101 |
| 30 | `room_master: entry.member_id == room_master` → `false` | `GUARD FAILED AS INTENDED: ...both_result_rows_use_the_pinned_4018_fields`; exit 101 |

The first row-25 mutation attempt (changing the baked-rest clip lookup) stayed
green, so it was rejected. The guard was strengthened with the role-arm
assertions, and the role-arm mutation above then went red. A green mutation
is never reported as proof.

## Gate metric, regression net only

Measured with `scripts/check-scene-parity.py::structural` through `load_ssim`
(grayscale, Gaussian blur 2); no raw SSIM and no `-subimage-search`. Shots
came from this checkout's `recomp2jam shots` walk into
`~/scratch/rig-ports3-shots`; exe frames from `~/scratch/paired-shots-v3/states`.

| state | structural | exe frame | our native frame |
|---|---:|---|---|
| planet | 0.9976 | `~/scratch/paired-shots-v3/states/planet/exe.png` | `~/scratch/rig-ports3-shots/planet-native.png` |
| channel | 0.9913 | `~/scratch/paired-shots-v3/states/channel/exe.png` | `~/scratch/rig-ports3-shots/channel-native.png` |
| musicshop | 0.9906 | `~/scratch/paired-shots-v3/states/musicshop/exe.png` | `~/scratch/rig-ports3-shots/musicshop-native.png` |
| myroom | 0.9911 | `~/scratch/paired-shots-v3/states/myroom/exe.png` | `~/scratch/rig-ports3-shots/myroom-native.png` |
| music-select | 0.9905 | `~/scratch/paired-shots-v3/states/music-select/exe.png` | `~/scratch/rig-ports3-shots/musicselect-native.png` |
| waiting-master | 0.9905 | `~/scratch/paired-shots-v3/states/waiting-master/exe.png` | `~/scratch/rig-ports3-shots/waiting-master-native.png` |
| itemshop-cart | 0.9921 | `~/scratch/paired-shots-v3/states/itemshop-cart/exe.png` | `~/scratch/rig-ports3-shots/shop-cart-native.png` |

All seven remain at or above the 0.99 bar. These numbers say the port did
not move a pinned scene; they do not select any behavior.

## What stays OPEN

- Row 24: the 3007 → formatter edge remains `goal_status: unknown`
  (`ev_656aa94b…`). The join-notice text, seat stride and list gate are
  pinned; the exact leave-notice claim in the rescope row is contradicted by
  the resolved 3004 callers.
- Row 23: the guest's skill-selected cover frames 2 (first two) and 0
  (third) have no pinned source for the owned-item selection; only the
  master clear and the guest no-skill frame 1 are staged.
- Row 26: the named-arena effect-card click animation and its frame source
  stay OPEN; the quiesced arena-0 border is pinned.
- Row 30: no peer Result frame was captured here; the peer row's paint is
  guarded through the 4018 field map, not a pixel pair.
- Room remains outside `PAIRS` (0.9831 at base). No scene repair was
  attempted in this lane.
