# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-07 ~11:05 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states), pushed at 8d4a7660. Lanes on deepseek-v4.1-flash.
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
- Verify+land wave 85 (census close-time re-read, deepseek): census-reread-a
  (Music Shop 21 + Waiting 19), census-reread-b (Item Shop 18 + CH_INFO 12
  + SELECTMUSIC 12 + 0x1420004A/4B which-side-lags), census-reread-c
  (MyRoom 6 + Room 3 + CREATE 3 + check-census-consistency.py tool).
- web-750-row9 LANDED 28bc5217; #750 note POSTED (strip truncated ev_
  hex from notes — the gate reads them as git hashes).
- land-lane.sh: pass full lane/<name> ref. slot5-rig stays claimed.
