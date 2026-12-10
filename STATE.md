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
- OWNER BUGS filed + diagnosed: #1315 (notes outside highway — our
  NATIVE_LANE_RECTS x came from the Keyeffect sprite anchors, not the
  exe lane table at 0x680038: group0 3,33,63,124,115,143,165; lanes
  2/3 off by 8/41px left; evidence ev_fed9631b…) and #1316 (crash:
  room->play->finish->waiting->tutorial). Both fix-from-exe, not
  symptoms. Lanes LIVE: lane-geom-g (#1315 port), crash-repro-c
  (#1316 repro+seam), audit-fixes-a (#1313/14), ms-remainders-m
  (#1312).
- Statics note: widths for the lane table still need the FUN_0056eca0
  arm read (named in the lane brief).