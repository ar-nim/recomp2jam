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

Six reason-C rows stay OPEN, with the next evidence step explicit:
`KEYDOWN`/`3KEYDOWN` (the shell stages the exe-unnamed `KeydownImage.ojs`
instead of `KeyDownImage_{7,3}Key_Left.ojs`; next: stage the real bodies
from `FUN_004e7420` file `0xe7420` and `FUN_004e7850` case 10),
`NOTEJAM`/`NOTEJAMNUM` (the gauge writes procedural digits in place of
`Note_Jam.ojs`/`Note_JamNum.ojs`; next: pin their frame writer), `NOTE_LNCOMBO`
(next: pin the long-combo plate writer), and `SYNC_DISPLAY` (`0x1B400015`
has no writer literal in the image; next: a stopped-state watch for the
text control before claiming it dead). No family was relabelled X: none
of the C rows has a dead-code proof.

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
