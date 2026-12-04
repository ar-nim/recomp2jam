# Last eighteen re-scoped rig stories: static reads

Backlog row 3, rows 31–48 of `docs/parity/rig-rescope.md`, in file order.
Method: `docs/parity-method.md`. Oracle: OTwo.exe 7.55, 5,029,888 B,
SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
File offset = VA − `0x400000`. The whole exported function set is at
`~/scratch/re/rig-ports4/functions` (Ghidra 12.2 / REA 6.10.1,
`ev_c3bb538906aa7c17f5195a6817c1a23e88ed3707db76206970b906b4fd6f3f69`);
the twelve cited functions were re-read together under
`ev_33b1c48c814a52e23fafe817a16ac1314036577423a596c86ffa48be6086fee1`.
No exe frame, real server, or raw pixel compare was an oracle here.

Rules kept: a guard must fail on the thing it names; a port needs a caller
that is not a test. Rows whose story still lacks that caller are marked OPEN
with the next evidence step, not quietly called done. A guard that merely
detects that a control is **present** is not accepted as proof that a wire
flag or readiness byte was **set**.

## Read ledger

| row / story | exe read, in our words | evidence | guard(s) | status |
|---|---|---|---|---|
| 31 / #673 | `FUN_0055fbe0` file `0x15fbe0`, calls at `0x15fc66`/`0x15fcc8`/`0x15fd11`; row reader `FUN_005411a0` file `0x1411a0`. The 4018 head's announced master is the only source of `+0x30`; the row reader writes the fifteen tally words and never that marker. The gate is the announced id, not readiness. | batch `ev_33b1c48c…`; prior `ev_4024211d…` | `both_result_rows_use_the_pinned_4018_fields`, `result_rows_read_the_two_staged_4018_member_records` | already pinned; mutated red |
| 32 / #530 | `FUN_004a3ee0` file `0xa3ee0`, cases `0x15200005..0F` and `0x15600023..2c`: a bag cell press records `(code − 0x15600023) + page*10` and lights the `MYBAGSELECT` frame. No slot selector filters the bag; the slot record byte is read only by the equip path. Our filter is ours-by-design. | batch `ev_33b1c48c…`; `docs/myroom.md` OPEN 1 | `slot_filter_narrows_the_bag_by_the_record_slot_byte` | seam pin; exe filter OPEN |
| 33 / #425 | Same handler, cases `0x1520002d`/`2e`: state words `+0x354` (page) and `+0x358` (count). LEFT subtracts modulo the count only when the page is nonzero; RIGHT adds only while `page+1 < count`, so it clamps. The cell cursor clears after either turn. | batch `ev_33b1c48c…`; `FUN_004a7490` file `0xa7490` for the ten-row rewrite | `bag_pager_over_twelve_rows_clamps_both_ends_and_keeps_page_digits`, `myroom_bag_page_clamps_at_both_ends` | already pinned; mutated red |
| 34 / #423 | `FUN_004a3ee0` case `0x15203034` writes face word `+0xa4` through `FUN_004a77e0` file `0xa77e0`; `FUN_004a77c0` file `0xa77c0` reads it. No master/guest role word is read on this face arm. The two staged faces and the press are pinned in `docs/myroom.md`; their "master-session" label stays unproven. | batch `ev_33b1c48c…`; `docs/myroom.md` | `myroom_entry_paints_inventory_panel_not_status_plate`, `myroom_status_face_restores_the_plate_and_inventory_button` | adjacent faces pinned; master arm OPEN |
| 35 / #396 | `FUN_0049ead0` file `0x9ead0` buckets entry goods from submenu 11 to 1 and last id to first; `FUN_0049ee90` file `0x9ee90` inks eight cards. The parsed table price feeds the WON cell; the gem cell has no source and stays blank. | `docs/parity/shop.md`, `docs/shop.md` | `shop_row_prices_come_from_the_staged_catalog`, `shop_board_paints_names_prices_and_wallet_at_staged_rects` | already pinned; mutated red |
| 36 / #401 | `FUN_004c7f70` file `0xc7f70` dispatches music-shop codes; the TOP100 eight-code run is `0x1A20007D..84` and stages its own rects. The qualified press pins chrome only; no ranking rows come from it. | batch `ev_33b1c48c…`; `docs/musicshop.md` §TOP100 | `music_shop_top100_arm_stages_eight_rects_and_answer_each_press`, `music_shop_top100_range_is_eight`, `music_shop_top100_press_inks_only_the_pressed_staged_rect` | already pinned; mutated red |
| 37 / #528 | Same handler: SEARCH is a text edit target, CASHFILLUP is its own control. Our client answers CASHFILLUP with a local notice; no exe notice copy was read. | batch `ev_33b1c48c…`; `docs/musicshop.md` | `music_shop_search_and_cashfillup_buttons_dispatch`, `music_shop_cashfillup_posts_id_0x12_and_the_next_press_dismisses_it` | already pinned; exe notice OPEN |
| 38 / #888 | Shop-side relay apply at VA `0x58e2d0` writes pill `+0x216c`, streak `+0x2170`, jam `+0x214e`, life `+0x2150` and score `+0x2160` into both the wallet object and the game stat block through one setter family. | prior rea-score-handlers pin; guard comment | `shop_earn_packet_feeds_wallet_and_game_with_the_same_pinned_words`, `pinned_earn_flow_reaches_the_wallet_through_one_packet` | already pinned; mutated red |
| 39 / #877 | Item-shop row buttons are the contiguous `0x14200018..1F` run; the catalog grid and cart chrome come from staged `.bnd` rects. The new-arrivals entry face is a separate pinned arm, not a second catalog source. | `docs/parity/shop.md`; `docs/parity/coverage/item-shop.md` | `shop_buy_buttons_answer_contiguous_row_slots`, `paint_declared_ids_are_staged_or_documented_open` | already pinned; mutated red |
| 40 / #879 | Lanking's six fetched rank cells are zeroes-painted on a zeroed board row; the delta word maps to the exe-named UP/DOWN caption. Board entry is NA-STATICS, so no state class cue or entry wire is claimed. | `docs/parity/lanking.md` | `lanking_rank_cells_render_fetched_lines_and_blank_fill`, `lanking_rview_renders_the_staged_2028_board` | already pinned; mutated red |
| 41 / #1198 | `FUN_004a7a80` file `0xa7a80` prints rank with the CP949 `" %d 등"` format at file `0x249474`; the level/exp/penalty captions use `" %d"` at VA `0x648140` and `"Lv %d"` at file `0x248158`. Rect names come from the staged bind. | prior `ev_21ce4a71…`, `ev_4ba373ad…`; `docs/parity/myroom.md` | `myroom_status_prints_the_exe_number_and_penalty_formats`, `myroom_status_prints_the_web_served_rank_with_the_exe_format` | already pinned; mutated red |
| 42 / #469 | `FUN_004f4ac0` VA `0x4f4ac0` maps control `0x1e20200a` to `client/jamcard.asp?` and `0x1e20200b` to the nopp coupon URL. The `gift_input.aspx` page name is a separate billing row; no gift-page mount frame was read here. | batch `ev_33b1c48c…`; `docs/parity/payment.md` | `payment_labels_name_both_billing_views`, `payment_entry_queues_no_wire_call` | already pinned; gift mount OPEN |
| 43 / #467 | `FUN_004f3590` VA `0x4f3590` (Payment entry host) calls `FUN_004f4330` VA `0x4f4330`: the handler tests control `0x1d100001`, shows a refusal when absent, and with a mounted web result chooses cue 2 for state word 1, cue 1 for word 2, and silence otherwise. A control test is presence; the cue choice needs the state word. | batch `ev_33b1c48c…` | new `billing_back_uses_the_pinned_close_edge` | close edge pinned; cue choice OPEN |
| 44 / #1147 | `FUN_004f4ac0` picks jamcard or coupon by control code; `FUN_004f4bd0` VA `0x4f4bd0` appends `USER_INDEX_ID=` plus the session id and chooses the host by global `0x76fc5c` (0 jamcard, 1 coupon). The URL literal is at file `0x24b87c`. No `ajax_buy.php`/`ajax_id_check.php` call site was found in this export. | batch `ev_33b1c48c…` | new `jamcard_request_uses_the_pinned_parameter_shape` | URL shape pinned; ajax fields OPEN |
| 45 / #1151 | `FUN_0057f690` and `FUN_00580d70` VAs `0x57f690`/`0x580d70` test the URL suffix `gameUser_list.asp` and set host dword slot `0x408` (`+0x1020`) to one on a match. That is a URL-seen marker, not a purchase or readiness flag. `FUN_00495710` mounts the Room friend page with `USER_INDEX_ID=`. | batch `ev_33b1c48c…`; prior `f168e60e…` | new `request_lines_use_the_pinned_url_fragments`, `billing_request_lines_name_the_pinned_host_page_and_session_join_on_a_scripted_peer` | fragments pinned; page body OPEN |
| 46 / #1136 | The billing table rows pin host, page and path; the request-line builder joins `USER_INDEX_ID=7`. The executable's raw HTTP header bytes were never captured, so the line is a reproduction seam. | `docs/web-surfaces.md`, `docs/net-protocol.md` §2 | `billing_request_lines_name_the_pinned_host_page_and_session_join_on_a_scripted_peer`, `live_billing_url_reads_the_pinned_host_page_and_session_join` | already pinned; mutated red |
| 47 / #1125 | `FUN_0057f5f0` VA `0x57f5f0` writes `CWebFriendCtrl::vftable` and dword slots `0x407`/`0x408`/`0x409` = `1, 0, 0`; the two document-complete hooks write slot `0x408` on a URL match. No `gamefine_main.asp` render is claimed. | batch `ev_33b1c48c…`; prior `b8a0.bed9.8a19…` | `room_friend_host_constructor_installs_the_pinned_vftable_and_flags`, `room_user_panel_leaves_the_desc_well_empty_without_a_web_source` | already pinned; mutated red |
| 48 / #1109 | The 13-row cue table pins one BGM record per scene (Payment 3, MusicShop decimal 10, Result worker slot `0x13`); no `0x551820`/`0x551870` call is pinned for dialog open, and one indirect call in `0x432510` remains unresolved. | `docs/audio-cue-inventory.md` OPEN-10 | `scene_bgm_cues_follow_the_pinned_table`, `side_bgm_cues_follow_the_pinned_table`, `result_cue_plays_bg_result_from_the_winter_worker_bank` | table pinned; re-cue OPEN |

## Guards proved against the bytes

Every command ran from this worktree through `scripts/mutate.sh`. Each used
`--from` exactly once, each `--to` compiled, each named one guard, and every
run ended `MUTATION EXIT: 101 (intended guard failure, non-zero for
accept-lane.sh)` followed by `TREE CLEAN: git status --porcelain is empty`.
A green attempt was rejected, not reported: moving the `MyRoomPanel`
`#[default]` attribute (row 34) and changing the buy-item base code (row 39)
both stayed green; the accepted mutations below changed the state the guard
actually names.

| row | mutation (`--from` → `--to`) | observed line(s) |
|---|---|---|
| 31 | `room_master: entry.member_id == room_master` → `room_master: false` | `assertion failed: master_view.room_master` · `GUARD FAILED AS INTENDED: …both_result_rows_use_the_pinned_4018_fields` |
| 32 | `usize::from(myroom_record_slot(row)) == wanted` → `!= wanted` | `assertion \`left == right\` failed: only rows whose record byte names slot 0 survive` · `GUARD FAILED AS INTENDED: …slot_filter_narrows_the_bag_by_the_record_slot_byte` |
| 33 | `self.bag_page = self.bag_page.saturating_add(1).min(last);` → drop `.min(last)` | `assertion \`left == right\` failed: RIGHT clamps at the last page` · `GUARD FAILED AS INTENDED: …bag_pager_over_twelve_rows_clamps_both_ends_and_keeps_page_digits` |
| 34 | `panel: MyRoomPanel::Inventory,` → `panel: MyRoomPanel::Status,` | `assertion \`left == right\` failed` · `GUARD FAILED AS INTENDED: …myroom_entry_paints_inventory_panel_not_status_plate` |
| 35 | `            price: row.price,` → `            price: row.price.wrapping_add(1),` | `assertion \`left == right\` failed` · `GUARD FAILED AS INTENDED: …shop_row_prices_come_from_the_staged_catalog` |
| 36 | `MSHOP_TOP100_LAST_CODE: u32 = 0x1A20_0084` → `0x1A20_0085` | `assertion \`left == right\` failed` · `GUARD FAILED AS INTENDED: …music_shop_top100_range_is_eight` |
| 37 | `MSHOP_SEARCH_CODE => Some(MusicShopAction::Search)` → `=> …CashFillup` | `assertion \`left == right\` failed` · `GUARD FAILED AS INTENDED: …music_shop_search_and_cashfillup_buttons_dispatch` |
| 38 | `game.set_from(*self);` → `game.set_from(EarnStats { score: self.score + 1, ..*self });` | `assertion \`left == right\` failed` · `GUARD FAILED AS INTENDED: …shop_earn_packet_feeds_wallet_and_game_with_the_same_pinned_words` |
| 39 | `let slot = code.checked_sub(SHOP_ITEMBUY_FIRST_CODE)?;` → `… + 1)?;` | `assertion \`left == right\` failed` · `GUARD FAILED AS INTENDED: …shop_buy_buttons_answer_contiguous_row_slots` |
| 40 | `RankDelta::Down => "DOWN"` → `=> "UP"` | `assertion \`left == right\` failed` · `GUARD FAILED AS INTENDED: …lanking_rank_cells_render_fetched_lines_and_blank_fill` |
| 41 | `format!("Lv {}", character.penalty_level)` → `character.penalty_count` | `assertion \`left == right\` failed` · `GUARD FAILED AS INTENDED: …myroom_status_prints_the_exe_number_and_penalty_formats` |
| 42 | `page: "gift_input.aspx",` → `page: "gift_inputX.aspx",` | `assertion \`left == right\` failed: gift_input.aspx: staged page expected gift_input.aspx, got gift_inputX.aspx` · `GUARD FAILED AS INTENDED: …payment_labels_name_both_billing_views` |
| 43 | `if !can_return_side(side, origin) {` → `if true {` | `assertion failed: game.leave_side()` · `GUARD FAILED AS INTENDED: …billing_back_uses_the_pinned_close_edge` |
| 44 | `"http://{}/{}?USER_INDEX_ID={}"` → lowercase parameter | `assertion \`left == right\` failed` · `GUARD FAILED AS INTENDED: …jamcard_request_uses_the_pinned_parameter_shape` |
| 45 | `"http://{}/{}?USER_INDEX_ID={}"` → lowercase parameter | `assertion failed: payment.ends_with("?USER_INDEX_ID=7")` · `GUARD FAILED AS INTENDED: …request_lines_use_the_pinned_url_fragments` |
| 46 | `"GET /{}?USER_INDEX_ID={} HTTP/1.1…"` → lowercase parameter | `GUARD FAILED AS INTENDED: …billing_request_lines_name_the_pinned_host_page_and_session_join_on_a_scripted_peer` |
| 47 | `ROOM_FRIEND_TRAILING_FLAGS: [u32; 3] = [1, 0, 0]` → `[1, 1, 0]` | `assertion \`left == right\` failed` · `GUARD FAILED AS INTENDED: …room_friend_host_constructor_installs_the_pinned_vftable_and_flags` |
| 48 | `SideScreen::MusicShop => (10, true),` → `(10, false)` | `assertion \`left == right\` failed` · `GUARD FAILED AS INTENDED: …side_bgm_cues_follow_the_pinned_table` |

## Reachability and generated documents

The three new guards are seam pins. Their test bodies name why: rows 43–45
have no installed web bridge and no page-side caller, so the built URL and
the close edge are the reproduction seam; no caller was invented to make an
orphan disappear. `scripts/reachability-audit.py` reports **0 new orphans**.
No generated file was hand-edited; `gen-control-screening.py --check`,
`gen-paint-census-open.py --check` and `gen-paint-inventory.py --check` pass
from this checkout.

## What stays OPEN

- Rows 32/34: no exe slot filter or master-only face selector was found in
  `FUN_004a3ee0`; the bag filter and the "master-session" label stay
  ours-by-design. Next step: one qualified press frame with a known slot or
  master record, paired with a stopped-state read of the face word `+0xa4`.
- Row 43: the exe cue choice (`DAT_0067e318` 1 → 2, 2 → 1, else silence) has
  no host-side port. Next step: a stopped-state watch on that word during a
  Payment BACK click.
- Rows 44/45: no `ajax_buy.php`/`ajax_id_check.php` call site and no
  `gameUser_list.asp` page body were found. The `+0x1020` word is a URL-seen
  marker, not an order result; next step is one local web-stub capture that
  names the parameter fields and the host flag at document complete.
- Row 48: the dialog-open re-cue stays OPEN-10 in
  `docs/audio-cue-inventory.md`; next step is the named stopped-state watch
  plus one Wine audio capture of scene record 9.
- No frame was captured, no real server was contacted, and no scene parity
  number is claimed in this lane.
