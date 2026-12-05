# Waiting interaction statics — seat, chat scroll and map arrows

Version pin: `OTwo.exe` 5,029,888 bytes, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4d2e9dd1def72c823b`.
Ghidra 12.2, `VA = file offset + 0x400000`. Fresh decompile batches:

- `ev_777e2cb5655febab071cf74da248ce221d2bbb9dcb33ff77c10ad309596dea05`
  — `FUN_004b7c60`, `FUN_004b8b90`, `FUN_004b81e0`, `FUN_0048bcf0`,
  `FUN_004bb760`.
- `ev_ef0333c3955679df7c8ecda51d69be0746b54757cb7a2da50b1c0579a8633135`
  — `FUN_004b9a10`, `FUN_004b9a60`, `FUN_0050fcc0`.

This lane ports no new arm logic. It pins three inventory-NONE rows against
those reads and fixes one inclusive-bound defect the guards exposed.

## Seat rows `0x16015022..0x16015029`

`FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`, batch above) accepts a control
code strictly above `0x16015021` and strictly below `0x1601502a`, so all eight
`EXTEND1..EXTEND8` codes answer, including the first one. On an accepted code
the arm calls the shared control lookup, takes at most `0x14` bytes of the
row's name, and treats an empty name or one equal to the global name at
`DAT_0077cd05` as no target; a non-empty, non-self name is copied into the
whisper-compose structure and passed to `FUN_00457bc0`.

`FUN_004b8b90` (VA `0x4b8b90`, file `0xb8b90`) is the second seat arm. It
requires the master byte `DAT_0077cd30` to be nonzero and `FUN_00556680(0)` to
return zero. It subtracts `0x16015022` from the code (the literal
`0xe9feafde` is the wrapped negation of that base), so `EXTEND1` names slot 0.
It rejects a seat equal to the local member index `DAT_0077cd04`, then reads
the occupied/name words at `slot * 0x2190` from the `DAT_00780fc1` record and
names or refuses a whisper target by the two notice arms.

Our `waiting_seat_index` used `code > WAITING_SEAT_FIRST_CODE`, which dropped
slot 0. A guest whose local seat is elsewhere could not whisper a peer in the
first row. The lower bound is now inclusive; `WAITING_SEAT_CODE_END` remains
exclusive (`0x1601502a`) and the name cap stays `0x14`. Guard
`tier1_extend1_click_names_the_guest_seat_zero_whisper_target` drives a staged
`EXTEND1` rect through `InputSnapshot`, so it names the live caller chain and
fails when the lower bound is restored. The existing `waiting_extend3..8`
guards pin the upper part of the range.

## Chat scroll `0x1602102A`

`FUN_004b9a10` (VA `0x4b9a10`, file `0xb9a10`) fires only when the parent code
is `0x1602102a` and the notify word is `0x13`; `FUN_004b9a60` (VA `0x4b9a60`,
file `0xb9a60`) uses notify `0x14`. Both first require the list lookup at
`0x1680002b` to hit. `FUN_0050fcc0` (VA `0x50fcc0`, file `0x10fcc0`) adds the
notify delta to the field at `row * 0x6a5c + 0x6a48`, then clamps against the
neighbour fields at `+0x6a44`/`+0x6a4c`, the viewport floor `-0x66`, zero, and
the control's `+0xbc` extent.

Our `WAITING_CHAT_UP/DOWN_NOTIFY` constants and `chat_scroll_top` carry those
numbers. Guard `tier1_waiting_chat_scroll_arrows_move_the_painted_rows` stages
the parent, list and both arrow rects, pushes eight distinct rows, clicks DOWN
then UP, and compares the painted list region. It fails when a notify word is
changed or when the upper arrow no longer moves the viewport.

## Map arrows `0x1620000C`/`0x1620000D`

`FUN_004b81e0` (VA `0x4b81e0`, file `0xb81e0`) calls `FUN_004bb570(-1)` for
`MAPLEFT` and `FUN_004bb570(1)` for `MAPRIGHT`, each followed by sound
`FUN_00551870(6, 0)`. Both cycle arms sit behind the master byte
`DAT_0077cd30` and the `FUN_00556680(0)` idle check. The step helpers and the
four skipped stage words are already pinned in `docs/parity/coverage/waiting.md`
(`ev_c9d69d84…`, `ev_df240aa2…`).

Guard `tier1_map_arrows_step_the_room_word_only_for_the_master` stages both
arrows plus `TEXT_SWAIT_MAPNAME`, checks the painted caption moves on LEFT and
returns on RIGHT for a master, then checks a guest click leaves both the room
word and the caption unchanged. Removing the role filter makes it fail.

## Red proof (run, not reasoned)

Each `scripts/mutate.sh` mutation touched one production occurrence, failed an
assertion under `scripts/t.sh`, and was restored with a clean tree. No SKIP
line appeared in any run.

| guard | mutation | failing assertion |
|---|---|---|
| `tier1_extend1_click_names_the_guest_seat_zero_whisper_target` | seat range start moved to `WAITING_SEAT_FIRST_CODE + 1` | `left: None / right: Some((0, "SeatZero"))` |
| `tier1_waiting_chat_scroll_arrows_move_the_painted_rows` | `ChatScroll::Down => (current + 1).min(limit)` to `ChatScroll::Down => current` | DOWN top `left: 0 / right: 1` |
| `tier1_map_arrows_step_the_room_word_only_for_the_master` | drop the `is_room_master` filter on `map_step` | guest arena `left: Some(6) / right: Some(7)` |

All three mutants exited 101 (`MUTATION RED`), then `RESTORE`/`TOUCH`/`REBUILD`
and `TREE CLEAN` completed.
