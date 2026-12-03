# `music-select` native pair — structural diff and cache-only fix

Method: `docs/parity-method.md`. exe: `OTwo.exe` 7.55 sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2. Frame: `~/scratch/paired-shots-v3/states/music-select/exe.png`
(800x600). No exe was booted and no capture was made in this lane.

## What the frame shows

`docs/parity/scene-parity-gate.md` reads the frame as a Waiting room
with one seated member and the blue 곡선택 button at the lower right.
The `metrics.json` note in the pair directory calls it "song panel open
on both"; that note is contradicted by the provenance table and by the
frame: the eight avatar covers and the TEAM/SKILL/SPEED column are
visible, and the search table is not. The baseline comparison used
`musicselect-native.png`, which **opened** `DAILOG_SELECTMUSIC` over
those covers. That was a scenario mismatch, not a missing paint.

## Structural diff before the fix

Boxes are excised from the 800x600 native canvas; pixel counts are
`max(abs(RGB_delta)) > 24` against the pinned frame.

| Region | Box | Changed px | Control / paint site |
|---|---|---:|---|
| Search list rows + filter columns | `(330,100)-(780,390)` | 126,842 in box | `DAILOG_SELECTMUSIC` art staged by `stage_select_music_art`; the frame has no dialog control at all. The exe posts dialog scene type 7 only from MUSELECT `0x16200003` (`FUN_004b2540`, file `0xb2622`, ev `ev_f18d9b2f517d0a3b4fcb03cce16b2d6964a7233f7ee93daf4f08d0e48d9ec826`). |
| Top header | `(8,8)-(792,45)` | 26,117 | `CHNUM_10/01` (`0x1650004A/4B`), `RMNUM_*`, mode plate, MAPNAME. Master arm `FUN_004b4a00` file `0xb4a00` ev `ev_7e1e50fd329664ebacb23214247916f1d24a559f0cafa686cba71759a3d8c547` enables the chrome; `docs/parity/waiting.md` #372 pins where the wire digits print. |
| Seat grid / background | `(28,50)-(590,428)` | 206,491 | `COVERAVATAR1..8` (`0x1650003D..44`, rects 60..67) and `Wait_Team?.ojs` (`0x16201004..0B`); role arms `FUN_004b4a00`/`FUN_004b4d30` file `0xb4a00`/`0xb4d30` ev `ev_7e1e50…`/`ev_87a8bffa39dbb33077311ecd66b3aa361a2296690557ef09a83854814a6c2baf`. |
| Right panel | `(610,50)-(792,430)` | 67,241 | START `0x16202012`, MUSELECT `0x16200003`, skill arrows `0x16200050..55` and covers `0x1650005B..5D`; same two role arms. |
| Chat strip | `(10,440)-(525,592)` | 66,964 | LIST/EDIT caption rects (file-traced rects 42/19); the frame's history rows are not staged in the scripted shot. |
| Random cards + song rect | `(530,440)-(792,592)` | 34,594 | `WAITING_RANDMAP` `0x1650004F` and `EFFECT_1/2` `0x16500045/46`; MUSELECT rect `(540,493)-(594,542)` (`docs/room-enums.md`). |

## Fix

`stage_select_music_art` now calls `cache_select_music_scene`, the same
call the live boot uses (`crates/recomp2jam/src/live_art.rs:351`), so
the scripted native shot caches the dialog for MUSELECT but leaves the
Waiting art inked. Guard
`musicselect_native_shot_inks_waiting_seats_where_the_dialog_was`
probes `(420,220)` and `(600,120)`, two seat-panel pixels under the
former dialog, with the production caller chain named in the test.

## Measurement

Structural SSIM (`check-scene-parity.py::structural`, Gaussian 2) on
the pinned frame, same shot generator before and after:

| Shot | Structural |
|---|---:|
| `shots-fresh/musicselect-native.png` (this base, before) | 0.4089 |
| `scene-musicselect-lane/shots-after/musicselect-native.png` | **0.9520** |

The inventory document's 0.4148 was measured at base `680e1145`;
the locally rebuilt baseline at this base is 0.4089. The 0.99 bar is
**not** claimed as met.

## Still OPEN

The residual 39,218 changed pixels are scenario fields, not placement:
header wells read `Ch.??/No.??/HX2` instead of `Ch.01/No.0000/HX1`;
seat 1 carries a second member and READY instead of one seated member
with star/PC badges; SPEED reads `X2` and three SKILLCOUNT values are
inked where the frame has none; the chat shows two scripted ASCII rows
instead of the frame's four; the two mini Random cards are blank. Each
needs the wire/session state of the pinned leg before a paint change is
evidence-based. No qualified exe frame of the open song dialog exists,
so dialog-row paint cannot be compared at all. Do not add `music-select`
to `PAIRS` until these are matched and the row passes 0.99.
