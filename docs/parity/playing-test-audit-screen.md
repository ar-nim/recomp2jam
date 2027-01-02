# Playing screen/paint test audit

Scope: `crates/o2jam-shell/src/screens/game/mod.rs` (65 tests: the 63 listed
Playing-screen tests plus the two direct `walk_to_playing` negatives) and
`crates/o2jam-shell/src/screens/paint.rs` (14 Playing paint tests).

Method: static-first (`docs/parity-method.md`). Every row was re-derived from
fresh REA reads of `OTwo.exe` 7.55, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). Existing docs and comments were not
used as the oracle. Fresh evidence batches used here:

- `ev_d5ca3c49d2bb2ddae8c8d38e9eff8e4527bac0cbbd8e7cff691e768f91233440`:
  `FUN_00575d70`/`FUN_00575fa0`/`FUN_00576540`/`FUN_00570510`/`FUN_00570f90`/`FUN_00571060`/`FUN_0056eca0`/`FUN_0056b730`/`FUN_0056e170`/`FUN_0056e372`.
- `ev_d850d55bf2e3736cb9678c39eace0c17639367877ae5ca2ef1f7ad99e4728f73`:
  `FUN_004c2cf0`/`FUN_004c2b20`/`FUN_004c28e0`/`FUN_004c22c0`/`FUN_004c3b40`/`FUN_004c4dd0`.
- `ev_25bb6557b76be899e16313c0e15b8f8856eef2a61fc92ea81220aee9021d3ef5`:
  `FUN_00477990`/`FUN_004ead50`/`FUN_0043ab00`/`FUN_0056f900`/`FUN_00495110`/`FUN_00493a50`.
- `ev_9bb41d1e684adaa5e7cbcd6c7acf7704d994cf8f261edee88b124c9821d0d241`:
  `FUN_00551b20`/`FUN_0054cd20`/`FUN_0054ccd0`/`FUN_005703f0`.
- `ev_322134d28c57ff1307a4e73cd46e626790b1bf5f22de73268e564dccb6946fec`:
  `FUN_004e7850`/`FUN_004dc750`/`FUN_004ed650`/`FUN_004ef920`/`FUN_004da630`/`FUN_004e0350`.
- `ev_4b1cdf6e378e9cba10098bd8e48c7b97677a8e0518a333961b59a60763a6fab1`:
  `FUN_004c0690`/`FUN_004f19e0`/`FUN_00430130`/`FUN_0042f870`/`FUN_0042ee70`/`FUN_00424170`.
- `ev_81556726dc5e912aff0ca57f99caac28b786de1c4c968253066de68d728a389d`:
  `FUN_004dcab0`/`FUN_004c38a0`/`FUN_004e00d0`/`FUN_0052b9b0`/`FUN_0041df80`/`FUN_0053fd30`/`FUN_00540110`.
- `ev_42b5c469d26f4b76e47d646a285c64639ba8af8919b492dcd8014f7faebdc56f`:
  `FUN_00570a70`/`FUN_0048c570`/`FUN_0042f400`/`FUN_0042f4f0`/`FUN_0042f5a0`/`FUN_0042fcd0`/`FUN_0050a820`.
- `ev_2ea43fd24fd33ea9ab9fb396842e9297d54e5feea895cf22bc8e4826bf55e3bd`:
  `FUN_00456ed0`/`FUN_00456ee0`/`FUN_00433840`/`FUN_004b81e0`/`FUN_0042f040`/`FUN_0055fa20`.
- `ev_a73f86e8f29e4fca1060b1c409d1151ae962fd29ec7b9c5d357f8e00a07b6316`:
  `FUN_00577630`/`FUN_004ea8b0`/`FUN_004eb0e0`/`FUN_005763d0`/`FUN_004b3a70`/`FUN_004c1b90`.
- `ev_439290feff83d888f73620a129691163c9b64755bbcf0500631e1511968bc86d`:
  `FUN_004d9070`/`FUN_0048a190`/`FUN_005a4b90`/`FUN_0056f900`/`FUN_00470e70`.
- `ev_95f5804b1fa8d8549ddfc250ab86afa661f5c0d58e3ddfc6cde0a20c0c35c17e`:
  `FUN_00570f90`/`FUN_00570a50`/`FUN_005702b0`/`FUN_0055fa20`.
- `ev_5c5adbd9996927a056f8c5d71c965853b41886f041754dc07bccddc88189582c`
  (`FUN_004ef920` assembly) + `ev_23a9afc3e16b3a970fbbb63b9421a6924b175da3803e58cda6f3ea340b2c0ac8`
  (`0x64b310` double 5.0).
- `ev_85201694ecf569a84f9c3d29375ab66ef2ab279ea585001e11d1b62e512f061f`
  (`0x680038` lane x rows, 112 bytes) + `ev_46a390e5fe5328dd5180a39a6a73a4d4cef827ad6cfa7147a09e8bd85cc140da`.
- `ev_170cabe344ef5db1a9508993f5d8955e813274435f571231423de583254f536e`
  (`FUN_00575d70` assembly: elapsed ms passed to `FUN_005763d0`) +
  `ev_0f7f237e26c9266fd279acd8e6101cd55827a399dddfc09af6c08efa56b0391d`
  (caller `FUN_00571060`).
- `ev_9bbb45c50f0e18d9a60904335e9b667fe64d72186fb01ed037cb1b80d3745a57`
  (`FUN_005718b0` validator, `FUN_004e57d0` refusal sheet).
- `ev_333ea3d673fa6866d7cc757210dc7f029af41c1b60c8ed609d2bc613e1a85114`
  (instruction `0x49515c`: difficulty byte init 0).
- `ev_e37179015777daa023f031001ef2ddcfeb82c473eb7eeb9242f948b69135839d`
  (`FUN_004c3120`/`FUN_004c56a0`/`FUN_004c3b40`/`FUN_004c1b90`).
- `ev_011a297b5a25935c81fab411bef50a54fadf82f4a32c1196bcb837cd88376fea`
  (`FUN_00525220`/`FUN_00493a50`).

| # | test | exe site + evidence ids | verdict | change note |
|---:|---|---|---|---|
| 1 | `loaded_chart_scales_notes_down_the_highway` | `FUN_0056e170` cases 5/8 (`ev_d5ca3c49…`), lane x `0x680038` row 1 (`ev_85201694…`) | OPEN DEVIATION | 70x60 scale and 2000 ms lookahead are shell fallback; comment added with next step |
| 2 | `strikes_play_banked_samples` | `FUN_005703f0` file `0x1703f0` (`ev_9bb41d1e…`) | CONFIRMED | Comment added; seam note says backend dispatch is pinned by the gain guard |
| 3 | `result_screen_ignores_the_worn_figure_per_the_exe_convention` | `FUN_004c3b40` constant slot pick (`ev_d850d55b…`, `ev_e3717901…`) | CONFIRMED | Comment added with constant-slot rule and flat-fallback note |
| 4 | `menu_walks_lobbies_to_playing` | `FUN_00477990` state mounts (`ev_25bb6557…`), `FUN_005718b0` (`ev_9bbb45c5…`) | CONFIRMED | Comment added with live chain and seam reason |
| 5 | `playing_song_position_advances_at_wall_rate_with_no_audio_staged` | `FUN_00575d70` `timeGetTime`, caller `FUN_00571060` (`ev_d5ca3c49…`, `ev_0f7f237e…`) | CONFIRMED | Fresh ev ids added |
| 6 | `lane_judgement_reads_the_same_playing_clock_as_the_highway_paint` | `FUN_00576540` windows + `FUN_00575d70` clock (`ev_d5ca3c49…`) | CONFIRMED | Comment added |
| 7 | `judged_lane_effect_appears_then_expires_on_the_playing_clock` | `FUN_004e7850` lane `Note_Click` staging (`ev_322134d2…`) | OPEN DEVIATION | 150 ms burst lifetime and white column are shell stand-ins; comment marks OPEN with next step |
| 8 | `empty_lane_paints_no_hit_effect_while_its_neighbour_flashes` | `FUN_004e7850` lane-coded burst (`ev_322134d2…`) | CONFIRMED | Comment added; note probe ink is unstaged fallback |
| 9 | `audio_position_totals_backend_samples_not_wall_time` | wall clock `FUN_00575d70` (`ev_d5ca3c49…`) | OPEN DEVIATION | ADR-0011 device-sample probe; comment added with rig next step |
| 10 | `live_lane_key_rates_on_the_playing_wall_clock` | `FUN_00575d70`/`FUN_00576540` (`ev_d5ca3c49…`) | CONFIRMED | Comment added with live chain |
| 11 | `live_lane_key_up_judges_hold_tail_through_production` | `FUN_00576540` key-up `+0x864` branch (`ev_d5ca3c49…`) | CONFIRMED | Comment added with live chain |
| 12 | `input_latency_gate_holds_the_dispatch_budget` | `FUN_00576540` windows (`ev_d5ca3c49…`); budget is rig-measured | OPEN DEVIATION | Comment marks the budget OPEN (claim B53) with SendInput next step |
| 13 | `chart_end_moves_to_result_with_score` | `FUN_00577630` code 10; `FUN_004ea8b0`; `FUN_004eb0e0` (`ev_a73f86e8…`) | CONFIRMED | Comment added; non-native digit gate noted as shell presentational seam |
| 14 | `life_empty_ends_song_into_result` | `FUN_00570510` zero-life freeze (`ev_d5ca3c49…`) | OPEN DEVIATION | Dead gate static, life-zero Result transition OPEN; comment added with stopped-state next step |
| 15 | `playing_slot_chrome_follows_live_4015_seat_echo` | `FUN_004da630`, `FUN_004e0350`, `FUN_0055fa20` (`ev_322134d2…`, `ev_81556726…`) | CONFIRMED | Fresh ev ids added |
| 16 | `peer_echo_seats_a_gauge_in_playing_paint` | `FUN_0055fa20` echo (`ev_2ea43fd2…`); `FUN_004e07b0` places the `Avatar_Info_LifeGauge.ojs` gauge at seat origin + record 4 with mode 2/frame 1 (`ev_7944e7ab6f73b911149c59a1333ee7249d2056bd8b5ee553fd71896c3766718d`, `ev_f76d06b2a413af8790a34ac0f7a892aceb889030c78b958f2bf9eb42f5d8c00c`); life fill writer unlocated | OPEN DEVIATION | Comment marks green fill/rect shell fallback and names next step: stopped-state watch on the gauge view `+0x164/+0x148` across a 4015 life change, then stage the gauge art. |
| 17 | `bp_edge_gauge_masks_to_the_pill_fill` | `FUN_004ef920` assembly; `0x64b310` = 5.0; creator `FUN_004ed650` (`ev_5c5adbd9…`, `ev_23a9afc3…`, `ev_322134d2…`) | CONFIRMED | Comment added; data-gated skip noted |
| 18 | `messenger_lamp_alert_fades_and_the_messenger_button_resets_it` | `FUN_004c0690`, `FUN_004b81e0` (`ev_2ea43fd2…`), `FUN_0042f400` (`ev_42b5c469…`) | CONFIRMED | Comment added; on-edge pulse named seam, reset on live press |
| 19 | `waiting_dialog_up_routes_rows_and_holds_chrome` | Waiting state id `FUN_00477990` (`ev_25bb6557…`); hit order capture-derived | OPEN DEVIATION | Comment marks capture-derived click priority and next step |
| 20 | `staged_catalog_and_selection_load_the_walked_cover` | `FUN_005718b0` table check (`ev_9bbb45c5…`); cover parser not re-derived | OPEN DEVIATION | Comment notes archive absent and next step with install-root |
| 21 | `playing_scene_holds_the_sixty_hertz_tick` | `FUN_00575d70` wall clock (`ev_d5ca3c49…`); 60 Hz loop is shell | OPEN DEVIATION | Comment marks 60 Hz loop policy OPEN with capture/ADR next step |
| 22 | `side_screens_reject_main_flow_origins` | `FUN_00477990` state ids (`ev_25bb6557…`) | OPEN DEVIATION | Comment marks shell state-machine guard and next step |
| 23 | `side_visit_mounts_staged_scene_art_and_keeps_walk_only_sides` | `FUN_00477990` state ids (`ev_25bb6557…`) | OPEN DEVIATION | Comment marks side art mount shell contract and next step |
| 24 | `longnote_mode_snapshots_at_playing_entry` | `FUN_0043ab00` SAVE triplet, `FUN_0056f900` setup read (`ev_25bb6557…`) | CONFIRMED | Comment added with live chain |
| 25 | `running_song_keeps_the_longnote_mode_from_the_options_tab` | `FUN_0056e170` case 6 `+0x17d8==1`; SAVE/setup (`ev_d5ca3c49…`, `ev_25bb6557…`) | CONFIRMED | Fresh ev ids added |
| 26 | `key_strikes_play_at_the_game_effect_gain` | `FUN_00551b20` dB formula + slot split (`ev_9bb41d1e…`) | CONFIRMED | Comment added with live chain |
| 27 | `song_cues_route_gain_by_played_slot_not_by_pump` | `FUN_00551b20` slot split; `FUN_0056e170` case 2 tail gate (`ev_9bb41d1e…`, `ev_d5ca3c49…`) | CONFIRMED | Comment added |
| 28 | `high_bank_decoded_id_zero_reads_the_note_bg_word` | `FUN_005703f0` high-bank `+0x3e8`; `FUN_00551b20` (`ev_9bb41d1e…`) | CONFIRMED | Fresh ev id and live chain added |
| 29 | `pan_stepped_strikes_reach_the_backend_beside_their_gain` | `FUN_005703f0` pan/volume fields; `FUN_00551b20` pan formula (`ev_9bb41d1e…`) | CONFIRMED | Fresh ev id and live chain added |
| 30 | `password_dialog_commits_join_and_enters_waiting` | `FUN_00456ee0` 3002 send/close, `FUN_00433840` route (`ev_2ea43fd2…`) | OPEN DEVIATION | Exe Waiting edge is server-answer driven; comment marks shell local transition OPEN |
| 31 | `song_music_plays_on_the_song_clock_without_a_key_press` | `FUN_005763d0` 4 ms lead; `FUN_0056e170` case 2 (`ev_a73f86e8…`, `ev_170cabe3…`) | FIXED CODE | `fire_backing_due` now uses `now+4 >= event_ms`; test edge changed to 995/996 |
| 32 | `chart_music_cues_follow_the_playing_wall_clock` | same 4 ms lead (`ev_a73f86e8…`, `ev_170cabe3…`) | FIXED CODE | Test edge changed to 995/996 with the same code fix |
| 33 | `lifebar_zero_fail_stops_the_song_voice_from_the_playing_seam` | `FUN_004d9070`/`FUN_0048a190` teardown (`ev_439290fe…`), trigger OPEN | OPEN DEVIATION | Comment marks life-zero trigger OPEN, teardown static |
| 34 | `give_up_from_playing_stops_the_song_voice` | teardown `FUN_004d9070`/`FUN_0048a190` (`ev_439290fe…`), trigger OPEN | OPEN DEVIATION | Comment marks give-up host/wire OPEN with next step |
| 35 | `disconnect_exit_stops_the_song_voice` | `FUN_005a4b90` focus stop + teardown (`ev_439290fe…`) | CONFIRMED | Comment added with live chain |
| 36 | `result_back_and_retry_cue_slot_0x23` | `FUN_004c2cf0` cue `0x23` on both arms (`ev_d850d55b…`) | CONFIRMED | Fresh ev id and live chain added |
| 37 | `finished_song_enters_result_and_cues_silence_until_its_bank_is_found` | `FUN_004c1b90` Result cue `0x13` (`ev_a73f86e8…`, `ev_e3717901…`) | CONFIRMED | Comment added; synthetic bank seam noted |
| 38 | `scene_art_overlays_playing_without_hiding_notes` | `FUN_004dc750`/`FUN_0048c570` backdrop-first order (`ev_322134d2…`, `ev_42b5c469…`) | CONFIRMED | Comment added with live chain |
| 39 | `staged_backdrop_replaces_the_loop_placeholder_fill` | same backdrop-first order (`ev_322134d2…`, `ev_42b5c469…`) | CONFIRMED | Comment added |
| 40 | `scene_art_backs_result_without_small_frame_digits` | `FUN_004c2390`/`FUN_004c3120` (`ev_a73f86e8…`, `ev_e3717901…`) | CONFIRMED | Comment added; non-native digit gate is presentational seam |
| 41 | `scene_art_backs_loading_without_the_open_bar` | Loading state id `FUN_00477990` (`ev_25bb6557…`); staged painter seam | CONFIRMED | Comment added with seam reason |
| 42 | `result_rows_carry_local_score_solo_without_rank_with_local_speed` | `FUN_004c3b40` rank guard/speed byte and fixed `X <n>` table (`ev_d850d55b…`, `ev_a3b9d789be44d42cff84606a6ac05732a3795eec5f266f3d44b3e00cd408dff6`, `ev_3c35f13ffeb81f7f872196d3fd81a146a05c861c12f98bae3d985f28bf5eb9c3`, `ev_53ebb26c26ad6daa5d31046ac86d9e922bb0f4314c5f8d4558c4c6845e9d423a`) | FIXED CODE | Local speed comes from the staged song pick when no room stands; Result-specific label prints the exe `X 0.5`…`X R` with a space; test asserts exact label and speed-column pixels |
| 43 | `grade_runs_the_pinned_table_on_the_chart` | `FUN_004c22c0` subtracts 26, wraps below 26 (`ev_c0f09e3dc4108654cf3ff28681e408f6497e593c1e08d22de7141ab22a481d3d`) | FIXED CODE | Removed the `<27` None floor; reference wraps at 0..=25 and is 5 200 at 26; one-note Cool now expects frame 2 |
| 44 | `result_retry_resets_every_play_stat_not_just_the_life_bar` | `FUN_004c2cf0` + `FUN_0053fd30(1)` (`ev_d850d55b…`, `ev_81556726…`) | CONFIRMED | Comment added with reset fields |
| 45 | `solo_retry_with_a_present_sibling_still_sends_the_start` | `FUN_004c2cf0` team-mode gate (`ev_d850d55b…`) | CONFIRMED | Fresh ev id and live chain added |
| 46 | `result_backspace_and_tab_take_the_settled_back_arm_and_confirm_is_idle` | `FUN_004c2b20` codes 8/9, no Enter arm (`ev_d850d55b…`) | CONFIRMED | Comment added with live chain |
| 47 | `result_computed_badge_resolves_the_staged_control_and_inks_the_cursor_position` | `FUN_004c22c0`/`FUN_004c4dd0`/`FUN_004c56a0` (`ev_d850d55b…`, `ev_e3717901…`) | CONFIRMED | Fresh ev ids added |
| 48 | `result_retry_and_back_queue_the_pinned_relay_bodies` | `FUN_004c2cf0` buttons; `FUN_004c2b20` keys 8/9 only (`ev_d850d55b…`) | FIXED TEST | Rewrote to click staged RETRY/BACK and drive Backspace/Tab+Enter through `route_key_event`; removed false Confirm-RETRY menu-key claim |
| 49 | `playing_paint_scrolls_by_staged_room_speed_x35` | `FUN_00570a70` code 6=3.5; `FUN_0056e170` cases 5/8; lane row (`ev_42b5c469…`, `ev_d5ca3c49…`, `ev_85201694…`) | CONFIRMED | Comment added with formula, rate and lane row |
| 50 | `playing_paints_avatar_scene_with_captions_and_tally` | figure offset `FUN_0052b9b0`/`FUN_0041df80` (`ev_81556726…`) | OPEN DEVIATION | Captions/amber ink/seat fallback are shell presentation; comment marks OPEN and pinned offset |
| 51 | `playing_without_figure_paints_scene_without_avatar` | seat offset `FUN_0052b9b0`/`FUN_0041df80` (`ev_81556726…`) | OPEN DEVIATION | Flat backdrop and white TTF are shell fallback; comment added |
| 52 | `playing_syncs_song_line_from_waiting_choice` | Result chrome context `FUN_004c3b40` (`ev_e3717901…`) | OPEN DEVIATION | Caption positions/TTF are shell presentation; comment added |
| 53 | `selected_chart_difficulty_drains_the_avatar_life_bar` | `FUN_00570f90` Hard Miss -30 (`ev_95f5804b…`) | CONFIRMED | Comment added; bar fill pixels noted as no-archive proxy |
| 54 | `selection_before_chart_load_still_sets_life_difficulty` | `FUN_00570f90` (`ev_95f5804b…`) | CONFIRMED | Comment added |
| 55 | `unselected_charts_drain_on_the_easy_default` | `0x49515c` difficulty init 0; `FUN_00570f90` Easy -50 (`ev_333ea3d6…`, `ev_95f5804b…`) | CONFIRMED | Comment added |
| 56 | `fixed_clock_runs_a_loaded_song_to_result` | `FUN_00577630`/`FUN_004eb0e0` (`ev_a73f86e8…`) | CONFIRMED | Comment added as seam/fixed-clock affordance |
| 57 | `loading_gate_hands_off_when_it_completes_before_the_deadline` | `FUN_004ead50` timeout, `FUN_005718b0` validator (`ev_25bb6557…`, `ev_9bbb45c5…`) | CONFIRMED | Comment added |
| 58 | `armed_loading_handoff_anchors_the_audio_clock` | `FUN_00575d70` wall clock (`ev_d5ca3c49…`) | OPEN DEVIATION | Audio anchor is ADR-0011 probe; comment added with rig next step |
| 59 | `loading_hand_session_holds_then_arms_and_hands_off` | `FUN_004ead50`/`FUN_005718b0` (`ev_25bb6557…`, `ev_9bbb45c5…`) | CONFIRMED | Comment added as tier-0 hand drive; phase timings OPEN noted |
| 60 | `finished_song_retires_the_loading_gate_before_the_tutorial_press` | `FUN_00477990`/`FUN_004ead50`/`FUN_00495110` (`ev_25bb6557…`) | CONFIRMED | Fresh ev id and live chain added |
| 61 | `tutorial_swapped_records_sound_by_bank_slot_not_by_marker` | `FUN_00430130`/`FUN_0042f870` (`ev_4b1cdf6e…`); `FUN_004f19e0` 1000 ms hold, `FUN_00411ea0` strict `>` at `0x4f1c35` (`ev_2bf32244…`, `ev_ca906d56…`, `ev_401189c3…`) | FIXED CODE | Ported the strict 1000 ms hold; test pins 33 600 ms holds record 1 and 33 601 ms selects record 2 |
| 62 | `tutorial_lane_key_through_route_is_judged_and_never_reaches_room_chat` | tutorial update `FUN_004f19e0` never judges (`ev_a73f86e8…`); state 0xb `FUN_00495110` (`ev_25bb6557…`) | OPEN DEVIATION | Owner-ruling #1317 divergence; comment marks OPEN |
| 63 | `started_room_row_press_has_no_local_refusal_arm` | `FUN_00493a50` state-byte check only `+0x04==3` (`ev_011a297b…`) | CONFIRMED | Fresh ev id added; existing OPEN-tone doc kept as verified |
| 64 | `unfinished_chart_stays_playing` | `FUN_00577630` queue-empty end (`ev_a73f86e8…`) | OPEN DEVIATION | Extra direct-call test; comment moved above `#[test]`, OPEN with #916 next step |
| 65 | `grade_stays_below_the_lowest_threshold_on_a_miss` | `FUN_00576540`/`FUN_00570510` Miss rating (`ev_d5ca3c49…`); wrapped reference (`ev_c0f09e3d…`) | FIXED CODE | One-note timeout Miss now expects frame 2 (wrapped reference below 26); test follows the exe |
| 66 | `playing_overlay_layers_bound_panels_over_backdrop` | `FUN_004dc750` backdrop first, `FUN_0048c570` vector order (`ev_322134d2…`, `ev_42b5c469…`) | CONFIRMED | Comment added |
| 67 | `playing_overlay_skips_panels_without_figures` | `FUN_0048c570` walk (`ev_42b5c469…`) | CONFIRMED | Comment added as pure painter seam |
| 68 | `playing_overlay_keeps_only_the_lanes_clear_of_behind_scene` | lane x row `0x680038` (`ev_85201694…`), backdrop order (`ev_322134d2…`) | CONFIRMED | Comment added |
| 69 | `playing_backdrop_paints_unclipped_before_highway` | `FUN_004dc750`/`FUN_0048c570` (`ev_322134d2…`, `ev_42b5c469…`) | CONFIRMED | Comment added |
| 70 | `playing_backdrop_paints_the_staged_arena_theme_placement` | `FUN_004b3a70` stage%3 frame, `FUN_0042f870` (`ev_a73f86e8…`, `ev_4b1cdf6e…`, `ev_42b5c469…`) | CONFIRMED | Comment added; synthetic-frame seam noted |
| 71 | `playing_overlay_layers_gauges_over_behind_scene` | `FUN_004dc750`/`FUN_004ed650`/`FUN_0048c570` (`ev_322134d2…`, `ev_42b5c469…`) | CONFIRMED | Comment added |
| 72 | `playing_overlay_keeps_highway_marks` | `0xE0E0E0` line is shell fallback (`ev_42b5c469…`) | OPEN DEVIATION | Comment marks procedural line fallback OPEN with staged-art next step |
| 73 | `flat_fallback_covers_bare_frames` | `FUN_0048c570` paint walk (`ev_42b5c469…`) | OPEN DEVIATION | ADR-0003 flat colours are shell fallback; comment added |
| 74 | `every_art_scene_hides_flat_fill` | `FUN_0048c570` (`ev_42b5c469…`) | CONFIRMED | Comment added as synthetic staged-art seam |
| 75 | `scene_indexes_cover_every_screen_once` | `FUN_00477990` state list (`ev_25bb6557…`) | CONFIRMED | Comment added as pure enum-map seam |
| 76 | `paint_is_safe_on_empty_frame` | `FUN_0048c570` (`ev_42b5c469…`) | CONFIRMED | Comment added as pure bounds-guard seam |
| 77 | `main_sprites_fall_back_to_single_art` | `FUN_004e7850` control staging (`ev_322134d2…`) | CONFIRMED | Comment added as pure ControlList projection seam |
| 78 | `empty_art_falls_back_to_flat` | `FUN_0048c570` (`ev_42b5c469…`) | OPEN DEVIATION | ADR-0003 no-art fallback; comment added with next step |
| 79 | `staged_empty_backdrop_leaves_every_frame_untouched` | `FUN_0048c570` empty control walk (`ev_42b5c469…`) | OPEN DEVIATION | Comment moved above `#[test]`, OPEN with #916 next step |

Counts: 79 assigned tests — 48 CONFIRMED, 24 OPEN DEVIATION, 6 FIXED CODE,
1 FIXED TEST.

## FIXED CODE

- `LivePlay::fire_backing_due` (`crates/o2jam-shell/src/playing.rs`) used
  `at_ms > now_ms` and missed the exe autoplay scan's 4 ms lead. Fresh read of
  `FUN_005763d0` (file `0x1763d0`, `ev_a73f86e8f29e4fca1060b1c409d1151ae962fd29ec7b9c5d357f8e00a07b6316`)
  shows the emit condition `elapsed_ms + 4 >= event_time`; `FUN_00575d70`
  passes the elapsed song ms (`ev_170cabe344ef5db1a9508993f5d8955e813274435f571231423de583254f536e`).
  Code now adds the 4 ms lead; `song_music_plays_on_the_song_clock_without_a_key_press`
  and `chart_music_cues_follow_the_playing_wall_clock` were updated to the
  995/996 ms edge.

- Result local speed: `result_rank_rows` now falls back to the staged song pick's
  speed code when no joined room stands, so the local row supplies the exe
  speed byte (`FUN_004c3b40` always prints `param_1 + 0x2168`,
  `ev_a3b9d789be44d42cff84606a6ac05732a3795eec5f266f3d44b3e00cd408dff6`).
  `result_speed_label` carries the exe's fixed strings with the space after
  `X` (`"X 0.5"`…`"X R"`; `ev_3c35f13ffeb81f7f872196d3fd81a146a05c861c12f98bae3d985f28bf5eb9c3`,
  `ev_53ebb26c26ad6daa5d31046ac86d9e922bb0f4314c5f8d4558c4c6845e9d423a`).
- Grade reference below 26: `grade_max_reference` now mirrors `FUN_004c22c0`
  in 32-bit wrapping arithmetic — at 26 it returns 5 200, below 26 it wraps
  unsigned (`ev_c0f09e3dc4108654cf3ff28681e408f6497e593c1e08d22de7141ab22a481d3d`).
- Tutorial page hold: `advance_tutorial_page` now waits until chart time is
  strictly greater than deadline + 1 000 ms, matching `FUN_004f19e0` and
  `FUN_00411ea0(stamp, 1000, 1)` (`ev_ca906d56c539d0539eeafe9b899323e7d3f6677f8bf6d7630a2149576689c357`,
  `ev_401189c39adb306a92b699db30772a30e6a1d9b5e39a0f48fdf92cda2bf62595`).

## OPEN — next evidence steps

1. **Life-zero Result transition** (`life_empty_ends_song_into_result`,
   `lifebar_zero_fail_stops_the_song_voice_from_the_playing_seam`): no
   life-zero state change found statically; stopped-state watch on game
   `+0x3970`/`+0x3c` through an unattended chart drain.
2. **Give-up Result transition** (`give_up_from_playing_stops_the_song_voice`):
   trace the exe give-up host and wire body; the shared teardown is already
   pinned (`FUN_004d9070`/`FUN_0048a190`).
3. **Password join transition** (`password_dialog_commits_join_and_enters_waiting`):
   trace the exe join-answer state change; click only sends 3002 and closes.
4. **Tutorial judging** (`tutorial_lane_key_through_route_is_judged_and_never_reaches_room_chat`):
   exe `FUN_004f19e0` never judges; keep the #1317 owner ruling documented
   as a deliberate divergence.
5. **Autoplay timing** fixed to the 4 ms lead; live latency/device divergence
   (`audio_position_totals_backend_samples_not_wall_time`,
   `armed_loading_handoff_anchors_the_audio_clock`) still needs the wall-trace
   vs sample-position rig.
6. **Result local row name** (`result_rows_carry_local_score_solo_without_rank_with_local_speed`):
   the speed byte and its row print are fixed; the local member name still
   uses the shell `YOU` placeholder until its local-record writer is pinned.
7. **Presentational fallbacks** (avatar scene/captions, peer gauge, 150 ms
   burst, high-way line, flat fills, 60 Hz loop): stage the real
   `Playing1.opi`/`Bnd` sheets and matched frames, or accept shell fallbacks
   in ADRs. Each row above names its specific next step.
8. **Click-order and side-entry statics** (`waiting_dialog_up_routes_rows_and_holds_chrome`,
   `side_screens_reject_main_flow_origins`,
   `side_visit_mounts_staged_scene_art_and_keeps_walk_only_sides`): trace the
   exe click owner order and side-state openers.
9. **Legacy Result menu seam**: the raw key route matches the exe
    (`capture_raw_key`: Backspace/Tab back arm, Enter idle; `FUN_004c2b20`),
    but direct `ScreenGame::menu_key` on Result still mirrors old
    Confirm/Back behavior used by `populated_outbox_pins_the_observable_state_hash`
    and `recomp2jam::e2e`; migrate those walk drivers, then align `result_key`
    (next step: separate lane).
