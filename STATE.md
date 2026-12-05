# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-06 ~10:15 UTC)
Owner: continue toward exe parity. Owner mentioned playtest bugs but the
list did not arrive — triage it first when it comes. Main green, gate
quick PASS (9 states). Lanes on deepseek-v4.1-flash (owner weekend
ruling). Landed: musicshop-4b, channel-3b. Running: itemshop-4b,
room-2b, myroom-2b, playing-spec-4.

## Where the loop is
Interaction pool (#916): 438 ids = 160 LIVE / 196 SEAM / 82 NONE.
Channel + Music Shop pools done (DEAD rows only).
Specs: all CLOSED except #293 (10 capture-gated + row 79 tickable), #301
(1), #750 (4), #297/#298 (evidence steps). 51 issues open.

## This wave (56)
- Landed channel-2, playing-spec-3 (10 rows ticked), musicshop-3,
  waiting-5. Totals 148/196/94.
- land-lane.sh bug fixed (30fe7179): bin-only `cargo test --lib --bins`
  error aborted the script silently after merge — no push, no worktree
  cleanup since ~2026-12-02. 269 stale worktrees removed.
- Regression caught by the repaired script + fixed: room hover outline
  was gated on the title-cell cursor (ba8b97d7).

## Next tick (after the pause)
- Dispatch: itemshop-4 (26 NONE), channel-3 (12 NONE), musicshop-4
  (12 NONE), myroom-2 (11 NONE), room-2 (20 NONE), #293 row 79.
- OPEN follow-ups: BOY shared-rect question, random-mask ALL latch,
  #293 row 18 verdict-byte writer, `settle_payment` pump, #605
  invalid-pick frame, lanking re-capture, Waiting EXTEND8 + 2
  skill-select arms (animation-helper semantics unpinned).
