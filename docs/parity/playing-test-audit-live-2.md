# Playing live_play_tests audit — tests 80–157

Scope: `crates/o2jam-shell/src/playing.rs`, `mod live_play_tests`, assigned
slice lines 8405–10911 (78 tests, from `empty_peer_slots_paint_no_gauges`
through `from_archive_empty_returns_none`).

Method: static-first (`docs/parity-method.md`). Every row was re-derived from
fresh REA reads of `OTwo.exe` 7.55, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`. Existing
comments and docs were not used as the oracle. Fresh evidence ids are cited
inline. Verdict rule used here:

- `CONFIRMED`: assertions encode an exe-derived constant/rule/order and the
  fresh read matches.
- `FIXED CODE`: production diverged from the exe; code fixed at root cause and
  the test updated or kept as its guard.
- `OPEN DEVIATION`: the asserted ink/placement/timing is shell fallback (usually
  ADR-0003 no-archive art) or otherwise not statically traceable; the comment
  above `#[test]` and the OPEN section below give the next evidence step.
- No assigned test needed a pure `FIXED TEST` verdict; the two tautological or
  overturned tests are noted under their OPEN/FIXED CODE rows.

Data-gated tests (those reading `install-root` archives) skip cleanly in this
worktree because the ignored game data is absent; their archive-data legs were
not executed. Their static staging rules were verified.

| # | test | exe site + evidence ids | verdict | change note |
|---:|---|---|---|---|
| 1 | `empty_peer_slots_paint_no_gauges` | `FUN_0055fa20` slot/rank prefix and `FUN_004da630` occupied-seat gate (`ev_72f1a7178feeeb9cc122aea794f44dc138b64c2a590b79a957d8da27d44b5a6d`, `ev_f5daec99745093bde49edbd19c03aa77f00d2717c6ed5debf7913517548ee4c0`); per-seat life-gauge painter not located | OPEN DEVIATION | Was tautological (`LivePlay::paint` never draws peer bars); now calls `paint_avatar_scene`, comment moved above `#[test]` with OPEN next step |
| 2 | `peer_rank_broadcast_wires_through_global_match` | `FUN_0055fa20` rank loop (self/global byte first, 0x77ee94+slot*0x2190) `ev_72f1a717…` | CONFIRMED | Added comment with ev ids and seam reason |
| 3 | `seeded_holders_resolve_a_broadcast_onto_their_slots` | `FUN_0055fa20` inner rank scan break-on-match `ev_72f1a717…` | CONFIRMED | Added comment |
| 4 | `paint_shows_peer_life_fill_over_empty_bar` | 4015 stats write `FUN_0055fa20` `ev_72f1a717…`; per-seat gauge builder `FUN_004e07b0` places `Avatar_Info_LifeGauge.ojs` at Map seat origin + Avatar_Info record 4 (46x8) and sets mode 2 (frame 1) (`ev_7944e7ab6f73b911149c59a1333ee7249d2056bd8b5ee553fd71896c3766718d`, `ev_f76d06b2a413af8790a34ac0f7a892aceb889030c78b958f2bf9eb42f5d8c00c`); life fill/frame writer not located | OPEN DEVIATION | Comment records the shell green/red fallback and fresh gauge builder; next step: stopped-state watch on `state+0x134+seat*4` frame/rect across a 4015 life change and match a staged gauge frame. |
| 5 | `peer_bars_paint_over_staged_venue_art` | `FUN_0048c570` walks the control vector in insertion order `ev_6903fa62386224b0b88776cc5da220b34a423a09680e2c5d35fb99251e3bc690`; seat gauge placement `FUN_004e07b0` (`ev_7944e7ab…`) | OPEN DEVIATION | Comment marks venue-vs-peer order and fallback ink OPEN; next step: read `State_Playing.bnd` / `ControlList_Playing.txt` order for the BACK1 venue entry versus the `LIFEGAUGE1..8` entries from the staged archive. |
| 6 | `judgement_word_persists_past_the_retired_600ms_window` | `FUN_004deec0` / `FUN_0042f400` / `FUN_0042f040` / `FUN_0042ee70` batch `ev_f5daec99…`, `ev_7903a772400d6f871d2be7122e813ba7d0d07c44039a022bc198ae5309b1208f`; setup arms mode 4 via `FUN_004e85f0`/`FUN_004eec80`/`FUN_004f2f50` (`FUN_0042f5a0(4)`) and `FUN_004dbf60` (`ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b`, `ev_c7fb8c4650493c75b31925c3f2e58a54c34946451fd962752cdb1d2b0fbc244f`, `ev_d0576ef1a61579f6630bc3ef53e0f1b25a3eeb81d29de4afe4f4b37816fad5a6`, `ev_645256a3d02c4bd81a2689f82b71235d4a539a1a8948a67aa0f249de204d5e04`) | OPEN DEVIATION | Comment labels shell-only ctor-default mode-0 persistence; exe setup arms mode 4 on controls `0x11..0x16`, so exact solo word view (`+0x154/+0x164`) and gate-clear `.ojs` fade stay OPEN. Next step: stopped-state read across a miss. |
| 7 | `odd_lanes_carry_skin_tint` | `FUN_0056eca0` / `FUN_0056eea0` `ev_e1ff342e112905094d17c71802ff178414669653cb34cae38756a8e8201739a1` | CONFIRMED | Comment states no tint layer in exe note paint; backdrop pixel is ADR-0003 fallback |
| 8 | `notes_carry_cap_highlight_over_blue_core` | `FUN_0056eca0`/`FUN_0056b730` `ev_e1ff342e…`; fallback ink constants | OPEN DEVIATION | Comment marks fallback ink/cap OUT of exe statics; next step archive pixel check |
| 9 | `receptors_rest_above_the_line` | no exe receptor/line layer static; fallback paint | OPEN DEVIATION | Comment records OPEN G6/receptor mapping; next step capture |
| 10 | `receptor_paints_over_note_at_overlap` | note pass `FUN_00571060` `ev_da4deb26959734bb55e74b421e128561a60df98add321fbc79f206805b884633`; control pass `FUN_0048c570` `ev_6903fa62…` | CONFIRMED | Replaced stale G6 citation with fresh tick-before-control-paint order and live chain |
| 11 | `hold_tail_beam_spans_head_to_tail` | `FUN_0056eea0` span painter `ev_e1ff342e…` | CONFIRMED | Comment cites span rule; TAIL_BEAM noted as fallback ink |
| 12 | `note_tail_table_pins_four_exe_pairs` | table bytes `0x67fe8c` `ev_484c405dd9277108f7dfc4244995c6b231a5304c33b2dfa3fbc731a94de087ad`; loader `FUN_0056bf40` `ev_6903fa62…` | CONFIRMED | Comment cites fresh bytes and default-2 clamp |
| 13 | `hold_art_width_follows_the_selected_pair_formula` | `FUN_0056bed0` assembly `ev_c2b2d0ff62fe563cb4d9395ee057f2fab410c62b6c03794ddd93f26d132ded2c`; constants `ev_e893713b…` | CONFIRMED | Comment cites formula and constant addresses |
| 14 | `hold_art_width_rounds_and_clamps_to_the_exe_range` (renamed `hold_art_width_truncates_and_clamps_to_the_exe_range`) | `FUN_0056bed0` + `FUN_005f6ea0`/`FUN_005f7260` `ev_c2b2d0ff…`, `ev_7903a772…` | FIXED CODE | Code used `.round()`; exe floors (`0.75 -> 0`), then clamps 0..=120. Fixed `note_tail_width`, renamed/rewrote test |
| 15 | `selecting_note_tail_pair_changes_the_painted_hold_width` | `FUN_0056bed0` `ev_c2b2d0ff…`, `ev_da4deb26…` | CONFIRMED | Comment notes integer widths 8/15/27 and seam |
| 16 | `strike_lights_receptor_and_burst_then_fades` | event-100 arm `FUN_004ec700` case 100 -> `FUN_0042f400(0,0x1e,0,0)` and stop arm event `0x65` -> `FUN_0042f4f0`; `FUN_004e5250` twin uses `+0xd8+lane*4` for `param_4==0` and `+0x780+lane*4` for `param_4==1` (`ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b`, `ev_4ee30c827c397e5c33c270ed14b500aa3f809fdfb2b127365b8c0068c3b5ca88`, `ev_de676bdaab58849ac11ca7f2ebc3e2943519dce847055b8019a87ad5c2cd1330`); fallback `RECEPTOR_LIT`/`HIT_BURST`/`BURST_MS` | OPEN DEVIATION | Comment records the fresh arm/stop pair, dual team lookup and 30 ms interval; remains OPEN for the fallback inks and the 150 ms shell lifetime; next step: pin the Note_Click view mode/end frame and the stop-event timing. |
| 17 | `staged_burst_replaces_the_white_column` | `FUN_004e7850` Note_Click naming `ev_7fc26ac84548ae9c5d38bb280476f35dace63fa9d74db4141d239f13d198244c` | CONFIRMED | Comment cites staging and seam precedence |
| 18 | `staged_burst_animates_across_flash_frames` | event-100 arm `FUN_004ec700` case 100 and `FUN_004e5250` case 100 call `FUN_0042f400(0,0x1e,0,0)`; `FUN_0042ee70` ctor period `+0x140=0x1e` and `FUN_0042f040` tick advances at `+0x140` (`ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b`, `ev_4ee30c827c397e5c33c270ed14b500aa3f809fdfb2b127365b8c0068c3b5ca88`, `ev_de676bdaab58849ac11ca7f2ebc3e2943519dce847055b8019a87ad5c2cd1330`, `ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7`) | OPEN DEVIATION | Corrected stale reason: this test uses `HIT_BURST_FRAME_MS` (0x1e); the 29/30 ms asserts are a seam pin only (they pass on old code) and are not a red proof. Remains OPEN because the Note_Click view mode and frame order are not statically mapped (row 16). Next step: read the Note_Click template/view mode and armed frame start from the Playing control record. |
| 19 | `held_lane_lights_the_staged_kit_beam_column` | `FUN_004dc750` kit names `ev_7fc26ac8…` | OPEN DEVIATION | Comment marks held-lane layer precedence OPEN; next step |
| 20 | `press_flash_steps_the_kit_beam_frames` | `FUN_004e7850` tail loop arms mode 8 on the cached kit beam views and clears `+0x158` (`ev_53cbb1670fa4ab4f1e88fc82306844e5ba34af0803a84474ee33a704a2cd2094`, team twin `FUN_004ee600` same batch); view period `+0x140=0x1e` (`ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7`) | OPEN DEVIATION | Replaced the 45 ms stand-in with the exe ctor period 0x1e and pinned the 29/30 ms edge; remains OPEN because the press-time arm of the mode-8 kit view and its start frame/direction are not yet mapped. Next step: trace the key-press arm at state+0xd8/kit slots and the mode-8 step order. |
| 21 | `judgement_word_player_parameters_pin_the_exe_arm` | `FUN_004deec0` assembly `ev_ac59bcd9c6630404e917df96bd16d31d5dcc60c3ec8556f25255e6629fa286fc`; `FUN_0042f400`/`42f040`/`42ee70` `ev_7903a772…`; setup ruling `FUN_004e85f0`/`FUN_004eec80`/`FUN_004f2f50`/`FUN_004dbf60` (`FUN_0042f5a0(4)`, `ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b`, `ev_c7fb8c4650493c75b31925c3f2e58a54c34946451fd962752cdb1d2b0fbc244f`, `ev_d0576ef1a61579f6630bc3ef53e0f1b25a3eeb81d29de4afe4f4b37816fad5a6`, `ev_645256a3d02c4bd81a2689f82b71235d4a539a1a8948a67aa0f249de204d5e04`) | FIXED CODE | Fixed `judgement_word_lifetime_ms`/mode-4 loop length (start+1 then wrap at end gives max(1, end−start−1) ticks): 4 frames 4500 ms, not 6000. Ruling: mode 4 is reachable and armed by state setup; ctor mode 0 is pre-setup only, and exact solo view stays OPEN. Test comment updated; shell mode-0 persistence labeled OPEN deviation. |
| 22 | `exe_beam_segment_kinds_and_rects_pin_the_sorted_pass` | `FUN_0056c0a0`/`c810`/`c2f0`/`c670` and table `0x67feb0` `ev_da4deb26…`, `ev_59f4a9fdbaa9be097e8dada149904fd18734519250365d2e0f2e0f4eaf6ade2f` | CONFIRMED | Comment cites fresh kind/rect/table reads; paint wiring OPEN noted |
| 23 | `keyband_blink_reset_tick_and_hold_pin_the_exe_machine` | `FUN_0056b0b0`/`b110`/`b1c0`/`b1e0` `ev_da4deb26…` | CONFIRMED | Comment moved above `#[test]` with fresh evidence |
| 24 | `keyband_team_disc_paints_at_right_with_the_blink_variant` | `FUN_0056af00`/`FUN_004e9ab0`/`FUN_004ef540`/`FUN_004f2070` `ev_7903a772…`, `ev_d80cbb5732b06042d8979c7b232f1414014cb4764f13342db886a23e93534998` | CONFIRMED | Comment cites both-sides team / left-only solo arms; 555 branch OPEN noted |
| 25 | `kit_beams_take_priority_over_the_keyeffect_slice` | `FUN_004dc750` `ev_7fc26ac8…` | CONFIRMED | Comment updated; Keyeffect body noted as shell stand-in |
| 26 | `judgement_word_centres_on_the_exe_control_origin_while_combo_digits_ink_the_box` | word control pass `FUN_004e85f0` sets controls `0x11..0x14` at table `0x64aa3c[player]` x and `y=0x172` (`ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b`, `ev_6683ea20c99939a43097d60c4c69bc46e8be092a16b6949f85ce6e8975251ca1`, bytes `ev_6bbea6ad556c084404160d665f64dc3f1420f2512804d3060c5b5882ac9fb33d`); combo box `FUN_00528e20` `ev_e1ff342e…` | FIXED CODE | Fallback word now centres on the exe solo control origin `(0x7d,0x172)`; exact `JUDGEMENT_WORD_CONTROL_NATIVE` assert added, test renamed, `paint_judgement_word` doc updated. Fallback amber glyph stays ADR-0003. |
| 27 | `judgement_word_uses_the_exe_half_scale_and_keeps_its_centre` | `FUN_004deec0` 0x3f000000 -> `FUN_0042ea30` `ev_ac59bcd9…` | CONFIRMED | Comment moved above `#[test]` with fresh evidence |
| 28 | `combo_glow_atlas_stages_a_skin` | `FUN_004e7850` stage-numbered `Note_Combo<stage>.ojt` `ev_7fc26ac8…` | CONFIRMED | Added seam/evidence comment |
| 29 | `combo_glow_stages_parser_frames_in_stored_order` | parser staging; `FUN_0042ee70` ctor period `+0x140=0x1e`, `FUN_0042f400` default interval and `FUN_0042f040` tick (`ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7`) | FIXED CODE | Replaced the 45 ms stand-in with 0x1e and pinned the 209/210 ms frame boundary plus the exact constant; source comment label aligned to FIXED CODE; parser order seam remains. |
| 30 | `combo_glow_stage_routes_the_room_stage_body` | `FUN_004e7850` `%s%d.%s` stage arm `ev_7fc26ac8…` | CONFIRMED | Comment notes stage-less Note_Combo4 is shell default only |
| 31 | `combo_glow_plays_behind_the_combo_digits` | glow control mode/placement not statically pinned; view interval pinned to `0x1e` (`FUN_0042ee70`, `ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7`, `ev_7903a772400d6f871d2be7122e813ba7d0d07c44039a022bc198ae5309b1208f`) | OPEN DEVIATION | Added OPEN comment with next step: trace glow control mode, placement and layer. |
| 32 | `sudden_curtain_hides_tail_beams` | `FUN_0056eea0` body painter clamps the span to the mode-2 band (rows >= `0xf0`) before blitting the lane body column (`ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b`, `ev_53cbb1670fa4ab4f1e88fc82306844e5ba34af0803a84474ee33a704a2cd2094`) | OPEN DEVIATION | Comment records the fresh `FUN_0056eea0` span clamp and next step: clamp the fallback TAIL_BEAM span through the same `body_span_in_mode_band` arm and pin a crossing-span pixel test; fallback ink stays ADR-0003. |
| 33 | `remap_clears_lane_flashes` | no exe static for remap clearing key flash | OPEN DEVIATION | Added OPEN comment with next step |
| 34 | `rendered_lane_beam_comes_from_the_arena_stage_kit_record` | `FUN_004dc750` stage%3 naming `ev_7fc26ac8…` | CONFIRMED | Comment updated with ev ids and Black-arm caveat; data-gated |
| 35 | `team_kit_stages_the_p2p_left_and_right_records` | `FUN_004dcab0` stage%2 P2P naming `ev_7fc26ac8…` | CONFIRMED | Comment updated, Black-arm caveat; data-gated |
| 36 | `full_lane_skin_replaces_burst_inks_on_strike` | control paint order `FUN_0048c570` `ev_6903fa62…` | OPEN DEVIATION | Comment marks layer stack OPEN; next step |
| 37 | `receptor_animates_across_flash_frames` | view period now exe-pinned `+0x140=0x1e` (`ev_46983684224be5a5d0ea76de0da0f1d4cd80ca1b3ef3f7f1b0ad5cfdf16de6c7`); receptor pad source/mode still OPEN | OPEN DEVIATION | Comment records the pinned 30 ms interval; next step: identify the exe receptor pad source (G6/keydown layer) and its mode. |
| 38 | `skinned_tail_span_shows_beam_art` | `FUN_0056eea0` blits only the lane body column (`Note_Image.ojs` slot lane+7) and never reads a release-beam control (`ev_53cbb1670fa4ab4f1e88fc82306844e5ba34af0803a84474ee33a704a2cd2094`) | FIXED CODE | Removed the shell release-beam overlay from `paint_tail_span`; test stages both a body column and a release beam and pins that only the body column paints. |
| 39 | `held_note_shows_long_effect` | `LongNote_Effect.oja` string `0x64b26c` `ev_9f936d6d2c10f314da79d61a48165de7d2487f6e78f2df9f3bb00faeb104ac40` | OPEN DEVIATION | Comment marks hold overlay placement OPEN; next step |
| 40 | `skin_staging_toggles_fallback` | staging `FUN_004e7850` `ev_7fc26ac8…` | CONFIRMED | Added seam comment |
| 41 | `fonts_alone_stage_a_skin` | `FUN_0050d060` loader `ev_7fc26ac8…` | CONFIRMED | Added seam comment |
| 42 | `font_digits_read_values_and_padding` | painters `FUN_0050d2d0`/`d590`/`d430` `ev_7fc26ac8…` | CONFIRMED | Added seam comment |
| 43 | `number_ctrl_table_matches_the_exe_bytes` | table `0x67e120` fresh bytes `ev_a6453e1e002dc1be69e2ae9564b82fbe68a8dbb55560ac39fa8b2edbe2d108b0` | CONFIRMED | Comment updated with both rows' fresh bytes |
| 44 | `right_aligned_digits_use_the_exe_ladder` | `FUN_0050d2d0` / `FUN_0050d590` ladders and nudges `ev_7fc26ac8…` | CONFIRMED | Added comment with evidence |
| 45 | `staged_score_font_paints_at_the_exe_table_origin_from_song_start` | table `0x67e120` `ev_a6453e1e…`; `FUN_0050d2d0` `ev_7fc26ac8…` | CONFIRMED | Added comment with live chain |
| 46 | `staged_score_font_replaces_strip_digits` | table `0x67e120` + `FUN_0050d2d0` `ev_a6453e1e…`, `ev_7fc26ac8…` | CONFIRMED | Added comment; amber fallback noted shell |
| 47 | `staged_combo_font_replaces_judgement_digits` | `FUN_00528e20` box `0x59,0x3c,0xd5,0xd2` `ev_e1ff342e…` | CONFIRMED | Added comment; per-glyph table offsets marked OPEN |
| 48 | `staged_tier_font_replaces_tally_text_with_sprite_digits` | table `0x67e120` `ev_a6453e1e…`; `FUN_0050d590` `ev_7fc26ac8…` | CONFIRMED | Added comment with origins and live seam |
| 49 | `archive_stages_the_ten_frame_tier_digit_font` | `FUN_0050d060` ComboScroe +4 `ev_7fc26ac8…` | CONFIRMED | Comment updated; data-gated extents skipped here |
| 50 | `archive_stages_the_own_combo_max_combo_bank` | `FUN_0050d060` P2P_MaxComboScroe +0x24 `ev_7fc26ac8…` | CONFIRMED | Comment updated; data-gated |
| 51 | `strip_number_banks_are_the_exe_slots` | `FUN_0050d060` slots +4/+8/+0x24 `ev_7fc26ac8…` | CONFIRMED | Comment moved above `#[test]` with fresh evidence |
| 52 | `staged_play_time_font_paints_nothing_without_a_verified_anchor` | `FUN_0050d800` zero resolved callers `ev_345b100d2115e4b7548e4300f746c7efc472e070970bd150549e3687ea9e335a`; loader `FUN_0050d060` `ev_7fc26ac8…` | CONFIRMED | Replaced stale #916 OPEN note with the zero-caller evidence and limitation |
| 53 | `hud_digits_keep_procedural_fallback_without_fonts` | fallback inks/TIME shell are ADR-0003 (strip/score/combo/jam anchors are now exe-pinned) | OPEN DEVIATION | Added OPEN comment, next step: stage the real HUD fonts/TimeBar art and verify the no-fallback path with a matched frame. |
| 54 | `from_archive_binds_all_seven_lanes` | `FUN_0056eca0`/`FUN_0056b730` `ev_e1ff342e…` | CONFIRMED | Added comment; data-gated; rest receptor layer OPEN noted |
| 55 | `exe_note_frame_index_pins_the_100ms_flash_cycle` | `FUN_00571060` +0x120/+0x124; `FUN_0056eca0`; `FUN_0056b730` `ev_da4deb26…`, `ev_6fb51ccb8b5bfd9f765a2fcff9bcfd7c5544991012dc3e871b4212e2c8b76bbb` | CONFIRMED | Comment updated with fresh evidence |
| 56 | `exe_lane_height_offset_pins_the_sub_tick_term` | `FUN_0056e170` case 8 assembly `ev_25a7614d0dbde4b497c4c0427e09298be854a4fe2ecb9c168ad89d484ed02195`; 0.5 at `0x644888` `ev_d523fcea7464fe0017bc7cbcfd02f2ba510e4c09279b42d7975cc2dc9e12a4d9` | CONFIRMED | Comment updated |
| 57 | `note_head_frames_paint_the_counter_selected_frame` | `FUN_00571060` counter / `FUN_0056eca0` counter-1 `ev_da4deb26…` | CONFIRMED | Added comment; wall-vs-song clock ADR-0011 noted |
| 58 | `stage_one_judgement_words_stage_all_four_tier_bodies` | `FUN_004e7850` `%s%d.%s` stage naming `ev_7fc26ac8…` | CONFIRMED | Comment updated; data-gated extents skipped |
| 59 | `from_archive_binds_the_hud_number_fonts` | `FUN_0050d060` Scroe/Note_JamNum/PlayTimeNum `ev_7fc26ac8…` | CONFIRMED | Comment updated; data-gated |
| 60 | `from_archive_binds_the_note_click_burst` | `FUN_004e7850` Note_Click.oja / `%s%d_%d.ojt` `ev_7fc26ac8…` | CONFIRMED | Comment updated; data-gated |
| 61 | `from_archive_binds_the_jam_flash_and_hold_rings` | `FUN_004e7850` Playing_Effect_Jam `.oja` `ev_7fc26ac8…`; LongNote_Effect.oja literal `ev_9f936d6d…` | CONFIRMED | Comment updated; data-gated |
| 62 | `from_archive_binds_both_exe_keydown_families` | `FUN_004e7850` case 10 7Key; `FUN_004e7420` 3Key `ev_7fc26ac8…` | CONFIRMED | Comment updated; data-gated |
| 63 | `from_archive_binds_the_note_jam_word_and_digits` | `FUN_004a1310` code 0x14500087 mode 2; `FUN_0050d060` +0xc `ev_7fc26ac8…` | CONFIRMED | Comment updated; data-gated |
| 64 | `from_archive_binds_the_kit_lane_beams` | `FUN_004dc750` kit naming `ev_7fc26ac8…` | CONFIRMED | Comment updated; Black-name arm OPEN; data-gated |
| 65 | `keyeffect_frame_index_pins_the_group_switch` | `FUN_0052b9b0` switch `ev_8a8a451bfef22546f480d0ebe01b2bccc6aae2db49650fba8d8bafb94999c6d6` | CONFIRMED | Comment cites switch and notes lane-column wiring is OPEN (no exe writer) |
| 66 | `zero_aliased_keyeffect_sprite_skips_zero_words_at_its_anchor` | `FUN_0056b730` vtable draw key branch NOT re-read | OPEN DEVIATION | Comment marks keyed-blit skip OPEN; next step |
| 67 | `keyband_arc_frames_convert_rgb24_with_exe_truncation` | `FUN_005848d0` two arms (555 / 565 at +0x8c==0x10) `ev_7fc26ac8…` | OPEN DEVIATION | Comment records both arms; 555 arm selection is OPEN |
| 68 | `keyband_arc_paints_at_rest_over_the_strip` | `FUN_0056af00` (0x17,0x1d6), team/solo painters `ev_7903a772…`, `ev_d80cbb57…` | OPEN DEVIATION | Comment records coords and the OPEN 555 conversion arm |
| 69 | `keyband_arc_resource_matches_the_exe_capture_pin` | `FUN_004e3340` resource 0xaa on `DAT_007789e6 != 0` `ev_7903a772…` | OPEN DEVIATION | Comment records mode-conditioned id and OPEN conversion arm; data-gated |
| 70 | `from_archive_stages_keyeffect_columns_anchored_and_zero_aliased` | `FUN_004e7850` lane body staging `ev_7fc26ac8…` | CONFIRMED | Comment updated; data-gated; zero-key alias OPEN noted |
| 71 | `matched_757_hard_chart_yields_rest_lane_states` | no chart-note effect writer; pose switch `FUN_0052b9b0` `ev_8a8a451b…` | CONFIRMED | Comment updated; data-gated chart data skipped |
| 72 | `play_time_digits_paint_nowhere_without_a_verified_anchor` | `FUN_0050d800` zero resolved callers `ev_345b100d…`; loader `FUN_0050d060` `ev_7fc26ac8…` | CONFIRMED | Replaced stale #916 OPEN note with evidence + limitation; data-gated |
| 73 | `pass_miss_never_arms_the_word_but_swaps_a_running_contents` (renamed `pass_miss_arms_the_miss_word_and_swaps_a_running_rating`) | `FUN_00570510` writes tier for every rating; `FUN_0056e170` passes 4/3/2/1 `ev_25a7614d…`; `FUN_004deec0` maps tier 1 to 0x11 and arms `ev_ac59bcd9…` | FIXED CODE | Fixed `finish_rating` + `rate_tail_kill` to arm the word for every tier (Miss included); rewrote/renamed test and comments |
| 74 | `long_combo_caption_hides_without_an_armed_chain` | `FUN_004e21c0` chain scan `0x4e292b`, hide branch `0x4e2b90`–`0x4e2c12` timer +0x1818 1000 ms (assembly `ev_f21790e03930c743604af5c42827e2cb0913d9dee55ed5952e1fde67f74f0f7f`) | CONFIRMED | Comment moved above `#[test]`; photo-pinned box noted; data-gated |
| 75 | `long_combo_caption_paints_the_staged_plate_on_the_photo_box` | plate anchor photo-pinned (no .bnd rect); body frame archive data | OPEN DEVIATION | Comment marked OPEN for the photo-pinned origin; next step; data-gated |
| 76 | `keydown_family_switch_repaints_the_struck_lane` | `FUN_004e7850` case 10; `FUN_004e7420` `ev_7fc26ac8…` | CONFIRMED | Comment moved above `#[test]` with ev ids; data-gated |
| 77 | `jam_level_repaints_the_staged_word_and_digits` | `FUN_004a1310` code 0x14500087; `FUN_0050d060` +0xc `ev_7fc26ac8…`; level digit anchor `FUN_004e21c0` -> `FUN_0050d6b0` (`ev_4fc78cf7…`, `ev_88f5195b…`) | OPEN DEVIATION | Digit anchor fixed and probe moved to the exe box (100,100)-(160,145); remains OPEN for the JAM word control rect origin, next step read/verify `Jam_gauge_text.ojs` placement; data-gated. |
| 78 | `from_archive_empty_returns_none` | `FUN_004e7850` stages nothing on absent body `ev_7fc26ac8…` | CONFIRMED | Added seam comment (pure parser contract) |

## OPEN — next evidence steps

1. **Peer gauges (rows 1, 4, 5).** `FUN_004e07b0` places each occupied
   seat's `Avatar_Info_LifeGauge.ojs` control at the seat Map origin plus
   `Avatar_Info.bnd` record 4 (46x8) and calls `FUN_0042f5a0(2)` (mode 2,
   frame 1); the array is `state+0x134+seat*4`. Fresh scans of 0x4d0000-0x500000
   find only chat-bubble hide and destructor reads of that array, not a
   life-based frame/rect writer. Next step: stopped-state watch on the gauge
   view `+0x164/+0x148` across a 4015 life change, plus checking the
   `State_Playing.bnd` / `ControlList_Playing.txt` vector order of the venue
   entry versus `LIFEGAUGE1..8`; the shell red/green inks stay ADR-0003.
2. **Fallback note/receptor/layer art (rows 8, 9, 16, 18–20, 31–33, 36–37,
   39, 53, 66–69, 75, 77).** These rows pin shell no-archive or stand-in
   presentation: note cap/lane ink, rest receptor and line, burst inks and
   150 ms lifetime, held-lane/long-effect precedence, burst/beam stacking
   order, combo-glow position, Sudden curtain tail spans, remap flash
   clearing, Keyeffect zero-word keyed blit, RGB24 555-vs-565 conversion arm
   (surface word `+0x8c == 0x10` selects the 565 arm in `FUN_005848d0`), JAM
   word origin, and the photo-pinned long-combo plate box. Next evidence steps:
   - map the Note_Click/KeyDown view mode/end frame, the event-0x65 stop
     timing and the mode-8 press arm (interval itself is pinned to 0x1e);
   - read the sprite vtable draw colorkey skip branch for `FUN_0056b730`;
   - confirm the live DirectDraw surface format at `FUN_005848d0`'s caller;
   - capture the exe at state-matched instants for the remaining composite
     layers (no static z constant; control insertion order only).
   All carry #916 markers in their test comments.
3. **Data-gated legs (rows 34, 35, 49, 50, 54, 58–64, 69, 70, 75–77).** The
   ignored `install-root` pack is absent in this worktree, so archive
   dimensions/frames and the installed `AngelO2Jam.exe` resource words were not
   executed. Static staging names/slots were verified; run these with the pack
   attached before claiming archive parity.

## Confirmed code bugs fixed in this slice

1. **Judgement word visibility for Miss/Bad tiers.** `finish_rating` armed the
   word only on Cool/Good (from the earlier `+0x9f8` misread). Fresh reads
   show `FUN_00570510` stores the tier word for all four ratings (`0x570533`),
   `FUN_0056e170` passes tier 4/3/2/1 (`0x56e527`, `0x56e6a7`, `0x56e85b`,
   `0x56e8f1`), and `FUN_004deec0` maps tier 1..4 to control 0x11..0x14 and
   arms the selected control through `FUN_0042f400`
   (`0x4df438`, `0x4df49f`, `0x4df4f6`). Fixed `finish_rating` and
   `rate_tail_kill`; test row 73 rewritten.
2. **Hold-art width rounding.** `note_tail_width` used `.round()`; `FUN_0056bed0`
   calls `FUN_005f6ea0` (floor) then `FUN_005f7260` with no `+0.5` term, so
   `0.75` gives 0, not 1. Fixed to floor; test row 14 rewritten and renamed.
3. **Mode-4 candidate lifetime helper.** `judgement_word_lifetime_ms` and the
   mode-4 branch of `exe_judgement_word_paint_frame` treated one loop as
   `frames` ticks; `FUN_0042f400`/`FUN_0042f040` start at `start + 1` and wrap
   when the current frame reaches the end frame, so one loop is
   `max(1, end - start - 1)` ticks (4 frames -> 4500 ms, not 6000). Fixed
   helper and test row 21. Ruling (2027-01-02 fresh REA): state setup
   does arm mode 4 on word controls `0x11..0x16` — `FUN_004e85f0`,
   `FUN_004eec80` and `FUN_004f2f50` call `FUN_0042f5a0(4)` when
   `FUN_00417410() >= 0`, and `FUN_004dbf60` does the same when it is
   `< 0`; mode 0 is only the pre-setup ctor default. Exact solo view
   (`+0x154/+0x164`) and the gate-clear `.ojs` fade stay OPEN; the
   shell's current mode-0 paint is tracked as OPEN row 6.

## Coverage-doc correction

`docs/parity/coverage/playing.md` judgement-word sprite-player row: replaced
"50 loops x frames" with the fresh `FUN_0042f400`/`FUN_0042f040` loop length
(max(1, end−start−1) ticks) and its fresh evidence id.
