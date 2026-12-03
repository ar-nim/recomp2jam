# Parity backlog — the standing queue

This file is the single ordered list of what is not yet at exe parity. It is
kept current as work lands, so progress never depends on anyone remembering a
playtest finding. A row leaves only when the EXE read, the port and a Guard that
can fail on the thing it names all exist, or when the row states the next
evidence step.

Method: `docs/parity-method.md`. Denominators: `docs/parity/census.md` (1,302
controls), `docs/pins/control-census.md` (619 interactive), `docs/pins/opcode-census.md`
(82 wire ids), `docs/parity/coverage/*.md` (915 paint ids), `docs/playing-runtime-paint.md`
(runtime ink).

## Order of attack

Work the top row first. A wave is up to four lanes; every lane is verified
before it lands (cited arm read by the integrator, guard run, one mutation run).

| # | surface | remaining | next action | tracking |
|---:|---|---:|---|---|
| 1 | Playing runtime ink, reason P | 111 | emblems (24): trace a caller/rect array for `FUN_004e08b0`; jam (24): find the Playing trigger for `FUN_004a29c0`; OHM (16): find the writer of `0x145000B5`; popups (8): xref the array at `file 0x4da8b1` stride `0x11c`; then the remainder by family | #1215 #1216 #1217 |
| 2 | Paint ids, all scenes | 336 | the reason tells the work: `P` runtime (see row 1), `N` parked dialog (needs a mount), `Z` spriteless (no geometry by design), `B/C` block-self and code-only. Generate the per-scene split and work the `N` and `P` rows first | `docs/parity/coverage/*.md` |
| 3 | Interactive controls | 3 | music-select data writers: rank `+0x21c`, date bytes `+0x230..+0x232`, picked byte `+0x52` | #1207 |
| 4 | Wire ids without a codec | 0 | closed: six handler reads pinned, literal `COMMAND` codecs for 3006/3010/3014/4005, named decoder guards; remaining codec gaps 4024/4058 | `docs/pins/opcode-census.md`, `docs/codec-body-widths.md` |
| 6 | Environment checks the retros asked for | 2 | #1213 reachability audit (a port with no non-test caller), #1214 the pin-owns-its-expected-value rule | #1213 #1214 |
| 7 | Rig-dependent stories | ~45 | re-scope to static-first: each becomes an EXE read plus a seam guard, with the rig run as a regression net only | `docs/parity-static-coverage.md` |

## Standing rules for every row

- A guard must be able to fail on the thing it names. Prove it with
  `scripts/mutate.sh`, which restores, touches and rebuilds.
- A port needs a caller that is not a test. If nothing reaches it, say so and
  mark the row OPEN with the next evidence step.
- A quoted mutation command is not proof until it runs: three lanes this week
  quoted commands that could not reproduce (duplicated `--from`, a non-compiling
  `--to`, a wrong test path). `scripts/t.sh` refuses a path that runs nothing.
- Generated docs are never hand-edited: `docs/pins/control-screening.md`,
  `docs/parity/coverage/*.md`. Change the source (TSV or staging) and regenerate.

## Log

- 2026-12-03: row 5 closed — MyRoom's divergent region was the avatar portrait
  `0x15700012`, pixels `(101,153)-(143,270)`; the EXE always stages a figure
  there, so the shot now stacks the naked default kit. Structural 0.9889 →
  0.9907; the `KNOWN_FAIL` entry is gone (#1198).
- 2026-12-02: interactive residual 412 uncertain -> 3; paint axis counts ink
  (579 inking, 336 OPEN); wire 76 of 82 codec'd, 48 pinned; Playing wave 1
  pinned 92 of 203 reason-P ids; channel mode press now dials the exe host/port;
  close gate checks chain symbols; screening table generated.
