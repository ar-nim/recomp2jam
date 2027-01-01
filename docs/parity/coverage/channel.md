# Channel

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| row rects: 4 visible rows at dialog+0x94 (216,224,572,275 etc.) | `docs/channel-fill.md` (live memory read) | `CHANNEL_ROW_RECTS` / `CHANNEL_VISIBLE_ROWS` | `pinned` | `channel_row_hit_mirrors_the_pinned_row_rects`, `channel_visible_rows_pin_the_exe_dialog_row_count` |
| row FULL reads the stamped population, not the wire capacity: the applier stamps the entry capacity word to 100 (store VA `0x524789`, file `0x124789`) and copies population into the row before comparing, so FULL is `active && population >= 100` and the bar takes frame arg 3 (layer 2) at >=100, arg 2 (layer 1) at <=99 | `FUN_00524750` VA `0x524750` / file `0x124750`; setter `FUN_0042f870` VA `0x42f870` / file `0x2f870`; re-stager `FUN_00475000` VA `0x475000` / file `0x75000` | `CHANNEL_FULL_POPULATION` = 100, `channel_row_full`, `CHANNEL_BAR_NORMAL_FRAME` = 1, `CHANNEL_BAR_FULL_FRAME` = 2 | `pinned` | `ev_d95faa9f1f0a1557da60b70b948e756e931dc086458061c7c6f15d834b3b2799`; `ev_1760c4f6bff59c73fa93c4658a7fe3edf5299139143fe4f88461bc0bd19d2229`; `channel_full_reads_the_stamped_population_not_the_wire_capacity`, `channel_bar_art_paints_frame_one_at_the_row_origin` |
| `CH_Enter` face frames: the row motion tick (not the applier) writes child 4 on every motion — cursor in the face rect with press-state word `+0x94` == 0 writes frame arg 1 (record 0, hover), == 1 writes arg 2 (record 1, pressed), every other outcome arg 3 (record 2, rest); second setter argument is 3 on all writes; gated on joinable word `+0x98 != 0` and word `+0x9c == 0`. The applier child-4 arm only saves the rect (<100) or hides (arg 0, >=100), so the tick is the rest writer that `docs/channel-fill.md` left OPEN | `FUN_00524520` VA `0x524520` / file `0x124520` (arg pushes VA `0x52460e`/`0x52463e`/`0x52464c`; state compares VA `0x524603`/`0x524633`; gates VA `0x524574`/`0x524587`/`0x524597`); setter `FUN_0042f870` VA `0x42f870` | `channel_enter_layer`, `CHANNEL_ENTER_HOVER_FRAME` = 0, `CHANNEL_ENTER_PRESSED_FRAME` = 1, `CHANNEL_ENTER_REST_FRAME` = 2, `ChannelPointerState` plumbed `ScreenGame::paint_channel -> ChannelScene::paint_rows -> paint_channel_scene -> paint_channel_rows` | `pinned` | `ev_c6ac4a9a53a6b1898b552ba4cf59698e57a1344f8b6f8c82a1fc261a62ee46e4`; assembly `ev_e2426b607b818d98d1fd04aeba1793e8070cde80ccb9d5092cc6e8edfe12a5`; `channel_enter_layer_maps_the_motion_tick_arms`, `channel_enter_face_paints_hover_and_pressed_frames_under_the_pointer`, `channel_enter_face_paints_rest_frame_two` |
| channel digits paint `gateway_id * 30 + channel_id + 1` in two wells: the applier stores that shown number from the 13-byte row words (gateway word 0, channel word 1) and writes frame arg `shown / 10 + 1` (tens) and `shown % 10 + 1` (ones); rig #304 pinned the `channel_id + 1` form at gateway 0 only | `FUN_00524750` VA `0x524750` / file `0x124750`; `docs/channel-fill.md` (rig capture) | `channel_digit` (`paint_channel_scene -> paint_channel_bar_art`), row words at +0/+2 | `pinned` | `ev_fb05969a6008941644297c0317939b18e213d9f556d58bbc89b0176670ad18ab` (exe SHA-256 `83a04541…72c823b`); guards `channel_digits_read_one_based_off_the_wire_id`, `channel_digits_select_tens_and_ones_frames`; mutation removing the `gateway * 30` term: `gateway 1 id 0 tens → 3` fails, exit 101 |


| confirm payload: `ChannelLogin` 1004 carries raw (zero-based) `channel_id` after `gateway_id` | `FUN_0048e280` file `0x8e280` → 1004 send; `ChannelLogin` body | `CHANNEL_LOGIN_COMMAND`, `ChannelLogin::encode_body` | `pinned` | `channel_login_encodes_gateway_then_raw_channel_id` |
| NORMAL-mode notice raised when emblem handler's `FUN_004f7a10()` (this+0x58) == 1 | `FUN_0048e280` file `0x8e280` | `FUN_004f7a10`, `+0x58` | `pinned` | `relay_down_for` (relay_gate) |
| emblem press: lit emblem button (`0x19201002..06`) sets family index and enters Channel | `FUN_0048e280` file `0x8e280` | `PlanetAction::Emblem { band: Some }`, `PlanetBoardState::apply_action` | `pinned` | `lit_emblem_press_sets_the_family_band_before_channel` |
| bare-BOUND `STATE_CHANNEL` declares 31 paint ids; the state-open gate creates one art-less control per class-coded record with an all-zero rect | `FUN_0048a060` file `0x8a060`; `FUN_0048a620` file `0x8a620` | control array `+0xc`, stride `0x11c`, `code & 0xff0000`, bind flag `+0x18` | `pinned` | `ev_9c996398c9028316ba60ddf5d8356f6cfafdef263afb6b7ea004985e5b6d766d`; `channel_bare_bound_entries_stage_as_artless_controls_with_zero_rects`; `live_channel_scene_stages_the_declared_control_codes` |

| mode buttons `0x8C201011..15`: the dialog handler refuses the whole five-code family range under the `FUN_004f7a10() == 1` gate (NORMAL-only notice `0x647210`; no family index, host, or list state written for any mode), otherwise records `code - 0x8C201011`, clears the list/scroll words and calls the shared reconnect; the reconnect selects one of three hosts with ports `0x998f`/`0x9990` | `FUN_00474630` file `0x74630`; `FUN_0058c6c0` file `0x18c6c0` | five-code range, family index, host array, port words, notice branch, list reset | `pinned` | `ev_242476021b0d39f3603f9e1e92286910a8fb14ae3a59b159cd9cb09f07829559`; `ev_df13fd9cd450b54c41f61f7b793b84d5a5c3ae2f1517f2715a52f48fe4da6631`; earlier dossier `ev_d6c125e1143730189ac7869ad57ae36b1b49219e40ab0a5076036517cf63a000`; `channel_hard_mode_selects_host_zero_and_the_low_port`, `channel_normal_mode_selects_host_one_and_the_high_port`, `channel_easy_mode_selects_host_one_and_the_low_port`, `channel_free_mode_selects_host_two_and_the_high_port`, `channel_drum_mode_selects_host_two_and_the_low_port`, `channel_mode_button_press_from_snapshot_selects_the_exe_host`, `relay_gate_refuses_every_channel_family_press_without_writing_the_family`, `relay_down_boot_gates_every_channel_mode_click_into_the_normal_only_notice` |
| row enter-face hit: `FUN_00474630` down handler updates the row offset and calls `FUN_00475260`, which cues slot 9 via `FUN_00551870(9,0)` and sends only opcode `0x3ec` (1004); no local Room transition exists in that arm. `FUN_0055a110` (1005) case 0 reads `DAT_00768b40` and posts request 4030 (`0xfbe`, type 4) through `FUN_00556270`; it never calls `FUN_00478c50`/ChangeState or mounts `CStateRoom`. The real Room-entry trigger after login is OPEN. Shell click path applies highlight + slot 9 feedback and queues `ChannelLogin`; offline `GameLoop::ingest_snapshot` drains the queue into the local Room entry, and the live session completes after the 2001 identity | `FUN_00474630` VA `0x474630`; `FUN_00475260` VA `0x475260`; `FUN_00551870`; `FUN_0055a110` VA `0x55a110` | opcode `0x3ec`, cue slot 9, row offset/highlight, request 4030 (`0xfbe`), queued channel state, identity fetch 2001 | `pinned (click feedback + 1004); OPEN (Room trigger after login)` | `ev_38cd70ac729d3aa4671a943fdd6ea527b9824947ef7a46892a6c90a942dfb64d`; `ev_df13fd9cd450b54c41f61f7b793b84d5a5c3ae2f1517f2715a52f48fe4da6631`; `ev_ea36f1c3297d5f0dccf9ad90402ca7cb12d3cd891fa5a404175e8826a1878ccd`; `ev_55124e7a68cb4fc6d7f2c0c08549e0274717bfdd5346b62343867649fa562059`; `ev_b57e9b4a8d145a5297167e773cf14f0044f016be7ed06f1e3f218fad764a13e5`; `nonresident_live_channel_face_press_cues_slot_9_and_sets_highlight`, `resident_live_channel_face_press_cues_slot_9_and_sets_highlight`, `offline_run_play_channel_face_click_enters_room`, `face_click_selects_channel_row_and_enters_rooms`, `face_click_enters_the_highlighted_channel`, `channel_enter_face_enters_room_on_down_and_release_dispatches_nothing_more`, `tt230_face_click_reaches_room_entry`, `channel_click_maps_through_viewport` |
| reconnect writes the selected host/port into the connection descriptor before its authorize/login sequence and marks the session reconnected; the caller's relay-notice test is dead because this helper returns success on every path in 7.55 | `FUN_0058c6c0` file `0x18c6c0`; caller `FUN_00474630` file `0x74630` | host array indices 0/1/2, port words `0x998f`/`0x9990`, descriptor `in_ECX + 0x103b0`/`+0x10408`/`+0x103c0`, return 1 on all paths | `pinned` | `ev_2afc26795383b68a3597d6de08663f95ea6245510c43a983aa6fdb3bb3098e28`; `ev_4d720277efdb7c8523fd3c8e6a0a17a7d2523e18bf00479d351fdd8483366715`; `channel_mode_press_dials_each_staged_endpoint_and_refetches_from_it`, `failed_channel_redial_keeps_the_endpoint_staged_and_the_old_gateway` |
| HARD (`0x8C201011`) from a live boot press stages host 0 and the low port, clears the rows and sends no frame on the boot socket | `FUN_00474630` VA `0x474630` / file `0x74630`; `FUN_0058c6c0` VA `0x58c6c0` / file `0x18c6c0` | five-code bound `0x8c201011..15`, offset `code - 0x8c201011` at `DAT_0076fc38`, host 0, port `0x998f` | `pinned` | `ev_88f325514f0b696a288d527f6d7f9bed60bd37cc73c100e5b3c786a34cf4b8ed`; `ev_6849e279e94ae133f4c0880417fd8cc75d30e039f18fa01491c7c336d6449135`; `tier3_live_channel_hard_press_stages_host_zero_and_the_low_port_from_boot` |
| NORMAL (`0x8C201012`) from a live boot press stages host 1 and the high port | `FUN_00474630` VA `0x474630` / file `0x74630`; `FUN_0058c6c0` VA `0x58c6c0` / file `0x18c6c0` | explicit case `0x8c201012`, host 1, port `0x9990` | `pinned` | `ev_88f325514f0b696a288d527f6d7f9bed60bd37cc73c100e5b3c786a34cf4b8ed`; `tier3_live_channel_normal_press_stages_host_one_and_the_high_port_from_boot` |
| EASY (`0x8C201013`) from a live boot press stages host 1 and the low port | `FUN_00474630` VA `0x474630` / file `0x74630`; `FUN_0058c6c0` VA `0x58c6c0` / file `0x18c6c0` | explicit case `0x8c201013`, host 1, port `0x998f` | `pinned` | `ev_88f325514f0b696a288d527f6d7f9bed60bd37cc73c100e5b3c786a34cf4b8ed`; `tier3_live_channel_easy_press_stages_host_one_and_the_low_port_from_boot` |
| FREE (`0x8C201014`) from a live boot press stages host 2 and the high port | `FUN_00474630` VA `0x474630` / file `0x74630`; `FUN_0058c6c0` VA `0x58c6c0` / file `0x18c6c0` | explicit case `0x8c201014`, host 2, port `0x9990` | `pinned` | `ev_88f325514f0b696a288d527f6d7f9bed60bd37cc73c100e5b3c786a34cf4b8ed`; `tier3_live_channel_free_press_stages_host_two_and_the_high_port_from_boot` |
| Extend ids `0x8C01A003..06`: the dialog hit-tests four rects at `this+0x188 + i*0x10` and sends 1004 with a channel word from the indexed 16-byte-stride array | `FUN_00474570` VA `0x474570` / file `0x74570`; `FUN_00475260` VA `0x475260` / file `0x75260`; cursor `FUN_005488f0` VA `0x5488f0` / file `0x1488f0` | code bound `0x8c01a002..07`, `DAT_00769e70`, divisor `0x1e`, family stride `300`, entry stride `0x10`, opcode `0x3ec` | `pinned` | `ev_d4d3bc166f006d59236b2e3d871c76ed46590a3eab20f5c5453c0b8852191472`; `tier3_live_channel_extend1_row_0_sends_the_exe_channel_login_from_boot`, `tier3_live_channel_extend2_row_1_sends_the_exe_channel_login_from_boot`, `tier3_live_channel_extend3_row_2_sends_the_exe_channel_login_from_boot`, `tier3_live_channel_extend4_row_3_sends_the_exe_channel_login_from_boot` |

| DRUM (`0x8C201015`) from a live boot press stages host 2 and the low port | `FUN_00474630` VA `0x474630` / file `0x74630`; `FUN_0058c6c0` VA `0x58c6c0` / file `0x18c6c0` | case `0x8c201015`, host 2, port `0x998f` | `pinned` | `ev_f8e1b07890033adc4f4d4f66036e08f518b7c2f2e6861010446d257f09906bda`; `ev_ea1661756c1c44c91ab346a18305e08d4f797eac4edbf3b357917bc65b215853`; `tier3_live_channel_drum_press_stages_host_two_and_the_low_port_from_boot` |
| the sheet's X record `0x8C200002` (bnd rect 1, (541,151) 48x38) closes the dialog to the bare board; one pixel left of the record does nothing | `FUN_00474800` VA `0x474800` / file `0x74800` | code compare `0x8c200002`, child message `0x0f`, category `100` | `pinned` | `ev_f8e1b07890033adc4f4d4f66036e08f518b7c2f2e6861010446d257f09906bda`; `tier3_live_channel_x_close_answers_only_inside_the_bnd_close_rect_from_boot` |
| the sheet's EXIT power button `0x8C20001B` (corner record (750,561) 38x38) closes the dialog and opens the quit question, captioned from the transfer word: cancel-and-exit at file `0x247278` while a song downloads, else the plain text at file `0x247258` | `FUN_00474800` VA `0x474800` / file `0x74800`; `FUN_004f7a10` VA `0x4f7a10` / file `0xf7a10` | code compare `0x8c20001b`, effect slot 5, `this+0x28` close forward, subcode `0xffe`, transfer word at `+0x58` | `pinned` | `ev_f8e1b07890033adc4f4d4f66036e08f518b7c2f2e6861010446d257f09906bda`; `ev_c011358ef9d08347ef8b35d32e45b942516088a6f6cd5766f99ae6213299eeb9`; `tier3_live_channel_info_exit_opens_the_quit_confirm_from_boot`; caption arm `quit_confirm_offers_download_cancellation_while_a_song_downloads` |
| the scrollbar composite `0x8C02100C` (bnd rect 11, (573,213) 21x216) absolute-sets the list top on a bar drag: no move without the captured press, the last page at the track bottom, the first page back at the track top | notify arms `FUN_004749a0`/`FUN_004749f0` VA `0x4749a0`/`0x4749f0`, file `0x749a0`/`0x749f0`; re-stage `FUN_00475000` VA `0x475000` / file `0x75000`; drag tick `FUN_0050e7c0` VA `0x50e7c0`; setter `FUN_0050ec20` VA `0x50ec20` | notify ids `0x13`/`0x14`, control code `0x8c02100c`, list top `this+0x184`, captured flag `this+0xc4`, clamp `[0, max-page]` | `pinned` | `ev_f8e1b07890033adc4f4d4f66036e08f518b7c2f2e6861010446d257f09906bda`; `ev_c011358ef9d08347ef8b35d32e45b942516088a6f6cd5766f99ae6213299eeb9`; `tier3_live_channel_bar_drag_absolute_sets_the_list_top_from_boot` |

The twelve tier-3 legs boot through `main.rs::run_play` -> `connect::connect_and_login_with_transport` and enter Channel by the staged emblem. The five family legs press each `.bnd`-staged family rect and assert the family, host/port, cleared row pixels and no premature boot-socket frame. The four extend legs press the exe-pinned row face centres and assert the exact 1004 gateway/channel pair each row stages. The three sheet legs read the X, the bar track and the power button from the same parsed sheet (the live scene stages the mode rects only), assert the one-pixel close boundary, the drag's first/last page and the quit sheet with its transfer caption. Their spec, the eight `DEAD` ids excluded from the pool and the four non-`DEAD` ids this wave took are in `docs/parity/channel-live-input-statics.md`.

Static read (exe SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`, Ghidra 12.2): the mode handler records the five-code offset, clears the two list words, calls the shared helper and posts the NORMAL-only notice only under the relay gate. The helper stores the chosen host string and port word in the connection descriptor, runs the same authorize/login sequence as boot through its socket helpers, and sets three reconnect state words. It returns success on every path; the relay-specific failure string at file `0x2471e8` therefore has no live emitter here — the contradiction is kept, not resolved. Our session dials the staged endpoint with the boot's ten-second gateway timeout, replays boot's authorize, and refetches `GetChannelList` only on the new socket; a failed dial keeps the endpoint staged and warns instead of reopening the old host. The two-listener guard drives HARD then NORMAL through `press_channel_mode -> poll_attempts -> poll_channel_reconnect` and reads the list answer from the second endpoint.

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves only when its control code appears in a staged placement with `rect.w > 0 && rect.h > 0`; otherwise it needs an OPEN row below with a reason and a next evidence step. Generated by `scripts/gen-paint-census-open.py`; do not edit the tables by hand.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `STATE_CHANNEL` | 31 | 0 | 31 |

All 31 declared paint ids are class-coded records in the real
`STATE_CHANNEL` block (codes `0x12100001`–`0x12500031`). The live staging
chain (`main.rs::run_play -> assemble_online_session ->
session::OnlineSession::stage_live_art -> live_art::stage_live_scenes ->
stage_interface_scenes -> stage_state(State::Channel) ->
ScreenGame::load_scene`) stages each with its declared code and a
zero rect. The block's bare `BOUND` line selects no `.bnd`, so the exe
skips the rect getter (`FUN_0048a620` reads rects only when the bind
flag at descriptor `+0x18` is set). The dialog's visible rows still
come from `Dialog_ChannelInfo.bnd` and the code-mounted channel art,
not from this block.

### OPEN paint ids

| id | block | reason |
|---|---|---|
| `IDC_BACK_SCHANNEL_1` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_ANI` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_COUNT1` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_COUNT10` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_COUNT2` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_COUNT3` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_COUNT4` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_COUNT5` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_COUNT6` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_COUNT7` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_COUNT8` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_COUNT9` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_IN1` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_IN10` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_IN100` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_NUMBER1` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_NUMBER10` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_NUMBER100` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_WHOLE1` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_WHOLE10` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_IMAGE_SCHANNEL_WHOLE100` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_TEXT_SCHANNEL_TITLE1` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_TEXT_SCHANNEL_TITLE10` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_TEXT_SCHANNEL_TITLE2` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_TEXT_SCHANNEL_TITLE3` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_TEXT_SCHANNEL_TITLE4` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_TEXT_SCHANNEL_TITLE5` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_TEXT_SCHANNEL_TITLE6` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_TEXT_SCHANNEL_TITLE7` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_TEXT_SCHANNEL_TITLE8` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |
| `IDC_TEXT_SCHANNEL_TITLE9` | `STATE_CHANNEL` | Z: declared with no geometry; the block stages a code and a zero rect |

First unresolved id per block with OPEN ids:
- `STATE_CHANNEL`: `IDC_BACK_SCHANNEL_1` — Z: declared with no geometry; the block stages a code and a zero rect

### Ink, not codes

The `resolved` column now counts only placements with `rect.w > 0 &&
rect.h > 0`. All 31 `STATE_CHANNEL` placements carry a zero rect, because the
block's bare `BOUND` selects no `.bnd` and `FUN_0048a620` skips the rect
getter without the bind flag, so the exe also stages them without geometry.
Every declared paint id in this block therefore has a generated OPEN row with
reason Z. Ink for the dialog comes from `Dialog_ChannelInfo.bnd` and the
code-mounted channel art, not from this block; see `docs/channel-fill.md`.

The rows above are written by `scripts/gen-paint-census-open.py` from the
same staging call the guard uses (#1205). REA evidence: `ev_9c996398…`
(state-open gate) and `ev_343e31bc…` (rect getter), exe SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
