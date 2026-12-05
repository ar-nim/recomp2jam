# Waiting

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| seat grid: 8 seats (production `WAITING_SEATS`, used by `waiting_seats()`) | `crates/o2jam-shell/src/screens/paint/waiting.rs` | `WAITING_SEATS` | `pinned` | shell constant |
| seat stride 0x2190 and per-seat ready byte at slot base +0x32 (`0x77eec2` = `0x77ee90 + 0x32`) | `file 0xb5560` → `FUN_004b5560` | loops 8 seats at stride `0x2190`, reads `(&DAT_0077eec2)[seat*0x2190]` | `pinned` | `ev_6fe8f4b1c5131cf580ce19801c7b0c21d3cdbe608cb883a59e0172fdab033683` |
| START condition: master only, all occupied peer seats ready; non-masters never start | `file 0xb237d`/`0xb5560` (cited in shell) | master flag, seat ready bytes | `ported` | shell `can_start_game` |

| seat rows `0x16015022`/`24`/`25`/`27`/`28`/`29`: the second Waiting dispatch converts the code to a seat index by subtracting `0x16015022`; the first copies at most 20 bytes of that seat's name, refuses an empty row or the local player's name, and feeds the whisper compose path; an unoccupied seat never yields a target | `FUN_004b7c60` file `0xb7c60`; `FUN_004b8b90` file `0xb8b90` | code range `0x16015022..0x1601502a` inclusive at the low end, seat stride `0x2190`, name cap `0x14`, `DAT_0077cd30` gate | `pinned` | `ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559`, `ev_777e2cb5655febab071cf74da248ce221d2bbb9dcb33ff77c10ad309596dea05`; `waiting_extend3_names_seat_two`, `waiting_extend4_names_seat_three`, `waiting_extend6_names_seat_five`, `waiting_extend7_names_seat_six`, `waiting_extend8_names_seat_seven`, `waiting_seat_press_from_snapshot_stages_the_row_owner_as_whisper_target`, `tier1_extend1_click_names_the_guest_seat_zero_whisper_target`; full read in `docs/parity/waiting-interaction-statics.md` |
| chat scroll `0x1602102A`: notify `0x13`/`0x14` on the staged `LIST_SWAIT_CHAT 0x1680002B` parent adds a row delta to the cursor field `+0x6a48` of each `0x6a5c`-stride row, clamped by the viewport (`-0x66`) | `FUN_004b9a10`/`FUN_004b9a60` files `0xb9a10`/`0xb9a60`; row store `FUN_0050fcc0` file `0x10fcc0` | parent code, list lookup, notify `0x13`/`0x14`, stride `0x6a5c`, field `0x6a48`, lower bound `0x66` | `pinned` | `ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559`, `ev_ef0333c3955679df7c8ecda51d69be0746b54757cb7a2da50b1c0579a8633135`; `waiting_chat_scroll_up_needs_the_waiting_parent_and_list`, `waiting_chat_scroll_down_needs_the_waiting_parent_and_list`, `tier1_waiting_chat_scroll_arrows_move_the_painted_rows` |
| map arrows `0x1620000C`/`0x1620000D`: master-only calls to `FUN_004bb570` with `-1`/`+1`, then sound `6` | `FUN_004b81e0` VA `0x4b81e0`, file `0xb81e0` | master byte `DAT_0077cd30`, `FUN_00556680(0)` idle gate, step `-1`/`+1`, sound `0x6` | `pinned` | `ev_777e2cb5655febab071cf74da248ce221d2bbb9dcb33ff77c10ad309596dea05`; `tier1_map_arrows_step_the_room_word_only_for_the_master`, `master_map_arrow_click_cycles_the_room_word_and_queues_4002` |
| speed arrows `0x16200064`/`0x16200065`: LEFT decrements only while speed nonzero, RIGHT increments only below `0xb`; both mirror the result and rebuild the LEVEL caption, with no wire send | `FUN_004ac280` VA `0x4ac280`/file `0xac280` -> `FUN_004b81e0` VA `0x4b81e0`/file `0xb81e0` -> `FUN_004b7c60` VA `0x4b7c60`/file `0xb7c60` | speed globals `0x779808`/`0x7789e9`, level factor `0x7789e7 * 0xc`, AX branch `speed + 0x25` under `0x7789d8 & 0xf0000000`, ceiling `0xb`; no 4000 | `pinned` | `ev_737b6e4c2d6067d1abe4ae15e2d3347d618c87b04460e314ffd8ad498bce2f48`, `ev_28ffe9c826537bd74ee0f71323ee210cc92bb526e7356e3912d33cb371cd353e`; `tier3_live_waiting_speed_left_mirrors_and_repaints_the_lower_step_from_boot`, `tier3_live_waiting_speed_right_stays_at_the_eleven_ceiling_from_boot`; `docs/parity/waiting-second-wave-guards.md` |
| first skill ring `0x16200050`/`0x16200051`: selection at control `+0x35c` walks a `0xc`-stride owned vector from `0x779610` to `0x779614`; LEFT wraps to the last item, RIGHT wraps to zero, with no wire send | `FUN_004bb760` VA `0x4bb760`/file `0xbb760`; dispatch `FUN_004b81e0` VA `0x4b81e0`/file `0xb81e0` | count `(end - base) / 0xc`, item id word `+4`, count halfword `+8`, ring control `0x16500058`, count caption `0x1640005e`, readiness gates `+0xda` and `0x778a5c` zero | `pinned` | `ev_737b6e4c2d6067d1abe4ae15e2d3347d618c87b04460e314ffd8ad498bce2f48`; `tier3_live_waiting_first_skill_arrows_wrap_the_staged_ring_from_boot`; `docs/parity/waiting-second-wave-guards.md` |
| 4039 wire body carries percentage then member: the handler reads two single bytes and posts UI event `(0x12, 0xfc7, percentage, member)`; it reads no seat record and sends no wire | `file 0x159a10` → `FUN_00559a10` (VA `0x559a10`) | byte reader `0x555d20`, stack bytes `-1`/`-2`, event words `0x12`/`0xfc7` | `pinned` | `ev_58562cec6d68d9a07fd394b63c833306c550677be0a60ec4a1941e56cf533402`, `ev_2ba02070b7e0b800b7a3c871a4635d2070f1644552c27b363848b5a02608d85b`; `download_progress_changed_reads_percentage_then_member` |
| 4039 Waiting arm stores the percentage at control `+0xa4` of `0x16015022 + member`; neither mode's `0xfc5`/4037 arm writes that word | `file 0xb6620` → `FUN_004b6620` (VA `0x4b6620`, both dispatchers' fallback); contrast `file 0x159990` → `FUN_00559990` | seat control base `0x16015022`, control field `+0xa4`, seat music field `+0x217c`, no wire send | `specced` | `ev_64f4bb2ef1f4db8a3552d467eddf2cd1e7204626137829143abed7d935f47fe4`, `ev_9c0b353bd86ac3bf0cf133a1b231b27f6f03b97f4cf6e2fbc4d2944297cea864`, `ev_69f2a8b7074edde1823f5d65a16672fdda5c1f8c4caaf3eed59509c342de9eff`; `docs/parity/waiting-4039-statics.md` |
| #773 mirror rule: staged 4039 percentage clears on a non-Downloading 4037 state, opening the START gate from the same seat state (client-side rule, not an exe-static clear) | `crates/recomp2jam/src/session.rs:4346`/`crates/o2jam-shell/src/screens/game/mod.rs:3840` | `set_member_download_progress`, `set_member_music_state`, `start_gate_verdict` | `pinned` | `ev_58562cec6d68d9a07fd394b63c833306c550677be0a60ec4a1941e56cf533402`; `ready_state_clears_the_seats_download_progress_and_opens_start`, `live_waiting_ready_answer_clears_the_4039_progress_and_opens_start`; `docs/parity/waiting-4039-statics.md` |

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves only when its control code appears in a staged placement with `rect.w > 0 && rect.h > 0`; otherwise it needs an OPEN row below with a reason and a next evidence step. Generated by `scripts/gen-paint-census-open.py`; do not edit the tables by hand.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `DAILOG_SELECTMUSIC` | 31 | 30 | 1 |
| `STATE_WAITING` | 68 | 68 | 0 |

### OPEN paint ids

| id | block | reason |
|---|---|---|
| `IDC_DIALOG_SELECTMUSIC` | `DAILOG_SELECTMUSIC` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |

First unresolved id per block with OPEN ids:
- `DAILOG_SELECTMUSIC`: `IDC_DIALOG_SELECTMUSIC` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
