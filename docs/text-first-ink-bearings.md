# First-ink-row bearing of single-line text (7.55) — MEASURED, NO SHARED CONSTANT

Version pin: 7.55 `OTwo.exe` == `AngelO2Jam.exe`, 5,029,888 B,
SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Oracle frames: the pinned 800x600 exe PNGs in
`~/scratch/paired-shots-v3/states/`; the Room row fields use the live
exe capture `~/scratch/geom-open-close/t2-room-stage.png` because the
pinned Room frame has empty rows. Staging comes from
`ControlList_Interface.txt` paired by `(code & 0xFFF) - 1` to each
`State_*.bnd`, and from the rig-pinned row-panel offsets in
`crates/o2jam-shell/src/screens/paint/room.rs`.

Method: one background-difference scan per block, with the same
definition as `ink_block` in
`crates/o2jam-shell/src/screens/paint/text_ink.rs`: a pixel is ink
when the summed absolute RGB channel difference from the window's
top-left (background) pixel exceeds 40. Faint anti-aliased rows count
as soon as their summed channel difference crosses 40; this is why
this scan reads the MyRoom G value at h13. The window is narrowed to
the block's flat local background; every window and background pixel
is listed below. Width is SIZE under the owner's rule and is pinned
exactly, not treated as presentation.

## Table — every inked single-line block on Room, Channel, Planet, MyRoom

| Block | Staged rect top | First exe ink row | Difference | Ink h x w | Window (l,t,r,b); bg | Exe frame | Rect source |
|---|---:|---:|---:|---:|---|---|---|
| Room level value | 285 | 288 | +3 | 6 x 4 | (688,285)-(777,296); (33,73,132) | `~/scratch/paired-shots-v3/states/room/exe.png` | State_Room.bnd r61 |
| Room exp value | 308 | 311 | +3 | 6 x 13 | (688,308)-(777,319); (33,73,132) | `~/scratch/paired-shots-v3/states/room/exe.png` | State_Room.bnd r62 |
| Room win/lose value | 331 | 333 | +2 | 8 x 22 | (688,331)-(777,342); (33,73,132) | `~/scratch/paired-shots-v3/states/room/exe.png` | State_Room.bnd r63 |
| Room cash point value | 354 | 357 | +3 | 6 x 4 | (714,354)-(777,365); (33,73,132) | `~/scratch/paired-shots-v3/states/room/exe.png` | State_Room.bnd r64 |
| Room next-up exp value | 377 | 380 | +3 | 6 x 16 | (720,377)-(777,388); (33,73,132) | `~/scratch/paired-shots-v3/states/room/exe.png` | State_Room.bnd r65 |
| Room penalty count value | 400 | 403 | +3 | 6 x 4 | (714,400)-(777,411); (33,73,132) | `~/scratch/paired-shots-v3/states/room/exe.png` | State_Room.bnd r66 |
| Room penalty level value | 423 | 426 | +3 | 6 x 4 | (714,423)-(777,434); (33,73,132) | `~/scratch/paired-shots-v3/states/room/exe.png` | State_Room.bnd r67 |
| Room guild value | 446 | 448 | +2 | 8 x 22 | (705,446)-(777,457); (33,73,132) | `~/scratch/paired-shots-v3/states/room/exe.png` | State_Room.bnd r68 |
| Room nickname value | 92 | 95 | +3 | 9 x 32 | (651,92)-(770,109); (0,49,123) | `~/scratch/paired-shots-v3/states/room/exe.png` | State_Room.bnd r17 |
| Room my rank value | 72 | 75 | +3 | 8 x 20 | (717,72)-(770,83); (82,138,189) | `~/scratch/paired-shots-v3/states/room/exe.png` | State_Room.bnd r53 |
| Room row title | 93 | 99 | +6 | 9 x 30 | (92,96)-(160,110); (107,105,107) | `~/scratch/geom-open-close/t2-room-stage.png` | row panel +64/+11; rig capture |
| Room row seat count | 92 | 98 | +6 | 11 x 15 | (228,96)-(260,110); (107,105,107) | `~/scratch/geom-open-close/t2-room-stage.png` | row panel +194/+10; rig capture |
| Planet HARD caption | 125 | 127 | +2 | 9 x 37 | (365,125)-(405,138); (8,24,41) | `~/scratch/paired-shots-v3/states/planet/exe.png` | State_Planet.bnd r6 |
| Planet NORMAL caption | 125 | 127 | +2 | 11 x 36 | (233,125)-(273,138); (8,16,8) | `~/scratch/paired-shots-v3/states/planet/exe.png` | State_Planet.bnd r7 |
| Planet EASY caption | 125 | 127 | +2 | 11 x 24 | (140,125)-(164,138); (16,32,41) | `~/scratch/paired-shots-v3/states/planet/exe.png` | State_Planet.bnd r8 |
| Planet FREE caption | 125 | 127 | +2 | 10 x 29 | (645,125)-(685,138); (16,8,0) | `~/scratch/paired-shots-v3/states/planet/exe.png` | State_Planet.bnd r9 |
| Planet DRUM caption | 125 | 127 | +2 | 9 x 24 | (543,125)-(575,138); (16,16,0) | `~/scratch/paired-shots-v3/states/planet/exe.png` | State_Planet.bnd r10 |
| MyRoom wallet G value | 421 | 421 | +0 | 13 x 42 | (700,421)-(780,434); (25,89,181) | `~/scratch/paired-shots-v3/states/myroom/exe.png` | State_Myroom.bnd r62 |
| MyRoom wallet W value | 448 | 448 | +0 | 13 x 8 | (700,448)-(780,461); (25,89,181) | `~/scratch/paired-shots-v3/states/myroom/exe.png` | State_Myroom.bnd r63 |
| Channel notice row 1 | 274 | 274 | +0 | 12 x 84 | (292,274)-(400,286); (0,113,173) | `~/scratch/paired-shots-v3/states/channel-popup/exe.png` | Information cell line 1 |
| Channel notice row 2 | 286 | 286 | +0 | 11 x 87 | (296,286)-(400,297); (0,113,173) | `~/scratch/paired-shots-v3/states/channel-popup/exe.png` | Information cell line 2 |
| Channel notice row 3 | 298 | 297 | -1 | 9 x 75 | (296,297)-(371,306); (25,121,173) | `~/scratch/paired-shots-v3/states/channel-popup/exe.png` | Information cell line 3 |

Table note: the Room row title's exe bearing is +6 from the live rig
capture `~/scratch/geom-open-close/t2-room-stage.png` (staged top 93,
first ink 99). The earlier '+0' was OUR PAINTER's value in `paint.rs`,
not an exe measurement, and the exe wins this contradiction.

The same MyRoom G digits measured with the tighter crop
`(738,422)-(781,433)` give h11: that crop drops the two faint
anti-aliased rows at y421 and y433 that this threshold-40 scan counts.
The h11 and h13 numbers describe the same glyph under two conventions,
not two different exe findings.

The three MyRoom cash cells (`State_Myroom.bnd` r88/r89/r90, tops
478/500/522) hold no ink while the wallet is zero; there is no
first-ink row to measure in those blocks. Room row digits are
sprite frames, not text blocks, and belong to the digit family.

## Rule: NONE at the shared single-line cell-top seam

The measured bearing is not one number: it is -1, +0, +2, +3 and +6
across these blocks. It does not group by screen (Room carries +0/+2/+3/+6),
by string class (Hangul values are +2/+3/+6), or by field label
(level and exp are +3 while win/lose is +2). Adding one bearing to
`paint_text_into_rect` would move the Room values correctly and move
the MyRoom wallet values and the three notice rows away from their
exe rows. Adding a second bearing to `paint_caption_in_cell` would
still not reach the row fields (`paint_room_text_into_rect`) or the
emblem captions. The staged origins and each family's own ink
bearing already carry the position; the shared cell top must stay
unshifted. This closes the OPEN "one bearing or per family?" question
with a measured NO: there is no constant to add at the shared seam.

The +6 row-field result contradicts the starting point in the ticket
("row title at rect + 0"): that +0 was measured from our own painter
(`paint.rs` room-row test), not from the exe. The live exe capture
shows the first text ink at y99 in a field whose staged top is y93.
Per the ruling, the exe wins; the contradiction stays recorded here
rather than resolved in favor of either note.

## Frame scale

OPEN. No 800x400 (half-size) exe frame exists in the pinned pack, so
there is no exe pixel at which a bearing could be measured. The
unmerged `lane/text-fit` branch left a frame-pixel +3 at half size;
that was a code-path observation, not an exe measurement. No scale
rule follows from this table, and no half-frame constant is added.
A half-size exe capture with the same four scenes is the next step.

## Guard evidence

`crates/o2jam-shell/src/screens/text_fit_tests.rs` carries one exact
exe pin per row above (height, width and first row as literals cited
to the frame), plus the staged rect top and measured bearing. The
guard checks that each cited 800x600 PNG exists; a missing capture
skips cleanly (CI has no captures). The numbers were measured once
with `~/scratch/impl-2026-11-25/lane-text-bearing/measure_table.py`,
which uses the same corner-difference rule as `ink_block`; the test
module has no PNG decoder dependency of its own.

The position gaps for the Room value, the notice width and the
search hint remain OPEN: their guards assert our measured side with
both values in the message. This table answers their next step
(measure the exe first ink row per block) and shows why the answer
is not a shared constant, so no value is re-pinned as green.
