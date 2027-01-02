# Playing test audit — art, chrome, controls, clock, flow (47 tests)

Scope: the assigned Playing art/chrome tests in
`crates/o2jam-shell/src/screens/paint/playing_chrome.rs` (12),
`crates/o2jam-shell/src/playing_controls.rs` (3),
`crates/o2jam-shell/src/song_clock_replay.rs` (8),
`crates/o2jam-shell/tests/real_art.rs` (8),
`crates/o2jam-shell/tests/scenes.rs` (7) and
`crates/o2jam-shell/src/avatar.rs` (9).
Fresh REA reads against `OTwo.exe` 7.55 sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(base `0x400000`; file offset = VA − `0x400000`).

Evidence legend (fresh reads this audit):

- `EV_CHROME` = `ev_3d1499d8c4ceb95eeb89ecddf416551caf14590320d2e9cd0983ef9ece74d698` (`FUN_004e01d0` level, `FUN_004e0350` nickname, `FUN_004e0490` plate + sign, `FUN_004e00d0` shadow, `FUN_004e1470` rank, `FUN_004e08b0` emblems, `FUN_004ec700` caption/event switch, `FUN_004e11d0`/`FUN_004e12a0` popup templates)
- `EV_CHROME_ASM` = `ev_6ba2bbe1c90269c84d88ee7c979a1f5242539d9c311e98a1578cd70e7540ea7e` (`FUN_004ec700` assembly: `0x4ed00a`/`0x4ed061`/`0x4ed06a` length arms)
- `EV_BUILDER` = `ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8` (`FUN_004da630` seat builder, `FUN_0052b9b0` avatar blit, `FUN_0041df80` anchor add, `FUN_00421690` layer-3 half-average, `FUN_004e0b00`/`FUN_004e0bf0` OHM/JAM arms, `FUN_0050ddf0` control walker, `FUN_0042f5a0`/`FUN_00430130`/`FUN_00430210`/`FUN_0042f040` sprite-player control)
- `EV_PARTS` = `ev_05e182595c94e8fe3449aa65c6315cbdc882a77d0f61b2b7e2f3324bc2099362` (`FUN_0041e180` frame record pointer, `FUN_004e07b0`, `FUN_004e0ff0`)
- `EV_PAINT` = `ev_da4f4cc21bc03c7e034696d90764709700c880856d2364163c1ab37ba6230b5e` (`FUN_004e5d90` network Playing builder, `FUN_004e7850` team applier, `FUN_004ed650` solo Playing builder, `FUN_004f1140`)
- `EV_APP` = `ev_fb117f88015988db940fe699f47ea40ee453df6c21e4ae6c830ce3ffcd6b1f17` (`FUN_004e7850`/`FUN_004ee600` `_`-name appliers, `FUN_004dc750`/`FUN_004dcab0` backdrop staging, `FUN_00548450` bnd loader, `FUN_00548640` ordinal rect pairing, `FUN_004de400` Playing event switch, `FUN_004e9030` paint loop)
- `EV_CLOCK` = `ev_5c4d7cfbf69e12e6b78d529d63fd01d215d615b60ab56a7a476f94bf34c3632a` (`FUN_00575d70` song clock, `FUN_0057a240` tick→ms, `FUN_0042ee70` image-control ctor, `FUN_0042f870` frame setter, `FUN_004ef920` BP fill arm)
- `EV_STR` = `ev_543bd6190c6f6f68931e82834bbcd91f59a656e3f33bc347ad8e856ec55c84bc` (string literals: `Playing1.opi` `0x643864`, `Avatar_Info.bnd` `0x64ab9c`, `Map_Avatar.bnd` `0x64abac`, `State_Playing_network.bnd` `0x64b080`)
- `EV_DRAW` = `ev_9c00f0a8c386813a28300b4a959af54e611f5cb1f1a3d4035ffb1a5f5355207b` (`FUN_0056eca0` note head, `FUN_0056b730` note blit, `FUN_0056e170` draw switch, `FUN_00578110` long-note tick stepper)
- `EV_SWEEP_07F` = `ev_0c6460132bb117074aecbea0988272d75356d83ab24be6002176cbfdd8f78b19` (no immediate `0x1b50007f` among 622,326 instructions)
- `EV_SWEEP_073` = `ev_433124d3068a3572634dad3c93c1d389b15ca8ce479c74425c7e7d6b9b2fbe9c` (no immediate `0x1b500073`)
- `EV_SWEEP_004` = `ev_f2dab62e9c10d00a9136ce2c29d95273a5906bee85e8ebae3408385406f1e6a9` (no immediate `0x1b500004`)
- `EV_CALLERS` = `ev_f5631b46197b58da0b9207c839e5614d292eabdf40dbc8b7c7ec559075b0793d`, `ev_ace98263070d51d7a2f971a7e86001eb3688b7ea184008c06156ff717951947a` (Ghidra records no direct callers of `FUN_004ee600`/`FUN_004e7850`; indirect dispatch unknown)

## Key static finding (FIXED CODE)

`FUN_004da630` (file `0xda630`, `EV_BUILDER`) loads `Map_Avatar.bnd`
into the state (first loop) and `Avatar_Info.bnd` second. In the
second loop it copies the packed `Map_Avatar.bnd` record (ordinal
`local_140`, `0x10` stride) and passes its **left/top** (`iVar1`,
`iVar2`) as the x/y origin to every per-seat painter:
`FUN_004e00d0` (shadow, minus the sprite anchor), `FUN_004e01d0`
(level), `FUN_004e0350` (nickname), `FUN_004e0490` (plate/sign),
`FUN_004e07b0`, `FUN_004e0b00`/`FUN_004e0bf0` (OHM/JAM),
`FUN_004e11d0`/`FUN_004e12a0` (popup), `FUN_004e1470` (rank).
Each painter reads its own template from `Avatar_Info.bnd` (`+0x36c`).
The shell used `avatar_info[packed]` (a template record) as the
origin for level, nickname, nickname plate, rank, popup bubbles and
avatar animations. Fixed at root cause in
`paint_playing_slot_chrome`, `paint_playing_chat_bubbles`,
`paint_playing_avatar_animations` and the `ScreenGame::paint_playing`
call sites; the five affected tests now derive their expected boxes
from `MAP[0]`.

## `playing_chrome.rs` (12)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `nickname_chrome_inks_only_the_occupied_seat` | `FUN_004e0350` file `0xe0350` (Avatar_Info +0x10 offset by `FUN_004da630` Map origin), `EV_CHROME`, `EV_BUILDER` | FIXED CODE | Code now uses `map_avatar[packed]` origin; test box uses `MAP[0]` and an in-frame `other_box`. |
| `level_chrome_inks_only_the_occupied_seat` | `FUN_004e01d0` file `0xe01d0` (record 0 + Map origin, `Lv.%d`), `EV_CHROME`, `EV_BUILDER` | FIXED CODE | Same origin fix; test box uses `MAP[0]`; comment cites fresh IDs + `ScreenGame::paint_playing -> paint_playing_slot_chrome`. |
| `shadow_chrome_inks_only_the_occupied_seat` | `FUN_004e00d0` file `0xe00d0` (record 3 + Map origin − anchor; mode 2/layer 3), `EV_CHROME`, `EV_BUILDER` | CONFIRMED | Code already used Map origin; `other_box` moved from off-frame x=828 to in-frame (10,500); comment refreshed. |
| `nickname_plate_chrome_inks_only_the_occupied_seat` | `FUN_004e0490` file `0xe0490` (record 2 + Map origin), `EV_CHROME` | FIXED CODE | Same origin fix; test box uses `MAP[0]`. |
| `sign_chrome_inks_only_the_occupied_seat` | `FUN_004e0490` file `0xe0490`: x = nickname text rect width + 500, y = wire seat × 0x28 + 0xbe, `EV_CHROME` | CONFIRMED | Comment refreshed (wire-seat index is `param_1` from `FUN_004da630`); test box unchanged except `other_box`. |
| `rank_chrome_inks_only_the_occupied_seat` | `FUN_004e1470` file `0xe1470` (record 9 + Map origin, text `(-0x30,+0x1a)`), `EV_CHROME` | FIXED CODE | Same origin fix; test box uses `MAP[0]`. |
| `unreferenced_emblem_templates_have_no_geometry_in_the_ten_record_sheet` | `FUN_004e08b0` file `0xe08b0` reads +0xa0/+0xb0/+0xc0; no direct caller in `FUN_004da630`, `EV_CHROME`, `EV_BUILDER` | CONFIRMED | Comment states OPEN emblem arm + next evidence step; seam-only bounds check. |
| `playing_chat_bubble_line_uses_the_exe_byte_length_arms` | `FUN_004ec700` file `0xec700`: `0x4ed00a` <=12 → +0x29c; `0x4ed061` 13 → +0x2dc; `0x4ed06a` 14..24 → +0x2bc; else +0x2dc, `EV_CHROME`, `EV_CHROME_ASM` | CONFIRMED | Comment refreshed with assembly arms; seam: pure branch table. |
| `playing_chat_bubble_inks_only_the_speaking_seats_rects` | `FUN_004e11d0`/`FUN_004e12a0` records 5..8 (+0x50/+0x60/+0x70/+0x80, shifts `-0x5a`, `(+10,+4)`) offset by Map origin from `FUN_004da630`, `EV_CHROME`, `EV_BUILDER` | FIXED CODE | Bubbles take `map_avatar` now; test passes `MAP` and uses `MAP[0]`. |
| `avatar_chrome_uses_the_occupied_seats_map_rect` | `FUN_004da630` first loop stores packed Map rect left/top at +0x1e4/+0x1e8, `EV_BUILDER` | CONFIRMED | Comment refreshed. |
| `avatar_paints_at_stored_origin_plus_one_plus_anchor` | `FUN_0052b9b0` blits at `+0x1e4+1`/`+0x1e8`, `FUN_0041df80` adds anchor shorts, `EV_BUILDER` | CONFIRMED | Comment refreshed; (318,181) claim holds. |
| `shadow_art_paints_at_map_plus_template_for_the_occupied_seat` | `FUN_004e00d0` mode 2/layer 3, `FUN_00421690` `((src&mask)>>1)+((dst&mask)>>1)` with mask `0x7bde` when `FUN_00415cc0() == 0xf` else `0xf7de`, `EV_CHROME`, `EV_BUILDER` | CONFIRMED | Comment refreshed with kernel and conditional mask. |

## `playing_controls.rs` (3)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `rest_hidden_rows_match_the_matched_capture` | `0x1B500002`/`0x1B50000F` created by `FUN_004ed650` (`EV_PAINT`); `0x1B500073` no immediate (`EV_SWEEP_073`) | OPEN DEVIATION | Rows are capture-pinned; comment marked OPEN with next step (visibility word trace + stopped-state watch). |
| `gauge_rows_carry_their_fill_arms` | BP `0x1B500004`: `FUN_004ed650` creates `BpPoint_Left_bar.ojs` (`EV_PAINT`) and `FUN_004ef920` writes the `/5.0` fill top (`EV_CLOCK`); JAM `0x1B50007F`: `ControlList_Playing.txt` names `Jamgauge_left_bar.ojs` and `FUN_004df5d0`/`FUN_004dfa90` write width `trunc(width*(jam progress % 50)/50.0)` (`ev_ab2b24a5…`, `ev_fff43e6f…`, `ev_811197d7…`) | CONFIRMED | Both gauge fill arms exe-pinned; JAM fill formula added this burndown. ControlList row read from installed archive. |
| `unknown_controls_default_to_visible_sprite_player` | `FUN_0050ddf0` walks non-null records, calls vtable+0x24; sprite-player chain `FUN_0042f040`, `EV_BUILDER`; `0x1B500071` = BACK1 `FUN_004dc750`, `EV_APP` | CONFIRMED | Comment cites walker evidence; seam: pure table lookup. |

## `song_clock_replay.rs` (8)

ADR-0011 supersedes ADR-0001: the exe song clock is wall-paced
(`FUN_00575d70` file `0x175d70`, gated on `+0x828 == 2`, uses
`timeGetTime`, tick→ms `FUN_0057a240`, `EV_CLOCK`); the sample clock
is an approved deviation for replays only. No test here claims exe
parity.

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `frame_schedule_is_monotonic_and_reproducible` | `EV_CLOCK` (ADR-0011 wall clock) | CONFIRMED | Synthetic harness; comment added with ev + seam. |
| `frame_schedule_survives_jitter_above_nominal` | `EV_CLOCK` (ADR-0011) | CONFIRMED | Comment added with ev + seam. |
| `sample_engine_consumes_frames_proportionally_with_carry` | `EV_CLOCK` (ADR-0011; sample clock approved deviation) | CONFIRMED | Comment added stating deviation + seam. |
| `wall_trace_lines_round_trip` | `EV_CLOCK` (ADR-0011) | CONFIRMED | Comment added with ev + seam. |
| `wall_trace_from_lines_rejects_non_monotonic_frames` | `EV_CLOCK` (ADR-0011) | CONFIRMED | Comment added with ev + seam. |
| `max_per_judgement_drift_pairs_by_note` | `EV_CLOCK` (ADR-0011) | CONFIRMED | Comment added with ev + seam. |
| `song_clock_equivalence_replay_stays_inside_the_pinned_windows` | `EV_CLOCK`; exe judgement windows in `FUN_00576540` not re-read here | OPEN DEVIATION | Comment now states ADR-0011 supersession and that it is the retired B52 bound, not exe parity; next step: rig latency number. |
| `clock_divergence_detects_a_half_rate_device` | `EV_CLOCK` (ADR-0011) | CONFIRMED | Comment added with ev + seam. |

## `tests/real_art.rs` (8)

All archive-reading tests skip cleanly when `install-root` is absent
(CI and this audit worktree). Rect counts/values are archive data,
not exe statics; the exe statics pin the literal file names only.

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `playing_layers_notes_over_bound_gauges` | `Playing1.opi` `0x643864` (`EV_STR`); `FUN_004ed650` bound controls (`EV_PAINT`) | CONFIRMED | Comment added: exe load site + data-gated soak seam. |
| `playing_network_sheet_parses_nineteen_exit_path_rects` | `FUN_004e5d90` file `0xe5d90` loads `State_Playing_network.bnd` (`EV_PAINT`, `EV_STR` `0x64b080`) | CONFIRMED | Comment refreshed with fresh ev. |
| `avatar_info_sheet_parses_ten_gauge_rects` | `FUN_004da630` `FUN_00548450` `Avatar_Info.bnd` (`EV_BUILDER`, `EV_STR` `0x64ab9c`) | CONFIRMED | Comment refreshed. |
| `map_avatar_sheet_parses_eight_seat_rects` | `FUN_004da630` `FUN_00548450` `Map_Avatar.bnd` (`EV_BUILDER`, `EV_STR` `0x64abac`) | CONFIRMED | Comment refreshed. |
| `playing_network_sheet_stages_nineteen_rects_by_name` | same `FUN_004e5d90` load (`EV_PAINT`, `EV_STR`) | CONFIRMED | Comment refreshed; seam: archive stager. |
| `avatar_info_sheet_stages_ten_rects_by_name` | same `FUN_004da630` load (`EV_BUILDER`, `EV_STR`) | CONFIRMED | Comment refreshed. |
| `map_avatar_sheet_stages_eight_rects_by_name` | same `FUN_004da630` load (`EV_BUILDER`, `EV_STR`) | CONFIRMED | Comment refreshed. |
| `playing_control_list_mounts_only_the_solo_sheet` | `FUN_004ed650` reads block bound sheet at `+0x18` (`EV_PAINT`) | CONFIRMED | Comment refreshed; block count/name are archive data. |

## `tests/scenes.rs` (7)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `playing_places_struck_note_on_highway` | `FUN_0056eca0` lane note bank `+0x40+mode*0x38+lane*8`; `FUN_0056e170` case 5/6 scroll y, `EV_DRAW` | CONFIRMED | Comment added with ev + ScreenGame seam. |
| `playing_layers_notes_over_staged_gauges` | `FUN_0056eca0`/`FUN_0056b730`, `EV_DRAW` | CONFIRMED | Comment added; synthetic staged-figure composition seam. |
| `finished_song_lands_on_result_without_invented_score_digits` | song end `FUN_00571d60` measure list `+0x4f0` -> `FUN_00575d70` clock -> `FUN_0057a240` closing-node `1.0e9` sentinel -> `FUN_00577630` drain against `max(0, now_tick - +0x884)` -> `FUN_0056e170` case 10 writes `+0x3c` word = 4 -> `FUN_004ea8b0`/`FUN_004eb0e0` (4016 `0xfb0`, phase 7)/`FUN_00477990` case 6 `CStateResult`; entry `FUN_004c1b90` has no score-digit writer; `+0x884 = 0` from `FUN_005702b0` (`ev_d739eedf3a690f285440a91c44c1ab079f1bdd2f5998b5026a00e1cb55f1ac67`, `ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`, `ev_37e02d82a642f10890faa5536842b798c48f0c003a0657247b08b975ad1f0333`, `ev_70fb2357952ce3dd3cc0dfe61e46a0d56ddc1833db3da904ef711ba11ea06e4a`, `ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89`, `ev_b175249e849db61c10504a3a519936d6eea8b18c297049cd7f8184751fd706ba`, `ev_9adb723ea06452412b53adb7c4cf2f7e43ee8aed2ba4bfc2ef399d2d70483519`) | FIXED CODE | Replaced the 7000 ms walk with the staged 120 BPM measure-tick list closing at ms 6000 / tick 576 (`TempoMap.measure_ticks` via `set_chart_tempo` -> `LivePlay::set_song_timing`): 5999 ms stays Playing and 6000 ms lands on Result without invented score digits. Red on the retired `last + 1500` rule (last note 5000 + 1500 = 6500 stayed Playing at 6000); green on the ported list-exhaustion rule. Small-frame no-digit negative kept (ADR-0003 presentational guard). |
| `menu_walks_full_session_to_results` | end-of-song scan `FUN_00577630` drains `+0x4f0` tuple ticks at `+8` against `max(0, now_tick - +0x884)` and emits sink event 10 when exhausted (`ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`), `FUN_0056e170` case 10 writes `+0x3c` word = 4 (`ev_b175249e849db61c10504a3a519936d6eea8b18c297049cd7f8184751fd706ba`); Result entry `FUN_004c1b90` (`ev_786be8d84142b6d5fe2d2be8e3a5675b16e98faeaef2d37ba81a58c0df4ec5bc`) | OPEN DEVIATION | List-exhaustion port is done for staged charts, but this unstaged walk calls `load_chart` without `set_chart_tempo`, so its 7000 ms transition explicitly still rides the shell legacy `last + 1500` fallback (OPEN shell-only fallback). Next step: stage loader `measure_ticks` timing via `set_chart_tempo` on this walk and re-pin paint ms to the closing node ms (then trace the live menu walk). |
| `flow_allows_every_documented_edge` | docs/lifecycle.md table; only focus-return `0x5a4b90` offset-pinned | OPEN DEVIATION | Marked OPEN with next step (trace exe state transitions). |
| `flow_rejects_jumps_the_client_never_makes` | same | OPEN DEVIATION | Marked OPEN with next step. |
| `splash_ignores_key_release` | not re-derived statically | OPEN DEVIATION | Marked OPEN with next step (`CStateAvi` key handler). |

## `avatar.rs` (9)

| test | exe site + evidence IDs | verdict | change note |
|---|---|---|---|
| `playing_members_select_by_room_mode` | builders: `FUN_004ed650` slot 2 `BpPoint_Left_bar.ojs`, `FUN_004e5d90` slots 2/3 Left/Right (`EV_PAINT`); team applier `FUN_004e7850` 0xd/0xe life/jam Left/Right (`EV_APP`); note-background names not exe literals (`EV_SWEEP_004`) | OPEN DEVIATION | Marked OPEN for the ControlList/capture-pinned family table; next step: read `ControlList_Playing.txt` + loader/room-mode arms. |
| `note_bg_frame_cut_selects_image_zero` | image-control ctor `FUN_0042ee70` current frame 0; `FUN_0042f040` draws only when `+0x164 != 0`; setter `FUN_0042f870`, `EV_CLOCK`; no BACK2 writer (sweep in docs/notebg-cover.md) | OPEN DEVIATION | Statics pin only the default frame 0 and zero-frame skip; `Some(0)` (image 0 selected) is capture/negative-sweep backed. Comment marked OPEN with next step. |
| `room_mode_loads_leave_unselected_slots_empty` | slot stores loader result incl. 0 on miss (`FUN_004e7850`/`FUN_004ee600`, `EV_APP`); selection table OPEN | OPEN DEVIATION | Marked OPEN for its dependency on the member-selection rule; slot-empty half confirmed static. |
| `note_bg_room_load_keeps_only_the_left_strip` | `FUN_0042ee70` default frame 0; `FUN_0042f040` zero-frame skip; `FUN_0042f870` setter, `EV_CLOCK` | OPEN DEVIATION | Only the 1-layer cut is statically derived; image-0 paint rests on capture. Comment marked OPEN with next step. |
| `playing_rects_map_the_bound_run_by_ordinal` | `FUN_00548640` (VA `0x548640`, file `0x148640`) `(code & 0xfff) - 1`, `EV_APP`; slot creation ascending `EV_PAINT`/`EV_APP` | CONFIRMED | Comment refreshed; seam: pure pairing function. |
| `playing_backdrops_stage_ahead_of_bound_rects` | file-order walk `FUN_0050ddf0` (`EV_BUILDER`); BACK3 `0x1B500073` no immediate (`EV_SWEEP_073`); panel set archive/capture | OPEN DEVIATION | Marked OPEN for BACK3/panel-set capture pinning; ordering part static. |
| `scene_rect_misses_stage_the_all_zero_rect` | `FUN_00548640` (VA `0x548640`, file `0x148640`) out-of-range/underflow writes zero rect, `EV_APP` | CONFIRMED | Comment refreshed with fresh ev. |
| `arena_stage_loads_the_numbered_backdrop_sibling` | `FUN_004e7850`/`FUN_004ee600` `_`-name `%s%d.ojs` with stage, miss stores 0, `EV_APP` | CONFIRMED | Comment refreshed. |
| `scene_figures_resolve_stage_numbered_names` | same applier rule, `EV_APP` | CONFIRMED | Comment refreshed. |

## Counts

| verdict | count |
|---|---:|
| CONFIRMED | 30 |
| FIXED CODE | 6 |
| OPEN DEVIATION | 11 |
| total | 47 |

## OPEN

| area | next evidence step |
|---|---|
| `playing_controls.rs` rest-hidden rows (`0x1B500002`, `0x1B50000F`, `0x1B500073`) | trace the control-record visibility words read by the walker and paint arms; stopped-state watch on BACK3 at rest. The JAM gauge fill arm is now CONFIRMED (ControlList row `0x1B50007F` = `Jamgauge_left_bar.ojs`; exe width fill `ev_ab2b24a5…`, `ev_fff43e6f…`). |
| `song_clock_replay` window guard (B52) | rig-measure live device-vs-wall latency; the exe judgement windows live in `FUN_00576540`. |
| `avatar::playing_member_selected` family table and its dependent tests (`room_mode_loads_leave_unselected_slots_empty`) | read `ControlList_Playing.txt` entries and trace the control-list loader + room-mode selection arms; the note-background names are data, not exe literals. |
| `avatar::playing_backdrops_stage_ahead_of_bound_rects` | stopped-state watch on BACK3 `0x1B500073` visible/frame word at rest; archive panel list. |
| `ScreenFlow` table, splash key release (`scenes.rs` Playing→Result auto-advance closed above) | trace each `ScreenFlow` state transition call site and the `CStateAvi` input handler. |
| `note_bg_frame_cut_selects_image_zero` and `note_bg_room_load_keeps_only_the_left_strip` image-0 paint/cut | stopped-state read of the BACK2 frame word at rest, or a matched capture showing image-0 strip ink; statics only pin default frame 0, the zero-frame skip and the absence of a writer. |
| `nickname` chrome colour | exe uses `FUN_004e3750(rank-1)` for rank colour; shell paints white. Not asserted by any assigned test; next step: port the rank colour table. |

## Notes / unverified claims

- Ghidra reports no resolved direct callers of `FUN_004ee600` or
  `FUN_004e7850` (`EV_CALLERS`): they are reached indirectly. Which
  room mode calls which applier is therefore not statically settled by
  call-graph alone; `FUN_004e7850` calls the P2P backdrop builder
  `FUN_004dcab0` and `FUN_004ee600` calls the solo builder
  `FUN_004dc750`, so the solo/team naming rests on those calls.
- `FUN_0048b2d0` (control factory) and the control-list text loader
  were not decompiled fresh; the literal file-name loads (`EV_STR`)
  and applier slot stores (`EV_APP`) are cited instead.
- The image-control "no writer for `0x1b500072`" negative sweep is
  quoted from `docs/notebg-cover.md` and was not re-run this audit.
- `real_art.rs` archive tests skipped in this worktree (no
  `install-root`), so their assertions were reviewed, not executed
  against game data.
