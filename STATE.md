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

Nothing out. Every measurable axis is at zero. #1156, #1201, and the eight music-select and three itemshop-cart task stories closed; #962, #924, #926, #1056 closed (the
Playing matched pair is recorded as a recipe, not a capture, per static-first). The remaining work is the 3
RigKit stories blocked on the owner's #242 answer (backlog row 5), then the
runtime OPEN leftovers recorded in rig-final-statics.md.

## Rule that cost the most to learn

A guard must fail on the thing it names, and a port needs a caller that is not
a test. When a merge is not converging, reset to green and rebase the lane;
never extend a repair.
