# Audio cue inventory — every state's track and cue set (7.55)

Scope: the complete music and cue set for each shipped state/screen, at the
exe-pinned send moments. This is an inventory, not a new implementation:
it settles "which record, which bank, which moment" for #907. Behavior is
in our own words; no disassembly or decompiled text is reproduced.

## Oracle and provenance

- OTwo.exe == AngelO2Jam.exe, 7.55, 5,029,888 B, SHA-256
  `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
  File offset = VA − `0x400000` in `.text`. All pins below are for this
  build; a different build is OPEN by definition.
- Static pins: REA MCP with Ghidra 12.2, target bound to the hash above
  (`binary_overview` identity `ev_6fb4f8cdb7c38fc0757e03d87ac32d5b96c20fe852c2d38cd7a083ba77aba1b6`).
  The #904 Result trace used REA 6.9.0 CLI / Ghidra 12.2 and is copied
  with its dossier IDs from `docs/coverage-audit.md` §"Fresh pin — Result
  worker bank".
- Git pins: scene selectors and hooks landed in `1ae1667`
  (`feat(audio): add scene BGM selector with exe-verified cue table`) and
  `5f2232b` (`feat(shell): finish scene BGM hooks for side screens and
  result entry`); the Result bank landed in `1bb4525` and was corrected
  in `4f1606e`. Guard names below were grep-verified in this worktree.
- Installed-archive entry names come from local-only OJM data (never
  committed), read with `o2jam-dump dump-ojm`. Names are evidence for a
  record's identity; the exe selects by cache slot, never by name
  (`docs/file-formats/ojm.md`).

## Record notation (read this before the tables)

The exe has three selectors, and they use different record spaces:

1. **Scene music** `0x551820(id, loop)` (file `0x151820`, evidence
   `ev_3ccc21224ad3c5e1bee5694a9a8df6d066912e73dc979128ed3cdf2e6e7ca471`).
   `id` is a worker cache slot. The boot loader `0x550db0`
   (`ev_75ba7fe104a34f019541c1ba1bb792b8b27aef67f0cc8048e7946b44e9986ba1`)
   fills `slot = boot-row base + fetch ordinal` and rejects `slot >= 0x17`.
   Row `+0` (file `0x27f728`) is the mode-2 base; row `+4` (file
   `0x27f72c`, `ev_f73477ba029f80c5d7bfcb0b5c9449dd2f5d9260ce880142338f1bfeda132518`)
   is the mode-3 base. Fresh stopped-state reads of those fields confirm
   row 0 = `0/0`, row 1 = `0x28/1`, row 2 = `0x2f/1`, row 5 = `0x33/0xd`
   (evidence `ev_9f7a9e1b5e184fbabea834966b64cfd9c57de9f6490944624f5fd48e36f894de`,
   `ev_ab972830fbff49c1b884a8efb8eee2e052f6d26b382c2d43067892ebe5f2acaa`,
   `ev_7ddf59c039ff60050ea9ae72fe4f19f2d610552cb035bcf1d0dfa64c3f843226`,
   `ev_4b26ea17821403813bbd585a413df6868e2cf0ad5b098d5cbde95fea3abaff1e`).
   "mode-3 entry I" below means zero-based fetch index I in
   `parse_new_variant_entries().mode3`.
2. **UI one-shots** `0x551870(id, mode)` (file `0x151870`, evidence
   `ev_de048ee24121e6981c9ed6aff2d88235f8af29ca70a5200d80c284c79282c52d`).
   `id` is the UI cache slot; ids `>= 0x34` are rejected. `bgEffect.ojm`
   (boot row 0, mode-2 base 0) puts mode-2 entry I in slot I; one-based
   archive entry is I+1. `O2PlanetNPC.ojm` (row 1, mode-2 base `0x28`)
   puts entry I in slot `0x28+I`. All 66 static call sites pass mode 0.
3. **Song/strike sounds** `0x5703f0` take a chart sample id, not a scene
   cache slot (`docs/file-formats/ojm.md`). They belong to Playing and are
   listed there, not folded into the lobby tables.

The first fetch ordinal is zero. Caller `0x54ebe0` resets the fetch
counter at object `+0x15c` to 0 before it calls the fetcher (evidence
`ev_525f3560811138ff9588c2afa769e2d7a1bef671ea7fb2228f1d4ab4375a6531`);
the fetcher `0x54eca0` copies that counter to the entry id at `+0x150`
and increments it after the fetch (evidence
`ev_2a873a12408328105111740b73af0e85776d1c8a9ee6e6dc388994c30e9f14ac`,
page `ev_a673c456f60f2b508d6cf5f0e950fd08ee617fc5b96699b4e597fcd46bda747f`).
Therefore slot 1 is mode-2 entry index 1 (`02`), not entry index 0
(`01`); this corrects a name column in the scratch survey (see
Contradictions).

## State inventory

"Entry music" is the cue at the state's v4 entry (or its named helper).
"Cue set" names effect ids in the interaction table below; `—` means a
static negative, not an inference. `OPEN` always carries a next step in
the OPEN ledger.

| State (exe header / host) | Entry music: id, loop, bank + mode + entry | Cue set at exe send moments | Status / evidence |
|---|---|---|---|
| `STATE_AVI 0x01` / `CStateAvi` | `(8, once)` → `BGM.ojm` mode-3 entry 7, `bgLogo.ogg`; call site file `0xF57D4` | Generic modal accept id `1` (loop 0) is hosted by splash/modal handler `FUN_004f5b30` (file `0xF5B30`), which calls `0x551870(1,0)` before posting the modal (`0x478c90`) | Music **PINNED** (`docs/coverage-audit.md` §Fresh pins; guard `avi_launch_cue_selects_the_logo_record_once`); cue host **PINNED** (OPEN-1 resolved 2026-12-02) |
| `STATE_PLANET 0x11` + `STATE_CHANNEL 0x27` dialog over Planet / `CStatePlanet` | `(9, loop)` → `BGM.ojm` mode-3 entry 8, `bgMainRoom.ogg`; file `0x8DE28`, `CStatePlanet::v4 0x48DD10` | `1` emblem/family pick (`0x8E316`, `0x47476B`), `5` exit/confirm (`0x8E087`, `0x47488A`), `9` row pick (`0x47530D`), `0x23` channel BACK/EXIT (`0x8FF45`), `1` quick-join (`0x8FF8B`), `0xa` scene shortcut (`0x900FF`…`0x902F5`), `6` chat paging (`0x901F0`, `0x9024E`), `2` dialog decline; hover and 1005 refusal silent | **PINNED** (`docs/overnight-evidence/e1-channel-dialog-trigger.md`; #718 survey §2/§3/§4); dialog-open edge OPEN-10 |
| `STATE_ROOM 0x36` / `CStateRoom` | `(3, loop)` → `BGM.ojm` mode-3 entry 2, `bgRoom.ogg`; file `0x8EB87` | `9` row join (`0x47530D`); `0x23` + `0x29` exit+voice (`0x998F7`, `0x99906`); `0x29`/`0x1b`/`0x1c`/`0x18` enter/retry voices (`0x99BB7`…`0x9B090`); `1`/`2` generic dialogs | **PINNED** for listed ids (#718 survey §2, dossiers `ev_357d6b03…`, `ev_a02e8e06…`); create/password dialogs **silent** (OPEN-2, static negative) |
| `STATE_WAITING 0x63` / `CNormalWaiting`, `CLiveWaiting` | `(6, loop)` → `BGM.ojm` mode-3 entry 5, `bgWaiting.ogg`; file `0xB62C3` | `0x23` + `0x18` exit/list pick (`0xA4057`, `0xA415E`); `0x20` START (`0xB235E`, after the seat word `+0x141` and the modal probe `FUN_00556680(0xfc2)`); `0x22` master MUSELECT open (`0xB2673`, `0xB6A1C`); `0x21` team arrows (`0xB24A1`) | **PINNED** for listed ids (#718 survey §2; `docs/music-availability.md` §4a; OPEN-2 (c) for the START gate detail). `0x22` ported 2026-12-05 |
| `STATE_SHOP 0xA4` / `CStateShop` | `(4, loop)` → `BGM.ojm` mode-3 entry 3, `bgItemShop.ogg`; file `0x987BE` | `0xa` tab/confirm (`0x98C8F`, `0x98F93`); `0x2c..0x2e` shopmaster greeting voice (`0x99360`, cycle 4→5→6, wraps; OPEN-11, **ported 2026-12-06**) | `0x1c` equip/gender (`0x9941E`); `0x14`/`0x13` buy/sell (`0x9C653`, `0x9C853`); `0x28` finish (`0xA0357`); `6`/`0x23` dialog scroll (`0xB8344`…`0xB840C`) | **PINNED** statically (#718 survey §2, dossier `ev_5bee92ef…`); the old `0x22`/`0x21` rows were Waiting hosts, not Shop (OPEN-2 (d)); buy/sell wiring OPEN (coverage-audit §Cue-map coverage), NPC voice wired |
| `STATE_MUSICSHOP 0x6B` / `CStateMShop` | `(10, loop)` → `BGM.ojm` mode-3 entry 9, `bgMusicShop.ogg`; file `0xC6E51`. Decimal 10, not hex `0x10` | `0x23` on EXIT (`0xC827B`, control `0x1a200008`); preview `0x1a200003` and the row/pager arms are silent (OPEN-2 (e)). The `0x22`/`0x21` slots belong to Waiting, not here | Music **PINNED** (exe push `0xA`); cue set **PINNED**; EXIT cue ported 2026-12-05 |
| `STATE_MYROOM 0x6A` / `CStateMyroom` | `(5, loop)` → `BGM.ojm` mode-3 entry 4, `bgMyroom.ogg`; file `0xA3911` | `0xd` WEBAVATAR (`0xA3ED4`, `docs/myroom.md` §WEBAVATAR); `0x1f` dress/equip (`0xA4AB9`); `0x23`/`0x18` exit/list (`0xA4057`, `0xA415E`) | **PINNED** (#718 survey §2, dossier `ev_94d5c641…`; `docs/myroom.md`) |
| `STATE_PAYMENT 0x09` / `STATE_PAYMENT2 0x0C` / `CDPayment` | `(3, loop)` → `BGM.ojm` mode-3 entry 2, `bgRoom.ogg` (same record as Room); exe calls at files `0xF3622` (`CStatePayment`) and `0xF47D5` (`CStatePayment2`), each pushing `(3, 1)` (REA `ev_253910337fd05717afa792b478774a28238a67c78ccb7be96939fdeb56234196`, `ev_ece2f2f0c79d9624e7fa50610dc33411bdf4c12c922c90f2f2c7d6d86f405ec6`) | No `0x551870` call in either v4 body, either tick, or the web-billing arms (OPEN-2 (a)) | Music **PINNED**; cue set **PINNED negative** |
| `STATE_TUTORIAL 0x00` stub / `CStateTutorial` | No `BGM.ojm` cue. Exe state helper loads `Tutorial.ojm` at file `0xF0A50` and calls its playback helper at `0xF0AB0` (`ev_c9875194…`). Our shell cues `Tutorial.ojm` mode-3 entry 0 (`bgsplit-01.ogg`) at entry and advances record N at page deadline (`0x4F19E0` → `FUN_0042F870`, table `0x67E2C0`, file `0x27E2C0`) | No `0x551870` call in the tutorial tick `FUN_004f19e0` (file `0xF19E0`) or its callees; the only audio-adjacent calls are the tutorial playback helpers above | Hook **PINNED** (`firststep_tutorial_entry_cues_the_pinned_tutorial_ojm_record`, `tutorial_ojm_advances_at_the_pinned_page_deadline`); record map **PINNED** page `P` → record `P−1` (OPEN-3); cue set **PINNED negative** (OPEN-4 resolved 2026-12-02) |
| Loading gate (overlay, no state header) | No `0x551820`/`0x551870` call in init `0x4E47A0` or tick `0x4EA8B0`/mode branches (`0x4EACF0`/`0x4EAD50`/`0x4EAE40`); silence stand-in is an exe-supported negative (mode branches send wire `0xFCC`/`0xFAC`/`0xFD0` only) | No `0x551870` call in the gate chain; the only audio-adjacent calls are the wire sends above | **PINNED (negative)** (`ev_400c9e9585c5a92726a42d81fd2fc559533292c90a285c4398a43c03f88c5047`) |
| `STATE_PLAYING` / `CStateNormalPlaying`, `CStateLivePlaying` | No scene selector cue pinned; shell uses `-1`. Song audio is chart-timed through `0x5703f0`: M30 `o2ma*.ojm` music ids `980–991` (`[WAV980]mr1`…`[WAV991]mr12`), or mode-3 splits on new-variant charts | Note/strike ids come from the chart (`decode_note_value`: value − 1, bit26 → +`0x3E8`), not from the UI emitter | **OPEN-6 resolved 2026-12-06 (negative for `+0xb54`)**: sample table writer **PINNED** (`FUN_005734e0` → `FUN_00551250`, ids + `+1000` group, 2000 slots); the lane-pass guard word `+0xb54` reads **0** in a live NORMAL-mode song and has no displacement-based writer in the image. Negative scene cue from coverage-audit §Cue-map coverage |
| `STATE_RESULT 0x07` / `CStateResult` | `(0x13, once)` → **worker slot `0x13`**, not a `BGM.ojm` record. `0x4C1B90` calls `0x551820(0x13, 0)` at file `0xC1CAF` (pushes `0xC1CA5`/`0xC1CA7`). Slot `0x13 = 0x0d + 6` → `BGMwinter.ojm` mode-3 entry 6, `bgResult.ogg`. Retry re-cues the selector | `0x23` BACK/RETRY (`0xC2D34`, `0xC2E98`); generic modal `1` (`0xCAA39`/`0xF5B43`); `0xd` "Result/other confirm" lacks a Result-specific host pin | Music **PINNED** (#904, `1bb4525`/`4f1606e`, guard `result_cue_plays_bg_result_from_the_winter_worker_bank`); `0xd` row **resolved** as a MyRoom WEBAVATAR misattribution (OPEN-7) |
| `STATE_LANKING 0x37` (display-only, no state class) | No `0x551820` caller pinned; shell uses `-1` (silence). The `//StateLanking` block builder `FUN_00504a40` (file `0x104A40`) contains no `0x551820`/`0x551870` call | No `0x551870` call pinned in the lanking block; negative | **PINNED (negative)** (`unpinned_screens_stay_silent`; OPEN-8 resolved 2026-12-02) |
| Option/song preview (selector caller, not a state) | `FUN_0043af70` (VA `0x43af70`, file `0x3af70`) calls stop `0x551850(1)` then selector `(0, 1)` on Sound-tab entry; id 0 has no `BGM.ojm` record (mode-3 base 1), so silence is the only outcome | The tab-switch one-shot stays slot `9`; the exe's optional stop flag also touches the one-shot worker (no backend stop API here) | **OPEN-9 ported 2026-12-02**: `OPTION_SOUND_TAB_CUE` in `ScreenGame::click_options_dialog`; guard `sound_tab_entry_stops_the_lobby_track_before_the_sound_knobs`; read in `docs/audio-open-items-statics.md` |

## Scene record table (music only)

One-based cue id I over boot row 2 (`BGM.ojm`, mode-3 base 1) names mode-3
entry I−1. Installed names are local-only data facts:

| Cue id | Loop | Bank + mode + entry | Installed name | Call site / evidence |
|---:|---|---|---|---|
| 3 | loop | `BGM.ojm` mode-3 entry 2 | `bgRoom.ogg` | file `0x8EB87` (Room); files `0xF3622`/`0xF47D5` (Payment/Payment2, pushes `3`/`1`, byte reads `ev_2cf158a9df537c4d08490035a6644e1bfb6c9b27cf1dfeeb3f835b5f453644bc`, `ev_9f0db4e70ce8d3fa96eb18eedc1c857ed97897460655d89e84040e1cba53ba4f`); guard `shipped_bank_records_select_the_shipped_tracks` |
| 4 | loop | `BGM.ojm` mode-3 entry 3 | `bgItemShop.ogg` | file `0x987BE`; `scene_bgm_cues_follow_the_pinned_table` |
| 5 | loop | `BGM.ojm` mode-3 entry 4 | `bgMyroom.ogg` | file `0xA3911`; `side_bgm_cues_follow_the_pinned_table` |
| 6 | loop | `BGM.ojm` mode-3 entry 5 | `bgWaiting.ogg` | file `0xB62C3`; Waiting only — Payment/Payment2 cue id 3 above |
| 8 | once | `BGM.ojm` mode-3 entry 7 | `bgLogo.ogg` | file `0xF57D4`; `avi_launch_cue_selects_the_logo_record_once` |
| 9 | loop | `BGM.ojm` mode-3 entry 8 | `bgMainRoom.ogg` | file `0x8DE28`; Planet and Channel share this id |
| 10 | loop | `BGM.ojm` mode-3 entry 9 | `bgMusicShop.ogg` | file `0xC6E51`; `music_shop_cue_loops_record_ten` |
| `0x13` | once | `BGMwinter.ojm` mode-3 entry 6, worker slot `0x0d+6` | `bgResult.ogg` | file `0xC1CAF`; `result_cue_plays_bg_result_from_the_winter_worker_bank` |
| `-1` | — | no record | silence | `BGM_SILENCE_ID`; guards `negative_id_silences_a_playing_track`, `cue_silences_a_playing_track_and_keeps_a_silent_channel` |

Records 1/2/7 of `BGM.ojm` are blank; selecting them silences the channel
(`one_based_record_selects_the_matching_bank_entry`, data guard
`shipped_bank_records_select_the_shipped_tracks`). No cue names them.

## Interaction cue table (one-shots)

Every row is a direct `CALL 0x551870` with mode 0; the id is the cache
slot, and the bank+record column names what the boot loader puts in that
slot. Source: #718 static survey (`/home/arnim/scratch/ui-sfx-static-findings.md`
§1–§5), call inventory `ev_4272574b8958634793552f3ff8f347d8d3801103bd5afc139f505b650efdd1d2`.
The first-cluster shell wiring (#721) covers ids `1/2/5/9/0x23`; the rest
are pinned statically, not claimed as implemented.

| Effect id | Bank + mode + record (zero-based index; one-based entry) | Send moment(s) — VA / file | Evidence |
|---:|---|---|---|
| `1` | `bgEffect.ojm` mode-2 index 1 (entry 2, `02`) | `0x4345B0`, `0x434C00`, `0x45B2A4`, `0x47476B`, `0x48E316`, `0x48FF8B`, `0xCAA39`, `0xF5B43` | `ev_91b2769a…`, `ev_b794e46e…`, `ev_5c45e95b…`, `ev_521c21c8…`, `ev_0d169505…`, `ev_ac6983f7…`, `ev_2aecc6bf…`, `ev_1f01e424…` |
| `2` | `bgEffect.ojm` mode-2 index 2 (entry 3, `03`) | `0x4345FC`, `0x434C4C`, `0x438834`, `0x439FED`, `0x43B552`, `0x43F44B` | `ev_91b2769a…`, `ev_1607e1c8…`, `ev_07018794…`, `ev_ec5b747b…`, `ev_62ffe70b…` |
| `5` | `bgEffect.ojm` mode-2 index 5 (entry 6, `06`) | `0x47488A`, `0x8E087` | `ev_6784b125…`, `ev_ebe68503…` |
| `6` | `bgEffect.ojm` mode-2 index 6 (entry 7, `07`) | `0x4901F0`, `0x9024E`, `0xB8344`, `0xB839B` | `ev_ac6983f7…`, `ev_edb84748…` |
| `9` | `bgEffect.ojm` mode-2 index 9 (entry 10, `10`) | `0x435B90`…`0x4362AC`, `0x47530D` | `ev_0f381eee…`, `ev_a02e8e06…` |
| `0xa` | `bgEffect.ojm` mode-2 index 10 (entry 11, `11`) | `0x4900FF`, `0x49015A`, `0x4901B5`, `0x4902F5`, `0x90FA0`, `0x98C8F`, `0x98F93` | `ev_ac6983f7…`, `ev_64482c95…`, `ev_5bee92ef…` |
| `0xd` | `bgEffect.ojm` mode-2 index 13 (entry 14, `14`) | `0xA3ED4` (MyRoom WEBAVATAR); other handler `0x4A3ED4` has no pinned host | `ev_965342b8…`; `docs/myroom.md` §WEBAVATAR |
| `0xe` | `bgEffect.ojm` mode-2 index 14 (entry 15, `15`) | `0x493AB8` | `ev_b34db66e…` |
| `0x13` | `bgEffect.ojm` mode-2 index 19 (entry 20, `19_1`) | `0xA4C41` | `ev_e4fcbcbf…` |
| `0x14` | `bgEffect.ojm` mode-2 index 20 (entry 21, `19_2`) | `0x9C653`, `0xA4C21` | `ev_526b9960…`, `ev_00e91798…` |
| `0x18` | `bgEffect.ojm` mode-2 index 24 (entry 25, `25`) | `0x9B090`, `0xA415E` | `ev_357d6b03…`, `ev_138a6bae…` |
| `0x1b` | `bgEffect.ojm` mode-2 index 27 (entry 28, `23_남녀`) | `0x99BB7`, `0x9A3E2` | `ev_357d6b03…` |
| `0x1c` | `bgEffect.ojm` mode-2 index 28 (entry 29, `24_다른행성`) | `0x9941E`, `0x9A64F` | `ev_5bee92ef…`, `ev_357d6b03…` |
| `0x1f` | `bgEffect.ojm` mode-2 index 31 (entry 32, `27_dress`) | `0xA4AB9` | `ev_94d5c641…` |
| `0x20` | `bgEffect.ojm` mode-2 index 32 (entry 33, `33`) | `0xAC103`, `0xB235E` | `ev_7a46b073…`, `ev_ac6a40ed…` |
| `0x21` | `bgEffect.ojm` mode-2 index 33 (entry 34, `34`) | `0xB24A1` (team arrows in `FUN_004b22d0`; the master-byte exception skips the cue) | `ev_ac6a40ed…`; `docs/audio-cue-entry-stop-statics.md` |
| `0x22` | `bgEffect.ojm` mode-2 index 34 (entry 35, `35`) | `0xAC456`, `0xB2673`, `0xB6A1C` — all three are the Waiting music-select **open** (control `0x16200003`, master only) | `ev_4cc0d025…`, `ev_219d02ea…`, `ev_8e8941ea…`; re-attributed 2026-12-05 in §OPEN-2 (d) |
| `0x23` | `bgEffect.ojm` mode-2 index 35 (entry 36, `36`) | `0x8FF45`, `0x998F7`, `0xA4057`, `0xB840C`, `0xC2D34`, `0xC2E98`, `0xC827B` | `ev_ac6983f7…`, `ev_357d6b03…`, `ev_138a6bae…`, `ev_edb84748…`, `ev_4c1e77d4…`, `ev_26ac6479…` |
| `0x28..0x2e` | `O2PlanetNPC.ojm` mode-2 index `0..6` (boot row 1 base `0x28`) | `0x99360` (shopmaster press `0x14600053`: slot `0x28 + index`, index cycles `4→5→6→4`) — **ported 2026-12-06**, `0x99906` (`0x29`), `0x9A3E2`…`0x9B090` | `ev_5bee92ef…`, `ev_357d6b03…`; greeting cycle resolved 2026-12-05 (OPEN-11), bank + wiring 2026-12-06 |

Silent paths (pinned negatives, not missing rows): hover updaters `0x439000`
and `0x48E530`; queue posters `0x478D50`/`0x478C90`; the 1005
channel-refusal answer `0x55A110`; option reset/cancel `0x26200010/11`;
gated emblem and room-row branches listed in survey §5. Blank effect slots
`7, 8, 11, 12, 15–18, 26, 30, 36, 37` carry no sample and cannot sound.

## Shared-record rule and Avi once rule

- `SceneBgm::play_scene_music` pushes the exe pair unconditionally; the
  shell's `SceneBgm::cue` keeps a sounding track when the incoming
  selection is the same record, repeat mode, and gain
  (`crates/o2jam-audio/src/bgm.rs`). Guards:
  `same_record_cue_keeps_the_running_track`,
  `cue_switches_on_a_different_record`,
  `cue_restarts_when_the_backend_stopped_playing`,
  `cue_switches_on_a_repeat_mode_change`.
  Planet and its channel dialog both cue record 9; an emblem click must
  not restart `bgMainRoom.ogg` (ticket #27).
- Avi is `(8, once)`, not loop: guard
  `avi_launch_cue_selects_the_logo_record_once`; the exe's push is at file
  `0xF57D4`. A negative id silences (`negative_id_silences_a_playing_track`);
  one-based records are checked by
  `one_based_record_selects_the_matching_bank_entry`.
- Scene entries re-cue through `ScreenGame::enter_screen` /
  `visit_side` / `apply_tutorial_ojm_cue` (commits `1ae1667`, `5f2232b`);
  `recomp2jam::scene_bgm_cue` and `side_scene_bgm_cue` delegate to the
  shell tables. Guards: `scene_bgm_cues_follow_the_pinned_table`,
  `side_bgm_cues_follow_the_pinned_table`,
  `music_shop_cue_loops_record_ten`.

## Result `0x13` — matches #904

Live caller chain: state dispatch → `FUN_004C1B90` (file `0x1B90`,
`ev_1cbc946c4f582ac36fd98fa5e0bb05ebb4e4d102cfbda1aacf0740c62a9be16f`)
→ `FUN_00551820(0x13, 0)` (file `0x151820`; call `0xC1CAF`, pushes
`0xC1CA5`/`0xC1CA7`,
`ev_fa3f6f8b9b47e9c71918d9d900856410c3070ef80ef813da9626f4d186d15da3`)
→ bank sub-object `soundmgr + 0x340C0` (file `0x151832`)
→ `FUN_0054BC50` (`ev_78e65d82656b266c69966b80db8ed056ae97b06d35ba3b2b3231914113eef4a3`)
→ worker `FUN_0054BD60` (`ev_b34b89d839433a81104e6ad8be18bdb6b10440e872a93697a758c4487dd3bf09`).
Boot loader row 5 is `BGMwinter.ojm` (name file `0x27F898`,
`ev_9bbdb57205ab0ed5a98a941fb5005c7fe526eddb7da8574b7e29a10ab21b1836`),
mode-3 base `0xd` (file `0x27F894`,
`ev_884629791f26d1a5813e18d9488a3d01e6da5413a91122846ab881d470d7f4b1`);
mode-3 fetch ordinals are written at file `0x14EED9`. So slot `0x13`
is `0x0d + 6`: `BGMwinter.ojm` mode-3 entry 6, `bgResult.ogg`. Guards:
`result_slot_names_the_winter_bank_result_record`,
`result_cue_plays_bg_result_from_the_winter_worker_bank` (red-proven in
#904: removing the winter staging call failed the staged-slot assertion).
The stale guard
`finished_song_enters_result_and_cues_silence_until_its_bank_is_found`
stages a synthetic ten-slot bank and no longer claims an OPEN exe bank.

## Dialog-open cue trigger — OPEN, with a next step

Pinned: the Planet v4 cue `(9, loop)` covers both the bare board and the
channel dialog because `CStatePlanet` stays mounted at `parent+0xF6C`
while `parent+0xF64` is the phase flag. The emblem pick emits effect id 1
at `0x48E316`, not a scene re-cue; the dialog's stage virtual `0x474110`
calls only the dialog stager `0x432510` (callee dossiers
`ev_428d85156428fec2ded16691bfa0a2709a5f578c83ce3a55b6720198ca3c6a0d`,
`ev_298665c5d3b7b54c07b1d43a5427c5741acca29ce73e004916c0d640643c61b8`;
neither resolved callee set contains `0x551820` or `0x551870`). Static
evidence shows no separate dialog-open music cue; the emblem → visibility
edge itself is dynamic-only (`docs/overnight-evidence/e1-channel-dialog-trigger.md`).

**OPEN-10 resolved 2026-12-02 (static negative):** the unresolved call in
`FUN_00432510` (VA `0x432510`, file `0x32510`) is a control vtable method;
no stored pointer in the shipped 5,251,072 initialized bytes names the
selector, stop, or one-shot entry (`0x551820`/`0x551850`/`0x551870`).
There is no dialog-open re-cue. The shell's keep-running policy now has
exe-static support, and the emblem guard was mutation-proved red in this
lane. Full read and evidence ids in `docs/audio-open-items-statics.md`.

## OPEN-2 — closed statically (2026-12-05): Payment, Room dialogs, MUSELECT, MusicShop

One authoritative negative backs this section: the complete resolved
caller set of the one-shot emitter `0x551870` (37 procedures,
evidence `ev_aec42da8cf3d06e83ba042282293218043c26806de0a5cc155118dd16b6fbe91`,
Ghidra resolved-reference coverage `complete`). A procedure that is not
in that set contains no one-shot call at all, so every claim below is a
static negative, not an unfinished sweep. Indirect calls remain unknown
by definition; the OPEN-10 pointer sweep already covered the stored-address
route for this build.

### (a) Payment / Payment2 — entry music only, silent state code

- `CStatePayment` v4 `FUN_004f3590` (VA `0x4f3590`, file `0xf3590`) pushes
  `(3, loop)` at file `0xF3622`, stages five `0x1d40xxxx` control rects and
  `Shop_GemFont.ojs`, then calls `FUN_004f4330`, `FUN_004f38b0` and
  `FUN_004f3b30`; on a readiness failure it posts the generic modal
  `FUN_00478c50(DAT_0067e31c)`. No one-shot in the body.
- `CStatePayment2` v4 `FUN_004f4740` (VA `0x4f4740`, file `0xf4740`) is the
  same shape, four `0x1d40xxxx` rects, `FUN_004f4bd0` readiness, and on
  failure it posts modal type `1` with text `0x64b814`. No one-shot.
- Payment tick `FUN_004f33e0` (VA `0x4f33e0`, file `0xf33e0`) is an empty
  body; Payment2 tick `FUN_004f4570` (VA `0x4f4570`, file `0xf4570`) only
  repositions two web-window rects (`+0x84`/`+0x88` and `+0x94`/`+0x98`
  of the mounted host at `DAT_00762b44 + 0xf6c`).
- The web-billing arms stay silent too: the Payment EXIT handler
  `FUN_004f3d60` (file `0xf3d60`) and the Payment2 EXIT handler
  `FUN_004f5150` (file `0xf5150`) send host messages only
  (`docs/parity/coverage/payment.md`), and neither, nor the entry-time
  BACK presence test `FUN_004f4330` (file `0xf4330`), appears in the
  emitter caller set.

Evidence: batch `ev_d16af81ddee5a2629e40cf70bcaae41432d971451b1cd39650f07819a7fb0b6d`
(both v4 bodies), `ev_c5e170dddc149404e99af8e981fbc06b6025c41a76fb16354f1b646befd325e6`
(both ticks). Native match: the shell's Payment stand-in cues only the
side-record `3` and has no click cue, so no divergence was found and no
port was made.

### (b) Room create / password dialogs — both silent

The dialog block codes resolve their dispatchers by immediate search over
`.text` (`ev_19b80ccf2cc2a8dc5526d36c06228dad253d17f6a2559f29a235b14c15a24df6`,
`ev_f9993398fc108bf82a6cd702c1ca4da8d70625ea08ae84c02e0a266b5e9198a2`,
`ev_fc450c8e849aea3541a4c2f4240921c935768ea53ec6b3f077be2c6f42eaa492`,
`ev_f9f0ca514ec03dff04e841a1060ebc46ff055c8a5ad3c3d40e6e1fc0e5a6ae3e`):

- Create sheet `IDC_BUTTON_DCROOM_CREATE 0x24200002` /
  `IDC_BUTTON_DCROOM_CANCEL 0x24200003` are compared in `FUN_00436360`
  (VA `0x436360`, file `0x36360`). CREATE builds the `0x7d4` (2004) body
  on tab word `+0x238 == 7` and the `0xbb8` (3000) body on `== 8`, posts
  modal `100`, and answers two refusals with modal `1`; CANCEL posts modal
  `100` then `FUN_0048ef00`. The key mapper `FUN_004369b0` (VA `0x4369b0`)
  routes Enter/ESC to those same two codes and stays silent.
- Password sheet `IDC_BUTTON_DPASSWORD_OK 0x28200004` /
  `IDC_BUTTON_DPASSWORD_CANCEL 0x28200005` are compared in `FUN_00456ee0`
  (VA `0x456ee0`, file `0x56ee0`): OK sends the `0xbba` (3002) body only
  when the typed password is non-empty, then posts modal `100`; CANCEL
  posts modal `100` then `FUN_0048ef00`. The input pump `FUN_00457100`
  (VA `0x457100`) maps key `9` to OK and key `8` to CANCEL, silent.

Neither dispatcher nor either key mapper is in the emitter caller set, and
the queue posters `0x478d50`/`0x478c90` were already pinned silent, so the
pinned create/password cue set is **empty**. Evidence for both bodies:
`ev_1c06b57f392f87c2951dffc4379e4799ebac6ca9caedeabb36ccefac99151a9b`.
Native match: the shell's `CreateRoomForm`/`PasswordForm` commits are
silent, so no port was made.

### (c) Waiting START — pinned and ported (detail from the re-read)

The START arm sits in `FUN_004b22d0` (VA `0x4b22d0`, file `0xb22d0`). The
cue `0x551870(0x20, 0)` at file `0xB235E` is reached only when the seat
word `+0x141` is clear and the modal probe `FUN_00556680(0xfc2)` answers
zero; the download stand and the group gate run after it. Slot `0x20` is
mode-2 index 32 (entry `33`) of `bgEffect.ojm`. The shell already emits
`UiEffectId::WaitingStart` after its download guard and before the
verdict, and the download-stand negative is guarded. Evidence: same batch
as (a), `ev_d16af81ddee5a2629e40cf70bcaae41432d971451b1cd39650f07819a7fb0b6d`;
`docs/audio-cue-entry-stop-statics.md` §"Waiting cue set".

### (d) Shared-handler attribution — slots `0x22` and `0x21` are Waiting, not Shop

The inventory's earlier label "shared shop-confirm/tab families" is corrected:
both handlers read the Waiting control block `0x162xxxxx`.

- `FUN_004b2540` (VA `0x4b2540`, file `0xb2540`) compares
  `IDC_BUTTON_SWAIT_MUSELECT 0x16200003`, the master skill selectors
  `0x16202056`/`0x16202057`, and `IDC_BUTTON_SWAIT_CHANGE_TITLE 0x16200047`,
  then hands every other code to the Waiting base handler `FUN_004b81e0`.
  Its MUSELECT arm runs only when the master byte `0x77cd30` is set; with
  no dialog held (`0x779964 == 0`) it posts host message `0x7ee`, otherwise
  it restages the music-select dialog, cues slot `0x22` at file `0xB2673`
  and posts modal type `7` for `0x16200003`. A non-master press emits only
  host message `0xfd3` and no effect.
- `FUN_004b6620` (VA `0x4b6620`, file `0xb6620`) carries the same trio on
  its message `0x7ef` arm (file `0xB6A1C`): restage, cue `0x22`, modal `7`
  for `0x16200003`, then set `0x779964 = 1`.
- `FUN_004ac280` (VA `0x4ac280`, file `0xac280`) is the dialog-restore
  handler for the same control: it clears the `0x16500070`/`0x16500074`
  plates, and when the held-dialog word `0x77ee86 == 2` it restages, cues
  `0x22` at file `0xAC456` and posts modal `7` (evidence
  `ev_00f1c4d01b025534d209a400a2d97a14c4ab1d7c22cd9737900ff29074bb5eb6`).
  So slot `0x22` is the music-select **open** cue, reached from three
  Waiting hosts.
- Slot `0x21` (file `0xB24A1`) is the team-arrow cue in `FUN_004b22d0`,
  already pinned with its `0x77cd30`/`0x77cd32` exception in
  `docs/audio-cue-entry-stop-statics.md`.

Evidence `ev_d16af81ddee5a2629e40cf70bcaae41432d971451b1cd39650f07819a7fb0b6d`.
All three `0x22` hosts are Waiting; no Shop handler carries `0x22`.

### (e) MusicShop preview and EXIT

The MusicShop control dispatcher is `FUN_004c7f70` (VA `0x4c7f70`, file
`0xc7f70`). It is in the emitter caller set for exactly one arm:
`IDC_BUTTON_MSHOP_EXIT 0x1a200008` (file `0xC827B`) cues slot `0x23`, posts
modal type `2`, then sends host message `0x138f` (5007) — the same 5007 the
shell already stages through `pending_exit_shop`. The preview plate
`IDC_BUTTON_MSHOP_OPENVIEW 0x1a200003` (file `0xC7F9F`) only toggles the
face, resets the page helper (`FUN_0042f560`/`FUN_0042f870`) over the six
`0x1a20007e..83` plates and repaints: **no one-shot**. The row-rectangle
arm `0x1a01802c..31` and the pager/tab arms are silent as well; the tab
arms call the page helper, which is the media-page selector, not the audio
group.

So the pinned MusicShop cue set is: record `10` on entry, slot `0x23` on
EXIT, nothing on preview. Evidence `ev_fdc5400cc8c00458619ecb37a9d0dba6a704bb7baa8d8478f360971e6216944f`.
The earlier `0x23` label "side-scene confirm" was loose: the arm is EXIT.

### (f) Native divergences found by (d) and (e) — two cues ported

1. **Waiting MUSELECT open, slot `0x22`.** The shell's master MUSELECT arm
   staged the song dialog with no effect. Port: `UiEffectId::WaitingMusicSelect`
   (slot `0x22`), cued in `ScreenGame::click_waiting_button` at the master
   MUSELECT branch before the dialog restage.
2. **MusicShop EXIT, slot `0x23`.** The BACK plate left the side with no
   effect. Port: `UiEffectId::MusicShopExit` (slot `0x23`), cued in
   `ScreenGame::click_music_shop` on `MusicShopAction::BackToLobby` before
   the 5007 stage.

## Guards added by this lane (2026-12-05)

All four run without game data (synthetic marker banks, null sink).

| Guard | Live chain | Exe pin |
|---|---|---|
| `screens::game::game_tests::waiting_mu_select_cues_the_pinned_music_select_open_slot` | `window.rs::route_mouse_edge` → `InputSnapshot` → `ScreenGame::ingest_snapshot` → `click_waiting_button` → master MUSELECT branch → `ScreenGame::cue_ui_effect` → `AudioBackend::play_key` | `FUN_004b2540` file `0xb2673` (slot `0x22`), evidence `ev_d16af81d…` |
| `screens::game::game_tests::non_master_mu_select_cues_no_effect` | same chain, guest room | `FUN_004b2540` non-master arm (host message `0xfd3`, no cue) |
| `screens::game::game_tests::music_shop_exit_cues_the_pinned_back_slot` | `main.rs::run_play` → `GameLoop::ingest_snapshot` → `ScreenGame::click_music_shop` → `music_shop_action_at` → `BackToLobby` → `cue_ui_effect` | `FUN_004c7f70` file `0xc827b` (slot `0x23`), evidence `ev_fdc5400c…` |
| `screens::game::ui_effect::tests::waiting_music_select_and_music_shop_exit_name_their_slots` | seam: the slot table is the whole behavior of the two new variants | both call sites above |

Mutation proofs (`scripts/mutate.sh`, both exit 101, assertion failures,
tree restored clean):

1. `--file crates/o2jam-shell/src/screens/game/mod.rs --from '            self.cue_ui_effect(UiEffectId::WaitingMusicSelect);' --to '            let _ = UiEffectId::WaitingMusicSelect;' --test screens::game::game_tests::waiting_mu_select_cues_the_pinned_music_select_open_slot`
   → `assertion left == right failed: master MUSELECT cues cache slot 0x22`,
   `left: [1, 9]`, `right: [1, 9, 34]`.
2. `--file crates/o2jam-shell/src/screens/game/mod.rs --from '            self.cue_ui_effect(UiEffectId::MusicShopExit);' --to '            let _ = UiEffectId::MusicShopExit;' --test screens::game::game_tests::music_shop_exit_cues_the_pinned_back_slot`
   → `assertion left == right failed: MusicShop EXIT cues slot 0x23`,
   `left: [1, 9]`, `right: [1, 9, 35]`.

## Shopmaster greeting guards (2026-12-06, OPEN-11 wiring)

| Guard | Live chain | Exe pin |
|---|---|---|
| `screens::game::game_tests::shopmaster_press_cycles_the_npc_greeting_voice_slots` | `main.rs::run_play` → `GameLoop::ingest_snapshot` → `click_side_screen` → `ScreenGame::click_shop` → `shop_action_at_on_board(0x14600053)` → `ShopState::take_shopmaster_greeting` → `cue_ui_effect` → `AudioBackend::play_key` | `FUN_00498bc0` file `0x98bc0` (slots `0x2c/0x2d/0x2e`), `ev_b236b6fb…`; initial `4`, `ev_82458183…` |
| `screens::game::game_tests::shopmaster_greeting_plays_the_installed_npc_voice_bank` | same chain, with the installed `O2PlanetNPC.ojm` PCM staged at the pinned slots and every `play_key` push compared against the archive's own decode | same pins; data-gated on `install-root/O2Jam/Music/O2PlanetNPC.ojm` (skips cleanly without) |
| `recomp2jam::ui_effect_tests::installed_npc_voice_bank_fills_the_greeting_slots` | `main.rs::run_play` → `session::attach_initial_audio` → `load_ui_effect_bank` → `stage_ui_effect_bank` | loader `FUN_00550db0` `ev_23e47534…` (one merged `0x34`-slot cache), row bases `ev_a9fb8aef…`; data-gated |
| `screens::game::ui_effect::tests::shopmaster_greeting_names_the_three_npc_voice_slots` | seam: the slot table plus the press cycle is the whole behaviour of the new variant | pins above |

Mutation proofs (`scripts/mutate.sh`, all exit 101, assertion failures,
tree restored clean):

1. `--file crates/o2jam-shell/src/screens/game/mod.rs --from '                self.cue_ui_effect(UiEffectId::ShopMasterGreeting(greeting));' --to '                let _ = UiEffectId::ShopMasterGreeting(greeting);' --test screens::game::game_tests::shopmaster_press_cycles_the_npc_greeting_voice_slots`
   → `assertion left == right failed: the shopmaster voice cycles
   O2PlanetNPC slots 0x2c/0x2d/0x2e and wraps to 0x2c`, `left: []`,
   `right: [44, 45, 46, 44]`.
2. Same mutation against
   `--test screens::game::game_tests::shopmaster_greeting_plays_the_installed_npc_voice_bank`
   → `assertion left == right failed: the four presses play the installed
   NPC voices 4, 5, 6, 4`, `left: []`.
3. `--file crates/o2jam-shell/src/screens/game/ui_effect.rs --from '            Self::Third => Self::First,' --to '            Self::Third => Self::Third,' --test screens::game::game_tests::shopmaster_press_cycles_the_npc_greeting_voice_slots`
   → `assertion left == right failed: the shopmaster voice cycles …`,
   `left: [44, 45, 46, 46]`, `right: [44, 45, 46, 44]` (the wrap).
4. `--file crates/recomp2jam/src/main.rs --from '        NPC_VOICE_BANK_BASE,` + newline + `        NPC_VOICE_BANK_VERSION,' --to '        UI_EFFECT_BANK_BASE,` + newline + `        NPC_VOICE_BANK_VERSION,' --test ui_effect_tests::installed_npc_voice_bank_fills_the_greeting_slots`
   → `assertion failed: slot 0x2c must carry the O2PlanetNPC greeting entry 4`
   (the row-1 base mis-mount).


## OPEN-3 — Tutorial record map pinned: page P plays record P−1 (2026-12-05)

The record question is now settled statically; the sample identity inside
`Tutorial.ojm` stays a local-data fact, not an exe fact.

- **Mount.** `FUN_004f0950` loads `Tutorial.ojm` and calls `FUN_0048bfd0`
  → `FUN_0042fb30` (VA `0x42fb30`, file `0x2fb30`), which stores the bank
  at `+4`, the player kind `1` at `+0x14`, the start word `1` at `+0x16`,
  the scene words at `+0x18`/`+0x1c`, and the bank's record count
  (`FUN_0041e140`) as the page limit. `FUN_00430130(1)` (VA `0x430130`)
  stores that start word and dispatches the bank object's vtable slot
  `+0x1c` with it — a load/mode call, not a track literal. Evidence
  `ev_3758d2ed686f0861272900cd19b5113cc51ed929807680fa285b32437a167a0b`.
- **Page → record.** The media-page helper `FUN_0042f870(page, limit)`
  (VA `0x42f870`, file `0x2f870`) stores `page` at `+0x164`, clamps it to
  the limit at `+0x148`, then calls `FUN_0042fe40(page−1)` (bank selector:
  `+4` for kind 1) and `FUN_0041e0f0(page−1)` (VA `0x41e0f0`), which writes
  the zero-based record `page−1` at `+0x134` only when it is below the bank
  record count. So page `P` plays record `P−1`; page `0` computes record
  `−1` and selects nothing. Evidence
  `ev_f172fbdb1aab19ede8338ab362fda62ff3f482ddaa83b0ede79453d558bd98ce`.
- **When.** Tick `FUN_004f19e0` (file `0xf19e0`) reads the page word at
  `+0x233` and a 13-word deadline table at `+0x226..+0x232`. When the media
  clock (`FUN_005711e0`) passes the current page's deadline it re-selects
  page `0` (no record), arms a `1000` ms hold timer at `+0x234`/`+0x235`
  and advances the page; the next tick after the hold selects the new page.
  A page past `12` plays immediately instead of waiting for a deadline. The
  page mode is `DAT_0077cd33 == 5`.

Native match: `ScreenGame::advance_tutorial_page` cues one-based id `P`
(bank index `P−1`) after incrementing its page word, and the entry cue
`TUTORIAL_OJM_BGM_RECORD = 1` is bank index `0` = the record the mounted
player carries before its first explicit selection. No divergence found;
no port was made. Residual, stated rather than hidden: the exe holds
`1000` ms between the page change and the new record, and plays the last
page without a deadline; our pump cues at the deadline table directly.
Both are timing-only and need the owned-sink capture to be worth changing.

## OPEN-6 — Playing sample table pinned; `+0xb54` read and closed

**Table writer (pinned).** `FUN_005734e0` (VA `0x5734e0`, file `0x1734e0`)
is the only caller of the sample inserter `FUN_00551250` (VA `0x551250`,
file `0x151250`) — the one function that writes the table at `+0x34220`.
It derives the bank directory from the chart path (strips the file name,
appends a backslash, stores it at `+0x7e4`), opens the bank through
`FUN_0054ea90`, then walks the entries with the pinned fetcher pair
`FUN_0054ebe0`/`FUN_0054eca0` and inserts each decoded sample:

- entry flag word `+0x28` with bit `0x80000000` **clear**: id = the low
  half of the field `+0x2c` combined with the high word of `+0x30`;
- bit `0x80000000` **set**: only when the caller's byte array
  `param_2[id]` is nonzero, id = `+0x2c + 1000` (0x3e8).

`FUN_00550820` (VA `0x550820`) clears the whole table — `8000` bytes at
`+0x34220` = 2000 slots, matching the `id > 1999` refusal in `0x551b20` —
together with the `0xd0`-byte one-shot slot table at `+0x34150`; its only
caller is `FUN_00550690`. Evidence
`ev_596aceb45a6e2e727960f3a04d05c388e08b3ddb3dc416be41781745ac4191e6`,
`ev_9fe5fc42fc8b4a49160fad8227c4a6b1b3245b5ddbfcffcbc1624008795c4f8f`,
`ev_c772de1449e5c02b5c07a00ffc71922dbcf67b5568e0043b69db23015b5b6099`,
`ev_85550c6a7d544a5b119b6f1cdd80e59b2631b22e9cd1950d5656afb2882075aa`.
This is the bank mapping the inventory asked for: a song's own OJM fills
the 2000-slot chart table, split into the chart-id group and the `+1000`
group, and `decode_note_value`'s `value − 1` / `+0x3e8` arithmetic
(`0x5703f0`) reads exactly those two groups.

**`+0xb54` (closed 2026-12-06).** The strike path refuses when it reads `1`.
It is one word, not a per-lane array: the lane pass `FUN_0056ddf0` returns
early when it reads `1`, and the render messages `(0x12, 100, lane, ·)`
and `(0x12, 0x65, lane, ·)` forward its value. A live stopped read of the
song object gives **0**, and the only `+0xb54` displacement store in the
whole image belongs to a libvorbis codebook state (see the second rig read
below).

The history of that search follows, kept so the refuted hypothesis stays
visible: the only literal store in `.text` writes that zero, no instruction
stores `1` to it through a plain disp32, and the search then went looking for
a base-plus-index store in `FUN_005c18d0`'s caller.

**Hypothesis 2026-12-06 (senior read, `ev_c7e8c85e…`).** The only caller
of `FUN_005c18d0` is `FUN_005c2b80` (VA `0x5c2b80` / file `0x1c2b80`), a
Huffman-tree builder over the note-symbol frequency array. It keeps one
shared dword array at object `+0xb5c`: a bottom heap grows up
(`+0xb5c + k*4`, k = 1,2,…, count word `+0x1450`) and a top output stack
grows down from k = 0x23c (top pointer word `+0x1454` starts at `0x23d`,
decrement-then-store, two stores per merge). When merges reach 288 the
top pointer passes k = −1 (`+0xb58`) and k = −2 (`+0xb54`): the store
`*(int *)(obj + 0xb5c + top*4)` with a computed base is exactly the
store shape the byte sweep could not see. The stored values are node
indices, so `+0xb54 == 1` would mean the 288th merge's second pop is
node 1 — chart-dependent, which conflicts with the field reading as a
plain flag. Asm check 2026-12-06 (`ev_4f91e92e…`, `ev_36c4e9b9…`):
CONFIRMED — `MOV [ESI+0x1454], 0x23d` (file `0x1c2bab`), both top
stores `MOV [ESI+ECX*4+0xb5c], …` (file `0x1c2cc0`/`0x1c2cd3`), the
post-loop root store (file `0x1c2d53`, so 2n−1 top stores total), and
the reader `MOV EDX, [ECX+0xb54]; CMP …, 1` at file `0x16de59` on the
mode-1 arm (word `0x77ee84` == 1). Layout is tight: array k ∈ [0,572]
ends at `+0x144c`, count word at `+0x1450` — k = −2 is exactly
`+0xb54`. Threshold: n ≥ 288 leaf symbols (leaf count = chart header
word, `param_1[2]+0xc`). Unresolved: whether the reader's `param_1`
and the builder's ESI are one object, and whether real charts reach
288 distinct symbols. **Refuted 2026-12-06 (lane `rig-b54-second`)**:
the builder's base is a libvorbis codebook state, not the song object —
`FUN_005c30e0` builds two codebooks at `+0x2c6`/`+0x2c9` and bit-packs them
into an output buffer, and `FUN_005c18d0` clears `+0xb48`, which on the song
object is the lane-sink pointer. The equal offsets are a coincidence. The
read below settles the field itself. Evidence `ev_a4efc604c6cb8e040349df652c15dbddb271b224f0f3811ce01e565c5c4d8249`
(`FUN_0056ddf0`), `ev_3d5ed5a07973f88477ea8221934e04089d2cfadfba72937a4b166a43dddeebb2`
(`FUN_005c18d0`), `ev_43411550dfd545efa0ab969554005ead4c29af4b9b3527bf9808910bbd2d2163`
(byte sweep for the `0xb54` displacement).

**Rig read 2026-12-06 (lane `rig-stopped-state`): NEGATIVE, blocker named.**
Two Wine boots reached the gameplay stage under `winedbg` and were stopped
once each (`~/scratch/rig-stopped-state/play1`, `play3`; pack `play3`
provenanced, manifest sha256 `3fa8b806a98c…`). Playing **is** reachable now —
the host's `4048` tick-sync (#378) carries the guest past Loading, so the
Attempt-13 wedge note in `docs/overnight-evidence/e2-attempt13-wedge.md` is
stale. The read still failed on the object base: `[0x762b44]` → parent
`0x0205bb38`, `[P+0xF6C]` → current state `0x058269a0` (vtable `0x64b39c`, RTTI
`.?AVCStateNormalPlaying@@`, evidence `ev_773e4fcf3fee1789f960c569918a1f2dbb9d9a3ecab9e0f9981fb4e4f627ae74`),
but that object's `+0x7e4` holds MSVC debug-heap filler
(`0xbaadf00d`) and `+0xb54` is `0`, so the state object is **not** the object
the lane pass and the builder work on; reporting `0` would be a false datum.
The word at `0x77ee84` read `0` in both stops (word at `0x77ee86` = 3,
MemberRole), both taken outside play — the life bar empties with no input and
the stop landed after `GAME OVER`.

Static pins that name the base for the next attempt: the chart loader
`FUN_00571d60` (VA `0x571d60`, file `0x171d60`) and its only caller
`FUN_0056ffa0` (VA `0x56ffa0`, file `0x16ffa0`) are **member functions of the
game object** — the loader builds the note channels at `+0x42c + n*0xc`,
fills the 1000-byte chart-id map at `+0x704`, writes the vector
self-reference `*(obj+0x4fc) = obj+0x4f0`, then calls the table writer
`FUN_005734e0`; the rating sink `FUN_0056e170` (VA `0x56e170`) receives the
same object as `param_5` and forwards `+0xb54` into its `(0x12, 100, lane, ·)`
message. Evidence `ev_4ec151abb00953b8148e394250eb4d534406567e933ef4a1325758b1ec3bcb03`,
`ev_8c55da50fdac36f75fc1889be269a486d696bd63f17dcd8a2fc41a427cf1f145`,
`ev_8d12957b4dd9dbfc885335a496c71f49cff9f2b2b60bb6ee0a23cab5330b6b6f`,
caller edge `ev_397a599d613905c28449d395e7faa3839fecb71916ef38b963cb9d461a711359`.
Four Playing boots were attempted; three reached Playing (all stopped after
`GAME OVER`) and one stayed in the Waiting room — the `4010` → Loading step
is not deterministic per boot, so a Playing stop must be detected from the
painted play stage, not assumed from a fixed wait. Method and full
transcript: `~/scratch/rig-stopped-state/findings.md`.

**Rig read 2026-12-06, second attempt (lane `rig-b54-second`): `+0xb54` = 0,
and the writer is refuted.** The base took one static hop. The Playing
state's enter method `FUN_004db6e0` (VA `0x4db6e0`, file `0xdb6e0`) fans out
on the mode word `word [0x77ee84]` and hands `*(this+0x620)` to the song-start
method `FUN_005702b0` (VA `0x5702b0`), so **the song object is
`[state+0x620]`**; `[state+0x6d8]` is the second song on the two-song arms.
That method stores the lane sink at `+0xb48`, a self-pointer at `+0x958` and
the word 2 at `+0x3c`; the chart loader is the sub-object at `+0x134` (its
`+0x42c` lanes, `+0x4f0` vector and `+0x7e4` bank string land at `G+0x560`,
`G+0x624` and `G+0x918`). Evidence `ev_532e261f…` (state enter),
`ev_1b8a4395…` (song start), `ev_0ccdb81e…` (loader `+0x134`).

One stop in a live NORMAL-mode 7-key song (`o2ma757.ojm`, room music id 757)
6.8 s after the play HUD, `Ctrl-C` latency 0.1 s (pack
`~/scratch/rig-stopped-state/play9`), read: `[0x762b44]` → `0x0205bb38`,
`[P+0xF6C]` → `0x02dc2700` = S, `[S+0x620]` → **`0x057e13c8` = G**; on G
`+0xb48` = `0x0056e170` (lane sink), `+0x958` = G, word `+0x3c` = 2,
`+0x10..0x2c` = seven ints of 2 (the lane speeds the sink reads), `+0x630` =
`G+0x624` (loader self-reference), `+0x960` = 7 lanes, `+0x918` =
`"o2ma757.ojm"` — so the base is the loaded song; **`+0xb54` = 0**, with
`+0xb50` = `+0xb58` = 0 and the whole `+0xb40..+0xb5c` block zeroed while
untouched neighbours hold debug filler `0xbaadf00d`, so 0 is a written zero.
Word `0x77ee84` = **0** (NORMAL), word `0x77ee86` = 3 (MemberRole), byte
`0x77cd33` = 5.

The writer is refuted, not merely unfound: the mode-0 arm returns before it
reads `+0xb54` (`0x56de3d`..`0x56de51`), and a full-image byte search finds
exactly one instruction storing to a `+0xb54` displacement — `0x5c1917`
inside `FUN_005c18d0`, the Vorbis codebook cleaner, whose base also carries
`+0xb48`/`+0x1454`/`+0x16a8` and is the encoder state, not the song object.
So `G+0xb54` has no displacement writer reachable from the song object: the
early return at `0x56de62` is dead code in this build and the port needs no
branch on it. Evidence `ev_e04570e1…`
(the one store), `ev_00a22543…` (no imm32 form), `ev_d82a2e68…` and
`ev_058f55ee…` (the object split). Method, transcript and the four
discarded boots: `~/scratch/rig-stopped-state/findings-b54.md`.

## OPEN-7 — resolved as a misattribution (fresh read)

Re-read of `FUN_004a3eb0` (VA `0x4a3eb0`, file `0xa3eb0`): the whole body
compares its argument with `0x15200058` and, only on a match, calls
`0x551870(0xd, 0)`. Control `0x15200058` is the MyRoom WEBAVATAR plate
(`docs/myroom.md`), so effect `0xd` has no Result host. Fresh evidence
`ev_8dcd4ad79e9bbf02c2ced095c34a5d093a2482068389ab35348a3deaa8c1d9b2`.
The shell's `UiEffectId::WebAvatarNotice` already carries it.

## OPEN-9 residual — the stop flag never reaches the one-shot player

The scene-music stop `0x551850(flag)` forwards to `FUN_0054bce0` (VA
`0x54bce0`, file `0x14bce0`), which sets bit `0x2` in the music player's
flag word at `+0x80` and, when the flag is nonzero, also bit `0x4`; it then
resets and signals the player's own events and waits at most `1000` ms.
The music worker `FUN_0054bd60` (VA `0x54bd60`, file `0x14bd60`) is the only
reader of that word: its stop arm (bit `0x2`) stops the voice, signals
completion and clears `0x2|0x4`, and no arm tests bit `0x4`. The one-shot
player is a different object: `0x551870` reads its own sample table at
`+0x34150`, its own volume word at `+0x3616c`, and stops only the sample it
is about to replace. So `0x551850(1)` cannot silence an active UI one-shot.
Our client's voice-only stop therefore matches the exe, and the residual is
closed as a negative rather than ported as a guessed stop API. Evidence
`ev_39ec2ae941a7d4e132b6e82f559d8114d263d280a5d5faed8fee7805a5c198d2`,
`ev_c3d02c72f5cecfa2d13abbdaf2141a6e01b9921a587bf122ed87545ca59bf747`.

## OPEN-11 — resolved and WIRED: the shopmaster greeting cycles 0x2c → 0x2d → 0x2e

Control `0x14600053` (`IDC_IMAGE_SSHOP_SHOPMASTER`, the Item Shop
shopmaster plate) is handled in `FUN_00498bc0` (VA `0x498bc0`, file
`0x98bc0`). That arm cues `0x551870(DAT_0067e018 + 0x28, 0)`, then
increments the global and wraps it to `4` once it exceeds `6`, and sets
`+0x2354 = 1`. The global's initial dword in the shipped image is `4`, so
the greeting cycles slots `0x2c`, `0x2d`, `0x2e`, `0x2c`, … — mode-2
indices `4/5/6` of `O2PlanetNPC.ojm` (boot row 1, mode-2 base `0x28`).
Evidence
`ev_fab38556f6887eda4714ed677722e56dfa52d0ccedde506774ecb38089641e94`
(body), `ev_028d2a07575a39b5718afa7837a82627c21d9185760fd4541e8afb72248eb04c`
(the five `DAT_0067e018` sites in `.text`, all inside this function),
`ev_82458183e7edcc8adbc30fbac48beab4093200016fbec6e62f45ad26b5f316fe`
(the initial value `4`).

### The bank: one merged one-shot cache, not a second handle

2026-12-06 REA read (batch
`ev_23e475341762311355b441470328949b7abfe0118c606639fb20ec5203fe78aa`):
the per-row loader `FUN_00550db0` walks one archive's entries and, for a
mode-2 entry, computes `slot = fetch ordinal + row-base` and writes
`+0x34150 + slot*4` inside a single array of `0x34` pointers, freeing any
pointer already there; `slot >= 0x34` is skipped. The mode-3 branch uses
the row's `+4` base and its own `0x17`-slot cache. `FUN_00550ae0` runs the
loader for rows `0..6`. The one-shot emitter `0x551870` reads that same
`+0x34150 + id*4` array, so `bgEffect.ojm` (row 0, base 0) and
`O2PlanetNPC.ojm` (row 1, base `0x28`) share one namespace: slots
`0..0x27` come from `bgEffect`, `0x28..` from the NPC bank and the later
rows. No second bank handle exists to mount.

`O2PlanetNPC.ojm` is plain PCM16 (`OJM` container, `flags 0`,
`docs/file-formats/ojm.md`): read through the plain descriptor, its seven
mode-2 bodies decode as natural onsets, while the 16/17-way descriptors
turn the same bodies into full-scale noise. Our loader therefore decodes
row 1 with version `0` (`NPC_VOICE_BANK_VERSION`) and row 0 with `2.8`.

**Wired 2026-12-06.** `main.rs::load_ui_effect_bank` stages both rows into
one `0x34`-slot table; `UiEffectId::ShopMasterGreeting(ShopGreeting)`
names slots `0x2c`/`0x2d`/`0x2e` and `ShopGreeting::next` is the pinned
`4 → 5 → 6 → 4` cycle; `ScreenGame::click_shop`'s `ShopAction::ShopMaster`
arm cues it (state kept in `ShopState`, the analogue of `DAT_0067e018`).

**Two hosts read the control, one cues.** `FUN_00499760` (VA `0x499760`,
file `0x99760`) also has a `0x14600053` arm, and it does exactly one write
— `+0x8d5 = 1` — with no emitter call anywhere in it (evidence
`ev_9c17ae13c0e8e983906a360aa38ea1fd3cda18e196401b6c898096f49aa3adbb`).
The voice cue lives only in `FUN_00498bc0`. This corrects the `docs/shop.md`
#877 note that placed "sound slots `0x28+`, flag `+0x2354`" in
`FUN_00499760` at file `0x4998b3`: that offset sits in the bag-cell case
`0x1460003d..46`, which cues slot `0x18` (`FUN_00551870(0x18, 0)`), not an
NPC voice. Our port therefore sets the flag and cues once, in one press.
Guards: `shopmaster_press_cycles_the_npc_greeting_voice_slots` (live
chain, synthetic bank), `shopmaster_greeting_plays_the_installed_npc_voice_bank`
(data-gated on `O2PlanetNPC.ojm`: the four presses push the archive's own
entries 4/5/6/4 through `play_key`),
`installed_npc_voice_bank_fills_the_greeting_slots` (data-gated: the
loader puts those entries at `0x2c..0x2e` and leaves the `bgEffect`
slots intact), and `shopmaster_greeting_names_the_three_npc_voice_slots`
(seam). Mutation proofs in §Guards added by this lane.

Residual, recorded not guessed: the shop dispatcher stops the NPC slots
`0x28..0x2e` before every control dispatch (`FUN_00551a90` per slot at the
head of `FUN_00498bc0`), so in the exe a greeting voice is cut when any
further shop control is pressed. `AudioBackend::play_key` mixes over the
playhead and has no per-slot stop, so our greeting plays out; every other
UI one-shot shares that gap.

## OPEN ledger



| Id | Missing fact | Next evidence step |
|---|---|---|
| OPEN-1 | Which handler hosts the generic accept cue in `STATE_AVI` | **Resolved 2026-12-02**: `FUN_004f5b30` (file `0xF5B30`) calls `0x551870(1,0)` then `0x478c90(100,0,0,0)`; evidence `ev_0fdcccc4ab291113ff06fecb968c6457a36ce08041247192f45962132c4a8998` (batch_decompile) and `ev_242d71f8d596d3bb510869e2b02174426c0530fb5abed694af8bd184a3bf20b7` (xref for the RTTI string, none found) |
| OPEN-2 | Cue set for Payment/Payment2, create/password dialogs, Waiting START branch, MusicShop preview and shared-handler attribution | **Resolved 2026-12-05 (static-first)**: the emitter caller set (`ev_aec42da8…`) proves Payment/Payment2, both Room dialogs, the MusicShop preview and the Waiting non-master arm silent; `0x22` is the Waiting MUSELECT open and `0x23` is the MusicShop EXIT (both ported, see §OPEN-2). No live capture is needed for the negative; only a capture contradiction reopens it |
| OPEN-3 | Which `Tutorial.ojm` mode-3 record the exe plays at entry and on page N | **Resolved 2026-12-05**: the mounted player selects record `page − 1` through `FUN_0042f870` → `FUN_0041e0f0`; our port cues the same map. Residual: the exe's `1000` ms hold and its last-page immediate rule are timing-only, and only a capture contradiction reopens them |
| OPEN-4 | UI-effect calls inside `CStateTutorial` handlers | **Resolved 2026-12-02 (negative)**: tick `FUN_004f19e0` (file `0xF19E0`) and its callees contain no `0x551870` call; evidence `ev_5470ee667be2e9d124f509e5315805edd2bae2a1cc9facfca9a6b4ffb26a2657` |
| OPEN-5 | Loading-gate music and cue set | **Resolved 2026-12-02**: static read of `0x4E47A0` + tick `0x4EA8B0` found no `0x551820`/`0x551870` calls; silence stand-in is an exe-supported negative. Evidence `ev_400c9e9585c5a92726a42d81fd2fc559533292c90a285c4398a43c03f88c5047` |
| OPEN-6 | Per-song Playing bank entry and in-song scene/gain path | **Resolved 2026-12-06**: the `+0x34220` writer is `FUN_005734e0` → `FUN_00551250`, ids from the entry plus the `+1000` group, 2000 slots, reset by `FUN_00550820`. `+0xb54` is a word of the song object `[state+0x620]`: a live stopped read in a NORMAL-mode song gives **0**, the only `+0xb54` displacement store in the image is the Vorbis codebook cleaner on its own object, and the lane pass never reads the word on mode 0 — so the port needs no branch; evidence `ev_e04570e1…` |
| OPEN-7 | Host for effect id `0xd` at `0x4A3ED4` | **Resolved 2026-12-05**: `FUN_004a3eb0` tests control `0x15200058` (MyRoom WEBAVATAR) and cues `0xd` only there; Result has no `0xd` host. Evidence `ev_8dcd4ad7…` |
| OPEN-8 | Lanking music and cue set | **Resolved 2026-12-02 (negative)**: block builder `FUN_00504a40` (file `0x104A40`) contains no `0x551820`/`0x551870` call; shell stays silent (`-1`); evidence `ev_bb78ffa2197316a0e66fb07204970ea679d82b3f0d7ff16ba6db9b12dc5190d8` and `ev_ede022c153dd33f86598a84d1e3db5787f97baba0f042b42e73609ac7ea4eb14` |
| OPEN-9 | PCM behind preview id `(0, loop)` | **Resolved 2026-12-02**: id 0 has no mode-3 record; `FUN_0043af70` silences on Sound-tab entry and the native gap is ported with a red-proved guard. **Residual closed 2026-12-05 (negative)**: the stop helper `FUN_0054bce0` writes its extra bit on the music player's own flag word, and the one-shot player shares neither that word nor that object, so no port is needed |
| OPEN-10 | Dialog-open re-cue / visibility edge | **Resolved 2026-12-02 (negative)**: vtable-pointer sweep over all initialized bytes plus the stager decompile; no re-cue path. Regression watch only if a capture contradicts it |
| OPEN-11 | Exact NPC voice for a dynamic greeting index | **Resolved and wired 2026-12-06**: the shopmaster press `0x14600053` cycles slots `0x2c`/`0x2d`/`0x2e` (wraps to `4`, initial value `4`) in `FUN_00498bc0`; the loader `FUN_00550db0` fills one merged `0x34`-slot one-shot cache from both UI rows, so `O2PlanetNPC.ojm` needed no second handle. Ported and mutation-proved (§OPEN-11) |

## Contradictions kept visible (exe arbitrates)

1. **MusicShop id** — older notes and `docs/exe-state-inventory.md` wrote
   `0x10`; the exe pushes `0xA` at file `0xC6E51`. The exe arbitrates:
   decimal 10, `bgMusicShop.ogg` (`docs/coverage-audit.md` §Contradictions
   item 6). Already documented, not silently changed here.
2. **Result loop flag** — older audit wrote loop; the exe pushes 0 at
   file `0xC1CA5`. The exe arbitrates: once (coverage-audit item 6).
3. **Effect sample-name off-by-one** — the #718 scratch name column
   (`/home/arnim/scratch/ui-sfx-static-findings.md` lines 90–93) labels
   slots `1/2/5/6` with names `01/02/05/06`. The first fetch ordinal is
   zero (`0x54ebe0` reset, `0x54eca0` copy-and-increment; evidence above),
   so those slots hold mode-2 entries 2/3/6/7 (`02/03/06/07`). The
   slot→entry numbers `2/3/6/10/36` in `docs/coverage-audit.md` §Cue-map
   coverage, bank-table bullet, remain correct; the scratch name column
   is shifted for those four rows. No code changes: the emitter selects
   by slot, never by name.
4. **Planet BGM trigger** — `docs/planet.md` item 7 called it a no-trigger;
   the v4 call site proves the entry cue exists. Superseded in
   `docs/coverage-audit.md` §Contradictions item 1.
5. **Dialog host** — `+0xF6C` is both the manager's current-state slot and
   the `CStatePlanet` dialog host; live reads reconcile them (coverage-audit
   item 4). No separate `CStateChannel` exists.
6. **Payment/Payment2 cue annotation** — the first draft of this inventory
   wrote "Payment/Payment2 share this id" on the cue-6 (`bgWaiting.ogg`)
   row. The exe settles it: `CStatePayment` calls `0x551820` at file
   `0xF3622` and `CStatePayment2` at `0xF47D5`, each with pushes `1` (loop)
   then `3` (id) before the call (evidence above). They share cue 3 with
   Room, `BGM.ojm` mode-3 entry 2 (`bgRoom.ogg`), not cue 6. The scene
   record table is corrected; no OPEN label remains for this fact.

## Coverage summary

13 state/screen rows plus the preview selector caller. After this lane
every row's entry music **and** cue set carries a static pin: 9 rows name
a `BGM.ojm`/`BGMwinter.ojm` record, Tutorial names its own `Tutorial.ojm`
record map, and Loading/Playing/Lanking are pinned negatives. All 11
numbered OPEN items are resolved (OPEN-6 closed 2026-12-06 by a live
stopped read of `+0xb54` plus the refutation of its candidate writer).
"Resolved" here means the exe pin exists; one wiring gap stays
recorded and unclaimed — the Shop buy/sell cluster. The shopmaster
greeting voice (`0x2c..0x2e`) is wired as of 2026-12-06: `O2PlanetNPC.ojm`
stages into the same one-shot cache as `bgEffect.ojm` (OPEN-11).
Result's `0x13` entry matches #904 exactly (mode-3 entry 6 of
`BGMwinter.ojm`, worker slot `0x0d+6`), and the dialog-open re-cue is
closed as a static negative (OPEN-10, `docs/audio-open-items-statics.md`).

## OPEN-7 resolution — effect `0xd` is MyRoom WEBAVATAR, not Result (2026-11-25 senior REA pass)

`0x4a3eb0` (the instruction at `0x4a3ed4` lies inside this function)
compares its argument with control id `0x15200058` and, only on a match,
posts UI effect `(0xd, 0)`. `docs/myroom.md` identifies that control as
WEBAVATAR (`Myroom_Btn_Avatar.ojs`). The Result scratch attribution was
wrong. Result has no pinned `0xd` effect host; OPEN-7 is resolved as a
misattribution, not a missing Result cue.

Evidence: `ev_be18041d0e6fb6d801815332799aab974ff014e9939f85e8f68a9d0f99c473e3`
(function body). The caller inventory has no resolved direct callers
(`ev_77cffeb492cee94826e97eef7432d7a7883e332a726fd666322a41cc264102a6`),
consistent with a control-dispatch arm.
