# Static coverage ledger

Every state's player-visible behaviour, and how far each function is from a
ported, pinned implementation. Method: `docs/parity-method.md`.

Status ladder per function:

| status | meaning |
|---|---|
| `found` | located in the exe (VA or file offset known), nothing written yet |
| `specced` | described in our words with offsets, strides, constants and an evidence id |
| `ported` | encoded in Rust, constants named |
| `pinned` | unit test reads the PRODUCTION item and fails if it drifts (`mutation run, not reasoned`) |

A constant no code consumes is documentation, not parity: it may be recorded here, but it cannot lift a row to `pinned` on its own.

Coverage is the count of `pinned` rows over the total rows a state needs.
Frames and rig runs are a regression net and never raise a row's status.

## Playing

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| note scan: arm a note when its time has come, mark it, emit rating event code 1 with tier `0x10`, stamp lane bookkeeping | `file 0x1760dc` → `FUN_00575fa0` | note count `+0x82c`; lane record `+0x480 + lane*8` (time `+8`, flags `+0xe`); lane block `+0x42c + lane*0xc`; sink `+0xa14`; written stamps `+0x864`, `+0x988`, `+0x9a4`, `+0x9c0`, `+0x9dc`, `+0x9f8`; play time `+0x824` | `pinned` | `ev_2eeb8afc47b8cd4d8a05e02a2252d37542ec8d90e6053220b71f4c8b08d149da`, `ev_45b72a30ab70cca7134b241fac19be222556ba44437d3229d23e0030a6f13e29` |
| judge: window edges and tier fan-out (pinned to production by `windows_judge_verified_7_55_tiers`) | `file 0x1766c4`/`0x176c24`/`0x176e4a` → `FUN_00576540` | diff ms <7→`0x10`, <0x13(19)→`0x20`, <0x1a(26)→`0x40`, else `0x80`; paired-tail kill `0x180`; miss emits code 9 | `pinned` | `ev_45b72a30ab70cca7134b241fac19be222556ba44437d3229d23e0030a6f13e29` |
| miss path: life and score | same site (`FUN_00576540`) | Miss −10 score floored at 0; per-difficulty life delta (Easy −50, Normal −40, Hard −30); combo reset | `pinned` | `ev_45b72a30ab70cca7134b241fac19be222556ba44437d3229d23e0030a6f13e29` |
| song clock: song time from `timeGetTime` rebased on song start, gated on play state | `+0x834`, `0x575d7c`, call VA `0x575d98`, tick→ms `0x57a240` | — | `ported` (`ADR-0011`) | B38, `docs/claims.md` |
| note record layout and lane stride | as above | 8-byte lane stride, flags at `+0xe` | `ported` | same |

## Planet, Channel, Room, Waiting, Loading, Result, MyRoom, Item Shop, Music Shop, Options, Tutorial

Rows to fill. For each: the paint function, the update/input function, the
one-shot cues, and the state transitions — each with file offset, the fields it
reads, and an evidence id.

## Tutorial

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| page count 13 (page 0 entry + 12 deadlines) from setup loop `local_130 < 0xd` and update guard `0xc < page` | `file 0xf0d30` → `FUN_004f0d30`; `file 0xf19e0` → update | `TUTORIAL_PAGE_BEATS` (13 entries), `tutorial_page_deadline_ms` | `pinned` | `ev_02cea64f323acacf4a02be56ee7cf9bfbc85df3dac2fc926994c1632287ddd7d` |
| page deadlines: `192/(bpm*48/60)` scale + 1.4 s, BPM 100 from `Tutorial.ojn` header +16 | `file 0xf0d30` | `TUTORIAL_PAGE_BEATS`, `TUTORIAL_PAGE_LEAD_S`, `TUTORIAL_CHART_BPM` | `pinned` | `ev_02cea64f323acacf4a02be56ee7cf9bfbc85df3dac2fc926994c1632287ddd7d` |
| page advance: time-only, chart ms from `FUN_005711e0`; crosses deadline then cues mode-3 record N | `file 0xf19e0` → update, `FUN_0042f870` | `tutorial_page`, `tutorial_chart_ms` | `pinned` | `ev_7113d1205a2663448589386c137972a4a314f3c4dfe87e5f0bc3b58b581ebdc5`, `ev_5ce481b19cedfc77173eb562628599d0cb09e3dffe86654b272a3059f60e50d7` |
| entry cues `Tutorial.ojm` mode-3 record 1; page N cues mode-3 record N (OPEN-3 settled) | `file 0xf0950` → `FUN_004f0950` (bank load 0xf0a50, playback 0xf0ab0 region) | `TUTORIAL_OJM_BGM_RECORD` | `pinned` | `ev_02cea64f323acacf4a02be56ee7cf9bfbc85df3dac2fc926994c1632287ddd7d` |

## How to add a row

1. Pull the function with the REA MCP (`batch_decompile`), never the CLI.
2. Write the behaviour in your own words; no pasted pseudocode.
3. Fill `exe site`, `reads`, `evidence`.
4. Port it and pin the constants, then change the status. The status only moves
   when the work it names is done.

## Room

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| Room control dispatch: row panels `0x1301201b`..`0x13012020` (6 rows) enter Waiting on a single press when no modal is active, the room list is non-empty, the row gate returns >=0, and join mode is idle (`in_ECX[0x1d]==0`); posts opcode `0xbba` | `file 0x8fd20` → `FUN_0048fd20` | row id range, `in_ECX[0x1d]`, `DAT_0077cd05` strlen, `FUN_00493a50` | `pinned` | `ev_fc7dd4fc3ac17e12299fa43eb2d28e933ac98856ee57f7a13f2caf9d51e083e1` |
| row-press gate: refuses join for unregistered song, 7Key level-4 gate, full room, loading game-info, PT shortfall, level window, passworded room; started-room popup absent in this function | `file 0x93a50` → `FUN_00493a50` | row record + player record, `0x778950`, level bytes, `0x77cd20`, `0x77ee28`, `0x768b34` | `specced` | `ev_92af29edd8615724d9797629142e7e4d7219fdf74459ae3b7cd4b52c6c3bf924` |

## Waiting

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| seat grid: 8 seats (production `WAITING_SEATS`, used by `waiting_seats()`) | `crates/o2jam-shell/src/screens/paint/waiting.rs` | `WAITING_SEATS` | `pinned` | shell constant |
| seat stride `0x2190`, self ready byte `0x0077cd32`, seat ready byte at slot base + `0x32` | not yet located in the exe | — | `found` | pending REA pass |
| START condition: master only, all occupied peer seats ready; non-masters never start | `file 0xb237d`/`0xb5560` (cited in shell) | master flag, seat ready bytes | `ported` | shell `can_start_game` |

## Planet

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| emblem board: five button rects (HARD/NORMAL/EASY/FREE/DRUM) in `State_Planet.bnd` rects 1..5, hit-tested by `planet_hit` | `docs/parity/planet.md` (bnd walk) | `PLANET_*_RECT` (side.rs) | `pinned` | shell constants + `static_planet_emblem_tests` |
| emblem pick cues ui effect slot 1 and enters Channel | `mod.rs` `planet_emblem_pick_cues_effect_one` | PlanetAction::Emblem | `ported` | shell test |

## Channel

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| row rects: 4 visible rows at dialog+0x94 (216,224,572,275 etc.) | `docs/channel-fill.md` (live memory read) | `CHANNEL_ROW_RECTS` / `CHANNEL_VISIBLE_ROWS` | `pinned` | `channel_row_hit_mirrors_the_pinned_row_rects`, `channel_visible_rows_pin_the_exe_dialog_row_count` |
| channel digits paint `channel_id + 1` in two wells | `docs/channel-fill.md` (rig capture) | `channel_digit` | `ported` | rig #304 |

## Item Shop

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| row paint: eight ITEMNAME/ITEMWON/ITEMGEM cells per page from the staged goods vector at `FUN_0049ee90` (file `0x9ee90`), stride 8 (`local_24*8`), cell ids `0x1440002c+row`, `0x14600035+row`, page size 8 (`local_20 < page+8` and `local_24 < 8`) | `file 0x9ee90` → `FUN_0049ee90` | goods vector `+0x68/+0x6c`, page word `+0x78`, goods count `+0x16c` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| featured-card captions ADD to the rows at `FUN_0049e8d0` (file `0x9e8d0`): four `0x1401d088..8b` parents, `local_18` starts at goods count `+0x16c` and runs 4 iterations (`0xcc..+4`) | `file 0x9e8d0` → `FUN_0049e8d0` | featured goods count `+0x16c`, base index `+0xcc`, featured base `0x1401d088` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| tab/page input rebuilds the goods vector from the category byte via `FUN_0049ead0` (file `0x9ead0`); tab press resets the submenu word to zero and selects the first column of `DAT_00648530` | `file 0x98bc0` → `FUN_00498bc0` | `DAT_00648530` (6 categories × 5 tabs), state `+0x58/+0x59/+0x5c/+0x168/+0x144` | `specced` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |

## Music Shop

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| category tabs `0x1420100a..0e` (5) rebuild the goods list: state `+0x58` = tab index (clamped to 4), `+0x59` = submenu, `+0x5c` = genre filter; category table `DAT_00648530` has 6 words per tab | `file 0x98bc0` → `FUN_00498bc0` | `DAT_00648530`, state `+0x58/+0x59/+0x5c/+0x168/+0x144/+0x16c` | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |
| shop rows: 5 per page (`MSHOP_SONG_ROWS`), 12 owned rows, 5 cart rows, 12 songs per pager page, 8 TOP100 header rects (`0x1A20007D..0x84`) | `docs/musicshop.md` + `FUN_00498bc0` | `MSHOP_*` constants | `pinned` | `ev_ffd9cb8f412f69718396024aaabd37ab7760eb67fe6ba707fcb969478464e51e` |

## Result

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| Enter: build panels, BGM `0x13`, team ranks, grade plate frame 0, then verdict fill `FUN_004c3120`; outside battle fires event-ticket web call | `file 0xc1b90` → `FUN_004c1b90` | builder `FUN_004c2390`, `0x17100001`/`0x17200005`/`0x17202006`, `FUN_004c49a0`, `FUN_004c3120` | `specced` | `ev_67bb05a7cdb2dad14b04d8046fc38bb9ca25c2b1731d8bee0e7b55c554985833` |
| Update count-up into `+0x4349` (+10/tick); past 100 enables back/retry via `FUN_004c47a0`; back sends `0xfb5`, retry sends `0xfaa` and is blocked with the waiting-user message (`0x64a3a0`) while siblings ready | `file 0xc28e0` → `FUN_004c28e0`; button dispatch `file 0xc2cf0` → `FUN_004c2cf0` | `in_ECX[0x434a]`, `DAT_0077cd30`, seat ready bytes `0x778a16`, `0x77cd04` | `pinned` | `ev_67bb05a7cdb2dad14b04d8046fc38bb9ca25c2b1731d8bee0e7b55c554985833` |
| BACK button (`0x17200005`): sends net event `0xfb5` (`ExitPlaying`), queues the exit and waits for the answer (`0x1bbd`) | `file 0xc2cf0` → `FUN_004c2cf0`; `file 0xc36e0` → `FUN_004c36e0` | `0xfb5`, `0x1bbd`, `DAT_007798b8` | `pinned` | `ev_67bb05a7cdb2dad14b04d8046fc38bb9ca25c2b1731d8bee0e7b55c554985833` |
| RETRY button (`0x17202006`): sends net event `0xfaa` (`StartGame`) and resets play state; blocked with the waiting-user popup while a sibling is ready | `file 0xc2cf0` → `FUN_004c2cf0` | `0xfaa`, `DAT_0077cd30`, `0x778a16`, `0x64a3a0` | `pinned` | `ev_67bb05a7cdb2dad14b04d8046fc38bb9ca25c2b1731d8bee0e7b55c554985833` |
| Verdict draw: solo frame 4; battle win-flag byte `+0x21d2` → frames 1/2/3; role 3 frame 0 | `file 0xc3120` → `FUN_004c3120` | `0x778a50`, `0x7789e6`, `0x77ee86`, member `+0x21d2` | `specced` | `ev_38f32576…` |
| Grade chooser: score vs `this+0x10d14` × 0.30/0.50/0.70/0.80/0.90/0.95; max-combo == note-count−1 promotes 6→7; equal-to-max gives 8 | `file 0xc4dd0` → `FUN_004c4dd0` | `0x77ee60`, `0x77ee5c`, `0x778a00`, `0x10d14` | `pinned` | `ev_615e034c…` |
| Grade max reference (all-Cool jam-climb over `note_count − 26`, 25-note groups) | `file 0xc22c0` → `FUN_004c22c0` | `0x778a00`, `0x1a`, `0x19`, `0xc8` | `pinned` | `ev_615e034c…` |
| Grade numerator (per-judgement score: Cool `200+10X`, Good `100+5X`, Bad +4, Miss −10 floored) | `file 0x170510` → `FUN_00570510` | game `+0x3980`, sub `+0x2160` | `pinned` | `ev_615e034c…` |
| Button rects and codes (BACK/RETRY) | `crates/o2jam-shell/src/screens/paint/result.rs` | `RESULT_BACK_RECT`, `RESULT_RETRY_RECT`, `RESULT_BACK_CODE`, `RESULT_RETRY_CODE` | `pinned` | shell constant |

## MyRoom

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| state entry: stages avatar at `0x15700012`; stages PC-room mark `0x1550006a` frame 1 only when pass word `DAT_00768b34` is exactly `1` or `0x800`; no else arm for any other word | `file 0xa3730` → `FUN_004a3730` | `DAT_00768b34`, control `0x1550006a`, `FUN_0048bcf0`, `FUN_0050dd90`, `FUN_0042f870` | `pinned` | `ev_ae3d439c2a756adaef6d8f428c9789a6c54ed292c898c625481855ef0602cc1c` |
| click dispatch has no case for `0x15500033` (Myroom_MybagSelect): the exe never stages the selection frame as a live control; its use as a selection stand-in is ours-by-design | `file 0xa3ee0` → `FUN_004a3ee0` | switch on `param_1`, cases listed; `0x15500033` absent | `pinned` | `ev_87fc0d4d6927aefa4047b8d9095f83d87dba573cdd365a7c9fc15291bf14f214` |

## Options

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| slider step: volume word steps by 4, clamped 0..255; first knob setter writes `GameBGVolume` and `BGVolume` together | `file 0x143bf0`-family → `0x43bf30`, `0x551710(..., 1)` | `GameBGVolume`/`BGVolume`/`NoteBGVolume`/`NoteKeyVolume` | `pinned` | `ev_d3068d91…` |
## Loading

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| Enter: fonts Trebuchet MS 27×65 / Arial 7×14 / Gulimche 6×12 w400 at `+0x524/+0x528/+0x52c`; mounts `MusicLoading.ojs` only when the song row matches; copies the chart title (300-byte header, magic + id check) into `+0x101` | `file 0xe47a0` → `FUN_004e47a0` | `DAT_0077952c`, `DAT_007789d8`, `0x4dc390`, `0x4795a0`/`0x40d3d0`/`0x479750` | `pinned` | `ev_400c9e9585c5a92726a42d81fd2fc559533292c90a285c4398a43c03f88c5047` |
| Update tick: display-flag gate; mode 1 sends wire `0xFCC`, mode 2 runs preflight `0x4E57D0` then sends `0xFAC` (4012) on success, mode 4 sends `0xFD0`; mode 2 arms a 25 s timer (`FUN_00411ea0(state+0x14c, 25000, 1)`) that on expiry posts the loading-time-exceeded dialog and exit command `0x67` | `file 0xea8b0` → `FUN_004ea8b0`; `file 0xead50` → `FUN_004ead50` | `DAT_00768128+0x14/+0x1c`, `DAT_0077cd33`, `0x4e57d0`, `state+0x14c` | `pinned` | `ev_400c9e9585c5a92726a42d81fd2fc559533292c90a285c4398a43c03f88c5047` |
| Teardown releases Trebuchet at `+0x524` and Arial at `+0x528` twice (Gulimche at `+0x52c` is never released) | `file 0xe50b0` → `FUN_004e50b0` | `+0x524/+0x528/+0x52c`, `0x41cb20` | `pinned` | `ev_400c9e9585c5a92726a42d81fd2fc559533292c90a285c4398a43c03f88c5047` |
| Music/cue: no `0x551820`/`0x551870` call anywhere in the gate chain; silence stand-in is an exe-supported negative | `file 0xe47a0` → `FUN_004e47a0` + tick `0xea8b0` | whole `.text` scan | `pinned (negative)` | `ev_400c9e9585c5a92726a42d81fd2fc559533292c90a285c4398a43c03f88c5047` |
| Gate predicate for handoff to Playing: no latched failure, phase walk complete, select validates, audio rig attached; 25 s timeout bounds the wait | `crates/o2jam-shell/src/screens/game/mod.rs` | `LOADING_GATE_PHASES`, `LOADING_GATE_TIMEOUT_MS`, `validate_loading_select`, `audio` | `pinned` | shell constant |
