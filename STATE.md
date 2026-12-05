# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-06 ~23:35 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states). Lanes on deepseek-v4.1-flash (owner weekend ruling).
Landed today (16): itemshop-4b/5b, room-2b/3b/4b, myroom-2b, waiting-6b,
npc-voice-bank, pool-singles-sweep, dead-basis-audit, myroom-giftview,
rig-stopped-state, rig-b54-second, itemshop-setitem-ex, itemshop-boy-walk,
web-contract-750 (#750 row 24), itemshop-shoppingbag (slot-8 add is a
LOCAL cart record; +0xd = purchase class, paired with price words on all
1541 shipped rows; x3 stay NONE pending the sheet mount).
#301 CLOSED (all 10 stories).
Infra: mutation runs MUST verify ran>=1 (wrong path = zero tests); never
chain push after land-lane; issue comments carry no DAT_ tokens and no
8-hex ev prefixes (gate reads them as stale commits).
Landed: waiting-none-recheck (Waiting NONE 5→2; SCROLLUP/DOWN LIVE via
the class pump; state self-row SEAM). Totals 189/199/50.
Running: jamcard-750-row20, myroom-none-sweep.
Free slots: 2 — SHOPPINGBAG modal sheet mount (x3's last blocker);
Waiting SCROLLBAR/SCROLLRANGE pixel→row mapping.

## Where the loop is
Interaction pool (#916): 438 ids = 189 LIVE / 199 SEAM / 50 NONE.
Channel + Music Shop pools done (DEAD rows only).
Specs: all CLOSED except #293 (10 rows, ALL capture-gated),
#750 (3 after row 24), #297/#298 (evidence steps). 50 issues open.

## Next tick
- Verify+land: waiting-none-recheck, jamcard-750-row20, myroom-none-sweep.
- Free slot: 1 — SHOPPINGBAG modal sheet mount (the x3's last blocker).
- slot1's .claimed marker is stale (integrator's) — reap on next setup.
- Recompute totals after final rebase (python replace, never sed).
