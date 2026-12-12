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
   judge registration stays OPEN. Next: pin when the
   song-start word latches relative to the first-4014 cue and
   the feed epoch before any rerun; witnesses remain a life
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
   epoch = cue + 5500 ms chart lead-in).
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
