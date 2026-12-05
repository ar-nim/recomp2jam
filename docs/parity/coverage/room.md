# Room

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| Room next-up well `0x13400042` prints `table[level]` for level < 99 and its own past-table literal; the experience field is a different well | `FUN_00491af0` file `0x91af0` | level word `0x77cd20`, 99-entry table `0x24776c`, format `0x648140` | `pinned` | `ev_50cbe6c76f66b702c0fec0f80bf5e422bc5fff2e832c78104e49fa26afcbb6d8`; `room_next_up_prints_the_exe_level_threshold_not_the_experience` |
| Room rank well `0x13400036` prints a padded `%d위` for a web word in 1..=300000 and the `준비중...` literal otherwise | `FUN_00491af0` file `0x91af0` | rank word `0x768b78`, 11-cell pad, suffix file `0x64815c`, fallback `0x648154` | `pinned` | `ev_71c5651f10a0fbf6807c11b8659b67b03122ef4c45465b1f15fbd7f57b3933b5`; `ev_8a1f3071ab4cee507480f1764c9c0dc5070ca0f91da14fafd0c4be0a8e58c905`; `room_rank_caption_uses_the_exe_window_and_suffix` |
| Room control dispatch: row panels `0x1301201b`..`0x13012020` (6 rows) enter Waiting on a single press when no modal is active, the room list is non-empty, the row gate returns >=0, and join mode is idle (`in_ECX[0x1d]==0`); posts opcode `0xbba` | `file 0x8fd20` → `FUN_0048fd20` | row id range, `in_ECX[0x1d]`, `DAT_0077cd05` strlen, `FUN_00493a50` | `pinned` | `ev_fc7dd4fc3ac17e12299fa43eb2d28e933ac98856ee57f7a13f2caf9d51e083e1` |
| Room friend-list sheet constructs `CWebFriendCtrl`: control `0x13500047`, rect left `-7`/right `+7`, `gamefine_main.asp?USER_INDEX_ID=` URL with `GiftOn=F/T`, `0x1028`-byte object, dword slots `0x407`/`0x408`/`0x409` = `1,0,0`, two zeroed 2 KiB buffers, null second host string; middle URL literal at VA `0x7689c3` stays OPEN | `FUN_0057f5f0` VA `0x57f5f0` / file `0x17f5f0`; caller `FUN_00495710` file `0x95710` | control code, rect edges at file `0x957a0`/`0x957b5`, URL files `0x248398`/`0x24837c`/`0x248388`, gift stride `0x24`, alloc `0x1028`, dword `7`/`0x207` buffers | `pinned` | `ev_b62e2c0bd60eb1f26551babcc1bd555d6c574f70a13eacb2eeceec6a471ac059`; `ev_758b093e1a5b9c7d29c41f388efc4623326395e928ab9ea6020f5b1ea729c16d`; `room_friend_construction_matches_the_exe_builder_shape`. OPEN live: #405 |
| One row body gets an armed frame from the room record; other panels are reset, so the transient outline has an exe row source but no pinned wire trigger for the empty-list frame | `FUN_004925a0`/`FUN_00495a80` files `0x4925a0`/`0x495a80` | row control `0x1301201b + i`, record byte at `0xb4` stride, frame `param + 1` | `specced` | `ev_71c5651f10a0fbf6807c11b8659b67b03122ef4c45465b1f15fbd7f57b3933b5`; NEXT: a populated-row capture naming the writer trigger |
| Room entry creates and focuses the chat edit; the caret has a blink phase (a pinned frame can catch it off) | `FUN_0048ef00` file `0x48ef00` | edit control `0x13300015`, rect +`0x32`, focus call | `specced` | `ev_71c5651f10a0fbf6807c11b8659b67b03122ef4c45465b1f15fbd7f57b3933b5`; NEXT: pin the blink cadence from the edit control |
| row-press gate: refuses join for unregistered song, 7Key level-4 gate, full room, loading game-info, PT shortfall, level window, passworded room; started-room popup absent in this function | `file 0x93a50` → `FUN_00493a50` | row record + player record, `0x778950`, level bytes, `0x77cd20`, `0x77ee28`, `0x768b34` | `specced` | `ev_92af29edd8615724d9797629142e7e4d7219fdf74459ae3b7cd4b52c6c3bf924` |

| Room pager `0x1320000C`/`0x1320000D`: the exe steps the `+0x70` row start by six, clamps to `0..list_count-1`, then repaints at most six row panels from that start; sound helper `(6,0)` runs first; no opcode | `FUN_0048fd20` VA `0x4901e6`/`0x490244` files `0x901e6`/`0x90244`; repaint `FUN_00492300` VA `0x492300` file `0x92300` | page word `+0x70`, count `DAT_0076fc98`, six-panel loop, family `+0x60`, record stride `0xb4` | `pinned` | `ev_0ce554a28692bb15abe0c900ceac0e631eb73cdb4f9857e75f294b3bb16fa37d`; `ev_9d0a831dea6433a27cc297187dd285ae0b59c026dd576f493d32b0e9ccb43ca3`; `room_pager_steps_six_rows_and_clamps_at_the_last_start`, `tier3_live_room_pager_clicks_step_six_rows_and_repaint_from_boot` |
| CREATE `0x13200007`: the exe gates on no modal, scans room records at stride `0x1b4`, and mounts a local sheet (or a local refusal notice when a flagged record exists); no opcode is posted by the press | `FUN_0048fd20` VA `0x48fdd7` file `0x8fdd7` | gate `FUN_00556680`, count from `DAT_00779530 - DAT_0077952c`, flag `8`, mask `DAT_00680724`, literal VA `0x647e58` file `0x247e58` | `pinned` | `ev_0ce554a28692bb15abe0c900ceac0e631eb73cdb4f9857e75f294b3bb16fa37d`; `tier3_live_room_create_click_mounts_the_create_sheet_from_boot` |
| chat scroll `0x13021016`: notify `0x13`/`0x14` on the staged `LIST_SROOM_CHAT 0x13800014` parent steps the same row-store cursor as Waiting, only when the room list lookup hits | `FUN_00490690`/`FUN_004906f0` files `0x90690`/`0x906f0`; row store `FUN_0050fcc0` file `0x10fcc0` | parent code, list lookup, notify `0x13`/`0x14`, stride `0x6a5c`, field `0x6a48`, lower bound `0x66` | `pinned` | `ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559`; `room_chat_scroll_up_needs_the_room_parent_and_list`, `room_chat_scroll_down_needs_the_room_parent_and_list`, `room_chat_arrow_press_steps_the_staged_list_viewport`, `tier3_live_room_chat_scroll_click_moves_the_staged_list_from_boot` |
| `0x2A200004`/`0x2A200005` CHANGETITLE OK/CANCEL: OK checks field cap `+200`, rejects empty/repeated/all-space titles and a rejected word lookup before posting the event with message word `0xf`; CANCEL only closes the sheet | `FUN_00459750` file `0x59750` | title edit bytes, field `+0x28c`, cap 200, space count, word scan; UI event word `0xf` | `pinned` | `ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559`; `change_title_ok_accepts_only_a_new_nonempty_title`, `change_title_cancel_has_no_accept_arm`. OPEN-live: no qualified sheet mount (ADR-0012); next step is one CHANGETITLE capture before wiring the wire body |
| `0x2E200005`/`0x2E200006` CHANGENICKNAME OK/CANCEL: OK rejects bytes `' " &`, requires ASCII letters/digits or Hangul pairs, checks field cap `+200`, rejects a repeated name and a rejected availability lookup; CANCEL only closes | `FUN_0045bd50` file `0x5bd50` | forbidden byte literal, `IsDBCSLeadByte`, Hangul byte ranges, field `+0xe2`, word scans | `pinned` | `ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559`; `change_nickname_ok_gates_bytes_and_character_class`, `change_nickname_cancel_has_no_accept_arm`. OPEN-live: no qualified sheet mount (ADR-0012); next step is one CHANGENICKNAME capture before wiring the wire body |

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves only when its control code appears in a staged placement with `rect.w > 0 && rect.h > 0`; otherwise it needs an OPEN row below with a reason and a next evidence step. Generated by `scripts/gen-paint-census-open.py`; do not edit the tables by hand.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `DIALOG_CREATEROOM` | 2 | 1 | 1 |
| `DIALOG_INPUTPASSWORD` | 3 | 2 | 1 |
| `STATE_ROOM` | 38 | 38 | 0 |

### OPEN paint ids

| id | block | reason |
|---|---|---|
| `IDC_DIALOG_CROOM` | `DIALOG_CREATEROOM` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_PASSWORD` | `DIALOG_INPUTPASSWORD` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |

First unresolved id per block with OPEN ids:
- `DIALOG_CREATEROOM`: `IDC_DIALOG_CROOM` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_INPUTPASSWORD`: `IDC_DIALOG_PASSWORD` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
