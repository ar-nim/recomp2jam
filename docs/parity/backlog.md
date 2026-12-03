# Parity backlog — the standing queue

This file is the single ordered list of what is not yet at exe parity. A row
leaves only when the EXE read, the port and a Guard that can fail on the thing
it names all exist, or when the row states the next evidence step.

Method: `docs/parity-method.md`. Denominators: `docs/parity/census.md` (1,302
controls), `docs/pins/control-census.md` (619 interactive),
`docs/pins/opcode-census.md` (82 wire ids), `docs/parity/coverage/*.md` (915
paint ids), `docs/playing-runtime-paint.md` (runtime ink).

## Execution rules (learned the hard way)

- One shared cargo target dir (`~/scratch/cargo-target-lanes`) and per-lane
  `--lib --bins` tests; the full suite runs **once per wave**. A landing takes
  ~30 s, not 50 minutes.
- A guard must be able to fail on the thing it names; prove it with
  `scripts/mutate.sh`, which restores with `git checkout`, touches and rebuilds.
- A port needs a caller that is not a test; `scripts/reachability-audit.py`
  fails on a new orphan.
- A quoted mutation is not proof until it runs; `scripts/t.sh` refuses a path
  that runs nothing.
- Generated docs are never hand-edited except a coverage file's reason cell.

## The queue

| # | surface | remaining | next action |
|---:|---|---:|---|
| 1 | Paint census truth: print mode vs strict guard | 1 defect | the generator's print mode counts `DIALOG_EMOTION` (6) and `DIALOG_SKILLIINFO` (10) as staged while the strict guard calls them unstaged. Make both use one stage context, regenerate, and let the guard and `--check` agree. This also settles whether those two sheets need work at all |
| 2 | Paint ids by reason | 336 OPEN | split by reason and scene, then finish the largest non-Playing family: `GIFTVIEW` is done (15/16), remaining `N` sheets are small; the big block is `P` runtime ink outside Playing, which needs a per-scene runtime read |
| 3 | Rig-dependent stories | 48 listed, 10 picked | `docs/parity/rig-rescope.md` holds 48 story lines (6 subsystems) with READ / GUARD / NET / NEXT; the 10 highest-value rows are dated below. No issue was closed or reopened |
| 4 | Scenes not covered by a pinned pair | ? | list the states the client can show that have no exe frame in `scripts/check-scene-parity.py` `PAIRS`, then pin the frames that exist |
| 5 | `STATE_CHANNEL` scene | 31 ids | spriteless block, reason Z; confirm once that the exe never gives it geometry (bare `BOUND` read on 2026-12-02) and close the row with that citation |

## Static-first picks from row 3 (2026-12-04)

Counts per row: EXE reads / seam guards / rig frames (regression net only).
`OPEN` means the read is named but not yet specced or ported.

| date | issue | subsystem | reads | guards | rig frames | state | next evidence |
|---|---|---|---:|---:|---:|---|---|
| 2026-12-04 | #1156 | Room | 1 | 1 | 2 | pinned | `FUN_00491af0` file `0x91af0`; guard `room_next_up_prints_the_exe_level_threshold_not_the_experience` |
| 2026-12-04 | #625 | Playing | 4 | 1 | 1 | OPEN | files `0x1714b0`/`0x176c3b`/`0x176c42`/`0x176646..0x17667a` → branch guard |
| 2026-12-04 | #647 | Playing | 2 | 1 | 2 | OPEN | files `0x176e60`/`0x176646..0x176709` → hold/tail table guard |
| 2026-12-04 | #645 | Playing | 2 | 1 | 2 | OPEN | files `0x16e660`/`0x16e7dd` → 4014 type-1 field guard |
| 2026-12-04 | #643 | Playing | 1 | 1 | 2 | OPEN | file `0x15fa20` xref → 4015 member-slot write guard |
| 2026-12-04 | #640 | Result | 1 | 1 | 2 | OPEN | files `0x15fc66`/`0x15fcc8`/`0x15fd11` → master 4018 row guard |
| 2026-12-04 | #641 | Result | 1 | 1 | 2 | OPEN | 4018 `+0x2142..+0x2168`, `+0x30` → peer row guard |
| 2026-12-04 | #605 | Loading | 1 | 1 | 1 | OPEN | file `0x1718b0` ev `66e60d16…` → chart-gate guard |
| 2026-12-04 | #611 | Loading | 1 | 1 | 2 | OPEN | state-10 key handler xref → back-edge guard |
| 2026-12-04 | #672 | Result | 1 | 1 | 1 | OPEN | 4018 row reader → peer caption guard |

Closed on 2026-12-02: interactive controls **0** unported; wire codecs **82 of
82** (54 pinned); scene exceptions **0** (`myroom` 0.9907); `STATE_PLAYING`
runtime half complete (24 dead, 19 runtime ink, 172 painted and guarded).

## Log

- 2026-12-02: interactive 412 uncertain -> 0; paint counts ink (579 inking);
  wire closed; Playing runtime closed (#1215 #1216 #1217); the channel mode press
  dials the exe host/port; the close gate checks chain symbols (#1211); the
  screening table is generated; the reachability audit and the
  pin-owns-its-value check are in the gate (#1213 #1214); landings 30 s.
