# STATE — recomp2jam parity loop (read this first)

## Where the loop is
Static-first port of O2Jam 7.55 into Rust. Main is green at 06d3d2dd+
(pushed), gate `PASS: 9 state(s)`, orphans 0. 54 issues open. Spec census
done: #293: 18 rows left, #294: 3, #301: 1, #750: 4; #297/#298 open on
named evidence steps.
Interaction pool (#916): 438 ids = 78 LIVE / 205 SEAM / 155 NONE; Waiting
pool +3 LIVE this wave (seat-zero fix included), Music Select 12 LIVE (landed).

## Landed (recent)
- two-member-statics: CLOSED #672/#673/#686; #623/#655/#657/#659 commented
  CAPTURE-GATED with two-client next steps.
- waiting-live-guards: 3 tier-1 guards + seat-zero fix.
- music-select-live-guards: 3 tier-3 from-boot guards, 0 -> 12 LIVE. #916 x2.
- playing-spec-2: #293 rows 20/21/22 statics + ports (4015 value word, jam
  level-rise gate, hold masks). No ticks; 18 boxes stay open. #293 annotated.
- Lessons: live-chain declaration required when a caller exists; kill a
  stuck test binary (%CPU check) — it deadlocks its own lane.

## Running lanes (subagent names)
- room-live-guards: top non-DEAD Room NONE ids (24-pool), tier-3 from boot.
- myroom-live-guards: top 3 MyRoom NONE ids (14-pool), tier-3 from boot.
- musicshop-live-guards: top 3-4 Music Shop live-gap NONE ids (23-pool).

## Next tick
Land the two running lanes; verify guards + one mutation each. Then the
Room (15 NONE) and Result NONE pools from the interaction inventory, and
#293's remaining rows. OPEN follow-ups: random-mask ALL latch read
(`0x2720004e` in the sort handler), #293 row 18 verdict-byte writer,
`settle_payment` pump fix, #605 invalid-pick frame, lanking re-capture.
