# OPEN DEVIATION split — product gaps vs harness/self-tests

Date: 2027-01-02. Scope: the 1,155 `OPEN DEVIATION` rows across the 24
test-audit ledgers (`docs/parity/test-audit-index.md`). Updated after the
Room/Channel P1 burndown: 8 rows closed (7 P1 + 1 P3), leaving 1,147.

Every row keeps its existing verdict (OPEN, no parity claim). This pass only
classifies each row from its own reason and next-step columns so the debt can
be ordered. The full row-by-row classification is
`docs/parity/open-deviation-split.tsv` (ledger, test, bucket, reason,
next step). Counts are table rows; some ledger rows group two or more tests.

## Counts

| bucket | rows | what it means |
|---|---:|---|
| **P1 product gap/stand-in** | 235 | Known fallback, shell stand-in, client-only rule, unimplemented piece, or untraced builder. Tests describe our behaviour, not exe statics. Fix first. |
| **P2 presentation/capture** | 389 | Product presentation (pixels, ink, fonts, art frames, rects) pinned from captures or still untraced. Needs exe frame/state capture or rendered manifest. Not necessarily a bug. |
| **P3 static proof** | 385 | Product behaviour test whose rule is assumed, partial, or unread. Likely already close; needs fresh REA static read/watchpoint. |
| **Total product-facing** | **1,009** | |
| **H1 harness/self-tooling** | 96 | Tests of our rig, CLI/data-root routing, input-drive/log/script/X11 backend, fixtures, docs generators, provenance checks, diagnostics. Not exe behaviour. |
| **H2 platform/ADR/policy** | 42 | Deliberate seams: ADR-0011 audio clock, strict-parser/`FileError` policy, cross-platform IME, embedded-web/no-browser policy. Needs owner/ADR ruling, not REA. |
| **Total non-product** | **138** | |

## Per ledger

| ledger | open rows | P1 gap | P2 capture | P3 static | H1 harness | H2 policy |
|---|---:|---:|---:|---:|---:|---:|
| `audit-file-input.md` | 122 | 5 | 12 | 39 | 43 | 23 |
| `audit-net-core.md` | 58 | 0 | 7 | 50 | 0 | 1 |
| `audit-net-services.md` | 8 | 0 | 3 | 5 | 0 | 0 |
| `audit-options-shell.md` | 3 | 3 | 0 | 0 | 0 | 0 |
| `audit-planet-channel-loading.md` | 94 | 27 | 46 | 19 | 0 | 2 |
| `audit-render-audio.md` | 25 | 0 | 7 | 15 | 0 | 3 |
| `audit-residual-other.md` | 59 | 16 | 10 | 25 | 4 | 4 |
| `audit-residual-recomp-a.md` | 32 | 0 | 2 | 30 | 0 | 0 |
| `audit-residual-recomp-b.md` | 194 | 35 | 65 | 58 | 34 | 2 |
| `audit-residual-shell-a.md` | 59 | 18 | 26 | 4 | 11 | 0 |
| `audit-residual-shell-b.md` | 34 | 5 | 23 | 5 | 0 | 1 |
| `audit-result.md` | 48 | 17 | 21 | 10 | 0 | 0 |
| `audit-room-shell.md` | 47 | 17 | 16 | 13 | 1 | 0 |
| `audit-side-shop.md` | 65 | 5 | 39 | 21 | 0 | 0 |
| `audit-side-social.md` | 71 | 25 | 26 | 19 | 0 | 1 |
| `audit-waiting-extra.md` | 60 | 12 | 32 | 13 | 3 | 0 |
| `audit-waiting-shell.md` | 64 | 21 | 15 | 27 | 0 | 1 |
| `playing-test-audit-art.md` | 12 | 1 | 6 | 4 | 0 | 1 |
| `playing-test-audit-game.md` | 6 | 0 | 2 | 4 | 0 | 0 |
| `playing-test-audit-highway.md` | 4 | 0 | 3 | 1 | 0 | 0 |
| `playing-test-audit-legs.md` | 12 | 2 | 8 | 2 | 0 | 0 |
| `playing-test-audit-live-1.md` | 21 | 6 | 10 | 5 | 0 | 0 |
| `playing-test-audit-live-2.md` | 25 | 12 | 7 | 6 | 0 | 0 |
| `playing-test-audit-screen.md` | 24 | 8 | 3 | 10 | 0 | 3 |
| **total** | **1,147** | **235** | **389** | **385** | **96** | **42** |

## P1 — product gaps and stand-ins (235 rows, fix first)

These are the rows where the test asserts fallback or invented client
behaviour. Grouped by theme with representative test names; the complete
list is in the TSV.

- **Room and Channel shell rules (room 17, planet/channel 27).**
  Room entry trigger is now pinned (`FUN_005593b0` 4031 calls
  `ChangeState(2)` after 1005 -> 4030), but `channel_confirm_enters_highlighted_channel`
  keeps the shell `MenuKey` Confirm mapping OPEN; Back is ours-by-design
  (`waiting_backs_out_to_room_list`,
  `channel_back_closes_to_the_planet_board`); room list/row paint uses flat
  fallback text and cursor (`room_list_paints_rows_and_cursor`,
  `room_marks_locked_room_row`, `room_entry_at_names_clicked_rows`);
  `listed_rooms_keep_titled_zero_numbered_first_room` still stages a
  number/title filter while the exe's 2003 table has no such filter and
  hides rows by state/song word (`FUN_005251b0`). Channel has amber cursor,
  flat list/card, missing-face plates and `shell heartbeat` pacing
  (`channel_lists_entries_with_highlight_cursor`,
  `planet_without_art_keeps_the_flat_card`,
  `channel_scene_without_enter_figure_keeps_procedural_plates`,
  `guest_loading_gate_keeps_the_window_repainting_after_start_broadcast`).
- **Dialog frame states.** The rest/hover/pressed two-record models are
  labelled stand-ins across Options, Planet/Channel and Waiting
  (`options_sheets_paint_rest_hover_and_active_frames`,
  `options_tab_press_holds_its_active_frame_until_release`,
  `gear_rest_and_hover_mount_frame_zero`,
  `held_press_arms_the_active_record_over_hover`,
  `rest_control_repaints_no_record`).
- **Waiting fallback presentation (21 + 12).** Flat seat rows/dots and
  no-art/no-catalog fallbacks (`waiting_row_text_shows_name_team_and_ready`,
  `waiting_paints_joined_members_with_ready_flags`,
  `waiting_shows_ready_dot_for_occupied_seat`,
  `waiting_without_room_paints_lobby_card`,
  `waiting_paints_live_chat_rows_without_staged_art`), plus ring text
  stand-in (`skill_slots_show_staged_ring_ids_only`) and down-dispatch
  press split stand-in (`waiting_start_press_fires_on_down_and_holds_on_release`).
- **Result stand-ins (17).** Verdict/rank/team-total shell models and the
  1.5 s finish floor (`result_verdict_normal_mode_takes_battle_frames_from_two_seats`,
  `result_drain_folds_server_totals_into_battle_verdict`,
  `result_rows_hide_ranks_until_a_broadcast_lands`,
  `result_notice_gate_keeps_empty_text_off_the_fixed_rect`,
  `chart_end_walk_reaches_result_and_posts_4016_without_a_fixed_clock`).
- **Playing fallback ink and timers (live-1 6, live-2 12, screen 8, legs 2).**
  Score/word anchors (`paint_shows_score_combo_and_word`), JAM gauge
  fallback ink/digits (`jam_gauge_grant_advances_level_digits_and_empties_fill`),
  receptor/burst/hit lifetimes (`receptor_animates_across_flash_frames`,
  `strike_lights_receptor_and_burst_then_fades`), cap highlight ink
  (`notes_carry_cap_highlight_over_blue_core`), release-beam stand-in
  (`skinned_tail_span_shows_beam_art`), 1.5 s outro
  (`finishes_after_tail_with_all_judged`), and fallback overlays at 70×60
  scale (`loaded_chart_scales_notes_down_the_highway`).
- **Shop, MyRoom and social (shop 5, social 25, recomp-b 35).**
  Labelled QA page stand-in (`native_qa_page_open_inks_a_labeled_stand_in_and_hides_on_the_app_message`,
  `tier_3_qa_page_open_inks_the_labeled_help_stand_in_from_boot`), shell
  Lanking board/clicks (`lanking_hand_session_sorts_pages_picks_and_renders`,
  `lanking_clicks_answer_the_exe_named_sort_and_pager_codes`), shell
  Messenger selector (`messenger_hover_selects_the_first_record_when_the_sheet_carries_it`),
  ours-by-design MyRoom equip/MOVE controls
  (`myroom_equip_queues_5004_with_derived_slot`,
  `myroom_gift_claim_queues_5023_for_the_picked_cell`), native DESC/roster
  stand-ins (`live_room_2011_rows_populate_the_staged_user_sheet`,
  `live_room_3003_snapshot_inks_the_native_player_list_from_boot`), and
  shell web/host form stand-ins.
- **Format/parser fallbacks (file-input 5).** Order-slot id-keyed fallback
  that diverges from the exe (`order_slot_fallback_keeps_distinct_slots_exe_collapses_to_zero`,
  `order_slot_maps_mode2_then_mode3_with_high_bank_alias`), deferred
  Note_Click stage arms (`stage_arm_stems_needing_more_than_the_stage_stay_deferred`),
  clipped stage guard (`stage_sprite_clamps_out_of_range_stages_into_the_exe_range`),
  deferred `_` reference (`unshaped_underscore_reference_stays_deferred_even_with_a_stage`).
- **Shell helper/text stand-ins (residual-other 16, residual-shell-a 18).**
  ASCII/no-font stand-ins and tool grammar in `o2jam-text`/schedule parser;
  room formatter labels and flat verdict maps
  (`room_music_shows_song_id`, `battle_verdict_ranks_three_teams_to_other`).

## P2 — presentation/capture backlog (389 rows)

These tests pin visible ink, art, frames or geometry from captures; they are
not known behavioural bugs, but no static parity claim exists until the exe
frame or rendered manifest is captured. Largest groups:

- Shop 39 (`baked_rest_bodies_stay_hidden_at_rest_on_their_faces`,
  `lightboard_notice_cell_ink_height_and_first_row_match_the_exe`).
- Planet/Channel/Loading 46 (capture-pinned row tops, emblem/frame faces,
  backdrop records).
- Residual recomp-B 65 (native shots, room/planet capture click aims,
  pixel probes) and shell-B 23 (baked chrome clips, double-click probe
  shapes).
- Waiting 47 across two ledgers (row pitch, caret, captions, frame states).
- Side social 26, shell-A 26, Result 21, residual-other 10, file-input 12,
  Playing 36 across seven ledgers.

Path forward: restore/re-baseline the rendered oracle scenes
(`docs/parity/rendered-oracle-status.md`), then close P2 rows by matched
frame comparison.

## P3 — static behaviour proof (386 rows)

Product tests waiting for a fresh exe static read or a stopped-state
watchpoint. Mostly wire handlers, state edges and negative gates: net core
50, file-input 39, residual recomp-A 30, recomp-B 58, waiting-shell 27,
room 14, side-shop 21, side-social 19. Example next steps: read the 4015
handler state branch, pin the 2009 dispatch, confirm the room-entry state
change after 2022, locate the network opcode consumer, and settle
`accept`/`reject` arms that currently rest on Memoryer names. These are
cheaper than P1 because each already names one exe function or offset.

## H1 — harness / self-tooling (96 rows)

Not product parity work:

- `input-drive` and CLI/root routing 43 (`backend_tests`, `drive_tests`,
  `log_tests`, `script_tests`, `x11_tests`, env/manifest/root rules).
- Provenance, doc generators, markdown/ledger checks 34.
- Shell synthetic fixtures and diagnostics 14 (`scene_pairs` docs,
  `paint_id` inventory, reachability ratchet, `probe_waiting_*`,
  `tt222_room_breathing_trail_diff`).
- Residual-other harness helpers 4, waiting shell diagnostics 3, room
  diagnostic 1.

These can be cleared by labelling them harness-only (or deleting
diagnostics that assert nothing); they should not carry parity claims.

## H2 — platform / ADR / policy (42 rows)

- Strict-parser and error-policy seams 23 in file-input plus 4 in
  residual-other (`oja55_rejects_broken_layouts`,
  `mid_table3_rejects_bad_anchor`, `ojn_parser_rejects_corpus_mutations`):
  our strict rejection is stronger than exe's unchecked reads. Needs a
  policy decision, not an exe match.
- ADR-0011 audio clock/device samples 3 in render-audio and 3 in playing
  screen (`song_clock_tracks_audio_time_and_drift`,
  `audio_position_totals_backend_samples_not_wall_time`).
- Cross-platform IME seam (`tier0_ime_composition_cancel_needs_a_context`,
  `text_events_reject_for_the_window_layer`).
- Embedded web/no-browser policy (`no_browser_engine_dependency_or_rendered_page_in_the_client`,
  `billing_and_gift_web_sheets_stage_only_their_bound_chrome`,
  `web_spec_leaves_non_web_channel_and_itemshop_surfaces_unchanged`).

## Suggested first burndown order

1. **Room/Channel shell transitions and fallback chrome** (P1 ~50 rows):
   pin the real Room-entry trigger after 1004/1005, 2005 insert, 2022
   state change, and 2003 slot/filter; then replace flat fallback rows and
   Back keyboard rules.
2. **Dialog frame-state stand-ins** (P1 across options/planet/waiting):
   one stopped-state per-sheet rest/hover/press capture closes the repeated
   stand-in rows.
3. **Playing fallback anchors/timers** (P1 28 rows): `paint_shows_score_combo_and_word`,
   receptor/burst intervals, cap highlight, outro end-event.
4. **Format fallbacks** (P1 5 rows): order-slot map, stage-arm variants.
5. **P3 static batch**: clear the named one-function reads in net-core,
   recomp-A and waiting-shell before touching P2 captures.
