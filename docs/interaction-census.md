# Interaction census — method and Room section

Purpose: a standing, per-state gap inventory that makes interaction parity
enumerable before playtest. Every interactive control gets one row with an
exe behavior pin and a verification status; no row is left without either a
certifying guard or the next evidence step. Room is filled in here; other
states point forward to their own sections.

Version pin: O2Jam 7.55 (`OTwo.exe` == `AngelO2Jam.exe`), 5,029,888 bytes,
SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4d2e9dd1def72c823b`.
Parent: [#916](https://github.com/ar-nim/recomp2jam/issues/916). Tier
definitions, red-proof, and the live caller-chain rule:
[`docs/live-path-reachability.md`](live-path-reachability.md).

## Method

Run this procedure for each `STATE_*` block. Keep the raw game data local
(`install-root/`, `extracted/`); the census stores control ids, codes, and
rect ordinals, never bulk archive bytes.

1. **Walk the `BOUND` section.** Parse every `IDC_*` entry in the block,
   including `SET` members, and emit one row per control id. Do not sort by
   file order or assume a positional pairing: the exe pairs by
   `rect ordinal = (code & 0xFFF) - 1`, bounds-checks against the `.bnd`
   count, and gives a miss the all-zero rect (pairing step VA `0x548640`,
   dossier `ev_3a869bb7…`; see [`docs/bnd-semantics.md`](bnd-semantics.md)).
   A zero-low-word container entry misses by design and is listed only for
   completeness.
2. **Expand `SET` groups per populated parent.** A member is template-local;
   match the parent by `code & 0xFF000` against the group's declared second
   parameter, then clone the member for each populated parent at
   `parent origin + member rect + anchor`. Skip parents past the live
   row/seat count. In Room, `SET 0x04 0x00021000` parents on
   `IDC_SCROLL_SROOM_CHAT` (`0x13021016`); `SET 0x11 0x00012000` parents on
   the six `IDC_BUTTON_SROOM_EXBUTTON*` rows (`0x1301201B..20`). The staging
   implementation is `avatar::expand_set_clones`; group-level exe behavior
   beyond the per-entry rule remains OPEN in `docs/bnd-semantics.md` OPEN 3.
3. **Classify by code family.** `0x132…` = button, `0x132010…` = tab/filter,
   `0x1302…` = scrollbar, `0x133…` = edit, `0x138…` = list; `0x130120…` row
   panels are interactive templates. `0x134…` text, `0x135…` static image,
   and `0x131…`/`0x136…`/`0x137…` art/avatar entries are paint-only. Add
   keyboard paths, hover, and navigation edges as extra rows even when no
   `.bnd` rect exists for them.
4. **Pin exe behavior, not staged art.** For each row record what press,
   hover, key, or navigation actually does, from statics/REA or a rig
   capture. Where a guard and a playtest disagree, keep both and mark the
   contradiction OPEN for the exe to arbitrate: `#536`'s local
   ALL/NORMAL/LIVE filter pin and the `[W]`/`[A]` report in `#290` were
   reconciled by the click arm (`FUN_0048fb40`: local row filter and
   tab-frame mark, no 2002); the missing half was the visible frame.
   `#88`'s Result BACK-to-Room pin versus `#294` stays OPEN.
5. **Set the status with one of two exact forms.**
   - `VERIFIED: <guard name> (Tier N)` — the guard has a live chain from a
     user entry to the guarded symbol, and its assertion covers the exe pin.
     A Tier 0 guard or a settled screenshot alone never verifies a
     player-visible row.
   - `OPEN: <next evidence step>` — name the REA/rig/capture or live guard
     still needed. Seam guards may be cited as context but never replace the
     step. Paint-only statics get a Tier 3 live-art pin as their step.
6. **Gate the inventory.** A future CI gate must fail when an interactive
   row has neither form, or when a cited guard name does not exist in
   `crates/`. Guard names in this document are cited without line numbers so
   code moves do not silently drift the census. The in-code source of many
   next steps is `ROOM_CONTROLS` (`HANDLER_STEP`) in
   `crates/o2jam-shell/src/screens/game/mod.rs`; every chat-tab row now
   carries an evidenced action instead of a next step.

## Room

Source: the `BOUND "State_Room.bnd"` block of the pinned
`ControlList_Interface.txt` (archive entry slot 1595, body 90,472 B,
SHA-256 `5d627fe33a767fa38536fd554d6b605c253bbf01d0823f37190f8f304a0dc4af`)
and `State_Room.bnd` (75 rects, 1,206 B). The walk finds **76 entries / 75
rects**: **37 interactive rows** and **39 static/container rows** below, plus
**3 non-`.bnd` input edges**. Every control id is listed once; ordinal is
`(code & 0xFFF) - 1`, with `-1` for the block self.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_STATE_ROOM` (`0x13000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | `OPEN: statics pin of the container code; no input row` |
| 0 | `IDC_BACK_SROOM_1` (`0x13100001`) | static art | 800x600 backdrop | `OPEN: Tier 3 live-art backdrop pin; seam every_bound_entry_paints_at_its_placement_origin (Tier 0)` |
| 1 | `IDC_BUTTON_SROOM_BACK` (`0x13200002`) | nav-edge | Chrome returns to Channel; menu Back is ours-by-design (no exe scene key handler). Exe `FUN_0048fd20` arm checks `FUN_00556680(0)`, then sends empty 2021 ChannelLogout (VA `0x48ff62`-`0x48ffa8`, files `0x8ff62`-`0x8ffa8`; REA `ev_f4007ac42a2d6ba7d02eb3f8a21506de3be11125fa11aa2e5aa27aecd50b51fe`, `ev_82127e1c6a3204659978bcd65db3abcb240dc96c24b108282b7bbb7203b8965a`); parity with `exit_room_to_channel` → `flush_channel_logout` (`session.rs:2683`) | `OPEN: Tier 3 live click leg live_click_staged_room_back_posts_empty_2021_from_boot not yet added; seam click_staged_room_back_returns_to_channel (Tier 0)` |
| 2 | `IDC_BUTTON_SROOM_SHOW_ALLMODE` (`0x13201003`) | tab | Local 2003 row filter only; peer tap carried no 2002 (W6FB-PEER-02, `#536`); click marks this tab active (frame 1), others frame 0, and repaints rows (`FUN_0048fb40`/`FUN_0048c810`, REA `ev_ff527707048e48accf48b6f291ad97a0abc6324dfb7b5a8f0df25f3318518c71`/`ev_e9f783fce3671c057d37820439860dbf27036d606c2c75100eee35d4c61e0b23`) | `VERIFIED: live_room_wa_tabs_toggle_the_selection_from_boot (Tier 3 live input; boot→Room→staged click→paint_at frame delta; no 2002)` |
| 3 | `IDC_BUTTON_SROOM_SHOW_NORMALMODE` (`0x13201004`) | tab | Local row filter; click marks this tab active (frame 1) and [W] inactive (frame 0); no wire frame | `VERIFIED: live_room_wa_tabs_toggle_the_selection_from_boot (Tier 3 live input; both edges, round trip, paint_at frame delta)` |
| 4 | `IDC_BUTTON_SROOM_SHOW_BATTLEMODE` (`0x13201005`) | tab | Local row filter (W6FB-PEER-02, `#536`) | `OPEN: live click and both toggle edges; seam room_filter_tabs_keep_only_their_family_of_rows (Tier 0)` |
| 5 | `IDC_BUTTON_SROOM_QUICKJOIN` (`0x13200006`) | button | Exe arm VA `0x4902ab` calls `FUN_004944c0` (VA/file `0x4944c0`/`0x944c0`): filter by tab family, no password, level window, free seat and existing room number; preferred subset (`0x76fca0 == 1`) wins; posts 3002 with the chosen number (files `0x94b7e`-`0x94ff5`; REA `ev_f4007ac42a2d6ba7d02eb3f8a21506de3be11125fa11aa2e5aa27aecd50b51fe`, `ev_cf0fd10de4d3a9d11616eb153f6edb5d7480199d92feeb552f0f4f59f47e5aa2`, `ev_b3856b0e94e0fd1d4dbe54f491dd621e510deec8cc6020bd459023f6b50a9428`). Our deterministic first-preferred pick is ours-by-design (exe `rand()` seed OPEN); zero eligible rows send no frame, notice caption OPEN | `VERIFIED: room_quickjoin_queues_one_3002_for_an_eligible_row_and_nothing_for_none (Tier 0) + live_room_quickjoin_click_posts_3002_from_boot (Tier 3 live input; boot→Room→staged click→one 3002 with room number→3003→Waiting)` |
| 6 | `IDC_BUTTON_SROOM_CREATE` (`0x13200007`) | nav-edge | Opens create sheet; Commit 2004 → Waiting as master (`#53`, `#269`) | `OPEN: live Room CREATE press; seams live_staged_create_sheet_commits_a_title (Tier 3) and waiting_create_room_commit_stages_room_over_scripted_gateway (Tier 2)` |
| 7 | `IDC_BUTTON_SROOM_ITEMSHOP` (`0x13200008`) | nav-edge | Enters Item Shop side (`#32`); `#178` T7 reports its browse chrome dead | `VERIFIED: live_room_itemshop_click_mounts_the_shop_side_from_boot (Tier 3 live input; boot→Room→staged rect click→Shop side→staged STATE_SHOP pixels and rect at three paint clocks→5006); seam staged_room_chrome_buttons_reach_their_side_views (Tier 0)` |
| 8 | `IDC_BUTTON_SROOM_MYROOM` (`0x13200009`) | nav-edge | Enters MyRoom side (`#32`); `#178` T8 target disputed | `VERIFIED: live_room_myroom_click_mounts_the_myroom_side_from_boot (Tier 3 live input; boot→Room→staged rect click→MyRoom side and Inventory panel→staged STATE_MYROOM pixels and rect at three paint clocks→5006); seam staged_room_chrome_buttons_reach_their_side_views (Tier 0)` |
| 9 | `IDC_BUTTON_SROOM_COUPON` (`0x1320000A`) | button | Web/promo chrome; label is not behavior (`#32`, `#169`) | `OPEN: REA click dispatch plus Tier 3 click; seam staged_room_control_without_a_target_records_a_labelled_noop (Tier 0)` |
| 10 | `IDC_BUTTON_SROOM_OPTION` (`0x1320000B`) | button | Opens Options over Room (`#31`); `#314` reports inert keys/hover there | `VERIFIED: Room entry plus live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3); key capture lives in the one dialog` |
| 11 | `IDC_BUTTON_SROOM_LEFT` (`0x1320000C`) | pager | Room-list pager; untraced after `#55` | `OPEN: REA pager dispatch plus Tier 3 click/viewport; HANDLER_STEP` |
| 12 | `IDC_BUTTON_SROOM_RIGHT` (`0x1320000D`) | pager | Room-list pager; untraced after `#55` | `OPEN: REA pager dispatch plus Tier 3 click/viewport; HANDLER_STEP` |
| 13 | `IDC_BUTTON_SROOM_CHAT_ALL` (`0x1320100E`) | chat tab | `FUN_0048fb40` passes `0x1320100e` to `FUN_0048c810` and then zeroes the chat mode word `+0x78` via `FUN_00492940`; the word's one reader is the chat edit's Enter arm (`FUN_00492960`), which sends the plain line as a 2017 whisper only on `3` and as a public 2012 otherwise, so the press turns the next line back into public chat. No ink moves (the tab is already lit) | `VERIFIED: tier3_live_room_chat_mode_tabs_clear_the_staged_whisper_from_boot (Tier 3; re-stage the peer, press, 2012 not 2017) + room_chat_all_friend_and_guild_presses_drop_the_staged_whisper_mode (Tier 1)` |
| 14 | `IDC_BUTTON_SROOM_CHAT_FRIEND` (`0x1320100F`) | chat tab | The arm passes `0x1320100e`, never its own code, so it relights ALL and runs the same `+0x78 = 0` write as ALL | `VERIFIED: tier3_live_room_chat_mode_tabs_clear_the_staged_whisper_from_boot + room_chat_all_friend_and_guild_presses_drop_the_staged_whisper_mode` |
| 15 | `IDC_BUTTON_SROOM_CHAT_GUILD` (`0x13201010`) | chat tab | Same arm as FRIEND: it relights ALL and runs the same `+0x78 = 0` write | `VERIFIED: tier3_live_room_chat_mode_tabs_clear_the_staged_whisper_from_boot + room_chat_all_friend_and_guild_presses_drop_the_staged_whisper_mode` |
| 16 | `IDC_BUTTON_SROOM_CHAT_WHISPER` (`0x13201011`) | chat tab | The only arm that passes its own code: it lights WHISPER, zeroes the 256-byte draft `+0xc0` and posts type `9`, the `DIALOG_WHISPER` peer picker; it leaves `+0x78` alone | `VERIFIED: tier3_live_room_whisper_tab_mounts_the_parked_sheet_from_boot + tier3_live_room_whisper_sheet_ok_needs_a_one_to_twenty_byte_nickname_from_boot (Tier 3)` |
| 17 | `IDC_TEXT_SROOM_NICKNAME` (`0x13400012`) | static text | Nickname readout on the identity panel | `OPEN: Tier 3 live-art text pin; seam room_user_panel_paints_character_values_into_staged_wells (Tier 0)` |
| 18 | `IDC_IMAGE_SROOM_AVATA` (`0x13700013`) | static art | Worn-figure slot | `OPEN: Tier 3 live-art figure pin; seam room_user_panel_paints_the_worn_figure_in_its_slot (Tier 0)` |
| 19 | `IDC_LIST_SROOM_CHAT` (`0x13800014`) | list | Chat rows inside the staged list rect, per-sender ink (user `0xdedede`, admin `0x71e6`) | `VERIFIED: live_room_chat_rows_ink_two_distinct_senders_in_the_staged_list_from_boot (Tier 3; two wire senders, exact inks on the staged rect) + room_chat_rows_paint_user_gray_and_admin_amber_ink (Tier 0)` |
| 20 | `IDC_EDIT_SROOM_CHAT` (`0x13300015`) | edit / key-path | Chat edit created and focused on entry (`0x48ef00`); one 2012 send per Enter (`#37`) | `VERIFIED: live_room_typed_draft_inks_the_staged_edit_rect_and_sends_one_2012_from_boot (Tier 3; boot→Room→four key edges→edit-rect ink→Enter→one 2012 body) + typing_on_the_room_scene_fills_the_room_chat_draft (Tier 0)` |
| 21 | `IDC_SCROLL_SROOM_CHAT` (`0x13021016`) | scrollbar | Chat-scroll composite, parent of `SET 0x00021000`: its two notify arms read the chat list `0x13800014` and step the row store (`FUN_00490690`/`FUN_004906f0`, files `0x90690`/`0x906f0`, handler-table slots 21/22 at `0x647bc4`; word `0x14` = up, `0x13` = down). The strip stages 18x18 up at (1,1), 18x18 down at (1,108), 18x89 track and 18x18 thumb, authored `"O2_SBS_VERT 7 100"` | `VERIFIED: tier3_live_room_chat_scroll_click_moves_the_staged_list_from_boot (Tier 3) + room_chat_arrow_press_steps_the_staged_list_viewport (Tier 0)` — settled in wave 64 (`room-live-guards-3b`) and wave 80-83 (`room-scrollrange`) |
| 22 | `IDC_BUTTON_SROOM_SCROLLUP` (`0x13200017`) | button (`SET` child) | Staged 18x18 top arrow, and the code never appears in the exe `.text`: the scrollbar control's press pump `FUN_0050e8d0` (VA `0x50e8d0`, file `0x10e8d0`) owns the rect and notifies the parent with word `0x14` for the negative step | `VERIFIED: tier3_live_room_chat_scroll_click_moves_the_staged_list_from_boot (Tier 3) + room_chat_arrow_press_steps_the_staged_list_viewport (Tier 0)` — settled in wave 64 (`room-live-guards-3b`) |
| 23 | `IDC_BUTTON_SROOM_SCROLLDOWN` (`0x13200018`) | button (`SET` child) | Staged 18x18 bottom arrow on the same route as ord 22: the pump notifies word `0x13` for the positive step | `VERIFIED: tier3_live_room_chat_scroll_click_moves_the_staged_list_from_boot (Tier 3) + room_chat_arrow_press_steps_the_staged_list_viewport (Tier 0)` — settled in wave 64 (`room-live-guards-3b`) |
| 24 | `IDC_BUTTON_SROOM_SCROLLBAR` (`0x13200019`) | button (`SET` child) | Staged 18x18 thumb (second child slot `+0x98`). The track pair `+0xa8` contains that rect, so the pump takes the track branch: capture word `+0xc4`, and the motion tick `FUN_0050e7c0` (VA `0x50e7c0`, file `0x10e7c0`) absolute-sets the thumb to the cursor's pixel, one pixel to one row | `VERIFIED: tier3_live_room_chat_scroll_track_press_maps_pixels_to_rows_from_boot (Tier 3) + room_chat_track_press_maps_pixels_to_rows (Tier 0)` — settled in wave 80-83 (`room-scrollrange`) |
| 25 | `IDC_BUTTON_SROOM_SCROLLRANGE` (`0x1320001A`) | button (`SET` child) | Staged 18x89 track pair (`+0xa8`): the same capture word and motion tick, with the cursor clamped into `+0xac`..`+0xb4`, so a press at the bottom saturates at `range - page` and a press at the top returns to row zero | `VERIFIED: tier3_live_room_chat_scroll_track_press_maps_pixels_to_rows_from_boot (Tier 3) + room_chat_track_press_maps_pixels_to_rows (Tier 0)` — settled in wave 80-83 (`room-scrollrange`) |
| 26 | `IDC_BUTTON_SROOM_EXBUTTON1` (`0x1301201B`) | row panel (`SET` parent) | Row 1: entry face enters Waiting, body highlights (`#56`); children clone per populated row (`#35`) | `VERIFIED: live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not (Tier 3; boot→row press→3002→3003→Waiting, refused row stages the pinned one-OK sheet with no 3002) + live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board / live_room_wire_2009_user_count_repaints_the_row_from_boot / live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot (Tier 3 wire repaints)` |
| 27 | `IDC_BUTTON_SROOM_EXBUTTON2` (`0x1301201C`) | row panel (`SET` parent) | Row 2: same entry-face/body split and clone rule | `VERIFIED: live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not (Tier 3; boot→row press→3002→3003→Waiting, refused row stages the pinned one-OK sheet with no 3002) + live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board / live_room_wire_2009_user_count_repaints_the_row_from_boot / live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot (Tier 3 wire repaints)` |
| 28 | `IDC_BUTTON_SROOM_EXBUTTON3` (`0x1301201D`) | row panel (`SET` parent) | Row 3: same entry-face/body split and clone rule | `VERIFIED: live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not (Tier 3; boot→row press→3002→3003→Waiting, refused row stages the pinned one-OK sheet with no 3002) + live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board / live_room_wire_2009_user_count_repaints_the_row_from_boot / live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot (Tier 3 wire repaints)` |
| 29 | `IDC_BUTTON_SROOM_EXBUTTON5` (`0x1301201E`) | row panel (`SET` parent) | Row 4 (authored `5`): same entry-face/body split and clone rule | `VERIFIED: live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not (Tier 3; boot→row press→3002→3003→Waiting, refused row stages the pinned one-OK sheet with no 3002) + live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board / live_room_wire_2009_user_count_repaints_the_row_from_boot / live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot (Tier 3 wire repaints)` |
| 30 | `IDC_BUTTON_SROOM_EXBUTTON4` (`0x1301201F`) | row panel (`SET` parent) | Row 5 (authored `4`): same entry-face/body split and clone rule | `VERIFIED: live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not (Tier 3; boot→row press→3002→3003→Waiting, refused row stages the pinned one-OK sheet with no 3002) + live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board / live_room_wire_2009_user_count_repaints_the_row_from_boot / live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot (Tier 3 wire repaints)` |
| 31 | `IDC_BUTTON_SROOM_EXBUTTON6` (`0x13012020`) | row panel (`SET` parent) | Row 6: same entry-face/body split and clone rule | `VERIFIED: live_room_row_press_joins_when_eligible_and_refuses_without_a_frame_when_not (Tier 3; boot→row press→3002→3003→Waiting, refused row stages the pinned one-OK sheet with no 3002) + live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board / live_room_wire_2009_user_count_repaints_the_row_from_boot / live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot (Tier 3 wire repaints)` |
| 32 | `IDC_TEXT_SROOM_ROOMNAME` (`0x13400021`) | static text (`SET` child) | Room title on a populated row | `VERIFIED: live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board (Tier 3; 2008 rewrite repaints the title on the board) + room_title_anchors_to_the_roomname_rect (Tier 0)` |
| 33 | `IDC_TEXT_SROOM_ROOM_USER` (`0x13400022`) | static text (`SET` child) | Seat count on a populated row | `VERIFIED: live_room_wire_2009_user_count_repaints_the_row_from_boot (Tier 3; 2009 occupancy repaint from the booted gateway) + room_rows_split_number_title_and_count_to_pinned_offsets (Tier 0)` |
| 34 | `IDC_TEXT_SROOM_MUSICTITLE` (`0x13400023`) | static text (`SET` child) | Music title on a populated row | `OPEN: Tier 3 live-art pin; seam room_details_anchor_to_bnd_rects (Tier 0)` |
| 35 | `IDC_TEXT_SROOM_MUSICTITLE2` (`0x13400024`) | static text (`SET` child) | Second music-title line | `OPEN: Tier 3 live-art pin; seam room_details_anchor_to_bnd_rects (Tier 0)` |
| 36 | `IDC_IMAGE_SROOM_NEWIMG` (`0x13500025`) | static icon (`SET` child) | New-music mark | `OPEN: Tier 3 live-art pin; seam room_icons_paint_their_frames_at_the_rect_origins (Tier 0)` |
| 37 | `IDC_IMAGE_SROOM_NOTHAVE` (`0x13500026`) | static icon (`SET` child) | No-song mark | `OPEN: Tier 3 live-art pin; seam room_icons_paint_their_frames_at_the_rect_origins (Tier 0)` |
| 38 | `IDC_IMAGE_SROOM_SPEED` (`0x13500027`) | static icon (`SET` child) | Speed badge | `OPEN: Tier 3 live-art pin; seam room_icons_paint_their_frames_at_the_rect_origins (Tier 0)` |
| 39 | `IDC_IMAGE_SROOM_MODE` (`0x13500028`) | static icon (`SET` child) | Mode badge | `OPEN: Tier 3 live-art pin; seam room_icons_paint_their_frames_at_the_rect_origins (Tier 0)` |
| 40 | `IDC_IMAGE_SROOM_OM` (`0x13500029`) | static icon (`SET` child) | OM badge | `OPEN: Tier 3 live-art pin; seam room_icons_paint_their_frames_at_the_rect_origins (Tier 0)` |
| 41 | `IDC_IMAGE_SROOM_LEVEL` (`0x1350002A`) | static icon (`SET` child) | Level-limit badge | `OPEN: Tier 3 live-art pin; seam room_icons_paint_their_frames_at_the_rect_origins (Tier 0)` |
| 42 | `IDC_TEXT_SROOM_LEVEL_RANGE` (`0x1340002B`) | static text (`SET` child) | Level range | `OPEN: Tier 3 live-art pin; seam room_details_anchor_to_bnd_rects (Tier 0)` |
| 43 | `IDC_IMAGE_SROOM_PASSWORD` (`0x1350002C`) | static icon (`SET` child) | Lock badge | `OPEN: Tier 3 live-art pin; seam unlocked_room_row_hides_the_padlock_but_locked_room_row_shows_it (Tier 0)` |
| 44 | `IDC_IMAGE_SROOM_STATE` (`0x1350002D`) | static icon (`SET` child) | Room state badge | `VERIFIED: live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot (Tier 3; 2020 state byte moves the row badge) + room_state_icon_frame_tracks_the_state_byte (Tier 0)` |
| 45 | `IDC_IMAGE_SROOM_ROOMNO1` (`0x1350002E`) | static digit (`SET` child) | Ones digit of room number | `OPEN: Tier 3 live-art pin; seam room_number_clones_paint_their_digit_frames_in_place (Tier 0)` |
| 46 | `IDC_IMAGE_SROOM_ROOMNO10` (`0x1350002F`) | static digit (`SET` child) | Tens digit of room number | `OPEN: Tier 3 live-art pin; seam room_number_clones_paint_their_digit_frames_in_place (Tier 0)` |
| 47 | `IDC_IMAGE_SROOM_ROOMNO100` (`0x13500030`) | static digit (`SET` child) | Hundreds digit of room number | `OPEN: Tier 3 live-art pin; seam room_number_clones_paint_their_digit_frames_in_place (Tier 0)` |
| 48 | `IDC_IMAGE_SROOM_SKILLPREMIUM` (`0x13500031`) | static icon (`SET` child) | Skill-premium badge | `VERIFIED: live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot (Tier 3; 2025 counted ids replace the row skill badges)` |
| 49 | `IDC_BUTTON_SROOM_FIRSTSTEP` (`0x13200032`) | nav-edge | Tutorial entry (static `S-PLAY-B3`, `#34`) | `OPEN: Tier 3 live click; seams staged_firststep_button_enters_the_tutorial_flow and only_the_pinned_firststep_dispatch_can_enter_the_tutorial (Tier 0)` |
| 50 | `IDC_IMAGE_SROOM_NEWMUSIC` (`0x13500033`) | static art | New-music flash | `OPEN: Tier 3 live-art pin; seam every_bound_entry_paints_at_its_placement_origin (Tier 0)` |
| 51 | `IDC_IMAGE_SROOM_GIFTALERT` (`0x13600034`) | static art | Gift alert (`SET`-coded image, no group in this block) | `OPEN: statics pin plus Tier 3 live-art frame` |
| 52 | `IDC_IMAGE_SROOM_GIFTALERT_ANI` (`0x13500035`) | static art | Gift alert animation | `OPEN: statics pin plus Tier 3 live-art frame` |
| 53 | `IDC_TEXT_SROOM_MYRANK` (`0x13400036`) | static text | Rank readout | `OPEN: statics pin plus Tier 3 live-art text pin` |
| 54 | `IDC_BUTTON_SROOM_MUSICSHOP` (`0x13200037`) | nav-edge | Enters Music Shop side (`#32`) | `OPEN: live click plus destination guard; seam staged_room_chrome_buttons_reach_their_side_views (Tier 0)` |
| 55 | `IDC_BUTTON_SROOM_MYCAPSULE` (`0x13200038`) | button | Web/promo or hidden chrome; label is not behavior (`#32`, `#169`) | `OPEN: REA click dispatch plus Tier 3 click; seam staged_room_control_without_a_target_records_a_labelled_noop (Tier 0)` |
| 56 | `IDC_BUTTON_SROOM_EVENT` (`0x13200039`) | button | Web/promo or hidden chrome | `OPEN: REA click dispatch plus Tier 3 click; seam staged_room_control_without_a_target_records_a_labelled_noop (Tier 0)` |
| 57 | `IDC_BUTTON_SROOM_MYBAND` (`0x1320003A`) | button | Exe hides on room setup; the Lanking route in `ROOM_CONTROLS` is held out of dispatch. Lanking surface is inert in 7.55: no Lanking state is installed and its sort/pager codes have no literal handler (`FUN_0055B230` only folds the 2028 reply rows; findings-lanking P3, `ev_*` therein) | `OPEN: REA visibility/unhide condition plus Tier 3 click; destination half answered as exe-inert` |
| 58 | `IDC_IMAGE_SROOM_NOTICE_TEXT` (`0x1350003B`) | static art | Notice line | `OPEN: statics pin plus Tier 3 live-art text pin` |
| 59 | `IDC_IMAGE_SROOM_PCROOMMARK` (`0x1350003C`) | static art | PC-room mark | `OPEN: statics pin plus Tier 3 live-art pin` |
| 60 | `IDC_BUTTON_SROOM_CONFERENCE` (`0x1320003D`) | button | Room switch maps the code to table entry 12 (file `0x90363`), which clears the word `0x67dfd4` and posts message type `0x14`; the pump's type-`0x14` case builds `CDConference`, whose writer resolves `0x85100001`/`0x85500002`/`0x85200003`. The press mounts the parked sheet and sends no wire | `VERIFIED: tier3_live_room_conference_press_mounts_the_sheet_and_its_close_closes_it_from_boot (Tier 3)` — settled in wave 80-83 (`unknown-handlers-3`) |
| 61 | `IDC_TEXT_SROOM_MYLEVEL` (`0x1340003E`) | static text | Level readout | `OPEN: statics pin plus Tier 3 live-art text pin` |
| 62 | `IDC_TEXT_SROOM_EXP` (`0x1340003F`) | static text | Experience readout | `OPEN: statics pin plus Tier 3 live-art text pin` |
| 63 | `IDC_TEXT_SROOM_WINLOSE` (`0x13400040`) | static text | Win/lose readout | `OPEN: statics pin plus Tier 3 live-art text pin` |
| 64 | `IDC_TEXT_SROOM_BONUSPOINT` (`0x13400041`) | static text | Bonus point readout | `OPEN: statics pin plus Tier 3 live-art text pin` |
| 65 | `IDC_TEXT_SROOM_NEXTUPEXP` (`0x13400042`) | static text | Next-up experience readout | `OPEN: statics pin plus Tier 3 live-art text pin` |
| 66 | `IDC_TEXT_SROOM_PENALTYCOUNT` (`0x13400043`) | static text | Penalty count readout | `OPEN: statics pin plus Tier 3 live-art text pin` |
| 67 | `IDC_TEXT_SROOM_PENALTYLEVEL` (`0x13400044`) | static text | Penalty level readout | `OPEN: statics pin plus Tier 3 live-art text pin` |
| 68 | `IDC_TEXT_SROOM_GUILD` (`0x13400045`) | static text | Guild readout | `OPEN: statics pin plus Tier 3 live-art text pin` |
| 69 | `IDC_TEXT_SROOM_DESC` (`0x13400046`) | static text | Description well | `VERIFIED: live_room_exit_closes_the_user_sheet_and_refreshes_gift_on_from_boot (Tier 3; before/after frame capture of the staged DESC well across exit and re-entry, gift-on URL refreshed; web content out of scope per #948) + room_user_panel_leaves_the_desc_well_empty_without_a_web_source (Tier 0)` |
| 70 | `IDC_IMAGE_SROOM_USERLIST_WEB` (`0x13500047`) | static art | Web user-list art | `OPEN: statics pin plus Tier 3 live-art pin` |
| 71 | `IDC_BUTTON_SROOM_MESSENGER` (`0x13200048`) | button | One-OK liveness sheet, no wire frame (wave-2 pin `w2-messenger-exe`, `#859`) | `VERIFIED: live_room_messenger_press_mounts_the_one_ok_liveness_sheet_from_boot (Tier 1 live input leg)` |
| 72 | `IDC_IMAGE_SROOM_MESSENGER_ALRAM` (`0x13500049`) | static art | Messenger alert icon at the messenger button rect | `OPEN: statics pin plus Tier 3 live-art pin` |
| 73 | `IDC_IMAGE_SROOM_MESSENGER_ALRAM1` (`0x1350004A`) | static art | Messenger alert popup | `OPEN: statics pin plus Tier 3 live-art pin` |
| 74 | `IDC_BUTTON_SROOM_WATINGVIEW` (`0x1320C04B`) | button | Web/promo or hidden chrome; the `0xC0` nibble rides in the low word | `OPEN: REA click dispatch plus Tier 3 click; seam staged_room_control_without_a_target_records_a_labelled_noop (Tier 0)` |

Input edges with no `.bnd` entry:

| Edge | Exe behavior pin | Status |
|---|---|---|
| Room `BACK`/Esc key path | No exe scene key handler routes Esc to back; ours-by-design after `#735` statics | `OPEN: live key leg; seam room_back_game (Tier 0)` |
| Edit focus plus Enter key path | One 2012 body per Enter (`#37`) | `VERIFIED: live_room_typed_draft_inks_the_staged_edit_rect_and_sends_one_2012_from_boot (Tier 3; four live key edges reach the draft, Enter posts one 2012 body)` |
| Pointer hover over Room chrome | Rest desaturated, hover frame 0, active frame 1 (`docs/hover.md`, `#33`) | `OPEN: Tier 1 off/on/off pixel trio; seam hovered_room_button_repaints_on_an_empty_room_list (Tier 0)` |

## Certifying-guard map

These guards currently certify a defect or a partial story. They do not
close their rows; each points at the OPEN row or the state section still to
be written (#920).

| Guard | What it asserts | Row it touches |
|---|---|---|
| `my_bag_press_closes_the_present_box_and_restores_the_bag_grid_from_boot` | MY BAG and PRESENT BOX round-trip the staged rows (Tier 1 support + Tier 3 `my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot`); the old guard certified the `#180` T6 bug | MyRoom ord 68/69 and gift/bag round-trip below |
| `item_shop_go_myroom_enters_myroom_without_an_exit_send` | Shop GO MYROOM enters MyRoom with no 5007 — `#178` T8; Tier 3 twin `live_shop_go_myroom_enters_myroom_without_an_exit_send` drives the same edge from boot | Shop GO MYROOM, row VERIFIED below; Room MYROOM entry edge ord 8 VERIFIED by `live_room_myroom_click_mounts_the_myroom_side_from_boot` (Tier 3) |
| `settled_solo_result_back_sends_4021_and_lands_in_waiting_after_4022` | `4021 → 4022 → Waiting` from a settled panel (Tier 2), corrected for `#294` T3 from the exe's state-5 install; `live_click_result_back_sends_4021_and_installs_waiting_from_boot` repeats it through the boot input path (Tier 3) | Result BACK, ord 4 VERIFIED below; the earlier Room capture is a mid-animation click and stays OPEN as capture attribution |

2026-11-25 playtest bugs (`#915`, now split as below) mapped onto census
rows:

| Bug | Class | Census row |
|---|---|---|
| `#290` T1 `[W]`/`[A]` toggle | C1 | ord 2 and ord 3 (`SHOW_ALLMODE`, `SHOW_NORMALMODE`), VERIFIED by `live_room_wa_tabs_toggle_the_selection_from_boot` (Tier 3); ord 4 shares the frame painter but has no live leg |
| `#314` T2 Options keys inert / hover blanks | C2 + C4/C3 | ord 10 (`SROOM_OPTION`) and ord 16 (`SPLANET_OPTION`) VERIFIED by both capture legs; Options key-tab rows VERIFIED by live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3), options_key_hover_preserves_rest_ink_with_distinct_off_on_off_frames (Tier 3), and options_key_tab_and_cell_clicks_keep_exe_dispatch_from_both_entries (Tier 3) |
| `#294` T3 Result BACK target | C2 | Result state section, ord 4 VERIFIED (Tier 2 + Tier 3); Room nav-edge pin stays OPEN |
| `#294` T4 Result background source | C6 | Result state section, ord 3 VERIFIED (Tier 3 data-varied paint guard) |
| `#180` T5 MyRoom STATUS dead | C1 + C10 (`MYROOM_APPLY_CODE` label) | MyRoom ord 51, VERIFIED by `live_click_on_the_baked_status_badge_opens_the_status_plate_from_boot` (Tier 3); face-flag writer/alternation OPEN |
| `#180` T6 MyRoom present-box tab one-way | C2 + C10 (exe3 `8515a7e5…` read backwards) | MyRoom ord 68/69 and round-trip edge, VERIFIED by `my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot` (Tier 3) |
| `#178` T7 Shop scrollbar/grid/tabs dead | C1 (our staging/hit-test) | Item Shop rows VERIFIED: `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); exe is active, not inert. Room ITEMSHOP edge ord 7 VERIFIED by `live_room_itemshop_click_mounts_the_shop_side_from_boot` (Tier 3) |
| `#178` T8 Shop GO MYROOM target | C2 (wrong target) | Item Shop GO MYROOM row VERIFIED: `live_shop_go_myroom_enters_myroom_without_an_exit_send` (Tier 3) + `item_shop_go_myroom_enters_myroom_without_an_exit_send` (Tier 0); exe oracle is state 4 = MyRoom, no 5007. Room MYROOM edge ord 8 VERIFIED by `live_room_myroom_click_mounts_the_myroom_side_from_boot` (Tier 3) |

The two patterns to avoid are already visible here: a labelled no-op guard
that records the press but pins no target (C1), and a guard that asserts the
packet or local state but not the exe-pinned destination (C2). Both stay
OPEN until a live chain reaches the asserted outcome.

## Planet

Source: the `BOUND "State_Planet.bnd"` block of the pinned
`ControlList_Interface.txt` (lines 785–806; 18 entries / 17 rects),
with rects and hover behavior pinned in `docs/planet.md` and
`docs/hover.md`. Ordinal is `(code & 0xFFF) - 1`.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_STATE_PLANET` (`0x19000000`) | container | Block self; the rect getter `FUN_00548640` (file `0x548640`) computes the ordinal as the unsigned `(code & 0xfff) - 1`, so the zero low word stores the all-zero rect; never placed, never hit-tested (`ev_a06221c3…`). | VERIFIED (exe inert, Tier 0 seam): `state_container_self_rows_take_no_rect_beside_their_sibling_buttons` reads the shipped `ControlList`, refuses the row while the emblem keeps its rect, and fails when `entry_takes_rect` accepts a zero low word (`MUTATION RED`, exit 101) |
| 0 | `IDC_BACK_SPLANET_1` (`0x19100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_SPLANET_HARD` (`0x19201002`) | tab / toggle | HARD emblem; opens the Channel dialog and records the hard difficulty pick (`docs/planet.md`). | VERIFIED: live_planet_emblem_clicks_from_boot_open_the_channel_dialog (Tier 3; staged emblem press/release -> dispatch -> Channel dialog with the right family pick) + planet_button_constructor_installs_ccbtnplanet_vftable_and_755_defaults (Tier 0, #1090) |
| 2 | `IDC_BUTTON_SPLANET_NORMAL` (`0x19201003`) | tab / toggle | NORMAL emblem; opens the Channel dialog and records the normal difficulty pick (`docs/planet.md`). | VERIFIED: live_planet_emblem_clicks_from_boot_open_the_channel_dialog (Tier 3; staged emblem press/release -> dispatch -> Channel dialog with the right family pick) + planet_button_constructor_installs_ccbtnplanet_vftable_and_755_defaults (Tier 0, #1090) |
| 3 | `IDC_BUTTON_SPLANET_EASY` (`0x19201004`) | tab / toggle | EASY emblem; opens the Channel dialog and records the easy difficulty pick (live-confirmed 2026-11-09, `~/scratch/planet-verify/`). | VERIFIED: live_planet_emblem_clicks_from_boot_open_the_channel_dialog (Tier 3; staged emblem press/release -> dispatch -> Channel dialog with the right family pick) + planet_button_constructor_installs_ccbtnplanet_vftable_and_755_defaults (Tier 0, #1090) |
| 4 | `IDC_BUTTON_SPLANET_FREE` (`0x19201005`) | tab / toggle | FREE tutorial emblem; exe disables it at construction (`FUN_0x48dd10` setter-0 at `0x8df51`, grey caption; `ev_fff728dd…`) and the shared click handler has no FREE backend (`FUN_0x48e280`, `ev_aede5251…`) — exe inert, parity (findings-c1c2 P4). | PARITY (exe inert): statics pin 2026-11-25; negative seam `planet_side_and_tutorial_clicks_land_nowhere` (Tier 0) matches the construction pin; residual OPEN: no re-enabler found, no runtime claim |
| 5 | `IDC_BUTTON_SPLANET_DRUM` (`0x19201006`) | tab / toggle | DRUM quest emblem; exe disables it at construction (`FUN_0x48dd10` setter-0 at `0x8df71`, grey caption; `ev_fff728dd…`) and the shared click handler has no DRUM backend (`FUN_0x48e280`, `ev_aede5251…`) — exe inert, parity (findings-c1c2 P4). | PARITY (exe inert): statics pin 2026-11-25; negative seam `planet_side_and_tutorial_clicks_land_nowhere` (Tier 0); residual OPEN: no re-enabler found, no runtime claim |
| 6 | `IDC_TEXT_SPLANET_HARD` (`0x19400007`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 7 | `IDC_TEXT_SPLANET_NORMAL` (`0x19400008`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 8 | `IDC_TEXT_SPLANET_EASY` (`0x19400009`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 9 | `IDC_TEXT_SPLANET_FREE` (`0x1940000A`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 10 | `IDC_TEXT_SPLANET_DRUM` (`0x1940000B`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 11 | `IDC_IMAGE_SPLANET_PROMOTION` (`0x1950000C`) | static art | Promo banner art; carousel index changes its frame (`docs/planet.md`). | OPEN: statics pin plus Tier 3 live-art pin |
| 12 | `IDC_BUTTON_SPLANET_PROMOTION_LEFT` (`0x1920000D`) | pager | Promo carousel LEFT: wrap-step back one banner on its pinned rect (promo #129). | OPEN: Tier 3 carousel-step leg; seam planet_promo_cells_answer_clicks_at_their_staged_rects (Tier 0) |
| 13 | `IDC_BUTTON_SPLANET_PROMOTION_RIGHT` (`0x1920000E`) | pager | Promo carousel RIGHT: wrap-step forward one banner on its pinned rect (promo #129). | OPEN: Tier 3 carousel-step leg; seam planet_promo_cells_answer_clicks_at_their_staged_rects (Tier 0) |
| 14 | `IDC_BUTTON_SPLANET_PROMOTION_PLAYSTOP` (`0x1920C00F`) | tab / toggle | Promo PLAYSTOP: toggles the 3000 ms rotation; rest face follows the spin flag (#711). | OPEN: qualified hold-face capture (#711 residual); seam promo_stop_click_swaps_the_playstop_face_both_ways (Tier 0) |
| 15 | `IDC_BUTTON_SPLANET_EXIT` (`0x19200010`) | button | Power disc: opens the quit-confirm sheet; OK quits, CANCEL closes the sheet. | VERIFIED: live_planet_options_and_exit_clicks_open_their_dialogs_from_boot (Tier 3; EXIT disc -> PlanetModal::QuitConfirm, Planet stays host, Escape dismisses) + planet_dialog_receives_board_messages_before_the_global_listener (Tier 0, #1091) |
| 16 | `IDC_BUTTON_SPLANET_OPTION` (`0x19200011`) | button | Gear disc: opens the Options dialog over Planet; Escape closes it (#18). | `VERIFIED: Planet gear entry plus live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3); Escape still closes` |

Input edges with no matching ControlList entry:

| Edge | Exe behavior pin | Status |
|---|---|---|
| Planet pointer hover over emblems / discs / promo cells | Lit emblems reveal their own plate band; gear/exit/promo arrows restore frame 0; PLAYSTOP alone swaps frames; QUEST/FREE/DRUM stay exe-static (`docs/hover.md`). | OPEN: dwell ≥2 s region-locked capture (#116); seam hovered_planet_action_tracks_pointer_motion (Tier 0) |
| Pointer release outside a pressed Planet control | Reverts to REST with no action; release-inside fires on UP (`docs/hover.md`, #115). | OPEN: one qualified release-outside capture then Tier 3 pointer leg |

## Channel

Source: the bare `BOUND` line in `STATE_CHANNEL` of the pinned
`ControlList_Interface.txt` (lines 12–74; 50 entries / 49 ordinal slots,
no `.bnd` stem — all rects miss to zero by the statics pin in
`docs/channel-fill.md`). Ordinal is `(code & 0xFFF) - 1`.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_STATE_CHANNEL` (`0x12000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_SCHANNEL_1` (`0x12100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_SCHANNEL_BACK` (`0x12200002`) | button | Returns to Planet; menu-edge Back is ours-by-design (no exe scene key handler), opcode unpinned (#38, `docs/back-navigation-735.md`). | OPEN: live click plus gateway opcode; seam channel_back_closes_to_the_planet_board (Tier 0) |
| 2 | `IDC_BUTTON_SCHANNEL_RANK` (`0x12200003`) | button | Ranking chrome; destination unpinned (no live entry in `docs/parity/channel.md`). | OPEN: REA click dispatch plus Tier 3 click; seam channel_click_maps_through_viewport (Tier 0) |
| 3 | `IDC_BUTTON_SCHANNEL_CONTESTRANK` (`0x12200004`) | button | Contest-ranking chrome; destination unpinned. | OPEN: REA click dispatch plus Tier 3 click; seam channel_click_maps_through_viewport (Tier 0) |
| 4 | `IDC_BUTTON_SCHANNEL_LEFT` (`0x12200005`) | pager | Scroll-column arrow steps the list viewport top; highlight untouched (#55). | VERIFIED: live_channel_dialog_row_x_and_scroll_clicks_answer_from_boot (Tier 3; down arrow repaints the row band, up arrow restores it byte-exact, six staged rows) + channel_hosted_dialog_receives_dispatch_before_the_global_listener (Tier 0, #1092) |
| 5 | `IDC_BUTTON_SCHANNEL_RIGHT` (`0x12200006`) | pager | Scroll-column arrow steps the viewport the other way; highlight untouched (#55). | VERIFIED: live_channel_dialog_row_x_and_scroll_clicks_answer_from_boot (Tier 3; same leg, viewport step and restore) + channel_hosted_dialog_receives_dispatch_before_the_global_listener (Tier 0, #1092) |
| 6 | `IDC_BUTTON_SCHANNEL_EXBUTTON1` (`0x12011007`) | row panel (SET parent) | Channel row 1: entry face enters Room, body only highlights (#56); SET children clone per populated row (#35). | VERIFIED: live_channel_dialog_row_x_and_scroll_clicks_answer_from_boot (Tier 3; the resident row's enter face enters Room) |
| 7 | `IDC_BUTTON_SCHANNEL_EXBUTTON2` (`0x12011008`) | row panel (SET parent) | Channel row 2: entry face enters Room, body only highlights (#56); SET children clone per populated row (#35). | OPEN: Tier 3 entry-face vs body click leg; seam face_click_enters_the_highlighted_channel (Tier 0) |
| 8 | `IDC_BUTTON_SCHANNEL_EXBUTTON3` (`0x12011009`) | row panel (SET parent) | Channel row 3: entry face enters Room, body only highlights (#56); SET children clone per populated row (#35). | OPEN: Tier 3 entry-face vs body click leg; seam face_click_enters_the_highlighted_channel (Tier 0) |
| 9 | `IDC_BUTTON_SCHANNEL_EXBUTTON4` (`0x1201100A`) | row panel (SET parent) | Channel row 4: entry face enters Room, body only highlights (#56); SET children clone per populated row (#35). | OPEN: Tier 3 entry-face vs body click leg; seam face_click_enters_the_highlighted_channel (Tier 0) |
| 10 | `IDC_BUTTON_SCHANNEL_EXBUTTON5` (`0x1201100B`) | row panel (SET parent) | Channel row 5: entry face enters Room, body only highlights (#56); SET children clone per populated row (#35). | OPEN: Tier 3 entry-face vs body click leg; seam face_click_enters_the_highlighted_channel (Tier 0) |
| 11 | `IDC_BUTTON_SCHANNEL_EXBUTTON6` (`0x1201100C`) | row panel (SET parent) | Channel row 6: entry face enters Room, body only highlights (#56); SET children clone per populated row (#35). | OPEN: Tier 3 entry-face vs body click leg; seam face_click_enters_the_highlighted_channel (Tier 0) |
| 12 | `IDC_BUTTON_SCHANNEL_EXBUTTON7` (`0x1201100D`) | row panel (SET parent) | Channel row 7: entry face enters Room, body only highlights (#56); SET children clone per populated row (#35). | OPEN: Tier 3 entry-face vs body click leg; seam face_click_enters_the_highlighted_channel (Tier 0) |
| 13 | `IDC_BUTTON_SCHANNEL_EXBUTTON8` (`0x1201100E`) | row panel (SET parent) | Channel row 8: entry face enters Room, body only highlights (#56); SET children clone per populated row (#35). | OPEN: Tier 3 entry-face vs body click leg; seam face_click_enters_the_highlighted_channel (Tier 0) |
| 14 | `IDC_BUTTON_SCHANNEL_EXBUTTON9` (`0x1201100F`) | row panel (SET parent) | Channel row 9: entry face enters Room, body only highlights (#56); SET children clone per populated row (#35). | OPEN: Tier 3 entry-face vs body click leg; seam face_click_enters_the_highlighted_channel (Tier 0) |
| 15 | `IDC_BUTTON_SCHANNEL_EXBUTTON10` (`0x12011010`) | row panel (SET parent) | Channel row 10: entry face enters Room, body only highlights (#56); SET children clone per populated row (#35). | OPEN: Tier 3 entry-face vs body click leg; seam face_click_enters_the_highlighted_channel (Tier 0) |
| 16 | `IDC_IMAGE_SCHANNEL_ANI` (`0x12500011`) | static art | SET child cloned per channel row; digits paint `channel_id + 1` (#28 proxy pin). | OPEN: statics pin plus Tier 3 live-art pin |
| 17 | `IDC_IMAGE_SCHANNEL_NUMBER1` (`0x12500012`) | static art | SET child cloned per channel row; digits paint `channel_id + 1` (#28 proxy pin). | OPEN: statics pin plus Tier 3 live-art pin |
| 18 | `IDC_IMAGE_SCHANNEL_NUMBER10` (`0x12500013`) | static art | SET child cloned per channel row; digits paint `channel_id + 1` (#28 proxy pin). | OPEN: statics pin plus Tier 3 live-art pin |
| 19 | `IDC_IMAGE_SCHANNEL_NUMBER100` (`0x12500014`) | static art | SET child cloned per channel row; digits paint `channel_id + 1` (#28 proxy pin). | OPEN: statics pin plus Tier 3 live-art pin |
| 20 | `IDC_IMAGE_SCHANNEL_IN1` (`0x12500015`) | static art | SET child cloned per channel row; digits paint `channel_id + 1` (#28 proxy pin). | OPEN: statics pin plus Tier 3 live-art pin |
| 21 | `IDC_IMAGE_SCHANNEL_IN10` (`0x12500016`) | static art | SET child cloned per channel row; digits paint `channel_id + 1` (#28 proxy pin). | OPEN: statics pin plus Tier 3 live-art pin |
| 22 | `IDC_IMAGE_SCHANNEL_IN100` (`0x12500017`) | static art | SET child cloned per channel row; digits paint `channel_id + 1` (#28 proxy pin). | OPEN: statics pin plus Tier 3 live-art pin |
| 23 | `IDC_IMAGE_SCHANNEL_WHOLE1` (`0x12500018`) | static art | SET child cloned per channel row; digits paint `channel_id + 1` (#28 proxy pin). | OPEN: statics pin plus Tier 3 live-art pin |
| 24 | `IDC_IMAGE_SCHANNEL_WHOLE10` (`0x12500019`) | static art | SET child cloned per channel row; digits paint `channel_id + 1` (#28 proxy pin). | OPEN: statics pin plus Tier 3 live-art pin |
| 25 | `IDC_IMAGE_SCHANNEL_WHOLE100` (`0x1250001A`) | static art | SET child cloned per channel row; digits paint `channel_id + 1` (#28 proxy pin). | OPEN: statics pin plus Tier 3 live-art pin |
| 26 | `IDC_BUTTON_SCHANNEL_CHOBO` (`0x1220001B`) | button | Beginner family filter; only the category index rule is statics-pinned (`an_out_of_range_channel_family_index_stages_no_category_record`). | OPEN: REA category dispatch plus Tier 3 filtered-row capture |
| 27 | `IDC_BUTTON_SCHANNEL_JUNGSU` (`0x1220001C`) | button | Intermediate family filter; family-to-channel join unpinned. | OPEN: REA category dispatch plus Tier 3 filtered-row capture |
| 28 | `IDC_BUTTON_SCHANNEL_GOSU` (`0x1220001D`) | button | Advanced family filter; family-to-channel join unpinned. | OPEN: REA category dispatch plus Tier 3 filtered-row capture |
| 29 | `IDC_TEXT_SCHANNEL_TITLE1` (`0x1240001E`) | static text | SET child title cell cloned per channel row; name half of #28 was refuted by the 7.55 capture. | OPEN: statics pin plus Tier 3 live-art text pin |
| 30 | `IDC_TEXT_SCHANNEL_TITLE2` (`0x1240001F`) | static text | SET child title cell cloned per channel row; name half of #28 was refuted by the 7.55 capture. | OPEN: statics pin plus Tier 3 live-art text pin |
| 31 | `IDC_TEXT_SCHANNEL_TITLE3` (`0x12400020`) | static text | SET child title cell cloned per channel row; name half of #28 was refuted by the 7.55 capture. | OPEN: statics pin plus Tier 3 live-art text pin |
| 32 | `IDC_TEXT_SCHANNEL_TITLE4` (`0x12400021`) | static text | SET child title cell cloned per channel row; name half of #28 was refuted by the 7.55 capture. | OPEN: statics pin plus Tier 3 live-art text pin |
| 33 | `IDC_TEXT_SCHANNEL_TITLE5` (`0x12400022`) | static text | SET child title cell cloned per channel row; name half of #28 was refuted by the 7.55 capture. | OPEN: statics pin plus Tier 3 live-art text pin |
| 34 | `IDC_TEXT_SCHANNEL_TITLE6` (`0x12400023`) | static text | SET child title cell cloned per channel row; name half of #28 was refuted by the 7.55 capture. | OPEN: statics pin plus Tier 3 live-art text pin |
| 35 | `IDC_TEXT_SCHANNEL_TITLE7` (`0x12400024`) | static text | SET child title cell cloned per channel row; name half of #28 was refuted by the 7.55 capture. | OPEN: statics pin plus Tier 3 live-art text pin |
| 36 | `IDC_TEXT_SCHANNEL_TITLE8` (`0x12400025`) | static text | SET child title cell cloned per channel row; name half of #28 was refuted by the 7.55 capture. | OPEN: statics pin plus Tier 3 live-art text pin |
| 37 | `IDC_TEXT_SCHANNEL_TITLE9` (`0x12400026`) | static text | SET child title cell cloned per channel row; name half of #28 was refuted by the 7.55 capture. | OPEN: statics pin plus Tier 3 live-art text pin |
| 38 | `IDC_TEXT_SCHANNEL_TITLE10` (`0x12400027`) | static text | SET child title cell cloned per channel row; name half of #28 was refuted by the 7.55 capture. | OPEN: statics pin plus Tier 3 live-art text pin |
| 39 | `IDC_IMAGE_SCHANNEL_COUNT1` (`0x12500028`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 40 | `IDC_IMAGE_SCHANNEL_COUNT2` (`0x12500029`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 41 | `IDC_IMAGE_SCHANNEL_COUNT3` (`0x1250002A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 42 | `IDC_IMAGE_SCHANNEL_COUNT4` (`0x1250002B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 43 | `IDC_IMAGE_SCHANNEL_COUNT5` (`0x1250002C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 44 | `IDC_IMAGE_SCHANNEL_COUNT6` (`0x1250002D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 45 | `IDC_IMAGE_SCHANNEL_COUNT7` (`0x1250002E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 46 | `IDC_IMAGE_SCHANNEL_COUNT8` (`0x1250002F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 47 | `IDC_IMAGE_SCHANNEL_COUNT9` (`0x12500030`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 48 | `IDC_IMAGE_SCHANNEL_COUNT10` (`0x12500031`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |

Input edges with no matching ControlList entry:

| Edge | Exe behavior pin | Status |
|---|---|---|
| Channel Up/Down key path | Rig-pinned no-op on populated lists (#189); no VK_UP/VK_DOWN compare in `.text`. | OPEN: confirm-key sweep leg; seam channel_arrow_keys_leave_list_top_and_highlight_untouched (Tier 0) |
| Channel Enter/Confirm key path | Enters the highlighted channel into Room; exe key code unpinned (`docs/parity/channel.md`). | OPEN: SendInput key leg; seam channel_confirm_enters_highlighted_channel (Tier 0) |
| Channel BACK / Esc key path | No exe scene key handler routes Esc to back; menu Back is ours-by-design (#735). | OPEN: live key leg plus gateway opcode; seam `room_back_game` (Tier 0) |
| Pointer hover over scrolled channel rows | Select bar tracks the hovered row through the scrolled viewport (#26/#33). | OPEN: off/on/off pixel trio; seam channel_hover_follows_the_scrolled_viewport (Tier 0) |

## Waiting

Source: the `BOUND "State_Waiting.bnd"` block of the pinned
`ControlList_Interface.txt` (lines 587–753; 117 entries / 116 rects),
with static refresh slots pinned in `docs/waiting-chrome.md` and
team/chat inputs in `docs/parity/waiting.md`. Ordinal is `(code & 0xFFF) - 1`.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_STATE_WAIT` (`0x16000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_SWAIT_1` (`0x16100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_SWAIT_BACK` (`0x16200002`) | button | BACK leaves Waiting for Room with the pinned ExitWaiting 3005 body (#734). | VERIFIED: live_click_waiting_back_sends_the_room_leave_from_boot (Tier 3) — boot → pointer → 3005 → Room |
| 2 | `IDC_BUTTON_SWAIT_MUSELECT` (`0x16200003`) | button | Song select: the router `FUN_004ac280` (VA `0x4ac280`, file `0xac280`) refuses for a solo local role (`0x77cd32 == 1`, one notice under the code), otherwise stops the song lamp on `0x16500070`, clears plate `0x16500074` and the checkout mode `+0x534`, and posts the scene-type-7 song dialog only when the room mode word `0x77ee86` is `2` (ranking latch `0x779964` adds the ranking helper and sound `0x22`); the seated-in-room arm `FUN_004b2540` (VA `0x4b2540`, file `0xb2540`; MUSELECT case file `0xb2622`) gates the same post on the master byte `0x77cd30`, so a non-master press only records `0xfd3`. Neither arm writes a socket | VERIFIED: tier3_live_waiting_muselect_opens_the_song_dialog_for_the_master_from_boot (Tier 3; boot → staged MUSELECT rect → type-7 dialog, gateway quiet) — settled in wave 55 (`waiting-live-guards-4`, d09627f9) |
| 3 | `IDC_BUTTON_SWAIT_TEAMA` (`0x16201004`) | tab / toggle | Team 1 button: SetRoomTeam 4004 then Ready 4008; one lit frame per press (#771-adjacent toggle rule). | OPEN: live team-click + wire leg; seam click_staged_team_button_queues_4004_then_4008 (Tier 0) |
| 4 | `IDC_BUTTON_SWAIT_TEAMB` (`0x16201005`) | tab / toggle | Team 2 button: SetRoomTeam 4004 then Ready 4008; one lit frame per press (#771-adjacent toggle rule). | VERIFIED: live_waiting_team_press_sends_4004_then_4008_from_boot (Tier 3; staged TEAMB press queues C2S 4004 then 4008 on the live socket) + click_staged_team_button_queues_4004_then_4008 (Tier 0, #992) |
| 5 | `IDC_BUTTON_SWAIT_TEAMC` (`0x16201006`) | tab / toggle | Team 3 button: SetRoomTeam 4004 then Ready 4008; one lit frame per press (#771-adjacent toggle rule). | OPEN: live team-click + wire leg; seam click_staged_team_button_queues_4004_then_4008 (Tier 0) |
| 6 | `IDC_BUTTON_SWAIT_TEAMD` (`0x16201007`) | tab / toggle | Team 4 button: SetRoomTeam 4004 then Ready 4008; one lit frame per press (#771-adjacent toggle rule). | OPEN: live team-click + wire leg; seam click_staged_team_button_queues_4004_then_4008 (Tier 0) |
| 7 | `IDC_BUTTON_SWAIT_TEAME` (`0x16201008`) | tab / toggle | Team 5 button: SetRoomTeam 4004 then Ready 4008; one lit frame per press (#771-adjacent toggle rule). | OPEN: live team-click + wire leg; seam click_staged_team_button_queues_4004_then_4008 (Tier 0) |
| 8 | `IDC_BUTTON_SWAIT_TEAMF` (`0x16201009`) | tab / toggle | Team 6 button: SetRoomTeam 4004 then Ready 4008; one lit frame per press (#771-adjacent toggle rule). | OPEN: live team-click + wire leg; seam click_staged_team_button_queues_4004_then_4008 (Tier 0) |
| 9 | `IDC_BUTTON_SWAIT_TEAMG` (`0x1620100A`) | tab / toggle | Team 7 button: SetRoomTeam 4004 then Ready 4008; one lit frame per press (#771-adjacent toggle rule). | OPEN: live team-click + wire leg; seam click_staged_team_button_queues_4004_then_4008 (Tier 0) |
| 10 | `IDC_BUTTON_SWAIT_TEAMH` (`0x1620100B`) | tab / toggle | Team 8 button: SetRoomTeam 4004 then Ready 4008; one lit frame per press (#771-adjacent toggle rule). | OPEN: live team-click + wire leg; seam click_staged_team_button_queues_4004_then_4008 (Tier 0) |
| 11 | `IDC_BUTTON_SWAIT_MAPLEFT` (`0x1620000C`) | pager | Cycles the room map backward; cycle entry from the room word. | OPEN: live click plus map-name frame leg |
| 12 | `IDC_BUTTON_SWAIT_MAPRIGHT` (`0x1620000D`) | pager | Cycles the room map forward; cycle entry from the room word. | OPEN: live click plus map-name frame leg |
| 13 | `IDC_BUTTON_SWAIT_CHAT_ALL` (`0x1620100E`) | tab / toggle | Outgoing room-chat mode; one lit tab, no feed filter or wire frame (`FUN_004b7c60`/`FUN_0048c810`). | VERIFIED: live_waiting_chat_tabs_keep_addressed_rows_and_send_with_the_selected_mode_from_boot (Tier 3) + chat_tabs_switch_the_outgoing_send_mode_without_clearing_received_rows (Tier 0) — boot → staged rect → 3011 room send, both 3012 rows kept |
| 14 | `IDC_BUTTON_SWAIT_CHAT_FRIEND` (`0x1620100F`) | tab / toggle | Distinct outgoing friend-chat mode; received rows stay visible. | VERIFIED (row retention, one lit tab, no wire): live_waiting_chat_tabs_keep_addressed_rows_and_send_with_the_selected_mode_from_boot (Tier 3). OPEN: exact `+0x298` value/addressee; next step: tapped FRIEND send body plus a stopped-state read of dialog `+0x298` |
| 15 | `IDC_BUTTON_SWAIT_CHAT_GUILD` (`0x16201010`) | tab / toggle | Distinct outgoing guild-chat mode; received rows stay visible. | VERIFIED (row retention, one lit tab, no wire): live_waiting_chat_tabs_keep_addressed_rows_and_send_with_the_selected_mode_from_boot (Tier 3). OPEN: exact `+0x298` value/addressee; next step: tapped GUILD send body plus a stopped-state read of dialog `+0x298` |
| 16 | `IDC_BUTTON_SWAIT_CHAT_WHISPER` (`0x16201011`) | tab / toggle | Outgoing whisper mode (exe `+0x298 == 3`): clears only the draft, posts the local nickname prompt, and sends 2017 to the staged target (`FUN_004b8d00`). | VERIFIED: live_waiting_chat_tabs_keep_addressed_rows_and_send_with_the_selected_mode_from_boot (Tier 3) + chat_tabs_switch_the_outgoing_send_mode_without_clearing_received_rows (Tier 0) — prompt target → 2017, both received rows kept |
| 17 | `IDC_BUTTON_SWAIT_START` (`0x16202012`) | button | Host START: readiness gate then StartGame 4010 into Loading. | VERIFIED: live_click_master_start_then_back_from_boot (Tier 3) — boot → staged rect → 4010 |
| 18 | `IDC_BUTTON_SWAIT_READY` (`0x16202013`) | button | Guest READY: Ready 4008 toggle, stays in Waiting. | VERIFIED: live_click_guest_ready_then_back_from_boot (Tier 3) — boot → staged rect → 4008 |
| 19 | `IDC_EDIT_SWAIT_CHAT` (`0x16300014`) | edit / key-path | Chat draft; one 3012 body per Enter (`docs/parity/waiting.md`). | OPEN: live Enter + wire leg; seam confirm_sends_the_draft_and_stays_waiting (Tier 0) |
| 20 | `IDC_IMAGE_SWAIT_FREEUSER` (`0x16500015`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 21 | `IDC_TEXT_SWAIT_ROOMNAME` (`0x16400016`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 22 | `IDC_TEXT_SWAIT_MUSICNAME` (`0x16400017`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 23 | `IDC_TEXT_SWAIT_MAPNAME` (`0x16400018`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 24 | `IDC_TEXT_SWAIT_INSTNAME` (`0x16400019`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 25 | `IDC_IMAGE_SWAIT_MAP` (`0x1650001A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 26 | `IDC_IMAGE_SWAIT_LEVEL` (`0x1650001B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 27 | `IDC_IMAGE_SWAIT_ALBUMMODE` (`0x1650001C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 28 | `IDC_IMAGE_SWAIT_COVERMUSIC` (`0x1650001D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 29 | `IDC_IMAGE_SWAIT_COVERLEFT` (`0x1650001E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 30 | `IDC_IMAGE_SWAIT_COVERRIGHT` (`0x1650001F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 31 | `IDC_BUTTON_SWAIT_TOPEFFECT` (`0x16201020`) | tab / toggle | TOP effect toggle: writes global `0x7789e0` to 0; exclusive paired frame (#771). | OPEN: paired toggle capture per note-effect layer (#771); seam waiting_top_buttons_sit_on_their_own_block_rects (Tier 0) |
| 32 | `IDC_BUTTON_SWAIT_BOTTOMEFFECT` (`0x16201021`) | tab / toggle | BOTTOM effect toggle: writes global `0x7789e0` to 1; exclusive paired frame (#771, default). | OPEN: paired toggle capture per note-effect layer (#771); seam waiting_top_buttons_sit_on_their_own_block_rects (Tier 0) |
| 33 | `IDC_BUTTON_SWAIT_EXTEND1` (`0x16015022`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 34 | `IDC_BUTTON_SWAIT_EXTEND2` (`0x16015023`) | row panel (SET parent) | Seat row 2: the dispatcher `FUN_004b81e0` (VA `0x4b81e0`, file `0xb81e0`) hands the code to `FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`), which accepts only codes above `0x16015021` and below `0x1601502a`, copies at most `0x14` name bytes, refuses an empty or self name and hands the target to the whisper composer; the second seat arm `FUN_004b8b90` (VA `0x4b8b90`, file `0xb8b90`) maps the code to a zero-based seat (`code - 0x16015022`, so 1 here), needs the master byte `0x77cd30` and an idle control lookup, and answers the local seat, a vacant row and a busy row with its own notices. No socket write | VERIFIED: tier3_live_waiting_extend2_whispers_the_second_seat_from_boot (Tier 3; boot → 3003 roster → staged EXTEND2 rect → whisper target at seat 1) — settled in wave 55 (`waiting-live-guards-4`, d09627f9) |
| 35 | `IDC_BUTTON_SWAIT_EXTEND3` (`0x16015024`) | row panel (SET parent) | Seat row 3: same two seat arms as ord 34 (range `0x16015022..0x16015029` in `FUN_004b7c60`, seat index and master byte in `FUN_004b8b90`); this code names seat 2 for a whisper and refuses the local seat, a vacant row and a self name. No socket write | VERIFIED: tier3_live_waiting_extend3_whispers_the_third_seat_from_boot (Tier 3; same boot leg, seat 2) — settled in wave 56 (`waiting-live-guards-5`) |
| 36 | `IDC_BUTTON_SWAIT_EXTEND4` (`0x16015025`) | row panel (SET parent) | Seat row 4: same two seat arms as ord 34; this code names seat 3 for a whisper with the same refusals and no socket write | VERIFIED: tier3_live_waiting_extend4_whispers_the_fourth_seat_from_boot (Tier 3; same boot leg, seat 3) — settled in wave 56 (`waiting-live-guards-5`) |
| 37 | `IDC_BUTTON_SWAIT_EXTEND5` (`0x16015026`) | row panel (SET parent) | Seat row 5: same two seat arms as ord 34; this code names seat 4 for a whisper with the same refusals and no socket write | VERIFIED: tier3_live_waiting_extend5_whispers_the_fifth_seat_from_boot (Tier 3; same boot leg, seat 4) — settled in wave 56 (`waiting-live-guards-5`) |
| 38 | `IDC_BUTTON_SWAIT_EXTEND6` (`0x16015027`) | row panel (SET parent) | Seat row 6: same two seat arms as ord 34; this code names seat 5 for a whisper with the same refusals and no socket write | VERIFIED: tier3_live_waiting_extend6_whispers_the_sixth_seat_from_boot (Tier 3; same boot leg, seat 5) — settled in wave 55 (`waiting-live-guards-4`, d09627f9) |
| 39 | `IDC_BUTTON_SWAIT_EXTEND7` (`0x16015028`) | row panel (SET parent) | Seat row 7: same two seat arms as ord 34; this code names seat 6 for a whisper with the same refusals and no socket write | VERIFIED: tier3_live_waiting_extend7_whispers_the_seventh_seat_from_boot (Tier 3; same boot leg, seat 6) — settled in wave 56 (`waiting-live-guards-5`) |
| 40 | `IDC_BUTTON_SWAIT_EXTEND8` (`0x16015029`) | row panel (SET parent) | Seat row 8: same two seat arms as ord 34, but the 3003 answer carries only seven seat records while the table spans eight (`FUN_0055cad0` reads exactly seven; the 3004 join `FUN_0055d420`, VA `0x55d420`, accepts any seat below 8 with no precondition), so this row names seat 7 only after a 3004 join fills it. No socket write | VERIFIED: tier3_live_waiting_extend8_whispers_the_eighth_seat_from_boot (Tier 3; boot → 3003 roster → one 3004 join at seat 7 → staged EXTEND8 rect) — settled in wave 65 (`waiting-live-guards-6b`, 9b803d8f) |
| 41 | `IDC_SCROLL_SWAIT_CHAT` (`0x1602102A`) | scrollbar | Chat scrollbar; behavior unpinned beyond its staged rect. | OPEN: REA scroll dispatch plus Tier 3 drag/click from boot |
| 42 | `IDC_LIST_SWAIT_CHAT` (`0x1680002B`) | list | List viewport at the paired rect; row input unpinned | VERIFIED: live_waiting_chat_team_and_master_emblem_stage_on_both_sides (Tier 3; two 3012 rows from the wire staged and painted on both boot roles, #992) |
| 43 | `IDC_IMAGE_SWAIT_READYWINDOW` (`0x1650002C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 44 | `IDC_TEXT_SWAIT_AVATARINFO` (`0x1640002D`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 45 | `IDC_IMAGE_SWAIT_AVATAR` (`0x1670002E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 46 | `IDC_IMAGE_SWIAT_BOSSMARK` (`0x1650002F`) | static art | Master emblem: wire creator flag selects the frame (#303); one own-slot write only. | VERIFIED: live_waiting_chat_team_and_master_emblem_stage_on_both_sides (Tier 3; the staged boss mark inks the wire-creator seat on both boot roles, #992) + live_room_3003_member_fields_stage_the_roster_and_readouts (Tier 3, staged wire master flag, #954) |
| 47 | `IDC_IMAGE_SWIAT_READYIMAGE` (`0x16500030`) | static art | Static figure/icon at the paired rect; frame source unpinned here | VERIFIED: live_4009_echo_lights_the_peer_ready_mark_from_boot (Tier 3; 4009 echo from the real connect boot lights the named seat's ready mark, pixel delta, #1009) |
| 48 | `IDC_IMAGE_SWAIT_WAITINGIMAGE` (`0x16500031`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 49 | `IDC_IMAGE_SWIAT_NOMUSIMAGE` (`0x16500032`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 50 | `IDC_IMAGE_SWIAT_NOGEMIMAGE` (`0x16500033`) | static art | Seat NoGem frame when the +0x217c byte is 2 (#771). | OPEN: two-client capture isolating the music-state byte (#771) |
| 51 | `IDC_IMAGE_SWIAT_PCROOMMARK` (`0x16500034`) | static art | Seat PC-room frame on a nonzero +0x212c word (#771). | `OPEN: two-client capture isolating the free-pass word (#771); staged free-pass word proven from a booted 3003 by live_room_3003_member_fields_stage_the_roster_and_readouts (Tier 3, #960)` |
| 52 | `IDC_IMAGE_SWIAT_DOWNLODING` (`0x16500035`) | static art | Seat DOWNLOADING badge when +0x217c == 4 (`docs/waiting-chrome.md`). | VERIFIED: live_4013_stages_the_peer_loaded_state_from_boot + live_4029_stages_counted_member_rows_from_boot (Tier 3; seat-badge pixel delta from the wire, #1011/#1012); the matched +0x217c A/B stays OPEN on #996 |
| 53 | `IDC_IMAGE_SWIAT_DOWNBAR` (`0x16500036`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 54 | `IDC_IMAGE_SWIAT_PLAYING` (`0x16500037`) | static art | Seat PLAYING frame when +0x2130 == 1 (#771). | VERIFIED: live_waiting_playing_state_from_3003_inks_the_seat_mark (Tier 3; peer playing_state=1 changes the staged seat cover pixels against an identical boot, #999) |
| 55 | `IDC_BUTTON_SWAIT_SCROLLUP` (`0x16200038`) | button | Composite child of the Waiting chat scrollbar at child slot `+0x78`: no dispatch arm in `.text`; the class press pump steps the slot `-1` line, scales that line by the `(track - thumb)/(range - page)` double and notifies the parent word `0x14`; one press moves `trunc(pixels per row)` rows | VERIFIED: tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot (Tier 3, staged arrow rect from boot steps the viewport and re-inks the list; `docs/parity/waiting-interaction-statics.md` § ninth wave) |
| 56 | `IDC_BUTTON_SWAIT_SCROLLDOWN` (`0x16200039`) | button | Composite child at slot `+0x88`, steps `+1` line and notifies the parent word `0x13`; same `trunc(pixels per row)` row delta | VERIFIED: tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot (Tier 3, same leg's DOWN half) |
| 57 | `IDC_BUTTON_SWAIT_SCROLLBAR` (`0x1620003A`) | button | **Thumb** face of the Waiting chat scrollbar (staged 18x18 at `(0,18)`, child slot `+0x98`): a press lands in the track pair and takes the capture word, the motion tick absolute-sets the thumb to the cursor's pixel, one pixel is one row | VERIFIED: tier3_live_waiting_chat_scroll_track_press_maps_pixels_to_rows_from_boot (Tier 3, bottom -> last page, top -> row zero, two pixels -> two rows) |
| 58 | `IDC_BUTTON_SWAIT_SCROLLRANGE` (`0x1620003B`) | button | **Track** pair of the Waiting chat scrollbar (staged 18x69, child slot `+0xa8`): the cursor is clamped into its `+0xac`..`+0xb4` span and the absolute set maps one track pixel to one row | VERIFIED: tier3_live_waiting_chat_scroll_track_press_maps_pixels_to_rows_from_boot (Tier 3) |
| 59 | `IDC_TEXT_SWAIT_CHAT` (`0x1640003C`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 60 | `IDC_IMAGE_SWAIT_COVERAVATAR1` (`0x1650003D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 61 | `IDC_IMAGE_SWAIT_COVERAVATAR2` (`0x1650003E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | `VERIFIED: live_room_team_ready_and_master_marks_paint_from_the_wire_seat (Tier 3; ready-dot ink at the staged COVERAVATAR2 rect from a wire seat, ready vs unready)` |
| 62 | `IDC_IMAGE_SWAIT_COVERAVATAR3` (`0x1650003F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 63 | `IDC_IMAGE_SWAIT_COVERAVATAR4` (`0x16500040`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 64 | `IDC_IMAGE_SWAIT_COVERAVATAR5` (`0x16500041`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 65 | `IDC_IMAGE_SWAIT_COVERAVATAR6` (`0x16500042`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 66 | `IDC_IMAGE_SWAIT_COVERAVATAR7` (`0x16500043`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 67 | `IDC_IMAGE_SWAIT_COVERAVATAR8` (`0x16500044`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 68 | `IDC_IMAGE_SWAIT_EFFECT_1` (`0x16500045`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 69 | `IDC_IMAGE_SWAIT_EFFECT_2` (`0x16500046`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 70 | `IDC_BUTTON_SWAIT_CHANGE_TITLE` (`0x16200047`) | button | Opens the change-title sheet; sends the pinned dialog message. | OPEN: live click plus dialog-frame leg; seam change_title_and_emotion_presses_record_pinned_dialog_messages (Tier 0) |
| 71 | `IDC_BUTTON_SWAIT_EMOTION` (`0x16200048`) | button | Opens the emotion-help sheet; sends the pinned dialog message. | OPEN: live click plus dialog-frame leg; seam change_title_and_emotion_presses_record_pinned_dialog_messages (Tier 0) |
| 72 | `IDC_IMAGE_SWAIT_CHCATEGORY` (`0x16500049`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 73 | `IDC_IMAGE_SWAIT_CHNUM_10` (`0x1650004A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 74 | `IDC_IMAGE_SWAIT_CHNUM_01` (`0x1650004B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 75 | `IDC_IMAGE_SWAIT_RMNUM_100` (`0x1650004C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 76 | `IDC_IMAGE_SWAIT_RMNUM_010` (`0x1650004D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 77 | `IDC_IMAGE_SWAIT_RMNUM_001` (`0x1650004E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 78 | `IDC_IMAGE_SWAIT_RANDMAP` (`0x1650004F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 79 | `IDC_BUTTON_SWAIT_1SKILLLEFT` (`0x16200050`) | pager | First skill ring back: the dispatcher `FUN_004b81e0` (VA `0x4b81e0`, file `0xb81e0`) calls `FUN_004bb760` (VA `0x4bb760`, file `0xbb760`) only while the control word `+0xda` and the readiness word `0x778a5c` are both zero. That arm decrements the selection word `+0x35c` and reloads `count - 1` when it goes negative; the count is the owned-vector `0x779610`/`0x779614` gap over the `0xc` stride. It then drives ring `0x16500058` and the three-digit caption `0x1640005e`, with the no-skill art when the chosen id is zero. No socket write | VERIFIED: tier3_live_waiting_first_skill_arrows_wrap_the_staged_ring_from_boot (Tier 3; staged owned vector → LEFT rect → ring and caption repaint) — settled in wave 50 (`waiting-live-guards-2`, 496dff1e) |
| 80 | `IDC_BUTTON_SWAIT_1SKILLRIGHT` (`0x16200051`) | pager | First skill ring forward: same arm and gate as ord 79; it increments `+0x35c` and resets to zero once the word reaches the count, then repaints ring `0x16500058` and caption `0x1640005e`. No socket write | VERIFIED: tier3_live_waiting_first_skill_arrows_wrap_the_staged_ring_from_boot (Tier 3; same leg's RIGHT half) — settled in wave 50 (`waiting-live-guards-2`, 496dff1e) |
| 81 | `IDC_BUTTON_SWAIT_2SKILLLEFT` (`0x16200052`) | pager | Second skill ring back: the dispatcher sends this pair to `FUN_004bbb30` (VA `0x4bbb30`, file `0xbbb30`) while `+0xda` is zero and without the readiness check. It decrements `+0x360` with the `count - 1` wrap over the `0x779620`/`0x779624` vector (stride `0xc`), then drives ring `0x16500059` and caption `0x1640005f`, rewriting the all-nines form and the zero-count blank. No socket write | VERIFIED: tier3_live_waiting_second_skill_arrows_wrap_the_staged_ring_from_boot (Tier 3; staged owned vector → both arrows → ring and caption repaint) — settled in wave 53 (`waiting-live-guards-3`, acf14605) |
| 82 | `IDC_BUTTON_SWAIT_2SKILLRIGHT` (`0x16200053`) | pager | Second skill ring forward: same arm; it increments `+0x360` and resets to zero at the count, then repaints ring `0x16500059` and caption `0x1640005f`. No socket write | VERIFIED: tier3_live_waiting_second_skill_arrows_wrap_the_staged_ring_from_boot (Tier 3; same leg's RIGHT half) — settled in wave 53 (`waiting-live-guards-3`, acf14605) |
| 83 | `IDC_BUTTON_SWAIT_3SKILLLEFT` (`0x16200054`) | pager | Third skill ring back: the dispatcher sends this pair to `FUN_004bbf20` (VA `0x4bbf20`, file `0xbbf20`) while `+0xda` is zero. It decrements `+0x364` with the `count - 1` wrap over the `0x779630`/`0x779634` vector, then drives ring `0x1650005a` and caption `0x16400060` under the same nines/blank rule. No socket write | VERIFIED: tier3_live_waiting_third_skill_arrows_wrap_the_staged_ring_from_boot (Tier 3; staged owned vector → both arrows → ring and caption repaint) — settled in wave 53 (`waiting-live-guards-3`, acf14605) |
| 84 | `IDC_BUTTON_SWAIT_3SKILLRIGHT` (`0x16200055`) | pager | Third skill ring forward: same arm; it increments `+0x364` and resets to zero at the count, then repaints ring `0x1650005a` and caption `0x16400060`. No socket write | VERIFIED: tier3_live_waiting_third_skill_arrows_wrap_the_staged_ring_from_boot (Tier 3; same leg's RIGHT half) — settled in wave 53 (`waiting-live-guards-3`, acf14605) |
| 85 | `IDC_BUTTON_SWAIT_MASTER_SKILLSEL` (`0x16202056`) | button | Master ring selector: `FUN_004b2540` (VA `0x4b2540`, file `0xb2540`) resolves this code; after two readiness lookups it indexes the first owned vector (`0x779610`/`0x779614`, stride `0xc`) with the word `+0x35c`, and when the record's first byte is `8`, the applied word `0x778a5c` is set and `+0xda` is zero it posts the super-manager notice at `0x649a58` and rests the frame word. The armed branch needs the master byte `0x77cd30`, counts the `+0x151`/`+0x152` vector and posts animation `0xfb7` (or the second notice at `0x649a18`). No socket write | VERIFIED: tier3_live_waiting_master_skillsel_posts_the_super_manager_notice_from_boot (Tier 3; staged kind-8 record plus the applied word inks the pinned `0x649a58` notice from boot). OPEN: the armed branch (`+0xda`, the `+0x544` vector and the `0xfb7` consumer) — settled in wave 65 (`waiting-live-guards-6b`, 9b803d8f) |
| 86 | `IDC_BUTTON_SWAIT_SKILLSEL` (`0x16202057`) | button | Guest ring selector: the same `FUN_004b2540` body under animation id `0xfd9`, with no master-byte test on the armed path, so any role reaches it. The kind-`8` notice branch is shared with ord 85. No socket write | VERIFIED: tier3_live_waiting_master_skillsel_posts_the_super_manager_notice_from_boot (Tier 3; the same guard's guest-half press reaches the same pinned notice). OPEN: the armed branch, as ord 85 — settled in wave 65 (`waiting-live-guards-6b`, 9b803d8f) |
| 87 | `IDC_IMAGE_SWAIT_1SKILL` (`0x16500058`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 88 | `IDC_IMAGE_SWAIT_2SKILL` (`0x16500059`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 89 | `IDC_IMAGE_SWAIT_3SKILL` (`0x1650005A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 90 | `IDC_IMAGE_SWAIT_COVERSKILLLEFT` (`0x1650005B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 91 | `IDC_IMAGE_SWAIT_COVERSKILLRIGHT` (`0x1650005C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 92 | `IDC_IMAGE_SWAIT_COVERSKILLSEL` (`0x1650005D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 93 | `IDC_TEXT_SWAIT_1SKILLCOUNT` (`0x1640005E`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 94 | `IDC_TEXT_SWAIT_2SKILLCOUNT` (`0x1640005F`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 95 | `IDC_TEXT_SWAIT_3SKILLCOUNT` (`0x16400060`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 96 | `IDC_IMAGE_SWAIT_SKILLSHOW` (`0x16500061`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 97 | `IDC_IMAGE_SWAIT_NOTICE_TEXT` (`0x16500062`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 98 | `IDC_IMAGE_SWAIT_NOTICEBOARD` (`0x16500063`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 99 | `IDC_BUTTON_SWAIT_SPEED_LEFT` (`0x16200064`) | pager | Speed down: `FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`) decrements the global speed word `0x779808` only while it is nonzero, mirrors it to `0x7789e9` and rebuilds the level caption word `0x768570` as `0x7789e7 * 0xc + 1 + speed` (`speed + 0x25` when the high nibble of `0x7789d8` is set), then refreshes the speed art. The arm ends there | VERIFIED: tier3_live_waiting_speed_left_mirrors_and_repaints_the_lower_step_from_boot (Tier 3; staged rect → mirrored room byte and repainted speed figure, wire quiet) — settled in wave 50 (`waiting-live-guards-2`, 496dff1e) |
| 100 | `IDC_BUTTON_SWAIT_SPEED_RIGHT` (`0x16200065`) | pager | Speed up: the same arm increments `0x779808` only while it is below `0xb` — the ceiling is ten steps above the floor — and repeats the mirror, caption rebuild and art refresh. No socket write | VERIFIED: tier3_live_waiting_speed_right_stays_at_the_eleven_ceiling_from_boot (Tier 3; eleven presses hold the ceiling, wire quiet) — settled in wave 50 (`waiting-live-guards-2`, 496dff1e) |
| 101 | `IDC_IMAGE_SWAIT_SPEED_NUM` (`0x16500066`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 102 | `IDC_IMAGE_SWAIT_WAITTEXTIMG` (`0x16500067`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 103 | `IDC_IMAGE_SWAIT_WAITIMG_ANI` (`0x16500068`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 104 | `IDC_TEXT_SWAIT_BPM` (`0x16400069`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 105 | `IDC_BUTTON_SWAIT_MESSENGER` (`0x1620006A`) | button | Messenger entry: `FUN_004c0690(0)` (VA `0x4c0690`, file `0xc0690`) stores `0` at `+0x50c` and turns both lamps `0x1650006b`/`0x1650006c` off; the Waiting arm then posts per the two words at `0x7684d8 + 8`/`+ 4` — id `0x15` when both are nonzero, the `0x647dc0` copy as type `2` under code `0x13200048` when `+8` is zero, else the `0x647e08` copy as type `1`. Neither branch reads or writes a socket | VERIFIED: tier3_live_waiting_messenger_clears_the_lit_lamps_from_boot (Tier 3; boot → lit lamps → staged MESSENGER rect → lamps cleared and the branch notice posted) — settled in wave 55 (`waiting-live-guards-4`, d09627f9) |
| 106 | `IDC_IMAGE_SWAIT_MESSENGER_ALRAM` (`0x1650006B`) | static art | Messenger alert lamp; fade/reset behavior pinned in `docs/live-path-reachability.md`. | OPEN: live alert-lamp leg; seam messenger_lamp_alert_fades_and_the_messenger_button_resets_it (Tier 0) |
| 107 | `IDC_IMAGE_SWAIT_MESSENGER_ALRAM1` (`0x1650006C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 108 | `IDC_TEXT_SWAIT_WINNERSCROE` (`0x1640006D`) | static text | Static readout at the paired rect; value source unpinned here | `VERIFIED: live_room_champion_streak_inks_the_wins_well_from_3003 (Tier 3; IDC_TEXT_SWAIT_WINNERSCROE pixels with and without a wire streak)` |
| 109 | `IDC_IMAGE_SWAIT_READYBUTTEONINACTIVE` (`0x1650006E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 110 | `IDC_IMAGE_SWAIT_SPEEDBUTTEONINACTIVE` (`0x1650006F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 111 | `IDC_IMAGE_SWAIT_MUSIC_SELECT_ARROW` (`0x16500070`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 112 | `IDC_IMAGE_SWAIT_NORMAL_MAP` (`0x16500071`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 113 | `IDC_IMAGE_SWAIT_P2P_MAP` (`0x16500072`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 114 | `IDC_IMAGE_MUSIC_SELECT_OTHERSHOW` (`0x16500073`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 115 | `IDC_IMAGE_SWAIT_MUSIC_SELECT_POPUP` (`0x16500074`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |

Input edges with no matching ControlList entry:

| Edge | Exe behavior pin | Status |
|---|---|---|
| Waiting chat Enter key path | One 3012 body per Enter; focus stays in the chat draft. | OPEN: live Enter + wire leg; seam confirm_sends_the_draft_and_stays_waiting (Tier 0) |
| Waiting Esc / menu Back | No exe scene key handler for the Room transition (#735); local BACK button carries 3005. | OPEN: live Esc key leg (#735); seam live_click_waiting_back_sends_the_room_leave_from_boot (Tier 3) covers the pointer leg only |

## Loading

Source: no `STATE_LOADING` declaration and no `BOUND` section exist in
the 1,979-line pinned `ControlList_Interface.txt` (all `STATE_*`
headers walked; the declarations are CHANNEL/ROOM/SHOP/MYROOM/WAITING/
RESULT/AVI/PLANET/MUSICSHOP/PLAYING/TUTORIAL/PAYMENT/PAYMENT2/LANKING/
DRUM_PLAYING/EXIT). **The whole state is OPEN**: next step = REA pin of
the `MusicLoading.ojs` overlay mount (bnd-audit 35) plus a Tier 3 live
gate capture; `docs/parity/loading-gate.md` holds the current spec story.
No ControlList row is invented here.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|

Input edges with no matching ControlList entry:

| Edge | Exe behavior pin | Status |
|---|---|---|
| Loading Confirm / gate hold | Confirm holds in Loading until select validation, staging, decrypt, decode and clock arm pass; failures latch (`docs/parity/loading-gate.md`). | OPEN: live Wine validation of the full chain (E2); seam loading_hand_session_holds_then_arms_and_hands_off (Tier 0) |
| Loading BACK / return to Waiting | Return edge named in `docs/parity/loading-gate.md`; no ControlList rect. | OPEN: live input + wire leg; seam loading_back_returns_to_waiting (Tier 0) |
| Loading song-title/artist caption | No runtime caption: the exe creates three gate fonts and never reads them (`docs/pins/misc-tail.md`); credits are baked cover ink. Owner ruling 2026-11-26 removed our stand-in line. | VERIFIED (negative): `loading_scene_paints_no_runtime_song_text`, `loading_cover_paints_full_bleed_with_no_overlay`, `loading_paints_no_staged_song_caption`, `loading_shot_staged_status_changes_no_pixel` |

## Playing

Source: `STATE_PLAYING 0x00` at line 1011 of the pinned
`ControlList_Interface.txt` has no braces and no `BOUND` section; the
1,979-line file declares no Playing controls. The 7.55 UI is in
`Playing1.opi` (`State_Playing.bnd`, 17 rects bound to EXIT…VOLUME;
`docs/parity/playing.md`), outside this ControlList. **The whole state
is OPEN**: next step = a dedicated Playing ControlList/bind census from
`Playing1.opi` plus a SendInput key-up sweep on the live highway. No
ControlList row is invented here.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|

Input edges with no matching ControlList entry:

| Edge | Exe behavior pin | Status |
|---|---|---|
| Seven-lane key-down (Option.ini KEY_1..7) | Scancode→lane poster `FUN_00544b50` → INPUT_STATE; key-down judges the head (polarity pin in `docs/gameplay.md`). | OPEN: REA dispatch pin per lane plus SendInput sweep; key-up dispatch still untraced |
| Seven-lane key-up | Second judge at `+0x864[lane]`; release rates the hold tail (Cool/Good gate at files `0x176c42`/`0x176d78`). | OPEN: SendInput key-up sweep plus REA arm completion; seam `song_clock_equivalence_replay_stays_inside_the_pinned_windows` (Tier 0) |
| EXIT control (Playing1.opi bound run) | Tally-strip EXIT art and rect staged; pressed destination unpinned in this ControlList. | OPEN: statics pin of the Playing1.opi block plus a live click leg |
| VOLUME readout (Playing1.opi bound run) | Staged volume readout; paint pinned in `docs/parity/playing.md`. | OPEN: statics pin plus Tier 3 live-art pin |

## Result

Source: the `BOUND "State_Result.bnd"` block of the pinned
`ControlList_Interface.txt` (lines 757–771; 8 entries / 7 rects);
digit cells stay GDI anchors, not rects (`docs/cresult-anchors.md`).
Ordinal is `(code & 0xFFF) - 1`.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_STATE_RESULT` (`0x17000000`) | container | Block self; same rect getter, same unsigned `- 1` wrap, so the zero low word stores the all-zero rect; never placed, never hit-tested (`ev_a06221c3…`). | VERIFIED (exe inert, Tier 0 seam): `state_container_self_rows_take_no_rect_beside_their_sibling_buttons` (`MUTATION RED`, exit 101) |
| 0 | `IDC_BACK_SRESULT_1` (`0x17100001`) | static art | Exe Result fill fetches `State_Result.ojs` unconditionally behind the verdict and rows (`ev_531d1ded…`, `ev_7b5ddc48…`); the staged body rides the real `STATE_RESULT` scene in the Tier 3 guard, but its own pixels are not sampled. | VERIFIED: live_result_fill_body_ink_is_sampled_in_a_settled_result_frame (Tier 3; expected RGB555 ink computed from the installed State_Result.ojs body, whole-page coverage >=100,000 matched pixels vs 25,005 for the no-fill control, #1080) |
| 1 | `IDC_IMAGE_SRESULT_RANKTAPFIELD` (`0x17600002`) | static art | Rank-table panel at the paired rect; row-0 rank digits are GDI anchors, not rects. | VERIFIED: live_result_paint_leg_inks_the_staged_panels_from_boot (Tier 3; staged panels sampled on the painted page from a real boot, #1073/#1074) |
| 2 | `IDC_IMAGE_SRESULT_RESULTTAPFIELD` (`0x17600003`) | static art | Score/judgement panel at the paired rect; digit anchors are exe-pinned GDI (`docs/cresult-anchors.md`). | VERIFIED: live_result_paint_leg_inks_the_staged_panels_from_boot (Tier 3; same leg, #1073/#1074) |
| 3 | `IDC_IMAGE_SRESULT_RESULTTAP` (`0x17500004`) | static art | Exe left-tab selector mounts `Result_EachResult.ojs`; no chart JPEG in the Result path (`ev_30a0db95…`, `ev_60cf3595…`). `result_music_pane_uses_staged_opi_not_the_walked_ojn_cover` walks two different OJN covers and asserts identical staged-pane ink. | VERIFIED: Tier 3 data-varied paint guard (`result_music_pane_uses_staged_opi_not_the_walked_ojn_cover`) + Tier 3 boot leg (`live_click_result_back_sends_4021_and_installs_waiting_from_boot`) |
| 4 | `IDC_BUTTON_SRESULT_BACK` (`0x17200005`) | button | Exe posts empty 4021 and the scripted 4022 installs state id 5 = Waiting, not room state id 3 (`ev_70fafb64…`, `ev_d6a8ea7f…`). `settled_solo_result_back_sends_4021_and_lands_in_waiting_after_4022` pins the wire pair and target (Tier 2); boot leg repeats it (Tier 3). | VERIFIED: Tier 2 + Tier 3 guards above; the earlier Room frame was a mid-animation click — a settled exe wire+frame capture with timestamps stays OPEN as attribution evidence |
| 5 | `IDC_BUTTON_SRESULT_RETRY` (`0x17202006`) | button | RETRY hands back to Waiting and posts empty StartGame 4010 (#88). | OPEN: live retry click + 4010 leg; seam staged_retry_click_returns_to_waiting (Tier 0) |
| 6 | `IDC_IMAGE_SRESULT_RANKINGFIELD` (`0x17500007`) | static art | Win/lose banner frame selected by the result rule (`docs/result-variants.md`). | VERIFIED: result_computed_badge_resolves_the_staged_control_and_inks_the_cursor_position (Tier 0; the staged control at (395,531,79,41) inks the computed frame, #1076) + live_result_paint_leg_inks_the_staged_panels_from_boot (Tier 3) |

Input edges with no matching ControlList entry:

| Edge | Exe behavior pin | Status |
|---|---|---|
| Result Confirm / Back key mirror | Confirm still mirrors RETRY; Back is an ours-by-design local Room shortcut (#294 T3), not the exe button's Waiting target. | OPEN: exe keyboard-Back pin or owner decision to align it with the button; seam result_keys_mirror_the_staged_buttons (Tier 0) |
| Event-ticket web call on solo Result entry | HTTP GET to `ticket_add.php?USER_INDEX_ID=…` (file `0x24a2d0`); not a gateway frame. | OPEN: live request-line capture and value-source pin |

## MyRoom

Source: the `BOUND "State_Myroom.bnd"` block of the pinned
`ControlList_Interface.txt` (lines 436–583; **117 raw IDC entries =
112 live + 5 commented-out MY BAG scroll-bar tokens** / 111 rects),
with panel-face and STATUS flip pins in `docs/myroom.md`. Ordinal is
`(code & 0xFFF) - 1`. The five commented tokens are enumerated below.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_STATE_MYROOM` (`0x15000000`) | container | Block self; zero middle byte so the state-open stager `FUN_0048a060` never builds it (`AND EDX,0xff0000`, VA `0x48a134`), and its zero low word takes the all-zero rect from `FUN_00548640` | VERIFIED · DEAD: tier-0 guard `state_container_self_rows_take_no_rect_beside_their_sibling_buttons` (`ev_76548028…`, `ev_eb6aa234…`); no input row |
| 0 | `IDC_BACK_SMYROOM_1` (`0x15100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_SMYROOM_BACK` (`0x15200002`) | button | Returns to the lobby side; #178 T8 disputes side-destination pins generally. | OPEN: live Back + destination leg; seam item_shop_go_myroom_leaves_without_an_exit_send (Tier 0) |
| 2 | `IDC_BUTTON_SMYROOM_GOSHOP` (`0x15200003`) | button | Goes to Item Shop side; exe arm does exactly one `ChangeState(3)` with no send and no category/context (`FUN_0x4a3ee0` arm at `0xa4082`, `ev_a91d2baf…`/`ev_f44df913…`) — parity (findings-c1c2 P3); replaces the P0 note in `docs/myroom.md`. | PARITY: statics pin 2026-11-25 + seam `myroom_back_sends_one_empty_5007_and_goshop_sends_nothing` (Tier 0); OPEN: Tier 3 click/destination leg `live_myroom_goshop_click_mounts_shop_with_no_frame` (named next step) |
| 3 | `IDC_BUTTON_SMYROOM_ITEMSELL` (`0x15200004`) | button | Vacates the worn slot locally; send shape OPEN (#532). | OPEN: REA vacate opcode trace plus Tier 3 click (#532) |
| 4 | `IDC_BUTTON_SMYROOM_INSTRUMENT` (`0x15200005`) | button | Equip-slot selector; 5004 slot derivation is exe-pinned, slot-selection semantics stay OPEN (#530). | OPEN: rig slot-filter capture (#530) + live equip leg; seam myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal (Tier 0) |
| 5 | `IDC_BUTTON_SMYROOM_HAIR` (`0x15200006`) | button | Equip-slot selector; 5004 slot derivation is exe-pinned, slot-selection semantics stay OPEN (#530). | OPEN: rig slot-filter capture (#530) + live equip leg; seam myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal (Tier 0) |
| 6 | `IDC_BUTTON_SMYROOM_ARTICLE` (`0x15200007`) | button | Equip-slot selector; 5004 slot derivation is exe-pinned, slot-selection semantics stay OPEN (#530). | OPEN: rig slot-filter capture (#530) + live equip leg; seam myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal (Tier 0) |
| 7 | `IDC_BUTTON_SMYROOM_GLOVES` (`0x15200008`) | button | Equip-slot selector; 5004 slot derivation is exe-pinned, slot-selection semantics stay OPEN (#530). | OPEN: rig slot-filter capture (#530) + live equip leg; seam myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal (Tier 0) |
| 8 | `IDC_BUTTON_SMYROOM_NECKLACE` (`0x15200009`) | button | Equip-slot selector; 5004 slot derivation is exe-pinned, slot-selection semantics stay OPEN (#530). | OPEN: rig slot-filter capture (#530) + live equip leg; seam myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal (Tier 0) |
| 9 | `IDC_BUTTON_SMYROOM_JACKET` (`0x1520000A`) | button | Equip-slot selector; 5004 slot derivation is exe-pinned, slot-selection semantics stay OPEN (#530). | OPEN: rig slot-filter capture (#530) + live equip leg; seam myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal (Tier 0) |
| 10 | `IDC_BUTTON_SMYROOM_PANTS` (`0x1520000B`) | button | Equip-slot selector; 5004 slot derivation is exe-pinned, slot-selection semantics stay OPEN (#530). | OPEN: rig slot-filter capture (#530) + live equip leg; seam myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal (Tier 0) |
| 11 | `IDC_BUTTON_SMYROOM_GLASSES` (`0x1520000C`) | button | Equip-slot selector; 5004 slot derivation is exe-pinned, slot-selection semantics stay OPEN (#530). | OPEN: rig slot-filter capture (#530) + live equip leg; seam myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal (Tier 0) |
| 12 | `IDC_BUTTON_SMYROOM_EARRING` (`0x1520000D`) | button | Equip-slot selector; 5004 slot derivation is exe-pinned, slot-selection semantics stay OPEN (#530). | OPEN: rig slot-filter capture (#530) + live equip leg; seam myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal (Tier 0) |
| 13 | `IDC_BUTTON_SMYROOM_CLOTHINGART` (`0x1520000E`) | button | Equip-slot selector; 5004 slot derivation is exe-pinned, slot-selection semantics stay OPEN (#530). | OPEN: rig slot-filter capture (#530) + live equip leg; seam myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal (Tier 0) |
| 14 | `IDC_BUTTON_SMYROOM_SHOES` (`0x1520000F`) | button | Equip-slot selector; 5004 slot derivation is exe-pinned, slot-selection semantics stay OPEN (#530). | OPEN: rig slot-filter capture (#530) + live equip leg; seam myroom_record_slot_byte_selects_the_well_not_the_equipment_ordinal (Tier 0) |
| 15 | `IDC_TEXT_SMYROOM_O2MONEY` (`0x15400010`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 16 | `IDC_TEXT_SMYROOM_CHARGEMONEY` (`0x15400011`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 17 | `IDC_IMAGE_SMYROOM_AVATAR` (`0x15700012`) | static art | Worn figure; body 30 + face 35/36 when no body item is worn (#243). | OPEN: statics pin plus Tier 3 live-art pin |
| 18 | `IDC_IMAGE_SMYROOM_INSTRUMENT` (`0x15600013`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 19 | `IDC_IMAGE_SMYROOM_HAIR` (`0x15600014`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 20 | `IDC_IMAGE_SMYROOM_ARTICLE` (`0x15600015`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 21 | `IDC_IMAGE_SMYROOM_GLOVES` (`0x15600016`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 22 | `IDC_IMAGE_SMYROOM_NECKLACE` (`0x15600017`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 23 | `IDC_IMAGE_SMYROOM_JACKET` (`0x15600018`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 24 | `IDC_IMAGE_SMYROOM_PANTS` (`0x15600019`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 25 | `IDC_IMAGE_SMYROOM_GLASSES` (`0x1560001A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 26 | `IDC_IMAGE_SMYROOM_EARRING` (`0x1560001B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 27 | `IDC_IMAGE_SMYROOM_CLOTHINGART` (`0x1560001C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 28 | `IDC_IMAGE_SMYROOM_SHOES` (`0x1560001D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 29 | `IDC_IMAGE_SMYROOM_WING` (`0x1560001E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 30 | `IDC_IMAGE_SMYROOM_INSTARTICLE` (`0x1560001F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 31 | `IDC_IMAGE_SMYROOM_PET` (`0x15600020`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 32 | `IDC_IMAGE_SMYROOM_ARTICLE_F` (`0x15600021`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 33 | `IDC_IMAGE_SMYROOM_CUSTUME` (`0x15600022`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 34 | `IDC_IMAGE_SMYROOM_MYBAGITEM1` (`0x15600023`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 35 | `IDC_IMAGE_SMYROOM_MYBAGITEM2` (`0x15600024`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 36 | `IDC_IMAGE_SMYROOM_MYBAGITEM3` (`0x15600025`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 37 | `IDC_IMAGE_SMYROOM_MYBAGITEM4` (`0x15600026`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 38 | `IDC_IMAGE_SMYROOM_MYBAGITEM5` (`0x15600027`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 39 | `IDC_IMAGE_SMYROOM_MYBAGITEM6` (`0x15600028`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 40 | `IDC_IMAGE_SMYROOM_MYBAGITEM7` (`0x15600029`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 41 | `IDC_IMAGE_SMYROOM_MYBAGITEM8` (`0x1560002A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 42 | `IDC_IMAGE_SMYROOM_MYBAGITEM9` (`0x1560002B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 43 | `IDC_IMAGE_SMYROOM_MYBAGITEM10` (`0x1560002C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 44 | `IDC_BUTTON_SMYROOM_BAGLEFT` (`0x1520002D`) | pager | Pages the owned-inventory face back; ten cells per page. | OPEN: live bag-page leg; seam myroom_hand_session_walks_slots_bag_and_gifts (Tier 0) |
| 45 | `IDC_BUTTON_SMYROOM_BAGRIGHT` (`0x1520002E`) | pager | Pages the owned-inventory face forward; ten cells per page. | OPEN: live bag-page leg; seam myroom_hand_session_walks_slots_bag_and_gifts (Tier 0) |
| 46 | `IDC_IMAGE_SMYROOM_LPAGECNT_10` (`0x1550002F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 47 | `IDC_IMAGE_SMYROOM_LPAGECNT_1` (`0x15500030`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 48 | `IDC_IMAGE_SMYROOM_RPAGECNT_10` (`0x15500031`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 49 | `IDC_IMAGE_SMYROOM_RPAGECNT_1` (`0x15500032`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 50 | `IDC_IMAGE_SMYROOM_MYBAGSELECT` (`0x15500033`) | static art | Selection frame on the bag face; exe pins no ink at this rect (#369). | OPEN: statics pin plus Tier 3 live-art pin |
| 51 | `IDC_BUTTON_SMYROOM_INVENTORY` (`0x15203034`) | button | At (177,318) flips the panel face: baked STATUS label ↔ Inventory button + status plate (#369, #180 T5); exe dispatcher case `0xa3ee0` (EV `ev_a91d2baf…96d6030`) writes the face word, no wire. Our equip-apply moved to the ours-by-design `0x15203035`. | VERIFIED: `live_click_on_the_baked_status_badge_opens_the_status_plate_from_boot` (Tier 3) + `status_badge_press_toggles_the_status_plate_and_inventory_body` (Tier 1); OPEN: face-flag writer/alternation — next step, two-click capture plus a watch on writes to control `+0x60` |
| 52 | `IDC_IMAGE_SMYROOM_SLOTCOVER` (`0x15500035`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 53 | `IDC_IMAGE_SMYROOM_USERINFO` (`0x15500036`) | static art | Status plate on the toggled face; default face keeps the baked STATUS label (#369). | OPEN: statics pin plus Tier 3 live-art pin |
| 54 | `IDC_TEXT_SMYROOM_NICKNAME` (`0x15400037`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 55 | `IDC_TEXT_SMYROOM_LEVEL` (`0x15400038`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 56 | `IDC_TEXT_SMYROOM_BONUSPOINT` (`0x15400039`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 57 | `IDC_TEXT_SMYROOM_EXP` (`0x1540003A`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 58 | `IDC_TEXT_SMYROOM_NEXTUPEXP` (`0x1540003B`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 59 | `IDC_TEXT_SMYROOM_WINRATION` (`0x1540003C`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 60 | `IDC_TEXT_SMYROOM_RANK` (`0x1540003D`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 61 | `IDC_TEXT_SMYROOM_GUILD` (`0x1540003E`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 62 | `IDC_TEXT_SMYROOM_MGAME_MONEY` (`0x1540003F`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 63 | `IDC_TEXT_SMYROOM_O2JAM_MONEY` (`0x15400040`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 64 | `IDC_TEXT_SMYROOM_FREEINFO1` (`0x15400041`) | static text | Static readout at the paired rect; value source unpinned here | VERIFIED: free_pass_5026_result_inks_the_staged_freeinfo_lines (Tier 2 scripted-gateway; the staged pass word selects the pinned FREEINFO lines, result 0 vs -0x5e, #981) |
| 65 | `IDC_TEXT_SMYROOM_FREEINFO2` (`0x15400042`) | static text | Static readout at the paired rect; value source unpinned here | VERIFIED: free_pass_5026_result_inks_the_staged_freeinfo_lines (Tier 2 scripted-gateway; the staged pass word selects the pinned FREEINFO lines, result 0 vs -0x5e, #981) |
| 66 | `IDC_TEXT_SMYROOM_FREEINFO3` (`0x15400043`) | static text | Static readout at the paired rect; value source unpinned here | VERIFIED: free_pass_5026_result_inks_the_staged_freeinfo_lines (Tier 2 scripted-gateway; the staged pass word selects the pinned FREEINFO lines, result 0 vs -0x5e, #981) |
| 67 | `IDC_TEXT_SMYROOM_FREEINFO4` (`0x15400044`) | static text | Static readout at the paired rect; value source unpinned here | VERIFIED: free_pass_5026_result_inks_the_staged_freeinfo_lines (Tier 2 scripted-gateway; the staged pass word selects the pinned FREEINFO lines, result 0 vs -0x5e, #981) |
| 68 | `IDC_IMAGE_SMYROOM_MYBAG_POS` (`0x15600045`) | static art | MY BAG tab: exe writes tab word `0x779924 = 0` (file `0xa3ee0`, EV `ev_a91d2baf…96d6030`), restoring bag rows and badge frame 1; no wire | VERIFIED: `my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot` (Tier 3); art frame source stays OPEN |
| 69 | `IDC_IMAGE_SMYROOM_GIFTBOX_POS` (`0x15600046`) | static art | PRESENT BOX tab: exe writes tab word 1, hides bag rows and shows gift controls; no wire | VERIFIED: `my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot` (Tier 3); art frame source stays OPEN |
| 70 | `IDC_IMAGE_SMYROOM_GIFTBOX_BACK` (`0x15500047`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 71 | `IDC_BUTTON_SMYROOM_GIFT_LEFT` (`0x15200048`) | pager | Pages the gift box back; count caption comes from the 5017/5018 reply. | OPEN: live gift-page leg; seam myroom_hand_session_walks_slots_bag_and_gifts (Tier 0) |
| 72 | `IDC_BUTTON_SMYROOM_GIFT_RIGHT` (`0x15200049`) | pager | Pages the gift box forward; count caption from the wire. | OPEN: live gift-page leg; seam myroom_hand_session_walks_slots_bag_and_gifts (Tier 0) |
| 73 | `IDC_BUTTON_SMYROOM_GIFTBOX_EX1` (`0x1501C04A`) | row panel (SET parent) | Gift cell 1; gift-row chrome hidden on the empty MY BAG face (#878). | VERIFIED: gift_list_5018_zero_flag_rows_stage_the_present_box (Tier 2; the 5018 rows stage into the present box) + my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot (Tier 3, #979) |
| 74 | `IDC_BUTTON_SMYROOM_GIFTBOX_EX2` (`0x1501C04B`) | row panel (SET parent) | Gift cell 2; gift-row chrome hidden on the empty MY BAG face (#878). | VERIFIED: gift_list_5018_zero_flag_rows_stage_the_present_box (Tier 2; the 5018 rows stage into the present box) + my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot (Tier 3, #979) |
| 75 | `IDC_BUTTON_SMYROOM_GIFTBOX_EX3` (`0x1501C04C`) | row panel (SET parent) | Gift cell 3; gift-row chrome hidden on the empty MY BAG face (#878). | VERIFIED: gift_list_5018_zero_flag_rows_stage_the_present_box (Tier 2; the 5018 rows stage into the present box) + my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot (Tier 3, #979) |
| 76 | `IDC_BUTTON_SMYROOM_GIFTBOX_EX4` (`0x1501C04D`) | row panel (SET parent) | Gift cell 4; gift-row chrome hidden on the empty MY BAG face (#878). | VERIFIED: gift_list_5018_zero_flag_rows_stage_the_present_box (Tier 2; the 5018 rows stage into the present box) + my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot (Tier 3, #979) |
| 77 | `IDC_BUTTON_SMYROOM_GIFTBOX_EX5` (`0x1501C04E`) | row panel (SET parent) | Gift cell 5; gift-row chrome hidden on the empty MY BAG face (#878). | VERIFIED: gift_list_5018_zero_flag_rows_stage_the_present_box (Tier 2; the 5018 rows stage into the present box) + my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot (Tier 3, #979) |
| 78 | `IDC_TEXT_GIFT_NUM` (`0x1540004F`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 79 | `IDC_IMAGE_GIFT_TYPE` (`0x15500050`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 80 | `IDC_TEXT_GIFT_ITEMNAME` (`0x15400051`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 81 | `IDC_TEXT_GIFT_SENDER` (`0x15400052`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 82 | `IDC_IMAGE_GIFT_MOVE` (`0x15500053`) | static art | ClaimGift 5023 on the picked gift row; verdict byte ignored like the exe (#422). | OPEN: qualified gift-claim click + gateway replay (#422) |
| 83 | `IDC_IMAGE_SMYROOM_GIFT_CUR_P01` (`0x15500054`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 84 | `IDC_IMAGE_SMYROOM_GIFT_CUR_P10` (`0x15500055`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 85 | `IDC_IMAGE_SMYROOM_GIFT_TOT_P01` (`0x15500056`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 86 | `IDC_IMAGE_SMYROOM_GIFT_TOT_P10` (`0x15500057`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 87 | `IDC_BUTTON_SMYROOM_WEBABATAR` (`0x15200058`) | button | Web avatar chrome; P0, sends nothing (`docs/myroom.md`). | VERIFIED: myroom_webavatar_posts_the_exe_register_notice_without_a_browser_claim (Tier 0; WEBAVATAR click -> UI effect 0xd + pinned register notice, no wire/browser claim) |
| 88 | `IDC_TEXT_SMYROOM_O2CASH` (`0x15400059`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 89 | `IDC_TEXT_SMYROOM_MUSICCASH` (`0x1540005A`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 90 | `IDC_TEXT_SMYROOM_ITEMCASH` (`0x1540005B`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 91 | `IDC_TEXT_SMYROOM_SKILLCOUNT1` (`0x1540005C`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 92 | `IDC_TEXT_SMYROOM_SKILLCOUNT2` (`0x1540005D`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 93 | `IDC_TEXT_SMYROOM_SKILLCOUNT3` (`0x1540005E`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 94 | `IDC_TEXT_SMYROOM_SKILLCOUNT4` (`0x1540005F`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 95 | `IDC_TEXT_SMYROOM_SKILLCOUNT5` (`0x15400060`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 96 | `IDC_TEXT_SMYROOM_SKILLCOUNT6` (`0x15400061`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 97 | `IDC_TEXT_SMYROOM_SKILLCOUNT7` (`0x15400062`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 98 | `IDC_TEXT_SMYROOM_SKILLCOUNT8` (`0x15400063`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 99 | `IDC_TEXT_SMYROOM_SKILLCOUNT9` (`0x15400064`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 100 | `IDC_TEXT_SMYROOM_SKILLCOUNT10` (`0x15400065`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 101 | `IDC_TEXT_SMYROOM_PENALTYCOUNT` (`0x15400066`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 102 | `IDC_TEXT_SMYROOM_PENALTYLEVEL` (`0x15400067`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 103 | `IDC_IMAGE_SMYROOM_NOTICE_TEXT` (`0x15500068`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 104 | `IDC_IMAGE_SMYROOM_NOTICEBOARD` (`0x15500069`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 105 | `IDC_IMAGE_SMYROOM_PCROOMMARK` (`0x1550006A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 106 | `IDC_BUTTON_SMYROOM_CONFERENCE` (`0x1520006B`) | button | Conference chrome; P0, sends nothing. | OPEN: REA dispatch plus Tier 3 click (P0 silence check) |
| 107 | `IDC_BUTTON_SMYROOM_BAGSORT` (`0x1520006C`) | button | Bag-sort chrome; P0, sends nothing. | OPEN: REA dispatch plus Tier 3 click (P0 silence check) |
| 108 | `IDC_BUTTON_SMYROOM_MESSENGER` (`0x1520006D`) | button | Messenger chrome on the MyRoom board; another liveness host stays N-HOST (#648/#650/#652). | OPEN: REA host routing pin then Tier 3 click leg |
| 109 | `IDC_IMAGE_SMYROOM_MESSENGER_ALRAM` (`0x1550006E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 110 | `IDC_IMAGE_SMYROOM_MESSENGER_ALRAM1` (`0x1550006F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |

Commented-out MY BAG scroll-bar family (raw IDC tokens at lines 498, 503–506; counted by the raw block walk, but authored with a `//` prefix). Each ordinal collides with a live entry above; do not resolve the collision silently. Static sweep (`docs/parity/myroom-live-input-statics.md` § Wave 4): the two arrow codes are consumed as the live bag pager buttons, and the scroll, bar and range codes have no consumer — no arm in the dispatch case set and no image literal.


| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| 43 | `IDC_SCROLL_SMYROOM_MYBAG` (`0x1502102C`) | scrollbar | Authored comment `O2_SBS_HORZ 5 15`; ordinal 43 is held by the live bag cell `0x1560002C` (`MYBAGITEM10`). No arm in the `FUN_004a3ee0` case set and no image literal (`ev_d79a6f52…`), and the page word `+0x354` has no scroll writer (`ev_504e55b5…`) | REFUTED (static sweep): never staged, no consumer; only the control-list reader's `//` handling stays OPEN (#180) |
| 44 | `IDC_BUTTON_SMYROOM_SMYBAGLEFT` (`0x1520002D`) | scrollbar (SET child) | Authored comment `Myroom_MybagScroll_Left.ojs`; ordinal 44 is held by the live pager button `IDC_BUTTON_SMYROOM_BAGLEFT`, and the exe arm for the code is the `0x1520002d` pager case (previous page, held at page 0) | CODE LIVE as the bag pager button (`ev_e8c91223…`, `ev_a91d2baf…`); the commented arrow adds no consumer |
| 45 | `IDC_BUTTON_SMYROOM_SMYBAGRIGHT` (`0x1520002E`) | scrollbar (SET child) | Authored comment `Myroom_MybagScroll_Right.ojs`; ordinal 45 is held by the live pager button `IDC_BUTTON_SMYROOM_BAGRIGHT`, and the exe arm for the code is the `0x1520002e` pager case (next page, clamped at the last) | CODE LIVE as the bag pager button (`ev_e8c91223…`, `ev_a91d2baf…`); the commented arrow adds no consumer |
| 46 | `IDC_BUTTON_SMYROOM_SMYBAGBAR` (`0x1520002F`) | scrollbar (SET child) | Authored comment `Myroom_MybagScroll_Bar.ojs`; ordinal 46 is held by the live page-number digit `0x1550002F` (`LPAGECNT_10`), which `FUN_004a9050` stamps from the page word. No arm in the case set and no image literal (`ev_d715bc74…`) | REFUTED (static sweep): never staged, no consumer; the thumb drag has nothing to move (`ev_f4a4d8d7…`) |
| 47 | `IDC_BUTTON_SMYROOM_SMYBAGRANGE` (`0x15200030`) | scrollbar (SET child) | Authored comment with no sprite; ordinal 47 is held by the live page-number digit `0x15500030` (`LPAGECNT_1`), which `FUN_004a9050` stamps from the page word. No arm and no image literal (`ev_54eee1f4…`) | REFUTED (static sweep): never staged, no consumer |

Input edges with no matching ControlList entry:

| Edge | Exe behavior pin | Status |
|---|---|---|
| Pointer hover over MyRoom chrome | Rest desaturated / hover frame 0 / active frame 1 pattern applies, but per-control frames are not captured here. | OPEN: off/on/off pixel trio per control; seam `myroom_chrome_sweep_presses_every_staged_control` (Tier 0) |
| Inventory ↔ gift-panel round trip | Present-box tab returns to MY BAG (#180 T6); exe and story agree, the old `8515a7e5…` reading was backwards. | VERIFIED: `my_bag_press_round_trips_the_present_box_and_bag_grid_from_boot` (Tier 3) + `my_bag_press_closes_the_present_box_and_restores_the_bag_grid_from_boot` (Tier 1) |

## Item Shop

Source: the `BOUND "State_ItemShop.bnd"` block of the pinned
`ControlList_Interface.txt` (lines 179–431; **192 raw IDC entries =
187 live + 5 commented-out MY BAG scroll-bar tokens** / 186 rects);
BUYITEM and browse-grid pins are in `docs/shop.md` and
`docs/parity/shop.md`. Ordinal is `(code & 0xFFF) - 1`. The five
commented tokens are enumerated below.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_STATE_SHOP` (`0x14000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_SSHOP_1` (`0x14100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_SSHOP_BACK` (`0x14200002`) | button | BACK leaves the shop; no 5007 body pinned for this press (#399 wire arm OPEN). | OPEN: qualified BACK tap + wire leg (#399); seam item_shop_back_sends_the_empty_5007_exit (Tier 0) |
| 2 | `IDC_BUTTON_SSHOP_GOMYROOM` (`0x14200003`) | button | Exe case `0x14200003` requests state 4 = CStateMyroom and sends no 5007 (`ev_541e0dc4…`, `ev_bf900e2a…`, `ev_fcb252ad…`); the #915 "opens Room" report is a client-side contradiction, not the exe target. | VERIFIED: `live_shop_go_myroom_enters_myroom_without_an_exit_send` (Tier 3) + `item_shop_go_myroom_enters_myroom_without_an_exit_send` (Tier 0); one tapped wire frame stays OPEN (next step: game TCP tap) |
| 3 | `IDC_BUTTON_SSHOP_CHARGEMONEY` (`0x14200004`) | button | Charge plate / O2CASH-shortfall host for the BUYITEM MESSAGE sheet (#867). | OPEN: live charge-view capture with game TCP and HTTP taps (#867) |
| 4 | `IDC_BUTTON_SSHOP_ITEMVACATE` (`0x14200005`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 5 | `IDC_BUTTON_SSHOP_GIRL` (`0x14202006`) | button | Writes the shop object's gender byte `+0x60 = 1`, cues slot `0x1b`, hands the BOY id to `FUN_0049ff10` (so BOY takes the next press at the shared rect) and calls one of three refreshers (`FUN_00499760`, §18 of `docs/parity/itemshop-live-input-statics.md`) | VERIFIED: `tier3_live_itemshop_girl_tab_writes_the_byte_from_boot` (Tier 3) + `shop_gender_arms_keep_their_byte_and_hand_the_other_face_the_press` (Tier 0) |
| 6 | `IDC_BUTTON_SSHOP_BOY` (`0x14202007`) | button | Writes byte `+0x60 = 0` and hands the GIRL id to `FUN_0049ff10`; live at entry for a nonzero record gender byte and after a GIRL press, because the press walk skips the face whose `+0x24` is zero (`FUN_00546bc0`, §17-20 of `docs/parity/itemshop-live-input-statics.md`) | VERIFIED: `tier3_live_itemshop_boy_face_takes_the_shared_rect_after_the_girl_press` + `tier3_live_itemshop_boy_face_is_live_for_a_male_record_from_boot` (Tier 3) |
| 7 | `IDC_BUTTON_SSHOP_PLANET_UP` (`0x14200008`) | button | Theme chrome; no live destination pinned. | OPEN: REA dispatch plus Tier 3 click; no handler pinned |
| 8 | `IDC_BUTTON_SSHOP_PLANET_DOWN` (`0x14200009`) | button | Theme chrome; no live destination pinned. | OPEN: REA dispatch plus Tier 3 click; no handler pinned |
| 9 | `IDC_BUTTON_SSHOP_SET` (`0x1420100A`) | tab / toggle | Exe tab handler writes category 0, resets submenu/face flags and rebuilds the eight goods; no 5000-family send (`ev_1240440e…`, `ev_d7cb6a21…`). | VERIFIED: shared category arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3, FASHION press) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-tab caption frame OPEN (next step: one press frame per tab) |
| 10 | `IDC_BUTTON_SSHOP_FASHION` (`0x1420100B`) | tab / toggle | Exe writes category 1 at `state+0x58`, resets submenu and face flags, and rebuilds the goods (`ev_d7cb6a21…`, `ev_a4bd0e68…`); no wire frame. | VERIFIED: `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) |
| 11 | `IDC_BUTTON_SSHOP_ACCESSORY` (`0x1420100C`) | tab / toggle | Exe writes category 2 at `state+0x58`, resets submenu/face flags and rebuilds the goods; no wire frame. | VERIFIED: shared category arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-tab caption frame OPEN (next step: one press frame per tab) |
| 12 | `IDC_BUTTON_SSHOP_BEAUTY` (`0x1420100D`) | tab / toggle | Exe writes category 3 at `state+0x58`, resets submenu/face flags and rebuilds the goods; no wire frame. | VERIFIED: shared category arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-tab caption frame OPEN (next step: one press frame per tab) |
| 13 | `IDC_BUTTON_SSHOP_INSTRUMENT` (`0x1420100E`) | tab / toggle | Exe writes category 4 at `state+0x58`, resets submenu/face flags and rebuilds the goods; no wire frame. | VERIFIED: shared category arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-tab caption frame OPEN (next step: one press frame per tab) |
| 14 | `IDC_IMAGE_SSHOP_RESERVE1` (`0x1450000F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 15 | `IDC_IMAGE_SSHOP_RESERVE2` (`0x14500010`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 16 | `IDC_IMAGE_SSHOP_RESERVE3` (`0x14500011`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 17 | `IDC_BUTTON_SSHOP_SUBMENU1` (`0x14208012`) | button | Exe tab handler writes `state+0x59 = 0`, gates the caption table and switches the face refresher; no wire frame (`ev_1240440e…`). | VERIFIED: shared submenu arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3, SUBMENU3 press) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-caption strings OPEN (next step: two gender press frames) |
| 18 | `IDC_BUTTON_SSHOP_SUBMENU2` (`0x14208013`) | button | Exe writes `state+0x59 = 1`, gates the caption table and switches the face refresher; no wire frame. | VERIFIED: shared submenu arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-caption strings OPEN (next step: two gender press frames) |
| 19 | `IDC_BUTTON_SSHOP_SUBMENU3` (`0x14208014`) | button | Exe writes `state+0x59 = 2`, gates the caption table and switches the face refresher; no wire frame. | VERIFIED: `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) |
| 20 | `IDC_BUTTON_SSHOP_SUBMENU4` (`0x14208015`) | button | Exe writes `state+0x59 = 3`, gates the caption table and switches the face refresher; no wire frame. | VERIFIED: shared submenu arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-caption strings OPEN (next step: two gender press frames) |
| 21 | `IDC_BUTTON_SSHOP_SUBMENU5` (`0x14208016`) | button | Exe writes `state+0x59 = 4`, gates the caption table and switches the face refresher; no wire frame. | VERIFIED: shared submenu arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-caption strings OPEN (next step: two gender press frames) |
| 22 | `IDC_BUTTON_SSHOP_SUBMENU6` (`0x14208017`) | button | Exe writes `state+0x59 = 5`, gates the caption table and switches the face refresher; no wire frame. | VERIFIED: shared submenu arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-caption strings OPEN (next step: two gender press frames) |
| 23 | `IDC_BUTTON_SSHOP_ITEMBUY1` (`0x14200018`) | button | Exe picks the visible row's item, sets cart flag `+0x8cd`, and moves to the cart face; repeated picks append a fresh 0x118 record (`ev_de12588e…`); no 5000-family send (`ev_650b7cf9…`). | VERIFIED: `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) + `a_repeated_row_pick_appends_a_fresh_cart_record` (Tier 0) + `live_repeated_row_picks_append_cart_rows_from_boot` (Tier 3); set-component source OPEN |
| 24 | `IDC_BUTTON_SSHOP_ITEMBUY2` (`0x14200019`) | button | Same row-pick arm as ITEMBUY1 on visible row 2; cart flag only, no send. | VERIFIED: shared row arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) + `live_repeated_row_picks_append_cart_rows_from_boot` (Tier 3); per-row frame OPEN (next step: one press frame per row) |
| 25 | `IDC_BUTTON_SSHOP_ITEMBUY3` (`0x1420001A`) | button | Same row-pick arm as ITEMBUY1 on visible row 3; cart flag only, no send. | VERIFIED: shared row arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) + `live_repeated_row_picks_append_cart_rows_from_boot` (Tier 3); per-row frame OPEN (next step: one press frame per row) |
| 26 | `IDC_BUTTON_SSHOP_ITEMBUY4` (`0x1420001B`) | button | Same row-pick arm as ITEMBUY1 on visible row 4; cart flag only, no send. | VERIFIED: shared row arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) + `live_repeated_row_picks_append_cart_rows_from_boot` (Tier 3); per-row frame OPEN (next step: one press frame per row) |
| 27 | `IDC_BUTTON_SSHOP_ITEMBUY5` (`0x1420001C`) | button | Same row-pick arm as ITEMBUY1 on visible row 5; cart flag only, no send. | VERIFIED: shared row arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) + `live_repeated_row_picks_append_cart_rows_from_boot` (Tier 3); per-row frame OPEN (next step: one press frame per row) |
| 28 | `IDC_BUTTON_SSHOP_ITEMBUY6` (`0x1420001D`) | button | Same row-pick arm as ITEMBUY1 on visible row 6; cart flag only, no send. | VERIFIED: shared row arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) + `live_repeated_row_picks_append_cart_rows_from_boot` (Tier 3); per-row frame OPEN (next step: one press frame per row) |
| 29 | `IDC_BUTTON_SSHOP_ITEMBUY7` (`0x1420001E`) | button | Same row-pick arm as ITEMBUY1 on visible row 7; cart flag only, no send. | VERIFIED: shared row arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) + `live_repeated_row_picks_append_cart_rows_from_boot` (Tier 3); per-row frame OPEN (next step: one press frame per row) |
| 30 | `IDC_BUTTON_SSHOP_ITEMBUY8` (`0x1420001F`) | button | Same row-pick arm as ITEMBUY1 on visible row 8; cart flag only, no send. | VERIFIED: shared row arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) + `live_repeated_row_picks_append_cart_rows_from_boot` (Tier 3); per-row frame OPEN (next step: one press frame per row) |
| 31 | `IDC_BUTTON_SSHOP_ITEMGIFT1` (`0x14200020`) | button | Item row 1 gift cell; send shape unpinned. | OPEN: REA gift dispatch plus Tier 3 click; seam shop_unwired_browse_chrome_lands_nowhere (Tier 0) |
| 32 | `IDC_BUTTON_SSHOP_ITEMGIFT2` (`0x14200021`) | button | Item row 2 gift cell; send shape unpinned. | OPEN: REA gift dispatch plus Tier 3 click; seam shop_unwired_browse_chrome_lands_nowhere (Tier 0) |
| 33 | `IDC_BUTTON_SSHOP_ITEMGIFT3` (`0x14200022`) | button | Item row 3 gift cell; send shape unpinned. | OPEN: REA gift dispatch plus Tier 3 click; seam shop_unwired_browse_chrome_lands_nowhere (Tier 0) |
| 34 | `IDC_BUTTON_SSHOP_ITEMGIFT4` (`0x14200023`) | button | Item row 4 gift cell; send shape unpinned. | OPEN: REA gift dispatch plus Tier 3 click; seam shop_unwired_browse_chrome_lands_nowhere (Tier 0) |
| 35 | `IDC_BUTTON_SSHOP_ITEMGIFT5` (`0x14200024`) | button | Item row 5 gift cell; send shape unpinned. | OPEN: REA gift dispatch plus Tier 3 click; seam shop_unwired_browse_chrome_lands_nowhere (Tier 0) |
| 36 | `IDC_BUTTON_SSHOP_ITEMGIFT6` (`0x14200025`) | button | Item row 6 gift cell; send shape unpinned. | OPEN: REA gift dispatch plus Tier 3 click; seam shop_unwired_browse_chrome_lands_nowhere (Tier 0) |
| 37 | `IDC_BUTTON_SSHOP_ITEMGIFT7` (`0x14200026`) | button | Item row 7 gift cell; send shape unpinned. | OPEN: REA gift dispatch plus Tier 3 click; seam shop_unwired_browse_chrome_lands_nowhere (Tier 0) |
| 38 | `IDC_BUTTON_SSHOP_ITEMGIFT8` (`0x14200027`) | button | Item row 8 gift cell; send shape unpinned. | OPEN: REA gift dispatch plus Tier 3 click; seam shop_unwired_browse_chrome_lands_nowhere (Tier 0) |
| 39 | `IDC_TEXT_SSHOP_GEMMONEY` (`0x14400028`) | static text | Baked `G` letter; digits right-aligned from the folded 5029/5001/5003 gem word (#936); both digits are suppressed while a MESSAGE sheet is up (`+0x25a0`, `ev_8c9dfd4d…`) | VERIFIED: `the_wallet_cell_ink_follows_the_pinned_word` (Tier 3 live crop + Tier 2 5001 probe), `the_wallet_cells_show_bare_letters_while_the_message_sheet_is_up` (Tier 0) + `live_wallet_digits_yield_to_the_message_sheet_from_boot` (Tier 3) |
| 40 | `IDC_TEXT_SSHOP_MGASH` (`0x14400029`) | static text | Baked `W` letter; digits right-aligned from the folded 5001 `o2_cash` word (#936); the `+0x25a0` sheet gate suppresses them too | VERIFIED for presentation: `the_wallet_cell_ink_follows_the_pinned_word` (Tier 3/2), `the_wallet_cells_show_bare_letters_while_the_message_sheet_is_up` (Tier 0) + `live_wallet_digits_yield_to_the_message_sheet_from_boot` (Tier 3); exact 5001 field index and `MGASH`→`o2_cash` join stay OPEN with a tapped shop frame plus `+0x235c`/`+0x236c` read |
| 41 | `IDC_TEXT_SSHOP_NICKNAME` (`0x1440002A`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 42 | `IDC_IMAGE_SSHOP_PLANET` (`0x1450002B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 43 | `IDC_TEXT_SSHOP_ITEMNAME1` (`0x1440002C`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 44 | `IDC_TEXT_SSHOP_ITEMNAME2` (`0x1440002D`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 45 | `IDC_TEXT_SSHOP_ITEMNAME3` (`0x1440002E`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 46 | `IDC_TEXT_SSHOP_ITEMNAME4` (`0x1440002F`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 47 | `IDC_TEXT_SSHOP_ITEMNAME5` (`0x14400030`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 48 | `IDC_TEXT_SSHOP_ITEMNAME6` (`0x14400031`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 49 | `IDC_TEXT_SSHOP_ITEMNAME7` (`0x14400032`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 50 | `IDC_TEXT_SSHOP_ITEMNAME8` (`0x14400033`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 51 | `IDC_IMAGE_SSHOP_AVATAR` (`0x14700034`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 52 | `IDC_IMAGE_SSHOP_ITEMSHOW1` (`0x14600035`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 53 | `IDC_IMAGE_SSHOP_ITEMSHOW2` (`0x14600036`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 54 | `IDC_IMAGE_SSHOP_ITEMSHOW3` (`0x14600037`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 55 | `IDC_IMAGE_SSHOP_ITEMSHOW4` (`0x14600038`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 56 | `IDC_IMAGE_SSHOP_ITEMSHOW5` (`0x14600039`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 57 | `IDC_IMAGE_SSHOP_ITEMSHOW6` (`0x1460003A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 58 | `IDC_IMAGE_SSHOP_ITEMSHOW7` (`0x1460003B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 59 | `IDC_IMAGE_SSHOP_ITEMSHOW8` (`0x1460003C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 60 | `IDC_IMAGE_SSHOP_MYBAGITEM1` (`0x1460003D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 61 | `IDC_IMAGE_SSHOP_MYBAGITEM2` (`0x1460003E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 62 | `IDC_IMAGE_SSHOP_MYBAGITEM3` (`0x1460003F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 63 | `IDC_IMAGE_SSHOP_MYBAGITEM4` (`0x14600040`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 64 | `IDC_IMAGE_SSHOP_MYBAGITEM5` (`0x14600041`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 65 | `IDC_IMAGE_SSHOP_MYBAGITEM6` (`0x14600042`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 66 | `IDC_IMAGE_SSHOP_MYBAGITEM7` (`0x14600043`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 67 | `IDC_IMAGE_SSHOP_MYBAGITEM8` (`0x14600044`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 68 | `IDC_IMAGE_SSHOP_MYBAGITEM9` (`0x14600045`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 69 | `IDC_IMAGE_SSHOP_MYBAGITEM10` (`0x14600046`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 70 | `IDC_SCROLL_SSHOP_ITEM` (`0x14022047`) | scrollbar | Exe notify `0x13` adds `delta*2` and `0x14` subtracts at `state+0x78`, then repaints eight goods; no send (`ev_5eb3c20e…`, `ev_7509bf98…`). | VERIFIED: `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3, RIGHT arrow) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); notify-to-arrow label and bare-track step OPEN (next step: stopped-state read of `state+0x78`) |
| 71 | `IDC_BUTTON_SSHOP_SITEMLEFT` (`0x14200048`) | pager | SET child of the active scroll; routes through the notify handler, not a separate button case (`ev_f7b168be…`). | VERIFIED: shared scroll arm via `shop_pager_turns_eight_row_pages` (Tier 0) + Tier 3 RIGHT leg; LEFT-arrow frame OPEN (next step: stopped-state read) |
| 72 | `IDC_BUTTON_SSHOP_SITEMRIGHT` (`0x14200049`) | pager | SET child of the active scroll; routes through the notify handler (`ev_f7b168be…`). | VERIFIED: `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) |
| 73 | `IDC_BUTTON_SSHOP_SITEMBAR` (`0x1420004A`) | button | SET child of the active scroll; jump-table index maps to the common default arm, so no separate click case (`ev_cebf6715…`). | VERIFIED as scrollbar face via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3); dedicated thumb-drag delta OPEN (next step: one drag frame with offset read) |
| 74 | `IDC_BUTTON_SSHOP_SITEMRANGE` (`0x1420004B`) | button | SET child of the active scroll; shared default arm, no separate click case (`ev_cebf6715…`). | VERIFIED as scrollbar face via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3); dedicated track-click delta OPEN (next step: one stopped-state offset read) |
| 75 | `IDC_BUTTON_SSHOP_BAGLEFT` (`0x1420004C`) | pager | Pages the staged owned-inventory face back (ten cells per page). | OPEN: live bag-page leg; seam shop_bag_pager_turns_over_staged_owned_inventory (Tier 0) |
| 76 | `IDC_BUTTON_SSHOP_BAGRIGHT` (`0x1420004D`) | pager | Pages the staged owned-inventory face forward. | OPEN: live bag-page leg; seam shop_bag_pager_turns_over_staged_owned_inventory (Tier 0) |
| 77 | `IDC_IMAGE_SSHOP_LPAGECNT_10` (`0x1450004E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 78 | `IDC_IMAGE_SSHOP_LPAGECNT_1` (`0x1450004F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 79 | `IDC_IMAGE_SSHOP_RPAGECNT_10` (`0x14500050`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 80 | `IDC_IMAGE_SSHOP_RPAGECNT_1` (`0x14500051`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 81 | `IDC_IMAGE_SSHOP_MYBAGSELECT` (`0x14500052`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 82 | `IDC_IMAGE_SSHOP_SHOPMASTER` (`0x14600053`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 83 | `IDC_TEXT_SSHOP_ITEMWON1` (`0x14400054`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 84 | `IDC_TEXT_SSHOP_ITEMWON2` (`0x14400055`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 85 | `IDC_TEXT_SSHOP_ITEMWON3` (`0x14400056`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 86 | `IDC_TEXT_SSHOP_ITEMWON4` (`0x14400057`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 87 | `IDC_TEXT_SSHOP_ITEMWON5` (`0x14400058`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 88 | `IDC_TEXT_SSHOP_ITEMWON6` (`0x14400059`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 89 | `IDC_TEXT_SSHOP_ITEMWON7` (`0x1440005A`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 90 | `IDC_TEXT_SSHOP_ITEMWON8` (`0x1440005B`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 91 | `IDC_TEXT_SSHOP_ITEMGEM1` (`0x1440005C`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 92 | `IDC_TEXT_SSHOP_ITEMGEM2` (`0x1440005D`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 93 | `IDC_TEXT_SSHOP_ITEMGEM3` (`0x1440005E`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 94 | `IDC_TEXT_SSHOP_ITEMGEM4` (`0x1440005F`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 95 | `IDC_TEXT_SSHOP_ITEMGEM5` (`0x14400060`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 96 | `IDC_TEXT_SSHOP_ITEMGEM6` (`0x14400061`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 97 | `IDC_TEXT_SSHOP_ITEMGEM7` (`0x14400062`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 98 | `IDC_TEXT_SSHOP_ITEMGEM8` (`0x14400063`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 99 | `IDC_BUTTON_SSHOP_ITEMPRE1` (`0x14200064`) | button | Exe validates category/worn slot, restages the try-on figure, and queues nothing (`ev_650b7cf9…`). | VERIFIED: shared try-on arm via `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); live preview frame leg OPEN (next step: one ITEMPRE press frame) |
| 100 | `IDC_BUTTON_SSHOP_ITEMPRE2` (`0x14200065`) | button | Exe validates category/worn slot, restages the try-on figure, and queues nothing. | VERIFIED: `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0, ITEMPRE2 + ITEMBACK); live preview frame leg OPEN (next step: one ITEMPRE press frame) |
| 101 | `IDC_BUTTON_SSHOP_ITEMPRE3` (`0x14200066`) | button | Same try-on arm as ITEMPRE2 on visible row 3; no send. | VERIFIED: shared try-on arm via `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); live preview frame leg OPEN (next step: one ITEMPRE press frame) |
| 102 | `IDC_BUTTON_SSHOP_ITEMPRE4` (`0x14200067`) | button | Same try-on arm as ITEMPRE2 on visible row 4; no send. | VERIFIED: shared try-on arm via `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); live preview frame leg OPEN (next step: one ITEMPRE press frame) |
| 103 | `IDC_BUTTON_SSHOP_ITEMPRE5` (`0x14200068`) | button | Same try-on arm as ITEMPRE2 on visible row 5; no send. | VERIFIED: shared try-on arm via `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); live preview frame leg OPEN (next step: one ITEMPRE press frame) |
| 104 | `IDC_BUTTON_SSHOP_ITEMPRE6` (`0x14200069`) | button | Same try-on arm as ITEMPRE2 on visible row 6; no send. | VERIFIED: shared try-on arm via `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); live preview frame leg OPEN (next step: one ITEMPRE press frame) |
| 105 | `IDC_BUTTON_SSHOP_ITEMPRE7` (`0x1420006A`) | button | Same try-on arm as ITEMPRE2 on visible row 7; no send. | VERIFIED: shared try-on arm via `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); live preview frame leg OPEN (next step: one ITEMPRE press frame) |
| 106 | `IDC_BUTTON_SSHOP_ITEMPRE8` (`0x1420006B`) | button | Same try-on arm as ITEMPRE2 on visible row 8; no send. | VERIFIED: shared try-on arm via `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); live preview frame leg OPEN (next step: one ITEMPRE press frame) |
| 107 | `IDC_BUTTON_SSHOP_ITEMBACK` (`0x1420006C`) | button | Exe restores the 0x2190-byte equipped block and repaints; no send (`ev_650b7cf9…`). | VERIFIED: `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0, try-on then revert); live revert frame leg OPEN (next step: one ITEMBACK press frame) |
| 108 | `IDC_IMAGE_SSHOP_MYBACK_POS` (`0x1460006D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 109 | `IDC_IMAGE_SSHOP_MYCART_POS` (`0x1460006E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 110 | `IDC_IMAGE_SSHOP_MYCART_BACK` (`0x1450006F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 111 | `IDC_BUTTON_SSHOP_BUYITEM` (`0x14200070`) | button | Cart BUYITEM posts the native type-2 MESSAGE sheet (Dialog_Question1) and sends no buy opcode (#867). Enable word follows the cart-face flag `+0x2334`; an empty-cart click is silent (`FUN_0x4a1010`/`0x499760`). | VERIFIED: live_boot_cart_row_buy_paints_the_native_message_sheet (Tier 3) and live_cart_buy_plate_follows_the_face_flag_and_an_empty_click_is_silent (Tier 3); baked disabled plate pixels OPEN (next step: one quiesced press frame) |
| 112 | `IDC_BUTTON_SSHOP_GIFTITEM` (`0x14200071`) | button | Gift chrome; P0 silence in `docs/myroom.md`, shop-side send unpinned. | OPEN: REA dispatch plus Tier 3 click; gift wire unpinned (#178) |
| 113 | `IDC_BUTTON_SSHOP_MYCART_LEFT` (`0x14200072`) | pager | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 114 | `IDC_BUTTON_SSHOP_MYCART_RIGHT` (`0x14200073`) | pager | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 115 | `IDC_TEXT_SSHOP_CART_CHECKGEM` (`0x14400074`) | static text | Gem sum of the local cart vector (`FUN_0x53c050`, `ev_14b6e27c…`), inked on the cart face by `FUN_0x4a21a0` (`ev_4a226a16…`); includes zero | VERIFIED: cart_totals_sum_the_local_vector_by_currency_including_zero (Tier 0) + live_cart_totals_and_pager_follow_the_local_cart_vector_from_boot (Tier 3) |
| 116 | `IDC_TEXT_SSHOP_CART_CHECKMONEY` (`0x14400075`) | static text | Won sum of the local cart vector, same writer as row 115 | VERIFIED: cart_totals_sum_the_local_vector_by_currency_including_zero (Tier 0) + live_cart_totals_and_pager_follow_the_local_cart_vector_from_boot (Tier 3) |
| 117 | `IDC_BUTTON_SSHOP_CART_EX1` (`0x1401B076`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 118 | `IDC_BUTTON_SSHOP_CART_EX2` (`0x1401B077`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 119 | `IDC_BUTTON_SSHOP_CART_EX3` (`0x1401B078`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 120 | `IDC_BUTTON_SSHOP_CART_EX4` (`0x1401B079`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 121 | `IDC_BUTTON_SSHOP_CART_EX5` (`0x1401B07A`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 122 | `IDC_TEXT_CART_NUM` (`0x1440007B`) | static text | Child 0 of `FUN_0x5299b0` (`ev_33c2d34d…`): 1-based row number across pages | VERIFIED: cart_row_cells_follow_pinned_child_ordinals_and_record_offsets (Tier 0) + live_cart_row_price_inks_the_pinned_currency_suffix_from_boot (Tier 3) |
| 123 | `IDC_IMAGE_CART_TYPE` (`0x1450007C`) | static art | Child 1: frame 1/2/3 from record kind `+0` (0/1/2); occupied-row writer pins the mapping only | VERIFIED (mapping): cart_row_cells_follow_pinned_child_ordinals_and_record_offsets (Tier 0); exact icon pixels OPEN (next step: one paired frame per kind) |
| 124 | `IDC_TEXT_CART_ITEMNAME` (`0x1440007D`) | static text | Child 2: item name at record `+0x14` | VERIFIED: cart_row_cells_follow_pinned_child_ordinals_and_record_offsets (Tier 0) + live_cart_row_price_inks_the_pinned_currency_suffix_from_boot (Tier 3, name crop) |
| 125 | `IDC_TEXT_CART_PRICE` (`0x1440007E`) | static text | Child 3: `%8d W` from record `+0xc` on `C`, `%8d G` from `+0x10` on `G` | VERIFIED: cart_row_cells_follow_pinned_child_ordinals_and_record_offsets (Tier 0) + live_cart_row_price_inks_the_pinned_currency_suffix_from_boot (Tier 3) |
| 126 | `IDC_IMAGE_CART_DELETE` (`0x1450007F`) | static art | Child 4: no write in the occupied-row path; staged delete art stays | VERIFIED (no-write): cart_row_cells_follow_pinned_child_ordinals_and_record_offsets (Tier 0); delete press frame OPEN |
| 127 | `IDC_IMAGE_SSHOP_CART_CUR_P01` (`0x14500080`) | static art | Current-page units from `(page+1)%10`, blank when the cart vector is empty (`FUN_0x4a1b10`, `ev_f9176ad5…`) | VERIFIED: cart_pager_digits_blank_tens_and_empty_units_from_the_vector (Tier 0) + live_cart_totals_and_pager_follow_the_local_cart_vector_from_boot (Tier 3) |
| 128 | `IDC_IMAGE_SSHOP_CART_CUR_P10` (`0x14500081`) | static art | Current-page tens, blank below ten | VERIFIED: cart_pager_digits_blank_tens_and_empty_units_from_the_vector (Tier 0); precise sprite face OPEN |
| 129 | `IDC_IMAGE_SSHOP_CART_TOT_P01` (`0x14500082`) | static art | Total-page units from the full cart vector's `ceil(len/5)%10` (`shop +0x233c`), blank on an empty vector; the visible five-row slice is not the source | VERIFIED: cart_pager_digits_blank_tens_and_empty_units_from_the_vector (Tier 0), `the_cart_pager_total_is_ceil_of_cart_len_over_five` (Tier 0) + `live_cart_pager_total_uses_the_full_vector_from_boot` (Tier 3); which length fed the captured `09` stays OPEN |
| 130 | `IDC_IMAGE_SSHOP_CART_TOT_P10` (`0x14500083`) | static art | Total-page tens from the full-vector page count, blank below ten | VERIFIED: `the_cart_pager_total_is_ceil_of_cart_len_over_five` (Tier 0) + `live_cart_pager_total_uses_the_full_vector_from_boot` (Tier 3); precise sprite face OPEN |
| 131 | `IDC_IMAGE_SSHOP_ITEMTOOLTIP` (`0x14500084`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 132 | `IDC_TEXT_SSHOP_ITEMCOMMENT` (`0x14400085`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 133 | `IDC_IMAGE_SSHOP_LUCKYBAG` (`0x14600086`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 134 | `IDC_IMAGE_SSHOP_SETBACK` (`0x14500087`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 135 | `IDC_BUTTON_SSHOP_SETITEM_EX1` (`0x1401D088`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 136 | `IDC_BUTTON_SSHOP_SETITEM_EX2` (`0x1401D089`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 137 | `IDC_BUTTON_SSHOP_SETITEM_EX3` (`0x1401D08A`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 138 | `IDC_BUTTON_SSHOP_SETITEM_EX4` (`0x1401D08B`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 139 | `IDC_IMAGE_SSHOP_SET_BACK` (`0x1450008C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 140 | `IDC_IMAGE_SSHOP_SET_AVATAR` (`0x1470008D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 141 | `IDC_TEXT_SSHOP_SET_TITLE` (`0x1440008E`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 142 | `IDC_TEXT_SSHOP_SET_TYPE1` (`0x1440008F`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 143 | `IDC_TEXT_SSHOP_SET_TYPE2` (`0x14400090`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 144 | `IDC_TEXT_SSHOP_SET_TYPE3` (`0x14400091`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 145 | `IDC_TEXT_SSHOP_SET_TYPE4` (`0x14400092`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 146 | `IDC_TEXT_SSHOP_SET_TYPE5` (`0x14400093`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 147 | `IDC_TEXT_SSHOP_SET_PRICE` (`0x14400094`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 148 | `IDC_IMAGE_SSHOP_SET_BTN_BUY` (`0x14500095`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 149 | `IDC_IMAGE_SSHOP_SET_BTN_WAER` (`0x14500096`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 150 | `IDC_IMAGE_SSHOP_SET_RESERVE` (`0x14500097`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 151 | `IDC_IMAGE_SSHOP_SET_RESERVE2` (`0x14500098`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 152 | `IDC_BUTTON_SSHOP_EXTMENU_ON` (`0x14200099`) | button | Flips face word `+0x5B` and gates the twelve theme tabs; no send (`ev_f3ad15be…`, #178 T7). | VERIFIED: `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3, opens the face before the theme press) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) |
| 153 | `IDC_IMAGE_SSHOP_EXTMENU_BACK` (`0x1450009A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 154 | `IDC_BUTTON_SSHOP_EXTMENU_ALL` (`0x1420109B`) | tab / toggle | Exe writes theme word 0, hides the 12x3 planet grid and reseeds layout; no send (`ev_1240440e…`). | VERIFIED: shared theme arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3, AQUA press) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-theme planet art OPEN (next step: one press frame per theme) |
| 155 | `IDC_BUTTON_SSHOP_EXTMENU_NORMAL` (`0x1420109C`) | tab / toggle | Exe writes theme word 1, hides the 12x3 grid and reseeds layout; no send. | VERIFIED: shared theme arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-theme planet art OPEN (next step: one press frame per theme) |
| 156 | `IDC_BUTTON_SSHOP_EXTMENU_AQUA` (`0x1420109D`) | tab / toggle | Exe writes theme word 2 at `state+0x5C` (`0x499399`, `ev_1240440e…`), hides the 12x3 grid and reseeds layout; no send. | VERIFIED: `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0) |
| 157 | `IDC_BUTTON_SSHOP_EXTMENU_ELETEN` (`0x1420109E`) | tab / toggle | Exe writes theme word 3, hides the 12x3 grid and reseeds layout; no send. | VERIFIED: shared theme arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-theme planet art OPEN (next step: one press frame per theme) |
| 158 | `IDC_BUTTON_SSHOP_EXTMENU_GRAFFITI` (`0x1420109F`) | tab / toggle | Exe writes theme word 4, hides the 12x3 grid and reseeds layout; no send. | VERIFIED: shared theme arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-theme planet art OPEN (next step: one press frame per theme) |
| 159 | `IDC_BUTTON_SSHOP_EXTMENU_BIKINI` (`0x142010A0`) | tab / toggle | Exe writes theme word 5, hides the 12x3 grid and reseeds layout; no send. | VERIFIED: shared theme arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-theme planet art OPEN (next step: one press frame per theme) |
| 160 | `IDC_BUTTON_SSHOP_EXTMENU_CRUSH` (`0x142010A1`) | tab / toggle | Exe writes theme word 6, hides the 12x3 grid and reseeds layout; no send. | VERIFIED: shared theme arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-theme planet art OPEN (next step: one press frame per theme) |
| 161 | `IDC_BUTTON_SSHOP_EXTMENU_WONDERLAND` (`0x142010A2`) | tab / toggle | Exe writes theme word 7, hides the 12x3 grid and reseeds layout; no send. | VERIFIED: shared theme arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-theme planet art OPEN (next step: one press frame per theme) |
| 162 | `IDC_BUTTON_SSHOP_EXTMENU_MEGANUT` (`0x142010A3`) | tab / toggle | Exe writes theme word 8, hides the 12x3 grid and reseeds layout; no send. | VERIFIED: shared theme arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-theme planet art OPEN (next step: one press frame per theme) |
| 163 | `IDC_BUTTON_SSHOP_EXTMENU_CRYSTAL` (`0x142010A4`) | tab / toggle | Exe writes theme word 9, hides the 12x3 grid and reseeds layout; no send. | VERIFIED: shared theme arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-theme planet art OPEN (next step: one press frame per theme) |
| 164 | `IDC_BUTTON_SSHOP_EXTMENU_DRACONIC` (`0x142010A5`) | tab / toggle | Exe writes theme word 10, hides the 12x3 grid and reseeds layout; no send. | VERIFIED: shared theme arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-theme planet art OPEN (next step: one press frame per theme) |
| 165 | `IDC_BUTTON_SSHOP_EXTMENU_EVENT` (`0x142010A6`) | tab / toggle | Exe writes theme word 11, hides the 12x3 grid and reseeds layout; no send. | VERIFIED: shared theme arm via `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3) + `shop_browse_chrome_presses_change_scroll_tabs_and_grid` (Tier 0); per-theme planet art OPEN (next step: one press frame per theme) |
| 166 | `IDC_TEXT_SSHOP_SKILLCOUNT1` (`0x144010A7`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 167 | `IDC_TEXT_SSHOP_SKILLCOUNT2` (`0x144010A8`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 168 | `IDC_TEXT_SSHOP_SKILLCOUNT3` (`0x144010A9`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 169 | `IDC_TEXT_SSHOP_SKILLCOUNT4` (`0x144010AA`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 170 | `IDC_TEXT_SSHOP_SKILLCOUNT5` (`0x144010AB`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 171 | `IDC_TEXT_SSHOP_SKILLCOUNT6` (`0x144010AC`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 172 | `IDC_TEXT_SSHOP_SKILLCOUNT7` (`0x144010AD`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 173 | `IDC_TEXT_SSHOP_SKILLCOUNT8` (`0x144010AE`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 174 | `IDC_TEXT_SSHOP_SKILLCOUNT9` (`0x144010AF`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 175 | `IDC_TEXT_SSHOP_SKILLCOUNT10` (`0x144010B0`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 176 | `IDC_IMAGE_SSHOP_ITEMTOOLTIP2` (`0x145000B1`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 177 | `IDC_TEXT_SSHOP_ITEMCOMMENT2` (`0x144000B2`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 178 | `IDC_IMAGE_SSHOP_NOTICE_TEXT` (`0x145000B3`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 179 | `IDC_IMAGE_SSHOP_NOTICEBOARD` (`0x145000B4`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 180 | `IDC_IMAGE_SSHOP_PCROOMMARK` (`0x145000B5`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 181 | `IDC_BUTTON_SSHOP_CONFERENCE` (`0x142000B6`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dispatch plus Tier 3 click; web/P0 chrome sends nothing |
| 182 | `IDC_BUTTON_SSHOP_BAGSORT` (`0x142000B7`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dispatch plus Tier 3 click; web/P0 chrome sends nothing |
| 183 | `IDC_BUTTON_SSHOP_MESSENGER` (`0x142000B8`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dispatch plus Tier 3 click; web/P0 chrome sends nothing |
| 184 | `IDC_IMAGE_SSHOP_MESSENGER_ALRAM` (`0x145000B9`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 185 | `IDC_IMAGE_SSHOP_MESSENGER_ALRAM1` (`0x145000BA`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |

Commented-out MY BAG scroll-bar family (raw IDC tokens at lines 271, 285–288; counted by the raw block walk, but authored with a `//` prefix). Each ordinal collides with a live entry above; do not resolve the collision silently. The exe does not have a pinned consumer for the commented codes.


| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| 71 | `IDC_SCROLL_SSHOP_MYBAG` (`0x14023048`) | scrollbar | Authored comment `O2_SBS_HORZ 5 15`; ordinal 71 is already held by `SITEMLEFT`. The literal is absent from the 7.55 image (`ev_16cad467…`); not the missing browse scroll. | REFUTED (#178 T7): never staged; the active browse scroll is ord 70 `0x14022047` |
| 76 | `IDC_BUTTON_SSHOP_SMYBAGLEFT` (`0x1420004D`) | scrollbar (SET child) | Authored comment `Shop_MybagScroll_Left.ojs`; the code is consumed only as live `BAGRIGHT`. | REFUTED (#178 T7): never staged; no separate MY BAG arrow consumer |
| 77 | `IDC_BUTTON_SSHOP_SMYBAGRIGHT` (`0x1420004E`) | scrollbar (SET child) | Authored comment `Shop_MybagScroll_Right.ojs`; the code is consumed only as `LPAGECNT_10`. | REFUTED (#178 T7): never staged; no separate MY BAG arrow consumer |
| 78 | `IDC_BUTTON_SSHOP_SMYBAGBAR` (`0x1420004F`) | scrollbar (SET child) | Authored comment `Shop_MybagScroll_Bar.ojs`; the code is consumed only as `LPAGECNT_1`. | REFUTED (#178 T7): never staged; no separate MY BAG thumb consumer |
| 79 | `IDC_BUTTON_SSHOP_SMYBAGRANGE` (`0x14200050`) | scrollbar (SET child) | Authored comment with no sprite; the code is consumed only as `RPAGECNT_10`. | REFUTED (#178 T7): never staged; no separate MY BAG track consumer |

Input edges with no matching ControlList entry:

| Edge | Exe behavior pin | Status |
|---|---|---|
| Shop browse chrome hover / clicks | `#178` T7 reported scrollbar, grid and tabs dead live; Tier 3 boot leg now presses the staged scroll, tabs and BUY cell through pointer snapshots. | VERIFIED for click: `live_shop_browse_scroll_tabs_and_grid_change_goods_from_boot` (Tier 3); hover rest/active frames OPEN (next step: SendInput sweep on the live shop) |
| BUYITEM purchase wire | OK/CANCEL choice is local; no qualified OK tap has pinned a 5000-series send (#867). | OPEN: qualified OK tap with game TCP and HTTP(S) taps plus gateway answer |

## Music Shop

Source: the `BOUND "State_MShop.bnd"` block of the pinned
`ControlList_Interface.txt` (lines 810–1007; 139 entries / 138 rects);
row/cart pins in `docs/musicshop.md` and `docs/parity/musicshop.md`.
Ordinal is `(code & 0xFFF) - 1`.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_STATE_MSHOP` (`0x1A000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_MSHP_1` (`0x1A100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_IMAGE_MSHOP_FRONT_BG` (`0x1A500002`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 2 | `IDC_BUTTON_MSHOP_OPENVIEW` (`0x1A200003`) | button | Preview plate: the case body `VA 0x4c8092..0x4c8173` of the dispatcher `FUN_004c7f70` (VA `0x4c7f70`, file `0xc7f70`) resolves the pressed control and turns the plate off (`FUN_0042f560(0)`), turns plate `0x1a500002` off when it was lit, clears the six rank-header frames `0x1a20007e..0x1a200083` and rebuilds the five row texts plus the page count. It writes neither the page word `+0x9c`, the search flag `+0x220` nor the tier word `+0x14e`, and sends no wire frame | VERIFIED: tier3_live_musicshop_openview_clears_the_painted_preview_plate_from_boot (Tier 3; boot → staged plate plus a row pick → OPENVIEW rect clears both) — settled in wave 47 (`musicshop-live-guards`, e894712c) |
| 3 | `IDC_IMAGE_MSHOP_LEFTBOXLINE_LEFT` (`0x1A500004`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 4 | `IDC_IMAGE_MSHOP_LEFTBOXLINE_RIGHT` (`0x1A500005`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 5 | `IDC_IMAGE_MSHOP_LEFTBOXLINE_TOP` (`0x1A500006`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 6 | `IDC_IMAGE_MSHOP_LEFTBOXLINE_BOTTOM` (`0x1A500007`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 7 | `IDC_BUTTON_MSHOP_EXIT` (`0x1A200008`) | button | Leaves the music-shop side locally; no 5007 body pinned (#399). | OPEN: qualified BACK tap + wire leg (#399); seam music_shop_hand_session_sorts_pages_and_stages_the_cart (Tier 0) |
| 8 | `IDC_BUTTON_MSHOP_CASHFILLUP` (`0x1A200009`) | button | Charge view: case body `VA 0x4c82f7..0x4c832f` loads the object at `0x76835c` and asks the sheet-busy helper `FUN_00556680(0)`; only a zero answer posts UI id `0x12` with no code and no text. It reads no bag, no vtable and no purchase opcode; the charge page is the message-hub path, not this press | VERIFIED: live_music_shop_search_and_cashfillup_presses_follow_the_exe_arms_tier3 (Tier 3; staged CASHFILLUP rect → id-`0x12` notice, wire quiet) — guard from wave 27a (`musicshop-presses`, #528); row settled in wave 58 (`musicshop-live-guards-4b`, fd319e6f) |
| 9 | `IDC_BUTTON_MSHOP_MSALL_LEFT` (`0x1A20000A`) | pager | Song-list pager back wraps from page 0 to the last page; no wire (P1 pin, `findings-lanking.md`). | VERIFIED: seam `music_shop_msall_left_wraps_and_right_clamps_without_a_wire`, Tier 3 `live_music_shop_buy_sends_one_5015_and_sort_pager_stay_wire_quiet`; initial page count source still staged data |
| 10 | `IDC_BUTTON_MSHOP_MSALL_RIGHT` (`0x1A20000B`) | pager | Song-list pager forward clamps at the last page; no wire (P1 pin). | VERIFIED: seam `music_shop_msall_left_wraps_and_right_clamps_without_a_wire`, Tier 3 wire-quiet leg |
| 11 | `IDC_BUTTON_MSHOP_MYALL_LEFT` (`0x1A20000C`) | pager | Owned-list pager back wraps, gated by `+0x112` and a nonempty owned-row vector; no wire (P1 pin). | VERIFIED: seam `music_shop_myall_left_wraps_and_right_clamps_across_owned_pages` + `music_shop_myall_pager_is_gated_while_a_download_runs` |
| 12 | `IDC_BUTTON_MSHOP_MYALL_RIGHT` (`0x1A20000D`) | pager | Owned-list pager forward clamps at the last page under the same gates; no wire (P1 pin). | VERIFIED: seam `music_shop_myall_left_wraps_and_right_clamps_across_owned_pages` + `music_shop_myall_pager_is_gated_while_a_download_runs` |
| 13 | `IDC_BUTTON_MSHOP_DOWN_START` (`0x1A20000E`) | button | Download face: case body `VA 0x4c8178..0x4c8240` returns while the scene word `+0x448` is `1` or the transfer probe `FUN_004f7a10` (word at `+0x58`) is nonzero; with a nonempty queue it clears `+0x4e8`, refreshes the face, turns both progress plates `0x1a500022`/`0x1a500023` off, starts the worker thread through `FUN_004f9410` and sets `+0x448` back to `1`. No wire read or write | VERIFIED: tier3_live_musicshop_download_confirm_and_cancel_from_boot (Tier 3; staged DOWN_START rect arms the queue and repaints the progress face) — settled in wave 47 (`musicshop-live-guards`, e894712c) |
| 14 | `IDC_BUTTON_MSHOP_DOWN_CANCEL` (`0x1A20000F`) | button | Cancel: case body `VA 0x4c8240..0x4c8271` asks the same probe and answers only while a transfer stands, posting UI type `2` under this code with the CP949 `다운로드를 취소하시겠습니까?` at `VA 0x64a710` (file `0x24a710`). The press itself does not clear the queue; the confirmed press lives in the message arm | VERIFIED: tier3_live_musicshop_download_confirm_and_cancel_from_boot (Tier 3; staged DOWN_CANCEL rect asks, the confirmed press clears the queue) — settled in wave 47 (`musicshop-live-guards`, e894712c) |
| 15 | `IDC_BUTTON_MSHOP_MS_NEW` (`0x1A201010`) | tab / toggle | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 16 | `IDC_BUTTON_MSHOP_MS_GOLD` (`0x1A201011`) | tab / toggle | Tier selector, GOLD (`code - 0x1a201010` = 1): the family branch (codes `0x1a201010..0x1a201015`, upper bound compare at `VA 0x4c801b`) writes `1` to `+0x53c`, zeroes `0x18` bytes at `+0x194`, clears both plates and the six rank-header frames, frames the six tier buttons, stores `code - 0x1a201010` at the tier word `+0x14e` (the word index of byte `+0x538`), zeroes the page word `+0x9c` and the search flag `+0x220`, frames the four box plates at tier `+ 1` and rebuilds rows. The caption arm `FUN_004ca820` (VA `0x4ca820`, file `0xca820`) paints one of five literals at mask `0xfff9` — GOLD `0x24a7ac`, BLACK `0x24a78c`, BLUE `0x24a76c`, RED `0x24a748`, SILVER `0x24a730`. No wire frame | VERIFIED: live_music_shop_tier_buttons_rebuild_the_rows_from_boot (Tier 3; staged GOLD rect rebuilds the rows, wire quiet) — guard from #1210 (`9ea11b64`); row settled in wave 58 (`musicshop-live-guards-4b`, fd319e6f) |
| 17 | `IDC_BUTTON_MSHOP_MS_BLACK` (`0x1A201012`) | tab / toggle | Tier selector, BLACK (`code - 0x1a201010` = 2): same family arm as ord 16, storing `2` at `+0x14e` and painting the `0x24a78c` caption | VERIFIED: live_music_shop_tier_buttons_rebuild_the_rows_from_boot (Tier 3; same leg, BLACK rect) — guard from #1210 (`9ea11b64`); row settled in wave 58 (`musicshop-live-guards-4b`, fd319e6f) |
| 18 | `IDC_BUTTON_MSHOP_MS_BLUE` (`0x1A201013`) | tab / toggle | Tier selector, BLUE (`code - 0x1a201010` = 3): same family arm, storing `3` and painting the `0x24a76c` caption | VERIFIED: live_music_shop_tier_buttons_rebuild_the_rows_from_boot (Tier 3; same leg, BLUE rect) — guard from #1210 (`9ea11b64`); row settled in wave 58 (`musicshop-live-guards-4b`, fd319e6f) |
| 19 | `IDC_BUTTON_MSHOP_MS_RED` (`0x1A201014`) | tab / toggle | Tier selector, RED (`code - 0x1a201010` = 4): same family arm, storing `4` and painting the `0x24a748` caption | VERIFIED: live_music_shop_tier_buttons_rebuild_the_rows_from_boot (Tier 3; same leg, RED rect) — guard from #1210 (`9ea11b64`); row settled in wave 58 (`musicshop-live-guards-4b`, fd319e6f) |
| 20 | `IDC_BUTTON_MSHOP_MS_SILVER` (`0x1A201015`) | tab / toggle | Tier selector, SILVER (`code - 0x1a201010` = 5, the upper bound of the family): same family arm, storing `5` and painting the `0x24a730` caption | VERIFIED: live_music_shop_tier_buttons_rebuild_the_rows_from_boot (Tier 3; same leg, SILVER rect) — guard from #1210 (`9ea11b64`); row settled in wave 58 (`musicshop-live-guards-4b`, fd319e6f) |
| 21 | `IDC_BUTTON_MSHOP_MY_TITLE` (`0x1A200016`) | button | Flips owned direction word `+0x370+0*4` on every press; re-sorts owned rows; no wire (P1 pin) | VERIFIED: seams `music_shop_my_title_sort_toggles_direction_on_the_second_press`, `music_shop_owned_header_flips_the_new_keys_direction_word`; OPEN: initial config-sourced word (`FUN_004d6930(0)`) |
| 22 | `IDC_BUTTON_MSHOP_MY_PLAYTIME` (`0x1A200017`) | button | Flips owned direction word `+0x370+1*4` on every press; no wire (P1 pin) | VERIFIED: seam `music_shop_owned_header_flips_the_new_keys_direction_word`; OPEN: playtime field source and initial word |
| 23 | `IDC_BUTTON_MSHOP_MY_DOWNSTATUS` (`0x1A200018`) | button | Flips owned direction word `+0x370+2*4` on every press; no wire (P1 pin) | VERIFIED: seam `music_shop_owned_header_flips_the_new_keys_direction_word`; OPEN: download-date field source and initial word |
| 24 | `IDC_TEXT_MSHOP_MGAME_MONEY` (`0x1A400019`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 25 | `IDC_TEXT_MSHOP_O2JAM_MONEY` (`0x1A40001A`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 26 | `IDC_TEXT_MSHOP_DN_CURRENTMUSIC` (`0x1A40001B`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 27 | `IDC_TEXT_MSHOP_DN_SPEED` (`0x1A40001C`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 28 | `IDC_TEXT_MSHOP_DN_LEFTTIME` (`0x1A40001D`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 29 | `IDC_TEXT_MSHOP_DN_TOTALSTATUS` (`0x1A40001E`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 30 | `IDC_TEXT_MSHOP_DN_TOTALLEFTTIME` (`0x1A40001F`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 31 | `IDC_TEXT_MSHOP_DN_TOTAL_SIZE` (`0x1A400020`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 32 | `IDC_TEXT_MSHOP_DN_STATUS` (`0x1A400021`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 33 | `IDC_IMAGE_MSHOP_DN_CUR_PROGRESS` (`0x1A500022`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 34 | `IDC_IMAGE_MSHOP_DN_TOTAL_PROGRESS` (`0x1A500023`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 35 | `IDC_IMAGE_MSHOP_DN_PROG_ANI` (`0x1A500024`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 36 | `IDC_IMAGE_MSHOP_MS_ALL_LPAGECNT_10` (`0x1A500025`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 37 | `IDC_IMAGE_MSHOP_MS_ALL_LPAGECNT_1` (`0x1A500026`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 38 | `IDC_IMAGE_MSHOP_MS_ALL_RPAGECNT_10` (`0x1A500027`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 39 | `IDC_IMAGE_MSHOP_MS_ALL_RPAGECNT_1` (`0x1A500028`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 40 | `IDC_IMAGE_MSHOP_MY_ALL_LPAGECNT_10` (`0x1A500029`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 41 | `IDC_IMAGE_MSHOP_MY_ALL_LPAGECNT_1` (`0x1A50002A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 42 | `IDC_IMAGE_MSHOP_MY_ALL_RPAGECNT_10` (`0x1A50002B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 43 | `IDC_IMAGE_MSHOP_MY_ALL_RPAGECNT_1` (`0x1A50002C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 44 | `IDC_BUTTON_MS_EX_1` (`0x1A01802D`) | row panel (SET parent) | Song row 1 hit area; stages the cart row, no buy wire on the pick. | OPEN: live row-click + cart leg; seam music_shop_row_pick_feedback_stages_cart_without_a_buy_wire (Tier 0) |
| 45 | `IDC_BUTTON_MS_EX_2` (`0x1A01802E`) | row panel (SET parent) | Song row 2 hit area; stages the cart row, no buy wire on the pick. | OPEN: live row-click + cart leg; seam music_shop_row_pick_feedback_stages_cart_without_a_buy_wire (Tier 0) |
| 46 | `IDC_BUTTON_MS_EX_3` (`0x1A01802F`) | row panel (SET parent) | Song row 3 hit area; stages the cart row, no buy wire on the pick. | OPEN: live row-click + cart leg; seam music_shop_row_pick_feedback_stages_cart_without_a_buy_wire (Tier 0) |
| 47 | `IDC_BUTTON_MS_EX_4` (`0x1A018030`) | row panel (SET parent) | Song row 4 hit area; stages the cart row, no buy wire on the pick. | OPEN: live row-click + cart leg; seam music_shop_row_pick_feedback_stages_cart_without_a_buy_wire (Tier 0) |
| 48 | `IDC_BUTTON_MS_EX_5` (`0x1A018031`) | row panel (SET parent) | Song row 5 hit area; stages the cart row, no buy wire on the pick. | OPEN: live row-click + cart leg; seam music_shop_row_pick_feedback_stages_cart_without_a_buy_wire (Tier 0) |
| 49 | `IDC_IMAGE_MMS_BACK` (`0x1A500032`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 50 | `IDC_IMAGE_MMS_IMAGE` (`0x1A500033`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 51 | `IDC_IMAGE_MMS_NEW` (`0x1A500034`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 52 | `IDC_IMAGE_MMS_COLOR` (`0x1A500035`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 53 | `IDC_TEXT_MMS_TITLE` (`0x1A400036`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 54 | `IDC_TEXT_MMS_ISBUY` (`0x1A400037`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 55 | `IDC_TEXT_MMS_ARTIST` (`0x1A400038`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 56 | `IDC_TEXT_MMS_EDITOR` (`0x1A400039`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 57 | `IDC_TEXT_MMS_GENRE` (`0x1A40003A`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 58 | `IDC_TEXT_MMS_BPM` (`0x1A40003B`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 59 | `IDC_TEXT_MMS_DIFF` (`0x1A40003C`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 60 | `IDC_IMAGE_MMS_GEM` (`0x1A50003D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 61 | `IDC_TEXT_MMS_RATE_GEMPRICE` (`0x1A40003E`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 62 | `IDC_IMAGE_MMS_GEMARROW` (`0x1A50003F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 63 | `IDC_TEXT_MMS_GEM_PRICE` (`0x1A400040`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 64 | `IDC_IMAGE_MMS_GEM_BUY` (`0x1A200041`) | button (row clone) | Per-row buy control: the `0x200` family is a button despite the authored `IMAGE_` name; stages the bag and invokes BUYITEM with no wire (P2 pin). | VERIFIED: seam `music_shop_row_buy_adds_the_catalog_song_and_invokes_buyitem`; OPEN: live row-buy tap (real rect tiling) + gateway leg |
| 65 | `IDC_IMAGE_MMS_WON` (`0x1A500042`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 66 | `IDC_TEXT_MMS_RATE_WONPRICE` (`0x1A400043`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 67 | `IDC_IMAGE_MMS_WONARROW` (`0x1A500044`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 68 | `IDC_TEXT_MMS_WON_PRICE` (`0x1A400045`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 69 | `IDC_IMAGE_MMS_WON_BUY` (`0x1A200046`) | button (row clone) | Per-row buy control: the `0x200` family is a button despite the authored `IMAGE_` name; stages the bag and invokes BUYITEM with no wire (P2 pin). | VERIFIED: seam `music_shop_row_buy_adds_the_catalog_song_and_invokes_buyitem`; OPEN: live row-buy tap (real rect tiling) + gateway leg |
| 70 | `IDC_BUTTON_MY_EX1` (`0x1A019047`) | row panel (SET parent) | Owned row 1 hit area; CHECK/COLOR/TITLE/TIME/DOWNSTATUS clones expand per row. | OPEN: live owned-row click leg; seam music_shop_my_title_sort_orders_owned_rows_and_clears_marks (Tier 0) |
| 71 | `IDC_BUTTON_MY_EX2` (`0x1A019048`) | row panel (SET parent) | Owned row 2 hit area; CHECK/COLOR/TITLE/TIME/DOWNSTATUS clones expand per row. | OPEN: live owned-row click leg; seam music_shop_my_title_sort_orders_owned_rows_and_clears_marks (Tier 0) |
| 72 | `IDC_BUTTON_MY_EX3` (`0x1A019049`) | row panel (SET parent) | Owned row 3 hit area; CHECK/COLOR/TITLE/TIME/DOWNSTATUS clones expand per row. | OPEN: live owned-row click leg; seam music_shop_my_title_sort_orders_owned_rows_and_clears_marks (Tier 0) |
| 73 | `IDC_BUTTON_MY_EX4` (`0x1A01904A`) | row panel (SET parent) | Owned row 4 hit area; CHECK/COLOR/TITLE/TIME/DOWNSTATUS clones expand per row. | OPEN: live owned-row click leg; seam music_shop_my_title_sort_orders_owned_rows_and_clears_marks (Tier 0) |
| 74 | `IDC_BUTTON_MY_EX5` (`0x1A01904B`) | row panel (SET parent) | Owned row 5 hit area; CHECK/COLOR/TITLE/TIME/DOWNSTATUS clones expand per row. | OPEN: live owned-row click leg; seam music_shop_my_title_sort_orders_owned_rows_and_clears_marks (Tier 0) |
| 75 | `IDC_BUTTON_MY_EX6` (`0x1A01904C`) | row panel (SET parent) | Owned row 6 hit area; CHECK/COLOR/TITLE/TIME/DOWNSTATUS clones expand per row. | OPEN: live owned-row click leg; seam music_shop_my_title_sort_orders_owned_rows_and_clears_marks (Tier 0) |
| 76 | `IDC_BUTTON_MY_EX7` (`0x1A01904D`) | row panel (SET parent) | Owned row 7 hit area; CHECK/COLOR/TITLE/TIME/DOWNSTATUS clones expand per row. | OPEN: live owned-row click leg; seam music_shop_my_title_sort_orders_owned_rows_and_clears_marks (Tier 0) |
| 77 | `IDC_BUTTON_MY_EX8` (`0x1A01904E`) | row panel (SET parent) | Owned row 8 hit area; CHECK/COLOR/TITLE/TIME/DOWNSTATUS clones expand per row. | OPEN: live owned-row click leg; seam music_shop_my_title_sort_orders_owned_rows_and_clears_marks (Tier 0) |
| 78 | `IDC_BUTTON_MY_EX9` (`0x1A01904F`) | row panel (SET parent) | Owned row 9 hit area; CHECK/COLOR/TITLE/TIME/DOWNSTATUS clones expand per row. | OPEN: live owned-row click leg; seam music_shop_my_title_sort_orders_owned_rows_and_clears_marks (Tier 0) |
| 79 | `IDC_BUTTON_MY_EX10` (`0x1A019050`) | row panel (SET parent) | Owned row 10 hit area; CHECK/COLOR/TITLE/TIME/DOWNSTATUS clones expand per row. | OPEN: live owned-row click leg; seam music_shop_my_title_sort_orders_owned_rows_and_clears_marks (Tier 0) |
| 80 | `IDC_BUTTON_MY_EX11` (`0x1A019051`) | row panel (SET parent) | Owned row 11 hit area; CHECK/COLOR/TITLE/TIME/DOWNSTATUS clones expand per row. | OPEN: live owned-row click leg; seam music_shop_my_title_sort_orders_owned_rows_and_clears_marks (Tier 0) |
| 81 | `IDC_BUTTON_MY_EX12` (`0x1A019052`) | row panel (SET parent) | Owned row 12 hit area; CHECK/COLOR/TITLE/TIME/DOWNSTATUS clones expand per row. | OPEN: live owned-row click leg; seam music_shop_my_title_sort_orders_owned_rows_and_clears_marks (Tier 0) |
| 82 | `IDC_IMAGE_MMY_CHECK` (`0x1A500053`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 83 | `IDC_IMAGE_MMY_COLOR` (`0x1A500054`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 84 | `IDC_TEXT_MMY_TITLE` (`0x1A400055`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 85 | `IDC_TEXT_MMY_TIME` (`0x1A400056`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 86 | `IDC_IMAGE_MMY_DOWNSTATUS` (`0x1A500057`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 87 | `IDC_IMAGE_MSHOP_MYCART_POS` (`0x1A600058`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 88 | `IDC_IMAGE_MSHOP_DOWN_POS` (`0x1A600059`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 89 | `IDC_IMAGE_NSHOP_MYCART_BACK` (`0x1A50005A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 90 | `IDC_TEXT_MSHOP_CART_GEMMONEY` (`0x1A50005B`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 91 | `IDC_TEXT_MSHOP_CART_MCASH` (`0x1A50005C`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 92 | `IDC_BUTTON_MSHOP_BUYITEM` (`0x1A20005D`) | button | After web-busy, bag-count, cash and gem gates, writes mode `+0x14D=1` and sends ONE empty 5015 through vtable `+0x5C` (P2 pin, VA `0x4c8505`/file `0xc8505`); no 5010 on this press. | VERIFIED: seams `music_shop_row_pick_stages_the_cart_and_cart_buy_sends_one_empty_5015`, `a_music_shop_cart_buy_sends_one_empty_5015_after_the_checkout_ladder`, Tier 3 `live_music_shop_buy_sends_one_5015_and_sort_pager_stay_wire_quiet`; OPEN: qualified exe payment tap and 5011 verdict |
| 93 | `IDC_BUTTON_MSHOP_MYCART_LEFT` (`0x1A20005E`) | pager | Cart pager back: case body `VA 0x4ca29d..0x4ca2fc` steps only while the cart page `+0x4ec` and the cart-face flag `+0x4e8` are both nonzero, to `(page - 1 + count) % count` with the count at `+0x4f0`, and always ends in the cart refresh `FUN_004cf960` | VERIFIED: tier3_live_musicshop_cart_pager_wraps_left_and_clamps_right_from_boot (Tier 3; a ten-song cart wraps back from the first page) — settled in wave 50 (`musicshop-live-guards-2`, 1937b615) |
| 94 | `IDC_BUTTON_MSHOP_MYCART_RIGHT` (`0x1A20005F`) | pager | Cart pager forward: case body `VA 0x4ca301..0x4ca375` asks the bag helper `FUN_0053bbb0` for a nonempty cart first and steps to `page + 1` only while that sum stays below the count with the face flag set; there is no forward wrap. Same final refresh | VERIFIED: tier3_live_musicshop_cart_pager_wraps_left_and_clamps_right_from_boot (Tier 3; last page clamps) — settled in wave 50 (`musicshop-live-guards-2`, 1937b615) |
| 95 | `IDC_BUTTON_MSHOP_CART_EX1` (`0x1A01B060`) | row panel (SET parent) | Cart row 1: the dispatcher admits the five cart codes `0x1a01b060..0x1a01b064` (lower compare against `0x1a01b060` at VA `0x4c7ff6`, file `0xc7ff6`; upper bound `0x1a01b065`) and sends every one of them to the case at `VA 0x4c8663`, which resolves the pressed control, reads the resolved row's word `+0x68` and halfword `+0x64`, folds the pair into the cart through `FUN_0053b9b0` and refreshes with `FUN_004cf960`. No price read, wallet write or wire frame | VERIFIED: tier3_live_musicshop_cart_row_removes_the_picked_song_from_boot (Tier 3; a picked row fills the cart, the staged first cart rect drops that song) — settled in wave 47 (`musicshop-live-guards`, e894712c) |
| 96 | `IDC_BUTTON_MSHOP_CART_EX2` (`0x1A01B061`) | row panel (SET parent) | Cart row 2: same case and fold as ord 95 (one admitted range `0x1a01b060..0x1a01b064`, one case at `VA 0x4c8663`); the cart keeps one-based slot labels over five-song pages | VERIFIED: tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot (Tier 3; five cart cells filled, slot 2 drops its song wire-quiet) — settled in wave 56 (`musicshop-live-guards-3`) |
| 97 | `IDC_BUTTON_MSHOP_CART_EX3` (`0x1A01B062`) | row panel (SET parent) | Cart row 3: same case as ord 95; no price read, wallet write or wire frame | VERIFIED: tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot (Tier 3; slot 3 half of the same leg) — settled in wave 56 (`musicshop-live-guards-3`) |
| 98 | `IDC_BUTTON_MSHOP_CART_EX4` (`0x1A01B063`) | row panel (SET parent) | Cart row 4: same case as ord 95; no price read, wallet write or wire frame | VERIFIED: tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot (Tier 3; slot 4 half of the same leg; `cart row 4 must drop its staged song`) — settled in wave 56 (`musicshop-live-guards-3`) |
| 99 | `IDC_BUTTON_MSHOP_CART_EX5` (`0x1A01B064`) | row panel (SET parent) | Cart row 5: same case as ord 95, and the last code of the admitted range; no price read, wallet write or wire frame | VERIFIED: tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot (Tier 3; slot 5 half of the same leg) — settled in wave 56 (`musicshop-live-guards-3`) |
| 100 | `IDC_TEXT_MSHOP_CART_NUM` (`0x1A400065`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 101 | `IDC_IMAGE_MSHOP_CART_TYPE` (`0x1A500066`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 102 | `IDC_TEXT_MSHOP_CART_ITEMNAME` (`0x1A400067`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 103 | `IDC_TEXT_MSHOP_CART_PRICE` (`0x1A400068`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 104 | `IDC_IMAGE_MSHOP_CART_DELETE` (`0x1A500069`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 105 | `IDC_IMAGE_MSHOP_CART_CUR_P10` (`0x1A50006A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 106 | `IDC_IMAGE_MSHOP_CART_CUR_P1` (`0x1A50006B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 107 | `IDC_IMAGE_MSHOP_CART_TOT_P10` (`0x1A50006C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 108 | `IDC_IMAGE_MSHOP_CART_TOT_P1` (`0x1A50006D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 109 | `IDC_IMAGE_MSHOP_LIGHTBOARD` (`0x1A50006E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 110 | `IDC_IMAGE_MSHOP_TOOLTIP` (`0x1A50006F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 111 | `IDC_TEXT_MSHOP_TOOLTIP` (`0x1A400070`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 112 | `IDC_TEXT_MSHOP_NOTBUY_TOTAL` (`0x1A400071`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 113 | `IDC_TEXT_MSHOP_BUY_TOTAL` (`0x1A400072`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 114 | `IDC_BUTTON_MSHOP_GIFTITEM` (`0x1A200073`) | button | Gift checkout: case body `VA 0x4c850f..0x4c865e` asks the sheet-busy helper, needs a nonempty bag before and after the cart refresh, then runs the BUYITEM ladder — two cash comparisons against the globals `0x768b4c`/`0x768b50`/`0x768b54` and one gem comparison against `0x768b44`. A failed cash pair posts the notice at `0x648b38`; a failed gem comparison posts the `0x64a66c` literal and clears the bag totals. On approval it writes mode `2` to `+0x534` (BUYITEM writes `1`) and sends ONE empty 5015 (`0x1397`) through vtable `+0x5c`; no 5010 rides this press | VERIFIED: tier3_live_musicshop_gift_item_sends_one_5015_as_mode_two_from_boot (Tier 3; funded wallet plus a priced bag → mode 2 and one 5015) — settled in wave 50 (`musicshop-live-guards-2`, 1937b615) |
| 115 | `IDC_BUTTON_MSHOP_SHOWALL` (`0x1A502074`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 116 | `IDC_BUTTON_MSHOP_SHOWNOTBUY` (`0x1A502075`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA click dispatch plus Tier 3 click from boot; rig capture if no handler |
| 117 | `IDC_IMAGE_MSHOP_TABDOWN` (`0x1A600076`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 118 | `IDC_IMAGE_MSHOP_TABDELETE` (`0x1A600077`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 119 | `IDC_IMAGE_MSHOP_TABDELETE_BACK` (`0x1A500078`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 120 | `IDC_IMAGE_MSHOP_MUSICDELETE_BASE` (`0x1A500079`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 121 | `IDC_BUTTON_MSHOP_MUSICDELETE` (`0x1A20007A`) | button | Delete: case body `VA 0x4ca530..0x4ca56f` is refused while the scene word `+0x448` is `1` and asks only when the selection count (`FUN_004fbd10` over `+0x88`/`+0x8c`, stride `8`) is nonzero, posting UI type `2` under this code with the CP949 `선택한 파일을 지우겠습니까?` at file `0x24a5d4`. The arm deletes nothing and sends no frame. DOWN_START and MUSICDELETE sit on one native rect `(699,312,82,24)`, so the shell resolves a DOWN_START first hit to MUSICDELETE while the delete face is active; the tab arm `FUN_004c7d50` (VA `0x4c7d50`, file `0xc7d50`) clears `+0x90` on both tab codes `0x1a600076`/`0x1a600077` and switches the board selector `0x77a868 + 0x94` to `0` for the managed tab (clearing marks) and `1` for the server tab | VERIFIED: tier3_live_musicshop_music_delete_asks_then_clears_owned_marks_from_boot (Tier 3; first press asks, second clears the marks) — settled in wave 56 (`musicshop-live-guards-3`) |
| 122 | `IDC_EDIT_MSHOP_SEARCH` (`0x1A30007B`) | edit / key-path | No dispatch case; the SEARCH arm reads its text out of state `+0x1ac` through `FUN_00517fb0` (`VA 0x517fb0`, file `0x117fb0`). Typed draft and filtered rows answer from boot. | DONE: Tier 3 `tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot` (`docs/parity/musicshop-live-input-statics.md`) |
| 123 | `IDC_BUTTON_MSHOP_SEARCH` (`0x1A20007C`) | button | Local list filter over the `0x1b4`-stride catalog; sets page byte `0x9c` to 0 and the search flag at byte `0x220`; no wire frame. | DONE: Tier 3 `live_music_shop_search_and_cashfillup_presses_follow_the_exe_arms_tier3`, `tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot` |
| 124 | `IDC_BUTTON_MSHOP_TOP100` (`0x1A20007D`) | button | Opens the TOP100 arm; eight staged rects answer presses, standings unpinned (#179). | OPEN: live standings capture; seam music_shop_top100_arm_stages_eight_rects_and_answer_each_press (Tier 0) |
| 125 | `IDC_BUTTON_MSHOP_MS_3KEY` (`0x1A20007E`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA sort/filter dispatch plus Tier 3 press; seam music_shop_sort_and_pager_answer_their_staged_buttons (Tier 0) |
| 126 | `IDC_BUTTON_MSHOP_MS_7KEY` (`0x1A20007F`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA sort/filter dispatch plus Tier 3 press; seam music_shop_sort_and_pager_answer_their_staged_buttons (Tier 0) |
| 127 | `IDC_BUTTON_MSHOP_MS_TITLE` (`0x1A200080`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA sort/filter dispatch plus Tier 3 press; seam music_shop_sort_and_pager_answer_their_staged_buttons (Tier 0) |
| 128 | `IDC_BUTTON_MSHOP_MS_DIFF` (`0x1A200081`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA sort/filter dispatch plus Tier 3 press; seam music_shop_sort_and_pager_answer_their_staged_buttons (Tier 0) |
| 129 | `IDC_BUTTON_MSHOP_MS_BPM` (`0x1A200082`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA sort/filter dispatch plus Tier 3 press; seam music_shop_sort_and_pager_answer_their_staged_buttons (Tier 0) |
| 130 | `IDC_BUTTON_MSHOP_MS_PRICE` (`0x1A200083`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA sort/filter dispatch plus Tier 3 press; seam music_shop_sort_and_pager_answer_their_staged_buttons (Tier 0) |
| 131 | `IDC_BUTTON_MSHOP_SELECTALL` (`0x1A200084`) | button | Mark all: case body `VA 0x4ca37a..0x4ca52b` is refused while `+0x448` marks a running transfer; it reads the mark-all state byte `+0x450` and calls `FUN_004cd310(1)` on zero or `FUN_004cd310(0)` otherwise, then writes each visible row's state through `FUN_004cbdd0` (state `0` walking the managed board's row vector, state `2` walking the server board's vector through `FUN_004fbd10`/`FUN_004fbd50`). No wire frame | VERIFIED: tier3_live_musicshop_select_all_marks_then_clears_owned_rows_from_boot (Tier 3; first press marks all twelve, second clears them) — settled in wave 50 (`musicshop-live-guards-2`, 1937b615) |
| 132 | `IDC_IMAGE_MSHOP_NOTICE_TEXT` (`0x1A500085`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 133 | `IDC_IMAGE_MSHOP_NOTICEBOARD` (`0x1A500086`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 134 | `IDC_BUTTON_MSHOP_CONFERENCE` (`0x1A200087`) | button | Case body `VA 0x4ca57a..0x4ca591` pushes four zero arguments and posts UI id `0x14` with no control code, no text and no gate. It reads no state and sends no wire frame | VERIFIED: tier3_live_musicshop_conference_posts_the_type_twenty_notice_from_boot (Tier 3; staged rect → id-`0x14` notice and a paint change) — settled in wave 56 (`musicshop-live-guards-3`) |
| 135 | `IDC_BUTTON_MSHOP_MESSENGER` (`0x1A200088`) | button | Case body `VA 0x4ca592..0x4ca6c8` runs the lamp helper `FUN_004d6890(0)` (`+0x45c = 0`, both lamps `0x1a500089`/`0x1a50008a` turned off), then picks one notice from the two words at `0x7684d8 + 8`/`+ 4`: id `0x15` when both are nonzero, the `0x647dc0` copy as type `2` under code `0x13200048` when `+8` is zero, else the `0x647e08` copy as type `1`. No wire frame | VERIFIED: tier3_live_musicshop_messenger_posts_both_pinned_branch_notices_from_boot (Tier 3; Disconnected and Loading staged, both pinned strings and their painted notice) — settled in wave 56 (`musicshop-live-guards-3`) |
| 136 | `IDC_IMAGE_MSHOP_MESSENGER_ALRAM` (`0x1A500089`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 137 | `IDC_IMAGE_MSHOP_MESSENGER_ALRAM1` (`0x1A50008A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |

Input edges with no matching ControlList entry:

| Edge | Exe behavior pin | Status |
|---|---|---|
| Music-shop sort direction and pager pairing | Direction words flip on every header press (`+0x370` owned, `+0x194` six rank headers); MSALL/MYALL left wraps, right clamps; all four pager arms and both sort helpers stay wire-quiet (P1 pin in `findings-lanking.md`). | VERIFIED: seams `music_shop_owned_header_flips_the_new_keys_direction_word`, `music_shop_rank_header_flips_its_direction_word_on_repeat`, `music_shop_msall_left_wraps_and_right_clamps_without_a_wire`, Tier 3 wire-quiet leg; OPEN: initial config-sourced word and a board-visible rank press capture |
| TOP100 standings contents | Eight chrome rects answer presses; standings unpinned (#179). | OPEN: capture with a 5011 rank reply; seam music_shop_top100_arm_stages_eight_rects_and_answer_each_press (Tier 0) |

## Options

The ControlList defines three option sheets (`DIALOG_OPTION_KEY`,
`DIALOG_OPTION_SOUND`, `DIALOG_OPTION_GAME`); there is no combined
`STATE_OPTION` block. Each sheet is censused below.

### Options / Key sheet

Source: `BOUND "Dialog_Option_*.bnd"` in the pinned `ControlList_Interface.txt`
(lines 1242–1277; 26 entries / 25 rects). Ordinals are `(code & 0xFFF) - 1`.
Sheet order and tab pins: `docs/options.md`; #314 key capture, hover ink, and click dispatch are now VERIFIED from Room and Planet by Tier 3 legs.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_OPTION_KEY` (`0x25000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_DOPTION_1` (`0x25100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_IMAGE_DOPTION_KEY_BACK` (`0x25500002`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 2 | `IDC_BUTTON_DOPTION_3KEY` (`0x25201003`) | tab / toggle | Key tab 3K selector; switches the staged-code family (#18). | `VERIFIED: options_key_tab_and_cell_clicks_keep_exe_dispatch_from_both_entries (Tier 3) (both entries; key-test gate included)` |
| 3 | `IDC_BUTTON_DOPTION_7KEY` (`0x25201004`) | tab / toggle | Key tab 7K selector; switches the staged-code family (#18). | `VERIFIED: options_key_tab_and_cell_clicks_keep_exe_dispatch_from_both_entries (Tier 3) (both entries; key-test gate included)` |
| 4 | `IDC_BUTTON_DOPTION_KEYTEST` (`0x2520A005`) | tab / toggle | Key-test checkbox; checked state paints the key-down bodies (#845). | `VERIFIED for the on/off click gate: options_key_tab_and_cell_clicks_keep_exe_dispatch_from_both_entries (Tier 3); OPEN: key-down pad lighting, no exe cue id pinned (next step: Wine cue capture)` |
| 5 | `IDC_IMAGE_DOPTION_3KEYSELECT` (`0x25500006`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 6 | `IDC_IMAGE_DOPTION_KEYSELECT` (`0x25500007`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 7 | `IDC_BUTTON_DOPTION_3KEY_1` (`0x25209008`) | tab / toggle | 3K lane 1 rebind cell; mapped press writes the 3K bind table (#18). | `VERIFIED: live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3) (all 3K/7K lanes; mapped DIK writes, unmapped DIK eaten)` |
| 8 | `IDC_BUTTON_DOPTION_3KEY_2` (`0x25209009`) | tab / toggle | 3K lane 2 rebind cell; mapped press writes the 3K bind table (#18). | `VERIFIED: live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3) (all 3K/7K lanes; mapped DIK writes, unmapped DIK eaten)` |
| 9 | `IDC_BUTTON_DOPTION_3KEY_3` (`0x2520900A`) | tab / toggle | 3K lane 3 rebind cell; mapped press writes the 3K bind table (#18). | `VERIFIED: live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3) (all 3K/7K lanes; mapped DIK writes, unmapped DIK eaten)` |
| 10 | `IDC_BUTTON_DOPTION_3KEY_4` (`0x2520900B`) | tab / toggle | 3K lane 4 rebind cell; mapped press writes the 3K bind table (#18). | `VERIFIED: live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3) (all 3K/7K lanes; mapped DIK writes, unmapped DIK eaten)` |
| 11 | `IDC_BUTTON_DOPTION_KEY1` (`0x2520900C`) | tab / toggle | 7K lane 1 rebind cell; mapped press writes the 7K bind table (#18). | `VERIFIED: live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3) (all 3K/7K lanes; mapped DIK writes, unmapped DIK eaten)` |
| 12 | `IDC_BUTTON_DOPTION_KEY2` (`0x2520900D`) | tab / toggle | 7K lane 2 rebind cell; mapped press writes the 7K bind table (#18). | `VERIFIED: live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3) (all 3K/7K lanes; mapped DIK writes, unmapped DIK eaten)` |
| 13 | `IDC_BUTTON_DOPTION_KEY3` (`0x2520900E`) | tab / toggle | 7K lane 3 rebind cell; mapped press writes the 7K bind table (#18). | `VERIFIED: live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3) (all 3K/7K lanes; mapped DIK writes, unmapped DIK eaten)` |
| 14 | `IDC_BUTTON_DOPTION_KEY4` (`0x2520900F`) | tab / toggle | 7K lane 4 rebind cell; mapped press writes the 7K bind table (#18). | `VERIFIED: live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3) (all 3K/7K lanes; mapped DIK writes, unmapped DIK eaten)` |
| 15 | `IDC_BUTTON_DOPTION_KEY5` (`0x25209010`) | tab / toggle | 7K lane 5 rebind cell; mapped press writes the 7K bind table (#18). | `VERIFIED: live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3) (all 3K/7K lanes; mapped DIK writes, unmapped DIK eaten)` |
| 16 | `IDC_BUTTON_DOPTION_KEY6` (`0x25209011`) | tab / toggle | 7K lane 6 rebind cell; mapped press writes the 7K bind table (#18). | `VERIFIED: live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3) (all 3K/7K lanes; mapped DIK writes, unmapped DIK eaten)` |
| 17 | `IDC_BUTTON_DOPTION_KEY7` (`0x25209012`) | tab / toggle | 7K lane 7 rebind cell; mapped press writes the 7K bind table (#18). | `VERIFIED: live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3) (all 3K/7K lanes; mapped DIK writes, unmapped DIK eaten)` |
| 18 | `IDC_IMAGE_DOPTION_3KEYDOWN` (`0x25500013`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 19 | `IDC_IMAGE_DOPTION_KEYDOWN` (`0x25500014`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 20 | `IDC_BUTTON_DOPTION_DEFAULT` (`0x25200015`) | button | Restores the tab defaults; SAVE rejects zero/duplicate binds (#18). | OPEN: live press + ini leg; seam options_default_restores_the_exe_defaults_per_tab (Tier 0) |
| 21 | `IDC_BUTTON_DOPTION_SAVE` (`0x25200016`) | button | Commits option.ini beside the install root (#18). | `VERIFIED for the open-dialog click: options_key_tab_and_cell_clicks_keep_exe_dispatch_from_both_entries (Tier 3); OPEN: ini commit in a live boot (next step: stage a writable install root)` |
| 22 | `IDC_BUTTON_DOPTION_EXIT` (`0x25200017`) | button | Closes without saving; Escape also closes (#18). | `VERIFIED: options_key_tab_and_cell_clicks_keep_exe_dispatch_from_both_entries (Tier 3) from both entries (Escape closes through the dialog owner)` |
| 23 | `IDC_BUTTON_DOPTION_SOUNDSET` (`0x25600018`) | button | Switches to the Sound tab at the staged rect (#854). | `VERIFIED: options_key_tab_and_cell_clicks_keep_exe_dispatch_from_both_entries (Tier 3) from both entries` |
| 24 | `IDC_BUTTON_DOPTION_GAMESET` (`0x25600019`) | button | Switches to the Game tab at the staged rect (#854). | `VERIFIED: options_key_tab_and_cell_clicks_keep_exe_dispatch_from_both_entries (Tier 3) from both entries` |

### Options / Sound sheet

Source: `BOUND "Dialog_Option_*.bnd"` in the pinned `ControlList_Interface.txt`
(lines 1281–1308; 23 entries / 22 rects). Ordinals are `(code & 0xFFF) - 1`.
Sheet order and tab pins: `docs/options.md`; #314 key capture, hover ink, and click dispatch are now VERIFIED from Room and Planet by Tier 3 legs.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_OPTION_SOUND` (`0x26000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_DOPTIONSOUND` (`0x26100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_DOPTIONSOUND_BGDOWN` (`0x26200002`) | button | Volume step ±4 in 0..255; first pair moves GameBGVolume and BGVolume together (#712). | OPEN: live slider click + ini leg (#314); seam options_sound_tab_steps_move_volumes_with_exe_bounds (Tier 0) |
| 2 | `IDC_BUTTON_DOPTIONSOUND_BGUP` (`0x26200003`) | button | Volume step ±4 in 0..255; first pair moves GameBGVolume and BGVolume together (#712). | OPEN: live slider click + ini leg (#314); seam options_sound_tab_steps_move_volumes_with_exe_bounds (Tier 0) |
| 3 | `IDC_BUTTON_DOPTIONSOUND_GAMEALLDOWN` (`0x26200004`) | button | Volume step ±4 in 0..255; first pair moves GameBGVolume and BGVolume together (#712). | OPEN: live slider click + ini leg (#314); seam options_sound_tab_steps_move_volumes_with_exe_bounds (Tier 0) |
| 4 | `IDC_BUTTON_DOPTIONSOUND_GAMEALLUP` (`0x26200005`) | button | Volume step ±4 in 0..255; first pair moves GameBGVolume and BGVolume together (#712). | OPEN: live slider click + ini leg (#314); seam options_sound_tab_steps_move_volumes_with_exe_bounds (Tier 0) |
| 5 | `IDC_BUTTON_DOPTIONSOUND_GAMEMUSICDOWN` (`0x26200006`) | button | Volume step ±4 in 0..255; first pair moves GameBGVolume and BGVolume together (#712). | OPEN: live slider click + ini leg (#314); seam options_sound_tab_steps_move_volumes_with_exe_bounds (Tier 0) |
| 6 | `IDC_BUTTON_DOPTIONSOUND_GAMEMUSICUP` (`0x26200007`) | button | Volume step ±4 in 0..255; first pair moves GameBGVolume and BGVolume together (#712). | OPEN: live slider click + ini leg (#314); seam options_sound_tab_steps_move_volumes_with_exe_bounds (Tier 0) |
| 7 | `IDC_BUTTON_DOPTIONSOUND_GAMEKEYDOWN` (`0x26200008`) | button | Volume step ±4 in 0..255; first pair moves GameBGVolume and BGVolume together (#712). | OPEN: live slider click + ini leg (#314); seam options_sound_tab_steps_move_volumes_with_exe_bounds (Tier 0) |
| 8 | `IDC_BUTTON_DOPTIONSOUND_GAMEKEYUP` (`0x26200009`) | button | Volume step ±4 in 0..255; first pair moves GameBGVolume and BGVolume together (#712). | OPEN: live slider click + ini leg (#314); seam options_sound_tab_steps_move_volumes_with_exe_bounds (Tier 0) |
| 9 | `IDC_IMAGE_DOPTIONSOUND_BGEDGE` (`0x2650000A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 10 | `IDC_IMAGE_DOPTIONSOUND_GAMEALLEDGE` (`0x2650000B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 11 | `IDC_IMAGE_DOPTIONSOUND_GAMEMUSICEDGE` (`0x2650000C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 12 | `IDC_IMAGE_DOPTIONSOUND_GAMEKEYEDGE` (`0x2650000D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 13 | `IDC_IMAGE_DOPTIONSOUND_KEYSET` (`0x2660000E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 14 | `IDC_IMAGE_DOPTIONSOUND_GAMESET` (`0x2660000F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 15 | `IDC_BUTTON_DOPTIONSOUND_DEFAULT` (`0x26200010`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: live press + ini leg (#314); seam options_default_restores_the_exe_defaults_per_tab (Tier 0) |
| 16 | `IDC_BUTTON_DOPTIONSOUND_SAVE` (`0x26200011`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: live press + ini leg (#314); seam options_default_restores_the_exe_defaults_per_tab (Tier 0) |
| 17 | `IDC_BUTTON_DOPTIONSOUND_EXIT` (`0x26200012`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: live press + ini leg (#314); seam options_default_restores_the_exe_defaults_per_tab (Tier 0) |
| 18 | `IDC_IMAGE_DOPTIONSOUND_BGBAR` (`0x26500013`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 19 | `IDC_IMAGE_DOPTIONSOUND_GAMEALLBAR` (`0x26500014`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 20 | `IDC_IMAGE_DOPTIONSOUND_GAMEMUSICBAR` (`0x26500015`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 21 | `IDC_IMAGE_DOPTIONSOUND_GAMEKEYBAR` (`0x26500016`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |

### Options / Game sheet

Source: `BOUND "Dialog_Option_*.bnd"` in the pinned `ControlList_Interface.txt`
(lines 1611–1639; 24 entries / 23 rects). Ordinals are `(code & 0xFFF) - 1`.
Sheet order and tab pins: `docs/options.md`; #314 key capture, hover ink, and click dispatch are now VERIFIED from Room and Planet by Tier 3 legs.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_OPTION_GAME` (`0x2F000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_DOPTION_GAME` (`0x2F100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_DOPTIONGAME_EFFECTHIGH` (`0x2F209002`) | tab / toggle | Effects High → in-memory 2 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 2 | `IDC_BUTTON_DOPTIONGAME_EFFECTNORMAL` (`0x2F209003`) | tab / toggle | Effects Normal → in-memory 1 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 3 | `IDC_BUTTON_DOPTIONGAME_EFFECTLOW` (`0x2F209004`) | tab / toggle | Effects Low → in-memory 0 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 4 | `IDC_BUTTON_DOPTIONGAME_BLENDHALF_YES` (`0x2F209005`) | tab / toggle | EQ Yes → 1 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 5 | `IDC_BUTTON_DOPTIONGAME_BLENDHALF_NO` (`0x2F209006`) | tab / toggle | EQ No → 0 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 6 | `IDC_BUTTON_DOPTIONGAME_NOTETYPE1` (`0x2F209007`) | tab / toggle | NoteType1 → 0 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 7 | `IDC_BUTTON_DOPTIONGAME_NOTETYPE2` (`0x2F209008`) | tab / toggle | NoteType2 → 1 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 8 | `IDC_BUTTON_DOPTIONGAME_NOTEGUIDELONG` (`0x2F209009`) | tab / toggle | Guide Long → 3 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 9 | `IDC_BUTTON_DOPTIONGAME_NOTEGUIDEMIDDLE` (`0x2F20900A`) | tab / toggle | Guide Middle → 2 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 10 | `IDC_BUTTON_DOPTIONGAME_NOTEGUIDESHORT` (`0x2F20900B`) | tab / toggle | Guide Short → 1 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 11 | `IDC_BUTTON_DOPTIONGAME_NOTEGUIDENOUSE` (`0x2F20900C`) | tab / toggle | Guide NoUse → 0 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 12 | `IDC_BUTTON_DOPTIONGAME_DEFAULT` (`0x2F20000D`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 13 | `IDC_BUTTON_DOPTIONGAME_SAVE` (`0x2F20000E`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 14 | `IDC_BUTTON_DOPTIONGAME_EXIT` (`0x2F20000F`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 15 | `IDC_BUTTON_DOPTIONGAME_KEYSET` (`0x2F600010`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: live tab press from both entry paths (#314); seam live_boot_driven_tab_clicks_repaint_sound_and_game_sheets (Tier 3) |
| 16 | `IDC_BUTTON_DOPTIONGAME_SOUNDSET` (`0x2F600011`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: live tab press from both entry paths (#314); seam live_boot_driven_tab_clicks_repaint_sound_and_game_sheets (Tier 3) |
| 17 | `IDC_IMAGE_DOPTIONGAME_EFFECTUNCHECK1` (`0x2F500012`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 18 | `IDC_IMAGE_DOPTIONGAME_EFFECTUNCHECK2` (`0x2F500013`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 19 | `IDC_BUTTON_DOPTIONGAME_MODEFULL` (`0x2F209014`) | tab / toggle | ModeFull → 1 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 20 | `IDC_BUTTON_DOPTIONGAME_MODEWIN` (`0x2F209015`) | tab / toggle | ModeWin → 2 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 21 | `IDC_BUTTON_DOPTIONGAME_LONGNOTEMODE_USED` (`0x2F209016`) | tab / toggle | Longnote Used → 1 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |
| 22 | `IDC_BUTTON_DOPTIONGAME_LONGNOTEMODE_NONE` (`0x2F209017`) | tab / toggle | Longnote None → 0 (`docs/options.md`). | OPEN: live press + ini leg (#314); seam options_game_tab_buttons_map_to_the_pinned_ini_values (Tier 0) |


Input edges with no matching ControlList entry:

| Edge | Exe behavior pin | Status |
|---|---|---|
| Options raw-key capture and focus | Mapped press writes the active bind table; unmapped keys are eaten by the dialog; no chat/state leak from either entry (#314). | VERIFIED: live_options_key_capture_from_room_eats_unmapped_keys_and_rebinds_armed_lane / live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane (Tier 3) |
| Options hover over key/slider cells | Key cells keep the bound DIK face under hover; the off/on/off trio restores it from both entries (#314). | VERIFIED for rebind cells and mode tabs: options_key_hover_preserves_rest_ink_with_distinct_off_on_off_frames (Tier 3); OPEN: Sound slider hover cue (next step: slider off/on/off pack) |

## Dialogs

The pinned ControlList defines **27 dialog-family blocks / 489 IDC
entries** (`DIALOG_*` plus `DAILOG_SELECTMUSIC`). Three option sheets
are censused under `## Options`; the other 24 blocks are listed here.
No family is scoped out. Each entry is one row; `Dialog_*.bnd` rects
pair by `(code & 0xFFF) - 1` (`docs/bnd-semantics.md`).

### create room / DIALOG_CREATEROOM

Source: `BOUND "Dialog_CreateRoom.bnd"` (lines 1222–1238; 10 entries / 9 rects).

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_CROOM` (`0x24000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_DCROOM_1` (`0x24100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_DCROOM_CREATE` (`0x24200002`) | button | Commit 2004 → Waiting as master; typed title and mode fields ride the staged form (`#53`, `#269`). | OPEN: live CREATE press + 2004 gateway leg (#53/#269); seam waiting_create_room_commit_stages_room_over_scripted_gateway (Tier 2) |
| 2 | `IDC_BUTTON_DCROOM_CANCEL` (`0x24200003`) | button | Cancels the sheet and returns to the lobby board. | OPEN: live CANCEL click + sheet-dismissal leg |
| 3 | `IDC_BUTTON_DCROOM_NORMAL_MODE` (`0x2420B004`) | tab / toggle | NORMAL-mode selector; baked disabled faces on a fresh open (#53). | OPEN: mode toggle capture; seam create_room_toggle_click_paints_the_selected_face_under_the_cursor (Tier 0) |
| 4 | `IDC_BUTTON_DCROOM_LIVEBATTLE_MODE` (`0x2420B005`) | tab / toggle | LIVE BATTLE-mode selector; same disabled-face rule. | OPEN: mode toggle capture; seam create_room_toggle_click_paints_the_selected_face_under_the_cursor (Tier 0) |
| 5 | `IDC_BUTTON_DCROOM_3KEY_MODE` (`0x2420B006`) | tab / toggle | 3-key mode selector; live toggle face under the cursor (#53). | OPEN: mode toggle capture; seam create_room_toggle_click_paints_the_selected_face_under_the_cursor (Tier 0) |
| 6 | `IDC_BUTTON_DCROOM_7KEY_MODE` (`0x2420B007`) | tab / toggle | 7-key mode selector; live toggle face under the cursor (#53). | OPEN: mode toggle capture; seam create_room_toggle_click_paints_the_selected_face_under_the_cursor (Tier 0) |
| 7 | `IDC_EDIT_DCROOM_TITLE` (`0x24300008`) | edit / key-path | Room-title draft; Commit 2004 carries the typed string. | OPEN: live typing + 2004 body leg; seam create_room_commit_stages_the_typed_title (Tier 0) |
| 8 | `IDC_EDIT_DCROOM_PASSWORD` (`0x24300009`) | edit / key-path | Password draft; Commit 2004 carries the typed string. | OPEN: live typing + 2004 body leg; seam create_room_form (Tier 2) |

### password / DIALOG_INPUTPASSWORD

Source: `BOUND "Dialog_Password.bnd"` (lines 1494–1503; 6 entries / 5 rects).

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_PASSWORD` (`0x28000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_DPASSWORD_1` (`0x28100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_TEXT_PASSWORDINFO` (`0x28400002`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 2 | `IDC_EDIT_DPASSWORD` (`0x28300003`) | edit / key-path | Password draft; join body carries it. | OPEN: live typing + 3002 password-body leg |
| 3 | `IDC_BUTTON_DPASSWORD_OK` (`0x28200004`) | button | Join Commit 3002 with the typed password → Waiting (#269). | OPEN: live typed Commit + 3002 gateway leg (#269); seam password_join_commit_stages_room_over_scripted_gateway (Tier 2) |
| 4 | `IDC_BUTTON_DPASSWORD_CANCEL` (`0x28200005`) | button | Dismisses the password sheet without a join. | OPEN: live CANCEL click + sheet-dismissal leg |

### shop confirm / DIALOG_INFORMATION

Source: block `DIALOG_INFORMATION` in the pinned ControlList; see the family note above.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_INFO` (`0x21000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_DINFO` (`0x21100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_DINFO_OK` (`0x21200002`) | button | One-OK information sheet: dismisses and releases held rows (#717 / relay-down pin). | VERIFIED: live_click_dialog_ok_releases_the_held_channel_rows (Tier 3) — boot → OK click → rows released |
| 2 | `IDC_TEXT_DINFO_MESSAGE` (`0x21400003`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |

### shop confirm / DIALOG_QUESTION1

Source: block `DIALOG_QUESTION1` in the pinned ControlList; see the family note above.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_QUESTION1` (`0x22000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_DQUESTION1` (`0x22100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_DQUESTION1_OK` (`0x22200002`) | button | BUYITEM MESSAGE sheet OK: local commit, no purchase opcode (#867). | VERIFIED: live_boot_cart_row_buy_paints_the_native_message_sheet (Tier 3) — boot → BUYITEM → OK commit, no buy wire |
| 2 | `IDC_BUTTON_DQUESTION1_CANCEL` (`0x22200003`) | button | BUYITEM MESSAGE sheet CANCEL: dismiss, no purchase opcode (#867). | VERIFIED: live_boot_cart_row_buy_paints_the_native_message_sheet (Tier 3) — boot → BUYITEM → CANCEL dismiss, no buy wire |
| 3 | `IDC_TEXT_DQUESTION1_MESSAGE` (`0x22400004`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |

### shop confirm / DIALOG_QUESTION2

Source: block `DIALOG_QUESTION2` in the pinned ControlList; see the family note above.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_QUESTION2` (`0x23000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_DQUESTION2` (`0x23100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_DQUESTION2_YES` (`0x23200002`) | button | YES arm of the two-choice sheet; no live shop mount pinned. | OPEN: pin a live exe mount of Dialog_Question2, then a Tier 3 YES click leg |
| 2 | `IDC_BUTTON_DQUESTION2_NO` (`0x23200003`) | button | NO arm of the two-choice sheet; no live shop mount pinned. | OPEN: pin a live exe mount of Dialog_Question2, then a Tier 3 NO click leg |
| 3 | `IDC_TEXT_DQUESTION2_MESSAGE` (`0x23400004`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |

### shop confirm / DIALOG_SHOPPINGBAG_ADD

Source: block `DIALOG_SHOPPINGBAG_ADD` in the pinned ControlList; see the family note above. The two add buttons and CANCEL were pinned in wave 80-83 (`shoppingbag-mount`); the add request is a local cart record, not an opcode.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_SHOPPINGBAG_ADD` (`0x82000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_SHOPPINGBAG_ADD` (`0x82100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_SHOPPINGBAG_ADD_GEM` (`0x82200002`) | button | The class-3 row pick mounts the sheet (`CDShoppingBagAdd`, pump case 16 at VA `0x476d5c`); GEM forwards mode `2`: one local gem-currency cart record, sheet closed by the handler's type-`0x64` notice, no opcode | `VERIFIED: tier3_live_itemshop_add_sheet_gem_button_adds_a_gem_record_from_boot (Tier 3)` — settled in wave 80-83 (`shoppingbag-mount`) |
| 2 | `IDC_BUTTON_SHOPPINGBAG_ADD_CASH` (`0x82200003`) | button | Same handler, mode `3` → one local won-currency record (currency `'C'`), sheet closed, no opcode | `VERIFIED: tier3_live_itemshop_add_sheet_cash_button_adds_a_won_record_from_boot (Tier 3)` — settled in wave 80-83 (`shoppingbag-mount`) |
| 3 | `IDC_BUTTON_SHOPPINGBAG_ADD_CANCEL` (`0x82200004`) | button | Mode `0` matches neither add branch: CANCEL adds nothing, and the handler's type-`0x64` notice only closes the sheet | `VERIFIED: tier3_live_itemshop_add_sheet_cancel_adds_nothing_from_boot (Tier 3)` — settled in wave 80-83 (`shoppingbag-mount`) |
| 4 | `IDC_TEXT_SHOPPINGBAG_ADD_ITEMNAME` (`0x82400005`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 5 | `IDC_TEXT_SHOPPINGBAG_ADD_GEMPRICE` (`0x82400006`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 6 | `IDC_TEXT_SHOPPINGBAG_ADD_CASHPRICE` (`0x82400007`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |

### messenger / liveness / DIALOG_MESSENGER_MAIN

Source: block `DIALOG_MESSENGER_MAIN` in the pinned ControlList; see the family note above.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_MESSENGER_MAIN` (`0x86000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_MESSENGER_MAIN` (`0x86100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_MESSENGER_MAIN_CLOSE` (`0x86200002`) | button | Close copies the selected friend record words +0xb8/+0xbc and posts event 100. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::main_close_copies_the_selected_friend_words_and_posts_event_100`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 2 | `IDC_BUTTON2_MESSENGER_FRIEND_EXTEND1` (`0x86041003`) | row panel (SET parent) | Row 1: face hit selects chat tab 0 for the matching friend; name hit toggles check byte +0x104; action hit emits event 25. | pinned (static): file 0x60730/0x60f50/0x62670, `ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409`; Guard: `screens::messenger_controls::friend_rows::tests::face_hit_on_an_early_row_selects_its_chat_tab`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 3 | `IDC_BUTTON2_MESSENGER_FRIEND_EXTEND2` (`0x86041004`) | row panel (SET parent) | Row 2: face hit selects chat tab 1 for the matching friend; name hit toggles check byte +0x104; action hit emits event 25. | pinned (static): file 0x60730/0x60f50/0x62670, `ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409`; Guard: `screens::messenger_controls::friend_rows::tests::face_hit_on_an_early_row_selects_its_chat_tab`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 4 | `IDC_BUTTON2_MESSENGER_FRIEND_EXTEND3` (`0x86041005`) | row panel (SET parent) | Row 3: face hit selects chat tab 2 for the matching friend; name hit toggles check byte +0x104; action hit emits event 25. | pinned (static): file 0x60730/0x60f50/0x62670, `ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409`; Guard: `screens::messenger_controls::friend_rows::tests::face_hit_on_an_early_row_selects_its_chat_tab`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 5 | `IDC_BUTTON2_MESSENGER_FRIEND_EXTEND4` (`0x86041006`) | row panel (SET parent) | Row 4: face hit selects chat tab 3 for the matching friend; name hit toggles check byte +0x104; action hit emits event 25. | pinned (static): file 0x60730/0x60f50/0x62670, `ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409`; Guard: `screens::messenger_controls::friend_rows::tests::face_hit_on_an_early_row_selects_its_chat_tab`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 6 | `IDC_BUTTON2_MESSENGER_FRIEND_EXTEND5` (`0x86041007`) | row panel (SET parent) | Row 5: face hit selects the matching friend at page index-3 and tab 3; name hit toggles check byte +0x104; action hit emits event 25. | pinned (static): file 0x60730/0x60f50/0x62670, `ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409`; Guard: `screens::messenger_controls::friend_rows::tests::face_hit_on_a_late_row_pages_the_chat_strip_and_keeps_the_last_tab`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 7 | `IDC_BUTTON2_MESSENGER_FRIEND_EXTEND6` (`0x86041008`) | row panel (SET parent) | Row 6: face hit selects the matching friend at page index-3 and tab 3; name hit toggles check byte +0x104; action hit emits event 25. | pinned (static): file 0x60730/0x60f50/0x62670, `ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409`; Guard: `screens::messenger_controls::friend_rows::tests::face_hit_on_a_late_row_pages_the_chat_strip_and_keeps_the_last_tab`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 8 | `IDC_BUTTON2_MESSENGER_FRIEND_EXTEND7` (`0x86041009`) | row panel (SET parent) | Row 7: face hit selects the matching friend at page index-3 and tab 3; name hit toggles check byte +0x104; action hit emits event 25. | pinned (static): file 0x60730/0x60f50/0x62670, `ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409`; Guard: `screens::messenger_controls::friend_rows::tests::face_hit_on_a_late_row_pages_the_chat_strip_and_keeps_the_last_tab`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 9 | `IDC_BUTTON2_MESSENGER_FRIEND_EXTEND8` (`0x8604100A`) | row panel (SET parent) | Row 8: face hit selects the matching friend at page index-3 and tab 3; name hit toggles check byte +0x104; action hit emits event 25. | pinned (static): file 0x60730/0x60f50/0x62670, `ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409`; Guard: `screens::messenger_controls::friend_rows::tests::face_hit_on_a_late_row_pages_the_chat_strip_and_keeps_the_last_tab`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 10 | `IDC_BUTTON2_MESSENGER_FRIEND_EXTEND9` (`0x8604100B`) | row panel (SET parent) | Row 9: face hit selects the matching friend at page index-3 and tab 3; name hit toggles check byte +0x104; action hit emits event 25. | pinned (static): file 0x60730/0x60f50/0x62670, `ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409`; Guard: `screens::messenger_controls::friend_rows::tests::face_hit_on_a_late_row_pages_the_chat_strip_and_keeps_the_last_tab`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 11 | `IDC_BUTTON2_MESSENGER_FRIEND_EXTEND10` (`0x8604100C`) | row panel (SET parent) | Row 10: face hit selects the matching friend at page index-3 and tab 3; name hit toggles check byte +0x104; action hit emits event 25. | pinned (static): file 0x60730/0x60f50/0x62670, `ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409`; Guard: `screens::messenger_controls::friend_rows::tests::face_hit_on_a_late_row_pages_the_chat_strip_and_keeps_the_last_tab`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 12 | `IDC_BUTTON2_MESSENGER_FRIEND_EXTEND11` (`0x8604100D`) | row panel (SET parent) | Row 11: face hit selects the matching friend at page index-3 and tab 3; name hit toggles check byte +0x104; action hit emits event 25. | pinned (static): file 0x60730/0x60f50/0x62670, `ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409`; Guard: `screens::messenger_controls::friend_rows::tests::face_hit_on_a_late_row_pages_the_chat_strip_and_keeps_the_last_tab`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 13 | `IDC_IMAGE_MESSENGER_MAIN_CHECK` (`0x8650000E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 14 | `IDC_TEXT_MESSENGER_MAIN_GROUPNAME` (`0x8640000F`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 15 | `IDC_IMAGE_MESSENGER_MAIN_FLISTONOFF` (`0x86500010`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 16 | `IDC_TEXT_MESSENGER_MAIN_FRIENDNAME` (`0x86400011`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 17 | `IDC_BUTTON2_MESSENGER_NOTE_EXTEND1` (`0x86042012`) | row panel (SET parent) | Note row 1: body rect emits parent event 0x35; name/date rects post event 24 subtype 4/6 with the row text. | pinned (static): file 0x61500, `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2`; Guard: `screens::messenger_controls::note_rows::tests::note_body_press_calls_the_parent_with_53_plus_the_row_index`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 18 | `IDC_BUTTON2_MESSENGER_NOTE_EXTEND2` (`0x86042013`) | row panel (SET parent) | Note row 2: body rect emits parent event 0x36; name/date rects post event 24 subtype 4/6 with the row text. | pinned (static): file 0x61500, `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2`; Guard: `screens::messenger_controls::note_rows::tests::note_body_press_calls_the_parent_with_53_plus_the_row_index`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 19 | `IDC_BUTTON2_MESSENGER_NOTE_EXTEND3` (`0x86042014`) | row panel (SET parent) | Note row 3: body rect emits parent event 0x37; name/date rects post event 24 subtype 4/6 with the row text. | pinned (static): file 0x61500, `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2`; Guard: `screens::messenger_controls::note_rows::tests::note_body_press_calls_the_parent_with_53_plus_the_row_index`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 20 | `IDC_BUTTON2_MESSENGER_NOTE_EXTEND4` (`0x86042015`) | row panel (SET parent) | Note row 4: body rect emits parent event 0x38; name/date rects post event 24 subtype 4/6 with the row text. | pinned (static): file 0x61500, `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2`; Guard: `screens::messenger_controls::note_rows::tests::note_body_press_calls_the_parent_with_53_plus_the_row_index`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 21 | `IDC_BUTTON2_MESSENGER_NOTE_EXTEND5` (`0x86042016`) | row panel (SET parent) | Note row 5: body rect emits parent event 0x39; name/date rects post event 24 subtype 4/6 with the row text. | pinned (static): file 0x61500, `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2`; Guard: `screens::messenger_controls::note_rows::tests::note_body_press_calls_the_parent_with_53_plus_the_row_index`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 22 | `IDC_BUTTON2_MESSENGER_NOTE_EXTEND6` (`0x86042017`) | row panel (SET parent) | Note row 6: body rect emits parent event 0x3a; name/date rects post event 24 subtype 4/6 with the row text. | pinned (static): file 0x61500, `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2`; Guard: `screens::messenger_controls::note_rows::tests::note_body_press_calls_the_parent_with_53_plus_the_row_index`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 23 | `IDC_BUTTON2_MESSENGER_NOTE_EXTEND7` (`0x86042018`) | row panel (SET parent) | Note row 7: body rect emits parent event 0x3b; name/date rects post event 24 subtype 4/6 with the row text. | pinned (static): file 0x61500, `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2`; Guard: `screens::messenger_controls::note_rows::tests::note_body_press_calls_the_parent_with_53_plus_the_row_index`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 24 | `IDC_BUTTON2_MESSENGER_NOTE_EXTEND8` (`0x86042019`) | row panel (SET parent) | Note row 8: body rect emits parent event 0x3c; name/date rects post event 24 subtype 4/6 with the row text. | pinned (static): file 0x61500, `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2`; Guard: `screens::messenger_controls::note_rows::tests::note_body_press_calls_the_parent_with_53_plus_the_row_index`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 25 | `IDC_TEXT_MESSENGER_MAIN_SENDUSERNAME` (`0x8640001A`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 26 | `IDC_TEXT_MESSENGER_MAIN_RECVMESAGE` (`0x8640001B`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 27 | `IDC_IMAGE_MESSENGER_MAIN_NOTEDEL` (`0x8650001C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 28 | `IDC_IMAGE_MESSENGER_MAIN_RECVNOTE` (`0x8660001D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 29 | `IDC_IMAGE_MESSENGER_MAIN_SAVENOTE` (`0x8660001E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 30 | `IDC_TEXT_MESSENGER_MAIN_RECVNOTE` (`0x8640001F`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 31 | `IDC_TEXT_MESSENGER_MAIN_SAVENOTE` (`0x86400020`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 32 | `IDC_BUTTON_MESSENGER_MAIN_NOTEPAGELEFT` (`0x86200021`) | button (static digit) | Decrements note page +0x14d when non-zero, then reloads the eight rows. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::note_page_left_steps_back_but_stops_on_the_first_page`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 33 | `IDC_BUTTON_MESSENGER_MAIN_NOTEPAGERIGHT` (`0x86200022`) | button (static digit) | Increments note page +0x14d while page+1 is below +0x14e, then reloads. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::note_page_right_steps_forward_but_stops_on_the_last_page`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 34 | `IDC_TEXT_MESSENGER_MAIN_NOTEPAGENUM` (`0x86400023`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 35 | `IDC_BUTTON_MESSENGER_MAIN_NOTESEND` (`0x86200024`) | button | Posts event 24 subtype 4 for the note draft. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::note_send_and_friend_add_post_their_exe_event_pairs`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 36 | `IDC_BUTTON_MESSENGER_MAIN_FRIENDLIST_TAP` (`0x86201025`) | tab / toggle | Clears the panel word +0x14f and selects the friend list. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::friend_and_note_tabs_select_their_main_panels`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 37 | `IDC_BUTTON_MESSENGER_MAIN_NOTE_TAP` (`0x86201026`) | tab / toggle | Clears the panel word +0x14f and selects/refreshes the note list. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::friend_and_note_tabs_select_their_main_panels`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 38 | `IDC_BUTTON_MESSENGER_MAIN_CHAT1_TAP` (`0x8620B027`) | tab / toggle | Selects chat-room tab 0 of the four at codes 0x8620b027..2a. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::four_chat_tabs_map_to_indices_zero_through_three`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 39 | `IDC_BUTTON_MESSENGER_MAIN_CHAT2_TAP` (`0x8620B028`) | tab / toggle | Selects chat-room tab 1 of the four at codes 0x8620b027..2a. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::four_chat_tabs_map_to_indices_zero_through_three`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 40 | `IDC_BUTTON_MESSENGER_MAIN_CHAT3_TAP` (`0x8620B029`) | tab / toggle | Selects chat-room tab 2 of the four at codes 0x8620b027..2a. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::four_chat_tabs_map_to_indices_zero_through_three`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 41 | `IDC_BUTTON_MESSENGER_MAIN_CHAT4_TAP` (`0x8620B02A`) | tab / toggle | Selects chat-room tab 3 of the four at codes 0x8620b027..2a. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::four_chat_tabs_map_to_indices_zero_through_three`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 42 | `IDC_IMAGE_MESSENGER_MAIN_NOTE_ALARM` (`0x8650002B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 43 | `IDC_IMAGE_MESSENGER_MAIN_CHAT1_ALARM` (`0x8650002C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 44 | `IDC_IMAGE_MESSENGER_MAIN_CHAT2_ALARM` (`0x8650002D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 45 | `IDC_IMAGE_MESSENGER_MAIN_CHAT3_ALARM` (`0x8650002E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 46 | `IDC_IMAGE_MESSENGER_MAIN_CHAT4_ALARM` (`0x8650002F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 47 | `IDC_TEXT_MESSENGER_MAIN_CHAT1_TAP` (`0x86400030`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 48 | `IDC_TEXT_MESSENGER_MAIN_CHAT2_TAP` (`0x86400031`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 49 | `IDC_TEXT_MESSENGER_MAIN_CHAT3_TAP` (`0x86400032`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 50 | `IDC_TEXT_MESSENGER_MAIN_CHAT4_TAP` (`0x86400033`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 51 | `IDC_BUTTON_MESSENGER_MAIN_CHAT_TAPUP` (`0x86200034`) | button | Steps friend page +0x146 back one while positive, then refreshes the chat strip. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::chat_tap_up_and_down_step_one_friend_page_within_the_vector`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 52 | `IDC_BUTTON_MESSENGER_MAIN_CHAT_TAPDOWN` (`0x86200035`) | button | Steps friend page +0x146 forward one while page+4 is inside the 0x6a88 vector. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::chat_tap_up_and_down_step_one_friend_page_within_the_vector`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 53 | `IDC_IMAGE_MESSENGER_MAIN_TAPUP_ALARM` (`0x86500036`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 54 | `IDC_IMAGE_MESSENGER_MAIN_TAPDOWN_ALARM` (`0x86500037`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 55 | `IDC_BUTTON_MESSENGER_MAIN_FRIEND_ADD` (`0x86200038`) | button | Posts event 22 subtype 0 to open the friend-add sheet. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::note_send_and_friend_add_post_their_exe_event_pairs`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 56 | `IDC_BUTTON_MESSENGER_MAIN_GROUP_ADD` (`0x86200039`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 57 | `IDC_IMAGE_MESSENGER_MAIN_O2JAMFRINED_TAP` (`0x8660003A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 58 | `IDC_IMAGE_MESSENGER_MAIN_OTHER_TAP` (`0x8660003B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 59 | `IDC_IMAGE_MESSENGER_MAIN_OTHER_TAP_BACK` (`0x8650003C`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 60 | `IDC_TEXT_MESSENGER_MAIN_O2JAMFRINED_TAP` (`0x8640003D`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 61 | `IDC_TEXT_MESSENGER_MAIN_OTHER_TAP` (`0x8640003E`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 62 | `IDC_EDIT_MESSENGER_MAIN_CHAT` (`0x8630003F`) | edit / key-path | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 63 | `IDC_LIST_MESSENGER_MAIN_CHAT` (`0x86800040`) | list | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 64 | `IDC_SCROLL_MESSENGER_MAIN_FRIEND` (`0x86021041`) | scrollbar | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 65 | `IDC_BUTTON_MESSENGER_MAIN_SCROLLUP` (`0x86200042`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 66 | `IDC_BUTTON_MESSENGER_MAIN_SCROLLDOWN` (`0x86200043`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 67 | `IDC_BUTTON_MESSENGER_MAIN_SCROLLBAR` (`0x86200044`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 68 | `IDC_BUTTON_MESSENGER_MAIN_SCROLLRANGE` (`0x86200045`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 69 | `IDC_SCROLL_MESSENGER_MAIN_CHAT` (`0x86022046`) | scrollbar | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 70 | `IDC_BUTTON_MESSENGER_MAIN_CHAT_SCROLLUP` (`0x86200047`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 71 | `IDC_BUTTON_MESSENGER_MAIN_CHAT_SCROLLDOWN` (`0x86200048`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 72 | `IDC_BUTTON_MESSENGER_MAIN_CHAT_SCROLLBAR` (`0x86200049`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 73 | `IDC_BUTTON_MESSENGER_MAIN_CHAT_SCROLLRANGE` (`0x8620004A`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 74 | `IDC_IMAGE_MESSENGER_MAIN_CHARROOM_ICON` (`0x8650004B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 75 | `IDC_TEXT_MESSENGER_MAIN_CHATROOM_USERNAME` (`0x8640004C`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 76 | `IDC_BUTTON_MESSENGER_MAIN_CHAT_CLOSE` (`0x8620004D`) | button | Opens a chat tab for the friend at page+tab index in the 0x6a88 vector. | pinned (static): file 0x61500, `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86`; Guard: `screens::messenger_controls::main_chrome::tests::chat_close_opens_the_friend_at_page_plus_tab`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |

### messenger / liveness / DIALOG_MESSENGER_FRIENDADD

Source: block `DIALOG_MESSENGER_FRIENDADD` in the pinned ControlList; see the family note above.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_MESSENGER_FRIENDADD` (`0x87000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_MESSENGER_FRIENDADD` (`0x87100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_MESSENGER_FRIENDADD_OK` (`0x87200002`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 2 | `IDC_BUTTON_MESSENGER_FRIENDADD_CANCEL` (`0x87200003`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 3 | `IDC_EDIT_MESSENGER_FRIENDADD_NICKNAME` (`0x87300004`) | edit / key-path | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 4 | `IDC_BUTTON_MESSENGER_FRIENDADD_SEARCH` (`0x87200005`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 5 | `IDC_TEXT_MESSENGER_FRIENDADD_RESULT` (`0x87400006`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |

### messenger / liveness / DIALOG_MESSENGER_QUESTION

Source: block `DIALOG_MESSENGER_QUESTION` in the pinned ControlList; see the family note above.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_MESSENGER_QUESTION` (`0x88000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_MESSENGER_QUESTION` (`0x88100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_MESSENGER_QUESTION_OK` (`0x88200002`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 2 | `IDC_BUTTON_MESSENGER_QUESTION_CANCEL` (`0x88200003`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 3 | `IDC_TEXT_MESSENGER_QUESTION_TITLE` (`0x88400004`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 4 | `IDC_TEXT_MESSENGER_QUESTION_OK` (`0x88400005`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 5 | `IDC_TEXT_MESSENGER_QUESTION_CANCEL` (`0x88400006`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 6 | `IDC_TEXT_MESSENGER_QUESTION_MESSAGE` (`0x88400007`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |

### messenger / liveness / DIALOG_MESSENGER_NOTE

Source: block `DIALOG_MESSENGER_NOTE` in the pinned ControlList; see the family note above.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_MESSENGER_NOTE` (`0x89000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_MESSENGER_NOTE` (`0x89100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_MESSENGER_NOTE_CLOSE` (`0x89200002`) | button | Closes the note sheet with event 100. | pinned (static): file 0x71430, `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2`; Guard: `screens::messenger_controls::note_dialog::tests::note_close_and_search_post_events_100_and_9`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 2 | `IDC_BUTTON_MESSENGER_NOTE_SEARCH` (`0x89200003`) | button | Asks the parent for focus event 9. | pinned (static): file 0x71430, `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2`; Guard: `screens::messenger_controls::note_dialog::tests::note_close_and_search_post_events_100_and_9`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 3 | `IDC_EDIT_MESSENGER_NOTE_SERACH` (`0x89300004`) | edit / key-path | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 4 | `IDC_EDIT_MESSENGER_NOTE_MESSAGE` (`0x89300005`) | edit / key-path | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 5 | `IDC_TEXT_MESSENGER_NOTE_RESULT` (`0x89400006`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 6 | `IDC_BUTTON_MESSENGER_NOTE_SEND` (`0x89200007`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 7 | `IDC_BUTTON_MESSENGER_NOTE_CANCEL` (`0x89200008`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 8 | `IDC_BUTTON_MESSENGER_NOTE_REPLY` (`0x89200009`) | button | Copies 0x34 bytes from +0x209 to +0x191, sets reply flag +0x370 and refreshes. | pinned (static): file 0x71430, `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2`; Guard: `screens::messenger_controls::note_dialog::tests::note_reply_copies_the_stored_body_into_the_reply_draft`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 9 | `IDC_BUTTON_MESSENGER_NOTE_SAVE` (`0x8920000A`) | button | Posts event 57 then closes; byte +0x352 selects the three-second already-saved notice. | pinned (static): file 0x71430, `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2`; Guard: `screens::messenger_controls::note_dialog::tests::note_save_posts_event_57_and_closes_a_new_note`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 10 | `IDC_TEXT_MESSENGER_NOTE_SENDUSER` (`0x8940000B`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 11 | `IDC_TEXT_MESSENGER_NOTE_SENDTIME` (`0x8940000C`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 12 | `IDC_TEXT_MESSENGER_NOTE_CHECKMESSAGE` (`0x8940000D`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |

### messenger / liveness / DIALOG_MESSENGER_POPUPMENU

Source: block `DIALOG_MESSENGER_POPUPMENU` in the pinned ControlList; see the family note above.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_MESSENGER_POPUPMENU` (`0x8A000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_MESSENGER_POPUPMENU` (`0x8A100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_MESSENGER_POPUPMENU01` (`0x8A200002`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 2 | `IDC_BUTTON_MESSENGER_POPUPMENU02` (`0x8A200003`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 3 | `IDC_BUTTON_MESSENGER_POPUPMENU03` (`0x8A200004`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 4 | `IDC_BUTTON_MESSENGER_POPUPMENU04` (`0x8A200005`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 5 | `IDC_BUTTON_MESSENGER_POPUPMENU05` (`0x8A200006`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |

### messenger / liveness / DIALOG_MESSENGER_INFORMATION

Source: block `DIALOG_MESSENGER_INFORMATION` in the pinned ControlList; see the family note above.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_MESSENGER_INFORMATION` (`0x8B000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_MESSENGER_INFORMATION` (`0x8B100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_MESSENGER_INFORMATION_OK` (`0x8B200002`) | button | Messenger sheet control; only the Room one-OK liveness host is pinned (wave-2 `w2-messenger-exe`, #859). | OPEN: REA host routing pin for this sheet then Tier 3 click/key leg (#648/#650/#652) |
| 2 | `IDC_TEXT_MESSENGER_INFORMATION_TITLE` (`0x8B400003`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 3 | `IDC_TEXT_MESSENGER_INFORMATION_OK` (`0x8B400004`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 4 | `IDC_TEXT_MESSENGER_INFORMATION_MESSAGE` (`0x8B400005`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |


### DIALOG_WHISPER

Source: `Dialog_Whisper.bnd` block in the pinned ControlList (lines 1507–1516; 6 entries / 5 rects). Exe wiring for this family is unpinned; every row carries a named next step.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_WHISPER` (`0x29000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_WHISPER` (`0x29100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_TEXT_WHISPER` (`0x29400002`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 2 | `IDC_EDIT_WHISPER` (`0x29300003`) | edit / key-path | Sheet input; exe wiring untraced in the pinned docs. | OPEN: REA state handler pin plus Tier 3 click/key leg (#316) |
| 3 | `IDC_BUTTON_WHISPER_OK` (`0x29200004`) | button | Accepts a 1..20 byte recipient, copies 0x40 edit bytes and sends whisper 2017. | pinned (static): file 0x57970, `ev_96765d47730665aa3d6ea8b22cc4637a98ea3cfd299f06f8dcce1f4488bece98`; Guard: `screens::messenger_controls::whisper::tests::whisper_ok_sends_a_one_to_twenty_byte_recipient_with_the_2017_codec`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 4 | `IDC_BUTTON_WHISPER_CANCEL` (`0x29200005`) | button | Posts event 100 and saves the word at +0x18c into global 0x7795f4. | pinned (static): file 0x57970, `ev_96765d47730665aa3d6ea8b22cc4637a98ea3cfd299f06f8dcce1f4488bece98`; Guard: `screens::messenger_controls::whisper::tests::whisper_cancel_closes_the_sheet_and_saves_the_control_word`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |


### DIALOG_CHANGETITLE

Source: `Dialog_ChangeTitle.bnd` block in the pinned ControlList (lines 1520–1529; 6 entries / 5 rects). Both buttons are ported, but the sheet has no emitter: no code posts pump type `10` (wave 80-83 `dialog-ok-cancel`), so the two click rows carry that mount as their next step.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_CHANGETITLE` (`0x2A000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_CHANGETITLE` (`0x2A100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_TEXT_CHANGETITLE` (`0x2A400002`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 2 | `IDC_EDIT_CHANGETITLE` (`0x2A300003`) | edit / key-path | Sheet input; exe wiring untraced in the pinned docs. | OPEN: REA state handler pin plus Tier 3 click/key leg (#316) |
| 3 | `IDC_BUTTON_CHANGETITLE_OK` (`0x2A200004`) | button | `FUN_00459750` (file `0x59750`) → `FUN_00517fb0`: OK posts request 3000, closes the sheet and notifies the parent, and refuses an empty or over-cap draft with one notice. The sheet is unreachable because no code posts pump type `10` | `OPEN: mount the sheet; no code posts pump type 10`; seams `change_title_ok_posts_request_3000_then_closes_and_notifies_the_parent` and `change_title_refuses_an_empty_or_over_cap_draft_with_one_notice` (Tier 0) — recorded in wave 80-83 (`dialog-ok-cancel`) |
| 4 | `IDC_BUTTON_CHANGETITLE_CANCEL` (`0x2A200005`) | button | `FUN_00459750` (file `0x59750`) → `FUN_00478c90`: CANCEL closes the sheet and notifies the parent with no request; the same missing mount keeps it unreachable | `OPEN: mount the sheet; no code posts pump type 10`; seam `change_title_cancel_closes_and_notifies_without_a_request` (Tier 0) — recorded in wave 80-83 (`dialog-ok-cancel`) |


### DIALOG_EMOTION

Source: `Dialog_EmotionHelp.bnd` block in the pinned ControlList (lines 1533–1546; 10 entries / 9 rects). Exe wiring for this family is unpinned; every row carries a named next step.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_EMOTION` (`0x2B000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_EMOTION` (`0x2B100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_EMOTION_CLOSE` (`0x2B200002`) | button | Posts event 100 and asks the parent to hide the sheet with subtype 0xf. | pinned (static): file 0x59e60, `ev_2f5cc7b2749ef7e58db2681e14be11481b23ad9575a4bc30d859452ceefb5cd7`; Guard: `screens::messenger_controls::emotion::tests::emotion_close_posts_event_100_and_hides_the_sheet`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 2 | `IDC_BUTTON_EMOTION_LEFT` (`0x2B200003`) | pager | Sets page +0x184 to (page-1+count)%count and refreshes five labels. | pinned (static): file 0x59e60/0x59fb0, `ev_2f5cc7b2749ef7e58db2681e14be11481b23ad9575a4bc30d859452ceefb5cd7`; Guard: `screens::messenger_controls::emotion::tests::emotion_left_wraps_from_the_first_page_to_the_last`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 3 | `IDC_BUTTON_EMOTION_RIGHT` (`0x2B200004`) | pager | Sets page +0x184 to (page+1)%count and refreshes five labels. | pinned (static): file 0x59e60/0x59fb0, `ev_2f5cc7b2749ef7e58db2681e14be11481b23ad9575a4bc30d859452ceefb5cd7`; Guard: `screens::messenger_controls::emotion::tests::emotion_right_wraps_from_the_last_page_to_the_first`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame) |
| 4 | `IDC_IMAGE_EMOTION_PAGE01` (`0x2B500005`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 5 | `IDC_IMAGE_EMOTION_PAGE10` (`0x2B500006`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 6 | `IDC_IMAGE_EMOTION_TPAGE01` (`0x2B500007`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 7 | `IDC_IMAGE_EMOTION_TPAGE10` (`0x2B500008`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 8 | `IDC_IMAGE_EMOTION_CONTENTS` (`0x2B500009`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |


### DIALOG_GIFTVIEW

Source: `Dialog_GiftView.bnd` block in the pinned ControlList (lines 1550–1573; 20 entries / 19 rects). The chrome family is wired: `FUN_0045a430` (file `0x5a430`) dispatches the four button codes, the 5018 answer mounts the sheet (`FUN_00490950` case `0x139a` → pump case `0xc` → `FUN_0045a0d0`), and `docs/parity/myroom-live-input-statics.md` § GiftView mount carries the offsets and evidence. Text rows keep their own next steps.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_GIFTVIEW` (`0x2C000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_GIFTVIEW` (`0x2C100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_GIFT_OK` (`0x2C200002`) | button | Chrome arm `FUN_0045a430` closes and queues the read-out; mounted by a 5018 answer. | pinned (static + live): file `0x5a430`, `ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`; Guard: `tier3_live_gift_view_ok_press_reads_the_shown_message_from_boot` |
| 2 | `IDC_BUTTON_GIFT_GOGIFTBOX` (`0x2C200003`) | button | Chrome arm `FUN_0045a430` queues the navigate only while `FUN_00556680(0)` reports no open box; the handler re-enters MyRoom with 5006. | pinned (static + live): file `0x5a430`, `ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`; Guard: `tier3_live_gift_view_go_to_box_press_reenters_myroom_with_5006_from_boot` |
| 3 | `IDC_BUTTON_GIFT_LEFT` (`0x2C200004`) | pager | Chrome arm `FUN_0045a430` steps the cursor back, held at page 0, then reruns the row and pager writers. | pinned (static + live): file `0x5a430`, `ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`; Guard: `tier3_live_gift_view_page_presses_step_and_hold_the_cursor_from_boot` |
| 4 | `IDC_BUTTON_GIFT_RIGHT` (`0x2C200005`) | pager | Chrome arm `FUN_0045a430` advances the cursor for a non-empty run and wraps past the last row. | pinned (static + live): file `0x5a430`, `ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b`; Guard: `tier3_live_gift_view_page_presses_step_and_hold_the_cursor_from_boot` |
| 5 | `IDC_TEXT_GIFT_SEND_NICKNAME` (`0x2C400006`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 6 | `IDC_TEXT_GIFT_SEND_DATETIME` (`0x2C400007`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 7 | `IDC_TEXT_GIFT_SEND_TITLE1` (`0x2C400008`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 8 | `IDC_TEXT_GIFT_SEND_TITLE2` (`0x2C400009`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 9 | `IDC_TEXT_GIFT_CONTENTS1` (`0x2C40000A`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 10 | `IDC_TEXT_GIFT_CONTENTS2` (`0x2C40000B`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 11 | `IDC_TEXT_GIFT_CONTENTS3` (`0x2C40000C`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 12 | `IDC_TEXT_GIFT_CONTENTS4` (`0x2C40000D`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 13 | `IDC_TEXT_GIFT_CONTENTS5` (`0x2C40000E`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 14 | `IDC_TEXT_GIFT_CONTENTS6` (`0x2C40000F`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 15 | `IDC_IMAGE_GIFT_PAGE01` (`0x2C500010`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 16 | `IDC_IMAGE_GIFT_PAGE10` (`0x2C500011`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 17 | `IDC_IMAGE_GIFT_TPAGE01` (`0x2C500012`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 18 | `IDC_IMAGE_GIFT_TPAGE10` (`0x2C500013`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |


### DIALOG_SKILLIINFO

Source: `Dialog_SkillInfo.bnd` block in the pinned ControlList (lines 1577–1592; 12 entries / 11 rects). Exe wiring for this family is unpinned; every row carries a named next step.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_SKILLINFO` (`0x2D000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_SKILLINFO` (`0x2D100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_SKILLINFO_OK` (`0x2D200002`) | button | `FUN_0045b280` (file `0x5b280`) compares this code, plays cue 1 through `FUN_00551870(1, 0)` and posts close event `(100, 0)` through `FUN_00478c90`; every other code falls through (`ev_479431af…`). Seam: the sheet has no live mount in the pinned captures (ADR-0012). | VERIFIED (Tier 0 seam): `skill_info_ok_chrome_plays_cue_one_then_closes_with_event_100`; red-proof `CLOSE_CUE` 1 → 2 (`MUTATION RED`, exit 101). The Tier 3 click/key leg (#316) stays OPEN with the mount |
| 2 | `IDC_TEXT_SKILLINFO_ITEMNAME` (`0x2D400003`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 3 | `IDC_TEXT_SKILLINFO_COUNT` (`0x2D400004`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 4 | `IDC_TEXT_SKILLINFO_SKILLNAME` (`0x2D400005`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 5 | `IDC_IMAGE_SKILLINFO_SKILLIMAGE` (`0x2D500006`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 6 | `IDC_TEXT_SKILLINFO_DESC1` (`0x2D400007`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 7 | `IDC_TEXT_SKILLINFO_DESC2` (`0x2D400008`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 8 | `IDC_TEXT_SKILLINFO_DESC3` (`0x2D400009`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 9 | `IDC_TEXT_SKILLINFO_DESC4` (`0x2D40000A`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 10 | `IDC_TEXT_SKILLINFO_DESC5` (`0x2D40000B`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |


### DIALOG_CHANGENICKNAME

Source: `Dialog_ChangeNickName.bnd` block in the pinned ControlList (lines 1597–1607; 7 entries / 6 rects). The sheet mounts on a 5033 answer `1`/`-99`, and its OK and CANCEL arms were pinned in wave 80-83 (`dialog-ok-cancel`); the edit and text rows carry their own next step.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_CHANGENICKNAME` (`0x2E000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_CHANGENICKNAME` (`0x2E100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_EDIT_CHANGENICKNAME` (`0x2E300002`) | edit / key-path | Sheet input; exe wiring untraced in the pinned docs. | OPEN: REA state handler pin plus Tier 3 click/key leg (#316) |
| 2 | `IDC_TEXT_CHANGENICKNAME` (`0x2E400003`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 3 | `IDC_BUTTON_SEARCHNICKNAME` (`0x2E200004`) | button | Validates forbidden bytes, ASCII/DBCS shape, length, current name and two word lists; posts event 0x13a8 then 100. | pinned (static): file 0x5bd50, `ev_b023b934233eb6aaf8d14f7a6210e845a6ac84b23a7bd37e593d44aceaaf431c`; Guard: `screens::messenger_controls::nickname::tests::valid_lowercase_nickname_posts_search_event_5032_then_close`; live mount OPEN: no qualified exe sheet capture (ADR-0012; next: pin mount frame); dead all-spaces arm re-screened |
| 4 | `IDC_BUTTON_CHANGENICKNAME_OK` (`0x2E200005`) | button | `FUN_0045bd50` (file `0x5bd50`) → object virtual `+0x28` with `0x2e200004` (files `0x5c225..0x5c23d`): OK re-enters the SEARCH arm, queues 5032 `CheckName` and closes; a 5033 answer `1`/`-99` mounts the sheet | `VERIFIED: tier3_live_change_nickname_sheet_ok_posts_5032_and_cancel_posts_nothing_from_boot (Tier 3) + change_nickname_ok_forwards_to_the_search_arm_and_posts_request_5032 / nickname_sheet_ok_queues_one_check_name_and_cancel_queues_none (Tier 0)` — settled in wave 80-83 (`dialog-ok-cancel`) |
| 5 | `IDC_BUTTON_CHANGENICKNAME_CANCEL` (`0x2E200006`) | button | `FUN_0045bd50` (file `0x5bd50`) → `FUN_00478c90`: CANCEL closes and notifies the parent with `(0xf, [+0x10])`, and posts no frame | `VERIFIED: tier3_live_change_nickname_sheet_ok_posts_5032_and_cancel_posts_nothing_from_boot (Tier 3) + change_nickname_cancel_closes_and_notifies_the_parent_without_a_request (Tier 0)` — settled in wave 80-83 (`dialog-ok-cancel`) |


### DIALOG_MUSICINFO

Source: `Dialog_MusicInfo.bnd` block in the pinned ControlList (lines 1643–1669; 23 entries / 22 rects). Exe wiring for this family is unpinned; every row carries a named next step.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_MUSICINFO` (`0x81000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_DIALOG_MUSICINFO` (`0x81100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_MUSICINFO_CANCEL` (`0x81200002`) | button | Arm pinned: `FUN_0045d6b0` (file `0x5d6b0`) posts close event `(100, 0)` through `FUN_00478c90` and plays no cue; the literal occurs once in the image (VA `0x45d6c2`), and the arm has no resolved caller (`ev_7676f61a…`, `ev_d06c98c9…`). The bind gives it a rect. | OPEN: the sheet mount (`N-MOUNT`, `docs/music-info-sheet.md`) is the missing piece; a port now would be an orphan. Next evidence step: one qualified `DIALOG_MUSICINFO` frame from the messenger pop-up action 05, then the staged CANCEL press (`docs/parity/pool-singles-statics.md` §3) |
| 2 | `IDC_IMAGE_MUSICINFO_MUSICIMAGE` (`0x81500003`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 3 | `IDC_TEXT_MUSICINFO_TITLE` (`0x81400004`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 4 | `IDC_TEXT_MUSICINFO_ARTIST` (`0x81400005`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 5 | `IDC_TEXT_MUSICINFO_EDITOR` (`0x81400006`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 6 | `IDC_TEXT_MUSICINFO_GANRE` (`0x81400007`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 7 | `IDC_TEXT_MUSICINFO_BPM` (`0x81400008`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 8 | `IDC_TEXT_MUSICINFO_LABEL` (`0x81400009`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 9 | `IDC_TEXT_MUSICINFO_NOTECNT` (`0x8140000A`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 10 | `IDC_TEXT_MUSICINFO_LAVEL_E` (`0x8140000B`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 11 | `IDC_TEXT_MUSICINFO_LAVEL_N` (`0x8140000C`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 12 | `IDC_TEXT_MUSICINFO_LAVEL_H` (`0x8140000D`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 13 | `IDC_IMAGE_MUSICINFO_RANKIMAGE` (`0x8150000E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 14 | `IDC_IMAGE_MUSICINFO_CLEAR` (`0x8150000F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 15 | `IDC_IMAGE_MUSICINFO_ALLCOM` (`0x81500010`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 16 | `IDC_IMAGE_MUSICINFO_ALLCOOL` (`0x81500011`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 17 | `IDC_TEXT_MUSICINFO_MAXSCORE` (`0x81400012`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 18 | `IDC_TEXT_MUSICINFO_DATE` (`0x81400013`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 19 | `IDC_BUTTON_MUSICINFO_QUESTION` (`0x81200014`) | button | Inert: a complete dword search of the image finds no `0x81200014`, so no arm reads the id; the bind still gives the cell a rect (`ev_547a370f…`). | OPEN (exe-side evidence exhausted): no port exists to write. Rides on the CANCEL mount above, where one assertion (`action_for(0x81200014)` is `None`) closes it |
| 20 | `IDC_IMAGE_MUSICINFO_GUIDIMG` (`0x81500015`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 21 | `IDC_TEXT_MUSICINFO_RANKRESULT` (`0x81400016`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |


### DIALOG_EVENT

Source: `Dialog_Event.bnd` block in the pinned ControlList (lines 1701–1709; 4 entries / 3 rects). Exe wiring for this family is unpinned; every row carries a named next step.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_EVENT` (`0x84000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_EVENT` (`0x84100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_IMAGE_EVENT_WEB` (`0x84500002`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 2 | `IDC_BUTTON_EVENT_CLOSE` (`0x84200003`) | button | Sheet input; exe wiring untraced in the pinned docs. | OPEN: REA state handler pin plus Tier 3 click/key leg (#316) |


### DIALOG_CONFERENCE

Source: `Dialog_Conference.bnd` block in the pinned ControlList (lines 1713–1720; 4 entries / 3 rects). The CLOSE arm is a class virtual, not a scene case: the fifth wave of `docs/parity/room-live-input-statics.md` (wave 80-83 `unknown-handlers-3`) pins it; the static rows carry their own next step.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_CONFERENCE` (`0x85000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_CONFERENCE` (`0x85100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_IMAGE_CONFERENCE_WEB` (`0x85500002`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 2 | `IDC_BUTTON_CONFERENCE_CLOSE` (`0x85200003`) | button | The sheet's `CDConference` command virtual slot `+0x28` (pointer at `0x64690c`, VA `0x45f4e0`), not a scene dispatch case: the press posts the sheet-close event `(100, 0)` and nothing else (no cue, no wire), and the show-time writer moves the control `+0x32` px in x, so the moved rect is the hit area | `VERIFIED: tier3_live_room_conference_press_mounts_the_sheet_and_its_close_closes_it_from_boot (Tier 3)` — settled in wave 80-83 (`unknown-handlers-3`) |


### DIALOG_CHARGECASH

Source: `Dialog_ChargeCash.bnd` block in the pinned ControlList (lines 1689–1697; 4 entries / 3 rects). Exe wiring for this family is unpinned; every row carries a named next step.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_CHARGECASH` (`0x83000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_CHARGECASH` (`0x83100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_IMAGE_CHARGECASH_WEB` (`0x83500002`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 2 | `IDC_BUTTON_CHARGECASH_CLOSE` (`0x83200003`) | button | Sheet input; exe wiring untraced in the pinned docs. | OPEN: REA state handler pin plus Tier 3 click/key leg (#867) |


### DIALOG_CHANNEL_INFO

Source: `Dialog_ChannelInfo.bnd` block in the pinned ControlList (lines 1932–1975; 28 entries / 27 rects). Exe wiring for this family is unpinned; every row carries a named next step.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_CHANNEL_INFO` (`0x8C000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_CHANNEL_INFO` (`0x8C100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_CHANNEL_INFO_CLOSE` (`0x8C200002`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dialog-chrome dispatch pin plus Tier 3 click (#26/#55) |
| 2 | `IDC_BUTTON_CHANNEL_INFO_EXTEND1` (`0x8C01A003`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dialog-chrome dispatch pin plus Tier 3 click (#26/#55) |
| 3 | `IDC_BUTTON_CHANNEL_INFO_EXTEND2` (`0x8C01A004`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dialog-chrome dispatch pin plus Tier 3 click (#26/#55) |
| 4 | `IDC_BUTTON_CHANNEL_INFO_EXTEND3` (`0x8C01A005`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dialog-chrome dispatch pin plus Tier 3 click (#26/#55) |
| 5 | `IDC_BUTTON_CHANNEL_INFO_EXTEND4` (`0x8C01A006`) | row panel (SET parent) | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dialog-chrome dispatch pin plus Tier 3 click (#26/#55) |
| 6 | `IDC_IMAGE_CH_BACK` (`0x8C500007`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 7 | `IDC_IMAGE_CH10` (`0x8C500008`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 8 | `IDC_IMAGE_CH01` (`0x8C500009`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 9 | `IDC_IMAGE_CH_CONNECT_COUNT` (`0x8C50000A`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 10 | `IDC_IMAGE_CH_ENTER` (`0x8C50000B`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 11 | `IDC_SCROLL_CHANNEL_INFO` (`0x8C02100C`) | scrollbar | Scroll control at the paired rect; dispatch unpinned | OPEN: REA dialog-chrome dispatch pin plus Tier 3 click (#26/#55) |
| 12 | `IDC_BUTTON_CHANNEL_SCROLLUP` (`0x8C20000D`) | button | Channel-select bar arrow/thumb/track; arrows step the viewport, highlight untouched (#55). | OPEN: Tier 3 arrow/thumb leg plus REA dispatch pin (#55) |
| 13 | `IDC_BUTTON_CHANNEL_SCROLLDOWN` (`0x8C20000E`) | button | Channel-select bar arrow/thumb/track; arrows step the viewport, highlight untouched (#55). | OPEN: Tier 3 arrow/thumb leg plus REA dispatch pin (#55) |
| 14 | `IDC_BUTTON_CHANNEL_SCROLLBAR` (`0x8C20000F`) | button | Channel-select bar arrow/thumb/track; arrows step the viewport, highlight untouched (#55). | OPEN: Tier 3 arrow/thumb leg plus REA dispatch pin (#55) |
| 15 | `IDC_BUTTON_CHANNEL_SCROLLRANGE` (`0x8C200010`) | button | Channel-select bar arrow/thumb/track; arrows step the viewport, highlight untouched (#55). | OPEN: Tier 3 arrow/thumb leg plus REA dispatch pin (#55) |
| 16 | `IDC_BUTTON_CHANNEL_INFO_HARD` (`0x8C201011`) | tab / toggle | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dialog-chrome dispatch pin plus Tier 3 click (#26/#55) |
| 17 | `IDC_BUTTON_CHANNEL_INFO_NORMAL` (`0x8C201012`) | tab / toggle | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dialog-chrome dispatch pin plus Tier 3 click (#26/#55) |
| 18 | `IDC_BUTTON_CHANNEL_INFO_EASY` (`0x8C201013`) | tab / toggle | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dialog-chrome dispatch pin plus Tier 3 click (#26/#55) |
| 19 | `IDC_BUTTON_CHANNEL_INFO_FREE` (`0x8C201014`) | tab / toggle | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dialog-chrome dispatch pin plus Tier 3 click (#26/#55) |
| 20 | `IDC_BUTTON_CHANNEL_INFO_DRUM` (`0x8C201015`) | tab / toggle | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dialog-chrome dispatch pin plus Tier 3 click (#26/#55) |
| 21 | `IDC_TEXT_CHANNEL_INFO_HARD` (`0x8C400016`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 22 | `IDC_TEXT_CHANNEL_INFO_NORMAL` (`0x8C400017`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 23 | `IDC_TEXT_CHANNEL_INFO_EASY` (`0x8C400018`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 24 | `IDC_TEXT_CHANNEL_INFO_FREE` (`0x8C400019`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 25 | `IDC_TEXT_CHANNEL_INFO_DRUM` (`0x8C40001A`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 26 | `IDC_BUTTON_CHANNEL_INFO_EXIT` (`0x8C20001B`) | button | Press behavior unpinned beyond the ControlList entry and paired rect | OPEN: REA dialog-chrome dispatch pin plus Tier 3 click (#26/#55) |


### DAILOG_SELECTMUSIC

Source: `Dialog_SelectMusic.bnd` block in the pinned ControlList (lines 1312–1490; 134 entries / 133 rects). Exe wiring for this family is unpinned; every row carries a named next step.

| Ord | Control id (code) | Kind | Exe behavior pin | Status |
|---:|---|---|---|---|
| -1 | `IDC_DIALOG_SELECTMUSIC` (`0x27000000`) | container | Block self; zero low word, all-zero rect on miss; never placed | OPEN: statics pin of the container code; no input row |
| 0 | `IDC_BACK_DSMUSIC_1` (`0x27100001`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 1 | `IDC_BUTTON_DSMUSIC_OK` (`0x27200002`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 2 | `IDC_BUTTON_DSMUSIC_CANCEL` (`0x27200003`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 3 | `IDC_BUTTON_DSMUSIC_EXTEND1` (`0x27017004`) | button | Song-select row cell; master row click commits the room song and queues 4000 (#15, `#272`); row note/grade icons stay unpainted. | OPEN: live row-click + 4000 gateway leg (#272/#276); seam click_staged_select_row_commits_song_and_queues_4000 (Tier 0) |
| 4 | `IDC_BUTTON_DSMUSIC_EXTEND2` (`0x27017005`) | button | Song-select row cell; master row click commits the room song and queues 4000 (#15, `#272`); row note/grade icons stay unpainted. | OPEN: live row-click + 4000 gateway leg (#272/#276); seam click_staged_select_row_commits_song_and_queues_4000 (Tier 0) |
| 5 | `IDC_BUTTON_DSMUSIC_EXTEND3` (`0x27017006`) | button | Song-select row cell; master row click commits the room song and queues 4000 (#15, `#272`); row note/grade icons stay unpainted. | OPEN: live row-click + 4000 gateway leg (#272/#276); seam click_staged_select_row_commits_song_and_queues_4000 (Tier 0) |
| 6 | `IDC_BUTTON_DSMUSIC_EXTEND4` (`0x27017007`) | button | Song-select row cell; master row click commits the room song and queues 4000 (#15, `#272`); row note/grade icons stay unpainted. | OPEN: live row-click + 4000 gateway leg (#272/#276); seam click_staged_select_row_commits_song_and_queues_4000 (Tier 0) |
| 7 | `IDC_BUTTON_DSMUSIC_EXTEND5` (`0x27017008`) | button | Song-select row cell; master row click commits the room song and queues 4000 (#15, `#272`); row note/grade icons stay unpainted. | OPEN: live row-click + 4000 gateway leg (#272/#276); seam click_staged_select_row_commits_song_and_queues_4000 (Tier 0) |
| 8 | `IDC_BUTTON_DSMUSIC_EXTEND6` (`0x27017009`) | button | Song-select row cell; master row click commits the room song and queues 4000 (#15, `#272`); row note/grade icons stay unpainted. | OPEN: live row-click + 4000 gateway leg (#272/#276); seam click_staged_select_row_commits_song_and_queues_4000 (Tier 0) |
| 9 | `IDC_BUTTON_DSMUSIC_EXTEND7` (`0x2701700A`) | button | Song-select row cell; master row click commits the room song and queues 4000 (#15, `#272`); row note/grade icons stay unpainted. | OPEN: live row-click + 4000 gateway leg (#272/#276); seam click_staged_select_row_commits_song_and_queues_4000 (Tier 0) |
| 10 | `IDC_BUTTON_DSMUSIC_EXTEND8` (`0x2701700B`) | button | Song-select row cell; master row click commits the room song and queues 4000 (#15, `#272`); row note/grade icons stay unpainted. | OPEN: live row-click + 4000 gateway leg (#272/#276); seam click_staged_select_row_commits_song_and_queues_4000 (Tier 0) |
| 11 | `IDC_BUTTON_DSMUSIC_EXTEND9` (`0x2701700C`) | button | Song-select row cell; master row click commits the room song and queues 4000 (#15, `#272`); row note/grade icons stay unpainted. | OPEN: live row-click + 4000 gateway leg (#272/#276); seam click_staged_select_row_commits_song_and_queues_4000 (Tier 0) |
| 12 | `IDC_BUTTON_DSMUSIC_EXTEND10` (`0x2701700D`) | button | Song-select row cell; master row click commits the room song and queues 4000 (#15, `#272`); row note/grade icons stay unpainted. | OPEN: live row-click + 4000 gateway leg (#272/#276); seam click_staged_select_row_commits_song_and_queues_4000 (Tier 0) |
| 13 | `IDC_IMAGE_DSMUSIC_CHECK` (`0x2750000E`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 14 | `IDC_IMAGE_DSMUSIC_REMOVE` (`0x2750000F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 15 | `IDC_IMAGE_DSMUSIC_COLOR` (`0x27500010`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 16 | `IDC_IMAGE_DSMUSIC_IMG_DIFF` (`0x27500011`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 17 | `IDC_TEXT_DSMUSIC_TITLE` (`0x27400012`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 18 | `IDC_TEXT_DSMUSIC_ARTIST` (`0x27400013`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 19 | `IDC_TEXT_DSMUSIC_TXT_DIFF` (`0x27400014`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 20 | `IDC_IMAGE_DSMUSIC_ISDOWN` (`0x27500015`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 21 | `IDC_IMAGE_DSMUSIC_HEAR` (`0x27500016`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 22 | `IDC_IMAGE_DSMUSIC_INFO` (`0x27500017`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 23 | `IDC_IMAGE_DSMUSIC_RANK` (`0x27500018`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 24 | `IDC_IMAGE_DSMUSIC_SELECT_BG` (`0x27500019`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 25 | `IDC_BUTTON_DSMUSIC_MUISCSELECT` (`0x2720001A`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 26 | `IDC_BUTTON_DSMUSIC_RANDOMSELECT` (`0x2720001B`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 27 | `IDC_BUTTON_DSMUSIC_STEP1_ALL` (`0x2720101C`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 28 | `IDC_BUTTON_DSMUSIC_STEP1_EASY` (`0x2720101D`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 29 | `IDC_BUTTON_DSMUSIC_STEP1_INTERMEDIATE` (`0x2720101E`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 30 | `IDC_BUTTON_DSMUSIC_STEP1_HIGH` (`0x2720101F`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 31 | `IDC_BUTTON_DSMUSIC_STEP1_HIGHEST` (`0x27201020`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 32 | `IDC_BUTTON_DSMUSIC_STEP2_ALL` (`0x2720B021`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 33 | `IDC_BUTTON_DSMUSIC_STEP2_GOLD` (`0x2720B022`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 34 | `IDC_BUTTON_DSMUSIC_STEP2_BLACK` (`0x2720B023`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 35 | `IDC_BUTTON_DSMUSIC_STEP2_BLUE` (`0x2720B024`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 36 | `IDC_BUTTON_DSMUSIC_STEP2_RED` (`0x2720B025`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 37 | `IDC_BUTTON_DSMUSIC_STEP2_SILVER` (`0x2720B026`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 38 | `IDC_BUTTON_DSMUSIC_STEP3_ALL` (`0x2720B027`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 39 | `IDC_BUTTON_DSMUSIC_STEP3_BALLAD` (`0x2720B028`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 40 | `IDC_BUTTON_DSMUSIC_STEP3_ROCK` (`0x2720B029`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 41 | `IDC_BUTTON_DSMUSIC_STEP3_DANCE` (`0x2720B02A`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 42 | `IDC_BUTTON_DSMUSIC_STEP3_HIPHOP_SOUL` (`0x2720B02B`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 43 | `IDC_BUTTON_DSMUSIC_STEP3_JAZZ_FUNK` (`0x2720B02C`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 44 | `IDC_BUTTON_DSMUSIC_STEP3_CLASSIC` (`0x2720B02D`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 45 | `IDC_BUTTON_DSMUSIC_STEP3_ETC` (`0x2720B02E`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 46 | `IDC_IMAGE_DSMUSIC_TABRESULT` (`0x2760002F`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 47 | `IDC_IMAGE_DSMUSIC_TABPLAYLIST` (`0x27600030`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 48 | `IDC_IMAGE_DSMUSIC_TABPLAYLIST_BACK` (`0x27500031`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 49 | `IDC_IMAGE_DSMUSIC_TABPLAYLIST_ANI` (`0x27500032`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 50 | `IDC_TEXT_DSMUSIC_TABRESULT` (`0x27400033`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 51 | `IDC_TEXT_DSMUSIC_TABPLAYLIST` (`0x27400034`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 52 | `IDC_BUTTON_DSMUSIC_SERACH_SORT_NEW` (`0x27200035`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 53 | `IDC_BUTTON_DSMUSIC_POPULAR` (`0x27200036`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 54 | `IDC_IMAGE_DSMUSIC_CHECKALL_BG` (`0x27500037`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 55 | `IDC_BUTTON_DSMUSIC_CHECKALL` (`0x27201038`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 56 | `IDC_IMAGE_DSMUSIC_REMOVALL_BG` (`0x27500039`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 57 | `IDC_BUTTON_DSMUSIC_REMOVEALL` (`0x2720003A`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 58 | `IDC_BUTTON_DSMUSIC_COLOR` (`0x2720003B`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 59 | `IDC_BUTTON_DSMUSIC_DIFF` (`0x2720003C`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 60 | `IDC_BUTTON_DSMUSIC_TITLE` (`0x2720003D`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 61 | `IDC_BUTTON_DSMUSIC_ARTIST` (`0x2720003E`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 62 | `IDC_BUTTON_DSMUSIC_DIFF_LEVEL` (`0x2720003F`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 63 | `IDC_BUTTON_DSMUSIC_ISDOWN` (`0x27200040`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 64 | `IDC_BUTTON_DSMUSIC_RANK` (`0x27200041`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 65 | `IDC_TEXT_DSMUSIC_SERACHRESHLT` (`0x27400042`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 66 | `IDC_IMAGE_DSMUSIC_UPDOWN_BG` (`0x27500043`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 67 | `IDC_BUTTON_DSMUSIC_UP` (`0x27200044`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 68 | `IDC_BUTTON_DSMUSIC_DOWN` (`0x27200045`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 69 | `IDC_BUTTON_DSMUSIC_LEFT` (`0x27200046`) | pager | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 70 | `IDC_BUTTON_DSMUSIC_RIGHT` (`0x27200047`) | pager | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 71 | `IDC_TEXT_DSMUSIC_PAGENUM` (`0x27400048`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 72 | `IDC_BUTTON_DSMUSIC_SEARCH_TITLE` (`0x27201049`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 73 | `IDC_BUTTON_DSMUSIC_SEARCH_ARTIST` (`0x2720104A`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 74 | `IDC_EDIT_DSMUSIC_SEARCH` (`0x2730004B`) | edit / key-path | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 75 | `IDC_BUTTON_DSMUSIC_SERACH` (`0x2720004C`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 76 | `IDC_IMAGE_DSMUSIC_RANDOM1_BG` (`0x2750004D`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 77 | `IDC_BUTTON_DSMUSIC_RANDOM1_ALL` (`0x2720004E`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 78 | `IDC_BUTTON_DSMUSIC_RANDOM1_EASY` (`0x2720104F`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 79 | `IDC_BUTTON_DSMUSIC_RANDOM1_INTERMEDIATE` (`0x27201050`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 80 | `IDC_BUTTON_DSMUSIC_RANDOM1_HIGH` (`0x27201051`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 81 | `IDC_BUTTON_DSMUSIC_RANDOM1_HIGHEST` (`0x27201052`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 82 | `IDC_BUTTON_DSMUSIC_LABELQUESTION` (`0x27200053`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 83 | `IDC_IMAGE_DSMUSIC_LABELGUIDIMG` (`0x27500054`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 84 | `IDC_BUTTON_DSMUSIC_SEARCHQUESTION` (`0x27200055`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 85 | `IDC_IMAGE_DSMUSIC_SEARCHGUIDIMG` (`0x27500056`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 86 | `IDC_IMAGE_DSMUSIC_LISTGUIDIMG` (`0x27500057`) | static art | Static figure/icon at the paired rect; frame source unpinned here | OPEN: statics pin plus Tier 3 live-art pin |
| 87 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX0` (`0x27200058`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 88 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX1` (`0x27200059`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 89 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX2` (`0x2720005A`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 90 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX3` (`0x2720005B`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 91 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX4` (`0x2720005C`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 92 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX5` (`0x2720005D`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 93 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX6` (`0x2720005E`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 94 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX7` (`0x2720005F`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 95 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX8` (`0x27200060`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 96 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX9` (`0x27200061`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 97 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX10` (`0x27200062`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 98 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX11` (`0x27200063`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 99 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX12` (`0x27200064`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 100 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX13` (`0x27200065`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 101 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX14` (`0x27200066`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 102 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX15` (`0x27200067`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 103 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX16` (`0x27200068`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 104 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX17` (`0x27200069`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 105 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX18` (`0x2720006A`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 106 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX19` (`0x2720006B`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 107 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX20` (`0x2720006C`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 108 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX21` (`0x2720006D`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 109 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX22` (`0x2720006E`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 110 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX23` (`0x2720006F`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 111 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX24` (`0x27200070`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 112 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX25` (`0x27200071`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 113 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX26` (`0x27200072`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 114 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX27` (`0x27200073`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 115 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX28` (`0x27200074`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 116 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX29` (`0x27200075`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 117 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX30` (`0x27200076`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 118 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX31` (`0x27200077`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 119 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX32` (`0x27200078`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 120 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX33` (`0x27200079`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 121 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX34` (`0x2720007A`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 122 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX35` (`0x2720007B`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 123 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX36` (`0x2720007C`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 124 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX37` (`0x2720007D`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 125 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX38` (`0x2720007E`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 126 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX39` (`0x2720007F`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 127 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX40` (`0x27200080`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 128 | `IDC_BUTTON_DSMUSIC_SERACH_INDEX41` (`0x27200081`) | button | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 129 | `IDC_BUTTON_DSMUSIC_SERACH_NEW` (`0x2720B082`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 130 | `IDC_BUTTON_DSMUSIC_SERACH_SPECIAL1` (`0x2720B083`) | tab / toggle | Song-select sheet chrome; filters/pager/search/OK clicks fall through in the current spec (#15); exe handler unpinned. | OPEN: REA chrome handler pin plus Tier 3 click/frame leg (#15); seam select_row_hit_maps_the_search_table_bands (Tier 0) |
| 131 | `IDC_TEXT_DSMUSIC_SERACH_NEW` (`0x27400084`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |
| 132 | `IDC_TEXT_DSMUSIC_SERACH_SPECIAL1` (`0x27400085`) | static text | Static readout at the paired rect; value source unpinned here | OPEN: statics pin plus Tier 3 live-art text pin |


Input edges with no separate ControlList row:

| Edge | Exe behavior pin | Status |
|---|---|---|
| Dialog OK / Esc ownership | One-OK sheets dismiss on OK; Escape closes options; key leak to chat/background is OPEN (#314). | OPEN: live dialog-ownership leg from Room and Planet; seam dialog_owns_input (Tier 0) |
| Room messenger liveness press | Room `IDC_BUTTON_SROOM_MESSENGER` mounts a one-OK sheet with no wire frame (wave-2 pin). | VERIFIED: live_room_messenger_press_mounts_the_one_ok_liveness_sheet_from_boot (Tier 1 live input leg) |
