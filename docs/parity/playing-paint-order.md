# `STATE_PLAYING` — complete static frame-composition map (7.55)

**Status: static spec, spec-only lane.** This document is the reference the
bug lanes check against. It reports what the shipped executable does; it does
not change Rust code. Every behavioural claim below cites a decompiled read,
a VA (file offset + `0x400000`), and an REA evidence id. Archive facts (body
size, frame count, anchor) are pinned by the data walks named in the cited
notes; where the exe does not pin a z-order or a frame, the row says OPEN and
names the next evidence step. Nothing is inferred from a screenshot.

Version pin: `OTwo.exe`, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA 6.10.1 / Ghidra 12.2, analysis digest
`547bdf93bd6e607cbb88c4dbd6133b7dc54ce7ab567c389324768dbdb3e68c2c`.
`Playing1.opi` 221,737,026 B, SHA-256 `8c1c7566…aed9eed40` (data pin used by
the cited archive notes). No disassembly or decompiled text is reproduced.

## 1. The frame pump (the authoritative order)

The state manager is `FUN_00476020` (VA `0x476020`, file `0x76020`,
`ev_59175ae2d820bb13a3efec105d9d71e5d00d735637cbac64fd21dc205b2b402e`).
Per frame, in this exact call order:

1. Drain UI messages from `FUN_00478fd0` / `FUN_00478df0`; route code `0x10`
   to `FUN_00478c90`, `0x11` to the active state's `+0x70`, `0x12` to its
   `+0x40`. (same evidence)
2. Call the active state (manager field `+0xf6c`) vtable slot **`+0x14`** —
   the Playing tick. (same evidence)
3. Only when `DAT_00768128 + 0x14 != 0` (the render flag), call the active
   state's vtable slot **`+0x24`** — the Playing paint. (same evidence)
4. Walk every registered state in the vector at manager
   `+0xf74 … +0xf78`, calling each state's `+0x14`, and under the same
   render flag its `+0x6c`. (same evidence)

So the frame has **two distinct painter chains**, not one flat list:

- **G chain** — the gameplay surface pass. It is driven from the timer
  callback installed by Playing setup and reaches the note/key beam blits.
  It runs inside the tick half of the pump (step 2/4), before the control
  paint.
- **C chain** — the control/UI paint pass. It is the state's `+0x24` slot and
  paints staged OPI controls in the order they were inserted into the
  state's control vector.

A third pass, the animation tick at `+0x80`, is invoked from
`FUN_004d8800` (VA `0x4d8800`,
`ev_f6250a055280381786f5b1d57ec8bfc98c74addc0d954eb37f085bc46e2b51ef`),
which Playing registers with `FUN_004300d0` from state entry
`FUN_004dbdd0` (VA `0x4dbdd0`). It calls the active state's `+0x80`, then
other states' `+0x14/+0x6c`; for Playing, `+0x80` is `FUN_004e8cf0`
(VA `0x4e8cf0`, `ev_527329cbdd285b8c86f4254ae9c33302e0a4238d72a951d5e93538a24b0d3f8a`).
That arm selects life/jam seat painters `FUN_004e9030` / `FUN_004e96e0`
by `DAT_0077ee84`, each of which reaches `FUN_004de7e0` → `FUN_00571060`.

### Vtable map — `CStateLivePlaying::vftable` at VA `0x64addc` (file `0x24addc`)

Raw dwords from the pinned image:
`ev_ebbe78ba727c66e0340151f5f3cf7064f27c12573fde86a67a26985001cabac6`,
`ev_656fdd14e34c90e6faff3c0d05ce2aeeee304fde4d3dc15c66d157a62aa40821`,
`ev_fb1cf7df82538018b2910911d1696bac49ef5f85e87101e3e0c7059efdd6daa3`.
The only xrefs to the table are the two state constructors at `0x4e46a8`
and `0x4e473a` (`ev_b474babfe62684033a667c06b76c5f337f8fb218132466e19b54361fca33499a`).

| slot (byte offset) | target VA | role read from the body | evidence |
|---:|---:|---|---|
| `+0x00` | `0x4e4700` | state destructor / release | `ev_ebbe78ba…` |
| `+0x04` | `0x4e50b0` | cleanup: release fonts at `+0x524/+0x528/+0x52c`, `0x4e4450`, `0x4d9070` | `ev_60c8460164328fd05cf4ccdb6f0ee07d7059ea072c8a6219477a7c105499b294` |
| `+0x08` | `0x4065a0` | shared base slot | `ev_ebbe78ba…` |
| `+0x0c` | `0x409860` | shared base slot (state id getter; `FUN_00478a00` calls `+0xc`) | `ev_ebbe78ba…`, `ev_59175ae2…` |
| `+0x10` | `0x4e47a0` | init: fonts, `MusicLoading.ojs`, song-table walk | `ev_5b48aa81cecbc58d5ba9584e0de6c6808cf5e42139f5989916697b76562c94ee` |
| `+0x14` | `0x4ea8b0` | **tick** — read end to end in §2 | `ev_40172d52e819710a54814e271ead00101e78b13de21b879e02abe161d82a518b` |
| `+0x18` | `0x4e15f0` | chat-input pump (`FUN_004341c0` records, `/w` handling) | `ev_9f7a50465879c05ce26f7dd8f09cf15970dc762189e6213e2010fb6d8dacf11d` |
| `+0x1c` | `0x409f30` | shared base slot | `ev_ebbe78ba…` |
| `+0x20` | `0x4e5130` | UI command handler (codes `0x1001` / `0x2067`) | `ev_0a2c261f0ae141f0af9fb021092e8208fcfe8ce550e8c5046855970b55f9a154` |
| `+0x24` | `0x48c570` | **paint** — read end to end in §3 | `ev_9c31ab1a0be235864812b6556ed9745d6b504826dca5a1d4567309866e1a1dd2` |
| `+0x28` | `0x4dbd10` | command arm for `0x1B200001` (exit control) | `ev_ebbe78ba…` |
| `+0x2c` | `0x4dbd00` | empty | `ev_ebbe78ba…` |
| `+0x30`…`+0x3c` | `0x489eb0`…`0x489ee0` | shared no-op slots | `ev_ebbe78ba…` |
| `+0x40` | `0x4e5250` | command dispatcher (`0x498bc0` family) | `ev_ebbe78ba…` |
| `+0x44` | `0x4dbdc0` | empty | `ev_ebbe78ba…` |
| `+0x48`…`+0x5c` | `0x489f10`…`0x489f60` | shared no-op slots | `ev_ebbe78ba…` |
| `+0x60` | `0x4dbdd0` | state entry: control-list base `manager+0x1958`, animation timer registration | `ev_ebbe78ba…` |
| `+0x64` | `0x4e8a70` | sprite-bank loader from resource `0xaa` `"BINARY"` (offsets `0x486c/0x7044/0x7794`) | `ev_0ce4c069115314c4c7fd766e74e6ee03998599ce8a8d0af037371efb1343d39e` |
| `+0x68` | `0x4e5d90` | network-playing control creation (`State_Playing_network.bnd`, exit/chat/time bar) | `ev_48752625356dca3affb6d282798979a8f7f8f404b97f7a3f1c6b0bcdbcd3f3a6` |
| `+0x6c` | `0x4e85f0` | secondary paint/tick: judgement, key-down and long-note effect control staging | `ev_646b851db41621bf956b33d9ea669060c9e01a8342f50c698657e7adc99ff5c4` |
| `+0x70` | `0x4e7420` | 3-key variant applier (four-frame keydown sets) | `ev_5b48aa81cecbc58d5ba9584e0de6c6808cf5e42139f5989916697b76562c94ee` |
| `+0x74` | `0x4e7850` | 7-key variant applier; strips the leading `_`, resolves stage-numbered bodies | `ev_646b851db41621bf956b33d9ea669060c9e01a8342f50c698657e7adc99ff5c4`, `ev_577ce108fbcb88a8b71b7ae9c163bda14606062fb0fe93bf9b46ad02a8277307` |
| `+0x78` | `0x4e9b70` | per-mode graphics setup; selects digit geometries from `0x64b2c4…0x64b308` | `ev_a7c33a38221535c478ab747aa0885db650745fb19864f29df97b7e4ddf390aff` |
| `+0x7c` | `0x4ea100` | guide board blit through two surface virtuals `+0x14`, rect `(0,0,0xce,0x1e0)` | `ev_7113d1205a2663448589386c137972a4a314f3c4dfe87e5f0bc3b58b581ebdc5` |
| `+0x80` | `0x4e8cf0` | animation tick: life/jam seat painters + per-control frame advance | `ev_527329cbdd285b8c86f4254ae9c33302e0a4238d72a951d5e93538a24b0d3f8a` |
| `+0x84` | `0x4e5230` | wire-send wrapper | `ev_ebbe78ba…` |

## 2. Tick slot `+0x14` — `FUN_004ea8b0` end to end

`FUN_004ea8b0` (VA `0x4ea8b0`, file `0xea8b0`,
`ev_40172d52e819710a54814e271ead00101e78b13de21b879e02abe161d82a518b`):

- If `DAT_00768128+0x14 == 0` (no render), it only checks
  `DAT_00768128+0x1c & 2` and the current byte `DAT_0077cd33`, then posts
  event `(0x12, 0x67, 0, 0)` through the state's `+0x40`.
- Otherwise it calls `FUN_004ea9f0`, then branches on `DAT_0077cd33`:
  byte `1` → `FUN_004eacf0` (sets `+0x227` and cue mode 2); byte `2` →
  `FUN_004ead50` (chart preflight `FUN_004e57d0`, cue mode 4, 25 s timer);
  byte `4` → `FUN_004eae40` (starts the timed
  `FUN_004ea800` / `FUN_004ea770` arms). (same evidence)
- It then asks `FUN_00570a50()` for the play phase: value `2` →
  `FUN_004eaec0` (enter play, `FUN_005412e0`, cue mode 6); value `4` →
  `FUN_004eb0e0` (finish play, cue mode 7). (same evidence)
- Finally, if `state+0xe7 != 0`, it sets `state+0xe6 = 1`; and if
  `FUN_00478a60()` returns zero, it calls `FUN_00514800(state+0x1b3)`.
  (same evidence)

The timed arms `FUN_004ea800` (VA `0x4ea800`,
`ev_48ad10c1b5d496fb112c175c806a615131479285b86395be1bd473d6f285e682`)
and `FUN_004efdd0` (VA `0x4efdd0`,
`ev_42214328624c2e3a4dc3b2f6acce60ec57c89bdb51e584ae939a8a2e968033da`)
both reach `FUN_004db6e0` (VA `0x4db6e0`,
`ev_7844308c2382ff4b1442d19f7e6ed62c9671277af5d3bd78cca0d9bc7d66a659`).
That function starts the song (`DAT_0077cd33` = 5), resolves eight sound
banks, then calls `FUN_005702b0` (VA `0x5702b0`,
`ev_d39515af98ddfb77203f0396dc345cdaf3b7008d481ce269497a0efdb827c6b4`).
`FUN_005702b0` writes the note dispatcher `FUN_0056e170` into the game object
at `game+0xa14` (the game object lives at `state+0x134`), stores the state at
`game+0x824`, and sets the speed/height globals through `FUN_0056be30`,
`FUN_00578020` and `FUN_005759e0`. Fresh instruction read of the write:
`ev_49edb32fe88eacb66c65c7ccec472ec189479c89ff87f7c23579676715d95643`.

The tutorial arm `FUN_004f19e0` (VA `0x4f19e0`,
`ev_7113d1205a2663448589386c137972a4a314f3c4dfe87e5f0bc3b58b581ebdc5`)
joins the same `FUN_004db6e0` setup and adds its own guide-page timer.

## 3. Paint slot `+0x24` — `FUN_0048c570` end to end

`FUN_0048c570` (VA `0x48c570`, file `0x8c570`,
`ev_9c31ab1a0be235864812b6556ed9745d6b504826dca5a1d4567309866e1a1dd2`):

- It obtains the current drawing surface once from `FUN_00415d00()`.
- It walks the vector whose begin/end are `state+0x44` / `state+0x48`,
  advancing with `FUN_0048cc40()` (VA `0x48cc40`), and for each non-null
  control calls that control's vtable slot **`+0x24`** with the surface.
  The render-flag branch repeats the same loop unchanged; it does not
  reorder or filter. (same evidence)
- `FUN_0048cc40` is a plain vector iterator (checks `*begin`, compares
  `end`, increments the cursor by 4). Its sibling loops
  `FUN_0048a420`, `FUN_0048bcf0`, `FUN_0048beb0` use the same vector.

`CControlBase::vftable` is at VA `0x64c12c`
(`ev_e615e3b3f0b6386d76865d08dfaa39ccf10d48c775e7864e1eacc109dd908637`,
bytes `ev_4e804f5ca4f64615d1506f181317807ac3a602dc6fb55c43cf2a23890b50216f`).
Its base virtual `+0x24` `FUN_0050ddf0` advances the control's own
animation when the control's `+0x58` timer is armed, then recursively draws
the control's child vector `[ctrl+0x50, ctrl+0x54)` in stored order.
Therefore **z in the control pass is insertion order, depth-first**; a
derived control's `+0x24` override may paint its own body before delegating
to this base.

Consequence for this spec: the exe has no numeric z constant per layer. The
order is the order in which setup functions create controls, and the exact
integer position of a given family is only knowable from the runtime control
vector. Rows below give the branch that creates/stages the control and the
order the code shows; rows whose insertion site was not decompiled are
marked OPEN with a stopped-state next step.

## 4. Gameplay surface pass (G chain) — exact call order

`FUN_00571060` (VA `0x571060`, file `0x171060`,
`ev_7ffc76bc6268906c87b101583f57e9c0b4cd8fb3e1f1b4b3e30c41282ce7107f`)
is the ordered gameplay draw arm. In source order:

| z | arm (FUN, VA) | what it does | rect source | archive binding | evidence |
|---:|---|---|---|---|---|
| G0 | `FUN_0042cdf0`, `0x42cdf0` — called twice | fills two drawing surfaces with the RGB555 colour assembled from the argument; uses surface virtual `+0x14` with the control's 0x1000400 flag and rect word `100` | the color decomposition is from `FUN_00415cc0` (555 vs 565); no `.bnd` record | none — surface operation | `ev_7ffc76bc…` |
| G1a | inline: `FUN_00411ea0`, `0x411ea0` | the tail-counter frame advance: every `0x14` ms it sets `state+0x120 = state+0x120 % 3 + 1` (the counter cycles 1,2,3) | `state+0x124` (the timer), `state+0x120` (the frame) | none — animation counter | `ev_7ffc76bc…` |
| G1b | `FUN_0056bda0`, `0x56bda0` | advances the note-tail animation counter per object, clamped by a 1000 ms guard | per-object words `+0`/`+4`, timer `+0xa5` | none — animation counter | `ev_7ffc76bc…` |
| G1c | `FUN_0056c060`, `0x56c060` | an untabled arm between the tail counter and the note scan (call-table entry; purpose to be read — row reserved so reviews do not re-litigate) | state record | none yet | `ev_7ffc76bc…` |
| G2 | `FUN_00575d70`, `0x575d70` → `FUN_00577920`, `0x577920` | computes song time and runs the note scan; for every armed lane row it invokes the dispatcher `+0xa14` with message `5` (tap) or `6` (long) | note row `y = 0x1e0 − (onset − song clock)·speed[lane] + height[lane] − 6`; clock `0x791d70`, speed `0x791d54`, height `0x791d38` | `Note_Image.ojs`, Playing1.opi slot 47, records 0..20 heads / 21..41 long columns (`docs/parity/playing-note-ink.md`) | `ev_7ffc76bc…`, `ev_9bb159687b170b59d910b5e300267add827fbdb3abd636e3e6a360c2a2226155`, `ev_8d12957…` |
| G3 | dispatcher `FUN_0056e170`, `0x56e170`, message `5` → `FUN_0056eca0`, `0x56eca0` | culls by item-visibility mode byte `+0x17dc`, shortens the rect within 7 px of the judgement row, and blits the **lane's own sprite** from `play+0x40 + mode*0x38 + lane*8` through `FUN_0056b730` | lane clip rect from the per-lane geometry tables `0x67ff58` (mode stride `0x1c`) and `0x67ffc8`; judgement row `0x1e0` | 14 slots × 3 frames = 42 bodies of `Note_Image.ojs` (slot 47) | `ev_8d12957b4dd9dbfc885335a496c71f49cff9f2b2b60bb6ee0a23cab5330b6b6f`, `ev_80c797db976673af7e80d84a4553031f04178badabfaa6163fb17cd54fe968d7`, `ev_956f84d937eb49045f03d5a246471f01f2be628783afef7b537e87043f1e66e7` |
| G4 | dispatcher message `6` → `FUN_0056eea0`, `0x56eea0`; `FUN_0056f1d0`, `0x56f1d0`; two `FUN_0056eca0` calls | blits the long-note body from lane slot `lane+7`, then (when option word `+0x17d8 == 1` and the head passes `0x1df`) the tail effect, then both end heads | body rect uses the same lane geometry and the two note times clamped to `0..0x1e0` | long columns = records 21..41 of `Note_Image.ojs`; tail style table `0x67fe8c` | `ev_8d12957…`, `ev_020680772c0ad0faaa0ee2c4bc2871976b03c8b81d90bf7bbcb79b77276673fc` |
| G5 | `FUN_00578110`, `0x578110` | long-note tick BONUS stepper, not a judgement-word timer (coverage row, issue #1304): per lane, while the hold flag `+0x9f8` is armed and the tempo-interpolated tick passes the cursor `+0x988`, inside the span window `[+0x9c0, +0x9dc)` it adds 6 ticks (`LN_TICK_STEP_TICKS`, file `0x1781ed`) and runs the combo helper `FUN_00541620` (+10 bonus unless mode byte 6, +1 combo, max `+0x2154 = +0x2152 - 1`); `FUN_0057a240` is the tempo interpolator (ms at tick), not a word window (`ev_2fbdc90a02ab604ec2c2770fbcd2c2a24a5a38c5c47a5b2c746fbaba503094be`, `ev_e5cc741ba21137b12191f1e201f1d64f069113b87dd14374f85c79468b5c588c`). The Cool/Good-only `+0x9f8/+0x988/+0x9a4/+0x9c0/+0x9dc` state is the long-note tick arm, not the word control. Judgement word: every tier arms it. Scorer `FUN_00570510` writes the tier word for every tier (`0x570533`, `ev_017bfc5bdb6999a2d0011a2b8cf3fd7614753d53a8df7e471beb324fd6655521`); word arm `FUN_004deec0` maps tier 1 to ordinal `0x11` at `0x4df438` (`ev_3bde090846e990cd52892a8fa96e2a8afff37f183740c6838669563f57d9b7ff`), selects that control at `0x4df49f` (`ev_6335d8e136c8ab80eeba302f75fd71dcbab8fd1a2ee4022c6c5c52dc8ee256fe`) and arms it through `FUN_0042f400` at `0x4df4f6` (`ev_3ffe16f85d1d8bed85aa7c67ad14f69dcddc442433d012b446e2ea01d989cc54`). CORRECTION (2027-01-01): the captured exe run took the display-gate-clear branch and drew the 6-frame `Note_<tier>.ojs` art, fading out after ~180 ms (`solo-stream2` +10.19..+10.39 s), and `FUN_004e85f0` writes mode 4 on controls `0x11..0x16` when active (fresh assembly `ev_acf7b4fdad2c5847f200c20d3f03ae86d23c6ed81cd9c394b7548f174a76468e`). The ctor mode 0 / end 0 values remain true, but the earlier "mode 0 paints until the next rating re-arms / mode-4 stop branch unused" reading is superseded; the exact solo word mode path is OPEN (stopped-state read of `+0x154/+0x164`). See `docs/parity/rendered-oracle-status.md` and `docs/parity/playing.md` Finding 5. OPEN: the per-tier frame-index setter stays unresolved (judgement word bodies row). | lane hold bookkeeping `+0x9f8/+0x988/+0x9c0/+0x9dc` | none — rating state | `ev_7ffc76bc6268906c87b101583f57e9c0b4cd8fb3e1f1b4b3e30c41282ce7107f`, `ev_2fbdc90a02ab604ec2c2770fbcd2c2a24a5a38c5c47a5b2c746fbaba503094be`, `ev_017bfc5bdb6999a2d0011a2b8cf3fd7614753d53a8df7e471beb324fd6655521`, `ev_3bde090846e990cd52892a8fa96e2a8afff37f183740c6838669563f57d9b7ff`, `ev_6335d8e136c8ab80eeba302f75fd71dcbab8fd1a2ee4022c6c5c52dc8ee256fe`, `ev_3ffe16f85d1d8bed85aa7c67ad14f69dcddc442433d012b446e2ea01d989cc54`, `ev_18576a6c290074a313d0f3ad98d6f37d531aa569273fbcd76774c0ba55fbdcfa` |
| G6 | `FUN_0056c670`, `0x56c670` called once per lane 0..6 from `FUN_00571060` | CONTRADICTION (2026-12-08, ev_38b4401d… / ev_ad097507…): the callee reads show a per-lane GATE word (`in_ECX[lane*3+6]`, nonzero = paint), then `FUN_0056c810` = a note-record sort (comparator pair `FUN_0056cef0`/`FUN_0056cc90`, eh-vector machinery), then TWO `FUN_0056c2f0` calls (`param_3`, `param_3+param_5`) that WALK NOTE RECORDS (onset high word `>> 0x10`, clock-relative y math around `0x78`) and blit each via `FUN_005844a0` with clip bounds — i.e. a lane NOTE-BODY/span painter, not a receptor/key-beam pair. The earlier "receptor/key-beam pair" reading is superseded; which visual layer this maps to (long-note bodies vs the receptor overlay) is OPEN — next step: identify `FUN_005844a0`'s blit target and the `param_3`/`param_5` span pair against a live frame | per-lane gate word + note list | the lane handle family | `ev_7ffc76bc…`, `ev_38b4401d…`, `ev_ad097507…` |
| G7 | `FUN_00582980`, `0x582980` — conditional `+0x17d4 != 0 && 4 < [state+300] < 7` | optional per-lane effect for the selected lane | per-player word `state+300` | `Note_Click`/`LongNote_Effect` family staged by `0x4e7850` | `ev_7ffc76bc…`, `ev_577ce108…` |

**The receptors/key beams are painted after the note layer in the exe**
(G6 follows G2–G4). This is the key z fact the reviews should check.

The separate measure/groove-line arm lives inside the same dispatcher:
message `7` (`FUN_0056e170`, VA `0x56e170`) calls `FUN_0056adc0` with the
object's `+0x1590` sprite and a row computed from globals `0x791d34` /
`0x791d30`; it is gated on `DAT_00762b44+0xf6c` being non-null.
`ev_8d12957b4dd9dbfc885335a496c71f49cff9f2b2b60bb6ee0a23cab5330b6b6f`.
Its call site is the message pump, so its exact per-frame z relative to G2
is OPEN; next step: a breakpoint log of dispatcher messages on a live frame.

## 5. Control paint pass (C chain) — layers, bindings, rect sources

The rows below are the layers painted through `FUN_0048c570`'s vector.
`z(C)` means "position in the `[state+0x44,+0x48)` vector", which is
insertion order; where the insertion site is pinned, the creator is named.
The control's own rect is copied from its 0x11c-byte control record
(`FUN_005f27f0` fills the record, `FUN_0048b2d0` / `FUN_0048a620` create the
control, `FUN_00547db0` loads the `.bnd` pairing).

| layer | exe paint arm (FUN / VA) | z(C) | rect source | OPI/OJS slot · record · frame | evidence |
|---|---|---:|---|---|---|
| Full-screen venue backdrop BACK1 | staging `FUN_004dc750`, `0x4dc750`; painted by the control's `+0x24` (base `FUN_0050ddf0`, `0x50ddf0`) | first of all staged scene bodies (`docs/playing-backdrop.md`) | record anchor `(0,0)`, 800x600 body | `Playing1.opi` slot 632 control list; `0x1B500071` → `Playing_NormalBG%d.ojs` / `Playing_P2PBG%d.ojs` / `Playing_TutorialBG.ojs`; frame from `arg%3` (0→3), image = frame−1 | `ev_cb6196161561a450741841bfb258643ebb307626bcf0990c48974278e2a8ba36`, `ev_49f8d01c6929cff13014d092f2af6db5c4affac2632b7d81896e43d580f4e2b8a`, `ev_4e804f5c…` |
| Stage-numbered backplate (stage variant) | `FUN_004e7850`, `0x4e7850` (underscore applier) | same BACK1 slot family; which writer wins `+0x53c` is OPEN | record anchor of `Playing_BG<stage>.ojs`, 596x558 at `(204,0)` | `Playing1.opi` body `Playing_BG<stage>.ojs`; stage word `0x7789dc` | `ev_577ce108…`, `ev_f02d79f15ef659e10474e0c84aeffd995e311a823ed5d6911c2295e9548e2031`, `docs/notebg-cover.md` |
| Note background strip BACK2 | control painter `FUN_0050ddf0`, `0x50ddf0` | after BACK1 | body anchors `(20,0)` / `(567,0)`, 213x484 | `0x1B500072` → `Note_BG.ojs`, two frames; no exe immediate writes the code, so image 0 (left strip) stays selected | `ev_001b9cdf148379772cb44f7d2713f6a33166dd20e1081f8a8b76ea221449a532`, `docs/notebg-cover.md` |
| Highway lane separators / panels | no dedicated call found in the gameplay pass; these are staged OPI images under the control painter | OPEN: exact vector index needs a stopped-state vector dump | control record from the 0x11c-byte sheet; clip rects in `0x67ff58/0x67ffc8` | `Playing1.opi` lane/gauge bodies bound by the same control-list entries | `ev_956f84d937eb49045f03d5a246471f01f2be628783afef7b537e87043f1e66e7`, `ev_9c31ab1a…` |
| Measure / groove lines | dispatcher `FUN_0056e170` message `7` → `FUN_0056adc0`, `0x56adc0` | dispatcher message order (OPEN) | row from `0x791d34`/`0x791d30` | sprite from `FUN_0056b1c0`; no named OJS record pinned | `ev_8d12957…` |
| Notes and long-note bodies | G2–G4 above | before the control pass (gameplay surface) | lane clip rects and judgement row `0x1e0` | `Note_Image.ojs`, slot 47, records 0..41 | `ev_80c797db…`, `ev_02068077…` |
| Key beams / receptors | G6 above | **after notes**, before the control pass | per-lane handle + `0x67feb0` table | same `Note_Image.ojs` bank; key-down art staged by `FUN_004e7850` case 10 / `FUN_004e7420` | `ev_7ffc76bc…`, `ev_577ce108…` |
| Judgement word | staging `FUN_004e7850`, `0x4e7850` default arm; painted by control `+0x24` | control vector; frame advance in `FUN_004e8cf0` (`+0x80`) | control record (runtime image box), centre pinned to `(126,368)` by paired capture | `0x1B5000xx` → `_Note_Miss/Bad/Good/Cool.ojt`, resolved to `Note_<tier><stage>.ojt`, cached at `state+0x53c/+0x6dc + idx*4` | `ev_577ce108…`, `ev_527329cb…`, `docs/playing-runtime-paint.md` |
| Combo counters (big digits) | writer `FUN_0049f620`, `0x49f620`; number engine `FUN_00528e20`, `0x528e20`; control painter `+0x24` | control vector | layout box `(0x59,0x3C)-(0xD5,0xD2)`, hide offsets `−0x5A/−0x3C` | codes `0x1401D088 + slot` → `0x1B500088..0x1B500092`; `Note_ComboNum.ojs` / `Note_LongComboNum.ojs` | `ev_4a50fd5c290fc44b1623def21d3897e7d0a78680249392c15c36e344b6e35c62`, `docs/playing-digits.md` |
| Score / jam / pill tiers | dispatcher `FUN_0056e170` case `1` → `FUN_00570510`, `0x570510` (`FUN_005703f0`, `0x5703f0`) | dispatcher message order (OPEN relative to C) | control code `param_3` and rating mask `param_4 & 0xff`; tier argument `2/3/4/1` | runtime tier controls; `docs/parity/playing.md`, `docs/parity/playing-note-ink.md` | `ev_8d12957…`, `ev_683e20901dfffe0b9e8ecfd49679b25a29d84e913c22f5cbf50c240215c29d2c` |
| Life gauge | `FUN_004e21c0`, `0xe21c0` → `FUN_004e2ec0`/`FUN_004e30f0`, `0xe2ec0`/`0xe30f0`; reached from `FUN_004e9030`/`0x4e9030` | `+0x80` animation pass, then control painter | mirrored life word game `+0x3970` → UI `+0x6d0`; x offsets solo `−0x84/−0x58/−0x2c/0`, peer `−0x61/−0x43/−0x25/−7` | `Life_gauge_left_bar.ojs` / `right_bar.ojs`, code `0x1B50013B` | `ev_4a50fd5c…`, `ev_527329cb…`, `docs/playing-runtime-paint.md` |
| Jam gauge | `FUN_004e7850` case `0xe` stages `0x1B50013C`; `FUN_004e8cf0`/`0x4e8cf0` + `FUN_00578110` animate | control vector | control record; capture pin x16..235 @y536 | `Jamgauge_left_bar.ojs` / `right_bar.ojs`, `Jam_gauge_text.ojs`; label anchor +`(29,2)` | `ev_577ce108…`, `ev_527329cb…`, `docs/playing-hud-pins-843.md` |
| Bottom tally strip / panel | `FUN_004ed650`, `0xed650` creates `Playing_Exit.ojs` first, then chat window, `Normal_TimeBar.ojs`, `BpPoint_Left_bar.ojs` in that order; strip body painted by control `+0x24` | early in the control vector (creator order pinned for these four) | `State_Playing.bnd` entries 213–229, 17 rects paired by ordinal `(code&0xFFF)-1` | `Playing_Menu.ojs` (BACK3, slot 93, anchor `(204,558)`, 596x42, frame 0, opaque); `Normal_TimeBar.ojs` (489,556) 254x10 | `ev_bc892c36efad2a5cfe7fdf0a793eef5be25fa4104f0cf579cdc1c2db7db6a7fd`, `docs/strip-panel.md`, `docs/bnd-semantics.md` |
| Cover / disc art | no Playing-state writer found for a cover/disc control in the decompiled arms | OPEN — next step: a full image sweep for `Winner_image.ojs` / album-art codes on the active Playing vector | `State_Playing_network.bnd` adds `Winner_image` at `(265,472)` and `Challenger_image` at `(410,472)`, but the four verdict ids are negative (dead controls) | `Winner_image.ojs`; `docs/playing-runtime-paint.md` records the ids as reason X (creator-only, zero consumers) | `ev_e4351fa9027bb7c967f9334687612e570cb7a513b18ec1ba743883e36d1ca5cb`, `ev_f2e121a7a5093f2c2a5ee6c220aeb5ea90a5d4f14f2ac85abf997ad3f28a79da` |
| Per-seat avatar chrome | `FUN_004da630`, `0xda630` → `FUN_004e00d0`/`0xe00d0`, `0x4e01d0`, `0x4e0350`, `0x4e0490`, `0x4e0ff0`, `0x4e1470`, `0x4e08b0` | control vector; builder runs from `FUN_004ed140`/`0xed140` on `FUN_004efe70`/`0xefe70` tick | `Map_Avatar.bnd` rect `ordinal*0x10`; `Avatar_Info.bnd` rects `0/0x10/0x20/0x30/0x90/0xa0..` | `0x1B700001+ordinal` avatar, `0x1B500009+seat` shadow, `0x1B400011` level, `0x1B400019` nickname, `0x1B500021` plate, `0x1B500051` rank | `ev_bc892c36…`, `ev_0320b6b70226b7780d26dbae5cafe02afd4545a51f5c31265a68547e572be1ef`, `docs/playing-slot-chrome.md` |
| Per-seat effect overlays (OHM / jam) | `FUN_004da630` → `FUN_004e0b00`, `0xe0b00` and `FUN_004e0bf0`, `0xe0bf0`; animation in `FUN_0042f040`, `0x42f040` | control vector, created in the seat builder's second loop | seat base from `Avatar_Info.bnd`, OHM at base y+`0xc`, jam effect centered on base rect | `OHM_1..8` `0x1B5000BA..C1` (`ohm.ojs`); `OHMEFFECT_1..8` `0x1B5000B2..B9`; `EFFECTJAM1..8` `0x1B50009A..A1` | `ev_e4351fa9027bb7c967f9334687612e570cb7a513b18ec1ba743883e36d1ca5cb`, `ev_cb619616...` |
| Chat bubbles | `FUN_004e11d0`, `0xe11d0` / `FUN_004e12a0`, `0xe12a0` | control vector | control blocks at `0x11c` stride, seat base offset | `0x1B500031..38` popup frames, `0x1B400039..50` caption lines | `ev_0320b6b7…`, `docs/playing-runtime-paint.md` |

### Database slots (archive-side pin for the control sheet)

`FUN_00547db0` (VA `0x547db0`) loads the `.bnd` rect sheet; the Playing setup
calls it with `2` and either the control-list base `state+0x50+0x18`
(`FUN_004ed650`) or the literal `"State_Playing_network.bnd"`
(`FUN_004e5d90`). See `ev_bc892c36efad2a5cfe7fdf0a793eef5be25fa4104f0cf579cdc1c2db7db6a7fd`
and `ev_48752625356dca3affb6d282798979a8f7f8f404b97f7a3f1c6b0bcdbcd3f3a6`.

## 6. Named OPEN arms (do not guess)

1. **Exact numeric z of the control vector.** The insertion push lives in
   the derived control's vtable `+0x10` create method; the create calls are
   spread over `FUN_004ed650`, `FUN_004e5d90`, `FUN_004dbdd0`, `FUN_004e8cf0`,
   and the `+0x68/+0x6c/+0x70/+0x74` appliers. Next evidence step: one
   stopped-state read of `[state+0x44..+0x48]` and of the child vectors
   `[ctrl+0x50..+0x54]` in a fully entered Playing state, then map each
   pointer to its control code.
2. **Which BACK1 writer wins `+0x53c`** (synthetic `0x4dc750` vs the
   underscore applier `0x4e7850`). Both write the same slot shape; the
   archive bodies differ only under the `Note_BG` strip. Next step: a
   stopped-state watch of the `+0x53c` slot in a live Playing frame.
3. **Measure/groove-line dispatch cadence** relative to the note messages.
   Next step: log dispatcher messages on a live frame.
4. **Tail style table `0x67fe8c`** consumer: the body painter passes the
   table-driven handle to `FUN_0056f1d0`, but the table's option mapping has
   no pinned caller. Next step: REA dossier of `FUN_0056f1d0`'s handle read.
5. **Cover/disc art**: the verdict ids in the network sheet are dead
   (creator-only, no consumer). If a cover exists in 7.55 it is in an
   untraced control; next step: a full image sweep for an active writer.
6. **Pill HUD / score-panel numeric positions** in the control vector are
   not pinned; the tier scorer is pinned (`FUN_00570510`), the vector index
   is not.

## 7. Divergences already present in our paint path (findings only)

No Rust code was changed by this lane. The table compares
`crates/o2jam-shell/src/screens/game/mod.rs::paint_playing`,
`crates/o2jam-shell/src/playing.rs::LivePlay::paint` / `paint_action_layers`,
and `crates/o2jam-shell/src/screens/paint.rs` against the exe arms above.
"Exe" is the static spec; "our" is the current code. These are findings for
the bug lanes, not fixes.

| # | layer | exe order (static) | our order | divergence | evidence | status / guard |
|---:|---|---|---|---|---|---|
| 1 | receptors / key beams | after notes and after the rating-expiry step: G6 follows G2–G4 in `FUN_00571060` | tall tutorial STEM frames stay in `paint_highway_shell` (backdrop family); only the small receptor PAD frames paint after `paint_notes_over_staged` (true G6), and procedural rest pads are gone (Item C 76716502) | resolved: the staged pad wins the overlap pixel; stems no longer cover the highway | `ev_7ffc76bc…`; `crates/o2jam-shell/src/playing.rs` (`paint_curtained_highway`), (`paint_highway_shell`) | DIVERGENT (fixed) — guard `receptor_paints_over_note_at_overlap` now stages a pad and asserts its ink wins; stem/pad split by frame height vs 2×pad_h |
| 2 | note layer vs. the control pass | notes are painted in the tick-driven gameplay pass; control bodies are painted later by `+0x24` | `ScreenGame::paint_playing` paints the highway (including notes) first, then `paint_foreground_placements` — same broad order, **but** key-down/effect controls that the exe paints in the C chain are painted by our `paint_action_layers` inside the highway pass | our hit effects and jam/gauge flashes are in the wrong sub-pass relative to staged HUD art | `ev_59175ae2…`, `ev_9c31ab1a…`; `crates/o2jam-shell/src/screens/game/mod.rs:14461` | OPEN — split effect controls into C chain (§6) |
| 3 | measure / groove lines | dispatcher message `7`, row from `0x791d34`/`0x791d30`, painted in the gameplay pass | no measure-line arm in `PlayView::paint_highway_shell`; the judgement line is a staged fill | missing layer, not merely misordered; port attempted from statics insufficient (sprite from `FUN_0056b1c0`, row globals) | `ev_8d12957…`; `crates/o2jam-shell/src/playing.rs:2161` | OPEN — next evidence: breakpoint log of dispatcher messages on a live frame (§6.3) |
| 4 | long-note body/effect/tips | `FUN_0056e170` case 6: body → optional tail effect → head at `param_3` → head at `param_4` | `paint_action_layers` paints hold tails, then armed heads, then bursts; the tip/end order inside `paint_hold_tails` is not the dispatcher's two-end order | possible head/tip ordering divergence; needs one paired capture before a verdict | `ev_8d12957…`; `crates/o2jam-shell/src/playing.rs:3744` (`paint_action_layers`), `:3175` (`paint_hold_tails`) | OPEN — paired capture of tip order |
| 5 | staged BACK2 image | image 0 only — no exe writer for `0x1B500072`, image 1 never paints | `avatar::playing_member_frame` cuts `Note_BG.ojs` to frame 0 — aligned | no divergence, recorded so reviews do not re-litigate it | `docs/notebg-cover.md`, `ev_001b9cdf…` | CONFORMING (aligned by statics) |
| 6 | bottom strip panel | `Playing_Menu.ojs` (single opaque frame) painted in the C chain after the backdrop and over the venue strip's x204..800 band | `paint_foreground_placements` paints the staged strip after the highway — aligned in broad order, but our `paint_panel_strip` also paints a procedural strip inside the highway pass | duplicate procedural strip under/over staged art; which row wins is a capture question | `docs/strip-panel.md`, `ev_9c31ab1a…`; `crates/o2jam-shell/src/playing.rs:3659` (`paint_panel_strip`) | OPEN — capture question pending |
| 7 | per-seat chrome and effects | created by `FUN_004da630` from `Avatar_Info.bnd`/`Map_Avatar.bnd` and drawn in vector order | `paint_playing_slot_chrome` and `paint_playing_avatar_animations` run **after** all staged placements and after the avatar scene | chrome z is independent of the C-chain vector; exact divergence pending OPEN 1 | `ev_bc892c36…`; `crates/o2jam-shell/src/screens/game/mod.rs:14528`/`:14536` | OPEN — stopped-state vector dump (§6.1) |
| 8 | chat bubbles | control vector created by `0xe11d0`/`0xe12a0`, drawn by the same `+0x24` pass | `paint_playing_chat_bubbles` runs last, after chrome | same caveat as row 7 | `ev_0320b6b7…`; `crates/o2jam-shell/src/screens/game/mod.rs:14544` | OPEN — stopped-state vector dump (§6.1) |

## 8. Evidence-id shorthand used in the tables

The tables abbreviate the following ids (each was issued by REA against the
pinned 7.55 image; full ids are repeated here so a reviewer can paste any
row directly into an evidence lookup):

| short | full evidence id |
|---|---|
| `ev_001b9cdf…` | `ev_001b9cdf148379772cb44f7d2713f6a33166dd20e1081f8a8b76ea221449a532` |
| `ev_02068077…` | `ev_020680772c0ad0faaa0ee2c4bc2871976b03c8b81d90bf7bbcb79b77276673fc` |
| `ev_0320b6b7…` | `ev_0320b6b70226b7780d26dbae5cafe02afd4545a51f5c31265a68547e572be1ef` |
| `ev_4a50fd5c…` | `ev_4a50fd5c290fc44b1623def21d3897e7d0a78680249392c15c36e344b6e35c62` |
| `ev_4e804f5c…` | `ev_4e804f5ca4f64615d1506f181317807ac3a602dc6fb55c43cf2a23890b50216f` |
| `ev_527329cb…` | `ev_527329cbdd285b8c86f4254ae9c33302e0a4238d72a951d5e93538a24b0d3f8a` |
| `ev_577ce108…` | `ev_577ce108fbcb88a8b71b7ae9c163bda14606062fb0fe93bf9b46ad02a8277307` |
| `ev_59175ae2…` | `ev_59175ae2d820bb13a3efec105d9d71e5d00d735637cbac64fd21dc205b2b402e` |
| `ev_7ffc76bc…` | `ev_7ffc76bc6268906c87b101583f57e9c0b4cd8fb3e1f1b4b3e30c41282ce7107f` |
| `ev_80c797db…` | `ev_80c797db976673af7e80d84a4553031f04178badabfaa6163fb17cd54fe968d7` |
| `ev_8d12957…` | `ev_8d12957b4dd9dbfc885335a496c71f49cff9f2b2b60bb6ee0a23cab5330b6b6f` |
| `ev_9c31ab1a…` | `ev_9c31ab1a0be235864812b6556ed9745d6b504826dca5a1d4567309866e1a1dd2` |
| `ev_bc892c36…` | `ev_bc892c36efad2a5cfe7fdf0a793eef5be25fa4104f0cf579cdc1c2db7db6a7fd` |
| `ev_ebbe78ba…` | `ev_ebbe78ba727c66e0340151f5f3cf7064f27c12573fde86a67a26985001cabac6` |
| `ev_cb619616…` | `ev_cb6196161561a450741841bfb258643ebb307626bcf0990c48974278e2a8ba36` |
| `ev_e4351fa9…` | `ev_e4351fa9027bb7c967f9334687612e570cb7a513b18ec1ba743883e36d1ca5cb` |
| `ev_f2e121a7…` | `ev_f2e121a7a5093f2c2a5ee6c220aeb5ea90a5d4f14f2ac85abf997ad3f28a79da` |
| `ev_956f84d9…` | `ev_956f84d937eb49045f03d5a246471f01f2be628783afef7b537e87043f1e66e7` |

## 9. Verification note for reviewers

Every VA above is file offset + `0x400000`. To re-read a row, call REA
`procedure_pseudo_code` on the VA with `detail: "complete"` (or
`procedure_assembly` when the order matters at instruction level), and check
the returned `evidence_id`. The vtable rows were read with `read_bytes`
at `0x64addc` for 140 bytes; the first 128 bytes are
`ev_ebbe78ba727c66e0340151f5f3cf7064f27c12573fde86a67a26985001cabac6`.
This lane added no guards: it is a spec lane, and the guards that pin the
behaviour live in the bug lanes that consume this document.
