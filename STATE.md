# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-11)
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
- Parity 98.248% (mean diff 1.752%), gate green, all pushed at the state commit. Landed 2026-12-11: CCNumberCtrl right-aligned strip numbers (0b7e0401), guest skill-cover gate inversion (f08d1cd7), planet discs/promo arrows rest on frame 0 (e5801c1f); baselines ratcheted (77aec5a6, fdfb1496).
- Owner ruling 2026-12-11 on text: exe parity FIRST on how the font is placed and rendered, then derive the tolerance offset between the builds; black backgrounds where the exe has art are not parity; never lower the bar. Glyph raster is 69% of the remaining diff (62/82 cells); ceiling without it ~98.79%.
- Fact: the references were drawn by Wine's GDI; `fc-match Gulim` = Noto Sans CJK KR, the SAME face our text crate loads. The glyph gap is the rasterizer (ab_glyph unhinted vs FreeType hinted), not the font.
- Lanes LIVE (muse-ember-1.1-free, max): number-banks (tally = ComboScroe.ojs +4, own combo = P2P_MaxComboScroe.ojs +0x24; #1324), data-root (live client bakes the build-time path -> black fallbacks; exe-parity discovery + loud warning), text-raster research (FreeType recipe that reproduces the reference glyphs).
- Delegation model (owner 2026-12-11): the main agent only thinks, writes exact briefs, reviews, tests at the gate, lands; implementers never run cargo test/clippy (one cargo check at the end).
- Queue: #1323 walk-instant scenario, rest-dim alpha mechanism (every exe button at rest; Leg-113 next read), #1313 items 4-5, #1308, #1309, rig trio (#1303/#1305/#1308), statics tail.
