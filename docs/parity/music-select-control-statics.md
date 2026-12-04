# Music-select control statics — sort, bulk, random

Target: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA/Ghidra 12.2; `VA = file offset + 0x400000`. No bytes or decompiled
text are reproduced here.

Fresh batch (five procedures, all resolved):
`ev_6ca02fe322254a738f5920ecdc8ee5603763e99c2487cc62ec656f28e5303a8f`.
Focused reads: sorter
`ev_fe08423a4707a375a39a15253d9c09dca0e7e1d5f7e2f4dcf1698fdec61f1444`,
CHECKALL
`ev_ab9f44149fad8cfd2f7e0475df5b8d07c333f16b5f8908644753d4b6d8fc9970`.

## Story 1 — sort buttons reorder the active row list

- The dialog arm `FUN_0043e9b0` (VA `0x43e9b0`, file `0x3e9b0`) derives
  a column index from the seven button codes `0x2720003b..0x27200041`
  and stores it in `dialog+0x1ac`. It clears the selected-row word at
  `+0x1ad`, sets `+0x18e`, then calls the sorter with argument `1`.
- `FUN_0044e4d0` (VA `0x44e4d0`, file `0x4e4d0`) toggles one byte in the
  direction table `DAT_007683b0` indexed by that column. It picks the
  result vector (`+0x680` head, `+0x684`/`+0x688` bounds) or the playlist
  vector (`+0x690`, `+0x694`/`+0x698`), with row stride `0x238`, and calls
  the column comparator. The comparators are at files `0x43c6d0`,
  `0x43cb40`, `0x43c720`, `0x43c930`, `0x43cc20`, `0x43cd00`, `0x43cda0`.
  A second press of the same column reverses that column only.

Native check: `SelectSortKey::index`, its seven per-column compares, and
`select_rows_sorted` in `crates/o2jam-shell/src/screens/side.rs` implement
the read fields and the one-direction flag. `ScreenGame::click_select_chrome`
toggles only `select_sort_descending[key]` on the press. Existing guards
`sort_*_button_selects_the_*_column`,
`repeated_sort_press_reverses_only_the_pressed_column`,
`sort_rank_button_orders_staged_rows_by_rank` and
`sort_new_button_orders_rows_by_the_exe_date_bytes` cover the mapping,
the reversal and the two data-backed comparators. **No port gap found.**

## Story 2 — CHECKALL follows the exe download flag

- Dispatch file `0x3e9b0`, case `0x27201038`, calls `FUN_0044ac50`
  (VA `0x44ac50`, file `0x4ac50`).
- The arm flips `dialog+0x1a4`. On the setting arm it walks the result
  vector at `+0x680` in `0x238`-byte rows and reads the download flag at
  row `+0x218`; only a nonzero flag gets the check word at `+0x228`.
  The clearing arm visits every row without that gate and also clears
  matching check words in the other staged vectors. It resets page
  `+0x6b4`, selected row `+0x6b0`, and the search index word, then
  refreshes the playlist count caption.
- `FUN_0044d500` (VA `0x44d500`, file `0x4d500`) is the separate REMOVEALL
  arm: it clears `+0x228` in each staged vector, rebuilds the playlist,
  and resets `+0x6b4`/`+0x6b0`. Native `RemoveAll` already matches.

Port gap found and fixed: `ScreenGame::click_select_chrome` used to extend
`select_checked` with every visible pick on CHECKALL. It now collects all
picks for the toggle decision and only the installed picks for the set
arm, leaving the clear arm unconditional. The new guard
`tier1_check_all_marks_only_installed_result_rows` marks one fixture song
uninstalled, presses through `ingest_snapshot` → `click_waiting` →
`click_select_music` → `click_select_chrome`, and asserts that song stays
unchecked while an installed song is checked. The check word has no
painter in this client; it gates the staged playlist, so the pointer
snapshot is the observable seam and the guard comment says so.

Mutation run: replacing `extend(installed_picks)` with `extend(picks)` made
the guard fail with `assertion failed: !game.select_row_is_checked(uninstalled)`
(`scripts/mutate.sh`, exit 101), then restored to a clean tree.

## Story 3 — random-mask buttons and the ALL latch

- Dispatch file `0x3e9b0`, cases `0x2720104f..0x27201052`, compute
  `pow(2, 0..3)`, XOR that bit into `dialog+0x6d`, and rebuild the random
  list through `FUN_004500d0`. `FUN_004337c0` (VA `0x4337c0`, file
  `0x337c0`) resolves a control by comparing each child's `+0xc` virtual
  method to the requested code; it is a lookup helper, not a state writer.
- `0x2720004e` walks the four difficulty buttons and keeps a separate
  latch at `dialog+0x6e` (prior pin `ev_4600c066…b08963da`, also recorded
  in `docs/parity/coverage/music-select.md`).

Native `select_random_mask_after` uses `0xf` and tests whether all four
bits are set. The four per-bit toggles match the fresh read. The ALL
decision model is **OPEN**: the prior note names a latch at `+0x6e`, while
client code derives the decision from the mask. Next evidence step: read
the `0x2720004e` block inside `FUN_0043e9b0` with a focused REA instruction
read at its switch case, then pin whether individual button presses touch
`+0x6e`. Until that read, no new ALL guard is claimed here.

## Verdicts for the integrator

- Sort family: static read confirms the existing port and guards; no code
  change.
- Bulk family: static read found the download-flag gate; port and new
  red-proved guard landed.
- Random family: four bit toggles confirmed; ALL latch model stays OPEN.
