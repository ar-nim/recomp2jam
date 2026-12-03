# Rig-dependent stories, re-scoped static-first

Backlog row 3. Method: `docs/parity-method.md`. Oracle: OTwo.exe 7.55,
SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`;
file offsets in this note map to VAs by `+0x400000`. Cheap RE exports:
`~/scratch/re/rig-rescope/functions` (ev `ev_bf471de77e86bbdbb2e2cc9d65664bcd2f9d087ea13838a4869a698e4a8877cc`)
and `~/scratch/re/rig-rescope/room` (ev `ev_5425867ec12bcb2cfbea91e95314ef35f1676ee72cf7ea60d704c2e07c4232a9`).

Scope rule, checked 2026-12-04 against the 96 open issues: include an open
story only when its own acceptance or verify text requires a Wine/rig capture,
frame, or rig run. De-duplicate the spec row and its execution ticket into one
story line. Exclude Wayback-only captures (`#944`, `#1149` archive rungs),
rig-kit/harness tickets (`#233`, `#242`, `#497`, `#498`, `#1152`, `#1153`),
and flaky-test tickets (`#1204`, `#925`, `#926`). Count: **48 story lines**.

Each line has four fields. `READ` is the EXE code that settles the behavior;
`GUARD` is the seam pin (proposed names are marked `new`); `NET` is what a rig
run adds, regression only; `NEXT` is the exact next evidence step. A line with
no pinned site stays OPEN and says what to read; no pixel is promoted to the
oracle.

## Playing (10)

- #625 key-down/head and key-up/tail routing. READ file `0x1714b0`, `0x176c3b`/`0x176c41`, bit-25 test `0x176c42`, tail compare `0x176646`–`0x17667a` (ev `ev_c01db4a8…`); GUARD new `judged_key_routes_head_and_tail_by_the_pinned_bits`; NET injector log confirms no drift; NEXT write the spec row from those offsets, then pin the branch bits in a unit guard.
- #647 two-member long-note hold and tail judgement. READ file `0x176e60`, table `0x176646`–`0x176709`; GUARD new `hold_tail_uses_the_pinned_style_and_index_table`; NET both-client hold frames check drift; NEXT read the two-member state word at those offsets and pin the hold/tail table before any capture.
- #645 Jam on Cool/Good tails with a live 4014 type-1 body. READ send sites file `0x16e660`/`0x16e7dd`; GUARD new `jam_tail_writes_the_pinned_4014_type1_fields`; NET chart-timed two-client body checks drift; NEXT decompile both send sites and pin the field offsets and constants.
- #643 battle member life drain echoed through 4015. READ handler xref file `0x15fa20` (`E-HANDLER`), wire layout `docs/net-protocol.md` §4c; GUARD `peer_echo_seats_a_gauge_in_playing_paint`; NET peer frame checks drift; NEXT locate the member-slot handler by xref and pin its write offset.
- #641 peer 4016 row and Result verdict frame. READ 4016 row writes `+0x2142..+0x2168`, master marker `+0x30` (`docs/net-protocol.md` §4c); GUARD `result_entry_submits_live_tally_then_finalizes_and_exits`; NET peer frame checks drift; NEXT pin the peer row reader in the ledger, then guard the role-split field.
- #640 master 4016 field row with a peer present. READ same 4016/4018 row layout and `+0x30` marker; GUARD new `master_result_row_uses_the_pinned_4018_fields`; NET both frames check drift; NEXT read the row writer at file `0x15fc66`/`0x15fcc8`/`0x15fd11` and pin master vs peer.
- #655 two-client member roster (3004/3003/4009) paired with frames. READ wire pins in #655 body, roster staging in `docs/net-protocol.md` §4; GUARD new `roster_frames_keep_the_pinned_wire_order`; NET Waiting+Playing frames check drift; NEXT pin the roster write order from the two cited wire hashes, then guard the painter order.
- #661 battle RETRY with a ready sibling. READ 294 refusal pin `870ba02f…`, block string VA `0x64a3a0`; GUARD `solo_result_retry_posts_a_second_start_game_with_exe_backdrop_pin` plus a new sibling-ready arm; NET refusal frame checks drift; NEXT read the battle retry gate and pin the sibling-ready condition.
- #1056 image draw mode changes the art branch. READ file `0x42eba0` write, `0x4160e0` 4-mask, `0x415730` test (ev `ecd7.c85c…`, `7e13.9e65…`, `2af6.d9d3…`); GUARD `mode_word_four_mask_split_is_pinned_and_branch_names_are_assumed`; NET mode-change frame checks the ASSUMED branch names; NEXT read `0x415730` branch bodies and replace the ASSUMED names, then wire a non-test caller.
- #1201 scenario-matched Playing frame. READ `docs/playing-runtime-paint.md` runtime rows and `docs/parity/coverage/playing.md` paint ids; GUARD existing paint/ink guards; NET one matched solo-Hard pair checks drift; NEXT stage the 757/Hard/solo scenario in shots before any new pair is called a verdict.

## Loading (6)

- #605 invalid/uninstalled chart refusal pixels. READ file `0x1718b0` (ev `66e60d16…`); GUARD new `loading_refusal_comes_from_the_pinned_chart_gate`; NET one hashed invalid-pick frame checks drift; NEXT decompile that site and pin which opcode/flag selects the refusal caption.
- #611 X/back behavior inside Loading. READ state-10 input dispatch (xref from `docs/back-navigation-735.md`); GUARD new `loading_back_uses_the_pinned_edge_not_an_invented_exit`; NET before/after frames and 2021/2022 tap check drift; NEXT find the Loading key handler by xref and pin its target opcode.
- #623 badge-to-Loading transition with a peer. READ 4037/4039/`07E8` badge rules in `docs/music-availability.md`; GUARD `loading_stage_drives_all_gate_phases_with_catalog_caption`; NET two-client transition frames check drift; NEXT pin the peer-seat badge write site, then guard the transition from badge to gate.
- #559 DOWNLOADING badges and closed START on both clients. READ 4026/4037/3009 wire cells and 07E8 badge slice (`docs/music-availability.md` §§2/4); GUARD `ready_state_clears_the_seats_download_progress_and_opens_start`; NET A/B windows check drift; NEXT pin the exe 5012 send site (music-availability §5.3), then add the completion leg to the guard.
- #686 Result→RETRY→Loading cover. READ 4011 eight-zero body, OJN JPEG hash `47eb3578…`, baked credits pin #360; GUARD `loading_cover_stages_the_baked_ojn_jpeg`; NET one hashed RETRY frame checks drift; NEXT pin the RETRY→Loading handoff site, then assert the staged body on that chain.
- #773 4039 progress cleared by 4037 Ready. READ 4037/4039 shapes (`docs/music-availability.md`) and 5012/4026 (`docs/net-protocol.md` §4); GUARD `loading_confirm_sends_4012_then_enters_playing`; NET one matched two-client verdict window checks drift; NEXT pin the exe 5012 send site before adding a second A/B capture.

## Room / Waiting / Music-select (13)

- #1156 Room Next Up Exp. arithmetic. READ `FUN_00491af0` file `0x91af0` (ev `ev_50cbe6c76f66b702c0fec0f80bf5e422bc5fff2e832c78104e49fa26afcbb6d8`): `table[level]` for level < 99, `"?? Next EXP ??"` past it; table file `0x24776c`; GUARD `room_next_up_prints_the_exe_level_threshold_not_the_experience` (ported and red-proved); NET the two conflicting frame readings stay regression only; NEXT keep the 2133/1044 frame contradiction OPEN against the code pin; no further capture closes this read.
- #962 2026 premium-time rows and channel description lines. READ VA `0x55a9a0` / file `0x15a9a0` (ev `ddf4.92e9…`, xrefs `bf0b.4afa…`); GUARD new `premium_rows_format_the_pinned_2026_bits`; NET one 2026 frame checks drift; NEXT decompile the bitmask line formatter and pin each case with a unit test.
- #657 peer room-row join after a 7KEY room. READ row gate `FUN_00493a50` file `0x93a50` (ev `ev_92af29ed…`); GUARD `click_selects_room_row_and_enters_waiting`; NET hover-press join frame checks the no-0BBA attempt; NEXT pin the 0BBA send condition for the peer arm before repeating the two-exe leg.
- #927 M1 top caption strip. READ `FUN_004bcaa0`, family global `0x76fc38` (ev `6b57088a…`); GUARD existing song-table join guard; NET quiesced pair checks drift; NEXT pin the song-table join field, then mutate the replayed row to prove the guard red.
- #928 M2 seat grid leave/promotion. READ 3007 body `0001000000000000` then `2007`, role arms `ev_83d715f1…`; GUARD `a_promoted_master_leaves_the_departed_seat_empty_in_the_music_select_frame`; NET pair after replay checks drift; NEXT pin the 3007 leave field offset before changing paint.
- #929 M3 START/READY face. READ `FUN_004ae350`, master/guest `FUN_004b4a00`/`FUN_004b4d30`; GUARD `the_promoted_master_inks_start_not_ready`; NET pair after 3007 replay checks drift; NEXT pin the enable/disable control pair `0x16202012`/`0x16202013`.
- #930 M4 skill arrows. READ skill batch `ev_b401b64b…`, cover codes `0x1650005b..5d`; GUARD `a_promoted_master_leaves_no_gray_skill_cover`; NET pair after 3007 replay checks drift; NEXT pin the six-bright vs four-gray frame rule from the role arms.
- #931 M5 chat history. READ `FUN_004bb6c0` → `FUN_00510730`, `LIST_SWAIT_CHAT 0x1680002b`, formatters `FUN_004af3f0`/`FUN_004b59f0`; GUARD `a_promoted_master_inks_the_five_leave_notices`; NET leave capture plus memory read check drift; NEXT close the OPEN 3007→formatter edge (`ev_656aa94b…`) with a forward trace.
- #932 M6 song panel button vs BPM cover. READ `0x16200003`, covers `0x1650001d..1f` (ev `83d715f1…`); GUARD `a_master_sees_the_song_button_not_the_bpm_cover`; NET pair after 3007 replay checks drift; NEXT pin the role-swapped frame values, then mutate the replay.
- #933 M7 random arrows and effect cards. READ role arms `ev_83d715f1…`, random applier `ev_2cb3a3c4…`; GUARD new `a_promoted_master_inks_bright_random_arrows`; NET quiesced pair checks drift; NEXT pin the arrow/card rects and frame ids from the applier.
- #935 M9 category plate. READ `FUN_004b2e30` file `0xb2e30` (ev `5fa0903…`); GUARD existing prior-fix guard; NET pair after the EASY/H plate click checks drift; NEXT pin the join from the plate code to the staged caption before another pair.
- #884 music-select seat avatars + song-panel chrome divergence (0.8717). READ `docs/parity/coverage/music-select.md` paint ids and staged avatars; GUARD paint-id census; NET paired SSIM checks drift; NEXT split the divergent ids by reason, then pin the largest static family.
- #1202 shots must reproduce each pinned state's scenario. READ `scripts/check-scene-parity.py` `PAIRS`, `crates/recomp2jam/src/shots.rs`; GUARD `has_native_companion`; NET new scenario-matched pairs check drift; NEXT list the mismatched states and stage the same screen/dialog/member/song for each before repairing a paint.

## Result (2)

- #672 peer Result record row. READ 4018 writes `+0x2142..+0x2168`, peer role marker; GUARD `result_music_pane_uses_staged_opi_not_the_walked_ojn_cover` plus row-read pin; NET peer frame checks drift; NEXT pin the peer row reader with an evidence id, then guard the peer field write.
- #673 master and peer each other's Result rows. READ same 4018 row layout and head marker `+0x30` (exe writer VA `0x5400b0`, files `0x15fc66`/`0x15fcc8`/`0x15fd11`); GUARD new `both_result_rows_use_the_pinned_4018_fields`; NET both frames check drift; NEXT pin the two role arms from that writer before capturing again.

## MyRoom / shops / side states (10)

- #530 bag filtering by selected slot. READ slot-selection semantics (`docs/myroom.md` OPEN 1); GUARD new `bag_rows_follow_the_pinned_slot_field`; NET per-slot frames check drift; NEXT read the bag row writer and pin the slot field it tests.
- #425 bag pager turn with >10 items. READ bag pager code in `docs/myroom.md`; GUARD `myroom_status_next_up_prints_the_level_threshold_not_the_experience` is adjacent only, so add new `bag_pager_turn_uses_the_pinned_page_field`; NET peer page frames check drift; NEXT pin the pager click→page-index writer from REA before a live account is needed.
- #423 master-session faces and selection. READ master role arms in `State_MyRoom.bnd` staging; GUARD new `master_session_faces_match_the_pinned_arm`; NET master frame checks drift; NEXT pin the master/guest face selectors in the .bnd walk.
- #396 master Item Shop board, cards, prices, wallet. READ master role cells (`docs/parity/shop.md`, 20 GAP cells); GUARD `shop_row_prices_come_from_the_staged_catalog`; NET master frame checks drift; NEXT pin the master role selector before claiming board parity.
- #401 master Music Shop sheet, catalog, rank panel. READ master role cells (`docs/musicshop.md`, 18 GAP cells), TOP100 codes `0x1A20007D..84`; GUARD `music_shop_top100_arm_stages_eight_rects_and_answer_each_press`; NET master frame checks drift; NEXT pin the master/guest selector in the shop state setup.
- #528 Music Shop search and CASHFILLUP press. READ controls `0x1A20007B..7C`, opcode 5012 (`docs/net-protocol.md` §4); GUARD `music_shop_sort_and_pager_answer_their_staged_buttons` extends to a new press guard; NET press frames check drift; NEXT pin the exe press handler for those two codes.
- #888 5029/relay earn packet 0x44 stat bytes. READ B49 dual-target pin (#82), relay wire layout unpinned; GUARD `shop_earn_packet_feeds_wallet_and_game_with_the_same_pinned_words`; NET Memoryer earn replay checks drift; NEXT pin the 0x44 stat byte offsets and opcode from the exe before another live replay.
- #877 Item Shop catalog grid + cart chrome (0.671/0.760). READ `docs/parity/coverage/item-shop.md` paint ids; GUARD paint-id census; NET paired SSIM checks drift; NEXT split divergent cell ids by reason and pin the largest static family.
- #879 Lanking board chrome (0.672). READ `docs/parity/lanking.md` NA-STATICS verdict; GUARD board-composition guard; NET paired SSIM checks drift; NEXT pin the paint ids the static verdict does not cover, then re-grade the row.
- #1198 MyRoom structural SSIM 0.9867. READ `docs/parity/myroom.md`, staged rects `0x15400010..11`/`0x15400037..44`/`0x1540005C..69`; GUARD `myroom_status_prints_the_exe_number_and_penalty_formats`; NET one paired crop checks drift; NEXT name the divergent rects from the paint ledger before another capture.

## Payment / Web / Audio (7)

- #469 Payment2 separate gift-page entry. READ `payment_input.aspx` vs `gift_input.aspx` strings at `side.rs:4334..4357`, `CDPayment2` gift mount; GUARD `payment_entry_queues_no_wire_call`; NET one qualified side visit checks drift; NEXT xref the gift mount and pin the rect-to-page mapping before capturing the host page.
- #467 Payment/Payment2 qualified BACK/dismissal frame. READ X arm from boot 3 (`docs/parity/payment.md`); GUARD new `billing_back_uses_the_pinned_close_edge`; NET one BACK click frame checks drift; NEXT find the BACK handler and pin its target; the X arm already has a frame and is not re-captured.
- #1147 Jamcard purchase/check native. READ file `0x24b87c` / VA `0x4f4bd0`, sibling `ajax_buy.php`/`ajax_id_check.php`; GUARD new `jamcard_request_uses_the_pinned_parameter_shape`; NET Tier 3 frame checks drift; NEXT pin the decrypted parameter shape from the call site; no exact page capture survives.
- #1151 `gameUser_list.asp` URL and music-shop request fields. READ suffix file `0x24df20` tested by `0x57f690`/`0x580d70`, fragments at `0x4d3170` (ev `f168e60e…`); GUARD new `request_lines_use_the_pinned_url_fragments`; NET hosts-redirect capture checks drift; NEXT pin the HTTP method and field semantics from the constructing call, not from the redirect.
- #1136 purchase request lines match the exe page flow. READ #749 statics and `docs/web-surfaces.md` request table; GUARD Tier 2 gateway request-line guard; NET redirected-host capture checks drift; NEXT diff the pinned statics against the request table and name any line with no static source.
- #1125 Room friend-list `CWebFriendCtrl` trailing flags. READ VA `0x57f5f0` / file `0x17f5f0` (ev `b8a0.bed9.8a19…`); GUARD `room_user_panel_leaves_the_desc_well_empty_without_a_web_source` (no-source arm only); NET one boot→Room→`gamefine_main.asp` frame checks drift; NEXT pin the three trailing flag constants in a construction guard.
- #1109 every state's music and cue set at the right moments. READ `docs/audio-cue-inventory.md` 13-row table, Result bank #904; GUARD scene cue hooks from `1ae1667`/`5f2232b`; NET Wine capture checks the dialog-open re-cue only; NEXT pin the dialog-open re-cue trigger with a stopped-state watch before another capture.

## Not re-scoped, kept OPEN here

- #916 live input/navigation parity: no static-first substitute exists for a real input path. The static spec rows and seam guards stay; next evidence step is a live input leg, explicitly not a frame-only verdict.
- #699 DirectInput interposer: rig tooling, not a game behavior; next evidence step is the tool build, then it serves #625 as a regression net.
- #1103/#1104 lifecycle and launch-identity interop: rig qualification, not a capture of a player-visible behavior; statics pin the codecs and RSA blob, the live pair stays an interop net.
- #1203 codec widths from one recorded capture: recorded-session replay, not Wine; static-first equivalent is `docs/codec-body-widths.md` plus the replay report, already tracked there.
