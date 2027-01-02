# Residual shell screens/paint test audit (part A)

Scope: the 196 residual `#[test]` guards in the assigned shell files
that no existing audit ledger named. Exact assigned list: 119 in
`screens/paint.rs`, 11 in `screens/paint/room.rs`, 5 in
`screens/paint/chat.rs`, 1 in `screens/paint/text_ink.rs`, 12 in
`screens/sheet_controls/gift_view.rs`, 5 in
`screens/sheet_controls/change_title.rs`, 4 in
`screens/sheet_controls/change_nickname.rs`, 4 in
`screens/sheet_controls/conference.rs`, 2 in
`screens/sheet_controls/question2.rs`, 1 in
`screens/sheet_controls/skill_info.rs`, 7 in
`screens/game/ui_effect.rs`, 5 in `screens/text_fit_tests.rs`, 7 in
`tests/game_tab_selection.rs`, 4 in `tests/paint_id_census.rs`, 3 in
`tests/install_root_probe.rs`, 2 in `tests/scene_pairs_inventory.rs`,
1 in `tests/reachability_audit.rs`, 1 in `tests/rig_boot_env.rs`, 2 in
`tests/synthetic_archive.rs`.

Oracle: `OTwo.exe` 7.55, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.

## Fresh REA reads this pass

| key | evidence id | covers |
|---|---|---|
| EV_GRADE | `ev_f41f2d2b90d2b8ce3274e9341fbba9520a449e29efc7e841f9298a6b5998a38c` | `FUN_0045b7e0`, `FUN_004c4dd0` (file `0xc4dd0`), `FUN_004c22c0`, `FUN_004c56a0` |
| EV_NICK | `ev_faac94fb3cedffd4356314a8ef092457b1b8ae562eeab4b5e246a82d8e03c622` | `FUN_0045bd50` change-nickname action arms |
| EV_GAME | `ev_2f581ba4ac754afd7b0c8866210effb1cd2d8b814ef6bcce536000bc28b79af4` | `FUN_00439f40`, `FUN_0043a7c0`, `FUN_0043a630`, `FUN_0043ad20` game option controls |
| EV_OPT | `ev_3b9c75e0e984ec8f910643ff9bc61365b26e84d4a9419d0a1dc0396919b53812` | `FUN_004383d0`, `FUN_0043b2b0`, `FUN_0043b552` option sheet exits/slider |
| EV_CHAT | `ev_34586bea693362b073e86af7534ca6cf5ac42126321e684c2cf093e66861f47d` | `FUN_00514990`, `FUN_00514ce0`, `FUN_00517dd0`, `FUN_00517f00`, `FUN_0051a4f0` chat edit/IME |
| EV_JOIN | `ev_38cd70ac729d3aa4671a943fdd6ea527b9824947ef7a46892a6c90a942dfb64d` | `FUN_00475260` channel row join slot `9` |
| EV_LAMP | `ev_ab5030f146bb0877c9080271d5c2e74e26b0c2f16d4976962e104eca4547c359` | `FUN_004c0690` waiting messenger-lamp controls `0x1650006b/6c` |
| EV_ROOMLAMP | `ev_ee1f4de856b1a188999bb2fda43d727a6105b0402fa94de780d2491d6b5936a4`, `ev_958129783a5541965b7ef76656f64053ed48f76f11c0063aed82c3729e98ef0c` | Room messenger-lamp dispatcher `FUN_00495c10` (VA `0x495c10`, file `0x95c10`), `FUN_0042f4f0`, `FUN_0042f400(0,0x320,0,0)`, `FUN_0048fd20` case `0x13200048` |
| EV_NAME_TRIM | `ev_b208ee25b5a92d1ed0342f64c1bf58c45a62776b243fb93875b4fb773046061f` (EV_RESULT), `ev_8ec14800b6f2167f9ff99a25f6e89ebf77f1dbfb21784e85c8a56053ba502710`, `ev_0cefec5dc88a42d956cdadd52635afceda1aab60e0ff8e26904432cc959c3942b`, `ev_678b3cad63172cc8084a6e74a19c3414aac76dbbe444f62c409f1f7639ecc174` | `FUN_004c3b40` nickname trim, width measure `FUN_0048c970`, `CMP EAX,0x64` at `0x4c3cc7`/`0x4c3e5c` + JLE |
| EV_OM_MISS | `ev_7e6fbdadd7362be903601ede9bdcea430f39815054b26735e22be26f96bc4801`, `ev_6b6312975fd5ef9f06ad156623d20fd87d3ae7cef46db5897cfc0282b18f9868` | `FUN_00525240` catalog-miss branch `0x526657`–`0x5266c2`, `CALL FUN_00526cb0` at `0x5266b9` pushing constant 1 |

## Previously recorded evidence cited in the guards

| key | evidence id | covers |
|---|---|---|
| EV_BASE | `ev_75f1cc7c1814bb1f48095882253c30238b7d00165142c6195a024b3fe0855837` | `FUN_0050f280` TEXT cell, room control staging/painters (`0x4f6a30`, `0x495a80`, `0x4925a0`, `0x50f520`), `0x50f280` |
| EV_RECT | `ev_73fc1d8ee3f97f34d335cd79974ef7f243b836ba52851c0f5ac572ee0f60cb8a` | `FUN_0042f040`/`FUN_0042f870`/`FUN_0042fff0` image frame set/clamp/hide |
| EV_DETAIL | `ev_a536825d3507b30b594b404e07fd2c61fb5cd8e6f3041e9bf76ce9cf7b11b091` | `FUN_005251b0` room detail enable gate |
| EV_ROOM | `ev_ad4bf11eee9293e93e81bf0f9c98cbedb7b6b3b34ec9044406c897a7df1dbe19` | `FUN_00491af0`, `FUN_00421610`, `FUN_0048c8c0` room panel/portrait/rect |
| EV_ROOMRANKFMT | `ev_5b289ba094d4eeccbfa7d79d8a4cfc64fb0c7eb5f65a2b899677c1217367f18d` | `%d등` format bytes VA `0x64815c` |
| EV_ROOMFILL1 | `ev_43d995b48f9e21adfdce3e76b2996dfa6dfecc6c3ecf1d863154d88a19bf0ba9` | room row fill state/byte reads |
| EV_ROOMFILL2 | `ev_a33078922753bd8197ccd87a089a16f9e42c48fc3af4a1182e5abddcb7967745` | room row fill lock frame `0x1350002c` |
| EV_STATE | `ev_a24e65fad78421f0cb20e4e7bfbff04e8089365c31490a0cc8dc822e55775186` | room row state byte `+4` frame |
| EV_KEYFRAME | `ev_ebf6853d0e74a26631be3d13fa91097b1d129b7269ed016cafeabe27f38e2e1f` | room key icon `+0x8d` 3/7 rule |
| EV_LEVEL | `ev_fc46fc6b5da1b7d57b584e369bcdac19fc9460b7a3b48d3584cb2044a39f893f` | `FUN_00526cb0` room OM level bands |
| EV_SONGLEVEL | `ev_6b6312975fd5ef9f06ad156623d20fd87d3ae7cef46db5897cfc0282b18f9868` | row fill catalog miss path |
| EV_RESULT | `ev_b208ee25b5a92d1ed0342f64c1bf58c45a62776b243fb93875b4fb773046061f` | result builders/painters `FUN_004c2390`, `004c3120`, `004c38a0`, `004c3b40`, `004c44c0`, `004c4630`, `004c49a0`, `004c4dd0` |
| EV_RANKFMT | `ev_133075857d3238c74755d5877b7f0947bf716daf2cf1829fc7dd722ab2074fba` | rank notice format VA `0x647f98` |
| EV_CHATFMT | `ev_5b295623eb4c0650a3b1ac18047658eb2ef06c24af6d45a0a0a3a9bdf279d933` | format `[%12s] %s` VA `0x64d8d4` |
| EV_WHISPER1 | `ev_a477ec30c191fb97c33b04594cc7a5b13c1bd6559eb20bd045d648e7bbf8a7a4` | 2019 whisper format `0x64d918` |
| EV_WHISPER2 | `ev_a64c2bf2b3dc043ec976c3656843e627c9f260d79bb958366f44a6305dd300e2` | `FUN_0055c280` receive handler |
| EV_DM | `ev_d2a869b8d760ec556b510a5fc0cfb1f76986d53077cc007b101bd990afeff255` | `FUN_0048f090`/`FUN_004b9dc0` user/admin ink |
| EV_ANNOUNCE | `ev_c983075190aa83ad275a9cfd1192f7f0665fd53831d6d6387e37894d24980bbe` | `FUN_0055c0a0` notice fan-out |
| EV_GIFT | `ev_fc65c16940c0ec9a80f64ed3541f476ea59da5fa67fac5db16364c31ef84866b` | `FUN_0045a430` gift chrome actions |
| EV_GIFT_CON | `ev_5e92f4ad6c4af8458f746116ad25584d5599ff9c4c150dc998e52b41ba2840d4` | `FUN_0045a0d0` gift constructor stride |
| EV_GIFT_DIG | `ev_2706b79fc8917d60e01c95e9c769f6597a3ddc451ff25765799ce4aa73cb1d0f` | `FUN_0045ad30` page digit writer |
| EV_GIFT_READ | `ev_97cf9f79bb526c400061e97f305d73c572a2c54b4fdfe7e5d8243a81131cf2fd` | `FUN_004953f0` viewed-message read-out |
| EV_GIFT_GO | `ev_5794f2e44f2959c2e1d28f884a3c4bd40aba2397f6a48be64c5c95777288492f` | GO arm `FUN_00478c50(4)` / `0x490950` |
| EV_TITLE | `ev_6994228c4b7ee0e0c51b113e6caf52202b77f538b70a8c1cea828339fbf10e0a` | `FUN_00459750` change-title arm |
| EV_CONF | `ev_18a5bda1f4f02a7d4871975b6af1128f79370b0e8149cee4c874ef93121666c9` | `FUN_0045f4e0` conference close arm |
| EV_CONF_WR | `ev_4dad00e8fcd13157d83ad227e2c1015ae016dad7e1e8be94da1c0eb34f1b63a6` | `FUN_0045f5d0` conference writer |
| EV_CONF_RECT | `ev_fbf02c89c3416455c36bd9ed434f9ddf9d04046685dd9c2791107d2d413301ba` | conference CLOSE x shift `0x32` |
| EV_Q2 | `ev_2fbf3f279e7ab61228db3fb9a7c2300176b8011b9bf1aa551e26d26631b8ce86` | `FUN_00434bd0` question2 and `FUN_0045b280` skill-info |
| EV_UI | `ev_de048ee24121e6981c9ed6aff2d88235f8af29ca70a5200d80c284c79282c52d` | `FUN_00551870` emitter slot bound |
| EV_UI_SHOP | `ev_b236b6fb27b6987b6621cf0a97a232115de11ddc0f7446331dec113f5f370044` | `FUN_00498bc0` shopmaster greeting |
| EV_UI_MUSIC | `ev_d16af81ddee5a2629e40cf70bcaae41432d971451b1cd39650f07819a7fb0b6d` | Waiting MUSELECT `FUN_004b2540`/`004b6620`/`004ac280` |
| EV_UI_EXIT | `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f` | MusicShop EXIT `FUN_004c7f70` |
| EV_UI_NPC | `ev_a9fb8aefefa70e2a45105090df82976fd44527a81a7029fd83d4f64e1a2bfd3e` | boot bank bases |
| EV_UI_NPC0 | `ev_82458183e7edcc8adbc30fbac48beab4093200016fbec6e62f45ad26b5f316fe` | `DAT_0067e018` initial 4 |
| EV_PAINT_ID | `ev_4a50fd5c290fc44b1623def21d3897e7d0a78680249392c15c36e344b6e35c62` | `FUN_004e21c0`/`FUN_0049f620` runtime ink |
| EV_TEXT | `ev_75f1cc7c1814bb1f48095882253c30238b7d00165142c6195a024b3fe0855837` | `FUN_0050f280` 6x12 Gulimche TEXT cell |

## `crates/o2jam-shell/src/screens/paint.rs` (119)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `one_cell_ink_height_does_not_follow_rect_height` | `FUN_0050f280` 6x12 cell (EV_TEXT); live chain in `text_fit_tests` | CONFIRMED | Doc added; seam over the fixed cell. |
| `premium_time_rows_ink_only_the_staged_song_ids` | staged Information rows; exe row geometry not pinned | OPEN DEVIATION | Doc labels capture/seam OPEN; next step read Information painter. |
| `splash_paints_logo_at_native_origin_without_stamp` | full-bleed `IDC_BACK_LOGO` (`docs/parity/avi.md`) | OPEN DEVIATION | Shell synthetic art seam; next step pin exe stamp/origin. |
| `unbound_placements_pin_origin_without_size` | `FUN_00548640` zero-rect miss, `FUN_0050a890` origin arm at (0,0), `FUN_0041df80` signed record-anchor add (`+0/+2`, stride `0x14`); `ev_92a2f75553732bcce6a4f6eec78059698e8293b30b6c975618817f5f180f905c`, `ev_07d29272ff8a0e315774366d7dde6fbe410f7396065a6e8660371562e9cbf371` | CONFIRMED | Test now paints a nonzero record anchor from the origin and checks it; no production change. |
| `lobby_titles_stay_readable_over_art` | shell scrim/title presentation | OPEN DEVIATION | No exe claim; next step pin empty-list board art. |
| `avi_scene_shows_logo_without_stamp` | full-bleed Avi logo (`docs/parity/avi.md`) | OPEN DEVIATION | Shell presentation; next step pin exe stamp ink. |
| `unlocked_room_row_hides_the_padlock_but_locked_room_row_shows_it` | row fill `0x1350002c` (EV_ROOMFILL1/2), frame setter (EV_RECT) | CONFIRMED | Doc pins byte `+0x85`, frame 0 hides. |
| `room_rows_anchor_to_staged_panels_in_two_columns` | room row fields capture-pinned (`docs/parity/room.md`) | OPEN DEVIATION | Count bbox rebased to the exe `(%d/%d)` text; clone offset still OPEN, next step template-clone read. |
| `room_rows_split_number_title_and_count_to_pinned_offsets` | rig `t2-room-stage.png`, `docs/parity/room.md`, `FUN_00525240` child 1 `(%d/%d)` (fresh `ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`) | OPEN DEVIATION | Count assertion now uses the exe `(U/C)` format; title first row still capture-pinned/OPEN, next step per-field crop. |
| `room_scene_layers_rows_over_art` | synthetic layering over staged art | OPEN DEVIATION | Next step read Room board paint order. |
| `room_game_mode_has_no_text_label` (was `room_mode_names_each_game_mode`) | `FUN_00525240` file `0x125240` writes no game-mode text; byte `+0x8e` only sets child 9 `IDC_IMAGE_SROOM_LEVEL` frame 1/0 (`ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`) | FIXED CODE | Removed the invented NORMAL/LIVE label; test asserts blank text on children 7/8 for every game mode. |
| `room_music_title_never_shows_the_song_id` (was `room_music_shows_song_id`) | `FUN_00525240` child 2 looks up the catalog first (mask `0xfffffff` at `0x525859`, compare `0x525990`, miss jump `0x525a7b` to `0x526657`): miss writes `[정보]등록하지 않은 곡입니다.` VA `0x64c618` at `0x52666a` before any high-nibble test; hit + high nibble writes `<< Random Room >>` VA `0x64c638` (`0x525b0f`/`0x525e68`/`0x526259`); plain hit prints title byte `+0x6c` (`0x52636c`/`0x52646f`), truncated on the common arm, empty stays empty; `ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`, `ev_81af92631dc5fbc79ba8ae58fbcbab1927c9574e95b8062c868336e0c1292bb5`, `ev_eecad45fd2962d85a41f98d8854e0b2904c48563f9d08b74d8fcc30ca0bf2056` | FIXED CODE | Replaced the `M{id}` label; the helper and the readout now look up the catalog first, treat `Some("")` as an empty hit, and keep the miss notice on a random-flag miss; live readout passes the staged catalog title and song word; guard `room_detail_readout_paints_the_catalog_hit_and_empty_hit`. |
| `room_difficulty_has_no_text_label` (was `room_difficulty_names_each_band`) | `FUN_00525240` writes no difficulty text; `+0x8c` indexes catalog level word `+0x14 + difficulty*2` for the child-8 `Room_Om.ojs` frame through `FUN_00526cb0`; child 3 cleared (`ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`, `ev_fc46fc6b5da1b7d57b584e369bcdac19fc9460b7a3b48d3584cb2044a39f893f`) | FIXED CODE | Removed the EX/NX/HX/RX label; test asserts child 3 blank across bands and the Om band mapper. |
| `room_key_mode_has_no_text_label` (was `room_key_names_each_key_mode`) | `FUN_00525240` child 7 `IDC_IMAGE_SROOM_MODE` is the `Room_Mode.ojs` key-mode icon: `+0x8d` 0 -> frame 1, 2 -> frame 2, else untouched; no text writer (`ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`) | FIXED CODE | Removed the 3KEY/5KEY/7KEY label map; test asserts blank text and the icon frame rule. |
| `room_speed_has_no_text_label` (was `room_speed_names_each_step`) | `FUN_00525240` child 6 `IDC_IMAGE_SROOM_SPEED` sets the `Room_Speed.ojs` frame only (`+0x8f` speed grid, `+0x8c` difficulty, `0x30` Ex extra, `0x25` high-nibble arm); no text writer (`ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`) | FIXED CODE | Removed the X0.5..SPD label map; test asserts the speed icon control stays text-free across codes. |
| `room_capacity_shows_seats_over_capacity` | `FUN_00525240` child 1 `sprintf("(%d/%d)", row[+0x91], row[+0x90])`, format VA `0x64c64c` xref `0x12552f`; `ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`, `ev_8025e3b3fe702aa6e27ce2c37ccac4bae63922badbb50d751f4efc0b2f764791`, `ev_81af92631dc5fbc79ba8ae58fbcbab1927c9574e95b8062c868336e0c1292bb5` | FIXED CODE | Root fix: parenthesised `(%d/%d)`; row/count bboxes and hash rebased. |
| `room_level_range_well_stays_blank` (was `room_level_shows_min_to_max_gate`) | `FUN_00525240` has no writer for child 10 `IDC_TEXT_SROOM_LEVEL_RANGE`; level bytes `+0x92`/`+0x93` only feed the join filter (`ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`) | FIXED CODE | Removed the invented `LV min-max` formatter; test asserts the well stays blank. |
| `room_lock_has_no_text_label` (was `room_lock_names_password_state`) | `FUN_00525240` child 11 `IDC_IMAGE_SROOM_PASSWORD` sets frame from `+0x85`; no LOCK/OPEN text or red ink (`ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`) | FIXED CODE | Removed the label map and lock ink; test asserts blank text; fallback painter drops the red line. |
| `room_detail_enable_table_pins_null_empty_title_and_the_one_hundred_word_floor` | `FUN_005251b0` VA `0x5251b0` (EV_DETAIL) | CONFIRMED | Live chain comment; title byte `+4` and word `+0x88 >= 0x64`. |
| `room_detail_entries_cover_every_panel_line` | `FUN_00525240` child 0/1/2 text writers and blank icon/range children; `ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7` | CONFIRMED | Expectations updated to exe: `(5/8)`, catalog-miss notice, and empty icon/level-range wells. |
| `room_details_anchor_to_bnd_rects` | `FUN_00491af0` + `.bnd` rects (EV_ROOM) | CONFIRMED | Doc added; synthetic staging seam. |
| `room_details_fall_back_under_list_without_staged_ids` | `FUN_00525240` writes no lock text (`ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`); fallback skips empty wells | FIXED CODE | Assertion inverted: fallback paints no red LOCK line; title/count still ink under the list. |
| `room_details_stay_empty_without_a_room` | empty-list negative; no static arm | OPEN DEVIATION | Next step pin exe empty-list paint. |
| `result_scene_keeps_small_frames_number_free` | `FUN_004c38a0`/`FUN_004c3b40` native canvas (EV_RESULT) | CONFIRMED | Doc pins native-800 anchors. |
| `result_loader_names_top_bottom_and_winlose` | `FUN_004c2390` load order (EV_RESULT) | CONFIRMED | Doc pins sprite order. |
| `battle_verdict_goes_to_rank_one_by_score` | exe `FUN_004c3120` reads state `+0x21d2` = record `+0x2166`, writer `FUN_005411a0` `0x54126f`/`0x541279`, commit `FUN_0055fbe0`; `ev_10a268ee…`, `ev_c21d101e…` | OPEN DEVIATION | Test guards the shell team-standing helper only; the helper no longer feeds the Result banner (verdict now reads the 4018 result byte). Next step: retire the helper or name a real UI consumer. |
| `battle_verdict_ranks_three_teams_to_other` | `FUN_004c3120` reads local 4018 result byte: 1 -> frame 1, 2 -> frame 2, else -> frame 3; no client team-total sort; `ev_1b404d58aaf6b81d43b1f0364b194ea1a1d1f4fcd5c03d1fa489d50b53c4a7fa` | CONFIRMED | Test rewritten to the exe result-byte `Other` -> frame 3 rule; removed the invented client-side ranking assertion. |
| `battle_verdict_stays_empty_without_winner_or_self` | exe has no unresolved verdict state | OPEN DEVIATION | Negative shell guard; next step #378 capture. |
| `cool_field_paints_at_its_pinned_anchor` | `FUN_004c38a0` x=151,y=125 (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `good_field_paints_at_its_pinned_anchor` | `FUN_004c38a0` x=240,y=125 (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `bad_field_paints_at_its_pinned_anchor` | `FUN_004c38a0` x=337,y=125 (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `miss_field_paints_at_its_pinned_anchor` | `FUN_004c38a0` x=426,y=125 (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `max_combo_field_paints_at_its_pinned_anchor` | `FUN_004c38a0` x=505,y=130 (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `jam_combo_field_paints_the_jam_level_chain` | `FUN_004c38a0` x=596,y=130 (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `total_score_field_paints_at_its_pinned_anchor` | `FUN_004c38a0` `%8d` at (605,533) (EV_RESULT) | CONFIRMED | Doc ties `DAT_0077cd2c`/`Score.points`. |
| `result_numbers_wait_for_the_native_canvas` | `FUN_004c38a0`/`FUN_004c3b40` native anchors (EV_RESULT) | CONFIRMED | Doc pins 800x600 gate. |
| `result_digit_fields_stay_unpainted_without_staged_values` | globals `0x77ee58/60`, `0x76fc66` writers OPEN | OPEN DEVIATION | Next step pin live value writers. |
| `life_readout_paints_pointnum_digits_through_the_pinned_cells` | `FUN_004c44c0` last x=460,y=77, pitch 24, kern 5 (EV_RESULT) | CONFIRMED | Doc pins PointNum cells. |
| `bottom_counter_paints_numfont_blue_digits_through_the_pinned_cells` | `FUN_004c4630` last x=176,y=536, pitch 24 (EV_RESULT) | CONFIRMED | Doc pins NumFont_Blue cells. |
| `result_digit_one_carries_the_pinned_five_pixel_kern` | `FUN_004c44c0`/`004c4630` digit 1 +5 (EV_RESULT) | CONFIRMED | Doc pins kern. |
| `result_digit_fields_ignore_unstaged_fonts` | `FUN_004c44c0`/`004c4630` staged body (EV_RESULT) | CONFIRMED | Doc added; missing-art seam. |
| `empty_rank_rows_leave_the_row_band_unpainted` | `FUN_004c3b40` needs row data (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `rank_column_paints_the_live_rank_byte` | `FUN_004c3b40` x=91 (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `name_column_paints_the_member_nickname` | `FUN_004c3b40` x=128,y=318+22r (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `judgements_column_paints_the_combined_counts` | `FUN_004c3b40` `%5d /%5d /%3d /%3d` (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `combos_column_paints_max_then_jam` | `FUN_004c3b40` `%4d /%4d` at x=416 (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `score_column_paints_the_live_points` | `FUN_004c3b40` `%8d` x=530 (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `bonus_column_paints_the_hold_bonus` | `FUN_004c3b40` `+ %d` x=626 (EV_RESULT) | CONFIRMED | Live-chain doc added. |
| `speed_column_paints_the_shared_speed_label` | `FUN_004c3b40` speed x=685; table strings `X 0.5`..`X R` at VA `0x64a468` (`ev_24a2e51e509b9e995c3f4e2beb5f38d6420671fe4bfc36902a6618cf2d6c78df`, EV_RESULT) | CONFIRMED | Assertion corrected to the exe `X 2` row (space after X); live-chain doc kept. |
| `long_nicknames_truncate_past_one_hundred_chars` -> `long_nicknames_trim_to_the_101_pixel_threshold` | `FUN_004c3b40` trims while width > `0x64` (100 px) via `FUN_0048c970` (EV_NAME_TRIM) | FIXED CODE | Root fix: trim by pixel width (> 100 px), not 100 chars; test rewritten; wrong EV_RECT citation replaced by EV_NAME_TRIM. |
| `peer_rows_paint_names_without_invented_numbers` | record-less peer row is shell-only | OPEN DEVIATION | Next step 4018 per-member record capture. |
| `rank_rows_stack_at_the_22px_pitch` | `FUN_004c3b40` y=`0x140+0x16r` (EV_RESULT) | CONFIRMED | Doc added. |
| `rank_rows_wait_for_the_native_canvas` | `FUN_004c3b40` native 800x600 (EV_RESULT) | CONFIRMED | Doc added. |
| `rank_rows_cap_at_eight_seats` | `FUN_004c3120` eight member slots (EV_RESULT) | CONFIRMED | Doc added. |
| `backdrop_keeps_top_and_bottom_panels` | `FUN_004c2390` top/bottom/winlose (EV_RESULT) | CONFIRMED | Doc added. |
| `winlose_frames_follow_the_pinned_rule` | `FUN_004c3120` frame table (EV_RESULT) | CONFIRMED | Doc pins solo 4, battle 1/2/3, observer 0. |
| `winlose_frame_for_follows_the_exe_mode_role_player_table` | `FUN_004c3120` mode/role/player table (EV_RESULT) | CONFIRMED | Existing evidence pin kept. |
| `result_fallback_rects_equal_the_state_result_bind_rects` | `State_Result.bnd` rects 5/6 (`docs/cresult-anchors.md`) | CONFIRMED | Seam fallback rect pin. |
| `winner_image_never_joins_the_result_frame_bodies` | `FUN_004c2390` load set (EV_RESULT) | CONFIRMED | Doc added. |
| `solo_result_paints_the_fourth_banner_image` | `FUN_0042f870` frame n -> image n-1 (EV_RECT) | CONFIRMED | Doc added. |
| `battle_win_paints_the_first_banner_image` | frame 1 -> image 0 (EV_RECT) | CONFIRMED | Doc added. |
| `battle_lose_paints_the_second_banner_image` | frame 2 -> image 1 (EV_RECT) | CONFIRMED | Doc added. |
| `battle_other_paints_the_third_banner_image` | frame 3 -> image 2 (EV_RECT) | CONFIRMED | Doc added. |
| `unresolved_battle_paints_no_banner` | `FUN_004c3120`: other mode/role sets no WinLose frame (no banner); a present frame with result byte 0 still draws frame 3; `ev_1b404d58aaf6b81d43b1f0364b194ea1a1d1f4fcd5c03d1fa489d50b53c4a7fa` | CONFIRMED | Test now pins the no-frame arms and the 0 -> frame 3 arm alongside the no-banner paint. |
| `grade_thresholds_climb_the_pinned_table` | `FUN_004c4dd0` thresholds, score 100 over max (EV_GRADE) | CONFIRMED | Doc added; fresh chooser read. |
| `grade_promotes_combo_top_and_max_score` | `FUN_004c4dd0` promotion/life frame 1 (EV_GRADE) | CONFIRMED | Doc added; assertions match fresh read. |
| `live_plate_climbs_one_frame_per_band` | `FUN_004c56a0` frame from `FUN_004c4dd0` (EV_GRADE) | CONFIRMED | Doc added; clamp 8 pinned. |
| `live_plate_promotes_combo_top_and_max_score` | `FUN_004c4dd0` combo promotion (EV_GRADE) | CONFIRMED | Doc added. |
| `live_plate_reference_wraps_below_26_and_keeps_26_base` | `FUN_004c22c0` unsigned `note_count - 0x1a` (EV_GRADE) | CONFIRMED | Doc added; loop math verified. |
| `live_plate_paints_its_frame_at_the_pinned_anchor` | `FUN_004c56a0` control `0x17500007` at (395,531) (EV_RESULT) | CONFIRMED | Doc added. |
| `grade_plate_paints_the_selected_frame_at_its_pinned_anchor` | `FUN_004c56a0` frame 3 -> image 2 (EV_RESULT) | CONFIRMED | Doc added. |
| `sub_threshold_grades_keep_the_plate_off` | grade none/0 paints no plate frame (EV_RESULT) | CONFIRMED | Doc added. |
| `portrait_slots_use_the_pinned_mode_tables` | `FUN_004c2390` tables 0xf/0x10 (EV_RESULT) | CONFIRMED | Body already asserted both tables and is red-capable; doc comment added. |
| `portrait_slots_carry_the_builder_fixed_fields` | `FUN_00421610(word,22)` sets +0x15e=56,+0x160=0.22f (EV_ROOM) | FIXED CODE | Root fix: 0.22 stored as f32, not f64; removed the bogus empty loop from this test; asserts 8 slots per table and constant bits. |
| `seat_byte_picks_the_slot_one_based` | `FUN_004c3b40` indexes slots 1-based (EV_RESULT) | CONFIRMED | Doc added. |
| `seat_byte_zero_skips_the_row_as_the_battle_bucket` | `FUN_004c49a0` skips byte 0 (EV_RESULT) | CONFIRMED | Doc added. |
| `seat_byte_above_eight_resolves_nothing` | exe index unguarded; shell refuses | OPEN DEVIATION | Next step live capture only if observed. |
| `portrait_chip_resolution_paints_nothing_visible_yet` | draw path from `+0x15c` not settled | OPEN DEVIATION | Next step read vtable draw or capture populated row. |
| `frame_bodies_never_stack_through_the_backdrop` | frame n -> image n-1, frame 0 hides (EV_RECT) | CONFIRMED | Doc added. |
| `result_scene_paints_staged_art_without_the_invented_verdict` | `FUN_004c3120` selects WinLose frames only, no verdict caption painter (`ev_1b404d58aaf6b81d43b1f0364b194ea1a1d1f4fcd5c03d1fa489d50b53c4a7fa`); `docs/gdi-text.md` result painters are numbers/names | CONFIRMED | Test keeps staged art painting and pins no amber verdict ink; added the verdict frame assertion. |
| `room_number_clones_paint_their_digit_frames_in_place` | clone offset capture-OPEN (`docs/parity/room.md`) | OPEN DEVIATION | Next step pin row clone offset. |
| `room_number_clones_add_their_record_anchor` | same clone offset OPEN | OPEN DEVIATION | Next step pin row clone offset. |
| `room_scene_paints_number_digits_at_the_cloned_places` | same clone offset OPEN | OPEN DEVIATION | Next step pin row template clone. |
| `icon_frame_layers_clamp_like_the_exe_setter` | `FUN_0042f870` clamp + `FUN_0042f040` frame 0 hides (EV_RECT) | FIXED CODE | Root fix: `icon_frame_layer(0, _)` returns `None`; test updated. |
| `room_state_icon_frame_tracks_the_state_byte` | row fill byte `+4` (EV_STATE) | CONFIRMED | Doc added. |
| `room_key_icon_frames_follow_the_3_and_7_key_rule` | row fill byte `+0x8d` (EV_KEYFRAME) | CONFIRMED | Doc added. |
| `room_om_icon_bands_follow_the_level_mapper` | `FUN_00526cb0` bands (EV_LEVEL) | CONFIRMED | Doc added. |
| `room_om_icon_shows_the_no_song_frame_below_the_music_floor` -> `room_om_icon_shows_frame_one_on_a_catalog_miss` | catalog miss `0x526657`–`0x5266c2` calls `FUN_00526cb0(1)` at `0x5266b9` (EV_OM_MISS, EV_LEVEL) | FIXED CODE | Root fix: `room_om_icon_frame` returns `Some(1)` for every `level: None` (not only below floor); test renamed/updated; `room_icons_skip_untouched_frames_and_missing_art` expectation updated. |
| `room_icons_paint_their_frames_at_the_rect_origins` | row fill frame + clone rect (EV_ROOM) | CONFIRMED | Doc added. |
| `room_icons_skip_untouched_frames_and_missing_art` | frame 0 hides (EV_RECT); catalog-miss frame 1 (EV_OM_MISS) | CONFIRMED | Doc added; om expectation updated from untouched to catalog-miss frame 1. |
| `room_scene_layers_icons_under_the_detail_ink` | `FUN_00491af0` panel paint chain (EV_ROOM) | CONFIRMED | Doc added; synthetic layering seam. |
| `entry_less_mounted_art_paints_at_its_authored_anchor_not_the_canvas` | `FUN_0050a890` origin arm (0,0) + `FUN_0041df80` record anchor add; never reads `.bnd` rect or stretches; `ev_07d29272ff8a0e315774366d7dde6fbe410f7396065a6e8660371562e9cbf371`, `ev_92a2f75553732bcce6a4f6eec78059698e8293b30b6c975618817f5f180f905c` | CONFIRMED | Doc updated; test pins 1:1 at the authored anchor with no canvas stretch. |
| `window_cursor_uses_the_staged_sprite_after_first_use` | `FUN_00432090` file `0x32090` loads `Window_Cursor.ojs` once into `+0x20` (`0x6448e0`, xref `0x320d1`); `ev_07d29272ff8a0e315774366d7dde6fbe410f7396065a6e8660371562e9cbf371`, `ev_b040e991ad35b066a04e10f3516ea72d5f68120838279743e4c84ada4f1295f5` | OPEN DEVIATION | Source pinned; amber stand-in is shell presentation only. Next step: ADR headless pointer or draw the Windows handle arm (#916). |
| `window_cursor_without_a_decoded_sprite_keeps_the_stand_in` | source pinned `FUN_00432090` loads `Window_Cursor.ojs` once; no exe amber stand-in (`ev_07d29272ff8a0e315774366d7dde6fbe410f7396065a6e8660371562e9cbf371`, `ev_b040e991ad35b066a04e10f3516ea72d5f68120838279743e4c84ada4f1295f5`) | OPEN DEVIATION | Headless stand-in is shell-only. Next step: ADR the headless pointer presentation or draw the Windows pointer arm (#916). |
| `room_user_panel_paints_character_values_into_staged_wells` | `FUN_00491af0` writes panels; `Lv.%d:%s` (EV_ROOM) | FIXED CODE | Root fix: nickname caption `Lv.%d:%s`; test updated. |
| `room_user_panel_without_a_character_paints_only_the_placeholders` | exe always writes session globals; no no-character state | OPEN DEVIATION | Next step pin live 2001 character source. |
| `room_user_panel_inks_the_next_up_well_from_the_exe_threshold` | `FUN_00491af0` `table[level]` / `?? Next EXP ??` (EV_ROOM) | CONFIRMED | Live-chain doc added. |
| `room_user_panel_leaves_the_desc_well_empty_without_a_web_source` | `FUN_00491af0` writes DESC from type words; shell null-source guard | OPEN DEVIATION | Next step pin exe null web description arm. |
| `room_user_panel_paints_the_worn_figure_at_the_exe_stored_origin` | `FUN_0048c8c0` origin rect minus (0x5a,0x3c), paint +1 x (EV_ROOM) | CONFIRMED | Doc pins stored origin. |
| `room_user_panel_centers_the_stacked_worn_figure_in_its_slot` | same stored origin, archive-backed (EV_ROOM) | CONFIRMED | Doc added. |
| `room_user_panel_paints_default_body_for_the_face_only_row` | default body capture-pinned #243/#336 (`docs/equip.md`) | OPEN DEVIATION | Next step pin exe default-body selection. |
| `channel_chat_row_text_brackets_like_the_waiting_box` | format `[%12s] %s` VA `0x64d8d4` (EV_CHATFMT) | CONFIRMED | Doc added; seam formatter. |
| `channel_whisper_row_names_both_ends` -> `channel_whisper_row_uses_the_2019_arrow_format` | `FUN_0055c280` format `[%12s] >> %s` VA `0x64d918` (EV_WHISPER1/2) | FIXED CODE | Root fix: whisper format `[sender] >> text`; test rewritten. |
| `channel_chat_shows_only_the_newest_rows` | visible count 6/direction shell layout | OPEN DEVIATION | Next step pin channel list count/direction. |
| `channel_chat_without_rows_paints_nothing` | empty-history negative shell guard | OPEN DEVIATION | Next step exe control-walk empty-list pin. |
| `channel_chat_paints_user_rows_in_the_exe_gray` | `FUN_0048f090`/`004b9dc0` `0xdedede` (EV_DM) | CONFIRMED | Doc added. |
| `channel_chat_paints_admin_rows_in_the_exe_amber` | same `0x71e6` (EV_DM) | CONFIRMED | Doc added. |
| `announcement_row_paints_bare_text_in_admin_amber` | `FUN_0055c0a0` 2016 notice -> `0x7de` admin rows (EV_ANNOUNCE/EV_DM) | CONFIRMED | Doc added. |
| `rank_row_paints_the_notice_board_sentence_bare` | `FUN_0055b4d0` 2029; trailing-space format VA `0x647f98` (EV_RANKFMT) | CONFIRMED | Doc pins trailing space. |
| `rank_notice_board_names_nickname_song_and_rank_in_exe_order` | VA `0x647f98` field order and trailing space (EV_RANKFMT) | FIXED CODE | Root fix: append trailing space; test updated. |
| `rank_notice_board_brackets_song_and_rank_with_exe_separators` | same format brackets/particles (EV_RANKFMT) | FIXED CODE | Same root trailing-space fix; test asserts correct text. |
| `result_screen_generation_pins_verdict_grade_readouts_rows_and_painted_pixels` | `FUN_004c3120`/`004c3b40`/`004c38a0` (EV_RESULT) | FIXED CODE | Hash rebased to `0xA214_CC24_2E9F_0AA1` after result fixes. |
| `room_screen_generation_pins_rows_details_icons_and_painted_pixels` | `FUN_00491af0`/`00525240`/`0042f870` (EV_ROOM/EV_RECT, EV_OM_MISS, fresh `ev_762435ab91bf7e9d18a8e980231ba742af0ca0c3d8c9bd7c29aec2c0dd90d2b7`) | FIXED CODE | Hash rebased to `16_847_862_615_119_509_792` after lookup-first catalog title/miss order and empty-hit handling. |
| `chat_boxes_pin_rows_ink_geometry_and_painted_pixels` | formats/inks pinned above (EV_CHATFMT/EV_DM) | FIXED CODE | Hash rebased to `0x596E_D2A4_603C_2BF7` after chat fixes. |
| `zero_anchor_children_paint_at_their_bnd_rects` | frame setter/hide (EV_RECT) | CONFIRMED | Doc added; synthetic placement seam. |
| `dialog_default_choice_paints_one_record_per_control_body` | one frame per image control (EV_RECT) | CONFIRMED | Doc added. |
| `dialog_rest_leaves_baked_button_plates_visible` | 7.55 rest frames capture-pinned; suppression OPEN | OPEN DEVIATION | Next step stopped-state draw-word read. |
| `dialog_rest_stages_controls_without_a_baked_plate` | capture-pinned baked plate list OPEN | OPEN DEVIATION | Next step stopped-state draw-word read for unlisted controls. |
| `message_button_hover_and_press_records_repaint_over_the_baked_plate` | record selection image frame rule (EV_RECT) | CONFIRMED | Doc added; synthetic repaint seam. |

## `crates/o2jam-shell/src/screens/paint/room.rs` (11)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `room_panel_count_is_six` | `FUN_0048fd20` ids `0x1301201b..20` (`ev_8d36997d…`) | CONFIRMED | Comment converted to doc with evidence. |
| `room_rank_caption_uses_the_exe_window_and_suffix` | `FUN_00491af0` 1..=300000, `%d등` VA `0x64815c`, `" 순위권외"` VA `0x648150` (EV_ROOM, EV_ROOMRANKFMT) | FIXED CODE | Root fix: `%d등` suffix, 11-byte window `(11 - len - 2)` spaces; test updated. |
| `room_desc_caption_uses_the_exe_type_branches` | `FUN_00491af0` type branches; literals VA `0x648008..0x648108` (`ev_751e130a…`, `ev_dec446b7…`) | FIXED CODE | Root fix: restored missing ``모든 스킬반지`` in two strings; test updated. |
| `room_next_up_prints_the_exe_level_threshold_not_the_experience` | `FUN_00491af0` table file `0x24776c`, format VA `0x648140` (`ev_53156d98…`, EV_ROOM) | CONFIRMED | Doc already had live chain and evidence. |
| `room_notice_em_matches_the_pinned_frame_head` | notice bytes VA `0x648490` (`ev_a24725ce…`) capture-pinned; 105 px ink run | OPEN DEVIATION | Captured head/length only; next step pin exe web-text renderer/metrics. |
| `inactive_room_chrome_rests_on_the_bound_sheet` | `FUN_004f6a30` 0x6000 arm; rest rects capture-pinned | OPEN DEVIATION | Next step stopped-state draw-word read of inactive controls. |
| `tier0_room_cell_stages_the_stored_value_and_advances_the_cursor` | `FUN_00495a80` copies stored value + frame; no exe cursor (EV_BASE) | CONFIRMED | Doc pins shell cursor seam. |
| `tier0_room_caption_modes_clear_or_default_two_controls` -> `tier0_room_grade_and_band_wells_ink_the_exe_placeholder` | `FUN_00491af0` writes `준비중..` to `0x13400040/45`, VA `0x648144` (EV_ROOM) | FIXED CODE | Root fix: always ink placeholder wells; test renamed/rewritten; old caption-mode helper removed. |
| `room_messenger_lamps_hide_at_rest_and_ink_only_on_an_alert` | `FUN_00495c10` stores flag `+0xb4`, loops `0x13500049`/`0x1350004a`, clears via `FUN_0042f4f0` on 0, sets `+0x15c=1` via `FUN_0042f400(0,0x320,0,0)` on nonzero; `FUN_0048fd20` case `0x13200048` calls `FUN_00495c10(0)` (EV_ROOMLAMP) | CONFIRMED | Doc cites `FUN_00495c10` and fresh EVs; assertions match. |
| `room_row_body_layer_pins_the_binder_frame_arms` | `FUN_004925a0`/`00495a80`/`0042f870` (EV_BASE, `ev_b941dbff…`) | CONFIRMED | Doc already pinned frame arms. |
| `room_panel_bodies_paint_the_binder_layers_on_the_live_painter` | same binder chain (EV_BASE) | CONFIRMED | Live-chain doc already present. |

## `crates/o2jam-shell/src/screens/paint/chat.rs` (5)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `tier0_edit_open_pins_bounds_metrics_and_mask_byte` | `FUN_00514990` bounds/clamp/lines/mask `0x2a` for flag `0x100` (EV_CHAT) | CONFIRMED | Fresh doc added; static seam verified. |
| `edit_caret_blink_phase_is_the_500ms_paint_clock` | `FUN_00514ce0` `(timeGetTime()/500)%2==0` (EV_CHAT) | CONFIRMED | Fresh doc added; phase matches. |
| `tier0_edit_rect_expands_by_four_and_disables_offscreen` | `FUN_00517dd0` min width/height `+4+cell`, disable negative/offscreen (EV_CHAT) | CONFIRMED | Fresh doc added. |
| `tier0_edit_line_count_uses_derived_or_fallback` | `FUN_00517f00` `(width-4)/cell_width`, negative/current gate (EV_CHAT) | CONFIRMED | Fresh doc added. |
| `tier0_ime_conversion_follows_the_mode_flag_and_releases_the_context` | `FUN_0051a4f0` writes bool conversion, preserves sentence, releases context (EV_CHAT) | CONFIRMED | Fresh doc added; Tier 3 IME key leg remains OPEN. |

## `crates/o2jam-shell/src/screens/paint/text_ink.rs` (1)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `ink_block_ignores_window_background_and_measures_ink_extent` | none; test-only bbox mask helper | OPEN DEVIATION | Doc labels harness-only; no exe behaviour claim. |

## `crates/o2jam-shell/src/screens/sheet_controls/gift_view.rs` (12)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `gift_view_ok_chrome_closes_and_queues_the_0x12_0xc_message` | `FUN_0045a430` close (100,0) + (0x12,0xc) (EV_GIFT) | CONFIRMED | Doc added over existing seam comment. |
| `gift_view_go_to_box_chrome_navigates_only_while_the_box_is_closed` | `FUN_0045a430` -> `FUN_00556680` gate (EV_GIFT) | CONFIRMED | Doc added. |
| `gift_view_left_chrome_steps_back_and_refreshes_the_plates` | LEFT decrements `+0x184` when nonzero; writers `0x5a620`/`0x5ad30` (EV_GIFT) | CONFIRMED | Doc added. |
| `gift_view_left_chrome_on_the_first_page_keeps_the_cursor` | same guarded decrement (EV_GIFT) | CONFIRMED | Doc added. |
| `gift_view_right_chrome_advances_the_page_and_refreshes_the_plates` | RIGHT `(cursor+1)%count` when run non-empty (EV_GIFT) | CONFIRMED | Doc added. |
| `gift_view_right_chrome_does_not_step_an_empty_gift_list` | empty run before modulo (EV_GIFT) | CONFIRMED | Doc added. |
| `gift_page_count_divides_the_row_run_by_0x168` | `FUN_0045a0d0` stride `0x168`, cursor 0; `FUN_0045a620` divide (EV_GIFT_CON) | CONFIRMED | Doc added. |
| `gift_page_digits_split_the_count_and_the_cursor_at_ten` | `FUN_0045ad30` two frames per digit; branch 10/9 (EV_GIFT_DIG) | CONFIRMED | Doc added. |
| `mounted_sheet_remembers_the_shown_message_once` | `FUN_0045a620` queues id; `FUN_004951e0`/`0047d8b0` append once (EV_GIFT_READ) | CONFIRMED | Doc added. |
| `ok_reads_out_every_viewed_message_only_while_the_box_is_closed` | `FUN_004953f0` sends 5019 per id only while box closed (EV_GIFT_READ) | CONFIRMED | Doc added. |
| `go_to_box_press_reads_out_then_leaves_for_myroom` | GO arm `FUN_004953f0`, `FUN_00478c50(4)`, `0x490950` (EV_GIFT_GO) | CONFIRMED | Doc added. |
| `a_fresh_mount_opens_on_the_first_row_and_forgets_earlier_reads` | `FUN_00476330` changed scene word; constructor cursor 0 (EV_GIFT) | CONFIRMED | Doc added. |

## `crates/o2jam-shell/src/screens/sheet_controls/change_title.rs` (5)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `change_title_ok_posts_request_3000_then_closes_and_notifies_the_parent` | `FUN_00459750` request 3000, close, parent `0xf` (EV_TITLE) | CONFIRMED | Doc added; parked sheet seam. |
| `change_title_refuses_an_empty_or_over_cap_draft_with_one_notice` | file `0x5983d` shared notice `0x644f04` (EV_TITLE) | CONFIRMED | Doc added. |
| `change_title_gate_order_is_unchanged_then_banned_word_then_spaces` | files `0x59883`/`0x598bf` gate order (EV_TITLE) | CONFIRMED | Doc added. |
| `change_title_refuses_an_all_space_draft_with_the_empty_notice` | file `0x59958` all-space row (EV_TITLE) | CONFIRMED | Doc added. |
| `change_title_cancel_closes_and_notifies_without_a_request` | file `0x59a26` cancel arm (EV_TITLE) | CONFIRMED | Doc added. |

## `crates/o2jam-shell/src/screens/sheet_controls/change_nickname.rs` (4)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `change_nickname_ok_forwards_to_the_search_arm_and_posts_request_5032` | `FUN_0045bd50` OK `0x2e200004`, search forward `0x2e200005`; `FUN_0045c330(0x13a8,0,0)` + close (EV_NICK) | CONFIRMED | Fresh doc added; parked-sheet seam. |
| `change_nickname_ok_refusals_keep_the_sheet_and_name_their_gate` | `FUN_0045bd50` forbidden bytes `0x6462cc`, class `0x646294` (EV_NICK) | CONFIRMED | Fresh doc added. |
| `change_nickname_cancel_closes_and_notifies_the_parent_without_a_request` | `FUN_0045bd50` arm `0x2e200006`: close + parent `(0xf, +4)` (EV_NICK) | CONFIRMED | Fresh doc added. |
| `change_nickname_preludes_are_keyed_by_the_answer_word` | `FUN_0045b7e0` `_atol` 0/1/-99 -> `0x6461a8`/`0x646168`/`0x646120` (EV_GRADE) | CONFIRMED | Fresh doc added; other answers silent. |

## `crates/o2jam-shell/src/screens/sheet_controls/conference.rs` (4)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `conference_close_chrome_closes_the_sheet_with_event_100` | `FUN_0045f4e0` `0x85200003` -> close (100,0) (EV_CONF) | CONFIRMED | Doc converted to `///`. |
| `conference_frame_and_web_plates_carry_no_click_arm` | `FUN_0045f5d0` plates `0x85100001`/`0x85500002` paint-only (EV_CONF_WR) | CONFIRMED | Doc converted. |
| `conference_close_event_is_the_pinned_event_word` | `FUN_0045f4e0`/`FUN_0045f5d0` code/event/shift `0x32` (EV_CONF, EV_CONF_RECT) | CONFIRMED | Doc added. |
| `conference_mount_shifts_only_the_close_control_in_x` | `FUN_0045f5d0` rect read/write shifts CLOSE x `0x32` (EV_CONF_RECT) | CONFIRMED | Doc converted. |

## `crates/o2jam-shell/src/screens/sheet_controls/question2.rs` (2)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `question2_yes_chrome_accepts_with_answer_one_then_closes` | `FUN_00434bd0` YES cue 1, parent `(0xf,parent,1)`, close (EV_Q2) | CONFIRMED | Doc added; parked sheet seam. |
| `question2_no_chrome_plays_cue_two_refuses_with_answer_zero_then_closes` | `FUN_00434bd0` NO cue 2, parent answer 0, close (EV_Q2) | CONFIRMED | Doc added. |

## `crates/o2jam-shell/src/screens/sheet_controls/skill_info.rs` (1)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `skill_info_ok_chrome_plays_cue_one_then_closes_with_event_100` | `FUN_0045b280` OK `0x2d200002` cue 1 + close (EV_Q2) | CONFIRMED | Doc added; parked sheet seam. |

## `crates/o2jam-shell/src/screens/game/ui_effect.rs` (7)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `pinned_effects_round_trip_through_their_cache_slots` | emitter `FUN_00551870` slot bound `0x34` (EV_UI) + per-variant ids | CONFIRMED | Doc added; table round-trip seam. |
| `per_state_cue_arms_name_their_pinned_slots` | per-variant handler files/evidence in enum docs; slot bound (EV_UI) | CONFIRMED | Doc added; slot table matches. |
| `slider_apply_and_dialog_decline_share_slot_two` | `FUN_0043b2b0` slider apply `0x43b552` (EV_OPT); decline `0x4345fc/4c` | CONFIRMED | Doc added; slot 2 confirmed. |
| `tab_switch_and_channel_row_join_share_slot_nine` -> `option_tab_switch_rides_the_exit_slot_two` | option sheet switch re-enters exit slot 2 (EV_OPT, EV_GAME); channel join `FUN_00475260` slot 9 (EV_JOIN) | FIXED CODE | Root fix: `OptionTabSwitch.slot()` 9 -> 2; test renamed/updated; game cue tests updated. |
| `waiting_music_select_and_music_shop_exit_name_their_slots` | MUSELECT slot `0x22` (EV_UI_MUSIC), MusicShop EXIT slot `0x23` (EV_UI_EXIT) | CONFIRMED | Doc added; slots match. |
| `shopmaster_greeting_names_the_three_npc_voice_slots` | `FUN_00498bc0` base `0x28` + global 4..6 wrap (EV_UI_SHOP, EV_UI_NPC, EV_UI_NPC0) | CONFIRMED | Doc added. |
| `an_unpinned_or_out_of_range_slot_names_no_effect` | emitter rejects outside `0..0x33` (EV_UI); `from_slot` reverse map is shell | OPEN DEVIATION | Next step keep as seam guard only. |

## `crates/o2jam-shell/src/screens/text_fit_tests.rs` (5)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `every_measured_single_line_block_has_an_exact_exe_ink_pin` | 6x12 stager `0x50f280` (EV_TEXT); 22 bearing pins capture-measured | OPEN DEVIATION | Capture-pinned bearings; next step pin GDI ink metrics or keep capture pins. |
| `one_single_line_cell_follows_the_frame_and_not_the_rect` | 6x12 cell EV_TEXT; non-native frame scaling shell-only | OPEN DEVIATION | Next step ADR or pin exe frame-size branch. |
| `room_value_height_matches_the_exe_six_pixel_cell_and_position_and_width_are_open` | `FUN_0050f280` height; first-row/width OPEN against `room/exe.png` | OPEN DEVIATION | Next step pin bearing/advance. |
| `channel_notice_row_three_height_and_row_match_the_exe_width_is_open` | height/first row match capture; width OPEN (`channel/exe.png`) | OPEN DEVIATION | Next step pin Hangul advance. |
| `music_shop_hint_height_and_position_are_open_against_the_exe` | synthetic edit cell; height/position/width OPEN (`musicshop/exe.png`) | OPEN DEVIATION | Next step stage exe edit rect and pin font class/advance. |

## `crates/o2jam-shell/tests/game_tab_selection.rs` (7)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `flipping_note_type_repaints_its_two_check_cells` | `FUN_00439f40` arms `0x2f209007/8`; `FUN_0043a7c0` one frame/control (EV_GAME) | CONFIRMED | Doc added; real archive staging seam. |
| `flipping_guide_level_repaints_only_the_guide_cells` | `FUN_00439f40` NoteTail `0x2f209009..0c` (EV_GAME) | CONFIRMED | Doc added. |
| `flipping_blend_half_repaints_only_the_eq_cells` | `FUN_00439f40` BlendHalf `0x2f209005/6` (EV_GAME) | CONFIRMED | Doc added. |
| `flipping_mode_repaints_only_the_mode_cells` | `FUN_00439f40` Mode `0x2f209014/15` (EV_GAME) | CONFIRMED | Doc added. |
| `flipping_longnote_mode_repaints_only_the_longnote_cells` | `FUN_00439f40` Longnote `0x2f209016/17` (EV_GAME) | CONFIRMED | Doc added. |
| `flipping_effect_level_repaints_only_the_effect_cells` | `FUN_00439f40` effect `0x2f209002/3/4` (EV_GAME) | CONFIRMED | Doc added. |
| `game_tab_default_repaints_every_value_family_in_one_click` -> `game_tab_default_repaints_every_reset_value_family_and_leaves_longnote` | `FUN_0043ad20` resets four fields; leaves `+0x198`; effect fallback only when mode 1/3 (EV_GAME) | WRONG TEST | Rewritten/renamed: stages 3D mode, expects `(0,2,1,2,1,0)` and no longnote repaint. |

## `crates/o2jam-shell/tests/paint_id_census.rs` (4)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `parked_dialog_rows_resolve_their_paint_ids` | real 7.55 archive control lists/rects; `docs/parked-dialog-mounts.md` | CONFIRMED | Doc added; archive inventory seam. |
| `playing_runtime_ink_ids_are_unstaged_and_labelled_runtime_ink` | `FUN_004e21c0`/`0049f620` runtime ink (EV_PAINT_ID) | CONFIRMED | Doc added. |
| `staged_code_with_a_zero_rect_is_not_inking` | none; synthetic staging-set helper | OPEN DEVIATION | Harness-only boundary; no exe claim. |
| `paint_declared_ids_are_staged_or_documented_open` | real archive control lists; `docs/parity/coverage/*.md` OPEN rows | CONFIRMED | Doc added; inventory seam. |

## `crates/o2jam-shell/tests/install_root_probe.rs` (3)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `explicit_data_root_probe_fails_when_a_hidden_arm_can_reach_archives` | none; harness isolation fence for gate arms | OPEN DEVIATION | Doc added; harness only. |
| `reachable_root_probe_names_an_archive_bearing_explicit_root` | none; synthetic fixture | OPEN DEVIATION | Doc added. |
| `reachable_root_probe_names_an_archive_bearing_fallback` | none; synthetic fixture | OPEN DEVIATION | Doc added. |

## `crates/o2jam-shell/tests/scene_pairs_inventory.rs` (2)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `scene_pairs_doc_names_every_screen_and_pair` | none; docs inventory guard | OPEN DEVIATION | Doc added; repository invariant only. |
| `scene_pairs_doc_names_refused_frame_verdicts` | none; docs inventory guard | OPEN DEVIATION | Doc added; repository invariant only. |

## `crates/o2jam-shell/tests/reachability_audit.rs` (1)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `new_orphan_fails_the_reachability_audit` | none; synthetic orphan fixture | OPEN DEVIATION | Doc added; harness ratchet only. |

## `crates/o2jam-shell/tests/rig_boot_env.rs` (1)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `poisoned_wayland_env_is_absent_from_the_boot_command` | none; rig launch-env harness guard | OPEN DEVIATION | Doc added; harness only. |

## `crates/o2jam-shell/tests/synthetic_archive.rs` (2)

| test | exe site + evidence | verdict | change note |
|---|---|---|---|
| `synthetic_archive_entry_body_round_trips_without_game_data` | none; synthetic archive reader seam | OPEN DEVIATION | Doc added; harness fixture only. |
| `synthetic_archive_missing_entry_stays_absent` | none; synthetic negative fixture | OPEN DEVIATION | Doc added; harness fixture only. |

## OPEN items — next evidence steps

| test / area | OPEN behaviour | next evidence step |
|---|---|---|
| `premium_time_rows_ink_only_the_staged_song_ids` | Information row geometry/font not statically pinned | read the Information dialog painter and pin each row rect |
| Avi splash/presentational guards (`splash_*`, `avi_scene_*`) | shell synthetic art/stamp presentation | pin exe Avi origin and stamp ink; keep parity claim off |
| lobby title overlay (`lobby_titles_stay_readable_over_art`) | shell scrim/title colours | pin empty-list exe board art or remove overlay |
| Room row clone/layout (`room_rows_anchor_*`, `room_rows_split_*`, `room_number_clones_*`, `room_scene_paints_number_*`) | template clone offset/capture-pinned fields | memory read of row template clone per `docs/parity/room.md` |
| Room fallback helpers (`room_details_stay_empty_*`, `room_scene_layers_rows_over_art`) | empty-list/fallback paint order shell-presentation | pin exe empty-list/fallback paint or retire fallback |
| Verdict/`+0x21d2` group (`battle_verdict_goes_*`, `battle_verdict_stays_empty_*`) | writer pinned: state `+0x21d2` = record `+0x2166` (`FUN_005411a0`, `FUN_0055fbe0`); helpers no longer feed the banner | retire the shell team-standing helper or name a real UI consumer; paired #378 frame still capture-pinned |
| Result digits/records (`result_digit_fields_stay_unpainted_*`, `peer_rows_*`, `seat_byte_above_eight_*`, `portrait_chip_*`) | staged-value/record-less/excess-seat/draw-path states | pin live globals/4018 record/vtable draw; next capture only if observed |
| Room character states (`room_user_panel_without_a_character_*`, `room_user_panel_leaves_desc_*`, `room_user_panel_paints_default_body_*`) | no-character/null-web/default-body arms | pin live 2001 character source, null description, default-body selection |
| Window cursor (`window_cursor_*`) | source pinned `FUN_00432090` -> `Window_Cursor.ojs`; headless amber stand-in is shell-only | ADR headless pointer or draw the Windows handle arm |
| Channel chat layout (`channel_chat_shows_only_newest_*`, `channel_chat_without_rows_*`) | visible-row count/direction and empty-list guard | pin exe control list count/direction |
| Dialog rest (`dialog_rest_*`) | baked button plate list capture-pinned; unlisted rest draw word | stopped-state draw-word read for controls |
| Room notice/chrome (`room_notice_em_*`, `inactive_room_chrome_*`) | notice metrics and inactive rest frame capture-pinned | pin web-text renderer/metrics and stopped-state draw words |
| Text-fit (`every_measured_*`, `one_single_line_cell_*`, `room_value_height_*`, `channel_notice_row_three_*`, `music_shop_hint_*`) | capture-pinned ink bearings/widths, non-native scaling | pin GDI ink metrics/advances and record/ADR scaling rule |
| `an_unpinned_or_out_of_range_slot_names_no_effect` | reverse-map negative answers are shell | keep seam guard over pinned emitter bound |
| Harness/inventory guards (`ink_block_*`, `staged_code_with_a_zero_rect_*`, `install_root_probe` 3, `scene_pairs` 2, `reachability_audit`, `rig_boot_env`, `synthetic_archive` 2) | no exe behaviour claim (synthetic fixture/harness) | keep as harness guards; do not claim parity |

## Counts

| verdict | count |
|---|---|
| CONFIRMED | 126 |
| WRONG TEST | 1 |
| FIXED CODE (WRONG CODE) | 24 |
| OPEN DEVIATION | 45 |
| **total assigned** | **196** |

Renamed tests this pass:
`long_nicknames_truncate_past_one_hundred_chars` ->
`long_nicknames_trim_to_the_101_pixel_threshold`;
`channel_whisper_row_names_both_ends` ->
`channel_whisper_row_uses_the_2019_arrow_format`;
`tier0_room_caption_modes_clear_or_default_two_controls` ->
`tier0_room_grade_and_band_wells_ink_the_exe_placeholder`;
`tab_switch_and_channel_row_join_share_slot_nine` ->
`option_tab_switch_rides_the_exit_slot_two`;
`game_tab_default_repaints_every_value_family_in_one_click` ->
`game_tab_default_repaints_every_reset_value_family_and_leaves_longnote`;
`room_om_icon_shows_the_no_song_frame_below_the_music_floor` ->
`room_om_icon_shows_frame_one_on_a_catalog_miss`;
`room_mode_names_each_game_mode` -> `room_game_mode_has_no_text_label`;
`room_music_shows_song_id` -> `room_music_title_never_shows_the_song_id`;
`room_difficulty_names_each_band` -> `room_difficulty_has_no_text_label`;
`room_key_names_each_key_mode` -> `room_key_mode_has_no_text_label`;
`room_speed_names_each_step` -> `room_speed_has_no_text_label`;
`room_level_shows_min_to_max_gate` -> `room_level_range_well_stays_blank`;
`room_lock_names_password_state` -> `room_lock_has_no_text_label`.
