# Side-screen Shop / MusicShop / payment test audit

Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). VA = file offset + `0x400000`.
Method: `docs/parity-method.md` (static-first) and
`docs/live-path-reachability.md`. Every assigned test was checked against
fresh REA reads; existing docs and evidence comments were not used as the
oracle.

Scope: Shop, MusicShop, cart, item bag/inventory, wallet/gem and payment
surfaces in `crates/o2jam-shell` and `crates/recomp2jam`. MyRoom-only UI,
Lanking-only, Messenger-only, Waiting/Room/Result/Options/Playing-only
tests are skipped (the linked MyRoom/Lanking/Messenger audit owns them),
except shared wallet/bag/gift wire words and the payment surface. The
assigned list is **390 tests** (see counts table).

Verdicts:

- `CONFIRMED` — assertions match the exe static rule, constants, order,
  conditions, or edge behaviour (or a pure seam whose whole behaviour is
  the guarded helper).
- `WRONG TEST` — the test contradicted the exe; rewritten to the exe rule.
- `WRONG CODE` — production diverged from the exe; fixed at root cause and
  pinned by the test.
- `OPEN DEVIATION` — the asserted behaviour is not statically traceable
  (capture-pinned, ADR deviation, or unimplemented); next evidence step is
  in the OPEN section. No OPEN row claims exe parity.

## Fresh evidence legend

- `EV_IT_DISP` = `ev_cce9620b94851a0d2473106dec4f6eb062f52eb24d180de57ed1d1cfcc1dd5ec`
  — `FUN_00499760`, `FUN_0049ead0`, `FUN_0049ee90`, `FUN_00498bc0`.
- `EV_SCROLL_A` = `ev_e0a5454f99997e520ad7621ef4e8e9898b14f918e0f6175648b57b6cf7bfc991`
  — `FUN_0050f030`, `FUN_0050ee50`, `FUN_0050e8d0`, `FUN_0050e7c0`.
- `EV_SCROLL_B` = `ev_c167fbf01d2b11e0cc4db37c0b1ac1e1bc1a9f0a8c09b93c5107333f9064d3e0`
  — `FUN_0050ebf0`, `FUN_0050ec20`, `FUN_0050edb0`, `FUN_0050ed00`,
  `FUN_0050efe0`.
- `EV_SCROLL_MGR` = `ev_3a2a9d26a8dc13f47e694f54aa93b91921cd1964dde3848b4e8ad70cef98ef71`
  — `FUN_00548940`, `FUN_00547cd0`, `FUN_005488f0`, `FUN_0050e320`.
- `EV_SCROLL_ASM` = `ev_74504586c6df61c0289b0ab1f3f66e58c2c9d2d6a545297667475fac8f4f6c46`
  (`FUN_0050ed00`), `ev_218b86e80af4f3f3b142cb86f3ea773561896bd781da8092098b440a3ce49529`
  (`FUN_005f7260`), `ev_c2113b97d721772d1b64cf281e50939212827ea56390718672805230bb96b43a`
  (`FUN_0050ee50`).
- `EV_SCROLL_FLAG` = `ev_e4907aa20daebf4501689bdf2935517dcf828648618234adc0286cf49ee02c35`
  (`0x796bc4` initial 0), `ev_11fd11322436b39091394f1681722c7c26382187b65a3f555c0e22c6a20b8fcf`
  (direct refs: FMEM/CRT only, no immediate writer).
- `EV_CART` = `ev_c2f2545189c94a91a4536d2c4e5de55961100d29f6ec06d666d7426a2faa7cea`
  — `FUN_0053b9b0`, `FUN_0053c050`, `FUN_0053ad10`, `FUN_00476330`,
  `FUN_0045da70`, `FUN_0049c960`.
- `EV_ARMS` = `ev_1cff17585e38a59d67066c6461ff1a7c7bd2c6abdbea8f8cb8045ba1e9da5e9e`
  — `FUN_0049c640`, `FUN_0049c840`, `FUN_0049c130`, `FUN_004a1580`.
- `EV_IT_SIDE` = `ev_b365b0e08b96e392abbdc44e45b4cfdb909a50c98c4bb4de4ac4b05cfcf15e65`
  — `FUN_00478c90`, `FUN_004a1010`, `FUN_004a21a0`, `FUN_004a0660`,
  `FUN_004a1580`.
- `EV_IT_INPUT` = `ev_b0801d7c5bad86483453b83133c77350a5b75e98cae03ed66e614f037fb4d728`
  — `FUN_00546bc0`, `FUN_004984d0`, `FUN_0049ff10`, `FUN_0048c8c0`,
  `FUN_004ce800`, `FUN_004c7b80`, `FUN_004a1d30`.
- `EV_IT_DATA` = `ev_662c35205370cdb9fcf93f8381641b886241020cde4ab460069dc041c19784e8`
  (`DAT_00648530` first column `[0x1d,0x13,0x0b,0x06,0x10]`).
- `EV_IT_SITES` = `ev_5324dacf1806bb80eb236de0f39abf59bb268368d050afdab03d32c1de700c18`
  (BAGLEFT), `ev_efd979a3dbb4eee03ec3d762cda437885640a6bbee8cffacbc56595b340b6b83`
  (BAGRIGHT), `ev_d54d3b7e704c6c5cdba5affe73b71953fa86646b5dfa1dad5175a7ce3a454ba8`
  (`0x648b14`), `ev_53a53c114fe1df5ed39c6ca9874d84084ba688b4f7a0f45924324bb7b5b38a8c`
  (`0x648b38`), `ev_dbcf59a8643b38ed67791b6e33f1929c2dd6659a353e62b49850f9187f907b19`
  (`0x13ae`), `ev_850585e2746a890d74930a95ec59756309a955d06d92832d98c3b5ad40209704`
  (`0x6486a4`).
- `EV_MS_DISP` = `ev_01758c076be9b7b6bcaf0ffa4ca4b24858d584085de0dab62bf3f717f254a59a`
  — `FUN_004c7f70`, `FUN_004ca820`, `FUN_004c7d50`.
- `EV_MS_CORE` = `ev_1ac029d86c652de4cffc32bcf92c6d1f2e9ee7b3990f85d17de98137f6447248`
  — `FUN_004c6d70`, `FUN_004cf960`, `FUN_004d3cc0`, `FUN_004d4b10`,
  `FUN_004d5720`, `FUN_004d6930`.
- `EV_MS_AUX` = `ev_12263a7e2848a3932c2749d37ff197716b7e34045d4ece75ffef5a6c723d4e04`
  — `FUN_004cf480`, `FUN_004cf610`, `FUN_004d66b0`, `FUN_004cdca0`,
  `FUN_004cd310`, `FUN_004fbd10`, `FUN_0053be50`, `FUN_0053c1d0`,
  `FUN_0053c410`, `FUN_0053c010`, `FUN_0053c030`, `FUN_0053acd0`,
  `FUN_0053bbb0`.
- `EV_TRYON` = `ev_c1e063a2e2a5eb5c72ae39f8553b514cb447193f39b54670bab76d7e707ed4a3`
  — `FUN_00499760` case `0x14200064..0x6b` (VA `0x49ae91..0x49aea2`:
  try-on only when record `+4` is `< 0x18` or `> 0x1b`; `0x18..=0x1b`
  jumps to epilogue; passing good calls `FUN_0049fba0` then
  `FUN_0052b480`).
- `EV_MS_HOSTS` = `ev_7d7568596d22eee7572a60b59480f6afc839a8704996fd49e8d90c439cbe545a`
  (`FUN_004cdca0` cap branch `FUN_00478c90(1, 0, &DAT_0064a7d8, 0)`,
  host `0`), `ev_3e48dcd0e3a54ec8f5c4418b5caf72d3061f6f39216b3e17bcb8262181238811`
  (case `0x1a200087` -> `FUN_00478c90(0x14, 0, 0, 0)`, host `0`),
  `ev_b39c081e19dc09e8f49620edcedb7bb1c120372dc1c391439f558f001b516531`
  (case `0x1a200088`: `0x647e08` branch host `0`, `0x647dc0`
  branch host `0x13200048`).
- `EV_INSTALL` = `ev_87b21e7a071de2db46e9a992c94d0643fcd9fcf47e4b7b960d18ba89023497f6`,
  `ev_600fbae7c2abdf151739de6a2d878db358f920a900a3093e7547dcd3726634a9`
  — `FUN_0047c510` scans `\music\*.ojn`, `FUN_00540150` marks
  `0x8000` (`FUN_00540130` count), `FUN_0047ce40` compares catalog
  list with `DAT_0077cd38` and writes `+0x12c`/`+0x130`.
- `EV_TOP100` = `ev_7c45ae99f24b0e47ba8174ade1d2c2644094a398ab486c825be411f47509ae5a`
  — `FUN_004c6d70` finds control `0x1a20007d`, calls `FUN_00409bd0(0)`.
- `EV_CASH_SELECT` = `ev_1b9fe2e8509aae71cea62249ba368f88c455fcd92fa6791b462e5e301835bbf8`
  — `VA 0x45e010` is entry of `FUN_0045e010`, switching on
  `DAT_00768b7c` cases `0..4`; unresolved input is the writer/value of
  `DAT_00768b7c`.
- `EV_PAY` = `ev_3e032b729b8bc256b01c7cbd76053dbf6d11e6dda77ba8dc1bf70abd557f360d`
  — `FUN_004f38b0`, `FUN_004f3b30`, `FUN_004f3d60`, `FUN_004f4330`,
  `FUN_004f4ac0`, `FUN_004f4bd0`, `FUN_004f5150`, `FUN_0053d340`,
  `FUN_0049d560`.
- `EV_DECOMP_IT` = `ev_2d3d45577c0f5585e39c7dbc66c988968f7417f67231ef5d769f41724c2d6b13`,
  `EV_DECOMP_MS` = `ev_1319555886b1a04b299a0e1655f0e99466caa7cedac6dc47f7f7ed45a1219552`,
  `EV_DECOMP_PAY` = `ev_ff3f7b54bd31d2e160f14cdbb4f171340613bb6cb4200c7ab33b919d49cbfdff`
  (complete `decompile_all` exports).

## `src/screens/game/shop.rs` (22)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `goods_scroll_constants_match_the_pinned_exe_arithmetic` | `FUN_0049c640`/`0049c840` `2*delta`, `FUN_0049ead0` `count/2+1+column`, `FUN_0050e320` `+0xc0=4`, `FUN_0050f030` range (`EV_IT_DISP`, `EV_ARMS`, `EV_SCROLL_MGR`, `EV_SCROLL_A`) | CONFIRMED | Exe arithmetic matches; comment already names seam. |
| `thumb_offset_px_truncates_value_times_step_double` | `FUN_0050ee50` assembly: `trunc(value * +0xc8 + base)` (`EV_SCROLL_ASM`) | CONFIRMED | Exe thumb offset matches. |
| `a_track_press_grabs_the_value_to_the_forwarded_cursor_pixel` | `FUN_0050e8d0` track branch sets held, forwards `(x+1,y)`; `FUN_00548940` walks controls; tick `FUN_0050e7c0` → pixel setter `FUN_0050ed00` divides by `+0xc8` (`EV_SCROLL_A`, `EV_SCROLL_MGR`, `EV_SCROLL_B`, `EV_SCROLL_ASM`) | WRONG CODE | Restored `GoodsScroll::arm` pixel grab and pixel→value conversion; renamed test from `a_track_press_arms_only_and_moves_nothing`; staged ppu 1 seam. |
| `a_thumb_only_press_holds_the_drag_and_moves_nothing` | `FUN_0050e8d0` thumb branch stores `+0xc4`, no forward (`EV_SCROLL_A`) | CONFIRMED | Thumb-only branch stays inert. |
| `the_ext_menu_column_widens_the_scroll_range_by_one_unit` | `FUN_0049ead0` tail `count/2+1++0x16c`; `FUN_00499760` case `0x14200099` flips `+0x16c` (`EV_IT_DISP`) | CONFIRMED | Exe landing formula matches. |
| `scroll_step_double_is_the_staged_travel_over_the_value_range` | `FUN_0050f030`: `(track-thumb)/(+0xbc-+0xc0)`, zero when range <= 0 (`EV_SCROLL_A`) | CONFIRMED | Pure staged arithmetic. |
| `arrow_press_moves_one_value_unit_while_the_step_double_is_staged` | `FUN_0050ebf0` multiplies ±1 by `+0xc8`, `FUN_0050ec20` divides by same, truncates (`EV_SCROLL_B`, `EV_SCROLL_ASM`) | CONFIRMED | Cancellation matches exe. |
| `short_lists_hold_at_the_first_row_because_the_span_swallows_the_range` | `FUN_0050ed00` clamps `value = +0xbc - +0xc0` then `<0 → 0` (`EV_SCROLL_B`) | CONFIRMED | Four-row list holds at zero. |
| `forward_arm_resets_an_offset_past_the_count_to_half_minus_seven` | `FUN_0049c640`: offset `> count` → `+0x74/2 - 7` (`EV_ARMS`, `EV_IT_DISP`) | CONFIRMED | Unreachable live notch kept as seam. |
| `backward_arm_clamps_the_offset_at_the_first_row` | `FUN_0049c840`: offset `< 0 → 0` (`EV_ARMS`) | CONFIRMED | Backward clamp matches. |
| `arrow_presses_step_two_rows_and_the_range_holds_the_last_window` | `FUN_0050ebf0`/`50ec20` ±1 unit; `FUN_0049c640` `+2*delta`; `FUN_0049c840` clamp (`EV_SCROLL_B`, `EV_ARMS`) | CONFIRMED | Range and direction match. |
| `arrow_press_without_staged_faces_moves_no_row` | `FUN_0050ec20` zero double path; `FUN_005f7260` runtime path `0x796bc4` initial 0 (`EV_SCROLL_FLAG`, `EV_SCROLL_ASM`) | OPEN DEVIATION | Comment marks OPEN; next step stopped-state read of `0x796bc4` at the arrow call; seam has no live arrow path. |
| `strip_press_arms_the_drag_and_moves_no_row` | `FUN_0050e8d0` thumb branch (`EV_SCROLL_A`) | CONFIRMED | `None` forward holds only. |
| `drag_motion_moves_two_rows_per_track_pixel` | `FUN_0050e7c0` tick → `FUN_0050ed00` pixel/step trunc, `FUN_0049c640`/`50c840` `2*delta` (`EV_SCROLL_A`, `EV_SCROLL_B`, `EV_ARMS`) | WRONG CODE | `drag_to` now divides by staged step double; test stages ppu 1 spans, expectations unchanged. |
| `catalog_landing_clears_the_row_offset_and_the_thumb_value` | `FUN_0049ead0`: `+0x78=0`, value 0, restage range (`EV_IT_DISP`, `EV_SCROLL_A`) | WRONG CODE | `drag_to` conversion fixed; test stages ppu 1 spans before drag. |
| `exe_entry_catalog_uses_the_same_row_window` | `FUN_0049ee90` eight rows from offset (`EV_IT_DISP`) | CONFIRMED | Same window. |
| `category_tab_filters_the_catalog_and_resets_the_offset` | `FUN_00498bc0` + `DAT_00648530` (`EV_IT_DISP`, `EV_IT_DATA`) | CONFIRMED | First column bytes and resets match. |
| `empty_category_tab_holds_the_first_row_with_blank_rows` | `FUN_0049ee90` clears cells; `FUN_0050f030` max=1 -> zero double (`EV_IT_DISP`, `EV_SCROLL_A`) | CONFIRMED | Empty tab inert. |
| `cart_row_press_erases_the_record_at_the_page_relative_slot` | `FUN_00499760` cart row range, `FUN_0053b9b0` erase, `FUN_0053c050` resum (`EV_IT_DISP`, `EV_CART`) | CONFIRMED | Page*5+slot erase matches. |
| `row_pick_stages_the_cart_record_the_catalog_class_allows` | `FUN_00499760` class bytes 1/2/3/0; `FUN_0053ad10` currencies (`EV_IT_DISP`, `EV_CART`) | CONFIRMED | Class routing matches; `CartRecord` now carries item id. |
| `add_sheet_mounts_once_per_notice_code_and_closes_on_the_next_press` | `FUN_00476330` type-0x11 → `FUN_0045d7c0`; `FUN_0045da70` close/mode (`EV_CART`) | CONFIRMED | One sheet per notice, cancel clears. |
| `add_sheet_buttons_add_their_pinned_currency_and_cancel_adds_nothing` | `FUN_0045da70` modes 2/3/0; `FUN_0049c960` `(0x11,0x18)` adds `'G'`/`'C'` (`EV_CART`) | CONFIRMED | Mode/currency mapping matches. |

## `src/screens/side.rs` (82)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `shop_gender_arms_keep_their_byte_and_hand_the_other_face_the_press` | `FUN_00499760` cases `0x14202006/07`: byte `+0x60`, `FUN_0049ff10(other)` (`EV_IT_DISP`, `EV_IT_INPUT`) | CONFIRMED | Byte/face rules match. |
| `shop_gender_filter_keeps_only_the_live_face` | press walk skips `+0x24` zero (`FUN_00546bc0`, `EV_IT_INPUT`) | CONFIRMED | Only two gender codes gated. |
| `shop_maps_to_item_shop_block` | `CStateShop`, `STATE_SHOP`, `State_ItemShop.bnd` staging labels (`EV_IT_DISP` entry names) | CONFIRMED | Pure staging table. |
| `music_shop_maps_to_mshop_block` | `CStateMShop`, `STATE_MUSICSHOP`, `State_MShop.bnd` (`EV_MS_CORE`) | CONFIRMED | Pure staging table. |
| `payment_covers_both_billing_views` | `CDPayment`, `STATE_PAYMENT2`, `State_Payment2.bnd` (`EV_PAY`) | CONFIRMED | Pure staging table. |
| `payment_merges_both_billing_blocks` | `Interface1.opi` payment blocks stage `Pay_Bill.ojs`/`Pay_Gift.ojs`; page literals verified by `EV_PAY` | CONFIRMED | Staging seam. |
| `shop_buy_buttons_answer_contiguous_row_slots` | `FUN_00499760` ITEMBUY `0x14200018..1f` slot mapping (`EV_IT_DISP`) | CONFIRMED | Hit order matches bnd slots. |
| `shop_scroll_arrows_answer_their_staged_bnd_rects` | `FUN_00499760` `0x14200072/73`; arrows absolute bnd rects (`EV_IT_DISP`) | CONFIRMED | No double parent offset. |
| `shop_cart_buy_and_pager_answer_their_staged_buttons` | `FUN_00499760` BUYITEM/cart pager codes (`EV_IT_DISP`) | CONFIRMED | Hit mapping matches. |
| `musicshop_entry_state_keeps_the_promo_and_download_faces_only` | capture v3 entry + `FUN_004cf610`/`FUN_004c7d50` face writes (`EV_MS_AUX`, `EV_MS_DISP`) | OPEN DEVIATION | Filter chrome is capture-pinned; next step rendered oracle manifest with staged faces. |
| `musicshop_entry_keeps_openview_cashfillup_and_boxline_bottom_baked` | capture v3 entry; `FUN_004cf480`/`FUN_004cf610` (`EV_MS_AUX`) | OPEN DEVIATION | Baked-at-rest pixels capture-pinned; next step rendered manifest. |
| `musicshop_entry_keeps_the_baked_sort_button_faces` | capture v4 quiesced pair (`EV_MS_AUX` staging) | OPEN DEVIATION | Baked face capture-pinned; next step rendered manifest. |
| `musicshop_entry_hides_the_catalog_pager_digits` | capture v4 pair; `FUN_004d3cc0` pager digit writes (`EV_MS_CORE`) | OPEN DEVIATION | Entry digit hiding capture-pinned; next step rendered manifest. |
| `musicshop_owned_color_frame_selects_the_row_tier_face` | `FUN_004cf480`/`FUN_004ca?` color selector record; capture v3 frame (`EV_MS_AUX`) | OPEN DEVIATION | Palette/frames capture-pinned; next step staged color face row map. |
| `musicshop_pager_frames_spell_the_exe_01_of_47` | `FUN_004d3cc0` pager digit frames `+0xa0/+0x9c`; capture 01/47 (`EV_MS_CORE`) | CONFIRMED | Digit frame mapping matches; presentation frames from archive. |
| `music_shop_caption_rects_carry_the_pinned_y_offsets` | `FUN_004c72a0` caption offsets (`EV_MS_CORE` entry offsets) | CONFIRMED | Pure geometry seam. |
| `music_shop_row_slots_answer_the_ms_ex_hit_areas` | `FUN_004c7f70` MS_EX range `0x1a01802d..31` (`EV_MS_DISP`) | CONFIRMED | Five slot hit areas match. |
| `music_shop_buy_buttons_tile_per_row_slot` | `FUN_004c7f70` row GEM/WON rects (`EV_MS_DISP`) | CONFIRMED | Tiled row buy mapping matches. |
| `music_shop_sort_and_pager_answer_their_staged_buttons` | `FUN_004c7f70` sort/MSALL/cart pager codes (`EV_MS_DISP`) | CONFIRMED | Dispatch mapping matches. |
| `music_shop_top100_arm_stages_eight_rects_and_answer_each_press` | `State_MShop.bnd` eight TOP100 codes; `FUN_004c6d70` zero property (`EV_MS_CORE`, `EV_MS_DISP`) | CONFIRMED | Archive rects match; data-gated skip. |
| `music_shop_top100_button_answers_its_pinned_rect` | `FUN_004c7f70` range `0x7D..0x84` (`EV_MS_DISP`) | CONFIRMED | Seam hit test. |
| `music_shop_owned_header_codes_route_to_the_three_sort_keys` | `FUN_004d2660` cases `0x1a200016..18` (`EV_MS_AUX`? owned sort routes via dispatch `FUN_004c7f70`) | CONFIRMED | Three owned sort keys match. |
| `music_shop_search_and_cashfillup_buttons_dispatch` | `FUN_004c7f70` cases `0x1a20007c`/`0x1a200009` (`EV_MS_DISP`) | CONFIRMED | Edit is text; search/cashfillup dispatch. |
| `music_shop_download_controls_dispatch_their_pinned_arms` | `FUN_004c7f70` cases `0x1a20000e/0f` (`EV_MS_DISP`) | CONFIRMED | Hit mapping matches. |
| `shop_lists_every_item_in_table_order` | table parse seam; Itemdata order (`EV_IT_DISP` row order) | CONFIRMED | Pure data seam. |
| `music_shop_lists_only_real_songs` | `FUN_004441f0` dead-slot filter (`EV_MS_CORE` catalog parsing) | CONFIRMED | Dead slot filtered. |
| `music_shop_listings_carry_live_free_flags` | 4031 `free_music` staging; `music_shop_rows` build (`EV_MS_DISP` row project) | CONFIRMED | Free flag maps to row. |
| `music_shop_listings_clear_flags_without_answer` | no answer clears flags (`EV_MS_DISP` row project) | CONFIRMED | Missing answer clears. |
| `music_shop_listings_stay_empty_without_catalog` | empty catalog rows (`EV_MS_DISP`) | CONFIRMED | Pure seam. |
| `payment_labels_name_both_billing_views` | `FUN_004f38b0` literals `payment_input.aspx?`/`gift_input.aspx?` (`EV_PAY`) | CONFIRMED | Page names match. |
| `payment_staging_rows_use_the_pinned_page_names` | `PAYMENT_PAGES` staging; literals `EV_PAY` | CONFIRMED | Pure staging table. |
| `payment_url_paths_name_the_pinned_billing_rows` | `FUN_004f38b0` URL literals (`EV_PAY`) | CONFIRMED | Paths match. |
| `payment_view_captions_pair_block_with_path` | label composition; literals `EV_PAY` | CONFIRMED | Pure seam. |
| `itemshop_charge_plate_at_b8_click_opens_cash_charge` | `FUN_00499760` case `0x14200004` only posts busy notice (`EV_IT_DISP`); b8 view capture | OPEN DEVIATION | Comment marks OPEN; next step stopped-state read of `FUN_00556680` argument/list. |
| `wallet_starts_empty_without_wire_data` | no wallet wire word staged; caption seam (`EV_PAY` 5001/5029 words) | CONFIRMED | Pure seam. |
| `wallet_applies_cash_point_refresh_words` | 5029 words (`EV_PAY` payment rows) | CONFIRMED | Pure wire fold. |
| `wallet_applies_sell_success_gem_word` | sell reply gem word (`EV_PAY`) | CONFIRMED | Success folds gem. |
| `wallet_keeps_gem_on_sell_error` | error keeps gem (`EV_PAY`) | CONFIRMED | Error keeps gem. |
| `wallet_applies_purchase_prefix_words` | 5001 `SyncItemPurchasePrefix` words (`EV_PAY`, `EV_DECOMP_PAY`) | CONFIRMED | Fold matches. |
| `wallet_applies_purchase_wallet_pair` | 5001 wallet pair (`EV_PAY`) | CONFIRMED | Pair fold matches. |
| `wallet_applies_music_purchase_words` | 5011 `SyncMusicPurchaseResponse` wallet words (`EV_PAY`, `EV_DECOMP_PAY`) | CONFIRMED | All six words fold. |
| `wallet_applies_character_cash_words` | 2001 character cash words (`EV_PAY`) | CONFIRMED | Six words fold. |
| `wallet_keeps_latest_wire_words` | later fold overwrites (`EV_PAY`) | CONFIRMED | Last-write wins. |
| `total_gem_bar_names_live_gem` | total gem caption seam (`EV_PAY`) | CONFIRMED | Pure caption. |
| `wallet_rows_follow_display_order` | six-row order seam (`EV_PAY`) | CONFIRMED | Order matches. |
| `wallet_row_caption_hides_unknown_amounts` | `--` placeholder seam (`EV_PAY`) | CONFIRMED | Unknown hides. |
| `free_pass_starts_unknown_without_wire_data` | 5026 FreePass state default (`EV_PAY` 5026 row) | CONFIRMED | Pure seam. |
| `free_pass_applies_result_only_body_without_snapshot` | 5026 result-only body (`EV_PAY`) | CONFIRMED | Result-only fold. |
| `free_pass_applies_snapshot_kind_and_expiry` | 5026 info snapshot (`EV_PAY`) | CONFIRMED | Kind/expiry fold. |
| `free_pass_clears_snapshot_on_result_only_follow_up` | later result-only clears snapshot (`EV_PAY`) | CONFIRMED | Snapshot cleared. |
| `free_pass_renders_placeholder_on_unknown_result_code` | unknown code → `--` (`EV_PAY`) | CONFIRMED | Placeholder. |
| `free_pass_names_unknown_verdict_without_guessing` | `0xffffffa2` → UNKNOWN (`EV_PAY`) | CONFIRMED | Unknown verdict. |
| `free_pass_kind_labels_name_every_flag` | FreePass kind labels seam (`EV_PAY`) | CONFIRMED | Five labels match. |
| `music_shop_cash_needs_all_three_wallet_words_to_be_short` | `FUN_004c7f70` cash ladder `DAT_00768b4c/50/54` (`EV_MS_DISP`) | CONFIRMED | Decision matches. |
| `an_unstaged_music_bag_price_keeps_the_checkout_unpinned` | unknown price word -> Unpinned (`EV_MS_DISP`, `FUN_0053c010/30`) | CONFIRMED | Pure seam. |
| `an_empty_music_bag_makes_the_checkout_silent` | `FUN_0053bbb0()==0` ends arm silent (`EV_MS_DISP`, `EV_MS_AUX`) | CONFIRMED | Silent empty bag. |
| `cart_type_icons_hide_on_rows_without_a_cart_record` | `FUN_004a1580` occupied rows only, `FUN_005298e0` clear (`EV_ARMS`, `EV_IT_DISP`) | CONFIRMED | Row occupancy matches. |
| `cart_type_icon_uses_the_occupied_record_frame` | `FUN_005299b0` kind 0 → frame 0 (`EV_ARMS`, `EV_CART`) | CONFIRMED | Frame mapping matches. |
| `cart_row_cells_follow_pinned_child_ordinals_and_record_offsets` | `FUN_005299b0` child cells, record offsets (`EV_CART`) | CONFIRMED | Cells/offsets match; literal adds item_id. |
| `cart_totals_sum_the_local_vector_by_currency_including_zero` | `FUN_0053c050` sums `+0xc`/`+0x10` by byte (`EV_CART`) | CONFIRMED | Sums match. |
| `cart_totals_follow_the_add_time_currency_not_the_catalog_class` | `FUN_0053ad10` copies both words, byte picks sum (`EV_CART`) | CONFIRMED | Add-time currency matches. |
| `cart_pager_digits_zero_pads_tens_and_blanks_empty_units_from_the_vector` | `FUN_004a1580`/`FUN_004a1b10` digits (`EV_ARMS`); capture zero pad | CONFIRMED | Format matches staged pager rule. |
| `shop_control_rows_name_the_rest_frames_and_pager_digits` | rest frames/pager digit map; capture v3 frames | OPEN DEVIATION | Frame indices capture-pinned; next step rendered manifest. |
| `baked_rest_bodies_stay_hidden_at_rest_on_their_faces` | capture v3 entry/cart backdrop comparison | OPEN DEVIATION | Pixel proof capture-pinned; next step rendered manifest. |
| `featured_face_hides_pill_bodies_so_the_card_back_shows` | capture entry-1_1 pill comparison | OPEN DEVIATION | Pixel proof capture-pinned; next step rendered manifest. |
| `extmenu_backdrop_paints_only_while_the_menu_is_open` | `FUN_00499760` case `0x14200099` press kept (`EV_IT_DISP`); backdrop capture | OPEN DEVIATION | Backdrop visibility capture-pinned; next step rendered manifest. |
| `cart_face_flag_gates_the_buy_plate_without_using_a_cart_count` | `FUN_004a1010` `+0x2334` gate on BUYITEM/BAGSORT/pagers (`EV_IT_SIDE`) | CONFIRMED | Gate matches. |
| `entry_frame_selects_one_special_submenu_pair_and_the_dark_card_face` | capture v3 entry frame; `FUN_004984d0` entry selects submenu 0x13 | OPEN DEVIATION | Entry frame/card face capture-pinned; next step rendered manifest. |
| `item_shop_row_count_is_eight` | `FUN_0049ee90` eight cells (`EV_IT_DISP`, `EV_IT_INPUT`) | CONFIRMED | Constant matches. |
| `item_shop_itemname_range_is_eight` | `FUN_0049ee90` `0x1440002c..33` (`EV_IT_DISP`) | CONFIRMED | Range matches. |
| `item_shop_itemwon_range_is_eight` | `FUN_0049ee90`/`FUN_004a21a0` `0x14400054..5B` (`EV_IT_DISP`, `EV_IT_SIDE`) | CONFIRMED | Range matches. |
| `item_shop_itemgem_range_is_eight` | `FUN_004a21a0` GEM cells (`EV_IT_SIDE`, `EV_IT_INPUT`) | CONFIRMED | Range matches. |
| `item_shop_featured_card_count_is_four` | `FUN_0049e8d0`/`FUN_004a21a0` four cards (`EV_IT_DISP`) | CONFIRMED | Count matches. |
| `item_shop_bag_cells_is_ten` | `FUN_00499760` bag cell loop `0x1460003d..46` (`EV_IT_DISP`) | CONFIRMED | Ten cells. |
| `item_shop_cart_rows_is_five` | `FUN_004a1580` five rows (`EV_ARMS`) | CONFIRMED | Five rows. |
| `item_shop_setitem_cards_map_all_four_staged_slots_and_no_other` | `FUN_00499760` `0x1401d088..8b` (`EV_IT_DISP`, `EV_DECOMP_IT`) | CONFIRMED | Four slots; no fifth. |
| `item_shop_category_buttons_is_five` | `FUN_00498bc0` `0x1420100a..0e` (`EV_IT_DISP`) | CONFIRMED | Five tabs. |
| `music_shop_song_rows_is_five` | `FUN_004d3cc0` five-row pages (`EV_MS_CORE`) | CONFIRMED | Five rows. |
| `music_shop_owned_rows_is_twelve` | `FUN_004cdca0` twelve owned slots (`EV_MS_AUX`) | CONFIRMED | Twelve slots. |
| `music_shop_cart_rows_is_five` | `FUN_004cf960` five cart rows (`EV_MS_CORE`) | CONFIRMED | Five rows. |
| `music_shop_pager_songs_per_page_is_twelve` | `FUN_004d3cc0` owned page 12 (`EV_MS_CORE`) | CONFIRMED | Twelve per owned page. |
| `music_shop_top100_range_is_eight` | `0x1A20007D..0x84` dispatch range (`EV_MS_DISP`) | CONFIRMED | Eight rects. |

## `src/screens/game/mod.rs` (147)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `payment_views_leave_the_embedded_web_client_blank` | `FUN_004f3d60`/`FUN_004f4bd0` web host roads; no embedded client in exe (`EV_PAY`) | CONFIRMED | Shell seam presentation. |
| `payment_side_without_staged_rects_paints_nothing` | no staged rects = no painter (`EV_PAY` staging) | CONFIRMED | Pure seam. |
| `payment_entry_queues_no_wire_call` | `FUN_004f38b0` entry builds form; no game opcode (`EV_PAY`) | CONFIRMED | Entry is wire-quiet. |
| `billing_back_uses_the_pinned_close_edge` | `FUN_004f4330` entry-time BACK control `0x1d100001`; close/web handle (`EV_PAY`) | CONFIRMED | Close edge matches. |
| `gift_checkout_reply_stages_the_gift_navigation_literal` | `FUN_0049d560` event `0x1398`, `FUN_004f38b0` gift literal (`EV_PAY`) | CONFIRMED | Gift URL literal matches. |
| `gift_checkout_exit_stages_the_exe_5010_host_message` | `FUN_004f3d60` mode 2 sends `0x1392` (5010) (`EV_PAY`) | CONFIRMED | Exit host message matches. |
| `payment_tutorial_hand_session_visits_both_and_returns` | side hand-session seam over Payment/Tutorial staging (`EV_PAY`) | CONFIRMED | Pure walk seam. |
| `shop_row_toggle_checks_the_cart_and_buy_posts_the_native_sheet` | `FUN_00499760` row pick, BUYITEM case `0x14200070` cash shortfall type-2 + `0x648b38` (`EV_IT_DISP`, `EV_IT_SITES`, `EV_CART`) | CONFIRMED | Checkout accounting fixed at root (`CartRecord` currency sums); assertion matches exe. |
| `shop_gem_shortfall_clears_the_cart_like_the_exe_arm` | `FUN_00499760` case `0x14200070` `FUN_0053c030 > 0x768b44` → `0x648b14`, `FUN_0053acd0` clears (`EV_IT_DISP`, `EV_CART`, `EV_MS_AUX`) | WRONG CODE | `shop_checkout_decision` now sums cart records by currency; test fixture switched to gem-only class rows. |
| `shop_cash_shortfall_keeps_cart_and_opens_confirm_sheet` | `FUN_00499760` case `0x14200070` cash pair → type-2 host `0x14200004` (`EV_IT_DISP`, `EV_IT_SITES`) | CONFIRMED | Cart kept; sheet opens. |
| `the_wallet_cells_show_bare_letters_while_the_message_sheet_is_up` | `FUN_004a21a0` `+0x25a0` skips both wallet writers (`EV_IT_SIDE`) | CONFIRMED | Gate matches; test stages cash row. |
| `a_repeated_row_pick_appends_a_fresh_cart_record` | `FUN_0053dff0` append; class-2 set component refusal (`EV_IT_DISP`, `EV_CART`) | OPEN DEVIATION | Comment already marks set-component file map OPEN; next step stopped-state read of kind-2 components. |
| `cart_row_buy_posts_the_native_sheet_without_a_buy_send` | BUYITEM type-2 sheet `0x648b38`; BACK virtual `0x138f` 5007 (`EV_IT_DISP`, `EV_IT_SITES`) | CONFIRMED | Local sheet + 5007 only. |
| `cart_add_opens_the_cart_face_without_mounting_the_sheet` | class 1/2 row pick adds record, no type-0x11 notice (`EV_IT_DISP`, `EV_CART`) | CONFIRMED | Sheet only mounts on class 3. |
| `shop_entry_hides_the_cart_face_until_a_row_pick_opens_it` | frame pair D4 capture; `FUN_00499760` row pick sets cart flag (`EV_IT_DISP`) | OPEN DEVIATION | Capture-pinned face pair; next step rendered oracle manifest. |
| `shop_white_tooltip_waits_for_a_hovered_shelf_cell` | D5 capture hover rule; no static hover producer read | OPEN DEVIATION | Capture-pinned hover; next step exe hover writer. |
| `shop_buyitem_without_cart_queues_nothing` | `FUN_00499760` case `0x14200070` `FUN_0053bbb0()==0` ends arm silent (`EV_IT_DISP`) | CONFIRMED | Upgraded from old OPEN negative: fresh static confirms silent empty cart. |
| `shop_side_threads_the_staged_scroll_faces_into_the_board` | `FUN_0050f030` widths from thumb/track rects (`EV_SCROLL_A`) | CONFIRMED | Staged 509/63 widths match. |
| `shop_arrow_presses_step_the_offset_and_hold_at_both_range_ends` | `FUN_0050ebf0`→`50ec20` ±1; `FUN_0049c640/840` range (`EV_SCROLL_B`, `EV_ARMS`) | CONFIRMED | Ten-row range matches. |
| `shop_preview_selects_row_and_back_clears` | `FUN_00499760` ITEMPRE/`0x1420006c` revert (`EV_IT_DISP`, `EV_IT_INPUT`) | CONFIRMED | Preview id stable; ITEMBACK clears. |
| `shop_bag_pager_turns_over_staged_owned_inventory` | `FUN_00499760` cases `0x1420004c/4d`: LEFT only while page !=0, RIGHT clamp (`EV_IT_DISP`, `EV_IT_SITES`) | WRONG CODE | `BagPrev` extra wrap-from-zero branch removed; test expects LEFT holds at page 0. |
| `shop_row_prices_come_from_the_staged_catalog` | catalog row price word pass-through (`EV_IT_DISP` row paint) | CONFIRMED | Pure staged seam. |
| `shop_filter_scroll_and_cart_total_follow_the_sweep_frames` | `FUN_00498bc0` tab + `FUN_0049c640` scroll + cart totals (`EV_IT_DISP`, `EV_ARMS`, `EV_CART`) | CONFIRMED | Local state moves; no wire. |
| `shop_browse_chrome_presses_change_scroll_tabs_and_grid` | `FUN_00499760`/`FUN_00498bc0` arms; no 5000-family (`EV_IT_DISP`) | CONFIRMED | All local arms answer. |
| `cart_pager_steps_only_while_the_cart_face_flag_is_set` | `FUN_00499760` cases `0x14200072/73` gate `+0x8cd`, page `+0x8ce` (`EV_IT_DISP`) | CONFIRMED | Right/left gating matches (left at 0 not tested). |
| `bagsort_queues_the_exe_refresh_bag_send` | `FUN_00499760` BAGSORT virtual `0x13ae` (`EV_IT_DISP`, `EV_IT_SITES`) | CONFIRMED | One empty 5038. |
| `shop_wallet_gem_caption_waits_for_wire_data` | 5029 gem word fold (`EV_PAY` 5029 row; shell caption seam) | CONFIRMED | Wire-gated caption. |
| `shop_board_stages_goods_from_avatar_source` | live avatar staging seam + live boot gate | CONFIRMED | Source join staged. |
| `shop_item_cards_paint_slot_zero_portraits_at_staged_itemshow_rects` | `FUN_0049ee90` portrait `FUN_0052e730(id,1)` (`EV_IT_DISP`) | CONFIRMED | Portrait paint seam. |
| `music_shop_board_stages_songs_from_catalog` | catalog parse + `MusicShopState::set_catalog` seam (`EV_MS_CORE`) | CONFIRMED | Pure staging. |
| `shop_unstaged_clicks_land_nowhere` | no staged placements; dispatch requires resolved controls (`EV_IT_DISP`) | OPEN DEVIATION | Comment marks negative OPEN; next step staged-absence proof. |
| `shop_try_on_previews_visible_row_without_touching_equipped` | `FUN_00499760` ITEMPRE arm: category `+4` outside `0x18..=0x1b` enters; `FUN_0049fba0` + `FUN_0052b480` restage (`EV_IT_DISP`, `EV_TRYON`) | WRONG CODE | Inverted category gate fixed; helper stages category `0x17`. |
| `a_valid_cart_sets_the_buy_mode_and_queues_the_5015_send` | `FUN_00499760` `0x14200070` mode `+0x969=1`, virtual `0x1397` (`EV_IT_DISP`) | CONFIRMED | Assertion matches exe; accounting root fix pinned by added test. |
| `giftitem_with_a_valid_cart_writes_mode_two_and_sends_the_5015` | `FUN_00499760` `0x14200071` mode 2, `0x1397` (`EV_IT_DISP`) | CONFIRMED | Gift ladder matches. |
| `an_empty_cart_buy_click_is_silent_without_a_notice_or_send` | `FUN_00499760` case `0x14200070` empty cart silent (`EV_IT_DISP`) | CONFIRMED | No sheet/send. |
| `a_gem_shortfall_blocks_the_static_payment_leg` | `FUN_00499760` gem total `+0x18` vs `0x768b44`, `0x648b14` (`EV_IT_DISP`) | WRONG CODE | Fixture now uses gem-only class row with price 500; accounting uses cart records. |
| `checkout_totals_follow_the_cart_record_currency_words` | `FUN_0053c050` sums by record currency; `FUN_0053c010/30` compare (`EV_CART`, `EV_MS_AUX`, `EV_IT_DISP`) | WRONG CODE | Added red-capable root regression: board price 9500/250 vs record won 100/gem 250 approves only with cart-record sums. |
| `occupied_worn_slot_posts_the_exe_notice_and_blocks_the_try_on` | `FUN_00499760` ITEMPRE gate: category `0x17` enters, slot 2 passes, `+0x8ad` posts `0x648878` (`EV_IT_DISP`, `EV_TRYON`) | WRONG CODE | Inverted category gate fixed; test stages category `0x17`. |
| `category_in_the_skip_range_stages_nothing_and_posts_no_notice` | `FUN_00499760` ITEMPRE: category `0x18..=0x1b` jumps to epilogue (`VA 0x49ae91..0x49aea2`; `EV_IT_DISP`, `EV_TRYON`) | WRONG CODE | Test renamed from `a_wrong_category_preview_press_...`; checks all four skip-range categories and stages nothing. |
| `a_mismatched_worn_slot_posts_the_exe_gender_notice` | `FUN_00499760` ITEMPRE: category `0x17` enters, worn-slot mismatch posts `0x6488e4` (`EV_IT_DISP`, `EV_TRYON`) | WRONG CODE | Inverted category gate fixed; test stages category `0x17`. |
| `itemback_restores_the_full_equipped_block_not_one_slot` | `FUN_00499760` case `0x1420006c` copies `0x2190` bytes (`EV_IT_DISP`) | CONFIRMED | Full block restore. |
| `shop_preview_overrides_equipped_slot_for_render` | equip-slot rule seam (`FUN_0049fba0`, `EV_IT_DISP`, `EV_TRYON`) | WRONG CODE | Inverted category gate in preview path fixed; helper stages `0x17`. |
| `shop_revert_restores_equipped_avatar` | ITEMBACK/leave clears try-on (`EV_IT_DISP`, `EV_TRYON`) | WRONG CODE | Inverted category gate in preview path fixed; helper stages `0x17`. |
| `item_shop_back_button_returns_and_queues_empty_5007` | BACK `0x14200002`, virtual `0x138f` (`EV_IT_DISP`) | CONFIRMED | One empty 5007. |
| `item_shop_go_myroom_enters_myroom_without_an_exit_send` | `FUN_00499760` case `0x14200003` `FUN_00478c50(4)` (`EV_IT_DISP`) | CONFIRMED | Enters MyRoom state, no 5007. |
| `shop_extmenu_toggle_cycles_twelve_filters_and_group_visibility` | `FUN_00499760` case `0x14200099` flips `+0x5b`, clears `+0x5f`, reseeds (`EV_IT_DISP`) | CONFIRMED | State cycle matches. |
| `shop_extmenu_toggle_is_ignored_while_the_gate_is_closed` | `FUN_00499760` case `0x14200099` tests `+0x5f !=0` (`EV_IT_DISP`) | CONFIRMED | Closed gate ignored. |
| `shop_itemvacate_notice_needs_the_owned_bag_face_closed` | `FUN_00499760` case `0x14200005` gate `+0x8cd==0` (`EV_IT_DISP`) | CONFIRMED | Cart face blocks vacate. |
| `shop_itemvacate_notice_uses_the_special_item_and_item_word_branches` | `FUN_00499760` case `0x14200005` special `0x23/0x24` / item word (`EV_IT_DISP`) | CONFIRMED | Branch strings/types match. |
| `shop_conference_posts_the_type_twenty_notice` | `FUN_00499760` case `0x142000b6` `FUN_00478c90(0x14,0,0,0)` (`EV_IT_DISP`, `EV_IT_SIDE`) | CONFIRMED | Type `0x14`. |
| `shop_messenger_press_posts_the_global_notice_and_stages_both_alarm_lamps` | `FUN_00499760` case `0x142000b8` `FUN_004a3060` + global branch (`EV_IT_DISP`) | CONFIRMED | Three notice branches match. |
| `shop_character_staging_feeds_the_level_and_nickname_caption` | `FUN_004a0660` reads `0x77cd20`/`0x77cd05` (`EV_IT_SIDE`) | CONFIRMED | ` Lv.%d:%s` caption. |
| `shopmaster_press_cycles_the_npc_greeting_voice_slots` | `FUN_00498bc0` case `0x14600053`, global wrap >6→4 (`EV_IT_DISP`) | CONFIRMED | Slots `0x2c/2d/2e/2c`. |
| `shopmaster_greeting_plays_the_installed_npc_voice_bank` | audio bank staging seam + `FUN_00498bc0` cue slots (`EV_IT_DISP`) | CONFIRMED | Four presses play installed voices. |
| `shop_luckybag_and_shopmaster_stage_their_view_flags_between_bag_faces` | `FUN_00499760` cases `0x14600086`/`0x14600053`/`0x1460006d/6e` (`EV_IT_DISP`) | CONFIRMED | Flags/planet/submenu/category match. |
| `shop_bag_pager_holds_left_at_first_page_and_clears_the_selected_row` | `FUN_00499760` cases `0x1420004c/4d` (`EV_IT_DISP`, `EV_IT_SITES`) | WRONG CODE | Rewritten from wrap-at-first-page; BAGLEFT holds at 0, clears selection; renamed. |
| `shop_bag_cell_selects_the_paged_index_and_posts_its_category_notice` | `FUN_00499760` case range `0x1460003d..46`, `page*10 + slot`, category targets (`EV_IT_DISP`) | CONFIRMED | Paged index and targets match. |
| `shop_bag_selection_frame_paints_over_picked_cell_not_at_origin` | dead `0x14600047` staged rect + paint keep seam; no fresh exe paint read | OPEN DEVIATION | Presentational frame placement; next step rendered manifest. |
| `shop_bag_cell_with_a_worn_item_posts_the_occupied_slot_notice` | `FUN_00499760` bag cell nonzero worn word → type `0x0d` (`EV_IT_DISP`) | CONFIRMED | Occupied notice matches. |
| `shop_locked_bag_cell_selects_nothing_and_posts_no_notice` | `FUN_00499760` special-pair gate skips selection (`EV_IT_DISP`); pair values staged | OPEN DEVIATION | Comment marks OPEN negative; next step pinned pair values. |
| `shop_girl_press_hides_the_last_two_submenu_captions` | `FUN_004a0660` submenu caption from `DAT_00648530[submenu][category]`, `-1` hides (`EV_IT_SIDE`, `EV_IT_DATA`) | OPEN DEVIATION | Caption texts/visibility frame OPEN in comment; next step qualified frame both genders. |
| `shop_planet_up_wraps_one_to_twelve_and_down_wraps_back` | `FUN_00499760` cases `0x14200008/09` 1↔12 step tables (`EV_IT_DISP`) | CONFIRMED | Wrap table matches. |
| `shop_planet_turn_hides_the_grid_reseeds_and_refreshes_the_context` | `FUN_00499760` cases `0x08/09`: hide grid, caption, 2 reseeds, flags `[0,0,1]` (`EV_IT_DISP`) | CONFIRMED | State writes match. |
| `shop_gender_press_writes_the_byte_and_hides_the_other_button` | `FUN_00499760` GIRL/BOY byte `+0x60` and `FUN_0049ff10(other)` (`EV_IT_DISP`, `EV_IT_INPUT`) | CONFIRMED | Byte/face handoff matches. |
| `shop_gendered_press_at_the_shared_rect_flips_the_live_face` | `FUN_00546bc0` press walk skips `+0x24==0`; shared rect (`EV_IT_INPUT`) | CONFIRMED | Twin face receives press. |
| `shop_entry_seeds_the_gender_face_from_the_character_record_byte` | `FUN_004984d0` reads `DAT_0077cd28`, `FUN_0049ff10(code)` (`EV_IT_INPUT`) | CONFIRMED | Entry face matches. |
| `shop_gender_press_calls_the_context_refresher_for_the_staged_role` | `FUN_00499760` GIRL/BOY three-way refresher `FUN_0049ead0/e2d0/f0c0` (`EV_IT_DISP`) | CONFIRMED | Refresher branch matches. |
| `item_shop_static_back_arm_sends_the_same_empty_5007` | `FUN_00499760` case `0x14200002` virtual `0x138f` (`EV_IT_DISP`) | CONFIRMED | Same empty 5007. |
| `shop_gift_buttons_record_noop_and_queue_nothing` | gift controls web-only, no game opcode (`EV_IT_DISP`; http gift page) | OPEN DEVIATION | Comment marks negative OPEN; next step web/gift wire capture. |
| `shop_balances_update_after_every_wallet_fold` | 5029/5001 wallet words (`EV_PAY` folds) | CONFIRMED | Each fold updates its cell. |
| `shop_avatar_pane_stacks_equipped_figure_from_installed_avatar` | `FUN_0048c8c0` stored origin and worn stack (`EV_IT_INPUT`); data-gated | CONFIRMED | Archive soak seam. |
| `shop_cart_total_uses_staged_prices_after_the_pinned_5001_wallet_fold` | 5001 words wallet only (`EV_PAY` 5001/`EV_DECOMP_PAY`); cart totals from records (`EV_CART`) | CONFIRMED | Wallet fold never replaces cart sum. |
| `shop_cart_money_total_follows_checked_rows` | cart totals from records (`EV_CART` `FUN_0053c050`) | CONFIRMED | Sum follows picks. |
| `music_shop_cashfillup_posts_id_0x12_and_the_next_press_dismisses_it` | `FUN_004c7f70` case `0x1a200009` `FUN_00556680(0)==0` → notice `0x12` (`EV_MS_DISP`) | CONFIRMED | Notice id matches. |
| `cashfillup_press_stages_the_exe_charge_request_shape_tier0` | charge host literals/`USER_INDEX_ID=` form shape (`EV_PAY` `0x45e010` row; `EV_MS_DISP` case) | CONFIRMED | Tier0 seam. |
| `music_shop_search_press_keeps_the_web_body_from_the_entry_arm_tier0` | `FUN_004c7f70` case `0x1a20007c` filters local, no `FUN_004d3170` (`EV_MS_DISP`) | CONFIRMED | Web body unchanged. |
| `music_shop_cashfillup_inks_its_client_side_notice_caption` | `FUN_004c7f70` case `0x1a200009` calls `FUN_00478c90(0x12, 0, 0, 0)` (empty text); hub routes `0x12` to `FUN_0045e450` cash-bill opener; no local caption literal | OPEN DEVIATION | Our caption over the staged CASHFILLUP rect is shell presentation; next evidence step: qualified press frame with the web host suppressed plus stopped-state read of the notice queue record. |
| `music_shop_exit_cues_the_pinned_back_slot` | `FUN_004c7f70` case `0x1a200008` cues `0x23`, host `0x138f` (`EV_MS_DISP`, `EV_DECOMP_MS`) | CONFIRMED | Cue slot matches. |
| `room_itemshop_shortcut_cues_slot_0x0a` | Room dispatch `FUN_0048fd20` case `0x13200008` cues `10` (existing static; `docs/parity/room.md`) | CONFIRMED | Existing cue pin; Room audit owns room side. |
| `shop_submenu_press_before_any_category_cues_the_entry_row` | `FUN_00497f60` zero category; `DAT_00648530` row 0 word `0x1d` (`EV_IT_DATA`) | CONFIRMED | Entry row cues 0x0a. |
| `shop_tab_presses_cue_their_pinned_slots` | `FUN_00498bc0` category/submenu/theme cues (`EV_IT_DISP`) | CONFIRMED | Slots 0x0a / 0x1c match. |
| `shop_list_scroll_arrows_cue_by_spend_direction` | `FUN_0049c640` cues `0x14`, `FUN_0049c840` cues `0x13` (`EV_ARMS`) | CONFIRMED | Direction cues match. |
| `music_shop_back_button_returns_and_queues_empty_5007` | `FUN_004c7f70` case `0x1a200008` host `0x138f` (`EV_MS_DISP`) | CONFIRMED | Empty 5007. |
| `music_shop_prices_diff_and_wallet_reach_the_painted_side_board` | row painter + table 3 prices + wallet (`EV_MS_CORE`/`EV_MS_DISP`) | CONFIRMED | Painter seam with staged params. |
| `music_shop_sorts_pages_and_row_buys_without_a_wire` | sort/MSALL/row buy arms (`EV_MS_DISP`) | CONFIRMED | No wire from pager/buy. |
| `music_shop_my_title_sort_orders_owned_rows_and_clears_marks` | `FUN_004d2660` direction flip; initial word `FUN_004d6930(0)` not decoded (`EV_MS_CORE`, `EV_MS_AUX`) | OPEN DEVIATION | Comment marks initial direction OPEN; next step config read. |
| `music_shop_my_title_sort_toggles_direction_on_the_second_press` | `FUN_004d2660` flips `+0x370+index*4` (`EV_MS_AUX`, `EV_MS_DISP`) | CONFIRMED | Direction toggles. |
| `music_shop_owned_header_flips_the_new_keys_direction_word` | `FUN_004d2660` flips per key (`EV_MS_AUX`) | CONFIRMED | Each header own word. |
| `music_shop_rank_header_flips_its_direction_word_on_repeat` | `FUN_004d5720` flips `+0x194+index*4` (`EV_MS_CORE`) | CONFIRMED | Repeat press reverses. |
| `music_shop_my_playtime_sort_routes_to_its_owned_key` | `FUN_004d2660` routes `0x1a200016..18` (`EV_MS_AUX`) | CONFIRMED | PlayTime key matches. |
| `music_shop_my_downloadstatus_sort_routes_to_its_owned_key` | `FUN_004d2660` routes owned keys (`EV_MS_AUX`) | CONFIRMED | DownloadStatus key matches. |
| `music_shop_myall_left_holds_and_right_clamps_across_owned_pages` | `FUN_004c7f70` cases `0x1a20000c/0d`: LEFT only page !=0, RIGHT clamp (`EV_MS_DISP`) | WRONG CODE | `MyPrev` holds at page 0; test rewritten to hold/step/clamp. |
| `music_shop_myall_turn_refreshes_the_twelve_owned_marks` | same cases; marks refresh on turn (`EV_MS_DISP`) | WRONG CODE | Test now uses RIGHT to page 2 then LEFT to page 1; marks clear. |
| `music_shop_myall_pager_is_gated_while_a_download_runs` | cases `0x0c/0d` gate `+0x112` download word (`EV_MS_DISP`) | CONFIRMED | Download blocks pager. |
| `music_shop_search_uses_a_lowercased_substring_and_marks_hits` | `FUN_004c7f70` case `0x1a20007c` `_strlwr` containment (`EV_MS_DISP`) | CONFIRMED | Search matches. |
| `music_shop_search_reports_empty_text_repeated_queries_and_no_hits` | case `0x1a20007c` literals `0x64a654`/`0x64a628` (`EV_MS_DISP`) | CONFIRMED | Prompt/no-hit branches match. |
| `music_shop_search_edit_inks_its_hint_until_text_is_typed` | edit object text `FUN_00517fb0` (`EV_MS_DISP` search row); hint pixels capture | OPEN DEVIATION | Hint/draft glyph pixels presentational; next step rendered manifest. |
| `music_shop_lightboard_rest_notice_yields_to_the_hover_tooltip` | `FUN_004c7b80` fallback literal; hover tooltip line walk `0x1c` stride (`EV_IT_INPUT`); rest-vs-hover pixels capture-pinned | OPEN DEVIATION | Tooltip line walk is static, but which notice yields to hover is capture-pinned; next evidence step: state-matched rendered oracle manifest. |
| `music_shop_lightboard_tooltip_renders_each_staged_line` | `FUN_004c7b80` 0x1c-stride line walk (`EV_IT_INPUT`); synthetic text seam | CONFIRMED | Pure staged painter seam. |
| `music_shop_msall_left_holds_at_the_first_page_and_right_clamps_at_the_last` | cases `0x1a20000a/0b` page only when non-zero; right clamp (`EV_MS_DISP`) | WRONG CODE | `MsPrev` holds at 0; test rewritten and renamed. |
| `music_shop_msall_page_turn_clears_the_staged_preview_and_rank_plates` | cases `0x0a/0b` clear plate/rank headers + rebuild (`EV_MS_DISP`) | CONFIRMED | Page turn clears plates. |
| `music_shop_genre_filter_resets_page_and_search_and_stages_its_frame` | tier arm writes `+0x14e`, page 0, search 0, frame tier+1 (`EV_MS_DISP`) | CONFIRMED | Reset/frame match. |
| `gold_tier_button_selects_the_gold_label_bucket` | tier arm `0x1a201011`; `FUN_004cc980` bucket 1 (`EV_MS_DISP`) | CONFIRMED | Gold bucket matches. |
| `black_tier_button_selects_the_black_label_bucket` | tier arm `0x1a201012`; bucket 2 (`EV_MS_DISP`) | CONFIRMED | Black bucket matches. |
| `blue_tier_button_selects_the_blue_label_bucket` | tier arm `0x1a201013`; bucket 3 (`EV_MS_DISP`) | CONFIRMED | Blue bucket matches. |
| `red_tier_button_selects_the_red_label_bucket` | tier arm `0x1a201014`; bucket 4 (`EV_MS_DISP`) | CONFIRMED | Red bucket matches. |
| `silver_tier_button_selects_the_silver_label_bucket` | tier arm `0x1a201015`; bucket 5 (`EV_MS_DISP`) | CONFIRMED | Silver bucket matches. |
| `tier_hints_match_the_exe_literals_byte_for_byte` | `FUN_004ca820` five literal VAs `0x64a7ac/78c/76c/748/730` (`EV_MS_DISP`) | CONFIRMED | Seam literal table. |
| `new_tier_button_stores_tier_zero_and_keeps_the_plate_caption_free` | tier arm admits `0x1a201010`, stores 0, `FUN_004ca820` excludes base (`EV_MS_DISP`) | CONFIRMED | Tier 0 + no caption. |
| `tier_press_restarts_the_six_rank_header_directions_ascending` | tier arm memset `+0x194` 0x18, writes `+0x14e`; `FUN_004d5720` (`EV_MS_DISP`, `EV_MS_CORE`) | WRONG CODE | Shell selector now only holds 6/7 for 3KEY/7KEY; test presses 3KEY before tier; header presses keep selector. |
| `music_shop_genre_filter_inks_all_four_box_line_frames` | tier arm frames four box plates at tier+1 (`EV_MS_DISP`) | CONFIRMED | Four-frame paint seam. |
| `music_shop_row_pick_feedback_stages_cart_without_a_buy_wire` | MS_EX row pick adds cart, no 5015; exe press frame open (`EV_MS_DISP`) | OPEN DEVIATION | Comment marks exe press frames OPEN; next step 5015 tap. |
| `music_shop_row_pick_inks_the_staged_row_chrome` | row pick hit is exe-pinned (`FUN_004c7f70` MS_EX range); row chrome is ours-by-design over staged rect | OPEN DEVIATION | Ours-by-design row chrome has no exe static; next evidence step: rendered oracle manifest with a picked row. |
| `music_shop_row_pick_stages_the_cart_and_cart_buy_sends_one_empty_5015` | case `0x1a20005d` virtual `0x1397` after gates (`EV_MS_DISP`); gate values staged | CONFIRMED | One empty 5015. |
| `music_shop_msall_left_holds_and_right_clamps_without_a_wire` | cases `0x1a20000a/0b` (`EV_MS_DISP`) | WRONG CODE | Rewritten to LEFT hold/step and RIGHT clamp; renamed. |
| `refused_music_purchase_notice_owns_the_next_click_without_a_wire` | notice contract native by design; Tier 2 guard in session (`EV_PAY` notice row) | OPEN DEVIATION | Comment marks seam native; next step 5011 failure gallery frame. |
| `payment2_failure_notice_uses_the_mcash_tone_band_without_a_wire` | mcash tone assumed older version; 5024 failure pixel OPEN (`EV_PAY` 5024 row) | OPEN DEVIATION | Comment marks presentation ASSUMED; next step 7.55 5024 failure frame. |
| `music_buy_folds_owned_songs_into_shop_board_and_select` | 5011 reply fold + wallet words (`EV_PAY`; `EV_DECOMP_PAY`) | CONFIRMED | Fold seam matches. |
| `music_shop_row_buy_adds_the_catalog_song_and_invokes_buyitem` | MS_EX handler: cap notice host row code, duplicate host 0 `0x6486a4`, add helper, vtable `0x1a20005f` (`EV_MS_DISP`, `EV_IT_SITES`) | WRONG CODE | Duplicate notice host changed to 0; CartFull host to row code; test asserts host 0. |
| `a_music_shop_buy_press_writes_mode_one_and_queues_the_5015` | case `0x1a20005d` mode 1 + `0x1397` (`EV_MS_DISP`) | CONFIRMED | Mode/send match. |
| `a_music_shop_gift_press_writes_mode_two_and_queues_the_5015` | case `0x1a200073` mode 2 + `0x1397` (`EV_MS_DISP`) | CONFIRMED | Mode/send match. |
| `a_music_shop_gem_shortfall_posts_its_notice_and_queues_nothing` | case `0x1a20005d` gem total > global → `0x64a66c`, no mode/send (`EV_MS_DISP`) | CONFIRMED | Fresh static; old OPEN marker stale. |
| `a_music_shop_cash_shortfall_posts_its_notice_and_queues_nothing` | case `0x1a20005d` cash pairs → `0x648b38` host `0x1a200009` (`EV_MS_DISP`) | CONFIRMED | Fresh static; old OPEN marker stale. |
| `a_busy_web_gate_makes_the_music_shop_payment_silent` | `FUN_00556680(0)` nonzero ends both arms (`EV_MS_DISP`) | CONFIRMED | Silent busy gate. |
| `music_shop_conference_and_messenger_post_their_pinned_notices` | case `0x1a200087`: `FUN_00478c90(0x14,0,0,0)` host `0`; case `0x1a200088`: `0x647dc0` host `0x13200048`, `0x647e08` host `0` (`EV_MS_DISP`, `EV_MS_HOSTS`) | WRONG CODE | Conference and messenger hosts fixed; tests assert host `0`, `0x13200048`, `0`. |
| `music_shop_rank_headers_select_their_table_and_clear_the_search` | cases `0x7e..83`: 3KEY→6, 7KEY→7, TITLE/DIFF/BPM/PRICE keep selector (`EV_MS_CORE`, `EV_MS_DISP`) | WRONG CODE | Shell `rank_key` now selector 6/7 only; test expectations rewritten. |
| `music_shop_entry_clears_the_top100_press_and_stages_no_ranking_board` | `FUN_004c6d70` finds `0x1a20007d`, calls `FUN_00409bd0(0)` (`EV_MS_CORE`, `EV_TOP100`) | CONFIRMED | Static pin now cited; stale OPEN comment removed; ranking content is a separate OPEN row. |
| `music_shop_top100_press_reaches_staged_chrome_without_a_wire` | TOP100 press range `0x1A20007D..84` (`EV_MS_DISP`); entry clears press property via `FUN_00409bd0(0)` (`EV_TOP100`); no standings source | OPEN DEVIATION | Press marker is ours-by-design chrome; next evidence step: 5011 rank source or rendered oracle manifest. |
| `download_progress_advances_the_row_readout_and_styles_the_bars` | `FUN_004cef60`/`FUN_004f7a10` style/index; numeric/notify OPEN (`EV_MS_DISP`) | OPEN DEVIATION | Comment marks numeric/notify OPEN; next step two mid-download frames. |
| `idle_music_shop_progress_keeps_the_panel_groove_border` | `FUN_004ce800` clips progress to value-scaled width (`EV_IT_INPUT`) | CONFIRMED | Idle width zero paints nothing. |
| `down_cancel_asks_before_dropping_the_active_queue_from_boot` | case `0x1a20000f` asks only while transfer stands (`EV_MS_DISP`); confirm clear OPEN | OPEN DEVIATION | Comment marks OPEN; next step confirm handler + 0x20000004. |
| `down_start_queues_the_marked_songs_through_the_staged_worker` | case `0x1a20000e` gates then starts worker (`EV_MS_DISP`) | CONFIRMED | Start gate and queue match. |
| `cart_rows_remove_a_pick_and_the_cart_pager_holds_at_the_first_page` | cart row range + case `0x1a20005e/5f` LEFT only page!=0 (`EV_MS_DISP`) | WRONG CODE | Test rewritten hold at first page; renamed. |
| `music_delete_asks_before_clearing_the_marked_rows_from_boot` | case `0x1a20007a` asks once (`EV_MS_DISP`); confirmed clear OPEN | OPEN DEVIATION | Comment marks OPEN; next step type-2 confirm handler. |
| `select_all_marks_then_clears_every_owned_row_from_boot` | case `0x1a200084`: `+0x450` zero marks ≤5, nonzero clears (`EV_MS_DISP`, `EV_MS_AUX`) | WRONG CODE | Shell now clears when any row is marked and caps mark path at 5; test has 3 rows so passes. |
| `a_sixth_owned_row_click_posts_the_five_song_notice_and_keeps_five_marks` | `FUN_004cdca0` cap branch `FUN_00478c90(1,0,&DAT_0064a7d8,0)`, host `0` (`EV_MS_AUX`, `EV_MS_HOSTS`) | WRONG CODE | Cap notice host changed to `0`; test asserts host `0`. |
| `owned_rows_show_their_own_check_and_download_marks_from_boot` | row mark offsets `-2/-4` (`EV_MS_AUX`); mark meanings OPEN | OPEN DEVIATION | Comment marks mark meanings OPEN; next step 4031/install semantics. |
| `music_shop_installed_mark_comes_from_the_local_chart_scan` | `FUN_0047c510` scans `\music\*.ojn`; `FUN_00540150` marks `0x8000` (`FUN_00540130` count); `FUN_0047ce40` compares catalog with `DAT_0077cd38`, writes `+0x12c`/`+0x130` (`EV_INSTALL`) | CONFIRMED | Pinned local scan; stale OPEN removed; test exercises local chart mark. |
| `musicshop_entry_panel_reads_the_exe_twelve_song_order` | v3 capture order; hidden selector OPEN (`EV_MS_CORE` catalog seam) | OPEN DEVIATION | Comment marks selector OPEN; next step hidden server selector. |
| `musicshop_entry_rows_carry_their_staged_label_tiers` | `stage_tier_labels` buckets; `OJNList.dat` table 5 (`EV_MS_DISP` tier arm) | CONFIRMED | Synthetic label plumbing. |
| `musicshop_painted_color_tags_match_the_exe_label_faces` | `MShop_MMY_Color.ojs` frames 0/2/4 capture | OPEN DEVIATION | Pixel comparison capture-pinned; next step rendered manifest. |
| `music_shop_tab_images_switch_the_owned_face_from_boot` | `FUN_004c7d50` writes `+0x90` 0/1 (`EV_MS_DISP`) | CONFIRMED | Tab writes flip shell face. |
| `music_shop_unstaged_clicks_land_nowhere` | no staged placements; dispatch resolves controls (`EV_MS_DISP`) | OPEN DEVIATION | Comment marks negative OPEN; next step staged absence proof. |
| `shops_hand_session_browses_and_buys` | offline hand session over public seams (`EV_IT_DISP`, `EV_IT_SITES`) | CONFIRMED | Session hash changes each step. |
| `shop_chrome_sweep_presses_every_staged_control` | every staged arm mapped by `FUN_00499760`/`FUN_00498bc0` (`EV_IT_DISP`) | CONFIRMED | Sweep arms and holds match. |
| `music_shop_chrome_sweep_presses_every_staged_control` | all staged arms by `FUN_004c7f70` (`EV_MS_DISP`) | WRONG CODE | Cart PREV hold at page 0 assertion updated. |
| `jamcard_host_arm_stages_the_exe_page_line_and_queues_no_wire` | `FUN_004f4bd0` jamcard page + `USER_INDEX_ID=`, no wire (`EV_PAY`) | CONFIRMED | Page line matches; wire-quiet. |

## `src/screens/paint.rs` (39)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `featured_card_figures_land_on_the_pinned_exe_baseline_for_each_parent` | capture `060ab2af…` figure origins (522/669 etc.) | OPEN DEVIATION | Capture-pinned layout; next step rendered manifest. |
| `featured_card_blits_the_full_body_sprite_at_the_exe_native_box` | capture `postfix-featured.png` origin | OPEN DEVIATION | Capture-pinned; next step v6 re-pair. |
| `card_attribute_lines_name_the_exe_experience_and_jam_bonuses` | strings at VA `0x64c6cc`/`0x64c6b4` (existing pin; `EV_IT_SIDE` row model) | CONFIRMED | Line builder seam matches pinned strings. |
| `card_attribute_lines_leave_zero_bonus_cells_blank` | same builder; zero cells blank | CONFIRMED | Seam. |
| `a_cart_face_does_not_ink_set_item_price_rows` | `FUN_004a21a0` face branch `+0x144` (`EV_IT_SIDE`) | CONFIRMED | Dark price cells match. |
| `featured_price_row_inks_a_green_won_glyph_and_a_gold_gem_glyph` | capture colour prefixes | OPEN DEVIATION | Glyph colours capture-pinned; next step rendered manifest. |
| `featured_price_digits_stay_bright_neutral_inside_both_digit_boxes` | capture digits `0x318c` core | OPEN DEVIATION | Capture-pinned; next step rendered manifest. |
| `featured_price_row_blits_one_sprite_frame_per_glyph_at_the_pinned_pitch` | archived 12-frame atlas seam (`EV_IT_INPUT` `FUN_004a1d30` 9px pitch) | CONFIRMED | Synthetic atlas seam matches pitch/frames. |
| `staged_shop_price_fonts_come_from_the_exe_archive_atlas` | `Interface1.opi` font entries offsets/sizes; data-gated | CONFIRMED | Archive soak seam. |
| `featured_price_row_inks_the_real_archive_glyph_raster` | archive glyph rasters; data-gated | CONFIRMED | Archive soak seam. |
| `caption_cell_ink_lands_two_pixels_below_the_exe_cell_top` | capture v3 cell bearing y+2 | OPEN DEVIATION | GDI bearing capture-pinned; next step text origin. |
| `shop_gem_cell_reads_the_exe_zero_when_no_price_word_is_pinned` | capture entry `05b24e64` gem zero; table map OPEN | OPEN DEVIATION | Comment marks OPEN; next step table→`+0x18` map. |
| `featured_shop_face_inks_card_titles_but_not_row_cells` | `FUN_0049ee90` flat-only vs `FUN_0049e8d0` titles (`EV_IT_DISP`, `EV_IT_SIDE`) | CONFIRMED | Face branch matches. |
| `shop_notice_text_inks_only_the_staged_top_strip_pair` | staged notice seam, no exe content claim | CONFIRMED | Pure seam. |
| `shop_identity_and_ten_skillcount_captions_ink_staged_cells` | `FUN_004a0660` ` Lv.%d:%s`, ten SKILLCOUNT cells (`EV_IT_SIDE`) | CONFIRMED | Staged captions match. |
| `shop_gem_price_cell_inks_an_explicit_pinned_word` | staged explicit gem word seam (`EV_IT_SIDE` painter) | CONFIRMED | No live value claimed. |
| `shop_board_paints_names_prices_and_wallet_at_staged_rects` | `FUN_0049ee90` names, `FUN_004a21a0` prices, `FUN_004a0660` wallet (`EV_IT_DISP`, `EV_IT_SIDE`) | CONFIRMED | Staged cells ink. |
| `shop_wallet_cells_ink_digits_without_captions_or_placeholders` | `FUN_004a1d30` digits only, unknown blank (`EV_IT_SIDE`, `EV_IT_INPUT`) | CONFIRMED | Captions/placeholder absent. |
| `wallet_numeral_cell_ink_height_and_first_row_match_the_exe` | capture myroom crop h11/row422 | OPEN DEVIATION | Glyph height capture-pinned; next step fixed-cell raster. |
| `lightboard_notice_cell_ink_height_and_first_row_match_the_exe` | capture h10/row21 | OPEN DEVIATION | Hangul raster capture-pinned; next step fixed-cell raster. |
| `lightboard_rest_notice_uses_the_fallback_when_no_line_is_staged` | `FUN_004c7b80` fallback literal VA `0x64a5bc` (`EV_IT_INPUT`) | CONFIRMED | Fallback source matches. |
| `shop_preview_and_bag_pager_ink_their_staged_rects` | staged preview/pager painter seam (`EV_IT_DISP` control codes) | CONFIRMED | Pure seam. |
| `shop_board_paints_won_balance_and_cart_totals_at_staged_rects` | `FUN_004a21a0` W/G totals (`EV_IT_SIDE`, `EV_CART`) | CONFIRMED | Staged rects ink. |
| `cart_total_cells_ink_vector_sums_including_an_empty_cart` | `FUN_004a21a0`/`FUN_0053c050` totals (`EV_IT_SIDE`, `EV_CART`) | CONFIRMED | Empty cart prints zeroes. |
| `the_cart_pager_total_is_ceil_of_cart_len_over_five` | `FUN_004a1580` ceil(len/5) at `+0x233c` (`EV_ARMS`) | CONFIRMED | Total from full vector. |
| `shop_avatar_pane_paints_staged_figure_at_the_exe_stored_origin` | `FUN_0048c8c0` origin minus `(0x5a,0x3c)` (`EV_IT_INPUT`) | CONFIRMED | Stored origin matches. |
| `idle_download_bars_paint_nothing_over_the_panel_groove` | `FUN_004ce800` value-scaled clip; idle zero (`EV_IT_INPUT`) | CONFIRMED | Idle paints nothing. |
| `music_shop_board_paints_catalog_cells_and_pager_at_staged_rects` | staged row-local MMS cells + pager seam (`EV_MS_CORE`) | CONFIRMED | Staged cells ink. |
| `music_shop_board_inks_diff_at_the_staged_cell_from_catalog_levels` | row painter levels/prices (`EV_MS_DISP` row cells) | CONFIRMED | Staged DIFF/GEM/WON ink. |
| `music_shop_bottom_wallet_inks_gem_and_won_from_the_shared_wallet` | shared wallet cells (`EV_MS_CORE`, `EV_PAY`) | CONFIRMED | Wallet seam. |
| `music_shop_board_paints_owned_marks_at_staged_rects` | ISBUY FREE/OWNED cell (`EV_MS_DISP` 4031 row) | CONFIRMED | Staged mark seam. |
| `wallet_sprite_digits_land_at_the_exe_pitch_and_insets` | `FUN_004a1d30` 9px pitch/insets (`EV_IT_INPUT`) | CONFIRMED | Synthetic slot arithmetic matches. |
| `shop_shortfall_caption_inks_both_exe_lines_in_the_staged_message_rect` | 2026-11-23 cart frame caption rows | OPEN DEVIATION | Capture-pinned bearing; next step rendered manifest. |
| `shortfall_sheet_inks_the_pinned_exe_message_body_not_a_catalog_name` | `FUN_00499760` type-2 `0x648b38` (`EV_IT_DISP`, `EV_IT_SITES`) | CONFIRMED | Test-local CP949 copy matches. |
| `shop_staged_art_paints_at_anchor` | synthetic scene paint seam | CONFIRMED | Pure seam. |
| `music_shop_top100_press_inks_only_the_pressed_staged_rect` | shell top100 marker over staged rect; no exe standings | OPEN DEVIATION | Presentation marker; next step rank wire/source. |
| `music_shop_top100_board_inks_only_the_staged_decoded_rows` | shell native top100 board; no exe static contents | OPEN DEVIATION | Presentation board; next step 5011 rank rows. |
| `music_shop_staged_art_paints_at_anchor` | synthetic scene paint seam | CONFIRMED | Pure seam. |
| `shop_no_archive_fallback_carries_the_offline_stand_in_marker` | no-archive fallback labeled stand-in; exe paints staged Interface scenes (`FUN_0048c570` walk) | OPEN DEVIATION | Shell no-archive fallback only; next evidence step: staged archive proof (CI hidden arm has no archive). |

## Other shell test files (16)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `itemshop_entry_inks_featured_card_titles_at_the_staged_set_children` | `FUN_0049ead0` entry catalog + `FUN_0049e8d0` titles (`EV_IT_DISP`, `EV_IT_SIDE`) | CONFIRMED | Archive soak seam (`itemshop_entry_parity_tests.rs`). |
| `itemshop_entry_price_tags_match_the_exe_ink_blocks` | capture price ink constants | OPEN DEVIATION | Capture-pinned; next step rendered manifest. |
| `itemshop_entry_mybag_plate_matches_the_exe_ink_block` | capture baked MY BAG plate | OPEN DEVIATION | Capture-pinned; next step rendered manifest. |
| `shop_featured_face_skips_rows_on_entry_and_page_turn` | `FUN_0049ee90` flat-only gate `+0x144==0` (`EV_IT_DISP`) | CONFIRMED | Featured row pass reports 0. |
| `itemshop_entry_featured_pills_and_heading_show_the_card_back_art` | capture entry-1_1 pixel proofs | OPEN DEVIATION | Capture-pinned; next step rendered manifest. |
| `shop_back_and_messenger_lamp_stay_baked_into_the_backdrop` | capture v3 cart frame | OPEN DEVIATION | Capture-pinned; next step rendered manifest. |
| `baked_back_button_keeps_its_staged_hit_rect` | `State_ItemShop.bnd` BACK rect `(711,569,83,24)` staging | CONFIRMED | Archive staging seam. |
| `bagsort_plate_hides_when_the_cart_has_a_good` | `FUN_004a1010` cart-face keep gate (`EV_IT_SIDE`) | CONFIRMED | Gate matches. |
| `shop_entry_stages_the_exe_shop_master_mascot_in_the_bottom_right_pane` | `State_ItemShop.bnd` SHOPMASTER placement `(600,445,198,121)` staging | CONFIRMED | Archive staging seam. |
| `shop_master_mascot_paints_at_the_exe_anchor_on_the_live_stage` | capture mascot anchor | OPEN DEVIATION | Capture-pinned; next step rendered manifest. |
| `shop_master_mascot_hides_while_the_shortfall_message_sheet_is_up` | v8 cart frame sheet gate | OPEN DEVIATION | Capture-pinned; next step rendered manifest. |
| `payment2_page_codes_name_the_jamcard_and_coupon_pages` | `FUN_004f4ac0` two codes/URLs (`EV_PAY`) | CONFIRMED | Codes/literals match. |
| `payment2_exit_chrome_sends_sync_free_pass_with_a_zero_payload` | `FUN_004f5150` device message `0x13a1` (`EV_PAY`) | CONFIRMED | Exit opcode matches. |
| `buttons_forward_the_pinned_modes_and_cancel_orders_none` | `FUN_0045da70` modes 2/3/0 (`EV_CART`) | CONFIRMED | Mode mapping matches. |
| `the_press_resolves_only_inside_a_staged_button_rect` | `FUN_0045da70` hit contract seam (`EV_CART`) | CONFIRMED | Pure seam. |
| `flow_allows_every_documented_edge` | side visits Shop/MusicShop staged art (`EV_IT_DISP`, `EV_MS_CORE`) | CONFIRMED | Flow seam includes both sides (`tests/scenes.rs`). |

## `recomp2jam` live Shop legs (25)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `tier3_live_itemshop_charge_plate_paints_the_b8_web_chrome_from_boot` | `FUN_00499760` case `0x14200004` only busy notice (`EV_IT_DISP`); b8 view capture | OPEN DEVIATION | Comment marks OPEN; next step stopped-state read of `FUN_00556680` argument/list. |
| `tier3_live_itemshop_vacate_posts_the_type_two_notice_from_boot` | `FUN_00499760` case `0x14200005` ordinary type-2 (`EV_IT_DISP`) | CONFIRMED | Live rect posts ordinary notice. |
| `tier3_live_itemshop_cart_arrows_step_the_staged_pager_from_boot` | cases `0x14200072/73` gate `+0x8cd`, page digits (`EV_IT_DISP`, `EV_ARMS`) | CONFIRMED | Right/left steps re-ink; wire-quiet. |
| `tier3_live_itemshop_static_back_sends_the_empty_5007_from_boot` | case `0x14200002` virtual `0x138f` (`EV_IT_DISP`) | CONFIRMED | Empty 5007. |
| `tier3_live_itemshop_gift_confirm_sends_the_empty_5015_from_boot` | case `0x14200071` mode 2 + `0x1397` (`EV_IT_DISP`) | CONFIRMED | Empty 5015. |
| `tier3_live_itemshop_planet_arrows_step_the_staged_theme_from_boot` | cases `0x14200008/09` wrap/refresh (`EV_IT_DISP`) | CONFIRMED | Wraps 1↔12, reseeds twice. |
| `tier3_live_itemshop_girl_tab_writes_the_byte_from_boot` | case `0x14202006` byte + `FUN_0049ead0` (`EV_IT_DISP`, `EV_IT_INPUT`) | CONFIRMED | Byte/face/refresh match. |
| `tier3_live_itemshop_boy_face_takes_the_shared_rect_after_the_girl_press` | `FUN_00546bc0` shared rect + `FUN_0049ff10` (`EV_IT_INPUT`, `EV_IT_DISP`) | CONFIRMED | Shared rect flips and re-inks. |
| `tier3_live_itemshop_boy_face_is_live_for_a_male_record_from_boot` | `FUN_004984d0` record byte entry (`EV_IT_INPUT`) | CONFIRMED | Male record makes BOY live. |
| `tier3_live_itemshop_messenger_posts_the_available_notice_from_boot` | case `0x142000b8` type `0x15` (`EV_IT_DISP`) | CONFIRMED | Available branch posts 0x15. |
| `tier3_live_itemshop_conference_posts_the_type_20_notice_from_boot` | case `0x142000b6` type `0x14` (`EV_IT_DISP`) | CONFIRMED | Type `0x14`. |
| `tier3_live_itemshop_bagsort_sends_the_empty_5038_from_boot` | case `0x142000b7` virtual `0x13ae` (`EV_IT_DISP`, `EV_IT_SITES`) | CONFIRMED | One empty 5038. |
| `tier3_live_itemshop_cart_rows_one_and_two_evict_their_records_from_boot` | cart row range + `FUN_0053b9b0` (`EV_IT_DISP`, `EV_CART`) | CONFIRMED | Rows 1/2 drop their records. |
| `tier3_live_itemshop_cart_rows_three_to_five_evict_their_records_from_boot` | same row range, slots 3-5 (`EV_IT_DISP`, `EV_CART`) | CONFIRMED | Rows 3-5 drop. |
| `tier3_live_itemshop_setitem_ex1_press_is_silent_from_boot` | `FUN_00499760` `0x1401d088` mode-0 epilogue (`EV_IT_DISP`, `EV_DECOMP_IT`) | CONFIRMED | Mode 0 stores nothing. |
| `tier3_live_itemshop_setitem_ex2_press_is_silent_from_boot` | `0x1401d089` mode-0 epilogue (`EV_IT_DISP`) | CONFIRMED | Mode 0 silent. |
| `tier3_live_itemshop_setitem_ex3_press_is_silent_from_boot` | `0x1401d08a` mode-0 epilogue (`EV_IT_DISP`) | CONFIRMED | Mode 0 silent. |
| `tier3_live_itemshop_setitem_ex4_press_is_silent_from_boot` | `0x1401d08b` mode-0 epilogue (`EV_IT_DISP`) | CONFIRMED | Mode 0 silent. |
| `tier3_live_itemshop_row_pick_stages_the_class_currency_from_boot` | `FUN_00499760` classes 1/2 currencies `0x47`/`0x43` (`EV_IT_DISP`) | CONFIRMED | Installed rows stage class currency. |
| `tier3_live_itemshop_class3_row_pick_mounts_the_add_sheet_from_boot` | class 3 notice type `0x11`, pump `FUN_00476330` (`EV_IT_DISP`, `EV_CART`) | CONFIRMED | Sheet mounts once. |
| `tier3_live_itemshop_add_sheet_gem_button_adds_a_gem_record_from_boot` | `FUN_0045da70` mode 2 → `'G'` (`EV_CART`) | CONFIRMED | Gem record added. |
| `tier3_live_itemshop_add_sheet_cash_button_adds_a_won_record_from_boot` | `FUN_0045da70` mode 3 → `'C'` (`EV_CART`) | CONFIRMED | Won record added. |
| `tier3_live_itemshop_add_sheet_cancel_adds_nothing_from_boot` | `FUN_0045da70` mode 0 (`EV_CART`) | CONFIRMED | Cancel adds nothing. |
| `tier3_live_itemshop_scroll_strip_press_arms_a_drag_from_boot` | track press forwards `(x+1,y)` → tick → setter pixel/step; drag/arrows/range (`EV_SCROLL_A/B/MGR`) | WRONG CODE | Rewrote actions to expect press-time grab, pixel/step value, thumb branch inert, thumb-centre track grab. |
| `tier3_live_itemshop_scroll_thumb_rect_slides_after_arrow_presses` | `FUN_0050ee50` thumb offset trunc(value*step) (`EV_SCROLL_ASM`, `EV_SCROLL_A`) | CONFIRMED | Two arrow presses move the thumb one pixel. |

## `recomp2jam` live MusicShop legs (14)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `tier3_live_musicshop_openview_clears_the_painted_preview_plate_from_boot` | `FUN_004c7f70` case `0x1a200003` plate/rank-header clears (`EV_MS_DISP`) | CONFIRMED | Clear arm matches. |
| `tier3_live_musicshop_cart_row_removes_the_picked_song_from_boot` | cart row range `0x1a01b060..64`, `FUN_0053b9b0` (`EV_MS_DISP`, `EV_CART`) | CONFIRMED | Row drops pick. |
| `tier3_live_musicshop_download_confirm_and_cancel_from_boot` | case `0x1a20000e` start; `0x0f` confirm notice (`EV_MS_DISP`); second-press clear untraced | OPEN DEVIATION | Comment marks OPEN; next step type-2 confirm handler + notify. |
| `tier3_live_musicshop_cart_pager_holds_left_and_clamps_right_from_boot` | cases `0x1a20005e/5f`: LEFT only page!=0 + cart flag, RIGHT clamp (`EV_MS_DISP`) | WRONG CODE | Renamed from `..._wraps_left_...`; LEFT at first page holds; shell cart-face flag now staged. |
| `tier3_live_musicshop_gift_item_sends_one_5015_as_mode_two_from_boot` | case `0x1a200073` mode 2 + `0x1397` (`EV_MS_DISP`) | CONFIRMED | Empty 5015, mode 2. |
| `tier3_live_musicshop_select_all_marks_then_clears_owned_rows_from_boot` | case `0x1a200084` `+0x450` zero marks ≤5, nonzero clears (`EV_MS_DISP`, `EV_MS_AUX`) | WRONG CODE | Removed pre-mark so first press is the mark arm; shell caps at 5 and clears when any marked. |
| `tier3_live_musicshop_music_delete_asks_then_clears_owned_marks_from_boot` | case `0x1a20007a` asks (`EV_MS_DISP`); confirm clear untraced | OPEN DEVIATION | Comment marks confirmed arm OPEN; next step type-2 confirm handler. |
| `tier3_live_musicshop_conference_posts_the_type_twenty_notice_from_boot` | case `0x1a200087` -> `FUN_00478c90(0x14,0,0,0)`, host `0` (`EV_MS_DISP`, `EV_MS_HOSTS`) | WRONG CODE | Test asserts host `0`; removed staged-rect ink claim; globals source stays OPEN. |
| `tier3_live_musicshop_messenger_posts_both_pinned_branch_notices_from_boot` | case `0x1a200088`: `0x647dc0` host `0x13200048`, `0x647e08` host `0` (`EV_MS_DISP`, `EV_MS_HOSTS`) | WRONG CODE | Test asserts both hosts; removed staged-rect ink claim; globals source stays OPEN. |
| `tier3_live_musicshop_remaining_cart_rows_remove_their_songs_from_boot` | cart row range slots 1-4 (`EV_MS_DISP`, `EV_CART`) | CONFIRMED | All four remove. |
| `tier3_live_musicshop_search_edit_types_and_inks_the_exe_query_from_boot` | case `0x1a20007c` `FUN_00517fb0` edit, lowercased containment (`EV_MS_DISP`) | CONFIRMED | Typed query filters and re-inks. |
| `tier3_live_musicshop_exit_sends_one_empty_5007_from_boot` | case `0x1a200008` host `0x138f` (`EV_MS_DISP`) | CONFIRMED | Empty 5007. |
| `tier3_live_musicshop_new_plate_selects_tier_zero_from_boot` | tier arm `0x1a201010`, `FUN_004ca820` excludes (`EV_MS_DISP`) | CONFIRMED | Tier 0, frame 1, no caption. |
| `tier3_live_musicshop_tier_press_restarts_the_rank_headers_from_boot` | `FUN_004d5720` selector writes 6/7; tier arm wipes `+0x194` (`EV_MS_CORE`, `EV_MS_DISP`) | WRONG CODE | Test now presses 3KEY for selector 6 (TITLE keeps selector); tier press drops it and resets all six. |

## `recomp2jam` live Payment / Shop-control legs (5)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `live_payment_web_rebuild_closes_the_old_window_before_the_new_page` | state word 12 billing rebuild; host recreate order (`EV_PAY`, `FUN_004f3b30`) | CONFIRMED | Seam: close-before-mount is the whole observable. |
| `live_gift_web_rebuild_keeps_both_pinned_urls_on_the_session_id` | `FUN_004f4ac0`/`FUN_004f4bd0` jamcard/coupon URLs (`EV_PAY`) | CONFIRMED | Both URLs + session id match. |
| `live_native_cash_charge_covers_all_five_publisher_hosts_from_boot` | five host literals + `USER_INDEX_ID=`; `FUN_0045e010` switches on `DAT_00768b7c` cases `0..4`, writer/value of `DAT_00768b7c` OPEN (`EV_PAY`, `EV_CASH_SELECT`) | OPEN DEVIATION | Comment corrected: `0x45e010` is the function entry, not a data gate; next step writer/value of `DAT_00768b7c`. |
| `live_gift_pager_wraps_clamps_and_clears_the_picked_row_from_boot` | MyRoom gift pager; owned by MyRoom/Lanking/Messenger audit | OPEN DEVIATION | Out of shop scope; next step MyRoom audit's exe pager read. |
| `live_select_music_row_filter_narrows_the_dialog_from_boot` | Waiting select-music dialog; triage attribution conflict OPEN | OPEN DEVIATION | Comment marks conflict OPEN; next step settle class pin. |

## `recomp2jam` `shots.rs` Shop/MusicShop shot tests (9)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `side_native_repaints_the_open_side_at_full_canvas` | data-gated shot walk (`EV_IT_DISP` staging) | CONFIRMED | Archive soak seam. |
| `shop_walk_shot_stages_the_exe_entry_face_and_shared_avatar_source` | live chain staging entry catalog/avatar (`EV_IT_DISP`, `EV_IT_INPUT`) | CONFIRMED | Archive staging. |
| `shop_walk_shot_paints_the_male_tester_figure` | capture v3 male body pixels | OPEN DEVIATION | Capture-pinned; next step rendered manifest. |
| `shop_walk_shot_paints_rest_button_faces_and_pager_digits` | capture v3 rest faces/pager digits | OPEN DEVIATION | Capture-pinned; next step rendered manifest. |
| `shop_cart_shot_presses_the_staged_row_and_buy_controls` | live click chain over staged rects (`EV_IT_DISP`) | CONFIRMED | No invented buy opcode. |
| `cart_shot_paints_the_exe_set_card_phase` | capture frame 9 vs 21 phase | OPEN DEVIATION | Phase capture-pinned; next step rendered manifest. |
| `itemshop_entry_pair_names_the_native_walk_shot` | shot stem mapping seam + live walk | CONFIRMED | Pair names match. |
| `itemshop_walk_keeps_one_board_for_master_and_guest_roles` | `FUN_004984d0` reads gender byte not master `DAT_0077cd30` (`EV_IT_INPUT`) | CONFIRMED | One board for both seats. |
| `musicshop_walk_keeps_one_board_for_master_and_guest_roles` | `FUN_004c6d70` reads only catalog/state, no master byte (`EV_MS_CORE`) | CONFIRMED | One board both seats. |

## `recomp2jam` `session/payment_tests.rs` (31)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `point_sync_5014_word_repaints_the_wallet_only_with_a_live_session_flag` | 5014 point sync word with live flag (`EV_PAY` 5014 row) | CONFIRMED | Scripted gateway seam. |
| `point_sync_5014_word_is_consumed_without_a_live_session_flag` | flag off consumes without repaint (`EV_PAY`) | CONFIRMED | Off arm consumes word. |
| `start_payment_5016_empty_and_padded_bodies_raise_one_equal_notice` | 5016 reads no body bytes (`EV_PAY`) | CONFIRMED | Notice equal for padded body. |
| `gift_list_5018_zero_flag_rows_stage_the_present_box` | 5018 zero-flag rows stage gift box (`EV_PAY`) | CONFIRMED | Rows staged. |
| `zero_validity_5024_with_verdict_four_posts_the_gift_success_caption` | 5024 validity 0 + verdict 4 success (`EV_PAY`) | CONFIRMED | Success caption. |
| `nonzero_validity_5024_with_verdict_four_posts_the_gift_failure_caption` | 5024 nonzero validity failure (`EV_PAY`) | CONFIRMED | Failure caption. |
| `free_pass_5026_result_inks_the_staged_freeinfo_lines` | 5026 FreePass result lines (`EV_PAY`) | CONFIRMED | FreeInfo lines ink. |
| `penalty_reset_5035_code_opens_the_pinned_one_ok_sheet` | 5035 one-OK sheet (`EV_PAY`) | CONFIRMED | Sheet opens. |
| `bag_expansion_5037_success_grows_the_bag_and_inks_the_caption` | 5037 bag growth (`EV_PAY`; `EV_IT_DISP` bag sizes) | CONFIRMED | Bag grows, caption inks. |
| `bag_sort_5039_reply_repaints_the_staged_bag_and_drops_the_cell_cursor` | 5039 bag sort reply (`EV_PAY`, `EV_CART`) | CONFIRMED | Repaint + cursor clear. |
| `staged_bag_slot_words_drive_the_myroom_paint` | bag slot words paint seam (`EV_IT_DISP`) | CONFIRMED | Staged slot words. |
| `billing_page_names_keep_the_pinned_hosts_and_request_paths` | `FUN_004f38b0` URL literals (`EV_PAY`) | CONFIRMED | Hosts/paths match. |
| `payment_web_rebuild_closes_the_old_window_before_the_new_page_mounts` | rebuild close/mount order seam (`EV_PAY`) | CONFIRMED | Scripted seam. |
| `gift_web_rebuild_reuses_the_user_index_id_on_both_gift_branches` | `FUN_004f4bd0` both gift URLs + session id (`EV_PAY`) | CONFIRMED | Both branches reuse id. |
| `billing_rebuild_arm_needs_the_app_event_billing_state_and_a_live_handle` | window hub state 12/13 arm (`EV_PAY`) | CONFIRMED | Scripted seam. |
| `cash_bill_host_table_keeps_the_five_publisher_literals` | five publisher host literals (`EV_PAY`) | CONFIRMED | Table literals match. |
| `tier_2_native_purchase_sends_one_empty_5010_after_the_5015_answer` | 5015 → 5010 reply case (`EV_PAY`) | CONFIRMED | Empty 5010 after 5015. |
| `tier_2_native_purchase_success_queues_the_owned_song_download` | 5011 success queues download (`EV_PAY`) | CONFIRMED | Download queued. |
| `tier_2_native_purchase_failure_posts_the_painted_notice_and_keeps_the_cart` | 5011 failure keeps cart, posts notice (`EV_PAY`) | CONFIRMED | Failure presentation seam. |
| `tier_2_native_purchase_feedback_waits_for_the_5016_then_5011_notices` | 5016 then 5011 ordering (`EV_PAY`) | CONFIRMED | Ordering matches. |
| `tier_2_unsolicited_5011_rebuilds_ownership_without_queueing_downloads` | unsolicited 5011 rebuilds only (`EV_PAY`) | CONFIRMED | No downloads queued. |
| `tier_2_paired_5011_queues_only_the_bought_id_from_the_cart` | paired 5011 promotes only bought id (`EV_PAY`) | CONFIRMED | One 5012 for cart pick. |
| `tier_2_5011_rebuilds_owned_rows_without_clearing_the_song_table` | 5011 keeps catalog, rebuilds owned (`EV_PAY`) | CONFIRMED | Song table stays. |
| `tier_2_4035_posts_one_ui_event_per_row_and_one_for_an_empty_list` | 4035 list refresh events (`EV_PAY`) | CONFIRMED | One event per row/empty. |
| `web_cart_payload_packs_the_low_mid_and_first_mflag_byte` | `WebCartAdd` 3-byte payload seam (`EV_PAY` `0x1bbe` row) | CONFIRMED | Low16 mid + first flag byte. |
| `web_cart_report_back_stages_only_the_two_pinned_flag_slots` | C/G flag slots only (`EV_CART` currencies) | CONFIRMED | Other bytes stage nothing. |
| `web_document_complete_payload_carries_requested_url_for_any_navigation` | `FUN_0057f510`/`FUN_0057f6c0` completed/requested prefix (`ev_25965468194672efa326897e9918d363c4fd9374adc591d116ec84959eb236c5`); Room `0x490950` shows host only (`ev_a7da1c7296d8b13ed7912abcdbcbb008951b13129dba47d373ad5899c93584aa`) | CONFIRMED | FIXED TEST: non-billing complete navigation still posts `0x1bbd`, prefix match posts requested URL, mismatch posts nothing; Room stage never appends a chat row. Renamed from `web_document_complete_payload_carries_only_the_billing_url`. |
| `tier_2_all_five_publisher_cash_bill_charges_share_one_native_flow` | five host flow; `FUN_0045e010` switches on `DAT_00768b7c` cases `0..4`; writer/value of `DAT_00768b7c` OPEN (`EV_CASH_SELECT`) | OPEN DEVIATION | Comment corrected; next step writer/value of `DAT_00768b7c`. |
| `tier_2_native_cash_charge_selector_is_explicit_and_labels_the_exe_gate_open` | selector labelled explicit; `FUN_0045e010` switches on `DAT_00768b7c`, writer/value OPEN (`EV_CASH_SELECT`) | OPEN DEVIATION | Comment/provenance wording corrected; next step writer/value of `DAT_00768b7c`. |
| `tier_2_jamcard_page_arm_keeps_the_exe_parameter_shape_and_is_wire_quiet` | `FUN_004f4bd0` jamcard page + `USER_INDEX_ID=` (`EV_PAY`) | CONFIRMED | Parameter shape/wire-quiet. |
| `tier_2_a_purchased_song_promotes_once_and_sends_one_5012_with_its_id` | 5011 promoted song → one 5012 (`EV_PAY`) | CONFIRMED | One 5012 with id. |

## OPEN items — next evidence steps

- Item Shop charge plate (`itemshop_charge_plate_at_b8_click_opens_cash_charge`,
  `tier3_live_itemshop_charge_plate_paints_the_b8_web_chrome_from_boot`):
  stopped-state read of `FUN_00556680`'s argument and list at the press;
  `FUN_00499760` case `0x14200004` only posts the type-`0x12` busy notice.
- Item-scroll unstaged zero-double arrow (`arrow_press_without_staged_faces_moves_no_row`):
  stopped-state read of `0x796bc4` and the arrow conversion path.
- Item scroll set-component refusal (`a_repeated_row_pick_appends_a_fresh_cart_record`):
  stopped-state read of kind-2 cart record components.
- Item shop capture-pinned faces/tooltip/chrome (`shop_entry_hides_the_cart_face_until_a_row_pick_opens_it`,
  `shop_white_tooltip_waits_for_a_hovered_shelf_cell`,
  `shop_bag_selection_frame_paints_over_picked_cell_not_at_origin`,
  `shop_girl_press_hides_the_last_two_submenu_captions`): next step rendered
  oracle manifest or qualified press frame.
- Item shop negative/unstaged/fallback/gift/chrome tests (`shop_unstaged_clicks_land_nowhere`,
  `shop_locked_bag_cell_selects_nothing_and_posts_no_notice`,
  `shop_gift_buttons_record_noop_and_queue_nothing`): next step qualified press
  or wire capture; no exe static absence claim.
- Music Shop DOWN_CANCEL/MUSICDELETE confirm arms (`down_cancel_asks_before_dropping_the_active_queue_from_boot`,
  `tier3_live_musicshop_download_confirm_and_cancel_from_boot`,
  `music_delete_asks_before_clearing_the_marked_rows_from_boot`,
  `tier3_live_musicshop_music_delete_asks_then_clears_owned_marks_from_boot`):
  trace the type-2 confirm handler for VA `0x64a710`/`0x64a5d4` and the
  `0x20000004` notify.
- Music Shop owned-sort initial direction (`music_shop_my_title_sort_orders_owned_rows_and_clears_marks`):
  read the config source of `FUN_004d6930(0)`; first-press descending is staged.
- Music Shop downloaded progress/notices/copy (`download_progress_advances_the_row_readout_and_styles_the_bars`,
  `music_shop_cashfillup_inks_its_client_side_notice_caption`,
  `music_shop_top100_press_reaches_staged_chrome_without_a_wire`,
  `owned_rows_show_their_own_check_and_download_marks_from_boot`,
  `musicshop_entry_panel_reads_the_exe_twelve_song_order`): next step
  mid-download frames, 5011 rank rows, 4031 mark meanings/selector source.
- Music Shop metadata capture tests (entry face/colour tags/row chrome/refused
  purchase notice/payment2 failure band/lightboard hover/search edit paint):
  next step rendered oracle manifest and qualified frame pair.
- Payment cash-bill host selection (`live_native_cash_charge_covers_all_five_publisher_hosts_from_boot`,
  `tier_2_all_five_publisher_cash_bill_charges_share_one_native_flow`,
  `tier_2_native_cash_charge_selector_is_explicit_and_labels_the_exe_gate_open`):
  `0x45e010` is the entry of `FUN_0045e010`, which switches on
  `DAT_00768b7c` cases `0..4`; the unresolved input is the writer/value of
  `DAT_00768b7c` (`ev_1b9fe2e8509aae71cea62249ba368f88c455fcd92fa6791b462e5e301835bbf8`).
- Out-of-file-space live legs (`live_gift_pager_wraps_clamps_and_clears_the_picked_row_from_boot`,
  `live_select_music_row_filter_narrows_the_dialog_from_boot`): owned by
  MyRoom/Lanking/Messenger and Waiting audits; no shop claim here.
- All capture/presentational paint and shot rows marked OPEN: next evidence
  step is a state-matched rendered oracle manifest (`scripts/check-rendered-compare.py`)
  or the named exe static writer; no pixel parity claim is made here.

## Counts

Assigned tests: **389** (22 `shop.rs` + 146 `game/mod.rs` + 82 `side.rs`
+ 39 `paint.rs` + 16 other shell test files + 84 `recomp2jam`).
One added regression test (not assigned) sits in the `game/mod.rs` table:
`checkout_totals_follow_the_cart_record_currency_words` (WRONG CODE).
Ledger rows: **390**.

| slice | assigned | rows | CONFIRMED | WRONG TEST | WRONG CODE | OPEN DEVIATION |
|---|---:|---:|---:|---:|---:|---:|
| `shop.rs` | 22 | 22 | 18 | 0 | 3 | 1 |
| `game/mod.rs` | 146 + 1 added | 147 | 100 | 0 | 23 | 24 |
| `side.rs` | 82 | 82 | 71 | 0 | 0 | 11 |
| `paint.rs` | 39 | 39 | 27 | 0 | 0 | 12 |
| other shell files | 16 | 16 | 10 | 0 | 0 | 6 |
| `recomp2jam` lives/shots/payment | 84 | 84 | 67 | 0 | 6 | 11 |
| **total** | **389 + 1** | **390** | **293** | **0** | **32** | **65** |
