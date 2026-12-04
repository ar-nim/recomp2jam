# STATE — read this first (#1169)

Parity campaign, O2Jam 7.55. Authority: `docs/parity/backlog.md` (numbers) and
this file (current focus). The long ledger `~/scratch/impl-2026-11-25/PROGRESS.md`
is append-only history.

## Where the loop is

Every axis is at zero except: Room scene 0.9831 (bar 0.99), 273 paint rows
classified by reason, 28 rig rescopes. Main is green, gate `PASS: 7 state(s)`,
reachability orphans 0.

## In flight

- `scene-room-final`: Room 0.9831 -> 0.99 (last three regions).
- `scene-room-final` alone; `rig-ports3` landed (rescopes 21-30, 18 left).

## Closed this tick

- #1169 heartbeat ledger (STATE.md + schedule reads it first), #1202 shot
  scenarios, #1204 transport seam (its "injected clock" premise was stale: the
  guard already injects; the 48-thread failures are a starved server thread,
  held by the 16-thread pin).

## Rule that cost the most to learn

A guard must fail on the thing it names, and a port needs a caller that is not
a test. When a merge is not converging, reset to green and rebase the lane;
never extend a repair.
