# Music select

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`. Target: `OTwo.exe` 7.55, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.

Static export for this lane:
`ev_4600c066d5dd6829b56da811b814b5977a2abe5db64bcaa99e9bd2a1b08963da`
(Ghidra 12.2, 11,103 functions; VA = file offset + `0x400000`, so
file `0x3e9b0` is VA `0x43e9b0`). The earlier screening export is
`ev_f10e43ea44e2f1cc0538cf10bb9fc0de7cb5c3504bf35f03e0d9a72b0e11292f`.

## Shared dispatch description

The dialog's central button arm at file `0x3e9b0` (VA `0x43e9b0`) reads
the control code from its argument. For the seven sort buttons it
writes `code + 0xd8dfffc5` (0..6) into `dialog+0x1ac`, clears the
selected-row word `+0x1ad`, sets `+0x18e` to 1, calls
`FUN_0044e4d0` with argument 1 and refreshes the active list. The call
site at file `0x3feff` pushes `1` and calls at file `0x3ff07` (REA
`ev_fad6ec6ef7bfe7dca20b61e6939318044f2d8c99dd0fa27f10541dcaa3ba0026`;
caller xref `ev_144529c1888841d8ca43d71fa9e1acdca9ca717e6360554f228041fb8a5d0244`).
`FUN_0044e4d0` (file `0x4e4d0`) toggles the direction dword
`DAT_007683b0[key]` (32-bit stride: the title comparator reads the dword
at VA `0x7683b8`, file `0x3c720`, fresh assembly
`ev_1c5c9b6ed85c93977db4e091709f6ca3ea0f538eec28547010ef9b58fc33d046`)
and quick-sorts the result vector (`dialog+0x680`
head, `+0x684`/`+0x688` range) or playlist vector (`+0x690` head,
`+0x694`/`+0x698` range), row stride `0x238`. Each comparator reads
its own direction dword, so a second press of the same column reverses
it and a press of another column does not change the first one's flag.

Our shell names the columns with `SelectSortKey`, keeps one direction
per column, and calls `select_rows_sorted` from `ScreenGame::select_rows`.
Rows stay in catalog order until a sort button is pressed, matching the
exe's ctor (no sort call at open). No decompiled code is reproduced here.

## Static rows

Every row cites this lane's export `ev_4600c066…b08963da` unless it
names a different evidence id. A row marked `OPEN reason:` in its
evidence cell is specced but cannot be raised to `pinned` yet; the
next evidence step is named in that cell.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| `0x2720003B` COLOR orders the label column | file `0x3e9b0` case; `FUN_0043c6d0` orders `entry+4` | `SelectMusicSong::label` | `pinned` | `ev_4600c066…`; guard `sort_color_button_selects_the_label_column` |
| `0x2720003C` DIFF orders difficulty then level | file `0x3e9b0` case; `FUN_0043cb40` orders `+0x210` then `+0x212` | row slot, `chart_level(slot)` | `pinned` | `ev_4600c066…`; guard `sort_diff_button_selects_the_difficulty_column` |
| `0x2720003D` TITLE orders by the first three signed title bytes then difficulty | file `0x3e9b0` case; `FUN_0043c720` compares three `MOVSX` bytes at `+8`; equal prefixes fall to the `u16` at `+0x210` | `song.title_prefix`, row slot | `pinned` | `ev_e8663db2…` (comparators), `ev_1c5c9b6e…` (title assembly); guards `sort_title_button_selects_the_title_column`, `sort_title_compares_three_bytes_then_difficulty`, `repeated_sort_press_reverses_only_the_pressed_column` |
| `0x2720003E` ARTIST orders by the first three signed artist bytes then difficulty | file `0x3e9b0` case; `FUN_0043c930` compares three `MOVSX` bytes at `+0x10c`, then the `u16` at `+0x210` | `song.artist_prefix`, row slot | `pinned` | `ev_e8663db2…`; guards `sort_artist_button_selects_the_artist_column` |
| `0x2720003F` DIFF_LEVEL orders level then difficulty | file `0x3e9b0` case; `FUN_0043cc20` orders `+0x212` then `+0x210` | `chart_level(slot)`, row slot | `pinned` | `ev_4600c066…`; guard `sort_diff_level_button_selects_the_chart_level_column` |
| `0x27200040` ISDOWN orders download flag then title | file `0x3e9b0` case; `FUN_0043cd00` orders `+0x218` then calls `FUN_0043c720`, which reads the title column's own direction byte `+2` (`DAT_007683b8`), not the ISDOWN byte | `song.installed`, `song.title_prefix`, row slot, title direction | `pinned` | `ev_32e9eca1…`, `ev_e8663db2…`; guards `sort_isdown_button_selects_the_downloaded_column`, `sort_isdown_ties_break_by_the_title_columns_direction` |
| `0x27200041` RANK orders the rank word | file `0x3e9b0` case 6; `FUN_004441f0` file `0x441f0` writes row `+0x21c`; `FUN_0043cda0` file `0x3cda0` compares it, direction `DAT_007683c8` | rank byte per song/difficulty from the result grade (`FUN_004c4dd0`, file `0xc4dd0`) | `pinned` | `ev_7080f79e…`; guard `sort_rank_button_orders_staged_rows_by_rank` (run: rank read zeroed → first id `200` instead of `201`, mutate exit 101). |
| `0x27200035` SORT_NEW rebuilds the result rows by newest date | file `0x3e9b0` case; `FUN_004441f0` file `0x441f0` copies catalog `+0x164` to row `+0x230`; `FUN_00454d40` file `0x454d40` applies `FUN_0043ce30` (`+0x230`, `+0x232`, `+0x234`, id) | six date bytes; `FUN_0043ce00` maps zero to `0x1ff` | `pinned` | `ev_a643fe9b…`; guards `sort_new_button_orders_rows_by_the_exe_date_bytes`, `sort_new_button_orders_zero_dates_by_row_id` (red: byte 1 used for byte 4 → `202,200,201` instead of `202,201,200`). Live byte source OPEN: the shipped trailer is dead (`docs/ojnlist-trailer.md`); next step is a qualified frame with nonzero dates. |
| `0x27201038` CHECKALL flips all check flags | file `0x3e9b0` case → `FUN_0044ac50` file `0x44ac50`; toggles its own latch `dialog+0x1a4` and `row+0x228` (set arm skips rows whose `+0x218` flag is zero; no installed row resets the latch) | `+0x1a4`, `+0x218`, `+0x228`, stride `0x238` | `pinned` | fresh batch `ev_0dad7f5fda115589d1c621feb31e865f6f5809121ae2c061b9209355e7d2c1aa`; guards `check_all_button_marks_every_result_row`, `check_all_button_clears_the_second_time`, `tier1_check_all_marks_only_installed_result_rows` |
| `0x2720003A` REMOVEALL clears checks and rebuilds the playlist | file `0x3e9b0` case → `FUN_0044d500` file `0x44d500`; resets page `+0x6b4` and row `+0x6b0` | `row+0x228`, `dialog+0x694`, `+0x6b4`, `+0x6b0` | `pinned` | `ev_4600c066…`; guard `remove_all_button_clears_checks_and_the_staged_playlist` |
| `0x2720004E` RANDOM1_ALL clears every difficulty when one is on, sets all four when none is, and stores the inverted scan | file `0x3e9b0` jump table byte map VA `0x4417ec` index `0x4b` -> slot 7 -> VA `0x43ff59` (file `0x3ff59`)..`0x4400d6`; latch dword `+0x1b8` | `dialog+0x1b4` byte mask, difficulty flag `+0x60` via `FUN_004f72e0`; flips re-enter `FUN_0043e9b0` through vtable slot `+0x28` | `pinned` | `ev_45e9eb55…b5d6378`; guards `select_random_all_press_pins_the_latch_and_mask_words`, `random_all_button_sets_all_four_difficulty_bits`, `random_all_button_clears_a_mixed_mask_instead_of_completing_it`, `random_all_button_keeps_the_mask_when_the_difficulty_controls_are_not_staged`, tier 3 `tier3_live_music_select_random_all_latch_clears_a_mixed_mask_from_boot` |
| `0x2720104F` RANDOM1_EASY toggles mask bit `0x01` | file `0x3e9b0` case uses `pow(2,0)` then `FUN_004500d0` | `dialog+0x1b4 & 1` | `pinned` | `ev_4600c066…`; guard `random_easy_button_toggles_only_bit_zero` |
| `0x27201050` RANDOM1_INTERMEDIATE toggles mask bit `0x02` | file `0x3e9b0` case uses `pow(2,1)` then `FUN_004500d0` | `dialog+0x1b4 & 2` | `pinned` | `ev_4600c066…`; guard `random_intermediate_button_toggles_only_bit_one` |
| `0x27201051` RANDOM1_HIGH toggles mask bit `0x04` | file `0x3e9b0` case uses `pow(2,2)` then `FUN_004500d0` | `dialog+0x1b4 & 4` | `pinned` | `ev_4600c066…`; guard `random_high_button_toggles_only_bit_two` |
| `0x27201052` RANDOM1_HIGHEST toggles mask bit `0x08` | file `0x3e9b0` case uses `pow(2,3)` then `FUN_004500d0` | `dialog+0x1b4 & 8` | `pinned` | `ev_4600c066…`; guard `random_highest_button_toggles_only_bit_three` |
| `0x2720B082` SERACH_NEW copies group-1 rows into the playlist | file `0x441560` switches to `0x2760002f`, then `FUN_004515a0` file `0x4515a0` walks `dialog+0x644` and copies rows whose catalog word `+0x148` is 1 | `DAT_0077952c` catalog vector, stride `0x1b4`; table-1 group from `FUN_00479f90` file `0x79f90` | `pinned` | `ev_7080f79e…`; guard `new_special_button_copies_group_one_rows_into_the_playlist` (run: `SELECT_NEW_GROUP` changed to 2 → 21 picks instead of 24, mutate exit 101). |
| `0x2720B083` SERACH_SPECIAL1 copies rows with the pinned artist | file `0x4415ea` passes code minus `0x2720b083`, then `FUN_00451c80` file `0x451c80` compares `row+0x10c` with the CP949 string at VA `0x645a3c` | `row+0x10c`, VA `0x645a3c` | `pinned` | `ev_5ca0e876…`; guard `special1_button_copies_only_rows_with_the_exe_artist_name` |

## Row child sprite frames

The 10 `EXTEND` rows carry cloned child image controls. The shared
exe row painter `FUN_00527610` (VA `0x527610`, file `0x527610`,
`ev_8749670dc7ce46433cf735b11b2dff959a99d34da0bb58bc567627c0aa4ec9c8`)
sets one 1-based frame through `FUN_0042f870` (`ev_003b3df8…`) per
child; `FUN_00527420` (file `0x527420`) clears every child on an empty
band:

| child | body | frame / gate |
|---|---|---|
| 0 | `SelectMusic_CheckBox.ojs` | result tab only; hidden when `+0x218` is zero; frame 2 checked (`+0x228`), 3 unchecked |
| 1 | `SelectMusic_RemoveBox.ojs` | playlist tab only; frame 3 |
| 2 | `MShop_MMY_Color.ojs` | frame = row `+4` label bucket (1..5); 0 hides |
| 3 | `SelectMusic_Diff.ojs` | frame = difficulty `+0x210` + 1 |
| 7 | `SelectMusic_DownLoad.ojs` | frame 3 while `+0x218` is zero, else hidden |
| 8/9 | `SelectMusic_Hear/Info.ojs` | frame 3 on every live row |
| 10 | `SelectMusic_Rank.ojs` | frame = rank `+0x21c`, or 9 when zero |

Frame numbers are 1-based (`FUN_0042f870` stores them; the draw takes
`frame - 1`), and frame 0 skips the draw (`FUN_0042f040` guard,
`ev_ff22d71d…`). Result and playlist rows share the routine through
`FUN_0044f8a0` (`ev_8c91185b…`) -> `FUN_00447e70` (`ev_e65a5af7…`).
Guards `select_row_checkbox_frames_follow_checked_tab_and_empty_band`
and `select_row_icon_frames_follow_label_difficulty_download_and_rank`.
The earlier OPEN `result_tab_leaves_baked_header_and_row_tags_visible`
asserted the blank row CheckBox frame and a hidden colour tag; it is
re-pinned as `result_tab_hides_baked_header_sort_and_removeall_faces`
and keeps only the top-level baked header/sort/remove faces hidden.

Shared follow-up (not a one-off): the exe image control paints one
view frame (`FUN_0042f040` -> `FUN_0042fff0` -> `FUN_0041df80`), never
every record of one sprite; Rust callers still passing `|_| None` to
`paint_scene_figures_selected` and hitting `paint_placed_figure`'s
single-placement stack path deserve the same per-caller audit.

## Caption and pager strings (fresh REA)

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| Dialog captions are the Korean rdata formats: search `검색결과 (%d곡)` (VA `0x645ab8`), picked `선곡결과 (%d곡)` (VA `0x645aa8`), pager `%3d/%3d` (VA `0x645aa0`); status banners are `%s 검색 결과입니다.` (`0x645a50`), `%s -> %s 검색 결과입니다.` (`0x645a64`), `%s -> %s-> %s 검색 결과입니다.` (`0x645a80`), with filter names from the `0x645524`/`0x6455a0`/`0x6455bc` pointer tables | `FUN_00447e70` file `0x47e70`, `FUN_00447050` file `0x47050`, `FUN_00447730` file `0x47730` | format VAs `0x645aa0`..`0x645ab8`, pointer tables `0x645524`/`0x6455a0`/`0x6455bc` | `ported` | `ev_4541e85029772c697cada8eedcd0e4efcf29459a236cd03bd77ed7053b6b8aa2`, `ev_282cae2f7a98d7f3f14387907ec94de4a3b9449665d9a308ea1bd45a2b16e85a`, `ev_84cfab6e127c8d22c2fec2ec266691e8d509563d852d9cce3d3aed9c580bd530`; guards `select_pager_caption_uses_ten_rows_per_page`, `select_captions_count_rows_and_pages`, `select_status_line_names_the_all_filter_path`, `select_genre_filters_name_the_reference_columns`; `docs/parity/audit-waiting-extra.md` |

## Shared notes

The four difficulty buttons and the `STEP1_*` filter buttons share
rects. The exe's mode switch (files `0x4f9a7`/`0x4fdc0`) makes one
panel live; our `click_select_chrome` drops random actions unless
`select_mode == Random` and `click_select_filter` drops filter actions
on that panel. Each random guard presses RANDOMSELECT before the
difficulty button. The random list that `FUN_004500d0` rebuilds has no
source in this client; only the mask bits above are pinned.

The special-button contradiction is recorded in `docs/select-chrome.md`
§Contradiction. Both codes are live immediates in file `0x3e9b0`
(evidence `ev_45e9eb55…`). The screening's "opens the new/special row
set" summary does not match the arms: they switch to the result tab
and append rows to the playlist. The `NEW` arm's predicate is the
`OJNList.dat` table-1 group word at catalog `+0x148` (Ghidra
`record[0x52]`), not the row check flag at `+0x228`; the earlier
"no consumer" survey of that word is recorded as a contradiction in
`docs/file-formats/ojn.md`.

## Live-path note

Every guard above enters through `ScreenGame::ingest_snapshot` on the
Waiting board, then `click_waiting` → `click_select_music` →
`click_select_chrome`, and reads the staged `.bnd` placement of the
named control. The fixture rects are synthetic so CI needs no game
data; the ids and hit tests are the production ones. A separate
installed-data guard, `select_chrome_inventory_covers_every_bound_control`,
checks that all 134 declared controls resolve to a family.
