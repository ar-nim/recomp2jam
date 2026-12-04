# Native Waiting/Room shots — structural diff and pair

Method: `docs/parity-method.md`. No exe was booted and no capture was made
in this lane. Frames are the pinned 7.55 (`83a04541…72c823b`) files under
`~/scratch/paired-shots-v3/states/`. Both shots come from the production
`recomp2jam shots` command (`main.rs::Command::Shots` →
`shots::write_shots` → `capture_all`), now with one native walk per frame
so staging cannot move the existing previews.

## Structural diff

Changed pixels are `max(abs(RGB delta)) > 24` in each box. The comparison
is only a regression net; the exe read below names the paint source.

| State | Box | Before | After | Control / source |
|---|---|---:|---:|---|
| waiting-master | header `(0,0)-(800,45)` | 4,677 | 3,667 | `CHNUM_10/01`, `RMNUM_100/010/001`, title, category plate; wire wells staged from 1003/3002 (`docs/parity/waiting.md` #372) |
| waiting-master | seat 0 `(28,50)-(170,235)` | 7,175 | 3,793 | `COVERAVATAR1`, `Wait_BossMark.ojs`, `Wait_PCRoomMark.ojs`, `Wait_ReadyText.ojs`, default male kit |
| waiting-master | seat 1 `(175,50)-(310,235)` | 5,510 | 5,889 | `COVERAVATAR2`, PC badge, member plate `Lv.1:tester`; the second figure is now staged, its raster remains a presentation gap |
| waiting-master | team/READY `(615,50)-(795,165)` | 3,281 | 2,658 | `Wait_TeamA..H`, READY (guest role), pinned `FUN_004ae350` file `0xae350` |
| waiting-master | skill/speed `(610,180)-(795,430)` | 8,876 | 7,841 | skill arrows/covers, `WAITING_SKILLCOUNT_IDS`, `WAITING_SPEED_NUM_IDS`; counts are zero as in the frame |
| waiting-master | chat `(10,440)-(525,592)` | 2,392 | 2,204 | two CP949 3013 notices from the pinned free-info strings |
| waiting-master | BPM/cards `(530,440)-(795,592)` | 11,415 | 5,110 | `BPM` 124 from catalog id 757, `WAITING_RANDMAP`, `EFFECT_1/2` |
| room | mode tabs `(0,0)-(310,70)` | 6,067 | 6,067 | `SHOW_ALLMODE/NORMALMODE/BATTLEMODE`; inactive rest desaturation stays OPEN (#113) |
| room | event banners `(300,0)-(800,60)` | 10,024 | 10,024 | server event strings; no client source |
| room | room rows `(0,70)-(625,375)` | 15,329 | 3,023 | six empty panels; stage no wire rows (the frame's orange selection outline has no row source) |
| room | user panel `(630,65)-(795,285)` | 3,540 | 2,555 | 2001 record: level 7, exp 9946, next-up 10404, default naked figure |
| room | chat `(160,410)-(520,555)` | 2,643 | 3,882 | six bare admin rows; glyph raster is presentation (owner decision e8d01) |

## Exe read and port

`FUN_004b2e30` (file `0xb2e30`) loops the eight `0x16015022 + i` seat
parents. For the local seat it reads the master flag at `0x77cd30`; for
each peer it reads the per-seat record at `+0x2190` and sets one frame per
seat child. `FUN_0052a2b0` (file `0x12a2b0`) maps those children to refresh
slots: slot 8 reads seat `+0x98`, the nonzero free-pass word behind
`Wait_PCRoomMark.ojs`; slot 7 reads `+0x94` for NoGem. Batch decompile
EV `ev_7328a3dc…` (Ghidra 12.2, exe hash above). The same batch
decompiles `FUN_004ae350` (file `0xae350`), which branches on that
`0x77cd30` byte:
master arms START and hides READY, non-master arms READY — the frame's
READY face and BPM cover are the guest arm, with the master still seated
at cover 0. The Room exp readout is `FUN_00491af0` (file `0x91af0`, EV
`ev_50cbe6c7…`): the level-indexed table gives `10404` at level 7.

The port stages that data in `crates/recomp2jam/src/shots.rs`:
`paired_waiting_room` (two seats, master/peer flags, both free-pass words,
`Ch.01/No.0000`, title, speed X1, zero skill counts), `paired_room_game`
(empty room list, level-7 identity), and the CP949 notices. Both games
are called by `capture_all`, not by tests.

## Gate metric

`check-scene-parity.py::structural` (grayscale, Gaussian 2, its own
`load_ssim`), never a raw or subimage compare:

| Shot | Structural | Bar 0.99 |
|---|---:|---|
| `~/scratch/scene-waiting-room/shots-baseline/waiting-master-native.png` | 0.9726 | FAIL |
| `~/scratch/scene-waiting-room/shots-final/waiting-master-native.png` | **0.9904** | PASS — added to `PAIRS` |
| `~/scratch/scene-waiting-room/shots-baseline/room-native.png` | 0.9667 | FAIL |
| `~/scratch/scene-waiting-room/shots-final/room-native.png` | 0.9808 | FAIL — no pair |

## Mutation proof

`scripts/mutate.sh` on this lane (each run restored and rebuilt):

- `free_pass: PAIRED_FREE_PASS,` → `free_pass: 0,` —
  `waiting_master_native_shot_inks_the_star_and_both_pc_badges` panicked:
  `guest seat must ink the orange PC badge, got [33, 74, 132]`;
  `MUTATION RED … EXIT: 101`.
- `member: Some(member(PAIRED_WAITING_MASTER, true, true)),` → `false` —
  same guard panicked on the green star; `MUTATION RED … EXIT: 101`.
- `experience: PAIRED_ROOM_EXP,` → `experience: 0,` —
  `room_native_shot_prints_the_pinned_level_seven_record` panicked:
  `got 13 strokes`; `MUTATION RED … EXIT: 101`.

## Stay OPEN

Room: inactive mode tabs keep their coloured rest frame because the exe's
rest desaturation is measured but unexplained (#113, `docs/hover.md`); the
orange row-selection outline, event banners and rank/notice text have no
pinned client source. No room `PAIRS` row until those are evidenced and
the frame reaches 0.99. Waiting: the second member's exact name ink and
font raster remain presentation residuals; no new paint is claimed.
