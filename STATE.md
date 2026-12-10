# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-09 ~02:45 UTC)
Owner: continue toward exe parity; playtest bug batches take priority.
Main green, gate quick PASS (9 states). Lanes: opencode-go/hy4-flash,
thinking high (weekend deepseek ruling over, owner 2026-12-08).
Infra: mutations verify ran>=1 (assertion red, not compile error);
gate the close comment FIRST, then `gh issue close`; comments: no DAT_,
no 8-hex, no 7+ digit decimals; totals by row-summation post-rebase;
lanes work in worktrees only and must REPORT.

## Where the loop is
Interaction pool (#916): 438 ids = 206 LIVE / 198 SEAM / 34 NONE.
Owner bug batches landed: #1281-#1295 family; strip gap landed.

## Next tick
- Parity baseline measured: rendered grid 120 cells, mean 5.66%
  (proxy ~94.3%), 28 cells at 0.0. Worst: options-key 81/80/48/48%
  (never worked — highest leverage), then playing 0_2 15.08, 2_1 13.04,
  waiting cells 8-23.
- Lanes LIVE: optkey-cells (the four worst cells) and arc-writer (the
  band-arc gradient writer statics; the color table search found
  nothing — computed at runtime).
- Queue: whichever reports second spawns the next wave (waiting cells,
  2_1 pose statics, #1309 applier, the 266-row tail).