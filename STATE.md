# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-06 ~23:35 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states). Lanes on deepseek-v4.1-flash (owner weekend ruling).
Landed today (16): itemshop-4b/5b, room-2b/3b/4b, myroom-2b, waiting-6b,
npc-voice-bank, pool-singles-sweep, dead-basis-audit, myroom-giftview,
rig-stopped-state, rig-b54-second, itemshop-setitem-ex, itemshop-boy-walk,
web-contract-750 (#750 row 24: friend-list line exe-built + pinned;
gameUser_list URL is server-sent → #944; publisher word pinned).
#301 CLOSED (all 10 stories).
Infra: mutation runs MUST verify ran>=1 (wrong path = zero tests); never
chain push after land-lane; issue comments carry no DAT_ tokens and no
8-hex ev prefixes (gate reads them as stale commits).
Running: itemshop-shoppingbag (NO install-root in its worktree — demand
proof its data-gated guards RAN, not SKIP, before landing),
waiting-none-recheck.

## Where the loop is
Interaction pool (#916): 438 ids = 187 LIVE / 198 SEAM / 53 NONE.
Channel + Music Shop pools done (DEAD rows only).
Specs: all CLOSED except #293 (10 rows, ALL capture-gated),
#750 (3 after row 24), #297/#298 (evidence steps). 50 issues open.

## Next tick
- Verify+land: shoppingbag (data proof first), waiting-none-recheck.
- Free slots: 2 — #750 row 20 (Jamcard statics, pin 0x4f4bd0);
  MyRoom 4 non-GiftView NONE.
- Recompute totals after final rebase (python replace, never sed).
