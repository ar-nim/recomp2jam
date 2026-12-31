# Create-room click model: toggle faces, gates, and CANCEL

Static-first read of the pinned 7.55 oracle `/home/arnim/scratch/run-full/OTwo.exe`,
5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA 7.1.0 / Ghidra 12.2, image base `0x400000`; `VA = file offset +
0x400000`. Addresses in this note are VAs unless marked `file`. All behaviour
below comes from decompiled code and instruction reads, described in our own
words. No pixels, Wine, Xvfb, or rig state is evidence here.

## Answers in brief

1. **Held pointer shows the third record (1-based record 3, 0-based index 2)
   of a three-record toggle figure.** The press arm of `FUN_004f6a30` for
   control kind `0xb000` calls `FUN_0042f7c0`, which stops the frame animation
   (`+0x15c = 0`) and sets face record `+0x164 = +0x148 + 1`. Style `7` setup
   (`FUN_0042f5a0`) has already decremented `+0x148` from the record count
   (`+0x11c`), so for three records `+0x148 = 2` and held `+0x164 = 3`. The
   paint path `FUN_00417770` → `FUN_00416250` → `FUN_00422660` converts
   `+0x164` to 0-based face index `+0x164 - 1 = 2`. Rest is record `1` and
   hover/second is record `2`.
2. **The four presses edit two sheet bytes and two two-wide radio pairs.**
   NORMAL (`0x2420b004`) writes mode `+0x20e = 0`, disarms LIVE, resets both
   key buttons and key sentinel `+0x20d = 3`, focuses the title edit and marks
   its `+0xcc = 1`. LIVE (`0x2420b005`) mirrors it with `+0x20e = 1`,
   `+0x20d = 3`, `+0xcc = 0`, plus a channel-mode refusal at
   `[0x768358]+0x10410 == 1` that leaves both sentinels alone and zeroes the
   key gates. 3KEY (`0x2420b006`) writes only `+0x20d = 0` and disarms 7KEY;
   7KEY (`0x2420b007`) writes only `+0x20d = 2` and disarms 3KEY, unless
   `DAT_0076fc38 == 4` or `DAT_0077cd20 < 4`, in which case it posts a notice
   and disarms itself (writers and Rust status in §5). A mode press arms the
   key group once via `+0x20`/`+0x24` when `+0x20 == 0`; a key press leaves
   `+0x20e` untouched.
3. **`+0x20`, `+0x24`, `+0x30` are the control gate words of the gate/input
   layout.** `+0x20` gates paint forwarding to child controls
   (`FUN_0050ddf0`, `FUN_0050dea0`); `+0x24` gates hit-test delivery
   (`FUN_00546bc0`) and face-event forwarding (`FUN_005468d0`);
   `+0x30` enables the face queue at `+0x38` (`FUN_00409c30`) and is required
   with `+0x24` for `FUN_005474a0` and for face `500` dispatch
   (`FUN_00547940`/`FUN_005479c0`).
4. **CANCEL (`0x24200003`) has no state precondition.** `FUN_00436360`
   unconditionally posts the close event `FUN_00478c90(100,0,0,0)` and calls
   `FUN_0048ef00()` to focus the room chat edit `0x13300015`. No sheet-mode
   word, sentinel, radio state, or draft is read.

## Evidence index

| Read | Evidence ID |
|---|---|
| Toggle dispatch, open path, lookup, gate getters/setters, radio helper, click model (`0x435aa0`, `0x4351e0`, `0x4337c0`, `0x409b30`, `0x409bd0`, `0x409bf0`, `0x4f6a30`, `0x433af0`, `0x433b60`, `0x5474a0`) | `ev_5b4a063dccf1583caaac964ab77bd6d70b62c3d8f11527c799c83d7c2c6da9a5` |
| Radio toggle and record helpers (`0x4f72b0`, `0x4f72e0`, `0x42f7c0`, `0x42f810`, `0x42f870`, `0x42f9b0`, `0x409b10`, `0x545910`, `0x547940`, `0x5479c0`, `0x4341c0`) | `ev_7979d537fac93f02030cee85883958544b3b8f74ed2779598f6846d1798319f3` |
| Dialog OK/CANCEL dispatch, Esc sender, face-queue setter, title clear, hover setter (`0x436360`, `0x4369b0`, `0x409bb0`, `0x409c30`, `0x435010`, `0x42f400`, `0x42f910`) | `ev_9ff611c68b8344914d97677e70b4bf1466f8f16408f298f7a339c612b44e64c2` |
| Control factory and kind `0xb000` setup, hover/leave handlers, CANCEL chat focus (`0x4329b0`, `0x48a620`, `0x48b2d0`, `0x4f60c0`, `0x4f6fd0`, `0x4f7130`, `0x48ef00`) | `ev_914c96e6ba504efb6721df45cd13af0168035a108d869be7978396a15214f043` |
| Gate getter `+0x24`, style setter, record setters/getters (`0x409b50`, `0x42f5a0`, `0x42f850`, `0x42f780`, `0x42f990`, `0x42fe40`, `0x41e0f0`, `0x42fc10`, `0x5296e0`) | `ev_c4b46a353bbd40b679ab2532cbd1bdbae0adde8199b1912ed84cf9a5ab4bbac2` |
| Record-count wiring, animation step, queue allocator (`0x42f760`, `0x41e140`, `0x42fc70`, `0x42fcd0`, `0x430130`, `0x40a170`, `0x40a2c0`) | `ev_d53a698a5d1fb705eb947b70061c5f7012ddf9651e23221ebe6ad14a5446bda4` |
| Record paint path, animation commit (`0x417770`, `0x4f6e20`) | `ev_4d60a17a1707e5feda077b8a7fe86eb727c9aec0a4c0f6bdc7883ea0d72c2df0` |
| Paint forwarding gated by `+0x20` (`0x50ddb0`, `0x50ddf0`, `0x50dea0`, `0x50dc90`, `0x50dcc0`) | `ev_6c41e5e594fb19f2fa56a868f4709fb33baa4af5b12e4ed6c8a859ee1ead8b66` |
| Hit-test walk, face-event forwarding, other `+0x20`/`+0x24` users (`0x5468d0`, `0x546bc0`, `0x44f8a0`, `0x4b4d30`, `0x50f990`, `0x51f9d0`, `0x41e120`, `0x41e180`) | `ev_736550db548962f38bd4dc2af6fdc0929c7316bcc8eeb4eca2c5a1345acc1ce7` |
| Animation and face-index helpers (`0x422660`, `0x42f580`, `0x42f040`, `0x50dd90`, `0x50dd50`) | `ev_d65e20be9146d65463686df1d8ff916f88aa192beeaef1c7456a73df2f464b56` |
| Input-event pump, control lookup, OK validator, cue sender (`0x4f6760`, `0x48bcf0`, `0x478c90`, `0x409af0`, `0x551870`, `0x4f69f0`) | `ev_d11552f29b55aa47ba8dcd8c672f7646262ddd3eccd3f541494ff932aba7834c`, `ev_28cb72c7dcb5745f0a0cba947bd2873bfc7966fe787ce35531e9837cbdbd34c6`, `ev_b950aefd7b1175e1c8e33e42e439dc4cdb3058cf83ef58a3d38476f6707960e5` |
| Immediate sweeps for `0x24200003` and kind `0xb000`; instruction read of `FUN_004351e0` | `ev_38bcf6c204998821f9bf9180833ae831ffe5f41a073f25890fe79bdbd88f4da1`, `ev_5c29d6f2ef3e9e33e9b51e7f8802e0054900796200a8acd5ec4985e328fe6f8e`, `ev_4bdfbb19a9cf7428c68937a472d6bb0b48c5e97844a8aa1b2ba4c2ea95c3f287` |
| Control-object gate binding (`0x43558b`/`0x435595`, `0x435bd1`/`0x435e58`, `0x5470e5`-`0x547111`, `0x546b41`-`0x546b5d`, `FUN_004f60c0`, `FUN_0050ddf0`, `FUN_0042f7c0`) | `ev_e5ea612eabb15c14a682687faff65d2039cf616994a79b2fcb6f9a69bb64df5d`, `ev_5c1bacb1bfa4d6eecc460ecde2d945e0258d83c74d41210a4ca0897238ac67d5`, `ev_eea183e0998d4f7ca8498ebd88a57873726aeadfc74268fd238d5362d0e70a95`, `ev_b18928c58034f77e6bf5e78318805ea708374a6a349c0a64aae452ac1c675ab2`, `ev_8c1252bd8f705dc868aecc09ed928fa8cbe24b8e439139173ff958d1444fc774`, `ev_a27a85aa2c278bc2909398404cfc18320550d4a1f6fd2b463a9ac56f60f17657`, `ev_9eda475a46985639fd3e42a6929f03d687a80bbd498149ce034c18d5d5f26735` |
| Refusal-word writers (`+0x10410`, `DAT_0076fc38`, `DAT_0077cd20`) and sweeps | `ev_a104f78c6c5c1e5dec99af67c563589f577ac9a8a1edbdaeb2bca7578b7adcc8`, `ev_da123e0885662b381d092f1faaf34b19678738022028c1c718eec2de2faea585`, `ev_5f41bd4098f1566b0a952333ec82665940e8bbca03b113df8a80ccbbd5465bc3`, `ev_0ea35b7106c9a322e87916ae5ebf76ce96791ea9f28b856911d255880f75db06`, `ev_16d2d381f307a1f1875efc86944503a565daa3792ba1644871067ee86c4ae359`, `ev_9ebff835188f8687156ce464e440365dba35e94b962fbc27972b000b1c1a4d84`, `ev_f64a772ecc1d438be3d36e1948347aa3bd34fbbb22c34050464ea2fd28ef8949`, `ev_616621c7f9b5cb319827283706671d1a70d4c4d85c7f7a9be75178b66d7243b2`, `ev_36c2ecd2a34022f8fd7137ac5fc69bd3adb633389637df7a305e0333d45bc5ca`, `ev_8f8c6531b5df7cf21174d3d19362f8bf280b14da3666318bfec4c5c19f459e8c` |

## 1. Which record shows while the pointer is held

**Control kind and style.** The toggle buttons are control kind `0xb000`
(factory cases in `FUN_004329b0`, `FUN_0048a620`, `FUN_0048b2d0`; 0x184-byte
object constructed by `FUN_005296e0`). Control setup `FUN_004f60c0` maps kind
`0xb000` to style `7` through `FUN_0042f5a0(7)`. `FUN_0042fc10` (style 2
constructor for kind `0xb000` via `FUN_00430130`) sets `+0x14 = 2`, `+0x16 =
2`, and copies the record count at `+0x11c` (read by `FUN_0041e140`) into
`+0x148` through `FUN_0042f760`.

**Style-7 record setup (`FUN_0042f5a0`).** It writes `+0x154 = 7`, sets the
rest record `+0x168 = 1`, copies it to current record `+0x164 = 1`, and
decrements `+0x148` by one when nonzero. With a three-record figure
(`+0x11c = 3`), `+0x148` becomes `2`.

**Record selection is 1-based.** `FUN_00417770` reads the current face record
`+0x164` via `FUN_0042f990` and the style `+0x14` via `FUN_004300f0`. For
style `2` it resolves the face id at `+0x8` (`FUN_0042feb0`) and calls
`FUN_00416250`. That function treats `+0x164 == 0` as "use the stored
0-based record `+0x134`"; a nonzero `+0x164` is decremented by one and used to
index the face-id array at `+0x124` through `FUN_00422660`. So `+0x164 = 1`
paints figure record 0, `+0x164 = 2` paints record 1, and `+0x164 = 3` paints
record 2.

| State | `+0x164` (1-based) | 0-based figure record | Setter and call order |
|---|---:|---:|---|
| Rest (open, release, leave) | `1` (`+0x168`) | 0 | `FUN_0042f5a0(7)` on setup; `FUN_0042f810` sets `+0x164 = +0x168` when `+0x60 == 0`, from `FUN_004f7130` (pump case `0xc`) and `FUN_004f6a30` kind-`0xb000` release arm |
| Second (hover / drag-out) | `2` (`+0x168 + 1`) | 1 | `FUN_0042f850` sets `+0x164 = +0x168 + 1` when `+0x60 == 0`, from `FUN_004f6fd0` (pump case `0xb`) and `FUN_004f6e20` (pump case `2`); the timed animation `FUN_0042f040` styles `6`/`7` also steps `1 → 2` and stops when `+0x148 <= +0x164` |
| **Held pointer (selected)** | **`3` (`+0x148 + 1`)** | **2** | `FUN_0042f7c0` clears `+0x15c` (animation off) and sets `+0x164 = +0x148 + 1` for `4 < +0x154 < 8`, called by `FUN_004f6a30(0)` in the kind-`0xb000` press arm, reached from `FUN_004f69f0` on pump case `1` in `FUN_004f6760` |

**Radio state word `+0x60`.** `FUN_004f72e0` returns `+0x60`. `FUN_004f72b0`
writes `+0x60 = (arg + 1) & 1` and then calls `FUN_004f6a30(+0x60)`. For kind
`0xb000`, `arg = 0` sets `+0x60 = 1`, calls `FUN_004f6a30(1)`, which sets
`+0x60 = 0` and runs `FUN_0042f810` (rest record `1`, disarmed). `arg = 1`
sets `+0x60 = 0`, calls `FUN_004f6a30(0)`, which sets `+0x60 = 1` and runs
`FUN_0042f7c0` (third record `3`, armed). Thus `+0x60 == 1` is the lit/selected
state and `+0x60 == 0` is the disarmed/rest state. `FUN_00433b60(id)` looks up
the control and calls `FUN_004f72b0(1)` to light it. All record helpers are
guarded by `+0x58 != 0` in `FUN_004f6a30`, `FUN_004f6e20`, `FUN_004f6fd0`, and
`FUN_004f7130`; when `+0x58 == 0`, only `+0x60` changes and no face record is
written.

## 2. What NORMAL, LIVE, 3KEY and 7KEY presses do

`FUN_00435aa0` (file `0x35aa0`) switches on the pressed control code. Every
arm first resolves its own control object through `FUN_004337c0`, which walks
the dialog's control vector at `+0x4c` with count at `+0x50 + 8` and compares
each object's virtual code getter at `+0xc`. The sheet mode word is `+0x238`:
`7` = create room, `8` = change title (set by the open method `FUN_004351e0`).

**Two-wide sibling disarm (`FUN_00433af0(pressed, base, 2)`).** The third
argument is a loop count of `2`, so the helper visits exactly `base` and
`base + 1`. For each code other than `pressed`, it looks the control up and,
only if `FUN_004f72e0()` (`+0x60`) is nonzero, calls `FUN_004f72b0(0)` to
force that sibling to rest face `1` and `+0x60 = 0`. The four buttons therefore
form two radio pairs: mode `{0x2420b004, 0x2420b005}` and key
`{0x2420b006, 0x2420b007}`.

**Sentinel bytes.** `+0x20e` (mode): `0` = NORMAL, `1` = LIVE, `2` = unset at
create open. `+0x20d` (key): `0` = 3KEY, `2` = 7KEY, `3` = no key selected.
`FUN_00436ac0` (OK validator) refuses OK when `+0x20e == 2` (notice literal
`0x644f6c`) or `+0x20d == 3` (notice literal `0x644f50`), and maps `0/1/2` to
room capacity `3/5/7`.

**Create-sheet open (`FUN_004351e0`).** It calls `FUN_00409c30(1, 0)`, sets
`+0x20e = 2` and `+0x20d = 3`, clears the title/password buffers through
`FUN_00435010`, and for both key controls clears `+0x20` and `+0x24` to zero
(`FUN_00409bd0(0)`, `FUN_00409bf0(0)`). Key faces are withheld until a mode
press arms them. On a change-title open (`+0x238 == 8`) it restores
`+0x20e`/`+0x20d` from globals `DAT_007789e6`/`DAT_007789e4`, calls
`FUN_00433b60` on the chosen mode button (`0x2420b004` for `0`,
`0x2420b005` for `1`), writes `1` or `0` to `+0x240->0xcc`, disarms the other
mode button by zeroing `+0x20`/`+0x24`, and calls `FUN_00433b60` on
`0x2420b006` when `+0x20d == 0` or on `0x2420b007` when `+0x20d == 2`.

**NORMAL (`0x2420b004`).**

- Sheet `8`: looks up the pressed control; if found calls `FUN_004f72b0(0)`
  (rest face) and posts the fixed change-title refusal through
  `FUN_0050c4b0(&DAT_00644df4, 0, 0xffff)`. Neither sentinel is written and
  no sibling disarm runs.
- Sheet `7`: plays cue helper `FUN_00551870(9, 0)`, writes `+0x20e = 0`, and
  calls `FUN_00433af0(code, 0x2420b004, 2)` to disarm LIVE if lit.
- Key reset loop for `0x2420b006` and `0x2420b007`: for each control that
  exists, if `FUN_00409b30()` (`+0x20`) is zero, set `+0x20 = 1` and
  `+0x24 = 1`; then unconditionally call `FUN_004f72b0(0)` on that key control
  (rest face `1`, `+0x60 = 0`).
- Focuses/releases the title edit through `FUN_00514800(*(+0x240))`, calls
  `FUN_00436a00()` when that pointer is nonzero, writes `1` to
  `(*(+0x240)) + 0xcc`, and sets `+0x20d = 3`. No wire frame.

**LIVE (`0x2420b005`).** Three branches in order:

1. Channel-mode guard `*(DAT_00768358 + 0x10410) == 1`: posts notice
   `FUN_00478c90(1, 0, &DAT_00644d98, 0)`, calls
   `FUN_00433af0(code, 0x2420b004, 2)` to disarm NORMAL, and for both key
   controls sets `+0x20 = 0` and `+0x24 = 0`. It does **not** write `+0x20e`,
   `+0x20d`, or call `FUN_004f72b0(0)`.
2. Sheet `8`: same refusal as NORMAL (`FUN_004f72b0(0)` on self plus
   `FUN_0050c4b0(&DAT_00644df4, 0, 0xffff)`).
3. Sheet `7`: `FUN_00551870(9, 0)`, `+0x20e = 1`,
   `FUN_00433af0(code, 0x2420b004, 2)` to disarm NORMAL, then the same
   key-reset loop as NORMAL (one-shot `+0x20`/`+0x24 = 1` when `+0x20 == 0`,
   plus unconditional `FUN_004f72b0(0)` on 3KEY and 7KEY). Formats the
   default title from `DAT_0077ee8c` and `DAT_0077cd05`, truncates a title
   longer than `0x13` with `FUN_00514410`, writes it through
   `FUN_00518000`, sets `(*(+0x240)) + 0xcc = 0`, releases `+0x244`, and
   sets `+0x20d = 3`.

**3KEY (`0x2420b006`).** Plays `FUN_00551870(9, 0)`, writes `+0x20d = 0`,
calls `FUN_00433af0(code, 0x2420b006, 2)` to disarm 7KEY if lit, and leaves
`+0x20e` alone. When `+0x238 == 7`, it also calls `FUN_00517db0(1)`,
`FUN_00518000(0)`, and `FUN_00517f00(0xc)`.

**7KEY (`0x2420b007`).** Guards first (writers in §5): if `DAT_0076fc38 == 4`, posts notice
`FUN_00478c90(1, 0, &DAT_00644d50, 0)`; else if `DAT_0077cd20 < 4`, posts
notice `FUN_00478c90(1, 0, &DAT_00644cc0, 0)`. In either refusal it looks up
the pressed control and calls `FUN_004f72b0(0)` only when `FUN_004f72e0() != 0`
(already lit). Otherwise it plays `FUN_00551870(9, 0)`, writes `+0x20d = 2`,
calls `FUN_00433af0(code, 0x2420b006, 2)` to disarm 3KEY if lit, leaves
`+0x20e` alone, and runs the same three create-sheet calls as 3KEY.

## 3. The `+0x20`, `+0x24`, `+0x30` gates

These are fields of the control gate/input layout reached by the one-store
getters and setters in the `0x409b10..0x409c30` family. **The gate-layout
object is the control object itself, not the dialog or the press-walk host.**
Assembly settles the ECX binding at every site:

- `FUN_004351e0` reloads `ECX = [EBP-0x2c]` (the key control returned by
  `FUN_004337c0(0x2420b006 + loop)`) before `CALL 0x00409bd0` at VA `0x43558b`
  and `CALL 0x00409bf0` at VA `0x435595`, zeroing that control's `+0x20` and
  `+0x24` (`ev_e5ea612eabb15c14a682687faff65d2039cf616994a79b2fcb6f9a69bb64df5d`).
- `FUN_00435aa0` reloads `ECX = [EBP-0x38]` (the key control) before
  `FUN_00409b30` / `FUN_00409bd0(1)` / `FUN_00409bf0(1)` at VAs
  `0x435bd1`–`0x435bec` and `0x435dee`–`0x435e58`
  (`ev_5c1bacb1bfa4d6eecc460ecde2d945e0258d83c74d41210a4ca0897238ac67d5`).
- `FUN_00546bc0` loads `ECX = [node+0x10]` (the hit control object) into
  `[EBP-0x3c]` at VA `0x5470e5`, then calls `FUN_00409b50` at `0x5470fb` and
  `FUN_00409bb0` at `0x547107` on that control (`ev_eea183e0998d4f7ca8498ebd88a57873726aeadfc74268fd238d5362d0e70a95`).
- `FUN_005468d0` loads the same `ECX = [node+0x10]` into `[EBP-0x2c]` at VA
  `0x546b41`, then calls `FUN_00409b50`, `FUN_00409b90` and `FUN_00409af0`
  (`0x546b47`–`0x546b8a`) on that control
  (`ev_b18928c58034f77e6bf5e78318805ea708374a6a349c0a64aae452ac1c675ab2`).
- `FUN_004f60c0` (kind-`0xb000` control setup) calls `FUN_00409c30(0,1)` with
  `ECX` = the control object, establishing `+0x30 = 1` on every toggle
  (`ev_8c1252bd8f705dc868aecc09ed928fa8cbe24b8e439139173ff958d1444fc774`).
  `FUN_0050ddf0` likewise reads `+0x20` on its control `in_ECX`
  (`ev_a27a85aa2c278bc2909398404cfc18320550d4a1f6fd2b463a9ac56f60f17657`).

So `+0x30` is already 1 on the key controls at create open; the fresh-open
block comes from `+0x24 = 0`, which `FUN_00546bc0` needs together with
`+0x30 != 0`. Statics establish:

| Word | Getter / setter | Static meaning |
|---|---|---|
| `+0x20` | `FUN_00409b30` / `FUN_00409bd0` | **Paint and one-shot arm gate.** `FUN_0050ddf0` and `FUN_0050dea0` read it and skip forwarding paint events to child controls (vtable slot `+0x24`) when it is zero. `FUN_00435aa0` uses `+0x20 == 0` as a one-shot latch before setting `+0x20 = +0x24 = 1` to arm the key group. Other state writers include `FUN_0044f8a0` and `FUN_0051f9d0`; the room setup tail (`FUN_0048e990`, documented in `docs/parity/room-live-input-statics.md`) zeroes `+0x20`/`+0x24` on disabled chrome. |
| `+0x24` | `FUN_00409b50` / `FUN_00409bf0` | **Hit-test and face-event gate.** `FUN_00546bc0` (the `PtInRect` press walk at `+0x70`) requires `+0x24 != 0` together with `+0x30 != 0` before calling `FUN_005474a0`, otherwise the rect is skipped. `FUN_005468d0` requires `+0x24 != 0` and `+0x2c != 0` (`FUN_00409b90`) before emitting a face event through `FUN_00409af0` (`+0x34`) and `FUN_00545910`. |
| `+0x30` | `FUN_00409bb0`, set by `FUN_00409c30` | **Face-queue gate.** `FUN_00409c30` sets `+0x2c` and `+0x30`; when `+0x30 == 0` it tears down the face queue at `+0x38`, and when nonzero it allocates that `CDL_CQueue<_INPUT_STATE>` and calls `FUN_0040a170(100)`. `FUN_00409b10` returns `+0x38`, so face dispatch in `FUN_005474a0` (cases `1`, `2`, `3`, `5`, `6`, `7`) cannot queue a face while `+0x30 == 0`. `FUN_00546bc0` requires `+0x30 != 0` for hit delivery, and `FUN_00547940`/`FUN_005479c0` (cases `4`/`5`) require it before dispatching face `500`. |

For the create-room dialog specifically: on fresh create open, `FUN_004351e0`
zeroes `+0x20` and `+0x24` for both key buttons; the first NORMAL or LIVE press
sets both to `1` (when `+0x20 == 0`) and forces both key faces to rest. A key
button therefore cannot take a press before a mode press arms the group.

## 4. CANCEL (`0x24200003`)

An instruction sweep for `0x24200003` finds exactly two sites: the Esc-key
branch in `FUN_004369b0` (byte `0x1b`, sends the code through control virtual
`+0x28`), and the comparison in `FUN_00436360` at `VA 0x4363ea`
(`file 0x363ea`). The CANCEL arm of `FUN_00436360` runs two calls with no
preceding read of `+0x238`, `+0x20d`, `+0x20e`, radio state, or edit draft:

1. `FUN_00478c90(100, 0, 0, 0)` — posts the close event (type `100`), no
   sound and no wire frame.
2. `FUN_0048ef00()` — resolves control `0x13300015` (the room chat edit) via
   `FUN_0048bcf0`, builds a caret at its rect with `y + 0x32` and range `0x32`
   through `FUN_00514990`, plays `FUN_00517f00(0x32)`, calls `SetFocus` on the
   room window, and releases the lookup object.

`FUN_0048ef00` has one internal check: if `0x13300015` is not found it returns
zero without focusing. That is a resource lookup, not a sheet-state
precondition.

## 5. Refusal gates: writers, meaning, and Rust status

All three refusal words are now mapped to their writers. Every writer below
is from the pinned 7.55 exe; the Rust verdict is from the current main checkout
(`crates/o2jam-shell/src/screens/game/mod.rs`, `change_title_gate.rs`, `side.rs`).

| Exe word | Writer chain and meaning | Fresh create press | Rust status |
|---|---|---|---|
| `*(DAT_00768358 + 0x10410)` | `DAT_00768358` is the `CRelayServerConnect` singleton stored by ctor `FUN_0058c3d0` (VA `0x58c4e0` zeroes `+0x10410`). Reset `FUN_0058c640` (`0x58c6a5`) also zeroes it. Tick `FUN_0058ccf0` sets `1` at `0x58cd5a` when `+0x10408 != 0` and `FUN_00411ea0(+0x103c0,5000,1) != 0` (stream behind by >5000 bytes), and at `0x58ce58` when `FUN_00588030()` returns 0 (dead relay connect word `+0x1003c`). Meaning: relay-server channel mode unavailable; LIVE BATTLE is refused with notice `DAT_00644d98` (89 bytes, file `0x244d98`) before the sheet-word test (`0x435cbf`). Evidence: `ev_a104f78c6c5c1e5dec99af67c563589f577ac9a8a1edbdaeb2bca7578b7adcc8`, `ev_da123e0885662b381d092f1faaf34b19678738022028c1c718eec2de2faea585`, `ev_5f41bd4098f1566b0a952333ec82665940e8bbca03b113df8a80ccbbd5465bc3`, `ev_5c1bacb1bfa4d6eecc460ecde2d945e0258d83c74d41210a4ca0897238ac67d5`. | LIVE (`0x435cb9`-`0x435d52`): posts `FUN_00478c90(1,0,&DAT_00644d98,0)`, disarms NORMAL via `FUN_00433af0`, zeroes `+0x20`/`+0x24` on both key controls, and writes neither `+0x20e` nor `+0x20d`. | **Missing.** `ScreenGame::press_create_sheet_mode_face` checks only `CreateSheetMode::refuses_mode_faces()` and then arms the key group; `room_relay_down_observed()` / `set_room_no_response_relay_down` exist for the Room row gate but are not read here. |
| `DAT_0076fc38` | Five-emblem / channel-family index `0..4`, stored by `FUN_00474630` at `0x47474d` (`code - 0x8c201011` for ChannelInfo `0x8c201011..15`) and `FUN_0048e280` at `0x48e2fb` (`code - 0x19201002` for Planet `0x19201002..06`); boot reset to `0` in `FUN_005a5710` at `0x5a5fba`. Value `4` is the fifth family (ChannelInfo `DRUM` `0x8c201015`; fifth planet emblem). Evidence: `ev_0ea35b7106c9a322e87916ae5ebf76ce96791ea9f28b856911d255880f75db06`, `ev_16d2d381f307a1f1875efc86944503a565daa3792ba1644871067ee86c4ae359`, `ev_5c1bacb1bfa4d6eecc460ecde2d945e0258d83c74d41210a4ca0897238ac67d5`, `docs/parity/channel-live-input-statics.md`. | 7KEY (`0x436170`): when `== 4`, posts `FUN_00478c90(1,0,&DAT_00644d50,0)` and calls `FUN_004f72b0(0)` on the 7KEY control only if already lit. | **Missing.** `PlanetBand` (`side.rs:6152`) has only `Easy`/`Normal`/`Hard`; there is no family-index-4 state, and `click_room_dialog` sets `seven_key = Some(true)` unconditionally once armed. |
| `DAT_0077cd20` | Local player level (4-byte dword), written by the 2001 (`0x7d1`) identity answer: dispatcher `FUN_00558080` (`0x558279`) → `FUN_0055a350` (`0x55a3aa`–`0x55a408`, `ECX = 0x77cd00`) → `FUN_00540c50` (`0x540c50`, `FUN_00555d20(in_ECX + 0x20, 4)`). No direct write to `0x77cd20` exists in `.text`; the only direct references are reads. Evidence: `ev_9ebff835188f8687156ce464e440365dba35e94b962fbc27972b000b1c1a4d84`, `ev_f64a772ecc1d438be3d36e1948347aa3bd34fbbb22c34050464ea2fd28ef8949`, `ev_616621c7f9b5cb319827283706671d1a70d4c4d85c7f7a9be75178b66d7243b2`, `ev_36c2ecd2a34022f8fd7137ac5fc69bd3adb633389637df7a305e0333d45bc5ca`, `ev_6dc1a3bc31484aa80d4cbf3d702a998f0a065a3bd6292bb75c3db7480f5e056f`, `ev_8f8c6531b5df7cf21174d3d19362f8bf280b14da3666318bfec4c5c19f459e8c`. | 7KEY (`0x436205`, after the `DAT_0076fc38 == 4` check): when `< 4`, posts `FUN_00478c90(1,0,&DAT_00644cc0,0)` and disarms a lit 7KEY face the same way. | **Missing on the fresh create arm.** `staged_player_level()` (`myroom_character().level`) and `seven_key_refusal` / `seven_key_gate_applies` exist (`change_title_gate.rs`) but run only on the change-title commit (`commit_create_sheet`, mode `8`, `change_title_seven_key_refusal`). The fresh 7KEY arm never reads them. |

**Smallest red-capable test scenarios** (each uses the live caller chain from
`main.rs::run_play` through `InputSnapshot::click_at` → `ingest_snapshot` →
`apply_pointer_down` / `apply_pointer_up` → `click_room_dialog`):

1. LIVE relay-down: from a live boot create sheet, call
   `set_room_no_response_relay_down(true)` (drives `room_no_response.relay_down_observed()`),
   then click `CREATE_ROOM_LIVE_MODE_CODE`. Assert `create_room_form().live_battle == None`,
   `key_group_armed == false`, `seven_key == None`, and the file `0x244d98`
   refusal caption; today `live_battle` becomes `Some(true)` and the key group arms.
2. 7KEY family 4: arm via `CREATE_ROOM_NORMAL_MODE_CODE`, put the planet board
   on family index `4` (a fifth `PlanetBand` value or explicit family word behind
   `planet_selection()`), then click `CREATE_ROOM_7KEY_MODE_CODE`. Assert
   `create_room_form().seven_key == None` and the file `0x244d50` caption; today
   `seven_key` becomes `Some(true)`.
3. 7KEY level floor: stage a 2001 character with `myroom_character().level < 4`
   (the source for `staged_player_level()`), arm via NORMAL, then click
   `CREATE_ROOM_7KEY_MODE_CODE`. Assert `seven_key == None` and the file `0x244cc0`
   caption; today `seven_key` becomes `Some(true)`.

## OPEN items and next statics step

- `+0x58` on a kind-`0xb000` control gates all record writes in `FUN_004f6a30`
  and its sibling handlers. Next statics step: sweep writers of `+0x58` in the
  control factory and sheet setup to pin whether it is the enabled/visible
  word.
- The three refusal notices (`0x644d98`, `0x644d50`, `0x644cc0`) are posted
  through `FUN_00478c90(1, 0, ...)`; the notice box's own rects and hide timer
  stay OPEN (shared with the change-title hint). Next statics step: read the
  `FUN_00478c90` type-1 notice host at `0x762b44`.
- Rust mid-session relay state: `room_relay_down_observed()` is fed by a
  boot-only probe in `main.rs`, whereas the exe tick `FUN_0058ccf0` can set or
  clear `+0x10410` mid-session. Mirroring that tick on the live session relay
  state is a separate follow-up; the create-sheet refusal must read the same
  source as the Room row gate.
