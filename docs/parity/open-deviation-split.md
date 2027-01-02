# OPEN DEVIATION split — product gaps vs harness/self-tests

Date: 2027-01-02 (regenerated after the P1 burndown wave). Scope: all
1,067 `OPEN DEVIATION` rows in the 24 ledgers
(`docs/parity/test-audit-index.md`).

Every row keeps its ledger verdict (OPEN, no parity claim). This pass
classifies each row from its own reason and next-step columns so the debt
can be ordered. The full row data is in `docs/parity/open-deviation-split.tsv`
(ledger, test, bucket, reason, next step). Counts are table rows; some
ledger rows group multiple tests.

## Counts

| bucket | rows | what it means |
|---|---:|---|
| **P1 product gap/stand-in** | 166 | Known fallback, shell stand-in, client-only rule, unimplemented piece, or untraced builder. Fix or capture first. |
| **P2 presentation/capture** | 387 | Product presentation (pixels, ink, fonts, art frames, rects) pinned from captures or still untraced. Needs exe frame capture or rendered manifest. Not necessarily a bug. |
| **P3 static proof** | 374 | Product behaviour test whose rule is assumed, partial, or unread. Needs fresh REA static read/watchpoint. |
| **Total product-facing** | **927** | |
| **H1 harness/self-tooling** | 97 | Tests of our rig, CLI/data-root routing, input-drive/log/script/X11 backend, fixtures, docs generators, provenance checks, diagnostics. Not exe behaviour. |
| **H2 platform/ADR/policy** | 43 | Deliberate seams: strict-parser/FileError policy, ADR-0011 audio clock, cross-platform IME, embedded-web/no-browser policy. Needs owner/ADR ruling, not REA. |
| **Total non-product** | **140** | |

## Per ledger

| ledger | open rows | P1 gap | P2 capture | P3 static | H1 harness | H2 policy |
|---|---:|---:|---:|---:|---:|---:|
| `audit-file-input.md` | 119 | 2 | 12 | 39 | 43 | 23 |
| `audit-net-core.md` | 58 | 0 | 7 | 50 | 0 | 1 |
| `audit-net-services.md` | 8 | 0 | 3 | 5 | 0 | 0 |
| `audit-planet-channel-loading.md` | 91 | 24 | 46 | 19 | 0 | 2 |
| `audit-render-audio.md` | 25 | 0 | 7 | 15 | 0 | 3 |
| `audit-residual-other.md` | 57 | 11 | 10 | 27 | 4 | 5 |
| `audit-residual-recomp-a.md` | 33 | 5 | 11 | 17 | 0 | 0 |
| `audit-residual-recomp-b.md` | 181 | 23 | 63 | 59 | 34 | 2 |
| `audit-residual-shell-a.md` | 45 | 5 | 25 | 4 | 11 | 0 |
| `audit-residual-shell-b.md` | 30 | 3 | 20 | 6 | 0 | 1 |
| `audit-result.md` | 34 | 8 | 16 | 10 | 0 | 0 |
| `audit-room-shell.md` | 47 | 14 | 17 | 14 | 2 | 0 |
| `audit-side-shop.md` | 65 | 5 | 39 | 21 | 0 | 0 |
| `audit-side-social.md` | 63 | 19 | 26 | 17 | 0 | 1 |
| `audit-waiting-extra.md` | 58 | 11 | 31 | 13 | 3 | 0 |
| `audit-waiting-shell.md` | 52 | 11 | 15 | 25 | 0 | 1 |
| `playing-test-audit-art.md` | 12 | 1 | 6 | 4 | 0 | 1 |
| `playing-test-audit-game.md` | 6 | 0 | 2 | 4 | 0 | 0 |
| `playing-test-audit-highway.md` | 4 | 0 | 3 | 1 | 0 | 0 |
| `playing-test-audit-legs.md` | 13 | 3 | 8 | 2 | 0 | 0 |
| `playing-test-audit-live-1.md` | 19 | 4 | 10 | 5 | 0 | 0 |
| `playing-test-audit-live-2.md` | 23 | 9 | 7 | 7 | 0 | 0 |
| `playing-test-audit-screen.md` | 24 | 8 | 3 | 10 | 0 | 3 |
| **total** | **1,067** | **166** | **387** | **374** | **97** | **43** |

## P1 — product gaps and stand-ins (166 rows)

These rows assert fallback, stand-in or client-only behaviour. Some are now
the queue for capture/ADR decisions rather than static fixes; each TSV row
carries its exact reason and next step. Current P1 rows by ledger:

- **`audit-file-input.md` (2)**: `stage_arm_stems_format_the_exe_variant_and_bare_names`, `unshaped_underscore_reference_stays_deferred_even_with_a_stage`
- **`audit-planet-channel-loading.md` (24)**: `channel_back_closes_to_the_planet_board`, `channel_fallback_chrome_uses_live_measured_wells`, `channel_highlight_falls_back_to_the_cursor_without_select_bar`, `channel_list_paints_text_and_cursor`, `channel_lists_entries_with_highlight_cursor`, `channel_rows_dim_inactive_channels`, `channel_rows_ink_at_measured_native_tops`, `channel_scene_paints_active_family_emblem_over_the_dialog_sheet`, `channel_scene_without_bar_figure_paints_no_invented_chrome`, `channel_scene_without_enter_figure_keeps_procedural_plates`, `exit_hover_restores_the_first_frame`, `gear_hover_restores_the_first_frame`, `gear_rest_and_hover_mount_frame_zero`, `guest_loading_gate_keeps_the_window_repainting_after_start_broadcast`, `loading_bar_geometry_stays_open_placeholder`, `loading_fill_clamps_out_of_range_progress`, `loading_fill_spans_the_walk_fraction_at_the_painter_seam`, `loading_hides_the_unpinned_progress_bar`, `planet_captions_paint_into_their_bnd_rects`, `planet_confirm_opens_the_channel_dialog`, `planet_fallback_paints_card_and_title`, `planet_selection_paints_the_amber_cursor_stand_in`, `planet_without_art_keeps_the_flat_card`, `quit_confirm_ok_hover_restores_its_staged_first_frame`
- **`audit-residual-other.md` (11)**: `absent_font_draws_the_ascii_stand_in_cells`, `build_feed_emits_press_before_release_for_each_dik`, `build_feed_releases_a_held_stroke_after_its_explicit_span`, `hold_schedule_text_carries_the_span_and_round_trips`, `parse_schedule_rejects_duplicate_dik_in_one_group`, `schedule_text_round_trips_through_parse_schedule`, `song_list_parser_rejects_corpus_mutations`, `stand_in_measure_counts_every_character`, `stand_in_measure_uses_the_widest_line_for_multiline_text`, `system_face_draws_shaped_text_when_present`, `unknown_control_fails_loudly`
- **`audit-residual-recomp-a.md` (5)**: `confirm_outside_waiting_sends_nothing`, `flush_channel_sends_nothing_while_the_draft_is_empty`, `flush_sends_nothing_while_the_draft_is_empty`, `ready_state_clears_the_seats_download_progress_and_opens_start`, `refused_handoff_rearms_only_the_playing_leg`
- **`audit-residual-recomp-b.md` (23)**: `both_clients_reach_loading_and_log_4012`, `dialog_x_closes_the_channel_dialog_to_the_bare_board`, `firststep_tutorial_painter_inks_all_seven_staged_receptor_kits`, `garbage_archive_bytes_stage_nothing`, `lit_emblem_click_reopens_the_channel_dialog`, `live_boot_cart_row_buy_paints_the_native_message_sheet`, `live_boot_charge_plate_close_press_returns_to_host_board`, `live_boot_itemshop_charge_plate_paints_cash_charge_chrome`, `live_cart_face_keeps_set_item_prices_dark_and_the_alarm_popup_bodyless_from_boot`, `live_room_2011_rows_populate_the_staged_user_sheet`, `live_room_3003_snapshot_inks_the_native_player_list_from_boot`, `live_room_3004_broadcast_repaints_the_added_roster_row`, `live_room_3007_broadcast_repaints_the_leave_and_promotes_the_master`, `live_room_exit_closes_the_user_sheet_and_refreshes_gift_on_from_boot`, `live_shop_buyitem_mounts_the_confirmation_sheet`, `planet_shot_stages_bound_art_with_the_picked_band`, `staging_never_fails_on_an_empty_game`, `tier3_live_room_friend_sheet_carries_the_exe_trailing_flags`, `tier_3_coupon_host_form_from_boot_inks_the_archived_fields_and_reports_back`, `tier_3_jamcard_host_page_from_boot_inks_the_exe_page_line_and_stays_wire_quiet`, `tier_3_native_music_purchase_from_boot_folds_the_5011_success_body`, `tier_3_native_music_purchase_from_boot_inks_the_5011_refusal_notice`, `tier_3_qa_page_open_inks_the_labeled_help_stand_in_from_boot`
- **`audit-residual-shell-a.md` (5)**: `an_unpinned_or_out_of_range_slot_names_no_effect`, `one_single_line_cell_follows_the_frame_and_not_the_rect`, `peer_rows_paint_names_without_invented_numbers`, `window_cursor_uses_the_staged_sprite_after_first_use`, `window_cursor_without_a_decoded_sprite_keeps_the_stand_in`
- **`audit-residual-shell-b.md` (3)**: `native_qa_page_open_inks_a_labeled_stand_in_and_hides_on_the_app_message`, `resize_clears_the_pending_double_click_press`, `staged_fields_keep_the_bind_time_bar_and_count_grid`
- **`audit-result.md` (8)**: `chart_end_walk_reaches_result_and_posts_4016_without_a_fixed_clock`, `finished_song_lands_on_result_without_invented_score_digits`, `native_shots_share_the_walked_source_frame`, `result_layers_staged_art_without_invented_digits`, `result_rows_leave_peer_numbers_unpainted`, `result_scene_art_paints_without_the_invented_verdict`, `result_walk_without_staged_ranks_hides_rank_cells`, `result_without_battle_claim_paints_no_verdict`
- **`audit-room-shell.md` (14)**: `create_click_without_staged_sheet_records_noop_and_keeps_lobby`, `held_press_arms_the_active_record_over_hover`, `hovered_control_repaints_the_first_record`, `locked_row_click_without_staged_sheet_records_noop`, `release_returns_the_control_to_hover`, `rest_control_repaints_no_record`, `room_highlight_moves_with_bounds`, `room_idle_pulse_parks_while_covered_or_figure_less`, `room_list_paints_rows_and_cursor`, `room_marks_locked_room_row`, `tt222_room_breathing_no_stale_figure_pixels_across_ticks`, `two_record_dialog_button_holds_its_active_face_until_release_off`, `unstaged_room_controls_stay_unanswered`, `waiting_backs_out_to_room_list`
- **`audit-side-shop.md` (5)**: `music_shop_cashfillup_inks_its_client_side_notice_caption`, `music_shop_lightboard_rest_notice_yields_to_the_hover_tooltip`, `music_shop_row_pick_inks_the_staged_row_chrome`, `music_shop_top100_press_reaches_staged_chrome_without_a_wire`, `shop_no_archive_fallback_carries_the_offline_stand_in_marker`
- **`audit-side-social.md` (19)**: `every_native_web_surface_carries_a_labelled_stand_in`, `lanking_chrome_sweep_presses_every_staged_control`, `lanking_clicks_answer_the_exe_named_sort_and_pager_codes`, `lanking_hand_session_sorts_pages_picks_and_renders`, `lanking_live_rows_follow_broadcast_order_skipping_seats`, `lanking_rank_cells_render_fetched_lines_and_blank_fill`, `lanking_row_picks_answer_the_left_hit_areas`, `messenger_held_press_selects_the_second_record_over_hover`, `messenger_hover_selects_the_first_record_when_the_sheet_carries_it`, `messenger_press_on_another_sheet_does_not_light_the_open_sheet`, `messenger_release_returns_the_control_to_hover`, `messenger_single_record_control_has_no_active_frame`, `myroom_apply_restages_the_room_avatar`, `myroom_equip_queues_5004_with_derived_slot`, `myroom_equip_sends_5004_through_scripted_gateway`, `myroom_hand_session_walks_slots_bag_and_gifts`, `myroom_shot_scenario_stages_the_exe_pass_word`, `myroom_slot_and_gift_picks_keep_staged_frames_without_amber`, `slot_filter_narrows_the_bag_by_the_record_slot_byte`
- **`audit-waiting-extra.md` (11)**: `cycled_skill_slot_repaints_its_selected_id_and_count`, `empty_art_falls_back_to_flat`, `flat_fallback_covers_bare_frames`, `skill_slots_show_staged_ring_ids_only`, `the_waiting_notice_takes_the_room_title_line`, `waiting_chat_falls_back_to_native_rects_without_staged_art`, `waiting_paints_ready_dots_for_seats`, `waiting_row_text_shows_name_team_and_ready`, `waiting_scene_keeps_ready_dots_over_art`, `waiting_seat_grid_is_four_columns_by_two_rows`, `walks_full_session_to_results`
- **`audit-waiting-shell.md` (11)**: `scene_art_backs_waiting_seats`, `select_text_layer_counts_rows_without_a_catalog`, `waiting_backs_out_to_room_list`, `waiting_layers_seats_over_staged_art`, `waiting_musicname_resolves_the_catalog_title`, `waiting_paints_joined_members_with_ready_flags`, `waiting_paints_live_chat_rows_without_staged_art`, `waiting_shows_ready_dot_for_occupied_seat`, `waiting_staged_seat_beats_room_avatar_fallback`, `waiting_without_catalog_paints_art_without_rows`, `waiting_without_room_paints_lobby_card`
- **`playing-test-audit-art.md` (1)**: `finished_song_lands_on_result_without_invented_score_digits`
- **`playing-test-audit-legs.md` (3)**: `live_result_input_legs::live_staged_hit_burst_lands_as_one_body_from_boot`, `live_staged_hold_body_column_ignores_the_note_tail_pair`, `shots::playing_shot_paints_session_fed_peer_gauge`
- **`playing-test-audit-live-1.md` (4)**: `empty_chart_never_finishes`, `finishes_after_tail_with_all_judged`, `jam_gauge_cool_and_good_fill_both_edge_bars`, `jam_gauge_empty_shows_shell_without_fill`
- **`playing-test-audit-live-2.md` (9)**: `hud_digits_keep_procedural_fallback_without_fonts`, `judgement_word_persists_past_the_retired_600ms_window`, `notes_carry_cap_highlight_over_blue_core`, `paint_shows_peer_life_fill_over_empty_bar`, `peer_bars_paint_over_staged_venue_art`, `press_flash_steps_the_kit_beam_frames`, `receptors_rest_above_the_line`, `strike_lights_receptor_and_burst_then_fades`, `sudden_curtain_hides_tail_beams`
- **`playing-test-audit-screen.md` (8)**: `empty_art_falls_back_to_flat`, `flat_fallback_covers_bare_frames`, `loaded_chart_scales_notes_down_the_highway`, `peer_echo_seats_a_gauge_in_playing_paint`, `playing_overlay_keeps_highway_marks`, `playing_paints_avatar_scene_with_captions_and_tally`, `playing_without_figure_paints_scene_without_avatar`, `waiting_dialog_up_routes_rows_and_holds_chrome`

## P2 — presentation/capture backlog (387 rows)

Visible ink, art, frames or geometry pinned from captures. Path forward:
restore or re-baseline the rendered oracle scenes
(`docs/parity/rendered-oracle-status.md`), then close by matched frame
comparison.

## P3 — static behaviour proof (374 rows)

Product tests waiting for a fresh exe static read or stopped-state
watchpoint. Each row names its exe function or next read in the TSV.

## H1 — harness / self-tooling (97 rows)

Not product parity work. Includes CLI/root routing, input-drive/log/script,
docs/provenance generators, synthetic fixtures and diagnostics. These can
be labelled harness-only or deleted if they assert nothing.

## H2 — platform / ADR / policy (43 rows)

Strict-parser/error-policy seams, ADR-0011 audio clock/device samples,
cross-platform IME, and embedded-web/no-browser policy. Needs an owner or
ADR decision, not an exe match.
