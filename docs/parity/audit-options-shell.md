# Options shell test audit

Scope: every test under `crates/o2jam-shell` that exercises the Options
dialog (game/effect sheet, sound/key tabs, note type/tail rows, key
captions, tab switching, exit/save/default, option paint). Tests owned by
the Playing audit (`longnote_mode_snapshots_at_playing_entry`,
`running_song_keeps_the_longnote_mode_from_the_options_tab`,
`key_strikes_play_at_the_game_effect_gain`) are listed here only where a
fresh static forced a compatibility edit; cursor/F8 tests in
`options.rs` are out of scope. `options_key_mode.rs` and
`paint/options_game.rs` carry no `#[test]`.

Oracle: `OTwo.exe` 7.55, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Fresh REA reads this pass:

- `EV_KEY_INIT` = `ev_9e89badf0ba342ecc06bb64645702ae17c569aa10b77972777828c30eda55283`
  (`FUN_00438080`, `FUN_004383d0`, `FUN_00438cb0`, `FUN_00438e80`,
  `FUN_004395e0`, `FUN_00439230`)
- `EV_KEY_PAINT` = `ev_202c15d97dfe7cb69310070aec6721618c4bafeccfdf0bc739f996edac106de9`
  (`FUN_00439000`, `FUN_00439780`, `FUN_004392d0`, `FUN_00439170`,
  `FUN_004394c0`, `FUN_0043b690`)
- `EV_SOUND` = `ev_1569eab6558c4c2939f0fc3df6e916aeff6f14ec8aeb1d322c8c1946c956605c`
  (`FUN_0043bf30`, `FUN_00551710`, `FUN_005517a0`, `FUN_005516d0`,
  `FUN_00551580`, `FUN_005f7260`, `FUN_0042f870`, `FUN_0042f560`,
  `FUN_0042ff10`, `FUN_0042ffa0`)
- `EV_KNOB_ASM` = `ev_5e043553f4860ccbced2b79b918b11fdb44eed9020e693f60ef06c8668196882`
  (`FUN_0043b690` assembly: double divisor constants, trunc, remaining)
- `EV_SOUND_AUX` = `ev_06032d6e0a56c23f9f72324120f2d1ca64bfaed2f8bb87685f9ea0cd31bd119a`
  (`FUN_005515c0`, `FUN_005519c0`, `FUN_00551820`, `FUN_00551850`,
  `FUN_00551930`, `FUN_00551a00`, `FUN_00551440`)
- `EV_SOUND_PANEL` = `ev_8536a57165e96197362bce7b44ed8aea5715237087bcc6e9227b6b08b12345e7`
  (`FUN_0043b2b0` Sound DEFAULT/SAVE/EXIT/tab switch, `FUN_0043b660` Escape)
- `EV_GAME` = `ev_037c4fc0f6f33cbdaaf6a2d93d16a4c5c2a28dd3890c3ee86522d0395bc5c956`
  (`FUN_00437e80`, `FUN_00439960`, `FUN_0043adb0` ctors, `FUN_0043a630`
  load, `FUN_0043ab00` save, `FUN_0043ad20` DEFAULT)
- `EV_GAME_CLICK` = `ev_4301f8110608e1133b050a9f3a3c88ed3a16354d3decc7dd6c5a7af42859b502`
  (`FUN_00439f40` click arm, `FUN_0043a7c0` repaint, `FUN_0043af70`
  Sound entry, `0x547cf0`/`547d10`/`547d50`/`547d70`/`547d90`)
- `EV_KEY_LOAD` = `ev_0fd8cbe7ea3053cb0a74064b0b655449d87c56e02dae776cf6230b66864502c1`
  (`FUN_005437f0`, `FUN_00543510`, `FUN_00543d30`, `FUN_005454c0`,
  `FUN_00545770`)
- `EV_SOUND_ENTRY` = `ev_6f4881d98e88de1ff7081eb4982ce647b307de996bf832927e9f8c60b39b5688`
  (`FUN_0043af70` assembly)
- `EV_CONST_255` = `ev_89d6bff8c236b0581bc4a5a97d53372cefdfb81fd7d9dbb10887d6d9a99d1160`
  (double 255.0 at `0x644760`), `EV_CONST_204` =
  `ev_2e157a45c8cff85fc6a79712f0773f586505aee4cd0ccfdf5fe0bc4956df4c2e`
  (double 204.0 at `0x645388`)
- `EV_FTOL` = `ev_218b86e80af4f3f3b142cb86f3ea773561896bd781da8092098b440a3ce49529`
  (`FUN_005f7260`: SSE `CVTTSD2SI` / x87 trunc-to-zero)
- `EV_RECT` = `ev_3bc6c4d567c1bf787250155f5bf171d9fadb8246db099dda3c56ac42a86ea3f4`
  (`FUN_0042fe40`, `FUN_0041e230`, `FUN_0042ff60`, `FUN_0042f040`)

## `screens/game/options.rs` (4)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `knob_fill_truncates_the_exe_ratio_from_the_staged_track_width` | `FUN_0043b690` VA `0x43b690` (`EV_KNOB_ASM`, `EV_FTOL`, `EV_SOUND`): double `volume/255.0*width`, trunc clip, `remaining = trunc(width - scaled)` | WRONG CODE | `knob_fill` now uses the double product and `trunc(width - scaled)`; test pins remaining 3 / visible 236, comment cites EV. |
| `sound_edges_select_one_cap_record_per_volume` | `FUN_0043b690` + `FUN_0043bf30`/`FUN_0054baa0` (`EV_KNOB_ASM`, `EV_SOUND`, `EV_SOUND_AUX`, `EV_SOUND_ENTRY`): row 1 volume is master `+0x190` (init NoteKey), row 2 NoteBG floor 51, row 3 divisor 255 | WRONG CODE | low/zero construction now steps the master and NoteBG rows; comments name row 2 NoteBG; asserts row 1 left cap only when master low, row 2 hidden at 51. |
| `sound_edge_face_matches_the_exe_knob_repaint_arms` | `FUN_0043b690` cases `0x26500013..16` (`EV_KNOB_ASM`): frame 0 hide, 0xff right, low left, else right +2 nudge | CONFIRMED | Mapping matches every branch; comment above `#[test]` adds EV. |
| `note_key_knob_uses_divisor_204_and_saturates_at_the_track_end` (renamed `note_bg_knob_uses_divisor_204_from_the_fifty_one_floor`) | `FUN_0043b690` case `0x26500015` (`EV_KNOB_ASM`, `EV_CONST_204`, `EV_CONST_255`): divisor 204 belongs to row 2 (NoteBG) with `-0x33` floor; row 3 divides by 255 | WRONG CODE | Divisor array fixed to `[255,255,204,255]`, floor `[0,0,51,0]`; test pins `(200-51)/204*229` = filled 167, remaining 61. |

## `screens/game/options_key_labels.rs` (19)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `three_key_button_paints_the_bound_shift_glyph_at_the_captured_origin` | `FUN_00438080` table, `FUN_00439780` glyph index/origin (`EV_KEY_INIT`, `EV_KEY_PAINT`) | CONFIRMED | Comment above `#[test]` cites both EV ids and seam reason. |
| `seven_key_button_repaints_the_new_glyph_after_a_rebind` | `FUN_00439000` seven-lane repaint (`EV_KEY_PAINT`) | CONFIRMED | Comment above `#[test]` cites EV and seam. |
| `selected_slot_paints_the_exe_selection_frame_alone` | `FUN_004383d0` selector `0x25500007` frame write (`EV_KEY_INIT`) | CONFIRMED | Comment added with EV/seam. |
| `gear_opened_key_tab_paints_the_bound_caption_through_the_live_modal` | `FUN_00439000` via modal paint (`EV_KEY_PAINT`) | CONFIRMED | Comment names live chain and EV. |
| `gear_opened_key_tab_seeds_the_exe_three_key_caption` | `FUN_00438080` dispatches 0x25201003; `FUN_005454c0` 3Key defaults (`EV_KEY_INIT`, `EV_KEY_LOAD`) | CONFIRMED | Comment names live chain and EV. |
| `hovering_a_sheet_gap_does_not_repaint_the_mode_face` | `FUN_00438080`/`FUN_004383d0` one frame per control, no hover read (`EV_KEY_INIT`) | CONFIRMED | Comment cites EV and live paint chain. |
| `key_tab_rest_paints_the_three_key_sheet_face` | `FUN_00438080` hides panels, `FUN_004383d0` backdrop frame 1 (`EV_KEY_INIT`, `EV_KEY_PAINT`) | CONFIRMED | Comment cites EV/live paint. |
| `key_mode_toggle_switches_the_painted_family_and_ignores_inactive_lanes` | `FUN_004383d0` toggle, `FUN_00439000`/`FUN_00439780` slot 1 (`EV_KEY_INIT`, `EV_KEY_PAINT`) | CONFIRMED | Comment names live chain and EV. |
| `three_key_duplicate_rect_paints_only_the_kept_family_index` | `FUN_00439780` skips local index 1 (`EV_KEY_PAINT`) | CONFIRMED | Comment cites EV/seam. |
| `rebind_advances_the_arm_and_lands_in_the_shared_bind_table` | `FUN_004395e0`/`FUN_00438e80`, `FUN_00547d70`/`FUN_00547d50` (`EV_KEY_INIT`, `EV_KEY_LOAD`) | CONFIRMED | Comment corrected: mode toggle loads Key/3Key ini sections (defaults on missing), not a bare constant reset. |
| `key_tab_paints_only_the_bound_frame_not_the_whole_atlas` | `FUN_00438080`/`FUN_004383d0` one record per image control (`EV_KEY_INIT`) | CONFIRMED | Comment cites EV/seam. |
| `unchecked_key_test_shows_the_sheet_pad_faces_not_the_panel` | `FUN_00438080` hides both key-test panels (`EV_KEY_INIT`) | CONFIRMED | Comment adds EV id; live chain kept. |
| `unchecked_key_test_hides_the_staged_check_body` | `FUN_00438080` + `FUN_004f72b0(0)` (`EV_KEY_INIT`) | CONFIRMED | Comment adds EV id; live chain kept. |
| `clicking_key_test_paints_the_staged_check_body` | `FUN_004383d0` case `0x2520a005` flips `+0x72`; `FUN_004392d0` shows panel (`EV_KEY_INIT`, `EV_KEY_PAINT`) | CONFIRMED | Comment adds EV id; live chain kept. |
| `every_exe_key_table_dik_paints_its_lane_glyph` | `FUN_00438080` 37-byte table + `FUN_00439230` find, `FUN_00439780` origins (`EV_KEY_INIT`, `EV_KEY_PAINT`) | CONFIRMED | Comment cites EV/seam. |
| `hovering_key_sheet_state_controls_leaves_the_three_key_frame_unchanged` | `0x439000`/`0x439780`/`0x439230` read no hover (`EV_KEY_PAINT`, pin P3) | CONFIRMED | Comment adds fresh EV and live paint chain (guarded name kept). |
| `hovering_key_sheet_state_controls_leaves_the_seven_key_frame_unchanged` | 7KEY `0x25201004` kind `0x1000`: `FUN_004f6a30` latches `+0x60=1` and `FUN_0042f7c0` paints record 1; `FUN_00433af0`/`FUN_004f72b0(0)` clears only the unselected sibling; `FUN_00437e80`/`FUN_00438080` reset key test off and 3K on reopen; `FUN_004383d0` refuses 7KEY while key test is on and clears only 7KEY's own latch; `ev_82a4be5f7b4e00e107f266735aa634915b985cc2d3c21c0d17bcd0a0685e89b3`, `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`, `ev_d73a1c116c8a1d2280b957ddf2bb20f759f7e672a1b9d22ef1d1f04ba0e1b5fa` | FIXED CODE | Selected 7KEY radio paints active record 1 and stays unchanged on hover; regression asserts post-click differs from pre-click 3K rest, reopen resets to 3K, and the exe-reachable key-test refusal path clears 7KEY's own latch then paints hover record 0; run with install-root so no skip. |
| `hovering_an_unselected_game_check_keeps_the_rest_frame` | `FUN_0043a7c0` has no hover arm (`EV_GAME_CLICK`) | CONFIRMED | Comment cites EV/live paint chain. |
| `hovering_a_clipped_sound_bar_keeps_the_clipped_width` | `FUN_0043b690` has no hover arm (`EV_KEY_PAINT`) | CONFIRMED | Comment cites EV/live paint chain; bar crop updated by the `knob_fill` fix. |

## `src/options.rs` (22 assigned; cursor/F8 tests out of scope)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `note_type_two_folds_onto_the_one_arm` | `FUN_0043a630` rewrites >1 to 0; consumer nonzero branch `0x171480` (`EV_GAME`) | CONFIRMED | Comment cites EV and notes load rewrite. |
| `ini_load_rewrites_note_tail_above_three_to_two` | `FUN_0043a630` (`EV_GAME`) | CONFIRMED | Comment cites EV/seam. |
| `ini_load_rewrites_note_type_above_one_to_zero` | `FUN_0043a630` (`EV_GAME`) | CONFIRMED | Comment cites EV/seam. |
| `set_note_tail_keeps_only_the_four_exe_supported_values` | 0..=3 clamp is `FUN_0056bf40` (`ev_59d51f51…`); `FUN_0043a630` rewrites >3 to 2 (`EV_GAME`) | CONFIRMED | Comment corrected to `FUN_0056bf40` for the clamp and `0x43a630` for the >3->2 rewrite. |
| `fifth_tail_value_lights_no_guide_button` | `FUN_0043a7c0` guide switch cases 0..3 only (`EV_GAME_CLICK`) | CONFIRMED | Comment cites EV/seam. |
| `ini_load_rewrites_the_raw_defaults_of_mode_and_blend_half` | `FUN_0043a630`: Mode 0->2, BlendHalf 3->1, LongnoteMode default 3 -> 1 (`EV_GAME`, `ev_323ac08e…`); song-setup `FUN_0056f900` keeps raw default 3 (`ev_621327cb…`) | CONFIRMED | Fixed code: `load_text` rewrites LongnoteMode 3->1; separate `song_setup_longnote_mode_text` keeps 3; test asserts both. |
| `longnote_switch_counts_only_value_one_as_used` | `FUN_0056e170` case 6 `+0x17d8 == 1` (`0x56e170`, file `0x16e372`) | CONFIRMED | Comment added with seam. |
| `cue_pan_reads_the_payload_pan_step_with_the_center_default` | `FUN_00551b20` file `0x151b20`, ev_74bbaa2d… | CONFIRMED | Comment added; no fresh read this pass (Playing prior pin). |
| `cue_gain_high_bank_forces_the_default_volume_step` | `FUN_005703f0` file `0x1703f0`, ev_7bda32e1… | CONFIRMED | Comment added; no fresh read this pass. |
| `sound_volumes_default_to_full_on` | `FUN_005517a0`/`FUN_005516d0`/`FUN_00551580` (`EV_SOUND`) | CONFIRMED | Comment cites EV/seam. |
| `first_sound_knob_moves_game_music_and_effect_words_together` | `FUN_00551710` writes Sound/BGVolume and calls `FUN_0054baa0(...,1)` which writes Sound/GameBGVolume (`EV_SOUND`, `EV_SOUND_AUX`) | CONFIRMED | Comment replaces stale file pin with the fresh `0x551710`/`0x54baa0` chain. |
| `slider_steps_stay_inside_the_byte_domain` | `FUN_0043bf30` row 3 (`0x26200008/9`) step 4 clamp 0..255 (`EV_SOUND`) | CONFIRMED | Comment cites EV/seam. |
| `ini_write_order_matches_exe_save_path` | `FUN_0043ab00` writes NOTE, MODE, LONGNOTEMODE, NoteScreen in order (`EV_GAME`) | CONFIRMED | Comment cites EV; Key/Sound sections are the port profile's trailing writers. |
| `option_ini_round_trip_keeps_every_section` | exe writers are per-section `WritePrivateProfileStringA` (`EV_KEY_LOAD`, `EV_GAME`, `EV_SOUND`; `ev_66c52150…`, `ev_b4e7a087…`) | CONFIRMED | Fixed code: `save_section_to_dir` writes one group (Game/Key7/Key3/Sound) and preserves others; test round-trips all sections. |
| `mode_toggle_collapses_the_shared_bind_table_to_mode_defaults` (renamed `mode_toggle_switches_the_active_map_without_wiping_tables`) | `FUN_004383d0` -> `FUN_00547d50`/`FUN_00547d70` -> `FUN_005454c0`/`FUN_00545770`; `FUN_00439780`/`FUN_00439000` (`EV_KEY_INIT`, `EV_KEY_LOAD`; ev_9dbb3a1f…) | CONFIRMED | Fixed code: `set_three_key` switches the active map without wiping either table; `reload_mode_bind_section` reloads the saved section; profile load keeps the 7K Key map active; test updated. |
| `default_button_restores_the_active_mode_defaults` | `0x25200015` -> `FUN_00547cf0(0)`/`FUN_00547d10(0)` -> `FUN_005437f0`/`FUN_00543510` (`EV_KEY_INIT`, `EV_KEY_LOAD`) | CONFIRMED | Comment cites EV/seam. |
| `missing_option_ini_falls_back_to_the_exe_defaults` | `FUN_0043a630`, `FUN_005454c0`, `FUN_00545770` (`EV_GAME`, `EV_KEY_LOAD`) | CONFIRMED | Comment cites EV/seam. |
| `unknown_dik_keeps_the_lane_default_but_preserves_the_raw` | `FUN_005437f0` stores raw `KEY_n` byte; `FUN_005441b0` indexes the 256-byte key-state array by that byte (`EV_KEY_LOAD`, `ev_66c52150…`, `ev_94742893…`) | CONFIRMED | Fixed code: lane map is `[Option<KeyCode>; 7]`; unknown DIK 222 maps to `None` (no default substitution) and raw `KEY_1=222` round-trips. |
| `profile_lookup_ignores_case_like_the_win32_api` | Win32 profile API case folding; seam parser contract | CONFIRMED | Comment added (seam). |
| `dik_map_covers_the_seven_exe_defaults_both_ways` | `FUN_005437f0` 7K defaults S D F Space J K L (`EV_KEY_LOAD`) | CONFIRMED | Comment cites EV/seam. |
| `dik_map_covers_the_exe_37_key_table_both_ways` | `FUN_00438080` table + `FUN_00439230` search (`EV_KEY_INIT`) | CONFIRMED | Comment cites EV/seam. |
| `three_key_defaults_bind_lshift_rshift_enter` | `FUN_00543510`/`FUN_005454c0` 3Key KEY_1/3/4 = 0x2a/0x36/0x1c (`EV_KEY_LOAD`) | CONFIRMED | Comment cites EV/seam. |

## `screens/game/mod.rs` (38)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `click_staged_room_option_opens_options_over_room` | Room OPTION code `0x1320000b` (census pin) -> `PlanetModal::Options` | CONFIRMED | Comment cites live chain; room handler not re-read this pass. |
| `gear_release_inside_opens_the_options_dialog` | planet gear code `0x19200011`; live chain press/release | CONFIRMED | Comment cites live chain; gear handler not re-read. |
| `promo_heartbeat_pulses_behind_a_planet_options_modal` | CStatePlanet update `0x48e3b0` (docs/wine-boot) behind modal | CONFIRMED | Comment cites live chain; exe update not re-read. |
| `promo_clock_keeps_rotating_behind_an_options_modal` | same `0x48e3b0` | CONFIRMED | Comment cites live chain; exe update not re-read. |
| `options_keytest_latches_its_active_record_across_release` | KEYTEST `0x2520a005` kind `0xa000`: style 6 (`FUN_0042f5a0(6)`); `FUN_004f6a30` toggles `+0x60`, `FUN_0042f7c0` record 1 or `FUN_0042f810` rest; `FUN_004f6e20` leaves selected record standing; `FUN_00437e80` zeros key test/mode, `FUN_00438080` resets KEYTEST and dispatches 3KEY (`FUN_00433b60(1)`/`FUN_004383d0`), `FUN_004383d0` refuses 7KEY while key test on and clears only 7KEY's own latch; `FUN_00476330` destroys controls on close; `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`, `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5`, `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`, `ev_d73a1c116c8a1d2280b957ddf2bb20f759f7e672a1b9d22ef1d1f04ba0e1b5fa`, `ev_3708e132814fd55c413f26568ddc77e9be00c5aa40d59fd7f2f17265b41885c3` | FIXED CODE | `DialogFrameState` tracks per-control latches, opens 3K with 3KEY latched, clears host latches on dialog close/open and resets key test/mode to off/3K; regressions pin the exe-reachable KEYTEST+7KEY two-latch state (7K then KEYTEST), key-test-gated 7KEY refusal clearing only its own latch, and reopen reset; red: release returned hover vs latched active. |
| `options_sheets_paint_rest_hover_and_active_frames` | kind-0 buttons (`0x25100001`, `0x26100001`, `0x2f100001`) style 6: rest base 0, hover `FUN_0042f850` record 0, press `FUN_0042f7c0` record 1, release `FUN_004f6e20` record 0, leave `FUN_0042f810`; `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`, `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5` | CONFIRMED | Existing frame sequence matches fresh style-6 statics. |
| `options_tab_press_holds_its_active_frame_until_release` | `CDOption` primary vtable `0x644fc4` `+0x24=0x4383c0` empty, `+0x28=0x4383d0`; `CDOptionSound` `0x6452bc` `+0x28=0x43b2b0`; `FUN_00433840` routes event 1/code10 down, event2/code10 release; `ev_68a20350e404b623df2de545e63406807f95632d276458753eefe5bd396261ed`, `ev_85854d42d55650b30b863aa8fa7828f76d18246909d4103264baaf0565284ce8`, `ev_107a9e9092155769be06d949d958abe481d755b620fbe72921e91f6a69b6152d`, `ev_912c7f8276393811b3881246ab11418db4328ac77faf7e2d6f39f17043633772`, `ev_695a5cb1eed026049c0e192ce896717186783ac2672438ce8aa31ee79df98e00` | CONFIRMED | Tab/flip stays release-inside; held face from down arm. |
| `options_sheets_paint_one_body_on_hover_and_tab_switches` | seam paint invariant; modal paint path | CONFIRMED | Comment added (seam + live chain). |
| `gear_disc_opens_options_and_escape_closes_it` | `CDOption` ctor state, Escape close (`EV_GAME`); gear `0x19200011` | CONFIRMED | Comment cites live chain and EV. |
| `options_dialog_clicks_preserve_tab_rebind_and_settings_outputs` | `FUN_0043bf30`/`FUN_00439f40` click arms (`EV_SOUND`, `EV_GAME_CLICK`, `EV_GAME`, `ev_323ac08e…`, `ev_66c52150…`) | FIXED CODE | Golden hash rebased to `0x39003D02E762B462` after NoteType2->0, effect High=2, LongnoteMode 3->1 load, Option lane map, and separate 3K table. |
| `options_key_tab_rebind_answers_on_the_new_lane` | `FUN_00438e80` (`EV_KEY_INIT`) | CONFIRMED | Comment cites live chain and EV. |
| `key_tab_rebinds_all_seven_lanes_to_their_dik_codes` | `FUN_005437f0` raw DIKs + `FUN_00438e80` (`EV_KEY_LOAD`, `EV_KEY_INIT`) | CONFIRMED | Comment cites live chain and EV. |
| `three_key_lane_buttons_arm_the_kept_family_lanes` | `FUN_004395e0` skips index 1, writes `+0x18b` (`EV_KEY_INIT`) | CONFIRMED | Comment cites live chain and EV. |
| `key_tab_rebind_takes_lshift_rshift_enter_and_the_symbol_keys` | `FUN_004395e0` index < 0x25 (`EV_KEY_INIT`) | CONFIRMED | Comment cites live chain and EV. |
| `key_tab_rebind_takes_symbols_in_seven_key_mode_and_refuses_enter` | `FUN_00438e80` index < 0x24 (`EV_KEY_INIT`) | CONFIRMED | Comment cites live chain and EV. |
| `key_tab_binds_every_exe_table_key_in_three_key_and_seven_key_modes` | readers `FUN_004395e0`/`FUN_00438e80`, `FUN_00439230` (`EV_KEY_INIT`) | CONFIRMED | Comment cites live chain and EV. |
| `options_key_tab_rebind_refuses_unmappable_keys` | `FUN_00439230` sentinel; Escape close (`EV_KEY_INIT`) | CONFIRMED | Comment cites live chain and EV. |
| `options_sound_tab_steps_move_volumes_with_exe_bounds` | `FUN_0043bf30` row 3 `0x26200008/9` (`EV_SOUND`) | CONFIRMED | Comment cites live chain and EV. |
| `sound_slider_steps_repaint_every_right_cap_in_both_directions` | `FUN_0043b690` + `FUN_0043bf30`; divisor 204 is row 2, rows 0/1/3 divide by 255 (`EV_KNOB_ASM`, `EV_SOUND`) | WRONG TEST | Row 3 step count 16 (old misplaced 204 saturation) changed to 1; comment cites EV. |
| `sound_tab_four_sliders_step_by_four_and_stay_in_byte_bounds` | `FUN_0043bf30` rows: row 0 coupled BG/GameBG, row 1 master `NoteBG=floor(v*204/255)+51`, row 2 floor 51, row 3 NoteKey (`EV_SOUND`, `EV_SOUND_AUX`) | FIXED CODE | Expected words corrected `[4,4,4,4]` -> `[4,4,55,4]`; row 2 comments now say NoteBG; slider clicks also write the Sound section when rooted. |
| `options_game_tab_buttons_map_to_the_pinned_ini_values` | `FUN_00439f40`: `0x2f209008` NoteType2->0, `0x2f209007` NoteType1->1; effect Low/Normal/High -> 0/1/2 (`EV_GAME_CLICK`) | FIXED CODE | Click mapping and paint check inverted to exe raw values; test expects NoteType 0 and effect 0 for Low. |
| `options_tab_switches_ride_the_staged_codes` | `FUN_004383d0`/`FUN_0043b2b0`/`FUN_00439f40` switch cases (`EV_KEY_INIT`, `EV_SOUND_PANEL`, `EV_GAME_CLICK`) | CONFIRMED | Comment cites EV; slot persistence across tabs is a port seam (exe sheets are separate objects). |
| `options_tab_switches_open_each_own_staged_sheet` | six sheet-owned switch codes (`EV_KEY_INIT`, `EV_SOUND_PANEL`, `EV_GAME_CLICK`) | CONFIRMED | Comment cites EV/live chain. |
| `key_tab_save_rejects_zero_or_duplicate_binds_before_writing` | validators `FUN_00439170` (7K) / `FUN_004394c0` (3K skips index 1) (`EV_KEY_PAINT`); 3Key writer `FUN_00543510`/`FUN_005454c0` | CONFIRMED | 3KEY entry creates `[3Key]` defaults; duplicate/zero clicks leave the file unchanged; valid save writes `[3Key]`. Comment cites EV. |
| `options_save_commits_beside_the_install_root` | Key SAVE `0x25200016` -> `FUN_00547cf0` -> `FUN_005437f0` writes Key/KEY_1..7 only (`EV_KEY_INIT`, `EV_KEY_LOAD`) | WRONG TEST | Clicks Key SAVE on the Key tab; per-section save writes the `[Key]` section and reload matches. |
| `options_exit_closes_without_saving` | Key EXIT `0x25200017` no ini write; Sound EXIT `0x26200012` commits (`EV_KEY_INIT`, `EV_SOUND_PANEL`); 3KEY entry writes missing 3Key defaults (`FUN_005454c0`) | WRONG TEST | Sets a working bind (`KEY_1=44`) before EXIT and compares file before/after; a save on EXIT would write `KEY_1=44` and fail. |
| `options_default_restores_the_exe_defaults_per_tab` | Game DEFAULT `0x2f20000d` -> `FUN_0043ad20` + `FUN_0043ab00` (`EV_GAME_CLICK`, `EV_GAME`) | WRONG TEST | Clicked NoteType2 expecting 1; now clicks NoteType1 (exe `0x2f209007` -> 1) before DEFAULT; comment cites EV. |
| `game_tab_default_restores_the_pinned_longnote_raw_default` (renamed `game_tab_default_leaves_the_longnote_mode_unchanged`) | `FUN_0043ad20` leaves `+0x198` LongnoteMode untouched (`EV_GAME`) | WRONG TEST | Code `reset_game` no longer resets LongnoteMode; test asserts DEFAULT keeps the used value 1. |
| `options_game_triplet_takes_effect_only_on_save` | `FUN_0043ab00` copies `+0x194/+0x198/+0x19c` to runtime `+0xa34/+0xa38/+0xa3c` after ini writes; only Game SAVE copies runtime (`EV_GAME`, ev_323ac08e…) | CONFIRMED | Save now copies runtime only for `OptionSaveSection::Game`; Sound EXIT/switch and Key SAVE leave runtime unchanged. |
| `in_song_mix_follows_all_four_pinned_volume_words` | `FUN_00551710`/`FUN_0054baa0` and getters (`EV_SOUND`, `EV_SOUND_AUX`) | CONFIRMED | Comment cites EV/live chain; passes under corrected slider rows. |
| `scene_bgm_cue_scales_with_the_bgmusic_volume` | `FUN_0054baa0` sets `+0x68/+0x6c` (`EV_SOUND_AUX`) | CONFIRMED | Comment cites EV/live chain. |
| `bgmusic_slider_re_cues_the_lobby_track_without_a_scene_change` | `FUN_0043bf30` row 0 -> `FUN_00551710` -> `FUN_0054baa0` (`EV_SOUND`, `EV_SOUND_AUX`) | CONFIRMED | Comment cites EV/live chain. |
| `slider_apply_cues_two_but_reset_and_cancel_do_not` | Sound `0x26200010/11/12` (`FUN_0043b2b0`, `EV_SOUND_PANEL`); Key EXIT `0x25200017` (`FUN_004383d0`) and Game EXIT `0x2f20000f` (`FUN_00439f40`) also call `FUN_00551870(2,0)` | CONFIRMED | Comment corrected: all three tab exits (and tab switches id 9) cue; cover added by `key_and_game_option_exits_cue_slot_two`. |
| `option_tab_switch_and_channel_exit_cue_their_pinned_ids` | sheet switch codes `0x2660000e/f`, `0x2f600010/11` (`EV_SOUND_PANEL`, `EV_GAME_CLICK`) | CONFIRMED | Comment cites EV; cue index 9 map unchanged. |
| `sound_tab_entry_stops_the_lobby_track_before_the_sound_knobs` | `FUN_0043af70` calls `FUN_00551850(1)` then `FUN_00551820(0,1)` (`EV_SOUND_ENTRY`, `EV_SOUND_AUX`) | CONFIRMED | Comment cites fresh EV. |
| `options_save_click_commits_ini_at_the_staged_rect` | Key SAVE `0x25200016` -> `FUN_00547cf0` -> `FUN_005437f0` writes `Key`/`KEY_1..7` (`EV_KEY_LOAD`, `EV_KEY_INIT`) | WRONG TEST | Assertion `[Sound]` changed to `KEY_1=` (exe Key SAVE writes only the Key section); comment cites EV. |
| `options_exit_click_closes_at_the_staged_rect` | Key EXIT `0x25200017` (`EV_KEY_INIT`) | CONFIRMED | Comment cites live chain and EV. |
| `options_key_tab_clicks_arm_rebind_and_switch_tabs_at_staged_rects` | `FUN_00438e80` + `0x25600018` SOUNDSET (`EV_KEY_INIT`) | CONFIRMED | Comment cites live chain and EV. |

## `screens/paint.rs` (2)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `option_sheets_paint_on_their_hit_rects` | `FUN_0042f040`/`FUN_0042fff0` skip frame 0, `FUN_0042f870` frame set (`EV_RECT`, ev_59ae8dd8…) | CONFIRMED | Comment cites EV and seam rule. |
| `keytext_sheet_paints_one_frame_per_key_button` | `FUN_00438080`/`FUN_00439780` one record per key cell (`EV_KEY_INIT`, `EV_KEY_PAINT`) | CONFIRMED | Comment cites EV and seam rule. |

## OPEN items — next evidence steps

| test / code | OPEN behaviour | next evidence step |
|---|---|---|
| Per-sheet rendered A/B packs (follow-up to closed static frames) | static style-6 record mapping is now pinned; the rendered hover/press crop pairs are still absent (`docs/dialog-frame-states.md`) | one qualified rest/press pack per option sheet (and tab press timing) if a pixel claim is required |
| Sound bar art clip width | exe clip width source is the control rect from `FUN_0042fe40`/`FUN_0041e230`; port still uses `.bnd` track 229 vs 239 art | stopped-state read of the Sound bar control rect or a qualified rest capture to pin 229 vs 239 |
| `sound_tab_entry_stops_the_lobby_track…`/`bgmusic_slider_re_cues…` | setter/selector static pinned; live song-audio application and rig SAVE-diff stay OPEN | rig move-one-slider SAVE-diff plus Playing capture |
| Game registry writes (`FUN_00415eb0`/`FUN_00415d90`) | exe Game SAVE writes `3DEffectLevel` (<3) and `3D_Mode` to the registry; port has no registry and keeps effect words in memory | map registry values into the port profile or a registry shim when the Game SAVE / load path is wired |
| Playing-entry key table choice | exe Playing entry picks 3Key or Key by chart key mode (`FUN_004e47a0`/`FUN_004eb8a0`, ev_8b827287…, ev_6d199c8f…); port keeps the profile-load 7K map active and only changes it on Options toggles | select the table at Playing entry from the chart key mode |

## Added tests (not in the assigned 85)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `per_section_save_keeps_other_sections` | `FUN_0043ab00`, `FUN_005437f0`, `FUN_00543510`, Sound setters (`ev_323ac08e…`, `ev_66c52150…`, `ev_b4e7a087…`) | NEW | Pins Game/Key7/Key3/Sound section writes, unknown-section preservation (`[Custom] KeepMe=7`), and 3Key reload. |
| `game_default_copies_effect_fallback_only_in_active_3d_mode` | `FUN_0043ad20`, `FUN_00415e20`, `FUN_00415eb0` (`ev_037c4fc0…`, `ev_32d8c66d…`, `ev_323ac08e…`) | NEW | Pins `+0x188 = +0x18c` only when `+0x190` is 1 or 3, and `+0x190 = 3`. |
| `mode_toggle_reloads_saved_sections_and_applies_profile_defaults` | `FUN_005454c0` (3Key zero->default + write-back), `FUN_00545770` (Key missing->default), byte cast for >255, `ev_9dbb3a1f…`, `ev_66c52150…` | NEW | Pins reload of saved sections, byte wrap (300->44, 273->17), default write-back `KEY_3=54`, and Key explicit 0 stays 0. |
| `key_mode_toggle_reloads_the_saved_profile_section` | `FUN_005454c0`/`FUN_00545770` via `OptionsDialog::click_key_tab`; profile load keeps 7K Key map, Key sheet entry loads 3Key (`ev_8b827287…`, `ev_6d199c8f…`) | NEW | Live-chain test: profile load shows 7K KeyQ; Key sheet entry switches to 3K defaults; 7KEY toggle reloads saved Key_1=16. |
| `sound_exit_switch_and_key_save_leave_the_game_runtime_triplet_unchanged` | `FUN_0043ab00` copies runtime only; `FUN_0043b2b0` Sound EXIT/switch and `FUN_005437f0`/`FUN_00543510` Key SAVE do not (`ev_323ac08e…`) | NEW | Pins runtime triplet unchanged through Sound EXIT, Sound switch, and Key SAVE. |
| `key_and_game_option_exits_cue_slot_two` | Key EXIT `0x25200017` (`FUN_004383d0`, ev_2f39146a…), Game EXIT `0x2f20000f` (`FUN_00439f40`, ev_1f57c8cd…) call `FUN_00551870(2,0)` | NEW | Pins cue slot 2 for Key and Game exits. |
| `dialog_frame::tests::latches_are_per_control_and_clear_on_dialog_close` | `FUN_004f6a30` VA `0x4f6a30` per-control `+0x60`; `FUN_00476330` VA `0x476330` destroys controls on close; `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`, `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67` | NEW | Pins KEYTEST kind `0xa000` and 7KEY kind `0x1000` latches coexisting; toggling one leaves the other; close clears remaining latches. |
| `options::tests::key_test_gates_7key_and_open_resets_mode_and_key_test` | `FUN_00437e80` VA `0x437e80` ctor zeroes key-test `+0x1c8`/mode `+0x1cc`; `FUN_00438080` VA `0x438080` resets KEYTEST and runs 3KEY; `FUN_004383d0` VA `0x4383d0` refuses 7KEY while key test on; `ev_d73a1c116c8a1d2280b957ddf2bb20f759f7e672a1b9d22ef1d1f04ba0e1b5fa` | NEW | Data-independent seam guard: Key open starts 3K/key-test-off; KEYTEST gates 7KEY and leaves mode unchanged; reset restores 3K/key-test-off. |

## Counts

| verdict | count |
|---|---|
| CONFIRMED | 71 |
| WRONG TEST | 6 |
| FIXED CODE (WRONG CODE) | 8 |
| OPEN DEVIATION | 0 |
| **total assigned** | **85** |

Notes: `options_key_mode.rs` (0 tests), `paint/options_game.rs` (0 tests).
Renamed tests this pass: `note_key_knob_uses_divisor_204_and_saturates_at_the_track_end`
-> `note_bg_knob_uses_divisor_204_from_the_fifty_one_floor`;
`game_tab_default_restores_the_pinned_longnote_raw_default` ->
`game_tab_default_leaves_the_longnote_mode_unchanged`;
`mode_toggle_collapses_the_shared_bind_table_to_mode_defaults` ->
`mode_toggle_switches_the_active_map_without_wiping_tables`.
Playing-owned tests edited for compatibility with the corrected NoteBG 51
floor: `song_cues_route_gain_by_played_slot_not_by_pump`,
`high_bank_decoded_id_zero_reads_the_note_bg_word` (now set NoteBG 0 via
`OptionsSettings::load_text`, the exe profile path).
`key_tab_save_rejects_zero_or_duplicate_binds_before_writing` now uses the
real 3Key default DIK 0x36 on lane 2 for the duplicate case after the
3Key table became separate from the 7K Key table; 3KEY sheet entry
writes missing 3Key defaults (`FUN_005454c0`) so the test compares file
content before/after rejected saves. The two toggle tests now use unique
temp directories (`-toggle-sections-<pid>` and `-toggle-dialog-<pid>`).
The live lane map (`lane_bindings`, `Keymap`) now carries
`Option<KeyCode>` per lane; an unknown DIK has no KeyCode and no default
substitution.
