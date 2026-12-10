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
- GAMEPLAY PROGRAM #1320 filed (owner directive: the main loop has
  non-parity behaviors screenshots cannot show). First-audit find: the
  note scroll is a FIXED 2000 ms lookahead regardless of speed code —
  the exe scrolls by speed (X1-X5). Lanes LIVE (max thinking):
  scroll-speed (the speed->travel-time table + note-y formula statics
  -> port), judge-audit (strike/judge chain audit a-f: window edges,
  empty press, key-up, order, pass-miss timing, combo break),
  audio-cues2 (strike/LN/BGM gain/teardown/Miss sounds; cue-index
  guards; null sink).
- Visual wave 5 still LIVE: waiting-1_0, cells-3_0, shadow-ink.
- Parity 97.80% on the rendered grid; gameplay parity is a separate
  axis measured by statics verdicts + deterministic drivers.