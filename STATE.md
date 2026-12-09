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
- LANDED: the Playing control machine (owner ruling: no per-cell
  number chasing — diffs are structural patterns). playing_controls.rs
  carries the exe's control state words as DATA (visible_at_rest,
  fill arms, blit path); the painter's six per-sprite special cases
  deleted; pixel-identical refactor, 3127 tests green.
- Remaining playing cells are now TABLE questions: 0_2 (15.1), 2_1
  (14.3), 3_2 (20.8) — diagnose which control's state word or art is
  wrong, decompile the exe arm, add/fix the table row. Never a new
  painter branch.
- Queue: 0_2/2_1/3_2 mechanism diagnoses, #1303 BP fill arm, #1305
  channel host, #1308 arming events (rig), two-client captures.