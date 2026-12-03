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
| 3 | Rig-dependent stories | ~45 | re-scope each to static-first: an EXE read plus a seam guard, rig run as a regression net only. Produce the list with a next evidence step per story |
| 4 | Scenes not covered by a pinned pair | ? | list the states the client can show that have no exe frame in `scripts/check-scene-parity.py` `PAIRS`, then pin the frames that exist |
| 5 | `STATE_CHANNEL` scene | 31 ids | spriteless block, reason Z; confirm once that the exe never gives it geometry (bare `BOUND` read on 2026-12-02) and close the row with that citation |

Closed on 2026-12-02: interactive controls **0** unported; wire codecs **82 of
82** (54 pinned); scene exceptions **0** (`myroom` 0.9907); `STATE_PLAYING`
runtime half complete (24 dead, 19 runtime ink, 172 painted and guarded).

## Log

- 2026-12-02: interactive 412 uncertain -> 0; paint counts ink (579 inking);
  wire closed; Playing runtime closed (#1215 #1216 #1217); the channel mode press
  dials the exe host/port; the close gate checks chain symbols (#1211); the
  screening table is generated; the reachability audit and the
  pin-owns-its-value check are in the gate (#1213 #1214); landings 30 s.
