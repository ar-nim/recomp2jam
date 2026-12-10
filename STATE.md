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
- #1319 RESOLVED as reference-drift: the refresh capture proved the
  reference accurate (SSIM 0.999922); the 0.9846 gap is our shots
  fixture's scenario (Lujia/AdminWelcome/Jam vs JrTester/Korean/WINEJOIN).
  Lane LIVE: msel-fixture state-matches the fixture to the v3 scenario;
  on its report: swap nothing, re-measure, KNOWN_FAIL at the true value
  only if the e8d01 Korean-text residual keeps it under 0.99 (ADR-0017
  r5), then push the batch green.
- Queue after: #1309 applier statics, band-arc writer, endgame captures,
  the 266-row statics tail.