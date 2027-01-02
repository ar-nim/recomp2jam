# Result-screen anchors — `CStateResult` numbers and verdict (7.55) — PINNED

Where the 7.55 result screen paints score, max-combo, the
COOL/GOOD/BAD/MISS counts, per-member rows, and the WIN/LOSE verdict.
Un-blocks painting result digits at true positions (`docs/bnd-audit.md`
13 and the retired `(16,16)/(16,32)/(16,48)` anchors in
`crates/o2jam-shell/src/screens/paint.rs`).

Version pin: `AngelO2Jam.exe` == `OTwo.exe`, 5,029,888 bytes,
SHA-256 `83a04541…72c823b`; `Interface1.opi` 75,100,702 B;
`Playing1.opi` 221,737,026 B. VA = file offset + `0x400000`.

Method: read-only byte walks over the installed exe and archives (RTTI
chain, sprite headers, `.bnd` rects, LE32 reference scans), plus the
local headless-Ghidra project `extracted/ghidra-4015-work/proj4015`
opened read-only by a standalone dump reader
(`extracted/ghidra-cresult/DumpCResult.java`; decompiler scratch and
objdump slices stay git-ignored in `extracted/`). No disassembly or
decompiled code is reproduced; behavior is described in our own words.

Dossier: `extracted/rea-cresult-anchors-dossier.json`
(re-filed 2026-11-12 by owner ticket #86 after the 2026-11-11 merge
clobber — `docs/recovery-disposition.md`; the re-filed bundle pins
the digit-cell font binding, 6 records, ids are sha256 of
`rea-cresult-anchors|title|summary`; the geometry/verdict/mount claim
rows of the lost 11-record bundle stay pinned by their offsets above
and were not re-opened by the loss).

## Answer first — the anchors

| Field | Anchor | Evidence |
|---|---|---|
| COOL | text `%5d` at (151, 125), Arial white, value u16 `0x77ee42` | `ev_615e034c…` |
| GOOD | text `%5d` at (240, 125), value `0x77ee44` | `ev_615e034c…` |
| BAD | text `%3d` at (337, 125), value `0x77ee46` | `ev_615e034c…` |
| MISS | text `%3d` at (426, 125), value `0x77ee48` | `ev_615e034c…` |
| MAX COMBO | text `%4d` at (505, 130), value `0x77ee5c` | `ev_615e034c…` |
| JAM COMBO | text `%4d` at (596, 130), value `0x77ee4c` | `ev_615e034c…` |
| Life readout | digit-sprite cells, 24 px pitch, last cell x=460, y=77, digit 1 kerned +5; font = `PointNum.ojs` (`this+0x10d10`) | `ev_615e034c…`, `ev_48c71a81…` |
| TOTAL GEM readout | text `%8d` at (605, 533), value `0x77cd2c` (self record `+0x2c`), not played points | `ev_615e034c…`; live bands below |
| Bottom counter | digit-sprite cells, 24 px pitch, last cell x=176, y=536; font = `Result_NumFont_Blue.ojs` (`this+0x10d0c`) | `ev_615e034c…`, `ev_63391623…` |
| Per-member rows | rank x=91, name x=128, COOL/GOOD/BAD/MISS x=230, combo pair x=416, score x=530, bonus x=626, speed x=685; 22 px row pitch | `ev_88c3ca31…` |
| WIN/LOSE verdict | `Result_WinLose.ojs` frames 0–3 at y=190; frame picked in `FUN_004c3120` | `ev_38f32576…`, `ev_bb4e402e…` |
| Grade plate | `Result_Imgs_Rank.ojs` frame 1–8 at (395, 531) | `ev_c61d99f8…` |

The judgement/combo/speed numbers are **GDI text**, not digit sprites.
Only the life readout, the bottom counter, and the grade plate use
sprite frames. `PointNum.ojs` and `Result_NumFont_Blue.ojs` are mounted
by the builder; the digit-cell FONT BINDING is **PINNED** (#86,
2026-11-12, dossier `rea-cresult-anchors` re-filed): the life-readout
painter (VA `0x4c44c0`, file `0xc44c0`) binds `this+0x10d10` =
`PointNum.ojs`; the bottom-counter painter (VA `0x4c4630`, file
`0xc4630`) binds `this+0x10d0c` = `Result_NumFont_Blue.ojs`, that
body's sole use site image-wide. Both fonts decode ten layers in
digit order (layer *n* is glyph *n*), anchored (0,0). The VALUE
sources (`0x77ee58`+`0x77ee60`, u16 `0x76fc66`) stay OPEN — their
writers are register-held (only absolute reads exist).

## Class identity

Type descriptor `.?AVCStateResult@@` names VA `0x67e0ac`; one complete
object locator at VA `0x667400` references it; the vftable pointer to
that locator sits at file `0x24a220`, so the vftable is VA `0x64a220`
(24 slots). Slots: 4 enter `0x4c1b90`, 5 update `0x4c28e0`, 6 input
pump `0x4c2b20`, 8 keys `0x4c3850`, 10/11 buttons `0x4c2cf0`/`0x4c2ce0`,
16 window messages `0x4c36e0`, 23 net relay `0x4c2f00`. Slot 9
`0x48c570` is inherited from `CStateBase` (vftable `0x647a68`) and
draws every control each frame. (`ev_4c519351…`)

## Mount chain — `FUN_004c2390` (file `0xc2390`)

The builder loads, in order: `StateResult_Top.ojs`,
`StateResult_Bottom.ojs`, `Result_WinLose.ojs` from archive slot 1 into
row objects at `this+0x60[0..2]` (0x170-byte objects, sprite at +4);
`Result_NumFont_Blue.ojs` (archive 1) to `this+0x10d0c`; `PointNum.ojs`
(archive 2 = `Playing1.opi`) to `this+0x10d10`. It creates the GulimChe
8 px font (`this+100`, name string VA `0x64407c`) and Arial 8 px
(`this+0x68`), copies the member table (stride `0x2190`) from
`0x77ee90`, and builds eight avatar slots (`this+0x5c`) plus eight row
objects (`this+0x60[3..10]`), avatars positioned at x=78,
y=316+22·i under a 652×22 clip. All five sprite strings are referenced
only here. (`ev_903b5c6d…`)

Panel bodies, from the archive bytes: Top = one 800×316 image anchored
(0,0); Bottom = one 800×350 image anchored (0,250) — the panels overlap
y=250..316 and Top paints first, so Bottom covers the seam;
`State_Result.ojs` (block entry `0x17100001`) = one 800×600 image at
(0,0). (`ev_0ae116fc…`)

## Enter painter — `FUN_004c1b90` (slot 4)

Calls the builder (only caller, file `0xc1bc7`), shows the background,
BACK (`0x17200005`) and RETRY (`0x17202006`) controls and enables the
buttons, starts result BGM (event `0x13`), computes team ranks
(`FUN_004c49a0`: bucket by team byte `this+0x9d+member·0x2190`, sum
score fields `+0x21c4`+`+0x21cc`, rank bytes into `this+0x10d2c`),
shows the grade plate at frame 0, then runs the fill `FUN_004c3120`
(only caller, file `0xc1cd4`). When the mode word `0x77ee84` is not
2, the web arm reads selector `0x77ee50`: `(selector & 0xffff) == 0`
opens `hot_time.php` (16-bit load at `0x4c1f87`, `MOVZX` at
`0x4c1f94`, `JLE` at `0x4c1f9d`;
ev_1a98a560708b97bbd9611701aa683bcd426af8bd1f502f5f67628f217af83489,
ev_dd45c76b35aa1a22f5b959598c06c92c8d8148d43122ebe823027b9b556554a5,
ev_f73243513b4b30f8a1581b07b0bfa24c726c21c178630934cd06835159b8599c)
and any nonzero low 16-bit word builds `ticket_add.php?USER_INDEX_ID=`. Fresh decompile
`ev_82c48cce5d0796e163b20717b57110f26e2846701623d243d83fe295cd1ad780`
(VA `0x4c1b90`); string pins `ev_c976a11b1b7228b6697d89a5af813fc12f42afd42be26c6105ac4170b0327b46`
(`0x64a284`) and `ev_73cc8e03ee53f8347c2a05563c87648ea18fb9fc7448f7db33402c6ee07b78be`
(`0x64a2d0`). (`ev_9957ce54…`)

## Verdict draw site — `FUN_004c3120`

Runs once from enter. It fetches the background body
(`FUN_0048bcf0(0x17100001)` → `FUN_0050dd90` → `FUN_0042fe90`), then
sets the verdict frame on the WinLose row object `this+0x60[2]`
(register flow read from an anchored slice: both the frame setter
`FUN_0042f870` and the draw `FUN_0042f040` receive that row object;
the background body rides as the composite argument):

- Solo (active/finish member count global `0x778a50` < 2): frame 4.
- Battle (`0x7789e6` == 1, role `0x77ee86` ∈ {1, 2}): my member's
  win-flag byte at `this + myIndex·0x2190 + 0x21d2` → frame 1 (value 1),
  frame 2 (value 2), else frame 3.
- Role 3 draws at frame 0.

After drawing it resets the frame to 0, then calls the top-panel
painter and the row painter, posts net event `0xfca` in battle mode,
and enables retry. (`ev_38f32576…`)

`Result_WinLose.ojs` (colorkey `0x0000`) holds exactly four 65 px
frames: image 0 (100,190) 595×65, image 1 (100,190) 595×65, image 2
(151,190) 498×65, image 3 (126,190) 547×65. With the frame-n-paints-
image-n−1 rule (setter pinned in `paint.rs`): rank-1 team → image 0,
rank-2 → image 1, other → image 2, solo → image 3. (`ev_bb4e402e…`)

## Number positions — top panel (`FUN_004c38a0`, file `0xc38a0`)

Six white Arial fields under the baked `StateResult_Top` headers,
through the text helper `FUN_0042c730` (color `0xffffff`):

- COOL `%5d` ← u16 `0x77ee42` at (151, 125); GOOD `%5d` ← `0x77ee44`
  at (240, 125); BAD `%3d` ← `0x77ee46` at (337, 125); MISS `%3d` ←
  `0x77ee48` at (426, 125).
- MAX COMBO `%4d` ← `0x77ee5c` at (505, 130); JAM COMBO `%4d` ←
  `0x77ee4c` at (596, 130).

Two digit-sprite fields use the frame-select/draw pair
`FUN_0041e0f0`/`FUN_0041df80` over eight fixed cells (24 px pitch,
least-significant digit rightmost, digit 1 shifted +5 px):

- Life readout: value = `0x77ee58 + 0x77ee60`, y=77, last cell x=460
  (cells 292/316/340/364/388/412/436/460).
- Bottom counter: value = `0x76fc66`, y=536, last cell x=176.

TOTAL GEM: `%8d` ← `0x77cd2c` at (605, 533), Arial. Contradiction
recorded (exe is oracle): older notes called this "total score", but
`0x77cd2c` is the self member record base `0x77cd00` plus `0x2c`, the
4018 gem word. The two qualified solo frames show `15527` (frame
`3ea6c481…4df7e4`, 4018 gem `0x3ca7`) and `626` (frame `5f812efe…4f608`,
4018 gem `0x272`) while their C2S 4016 score words differ (`0x1877` /
`0x9cb1`), so the panel field tracks the gem word, not the submitted
score (#421).

Grade: `FUN_004c4dd0` compares score `0x77ee60` against
`this+0x10d14` × 0.30/0.50/0.70/0.80/0.90/0.95 (f64 constants at
`0x64a500/0x644888/0x64a4f8/0x64a4f0/0x64a4e8/0x64a4e0`, read sites
files `0xc50cc`–`0xc53ea`); a max-combo
== note-count−1 comparison (`0x77ee5c` == `0x778a00`−1) promotes grade
6 to 7; equal-to-max scores give 8. Denominator PINNED: the setup path
(call at file `0xc1821`, store at file `0xc1829`) keeps the return of
`FUN_004c22c0` (file `0xc22c0`) in `this+0x10d14` once, before the
builder mounts art — a pure function of the u16 at `0x778a00` (file
`0xc22e5`): `count × 200` base — the feed at files `0xc2316`–`0xc2321`
loads the parked full-count slot (stored at file `0xc22ec`, never the
minus-26 value) into the `imul $0xc8` at file `0xc2319` — plus
`(level+1) × 10` per note over the scored `count−26` split in
25-note jam groups (`sub 0x1a` files `0xc22f2`/`0xc2307`, `div 0x19`
file `0xc22fc`, `imul 0xc8` file `0xc2319`, group bonus files
`0xc234d`/`0xc2350`, remainder file `0xc2375`) — an all-Cool
jam-climb simulation that scores each group with its level, so it sits
above any live all-Cool total (see `grade_max_reference` in
`o2jam-game`). Numerator PINNED: the live played score accumulates per
judgement in the scorer `FUN_00570510` (file `0x170510`) into the
play-time word at game `+0x3980` (sub-object `+0x2160` at `this+0x1820`)
through the adder `FUN_00540a50` (files `0x140a50`–`0x140a66`) — Cool
`200 + 10*X` (files `0x17058f`–`0x1705ab`), Good `100 + 5*X` (files
`0x170609`–`0x170623`), Bad-without-pill `+4` (files `0x17081b`–`0x170826`),
Miss `-10` floored at zero (files `0x170888`–`0x170893`); the hold scan
only feeds the separate bonus word at game `+0x3978` (sub `+0x2158`).
The member sync copies game `+0x3980` into the member slot `+0x2160`
through the setter `FUN_00540810` (files `0x4e0085`–`0x4e0095`); the
global `0x77ee60` is the song-end snapshot of that total. An exhaustive
LE32 scan finds 5 refs to `0x77ee60`, all reads (files `0xc3928`,
`0xc3afd`, `0xdda20`, `0xe9f78`, `0xea369`) — the snapshot store runs
through a register-held pointer, never by absolute address, which is why
the absolute scan stays read-only. Modeled as
`o2jam-game::Score::grade_numerator` (live `Score.points`); grade bands
compare it against `o2jam-game::grade_max_reference`. The grade byte lands in the
per-song/difficulty best table at `0x779814` and shows as the
`Result_Imgs_Rank` frame: eight frames, all anchored (395,531) ==
`State_Result.bnd` rect 7, sizes 35×41 ×2, 39×41 ×4, 38×41, 79×41;
frame n paints image n−1. (`ev_615e034c…`, `ev_c61d99f8…`)

## Number positions — member rows (`FUN_004c3b40`, file `0xc3b40`)

One call per qualifying member from the fill (sites `0xc3579` solo,
`0xc3631` battle). Row base y = 320 + 22·row: judgement text at
317+22·row, nickname at 318+22·row; the member's avatar sprite sits at
316+22·row. Columns, all white Arial (`this+0x68` font) unless noted:

| Column | x | Source |
|---|---|---|
| Rank number `%d` | 91 | `this+0x10d2c+member`; drawn only with 2+ players |
| Nickname (CP949, trimmed while width > `0x64` = 100 px; CMP `0x4c3cc7`/`0x4c3e5c` + JLE) | 128 | record +5, GulimChe font |
| `%5d /%5d /%3d /%3d` | 230 | record +0x2142/+0x2144/+0x2146/+0x2148 — COOL/GOOD/BAD/MISS order |
| `%4d /%4d` | 416 | record +0x215c then +0x214c — MAX COMBO then JAM COMBO order |
| `%8d` | 530 | record +0x2160 + `0x77ee58` |
| `+ %d` | 626 | record +0x2164 |
| Speed `X 0.5`…`X R` | 685 | record +0x2168 through a fixed table |

The per-row portrait object is picked from the eight `this+0x5c` slots
by the byte at record +0x31 and attached before the text draws. The
convention is pinned in the next section — the "avatar id byte" naming
above is a misnomer (the byte is the 4043 seat byte, and the picked
object is a constant, not the member's worn avatar).

## Peer-row portraits — the member→portrait convention (#85, 2026-11-12)

Static re-verification over the local 7.55 copy (read-only; own words,
file offsets; GNU objdump 2.47 slices + python3 3.14 byte scans; no REA
dossier filed, ids below are local-static record ids). The 2026-11-12
pass pins the convention D21 left open and corrects the "avatar id
byte" naming carried by this file and claim D21.

**Pick mechanism (row painter `FUN_004c3b40`).** Per member, the painter
reads the record byte at +0x31, zero-extends it, and uses it as a
1-based, unguarded index into the 8-pointer array at `this+0x5c`
(`mov -0x4(%edx,%eax,4)`, files `0xc3be2`–`0xc3bfe`): byte value 1
picks element 0, value 8 picks element 7, and value 0 would read the
pointer just below the array (no guard exists). The picked object is
stored into the member's row object (`this+0x60[3+member]`) at
`rowobj+0x8` by helper `0x42fd50` (store at file `0x2fd5d`), then the
row draws through `0x42f040`. (`ev_d7951a4cd28ea5705eac06fb0b144622…`)

**What the eight slots hold (builder `FUN_004c2390`).** All eight are
the same image-less sprite subclass (vtable `0x6444d8`, ctor
`0x420b00`) created through the `0x40d100` null-name early-exit path
(files `0xd140`–`0xd148`, `0xd338`–`0xd37c`) — no archive body is ever
loaded into them. Each slot is parameterized only by a constant u16
from the 8-entry table at `this+0x10cec`, pushed through
`0x421610(obj, entry, 22)`: `obj+0x15c = entry`,
`obj+0x15e = trunc(22/100·256) = 56`, `obj+0x160 = 0.22f` (f64
constants 100.0 at `0x644548`, 256.0 at `0x644540`; files
`0x2161c`–`0x21688`). The subclass draw path consumes `+0x15c` as a
paint argument (`mov 0x15c(%ecx),%dx` file `0x2260f`, passed on to
`0x421cf0`). (`ev_62d866b05c807a33d3a6e5870bbe95e9…`)

**The table is mode-selected, not member-selected.** The builder picks
the table by the display mode word `0x415cc0([0x76816c+0x80])` (field
`+0x24`; getter file `0x15d2a`): mode `0xf` writes
`{0x7c02,0x7ee2,0x7be0,0x4f2a,0x37bc,0x1c,0x4d5a,0x5923}` (files
`0xc245d`–`0xc24b8`); mode `0x10` writes
`{0xf802,0xfde2,0xf7e0,0x9e6a,0x6f5c,0x1c,0x9a9a,0xb263}` (files
`0xc24bf`–`0xc251a`); any other mode writes neither (the table keeps
its prior contents). Every member sharing a byte value gets the same
object; no member field beyond +0x31 reaches these slots.
(`ev_ccdb467952bcce38088794a55f94ace7…`)

**The byte doubles as the battle team bucket.** `FUN_004c49a0` reads
the same byte as `this+0x9d + member·0x2190` over the member-table
copy the builder bulk-copied from `0x77ee90` (copy base `this+0x6c`,
since `0x9d − 0x31 = 0x6c` and `0x6c + 8·0x2190 = 0x10cec` lands
exactly on the table above): byte 0 skips the member (file `0xc4a87`),
otherwise bucket `byte − 1` (shift 5) selects one of eight per-team
records at `this+0x10d34` (files `0xc4a70`–`0xc4b20`) and sums the
score dwords at copy-relative `+0x2158`/`+0x2160` per bucket (files
`0xc4b5d`–`0xc4b7a`). (`ev_722e6a83cbc698ac0b62b85baa9ba6bf…`)

**Convention verdict (D21 resolved).** The result painter never joins
member equipment (or any member data) to an avatar figure: the
per-row portrait is the constant, image-less slot object at index
`record+0x31 − 1`, where `+0x31` is the first 4043 `MemberInfo` seat
byte (`docs/relay.md` §10, reader file `0x159dbc` → helper `0x140d40`,
1 B) that `FUN_004c49a0` simultaneously uses as its 1-based team
bucket. "Seat/team byte picks a constant row chip" replaces the
"avatar id byte" naming; a member's worn equipment figure is not read
on this path. Contradiction with the shell (which paints the local
worn figure at row 0, `paint.rs paint_result_avatar`) is documented,
not silently resolved: the exe attaches the constant slot object for
every row including row 0. What the slot object renders (color chip,
gauge, or nothing visible — its body is empty and only `+0x15c/+0x15e`
/`+0x160` carry data) stays OPEN: next step a read of the
`0x6444d8`-vtable draw path (`0x421cf0` family) or one rig capture of
a populated battle row.

## Block rects — `State_Result.bnd` (shell cross-reference)

One section, 7 rects of four u32 coordinates from offset 6. Entry code
low word pairs to rect ordinal (`code & 0xFFF` − 1):

| Rect | Coords | Entry |
|---|---|---|
| 1 | (0,0)-(800,600) | `IDC_BACK_SRESULT_1` `0x17100001` `State_Result.ojs` |
| 2 | (29,316)-(58,406) | `IDC_IMAGE_SRESULT_RANKTAPFIELD` `0x17600002` |
| 3 | (29,406)-(58,496) | `IDC_IMAGE_SRESULT_RESULTTAPFIELD` `0x17600003` |
| 4 | (0,0)-(800,600) | `IDC_IMAGE_SRESULT_RESULTTAP` `0x17500004` `Result_EachResult.ojs` (body 800×350 anchored (0,250)) |
| 5 | (711,569)-(794,593) | `IDC_BUTTON_SRESULT_BACK` `0x17200005` `Result_Back.ojs` |
| 6 | (625,570)-(708,592) | `IDC_BUTTON_SRESULT_RETRY` `0x17202006` `Result_PlayRetry.ojs` |
| 7 | (395,531)-(474,572) | `IDC_IMAGE_SRESULT_RANKINGFIELD` `0x17500007` `Result_Imgs_Rank.ojs` |

Rect coordinates are u32 (not i16); each control paints itself per
frame in the inherited slot-9 draw-all. (`ev_df8e0ca4…`)

## Update and exits (`FUN_004c28e0`, `FUN_004c2cf0`, `FUN_004c2f00`)

Update runs the count-up: ctor `FUN_004c1730` starts counter `state+0x10d20`
at 1, clears settled `state+0x10d28` and stamps `state+0x10d24`; each
>10 ms `FUN_00411ea0` tick (resetting the stamp) adds +1 to the counter,
and only `counter > 0x65` sets settled `state+0x10d28` at `0x4c2ac2` and
enables back/retry via `FUN_004c47a0` (fresh assembly
`ev_47e931ae…`; ctor `ev_d0cebf90…`). Back sends net event `0xfb5`;
retry sends `0xfaa` and is blocked with a waiting-user message (string
VA `0x64a3a0`) while siblings are ready. The relay wraps
`0xfb5`/`0xfaa`/`0xfca`/`0xbbd` for the sender. (`ev_77ce98f1…`)

## OPEN

1. ~~Digit-font binding~~ **PINNED 2026-11-12 (#86)**: the shared
   digit painter bodies (files `0xc44c0`/`0xc4630`) build eight cells
   as `last - 168 ..= last` in 24 px steps and shift digit 1 by +5,
   confirming the geometry from the register flow alone, and the
   binding is now observed, not inferred: painter file `0xc44c0`
   (VA `0x4c44c0`, caller file `0xc395b`, value `0x77ee58+0x77ee60`,
   y=77, last x=460) loads `this+0x10d10` = `PointNum.ojs` for every
   cell (files `0xc45a6`/`0xc45ce`/`0xc45e7`/`0xc460c`); painter file
   `0xc4630` (VA `0x4c4630`, caller file `0xc3a8d`, value u16
   `0x76fc66`, y=536, last x=176) loads `this+0x10d0c` =
   `Result_NumFont_Blue.ojs` (files
   `0xc4716`/`0xc473e`/`0xc4757`/`0xc477c`). Both fonts decode ten
   layers in digit order, anchored (0,0); the pushed frame is the raw
   digit value, not ASCII. What stays OPEN is the VALUE semantics
   (see 3 — the writers are register-held). Shell consequence: both
   fonts stage (`Result_NumFont_Blue.ojs` via the Interface stage
   row; `PointNum.ojs` merged from the Playing archive) and a field
   paints only when a caller stages a resolved value — none is
   invented (`result_digit_fields_stay_unpainted_without_staged_values`,
   `life_readout_paints_pointnum_digits_through_the_pinned_cells`,
   `bottom_counter_paints_numfont_blue_digits_through_the_pinned_cells`).
2. ~~`Result_NumFont_Blue.ojs` use site~~ **CLOSED 2026-11-12 (#86)**:
   mounted at `this+0x10d0c`, its only reader image-wide is the
   bottom-counter painter (VA `0x4c4630`) — full-image disp32 scan,
   `ev_8f5c69ce…`.
3. Stat-name mapping for the globals: COOL/GOOD/BAD/MISS ↔
   `0x77ee42/44/46/48` and MAX/JAM COMBO ↔ `0x77ee5c`/`0x77ee4c` rest
   on column order matching the baked headers (and the 4016 field
   order), not on a proven write site. `0x77ee58` is added to both the
   life readout and each row score; `0x77ee60` feeds the grade chooser
   — PINNED as the played-score snapshot: the scorer `FUN_00570510`
   (file `0x170510`) accumulates per judgement into game `+0x3980`
   (sub `+0x2160`) through the adder `FUN_00540a50` (files
   `0x140a50`–`0x140a66`), the member sync copies game `+0x3980` into
   the member slot `+0x2160` (setter `FUN_00540810`, files
   `0x4e0085`–`0x4e0095`), and the 5 absolute refs to `0x77ee60` are
   all reads (result life-sum file `0xc3928`, grade-arg file `0xc3afd`,
   play-time files `0xdda20` / `0xe9f78`, song-end submit-block file
   `0xea369` inside the `0x4ea240` stat copy) — the snapshot store runs
   through a register-held pointer, so per-judgement accumulation with
   a song-end snapshot (not per tick, not at-submit computation).
   Modeled as `o2jam-game::Score::grade_numerator` with tests; the
   tick only streams Jam/Life via 4014, never this word.
4. Row-record fields `+0x2142`… are painter-relative; the record's
   stride bookkeeping inside the state (0x864×4 = 0x2190 in the call
   sites) is not normalized to a named layout. The row painter
   (file `0xc3b40`) passes them as fixed combined strings —
   `"%5d /%5d /%3d /%3d"` at x=230, `"%4d /%4d"` at x=416,
   `"%8d"` of record `+0x2160` plus the `0x77ee58` global at x=530,
   `"+ %d"` of record `+0x2164` at x=626, the `X 0.5`…`X R` chain of
   record `+0x2168` at x=685, nickname at x=128 (trimmed from the end
   while `FUN_0048c970` width > 100 px; `ev_8ec14800…`, `ev_0cefec5d…`,
   CMP bytes `ev_678b3cad…`), rank `%d` at x=91 only with 2+ players — so the
   columns are closed while the record layout stays OPEN. Shell
   consequence: the row model is `ResultRankRow` (local `Score` on
   row 0 when no 4018 record stands, rank bytes only from the
   `FUN_004c49a0` pass over 4018 records, joined-room names in seat
   order, and every column from the admitted 4018 record when one
   stands; the record-less peer path stays OPEN —
   `result_rows_leave_peer_numbers_unpainted`).
5. Text helper `FUN_0042c730` alignment (left vs right anchor of the x
   argument) not pinned: every call in the top painter (file
   `0xc38a0`), the row painter (file `0xc3b40`), and the width
   wrapper (which selects `%3d`/`%4d`/`%5d`) passes identical
   trailing args `(0, 3, 4)`, and the helper body itself is not
   dumped. Column x values are verified as passed; `paint.rs` keeps
   each passed x as the left edge (existing per-field tests assert
   the pixel left of each anchor stays unpainted).
6. Top/Bottom row objects (`this+0x60[0..1]`) are never drawn by the
   fill (file `0xc3120` issues draws only for the WinLose row object,
   then the top-panel painter and the row painter); the commit call
   `FUN_0042f5a0(1)` after each mount is presumed to register them
   with the per-frame renderer (slot 9, `FUN_00448c570` heritage).
   Mechanism OPEN. Shell consequence: `paint_result_backdrop` stages
   the Top/Bottom bodies ((0,0) and (0,250)) and skips only the frame
   bodies (new `backdrop_keeps_top_and_bottom_panels` test).
7. The `+ %d` bonus column (record +0x2164, `"+ %d"` at x=626 in
   file `0xc3b40`) semantic (long-note bonus? per the 4016 field
   order) OPEN. Unpainted with the rows (see 4).
8. Grade 6→7 promotion compares max combo to note count − 1
   (`0x77ee5c` == `0x778a00`−1); `0x778a00` feeds the max-reference as a
   record count including 26 unscored records (`FUN_004c22c0` subtracts
   `0x1a`, file `0xc22e5`–`0xc2307`) — NARROWED, not closed. The setup
   writers (files `0x4e4c82`/`0x4ebc64`) store `WORD [song+0x28+diff*4]`
   with the difficulty byte `0x7789e7` as index, next to a level byte
   `[song+0x14+diff*2]` (files `0x4e4cf1`/`0x4ebcd0`) — the OJN header
   playable triplets +40/+44/+48 and level bytes +20/+22/+24 at the
   same offsets — so `0x778a00` is the playable lane-note total for the
   selected difficulty (every shipped playable fits the WORD). Stream
   walk over all 14 shipped charts (`parse_ojn_levels` +
   `count_level_notes` in `o2jam-file::ojn`): header totals and
   playable triplets match the walked nonzero payloads 42/42; the
   total-minus-playable autoplay gap ranges 13..2160, event counts
   43..739, measure-0 setup events 0..1, kind-0/1 events 0..3 — no
   slice shows a constant 26. So the 26 are not header events,
   padding, or BGM markers in the file; they are a loader/runtime
   constant taken off the playable total inside `FUN_004c22c0`.
   Which 26 playable notes (edge holds/tails vs first-group padding)
   stays OPEN.
9. `0x10d14` (max-score reference next to the `PointNum.ojs` handle at
   `0x10d10`): PINNED — writer is the setup-path store at file `0xc1829`
   of the `FUN_004c22c0` return (full-word `count × 200` base plus the
   all-Cool jam-climb over the `0x778a00`−26 split, files `0xc22c0`–`0xc2387`); modeled as
   `o2jam-game::grade_max_reference` with tests. Residual: which named
   setup function owns files `0xc1800`–`0xc185f` (it runs before the
   builder, which re-claims `+0x10d10` after this path zeroes it).
11. EXP/point grant written in the Result enter path (`FUN_004c1b90`, file `0xc1b90`): the enter calls the builder, the team-rank routine `FUN_004c49a0`, and the verdict fill `FUN_004c3120`; the web/event-ticket arm (and any character-record write) runs only outside battle mode (`DAT_0077ee84 != 2`). The concrete EXP/point-grant formula and its character-record offset are not settled statically in this pass (the writer runs through register-held pointers, like `0x77ee60`). Next evidence step: decompile `FUN_004c49a0` and trace the member-sync setter `FUN_00540810` (files `0x4e0085`-`0x4e0095`) plus the song-end submit block at file `0xea369` inside `0x4ea240` to pin the grant offset and formula.
10. Role 3 (observer) draws the verdict banner at frame 0 (image 0);
    whether observers really see the rank-1 banner OPEN.

## Verification against `docs/screenshots/reference-result-4x3.png`

Checked 2026-11-07: regenerated `docs/screenshots/result.png`
(scripted walk: solo room, one-note chart, one Cool strike — counts
1/0/0/0, combo 1, 200 points) against the reference photo (battle
2P play: 825/20/0/2, MAX 320, JAM 563, LOSE!, rows Xter/Lujia,
grade C, TOTAL GEM 110371). `cargo test -p o2jam-shell
-p recomp2jam` green (71 passed); no failing test, so no code
change — all deltas below are fixture-data or by-design unpainted.

| Region | Verdict | Note |
|---|---|---|
| Score headers + boxes (Top panel) | PASS | Staged `StateResult_Top.ojs` boxes align with the photo. |
| COOL/GOOD/BAD/MISS at (151/240/337/426, 125) | PASS | GDI numbers paint at the anchors (`result_shot_paints_the_pinned_digits`); values 1/0/0/0 vs 825/20/0/2 are the scripted walk's, not the photo's play. |
| MAX/JAM COMBO at (505/596, 130) | PASS | Same anchor tests; 1/level-0 vs 320/563 by fixture data. |
| SCORE readout, top center (digit-sprite life readout, y=77) | UNPAINTED, values OPEN | The font binds (`PointNum.ojs`, pinned #86) but the value globals `0x77ee58`+`0x77ee60` have register-held writers, so the shell paints the field only when a caller stages a resolved value (`result_digit_fields_stay_unpainted_without_staged_values`). |
| Verdict banner, y=190 band | PASS position | Solo walk paints image 3 at (126,190) ("GOOD!"), photo paints battle-lose "LOSE!" in the same band; frame differs by mode (`solo_shot_paints_the_solo_banner_frame`), not a regression. |
| Local avatar, row-0 slot (78,316) under the 652×22 clip | PASS position | Walked worn figure hangs its visible box at the slot (`result_avatar_paints_at_the_local_row_slot`, `result_avatar_hangs_its_visible_box_at_the_slot`); photo's battle-row portraits ride the member table (OPEN: no staged portrait source). |
| Rank table columns (91/128/230/416/530/626/685, 22 px pitch) | PASS position, solo subset | Walked solo row paints (`YOU`, judgements, combos, score, speed at the pinned columns — `result_shot_paints_the_rank_table_rows`); photo's second wire row has no shell counterpart (per-member tallies stay server-side: `result_rows_leave_peer_numbers_unpainted`). | |
| Grade plate (395,531) | PASS position | Frame 8 ("Perfect", all-Cool max) vs photo's C by play data (`result_shot_paints_the_perfect_grade_plate`). |
| Total score `%8d` at (605,533) | PASS | Paints 200 at the anchor, visible at the left of the TOTAL GEM bar (`total_score_field_paints_at_its_pinned_anchor`). |
| Bottom counter digit cells (y=536) | UNPAINTED, values OPEN | Same as the life readout: font pinned (`Result_NumFont_Blue.ojs`), value global `0x76fc66` OPEN. |
| TOTAL GEM digits | No live value | Bar is staged art; shell carries no gem model, so only the total-score GDI digits overlap it. Residual. |
| RETRY/BACK (rects 5/6) | Staged art present | Buttons paint at the pinned rects; RETRY shows its highlight frame (shared whole-body staging, no button-state model pinned). Observation, not a regression. |

Residuals carried: OPEN 3/4/7 (value/row semantics), gem model, button-state frames.
Nothing invented; unpainted stays unpainted until a value source is
pinned.

## Player-count branch and OPEN verdict sources

`FUN_004c3120` (file `0xc3120`) selects the solo banner (frame 4) when the
mode byte `0x7789e6` is zero and the active/finish member count
`0x778a50` reads below 2 (fresh decompile
`ev_82c48cce5d0796e163b20717b57110f26e2846701623d243d83fe295cd1ad780`).
The count writer is pinned: `FUN_0055f630` increments it once for the
local member and once for each present non-local seat whose
`playing_state` byte is zero (`0x55f813`–`0x55f81b`, `0x55f85e`–`0x55f866`),
`FUN_0055d820` decrements it when a seat leaves outside state 5
(`0x55d98b`–`0x55d994`), and it is zeroed at `0x4b60ae`, `0x4c48c6`,
`0x4c492d` (ev_90a42dce629f72e0569e0b17cc763a25adeeaf893d92e897d12a30893eb3b994,
ev_f7d299d7ae384b74ce779b8d6438c95203f1958faa6cabefc40631a47f56c688,
ev_7bcb43bb38dba619b1a5a09dd4b93ab9eb204029ff9b0c922b86deb52b3ffc42).
The win-flag writer is PINNED (fresh REA): state `+0x21d2` is the
member record's `+0x2166` byte because `FUN_004c2390` copies the
`0x77ee90` table to state `+0x6c`; the 4018 row reader `FUN_005411a0`
stores the wire result byte at record `+0x2166` (`0x54126a`–`0x541279`,
`ev_10a268ee744be856f4b1dc3896dce1de2c6d259ddffc4b7984e6e3fd5bc8f9ce`),
and `FUN_0055fbe0` commits it (`0x55fddf` local copy / `0x55fe66`
direct, `ev_c21d101e1196c040c36def9286875a04aee1aa0d40fed17ba51d8013f57c79d6`).
The four `+0x21d2` loads `0x4c31c7`/`0x4c3209`/`0x4c32fd`/`0x4c3340`
map 1→frame 1, 2→frame 2, else→frame 3; there is no team-total sort.
Our `ScreenGame::result_verdict` reads the local admitted 4018 `result`
byte and feeds `winlose_frame_for` the game mode, active-member count
and role word. Still OPEN: the mode byte mapping (Live -> 1) and the
role word `0x77ee86` feed (whole-image scan finds only reads; the shell
stands in Challenger for an admitted local row). Next evidence step:
paired #378 Result frames plus a stopped-state read of `0x7789e6` and
`0x77ee86` at Result.
