# Playing test audit — `o2jam-game` simulation (175 tests)

Scope: every `#[test]` under `crates/o2jam-game/src` (`chart.rs`,
`chart_replay.rs`, `effect_state.rs`, `lane_effect.rs`, `lib.rs`,
`peer.rs`, `rating_sink.rs`). Fresh REA reads against `OTwo.exe` 7.55
sha256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.

Evidence legend (fresh reads this audit):

- `EV_SCORER` = `ev_d032553f0a4584b6eea5398f538c8c0bb75c8653f68cc69e62e1f98e18fa86c5` (`FUN_00570510`, `FUN_00576540`, `FUN_00575fa0`, `FUN_00570260`, `FUN_00570f90`, `FUN_00540a80`/`a20`/`9f0`, `FUN_00541620`, `FUN_00578110`, `FUN_00571d60`)
- `EV_SCORER_ASM` = `ev_9b04a5239c82e303b7b667fb4dd9ec03eda97648b870cbe3d3924d18fd7adaf5`
- `EV_SET` = `ev_b2f8726ccca118910b9b4ff1c275c2b2cf441f0d479f3299c7b204439d8b7d5d` (setter family)
- `EV_DISP` = `ev_dd250fed5cda2c2548bdde47dea4ebac5928510d9505a3c940dcf8fb1c1db195` (`FUN_0056e170`, `FUN_005703f0`, `FUN_0055fa20`, `FUN_0055f470`, `FUN_004c4dd0`, `FUN_004c22c0`, `FUN_005602a0`, `FUN_0056f900`, `FUN_0056ffa0`)
- `EV_LANE` = `ev_35b5ddd9df413af484645fbb9ae252a0bac98c3069f1df86b75772b8b366b8ac` (`FUN_00571c30`, `573940`, `573a10`, `574330`, `495110`, `436360`, `52dba0`, `52b9b0`)
- `EV_PEER` = `ev_de33012dddaeacbdb445880fd2e79e0744b839a26e5d88e4486faecf9b8ec599` (4015 handler assembly)
- `EV_LIST` = `ev_447f1c8d5f11f5ad447aa0a3a09af5d328921c50ae075d6e3b089dc7996db6ce` (`FUN_00578990` insert, `578db0`/`579590` iterator, `FUN_005772f0` expiry)
- `EV_NODES` = `ev_2a81697b589c6ea84815ef334fe0a5f015a05d495b2676db8c8cb97aa760bf92` (list node allocation/insert)
- `EV_RELAY` = `ev_13645089b679e02a5f6d6e14140f5941683eb73ad4045ae3ab14a7847d12d686` (`FUN_0056ddf0` relay, palette builders)
- `EV_BAND` = `ev_035f0d5c07104dddbd791f8f1ea99b08afec562588f628f91d442a4a6e33ffdb` (band heads/bodies, display caps)
- `EV_TABLE` = `ev_48652ffecac590e53f1e31f0d339856bd01b909195f1b449d16d2180c5bfea3d` (pose table bytes)
- `EV_INIT` = `ev_bc7f37d96bb314d65921f468c011a15b613dd9f5265b5e052fc78b85ae8e6dab` (stat init/setters)
- `EV_EARN` = `ev_0ce32462177458743294513715a138aa9b24eb1cb2ce7079db525552bed6bd99` (`FUN_0058e2d0` earn packet)
- `EV_CONST` = `ev_de95f455fae63e348e646383d2079b865f9534dcb3e9d97b1ca252f7b0d9cd72` (grade f64 constants)
- `EV_TRUNC` = `ev_cefd14e77bd5612e6e6afad1fa94d7ca96f01b35bb98ca7241292d5c79f5bd44` (OR 0xc00 before FISTP)
- `EV_FISTP` = `ev_984ddf2331a103b3c5a4d1e4f17187f4fed3c14bce85c6af2c4e954801c286ca`
- `EV_CALL571` = `ev_bc99a170c2d456c8d7240038290eb2e01c8e70fdb502a498c82f1ea6f569efac` (call site `0x571e42`: setup passes type-2 mode as `FUN_00571c30` arg 1)
- `EV_5FA20` = `ev_dd250fed…` (4015 handler in `EV_DISP`)

## `chart.rs` (9)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `backing_onsets_name_the_song_music_at_its_chart_times` | `FUN_00571d60` stores kinds 9+ in `+0x504` (`EV_SCORER`); autoplay scan `FUN_005763d0` dispatches due backing records, file `0x1763d0`, ev_17a908d02cb74587e554d82ffad1f893f54e8cf53a00dcba0320c8b09e07cf39 | FIXED TEST | Assertion no longer compares `ms_at_tick` with itself; independent 2400 ms (240000/100) and sample 1 oracle, comment cites both exe reads. |
| `build_level_chart_splits_lanes_from_backing` | `FUN_00571d60`: kind 2..8 lane arm, kind >=9 backing; payload low12-1, high word flags; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `tempo_map_applies_bpm_and_meter_overrides_in_order` | `FUN_00571d60` kind-1 per-slot changes / kind-0 tick length `floor(v*192.0+0.5)` in double (exact bit +0.0 -> 1.0 -> 192; first payload float only); step computed in double from f32 BPM then f32 store (`0x572219`-`0x57222b`); measure time `f32` accumulation (`240000/BPM` or kind-1 tick-fill delta), tick times `f32` floor; ev_c008f77e…, ev_318b6a12…, ev_d6130ef1…, `EV_SCORER` | FIXED CODE | Model uses `MeterChange.tick_length`; kind-0 shifts next measure tick base only; `ms_at_tick`/`tick_at_ms` walk per-tick kind-1 steps with f32 accumulation and floor. Test asserts `meter_tick_length_at(192)==Some(144)`, times 2400/3600 ms. |
| `kind0_zero_value_uses_the_192_tick_default` | kind-0 zero loads 1.0 (`0x172462`-`0x17247d`), ev_c008f77ee08d23644ab39734925f0f0c8f6710717a96cffb048a723b3c3e9c13 | FIXED CODE | New test: zero float -> 192 tick length, tick 192 = 2000 ms at 120 BPM. |
| `kind0_reads_only_the_first_payload_float` | `FUN_00571d60` reads `*local_a50` only; `EV_SCORER` | FIXED CODE | New test: second payload float ignored; 0.75 -> 144. |
| `kind0_minus_zero_and_negative_follow_bit_and_low16_rules` | `0x572462`-`0x5724d6`: exact-bit +0.0 check; floor + low 16 bits of FISTP dword; ev_c008f77e…, ev_d6130ef1… | FIXED CODE | New test: `-0.0` -> 0 ticks; `-0.1` floors to -19 then low16 = 65517. |
| `kind0_product_is_computed_in_double_not_f32` | kind-0 product `FMUL double 192.0` + `FADD double 0.5` at `0x57248b`/`0x572491`; ev_c008f77e…, ev_318b6a12…, ev_d6130ef1… | FIXED CODE | New test: f32 bits `0x3b2aaaaa` -> double 0.99999997 -> floor 0 ticks (f32 path would give 1). |
| `kind1_mid_measure_change_walks_each_slot_block` | kind-1 slot loop `0x572579`-`0x572716` updates step per slot; events `[0,240,0,0]`; ev_c008f77e… | FIXED CODE | New test: tick 48 = 499, tick 96 = 749; inverse `tick_at_ms(749) == 96`, `tick_at_ms(750) == 96`. |
| `ms_at_tick_uses_f32_accumulation_and_floor` | exe `FADD float` + floor helper (`0x5720d6`-`0x57232e`), ev_d6130ef1… | FIXED CODE | New test: 120 BPM tick 2 = 20 (not 21); 140 BPM tick 384 = 3428 (not 3429). |
| `tick_step_uses_double_product_for_f32_bpm` | step double product/division then f32 store `FLD/FMUL 192.0/FDIVR 240000/FSTP` (`0x572219`-`0x57222b`), ev_c008f77e…, ev_318b6a12… | FIXED CODE | New test: BPM 102.3 step bits 0x414380e0, tick 137 = 1674 ms, inverse tick_at_ms(1674) = 137. |
| `ms_at_tick_accumulates_whole_measures_first` | `FUN_00571d60` `240000/BPM` measure and `240000/(BPM*192)` tick step; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `tick_at_ms_inverts_ms_at_tick_at_measure_and_half_measure` | seam pure inverse of `ms_at_tick`; `FUN_00571d60` constants `EV_SCORER` | CONFIRMED | Marked seam. |
| `tick_fraction_at_ms_is_zero_on_a_tick_boundary_and_half_mid_tick` | `FUN_0056e170` case 8 height fraction; `EV_SCORER` | CONFIRMED | Comment cites case 8 and rounded-boundary model. |
| `tick_at_ms_follows_a_bpm_change` | `FUN_00571d60` kind-1 tempo change; measure base uses `local_a5c - local_310` accumulated tick delta (`0x57271b`-`0x572727`/`0x572ad1`), floor at `0x5720d6`-`0x57232e`; ev_c008f77e…, ev_318b6a12…, ev_d6130ef1… | FIXED CODE | Expected tick-288 time 2500 -> 2499; added tick-384 = 2999 (120->240 BPM measure 1 delta 999.9856) and inverse tick_at_ms(2999) = 384. |
| `hit_onsets_convert_ticks_through_tempo_map` | `FUN_00571d60` slot tick/ms array; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `build_level_chart_ignores_empty_and_unaligned_slots` | seam parser tolerance; `FUN_00571d60` zero skip + kind-1; `EV_SCORER` | CONFIRMED | Marked seam; negative-measure rejection is seam-level. |

## `chart_replay.rs` (2)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `replay_uses_chart_onsets_and_ignores_backing_notes` | seam replay plan over `FUN_00571d60` chart times; `EV_SCORER` | CONFIRMED | Marked seam; cites backing kind rule. |
| `replay_keeps_the_chart_identity_for_evidence` | seam metadata helper; `EV_SCORER` | CONFIRMED | Marked seam. |

## `effect_state.rs` (12)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `wire_word_splits_id_gate_and_catalog_bytes` | `file 0x1602a0` `FUN_005602a0` id low28, gate high-nibble zero, catalog +10/+0xb; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `merge_updates_gate_only_and_appends_new_ids` | `FUN_005602a0` find-or-append, gate-only update, id 0 never appends; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `type3_switch_pins_the_swapped_last_pair` | `file 0x16f900` `FUN_0056f900` switch 5/6/7/9/10/0xb -> 1/2/3/4/6/5; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `type2_switch_pins` | `file 0x16ffa0` `FUN_0056ffa0` switch 2/3/4 -> 1/2/3; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `type3_scan_stops_at_first_type3_entry` | `FUN_0056f900` / `FUN_0056ffa0` first catalog-type match; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `scans_respect_the_gate_word` | gate word `+4` zero latches 0 and ends scan; `FUN_0056f900`/`ffa0` `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `pose_row_switch_pins` | `file 0x12b9b0` `FUN_0052b9b0` switch 0xf/0x10/0x11/0x12 -> 4/1/3/2; `EV_LANE` | CONFIRMED | Added exe-site comment. |
| `pose_table_rows_match_the_exe_bytes` | VA `0x64c770` bytes `EV_TABLE` | CONFIRMED | Added byte evidence. |
| `mode_band_head_edges_pin` | `file 0x16eca0` `FUN_0056eca0` band gate (0xf0, 0xcc..=0x113, 4/5/6 unbanded); `EV_BAND` | CONFIRMED | Added exe-site comment. |
| `mode_band_body_spans_pin` | `file 0x16eea0` `FUN_0056eea0` clamps; `EV_BAND` | CONFIRMED | Added exe-site comment. |
| `display_level_and_item_effect_word_pin_the_song_setup_chain` | `FUN_00414bc0`/`415e20`/`415fd0`/`4189b0` and `FUN_0056f900`; `EV_BAND`, `EV_DISP` | CONFIRMED | Marked seam; caps/registry inputs absent in shell. |
| `chart_sample_ids_never_produce_lane_states` | negative read `FUN_00571d60` bit-26 slot table + `FUN_0056f900`/`ffa0` equipped scans; `EV_SCORER`, `EV_DISP` | CONFIRMED | Comment cites both fresh reads. |

## `lane_effect.rs` (24)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `mirror_reverses_seven_lanes` | `file 0x171c30` `FUN_00571c30` mode1/nonzero modifier writes `6-i`; `EV_LANE` | CONFIRMED | Added exe-site comment. |
| `mirror_is_its_own_inverse` | same reversal arm; `EV_LANE` | CONFIRMED | Added exe-site comment. |
| `full_shuffle_keeps_a_permutation` | `file 0x173940` `FUN_00573940` identity + `rand%width` swaps; `EV_LANE` | CONFIRMED | Added exe-site comment. |
| `full_shuffle_matches_fixed_draw_golden` | `FUN_00573940` golden draws; `EV_LANE` | CONFIRMED | Added exe-site comment. |
| `narrow_shuffle_zero_width_panics_on_width_division` | `FUN_00573a10` divides by width `+0x82c`, no zero guard `EV_LANE`, ev_4f0fbcb0b9e23b8b49036f2a78cd5a29f4a451dec214efdda44bdb8c4ec100ce | FIXED CODE | Renamed from `narrow_shuffle_with_zero_width_stays_identity`; zero-width guard removed; test asserts the panic message is the width remainder division. |
| `narrow_shuffle_leaves_slot_one_untouched` | `FUN_00573a10` writes slots 0/2/3 only; `EV_LANE` | CONFIRMED | Comment notes exe slot 1 is unwritten caller memory; model identity placeholder unused. |
| `narrow_shuffle_stays_a_permutation_of_four_slots` | `FUN_00573a10` swaps; `EV_LANE` | CONFIRMED | Added exe-site comment. |
| `destination_returns_none_outside_the_table` | seam table lookup | CONFIRMED | Marked seam. |
| `remapped_chart_moves_hits_through_the_map` | seam model of `FUN_00574330` reinsertion; `EV_LANE` | CONFIRMED | Marked seam. |
| `remapped_chart_keeps_uncovered_lanes_in_place` | seam table lookup | CONFIRMED | Marked seam. |
| `mirror_ring_reverses_without_randomness` | catalog row 1495 kind 2 -> `FUN_0056ffa0` type-2 mode 1 -> `FUN_00571c30` mode 1/7KEY reversal (`EV_LANE`, `ev_dda9185d…`) | CONFIRMED | Added catalog `ring_kind`/`type2_mode` assertions; data-gated catalog read test pins row 1495 kind 2. |
| `random_ring_shuffles_once_for_the_chart` | catalog row 1499 kind 3 -> type-2 mode 2 -> full shuffle `FUN_00573940` once at chart load (`EV_LANE`); `FUN_00574330` returns unless stack arg == 3 (`0x574374 CMP/JNZ`, `ev_16ed5f7f…`; caller pushes type-2 mode at `0x572c33`, `ev_a31fcadb…`, `ev_632dc2e0…`, `ev_d7bfec3f…`) | CONFIRMED | Exe fact corrected: Random mode 2 never enters the planner; test asserts `!reshuffles_each_measure()`. Only Panic mode 3 rebuilds per measure. |
| `hidden_ring_leaves_lanes_straight_through` | catalog row 1503 kind 5 -> `FUN_0056f900` mode 1; lane identity `EV_LANE` | CONFIRMED | Mapping settled from shipped row byte +10; test asserts kind 5/mode 1. |
| `sudden_ring_leaves_lanes_straight_through` | catalog row 1507 kind 6 -> `FUN_0056f900` mode 2; lane identity `EV_LANE` | CONFIRMED | Mapping settled; test asserts kind 6/mode 2. |
| `dark_ring_leaves_lanes_straight_through` | catalog row 1511 kind 7 -> `FUN_0056f900` mode 3; lane identity `EV_LANE` | CONFIRMED | Mapping settled; test asserts kind 7/mode 3. |
| `reverse_dark_ring_leaves_lanes_straight_through` | catalog row 1519 kind 9 -> `FUN_0056f900` mode 4; lane identity `EV_LANE` | CONFIRMED | Mapping settled; test asserts kind 9/mode 4 (effect sub-object paint stays OPEN in live-1 row 74). |
| `panic_ring_rebuilds_a_fresh_shuffle_each_measure` | catalog row 1515 kind 4 -> type-2 mode 3 -> planner gate `0x574374` passes -> full shuffle rebuild every plain measure `FUN_00573940` (`EV_LANE`, `ev_16ed5f7f…`, `ev_a31fcadb…`, `ev_73068d57…`) | CONFIRMED | Mapping settled; Panic is the only ring that enters `FUN_00574330`. |
| `modifier_byte_two_builds_the_full_shuffle` | `FUN_00571c30` arg1 = type-2 mode (`EV_CALL571`), mode 2/3 + byte2 = full, mode0 identity; `EV_LANE` | FIXED CODE | Added `lane_map_for_setup` full branch; test rewritten to pin mode dependence. |
| `modifier_byte_zero_builds_the_narrow_table` | `FUN_00571c30`: mode2/3+byte0 narrow, mode1+byte0 swap 0/3, mode1+other mirror; `EV_LANE`, `EV_CALL571` | FIXED CODE | Added setup function and assertions for narrow/swap/mirror arms. |
| `unknown_modifier_byte_plays_straight_through` | `FUN_00571c30`: mode 0 identity regardless modifier; mode2/3 unknown modifier leaves buffer (model identity OPEN); `EV_LANE` | FIXED CODE | Test now pins the exe mode-0 identity arm; mode2/3 unknown arm noted OPEN in comment. |
| `every_ring_lists_exactly_once_in_catalog_order` | shipped `Itemdata_Korea.dat` consumable rows 1495/1499/1503/1507/1511/1515/1519 -> kinds 2/3/5/6/7/4/9 (`Itemdata_Korea.dat`, local read 2026-12-11) | FIXED TEST | Order fixed to catalog row order (Panic before ReverseDark); data-gated catalog assertion added. |
| `measure_index_groups_ticks_by_192` | `FUN_00571d60` 0xc0 ticks per measure; `EV_SCORER` | CONFIRMED | Marked seam with evidence. |
| `reshuffle_rebuilds_every_plain_measure` | `FUN_00574330` zero-flag measure rebuild; `EV_LANE` | CONFIRMED | Added exe-site comment. |
| `reshuffle_shares_one_map_across_a_hold_span` | `FUN_00574330` flagged-run shared map; flag builder extends hold run by one measure (`EV_LANE`, ev_4f0fbcb0…, ev_90051fa1…) | FIXED CODE | `MeasureReshuffle` now models `effective = raw || previous_raw`; following plain-flag measure shares span map; next plain measure rebuilds. Test updated. |

## `lib.rs` (91)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `chart_sorts_notes` | seam model sort; loader ascending `FUN_00571d60` `EV_SCORER` | CONFIRMED | Marked seam. |
| `windows_judge_verified_7_55_tiers` | `FUN_00576540` windows <7/<19/<26; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `note_scan_arming_constants_pinned` | `FUN_00575fa0`/`FUN_00576540` constants; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `score_combo_breaks_on_bad_and_miss` | `FUN_00570510` combo/max/combo-1; `EV_SCORER` | FIXED CODE | Fixed max word to `combo-1` (stored `+0x397c`); test updated (max 1). |
| `pill_saved_bad_scores_cool_base_and_freezes_combo` | `FUN_0056e170` Bad pill arm calls scorer tier 4 (Cool); `EV_DISP`, `EV_SCORER` | FIXED CODE | Pill-saved Bad now runs full Cool arm (Cool count, +1 combo, Cool base, max step); test assertions updated. |
| `pill_stock_caps_at_five` | dispatcher `<5` / `<1` guards; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `pill_saves_combo_from_bad_only` | dispatcher Bad pill Cool arm, Miss pill-less; `EV_DISP`, `EV_SCORER` | FIXED CODE | Combo after saved Bad now 2 and counts [3,0,0,1]. |
| `rated_uses_verified_score_bases` | `FUN_00570510` bases; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `rated_combo_breaks_without_pills` | `FUN_00570510` stored max `combo-1`; `EV_SCORER` | FIXED CODE | Expected stored max after one Cool corrected 1 -> 0. |
| `eight_seats_take_teams_a_through_h` | seam seat model; 8-slot guard `FUN_0055f470` `EV_DISP` | CONFIRMED | Marked seam. |
| `tied_team_totals_fall_back_to_the_lowest_team_id` | model assumption D26 (no exe comparator) | OPEN DEVIATION | Next step live relay capture of server win-flag byte with tied totals. |
| `vacated_seat_loses_team_and_total` | model helper; no room-leave handler read | OPEN DEVIATION | Next step trace S->C room leave/seat-clear into member table. |
| `clock_moves_forward` | seam host clock wrapper; ADR-0011 wall-clock note | CONFIRMED | Marked seam. |
| `sequencer_fires_in_time_order` | seam scheduler over `FUN_00571d60` times; `EV_SCORER` | CONFIRMED | Marked seam. |
| `cool_streak_grants_pill_every_fifteen_cools` | dispatcher Cool arm >14 grant resets streak, +1 pill; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `shop_earn_packet_feeds_wallet_and_game_with_the_same_pinned_words` | `FUN_0058e2d0` raw dual-target setters `EV_EARN`, `EV_SET` | FIXED CODE | `EarnTarget` keeps raw pill dword (no `MAX_PILLS` cap); test sends 9 and asserts 9. |
| `pinned_earn_flow_reaches_the_wallet_through_one_packet` | `FUN_0058e2d0` dual target + streak grant `EV_EARN`, `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `cool_streak_breaks_on_good` | dispatcher Good arm resets streak; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `jam_threshold_table_matches_verified_fifties` | `FUN_00570260` 400 entries `(i+1)*50`; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `jam_feeds_two_per_cool_and_one_per_good` | `FUN_00570510` feed calls `+2`/`+1`; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `jam_grants_level_without_resetting_progress` | `FUN_00570510` strict-greater grant; max word only on reset; `EV_SCORER` | FIXED CODE | `JamState` no longer updates max_level on grant; test expects max 0 until Bad/Miss. |
| `jam_resets_level_and_progress_on_bad` | `FUN_00570510` reset snapshot + clear; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `jam_resets_level_and_progress_on_miss` | `FUN_00570510` Miss reset; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `jam_level_progress_tracks_position_inside_the_level` | model over verified level/progress; `EV_SCORER` | CONFIRMED | Added comment. |
| `jam_level_span_matches_verified_threshold_step` | threshold step 50; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `jam_gauge_empty_shows_no_fill` | counters verified `EV_SCORER`; fill 0 projection | CONFIRMED | Removed stale OPEN marker after fresh read; zero fill follows zero progress. |
| `jam_gauge_cool_and_good_fill_toward_the_first_threshold` | counters verified; `FUN_004df5d0`/`FUN_004dfa90` read cumulative progress `% 50` over 50.0 (`ev_ab2b24a5…`, `ev_fff43e6f…`, `ev_811197d7…`) | CONFIRMED | `bar_progress`/`fill_milli` now the exe modulo fraction (3 -> 60 permille); comment updated. |
| `jam_gauge_bar_wraps_at_the_exact_threshold` (was `jam_gauge_full_bar_grants_only_past_the_threshold`) | `FUN_004df5d0`/`FUN_004dfa90` width = `trunc(width*(progress % 50)/50.0)`; at 50 progress `% 50 == 0` (`ev_ab2b24a5…`, `ev_fff43e6f…`, `ev_811197d7…`) | FIXED CODE | `fill_milli` used `progress - level*50` (1000 at exact threshold); exe bar word is `progress % 50` so exact 50 paints empty; fixed `JamState::bar_progress`/`fill_milli` and rewrote assertions (2 of next level -> 40). |
| `jam_gauge_bad_and_miss_clear_level_and_progress` | Bad/Miss reset `FUN_00570510`; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `jam_gauge_pill_saved_feeds_like_cool` | saved Bad Cool feed +2; `EV_DISP`, `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `rated_scores_jam_multiplier_on_cool_and_good` | `FUN_00570510` pre-feed level multiplier; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `rated_pill_saved_bad_feeds_jam_like_cool` | saved Bad Cool arm +2 and +1 combo; `EV_DISP` | FIXED CODE | Combo after saved Bad corrected 1 -> 2. |
| `ln_tick_cursor_start_pins_the_late_good_rule` | `FUN_00576540` late Good reseed; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `hold_span_rejects_empty_spans` | seam guard over paired span; `FUN_00571d60` `EV_SCORER` | CONFIRMED | Marked seam. |
| `bit_25_only_payload_marks_hold_head` | `FUN_00576540` head equality; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `bits_25_and_24_payload_marks_tail_not_head` | head equality rejects, bit-24 tail claims; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `bit_24_only_payload_marks_tail` | bit-24 tail test; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `bit_26_payload_marks_neither_head_nor_tail` | bit-26 only loader slot table; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `tap_payload_marks_neither_head_nor_tail` | zero payload; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `head_strike_uses_shared_strike_windows` | `FUN_00576540` key-down windows; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `cool_or_good_head_arms_hold_and_bad_does_not` | `FUN_00576540` arm gate Cool/Good; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `hold_tick_due_needs_armed_hold_and_open_span` | `FUN_00578110` strict span gate; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `tick_cursor_fires_once_per_six_tick_step_inside_the_span` | `FUN_00578110` cursor<=now, +=6; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `tail_strike_needs_a_cool_or_good_head` | `FUN_00576540` key-up `+0x864` cursor; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `tail_strike_rates_release_offset_vs_tail_time_then_disarms` | `FUN_00576540` key-up windows + cursor clear; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `tail_strike_keeps_the_hold_flag_and_bonus_ticking` | `+0x9f8` persists, cursor consumed; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `unjudged_record_expires_past_bad_window` | `FUN_005772f0` record+0x19<now; `EV_LIST` | CONFIRMED | Added expiry evidence. |
| `fresh_hold_bonus_holds_nothing` | init zeroes `+0x2158`; `EV_INIT` | CONFIRMED | Removed stale OPEN; cites init. |
| `hold_tick_grants_ten_bonus_points` | `FUN_00541620` +10; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `hold_bonus_accumulates_while_held` | `FUN_00541620` repeated +10; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `cool_streak_freezes_when_pills_full` | dispatcher skips streak increment at 5 pills; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `life_delta_sets_match_the_verified_switch_arms` | `FUN_00570f90` Easy/Normal/Hard deltas; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `unknown_difficulty_selects_no_life_set` | `FUN_00570f90` fallthrough no arm; `EV_SCORER` | CONFIRMED | Removed stale OPEN; cites fallthrough. |
| `bar_starts_full_on_every_difficulty` | init `+0x2150=1000`; `EV_INIT` | CONFIRMED | Added init evidence. |
| `cool_on_a_full_bar_clamps_at_1000` | `FUN_00540a80` positive clamp 0x3e8; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `hard_good_changes_nothing` | Hard Good delta 0; `EV_SCORER` | CONFIRMED | Removed stale OPEN; cites switch. |
| `easy_misses_drain_and_floor_at_zero` | Easy Miss -50 + adder underflow snap; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `life_bar_refills_on_cool_and_ends_at_zero` | scorer/adder clamps; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `dead_bar_ignores_further_deltas` | zero-life gate tier skip; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `normal_bar_drains_at_its_verified_rate` | Normal deltas; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `all_cool_total_tracks_the_jam_level_climb` | scorer/feed/grant order `FUN_00570510`; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `scorer_scores_the_granting_note_at_the_old_level` | score before feed/grant; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `grade_max_reference_ignores_the_26_unscored_records` | `FUN_004c22c0`: word26 base 5200; `EV_DISP` | FIXED CODE | Removed wrong zero guard at 26 (now 5200); word0 guard documented. |
| `grade_max_reference_scores_a_lone_note_with_first_level_bonus` | `FUN_004c22c0` trailing note; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `grade_max_reference_scores_a_full_group_with_its_level` | `FUN_004c22c0` full group; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `grade_max_reference_pro_rates_the_trailing_partial_group` | `FUN_004c22c0` full + trailing; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `grade_max_reference_stacks_full_group_bonuses` | `FUN_004c22c0` groups; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `grade_max_reference_base_scores_the_full_word_not_the_scored_split` | `FUN_004c22c0` full-word base; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `grade_max_reference_sits_above_a_live_all_cool_play` | `FUN_004c22c0` arithmetic equals live all-Cool for same word; `EV_DISP`, `EV_SCORER` | FIXED TEST | Replaced false "sits above" claim with same-word equality (27/51/52/76). |
| `grade_numerator_accumulates_per_judgement_at_zero_jam` | scorer bases; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `grade_numerator_tracks_the_jam_multiplier` | pre-feed level read; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `grade_reference_pins_the_full_word_base` | `FUN_004c22c0`; `EV_DISP` | FIXED CODE | Word26 expectation corrected 0 -> 5200. |
| `grade_thresholds_pinned_to_production_chooser` | `FUN_004c4dd0` constants/trunc `EV_DISP`, `EV_CONST`, `EV_TRUNC`, `EV_FISTP` | CONFIRMED | Added fresh constant/trunc evidence. |
| `grade_plate_stays_off_without_a_reference` | `FUN_004c22c0`/`4c4dd0`: word26 graded, word0 guard; `EV_DISP` | FIXED CODE | Word26 now Some(2) with score 200/ref 5200; word0 stays None. |
| `combo_at_top_arms_only_one_under_the_word` | chooser `0x77ee5c == 0x778a00-1`; scorer stores combo-1; `EV_DISP`, `EV_SCORER` | CONFIRMED | Added stored-word semantics comment. |
| `grade_mapping_selects_the_pinned_frame_at_band_boundaries` | chooser ladder + setter clamp; `EV_DISP`, `EV_CONST`, `EV_TRUNC` | FIXED TEST | Word26 end assertion changed None -> Some(2). |
| `score_at_exact_jam_levels_adds_the_pinned_bases` | `FUN_00570510` level bases; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `granting_note_scores_at_the_pre_feed_level` | `FUN_00570510` pre-feed score; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `bad_resets_the_jam_level_word_and_pill_saved_bad_feeds_it` | Bad reset + pill Cool arm; `EV_SCORER`, `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `grade_numerator_is_the_live_total_behind_the_snapshot` | scorer accumulates `+0x3980`; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `score_freezes_once_life_hits_zero` | zero-life gate freezes counters/score but combo moves; `EV_SCORER_ASM` | FIXED CODE | `Score::apply` now increments/resets combo dead; test rewritten. |
| `killing_miss_still_applies_its_accounting` | life nonzero at entry still counts Miss; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `rated_pill_saved_bad_takes_the_cool_life_delta` | saved Bad Cool arm; `EV_DISP`, `EV_SCORER` | FIXED CODE | Combo 1 -> 2, counts [2,0,0,18]. |
| `first_insert_becomes_the_end_marker_and_stays_pinned` | `FUN_00578990` insert-before-first; iterator end check; `EV_LIST`, `EV_NODES` | CONFIRMED | Removed stale OPEN; cites fresh list reads. |
| `walk_ends_at_the_end_marker_without_ever_reading_it` | iterator refuses container[1] before read; `EV_LIST` | CONFIRMED | Added exe-site comment. |
| `single_note_lane_sits_only_in_the_refused_end_marker_slot` | one-node list seeds on end marker; `EV_LIST` | CONFIRMED | Added exe-site comment. |
| `empty_lane_refuses_the_walk_at_the_seed` | empty sentinel refusal; `EV_LIST` | CONFIRMED | Added exe-site comment. |
| `scripted_tiers_yield_exe_score_combo_jam` | `FUN_00570510` scripted tiers; `EV_SCORER` | CONFIRMED | Added exe-site comment. |
| `jam_and_pill_thresholds_pinned` | thresholds `FUN_00570260` / dispatcher guards; `EV_SCORER`, `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `fifteen_cools_mint_one_pill_end_to_end` | Cool streak >14 grant; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `miss_penalty_floors_at_zero_below_eleven_points` | Miss `< 0xb` zero vs -10; `EV_SCORER` | CONFIRMED | Added exe-site comment. |

## `peer.rs` (8)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `life_write_stores_value_and_forwards_queue_event` | `file 0x15fa20` `FUN_0055fa20` discriminator 0 + queue `(0x12,0,slot,0)`; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `jam_write_stores_value_and_forwards_queue_event` | `FUN_0055fa20` discriminator 1 + queue `(0x12,1,slot,0)`; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `out_of_range_slot_writes_nothing_and_forwards_nothing` | `FUN_0055fa20` slot `< 8` early return (also skips rank loop); `EV_DISP` | CONFIRMED | Removed stale OPEN; cites slot guard. |
| `unknown_discriminator_writes_nothing_and_forwards_nothing` | `FUN_0055fa20` only 0/1 stats arms; rank loop separate; `EV_DISP` | CONFIRMED | Removed stale OPEN; notes rank loop still runs in same packet. |
| `rank_broadcast_delivers_each_byte_to_its_rank_holder` | `FUN_0055fa20` outer 8 x inner 8 notify `+0x217d`; `EV_PEER` | OPEN DEVIATION | Delivery sequence confirmed; `rank_rows` position-indexed snapshot is model-only -> next step rank-row widget consumer. |
| `rank_broadcast_prefers_the_global_byte_without_consulting_members` | global byte checked before member bytes each inner step; `EV_PEER` | CONFIRMED | Added exe-site comment. |
| `rank_broadcast_first_member_match_wins` | inner scan 0..8 breaks first match; `EV_PEER` | CONFIRMED | Added exe-site comment. |
| `life_levels_snapshot_reports_every_slot` | model snapshot over 8-slot stride 0x2190 table; `EV_DISP` | CONFIRMED | Added exe-site comment. |

## `rating_sink.rs` (29)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `cool_level_up_reports_gateway_jam` | `FUN_0056e170` case 1 // `FUN_00570510`; `EV_DISP`, `EV_SCORER` | OPEN DEVIATION | Routing confirmed; snapshot fields `0x77ee4e/60/80` writer timing untraced -> next step stopped-state read at grant send. |
| `cool_below_threshold_reports_no_jam` | strict-greater grant `FUN_00570510`; `EV_SCORER` | CONFIRMED | Removed stale OPEN; 24 Cools park at 48 < 50. |
| `good_level_up_reports_gateway_jam` | `FUN_00570510` + `FUN_0056e170`; `EV_SCORER`, `EV_DISP` | OPEN DEVIATION | Level-up routing confirmed; snapshot value word timing OPEN (same next step). |
| `solo_cool_level_up_queues_locally_and_never_on_the_wire` | `FUN_0056e170` `DAT_00778a50==1` local queue; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `bad_never_reports_jam_even_when_pill_saved_levels_up` | Bad arm ignores scorer return; pill Cool path grants; `EV_DISP`, `EV_SCORER` | FIXED CODE | Scenario now 25 Cools -> progress 50, saved Bad crosses to 52 (grants level 1) and still no report; Score pill path fixed. |
| `miss_sounds_only_under_the_battle_arm` | Miss arm needs `*(this+0xb54)==0`, `0x77ee84==2`, tail clear (`0x16e92d`-`0x16e948`, ev_25a7614d0dbde4b497c4c0427e09298be854a4fe2ecb9c168ad89d484ed02195); `+0xb54` live stopped read 0 and sole displacement store is the Vorbis codebook cleaner (`ev_2cea6721e56546d1d9fb324d1b3119dd9d7bff754b29ceeec2a456e46e627ea5`) | CONFIRMED | `+0xb54==1` arm is dead in 7.55 (no reachable song-object writer); model needs no input; comments updated. |
| `miss_never_reports_jam_and_resets_progress` | Miss scorer reset + no return; `EV_SCORER`, `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `sound_event_plays_its_payload_sample_and_reports_nothing` | case 9 -> `FUN_005703f0` sample low12-1, track lane+2; `EV_DISP` | CONFIRMED | Replaced stale OPEN marker with case-9 evidence doc; test assertions unchanged. The module-level sound note existed before this branch; helper doc now names the bit-26 branch. |
| `dispatch_sound_code_reports_no_server_payload` | case 9 sound-only; `EV_DISP` | CONFIRMED | Removed stale OPEN. |
| `hold_event_on_bad_or_miss_resets_combo_and_reports_nothing` | case 0xe clears `+0x3972` long combo only; `EV_DISP` | FIXED CODE | `handle_hold` now clears `long_combo`; test seeds helper and asserts plain combo untouched. |
| `hold_event_on_cool_keeps_combo` | case 0xe keeps non-Bad/Miss long combo; `EV_DISP` | FIXED CODE | Added long-combo seed/assertion over new field. |
| `cool_head_arms_hold_and_sounds_without_bookkeeping` | Cool head branch arms, sounds, no code14; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `hold_head_continues_combo_once_at_the_judge_arm` | Cool scorer arm plain combo +1; judge helper outside sink; `EV_SCORER` | CONFIRMED | Comment corrected: plain combo from scorer, judge helper seam noted. |
| `cool_tail_adds_exactly_one_combo_through_the_sink_helper` | scorer tail combo +1 + helper long combo +1/+10; `EV_DISP`, `EV_SCORER` | FIXED CODE | Sink tail now uses full scorer arm and helper; test asserts plain+long combo and bonus. |
| `good_tail_continues_combo_through_the_good_arm` | Good tail mirrors Cool; `EV_DISP`, `EV_SCORER` | FIXED CODE | Same fix; test asserts long_combo too. |
| `bad_tail_breaks_combo_only_through_the_bookkeeping_event` | Bad scorer resets plain combo; code14 clears long combo; `EV_DISP`, `EV_SCORER` | FIXED CODE | Test rewritten: plain combo 0 at rating, long combo 0 after hold event. |
| `hold_tick_bumps_combo_once_per_event_without_a_cap` | `FUN_00541620` increments long combo and +10, not plain combo; `EV_SCORER` | FIXED CODE | `run_combo_helper` moves long_combo; test asserts long_combo/points and plain unchanged. |
| `bad_head_sounds_with_bookkeeping_but_never_ticks` | Bad arm sound + code14 on hold bit; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `bad_tail_is_silent_with_bookkeeping` | Bad tail silent + code14; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `relay_miss_breaks_once_and_cool_starts_once` | `FUN_0056ddf0` selector state machine; `EV_RELAY` | CONFIRMED | Added exe-site comment. |
| `relay_bad_from_cool_side_is_silent` | Bad selector 2 enters Cool-side branch; `EV_RELAY` | CONFIRMED | Added exe-site comment. |
| `relay_bad_from_miss_side_stages_a_start` | Bad selector 2 from Miss side sends Cool pack; `EV_RELAY` | CONFIRMED | Added exe-site comment. |
| `relay_stays_silent_when_live_is_off` | `FUN_0056ddf0` mode gates; `EV_RELAY` | CONFIRMED | Removed stale OPEN; gate conditions cited. |
| `tail_kill_scores_miss_without_relay_sound_or_jam` | case 0x180 scorer tier 1 only; `EV_DISP` | CONFIRMED | Added exe-site comment; code also resets streak on live TailKill Miss arm. |
| `unknown_rating_word_and_code_are_silent` | case 1 arms only five words + code 5 no outcome; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `fifteen_cools_mint_one_pill_through_the_sink` | Cool arm >14 grant; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `paint_timing_and_nop_codes_report_nothing` | cases 2/16 sound on tail-clear; NOP/paint arms none; `EV_DISP` | FIXED CODE | `dispatch` now emits code 2/16 sound with track source; test rewritten for those arms. |
| `dispatch_judgement_matches_direct_use` | case 1 dispatch arm; `EV_DISP` | CONFIRMED | Added exe-site comment. |
| `jam_report_carries_post_grant_score_and_sequence` | 4014 builder fields `0x77ee4e/60/58/80`; `EV_DISP` | OPEN DEVIATION | Layout confirmed; snapshot writer timing and shared life/jam sequence cadence OPEN -> next step stopped-state reads + life-tick site. |

## OPEN items — next evidence steps

| test / code | OPEN behaviour | next evidence step |
|---|---|---|
| `lane_map_for_setup` mode2/3 unknown modifier arm | exe leaves caller buffer untouched | initialize/read the caller buffer in `FUN_00571d60`; then model that arm |
| `tied_team_totals_fall_back_to_the_lowest_team_id` | tie-break assumption D26 | live relay capture of server win-flag byte with tied totals |
| `vacated_seat_loses_team_and_total` | no room-leave handler read fresh | trace S->C leave/seat-clear into member table |
| `cool_level_up_reports_gateway_jam`, `good_level_up_reports_gateway_jam`, `jam_report_carries_post_grant_score_and_sequence` | 4014 snapshot globals `0x77ee4e/60/58/80` and shared sequence cadence | stopped-state read of the four words at the grant send; trace life-tick 4014 site |
| `rank_broadcast_delivers_each_byte_to_its_rank_holder` (`rank_rows`) | rank-row display storage is model-only | trace the rank-row widget consumer of holder `+0x217d` |
| Zero tick-length measure (kind-0 `-0.0`) tick space | exe advances measure time with zero tick advance; model `ms_at_tick`/`tick_at_ms` guard the non-advancing loop by returning the current base/measure start | add a per-measure time map (measure index -> f32 base) so zero-length measures keep time order |
