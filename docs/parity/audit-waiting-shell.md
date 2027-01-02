# Waiting / music-select shell test audit (230 tests)

Oracle: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(`/home/arnim/scratch/run-full/OTwo.exe`). VA = file offset + `0x400000`.
Method: `docs/parity-method.md` (static-first) and
`docs/live-path-reachability.md`. Every assigned test was checked against
fresh REA reads; existing docs and comments were not used as the oracle.

Scope: the Waiting and music-select tests in the files named by the brief:
`src/screens/game/mod.rs` (204), `src/screens/select_paint.rs` (6),
`src/screens/paint/waiting.rs` (1), `src/screens/game/chat.rs` (4),
`src/screens/game/dialog_frame.rs` (6), `tests/real_art.rs` (4) and
`tests/scenes.rs` (5). `game/waiting.rs` has no test. Waiting-related
tests in `paint.rs`, `side.rs`, `lobby_controls.rs`, `staging/tests.rs`,
`screen.rs` and `window.rs` belong to their own state/paint audits and
are not rowed here.

Verdicts:

- `CONFIRMED` — assertions match the exe static rule, constants, order,
  conditions, or edge behaviour (or a pure seam contract whose whole
  behaviour is the guarded helper).
- `WRONG TEST` — the test contradicted the exe; rewritten to the exe rule.
- `WRONG CODE` — production diverged from the exe; fixed at root cause and
  pinned by the test.
- `OPEN DEVIATION` — the asserted behaviour is not statically traceable
  (capture-pinned, ADR deviation, or unimplemented); next evidence step is
  in the OPEN section. No OPEN row claims exe parity.

## Fresh evidence legend

- `EV_W_DISP` = `ev_43f0dbacb9f11c5e4198d3fe4b14a2b0cfec6acfb24e7478613ad980321d099f`
  — `FUN_004ac280`, `FUN_004b81e0`, `FUN_004b2540`.
- `EV_W_CORE` = `ev_8e649ef49747f481b9a3f58b195efa87659fdccb0fc4d5ab683de9e8867dbf8c`
  — `FUN_004b22d0`, `FUN_004b5560`, `FUN_004b7c60`, `FUN_004b8b90`,
  `FUN_004b9a10`, `FUN_004b9a60`.
- `EV_W_ROLE` = `ev_f169f4344bdc6823efd61e0d45458100782159d7dc55d7f12f9479d904d482f0`
  — `FUN_004ae350`, `FUN_004b4a00`, `FUN_004b4d30`, `FUN_004aac80`,
  `FUN_004bb2c0`, `FUN_004ad350`.
- `EV_W_CAP` = `ev_4d7d13120c5eda63163933af4f28f8d5211ad71289af50638cab3884a9cedd68`
  — `FUN_004b2e30`, `FUN_004b42d0`, `FUN_004bdfa0`, `FUN_004b9dc0`,
  `FUN_004bcaa0`, `FUN_004b06a0`.
- `EV_W_MISC` = `ev_a78f8686bfd8eca17aeb4f50e5edf4826b7c8ad562fd98831f4905af3c047ef5`
  — `FUN_004bb570`, `FUN_004bb760`, `FUN_004bbb30`, `FUN_004bbf20`,
  `FUN_004c0690`, `FUN_004b5e80`, `FUN_0042f4f0`, `FUN_0042f400`.
- `EV_W_FACE` = `ev_4d2d31bc4b0cbfbdfda8ea9a5dda01ee5377e7c116f3b585ab2d82f7e5bc1649`
  — `FUN_004b5850`, `FUN_004f72b0`, `FUN_004f72e0`, `FUN_00559990`,
  `FUN_0055d820`, `FUN_005400b0`, `FUN_005400d0`, `FUN_004b6620`.
- `EV_W_PRESS` = `ev_3137f7f1ff2c515f75af375b5aa731d2999ba994727a97ce976bf76147db9d1a`
  — `FUN_004f6a30`, `FUN_0048c810`, `FUN_0048c890`, `FUN_0041e0f0`.
- `EV_W_ENTRY` = `ev_aac8f4b29b2c016b6b58b29b335e919f3512dc604fe0c3a30ce6c969d68f8929`
  — `FUN_004500d0`, `FUN_004ba6c0`, `FUN_004b3a70`.
- `EV_W_LIVE` = `ev_c53680a33919e0fb1336926740088d14e8eb679742c78562f7e0f9600b26afbd`
  — `FUN_004ab330`.
- `EV_W_SEAT` = `ev_71ecc5e6093069edcdb5e62b740c31236cf9bc15c30eab0abdb815108d40bdad`
  — `FUN_0052ac90`, `FUN_0052b150`, `FUN_0052aba0`, `FUN_0052acf0`,
  `FUN_0052ac60`, `FUN_0052ac00`, `FUN_0052acc0`, `FUN_0052abd0`,
  `FUN_0052a2b0`.
- `EV_W_SCROLL` = `ev_020d3ff92b397c6e150c33e1832582659632f9692268ae0f4e78b5d9c825241a`
  — `FUN_0050fcc0`, `FUN_0050f990`, `FUN_0050e320`, `FUN_0050ebf0`,
  `FUN_0050ec20`.
- `EV_CHAT` = `ev_ff6d8b8b2e2db3f755cef6841b2b02f76cb00469718389bf4baff47124a43bc2`
  — `FUN_00518fa0`, `FUN_00519640`, `FUN_00519fe0`, `FUN_0051a080`,
  `FUN_004af470`.
- `EV_SEL_CORE` = `ev_3572770208d170e644be3bcded956391c1cb7e0f72205f0923f5606c0f8eb054`
  — `FUN_0044e4d0`, comparators, `FUN_0044ac50`, `FUN_0044d500`,
  `FUN_0044e1a0`, `FUN_004500d0`, `FUN_0044f8a0`, `FUN_00447e70`,
  `FUN_00527610`, `FUN_00527420`, `FUN_0042f870`, `FUN_0043e9b0`
  (resolved via `0x441560`), `FUN_004515a0`, `FUN_00451c80`,
  `FUN_0043e1f0`, `FUN_00444630`.
- `EV_SEL_COMP` = `ev_0dad7f5fda115589d1c621feb31e865f6f5809121ae2c061b9209355e7d2c1aa`
  — `FUN_0043c720`, `FUN_0043c930`, `FUN_0043cd00`, `FUN_0043ce30`,
  `FUN_0044ac50`, `FUN_0044d500`, `FUN_0044e1a0`, `FUN_0042f870`.
- `EV_SEL_ROW` = `ev_175876d419d56e16308cecd7a1469d19096ee77ff6d5d12a469e0f3ede8981aa`
  — `FUN_0044f8a0`, `FUN_00447e70`, `FUN_00527610`, `FUN_00527420`,
  `FUN_004515a0`.
- `EV_SEL_ASM` = `ev_1c5c9b6ed85c93977db4e091709f6ca3ea0f538eec28547010ef9b58fc33d046`
  — `FUN_0043c720` assembly (direction word dword `0x7683b8`).
- `EV_STR_RAND` = `ev_0f51ec63bd9d81dc788612160e1449bb1b7d0304dba14512beb0caf773d83aa6`
  (VA `0x649848`, `<< Random 선택 >>`).
- `EV_STR_ART` = `ev_5866c0c165381cf245a72178c4fbefeec94d9d8b0fc6a54eeec89b29f2a502ca`
  (VA `0x645a3c`, `에픽하이`).
- `EV_STR_BPM` = `ev_24ff011d904ba88ffcd0628a83b95d13af5406e8cdd9d5efcd3208ada062a211`
  (VA `0x64a1d0`, `-0-`).
- `EV_STR_MAP` = `ev_f4e179b884b29b180edf559cedaa78056714407b8a575d2446ff8c37035b8464`
  (VA `0x649ac4`, skipped map stages `140/170/180/240`).
- `EV_S_SEARCH_SORT` = `ev_7619246f0ba22b32709df626767fe2934f525f4337458b7c85670fb4b7482312`
  (scalar `0x2720003b` at `0x43fecd`).
- `EV_S_SEARCH_CHECK` = `ev_e5412f4b501a31cf5be7b21c57e0e26256a83c3e4faf7fc6b7691796bec74c7b`
  (scalar `0x27201038` sites).
- `EV_S_SEARCH_ALL` = `ev_f42ed7ff414259c1d4da57659c61d0e15b638299691bd2bb4b57eda4a82a4066`
  (scalar `0x2720004e` sites in `FUN_0044f8a0`).
- `EV_S_SEARCH_NEW` = `ev_91850acb84543958750c13b596815d0a3770e53ead1416372f8b5b6f32e0adab`
  (scalar `0x2720b082` sites incl. `0x441560`).
- `EV_S_SEARCH_HELP` = `ev_ff252e346217e34f3fc15074319be2b166cb52d8f08d607aed04d675bbe36390`
  (scalar `0x27200053` at `0x441a06`).
- `EV_S_SEARCH_OK` = `ev_5d831286af3c5313c495c50f86ffe55f915b2754d2edd9cf5e562fb29b2e2474`
  (scalar `0x27200002` at `0x43ea27`/`0x43ea33`).
- `EV_S_SEARCH_TITLE` = `ev_fc68f38a5c743b586fe2040996ebf4a5e78988450d141da20b48b4c0212d44f5`
  (scalar `0x16200047` at `0x4ac326`/`0x4b25f8`).
- `EV_W_BYTES` = `ev_e775e9dd83d1c34e0dbe4b040af1a3ffce8d739f9c8483459ce922e221fc12bb`
  (file `0xb10c0..`, high-nibble store + `push 4000`).
- `EV_W_ENTRY_STR` = `ev_4909a45497c6ecd48f5242b8593b16bf3af06606509ab7a180bd38c7466bb9f5`
  (Ghidra string search `State_Waiting`: no defined string Data).
- `EV_QA_MUSELECT` = `ev_24f355363d60d18f086b1805e183b528bc7a133ab49efbb26869abe1a7f97fe1`
  — `FUN_004b2540` `0x16200003` latch gate `DAT_00779964` (zero: only
  `0x7ee`+`0xfd3`; set: restage + cue `0x22` + `(7, 0x16200003)`).
- `EV_QA_SCORE` = `ev_11e21380de43d68d1bfcce894ac2a44f56f9bd6230f2f8cd29fa0e7473144e86`
  — `FUN_004b6620` case `0x7ef` sets `DAT_00779964 = 1`; case `0xfc7`
  stores `+0xa4` with no null-control guard.
- `EV_QA_ROLE_GUEST` = `ev_4da25fafb504fe30a71846bf9a620008bffc168cebf29e00ffcf6e34b7b1612c`
  and `EV_QA_ROLE_MASTER` = `ev_3da2b0ed6680aedbdf9ad7f7ede85fe36b9af02d51b346e94b1e1ef085b27805`
  — `FUN_004b4d30` disables START `0x16202012`; `FUN_004b4a00` enables it.
- `EV_QA_CHANGE_OPEN` = `ev_df32ffdb91741867e77d4ec35932aa8e094a8f7d6c29d969a568952959e90679`
  — `FUN_004351e0` mode-8 seed.
- `EV_QA_CHANGE_COMMIT` = `ev_c71cd5765d6fd15e61f4c51897e595b99b2a044527c05d3b55f00639c4f24156`
  — `FUN_00436360` `+0x238 == 8` arm.
- `EV_PROC_CHANGE` = `ev_54faafb2854739f64317f8ee7d349b8a080f69c0dffdec16040d4570951e74fc`
  — fresh decompile of `FUN_004351e0` and `FUN_00436360`.

## `src/screens/select_paint.rs` (6)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `select_row_ink_starts_at_the_gdi_cell_bearing_not_the_template_top` | text cell top y156 from `.bnd` band+template; y161 pin is capture #349, no fresh static text-origin read | OPEN DEVIATION | Marked OPEN: capture-pinned GDI bearing; next step exe text draw origin. |
| `row_slots_clone_the_set_templates_onto_each_band` | seam: pure slot arithmetic; template offsets (79,6)/(233,6)/(309,6) are fixture data | CONFIRMED | Pure placement math; no exe runtime claim. |
| `unstaged_dialog_names_no_text_slots` | negative: no exe static absent-control read | OPEN DEVIATION | Kept OPEN; next step staged real dialog absence proof. |
| `bands_without_set_templates_stage_no_rows` | negative: no SET templates means empty rows; no fresh static loader read | OPEN DEVIATION | Kept OPEN; next step fresh loader/pairing read. |
| `text_layer_inks_at_the_staged_slots_and_draws_no_plate` | negative/presentation (no plate); shell scrim policy | OPEN DEVIATION | Kept OPEN; next step exe text plate/z-order read. |
| `boot_to_waiting_paints_titles_and_three_chart_letters_with_no_owned_song` | `FUN_00527610` case 3 letter frame (`EV_SEL_ROW`), catalog rows `FUN_004441f0`; data-gated archive soak | CONFIRMED | Archive-data soak skips without install-root; row painter fresh. |

## `src/screens/paint/waiting.rs` (1)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `waiting_seat_count_is_eight` | `FUN_004b5560` loop `< 8` and seat range `0x16015022..0x16015029` (`EV_W_CORE`) | CONFIRMED | Comment refreshed: ev ID and live chain. |

## `src/screens/game/chat.rs` (4)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `tier0_edit_activation_moves_the_caret_to_the_end_only_when_active` | `FUN_00518fa0` active calls `FUN_00519640(0,text_len)`, inactive sets start 0 (`EV_CHAT`) | CONFIRMED | Exe fresh; inactive stored end is host field, test default 0. |
| `tier0_edit_caret_and_selection_clamp_at_zero_and_the_maximum` | `FUN_00519640` clamps both words to `0..+0x2c` (`EV_CHAT`) | CONFIRMED | Exe fresh. |
| `tier0_ime_composition_cancel_needs_a_context` | `FUN_00519fe0` calls `ImmNotifyIME(himc,0x15,4,0)` only with a context (`EV_CHAT`) | OPEN DEVIATION | Marked OPEN: cross-platform IME seam; no pending flag in exe. |
| `tier0_typed_bytes_extend_the_edit_end_pointer` | `FUN_0051a080` adds `strlen` bytes to end (`EV_CHAT`) | CONFIRMED | Exe fresh. |

## `src/screens/game/dialog_frame.rs` (6)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `rest_control_repaints_no_record` | `FUN_004f60c0` maps kind 0 to style 6 (`FUN_0042f5a0(6)`: rest base `+0x168=0`, `+0x164=0`), so rest paints no record; `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`, `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5` | CONFIRMED | Real `QUIT_OK_CODE` kind 0; fresh statics pin style-6 rest hidden. |
| `hovered_control_repaints_the_first_record` | `FUN_004f6fd0` -> `FUN_0042f850` sets `+0x164=+0x168+1=1`; `FUN_0042f870` paints record `frame-1=0`; `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`, `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5` | CONFIRMED | Real `QUIT_OK_CODE` kind 0; hover record 0 pinned. |
| `held_press_arms_the_active_record_over_hover` | `FUN_004f6a30(0)` sets `+0x60=1` and calls `FUN_0042f7c0`; style 6 decrements `+0x148` to 1, so `+0x164=+0x148+1=2` paints record 1; `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`, `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5` | CONFIRMED | Real `QUIT_OK_CODE`; held record 1 pinned. |
| `release_returns_the_control_to_hover` | kind 0 release `FUN_004f6e20` calls `FUN_0042f850` (hover record 0); kind `0x1000` has no release reset and latches the held record until `FUN_00433af0`/`FUN_004f72b0(0)` clears the sibling; `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`, `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5` | FIXED CODE | `DialogFrameState` now tracks latched kind `0x1000`/`0xa000` state; red: kind `0x1000` release returned Rest vs Active. |
| `press_on_another_host_does_not_light_the_open_sheet` | `FUN_00476330` (VA `0x476330`) appends constructed dialogs to pointer vector `this+0xf70` (VA `0x4777bd`) and command 100 destroys/pops from it (VAs `0x4774f2`-`0x47758d`), so several dialogs stay open at once; `[EBP-0x128]` is a per-call stack local zeroed at VA `0x47636d` and `this+0x178` holds the last command code (VA `0x4766c0`) (assembly `ev_cf34a7fa7a8130cd9d5e122d6acb9f02d9ac0897a6f599c94c2b895b553b6cd1`); each control owns its `+0x60` press state, and the selector keys by `(host, code)` | CONFIRMED | Reconciled with `audit-room-shell.md` (same test): host key mirrors per-control `+0x60` ownership while dialogs coexist in `this+0xf70`; removed false `local_12c` one-dialog pointer description. |
| `latches_are_per_control_and_clear_on_dialog_close` | `FUN_004f6a30` VA `0x4f6a30` stores one `+0x60` word per control (kind `0xa000` toggles; kind `0x1000` latches); `FUN_00476330` VA `0x476330` destroys dialog controls on close; `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`, `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67` | CONFIRMED | New regression: KEYTEST `0x2520a005` and 7KEY `0x25201004` latches coexist; toggling KEYTEST clears only itself; dialog close clears remaining latches. |

## `tests/real_art.rs` (4)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `waiting_layers_seats_over_bound_waiting_art` | seat 8 count/marks (`EV_W_CORE`, `EV_W_CAP`); data-gated archive soak | CONFIRMED | Archive-data soak seam, skips without install-root. Ready is the staged `Wait_ReadyText.ojs` child; shell ready-dot ink expectation removed. |
| `waiting_real_art_selects_one_backdrop_record_per_role` | popup `0x16500074` arms on role 2 (`FUN_004ae350`, `EV_W_ROLE`); `State_Waiting.ojs` record setter untraced | OPEN DEVIATION | Backdrop record selection OPEN; next step trace setter. |
| `waiting_top_buttons_sit_on_their_own_block_rects` | archive ControlList/bnd pairing invariant; no fresh exe pairing read | OPEN DEVIATION | Archive staging contract, not exe static; next step pairing wrapper read. |
| `master_emblem_stages_only_on_the_creator_seat_with_real_art` | master/seat role fields (`EV_W_CAP`), archive-data soak | CONFIRMED | Archive-data seam; skips without install-root. |

## `tests/scenes.rs` (5)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `waiting_shows_ready_dot_for_occupied_seat` | flat fallback green dot/background; ADR-0003 fallback presentation | OPEN DEVIATION | Fallback presentation, not exe art. |
| `result_retries_to_waiting_and_leaves_to_room` | Result retry/back edges untraced here (existing OPEN) | OPEN DEVIATION | Kept OPEN; next step trace Result edge. |
| `waiting_backs_out_to_room_list` | menu-edge Back ours-by-design #735; exe statics find no key handler | OPEN DEVIATION | Labeled deviation; staged BACK path has its own guard. |
| `loading_back_returns_to_waiting` | Loading Back edge untraced | OPEN DEVIATION | Next step trace exe Loading back edge. |
| `waiting_layers_seats_over_staged_art` | synthetic staged composition + fallback dot; no exe static ink | OPEN DEVIATION | Composition seam only. |

## `src/screens/game/mod.rs` (204)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `waiting_select_music_ok_with_staged_pick_closes_dialog_and_stages_4000` | row pick sets dialog `+0x630` (`FUN_0044e1a0`, `EV_SEL_COMP`); OK close `EV_S_SEARCH_OK`; shell outbox seam | CONFIRMED | Row pick + OK close match exe; outbox is shell bridge seam. |
| `waiting_select_music_ok_without_pick_is_noop` | OK arm requires staged pick (`FUN_0044e1a0` `+0x630`, `EV_SEL_COMP`; `EV_S_SEARCH_OK`) | CONFIRMED | No pick keeps sheet open. |
| `cancel_button_closes_the_sheet_and_discards_the_staged_pick` | dispatcher CANCEL `0x27200003` passes 0 close (`FUN_0043e9b0`, `EV_SEL_CORE`); discards outbox seam | CONFIRMED | Matches exe close-with-0 vs OK 1; outbox shell seam. |
| `a_help_button_click_reveals_its_authored_question_face` | help `0x27200053` arm helper (`0x441a06`, `EV_S_SEARCH_HELP`); hover face OPEN | CONFIRMED | Authored ? body shown while active; distinct hover face stays OPEN. |
| `waiting_back_disbands_the_staged_pick_before_a_new_room_can_flush_it` | BACK arm `FUN_004b81e0` (`EV_W_DISP`); 3005/2007 destroys room; local outbox clear seam | CONFIRMED | Shell outbox dies on Waiting->Room; live chain documented. |
| `a_fresh_row_pick_after_waiting_reentry_requeues_the_4000` | row pick `FUN_0044e1a0` (`EV_SEL_COMP`); fresh outbox seam | CONFIRMED | Fresh pick still queues 4000 body. |
| `waiting_mu_select_opens_song_dialog_for_master` | `FUN_004b2540` `0x16200003` latch gate `DAT_00779964` (zero: only `0x7ee`+`0xfd3`; set: restage/cue/`(7, 0x16200003)`); `FUN_004b6620` case `0x7ef` sets latch (`EV_QA_MUSELECT`, `EV_QA_SCORE`) | WRONG TEST | Rewritten to two cases: latch zero keeps dialog closed; `0x7ef` answer sets latch and opens; latch-set MUSELECT reopens. |
| `waiting_mu_select_is_noop_for_non_master` | non-master arm skips dialog open, posts `0xfd3`; master byte gate (`FUN_004b2540`, `EV_QA_MUSELECT`) | CONFIRMED | Test now sets latch first and asserts guest still no-op. |
| `waiting_mu_select_cues_the_pinned_music_select_open_slot` | `0x22` cue gated by latch `DAT_00779964` (`FUN_004b2540` `EV_QA_MUSELECT`; set by `FUN_004b6620` `0x7ef` `EV_QA_SCORE`) | WRONG CODE | Ported latch gate is `if self.waiting_music_score_latch` in `click_waiting_button`; the helper does the cue and restage trio. Test covers zero (no cue) and set (cue 0x22). |
| `non_master_mu_select_cues_no_effect` | non-master arm posts `0xfd3` only, no `0x22` (`FUN_004b2540`, `EV_W_DISP`) | CONFIRMED | No cue; matches exe. |
| `waiting_select_music_filter_click_narrows_the_search_table` | dispatcher filter arms (`FUN_0043e9b0`, `EV_SEL_CORE`); filter storage/pure rows | CONFIRMED | Filter state/row narrowing matches exe columns. |
| `waiting_picker_does_not_filter_catalog_rows_by_member_owned_songs` | `FUN_0043dac0` -> `FUN_00441d10` walks local OJNList `DAT_0077952c..30`, gates key-mode lanes 3/5/7 (`+0x1b0`, `DAT_007789e4`) and level word `+0x1a8` against `DAT_007798bc`; `FUN_00441ac0` gates chart bits and builds rows via `FUN_004441f0`; never reads seated member `0x540db0` ids; 5027 `FUN_00563880` posts UI `0x13a3`, unhandled by `FUN_004b6620`; `ev_726ff478eeb354c6c6c23016dbb02073a996935ee3eb19316d68c316eeb072ab`, `ev_75ab0ae8182f2b7c4b3c4d8463ce83acd60d5a9a406f8d159b65616272c13a84`, `ev_c998eacf3b475969b1492e05c6c2cfdf2403ac26d70504259b75ca6754e7e141`, `ev_2e9b01038a09af16f9cdfe9d4e0842cb9fc2c3413f972c3d8717d9ae07b71139`, `ev_11e21380de43d68d1bfcce894ac2a44f56f9bd6230f2f8cd29fa0e7473144e86` | FIXED CODE | Removed shell ownership union from `select_rows`; red: ids `[101,101,101,103,103,103]` vs full catalog `101,102,103` x3. Narrow claim: this row pins only the no-ownership-filter catalog source; the exe lane/level/chart-bit prefilter is unported and stays OPEN. |
| `waiting_picker_keeps_an_unowned_catalog_song_visible` | same row-build chain (`FUN_0043dac0` -> `FUN_00441d10` -> `FUN_00441ac0` -> `FUN_004441f0`): catalog-only rows, no owned-id predicate; lane `+0x1b0` and level `+0x1a8` gates stay unported/OPEN here; `ev_726ff478eeb354c6c6c23016dbb02073a996935ee3eb19316d68c316eeb072ab`, `ev_75ab0ae8182f2b7c4b3c4d8463ce83acd60d5a9a406f8d159b65616272c13a84`, `ev_2e9b01038a09af16f9cdfe9d4e0842cb9fc2c3413f972c3d8717d9ae07b71139` | FIXED CODE | Removed ownership filter; red: unowned song vanished (`[101,101,101]`). Narrow claim: catalog/ownership behavior only; lane/level prefilter remains OPEN. |
| `waiting_picker_keeps_the_catalog_when_no_member_owns_a_song` | same catalog-only row source; 5027 handler posts unhandled `0x13a3`; `ev_726ff478eeb354c6c6c23016dbb02073a996935ee3eb19316d68c316eeb072ab`, `ev_2e9b01038a09af16f9cdfe9d4e0842cb9fc2c3413f972c3d8717d9ae07b71139`, `ev_11e21380de43d68d1bfcce894ac2a44f56f9bd6230f2f8cd29fa0e7473144e86` | CONFIRMED | Empty member union keeps all 9 catalog rows; fresh statics pin no ownership filter. |
| `waiting_mu_select_reopens_after_ok_close` | master `0x16200003` restages only with latch `DAT_00779964` set (`FUN_004b2540`, `EV_QA_MUSELECT`; set by `FUN_004b6620` `0x7ef` `EV_QA_SCORE`) | WRONG TEST | Rewritten to two cases: latch zero stays closed; latch-set MUSELECT reopens and stages fresh pick. |
| `click_selects_room_row_and_enters_waiting` | Room row join->3003->Waiting (`docs/parity/waiting.md`); seam tier0 walk | CONFIRMED | Seam: staged row click and screen edge; live gateway path separate. |
| `click_staged_ready_enters_loading` | offline walk seam, no joined room; master/guest confirm gate (`EV_W_ROLE`) | CONFIRMED | Seam: offline state-graph walk, not exe no-room path. |
| `waiting_offline_guest_start_click_does_not_confirm` | guest START disabled (`FUN_004ae350`/`FUN_004b4d30`, `EV_W_ROLE`) | CONFIRMED | Guest START click no-op in shell seam. |
| `waiting_master_shows_start_guest_shows_ready` | `FUN_004ae350`/`FUN_004b4a00`/`FUN_004b4d30` role `0x77cd30` (`EV_W_ROLE`) | CONFIRMED | Added doc comment with ev ID and live chain. |
| `default_waiting_entry_inks_the_mini_question_cards` | entry seeds local selection `FUN_004aac80`/`FUN_004bb2c0`, applier `FUN_004ad350` rejects `<0x25` (`EV_W_ROLE`) | CONFIRMED | Both entry shapes ink `?`; matches exe. |
| `wire_master_flag_paints_start_and_the_live_skill_arrows` | master flag role arms (`EV_W_ROLE`); seat master writer `FUN_005400b0` (`EV_W_FACE`) | CONFIRMED | Wire master flag selects START/arrows; matches exe. |
| `handoff_master_id_wins_over_stale_member_rows` | 3007 promotion writes master `FUN_0055d820`/`FUN_005400b0` (`EV_W_FACE`) | CONFIRMED | Handoff id wins over stale row flag. |
| `click_staged_back_returns_to_rooms` | BACK arm `FUN_004b81e0` (`EV_W_DISP`) sends 3005 and leaves | CONFIRMED | Staged BACK leaves to Room. |
| `a_promoted_master_leaves_the_departed_seat_empty_in_the_music_select_frame` | `FUN_0055d820` clears departing seat, sets master byte 1 (`EV_W_FACE`) | CONFIRMED | Departed seat empty, promoted master survives. |
| `the_promoted_master_inks_start_not_ready` | role master arm enables START/clears READY (`EV_W_ROLE`) | CONFIRMED | Promoted unready master paints START face. |
| `a_promoted_master_leaves_no_gray_skill_cover` | master clears covers `0x1650005b..5d`, guest sets frame 1 (`EV_W_ROLE`) | CONFIRMED | Matches role arms. |
| `a_master_sees_the_song_button_not_the_bpm_cover` | MUSELECT enable/cover frames (`EV_W_ROLE`); pixel baked rest capture-pinned | OPEN DEVIATION | Role gate confirmed; pixel face OPEN (capture/#278/#312). |
| `a_promoted_master_inks_bright_random_arrows` | speed enable + Random bodies (`EV_W_ROLE`); rest-record border/arrow ink capture-pinned | OPEN DEVIATION | Presentation records OPEN; next step capture/frame writer. |
| `solo_promoted_master_paints_the_start_face_not_the_guest_ready_face` | `FUN_004b5850` seat-ready role face, `FUN_0055d820` promotion (`EV_W_FACE`) | CONFIRMED | Solo promoted master paints armed START. |
| `solo_master_gate_has_no_peer_only_verdict_arm` | `FUN_004b5560` skips local seat in peer loops (`EV_W_CORE`) | CONFIRMED | Removed OPEN marker; solo gate has no peer-only arm. |
| `waiting_start_arm_paints_the_third_record` | kind-0x2000 press arm sets frame 3 via `FUN_004f72b0`/`FUN_004f6a30` (`EV_W_FACE`, `EV_W_PRESS`) | CONFIRMED | Third record arm matches exe. |
| `waiting_guest_ready_arm_paints_the_third_record` | seat-ready update `FUN_004b5850` arms/clears READY face (`EV_W_FACE`) | CONFIRMED | Ready guest third record, unready rest. |
| `waiting_start_arm_drops_with_the_scene` | seam: scene-owned control press state drops on state change (state manager teardown); no fresh state-manager read | CONFIRMED | Seam: armed field is scene state; live chain `enter_screen`. |
| `waiting_confirm_arm_enters_the_state_hash` | seam: observability hash only (`EV_W_FACE` face state source) | CONFIRMED | Seam observability; not a runtime caller. |
| `click_without_staged_buttons_ignores_waiting` | no staged rects = no fallback geometry (shell click seam) | CONFIRMED | Seam: art-less click lands nowhere. |
| `master_paints_map_and_skill_buttons_that_a_guest_hides` | `FUN_004b4a00` master enables map/skill, `FUN_004b4d30` guest disables (`EV_W_ROLE`) | CONFIRMED | Role arm matches exe. |
| `master_map_arrow_click_cycles_the_room_word_and_queues_4002` | `FUN_004bb570` step/send `0xfa2` (`EV_W_MISC`); reserved stages `EV_STR_MAP` | CONFIRMED | Interior 7->8 cycle unaffected; outbox 4002 seam. |
| `tier1_map_arrows_step_the_room_word_only_for_the_master` | `FUN_004b81e0` master gate + cue 6 (`EV_W_DISP`); `FUN_004bb570` (`EV_W_MISC`) | CONFIRMED | Master steps/caption; guest no step but cue 6. |
| `skill_selector_clicks_cycle_owned_items_with_the_exe_wrap` | `FUN_004bb760` +0x35c wrap count (`EV_W_MISC`) | CONFIRMED | Wrap rule matches exe; wire fill OPEN as comment says. |
| `waiting_chrome_sweep_arms_no_hover_state` | negative hover not exe-pinned (existing OPEN) | OPEN DEVIATION | Kept OPEN; next step live hover sweep. |
| `waiting_start_press_fires_on_down_and_holds_on_release` | `FUN_0048c130` routes event 1/code 10 to owner primary vtable `+0x2c`; `CNormalWaiting` vtable `0x6499b4` has `+0x2c = FUN_004b22d0` (START `0x16202012`); `ev_74a4d29880ec0f396e361c28c75cb9788f476e16a37c33fbf2e65fa8bf061dd9`, `ev_366a159402331bfb5f194b4c85ac1cdad500c6f63ee5391d75f6f49356ed4e3f`, `ev_0d0b238131945d02b074d407f42d4288a200a6abc9e9f8267c22dfc4258e47bb`, `ev_19b808aba78bec9ee90aa2a7d86032108ecf8cfeda5dc87ebf29f249d407c26b` | CONFIRMED | START fires on pointer-down; release adds nothing. |
| `waiting_back_commits_on_release_inside_and_cancels_on_release_outside` | `FUN_0048c130` routes event 2/code 10 to owner primary vtable `+0x28`; `CNormalWaiting` vtable `0x6499b4` has `+0x28 = FUN_004b2540` -> `FUN_004b81e0` BACK `0x16200002`; release outside cancels; `ev_74a4d29880ec0f396e361c28c75cb9788f476e16a37c33fbf2e65fa8bf061dd9`, `ev_366a159402331bfb5f194b4c85ac1cdad500c6f63ee5391d75f6f49356ed4e3f`, `ev_0d0b238131945d02b074d407f42d4288a200a6abc9e9f8267c22dfc4258e47bb`, `ev_19b808aba78bec9ee90aa2a7d86032108ecf8cfeda5dc87ebf29f249d407c26b` | FIXED CODE | Added Waiting release-inside press gate; red: press left Waiting immediately, expected Waiting. |
| `waiting_ready_guest_press_arms_nothing_and_releases_clean` | READY arm `FUN_004b81e0` (`EV_W_DISP`), face `FUN_004b5850` (`EV_W_FACE`); session owns Ready | CONFIRMED | Comment refreshed with live chain and seam note. |
| `waiting_team_sweep_queues_4004_per_button_and_the_pair_when_unready` | `FUN_004b22d0` team gate/cue/4004/4008 (`EV_W_CORE`) | CONFIRMED | Matches master/ready gate. |
| `waiting_seat_clicks_name_occupied_rows_and_ignore_empty_ones` | `FUN_004b7c60`/`FUN_004b8b90` seat arms (`EV_W_CORE`) | WRONG TEST | Rewritten from false "land nowhere" claim: empty ignores, occupied names owner; renamed. |
| `waiting_chrome_clicks_reach_their_pinned_handlers_and_hold_the_scene` | dispatchers `FUN_004b81e0`/`FUN_004b2540`/`FUN_004b7c60` (`EV_W_DISP`, `EV_W_CORE`) | WRONG TEST | Rewritten from false "no handler" sweep: asserts wired state changes; renamed. |
| `effect_toggle_clicks_flip_the_flag_and_light_the_pressed_record` | `FUN_004b7c60` effect pair sets global, `FUN_0048c810` toggle (`EV_W_CORE`, `EV_W_PRESS`) | CONFIRMED | Flip/pressed record matches exe; default init from docs. |
| `chat_tabs_switch_the_outgoing_send_mode_without_clearing_received_rows` | `FUN_004b7c60` tab cases write `+0x298`, whisper clears `+0x18c` (`EV_W_CORE`) | CONFIRMED | Matches tab/whisper arm; list not filtered. |
| `messenger_lamp_alert_fades_and_the_messenger_button_resets_it` | `FUN_004c0690` 800ms start/stop, `FUN_0042f400`/`42f4f0` (`EV_W_MISC`); MESSENGER calls 0 (`EV_W_DISP`) | CONFIRMED | 800ms pulse + reset match exe; on-edge seam named. |
| `seat_state_icons_light_only_the_seat_whose_wire_bytes_arm_them` | `FUN_004b2e30` seat branches + `FUN_0052ac90` etc slots (`EV_W_CAP`, `EV_W_SEAT`) | CONFIRMED | NoGem/PC/Playing mapping matches fresh helper reads. |
| `own_seat_team_plate_uses_the_wire_team_layer_and_live_mode_hides_it` | `FUN_0052abd0` stores team, `FUN_0052a2b0` frame by mode `0x7789e6` (`EV_W_SEAT`) | CONFIRMED | Team layer and Live hide match exe. |
| `music_state_4037_and_progress_4039_leave_the_seat_chrome_dark` | 4037 `FUN_00559990`, 4039 `FUN_004b6620` store only (`EV_W_FACE`); no paint consumer | OPEN DEVIATION | Marked OPEN: negative paint capture-backed; next step control draw read. |
| `download_progress_4039_stores_per_seat_and_ignores_unknown_members` | `FUN_004b6620` `0xfc7` arm resolves `0x16015022+member`, writes `+0xa4` with no null check (`EV_W_FACE`, `EV_QA_SCORE`) | CONFIRMED | Pinned safe deviation: shell ignores out-of-range member 8 instead of dereferencing a missing control; not OPEN. |
| `acquire_music_4035_paints_the_local_seat_badge_and_bar` | `FUN_004ab330` case `0xfc3` sets `+0x504`/local refresh (`EV_W_LIVE`); badge ink capture-pinned | OPEN DEVIATION | Marked OPEN: badge/bar ink capture-pinned; next step control painter. |
| `waiting_stamp_arms_on_a_playing_peer_and_clears_after_five_seconds` | `FUN_004ba6c0` arms on peer playing-state 1, `FUN_004b9dc0` 5000 ms clear (`EV_W_ENTRY`, `EV_W_CAP`) | CONFIRMED | Arm condition and 5000 ms threshold match. |
| `change_title_and_emotion_presses_record_pinned_dialog_messages` | `FUN_004b2540` master `(4<<16)\|8`; `FUN_004b81e0` emotion `(0xb<<16)\|0x48` (`EV_W_DISP`; `EV_S_SEARCH_TITLE`) | CONFIRMED | Message words and master gate match. |
| `change_title_press_mounts_the_create_sheet_prefilled_for_the_master` | master `(4<<16)\|8` posts (`EV_W_DISP`); `FUN_004351e0` mode-8 seeds mode/key/title/password/flag/levels from `0x7789e4/9e6/954/994/d4..d7` (`EV_QA_CHANGE_OPEN`, `EV_PROC_CHANGE`) | CONFIRMED | Comments cite fresh ev IDs; seed fields match `for_change_title`. |
| `change_title_sheet_commit_stages_the_3000_room_info_body` | `FUN_00436360` `+0x238 == 8` arm builds 3000 body and stores only previous key + `0x7789e6`/`0x7789e4`, not title (`EV_QA_CHANGE_COMMIT`, `EV_PROC_CHANGE`) | CONFIRMED | Fixed code/test: mode-8 no longer copies edited title into `room_info.title`; test asserts old `"Jam"` and stored key/mode. |
| `instname_and_notice_stay_silent_while_their_open_sources_are_unpinned` | INSTNAME zero immediate / NOTICE content untraced (existing OPEN) | OPEN DEVIATION | Kept OPEN; next step caption source. |
| `waiting_dialog_up_routes_rows_and_holds_chrome` | dialog-first click order not static (existing OPEN) | OPEN DEVIATION | Kept OPEN; next step click owner order. |
| `local_random_selection_does_not_set_the_room_song_random_flag` | local selection `0x7789dc` vs room song `0x7789d8` (`EV_W_ROLE` entry/applier; `EV_W_CAP` caption) | CONFIRMED | Plain 4001 song keeps room random false. |
| `local_random_selection_inks_the_random_map_caption` | `FUN_004ad350` random branch centers Random (`EV_W_ROLE`; `EV_STR_RAND`) | CONFIRMED | Entry default inks Random. |
| `local_random_selection_lights_the_first_effect_card_record` | `FUN_004ad350` mounts Random bodies/starts animation (`EV_W_ROLE`); border split capture-pinned | OPEN DEVIATION | Marked OPEN: border record capture-pinned. |
| `the_picked_planet_family_inks_only_its_waiting_category_plate` | `FUN_004bcaa0` sets frame `DAT_0076fc38+1` (`EV_W_CAP`) | CONFIRMED | Added doc comment; family record 2 for EASY. |
| `guest_skill_covers_paint_their_first_record_after_the_arrows` | `FUN_004ae350`/`FUN_004b4d30` guest covers frame 1 (`EV_W_ROLE`) | CONFIRMED | Layer 0 cover matches exe. |
| `guest_skill_selected_covers_paint_layer_one_and_hide_the_third` | `FUN_004b4d30` kind-8 scan sets 2/2/0 (`EV_W_ROLE`) | CONFIRMED | Matches skill-selected branch. |
| `guest_without_a_super_manager_ring_paints_all_three_covers_layer_zero` | `FUN_004b4d30` no-kind-8 branch sets 1/1/1 (`EV_W_ROLE`) | CONFIRMED | Matches all-disabled branch. |
| `inactive_overlay_follows_the_waiting_state_role` | `FUN_004ae350` role 3 shows overlays, role 2 resets (`EV_W_ROLE`) | CONFIRMED | Matches role-state overlay. |
| `guest_entry_lights_own_team_button_record` | entry `FUN_004b06a0` -> `FUN_0048c890(code,1)` (`EV_W_CAP`, `EV_W_PRESS`); team byte `EV_W_SEAT` | CONFIRMED | Own team record 1 lit at entry. |
| `guest_team_press_lights_the_selected_team_button` | `FUN_004b22d0` gate/toggle (`EV_W_CORE`, `EV_W_PRESS`) | CONFIRMED | Press lights selected team record 1. |
| `waiting_back_button_ink_paints_only_its_rest_record` | no BACK frame setter found; capture-pinned rest plate | OPEN DEVIATION | Marked OPEN: capture-pinned; next step stopped-state frame read. |
| `waiting_paints_joined_members_with_ready_flags` | flat fallback rows/dot (ADR-0003); seat count `EV_W_CORE` | OPEN DEVIATION | Fallback presentation, not exe art. |
| `waiting_staged_seat_beats_room_avatar_fallback` | dual-source precedence shell rule; fallback not exe static | OPEN DEVIATION | Next step trace exe figure source per seat. |
| `waiting_avatar_slots_key_figures_by_seat` | seam: pure slot storage, 8-seat bound `EV_W_CORE` | CONFIRMED | Seam: storage guard only; index 8 ignored. |
| `stage_waiting_figures_without_decodable_archive_stages_nothing` | negative archive-decode path (existing OPEN) | OPEN DEVIATION | Kept OPEN; next step decoder error pin. |
| `join_restages_and_clears_stale_seat_figures` | seam: pure join hook clears/restages slots; live `set_joined_room` | CONFIRMED | Seam contract; real restage data OPEN elsewhere. |
| `waiting_without_room_paints_lobby_card` | flat fallback card (ADR-0003) | OPEN DEVIATION | Fallback presentation. |
| `chart_cover_path_maps_the_catalog_token_to_the_chart_file` | seam: pure parser path mapping; shipped-token data | CONFIRMED | Pure parser seam. |
| `cover_image_converts_jpeg_pixels_to_rgb555` | seam: pure RGB555 conversion | CONFIRMED | Pure math seam. |
| `selection_without_a_catalog_record_keeps_no_cover` | negative cover resolution (existing OPEN) | OPEN DEVIATION | Kept OPEN; next step exe cover reader. |
| `staged_catalog_and_selection_load_the_walked_cover` | shell/parser cover contract (existing OPEN DEVIATION) | OPEN DEVIATION | Kept OPEN; data-gated cover load. |
| `staged_pick_titles_the_bound_musicname_caption` | `FUN_004b2e30` sets MUSICNAME from catalog/room word (`EV_W_CAP`); shell pick caption seam | CONFIRMED | Fixed assert message; pick title matches room-named frame. |
| `staged_pick_leaves_the_musicname_plate_without_a_scrim` | negative scrim presentation (existing OPEN) | OPEN DEVIATION | Kept OPEN. |
| `staged_pick_inks_nothing_below_the_seat_grid` | negative readout panel (existing OPEN) | OPEN DEVIATION | Kept OPEN. |
| `staged_pick_badge_paints_the_level_frame_the_pick_names` | `FUN_004b2e30` `12*difficulty+1+speed` + `FUN_0042f870` subtracts 1 (`EV_W_CAP`, `EV_SEL_COMP`) | CONFIRMED | Formula and single-frame paint match exe. |
| `random_song_paints_the_ax_badge_frame` | `FUN_004b2e30` random flag sets `speed+0x25` (`EV_W_CAP`, `EV_W_ROLE`) | CONFIRMED | AX frame matches. |
| `random_song_inks_the_caption_in_yellow` | `FUN_004b2e30` yellow `0xffff00` + string VA `0x649848` (`EV_W_CAP`, `EV_STR_RAND`) | CONFIRMED | Yellow Random caption matches. |
| `an_ex_chart_above_level_three_paints_the_mx_badge_family` | `FUN_004b2e30` difficulty 0 + record level >3 adds `0x30` (`EV_W_CAP`) | CONFIRMED | MX family matches. |
| `room_without_a_song_paints_no_level_badge` | negative badge reset (existing OPEN); setter arg 0 hides | OPEN DEVIATION | Kept OPEN; next step exe reset frame read. |
| `speed_button_steps_the_mirrored_speed_and_repaints_the_badge` | `FUN_004b7c60` speed codes mirror/speed 0..11, no send (`EV_W_CORE`) | CONFIRMED | Mirror/badge matches; no 4000 send. |
| `speed_buttons_clamp_the_mirror_at_both_ends` | `FUN_004b7c60` floor 0 / ceiling 0xb (`EV_W_CORE`) | CONFIRMED | Clamp bounds match. |
| `key_mode_change_clears_stale_rows_and_resends_the_room_song` | `FUN_004ab330` case `0xbb9` clears select vectors, copies high nibble to `0x77980c`, sends 4000 (`EV_W_LIVE`, `EV_W_BYTES`) | CONFIRMED | Fixed address typo in comment; match exe arm. |
| `waiting_descriptor_keeps_the_two_3001_strings_and_five_raw_bytes` | seam: pure descriptor handoff; no painter | CONFIRMED | Seam: staging contract only. |
| `auto_pick_uses_the_room_key_mode_lane_count` | `FUN_004b42d0` key mode maps 0/1/2 ->3/5/7 lanes, queues 4000 (`EV_W_CAP`) | CONFIRMED | Lane mapping and send match. |
| `auto_pick_skips_rows_that_fail_the_pinned_filters` | `FUN_004b42d0` availability bit 8, difficulty bit table, level `==0` or `<=cap` (`EV_W_CAP`) | CONFIRMED | Filter conditions match. |
| `auto_pick_miss_arms_back_and_posts_the_notice` | `FUN_004b42d0` miss calls BACK `0x16200002` + notice `0x6498b0` (`EV_W_CAP`) | CONFIRMED | Miss arm matches. |
| `waiting_musicname_resolves_the_catalog_title` | `FUN_004b2e30` catalog title writer (`EV_W_CAP`); bare `M{id}` fallback shell presentation | OPEN DEVIATION | Bare-id fallback not statically traced; next step trace no-catalog caption. |
| `waiting_without_catalog_paints_art_without_rows` | no-data fallback path; synthetic corner art | OPEN DEVIATION | No-catalog path is shell fallback, not exe. |
| `select_text_layer_paints_nothing_over_the_seats` | negative text-over-seat presentation (existing OPEN) | OPEN DEVIATION | Kept OPEN. |
| `set_song_catalog_stages_select_songs` | seam: pure catalog staging fields | CONFIRMED | Seam data staging contract. |
| `waiting_captions_carry_catalog_bpm_and_inventory_counts` | BPM record `+20` read by `FUN_004bdfa0` (`EV_W_CAP`); inventory staging seam | CONFIRMED | BPM and staged counts contract. |
| `the_first_catalog_row_for_the_room_song_names_the_bpm_caption` | `FUN_004bdfa0` scans first matching id (`EV_W_CAP`) | CONFIRMED | First row wins. |
| `a_song_id_absent_from_the_catalog_paints_the_bpm_mismatch_default` | `FUN_004bdfa0` no-match default `-0-` (`EV_W_CAP`, `EV_STR_BPM`) | CONFIRMED | Mismatch/no-catalog both `-0-`. |
| `room_echo_keeps_the_staged_pick_on_bpm_and_speed_captions` | local pick vs room echo precedence not fresh-static | OPEN DEVIATION | Next step trace 4001 setter vs local select word. |
| `waiting_staged_captions_ink_their_rects` | caption rects/sources static (`EV_W_CAP`); scrim/ink pixels shell presentation | OPEN DEVIATION | Scrim presentation OPEN. |
| `a_catalog_level_inks_the_row_level_cell_instead_of_the_dash` | row level cell `FUN_00447630`/row builder from catalog words +24/+26/+28 (`EV_SEL_CORE`) | CONFIRMED | Level cell matches per-chart level. |
| `select_text_layer_inks_the_staged_slots_over_dialog_art` | slot rendering regression with staged dialog; no exe runtime claim | CONFIRMED | Shell text-layer composition regression. |
| `select_text_layer_counts_rows_without_a_catalog` | no-catalog fallback path | OPEN DEVIATION | Fallback path not exe. |
| `select_row_checkbox_frames_follow_checked_tab_and_empty_band` | `FUN_00527610` case 0 frame 2/3, case 1 frame 3, `FUN_00527420` empty clear (`EV_SEL_ROW`, `EV_SEL_CORE`) | CONFIRMED | Frames/gates match fresh row painter. |
| `select_row_icon_frames_follow_label_difficulty_download_and_rank` | `FUN_00527610` cases 2/3/7/8/9/10 + `FUN_00527420` (`EV_SEL_ROW`, `EV_SEL_CORE`) | CONFIRMED | Icon frames match fresh row painter. |
| `select_structure_stays_hidden_without_dialog_art` | negative art-less structure (existing OPEN) | OPEN DEVIATION | Kept OPEN. |
| `waiting_idle_pulse_arms_while_a_seat_figure_shows` | shell idle pulse presentation; no exe animation static | OPEN DEVIATION | Next step exe pulse timer read/capture. |
| `waiting_confirm_hit_needs_staged_buttons` | seam: no staged rect = no hit; role id `EV_W_ROLE` | CONFIRMED | Seam hit-test contract. |
| `team_select_ready_master_queues_4004_only_and_unready_queues_the_pair` | `FUN_004b22d0` gate (`EV_W_CORE`) | CONFIRMED | Ready master 4004 only; unready pair. |
| `click_staged_team_button_queues_4004_only_for_the_ready_master` | `FUN_004b22d0` + `FUN_0048c810` (`EV_W_CORE`, `EV_W_PRESS`) | CONFIRMED | Staged team click matches. |
| `waiting_hand_session_joins_team_readies_and_starts` | team arm `EV_W_CORE`, start gate `EV_W_CORE`/`EV_W_DISP`; offline walk seam | CONFIRMED | Hand-session path matches. |
| `team_select_without_room_lights_only` | seam: no joined room only local highlight; no wire target | CONFIRMED | Seam no-room branch. |
| `team_broadcast_guards_slot_below_eight` | slot bound 8 seats (`EV_W_CORE`) | CONFIRMED | Slot 8 rejected. |
| `a_chosung_index_click_keeps_only_songs_with_that_korean_initial` | `FUN_00444630` `code-0x27200058` key filter (`EV_SEL_CORE`) | CONFIRMED | Keyed filter matches fresh read. |
| `a_mode_switch_click_paints_the_random_panel_instead_of_the_level_buttons` | `FUN_0044f8a0` mode sync/panel arms (`EV_SEL_ROW`, `EV_SEL_CORE`) | CONFIRMED | Mode gate matches exe sync. |
| `a_help_button_click_shows_its_guide_sheet_and_hides_the_other` | help arm `0x441a06` (`EV_S_SEARCH_HELP`) + `FUN_004419f0` helper | CONFIRMED | Help sheet toggles match. |
| `a_playlist_tab_click_switches_the_row_source_and_resets_the_pager` | `FUN_0043e1f0` tab arms clear page/selected, rebuild (`EV_SEL_CORE`) | CONFIRMED | Tab switch/reset matches fresh. |
| `a_pager_press_moves_the_result_page_and_inks_the_new_caption` | `FUN_0043e1f0` LEFT/RIGHT page clamp (`EV_SEL_CORE`) | CONFIRMED | Pager clamp matches fresh. |
| `a_search_submit_narrows_the_table_by_title_or_artist` | `FUN_0043e9b0` search field/submit arms (`EV_SEL_CORE`); row filter shell | CONFIRMED | Search column/submit matches. |
| `picked_select_row_keeps_the_normal_title_ink` | `FUN_0044e1a0` sets picked flag `+0x630`, calls `FUN_004f87f0`, writes no row/text color; `FUN_00527610` title color `+0x74` applies to every row; `ev_1452ab67f6e0a1d85d2ac643e15f709654ee076a1ea9f68f7620ae4f51e0a712`, `ev_2e9b01038a09af16f9cdfe9d4e0842cb9fc2c3413f972c3d8717d9ae07b71139` | FIXED CODE | Removed orange picked-row title override; test now asserts `selected_music` equals the clicked row before the ink checks; red: picked title had no white ink. |
| `click_staged_select_row_commits_song_and_queues_4000` | row pick `FUN_0044e1a0` (`EV_SEL_COMP`); outbox 4000 seam | CONFIRMED | Dialog row click commits/queues; outbox seam. |
| `uninstalled_song_row_shows_the_notice_and_refuses_the_pick` | §3 refusal arm/notice VA 0x645ae0 not fresh-read | OPEN DEVIATION | Next step fresh read refusal arm/notice bytes. |
| `a_promoted_chart_makes_its_dialog_row_selectable_again` | shell download temp-promote path; no exe static read | OPEN DEVIATION | Next step trace exe download promote. |
| `select_notice_caption_inks_over_the_dialog_status_line` | notice caption presentation/status line; same §3 source not fresh | OPEN DEVIATION | Next step notice source + render read. |
| `select_row_click_without_master_or_art_commits_nothing` | non-master drop static (`FUN_004b2540`, `EV_W_DISP`); art-less negative OPEN | OPEN DEVIATION | Kept OPEN; mixed role/art-less claim. |
| `waiting_hand_session_picks_song_then_starts` | row pick `EV_SEL_COMP`, start gate `EV_W_CORE` | CONFIRMED | Pick then start Loading matches. |
| `tier0_waiting_start_press_cues_slot_0x20_before_the_gate` | `FUN_004b22d0` cue `0x20` after transfer gate, before gate (`EV_W_CORE`) | CONFIRMED | Cue order matches exe. |
| `tier0_waiting_start_with_a_download_standing_cues_no_effect` | `FUN_004b22d0` transfer word arm returns before cue (`EV_W_CORE`) | CONFIRMED | No cue on standing download. |
| `waiting_back_and_guest_map_arrow_cue_their_slots` | `FUN_004b81e0` back cue `0x23`, map cue 6 either role (`EV_W_DISP`) | CONFIRMED | Cues match exe; guest no cycle. |
| `waiting_back_refused_while_a_transfer_stands` | `FUN_004b81e0` checks `+0x504`; `FUN_004ab330` case fc3 sets it (`EV_W_DISP`, `EV_W_LIVE`) | CONFIRMED | Refusal notice/no send matches. |
| `waiting_team_press_gates_on_the_master_and_ready_bytes` | `FUN_004b22d0` guest ready relight arm (`EV_W_CORE`) | CONFIRMED | Gate matches exe. |
| `set_member_ready_marks_seats_in_place` | seam: pure room member ready update, no rebuild; ready field `EV_W_FACE` | CONFIRMED | Seam state update. |
| `scene_art_backs_waiting_seats` | staged art + fallback ready dot presentation | OPEN DEVIATION | Fallback/synthetic composition. |
| `waiting_chat_starts_empty` | scene entry resets chat list `FUN_004ba6c0`->`FUN_00511ce0` (`EV_W_ENTRY`) | CONFIRMED | Empty start matches. |
| `waiting_chat_history_bounds_to_one_hundred_rows` | waiting history keeps the newest 100 rows, the exe chat ring `FUN_00510730` (100-slot rings at `rows % 100`; `ev_8b8c1ae7eaa400374b02f775e67944947c3b797a568c26dfcf3c835645431c9f`), reached by Waiting append caller `FUN_004bb6c0` (lookup `0x1680002b`, then `FUN_00510730`; fresh `ev_a5f7efdcc0162e8a34a1e5522e6abfead323994e59e22c886b43d3d5fb23daae`) | WRONG CODE | NEW guard for fixed bound 50 -> 100: 105 pushes keep line5..line104. |
| `pushing_a_user_message_stages_one_chat_row` | seam: pure 3012 row staging | CONFIRMED | Seam chat storage contract. |
| `pushing_an_admin_message_marks_the_row` | seam: pure 3013 admin row staging | CONFIRMED | Seam chat storage contract. |
| `joining_a_room_clears_chat_history_and_draft` | entry reset list/draft (`EV_W_ENTRY` 4ba6c0 `+0x298`/list reset) | CONFIRMED | Join clears history/draft. |
| `waiting_draft_parses_whisper_the_same_way` | slash literals not fresh-read this pass | OPEN DEVIATION | Next step fresh read slash literal table. |
| `chat_cluster_pins_drafts_history_and_slash_outputs_hash` | seam: golden internal hash; no exe static claim | CONFIRMED | Seam observability regression. |
| `waiting_confirm_with_a_help_draft_consumes_without_starting` | seam: slash help consumes draft locally, no 4010 | CONFIRMED | Seam slash-help routing. |
| `waiting_paints_live_chat_rows_without_staged_art` | fallback chat row painting (no staged art) | OPEN DEVIATION | Fallback presentation. |
| `waiting_without_packets_paints_no_chat_history` | negative no-packet history (existing OPEN) | OPEN DEVIATION | Kept OPEN. |
| `typing_appends_to_the_draft_only_while_waiting` | seam: `ScreenGame::text_input` routes only Waiting; added doc comment | CONFIRMED | Seam input routing. |
| `typing_ignores_control_characters` | `FUN_00518230` WM_CHAR -> `FUN_00519a00` appends only when `param_1 > 0x1f` (backspace `8` separate); `0x7f` passes; `ev_3d47ff8fdcef8cca9afe12884badbc181503b010b69e783d890091330dd19711` | FIXED CODE | Replaced `char::is_control` with `> 0x1f`; red: DEL `0x7f` dropped vs kept. |
| `typing_stops_at_fifty_characters` | cap 50 not fresh-static | OPEN DEVIATION | Next step exe edit max read. |
| `staging_an_overlong_line_truncates_to_fifty_characters` | cap 50 not fresh-static | OPEN DEVIATION | Next step exe edit max read. |
| `backspace_erases_one_character_only_while_waiting` | Unicode char delete vs exe CP949 byte/char editing untraced | OPEN DEVIATION | Next step exe edit backspace semantics. |
| `confirm_with_a_draft_sends_and_stays_in_waiting` | negative chat send path (existing OPEN) | OPEN DEVIATION | Kept OPEN. |
| `confirm_with_an_empty_draft_advances_to_loading` | offline walk seam; empty-draft Confirm advances state graph | CONFIRMED | Seam offline walk. |
| `waiting_non_master_hides_select_but_keeps_bpm` | guest role disables MUSELECT/keeps BPM cover+caption (`EV_W_ROLE`, `EV_W_CAP`) | CONFIRMED | Guest role gate matches. |
| `waiting_non_master_confirm_stays_in_waiting` | guest arm `FUN_004b4d30` disables START `0x16202012`; master `FUN_004b4a00` enables it (`EV_QA_ROLE_GUEST`, `EV_QA_ROLE_MASTER`) | CONFIRMED | Removed OPEN marker; added doc comment/evidence and staged guest START click plus Confirm stay in Waiting. |
| `guest_force_advance_reaches_loading_on_broadcast` | seam: 4011 broadcast advance path; no fresh static read | CONFIRMED | Seam session advance. |
| `force_advance_refuses_master_who_keeps_the_confirm_gate` | seam: master keeps Confirm gate | CONFIRMED | Seam logic. |
| `force_advance_refuses_the_offline_walk` | seam: offline no-room guard | CONFIRMED | Seam logic. |
| `force_advance_holds_while_a_draft_is_pending` | seam: draft peek holds advance | CONFIRMED | Seam logic. |
| `force_advance_refuses_other_screens` | seam: screen guard | CONFIRMED | Seam logic. |
| `waiting_all_peers_ready_ignores_vacant_and_locked_peers` | `FUN_004b5560` occupied marker/ready byte loop (`EV_W_CORE`) | CONFIRMED | Vacant/locked ignored. |
| `waiting_guest_never_can_start_even_with_all_peers_ready` | guest START disabled (`EV_W_ROLE`) | CONFIRMED | Guest can_start false. |
| `waiting_master_start_needs_every_peer_ready` | `FUN_004b5560` -1 arm (`EV_W_CORE`) | CONFIRMED | Unready peer blocks; ready passes. |
| `wire_waiting_captions_ink_the_staged_notice_line` | seam: caption stage contract; painter reads notice | CONFIRMED | Seam caption staging. |
| `kick_caption_interpolates_the_staged_nickname_into_the_pinned_template` | seam: pure template builder | CONFIRMED | Seam string builder; wire caller pinned elsewhere. |
| `start_gate_asks_for_the_music_when_a_peer_lacks_the_room_song` | `FUN_004b5560` state 1 -> -2; `FUN_004b22d0` sends `0xfc2` (`EV_W_CORE`) | CONFIRMED | MusicMissing -> AcquireMusic matches. |
| `start_gate_tests_readiness_before_the_team_and_music_arms` | `FUN_004b5560` order -1, team -5, music (`EV_W_CORE`) | CONFIRMED | Order matches fresh read. |
| `start_gate_reads_the_team_shape_like_the_exe` | `FUN_004b5560` team histogram/equal teams (`EV_W_CORE`) | CONFIRMED | Team shape matches. |
| `start_click_during_a_download_only_rearms_the_face` | `FUN_004b22d0` `in_ECX[0x141]` arm re-arms face, no send (`EV_W_CORE`, `EV_W_PRESS`) | CONFIRMED | Standing transfer re-arms only. |
| `a_missing_room_song_announces_no_music_state` | negative NoMusic announcement assumption (existing OPEN) | OPEN DEVIATION | Kept OPEN; next step static/no-music source. |
| `sort_color_button_selects_the_label_column` | dispatcher case (column 0) `EV_S_SEARCH_SORT`/`EV_SEL_CORE`; `FUN_0043c6d0` | CONFIRMED | Column mapping matches; comment updated. |
| `sort_diff_button_selects_the_difficulty_column` | case 0x2720003c -> column 1 (`EV_SEL_CORE`) | CONFIRMED | Column mapping matches. |
| `sort_title_button_selects_the_title_column` | case 0x2720003d -> column 2, `FUN_0043c720` (`EV_SEL_CORE`) | CONFIRMED | Column mapping matches. |
| `sort_artist_button_selects_the_artist_column` | case 0x2720003e -> column 3, `FUN_0043c930` (`EV_SEL_CORE`) | CONFIRMED | Column mapping matches. |
| `sort_diff_level_button_selects_the_chart_level_column` | case 0x2720003f -> column 4, `FUN_0043cc20` (`EV_SEL_CORE`) | CONFIRMED | Column mapping matches. |
| `sort_isdown_button_selects_the_downloaded_column` | case 0x27200040 -> column 5, `FUN_0043cd00` (`EV_SEL_CORE`) | CONFIRMED | Column mapping matches. |
| `sort_rank_button_orders_staged_rows_by_rank` | `FUN_0043cda0` rank `+0x21c`, case `0x27200041` (`EV_SEL_CORE`) | CONFIRMED | Rank sort matches fresh. |
| `repeated_sort_press_reverses_only_the_pressed_column` | `FUN_0044e4d0` direction table, per-column dwords (`EV_SEL_CORE`, `EV_SEL_ASM`) | CONFIRMED | Reversal matches; direction table is dword stride. |
| `check_all_button_marks_every_result_row` | `FUN_0044ac50` set arm (`EV_SEL_COMP`) | CONFIRMED | All installed rows checked. |
| `check_all_button_clears_the_second_time` | `FUN_0044ac50` latch toggle (`EV_SEL_COMP`) | CONFIRMED | Second press clears. |
| `tier1_check_all_marks_only_installed_result_rows` | `FUN_0044ac50` `+0x218` gate and dialog latch `+0x1a4` (`EV_SEL_COMP`) | WRONG CODE | Fixed CHECKALL latch in `ScreenGame`; extended test with second press clear. |
| `remove_all_button_clears_checks_and_the_staged_playlist` | `FUN_0044d500` clears checks/checklist/page (`EV_SEL_COMP`) | CONFIRMED | Matches fresh. |
| `sort_new_button_orders_zero_dates_by_row_id` | `FUN_0043ce30` zero date/id descending (`EV_SEL_COMP`) | CONFIRMED | Order matches. |
| `sort_title_compares_three_bytes_then_difficulty` | `FUN_0043c720` 3 signed bytes then `+0x210` (`EV_SEL_COMP`, `EV_SEL_ASM`) | CONFIRMED | Order matches. |
| `sort_press_on_an_empty_result_list_keeps_the_direction_flag` | `FUN_0044e4d0` returns before toggle on zero count (`EV_SEL_CORE`) | CONFIRMED | Empty list keeps flag. |
| `sort_isdown_ties_break_by_the_title_columns_direction` | `FUN_0043cd00` equal arm calls `FUN_0043c720` (`EV_SEL_COMP`, `EV_SEL_ASM`) | CONFIRMED | Title direction tie-break matches. |
| `sort_new_button_orders_rows_by_the_exe_date_bytes` | `FUN_0043ce30` bytes `+0x230/+0x232/+0x234`, id (`EV_SEL_COMP`) | CONFIRMED | Date byte order matches; live source OPEN note. |
| `select_random_all_press_pins_the_latch_and_mask_words` | `FUN_0043e9b0` ALL arm jump table/latch `+0x1b8` (`EV_SEL_CORE`) | CONFIRMED | Four codes/mask/latch match. |
| `random_all_button_sets_all_four_difficulty_bits` | `FUN_0043e9b0` ALL set arm (`EV_SEL_CORE`); `FUN_004500d0` (`EV_W_ENTRY`) | CONFIRMED | None on -> all four on. |
| `random_all_button_clears_all_four_bits_when_they_were_set` | ALL clear/inverted latch (`EV_SEL_CORE`, `EV_W_ENTRY`) | CONFIRMED | All on -> clears and latch true. |
| `random_all_button_clears_a_mixed_mask_instead_of_completing_it` | ALL scan stops at first on (`EV_SEL_CORE`) | CONFIRMED | Mixed mask clears. |
| `random_all_button_keeps_the_mask_when_the_difficulty_controls_are_not_staged` | ALL skips missing controls, latch alternates (`EV_SEL_CORE`) | CONFIRMED | Missing-control skip matches. |
| `random_easy_button_toggles_only_bit_zero` | dispatcher case `0x2720104f` bit 1 (`EV_SEL_CORE`) | CONFIRMED | Bit 0 toggle matches. |
| `random_intermediate_button_toggles_only_bit_one` | case `0x27201050` bit 2 (`EV_SEL_CORE`) | CONFIRMED | Bit 1 toggle matches. |
| `random_high_button_toggles_only_bit_two` | case `0x27201051` bit 4 (`EV_SEL_CORE`) | CONFIRMED | Bit 2 toggle matches. |
| `random_highest_button_toggles_only_bit_three` | case `0x27201052` bit 8 (`EV_SEL_CORE`) | CONFIRMED | Bit 3 toggle matches. |
| `new_special_button_copies_group_one_rows_into_the_playlist` | `FUN_004515a0` scans catalog `+0x148 == 1` (`EV_SEL_ROW`, `EV_SEL_CORE`; site `EV_S_SEARCH_NEW`) | CONFIRMED | Group predicate/copy matches fresh. |
| `special1_button_copies_only_rows_with_the_exe_artist_name` | `FUN_00451c80` compares `+0x10c` with VA `0x645a3c` (`EV_SEL_CORE`, `EV_STR_ART`) | CONFIRMED | Artist string and copy match. |
| `waiting_seat_press_from_snapshot_stages_the_row_owner_as_whisper_target` | `FUN_004b7c60` seat arm (`EV_W_CORE`) | CONFIRMED | Seat press names owner target. |
| `tier1_extend1_click_names_the_guest_seat_zero_whisper_target` | `FUN_004b7c60` inclusive lower bound / `FUN_004b8b90` (`EV_W_CORE`) | CONFIRMED | EXTEND1 maps slot 0. |
| `tier1_waiting_chat_scroll_arrows_move_the_painted_rows` | `FUN_004b9a10`/`4b9a60` notify, `FUN_0050fcc0` clamp, `FUN_0050ebf0`/`50ec20` step (`EV_W_CORE`, `EV_W_SCROLL`) | CONFIRMED | 17-row step and clamps match fresh reads. |
| `an_out_of_range_channel_family_index_stages_no_category_record` | seam: checked family constructor 0..2; exe family `DAT_0076fc38` (`EV_W_CAP`) | OPEN DEVIATION | Existing OPEN marker kept; seam constructor bounds only. |

## OPEN deviations and next evidence steps

- **Capture-pinned presentation** (`select_row_ink...`, `text_layer...`,
  `local_random_selection_lights...`, `waiting_back_button_ink...`,
  `a_master_sees_the_song_button...`, `a_promoted_master_inks_bright_random_arrows`,
  `waiting_staged_captions...`, `waiting_paints_live_chat_rows...`,
  `select_text_layer...`, `waiting_idle_pulse...`, `waiting_staged_seat_beats...`): next step is a
  stopped-state exe read of the per-record frame setter or a qualified frame
  pair; no exe parity is claimed.
- **Dialog frame stand-in** (`tier0_ime...` and rendered A/B crops):
  static style-6 record mapping is pinned in `dialog_frame.rs`; rendered
  hover/press crops and cross-platform IME host validation stay OPEN.
- **Fallback presentation** (`waiting_paints_joined_members...`,
  `waiting_without_room...`, `scene_art_backs_waiting_seats`,
  `waiting_shows_ready_dot...`, `waiting_layers_seats_over_staged_art`,
  `waiting_without_catalog...`, `select_text_layer_counts_rows...`):
  ADR-0003 no-archive fallbacks; next step native frame with staged art.
- **Archive/art staging invariants** (`waiting_layers...` backdrop record,
  `waiting_top_buttons...`, `waiting_real_art...`):
  next step read the loader pairing wrapper and the `State_Waiting.ojs`
  role-record setter.
- **Wire/audio/select MODEL gaps**:
  - 4037/4039 paint consumer (`music_state_4037...`, `download_progress_4039...`):
    next step resolve control `+0xa4` draw method or stopped-state watch;
    exe 4039 arm has no null guard for member 8.
  - 4035 local badge ink (`acquire_music_4035...`): next step control painter.
  - `waiting_musicname_resolves...` bare-id/echo captions (`room_echo_keeps...`,
    `waiting_musicname_resolves...`): next step trace shared song word and
    no-catalog caption.
  - song refusal/promote notices (`uninstalled_song_row...`,
    `select_notice_caption...`, `a_promoted_chart...`): next step fresh read
    refusal arm/notice VA `0x645ae0` and promote path.
  - chat input model (`typing_stops_at_fifty...`, `staging_an_overlong...`,
    `backspace_erases...`, `waiting_draft_parses...`): next step exe edit
    max/backspace and slash literal table reads (`> 0x1f` filter is closed).
  - Exiting negative/route tests (`waiting_chrome_sweep...`,
    `waiting_dialog_up...`, `a_missing_room_song...`,
    `confirm_with_a_draft...`, `waiting_without_packets...`,
    `instname_and_notice...`, `select_row_click_without...`,
    `select_structure_stays...`, `room_without_a_song...`,
    `staged_pick_leaves...`, `staged_pick_inks...`,
    `selection_without...`, `stage_waiting_figures...`,
    `an_out_of_range...`): each retains its OPEN comment with the next
    evidence step named there.
  - `result_retries_to_waiting...`, `waiting_backs_out...`,
    `loading_back_returns...`: exe transition edges not statically traced;
    next step trace state manager edges.

## Counts

| scope | assigned | CONFIRMED | WRONG TEST | WRONG CODE | FIXED CODE | OPEN DEVIATION |
|---|---:|---:|---:|---:|---:|---:|
| `src/screens/select_paint.rs` | 6 | 2 | 0 | 0 | 0 | 4 |
| `src/screens/paint/waiting.rs` | 1 | 1 | 0 | 0 | 0 | 0 |
| `src/screens/game/chat.rs` | 4 | 3 | 0 | 0 | 0 | 1 |
| `src/screens/game/dialog_frame.rs` | 6 | 5 | 0 | 0 | 1 | 0 |
| `tests/real_art.rs` | 4 | 2 | 0 | 0 | 0 | 2 |
| `tests/scenes.rs` | 5 | 0 | 0 | 0 | 0 | 5 |
| `src/screens/game/mod.rs` | 204 | 152 | 4 | 3 | 5 | 40 |
| **total** | **230** | **165** | **4** | **3** | **6** | **52** |
