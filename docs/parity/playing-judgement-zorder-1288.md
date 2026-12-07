# #1288 — Playing judgement word: static exe spec (before any Rust change)

Target: `OTwo.exe` 7.55, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
VA = file offset + `0x400000`. Tool: REA 6.10.1 / Ghidra 12.2 (x86, PE);
image bound from `/home/arnim/scratch/run-full/OTwo.exe` (hash re-checked).
Every claim below is from a decompiled/instruction read; evidence ids are
included. This is the spec the Rust port must follow. No pixels were used
as an oracle; the wave-60 centre `(126,368)` is only a place label.

## 1. The judgement paint arm is `FUN_004deec0` (VA `0x4deec0`, file `0xdeec0`)

- It reads a per-lane word at `param_1 + 0xb58 + lane*2`, where lane is
  `0..7` (`local_3c` loop bound `4..7` from mode; the tier word itself is
  a `u16`). Values `1,2,3,4` map to control ordinals `0x11,0x12,0x13,0x14`
  (MISS, BAD, GOOD, COOL). `0` means no word. Instruction reads at
  `0x4df409`, `0x4df40f`, `0x4df41c`, `0x4df425`, `0x4df438`, and the
  tier-to-ordinal stores at `0x4df304`/`0x4df320`/`0x4df41c`/`0x4df438`.
  Evidence `ev_e7b6a2f61a5617af3fe2dd8f241c3af76c59509c62854996c8da94805df3e5cd`,
  `ev_89fc6f793af9881bbd630a0fef1d8d9073c688b64f37ea71e8e145f17d5a5bab`.
- Those ordinals are the four Playing controls `0x1B500082..85`
  (`_Note_Miss.ojt`, `_Note_Bad.ojt`, `_Note_Good.ojt`, `_Note_Cool.ojt`).
  The ordinal mapping is pinned by `FUN_004e7850` (VA `0x4e7850`):
  case 17 writes code `0x1b500082`, case 20 writes `0x1b500085`, at
  control-array stride `0x11c` and cache `+0x53c/+0x6dc + ordinal*4`.
  Evidence `ev_66ebc771ad79375b155128caf30f99c223a1c3cf6f5d3f655f6b45cee3a63ecc`.
  Archive data confirms the ids and names (`Playing1.opi` control list,
  data side, not an exe claim).
- Each frame, before arming, it hides **all four** judgement controls:
  loop `0x4df449..0x4df49f` selects `param_1[ordinal*4]` (or
  `game+0x5b4 + ordinal*4` when game `+0x514 != 0`) via
  `FUN_0050dd90` (VA `0x50dd90`, returns the control's view object at
  `+0x58`) and calls `FUN_0042f4f0` (VA `0x4f2f4f0`) on each. That
  function clears the view's active flag `+0x15c` and resets the frame.
  Evidence `ev_e7b6a2f61a5617af3fe2dd8f241c3af76c59509c62854996c8da94805df3e5cd`,
  `ev_249d61b7377fbd1b79e872f4ca6fefd143fdb6e6131f7e9586c7e39ad7e4f848`.
- It then selects the single rated ordinal and reads the view layer at
  `+0x14` (`FUN_004300f0`, VA `0x4300f0`). Layer 3 is the `.ojt` arm:
  `FUN_0042fcd0` (VA `0x42fcd0`) sets `+0x14 = 3` when `CCImageBox::Draw`
  sees an `.ojt` stem. For layer 3 the judgement arm takes the image
  object at view `+0xc` (`FUN_0042fed0`, VA `0x42fed0`) and calls
  `FUN_0042ea30` (VA `0x42ea30`) with the float `0.5` (`0x3f000000`
  at `0x4df4c1`): that function rewrites the object's uniform scale
  fields `+0x2c/+0x30/+0x34` to 0.5 and calls `FUN_0042e9d0`; those
  fields feed the transform scale in `FUN_0042e580` → `FUN_00431550`.
  So the exe draws the `.ojt` judgement word at **half the source frame
  size**, not at full size and not by alpha. For any other layer it
  leaves scale alone. Evidence
  `ev_e7b6a2f61a5617af3fe2dd8f241c3af76c59509c62854996c8da94805df3e5cd`,
  `ev_4c7eadd2cd8137ea2fc34b1e3fa1e03f766567437994ad3fab62a4a7f7b9a868`,
  `ev_cc11f75d813746ebc16d1acbc5709c47b4ee0b0cc4b460e66ea6e356761c78a4`,
  `ev_b5a7a364dbbb9abba9c363538ee50a62a6810c66028e6ffa09846f975934aaf3`.
- Finally it arms the selected control's animation with
  `FUN_0042f400` (VA `0x42f400`) using `(step, period) = (0x32,0x1e)`
  for layer 3 and `(1,0x1e)` otherwise. `FUN_0042f400` writes step to
  `+0x150`, period to `+0x140`, restarts at `+0x168`, and marks the
  view active at `+0x15c`; `FUN_0042f040` (VA `0x42f040`) advances
  frames/draws. Evidence
  `ev_249d61b7377fbd1b79e872f4ca6fefd143fdb6e6131f7e9586c7e39ad7e4f848`,
  `ev_597074422ae64fc31707d88feede492f05242c7f026756c86d976c82febcbf24`.
  The judgement arm contains no alpha/blend constant and no band clip:
  the only view change is the 0.5 scale and the animation fields.

## 2. Rect / extent of the sprite

- `.ojt` layer 3 draw goes through `FUN_0042fff0` (VA `0x42fff0`), which
  selects the current frame, then `FUN_0042ebc0` (VA `0x42ebc0`) computes
  the translation from the **current frame record**: signed i16 anchor
  at record `+0/+2` and `u16` width/height at `+4/+6`, record stride
  `0x14`, plus the view position (`+0x18/+0x1c`) and the 800x600 centre
  constants `400`/`300`. Evidence
  `ev_f278c6e35f0a8be20c9d51ac8f829ad0b00077371c03c6ac4e1adda8a85d9150`,
  `ev_e5593d850463e64dcad186b16e5b4c0552f59f39be19f8a522abcc1853440b35`.
- The four stage-1 bodies in `Playing1.opi` (`Note_Miss1.ojt`,
  `Note_Bad1.ojt`, `Note_Good1.ojt`, `Note_Cool1.ojt`) each carry one
  sprite-55 frame, anchor `(0,0)`, size `128x128`, colorkey `0x0000`.
  Data-side observation (archive bytes), not an exe claim. With the
  exe's 0.5 scale the drawn quad is `64x64`, centred on the pinned
  word centre `(126,368)` used by the wave-60 guard. The visible ink is
  smaller than the quad because the border is colorkey transparent
  (e.g. `Note_Miss1.ojt` non-key x 14..115, y 31..89).
- Clipping: layer 3's callback is the clipped `CDXSprite` path installed
  by `FUN_00424100` (VA `0x424100`) and executed in `FUN_0042b5e0`
  (VA `0x42b5e0`), which clamps the destination to that sprite's stored
  view bounds `+0x4e..+0x51` and drops a blit narrower than 1 px. This
  is a per-sprite clip, **not** a highway band. Evidence
  `ev_4c7eadd2cd8137ea2fc34b1e3fa1e03f766567437994ad3fab62a4a7f7b9a868`,
  `ev_06c9f419f118cfcaa4125a2a9ea86dab6c26320a2f718177c05afab41a9b55c9`.
- The only Playing band clip found is `FUN_004de7e0` (VA `0x4de7e0`):
  when play `+0x17d4` is nonzero it sets a DirectDraw clip rect
  `(0,0)-(0xd1,0x1e0)` on the note sprite bank at `play+0x134c`.
  It is applied to notes, not to judgement controls. Evidence
  `ev_b2de537ad2ee573b924b2fcc4fc17b27218fcc72b5e07528340a71e03931ce4c`
  (caller read) and the `FUN_004de7e0` dossier in this batch (instruction
  `0x4de7f5` `SetRect`, `0x4de7fc`-`0x4de80c` vtable clip calls).

## 3. Frame order relative to the note highway

`FUN_004ef300` (VA `0x4ef300`, one Playing per-frame entry) shows the
order by call address:

1. `0x4ef34c` → `FUN_004de7e0` (VA `0x4de7e0`) → `FUN_00571060`
   (VA `0x571060`) → `FUN_00575d70` (VA `0x575d70`) → `FUN_00577920`
   (VA `0x577920`) → rating dispatcher `FUN_0056e170` (VA `0x56e170`)
   code 5/6 → note head `FUN_0056eca0` (VA `0x56eca0`) / long-note body
   `FUN_0056eea0` (VA `0x56eea0`) → `FUN_0056b730` (VA `0x56b730`).
   These are immediate sprite blits to the same surface. Evidence
   `ev_e92743c6b41c7db3bb0aa80998b50d3916a5c208dfee84271f7dbb0144141607`,
   `ev_975089ba5bdab3a56a05c7eb780b0a9d5e9866e43b51a3ffafb6ac503d60cf24`,
   `ev_300c11ff13c55642f680a7c988fc0a92286d3de52387209e1c84dc614d0f0013`,
   `ev_66ebc771ad79375b155128caf30f99c223a1c3cf6f5d3f655f6b45cee3a63ecc`,
   `ev_0f759040292ab88f90664bbb33fe8c33b828d8d91f25464c42f03019fd445d27`.
2. `0x4ef3b4` → `FUN_004deec0`: judgement tier is consumed and the one
   rated control is armed (section 1).
3. `0x4ef46b`, `0x4ef482`, `0x4ef499`, `0x4ef4e6`, `0x4ef506`,
   `0x4ef52f` → `FUN_0042f040` on the state's staged control layers;
   this is where the armed judgement sprite is actually drawn. Evidence
   `ev_e92743c6b41c7db3bb0aa80998b50d3916a5c208dfee84271f7dbb0144141607`,
   `ev_597074422ae64fc31707d88feede492f05242c7f026756c86d976c82febcbf24`.

Therefore the judgement word is painted **over** the notes in the same
frame. It does not draw under them; it is not clipped to the highway;
it is not alpha-blended. It stays narrower than a full-size word because
the exe halves the `.ojt` sprite's scale, and notes ink anywhere outside
that 64x64 quad and through its colorkey pixels. The same order appears
in the sibling per-frame entries `FUN_004e9030` (VA `0x4e9030`),
`FUN_004e96e0` (VA `0x4e96e0`) and `FUN_004f1ca0` (VA `0x4f1ca0`), all
of which call `FUN_004de7e0` then `FUN_004deec0`.

## What the existing guard pins (and what it does not)

`live_judgement_word_inks_the_pinned_centre_with_the_rated_tier_from_boot`
in `crates/recomp2jam/src/live_playing_shell_legs.rs` replaces the four
word bodies with synthetic marker sprites and asserts one pixel at
`(126,368)` after a rated strike. It pins the centre and tier choice only.
It stages markers through `PlaySkin::with_judgement_word`, so it cannot
see the real body's 128x128 extent, the 0.5 scale, or note ink around the
word. That is why the guard can stay green while the real sprite occludes
the highway.

## OPEN

- Which of the six `FUN_0042f040` call sites in `FUN_004ef300` owns layer 3
  is not resolved by this read; the arm and the draw order are resolved
  regardless. Next evidence step: stopped-state watch of view `+0x14`
  on the four judgement controls during a live strike.
- The frame-setter that assigns tier values 1/2/3/4 to `play+0xb58+lane*2`
  is still OPEN (the consumer is pinned here).

## Guard and mutation (run, not reasoned)

- `playing::live_play_tests::judgement_word_uses_the_exe_half_scale_and_keeps_its_centre`
  pins the constant `(1,2)` and the scaled quad
  `(94,336,64,64)` for the 128x128 stage-1 body at centre `(126,368)`.
- `live_playing_shell_legs::tests::live_judgement_word_leaves_note_ink_outside_the_half_size_word`
  is the tier-3 live guard: boot -> Playing -> `load_chart` ->
  `strike_at` -> `paint_action_layers` -> `paint_judgement_word`.
  Solid 128x128 word marker and lane-3 note head marker; the note at
  `(68,368)` must keep green ink outside the scaled word quad while
  the pinned centre keeps word ink. Before the fix it failed with
  `left: 0x00FF0000, right: 0x0000FF00` at the note probe. After the fix
  it passes.
- Mutation `JUDGEMENT_WORD_SCALE (1,2) -> (1,1)` via `scripts/mutate.sh`
  made both guards fail with assertion exits (not compile errors):
  `left: (1,1), right: (1,2)` and `left: 0x00FF0000, right: 0x0000FF00`;
  `MUTATION RED`, exit 101. Log: `~/scratch/bug-judgement-zorder-1288/mutate-half-scale.log`.
