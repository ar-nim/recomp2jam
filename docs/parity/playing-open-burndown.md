# Playing-state OPEN deviation burndown

Date: 2026-12-11. Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). VA = file offset + `0x400000`.
Method: `docs/parity-method.md` (static-first). All fresh reads below are
new REA evidence for this lane (Ghidra 12.2 via REA).

## Result

- OPEN rows at start: **122**.
- Rows settled: **26** (15 CONFIRMED, 10 FIXED CODE, 1 FIXED TEST: the
  2026-12-11 burndown's 23 including 5 closed by
  `pocket/p1-playing-presentation-107234` (live-1 #22/#35, live-2 #26/#29/#38),
  plus 3 closed by song-end lane `pocket/p1-song-end-result-transition`:
  live-1 #37/#38 and art `finished_song_lands_on_result_without_invented_score_digits`).
- Rows kept OPEN: **97**, each with an exact next evidence step (the 100 of
  this burndown minus the 3 song-end closures above).
- Production fixes: JAM gauge fill width/orientation + exact-threshold
  `% 50` wrap; ring catalog mapping (`Itemdata_Korea.dat` row byte `+10`)
  and `SkillRing::all()` catalog order.
- No OPEN row claims parity. Capture, stopped-state, owned-sink and
  ADR-deviation rows stay OPEN.

Master counts after burndown (`docs/parity/playing-test-audit.md`):
CONFIRMED 417, FIXED TEST 15, FIXED CODE 76, OPEN 100 (608 rows); after the
song-end lane closed live-1 #37/#38 and art `finished_song_lands_on_result_without_invented_score_digits`,
the kept-OPEN tables below total 97 (master totals regenerated separately).

## Fresh evidence IDs (this lane)

- `EV_JAM_FILL_ASM` = `ev_ab2b24a580b8b7904ea16269472ba7380f4d96a8a9f1414c2a92dc9eafa44efc`
  — `FUN_004df5d0` assembly (life + JAM edge fills, `% 0x32`, width trunc).
- `EV_JAM_FILL_ASM2` = `ev_fff43e6f059f1a3aebb6d7d4fbc2ed52f6ce758d3111f269df3fd62a88d5d2e5`
  — `FUN_004dfa90` assembly (right edge fills; cached width `0x779ab0`).
- `EV_JAM_PSEUDO` = `ev_1ddd8b3062804806ca59f12b6a4aae58ceac8cf0afc0ee8d248937660e8c716f`
  and `ev_c07c70641ecdf637e951c7fe9384210fde88c9ad9ad363acad2b1913ce851545`
  — `FUN_004df5d0`/`FUN_004dfa90` decompile.
- `EV_50_DOUBLE` = `ev_811197d701d1be0f47fefa908eef3e366c363d2d12d2c7aabbef8b43afee72b3`
  — bytes at `0x64ad80` = `00 00 00 00 00 00 49 40` (double 50.0).
- `EV_SPRITE_WIDTH` = `ev_25f2fa4584f95a7059fb42e3792d6453a038a7c749d1bc55698626cea0b0cd73`
  — `FUN_0041e420` returns image record width (`*(*(view+0x120)+4)`).
- `EV_PAINTERS` = `ev_dbef871e25e499acb582143f43cf4a34eb86ac5c1af31b418bec74b28738bda8`
  — batch decompile `FUN_004e9b70`, `FUN_004ef920`, `FUN_004f20c0`,
  `FUN_005c18d0`, `FUN_004a29c0`, `FUN_004e9ab0`, `FUN_004ef540`,
  `FUN_004f2070`.
- `EV_4E9B70_ASM` = `ev_851fdc98f5f4a629ea098bdef54f5ac205e1178fe08f02132b828d57e0cb950e`;
  `EV_4EF920_ASM` = `ev_5c5adbd9996927a056f8c5d71c965853b41886f041754dc07bccddc88189582c`
  — team/solo TIME/BP/volume paint assembly.
- `EV_APP_BATCH` = `ev_d414acca99e416a5b190d3d8f0bbc31c34ebb05aa3b2e25233a18fd6035fcbb9`
  — `FUN_004e7850`, `FUN_004e7420`, `FUN_004e9b70`, `FUN_004ef920`,
  `FUN_0056f900`, `FUN_0056eca0`, `FUN_0056eea0`, `FUN_004da630`.
- `EV_SEAT_BATCH` = `ev_9b03e66b28a898b1a9ad51e76fcfde402d4d0bf629d88ef602f9b5b741fbf195`
  — `FUN_004e07b0`, `FUN_004e0b00`, `FUN_004e0bf0`, `FUN_004e0ff0`,
  `FUN_004e08b0` (emblem painter body; rects `+0xa0/+0xb0/+0xc0`).
- `EV_EMBLEM_XREFS` = `ev_185e331d8155dc7c53c1f27184c824ce256909e43ef95962a2302204eba8de39`
  — `xrefs(FUN_004e08b0)` returns **0** actionable references.
- `EV_EMBLEM_PTRS` = `ev_7aaa467309d0fdcce128b8831803f18e571f9f13c5d899996428a0b14a008f62`
  — byte sweep `b0 08 4e 00` over all segments returns **0** matches
  (no vtable/function-pointer slot in the image).
- `EV_B54_SEARCH` = `ev_2cea6721e56546d1d9fb324d1b3119dd9d7bff754b29ceeec2a456e46e627ea5`
  — `search_instructions(operand 0xb54)`: 7 reads + the sole displacement
  store at `0x5c1917` inside `FUN_005c18d0` (Vorbis codebook cleaner).
- `EV_B54_STORE_SWEEP` = `ev_6fb5470eed36c416141faf7d015fbee7a619c73eb6c81c09e522b61ae66d8a56`
  — byte sweep `54 0b 00 00` finds no other `+0xb54` store site.
- `EV_MODE_READS` = `ev_8fcd9e72fe19ed5d7ec18b98e676043edc59e34c95aaedff904b3f8d2b68a7eb`
  — `xrefs(0x77ee84)`: 14 reads, no write.
- `EV_RING_MODE` = `ev_dda9185d01dfe9d9ce24d72d53bb1f39069dd860ab223e8a897ca943b46f173f`
  — `FUN_0056ffa0`: type-2 scan (catalog `+0xb == 2`), kind 2/3/4 ->
  type-2 mode 1/2/3.
- `EV_KIND_MODE` = `ev_73068d5746a1fa776b73c87051b69149c333635399bc5b5fd4bcd325037104de`
  — fresh `FUN_0056ffa0`: kind 2->1, kind 3->2, kind 4->3.
- `EV_PLANNER_GATE` = `ev_16ed5f7fe3cacacee1a92b0c71368147bc0f211ffa73c4021301bca2f1f13459`
  — `FUN_00574330` `0x574374 CMP [EBP+8], 3 / JNZ 0x5758c0`; returns
  immediately unless stack argument is 3.
- `EV_PLANNER_CALL` = `ev_a31fcadbf71263ef8852c87010f428a92911e720b9ce54a3e4c9514b3fdc94a8`
  and `ev_632dc2e0110bbb191bcba8ddd8347bb7bb0636f81d007e70bf7cd6a009f0021f`
  — `FUN_00571d60` pushes `[EBP+0x14]` at `0x572c33` as the planner gate argument.
- `EV_TYPE2_PUSH` = `ev_d7bfec3f3520c72c872ce88fe2945fb4e83b21076a3a889d5b62da18fe84ed65`
  — `FUN_0056ffa0` pushes the type-2 mode local at `0x570222`-`0x570227`;
  argument 4 is type-2 mode 0-3, not the difficulty index.
- `EV_LANE_MAP` = `ev_35b5ddd9df413af484645fbb9ae252a0bac98c3069f1df86b75772b8b366b8ac`
  — `FUN_00571c30` assembly.
- `EV_LANE_CALLER` = `ev_cfa24f55cc1b4aa7e7d9544f2f5c9d14aea38c087b5d75cb49ccafe0eba31b97`
  — `FUN_00571d60` call site `0x571e42` (buffer is a stack local).
- `EV_TALLY` = `ev_1ddd8b3062804806ca59f12b6a4aae58ceac8cf0afc0ee8d248937660e8c716f`
  — `FUN_004df5d0`/`FUN_004dfa90` also paint tally digits and own combo.
- `EV_SONG_END` = `ev_9a288205a1af82641016fd4e54d36e1be5785975b85ba9144cd24de72b86c1ba`
  — `FUN_00577630` event-list scan (window `+0x880`, base `+0x884`,
  emits code 10 when list empties and code 7 for lookahead events).
- `EV_RANK_WIDGET` = `ev_f5eb870298509333e84d87b47be8b3e0f8bb1948c7da4c98b1ebbd3ba8364c25`
  — operand sweep `0x217d`: only copy/init/writer sites; no widget reader.
- `EV_HELD_CONSUMER` = `ev_20cb967684e9ebca9133faf455b29f4b866c49555ab3f19f48558e7b480de782`
  — `FUN_0056c2f0`/`c0a0`/`c670`/`c810`/`5844a0`/`56b730` (beam
  segment blit passes the lane sprite surface; no new sprite identity).
- Local data reads (installed, read-only, 2026-12-11):
  `Itemdata_Korea.dat` consumable ring rows and `ControlList_Playing.txt`
  rows `0x1B50007F` = `Jamgauge_left_bar.ojs`, `0x1B500080` =
  `Jam_gauge_text.ojs`, `0x1B500004` = `BpPoint_Left_bar.ojs`,
  `0x1B500002` = `Playing_ChatWindow.oji`, `0x1B50000F` =
  `Playing_Hottime_Alram.ojs`, `0x1B500073` = `Playing_Menu.ojs`.

## Rows settled (26)

| ledger / row | test | verdict | evidence + change |
|---|---|---|---|
| live-1 #37 | `song_ends_when_the_measure_tick_list_drains` (was `finishes_after_tail_with_all_judged`) | FIXED CODE | Ported `FUN_00571d60` list `+0x4f0` and `FUN_00577630` drain (`ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`); sentinel at closing-node ms ends the song regardless of pending notes. Red on legacy `last + 1500`, green on port. |
| live-1 #38 | `empty_chart_ends_on_the_first_active_tick` (was `empty_chart_never_finishes`) | FIXED CODE | Loader pushes closing `(0, 0, 0)` at `0x572b47` (`ev_d739eedf3a690f285440a91c44c1ab079f1bdd2f5998b5026a00e1cb55f1ac67`); first song-clock update ends the empty chart. Red on legacy rule, green on port. |
| art | `finished_song_lands_on_result_without_invented_score_digits` | FIXED CODE | Staged 120 BPM closing list ends at ms 6000 (5999 stays Playing, 6000 lands on Result) instead of 7000 ms `last + 1500` walk; red on legacy rule, green on port. Guards also `staged_song_timing_survives_chart_reloads_after_set_chart_tempo`. |
| live-1 #23 | `jam_fill_width_scales_verified_progress_to_width` (was `jam_fill_rows_...`) | FIXED CODE | `EV_JAM_FILL_ASM`, `EV_JAM_FILL_ASM2`, `EV_JAM_PSEUDO`, `EV_50_DOUBLE`, `EV_SPRITE_WIDTH`. Exe width = `trunc(width * (progress % 50) / 50.0)`, left-to-right on both edge gauges; shell vertical fill replaced; panel-bottom bar no longer filled. |
| live-1 #71 | `hidden_ring_keeps_lanes_and_covers_the_bottom` | CONFIRMED | Catalog row 1503 kind 5; `FUN_0056f900` 5 -> mode 1 (`E_RINGMAP`); test now asserts `catalog_ring_kind 5` / `type3_mode 1`. |
| live-1 #72 | `sudden_ring_keeps_lanes_and_shows_only_the_bottom` | CONFIRMED | Row 1507 kind 6 -> `FUN_0056f900` mode 2; assertions added. |
| live-1 #73 | `dark_ring_keeps_lanes_and_shows_only_the_middle` | CONFIRMED | Row 1511 kind 7 -> `FUN_0056f900` mode 3; assertions added. |
| game | `jam_gauge_cool_and_good_fill_toward_the_first_threshold` | CONFIRMED | `EV_JAM_FILL_ASM`, `EV_JAM_FILL_ASM2`, `EV_50_DOUBLE`; `bar_progress`/`fill_milli` use `(progress % 50)/50` (3 -> 60 permille). |
| game | `jam_gauge_bar_wraps_at_the_exact_threshold` (was `jam_gauge_full_bar_grants_only_past_the_threshold`) | FIXED CODE | Same reads. Production `fill_milli` used `progress - level*50` and reported 1000 at exact 50; exe `% 50` gives 0 at exact 50, then 2/50 after the grant. Fixed `JamState::bar_progress`/`JamGauge::fill_milli`; test rewritten (50 -> 0; 52 -> 40). |
| game | `miss_sounds_only_under_the_battle_arm` | CONFIRMED | `EV_B54_SEARCH`, `EV_B54_STORE_SWEEP`, `EV_MODE_READS`; `docs/audio-cue-inventory.md` §OPEN-6 stopped read `+0xb54 = 0`. The `+0xb54 == 1` arm is dead (sole store is the Vorbis codebook cleaner on another object); model needs no `+0xb54` input. |
| game | `mirror_ring_reverses_without_randomness` | CONFIRMED | Row 1495 kind 2 -> `FUN_0056ffa0` mode 1 -> `FUN_00571c30` 7KEY reversal (`EV_RING_MODE`, `EV_LANE_MAP`). |
| game | `random_ring_shuffles_once_for_the_chart` | CONFIRMED | Row 1499 kind 3 -> mode 2 -> full shuffle `FUN_00573940` once at chart load. `FUN_00574330` returns unless stack arg == 3 (`EV_PLANNER_GATE`, `EV_PLANNER_CALL`, `EV_TYPE2_PUSH`, `EV_KIND_MODE`); test now asserts `!reshuffles_each_measure()`. Only Panic mode 3 rebuilds per measure. |
| game | `hidden_ring_leaves_lanes_straight_through` | CONFIRMED | Row 1503 kind 5 -> mode 1; lanes identity (`EV_LANE_MAP`). |
| game | `sudden_ring_leaves_lanes_straight_through` | CONFIRMED | Row 1507 kind 6 -> mode 2; lanes identity. |
| game | `dark_ring_leaves_lanes_straight_through` | CONFIRMED | Row 1511 kind 7 -> mode 3; lanes identity. |
| game | `reverse_dark_ring_leaves_lanes_straight_through` | CONFIRMED | Row 1519 kind 9 -> mode 4; lanes identity (mode 4 paint stays OPEN in live-1 #74). |
| game | `panic_ring_rebuilds_a_fresh_shuffle_each_measure` | CONFIRMED | Row 1515 kind 4 -> type-2 mode 3 -> planner gate passes (`EV_PLANNER_GATE`) -> full shuffle per measure. |
| game | `every_ring_lists_exactly_once_in_catalog_order` | FIXED TEST | Enum order was `... ReverseDark, Panic`; shipped consumable rows order is 1495 mirror, 1499 random, 1503 hidden, 1507 sudden, 1511 dark, 1515 panic, 1519 reverse-dark. Fixed `SkillRing::all()` and added a data-gated catalog read asserting each row id/kind. |
| legs #63 | `shots::playing_shot_paints_the_staged_volume_readout` | CONFIRMED | `EV_4E9B70_ASM`, `EV_4EF920_ASM`, `EV_PAINTERS`: volume `+0xeac` / double 2.55 at `0x644890`, trunc, `%d％` at `0x64b308`, control `+0x7b0`; 148 -> `58％`. |
| legs #66 | `shots::playing_time_fill_stays_inside_the_staged_bar_rect` | CONFIRMED | `EV_4EF920_ASM`, `EV_4E9B70_ASM`, `EV_PAINTERS`: TIME fill width = `trunc((right-left)*percent/100.0)` on the control's own rect (`FUN_0050dc60` copy); no separate y=560 fill row. |
| art | `gauge_rows_carry_their_fill_arms` | CONFIRMED | `ControlList_Playing.txt` local read: `0x1B50007F` = `Jamgauge_left_bar.ojs`, `0x1B500004` = `BpPoint_Left_bar.ojs`; JAM fill `EV_JAM_FILL_ASM`, `EV_JAM_FILL_ASM2`, `EV_50_DOUBLE`. |
| live-1 #22 | `paint_shows_score_combo_and_word` | FIXED CODE | Strip table `0x67e120` (`ev_3b311c0c…`) and `FUN_004e85f0` solo word origin `(0x7d,0x172)` (`ev_47db5f2f…`, `ev_6683ea20…`); exact `JUDGEMENT_WORD_CONTROL_NATIVE` assert added. |
| live-1 #35 | `jam_gauge_grant_advances_level_digits_and_empties_fill` | FIXED CODE | `FUN_004e21c0` -> `FUN_0050d6b0` level anchors (`ev_4fc78cf7…`, `ev_88f5195b…`); exact `JAM_LEVEL_NATIVE_Y = 0x73` assert added. |
| live-2 #26 | `judgement_word_centres_on_the_exe_control_origin_while_combo_digits_ink_the_box` (was `judgement_word_stays_at_the_line_while_combo_digits_ink_the_box`) | FIXED CODE | Fallback word centres on `(0x7d,0x172)` from `FUN_004e85f0` (`ev_47db5f2f…`, `ev_6683ea20…`); exact assert, test rename and doc fix. |
| live-2 #29 | `combo_glow_stages_parser_frames_in_stored_order` | FIXED CODE | View interval `0x1e` from `FUN_0042ee70`/`FUN_0042f400` (`ev_46983684…`); replaced the old stand-in and pinned the 209/210 ms boundary; comment aligned to FIXED CODE. |
| live-2 #38 | `skinned_tail_span_shows_beam_art` | FIXED CODE | `FUN_0056eea0` blits only the lane body column (`ev_47db5f2f…`, `ev_53cbb167…`); release-beam overlay removed. |

Settled rows that were already CONFIRMED but whose OPEN commentary was
refreshed (no verdict change): live-1 #69, #70, #75, #76, #77;
highway `hold_tick_count_paints_under_the_caption_plate` (count source now
tied; anchor only OPEN); game `unknown_modifier_byte_plays_straight_through`
(mode 0 arm confirmed; mode 2/3 unknown arm stays OPEN).

## Rows kept OPEN (97)

Every row below keeps its ledger evidence IDs; fresh negative reads are
named where this lane re-read them. None claims exe parity.

### `playing-test-audit-live-1.md` (17)

| row | test | next evidence step |
|---:|---|---|
| 1 | `capture_pins_rewrite_staged_hud_anchors_when_the_playing_sprites_are_staged` | Trace `Playing1.opi`/`State_Playing.bnd` control placement arms + fallback HUD word paint; capture #843 offsets stay OPEN. |
| 2 | `jam_bar_shell_inks_the_pinned_rect_when_staged_art_is_present` | Same control-placement trace; fallback shell ink. |
| 3 | `life_band_paints_orange_ink_inside_the_pinned_rect` | Same; life edge fill now `EV_JAM_FILL_ASM` (rect top from life), anchor remains capture-pinned. |
| 4 | `jam_label_ink_lands_in_the_paired_rows_when_the_gauge_is_staged` | Trace `Jam_gauge_text.ojs` (`0x1B500080`) placement arm; control list row read locally. |
| 6 | `capture_pins_move_the_count_grid_and_time_bar_when_fields_are_staged` | Trace count-grid/time-bar binding; staged TIME fill now CONFIRMED (legs #66). |
| 27 | `jam_level_grant_flashes_the_staged_jam_effect` | Stopped-state watch on Playing `EFFECTJAM` controls across a jam grant (`FUN_004a29c0` writer sweep names only shop paint; `EV_PAINTERS`). |
| 28 | `long_note_effect_oja_rings_stage_the_hold_paint` | Implement generic `FUN_004e7850` stage-suffixed `LongNote_Effect` arm in `PlaySkin`; trace `FUN_004189b0` gate + stage `.ojt` frames. |
| 29 | `held_note_paints_the_staged_ring_frames` | Same stage-numbered body gap. |
| 33 | `jam_gauge_empty_shows_shell_without_fill` | No-archive fallback ink/anchors; exe fill width pinned (`EV_JAM_FILL_ASM`). |
| 34 | `jam_gauge_cool_and_good_fill_both_edge_bars` | Fill shape pinned; fallback ink/anchors remain. |
| 39 | `release_strike_rates_the_armed_tail_exact_cool` | Rating confirmed; 1.5 s finish window remains OPEN (`EV_SONG_END`). |
| 45 | `hold_missing_head_kills_the_tail` | Counts confirmed; 1.5 s finish window OPEN. |
| 46 | `bad_head_strike_kills_the_paired_tail` | Core confirmed; 1.5 s finish window OPEN. |
| 61 | `empty_tail_degrades_to_tap` | Tap seam/payload bits confirmed; 1.5 s finish window OPEN. |
| 66 | `sudden_curtain_culls_wide_note_head_overhang_past_its_lane_column` | Shell lane-column clip deviation; `EV_HELD_CONSUMER` re-read finds no exe lane-column clip in `FUN_0056b730`; next stopped-state clip trace or drop the shell clip. |
| 67 | `sudden_curtain_culls_overhang_while_the_neighbour_lanes_note_survives` | Same lane-column clip deviation. |
| 74 | `reverse_dark_ring_keeps_lanes_and_covers_the_middle` | Catalog kind 9 -> `FUN_0056f900` mode 4 pinned; trace the mode 4/6/5 effect sub-object paint/vtable. |

### `playing-test-audit-live-2.md` (23)

| row | test | next evidence step |
|---:|---|---|
| 1 | `empty_peer_slots_paint_no_gauges` | Locate exe per-seat life-gauge painter/control insertion order; staged-art compare. |
| 4 | `paint_shows_peer_life_fill_over_empty_bar` | Same per-seat gauge fill reader; fallback ink is ADR-0003. |
| 5 | `peer_bars_paint_over_staged_venue_art` | Same venue-vs-peer ordering and fill reader. |
| 6 | `judgement_word_persists_past_the_retired_600ms_window` | Shell ctor-default mode-0 persistence; exe setup arms mode 4 on word controls `0x11..0x16`; exact solo view (`+0x154/+0x164`) OPEN; next step: stopped-state read across a miss. |
| 8 | `notes_carry_cap_highlight_over_blue_core` | Fallback note cap/ink constants; next archive pixel check / ADR. |
| 9 | `receptors_rest_above_the_line` | Receptor/line layer mapping (G6) and capture. |
| 16 | `strike_lights_receptor_and_burst_then_fades` | Note_Click view mode/end frame and stop timing OPEN; interval pinned at `0x1e`; fallback burst ink. |
| 18 | `staged_burst_animates_across_flash_frames` | Note_Click view mode/frame order OPEN; `0x1e` interval pinned; 29/30 ms asserts are seam pin only. |
| 19 | `held_lane_lights_the_staged_kit_beam_column` | Held-lane/layer precedence trace. |
| 20 | `press_flash_steps_the_kit_beam_frames` | Press-time mode-8 kit arm and start/direction OPEN; interval pinned at `0x1e`. |
| 31 | `combo_glow_plays_behind_the_combo_digits` | Glow control mode, placement and layer OPEN; interval pinned at `0x1e`. |
| 32 | `sudden_curtain_hides_tail_beams` | `FUN_0056eea0` span clamp OPEN; fallback `TAIL_BEAM`. |
| 33 | `remap_clears_lane_flashes` | Trace exe remap vs flash clear writer. |
| 36 | `full_lane_skin_replaces_burst_inks_on_strike` | Layer-stack precedence trace. |
| 37 | `receptor_animates_across_flash_frames` | Receptor pad source/mode OPEN; interval pinned at `0x1e`. |
| 39 | `held_note_shows_long_effect` | Hold overlay placement trace. |
| 53 | `hud_digits_keep_procedural_fallback_without_fonts` | Fallback HUD ink/TIME shell; staged comparison. |
| 66 | `zero_aliased_keyeffect_sprite_skips_zero_words_at_its_anchor` | Read sprite vtable draw colorkey skip branch behind `FUN_0056b730` (`EV_HELD_CONSUMER` shows the vtable+0xc call only). |
| 67 | `keyband_arc_frames_convert_rgb24_with_exe_truncation` | Confirm live DirectDraw surface format at `FUN_005848d0` caller (555 vs 565 arm `+0x8c == 0x10`). |
| 68 | `keyband_arc_paints_at_rest_over_the_strip` | Same 555/565 arm confirmation. |
| 69 | `keyband_arc_resource_matches_the_exe_capture_pin` | Same surface-format arm + mode-conditioned resource id. |
| 75 | `long_combo_caption_paints_the_staged_plate_on_the_photo_box` | Plate anchor photo-pinned; trace staged rect/source. |
| 77 | `jam_level_repaints_the_staged_word_and_digits` | Staged JAM word/digit anchors; `FUN_004a1310` code `0x14500087`. |

### `playing-test-audit-highway.md` (4)

| row | test | next evidence step |
|---|---|---|
| 1 | `hold_tick_count_paints_under_the_caption_plate` | Count source now tied (`+0x2152` word − 1); photo-measured digit box/gap (110,304)/4 needs stopped-state or glyph-table read. |
| 2 | `long_label_shrinks_to_the_measured_cell_width` | No Playing live caller; exe `FUN_004a0660` trims fixed 0x9b/0x95 thresholds vs shell generic cell; trace any Playing caption trim rule. |
| 3 | `scene_paints_no_captions_over_the_stage_deck` | Negative caption absence: statics pin + live-input guard (#916). |
| 4 | `missing_captions_paint_nothing` | Same negative caption guard. |

### `playing-test-audit-game.md` (6)

| row | test | next evidence step |
|---:|---|---|
| 117 | `tied_team_totals_fall_back_to_the_lowest_team_id` | Live relay capture of server win-flag byte with tied totals. |
| 118 | `vacated_seat_loses_team_and_total` | Trace S→C room leave/seat-clear into member table. |
| 207 | `rank_broadcast_delivers_each_byte_to_its_rank_holder` | Rank-row widget consumer of holder `+0x217d`; `EV_RANK_WIDGET` finds only copy/init/writer sites, no widget reader. |
| 216 | `cool_level_up_reports_gateway_jam` | Stopped-state read of `0x77ee4e/60/80` at grant send. |
| 218 | `good_level_up_reports_gateway_jam` | Same snapshot writer timing. |
| 244 | `jam_report_carries_post_grant_score_and_sequence` | Stopped-state reads of `0x77ee4e/60/58/80` + life-tick 4014 cadence. |

Non-test OPEN items kept in the game ledger: `lane_map_for_setup` mode 2/3
unknown-modifier arm (caller stack buffer at `0x571e42` uninitialized in the
pseudocode, `EV_LANE_CALLER`; next: model the caller buffer); zero
tick-length measure tick-space guard; `+0xb54`/`0x77ee84` writer note
(`+0xb54` now closed as unreachable; `0x77ee84` abstracted as the sink's
`miss_sounds` input).

### `playing-test-audit-screen.md` (24)

| row | test | next evidence step |
|---:|---|---|
| 1 | `loaded_chart_scales_notes_down_the_highway` | 70x60 fallback scale/lookahead shell-only; capture/ADR for fallback. |
| 7 | `judged_lane_effect_appears_then_expires_on_the_playing_clock` | 150 ms burst lifetime/white column stand-in; trace control interval. |
| 9 | `audio_position_totals_backend_samples_not_wall_time` | ADR-0011 device-sample probe; rig latency capture. |
| 12 | `input_latency_gate_holds_the_dispatch_budget` | Rig-measured SendInput budget (claim B53). |
| 14 | `life_empty_ends_song_into_result` | Stopped-state watch on game `+0x3970`/`+0x3c` through unattended drain. |
| 16 | `peer_echo_seats_a_gauge_in_playing_paint` | Per-seat exe gauge painter; fallback green fill. |
| 19 | `waiting_dialog_up_routes_rows_and_holds_chrome` | Exe click-owner hit order trace. |
| 20 | `staged_catalog_and_selection_load_the_walked_cover` | Cover parser with install-root archive. |
| 21 | `playing_scene_holds_the_sixty_hertz_tick` | 60 Hz loop policy capture/ADR. |
| 22 | `side_screens_reject_main_flow_origins` | Trace exe side-state openers/state machine. |
| 23 | `side_visit_mounts_staged_scene_art_and_keeps_walk_only_sides` | Same side-state/openers trace. |
| 30 | `password_dialog_commits_join_and_enters_waiting` | Trace exe join-answer state change. |
| 33 | `lifebar_zero_fail_stops_the_song_voice_from_the_playing_seam` | Life-zero trigger OPEN; teardown static. |
| 34 | `give_up_from_playing_stops_the_song_voice` | Trace exe give-up host/wire; teardown static. |
| 50 | `playing_paints_avatar_scene_with_captions_and_tally` | Captions/amber ink shell presentation; capture/ADR. |
| 51 | `playing_without_figure_paints_scene_without_avatar` | Flat backdrop/white TTF shell fallback; capture/ADR. |
| 52 | `playing_syncs_song_line_from_waiting_choice` | Caption positions/TTF shell presentation. |
| 58 | `armed_loading_handoff_anchors_the_audio_clock` | ADR-0011 audio anchor rig probe. |
| 62 | `tutorial_lane_key_through_route_is_judged_and_never_reaches_room_chat` | Owner ruling #1317 deliberate divergence. |
| 64 | `unfinished_chart_stays_playing` | Song-end scan `EV_SONG_END`; map end-event list before changing shell finish. |
| 72 | `playing_overlay_keeps_highway_marks` | Staged-art line comparison; `0xE0E0E0` shell fallback. |
| 73 | `flat_fallback_covers_bare_frames` | ADR-0003 flat fallback. |
| 78 | `empty_art_falls_back_to_flat` | ADR-0003 no-art fallback. |
| 79 | `staged_empty_backdrop_leaves_every_frame_untouched` | Negative empty-control walk; #916. |

### `playing-test-audit-legs.md` (12)

| row | test | next evidence step |
|---:|---|---|
| 19 | `live_judgement_word_inks_the_pinned_centre_with_the_rated_tier_from_boot` | Word rect setter untraced; centre (126,368) capture-pinned. |
| 20 | `live_judgement_word_leaves_note_ink_outside_the_half_size_word` | Same rect/anchor trace. |
| 50 | `live_staged_hit_burst_lands_as_one_body_from_boot` | Trace exe Note_Click control rect; pad-centred anchor shell-side. |
| 52 | `play_skin_decodes_every_lane_when_present` | G6 receptor rest layer. |
| 57 | `playing_shot_paints_session_fed_peer_gauge` | Exe gauge fill painter; shell green bar. |
| 60 | `playing_shot_paints_the_held_long_note_beam` | Hold-span beam/tail sprite consumer; `EV_HELD_CONSUMER` confirms the clipped `FUN_005844a0` segment blit but source sprite in play `+0x134c` still unmatched. |
| 62 | `playing_shot_paints_the_staged_long_note_caption` | Caption plate anchor photo-pinned. |
| 64 | `playing_shot_pins_solo_composition_despite_live_room` | Solo room shot or duo-family recapture. |
| 71 | `tutorial_chart_notes_ink_the_highway_when_due` | N-CHART tutorial cull cadence capture. |
| 73 | `attach_with_no_bank_keeps_silent_play` | Negative not exe-swept; audio open items. |
| 75 | `live_paced_guest_reaches_playing_without_scripted_loading_gate_arming` | 660/300 ms pacing capture-pinned; exe leg durations not derived (`docs/parity/loading-gate.md` four internal legs stay OPEN). |
| 81 | `tick_stays_quiet_outside_playing` | Negative sweep + live-input guard (#916). |

### `playing-test-audit-art.md` (11)

| row | test | next evidence step |
|---|---|---|
| — | `rest_hidden_rows_match_the_matched_capture` | Control visibility word trace + stopped-state watch on BACK3; `ControlList_Playing.txt` rows read locally (`0x1B500002/0F/73`). |
| — | `song_clock_equivalence_replay_stays_inside_the_pinned_windows` | ADR-0011 supersedes; rig latency number. |
| — | `menu_walks_full_session_to_results` | Trace exe state transitions. |
| — | `flow_allows_every_documented_edge` | Trace exe state transitions (only focus-return `0x5a4b90` offset-pinned). |
| — | `flow_rejects_jumps_the_client_never_makes` | Same. |
| — | `splash_ignores_key_release` | `CStateAvi` key handler statics. |
| — | `playing_members_select_by_room_mode` | ControlList entries read locally; trace loader/room-mode selection arms; note-background names are data. |
| — | `note_bg_frame_cut_selects_image_zero` | Stopped-state BACK2 frame word at rest or matched capture; statics pin default 0 and zero-frame skip only. |
| — | `room_mode_loads_leave_unselected_slots_empty` | Same member-selection rule. |
| — | `note_bg_room_load_keeps_only_the_left_strip` | Same BACK2 image-0 paint/cut. |
| — | `playing_backdrops_stage_ahead_of_bound_rects` | Stopped-state BACK3 `0x1B500073` visible/frame word; archive panel list. |

## Code changes

- `crates/o2jam-game/src/lib.rs`: `JamState::bar_progress()` (`progress % 50`),
  `JamGauge::bar_progress()`, `fill_milli()` uses modulo. Tests
  `jam_gauge_cool_and_good_fill_toward_the_first_threshold` updated and
  `jam_gauge_bar_wraps_at_the_exact_threshold` rewritten (was
  `..._grants_only_past_the_threshold`).
- `crates/o2jam-shell/src/playing.rs`: `jam_fill_rows` -> `jam_fill_width`
  (`trunc(width * (progress % 50) / 50.0)`); `paint_jam_bar` fills
  left-to-right horizontally; `paint_jam_gauge` feeds cumulative progress
  and leaves the panel-bottom bar unfilled; `jam_level_progress` returns
  `bar_progress()`. Ring tests assert `catalog_ring_kind`/`type2_mode`/
  `type3_mode`; `hold_tick_count` comment updated (count source settled);
  ring mapping comments updated.
- `crates/o2jam-shell/src/screens/game/mod.rs`: `paint_gauge_fill` clips
  horizontally (left `fill/max` width) instead of bottom-up rows.
- `crates/o2jam-game/src/lane_effect.rs`: added `SkillRing::catalog_ring_kind`,
  `type2_mode`, `type3_mode`; fixed `all()` to shipped catalog row order
  (`Mirror, Random, Hidden, Sudden, Dark, Panic, ReverseDark`);
  `reshuffles_each_measure()` now true only for `Panic` (Random mode 2
  never enters `FUN_00574330`; only mode 3 does); module/enum docs and
  tests corrected; data-gated catalog row check added.
- `crates/o2jam-game/src/rating_sink.rs`: Miss sound docs/comments record
  the dead `+0xb54` arm; no model input added.
- `crates/recomp2jam/src/shots.rs`: VOL and TIME test comments cite the
  traced writers.
- `crates/o2jam-shell/src/playing_controls.rs`: JAM fill arm comment cites
  `ControlList_Playing.txt` and the exe width fill.
- Docs: `docs/parity/coverage/playing.md`, `docs/gameplay.md` ring/storage
  section, the seven slice ledgers, and `docs/parity/playing-test-audit.md`.

## What was not verified

- No rendered capture, no Wine boot, no stopped-state watchpoint, and no
  owned-sink run was performed in this lane. The OPEN rows that need those
  remain OPEN.
- Archive data reads were local-only from the main checkout's installed
  pack (`O2JAM_INSTALL_ROOT=/home/arnim/Projects/recomp2jam/install-root`);
  tests and CIs without the pack skip the data-gated assertions.
- The mode 4/6/5 ReverseDark / Angel-light / Black-fog effect sub-object
  paint is still untraced. The emblem painter `FUN_004e08b0` has no code
  xref and no pointer bytes in the image (`EV_EMBLEM_XREFS`,
  `EV_EMBLEM_PTRS`), so a stopped-state/jump-table trace is still the next
  step.
- Loading pacing (660/300 ms) and the four internal loading leg timings
  were not newly derived; `docs/parity/loading-gate.md` keeps them OPEN.
