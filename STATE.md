# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-06 ~21:00 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states). Lanes on deepseek-v4.1-flash (owner weekend ruling).
Landed today: musicshop-4b, channel-3b, itemshop-4b/5b, playing-spec-4,
room-2b/3b/4b, audio-cue-statics, myroom-2b, waiting-6b, npc-voice-bank,
pool-singles-sweep, dead-basis-audit, myroom-giftview, rig-stopped-state
(+0x70=0 read; +0xb54 negative — CStateNormalPlaying is NOT the reader's
object, next hop: REA to the game object + stop near 4012).
Infra: guard-evidence scans inert names, comment block ABOVE fn only;
mutation runs MUST verify ran>=1 (a wrong module path matches zero
tests and exits 0).
Running: itemshop-boy-walk, itemshop-shoppingbag.

## Where the loop is
Interaction pool (#916): 438 ids = 184 LIVE / 198 SEAM / 56 NONE.
Channel + Music Shop pools done (DEAD rows only).
Specs: all CLOSED except #293 (10 rows, ALL capture-gated),
#301 (1 — last item: +0xb54 stopped-state read), #750 (4),
#297/#298 (evidence steps). 51 issues open.

## Next tick
- Verify+land: itemshop-boy-walk, itemshop-shoppingbag.
- Free slots: SETITEM_EX default-arm port (+0x70=0 read landed — the
  arm's cart/wear branches cannot fire at the entry face; pin the
  default); +0xb54 second rig attempt (REA hop to the game object —
  FUN_00571d60/FUN_0056ffa0 member — then stop within seconds of 4012,
  cross-check +0x4fc == +0x4f0).
- Then: waiting 5 NONE re-check.
- Recompute totals after final rebase (python replace, never sed).
