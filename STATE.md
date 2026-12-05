# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-06 ~10:15 UTC)
Owner: continue toward exe parity. Owner mentioned playtest bugs but the
list did not arrive — triage it first when it comes. Main green, gate
quick PASS (9 states). Lanes on deepseek-v4.1-flash (owner weekend
ruling). Landed: musicshop-4b, channel-3b, itemshop-4b, playing-spec-4
(#293 row 79 ticked), room-2b, itemshop-5b (docs-only, blockers
1-field wide), audio-cue-statics (OPEN-2/3/7/9r/11 resolved, 2 cues
wired). Running: myroom-2b, room-3b, waiting-6b. One slot free:
next = NPC voice-bank wiring or the +0xb54 writer pin.

## Where the loop is
Interaction pool (#916): 438 ids = 168 LIVE / 195 SEAM / 75 NONE.
Channel + Music Shop pools done (DEAD rows only).
Specs: all CLOSED except #293 (10 rows, ALL capture-gated now),
#301 (1 — 2 items left: +0xb54 writer, NPC bank wiring), #750 (4),
#297/#298 (evidence steps). 51 issues open.

## This wave (58)
- musicshop-4b + channel-3b landed; both pools now DEAD-only.
- land-lane.sh fix (30fe7179) + outline regression fix (ba8b97d7) from
  wave 56 hold; landings now self-clean worktrees end-to-end.

## Next tick (after the pause)
- Dispatch: itemshop-4 (26 NONE), channel-3 (12 NONE), musicshop-4
  (12 NONE), myroom-2 (11 NONE), room-2 (20 NONE), #293 row 79.
- OPEN follow-ups: BOY shared-rect question, random-mask ALL latch,
  #293 row 18 verdict-byte writer, `settle_payment` pump, #605
  invalid-pick frame, lanking re-capture, Waiting EXTEND8 + 2
  skill-select arms (animation-helper semantics unpinned).
