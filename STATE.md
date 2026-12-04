# STATE — read this first (#1169)

Parity campaign, O2Jam 7.55. Authority: `docs/parity/backlog.md` (numbers) and
this file (current focus). The long ledger `~/scratch/impl-2026-11-25/PROGRESS.md`
is append-only history.

## Where the loop is

Every axis is at zero except: 273 paint rows classified by reason, 18 rig
rescopes. All 8 paired scenes pass the 0.99 bar. Main is green, gate `PASS: 7 state(s)`,
reachability orphans 0.

## In flight

- `scene-room-final`: Room 0.9831 -> 0.99 (last three regions).
- `scene-room-final` alone; `rig-ports3` landed (rescopes 21-30, 18 left).

## Closed this tick

- #1169, #1202, #1204, #1206, #1205, #1207, #1203, #1198.
- All 8 paired scenes at the bar (Room 0.9937 landed).

## Rule that cost the most to learn

A guard must fail on the thing it names, and a port needs a caller that is not
a test. When a merge is not converging, reset to green and rebase the lane;
never extend a repair.
