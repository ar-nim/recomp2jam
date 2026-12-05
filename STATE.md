# STATE — recomp2jam parity loop (read this first)

## Where the loop is
Static-first port of O2Jam 7.55 into Rust. Main is green at 06d3d2dd+
(pushed), gate `PASS: 9 state(s)`, orphans 0. 54 issues open. Spec census
done: #293: 18 rows left, #294: 3, #301: 1, #750: 4; #297/#298 open on
named evidence steps.
Interaction pool (#916): 438 ids = 78 LIVE / 205 SEAM / 155 NONE; Waiting
pool +3 LIVE this wave (seat-zero fix included), Music Select 12 LIVE (landed).

## Landed (recent)
- two-member-statics: CLOSED #672/#673/#686; 4 tickets commented CAPTURE-GATED.
- Five live-guard lanes landed (waiting, music-select, myroom, room,
  musicshop): 15 tier-3 guards + seat-zero fix; 101 LIVE of 438 ids.
- playing-spec-2: #293 rows 20/21/22 statics + ports. #293 annotated.
- Lessons: live-chain declaration when a caller exists; kill stuck binaries;
  check inventory totals at landing; cargo fmt --check after main.rs merges.

## Running lanes (subagent names)
- room-live-guards: top non-DEAD Room NONE ids (24-pool), tier-3 from boot.
- myroom-live-guards: top 3 MyRoom NONE ids (14-pool), tier-3 from boot.
- musicshop-live-guards: top 3-4 Music Shop live-gap NONE ids (23-pool).
- itemshop-live-guards: top 3-4 Item Shop live-gap NONE ids (24-pool).
- channel-live-guards: top 3-4 Channel live-gap NONE ids (12-pool).
- waiting-live-guards-2: next 3-4 Waiting live-gap NONE ids (19-pool).
- musicshop-live-guards-2: next 3-4 Music Shop live-gap NONE ids (19-pool).

## Next tick
Land the four running lanes; totals + fmt check at every landing.
OPEN follow-ups: random-mask ALL latch, #293 row 18 verdict-byte writer,
`settle_payment` pump, #605 invalid-pick frame, lanking re-capture.
