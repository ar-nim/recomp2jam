# STATE — read this first (#1169)

Parity campaign, O2Jam 7.55. Authority: `docs/parity/backlog.md` (numbers) and
this file (current focus). The long ledger `~/scratch/impl-2026-11-25/PROGRESS.md`
is append-only history.

## Where the loop is

Every measurable axis is at zero. All 9 paired scenes pass the 0.99 bar. Main is
green, gate `PASS: 9 state(s)`, reachability orphans 0. 57 issues stay open and
they are the right ones: per-state specs, owner-gated rig (#233/#242), web
surfaces, two-member scenarios, and the older menu-parity pins.
## In flight
- #916 inventory landed (78 LIVE/205 SEAM/155 NONE). #1218 drain-race fix landed (settle_payment remainder open). #293 rows 9/17/18 statics pinned, long-note gap ported.

- Out: `two-member-statics` (#623+6), `music-select-live-guards` (#916), `waiting-live-guards` (#916), `playing-spec-2` (#293).
- Landed: #401/#423/#528/#530/#601/#875/#1116 closed; #315/#498/#605/#625/#773/#1109/#1125 commented. #605: Loading refusal NOT silent — sheet + 3005 ported. #497 commented (tier-0 ratchet). #750 commented (WebFormNavigation ported). #1207 commented (CHECKALL gate). #301: OPEN-9 ported (sound-tab silence), OPEN-10 static negative; #1218 filed for the drain-race flakes.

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
