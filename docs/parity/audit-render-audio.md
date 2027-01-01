# o2jam-render and o2jam-audio test audit

Scope: every `#[test]` under `crates/o2jam-render/src` (`font.rs`, `lib.rs`,
`png.rs`) and `crates/o2jam-audio/src` (`bgm.rs`, `lib.rs`), 162 tests.
Oracle: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). `VA = file offset + 0x400000`.
Every exe claim below was re-read fresh through REA 7.2.0 / Ghidra 12.2 for
this pass; existing docs and evidence comments were not used as the oracle.
Method: `docs/parity-method.md`, `docs/live-path-reachability.md`.

Verdict vocabulary (owner slice brief): `CONFIRMED` (assertions match the
exe or a documented seam), `WRONG TEST` (test rewritten to the exe rule),
`WRONG CODE` (production fixed at root cause and pinned), `OPEN DEVIATION`
(not statically traceable, capture-pinned/ADR deviation, or residual
untraced; next evidence step named). Pure port-only helpers with no exe
counterpart are `CONFIRMED` with `seam:` in the test comment.

## Fresh REA evidence

| tag | evidence id | sites read this pass |
|---|---|---|
| EV_CURTAIN | `ev_e314d09763f87627dea31290c85bd64e0b810c2199ac1e209ba5b5c96581a1f1` | `0x56eca0` note curtain cull (modes 1/2/3 rows `<=0xf0`, `>=0xf0`, `0xcc..=0x113`; 0/4..6 pass), `0x56f900` ring mode map, `0x56ffa0`, `0x56b730`, `0x582980` |
| EV_CORE | `ev_7075da36700db6a8566838eb8fa08ec252338d71483c2b2c340699edbe48f762` | `0x4249f0` DXSurface::Load (nonzero-only key colorkey, 16bpp key 555→565), `0x416410` packed-run memcpy (no colorkey, zero length ends), `0x4160e0` 4-mask, `0x415730` branch |
| EV_BLIT | `ev_5589df2a8c85dbd0aea6d9d878e8ecc55c47962d0e5a9547f794ef9b4e9b12b7` | `0x416250`, `0x42f870`, `0x42fcd0`, `0x42f040`, `0x42f5a0`, `0x42f400`, `0x42b5e0` viewport clip, `0x422f60` |
| EV_HALF | `ev_805e23a6031cfff24161739b8c823345bac1c6c8e0e4c30680ca395cd11478f2` | `0x421690` layer-3 half average (`0xf7de` 16bpp / `0x7bde` 15bpp) |
| EV_ANCHOR | `ev_58a98252c65476253d78c6be1980c4a6155d59f547f31d90fda44547c8d9b64c` | `0x41df80` anchor add (+0/+2 stride 0x14), `0x41e0f0` frame index `< +0x11c`, `0x41e120` `+0x134`, `0x41e140` u16 `+0x11c`, `0x42f760` `+0x148`, `0x42fe40` |
| EV_UPLOAD | `ev_bfe617d846d7e051fdf455597a3e7cabbee35069d8afa17406fdf0741b465ea0` | `0x42a970` 16bpp 555→565 `(w & 0x1f) | ((w & 0x7fe0) << 1)`, 15bpp raw copy |
| EV_KEYLOAD | `ev_e009741926cd4e0533f45e89f443c712f5bafd12c35cb5eede307b7b897daae3` | `0x42ba00` SetColorKey flag 8 low==high, `0x42b450` blit flag, `0x42ac30` row copy |
| EV_FONTHOST | `ev_3a2dfab9dff2c77f5a1b8302d01672cb2e372e8d12a3f806894b74bd3562a313` | `0x41c860` cache, `0x41c620` CreateFontA (height,width,weight; charset 1; quality 2), `0x41c7e0` extent "A", `0x42c4c0` TextOutA, `0x42c650` DrawTextA, `0x42c360` fit |
| EV_GATE | `ev_8b8272876a80635d75b9019784167cb8fcb68df97f25682447a13ced45302ef0` | `0x4e47a0` loading gate fonts: Trebuchet MS 27x65 `+0x524`, Arial 7x14 `+0x528`, Gulimche 6x12 `+0x52c`, weight 400 |
| EV_RESULTB | `ev_1f46aed94068dd8b774203c254e7ad50e6b42962d2e7c3527a64f0c41985cce6` | `0x4c2390` Result builder: Gulimche 8x16 `+0x64`, Arial 8x16 `+0x68`, weight 400 |
| EV_TEXTSTAGE | `ev_fd03a96be0921b089ebddc6816cc57167fa62fec37f171baae1df977ab396e0b` | `0x50f280` text control stager: Gulimche 6x12 at `+0x164` |
| EV_FACE | `ev_e8a03387e7201f51222d4dbc2f213aa91ef7737f91094ac7feb34a55d06dc4da` | `0x64407c` face bytes `b1 bc b8 b2 c3 bc` = 굴림체 (Gulimche) |
| EV_AUDIO | `ev_1a64540e5a665e4a68193e0dcdafe547d703f45a0cac015fa23c815de866336e` | `0x551820` selector -> `0x54bc50`, `0x551850` stop -> `0x54bce0`, `0x551870`, `0x551b20` gain/pan/channel, `0x551cd0`, `0x54bce0` stop handshake (bit 2, optional bit 4, ResetEvent/SetEvent/Wait 1000), `0x5a4b90` focus deactivation calls `0x551850(0)`, `0x54cd20` SetPan slot +0x40, `0x5703f0` strike dispatch |
| EV_WORKER | `ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04` | `0x54bc50` selector flags (bit 0, loop bit 0x10, id +0x84), `0x54bd60` worker (id -1 stop/no play; null slot skips; repeat flag), `0x54cb00` status/restore/Play, `0x54cbb0` Stop+SetCurrentPosition, `0x54ccd0` SetVolume slot +0x3c, `0x54cd70`, `0x5516d0` NoteBGVolume default 0xff, `0x552590` channel slot write |
| EV_PANASM | `ev_450ebdd88e0048f5ccfa2e17547fe44d4689580e0c2d35a61792544a8ddab86c` | `0x551b20` assembly: arg map, pan `(100-step*12.5)*-30`, volume `(100-vol*step/255*6.25)*-30`, channel 0..0x21 |
| EV_EXIT | `ev_9bb9528191b0391234fc9c4f954deba06f59830735dae32c735105fc174127b9` | `0x56ff50` reset note volumes + free chart cache, `0x48a190` stop scene `0x551850(1)` + stop one-shots `0x551ae0`, `0x432510` dialog stager (no sound call), `0x50dea0` child paint loop 0..count-1, `0x54f9e0/0x54fa70/0x54fac0` OJM body transforms |
| EV_OJMDEC | `ev_6c74602ba70f5449b8ad001e3d406ab647cd2b1a2f0f510585dba11ea3917bbd` | `0x54f580` OJM entry decode wrapper (transform flags, calls `0x412620`) |
| EV_DEC2 | `ev_d61587610d1c26b280550a4f2656a39e7a773a3ef61363adb60db0061f38fc18` | `0x412620` -> `0x4125b0` decode length check |
| EV_RES | `ev_1732123096e36f81879b8fafe914a3e2d742dbe983e72db765593cbb1884094a` | `0x4c1ca5` bytes push 0, push 0x13, call `0x551820` at `0x4c1caf` |
| EV_BANK | `ev_be6100793a80c2a3cd7551cc58a4af317a27158dc47f632cbf98af29cc9605f3` | boot bank table rows: `Music/BGM.ojm` row base 1 at `0x67f7bc`, rows for BGEffect/O2PlanetNPC/Event |
| EV_WINTER | `ev_6ca0350673829e71e3423e35bd5a3a9fd99ebf81007912f0f29f86275628558f` | row 5 `Music/BGMWinter.ojm`, mode-3 base `0x0d` at `0x67f894` |
| EV_COLOR | `ev_29cc1e26fec363f9cf8289fbf36a02431d552ec1cbfdfe61f677aa4550823140` | `0x42b9e0` page format field `+0x200`, `0x415cc0` display depth `+0x50` |
| EV_ID | `ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8` | binary overview: PE image base `0x400000`, sha256 match, 11,451 procedures, 7 segments |

## `crates/o2jam-render/src/lib.rs` — `fidelity_tests` (21)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `blend_edges_keep_endpoints` | no exe alpha arm; EV_ID | CONFIRMED | Doc comment added (seam port alpha helper). |
| `near_ink_bands_antialiased_coverage` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `blend_half_mixes_channels` | no exe alpha arm; EV_ID | CONFIRMED | Doc comment added (seam). |
| `layer3_half_average_matches_the_exe_kernel` | `FUN_00421690` EV_HALF, `0x42a970` EV_UPLOAD | CONFIRMED | Comment cites fresh EV and 16bpp mask 0xf7de. |
| `half_average_blit_inks_only_covered_pixels` | `FUN_00421690` EV_HALF | CONFIRMED | Comment cites fresh EV; covered-mask seam. |
| `translucent_fill_blends_inside_only` | no exe alpha arm; EV_ID | CONFIRMED | Doc comment added (seam). |
| `half_fill_blends_toward_source` | no exe alpha arm; EV_ID | CONFIRMED | Doc comment added (seam). |
| `scaled_blit_upscales_single_pixel` | no exe stretch kernel; EV_ID | CONFIRMED | Doc comment added (port nearest-neighbour seam). |
| `scaled_blit_skips_colorkey_and_clips` | `0x4249f0` EV_CORE, `0x42b5e0` EV_BLIT | CONFIRMED | Comment cites fresh EV; scale seam. |
| `scaled_blit_ignores_empty_geometry` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `scaled_alpha_blends_toward_sprite` | no exe alpha arm; EV_ID | CONFIRMED | Doc comment added (seam). |
| `scaled_alpha_zero_paints_nothing` | no exe alpha arm; EV_ID | CONFIRMED | Replaced stale OPEN #916 comment with seam note. |
| `cover_alpha_matches_opaque_cover` | no exe alpha arm; EV_ID | CONFIRMED | Doc comment added (seam). |
| `big_digits_match_their_bitmaps` | GDI exe text, port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `big_letters_match_their_bitmaps` | GDI exe text, port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `big_text_lays_out_with_spacing` | GDI exe text, port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `big_number_renders_without_leading_zeros` | GDI exe text, port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `rect_border_paints_only_the_ring` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `panel_content_insets_by_border` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `panel_paints_fill_with_opaque_border` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `translucent_panel_blends_fill_keeps_border` | no exe alpha arm; EV_ID | CONFIRMED | Doc comment added (seam). |

## `crates/o2jam-render/src/lib.rs` — `tests` (66)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `expand_maps_primaries` | `0x42a970` EV_UPLOAD, `0x42b9e0` EV_COLOR | OPEN DEVIATION | Comment says exe 16bpp upload converts 555→565 (0x03e0→565 0x07c0 green 251) while port composes 888 via the 15bpp direct expansion; next step rendered diff of a green sprite. |
| `intersect_rect_treats_over_wide_rect_as_reaching_the_far_edge` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam overflow guard). |
| `fill_clips_to_frame` | `0x42b5e0` EV_BLIT | CONFIRMED | Comment cites viewport clip EV. |
| `blit_skips_colorkey_and_clips` | `0x4249f0` EV_CORE, `0x42b5e0` EV_BLIT | CONFIRMED | Comment cites fresh EV. |
| `zero_color_key_leaves_black_pixels_opaque` | `0x4249f0`/`0x422f60`/`0x42ba00` EV_CORE, EV_BLIT, EV_KEYLOAD | CONFIRMED | Removed stale OPEN comment; key 0 installs no colorkey. |
| `blit_rejects_bad_geometry` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `full_curtain_keeps_the_whole_highway` | `0x56eca0` EV_CURTAIN | CONFIRMED | Comment corrected to seam (pure band helper, no live shell caller); shell `exe_curtain_admits` covered by the two new shell tests below. |
| `hidden_curtain_covers_the_bottom_fifth` -> `hidden_curtain_keeps_rows_through_the_240_line` | `0x56eca0` mode 1 `y<=0xf0` EV_CURTAIN | WRONG CODE | `visible_spans` rewritten from fifths to absolute exe rows; test renamed/pins rows 0..=240. |
| `sudden_curtain_shows_only_the_bottom_fifth` -> `sudden_curtain_keeps_rows_from_the_240_line` | `0x56eca0` mode 2 `y>=0xf0` EV_CURTAIN | WRONG CODE | Same root fix; test renamed/pins rows 240..479. |
| `dark_curtain_shows_only_the_middle_fifth` -> `dark_curtain_keeps_rows_204_through_275` | `0x56eca0` mode 3 `0xcc..=0x113` EV_CURTAIN | WRONG CODE | Same root fix; test renamed/pins rows 204..=275. |
| `reverse_dark_curtain_splits_top_and_bottom_fifths` -> `reverse_dark_mode_is_not_band_culled_by_the_note_dispatcher` | `0x56f900` kind 9→mode 4; `0x56eca0` EV_CURTAIN, `0x582980` | WRONG CODE | Fifths split refuted: mode 4 passes the band switch (whole highway); OPEN scoped to the effect overlay only; renamed. |
| `curtain_bands_round_on_heights_off_the_100_grid` -> `curtain_bands_pin_the_480_row_thresholds` | `0x56eca0` EV_CURTAIN | WRONG CODE | Replaced percent-rounding test with absolute band intersection on a partial highway. |
| `curtain_bands_round_from_the_staged_487_row_highway` -> `curtain_spans_keep_the_staged_487_row_highway_extent` | `0x56eca0` EV_CURTAIN | WRONG CODE | Rewritten to pin band spans at the staged 487 extent; shell maps rows via `exe_canvas_row`. |
| `empty_highway_has_no_visible_spans` | port helper; EV_CURTAIN | CONFIRMED | Replaced stale OPEN #916 comment with seam guard note. |
| `clipped_blit_drops_pixels_outside_the_curtain` | `0x42b5e0` EV_BLIT, `0x56eca0` EV_CURTAIN | WRONG TEST | Rewritten to blit across the Sudden span's 240 edge on a 480-row frame (drops 238/239, keeps 240/241). |
| `clipped_blit_without_clip_matches_plain_blit` | `0x42b5e0` EV_BLIT | CONFIRMED | Comment cites clip EV. |
| `all_digits_match_their_bitmaps` | GDI exe text, port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `digit_draw_clips_off_frame` | port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `number_renders_decimal_without_leading_zeros` | port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `all_letters_match_their_bitmaps` | port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `lowercase_maps_to_upper` | port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `text_lays_out_with_spacing` | port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `text_draws_through_the_embedded_ttf` | exe GDI cols `0x41c860` EV_FONTHOST, `0x4e47a0` EV_GATE; modern rasterizer seam | CONFIRMED | Doc comment added (seam modern rasterizer). |
| `text_skips_undrawable_bytes_blank` | port rasterizer; EV_ID | CONFIRMED | Doc comment added (seam). |
| `rgb555_image_decodes_and_blits` | `0x4249f0` EV_CORE | CONFIRMED | Comment cites little-endian word load EV. |
| `rgb555_image_rejects_size_mismatch` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `rgb888_image_requires_exact_byte_count` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `rgb888_blit_lands_and_clips` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `rgb888_blit_ignores_empty_geometry` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `stretch_doubles_each_pixel` | no exe stretch kernel; EV_ID | CONFIRMED | Doc comment added (seam). |
| `stretch_shrinks_from_top_left_samples` | no exe stretch kernel; EV_ID | CONFIRMED | Doc comment added (seam). |
| `stretch_ignores_bad_geometry` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `number_zero_renders_single_glyph` | port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `bind_bridges_codes_sprites_and_rects_in_order` | exe pairs by ordinal `FUN_00548640` (ev_3a869bb7…); port bridge seam | CONFIRMED | Doc comment added (seam bridge only). |
| `bind_bridges_inputs_positionally_truncating_short` | exe ordinal pairing (ev_3a869bb7…); port bridge seam | CONFIRMED | Doc comment added (seam). |
| `corners_build_sized_rects` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `scale_keeps_native_identity` | `0x415c80`/`0x415ca0` EV_BLIT | CONFIRMED | Comment cites 800x600 canvas. |
| `scale_shrinks_proportionally` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `native_dest_keeps_verbatim_rect` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `native_frame_detection_matches_800x600` | `0x415c80`/`0x415ca0` EV_BLIT | CONFIRMED | Comment cites fresh EV. |
| `native_present_fits_wide_window_with_side_bars` | port presenter; EV_ID | CONFIRMED | Doc comment added (seam). |
| `native_present_fits_tall_window_with_top_bars` | port presenter; EV_ID | CONFIRMED | Doc comment added (seam). |
| `native_present_rejects_zero_window` | port presenter; EV_ID | CONFIRMED | Doc comment added (seam). |
| `present_native_frame_letterboxes_and_scales_content` | port presenter; EV_ID | CONFIRMED | Doc comment added (seam). |
| `present_native_frame_preserves_stale_pixels_verbatim` | docs/channel-fill.md presenter policy; EV_ID | CONFIRMED | Comment cites policy (port presenter seam). |
| `center_places_box_mid_frame` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `cover_matches_plain_blit_at_same_size` | port stretch; EV_ID | CONFIRMED | Doc comment added (seam). |
| `cover_stretches_and_skips_colorkey` | `0x4249f0`/`0x42ba00` EV_CORE, EV_KEYLOAD | CONFIRMED | Comment cites nonzero key rule. |
| `cover_ignores_empty_targets` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `scene_layers_paint_back_to_front` | `0x50dea0` child loop EV_EXIT | CONFIRMED | Comment cites file-order paint EV. |
| `anchor_rect_marks_native_footprint` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `anchor_blit_lands_byte_exact_on_matching_rect` | `0x41df80` EV_ANCHOR, `0x42b5e0` EV_BLIT | CONFIRMED | Comment cites anchor/viewport EV. |
| `anchor_blit_clips_to_viewport_not_rect` | `0x42b5e0` EV_BLIT | CONFIRMED | Comment cites viewport clip EV. |
| `anchor_blit_paints_even_with_empty_bound_rect` | `0x41df80` EV_ANCHOR, `0x42b5e0` EV_BLIT | CONFIRMED | Comment cites both EV. |
| `anchor_blit_ignores_empty_geometry` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `anchored_blit_adds_signed_anchor_to_position` | `0x41df80` (+0/+2 stride 0x14) EV_ANCHOR | CONFIRMED | Comment cites signed anchor EV. |
| `anchored_blit_clips_to_frame_only` | `0x42b5e0` EV_BLIT | CONFIRMED | Comment cites viewport clip EV. |
| `anchor_blit_compares_colorkey_after_decode` | `0x4249f0` EV_CORE, `0x42a970` EV_UPLOAD | CONFIRMED | Caption cites decode/key EV; assertion now checks opaque/red/blue stable across 555/565, avoiding the OPEN display-expansion literal. |
| `native_scene_paints_layers_one_to_one_at_positions` | `0x41df80` EV_ANCHOR, `0x42b5e0` EV_BLIT | CONFIRMED | Comment cites fresh EV. |
| `native_scene_paints_file_order_over_background` | `0x50dea0` EV_EXIT | CONFIRMED | Comment cites file-order loop EV. |
| `stretch_blit_rgb555_skips_the_staged_portrait_backdrop_key` | `0x4249f0` EV_CORE | CONFIRMED | Comment cites nonzero-key EV; stretch sampler seam. |
| `native_scene_rejects_off_size_frames` | `0x415c80`/`0x415ca0` EV_BLIT | CONFIRMED | Comment cites 800x600 EV. |
| `packed_run_blit_lands_each_run_at_its_recorded_offsets` | `0x416410` EV_CORE, caller `0x416250` EV_BLIT | WRONG CODE | Removed invented colorkey skip: exe memcpy copies run words raw (zero length ends list); test now asserts the key-shaped word paints opaque. |
| `exe_frame_index_word_selects_the_painted_frame` | `0x41e120` `+0x134`, `0x41e140` `+0x11c`, `0x41e0f0` EV_ANCHOR | CONFIRMED | Comment cites fresh EV. |
| `frame_count_word_clamps_the_animation_to_the_staged_bodies` | `0x41e140`/`0x41e0f0` EV_ANCHOR | CONFIRMED | Comment cites fresh EV (`index < count`). |
| `control_count_word_bounds_the_staged_frame_table` | `0x42fcd0`->`0x41e140`->`0x42f760`; `0x42f870`/`0x42f040` EV_BLIT | CONFIRMED | Comment cites full count-word chain + consumer EV. |

## `crates/o2jam-render/src/lib.rs` — `image_draw_mode_tests` (1)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `mode_word_four_mask_split_is_pinned_and_branch_names_are_assumed` | `0x4160e0` mask 4, `0x415730` EV_CORE | CONFIRMED | Comment moved above `#[test]` with EV; enum branch names remain OPEN (next step Tier 3 mode-change capture). |

## `crates/o2jam-render/src/font.rs` (16)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `embedded_asset_parses_with_latin_and_hangul_coverage` | modern rasterizer seam; EV_ID | CONFIRMED | Doc comment added (seam). |
| `font_from_bytes_rejects_garbage` | port parser; EV_ID | CONFIRMED | Doc comment added (seam). |
| `latin_draws_ink_at_the_box_cell` | `0x50f280` EV_TEXTSTAGE | CONFIRMED | Comment cites Gulimche 6x12 cell EV. |
| `hangul_renders_real_glyphs_not_blanks` | modern rasterizer seam; EV_ID | CONFIRMED | Doc comment added (seam). |
| `jamo_cells_draw_for_the_chosung_grid` | modern rasterizer seam; EV_ID | CONFIRMED | Doc comment added (seam). |
| `missing_font_falls_back_to_the_bitmap_faces` | port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `missing_font_widths_fall_back_to_bitmap_formulas` | port fallback; EV_ID | CONFIRMED | Doc comment added (seam). |
| `loading_cell_pins_the_gate_trebuchet_face` | `0x4e47a0` EV_GATE, `0x50f280` EV_TEXTSTAGE | CONFIRMED | Comment cites fresh font-table EV; bitmap selection seam. |
| `cells_map_to_pinned_gdi_sizes` | `0x4e47a0` EV_GATE, `0x4c2390` EV_RESULTB | CONFIRMED | Comment cites all three table EV. |
| `unsupported_char_advances_blank` | port rasterizer; EV_ID | CONFIRMED | Doc comment added (seam). |
| `numbers_render_decimal_without_leading_zeros` | port formatting; EV_ID | CONFIRMED | Doc comment added (seam). |
| `glyphs_clip_at_frame_edges` | port rasterizer; EV_ID | CONFIRMED | Doc comment added (seam). |
| `freetype_box_advances_match_the_exe_table` -> `freetype_box_advances_match_the_measured_recipe` | `0x50f280` EV_TEXTSTAGE; recipe is Wine-GDI measured on Noto subset, not exe static | OPEN DEVIATION | Renamed; comment states measured recipe + ADR-0017 ruling 5 next step GDI pitch tables. |
| `freetype_box_cap_and_bracket_tops_match_the_exe_rule` -> `freetype_box_cap_and_bracket_tops_match_the_measured_recipe` | `0x42c4c0` EV_FONTHOST; subset-measured recipe | OPEN DEVIATION | Renamed; comment states subset-measured, ADR-0017 ruling 5 next step GDI metrics. |
| `freetype_box_inks_antialiased_not_1bit` | capture-pinned E2 tally; `0x42c4c0` EV_FONTHOST | OPEN DEVIATION | Comment marks capture-pinned grayscale; next step rendered oracle diff. |
| `freetype_missing_face_falls_back` | `0x41c620` EV_FONTHOST | CONFIRMED | Comment cites GDI fallback EV; modern rasterizer seam. |

## `crates/o2jam-render/src/png.rs` (3)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `png_carries_signature_and_dimensions` | port capture encoder; EV_ID | CONFIRMED | Doc comment added (seam). |
| `png_stored_blocks_round_trip` | port capture encoder; EV_ID | CONFIRMED | Doc comment added (seam). |
| `adler32_matches_the_reference_value` | port zlib helper; EV_ID | CONFIRMED | Doc comment added (seam). |

## `crates/o2jam-audio/src/bgm.rs` (16)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `result_slot_names_the_winter_bank_result_record` | `0x4c1caf` push `(0x13,0)` EV_RES; `0x551820`/`0x54bc50` EV_AUDIO; row 5 base `0x0d` EV_WINTER | CONFIRMED | Comment cites fresh EV; seam arithmetic. |
| `negative_id_silences_a_playing_track` | `0x54bd60` id -1 stops/no play EV_WORKER | CONFIRMED | Comment cites fresh EV. |
| `new_selection_replaces_the_playing_track` | `0x54bd60` stop old/start new EV_WORKER | CONFIRMED | Comment cites fresh EV. |
| `one_based_record_selects_the_matching_bank_entry` | BGM.ojm row base 1 EV_BANK; worker indexes slot EV_WORKER | CONFIRMED | Comment cites base-1 row and worker indexing EV; seam bank array. |
| `zero_and_unknown_ids_silence_the_channel` | `0x54bd60` null/missing slot skip EV_WORKER, EV_BANK | CONFIRMED | Comment cites fresh EV; seam bounds check. |
| `cue_through_null_backend_counts_frames_and_stays_contained` | `0x551820`->`0x54bc50`->`0x54bd60` EV_AUDIO, EV_WORKER | CONFIRMED | Replaced stale OPEN #916 comment with seam null-sink contract. |
| `focus_loss_silences_the_track_and_signals_the_worker_ack_handshake` | `0x5a4b90` calls `0x551850(0)`; `0x54bce0` flags/events/1000 ms EV_AUDIO | WRONG TEST | Test called `deactivate(true)`; exe focus path passes flag 0. Now `deactivate(false)` and expects `SetStopFlags { optional: false }`. |
| `silence_call_drops_a_playing_track` | `0x551820(-1)` / `0x54bd60` EV_WORKER | CONFIRMED | Comment cites fresh EV. |
| `play_scene_music_pushes_the_same_record_every_call` | `0x551820`->`0x54bc50` always re-arms EV_AUDIO, EV_WORKER | CONFIRMED | Comment cites fresh EV. |
| `same_record_cue_keeps_the_running_track` | port cue seam; `0x432510` no re-cue EV_EXIT; selector re-arm EV_AUDIO | CONFIRMED | Comment cites both EV and seam. |
| `cue_restarts_when_the_backend_stopped_playing` | selector re-arm EV_AUDIO/EV_WORKER | CONFIRMED | Comment cites fresh EV; seam policy. |
| `cue_switches_on_a_different_record` | worker stops old/plays new EV_WORKER | CONFIRMED | Comment cites fresh EV; seam policy. |
| `cue_switches_on_a_repeat_mode_change` | loop bit 0x10 EV_WORKER | CONFIRMED | Comment cites fresh EV; seam policy. |
| `cue_restarts_on_a_volume_change` | `0x551b20` volume formula EV_AUDIO, EV_PANASM | CONFIRMED | Comment cites fresh EV; seam policy. |
| `cue_silences_a_playing_track_and_keeps_a_silent_channel` | id -1 stop EV_WORKER | CONFIRMED | Comment cites fresh EV; seam policy. |
| `messenger_sheet_keeps_the_null_backend_scene_cue` | `0x432510` no sound call EV_EXIT | CONFIRMED | Comment cites fresh static negative EV. |

## `crates/o2jam-audio/src/lib.rs` (39)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `pcm_duration_math` | no exe counterpart; EV_ID | CONFIRMED | Doc comment added (seam). |
| `recording_backend_counts_a_song_stop_separately_from_scene_cues` | `0x56ff50` / `0x48a190` EV_EXIT | CONFIRMED | Comment cites teardown EV; harness seam. |
| `recording_backend_captures_the_exact_scene_pcm_and_loop_flag` | `0x54bc50` loop bit EV_WORKER | CONFIRMED | Comment cites loop-bit EV; harness seam. |
| `recording_backend_captures_a_stop_cue_without_pcm` | `0x54bc50` / `0x54bce0` EV_WORKER | CONFIRMED | Comment cites stop-cue EV; harness seam. |
| `pcm_content_hash_changes_with_samples_and_metadata` | port hash; EV_ID | CONFIRMED | Doc comment added (seam). |
| `null_backend_counts_frames` | port sink; EV_ID | CONFIRMED | Doc comment added (seam). |
| `sink_choice_never_reaches_hardware_for_a_test_arm` | port containment; EV_ID | CONFIRMED | Doc comment added (seam; live chain kept). |
| `garbage_is_not_valid_ogg` | `0x54f580`->`0x412620`->`0x4125b0` EV_OJMDEC, EV_DEC2 | CONFIRMED | Comment cites OJM decode wrapper EV; lewton seam. |
| `decodes_real_bgm_sample` | `0x54f580`/`0x412620` EV_OJMDEC, EV_DEC2; libvorbis audio data | OPEN DEVIATION | Comment marks data-pinned decoder parity; next step libvorbis/capture PCM hash compare. |
| `resample_keeps_rate_matched_audio_exact` | no exe software resample; EV_ID | OPEN DEVIATION | Comment names DirectSound rate conversion and next evidence step capture. |
| `resample_doubles_constant_frames` | no exe software resample; EV_ID | OPEN DEVIATION | Comment names next evidence step. |
| `queue_counts_consumed_device_frames` | DirectSound mix/clock OPEN; EV_ID | OPEN DEVIATION | Comment names coverage Music OPEN + next step DirectSound district/capture. |
| `queue_duplicates_mono_to_stereo` | DirectSound channel conversion untraced; EV_ID | OPEN DEVIATION | Comment names next evidence step. |
| `key_voice_mixes_over_pending_audio_at_playhead` | DirectSound mix order OPEN; EV_ID | OPEN DEVIATION | Comment names next evidence step. |
| `key_voice_rings_past_tail_without_moving_clock` | DirectSound voice + ADR-0011 clock; EV_ID | OPEN DEVIATION | Comment names next evidence step. |
| `bgm_keeps_its_sample_sequence_while_a_ui_effect_cue_plays` | DirectSound mix order OPEN; EV_ID | OPEN DEVIATION | Comment added OPEN marker; live chain kept. |
| `two_overlapping_ui_effect_cues_mix_over_continuous_bgm` | DirectSound mix order OPEN; EV_ID | OPEN DEVIATION | Comment added OPEN marker; live chain kept. |
| `looping_bgm_repeats_until_replaced` | loop bit 0x10 EV_WORKER | CONFIRMED | Comment cites fresh EV; port wrap timing seam. |
| `playing_exit_clears_queued_song_voices_but_keeps_the_scene_bgm` | `0x56ff50` + `0x48a190` stop scene/one-shots EV_EXIT | CONFIRMED | Comment explains backend split; shell separately calls `set_scene_bgm(None)`. |
| `once_bgm_plays_the_track_once_then_stops` | loop bit clear EV_WORKER | CONFIRMED | Comment cites fresh EV; port timing seam. |
| `new_bgm_selection_replaces_the_looping_voice` | worker stops old/plays new EV_WORKER | CONFIRMED | Comment cites fresh EV; port queue seam. |
| `queued_audio_layers_over_the_bgm_voice` | DirectSound mix order OPEN; EV_ID | OPEN DEVIATION | Comment added OPEN marker. |
| `empty_bgm_starts_no_voice` | `0x54bd60` null/empty decode skip EV_WORKER | CONFIRMED | Replaced stale OPEN #916 comment with EV + seam. |
| `null_backend_key_hit_counts_frames_like_struck_note` | port sink; EV_ID | CONFIRMED | Doc comment added (seam). |
| `null_backend_silent_key_gain_leaves_clock_untouched` | `0x551b20` gain formula EV_AUDIO, EV_PANASM | CONFIRMED | Replaced stale OPEN comment; seam gain<=0 guard, exe floor -3000 notes. |
| `mixer_voice_conversion_matches_live_queue_depth` | DirectSound buffer sizing OPEN; EV_ID | OPEN DEVIATION | Comment added OPEN marker. |
| `mixer_applies_per_note_gain` | `0x551b20` dB formula EV_AUDIO, EV_PANASM; mixer replacement | OPEN DEVIATION | Comment marks `SongMixer` offline replacement; next step DirectSound district/capture. |
| `pan_channel_gains_follow_the_directsound_hundredths_law` | `0x551b20` pan `(100-step*12.5)*-30`, `0x54cd20` SetPan +0x40 EV_PANASM, EV_AUDIO | CONFIRMED | Comment cites fresh EV; DirectSound law external contract. |
| `panned_voice_frames_attenuate_only_the_opposite_channel` | `0x551b20`/`0x54cd20` EV_PANASM, EV_AUDIO | CONFIRMED | Comment cites fresh EV; port conversion seam. |
| `mixer_panned_voice_attenuates_only_the_opposite_channel` | pan EV_PANASM; `SongMixer` replacement | OPEN DEVIATION | Comment marks OPEN mixer; pan law pinned. |
| `null_backend_panned_key_counts_frames_like_play_key` | `0x551b20`/`0x54cd20` EV_PANASM | CONFIRMED | Comment cites fresh EV; sink seam. |
| `mixer_clamps_instead_of_wrapping` | `SongMixer` replacement; EV_ID | OPEN DEVIATION | Comment marks OPEN mixer. |
| `mixer_offsets_late_voices_with_silence` | `SongMixer` replacement; EV_ID | OPEN DEVIATION | Comment marks OPEN mixer. |
| `mixer_ignores_silent_and_negative_gains` | `SongMixer` replacement; EV_ID | OPEN DEVIATION | Comment marks OPEN mixer. |
| `song_position_converts_frames_to_ms` | ADR-0011 wall-clock song time; sample counter probe only | OPEN DEVIATION | Comment names ADR-0011 and next step device-drift capture. |
| `song_clock_tracks_audio_time_and_drift` | ADR-0011 audio-only probe | OPEN DEVIATION | Comment names ADR-0011 and next step loopback timing. |
| `latency_probe_reports_pending_and_total` | port probe; device base OPEN | OPEN DEVIATION | Comment names next step loopback rig. |
| `probe_measures_queued_depth_on_a_synthetic_clock` | synthetic probe; device arm OPEN | OPEN DEVIATION | Comment names next step loopback capture. |
| `latency_probe_guard_records_measurement_for_budget_gate` | port probe; device arm + #76 OPEN; EV_ID | OPEN DEVIATION | Comment retained budget-device OPEN, next step loopback under Wine. |

## OPEN section — next evidence steps

| item | OPEN behaviour | next evidence step |
|---|---|---|
| `expand_maps_primaries` | exe 16bpp upload converts every 555 word to 565 (`0x42a970`; green 0x03e0→565 0x07c0 = 251), while the port composes 888 with the 15bpp raw-555 expansion. 53 shell colour/generation tests depend on the current expansion. | Render a solid 0x03e0 / mid-green sprite on the 16bpp exe capture and compare channel values; then choose the 565 path and re-pin affected shell generation hashes deliberately. |
| `freetype_box_advances_match_the_measured_recipe`, `freetype_box_cap_and_bracket_tops_match_the_measured_recipe`, `freetype_box_inks_antialiased_not_1bit` | glyph metrics/coverage are Wine-GDI recipe measurements on the Noto subset, not exe GDI tables; E2 is capture-pinned. | ADR-0017 ruling 5 endgame workstream: pin GDI pitch/metrics tables as data; rendered oracle diff for Box text. |
| reverse-dark effect overlay | `0x56eca0` does not band-cull modes 4/5/6; the effect sub-object paint (`0x582980` for 5/6, mode-4 path) is untraced. | Trace `FUN_00582980`/its mode-4 sibling and capture a reverse-dark frame. |
| `decodes_real_bgm_sample` | lewton vs exe libvorbis PCM parity is data-pinned from one 2026-11-05 read (bgRoom 44100/2ch/4746240). | Decode the same OJM blob with libvorbis (or capture exe output) and compare PCM hash. |
| `resample_*`, `queue_*`, `key_voice_*`, `bgm_keeps_*`, `two_overlapping_*`, `queued_audio_*`, `mixer_*` | software mixer/resampler/queue replaces DirectSound buffer playback and mix order; coverage Music row is OPEN. | ADR-0009 static sweep + REA dossier of the DirectSound mixer district, then a matched loopback capture at the device rate. |
| `song_position_converts_frames_to_ms`, `song_clock_tracks_audio_time_and_drift` | ADR-0011: live song time is wall clock; the sample counter is an audio-only probe. | Keep probe-only; loopback timing under Wine if drift is needed for logging. |
| `latency_probe_*` | device base latency (`device_latency_frames`) unknown; milestone-3 budget number hangs on #76. | Loopback timing on the sample clock under Wine fills `device_latency_frames`. |
| `mode_word_four_mask_split_is_pinned_and_branch_names_are_assumed` (enum names) | the 4-mask split is pinned, but which branch is the first control query vs lost-surface fallback is ASSUMED. | Tier 3 mode-change capture in #1056. |


## Counts

| verdict | count |
|---|---:|
| CONFIRMED | 128 |
| WRONG TEST | 2 |
| WRONG CODE | 7 |
| OPEN DEVIATION | 25 |
| **total assigned** | **162** |

Per file: `render/lib.rs` 88 (21 fidelity + 66 tests + 1 image mode), `render/font.rs` 16,
`render/png.rs` 3, `audio/bgm.rs` 16, `audio/lib.rs` 39.

## Added shell covering tests (not in the assigned 162)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `reverse_dark_mode_four_passes_the_band_switch` | `FUN_0056eca0` EV_CURTAIN, `ev_816c1bb1`, `ev_621327cb` | NEW | Pins `exe_curtain_admits` true for mode 4 across rows 0..480, both gate states. |
| `reverse_dark_lane_clip_rects_cover_the_whole_column` | `FUN_0056eca0` EV_CURTAIN, exe no lane-column clip `ev_0ceb10dc`, `ev_65b4047b` | NEW | Pins `lane_clip_rects` ReverseDark == Full (one column/highway rect); `_curtain` prefixed after branch removal. |

## Fixes and renames this pass

- **WRONG CODE — `visible_spans`** (`crates/o2jam-render/src/lib.rs`): replaced
  the item-text percent model (`pct_of` 20/40%) with the fresh `FUN_0056eca0`
  absolute 480-row bands (`<=0xf0`, `>=0xf0`, `0xcc..=0x113`); reverse-dark
  mode 4 is not band-culled (overlay OPEN). Reworked 6 tests and renamed them;
  the shell `exe_curtain_admits` reverse-dark special case now returns true
  (mode 4 passes the band switch) and the stale shell comment/unused import
  were corrected. `docs/bnd-audit.md` items 20 and 30 updated to the fresh read.
- **WRONG CODE — `blit_packed_runs`** (`crates/o2jam-render/src/lib.rs`):
  `FUN_00416410` copies run words with `memcpy` and applies no colour-key test;
  removed the invented key skip and updated the test to assert the key-shaped
  word paints opaque.
- **WRONG TEST — `focus_loss_silences_the_track_and_signals_the_worker_ack_handshake`**:
  exe focus deactivation `0x5a4b90` calls `0x551850(0)`; the test passed
  `true`. It now calls `deactivate(false)` and asserts `optional: false`.
- **Stale OPEN comments replaced with fresh evidence:** `zero_color_key_leaves_black_pixels_opaque`,
  `scaled_alpha_zero_paints_nothing`, `empty_highway_has_no_visible_spans`,
  `cue_through_null_backend_counts_frames_and_stays_contained`,
  `null_backend_silent_key_gain_leaves_clock_untouched`, `empty_bgm_starts_no_voice`.
- **Renamed tests (ledger lists both names):** `hidden_curtain_covers_the_bottom_fifth`,
  `sudden_curtain_shows_only_the_bottom_fifth`, `dark_curtain_shows_only_the_middle_fifth`,
  `reverse_dark_curtain_splits_top_and_bottom_fifths`,
  `curtain_bands_round_on_heights_off_the_100_grid`,
  `curtain_bands_round_from_the_staged_487_row_highway`,
  `freetype_box_advances_match_the_exe_table`,
  `freetype_box_cap_and_bracket_tops_match_the_exe_rule`.
- **Comment/evidence rule:** every assigned `#[test]` now has a doc comment
  directly above it naming the exe site + fresh evidence id or a `seam:`
  reason. Tautological assertions were not added; `scripts/check-tautological-asserts.sh`
  and `scripts/check-guard-evidence.sh` were run green.
- **QA follow-up:** `lane_clip_rects` now ignores its unused `curtain` as
  `_curtain`; the three stale ReverseDark "provisional spans" shell comments
  and the wrong `full_curtain` live-chain comment were corrected; two shell
  tests cover mode-4 admission and the lane-clip equality; every OPEN test
  comment cites an evidence id or `seam:`; the CONFIRMED stale-pixel row is
  no longer listed under OPEN.
