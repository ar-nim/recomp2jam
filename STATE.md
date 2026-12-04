# STATE — read this first (#1169)

Parity campaign, O2Jam 7.55. Authority: `docs/parity/backlog.md` (numbers) and
this file (current focus). The long ledger `~/scratch/impl-2026-11-25/PROGRESS.md`
is append-only history.

## Where the loop is

Every measurable axis is at zero. All 8 paired scenes pass the 0.99 bar. Main is
green, gate `PASS: 8 state(s)`, reachability orphans 0. 65 issues stay open and
they are the right ones: per-state specs, owner-gated rig (#233/#242), web
surfaces, two-member scenarios, and the older menu-parity pins.
## In flight

- `itemshop-entry`: the Item Shop entry board divergence (#877, 0.671, not in
  PAIRS), static-first region diff + staged geometry fix.
- `itemshop-cart-catalog`: the catalog chrome behind the MESSAGE sheet (#886),
  a sub-region the whole-frame gate does not isolate.
- Web surfaces: the purchase shape is pinned with a guard split recorded (#1136
  stays open); #944 waits on a capture.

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
