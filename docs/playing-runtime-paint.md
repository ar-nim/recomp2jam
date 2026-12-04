# Playing: reason-P families and their runtime painters

The paint census (`docs/parity/coverage/playing.md`, generated) counts **staged
placements with a non-zero rect**. Runtime-ink families are painted from live
state, not from a staged placement, so they stay reason `P` there even when a
painter and a Guard exist. This file is the authority for the runtime half, so
the generated census is never hand-edited to look better than it is.

| family | ids | exe paint site | painter in the shell | guard |
|---|---:|---|---|---|
| life gauge | 9 | `file 0xe21c0` mirrors life `+0x3970` to UI `+0x6d0`; `0xe2ec0`/`0xe30f0` decimalize into four frames | `AvatarScene::paint_life_bar` from `ScreenGame::paint_playing` | `live_judge_outcomes_repaint_life_gauge_and_break_combo_from_boot` |
| combo counter | 8 | writer `file 0x49f620` composes `0x1401D088 + slot`; layout `file 0x528e20` box `(0x59,0x3C)-(0xD5,0xD2)` | `LivePlay::paint_combo_digits` | same guard |
| note click | 7 | `file 0xe7850` applier resolves `_Note_Click.ojt` | burst from the pad centre | `note_click_oja_burst_bypasses_the_white_column` |
| long-note rings | 7 | same applier, `%s%d.%s` arm, ordinals `0xCA..0xD0` | staged hold rings over held spans | `held_note_paints_the_staged_ring_frames` |
| key effect | 7 | `file 0xdc750` binds `0x1B500074+lane` | staged kit beams on the struck lane | `kit_beams_take_priority_over_the_keyeffect_slice` |
| jam flash | 24 | shop `file 0xa29c0` sweeps a rect by 3 px per 10 ms; Playing instead arms `EFFECTJAM1..8` at `file 0xe0bf0` in mode 4, centered on the per-seat base rect | staged flash on grant plus per-seat one-shot body | `jam_level_grant_flashes_the_staged_jam_effect`, `avatar_ohm_and_jam_effects_animate_on_the_occupied_seat` — shop sweep has no Playing caller |
| nickname / plate | 16 | `file 0xe0350` / `0xe0490` | text and plate at the seat template rects | `nickname_chrome_inks_only_the_occupied_seat` |
| level | 7 | `file 0xe01d0` | `Lv.<n>` at rect 0 | `level_chrome_inks_only_the_occupied_seat` |
| rank / sign | 16 | `file 0xe1470` / `0xe0490` | rank at rect 9; sign at `width+500`, `0xbe+seat*0x28` | `rank_chrome_inks_only_the_occupied_seat` |
| avatar | 8 | `file 0xda630` first loop | worn figure at the seat's `Map_Avatar` rect | `avatar_chrome_uses_the_occupied_seats_map_rect` |
| shadow | 7 | `file 0xe00d0` | under the seat's figure | `shadow_chrome_inks_only_the_occupied_seat` |
| emblems | 24 | `file 0xe08b0` | `unreferenced_emblem_templates_have_no_geometry_in_the_ten_record_sheet` (seam only, not live ink) | OPEN: no caller or pointer to the painter exists in the exe; its only rect source (`Avatar_Info.bnd` records 10-12) is outside the shipped 10-record sheet; no port. Next step: stopped-state watch at VA `0x4e08b0` in a full Playing session, then close as dead code or find a build with a longer sheet |
| OHM effects | 16 | `file 0x984d0` writes `0x145000B5` and animation mode 3 (item-won state) | none | OPEN: no Playing writer found; next read is the Playing cached-pointer array |
| emblems | 24 | `file 0xe08b0` | none | OPEN: no resolved caller; rects 10-12 exceed the shipped sheet |
| OHM effects | 16 | shop `file 0x984d0` writes `0x145000B5` (item-won state); Playing binds `OHM_1..8`/`OHMEFFECT_1..8` at `file 0xe0b00` in modes 3/4 | per-seat looping OHM at base y+0xc, one-shot OHMEFFECT at base origin | `avatar_ohm_and_jam_effects_animate_on_the_occupied_seat` — the `0x145000B5` writer stays shop-only |
| judgement word | 4 | `FUN_004e7850` (file `0xe7850`) strips the underscore of `_Note_Miss/Bad/Good/Cool.ojt` and resolves `Note_<tier><stage>.ojt` into `+0x53c/+0x6dc + ordinal*4` | `PlaySkin::judgement_word` stages the four bodies; `LivePlay::paint_judgement_word` paints the rated tier at `(126,368)` | `live_judgement_word_inks_the_pinned_centre_with_the_rated_tier_from_boot` (tier-3 live boot), `stage_one_judgement_words_stage_all_four_tier_bodies` (archive staging) |

## C rows resolved by the static read (2026-12-04)

The next read of `FUN_004e7850` (file `0xe7850`, Ghidra 12.2, REA 6.10.1,
OTwo.exe SHA-256 `83a04541…72c823b`, evidence
`ev_577ce108fbcb88a8b71b7ae9c163bda14606062fb0fe93bf9b46ad02a8277307`)
settled 51 of the 57 reason-C rows. The applier copies control records at
`0x11c` stride, strips a leading underscore, resolves stage-numbered `.ojt`
bodies (`%s%d.%s`, `%s%d_%d.ojt`) and caches the result at
`+0x53c/+0x6dc + ordinal*4`. The key-effect writer is `FUN_004dc750`
(file `0xdc750`, codes `0x1B500074 + lane`, cache `+0x548 + lane*4`); the
ejam and OHM seat arms are `FUN_004e0bf0` / `FUN_004e0b00` (files
`0xe0bf0`/`0xe0b00`). Each family had a shell painter and a Guard already;
the generated coverage reason cells now name them, so the paint inventory
moves those rows from C to R. The judgement-word family gained the staging
and live paint path in this lane.

The six reason-C rows are settled by the same pinned read (batch
evidence `ev_84cb9cf319c2ef6ddb102d8056be33eea8df64b9aa708ff4cd183d12a1dacb43`,
OTwo.exe SHA-256 `83a04541…72c823b`, Ghidra 12.2, REA 6.10.1):

- `KEYDOWN` (`0x1B50007B`): `FUN_004e7850` case 10 (file `0xe7850`) stages
  `KeyDownImage_7Key_Left/Right.ojs` into the cached pointer arrays at
  `+0x53c + 10*4` and `+0x6dc + 10*4`. The shell stages the same seven
  frames and `PlaySkin::press_key` paints the left kit on a struck lane.
- `3KEYDOWN` (`0x1B5000D2`): `FUN_004e7420` (file `0xe7420`) stages the
  four-frame `KeyDownImage_3Key_Left/Right.ojs` pair (and four
  `DrumKeyDownEffect.ojt` pointers at `+0x678 + i*4`). Live art selects
  this family from the room's `KeyMode::ThreeKeys` wire value; guards
  `from_archive_binds_both_exe_keydown_families` and
  `keydown_family_switch_repaints_the_struck_lane`.
- `NOTEJAM` (`0x1B500087`): `FUN_004a1310` (file `0xa1310`) finds the
  control and arms animation mode 2 on it. `Note_Jam.ojs` has eight
  frames; `LivePlay::paint_jam_word` paints the level frame on the
  capture-pinned gauge label box (presentation, not exe geometry).
- `NOTEJAMNUM` (`0x1B500092`): `FUN_0050d060` (file `0x50d060`) loads
  `Note_JamNum.ojs` into HUD bank field `+0xc`; ten raw digit frames give
  the staged font used by `LivePlay::paint_jam_level`.
  Guard for both: `jam_level_repaints_the_staged_word_and_digits`.
- `NOTE_LNCOMBO` (`0x1B50008C`): `FUN_004e7850`'s default arm strips the
  leading underscore, resolves `Note_LongCombo.ojt`, and caches it at
  `+0x53c/+0x6dc + ordinal*4`; the existing staged plate painter
  `LivePlay::paint_long_combo_caption` is that body on the live path,
  guarded by `long_combo_caption_paints_the_staged_plate_on_the_photo_box`.

`SYNC_DISPLAY` (`0x1B400015`) is reason `X`, dead in 7.55, with the same
proof shape as the emblems: a complete 5,251,072-byte image sweep finds
zero occurrences of the code immediate
(`ev_f4354a7cd56299a2cd84edc763b4087c522c0e6a26fb525e3e415a6c14c6427e`),
the string inventory has no `SYNC_DISPLAY`
(`ev_8ecafcaeb78ba08309565d307287d53045f533b511658406cbe1f898f81ae88c`),
and no `.bnd` rect or shell writer names it. Next evidence step: a
stopped-state watch for writes to `0x1B400015` in a full Playing session;
keep it dead unless a writer appears.

## Census role R: runtime ink, never staged

The 19 ids `LIFEGAUGE`, `LIFEGAUGE1..8`, `LIFEGAUGE_BACK`, `NOTECOMBONUM1..4`,
`NOTE_LNCOMBONUM1..4` and `NOTE_LNCOMBONUM_EFFECT` have a pinned painter but
no rect source. They are **not** missing placements:

- Life: `FUN_004e21c0` (file `0xe21c0`) reads the mirrored life word at UI
  `+0x6d0` and hands it to `FUN_004e2ec0` / `FUN_004e30f0`, which decimalize
  into four frames at x offsets `-0x84/-0x58/-0x2c/0` for solo play or
  `-0x61/-0x43/-0x25/-7` for peers. One writer branch reads `+0x624` and
  `+0x628`; the other reads `+0x878`/`+0x87c`. The setup loop
  `FUN_004da630` builds the eight seats from `Map_Avatar.bnd` and
  `Avatar_Info.bnd` rects, but the digit frames come from live control state,
  not from those records.
- Combo: `FUN_0049f620` (VA `0x49f620`) reads the counter at
  `+0xDC + (+0x5C)*4` with player byte `+0x60` and stride `0x30`, then finds
  the control by the computed code `0x1401D088 + slot`. `FUN_00528e20`
  lays the glyph string in `(0x59,0x3C)-(0xD5,0xD2)`; a clear moves it by
  `-0x5A/-0x3C`. The declared `0x1B500088`–`0x1B500092` digit run has no `.bnd` rect
  (`docs/playing-digits.md` §1).

Decompile batch ev_4a50fd5c290fc44b1623def21d3897e7d0a78680249392c15c36e344b6e35c62
(OTwo.exe SHA-256 `83a04541…72c823b`, Ghidra 12.2, REA 6.10.1) pins both
reads. The census keeps these ids OPEN in its staged-id count (232 declared,
17 resolved, 215 OPEN, unchanged): a control without a positive staged rect
is still not ink by that rule. Their generated reasons now say R, name the
painter and guard, and `playing_runtime_ink_ids_are_unstaged_and_labelled_runtime_ink`
fails if a rect is staged or the reason drops back to unresolved staging.
The live frame is guarded by
`live_judge_outcomes_repaint_life_gauge_and_break_combo_from_boot`.

Measured state, 2026-12-02: 92 of the 203 reason-P ids have a painter and a
Guard naming where the frame changes (gauge 9, combo 8, click 7, rings 7,
beams 7, nickname 16, level 7, rank/sign 16, avatar 8, shadow 7); a further
40 (jam 24, OHM 16) now have a per-seat avatar painter and a Guard, while the
shop sweep and the item-won `0x145000B5` writer are recorded as shop-only.
24 emblem ids stay OPEN with the next read named above.

Rules that apply to every row here: a guard must be able to fail on the thing it
names, and a port needs a caller that is not a test. `scripts/mutate.sh` is the
way to prove the first; the second is what #1213 will audit.

## P rows settled by the seat-painter read (paint-p lane, 2026-12-04)

Target: `OTwo.exe` SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2, REA 6.10.1, image base `0x400000`. Batch
`ev_bc892c36efad2a5cfe7fdf0a793eef5be25fa4104f0cf579cdc1c2db7db6a7fd`
decompiles the seat builder (`FUN_004da630`, file `0xda630`) and its ten
family painters through `FUN_004e1470` (file `0xe1470`). The builder gates
on seat presence plus a member word, packs occupied seats into a rect
ordinal, and gives each family the wire seat and its own sheet origin.
Batch `ev_0320b6b70226b7780d26dbae5cafe02afd4545a51f5c31265a68547e572be1ef`
decompiles the Live-result control creation region (`FUN_004e5d90`, file
`0xe5d90`) and the Playing setup (`FUN_004ed650`, file `0xed650`).

The 106 reason-P census rows split into three settled groups:

- 70 seat-chrome ids (avatar, nickname text and plate, level, shadow,
  rank, sign, OHM and OHMEFFECT) already have a live painter in
  `screens/paint/playing_chrome.rs::paint_playing_slot_chrome` and
  `paint_playing_avatar_animations`. Their generated reasons now say `R`
  and name the guard for the family. No second port was added.
- 32 chat-bubble ids (eight popup frames, 24 caption lines) already have
  `paint_playing_chat_bubbles` on the live 3012 path. Their reasons now
  say `R` and name `playing_chat_bubble_inks_only_the_speaking_seats_rects`
  and `playing_chat_caption_follows_a_live_3012_line_to_its_seat`.
- Four verdict/arrow ids (`IDC_IMAGE_SPLAY_WINNER`,
  `IDC_IMAGE_SPLAY_CHALLENGER`, `IDC_IMAGE_1P_PLAY_ARROW`,
  `IDC_IMAGE_GAMEOVER_IMAGE`) are reason `X`. A complete image byte sweep
  finds each control code only at its creator: code `0x1B500012` at
  `ev_d52e5b9f4b20da3e210d2291c4349a6c257575a8048a50ec869fd25f9329c24c`,
  `0x1B500013` at
  `ev_3bedee551807c67e5645ff9229290370c5c5a347ab5445150f5cdad8e11d60da`,
  `0x1B500014` at
  `ev_6249d7845de3b9f4aeefae23659298e540c06e7d2f6be30bdd7d1eb1f3a88077`,
  `0x1B500016` at
  `ev_06bff9ec85ebae2f6d3101041f37700bad523a142cd66bd0ab6486227e4f2dfe`.
  Batch `ev_f2e121a7a5093f2c2a5ee6c220aeb5ea90a5d4f14f2ac85abf997ad3f28a79da`
  decompiles the destructor (`FUN_004d9070`, file `0xd9070`): the stored
  pointers at `+0x7b4`, `+0x7b8`, `+0x7c4` and `+0x7c8` are released there,
  and no other consumer reads those fields. The controls are created with
  coordinates and never shown; the visible result banner comes from the
  separate verdict fill at file `0xc3120` (`docs/claims.md` B36). Next
  evidence step: a stopped-state watch at `0x4e66c8`/`0x4ee081` in a full
  Playing session; keep these dead unless a show call appears.

The chat-bubble frame guard was mutation-proved in this lane: replacing
`POPUP_FRAME_DX` in `playing_chrome.rs` with its opposite sign left the
frame at a different rect and the guard failed (`scripts/mutate.sh` exit
101, log `~/scratch/paint-p-mutate.log`).
