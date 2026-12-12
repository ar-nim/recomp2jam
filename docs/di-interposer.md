# DirectInput interposer (#699)

The exe reads gameplay keys from DirectInput, not window messages. SendInput
worked for UI clicks but never reached the device state that the Playing input
code polls. This tool fronts `DINPUT.DLL::DirectInputCreateA` with a fake
DirectInput object for the exe leg of chart replay.

## Feed path

```text
chart864-l1-groups.txt
  -> di-interposer-feed (Rust): <song_ms>:<DIK> groups + epoch -> feed.bin
  -> dinput.dll stand-in (C, PE32): feed.bin -> GetDeviceState / GetDeviceData
  -> exe input object: DIK bit 7 = press; buffered flag bit 7 = press
```

- `crates/di-interposer` parses the schedule, expands one press and one release
  per DIK (default hold 80 ms), and writes a 16-byte-header / 16-byte-record
  binary feed. Times are absolute Unix milliseconds; the epoch comes from the
  wire's first C2S `4014` life tick plus the measured chart lead-in.
- `tools/di-interposer/dinput-interposer.c` answers the vtable slots the exe
  uses: `+0x24` `GetDeviceState` (0x100 bytes), `+0x28` `GetDeviceData`
  (16-byte records), plus setup slots (`SetProperty`, `SetDataFormat`,
  `SetCooperativeLevel`, `SetEventNotification`, `Acquire`/`Unacquire`).
  A worker thread signals the notification event at each scripted transition.
- `scripts/di-interposer-run.sh` builds both halves and prints the launch
  environment. It never boots the exe. The boot leg exports
  `DI_INTERPOSER_SCHEDULE`, `DI_INTERPOSER_MODE` and `WINEDLLPATH` and starts
  the client normally. `DI_INTERPOSER_LOG` (off by default) additionally
  enables the DLL's flushed load log; the runner's `--di-interposer-log`
  sets it per pack. Mouse `GetDeviceState` mirrors host cursor
  deltas/buttons (`GetCursorPos`/`GetAsyncKeyState`) so UI clicks keep
  working under the interposer. The script converts the feed path to a Windows path
  with `winepath -w` when available; the DLL reads no feed (all keys zero) if
  the path cannot be opened.

## Build and test

```sh
cargo test -p di-interposer
bash tools/di-interposer/build.sh /tmp/di-interposer-out
bash scripts/di-interposer-run.sh --epoch-ms "$EPOCH_MS" --out-dir /tmp/di-pack \
  --schedule ~/scratch/evidence-playing/chart864-l1-groups.txt
```

`DI_INTERPOSER_PINNED_SCHEDULE=/path/to/chart864-l1-groups.txt cargo test -p
di-interposer` adds a guard that the pinned file still has 403 groups.

`winegcc -m32` cannot link here: this host lacks `gnu/stubs-32.h` and
`/usr/lib/wine/i386-unix`. The build script therefore compiles the same C with
`gcc -m32` against Wine's PE headers and links PE32 with `ld -m i386pe` against
Wine's i386 import libraries. It verifies the PE architecture and the
`DirectInputCreateA` export with `winedump dump -j export`.

## Evidence and remaining work

Behavior pins are in `/home/arnim/scratch/di-interposer-findings.md` and the
static leg's `/home/arnim/scratch/evidence-static-findings.md` (#627). The exe
is the oracle: OTwo.exe 7.55, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.

OPEN for the next evidence window:

1. Load settlement (2026-12-12, interposer-settle follow-up in
   `docs/captures/783596-rig-legs.md`): settled. The opt-in
   `DI_INTERPOSER_LOG` (off by default) proves the app-dir staged
   DLL loads and runs the full `FUN_00542ab0` setup for both
   devices; `WINEDLLPATH` alone loses to the builtin in a scratch
   probe. The earlier auth stall was the zero mouse state (the
   planet emblem keys off DI mouse polls; `03E8` follows the
   emblem click by ~2 s), fixed by mirroring host pointer deltas
   and async buttons into mouse `GetDeviceState` — the first
   DI-staged boot then authenticated and reached Waiting.
   Keyboard-feed registration is still OPEN at the judge (see
   below), but the reader now loads live. The rollout: the
   feed never loaded in the exe context in surv1; feed
   load/apply then also drove from every `GetDeviceState`
   poll (build `a4fd9b78`), and the unchanged survival rerun
   on that build (pack `surv-rerun1`) still produced no
   `feed loaded` line and no drain. Offline parse isolated
   the blocker in the reader itself: `read_feed_entries`
   rejected every release record (`(code & 0x100u) == 0`),
   contradicting both encoders (`DIK | pressed<<8`). That
   term is now dropped (press/release-pair guards pin both
   the encoder codes and the C validation; mutation-proved),
   and the unchanged survival pack on the fixed build
   (pack `surv-fix2`, 783596 record) logs `feed loaded
   count=600` and 415 `drained=1` polls — yet the life
   curve stays the unattended curve with zero Bonus and
   BP stays zero, so drained records still do not register
   as rated strikes. The discard is now pinned (static trace
   below): the Playing judge drops every event stamped before
   its song-start clock value, and the stand-in stamped from
   the feed origin. The C stamp now anchors on `timeGetTime()`.
   The unchanged surv-fix2 pack on that fix (pack `surv-clock1`,
   783596 clock-verify record) still logs `feed loaded
   count=600` and 417 drains, yet the life curve is
   tick-identical to unattended with Bonus zero and BP zero:
   judge registration stays OPEN. Next: pinned 2026-12-12
   (latch-timing trace below): the latch fires 2000 ms after
   the starter stamp, in the same tick that sends the first
   4014, so the feed epoch is now cue + 2000 ms. The
   unchanged surv-fix2 pack on that epoch (pack
   `surv-lead2000-1`, 783596 lead2000-verify record) still
   logs `feed loaded count=600` and 449 `drained=1` lines,
   yet Bonus is zero at every tick and BP stays zero:
   judge registration stays OPEN. Next: pin the residual
   note-head-scale slack (stopped-state latched `+0x834`
   read against the DLL first-stamp log) before trusting
   the epoch to +/-25 ms; witnesses remain a life
   deviation with nonzero Bonus, then slot-13/BP.
   Consumer statics since pulled: the input thread `FUN_00544ca0`
   (file `0x144ca0`, batch `ev_3b04ec0e3562b73def34a6b9f0cb66287a7875d4018b68dfe213e7a9ff2b75f5`)
   blocks on the notification event, then drains `GetDeviceData`
   (+0x28, 16-byte records, count 0x20) across four flag branches
   into edge-triggered posters (`FUN_00544b50` raw-DIK table scan,
   file `0x144b50`); device setup is `FUN_00542ab0` (file `0x142ab0`,
   `ev_107405edd97dc7e56417401645e447d7846ca2eb15aa25466cf8efc9dac0dfc7`).
   The DLL worker therefore retries the feed load from boot — the
   exe never polls before its first event wait fires — and the
   drive writes the feed on the first 4014 cue (`--playing-wire-mash-di`,
   epoch = cue + 2000 ms song-start latch; see trace below).
2. Does the Playing object use the polled branch (`+0x7c` bit `0x8000` clear)
   or the buffered branch (bit set)? SETTLED (trace below): buffered
   mapped. Default `both` feeds both paths; the mutually exclusive
   branches in `FUN_00544ca0` should prevent double-fire.
3. Per-lane judged counts and the `4016` tally with a DIK sweep must confirm
   the runtime key table before the full chart replay is called a parity leg.

## Buffered-discard trace (2026-12-12, static, no rig)

Exe `OTwo.exe` 7.55, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2 via REA. Own-words spec; functions by VA (`file =
VA - 0x400000`). Batches: `ev_c328e829…`, `ev_fa1eff40…`,
`ev_13827d6e…`, `ev_4d483352…`, `ev_247c398a…`, `ev_3540a64b…`,
`ev_1d959dcd…`, `ev_448ea4e1…`, `ev_80037d3a…`, `ev_959d4422…`,
`ev_33d98ab8…`, `ev_bea2e687…`, `ev_07b25d97…`, `ev_34e7caf0…`,
`ev_5f08d324…`, `ev_21e393bb…`, `ev_a01cde44…`, `ev_a3fe2005…`,
`ev_964eeb4e…`, `ev_539ad6c1…`, `ev_47e0e0ac…`.

Object and setup. The input-manager init `FUN_00545dd0`
(file `0x145dd0`) creates two bounded queues (capacity 100) for
keyboard and mouse events, builds the 0x4b8-byte input object
(ctor `FUN_005420a0` file `0x1420a0` → member init
`FUN_00542260` file `0x142260`: runtime flags `+0x7c = 0`,
scancode-map pointer `+0x84 = &DAT_0067ebb0`), sets mode word
`+0x30 = 6` (`FUN_00542770` file `0x142770`), then enters the
device ctor `FUN_00542490` (file `0x142490`):
`DirectInputCreateA` (instance `0x400000`, version `0x700`),
keyboard setup `FUN_00542ab0` (file `0x142ab0`,
`ev_107405edd97dc7e56417401645e447d7846ca2eb15aa25466cf8efc9dac0dfc7`):
create keyboard device (`+0x38`), and because mode bit `0x2`
is set, start the input thread (`FUN_00544bb0` file `0x144bb0`,
`ev_27789ee8550b68c8993ffe1f697acb6935bc457b6f57021613e67845ccea7c2c`:
thread entry `FUN_00544ca0`, handle at `+0x4a8`, priority 1,
never joined) before `SetDataFormat` (256 objects),
`SetCooperativeLevel` (flags argument 6), and the buffer-size
property (0x20 records) when mode bit `0x2` is set. The key
loader `FUN_00543290` (file `0x143290`) fills the 0x25-byte
scancode table at `+0x344` (slots 1–7 are Option.ini `KEY_1`…`KEY_7`,
defaults DIK `0x1f 0x20 0x21 0x39 0x24 0x25 0x26`) and the global
128-byte map at `0x67ebb0`: lane DIKs map to 1–7, every other
DIK maps to 0.

Thread branches. `FUN_00544ca0` (file `0x144ca0`,
`ev_3b04ec0e3562b73def34a6b9f0cb66287a7875d4018b68dfe213e7a9ff2b75f5`)
registers a notification event (vtable `+0x30`) and a stop
event (stored at `+0x4b0`), then loops on a 500 ms wait over
both. Only a notification wake drains; a timeout loops without
draining. Branch selection each iteration, in order:

- flags `+0x7c` bit `0x10` set: direct buffered. `GetDeviceData`
  (`+0x28`, record 0x10 bytes, in/out count 0x20); success only
  on result 0; posts the raw record offset (`dwOfs`) as the
  code with press/release 1/2 from data bit `0x80` and time 0
  (`FUN_005429b0` file `0x1429b0`); any failure clears bit
  `0x10`.
- bit `0x10` clear, mode `+0x30` bit `0x10` set: table-scan
  buffered. Requires bit `0x100`; success only on result 0;
  poster `FUN_00544b50` (file `0x144b50`) linearly scans the
  `+0x344` table (0x25 entries, first match) and posts the
  table index; failure clears bit `0x10`.
- bit `0x10` clear, mode bit `0x10` clear, bit `0x8000` set:
  mapped buffered. Requires bit `0x100`; success on any
  non-negative result (result `-0x7ff8ffe2` = `0x8007001e`
  re-acquires via `+0x1c` and retries once). Per 16-byte
  record (`dwOfs`, `dwData`, `dwTimeStamp`, `dwSequence`):
  index = map byte at `+0x84` + `dwOfs`; index 0 drops the
  record. Edge state dword at `+0x188 + idx*4`: a press
  (`dwData & 0x80`) posts only from stored 0 (stores 1, sets
  pending word at `+0x36c + idx*4` to 1); a release posts
  only from stored nonzero (stores 0, sets 2). The mapped
  poster `FUN_00542a20` (file `0x142a20`, no lock) converts
  `dwTimeStamp` (signed 64-bit) to a double and queues
  `{code=idx, kind=1|2, 0, stamp-double}`.
- all clear: polled. On wake with bit `0x100` set: clear the
  pending words (`+0x36c`, 0x94 bytes), read device state
  (`+0x24`, 0x100 bytes into `+0x88`, same re-acquire retry in
  `FUN_005441b0` file `0x1441b0`), edge-detect each of 0x25
  table slots against `state[table[idx]]` bit `0x80`
  (`FUN_00544a40` file `0x144a40`), then post nonzero pending
  words (`FUN_00542810` file `0x142810`). The synchronous
  twin `FUN_00542790` (file `0x142790`, called from the
  manager update) runs the same scan only when mode bit `0x1`
  and flags bit `0x100` are both set — with mode 6 it is
  skipped for the keyboard.

Queue sink. Both posters push into the bounded queue through
`FUN_00545910` (file `0x145910`): node words at `+0x10` code,
`+0x14` kind, `+0x18`, `+0x1c`, `+0x20`/`+0x24` (the stamp
double, or zero on the raw/posted paths). At capacity the
oldest node is evicted. The raw poster takes the queue lock
(`+0x14`); the mapped poster does not.

Flag values. The setter `FUN_005426d0` (file `0x1426d0`)
stores `+0x7c = flags`, flush-drains the device once when
`flags & 0x8010` (32 records discarded), then clears the
state buffer (`+0x88`, 0x100 bytes) and edge state (`+0x188`,
0x94 bytes) via `FUN_00543d50` (file `0x143d50`). UI-family
enters pass `0x304` (polled branch); the Playing-family enter
`FUN_004dbdd0` (file `0xdbdd0`) passes `0x8300` (bits `0x8000`
+ `0x100` + `0x200`); its teardown `FUN_004d9070` (file
`0xd9070`) passes 0. So Playing runs the mapped buffered
branch: codes 1–7, edge-gated, stamp carried as a double.
This matches the surv-fix2 load log (two pre-feed flush
drains at room/Playing enters, then 415 thread drains).

Consumer gates. `FUN_004e15f0` (file `0xe15f0`) pops the
queue (`FUN_004341c0` file `0x341c0`: six node words) while
its count is nonzero. Codes 1–7 take the lane arm: a press
(kind 1) forwards only when the mode byte `DAT_0077cd33` is
5 or 6 and (`DAT_007789e6 == 0`, or `DAT_007789e6 == 1` with
`DAT_0077ee86 != 3`); a release (kind 2) forwards
unconditionally. Codes 0 or above 7 take a UI arm behind a
once-latch — raw DIK codes would die there. The forward
`FUN_005714b0` (file `0x1714b0`) inverts the pressed word
(kind 1 → byte 0 = key-down, kind 2 → byte 1 = key-up) and
passes the stamp converted to a 32-bit integer
(`FLD` double / `FISTP` at files `0xe1777`/`0xe179b` and
twins) into the ring producer `FUN_00577ff0` →
`FUN_00579b80` (file `0x179b80`): lane ≥ 7 drops; per-lane
edge flags at `+0x408[lane]` (init 1) accept key-down only
from 1 and key-up only from 0; the 128-slot ring (8-byte
events `{u16 lane, s16 pressed, u32 time}`, head `+0x400`,
tail `+0x404`) drops when full.

The discard gate. Per frame the dispatcher `FUN_00575d70`
(file `0x175d70`) runs only when play state `+0x828 == 2`
and `+0x840 == 0`; its lead-in arm latches
`timeGetTime()` into the song-start word at `+0x834`. The
mode-0 keydown judge `FUN_00576540` (file `0x176540`) pops
ring events and, before any warp or tier test, discards
every event whose time word is below `+0x834` (unsigned
compare at file `0x1765xx` head of the pop loop); survivors
map `(event_time - song_start)` through the piecewise warp
`FUN_0057a240` (file `0x17a240`, sentinel `1e9` past the
table) to chart milliseconds and tier against the nearest
unjudged head (bounds 7/0x13/0x1a ms, bits `0x10`/`0x20`/`0x40`
into record word `+0xe`). Builtin DirectInput stamps ride
the multimedia clock, so they clear the gate. The stand-in
stamped `target - origin_ms` (near zero, 0–~43000) — below
any `timeGetTime()` song start — so all 415 drained records
were popped and discarded at the judge, presses and
releases alike: unattended life curve, zero Bonus, BP zero.
Cooperative level, sequence numbers, and the result-code
filter (`>= 0` / `== 0`; the stand-in returns 0) are not
gates on this path; the drop is purely the stamp clock.

Fix landed with this trace: `enqueue_event` now stamps
`timeGetTime() + (target - apply_now)` (scripted spacing
kept, multimedia clock), `build.sh` links `winmm` for
`timeGetTime`. Seam guard
`test_di_stamp_rides_multimedia_clock` pins the form;
mutation proof: restoring the origin stamp turns it red.
Suites: `cargo test -p di-interposer` 10 PASS, wire-mash
Python suite 19 PASS, DLL rebuilds clean (PE32, export
verified). Next step, exact: rerun the unchanged surv-fix2
pack command from the 783596 record; witnesses in order
`feed loaded`, `drained>0`, then life deviation with
nonzero Bonus (the rotation need not survive to chart
20.7 for the registration witness); only then slot-13
energy and the BP cycles. The note-head-timed feed is no
longer required to explain the discard.

## Song-start latch trace (2026-12-12, static, no rig)

Exe `OTwo.exe` 7.55, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2 via REA. Own-words spec; functions by VA (`file =
VA - 0x400000`). Key batches: dispatcher+judge+warp
`ev_c7d7de6a305069e0aa3a3bbd80aa6249fa8cb40f1b38d529381b58bd4198c2c`,
dispatcher assembly `ev_3bd8fe26c05d1511d5cce9e11d706621db9e0bb273f98a5e0c9ba8e43c4ae12c`,
starter+adjuster+4014-entry `ev_83126e9c810052ac2b024a9726c964d0bc1985e1b80a33166a59ecaf5a2d8a79`,
operand sweeps `ev_a037344dba12c5b295f018e7d00a2726dabff7ba59fa98eebdb9cdd9ed1234f9`
(+0x834) and `ev_2151fde6edf849c8c565274b347ac8340fe9bae1a4a054503700849dce1481e1`
(+0x840), callers `ev_3360f8ac1ed8f1386ea2e2ed25ff41b3962906348e176a1395d7982794bae376`
(starter), `ev_d7634a245a143eefe3817aae12d6e41457cc2ad34107495a1bb030c5d25baf63`
(song-start), `ev_629b2af226d31b3bae4a0bb67cb62c162391200aa54e3bb777d5ef658806c9ae`
(4014 entry), chain batch
`ev_aa3f03a77d68663673820e4deec0728745bb4e9924dbb75126a9c28ef6300651`
(song-start, adjuster wrapper, Playing tick, play advance, phase
getter), handoff batch
`ev_c12d5791384b217d9fa676cbc4bef83c98c353a2a633cd9ef43fa0c6518ad5d1`
(handoff, timed arm, mode-4 arm), setter helpers
`ev_09b6ee64ad8477015181461f7cc11eb2185a7059350fd170a773ede81820b84d`,
4014-entry assembly `ev_d87c1970b3ab707d3f9ed0db0f38bea99d1132334187ff3687fd9ab970ca2f7a`,
judge instructions `ev_6875a5dfdf256405c10608bc4bed50df8d87a7b44c33f3aa453f0fc3bc07018b`,
loader `ev_a47207d4a2aab698e2deb36c6929eb226ea2696c34091fb5851ed389ed6acce4`,
warp-row inserters `ev_be53d920ea80948292cbea5252258a1523a4da4a11d20b4ac8a8c6c02afa4b43`,
consumer assembly `ev_6482bfaf63ecb4c197e05089388c8f093bb5f03b15272011f63cb2be19cd5acf`,
adjuster call site `ev_c1674a556fa36f755af00231b0d7b6df04a13010bb9f1da188c8f8b6480f2509`.
Prior judge batch `ev_d89f2dd80748…` unchanged.

Starter. Song-start `FUN_005702b0` (file `0x1702b0`) sets the
phase word at song `+0x3c` to 2, installs the rating sink, then
calls the starter `FUN_005759e0` (file `0x1759e0`) last. The
starter reinitialises the lane cursors, stores a fresh
`timeGetTime()` reading into the song-start word `+0x834`
(store at file `0x175be0`), copies `+0x708` into `+0x844`, sets
play state `+0x828 = 2` and the lead-in word `+0x840 = 1`
(file `0x175c0e`). Callers pin the chain: starter sole caller
is song-start; song-start sole caller is the handoff below.

Handoff and cue, same tick. The timed arm `FUN_004ea800`
(file `0xea800`) arms a target of `timeGetTime()` plus the
relay averaged-latency word, and when the target is reached
with the relay-ready word set it calls the handoff
`FUN_004db6e0` (file `0xdb6e0`) synchronously. The handoff
sets the cue-mode byte to 5 (setter `FUN_00540110` writes the
byte at singleton `+0x33`) and, in NORMAL mode (word
`0x77ee84 == 0`), calls song-start and then a mode-word
setter (`+0xa20 = 0`). The Playing tick `FUN_004ea8b0`
(file `0xea8b0`, vtable slot `+0x14`) runs its mode-4 arm
first (which reaches the timed arm and thus the handoff),
then reads the phase word through `FUN_00570a50` (song
`+0x3c`): value 2 calls the entry `FUN_004eaec0` in the same
tick invocation. Its assembly shows the entry arm: cue-mode
byte 5 (just set by the handoff) copies the stats template,
sends opcode `0xfae` (4014) through the state wire-send slot
`+0x84` (file `0xeaf3b`), then sets both mode holders to 6
and seeds the 1000 ms timer at state `+0x530`. The recurring
life arm (life word nonzero, member count above 1, the same
1000 ms timer helper on state `+0x534`) sends further 4014
ticks on the 1 s cadence the packs show. So the first-4014
cue and the starter stamp are in one tick invocation, starter
first: cue wall = starter wall + sub-frame call-path time.

Latch. Per frame the play advance `FUN_00571060`
(file `0x171060`) passes a fresh `timeGetTime()` to the
dispatcher `FUN_00575d70` (file `0x175d70`). With
`+0x828 == 2` and `+0x840 != 0` it takes a fresh
`timeGetTime()` (file `0x175d98`, IAT `0x63f4f8`), subtracts
`+0x834` (file `0x175da7`) and compares unsigned against
`0x7d0` = 2000 ms (file `0x175dad`); below 2000 it returns 1
and does nothing else. At the first frame reaching 2000 ms
it stores that same reading into `+0x834` (file `0x175dba`),
clears `+0x840` (file `0x175dc3`), emits sink code 12 (the
NOP epilogue arm), and returns without running the normal
arm that frame. The latch value is therefore starter stamp
+ 2000 ms, plus frame quantization to the next dispatcher
call, on the multimedia clock throughout. Pump arm after
the latch: caller reading minus `+0x834` (file `0x175e0e`)
feeds the warp subobject at song `+0x418` — beat lookup
`FUN_0057a0f0` (sink 11 on change) and interpolation
`FUN_0057a240` (sink 8 carries warped value and raw elapsed)
— then the mode dispatch to the judges/scans.

Judge gate and warp origin. The judge head (file `0x17656f`)
compares the event time unsigned against `+0x834` and loops
(pops and discards) below it; survivors subtract `+0x834`
and warp through the same `+0x418` subobject before the
6/18/25 ms tier compares (files `0x176646`/`0x176655`/
`0x176664` fast arm, twins on the walk arm). The warp walks
rows keyed by their first word, interpolates their second
word, and returns the 1e9 sentinel past the table end
(empty table returns 0). The loader `FUN_00571d60`
(file `0x171d60`) builds those rows: cumulative milliseconds
and cumulative ticks both start at 0, the per-measure insert
(`FUN_00578af0`/`FUN_00579db0`) runs before the locals
advance by 192 ticks and `240000/BPM` ms, and tempo changes
insert through `FUN_00579f00` deduped on the tick-value
field. Rows are therefore (ms key, tick value, beat float)
with a (0, 0) origin, and the judge compares the warped
tick against the record tick field the loader stored from
the same cumulative counters. A tap stamped at latch +
chart offset judges at that offset, up to the sub-frame
slack below.

Other writers. The +0x834/+0x840 operand sweeps find the
same-object writers above plus one adjuster:
`FUN_00578080` (file `0x178080`) subtracts its argument from
`+0x834` and sets `+0x828 = 2`, reached only through
`FUN_005703c0` from the input consumer at file `0xe20e7`.
That site is the consumer UI arm for queue code `0x26`
release (codes outside 1..7, files `0xe2081`–`0xe20e7`): two
`timeGetTime()` reads bracket a song call and an audio call,
and early-minus-late (negative elapsed) is passed so the
song-start word shifts later by the bracketed duration —
a pause bracket. Lane feed codes are 1..7 and never take
the UI arm, and no other same-object writer is on the
starter-to-dispatcher chain (remaining sweep hits are the
same displacements on other objects).

Stamp arithmetic and surv-clock1. The stand-in stamps an
due entry at `timeGetTime() + (target - apply_now)`, so a
tap enqueued at its target carries approximately the
multimedia reading of that wall moment. Gate survival needs
stamp >= latch value. With epoch = cue + 2000 ms: first tap
stamp - latch is chart offset 0 plus (cue detection lag
minus dispatcher frame quantization), about +/- one frame;
a tap landing that far early is discarded harmlessly, and
taps at >= 200 ms offsets clear the gate either way. With
the old epoch cue + 5500 ms every tap cleared the gate but
judged about 3500 ms late in chart time — outside the
25 ms walk-arm tier window for every head, so no rated
strike, Bonus zero, unattended life: surv-clock1 explained
without any further gate. Offline corroboration only (the
statics above are the oracle): o2ma147 level-2 chart first
lane at 7200 ms, first BGM record at 2175 ms, 34th lane at
21300 ms, and the carved BGM ogg first sound at about
1.2 s, against pack anchors onset cue+5.2..5.5 s, first
life drop at tick 11 and death at tick 25 — cue+2000 fits
all three, cue+5500 fits none.

Port (one line). `DI_FEED_LEAD_IN_MS = 2000` in
`scripts/wine-scene.py` (was 5500, the measured cue-to-onset
proxy). Guard `test_di_feed_lead_in_matches_song_start_latch`
; mutation proof: restoring 5500 turns it red
(`AssertionError: 2000 != 5500`), restoring 2000 returns it
green. Suites: `cargo test -p di-interposer` 10 PASS; the
one Python guard file run targeted (2 PASS incl. the stamp
guard). No C change: the stamp form already anchors
correctly once the epoch names the latch.

Verdict: latch PINNED — starter stamp, same-tick first
4014, re-latch at first frame >= 2000 ms, multimedia clock,
epoch = cue + 2000 ms. Judge registration stays OPEN until
rerun. Residual slack OPEN for the note-head schedule only:
cue detection (10 ms poll plus tap lag) versus dispatcher
frame quantization against the 6/18/25 ms tiers; next step
for that scale is a stopped-state read of the latched
`+0x834` against the DLL first-stamp log. That read ran
2026-12-12 (783596 clock-compare follow-up): starter stamp
87977309 against DLL first stamp 87979797 gives a planned-
latch delta of +488 ms (frame quantization ≤ one frame),
not the 3500 ms scale, so the epoch stayed cue + 2000 ms
and the residual source (cue-detection chain versus
exe-side starter-to-send path) is OPEN with the tap-
receipt timestamp as the next step. Next step now,
exact: rerun the unchanged surv-fix2 pack command from the
783596 record (it picks up the new lead-in from
`scripts/wine-scene.py`); witnesses in order `feed loaded`,
`drained>0`, then life deviation with nonzero Bonus, only
then slot-13 energy and BP-nonzero.

## Note-head chart feed (2026-12-12, one rig attempt: registration OPEN)

One attempt ran on this build (783596 note-head record):
feed loaded (94 entries) and drained, but Bonus stayed
zero and the life curve was tick-identical to the lead2000
rotation pack, so judge registration remains OPEN with the
residual epoch/stamp slack as the next evidence step.

The blind rotation drained (449 records in the lead2000 pack)
but never registered, and the latch trace left the residual
note-head-scale slack open. This feed removes the blind
variable: presses sit at exact chart note-head times.

Generator: `di-chart-schedule` (new bin in
`crates/di-interposer`) reads an `.ojn` through `o2jam-file`
(`parse_ojn`, `parse_ojn_level_events`), builds the level with
`o2jam-game::build_level_chart`, and emits the existing
`<song_ms>:<dik>` schedule text with onsets from
`TempoMap::ms_at_tick` (the `tick_at_ms` inverse round-trips
per hit in the unit guards; lane DIKs are the pinned runtime
table `1f 20 21 39 24 25 26`, claims B37). Example:

```sh
cargo run -p di-interposer --bin di-chart-schedule -- \
  --ojn install-root/O2Jam/Music/o2ma147.ojn --level 2 \
  --start-ms 0 --end-ms 27000 --out <schedule.txt>
```

Drive: `--playing-wire-mash-di-chart <schedule>`
(`wine-scene.py`, forwarded by `rig-wine-run.sh`, recorded in
pack params as `wire_mash_di_chart=`). On the first-4014 cue
the spawner stamps the schedule at cue + 2000 ms (the latch
pin above) with the usual `encode_di_feed` layout; a release
sorts before a press at the same millisecond so a same-lane
head one hold after the previous head is not edge-dropped.
The C DLL is unchanged: the poll-driven feed load
(`a4fd9b78`) and the `timeGetTime()` stamp form stay exactly
as pinned. Guards: Rust `chart_schedule` tests (exact ms,
lane DIKs, inclusive window, round-trip; mutation of the
lane table goes red) and Python `di_chart_entries` / spawner
/ parser / runner tests (mutation of the release-first sort
goes red).
