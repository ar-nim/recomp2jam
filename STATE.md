# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-06 ~18:20 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states). Lanes on deepseek-v4.1-flash (owner weekend ruling).
Landed today: musicshop-4b, channel-3b, itemshop-4b/5b, playing-spec-4
(row 79), room-2b/3b, audio-cue-statics, myroom-2b, waiting-6b.
Infra: guard-evidence scans inert names, comment block ABOVE fn only.
Landed npc-voice-bank (5338db36): ONE 0x34-slot bank, O2PlanetNPC at
base 0x28, greeting cycle 4-5-6-4 wired + 4 guards; #301 comment posted.
Landed also: pool-singles-sweep (3 SEAM flips, 2 sharpened blockers,
a DEAD-basis contradiction recorded).
Running: myroom-giftview, room-4b (deadlock cleared, resumed).
#301 last item: +0xb54 stopped-state read (writer asm-confirmed).

## Where the loop is
Interaction pool (#916): 438 ids = 177 LIVE / 198 SEAM / 63 NONE.
Channel + Music Shop pools done (DEAD rows only).
Specs: all CLOSED except #293 (10 rows, ALL capture-gated),
#301 (1 — 2 items left: +0xb54 writer, NPC bank wiring), #750 (4),
#297/#298 (evidence steps). 51 issues open.

## Next tick
- Verify+land: myroom-giftview, room-4b, dead-basis-audit (DEAD rows
  citing the refuted 0x148a134 gate), rig-stopped-state-reads (+0xb54
  in Playing, itemshop +0x70 — findings to ~/scratch/rig-stopped-state/).
- Recompute totals after final rebase (python replace, never sed).
- OPEN follow-ups: BOY press-point walk, +0x70 mode-word writer,
  random-mask ALL latch, #293 row 18 byte, `settle_payment` pump,
  #605 invalid-pick frame, lanking re-capture.
- 3 shots failures are pre-existing no-data (red at origin/main too).
