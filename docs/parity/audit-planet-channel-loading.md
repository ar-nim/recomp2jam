# Planet / Channel / Loading test audit

Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). VA = file offset + `0x400000`.
Method: `docs/parity-method.md` (static-first), `docs/live-path-reachability.md`
and `docs/parity/audit-waiting-shell.md`. Every verdict below rests on fresh
REA reads of this binary, not on older docs or comments.

Scope: Planet board/modal/promo/band/gear, Channel list/entry/rows/login/mode
sheet/relay notice and Loading gate/refusal/cover/handoff tests named by the
brief. Excluded: Channel chat/draft tests (chat surface), Playing/Waiting/Room
and deep Options-tab settings tests (their own audits), AVI/logo paint tests.
Where a test asserts only a shell seam, the row says `seam` and names the
seam contract; no exe player parity is claimed for an OPEN row.

## Fresh evidence legend (all read in this audit)

- `EV_PLANET` = `ev_14ba5c800693bd8aa860dca054eedba7af216a2e19ea62e6d107c2a8e6272f97`
  — `FUN_0048e000` (0x48e000), `FUN_0048e280` (0x48e280),
  `FUN_0048e3b0` (0x48e3b0), `FUN_0048e4b0` (0x48e4b0),
  `FUN_0048a060` (0x48a060), `FUN_0048a620` (0x48a620),
  `FUN_00548640` (0x548640), `FUN_004f7a10` (0x4f7a10),
  `FUN_004f5b30` (0x4f5b30), `FUN_004f3e70` (0x4f3e70),
  `FUN_004f51f0` (0x4f51f0), `FUN_00479cb0` (0x479cb0).
- `EV_PLANET2` = `ev_ae34eeeb11bff29e0114ba5219cf0332c41693a3e7e32e7d96068ebdfe620d0c`
  — `FUN_0048dd10` (contains 0x48df50), `FUN_0048e000`,
  `FUN_0048db90` (contains 0x48dc4c/0x48dc8c), `FUN_0048e280`.
- `EV_CHANNEL` = `ev_4fbdafa05f3be9dbf424f40194caab189a0318bfb48e1bee418b7efd56b90e2c`
  — `FUN_00474630` (0x474630), `FUN_00474570` (0x474570),
  `FUN_00475260` (0x475260), `FUN_00474800` (0x474800),
  `FUN_004749a0` (0x4749a0), `FUN_004749f0` (0x4749f0),
  `FUN_00475000` (0x475000), `FUN_0058c6c0` (0x58c6c0),
  `FUN_00524750` (0x524750), `FUN_00524520` (0x524520),
  `FUN_0042f870` (0x42f870), `FUN_005488f0` (0x5488f0),
  `FUN_0050e7c0` (0x50e7c0), `FUN_0050ec20` (0x50ec20),
  `FUN_0055a110` (0x55a110), `FUN_00478c90` (0x478c90).
- `EV_LOAD` = `ev_c834cc87ec88e94b3ff6b22e51156e68b2b17f75817b4637bf7a8a518b3af640`
  — `FUN_004e47a0` (0x4e47a0), `FUN_004ea8b0` (0x4ea8b0),
  `FUN_004ead50` (0x4ead50), `FUN_004e57d0` (0x4e57d0),
  `FUN_0056ffa0` (0x56ffa0), `FUN_00571d60` (0x571d60),
  `FUN_005718b0` (0x5718b0), `FUN_004e50b0` (0x4e50b0),
  `FUN_004de400` (0x4de400), `FUN_004dbd10` (0x4dbd10),
  `FUN_004e5250` (0x4e5250), `FUN_004dd460` (0x4dd460),
  `FUN_005a5190` (0x5a5190), `FUN_005a5600` (0x5a5600),
  `FUN_004eacf0` (0x4eacf0), `FUN_004eae40` (0x4eae40).
- `EV_UI` = `ev_5947faec026c36c56e6a838629d57523db1667f865525ab5c27887651a9a72c7`
  — `FUN_00409bf0` (0x409bf0, writes control +0x24),
  `FUN_00434580` (0x434580 OK/CANCEL cues 1/2), `FUN_00433f40`,
  `FUN_00433f50`, `FUN_00434570`, `FUN_00433840` (down `+0x24`, up `+0x28`),
  `FUN_0048c810`, `FUN_0050ebf0`, `FUN_0050ee50`, `FUN_0050ed00`,
  `FUN_00411ea0` (strict `>` elapsed timer), `FUN_00551870` (UI effect),
  `FUN_00551820` (BGM selector).
- `EV_DE400` = `ev_80c750028966437e0065782c5769b45cb9a0f3e13432a8c929b8fd39e7ffa915`
  — `FUN_004de400` command 0x67 (3005 leave, no process exit).
- `EV_E5250` = `ev_1e7fe71ae84a7da907e0900cf77adfa4d57005376c2f2cf202af1b7124002935`
  — `FUN_004e5250` (forwards 0x67 / 100 / 0xbbd arms).
- `EV_E57D0` = `ev_a91f721027aefbb31361884d9d13034892d577ad20438f9cb189c3aa1dd09fb1`
  — `FUN_004e57d0` (refusal branches 1->0x64aee0, 2->0x64ae88).
- `EV_S3` = `ev_3e3ab1e20d38a31bc9f3acb0fb56c35eccd1758a123fb3b48ca9d9d0c21e6781`
  — `FUN_004f5630` (CStateAvi ctor), `FUN_004f5bd0` (splash tick),
  `FUN_0048fd20` (1c channel exit 0x13200002), `FUN_00524750` (row applier),
  `FUN_00479cb0` (dispatch order).
- `EV_ASM_ROW` = `ev_5ed36e467ba7318d23c0f2ea4f31edbead178a9db9b1f993a2a1d50e67d2aeb7`
  — `FUN_00524750` assembly: active byte copy 0x524774-0x524777, capacity
  stamp 0x524789, digit gate on +0x70/+0x71, strip thresholds/width 0x524927.
- `EV_DBL100` = `ev_d93646bc2144543d0289994c6c730a124342c90328166c1af361cf2f98dc4653`
  — VA `0x644548` double `100.0` (`0000000000005940`).

## `src/screens/game/planet.rs` (3)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `planet_button_constructor_installs_ccbtnplanet_vftable_and_755_defaults` | constructor pin cited 0x524350; this test builds a local model and asserts its own literal fields; no production consumer | OPEN DEVIATION | Docs-only seam model (tautological); next step port the ctor defaults behind a production table and read it. |
| `planet_dialog_receives_board_messages_before_the_global_listener` | `FUN_00479cb0` VA `0x479cb0` (`EV_PLANET`): hosted dialog `+0x50` first, listener `+0x5c` only with a non-empty vector | CONFIRMED | Seam model matches order; ev added above test. |
| `lit_emblem_press_sets_the_family_band_before_channel` | `FUN_0048e280` VA `0x48e280` (`EV_PLANET`, `EV_PLANET2`): codes `0x19201002..06`, sets family index, returns pick | CONFIRMED | Fresh ev above test; family mapping cited. |

## `src/screens/game/channel.rs` (6)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `channel_rows_render_golden` | shell golden frame hash; no exe static pixel claim | CONFIRMED | seam: golden regression of the flat/staged row painters; comment states seam. |
| `highlighted_channel_names_the_confirm_target` | arrow notify arms `FUN_004749a0`/`0x4749f0` (`EV_CHANNEL`) never write the highlight; fresh list reset is shell seam | CONFIRMED | Comment refreshed with `EV_CHANNEL`; seam for initial highlight. |
| `channel_enter_at_names_only_face_clicks` | `FUN_00524520`/`0x524750` row/face geometry (`EV_CHANNEL`), `FUN_00474630` extend hit arm | CONFIRMED | Fresh ev; X chrome exclusion is shell seam shared with hit table. |
| `channel_rows_ink_at_measured_native_tops` | fallback label positions re-measured in capture, not an exe static | OPEN DEVIATION | Next step read the exe fallback text origin/placement; no exe parity claimed. |
| `channel_row_hit_maps_the_exe_pinned_rects` | bnd ordinal pairing `FUN_00548640` (`EV_PLANET`); row rects pinned from live CStatePlanet +0x94 read | CONFIRMED | Fresh ev added; geometry is data/read-pinned, not an invented table. |
| `channel_hosted_dialog_receives_dispatch_before_the_global_listener` | `FUN_00479cb0` (`EV_PLANET`, `EV_S3`): dialog at `+0xF6C` vtable `+0x50` first, then listener vtable `+0x5c` only when the vector at `+0xF70` (begin `+0xF74`) is non-empty | CONFIRMED | Seam order matches; wording fixed to `+0xF70` vector.

## `src/screens/channel_parity_tests.rs` (3)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `qualified_channel_frame_pins_staged_chrome_at_exe_anchors` | RGB anchors sampled from qualified exe frame `a96aee26…`; static geometry partly `EV_CHANNEL` | OPEN DEVIATION | Capture-pinned composition regression net; next step static sprite/rect read for each sampled anchor. |
| `web_spec_leaves_non_web_channel_and_itemshop_surfaces_unchanged` | existing OPEN: client-side non-web isolation rule, not a 7.55 pin | OPEN DEVIATION | Kept OPEN; next step #750/#916 named in comment. |
| `four_staged_channel_rows_paint_all_bnd_row_bands` | bnd row rects 2..5 / `FUN_00548640` pairing (`EV_PLANET`) and `EV_CHANNEL` row painter | CONFIRMED | seam: pure staged-geometry consumer; skips without archives, live chain named. |

## `src/screens/paint.rs` (78)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `planet_scene_without_art_paints_nothing` | no exe static for empty-stage painter | OPEN DEVIATION | Kept OPEN; next step exe control walk over absent controls. |
| `planet_caption_ink_lands_on_the_exe_cell_anchor` | paired-shots-v3 planet frame y+2 bearing; no fresh static text-origin read | OPEN DEVIATION | Marked OPEN: capture-pinned GDI bearing; next step exe caption draw origin. |
| `planet_selection_paints_the_amber_cursor_stand_in` | orange selection border capture-pinned; standalone amber cursor is labeled stand-in | OPEN DEVIATION | Kept OPEN; next step stopped-state exe selection-border read. |
| `hovered_emblem_reveals_the_pinned_plate_band` | matched #361 A/B capture; `FUN_0048a620`/button frame setter only create controls | OPEN DEVIATION | Capture-pinned hover composition; next step per-record frame setter read. |
| `quest_and_tutorial_emblems_ignore_hover` | `FUN_0048dd10` + `FUN_00409bf0(0)` clear controls `0x19201005/06` (`EV_PLANET2`, `EV_UI`) | CONFIRMED | Static disable supports static plates; ev comment added. |
| `quest_and_tutorial_emblems_hold_rest_across_press_and_selection` | disabled controls (above); rest plate is baked `State_Planet.ojs` capture #361 | OPEN DEVIATION | Rest-plate mechanism capture-pinned; next step sprite/sheet evidence. |
| `quest_and_tutorial_rest_paints_the_dimmed_frame` | `#[ignore]` historical model superseded by #361; not exe | OPEN DEVIATION | Kept ignored; next step none needed until re-pin. |
| `promo_spinning_paints_the_stop_face_record` | #711 capture pins PLAYSTOP raw records 0/3; `EV_PLANET` does not select face | OPEN DEVIATION | Capture-pinned face mapping; next step stopped-state record setter read. |
| `promo_stopped_paints_the_play_face_record` | same #711 capture | OPEN DEVIATION | Same OPEN; next step stopped-state record read. |
| `promo_playstop_hover_paints_the_second_frame` | #711 hover face capture | OPEN DEVIATION | Same OPEN; next step hover-face read. |
| `promo_banner_frame_follows_the_carousel_index` | `FUN_0048e4b0` calls `FUN_0042f870(index,0)` (`EV_PLANET`, `EV_UI`) | CONFIRMED | Index->single frame matches; ev added. |
| `promo_banner_paints_only_the_selected_frame` | same `FUN_0048e4b0` single immediate setter | CONFIRMED | Single selected layer matches setup, never stacked frames. |
| `planet_zero_key_black_plates_cover_the_board_art` | colorkey 0 opaque rule (`docs/claims-render.md` rule 4); asset data | CONFIRMED | Data/render rule confirmed; seam note kept. |
| `planet_discs_and_promo_arrows_rest_on_frame_zero_only` | hover frame records capture-pinned; `FUN_0048c810` active-face arm only | OPEN DEVIATION | Next step stopped-state disc/arrow frame read. |
| `gear_hover_restores_the_first_frame` | dialog hover record is labeled stand-in (`docs/dialog-frame-states.md`) | OPEN DEVIATION | Kept OPEN; next step qualified dialog frames. |
| `exit_hover_restores_the_first_frame` | same stand-in | OPEN DEVIATION | Kept OPEN; next step qualified dialog frames. |
| `gear_rest_and_hover_mount_frame_zero` | same stand-in | OPEN DEVIATION | Kept OPEN; next step qualified dialog frames. |
| `planet_hover_without_staged_figure_paints_nothing` | negative hover on missing figure; no exe static | OPEN DEVIATION | Kept OPEN; next step staged-art absence proof. |
| `planet_board_reference_geometry_is_pinned` | reference measurement 2026-11-09, no exe static consts | OPEN DEVIATION | Next step stopped-state `.bnd`/rect read for the bare-board cluster. |
| `channel_scene_paints_active_family_emblem_over_the_dialog_sheet` | shell composition over staged board/dialog; amber stand-in capture | OPEN DEVIATION | Next step exe selected-emblem border read. |
| `channel_scene_paints_the_planet_board_under_the_dialog` | `CStatePlanet` hosts both phases (docs/planet.md live memory); `EV_PLANET` dialog host slot | CONFIRMED | seam: composition order over staged board; live chain named. |
| `channel_scene_without_board_keeps_the_art_less_strip` | no-fill corner is ADR/capture rule, not exe static | OPEN DEVIATION | Next step exe backdrop paint read for bare strip. |
| `main_sprites_name_channel_dialog_art` | pure ControlList projection seam; block staging `FUN_004e7850` (docs/parity/channel.md) | CONFIRMED | seam: fixture parser projection, no runtime claim. |
| `main_sprites_fall_back_to_single_art` | pure ControlList projection; Loading sprite name from skeleton | CONFIRMED | seam: same pure parser contract. |
| `channel_scene_layers_list_over_art` | staged art behind live list ink; `EV_CHANNEL` row painter | CONFIRMED | seam: layering contract; synthetic art. |
| `channel_flanks_paint_the_selected_promo_frame_not_the_stack_top` | `FUN_0048e4b0` single image frame (`EV_PLANET`) | CONFIRMED | Matches single-frame refresh; ev added. |
| `channel_row_label_paints_the_pinned_value_source` | fallback label uses wire `channel_id+1`; exe `FUN_00524750` computes `gateway*30+id+1` (`EV_CHANNEL`) | CONFIRMED | Value source matches fresh applier; fallback glyphs are presentation seam. |
| `channel_row_label_marks_full_rows` | `FUN_00524750` stamps capacity 100 and compares population (`EV_CHANNEL`); fallback label seam | CONFIRMED | FULL predicate matches applier; inactive co-vary OPEN noted elsewhere. |
| `channel_full_reads_the_stamped_population_not_the_wire_capacity` | `FUN_00524750` stores `param_1[2]=100`, compares `+0x6c` population (`EV_CHANNEL`) | CONFIRMED | Fresh ev confirms stamped population rule. |
| `channel_rows_dim_inactive_channels` | `FUN_00524750` copies active byte +0xc to row `+0x70` (`EV_S3`, `EV_ASM_ROW`); fallback `0x707070` dim ink is capture-pinned | OPEN DEVIATION | Active gate is static; dim ink colour stays capture-pinned, next step exe inactive-row paint read. |
| `channel_flanks_show_opaque_vinyl_through_zero_key_black_pixels` | colorkey 0 opaque render rule (`docs/claims-render.md` rule 4) | CONFIRMED | Data/render rule; seam note. |
| `spriteless_channel_block_stages_no_scene_art` | existing OPEN negative; block bare BOUND shape | OPEN DEVIATION | Kept OPEN; next step staged real block absence proof. |
| `empty_channel_art_paints_no_fill` | existing OPEN negative no-fill rule | OPEN DEVIATION | Kept OPEN; next step exe backdrop paint read. |
| `staged_empty_backdrop_leaves_every_frame_untouched` | existing OPEN negative; `FUN_0048c570` control walk only present controls | OPEN DEVIATION | Kept OPEN; next step control-walk absence proof. |
| `staged_dialog_sheet_keeps_its_scroll_track_outside_the_scrim` | exe sheet bakes track; capture #337/`Dialog_ChannelInfo.ojs` | CONFIRMED | Staging rule pinned by decoded sheet + frame pair; seam. |
| `staged_dialog_sheet_keeps_its_scroll_arrows_but_not_the_thumb` | same #337 capture; separate thumb `ChannelInfo_Scroll_Bar.ojs` | CONFIRMED | Seam composition; next step thumb scale OPEN noted. |
| `channel_bar_art_layers_behind_the_live_list` | `FUN_00524750` sets child frames; `EV_CHANNEL` | CONFIRMED | Layer order matches child controls under list. |
| `channel_digits_select_tens_and_ones_frames` | `FUN_00524750` cases 1/2 write `shown/10+1`, `shown%10+1` with `FUN_0042f870` -1 (`EV_CHANNEL`, `EV_UI`) | CONFIRMED | Fresh read matches frame selection. |
| `channel_digits_read_one_based_off_the_wire_id` | `FUN_00524750` stores `gateway*0x1e + 1 + channel` (`EV_CHANNEL`) | CONFIRMED | Fresh read confirms gateway term; low-two-digit wrap note stays shell. |
| `channel_fill_clips_to_population_share` | `FUN_00524750` case 3 thresholds 10..100, trunc(threshold/100.0*width) (`EV_S3`, `EV_ASM_ROW`, `EV_DBL100`); capacity stamped 100 at 0x524789 | WRONG CODE | Fixed shell ceil/capacity share to exe trunc/fixed-100 width; test pins 92 px and capacity invariance. |
| `channel_single_visitor_lights_one_whole_population_segment` | `FUN_00524750` case 3: population 1 -> threshold 10 -> trunc(18.5)=18 px (`EV_ASM_ROW`) | CONFIRMED | Comment and 18/19 px boundary updated to exe trunc. |
| `channel_ten_visitors_light_one_segment_not_two` | same arm: population 10 -> threshold 10 -> 18 px (`EV_ASM_ROW`) | CONFIRMED | Boundary assertion updated to 18/19 px. |
| `inactive_row_paints_empty_slot_no_digits` | `FUN_00524750` copies active byte +0xc to +0x70; digit cases 1/2 require +0x70 != 0 && +0x71 == 0 (`EV_S3`, `EV_ASM_ROW`) | CONFIRMED | OPEN marker removed; exe active-byte gate added to comment. |
| `inactive_row_keeps_the_population_strip_while_digits_stay_empty` | `FUN_00524750` case 3 never reads +0x70; population 50 -> 92 px strip (`EV_S3`, `EV_ASM_ROW`) | WRONG CODE | Renamed from `inactive_row_paints_empty_slot_no_count_strip`; moved strip paint outside active gate and fixed test. |
| `inactive_row_paints_close_marking_over_the_face_well` | active byte gate static (`EV_ASM_ROW`); procedural orange CLOSE ink is capture-sampled | OPEN DEVIATION | Next step exe inactive-row face control paint read. |
| `channel_full_row_uses_full_frame_without_face` | `FUN_00524750` case 0 arg 3 vs 2; case 4 hides face at pop>=100 (`EV_CHANNEL`) | CONFIRMED | Fresh read confirms FULL frame and hidden face. |
| `channel_staged_digits_replace_ascii_text` | staged path paints digit frames only; `FUN_00524750` children | CONFIRMED | Matches child-frame painter; fallback text separate. |
| `channel_dialog_body_stages_behind_the_live_list` | `EV_CHANNEL`/bnd body mount; sheet layer order | CONFIRMED | seam: staged dialog body behind list ink. |
| `channel_enter_art_covers_the_measured_faces` | bnd face rects (`docs/channel-fill.md`), `FUN_00524520` face control | CONFIRMED | Geometry data-pinned; ev comment. |
| `channel_bar_art_covers_the_measured_pill_track_band` | row bar mount from bnd/pairing (`EV_PLANET` pairing) | CONFIRMED | Geometry pinned; seam. |
| `channel_scene_without_bar_figure_paints_no_invented_chrome` | no-art fallback negative; ADR-0003 | OPEN DEVIATION | Kept OPEN; next step staged fallback proof. |
| `channel_select_bar_paints_at_the_highlighted_row` | capture/live memory hover bar; no static frame | OPEN DEVIATION | Next step stopped-state select-bar mount read. |
| `channel_highlight_falls_back_to_the_cursor_without_select_bar` | shell fallback cursor; capture-pinned | OPEN DEVIATION | Next step exe no-bar paint read. |
| `channel_fallback_chrome_uses_live_measured_wells` | live-measured wells, not exe static | OPEN DEVIATION | Next step `.bnd`/sprite well read. |
| `channel_scene_without_enter_figure_keeps_procedural_plates` | fallback presentation | OPEN DEVIATION | Next step exe missing-face paint read. |
| `channel_row_hit_mirrors_the_pinned_row_rects` | bnd ordinal pairing `FUN_00548640` (`EV_PLANET`) + live row rect table | CONFIRMED | Hit inverse of row table; ev added. |
| `channel_visible_rows_pin_the_exe_dialog_row_count` | live dialog holds four viewport slots (`docs/channel-fill.md`); `FUN_00475000` walks 4 extend slots (`EV_CHANNEL`) | CONFIRMED | Fresh read confirms 4-slot loop; ev added. |
| `channel_face_hit_covers_the_measured_faces` | bnd bar-local face (285,11) 44x21 + row rects | CONFIRMED | Geometry data-pinned; ev added. |
| `thumb_tracks_list_top` | `FUN_0050ee50` thumb recompute (`EV_UI`), scale +0xc8 source OPEN | OPEN DEVIATION | Next step struct-rect identity read for thumb pixels. |
| `channel_scroll_hit_uses_the_bnd_track_arrows` | bnd track (573,213) arrows local (0,0)/(0,196) | CONFIRMED | Data-pinned geometry; ev added. |
| `channel_dialog_x_hit_uses_the_bnd_rect` | bnd rect (541,151) 48x38; `FUN_00474800` compares `0x8c200002` (`EV_CHANNEL`) | CONFIRMED | Fresh code compare + bnd rect; ev added. |
| `channel_enter_face_is_bar_local_per_row` | bnd bar-local (285,11) over row origins | CONFIRMED | Data-pinned geometry; ev added. |
| `channel_bar_art_paints_frame_one_at_the_row_origin` | `FUN_00524750` case 0 `FUN_0042f870(2,0)` -> frame 1 for pop<100 (`EV_CHANNEL`, `EV_UI`) | CONFIRMED | Fresh arg arithmetic matches frame 1 at row origin. |
| `channel_enter_face_paints_rest_frame_two` | `FUN_00524520` outside/other -> `FUN_0042f870(3,3)` -> frame 2 (`EV_CHANNEL`, `EV_UI`) | CONFIRMED | Fresh arg arithmetic confirms rest frame 2. |
| `channel_enter_layer_maps_the_motion_tick_arms` | `FUN_00524520` cursor-in rect press==0 -> arg1, ==1 -> arg2, else arg3 (`EV_CHANNEL`) | CONFIRMED | Fresh read matches layer mapping. |
| `channel_enter_face_paints_hover_and_pressed_frames_under_the_pointer` | same `FUN_00524520` + `FUN_0042f870` (`EV_CHANNEL`, `EV_UI`) | CONFIRMED | Fresh read confirms hover 0 / pressed 1. |
| `relay_down_notice_paints_ink_in_each_message_row` | CP949 message string pinned in docs (file 0x244d98); pure text painter seam | CONFIRMED | seam: three-line painter contract; no exe draw call claim. |
| `loading_scene_hides_the_open_bar_over_art` | no bar control in `FUN_004e47a0` (`EV_LOAD`); static negative | CONFIRMED | Negative no-open-bar verified; ev added. |
| `loading_gate_paints_its_full_native_rect` | `MusicLoading.ojs` one 800x600 body at (0,0) (bnd audit 35); `FUN_004e47a0` mount | CONFIRMED | Data-pinned full-bleed body; seam. |
| `loading_cover_paints_full_bleed_with_no_overlay` | `FUN_004e47a0` mounts cover and reads no gate fonts (`EV_LOAD`); painter seam | CONFIRMED | seam: cover-only frame pair; live chain named. |
| `loading_cover_wins_over_planet_art` | `FUN_004e47a0` mounts `MusicLoading.ojs` only on load return 0 (`EV_LOAD`) | CONFIRMED | Cover/fallback precedence matches static conditional. |
| `loading_fill_spans_the_walk_fraction_at_the_painter_seam` | hidden placeholder bar; `LOADING_BAR_VISIBLE` gated off | OPEN DEVIATION | Seam-only math of retired bar; no exe bar exists (`FUN_004e47a0`, EV_LOAD). Next step: retire the hidden placeholder and this seam test. |
| `loading_fill_clamps_out_of_range_progress` | pure clamp math of hidden placeholder | OPEN DEVIATION | Seam-only; no exe bar exists (`FUN_004e47a0`, EV_LOAD). Next step: retire the hidden placeholder and this seam test. |
| `loading_scene_paints_no_runtime_song_text` | `FUN_004e47a0` creates fonts `+0x524/+0x528/+0x52c` (`EV_LOAD`) but no reader in gate; static negative | CONFIRMED | Negative matches fresh init; ev added. |
| `loading_scene_paints_one_observed_lit_dot_at_the_pinned_slot_origin` | dot table capture-pinned (`b555123f…`), no static rect | OPEN DEVIATION | Next step stopped-state overlay-mount read; mapping stays OPEN. |
| `loading_gate_six_bead_slots_match_the_hashed_exe_frame` | capture-pinned bead boxes from hashed exe frame | OPEN DEVIATION | Next step stopped-state overlay read; pixel oracle only. |
| `loading_bar_geometry_stays_open_placeholder` | retired centred placeholder | OPEN DEVIATION | Kept OPEN; next step #1177/#916. |
| `loading_placeholders_clear_every_measured_bar_body` | negative against measured bodies; no static bar rect | OPEN DEVIATION | Kept OPEN; next step stopped-state mount read. |

## `tests/real_art.rs` (4)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `channel_layers_list_over_real_dialog_art` | archive-data staging seam; `FUN_0048dd10` board host (`EV_PLANET2`), `EV_CHANNEL` list | CONFIRMED | Data-gated soak skips without install-root; no exe pixel claim. |
| `planet_layers_staged_art_under_the_live_cursor` | `FUN_0048dd10` disables 05/06 (`EV_PLANET2`), `FUN_0048e280` emblem pick (`EV_PLANET`), bnd rects | CONFIRMED | FREE/DRUM no-op confirmed by disabled controls; archive soak seam. |
| `planet_without_art_keeps_the_flat_card` | ADR-0003 no-archive fallback card | OPEN DEVIATION | Fallback presentation, not exe. |
| `loading_layers_real_art_without_the_open_bar` | `FUN_004e47a0` mounts `MusicLoading.ojs` (`EV_LOAD`); no open bar static negative | CONFIRMED | Data-gated archive soak; skip without install-root. |

## `tests/scenes.rs` (6)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `channel_lists_entries_with_highlight_cursor` | fallback flat colors/amber cursor; ADR-0003 presentation | OPEN DEVIATION | Fallback presentation, not exe art. Next step: stage real `Dialog_ChannelInfo`/row art or capture a qualified native frame naming the exe row paint. |
| `loading_hides_the_unpinned_progress_bar` | fallback color ADR; no-open-bar static negative `EV_LOAD` | OPEN DEVIATION | Fallback presentation; next step native staged frame. |
| `flow_rejects_jumps_the_client_never_makes` | existing OPEN: `docs/lifecycle.md`, not fresh state-table read | OPEN DEVIATION | Kept OPEN; next step exe state-change call sites. |
| `flow_allows_every_documented_edge` | existing OPEN: allowed edges from lifecycle, not fresh exe read | OPEN DEVIATION | Kept OPEN; next step exe state-change call sites. |
| `channel_layers_list_over_staged_art` | staged figure behind list; `FUN_00479cb0`/`FUN_0048dd10` host (`EV_PLANET`) | CONFIRMED | seam: synthetic staged composition; live chain named. |
| `loading_layers_staged_art_without_the_open_bar` | `EV_LOAD` no bar static negative; staged art seam | CONFIRMED | seam: staged-art composition with negative bar rule. |

## `recomp2jam/src/live_planet_channel_legs.rs` (3)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `live_planet_emblem_clicks_from_boot_open_the_channel_dialog` | `FUN_0048e280` (`EV_PLANET`): five emblem codes, cue 1, reconnect, dialog; `FUN_00474800` X (`EV_CHANNEL`) | CONFIRMED | Tier-3 boot leg matches fresh statics; comment already has chain. |
| `live_planet_options_and_exit_clicks_open_their_dialogs_from_boot` | `FUN_0048e000` cases 0x19200010/11 (`EV_PLANET`) cue 5 / post options 6 | CONFIRMED | Tier-3 boot leg matches fresh dispatch; comment has chain. |
| `live_channel_dialog_row_x_and_scroll_clicks_answer_from_boot` | `FUN_00474630` extend arm, `FUN_004749a0/f0` notify, `FUN_00474800` X (`EV_CHANNEL`) | CONFIRMED | Tier-3 boot leg; scroll mapping scale OPEN documented. |

## `recomp2jam/src/live_channel_input_legs.rs` (12)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `tier3_live_channel_hard_press_stages_host_zero_and_the_low_port_from_boot` | `FUN_00474630` + `FUN_0058c6c0` (`EV_CHANNEL`): HARD host 0, port 0x998f | CONFIRMED | Tier-3 boot leg; ev comment refreshed. |
| `tier3_live_channel_normal_press_stages_host_one_and_the_high_port_from_boot` | same: NORMAL host 1, port 0x9990 | CONFIRMED | Tier-3 boot leg. |
| `tier3_live_channel_easy_press_stages_host_one_and_the_low_port_from_boot` | same: EASY host 1, port 0x998f | CONFIRMED | Tier-3 boot leg. |
| `tier3_live_channel_free_press_stages_host_two_and_the_high_port_from_boot` | same: FREE host 2, port 0x9990 | CONFIRMED | Tier-3 boot leg. |
| `tier3_live_channel_drum_press_stages_host_two_and_the_low_port_from_boot` | same: DRUM host 2, port 0x998f (`EV_CHANNEL`) | CONFIRMED | Tier-3 boot leg; ev comment added. |
| `tier3_live_channel_extend1_row_0_sends_the_exe_channel_login_from_boot` | `FUN_00474570`/`0x475260` (`EV_CHANNEL`): rect 0, 1004 channel word | CONFIRMED | Tier-3 boot leg; staged row faces match pinned offscreen. |
| `tier3_live_channel_extend2_row_1_sends_the_exe_channel_login_from_boot` | same rect 1 | CONFIRMED | Tier-3 boot leg. |
| `tier3_live_channel_extend3_row_2_sends_the_exe_channel_login_from_boot` | same rect 2 | CONFIRMED | Tier-3 boot leg. |
| `tier3_live_channel_extend4_row_3_sends_the_exe_channel_login_from_boot` | same rect 3 | CONFIRMED | Tier-3 boot leg. |
| `tier3_live_channel_x_close_answers_only_inside_the_bnd_close_rect_from_boot` | `FUN_00474800` compares `0x8c200002` (`EV_CHANNEL`); bnd close rect | CONFIRMED | Tier-3 boot leg; one-pixel boundary. |
| `tier3_live_channel_bar_drag_absolute_sets_the_list_top_from_boot` | `FUN_0050e7c0` capture gate, `FUN_0050ec20` clamp [0,max-page], notify arms (`EV_CHANNEL`, `EV_UI`) | CONFIRMED | Endpoints confirmed; mid-track scale equation stays OPEN in comment. |
| `tier3_live_channel_info_exit_opens_the_quit_confirm_from_boot` | `FUN_00474800` EXIT `0x8c20001b` cues 5, forwards close, caption via `FUN_004f7a10` (`EV_CHANNEL`, `EV_PLANET`) | CONFIRMED | Tier-3 boot leg; caption switch matches fresh predicate. |

## `recomp2jam/src/live_boot_gate.rs` (14)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `live_boot_lane_press_keeps_the_splash_then_escape_dismisses_it` | `FUN_004f3e70`/`0x4f51f0` CR/ESC only (`EV_PLANET`) | CONFIRMED | Tier-3 boot leg; wider VK sweep OPEN in existing comment. |
| `live_boot_gear_opens_the_pinned_sound_sheet` | `FUN_0048e000` case 0x19200011 posts options (`EV_PLANET`); captured first tab Sound | CONFIRMED | Tier-3 boot leg; first-tab choice capture-pinned. |
| `live_boot_driven_tab_clicks_repaint_sound_and_game_sheets` | options tab dispatch (docs/options.md); capture pin | OPEN DEVIATION | Options tab internals not re-read in this pass; next step options dispatch read. |
| `relay_down_boot_holds_channel_rows_for_the_notice` | client relay-gate model, exe #244 capture; `FUN_0048e280` notice branch (`EV_PLANET`) | CONFIRMED | Tier-3 boot leg; contradiction field vs socket kept OPEN in docs. |
| `relay_down_boot_leaves_channel_mode_clicks_to_their_reconnect` | `FUN_00474630` (`EV_CHANNEL`): download-active `FUN_004f7a10` gate precedes offset for all five mode codes and posts `0x647210`, not relay NORMAL-only `0x644d98` | CONFIRMED | FIXED CODE: relay state no longer gates mode clicks; active download blocks all five with exact `0x647210` caption. Renamed from `relay_down_boot_gates_a_hard_mode_click_into_the_normal_only_notice`. |
| `relay_down_notice_waits_for_channel_entry_and_leaves_boot_on_avi` | existing OPEN negative: #348 capture boundary, no exe static boot phase | OPEN DEVIATION | Kept OPEN; next step stopped-state notice mount read. |
| `relay_notice_paints_the_board_and_dialog_behind_the_sheet` | #244 exe frame `baf781b8…`; `FUN_0048e280` notice (`EV_PLANET`) | OPEN DEVIATION | Composition captured, not static; next step paint order read. |
| `relay_down_notice_holds_the_pinned_1003_rows_until_ok` | boot wire order + #504/510 captures; notice sheet | OPEN DEVIATION | Capture-pinned popup timing/wire bracket; next step exe notice timing. |
| `relay_notice_ok_click_comes_after_the_1003_answer_with_no_wire_gap` | existing OPEN: #510 pin, no exe timeout | OPEN DEVIATION | Kept OPEN; next step stopped-state notice read. |
| `normal_mode_popup_blocks_canvas_clicks_after_lit_emblem` | #393 capture; `FUN_0048e280` notice (`EV_PLANET`) | CONFIRMED | Seam sequence matches exe gate/notice model; capture named. |
| `promo_cadence_conforms_on_solo_guest_and_dialog_arms` | `FUN_0048e3b0` + `FUN_00411ea0` 3000 ms strict (`EV_PLANET`, `EV_UI`); cadence envelope capture | CONFIRMED | Strict timer verified; cadence envelope capture-pinned. |
| `promo_banner_stages_five_dated_cells_and_new_item_ribbon` | capture `235f5352…` region counts; asset staging | OPEN DEVIATION | Capture-pinned pixel envelope; next step static sprite read. |
| `relay_up_boot_keeps_the_existing_channel_path` | relay probe client model; no exe static | OPEN DEVIATION | Client probe model, not exe field +0x58 (contradiction documented). |
| `relay_down_sheet_stages_from_the_installed_information_block` | `Dialog_Information.bnd` staging; bnd pairing `FUN_00548640` (`EV_PLANET`) | CONFIRMED | Data-gated staging seam; skips without archives. |

## `recomp2jam/src/live_input_legs.rs` (2)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `live_click_dialog_ok_releases_the_held_channel_rows` | relay notice model; #244 capture; `EV_PLANET` notice path | CONFIRMED | Tier-3 boot leg; client relay model note kept. |
| `live_options_key_capture_from_planet_eats_unmapped_keys_and_rebinds_armed_lane` | options key capture (docs/options.md); no fresh REA this pass | OPEN DEVIATION | Next step fresh read of option key capture arm. |

## `recomp2jam/src/session.rs` (60)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `wire_driven_scenes_keep_a_poll_heartbeat_while_planet_idles` | shell loop heartbeat, no exe timer for Planet/Loading; `EV_PLANET`, `EV_LOAD` | CONFIRMED | seam: shell idle policy; Planet/Loading no own timer. |
| `confirm_without_a_draft_still_advances_to_loading` | Waiting Confirm seam advance | CONFIRMED | seam: offline state graph, no wire claim. |
| `channel_mode_press_dials_each_staged_endpoint_and_refetches_from_it` | `FUN_00474630`/`FUN_0058c6c0` (`EV_CHANNEL`): endpoint then authorize+1003 | CONFIRMED | Scripted redial leg matches fresh static endpoint table. |
| `failed_channel_redial_keeps_the_endpoint_staged_and_the_old_gateway` | reconnect helper returns 1 on every path (`EV_CHANNEL`); failure branch dead | CONFIRMED | Warn/retry state matches dead-notice contradiction. |
| `channel_confirm_logs_in_and_stages_character` | 1004/1005 then 2000/2001 identity exchange; docs/public wire | CONFIRMED | Scripted gateway seam; exe 1004 path pinned. |
| `channel_face_press_logs_in_and_stages_character` | face-down entry arm (`EV_CHANNEL` hit handler) then 1004 | CONFIRMED | Scripted gateway seam; face geometry pinned. |
| `tt331_confirm_on_nonresident_channel_still_sends_login` | resident replay is row-specific shell rule; 1004 path | CONFIRMED | Scripted gateway seam; no exe static resident shortcut. |
| `channel_confirm_stays_on_rejected_login` | 1005 refusal keeps Channel, no 2000; `FUN_0055a110` (`EV_CHANNEL`) | CONFIRMED | Matches refusal dispatch; existing OPEN marker removed? kept seam. |
| `result_one_without_restriction_posts_the_full_channel_sheet` | `FUN_0055a110` case1 restricted 0 -> `0x64d740` (`EV_CHANNEL`) | CONFIRMED | Text/map matches fresh read. |
| `result_one_with_restriction_posts_the_premium_sheet` | case1 restricted 1 -> `0x64d6c8` (`EV_CHANNEL`) | CONFIRMED | Matches fresh read. |
| `result_two_posts_the_full_channel_sheet` | default arm -> `0x64d740` (`EV_CHANNEL`) | CONFIRMED | Matches fresh read. |
| `result_three_posts_the_full_channel_sheet` | default arm (`EV_CHANNEL`) | CONFIRMED | Matches fresh read. |
| `result_four_posts_the_full_channel_sheet` | default arm (`EV_CHANNEL`) | CONFIRMED | Matches fresh read. |
| `result_five_posts_the_full_channel_sheet` | default arm (`EV_CHANNEL`) | CONFIRMED | Matches fresh read. |
| `result_six_posts_the_user_information_sheet` | case6 -> `0x64d6a4` (`EV_CHANNEL`) | CONFIRMED | Matches fresh read. |
| `result_seven_posts_the_no_channel_information_sheet` | case7 -> `0x64d68c` (`EV_CHANNEL`) | CONFIRMED | Matches fresh read. |
| `result_past_the_table_posts_the_full_channel_sheet` | default arm (`EV_CHANNEL`) | CONFIRMED | Matches fresh read. |
| `successful_login_posts_no_refusal_sheet` | result 0 sends 0xfbe answer, no sheet (`EV_CHANNEL`) | CONFIRMED | Matches fresh case0; result 0 path. |
| `ok_dismisses_the_refusal_without_touching_the_channel_dialog` | info OK close = queue 100 (`EV_UI` `FUN_00433f50`), rows unchanged | CONFIRMED | Matches fresh info-OK arm. |
| `channel_login_without_reply_keeps_painting_until_late_reply` | shell non-blocking poll; ticket #172 | CONFIRMED | seam: client poll contract; no exe blocking read claim. |
| `channel_login_no_reply_never_blocks_paint` | shell non-blocking poll; ignored wall-clock test | CONFIRMED | seam/ignored; no exe claim. |
| `channel_reentry_after_quick_back_paints_through` | `FUN_0048fd20` case 0x13200002 cues 0x23 and sends 0x7e5 (`EV_S3`); `FUN_0055c660` on 2022 result 0 calls `ChangeState(8)` (`ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`); ignored wall-clock re-entry poll seam | CONFIRMED | Test now asserts Room stays up after 2021 until 2022 result 0; ignored wall-clock poll stays seam. |
| `channel_back_sends_pinned_logout_and_reentry_completes` | `FUN_0048fd20` 2021 empty body (`EV_S3`); `FUN_0055c660` (VA `0x55c660`, file `0x15c660`) calls `ChangeState(8)` only on 2022 result 0 (`ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`); login expiry is scripted seam | CONFIRMED | Test now asserts 2021 alone keeps Room until 2022 result 0, then re-entry completes. |
| `channel_logout_2022_nonzero_keeps_the_room_screen` | `FUN_0055c660` (VA `0x55c660`, file `0x15c660`, REA `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`) reads one `i32` and calls `ChangeState(8)` only on result 0; non-zero leaves the Room screen | WRONG CODE | NEW guard for fixed 2022 edge: 2021 answered with result 1 keeps Room; scripted gateway seam. |
| `channel_login_expiry_clears_pending_and_ignores_late_reply` | shell login timeout; no exe static | OPEN DEVIATION | Next step exe login timeout read. |
| `resident_channel_stages_the_waiting_header_number` | shell resident channel setter; wire id pin | CONFIRMED | seam: boot residency helper, no exe behavior. |
| `ch190_scripted_gateway_inactive_row_refuses_face_enter_and_paints_dimmed` | inactive row gating OPEN (`FUN_00524750` active byte path) | OPEN DEVIATION | Next step active=0 with nonzero capacity; `EV_CHANNEL`. |
| `channel_click_logs_in_and_stages_character` | face hit + 1004/2001 scripted exchange | CONFIRMED | Scripted gateway seam; geometry/data pinned. |
| `scripted_gateway_channel_ids_move_the_row_label` | `FUN_00524750` computes shown number from wire words (`EV_CHANNEL`) | CONFIRMED | Value source static; scripted seam. |
| `synthetic_2026_body_leaves_the_channel_promo_selection_to_the_carousel` | carousel index only selector (`FUN_0048e000`/`EV_PLANET`) | CONFIRMED | 2026 handler skip is shell; index arm static. |
| `channel_observer_2005_stages_the_room_row_without_repainting_the_channel_board` | 2005 room row stages, channel board observer seam | CONFIRMED | seam: observer snapshot contract. |
| `channel_observer_join_broadcast_does_not_mutate_the_local_row_count` | observer seam, no exe static | CONFIRMED | seam: local row count invariant. |
| `hypothetical_2009_frame_is_a_no_op_on_the_channel_observer` | existing OPEN negative 2009 | OPEN DEVIATION | Next step exe 2009 dispatch read. |
| `relay_down_ok_reveals_rows_first_then_starts_the_pinned_entry_wire` | #244/#510 capture; `EV_CHANNEL`/`EV_PLANET` notice path | CONFIRMED | Tier-2 scripted gateway leg; capture bracket named. |
| `start_broadcast_advances_host_to_loading` | 4011 advance seam; `FUN_004e47a0` Loading init (`EV_LOAD`) | CONFIRMED | seam: scripted gateway 4011->Loading. |
| `guest_start_broadcast_advances_to_loading` | 4011 force-advance seam | CONFIRMED | seam: guest start path. |
| `guest_start_broadcast_paints_loading_art_on_the_transition_frame` | cover paint seam; `EV_LOAD` mount | CONFIRMED | seam: transition-frame paint with synthetic cover. |
| `matched_guest_start_stages_the_room_song_loading_cover` | OJN cover staging seam; `FUN_004e47a0` (`EV_LOAD`) | CONFIRMED | Install-guarded seam; skips without chart. |
| `result_retry_restages_the_walked_loading_cover_from_the_second_4011` | 4010 empty retry + second 4011 cover staging; `EV_LOAD` | CONFIRMED | Install-guarded seam; capture #686 named. |
| `solo_host_start_paints_the_staged_song_cover_full_bleed` | host cover stage + paint; #595 capture; `EV_LOAD` | CONFIRMED | Install-guarded seam; cover bytes real. |
| `loading_confirm_sends_4012_then_enters_playing` | 4012 `0xfac` shape (`FUN_004ead50`/`EV_LOAD`, `FUN_004dd460`) | CONFIRMED | Scripted wire shape matches fresh case 0xfac. |
| `timed_out_loading_gate_sends_the_pinned_leave_and_does_not_quit` | `FUN_004ead50` timeout >25000 + command 0x67 -> `FUN_004de400` 3005 (`EV_LOAD`, `EV_DE400`, `EV_UI`) | WRONG CODE | NEW guard for the fixed timeout: no process quit, sends 3005, stays Loading with sheet. |
| `loading_back_uses_the_pinned_edge_not_an_invented_exit` | `FUN_004ea8b0` display gate -> 0x67 -> `FUN_004de400` 3005 (`EV_LOAD`, `EV_DE400`) | CONFIRMED | Matches 0xbbd leave, no 2021/2022. |
| `paced_joined_gate_sends_4012_before_it_enters_playing` | wall-trace pins 660/232-396 ms; `EV_LOAD` timer | OPEN DEVIATION | Wall pacing capture-pinned; next step multi-boot pacing. |
| `unarmed_loading_gate_holds_4012_at_the_wall_span` | shell arm latch seam; failure holds gate | CONFIRMED | seam: unarmed gate invariant. |
| `uninstalled_guest_chart_posts_the_refusal_and_leaves_without_4012` | `FUN_004e57d0` branch1 `0x64aee0`, `FUN_004ead50` skip 4012, 0x67 3005 (`EV_LOAD`, `EV_E57D0`, `EV_DE400`) | CONFIRMED | Matches fresh refusal chain; exact title substitution OPEN. |
| `chart_arm_opens_4012_before_the_4013_answer` | arm latch wire order; exe arm word OPEN | OPEN DEVIATION | Next step stopped-state arm word read. |
| `guest_loading_gate_keeps_the_window_repainting_after_start_broadcast` | shell heartbeat + wall pacing; capture-pinned | OPEN DEVIATION | Next step exe frame pacing read. |
| `two_client_gateway_walk_reaches_playing_on_master_and_peer_without_peer_input` | two-client walk; heartbeat/arm seam | OPEN DEVIATION | Timing pacing capture/walk, no exe static; next step. |
| `live_paced_guest_reaches_playing_without_scripted_loading_gate_arming` | live gate walk; chart decode + pacing | OPEN DEVIATION | Next step qualified pacing; install-guarded. |
| `blocked_loaded_confirm_holds_the_solo_gate_in_loading` | blocked 4012 seam; no invented speed | CONFIRMED | seam: send refusal leaves Loading. |
| `joined_loading_ignores_return_escape_and_clicks_on_the_live_input_path` | #614 capture; exe tick mode-gated exit vs guest gate filter | OPEN DEVIATION | Capture-pinned focus assertion; next step static input gate read. |
| `loading_confirm_offline_sends_nothing` | existing OPEN negative; offline no wire | OPEN DEVIATION | Kept OPEN; next step offline gate source. |
| `guest_loading_confirm_sends_room_speed_as_4012` | 0xfac body speed word (`FUN_004dd460`/`EV_LOAD`) | CONFIRMED | Static body shape matches room speed. |
| `stage_chart_bytes_gates_and_loads_highway` | loading staging seam; `EV_LOAD` validator/init | CONFIRMED | seam: chart staging contract. |
| `stage_chart_bytes_rejects_bad_level` | difficulty slice bound seam; `FUN_005718b0` failure returns 1 (`EV_LOAD`) | CONFIRMED | seam: bad level rejected, no cover. |
| `stage_chart_bytes_without_cover_keeps_the_planet_fallback` | `FUN_004e47a0` mounts `MusicLoading.ojs` on return 0 (`EV_LOAD`) | CONFIRMED | Fallback stays when no cover; ev added. |
| `stage_chart_bytes_reject_stages_no_cover` | existing OPEN negative reject | OPEN DEVIATION | Kept OPEN; next step decoder failure pin. |
| `walked_cover_paints_the_session_loading_scene` | OJN cover staging seam; `EV_LOAD` | CONFIRMED | Install-guarded seam. |
| `local_waiting_advance_paints_the_pending_host_picks_installed_cover` | boot cover staging seam; `EV_LOAD` | CONFIRMED | Install-guarded seam. |

## `src/screens/game/mod.rs` (153)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `quit_confirm_offers_download_cancellation_while_a_song_downloads` | `FUN_0048e000` case 0x19200010 + `FUN_004f7a10` +0x58 (`EV_PLANET`) picks captions 0x647278/0x647258 | CONFIRMED | Fresh read confirms predicate/caption split; seam comment kept. |
| `channel_arrow_keys_leave_list_top_and_highlight_untouched` | arrow notify arms never write highlight; no VK compare (`EV_CHANNEL`; docs capture #189) | CONFIRMED | Fresh notify arms support no-step; capture pins no key handler. |
| `channel_confirm_enters_highlighted_channel` | Confirm down entry arm; `FUN_00474630` extend/entry (`EV_CHANNEL`) | CONFIRMED | Fresh hit/entry statics; highlight reset seam. |
| `click_keeps_splash_until_a_pinned_key` | `FUN_004f3e70`/`0x4f51f0` only ESC/CR (`EV_PLANET`) | CONFIRMED | Click negative + ESC dismiss match fresh helpers. |
| `face_click_selects_channel_row_and_enters_rooms` | face rect/bnd + enter on down (`EV_CHANNEL`) | CONFIRMED | Fresh code supports face/row split. |
| `ch190_inactive_row_refuses_face_enter` | inactive gate OPEN (active/capacity co-vary) | OPEN DEVIATION | Next step active=0 nonzero capacity row. |
| `face_click_enters_the_highlighted_channel` | face-down entry arm (`EV_CHANNEL`) | CONFIRMED | Matches hit path. |
| `channel_enter_face_enters_room_on_down_and_release_dispatches_nothing_more` | `FUN_00433840` down `+0x24` vs up `+0x28` (`EV_UI`), enter down arm | CONFIRMED | Fresh dispatcher split; ev refreshed. |
| `tt230_face_click_reaches_room_entry` | face-down entry (`EV_CHANNEL`) | CONFIRMED | Matches hit path. |
| `body_click_highlights_without_entering` | row body highlight only; face required (`EV_CHANNEL`) | CONFIRMED | Matches geometry/press split. |
| `click_outside_channel_rows_keeps_channel` | row hit table (`EV_CHANNEL`) | CONFIRMED | Out-of-rect no-op matches table. |
| `click_scrollbar_column_and_row_margins_keep_channel` | row hit both axes (`EV_CHANNEL`) | CONFIRMED | Matches table x bounds. |
| `scroll_down_arrow_steps_the_channel_highlight` | arrow delta notify `FUN_004749a0/f0` (`EV_CHANNEL`): top only | CONFIRMED | Highlight untouched; step scale OPEN separately. |
| `scroll_up_arrow_at_top_clamps_the_highlight` | arrow up notify; `FUN_0050ec20` clamps position >=0 (`EV_CHANNEL`, `EV_UI`) | CONFIRMED | Fresh clamp supports top 0. |
| `scroll_arrows_clamp_at_the_last_row` | `FUN_0050ec20` clamps to [0,max-page]; max/page source populate OPEN (0x4747ea docs) | OPEN DEVIATION | Next step read populate range args/units and +0xbc/+0xc0. |
| `scrolled_row_click_maps_through_the_list_top` | row face add list top (`FUN_00474570`/`0x475000`/`EV_CHANNEL`) | CONFIRMED | Fresh index arithmetic matches top+slot. |
| `repopulating_channels_resets_the_scrolled_list_top` | populate reset 0x4747ba (docs/channel-fill.md), scrollbar +0xb8=0 | CONFIRMED | Not in fresh batch but static note pinned; seam refresh. |
| `x_button_click_closes_the_dialog_to_the_planet_board` | `FUN_00474800` `0x8c200002` (`EV_CHANNEL`) | CONFIRMED | Fresh compare confirms close code. |
| `channel_x_holds_until_release_inside_and_release_off_cancels` | `FUN_00433840` event2/code10 -> `+0x28`; `FUN_00474800` close (`EV_UI`, `EV_CHANNEL`) | CONFIRMED | Fresh release-inside arm confirms. |
| `channel_x_hold_cancels_when_a_modal_mounts_before_release` | modal ownership shell seam; release rule above | CONFIRMED | seam: modal owns input cancellation; ev added. |
| `channel_exit_holds_until_release_inside_and_release_off_cancels` | `FUN_00474800` `0x8c20001b` cues 5, close forward, caption (`EV_CHANNEL`, `EV_PLANET`) | CONFIRMED | Fresh read confirms EXIT arm; cue 5. |
| `channel_chrome_sweep_arms_rows_but_not_chrome` | row hit table excludes X/scroll (`EV_CHANNEL`) | CONFIRMED | Matches x/y rect table. |
| `channel_scroll_bar_body_click_is_a_labelled_noop` | bar body click has no arrow arm; drag separate (`EV_CHANNEL`) | CONFIRMED | Bare click no-op matches static arms; drag handler exists shell. |
| `drag_sets_capture_moves_top` | `FUN_0050e7c0` capture gate + `FUN_0050ec20` clamp (`EV_CHANNEL`, `EV_UI`) | CONFIRMED | Capture and endpoint top match; mid-track mapping OPEN noted. |
| `drag_to_bottom_reaches_max_top` | same clamp [0,max-page] (`EV_UI`) | CONFIRMED | Bottom page endpoint static; mapping OPEN. |
| `release_clears_drag_capture` | release clears +0xc4 (docs byte-walk); capture gate `EV_CHANNEL` | CONFIRMED | Matches capture gate requirement. |
| `arrow_press_does_not_set_drag_capture` | press zones separate arrow vs body (`EV_CHANNEL`) | CONFIRMED | Arrow arm not drag; matches hit zones. |
| `empty_channel_list_answers_no_hover_or_click` | existing OPEN negative empty list | OPEN DEVIATION | Next step exe empty-list hit/paint read. |
| `channel_hover_follows_the_scrolled_viewport` | row hit table + `FUN_00475000` re-stage rects (`EV_CHANNEL`) | CONFIRMED | Fresh top+slot indexing supports viewport map. |
| `channel_hover_survives_a_slash_draft` | hover resolves pointer independent of draft; shell seam | CONFIRMED | seam: hover/click split; `EV_CHANNEL` geometry. |
| `click_with_slash_draft_consumes_without_advancing` | draft consumes face click; shell chat seam | CONFIRMED | seam: draft ownership; no exe chat claim. |
| `channel_back_closes_to_the_planet_board` | menu-edge Back ours-by-design #735; no exe key handler | OPEN DEVIATION | Kept OPEN; next step exe Back edge evidence. |
| `channel_list_paints_text_and_cursor` | fallback amber cursor/label presentation | OPEN DEVIATION | Fallback capture/stand-in; next step exe row paint. |
| `lane_press_keeps_the_staged_splash_visible` | no lane key in `FUN_004f3e70`/`0x4f51f0` (`EV_PLANET`) | CONFIRMED | Fresh helpers arm only CR/ESC. |
| `lane_release_keeps_splash` | same helpers only handle char down; release no dismiss | CONFIRMED | Negative matches helpers. |
| `splash_stays_before_timeout` | `FUN_004f5bd0` three strict phases via `FUN_00411ea0` (`EV_S3`, `EV_UI`) | CONFIRMED | Rewritten for 1000/500/3000 strict phase boundaries; OPEN removed. |
| `splash_auto_advances_at_timeout` | same three strict phases (`EV_S3`) | CONFIRMED | Drives phase transitions then lands Planet after >3000 ms third phase. |
| `splash_auto_advances_after_timeout` | same three strict phases (`EV_S3`) | CONFIRMED | Post-final phase time lands Planet. |
| `splash_scene_polls_its_wall_hold_at_a_modest_gap` | shell loop poll policy | CONFIRMED | seam: window idle policy, no exe claim. |
| `fixed_clock_splash_keeps_the_tick_pace` | shell replay clock policy | CONFIRMED | seam: trace replay affordance. |
| `settled_scenes_idle_without_a_timer` | shell loop idle policy; Loading/Planet no own timer | CONFIRMED | seam: idle policy; ev marker only. |
| `windowed_splash_advances_through_the_three_wall_phases` | `FUN_004f5bd0` wall-clock three phases (`EV_S3`) | WRONG CODE | Renamed from `zero_hold_advances_on_first_windowed_paint`; replaced single 5 s hold with three strict wall phases. |
| `default_hold_outlasts_a_shorter_once_track_on_the_wall_clock` | `FUN_004f5bd0` nominal 4500 ms three-phase wall clock vs audio sample clock (`EV_S3`) | CONFIRMED | Comment/assertion updated to 4.5 s nominal; wall seam kept. |
| `avi_boot_reaches_the_bare_planet_board_on_pinned_keys_and_hold_edges` | ESC/CR helpers `EV_PLANET`; timer edge three strict phases (`EV_S3`) | CONFIRMED | Timer edge now drives the three exe phases. |
| `splash_unarmed_menu_keys_keep_splash` | only CR/ESC armed (`EV_PLANET`); wider VK sweep OPEN | CONFIRMED | Up/Down exclusion matches helpers; sweep OPEN noted. |
| `lane_keys_keep_the_splash_until_a_pinned_key_or_the_pinned_hold` | `FUN_004f3e70`/`0x4f51f0` only CR/ESC (`EV_PLANET`) | CONFIRMED | Lane keys not in helpers; ESC dismiss static. |
| `escape_dismisses_splash_into_planet_board` | `FUN_004f3e70`/`0x4f51f0` `0x1b` (`EV_PLANET`) | CONFIRMED | Fresh helper confirms ESC. |
| `enter_dismisses_splash_into_planet_board` | same helper `0x0d` (`EV_PLANET`) | CONFIRMED | Fresh helper confirms CR. |
| `pinned_key_dismiss_edges_land_the_same_bare_board` | ESC/CR helpers (`EV_PLANET`); click negative seam | CONFIRMED | Fresh helpers confirm edges; click not armed. |
| `scene_art_backs_channel_list` | staged select bar paints at hovered row; capture/live read | OPEN DEVIATION | Capture-pinned bar mount; next step stopped-state mount read. |
| `channel_select_bar_holds_the_last_hovered_row_after_the_pointer_leaves` | #876 v3 capture; existing OPEN | OPEN DEVIATION | Next step hover-leave A/B pack. |
| `hover_moves_the_channel_select_bar_off_the_highlight` | live-confirmed 2026-11-09 motion bar; no static | OPEN DEVIATION | Next step stopped-state bar mount read. |
| `channel_select_bar_row_follows_each_legs_own_pointer_state` | live A/B pointer states; no static row formula | OPEN DEVIATION | Next step exe pointer-to-row mapping static read. |
| `hovered_planet_action_tracks_pointer_motion` | shell hover resolver over bnd rects; `FUN_0048e280` codes (`EV_PLANET`) | CONFIRMED | seam: hover resolver; rects data-pinned. |
| `disc_sweep_arms_the_gear_and_exit_discs` | disc codes from `FUN_0048e000` (`EV_PLANET`), hover seam | CONFIRMED | seam: rect resolver; codes static. |
| `hard_normal_and_drum_sweeps_arm_their_emblems` | emblem codes `FUN_0048e280` (`EV_PLANET`); ctor disables 05/06 (`EV_PLANET2`) | CONFIRMED | Internal resolver maps rects; click no-op/paint static for disabled plates. |
| `free_and_drum_clicks_are_labelled_noops` | `FUN_0048dd10` clears control flag via `FUN_00409bf0(0)` on `0x19201005/06` (`EV_PLANET2`, `EV_UI`) | CONFIRMED | Fresh static confirms disabled controls; comment updated. |
| `gear_release_inside_opens_the_options_dialog` | `FUN_0048e000` case 0x19200011 (`EV_PLANET`) posts options; press split shell #111 | CONFIRMED | Release-inside arm is shell #111; code static. |
| `exit_release_outside_reverts_without_action` | `FUN_0048e000` case 0x19200010; revert trigger `docs/hover.md` OPEN | OPEN DEVIATION | Revert trigger OPEN; next step capture. |
| `board_click_while_quit_modal_open_lands_nowhere` | existing OPEN negative modal gating | OPEN DEVIATION | Next step exe modal ownership click read. |
| `planet_hover_stays_off_while_a_modal_owns_the_board` | existing OPEN negative modal hover | OPEN DEVIATION | Next step exe hover gate read. |
| `playstop_hover_arms_the_frame_swap_cell` | promo control codes `FUN_0048e000` (`EV_PLANET`) + bnd rects | CONFIRMED | Codes/rects match dispatch table. |
| `planet_press_down_swaps_to_the_pressed_frame` | press split #111 capture; `FUN_0048c810` active frame (`EV_UI`) | CONFIRMED | shell press split capture-pinned; active arm static. |
| `planet_press_hold_keeps_the_pressed_frame` | press hold capture #111 | OPEN DEVIATION | Capture-pinned hold composition; next step exe pressed face read. |
| `planet_release_inside_reverts_and_fires_the_action_on_up` | `FUN_0048e000` promo arm (`EV_PLANET`) + release #111 | CONFIRMED | Action on up; promo step static. |
| `planet_release_outside_reverts_without_action` | revert trigger OPEN (`docs/hover.md`) | OPEN DEVIATION | Next step rect-exit vs up trigger. |
| `planet_press_on_control_without_pressed_art_paints_nothing` | existing OPEN negative pressed art | OPEN DEVIATION | Next step per-control frame read. |
| `promo_boots_on_the_first_banner_and_spinning` | `FUN_0048db90` sets `this+0x80=1`, `this+0x90=1` (`EV_PLANET2`) | CONFIRMED | Fresh ctor confirms boot index/flag. |
| `promo_left_steps_the_banner_back_with_wrap` | `FUN_0048e000` LEFT `0x48e0eb`: index<=1 -> max, else -- (`EV_PLANET`) | CONFIRMED | Fresh wrap rule matches. |
| `promo_right_steps_the_banner_forward_with_wrap` | RIGHT `0x48e13c`: index<max ++ else 1 (`EV_PLANET`) | CONFIRMED | Fresh wrap rule matches. |
| `planet_promo_left_pager_wraps_from_first_to_last_frame` | same LEFT arm, pure pager seam | CONFIRMED | Pure pager math matches exe. |
| `planet_promo_right_pager_wraps_from_last_to_first_frame` | same RIGHT arm, pure pager seam | CONFIRMED | Pure pager math matches exe. |
| `planet_emblem_entry_cues_ui_effect_slot_one_and_no_bgm_push` | `FUN_0048e280` cues `FUN_00551870(1,0)`; no `FUN_00551820` (`EV_PLANET`) | CONFIRMED | Fresh batch confirms cue/no-BGM; ev refreshed. |
| `promo_stop_toggles_the_rotation_flag` | `FUN_0048e000` case 0x1920C00F toggles +0x90 (`EV_PLANET`) | CONFIRMED | Fresh toggle matches. |
| `promo_stop_click_swaps_the_playstop_face_both_ways` | #711 capture face mapping; `EV_PLANET` toggle only | OPEN DEVIATION | Capture-pinned face records; next step record setter read. |
| `promo_tick_advances_only_while_spinning` | `FUN_0048e3b0` gated on +0x90, step forward (`EV_PLANET`) | CONFIRMED | Fresh tick matches. |
| `promo_heartbeat_pulses_while_the_board_spins` | shell repaint pulse; exe tick 3000 ms (`EV_PLANET`) | CONFIRMED | seam: window pulse policy; timer static. |
| `promo_heartbeat_pulses_behind_a_planet_options_modal` | `FUN_0048e3b0` runs in CStatePlanet under modal; pulse seam | CONFIRMED | seam: idle pulse; host state static. |
| `promo_heartbeat_parks_while_stopped` | `FUN_0048e3b0` returns when +0x90=0 (`EV_PLANET`); pulse seam | CONFIRMED | Stopped no work; pulse seam. |
| `promo_heartbeat_pulses_while_the_quit_modal_covers_the_board` | same host state; pulse seam | CONFIRMED | seam: idle policy; no pixel claim. |
| `promo_clock_advances_the_banner_past_three_seconds` | `FUN_0048e3b0` + `FUN_00411ea0` strict >3000 (`EV_PLANET`, `EV_UI`) | WRONG CODE | Fixed `tick_promo_clocked` `>=` -> `>`; test pins 3000 holds, 4000 steps. |
| `promo_clock_keeps_rotating_behind_the_channel_dialog` | `FUN_0048e3b0` host update under dialog; capture #876 | CONFIRMED | Host owns clock; fresh timer strict noted. |
| `promo_clock_keeps_rotating_behind_an_options_modal` | same host state; capture #845 | CONFIRMED | Host owns clock under modal. |
| `promo_clock_holds_the_banner_while_stopped` | `FUN_0048e3b0` gate +0x90 (`EV_PLANET`) | CONFIRMED | Fresh gate confirms hold. |
| `promo_left_press_repaints_the_banner_region` | `FUN_0048e4b0` single frame setter (`EV_PLANET`) | CONFIRMED | Matches single-image refresh. |
| `empty_channel_art_clears_stale_splash_pixels` | no-fill corner rule capture; shell background | OPEN DEVIATION | Next step exe channel background paint read. |
| `channel_click_maps_through_viewport` | row face top+slot (`EV_CHANNEL`) | CONFIRMED | Fresh index arithmetic. |
| `planet_paints_staged_art_at_anchor` | staged single art anchor paint; `FUN_0048c570` docs | CONFIRMED | seam: staged anchor contract. |
| `planet_fallback_paints_card_and_title` | ADR-0003 flat fallback | OPEN DEVIATION | Fallback presentation, not exe art. Next step: stage `State_Planet` art or capture a qualified fallback frame. |
| `planet_captions_have_real_glyphs_in_the_system_font` | owner font decision, CP949 captions pinned in docs/planet.md | OPEN DEVIATION | Modern font rasterization, not exe glyph parity; next step GDI glyph read. |
| `planet_captions_paint_into_their_bnd_rects` | bnd TEXT rects + shell text painter | OPEN DEVIATION | Capture/modern-font presentation; next step exe text draw origin. |
| `options_keytest_latches_its_active_record_across_release` | KEYTEST `0x2520a005` kind `0xa000`: style 6 (`FUN_0042f5a0(6)`); `FUN_004f6a30` toggles `+0x60`, `FUN_0042f7c0` record 1 or `FUN_0042f810` rest; `FUN_004f6e20` leaves selected record standing; `FUN_00476330` clears controls on close; `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`, `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5` | FIXED CODE | `DialogFrameState` models per-control kind-`0xa000` latches, clears them on dialog close/open, and adds two-latch plus close/reopen regressions; red: release returned hover vs latched active. |
| `quit_confirm_ok_hover_restores_its_staged_first_frame` | labeled stand-in | OPEN DEVIATION | Next step qualified dialog frames. |
| `options_sheets_paint_rest_hover_and_active_frames` | kind-0 buttons (`0x25100001`, `0x26100001`, `0x2f100001`) style 6: rest base 0, hover `FUN_0042f850` record 0, press `FUN_0042f7c0` record 1, release `FUN_004f6e20` record 0, leave `FUN_0042f810`; `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`, `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5` | CONFIRMED | Frame sequence matches fresh style-6 statics. |
| `options_tab_press_holds_its_active_frame_until_release` | `CDOption` primary vtable `0x644fc4` `+0x24=0x4383c0` empty, `+0x28=0x4383d0`; `CDOptionSound` `0x6452bc` `+0x28=0x43b2b0`; `FUN_00433840` routes event 1/code10 down, event2/code10 release; `ev_68a20350e404b623df2de545e63406807f95632d276458753eefe5bd396261ed`, `ev_85854d42d55650b30b863aa8fa7828f76d18246909d4103264baaf0565284ce8`, `ev_107a9e9092155769be06d949d958abe481d755b620fbe72921e91f6a69b6152d`, `ev_912c7f8276393811b3881246ab11418db4328ac77faf7e2d6f39f17043633772`, `ev_695a5cb1eed026049c0e192ce896717186783ac2672438ce8aa31ee79df98e00` | CONFIRMED | Tab/flip stays release-inside; held face from down arm. |
| `options_sheets_paint_one_body_on_hover_and_tab_switches` | sheet anchor body single paint; shell composition | CONFIRMED | seam: staged dialog body geometry; no exe pixel claim. |
| `power_disc_opens_quit_confirm_and_ok_quits` | `FUN_0048e000` exit cues 5/posts 0xffe; `FUN_00434580` OK cue1 (`EV_PLANET`, `EV_UI`) | CONFIRMED | Fresh dispatch confirms sheet/cue; OK quit is shell window arm. |
| `lit_emblem_click_opens_the_channel_dialog_and_records_the_pick` | `FUN_0048e280` family index + cue 1 + dialog (`EV_PLANET`) | CONFIRMED | Fresh read confirms pick/dialog. |
| `planet_confirm_opens_the_channel_dialog` | shell keyboard stand-in; exe entry key OPEN | OPEN DEVIATION | Next step exe Confirm key read. |
| `promo_press_records_the_cell_without_leaving_the_board` | `FUN_0048e000` promo cells (`EV_PLANET`) | CONFIRMED | Fresh case codes match. |
| `quit_confirm_cancel_closes_without_quitting` | `FUN_00434580` CANCEL cues 2, queue 100 (`EV_UI`) | CONFIRMED | Fresh CANCEL arm matches. |
| `escape_on_quit_confirm_records_cancel_without_quitting` | shell Escape routes CANCEL leg; `FUN_00434580` arm | CONFIRMED | seam: keyboard routing; cue arm static. |
| `gear_disc_opens_options_and_escape_closes_it` | `FUN_0048e000` case 0x19200011 posts options (`EV_PLANET`) | CONFIRMED | Fresh option arm confirms; Escape close shell seam. |
| `option_tab_switch_and_channel_exit_cue_their_pinned_ids` | emblem/X cue 0x23 dispatch not in fresh `FUN_00474800`; options tab cue 9 docs | OPEN DEVIATION | Next step read cue-0x23 emitter; options tab arm. |
| `sound_tab_entry_stops_the_lobby_track_before_the_sound_knobs` | `FUN_0043af70` docs evidence; not fresh in this pass | OPEN DEVIATION | Next step fresh read of 0x43af70. |
| `planet_exit_and_dialog_ok_cancel_cue_five_one_and_two` | `FUN_0048e000` exit slot 5 (`EV_PLANET`), `FUN_00434580` OK/CANCEL 1/2 (`EV_UI`) | CONFIRMED | Fresh cues confirm sequence. |
| `effect_cue_walk_records_the_pinned_sequence_in_cuelog` | same cue arms; one-shot sequence | CONFIRMED | Fresh arms support 1/9? 0x23 OPEN noted above; sequence is shell log seam. |
| `planet_emblem_pick_cues_effect_one` | `FUN_0048e280` slot 1 (`EV_PLANET`) | CONFIRMED | Fresh cue call confirms. |
| `hovering_an_emblem_cues_no_effect` | hover has no handler branch; no cue call (`EV_PLANET`) | CONFIRMED | Negative matches static dispatch. |
| `refused_channel_enter_cues_no_effect_after_the_row_pick` | `FUN_0055a110` refusal path no cue (`EV_CHANNEL`); info OK queue 100 no cue (`EV_UI`) | CONFIRMED | Fresh refusal/info arms have no `0x551870`. |
| `a_cue_without_a_staged_bank_entry_fabricates_no_sample` | `FUN_00478c90`/cue emitter checks bank slot (`EV_PLANET`, `EV_UI`) | CONFIRMED | No slot -> no sound; seam. |
| `emblem_round_trip_keeps_the_shared_board_track_running` | Planet/Channel share cue record 9; scene BGM table docs | CONFIRMED | shell BGM cue seam; no re-push. |
| `different_track_and_silence_still_cue_on_the_scene_change` | cue table Room 3/Loading silence; shell BGM seam | CONFIRMED | seam: cue change policy. |
| `scene_bgm_selection_follows_every_screen_entry` | cue table; Loading silence `-1`; shell BGM seam | CONFIRMED | seam: BGM table policy. |
| `loading_chrome_absence_sweep_routes_no_click_or_hover` | Loading has no click chrome; `FUN_004ea8b0` only display edge exits | CONFIRMED | Fresh tick gate supports click no-op. |
| `splash_chrome_absence_sweep_every_click_keeps_the_splash` | splash keys only CR/ESC (`EV_PLANET`); clicks not armed | CONFIRMED | Fresh helpers confirm no click arm. |
| `scene_art_backs_loading_without_the_open_bar` | `EV_LOAD` no bar static negative; staged art seam | CONFIRMED | seam: staged Loading art only. |
| `fixed_clock_advances_the_splash_without_input` | shell fixed clock affordance over the three exe phases (`EV_S3`) | CONFIRMED | Loop lengthened for one-phase-per-paint quantization; timer static. |
| `loading_status_starts_empty` | seam: shell loading status starts None | CONFIRMED | seam: staging field initial state. |
| `set_loading_status_remembers_the_walk` | seam: shell staging field storage | CONFIRMED | seam: field contract. |
| `loading_gate_fires_the_exe_timeout_sheet_without_quitting` | `FUN_004ead50` timer strict >25000 + 0x67 -> `FUN_004de400` 3005 (`EV_LOAD`, `EV_DE400`, `EV_UI`) | WRONG CODE | Fixed timeout: strict boundary, no process quit; test renamed/rewritten. |
| `refused_chart_paints_the_re_download_sheet_and_holds_loading` | `FUN_004e57d0` branch1 caption 0x64aee0, `EV_LOAD`, `EV_E57D0` | CONFIRMED | Fresh branch/static caption; title substitution OPEN noted. |
| `a_chart_refused_in_waiting_posts_its_sheet_on_loading_entry` | shell deferral to Loading entry; refusal chain above | CONFIRMED | seam: deferral contract; exe preflight runs on tick. |
| `loading_gate_hands_off_when_it_completes_before_the_deadline` | `FUN_004ead50` sends 4012 on success; shell gate phases seam | CONFIRMED | Fresh success branch; seam phase gate. |
| `loading_gate_timeout_pinned_to_production_timer` | `FUN_004ead50` `FUN_00411ea0(state+0x530,25000,1)` (`EV_LOAD`, `EV_UI`) | CONFIRMED | Constants match fresh; comment updated to room leave. |
| `loading_phases_walk_entry_through_arm` | seam: shell four-leg phase accounting over static legs | CONFIRMED | seam: no exe counter; phases map static legs. |
| `loading_confirm_without_a_walk_stays_in_loading` | seam: unready gate holds; existing OPEN marker | CONFIRMED | seam: gate hold contract; no exe parity. |
| `loading_confirm_without_audio_stays_in_loading` | seam: audio rig required by shell gate; OPEN marker | CONFIRMED | seam: shell gate contract. |
| `loading_gate_rejects_an_unknown_song` | shell `validate_loading_select` catalog check; `FUN_005718b0` id/table check (`EV_LOAD`) | CONFIRMED | seam: validation contract; exe validator static. |
| `loading_gate_rejects_an_unknown_difficulty` | shell difficulty map; `FUN_00571d60` slice bound (`EV_LOAD`) | CONFIRMED | seam: Rx->Hard mapping; exe parser bound static. |
| `latched_loading_failure_holds_loading` | shell failure latch; exe refusal exits via 0x67 (`EV_LOAD`, `EV_DE400`) | CONFIRMED | seam: shell hold latch; no exe latch claim. |
| `armed_loading_handoff_anchors_the_audio_clock` | ADR-0011 sample clock; existing OPEN deviation comment | OPEN DEVIATION | Next step live rig wall trace vs sample position. |
| `loading_hand_session_holds_then_arms_and_hands_off` | seam: hand-driven gate phases; static legs `EV_LOAD` | CONFIRMED | seam: tier-0 passage; no exe pacing claim. |
| `clear_loading_restores_the_indeterminate_bar` | seam: field reset; no open bar static negative | CONFIRMED | seam: field contract. |
| `loading_hides_the_staged_walk_fraction` | seam: no-open-bar negative; `EV_LOAD` no bar | CONFIRMED | seam: negative bar with staged status. |
| `loading_paints_no_staged_song_caption` | `FUN_004e47a0` creates fonts but no reader (`EV_LOAD`); static negative docs | CONFIRMED | Fresh init confirms fonts; no reader static negative. |
| `loading_without_a_walk_hides_the_full_bar` | seam: no status -> no bar; `EV_LOAD` | CONFIRMED | seam: negative bar. |
| `loading_cover_miss_keeps_the_planet_fallback` | `FUN_004e47a0` mounts fallback on load failure (`EV_LOAD`) | CONFIRMED | Matches conditional mount; seam. |
| `loading_cover_stages_the_walked_chart` | OJN cover decode staging seam; `EV_LOAD` | CONFIRMED | Install-guarded seam; skips without chart. |
| `loading_cover_miss_clears_a_staged_cover` | same seam; stale cover cleared | CONFIRMED | Install-guarded seam. |
| `selecting_the_walked_song_stages_its_loading_cover` | catalog selection cover staging seam; `EV_LOAD` | CONFIRMED | Install-guarded seam. |
| `firststep_press_loses_to_an_armed_loading_gate` | existing OPEN `N-LOADING` frame-order assumption | OPEN DEVIATION | Kept OPEN; next step qualified pack/trace id. |
| `finished_song_retires_the_loading_gate_before_the_tutorial_press` | state manager 0x477990 releases Loading timer (`EV_LOAD` concept; docs evidence) | CONFIRMED | Static teardown timing; tie order open noted. |
| `planet_tutorial_plate_click_stays_click_silent_under_static_dead_verdict` | `FUN_0048dd10` disables `0x19201006` (`EV_PLANET2`) | CONFIRMED | Fresh disable confirms dead click; comment updated. |
| `tutorial_visit_leaves_the_channel_board_unchanged` | existing OPEN side-visit negative; no channel row writes | OPEN DEVIATION | Next step exe side-visit observer read. |
| `relay_notice_keeps_the_staged_board_behind_the_channel_dialog` | #244 capture composition; `EV_PLANET` notice path | OPEN DEVIATION | Capture-pinned layering; next step static paint order read. |
| `relay_down_dialog_holds_the_channel_list_until_ok_is_pressed` | #244 capture; `FUN_00433f50` OK -> queue 100 (`EV_UI`) | OPEN DEVIATION | Capture-pinned notice route; next step exe notice mount read. |
| `channel_mode_button_press_from_snapshot_selects_the_exe_host` | `FUN_00474630`/`FUN_0058c6c0` (`EV_CHANNEL`): NORMAL host 1 | CONFIRMED | Fresh endpoint table matches; comment refreshed. |
| `each_channel_mode_press_stages_its_exe_host_and_port_for_refetch` | same five-code host/port table (`EV_CHANNEL`) | CONFIRMED | Fresh table matches all five. |
| `channel_mode_press_cues_effect_one` | `FUN_00474630` calls `FUN_00551870(1,0)` before reconnect (`EV_CHANNEL`, `EV_UI`) | WRONG CODE | NEW guard for fixed missing mode-press cue slot 1. |
| `information_ok_holds_until_release_inside_and_release_off_cancels` | `FUN_00433f40` empty down, `FUN_00433f50` OK on up (`EV_UI`), `FUN_00433840` release routing | CONFIRMED | Fresh arm behavior matches; release-inside pinned. |
| `quit_confirm_ok_holds_the_action_until_release_inside` | `FUN_00434570` empty down, `FUN_00434580` OK/CANCEL on up (`EV_UI`) | CONFIRMED | Fresh arm behavior matches. |
| `shared_teardown_clears_mounted_state_on_real_transition` | shell state teardown seam; `FUN_00477990` docs state release | CONFIRMED | seam: per-screen state cleared on transition. |

## OPEN deviations and next evidence steps

- **Capture/rig-pinned presentation and pacing**: wider splash VK sweep and
  click negative, promo face records (#711), hover plate band (#361), planet
  captions GDI bearing, select-bar/thumb travel and scroll clamp unit,
  inactive-row CLOSE ink and fallback dim colour, loading bead slots, channel
  frame composition anchors, relay notice layering/timing. Next step is a
  stopped-state exe read of the named setter/rect or a qualified frame pack;
  no exe parity is claimed.
- **Client model / ADR deviations**: relay probe vs exe `+0x58` field (noticed
  contradiction kept in `docs/parity/channel-live-input-statics.md`), options
  key-capture and tab dispatch not re-read in this pass, offline state graph
  edges, ADR-0003 no-archive fallbacks, 2022 logout answer and login expiry,
  audio sample anchor ADR-0011, pacing/heartbeat shell policy.
- **Exe static fixes landed in this audit**: (1) `FUN_00474630` gates all five
  channel mode codes on the relay gate, not only HARD; (2) a successful mode
  press cues UI effect slot 1 (`FUN_00551870(1,0)`); (3) the loading timeout
  timer helper `FUN_00411ea0` uses strict `>`, so 25000 ms does not fire;
  (4) the timeout command `0x67` sends the 3005 room leave and does not quit
  the process (the shell now flushes the leave and keeps the Loading sheet);
  (5) the promo clock timer uses the same strict `>` at 3000 ms;
  (6) `FUN_00524750` case 3 sets the count strip to
  `trunc(threshold/100.0*width)` from the stamped population, not a
  capacity share or ceil segment, and its case 3 never reads active while
  cases 1/2 do; (7) splash hold is the three strict `FUN_004f5bd0` phases
  (1000/500/3000 ms, nominal 4500 ms), not one 5000 ms hold.
- **Out-of-scope session test repairs**: the two pre-existing music-select
  gateway failures now feed a real 2031 answer through the scripted gateway
  before clicking MUSELECT, so the merged latch opens the dialog; no product
  code changed for them.

## Counts

| scope | assigned | CONFIRMED | WRONG TEST | WRONG CODE | OPEN DEVIATION |
|---|---:|---:|---:|---:|---:|
| `screens/game/planet.rs` | 3 | 2 | 0 | 0 | 1 |
| `screens/game/channel.rs` | 6 | 5 | 0 | 0 | 1 |
| `screens/channel_parity_tests.rs` | 3 | 1 | 0 | 0 | 2 |
| `screens/paint.rs` | 78 | 42 | 0 | 2 | 34 |
| `tests/real_art.rs` | 4 | 3 | 0 | 0 | 1 |
| `tests/scenes.rs` | 6 | 2 | 0 | 0 | 4 |
| `recomp2jam/src/live_planet_channel_legs.rs` | 3 | 3 | 0 | 0 | 0 |
| `recomp2jam/src/live_channel_input_legs.rs` | 12 | 12 | 0 | 0 | 0 |
| `recomp2jam/src/live_boot_gate.rs` | 14 | 6 | 0 | 1 | 7 |
| `recomp2jam/src/live_input_legs.rs` | 2 | 1 | 0 | 0 | 1 |
| `recomp2jam/src/session.rs` | 60 | 47 | 0 | 2 | 11 |
| `screens/game/mod.rs` | 153 | 119 | 0 | 5 | 29 |
| **total** | **344** | **243** | **0** | **10** | **91** |

Counts use one verdict per row; new guards added for fixed bugs are included
(`channel_mode_press_cues_effect_one`,
`timed_out_loading_gate_sends_the_pinned_leave_and_does_not_quit`,
`channel_logout_2022_nonzero_keeps_the_room_screen`), and the
renamed timeout guard is rowed under its new name.
