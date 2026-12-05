# STATE — recomp2jam parity loop (read this first)

## PAUSED FOR OWNER PLAYTEST (2026-12-06 ~09:45 UTC)
Loop is paused; resume when the owner says. Main is green: gate quick
PASS (9 states), pushed, zero lane worktrees left (disk 95% -> 58%).

## Where the loop is
Interaction pool (#916): 438 ids = 148 LIVE / 196 SEAM / 94 NONE.
Spec trackers: all CLOSED except #293 (11 rows: 10 capture-gated + row 79
IME mode — statics-tickable), #301 (1), #750 (4), #297/#298 (evidence
steps). 51 issues open.

## This wave (56)
- Landed channel-2, playing-spec-3 (10 rows ticked), musicshop-3,
  waiting-5. Totals 148/196/94.
- land-lane.sh bug fixed (30fe7179): bin-only `cargo test --lib --bins`
  error aborted the script silently after merge — no push, no worktree
  cleanup since ~2026-12-02. 269 stale worktrees removed.
- Regression caught by the repaired script + fixed: room hover outline
  was gated on the title-cell cursor (ba8b97d7).
- Screening TSV rows for graduated ids must be dropped when the census
  flips them HANDLED (gen-control-screening.py enforces).

## Next tick (after the pause)
- Dispatch: itemshop-4 (26 NONE), channel-3 (12 NONE), musicshop-4
  (12 NONE), myroom-2 (11 NONE), room-2 (20 NONE), #293 row 79.
- OPEN follow-ups: BOY shared-rect question, random-mask ALL latch,
  #293 row 18 verdict-byte writer, `settle_payment` pump, #605
  invalid-pick frame, lanking re-capture, Waiting EXTEND8 + 2
  skill-select arms (animation-helper semantics unpinned).
