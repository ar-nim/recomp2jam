# Rendered-oracle reference status (2027-01-01, reconciled)

Scope: restore the machine-local exe reference captures that the gate skips
when absent, under the worktree brief; no captured bytes committed. This pass
reconciles the restored Playing reference with fresh REA statics and the
captured frame sequence, and records what remains blocked.

## Provenance found

- `~/scratch/paired-shots-v3/states/<state>/{exe,rust}.png` (800x600 pairs,
  plus `legs/<state>/.../wire/room-stage.log`) came from the 2026-11-23 rig
  wave. Docs name it in `docs/parity/scene-pairs.md`,
  `docs/parity/scene-parity-gate.md` (#1202 provenance read), and
  `docs/captures/msel-refresh-2026-12-10.md`; #1201 names the scratch
  recipe script `~/scratch/paired-shots-v3/wine-scene-nomouse.py`.
- `~/scratch/references-o2jam/<scene>/{exe.png,regions.json}` came from the
  2026-12-08 matched-capture wave (`docs/parity-method.md` "The rendered
  oracle", #1296). `regions.json` is the 4x3 grid of 200x200 cells
  (`cell_<col>_<row>`); `scripts/rendered-compare-baseline.json` holds the
  per-cell baselines over the 10 scenes (`playing`, `waiting-master`,
  `waiting-guest`, `options-key`, `itemshop-entry`, `itemshop-cart`,
  `channel`, `room`, `musicshop`, `myroom`; `myroom-native` aliases the same
  shot).
- Both directories are machine-local and were absent. A filesystem search
  under `/home/arnim` for `paired-shots*`, `references-o2jam*` and any
  `exe.png` found no copy and no backup. They are not in git (copyrighted
  bytes stay out).
- Rig prerequisites are present and pass `scripts/rig-setup.sh probe`:
  `~/scratch/run-full/OTwo.exe` sha256
  `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
  Wine 11.23, Korean prefix `~/scratch/wine-prefix-ko`, injectors in
  `~/scratch/240-fix/injector`, Memoryer listening on `127.0.0.1:15010`,
  and `~/scratch/run-full` plus the slot1 install data readable.

## Regenerated: Playing reference frame set (partial, kept out of the gate path)

Captured:  
`~/scratch/rendered-oracle-restore/references-o2jam-partial/playing/exe.png`
(800x600, 280722 B, sha256
`5cd07fec3314a9a540e88121ab6a5d431c415a997d040a685f27c27db846793b`) and
`regions.json` (12 cells, 200x200, names `cell_0_0` .. `cell_3_2`).
This is an early `+2.189 s` (`MISS 0`) frame, not the 8 s `MISS 27` state
the committed Playing shot paints; it was moved out of
`~/scratch/references-o2jam` so the rendered-compare gate keeps its named
SKIP until an owner-approved state-matched capture and baseline exist
(leaving it there made the gate fail `playing/cell_0_1: 3.6425 exceeds
baseline 1.7975` while the other 11 cells passed).

Recipe (clean stop by pidfile, private display `:175`, owned null sink):

1. `scripts/rig-mint-launch-argv.sh --user-index-id 1 --gateway-port 15012`
   plus `scripts/wine-room-host.py --wire-tap` on 15012 -> 15010, and an
   external `scripts/wine-room-host.py` room (`WINEJOIN`, music 757,
   difficulty 2, speed 1) on `--start-delay 99999`.
2. `scripts/rig-run.sh run :175 <out> -- scripts/rig-wine.sh launch
   <out>/argv.txt` (booted the exe; `SCENE_TARGETS` drive then run with
   `scripts/wine-scene.py --attach <out> --display :175 --target waiting
   --music-id 757 --host-user-index-id 0 --wire-log <out>/wire/room-stage.log`).
3. Touch the host stop file; Memoryer sends `S2C 3007` (guest promoted to
   master). Click the solo master START face at `(680,143)` via the
   SendInput helper; wire shows `C2S 4010` -> `S2C 4011` -> `C2S 4012` ->
   `S2C 4013`.
4. Stream 20 fps raw 800x600 frames from `S2C 4013` (ffmpeg x11grab), then
   `scripts/rig-run.sh stop <out>`. The chosen frame is at `+2.189 s`
   after the `4013` cue (raw sha256 `8ecc35b7...8d60c4`, byte-identical to
   the `+2.239 s` frame): solo seat, `MISS 0`, no judgement word, arena
   stage 3 (`Playing_NormalBG3`), 7KEY, Normal room, `HX X1`, `VOL 100%`.
   Full frame kept at
   `~/scratch/rendered-oracle-restore/solo-t+02.189.png`; run pack at
   `~/scratch/rendered-oracle-restore/solo-run2/`, stream frames at
   `~/scratch/rendered-oracle-restore/solo-stream2/`.

One temporary local edit was needed and reverted before commit:
`scripts/wine-room-host.py` sent `SET_ROOM_ARENA 0` (giving P2PBG2/sunny
venue), while the oracle/baseline scene is arena word 3 (NormalBG3/storm).
The script now has `--arena` (plus `--difficulty`/`--speed`); defaults stay
`0/2/1`. Game-mode/room-kind has no option yet (OPEN).

## What the reference frame actually is (supersedes "all-miss 8 s")

The restored `playing/exe.png` is the **Playing-entry pre-note instant**, not
an all-miss 8 s frame:

- `MISS 0`, `BAD 0`, empty TIME bar, no judgement word, no note heads on the
  highway. The stream shows the first highway art only after this frame, and
  the first miss appears later.
- In the same run (`solo-stream2/stream.json`, elapsed from `S2C 4013`):
  `+8.54 s` = `MISS 17` with an orange `MISS` word; `+10.19..+10.39 s` =
  `MISS 27` with the orange `MISS` word (6-frame fade); `+11.29 s` =
  `MISS 33`; wire `C2S 4014` at `+11.296 s`.
- The life band clips with the life word (pixel count in rect
  `(238,271,12,247)`): 1320 orange px at the full-life reference, 638 at
  `+8.54 s`, 196 at `+10.19 s`, 0 at `+11.29 s`. The earlier "life band is
  NOT a fill / 1141 orange px at life 0" claim came from the earlier wave's
  state and is withdrawn for the restored capture.
- The committed baseline's comparison numbers (`cell_0_2 2.6275`,
  `cell_1_2 1.655`, `cell_3_1 0.0`) equal the Dec-11 shot vs this reference,
  so the baseline was measured against this same early reference state, not
  an all-miss frame.

## Fresh REA: the judgement-word arming rule (commit `7aba1372`)

Binary `OTwo.exe` 7.55 sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`; VA =
file offset + `0x400000`. Fresh reads this pass:

| site | fresh read | conclusion |
|---|---|---|
| dispatcher `FUN_0056e170` | assembly `ev_c62db73cd13bc647101dcc1474a0b6681d24456ef91cfe939b8ff9421ba44194`: six scorer calls at `0x56e527`, `0x56e6a7`, `0x56e85b`, `0x56e889`, `0x56e8f1`, `0x56e973` | rating flags map to tiers: `0x10` -> tier 4, `0x20` -> 3, `0x40` -> 4 (pill-saved) or 2, `0x80` -> 1, `0x180` -> 1 (tail kill). It calls the scorer for every rating, Miss included. |
| scorer `FUN_00570510` | assembly `ev_3cd88c1371eaff3883633e42d546b242234aa812b427e1d803bdfbd543d62aa1` | entry stores tier at `game+0xb58+lane*2` (`0x570533`) for all tiers. Tier 4/3 = Cool/Good, 3/2/1 = Good/Bad/Miss (scores `200+10X`, `100+5X`, `+4`, `-10`). Dead-life nuance: the entry snapshots life `+0x3970`; for tier 1/2 with life 0 it clears the tier word at `0x5709a2` (so no new word), while tier 3/4 leaves the stored tier. |
| word arm `FUN_004deec0` | assembly `ev_ab0d523c92091189ee068843d33b5c3e0442d10f8590bfe20a6b4b5daf22d00b` | maps tier 1 -> control `0x11` (`0x4df438`), tier 2 -> `0x12` (`0x4df41c`), tier 3 -> `0x13` (`0x4df320`), tier 4 -> `0x14` (`0x4df304`), hides all four controls and arms the selected one via `FUN_0042f400` (`0x4df4d9..0x4df4f6`). |
| `FUN_004ec700` | pseudocode `ev_31597b9c6e4e4a0d1f8ba769f32718fa641097dc0c0dd77530fe23f2a1073a8a` | Playing command/caption handler (cases `0x65`, `100`, `0xbbf`, `0xfad`, `0xfb1`, `0xfb2`, `0xbc4`); **not** the judgement-word arm. |
| word art resolver `FUN_004e7850` | pseudocode `ev_7589dcf9c8d2d211c3d9b0c31ff52dd10f7d9dbbb09e24ce098ec5ffa61007ce`, archive case constants `ev_2dd4791ed7396038d0be31281a0d66eb6a747b7db7de3ffa956b25079be598e0` | the `_Note_Miss/Bad/Good/Cool.ojt` records are resolved by the display gate (`FUN_004189b0` -> `FUN_00415d40` tests bit 1 `& 2` of Display `+0x28`; `ev_3ca58bc6…`, `ev_18d2c3e4…`, `ev_95db08b4…`). Gate set -> `%s%d.%s` stage-numbered `Note_<tier><stage>.ojt`; gate clear -> bare `%s.ojs` `Note_<tier>.ojs`. |
| word view/player | `FUN_0042f400` assembly `ev_cc10d592…`; `FUN_0042f040` assembly `ev_8a07d4e9…`; `FUN_0042f5a0` assembly `ev_88a6e181…`; image create `FUN_0050a890` assembly `ev_5e00ee8c…`; `FUN_004e85f0` assembly `ev_acf7b4fd…` | `.ojs` loads layer 1 with 6 frames and anchors, `.ojt` layer 3 with one 128x128 frame and 0.5 scale in the arm; view controls can be mode-set per frame (`FUN_004e85f0` sets mode 4 on controls `0x11..0x16` when its gate is active). The capture at `+10.19..+10.39 s` shows the 6-frame orange `Note_<tier>.ojs` fade and hide, contradicting the earlier "mode 0 persists until next rating / single-frame .ojt" reading for this environment. Setup callers now known: `FUN_004e85f0`/`FUN_004eec80`/`FUN_004f2f50` call `FUN_0042f5a0(4)` over controls `0x11..0x16` when `FUN_00417410() >= 0`, and `FUN_004dbf60` when `< 0` (fresh REA `ev_47db5f2…`, `ev_c7fb8c46…`, `ev_d0576ef1…`, `ev_645256a3…`); mode 0 is pre-setup ctor only. Exact solo live view and gate-clear `.ojs` fade remain OPEN (next step: stopped-state read of `view+0x154/+0x164` during a miss); shell mode-0 paint is OPEN deviation live-2 row 6. |

Conclusion for `7aba1372`: **CONFIRMED** on the arming rule — Miss/Bad/Good/Cool
all arm the selected word (tiers 4/3/2/1 -> controls 0x14..0x11) while life
is nonzero. The `.ojt` zero-colorkey black-box paint was a separate render
bug, not an arming bug; fixed this pass for the `.ojt` path. The dead-life
tier-1/2 clear nuance remains documented, not modelled in the shell's word
state (the shot state has life 190 > 0).

## State comparison: shot vs reference vs exe state-matched frame

Committed shot `playing-matched-native` (`crates/recomp2jam/src/shots.rs`):

- real `o2ma757` Hard chart (`real_757_chart`, level 2), `PLAYING_SONG`
  id 757, difficulty 2, speed code 3, room arena 3 (`Playing_NormalBG3`),
  no input, paint at `PLAYING_MATCHED_PAINT_MS = 8000` ms.
- At 8 s it rates the passed notes Miss: `BAD 0`, `MISS 27`, life 190 > 0
  (Hard Miss -30), and arms the Miss word (correct statics). Caption is the
  synthetic `First` catalog stand-in; volume raw 148 -> `58％`.

Reference `playing/exe.png`: `MISS 0`, `BAD 0`, no notes, no word, full life,
empty TIME bar (Playing entry, `+2.189 s` after 4013).

State-matched exe frames from the same run (`solo-stream2`, `+10.19` to
`+10.39 s`): `BAD 0`, `MISS 27`, life 190, orange `MISS` word (`Note_Miss.ojs`
frames) — the same tally/time class as the shot. Raw cell diffs of the current shot (after
the zero-colorkey fix below) against the state-matched exe frame
`t+10.190.raw` (tolerance 8, same 4x3 grid): `[6.055, 0.8475, 0.6675,
0.5575, 10.6775, 3.73, 2.0325, 0.0, 4.72, 2.4425, 4.18, 3.3175]`; against
the restored early reference: `[1.64, 0.7775, 0.6675, 0.5575, 3.6425,
2.6925, 2.0325, 0.0, 2.6275, 1.655, 4.4375, 3.3175]` (before the fix
`cell_0_1` was 10.8675 from the black-boxed sprite). `cell_0_1` still fails
the 1.7975 baseline in both comparisons.

Verdict — three separate issues, in order:

1. **Shot/reference state mismatch (oracle baseline problem).** The restored
   reference is a Playing-entry `MISS 0` frame; the shot is an 8 s `MISS 27`
   frame. The committed baseline (`cell_0_1 = 1.7975`) encodes the no-word
   pair. Any correct shot that shows the armed Miss word in `cell_0_1` fails
   it; the Dec-11 shot passed only because the old code wrongly omitted the
   word. The baseline cannot be fixed by code.
2. **Real word-rendering divergences (static + capture).** (a) The archived
   `.ojt` words store colorkey `0x0000` (e.g. `Note_Miss1.ojt` 128x128, 12028
   zero words); the shell staged them without the zero-key alias, so the
   transparent border painted opaque black — fixed this pass for the `.ojt`
   path (`with_zero_key_aliased`, test
   `judgement_word_staging_aliases_the_zero_colorkey`). (b) The captured exe
   took the display-gate-clear resolver branch and drew the 6-frame orange
   `Note_<tier>.ojs` at native scale/anchors (view origin `(126,368)`,
   frame anchor e.g. `(-54,-20)`); the shell stages only the gate-set
   `Note_<tier><stage>.ojt` (at stage 3 this is the Korean `빨리!` 128x128
   art, half-scale) and paints one static frame. The shell's own display
   model (`display_flag_word(0, DisplayCaps::default()) == 1`) has bit 1
   clear, matching the capture, so staging the stage-numbered `.ojt` is a
   real divergence. Next step: implement the gate-clear `.ojs` frame/anchor
   staging and its 6-frame lifetime (owner/architecture call on modelling
   the display gate; kept OPEN here).
3. **Capture trace to fix the oracle.** Candidate state-matched reference
   frame `~/scratch/rendered-oracle-restore/solo-stream2/t+10.190.raw`
   (MISS 27, orange word; also `10.239/10.289/10.339/10.389` for the fade) is
   in the same run. Proposed (needs owner approval, do not silently change
   `rendered-compare-baseline.json`): re-capture/accept a state-matched
   `playing/exe.png` (MISS 27 instant), fix the word-rendering divergence,
   then regenerate the `playing` baseline row with the reason recorded in
   the baseline file. The shot fixture stays at the 8 s all-miss instant
   (`docs/parity-method.md` state-match rule) rather than being bent to the
   mis-captured early `MISS 0` frame; the reference, not the fixture, is the
   wrong state here.

## Gate steps now

- `scripts/check-scene-parity.py`: still **SKIP** because
  `~/scratch/paired-shots-v3/states` is absent. A partial directory would
  turn the named SKIP into 9 missing-state failures, so none was created.
- `scripts/check-rendered-compare.py`: **SKIP** again after the partial
  Playing capture was moved to
  `~/scratch/rendered-oracle-restore/references-o2jam-partial/`. With it
  under the gate path the step failed on state mismatch (below).
  - Against the Dec-11 baseline shot (`7b3a7233`, built in scratch): **PASS**
    all 12 regions (`cell_3_1` 0.0, `cell_0_2` 2.6275, `cell_1_2` 1.655).
  - Against current `HEAD` shots (after the zero-colorkey fix): **FAIL**
    `playing/cell_0_1: 3.6425 exceeds baseline 1.7975`; the other 11 cells
    pass. Before the fix the same cell read 10.8675. Cause is the 8 s shot's
    legitimate MISS 27 word appearing against the `MISS 0` early reference,
    plus the word-art divergence above (the shot now paints the transparent
    stage-3 Korean `빨리!` glyph at the pinned centre).
  - State-matched exe frame comparison: all 12 cells above baseline in the
    same geometry because the states differ structurally (note positions,
    word art, fade), so a new baseline is needed after the recapture.

## Rig Playing classifier (verified and fixed)

`scripts/wine-scene.py::playing_is_up` required
`PLAYING_HUD_BLUE_FRACTION > 0.20`; measured on all 200 frames of
`solo-stream2`: lane dark 0.784–0.903, HUD blue 0.0 early / 0.0013 median /
0.0021 at 8.54 s / 0.0033 at 11.29 s / 0.0845 max at the GAME OVER
transition. The HUD box's only blue is the small TIME fill; the old 0.20
threshold could never pass. Fixed to lane > 0.70 and HUD blue > 0.001 with
the measured stops in the constants; other measured scenes stay out
(planet lane 0.61, channel 0.57, waiting 0.17, loading 0.13). Tests updated
in `scripts/tests/test_join_stimulus.py` (real-capture signature and
planet-like negative). The stock `--target playing` leg still waits for the
4014 cue and the window after it is short; verify with a live rig run before
claiming the drive leg is green.

## Other references / blockers

1. **Playing oracle:** owner decision needed on accepting the
   state-matched MISS 27 frame and re-baselining `playing`; code still has
   the `.ojs` display-gate word branch to implement (see above).
2. **paired-shots-v3:** needs the original Nov-23 scenarios (empty room
   list, pairing seats, side scenes `myroom`/`musicshop`/`itemshop`,
   two-session `music-select`) plus the original rig script; no backup was
   found. Until then `check-scene-parity` stays SKIP.
3. **Other `references-o2jam` scenes** were not restored: current-script
   captures differ from the committed baselines (channel max 61.1% over,
   room 14.0%, waiting-master 1.7%, waiting-guest 0.35%) and the side-scene
   and two-session scenarios have no single-command reproduction. Captures
   are under `~/scratch/rendered-oracle-restore/` only.
4. **Host bot gaps:** `scripts/wine-room-host.py` now exposes `--arena`,
   `--difficulty`, `--speed`; game-mode/room-kind still has no explicit
   option (the `create_room` body bytes stay hardcoded), and the arena-3
   frames still needed the documented local arena edit in the restore run.
