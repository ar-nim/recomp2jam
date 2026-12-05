# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-07 ~06:25 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states), pushed at 8ebae6d7. Lanes on deepseek-v4.1-flash.
Landed today (21, see PROGRESS.md): latest waiting-scrollbar-map.
#301 CLOSED. #750 note posted.
Infra: mutation runs MUST verify ran>=1; never chain push after land-lane;
issue comments: no DAT_ tokens, no 8-hex ev prefixes (merge cites OK).
Method correction: dword search cannot refute dispatched controls —
read dispatcher jump tables before DEAD verdicts.

## Where the loop is
Interaction pool (#916): 438 ids = 191 LIVE / 200 SEAM / 47 NONE
(36 of 47 NONE are DEAD-verified; true gaps 11). Waiting pool DONE (0 NONE).
Specs: all CLOSED except #293 (10 rows, ALL capture-gated),
#750 (3 after row 24), #297/#298 (evidence steps). 50 issues open.

## Next tick
- Verify+land: shoppingbag-mount (killed a deadlocked test binary —
  futex wait, 0 progress; lane will re-run), dialog-ok-cancel (10
  commits, testing), unknown-handlers-3 (6 commits, accept-lane),
  room-scrollrange (fresh).
- land-lane flaked once (partial 11+1 suite, binary died early); full
  recomp2jam re-run green 976/0; gate green; pushed bc4538ff.
- slot1's .claimed marker stale (integrator's) — reap on next setup.
- Recompute totals after final rebase (python replace, never sed).
