# Playing lane note ink — the seven colours come from the skin art (#1281)

Owner bug: every falling note painted blue. Root cause and the exe's actual
colour source, pinned to 7.55.

Version pin: `OTwo.exe` 5,029,888 bytes, SHA-256 `83a04541…72c823b`.
VA = file offset + `0x400000`.

## Answer first

The note colour is **not** a hardcoded per-lane table in the exe, **not** an
OJN field, and **not** a value the renderer applies: it is the **skin art**.
Each lane owns its own note sprite, and the lane's image records carry the
ink. Lanes 1..7 are white, blue, white, yellow, white, blue, white.

## The exe's note draw path (own words)

- Draw dispatcher `FUN_0056e170` (VA `0x56e170`, file `0x16e170`), message 5:
  computes the lane row and calls the note-draw helper with `(record, lane,
  row)`. Message 6 (a long note) calls the body painter, then the same helper
  for both ends of the span.
  `ev_ae9ce22bef5f25f36f1418753b92eb3fef2f4a1dfae1822ae974f80204c5b92d`
- Note-draw helper `FUN_0056eca0` (VA `0x56eca0`, file `0x16eca0`): reads the
  lane's clipped rect, culls it against the item-visibility mode
  (`+300`: mode 1 keeps rows `<= 0xf0`, mode 2 keeps `>= 0xf0`, mode 3 keeps
  `0xcc..0x113`), shortens the rect at the judgement row (`0x1e0 - y < 7`),
  then blits the **lane's own sprite handle**
  `play + 0x40 + mode*0x38 + lane*8` (mode byte at `+0x17dc`) through
  `FUN_0056b730`. It passes no colour: the handle, the source rect, and two
  per-lane geometry words are the whole argument list.
  `ev_ae9ce22bef5f25f36f1418753b92eb3fef2f4a1dfae1822ae974f80204c5b92d`
- Long-note body painter `FUN_0056eea0` (VA `0x56eea0`, file `0x16eea0`)
  blits the same handle family with the body flag set, which selects the
  lane's second slot (`lane + 7`).
  `ev_020680772c0ad0faaa0ee2c4bc2871976b03c8b81d90bf7bbcb79b77276673fc`
- Blit `FUN_0056b730` (VA `0x56b730`, file `0x16b730`) only clamps the current
  animation frame on the sprite object and forwards to its draw method. The
  note path has no colour argument anywhere.
  `ev_77d7523c3a4489da29a948b3690199056cbbc7534841b34a1c03864252bc4d86`
- The two per-lane word tables the blit reads, `0x67ff58` (mode stride
  `0x1c`) and `0x67ffc8`, hold small integers (`13,21,32,0,32,52,0` and
  `2,2,2,5,2,2,3`) — crop offsets/widths, not colours.
  `ev_956f84d937eb49045f03d5a246471f01f2be628783afef7b537e87043f1e66e7`

Note bank layout: `+0x40`, mode stride `0x38` (7 lanes x 8 bytes), two modes
→ 14 lane slots. Every slot holds three animation frames, so the bank carries
`14 x 3 = 42` images — exactly the 42 note bodies in the skin atlas below.

## The seven values (`Note_Image.ojs`, Playing1.opi slot 47)

Sprite-55 body at archive offset 7937590, 550580 bytes, colorkey `0x7d5f`,
43 records:

| records | body | layout |
|---|---|---|
| 0..20 | 7 px tall tap-note heads | 7 lane groups x 3 frames |
| 21..41 | 480 px tall long-note columns | 7 lane groups x 3 frames |
| 42 | 188x1 scrap | not a note body |

Slot `i` (0..13) holds records `3i..3i+2`: slots 0..6 are the heads (blit
mode 0), slots 7..13 the long-note columns (body flag, lane + 7). Head widths
`28/22/28/32/28/22/28` match the staged lane columns
(`docs/bnd-audit.md` 34).

| lane | ink | head inks | column inks |
|---|---|---|---|
| 1 | white | `#9c9c9c #adadad #dedede #ffffff` | `#525252 #949494 #e7e7e7` |
| 2 | blue | `#08398c #104273 #4a84a5 #5a94ad` | `#104a94 #2973d6 #5294ef` |
| 3 | white | as lane 1 | as lane 1 |
| 4 | yellow | `#ad9442 #ffe7b5 #fff7d6 #ffd67b` | `#946b18 #b58421 #ce9c31` |
| 5 | white | as lane 1 | as lane 1 |
| 6 | blue | as lane 2 | as lane 2 |
| 7 | white | as lane 1 | as lane 1 |

Head, body and tail keep the same lane ink family; the three frames per group
differ only in brightness (the note flash), and the tail end of a long note is
the same head sprite blitted at the tail row.

## Our client

`crates/o2jam-shell/src/playing.rs`:

- `PlaySkin::from_archive_for_stage` stages lane `L` from record `3L` of
  `Note_Image.ojs` — the mapping above, and it paints the seven lane inks
  correctly when the skin is present.
- The no-archive fallback used one flat blue core on every lane. It now paints
  `LANE_NOTE_INK` (`LaneNoteInk { core, cap }` per lane), the seven lane ink
  families above, so the fallback no longer lies about lane identity.

`crates/o2jam-shell/src/screens/game/mod.rs`:

- A song start loads its chart after the boot art is staged
  (`OnlineSession::stage_chart_bytes` → `ScreenGame::load_chart`), and that
  call built a fresh play state, dropping the staged `PlaySkin`. Every falling
  note then fell back to the flat core — the owner's all-blue highway.
  `ScreenGame` now remembers the staged skin (`play_skin`) and
  `replace_play_state` re-applies it on every rebuild (`load_chart`,
  `load_chart_holds`).

## Guards

| guard | tier | what it pins |
|---|---|---|
| `live_song_start_keeps_the_exe_lane_note_inks` | 3 (from boot) | boots `main.rs::run_online` → `assemble_online_session` → `stage_live_art` → song start `load_chart` → `paint_at`, diffs two painted instants, and requires each lane's note band to carry that lane's ink family **with the archive's texture** (>= 3 shades), so the procedural fallback cannot satisfy it |
| `seven_lane_notes_paint_their_own_lane_ink` | 0 (seam) | paints seven synthetic lanes and pins each lane's core against **literal** values, and that no lane paints another lane's core |
| `lane_note_ink_table_matches_the_shipped_lane_art` | 0 (pin) | the seven core literals, the cap lift, and the out-of-range clamp |

Mutations run (not reasoned):

| mutation | result |
|---|---|
| `LANE_NOTE_INK` lane 2 blue → white | both seam guards fail, exit 101 |
| drop `self.playing.set_skin(self.play_skin.clone())` from `replace_play_state` | tier-3 guard fails ("only 2 distinct note shades … the procedural fallback"), exit 101 |

## Still OPEN

- The exact per-lane sprite bank loader is not decompiled; the lane slot
  (`mode*7 + lane`, three frames per slot) is read from the draw side, and the
  42-frame accounting matches the atlas exactly. Next step: decompile the
  Playing note-bank builder that fills `play + 0x40`.
- The long-note column art (records 21..41) is staged but the shell paints the
  procedural `TAIL_BEAM` for spans without staged beams; painting the column
  art is a separate ticket.
