# Interaction gap inventory — live-input status by scene

Ticket #916, method item 4. This is an audit of **interactive control ids**, not a new census and not a modifier of any issue body. The oracle is the decompiled 7.55 exe; a guard name is accepted only when it exists in `crates/` or `scripts/` (grep verified below). The inventory was authored without new guards; the Music Select conversions below were added later by the `music-select-live-guards` lane, with the red proofs in `docs/parity/music-select-live-input-statics.md`.

Version pin: `OTwo.exe` == `AngelO2Jam.exe`, 5,029,888 bytes, SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4d2e9dd1def72c823b`. `Interface1.opi` SHA-256 `d66541198965d622ff0177b306d916885ae4d64ae07b2c2264fcbdd850d50584`.

## Sources and evidence

- `docs/parity/census.md`: 1,302 ids, 619 interactive across 19 states; the 10 scenes below carry 438 interactive ids. Interactive kinds are `BUTTON`, `BUTTON2`, `EDIT`, `SCROLL`, `LIST`, `STATE`.
- `docs/pins/control-census.md`: 619 mapped exe arms, REA batch `ev_94195cbe4f9aa01e8a801c95f5838aa9050e6461fea99f897359994a83cd2c4e`. The `exe arm` column below is its dispatch file offset and first handler VA; `VA = file offset + 0x400000`.
- `docs/pins/control-screening.md`: static verdicts (`DEAD`, `RANGE`, `ELSEWHERE`, `UNPORTED`, `PORTED`) from full decompile export `ev_f10e43ea44e2f1cc0538cf10bb9fc0de7cb5c3504bf35f03e0d9a72b0e11292f`. A `DEAD` verdict means no hit area even when the ControlList declares the id.
- `docs/interaction-census.md`: per-state behavior pin and status cells; `docs/live-path-reachability.md`: tier ladder. Tier 2 is a scripted gateway round trip; Tier 3 is a headless live-path walk. Tier 0/1 are seam helpers.
- `crates/o2jam-file/src/control.rs`: rect pairing by `(code & 0xFFF) - 1`, zero rect on a miss (exe `0x548640`, `ev_3a869bb7…`). ControlList data stays local under `install-root/`; this doc stores no archive bytes.

## Classification

- **LIVE** — the state checklist marks the row `VERIFIED` and names a tier-2 or tier-3 guard that exists in source. The guard name is quoted.
- **SEAM** — only a tier-0 or tier-1 guard exists for the row. A seam cannot certify player-visible input.
- **NONE** — no existing guard names the row. Phrases such as "Tier 3 click leg" in an `OPEN` cell are next steps, not guards; a name that grep cannot find is not a guard either.

The `basis` column keeps the original status and the static screening verdict. `REFUTED` rows are declared-but-never-staged controls; they are listed for completeness and stay `NONE`. All eight `STATE_*` container self rows of these scenes are listed because the census calls them interactive; screening marks them `DEAD` (zero low word, no hit area). The pin also screens three container selfs outside these scenes (`IDC_STATE_AVI` `0x18000000`, `IDC_STATE_PAYMENT` `0x1D000000`, `IDC_STATE_PAYMENT2` `0x1E000000`); they carry the same corrected basis. A `DEAD` container row that cites a tier-0 guard is `SEAM` with basis `VERIFIED · DEAD`: that guard pins the non-interactive verdict (the row takes no rect and stages no placement), not a click leg.

## Conflicts kept open

- The bare `STATE_CHANNEL` block (`0x12011007`–`0x12011010`, `0x12200002`–`0x12200006`, `0x1220001B`–`0x1220001D`) is `DEAD` in `docs/pins/control-screening.md`: no bind, zero rect, no dispatch arm. `docs/interaction-census.md` nevertheless lists row panels and a pager with a Tier 3 guard on three of those ids. The exe has no bind for this state (`docs/channel-fill.md`; state-open VA `0x48a060` / file `0x8a060`); the contradiction is not silently resolved. Next evidence step: one stopped-state hit-test read of a row code over the staged board.
- The container self rows' `DEAD` basis is **corrected; no verdict moved**. The pin used to give all 11 of them one basis: "state-open gate file `0x148a134` drops zero `0xff0000` codes". That number is the gate's VA with a stray leading `1`. The gate is real at VA `0x48a134` (file `0x8a134`): `AND EDX,0xff0000`, inside the state-open stager `FUN_0048a060` (VA `0x48a060`, file `0x8a060`; ev_7654802812c1c2d160b47c49ce5f5858334b8c8947d54277e319b1dd910aa512, ev_0ea9e0d0d2b876b42aff9edbd4cc7091bfa92264961720626a3afe9e35a8c051). Its entry loop builds a control only when `entry.code & 0xff0000` is non-zero (ev_9f7cb4e7ab4530941f7d770154016bc5eb16c0f24da10325f8a283abd56b6246), so a state-letter code with a zero middle byte is never constructed. The earlier refutation reproduces only because it read the number as a file offset and raised it by the base: VA `0x548134` (file `0x148134`) sits in the bind rect reader `FUN_00547db0`, which carries no `0xff0000` test at that site (ev_e4cab7add14be6f969aa4f4b64ae86591b663d1845996c72edc9cb2251f82242, ev_bf4af342fabc28c253a59a2999dd22ae6abd48840e6b63350f3b4f44fc26f029) — and that reader is the stager's own bind loader (its asserts name `.\Input\InputManager.cpp`). The second leg is unchanged: the rect getter `FUN_00548640` (VA `0x548640`) computes the ordinal as the unsigned `(code & 0xfff) - 1`, so a zero low word wraps past the rect count and stores the all-zero rect (ev_e4eb219fe49b1def739ff39888407ce7fb65bdac5b5d551cdf2503faa1f1c431), and the constructor `FUN_0048a620` calls it (ev_b5609e002f75d2deda74c437fd12a665b73ace11f4b1866f50300c165bb214cc). Third leg, per row: no instruction in `.text` carries that row's own code. The pin rows now name the corrected site and each row's search id; `docs/parity/pool-singles-statics.md` § 1 holds the full record and the per-code ids. The same pass fixed the same mis-typed offset in the 18 `STATE_CHANNEL` rows and the 37 lanking rows of the pin.
- `docs/interaction-census.md` names five guards with no `fn` definition in `crates/` or `scripts/`: `item_shop_go_myroom_leaves_without_an_exit_send`, `myroom_back_sends_one_empty_5007_and_goshop_sends_nothing`, `shop_unwired_browse_chrome_lands_nowhere`. Three are named next steps; two appear only in the `CERTIFYING_GUARDS` allowlist in `scripts/check-guard-evidence.sh`. All five are disqualified and never used as proof here.

## Sharpened blockers

Two Music Select rows stay `NONE`, and neither is blocked on more decompiled
code.

### `0x81200002` `IDC_BUTTON_MUSICINFO_CANCEL`

- Arm read: `FUN_0045d6b0` (VA `0x45d6b0`, file `0x5d6b0`) compares the control
  word with `0x81200002` and, on a match, posts the close event `(100, 0)`
  through `FUN_00478c90`. It plays no cue, unlike the SkillInfo OK arm
  (`FUN_0045b280`) which calls `FUN_00551870(1, 0)` first;
  ev_479431affc4e76afd95da025e7fde1d1f8286906e625f314fb4733069fd8c3a3.
- The literal occurs once in the image, at VA `0x45d6c2` (file offset 382,658),
  inside that arm: a complete search of all 5,251,072 eligible initialized
  bytes; ev_7676f61a1e5c94e50b82b64efc43a43e1491682ec65054cf37a35cf5f2345a38.
- No resolved caller: `FUN_0045d6b0` has zero incoming call references
  (ev_d06c98c9c9b1f70d1f519942e2131bdc7b6a3b48265102ad39e8924aeb1b7fef), so
  the sheet dispatches it indirectly and its host is not pinned statically.
- The shipped bind does give the id a hit area: the staged `Dialog_MusicInfo.bnd`
  inks `0x81200002` (guard `music_info_sheet_stages_inking_rects_from_its_bind`;
  this lane added the code to that guard's list).
- Blocker: the `DIALOG_MUSICINFO` mount, not the arm. `docs/music-info-sheet.md`
  records `N-MOUNT`: no client input path posts message type `0x17`. Porting the
  arm alone would add a `sheet_controls::music_info` dispatch with no non-test
  caller, which `scripts/reachability-audit.py` reports as a new orphan.
  Next evidence step: pin one qualified 7.55 frame with `DIALOG_MUSICINFO` open
  (messenger pop-up action 05), name the host state and its friend record, wire
  that press to a type-`0x17` mount, then press the staged CANCEL rect and
  require the close event with no cue.

### `0x81200014` `IDC_BUTTON_MUSICINFO_QUESTION`

- No code reads it: a complete dword search for `0x81200014` over all
  5,251,072 eligible initialized bytes returns zero matches
  (ev_547a370fa50ef6db6142512cd0ee7b72b3d34c176564457947dd64233dc164f4). This
  confirms the earlier literal search `ev_02bea8bd…` independently.
- The bind still gives it a rect (guard above, same code list), so a player can
  click the cell; the exe does nothing and the client does nothing, so no
  divergence exists today.
- Blocker: none on the exe side — the id is inert by construction. It stays
  `NONE` until the CANCEL mount exists; the guard then rides in that dispatch as
  one assertion (`action_for(0x81200014)` is `None`). Next evidence step: none on
  the exe side; the row depends on the `0x81200002` mount above.

## Planet — 11 interactive ids (LIVE 5 · SEAM 6 · NONE 0)

| id | control | exe arm | class | guard | basis |
|---|---|---|---|---|---|
| `0x19000000` | `IDC_STATE_PLANET` | none · UNKNOWN | **SEAM** | T0 `state_container_self_rows_take_no_rect_beside_their_sibling_buttons` | VERIFIED · DEAD · stager gate VA 0x48a134 (file 0x8a134) plus rect getter VA 0x548640; no `0x19000000` literal in .text (ev_3750854c…) |
| `0x1920000D` | `IDC_BUTTON_SPLANET_PROMOTION_LEFT` | FUN_0048e000 (0x08e000) (file) → VA FUN_0048e4b0 (0x0048e4b0) | **SEAM** | T0 `planet_promo_cells_answer_clicks_at_their_staged_rects` | OPEN · HANDLED |
| `0x1920000E` | `IDC_BUTTON_SPLANET_PROMOTION_RIGHT` | FUN_0048e000 (0x08e000) (file) → VA FUN_0048e4b0 (0x0048e4b0) | **SEAM** | T0 `planet_promo_cells_answer_clicks_at_their_staged_rects` | OPEN · HANDLED |
| `0x19200010` | `IDC_BUTTON_SPLANET_EXIT` | FUN_0048e000 (0x08e000) (file) → VA FUN_00551870 (0x00551870) | **LIVE** | T3 `live_planet_options_and_exit_clicks_open_their_dialogs_from_boot`, T0 `planet_dialog_receives_board_messages_before_the_global_listener` | VERIFIED · HANDLED |
| `0x19200011` | `IDC_BUTTON_SPLANET_OPTION` | FUN_0048e000 (0x08e000) (file) → VA FUN_00431e80 (0x00431e80) | **LIVE** | T3 `live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane`, T3 `live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane` | VERIFIED · HANDLED |
| `0x19201002` | `IDC_BUTTON_SPLANET_HARD` | FUN_0048e280 (0x08e280) (file) → VA FUN_004f7a10 (0x004f7a10) | **LIVE** | T3 `live_planet_emblem_clicks_from_boot_open_the_channel_dialog`, T0 `planet_button_constructor_installs_ccbtnplanet_vftable_and_755_defaults` | VERIFIED · HANDLED |
| `0x19201003` | `IDC_BUTTON_SPLANET_NORMAL` | FUN_0048e280 (0x08e280) (file) → VA FUN_004f7a10 (0x004f7a10) | **LIVE** | T3 `live_planet_emblem_clicks_from_boot_open_the_channel_dialog`, T0 `planet_button_constructor_installs_ccbtnplanet_vftable_and_755_defaults` | VERIFIED · HANDLED |
| `0x19201004` | `IDC_BUTTON_SPLANET_EASY` | FUN_0048e280 (0x08e280) (file) → VA FUN_004f7a10 (0x004f7a10) | **LIVE** | T3 `live_planet_emblem_clicks_from_boot_open_the_channel_dialog`, T0 `planet_button_constructor_installs_ccbtnplanet_vftable_and_755_defaults` | VERIFIED · HANDLED |
| `0x19201005` | `IDC_BUTTON_SPLANET_FREE` | FUN_0048e280 (0x08e280) (file) → VA FUN_004f7a10 (0x004f7a10) | **SEAM** | T0 `planet_side_and_tutorial_clicks_land_nowhere` | PARITY · HANDLED |
| `0x19201006` | `IDC_BUTTON_SPLANET_DRUM` | FUN_0048e280 (0x08e280) (file) → VA FUN_004f7a10 (0x004f7a10) | **SEAM** | T0 `planet_side_and_tutorial_clicks_land_nowhere` | PARITY · HANDLED |
| `0x1920C00F` | `IDC_BUTTON_SPLANET_PROMOTION_PLAYSTOP` | FUN_0048e000 (0x08e000) (file) → inline | **SEAM** | T0 `promo_stop_click_swaps_the_playstop_face_both_ways` | OPEN · HANDLED |

## Channel — 35 interactive ids (LIVE 15 · SEAM 12 · NONE 8)

| id | control | exe arm | class | guard | basis |
|---|---|---|---|---|---|
| `0x12000000` | `IDC_STATE_CHANNEL` | none · UNKNOWN | **NONE** | — | OPEN · DEAD · stager gate VA 0x48a134 (file 0x8a134) plus rect getter VA 0x548640; no `0x12000000` literal in .text (ev_6fca6cae…) |
| `0x12011007` | `IDC_BUTTON_SCHANNEL_EXBUTTON1` | none · UNKNOWN | **LIVE** | T3 `live_channel_dialog_row_x_and_scroll_clicks_answer_from_boot` | VERIFIED · DEAD |
| `0x12011008` | `IDC_BUTTON_SCHANNEL_EXBUTTON2` | none · UNKNOWN | **SEAM** | T0 `face_click_enters_the_highlighted_channel` | OPEN · DEAD |
| `0x12011009` | `IDC_BUTTON_SCHANNEL_EXBUTTON3` | none · UNKNOWN | **SEAM** | T0 `face_click_enters_the_highlighted_channel` | OPEN · DEAD |
| `0x1201100A` | `IDC_BUTTON_SCHANNEL_EXBUTTON4` | none · UNKNOWN | **SEAM** | T0 `face_click_enters_the_highlighted_channel` | OPEN · DEAD |
| `0x1201100B` | `IDC_BUTTON_SCHANNEL_EXBUTTON5` | none · UNKNOWN | **SEAM** | T0 `face_click_enters_the_highlighted_channel` | OPEN · DEAD |
| `0x1201100C` | `IDC_BUTTON_SCHANNEL_EXBUTTON6` | none · UNKNOWN | **SEAM** | T0 `face_click_enters_the_highlighted_channel` | OPEN · DEAD |
| `0x1201100D` | `IDC_BUTTON_SCHANNEL_EXBUTTON7` | none · UNKNOWN | **SEAM** | T0 `face_click_enters_the_highlighted_channel` | OPEN · DEAD |
| `0x1201100E` | `IDC_BUTTON_SCHANNEL_EXBUTTON8` | none · UNKNOWN | **SEAM** | T0 `face_click_enters_the_highlighted_channel` | OPEN · DEAD |
| `0x1201100F` | `IDC_BUTTON_SCHANNEL_EXBUTTON9` | none · UNKNOWN | **SEAM** | T0 `face_click_enters_the_highlighted_channel` | OPEN · DEAD |
| `0x12011010` | `IDC_BUTTON_SCHANNEL_EXBUTTON10` | none · UNKNOWN | **SEAM** | T0 `face_click_enters_the_highlighted_channel` | OPEN · DEAD |
| `0x12200002` | `IDC_BUTTON_SCHANNEL_BACK` | none · UNKNOWN | **SEAM** | T0 `channel_back_closes_to_the_planet_board` | OPEN · DEAD |
| `0x12200003` | `IDC_BUTTON_SCHANNEL_RANK` | none · UNKNOWN | **SEAM** | T0 `channel_click_maps_through_viewport` | OPEN · DEAD |
| `0x12200004` | `IDC_BUTTON_SCHANNEL_CONTESTRANK` | none · UNKNOWN | **SEAM** | T0 `channel_click_maps_through_viewport` | OPEN · DEAD |
| `0x12200005` | `IDC_BUTTON_SCHANNEL_LEFT` | none · UNKNOWN | **LIVE** | T3 `live_channel_dialog_row_x_and_scroll_clicks_answer_from_boot`, T0 `channel_hosted_dialog_receives_dispatch_before_the_global_listener` | VERIFIED · DEAD |
| `0x12200006` | `IDC_BUTTON_SCHANNEL_RIGHT` | none · UNKNOWN | **LIVE** | T3 `live_channel_dialog_row_x_and_scroll_clicks_answer_from_boot`, T0 `channel_hosted_dialog_receives_dispatch_before_the_global_listener` | VERIFIED · DEAD |
| `0x1220001B` | `IDC_BUTTON_SCHANNEL_CHOBO` | none · UNKNOWN | **NONE** | — | OPEN · DEAD |
| `0x1220001C` | `IDC_BUTTON_SCHANNEL_JUNGSU` | none · UNKNOWN | **NONE** | — | OPEN · DEAD |
| `0x1220001D` | `IDC_BUTTON_SCHANNEL_GOSU` | none · UNKNOWN | **NONE** | — | OPEN · DEAD |
| `0x8C01A003` | `IDC_BUTTON_CHANNEL_INFO_EXTEND1` | FUN_00474570 (0x074570) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_channel_extend1_row_0_sends_the_exe_channel_login_from_boot` | VERIFIED · PORTED |
| `0x8C01A004` | `IDC_BUTTON_CHANNEL_INFO_EXTEND2` | FUN_00474570 (0x074570) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_channel_extend2_row_1_sends_the_exe_channel_login_from_boot` | VERIFIED · PORTED |
| `0x8C01A005` | `IDC_BUTTON_CHANNEL_INFO_EXTEND3` | FUN_00474570 (0x074570) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_channel_extend3_row_2_sends_the_exe_channel_login_from_boot` | VERIFIED · PORTED |
| `0x8C01A006` | `IDC_BUTTON_CHANNEL_INFO_EXTEND4` | FUN_00474570 (0x074570) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_channel_extend4_row_3_sends_the_exe_channel_login_from_boot` | VERIFIED · PORTED |
| `0x8C02100C` | `IDC_SCROLL_CHANNEL_INFO` | FUN_004749a0/004749f0 (0x749a0/0x749f0) (file) → inline | **LIVE** | T3 `tier3_live_channel_bar_drag_absolute_sets_the_list_top_from_boot` | VERIFIED · ELSEWHERE |
| `0x8C200002` | `IDC_BUTTON_CHANNEL_INFO_CLOSE` | FUN_00474800 (0x74800) (file) → inline | **LIVE** | T3 `tier3_live_channel_x_close_answers_only_inside_the_bnd_close_rect_from_boot` | VERIFIED · ELSEWHERE |
| `0x8C20000D` | `IDC_BUTTON_CHANNEL_SCROLLUP` | none · UNKNOWN | **NONE** | — | OPEN · DEAD |
| `0x8C20000E` | `IDC_BUTTON_CHANNEL_SCROLLDOWN` | none · UNKNOWN | **NONE** | — | OPEN · DEAD |
| `0x8C20000F` | `IDC_BUTTON_CHANNEL_SCROLLBAR` | none · UNKNOWN | **NONE** | — | OPEN · DEAD |
| `0x8C200010` | `IDC_BUTTON_CHANNEL_SCROLLRANGE` | none · UNKNOWN | **NONE** | — | OPEN · DEAD |
| `0x8C20001B` | `IDC_BUTTON_CHANNEL_INFO_EXIT` | FUN_00474800 (0x74800) (file) → inline | **LIVE** | T3 `tier3_live_channel_info_exit_opens_the_quit_confirm_from_boot` | VERIFIED · ELSEWHERE |
| `0x8C201011` | `IDC_BUTTON_CHANNEL_INFO_HARD` | FUN_00474630 (0x74630) (file) → FUN_0058c6c0 (0x18c6c0) (file) | **LIVE** | T3 `tier3_live_channel_hard_press_stages_host_zero_and_the_low_port_from_boot` | VERIFIED · PORTED |
| `0x8C201012` | `IDC_BUTTON_CHANNEL_INFO_NORMAL` | FUN_00474630 (0x74630) (file) → inline | **LIVE** | T3 `tier3_live_channel_normal_press_stages_host_one_and_the_high_port_from_boot` | VERIFIED · HANDLED |
| `0x8C201013` | `IDC_BUTTON_CHANNEL_INFO_EASY` | FUN_00474630 (0x74630) (file) → inline | **LIVE** | T3 `tier3_live_channel_easy_press_stages_host_one_and_the_low_port_from_boot` | VERIFIED · HANDLED |
| `0x8C201014` | `IDC_BUTTON_CHANNEL_INFO_FREE` | FUN_00474630 (0x74630) (file) → inline | **LIVE** | T3 `tier3_live_channel_free_press_stages_host_two_and_the_high_port_from_boot` | VERIFIED · HANDLED |
| `0x8C201015` | `IDC_BUTTON_CHANNEL_INFO_DRUM` | FUN_00474630 (0x74630) (file) → VA FUN_0058c6c0 (0x0058c6c0) | **LIVE** | T3 `tier3_live_channel_drum_press_stages_host_two_and_the_low_port_from_boot` | VERIFIED · HANDLED |

## Music Select — 105 interactive ids (LIVE 13 · SEAM 90 · NONE 2)

| id | control | exe arm | class | guard | basis |
|---|---|---|---|---|---|
| `0x27017004` | `IDC_BUTTON_DSMUSIC_EXTEND1` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_music_select_row_pick_commits_the_song_from_boot`, T0 `click_staged_select_row_commits_song_and_queues_4000` | VERIFIED · HANDLED |
| `0x27017005` | `IDC_BUTTON_DSMUSIC_EXTEND2` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_music_select_row_pick_commits_the_song_from_boot`, T0 `click_staged_select_row_commits_song_and_queues_4000` | VERIFIED · HANDLED |
| `0x27017006` | `IDC_BUTTON_DSMUSIC_EXTEND3` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_music_select_row_pick_commits_the_song_from_boot`, T0 `click_staged_select_row_commits_song_and_queues_4000` | VERIFIED · PORTED |
| `0x27017007` | `IDC_BUTTON_DSMUSIC_EXTEND4` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_music_select_row_pick_commits_the_song_from_boot`, T0 `click_staged_select_row_commits_song_and_queues_4000` | VERIFIED · PORTED |
| `0x27017008` | `IDC_BUTTON_DSMUSIC_EXTEND5` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_music_select_row_pick_commits_the_song_from_boot`, T0 `click_staged_select_row_commits_song_and_queues_4000` | VERIFIED · PORTED |
| `0x27017009` | `IDC_BUTTON_DSMUSIC_EXTEND6` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_music_select_row_pick_commits_the_song_from_boot`, T0 `click_staged_select_row_commits_song_and_queues_4000` | VERIFIED · PORTED |
| `0x2701700A` | `IDC_BUTTON_DSMUSIC_EXTEND7` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_music_select_row_pick_commits_the_song_from_boot`, T0 `click_staged_select_row_commits_song_and_queues_4000` | VERIFIED · PORTED |
| `0x2701700B` | `IDC_BUTTON_DSMUSIC_EXTEND8` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_music_select_row_pick_commits_the_song_from_boot`, T0 `click_staged_select_row_commits_song_and_queues_4000` | VERIFIED · PORTED |
| `0x2701700C` | `IDC_BUTTON_DSMUSIC_EXTEND9` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_music_select_row_pick_commits_the_song_from_boot`, T0 `click_staged_select_row_commits_song_and_queues_4000` | VERIFIED · PORTED |
| `0x2701700D` | `IDC_BUTTON_DSMUSIC_EXTEND10` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_005488f0 (0x005488f0) | **LIVE** | T3 `tier3_live_music_select_row_pick_commits_the_song_from_boot`, T0 `click_staged_select_row_commits_song_and_queues_4000` | VERIFIED · PORTED |
| `0x27200002` | `IDC_BUTTON_DSMUSIC_OK` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00452bd0 (0x00452bd0) | **LIVE** | T3 `tier3_live_music_select_ok_sends_the_staged_4000_from_boot`, T0 `select_row_hit_maps_the_search_table_bands` | VERIFIED · HANDLED |
| `0x27200003` | `IDC_BUTTON_DSMUSIC_CANCEL` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00551870 (0x00551870) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · HANDLED |
| `0x2720001A` | `IDC_BUTTON_DSMUSIC_MUISCSELECT` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_0044f8a0 (0x0044f8a0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2720001B` | `IDC_BUTTON_DSMUSIC_RANDOMSELECT` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_0042f870 (0x0042f870) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27200035` | `IDC_BUTTON_DSMUSIC_SERACH_SORT_NEW` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_005f1eca (0x005f1eca) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27200036` | `IDC_BUTTON_DSMUSIC_POPULAR` | none · UNKNOWN | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · DEAD |
| `0x2720003A` | `IDC_BUTTON_DSMUSIC_REMOVEALL` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2720003B` | `IDC_BUTTON_DSMUSIC_COLOR` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_0044e4d0 (0x0044e4d0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2720003C` | `IDC_BUTTON_DSMUSIC_DIFF` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_0044e4d0 (0x0044e4d0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2720003D` | `IDC_BUTTON_DSMUSIC_TITLE` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_0044e4d0 (0x0044e4d0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2720003E` | `IDC_BUTTON_DSMUSIC_ARTIST` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_0044e4d0 (0x0044e4d0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2720003F` | `IDC_BUTTON_DSMUSIC_DIFF_LEVEL` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_0044e4d0 (0x0044e4d0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27200040` | `IDC_BUTTON_DSMUSIC_ISDOWN` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_0044e4d0 (0x0044e4d0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27200041` | `IDC_BUTTON_DSMUSIC_RANK` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_0044e4d0 (0x0044e4d0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27200044` | `IDC_BUTTON_DSMUSIC_UP` | FUN_0043e1f0 (0x03e1f0) (file) → VA FUN_0050bfb0 (0x0050bfb0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27200045` | `IDC_BUTTON_DSMUSIC_DOWN` | FUN_0043e1f0 (0x03e1f0) (file) → VA FUN_0050bfb0 (0x0050bfb0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27200046` | `IDC_BUTTON_DSMUSIC_LEFT` | FUN_0043e1f0 (0x03e1f0) (file) → VA FUN_004f7a10 (0x004f7a10) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27200047` | `IDC_BUTTON_DSMUSIC_RIGHT` | FUN_0043e1f0 (0x03e1f0) (file) → VA FUN_004f7a10 (0x004f7a10) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2720004C` | `IDC_BUTTON_DSMUSIC_SERACH` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2720004E` | `IDC_BUTTON_DSMUSIC_RANDOM1_ALL` | FUN_0043e9b0 (0x03e9b0) (file) → VA `0x43ff59` ALL arm (byte map `0x4417ec` index `0x4b`, slot 7) → vtable slot `+0x28` = FUN_0043e9b0 | **LIVE** | T3 `tier3_live_music_select_random_all_latch_clears_a_mixed_mask_from_boot`, T0 `select_random_all_press_pins_the_latch_and_mask_words` | VERIFIED · PORTED |
| `0x27200053` | `IDC_BUTTON_DSMUSIC_LABELQUESTION` | FUN_004419f0 (0x0419f0) (file) → VA FUN_0044f800 (0x0044f800) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27200055` | `IDC_BUTTON_DSMUSIC_SEARCHQUESTION` | FUN_004419f0 (0x0419f0) (file) → VA FUN_0044f800 (0x0044f800) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27200058` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX0` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · HANDLED |
| `0x27200059` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX1` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720005A` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX2` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720005B` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX3` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720005C` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX4` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720005D` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX5` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720005E` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX6` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720005F` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX7` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200060` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX8` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200061` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX9` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200062` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX10` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200063` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX11` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200064` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX12` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200065` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX13` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200066` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX14` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200067` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX15` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200068` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX16` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200069` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX17` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720006A` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX18` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720006B` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX19` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720006C` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX20` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720006D` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX21` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720006E` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX22` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720006F` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX23` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200070` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX24` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200071` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX25` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200072` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX26` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200073` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX27` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200074` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX28` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200075` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX29` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200076` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX30` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200077` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX31` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200078` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX32` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200079` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX33` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720007A` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX34` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720007B` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX35` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720007C` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX36` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720007D` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX37` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720007E` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX38` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720007F` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX39` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200080` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX40` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27200081` | `IDC_BUTTON_DSMUSIC_SERACH_INDEX41` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00451480 (0x00451480) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720101C` | `IDC_BUTTON_DSMUSIC_STEP1_ALL` | none · UNKNOWN | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720101D` | `IDC_BUTTON_DSMUSIC_STEP1_EASY` | none · UNKNOWN | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720101E` | `IDC_BUTTON_DSMUSIC_STEP1_INTERMEDIATE` | none · UNKNOWN | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720101F` | `IDC_BUTTON_DSMUSIC_STEP1_HIGH` | none · UNKNOWN | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x27201020` | `IDC_BUTTON_DSMUSIC_STEP1_HIGHEST` | none · UNKNOWN | **LIVE** | T3 `tier3_live_music_select_highest_tab_keeps_only_band_four_rows_from_boot`, T0 `select_row_hit_maps_the_search_table_bands` | VERIFIED · RANGE |
| `0x27201038` | `IDC_BUTTON_DSMUSIC_CHECKALL` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_0044ac50 (0x0044ac50) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27201049` | `IDC_BUTTON_DSMUSIC_SEARCH_TITLE` | FUN_0043e1f0 (0x03e1f0) (file) → VA FUN_00433af0 (0x00433af0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2720104A` | `IDC_BUTTON_DSMUSIC_SEARCH_ARTIST` | FUN_0043e1f0 (0x03e1f0) (file) → VA FUN_00433af0 (0x00433af0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2720104F` | `IDC_BUTTON_DSMUSIC_RANDOM1_EASY` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27201050` | `IDC_BUTTON_DSMUSIC_RANDOM1_INTERMEDIATE` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27201051` | `IDC_BUTTON_DSMUSIC_RANDOM1_HIGH` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x27201052` | `IDC_BUTTON_DSMUSIC_RANDOM1_HIGHEST` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2720B021` | `IDC_BUTTON_DSMUSIC_STEP2_ALL` | none · UNKNOWN | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B022` | `IDC_BUTTON_DSMUSIC_STEP2_GOLD` | none · UNKNOWN | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B023` | `IDC_BUTTON_DSMUSIC_STEP2_BLACK` | none · UNKNOWN | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B024` | `IDC_BUTTON_DSMUSIC_STEP2_BLUE` | none · UNKNOWN | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B025` | `IDC_BUTTON_DSMUSIC_STEP2_RED` | none · UNKNOWN | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B026` | `IDC_BUTTON_DSMUSIC_STEP2_SILVER` | none · UNKNOWN | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B027` | `IDC_BUTTON_DSMUSIC_STEP3_ALL` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B028` | `IDC_BUTTON_DSMUSIC_STEP3_BALLAD` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B029` | `IDC_BUTTON_DSMUSIC_STEP3_ROCK` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B02A` | `IDC_BUTTON_DSMUSIC_STEP3_DANCE` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B02B` | `IDC_BUTTON_DSMUSIC_STEP3_HIPHOP_SOUL` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B02C` | `IDC_BUTTON_DSMUSIC_STEP3_JAZZ_FUNK` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B02D` | `IDC_BUTTON_DSMUSIC_STEP3_CLASSIC` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B02E` | `IDC_BUTTON_DSMUSIC_STEP3_ETC` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_004337c0 (0x004337c0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · RANGE |
| `0x2720B082` | `IDC_BUTTON_DSMUSIC_SERACH_NEW` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00433af0 (0x00433af0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2720B083` | `IDC_BUTTON_DSMUSIC_SERACH_SPECIAL1` | FUN_0043e9b0 (0x03e9b0) (file) → VA FUN_00433af0 (0x00433af0) | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x2730004B` | `IDC_EDIT_DSMUSIC_SEARCH` | none · UNKNOWN | **SEAM** | T0 `select_row_hit_maps_the_search_table_bands` | OPEN · PORTED |
| `0x81200002` | `IDC_BUTTON_MUSICINFO_CANCEL` | none · UNKNOWN | **NONE** | — | OPEN · ELSEWHERE — arm `FUN_0045d6b0` VA `0x45d6b0` posts close `(100, 0)` and no cue; blocked on the sheet mount, see § Sharpened blockers |
| `0x81200014` | `IDC_BUTTON_MUSICINFO_QUESTION` | none · UNKNOWN | **NONE** | — | OPEN · DEAD — no arm and no `0x81200014` dword anywhere in the image; the sheet's bind still gives it a rect, see § Sharpened blockers |

## Room — 53 interactive ids (LIVE 33 · SEAM 15 · NONE 5)

| id | control | exe arm | class | guard | basis |
|---|---|---|---|---|---|
| `0x13000000` | `IDC_STATE_ROOM` | none · UNKNOWN | **NONE** | — | OPEN · DEAD · stager gate VA 0x48a134 (file 0x8a134) plus rect getter VA 0x548640; no `0x13000000` literal in .text (ev_97304983…) |
| `0x1301201B` | `IDC_BUTTON_SROOM_EXBUTTON1` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not`, T3 `live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board`, T3 `live_room_wire_2009_user_count_repaints_the_row_from_boot`, T3 `live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot` | VERIFIED · HANDLED |
| `0x1301201C` | `IDC_BUTTON_SROOM_EXBUTTON2` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not`, T3 `live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board`, T3 `live_room_wire_2009_user_count_repaints_the_row_from_boot`, T3 `live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot` | VERIFIED · HANDLED |
| `0x1301201D` | `IDC_BUTTON_SROOM_EXBUTTON3` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not`, T3 `live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board`, T3 `live_room_wire_2009_user_count_repaints_the_row_from_boot`, T3 `live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot` | VERIFIED · PORTED |
| `0x1301201E` | `IDC_BUTTON_SROOM_EXBUTTON5` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not`, T3 `live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board`, T3 `live_room_wire_2009_user_count_repaints_the_row_from_boot`, T3 `live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot` | VERIFIED · PORTED |
| `0x1301201F` | `IDC_BUTTON_SROOM_EXBUTTON4` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not`, T3 `live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board`, T3 `live_room_wire_2009_user_count_repaints_the_row_from_boot`, T3 `live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot` | VERIFIED · PORTED |
| `0x13012020` | `IDC_BUTTON_SROOM_EXBUTTON6` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not`, T3 `live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board`, T3 `live_room_wire_2009_user_count_repaints_the_row_from_boot`, T3 `live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot` | VERIFIED · PORTED |
| `0x13021016` | `IDC_SCROLL_SROOM_CHAT` | FUN_00490690 (0x090690) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_room_chat_scroll_click_moves_the_staged_list_from_boot`, T0 `room_chat_arrow_press_steps_the_staged_list_viewport` | VERIFIED · HANDLED |
| `0x13200002` | `IDC_BUTTON_SROOM_BACK` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00556680 (0x00556680) | **SEAM** | T0 `click_staged_room_back_returns_to_channel` | OPEN · HANDLED |
| `0x13200006` | `IDC_BUTTON_SROOM_QUICKJOIN` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_004944c0 (0x004944c0) | **LIVE** | T3 `live_room_quickjoin_click_posts_3002_from_boot`, T0 `room_quickjoin_queues_one_3002_for_an_eligible_row_and_nothing_for_none` | VERIFIED · HANDLED |
| `0x13200007` | `IDC_BUTTON_SROOM_CREATE` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `tier3_live_room_create_click_mounts_the_create_sheet_from_boot`, T3 `tier3_live_room_create_click_without_a_song_posts_the_exe_notice_from_boot`, T3 `live_staged_create_sheet_commits_a_title`, T2 `waiting_create_room_commit_stages_room_over_scripted_gateway` | VERIFIED · HANDLED |
| `0x13200008` | `IDC_BUTTON_SROOM_ITEMSHOP` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_room_itemshop_click_mounts_the_shop_side_from_boot`, T0 `staged_room_chrome_buttons_reach_their_side_views` | VERIFIED · HANDLED |
| `0x13200009` | `IDC_BUTTON_SROOM_MYROOM` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_room_myroom_click_mounts_the_myroom_side_from_boot`, T0 `staged_room_chrome_buttons_reach_their_side_views` | VERIFIED · HANDLED |
| `0x1320000A` | `IDC_BUTTON_SROOM_COUPON` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00556680 (0x00556680) | **SEAM** | T0 `staged_room_control_without_a_target_records_a_labelled_noop` | OPEN · HANDLED |
| `0x1320000B` | `IDC_BUTTON_SROOM_OPTION` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00431e80 (0x00431e80) | **LIVE** | T3 `live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane`, T3 `live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane` | VERIFIED · HANDLED |
| `0x1320000C` | `IDC_BUTTON_SROOM_LEFT` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00551870 (0x00551870) | **LIVE** | T3 `tier3_live_room_pager_clicks_step_six_rows_and_repaint_from_boot`, T0 `room_pager_steps_six_rows_and_clamps_at_the_last_start` | VERIFIED · HANDLED |
| `0x1320000D` | `IDC_BUTTON_SROOM_RIGHT` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00551870 (0x00551870) | **LIVE** | T3 `tier3_live_room_pager_clicks_step_six_rows_and_repaint_from_boot`, T0 `room_pager_steps_six_rows_and_clamps_at_the_last_start` | VERIFIED · HANDLED |
| `0x13200017` | `IDC_BUTTON_SROOM_SCROLLUP` | none · room handler table slot 22 (`+0x58`, `FUN_004906f0`, notify word `0x14`) | **LIVE** | T3 `tier3_live_room_chat_scroll_click_moves_the_staged_list_from_boot` | VERIFIED · HANDLED · the code never appears in the exe `.text`, so the chat scrollbar control owns the rect; its own pump turns the press into the parent's **negative** delta (word `0x14`), and the notify arm steps the staged list (`docs/parity/room-live-input-statics.md`; anchor corrected in wave 4, slot and word pairing corrected in wave 80-83 `room-scrollrange` — this row read slot 21/`0x13` and "positive delta" before that reading) |
| `0x13200018` | `IDC_BUTTON_SROOM_SCROLLDOWN` | none · room handler table slot 21 (`+0x54`, `FUN_00490690`, notify word `0x13`) | **LIVE** | T3 `tier3_live_room_chat_scroll_click_moves_the_staged_list_from_boot`, T0 `room_chat_arrow_press_steps_the_staged_list_viewport` | VERIFIED · HANDLED · same control-object route as SCROLLUP; the staged DOWN rect drives the list viewport from boot through the **positive** delta (word `0x13`; slot and word pairing corrected in wave 80-83 `room-scrollrange`) |
| `0x13200019` | `IDC_BUTTON_SROOM_SCROLLBAR` | none · the scrollbar control's own press pump `FUN_0050e8d0` (VA `0x50e8d0`) drives the thumb and notifies the parent's `+0x54`/`+0x58` arms | **LIVE** | T3 `tier3_live_room_chat_scroll_track_press_maps_pixels_to_rows_from_boot`, T0 `room_chat_track_press_maps_pixels_to_rows` | VERIFIED · HANDLED · the 18x18 thumb face shares one arm with the track: the track rect contains the thumb, so the pump takes the track branch and the press is an absolute thumb set of one pixel to one row (`docs/parity/room-live-input-statics.md` § fifth wave) |
| `0x1320001A` | `IDC_BUTTON_SROOM_SCROLLRANGE` | none · same pump: the capture word `+0xc4` plus the motion tick `FUN_0050e7c0` (VA `0x50e7c0`) absolute-set the thumb | **LIVE** | T3 `tier3_live_room_chat_scroll_track_press_maps_pixels_to_rows_from_boot`, T0 `room_chat_track_press_maps_pixels_to_rows` | VERIFIED · HANDLED · the 18x89 track face: one track pixel is one row, the delta is measured from the thumb pixel the store derives, and the store then clamps it like any other step (`docs/parity/room-live-input-statics.md` § fifth wave) |
| `0x13200032` | `IDC_BUTTON_SROOM_FIRSTSTEP` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00495110 (0x00495110) | **SEAM** | T0 `only_the_pinned_firststep_dispatch_can_enter_the_tutorial`, T0 `staged_firststep_button_enters_the_tutorial_flow` | OPEN · HANDLED |
| `0x13200037` | `IDC_BUTTON_SROOM_MUSICSHOP` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00556680 (0x00556680) | **SEAM** | T0 `staged_room_chrome_buttons_reach_their_side_views` | OPEN · HANDLED |
| `0x13200038` | `IDC_BUTTON_SROOM_MYCAPSULE` | none · UNKNOWN | **SEAM** | T0 `staged_room_control_without_a_target_records_a_labelled_noop` | OPEN · DEAD |
| `0x13200039` | `IDC_BUTTON_SROOM_EVENT` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00478c90 (0x00478c90) | **SEAM** | T0 `staged_room_control_without_a_target_records_a_labelled_noop` | OPEN · HANDLED |
| `0x1320003A` | `IDC_BUTTON_SROOM_MYBAND` | FUN_0048fd20 (0x08fd20) (file) → arm file 0x90323 → VA FUN_00478c90 (0x00478c90) | **NONE** | — | VERIFIED · DEAD · the dispatch case is pinned (switch key minus `0x13200006`, byte table `0x490560` value `11`, dword table `0x490524` entry 11 = file `0x90323`) and the arm posts the information sheet `(1, 0, caption, 3000)`, but no press reaches it: the room-setup tail zeroes the control's `+0x20`/`+0x24` (file `0x8ee4e`), the press walk `FUN_00546bc0` requires `+0x24` **and** `+0x30` nonzero before a hit rect may deliver (getters VA `0x409b50`/`0x409bb0`, call sites VA `0x5470fe`/`0x54710a`), and a stopped-state read of the live room list measured `+0x24 = 0` on the staged control object `0x580a798` against `1` on the live chrome beside it (`~/scratch/rig-stopped-state-2/findings.md`, 2026-12-06). A port would be an orphan (`docs/parity/room-live-input-statics.md` § MYBAND) |
| `0x1320003D` | `IDC_BUTTON_SROOM_CONFERENCE` | FUN_0048fd20 (0x08fd20) (file) → arm file 0x90363 → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `tier3_live_room_conference_press_mounts_the_sheet_and_its_close_closes_it_from_boot` | VERIFIED · HANDLED · the room switch maps the code to table entry 12 (file `0x90363`), which clears the word `0x67dfd4` and posts message type `0x14`; the pump case builds `CDConference`, whose writer resolves `0x85100001`/`0x85500002`/`0x85200003`. The press mounts the parked sheet and sends no wire (`docs/parity/room-live-input-statics.md` § fifth wave) |
| `0x13200048` | `IDC_BUTTON_SROOM_MESSENGER` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00495c10 (0x00495c10) | **SEAM** | T1 `live_room_messenger_press_mounts_the_one_ok_liveness_sheet_from_boot` | VERIFIED · HANDLED |
| `0x13201003` | `IDC_BUTTON_SROOM_SHOW_ALLMODE` | FUN_0048fb40 (0x08fb40) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_room_wa_tabs_toggle_the_selection_from_boot` | VERIFIED · HANDLED |
| `0x13201004` | `IDC_BUTTON_SROOM_SHOW_NORMALMODE` | FUN_0048fb40 (0x08fb40) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_room_wa_tabs_toggle_the_selection_from_boot` | VERIFIED · HANDLED |
| `0x13201005` | `IDC_BUTTON_SROOM_SHOW_BATTLEMODE` | FUN_0048fb40 (0x08fb40) (file) → VA FUN_0048c810 (0x0048c810) | **SEAM** | T0 `room_filter_tabs_keep_only_their_family_of_rows` | OPEN · HANDLED |
| `0x1320100E` | `IDC_BUTTON_SROOM_CHAT_ALL` | FUN_0048fb40 (0x08fb40) (file) → VA FUN_0048c810 (0x0048c810) → VA FUN_00492940 (0x00492940) | **LIVE** | T3 `tier3_live_room_chat_mode_tabs_clear_the_staged_whisper_from_boot`, T1 `room_chat_all_friend_and_guild_presses_drop_the_staged_whisper_mode` | VERIFIED · HANDLED · the arm relights ALL and zeroes the chat mode word `+0x78`; its one reader is the chat edit's Enter arm, so the press turns the next line from a 2017 whisper back into a public 2012 (`docs/parity/room-live-input-statics.md` § fourth wave) |
| `0x1320100F` | `IDC_BUTTON_SROOM_CHAT_FRIEND` | FUN_0048fb40 (0x08fb40) (file) → VA FUN_0048c810 (0x0048c810) → VA FUN_00492940 (0x00492940) | **LIVE** | T3 `tier3_live_room_chat_mode_tabs_clear_the_staged_whisper_from_boot`, T1 `room_chat_all_friend_and_guild_presses_drop_the_staged_whisper_mode` | VERIFIED · HANDLED · the arm passes `0x1320100e`, never its own code, so it relights ALL and runs the same mode-word clear as ALL |
| `0x13201010` | `IDC_BUTTON_SROOM_CHAT_GUILD` | FUN_0048fb40 (0x08fb40) (file) → VA FUN_0048c810 (0x0048c810) → VA FUN_00492940 (0x00492940) | **LIVE** | T3 `tier3_live_room_chat_mode_tabs_clear_the_staged_whisper_from_boot`, T1 `room_chat_all_friend_and_guild_presses_drop_the_staged_whisper_mode` | VERIFIED · HANDLED · same arm as FRIEND: relights ALL and clears the mode word |
| `0x13201011` | `IDC_BUTTON_SROOM_CHAT_WHISPER` | FUN_0048fb40 (0x08fb40) (file) → VA FUN_0048c810 (0x0048c810) → pump type `9` → FUN_004571b0 (0x0571b0) / FUN_004572c0 (0x0572c0) | **LIVE** | T3 `tier3_live_room_whisper_tab_mounts_the_parked_sheet_from_boot`, T3 `tier3_live_room_whisper_sheet_ok_needs_a_one_to_twenty_byte_nickname_from_boot`, T0 `whisper_recipient_edit_stops_at_the_exe_byte_cap` | VERIFIED · HANDLED · the press lights the WHISPER tab, zeroes the 256-byte chat draft and mounts the parked `DIALOG_WHISPER` peer picker; OK closes it only for a 1..20-byte nickname and CANCEL closes it, neither posting a frame |
| `0x1320C04B` | `IDC_BUTTON_SROOM_WATINGVIEW` | FUN_0048fd20 (0x08fd20) (file) → VA FUN_00492300 (0x00492300) | **SEAM** | T0 `staged_room_control_without_a_target_records_a_labelled_noop` | OPEN · HANDLED |
| `0x13300015` | `IDC_EDIT_SROOM_CHAT` | none · UNKNOWN | **LIVE** | T3 `live_room_typed_draft_inks_the_staged_edit_rect_and_sends_one_2012_from_boot`, T0 `typing_on_the_room_scene_fills_the_room_chat_draft` | VERIFIED · PORTED |
| `0x13800014` | `IDC_LIST_SROOM_CHAT` | none · UNKNOWN | **LIVE** | T3 `live_room_chat_rows_ink_two_distinct_senders_in_the_staged_list_from_boot`, T0 `room_chat_rows_paint_user_gray_and_admin_amber_ink` | VERIFIED · PORTED |
| `0x24200002` | `IDC_BUTTON_DCROOM_CREATE` | FUN_00436360 (0x036360) (file) → VA FUN_00436ac0 (0x00436ac0) | **LIVE** | T3 `tier3_live_room_create_sheet_commit_posts_one_2004_from_boot`, T3 `tier3_live_waiting_change_title_commit_posts_one_3000_from_boot`, T2 `waiting_create_room_commit_stages_room_over_scripted_gateway` | VERIFIED · HANDLED · both arms pinned: sheet word `7` builds the 2004 (wave 61), sheet word `8` builds the 3000 room-info body (wave 87, guard `change_room_info_body_carries_the_flag_byte_without_the_0x31_placeholder`) and now runs its two seven-key pre-gates before the validator (wave 88: `change_title_gate::seven_key_refusal`, tier-3 `tier3_live_waiting_change_title_refuses_seven_keys_below_the_level_floor_from_boot`, `..._refuses_a_low_room_member_level_from_boot`, `..._seven_key_commit_posts_one_3000_from_boot`); OPEN: the mode-face refusal on a mode-8 sheet |
| `0x24200003` | `IDC_BUTTON_DCROOM_CANCEL` | FUN_00436360 (0x036360) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `tier3_live_room_create_sheet_cancel_dismisses_and_gives_the_chat_edit_back_from_boot` | VERIFIED · HANDLED |
| `0x2420B004` | `IDC_BUTTON_DCROOM_NORMAL_MODE` | FUN_00435aa0 (0x035aa0) (file) → VA FUN_004337c0 (0x004337c0) | **LIVE** | T3 `tier3_live_room_create_sheet_normal_mode_toggle_selects_the_normal_face_from_boot`, T0 `create_room_toggle_click_paints_the_selected_face_under_the_cursor` | VERIFIED · HANDLED |
| `0x2420B005` | `IDC_BUTTON_DCROOM_LIVEBATTLE_MODE` | FUN_00435aa0 (0x035aa0) (file) → VA FUN_00478c90 (0x00478c90) | **SEAM** | T0 `create_room_toggle_click_paints_the_selected_face_under_the_cursor` | OPEN · HANDLED |
| `0x2420B006` | `IDC_BUTTON_DCROOM_3KEY_MODE` | FUN_00435aa0 (0x035aa0) (file) → VA FUN_00551870 (0x00551870) | **SEAM** | T0 `create_room_toggle_click_paints_the_selected_face_under_the_cursor` | OPEN · HANDLED |
| `0x2420B007` | `IDC_BUTTON_DCROOM_7KEY_MODE` | FUN_00435aa0 (0x035aa0) (file) → VA FUN_00478c90 (0x00478c90) | **SEAM** | T0 `create_room_toggle_click_paints_the_selected_face_under_the_cursor` | OPEN · HANDLED |
| `0x24300008` | `IDC_EDIT_DCROOM_TITLE` | none · UNKNOWN | **SEAM** | T0 `create_room_commit_stages_the_typed_title` | OPEN · DEAD |
| `0x24300009` | `IDC_EDIT_DCROOM_PASSWORD` | none · UNKNOWN | **NONE** | T2 `create_room_form` | OPEN · DEAD |
| `0x2A200004` | `IDC_BUTTON_CHANGETITLE_OK` | FUN_00459750 (0x059750) (file) → VA FUN_00517fb0 (0x00517fb0) | **SEAM** | T0 `change_title_ok_posts_request_3000_then_closes_and_notifies_the_parent`, T0 `change_title_refuses_an_empty_or_over_cap_draft_with_one_notice` | OPEN · PORTED · the sheet has no emitter: no code posts pump type `10`, so no live leg can reach it (`docs/parity/room-live-input-statics.md` § fifth wave) |
| `0x2A200005` | `IDC_BUTTON_CHANGETITLE_CANCEL` | FUN_00459750 (0x059750) (file) → VA FUN_00478c90 (0x00478c90) | **SEAM** | T0 `change_title_cancel_closes_and_notifies_without_a_request` | OPEN · PORTED · same dead mount as the OK arm |
| `0x2A300003` | `IDC_EDIT_CHANGETITLE` | none · UNKNOWN | **NONE** | — | OPEN · DEAD |
| `0x2E200005` | `IDC_BUTTON_CHANGENICKNAME_OK` | FUN_0045bd50 (0x05bd50) (file) → object virtual `+0x28` with `0x2e200004` (files `0x5c225..0x5c23d`) | **LIVE** | T3 `tier3_live_change_nickname_sheet_ok_posts_5032_and_cancel_posts_nothing_from_boot`, T0 `change_nickname_ok_forwards_to_the_search_arm_and_posts_request_5032`, T0 `nickname_sheet_ok_queues_one_check_name_and_cancel_queues_none` | VERIFIED · HANDLED · a 5033 answer `1`/`-99` mounts the sheet; OK re-enters the SEARCH arm, queues 5032 `CheckName` and closes |
| `0x2E200006` | `IDC_BUTTON_CHANGENICKNAME_CANCEL` | FUN_0045bd50 (0x05bd50) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `tier3_live_change_nickname_sheet_ok_posts_5032_and_cancel_posts_nothing_from_boot`, T0 `change_nickname_cancel_closes_and_notifies_the_parent_without_a_request` | VERIFIED · HANDLED · closes and notifies the parent with `(0xf, [+0x10])`, posts no frame |
| `0x2E300002` | `IDC_EDIT_CHANGENICKNAME` | none · UNKNOWN | **NONE** | — | OPEN · DEAD |
| `0x85200003` | `IDC_BUTTON_CONFERENCE_CLOSE` | VA FUN_0045f4e0 (0x0045f4e0) · `CDConference` command virtual slot `+0x28` (pointer at `0x64690c`) | **LIVE** | T3 `tier3_live_room_conference_press_mounts_the_sheet_and_its_close_closes_it_from_boot` | VERIFIED · PORTED · the arm posts the sheet-close event `(100, 0)` and nothing else (no cue, no wire); the sheet's writer moves this control `+0x32` px in x at show time, so the moved rect is the hit area (`docs/parity/room-live-input-statics.md` § fifth wave). The pin's screening row read `none · UNKNOWN` — refuted here: the arm is a class virtual, not a scene-switch case |

## Waiting — 49 interactive ids (LIVE 33 · SEAM 16 · NONE 0)

| id | control | exe arm | class | guard | basis |
|---|---|---|---|---|---|
| `0x16000000` | `IDC_STATE_WAIT` | none · UNKNOWN | **SEAM** | T0 `state_container_self_rows_take_no_rect_beside_their_sibling_buttons` (this lane added the Waiting row beside `IDC_BUTTON_SWAIT_BACK`) | VERIFIED · DEAD · stager gate VA 0x48a134 (file 0x8a134) plus rect getter VA 0x548640; the only four-byte `.text` match for `0x16000000` is VA `0x5d9e85`, the immediate `0x16` of `MOV dword ptr [ESI + 0x88],0x16` (ev_36c21057…, ev_d40f9353…) |
| `0x16015022` | `IDC_BUTTON_SWAIT_EXTEND1` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_00408810 (0x00408810) | **SEAM** | T1 `tier1_extend1_click_names_the_guest_seat_zero_whisper_target` | OPEN · HANDLED |
| `0x16015023` | `IDC_BUTTON_SWAIT_EXTEND2` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_00408810 (0x00408810) | **LIVE** | T3 `tier3_live_waiting_extend2_whispers_the_second_seat_from_boot` | VERIFIED · HANDLED |
| `0x16015024` | `IDC_BUTTON_SWAIT_EXTEND3` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_00408810 (0x00408810) | **LIVE** | T3 `tier3_live_waiting_extend3_whispers_the_third_seat_from_boot` | VERIFIED · HANDLED |
| `0x16015025` | `IDC_BUTTON_SWAIT_EXTEND4` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_00408810 (0x00408810) | **LIVE** | T3 `tier3_live_waiting_extend4_whispers_the_fourth_seat_from_boot` | VERIFIED · HANDLED |
| `0x16015026` | `IDC_BUTTON_SWAIT_EXTEND5` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_00408810 (0x00408810) | **LIVE** | T3 `tier3_live_waiting_extend5_whispers_the_fifth_seat_from_boot` | VERIFIED · HANDLED |
| `0x16015027` | `IDC_BUTTON_SWAIT_EXTEND6` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_00408810 (0x00408810) | **LIVE** | T3 `tier3_live_waiting_extend6_whispers_the_sixth_seat_from_boot` | VERIFIED · HANDLED |
| `0x16015028` | `IDC_BUTTON_SWAIT_EXTEND7` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_00408810 (0x00408810) | **LIVE** | T3 `tier3_live_waiting_extend7_whispers_the_seventh_seat_from_boot` | VERIFIED · HANDLED |
| `0x16015029` | `IDC_BUTTON_SWAIT_EXTEND8` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_00408810 (0x00408810) | **LIVE** | T3 `tier3_live_waiting_extend8_whispers_the_eighth_seat_from_boot` | VERIFIED · HANDLED |
| `0x1602102A` | `IDC_SCROLL_SWAIT_CHAT` | FUN_004b9a10 (0x0b9a10) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **SEAM** | T1 `tier1_waiting_chat_scroll_arrows_move_the_painted_rows` | OPEN · HANDLED |
| `0x16200002` | `IDC_BUTTON_SWAIT_BACK` | FUN_004b81e0 (0x0b81e0) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `live_click_waiting_back_sends_the_room_leave_from_boot` | VERIFIED · HANDLED |
| `0x16200003` | `IDC_BUTTON_SWAIT_MUSELECT` | FUN_004ac280 (0x0ac280) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `tier3_live_waiting_muselect_opens_the_song_dialog_for_the_master_from_boot` | VERIFIED · HANDLED |
| `0x1620000C` | `IDC_BUTTON_SWAIT_MAPLEFT` | FUN_004b81e0 (0x0b81e0) (file) → VA FUN_00556680 (0x00556680) | **SEAM** | T1 `tier1_map_arrows_step_the_room_word_only_for_the_master` | OPEN · HANDLED |
| `0x1620000D` | `IDC_BUTTON_SWAIT_MAPRIGHT` | FUN_004b81e0 (0x0b81e0) (file) → VA FUN_00556680 (0x00556680) | **SEAM** | T1 `tier1_map_arrows_step_the_room_word_only_for_the_master` | OPEN · HANDLED |
| `0x16200038` | `IDC_BUTTON_SWAIT_SCROLLUP` | none · the scrollbar control's own press pump `FUN_0050e8d0` (VA `0x50e8d0`, file `0x10e8d0`) handles both arrow sub-rects: the first child slot `+0x78` (the staged `(0,0)-(18,18)` rect, ordinal order from `FUN_0050e4e0`) steps `-1`, and `FUN_0050ebf0` scales that one line by the `+0xc8` double `(track - thumb)/(range - page)` so `FUN_0050ec20` adds only its whole pixel part to the thumb; `FUN_0050ee50` notifies the parent kind `0xe`/word `0x14` for the negative step (kind `0xd`/word `0x13` for the positive one) and the Waiting arm `FUN_004b9a60` adds that pixel number **as rows** to `+0x6a48` | **LIVE** | T3 `tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot` | VERIFIED · HANDLED · the press is the control's, not a dispatch case (wave eight reclassified it from `DEAD`); zero `0x16200038` literal in `.text` (ev_5dbee59b…); **corrected in wave nine**: the slot is pinned (the top arrow steps `-1`, so `0x14` is the up word) and a press moves `trunc(51 / (rows - 5))` rows, not one — 7 for a twelve-row chat (`docs/parity/waiting-interaction-statics.md` § ninth wave) |
| `0x16200039` | `IDC_BUTTON_SWAIT_SCROLLDOWN` | none · the same pump and the same two parent arms; this code owns the second child slot `+0x88` (the staged `(0,87)-(18,105)` rect) and steps `+1`, so it notifies the positive word `0x13` and the arm `FUN_004b9a10` adds the pixel step as rows | **LIVE** | T3 `tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot` | VERIFIED · HANDLED · same basis as SCROLLUP, and the same wave-nine correction (slot pinned, step `trunc(51 / (rows - 5))` rows); zero `0x16200039` literal in `.text` (ev_a76d018e…) |
| `0x1620003A` | `IDC_BUTTON_SWAIT_SCROLLBAR` | none · the **thumb** face (staged `(0,18)-(18,36)`, the 18x18 rect the class moves to `+0x98`): a point in it hits the pump's track pair `+0xa8` first (that pair contains it), which sets the capture word `+0xc4` and presses the child face under the cursor; the motion tick `FUN_0050e7c0` (VA `0x50e7c0`) then absolute-sets the thumb through `FUN_0050ed00` to `cursorY - +0xac`, clamped to `[0, range - page]`, and the parent adds that pixel delta as rows | **LIVE** | T3 `tier3_live_waiting_chat_scroll_track_press_maps_pixels_to_rows_from_boot` | VERIFIED · HANDLED · wave nine pinned the whole chain (one track pixel is one row; the thumb jumps to the cursor with no grab offset) and ported it; zero `0x1620003A` literal in `.text` (ev_36137849…); `docs/parity/waiting-interaction-statics.md` § ninth wave |
| `0x1620003B` | `IDC_BUTTON_SWAIT_SCROLLRANGE` | none · the **track** pair (staged `(0,18)-(18,87)`, 69 px): the same capture word, the same motion tick whose `+0xac`/`+0xb4` bounds clamp the cursor, the same absolute set — a press at the track bottom saturates the thumb at `range - page` and reaches the last page, a press at the top returns to row zero | **LIVE** | T3 `tier3_live_waiting_chat_scroll_track_press_maps_pixels_to_rows_from_boot` | VERIFIED · HANDLED · wave nine ported it (the store re-derives the thumb from the row offset after each press); zero `0x1620003B` literal in `.text` (ev_f01e8c5b…) |
| `0x16200047` | `IDC_BUTTON_SWAIT_CHANGE_TITLE` | FUN_004ac280 (0x0ac280) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `tier3_live_waiting_change_title_commit_posts_one_3000_from_boot`, T0 `change_title_press_mounts_the_create_sheet_prefilled_for_the_master`, `change_title_sheet_commit_stages_the_3000_room_info_body` | VERIFIED · HANDLED · wave 87: the master's press mounts the create sheet in its change mode (sheet word `8`, `FUN_004351e0` file `0x35241`) pre-filled from the room-info words, and CREATE posts one `C2S 3000`; a non-master press posts nothing (`0x77cd30`) |
| `0x16200048` | `IDC_BUTTON_SWAIT_EMOTION` | FUN_004b81e0 (0x0b81e0) (file) → VA FUN_00478c90 (0x00478c90) | **SEAM** | T0 `change_title_and_emotion_presses_record_pinned_dialog_messages` | OPEN · HANDLED |
| `0x16200050` | `IDC_BUTTON_SWAIT_1SKILLLEFT` | FUN_004bb760 (0x0bb760) (file) → inline | **LIVE** | T3 `tier3_live_waiting_first_skill_arrows_wrap_the_staged_ring_from_boot` | VERIFIED · HANDLED |
| `0x16200051` | `IDC_BUTTON_SWAIT_1SKILLRIGHT` | FUN_004bb760 (0x0bb760) (file) → inline | **LIVE** | T3 `tier3_live_waiting_first_skill_arrows_wrap_the_staged_ring_from_boot` | VERIFIED · HANDLED |
| `0x16200052` | `IDC_BUTTON_SWAIT_2SKILLLEFT` | FUN_004b81e0 (0x0b81e0) (file) → VA FUN_004bbb30 (0x004bbb30) | **LIVE** | T3 `tier3_live_waiting_second_skill_arrows_wrap_the_staged_ring_from_boot` | VERIFIED · HANDLED |
| `0x16200053` | `IDC_BUTTON_SWAIT_2SKILLRIGHT` | FUN_004b81e0 (0x0b81e0) (file) → VA FUN_004bbb30 (0x004bbb30) | **LIVE** | T3 `tier3_live_waiting_second_skill_arrows_wrap_the_staged_ring_from_boot` | VERIFIED · HANDLED |
| `0x16200054` | `IDC_BUTTON_SWAIT_3SKILLLEFT` | FUN_004b81e0 (0x0b81e0) (file) → VA FUN_004bbf20 (0x004bbf20) | **LIVE** | T3 `tier3_live_waiting_third_skill_arrows_wrap_the_staged_ring_from_boot` | VERIFIED · HANDLED |
| `0x16200055` | `IDC_BUTTON_SWAIT_3SKILLRIGHT` | FUN_004b81e0 (0x0b81e0) (file) → VA FUN_004bbf20 (0x004bbf20) | **LIVE** | T3 `tier3_live_waiting_third_skill_arrows_wrap_the_staged_ring_from_boot` | VERIFIED · HANDLED |
| `0x16200064` | `IDC_BUTTON_SWAIT_SPEED_LEFT` | FUN_004ac280 (0x0ac280) (file) → VA FUN_004b7c60 (0x004b7c60) | **LIVE** | T3 `tier3_live_waiting_speed_left_mirrors_and_repaints_the_lower_step_from_boot` | VERIFIED · HANDLED |
| `0x16200065` | `IDC_BUTTON_SWAIT_SPEED_RIGHT` | FUN_004ac280 (0x0ac280) (file) → VA FUN_004b7c60 (0x004b7c60) | **LIVE** | T3 `tier3_live_waiting_speed_right_stays_at_the_eleven_ceiling_from_boot` | VERIFIED · HANDLED |
| `0x1620006A` | `IDC_BUTTON_SWAIT_MESSENGER` | FUN_004b81e0 (0x0b81e0) (file) → VA FUN_004c0690 (0x004c0690) | **LIVE** | T3 `tier3_live_waiting_messenger_clears_the_lit_lamps_from_boot` | VERIFIED · HANDLED |
| `0x16201004` | `IDC_BUTTON_SWAIT_TEAMA` | FUN_004b22d0 (0x0b22d0) (file) → VA FUN_00556680 (0x00556680) | **SEAM** | T0 `click_staged_team_button_queues_4004_then_4008` | OPEN · HANDLED |
| `0x16201005` | `IDC_BUTTON_SWAIT_TEAMB` | FUN_004b22d0 (0x0b22d0) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_waiting_team_press_sends_4004_then_4008_from_boot`, T0 `click_staged_team_button_queues_4004_then_4008` | VERIFIED · HANDLED |
| `0x16201006` | `IDC_BUTTON_SWAIT_TEAMC` | FUN_004b22d0 (0x0b22d0) (file) → VA FUN_00556680 (0x00556680) | **SEAM** | T0 `click_staged_team_button_queues_4004_then_4008` | OPEN · HANDLED |
| `0x16201007` | `IDC_BUTTON_SWAIT_TEAMD` | FUN_004b22d0 (0x0b22d0) (file) → VA FUN_00556680 (0x00556680) | **SEAM** | T0 `click_staged_team_button_queues_4004_then_4008` | OPEN · HANDLED |
| `0x16201008` | `IDC_BUTTON_SWAIT_TEAME` | FUN_004b22d0 (0x0b22d0) (file) → VA FUN_00556680 (0x00556680) | **SEAM** | T0 `click_staged_team_button_queues_4004_then_4008` | OPEN · HANDLED |
| `0x16201009` | `IDC_BUTTON_SWAIT_TEAMF` | FUN_004b22d0 (0x0b22d0) (file) → VA FUN_00556680 (0x00556680) | **SEAM** | T0 `click_staged_team_button_queues_4004_then_4008` | OPEN · HANDLED |
| `0x1620100A` | `IDC_BUTTON_SWAIT_TEAMG` | FUN_004b22d0 (0x0b22d0) (file) → VA FUN_00556680 (0x00556680) | **SEAM** | T0 `click_staged_team_button_queues_4004_then_4008` | OPEN · HANDLED |
| `0x1620100B` | `IDC_BUTTON_SWAIT_TEAMH` | FUN_004b22d0 (0x0b22d0) (file) → VA FUN_00556680 (0x00556680) | **SEAM** | T0 `click_staged_team_button_queues_4004_then_4008` | OPEN · HANDLED |
| `0x1620100E` | `IDC_BUTTON_SWAIT_CHAT_ALL` | FUN_004b8a80 (0x0b8a80) (file) → VA FUN_005f27f0 (0x005f27f0) | **LIVE** | T3 `live_waiting_chat_tabs_keep_addressed_rows_and_send_with_the_selected_mode_from_boot`, T0 `chat_tabs_switch_the_outgoing_send_mode_without_clearing_received_rows` | VERIFIED · HANDLED |
| `0x1620100F` | `IDC_BUTTON_SWAIT_CHAT_FRIEND` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_waiting_chat_tabs_keep_addressed_rows_and_send_with_the_selected_mode_from_boot` | VERIFIED · HANDLED |
| `0x16201010` | `IDC_BUTTON_SWAIT_CHAT_GUILD` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_waiting_chat_tabs_keep_addressed_rows_and_send_with_the_selected_mode_from_boot` | VERIFIED · HANDLED |
| `0x16201011` | `IDC_BUTTON_SWAIT_CHAT_WHISPER` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_waiting_chat_tabs_keep_addressed_rows_and_send_with_the_selected_mode_from_boot`, T0 `chat_tabs_switch_the_outgoing_send_mode_without_clearing_received_rows` | VERIFIED · HANDLED |
| `0x16201020` | `IDC_BUTTON_SWAIT_TOPEFFECT` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_0048c810 (0x0048c810) | **SEAM** | T0 `waiting_top_buttons_sit_on_their_own_block_rects` | OPEN · HANDLED |
| `0x16201021` | `IDC_BUTTON_SWAIT_BOTTOMEFFECT` | FUN_004b7c60 (0x0b7c60) (file) → VA FUN_0048c810 (0x0048c810) | **SEAM** | T0 `waiting_top_buttons_sit_on_their_own_block_rects` | OPEN · HANDLED |
| `0x16202012` | `IDC_BUTTON_SWAIT_START` | FUN_004ac070 (0x0ac070) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_click_master_start_then_back_from_boot` | VERIFIED · HANDLED |
| `0x16202013` | `IDC_BUTTON_SWAIT_READY` | FUN_004b81e0 (0x0b81e0) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_click_guest_ready_then_back_from_boot` | VERIFIED · HANDLED |
| `0x16202056` | `IDC_BUTTON_SWAIT_MASTER_SKILLSEL` | FUN_004b2540 (0x0b2540) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `tier3_live_waiting_master_skillsel_posts_the_super_manager_notice_from_boot` | VERIFIED · NOTICE BRANCH |
| `0x16202057` | `IDC_BUTTON_SWAIT_SKILLSEL` | FUN_004b2540 (0x0b2540) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `tier3_live_waiting_master_skillsel_posts_the_super_manager_notice_from_boot` | VERIFIED · NOTICE BRANCH |
| `0x16300014` | `IDC_EDIT_SWAIT_CHAT` | none · UNKNOWN | **SEAM** | T0 `confirm_sends_the_draft_and_stays_waiting` | OPEN · PORTED |
| `0x1680002B` | `IDC_LIST_SWAIT_CHAT` | none · UNKNOWN | **LIVE** | T3 `live_waiting_chat_team_and_master_emblem_stage_on_both_sides` | VERIFIED · PORTED |

## Playing — 1 interactive ids (LIVE 0 · SEAM 1 · NONE 0)

| id | control | exe arm | class | guard | basis |
|---|---|---|---|---|---|
| `0x2D200002` | `IDC_BUTTON_SKILLINFO_OK` | FUN_0045b280 (0x05b280) (file) → VA FUN_00551870 (0x00551870) | **SEAM** | T0 `skill_info_ok_chrome_plays_cue_one_then_closes_with_event_100` | VERIFIED · HANDLED |

## Result — 3 interactive ids (LIVE 1 · SEAM 2 · NONE 0)

| id | control | exe arm | class | guard | basis |
|---|---|---|---|---|---|
| `0x17000000` | `IDC_STATE_RESULT` | none · UNKNOWN | **SEAM** | T0 `state_container_self_rows_take_no_rect_beside_their_sibling_buttons` | VERIFIED · DEAD · stager gate VA 0x48a134 (file 0x8a134) plus rect getter VA 0x548640; no `0x17000000` literal in .text (ev_8e559585…) |
| `0x17200005` | `IDC_BUTTON_SRESULT_BACK` | FUN_004c2cf0 (0x0c2cf0) (file) → VA FUN_00551870 (0x00551870) | **LIVE** | T3 `live_click_result_back_sends_4021_and_installs_waiting_from_boot`, T2 `settled_solo_result_back_sends_4021_and_lands_in_waiting_after_4022` | VERIFIED · HANDLED |
| `0x17202006` | `IDC_BUTTON_SRESULT_RETRY` | FUN_004c2cf0 (0x0c2cf0) (file) → VA FUN_00478c90 (0x00478c90) | **SEAM** | T0 `staged_retry_click_returns_to_waiting` | OPEN · HANDLED |

## MyRoom — 46 interactive ids (LIVE 16 · SEAM 27 · NONE 3)

| id | control | exe arm | class | guard | basis |
|---|---|---|---|---|---|
| `0x15000000` | `IDC_STATE_MYROOM` | none · UNKNOWN | **SEAM** | T0 `state_container_self_rows_take_no_rect_beside_their_sibling_buttons` | VERIFIED · DEAD · stager gate VA 0x48a134 (file 0x8a134) skips the zero middle byte; rect getter VA 0x548640 stores the all-zero rect for the zero low word; complete `.text` search returns zero matches (ev_364ab5a8…, ev_76548028…, ev_eb6aa234…) |
| `0x1501C04A` | `IDC_BUTTON_SMYROOM_GIFTBOX_EX1` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T2 `gift_list_5018_zero_flag_rows_stage_the_present_box`, T3 `my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot` | VERIFIED · HANDLED |
| `0x1501C04B` | `IDC_BUTTON_SMYROOM_GIFTBOX_EX2` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T2 `gift_list_5018_zero_flag_rows_stage_the_present_box`, T3 `my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot` | VERIFIED · RANGE |
| `0x1501C04C` | `IDC_BUTTON_SMYROOM_GIFTBOX_EX3` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T2 `gift_list_5018_zero_flag_rows_stage_the_present_box`, T3 `my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot` | VERIFIED · RANGE |
| `0x1501C04D` | `IDC_BUTTON_SMYROOM_GIFTBOX_EX4` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T2 `gift_list_5018_zero_flag_rows_stage_the_present_box`, T3 `my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot` | VERIFIED · RANGE |
| `0x1501C04E` | `IDC_BUTTON_SMYROOM_GIFTBOX_EX5` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T2 `gift_list_5018_zero_flag_rows_stage_the_present_box`, T3 `my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot` | VERIFIED · RANGE |
| `0x1502102C` | `IDC_SCROLL_SMYROOM_MYBAG` | none · UNKNOWN | **NONE** | — | REFUTED · DEAD · `//`-commented token (ControlList lines 498, 503–506); ordinal 43 is the live bag cell `0x1560002C`; no arm in the dispatch case set and no image literal (ev_d79a6f52…) |
| `0x15200002` | `IDC_BUTTON_SMYROOM_BACK` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_00551870 (0x00551870) | **LIVE** | T3 `tier3_live_myroom_back_click_leaves_the_side_and_sends_5007_from_boot` | VERIFIED · HANDLED |
| `0x15200003` | `IDC_BUTTON_SMYROOM_GOSHOP` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_00478c50 (0x00478c50) | **LIVE** | T3 `tier3_live_myroom_goshop_click_mounts_the_shop_board_without_a_send_from_boot` | VERIFIED · HANDLED |
| `0x15200004` | `IDC_BUTTON_SMYROOM_ITEMSELL` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_0045b040 (0x0045b040) | **LIVE** | T3 `tier3_live_myroom_itemsell_click_asks_then_clears_the_worn_slot_from_boot` | VERIFIED · HANDLED |
| `0x15200005` | `IDC_BUTTON_SMYROOM_INSTRUMENT` | none · UNKNOWN | **SEAM** | T0 `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | OPEN · RANGE |
| `0x15200006` | `IDC_BUTTON_SMYROOM_HAIR` | none · UNKNOWN | **SEAM** | T0 `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | OPEN · RANGE |
| `0x15200007` | `IDC_BUTTON_SMYROOM_ARTICLE` | none · UNKNOWN | **SEAM** | T0 `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | OPEN · RANGE |
| `0x15200008` | `IDC_BUTTON_SMYROOM_GLOVES` | none · UNKNOWN | **SEAM** | T0 `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | OPEN · RANGE |
| `0x15200009` | `IDC_BUTTON_SMYROOM_NECKLACE` | none · UNKNOWN | **SEAM** | T0 `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | OPEN · RANGE |
| `0x1520000A` | `IDC_BUTTON_SMYROOM_JACKET` | none · UNKNOWN | **SEAM** | T0 `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | OPEN · RANGE |
| `0x1520000B` | `IDC_BUTTON_SMYROOM_PANTS` | none · UNKNOWN | **SEAM** | T0 `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | OPEN · RANGE |
| `0x1520000C` | `IDC_BUTTON_SMYROOM_GLASSES` | none · UNKNOWN | **SEAM** | T0 `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | OPEN · RANGE |
| `0x1520000D` | `IDC_BUTTON_SMYROOM_EARRING` | none · UNKNOWN | **SEAM** | T0 `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | OPEN · RANGE |
| `0x1520000E` | `IDC_BUTTON_SMYROOM_CLOTHINGART` | none · UNKNOWN | **SEAM** | T0 `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | OPEN · RANGE |
| `0x1520000F` | `IDC_BUTTON_SMYROOM_SHOES` | none · UNKNOWN | **SEAM** | T0 `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | OPEN · RANGE |
| `0x1520002F` | `IDC_BUTTON_SMYROOM_SMYBAGBAR` | none · UNKNOWN | **NONE** | — | REFUTED · DEAD · `//`-commented token (the exe's own line reader truncates a line at its first `//` and skips what is left, VA `0x40ab40`, so the exe stages what our parser stages; a stopped-state read of the live MyRoom carries no such entry and no such control — `~/scratch/rig-stopped-state-2/findings.md`); ordinal 46 is the live page-number digit `0x1550002F` that `FUN_004a9050` stamps from the page word (ev_f4a4d8d7…); no arm and no image literal (ev_d715bc74…) |
| `0x15200030` | `IDC_BUTTON_SMYROOM_SMYBAGRANGE` | none · UNKNOWN | **NONE** | — | REFUTED · DEAD · `//`-commented token (the exe's own line reader truncates a line at its first `//` and skips what is left, VA `0x40ab40`, so the exe stages what our parser stages; a stopped-state read of the live MyRoom carries no such entry and no such control — `~/scratch/rig-stopped-state-2/findings.md`); ordinal 47 is the live page-number digit `0x15500030` that `FUN_004a9050` stamps from the page word (ev_f4a4d8d7…); no arm and no image literal (ev_54eee1f4…) |
| `0x15200048` | `IDC_BUTTON_SMYROOM_GIFT_LEFT` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_004a8dc0 (0x004a8dc0) | **SEAM** | T0 `myroom_hand_session_walks_slots_bag_and_gifts` | OPEN · HANDLED |
| `0x15200049` | `IDC_BUTTON_SMYROOM_GIFT_RIGHT` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_004a8dc0 (0x004a8dc0) | **SEAM** | T0 `myroom_hand_session_walks_slots_bag_and_gifts` | OPEN · HANDLED |
| `0x15200058` | `IDC_BUTTON_SMYROOM_WEBABATAR` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_004a7010 (0x004a7010) | **SEAM** | T0 `myroom_webavatar_posts_the_exe_register_notice_without_a_browser_claim` | VERIFIED · HANDLED |
| `0x1520006B` | `IDC_BUTTON_SMYROOM_CONFERENCE` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `tier3_live_myroom_conference_click_posts_the_type_20_sheet_from_boot` | VERIFIED · HANDLED |
| `0x1520006C` | `IDC_BUTTON_SMYROOM_BAGSORT` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_004a4df0 (0x004a4df0) | **LIVE** | T3 `tier3_live_myroom_bagsort_click_sends_the_empty_5038_from_boot` | VERIFIED · HANDLED |
| `0x1520006D` | `IDC_BUTTON_SMYROOM_MESSENGER` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_004a9990 (0x004a9990) | **LIVE** | T3 `tier3_live_myroom_messenger_click_posts_the_no_connection_sheet_from_boot` | VERIFIED · HANDLED |
| `0x15203034` | `IDC_BUTTON_SMYROOM_INVENTORY` | FUN_004a3ee0 (0x0a3ee0) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `live_click_on_the_baked_status_badge_opens_the_status_plate_from_boot`, T1 `status_badge_press_toggles_the_status_plate_and_inventory_body` | VERIFIED · HANDLED |
| `0x1A019047` | `IDC_BUTTON_MY_EX1` | none · UNKNOWN | **SEAM** | T0 `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | OPEN · RANGE |
| `0x1A019048` | `IDC_BUTTON_MY_EX2` | none · UNKNOWN | **SEAM** | T0 `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | OPEN · RANGE |
| `0x1A019049` | `IDC_BUTTON_MY_EX3` | none · UNKNOWN | **SEAM** | T0 `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | OPEN · RANGE |
| `0x1A01904A` | `IDC_BUTTON_MY_EX4` | none · UNKNOWN | **SEAM** | T0 `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | OPEN · RANGE |
| `0x1A01904B` | `IDC_BUTTON_MY_EX5` | none · UNKNOWN | **SEAM** | T0 `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | OPEN · RANGE |
| `0x1A01904C` | `IDC_BUTTON_MY_EX6` | none · UNKNOWN | **SEAM** | T0 `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | OPEN · RANGE |
| `0x1A01904D` | `IDC_BUTTON_MY_EX7` | none · UNKNOWN | **SEAM** | T0 `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | OPEN · RANGE |
| `0x1A01904E` | `IDC_BUTTON_MY_EX8` | none · UNKNOWN | **SEAM** | T0 `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | OPEN · RANGE |
| `0x1A01904F` | `IDC_BUTTON_MY_EX9` | none · UNKNOWN | **SEAM** | T0 `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | OPEN · RANGE |
| `0x1A019050` | `IDC_BUTTON_MY_EX10` | none · UNKNOWN | **SEAM** | T0 `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | OPEN · RANGE |
| `0x1A019051` | `IDC_BUTTON_MY_EX11` | none · UNKNOWN | **SEAM** | T0 `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | OPEN · RANGE |
| `0x1A019052` | `IDC_BUTTON_MY_EX12` | none · UNKNOWN | **SEAM** | T0 `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | OPEN · RANGE |
| `0x2C200002` | `IDC_BUTTON_GIFT_OK` | FUN_0045a430 (0x05a430) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `tier3_live_gift_view_ok_press_reads_the_shown_message_from_boot`, T0 `gift_view_ok_chrome_closes_and_queues_the_0x12_0xc_message` | OPEN · HANDLED |
| `0x2C200003` | `IDC_BUTTON_GIFT_GOGIFTBOX` | FUN_0045a430 (0x05a430) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `tier3_live_gift_view_go_to_box_press_reenters_myroom_with_5006_from_boot`, T0 `gift_view_go_to_box_chrome_navigates_only_while_the_box_is_closed` | OPEN · HANDLED |
| `0x2C200004` | `IDC_BUTTON_GIFT_LEFT` | FUN_0045a430 (0x05a430) (file) → VA FUN_0045a620 (0x0045a620) | **LIVE** | T3 `tier3_live_gift_view_page_presses_step_and_hold_the_cursor_from_boot`, T0 `gift_view_left_chrome_on_the_first_page_keeps_the_cursor` | OPEN · HANDLED |
| `0x2C200005` | `IDC_BUTTON_GIFT_RIGHT` | FUN_0045a430 (0x05a430) (file) → VA FUN_0045a620 (0x0045a620) | **LIVE** | T3 `tier3_live_gift_view_page_presses_step_and_hold_the_cursor_from_boot`, T0 `gift_view_right_chrome_advances_the_page_and_refreshes_the_plates` | OPEN · HANDLED |

## Music Shop — 48 interactive ids (LIVE 27 · SEAM 18 · NONE 3)

| id | control | exe arm | class | guard | basis |
|---|---|---|---|---|---|
| `0x1A000000` | `IDC_STATE_MSHOP` | none · UNKNOWN | **NONE** | — | OPEN · DEAD · stager gate VA 0x48a134 (file 0x8a134) plus rect getter VA 0x548640; no `0x1A000000` literal in .text (ev_925e33d7…) |
| `0x1A01802D` | `IDC_BUTTON_MS_EX_1` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_005488f0 (0x005488f0) | **SEAM** | T0 `music_shop_row_pick_feedback_stages_cart_without_a_buy_wire` | OPEN · HANDLED |
| `0x1A01802E` | `IDC_BUTTON_MS_EX_2` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_005488f0 (0x005488f0) | **SEAM** | T0 `music_shop_row_pick_feedback_stages_cart_without_a_buy_wire` | OPEN · RANGE |
| `0x1A01802F` | `IDC_BUTTON_MS_EX_3` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_005488f0 (0x005488f0) | **SEAM** | T0 `music_shop_row_pick_feedback_stages_cart_without_a_buy_wire` | OPEN · RANGE |
| `0x1A018030` | `IDC_BUTTON_MS_EX_4` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_005488f0 (0x005488f0) | **SEAM** | T0 `music_shop_row_pick_feedback_stages_cart_without_a_buy_wire` | OPEN · RANGE |
| `0x1A018031` | `IDC_BUTTON_MS_EX_5` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_005488f0 (0x005488f0) | **SEAM** | T0 `music_shop_row_pick_feedback_stages_cart_without_a_buy_wire` | OPEN · RANGE |
| `0x1A01B060` | `IDC_BUTTON_MSHOP_CART_EX1` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_musicshop_cart_row_removes_the_picked_song_from_boot` | VERIFIED · HANDLED |
| `0x1A01B061` | `IDC_BUTTON_MSHOP_CART_EX2` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot` | VERIFIED · RANGE |
| `0x1A01B062` | `IDC_BUTTON_MSHOP_CART_EX3` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot` | VERIFIED · RANGE |
| `0x1A01B063` | `IDC_BUTTON_MSHOP_CART_EX4` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot` | VERIFIED · RANGE |
| `0x1A01B064` | `IDC_BUTTON_MSHOP_CART_EX5` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot` | VERIFIED · RANGE |
| `0x1A200003` | `IDC_BUTTON_MSHOP_OPENVIEW` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_musicshop_openview_clears_the_painted_preview_plate_from_boot` | VERIFIED · HANDLED |
| `0x1A200008` | `IDC_BUTTON_MSHOP_EXIT` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_00551870 (0x00551870) | **LIVE** | T3 `tier3_live_musicshop_exit_sends_one_empty_5007_from_boot`, T0 `music_shop_exit_cues_the_pinned_back_slot` | VERIFIED · HANDLED |
| `0x1A200009` | `IDC_BUTTON_MSHOP_CASHFILLUP` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_music_shop_search_and_cashfillup_presses_follow_the_exe_arms_tier3` | OPEN · HANDLED |
| `0x1A20000A` | `IDC_BUTTON_MSHOP_MSALL_LEFT` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `live_music_shop_buy_sends_one_5015_and_sort_pager_stay_wire_quiet`, T0 `music_shop_msall_left_wraps_and_right_clamps_without_a_wire` | VERIFIED · HANDLED |
| `0x1A20000B` | `IDC_BUTTON_MSHOP_MSALL_RIGHT` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **SEAM** | T0 `music_shop_msall_left_wraps_and_right_clamps_without_a_wire` | VERIFIED · HANDLED |
| `0x1A20000C` | `IDC_BUTTON_MSHOP_MYALL_LEFT` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_004cfe10 (0x004cfe10) | **SEAM** | T0 `music_shop_myall_left_wraps_and_right_clamps_across_owned_pages` | VERIFIED · HANDLED |
| `0x1A20000D` | `IDC_BUTTON_MSHOP_MYALL_RIGHT` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_004cfe10 (0x004cfe10) | **SEAM** | T0 `music_shop_myall_left_wraps_and_right_clamps_across_owned_pages` | VERIFIED · HANDLED |
| `0x1A20000E` | `IDC_BUTTON_MSHOP_DOWN_START` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_004f7a10 (0x004f7a10) | **LIVE** | T3 `tier3_live_musicshop_download_confirm_and_cancel_from_boot` | VERIFIED · HANDLED |
| `0x1A20000F` | `IDC_BUTTON_MSHOP_DOWN_CANCEL` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_004f7a10 (0x004f7a10) | **LIVE** | T3 `tier3_live_musicshop_download_confirm_and_cancel_from_boot` | VERIFIED · HANDLED |
| `0x1A200016` | `IDC_BUTTON_MSHOP_MY_TITLE` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_004d2660 (0x004d2660) | **SEAM** | T0 `music_shop_my_title_sort_toggles_direction_on_the_second_press` | VERIFIED · HANDLED |
| `0x1A200017` | `IDC_BUTTON_MSHOP_MY_PLAYTIME` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_004d2660 (0x004d2660) | **SEAM** | T0 `music_shop_owned_header_flips_the_new_keys_direction_word` | VERIFIED · HANDLED |
| `0x1A200018` | `IDC_BUTTON_MSHOP_MY_DOWNSTATUS` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_004d2660 (0x004d2660) | **SEAM** | T0 `music_shop_owned_header_flips_the_new_keys_direction_word` | VERIFIED · HANDLED |
| `0x1A20005D` | `IDC_BUTTON_MSHOP_BUYITEM` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_music_shop_buy_sends_one_5015_and_sort_pager_stay_wire_quiet`, T0 `music_shop_row_pick_stages_the_cart_and_cart_buy_sends_one_empty_5015` | VERIFIED · HANDLED |
| `0x1A20005E` | `IDC_BUTTON_MSHOP_MYCART_LEFT` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_004cf960 (0x004cf960) | **LIVE** | T3 `tier3_live_musicshop_cart_pager_wraps_left_and_clamps_right_from_boot` | VERIFIED · HANDLED |
| `0x1A20005F` | `IDC_BUTTON_MSHOP_MYCART_RIGHT` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0053bbb0 (0x0053bbb0) | **LIVE** | T3 `tier3_live_musicshop_cart_pager_wraps_left_and_clamps_right_from_boot` | VERIFIED · HANDLED |
| `0x1A200073` | `IDC_BUTTON_MSHOP_GIFTITEM` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `tier3_live_musicshop_gift_item_sends_one_5015_as_mode_two_from_boot` | VERIFIED · HANDLED |
| `0x1A20007A` | `IDC_BUTTON_MSHOP_MUSICDELETE` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_004fbd10 (0x004fbd10) | **LIVE** | T3 `tier3_live_musicshop_music_delete_asks_then_clears_owned_marks_from_boot` | VERIFIED · HANDLED |
| `0x1A20007C` | `IDC_BUTTON_MSHOP_SEARCH` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `live_music_shop_search_and_cashfillup_presses_follow_the_exe_arms_tier3`, T3 `tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot` | OPEN · HANDLED |
| `0x1A20007D` | `IDC_BUTTON_MSHOP_TOP100` | none · UNKNOWN | **SEAM** | T0 `music_shop_top100_arm_stages_eight_rects_and_answer_each_press` | OPEN · PORTED |
| `0x1A20007E` | `IDC_BUTTON_MSHOP_MS_3KEY` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **SEAM** | T0 `music_shop_sort_and_pager_answer_their_staged_buttons` | OPEN · HANDLED |
| `0x1A20007F` | `IDC_BUTTON_MSHOP_MS_7KEY` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **SEAM** | T0 `music_shop_sort_and_pager_answer_their_staged_buttons` | OPEN · PORTED |
| `0x1A200080` | `IDC_BUTTON_MSHOP_MS_TITLE` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **SEAM** | T0 `music_shop_sort_and_pager_answer_their_staged_buttons` | OPEN · HANDLED |
| `0x1A200081` | `IDC_BUTTON_MSHOP_MS_DIFF` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **SEAM** | T0 `music_shop_sort_and_pager_answer_their_staged_buttons` | OPEN · HANDLED |
| `0x1A200082` | `IDC_BUTTON_MSHOP_MS_BPM` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **SEAM** | T0 `music_shop_sort_and_pager_answer_their_staged_buttons` | OPEN · HANDLED |
| `0x1A200083` | `IDC_BUTTON_MSHOP_MS_PRICE` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **SEAM** | T0 `music_shop_sort_and_pager_answer_their_staged_buttons` | OPEN · HANDLED |
| `0x1A200084` | `IDC_BUTTON_MSHOP_SELECTALL` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_004cd310 (0x004cd310) | **LIVE** | T3 `tier3_live_musicshop_select_all_marks_then_clears_owned_rows_from_boot` | VERIFIED · HANDLED |
| `0x1A200087` | `IDC_BUTTON_MSHOP_CONFERENCE` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `tier3_live_musicshop_conference_posts_the_type_twenty_notice_from_boot` | VERIFIED · HANDLED |
| `0x1A200088` | `IDC_BUTTON_MSHOP_MESSENGER` | FUN_004c7f70 (0x0c7f70) (file) → VA FUN_004d6890 (0x004d6890) | **LIVE** | T3 `tier3_live_musicshop_messenger_posts_both_pinned_branch_notices_from_boot` | VERIFIED · HANDLED |
| `0x1A201010` | `IDC_BUTTON_MSHOP_MS_NEW` | FUN_004c7f70 (0x0c7f70) (file) → tier arm VA 0x004c9f8f | **LIVE** | T3 `tier3_live_musicshop_new_plate_selects_tier_zero_from_boot`, T0 `new_tier_button_stores_tier_zero_and_keeps_the_plate_caption_free` | VERIFIED · PORTED · the family branch admits the base code: `CMP` against `0x1a201015` at VA 0x4c801b (file 0xc801b), `JA` out at VA 0x4c8025, `CMP` against `0x1a201010` at VA 0x4c8027 (file 0xc8027), `JNC` to the arm at VA 0x4c8031 → VA 0x4c9f8f. The arm stores `code - 0x1a201010` at the tier word `+0x14e` (byte `+0x538`, VA 0x4ca0a2), so NEW stores tier 0, zeroes the page word `+0x9c` (VA 0x4ca0ae) and the search flag `+0x220` (VA 0x4ca0be), frames the four box plates at tier + 1 and rebuilds the rows through `FUN_004d3cc0`/`FUN_004d4b10`. The tooltip-text slot `FUN_004ca820` (VA 0x4ca820, file 0xca820, class vtable `+0x44` at VA 0x64a560) excludes it too (`JC` to its tail below `0x1a201011` at VA 0x4ca84c) and owns no literal for the base code, so the NEW plate paints no caption and no hover hint, and our port posts none. That slot is a tooltip provider, not a plate caption (`kind 4` through the shared adapter `FUN_0048c130`; painter `FUN_00513c60` is the floating tooltip window) — #1225. Evidence `ev_aecc73f7…`, `ev_06e68537…`, `ev_ded20a06…`, `ev_09d3fa9d…`, `ev_b298c0f4…`; reads and red proofs in `docs/parity/musicshop-live-input-statics.md` § sixth wave |
| `0x1A201011` | `IDC_BUTTON_MSHOP_MS_GOLD` | FUN_004ca820 (0x0ca820) (file) → VA FUN_00513c60 (0x00513c60) | **LIVE** | T3 `live_music_shop_tier_buttons_rebuild_the_rows_from_boot` | OPEN · PORTED |
| `0x1A201012` | `IDC_BUTTON_MSHOP_MS_BLACK` | FUN_004ca820 (0x0ca820) (file) → VA FUN_00513c60 (0x00513c60) | **LIVE** | T3 `live_music_shop_tier_buttons_rebuild_the_rows_from_boot` | OPEN · PORTED |
| `0x1A201013` | `IDC_BUTTON_MSHOP_MS_BLUE` | FUN_004ca820 (0x0ca820) (file) → VA FUN_00513c60 (0x00513c60) | **LIVE** | T3 `live_music_shop_tier_buttons_rebuild_the_rows_from_boot` | OPEN · PORTED |
| `0x1A201014` | `IDC_BUTTON_MSHOP_MS_RED` | FUN_004ca820 (0x0ca820) (file) → VA FUN_00513c60 (0x00513c60) | **LIVE** | T3 `live_music_shop_tier_buttons_rebuild_the_rows_from_boot` | OPEN · PORTED |
| `0x1A201015` | `IDC_BUTTON_MSHOP_MS_SILVER` | FUN_004ca820 (0x0ca820) (file) → VA FUN_00513c60 (0x00513c60) | **LIVE** | T3 `live_music_shop_tier_buttons_rebuild_the_rows_from_boot` | OPEN · PORTED |
| `0x1A30007B` | `IDC_EDIT_MSHOP_SEARCH` | none (EDIT: no case; read by FUN_004c7f70 case `0x1a20007c` via VA FUN_00517fb0) | **LIVE** | T3 `tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot` | OPEN · PORTED |
| `0x1A502074` | `IDC_BUTTON_MSHOP_SHOWALL` | none · UNKNOWN | **NONE** | — | OPEN · DEAD |
| `0x1A502075` | `IDC_BUTTON_MSHOP_SHOWNOTBUY` | none · UNKNOWN | **NONE** | — | OPEN · DEAD |

## Item Shop — 87 interactive ids (LIVE 63 · SEAM 11 · NONE 13)

| id | control | exe arm | class | guard | basis |
|---|---|---|---|---|---|
| `0x14000000` | `IDC_STATE_SHOP` | none · UNKNOWN | **NONE** | — | OPEN · DEAD · stager gate VA 0x48a134 (file 0x8a134) plus rect getter VA 0x548640; no `0x14000000` literal in .text (ev_6485e4bd…) |
| `0x1401B076` | `IDC_BUTTON_SSHOP_CART_EX1` | FUN_00499760 (0x099760) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_itemshop_cart_rows_one_and_two_evict_their_records_from_boot` | VERIFIED · HANDLED |
| `0x1401B077` | `IDC_BUTTON_SSHOP_CART_EX2` | FUN_00499760 (0x099760) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_itemshop_cart_rows_one_and_two_evict_their_records_from_boot` | VERIFIED · RANGE |
| `0x1401B078` | `IDC_BUTTON_SSHOP_CART_EX3` | FUN_00499760 (0x099760) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_itemshop_cart_rows_three_to_five_evict_their_records_from_boot` | VERIFIED · RANGE |
| `0x1401B079` | `IDC_BUTTON_SSHOP_CART_EX4` | FUN_00499760 (0x099760) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_itemshop_cart_rows_three_to_five_evict_their_records_from_boot` | VERIFIED · RANGE |
| `0x1401B07A` | `IDC_BUTTON_SSHOP_CART_EX5` | FUN_00499760 (0x099760) (file) → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_itemshop_cart_rows_three_to_five_evict_their_records_from_boot` | VERIFIED · RANGE |
| `0x1401D088` | `IDC_BUTTON_SSHOP_SETITEM_EX1` | FUN_00499760 (0x099760) (file) → arm VA 0x49b1f7 → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_itemshop_setitem_ex1_press_is_silent_from_boot` | VERIFIED · HANDLED · slot 0 of the `+0x148` table; the stopped-state read of the live entry face measured this card's own `CCBtnSetItem` control (array slot 126, object `0x57104b8`, data flag `+0x6c` = 1, item word `+0x74` = 1541, mode `+0x70` = 0) and chapter `+0x148` slot 0 = 1541, so a press reaches the arm and ends at the mode-0 epilogue (rig read 2026-12-06, `~/scratch/rig-stopped-state-2/findings.md`; the sixth wave's "no control" basis was a read artefact, refuted in `docs/parity/itemshop-live-input-statics.md` § tenth wave) |
| `0x1401D089` | `IDC_BUTTON_SSHOP_SETITEM_EX2` | FUN_00499760 (0x099760) (file) → arm VA 0x49b1f7 → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_itemshop_setitem_ex2_press_is_silent_from_boot` | VERIFIED · HANDLED · same arm and the same measured control basis as EX1 (array slot 127, object `0x5710548`, data flag 1, item word 1540, mode 0), slot 1 of the `+0x148` table |
| `0x1401D08A` | `IDC_BUTTON_SSHOP_SETITEM_EX3` | FUN_00499760 (0x099760) (file) → arm VA 0x49b1f7 → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_itemshop_setitem_ex3_press_is_silent_from_boot` | VERIFIED · HANDLED · the entry face carries this control with mode word `+0x70` = 0, so the arm leaves through the epilogue at VA `0x49bfc0` with no store, notice, send or repaint (rig read 2026-12-06) |
| `0x1401D08B` | `IDC_BUTTON_SSHOP_SETITEM_EX4` | FUN_00499760 (0x099760) (file) → arm VA 0x49b1f7 → VA FUN_0048bcf0 (0x0048bcf0) | **LIVE** | T3 `tier3_live_itemshop_setitem_ex4_press_is_silent_from_boot` | VERIFIED · HANDLED · same arm and mode-0 default path as EX3, slot 3 of the `+0x148` table |
| `0x14022047` | `IDC_SCROLL_SSHOP_ITEM` | FUN_0049c640 (0x09c640) (file) → VA FUN_0049ee90 (0x0049ee90) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T3 `tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · HANDLED · the two arms now spend a delta the drag produces: the strip press arms the composite's held word, cursor motion moves the row offset by `2 * delta`, and the leg drives press, motion and release from boot. The arms' own clamps are ported; the forward reset is unreachable with the authored span (`docs/parity/itemshop-live-input-statics.md` § twelfth wave) |
| `0x14023048` | `IDC_SCROLL_SSHOP_MYBAG` | none · UNKNOWN | **NONE** | — | REFUTED · DEAD |
| `0x14200002` | `IDC_BUTTON_SSHOP_BACK` | FUN_00499760 (0x099760) (file) → VA FUN_00551870 (0x00551870) | **LIVE** | T3 `tier3_live_itemshop_static_back_sends_the_empty_5007_from_boot`, T0 `item_shop_back_sends_the_empty_5007_exit` | VERIFIED · HANDLED |
| `0x14200003` | `IDC_BUTTON_SSHOP_GOMYROOM` | FUN_00499760 (0x099760) (file) → VA FUN_00551870 (0x00551870) | **LIVE** | T3 `live_shop_go_myroom_enters_myroom_without_an_exit_send`, T0 `item_shop_go_myroom_enters_myroom_without_an_exit_send` | VERIFIED · HANDLED |
| `0x14200004` | `IDC_BUTTON_SSHOP_CHARGEMONEY` | FUN_00499760 (0x099760) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `tier3_live_itemshop_charge_plate_paints_the_b8_web_chrome_from_boot` | VERIFIED · HANDLED |
| `0x14200005` | `IDC_BUTTON_SSHOP_ITEMVACATE` | FUN_00499760 (0x099760) (file) → VA FUN_0045b040 (0x0045b040) | **LIVE** | T3 `tier3_live_itemshop_vacate_posts_the_type_two_notice_from_boot` | VERIFIED · HANDLED |
| `0x14200008` | `IDC_BUTTON_SSHOP_PLANET_UP` | FUN_00499760 (0x099760) (file) → VA FUN_0042f5a0 (0x0042f5a0) | **LIVE** | T3 `tier3_live_itemshop_planet_arrows_step_the_staged_theme_from_boot` | VERIFIED · HANDLED |
| `0x14200009` | `IDC_BUTTON_SSHOP_PLANET_DOWN` | FUN_00499760 (0x099760) (file) → VA FUN_0042f5a0 (0x0042f5a0) | **LIVE** | T3 `tier3_live_itemshop_planet_arrows_step_the_staged_theme_from_boot` | VERIFIED · HANDLED |
| `0x14200018` | `IDC_BUTTON_SSHOP_ITEMBUY1` | FUN_00499760 (0x099760) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `live_repeated_row_picks_append_cart_rows_from_boot`, T3 `tier3_live_itemshop_row_pick_stages_the_class_currency_from_boot`, T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `a_repeated_row_pick_appends_a_fresh_cart_record`, T0 `row_pick_stages_the_cart_record_the_catalog_class_allows`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · HANDLED |
| `0x14200019` | `IDC_BUTTON_SSHOP_ITEMBUY2` | FUN_00499760 (0x099760) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `live_repeated_row_picks_append_cart_rows_from_boot`, T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · HANDLED |
| `0x1420001A` | `IDC_BUTTON_SSHOP_ITEMBUY3` | FUN_00499760 (0x099760) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `live_repeated_row_picks_append_cart_rows_from_boot`, T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420001B` | `IDC_BUTTON_SSHOP_ITEMBUY4` | FUN_00499760 (0x099760) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `live_repeated_row_picks_append_cart_rows_from_boot`, T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420001C` | `IDC_BUTTON_SSHOP_ITEMBUY5` | FUN_00499760 (0x099760) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `live_repeated_row_picks_append_cart_rows_from_boot`, T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420001D` | `IDC_BUTTON_SSHOP_ITEMBUY6` | FUN_00499760 (0x099760) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `live_repeated_row_picks_append_cart_rows_from_boot`, T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420001E` | `IDC_BUTTON_SSHOP_ITEMBUY7` | FUN_00499760 (0x099760) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `live_repeated_row_picks_append_cart_rows_from_boot`, T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420001F` | `IDC_BUTTON_SSHOP_ITEMBUY8` | FUN_00499760 (0x099760) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `live_repeated_row_picks_append_cart_rows_from_boot`, T3 `tier3_live_itemshop_row_pick_stages_the_class_currency_from_boot`, T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `row_pick_stages_the_cart_record_the_catalog_class_allows`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x14200020` | `IDC_BUTTON_SSHOP_ITEMGIFT1` | none · UNKNOWN | **NONE** | — | OPEN · DEAD · cited-guard-absent |
| `0x14200021` | `IDC_BUTTON_SSHOP_ITEMGIFT2` | none · UNKNOWN | **NONE** | — | OPEN · DEAD · cited-guard-absent |
| `0x14200022` | `IDC_BUTTON_SSHOP_ITEMGIFT3` | none · UNKNOWN | **NONE** | — | OPEN · DEAD · cited-guard-absent |
| `0x14200023` | `IDC_BUTTON_SSHOP_ITEMGIFT4` | none · UNKNOWN | **NONE** | — | OPEN · DEAD · cited-guard-absent |
| `0x14200024` | `IDC_BUTTON_SSHOP_ITEMGIFT5` | none · UNKNOWN | **NONE** | — | OPEN · DEAD · cited-guard-absent |
| `0x14200025` | `IDC_BUTTON_SSHOP_ITEMGIFT6` | none · UNKNOWN | **NONE** | — | OPEN · DEAD · cited-guard-absent |
| `0x14200026` | `IDC_BUTTON_SSHOP_ITEMGIFT7` | none · UNKNOWN | **NONE** | — | OPEN · DEAD · cited-guard-absent |
| `0x14200027` | `IDC_BUTTON_SSHOP_ITEMGIFT8` | none · UNKNOWN | **NONE** | — | OPEN · DEAD · cited-guard-absent |
| `0x14200048` | `IDC_BUTTON_SSHOP_SITEMLEFT` | none · UNKNOWN | **SEAM** | T0 `shop_arrow_presses_step_the_offset_and_hold_at_both_range_ends` | VERIFIED · PORTED |
| `0x14200049` | `IDC_BUTTON_SSHOP_SITEMRIGHT` | none · UNKNOWN | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · PORTED |
<<<<<<< HEAD
| `0x1420004A` | `IDC_BUTTON_SSHOP_SITEMBAR` | none · UNKNOWN | **LIVE** | T3 `tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot` | VERIFIED · PORTED · scroll-composite press pump and motion tick read in `docs/pins/control-screening.tsv` row `0x1420004A`; the leg presses the staged thumb centre from boot and pins that the press takes the track branch and grabs the value to the forwarded cursor (`(x + 1, y)`), which is what the exe does. The ported drag replaces the old half-strip page step the exe refutes. OPEN tail: the step double quotient; the `+0x16c` column word is settled (`docs/parity/itemshop-live-input-statics.md` § thirteenth wave) |
=======
| `0x1420004A` | `IDC_BUTTON_SSHOP_SITEMBAR` | none · UNKNOWN | **LIVE** | T3 `tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot` | VERIFIED · PORTED · scroll-composite press pump and motion tick read in `docs/pins/control-screening.tsv` row `0x1420004A`; the leg presses the staged thumb centre from boot and pins that a press arms the drag and moves no row. The ported drag replaces the old half-strip page step the exe refutes. The arrow step double `+0xc8` is ported in the thirteenth wave (`ShopScrollSpans::pixels_per_unit` / `arrow_units`; one press moves one value unit), and `+0x16c` stays OPEN |
>>>>>>> ab64acc (docs(shop): pin the arrow step double in wave thirteen of the item-shop statics)
| `0x1420004B` | `IDC_BUTTON_SSHOP_SITEMRANGE` | none · UNKNOWN | **LIVE** | T3 `tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot` | VERIFIED · PORTED · scroll-composite press pump and motion tick read in `docs/pins/control-screening.tsv` row `0x1420004B`; the leg presses the track child's quarters (staged relative to the strip, so the leg adds the parent origin) and pins the armed drag, the `2 * delta` motion, both track-edge rejections and both range ends. Same OPEN tail as `0x1420004A` |
| `0x1420004C` | `IDC_BUTTON_SSHOP_BAGLEFT` | FUN_00499760 (0x099760) (file) → VA FUN_0049fa80 (0x0049fa80) | **SEAM** | T0 `shop_bag_pager_turns_over_staged_owned_inventory` | OPEN · HANDLED |
| `0x1420004E` | `IDC_BUTTON_SSHOP_SMYBAGRIGHT` | none · UNKNOWN | **NONE** | — | REFUTED · DEAD |
| `0x1420004F` | `IDC_BUTTON_SSHOP_SMYBAGBAR` | none · UNKNOWN | **NONE** | — | REFUTED · DEAD |
| `0x14200050` | `IDC_BUTTON_SSHOP_SMYBAGRANGE` | none · UNKNOWN | **NONE** | — | REFUTED · DEAD |
| `0x14200064` | `IDC_BUTTON_SSHOP_ITEMPRE1` | FUN_00499760 (0x099760) (file) → VA FUN_0052dba0 (0x0052dba0) | **SEAM** | T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · HANDLED |
| `0x14200065` | `IDC_BUTTON_SSHOP_ITEMPRE2` | FUN_00499760 (0x099760) (file) → VA FUN_0052dba0 (0x0052dba0) | **SEAM** | T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x14200066` | `IDC_BUTTON_SSHOP_ITEMPRE3` | FUN_00499760 (0x099760) (file) → VA FUN_0052dba0 (0x0052dba0) | **SEAM** | T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x14200067` | `IDC_BUTTON_SSHOP_ITEMPRE4` | FUN_00499760 (0x099760) (file) → VA FUN_0052dba0 (0x0052dba0) | **SEAM** | T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x14200068` | `IDC_BUTTON_SSHOP_ITEMPRE5` | FUN_00499760 (0x099760) (file) → VA FUN_0052dba0 (0x0052dba0) | **SEAM** | T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x14200069` | `IDC_BUTTON_SSHOP_ITEMPRE6` | FUN_00499760 (0x099760) (file) → VA FUN_0052dba0 (0x0052dba0) | **SEAM** | T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420006A` | `IDC_BUTTON_SSHOP_ITEMPRE7` | FUN_00499760 (0x099760) (file) → VA FUN_0052dba0 (0x0052dba0) | **SEAM** | T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420006B` | `IDC_BUTTON_SSHOP_ITEMPRE8` | FUN_00499760 (0x099760) (file) → VA FUN_0052dba0 (0x0052dba0) | **SEAM** | T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420006C` | `IDC_BUTTON_SSHOP_ITEMBACK` | FUN_00499760 (0x099760) (file) → VA FUN_00540500 (0x00540500) | **SEAM** | T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · HANDLED |
| `0x14200070` | `IDC_BUTTON_SSHOP_BUYITEM` | FUN_00499760 (0x099760) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `live_boot_cart_row_buy_paints_the_native_message_sheet`, T3 `live_cart_buy_plate_follows_the_face_flag_and_an_empty_click_is_silent` | VERIFIED · HANDLED |
| `0x14200071` | `IDC_BUTTON_SSHOP_GIFTITEM` | FUN_00499760 (0x099760) (file) → VA FUN_00556680 (0x00556680) | **LIVE** | T3 `tier3_live_itemshop_gift_confirm_sends_the_empty_5015_from_boot` | VERIFIED · HANDLED |
| `0x14200072` | `IDC_BUTTON_SSHOP_MYCART_LEFT` | FUN_00499760 (0x099760) (file) → VA FUN_004a1580 (0x004a1580) | **LIVE** | T3 `tier3_live_itemshop_cart_arrows_step_the_staged_pager_from_boot` | VERIFIED · HANDLED |
| `0x14200073` | `IDC_BUTTON_SSHOP_MYCART_RIGHT` | FUN_00499760 (0x099760) (file) → VA FUN_0053bbb0 (0x0053bbb0) | **LIVE** | T3 `tier3_live_itemshop_cart_arrows_step_the_staged_pager_from_boot` | VERIFIED · HANDLED |
| `0x14200099` | `IDC_BUTTON_SSHOP_EXTMENU_ON` | FUN_00499760 (0x099760) (file) → VA FUN_00411e60 (0x00411e60) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · HANDLED |
| `0x142000B6` | `IDC_BUTTON_SSHOP_CONFERENCE` | FUN_00499760 (0x099760) (file) → VA FUN_00478c90 (0x00478c90) | **LIVE** | T3 `tier3_live_itemshop_conference_posts_the_type_20_notice_from_boot` | VERIFIED · HANDLED |
| `0x142000B7` | `IDC_BUTTON_SSHOP_BAGSORT` | FUN_00499760 (0x099760) (file) → inline | **LIVE** | T3 `tier3_live_itemshop_bagsort_sends_the_empty_5038_from_boot` | VERIFIED · HANDLED |
| `0x142000B8` | `IDC_BUTTON_SSHOP_MESSENGER` | FUN_00499760 (0x099760) (file) → VA FUN_004a3060 (0x004a3060) | **LIVE** | T3 `tier3_live_itemshop_messenger_posts_the_available_notice_from_boot` | VERIFIED · HANDLED |
| `0x1420100A` | `IDC_BUTTON_SSHOP_SET` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · HANDLED |
| `0x1420100B` | `IDC_BUTTON_SSHOP_FASHION` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420100C` | `IDC_BUTTON_SSHOP_ACCESSORY` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420100D` | `IDC_BUTTON_SSHOP_BEAUTY` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420100E` | `IDC_BUTTON_SSHOP_INSTRUMENT` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420109B` | `IDC_BUTTON_SSHOP_EXTMENU_ALL` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · HANDLED |
| `0x1420109C` | `IDC_BUTTON_SSHOP_EXTMENU_NORMAL` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420109D` | `IDC_BUTTON_SSHOP_EXTMENU_AQUA` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420109E` | `IDC_BUTTON_SSHOP_EXTMENU_ELETEN` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x1420109F` | `IDC_BUTTON_SSHOP_EXTMENU_GRAFFITI` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x142010A0` | `IDC_BUTTON_SSHOP_EXTMENU_BIKINI` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x142010A1` | `IDC_BUTTON_SSHOP_EXTMENU_CRUSH` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x142010A2` | `IDC_BUTTON_SSHOP_EXTMENU_WONDERLAND` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x142010A3` | `IDC_BUTTON_SSHOP_EXTMENU_MEGANUT` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x142010A4` | `IDC_BUTTON_SSHOP_EXTMENU_CRYSTAL` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x142010A5` | `IDC_BUTTON_SSHOP_EXTMENU_DRACONIC` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x142010A6` | `IDC_BUTTON_SSHOP_EXTMENU_EVENT` | FUN_00498bc0 (0x098bc0) (file) → VA FUN_0048c810 (0x0048c810) | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x14202006` | `IDC_BUTTON_SSHOP_GIRL` | FUN_00499760 (0x099760) (file) → VA FUN_00551870 (0x00551870) | **LIVE** | T3 `tier3_live_itemshop_girl_tab_writes_the_byte_from_boot` | VERIFIED · HANDLED |
| `0x14202007` | `IDC_BUTTON_SSHOP_BOY` | FUN_00499760 (0x099760) (file) → VA FUN_00551870 (0x00551870) | **LIVE** | T3 `tier3_live_itemshop_boy_face_takes_the_shared_rect_after_the_girl_press` + T3 `tier3_live_itemshop_boy_face_is_live_for_a_male_record_from_boot` | VERIFIED · HANDLED · GIRL and BOY stage the same rect `(363,16,40,27)` but have their own rect slots (ordinals 6/7) and their own `+0x24` flag: the press walk (`FUN_00546bc0`, VA `0x5470fe`) skips the face whose flag is zero, the arms hand the other face the press (`FUN_0049ff10`, VA `0x49a3f3`/`0x49a4df`), and the entry picks the face from the record gender byte at object `+0x60` (`FUN_004984d0`, VA `0x4986c4`/`0x498778`); see `docs/parity/itemshop-live-input-statics.md` §17-20 |
| `0x14208012` | `IDC_BUTTON_SSHOP_SUBMENU1` | none · UNKNOWN | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x14208013` | `IDC_BUTTON_SSHOP_SUBMENU2` | none · UNKNOWN | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x14208014` | `IDC_BUTTON_SSHOP_SUBMENU3` | none · UNKNOWN | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x14208015` | `IDC_BUTTON_SSHOP_SUBMENU4` | none · UNKNOWN | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x14208016` | `IDC_BUTTON_SSHOP_SUBMENU5` | none · UNKNOWN | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x14208017` | `IDC_BUTTON_SSHOP_SUBMENU6` | none · UNKNOWN | **LIVE** | T3 `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot`, T0 `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | VERIFIED · RANGE |
| `0x82200002` | `IDC_BUTTON_SHOPPINGBAG_ADD_GEM` | FUN_0045da70 (0x05da70) (file) → VA FUN_0049c960 (0x0049c960) | **LIVE** | T3 `tier3_live_itemshop_add_sheet_gem_button_adds_a_gem_record_from_boot` | VERIFIED · HANDLED · the class-3 row pick mounts the sheet (`CDShoppingBagAdd`, pump case 16 at VA `0x476d5c`) and the GEM button forwards mode `2`: one local gem-currency cart record, sheet closed by the handler's type-`0x64` notice, no opcode (ninth wave, `docs/parity/itemshop-live-input-statics.md` §23-24) |
| `0x82200003` | `IDC_BUTTON_SHOPPINGBAG_ADD_CASH` | FUN_0045da70 (0x05da70) (file) → VA FUN_0049c960 (0x0049c960) | **LIVE** | T3 `tier3_live_itemshop_add_sheet_cash_button_adds_a_won_record_from_boot` | VERIFIED · HANDLED · same handler, mode `3` → one local won-currency record (currency `'C'` through `FUN_0053ad10`), sheet closed, no opcode (§24) |
| `0x82200004` | `IDC_BUTTON_SHOPPINGBAG_ADD_CANCEL` | FUN_0045da70 (0x05da70) (file) → VA FUN_0049c960 (0x0049c960) | **LIVE** | T3 `tier3_live_itemshop_add_sheet_cancel_adds_nothing_from_boot` | VERIFIED · HANDLED · mode `0` matches neither add branch and `FUN_0048c360` returns at once: cancel adds nothing and the handler's type-`0x64` notice only closes the sheet; the closed sheet hands the board back (§24) |

## Conversion log

- Room, `room-live-guards-2b` lane: `0x24200002`
  (create-sheet CREATE) and `0x24200003` (create-sheet CANCEL) moved
  from `NONE` to `LIVE`; `0x2420B004` (create-sheet NORMAL mode) moved
  from `SEAM` to `LIVE`. Three tier-3 guards boot to the Room board,
  press the staged CREATE chrome rect and then drive the parsed
  `Dialog_CreateRoom` rects: one 2004 with the dialog title and both
  mode bytes, a cancel that leaves the bare board and hands the
  keyboard back to the chat edit, and a mode press that resets the key
  word to the exe's untouched sentinel. `0x1320100F`/`0x13201010`
  stay `NONE` as cited negatives (the exe relights the ALL tab) and
  `0x13201011` stays `NONE` because the whisper sheet mount is not
  ported. Fresh exe reads, offsets, evidence ids and the three run
  mutation proofs are in `docs/parity/room-live-input-statics.md`.

- Room, `room-live-guards-3b` lane: `0x13201011` (chat tab WHISPER)
  moved from `NONE` to `LIVE`, and `0x13200017`/`0x13200018` (chat strip
  SCROLLUP/SCROLLDOWN) moved from `NONE · DEAD` to `LIVE · HANDLED`.
  The WHISPER press now lights its tab, zeroes the room chat draft and
  mounts the parked `DIALOG_WHISPER` peer picker; OK closes it only for
  a 1..20-byte nickname and CANCEL closes it, with no wire frame on
  either arm. The two scroll arrows are not exe-dead: their codes never
  appear in `.text`, because the chat scrollbar control object owns both
  rects and its two parent-notify methods (then read as slots 6 and 7 of
  a table at VA `0x647c00`; the wave-4 lane corrected the anchor to
  `0x647bc4`, where they are slots 21 and 22 — see the bullet below)
  step the staged list. `0x13200019`/`0x1320001a` stayed `DEAD`
  (track/thumb unread) and `0x1320100E`/`0x1320100F`/`0x13201010` stayed
  `NONE` (their only effect is the cursor word `+0x78`).
  Fresh exe reads, offsets, evidence ids, the port notes, the five run
  mutation proofs and the OPEN steps are in
  `docs/parity/room-live-input-statics.md`.

- Room, `room-live-guards-4b` lane: `0x1320100E` (chat tab ALL),
  `0x1320100F` (FRIEND) and `0x13201010` (GUILD) moved from `NONE` to
  `LIVE`; the Room block is now LIVE 27 · SEAM 14 · NONE 12. All three
  arms pass `0x1320100e` to the four-wide tab helper and then zero the
  chat mode word `+0x78`, whose single reader is the room chat edit's
  Enter arm: it compares the word against `3` and sends the plain line
  as the whisper `0x7e1` (2017) only in that case, otherwise as the
  public `0x7dc` (2012). So the three presses turn the next line from a
  whisper back into public chat. New guards: tier 3
  `tier3_live_room_chat_mode_tabs_clear_the_staged_whisper_from_boot`
  and tier 1
  `room_chat_all_friend_and_guild_presses_drop_the_staged_whisper_mode`.
  The same wave reclassified `0x13200019`/`0x1320001A`
  (SCROLLBAR/SCROLLRANGE) from `DEAD` to `HANDLED`: the scrollbar
  control's own press pump captures the press and the motion tick
  absolute-sets the thumb, notifying the room through the same two
  `0x13`/`0x14` arms — they stayed `NONE` then because the delta is in
  thumb pixels while our port kept a row index. The `room-scrollrange`
  lane moved both to `LIVE` (Room is now `LIVE 29 · SEAM 14 · NONE 10`):
  it read the strip's shipped rects (18x89 track, 18x18 thumb), the
  author's `"O2_SBS_VERT 7 100"`, and the Room chat's own writer
  (`FUN_0048f360` calls `FUN_00510730`, the Waiting append, so no
  Room-only writer exists), then found that both screens fed a
  first-visible-row offset into a field the painters read as
  rows-hidden-below-the-newest line. The gesture now converts units
  instead of stepping one row. It also read the two handler
  tables the earlier wave cited (`0x647bc4`, 24 entries, and the
  `0x647bb0` message adapter), which corrected the slot numbers of
  `0x13200017`/`0x13200018` and showed that the room chat edit's four
  paging keys carry notify word `1`, which the arms reject. Fresh exe
  reads, offsets, evidence ids, both run mutation proofs and the OPEN
  steps are in `docs/parity/room-live-input-statics.md`.

- Waiting, `waiting-live-guards-3` lane: `0x16200052`/`0x16200053`
  (second skill ring) and `0x16200054`/`0x16200055` (third skill ring)
  moved from `NONE` to `LIVE`. Two tier-3 guards boot into Waiting,
  stage the owned vectors explicitly, press the installed `.bnd`
  rects and assert the wrap plus the repainted ring; both stay
  wire-quiet. Fresh exe reads with VAs, file offsets and evidence id
  are in `docs/parity/waiting-interaction-statics.md`.

- Music Shop, `musicshop-live-guards` lane: `0x1A01B060` (first cart row), `0x1A200003` (preview plate), `0x1A20000E` (DOWN_START) and `0x1A20000F` (DOWN_CANCEL) moved from `NONE` to `LIVE`. Three tier-3 guards boot into Music Shop, press staged `.bnd` rects and assert painted/wire outcomes. Fresh exe reads with VAs, file offsets and evidence ids are in `docs/parity/musicshop-live-input-statics.md`; the four `DEAD` rows (`0x1A000000`, `0x1A201010`, `0x1A502074`, `0x1A502075`) stay `NONE` with no exe handler.

- Music Shop, `musicshop-live-guards-3` lane: MUSICDELETE (`0x1A20007A`), CONFERENCE (`0x1A200087`), MESSENGER (`0x1A200088`) and the four remaining cart rows (`0x1A01B061..64`) moved from `NONE` to `LIVE`. Four tier-3 guards boot into Music Shop, press staged `.bnd` rects and assert notices, mark clears, cart removals and repaint, all wire-quiet. The installed board stages DOWN_START and MUSICDELETE on one rect, so the click path now disambiguates by the exe's face word `+0x90`. Fresh exe reads, offsets, evidence ids and run mutation proofs are in `docs/parity/musicshop-live-input-statics.md`. The four `DEAD` rows stayed `NONE` in that lane. (The `0x1A201010` half of that statement is superseded: the wave-87 `msnew-tier-press` lane below finds the tier arm admits the code, and presses it.)

- Music Select, `music-select-live-guards` lane: the ten `EXTEND` row ids,
  `STEP1_HIGHEST` and `OK` moved from `SEAM` to `LIVE`. The three new
  tier-3 guards boot into Waiting, open MUSELECT, press staged rects and
  assert catalog-owned song/slot plus paint and wire outcomes. Fresh exe
  reads, offsets, evidence ids and three run mutation proofs are in
  `docs/parity/music-select-live-input-statics.md`. The remaining 91
  Music Select ids stay `SEAM`/`NONE`.

- Item Shop, `itemshop-live-guards` lane: CHARGEMONEY (`0x14200004`),
  ITEMVACATE (`0x14200005`) and both cart pager arrows
  (`0x14200072`/`0x14200073`) moved from `NONE` to `LIVE`. Three new
  tier-3 guards boot to the Item Shop, press staged `.bnd` rects and
  assert the b8 charge chrome, the type-2 vacate notice and both cart
  page turns, all wire-quiet. Fresh exe reads, offsets, evidence ids
  and the run mutation proofs are in
  `docs/parity/itemshop-live-input-statics.md`. The `DEAD`/`REFUTED`
  NONE rows (state self id, gift cells, refuted bag pager, shopping-bag
  add controls) were deliberately skipped and stay NONE.

- Item Shop, `itemshop-live-guards-2` lane: GIFTITEM (`0x14200071`)
  and both planet arrows (`0x14200008`/`0x14200009`) moved from
  `NONE` to `LIVE`; static BACK (`0x14200002`) moved from `SEAM` to
  `LIVE`. Three new tier-3 guards boot to the shop, press staged
  `.bnd` rects and assert the empty 5015 gift send, the 12/1 theme
  wrap with no wire, and the empty 5007 exit. Fresh exe reads and
  the run mutation proofs are in
  `docs/parity/itemshop-live-input-statics.md`; GIRL/BOY stay NONE
  for a later wave.

- Item Shop, `itemshop-live-guards-3` lane: GIRL (`0x14202006`),
  CONFERENCE (`0x142000B6`), BAGSORT (`0x142000B7`) and MESSENGER
  (`0x142000B8`) moved from `NONE` to `LIVE`. Four new tier-3 guards
  boot to the shop, press staged `.bnd` rects and assert the gender
  byte and refresh, the type-`0x14` notice, the empty 5038 send and
  the type-`0x15` messenger notice. Fresh exe reads, offsets, evidence
  ids and the run mutation proofs are in
  `docs/parity/itemshop-live-input-statics.md`. BOY (`0x14202007`)
  stayed NONE in this lane on the older "the arms hide the other
  button" reading; the seventh wave below moved it to LIVE.

- Item Shop, `itemshop-live-guards-4b` lane: the five cart-strip rows
  `0x1401B076..0x1401B07A` (`CART_EX1..5`) moved from `NONE` to `LIVE`.
  Two new tier-3 guards boot to the shop, fill the cart with staged
  row picks, press each staged `.bnd` row rect and assert that exactly
  the record that row shows leaves the cart, that the summed totals
  reshrink and that the strip repaints, all wire-quiet. Fresh exe
  reads, offsets, evidence ids and both run mutation proofs are in
  `docs/parity/itemshop-live-input-statics.md`. The five codes are one
  inclusive admittance range in `FUN_00499760`, so the lane covered
  the whole run and not an arbitrary prefix of it.

- Item Shop, `itemshop-boy-walk` lane: BOY (`0x14202007`) moved from
  `NONE` to `LIVE`. The press-point walk (`FUN_00546bc0`) walks placed
  rects in ascending slot order and skips a control whose `+0x24` flag is
  zero, so the two faces that share one rect are separated by state; each
  gender arm hands the *other* face the press (`FUN_0049ff10`), and the
  entry seeds the byte from the character record (`FUN_004984d0`, object
  `+0x60`). Two new tier-3 guards boot to the shop and press the shared
  rect: the first requires GIRL then BOY at the same pixel, the second
  stages a male record and requires BOY at entry. Fresh exe reads,
  offsets, evidence ids, the corrected `+0x18`→`+0x60` and inverted
  hidden-button readings, and three run mutation proofs are in
  `docs/parity/itemshop-live-input-statics.md` §17-20.

- Item Shop, `itemshop-live-guards-5b` lane: **no class change** (the
  scene row stays LIVE 55 · SEAM 11 · NONE 21). The lane pinned the
  `SETITEM_EX` card table at `+0x148` (four slots, stride 8, written by
  `FUN_0049e8d0`), the ten-record ceiling and both mode-1 branches; the
  sheet-mount chain behind `SHOPPINGBAG_ADD_GEM/CASH/CANCEL` (notice
  type `0x11` → pump case 17 → `CDShoppingBagAdd`, then
  `FUN_0045da70`); and `FUN_0048bcf0` as an id-only resolver, which
  refutes the BOY next step that named it. Each of the three groups
  still waits on one unpinned word, so no row claimed a press. Fresh
  exe reads, offsets, evidence ids and the corrected next steps are in
  `docs/parity/itemshop-live-input-statics.md` §12-14.

- Music Select / Planet / Playing / Result, `pool-singles-sweep` lane: the
  last three open ids of these four pools settled and two sharpened.
  `0x2D200002` (SkillInfo OK) moved from `NONE` to `SEAM`: the arm was already
  ported in `crates/o2jam-shell/src/screens/sheet_controls/skill_info.rs` under
  `skill_info_ok_chrome_plays_cue_one_then_closes_with_event_100`; the lane
  re-read the arm (cue 1 through `FUN_00551870`, then `(100, 0)` through
  `FUN_00478c90`) and proved the guard red. `0x19000000` (`IDC_STATE_PLANET`)
  and `0x17000000` (`IDC_STATE_RESULT`) moved from `NONE` to `SEAM` under the
  new tier-0 guard
  `state_container_self_rows_take_no_rect_beside_their_sibling_buttons`: both
  are block-self rows with a zero low word, so the exe's rect getter
  `FUN_00548640` stores the all-zero rect and no click can reach them.
  `0x81200002` and `0x81200014` (Music Info CANCEL and QUESTION) stay `NONE`
  and carry their sharpened blockers in § Sharpened blockers. Every fresh read,
  the run mutation proofs and the recorded contradiction are in
  `docs/parity/pool-singles-statics.md`, with the rows mirrored in
  `docs/parity/coverage/playing.md`, `docs/parity/coverage/planet.md`,
  `docs/parity/coverage/result.md` and `docs/parity/coverage/dialogs.md`.

- Waiting, `waiting-none-recheck` lane: the last five `NONE` rows settled into
  three classes. `0x16200038` (`SWAIT_SCROLLUP`) and `0x16200039`
  (`SWAIT_SCROLLDOWN`) moved to `LIVE` under a new tier-3 leg,
  `tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot`
  (`crates/recomp2jam/src/live_waiting_input_legs.rs`), which boots, joins
  Waiting, waits for twelve wire chat rows, presses each staged arrow rect and
  reads the viewport index and the staged list ink. `0x16000000`
  (`IDC_STATE_WAIT`) moved to `SEAM` under the tier-0 guard
  `state_container_self_rows_take_no_rect_beside_their_sibling_buttons`, which
  now also stages the Waiting block beside `IDC_BUTTON_SWAIT_BACK`.
  `0x1620003A` (`SWAIT_SCROLLBAR`, the thumb) and `0x1620003B`
  (`SWAIT_SCROLLRANGE`, the track) stayed `NONE` on the basis that the class
  consumes their presses (`FUN_0050e8d0` VA `0x50e8d0`, file `0x10e8d0`;
  motion tick `FUN_0050e7c0` VA `0x50e7c0`, file `0x10e7c0`) but the
  pixel-to-row mapping was unpinned. Every read, both mutation proofs and the
  one contradiction kept open (which sub-rect slot owns each staged arrow
  code) are in `docs/parity/waiting-interaction-statics.md` § eighth wave,
  with the rows mirrored in `docs/parity/coverage/waiting.md`.

- Waiting, `waiting-scrollbar-map` lane: the eighth wave's two OPEN items are
  settled and both rows flip to `LIVE`. The child arrange
  (`FUN_0050e4e0` VA `0x50e4e0`) copies children in ordinal order, so the top
  arrow owns `+0x78` (it steps `-1`, so `0x14` is the up word and `0x13` the
  down one — the contradiction is closed, and our constants were reversed),
  `SCROLLBAR` is the thumb face (18x18) and `SCROLLRANGE` the track (69 px).
  The scale is `(track - thumb) / (rows - 5)` pixels per row: the authored
  `"O2_SBS_VERT 5 35"` fixes page 5, but the scene entry seeds range 0 and each
  appended row raises it, so the range is the live row count. One arrow press
  therefore moves `trunc(pixels per row)` rows (7 for a twelve-row chat), and
  one track pixel moves one row — the thumb jumps to the cursor with no grab
  offset. Port `ChatScrollTrack`/`parse_scroll_spec`/`chat_scroll_offset` in
  `crates/o2jam-shell/src/screens/lobby_controls.rs`, caller
  `ScreenGame::press_waiting_chat_track`; guard
  `tier3_live_waiting_chat_scroll_track_press_maps_pixels_to_rows_from_boot`
  (bottom -> 7, top -> 0, two pixels -> 2) plus five tier-1 pins, each proved
  by a run mutation. The Room arm still steps one row (its list writer is
  unread) and the >100-row ring bound is ported without a capture; both stay
  OPEN in `docs/parity/waiting-interaction-statics.md` § ninth wave.

- MyRoom, `myroom-none-sweep` lane: the last four MyRoom `NONE` rows settled,
  and none of the four is clickable. `0x15000000` (`IDC_STATE_MYROOM`) moved
  from `NONE` to `SEAM` under the container-self guard the pool-singles lane
  built; the guard now lists the MyRoom self row beside its BACK sibling, and
  the run mutation (`avatar::entry_takes_rect` admitting only `0x15000000`)
  fails it at the `0x15000000` assertion while the PLANET and RESULT rows stay
  green. `0x1502102C`, `0x1520002F` and `0x15200030` stay `NONE` with a
  `REFUTED · DEAD` basis: they are `//`-commented tokens in the shipped
  `ControlList_Interface.txt`, their ordinals 43/46/47 are held by the live
  `0x1560002C` bag cell and the `0x1550002F`/`0x15500030` page-number digits
  (stamped from the page word by `FUN_004a9050`), and neither the dispatch
  case set nor a complete image search carries the three codes. Fresh reads,
  the kept contradiction and the one open leg (the exe control-list reader's
  treatment of `//` lines) are in
  `docs/parity/myroom-live-input-statics.md` § Wave 4, mirrored in
  `docs/parity/coverage/myroom.md`.

- Pool singles follow-up, `dead-basis-audit` lane: **no class change** (the
  scene tables below sum to the same 438 · 177 · 198 · 63). The lane
  re-audited the basis the 11 container self rows of
  `docs/pins/control-screening.md` (8 of them inventory rows) rest on, after
  the `pool-singles-sweep` pass reported that "state-open gate file
  `0x148a134` drops zero `0xff0000` codes" does not reproduce. It does
  reproduce, one digit off: VA `0x48a134` (file `0x8a134`) is
  `AND EDX,0xff0000` inside the state-open stager `FUN_0048a060` (VA
  `0x48a060`, file `0x8a060`), and its entry loop constructs a control only
  when `code & 0xff0000` is non-zero, so a state-letter code with a zero
  middle byte is never built
  (ev_7654802812c1c2d160b47c49ce5f5858334b8c8947d54277e319b1dd910aa512,
  ev_9f7cb4e7ab4530941f7d770154016bc5eb16c0f24da10325f8a283abd56b6246). The
  earlier refutation held only because it read the pin's number as a file
  offset and added the base, which lands in the bind reader `FUN_00547db0`
  (VA `0x548134`, file `0x148134`) where no mask exists
  (ev_e4cab7add14be6f969aa4f4b64ae86591b663d1845996c72edc9cb2251f82242).
  Every row keeps the rect-getter leg as well
  (ev_e4eb219fe49b1def739ff39888407ce7fb65bdac5b5d551cdf2503faa1f1c431), and
  gains a per-row `.text` search for its own literal, which no instruction
  carries. All 11 keep `DEAD`: no port, no guard and no row class moved. The
  pin's verdict source was edited and regenerated, and the same pass fixed
  the same mis-typed offset in the 18 `STATE_CHANNEL` rows and the 37
  lanking rows; those 18 channel codes also each got a fresh `.text` search,
  which returns zero matches for every one of them. Full record and the
  per-code search ids:
  `docs/parity/pool-singles-statics.md` § 1.

- Item Shop, eighth wave (`itemshop-shoppingbag` lane): **no row
  moves**. `0x82200002..04` stay `NONE`, but their blocker is no longer
  evidence: dialog `+0x178` is the current screen's secondary interface
  (the modal pump writes it), its entry at byte offset 8 posts task
  `0xf`, the drained task runs `FUN_0049c960`, and the three buttons
  differ only in a mode word that stages a **local** cart record
  (currency `0x47` gem / `0x43` cash) or nothing (cancel) — the path
  sends no opcode, so `SHOPPINGBAG_ADD_NEXT_STEP`'s 5000/5001 premise is
  refuted. The rows stay `NONE` because the port mounts no sheet, so no
  live chain reaches the buttons; the remaining work is the modal mount
  and its click routing. The same wave ports the catalog purchase class
  `+0xd` (file row byte `+12`) that decides those currencies and guards
  it from the live row pick: `0x14200018`/`0x1420001F` keep `LIVE` and
  gain T3 `tier3_live_itemshop_row_pick_stages_the_class_currency_from_boot`
  plus T0 `row_pick_stages_the_cart_record_the_catalog_class_allows`;
  the data pin is
  `installed_purchase_kinds_pair_with_exactly_one_price_word` over all
  1,541 shipped rows. Fresh reads, the recorded original defect (the
  class-0 arm tests an unwritten result word) and four run mutation
  proofs are in `docs/parity/itemshop-live-input-statics.md` §21-22.
  Housekeeping in the same pass: the Item Shop scene header still said
  `LIVE 57 · NONE 19` while the BOY row (flipped by the press-walk wave)
  and the Counts table already said `58 · 18`; the header now matches
  the 87 rows it summarises. The ninth Waiting wave flipped
  `0x1620003a`/`0x1620003b` from `NONE` to `LIVE`, so the Waiting row now
  reads `32 / 17 / 0` and the sums over all ten scene rows are
  `438 / 191 / 200 / 47`.

- Room, `unknown-handlers-3` lane: **two rows moved, no third**. The
  CONFERENCE pair closed: `0x1320003D` `SEAM → LIVE` and `0x85200003`
  `NONE → LIVE`, on one tier-3 leg that presses the staged Room rect,
  asserts the mounted sheet re-inks its frame plate, then presses the
  moved CLOSE rect. The scene switch now has a full static read (key
  minus `0x13200006`, byte table at `0x490560`, dword table at
  `0x490524`), so the arms of `0x13200039`/`0x1320003A`/`0x1320003D`
  are named by table entry instead of by literal. `0x1320003A` `MYBAND`
  stays `NONE`: the case exists (entry 11, file `0x90323`, information
  sheet `(1, 0, caption, 3000)`), but the room-setup tail zeroes the
  control's draw words, so the button never draws and a port would be an
  orphan. The *input* half of that negative (does the hit-test walk skip a
  control whose two words are zero?) is marked OPEN, not assumed. Music Select's `0x81200002` `MUSICINFO_CANCEL` also stays
  `NONE`, with the mount chain now pinned to the byte instead of called
  capture-gated: the arm is the `CDMusicInfo` command virtual
  `FUN_0045d6b0` (slot `+0x28`, pointer at `0x6463b4`), and the only
  emitters of its mount are the messenger pop-up arm `FUN_00473280`
  (cases `0x8a200002..06`, which post type `0x17` only after their
  friend-record scan finds no match) and the friend-list arm
  `FUN_004629c0`. Our client has neither the messenger friend store nor
  the mount. Reads, tables and run mutation proofs:
  `docs/parity/room-live-input-statics.md` § fifth wave and
  `docs/parity/music-info-sheet.md` § emitters.
- Item Shop, ninth wave (`shoppingbag-mount` lane):
  `0x82200002` (GEM), `0x82200003` (CASH) and `0x82200004` (CANCEL) move
  from `NONE` to `LIVE`. The blocker was a missing feature, and it is
  now ported: the class-3 row pick's type-`0x11` notice is the mount
  trigger (the modal pump's case map at VA `0x477928` sends type `0x11`
  to the `CDShoppingBagAdd` block at VA `0x476d5c`), the sheet owns the
  press while it is up, and each button's mode (`2` gem / `3` cash / `0`
  cancel) reaches the local cart record through `FUN_0049c960`'s
  `(0x11, 0x18)` arm. The mount has a live caller chain from boot:
  `OnlineSession::paint` → `poll_wire` → `ScreenGame::pump_shop_add_sheet`.
  Four tier-3 guards boot to the Item Shop, page the browse list to a
  class-3 row and press the staged `Dialog_Shopping_Add.bnd` rects:
  `tier3_live_itemshop_class3_row_pick_mounts_the_add_sheet_from_boot`
  (sheet mounts, name and gem cells ink, no record, no wire),
  `tier3_live_itemshop_add_sheet_gem_button_adds_a_gem_record_from_boot`,
  `tier3_live_itemshop_add_sheet_cash_button_adds_a_won_record_from_boot`
  and `tier3_live_itemshop_add_sheet_cancel_adds_nothing_from_boot`.
  Seam guards under them:
  `add_sheet_mounts_once_per_notice_code_and_closes_on_the_next_press`,
  `add_sheet_buttons_add_their_pinned_currency_and_cancel_adds_nothing`,
  `buttons_forward_the_pinned_modes_and_cancel_orders_none`,
  `the_press_resolves_only_inside_a_staged_button_rect` and
  `cart_totals_follow_the_add_time_currency_not_the_catalog_class`.
  Each of the four tier-3 guards was proven red with
  `scripts/mutate.sh`: the session pump call removed, gem→won on the GEM
  arm, won→gem on the CASH arm, and cancel turned into an add — every
  run matched exactly the one named test and failed by assertion. The
  seam mount guard was proven red the same way (`if self.add_sheet.
  is_some()` → `if false`). Fresh reads, the case table and the
  recorded contradictions are in `docs/parity/itemshop-live-input-
  statics.md` §23-24.

- Rig stopped-state lane (`rig-stopped-state-2`): **two rows moved, none
  added**. `0x1401D088` and `0x1401D089` (`SETITEM_EX1`/`EX2`) moved
  `NONE` → `LIVE` on one stopped-state read of the live Item Shop entry
  face plus two from-boot legs: the state carries four `CCBtnSetItem`
  controls (vector slots 126..129) with the data flag set, the card table
  `+0x148` holds four item words and the featured count `+0x16c` is 0, so
  every card of the run is pressable and every press ends at the mode-0
  epilogue. The sixth wave's "no control for EX1/EX2" basis is refuted as
  a read artefact (only some control objects were dumped). The same lane
  settled the *input* half of `0x1320003A` MYBAND (the press walk
  `FUN_00546bc0` needs `+0x24` **and** `+0x30`; the staged MYBAND control
  measured `+0x24` = 0, so a press in its rect reaches nothing — row
  stays `NONE`, basis now `VERIFIED · DEAD`) and the staging leg of
  `0x1520002F`/`0x15200030`/`0x1502102C` (the exe's own line reader
  truncates at `//` and skips the rest; a live MyRoom stop carries no such
  entry and no such control). Reads, transcripts and mutation proofs:
  `docs/parity/itemshop-live-input-statics.md` § tenth wave,
  `docs/parity/room-live-input-statics.md` § MYBAND,
  `docs/parity/myroom-live-input-statics.md`, packs under
  `~/scratch/rig-stopped-state-2/`.
- Music Shop, `msnew-tier-press` lane: MS_NEW (`0x1A201010`) moved from
  `NONE` to `LIVE`. The tier family branch of `FUN_004c7f70` admits the base
  code, so the plate is a tier press with tier 0: the dispatch compares
  against `0x1a201015` at VA `0x4c801b`, leaves the family on `JA` at
  VA `0x4c8025`, compares against `0x1a201010` at VA `0x4c8027` and takes
  the arm at VA `0x4c9f8f` on `JNC` at VA `0x4c8031`; the arm stores
  `code - 0x1a201010` at the tier word `+0x14e` (byte `+0x538`) and only the
  caption callback `FUN_004ca820` excludes the code. The one behaviour our
  board got wrong was the caption: it posted an empty `TierCaption(New)` and
  the notice painter fills the pressed control's rect, so the tier-0 plate
  carried a fill the exe never paints. Two guards: tier 3
  `tier3_live_musicshop_new_plate_selects_tier_zero_from_boot` and tier 0
  `new_tier_button_stores_tier_zero_and_keeps_the_plate_caption_free`, both
  proved with run mutations. Fresh exe reads, offsets, evidence ids and the
  four run proofs are in `docs/parity/musicshop-live-input-statics.md`
  § sixth wave.
- Music Select, `random-mask-latch-1224` lane: `0x2720004E` RANDOM1_ALL
  moved from `SEAM` to `LIVE`. The dispatch's first jump table (byte map
  VA `0x4417ec`, targets at VA `0x4417b8`) sends the code to VA
  `0x43ff59`, whose two walks read the four difficulty flags at
  `ctrl+0x60` (`FUN_004f72e0`), keep the scan in the latch dword
  `dialog+0x1b8`, flip the disagreeing difficulties through the dialog's
  own vtable slot `+0x28`, and store the inverted scan. A partly lit mask
  therefore **clears** instead of completing to all four, and a missing
  difficulty control is skipped by both walks. The mask byte is
  `dialog+0x1b4`; the `+0x6d`/`+0x6e` displacements of the earlier pin do
  not occur in `FUN_0043e9b0`. One tier-3 leg
  (`tier3_live_music_select_random_all_latch_clears_a_mixed_mask_from_boot`)
  and five tier-0 guards, five mutation runs (four distinct edits).
  Fresh reads, offsets, evidence ids and the run-proof table:
  `docs/parity/music-select-control-statics.md` § Story 3.

## Counts by scene

| scene | interactive | LIVE (T2/T3) | SEAM (T0/T1) | NONE |
|---|---:|---:|---:|---:|
| Planet | 11 | 5 | 6 | 0 |
| Channel | 35 | 15 | 12 | 8 |
| Music Select | 105 | 13 | 90 | 2 |
| Room | 53 | 33 | 15 | 5 |
| Waiting | 49 | 33 | 16 | 0 |
| Playing | 1 | 0 | 1 | 0 |
| Result | 3 | 1 | 2 | 0 |
| MyRoom | 46 | 16 | 27 | 3 |
| Music Shop | 48 | 27 | 18 | 3 |
| Item Shop | 87 | 63 | 11 | 13 |
| **total** | **438** | **206** | **198** | **34** |

The total sums the class cells of all 438 scene rows, not the section
headers. Counted with a script over the class cells of every row (never
by adding the header numbers): `438 / 206 / 198 / 34` after the wave-87/88
passes — the item-shop scroll faces `0x1420004A`/`0x1420004B`
`NONE` → `LIVE` (thumb/track from-boot leg), the music-shop NEW plate
`NONE` → `LIVE` (tier-0 press), the Waiting change-title press
`SEAM` → `LIVE` (mode-8 mount + 3000 commit), and the wave-90 random
ALL latch `0x2720004E` `SEAM` → `LIVE`. The
earlier Item Shop header disagreement (`LIVE 57 · NONE 19` against
`58 · 18`) is closed: that wave re-derived every Item Shop cell from the
rows and both the header and this table now read the same numbers.

## Guard existence check

Every guard quoted above was grepped with `rg -n -w` in `crates/` and `scripts/`. 171 distinct cited names resolved to a `fn` definition when that count was taken, and the eighth Waiting wave added `tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot` to the list (the three disqualified names in § Conflicts kept open have none, and two of the backticked tokens are evidence ids). First definition match for each:

The table below is the first census pass; later waves quote guards it does not list, so 110 is a floor, not a total. The fourth Music Shop wave added three cited names, each verified with `rg -n -w` in `crates/`: `tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot` (`crates/recomp2jam/src/live_musicshop_input_legs.rs:1066`, row added below), `live_music_shop_search_and_cashfillup_presses_follow_the_exe_arms_tier3` (`crates/recomp2jam/src/live_input_legs.rs:4342`) and `live_music_shop_tier_buttons_rebuild_the_rows_from_boot` (`crates/recomp2jam/src/live_input_legs.rs:4254`). The fourth Item Shop wave added two more, both `rg -n -w` verified in `crates/recomp2jam/src/live_itemshop_input_legs.rs`: `tier3_live_itemshop_cart_rows_one_and_two_evict_their_records_from_boot` and `tier3_live_itemshop_cart_rows_three_to_five_evict_their_records_from_boot`. The MyRoom GiftView wave added five more, all `rg -n -w` verified: the four `tier3_live_gift_view_*` legs in `crates/recomp2jam/src/live_myroom_input_legs.rs` and `gift_view_left_chrome_on_the_first_page_keeps_the_cursor` in `crates/o2jam-shell/src/screens/sheet_controls/gift_view.rs`. The sixth Item Shop wave added two more, both `rg -n -w` verified in `crates/recomp2jam/src/live_itemshop_input_legs.rs`: `tier3_live_itemshop_setitem_ex3_press_is_silent_from_boot` and `tier3_live_itemshop_setitem_ex4_press_is_silent_from_boot`. The wave-88 Item Shop scroll-face lane added one, `rg -n` verified in `crates/`: `tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot` (`crates/recomp2jam/src/live_itemshop_input_legs.rs:1863`), renamed and rewritten by the twelfth wave when the exe's drag model replaced the page step. The wave-87 Music Shop lane added two, both `rg -n` verified in `crates/`: `tier3_live_musicshop_new_plate_selects_tier_zero_from_boot` (`crates/recomp2jam/src/live_musicshop_input_legs.rs:1289`) and `new_tier_button_stores_tier_zero_and_keeps_the_plate_caption_free` (`crates/o2jam-shell/src/screens/game/mod.rs:36793`). The eighth Item Shop wave added three, all `rg -n -w` verified: `tier3_live_itemshop_row_pick_stages_the_class_currency_from_boot` (`crates/recomp2jam/src/live_itemshop_input_legs.rs:1271`), `row_pick_stages_the_cart_record_the_catalog_class_allows` (`crates/o2jam-shell/src/screens/game/shop.rs:1464`) and `installed_purchase_kinds_pair_with_exactly_one_price_word` (`crates/o2jam-file/src/tables/shop.rs:439`).

| guard | first source match |
|---|---|
| `a_repeated_row_pick_appends_a_fresh_cart_record` | `crates/o2jam-shell/src/screens/game/mod.rs:32024:    fn a_repeated_row_pick_appends_a_fresh_cart_record() {` |
| `change_title_and_emotion_presses_record_pinned_dialog_messages` | `crates/o2jam-shell/src/screens/game/mod.rs:18741:    fn change_title_and_emotion_presses_record_pinned_dialog_messages() {` |
| `channel_back_closes_to_the_planet_board` | `crates/o2jam-shell/src/screens/game/mod.rs:18893:    fn channel_back_closes_to_the_planet_board() {` |
| `channel_click_maps_through_viewport` | `crates/o2jam-shell/src/screens/game/mod.rs:26866:    fn channel_click_maps_through_viewport() {` |
| `channel_hosted_dialog_receives_dispatch_before_the_global_listener` | `crates/o2jam-shell/src/screens/game/channel.rs:467:    fn channel_hosted_dialog_receives_dispatch_before_the_global_listener() {` |
| `chat_tabs_switch_the_outgoing_send_mode_without_clearing_received_rows` | `crates/o2jam-shell/src/screens/game/mod.rs:18374:    fn chat_tabs_switch_the_outgoing_send_mode_without_clearing_received_rows() {` |
| `click_staged_room_back_returns_to_channel` | `crates/o2jam-shell/src/screens/game/mod.rs:16449:    fn click_staged_room_back_returns_to_channel() {` |
| `click_staged_select_row_commits_song_and_queues_4000` | `crates/o2jam-shell/src/screens/game/mod.rs:29562:    fn click_staged_select_row_commits_song_and_queues_4000() {` |
| `click_staged_team_button_queues_4004_then_4008` | `crates/o2jam-shell/src/screens/game/mod.rs:28955:    fn click_staged_team_button_queues_4004_then_4008() {` |
| `confirm_sends_the_draft_and_stays_waiting` | `crates/recomp2jam/src/session.rs:6453:    fn confirm_sends_the_draft_and_stays_waiting() {` |
| `create_room_commit_stages_the_typed_title` | `crates/o2jam-shell/src/screens/game/mod.rs:29790:    fn create_room_commit_stages_the_typed_title() {` |
| `create_room_form` | `crates/o2jam-shell/src/screens/game/mod.rs:4278:    pub fn create_room_form(&self) -> &CreateRoomForm {` |
| `create_room_toggle_click_paints_the_selected_face_under_the_cursor` | `crates/o2jam-shell/src/screens/game/mod.rs:30047:    fn create_room_toggle_click_paints_the_selected_face_under_the_cursor() {` |
| `face_click_enters_the_highlighted_channel` | `crates/o2jam-shell/src/screens/game/mod.rs:14576:    fn face_click_enters_the_highlighted_channel() {` |
| `gift_list_5018_zero_flag_rows_stage_the_present_box` | `crates/recomp2jam/src/session/payment_tests.rs:364:fn gift_list_5018_zero_flag_rows_stage_the_present_box() {` |
| `item_shop_back_sends_the_empty_5007_exit` | `crates/recomp2jam/src/session.rs:7059:    fn item_shop_back_sends_the_empty_5007_exit() {` |
| `item_shop_go_myroom_enters_myroom_without_an_exit_send` | `crates/o2jam-shell/src/screens/game/mod.rs:33306:    fn item_shop_go_myroom_enters_myroom_without_an_exit_send() {` |
| `live_boot_cart_row_buy_paints_the_native_message_sheet` | `crates/recomp2jam/src/live_boot_gate.rs:1120:    fn live_boot_cart_row_buy_paints_the_native_message_sheet() {` |
| `live_cart_buy_plate_follows_the_face_flag_and_an_empty_click_is_silent` | `crates/recomp2jam/src/live_input_legs.rs:4138:    fn live_cart_buy_plate_follows_the_face_flag_and_an_empty_click_is_silent() {` |
| `live_channel_dialog_row_x_and_scroll_clicks_answer_from_boot` | `crates/recomp2jam/src/live_planet_channel_legs.rs:174:    fn live_channel_dialog_row_x_and_scroll_clicks_answer_from_boot() {` |
| `live_click_guest_ready_then_back_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:754:    fn live_click_guest_ready_then_back_from_boot() {` |
| `live_click_master_start_then_back_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:765:    fn live_click_master_start_then_back_from_boot() {` |
| `live_click_on_the_baked_status_badge_opens_the_status_plate_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:2414:    fn live_click_on_the_baked_status_badge_opens_the_status_plate_from_boot() {` |
| `live_click_result_back_sends_4021_and_installs_waiting_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:311:    fn live_click_result_back_sends_4021_and_installs_waiting_from_boot() {` |
| `live_click_waiting_back_sends_the_room_leave_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:543:    fn live_click_waiting_back_sends_the_room_leave_from_boot() {` |
| `live_music_shop_buy_sends_one_5015_and_sort_pager_stay_wire_quiet` | `crates/recomp2jam/src/live_input_legs.rs:4451:    fn live_music_shop_buy_sends_one_5015_and_sort_pager_stay_wire_quiet() {` |
| `live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane` | `crates/recomp2jam/src/live_input_legs.rs:1892:    fn live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane() {` |
| `live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane` | `crates/recomp2jam/src/live_input_legs.rs:1869:    fn live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane() {` |
| `live_planet_emblem_clicks_from_boot_open_the_channel_dialog` | `crates/recomp2jam/src/live_planet_channel_legs.rs:81:    fn live_planet_emblem_clicks_from_boot_open_the_channel_dialog() {` |
| `live_planet_options_and_exit_clicks_open_their_dialogs_from_boot` | `crates/recomp2jam/src/live_planet_channel_legs.rs:120:    fn live_planet_options_and_exit_clicks_open_their_dialogs_from_boot() {` |
| `live_repeated_row_picks_append_cart_rows_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:4769:    fn live_repeated_row_picks_append_cart_rows_from_boot() {` |
| `live_room_chat_rows_ink_two_distinct_senders_in_the_staged_list_from_boot` | `crates/recomp2jam/src/live_room_chat_legs.rs:227:    fn live_room_chat_rows_ink_two_distinct_senders_in_the_staged_list_from_boot() {` |
| `live_room_itemshop_click_mounts_the_shop_side_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:3822:    fn live_room_itemshop_click_mounts_the_shop_side_from_boot() {` |
| `live_room_messenger_press_mounts_the_one_ok_liveness_sheet_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:401:    fn live_room_messenger_press_mounts_the_one_ok_liveness_sheet_from_boot() {` |
| `live_room_myroom_click_mounts_the_myroom_side_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:3878:    fn live_room_myroom_click_mounts_the_myroom_side_from_boot() {` |
| `live_room_quickjoin_click_posts_3002_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:1230:    fn live_room_quickjoin_click_posts_3002_from_boot() {` |
| `live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not` | `crates/recomp2jam/src/live_room_chat_legs.rs:283:    fn live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not() {` |
| `live_room_typed_draft_inks_the_staged_edit_rect_and_sends_one_2012_from_boot` | `crates/recomp2jam/src/live_room_chat_legs.rs:174:    fn live_room_typed_draft_inks_the_staged_edit_rect_and_sends_one_2012_from_boot() {` |
| `live_room_wa_tabs_toggle_the_selection_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:1358:    fn live_room_wa_tabs_toggle_the_selection_from_boot() {` |
| `live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board` | `crates/recomp2jam/src/live_room_wire_legs.rs:237:fn live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board() {` |
| `live_room_wire_2009_user_count_repaints_the_row_from_boot` | `crates/recomp2jam/src/live_room_wire_legs.rs:109:fn live_room_wire_2009_user_count_repaints_the_row_from_boot() {` |
| `live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot` | `crates/recomp2jam/src/live_room_wire_legs.rs:187:fn live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot() {` |
| `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:1706:    fn live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot() {` |
| `live_shop_go_myroom_enters_myroom_without_an_exit_send` | `crates/recomp2jam/src/live_input_legs.rs:1812:    fn live_shop_go_myroom_enters_myroom_without_an_exit_send() {` |
| `live_staged_create_sheet_commits_a_title` | `crates/recomp2jam/src/live_art.rs:1162:    fn live_staged_create_sheet_commits_a_title() {` |
| `live_waiting_chat_tabs_keep_addressed_rows_and_send_with_the_selected_mode_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:2911:    fn live_waiting_chat_tabs_keep_addressed_rows_and_send_with_the_selected_mode_from_boot() {` |
| `live_waiting_chat_team_and_master_emblem_stage_on_both_sides` | `crates/recomp2jam/src/live_waiting_seat_legs.rs:497:fn live_waiting_chat_team_and_master_emblem_stage_on_both_sides() {` |
| `live_waiting_team_press_sends_4004_then_4008_from_boot` | `crates/recomp2jam/src/live_waiting_seat_legs.rs:567:fn live_waiting_team_press_sends_4004_then_4008_from_boot() {` |
| `music_shop_hand_session_sorts_pages_and_stages_the_cart` | `crates/o2jam-shell/src/screens/game/mod.rs:36666:    fn music_shop_hand_session_sorts_pages_and_stages_the_cart() {` |
| `music_shop_msall_left_wraps_and_right_clamps_without_a_wire` | `crates/o2jam-shell/src/screens/game/mod.rs:35263:    fn music_shop_msall_left_wraps_and_right_clamps_without_a_wire() {` |
| `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | `crates/o2jam-shell/src/screens/game/mod.rs:34624:    fn music_shop_my_title_sort_orders_owned_rows_and_clears_marks() {` |
| `music_shop_my_title_sort_toggles_direction_on_the_second_press` | `crates/o2jam-shell/src/screens/game/mod.rs:34648:    fn music_shop_my_title_sort_toggles_direction_on_the_second_press() {` |
| `music_shop_myall_left_wraps_and_right_clamps_across_owned_pages` | `crates/o2jam-shell/src/screens/game/mod.rs:34729:    fn music_shop_myall_left_wraps_and_right_clamps_across_owned_pages() {` |
| `music_shop_owned_header_flips_the_new_keys_direction_word` | `crates/o2jam-shell/src/screens/game/mod.rs:34665:    fn music_shop_owned_header_flips_the_new_keys_direction_word() {` |
| `music_shop_row_pick_feedback_stages_cart_without_a_buy_wire` | `crates/o2jam-shell/src/screens/game/mod.rs:35179:    fn music_shop_row_pick_feedback_stages_cart_without_a_buy_wire() {` |
| `music_shop_row_pick_stages_the_cart_and_cart_buy_sends_one_empty_5015` | `crates/o2jam-shell/src/screens/game/mod.rs:35238:    fn music_shop_row_pick_stages_the_cart_and_cart_buy_sends_one_empty_5015() {` |
| `music_shop_sort_and_pager_answer_their_staged_buttons` | `crates/o2jam-shell/src/screens/side.rs:9200:    fn music_shop_sort_and_pager_answer_their_staged_buttons() {` |
| `music_shop_top100_arm_stages_eight_rects_and_answer_each_press` | `crates/o2jam-shell/src/screens/side.rs:9241:    fn music_shop_top100_arm_stages_eight_rects_and_answer_each_press() {` |
| `my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot` | `crates/recomp2jam/src/live_input_legs.rs:2521:    fn my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot() {` |
| `myroom_hand_session_walks_slots_bag_and_gifts` | `crates/o2jam-shell/src/screens/game/mod.rs:24578:    fn myroom_hand_session_walks_slots_bag_and_gifts() {` |
| `myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal` | `crates/o2jam-shell/src/screens/game/mod.rs:23280:    fn myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal() {` |
| `myroom_webavatar_posts_the_exe_register_notice_without_a_browser_claim` | `crates/o2jam-shell/src/screens/game/mod.rs:24002:    fn myroom_webavatar_posts_the_exe_register_notice_without_a_browser_claim() {` |
| `only_the_pinned_firststep_dispatch_can_enter_the_tutorial` | `crates/o2jam-shell/src/screens/game/mod.rs:41857:    fn only_the_pinned_firststep_dispatch_can_enter_the_tutorial() {` |
| `planet_button_constructor_installs_ccbtnplanet_vftable_and_755_defaults` | `crates/o2jam-shell/src/screens/game/planet.rs:181:    fn planet_button_constructor_installs_ccbtnplanet_vftable_and_755_defaults() {` |
| `planet_dialog_receives_board_messages_before_the_global_listener` | `crates/o2jam-shell/src/screens/game/planet.rs:260:    fn planet_dialog_receives_board_messages_before_the_global_listener() {` |
| `planet_promo_cells_answer_clicks_at_their_staged_rects` | `crates/o2jam-shell/src/screens/side.rs:8214:    fn planet_promo_cells_answer_clicks_at_their_staged_rects() {` |
| `planet_side_and_tutorial_clicks_land_nowhere` | `crates/o2jam-shell/src/screens/game/mod.rs:37238:    fn planet_side_and_tutorial_clicks_land_nowhere() {` |
| `promo_stop_click_swaps_the_playstop_face_both_ways` | `crates/o2jam-shell/src/screens/game/mod.rs:26018:    fn promo_stop_click_swaps_the_playstop_face_both_ways() {` |
| `room_chat_rows_paint_user_gray_and_admin_amber_ink` | `crates/o2jam-shell/src/screens/game/mod.rs:42741:    fn room_chat_rows_paint_user_gray_and_admin_amber_ink() {` |
| `room_filter_tabs_keep_only_their_family_of_rows` | `crates/o2jam-shell/src/screens/game/mod.rs:40945:    fn room_filter_tabs_keep_only_their_family_of_rows() {` |
| `room_quickjoin_queues_one_3002_for_an_eligible_row_and_nothing_for_none` | `crates/o2jam-shell/src/screens/game/mod.rs:41922:    fn room_quickjoin_queues_one_3002_for_an_eligible_row_and_nothing_for_none() {` |
| `select_row_hit_maps_the_search_table_bands` | `crates/o2jam-shell/src/screens/side.rs:10141:    fn select_row_hit_maps_the_search_table_bands() {` |
| `settled_solo_result_back_sends_4021_and_lands_in_waiting_after_4022` | `crates/recomp2jam/src/session.rs:13105:    fn settled_solo_result_back_sends_4021_and_lands_in_waiting_after_4022() {` |
| `skill_info_ok_chrome_plays_cue_one_then_closes_with_event_100` | `crates/o2jam-shell/src/screens/sheet_controls/skill_info.rs:48:    fn skill_info_ok_chrome_plays_cue_one_then_closes_with_event_100() {` |
| `shop_bag_pager_turns_over_staged_owned_inventory` | `crates/o2jam-shell/src/screens/game/mod.rs:32393:    fn shop_bag_pager_turns_over_staged_owned_inventory() {` |
| `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | `crates/o2jam-shell/src/screens/game/mod.rs:32515:    fn shop_browse_chrome_presses_change_scroll_tabs_and_grid() {` |
| `shop_arrow_presses_step_the_offset_and_hold_at_both_range_ends` | `crates/o2jam-shell/src/screens/game/mod.rs:32340:    fn shop_arrow_presses_step_the_offset_and_hold_at_both_range_ends() {` |
| `staged_firststep_button_enters_the_tutorial_flow` | `crates/o2jam-shell/src/screens/game/mod.rs:40867:    fn staged_firststep_button_enters_the_tutorial_flow() {` |
| `staged_retry_click_returns_to_waiting` | `crates/o2jam-shell/src/screens/game/mod.rs:37935:    fn staged_retry_click_returns_to_waiting() {` |
| `staged_room_chrome_buttons_reach_their_side_views` | `crates/o2jam-shell/src/screens/game/mod.rs:40817:    fn staged_room_chrome_buttons_reach_their_side_views() {` |
| `staged_room_control_without_a_target_records_a_labelled_noop` | `crates/o2jam-shell/src/screens/game/mod.rs:41884:    fn staged_room_control_without_a_target_records_a_labelled_noop() {` |
| `state_container_self_rows_take_no_rect_beside_their_sibling_buttons` | `crates/o2jam-shell/src/staging/tests.rs:2893:fn state_container_self_rows_take_no_rect_beside_their_sibling_buttons() {` |
| `status_badge_press_toggles_the_status_plate_and_inventory_body` | `crates/o2jam-shell/src/screens/game/mod.rs:21611:    fn status_badge_press_toggles_the_status_plate_and_inventory_body() {` |
| `tier3_live_channel_bar_drag_absolute_sets_the_list_top_from_boot` | `crates/recomp2jam/src/live_channel_input_legs.rs:403:    fn tier3_live_channel_bar_drag_absolute_sets_the_list_top_from_boot() {` |
| `tier3_live_channel_drum_press_stages_host_two_and_the_low_port_from_boot` | `crates/recomp2jam/src/live_channel_input_legs.rs:241:    fn tier3_live_channel_drum_press_stages_host_two_and_the_low_port_from_boot() {` |
| `tier3_live_channel_easy_press_stages_host_one_and_the_low_port_from_boot` | `crates/recomp2jam/src/live_channel_input_legs.rs:212:    fn tier3_live_channel_easy_press_stages_host_one_and_the_low_port_from_boot() {` |
| `tier3_live_channel_extend1_row_0_sends_the_exe_channel_login_from_boot` | `crates/recomp2jam/src/live_channel_input_legs.rs:301:    fn tier3_live_channel_extend1_row_0_sends_the_exe_channel_login_from_boot() {` |
| `tier3_live_channel_extend2_row_1_sends_the_exe_channel_login_from_boot` | `crates/recomp2jam/src/live_channel_input_legs.rs:309:    fn tier3_live_channel_extend2_row_1_sends_the_exe_channel_login_from_boot() {` |
| `tier3_live_channel_extend3_row_2_sends_the_exe_channel_login_from_boot` | `crates/recomp2jam/src/live_channel_input_legs.rs:317:    fn tier3_live_channel_extend3_row_2_sends_the_exe_channel_login_from_boot() {` |
| `tier3_live_channel_extend4_row_3_sends_the_exe_channel_login_from_boot` | `crates/recomp2jam/src/live_channel_input_legs.rs:325:    fn tier3_live_channel_extend4_row_3_sends_the_exe_channel_login_from_boot() {` |
| `tier3_live_channel_free_press_stages_host_two_and_the_high_port_from_boot` | `crates/recomp2jam/src/live_channel_input_legs.rs:220:    fn tier3_live_channel_free_press_stages_host_two_and_the_high_port_from_boot() {` |
| `tier3_live_channel_hard_press_stages_host_zero_and_the_low_port_from_boot` | `crates/recomp2jam/src/live_channel_input_legs.rs:196:    fn tier3_live_channel_hard_press_stages_host_zero_and_the_low_port_from_boot() {` |
| `tier3_live_channel_info_exit_opens_the_quit_confirm_from_boot` | `crates/recomp2jam/src/live_channel_input_legs.rs:484:    fn tier3_live_channel_info_exit_opens_the_quit_confirm_from_boot() {` |
| `tier3_live_channel_normal_press_stages_host_one_and_the_high_port_from_boot` | `crates/recomp2jam/src/live_channel_input_legs.rs:204:    fn tier3_live_channel_normal_press_stages_host_one_and_the_high_port_from_boot() {` |
| `tier3_live_channel_x_close_answers_only_inside_the_bnd_close_rect_from_boot` | `crates/recomp2jam/src/live_channel_input_legs.rs:347:    fn tier3_live_channel_x_close_answers_only_inside_the_bnd_close_rect_from_boot() {` |
| `tier3_live_itemshop_bagsort_sends_the_empty_5038_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:658:    fn tier3_live_itemshop_bagsort_sends_the_empty_5038_from_boot() {` |
| `tier3_live_itemshop_boy_face_is_live_for_a_male_record_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:668:    fn tier3_live_itemshop_boy_face_is_live_for_a_male_record_from_boot() {` |
| `tier3_live_itemshop_boy_face_takes_the_shared_rect_after_the_girl_press` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:597:    fn tier3_live_itemshop_boy_face_takes_the_shared_rect_after_the_girl_press() {` |
| `tier3_live_itemshop_cart_arrows_step_the_staged_pager_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:253:    fn tier3_live_itemshop_cart_arrows_step_the_staged_pager_from_boot() {` |
| `tier3_live_itemshop_conference_posts_the_type_20_notice_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:613:    fn tier3_live_itemshop_conference_posts_the_type_20_notice_from_boot() {` |
| `tier3_live_itemshop_cart_rows_one_and_two_evict_their_records_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:763:    fn tier3_live_itemshop_cart_rows_one_and_two_evict_their_records_from_boot() {` |
| `tier3_live_itemshop_cart_rows_three_to_five_evict_their_records_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:844:    fn tier3_live_itemshop_cart_rows_three_to_five_evict_their_records_from_boot() {` |
| `tier3_live_itemshop_charge_plate_paints_the_b8_web_chrome_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:151:    fn tier3_live_itemshop_charge_plate_paints_the_b8_web_chrome_from_boot() {` |
| `tier3_live_itemshop_gift_confirm_sends_the_empty_5015_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:383:    fn tier3_live_itemshop_gift_confirm_sends_the_empty_5015_from_boot() {` |
| `tier3_live_itemshop_girl_tab_writes_the_byte_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:509:    fn tier3_live_itemshop_girl_tab_writes_the_byte_from_boot() {` |
| `tier3_live_itemshop_messenger_posts_the_available_notice_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:564:    fn tier3_live_itemshop_messenger_posts_the_available_notice_from_boot() {` |
| `tier3_live_itemshop_planet_arrows_step_the_staged_theme_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:447:    fn tier3_live_itemshop_planet_arrows_step_the_staged_theme_from_boot() {` |
| `tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:1863:    fn tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot() {` |
| `tier3_live_itemshop_static_back_sends_the_empty_5007_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:345:    fn tier3_live_itemshop_static_back_sends_the_empty_5007_from_boot() {` |
| `tier3_live_itemshop_vacate_posts_the_type_two_notice_from_boot` | `crates/recomp2jam/src/live_itemshop_input_legs.rs:207:    fn tier3_live_itemshop_vacate_posts_the_type_two_notice_from_boot() {` |
| `tier3_live_music_select_highest_tab_keeps_only_band_four_rows_from_boot` | `crates/recomp2jam/src/live_music_select_input_legs.rs:200:    fn tier3_live_music_select_highest_tab_keeps_only_band_four_rows_from_boot() {` |
| `tier3_live_music_select_ok_sends_the_staged_4000_from_boot` | `crates/recomp2jam/src/live_music_select_input_legs.rs:275:    fn tier3_live_music_select_ok_sends_the_staged_4000_from_boot() {` |
| `tier3_live_music_select_row_pick_commits_the_song_from_boot` | `crates/recomp2jam/src/live_music_select_input_legs.rs:137:    fn tier3_live_music_select_row_pick_commits_the_song_from_boot() {` |
| `tier3_live_musicshop_cart_row_removes_the_picked_song_from_boot` | `crates/recomp2jam/src/live_musicshop_input_legs.rs:288:    fn tier3_live_musicshop_cart_row_removes_the_picked_song_from_boot() {` |
| `tier3_live_musicshop_download_confirm_and_cancel_from_boot` | `crates/recomp2jam/src/live_musicshop_input_legs.rs:355:    fn tier3_live_musicshop_download_confirm_and_cancel_from_boot() {` |
| `tier3_live_musicshop_openview_clears_the_painted_preview_plate_from_boot` | `crates/recomp2jam/src/live_musicshop_input_legs.rs:217:    fn tier3_live_musicshop_openview_clears_the_painted_preview_plate_from_boot() {` |
| `tier3_live_room_create_sheet_cancel_dismisses_and_gives_the_chat_edit_back_from_boot` | `crates/recomp2jam/src/live_room_input_legs.rs:697:    fn tier3_live_room_create_sheet_cancel_dismisses_and_gives_the_chat_edit_back_from_boot() {` |
| `tier3_live_room_create_sheet_commit_posts_one_2004_from_boot` | `crates/recomp2jam/src/live_room_input_legs.rs:592:    fn tier3_live_room_create_sheet_commit_posts_one_2004_from_boot() {` |
| `tier3_live_room_create_sheet_normal_mode_toggle_selects_the_normal_face_from_boot` | `crates/recomp2jam/src/live_room_input_legs.rs:771:    fn tier3_live_room_create_sheet_normal_mode_toggle_selects_the_normal_face_from_boot() {` |
| `tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:1022:    fn tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot() {` |
| `tier3_live_waiting_extend2_whispers_the_second_seat_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:414:    fn tier3_live_waiting_extend2_whispers_the_second_seat_from_boot() {` |
| `tier3_live_waiting_extend3_whispers_the_third_seat_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:531:    fn tier3_live_waiting_extend3_whispers_the_third_seat_from_boot() {` |
| `tier3_live_waiting_extend4_whispers_the_fourth_seat_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:554:    fn tier3_live_waiting_extend4_whispers_the_fourth_seat_from_boot() {` |
| `tier3_live_waiting_extend5_whispers_the_fifth_seat_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:578:    fn tier3_live_waiting_extend5_whispers_the_fifth_seat_from_boot() {` |
| `tier3_live_waiting_extend6_whispers_the_sixth_seat_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:457:    fn tier3_live_waiting_extend6_whispers_the_sixth_seat_from_boot() {` |
| `tier3_live_waiting_extend7_whispers_the_seventh_seat_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:602:    fn tier3_live_waiting_extend7_whispers_the_seventh_seat_from_boot() {` |
| `tier3_live_waiting_first_skill_arrows_wrap_the_staged_ring_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:199:    fn tier3_live_waiting_first_skill_arrows_wrap_the_staged_ring_from_boot() {` |
| `tier3_live_waiting_messenger_clears_the_lit_lamps_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:548:    fn tier3_live_waiting_messenger_clears_the_lit_lamps_from_boot() {` |
| `tier3_live_waiting_muselect_opens_the_song_dialog_for_the_master_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:501:    fn tier3_live_waiting_muselect_opens_the_song_dialog_for_the_master_from_boot() {` |
| `tier3_live_waiting_speed_left_mirrors_and_repaints_the_lower_step_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:100:    fn tier3_live_waiting_speed_left_mirrors_and_repaints_the_lower_step_from_boot() {` |
| `tier3_live_waiting_speed_right_stays_at_the_eleven_ceiling_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:144:    fn tier3_live_waiting_speed_right_stays_at_the_eleven_ceiling_from_boot() {` |
| `tier3_live_waiting_second_skill_arrows_wrap_the_staged_ring_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:271:    fn tier3_live_waiting_second_skill_arrows_wrap_the_staged_ring_from_boot() {` |
| `tier3_live_waiting_third_skill_arrows_wrap_the_staged_ring_from_boot` | `crates/recomp2jam/src/live_waiting_input_legs.rs:328:    fn tier3_live_waiting_third_skill_arrows_wrap_the_staged_ring_from_boot() {` |
| `tier3_live_myroom_bagsort_click_sends_the_empty_5038_from_boot` | `crates/recomp2jam/src/live_myroom_input_legs.rs:434:    fn tier3_live_myroom_bagsort_click_sends_the_empty_5038_from_boot() {` |
| `tier3_live_myroom_conference_click_posts_the_type_20_sheet_from_boot` | `crates/recomp2jam/src/live_myroom_input_legs.rs:364:    fn tier3_live_myroom_conference_click_posts_the_type_20_sheet_from_boot() {` |
| `tier3_live_myroom_messenger_click_posts_the_no_connection_sheet_from_boot` | `crates/recomp2jam/src/live_myroom_input_legs.rs:488:    fn tier3_live_myroom_messenger_click_posts_the_no_connection_sheet_from_boot() {` |
| `tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot` | `crates/recomp2jam/src/live_musicshop_input_legs.rs:1066:    fn tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot() {` |
| `typing_on_the_room_scene_fills_the_room_chat_draft` | `crates/o2jam-shell/src/screens/game/mod.rs:42112:    fn typing_on_the_room_scene_fills_the_room_chat_draft() {` |
| `waiting_create_room_commit_stages_room_over_scripted_gateway` | `crates/recomp2jam/src/session.rs:16099:    fn waiting_create_room_commit_stages_room_over_scripted_gateway() {` |
| `waiting_top_buttons_sit_on_their_own_block_rects` | `crates/o2jam-shell/tests/real_art.rs:702:fn waiting_top_buttons_sit_on_their_own_block_rects() {` |
