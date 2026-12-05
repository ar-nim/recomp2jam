# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-06 ~20:00 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states). Lanes on deepseek-v4.1-flash (owner weekend ruling).
Landed today: musicshop-4b, channel-3b, itemshop-4b/5b, playing-spec-4
(row 79), room-2b/3b/4b, audio-cue-statics, myroom-2b, waiting-6b,
npc-voice-bank, pool-singles-sweep, dead-basis-audit (the 0x148a134
basis was a digit typo — VA 0x48a134 gate confirmed, no verdict moved).
Infra: guard-evidence scans inert names, comment block ABOVE fn only.
Running: myroom-giftview (5018 + 4 chrome ids), rig-stopped-state-reads
(+0xb54 = #301 last item; itemshop +0x70), itemshop-boy-walk (press-point
walk + entry +0x18 writer), itemshop-shoppingbag (slot-8 add opcode +
Itemdata +0xd derivation).

## Where the loop is
Interaction pool (#916): 438 ids = 180 LIVE / 198 SEAM / 60 NONE.
Channel + Music Shop pools done (DEAD rows only).
Specs: all CLOSED except #293 (10 rows, ALL capture-gated),
#301 (1 — last item: +0xb54 stopped-state read), #750 (4),
#297/#298 (evidence steps). 51 issues open.

## Next tick
- Verify+land: myroom-giftview, rig-stopped-state-reads,
  itemshop-boy-walk, itemshop-shoppingbag.
- Then: waiting 5 NONE re-check; SETITEM_EX x4 once +0x70 read lands.
- Recompute totals after final rebase (python replace, never sed).
- OPEN follow-ups: BOY press-point walk, +0x70 mode-word writer,
  random-mask ALL latch, #293 row 18 byte, `settle_payment` pump,
  #605 invalid-pick frame, lanking re-capture.
