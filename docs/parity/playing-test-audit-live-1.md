# Playing `live_play_tests` audit — tests 1–79

Binary: `/home/arnim/scratch/run-full/OTwo.exe`, 7.55, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Fresh REA reads this lane (Ghidra 12.2 via REA); all evidence IDs below are
from this lane unless a row names an older ID explicitly.

Fresh evidence legend:

- `E_JUDGE` = `ev_d70792d42ef867a38ed3c3a6f1cfadad3054d85cd3a8ecbb2c0b70ba9c2b4a24`
  — judge `FUN_00576540` (VA 0x576540 / file 0x176540).
- `E_HELP` = `ev_2ebace552be107045cb871b8ca11d20d57ebaf49a77097a21d2f49a3b07b3446`
  — combo helper `FUN_00541620`, expiry scan `FUN_005772f0`, scorer `FUN_00570510`.
- `E_HELPERS` = `ev_c94575ffd272a501621f7bc5119d8fac72e56fde0c515846f370c6ac26f0711b`
  — sub-object helpers `0x540750`..`0x540a80` (life adder, counts, combo, score, jam, pill, streak).
- `E_SINK` = `ev_1b3807e0e351d397f3567181d731d9c161b0eeddd3a2a466ee1c957883021db2`
  — rating sink `FUN_0056e170`, pass scan `FUN_00575fa0`, hold-bonus scan `FUN_00578110`.
- `E_SCORER_ASM` = `ev_9b04a5239c82e303b7b667fb4dd9ec03eda97648b870cbe3d3924d18fd7adaf5`
  — scorer instruction listing (sub-object ECX setup, offsets).
- `E_LIFE` = `ev_4dcbe2552a32a41b2496606c718c3749afd4ae654a7ff85ed78b2930b4165f07`
  — difficulty switch `FUN_00570f90`, key-sound dispatch `FUN_005703f0`.
- `E_APP` = `ev_5c70c90e5321a86532bb669d91c13db61152deababc0454ee06a6539e0198fc1`
  — art applier `FUN_004e7850`, avatar builders `FUN_004e0b00`/`FUN_004e0bf0`.
- `E_TICK` = `ev_59ae8dd854e91dd25c4b3d8e971e87801afa8c516bf0d64e1264c338657bf9ac`
  — animation tick `FUN_0042f040`.
- `E_ORDER` = `ev_e741092293f1a99aa86cd85c4e9a4c23a589fcd0738d2275fc2158284e7572fb`
  — frame tick `FUN_00571060` (miss scan before hold scan), `FUN_00577920`.
- `E_LANE` = `ev_933dfb1db1534f695a64092dae590d6f9b59dc485e076afc955ac55737f39c3d`
  — note draw `FUN_0056eca0` (screen-y band cull), lane setup `FUN_00571c30`.
- `E_MAPS` = `ev_462df631e5cdd602a5cd33525359813944104ab28b512761677784069ed547ad`
  — shuffle builders `FUN_00573940`/`FUN_00573a10`, planner `FUN_00574330`.
- `E_PEER` = `ev_ccb92f860273f4c664a6dcaf4c503725acc43e536ee53a30ed774fc070f1f476`
  — 4015 handler `FUN_0055fa20` + Life/Jam setters `0x5410e0`/`0x5410c0`.
- `E_BP` = `ev_1e604117939bb245c62aee35187a29e93ce52ee221bf9659c3faa3ffe8859d7a`
  + `ev_23a9afc3e16b3a970fbbb63b9421a6924b175da3803e58cda6f3ea340b2c0ac8`
  — BP fill instruction bytes at `FUN_004ef920` and the 5.0 double at 0x64b310.
- `E_TABLE` = `ev_2e491a045dcfdcc1dfa40d9e2ebbaac9a1667f9ff4e4208bdd3fa804cf08dc11`
  — 4×7 lane x-origin table at VA 0x680038.
- `E_SONG` = `ev_6c9ce5e1f1e798c831bb3002360f5ff4ed22f247ac41dbd2af18781189f8b688`
  — song-end scan `FUN_00577630`.
- `E_HEAD_HELPER` = `ev_11194058c55962b71fffd2954344f15d4891fb0df89dbcb8635660b370be99c7`
  — judge hold-head arm call to `FUN_00541620` at VA 0x576d86.
- `E_BACKING` = `ev_17a908d02cb74587e554d82ffad1f893f54e8cf53a00dcba0320c8b09e07cf39`
  — autoplay backing scan `FUN_005763d0`.
- `E_BLIT` = `ev_65b4047ba26c9ad86fc7506ce2cef815dc2932644c1bb6c7323d21ba055b8173`
  — note blit `FUN_0056b730`.
- `E_RINGMAP` = `ev_621327cbe6245c04b614ffb1b63c06a80984454fbb5d94f7e000d44fb35c731c`
  — `FUN_0056f900` code-byte switch: 5->mode 1, 6->mode 2, 7->mode 3,
  9->4, 10->6, 11->5 at play `+0x12c`.
- `E_BANDS` = `ev_0ceb10dc23a977fc6bd2fcf6a839bca53295c611d80aacfe1fa8f1989b81b23e`
  — `FUN_0056eca0` mode bands: mode 1 `y<=240`, mode 2 `y>=240`, mode 3
  `204..275`.
- `E_0XE` = `ev_14ac3e61185fab21bd045d66dac4d7af0e3680d18c03e811311083b74c94f084`
  — sink case `0xe` zeroes only long-note counter `+0x3972`.
- Fresh song-end closure pass:
  `ev_d739eedf3a690f285440a91c44c1ab079f1bdd2f5998b5026a00e1cb55f1ac67`
  (chart loader `FUN_00571d60`, song-end scan `FUN_00577630`, song clock
  `FUN_00575d70`), `ev_c008f77ee08d23644ab39734925f0f0c8f6710717a96cffb048a723b3c3e9c13`
  (`FUN_00571d60` assembly: per-measure tuple list `+0x4f0`, final push
  `0x572b47`), `ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`
  (`FUN_00577630` assembly: drain `entry.tick < max(0, now_tick - +0x884)`,
  exhausted `+0x828 = 4` + sink event 10),
  `ev_37e02d82a642f10890faa5536842b798c48f0c003a0657247b08b975ad1f0333`
  (`FUN_0057a240` assembly: closing-node sentinel),
  `ev_70fb2357952ce3dd3cc0dfe61e46a0d56ddc1833db3da904ef711ba11ea06e4a` (read
  `0x64dcdc` = float `1.0e9`),
  `ev_b175249e849db61c10504a3a519936d6eea8b18c297049cd7f8184751fd706ba`
  (reset `0x5717c0`, setter `0x578020`, sink case 10 `+0x3c = 4`, Result
  entry `0x4c1b90`), `ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89`
  (`FUN_005702b0` assembly: `+0x884 = 0`), and
  `ev_9adb723ea06452412b53adb7c4cf2f7e43ee8aed2ba4bfc2ef399d2d70483519`
  (game tick `0x4ea8b0` -> `0x4eb0e0` 4016/phase 7 -> `0x477990`
  CStateResult).

## Rows

| # | test | exe site + evidence IDs | verdict | change note |
|---:|---|---|---|---|
| 1 | `capture_pins_rewrite_staged_hud_anchors_when_the_playing_sprites_are_staged` | capture-pinned #843 offsets; no exe-static offset site | OPEN DEVIATION | comment moved above `#[test]` and marked OPEN with next step. |
| 2 | `jam_bar_shell_inks_the_pinned_rect_when_staged_art_is_present` | capture-pinned JAM bar offset; no exe-static offset site | OPEN DEVIATION | comment moved and marked OPEN. |
| 3 | `life_band_paints_orange_ink_inside_the_pinned_rect` | capture-pinned life-band +7 offset; no exe-static offset site | OPEN DEVIATION | comment moved and marked OPEN. |
| 4 | `jam_label_ink_lands_in_the_paired_rows_when_the_gauge_is_staged` | capture-pinned label offset; no exe-static offset site | OPEN DEVIATION | comment moved and marked OPEN. |
| 5 | `avatar_seat_flows_from_staged_cavatar_rect_not_map_avatar_constant` | `FUN_004da630` seat builder; older `ev_c1b3104f...` | CONFIRMED | comment moved above `#[test]`, live chain + seam kept. |
| 6 | `capture_pins_move_the_count_grid_and_time_bar_when_fields_are_staged` | capture-pinned tally/time-bar offsets; no exe-static site | OPEN DEVIATION | comment moved and marked OPEN. |
| 7 | `strike_rates_cool_on_exact_hit` | `FUN_00576540` <7 Cool; scorer `FUN_00570510` Cool +200; `E_JUDGE`, `E_HELP`, `E_SCORER_ASM` | CONFIRMED | comment with fresh evidence above `#[test]`. |
| 8 | `struck_notes_queue_their_samples` | sink Cool sound arm `FUN_005703f0`; `E_JUDGE`, `E_LIFE` (bit-24 clear) | CONFIRMED | comment with fresh evidence. |
| 9 | `expired_miss_queues_no_sound_outside_battle_mode` | expiry `FUN_005772f0`; sink Miss sound only mode 0x77ee84==2; `E_HELP`, `E_SINK` | CONFIRMED | comment with fresh evidence. |
| 10 | `battle_mode_expired_miss_queues_the_payload_cue_with_flags` | sink Miss arm battle sound; `FUN_005703f0`; `E_SINK`, `E_LIFE` | CONFIRMED | comment with fresh evidence. |
| 11 | `held_long_note_ticks_bonus_without_queueing_sound` | judge hold arm helper `0x576d86`; `FUN_00541620` no sound; `E_HEAD_HELPER`, `E_HELP` | CONFIRMED | comment with fresh evidence. |
| 12 | `backing_schedule_carries_payload_flags_to_the_pump` | autoplay `FUN_005763d0` -> sink case 2; `E_BACKING`, `E_SINK`; +4 ms lookahead untested | CONFIRMED | comment with fresh evidence; lookahead noted untested. |
| 13 | `strike_rates_good_on_early_hit` | judge <19 Good; scorer 100+5X; `E_JUDGE`, `E_HELP`, `E_SCORER_ASM` | CONFIRMED | comment with fresh evidence. |
| 14 | `strike_rates_bad_on_late_hit` | judge <26 Bad; scorer Bad +4, combo reset `0x540750(0)`; `E_JUDGE`, `E_HELP`, `E_HELPERS` | CONFIRMED | comment with fresh evidence. |
| 15 | `late_notes_rate_miss_on_advance` | expiry `now > at+25`; sink Miss scorer tier 1; `E_HELP`, `E_SINK` | CONFIRMED | comment with fresh evidence. |
| 16 | `life_difficulty_selects_the_verified_drain_rate` | switch `FUN_00570f90` Easy −50 / Hard −30; adder `0x540a80`; `E_LIFE`, `E_HELPERS` | CONFIRMED | comment with fresh evidence. |
| 17 | `selected_life_deltas_refill_on_cool` | Normal Cool +2 / Miss −40; `E_LIFE`, `E_HELPERS` | CONFIRMED | comment with fresh evidence. |
| 18 | `unknown_life_difficulty_keeps_the_current_set` | switch `FUN_00570f90` no default arm; `E_LIFE` | CONFIRMED | comment with fresh evidence. |
| 19 | `life_read_reports_the_painted_bar_word` | life word `+0x3970` via `0x540a80`; `E_HELP`, `E_HELPERS` | CONFIRMED | comment with fresh evidence. |
| 20 | `empty_press_skips_the_note_click_burst_without_rating_a_note` | judge code-9 emit; sink case 9 sound `FUN_005703f0`, no scorer, no event 100; `E_JUDGE`, `E_SINK`, `E_LIFE` | CONFIRMED | comment with fresh evidence (QA: code-9 burst statically absent). |
| 21 | `nearest_note_wins_in_lane` | judge nearest before/after compare; `E_JUDGE` | CONFIRMED | comment with fresh evidence. |
| 22 | `paint_shows_score_combo_and_word` | `FUN_0050d2d0` right-aligned score ladder with strip table `0x67e120` row 0 (`right_x=0xd0`, `y=0x23a`): `ev_e9644f1733fc1a07a76182ec26aa5ec6100aff3f5a931d64ba246b7e9fb4a1ab`, `ev_3b311c0ce59ca8b214d46189c167107bd93a4bd832a9862055e3cb72dcc21fe2`; word control pass `FUN_004e85f0` solo origin `(0x7d,0x172)` with table `0x64aa3c`: `ev_6683ea20c99939a43097d60c4c69bc46e8be092a16b6949f85ce6e8975251ca1`, `ev_6bbea6ad556c084404160d665f64dc3f1420f2512804d3060c5b5882ac9fb33d`; combo box A45 | FIXED CODE | Fallback score now right-aligns at the exe strip-table origin (ladder offsets, +2 digit-1 nudge), combo uses the strip-table origin, word fallback centres on the exe solo control origin; test asserts exact `JUDGEMENT_WORD_CONTROL_NATIVE = (0x7d,0x172)` and uses native 800x600 probes. Fallback ink colours stay ADR-0003. |
| 23 | `jam_fill_width_scales_verified_progress_to_width` (was `jam_fill_rows_scales_verified_progress_to_height`) | `FUN_004df5d0`/`FUN_004dfa90`: rect width = `trunc(width * (jam progress % 50) / 50.0)`, double 50.0 at `0x64ad80`; `ev_ab2b24a580b8b7904ea16269472ba7380f4d96a8a9f1414c2a92dc9eafa44efc`, `ev_fff43e6f059f1a3aebb6d7d4fbc2ed52f6ce758d3111f269df3fd62a88d5d2e5`, `ev_811197d701d1be0f47fefa908eef3e366c363d2d12d2c7aabbef8b43afee72b3` | FIXED CODE | Shell painted a vertical bottom-up row fill of `level_progress`; exe fills both edge gauges left-to-right by width from cumulative progress `% 50` (so exactly 50 wraps empty). Replaced `jam_fill_rows` with `jam_fill_width`; fallback and staged painters fill horizontally; bottom bar left unfilled. |
| 24 | `note_click_oja_frames_stage_the_hit_burst` | `FUN_004e7850` Note_Click bare `.oja` arm; `E_APP` | CONFIRMED | comment with fresh evidence; seam parser. |
| 25 | `playing_effect_jam_oja_frames_stage_the_jam_flash` | `FUN_004e7850` Playing_Effect_Jam bare `.oja` arm; `E_APP`; view interval `0x1e` (`FUN_0042ee70`, `ev_7903a772…`) | CONFIRMED | comment with fresh evidence; view interval pinned to exe ctor default 0x1e, old stand-in retired. |
| 26 | `avatar_ohm_and_jam_effects_animate_on_the_occupied_seat` | avatar builders mode 3/4; tick `FUN_0042f040`; `E_APP`, `E_TICK`; view interval `0x1e` (`FUN_0042ee70`, `ev_7903a772…`) | CONFIRMED | comment with fresh evidence; view interval pinned to exe ctor default 0x1e, old stand-in retired. |
| 27 | `jam_level_grant_flashes_the_staged_jam_effect` | EFFECTJAM Playing trigger untraced | OPEN DEVIATION | comment moved and marked OPEN (trigger only shop paint). |
| 28 | `long_note_effect_oja_rings_stage_the_hold_paint` | `FUN_004e7850` generic arm resolves stage-suffixed body, never literal `LongNote_Effect.oja`; `E_APP` | OPEN DEVIATION | comment marked OPEN; next implement generic stage arm. |
| 29 | `held_note_paints_the_staged_ring_frames` | same generic `LongNote_Effect` arm gap; `E_APP` | OPEN DEVIATION | comment marked OPEN; next stage-numbered body. |
| 30 | `hit_burst_ojt_stages_when_the_oja_arm_is_absent_or_corrupt` | `FUN_004e7850` two display-gate arms; `E_APP` | CONFIRMED | comment with fresh evidence; shell merges both arms. |
| 31 | `note_click_oja_burst_bypasses_the_white_column` | `Note_Click.oja` arm + shell burst slot; `E_APP` | CONFIRMED | comment with fresh evidence. |
| 32 | `packed_run_spans_land_as_one_centered_hit_burst_body` | live chain to `paint_staged_burst`; seam parser math | CONFIRMED | comment moved with live chain. |
| 33 | `jam_gauge_empty_shows_shell_without_fill` | no-archive fallback JAM gauge colours are ADR-0003; empty width at progress 0 matches the exe width fill (`ev_ab2b24a5…`, `ev_fff43e6f…`); level digit anchor now exe-pinned (`ev_4fc78cf7…`, `ev_88f5195b…`) | OPEN DEVIATION | remains OPEN only for the no-archive fallback ink colours; next evidence step: stage `Jamgauge_*_bar.ojs` art and compare the filled gauge against a matched frame. |
| 34 | `jam_gauge_cool_and_good_fill_both_edge_bars` | +2/+1 jam feed pinned (`E_HELPERS`); exe width fill formula `ev_ab2b24a5…`, `ev_fff43e6f…`; fallback colours are ADR-0003 (bar anchors are the archive record rects) | OPEN DEVIATION | test pins the exe horizontal 16-column fill at progress 4; remains OPEN only for the fallback ink colours; next evidence step: stage the gauge shells and compare the fill ink against a matched frame. |
| 35 | `jam_gauge_grant_advances_level_digits_and_empties_fill` | level/progress feed + strict-greater grant pinned (`E_HELP`); fill formula `ev_ab2b24a5…`; level digit anchor `FUN_004e21c0` -> `FUN_0050d6b0`: solo base `0x1e`, one digit +0x55 (115), two digits tens 106 / units 132, y 0x73 (115), digit 1 +3 px (`ev_4fc78cf79a01d5a63edea9ecd49099fb4449884953311a05d02484f4b7edeef6`, `ev_88f5195b9e4a3d0310b7dcc034a303aade3c49aafc8b31985117ab644b3a52dd`, scorer writer `+0xe98` `ev_9f09338bd9e6137e35dd73b4a79ea427028e0b234a558213e7ede95287921bb7`) | FIXED CODE | Replaced the shell top-centre digit anchor with the exe two-slot anchor and pinned the slot table in the test (110/118 etc); test asserts exact `JAM_LEVEL_NATIVE_Y = 0x73`; fallback digit ink colour stays ADR-0003. |
| 36 | `jam_gauge_pill_saved_bad_feeds_progress_like_cool` | sink Bad pill arm scorer tier 4 jam +2 and combo +1 (`E_SINK`, `E_SCORER_ASM`) | FIXED TEST | combo expectation 15 -> 16; comment with fresh evidence. |
| 37 | `song_ends_when_the_measure_tick_list_drains` (was `finishes_after_tail_with_all_judged`) | `FUN_00571d60` per-measure list `+0x4f0` (`ev_c008f77e…`, `ev_d739eedf…`); song clock `FUN_00575d70` + `FUN_0057a240` closing-node `1.0e9` sentinel (`ev_37e02d82…`, `ev_70fb2357…`); `FUN_00577630` drains `entry.tick < max(0, now_tick - +0x884)` and sets `+0x828 = 4` + sink event 10 (`ev_f4eaae0f…`); `FUN_005702b0` writes `+0x884 = 0` (`ev_4b65c383…`); `FUN_0056e170` case 10 sets `+0x3c = 4` (`ev_b175249e…`). | FIXED CODE | Ported `MeasureTick`/`TempoMap.measure_ticks` in `o2jam_game` and staged song timing on `LivePlay`; rewrote test to stage a one-measure loader list (closing node ms 2000 / tick 192) and assert tick 192 not drained before 2000 ms, sentinel at closing-node ms 2000 ends the song even with the note unjudged (exe scan reads no pending state). Old `last + 1500` stayed false at 2000 ms (red), new passes. |
| 38 | `empty_chart_ends_on_the_first_active_tick` (was `empty_chart_never_finishes`) | Loader final push inserts closing measure-0 tuple `(0, 0, 0)` for a zero-record slice (`FUN_00571d60` `0x572b47`, `ev_c008f77e…`, `ev_d739eedf…`); first song-clock update consumes the sole tempo node and returns the `1.0e9` sentinel (`FUN_0057a240`, `ev_37e02d82…`, `ev_70fb2357…`), so `FUN_00577630` drains the list and emits event 10 -> `FUN_0056e170` case 10 `+0x3c = 4` (`ev_f4eaae0f…`, `ev_b175249e…`). | FIXED CODE | Staged the empty-chart closing entry on `LivePlay::set_song_timing` and flipped the guard: the first song-clock update at elapsed 0 ends the chart (old shell model returned false forever, red). |
| 39 | `release_strike_rates_the_armed_tail_exact_cool` | judge key-up tail + sink Cool (`E_JUDGE`, `E_SINK`, `E_HELP`); outro OPEN | OPEN DEVIATION | rating confirmed; 1.5 s finish window OPEN in comment. |
| 40 | `tier0_battle_hold_uses_the_exe_bit_masks_for_every_seat` | judge head/tail mask tests `FUN_00576540`; `E_JUDGE`, `E_HELP` | CONFIRMED | comment with fresh evidence. |
| 41 | `tail_judgement_is_one_shot_per_armed_cursor` | judge key-up cursor read/clear `+0x864`; `E_JUDGE` | CONFIRMED | comment with fresh evidence. |
| 42 | `release_tiers_the_tail_with_the_shared_windows` | judge key-up shared 6/18/25 windows; `E_JUDGE`, `E_SINK` | CONFIRMED | comment with fresh evidence. |
| 43 | `early_release_misses_the_tail_and_bonus_keeps_ticking` | judge tail Miss + head helper tick + hold scan; `E_JUDGE`, `E_HEAD_HELPER`, `E_SINK` | FIXED TEST | bonus ticks 1 -> 2 (head helper + scan tick). |
| 44 | `held_tail_never_expires_and_late_release_misses` | expiry scan cursor inert; judge tail Miss; `E_HELP`, `E_JUDGE` | CONFIRMED | comment with fresh evidence. |
| 45 | `hold_missing_head_kills_the_tail` | expiry tail kill `0x180`; sink `0x180` scorer Miss; `E_HELP`, `E_SINK`; outro OPEN | OPEN DEVIATION | counts confirmed; 1.5 s finish window OPEN in comment. |
| 46 | `bad_head_strike_kills_the_paired_tail` | judge Bad hold arm `0x180` + sink scorer Miss (`E_JUDGE`, `E_SINK`); outro OPEN | OPEN DEVIATION | core confirmed; 1.5 s finish window OPEN in comment. |
| 47 | `bad_hold_head_rates_the_tail_kill_miss_through_the_scorer` | sink `0x180` scorer Miss tier 1; `E_SINK`, `E_HELP`, `E_SCORER_ASM` | CONFIRMED | comment with fresh evidence. |
| 48 | `pill_saved_bad_hold_head_still_breaks_combo_and_kills_tail` | sink Bad pill arm scorer tier 4 counts Cool + plain combo (`E_SINK`, `E_SCORER_ASM`); sink `0xe` zeroes only `+0x3972` (`E_0XE`); tail-kill `0x180` scorer Miss resets plain combo | FIXED CODE | removed the code comment/code claiming `0xe` zeroes plain combo; combo 0 comes from the tail-kill Miss; counts [1,0,1,1] -> [2,0,0,1]. |
| 49 | `exe_bp_fill_top_pins_the_exe_rect_top_formula` | `FUN_004ef920` bytes + double 5.0 at 0x64b310; `E_BP` | CONFIRMED | comment with fresh evidence. |
| 50 | `fifteen_cools_mint_the_pill_that_fills_the_bp_gauge` | sink Cool/Bad pill arms; `E_SINK`; scorer tier 4 `E_SCORER_ASM` | CONFIRMED | comment with fresh evidence. |
| 51 | `miss_resets_the_cool_streak_before_the_pill_mint` | scorer Miss streak setter `0x540890`; `E_HELP`, `E_SCORER_ASM` | CONFIRMED | comment with fresh evidence. |
| 52 | `cool_tail_feeds_the_combo_helper_tick` | judge hold-head helper `0x576d86` + sink tail helper + scorer; `E_HEAD_HELPER`, `E_SINK`, `E_HELP` | FIXED CODE | head helper tick added in `strike_record`; bonus ticks/points (1,10) -> (2,20). |
| 53 | `bad_tail_with_pill_spends_the_pill_and_scores_cool_path` (was `..._but_breaks_combo`) | sink Bad pill arm scorer tier 4 (`E_SINK`, `E_SCORER_ASM`); 0xe resets long-note counter `+0x3972`, not plain combo | FIXED CODE | `rate_tail` uses scorer combo rules; test renamed; combo 0 -> 3, counts [2,0,1,0] -> [3,0,0,0]. |
| 54 | `release_without_armed_cursor_rates_nothing` | judge key-up cursor null branch; `E_JUDGE` | CONFIRMED | comment with fresh evidence. |
| 55 | `newest_same_lane_arm_overwrites_the_tail_cursor` | judge single per-lane cursor store; `E_JUDGE` | CONFIRMED | comment with fresh evidence. |
| 56 | `strike_tiers_at_the_exe_window_edges` | judge <7/19/26; expiry `at+25`; `E_JUDGE`, `E_HELP` | CONFIRMED | comment with fresh evidence. |
| 57 | `keyup_rates_only_the_armed_tail_and_leaves_other_heads_unjudged` | judge key-up cursor branch + hold ticks; `E_JUDGE`, `E_HEAD_HELPER`, `E_SINK` | FIXED TEST | bonus ticks 3 -> 4 (head helper tick). |
| 58 | `hold_bonus_ticks_only_while_armed_and_span_open` | hold scan strict span + head helper; `E_SINK`, `E_HEAD_HELPER` | FIXED TEST | ticks 1/2/2 -> 2/3/3, points updated. |
| 59 | `hold_bonus_needs_an_armed_hold` | hold scan armed gate; `E_SINK`, `E_HELP` | CONFIRMED | comment with fresh evidence. |
| 60 | `playing_tick_miss_fires_before_hold_bonus_at_edge` | `FUN_00571060` order: `FUN_00575d70` (miss scan `FUN_005772f0`) before `FUN_00578110`; `E_ORDER` | CONFIRMED | comment with fresh evidence. |
| 61 | `empty_tail_degrades_to_tap` | tap degradation seam; head/tail payload bits `E_JUDGE`; outro OPEN | OPEN DEVIATION | 1.5 s finish window OPEN in comment. |
| 62 | `lane_remap_moves_pending_and_view` | `FUN_00571c30` mirror row 6-i; `E_LANE` | CONFIRMED | comment with fresh evidence; seam. |
| 63 | `lane_remap_keeps_time_order` | `FUN_00571c30`; `E_LANE` | CONFIRMED | comment with fresh evidence; seam. |
| 64 | `sudden_curtain_shows_only_the_lower_half_from_the_240_line` (was `sudden_curtain_hides_notes_above_the_bottom_fifth`) | `FUN_0056eca0` 480-row canvas mode 2 >=240 (shell y>=244 at native); gate +0x17d4 zero and mode +0x12c nonzero; `FUN_0056f900` 6->2; `E_BANDS`, `E_RINGMAP` | FIXED TEST | uses exe_canvas_row scale and stages band mode/gate; test checks lower note kept, top note culled; renamed. |
| 65 | `hidden_curtain_keeps_notes_at_the_top` | `FUN_0056eca0` 480-row canvas mode 1 <=240 (shell y<=244 at native); gate +0x17d4 zero and mode +0x12c nonzero; `FUN_0056f900` 5->1; `E_BANDS`, `E_RINGMAP` | FIXED TEST | uses exe_canvas_row scale and stages band mode/gate; top note kept and y=360 note culled. |
| 66 | `sudden_curtain_culls_wide_note_head_overhang_past_its_lane_column` (was `hidden_curtain_...`) | `FUN_0056b730` blits lane sprite extent; no lane-column clip found; `E_BLIT`, `E_BANDS` | OPEN DEVIATION | shell lane-column clip deviation; comment corrected (no exe lane-column clip; mode 2 admits y=366). |
| 67 | `sudden_curtain_culls_overhang_while_the_neighbour_lanes_note_survives` (was `hidden_curtain_...`) | same; `E_BLIT`, `E_BANDS` | OPEN DEVIATION | shell lane-column clip deviation; comment corrected. |
| 68 | `reshuffle_rebuilds_every_plain_measure` | planner `FUN_00574330` per-measure flag array; `E_MAPS` | CONFIRMED | comment with fresh evidence. |
| 69 | `mirror_ring_flips_lanes_with_no_curtain` | `FUN_0056ffa0` kind 2 -> type-2 mode 1; `FUN_00571c30` mode 1 + 7KEY -> 6-i reversal (`ev_dda9185d…`, `E_LANE`); catalog row 1495 kind 2 | CONFIRMED | comment/assertions pin catalog ring_kind 2 + type-2 mode 1 + reversal; lane path sets no curtain. |
| 70 | `random_ring_shuffles_lanes_with_no_curtain` | `FUN_0056ffa0` kind 3 -> type-2 mode 2; `FUN_00573940` per-lane swap (`E_MAPS`); catalog row 1499 kind 3 | CONFIRMED | comment/assertions pin catalog ring_kind 3 + type-2 mode 2 + golden swap. |
| 71 | `hidden_ring_keeps_lanes_and_covers_the_bottom` | catalog row 1503 kind 5; `FUN_0056f900` kind 5 -> mode 1 (`E_RINGMAP`); lane order identity; band guard `hidden_curtain_keeps_notes_at_the_top` | CONFIRMED | mapping settled from shipped Itemdata row byte +10; test asserts kind 5 / mode 1 + curtain/lane seam. |
| 72 | `sudden_ring_keeps_lanes_and_shows_only_the_bottom` | catalog row 1507 kind 6; `FUN_0056f900` kind 6 -> mode 2 (`E_RINGMAP`); lane identity; band guard `sudden_curtain_shows_only_the_lower_half_from_the_240_line` | CONFIRMED | mapping settled; test asserts kind 6 / mode 2 + curtain/lane seam. |
| 73 | `dark_ring_keeps_lanes_and_shows_only_the_middle` | catalog row 1511 kind 7; `FUN_0056f900` kind 7 -> mode 3 (`E_RINGMAP`); lane identity | CONFIRMED | mapping settled; test asserts kind 7 / mode 3 + curtain/lane seam. |
| 74 | `reverse_dark_ring_keeps_lanes_and_covers_the_middle` | catalog row 1519 kind 9 -> `FUN_0056f900` code byte 9 -> mode 4 (`E_RINGMAP`); effect sub-object paint untraced | OPEN DEVIATION | mapping pinned (kind 9 / mode 4); effect sub-object paint is the remaining next step. |
| 75 | `panic_ring_shuffles_and_rebuilds_each_plain_measure` | catalog row 1515 kind 4 -> `FUN_0056ffa0` type-2 mode 3 -> full shuffle `FUN_00573940`; planner `FUN_00574330`; `E_MAPS` | CONFIRMED | catalog mapping pinned; test asserts kind 4/type-2 mode 3 + per-measure rebuild. |
| 76 | `modifier_byte_two_shuffles_without_curtain` | `FUN_00571c30` key-mode byte 2 (7KEY) -> `FUN_00573940`; `E_LANE`, `E_MAPS` | CONFIRMED | comment with fresh evidence; selector is room key mode. |
| 77 | `modifier_byte_zero_builds_the_narrow_table_without_curtain` | `FUN_00571c30` key-mode byte 0 (3KEY) -> `FUN_00573a10`; `E_LANE`, `E_MAPS` | CONFIRMED | comment with fresh evidence; selector is room key mode. |
| 78 | `unknown_modifier_byte_plays_straight_through` | `FUN_00571c30` identity arm; `E_LANE` | CONFIRMED | comment with fresh evidence. |
| 79 | `peer_stats_update_forwards_queue_event_and_stores_life` | `FUN_0055fa20` slot<8, kind 0/1, queue (0x12,kind,slot,0); `E_PEER` | CONFIRMED | comment with fresh evidence. |

## OPEN section — next evidence steps

0. **Settled since the audit**: row 23 JAM fill formula/orientation (FIXED CODE); rows 71–73 ring item -> catalog byte +10 kind 5/6/7 -> `FUN_0056f900` modes 1/2/3 (CONFIRMED). Remaining OPEN rows are unchanged below.

1. **HUD capture pins (tests 1–4, 6, 22)**: the +7 y life band, −7/+14 JAM
   bar, +29/+2 JAM label, tally grid, time-bar +4 and fallback word anchor
   are #843 capture pins, not exe constants. Next step: trace the exe
   `Playing1.opi` / `State_Playing.bnd` control placement arms and the
   fallback HUD word paint, then replace the capture offsets if they differ.
2. **JAM gauge no-archive paint (tests 33–35)**: the fill formula is now
   exe-traced (`FUN_004df5d0`/`FUN_004dfa90`: width =
   `trunc(width * (progress % 50) / 50.0)`, double 50.0 at `0x64ad80`,
   `ev_ab2b24a5…`, `ev_fff43e6f…`, `ev_811197d7…`); test 23 is FIXED CODE.
   The JAM level digit anchor is now exe-static (`FUN_004e21c0` ->
   `FUN_0050d6b0`, test 35 FIXED CODE). Fallback ink colours remain
   ADR-0003 (tests 33-34); the staged JAM word label origin is still OPEN
   (stage a matched `Jam_gauge_text.ojs` frame or pin its `.bnd` rect).
3. **EFFECTJAM Playing trigger (test 27)**: the writer sweep found only the
   shop paint caller. Next step: stopped-state watch on the Playing
   `EFFECTJAM` controls across a jam level grant.
4. **LongNote_Effect animated body (tests 28–29)**: `FUN_004e7850` resolves
   `LongNote_Effect` through the generic stage arm (`%s%d.%s` / `%s.ojs`),
   never the literal `LongNote_Effect.oja`. Next step: trace the
   `FUN_004189b0` gate arm and stage-numbered `.ojt` frames, implement that
   arm in `PlaySkin`, and re-pin the hold-ring guard.
5. **Song end with staged chart timing (tests 37–38 closed; tests 39, 45,
   46, 61 synthetic-only)**: The exe path is ported. `FUN_00571d60`
   builds the per-measure tuple list at `+0x4f0` (measure, ms, tick; one
   entry per measure 0..=last+1; skipped measures step `0xc0`; a zero-
   record slice still pushes the closing `(0, 0, 0)` at `0x572b47`).
   The song clock `FUN_00575d70` feeds the truncated `FUN_0057a240`
   interpolation to `FUN_00577630`, which drains entries while
   `max(0, now_tick - +0x884)` strictly exceeds the entry tick and sets
   `+0x828 = 4` + sink event 10 when exhausted. `FUN_0057a240` returns
   the `1.0e9` sentinel (`0x64dcdc`) once the closing node's ms is
   reached; `+0x884` is written 0 by `FUN_005702b0`; `FUN_0056e170`
   case 10 writes `+0x3c = 4`; `FUN_004ea8b0`/`FUN_004eb0e0`/`FUN_00477990`
   lead to 4016 and CStateResult. Shell: `TempoMap.measure_ticks` is
   built by `build_level_chart`, staged through `ScreenGame::set_chart_tempo`
   -> `LivePlay::set_song_timing`, and `is_finished` scans the list with
   the same closing-node sentinel; unstaged synthetic charts keep the
   legacy `last + 1500` fallback. Tests 39, 45, 46, 61 still run on bare
   synthetic `LivePlay` charts without staged timing (legacy outro note);
   next step: re-pin them with loader-shaped timing if their ledger rows
   are picked up.
6. **Curtain bands ported; item link, reverse-dark and lane clip still OPEN (tests 66–67, 71–74)**:
   exe `FUN_0056f900` maps code bytes 5/6/7 -> modes 1/2/3 and `FUN_0056eca0`
   culls on the 480-row canvas (mode 1 `y <= 240`, mode 2 `y >= 240`, mode 3
   `204..275`; native shell edges 244/244/207..280) only when gate `+0x17d4`
   is zero and mode `+0x12c` nonzero; the shell now uses those bands for
   Hidden/Sudden/Dark. Remaining OPEN: the ring item to code byte 5/6/7 link
   is data-side catalog byte +10 (tests 71–73 assert only the seam), `ReverseDark`
   (codes 9/10/11 -> modes 4/6/5 feed the untraced effect sub-object; next
   trace that paint), and the shell lane-column clip (`FUN_0056b730` blits the
   lane sprite extent with no exe lane-column clip; next stopped-state clip
   trace or drop the shell clip).

## Code and test notes

- `crates/o2jam-game/src/lib.rs`: confirmed scorer bug — the pill-saved Bad
  path ran the Cool branch (`FUN_00570510` tier 4) but counted Bad and left
  the plain combo frozen. Fixed to set the Cool count and bump the plain
  combo on the head path; updated the o2jam-game unit pins
  (`pill_saved_bad_scores_cool_base_and_continues_combo` renamed from
  `..._freezes_combo`, `pill_saves_combo_from_bad_only`,
  `rated_pill_saved_bad_feeds_jam_like_cool`,
  `rated_pill_saved_bad_takes_the_cool_life_delta`).
- `crates/o2jam-shell/src/playing.rs`: `strike_record` now runs the judge's
  Cool/Good hold-head combo-helper tick (`0x576d86`, +10 bonus); `rate_tail`
  uses the scorer's normal combo rules and only adds the Cool/Good helper
  tick. Updated ticks in tests 43, 52, 57, 58; counts/combo in 36, 48, 53.
- Removed the plain-combo zero from the Bad hold-head path: exe sink case 0xe zeroes only long-note counter +0x3972; the 0x180 tail-kill Miss resets plain combo +0x396a. Updated test 48 and code comments.
- Ported exe curtain bands (FUN_0056f900 code bytes 5/6/7 -> modes 1/2/3; FUN_0056eca0 y<=240 / y>=240 / 204..275) for Hidden/Sudden/Dark; renamed tests 64/66/67 and updated 65/71-74. ReverseDark stays OPEN (effect sub-object). The shell lane-column clip is marked a deviation in comments.
- Ported the exe song-end measure-tick list and transition:
  `crates/o2jam-game/src/chart.rs` adds `MeasureTick`/
  `TempoMap.measure_ticks` (loader `FUN_00571d60`: one `(measure, ms,
  tick)` entry per measure through the closing entry one past the last
  event record; empty slice -> `(0, 0, 0)`), and
  `crates/o2jam-shell/src/playing.rs` adds `LivePlay::set_song_timing`
  plus the exe `FUN_00577630`/`FUN_0057a240` list-drain predicate with
  the closing-node `1.0e9` sentinel (`EXE_TEMPO_SENTINEL_TICK`);
  `ScreenGame::set_chart_tempo` stages it and `restart_result_song`
  re-stages it on retry. Unit test
  `measure_tick_list_matches_the_loader_measure_tuples` pins the list.
- Updated out-of-slice pin `highway_tests::ln_tick_cursor_gates_bonus_ticks_through_advance` for the judge hold-head helper tick (1/1/2 -> 1/2/2/3).
- Renamed test 53 from `bad_tail_with_pill_spends_the_pill_but_breaks_combo`
  to `bad_tail_with_pill_spends_the_pill_and_scores_cool_path` (its old name
  asserted the refuted combo-break rule).
