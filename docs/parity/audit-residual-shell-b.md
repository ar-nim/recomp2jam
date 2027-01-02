# Residual o2jam-shell core/game/avatar/staging/window test audit

Oracle: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). VA = file offset + `0x400000`.
Method: `docs/parity-method.md` (static-first) and
`docs/live-path-reachability.md`. Fresh REA reads were made for this pass
(Ghidra 12.2 through REA; evidence IDs below are new reads). Existing audit
ledgers and evidence comments were not used as the oracle.

Scope: every `#[test]` in the assigned files that is not already a row in an
existing audit ledger (`docs/parity/audit-*.md`, `docs/parity/playing-test-audit*.md`).
Assigned total: **377** tests. Enumerated side.rs has 50 uncovered
tests (one more than the brief estimate of 49); the exact list is below.

Fresh evidence legend (all on the pinned exe):

- `EV_ID` = `ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8`
  — binary overview: PE base 0x400000, 11,451 procedures, sha256 match.
- `EV_WIN` = `ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35`
  — `0x5a5190` window hub, `0x5a8ba0` hide web sheets, `0x4f4bd0` jamcard/coupon opener,
  `0x548b10` double-click notice, `0x5a5600` SC_CLOSE gate, `0x57d800` JPEG writer,
  `0x432090` cursor stage, `0x5a35c0`/`0x5a36d0`/`0x5a3820` error popup, `0x4f3e70` ESC.
- `EV_WIN2` = `ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b`
  — `0x478a00`/`0x478a60` scene/dialog getters, `0x4f7a10`, `0x5a5020`, `0x5a4b90` focus arm,
  `0x418dc0` PrintScreen, `0x5a50b0`/`0x5a50d0`, `0x542750`, `0x5a8ab0`, `0x4795a0`/`0x479750`.
- `EV_AV` = `ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724`
  — `0x52e730` pose selector, `0x52b9b0` paint, `0x52b180` CAvatar ctor (+0x1f0 0x42, +0x1f4 clock),
  `0x548640` rect pairing, `0x41df80` anchor add, `0x41e0f0`, `0x42f870`/`0x42f910`/`0x42f990`/`0x42f9b0`.
- `EV_AVASM` = `ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef`
  — `0x52b9b0` assembly: phase mod 0x30, 12/24-frame wrap, zero bump to 1, pose-row switch.
- `EV_SETF` = `ev_9855f50702aab35125682dec7da720f1259f33ce88e493d78da5f2ba4c23b48e`
  — `0x42f040` frame tick, `0x42f5a0` frame mode, `0x42fff0` one-frame draw, `0x42f560`, `0x42fe40`.
- `EV_CCBG`/`EV_CCBTN` = `ev_ce8ab7ee10e41e689fcec0491a974ed25b9c2a7a5aa761fd974be82fa65cf038` / `ev_d309f32577e5bfe355b807c79a55abf85b004926b8451a091c13a2f88b4ec5c5`
  — class setup frame rules `0x4f5d70`/`0x4f60c0`.
- `EV_CTOR` = `ev_7894ffc02d7667eb9a4861c66d945bb97740baac970707ace5cbc977649c84ac`
  — class ctors `0x4f5d00`/`0x4f6040`/`0x50a820`.
- `EV_FACT` = `ev_53fcab93c0cf930d1559498e4e1d40a5e2b5cfe6e1ebdd03d9ed14f2883b4a4d`
  — control factory `0x479900`.
- `EV_PLAY` = `ev_b4b907b6c70a1906cdf08c472c552e31bc4db23db4ee310017f949dc5ec51fe6`
  — `0x55fa20` 4015, `0x5414a0` rank setter, `0x5602a0` 4024, `0x56f900` ring/band scan,
  `0x5703f0` strike helper, `0x5631b0` 5026, `0x559020` login, `0x4a3ee0` MyRoom, `0x4aacea` arena store.
- `EV_P55` = `ev_b86e5b9c2b747cc5d44bca6756cbca57f7197f06efec89e716cc9599bde67286` (`0x55fa20`).
- `EV_P570` = `ev_47936b6ee210bb63686548079ef75b2d49321a7f8e59029990e5610272e138a7` (`0x5703f0`).
- `EV_P56E` = `ev_1ecf4bf926caa833f598a5af0e5ebc0421681b5eaad4c9318297aa19e1fb2515`
  — batch `0x56e170` sink, `0x56f900`, `0x5602a0` (parent `ev_025044810047e7cf1c1f2894e5152589006ea4fbbb53db9ec4452a59d853a5b8`).
- `EV_BTN` = `ev_4ed2c114768e923669f951c30cfd0050b4ab23be1e09bcfa8a4ac6bb778f8885`
  — button ctors `0x5296e0`, `0x51ea80`, `0x5238f0`, `0x520dd0`; assembly
  `ev_0c90b453a3b0fdbff7fa18b6b092c13f5e72752003b3cc9dd98de76c41aee81e`,
  `ev_2e64f27c8a22c0fdefa08531109af3edeacd57869231d647f166a7d9db6ff7dc`,
  `ev_0684f8d8431dcf96a544aec41ebc97c1ad1bde43b73e838d190c5934f6a074e8`,
  `ev_c8b5b85a780ee4ac334ec1a4498fb75c47618a82f845aa2349c0ca5b77c6186e`.
- `EV_TUT` = `ev_992a0d558f3475644791aef3ae0bf355638d6787f94262396902b72ff5a3f6ce`
  — `0x4f19e0` tutorial tick, `0x4f0d30` tutorial setup (13 deadlines), `0x495110` chart globals.
- `EV_SIDE` = `ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b`
  — `0x4351e0`, `0x436ac0`, `0x55ca00`, `0x48e280`, `0x48e990`, `0x48df50` (containing `0x48dd10`).
- `EV_MSG` = `ev_d443b0b75d13635920c345529fde34cec57060add7c18806934f30cfdfbfae90` (`0x436360` create/change body).
- `EV_E3001` = `ev_122b709d5244929e00b87623043ea8d3936f5c83e73dfe14229ca2eeff228334` (`0x55ca00`).
- `EV_HINT` = `ev_70dd06acfecad1660880e736e59dcb5be928b86e293fe1fb83709cbfd8d9cb75` (48 bytes at `0x644df4`).
- `EV_TITLES` = `ev_0c6bcb85bcf2972e8214fef4004488a21b281172d0231723ef4a0efe5e9e9279` / `EV_TITLES2` = `ev_51f15a4db3407e89e161e58aed9fc0f566e778416dc8615446f8a0f0296e260d`
  — exe room-title bytes; xref `ev_8037679129712a817bf44909983565886e6170f9f8d7c2c04b7a527ccacce2e8` at `0x436a5d`.
- `EV_DL` = `ev_affd1868ed567ba41d10ca2e4e2820aeede53f0735a1d0e074752e87cef42ad0`
  — `0x4bb1e0` StartMusicDownload, `0x4fa5b0` promote, `0x4f7a10`, `0x4f9410`, `0x543510`, `0x5454c0`, `0x5437f0`.
- `EV_SHOT` = `ev_4476627852d6d23450c687636c84cc51b9f2562f8ea4a7c8f88ea12674d8787b`
  — `0x42d0a0`, `0x4f5020`, `0x4f3d00`, `0x551820`, `0x551850`, `0x4f4ac0`, `0x563a60`.
- `EV_STAGE` = `ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9`
  — `0x4c2390` Result builder, `0x4dc750`, `0x4dcab0`, `0x4dd290` tutorial kits,
  `0x48a060`/`0x48a620` state-open stager, `0x476330` dialog pump.
- `EV_PAR` = `ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485` (`0x50dcc0` parent-relative OffsetRect).
- `EV_PLANET` = `ev_1f90400ce7f174dd84088f488e8fabd32fb4a1633ddbb018117a84257ee208a6` (`0x48dd10`/`0x48df50` planet ctor disables 0x19201005/06).
- `EV_CAP` = `ev_c205e126dd3aadac136d658344a3ff2ed06214b2e9e09f4da09160a6c9ca4fcc` (emblem caption CP949 bytes at `0x647acc`).
- `EV_CURT` = `ev_c5b2a34f152e2e576121ed395e5806f7c2272c5839179163b739391dad3628ac` (`0x56eca0` curtain bands).
- `EV_INV` = `ev_313f6adcd30e9a39a81d26a95bf64b3c964dc79b84109ee87eddaf03c493d15f` (`0x563a60` 5037 bag growth).

Verdict counts (assigned tests only):

| verdict | count |
|---|---:|
| CONFIRMED | 336 |
| WRONG TEST | 4 |
| WRONG CODE | 2 |
| OPEN DEVIATION | 35 |
| **total** | **377** |


## `crates/o2jam-shell/src/lib.rs` (11)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `lane_keys_cover_all_seven_lanes` | lane_key/lane_of map all seven lanes and reject lane 7; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `keymap_tracks_holds_and_releases` | Keymap press/release tracks held lanes and ignores Enter; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `default_window_matches_verified_7_55_mode` | native frame is 800x600; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `frame_clock_splits_ticks_and_alpha` | FrameClock splits ticks and fractional alpha; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `click_at_carries_press_then_release_in_order` | click_at builds pointer down then up with released button; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `press_at_holds_the_button_with_one_down_edge` | press_at builds one down edge and holds left; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `release_at_frees_the_button_with_one_up_edge` | release_at builds one up edge and frees left; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `pushed_edges_keep_arrival_order_for_the_drain` | push_edge keeps arrival order and set_sequence stores the stamp; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `paint_into_runs_game_over_caller_buffer` | paint_into paints the game into the caller buffer; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `backbuffer_matches_verified_mode` | backbuffer is 800x600 words; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `frame_clock_saturates_on_huge_deltas` | huge frame delta stays finite with alpha in 0..1; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/src/options.rs` (6)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `f8_scene_id_lookup_uses_only_pinned_scene_ids` | F8 scene lookup pins room 2 and playing 11; waiting has no pinned id; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: trace the state factory id for the waiting scene. |
| `requested_cursor_mode_applies_to_the_face_and_pointer_arm` | apply_cursor_mode face/arm/caption rules incl. global promotion stashing 2 with no face arm; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `window_cursor_sprite_stages_only_on_the_first_use` | WindowCursorStage loads once and reuses the stored surface; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `window_cursor_missing_sprite_stays_unstaged_after_one_attempt` | a missing cursor sprite is attempted once and never retried; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `window_cursor_surface_rejects_dimensions_wider_than_a_word` | WindowCursorSurface rejects dimensions above u16; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `three_key_defaults_bind_lshift_rshift_and_enter` | 3K defaults bind ShiftLeft/ShiftRight/Enter on lanes 0,2,3; ev_affd1868ed567ba41d10ca2e4e2820aeede53f0735a1d0e074752e87cef42ad0 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/src/music_download.rs` (5)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `enqueuing_a_room_song_marks_the_download_running` | enqueue adds the room song and is_running mirrors scene +0x4fc while queue is non-empty; ev_affd1868ed567ba41d10ca2e4e2820aeede53f0735a1d0e074752e87cef42ad0 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `the_same_room_song_is_queued_once` | a repeated room-song kick keeps one request; ev_affd1868ed567ba41d10ca2e4e2820aeede53f0735a1d0e074752e87cef42ad0 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `a_fetched_chart_is_promoted_from_temp_into_the_music_folder` | fetched chart parks in Music/Temp then promotes into Music; ev_affd1868ed567ba41d10ca2e4e2820aeede53f0735a1d0e074752e87cef42ad0 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `an_absent_source_chart_keeps_the_request_queued` | missing source chart leaves the request queued for retry; ev_affd1868ed567ba41d10ca2e4e2820aeede53f0735a1d0e074752e87cef42ad0 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `finishing_the_last_transfer_clears_the_running_flag` | finishing requests clears is_running only when the queue empties; ev_affd1868ed567ba41d10ca2e4e2820aeede53f0735a1d0e074752e87cef42ad0 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/src/control_record.rs` (4)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `resolve_frame_active_wins` | active frame 1 wins over hover and rest; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `resolve_frame_hover_restores_frame_zero` | hover selects body frame 0; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `resolve_frame_rest_keeps_stored` | rest keeps the stored record frame; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `paint_controls_skips_invisible_and_keeps_order` | paint_controls paints only visible records in insertion order; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/src/input_latency.rs` (4)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `judgement_stamp_forwards_the_live_dialog_host_query_for_a_double_click` | JudgementStamp forwards dialog_owns_input so the double-click notice still fires; ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `modeled_queue_time_passes_through_one_to_one` | queued dispatch adds zero shell ticks; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `unreached_judgement_arm_is_a_miss_not_a_zero` | Escape routes to menu and returns None, not zero latency; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `budget_holds_the_shell_added_number_not_the_queue_number` | within_budget gates added_ticks, not queue ticks; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/src/screen.rs` (4)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `boots_into_splash` | ScreenFlow::new starts at Screen::Avi; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `rejects_skipping_from_splash_to_play` | Avi cannot jump directly to Playing; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `splash_boots_into_the_bare_planet_board` | shell boot always shows the bare Planet board; launcher preselection is OPEN; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: capture the launcher preselection path and reconcile the boot phase. |
| `scene_bgm_cues_follow_the_pinned_table` | Avi cues (8,once), Planet/Channel (9,loop), Loading/Playing silence; ev_4476627852d6d23450c687636c84cc51b9f2562f8ea4a7c8f88ea12674d8787b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/src/avatar_source.rs` (1)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `repeated_identity_landings_share_one_decoded_avatar` | repeated read_installed_avatar returns the same Arc; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/src/music_install.rs` (1)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `music_folder_listing_packs_the_chart_files_only` | listing keeps o2ma###.ojn charts and drops BGM.ojm; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/src/window/capture.rs` (4)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `capture_log_records_events_frames_and_dumps` | capture log records routed events, frame lines and content dumps; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `capture_log_records_judged_strikes_on_delivery` | delivery appends one judged lane line without a second intake; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `judged_lines_precede_drained_edges_in_fake_sink` | judged lines precede each drained snapshot edge; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `capture_log_flushes_each_line_for_concurrent_readers` | each capture log write flushes so readers see the line; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/tests/real_art.rs` (2)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `avi_paints_real_logo_through_the_bound_record` | real STATE_AVI bound IDC_BACK_LOGO stages and paints the archive logo; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `sound_slider_step_repaints_the_real_bar_fill_without_moving_the_record` | real sound-slider step repaints the bar right cap in place; ev_4476627852d6d23450c687636c84cc51b9f2562f8ea4a7c8f88ea12674d8787b | OPEN DEVIATION | Comment states OPEN + next evidence step: rendered diff against the 7.55 options frame for the real bar cap (#916). |

## `crates/o2jam-shell/tests/scenes.rs` (2)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `splash_paints_logo_card_over_background` | splash paints background, card band and logo ink; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `splash_paints_logo_through_scene_art_only` | splash paints only through the bound scene staging; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/tests/e864_chart_replay.rs` (1)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `e864_replay_judges_every_parsed_chart_note_through_the_lane_input_path` | every parsed e864 chart note is judged Cool through snapshot lane input; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/src/playing.rs` (2)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `staged_fields_keep_the_bind_time_bar_and_count_grid` | staged TIME rect keeps bnd y 556; archive-less fallback keeps exe tally grid; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: trace the State_Playing.bnd control paint arms for #843 (#916). |
| `curtain_mode_bands_pin_the_480_row_edges_and_gate` | curtain gate and mode bands: mode1 <=0xf0, mode2 >=0xf0, mode3 0xcc..=0x113; gate +0x17d4/mode +0x12c; ev_c5b2a34f152e2e576121ed395e5806f7c2272c5839179163b739391dad3628ac | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/src/window.rs` (62)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `coupon_host_arm_needs_the_state_13_selector_and_a_stored_handle` | hub state-13 UI-event arm reaches opener 0x4f4bd0 with selector 1 and a stored handle; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35, ev_4476627852d6d23450c687636c84cc51b9f2562f8ea4a7c8f88ea12674d8787b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `coupon_host_arm_leaves_the_jamcard_selector_alone` | selector 0 stays off the coupon opener arm; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `jamcard_host_arm_opens_only_on_the_zero_selector_tier0` | opener 0x4f4bd0 selects jamcard only for selector 0, coupon for 1, none otherwise; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `coupon_host_arm_needs_the_ui_message` | only WM_APP+0x32 reaches the coupon opener arm; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `exe_app_hide_message_hides_web_sheets_with_a_stored_handle` | WM_APP+0x31 hides both stored web handles through 0x5a8ba0; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `static_scene_repaints_only_on_input` | static scene with no input owes no repaint; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `static_scene_repaints_the_dirtied_pass` | static scene repaints the pass dirtied by input; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `heartbeat_scene_paints_its_first_pass_immediately` | first heartbeat pass paints immediately and arms the next deadline; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `heartbeat_scene_paces_repaints_off_the_last_paint` | heartbeat waits to the deadline, then re-arms off that paint; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `avatar_step_survives_a_paint_that_eats_the_deadline_slack` | 66 ms heartbeat grid skips a 45 ms paint cost; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `heartbeat_skips_deadlines_missed_by_a_long_paint` | a paint longer than a step resumes on the next grid point; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `heartbeat_scene_repaints_at_once_on_input` | input repaints immediately and re-arms the heartbeat; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `committed_text_reaches_the_game` | route_text forwards committed text to the game; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `erase_reaches_the_game` | route_erase forwards each erase to the game; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `lane_keys_still_reach_their_lane` | lane press and release reach the game through snapshot delivery; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `left_press_reaches_the_game_at_native_pixels` | native-size pointer press/release maps 1:1 and reaches the game; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `mouse_input_arm_routes_motion_then_both_edges_to_the_game` | motion caches pointer and press/release edges queue for one freeze; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `snapshot_intake_delivers_both_edges_in_one_freeze` | one freeze carries both queued pointer edges; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `frozen_snapshot_drains_the_queue_exactly_once` | a freeze drains the edge queue and the next freeze carries none; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `button_state_survives_empty_freezes_between_edges` | held button state persists across edge-less snapshots; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `seam_game_forwards_the_live_dialog_host_query_for_a_double_click` | SeamGame forwards dialog_owns_input so the double-click notice fires; ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `mouse_input_arm_arms_the_planet_press_split_after_the_pinned_key` | ESC leaves Avi through 0x4f3e70; planet gear down arms and up fires Options; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `quit_confirm_ok_reaches_the_window_exit_decision` | quit-confirm OK reaches should_exit_after_frame through snapshot intake; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `focus_arm_forwards_both_activation_edges_to_the_game_loop` | route_focus_change forwards both activation edges; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `playing_focus_exit_selects_the_three_pinned_scene_captions` | activation captions: Playing->Room, empty Loading->lobby, named Loading->Waiting; ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `focus_return_from_playing_installs_room_with_the_pinned_caption` | focus loss records pause; activation returns Playing to Room with Room caption; ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `focus_return_from_loading_with_empty_title_installs_room_with_lobby_caption` | focus return from Loading with empty title installs Room with lobby caption; ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `intra_frame_tap_registers_exactly_one_click` | press+release queued in one frame fire exactly one click; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `state_without_edges_never_clicks` | pointer motion without edges never fires a click; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `mouse_input_arm_drops_a_press_in_the_letterbox_bars` | letterbox press maps to None and queues no edge; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `clicks_need_a_sized_surface` | unsized surface drops pointer edges; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `letterbox_bars_never_click_through` | 1600x900 side bars reject while native edges map; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `window_mapping_rejects_degenerate_geometry` | zero width or height rejects window mapping; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `present_accepts_native_backbuffer_at_native_size` | 800x600 present layout has zero offset and native draw size; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `present_letterboxes_wide_window_with_uniform_scale` | wide window letterboxes with 200 px side bars and 1200x900 draw; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `present_letterboxes_tall_window_with_uniform_scale` | tall window letterboxes with top/bottom bars and 600x450 draw; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `present_rejects_zero_window_sides` | zero window sides reject present; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `present_rejects_mismatched_window_buffer` | window buffer length mismatch rejects present; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `present_rejects_short_backbuffer` | short native backbuffer rejects present; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `present_layout_covers_small_window_from_full_frame` | 80x60 window scales the full 800x600 frame; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `present_clears_only_bars_over_stale_pixels` | present clears only letterbox bars and scales the stale frame verbatim; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `present_paints_letterbox_bars_black` | letterbox bars paint black while content keeps frame pixels; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `mode_change_rebuilds_the_800x600_surface_and_window_style` | changed display mode rebuilds 800x600 surfaces/fullscreen and records clock; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `supplied_error_string_reaches_the_modal_popup_arm` | 0x5a35c0 formats supplied text and 0x5a8ab0 picks popup or delayed close; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35, ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `numeric_error_code_resolves_before_the_popup_arm` | 0x5a36d0 resolves text via 0x5a3820; code 0 is silent; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `supplied_error_paints_a_popup_over_the_window_frame` | staged error popup paints distinct ink over the scene; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35, ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `mapped_error_code_paints_its_pinned_text_in_the_popup` | mapped code paints pinned message; unknown code paints fallback; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `zero_error_code_leaves_the_window_frame_unchanged` | code zero leaves the frame silent and unchanged; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `double_click_raises_the_pinned_notice_only_with_the_state_bit` | state bit 2 raises notice 10,3,0; x/y are shell-extracted press coordinates; ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `window_double_click_queues_the_pinned_notice_when_the_bit_is_set` | two window presses queue notice 10,3,0,21,42 when the dialog host bit is set; ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `one_left_press_queues_no_double_click_notice` | one left press never reaches the double-click notice arm; ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `presses_outside_the_window_queue_no_double_click_notice` | presses outside native bounds form no double-click pair; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `resize_clears_the_pending_double_click_press` | a Resized event drops the pending first press; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: capture two presses spanning a Resized event in the 7.55 hub. |
| `far_apart_press_pair_queues_no_double_click_notice` | a 10 px press pair exceeds the shell 4 px double-click rectangle; ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | OPEN DEVIATION | Comment states OPEN + next evidence step: pin GetDoubleClickTime/SM_CXDOUBLECLK at the hub or capture it. |
| `slow_press_pair_queues_no_double_click_notice` | a 600 ms press pair exceeds the shell 500 ms double-click time; ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | OPEN DEVIATION | Comment states OPEN + next evidence step: pin GetDoubleClickTime at the hub or capture it. |
| `press_pair_with_a_clear_bit_queues_no_double_click_notice` | 0x548b10 posts nothing when control mode bit 2 is clear; ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `legacy_window_close_disposition_fixture_is_exit_loop` | legacy Tier 3 helper fixture returns ExitLoop; this is not the CloseRequested path (CloseRequested posts (2,0xffe) via QuitConfirm for room, or Ignore for scenes 7/10); ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Test renamed/comment corrected to legacy helper fixture; actual CloseRequested path remains covered by tier1_loading_window_close_is_ignored_by_the_exe_scene_gate. |
| `tier1_loading_window_close_is_ignored_by_the_exe_scene_gate` | 0x5a5190 consumes SC_CLOSE; 0x5a5600 returns for scene ids 7 and 10, other scenes post notice (2,0xffe) via 0x478c90 and call 0x5a8b20; ev_cee8ee7391f397b72ca1b966ec78ca5ebecf7ea7b703d68180d0d4ad60d4b1a1, ev_743e73134c91adf627e48d1d8896f76c7aee37cd7b5913a592c62eb46d5fa3df | CONFIRMED | Test now asserts room maps to QuitConfirm and quit_confirm_notice() is (2,0xffe); no direct exit. |
| `print_screen_key_writes_the_current_native_frame_as_a_jpeg` | PrintScreen outside states 10/11 writes an 800x600 JPEG and consumes one name; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35, ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `failed_print_screen_write_keeps_the_counter_and_surfaces_the_error` | failed write rolls back counter and returns error text; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `print_screen_in_loading_and_playing_states_writes_no_file` | VK_SNAPSHOT 0x2c is ignored in scenes 10 and 11; ev_1738e2d623ba160327c39a6924d48536aab065d8a8cd99f1c1b8f946e9c6ad35, ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `cash_bill_window_event_passes_the_callers_publisher_through` | WM_APP+0x32 selection passes caller publisher through; provenance names FUN_0045e010 switching DAT_00768b7c cases 0..4 with no default arm; ev_2c00e86d5d5c264279535b7340a2b541583592d88c778ebe225b2b0c52ef0434, ev_06fb388be28ce2f1e9bb1589393dfdc27f9a090d7f0412ed71afc41497f08710 | CONFIRMED | Guards now check FUN_0045e010/DAT_00768b7c/no default arm per main; runtime global value stays OPEN. |

## `crates/o2jam-shell/src/avatar.rs` (74)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `setup_frame_follows_the_exe_class_style_rules` | CCBackground 0x10 setup mode2 -> record0; CCButton 0x20 styles 4/b/c -> record0; other classes leave current frame0; ev_ce8ab7ee10e41e689fcec0491a974ed25b9c2a7a5aa761fd974be82fa65cf038, ev_d309f32577e5bfe355b807c79a55abf85b004926b8451a091c13a2f88b4ec5c5, ev_9855f50702aab35125682dec7da720f1259f33ce88e493d78da5f2ba4c23b48e | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `featured_card_figure_uses_the_full_body_sprite_at_the_exe_pose` | featured card uses SA0501.ojs frame 21 full-body sprite (127x168 at 81,40); ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: trace the exe featured-card pose/frame selector and capture. |
| `cart_card_figure_uses_the_exe_cart_phase_and_relative_anchor` | cart card uses SA0302.ojs frame 9 (69x144 anchor 0,-2) vs entry frame (72x141); ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: trace the exe cart-card frame/phase selector. |
| `decodes_first_image_with_colorkey` | raw sprite55 2x1 decodes with magenta colorkey and opaque red pixel; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `skips_non_raw_images` | a sprite image whose byte size is not raw is skipped; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `wear_picks_one_body_per_part_from_the_wearer_parity` | wearer parity selects male even / female odd slot and one body per part; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `wear_picks_one_body_for_each_part_block` | each part block yields one body (torso + two sleeves), not fifteen; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `wear_follows_the_kit_pose_in_every_block` | one kit pose letter applies to every block; missing kit pose draws nothing; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `worn_pose_reads_the_instrument_row_type` | instrument row type 0xf/0x10/0x11/0x12 selects pose rows 4/1/3/2; ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `empty_pose_slot_selector_returns_no_body` | empty exact pose/parity slot returns no body; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `empty_pose_slot_stages_no_substitute_body` | empty exact slot stages no substitute body from other parity/pose; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `empty_pose_slot_ignores_the_male_parity_for_a_female_wearer` | female wearer with empty idle slot does not draw the male body; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `layers_composite_at_anchors_in_order` | layers composite in push order at their record anchors with colorkey skip; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `worn_figure_stacks_resolved_sprites` | worn figure resolves male/female slots from the sprite names and stacks them; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `empty_equipment_stages_the_pinned_default_naked_kit` | empty equipment stages default body 30 + face 35/36; face-only wire gains default body; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: trace the exe equip-to-default composer statically. |
| `face_only_wire_kit_stages_the_default_bare_arms` | face-only wire kit also stages default arm item 31; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: trace the exe item-31 companion rule statically. |
| `live_face_only_kit_stages_the_pinned_arm_sprite` | real avatar.opa face-only wire stages 01MI13LA arm at (128,121) 43x43; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: static equip composer + fresh crop check. |
| `equipped_figure_keeps_its_own_layers_without_default_fallback` | `FUN_00540e40` type-slot overwrite (`ev_e745df128098894bb6140c0ad4b996072c4bcd11504dbe992db27d63a1ecffa6`); `FUN_0053fe50` face default (`ev_e0e0390067552fb4ff7957af58ad0357c996a2eaf6b0f0c9810db363897d4971`) | CONFIRMED | FIXED CODE: `compose_worn_rows` now overwrites categories 0..4 with base kit 30/31/33/32/34 (or 0x2f9/0x2fa/0x2fc/0x2fb/34 for face 0x2fd/0x2fe), keeps a valid type-5 face >=0x23 else default male/female 35/36, then appends other worn rows. Test covers worn-body replacement, valid face retention, and special face kit. |
| `worn_figure_skips_unresolvable_pieces` | unknown ids, missing entries and invalid bodies are skipped; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `my_room_figure_reads_fetched_character_equipment` | my-room figure reads character equipment through load_worn_figure; unresolvable default ids skip; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `archive_sprite_loads_by_name` | archive sprite loads by name and rejects missing/garbage bodies; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `ojn_cover_rejects_non_chart_bytes` | ojn_cover_figure rejects garbage, empty and OJM bytes; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `ojn_cover_stage_names_the_song_illustration` | installed o2ma757.ojn cover decodes as one 800x600 layer at origin; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `combo_runtime_ref_routes_the_stage_atlas` | _Note_Combo.ojt routes to stage-strided Note_Combo4.ojt atlas with 8 frames; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `strided_figure_decodes_parser_frames_at_record_anchors` | strided sprite decodes record-major frames at each record anchor/key; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `strided_search_accounts_exactly_or_not_at_all` | only accounting-exact stride routes; plain/truncated/unknown do not; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `prefixed_oji_body_routes_to_composed_layers` | prefixed .oji body composes one layer per frame with row spans and key-zero gaps; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `oja_animation_routes_to_frame_layers` | .oja animation routes to one layer per stored frame with pasted row groups; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `oja_bodies_render_from_the_archive` | three Playing1.opi .oja bodies decode 6/6/16 frames; jam tail is 300x300 at 0,0; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `oji_prefixed_bodies_render_from_the_archives` | ten 7.55 prefixed .oji bodies decode with their stored frame counts; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `oji_repeated_y_bodies_render_from_the_archives` | three repeated-y .oji bodies decode as one-frame figures; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `avatar_item_by_id_finds_rows_in_file_order` | avatar_item_by_id returns the first matching row and None for unknown; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `bound_art_paints_at_its_record_anchor_not_its_rect` | anchored body paints at its record anchor, never at the bound rect; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `duplicated_anchor_and_rect_agree_on_one_pixel` | when anchor equals rect origin the art lands on the shared pixel; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `unbound_placements_still_paint_at_record_anchors` | all-zero rect leaves the record anchor as the only placement; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `unbound_anchors_scale_with_the_frame` | native anchors scale proportionally on a 400x300 frame; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `zero_anchor_body_paints_at_its_bound_rect_origin` | zero-anchor body stages its view at the bound rect origin; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | OPEN DEVIATION | Comment states OPEN + next evidence step: static the exe control view origin for zero-anchor bound bodies (#916). |
| `scene_placement_paints_one_frame_of_a_single_body` | one image-control body paints only its current frame (record 0); explicit selector paints record 1; ev_9855f50702aab35125682dec7da720f1259f33ce88e493d78da5f2ba4c23b48e | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `scene_placement_keeps_one_frame_per_stacked_body` | stacked bodies each paint one frame at their own anchors; ev_9855f50702aab35125682dec7da720f1259f33ce88e493d78da5f2ba4c23b48e | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `clone_placement_paints_one_frame_at_its_rect_plus_anchor` | SET clone placement positions rect+anchor and paints one record; ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485, ev_9855f50702aab35125682dec7da720f1259f33ce88e493d78da5f2ba4c23b48e | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `anchored_record_ignores_bound_rect_and_paints_one_frame` | any anchor offset self-positions the body and paints only record 0; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724, ev_9855f50702aab35125682dec7da720f1259f33ce88e493d78da5f2ba4c23b48e | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `scene_block_finds_room_by_name` | scene_block finds STATE_ROOM and misses absent blocks; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `scene_sprite_names_keep_file_order_without_repeats` | scene sprite names keep file order and drop duplicates; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `scene_rects_pair_entries_with_bnd_corners` | rect pairing uses ordinal (code & 0xfff)-1; self row stays out; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `probe_staged_anchor_in_box` | diagnostic probe prints staged anchors in the box; no assertion; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `probe_venue_layers` | diagnostic probe prints venue layer geometry; no assertion; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `probe_venue_layer_content` | diagnostic probe prints venue layer pixels; no assertion; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `probe_picture_prop_owner` | diagnostic probe prints picture prop samples; no assertion; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `probe_miniature_box` | diagnostic probe prints miniature-box images; no assertion; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `behind_names_match_quoted_and_resolved_forms` | behind-sprite predicate accepts quoted/resolved venue names; strip family stays in strips; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `archive_sprite_load_ignores_ascii_case` | ASCII case fallback loads main_level.ojs for Main_level.ojs; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `runtime_behind_ref_loads_through_its_bare_stem` | _Playing_BG.ojs falls back to Playing_BG.ojs; true misses stay None; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `stage_kit_arms_follow_the_variant_and_bare_ojt_formats` (was `stage_unsettled_kit_arms_take_the_bare_stem`) | Fresh `FUN_004e7850` (`ev_6b78c673b98a921aa59ad51054015ebfab84e371017103aa1293446d9e853d4d`): gate-set names `Note_Click<stage>_<variant>.ojt`, LongCombo/Num bare `%s.ojt`, `ojs` extension `%s%d.ojs`, other extensions `%s%d.%s`; gate-clear names `Note_Click`/`Playing_Effect_Jam` `%s.oja`, `ojs` extension `%s%d.ojs`, and LongCombo/Num or other non-`ojs` extensions bare `%s.ojs` | OPEN DEVIATION | Loader now rejects bare `Note_Click.ojs` for a staged ref (negative assertion); the variant-aware call has no non-test caller yet. Next: wire the note_click_variant source into staging/PlaySkin. |
| `behind_paint_clips_exclusion_zones` | behind pass clips excluded rect columns; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `foreground_paint_skips_behind_sprites` | foreground and behind passes paint disjoint sprite sets; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `scene_figures_paint_zero_anchor_body_at_its_bound_rect` | zero-anchor body paints at the scaled bound rect origin, not frame corner; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | OPEN DEVIATION | Comment states OPEN + next evidence step: static the exe view origin for zero-anchor bound controls (#916). |
| `scene_figures_skip_missing_sprites` | scene painter leaves the buffer untouched when no figure resolves; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `figure_extent_covers_anchors_and_sizes` | figure extent measures anchors plus sizes without centering; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `bound_layers_paint_at_their_authored_positions` | bound zero-anchor list paints from rect origin; anchored button paints at its anchor; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | OPEN DEVIATION | Comment states OPEN + next evidence step: static the exe view origin for zero-anchor bound controls (#916). |
| `unbound_layers_paint_at_the_record_anchor` | without .bnd the sprite anchor positions art 1:1; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `anchor_placements_skip_artless_and_scrollbar_entries` | anchor_placements skips art-less and scrollbar rows and keeps deferred names; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `figure_layers_index_in_paint_order` | layers index in paint order and empty figures have no layer; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `every_bound_body_paints_on_its_authored_position` | every decodable bound body paints on its anchor/rect authored position; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | OPEN DEVIATION | Comment states OPEN + next evidence step: static zero-anchor view origin and re-run the 40+ entry proof (#916). |
| `kitted_figure_breathes_one_frame_per_part` | a 12-frame part paints one paint-clock frame while a single-frame body paints every frame; ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `avatar_animation_phase_clock_guard` | phase is (ms/66)%48; 66 ms tick and 48 steps; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724, ev_7894ffc02d7667eb9a4861c66d945bb97740baac970707ace5cbc977649c84ac | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `avatar_construction_clock_phase_guard` | born_ms stamps construction and phase derives from now-born; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724, ev_7894ffc02d7667eb9a4861c66d945bb97740baac970707ace5cbc977649c84ac | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `avatar_part_frame_follows_the_exe_frame_rule` | frame rule: phase below count shows phase; 12/24-frame bodies wrap with zero bump to 1; others hold frame 1 or 0; ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `tt222d_breathing_body_advances_between_animation_steps` | one 66 ms step advances the 12-frame part; phase 12 asks frame 1, never frame 0; ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `tt222d_still_part_holds_its_pose_and_never_blanks` | one-image body holds frame 0 across all 48 phases; ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `tt222d_instrument_pose_animates_the_sleeves` | 12-frame instrument pose advances one frame per step and never stacks; ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `tt222_selection_path_paints_one_frame_per_run` | a 5-frame run paints one frame per tick, never all five; ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `tt222_hand_run_paints_one_frame_per_run` | a 24-frame hand run paints one frame per tick, never all 24; ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `tt222_single_paint_blits_one_pose_per_hand_anchor` | live tester kit stages one pose per anchor in a single paint; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: trace the exe variant-per-anchor selection gate. |
| `tt222d_live_kit_moves_between_animation_steps` | live kit stages 12-frame and 1-frame parts; one step moves it and phase 12 equals frame 1; ev_d2a8975854079e01162a35987081bc6119614c25325c005b69d4db72055378ef | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |

## `crates/o2jam-shell/src/staging/tests.rs` (65)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `from_block_rejects_unknown_names` | State::from_block rejects unknown and empty block names; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `result_row_merges_the_verdict_banner_and_bottom_counter_font_by_name` | Result row stages State_Result plus Result_WinLose and Result_NumFont_Blue extras; ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `full_canvas_rows_name_their_archive_and_extras` | AVI bound Interface row, Loading Playing MusicLoading, Tutorial Playing three guide/kits; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `stage_context_defaults_to_stage_less_solo` | StageContext default has no arena stage, key_mode 0 and solo; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `shop_stages_priced_children_at_the_exe_origin_but_shelf_art_raw` | priced shop children stage at exe origin y-offset while shelf art keeps raw bnd origins; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: trace the exe shop child origin / audit table static. |
| `shop_row_pick_at_the_visible_button_hits_the_first_row` | visible cart-add button picks row 0 while raw bnd center hits none; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: trace the exe shop row hit geometry statically. |
| `shop_priced_children_share_one_origin_without_double_moving_art` | priced ink cells and gift half move once; anchored buy/preview keep raw rects; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: trace exe shop child origin and hit rect statically. |
| `live_shop_bnd_stages_the_audit_visible_row_and_price_origin` | installed shop bind stages row pick at 238,263 and won price y239; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: static shop bind staging + stopped-state capture. |
| `channel_bare_bound_entries_stage_as_artless_controls_with_zero_rects` | bare BOUND channel entries gate zero-class rows and stage zero rects with no figure; ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `avi_stages_its_logo_through_the_bound_pairing` | STATE_AVI sole bound entry IDC_BACK_LOGO gets the single full-bleed rect; ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `tutorial_stages_all_seven_receptor_kits_from_the_archive` | Tutorial stages seven KeyEffect_Tutorial kits plus backdrop/guides; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `full_canvas_miss_keeps_placement_with_empty_slot` | full-canvas miss keeps the placement and records the miss; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `byname_table_names_the_exe_literal_sheets_beside_playing` | BYNAME_TABLE lists State_Playing_network, Avatar_Info and Map_Avatar binds; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `payment_views_stage_through_their_own_rows` | Payment and Payment2 block rows stage their bound figures; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `room_state_stages_named_figures_at_bound_rects` | Room stages two named figures at their paired bound rects; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `result_state_merges_banner_by_name` | Result merges banner and bottom-counter font figures by name; ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `missing_body_keeps_block_with_empty_slot` | missing sprite body keeps placement, records one miss and no figure; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `corrupt_body_behaves_as_missing` | corrupt sprite body stages no figure and records the miss; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `placements_survive_total_figure_miss` | placements survive when no figure decodes; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `miss_logs_warning_with_state_block_and_entry` | missing body warns with state, block and entry; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `screen_view_maps_bound_scenes_to_states` | state_of_screen maps bound scenes to their staging states; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `screen_view_maps_full_canvas_scenes_to_states` | Avi and Loading map to their full-canvas states; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `playing_backdrop_name_cycles_by_arena_stage_mod_three` | solo backdrop is Playing_NormalBG{stage%3 or 3}; team prefix uses P2PBG; ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `playing_team_backdrop_uses_the_arena_stage_mod_two` | team backdrop picks P2PBG1/2 by arena stage mod 2; ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `playing_backdrop_sprite_membership_matches_runtime_built_names` | is_playing_backdrop_sprite admits the six runtime-built backdrops and rejects others; ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `playing_backdrop_loads_its_mode_arm_frame_only` | backdrop members load frame1 for NormalBG2/P2PBG1, frame0 for Note_BG, None for Menu; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `playing_subset_orders_behind_backdrops_then_bound_run` | Playing staging orders BACK1 backdrop, behind members, then EXIT/VOL bound run; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `playing_context_selects_solo_family_members` | solo 7-key context stages NormalBG2/Note_BG/Menu/Vol and leaves team/3key slots empty; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `playing_context_selects_team_family_members` | team play context stages P2P7KeyNote_BG and empties solo/3key members; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `playing_key_mode_selects_note_background` | 3-key context stages 3Key_Note_BG and empties solo/P2P members; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `playing_missing_body_keeps_placement_with_empty_slot` | missing Vol_Mark keeps six placements and records one miss; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `side_view_maps_bound_sides_to_states` | state_of_side maps all side screens incl. Payment/Tutorial; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `cash_charge_sheet_stages_the_b8_frame_client_and_close` | b8 Cash Charge frame at 171,3 477x592 with dialog-relative client/close clones; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: static Cash Charge mount origin + qualified capture. |
| `cash_charge_close_press_hits_the_b8_sprite_anchor` | boot-3 press at 590,23 lands on the staged close sprite anchor; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: static close anchor and hit sweep capture. |
| `billing_and_gift_web_sheets_stage_only_their_bound_chrome` | Payment stages 9 rects, Payment2 12, ChargeCash 3 with no embedded web page figure; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: live web-sheet capture and page-body layout pin. |
| `shopping_bag_add_sheet_stages_seven_parent_relative_rects` | cart-add sheet stages its seven bnd rects relative to the frame origin; ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `music_info_sheet_stages_inking_rects_from_its_bind` | music-info parked sheet stages inking rects for its paint ids; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `emotion_sheet_stages_inking_rects_from_its_bind` | emotion help sheet stages nine inking rects for its paint ids; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `skill_info_sheet_stages_inking_rects_from_its_bind` | skill-info sheet stages eleven inking rects for its paint ids; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `change_nickname_sheet_stages_inking_rects_from_its_bind` | change-nickname sheet stages six inking rects for its paint ids; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `change_title_sheet_stages_inking_rects_from_its_bind` | change-title sheet stages five inking rects for its paint ids; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `whisper_sheet_stages_inking_rects_from_its_bind` | whisper sheet stages five inking rects for its paint ids; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `question2_sheet_stages_inking_rects_from_its_bind` | question2 sheet stages four inking rects for its paint ids; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `event_sheet_stages_inking_rects_from_its_bind` | event sheet stages three inking rects for its paint ids; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `conference_sheet_stages_inking_rects_from_its_bind` | conference sheet stages three inking rects for its paint ids; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `gift_view_sheet_stages_inking_rects_from_its_bind` | gift-view sheet stages 19 rects with pinned corners and inking paint ids; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `messenger_sheet_rows_stage_the_pinned_rect_counts` | six messenger sheets parse 77/6/7/13/6/5 bnd rects and stage placements; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `messenger_sheet_children_stage_at_the_parsed_parent_origin` | messenger children add the parsed frame origin while the frame stays put; ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `messenger_frame_states_stay_open_until_a_qualified_mount_pack` | all six parked messenger sheets carry records but no exe frame-state pin exists; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: qualified mount pack naming the frame states. |
| `install_loader_reads_archives_from_given_root` | install loader reads Interface1.opi and Playing1.opi from a given root; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `install_loader_skips_cleanly_without_game_data` | missing install root yields empty InstallArchives; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `repeated_staging_reuses_one_cached_archive_pair_when_root_is_present` | repeated install archive reads share the same Arc bytes; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `missing_root_never_displaces_cached_archives_when_data_is_hidden` | a missing root returns empty without evicting cached archives; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `scrollbar_params_never_warn` | scrollbar parameter rows are not treated as missing files; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `channel_info_stages_over_planet` | DIALOG_CHANNEL_INFO stages two placements with the backdrop figure; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `planet_sheets_stage_over_planet` | Planet option and quit dialog rows stage their figures; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `information_dialog_stages_the_one_ok_sheet` | DIALOG_INFORMATION maps to Planet host and stages its one-OK sheet figures; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `room_dialogs_stage_without_a_caller` | create-room and password dialogs stage figures even with no caller; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `table_driven_bodies_leave_the_select_bar_to_the_caller` | Dialog_ChannelSelectBar is not staged by the table-driven dialog row; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `payment_page_maps_its_nine_bound_rects_from_the_installed_declaration` | installed Payment page maps nine bound placements to pinned corners; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `payment_page_keeps_a_zero_rect_record_without_inventing_geometry` | zero bnd record stages one zero rect with no invented geometry; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `gift_page_maps_its_twelve_bound_rects_from_the_installed_declaration` | installed Payment2 page maps twelve bound placements incl. twin rects; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `merged_payment_sheet_keeps_both_declared_page_groups` | merged payment sheet keeps 9 and 12 placements per page group; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `set_item_card_children_stage_once_under_each_card_origin` | four SETITEM_EX cards clone avatar/title children at card origins; ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |
| `state_container_self_rows_take_no_rect_beside_their_sibling_buttons` | state container self rows drop before placements while sibling buttons keep rects; ev_c4db74c1ddc3b4150581329ce9927e8093b8845d54708633c9a3c69dfd04f5e9, ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam. |

## `crates/o2jam-shell/src/screens/side.rs` (50)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `shop_cart_button_uses_the_exe_class_defaults` | ShopCart ctor 0x5296e0 installs vftable, calls base, runs two +0x64 memsets of 280 bytes, clears +0x17c/+0x180; ev_0c90b453a3b0fdbff7fa18b6b092c13f5e72752003b3cc9dd98de76c41aee81e | WRONG TEST | fixed table+assertion: second cleared block is +0x64, not +0x17c |
| `gift_list_button_uses_the_exe_class_defaults` | GiftList ctor 0x51ea80 calls base, two +0x64 memsets of 36 bytes, one helper at +0x94, clears +0x8c/+0x90; ev_2e64f27c8a22c0fdefa08531109af3edeacd57869231d647f166a7d9db6ff7dc | WRONG TEST | fixed table+assertion: second cleared block is +0x64, not +0x88 |
| `music_shop_rank_list_button_uses_the_exe_class_defaults` | RankList ctor 0x5238f0 clears words +0x64/+0x68/+0x70 and byte +0x6c; ev_0684f8d8431dcf96a544aec41ebc97c1ad1bde43b73e838d190c5934f6a074e8 | WRONG TEST | fixed table+assertion: cleared byte is +0x6c, not +0x6b |
| `music_shop_left_list_button_uses_the_exe_class_defaults` | LeftList ctor 0x520dd0 calls two list helpers, clears word +0x64 and bytes +0x74/+0x75/+0x76; ev_c8b5b85a780ee4ac334ec1a4498fb75c47618a82f845aa2349c0ca5b77c6186e | WRONG TEST | fixed table+assertion: cleared bytes are +0x74..+0x76, not +0x1d |
| `tutorial_guide_frames_pin_page_records_and_coach_wrap` | Guide_Text clamps page-1 to record 12; Guide_Ani runs a 12-record 66 ms cycle; ev_992a0d558f3475644791aef3ae0bf355638d6787f94262396902b72ff5a3f6ce | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `create_room_create_hits_the_parent_offset_rect` | create-room children hit at parent origin + bnd rect; verbatim storage center misses; ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `password_ok_hits_the_parent_offset_rect` | password OK child hits at back origin + local bnd center; ev_9e171cfc0f9c823f4798d0f229184dfdebad3cef451e4ce6f7c6d01c59515485 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `emblem_plate_clip_matches_the_sweep_bboxes` | emblem plate clip reproduces the Wine sweep bboxes inside the button rect; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: pin the exe plate hover rect/static paint source. |
| `emblem_plate_clip_follows_the_staged_placement` | plate clip shifts with the staged button rect using measured insets; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: pin the exe plate rect relative to the staged control. |
| `lists_all_seven_side_screens` | ALL_SIDE_SCREENS has seven entries; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_maps_to_solo_mission_block` | Planet maps to STATE_PLANET, State_Planet.bnd and CStatePlanet; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_button_hits_follow_the_pinned_bnd_rects` | planet_hit resolves HARD/NORMAL/EASY/FREE/DRUM center rects in strip order; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_button_hit_edges_are_exclusive` | planet hit rects are left/top inclusive and right/bottom exclusive; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_free_and_drum_clicks_stay_unbound` | FREE 0x19201005 and DRUM 0x19201006 hit rects but select no band; ev_1f90400ce7f174dd84088f488e8fabd32fb4a1633ddbb018117a84257ee208a6, ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_band_rects_match_the_pinned_buttons` | planet_band_rect maps bands to pinned rects; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_dispatch_table_maps_codes_to_actions` | planet_action_for_code maps emblem codes to bands, FREE/DRUM none, disc/promo codes to actions; ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_promo_cells_answer_clicks_at_their_staged_rects` | promo cells answer inside staged rects and nowhere with no placements; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_dispatch_hit_tests_the_staged_bnd_rects` | staged placements win over pinned fallback rects for EXIT/emblem/OPTION; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_emblem_captions_decode_to_the_pinned_strings` | five emblem captions and the quit message decode from exe CP949 bytes at 0x647b00..0x647acc and file 0x247258/0x2472af; ev_c205e126dd3aadac136d658344a3ff2ed06214b2e9e09f4da09160a6c9ca4fcc, ev_1215eb0b9ff3146680c84b630c52cc4f66298743119c2249544dcbf66b4c4e51, ev_cee8ee7391f397b72ca1b966ec78ca5ebecf7ea7b703d68180d0d4ad60d4b1a1 | CONFIRMED | Comment updated: quit message is exe-pinned at 0x647258/0x6472af; OPEN removed. |
| `planet_option_tabs_name_their_blocks_and_exits` | option tabs name blocks/bind/exit codes; first-open tab Sound is capture-pinned; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: static first-open tab selection or qualified capture. |
| `tutorial_is_stub_with_backdrop_art` | Tutorial side has no block/bind but CStateTutorial and Playing_TutorialBG backdrop; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `lobbies_visit_every_side_screen` | Channel/Room/Waiting can visit every side screen; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `main_flow_never_opens_side_screens` | Avi/Loading/Playing/Result cannot open side screens; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `sides_never_return_to_main_flow` | side screens cannot return directly to main-flow screens; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `create_room_dialog_dispatch_names_every_control` | create-room and password code tables map every declared control; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `default_room_titles_are_the_eight_pinned_exe_entries` | eight CP949 default titles match exe bytes and index wraps mod 8; ev_0c6bcb85bcf2972e8214fef4004488a21b281172d0231723ef4a0efe5e9e9279, ev_51f15a4db3407e89e161e58aed9fc0f566e778416dc8615446f8a0f0296e260d, ev_8037679129712a817bf44909983565886e6170f9f8d7c2c04b7a527ccacce2e8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `prefilled_default_title_is_selected_so_edits_replace_it` | prefilled default title starts selected; typing replaces and backspace clears; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `create_room_form_commit_gates_title_and_locks_password` | commit needs title and modes; password placeholder is 0x31 '1' with zero levels; ev_d443b0b75d13635920c345529fde34cec57060add7c18806934f30cfdfbfae90, ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `change_title_form_maps_the_room_info_bytes_to_the_lit_faces` | change-title open seeds title/password/levels and lights mode/key faces from bytes 0/1 and 0/2; ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `change_room_info_body_carries_the_flag_byte_without_the_0x31_placeholder` | word-8 body carries +0x205 flag, +0x212/+0x213 levels and room-info dword, with no 0x31 placeholder; ev_d443b0b75d13635920c345529fde34cec57060add7c18806934f30cfdfbfae90 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `room_info_words_fold_the_3001_answer_over_the_song_id` | 0x55ca00 reads two strings, five bytes and a u16; high nibble ORs into bits 28..31 over the song id; ev_122b709d5244929e00b87623043ea8d3936f5c83e73dfe14229ca2eeff228334 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `room_info_words_seed_from_the_joined_room` | joined room seeds title, key/mode bytes and song id; sheet words are 7 and 8; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `change_sheet_refuses_mode_faces_and_pins_the_hint_bytes` | sheet word 8 refuses mode faces; hint literal is the 48 CP949 bytes at 0x644df4; ev_70dd06acfecad1660880e736e59dcb5be928b86e293fe1fb83709cbfd8d9cb75, ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `create_room_form_refuses_empty_or_blank_title_and_unset_modes` | commit refuses empty/blank title or unset modes; ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `create_room_form_mode_bytes_match_exe` | mode bytes are Normal 0 / Live 1 and 3-key 0 / 7-key 2; ev_d443b0b75d13635920c345529fde34cec57060add7c18806934f30cfdfbfae90 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `room_dialog_forms_bound_text_at_caps` | title/password edit fields cap at 22/12 chars; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: read the exe edit-control length limits. |
| `side_sprites_resolve_in_block_order` | side_sprite_names keeps block order and empty MyRoom list; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `tutorial_resolves_to_its_backdrop` | Tutorial block lists only Playing_TutorialBG as its sprite; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `side_figures_load_through_archive_wiring` | side figures load resolvable archive entries and ignore garbage/missing; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `side_scene_paints_loaded_figures` | side scene binds two rects and paints loaded figure ink; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_bands_cover_every_level_slot` | level 0/1/2 map to EASY/NORMAL/HARD; PLANET_FREE_LABEL is exe CP949 튜토리얼 at 0x647ad4 and ASCII FREE is absent; ev_757d22ecde9ec513a6272a4a8695bb82ee247c9e3943d816d65a81e3f59749bf, ev_fae1e1b6e4c57c716460c1ab21e3c93b4f0bb5268f601041f3968b228ac6f6c1 | CONFIRMED | Code and test now use exe label 튜토리얼; plan free caption follows it; OPEN removed. |
| `planet_missions_pair_every_song_with_every_band` | three catalog songs pair with all three bands in order; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_missions_for_band_lists_only_the_picked_band` | mission filter returns only the requested band; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_song_count_skips_dead_slots` | song count skips dead catalog slots; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_band_census_counts_every_song_per_band` | band census returns three bands with per-band song counts; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_captions_carry_band_and_song_count` | band/free captions format NAME (count) with exe FREE label 튜토리얼 (0x647ad4); ev_757d22ecde9ec513a6272a4a8695bb82ee247c9e3943d816d65a81e3f59749bf, ev_fae1e1b6e4c57c716460c1ab21e3c93b4f0bb5268f601041f3968b228ac6f6c1 | CONFIRMED | Expected free caption updated to 튜토리얼 (2)/(0) from the exe label. |
| `planet_tutorial_plate_next_step_names_only_the_dead_plate` | next-step note names SendInput and 0x19201006, not FIRSTSTEP; ev_1f90400ce7f174dd84088f488e8fabd32fb4a1633ddbb018117a84257ee208a6 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `tutorial_backdrop_loads_from_archive` | tutorial backdrop loads from archive and rejects garbage/empty; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `side_scene_skips_figures_without_art` | side scene paints nothing when figures are absent; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `planet_board_carries_five_emblem_hit_rects` | all five emblem rect centers resolve planet_hit; ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## `crates/o2jam-shell/src/screens/game/mod.rs` (79)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `dialog_host_query_tracks_the_3003_refusal_and_its_ok_dismissal` | staged 3003 refusal sheet owns input; OK clears ownership; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `menu_backs_out_of_lobbies` | menu Back walks Room->Channel->Planet; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `life_read_reports_the_avatar_gauge_word` | life() starts LIFE_MAX and follows the score life word; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `tier0_4015_jam_value_reaches_the_member_word_and_queue` | 4015 selector 1 reads u16 value, queues (0x12,1,slot,0) and stores peer jam; ev_b86e5b9c2b747cc5d44bca6756cbca57f7197f06efec89e716cc9599bde67286 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `tier0_4015_life_value_reaches_the_member_word_and_queue` | 4015 selector 0 reads u16 life, queues event and stores peer life; ev_b86e5b9c2b747cc5d44bca6756cbca57f7197f06efec89e716cc9599bde67286 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `tier0_11_byte_4015_unhandled_selector_posts_no_helper_event` | selectors outside 0/1 skip setters and post no event; ev_b86e5b9c2b747cc5d44bca6756cbca57f7197f06efec89e716cc9599bde67286 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `tier0_rank_loop_ignores_an_out_of_range_member_id` | place byte 8 matches no member slot; ev_b86e5b9c2b747cc5d44bca6756cbca57f7197f06efec89e716cc9599bde67286 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `tier0_rank_loop_delivers_each_known_member_at_its_place` | each known member id gets its place index and notify arg; ev_b86e5b9c2b747cc5d44bca6756cbca57f7197f06efec89e716cc9599bde67286 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `rank_exchange_seats_the_place_byte_in_each_member_slot` | rank row mirrors each member's zero-based place and leaves unknown slots alone; ev_b86e5b9c2b747cc5d44bca6756cbca57f7197f06efec89e716cc9599bde67286 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `equipped_wire_words_stage_the_chart_load_band_mode` | 4024 merge and 0x56f900 type-3 scan latch note band 1 with gate word; high-nibble clears it; ev_b4b907b6c70a1906cdf08c472c552e31bc4db23db4ee310017f949dc5ec51fe6, ev_1ecf4bf926caa833f598a5af0e5ebc0421681b5eaad4c9318297aa19e1fb2515 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `status_badge_press_toggles_the_status_plate_and_inventory_body` | status badge press toggles panel Status/Inventory and face pixels with no send; ev_2b4c079acb16f7951c5cb89a342d7b2caa3ce33bfce6c8b9c8ad0a3ef16f473b | OPEN DEVIATION | Comment states OPEN + next evidence step: pin the badge flag writer statically or a qualified capture. |
| `successful_5037_growth_resizes_the_staged_bag_and_records_capacity` | 5037 success resizes the staged bag and records capacity after; ev_313f6adcd30e9a39a81d26a95bf64b3c964dc79b84109ee87eddaf03c493d15f | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `free_pass_answer_stages_the_wire_pass_word` | 5026 result 0 stages pass word/until; nonzero clears the staged lines; ev_b4b907b6c70a1906cdf08c472c552e31bc4db23db4ee310017f949dc5ec51fe6 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `avi_paints_staged_logo_without_a_splash_slot` | AVI paints only the bound staged logo; no second splash slot; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `side_screens_open_from_every_lobby` | Channel/Room/Waiting visit every side screen; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `side_visit_rejects_nested_sides` | a side already open rejects another side visit; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `side_back_key_returns_to_lobby` | menu Back closes the side and returns to the lobby; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `side_paints_loaded_art` | loaded side scene paints its figure ink while screen stays lobby; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `key_strike_gain_reads_the_payload_volume_step` | strike gain reads flags bits 4-7 volume step (default 16); 0x80 -> step 8 gives -1500 hundredths dB; ev_47936b6ee210bb63686548079ef75b2d49321a7f8e59029990e5610272e138a7 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `battle_room_expired_miss_sounds_through_the_strike_pump` | expired Miss sounds only in battle mode; normal mode stays silent; ev_1ecf4bf926caa833f598a5af0e5ebc0421681b5eaad4c9318297aa19e1fb2515 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `focus_loss_from_the_window_hook_silences_the_scene_bgm` | focus loss calls 0x551850(0) and clears scene BGM selection; ev_662e42c96871b9ce6ed80483d7293480a88a369c9c895d45c87d33910d5ed42b, ev_4476627852d6d23450c687636c84cc51b9f2562f8ea4a7c8f88ea12674d8787b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `side_visit_and_leave_recue_through_the_single_table` | side enter/leave re-cues shop 4, channel 9, room 3, lanking silence; ev_4476627852d6d23450c687636c84cc51b9f2562f8ea4a7c8f88ea12674d8787b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `music_shop_hand_session_sorts_pages_and_stages_the_cart` | offline music-shop hand session flips sort, pages, picks rows and stages cart with no wire; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `arena_stage_defaults_to_a_real_stage_before_any_room` | `FUN_00495110` stores 1 to `DAT_007789dc` at `0x495141` (`ev_82efec472118eb6b67ba0b4d5313a900066e27e9fe186d40eaf47e42bad052ea`, callers `ev_2c1f83eb8e60e34a28a2b055ef58804608dda4016881f0bd5aca3469fecd01a0`); room entry `FUN_004aac80` zero fill / picker (`ev_bffc8d2a47856479ba71292661a38bbce248f7ca3405a0ba4ccc8ae22be30680`); `FUN_004e7850` stage use | CONFIRMED | FIXED EVIDENCE: startup/reset stores stage 1; room entry only replaces zero via `FUN_004bb2c0` (`1..control_count` or 4 for songs 654/655) and stores at `0x4aacea`; resolver uses low word when flagged. Test pins `DEFAULT_ARENA_STAGE == 1` before any room. |
| `joined_room_arena_sets_the_backdrop_stage` | joined room arena 7/36 become the backdrop stage; ev_b4b907b6c70a1906cdf08c472c552e31bc4db23db4ee310017f949dc5ec51fe6 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `zero_arena_keeps_the_current_stage` | zero arena word names no stage so the default stands; ev_b4b907b6c70a1906cdf08c472c552e31bc4db23db4ee310017f949dc5ec51fe6 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `arena_high_word_seeds_the_low_stage_word` | arena low word wins; flagged high word still names 1..36; zero/-1/37 name none; ev_b4b907b6c70a1906cdf08c472c552e31bc4db23db4ee310017f949dc5ec51fe6 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `screen_name_tracks_the_flow` | screen_name walks avi->channel->room; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `state_hash_moves_with_state_and_copies_it` | state hash moves with screen/draft and matches a twin walk; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `channel_chat_starts_empty` | new game channel chat panel starts empty; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `pushing_a_channel_user_message_stages_one_row` | user message stages sender/text as non-admin/non-whisper row; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `pushing_a_channel_admin_message_marks_the_row` | admin message stages an admin row; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `pushing_a_channel_whisper_formats_the_wire_row` | `FUN_0055c280` (`ev_082c5e90dd44aafd998122cad8f3b040cf35e05494654c1600f1673d12486404`) | CONFIRMED | FIXED CODE/TEST: 2019 row flags `whisper` and renders `[%12s] >> %s` from wire sender/content; recipient removed. |
| `pushing_a_channel_announcement_stages_a_bare_admin_row` | announcement stages an admin row with bare text; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `pushing_a_channel_rank_notification_paints_the_board_sentence` | rank notification stages admin row and formats board text; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `channel_rank_notification_resolves_the_catalog_title` | rank notification resolves catalog title for the song; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `refreshing_channels_clears_notice_rows` | set_channels clears staged notice rows; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `channel_notices_share_the_one_hundred_row_bound` | notice history keeps the newest 100 rows, the exe `FUN_00510730` chat ring (100-slot rings at `rows % 100`; ev_8b8c1ae7eaa400374b02f775e67944947c3b797a568c26dfcf3c835645431c9f); seam: shell history bound | WRONG CODE | FIXED CODE: renamed from `..._fifty_row_bound`; production bound corrected 50 -> 100 with the exe ring static, same shared lobby-chat ring as Room. |
| `refreshing_channels_clears_the_channel_history` | set_channels clears user history rows; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `channel_history_bounds_to_one_hundred_rows` | user history keeps the newest 100 rows, the exe `FUN_00510730` chat ring (100-slot rings at `rows % 100`; ev_8b8c1ae7eaa400374b02f775e67944947c3b797a568c26dfcf3c835645431c9f); seam: shell history bound | WRONG CODE | FIXED CODE: renamed from `..._fifty_rows`; production bound corrected 50 -> 100 with the exe ring static. |
| `chat_send_builds_a_3011_body_from_the_input_line` | waiting chat send builds raw 3011 body and clears draft; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `take_chat_message_builds_and_clears_in_one_step` | take_chat_message builds 3011 body and clears input; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `channel_send_builds_a_2012_body_from_the_input_line` | channel chat send builds raw 2012 body and clears draft; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `take_channel_message_builds_and_clears_in_one_step` | take_channel_message builds 2012 body and clears input; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `channel_whisper_needs_both_draft_and_recipient` | whisper builder needs draft and nonempty recipient; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `take_channel_whisper_builds_and_clears_in_one_step` | take_channel_whisper builds and clears the draft in one step; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `take_channel_whisper_remembers_the_peer_for_reply` | taking a whisper remembers the peer for reply; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `channel_whisper_draft_parses_name_and_text` | /w host psst parses to Whisper host/psst; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `channel_whisper_draft_collapses_extra_gaps` | /w with extra spaces collapses gaps; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `whisper_draft_without_text_falls_back_to_plain_chat` | /w without text falls back to plain chat; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `reply_targets_the_last_whisper_sender` | /r targets the last whisper sender; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `reply_without_a_peer_falls_back_to_plain_chat` | /r without a peer falls back to plain chat; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `reply_without_text_falls_back_to_plain_chat` | /r without text falls back to plain chat; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `help_commands_parse_without_sending` | /h and /help parse as Help; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `unknown_slash_command_falls_back_to_plain_chat` | unknown slash command stays Chat text; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `empty_draft_parses_to_empty` | empty draft parses to Empty; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `take_channel_slash_consumes_a_whisper_and_remembers_the_peer` | taking /w clears input and remembers the recipient; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `take_chat_slash_consumes_help_without_a_peer` | taking /help clears chat input and leaves no peer; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `chat_whisper_needs_both_draft_and_recipient` | waiting whisper builder needs draft and recipient; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `take_chat_whisper_builds_and_clears_in_one_step` | take_chat_whisper builds, clears and remembers peer; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `channel_confirm_with_a_whisper_draft_consumes_without_advancing` | Enter with /w draft consumes it without leaving Channel; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `typing_appends_to_the_channel_draft_only_while_there` | text goes to channel draft in Channel and chat draft in Waiting; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `channel_backspace_erases_one_character_only_while_there` | backspace erases one channel char in Channel and is inert in Waiting; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `refreshing_channels_clears_the_channel_draft` | set_channels clears the channel draft; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `tutorial_page_count_pins_exe_loop_bound` | setup writes 13 page deadlines; page 13 is the last and 14 is none; ev_992a0d558f3475644791aef3ae0bf355638d6787f94262396902b72ff5a3f6ce | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `tutorial_ojm_advances_at_the_pinned_page_deadline` | page 2 selects only after deadline+strict 1000 ms hold and cues record 2; ev_992a0d558f3475644791aef3ae0bf355638d6787f94262396902b72ff5a3f6ce | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `tutorial_chart_advances_on_visit_wall_time_when_song_samples_are_parked` | parked song samples still let the visit wall clock cross the page hold; ev_992a0d558f3475644791aef3ae0bf355638d6787f94262396902b72ff5a3f6ce | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `firststep_click_from_boot_staged_room_sets_the_pinned_tutorial_globals` | FIRSTSTEP 0x13200032 runs 0x495110 and installs tutorial chart globals; ev_992a0d558f3475644791aef3ae0bf355638d6787f94262396902b72ff5a3f6ce | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `firststep_tutorial_painter_shows_the_first_pinned_guide_frame` | tutorial painter shows Guide_Text record 0 frame; ev_992a0d558f3475644791aef3ae0bf355638d6787f94262396902b72ff5a3f6ce, ev_4476627852d6d23450c687636c84cc51b9f2562f8ea4a7c8f88ea12674d8787b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `tutorial_deadline_pages_select_lesson_records_and_coach_advances_per_exe_tick` | page 2 selects Guide_Text record1 after hold; coach shows floor(ms/66)%12; ev_992a0d558f3475644791aef3ae0bf355638d6787f94262396902b72ff5a3f6ce | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `tutorial_guide_text_follows_chart_pages_not_wall_clock_or_keys` | chart page advances guide text; lane key does not change page; ev_992a0d558f3475644791aef3ae0bf355638d6787f94262396902b72ff5a3f6ce | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `firststep_tutorial_key_press_lights_its_cap_and_left_highway_glow` | one lane key lights its cap and left glow with zero tallies; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | OPEN DEVIATION | Comment states OPEN + next evidence step: static the tutorial key-press handler and frame swap. |
| `only_the_pinned_firststep_dispatch_can_enter_the_tutorial` | only FIRSTSTEP 0x13200032 enters Tutorial; dead Planet 0x19201006 is disabled; ev_992a0d558f3475644791aef3ae0bf355638d6787f94262396902b72ff5a3f6ce, ev_1f90400ce7f174dd84088f488e8fabd32fb4a1633ddbb018117a84257ee208a6 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `room_row_bands_still_answer_beside_the_control_table` | legacy Room row band y150..158 selects row 0 beside the control table; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `typing_on_the_room_scene_fills_the_room_chat_draft` | text on Room fills the Room lobby draft only; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `a_2018_answer_stages_the_delivery_verdict` | 2018 delivered answer stages delivery row; refusal stages no row; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `payment2_jamcard_press_opens_the_native_surface_behind_its_control` | Payment2 Jamcard/Coupon controls open the native pages with jamcard URL; other codes open none; ev_4476627852d6d23450c687636c84cc51b9f2562f8ea4a7c8f88ea12674d8787b | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |
| `native_qa_page_open_inks_a_labeled_stand_in_and_hides_on_the_app_message` | 0x14 page opens a labeled QA stand-in and hide removes its ink; ev_4476627852d6d23450c687636c84cc51b9f2562f8ea4a7c8f88ea12674d8787b | OPEN DEVIATION | Comment states OPEN + next evidence step: capture the real QA page body and replace the stand-in. |
| `uhp_caption_host_arm_stages_the_exact_caption_and_completion_word` | UHP host stages the exact caption and completion word; ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8 | CONFIRMED | Doc comment added above #[test] with fresh EV + seam/chain. |

## OPEN

No OPEN row claims exe parity. Next evidence steps:

- `f8_scene_id_lookup_uses_only_pinned_scene_ids` (`crates/o2jam-shell/src/options.rs`): trace the state factory id for the waiting scene.
- `splash_boots_into_the_bare_planet_board` (`crates/o2jam-shell/src/screen.rs`): capture the launcher preselection path and reconcile the boot phase.
- `sound_slider_step_repaints_the_real_bar_fill_without_moving_the_record` (`crates/o2jam-shell/tests/real_art.rs`): rendered diff against the 7.55 options frame for the real bar cap (#916).
- `staged_fields_keep_the_bind_time_bar_and_count_grid` (`crates/o2jam-shell/src/playing.rs`): trace the State_Playing.bnd control paint arms for #843 (#916).
- `resize_clears_the_pending_double_click_press` (`crates/o2jam-shell/src/window.rs`): capture two presses spanning a Resized event in the 7.55 hub.
- `far_apart_press_pair_queues_no_double_click_notice` (`crates/o2jam-shell/src/window.rs`): pin GetDoubleClickTime/SM_CXDOUBLECLK at the hub or capture it.
- `slow_press_pair_queues_no_double_click_notice` (`crates/o2jam-shell/src/window.rs`): pin GetDoubleClickTime at the hub or capture it.
- `featured_card_figure_uses_the_full_body_sprite_at_the_exe_pose` (`crates/o2jam-shell/src/avatar.rs`): trace the exe featured-card pose/frame selector and capture.
- `cart_card_figure_uses_the_exe_cart_phase_and_relative_anchor` (`crates/o2jam-shell/src/avatar.rs`): trace the exe cart-card frame/phase selector.
- `stage_kit_arms_follow_the_variant_and_bare_ojt_formats` (`crates/o2jam-shell/src/avatar.rs`): wire the note_click_variant source into staging/PlaySkin.
- `empty_equipment_stages_the_pinned_default_naked_kit` (`crates/o2jam-shell/src/avatar.rs`): trace the exe equip-to-default composer statically.
- `face_only_wire_kit_stages_the_default_bare_arms` (`crates/o2jam-shell/src/avatar.rs`): trace the exe item-31 companion rule statically.
- `live_face_only_kit_stages_the_pinned_arm_sprite` (`crates/o2jam-shell/src/avatar.rs`): static equip composer + fresh crop check.
- `zero_anchor_body_paints_at_its_bound_rect_origin` (`crates/o2jam-shell/src/avatar.rs`): static the exe control view origin for zero-anchor bound bodies (#916).
- `scene_figures_paint_zero_anchor_body_at_its_bound_rect` (`crates/o2jam-shell/src/avatar.rs`): static the exe view origin for zero-anchor bound controls (#916).
- `bound_layers_paint_at_their_authored_positions` (`crates/o2jam-shell/src/avatar.rs`): static the exe view origin for zero-anchor bound controls (#916).
- `every_bound_body_paints_on_its_authored_position` (`crates/o2jam-shell/src/avatar.rs`): static zero-anchor view origin and re-run the 40+ entry proof (#916).
- `tt222_single_paint_blits_one_pose_per_hand_anchor` (`crates/o2jam-shell/src/avatar.rs`): trace the exe variant-per-anchor selection gate.
- `shop_stages_priced_children_at_the_exe_origin_but_shelf_art_raw` (`crates/o2jam-shell/src/staging/tests.rs`): trace the exe shop child origin / audit table static.
- `shop_row_pick_at_the_visible_button_hits_the_first_row` (`crates/o2jam-shell/src/staging/tests.rs`): trace the exe shop row hit geometry statically.
- `shop_priced_children_share_one_origin_without_double_moving_art` (`crates/o2jam-shell/src/staging/tests.rs`): trace exe shop child origin and hit rect statically.
- `live_shop_bnd_stages_the_audit_visible_row_and_price_origin` (`crates/o2jam-shell/src/staging/tests.rs`): static shop bind staging + stopped-state capture.
- `cash_charge_sheet_stages_the_b8_frame_client_and_close` (`crates/o2jam-shell/src/staging/tests.rs`): static Cash Charge mount origin + qualified capture.
- `cash_charge_close_press_hits_the_b8_sprite_anchor` (`crates/o2jam-shell/src/staging/tests.rs`): static close anchor and hit sweep capture.
- `billing_and_gift_web_sheets_stage_only_their_bound_chrome` (`crates/o2jam-shell/src/staging/tests.rs`): live web-sheet capture and page-body layout pin.
- `messenger_frame_states_stay_open_until_a_qualified_mount_pack` (`crates/o2jam-shell/src/staging/tests.rs`): qualified mount pack naming the frame states.
- `emblem_plate_clip_matches_the_sweep_bboxes` (`crates/o2jam-shell/src/screens/side.rs`): pin the exe plate hover rect/static paint source.
- `emblem_plate_clip_follows_the_staged_placement` (`crates/o2jam-shell/src/screens/side.rs`): pin the exe plate rect relative to the staged control.
- `planet_option_tabs_name_their_blocks_and_exits` (`crates/o2jam-shell/src/screens/side.rs`): static first-open tab selection or qualified capture.
- `room_dialog_forms_bound_text_at_caps` (`crates/o2jam-shell/src/screens/side.rs`): read the exe edit-control length limits.
- `status_badge_press_toggles_the_status_plate_and_inventory_body` (`crates/o2jam-shell/src/screens/game/mod.rs`): pin the badge flag writer statically or a qualified capture.
- `firststep_tutorial_key_press_lights_its_cap_and_left_highway_glow` (`crates/o2jam-shell/src/screens/game/mod.rs`): static the tutorial key-press handler and frame swap.
- `native_qa_page_open_inks_a_labeled_stand_in_and_hides_on_the_app_message` (`crates/o2jam-shell/src/screens/game/mod.rs`): capture the real QA page body and replace the stand-in.

Counts: CONFIRMED 338, WRONG TEST 4, WRONG CODE 2, OPEN DEVIATION 33; total 377.
