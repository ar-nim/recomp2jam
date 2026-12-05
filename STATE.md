# STATE — recomp2jam parity loop (read this first)

## RESUMED (2026-12-06 ~23:05 UTC)
Owner: continue toward exe parity. Playtest bug list announced but not
received — triage first when it comes. Main green, gate quick PASS
(9 states). Lanes on deepseek-v4.1-flash (owner weekend ruling).
Landed today (13): musicshop-4b, channel-3b, itemshop-4b/5b,
playing-spec-4, room-2b/3b/4b, audio-cue-statics, myroom-2b, waiting-6b,
npc-voice-bank, pool-singles-sweep, dead-basis-audit, myroom-giftview,
rig-stopped-state, rig-b54-second (+0xb54 = 0 read; OPEN-6 closed).
#301 CLOSED (all 10 stories). Infra: mutation runs MUST verify ran>=1.
Landed: itemshop-setitem-ex, rig-b54-second (+0xb54=0; #301 CLOSED),
itemshop-boy-walk (BOY LIVE; press walk + byte +0x60; wave-3 mapping was
inverted). Landed: web-contract-750 (row 24: friend-list line exe-built + pinned,
gameUser_list URL is server-sent → #944; publisher word pinned).
Running: itemshop-shoppingbag (NO install-root in worktree —
prove data-gated guards RAN before landing), waiting-none-recheck.
NEVER chain push after land-lane — check LANDED. Issue comments: no
DAT_ tokens, no 8-hex ev prefixes (gate reads them as stale commits).

## Where the loop is
Interaction pool (#916): 438 ids = 187 LIVE / 198 SEAM / 53 NONE.
Channel + Music Shop pools done (DEAD rows only).
Specs: all CLOSED except #293 (10 rows, ALL capture-gated),
#750 (4), #297/#298 (evidence steps). 50 issues open.
#301 CLOSED this wave (all 10 stories; +0xb54 = 0 read, writer refuted).

## Next tick
- Verify+land: shoppingbag (data proof first), waiting-none-recheck.
- Free slots: 2 — #750 row 20 (Jamcard statics, pin 0x4f4bd0);
  MyRoom 4 non-GiftView NONE.
- Recompute totals after final rebase (python replace, never sed).
