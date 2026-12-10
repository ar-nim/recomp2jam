# Playing digit frames (7.55) — setter trace for codes `0x1B500088`–`0x1B500092`

Version pin: `AngelO2Jam.exe` 5,029,888 B, SHA-256 `83a04541…72c823b`
(twin `OTwo.exe`). VA = file + `0x400000`. Dossier:
`extracted/rea-playing-digits-dossier.json` (`rea-dossier-bundle-v1`,
REA 6.8.0 Ghidra 12.1.2 provider + objdump 2.47 slices + python3
scans). Method per ADR-0009 (static sweep; rig capture pair named as
the next step where the sweep left an OPEN). Own words only — no
disassembly is reproduced.

## 1. Which controls are the digits

`ControlList_Playing.txt` (Playing1.opi table entry 632) names the run:

| Code | IDC | Art |
|---|---|---|
| `0x1B500088`–`0x1B50008B` | `NOTECOMBONUM1`–`4` | `_Note_ComboNum.ojt` |
| `0x1B50008C` | `NOTE_LNCOMBO` | `_Note_LongCombo.ojt` |
| `0x1B50008D` | `NOTE_LNCOMBONUM_EFFECT` | `Note_LongComboNum_Effect.ojt` |
| `0x1B50008E`–`0x1B500091` | `NOTE_LNCOMBONUM1`–`4` | `_Note_LongComboNum.ojt` |
| `0x1B500092` | `NOTEJAMNUM` | `Note_JamNum.ojs` |

The `_` arts resolve stage-numbered: the exe strips the `_` and
rebuilds the stem (`%s%d.ojt`, `%s%d_%d.ojt`; stems `Note_LongComboNum`
VA `0x64b130`, `Note_LongCombo` VA `0x64b144`, formats VA
`0x64b154`/`0x64b128`; consumed at VA `0x4e8142`–`0x4e81fe`, twins
`0x4ee8f4`, `0x4f2c72`). Dossier `ev_4ce1dfea…`.

These entries carry no `.bnd` rects (negative bind walk), so the
controls stage at `(0,0)` and everything on screen is runtime-written.
The class is the plain image arm: factory `0x48B2D0` masks
`code & 0xFF0000`; the `0x500000` arm (VA `0x48b554`) constructs a
`0x60`-byte `CCImageBox` (ctor `0x50a820` installs
`CCImageBox::vftable`, dossier `ev_c1683efb…`).

## 2. Who writes the digits

Whole-image dword scan: **zero** occurrences of `0x1B500088`–`92` as
immediates (`ev_16334cd7…`). Sibling codes (`0x1B500071` file
`0xdc822`, `0x74`, `0x7B`, `0x81`/`0x82`/`0x85`, `0xD2` files
`0xe7525`–`0xe7f8e`) do appear — only the digit run is computed.

The writers live on `CStateNormalPlaying` / `CStateLivePlaying` (RTTI
file `0x27e1dc` / `0x27e2a4`) behind the command switch `0x498bc0`
(dossier `ev_c1f421aa…`): subtract base `0x1420100A`, bound `0x9C`,
byte table VA `0x4996b8`, jump table VA `0x4996ac`, plus explicit
compares `0x14208012`–`0x14208017` and `0x14600053`.

- **Digit writer `0x49f620`** (`ev_98c0210a…`): reads the per-player
  counter — player index byte `+0x60`, stride `0x30`, counter at
  `+0xDC + (+0x5C)·4`; when the counter exceeds 3 and field `+0x16C`
  is nonzero it adds `+0x16C`. Zero-fills a 4-dword bank at `+0xD0`,
  then per digit slot (cursor `+0xF0`, start `+0xCC`, `4 − +0x16C`
  places) stores the digit vector (`+0xC0..+0xC4`) element or 0,
  finds the control by the **computed code `0x1401D088 + slot`**, and
  lays the glyph string: record via `0x49c130` (string table
  `0x77b540`, record stride `0x50`, length byte `+0x42`), reset
  `0x528e20(control, 0, player index)`, per-character glyph mapping
  `0x52e0d0` (table via `0x52dba0`), final layout
  `0x528e20(control, string, player index)`. A null digit clears with
  `0x528e20(control, 0, 0)`.
- **Digit writer `0x49e8d0`** (`ev_53cc3fc9…`): same counter source
  and same code base, but an 8-dword bank at `+0x148`, digit vector
  `+0x68`, gate `+0x144`, and the sibling layout engine
  `0x529230(control, string/player index)`. The two writers are
  alternative builders for the same four controls, selected by mode
  flags `+0x144` / `+0x16C`.
- **Row attribute pass `0x4a1310`** (`ev_33338430…`): for the JAM
  word (code `0x14500087`) and the four digit controls
  (`0x1401D088`+i) writes both attribute dwords `+0x20`/`+0x24`
  (setters `0x409bd0` / `0x409bf0`, single-dword field writes) from
  its argument, and sets animation mode 2 on the jam view
  (`0x42f5a0`); for the 8-control number runs (`0x14200018/0x20/0x64`,
  `0x1440002c`, `0x14600035`) it writes `(argument == 0)`.
- Lookup is `GetByCode 0x48bcf0` (`ev_2398edc5…`): small codes are
  1-based ordinals into the dialog control array (`+0x44`), full
  codes walk the list comparing each control's code via vtable
  `+0xC`.

## 3. The anchor math (what #105 needs)

The digit controls own **13 glyph sub-objects** (array at control
`+0x50`, accessor `0x50dd50`, dossier `ev_26c62727…`) and a view
object (`+0x58`, accessor `0x50dd90`). The layout engines
(`0x528e20` `ev_03aa0c52…`, `0x529230` `ev_6d253f51…`) are the
anchor writers:

- **Layout/hide box**: `SetRect(0x59, 0x3C, 0xD5, 0xD2)` — x 89–213,
  y 60–210 — copied to sub-object 1 at `+0x1FC`; the hidden position
  is `(box.left − 0x5A, box.top − 0x3C)` = `(-1, 0)`. Per-glyph
  offsets come from the glyph table (`0x52dba0`) through
  `0x52e0d0`; flags `+0x74`/`+0x6C` mark content/hidden.
- **Frame selection**: `SetFrame 0x42f870(current, count)` writes
  `+0x164` (current), `+0x148` (count), `+0x168` (rest), clamps, and
  refreshes the staged surface via `0x42fe40` / `0x41e0f0`
  (`ev_863c5ea4…`). Position `0x42ff10(x, y)` writes `+0x18`/`+0x1C`
  (`ev_49d362bc…`).
- Because the controls are unbound, the on-screen digit row is the
  layout box plus the per-frame anchor of the chosen glyph, exactly
  the chain in `docs/ui-draw.md` §5 (destination = view position +
  per-frame anchor) — **no `.bnd` rect and no literal pixel constant
  is involved**; the only numeric anchors in the whole path are the
  layout box `(0x59,0x3C)–(0xD5,0xD2)` and the hide offsets
  `−0x5A`/`−0x3C` inside `0x528e20`/`0x529230`, plus the attribute
  words `+0x20`/`+0x24`.

## 4. Sibling system: bottom-strip big digits (separate)

`0x50d060` (`ev_4df59ba4…`) is the `CPlayingGame` HUD sprite bank
loader, not the digit control writer: it reads stems into fields
`+4`…`+0x24` — `P2P_MaxComboScroe.ojs`, `Buffer.ojs`,
`PlayTimeNum.ojs`, `equalizer_ani.ojs`, `Note_JamNum.ojs`,
`ComboScroe.ojs`, `Scroe.ojs` (VAs `0x64c0b4`–`0x64c11c`). Its
per-frame consumers/anchors stay OPEN.

## 5. OPEN (with the named next step)

1. **Runtime code mapping for the digit run** (`ev_8e44c1c1…`):
   sibling controls are looked up as `0x14500000 | ordinal`; the
   writers compute `0x1401D088 + slot`. Low byte = authoring ordinal
   `0x88`+i; the `0x01D0` mid bytes have no immediate and no traced
   creation arm. Next step: winedbg stopped-state read of the stored
   control codes at the `GetByCode` call sites (VA `0x498e0d` /
   `0x49f7a6`; one stop, queued `x/` reads, popup cleared first), or
   a Ghidra xref pass on the `CCImageBox` code-field writer.
2. **Writer input semantics** (`ev_6a51b2e9…`): which quantity
   (combo count / long-note count / score) feeds counter `+0xDC` per
   mode, and which bank (`+0xD0` vs `+0x148`) maps to which on-screen
   number. Next step: stopped-state reads of banks `+0xD0`/`+0x148`
   and counter `+0xDC` during a rig capture pair (ADR-0009), or
   tracing the producers of commands `0x14208012`–`0x14208017`.

Until OPEN 2 resolves, the shell ticket #105 can place the digit
string at the exe layout box `(0x59,0x3C)–(0xD5,0xD2)` with glyph
offsets from the art (as it already photo-anchors the long-note
digits at (110,304)–(148,315)), replacing the invented
`COMBO_ROW_ABOVE_LINE` anchor with the pinned box + engine offsets.
3. **Anchor-writer chain pinned, pen source still OPEN** (2026-12-11,
   #1322 item 1; EXE 7.55 `83a04541…`, Ghidra 12.2):
   - Layout engine `FUN_00528e20` (VA `0x528e20`, file `0x128e20`;
     batch `ev_6aaf27…`, pseudocode `ev_ad26b45…`, instructions
     `ev_ee69d8de…`) drives the 13 glyph sub-objects. Null string:
     hide write `(slot − 0x5A, slot − 0x3C)` to sub-object 1 at
     `+0x1E4`/`+0x1E8` (the `(-1, 0)` park). Live string: the
     literal `SetRect(0x59, 0x3C, 0xD5, 0xD2)` (instruction stream
     `PUSH 0xD2/0xD5/0x3C/0x59` + indirect `SetRect` at file
     `0x129034`) copied 16 bytes to sub-object 1 `+0x1FC`;
     per-character glyph lookup through the `0x52dba0` table
     (width byte at entry `+4`, art handle at entry `+0x1C`);
     widths `0xF`–`0x12` take a narrow-width arm, every width
     stored by `FUN_005405f0`; then each char's art handle is
     assigned to sub-objects `3+i`. Sub-object 1 position =
     (`GetValueNoAlloc` field `+0x3C` − `0x5A`, field `+0x40` −
     `0x3C`).
   - View sync `FUN_0052b480` (VA `0x52b480`, file `0x12b480`;
     batch `ev_76de70…`, pseudocode `ev_de10d42…`): width-keyed
     slot map (`slot[width] = char` at layout `+0x2040`, width 5
     special-cased) and width→style bits (`0xF→0x18`, `0x10→8`,
     `0x11→0x20`, `0x12→0x10`, OR'd with the `0x40`/`0x80`
     presence flag); handle sync into the 29 view slots.
   - `FUN_005405f0(width, char)` (VA `0x5405f0`, file `0x1405f0`;
     batch `ev_3244db88…`, pseudocode `ev_e2c6a328…`) is a
     width-indexed character store, not a pen accumulator — the
     earlier pen hypothesis is withdrawn.
   - `FUN_0050dc60` is the VS2010 Debug
     `CMFCFilterChunkValueImpl::GetValueNoAlloc` library match
     (batch `ev_76521c…`, pseudocode `ev_329d9703…`): returns
     `this+0x3C`…`this+0x48`.
   - OPEN remainder: the writer of sub-object 1 `+0x3C`/`+0x40`
     (the position source read back minus offsets). Candidates:
     the `0x50f520` art-setter side effect, dialog-init
     constants, or the `0x52e730` frame computation. Next step:
     decompile `0x50f520` + `0x52e730` and read whose write
     lands `+0x3C`/`+0x40` — no pixel port until that writer
     names the first-glyph x.
   - Resolution 2026-12-11 (same exe/toolchain; batch
     `ev_398d2ed9…`, pseudocode `ev_e10dca83…` for `0x50f520`,
     `ev_124f8994…` for `0x52e730`): NEITHER writes `+0x3C`/
     `+0x40`. `FUN_0050f520` (VA `0x50f520`, file `0x10f520`)
     is a text setter — copies the C string (capped 0xFF) to
     `this+0x60`, derives wrap extents `+0x168 = +0x44 − +0x3C`
     and `+0x16C = +0x48 − +0x40` (so `+0x3C`…`+0x48` read as a
     rect here), counts `\n` line breaks at `+0x170`, advances
     a float pen 7.0 (6.5 when the char's low nibble has bit 3)
     with wrap at the `+0x168` width. `FUN_0052e730(handle,
     flags)` (VA `0x52e730`, file `0x12e730`) is a style-indexed
     frame fetcher: slot `base[handle * 0x184 + 0xDC + style *
     4]` over `[ECX+8, ECX+0xC]`, style from flag bits
     (`0x38`→4/6/8/10/2, `0x700`→+0/+10/+0x14/+0x1E,
     `0x40`→+1; low bits 1/2→slots 0/1). No pixel port: the
     `+0x3C`/`+0x40` writer is now narrowed to dialog-init or
     the `0x528e20` caller — decisive experiment is a
     stopped-state read at the position write (file
     `0x129097`–`0x1290AF`) of sub-object 1 `+0x3C`/`+0x40`
     with a live combo string (rig work, not statics).
4. **Bottom-strip two-zeros measurement** (2026-12-11, #1322 item
   1; matched pair `playing-matched-native.png` vs exe ref): ours
   paints two bright zeros — score `0` centered at strip center
   x≈99 (staged `Scroe.ojs` 11x21) plus own-combo `0` at
   `HUD_OWN_COMBO_NATIVE` (105,570) (staged `ComboScroe.ojs`
   7x10; observed bright ink spans ~99–118 with the plate edge)
   — while the ref paints one dim zero at ~113–122 and no bright
   digit. Candidate mapping: (a) the exe hides score at 0
   [score-painter statics needed], (b) own-combo sits ~113 not
   105 [bottom-strip consumer of the `0x50d060` banks needed],
   (c) bright-vs-dim color rule OPEN. The top-digit `"0"`
   from the owner report does not reproduce on this pair: combo
   is 0 in both renders and our big-digit path is zero-guarded
   (`score.combo > 0`), so the top box is empty in both — the
   measured pair needs a struck-combo capture before item 1 can
   close.

## 6. CCNumberCtrl strip painters (pinned 2026-12-11)

Bottom-strip numbers (score, four tier counts, own combo) are sprite digits
painted right-aligned at a table origin; higher digits step left. Pinned on
OTwo.exe 7.55 (sha256 `83a04541…72c823b`, Ghidra 12.2 through REA 6.10.1;
file offset = VA − 0x400000), in our own words:

- **Strip painter (E1)** `FUN_004df5d0` (VA `0x4df5d0`, file `0xdf5d0`;
  instructions `ev_eac00029…`, pseudocode `ev_1d2062af…`) picks one table
  row — row 1 when the word at VA `0x77ee84` is 1 or 2, else row 0 — then
  calls, in order: score (stack dwords `EBP+0x2160` + `EBP+0x2168`,
  surface 0), the four counts (words `EBP+0x214A/4C/4E/50`), and own combo
  (word `EBP+0x2164`, surface 0), each with its row x/y pair.
- **Coordinate table (E2)** at VA `0x67e120` (file `0x27e120`; `ev_a89dbb8e…`),
  96 bytes, row stride `0x30`. Every entry is the ONES-digit blit origin.
  Row 0: score (`0xd0`, `0x23a`), counts (`0x170`, `0x231`), (`0x170`, `0x244`),
  (`0x1b7`, `0x231`), (`0x1b7`, `0x244`), combo (`0x6b`, `0x23d`). Row 1: score
  (`0xd0`, `0x23a`); (`0x16c`, `0x207`), (`0x16c`, `0x21b`), (`0x16c`, `0x22e`),
  (`0x16c`, `0x242`); combo (`0x75`, `0x23d`). Inference: the tier NAME of each
  count slot follows the reference frame layout — COOL and GOOD in the left
  column, BAD and MISS in the right.
- **Score/combo painter (E3)** `FUN_0050d2d0` (VA `0x50d2d0`, file `0x10d2d0`;
  `ev_094f6737…`) and its byte-identical twin `FUN_0050d430` (`ev_fe21883c…`):
  decimal digits least significant first (0 gives one digit 0); digit index
  `i` paints at x + `STRIP[i]`, `STRIP = [0, -0x0B, -0x16, -0x21, -0x2C, -0x37,
  -0x42, -0x4D]`; a digit 1 paints 2 px further right. More than 8 digits
  reads past the ladder (undefined; unreachable for real scores).
- **Count painter (E4)** `FUN_0050d590` (VA `0x50d590`, file `0x10d590`;
  `ev_debe0842…`): same rule with `TIER = [0, -0x07, -0x0E, -0x17]` and a +1
  nudge for digit 1, default surface. Counts are `u16` stack words.
- **Frame select and blit (E5)** `FUN_0041e0f0` (VA `0x41e0f0`; `ev_f69bdd0b…`)
  writes the frame index only below the frame count. Blit `FUN_0041df80`
  (VA `0x41df80`; `ev_4e832241…`) adds a signed 16-bit anchor from an optional
  anchor table (object + `0x120`, stride `0x14`). This lane applies NO record
  anchor: `NotePointNum.ojs` records carry (−4, −4) (digit 1: (−2, −4)), yet
  the reference frame shows glyph boxes at the table origins.
- **Bank loader (E6)** `FUN_0050d060` (VA `0x50d060`, file `0x10d060`;
  `ev_6f54bb04…`) binds seven banks by slot (`ComboScroe.ojs` +4, `Scroe.ojs`
  +8, `Note_JamNum.ojs` +0xC, `equalizer_ani.ojs` +0x10, `PlayTimeNum.ojs`
  +0x14, `Buffer.ojs` +0x18, `P2P_MaxComboScroe.ojs` +0x24). This lane
  changes no bank, color, or colorkey.
- **Reference frame (E7)** `scratch/references-o2jam/playing/exe.png` (800x600):
  the score glyph frame's top-left corner sits at (208, 570) — white core
  columns 212..215 on rows 574..585, black outline at columns 210 and 217 —
  matching `Scroe.ojs` frame 0 blitted at (`0xd0`, `0x23a`).
- **Resolution 2026-12-11 (number-bank research)** One holder
  object (0x28 bytes, `FUN_0050cf30`, global VA `0x768184`) holds
  seven bank pointers; loader `FUN_0050d060` (VA `0x50d060`) fills
  slots via `FUN_0040ced0(slot, name, 2, 1)` — `ComboScroe.ojs` +4,
  `Scroe.ojs` +8, `P2P_MaxComboScroe.ojs` +0x24 among them (batch
  `ev_4201b008d6291869615e41c3209f3ea6636e5e85ecb6218297147150b47c72e7`).
  Strip painter `FUN_004df5d0` sets the holder register for every
  call (`ev_eac00029ed85bc5046daade4693d2832e3e5efa362658fa46cdf707689bfd87c`).
  Each painter loads its own slot before frame select and blit
  (E2): score `FUN_0050d2d0` (VA `0x50d2d0`) holder+8 `Scroe.ojs`
  (`ev_c96cea15…`); counts `FUN_0050d590` (VA `0x50d590`, loads
  VA `0x50d63c`/`0x50d65f`) holder+4 `ComboScroe.ojs`
  (`ev_5e532d2e2c3f8e22ef0265bc292c72e498dd1cb39d981d079e26771ea14585d8`);
  own combo `FUN_0050d430` (VA `0x50d430`, loads VA `0x50d50e`/
  `0x50d533`) holder+0x24 `P2P_MaxComboScroe.ojs`
  (`ev_ffff923ca7c93d2a3791c39bafc82a270bdf1ed51ae183d0d7a6a33e0510eee6`).
  Geometry from `Playing1.opi` (E5): `ComboScroe.ojs` ten 7x10,
  key 0, anchors (0,0); `P2P_MaxComboScroe.ojs` ten 11x18 (digit 1
  is 8 wide), key 0, anchors (0,0); `Scroe.ojs` ten 11x21 key 0.
  Ported ladders match: counts stride 7, digit-1 nudge +1; own
  combo stride 11, nudge +2.
  No color transform exists on the path (E3): only the header
  colorkey word selecting the keyed blit via mode setter
  `FUN_00424100`, a 15-bit to 16-bit key repack on 16-bit
  surfaces, a per-frame source color key, and the final plain or
  keyed blit — no palette, modulation, or alpha arithmetic
  (`ev_78838e40…`, `ev_9fbb8916…`, `ev_ab8c3acd…`). The reference
  tally digits are white `ComboScroe.ojs`; the cyan ramp is
  `NotePointNum.ojs`, never drawn by this strip.
  No gate hides the own combo at zero (E4): the strip painter
  calls it on a straight line (VA `0x4dfa30`..`0x4dfa62`); its
  four callers gate only on screen-surface fields. The dim zero
  at song start is `P2P_MaxComboScroe.ojs` frame 0 at (107, 573).
  Correction: the 2026-12-11 tally port staged `NotePointNum.ojs`
  (cyan 9x9, key `0x7d5f`, record anchors (-4,-4)), which this
  strip never draws.

OPEN:

1. Anchor table population (E5): whether the optional anchor table holds the
   record anchors is unproven.
2. **RESOLVED tally bank identity and its white color**:
   counts draw `ComboScroe.ojs` (holder+4, E2); no color
   transform exists (E3) — see the resolution block above.
3. Mode word source at VA `0x77ee84`: no ported source, so the battle row is
   not selected yet; do not invent a mode.
4. **RESOLVED caller gate for the own-combo digit**: no gate
   at zero (E4); the dim zero is `P2P_MaxComboScroe.ojs` frame 0
   at (107, 573).
5. Clip rect set before the score call (score roll-up width): not ported.
