# STATE — recomp2jam parity loop (read this first)

## Where the loop is
Static-first port of O2Jam 7.55 into Rust. Main is green (pushed), gate
`PASS: 9 state(s)`, orphans 0. 51 issues open. Spec trackers: all CLOSED
except #293 (18 rows), #301 (1), #750 (4), #297/#298 (evidence steps).
Interaction pool (#916): 438 ids = 125 LIVE / 196 SEAM / 117 NONE.
Spec closes this wave: #294 (Result), #315 (Messenger), #290 (Room).
Close-gate note: chain tokens must grep-resolve to symbols under crates/.

## Landed (recent)
- two-member-statics: CLOSED #672/#673/#686; 4 tickets commented CAPTURE-GATED.
- Five live-guard lanes landed (waiting, music-select, myroom, room,
  musicshop): 15 tier-3 guards + seat-zero fix; 101 LIVE of 438 ids.
- Lessons: land-lane does not push — push manually; check totals + duplicate
  rows after conflict resolution; every guard doc comment needs its ev cite.

## Running lanes (subagent names)
- channel-2, musicshop-3, itemshop-3, waiting-4: pool waves running.

## Next tick
Land the four running lanes; totals + fmt check at every landing.
NEXT DISPATCH when a slot frees: playing-spec-3 lane — #293 rows 57+70-78
(room-row cells, captions, edit-control arms; pins already in the issue
body, verify clauses want only a Tier 0 guard; Tier 3 leg stays OPEN by
the row's own text). Port missing arms, guard, tick.
OPEN follow-ups: random-mask ALL latch, #293 row 18 verdict-byte writer,
`settle_payment` pump, #605 invalid-pick frame, lanking re-capture.
