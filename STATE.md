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
Landed: myroom-giftview (all 4 GiftView chrome LIVE, 184/198/56),
rig-stopped-state (+0x70=0 read with data; +0xb54 precise negative —
CStateNormalPlaying is not the reader's object, next hop named).
Running: itemshop-boy-walk, itemshop-shoppingbag.
Free slots: 2 — SETITEM_EX default-arm port (+0x70=0 read landed);
+0xb54 second rig attempt (REA hop to game object + stop near 4012).

## Where the loop is
Interaction pool (#916): 438 ids = 184 LIVE / 198 SEAM / 56 NONE.
Channel + Music Shop pools done (DEAD rows only).
Specs: all CLOSED except #293 (10 rows, ALL capture-gated),
#301 (1 — last item: +0xb54 stopped-state read), #750 (4),
#297/#298 (evidence steps). 51 issues open.

## Next tick
- Verify+land: myroom-giftview, rig-stopped-state-reads,
  itemshop-boy-walk, itemshop-shoppingbag.
- Then: waiting 5 NONE re-check; SETITEM_EX x4 once +0x70 read lands.
- Recompute totals after final rebase (python replace, never sed).
- OPEN follow-ups: random-mask ALL latch, #293 row 18 byte,
  `settle_payment` pump, #605 invalid-pick frame, lanking re-capture.
