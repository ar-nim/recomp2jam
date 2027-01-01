# Playing test audit — highway, pinned image state, avatar scene

Slice: `o2jam-shell::playing` test modules `highway_tests`,
`pinned_image_state_tests`, `avatar_scene_tests` (59 tests).
Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
VA = file offset + `0x400000`. All evidence IDs below are fresh reads for
this audit (REA Ghidra 12.2, workflow 7.2.0); archive values were also
checked directly in the local-only `Playing1.opi` bodies.

Verdict counts: CONFIRMED 39, FIXED CODE 2, OPEN DEVIATION 18.

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `highway_tests::native_lanes_match_exe_table_row_for_normal_seven_key` | table VA `0x680038`/file `0x280038`, `FUN_0056f6a0`, `FUN_0056f900`; `ev_85201694ecf569a84f9c3d29375ab66ef2ab279ea585001e11d1b62e512f061f`, `ev_6d164c330a267d3feb70d014a0950b84a39dde0e3a9e5eb1295fe2e434245fa4` | CONFIRMED | Kept; comment moved to fresh ev IDs and named the row pick/copy and staged art widths. |
| `highway_tests::scaled_columns_keep_uneven_staged_widths` | lane table `0x680038` row 1 + `Note_Image.ojs` slot 47 widths; `ev_85201694…`, `ev_6d164c33…` | CONFIRMED | Kept; added seam comment (pure native scaler, exe renders 800x600 only) and ev IDs. |
| `highway_tests::note_box_matches_staged_head_extent` | `FUN_0056eca0`/`FUN_0056b730`; `ev_6d164c33…`; table `ev_85201694…` | CONFIRMED | Kept; comment names staged head dims and bottom clip. |
| `highway_tests::receptor_pad_matches_press_down_height` | `KeydownImage.ojs` slot 33 record 3 (32x46, anchor 83,487) checked in archive; lane origin table `ev_85201694…`; press staging `FUN_004e7850` case 10 | CONFIRMED | Kept; comment refreshed to fresh ev IDs and seam (procedural pad fallback; live uses staged press art). |
| `highway_tests::jam_and_peer_boxes_match_staged_shells` | Jam rects from archive slots 464/465/31; peer gauge origin: exe `FUN_004da630`/`FUN_004e07b0` per seat + `Avatar_Info.bnd` record 4, `ev_21387039a4ac83d46b39927b7fe48719a1c6d1de43df5e1ad761bbdf79265289` | OPEN DEVIATION | Jam boxes confirmed; top-right peer stacking is shell-only, exe places gauges per seat. Comment marks OPEN and next step. |
| `highway_tests::due_note_sits_on_line_and_future_note_tops_out` | legacy `DEFAULT_LOOKAHEAD_MS`; exe tick scan `FUN_0056e170`/`FUN_00577920`, `ev_6d164c33…` | CONFIRMED | Kept; comment states seam (no-speed fallback) and names tick-space guards. |
| `highway_tests::old_and_distant_notes_stay_hidden` | same scan/window `FUN_00577920`, `ev_6d164c33…`, `ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89` | CONFIRMED | Kept; seam comment added. |
| `highway_tests::paint_draws_line_and_note_pixels` | exe always blits staged sprite, no colour (`FUN_0056eca0`), `ev_6d164c33…` | CONFIRMED | Kept; seam comment (no-archive fallback ink) added. |
| `highway_tests::empty_view_paints_highway_without_notes` | `FUN_0056eca0` blit only, `ev_6d164c33…` | CONFIRMED | Kept; seam comment added. |
| `highway_tests::staged_backdrop_paint_skips_the_fallback_judgement_line` | `FUN_0056eca0`/`FUN_0056eea0` (no procedural line), `ev_6d164c33…` | CONFIRMED | Kept; comment now states seam and live chain with fresh ev IDs. |
| `highway_tests::hold_tail_scrolls_down_the_highway_as_a_note` | `FUN_0056e170` case 6 blits body then head helper for both end records, `ev_6d164c33…` | CONFIRMED | Kept; added exe tail-blit citation and synthetic seam note. |
| `highway_tests::exe_speed_table_pins_setter_floats_rates_and_windows` | `FUN_00570a70` assembly `ev_dcf087045889537afadd16c914a1a616a9f9a03e0bd869a2d1719c58b9ca6530`; jump table `ev_951bac5ec26d90c6a1587a488409058e084605f92732f3f2c1f92133db1fc50a`; float constants `ev_034d48963fd75170c3e191766f9bbde7bba1000483845aa27752060a540fd7ac`, `ev_ac4248c65f98d2a38128387eb718d6d32881d34f389c2944afb71d74e82b4d70`; double 2.0 `ev_186e3bd2929175594eefa44ba63f29cdd5c85daf36f73d5ca1c4337f922f5737`; attach `FUN_005702b0` `ev_4b65c383…` | OPEN DEVIATION | Codes 0..10 + XR scalar/window confirmed; code-11 per-lane random arm is approximated as scalar rate 2. Comment states OPEN + next step; no exe parity claim for XR lanes. |
| `highway_tests::x35_scroll_places_note_by_the_exe_tick_formula` | tempo `FUN_00571d60` `ev_56b2d5398cebd0a75464fd85ee0fdbb7ddebb31cbe51ffa0b9d79556d3dcebc2`; setter/rate/window `ev_dcf087…`/`ev_4b65c383…`; dispatcher `FUN_0056e170` `ev_6d164c33…` | CONFIRMED | Kept; added fresh ev IDs and live chain. |
| `highway_tests::paired_per_lane_y_walk_matches_the_exe_rate_table` | dispatcher cases 5/8 `ev_6d164c33…`; helpers `ev_21468a8798234b67be7b43532ada6e1b7befdd6239fd4cd8e62c88cb4b4f5f6e`; scan `ev_4b65c383…`; `FUN_00578110` `ev_03a21406ea510fb5345d5d68d5d6a551c4d6d81cbeb46c3aea42407ba12082b5` | CONFIRMED | Kept; comment updated with fresh ev IDs and notes code-11 block is a formula seam. |
| `highway_tests::mode_band_gate_culls_heads_outside_the_band` | `FUN_0056eca0` gate `+0x17d4`/mode `+300` bands 0xf0, 0xcc..=0x113, `ev_6d164c33…` | CONFIRMED | Kept; comment names gate and bands + live chain. |
| `highway_tests::ln_tick_cursor_gates_bonus_ticks_through_advance` | `FUN_00578110` assembly `ev_03a21406…`; `+0x9f8` writers/clear `ev_efe07e5be3604a7daee896d4b11de6f3e6b8ed72c454a9b91c6892a11255dfc4`; `+0x9c0/+0x9dc` `ev_41a2d9346da9ef54eb767b6b80d0d184a685801935ac91731df03a23ba9e84d3` | CONFIRMED | Kept; comment cites the stepper conditions and writers. |
| `highway_tests::exe_scroll_culls_notes_beyond_the_speed_window` | window attach `ev_4b65c383…`; scan `FUN_00577920` `ev_6d164c33…` | CONFIRMED | Kept; comment adds fresh ev IDs and live chain. |
| `highway_tests::armed_hold_keeps_the_pressed_key_down_past_the_burst` | `+0x9f8` writes at `0x57617b`/`0x576d78`/`0x57726b`, reset clear `FUN_0058eaa0`, read `0x578194`; `ev_efe07e5b…` | CONFIRMED | Kept; comment cites flag lifetime and seam (synthetic press sprite). |
| `highway_tests::combo_digits_ink_at_the_pinned_layout_box` | writer `FUN_0049f620` `ev_af5cecf09c9c0f9eb0eac3ba745d0c5a429102dcfd0f4fbc10444fd6b7c09310`; layout `FUN_00528e20` assembly `ev_406efe49bdd4318c15729c9e2f56f55eb061267bde49c06576c7502823dcbebf` (box 0x59,0x3c,0xd5,0xd2; clear offsets -0x5a/-0x3c) | CONFIRMED | Kept; comment cites fresh evs; notes OPEN sub-arm for per-glyph anchors (synthetic anchor-0 frames). |
| `highway_tests::hold_tick_count_paints_under_the_caption_plate` | visibility `FUN_004e21c0` `ev_438c53c3cfa8e3c1d8c998b57116eb4484094481e0da9ca6b5970bdf92ac7393`; photo origin/gap `NATIVE_LONG_COMBO_DIGITS`/`LONG_COMBO_DIGIT_GAP` | OPEN DEVIATION | Comment states OPEN (photo-pinned digit box/gap and untied count source) + next step; no exe pixel claim. |
| `highway_tests::skinned_note_head_replaces_the_lane_core` | `FUN_0056eca0` blit lane sprite, `ev_6d164c33…` | CONFIRMED | Kept; seam comment added. |
| `highway_tests::receptor_rest_shows_tutorial_frame` | production `from_archive` does not stage tutorial stems (see `from_archive_binds_all_seven_lanes`); `FUN_004e7850`/`FUN_004e7420` stage keydown/tutorial art | CONFIRMED | Kept; seam comment added (synthetic receptor skin API only). |
| `highway_tests::sudden_curtain_hides_skinned_notes` | shell `LaneCurtain::Sudden` spans; exe dispatcher `FUN_0056e170` `ev_6d164c33…` | CONFIRMED | Kept; seam comment added. |
| `highway_tests::clear_skin_restores_the_lane_core` | `FUN_0056eca0` blit only, `ev_6d164c33…` | CONFIRMED | Kept; seam comment added. |
| `highway_tests::lane_note_ink_table_matches_the_shipped_lane_art` | `Note_Image.ojs` slot 47 lane families; `FUN_0056eca0` no-colour blit `ev_6d164c33…` | CONFIRMED | Kept; comment says literals are shell fallback stand-ins, archive family order confirmed. |
| `highway_tests::seven_lane_notes_paint_their_own_lane_ink` | same `FUN_0056eca0` no-colour blit, `ev_6d164c33…` | CONFIRMED | Kept; refreshed seam comment and fresh ev ID. |
| `pinned_image_state_tests::image_copy_path_distinguishes_the_two_pinned_kinds` | `FUN_00417770` assembly `ev_c18dd63832e805e153ba0d7d74e5e0adf6c73d2303c0bb9fec06c39617fba88f`; `FUN_00416100`/`FUN_00416250` `ev_af5cecf0…` | CONFIRMED | Kept; comment moved above `#[test]`, ev IDs added, seam stated. |
| `pinned_image_state_tests::image_mode_switch_promotes_mode_one_before_the_mode_one_face` | `FUN_00430130` `ev_4e1525de631de6cdeb563f3b67eefc176bc9e26940401731dc80873e894c8a8c` | CONFIRMED | Kept; comment moved above `#[test]`, ev ID added. |
| `pinned_image_state_tests::staged_art_requires_both_the_enable_word_and_a_figure` | `FUN_0042f560` `ev_af5cecf0…`; paint gate `FUN_0042f040` `ev_3e8395933df2ff27f3abcff0f9da0c32eec27ae148a7db9581878edaa69b6619` | CONFIRMED | Kept; comment moved above `#[test]`, ev IDs added, proxy note. |
| `pinned_image_state_tests::restart_sentinel_primes_only_modes_five_through_seven` | `FUN_0042f7c0` `ev_af5cecf0…` | CONFIRMED | Kept; comment moved above `#[test]`, ev ID added. |
| `pinned_image_state_tests::rest_frame_uses_the_frame_count_for_an_all_ones_request` | `FUN_0042f910` assembly `ev_3831b2fbc8c3edaafb772798e5f582edf6340aae8e275fbd65f01f3b5133b164`; caller `PUSH -1` `ev_925ee91fc6762784bbc6c3dbab37396d9373b6f5c766cfd6468b0b77dd4ad3c6` | FIXED CODE | Exe compares 32-bit argument to `-1`; changed `rest_frame` to take `i32` sentinel `-1`, test asserts `rest_frame(-1, 8)`. |
| `pinned_image_state_tests::frame_clock_never_paints_past_the_staged_frames` | getter `FUN_0042f990` `ev_af5cecf0…`; clamp `FUN_0042f870` `ev_3e839593…` | CONFIRMED | Kept; comment corrected (getter raw; setter clamps) and moved above `#[test]`. |
| `pinned_image_state_tests::manual_frame_steps_clamp_instead_of_wrapping` → renamed `manual_frame_steps_wrap_at_the_range_edges` | `FUN_0042f9b0` assembly `ev_2c146ac88c25bd7422f3eeea167189aa349763477f3140d53537752489fa7b1b` | FIXED CODE | Exe unsigned ranges: overflow > count wraps to rest; < rest reports count; fixed `clamped_frame_step`, rewrote expectations and renamed test/comment. |
| `pinned_image_state_tests::label_measurement_uses_the_full_text_for_a_zero_length_request` | `FUN_0048c970` `ev_af5cecf0…` (0 -> strlen; positive byte span via `GetTextExtentPoint32A`) | CONFIRMED | Kept; corrected live chain names and comment above `#[test]`. |
| `pinned_image_state_tests::long_label_shrinks_to_the_measured_cell_width` | exe trim loop `FUN_004a0660` thresholds 0x9b/0x95, `ev_af5cecf0…` | OPEN DEVIATION | No live caller; shell generic cell fit vs exe fixed two-threshold trim. Comment states OPEN + next step (#916). |
| `avatar_scene_tests::player_line_formats_level_and_name` | `FUN_004e01d0` `Lv.%d` (format VA `0x64ad88`), `FUN_004e0350` nickname; `ev_4e1525de…`, `ev_f55f22782d3ad9e030ea4d3b44536ca1ad65d535f2c5b528939b8d9334bce672` | CONFIRMED | Kept; seam comment added (exe paints adjacent level/nickname controls; string content matches). |
| `avatar_scene_tests::song_line_shows_speed_and_title` | speed strings `0x64b2c4..` `ev_eead1c2b41eae8411440139a4cfc8829108932c0da74f770d590dd2a2e84215b`; writers `FUN_004e9b70`/`FUN_004ef920` `ev_e0726a0d…`; setup `ev_e2b6a1843303e62bbb8fbd0e364cd1b28fba3aaafcdb75f925d9648a980b9972` | CONFIRMED | Kept; seam comment added with fresh ev IDs. |
| `avatar_scene_tests::volume_line_formats_readout` | exe volume control writer `FUN_004e9b70`/`FUN_004ef920` formats `%d％` (0x64b308), raw/2.55 (0x644890); `ev_eead1c2b…`, `ev_eaaaa9f2…`, `ev_52228ec5…`, `ev_e0726a0d…` | OPEN DEVIATION | Shell `VOL <n>` is photo-derived; exe control text is `N％` from raw/2.55. Comment states OPEN + next step; no parity claim. |
| `avatar_scene_tests::speed_label_covers_known_and_unknown_codes` | strings `0x64b2c4..0x64b300` `ev_eead1c2b…`; switch `FUN_004e9b70`/`FUN_004ef920` `ev_e0726a0d…` | CONFIRMED | Kept; comment pins codes 0..11 statically and marks unknown-code arm shell-only seam. |
| `avatar_scene_tests::tier_lines_feed_the_grid_order` | strip table VA `0x67e120` row 0 bytes `ev_f977e0fe540a3071e46596e6801522108879633f1faa9659f2b17e9789d9e240` | CONFIRMED | Kept; comment pins row-major origins (COOL/GOOD left, BAD/MISS right) and fallback seam. |
| `avatar_scene_tests::layout_scales_proportionally` | seat Map_Avatar rect0 via `FUN_004da630` `ev_4e1525de…`; level/life exe rects from Avatar_Info records 0/4 via `FUN_004e01d0`/`FUN_004e07b0` `ev_21387039…` | OPEN DEVIATION | Seat static; (399,195)/(400,215) photo-pinned vs exe (393,198)/(392,216). Comment states OPEN + next step. |
| `avatar_scene_tests::figure_paints_at_stored_origin_plus_anchor_in_the_avatar_seat` | `FUN_0052b9b0` assembly `ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef`; anchor `FUN_0041df80` `ev_0d5a9fa93ed83862b65e9d6e1f0afd283b7a65475ce2b86dee14f52564b5cdbb`; seat `ev_4e1525de…` | CONFIRMED | Kept; comment updated with fresh ev IDs and exact live chain. |
| `avatar_scene_tests::seat_plate_and_life_gauge_paint_above_the_figure_head` | `FUN_004e01d0`/`FUN_004e07b0` + Avatar_Info records 0/4; LifeGauge archive frames 0x7d80/0x7ec2; `ev_21387039…`, `ev_4e1525de…` | OPEN DEVIATION | Photo offsets/colors vs exe record positions/frame colors. Comment states OPEN + next step. |
| `avatar_scene_tests::tally_strip_paints_the_measured_grid` | bound rects (State_Playing.bnd) loader `FUN_00548450` `ev_1c6bdce33f724aa4b6c1f3ecc7beea4ad1113b0fbc39a77687cad50ccf6c471e`; strip table `ev_f977e0fe…`; photo count grid/colors shell | OPEN DEVIATION | Mixed: bound rects static, count grid/colors photo-pinned. Comment marks OPEN + next step. |
| `avatar_scene_tests::fallback_fields_equal_the_parsed_playing_bind_rects` | `State_Playing.bnd` 17 rects (archive verified); loader `FUN_00548450` `ev_1c6bdce3…` | CONFIRMED | Kept; added loader ev ID and seam comment. |
| `avatar_scene_tests::staged_bounds_win_and_zero_area_keeps_the_fallback` | `FUN_00548450` `ev_1c6bdce3…`; owner rule f38f3 | CONFIRMED | Kept; seam comment added. |
| `avatar_scene_tests::staged_layout_matches_the_parsed_bind_origins_except_capture_pins` | capture pins `HUD_TIME_BAR_OFFSET` +4 and `HUD_TALLY_COUNTS_NATIVE` | OPEN DEVIATION | Comment states OPEN (capture-pinned TIME offset + count grid) + next step. |
| `avatar_scene_tests::scene_paints_no_captions_over_the_stage_deck` | photo/reference negative; bound text controls exist in `State_Playing.bnd` | OPEN DEVIATION | Existing OPEN kept; comment moved above `#[test]` with #916 next step. |
| `avatar_scene_tests::level_line_paints_over_scrim` | level origin photo-pinned vs `FUN_004e01d0` `ev_4e1525de…`; scrim shell-only | OPEN DEVIATION | Comment states OPEN + next step; test scrim literal replaces production constant. |
| `avatar_scene_tests::missing_captions_paint_nothing` | shell empty-scene paint vs bound text controls; no static trace | OPEN DEVIATION | Existing OPEN kept; comment moved above `#[test]` with #916 next step. |
| `avatar_scene_tests::life_bar_paints_full_fill` | `FUN_004e07b0` Avatar_Info record4 (392,216) `ev_21387039…`; archive LifeGauge frames 0x7d80=(255,99,0), 0x7ec2=(255,181,16) | OPEN DEVIATION | Exe two solid frames vs shell procedural photo fill (400,215)/(255,180,16). Comment states OPEN + next step; expected constant made literal. |
| `avatar_scene_tests::life_bar_fill_tracks_live_life` | Easy Miss -50 `FUN_00570f90` `ev_cc7cc73d…` + `FUN_00570510` `ev_9b04a523…`; LifeGauge frames archive / `ev_21387039…` | OPEN DEVIATION | Delta confirmed; partial-row fill/photo geometry untraced. Comment states OPEN + next step; empty literal. |
| `avatar_scene_tests::dead_gate_freezes_live_scoring_after_the_bar_empties` | life switch deltas `ev_cc7cc73d…`; scorer assembly dead gate `ev_9b04a5239c82e303b7b667fb4dd9ec03eda97648b870cbe3d3924d18fd7adaf5`; adder `FUN_00540a80` | CONFIRMED | Kept; added fresh ev IDs and live scorer chain. |
| `avatar_scene_tests::dead_life_bar_freezes_at_the_empty_shell` | dead gate `ev_9b04a523…`/`ev_cc7cc73d…`; empty shell photo/procedural vs `FUN_004e07b0` `ev_21387039…` | OPEN DEVIATION | Gate confirmed; empty-shell color/position untraced. Comment states OPEN + next step; literal expected. |
| `avatar_scene_tests::figure_paints_at_the_stored_seat_origin` | `FUN_0052b9b0` `ev_d2a89758…`; `FUN_0041df80` `ev_0d5a9fa9…`; seat `ev_4e1525de…` | CONFIRMED | Kept; comment refreshed with fresh ev IDs and live chain. |
| `avatar_scene_tests::deck_shadow_paints_at_the_exe_rect_under_the_figure` | Avatar_Info record3 + Map_Avatar rect0; `FUN_004e00d0`/`FUN_00430130(3)`/`FUN_00421690` `ev_4e1525de…`; `FUN_0052b9b0` `ev_d2a89758…`; `FUN_0041df80` `ev_0d5a9fa9…` | CONFIRMED | Kept; comment updated with fresh ev IDs, archive rect, mask and live chain. |
| `avatar_scene_tests::missing_figure_paints_art_without_avatar` | absent-part no-blit matches exe walk; level origin photo-pinned vs `FUN_004e01d0` `ev_4e1525de…` | OPEN DEVIATION | No-figure arm matches; asserted caption origin photo-pinned. Comment states OPEN + next step. |
| `avatar_scene_tests::time_bar_fills_with_song_progress` | exe TimeBar `FUN_005709c0` `ev_af5cecf0…`; `FUN_004e9b70`/`FUN_004ef920` `ev_438c53c3…`; archive `Normal_TimeBar.ojs` (489,556) 254x10 | OPEN DEVIATION | Shell 2-color procedural fill + shell song_end denominator untraced. Comment states OPEN + next step. |
| `avatar_scene_tests::live_play_routes_score_and_clock_to_scene` | `song_end_ms` shell +1500 outro; photo count grid `TALLY_COUNT_GRID` vs strip table `ev_f977e0fe…` | OPEN DEVIATION | Routing seam; 1500 ms outro and photo count origin not exe-static. Comment states OPEN + next step. |

## OPEN deviations and next evidence steps

1. **Peer gauge placement** (`jam_and_peer_boxes_match_staged_shells`): shell
   stacks 46x8 gauges top-right from (754,0); exe seat chrome threads each
   seat's `Avatar_Info.bnd` record 4 through `FUN_004e07b0`. Next: trace the
   peer/team gauge path (seat builder + team painter) and pin its rects.
2. **XR speed lane rates** (`exe_speed_table_pins_setter_floats_rates_and_windows`):
   statically the per-lane random arm draws {1.0,1.5,2.0,2.5,3.0} per lane and
   leaves scalar `+0xc` = 1.0; shell stages scalar rate 2 every lane. Next:
   port the per-lane PRNG draw or stage the approximation with a capture.
3. **Long-note combo digit box and count source**
   (`hold_tick_count_paints_under_the_caption_plate`): origin/gap are
   photo-measured and the count word source is not tied to the exe `+0x215A`
   snapshot. Next: stopped-state read or glyph-table trace for the digit row
   and snapshot word.
4. **Long-label shortening** (`long_label_shrinks_to_the_measured_cell_width`):
   no live caller; exe `FUN_004a0660` trims with fixed 0x9b/0x95 thresholds,
   not a generic cell. Next: trace any Playing caption overflow/trim rule.
5. **Volume readout format** (`volume_line_formats_readout`): exe control text
   is `%d％` from raw volume/2.55 with baked `VOL` art; shell paints `VOL <n>`.
   Next: settle the shell volume unit/format against the exe control + panel.
6. **Photo caption/life offsets and colors** (`layout_scales_proportionally`,
   `seat_plate_and_life_gauge_paint_above_the_figure_head`,
   `level_line_paints_over_scrim`, `tally_strip_paints_the_measured_grid`,
   `missing_figure_paints_art_without_avatar`): photo offsets differ from the
   exe `Avatar_Info.bnd` record 0/4 + seat origin; scrim/colors are shell
   stand-ins. Next: trace text-control inner render offsets and the LifeGauge
   frame/rect updater; recompute the photo scale.
7. **Life bar fill model** (`life_bar_paints_full_fill`,
   `life_bar_fill_tracks_live_life`, `dead_life_bar_freezes_at_the_empty_shell`):
   exe `LIFEGAUGE1` is two solid 46x8 frames (0x7d80, 0x7ec2) at record 4
   (392,216); shell paints a procedural row fill at photo (400,215) with
   (255,180,16). Next: find the state `+0x134` frame/rect updater or take a
   stopped-state read at life 1000/950/0.
8. **Capture-pinned layout pins** (`staged_layout_matches_the_parsed_bind_origins_except_capture_pins`):
   TIME +4 px and `HUD_TALLY_COUNTS_NATIVE` vs `State_Playing.bnd`/strip table.
   Next: trace exe control position for TimeBar/counts and reconcile with the
   frame scaling.
9. **Negative caption arms** (`scene_paints_no_captions_over_the_stage_deck`,
   `missing_captions_paint_nothing`): unverified negative paint assertions.
   Next: statics pin + live-input guard, re-pin per #916.
10. **TIME bar and song-end clock** (`time_bar_fills_with_song_progress`,
   `live_play_routes_score_and_clock_to_scene`): exe TimeBar resizes art from
    `FUN_005709c0` percentage; shell uses a 2-color fill and `last+1500` outro.
    Next: trace the exe denominator/result timeout and settle the fill paint.
