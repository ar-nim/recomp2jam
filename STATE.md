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
Tracker: every merge traces to a closed ticket (47 retro rewritten as
real tickets); forward queue #1219-#1243 mostly closed.
OWNER BUG BATCH 1 landed+closed: #1281 note colors (skin dropped on
rebuild), #1282 hidden web host painted everywhere, #1283 options keys
(session never forwarded capture; frame stacking; shared table).
Batch verify PASS after batch 1.

## Next tick
- Batch-4: B2 blank-on-hover — owner clarified "BLANK at rest, text on
  hover": exe shape is rest = SHEET ink + hover mounts frame 0 full
  colour, so our rest likely drops the sheet body for those controls —
  dispatch a lane with that exact direction. B3 caption fixed (rest
  OPEN: highway geometry, HUD). B4 thumb wired + guarded (crawl is
  exe-exact; empty-grid OPEN, live-drag repro). B1 OPEN: frame-state
  repaint RULED OUT (no-op fix reverted); next suspect = mode-selection
  images in options_key_labels.
- Gate quick green (rendered-compare + sentinel active). Main green.