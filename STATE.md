# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-07 ~08:10 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states), pushed at 8d4a7660. Lanes on deepseek-v4.1-flash.
Landed today (25, see PROGRESS.md): latest wave = unknown-handlers-3,
shoppingbag-mount, dialog-ok-cancel, room-scrollrange (all four
verified: guards via t.sh, one mutation each re-run red, totals
recomputed by row-summation after each rebase).
#301 CLOSED. #750 note posted (merge 8ebae6d7).
Infra: mutation runs MUST verify ran>=1; never chain push after land-lane;
issue comments: no DAT_ tokens, no 8-hex ev prefixes (merge cites OK).
Method: dword search cannot refute dispatched controls — read jump
tables; class-virtual arms are invisible to scene-dispatcher searches.
land-lane flaked twice (test binary dies early, partial suite) — full
recomp2jam re-run green both times; gate then push manually.

## Where the loop is
Interaction pool (#916): 438 ids = 200 LIVE / 201 SEAM / 37 NONE
(~30 of 37 NONE are DEAD-verified; true gaps ~7: MUSICINFO_CANCEL,
MYBAND — mounts pinned, no live emitter; Item Shop DEAD-row blockers;
Music Select DSMUSIC family). Waiting pool DONE (0 NONE).
Specs: all CLOSED except #293 (10 rows, ALL capture-gated),
#750 (3 rows), #297/#298 (evidence steps). 50 issues open.

## Next tick
- No lanes running — dispatch next wave (max 4): Music Select DSMUSIC
  family; Item Shop remaining DEAD-row blockers; #750 row 9 if static.
- slot5-rig-ports4 stays claimed (rig). Other slots free.
- Recompute totals after final rebase (python replace, never sed).
