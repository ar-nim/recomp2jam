# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-07 ~13:20 UTC)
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
- Verify+land wave 86 (deepseek): room-create-song-gate (port the
  FUN_0048fd20 no-song notice gate), create-sheet-3000 (word==8 arm),
  musicshop-pin-sharpen (EXIT 5007 pin, census 73/74, MS_NEW wording).
- Wave 85 LANDED (bb10ed6f, 986136f0, 911623a0): census OPEN-but-LIVE
  debt 0; check-census-consistency.py in gate quick+full; screening
  DEAD 112 / PORTED 88 (0x1420004A/4B flipped). slot5-rig stays.
