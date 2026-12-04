# STATE — read this first (#1169)

Parity campaign, O2Jam 7.55. Authority: `docs/parity/backlog.md` (numbers) and
this file (current focus). The long ledger `~/scratch/impl-2026-11-25/PROGRESS.md`
is append-only history.

## Where the loop is

Every axis is at zero except: 273 paint rows classified by reason, 18 rig
rescopes, and 3 RigKit stories waiting on the owner's answer to #242 (backlog
row 5). All 8 paired scenes pass the 0.99 bar. Main is green, gate
`PASS: 8 state(s)`, reachability orphans 0.

## In flight

- `rig-ports4`: the last 18 rescopes (31-48).
- `rig-ports4` alone; `paint-p` landed (P is 0, every id classified).

## Rule that cost the most to learn

A guard must fail on the thing it names, and a port needs a caller that is not
a test. When a merge is not converging, reset to green and rebase the lane;
never extend a repair.
