# Geometry constants audit — o2jam-shell

READ-ONLY audit of every hardcoded geometry constant in
`crates/o2jam-shell/src` against the shipped 7.55 archives.
Rule under audit: project lesson f38f3 — shell geometry must come from
parsed archives (`ControlList` block + stem-named `.bnd` paired by code
ordinal `(code & 0xFFF) - 1` + sprite anchors), never from literals.
Exceptions: runtime-only values (exe-computed fields, server data,
scaled-frame math, procedural no-archive fallbacks) and OPEN items
(labeled, rig backlog).

## Version pin

- `AngelO2Jam.exe`: 5,029,888 B, SHA-256
  `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
- `Interface1.opi`: 75,100,702 B, SHA-256
  `d66541198965d622ff0177b306d916885ae4d64ae07b2c2264fcbdd850d50584`.
- `Playing1.opi`: 221,737,026 B, SHA-256
  `8c1c7566dc857f2bf0f5f58a5d581e2b2576f4f8a83fa551b31666aed9eed408`
  (Playing `.bnd` files only).
- Tools: Python 3.14.9 static structure walk (no disassembly; `.bnd`
  corners and `ControlList` blocks re-parsed per
  `docs/file-formats/opi.md`). No rig use.

## Method

- `.bnd` bodies: `FFFFFFFF` + u16 count + 16 B corner rects
  `(x1,y1,x2,y2)`, absolute native 800x600 px. Rect `i` pairs with the
  block entry whose code ordinal `(code & 0xFFF) - 1` equals `i`
  (Interface: record `i` lays out entry `i+1`, verified on all 38 bound
  blocks; Playing: the bound run is `STATE_PLAYING` entries 213–229,
  rect `i` ↔ entry `213+i`, ordinal `i+1`).
- Verdicts: **DONE** = already traces to a verified archive/exe source
  (citation, not re-derived). **FILE** = exact or near-exact file
  candidate with plausible pairing — replaceable. **RUNTIME** = no file
  can hold it (exe-computed, server-fed, scaled-frame math, fallback
  chrome). **CANDIDATE** = file-near but without solid pairing evidence
  or with stated divergence — not FILE. **OPEN** = no candidate, rig
  backlog.
- Excluded: colors/tones, non-geometry counts (tick rate, wallet rows,
  chat caps), sprite/IDC name tables, inline `Rect` literals that
  derive from audited constants (e.g. the 2x2 scaled track edge, scrim
  bands built from row rects), and `o2jam-render`'s `NATIVE_WIDTH`/
  `NATIVE_HEIGHT` (800/600 canvas; RUNTIME by nature).

## Global

| Constant | Value | Candidate | Pairing evidence | Verdict | Proposed action |
|---|---|---|---|---|---|
| lib.rs:44 `DEFAULT_WIDTH` | 800 | none (canvas width) | exe-verified: `SetWindowPos(...,800,600,...)` file `0x14b4c`/`0x14baf` | RUNTIME | Keep; label exe-pinned (done) |
| lib.rs:46 `DEFAULT_HEIGHT` | 600 | none | same citation | RUNTIME | Keep |
| game.rs:72 `CLICK_W` | 800 | none | shell click canvas = native size | RUNTIME | Keep |
| game.rs:74 `CLICK_H` | 600 | none | same | RUNTIME | Keep |
| game.rs:1849 `SONG_PANEL_ROWS` | 2 | `State_Waiting.bnd` r22 `MUSICNAME` | removed (ticket #274): the chosen-song panel was shell-invented chrome; the pick now rides the BND-pinned `IDC_TEXT_SWAIT_MUSICNAME` rect (`0x16400017`, ord 22) | DONE | Gone |
| game.rs:1851 `SONG_PANEL_ROW_H` | 8 | none | removed with the panel (ticket #274) | DONE | Gone |

## Channel select + channel-info dialog (paint.rs:115–760)

Scene note: `STATE_CHANNEL` has no `.bnd` (bare `BOUND` line), but its
four row rects live in `Dialog_ChannelInfo.bnd` rects 2–5 (the
exe-mounted 800x466 dialog sheet; pairing verified by the exact 4/4
row-rect match, `docs/channel-fill.md`).

| Constant | Value | Candidate | Pairing evidence | Verdict | Proposed action |
|---|---|---|---|---|---|
| paint.rs:115 `CHANNEL_DIALOG_X_RECT` | (541,151,48,38) | `Dialog_ChannelInfo.bnd` r1 (541,151)-(589,189) | `IDC_BUTTON_CHANNEL_INFO_CLOSE 0x8c200002`, ord 1 | DONE | None (`docs/channel-fill.md`) |
| paint.rs:251 `CHANNEL_DIALOG_EXIT_RECT` | (750,561,38,38) | `Dialog_ChannelInfo.bnd` record (750,561)-(788,599), parsed placement match | `IDC_BUTTON_CHANNEL_INFO_EXIT 0x8c20001b` | DONE | None (`docs/parity/channel-live-input-statics.md`) |
| paint.rs:319 `CHANNEL_ROW_H` | 8 | none | shell text pitch under pinned row bands | RUNTIME | Keep |
| paint.rs:329 `CHANNEL_ROW_RECTS` | 4 rows (216,224)…(216,375,572,436) | `Dialog_ChannelInfo.bnd` r2–5, exact 4/4 | exe memory read 2026-11-09 + bnd match | DONE | None (`docs/channel-fill.md`) |
| paint.rs:374 `CHANNEL_BAR_INSET` | 1 | row origin +1 (bnd method) | `docs/channel-fill.md` METHOD CORRECTION | DONE | None |
| paint.rs:375–378 `CHANNEL_FACE_LOCAL_X/Y/W/H` | 285 / 11 / 44 / 21 | `Dialog_ChannelInfo.bnd` r10 (285,11)-(329,32), exact | `IDC_IMAGE_CH_ENTER 0x8c50000b`, ord 10 | DONE | None |
| paint.rs:383 `CHANNEL_DIGIT_LOCALS` | (50,11),(63,11) | `Dialog_ChannelInfo.bnd` r7/r8 origins (50,11),(63,11) | `IDC_IMAGE_CH10/CH01 0x8c500008/9`, ord 7/8 | DONE | None |
| paint.rs:384 `CHANNEL_COUNT_LOCAL` | (90,12) | `Dialog_ChannelInfo.bnd` r9 origin (90,12), plate 185x19 | `IDC_IMAGE_CH_CONNECT_COUNT 0x8c50000a`, ord 9 | DONE | None |
| paint.rs:391 `CHANNEL_SCROLL_TRACK` | (573,213,21,216) | `Dialog_ChannelInfo.bnd` r11 (573,213)-(594,429), exact | `IDC_SCROLL_CHANNEL_INFO 0x8c02100c`, ord 11 | DONE | None |
| paint.rs:397 `CHANNEL_SCROLL_UP_LOCAL` | (0,0) | `Dialog_ChannelInfo.bnd` r12 (0,0)-(21,20) | `IDC_BUTTON_CHANNEL_SCROLLUP 0x8c20000d`, ord 12 | DONE | None |
| paint.rs:398 `CHANNEL_SCROLL_ARROW_H` | 20 | r12/r13 height 20, exact | same ords | DONE | None |
| paint.rs:399 `CHANNEL_SCROLL_DOWN_LOCAL` | (0,196) | `Dialog_ChannelInfo.bnd` r13 (0,196)-(21,216) | `IDC_BUTTON_CHANNEL_SCROLLDOWN 0x8c20000e`, ord 13 | DONE | None |
| paint.rs:429–432 `CHANNEL_PILL_X/Y/W/H` | 205 / 227 / 94 / 35 | none: no rect near (205,227)-(299,262) in any Interface `.bnd`; `STATE_CHANNEL` unbound | — | OPEN | Rig: read hosting dialog object (cf. row-rect memory read) |
| paint.rs:436–439 `CHANNEL_TRACK_X/Y/W/H` | 297 / 228 / 203 / 33 | none: no rect near (297,228)-(500,261) | — | OPEN | Rig: same |
| paint.rs:710 `CHANNEL_VISIBLE_ROWS` | 4 | none (reference photo `/tmp/chan2-list.png`) | — | OPEN | Rig: exe viewport count |
| paint.rs:712 `CHANNEL_PAGER_Y` | 446 | none: absent from `Dialog_ChannelInfo.bnd` | — | OPEN | Rig: exe pager origin |

## Room list (paint.rs:1611–1627)

Scene note: the `SET 0x11` row template (`State_Room.bnd` rects 33–49)
clones per row panel — the 2026-11-09 rig pins the clone's live
content (`~/scratch/geom-open-close/findings.md` §2), so the row
fields ride pinned panel-relative offsets while the template rects
supply sizes only.

| Constant | Value | Candidate | Pairing evidence | Verdict | Proposed action |
|---|---|---|---|---|---|
| paint.rs:1611 `ROOM_ROW_DIGIT_PITCH` | 11 | `State_Room.bnd` r45..47 width 11 | digits at 38/49/60 on panel 0 (findings §2) | DONE | None |
| paint.rs:1615 `ROOM_ROW_NUMBER_ORIGIN` | (12,12) | panel-relative pin | digit origin 38/94 = panel (26,82)+(12,12) (findings §2) | DONE | None |
| paint.rs:1619 `ROOM_ROW_TITLE_ORIGIN` | (64,11) | panel-relative pin | title ink x≈90 core 94, y 93 (findings §2; `ROOMNAME` rect at +66, 2 px GDI margin) | DONE | None |
| paint.rs:1623 `ROOM_ROW_COUNT_ORIGIN` | (194,10) | panel-relative pin | count ink x 220..264, y 91..115 (findings §2; `ROOM_USER` rect paints background) | DONE | None |
| paint.rs:1627 `TEXT_CAP_FRACTION` | 0.7 | exe-measured GDI cap share (not a geometry rect) | title ~11 px in 16 px rect, music ~14 px in 19 px (`t2-room-stage.png`) | DONE (presentation) | None — rasterization is owner-decided; the fraction pins the size |
| paint.rs `ROOM_DETAIL_LINES` | 9 | none | field count (title + 8) | RUNTIME | Keep |

## Chat strip (Room + Waiting)

Scene note: the strip has no painter constant left. `ScreenGame::chat_strip`
reads the staged composite, its two face rects and the authored
`ControlList` parameter string, so every rect below is a parse result. The
values are the composite's own rect plus each child's authored offset — the
write-back the exe applies to every `SET` child (`docs/ui-loader.md` step 8,
helper `0x5487B0`, ev_3a869bb7…).

| Constant | Value | Candidate | Pairing evidence | Verdict | Proposed action |
|---|---|---|---|---|---|
| none — `ScreenGame::chat_strip` consumes the staged rects (the sprite-less track's template-local rect was the last literal-shaped value, removed by #1228) | Room: composite `(591,428)` `20x127`, thumb `(592,447)` `18x18`, track `(592,447)` `18x89`, arrows `(592,429)` / `(592,536)`; Waiting: composite `(496,451)` `18x105`, thumb `(496,469)` `18x18`, track `(496,469)` `18x69`, arrows `(496,451)` / `(496,538)` | `State_Room.bnd` rects 24/25 and `State_Waiting.bnd` rects 57/58, authored on the composite's frame (`(1,19)` Room, `(0,18)` Waiting) | paired by `(code & 0xFFF) - 1`: `IDC_BUTTON_SROOM_SCROLLBAR 0x13200019` → 24, `IDC_BUTTON_SROOM_SCROLLRANGE 0x1320001A` → 25, `IDC_BUTTON_SWAIT_SCROLLBAR 0x1620003A` → 57, `IDC_BUTTON_SWAIT_SCROLLRANGE 0x1620003B` → 58, each staged under its composite `IDC_SCROLL_SROOM_CHAT 0x13021016` (591,428) / `IDC_SCROLL_SWAIT_CHAT 0x1602102A` (496,451); the parent origin is written into every `SET` child (ev_3a869bb7…) | DONE (#1228) | `staging::stage_chat_strip_faces`; guards `chat_strip_faces_stage_at_their_composite_origin`, `chat_thumb_lays_out_from_the_track_pair_not_the_thumb_face` |

## Waiting (paint.rs:1622–2335)

| Constant | Value | Candidate | Pairing evidence | Verdict | Proposed action |
|---|---|---|---|---|---|
| paint.rs:1622 `WAITING_SEATS` | 8 | none | room protocol seat count | RUNTIME | Keep |
| paint.rs:1624 `WAITING_PEERS` | 7 | none | same | RUNTIME | Keep |
| paint.rs:1626 `WAITING_ROW_H` | 8 | none | lobby pitch; `seat_origin` is scaled-frame math | RUNTIME | Keep |
| paint.rs:2375 `WAITING_CHAT_LIST_RECT` | (24,455,487,98) | `State_Waiting.bnd` r42 (24,455)-(511,553), exact | `IDC_LIST_SWAIT_CHAT 0x1680002b`, ord 42 | DONE (this commit) | Fallback pinned to bnd rect 42; painter reads the bind at runtime |
| paint.rs:2383 `WAITING_CHAT_EDIT_RECT` | (20,563,440,20) | `State_Waiting.bnd` r19 (20,563)-(460,583), exact | `IDC_EDIT_SWAIT_CHAT 0x16300014`, ord 19 | DONE (this commit) | same |
| paint.rs `WAITING_LEVEL_SPEEDS` | 12 | `Wait_Level.ojs` frame grid (`Interface1.opi`, 60 frames = 5 families x 12) | exe `imul ecx,0xc` at file `0x4b33f7` (frame `12*difficulty + speed`) | DONE (ticket #275) | The painter reads the staged body at runtime; the 12 re-derives the art's own grid |
| paint.rs:2325 `WAITING_CHAT_ROW_H` | 17 | none: 98 px list / 6 rows ≈ 16.3; measured row tops 455.4/472.5/489.8 | reference photo only | OPEN | Rig: exe chat line pitch |
| paint.rs:2328 `WAITING_CHAT_VISIBLE_ROWS` | 6 | derived (98/17 slots) | — | RUNTIME | Keep (re-derives once ROW_H is pinned) |
| paint.rs:2333 `WAITING_CHAT_CARET_INSET` | (5,5) | none: caret chrome | reference photo (caret at (25,568)) | OPEN | Rig: exe caret placement |
| paint.rs:2335 `WAITING_CHAT_CARET_SIZE` | (2,10) | none | same photo | OPEN | same |
| paint.rs `WAITING_CAPTION_INK_BEARING` | (6,7) | none: GDI cell bearing, not a layout rect | 7.55 Wine capture `~/scratch/ab-wait.png`: `MUSICNAME` rect origin `(573,15)`, first title ink `(579,22)`; no scrim behind title or `SPEED_NUM` chip (owner re-check #274, 2026-11-18) | DONE (presentation) | Keep; rect still comes from `State_Waiting.bnd`; bearing offsets the bare ink only |
| paint/waiting.rs `SEAT_TEAM_PLATE_Y_OFFSET` | +22 | no `.bnd` rect: the paired frame contradicts the parsed rect by 22 px | `State_Waiting.bnd` r44 `(0,134,123,150)` under `EXTEND2` `(179,55)` yields `(179,189)`, but the exe 7.55 frame `~/scratch/p559-badge-ab4/exe/artifacts/screenshots/member-downloading.png` paints the `Wait_ReadyWindow.ojs` frame-1 plate at x=179..301, y=211..226; Rust `~/scratch/av-sweep/waiting/rust2/states/member-downloading.png` paints it at y=189..204 (#842) | DONE (exe oracle, 2026-11-22) | Keep: the painter consumes the staged clone rect and adds only this exe-pinned y offset for the team plate; contradiction with the parsed rect is documented, not silently resolved |

## Channel chat (paint.rs:2497–2499)

| Constant | Value | Candidate | Pairing evidence | Verdict | Proposed action |
|---|---|---|---|---|---|
| paint.rs:2497 `CHANNEL_CHAT_VISIBLE_ROWS` | 6 | none | mirrors waiting box; live-packet rows | RUNTIME | Keep |
| paint.rs:2499 `CHANNEL_CHAT_ROW_H` | 8 | none | lobby pitch | RUNTIME | Keep |

## Result (paint.rs:3008–3316, 5087–5098)

Scene note: the `.bnd` (`State_Result.bnd`, 7 rects) holds only the
background and the two buttons; every numeric readout anchor is
exe-computed GDI/sprite text (`docs/cresult-anchors.md`,
`FUN_004c38a0` / `FUN_004c3b40`, ev `88c3ca31…`, `615e034c…`) — no file
can hold those.

| Constant | Value | Candidate | Pairing evidence | Verdict | Proposed action |
|---|---|---|---|---|---|
| paint.rs:3008 `RESULT_MUSIC_BOX` | (70,304,664,215) | none: interior of the baked `Result_EachResult.ojs` pane (rect 4 body, 800x350 at (0,250)) | sprite-derived | RUNTIME | Keep |
| paint.rs:3250–3256 `RESULT_COOL_X/GOOD_X/BAD_X/MISS_X` | 151 / 240 / 337 / 426 | none | exe-pinned (`FUN_004c38a0`) | DONE | None (`docs/cresult-anchors.md`) |
| paint.rs:3258 `RESULT_COUNT_Y` | 125 | none | same | DONE | None |
| paint.rs:3260 `RESULT_MAX_COMBO_X` | 505 | none | same | DONE | None |
| paint.rs:3262 `RESULT_JAM_COMBO_X` | 596 | none | same | DONE | None |
| paint.rs:3264 `RESULT_COMBO_Y` | 130 | none | same | DONE | None |
| paint.rs:3266–3268 `RESULT_SCORE_X/Y` | 605 / 533 | none | same | DONE | None |
| paint.rs:3272 `RESULT_RETRY_RECT` | (625,570,83,22) | `State_Result.bnd` r5 (625,570)-(708,592), exact | `IDC_BUTTON_SRESULT_RETRY 0x17202006`, ord 5 | DONE | None (`docs/cresult-anchors.md` rect 6) |
| paint.rs:3280 `RESULT_BACK_RECT` | (711,569,83,24) | `State_Result.bnd` r4 (711,569)-(794,593), exact | `IDC_BUTTON_SRESULT_BACK 0x17200005`, ord 4 | DONE | None |
| paint.rs:3292–3304 `RESULT_RANK_X / ROW_NAME_X / ROW_JUDGE_X / ROW_COMBO_X / ROW_SCORE_X / ROW_BONUS_X / ROW_SPEED_X` | 91 / 128 / 230 / 416 / 530 / 626 / 685 | none | exe-pinned (`FUN_004c3b40`, ev `88c3ca31…`) | DONE | None |
| paint.rs:3308–3312 `RESULT_ROW_TEXT_Y / ROW_NAME_Y / ROW_PITCH` | 317 / 318 / 22 | none | row base 320+22·row | DONE | None |
| paint.rs:3314 `RESULT_RANK_ROWS_MAX` | 8 | none | exe builds eight avatar slots (`this+0x5c`) | DONE | None |
| paint.rs:3316 `RESULT_ROW_NAME_LIMIT` | 100 | none | exe truncation rule | RUNTIME | Keep |
| paint.rs:5087–5091 `RESULT_LIFE_Y / LIFE_LAST_X / BOTTOM_Y / BOTTOM_LAST_X / DIGIT_PITCH` | 77 / 460 / 536 / 176 / 24 | none | exe-pinned (ev `615e034c…`, cells 292/316/…/460) | DONE | None |
| paint.rs:5092 `RESULT_DIGIT_CELLS` | 8 | none | same citation (eight 24 px cells) | DONE | None |
| paint.rs:5098 `RESULT_ROW_BASE_Y` | 320 | none | `FUN_004c3b40`: 320+22·row | DONE | None |

## Options dialog (game.rs options handlers, paint.rs dialog paint, #131/#132)

Audit date: 2026-11-12 (worktree cb2/options131). Verdict up front:
the staging/pairing was **provably correct** — the rect-level dump of
all three `DIALOG_OPTION_KEY/SOUND/GAME` blocks vs their `.bnd` files
shows every placement byte-equal to its code-ordinal rect (25/22/23
placements, zero misses). Both tickets traced to one paint-side rule
instead: `paint_dialog_figure` painted every child's whole decoded
figure at the dialog origin, ignoring the record anchors and the
placement rect.

**Dialog placement rule (verified, now guarded):** sprite-55 records
carry a `(x,y)` placement anchor (`docs/file-formats/opi.md` §
Sprite-55). Per record, dialog-relative: anchor non-zero → paint at
`dialog_origin + anchor`; anchor `(0,0)` → the `.bnd` rect is the
record's only placement data → paint at `dialog_origin + rect` (the
exact rect `dialog_rect_hit` answers). One frame per control: the
exe image control draws only when its 1-based current frame `+0x164`
is nonzero (`FUN_0042f040`), and paints record `frame - 1`
(`FUN_0042fff0` → `FUN_0041df80`). Setup leaves a visible record 0
only for CCBackground (`code & 0xff0000 == 0x100000`) and CCButton
styles `4`/`b`/`c`; CCImageBox (`0x500000`) and the other classes leave
current frame 0, so they paint nothing until an owner `FUN_0042f870`
call (`ev_59ae8dd854e91dd25c4b3d8e971e87801afa8c516bf0d64e1264c338657bf9ac`).
The backdrop (`Dialog_*.ojs`, class `0x10`) keeps its absolute anchor
(its anchor *is* the dialog origin). Option-sheet children are exposed
by their owner tab painters: key glyphs/check/mode frames by
`options_key_labels`, sound bars/edges by `paint_sound_tab_with_knobs`,
and game check bodies by the game tab writer; a raw dialog pass paints
the backdrop only.

Evidence from the 7.55 bytes (Interface1.opi, pinned above):

| Sprite | Records | Anchors | Reading |
|---|---|---|---|
| `Dialog_Option_*.ojs` | 2 | both `(217,42)` 365x515 | backdrop frames, absolute mount |
| `Option_Save/Default/Exit.ojs` | 2 | both at the button's local rect | positioned art (painted right even by the old rule) |
| `OptionKey_Keytext.ojs` | 37 | all `(0,0)` | key-letter font atlas (A-Z + digits by size walk); rect-only placement |
| `OptionKey_Select.ojs` | 7 | the 7 `KEY1..7` local rects | per-key selected indicator sheet |
| `Option_Sound_BarEdge.ojs` | 8 | 4 left (66,*) + 4 right (300,*) | slider edge assembly |
| `Option_Game_*.ojs` (radios/uncheck) | 1 | `(0,0)` | rect-only placement (stacked top-left pre-fix) |

Pre-fix symptom mapping: `(0,0)`-anchored bodies (`Keytext` 37 glyphs,
the Game-tab 16x16 radios, `EffectUnCheck1/2`) all painted at the
dialog origin — the #132 top-left stack, and why clicks at the visible
pile hit nothing (#131 on the key/game tabs). `Save/Default/Exit` and
the sound sliders always painted at their rects (non-zero anchors) and
were verified live end-to-end through the windowed client (wl-smoke
compositor probe: gear opens, SAVE commits `option.ini`, sliders step,
EXIT closes) — their #131 leg does not reproduce at this tip; the
dispatch chain (modal → `click_options_dialog` → per-tab handlers) is
seam-guarded since #15/#16 and now also at the real staged geometry
(`options_*_at_the_staged_rect` guards, `game_tests`).

**OPEN (rig follow-up):** per-control frame selection — which record
a control paints by state: `Keytext` glyph = the bound key's letter
(needs the DIK→record table + a Wine capture of the key tab),
`Select` = the selected key's indicator only (all 7 paint today),
`BarEdge` = the control's own row/side (all 8 paint today, visually
complete by accident), `Save/Default/Exit` pressed/hover frames.
`BarEdge` left-edge records sit at x=66 while the EDGE controls' `.bnd`
rects start at x=53 — hit box and art disagree by 13 px in the exe
data itself; hits ride the `.bnd` rects per the pairing rule.

## Select-music dialog (retired; ticket #272)

**Closed 2026-11-16 by retirement, not by re-measurement.** Every
`SELECT_*` value in this section anchored a *painted* stand-in (caption
plates, header captions, radio dots, chosung letters, the OK caption)
over bound OPI art. The exe draws those pixels from the sprite bodies —
`Dialog_SelectMusic.bnd` pairs every `IDC_BUTTON_DSMUSIC_*` entry by
code ordinal and the bodies carry their own labels
(`SelectMusic_Btn_Step1_all.ojs` names its 전체, `SelectMusic_OK.ojs` its
OK) — so the plates covered the art with near-black scrims (ticket #272,
owner playtest 2026-11-16). The painters are gone; the pixels now come
from the staged art at its file rects, and the live text layer
(`crates/o2jam-shell/src/screens/select_paint.rs`) inks only the sheet's
`TEXT` controls at their `.bnd`/`SET` slots. Surviving constants are the
click band below (FILE-backed by the EXTEND rects) and the INDEX
inventory probe.

**Placement residual (same ticket, 2026-11-18).** The `?` rects pair to
unique `.bnd` records (`LABELQUESTION` ord 82 `(198,93)-(214,108)`;
`SEARCHQUESTION` ord 84 `(755,50)-(771,65)`), so no ordinal fix is
needed. `Dialog_SelectMusic.ojs` already bakes both dark `?` plates; the
button bodies' grey faces were an extra layer. They now stage hidden
while their rects keep taking clicks. Button bodies also store their
states as sprite-55 records: painting all records stacked a dark state
over the lit face, so the dialog paints one frame per control (frame 0
inactive, last frame for the chosen filter column). The select-music
keep filter names the owner-visible controls and selects record 0 when
no state frame applies; setup-only controls left at current frame 0
stay hidden. No painted constant was reintroduced.

| Constant | Status |
|---|---|
| `SELECT_FILTER_COLUMNS`, `SELECT_FILTER_BUTTON_TOP/PITCH/H` | Removed — art owns the column plates |
| `SELECT_RESULT_TABS`, `SELECT_HEADER_Y`, `SELECT_HEADER_COLUMNS`, `SELECT_TABLE_HEADERS` | Removed — header/tab chrome is art; tab counts ink at the `TEXT` rects |
| `SELECT_STATUS_Y/H`, `SELECT_PAGER_RIGHT`, `SELECT_SEARCH_Y`, `SELECT_TITLE_RADIO`, `SELECT_ARTIST_RADIO`, `SELECT_SEARCH_BOX`, `SELECT_SEARCH_BUTTON`, `SELECT_OK_BUTTON` | Removed — status/pager ink their `TEXT` rects; radios, edit box, search button and OK pill are art |
| `SELECT_CHO_SUNG_Y/LEFT/PITCH/JAMO/WORDS/ROW_CELLS`, `select_chosung_cells` | Removed — the INDEX buttons carry their own stamps; `select_chosung_layout` stays as the inventory proof |
| `SELECT_ROW_TOP`, `SELECT_ROW_PITCH`, `SELECT_VISIBLE_ROWS`, `SELECT_TABLE_LEFT`, `SELECT_TABLE_WIDTH` | Kept as the [`select_row_hit`] click band; FILE-backed by `IDC_BUTTON_DSMUSIC_EXTEND1..10` rects (331,150)-(762,173), pitch 23 |

## Planet (side.rs:880–908)

| Constant | Value | Candidate | Pairing evidence | Verdict | Proposed action |
|---|---|---|---|---|---|
| side.rs:880 `PLANET_HARD_RECT` | (313,32,146,112) | `State_Planet.bnd` r1 (313,32)-(459,144), exact (duplicated in `Dialog_ChannelInfo.bnd` r16) | `IDC_BUTTON_SPLANET_HARD 0x19201002`, ord 1 | DONE | None (`docs/planet.md`) |
| side.rs:887 `PLANET_NORMAL_RECT` | (206,32,99,112) | `State_Planet.bnd` r2, exact (dup `Dialog_ChannelInfo` r17) | `IDC_BUTTON_SPLANET_NORMAL`, ord 2 | DONE | None |
| side.rs:894 `PLANET_EASY_RECT` | (87,32,99,112) | r3, exact (dup r18) | `IDC_BUTTON_SPLANET_EASY`, ord 3 | DONE | None |
| side.rs:901 `PLANET_FREE_RECT` | (614,32,99,112) | r4, exact (dup r19) | `IDC_BUTTON_SPLANET_FREE`, ord 4 | DONE | None |
| side.rs:908 `PLANET_DRUM_RECT` | (510,32,99,112) | r5, exact (dup r20) | `IDC_BUTTON_SPLANET_DRUM`, ord 5 | DONE | None |
| side.rs `planet_plate_clip` (EASY arm) | staged button rect + (7,12), 84x18 = (94,44,84,18) | Wine hover sweep bbox 94,44-178,62, 1476 px (`docs/hover.md` `planet-emblem-easy-offA/-on.png`) | `Planet_Btn_Easy.ojs` frame-0 pixels at that offset (±30/255); position rides the parsed `.bnd` rect by control code, only the intra-button shape is measured | DONE | None (`docs/planet.md` board-hover section) |
| side.rs `planet_plate_clip` (NORMAL arm) | staged button rect + (7,12), 84x18 = (213,44,84,18) | sweep bbox 213,44-297,62, 1477 px | `Planet_Btn_Normal.ojs` frame 0, same; position rides the parsed rect | DONE | None |
| side.rs `planet_plate_clip` (HARD arm) | staged button rect + (30,12), 84x18 = (343,44,84,18) | sweep bbox 343,44-427,62, 1456 px | `Planet_Btn_Hard.ojs` frame 0, same; position rides the parsed rect | DONE | None |

## Playing (playing.rs)

| Constant | Value | Candidate | Pairing evidence | Verdict | Proposed action |
|---|---|---|---|---|---|
| playing.rs:27 `HIGHWAY_LANES` | 7 | none | game rule | RUNTIME | Keep |
| playing.rs:33 `NATIVE_LINE_Y` | 487 | none (sprite anchors) | `KeydownImage.ojs` anchors row 487 (slot 33) | DONE | None (`docs/playing-reference.md`) |
| playing.rs:40/51 `NATIVE_LANES / NATIVE_LANE_RECTS` | (5,28)…(165,28) | none (sprite anchors) | `Keyeffect1..7.ojs` beam anchors, slots 470–476 | DONE | None |
| playing.rs:97 `NATIVE_NOTE_H` | 7 | none (sprite) | `Note_Image.ojs` heads 7 px (slot 47) | DONE | None |
| playing.rs:101 `NATIVE_KEY_H` | [46,42,46,46,46,42,46] | none (sprite) | `KeydownImage.ojs` per-lane heights (slot 33) | DONE | None |
| playing.rs:106 `NATIVE_JAM_BARS` | (23,536)/(570,536) 206x16 | none (sprite) | `Jamgauge_left/right_bar.ojs` anchors (slots 464–465) | DONE | None |
| playing.rs:126 `NATIVE_JAM_BOTTOM_BAR` | (4,536,191,12) | none in `State_Playing.bnd`; sprite anchor | `Jam_gauge_bar.ojs` (4,536) 191x12 (slot 31) | DONE | None |
| playing.rs:137 `GAUGE_FILL_INSET` | 1 | none | staged `Life_gauge_back/bar` pair pins the +1 rule | DONE | None |
| playing.rs:845/873 `NUMBER_CTRL_ROW_NORMAL / NUMBER_CTRL_ROW_BATTLE` | row 0: score (0xd0,0x23a), combo (0x6b,0x23d), tiers (0x170,0x231/0x244)/(0x1b7,0x231/0x244); row 1: score (0xd0,0x23a), combo (0x75,0x23d), tiers (0x16c,0x207/0x21b/0x22e/0x242) | exe strip table `0x67e120` | `FUN_0050d2d0`/`FUN_0050d590`/`FUN_0050d430` ladders, bytes `ev_3b311c0c…`/`ev_a6453e1e…` | DONE (replaces removed `STRIP_ROW_NATIVE` 554) | None |
| playing.rs:335–339 `JAM_LEVEL_BASE_X / JAM_LEVEL_NATIVE_Y` | base x 0x1e, y 0x73; one digit +0x55, two digits units +0x66/tens −0x1a, digit 1 +3 px | `FUN_004e21c0` -> `FUN_0050d6b0` | solo HUD level anchors `ev_4fc78cf7…`, `ev_88f5195b…` | DONE (replaces removed `JAM_DIGIT_FALLBACK_Y`) | None |
| playing.rs `NATIVE_PEER_BARS` (8 seats) | (392,216)/(535,216)/(392,376)/(535,376)/(265,241)/(659,241)/(265,401)/(659,401), 46x8 | `Map_Avatar.bnd` rects 0..7 + `Avatar_Info.bnd` record 4 | `FUN_004da630` loops seats -> `FUN_004e07b0(seat, Map_Avatar left/top)`; record 4 (+0x40, (85,55)-(131,63)) + seat origin; `ev_51a9a25ca0e844edca2f73fea3051581f8076d9c62e596c6705882a98bd3123a`, `ev_fac0781d4aeef08aaf641dbc7de37aac66c5a21527da94e9910c0b68b91b2480` | DONE | per-seat placement pinned; top-right stacking retired |
| playing.rs `COMBO_DIGIT_LAYOUT_BOX` / `COMBO_DIGIT_HIDE_OFFSET` | (0x59,0x3C)-(0xD5,0xD2) / −0x5A,−0x3C | none (unbound runtime digit controls) | exe number engines `0x528E20`/`0x529230` `SetRect` + hide offsets (claim A45, `docs/playing-digits.md` §3, ev `03aa0c52…`/`6d253f51…`) | DONE (replaces the invented `COMBO_ROW_ABOVE_LINE`, #105) | None |
| playing.rs `PLAY_TIME_FONT_SPRITE` (staged `PlayTimeNum.ojs`, unpainted) | none — no anchor exists | negative exe pin: the only painter reading the HUD object's `PlayTimeNum` slot (+0x14, filled by loader `FUN_0050d060` file `0x10D060`) is `FUN_0050d800` (file `0x10D800`), which has zero E8 call sites and zero dword references in the 5,029,888-byte `OTwo.exe` (SHA-256 `83a04541…72c823b`); the HUD object (VA `0x768184`) is consumed only by the CPlayerInfo painters (file `0xDF5D0`/`0xDFA90`), which call just the Scroe/ComboScroe/P2P painters (file `0x10D2D0`/`0x10D590`/`0x10D430`); the string is unique at file `0x24c0d8`; the reference strip carries no MMSS ink | DONE (7.55 never paints play-time digits) | None |
| playing.rs:289 `LONG_COMBO_PLATE_INK` | (52,61) | none (sprite frame) | `Playing1.opi` slot 432 frame 1, 74x9 at (52,61) | DONE | None |
| playing.rs:295 `NATIVE_LONG_COMBO_PLATE` | (91,282,74,9) | none (sprite frame) | photo bright-ink scan = slot 432 frame at 1:1 | DONE | None |
| playing.rs:2476/2478 `SCENE_NATIVE_W/H` | 800 / 600 | none | canvas | RUNTIME | Keep |
| playing.rs:2483 `AVATAR_SEAT_NATIVE` | (307,161,300,300) | `Map_Avatar.bnd` r0 (307,161)-(607,461), exact | no ControlList block binds it — exe loads by name (`docs/bnd-semantics.md`) | DONE | None |
| playing.rs `AVATAR_LEVEL_OFFSET` | (86,37) | `Avatar_Info.bnd` record 0 (86,37)-(118,52) | `FUN_004e01d0` places record 0 + seat origin (393,198) at seat 0; `ev_beee87579149e695551b5098b4dd455c09ea4ca03b92c3ff121a994822882dae` | DONE | static exe record replaces photo offset |
| playing.rs `AVATAR_LIFE_OFFSET` | (85,55) | `Avatar_Info.bnd` record 4 (85,55)-(131,63) | `FUN_004e07b0` places record 4 + seat origin (392,216) 46x8; `ev_21387039a4ac83d46b39927b7fe48719a1c6d1de43df5e1ad761bbdf79265289`, `ev_fac0781d4aeef08aaf641dbc7de37aac66c5a21527da94e9910c0b68b91b2480` | DONE | static exe record replaces photo offset |
| playing.rs:2499 `AVATAR_LIFE_SIZE` | (46,8) | none (sprite) | `Avatar_Info_LifeGauge.ojs` 46x8 (slot 6) | DONE | None |
| playing.rs:2526 `TALLY_TIME_NATIVE` | (489,556,254,10) | `State_Playing.bnd` r2 (489,556)-(743,566), exact | `IDC_IMAGE_SPLAY_TIMEBAR 0x1b500003`, entry 215 | DONE | None |
| playing.rs:2534 `TALLY_SPEED_NATIVE` | (487,579) | r15 origin (487,579) 28x9 | `IDC_TEXT_SPLAY_SPEED 0x1b400010`, entry 228 | DONE | None |
| playing.rs:2537 `TALLY_TITLE_NATIVE` | (520,579) | r6 origin (520,579) 146x9 | `IDC_TEXT_SPLAY_TITLE 0x1b400007`, entry 219 | DONE | None |
| playing.rs:2541 `TALLY_VOLUME_NATIVE` | (705,579) | r16 origin (705,579) 44x9 | `IDC_TEXT_SPLAY_VLOLUME 0x1b400011`, entry 229 | DONE | None |
| playing.rs:2544 `TALLY_EXIT_NATIVE` | (751,554) | r0 origin (751,554) 42x42 | `IDC_BUTTON_SPLAY_EXIT 0x1b200001`, entry 213 | DONE | None |

Playing pairing note: `STATE_PLAYING` codes collide after the subset
window (duplicate `0x1b400011`), so rect↔entry pairing uses the
verified bound run (entries 213–229 = ordinals 1–17,
`PLAYING_SUBSET_FIRST_ENTRY`), not raw ordinal scan.

## Counts per verdict

Summed over the class cells of the tables above (`python3` row scan:
`DONE` 67, `RUNTIME` 17, `OPEN` 7 — 91 rows). The `RETIRED` rows of #272 left
the tables and stay counted by name, not by row.

- DONE: 67 (verified archive/exe source; incl. the 2026-11-09 rig
  pins: room inset +12/+12, waiting chat pitch/caret/row-count;
  2026-11-11 room splits: number/title/count origins + digit pitch
  + TEXT cap fraction; #1228 chat strip rects; static playing anchors)
- RETIRED: 22 (the select-music caption anchors — the OPI button
  bodies carry those pixels; see "Select-music dialog" below)
- FILE: 0 rows left (the three named FILE candidates were superseded by
  the 2026-11-10 channel row read; kept by name below)
- RUNTIME: 17 (exe-computed / server / scaled-frame / fallback)
- CANDIDATE: 0
- OPEN: 7 (4 channel chrome rows plus 3 waiting-chat rows:
  `WAITING_CHAT_ROW_H`, `WAITING_CHAT_CARET_INSET`,
  `WAITING_CHAT_CARET_SIZE`; the playing anchors are now DONE)

Total audited rows: 91 (67 DONE + 17 RUNTIME + 7 OPEN), plus 22 retired and
3 superseded candidates named outside the tables.

## Highest-value FILE replacements (ranked)

1. ~~`WAITING_CHAT_LIST_RECT` + `WAITING_CHAT_EDIT_RECT`~~ — DONE
   (this commit): values already equal `State_Waiting.bnd` rects 42/19
   with verified ordinal pairing; fallback constants pinned by
   `waiting_chat_native_fallback_rects_match_the_state_waiting_bnd`,
   doc comments cite the pairing evidence.
2. ~~`SELECT_CHO_SUNG_JAMO`/`WORDS`/`PITCH`~~ — RETIRED (#272): the
   INDEX buttons carry their own stamps, so only the inventory proof
   stays (`select_chosung_layout`, shots guard).
3. `SELECT_ROW_TOP`/`SELECT_ROW_PITCH` (side.rs:544–545) — exact match
   on the ten EXTEND button rects; the dialog pairing now rides the
   proven shared rule (ticket #15, 154-entry proof). Promotion to
   FILE still wants a fresh rig alignment session (AV report
   `~/scratch/av-reports/` is capture-family-circular) — named next
   step, parity/waiting.md music-select row.

## OPEN list (rig follow-up)

- Room row-template clone (ticket #13 residue): digit places land
  within −4/−2 px panel-relative and `ROOM_USER` paints background —
  read the per-row clone offset with a SendInput highlight sweep
  plus a memory read of the row template clone (per the
  `~/scratch/geom-open-close/` recipe); a 2+ room gateway replay
  plus a capture settles non-highlighted panels and the 3-digit
  reading order.
- Channel row-interior pill/track chrome (8 constants,
  paint.rs:429–439), `CHANNEL_VISIBLE_ROWS`, `CHANNEL_PAGER_Y` — read
  the hosting `CStatePlanet` dialog object the way the row rects were
  read (`docs/channel-fill.md`).
- Playing combo row is pinned (2026-11-12, #104/#105): the digits
  paint at the exe layout box `COMBO_DIGIT_LAYOUT_BOX`
  (playing.rs, claim A45) — no rig needed. The avatar plate offsets
  `AVATAR_LEVEL_OFFSET` (86,37) and `AVATAR_LIFE_OFFSET` (85,55) are
  `Avatar_Info.bnd` records 0 and 4 plus the seat origin (2026-12-01
  static pass; see DONE rows above). (Room inset, waiting chat pitch,
  and caret were pinned in the 2026-11-09 rig session.)

## Surprises

- `SELECT_*` looks file-traceable by role, but `Dialog_SelectMusic.bnd`
  contradicts nearly every value: table band 344/437 vs file 331/431,
  chosung tops 444/462 vs file 440/455, OK button (342,506) vs
  (326,497), search box w 212 vs 201. Only row tops (150), both
  pitches (23 and 15), and the inventory counts match exactly. The
  constants stay CANDIDATE until the dialog pairing is proven.
- `RESULT_BACK_RECT` equals the BACK button rect of ten unrelated
  scenes (same (711,569)-(794,593) template everywhere); the
  scene-correct pairing is `State_Result.bnd` r4.
- The planet emblem rects are duplicated verbatim in
  `Dialog_ChannelInfo.bnd` r16–20 (the channel dialog reuses the board
  layout); pairing to `State_Planet.bnd` is the verified one.
- `STATE_CHANNEL` has no bind file, yet its row rects live in
  `Dialog_ChannelInfo.bnd` r2–5 — the exe mounts the dialog sheet over
  the board.
- `TALLY_*` playing constants pair correctly only through the
  213–229 subset window; raw ordinal scan hits duplicate codes
  (`0x1b400011` twice).

## Parity.md mapping

- Channel cell FAIL ↔ OPEN pill/track/pager rows here (pager y446,
  plate stand-ins).
- Room cell PASS (ticket #13) ↔ `ROOM_ROW_*` origins + digit pitch
  + `TEXT_CAP_FRACTION` DONE here; the per-row template clone offset
  past the pins stays OPEN (digit residual −4/−2 px, next: SendInput
  highlight sweep + clone memory read); fallback bands stay RUNTIME
  (labeled procedural fallback).
- Waiting cell FAIL (audits 12, 18–19) ↔ seat grid is scaled-frame math
  on `WAITING_ROW_H` (RUNTIME); portraits center blind (no constants).
- Loading cell PASS (ticket #16; audits 23, 35) ↔ no geometry constants (bar/caption
  placeholders are centered placeholders, never literals — negative evidence:
  no `.bnd` names the gate, the sprite-55 walk pins no sub-rect).
- Playing cell FAIL (audits 16, 31–32) ↔ combo-row geometry pinned by
  #104/#105 (`COMBO_DIGIT_LAYOUT_BOX`, claim A45);
  audit 16/30/32 are paint-clip behavior, not geometry constants
  (audit 30 closed by #103: per-lane curtain clip,
  `HighwayGeometry::lane_clip_rects`).
  Scoping #68 (2026-11-12): audit 16 → #102, audit 30 → #103, audit 31
  (combo row) → #104/#105, audit 31 (play-time digits) → #107, audit 32 → #106.
  #107 (2026-11-11): the play-time arm is pinned negative — 7.55 never
  paints `PlayTimeNum` digits (painter `FUN_0050d800` zero-xref), so no
  anchor exists and the font stays staged-but-unpainted; the combo-row
  arm of audit 31 is pinned by #104/#105 (A45).
- Result cell PASS (ticket #17; audit 13) ↔ exe-pinned anchors DONE here; the old FAIL
  was fixed-pixel avatar/verdict placement, not a geometry constant — the avatar now
  hangs its visible box at the row-0 slot (78,316) under the 652×22 band clip, peer
  rows/portrait bodies staying OPEN (no staged source).
- Musicselect cell (now PASS with OPENs, parity/waiting.md `STATE_WAITING`
  music-select row) ↔ all 22 CANDIDATE rows stay CANDIDATE: the
  ordinal pairing is proven (154-entry proof incl. the dialog), but
  the photo-vs-bnd value divergences stand — FILE promotion per row
  still wants a fresh rig alignment session.

## A/V verification vs the real exe (2026-11-10)

Static frames compared with the av-compare pipeline (SSIM/PSNR) plus a
band-wise translation search (raw + edge MAE, ±8 px) on native 800x600
frames: real Wine captures (`~/scratch/button-unblock/planet-bare-2.png`,
`planet-channel.png`; `reference-musicselect-4x3.png` downscaled 1920→800
LANCZOS) vs the shell renders (400→800 NEAREST, placement preserved at
2 px). Reports: `~/scratch/av-reports/` (summaries, frames).

- **Planet board**: emblem strip, MENU bar, frame rim all align at
  (0,±1) px — the bound-block render is pixel-faithful to the real
  client. (Promo banner content differs by carousel state — expected.)
- **Channel dialog**: title plate + X, emblem strip align at (0,±1);
  rows and scroll column sit within content noise (real rows carry
  server channel data vs synthetic rows — a systematic geometry offset
  would show a crisp MAE drop; none does).
- **Musicselect (the bnd contradiction)**: the shell's photo-derived
  constants (table band 331/431, chosung tops 440/455) align with the
  real capture at (0,0); the OK pill is pixel-exact (0% gain available
  from any shift). Shifting the bands toward the bnd values (344/437,
  444/462) does NOT improve alignment. Conclusion: the photo-derived
  constants are exe-output-faithful; `Dialog_SelectMusic.bnd`'s
  divergent rects are not what the 7.55 client paints (stale authoring
  data or a different staging path, cf. the channel block's zero-rect
  records) — the bnd rows stay contradicted, never silently replaced.
  Caveat: the constants derive from the same capture family, so the
  non-circular content is pipeline alignment + OK-pil exactness; a
  fresh rig session remains the stronger proof if ever questioned.

Consequence: the 20 select-music CANDIDATE constants keep their values
with verdict upgraded to DONE (exe-output-verified via A/V alignment);
the audit's FILE count is unchanged (no file replacement occurred).

Correction (ticket #272, 2026-11-16): the alignment above proved that
the *staged art* lands where the capture shows it — the art paints at
the `.bnd` rects, and the OK pill matched the capture pixel-exact at
its bnd rect (326,497). What it could not show is that the photo
constants' *plates* were ever the exe's pixels: they were our stand-ins
drawn on top, which is why "shifting toward the bnd values" changed
nothing (the bodies under the plates already sat there). The plates are
retired; the pixel evidence now rides the art itself
(`song_dialog_buttons_paint_their_staged_bodies`).
