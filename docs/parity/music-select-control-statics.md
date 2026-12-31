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
- Re-read 2027-01-01 (REA batch `ev_e8663db260fd7d73fff38951ac9cd96f4085a2c4c6ae2fdabf565f3f4f24e78e`;
  `FUN_0043c720` assembly `ev_1c5c9b6ed85c93977db4e091709f6ca3ea0f538eec28547010ef9b58fc33d046`;
  `FUN_0043ce30` assembly `ev_a643fe9b28d6b0eeab9746543cddd5709ded60ce6922f7f466b333e1e14e3214`;
  `FUN_0044e4d0` `ev_32e9eca1b8cc5a9b9cac3b41c9521cccf79cba0037bdbb84588afc8dbb75a105`):
  the TITLE/ARTIST comparators (`FUN_0043c720`/`FUN_0043c930`) compare only the
  first three signed CP949 bytes of row `+8`/`+0x10c`, then the `u16`
  difficulty at `+0x210`. ISDOWN's equal-flag arm calls the title
  comparator, which reads the title column's direction byte
  (`DAT_007683b8`), not its own. SORT_NEW's `FUN_0043ce30` reads bytes
  `+0x230`, `+0x232`, `+0x234`, then the row id. `FUN_0044e4d0` also
  returns before toggling `DAT_007683b0[column]` when the active
  vector's count is zero. The port and guards were corrected; the
  earlier "full string / +0x231" text was wrong. New guards:
  `sort_title_compares_three_bytes_then_difficulty`,
  `sort_isdown_ties_break_by_the_title_columns_direction`,
  `sort_press_on_an_empty_result_list_keeps_the_direction_flag`; the
  date guard `sort_new_button_orders_rows_by_the_exe_date_bytes` was
  re-pinned on bytes 0/2/4. Each fixed guard failed before its port
  change (title order `[2,1,0,2,1,0]` vs `[2,2,1,1,0,0]`; ISDOWN first
  title `Zeta` vs `Alpha`; date ids `202,200,201` vs `202,201,200`).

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

Re-read 2026-12-07 (ticket #1224). The whole dispatcher body was swept
instruction by instruction: procedure assembly of `FUN_0043e9b0`
`ev_45e9eb5505cfaab6a86799a1b2bca128c6747d3323e514b743a1f0eacb5d6378`,
instruction dossiers `ev_5362a3c9…9475439c`, `ev_158ef27c…bd80e5a5`,
`ev_5dbb4648…2b741c10`, `ev_62287271…15cc0571`, `ev_55bd477d…c4974ff2`,
`ev_5b064889…9489e17`, `ev_bf80aeb8…78f096ff`, `ev_31cb4dc0…dffb36ae`,
`ev_6ec902f9…ac0c16c0`, `ev_8285e1a1…d508eb5`, plus the code-immediate
search `ev_4d8af0cf…b2a7bc98`.

**Where the codes land.** The dispatcher compares the incoming control
code against two immediate ranges and two jump tables:

- Codes `0x27200003..0x27200081` are reduced by `0x27200003` and indexed
  into a byte map at VA `0x4417ec` (file `0x417ec`, `ev_dfaf7e8b…61b66669`)
  whose values select targets in the dword table at VA `0x4417b8`
  (`ev_2b91fd2b…04e0912`). `0x2720004e` is index `0x4b`, slot 7, target
  VA `0x43ff59` (file `0x3ff59`): the ALL arm, and the only code that
  reaches it.
- Codes `0x2720104f..0x27201052` are compared directly at VAs
  `0x43eac3`, `0x43eb04`, `0x43eb14`, `0x43eb24` and branch to VAs
  `0x4400d7`, `0x4401e8`,
  `0x4402f9`, `0x440409` (`ev_f63d587c…1bfa8d4`, `ev_947a9483…a4ff2b`,
  `ev_c2cbd1cc…9c235c7d`, `ev_19c8951f…5f1782`).

**State words.** The mask is the byte at `dialog+0x1b4`; the four arms
read it (`ev_8285e1a1…d508eb5`), clear a bit with an AND-NOT and set one
with an OR (VAs `0x4401a7`/`0x4401c6`, `ev_66080167…18b48b9a`,
`ev_686703dd…889883b2`), then call the random-list rebuild
`FUN_004500d0` (VA `0x4500d0`, file `0x500d0`). Each arm first writes the
pressed control's flag word at `ctrl+0x60` through `FUN_004f72b0` (VA
`0x44f72b0`, file `0x4f72b0`): flag `0` for a difficulty it turns on,
flag `1` for one it turns off. `FUN_004f72e0` (VA `0x44f72e0`) reads that
word. The per-frame sync `FUN_0044f8a0` (VA `0x44f8a0`, file `0x4f8a0`)
re-derives each difficulty flag from the mask in its random-panel branch,
so flag `0` and a set mask bit always agree.

**The ALL arm.** VA `0x43ff59`..`0x4400d6` (file `0x3ff59`..`0x400d6`)
runs in three steps:

1. Scan (VAs `0x43ff59`..`0x43ffcb`). For each difficulty code in climb
   order it resolves the control (`FUN_004337c0`) and reads the flag. A
   nonzero flag stores `1` in the latch word `dialog+0x1b8`
   (`ev_5dbb4648…2b741c10`) and the scan continues; a zero flag stores
   `0` (`ev_158ef27c…bd80e5a5`) and ends the scan (`ev_5362a3c9…9475439c`).
   The scan therefore reads "no difficulty is on"; it stops at the first
   difficulty that is on.
2. Flip (VAs `0x43ffcd`..`0x44009c`, second walk over the same four
   codes). The latch is re-read at VA `0x44001d` (`ev_62287271…15cc0571`).
   With the latch `0` the arm flips every difficulty that is on and only
   rebuilds the list for the rest; with the latch `1` it flips every
   difficulty that is off. A flip re-enters the dispatcher through the
   dialog's own virtual slot `[vt+0x28]` (VA `0x440047`,
   `ev_55bd477d…c4974ff2`); the dialog's vtable pointer is VA `0x6455f4`
   (set by the constructor at file `0x3cfa6`) and its slot `+0x28` is
   `0x43e9b0` itself (`ev_193becb4…536ca0`, `ev_e507e9a2…3f73917`), so a
   flip runs the matching difficulty arm. The rebuild for the rest is
   `FUN_004500d0` (VA `0x440097`, `ev_5b064889…9489e17`).
3. Store (VAs `0x4400a1`..`0x4400d2`). The latch keeps the inverse of the
   scan: `0` after the arm set all four, `1` after it cleared them
   (`ev_bf80aeb8…78f096ff`, `ev_31cb4dc0…dffb36ae`, `ev_6ec902f9…ac0c16c0`).
   A difficulty code the dialog does not own is skipped by both walks
   (VAs `0x43ff99`/`0x4000d`), so no control flips and the stored latch
   is the only word that moves.

Player-visible result: with any difficulty on the ALL press clears every
difficulty; with none on it lights all four. A mixed mask therefore
**clears**; it does not complete to all four.

**The `+0x630` word is not part of this arm.** A full sweep of the
dispatcher finds exactly one access to `dialog+0x630`: the OK arm's read
at VA `0x43eb72` (`ev_45e9eb55…`), which posts the notice at VA `0x6459e8`
and returns without a pick. The mask and latch words are touched only by
the four difficulty arms and by the ALL arm. `+0x630` is set to `1` by the
row-pick arm `FUN_0044e1a0` (VA `0x44e1ff`) and cleared on the tab
switches; the ALL press neither reads nor writes it.

**Contradictions corrected.** The earlier note cited the mask at
`dialog+0x6d` and an `ALL` latch at `dialog+0x6e`. Neither displacement
occurs anywhere in `FUN_0043e9b0`; the mask is the byte at `+0x1b4` and
the latch the dword at `+0x1b8`. The prior sentence is kept here as the
contradiction, not silently dropped.

Port: `SelectRandomPress` (`mask`, `latch`) plus
`select_random_press_after`, `select_random_difficulties_staged` and
`select_random_pressed_ids` in `crates/o2jam-shell/src/screens/side.rs`;
`ScreenGame::click_select_chrome` carries the pair, and
`paint_select_music_art` inks each difficulty face from the mask (the
sync's `+0x60` flag). Guards: tier 0
`select_random_all_press_pins_the_latch_and_mask_words`,
`random_all_button_sets_all_four_difficulty_bits`,
`random_all_button_clears_all_four_bits_when_they_were_set`,
`random_all_button_clears_a_mixed_mask_instead_of_completing_it`,
`random_all_button_keeps_the_mask_when_the_difficulty_controls_are_not_staged`;
tier 3
`tier3_live_music_select_random_all_latch_clears_a_mixed_mask_from_boot`.

Mutation runs (`scripts/mutate.sh`, all restored to a clean tree):

| mutation | guard | result |
|---|---|---|
| `on != scanned` -> `on == scanned` | `random_all_button_clears_a_mixed_mask_instead_of_completing_it` | FAILED, `left: 15 right: 0` (exit 101) |
| same | `tier3_live_music_select_random_all_latch_clears_a_mixed_mask_from_boot` | FAILED, `left: 15 right: 0` (exit 101) |
| `latch: !scanned` -> `latch: scanned` | `select_random_all_press_pins_the_latch_and_mask_words` | FAILED, `left: (15, true) right: (15, false)` (exit 101) |
| scan `== 0` -> `!= 0` | `random_all_button_sets_all_four_difficulty_bits` | FAILED, `left: 0 right: 15` (exit 101) |
| difficulty face filter -> never selected | tier-3 ALL leg paint assert | FAILED at the re-ink assert (exit 101) |

## Verdicts for the integrator

- Sort family: static read confirms the existing port and guards; no code
  change.
- Bulk family: static read found the download-flag gate; port and new
  red-proved guard landed.
- Random family: the four bit toggles match; the ALL arm is settled and
  ported, with the `+0x1b4`/`+0x1b8` words, the "any on clears" rule, the
  stored inverse and the missing-control skip. The random-list rebuild
  (`FUN_004500d0`) still has no local list source and stays OPEN.

## Story 4 — row child frames follow the shared row painter (2027-01-01)

Fresh REA: `FUN_0044f8a0` VA `0x44f8a0` (file `0x4f8a0`,
`ev_8c91185b6ea6ab2e6377c4e0340089a81f13b63529ecd22a7e19c155d529bb07`)
calls the result/playlist row sync `FUN_00447e70` VA `0x447e70`
(`ev_e65a5af77981453a520c4770c606e66e2857612ebed8e7f6dca2f6ea67a5f53f`);
its per-row helper `FUN_00527610` VA `0x527610` and the empty-row
clear `FUN_00527420` VA `0x527420` (`ev_8749670d…`) select one
1-based frame through `FUN_0042f870` VA `0x42f870`
(`ev_003b3df8…`). Mapping and gates are in
`docs/parity/coverage/music-select.md` § Row child sprite frames.
`FUN_0042f040` skips drawing frame 0 (`ev_ff22d71d…`).

The Rust port previously painted record 0 of every row child on every
band, never hid the playlist-only `RemoveBox`, hid the colour tag
unconditionally, and painted record 0 for `DownLoad`/`Hear`/`Info`/
`Rank`. Two new guards failed before the fix (red: checked box painted
red record 0 instead of green record 1; GOLD tag was hidden instead of
record 0; empty bands painted all record-0 icons). The fix lives in
`ScreenGame::select_row_child_hidden` and `select_sprite_frame`, shared
by both tabs; `SELECT_MUSIC_RESULT_TAB_BAKED_SPRITES` no longer hides
the row `RemoveBox`/colour tag faces. `test result_tab_leaves…` was
wrong on those two faces and was re-pinned to the exe gates.
