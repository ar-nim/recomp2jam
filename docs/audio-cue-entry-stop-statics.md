# Audio cue entry and stop statics — #1109

Static-first read of the shipped 7.55 `OTwo.exe` for the state table in
`docs/coverage-audit.md` and the full inventory in `docs/audio-cue-inventory.md`.
This lane re-read the sound-manager calls; it does not add a rig verdict.
Every pin is for OTwo.exe, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
`VA = file offset + 0x400000`. Behavior is described in our own words; no
decompiled text or copyrighted bytes are copied here.

Target identity: `ev_2ae4aeeeaf75e475707feba85f65a05ff25d847632e0b2bc8a16df5f59958bfa`
(binary overview, image base `0x400000`, Ghidra 12.2).

## The two sound-manager calls

| Call | VA / file | What the decompiled body does | Evidence |
|---|---|---|---|
| Scene music selector | `0x551820` / `0x151820` | Forwards its `(id, loop)` pair unchanged to the bank sub-object behind `soundmgr[0x76832C] + 0x340C0`. | `ev_a76cacbb9f3d1a0605dadc3557fa7e9a35399b267fc9098fbc491665a3098c62`, xrefs `ev_695e8ff5fe24b5ccdccd20ec1570a946a91d0962ee33b7e7c4f33a1116486d30` |
| Scene music stop | `0x551850` / `0x151850` | Forwards one flag to the same sub-object. Its worker routine sets flag bit `0x2` (stop) and, when the flag is nonzero, bit `0x4`; it then clears the ack event, signals the worker event and waits at most `1000` ms. The worker's stop arm calls the voice stop and signals completion. The optional flag is `0` on focus deactivation and `1` on the option/preview path. | `ev_a76cacbb9f3d1a0605dadc3557fa7e9a35399b267fc9098fbc491665a3098c62`, worker `ev_8f2c38111df65952312d16b45ff66cbcae67389459007f23eacae2489e620ae6`, stop xrefs `ev_1bc1627ead1292ab1ee8c20a0099d091af7025009535513bbb8b6bf4178f65dc` |
| One-shot UI emitter | `0x551870` / `0x151870` | Rejects slot `>= 0x34`; a present sample stops the active one-shot before starting the selected slot with its `mode` argument. All 66 direct calls pass mode `0`. | `ev_a76cacbb9f3d1a0605dadc3557fa7e9a35399b267fc9098fbc491665a3098c62`, xrefs `ev_d8d903220cafeadf5c2f13107c4c53efdec53abeaf0c0f23aa84eeb74213c714` |

The worker's start arm (`0x54BD60`) latches flag bit `0x1` (start), sets bit
`0x10` only when the loop argument is nonzero, stores the id, pulses the
worker event and waits for the ack. A stored id of `-1` clears the cached
selection before any record is fetched; loop bit `0x10` selects repeat.
So the stop moment is either an explicit `0x551850` call or a selector call
whose id is `-1`, never a separate "stop one record" call. Evidence:
`ev_8f2c38111df65952312d16b45ff66cbcae67389459007f23eacae2489e620ae6`.

## State entry: which pair is pushed

Each row is the selector call reached from that state's entry function. The
pairs below were re-read at the call site (loop pushed first, id second);
the bank identity is from the boot-loader trace already pinned in
`docs/audio-cue-inventory.md`.

| State | Entry call VA (file) | Pair: id, loop | Bank/mode/entry | Evidence |
|---|---|---|---|---|
| `STATE_AVI` / `CStateAvi` | `0x4F57D4` (`0xF57D4`), in `FUN_004F5730` | `8`, once | `BGM.ojm` mode-3 entry 7 (`bgLogo.ogg`) | `ev_16b55e733333692c61563d4504b01bf1e83a1948ba35c84ecdfa89137a66d495` (batch parent `ev_a2c2b8d6da3ba4e45c1b93c3f9a6e2bf72f670168b1a88fe51f17b89668f3ded`) |
| `STATE_PLANET` (+ Channel dialog) | `0x48DE28` (`0x8DE28`), in `FUN_0048DD10` | `9`, loop | `BGM.ojm` mode-3 entry 8 (`bgMainRoom.ogg`) | `ev_9f9b9baa5701d062d698b625805b8943fb98870eceaa34a6c8726394b8bc6742` |
| `STATE_ROOM` | `0x48EB87` (`0x8EB87`), in `FUN_0048E990` | `3`, loop | `BGM.ojm` mode-3 entry 2 (`bgRoom.ogg`) | `ev_4e3fecaab610a2682e581e5990d58cf4e8ba5bc45ceab9d39b69757e78c4757b` |
| `STATE_SHOP` | `0x4987BE` (`0x987BE`) | `4`, loop | `BGM.ojm` mode-3 entry 3 (`bgItemShop.ogg`) | `ev_990235c2e54b8d38903309a0b66bc1a60396f060b724f2eb367746cb3a9a81da` |
| `STATE_MYROOM` | `0x4A3911` (`0xA3911`) | `5`, loop | `BGM.ojm` mode-3 entry 4 (`bgMyroom.ogg`) | `ev_c3a35f68ebe87d4d717d5519ee4ab1be2e742c3795a3963a9087fba34ac52009` |
| `STATE_WAITING` | `0x4B62C3` (`0xB62C3`) | `6`, loop | `BGM.ojm` mode-3 entry 5 (`bgWaiting.ogg`) | `ev_ba2134262ae9473bb92bd64a98d86db7f2416fe11ed9344efe95b25f87d38669` |
| `STATE_MUSICSHOP` | `0x4C6E51` (`0xC6E51`) | `10`, loop | `BGM.ojm` mode-3 entry 9 (`bgMusicShop.ogg`) | `ev_3d19fc5416dd96bb9fb5c19faaa4f88bf7f04df540cf1f1d077702e1563a9e03` |
| `STATE_RESULT` | `0x4C1CAF` (`0xC1CAF`), in `FUN_004C1B90` | `0x13`, once | worker slot `0x0D + 6` filled from `BGMwinter.ojm` mode-3 entry 6 (`bgResult.ogg`) | `ev_d39c740cddcf9858947ca234472ad788b2cc554c20c1f3d95e5ec7bd4d4d2c26`, bank trace in `docs/coverage-audit.md` |
| `STATE_PAYMENT` | `0x4F3622` (`0xF3622`) | `3`, loop | same Room record | `ev_b62ec471a16ed08c515ae39d04c52f5659e516defa820eaf1e12d127636e62c0` |
| `STATE_PAYMENT2` | `0x4F47D5` (`0xF47D5`) | `3`, loop | same Room record | `ev_cf1af79b4d1b703521fdd98801c6fd06519101c6aed19e7b32003016a384df6b` |

`STATE_TUTORIAL` has no `0x551820` entry; its helper loads `Tutorial.ojm`
and calls that bank's playback helper (file `0xF0A50`/`0xF0AB0`,
`ev_c9875194…` in `docs/audio-cue-inventory.md`). The Loading gate and
`STATE_LANKING` have no selector call at all (negative pins
`ev_400c9e9585c5a92726a42d81fd2fc559533292c90a285c4398a43c03f88c5047`
and `ev_bb78ffa2197316a0e66fb07204970ea679d82b3f0d7ff16ba6db9b12dc5190d8`).
Playing has no scene entry cue; its song sounds through the chart-time
`0x5703F0` path (`docs/audio-cue-inventory.md`, OPEN-6).

## Which call stops it, and when

The 11 explicit stop-call sites are listed in `ev_1bc1627…`. Three groups
matter to the player:

1. **Focus deactivation** — `FUN_005A4B90` (VA `0x5A4B90`, file
   `0x1A4B90`) branches on the activation message: a non-active message
   stores `+0x14 = 0` and calls `0x551850(0)`. On activation it stores
   `+0x14 = 1`; for scene ids other than `10` (Loading), `7` (Result), `5`
   (Avi), `9` (Planet), `3` (Room), `4` (Shop) and `6` (MusicShop), it calls
   the selector with `(-1, loop)` before the state's activation arms run.
   The seven named scenes get no explicit silence call. The only
   activation helper reached from the Planet/Room/Shop branch,
   `FUN_005A4B30` (VA `0x5A4B30`), just writes the activation flag at
   `+0xC`; its decompiled body contains no selector call. So the exe
   does **not** re-cue scene music on activation: the voice stays
   stopped from the deactivation call. Evidence:
   `ev_8c4ccec4ea5f8e9ea3bf9dcc2b3bdca84ef04252fa919fb2276cb8674e2db646`
   and `ev_d7f191d91d5fe873f2c24383accc0a4da86bb9cf56aefba3427e54d76d96b344`
   (`0x5A4B30`/`0x478A00` batch).
2. **Option/preview** — `FUN_0043AF70` (VA `0x43AF70`, file `0x3AF70`)
   calls `0x551850(1)` then selector `(0, loop)` after reading the volume
   words; id `0` has no bank record in the boot table. This confirms both
   the stop-then-select order and the OPEN-9 preview gap. Same evidence
   batch as item 1.
3. **Cue-less scene entry** — a state that has no record uses the selector
   with `-1` rather than the stop call; our shell's Loading/Playing/Lanking
   path uses the same silence stand-in. No per-state stop call was found at
   any of the entry sites in the table above; an entry replaces or silences
   the previous selection through the selector itself.

## Waiting cue set — START and team arrows

The Waiting control handler `FUN_004B22D0` (VA `0x4B22D0`, file
`0xB22D0`) pins two effects that the shell did not emit:

- **START** (control `0x16202012`): after the download-stand field
  check, the handler calls `0x551870(0x20, 0)` at VA `0x4B235E` (file
  `0xB235E`), then runs the group-gate helper at VA `0x4B5560`. So a
  standing download returns before the cue; every other click emits
  slot `0x20` even when the gate refuses the start. Evidence:
  `ev_6ce325202effe5da7046c19279c85ba96d703412adf5e4c6116aa7684d1c0346`
  (function body). Slot `0x20` is mode-2 index 32 (one-based entry
  `33`) of `bgEffect.ojm` per `docs/audio-cue-inventory.md`.
- **Team arrows** (controls `0x16201004..0x1620100B`): the same handler
  emits slot `0x21` before its toggle-group call, except in the branch
  where the master byte `0x77CD30` is clear and `0x77CD32` is set;
  that branch returns after the toggle call with no effect. Same
  evidence id. Slot `0x21` is mode-2 index 33 (entry `34`).

Native gap found: `ScreenGame::press_start` ran the download guard and
gate without emitting the pinned one-shot. Port: `UiEffectId::WaitingStart`
(slot `0x20`) is cued after the download guard and before the verdict.
Guards: `tier0_waiting_start_press_cues_slot_0x20_before_the_gate` (reads
the one-shot marker sequence from `AudioBackend::play_key`), the
download-stand negative `tier0_waiting_start_with_a_download_standing_cues_no_effect`,
and `pinned_effects_round_trip_through_their_cache_slots` for the slot map.
Mutation of the production cue line to a no-op made the first guard fail
with effects `[1, 9]` vs `[1, 9, 32]` (exit 101); no SKIP line.

**OPEN (team-arrow host):** which native `select_team` arm corresponds to
the exe's blocked `0x77CD30 == 0 && 0x77CD32 != 0` branch was not settled.
Our gate is absence of a joined room, not those two bytes, so slot `0x21`
is not wired. Next step: one stopped-state read of those two bytes beside
a paired team-arrow click capture, then wire slot `0x21` at the matching
arm. No team cue is claimed here.

**OPEN-10 (entry-stop edge) closed 2026-12-02 as a static negative:** the
unresolved call in dialog stager `FUN_00432510` (VA `0x432510`, file
`0x32510`) is a control vtable method, and a full initialized-byte sweep
finds no stored pointer to `0x551820`/`0x551850`/`0x551870`, so no
indirect path re-cues the selector on dialog open. The shell keeps the
voice stopped after focus loss (existing
`live_focus_off_and_on_reach_the_booted_scene_bgm_stop_hook`) and keeps
record 9 running across the emblem/dialog edge; both guards carry the
pinned calls. Full read, sweep evidence ids and mutation quote in
`docs/audio-open-items-statics.md`. Only a capture contradiction would
re-open the stopped-state watch on `soundmgr + 0x340C0` fields
`+0x80/+0x84`.

## Native-side audit (state by state)

| State / moment | Native path | Verdict |
|---|---|---|
| Avi entry | `main.rs::setup_chart_audio` → `scene_bgm_cue(Avi)` → `SceneBgm::cue(8, false)` | matches; seam + live boot legs |
| Planet and Channel entry / dialog | `ScreenGame::enter_screen` → `bgm_cue` → `(9, loop)` | matches; shared-record policy keeps the track running across the emblem edge (#27) |
| Room / Waiting / side entries | `enter_screen` / `visit_side` / `leave_side` → pinned table | matches entry; Waiting START cue set ported in this lane |
| Shop / MusicShop / MyRoom / Payment | `SideScreen::bgm_cue` | matches the table; Payment2 is a parked sheet with no live mount (open in `docs/parity/coverage/payment.md`) |
| Result entry | `enter_screen(Result)` → `(0x13, once)` → winter worker slot | matches; tier-3 live guard reads the backend PCM |
| Tutorial entry/page | `apply_tutorial_ojm_cue` and pinned page deadlines | which exe record sounds stays OPEN-3 |
| Loading / Playing / Lanking | `bgm_cue` returns `-1` | matches the static negatives |
| Focus deactivation | `stop_bgm_for_focus_loss` → `set_scene_bgm(None, false)` | matches `0x551850(0)` for the voice |
| Focus reactivation in a lobby or side | `apply_focus_change(true)` only re-enters a scene for Playing/Loading; other states stay stopped | **matches the pinned calls**: no re-cue on activation; the `0x5A4B30` read refuted the draft gap |

## Coverage ledger for #1109

| State | Pinned by guards | Remaining |
|---|---|---|
| Avi | `avi_launch_cue_selects_the_logo_record_once` (once flag) | none for entry music |
| Planet / Channel | `planet_cue_loops_the_main_room_record`, `channel_cue_reuses_the_planet_dialog_track`, `scene_bgm_cues_follow_the_pinned_table`, `planet_emblem_entry_cues_ui_effect_slot_one_and_no_bgm_push`, `emblem_round_trip_keeps_the_shared_board_track_running` | dialog-open re-cue **resolved negative** (OPEN-10); emblem guard mutation-proved red |
| Room | `room_shop_myroom_waiting_cues_loop_their_records`, `scene_bgm_selection_follows_every_screen_entry` | create/password cue set OPEN-2 |
| Waiting | `room_shop_myroom_waiting_cues_loop_their_records`, `tier0_waiting_start_press_cues_slot_0x20_before_the_gate`, `tier0_waiting_start_with_a_download_standing_cues_no_effect` | slot `0x21` team-arrow host OPEN (above); slot `0x18` list-pick not wired |
| Shop / MusicShop / MyRoom | `side_screens_cue_their_pinned_records`, `side_bgm_cues_follow_the_pinned_table`, `music_shop_cue_loops_record_ten` | buy/sell/NPC voice host clusters still only statically pinned |
| Payment / Payment2 | `side_bgm_cues_follow_the_pinned_table` | Payment2 has no live mount; its web-billing cue set stays OPEN-2 |
| Tutorial | `firststep_tutorial_entry_cues_the_pinned_tutorial_ojm_record`, `tutorial_ojm_advances_at_the_pinned_page_deadline` | which exe record sounds OPEN-3 (static shape now pinned: runtime player index, no mode-3 literal) |
| Loading / Playing / Lanking | `unpinned_screens_stay_silent`, `live_playing_shell_scene_cues_replace_the_active_record_from_boot` | Playing's bank writer at `state+0x34220` pinned; `+0xb54` reads 0 in a live song and has no writer (OPEN-6 closed 2026-12-06); id arithmetic and gain terms statically pinned |
| Result | `result_cue_plays_bg_result_from_the_winter_worker_bank`, `live_result_cue_delivers_decoded_bg_result_to_the_recording_backend_from_boot`, `live_next_scene_cue_replaces_the_recorded_result_track_from_boot` | no Result-specific `0xd` host (OPEN-7 resolved as misattribution) |
| Focus loss | `focus_loss_from_the_window_hook_silences_the_scene_bgm`, `live_focus_off_and_on_reach_the_booted_scene_bgm_stop_hook` | no indirect post-activation re-cue (OPEN-10 static negative) |
| Preview caller (not a state) | `unpinned_screens_stay_silent`, `sound_tab_entry_stops_the_lobby_track_before_the_sound_knobs` | id `0` resolves to no mode-3 record; OPEN-9 ported on Sound-tab entry; optional one-shot stop arm still OPEN |
