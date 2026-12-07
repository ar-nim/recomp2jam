# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-09 ~02:30 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states), pushed at 8d4a7660. Lanes on opencode-go/hy4-flash (weekend deepseek ruling over, owner 2026-12-08).
Landed today (26, see PROGRESS.md): latest = census-consistency 9cd9c91a
(census/screening sweep; Room arrow slot/word swap fixed). Earlier:
unknown-handlers-3, shoppingbag-mount, dialog-ok-cancel, room-scrollrange.
#301 CLOSED. #750 note posted (merge 8ebae6d7).
Infra: mutations MUST verify ran>=1; never chain push after land-lane;
issue comments: no DAT_ tokens, no 8-hex ev prefixes.
Method: read jump tables, not just literals; class-virtual arms are
invisible to scene-dispatcher searches. land-lane flaked twice (binary
dies early, partial suite) — full re-run green; gate then push manually.

## Where the loop is
Interaction pool (#916): 438 ids = 202 LIVE / 201 SEAM / 35 NONE
(~33 of 35 NONE are DEAD-verified; true gaps ~2: MUSICINFO_CANCEL —
friend store absent; MyRoom 0x1520002F basis now VERIFIED DEAD).
Waiting pool DONE (0 NONE).
Specs: all CLOSED except #293 (capture-gated), #750 (3), #297/#298. 50 open.

## Next tick
- OWNER BUG BATCH 2 (Playing): fresh-eyes review the SPECS first
  (re-read cited VAs via REA myself), then guards+mutations, land:
  #1287 layout, #1288 judgement z-order, #1289 LN combo, plus the
  playing-paint-census spec lane (review reference). hy4-flash now.
- Batch 1 all landed+closed (#1281/#1282/#1283). Rig queue
  #1284/#1285/#1223; frontier #1229, #1286. Gate THEN gh issue close.
- BACKFILL + REWRITE DONE: 47 retro tickets rewritten as real tickets,
  retitled, closed. --close only posts — `gh issue close` is separate.
