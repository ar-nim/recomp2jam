# STATE — read this first (#1169)

Parity campaign, O2Jam 7.55. Authority: `docs/parity/backlog.md` (numbers) and
this file (current focus). The long ledger `~/scratch/impl-2026-11-25/PROGRESS.md`
is append-only history.

## Where the loop is

Every measurable axis is at zero. All 9 paired scenes pass the 0.99 bar. Main is
green, gate `PASS: 9 state(s)`, reachability orphans 0. 63 issues stay open and
they are the right ones: per-state specs, owner-gated rig (#233/#242), web
surfaces, two-member scenarios, and the older menu-parity pins.
## In flight

- Out: `musicshop-master` (#401), `myroom-faces` (#423), `myroom-slot-filter` (#530), `musicshop-presses` (#528).
- `rounds-4048` landed (#601 commented: 11 rounds ported; Playing-entry wait gate is the close blocker).
- Landed: waves 24-25 (#877/#396 closed; #611/#884/#886/#888 commented); play-local fixed.

## Rules the loop runs on

- Backlog is the only authority; the queue table is edited only by the
  integrator, lanes append to the Log.
- A guard must fail on the thing it names (`scripts/mutate.sh`); a port needs a
  caller that is not a test (`scripts/reachability-audit.py`, 0 new orphans).
- Scene parity uses `scripts/check-scene-parity.py::structural` (blurred
  grayscale), never raw `compare`, never `-subimage-search`.
- Static-first: rig runs verify, never lead. The exe is the behavior oracle.
- Landings: `scripts/land-lane.sh`; tests are `--lib --bins` per lane, the full
  suite once per wave. Main must stay green; a non-converging repair is reset,
  not extended.
