# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-06 ~22:20 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states). Lanes on deepseek-v4.1-flash (owner weekend ruling).
Landed today (13): musicshop-4b, channel-3b, itemshop-4b/5b,
playing-spec-4, room-2b/3b/4b, audio-cue-statics, myroom-2b, waiting-6b,
npc-voice-bank, pool-singles-sweep, dead-basis-audit, myroom-giftview,
rig-stopped-state, rig-b54-second (+0xb54 = 0 read; OPEN-6 closed).
#301 CLOSED (all 10 stories). Infra: mutation runs MUST verify ran>=1.
Landed: itemshop-setitem-ex (EX3/EX4 LIVE — mode-0 arm is a full no-op,
whole-face silence guard), rig-b54-second (+0xb54=0; #301 CLOSED).
Running: itemshop-boy-walk, itemshop-shoppingbag, web-contract-750,
waiting-none-recheck.

## Where the loop is
Interaction pool (#916): 438 ids = 186 LIVE / 198 SEAM / 54 NONE.
Channel + Music Shop pools done (DEAD rows only).
Specs: all CLOSED except #293 (10 rows, ALL capture-gated),
#750 (4), #297/#298 (evidence steps). 50 issues open.
#301 CLOSED this wave (all 10 stories; +0xb54 = 0 read, writer refuted).

## Next tick
- Verify+land: all four running lanes. After: #750 row 20 (Jamcard
  statics, pin 0x4f4bd0), MyRoom remaining NONE (4 non-GiftView).
- Recompute totals after final rebase (python replace, never sed).
