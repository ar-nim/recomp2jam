# Rendered-oracle reference status (2027-01-01)

Scope: restore the machine-local exe reference captures that the gate skips
when absent, under the worktree brief; no production code changes and no
captured bytes committed.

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

## Regenerated: Playing reference frame set

Restored under the expected path:

- `~/scratch/references-o2jam/playing/exe.png`
  (800x600, 280722 B, sha256
  `5cd07fec3314a9a540e88121ab6a5d431c415a997d040a685f27c27db846793b`)
- `~/scratch/references-o2jam/playing/regions.json` (12 cells,
  200x200, names `cell_0_0` .. `cell_3_2`)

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
   `~/scratch/rendered-oracle-restore/solo-run2/`.

One temporary local edit was needed and reverted before commit:
`scripts/wine-room-host.py` sends `SET_ROOM_ARENA 0` (giving P2PBG2/sunny
venue), while the oracle/baseline scene is arena word 3 (NormalBG3/storm).
The capture ran with a one-line local `0 -> 3` edit, not committed; the
script hardcodes arena 0 today.

## Gate steps now

- `scripts/check-scene-parity.py`: still **SKIP** because
  `~/scratch/paired-shots-v3/states` is absent. A partial directory would
  turn the named SKIP into 9 missing-state failures, so none was created.
- `scripts/check-rendered-compare.py` with the restored Playing reference:
  - Against the Dec-11 baseline shot (`7b3a7233`, built in scratch): **PASS**
    all 12 regions (`cell_3_1` 0.0, `cell_0_2` 2.6275, `cell_1_2` 1.655;
    every cell at or below baseline). This shows the restored frame is the
    state the committed baseline was measured against.
  - Against current `HEAD` shots: **FAIL**
    `playing/cell_0_1: 10.8675 exceeds baseline 1.7975`; the other 11 cells
    pass. Cause: commit `7aba1372` (2027-01-01, "arm the word for every
    rating and floor hold width") changed `finish_rating` so pass-Misses
    arm the judgement word. The current shot paints a black-boxed white
    MISS sprite in cell 0_1; the restored oracle frame has no word, and the
    Dec-11 shot also paints none.
  - Note: the restored frame is a pre-first-miss instant. `docs/parity/playing.md`
    says the reference is an 8 s all-miss instant (`MISS 27`), but the
    committed baseline values cannot come from a frame with the judgement
    word visible: in the solo run the exe paints an orange MISS word at
    later instants (e.g. `~/scratch/rendered-oracle-restore/solo-t8.54.png`),
    and both the Dec-11 shot and current shot mismatch cell 0_1 by 13.9% /
    18.2% there. The contradiction is documented, not silently resolved.

Other `references-o2jam` scenes were not restored: current-script captures
differ from the committed baselines (channel max 61.1% over, room 14.0%,
waiting-master 1.7%, waiting-guest 0.35%) and the side-scene
(`myroom`/`musicshop`/`itemshop`) and two-session (`music-select`) scenarios
have no single-command reproduction. Captures are under
`~/scratch/rendered-oracle-restore/` only.

## Blockers and next steps

1. **Playing judgement word / oracle state:** decide whether the baseline
   or the code changes first. The committed baseline encodes a no-word
   frame; current code paints a word on Miss and renders it as a dark box
   with white glyphs (not the exe orange MISS art). Either fix the word
   arm/render (or revert `7aba1372` if statics are wrong), or, with owner
   approval, re-baseline `playing` against a fresh state-matched 8 s frame
   (that needs a new reference and baseline raise, not a quiet edit).
2. **Rig Playing classifier bug:** `scripts/wine-scene.py`'s
   `playing_is_up` needs `PLAYING_HUD_BLUE_FRACTION > 0.20`; on this build
   the observed share was 0.001-0.038, so
   `scripts/rig-wine-run.sh --target playing` exits FAILED ("stage playing
   FAILED reason=no 4014 with play pixels") even though the exe reached
   Playing and drained to `GAME OVER`. That is why the solo recipe used the
   manual `S2C 4013` stream; fixing the threshold/signature would let the
   stock Wine leg capture Playing again.
3. **paired-shots-v3:** needs the original Nov-23 scenarios (empty room
   list, pairing seats, side scenes `myroom`/`musicshop`/`itemshop`,
   two-session `music-select`) plus the original rig script; no backup was
   found. Until then check-scene-parity stays SKIP.
4. **Other references:** restore them from the original matched-capture
   scenarios, or re-measure baselines with owner approval; the four rig
   captures tried here do not meet the existing baselines.
5. **Host bot arena:** add an explicit `--arena` (and game-mode) option to
   `scripts/wine-room-host.py` so reproductions do not need a local edit.
