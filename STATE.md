# STATE — recomp2jam parity loop (read this first)

## Where the loop is
Static-first port of O2Jam 7.55 into Rust. Main is green (pushed), gate
`PASS: 9 state(s)`, orphans 0. 51 issues open. Spec trackers: all CLOSED
except #293 (18 rows), #301 (1), #750 (4), #297/#298 (evidence steps).
Interaction pool (#916): 438 ids = 117 LIVE / 197 SEAM / 124 NONE.
Spec closes this wave: #294 (Result), #315 (Messenger), #290 (Room).
Close-gate note: chain tokens must grep-resolve to symbols under crates/.

## Landed (recent)
- two-member-statics: CLOSED #672/#673/#686; 4 tickets commented CAPTURE-GATED.
- Five live-guard lanes landed (waiting, music-select, myroom, room,
  musicshop): 15 tier-3 guards + seat-zero fix; 101 LIVE of 438 ids.
- Lessons: land-lane does not push — push manually; check totals + duplicate
  rows after conflict resolution; every guard doc comment needs its ev cite.

## Running lanes (subagent names)
- room-live-guards: top non-DEAD Room NONE ids (24-pool), tier-3 from boot.
- myroom-live-guards: top 3 MyRoom NONE ids (14-pool), tier-3 from boot.
- musicshop-live-guards: top 3-4 Music Shop live-gap NONE ids (23-pool).
- itemshop-live-guards: top 3-4 Item Shop live-gap NONE ids (24-pool).
- itemshop-2, channel-2, musicshop-3, waiting-3: pool waves running.

## Next tick
Land the four running lanes; totals + fmt check at every landing.
OPEN follow-ups: random-mask ALL latch, #293 row 18 verdict-byte writer,
`settle_payment` pump, #605 invalid-pick frame, lanking re-capture.
