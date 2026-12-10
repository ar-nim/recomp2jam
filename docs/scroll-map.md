# Playing scroll map — note-row y from song time (7.55) — PINNED

The note-row scroll map: how the 7.55 client turns `(onset, now)` into
a pixel y on the highway. Closes `docs/bnd-audit.md` 32 and the
audit-32 arm of the PLAYING.COMP parity row (`docs/parity/playing.md`),
child of map #66 (#106).

Version pin: `AngelO2Jam.exe` == `OTwo.exe`, 5,029,888 bytes,
SHA-256 `83a04541…72c823b`. VA = file offset + `0x400000`.

Method: read-only byte walks over the installed exe (r2/objdump slices
in git-ignored `~/scratch/scroll106/`, LE32 reference scans). No
disassembly or decompiled code is reproduced; behavior is described in
our own words. One dossier pass per the ADR-0009 stop rule; the shape
came back unambiguous, so no rig session was spent.

## Answer first — the map

Constant-velocity linear, integer, per-lane speed factor:

```
y = 480 - (onset_ms - now_ms) * speed[lane] + (lane_height[lane] - 6)
```

- `480` (`0x1e0`) is the judgement-row y: every note arm loads
  `mov $0x1e0` and subtracts the scrolled distance.
- `now_ms` is the integer song clock, global `0x791d70`
  (file `0x391d70`), written once per refresh by a float→int
  conversion (fistp) off the float song clock at VA `0x56ea52`
  (file `0x16ea52`).
- `speed[lane]` is a per-lane integer constant, table `0x791d54`
  (7 dwords, file `0x391d54`), copied from the per-lane geometry
  table at play-object `+0x10` by the init loop at
  VAs `0x56ea7c`–`0x56ea80` (file `0x16ea7c`–`0x16ea80`).
- `lane_height[lane] - 6` is the per-lane head-height offset, table
  `0x791d38` (file `0x391d38`), computed as table `0x791d14` minus 6
  at VAs `0x56eaea`–`0x56eaf7` (file `0x16eaea`–`0x16eaf7`).
- A note with `y < 0` is not drawn (the `js` skip at VA `0x56e1f3`);
  the draw helper re-clips against the bottom band
  (`480 - y < 7` at VAs `0x56ed4e`–`0x56ed66`). This is the item-driven
  y-band culling of claim B26, not an easing step.

The same multiply appears in every note arm of the draw dispatcher:
heads (VAs `0x56e1cb`–`0x56e1f0`), long-note tail ends
(VAs `0x56e247`–`0x56e29a`), and the second note-type variant
(VAs `0x56e33e`–`0x56e3d3`). A scalar variant of one arm multiplies by
the single global `0x791d34` (file `0x391d34`) instead of the per-lane
table — `0x791d34` is the play object's float `+0xc` times 2.0,
rounded (VAs `0x56eb03`–`0x56eb14`) — and is linear in the same way
(VAs `0x56e99b`–`0x56e9b2`).

## Where it lives

- The y computation and the table init live in one event handler,
  function VA `0x56e170` (file `0x16e170`), registered into the play
  object's `+0xa14` callback slot at VA `0x570323`
  (file `0x170323`). The sequencer district invokes that slot with
  message `0xc` / `0xb` (VAs `0x575df1` / `0x575e71`), i.e. the
  speed/offset tables are refreshed on play events (song start, mode
  change), not per frame.
- The note-draw helper (claim A34's `note_draw` parent, VA `0x56eca0`,
  record read at VA `0x56ede0`, blit `0x56b730`) receives y as an
  argument and contains no FPU instructions: the whole draw dispatcher
  is integer code.

## Negative result — no easing, no stepped table

- No floating-point unit instruction occurs anywhere in the
  note-row y path or the note draw; there is no easing curve, no
  sine/square table, no frame-fraction math.
- The only time-keyed value lookups in the play district are the two
  list walkers at VAs `0x57a0f0` and `0x57a240`. Both walk a keyed
  node list and return a float from the matching node to the
  sequencer/BGA callback path (the `+0xa14` messages above); neither
  feeds a note-row y. The note-row map is closed-form linear.

## Speed-code provenance — PINNED (scroll-speed lane, #1320 item 1)

The per-lane rate's seed is the room speed code, resolved statically:

- Setter `FUN_00570a70` (VA `0x570a70`, file `0x170a70`,
  ev_ccec9252f5f56ade8137c6ea19fde02e8fdd6a88fed81f2e43e6999951982f68)
  writes the speed float at play-object `+0xc` per code: 0→0.5, 1→1.0,
  2→1.5, 3→2.0, 4→2.5, 5→3.0, 6→3.5, 7→4.0, 8→4.5, 9→5.0, 10→6.0
  (the same code→label chain as `docs/room-enums.md`). Code 11 (XR)
  picks a fresh float per lane from {1.0, 1.5, 2.0, 2.5, 3.0} by tick
  count and rand, then leaves the scalar at 1.0; codes above 11 have
  no case. Each lane slot at `+0x10 + lane*4` receives
  `trunc(speed_float * 2.0)` (double 2.0 at VA `0x6458b8`,
  ev_56736dd38bff30d820c39f72b4c27b5e476d597ce5730ac41193a88e3afde831;
  assembly ev_836c5a37d4ce6a22a60bece53690066f43bbf0f193b86093a7959b56728d75e4):
  rates 1,2,3,4,5,6,7,8,9,10,12 px per tick. The setter also stores
  `trunc(speed * 384)` at `+0x2c` and `trunc(speed * 96)` at `+0x30`
  (constants at VAs `0x64dc60` / `0x644758`, ev_af1f6ce7… /
  ev_2ec530aa…); no note-row reader of those two fields is pinned.
- The song-load attach `FUN_005702b0` (file `0x1702b0`, assembly
  ev_efb4ef23d5be25405fa8d608b1c1d451b57afe09a4718d9c474a16083378f67b)
  feeds the setter from the global speed byte at `0x7789e9` when the
  game-mode byte is 0 (normal), installs the dispatcher, and stores
  the scan window `ceil(240.0 / speed_float)` ticks at sequencer
  `+0x880` with 0 behind at `+0x884` (double 240.0 at VA `0x64dc48`,
  ev_a9f69a57916af498437e66daad2dcd5730eab337a8520bfd6987d27d84cbc4d2).
- The note scan `FUN_00577920` (file `0x177920`,
  ev_9bb159687b170b59d910b5e300267add827fbdb3abd636e3e6a360c2a2226155)
  dispatches a record only while its tick field is below
  `now + window` and at or after `now`. The record's compared field
  is its tick (node +8/+8 from the decoder struct: sample flags,
  ms, tick), and the dispatcher refresh arm's clock is the
  time-map's tick output — so the scroll unit is the 192nd-note
  tick, not the millisecond. Travel time is `240/speed` ticks
  (480 px at `trunc(2*speed)` px/tick), i.e. BPM-relative.
- Documented contradiction kept open: the matched-session brief
  claimed speed byte 3 = X3.5, but both exe tables (setter floats and
  the room label chain) pin 3→2.0/X2 and 6→3.5/X3.5; the exe
  reference frame's own strip caption reads X1. The exe tables rule;
  the shots staging (`PLAYING_SONG.speed = 3`, commented X3.5) is a
  pre-existing staging mismatch, not retuned here.

## Consequence for the shell

The shell's `y_for_onset` (`crates/o2jam-shell/src/playing.rs`)
— `y = line_y - ahead * (line_y / lookahead)`, shared by notes and
tail beams — is the same shape: constant velocity, y(onset == now) at
the judgement row, linear in `ahead`. The linear map survives as
EXE-truth.

Update (scroll-speed lane): with a room speed code and the chart
tempo map staged on the play state, the shell now rides the exe
tick rule itself — `y = line_y - (Δticks * trunc(2*speed) + 6) *
line_y / 480`, culled outside the `ceil(240/speed)` tick window —
through `PlayingView::y_at`, shared by falling notes and long-note
tails. The sub-tick height term `round(frac(now) * rate + 0.5)`
sits at 0 (the shell clock is integral ms; at most `rate` exe px).
Without a staged code/tempo the legacy 2000 ms window still runs
(synthetic charts). The exe judgement row `480` vs the staged
receptor row remains the separate scale arm above.

Follow-up per the ticket's guard plan (not this ticket): a
`y_for_onset` characterization guard (constant velocity over the
pinned table row) rides a follow-up shell note in the PLAYING.COMP
parity row.

## Confidence

High for shape (constant-velocity linear, per-lane integer speed,
judgement row 480, culled when y < 0): every note arm in the only
draw dispatcher computes the same closed-form expression, and the
negative sweep found no competing writer. High for the speed
constants' provenance as of the scroll-speed lane: the setter,
attach, and both double constants are pinned above with evidence
ids; the XR per-lane random draw stays OPEN (unstageable
statically), as does any reader of the `+0x2c`/`+0x30` scalar rates.

## Caption/position split in the matched capture (2026-12-10)

Staging the matched pick at the capture caption's speed (X1, code 1)
regressed the matched cells (0_0 1.90->3.73, 0_1 1.80->2.77, 0_2
3.56->4.48); the capture's note positions match code 3 (X2). The
caption at (487,579) and the note rows disagree inside the reference
frame itself. The rendered oracle governs positions (staging stays
code 3); which word the strip speed label reads (the tally caption's
own source, not the pick word) is the next statics step.
