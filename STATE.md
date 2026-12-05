# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-07 ~08:45 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states), pushed at 8d4a7660. Lanes on deepseek-v4.1-flash.
Landed today (25, see PROGRESS.md): latest wave = unknown-handlers-3,
shoppingbag-mount, dialog-ok-cancel, room-scrollrange (each verified:
t.sh guards, one mutation re-run red, totals re-summed post-rebase).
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
- Verify+land: web-750-row9, rig-stopped-state-2 (rig lane, findings
  in ~/scratch/rig-stopped-state-2/), census-consistency (docs-only).
- Only 4 non-DEAD NONE rows remain, all evidence-gated (MUSICINFO_CANCEL,
  MYBAND, SETITEM_EX1/EX2) — the rig lane answers 3 of them.
- slot5-rig-ports4 stays claimed (rig). Recompute totals post-rebase.
