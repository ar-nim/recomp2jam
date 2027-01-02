# Playing-legs test audit (OTwo.exe 7.55)

Scope: every assigned Playing-leg test under `crates/recomp2jam/src`
(live Playing legs, `session/playing_wire_tests.rs`, Result transitions,
Playing paint/art in `shots.rs`, the Playing session guards, the live
Result-retry leg and the `live_art.rs` walk leg). 84 tests.
Binary: `/home/arnim/scratch/run-full/OTwo.exe`, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
All evidence IDs below are fresh REA reads from this audit (Ghidra 12.2
via REA).

Fresh evidence legend:

- `E_APP1` = `ev_a2f2a93b4f183da921e38773ae847d8d97e9455190d24e47ba2979d24ba51742`
  — `FUN_004dc750` (solo applier), `FUN_004dcab0` (team applier),
  `FUN_0050ddf0`, `FUN_004ed650`, `FUN_004e21c0`, `FUN_00541620`,
  `FUN_00578110`, `FUN_0056eca0`, `FUN_0056eea0`, `FUN_0056b730`.
- `E_TICK` = `ev_e2571ddaaffd375602c0ed14f4052e76ce00a4f012709e6b0b6864dfa79e8818`
  — `FUN_0042f040`, `FUN_0042f870`, `FUN_0042f5a0`, `FUN_0042f400`,
  `FUN_0042f780`, `FUN_0042f4f0`, `FUN_0042fe90`, `FUN_004deec0`,
  `FUN_004de400`, `FUN_00576540`.
- `E_CTOR` = `ev_56b57ab18db3be10dbc135424c6c0acb234a1762a4ae53f93ae982e5c3c7a9f5`
  — `FUN_0042ff10/ffa0/fed0/ea30/fe40/41e0f0`, `FUN_004e3a70/50`,
  `FUN_004d8940` ctor defaults.
- `E_PAINT` = `ev_ffc574bfc2ed69a66a58776ab7ead722c9fee06621a9723881b90a08e2b4768c`
  — `FUN_0048c570` paint vector walk, `FUN_004e8cf0` anim tick,
  `FUN_004e7850` team applier.
- `E_HANDLERS` = `ev_470a9933f197604eb4320fa81dd6a3d4a76bb68a925a889abc25380e398a4b58`
  — `FUN_004c2cf0`, `FUN_004c2f00`, `FUN_0055fa20`, `FUN_0055e740`,
  `FUN_004ec700`, `FUN_004e9030`, `FUN_004ef920`, `FUN_004e9b70`,
  `FUN_004f20c0`, `FUN_004de7e0`.
- `E_SOLOAPP` = `ev_058a033092ad853660ec52313e3ec400a7de080b7053986657b9f70bd1cf8312`
  — `FUN_004ee600` solo applier, `FUN_0048b2d0` factory,
  `FUN_0048cc40`, `FUN_004db6e0` song start, `FUN_004ea9f0`.
- `E_4035` = `ev_e68edcb9ea35a005b35642e4aae03ea69321fcd16f55aeddefa676e02112ec25`
  — `FUN_005598b0` 4035, `FUN_00559990` 4037, `FUN_00559a10` 4039.
- `E_SINK2` = `ev_c214880aabbd806788cfca7c352cbbddb1cf4afa5806770c4161b8573c637a84`
  — `FUN_004c1b90` Result entry, `FUN_004daba0`, `FUN_0056bed0` hold
  width, `FUN_0056e170` rating sink, `FUN_00563db0` 4049, `FUN_00563fe0`
  4050.
- `E_SETSTR` = `ev_ee911166f2550aa6729d281285c2c5805513f9e19824c938d8ebaab3cd3360ee`
  — `FUN_005703f0`, `FUN_00541580` (+0x2168), `FUN_00541460` (+0x217c),
  `FUN_005407b0` (+0x2150 life).
- `E_FOCUS` = `ev_b63546d23d8a4d4499201c549af3941b931a27b84cd33926a37119d95dbbf579`
  — `FUN_005a4b90` focus handler end to end.
- `E_STRS` = `ev_798629219a461a53e9080d432aecc7edfa2afd10889963e718d0e7a54f2dc187`
  — bytes at `0x650d08` (대기실로), `0x650d38` (로비로), `0x650d68` (Room으로).
- `E_TABLE` = `ev_5815239604b9068818d98bfa102197a05f9b6829fc125791b060ea798ba69b4e`
  — VA `0x67e120` digit-origin table bytes.
- `E_PLAYER` = `ev_492ea3f440c9450dd2ea5e43f84771a3d8cbcbcf00f31f0097deba54992fceae`
  (+ `ev_6b4a398843bcd8463d8cdaacc830f7867eeb7de7e03e0ca2d33be878019271bd`,
  `ev_230ecfb017a8b6d6f6c6ceed7a54a1fc311921f2270d7f350a469c861969d109`,
  `ev_56fa7a01a5b02898c57e027ac6c7fcc1ba3ab38b4c0896e5eeb7a7801a5b743b`)
  — player-info snapshot/copier, scorer, `+0x215e` setters.
- `E_RELAY` = `ev_4ee782c60566728386e115cb1150cb0f6b09ecda865b8577e646f9e061f28aa3`
  — 4052/54/56 forwarders, 4045 parser, 4047 flag, UHP `FUN_0058d580`.
- `E_PUSH` = `ev_1bc78fff…` / `ev_cba7ebc7…` / `ev_f05ff497…` — the three
  caption pushes in `FUN_005a4b90`.
- `E_SCAN` = `ev_73c7173d…` / `ev_d566c25b…` / `ev_373ae367…` / `ev_9e59e80d…`
  — displacement reads of `+0x215e`, `+0x397e`, `+0x396e` (no `+0x215a`).

## Rows

| # | test | exe site + evidence IDs | verdict | one-line change note |
|---:|---|---|---|---|
| 1 | `live_playing_render_legs::live_colorkeyed_playing_figure_uploads_from_boot` | `FUN_004dc750` backdrop +0x53c; paint order `FUN_0048c570` vector; `E_APP1`, `E_PAINT`, `E_SOLOAPP` | CONFIRMED | fixed stale `FUN_0050ddf0` attribution to the paint-vector order; added doc above `#[test]`. |
| 2 | `live_playing_row_copy_skips_the_authored_key_from_boot` | `FUN_004ed650` idx0 no frame setter; `FUN_0042f040` frame-0 hide; `E_APP1`, `E_TICK` | CONFIRMED | doc comment with fresh evidence above `#[test]`. |
| 3 | `live_packed_run_body_lands_each_run_at_its_staged_offset_from_boot` | same hidden chat control; `E_APP1`, `E_TICK` | CONFIRMED | doc comment with fresh evidence. |
| 4 | `live_frame_index_word_selects_the_painted_stage_frame_from_boot` | `FUN_004ed650` EXIT no frame setter; `FUN_0042f040`; frame clamp `FUN_0056b730`; `E_APP1`, `E_TICK` | CONFIRMED | doc comment; pure selector seam noted. |
| 5 | `live_frame_count_bounds_the_staged_playing_animation_from_boot` | same EXIT hidden rule; `E_APP1`, `E_TICK` | CONFIRMED | doc comment with fresh evidence. |
| 6 | `live_bp_buffer_bar_stays_empty_at_jam_zero_from_boot` | BP fill word pill stock `DAT_0077ee6c`, `FUN_004e9b70`/`4ef920`/`4f20c0`; `E_HANDLERS` | CONFIRMED | fixed comment: fill is pill stock (0 at boot), not jam; legacy slug kept. |
| 7 | `live_staged_playing_geometry_travels_with_the_figure_from_boot` | staging seam + pill-stock BP fill; `E_HANDLERS` | CONFIRMED | fixed BP comment + doc line. |
| 8 | `live_transformed_playing_image_keeps_the_staged_position_and_size_from_boot` | bound `State_Playing.bnd` rect verbatim; model shell fill inside rect; sprite-transform arm OPEN; `E_SINK2` | FIXED TEST | post-merge drift: the old +4 offset leaked staged sprite rows; now asserts the bound rect and model shell, sprite transform OPEN. |
| 9 | `live_control_frame_count_stages_one_frame_from_boot` | EXIT frame-0 hide; count clamp `FUN_0056b730`; `E_APP1`, `E_TICK` | CONFIRMED | doc comment with fresh evidence. |
| 10 | `live_staged_hold_body_column_ignores_the_note_tail_pair` | `FUN_0056bed0`: `trunc(((scale-1)*y+x)*speed/160)` clamp 0..120 (`ev_c214880a…`); `FUN_0056eea0` body column ignores scalar; scalar clips separate CNewNote procedural tail layer: `FUN_0056bad0` builds three 120x121 `CImageSurface`s at CNewNote `+0x90/+0x13c/+0x1e8` and sets lane pointers `+0x74..+0x8c` pattern `[0,1,0,2,0,1,0]` (`ev_3991d480cf0fc105d54a693c072bf07f182cb4ee86c56218d16f0d871251c7de`); per-frame `FUN_004de7e0` (`ev_06226233fc9f54e3c3d00d15a12b357a61242c7477187056d794f99319d08387`) -> `FUN_00571060` -> `FUN_0056c670` -> `FUN_0056c810` segment list -> `FUN_0056c2f0` clipped blit (`ev_09d88e1e0bd1956f8553612888a5c755ad3a6bd33ec4ba548abc7683f1fc7380`) | OPEN DEVIATION | Rewrote live leg to pin the staged `Note_Image` body column as width-independent (`measured == 0`, pair 0 vs 3 scalar widths 0/27); fallback `TAIL_BEAM` width stays pinned by `selecting_note_tail_pair_changes_the_painted_hold_width`. Shell does not paint the procedural tail layer yet. Next evidence step: implement the `FUN_0056bad0` procedural surfaces and `FUN_0056c2f0` width clip (or capture-verify a staged equivalent), then pin pair 0 vs pair 3 pixel change on that layer. |
| 11 | `live_long_note_combo_hides_after_the_hold_chain_breaks` | `FUN_004e21c0` 1000 ms one-shot +0x1818; sink case 0xe arms timer; `E_APP1`, `E_SINK2` | CONFIRMED | doc comment; photo digit anchor noted OPEN in ledger. |
| 12 | `live_song_start_keeps_the_exe_lane_note_inks` | `FUN_0056eca0`->`FUN_0056b730` lane sprite, no colour arg; `E_APP1` | CONFIRMED | doc comment with fresh evidence. |
| 13 | `live_playing_shell_legs::live_playing_shell_scene_cues_replace_the_active_record_from_boot` | Planet cue 9 loop / Loading+Playing silence (`docs/audio-cue-entry-stop-statics.md`, `Screen::bgm_cue`); Result cue 0x13 belongs to row 17 (`E_SINK2`) | CONFIRMED | doc comment corrected to the scene-cue table (no Result claim). |
| 14 | `live_playing_shell_legs::live_playing_shell_flash_frames_change_across_paint_at_from_boot` | Note_Click event 100 requires a Cool/Good hold head: payload bit 25 set, bit 24 clear (`FUN_0056e170` case 1 Cool 0x56e550 / Good 0x56e6cf gate `0x3000000 == 0x2000000`, `ev_5bc4842d…`, `ev_72ad92f7…`, `ev_14ac3e61…`); `FUN_004ec700` case 100 -> `FUN_0042f400(0,0x1e,0,0)` (30 ms, `E_HANDLERS`, `ev_db1f3d1a…`); shell `HIT_BURST_FRAME_MS` = 0x1e | CONFIRMED | test loads a hold head and asserts the staged burst markers ink frame 1 (0x7C00) at 1000 ms and frame 2 (0x001F) at 1050 ms; doc has bit-25 rule. |
| 15 | `live_playing_shell_legs::live_empty_lane_press_paints_no_code_nine_burst_from_boot` | code 9 sink case 9 -> `FUN_005703f0` only, no event 100 (`ev_14ac3e61…`, `ev_47936b6e…`); event 100 only on Cool/Good hold head (payload bit 25 set, bit 24 clear; `FUN_0056e170` case 1, `ev_5bc4842d…`, `ev_72ad92f7…`) | FIXED TEST | reversed the wrong burst assertion to no burst; shell now gates burst to Cool/Good hold heads. |
| 16 | `live_playing_shell_legs::live_keyup_rates_only_the_armed_tail_and_keeps_the_next_head_from_boot` | `FUN_00576540` key-up `+0x864[lane]`, windows 7/19/26; `E_TICK` | CONFIRMED | doc comment with fresh evidence. |
| 17 | `live_playing_shell_legs::live_result_cue_delivers_decoded_bg_result_to_the_recording_backend_from_boot` | `FUN_004c1b90` cues 0x13 once; `E_SINK2` | CONFIRMED | doc comment with evidence. |
| 18 | `live_playing_shell_legs::live_judge_outcomes_repaint_life_gauge_and_break_combo_from_boot` | scorer Miss arm `0x570510`, life switch `0x570f90`, combo clear; `E_PLAYER`; fallback colours shell-side | CONFIRMED | doc comment notes colour probes are the shell fallback, not exe art. |
| 19 | `live_playing_shell_legs::live_judgement_word_inks_the_pinned_centre_with_the_rated_tier_from_boot` | `FUN_004deec0` + `FUN_0042f400`/`42f040`; centre (126,368) capture-pinned; `E_TICK` | OPEN DEVIATION | marked OPEN: word rect setter untraced; next step named. |
| 20 | `live_playing_shell_legs::live_judgement_word_leaves_note_ink_outside_the_half_size_word` | half-scale 0.5 `FUN_004deec0` type-3 arm; centre capture-pinned; `E_TICK` | OPEN DEVIATION | marked OPEN for capture-pinned centre; next step named. |
| 21 | `live_playing_shell_legs::live_next_scene_cue_replaces_the_recorded_result_track_from_boot` | `FUN_004c1b90` 0x13 once then Room 3 loop; `E_SINK2` | CONFIRMED | doc comment with evidence. |
| 22 | `live_playing_input_legs::live_focus_off_and_on_reach_the_booted_scene_bgm_stop_hook` | `FUN_005a4b90`: deact `FUN_00551850(0)`, act `FUN_00551820(-1,1)`; `E_FOCUS` | CONFIRMED | added ev id to comment + doc above `#[test]`. |
| 23 | `live_playing_input_legs::live_4035_acquire_arms_the_local_badge_from_boot` | `FUN_005598b0` event + `FUN_00541460` +0x217c; `E_4035` | CONFIRMED | doc above `#[test]`; certificate-pinned badge art noted. |
| 24 | `live_playing_input_legs::live_focus_return_from_playing_installs_room_from_boot` | `FUN_005a4b90` Playing bit2 -> state 2 + `0x650d68`; `E_FOCUS`, `E_STRS`, `E_PUSH` | CONFIRMED | doc with fresh evidence. |
| 25 | `live_playing_input_legs::live_focus_return_from_loading_empty_title_clears_seats_and_installs_room_from_boot` | `FUN_005a4b90` empty title -> seats cleared + `0x650d38`; `E_FOCUS`, `E_STRS` | CONFIRMED | doc with fresh evidence. |
| 26 | `live_playing_input_legs::live_focus_return_from_loading_named_room_installs_waiting_from_boot` | `FUN_005a4b90` named -> state 5 + `0x650d08`; `E_FOCUS`, `E_STRS` | CONFIRMED | doc with fresh evidence. |
| 27 | `live_playing_wire_legs::live_4015_rank_exchange_seats_both_member_places_from_boot` | `FUN_0055fa20` + `FUN_005410c0` + `FUN_005414a0`; `E_HANDLERS`, `E_SINK2` | CONFIRMED | doc above `#[test]` with evidence. |
| 28 | `live_playing_wire_legs::live_4035_answer_arms_the_local_download_badge_from_boot` | `FUN_005598b0` -> `FUN_00541460`; `E_4035` | CONFIRMED | doc above `#[test]`. |
| 29 | `live_playing_wire_legs::live_uhp_start_after_4045_inks_the_caption_and_sends_one_empty_4046_from_boot` | `FUN_0058d580` success caption + `Sleep(300)` + empty 0xfce; `E_RELAY` | CONFIRMED | added evidence to body comment + doc. |
| 30 | `live_playing_wire_legs::live_tier3_eleven_4048_rounds_follow_the_boot_4013_handoff` | `FUN_00563db0` 4049 -> index/flag post 0xfd0; P3 11 probes; `E_SINK2` | CONFIRMED | doc notes OPEN extra 0xfd0 suppression. |
| 31 | `session::playing_wire_tests::result_speed_slot_feeds_the_local_rank_row` | 4050 `FUN_00563fe0` -> `FUN_00541580` +0x2168; `E_SINK2`, `E_SETSTR` | CONFIRMED | seam note kept (self record slot). |
| 32 | `session::playing_wire_tests::playing_fresh_round_starts_from_pinned_defaults` | production `LivePlay::new` -> `Score::default`; exe ctor `FUN_004d8940` (`ev_56b57ab1…`); life 1000 `FUN_005407b0` (`ev_ee911166…`) | FIXED TEST | replaced local struct with production defaults; ctor offsets 315/375/400 stay OPEN note. |
| 33 | `session::playing_wire_tests::acquire_music_4035_stages_every_named_member_and_arms_the_local_badge` | `FUN_005598b0` + `FUN_00541460`; `E_4035` | CONFIRMED | comment evidence (4035 list + badge). |
| 34 | `session::playing_wire_tests::sync_music_purchase_5011_rebuilds_the_owned_rows_from_the_gateway` | 5011 rebuild; `ScreenGame::apply_music_purchase_response` stages an empty answer before folding (game/mod.rs:12722-12743) | CONFIRMED | added `!owned.contains(&999)` assertion; removed false OPEN. |
| 35 | `session::playing_wire_tests::body_ignored_4052_4054_4056_each_post_one_distinct_event_from_poll_wire` | `FUN_00563d10/d30/d50` post `(0x12,0xfd4/6/8,0,0)`; `E_RELAY` | CONFIRMED | added fresh evidence to comment. |
| 36 | `session::playing_wire_tests::p2p_list_4045_two_peer_frame_stages_signed_count_and_both_endpoints` | `FUN_0058cf50` count loop, 4+6+6 bytes; `E_RELAY` | CONFIRMED | seam for shell endpoint table. |
| 37 | `session::playing_wire_tests::eleven_4048_probes_after_the_local_4013_carry_the_final_flag` | `FUN_00563db0` index 10 -> flag 1; 0xa compare docs; `E_SINK2` | CONFIRMED | OPEN extra 0xfd0 noted. |
| 38 | `session::playing_wire_tests::latency_answer_4049_five_words_reach_the_peer_timing_stage` | `FUN_00563db0` reads 5 words via `FUN_00586470`; `E_SINK2` | CONFIRMED | decode seam documented; next consumer OPEN. |
| 39 | `session::playing_wire_tests::tier2_11_byte_4015_rank_only_form_seats_places_without_a_helper_event` | `FUN_0055fa20` selector 2: no setter/event, 8 place bytes; `E_HANDLERS` | CONFIRMED | added evidence to comment. |
| 40 | `session::playing_wire_tests::tier2_4015_value_word_reaches_the_peer_jam_bar` | selector 1 -> `FUN_005410c0` +0x214e + event `(0x12,1,member,0)`; `E_HANDLERS`, `E_FDB` | CONFIRMED | added evidence to comment. |
| 41 | `session::playing_wire_tests::tier2_11_byte_4015_with_a_handled_selector_is_not_applied` | handled selectors call a 2-byte setter read -> 13-byte form; `E_HANDLERS`, `E_FDB` | CONFIRMED | verified 11-byte rejection. |
| 42 | `session::playing_wire_tests::playing_speed_4050_two_writes_land_in_the_self_result_slot` | `FUN_00563fe0` two `FUN_00541580` writes (+0x2168), +0x103ac; `E_SINK2`, `E_SETSTR` | CONFIRMED | added evidence to comment. |
| 43 | `session::playing_wire_tests::playing_speed_4050_arms_the_exe_paced_playing_handoff` | `FUN_00563fe0` sets +0x103ac; arm docs; `E_SINK2` | CONFIRMED | added evidence to comment. |
| 44 | `session::playing_wire_tests::uhp_start_after_4045_posts_the_exact_caption_and_sends_one_empty_4046` | `FUN_0058d580` caption/Sleep(300)/0xfce; `E_RELAY` | CONFIRMED | body evidence refreshed in doc. |
| 45 | `session::playing_wire_tests::playing_chat_caption_follows_a_live_3012_line_to_its_seat` | `FUN_004ec700` case 0xbc4 seat byte + text length arms; `E_HANDLERS` | CONFIRMED | seat routing + text staging verified. |
| 46 | `live_result_legs::live_result_paint_leg_inks_the_staged_panels_from_boot` | Playing->Result transition + staged Result panels; `FUN_004c1b90` fill control; `E_SINK2` | CONFIRMED | result-side probe boxes unchanged. |
| 47 | `live_result_legs::live_result_fill_body_ink_is_sampled_in_a_settled_result_frame` | 0x17100001 fill control `FUN_004c1b90`; archive body; `E_SINK2` | CONFIRMED | verified whole-page fill body. |
| 48 | `live_result_input_legs::live_result_keyboard_back_sends_4021_and_installs_waiting_from_boot` | Result BACK sends 0xfb5 (`FUN_004c2cf0`, `E_HANDLERS`); key routing claim not freshly re-read | CONFIRMED | 4021/BACK verified; class-2 key codes noted unverified fresh. |
| 49 | `live_result_input_legs::live_result_speed_from_4050_is_painted_from_boot` | 4050 `FUN_00563fe0`/`FUN_00541580` + row +0x2168; `E_SINK2`, `E_SETSTR` | CONFIRMED | second speed byte wins; painted caption verified. |
| 50 | `live_result_input_legs::live_staged_hit_burst_lands_as_one_body_from_boot` | hold-head event 100: payload bit 25 set, bit 24 clear (`FUN_0056e170` case 1 Cool 0x56e550 / Good 0x56e6cf gate `0x3000000 == 0x2000000`, `ev_5bc4842d…`, `ev_72ad92f7…`); fresh `FUN_004ec700` case 100 uses the lane control at `+0xd8+lane*4`; `FUN_004e5250` case 100 uses `+0xd8+lane*4` when `param_4==0` and `+0x780+lane*4` when `param_4==1`; both call `FUN_0042f400(0,0x1e,0,0)` (`ev_47db5f2fe819aebac4c02494020e9ea3537be3ada3549f5e1b43cdfd9dd8699b`, `ev_4ee30c827c397e5c33c270ed14b500aa3f809fdfb2b127365b8c0068c3b5ca88`, `ev_de676bdaab58849ac11ca7f2ebc3e2943519dce847055b8019a87ad5c2cd1330`); Note_Click.oja staged (`E_SINK2`, `E_HANDLERS`). Pad-centred anchor shell-side (`HighwayGeometry`) with no exe control-rect evidence. | OPEN DEVIATION | reloads chart as a hold head so event 100 fires; source comment records both `FUN_004e5250` slot bases; pad anchor remains OPEN. Next step: pin the Note_Click control rect and view mode from `State_Playing.bnd`/control record, then test the painted body against the exe rect. |
| 51 | `live_result_input_legs::live_finished_song_then_waiting_then_tutorial_mount_does_not_panic` | Playing->Result end gate + teardown; `docs/parity/playing-exit-audio-statics.md`; `E_SINK2` | CONFIRMED | flow regression; 4600 ms paint reaches Result. |
| 52 | `shots::play_skin_decodes_every_lane_when_present` | lane decode `FUN_0056eca0`/`56b730`; receptor rest layer OPEN (G6); `E_APP1` | OPEN DEVIATION | marked OPEN for empty receptors; next step G6. |
| 53 | `shots::play_skin_keeps_fallback_without_archive` | decoder negative only | CONFIRMED | seam annotation added above `#[test]`. |
| 54 | `shots::playing_art_stages_only_the_solo_seven_key_members` | `FUN_004ee600`/`FUN_004dc750` solo, `FUN_004e7850` team; `E_SOLOAPP`, `E_PAINT` | CONFIRMED | doc line; solo set photo-verified noted. |
| 55 | `shots::playing_gauge_paints_at_its_staged_anchor_rect` | staged archive body anchor/painter seam; `FUN_004ed650` window | CONFIRMED | seam annotation added. |
| 56 | `shots::playing_kit_stacks_a_worn_figure` | archive data-row helper only | CONFIRMED | seam annotation added (synthetic ids). |
| 57 | `shots::playing_shot_paints_session_fed_peer_gauge` | 4015 Life echo `FUN_0055fa20`; per-seat gauge builder `FUN_004e07b0` places `Avatar_Info_LifeGauge.ojs` at seat Map origin + Avatar_Info record 4 and sets mode 2/frame 1 (`ev_7944e7ab6f73b911149c59a1333ee7249d2056bd8b5ee553fd71896c3766718d`, `ev_f76d06b2a413af8790a34ac0f7a892aceb889030c78b958f2bf9eb42f5d8c00c`); green fill shell-side; `E_HANDLERS` | OPEN DEVIATION | marked OPEN: shell bar vs exe gauge art. Next step: locate the life-based gauge frame/rect writer (stopped-state watch on `state+0x134+slot*4`) and stage the archive gauge art instead of the green fill. |
| 58 | `shots::playing_shot_paints_staged_mid_song_state` | judge + Result teardown; `E_TICK` | CONFIRMED | doc line. |
| 59 | `shots::playing_shot_paints_the_backdrop_edge_label` | solo backdrop `FUN_004dc750`; art `docs/playing-backdrop.md`; `E_APP1` | CONFIRMED | doc line. |
| 60 | `shots::playing_shot_paints_the_held_long_note_beam` | exe hold-span beam/tail sprite consumer untraced; `0x67fe8c` is the ported option width-pair table (`FUN_0056bf40`/`FUN_0056bfb0`, `ev_8e6dce29…`, `ev_200d3528…`, `ev_1e28538d…`) | OPEN DEVIATION | removed false 0x67fe8c style-table claim; corrected next step to trace hold-span beam painter. |
| 61 | `shots::playing_shot_paints_the_staged_combo_digit` | box `0x59,0x3C..0xD5,0xD2`; glyph offsets OPEN | CONFIRMED | doc line; OPEN glyph offsets noted. |
| 62 | `shots::playing_shot_paints_the_staged_long_note_caption` | gate `FUN_004e21c0` + sink 0xe; plate anchor photo-pinned; `E_APP1`, `E_SINK2` | OPEN DEVIATION | marked OPEN for photo anchor; next step traced rect. |
| 63 | `shots::playing_shot_paints_the_staged_volume_readout` | `FUN_004e9b70`/`FUN_004ef920`: raw volume `+0xeac` / double 2.55 at `0x644890` truncated, `%d％` at `0x64b308` into control `+0x7b0` (`ev_dbef871e25e499acb582143f43cf4a34eb86ac5c1af31b418bec74b28738bda8`, `ev_c07c7064…`, `ev_851fdc98…`, `ev_5c5adbd9…`) | CONFIRMED | Writer traced; raw 148 -> `58％`; bound VOLUME rect is archive data. |
| 64 | `shots::playing_shot_pins_solo_composition_despite_live_room` | team room must stage P2P family (`FUN_004dcab0`, `E_APP1`); shot overrides solo | OPEN DEVIATION | marked OPEN; next step solo room/duo recapture. |
| 65 | `shots::playing_strip_blits_the_archive_digit_frames_at_the_table_origins` | VA `0x67e120` origins (368,561)(368,580)(439,561)(439,580)(107,573); `E_TABLE` | CONFIRMED | doc line; origins match bytes. |
| 66 | `shots::playing_time_fill_stays_inside_the_staged_bar_rect` | `FUN_004ef920` copies the TIME control rect (`FUN_0050dc60`) and writes width `trunc((right-left)*percent/100.0)` (`ev_dbef871e…`, `ev_5c5adbd9…`); team twin `FUN_004e9b70` (`ev_851fdc98…`) | CONFIRMED | Exe fill is a width fraction on the control's own staged rect; old y=560 shell capture pin retired. |
| 67 | `shots::playing_venue_stages_the_room_arena_backdrop` | team `FUN_004dcab0` stage%2 -> P2PBG1; frame slot 2=image 1; `E_APP1`, `E_TICK` | CONFIRMED | doc line; matches. |
| 68 | `shots::scripted_hold_keyup_spends_the_chart_into_result` | head helper `FUN_00576540` 0x576d86 + tail sink `FUN_0056e170` case1 -> `FUN_00541620`; `E_TICK`, `E_SINK2`, `E_APP1` | FIXED TEST | test was RED: bonus 10 -> 20 (head + tail each +10); comment fixed. |
| 69 | `shots::skinned_highway_renders_hold_tails_and_tick_feedback` | `+0x2152` word = 2 after head helper + one tick; `FUN_004e21c0` paints `word - 1` = 1 (`ev_f21790e0…`; copy 0x4dffc9 `ev_6b4a3988…`; `ev_7d334412…`); tail/beam sprite consumer OPEN | FIXED CODE | shell now paints `word - 1`; test expects 1; removed false 0x67fe8c claim. |
| 70 | `shots::skinned_highway_replaces_procedural_note_ink` | `FUN_0056eca0`/`56b730` archive lane sprite; `E_APP1` | CONFIRMED | doc line. |
| 71 | `shots::tutorial_chart_notes_ink_the_highway_when_due` | staged Playing note seam; cull cadence OPEN (N-CHART, tutorial.md) | OPEN DEVIATION | marked OPEN; next step chart-timed cull capture. |
| 72 | `shots::tutorial_note_seam_inks_a_falling_note_without_install_data` | data-free paint seam | CONFIRMED | seam annotation added. |
| 73 | `session::session_tests::attach_with_no_bank_keeps_silent_play` | negative not exe-pinned; audio open-items | OPEN DEVIATION | OPEN moved above `#[test]` with next step. |
| 74 | `session::session_tests::installed_song_bgm_reaches_play_key_without_a_key_press` | song BGM autoplay (`docs/gameplay.md:923`; `FUN_004db6e0` song start `E_SOLOAPP`) | CONFIRMED | data-gated; chart sample ids from install. |
| 75 | `session::session_tests::live_paced_guest_reaches_playing_without_scripted_loading_gate_arming` | 4012 at `0x4eadcc` (`docs/parity/loading-refusal-statics.md`); 660/300 ms capture-pinned (`docs/parity/loading-gate.md`) | OPEN DEVIATION | pacing constants capture-pinned; next step in-exe leg durations. |
| 76 | `session::session_tests::loading_confirm_sends_4012_then_enters_playing` | 4012 `0x4eadcc`; ConfirmMusicLoaded body; `docs/parity/loading-refusal-statics.md` | CONFIRMED | 4012 builder not fresh-read; noted in report. |
| 77 | `session::session_tests::paced_joined_gate_sends_4012_before_it_enters_playing` | 4012 before Playing (`0x4eadcc`); boundaries capture-pinned | CONFIRMED | order static; anchors capture-pinned noted. |
| 78 | `session::session_tests::result_back_press_sends_the_pinned_exit_playing_body` | `FUN_004c2cf0` code 0x17200005 -> 0xfb5; `FUN_004c2f00` empty body; `E_HANDLERS` | CONFIRMED | 4021 empty body verified fresh. |
| 79 | `session::session_tests::result_retry_restarts_with_a_full_life_bar_and_stays_in_playing` | `FUN_004c2cf0` retry 0xfaa (solo); life 1000 at `0x4dae7c` `FUN_005407b0`; `E_HANDLERS`, `E_SETSTR` | CONFIRMED | verified retry gate + life init. |
| 80 | `session::session_tests::result_wire_replay_names_the_retry_back_and_battle_entry_shapes` | `FUN_004c2f00` empty 0xfaa/0xfb5/0xfca; `E_HANDLERS` | CONFIRMED | pinned shapes re-confirmed. |
| 81 | `session::session_tests::tick_stays_quiet_outside_playing` | negative not swept; 4014 only in Playing sink (`FUN_0056e170`, `E_SINK2`) | OPEN DEVIATION | OPEN moved above `#[test]` with next step. |
| 82 | `session::session_tests::two_client_gateway_walk_reaches_playing_on_master_and_peer_without_peer_input` | 4012 static + gate order; pacing capture-pinned | CONFIRMED | master/peer 4012 + no-input gate verified. |
| 83 | `live_input_legs::live_result_retry_reaches_playing_from_boot` | `FUN_004c2cf0` solo retry sends 0xfaa, no battle sibling gate; `E_HANDLERS` | CONFIRMED | 4010 body empty + life reset confirmed. |
| 84 | `live_art::live_matches_declaration_on_walked_screens_when_archives_present` | staging-vs-declaration seam over the walked Play screen set | CONFIRMED | seam: staging checklist; Playing row included. |

Counts after second QA: CONFIRMED 66, OPEN DEVIATION 14, FIXED TEST 3, FIXED CODE 1. Post-merge TimeBar drift fix moves row 8 to FIXED TEST: CONFIRMED 65, OPEN DEVIATION 14, FIXED TEST 4, FIXED CODE 1. Burndown settles rows 63 (VOL writer) and 66 (TIME fill rect) to CONFIRMED: CONFIRMED 67, OPEN DEVIATION 12, FIXED TEST 4, FIXED CODE 1. NoteTail layer reclassification (row 10 CONFIRMED -> OPEN DEVIATION): CONFIRMED 66, OPEN DEVIATION 13, FIXED TEST 4, FIXED CODE 1.

## OPEN section (next evidence steps)

1. **Long-note art / anchors (tests 10, 11, 60, 62, 69)**: fresh REA
   traces the `NoteTail` width scalar to CNewNote's separate procedural
   tail layer (`FUN_0056bad0` builds three 120x121 surfaces; per-frame
   `FUN_004de7e0` -> `FUN_00571060` -> `FUN_0056c670` -> `FUN_0056c2f0`
   clips it; row 10). `FUN_0056eea0`'s archive body column ignores the
   scalar. The shell does not paint the procedural layer yet; next step:
   implement those surfaces and clip, then pin pair 0 vs 3 pixels on
   that layer. `0x67fe8c` is the ported option width-pair table via
   `FUN_0056bf40`/`FUN_0056bfb0`, not a style table; caption plate
   (91,282) and digit row (110,304) photo-pinned. Row 63's VOL writer is
   now traced (CONFIRMED). Next: trace the remaining control rect writers.
4. **Peer gauge paint (test 57)**: 4015 Life reaches the peer word
   (`FUN_0055fa20`), but the shell paints a procedural green bar, not the
   staged `Avatar_Info_LifeGauge.ojs`. Next: trace the exe gauge fill painter.
5. **Solo shot override (test 64)**: the playing shot stages the solo family
   in a Live duo room; exe would stage the team P2P family. Next: solo room
   shot or duo-family recapture.
6. **Receptor rest layer (test 52)**: census G6 remains OPEN.
8. **Tutorial cull cadence (test 71)**: N-CHART OPEN; next: chart-timed cull
   capture paired with note onsets.
9. **Ctor offsets (test 32)**: production fresh defaults are now pinned
   (`LivePlay::new`); exe ctor offsets 315/375/400 stay OPEN. Next: model them.
10. **Negatives (tests 73, 81)**: no-bank silence and no-tick-outside-Playing
    not exe-swept; next: statics sweep + live-input guard (#916).
11. **Loading pacing (test 75)**: 660/300 ms constants are capture-pinned
    (`docs/parity/loading-gate.md`); next: in-exe leg durations.
12. **Extra 0xfd0 post (tests 30, 37)**: `FUN_00563db0` posts 0xfd0 with
    index/flag; suppression site not pinned (`docs/latency-rounds-statics.md`).
13. **Note_Click control rect (test 50)**: the burst art is hold-head
    event 100 (`FUN_0056e170` case 1), but the pad-centred anchor uses
    shell `HighwayGeometry`. Next: trace the exe Note_Click control rect.

## Unverified claims in this audit

- Result class-2 key codes (Backspace/Tab/Enter) were not re-read fresh;
  only the 4021/BACK body was re-derived (`FUN_004c2cf0`/`FUN_004c2f00`).
- The 4012 request builder body (`ConfirmMusicLoaded { power_skill_id, speed }`)
  was taken from `docs/parity/loading-refusal-statics.md` (0x4eadcc), not
  decompiled fresh.
- Result entry cue table for Planet/Room indices came from the audio docs;
  only the Result 0x13 cue (`FUN_004c1b90`) and caption strings were fresh.
- Long-note digit display word: RESOLVED fresh. `FUN_004e21c0` reads
  `[EBP+0x2162]`, the by-value `CPlayerInfo` offset `+0x2152`
  (`ev_f21790e0…`), copied from play `+0x3972` at 0x4dffc9
  (`ev_6b4a3988…`) and incremented by `FUN_00541620` (`ev_ab06facf…`),
  and paints `word - 1` (`ev_7d334412…`). Shell code now paints `word - 1`.
  `0x67fe8c` is the ported option width-pair table, not a NoteTail style
  table (`ev_8e6dce29…`, `ev_200d3528…`, `ev_1e28538d…`).
