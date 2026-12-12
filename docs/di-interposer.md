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
   as rated strikes. Next step: inspect the buffered-branch
   statics (`FUN_00544ca0` flag branches) for what the judge
   discards, or feed the pinned chart schedule at the note
   heads instead of the blind rotation; witnesses remain a
   life deviation with nonzero Bonus, then slot-13/BP.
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
   or the buffered branch (bit set)? Default `both` feeds both paths; the
   mutually exclusive branches in `FUN_00544ca0` should prevent double-fire.
3. Per-lane judged counts and the `4016` tally with a DIK sweep must confirm
   the runtime key table before the full chart replay is called a parity leg.
