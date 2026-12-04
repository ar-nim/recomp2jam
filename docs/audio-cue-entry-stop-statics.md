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

**OPEN (entry-stop edge):** the pin settles the calls the activation
handler makes; an indirect state re-install after the `+0xC` write was
not resolved for every scene. Next evidence step: one stopped-state
watch on `soundmgr + 0x340C0` fields `+0x80/+0x84` across a
focus-out/focus-in pair. The shell keeps the voice stopped (the existing
`live_focus_off_and_on_reach_the_booted_scene_bgm_stop_hook`), which
matches the pinned calls; an early draft of this lane re-cued on
activation and was reverted after the `0x5A4B30` read.

## Native-side audit (state by state)

| State / moment | Native path | Verdict |
|---|---|---|
| Avi entry | `main.rs::setup_chart_audio` → `scene_bgm_cue(Avi)` → `SceneBgm::cue(8, false)` | matches; seam + live boot legs |
| Planet and Channel entry / dialog | `ScreenGame::enter_screen` → `bgm_cue` → `(9, loop)` | matches; shared-record policy keeps the track running across the emblem edge (#27) |
| Room / Waiting / side entries | `enter_screen` / `visit_side` / `leave_side` → pinned table | matches entry |
| Shop / MusicShop / MyRoom / Payment | `SideScreen::bgm_cue` | matches the table; Payment2 is a parked sheet with no live mount (open in `docs/parity/coverage/payment.md`) |
| Result entry | `enter_screen(Result)` → `(0x13, once)` → winter worker slot | matches; tier-3 live guard reads the backend PCM |
| Tutorial entry/page | `apply_tutorial_ojm_cue` and pinned page deadlines | which exe record sounds stays OPEN-3 |
| Loading / Playing / Lanking | `bgm_cue` returns `-1` | matches the static negatives |
| Focus deactivation | `stop_bgm_for_focus_loss` → `set_scene_bgm(None, false)` | matches `0x551850(0)` for the voice |
| Focus reactivation in a lobby or side | `apply_focus_change(true)` only re-enters a scene for Playing/Loading; other states stay stopped | **matches the pinned calls**: no re-cue on activation; the `0x5A4B30` read refuted the draft gap |
