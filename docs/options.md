# Options dialog (`Dialog_Option_*`, ticket #18)

The gear disc opens three staged sheets over the planet board
(`DIALOG_OPTION_KEY` / `DIALOG_OPTION_SOUND` / `DIALOG_OPTION_GAME`,
all three staged through the declaration since #18 — tab switches
ride the staged `KEYSET`/`SOUNDSET`/`GAMESET` codes through their
`.bnd` rects, never literals).

First-open sheet: **Sound**, the four volume sliders. Exe 7.55
(`OTwo.exe` sha256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`),
two qualified gear packs:

- `~/scratch/side-scenes/b3-dialogs/`, manifest sha256
  `4f0428d04ebd8ceba875f67e8eb4daa4d880d7379323b735483cbc3567c176d2`,
  `artifacts/screenshots/options.png` sha256
  `333f9baee3795c5cdfe05be230a3857ca31f4d6fb5fad88454c1303c84d6198d`.
- `~/scratch/side-scenes/b4-dialogs/`, manifest sha256
  `e2241ab5974a66c222cc925f994ffae60b81cd0e1a51905fb059eb8971a506c2`,
  `artifacts/screenshots/options.png` sha256
  `6d17a781e4d5e522da5ad72e62c26281ae0d7317b20bde9d7bad73421548043e`.

Both frames show `배경음악 Vol`, `게임음악/효과음 Vol (F2/F1)`,
`게임음악 Vol`, `효과음 Vol`, with DEFAULT/SAVE/EXIT. The former Key
stand-in (first in `ControlList_Interface.txt` file order) is
refuted; this pin replaces it. Tab-switch captures remain OPEN.

The driven live-boot guard
`live_boot_driven_tab_clicks_repaint_sound_and_game_sheets` (#854) presses
the gear, then drives `(509,123)` (Sound GAMESET), `(405,123)` (Game
SOUNDSET) and `(300,125)` (Sound KEYSET) through `GameLoop::ingest_snapshot`,
requiring the painted sheet to change each time. With Sound first-open,
`(405,123)` is the *selected* tab's dead zone, so the journey note's
"Sound click inert" is expected, not a dispatch fault. A paired exe
Key-tab frame stays OPEN (#854).

## What the dialog does

- Key tab: the dialog opens in **3K** (exe constructor `0x438080`;
  capture `play-02-key-rest`). `3KEY`/`7KEY` switch the staged-code
  family shown and clickable: selector, board panel, and lane
  captions (`0x4383d0`). Lanes arm from staged rects; a successful
  mapped key press writes the active mode's bind table and advances
  the arm (7K wraps over seven lanes, 3K over indexes 0, 2, 3;
  `0x438e80` / `0x4395e0`). 3K index 1 shares a staged rect with
  index 2 and is skipped by repaint `0x439780`. Unmapped keys are
  refused, and SAVE rejects zero or duplicate active binds before
  writing (`0x439170` / `0x4394c0`). The paired Key-rest frame
  (`~/scratch/av-verify/options/compare-residual`, exe sha256
  `80693114…384410b`) pins the unchecked chrome state: the key-test
  checkbox shows the empty backdrop box, and all three pad faces come
  from the sheet frame, not the lit `OptionKey_3Keydown.ojs` columns
  (#845, corrected by #1283 below). OPEN: the 3K default slot order
  for R Shift / Enter, exact panel animation frames, SAVE message
  text, and whether the key-count selection persists.
- Sound tab: four Down/Up slider pairs step `GameBGVolume` /
  `BGVolume` / `NoteBGVolume` / `NoteKeyVolume` by the exe-pinned 4
  inside 0–255. The first knob moves `GameBGVolume` and `BGVolume`
  together (`#712` static pin, `0x551710(..., 1)`).
  `NoteKeyVolume` drives the live key-strike gain, `BGVolume` the UI
  effects, `GameBGVolume` the lobby scene-BGM cue (re-cued on the
  slider click, no scene change), and `NoteBGVolume` the modeled
  in-song song gain. No song PCM path applies that last gain yet;
  the live mix trace stays OPEN.
- Game tab (`FUN_00439f40` / `FUN_0043a7c0`, ev_4301f811…, ev_037c4fc0…):
  NoteType1 (`0x2f209007`) → 1 and NoteType2 (`0x2f209008`) → 0; guides
  Long/Middle/Short/NoUse → 3/2/1/0; EQ Yes/No → 1/0, ModeFull/Win →
  2/1, Longnote Used/None → 1/0, effects High/Normal/Low → in-memory
  `+0x188` 2/1/0 (Game SAVE also writes registry `3DEffectLevel`
  when < 3 and `3D_Mode` through `FUN_00415eb0`/`FUN_00415d90`; the
  port has no registry and keeps them in memory).
- SAVE commits to `option.ini` beside the install root (stays
  open); EXIT/Escape close (Key/Game do not write; Sound `0x26200012`
  commits its three volume words before closing); DEFAULT restores the
  tab's exe defaults and writes them to `option.ini` (`0x25200015`,
  `0x26200010`, `0x2f20000d` -> `FUN_0043ad20`+`FUN_0043ab00`); Game
  DEFAULT leaves `LongnoteMode` (`+0x198`) unchanged; Game-sheet load
  `FUN_0043a630` rewrites a raw LongnoteMode 3 to 1 and writes `1`.
  Settings load at boot; a restart keeps them.
- `LongnoteMode` snapshots into the play setup at Playing entry
  (mirrors the exe `+0x17d8` cache): later edits never reach the
  running song.

## Key-sheet capture and frame rule (#1283, 7.55 sha256 `83a04541…72c823b`)

Owner report: the key-bind grid drew overlapping assets and pressing
keys never changed a binding. Both faults had one cause each.

**Capture.** The sheet's own per-frame drain `FUN_00438cb0` (VA
`0x438cb0`, file `0x38cb0`; evidence `ev_4cf67b5c…`) pops queued key
events and sends every key down to `FUN_00438e80` (7-key, VA
`0x438e80`) or `FUN_004395e0` (3-key, VA `0x4395e0`) — evidence
`ev_47c764f1…`. Both refuse when the selected-slot field `+0x194` is
zero and when the DIK is not in the 37-byte order table at `+0x198`
(`FUN_00439230`, VA `0x439230`); the 7-key reader also refuses index
36, so Enter binds only in 3-key mode. A successful bind writes
`+0x18a + slot`, advances the slot (`%7+1`, or `%4+1` then skip 2),
and sets the selection image frame to the new slot. Our shipped client
never reached any of it: `main.rs` hands the window
`Shell::new(Box::new(session))`, so the `dyn GameLoop` is
`OnlineSession`, which did not forward `capture_raw_key` (nor
`lane_bindings`) — the trait default answered `false` and every key
fell through to the key map. Every older tier-3 leg routed through
`session.game_mut()` (the inner `ScreenGame`), which is why the suite
stayed green.

**Key-test gate and key-sheet reset.** A fresh `CDOption` constructor
`FUN_00437e80` (VA `0x437e80`) zeroes the key-test word `+0x1c8` and
the key-count mode word `+0x1cc`; the show arm `FUN_00438080`
(VA `0x438080`) resets KEYTEST's latch through `FUN_004f72b0(0)` and
dispatches the 3KEY command (`FUN_00433b60(0x25201003)` sets the 3KEY
latch; `FUN_004383d0(0x25201003)` selects 3K, reloads the 3Key binds
and slot 1). While key test is on, `FUN_004383d0` refuses 3KEY/7KEY and
clears only the pressed radio's own `+0x60` latch (7KEY always; 3KEY
only while mode `+0x1cc != 0`, i.e. 7K); an accepted radio clears its
sibling via `FUN_00433af0`. Fresh REA evidence
`ev_d73a1c116c8a1d2280b957ddf2bb20f759f7e672a1b9d22ef1d1f04ba0e1b5fa`,
`ev_3708e132814fd55c413f26568ddc77e9be00c5aa40d59fd7f2f17265b41885c3`.
Guards: `key_test_gates_7key_and_open_resets_mode_and_key_test`,
`options_keytest_latches_its_active_record_across_release`,
`hovering_key_sheet_state_controls_leaves_the_seven_key_frame_unchanged`.

**Paint.** An image control shows exactly one frame. `FUN_00438080`
(VA `0x438080`, evidence `ev_03027def…`) builds the sheet: it moves
each key cell to its `.bnd` rect, sets the 3-key / 7-key key-test
panel (`0x25500013` / `0x25500014`) frame per lane and HIDES both, then
dispatches the 3KEY command. `FUN_004383d0` (VA `0x4383d0`, evidence
`ev_a01e8823…`) switches the families: it shows one selection image
(`0x25500006` 3-key, `0x25500007` 7-key) and sets the backdrop
`0x25100001` frame to 1 (3-key) or 2 (7-key). `FUN_00439780` /
`FUN_00439000` (VA `0x439780` / `0x439000`, evidence `ev_8a906b21…`)
select slot 1 on entry, on a mode switch and on DEFAULT. Our painter
drew every record of those sprites, so `Dialog_Option_Key.ojs` record 0
(3-key face) sat under record 1 (7-key face), the
`OptionKey_Back.ojs` body repeated the same band above the sheet, both
key-test panels painted at rest, and all four/seven selection frames
showed at once. The fix selects one record per control
(`paint_dialog_scene_frames` in `screens/paint.rs`, choice from
`options_key_labels::key_sheet_frame`); the exe frame
`~/scratch/paired-shots-v3/states/options-key/exe.png` agrees: inside
the back body 38415 of 40446 points equal the sheet's 3-key face (the
rest are the selection frame and glyph ink), and the first pad carries
`OptionKey_Select_3Key.ojs` record 0 while the fourth carries the
sheet's own face.

**Setup frame gate (2026-12-31 QA re-pin).** `DIALOG_OPTION_KEY`,
`DIALOG_OPTION_SOUND`, and `DIALOG_OPTION_GAME` stage one class-`0x10`
backdrop plus class-`0x20`/`0x50`/`0x60` children. The exe setup leaves
a visible record 0 only for CCBackground (`0x10`) and CCButton styles
`4`/`b`/`c`; the image (`0x50`), style-0/A/9 button (`0x20`), and tab
(`0x60`) controls keep current frame 0, and `FUN_0042f040` skips frame
0 (`ev_59ae8dd854e91dd25c4b3d8e971e87801afa8c516bf0d64e1264c338657bf9ac`).
The shared dialog painter therefore paints no unset option child; the
Key tab owner paints the mode sheet, selection frame, checked key-test
body, and bound glyphs, the Sound owner paints the four bars (record 0)
and one edge record, and the Game owner paints its check/state bodies
by explicit frame. Guard `option_sheets_paint_on_their_hit_rects` now
verifies every non-backdrop option child stays blank under the raw
default pass (60+ controlled hidden checks), while the key/sound/game
guards pin their owner-selected frames.

**Shared bind table.** Both exe readers write ONE 7-byte array
(`+0x18b`), and the SAVE arms fold it into the `Key`/`KEY_1..7`
section through `FUN_00547cf0` / `FUN_00547d10` (VA `0x547cf0` /
`0x547d10`, evidence `ev_bbc5f7d7…`). A 3-key bind now also lands in
the shared table, so the lanes, the window key map and `option.ini`
carry it. Our port still keeps a separate 3-key default set
(`DEFAULT_THREE_KEY_DIK`); the exe instead loads the mode's defaults
into the shared array on every toggle (`FUN_00547d50` / `0x547d70` +
`memset`). OPEN: collapse the two tables when that toggle default load
is ported.

Guards: `live_options_key_press_through_the_session_rebinds_and_repaints_the_glyph`
(routes the key through the SESSION object, asserts the bind, the
repainted cell and the `KEY_1=` line SAVE writes; mutation: revert the
`OnlineSession::capture_raw_key` forward -> red),
`live_options_key_sheet_paints_one_mode_frame_and_one_selection_box`,
`live_options_key_sheet_switches_to_the_seven_key_frame_and_box`
(both read the sibling frames from `Interface1.opi` and assert the
sheet, the selection and the hidden panel; mutations: `FrameChoice::All`
for the sheet, `At(0)` for the 7-key mode, `All` for the selection
frame and `All` for the back body -> red).

## Exe pins (7.55 md5 `34b789ff…`, objdump 2.47, 2026-11-10)

Reads (`GetPrivateProfileIntA`, IAT `0x63f268`, file `option.ini`
except where noted), all with writer twins
(`WritePrivateProfileStringA`, IAT `0x63f26c`, same names):

| Key | Default | Stored | Read site | Write site |
|---|---|---|---|---|
| `Sound`/`GameBGVolume` | 255 | obj `+0x68` | file `0x14bb45` | file `0x14badb` |
| `Sound`/`NoteKeyVolume` | 255 | obj `+0x36164` | file `0x151587` | file `0x151475` |
| `Sound`/`NoteBGVolume` | 255 | obj `+0x36168` | file `0x1516d7` | file `0x1515fe` |
| `Sound`/`BGVolume` | 255 | obj `+0x3616c` | file `0x1517a7` | file `0x151745` |
| `MODE`/`Mode` | 0 | obj `+0xa34` | file `0x1a46e0` | files `0x1a4726`/`0x3a6e8` |
| `NoteScreen`/`BlendHalf` | 3 | obj `+0xa3c` | file `0x1a4798` | file `0x1a47de` |
| `NOTE`/`NoteType` | 0, clamp 0–2 else 0 | play `+0xeb4` | file `0x1713c7` | file `0x171447` |
| `NOTE`/`NoteTail` | 2, clamp 0–4 else 2 | global `0x67feac` | file `0x16bf47` | file `0x16bfd0` |
| `LONGNOTEMODE`/`LongnoteMode` (`Option.ini`) | 3 | play `+0x17d8` | file `0x16fb06` | — |
| `Key`/`KEY_1..7` | DIK SDF Space JKL | input object `+0x344`, lanes at indexes 1..7; builder VA `0x543290` / file `0x143290` | VA `0x543290` | `0x1435xx` family |

The key builder also rebuilds the 0x80-byte DIK→lane reverse map at VA
`0x67ebb0` (file `0x27ebb0`); the polled consumer `FUN_005441b0` (VA
`0x5441b0`) and buffered thread `FUN_00544ca0` (VA `0x544ca0`) read
the two tables. Their config→runtime handoff in this client stays OPEN;
the older `0x173290` file-offset label is contradicted by the fresh pin.

Consumers: `Mode` 1/2 arms drive the window apply (file `0x3a06c`);
`NoteType` 0 vs nonzero branch (file `0x171480`, folds at
`0xE1C22`-family — value 2 dead alias); `NoteTail` indexes the
five-slot double table at `0x67fe8c`; `LongnoteMode == 1` single
consumer (file `0x16E372`).

## OPEN (each with its rig next step)

### Rig read status (lane options-rig-read, 2026-12-06)

Stopped-state read of `+0x194` / DIK table `+0x198` / bind array `+0x18b`
(armed-only vs armed-then-key, plus 3K/7K toggle collapse) is **OPEN**: the
winedbg drive tooling only scripts `shop`/`playing` targets, so the planet ->
gear -> Key sheet -> arm -> key press path is not yet automated. Statics
already pin the arm flag, the 37-byte DIK order table, and the shared 7-byte
bind array; the remaining open is the dynamic collapse of the two default
sets on toggle (`DEFAULT_THREE_KEY_DIK` vs the shared array) and the
mode-toggle default load (`FUN_00547d50`/`0x547d70` + memset). Protocol and
pre-work recorded in `~/scratch/options-rig-read/findings.md`.


1. Slider↔key mapping, slider step and first-knob coupling are pinned
   statically (see the addendum below: step 4, control IDs
   `0x26200002..09` / `0x26500013..16`, coupled setter
   `0x551710(..., 1)`). The four words now feed one modeled in-song
   mix; the live song-BGM application and slider-to-caption order still
   need the rig SAVE-diff (move one slider, SAVE, diff `option.ini`)
   plus a Playing capture.
2. Button→value orders (shape arms, guide order, Full/Win order) —
   next step: the ticket's exact rig list (one 0-vs-1 shape capture
   to name oval vs square; five tail captures to name the fifth;
   one mode 0-vs-1 A/B plus the timing-vs-rendering call).
3. Tail value 4 lights no button (four buttons, five slots) —
   same five-capture list.
4. `EffectHigh/Normal/Low` ini key (none found in the sweep) —
   next step: rig SAVE-diff.
5. `Mode` value 2 (exe string path) and `BlendHalf` raw 3 keep
   exe-mirror load behavior with effective defaults 0/1 —
   next step: boot-trace the string-path defaults.
6. Highway pixel application of shape/tail/mode — nothing paints
   from names alone; same rig list as (2).

Guards: `options::tests::*` (13: mapping, clamps, round-trip,
DIK), `options_key_tab_rebind_answers_on_the_new_lane`,
`three_key_lane_buttons_arm_lanes_zero_through_three` (same live chain as
the 7-lane rebind; the 4-button arm is the whole behavior, 3-key lane
mapping stays OPEN),
`key_tab_rebinds_all_seven_lanes_to_their_dik_codes` (seam suffices: the
dialog-to-DIK mapping is the whole behavior; live chain `main.rs::run_online`
→ `run_windowed_session` → `window::InputHandler::route_key` →
`GameLoop::capture_raw_key` → `OptionsSettings::rebind_lane`),
`options_key_tab_rebind_refuses_unmappable_keys`,
`options_sound_tab_steps_move_volumes_with_exe_bounds`,
`sound_tab_four_sliders_step_by_eight_and_stay_in_byte_bounds` (live chain:
`main.rs::run_online` → `run_windowed_session` →
`window::InputHandler::route_mouse_edge` → `GameLoop::ingest_snapshot` →
`ScreenGame::click_dispatch` → `click_planet` → `click_planet_modal` →
`click_options_dialog` → `OptionsDialog::click_sound_tab` →
`OptionsSettings::step_*_volume`),
`options_game_tab_buttons_map_to_the_pinned_ini_values`,
`options_tab_switches_ride_the_staged_codes`,
`options_tab_switches_open_each_own_staged_sheet` (all six sheet-owned
switch codes, Live chain: `main.rs::run_online` → `run_windowed_session` →
`window::InputHandler::route_mouse_edge` → `GameLoop::ingest_snapshot` →
`ScreenGame::apply_pointer_down` → `click_dispatch` → `click_planet` →
`click_planet_modal` → `click_options_dialog` → `OptionsDialog::click` →
`PlanetOptionTab::switch_tab`),
`options_save_commits_beside_the_install_root`,
`options_exit_closes_without_saving`,
`options_default_restores_the_exe_defaults_per_tab`,
`game_tab_default_restores_the_pinned_longnote_raw_default` (live chain:
`main.rs::run_online` → `run_windowed_session` →
`window::InputHandler::route_mouse_edge` → `GameLoop::ingest_snapshot` →
`ScreenGame::click_dispatch` → `click_planet` → `click_planet_modal` →
`click_options_dialog` → `OptionsDialog::click` → `OptionsSettings::reset_game`),
`longnote_mode_snapshots_at_playing_entry`,
`running_song_keeps_the_longnote_mode_from_the_options_tab` (live chain:
`main.rs::run_online` → `run_windowed_session` →
`window::InputHandler::route_mouse_edge` →
`GameLoop::ingest_snapshot` → `ScreenGame::click_dispatch` →
`click_planet` → `click_planet_modal` → `click_options_dialog` →
`OptionsDialog::click_game_tab` → Playing entry snapshot →
`ScreenGame::playing_longnote_used`; the visual effect of the exe's
`0x16e372` compare stays OPEN),
`key_strikes_play_at_the_game_effect_gain` (unity → one step → mute,
  live chain: `main.rs::run_online` → `run_windowed_session` →
  `window::InputHandler::route_key` → `GameLoop::lane_key` →
  `ScreenGame::strike_at` → `pump_sounds` → `AudioBackend::play_key`),
`first_sound_knob_moves_game_music_and_effect_words_together`
  (seam suffices: the coupled setter is the whole behavior),
`in_song_mix_follows_all_four_pinned_volume_words` (live chain:
  `main.rs::run_online` → `run_windowed_session` →
  `window::InputHandler::route_mouse_edge` → `GameLoop::ingest_snapshot` →
  `ScreenGame::click_dispatch` → `click_planet` → `click_planet_modal` →
  `click_options_dialog` → `OptionsSettings::step_*` → `InSongMix`;
  the NoteBG song PCM path stays OPEN),
`scene_bgm_cue_scales_with_the_bgmusic_volume`,
`bgmusic_slider_re_cues_the_lobby_track_without_a_scene_change` (live chain:
`main.rs::run_online` → `run_windowed_session` →
`window::InputHandler::route_mouse_edge` → `GameLoop::ingest_snapshot` →
`ScreenGame::click_dispatch` → `click_planet` → `click_planet_modal` →
`click_options_dialog` → `apply_scene_bgm` → `AudioBackend::set_scene_bgm`),
`option_tabs_stage_all_three_sheets_when_archives_present`,
`options_sheets_paint_rest_hover_and_active_frames` and
`options_tab_press_holds_its_active_frame_until_release` (the three
sheet frame states are a labeled stand-in; the census and next capture
step live in `docs/dialog-frame-states.md`).

## Static wiring addendum (ticket #712, 7.55 sha256 `83a045…`)

REA static pins, recorded in `~/scratch/options-static-findings.md` with the
full evidence IDs. VAs map to file offsets by subtracting `0x400000`.

- Sheet classes: RTTI names `CDOption` / `CDOptionGame` / `CDOptionSound` at
  `0x67d8c4` / `0x67d8e0` / `0x67d900`; ctors `0x437e80` / `0x439960` /
  `0x43adb0`; primary vftables `0x644fb4` / `0x645148` / `0x6452ac`. One scene
  dispatcher `0x476330` constructs them at cases 5 (Key), 6 (Sound), `0xf`
  (Game). (ev `ev_f37bff54…`, `ev_519b6283…`)
- Key captions are sprite frames, not text. `0x438080` builds the 37-entry DIK
  order array at object `+0x198`; `0x439230` finds a bound DIK's index there;
  `0x439000` / `0x439780` paint frame `index + 1` on controls `0x2520900c..12`
  / `0x25209008..0b` with three offset classes. (ev `ev_303bfa40…`,
  `ev_16bed920…`, `ev_6973bcac…`, `ev_76f933d4…`)
- Slider click arms `0x43bf30` step the volume word by **4** (not our 8),
  clamped to 0 and 255; the NoteBG pair uses `0x33` as its lower bound. The
  slider row 0 (`0x26200002/3`) moves `Sound`/`BGVolume` and
  `Sound`/`GameBGVolume` together (`FUN_00551710` calls
  `FUN_0054baa0(..., 1)`, ev_1569eab6…, ev_06032d6e…); row 1
  (`0x26200004/5`) is the master `+0x190` deriving NoteKey = master and
  NoteBG = floor(master*204/255)+51; row 2 (`0x26200006/7`) steps
  NoteBG by 4 inside 51..255; row 3 (`0x26200008/9`) steps NoteKey
  0..255. The knobs are repainted by `FUN_0043b690` (VA `0x43b690`,
  assembly ev_5e043553…) from `trunc((volume - floor) / divisor *
  track_width)` with the double divisors at `0x644760` = 255.0 and
  `0x645388` = 204.0 (row 2 only, floor 0x33), and the edge shift is
  `trunc(track_width - scaled)` (not `track_width - filled`). Control IDs
  `0x26200002..09` are the
  click arms; `0x26500013..16` are the four knobs. The first knob's setter
  `0x551710(..., 1)` also writes `GameBGVolume`, so exe moves BGVolume and
  GameBGVolume together. (ev `ev_d3068d91…`, `ev_aefab8e8…`)
- Game-tab click arm `0x439f40`: `0x2f209007/008` = NoteType 1/0;
  `0x2f209009..00c` = NoteTail 3/2/1/0; `0x2f209014/015` = Mode 2/1;
  `0x2f209016/017` = LongnoteMode 1/0; `0x2f209005/006` = BlendHalf 1/0;
  `0x2f209002..004` = in-memory note shape only. Load/save `0x43a630` /
  `0x43ab00` match the table above. (ev `ev_1f10e5d7…`,
  `ev_784693a1…`)

## v3 quiesced Key-tab re-pair (2026-11-23, #845/#876)

The quiesced options-key exe frame (`~/scratch/paired-shots-v3/states/options-key/exe.png`)
contradicts the earlier A/V "unlit pads" reading: with the key-test box
unchecked, the 3K pad/bar bodies from `OptionKey_3Keydown.ojs` stay lit
(red L/R rings, gold Enter ring, staggered note bars). The exe is the
oracle; `paint_dialog_without_captions` now keeps that panel at rest and
still withholds the checkbox body. The older guard was renamed and
corrected. The 3K selector/footer bodies use the sheet's baked plates
(`docs/dialog-frame-states.md`). The promo carousel also keeps paging
behind the modal (`tick_planet_promo_at` → `planet_board_mounted`),
which fixes the large flank delta: re-pair region SSIM 0.9999/0.9999.
Full quiesced re-pair: raw 0.9845, structural (sigma=2) 0.9893,
sigma=4 0.9916 — 0.0007 short of the 0.99 gate. Remaining delta is the
3K panel gradient and glyph raster, not promo or button chrome. The
exact panel-gradient source stays OPEN; next step is one qualified
rest/press A/B pack that names the panel's alpha or frame-selection
rule. Panel animation frames and 3K R Shift/Enter slot order remain
OPEN as above.

## v5 capture-phase pin and residual (2026-11-24, #845)

The v5 sweep's 0.6669 options-key pair was a **capture artifact**, not a
dialog regression. Its three rust shots are byte-identical
(`e12d53d2…`): the wave sent no wake clicks, and after c92672f moved the
promo *timer* to `planet_board_mounted()`, `GameLoop::idle_repaint_interval`
still gated the wakeup on `bare_planet_board()`. An open modal therefore
accumulated carousel time without a repaint and froze the banner at its
open-time phase. Both gates now use `planet_board_mounted()` on Planet and
Channel; the quit-sheet guard was corrected with the shared-state
inference (no quit-specific A/B pack exists). Red proof:
`promo_heartbeat_pulses_behind_a_planet_options_modal` failed with
`left: None, right: Some(1s)` before the change.

Fresh quiesced rust leg (build `cb27112b…`, v3 exe frame reused, no wake
clicks, hidden parked pointer, owned null sink): six shots at 3 s
gave structural 0.98946 / 0.89171 / 0.66687, repeating — the banner now
advances behind the open sheet with no input, and shot 2 is the old frozen
frame. The matched shot re-pairs at raw 0.9848, structural (sigma=2)
**0.9895**: 0.0005 short of the 0.99 gate. Pair and diff strips:
`~/scratch/impl-845/final-pairs/options-key/` and
`~/scratch/impl-845/diff-strips/`.

Panel ramp source is now pinned by statics + the paired frame, with no
painter change. `Dialog_Option_Key.ojs` bakes one dark red ramp across the
whole note area; `OptionKey_3Keydown.ojs` stages three column records at
anchors `(87,166)`, `(144,166)`, `(198,166)` from dialog origin `(217,42)`
and adds the bright bars and pad bodies. The v3 exe row at screen y=300
reads 0x21 in all three columns — the sheet ramp (0x20, allowing Wine's
tone drift) — while the staged panel word there expands to 0x5A. Two
candidate fixes were measured and refuted: withholding the panel body at
rest scores 0.9734 (the sheet's displaced baked bars show through), and
keying out its dark ramp words scores 0.9823 (same unmasking). Both legs
are in `~/scratch/impl-845/repair/legs/options-key/`.

OPEN: the exe rule that selects sheet ramp under staged bars/pads
(colorkey range, blend, or z-order for control `0x25500013` — one REA pass
on the image-control blit plus a rest/press A/B pack). The 0.0005 residual
is *not* claimed as a pass.

## 2026-12-09 — B1 (3K/7K overlap) elimination chain

Owner report: with the pointer in the key area, the 3KEY and 7KEY
plates overlap (screenshot `~/scratch/owner-bugs-20261208/B1-options-overlap.png`).
Three hypotheses tested, all ruled out — the spec records them so no
lane retries them:

1. The dialog frame-state repaint pass repainting the backdrop's
   record 0 on hover — RULED OUT: `dialog_control_code` already
   filters backdrops; removing the skip changes zero pixels (the
   "fix" was a measurable no-op, reverted).
2. Both mode-selection images painting at rest — RULED OUT: with
   7KEY selected, every face-differing pixel matches the 7-key face
   word (probe (303,187): 0x4a8c21 = 7-key; 3-key would be 0x4a9421).
3. Skipping the inactive family's selection image on repaint —
   first thought to conflict with
   `options_key_hover_preserves_rest_ink_with_distinct_off_on_off_frames`.
   SUPERSEDED by the 2026-12-31 root cause below: that guard's "distinct
   on frame" came from the hidden 3K selector being painted over a 7K
   cell on hover (the bug itself), not from an exe hover face. Static
   pin P3 (#314) says no key-sheet painter reads hover state.

The hypothesis-1 check was a no-op because the probe ran the wrong
path: it called `paint_planet_modal` (no frame-state pass) instead of
`paint_at`. On the live path the backdrop was only one of many state
controls the hover pass repainted.

## 2026-12-31 — #1326 the hover overlap root cause

Owner report: hover-dependent key frames, 7-key keys showing in 3K and
3-key keys in 7K. `ScreenGame::paint_dialog_frame_states`
(`crates/o2jam-shell/src/screens/game/mod.rs`) repainted record 0
(hover) / record 1 (press) for EVERY non-backdrop placement of the open
dialog art. The Options sheets carry state image controls whose records
are not a rest/hover body pair: `OptionKey_Back.ojs` (mode band),
`OptionKey_Select*.ojs` (slot frames), `OptionKey_Keytext.ojs` (glyph
atlas: record 0 = the Q glyph), `OptionKey_3Keydown.ojs` /
`OptionKey_Keydown.ojs` (lit test columns), `OptionKey_Checkbox.ojs`,
`Option_Game_*` check bodies, `Option_Sound_*Bar.ojs` (volume-clipped),
`Option_Sound_BarEdge.ojs`. Measured on the live path (real
`Interface1.opi` art):

- 3K mode: hover on the 3K panel -> 5,710 px; hidden 7K panel -> 2,966;
  a 7K caption lane -> a Q glyph at the lane (196-526 px); hidden 7K
  selector -> 497 px (7K slot frame); skipped 3K cell -> 88 px.
- 7K mode: hover on the back body -> 27,379 px (the 3-key band over the
  7-key sheet); hidden 3K panel -> 7,809; 7K panel -> 3,697; hidden 3K
  captions / selector -> glyph and slot frame.
- Same class on the other tabs: an unselected Game check un-hides on
  hover (112 px); a Sound bar repaints at full width (240 px at volume
  223) over the clipped level.

Fix: `dialog_button_has_hover_face` (`screens/paint.rs`) — the labelled
`docs/dialog-frame-states.md` stand-in applies only to push-button
bodies: a staged figure of exactly two records at one anchor (the rest
body and the pressed body), and not the Key sheet's own state controls
(`key_sheet_control_is_button_body`: only `FrameChoice::All` under the
sheet's frame rule). The `paint_key_area_after_hover` patch is deleted.
The frame-state pass still repaints the five Key-sheet buttons
(DEFAULT/SAVE/EXIT/3KEY/7KEY), the Sound step arrows and every other
dialog's buttons.

Guards (seam + tier 3 live): `hovering_key_sheet_state_controls_leaves_the_three_key_frame_unchanged`,
`hovering_key_sheet_state_controls_leaves_the_seven_key_frame_unchanged`,
`hovering_an_unselected_game_check_keeps_the_rest_frame`,
`hovering_a_clipped_sound_bar_keeps_the_clipped_width`,
`live_options_key_hover_leaves_the_state_controls_unchanged`;
`options_key_hover_preserves_rest_ink_with_distinct_off_on_off_frames`
re-pinned to `changed == 0` on the cell hover. Mutations: restoring the
backdrop-only skip fails the four seam guards; the live guard fails the
same way.

## 2026-12-31 — #1327 the key table and the capture gate

Owner report: 3K cannot bind L Shift / R Shift / Enter (only letters);
symbols like `;` cannot be bound; the exe accepts them (3K defaults are
L Shift, R Shift, Enter).

1. `dik_of_keycode` / `keycode_of_dik` (`options.rs`) covered only
   letters, digits, Space (+Escape). The exe's readers `0x439230` accept
   exactly the 37-byte DIK table at `+0x198` (`Q..P [ ] A..L ; ' Z..M
   , . / RShift LShift Space Enter`). The map now covers that table both
   ways (`EXE_KEY_TABLE`, the one source the glyph index also reads);
   digits and Escape are refused as `0x439230` refuses them. With the
   inverse map complete, the 3K defaults resolve to ShiftLeft /
   ShiftRight / Enter on lanes 0, 2, 3 (they had fallen back to the 7K
   keys S/F/Space, so 3K ignored its own displayed default keys).
2. `ScreenGame::capture_raw_key` ran the armed-lane rebind only when
   `menu_of(code).is_none()`. Enter maps to `MenuKey::Confirm`, so Enter
   never reached the armed lane. The exe key queue `0x438cb0` sends
   every key down to the 7K/3K reader and a refused DIK is still eaten;
   the gate is removed.

Guards: `dik_map_covers_the_exe_37_key_table_both_ways`,
`three_key_defaults_bind_lshift_rshift_and_enter`,
`key_tab_rebind_takes_lshift_rshift_enter_and_the_symbol_keys`,
`key_tab_rebind_takes_symbols_in_seven_key_mode_and_refuses_enter`,
`live_options_key_binds_shift_enter_and_symbol_through_the_session`.
Mutations: reinstating the `menu_of` gate fails Enter (`left: 57` =
Space, `right: 28` = Enter); dropping Semicolon/Enter from the map
fails the DIK round-trip and the `;` bind. `options_dialog_clicks_preserve_tab_rebind_and_settings_outputs`
golden hash re-based for the resolved 3K `lane_keys`.
