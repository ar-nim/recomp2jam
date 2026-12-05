# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-06 ~10:15 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states). Lanes on deepseek-v4.1-flash (owner weekend ruling).
Landed today: musicshop-4b, channel-3b, itemshop-4b, playing-spec-4
(#293 row 79 ticked), room-2b, itemshop-5b (docs-only), audio-cue-statics
(OPEN-2/3/7/9r/11 resolved, 2 cues wired), room-3b (whisper picker +
chat scroll, SCROLLUP/DOWN DEAD->LIVE).
Running: myroom-2b (deadlocked test killed, resumed), waiting-6b,
npc-voice-bank. Senior: +0xb54 writer hypothesis recorded (Huffman
top-stack underflow at 288 merges, FUN_005c2b80).

## Where the loop is
Interaction pool (#916): 438 ids = 171 LIVE / 195 SEAM / 72 NONE.
Channel + Music Shop pools done (DEAD rows only).
Specs: all CLOSED except #293 (10 rows, ALL capture-gated),
#301 (1 — 2 items left: +0xb54 writer, NPC bank wiring), #750 (4),
#297/#298 (evidence steps). 51 issues open.

## Next tick
- Verify+land: myroom-2b, waiting-6b, npc-voice-bank.
- Free slot: +0xb54 asm-level check + stopped-state read (hypothesis
  in docs/audio-cue-inventory.md OPEN-6).
- OPEN follow-ups: BOY press-point walk, +0x70 mode-word writer,
  random-mask ALL latch, #293 row 18 byte, `settle_payment` pump,
  #605 invalid-pick frame, lanking re-capture.
