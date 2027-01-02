# Waiting-state extra-file test audit (157 tests)

Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). VA = file offset + `0x400000`.
Method: `docs/parity-method.md` (static-first) and
`docs/live-path-reachability.md`. Every assigned test was checked against
fresh REA reads in this pass; existing audit rows were not used as the oracle.

Scope: every Waiting-state or Waiting music-select test in the files left
outside `docs/parity/audit-waiting-shell.md`:
`crates/o2jam-shell/src/screens/paint.rs` (86),
`crates/o2jam-shell/src/screens/side.rs` (33),
`crates/o2jam-shell/src/screens/lobby_controls.rs` (18),
`crates/o2jam-shell/src/staging/tests.rs` (13),
`crates/o2jam-shell/src/screen.rs` (6),
`crates/o2jam-shell/src/window.rs` (1).

Verdicts:

- `CONFIRMED` — assertions match the exe static rule, constants, order,
  conditions, or edge behaviour (or a pure seam contract whose whole
  behaviour is the guarded helper).
- `WRONG TEST` — test contradicted the exe; rewritten to the exe rule.
- `WRONG CODE` — production diverged from the exe; fixed at root cause and
  pinned by the test.
- `OPEN DEVIATION` — behaviour is not statically traceable (capture-pinned,
  ADR deviation, archive-only, or unimplemented); the next evidence step is
  in the OPEN section. No OPEN row claims exe parity.

## Fresh evidence legend

- `EV_W_ROLE` = `ev_98ee4c505dfabb8350bfd7728ff7099122b93628cec9aea80cceb36682b237d4`
  — `FUN_004ae350`, `FUN_004b4a00`, `FUN_004b4d30`, `FUN_004b5560`,
  `FUN_004b22d0`, `FUN_004b5850`, `FUN_0055d820`, `FUN_005400b0`,
  `FUN_005400d0`, `FUN_0052ac90`.
- `EV_W_DISP` = `ev_e384b6647183c1c48192753849a5be1ad1e5035904525f66687cf559f8386d78`
  — `FUN_004b7c60`, `FUN_004b8b90`, `FUN_004b81e0`, `FUN_004b2540`,
  `FUN_004b2e30`, `FUN_004b42d0`, `FUN_004bcaa0`, `FUN_004bdfa0`,
  `FUN_004b06a0`, `FUN_004ba6c0`.
- `EV_W_LIVE` = `ev_d0b3ea73897dcaf5117b6948693ae851b5731c654ad7f146a4e3da7baaef1ac6`
  — `FUN_004aac80`, `FUN_004bb2c0`, `FUN_004ad350`, `FUN_004bb570`,
  `FUN_004bb760`, `FUN_004bbb30`, `FUN_004bbf20`, `FUN_004c0690`,
  `FUN_004ab330`, `FUN_004b6620`.
- `EV_W_SEAT` = `ev_50a494a29ac4bcff0e73a7eb850823fa65bfe80a11f2cce726fb71e6c347462c`
  — `FUN_0052a6a0`, `FUN_0052abd0`, `FUN_0052ab40`, `FUN_0052a2b0`,
  `FUN_0052ac00`, `FUN_0052ac60`, `FUN_0052acc0`, `FUN_0052acf0`,
  `FUN_0052b150`, `FUN_0052adc0`.
- `EV_W_SCROLL` = `ev_652ded3a0c216905e1e0b4fafa4ffe7fde86e7c1ca9d9fc717ecbc70e4aed813`
  — `FUN_0050fcc0`, `FUN_0050ebf0`, `FUN_0050ec20`, `FUN_0050ed00`,
  `FUN_0050e8d0`, `FUN_0050e7c0`, `FUN_0050f030`, `FUN_0050ee50`,
  `FUN_0050e320`, `FUN_00511ce0`.
- `EV_W_SCROLL2` = `ev_4e9f0219aaf6f425d7fdb419faef87867eef96f8a11a92c572e1b4bcbcad0330`
  — `FUN_00490690`, `FUN_004906f0`, `FUN_004b9a10`, `FUN_004b9a60`,
  `FUN_00511da0`, `FUN_00510730`, `FUN_0050efe0`, `FUN_0050edb0`,
  `FUN_004f72b0`, `FUN_004f72e0`.
- `EV_W_FRAME` = `ev_cc639d0f6c8ae855d7051a57eddd561a0858f445dc6a8082d8936be48d47d731`
  — `FUN_004f6a30`, `FUN_0048c810`, `FUN_0048c890`, `FUN_0042f400`,
  `FUN_0042f4f0`, `FUN_0042f870`, `FUN_0042f5a0`, `FUN_004b0a50`,
  `FUN_004b5e80`, `FUN_004ac280`.
- `EV_W_FRAME2` = `ev_081a273d43e56bab0e6f386a3da09a107e18e7326164d080a5121e85632afab7`
  — `FUN_004f6a30` instruction listing.
- `EV_W_FRAME3` = `ev_fdccf9a73b15372aa3703e51b4db6fd0846a6387b474619d2b2c6dff47fd9f8b`
  — `FUN_0042f7c0`, `FUN_0042f810`, `FUN_0042f9b0`, `FUN_0042f910`,
  `FUN_0042f990`, `FUN_0042fe40`, `FUN_0041e0f0`.
- `EV_W_MAP` = `ev_d6d87e31570e035d8c9aa87bea9d481ac713a2ed5c1631587e1a083d3e3a8806`
  — `FUN_004b3a70`, `FUN_0055cad0`, `FUN_0055d420`, `FUN_00540c90`,
  `FUN_00540d40`, `FUN_004bb1e0`, `FUN_004bff90`, `FUN_0050f520`,
  `FUN_0050f680`, `FUN_0050f6a0`.
- `EV_W_MAPSLOT` = `ev_ff31f740e4703bce7c38e71ad8821b77bda949ff42b5759a6e2dc2cac1ee5fdf`
  — `FUN_004b3a70` assembly (`DIV 3` at file `0xb3ccd`).
- `EV_W_SEATCAP` = `ev_4c6cda9a85e0fe7521017a6c75e1e8487de29e38f67ce794c3380de3c967646e`
  — `FUN_0052a7d0` (`"Lv:%2d %s"`).
- `EV_W_SEATCAP2` = `ev_466e2530cb404e03299bae5315e00f394d79cfe1fc6dac9c33424f812b8ca937`
  — `"Lv:%2d %s"` literal bytes at `0x64c764`.
- `EV_W_HEADER` = `ev_1d147729fb2a76ed5c49ce95d32993acbed86648f868c3e23f4630d6cbd9f5df`
  — `FUN_004bcaa0` instruction listing.
- `EV_W_BPM` = `ev_81335cf226ed9fe1e5241ca85dd848e66613b0a879aa10850e3c906ad1fe471a`
  — `FUN_004bdfa0` instruction listing (`%0.f` VA `0x64a1d4`, `-0-` VA `0x64a1d0`,
  empty VA `0x644d87`).
- `EV_W_FUNC2E` = `ev_eae6f2283941df39fe44eac132aeee0102a4501c4013ab33332e1a974d34fc94`
  — `FUN_004b2e30` (`MUSICNAME`, `LEVEL` frame formula, seat text/avatar).
- `EV_W_SKILL999` = `ev_d5c9044f029f39ad8fb8faf3afa13fa9b4af7f572597cfc2b8325cb78c761c6a`
  — `FUN_004bbb30` instruction listing (`strcmp "999"` + VA `0x64a180`).
- `EV_W_INF` = `ev_6f8e9abee5c694e800614b2cdd339bcc8c6c880e8575f978f727211bf7edfe11`
  — bytes at `0x64a180` (`" ∞"`) and `0x64a184` (`"999"`).
- `EV_W_CHATFMT` = `ev_16d46edf0382ba2063dc84eff36b848e39a702534412aa10af02b04fb901ef23`
  — `[%12s] %s` literal at `0x64d8d4`.
- `EV_W_CHATFMT2` = `ev_cbbebd8b410bcd3ff0bb3a044f59dafbe207c38e895fe322e538a426ed6f37ff`
  — `FUN_0055eca0` (`wsprintfA("[%12s] %s")`).
- `EV_W_CHATCOL_USER` = `ev_1f58bca721558a06045a9879a48d4167cfdf1a6d8da431546b03f27067abe506`
  — `0xdedede` push sites incl. `FUN_004b9dc0` file `0xb9f7a`.
- `EV_W_CHATCOL_ADMIN` = `ev_80c948b2d3419190d9d48980aa62b655787f0d00b28bbb2873630ec18fc6fad7`
  — `0x71e6` push sites incl. `FUN_004b9dc0`.
- `EV_W_CLOSE` = `ev_b63546d23d8a4d4499201c549af3941b931a27b84cd33926a37119d95dbbf579`
  — `FUN_005a4b90` loading focus-exit branch (`0x650d08`).
- `EV_W_CLOSEB` = `ev_331745778a940f7ab1b6062c38e6f709c2856fb4af60ae47aff8c68087ac54f1`
  — caption bytes at `0x650d08`.
- `EV_SEL_CORE` = `ev_2ff873c58bc07c681711f1f723f3cb5dcb0a2d6fa3d59501e0f49bb27f52e866`
  — `FUN_0043e9b0`, `FUN_0044e4d0`, comparators, `FUN_0044ac50`,
  `FUN_0044d500`, `FUN_0044e1a0`, `FUN_0044f8a0`.
- `EV_SEL_COMP` = `ev_4541e85029772c697cada8eedcd0e4efcf29459a236cd03bd77ed7053b6b8aa2`
  — `FUN_00444630`, `FUN_00447e70`, `FUN_00452850`, `FUN_00452bd0`,
  `FUN_004515a0`, `FUN_00451c80`, `FUN_0043e1f0`, `FUN_004441f0`,
  `FUN_00527610`, `FUN_00527420`.
- `EV_SEL_FILTER` = `ev_1927ad6da3bb65801ff861dbb91260d8bec439fb4c1fd812198ef4c9decbbb94`
  — `FUN_00446950`, `FUN_00447050`, `FUN_00447730`, `FUN_0043c6d0`,
  `FUN_0043cda0`, `FUN_0043cc20`, `FUN_0043cb40`, `FUN_0043ce00`.
- `EV_SEL_BTN` = `ev_7f4320459938742ee6bcc893220ec8fe0b669ad4373f1242616d359e8e443714`
  — `FUN_00526df0` (`SelectMusic` ctor), `FUN_0053fe50` (gender pair 0x24/0x23).
- `EV_W_STR` = `ev_282cae2f7a98d7f3f14387907ec94de4a3b9449665d9a308ea1bd45a2b16e85a`
  — `%3d/%3d` (0x645aa0), `선곡결과 (%d곡)` (0x645aa8),
  `검색결과 (%d곡)` (0x645ab8), genre/STEP tables, `검색 결과가 없습니다.`.
- `EV_W_BANNER` = `ev_84cfab6e127c8d22c2fec2ec266691e8d509563d852d9cce3d3aed9c580bd530`
  — `%s 검색 결과입니다.` (0x645a50), `%s -> %s 검색 결과입니다.` (0x645a64),
  `%s -> %s-> %s 검색 결과입니다.` (0x645a80).

## `crates/o2jam-shell/src/screens/paint.rs` (86)

| test | exe site + evidence IDs | verdict | one-line change note |
|---|---|---|---|
| `waiting_seats_follow_wire_slots_and_pad_to_eight` | `FUN_004b5560` loop `< 8`, `FUN_004b7c60` seat range (EV_W_ROLE, EV_W_DISP) | CONFIRMED | Added live chain and ev IDs. |
| `waiting_row_text_shows_name_team_and_ready` | fallback row text; exe seat line `FUN_0052a7d0` (EV_W_SEATCAP) | OPEN DEVIATION | Marked fallback; next step retire flat row. |
| `waiting_header_wells_show_one_wire_digit_each` | `FUN_004bcaa0` frame args (EV_W_HEADER, EV_W_LIVE) | CONFIRMED | Added live chain/ev IDs; zero-input path matches. |
| `waiting_header_class_chips_stay_unpainted_without_a_source` | negative chip source; no chip write in fresh funcs (EV_W_LIVE) | OPEN DEVIATION | Kept capture-pinned negative; next step trace chip writer. |
| `guest_sees_the_wire_master_on_the_left_cover` | 3003 seat reader `FUN_0055cad0` (EV_W_MAP) | CONFIRMED | Added seam/ev IDs. |
| `guest_self_seat_lands_at_its_member_id_cover` | 3003 seat reader `FUN_0055cad0` (EV_W_MAP) | CONFIRMED | Added seam/ev IDs. |
| `waiting_master_paints_start_while_guest_paints_ready` | `FUN_004ae350`/`4b4a00`/`4b4d30` role gates (EV_W_ROLE) | CONFIRMED | Added live chain/ev IDs. |
| `waiting_master_paints_no_inactive_dress_over_the_confirm_rect` | `FUN_004ae350` master resets 6e/6f, guest role 3 shows (EV_W_ROLE) | CONFIRMED | Removed OPEN marker; fresh static. |
| `waiting_confirm_face_paints_the_armed_record_for_either_role` | `FUN_004f6a30` kind-0x2000 frame 3 (EV_W_FRAME2, EV_W_ROLE) | CONFIRMED | Added live chain/ev IDs. |
| `waiting_confirm_face_keeps_the_rest_record_without_pressed_art` | `FUN_0042f870` clamps frame to max (EV_W_FRAME) | CONFIRMED | Added live chain/ev IDs. |
| `waiting_confirm_face_leaves_the_other_role_control_unpainted` | `FUN_004ae350`/`4b4a00`/`4b4d30` role gates (EV_W_ROLE) | CONFIRMED | Removed OPEN marker; fresh static. |
| `waiting_paints_ready_dots_for_seats` | fallback dot ink (ADR-0003) | OPEN DEVIATION | Marked fallback; next step staged seat record. |
| `waiting_seat_grid_is_four_columns_by_two_rows` | capture-pinned fallback grid | OPEN DEVIATION | Marked capture pin; next step bound seat origins. |
| `waiting_scene_keeps_ready_dots_over_art` | fallback dot overlay | OPEN DEVIATION | Marked fallback; next step seat ReadyPlate record. |
| `waiting_notice_board_zero_words_leave_the_header_backdrop_visible` | archive key-0 decoder property | OPEN DEVIATION | Marked archive decoder; next step .oji key-0 blit read. |
| `waiting_covers_paint_per_seat_rects` | covers 0x1650003d..44; text draw capture (EV_W_ROLE, EV_W_SEATCAP) | OPEN DEVIATION | Marked text-cell presentation OPEN. |
| `master_emblem_stages_only_on_the_creator_seat` | master-flag seat filter; master byte static (EV_W_ROLE) | CONFIRMED | Added seam/ev IDs. |
| `base_ready_waits_on_the_plain_backdrop_without_a_select_popup` | backdrop record setter untraced; role-2 popup static (EV_W_LIVE) | OPEN DEVIATION | Next step trace State_Waiting record setter. |
| `challenger_waits_on_the_versus_sheet_with_the_select_popup` | popup role-2 static (EV_W_LIVE); VS record untraced | OPEN DEVIATION | Next step trace State_Waiting record setter. |
| `champion_waits_on_the_versus_sheet_without_the_select_popup` | role-2 popup gate static (EV_W_LIVE); VS record untraced | OPEN DEVIATION | Next step trace State_Waiting record setter. |
| `waiting_cover_names_ink_the_template_text_cell` | `FUN_0052a7d0` `Lv:%2d %s` (EV_W_SEATCAP); bearing capture | OPEN DEVIATION | Fixed expected text; bearing stays capture-pinned. Staged path paints no shell ready dot; `Wait_ReadyText.ojs` child owns that mark. |
| `waiting_zero_skill_counts_leave_the_x_boxes_bare` | zero count writes empty string 0x644d87 (EV_W_LIVE) | CONFIRMED | Added live chain/ev IDs. |
| `waiting_seat_avatar_centers_the_stacked_worn_figure_in_its_slot` | `FUN_0052a6a0` offset (0x5a,0x3c) (EV_W_SEAT) | CONFIRMED | Added live chain/ev IDs. |
| `waiting_seat_paints_bare_arms_for_the_face_only_row` | `FUN_00540e40` base kit 30/31/33/32/34 (`ev_e745df128098894bb6140c0ad4b996072c4bcd11504dbe992db27d63a1ecffa6`) | CONFIRMED | Static-evidence closure: item 31 base-kit arm/hand layer is painted by the seat path on real `avatar.opa`. |
| `waiting_seat_avatar_paints_the_local_figure_into_its_slot` | `FUN_0052a6a0` offset + draw +1 x (EV_W_SEAT) | CONFIRMED | Added live chain/ev IDs. |
| `waiting_seat_avatars_paint_each_occupied_seat_slot` | 3003/3004 seats + `FUN_0052a6a0` (EV_W_MAP, EV_W_SEAT) | CONFIRMED | Added seam/ev IDs. |
| `waiting_seat_avatars_skip_empty_and_locked_seats` | `FUN_004b2e30` empty branch (EV_W_FUNC2E) | CONFIRMED | Added seam/ev IDs. |
| `empty_covers_leave_the_staged_panels_untouched` | `FUN_0052a2b0`/`4b2e30` empty branch (EV_W_SEAT) | CONFIRMED | Added seam/ev IDs. |
| `staged_worn_figures_hide_the_baked_cover_sketch` | capture-pinned cover suppression (#336) | OPEN DEVIATION | Marked capture pin; next step cover record selection. |
| `lit_team_button_paints_record_1_and_unlit_tiles_stay_bare` | entry frame reset + `FUN_0048c890`/`42f7c0` record 1 (EV_W_ROLE, EV_W_FRAME3) | CONFIRMED | Added live chain/ev IDs. |
| `wins_box_shows_the_champion_streak` | WINNERSCORE 0x1640006d writers (EV_W_LIVE); streak source untraced | OPEN DEVIATION | Next step trace streak writer. |
| `wins_box_stays_empty_without_a_champion` | negative WINNERSCORE ink | OPEN DEVIATION | Next step trace 0x1640006d empty branch. |
| `speed_suffix_paints_no_text_without_a_staged_speed_image` | `FUN_004bcaa0` sets control `0x16500066` via `FUN_0042f870(_DAT_00779808+1,0)`; `FUN_0042f870` paints record `frame-1 = speed`; no GDI text call; `ev_68bbf1397ca2a6850d26814e3596ffa69b6671a572e305096a226f047af154e4`, `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5` | FIXED CODE | Removed SPEED_NUM `X3` text fallback; red: no-image speed rect still inked text. |
| `waiting_speed_and_random_cards_paint_one_record_each` | speed frame static; RANDMAP rest record capture (EV_W_HEADER) | OPEN DEVIATION | Next step pin 0x1650004f frame choice. |
| `waiting_speed_arrows_keep_the_bright_rest_record` | quiesced capture pin | OPEN DEVIATION | Next step read 0x16200064/65 frame state. |
| `waiting_map_cell_keeps_the_baked_random_label` | capture pin; `FUN_004b3a70` has %3 map branch (EV_W_MAP) | OPEN DEVIATION | Next step qualified arena-0 capture/static trace. |
| `skill_slots_show_staged_ring_ids_only` | exe loads ring item image `FUN_004bb760` (EV_W_LIVE); shell text stand-in | OPEN DEVIATION | Next step paint catalog ring body. |
| `song_title_inks_the_bound_plate_without_a_shell_plate` | `FUN_004b2e30` caption writer (EV_W_FUNC2E); bearing capture | OPEN DEVIATION | Next step pin text draw origin/background. |
| `waiting_music_caption_prefers_the_catalog_title` | `FUN_004b2e30` music-name writer (EV_W_FUNC2E) | CONFIRMED | Added seam/ev IDs. |
| `waiting_music_caption_falls_back_to_song_id` | exe no-match leaves control unset (EV_W_FUNC2E) | OPEN DEVIATION | Next step pin no-catalog MUSICNAME state. |
| `waiting_musicname_paints_the_catalog_title` | source static (EV_W_FUNC2E); bearing capture | OPEN DEVIATION | Next step pin MUSICNAME draw origin. |
| `musicname_paints_nothing_without_a_song_source` | no-record found-flag branch (EV_W_FUNC2E) | OPEN DEVIATION | Next step pin initial no-song text. |
| `waiting_seat_caption_prints_level_and_name_only` | `FUN_0052a7d0` `"Lv:%2d %s"` (EV_W_SEATCAP, EV_W_SEATCAP2) | WRONG CODE | Fixed format from `Lv.%d:%s` to `Lv:%2d %s`; test updated. |
| `waiting_chat_box_paints_no_history_without_a_source` | list reset `FUN_00511ce0` (EV_W_SCROLL); history source model | OPEN DEVIATION | Next step pin wire-to-list text source. |
| `waiting_chat_row_text_right_aligns_the_sender_in_a_12_wide_field` | `FUN_0055eca0` `[%12s] %s` (EV_W_CHATFMT, EV_W_CHATFMT2) | CONFIRMED | Added seam/ev IDs. |
| `waiting_chat_rows_stack_at_the_exe_measured_pitch` | rig-measured row top; 98/0x11 static (EV_W_SCROLL) | OPEN DEVIATION | Next step pin row top from staged list control. |
| `waiting_chat_row_text_brackets_admin_rows_like_user_rows` | same format `[%12s] %s` (EV_W_CHATFMT) | CONFIRMED | Added seam/ev IDs. |
| `waiting_chat_without_live_rows_paints_only_the_caret` | caret inset capture-pinned | OPEN DEVIATION | Next step pin edit caret geometry. |
| `waiting_chat_paints_user_rows_in_the_exe_gray_at_the_list_rect` | ink 0xdedede static (EV_W_CHATCOL_USER); no-scrim capture | OPEN DEVIATION | Next step pin list text background. |
| `waiting_chat_paints_admin_rows_in_the_exe_amber` | ink 0x71e6 static (EV_W_CHATCOL_ADMIN); no-scrim capture | OPEN DEVIATION | Next step pin list text background. |
| `waiting_chat_shows_only_the_newest_rows` | visible count 5 static (EV_W_SCROLL); paint direction capture | OPEN DEVIATION | Next step read list paint direction. |
| `waiting_chat_paints_the_draft_at_the_edit_rect_with_the_caret_after_it` | caret/width position capture-pinned | OPEN DEVIATION | Next step pin edit text/caret origin. |
| `waiting_chat_paints_the_caret_on_an_empty_input` | caret ink capture-pinned | OPEN DEVIATION | Next step pin edit caret origin. |
| `waiting_chat_native_fallback_rects_match_the_state_waiting_bnd` | archive `.bnd` ordinals 42/19 | CONFIRMED | Added seam note. |
| `waiting_chat_falls_back_to_native_rects_without_staged_art` | ADR-0003 no-art fallback | OPEN DEVIATION | Next step stage real Waiting art. |
| `waiting_random_cards_carry_no_card_data` | negative capture; `FUN_004ad350` mounts bodies (EV_W_LIVE) | OPEN DEVIATION | Next step pin plain-song rect state. |
| `random_song_inks_both_mini_cards_from_the_staged_card_body` | random branch mounts `Wait_Effect_Rand1/2.ojs` (EV_W_LIVE) | CONFIRMED | Added live chain/ev IDs. |
| `messenger_lamps_hide_at_rest_and_ink_only_on_an_alert` | `FUN_004c0690` stops lamps with `FUN_0042f4f0` on zero and starts `FUN_0042f400(0,800,0,0)` when idle; seam: staged lamp paint only (`ev_e69412bf…`, `ev_560bbf07…`; cross-audit side-social re-pin) | CONFIRMED | Superseded: seam test pins the 800 ms arm and hide/start branch; capture records stay out of the assertion. |
| `room_title_anchors_to_the_roomname_rect` | ROOMNAME code static (EV_W_ROLE); bearing/no-scrim capture | OPEN DEVIATION | Next step pin TEXT draw origin. |
| `the_waiting_notice_takes_the_room_title_line` | notice box stand-in; sheet unpinned | OPEN DEVIATION | Next step pin exe notice box control. |
| `unstaged_regions_paint_nothing` | empty placement list guard | OPEN DEVIATION | Kept OPEN; next step exe control-walk empty-list pin. |
| `staged_scene_prefers_bnd_anchors_over_the_legacy_grid` | staged anchor seam | CONFIRMED | Added seam note. |
| `host_paints_the_select_button_while_peer_keeps_the_bpm_cover` | owner decision #278; exe display OPEN | OPEN DEVIATION | Next step qualified exe host/peer capture (#312). |
| `waiting_song_rect_bodies_swap_with_the_role` | owner decision #278 + static role gates (EV_W_ROLE) | OPEN DEVIATION | Next step qualified exe capture for song rect. |
| `map_arrow_cycle_skips_the_pinned_stages_and_leaves_random_wrap_open` | `FUN_004bb570` + table 0x649ac4 (EV_W_LIVE) | CONFIRMED | Removed OPEN marker; fresh static step/skip/rules. |
| `waiting_control_ids_match_their_staged_bodies` | archive STATE_WAITING sprite names | CONFIRMED | Added seam note. |
| `waiting_caption_ids_name_the_pinned_controls` | codes 0x16400018/69/5e..60 (EV_W_MAP, EV_W_FUNC2E, EV_W_LIVE) | CONFIRMED | Added seam/ev IDs. |
| `waiting_mapname_cycles_the_room_word_table` | `FUN_004b3a70` `arena % 3`, zero->3 (EV_W_MAP, EV_W_MAPSLOT) | WRONG CODE | Fixed modulo 4 -> modulo 3; test updated for 4/5/6. |
| `waiting_mapname_paints_at_the_staged_rect` | `FUN_004b3a70` (EV_W_MAPSLOT); scrim/bearing capture | OPEN DEVIATION | Next step pin caption draw origin/background. |
| `waiting_bpm_formats_whole_tempos` | `%0.f` at 0x64a1d4 `FUN_004bdfa0` (EV_W_BPM) | CONFIRMED | Added seam/ev IDs. |
| `waiting_bpm_defaults_to_mismatch_without_a_record` | `-0-` at 0x64a1d0 static (EV_W_BPM); non-finite guard shell | OPEN DEVIATION | Next step MSVCRT `%0.f` NaN/Inf. |
| `waiting_bpm_paints_at_the_staged_rect` | source static (EV_W_BPM); no-scrim/bearing capture | OPEN DEVIATION | Next step pin BPM draw origin. |
| `waiting_bpm_paints_the_mismatch_default` | source static (EV_W_BPM); ink capture | OPEN DEVIATION | Next step pin BPM draw origin. |
| `waiting_skillcounts_pad_and_cap_late_slots` | `FUN_004bbb30` `strcmp "999"` -> `" ∞"` (EV_W_SKILL999, EV_W_INF) | WRONG CODE | Fixed cap-at-999 to replace exact 999 with `" ∞"`; test updated. |
| `cycled_skill_slot_repaints_its_selected_id_and_count` | ring handlers static (EV_W_LIVE); id text stand-in | OPEN DEVIATION | Next step paint catalog ring body. |
| `waiting_skillcounts_paint_at_their_staged_rects` | formatting static (EV_W_SKILL999); scrim presentation shell | OPEN DEVIATION | Next step pin caption draw origin/background. |
| `waiting_leaves_instname_and_notice_rects_unpainted` | negative INSTNAME/NOTICE (OPEN 1/2) | OPEN DEVIATION | Next step scan 0x16400019 + trace notice fill. |
| `waiting_scene_generation_pins_captions_faces_and_painted_pixels` | seam observability hash; exe fixes recut (`FUN_004bcaa0` no text fallback) | CONFIRMED | Re-cut hash `0xF699_4240_C6C2_F6DD` after removing the SPEED_NUM fallback text. |
| `acquire_music_4035_paints_only_its_own_bnd_badge_and_bar` | `FUN_004ab330` 4035 arm (EV_W_LIVE); badge ink capture | OPEN DEVIATION | Next step pin seat badge/bar frame. |
| `seat_two_team_plate_paints_at_the_exe_band_anchor` | 22 px correction capture-pinned | OPEN DEVIATION | Next step read seat-clone write-back offset. |
| `gender_control_id_pair_selects_the_seat_figure` | `FUN_00540c90` -> `FUN_0053fe50` 0x24/0x23 (EV_W_MAP, EV_SEL_BTN) | CONFIRMED | Added seam/ev IDs. |
| `local_seat_team_uses_the_derived_slot_byte` | `FUN_00540d40` +1, `FUN_005400d0` store (EV_W_MAP) | CONFIRMED | Added seam/ev IDs. |
| `flat_fallback_covers_bare_frames` | ADR-0003 flat fallback | OPEN DEVIATION | Existing OPEN doc kept. |
| `every_art_scene_hides_flat_fill` | staged art hides fallback seam | CONFIRMED | Existing seam doc kept. |
| `scene_indexes_cover_every_screen_once` | pure screen enum map | CONFIRMED | Existing seam doc kept. |
| `empty_art_falls_back_to_flat` | ADR-0003 no-art fallback | OPEN DEVIATION | Existing OPEN doc kept. |

## `crates/o2jam-shell/src/screens/side.rs` (33)

| test | exe site + evidence IDs | verdict | one-line change note |
|---|---|---|---|
| `select_music_button_uses_the_exe_class_defaults` | `FUN_00526df0` ctor fields (EV_SEL_BTN) | CONFIRMED | Added seam/ev IDs. |
| `every_side_returns_to_any_lobby` | pure side-return table | CONFIRMED | Added seam note. |
| `waiting_team_codes_map_run_to_zero_through_seven` | `FUN_004b22d0`/`48c810` code range (EV_W_ROLE, EV_W_FRAME) | CONFIRMED | Added seam/ev IDs. |
| `select_music_dialog_names_entries_in_block_order` | pure ControlList parser | CONFIRMED | Added seam note. |
| `select_genre_filters_name_the_reference_columns` | table 0x6455bc (EV_W_STR) | WRONG CODE | Replaced English stand-ins with exe Korean genre table; test updated. |
| `select_music_dialog_stays_empty_without_block` | pure parser negative | OPEN DEVIATION | Kept OPEN; next step exe loader absence pin. |
| `select_songs_walk_catalog_skipping_dead_slots` | `FUN_004441f0` row source (EV_SEL_COMP) | CONFIRMED | Added seam/ev IDs. |
| `select_rows_repeat_each_song_per_difficulty_slot` | `FUN_004441f0` row source (EV_SEL_COMP) | CONFIRMED | Added seam/ev IDs. |
| `select_visible_rows_pin_the_exe_dialog_row_count` | archive EXTEND1..10 bands | CONFIRMED | Replaced old comment with seam note. |
| `select_row_pitch_and_top_pin_the_exe_band_geometry` | archive row rects, pitch 23 | CONFIRMED | Replaced old comment with seam note. |
| `select_filter_columns_pin_button_counts` | archive STEP1/2/3 counts 5/6/8 | CONFIRMED | Replaced old comment with seam note. |
| `select_pager_caption_uses_ten_rows_per_page` | `%3d/%3d` 0x645aa0 `FUN_00447e70` (EV_W_STR) | WRONG CODE | Right-aligned width-3 fields per exe; test updated. |
| `no_owned_song_words_leave_the_local_catalog_rows_visible` | `FUN_004441f0` local row source (EV_SEL_COMP) | CONFIRMED | Added seam/ev IDs. |
| `select_row_hit_maps_the_search_table_bands` | pure click-band math | CONFIRMED | Added seam note. |
| `index_keys_match_korean_initials_and_doubled_forms` | `FUN_00444630` key tables (EV_SEL_COMP) | CONFIRMED | Added seam/ev IDs. |
| `select_rows_leave_levels_and_grades_undrawn` | pure row model | CONFIRMED | Added seam note. |
| `select_rows_name_each_chart_level_from_the_catalog_record` | `FUN_004441f0` catalog levels (EV_SEL_COMP) | CONFIRMED | Added seam/ev IDs. |
| `select_songs_take_their_availability_from_the_install_scan` | pure install-scan model | CONFIRMED | Added seam note. |
| `level_bands_keep_their_pinned_edges` | `FUN_00446950` bounds 1..7/8..18/19..26/>=27 (EV_SEL_FILTER) | CONFIRMED | Added seam/ev IDs. |
| `label_buttons_keep_their_own_bucket_only` | `FUN_00447050` row +4 = 1..5 (EV_SEL_FILTER) | CONFIRMED | Added seam/ev IDs. |
| `genre_buttons_keep_their_pinned_id_sets` | `FUN_00447730` row +0x214 sets (EV_SEL_FILTER) | CONFIRMED | Added seam/ev IDs. |
| `select_music_rows_narrow_per_filter_column` | filter predicates (EV_SEL_FILTER) | CONFIRMED | Added seam/ev IDs. |
| `select_filters_compose_as_and_in_click_order` | pure filter state composition | CONFIRMED | Added seam note. |
| `select_filter_click_clears_the_columns_chained_after_it` | dispatcher `FUN_0043e9b0` later-column clear (EV_SEL_CORE) | CONFIRMED | Added seam/ev IDs. |
| `select_filter_choice_maps_the_staged_buttons` | pure staged-rect hit map | CONFIRMED | Added seam note. |
| `select_captions_count_rows_and_pages` | `FUN_00447e70` captions 0x645ab8/aa8/aa0 (EV_SEL_COMP, EV_W_STR) | WRONG CODE | Korean captions + width-3 pager per exe; test updated. |
| `select_status_line_names_the_all_filter_path` | `FUN_00447050` 0x645a64 with 전체/전체 (EV_W_BANNER, EV_W_STR) | WRONG CODE | Replaced English stand-in with exe Korean banner; test updated. |
| `select_chosung_layout_counts_the_index_button_inventory` | pure placement arithmetic | CONFIRMED | Added seam note. |
| `select_chosung_layout_uses_the_smallest_row_pitch` | pure placement arithmetic | CONFIRMED | Added seam note. |
| `song_dialog_controls_keep_their_ordinal_paired_rects` | archive 134-control pairing invariant | OPEN DEVIATION | Marked archive invariant; next step fresh pairing wrapper read. |
| `select_chosung_layout_falls_back_without_index_buttons` | pure negative placement guard | CONFIRMED | Added seam note. |
| `select_chrome_inventory_covers_every_bound_control` | archive 134-control family inventory | OPEN DEVIATION | Marked archive invariant; next step pin class table. |
| `waiting_song_title_resolves_only_real_songs` | `FUN_004b2e30` caption resolver (EV_W_FUNC2E) | CONFIRMED | Added seam/ev IDs. |

## `crates/o2jam-shell/src/screens/lobby_controls.rs` (18)

| test | exe site + evidence IDs | verdict | one-line change note |
|---|---|---|---|
| `the_super_manager_notice_needs_the_kind_byte_and_the_room_word` | `FUN_004b2540` kind-8 + 0x778a5c gate (EV_W_DISP) | CONFIRMED | Added fresh ev ID. |
| `waiting_extend3_names_seat_two` | `FUN_004b8b90` subtract 0x16015022 (EV_W_DISP) | CONFIRMED | Added seam/ev IDs. |
| `waiting_extend4_names_seat_three` | `FUN_004b8b90` subtract (EV_W_DISP) | CONFIRMED | Added seam/ev IDs. |
| `waiting_extend6_names_seat_five` | `FUN_004b8b90` subtract (EV_W_DISP) | CONFIRMED | Added seam/ev IDs. |
| `waiting_extend7_names_seat_six` | `FUN_004b8b90` subtract (EV_W_DISP) | CONFIRMED | Added seam/ev IDs. |
| `waiting_extend8_names_seat_seven` | `FUN_004b8b90` subtract (EV_W_DISP) | CONFIRMED | Added seam/ev IDs. |
| `waiting_seat_row_rejects_self_and_empty_seats` | `FUN_004b7c60` name cap/empty/self + `FUN_004b8b90` (EV_W_DISP) | CONFIRMED | Added seam/ev IDs. |
| `waiting_chat_scroll_up_needs_the_waiting_parent_and_list` | `FUN_004b9a10` parent/notify/list gate (EV_W_SCROLL2) | CONFIRMED | Added seam/ev IDs. |
| `waiting_chat_scroll_down_needs_the_waiting_parent_and_list` | `FUN_004b9a60` + `FUN_0050fcc0` clamp (EV_W_SCROLL2, EV_W_SCROLL) | CONFIRMED | Added seam/ev IDs. |
| `two_consecutive_down_scrolls_advance_one_row_each` | `FUN_0050fcc0` clamp (EV_W_SCROLL) | CONFIRMED | Added seam/ev IDs. |
| `chat_scroll_notify_words_follow_the_step_sign` | `FUN_0050ee50` 0xd/0x13 vs 0xe/0x14 (EV_W_SCROLL) | CONFIRMED | Added seam/ev IDs. |
| `scroll_spec_parses_the_waiting_chat_parameter_string` | `FUN_0050e320` `%s%d%d` +0xc0/+0xbc (EV_W_SCROLL) | CONFIRMED | Added seam/ev IDs. |
| `chat_visible_rows_match_the_staged_list_heights` | `FUN_00511ce0` height/0x11 (EV_W_SCROLL) | CONFIRMED | Added seam/ev IDs. |
| `chat_hidden_and_offset_are_inverses_over_the_store_window` | `FUN_00511da0` seed + `FUN_0050fcc0` clamp (EV_W_SCROLL) | CONFIRMED | Added seam/ev IDs. |
| `waiting_chat_line_step_is_the_pixels_per_row_double_truncated` | `FUN_0050f030`/`50ebf0`/`50ec20` (EV_W_SCROLL) | CONFIRMED | Added seam/ev IDs. |
| `waiting_chat_track_press_maps_pixels_to_rows` | `FUN_0050e7c0`/`50ed00` clamp+delta (EV_W_SCROLL) | CONFIRMED | Added seam/ev IDs. |
| `chat_thumb_paints_the_truncated_row_travel` | `FUN_0050ee50` thumb*double trunc (EV_W_SCROLL) | CONFIRMED | Added seam/ev IDs. |
| `chat_store_clamps_the_scroll_offset` | `FUN_0050fcc0` ceiling/ring floor/zero (EV_W_SCROLL) | CONFIRMED | Added seam/ev IDs. |

## `crates/o2jam-shell/src/staging/tests.rs` (13)

| test | exe site + evidence IDs | verdict | one-line change note |
|---|---|---|---|
| `states_key_by_their_block_names` | pure block-name table, `STATE_WAITING` | CONFIRMED | Added seam note. |
| `block_name_round_trips_through_from_block` | pure enum/string round trip | CONFIRMED | Added seam note. |
| `declaration_holds_expected_rows_per_state` | pure staging table shape | CONFIRMED | Added seam note. |
| `rows_read_their_own_control_list` | pure archive routing table | CONFIRMED | Added seam note. |
| `dialog_rows_name_host_state_and_block` | pure dialog table | CONFIRMED | Added seam note. |
| `dialogs_key_by_their_block_names` | pure block-name table | CONFIRMED | Added seam note. |
| `dialog_hosts_follow_the_mount` | pure dialog host table | CONFIRMED | Added seam note. |
| `dialog_block_name_round_trips_through_from_block` | pure dialog enum round trip | CONFIRMED | Added seam note. |
| `select_music_stages_over_waiting` | pure synthetic archive staging | CONFIRMED | Added seam note. |
| `probe_waiting_top_overlaps` | diagnostic probe, no assertion | OPEN DEVIATION | Next step replace with asserted rect pin. |
| `probe_waiting_buttons_all` | diagnostic probe, no assertion | OPEN DEVIATION | Next step replace with asserted staging pin. |
| `probe_waiting_right_side` | diagnostic probe, no assertion | OPEN DEVIATION | Next step replace with asserted staging pin. |
| `chat_strip_faces_stage_at_their_composite_origin` | archive SET clone rects; pairing wrapper untraced | OPEN DEVIATION | Next step fresh write-back static read. |

## `crates/o2jam-shell/src/screen.rs` (6)

| test | exe site + evidence IDs | verdict | one-line change note |
|---|---|---|---|
| `walks_full_session_to_results` | shell transition table; exe edges untraced | OPEN DEVIATION | Next step trace state-manager edge table. |
| `retries_from_result_back_to_waiting` | Result->Waiting retry edge untraced | OPEN DEVIATION | Next step trace exe Result retry edge. |
| `leaves_result_for_room_list` | Result->Room edge untraced | OPEN DEVIATION | Removed old OPEN comment; same next step. |
| `backs_out_of_waiting_to_room` | BACK 3005 arm `FUN_004b81e0` (EV_W_FRAME) | CONFIRMED | Added seam/ev IDs. |
| `lobbies_host_side_screens` | Waiting lobby membership (EV_W_ROLE) | CONFIRMED | Added seam/ev IDs. |
| `rejects_reentering_loading_from_results` | pure transition-table rejection | CONFIRMED | Added seam note. |

## `crates/o2jam-shell/src/window.rs` (1)

| test | exe site + evidence IDs | verdict | one-line change note |
|---|---|---|---|
| `focus_return_from_loading_with_room_title_installs_waiting_with_caption` | `FUN_005a4b90` scene-10 title branch, caption VA 0x650d08 (EV_W_CLOSE, EV_W_CLOSEB) | CONFIRMED | Added fresh ev IDs and branch detail. |

## OPEN deviations and next evidence steps

- **Flat/fallback presentation** (`waiting_row_text...`, `waiting_paints_ready_dots...`,
  `waiting_seat_grid...`, `waiting_scene_keeps...`, `waiting_chat_falls_back...`,
  `flat_fallback...`, `empty_art_falls...`): ADR-0003 no-archive paths; next
  step stage real archive and prove the fallback never runs.
- **Capture-pinned presentation** (`waiting_cover_names...`, `waiting_covers...`,
  `song_title...`, `waiting_musicname...`, `room_title...`, `waiting_mapname_paints...`,
  `waiting_bpm_paints...` x2, `waiting_skillcounts_paint...`, `speed_suffix...`,
  `waiting_speed_and_random...`, `waiting_speed_arrows...`, `waiting_map_cell...`,
  `waiting_chat_rows_stack...`, `waiting_chat_*caret*` x2, `waiting_chat_draft...`,
  `waiting_chat_*rows*` x2, `waiting_chat_shows_only...`):
  next step pin the exe text draw origin/background or animation record.
- **Untraced writers/states** (`waiting_header_class...`, `wins_box_shows...`,
  `wins_box_stays...`, `base_ready...`, `challenger...`, `champion...`,
  `waiting_chat_box...`, `messenger_lamps...`, `acquire_music_4035...`,
  `seat_two_team_plate...`, `the_waiting_notice...`, `waiting_music_caption_falls...`,
  `musicname_paints_nothing...`, `staged_worn_figures...`):
  next step trace the named writer/record setter in the exe.
- **Music-select shell stand-ins** (`skill_slots...`, `cycled_skill_slot...`):
  exe loads catalog item images; next step paint the ring item body.
  `waiting_bpm_defaults...`: non-finite guard only; next step MSVCRT `%0f`.
- **Owner decision #278** (`host_paints...`, `waiting_song_rect...`):
  exe display rule stays OPEN; next step qualified exe capture (#312).
- **Archive/install data** (`waiting_notice_board...`,
  `song_dialog_controls_keep...`, `select_chrome_inventory...`,
  `chat_strip_faces_stage_at_their_composite_origin`): next step fresh loader/
  pairing-wrapper statics; tests skip without install-root.
- **Diagnostic probes** (`probe_waiting_top_overlaps`, `probe_waiting_buttons_all`,
  `probe_waiting_right_side`): no assertions; next step replace with asserted pins.
- **Screen flow edges** (`walks_full_session_to_results`,
  `retries_from_result_back_to_waiting`, `leaves_result_for_room_list`):
  next step trace the exe state-manager edges.

## Counts

| scope | assigned | CONFIRMED | WRONG TEST | WRONG CODE | OPEN DEVIATION |
|---|---:|---:|---:|---:|---:|
| `src/screens/paint.rs` | 86 | 34 | 0 | 3 | 49 |
| `src/screens/side.rs` | 33 | 26 | 0 | 4 | 3 |
| `src/screens/lobby_controls.rs` | 18 | 18 | 0 | 0 | 0 |
| `src/staging/tests.rs` | 13 | 9 | 0 | 0 | 4 |
| `src/screen.rs` | 6 | 3 | 0 | 0 | 3 |
| `src/window.rs` | 1 | 1 | 0 | 0 | 0 |
| **total** | **157** | **91** | **0** | **7** | **59** |
## Root-cause code fixes (exe statics won over captures)

1. `waiting_map_cycle_slot`: `FUN_004b3a70` uses unsigned `arena % 3`,
   zero remainder -> slot 3; the shell used low-word `% 4`. Fixed in
   `paint/waiting.rs`; test `waiting_mapname_cycles_the_room_word_table`
   updated (4 -> `한가한대전장의오후`, 5 -> `패자의역습`, 6 -> `원하지않은결말`).
2. `waiting_seat_caption`: `FUN_0052a7d0` formats `"Lv:%2d %s"`; the shell
   used `Lv.{level}:{name}` from a capture. Fixed; affected paint expectations
   and scene golden hash updated.
3. `waiting_skillcount_text`: `FUN_004bbb30`/`FUN_004bbf20` replace only the
   exact text `999` with `" ∞"` (VA `0x64a180`); wider counts pass through
   unclamped. Shell capped all counts above 999 at `999`. Fixed; test and
   golden hash updated.
4. `waiting_badge_layer` AX base: `FUN_004b2e30` sets frame arg
   `speed + 0x25` and `FUN_0042f870` draws record `frame - 1`, so the layer is
   `speed + 0x24`; shell used `0x25`. Fixed in `paint/waiting.rs`; existing
   `random_song_paints_the_ax_badge_frame` updated.
5. Music-select captions/constants in `side.rs`: `FUN_00447e70`/`FUN_00447050`
   and the 0x6455bc/0x645aa0..b8 rdata strings give Korean captions and
   `%3d/%3d` pager fields; shell published English stand-ins and unpadded
   pager text. Fixed (`select_genre_filters`, `select_search_caption`,
   `select_picked_caption`, `select_status_line`, `select_pager_caption`) and
   their tests updated. No other shell unit tests failed (2287 passed after
   the change before comment-only edits).
