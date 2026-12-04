# Music-select seat-avatar and song-panel cells: v3 vs gate frame (#884)

Method: `docs/parity-method.md`. The decompiled 7.55 `OTwo.exe` is the spec;
pixels are only the regression net. Target sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
REA/Ghidra 12.2, image base `0x400000` (`VA = file offset + 0x400000`).
No exe was booted and no decompiled code is reproduced here.

## Whole-frame gate measure

Frames: pinned exe `~/scratch/paired-shots-v3/states/music-select/exe.png`
against a fresh native shot from `target/debug/recomp2jam shots`. Command:

```
env -u CARGO_MANIFEST_DIR -u O2JAM_INSTALL_ROOT \
  target/debug/recomp2jam shots --out-dir ~/scratch/music-avatars-shots
python3 scripts/check-scene-parity.py ~/scratch/music-avatars-shots
```

`check-scene-parity.py::structural` (grayscale, Gaussian 2) reports
**`music-select structural=0.9905`**, PASS; all eight `PAIRS` states pass and
the checker exits 0. The v3 `metrics.json` still records raw 0.871722 and the
v3 `rust.png` measures 0.9274 under the same structural function — that pair
is not the gate pair.

## Region numbers

Each crop uses the checker's own `structural` function on the two crops
(Gaussian 2). Boxes are native pixels; M2/M6/M7 are the boxes named in
`docs/parity/musicselect-cart-statics-dossier.md` §1.1, and the last three
are the v3 `top_changed_cells` that carried the "seat avatar figures and
song-panel side chrome" label.

| Cell | Box | v3 pair | gate pair |
|---|---|---:|---:|
| Seat grid M2 | `(33,54)-(303,228)` | 0.8557 | **0.9542** |
| Seat figure top cell | `(80,180)-(160,260)` | 0.8524 | **0.9998** |
| Song panel M6 | `(536,448)-(596,545)` | 0.3428 | **0.9952** |
| Random arrows/cards M7 | `(630,448)-(700,559)` | 0.5976 | **0.9796** |
| Right chrome | `(640,280)-(800,560)` | 0.6430 | **0.9902** |
| v3 cell `(640,480)` | `(640,480)-(720,560)` | 0.5877 | **0.9994** |
| v3 cell `(720,480)` | `(720,480)-(800,560)` | 0.2189 | **0.9990** |
| v3 cell `(640,300)` | `(640,300)-(720,380)` | 0.9941 | 0.9914 |

The lower-right chrome cells that gave v3 its title are closed. The two
residual cells are the occupied seat figure and the random-card arrow band.

## What the residual cells show

By eye on the pinned exe frame and the fresh native shot:

- Seat 1 in the exe is a male, bare `Lv.? tester` figure with green star and
  PC badges; ours is a female `Lv.2 Lujia` figure. The exe's READY band is
  blue, ours is red. This is a different member identity/readiness phase
  (wire content), not a wrong rect or anchor.
- TEAM and the six skill arrows now share the same faces in both frames. The
  mini-card borders and `?` ink also match. The remaining right-column delta
  is the two blue pager arrows under the big Random card: the exe inks blue
  at `(640,543)` and ours inks gray.

## EXE sources and the arrow contradiction

Fresh batch decompile
`ev_9c8750f694e9949113d8e64973de23a1d9ceda210236535ab401d910bca611d2`
(parent `ev_8f747ff863905e548cebf40a63ef6e5a2e70ce8bace7c8d7047deca123edb441`;
item reads `ev_e3fceaf632fd78e21cf923218278c1be91d35e8a229d38243ac0ad0cf2f71408`,
`ev_0295d8aca75b334f3ea87ac55e61e1956b8517879752be412b3987e1ef88158b`,
`ev_61913318a2e12a73348ff690c63af3036f5611b0b06bf9c8e35397811cd8786f`):

- Seat captions/figure staging: `FUN_004b2e30`, VA `0x4b2e30`, file
  `0xb2e30`. It loops eight `0x16015022 + seat` parents; the local seat reads
  `DAT_0x77cd05` (name) and `DAT_0x77cd20` (level), peers read
  `DAT_0x77ee95 + seat * 0x2190`, and `DAT_0x77cd30` selects the master
  variant. Figure/name content is carried by those records, not by a paint
  constant. Earlier pin: `ev_5fa0903560b0c24232533180f24ee281311a4af11e382a63ec756fa1882d298e`.
- Role gate: `FUN_004ae350`, VA `0x4ae350`, file `0xae350`, evidence
  `ev_aa74bced2e8264910180f80e1642cd4aa751dc3e64570b7ddb61ac7310b08663`.
  Master arm `FUN_004b4a00` (VA `0x4b4a00`, file `0xb4a00`) enables START
  `0x16202012`, MUSELECT `0x16200003`, map arrows `0x1620000C/0D` and six
  skill arrows `0x16200050..55`, and clears `0x1650001D..1F` frames.
  Guest arm `FUN_004b4d30` (VA `0x4b4d30`, file `0xb4d30`) sets READY and
  the cover frames. Both arms are in this fresh batch; earlier pin
  `ev_83d715f18cc0b7accc9b9e207062bd3a0d821c158b1d00af5bf44feaf458e7b4`.

ControlList ordinal pairing puts `IDC_BUTTON_SWAIT_MAPLEFT 0x1620000C` and
`IDC_IMAGE_SWAIT_COVERLEFT 0x1650001E` on the **same** bound rect
`(631,539)-(663,559)` (right pair at `(667,539)-(700,559)`), verified with
`o2jam-dump rect` against `Interface1.opi`. The installed
`Wait_Cover_Left/Right.ojs` bodies hold one gray record; `Wait_MapLeft/Right.ojs`
hold two records, the second cyan. The exe's arrow ink at `(640,543)` matches
the baked `State_Waiting.ojs` record 0 word `0x0E7E`, not either hot body's
record. The statics say the master arms the map arrows, but the exe pixels
show the baked sheet; that contradiction is recorded here, not silently
resolved.

A trial patch that skipped the gray cover bodies for a master exposed the
cyan map-arrow record instead: the M7 box fell to 0.9367 and whole-frame
structural fell to **0.9898** (below the 0.99 bar). The patch was reverted;
no staged-geometry change is claimed. Painting the sheet record at the arrow
rect would be pixel tuning until the writer/enable contradiction is settled.

## Verdict and OPEN step

The v3 finding is **stale as a gate-blocking finding**: the newer frame's
whole-frame measure is 0.9905 and the two v3-highlighted lower-right cells
now measure 0.9994 and 0.9990. It is **real but scenario/phase-driven at the
region level**: the seat cell is 0.9542 (different member/readiness) and the
random-arrow cell is 0.9796 (role-arm versus baked-ink contradiction).

Next evidence step: pin which writer leaves the map/cover arrow controls
unpainted in the quiesced master frame — a stopped-state read of their control
words under the qualified exe leg, or a REA forward trace from the `0x1620000C`
and `0x1650001E` setters. Do not change paint geometry before that pin. This
does not close #884; the integrator owns that call.

## Guard and mutation record

No production code or new guard lands with this finding: the attempted
staged-arrow patch was reverted after it broke the whole-frame bar. The
existing role gate was checked on the reverted tree with `scripts/t.sh`:
`screens::game::game_tests::master_paints_map_and_skill_buttons_that_a_guest_hides`
passed (exit 0). `scripts/mutate.sh` changed one occurrence of the MAPLEFT id
in `waiting_control_armed_for_role` to `MAPLEFTX`; that guard panicked
`map/skill body at (60,40) follows the master role`, `left: true`, `right:
false`, `MUTATION EXIT: 101`, and the script restored the tree clean. This
proves the role gate is a real guard; it does not claim proof for the
unsettled arrow ink source.
