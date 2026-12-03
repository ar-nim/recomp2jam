# #1216 — Playing note-lane and hit-effect paint sites (7.55)

Version pin: `OTwo.exe` 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(Ghidra 12.2, REA 6.10.1). File offset = VA − `0x400000`. Behaviour is
described in our words; no decompiled text is reproduced.

Evidence: batch `ev_cb6196161561a450741841bfb258643ebb307626bcf0990c48974278e2a8ba36`
(`FUN_004dc750`, `FUN_004e7850`, `FUN_004a29c0`, `FUN_004984d0`,
`FUN_0049fe60`, `FUN_004dd290`); jam sweep `ev_43cf5f4000eeebf2457feafceefed9f5577ee3ca8159d5a84876f50367ea9622`;
sweep caller `ev_a135dd36a7dac51f0f56bc36eb59d7629caab434157dd05d21ddeaf62bb19d21`.
Control-code byte scans: `ev_001b9cdf148379772cb44f7d2713f6a33166dd20e1081f8a8b76ea221449a532`
(`0x1450009a`) and `ev_35f25108a591d8f334b6497d9eacf40ec47a94b924c8aa1aa1440b47782864d0`
(`0x14500093`, none).

## Control run read from `Playing1.opi` (data pin, not exe code)

`ControlList_Playing.txt` (archive slot 632) names the run:
`KEYEFFECT1..7` = `0x1B500074..7A` on `Keyeffect1..7.ojs`;
`NOTECLICK1..7` = `0x1B500093..99` on `_Note_Click.ojt`;
`EFFECTJAM1..8` = `0x1B50009A..A1` on `_Playing_Effect_Jam.ojt`;
`EFFECTJAM_NUM1..18` = `0x1B5000A2..B1` on `Playing_Effect_Jam_Num.ojs`;
`OHMEFFECT_1..8` = `0x1B5000B2..B9` on `ohmeffect.ojs`;
`OHM_1..8` = `0x1B5000BA..C1` on `ohm.ojs`;
`LNEFFECT1..7` = `0x1B5000CA..D0` on `LongNote_Effect.ojt`.
The exe's runtime image boxes use the same ordinals under prefix `0x145`.

## Family reads

- **key effect** — `FUN_004dc750` (file `0xdc750`, normal 7-key skin;
  twins `0xdcab0`, `0xdd290`). It builds `Playing_NormalBG%d.ojs`,
  then loops lane 0..6 with control code `0x1B500074 + lane`, formats
  `KeyEffect_7Key%d_%d.ojs` (or the Black variant), fetches the body
  through `FUN_0048b2d0`, and caches the control pointer at
  `state+0x548 + lane*4`. This is the per-lane art binding; the
  per-hit frame advance is the generic image animation, not a literal
  in this function.
- **note click** — `FUN_004e7850` (file `0xe7850`) walks 41 entry
  records of stride `0x11c`. In the in-song arm it strips the leading
  `_` and four-character extension, then resolves `Note_Click` through
  `%s%d_%d.ojt` (stage from `0x7789dc`, variant `rand()%2 + 1`) and
  caches the control at `+0x53c + idx*4` / `+0x6dc + idx*4`. The
  flag-clear arm resolves the bare `Note_Click.oja`. No immediate for
  `0x14500093` exists anywhere in the image (evidence above), so the
  hit-frame writer is the cached pointer's animation, not a code lookup.
- **long-note effect** — the same applier's generic other-extension arm
  formats `%s%d.%s`, so `LongNote_Effect.ojt` becomes the stage-numbered
  body; the flag-clear arm keeps the bare `.oja`. Control ordinals
  `0xCA..0xD0` come from the control list.
- **effect jam** — `FUN_004a29c0` (file `0xa29c0`) is a timed sweep on
  control `0x1450009A`: gates `+0x16c == 1 / +0x178 == 0` (and the
  reverse), a 10 ms timer at `+0x170`, counter `+0x174` stepping to
  `0x30`, rectangle `(0x91 − 3·counter, 0, 0x91, 0x300)`, frame 1 while
  active and frame 0 at counter zero. Its only resolved caller is
  `FUN_00498ab0` (item/shop paint), so this read is *not* evidence for
  the Playing jam trigger. `FUN_0049fe60` (file `0x9fe60`) writes
  `EFFECTJAM_NUM18` frame 0/1 and a text control; also shop context.
- **OHM / OHMEFFECT** — `FUN_004984d0` (file `0x984d0`, item-won state)
  sets `0x145000B5` frame 1 when `DAT_00768b34` is `1` or `0x800`, then
  loops `0x145000B9 + i` for `i = 0..1` and sets animation mode 3. No Playing writer
  for ordinals `0xB2..0xC1` was found in the decompiled inventory.

## Shell state and guards

`o2jam-shell::playing` stages the kit beams, `Note_Click`, `Playing_Effect_Jam`,
and `LongNote_Effect` bodies; `strike_record` stamps one lane on the
same clock the highway paints, and `paint_lane_flash` steps the staged
frames and stops at the frame count. Guards:
`judged_lane_effect_appears_then_expires_on_the_playing_clock`,
`empty_lane_paints_no_hit_effect_while_its_neighbour_flashes`,
`note_click_oja_burst_bypasses_the_white_column`,
`kit_beams_take_priority_over_the_keyeffect_slice`,
`held_note_paints_the_staged_ring_frames`, and
`jam_level_grant_flashes_the_staged_jam_effect`.

## OPEN arms and next evidence step

- Playing jam-effect/NUM trigger and cadence: the only pinned sweep is
  shop-side. Next: xref the cached control pointer for `EFFECTJAM1`
  from the Playing state object, or read the control's frame field in
  a stopped-state Wine run after a jam grant.
- OHM/OHMEFFECT Playing writer: next: search vtable-driven animation
  arms that use the cached pointer array in a Playing-state object,
  then pin the peer slot mapping.
- Per-hit frame-step constant for `NOTECLICK`/`LNEFFECT`: the 45 ms
  step in our shell is the receptor-like stand-in from
  `docs/ui-draw.md`; no exe interval literal was found. Next: a frame
  counter read at `FUN_0042f870` in a stopped-state run.
