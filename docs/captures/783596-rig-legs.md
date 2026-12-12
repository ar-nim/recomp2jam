# Rig captures 2026-12-12 — Tutorial swap, pan strike, BP mirror (783596)

Oracle remains the exe statics; these captures are the regression net
only. Client `OTwo.exe` 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(7.55, `VA = file offset + 0x400000`). Rig as configured 2026-12-12:
Wine 11.23, prefix `~/scratch/wine-prefix-ko`, Memoryer 7.2.0 on
`127.0.0.1:15010` (`memoryer_pid=808886`,
`memoryer_boot_epoch=1797036600`), probe pack `planet2` PASS
(`docs/rig-runbook.md` § Rig setup on a fresh host). Packs live in
`~/scratch/rig-captures-783596/` (git-ignored; hashes below pin them).
Worktree slot1 held this lane's game data; no slot was shared. No
copyrighted bytes are committed: packs, the swapped copy
(`~/scratch/run-full-tutswap`), and analysis wavs stay in scratch.

Verdicts in one line each:

- **Leg 1 (Tutorial entry swap): CONFIRMED by audio.** Page-2 slot
  plays the body now sitting in slot 2 (swapped-in `bgsplit-03`),
  correlations >0.99 against the other record's ≤0.34.
- **Leg 2 (pan strike): OPEN.** Two unattended Playing captures of
  `o2ma147` contain no sounding slot-13 strike (best template
  correlation 0.27/0.34, both pre-song), as the statics predict for
  misses in NORMAL mode. The timed-press arm was built but never
  reached in attempt 2 (Loading pixel gate).
- **Leg 3 (BP mirror `0x77ee6c`): OPEN.** No stopped-state lane works
  on this host yet (attach error 87; direct-launch READY death;
  join flake before the gdb read). Exact next steps below.

## Leg 1 — Tutorial.ojm mode-3 entries 2/3 swapped

Statics (oracle): entry `FUN_004f0950` (file `0xf0950`) cues record 1;
page tick `FUN_004f19e0` (file `0xf19e0`) calls `FUN_0042f870(page, 0)`
and `FUN_0041e0f0(page - 1)` writes the zero-based `page - 1` at bank
`+0x134` (evidence `ev_03e2cbf76118d7c4c28eebcf657b875623acd1b6828e7b33953cfd1e5a613b17`
plus the batches in `docs/audio-open-items-statics.md` OPEN-3).

Swap method (offline, on a reflink copy `~/scratch/run-full-tutswap`
of `~/scratch/run-full`; the original kept sha256
`8fe370b1432e…3a8fea`): `Tutorial.ojm` is the new-variant container
(counts 30 mode-2 at +4, 12 mode-3 at +6; mode-3 table at file
1813770, entries `0x24` B at +32 size, `[entry, data]` chaining;
walk lands exact on both tables and EOF 4471596). Records 2/3
(1-based) are chunks `bgsplit-02.ogg` (entry+data 210976 B at
2133477) and `bgsplit-03.ogg` (211379 B at 2344453). The two chunks
were swapped whole; the copy's walk re-lands exact and its mode-3
name order reads `01, 03, 02, 04, …, 12`. Copy sha256
`9aacee89b17b…1902bc`.

Capture (attempt 1 of 2, PASS):

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE \
  WINEPREFIX=$HOME/scratch/wine-prefix-ko \
  RIG_WINE_EXE=$HOME/scratch/run-full-tutswap/OTwo.exe \
  bash scripts/rig-wine-run.sh \
  ~/scratch/rig-captures-783596/leg1-tutorial-swap1 --target tutorial
```

`scripts/wine-scene.py` tutorial settle raised 8 s → 48 s so the tap
crosses the page-2 deadline (`13 * 2.4 + 1.4 ≈ 32.6 s` plus the
1000 ms latch). Pack: status PASS; manifest sha256 `a8b28e7f…5727347`,
provenance sha256 `76c8915c…ca8ed02`, audio sha256 `521b1fee…03a60da3`
(95.9 s, peak 0.0 dBFS, route=sink), tutorial.png sha256 `b46e147a…`
6 distinct screenshots; manifest/audio/cite all PASS. Drive log:
FIRSTSTEP clicks at wav ≈40–42 s (audio start 09:04:18).

Fingerprint (decoded bodies are OGG Vorbis stereo 44100, resampled
48 kHz mono for correlation; normalized sliding correlation):

- Control, record-1 body (`bgsplit-01`, 28.8 s) vs the entry segment:
  best 0.9914 at wav 45.11 s; bodies 02/03 score ≤0.06 there.
- Post-page-2 segment: `bgsplit-03` slices at body offsets
  4 s/8 s/12 s score 0.9935/0.9918/0.9947, all placing the body start
  at wav 73.91 s; `bgsplit-02` slices score ≤0.34 at the decisive
  offsets (one spurious 0.74 at 8 s offset, inconsistent with the
  other slices). Slice 0 s is weak for both (quiet intro under key
  sounds).

Verdict: at the page-2 boundary the exe plays the PCM in slot 2,
here the swapped-in `bgsplit-03` body — the statics' slot rule
(`page P` → record index `P - 1` at bank `+0x134`) confirmed on the
regression net. Pages 3–12 destinations are not audio-verified by
this leg; by the same pinned slot rule they are records 3–12.

Stopped-state half (attempt 2 of 2, OPEN): normal kit boot on
`:161` (800×600 Xvfb adoption) with winedbg attached to the running
`OTwo.exe` (unix pid 851751) failed at attach:
`Can't attach process cff27: error 87` (winedbg.log sha256
`239f8fa8…`). The drive never started; the client was stopped by
recorded PIDs. Next step, exact: re-establish the stopped-state lane
on this host (the `~/scratch/rig-stopped-state` lane from the
original host is absent here) — launch-under-winedbg per
`scripts/rig-winedbg-fuse.py` with the explorer-desktop drive, or
fix the attach (error 87 on Wine 11.23), then read
`[0x762b44] → P`, `[P+0xf6c] → state`, `bank = [state+0x518]`,
player `[state+0x51c]`, `bank+0x134` just after the page-2 deadline
(expect 1) with `player+0x164` (expect 2); one stop, queued reads,
kill by PID before `quit`.

## Leg 2 — o2ma147 pan-stepped strikes (raw 0x000e000e)

Statics (oracle): `FUN_005703f0` (file `0x1703f0`) derives pan step
from payload bits 16–19 (default 8) and calls `FUN_00551b20`
(file `0x151b20`); step 14 gives `(100 − 14·12.5)·−30 = +2250`
hundredths of a dB through `FUN_0054cd20` (evidence batches in
`docs/audio-open-items-statics.md` OPEN-6). A rated head sounds;
a NORMAL-mode miss is silent (`FUN_0056e170` miss arm gated on mode
word `0x77ee84 == 2`, `docs/audio-playing-cues-statics.md`).

Chart survey (offline walk, `o2ma147.ojn` decrypted per
`decrypt_ojn_new_format`, walks land exact): raw word `0x000e000e`
(slot 13, pan 14, volume default) occurs only at measure 8,
kind 7 (lane 5), subs 10/11/12 of 16 in levels 1 and 2 — chart
20.70/20.85/21.00 s at BPM 100. Slot 13 is `[WAV013]8 right gt 1`
(0.149 s stereo OGG; intrinsic RMS L/R ≈ 0.017/0.116). Centered
slot-13 lane payloads (`0x0000000e`) sit at measures 12/14/16/18.
Hard unattended life: 35 playable misses by measure 8 × −30 drains
1000 during measure 8.

Attempt 1 (unattended, hold 45 s): pack `leg2-pan147-1` (manifest
`ae7937b0…`, audio `3875422f…`, status FAILED on the Loading pixel
gate — `warm=0.159 badge=0.001` — while the song itself ran: wire
`4014` ticks 09:35:25→09:35:49 with life 1000→0). Template search
for slot 13 over the song window: best correlation 0.2716 at wav
63.94 s (pre-song); nothing at the pan-strike times. Attempt 2
(same gate failure, `warm=0.148 badge=0.000`; wire `4014` ×25):
best 0.3377 at wav 52.53 s (chart ≈0). No slot-13 strike sounded in
either unattended capture — consistent with the miss-silence
statics; no pan ratio can be measured from silence.

Drive changes made for this leg: `--playing-hold-seconds` and
`--playing-mash-key/start/end` in `scripts/wine-scene.py` +
`scripts/rig-wine-run.sh`, and a one-process `keytap` arm in
`scripts/sendinput-helper.c` (injector rebuilt, sha256 prefix
`6fbc08fdc1bb…`; a down+up pair across two Wine spawns is ~2 s,
one process is ~1 s). In attempt 2 the mash arm sat behind the
pixel-labelled Playing capture, which the Loading gate never
passed for music 147, so no press was sent.

Verdict: OPEN (2 attempts spent). Next step, exact: trigger the
mash on the wire cue instead of the pixel label — start tapping
lane 5 (`k`) at the first `4014` tick, chart window 18–27 s, so a
press sounds the candidate slot-13 sample (hit or empty-press arm);
then per-channel least-squares template fit at each matched strike
predicts gain ratio `gL/gR ≈ 0.075` for pan 14 against ≈1 for the
centered measure-14/18 strikes. The 147 Loading badge box
(`badge=0.000` both attempts) also needs a measured 147 loading
frame or a wire-cue bypass before any labelled Playing pack.

## Leg 3 — BP mirror word 0x77ee6c

Statics (oracle): paint readers `FUN_004e9b70`/`FUN_004ef920`/
`FUN_004f20c0` clip the BP edge gauge by word `DAT_77ee6c` (left) /
`DAT_791c7c` (right) over 5.0; the absolute address occurs only in
readers, so the writer computes or block-copies it (evidence
`ev_d89f2dd80748760f26b1ea69b58d2948a76960bf62872b87fcd7c2d03653685d`;
row in `docs/parity/coverage/playing.md` BP-gauge creator arm).

Attempt 1 (launch-under-winedbg, fuse-script shape, direct
`OTwo.exe`): drive reached Waiting (planet/channel/room/waiting
labelled) but every READY click logged `opendesktop=(nil) err=2`
(13×) and `C2S 4008` never fired in 9 attempts — no `o2jam`
desktop exists under a direct launch, and the pill stayed inert.
No Playing, no stop, no read. Attempt 2 (normal kit boot + gdb
watcher attaching at Waiting/Playing): the drive's room join
flaked (`no 0BBA after two joins`); gdb never attached
(`ptrace_scope=1` on this host also warns). Both boots stopped by
recorded PIDs; packs `leg3-bp1` (drive.log `629b6338…`) and
`leg3-bp2` (drive.log `9e7ff832…`) kept.

Verdict: OPEN (2 attempts spent). Next step, exact: restore a
working stopped-state drive on this host — the drive must run
under the explorer `o2jam` desktop (READY pill live) while the
debugger attaches or launches; candidates in order: (a) fix the
winedbg attach error 87 (Leg 1 attempt 2 log), (b) gdb attach
after confirming ptrace permission for a non-child wow64 process,
(c) port `~/scratch/rig-stopped-state` from the original host.
Then: hardware watchpoint or repeated one-stop reads of
`0x77ee6c`/`0x791c7c` across keytap lane presses timed to the
chart (BP-changing strike), expecting a 0..5 transition pinned to
the strike side; map the word to the shell field only after that.

## Boot-failure ledger (this run)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Loading gate pixel miss (147) | 2 | 2 | leg2-pan147-1/2 drive.log (`badge=0.000`–`0.001`) |
| Room join flake (no 0BBA) | 1 | 1 | leg3-bp2 drive.log |
| READY pill dead (no desktop) | 1 | 1 | leg3-bp1 drive.log (`opendesktop=(nil)` ×13) |
| winedbg attach error 87 | 1 | 1 | leg1-winedbg1/winedbg.log |

## Script changes in this lane

- `scripts/wine-scene.py`: tutorial settle 8→48 s (page-2 audio);
  `--playing-hold-seconds`, `--playing-mash-key/start/end`,
  `Input.send_key_tap`.
- `scripts/rig-wine-run.sh`: forward the three Playing options.
- `scripts/sendinput-helper.c`: `keytap <name> <hold_ms>` arm.

Scratch-only (not committed): fingerprint/template analysis,
`winedbg-read.py`, `winedbg-playing-read.py`, `gdb-bp-watch.py`
under `~/scratch/rig-captures-783596/`; recipes above reproduce
each step from the kit scripts plus those logs.

## Follow-up 2026-12-12 — attach fixed; wire taps fire but do not register

Same pins (exe `83a04541…72c823b`, Memoryer pid 808886 epoch
1797036600, packs in `~/scratch/rig-followup-b60b7f/`, slot1).
Max 2 attempts per leg, spent as marked. Oracle unchanged (the
statics cited per leg above); captures are the regression net only.
The durable win of this follow-up is the stopped-state lane: the
error-87 attach failure is root-caused and fixed (below), and
attach/read/detach cycles now run repeatedly under the explorer
desktop at Waiting and in Playing with the game surviving.

Diagnostic first (not a leg attempt; `wine cmd` only): a cmd.exe
with unix pid 897848 lists in `wine tasklist` as PID 284, and
`winedbg 284` attaches (`WineDbg attached to pid 011c`), lists
threads, and `quit` detaches with the process completing normally
(log sha256 `0f151f4c…1b18cf90`). Root cause of error 87: the
first run passed the *unix* pid (851751 = `0xcff27`) where winedbg
wants the *Wine* pid; `wine tasklist` in the run's prefix/display
env gives the wpid (`OTwo.exe` row, PID column). No gdb/ptrace
needed: winedbg attach stops the process, reads queue, `quit`
detaches (no `cont` ever sent).

### Leg 1 stopped-state (bank `+0x134`): OPEN after 2 attempts

Both attempts: manual boot (tutswap exe, pre-started 800x600 Xvfb
`:161` adoption, `rig-run.sh run` + `wine-scene.py --target
tutorial`), controller finds wpid via tasklist (304 both times),
waits for the `send-click room-firststep` drive line, then cycles
attach → queued reads → quit. Read chain per the record above:
`[0x762b44] → P`, `[P+0xf6c] → state`, `[state+0x518]` bank/player,
`[state+0x230]`, `bank+0x134`, `[player+0x148]`, `[player+0x160]`
(page word `+0x164`). Packs packaged by hand with the rig-wine-run
manifest/provenance commands (verify + audio + cite PASS; status
FAILED on the reads below):

- Attempt 1 (`leg1-attach1`, offsets +6/+38/+70 s): all three
  cycles attached, but the controller parser took the *last* word
  of each `x/4x` line. Raw line `[0x762b44]: 018fade0 00000000
  00000000 685c3a5a` shows the word at the address is the first
  (`P = 0x18fade0`); reads through the garbage fourth word were
  invalid addresses. Manifest `f1b8f878…dacb6`, provenance
  `4368c58c…45e7d8ea`, audio `96760f28…865752a4`, stopped-reads
  `8e9a38dc…0a98`, drive `d174d271…5642a`.
- Attempt 2 (`leg1-attach2`, parser fixed to first word, offsets
  +38/+70 s): chain parses — `P = 0x18fade0`,
  `[P+0xf6c] = 0x37cd000` (state), but `[state+0x518] = (0, 0)`
  and `[state+0x230] = 0` at both cycles: the current state is not
  a populated Tutorial state. The drive's tutorial guard also
  failed in both manual boots (`stage tutorial NOT captured:
guard=0.008` at the +48 s capture; the audio pack measured
  white=0.333), while planet→room→musicshop labelled normally.
  Two candidate causes, inseparable in the spent attempts: the
  manual 800x600 adoption vs the pack's rig-run-started display,
  and attach stops landing during the tutorial settle. Manifest
  `64c2e87e…494ce`, provenance `e742b293…060e`, audio
  `911d0b51…440`, stopped-reads `0a1fc797…223ed26f`, drive
  `0adbcad1…732bebbf`.

Verdict: OPEN (2 attempts spent). The attach lane itself is
proven (9 attach/read/detach cycles across Legs 1+3 with the
game surviving every detach). Next step, exact: pack-proven boot
(`rig-wine-run --target tutorial`, rig-run-started display, no
pre-started Xvfb) with the tasklist-wpid controller whose FIRST
attach lands only after drive.log shows the `screen=tutorial`
capture, then cycles every ~31 s while the client idles on the
tutorial screen after the drive returns (hold `rig-run stop`
until the controller finishes); expect `bank+0x134 = page − 1`
and `[player+0x164] = page` per cycle.

### Leg 2 pan (raw `0x000e000e`): OPEN after 2 attempts

New wire-triggered arm (this lane): `keymash` in
`scripts/sendinput-helper.c` taps a comma-separated key rotation
in one helper process (injector rebuilt, sha256
`e29e28e1…4da`); `WireMashArm` in `scripts/wine-scene.py` fires it
on the first C2S 4014 (server-log `0FAE` fallback), independent of
the Loading/Playing pixel gates, and logs the cue's `mono_ns`;
`scripts/rig-wine-run.sh` forwards the options
(`--playing-wire-mash-*`) into the pack params. Seam guards:
`scripts/tests/test_wine_scene_wire_mash.py` (6 tests; the
neighbouring wine-scene/runner suites pass, 25 total). In both
attempts the arm fired (drive.log `wire mash first 4014
cue=wire:C2S:4014`, helper rc=0, `opendesktop=0x54`,
`setthreaddesktop=1`, every tap `down=1 up=1`) while the Loading
gate still failed the pack status as before (`badge=0.000`) —
the pixel-gate starvation is fixed. Pack status FAILED is the
gate label only; manifest/audio/cite PASS in both.

- Attempt 1 (`leg2-pan147-w1`, lane 5 `k`, 180 taps at 250 ms
  period from the first tick): life curve over wire 4014 ticks is
  byte-identical to unattended attempt 2 of the first run
  (880, 880, 820, …, 10, 0). Template search (slot-13 sample,
  stereo 48 kHz, FFT normalized correlation): best in chart
  18–27 s is 0.142; nothing above 0.45 anywhere. Chart alignment:
  BGM onset (end of the loading silence gap) at wav 58.2 s, first
  4014 at wav ~53 s, so death (tick 25) is chart ≈18.8 — before
  the slot-13 triple at 20.70/20.85/21.00. Manifest `47c5648c…709`,
  provenance `0f2bce84…bbb8`, audio `d29a8292…289`, drive
  `e7c25888…969fe1e4`. Samples 12/14 also absent pre-death (≤0.09).
- Attempt 2 (`leg2-pan147-w2`, survival rotation
  `s,d,f,space,j,k,l`, 800 taps at 100 ms period): life curve
  again the unattended curve (one tick differs, 190 vs 250 —
  worse, not survival); death tick 25 at chart ≈18.4 (BGM onset
  wav 41.65 s). Slot 12/13/14 templates: best in chart 18–27 s
  0.074/0.142/0.165, nothing in the song window above the
  spurious post-death 0.26. Manifest `ef672396…065c`, provenance
  `48209be3…987d9`, audio `6b0b6dd5…4ec86`, drive `df726546…841`.

Verdict: OPEN (2 attempts spent). Pinned now: taps are delivered
(helper + desktop + drive log) from the first tick, yet no rated
strike registers — life never extends past the unattended death
and no candidate sample sounds, under lane-5-only or all-lane
dense taps. Also pinned: even a registering lane-5-only arm
cannot reach chart 20.7 (no lane-5 heads before death to save
life; survival needs all-lane hits). Next step, exact: prove key
registration inside Playing with a scancode SendInput variant
(`KEYEVENTF_SCANCODE` + set `wScan`, longer 150 ms holds) on a
survival-safe chart — one held press sounding its candidate
sample at a known chart time is the registration witness — then
rerun this leg's survival rotation (already built) to chart
20.7 and fit per-channel gains (pan 14 predicts `gL/gR ≈ 0.075`
vs ≈1 centered, per the OPEN-6 statics above).

### Leg 3 BP mirror `0x77ee6c`: OPEN after 2 attempts

Stopped-state drive under the explorer desktop is restored (the
Leg 1 wpid fix): attempt 2 ran four attach/read/detach cycles
inside a normal `rig-wine-run` Playing pack (wpid 304) with the
game surviving every detach.

- Attempt 1 (`leg3-bp-w1`): join flake — `stage waiting FAILED
  reason=no 0BBA after two joins`, reached room only; the
  controller never attached (waiting marker never appeared).
  Manifest `2cb8b04b…911`, provenance `72bfa8df…561`, audio
  `e3671681…ee`, drive `603eaa99…fc105`.
- Attempt 2 (`leg3-bp-w2`): cycles at Waiting and first4014
  +12/+24/+36 s read `x/4x 0x77ee6c`, `x/4x 0x791c7c`,
  `x/8x 0x77ee58` — every word 0 at every cycle (raw lines in
  `stopped-reads-bp-cycle*.log`). Alignment (first 4014 +
  ~5.5 s ≈ chart 0; life first drops at tick 11 ≈ +10 s, death
  tick 24 ≈ +23 s): the +12 s cycle lands just after the first
  judgements (life 880) and still reads 0; +24 s is death;
  +36 s is the game-over screen. Manifest `991bef55…e3f317d9`,
  provenance `a8368e3d…a7da3971`, audio `36943cd4…a3ee20`, drive
  `f81f6897…6b564649`, stopped-reads `a8f6104e…6ab`.

Verdict: OPEN (2 attempts spent). The word shows no 0..5
transition at any sampled time — consistent with the Leg 2
registration failure (no rated strike ever lands to move it) 
plus cycles missing the live judging window. No shell field is
mapped from this. Next step, exact: after the Leg 2 registration
fix, run cycles at first4014 +16/+20 s (mid-judging, alive under
survival taps) reading a wider cluster (`x/8x 0x77ee50` covers
the wire-written `0x77ee52` through `0x77ee6c`, plus `0x791c7c`),
expecting the first nonzero transition pinned to the first
rated strikes.

## Boot-failure ledger (follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Loading gate pixel miss (147) | 3 | 3 | leg2-pan147-w1/w2, leg3-bp-w2 drive.log (`badge=0.000`; wire-mash arm bypasses it) |
| Room join flake (no 0BBA) | 1 | 1 | leg3-bp-w1 drive.log |
| Tutorial guard miss (manual attach boot) | 2 | 2 | leg1-attach1/2 drive.log (`guard=0.008`) |
| Controller parse bug (`x/4x` last word) | 1 | 1 | leg1-attach1 stopped-reads-cycle*.log (fixed: first word) |

## Script changes in this lane (follow-up)

- `scripts/sendinput-helper.c`: `keymash <names> <interval_ms>
  <count> [hold_ms]` arm (one-process tap rotation).
- `scripts/wine-scene.py`: `Input.send_key_mash`, `WireMashArm`
  (first-4014 trigger, monotonic cue stamp), `--playing-wire-mash-*`
  options.
- `scripts/rig-wine-run.sh`: forward the wire-mash options; pack
  params record `wire_mash=…` fields.
- `scripts/tests/test_wine_scene_wire_mash.py`: 6 seam guards
  (parser, tap count, wire/server cues, no-cue no-spawn, runner
  forwarding). Live helpers are proven by the packs above, not by
  the seam alone.

Scratch-only (not committed): `leg1_attach_read.py` (sha256
`851b7a59…af1b`), `leg3_bp_read.py` (sha256 `5ae7b0f3…7b3d`),
`leg1_run.sh`, template/life analysis scripts and `diag-wpid/`
logs under `~/scratch/rig-followup-b60b7f/`; recipes above
reproduce each step from the kit scripts plus those logs.

## Follow-up 2026-12-12 (rig-next) — late attach + scan; registration OPEN

Same pins (exe `83a04541…72c823b`, Memoryer pid 808886 epoch
1797036600, packs in `~/scratch/rig-next-2e12e9/`, this worktree
claimed slot1). Max 2 substantive attempts per leg; driver-fault
boots that delivered no stimulus and no reads are ledgered with
attempts = 0 per the runbook taxonomy (fix driver, re-run leg).
Oracle unchanged (the statics cited per leg); captures are the
regression net only.

### Leg 2 pan (raw `0x000e000e`): OPEN after 2 substantive attempts

Two registration arms built this lane, both on the survival rotation
`s,d,f,space,j,k,l`, 150 ms holds, 50 ms interval (200 ms period),
300 taps from the first 4014 tick, music 147, wire tap on:

- Attempt 1 (`leg2-pan147-sc1`, scancode SendInput): the helper's
  new `keymashsc` arm (KEYEVENTF_SCANCODE, wScan set, DIK lane codes
  S=0x1f D=0x20 F=0x21 SPACE=0x39 J=0x24 K=0x25 L=0x26 per claims B37
  / `FUN_00544b50` poster statics) delivered every tap
  (`opendesktop=0x54`, down=1 up=1, correct scans, drive.log:47).
  Life over the 25 wire 4014 ticks is byte-identical to the
  unattended/VK curve (1000×10, 880, 880, 820, …, 10, 0; death chart
  ≈18.8, before the 20.70 triple). Slot-12/13/14 template search
  (chart0 = wav 36.55 by the loading-silence gap): best in chart
  18–27 is 0.142 (slot 13), nothing above 0.45 anywhere. Manifest
  `b7fb584a…`, audio `1eb8d883…`, drive `323e33ac…`; manifest/
  audio/cite PASS, status FAILED on the Loading badge label only.
- Driver-fault boot (`leg2-pan147-xt1`, attempts = 0): the first
  XTEST arm imported python-xlib, which is absent on this host
  (`No module named 'Xlib'`); zero taps fired. Rewritten on ctypes
  libX11/libXtst (no new dependency) and seam-proven against a
  throwaway Xvfb before the re-run. Manifest `12587085…`.
- Attempt 2 (`leg2-pan147-xt2`, XTEST fake keys): pointer warped to
  (400,300), correct keycodes (s=39 d=40 f=41 space=65 j=44 k=45
  l=46), 300 taps delivered (drive.log:46–63). Life curve again
  byte-identical to unattended; templates ≤0.165 in chart windows
  (slot 13 chart 18–27 best 0.142). Manifest `3a8c367f…`, audio
  `bc2ee6c6…`, drive `c42580e9…`; status FAILED on the badge label
  only, manifest/audio/cite PASS.

Verdict: OPEN (2 substantive attempts spent). Pinned now: neither
Win32 SendInput (virtual-key or scancode) nor XTEST fake keys reach
the buffered-DirectInput lane judge on this Wine host — the life
curve is identical across four arms/periods now (VK lane-5, VK
rotation, scancode rotation, XTEST rotation) and no candidate
sample ever sounds (empty-press arm included). Next step, exact:
the #699 DirectInput interposer — hook the buffered keyboard's
GetDeviceData in-process (relay-style `.so` or dinput override)
returning queued make/break elements for DIK
`1f/20/21/39/24/25/26`; witness = one held press sounding its
candidate sample at a known chart time plus a life deviation from
the unattended curve. Cheaper falsification first: XSetInputFocus
to the exe window plus XTEST (xt2 used warp/PointerRoot routing
only; explicit focus routing is the one untested variable). Then
the survival rotation to chart 20.7 with per-channel gain fits
(pan 14 predicts `gL/gR ≈ 0.075` vs ≈1 centered, OPEN-6 statics).

### Leg 3 BP mirror `0x77ee6c`: OPEN after 1 attempt (2nd held)

Attempt 1 (`leg3-bp-sc1`): pack boot (music 147, scancode survival
rotation as in Leg 2 attempt 1) with `scripts/rig-stopped-cycles.py
--mode bp` concurrent; cycles at first4014 +16/+20 s reading
`x/8x 0x77ee50`, direct `x/4x 0x77ee6c`, `x/4x 0x791c7c`. Results:
word at `0x77ee50` = 640 (+16 s) then 310 (+20 s) — exactly wire
life ticks 16 and 21, so the wider cluster is live, correctly
timed, and word 0 is the life-scale field; `0x77ee6c` direct ==
cluster word 7 == 0 and `0x791c7c` == 0 at both cycles (BP-ZERO).
Life fell 640 → 310 between cycles (misses judging throughout)
and neither BP word moved: no transition without a rated strike.
Manifest `bb3c807d…`, audio `eee41215…`, drive `fb84c41d…`,
stopped-reads `1ae852fd…`; status FAILED on the badge label only.

Verdict: OPEN (1 attempt spent; attempt 2 held — with registration
still broken a re-run has no new variable). Next step, exact:
after the Leg 2 registration fix, rerun the +16/+20 s wider-
cluster cycles expecting the first nonzero BP transition pinned
to the first rated strikes (left `0x77ee6c` vs right `0x791c7c` by
strike side); map the word to the shell field only after that
(evidence `ev_d89f2dd80748760f26b1ea69b58d2948a76960bf62872b87fcd7c2d03653685d`
unchanged).

### Leg 1 stopped-state (bank `+0x134`): OPEN after 2 substantive attempts

Pack-shaped manual boots (mint → `rig-run run` on a rig-run-started
`:164` display, no pre-started Xvfb → tutorial drive → controller
→ `rig-run stop` held until the controller finished → manual
packaging mirroring `phase_package`, manifest/audio/cite PASS in
every boot below), with the committed controller
`scripts/rig-stopped-cycles.py` (tasklist wpid, first-word `x/4x`
parse, invalid-address guard):

- Attempt 1 (`leg1-bank1`, `--mode tutorial`, offsets 0/+31/+62 from
  the `screen=tutorial` capture; first attach only after it): the
  guard passed this boot (`white=0.333`, drive.log:33 — the manual-
  boot guard miss did not recur). All three cycles read
  `P = 0x18fad20`, `[P+0xf6c] = 0x63c00f8`,
  `[state+0x518] = [0, 0, 6, 0]`, `[state+0x230] = 0x63c0350`
  (= state+0x258): bank/player zero and every value constant across
  62 s of page turns. Manifest `d6411777…`, audio `ee5b6ab7…`,
  drive `d3c62e0b…`, stopped-reads `8e68eccf…`; status FAILED on
  the reads.
- Driver-fault boot (`leg1-bank2`, attempts = 0): the new
  `tutorial-scan` mode defaulted its marker to the BP wire-mash
  cue, so the controller waited out its timeout and never attached
  (fixed: `default_marker()` + seam guard); the same boot also hit
  the tutorial guard flake (`guard=0.008`, no capture with no
  attach running — attach freezes are not its only cause).
  Manifest `5c2328b6…`.
- Attempt 2 (`leg1-bank3`, `--mode tutorial-scan`): guard passed
  (marker seen). The scan dumped `x/24x state+0x500` and
  `x/24x P+0xf50` and probed 14 pointer-shaped candidates' `+0x518`
  bank pairs in the same stop: SCAN-NONE every cycle, dumps
  constant across +0/+31/+62 s (the `[P+0xf50]` word 2 increments
  ~31000 per 31 s, a millisecond-style counter, excepted). The
  followed object (`state = 0x378fa78` this boot) again showed
  `[+0x518] = [0, 0, 6, 0]` and `[+0x230] = state+0x258`. Manifest
  `edbf745d…`, audio `b96b5b6c…`, drive `73b9fd7b…`, stopped-reads
  `8ae817e9…`; status FAILED on the reads.

Statics pulled this lane (REA, Ghidra 12.2, exe `83a04541…`): the
page tick `FUN_004f19e0` (file `0xf19e0`,
evidence `ev_7fd45a577264ef1ed0ddb2fab60885ff44439ad536f4187f5efacddf8ffc5569`)
carries its page word at this+0x8CC (word index 0x233), a latch
flag/time at +0x8D0/+0x8D4, and the page-end times array at +0x898;
it calls `FUN_0042f870(page, 0)` (file `0x2f870`,
evidence `ev_c76c2e8901d0691a1a08b6bcb4a19e3b2a1f9c41a7c261b688cc887bfed698fd`),
which on its ECX object stores the page at +0x164 (clamped by the
count at +0x148) and calls `FUN_0041e0f0(page − 1)` (file `0x1e0f0`,
evidence `ev_5b463a7e04ddf055b9733cd9daf4235e8ad12c610a2144740a85dc1651668d3f`),
writing that word at ECX+0x134 when below the count. So sel/page/
count live on the tick's own object; the inherited
`[state+0x518]` bank/player indirection is the wrong level for
Tutorial, and the direct `+0x134/+0x164/+0x8CC` fields of the
followed object were never read.

Verdict: OPEN (2 substantive attempts spent). Next step, exact:
(1) statically find the tick-this path — `FUN_004f19e0`'s callers
(vtable `+0x40` dispatcher) → which `[0x762b44]` P field holds
tick-this when the mode byte `DAT_77cd33 == 5` (the `[P+0xf6c]`
object read `[+0x518]=(0,0,6,0)` and `[+0x230]=this+0x258` in both
boots and may yet be tick-this with direct fields); (2) one boot
in this lane's shape reading tick-this `+0x134/+0x148/+0x164/+0x8CC`
at capture +0/+31/+62 s, expecting sel = page − 1 advancing
1, 2, 3 (prior chain evidence
`ev_03e2cbf76118d7c4c28eebcf657b875623acd1b6828e7b33953cfd1e5a613b17`
unchanged; the audio slot rule itself remains CONFIRMED from the
first run — only this stopped-state read is open).

## Boot-failure ledger (rig-next follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Loading gate pixel miss (147) | 4 | 0 substantive (label only) | leg2-pan147-sc1/xt1/xt2, leg3-bp-sc1 drive.log (`badge≈0.000`–`0.001`; wire arms bypass it) |
| Tutorial guard flake | 1 | 1 boot, 0 reads | leg1-bank2 drive.log (`guard=0.008`; bank1/bank3 passed at 0.333) |
| Controller marker bug | 1 | 0 reads | leg1-bank2 controller.log (scan defaulted to BP cue; `default_marker()` fix + guard) |
| XTEST import fault (python-xlib absent) | 1 | 0 taps | leg2-pan147-xt1 drive.log (ctypes libX11/libXtst rewrite) |

Top modes by count: the 147 Loading badge miss (carried, bypassed
by the wire arms; still needs a measured 147 frame or wire-cue
label) and the tutorial guard flake (1 of 3 manual boots; settle/
repaint timing, next step in Leg 1 above).

## Script changes in this lane (rig-next follow-up)

- `scripts/sendinput-helper.c`: `keytapsc`/`keymashsc` scancode arms
  (`KEYEVENTF_SCANCODE`, wScan set, wVk zero, DIK table, extended
  arrows). Injector rebuilt: sha256 `03aef08a186a…` (relay-fastfail
  unchanged `a640b214d09e…`).
- `scripts/wine-scene.py`: `--playing-wire-mash-hold-ms` and
  `--playing-wire-mash-scancode` (WireMashArm spawner parity,
  hold-aware tap count); `Input.send_key_mash_xtest` ctypes XTEST
  spawner (libX11 warp to canvas centre + libXtst fake keys, no
  python-xlib) behind `--playing-wire-mash-xtest`.
- `scripts/rig-wine-run.sh`: forward hold/scancode/xtest options;
  pack params record `wire_mash_hold_ms/scancode/xtest`.
- `scripts/rig-stopped-cycles.py` (new, committed controller):
  tutorial/bp/tutorial-scan winedbg attach-read cycles (tasklist
  wpid, raw PTY, first-word parse, invalid-address guard, multi-
  line `x/8x` crossing, BP verdict counts only the BP words,
  `default_marker()` per mode). Promotes the scratch controllers
  of the previous lanes.
- `scripts/tests/test_wine_scene_wire_mash.py`: 9 guards (parser
  hold/scancode/xtest defaults, 150 ms tap count, fake-ctypes XTEST
  rotation, helper source pin, runner forwarding).
- `scripts/tests/test_rig_stopped_cycles.py` (new): 7 guards
  (first-word parse, `x/8x` crossing, tutorial verdict + zero-bank,
  scan candidate, BP life-vs-BP verdict, default markers).
  Covering suites after all changes: wine-scene 28 PASS, rig 66
  PASS; `bash -n` + py_compile clean. No Rust files changed.
  Live helpers are proven by the packs above, not by seams alone.

Scratch-only (not committed): `leg1_run.sh` (manual pack-shaped
boot + packaging), `analysis/run_template.py`, and all packs under
`~/scratch/rig-next-2e12e9/`; recipes above reproduce each step from
the kit scripts plus those logs.

## Follow-up 2026-12-12 (focus falsify) — focus falsified; DI attempt auth-blocked

Same pins (exe `83a04541…72c823b`, Memoryer pid 808886 epoch
1797036600, packs in `~/scratch/focus-falsify/`, slot1). Max 2 rig
attempts spent in this lane, as marked. Oracle unchanged (the
statics cited per leg); captures are the regression net only.

### Step 1 — XSetInputFocus falsification: FALSIFIED (1 attempt)

New gated arm `--playing-wire-mash-xtest-focus` (commit `e36a8998`):
the XTEST spawner walks the X window tree, picks the exe child
window (800x600, depth >= 2, `.exe`/`OTwo` name outranks the
`o2jam - Wine Desktop` shell; 1x1 IME helpers never qualify),
`XSetInputFocus`es it (RevertToParent, CurrentTime — the
`scripts/rig-inject.py` native step) and verifies with
`XGetInputFocus`. A finder probe boot (cmd.exe under
`explorer /desktop=o2jam`) confirmed the hierarchy
root -> desktop shell -> program window and the finder on a live
window before the rig run.

Attempt 1 (`leg2-focus1`, music 147, survival rotation
`s,d,f,space,j,k,l`, 150 ms holds, 50 ms interval, 300 taps,
xtest+focus; manifest sha256 `7ccc94fc…`, drive `0e80d02a…`,
audio `7738e71d…`):

- Focus line (drive.log:51): `initial=0xe00001 window=0xe00001
  verified=0xe00001 revert=2` — X focus already sat on the exe
  window before the explicit set; Wine had placed it there.
- All 300 taps delivered rc=0 (drive.log:53-78).
- Life over the 25 `4014` ticks (server-log `0FAE` lines, this
  pack ran without `--wire-tap`): `1000`x10, 880, 880, 820, 760,
  700, 640, 640, 550, 460, 370, 310, 250, 130, 10, 0, Bonus 0 at
  every tick — tick-identical to the xt2 wire curve
  (manifest `3a8c367f…`).

Verdict: the focus hypothesis is falsified — verified focus on
the exe window does not change delivery. Focus was never the
missing variable (it was already correct). The focus arm stays
gated off by default; it is kept as the falsification instrument,
not as a delivery path.

### Step 2 — #699 DirectInput interposer minimal port: OPEN (1 attempt)

Statics pulled this lane (REA, Ghidra 12.2, exe `83a04541…`):

- Input thread `FUN_00544ca0` (file `0x144ca0`, batch evidence
  `ev_3b04ec0e3562b73def34a6b9f0cb66287a7875d4018b68dfe213e7a9ff2b75f5`):
  the device lives at this+0x38; the thread registers a
  notification event (vtable +0x30), waits 500 ms on it in a loop,
  and only then drains the device. Four flag branches
  (this+0x7c bits 0x10/0x100/0x8000, this+0x30 bit 0x10) converge
  on vtable +0x28 `GetDeviceData` (record size 0x10, in/out count
  0x20) or the polled state path. The buffered branch maps each
  record's offset through the byte table at [this+0x84] (zero =
  dropped), edge-triggers on record-data bit 0x80 against stored
  state at +0x188+idx*4, and forwards the record timestamp; the
  raw branch posters via `FUN_00544b50` (file `0x144b50`: linear
  scan of the byte table at ECX+0x344 over 0x25 entries, first
  DIK match forwards its index) or forwards the raw DIK with
  timestamp 0. A `DIERR_NOTACQUIRED`-class result (-0x7ff8ffe2)
  Acquires (+0x1c) and retries once.
- Device setup `FUN_00542ab0` (file `0x142ab0`, evidence
  `ev_107405edd97dc7e56417401645e447d7846ca2eb15aa25466cf8efc9dac0dfc7`):
  `CreateDevice` (+0x0c) for the keyboard GUID, `QueryInterface`
  (+0x00) into this+0x38, `SetDataFormat` (+0x2c), cooperative
  level (+0x34, flags arg 6 from the ctor), and a buffer-size
  property (+0x18, 0x20 records) when this+0x30 bit 2 is set. The
  ctor `FUN_00542490` (file `0x142490`, same batch) calls
  `DirectInputCreateA(handle, 0x700, &this+0x34, 0)` first.

What the existing interposer feeds (unchanged): a binary feed
(listed in `docs/di-interposer.md`) written by
`crates/di-interposer`, consumed by `tools/di-interposer`
`dinput.dll` at vtable +0x24 `GetDeviceState` (0x100-byte state,
bit 7 per DIK) and +0x28 `GetDeviceData` (16-byte records,
dwData bit 7 = press, dwTimeStamp = target − first entry).

Minimal port built this lane (commit `4c9d7fdc`):

- C DLL: the feed worker now runs from `DirectInputCreateA` and
  retries the feed file until the drive writes it — required
  because `FUN_00544ca0` never polls before its first event wait
  fires, so a cue-written feed would otherwise never load.
- Drive: `--playing-wire-mash-di` writes the rotation feed
  atomically on the first 4014 cue (epoch = cue + 5500 ms
  lead-in, so dwTimeStamp tracks chart time), byte-compatible
  with the Rust encoder (seam-pinned both sides).
- Runner: `--di-interposer` builds the DLL, stages it beside a
  copy exe (refuses the shared `~/scratch/run-full` default),
  exports `DI_INTERPOSER_SCHEDULE` (Z: path) / `MODE=both` /
  `WINEDLLPATH`.

Attempt 1 (`leg2-di1`, reflink copy `~/scratch/run-full-di`,
DLL sha256 prefix `c76c19042527` staged beside the copy exe,
`--wire-tap`, rotation as above; manifest `931a9280…`, drive
`b84293e3…`): the boot reached planet (labelled, mean luma
61.2 as baseline) but never authenticated — no server `03E8`
line in 105 s of drive, no channel entry after three emblem
clicks, zero `4014` on the wire tap. The focus pack (same
script, no DI staging) authed 12 s after its instant-stop
session; wire-tap packs authed throughout the prior lanes, so
the DI staging is the prime suspect variable, but loaded-vs-
builtin and the exact stall point are inseparable in the spent
attempt. No `4014`-tick tap was ever fed. The staged DLL was
removed from the copy after the run (copy is clean again; the
pack keeps its built DLL under `di-interposer/`).

Verdict: OPEN (2 attempts spent in this lane). Next step, exact:
(1) add opt-in file logging to the DLL (`DI_INTERPOSER_LOG`:
DirectInputCreateA entry, CreateDevice GUIDs, SetDataFormat /
SetCooperativeLevel / SetProperty calls, first GetDeviceData /
GetDeviceState polls — logging only, no behavior change);
(2) one diagnostic planet-target boot with `--di-interposer`
against the `run-full-di` copy recipe (`cp -a --reflink=auto
~/scratch/run-full ~/scratch/run-full-di`, then the pack command
with `--target planet`), settling loaded-vs-builtin and whether
`03E8` fires with the DLL live; if the builtin wins, fix staging
(WINEDLLPATH native-override search, verified by the log);
(3) only then rerun the survival rotation to chart 20.7 expecting
a life deviation / nonzero `4014` Bonus and candidate-sample
strikes (pan 14 predicts `gL/gR ≈ 0.075`, OPEN-6 statics).

## Script changes in this lane (focus falsify)

- `scripts/wine-scene.py`: `--playing-wire-mash-xtest-focus`
  (`_pick_focus_window` scoring + `_xtest_focus_window` walk /
  set / verify); `--playing-wire-mash-di` cue-written feed
  spawner (`encode_di_feed`, `di_rotation_entries`, lane DIK
  table, 5500 ms chart lead-in).
- `scripts/rig-wine-run.sh`: forward both flags; params record
  `wire_mash_xtest_focus` / `wire_mash_di` / `di_interposer`;
  `--di-interposer` staging (copy-exe guard, DLL build, env).
- `tools/di-interposer/dinput-interposer.c`: worker retries the
  feed load from boot and signals as entries come due;
  single-start guard.
- `scripts/tests/test_wine_scene_wire_mash.py`: 15 guards
  (focus flag/scoring/spawner-order, DI encoder byte layout vs
  the Rust fixture, atomic cue write, parser + runner
  forwarding). `cargo test -p di-interposer`: 9 PASS.

## Follow-up 2026-12-12 (interposer settle) — DLL loads; mouse feed unblocks auth; keyboard feed OPEN

Same pins (exe `83a04541…72c823b`, Memoryer pid 808886 epoch
1797036600, packs in `~/scratch/interposer-settle/`, slot1). Max 2
rig attempts spent in this lane, as marked; scratch probe boots
(`wine` + a tiny importing PE under `~/scratch/di-probe/`) are
diagnostics, not rig attempts, per the wpid-diagnostic precedent.
Oracle unchanged (the statics cited); captures are the regression
net only.

### Step 1 — loaded-vs-builtin settlement: DLL LOADS (attempt 1)

Opt-in logging landed first (commit `c083e95f`): `DI_INTERPOSER_LOG`
(off by default) writes flushed lines for DLL attach,
`DirectInputCreateA` entry, `CreateDevice` GUIDs, the setup slots,
and the first state/data polls. Logging only; no return values
change. Runner: `--di-interposer-log` exports the log path;
the staged DLL is now unstaged at stop.

Scratch probe (tiny PE importing `DirectInputCreateA`, same build
recipe): app-directory staging loads our DLL and logs every setup
call; with `DI_INTERPOSER_LOG` unset no file is created; with
only `WINEDLLPATH` pointing at the build dir the Wine builtin
wins (CreateA `0x80070057`, no log) — app-directory staging is the
load path, and the runner already does it.

Attempt 1 (`leg-diag1`, `--target planet --wire-tap
--di-interposer --di-interposer-log`, run-full-di copy; manifest
`d502ef30…`, provenance `3e65bee4…`, prompt PASS): the load log
settles it. Lines in order: DllMain attach;
`DirectInputCreateA` entry (instance `0x400000`, version `0x700`,
schedule/mode both shown); keyboard `CreateDevice`
(`6f1d2b61-…` SysKeyboard), QueryInterface, `SetDataFormat`
(256 objects, 256 data bytes), `SetCooperativeLevel` flags 6,
`SetProperty diprop(1)`; mouse `CreateDevice` (`6f1d2b60-…`),
`SetDataFormat` (7 objects, 16 data), `SetProperty diprop(2)`,
`GetProperty diprop(3)`; one `SetEventNotification`; Acquire
polls for both devices; mouse `GetDeviceState` polls (16 bytes).
Zero keyboard data/state polls. Wire log holds only the tap
listening line — still no `03E8` with the DLL live (the leg2-di1
stall reproduced, now with the cause visible in the log). Load
log sha256 `d0aeb02e…`, drive `4811148e…`, DLL `6234d4a6…`.

Why no auth: a passing builtin pack sends `03E8` about 2 s after
the emblem click (leg2-pan147-sc1: click 10:44:55, `03E8`
10:44:57), and emblem activation keys off the DI mouse device
the main loop polls — which our interposer answered with zeros
forever. The planet therefore never activates and auth never
fires. The zero keyboard polls are correct empty-feed behavior,
not a second bug: pulled this lane, the input thread
`FUN_00544ca0` (file `0x144ca0`, evidence
`ev_52de0b3ef2ea05f0eaa8f9d7e59eeb89728f7941794998af508aca2826967a42`)
waits 500 ms per loop on [notification event, stop event] and
drains only when the notification index returns — timeouts loop
without draining. Its starter `FUN_00544bb0` (file `0x144bb0`,
evidence `ev_27789ee8550b68c8993ffe1f697acb6935bc457b6f57021613e67845ccea7c2c`)
creates the thread and does not join it, and the setup
`FUN_00542ab0` (evidence
`ev_107405edd97dc7e56417401645e447d7846ca2eb15aa25466cf8efc9dac0dfc7`)
starts that thread before `SetDataFormat` — matching the log
order exactly (thread registration interleaved in the setup
millisecond).

Mouse fix (commit `c30eb8ef`, between attempts): mouse
`GetDeviceState` now mirrors the host pointer — `GetCursorPos`
deltas (first poll sets the origin) and `GetAsyncKeyState`
button bits — and mouse `GetDeviceData` returns no records
instead of draining the keyboard feed. Probe-validated in
scratch: XWarpPointer deltas exact (60/30 for a 500,400→560,430
warp); a held SendInput LEFTDOWN reads back `btn=0x80` on every
poll (the rig drive's path). Caveat recorded: XTEST fake
buttons did not reach async state in the windowless probe; the
drive uses SendInput, so the rig path is the proven one.

### Step 2 — survival rerun: auth fixed, keyboard feed OPEN (attempt 2)

Attempt 2 (`leg2-surv1`, music 147, survival rotation via DI
feed, 300 taps, 150 ms holds, BP cycles concurrent at
marker+16/+20 s; manifest `f1b7bae6…`, provenance `67897987…`,
audio `a833a9c1…`, load log `2cc05abe…`, wire `723e989a…`,
drive `e83dd80b…`, feed `1fbebd7a…`, stopped-reads `7a147f91…`;
status FAILED on the 147 Loading badge label only):

- Mouse/auth: works. Planet frame, emblem click 11:52:27,
  `03E8` 11:52:29 (emblem+2 s, the builtin timing), channel,
  room, `0BBA` join, READY `4008`, first `4014` 11:52:48. The
  drive reached waiting — the first DI-staged boot to
  authenticate.
- Feed: the drive wrote 600 entries at the cue (epoch =
  cue + 5500 ms). But the load log holds no `feed loaded` line
  and no drain after the two pre-song polls (11:52:37.864 and
  11:52:47.412, both returning zero records, both before the
  feed file existed). The worker loads correctly in every
  scratch pattern tried (feed present at start; written at
  +3 s; written after 30 s of failed opens — loaded within
  milliseconds in all three), so the exe-context worker stall
  is unexplained by the probe. No keyboard state polls are
  logged either (the first-five log budget was spent on boot
  mouse polls).
- Life (wire/server `4014` ticks): 1000×10, 880, 880, 820, 760,
  700, 640, 640, 640, 430, 370, 190, 130, 0 (23 ticks, Bonus 0
  at every tick), against the unattended curve 1000×10, 880,
  880, 820, 760, 700, 640, 640, 550, 460, 370, 310, 250, 130, 10,
  0 (25). Deviations sit exactly at the two BP freeze windows
  (tick 18 +90, tick 19 −30, ticks 21–23 lower): consistent
  with freeze artifacts over an unregistered feed, and Bonus
  never moves. Registration is not proven.
- BP cluster (step 3, taken on this run): cycle +16 s word0 =
  640, cycle +20 s word0 = 310 — the life-scale field at ticks
  16/21, identical to the sc1 reads; `0x77ee6c` and `0x791c7c`
  both 0 at both cycles (BP-ZERO). No transition without a
  rated strike, as before.
- Slot-13 energy: no sample 12/13/14 template peak above 0.45
  anywhere in the pack audio (slot 13 best 0.338 overall);
  death at tick 23 precedes the chart 20.70 triple regardless.
  The pan ratio is still unmeasurable from silence.

Fix landed after the attempt (commit `a4fd9b78`, probe-validated,
not yet rig-run): feed load and due-entry application now also
drive from every `GetDeviceState` poll (mouse polls are
continuous in Playing, so progress no longer depends on the
worker thread alone), and the first load failure logs once
(`feed load failed … (retrying)`) instead of failing silently.
Probe after the fix: failure line at CreateA, loaded line at
write time.

Verdict: OPEN (2 attempts spent). Settlement itself is closed:
the DLL loads from app-directory staging, and with the mouse
feed the client authenticates. Next step, exact: rerun this
attempt's pack command unchanged against the `a4fd9b78` DLL
(scratch build sha256 `ad685776…`; the runner rebuilds from
source). Witnesses in order: `feed load failed` then
`feed loaded` lines bracketing the cue in the load log;
`GetDeviceData drained>0` lines during Playing; life deviation
from the curve above with nonzero Bonus. Only then read
slot-13 per-channel energy at chart 20.70/20.85/21.00 (pan 14
predicts `gL/gR ≈ 0.075`, OPEN-6 statics) and repeat the
+16/+20 s BP cycles expecting the first nonzero `0x77ee6c` /
`0x791c7c` transition pinned to a strike side. If the feed
still never loads, the failure line plus the state-poll drive
separate worker-stall from getenv/fopen failure in that log.

## Boot-failure ledger (interposer-settle follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Auth stall under DI staging (zero mouse state) | 1 | 1 (diag1; root-caused, fixed, proven in attempt 2) | leg-diag1 load.log (mouse polls, no keyboard polls), wire log (no 03E8) |
| Feed never loads in exe context (worker) | 1 | 1 substantive (surv1; fix landed, unrerun) | leg2-surv1 load.log (no feed-loaded line, last drain pre-feed) vs probe loads |
| Loading gate pixel miss (147) | 1 | 1 (label only) | leg2-surv1 drive.log (`badge=0.000`; wire arms bypass it) |

## Script changes in this lane (interposer settle)

- `tools/di-interposer/dinput-interposer.c`: opt-in
  `DI_INTERPOSER_LOG` load logging (attach/CreateA/CreateDevice
  GUIDs/setup slots/first polls/drains; `diprop(n)` printed
  without dereferencing MAKEDIPROP ids — the exe's buffer-size
  `SetProperty` passes `(REFGUID)1` and the first probe faulted
  exactly there); mouse state from host pointer deltas +
  async buttons; mouse `GetDeviceData` returns no records;
  feed load/apply driven from state polls; first-failure log.
- `tools/di-interposer/build.sh`: link `user32`, decorate
  `GetCursorPos`/`GetAsyncKeyState` imports. Final probe build
  sha256 `ad685776…`.
- `scripts/rig-wine-run.sh`: `--di-interposer-log` flag (params
  record `di_interposer_log=`), load log packaged as an
  artifact, staged DLL unstaged at stop.
- `scripts/tests/test_wine_scene_wire_mash.py`: 17 guards
  (logging flag + unstaging, C logging/mouse/feed-drive source
  pins). `cargo test -p di-interposer`: 9 PASS. Live helpers
  are proven by the packs and probes above, not by seams alone.

Scratch-only (not committed): the importing probe
(`probe.c` + logs under `~/scratch/di-probe/`), both packs and
the BP controller log under `~/scratch/interposer-settle/`;
recipes above reproduce each step from the kit scripts plus
those logs. No copyrighted bytes are committed.

## Follow-up 2026-12-12 (surv rerun, a4fd9b78) — poll drive does not load the feed; reader rejects releases

Same pins (exe `83a04541…72c823b`, Memoryer pid 808886 epoch
1797036600 unchanged, packs in `~/scratch/surv-rerun-296564/`,
slot1). Build `0f7f302b` (includes the poll-driven feed load
`a4fd9b78`). One substantive rig attempt spent; the second
attempt was not run — the lane order was stop on no drain, and
the offline parse below gives the next fix a new variable.
Oracle unchanged (the statics cited in the sections above,
including BP `ev_d89f2dd80748760f26b1ea69b58d2948a76960bf62872b87fcd7c2d03653685d`);
captures are the regression net only.

Attempt 1 (`surv-rerun1`, the surv1 pack command unchanged,
BP cycles concurrent):

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode bp --out-dir ~/scratch/surv-rerun-296564/surv-rerun1 --drive-log ~/scratch/surv-rerun-296564/surv-rerun1/drive.log --offsets 16,20 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/surv-rerun-296564/surv-rerun1 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 60 --playing-wire-mash-hold-ms 150 --playing-wire-mash-di --di-interposer --di-interposer-log
```

Pack: status FAILED on the 147 Loading badge label only
(`warm=0.148 badge=0.000`); manifest/audio/cite PASS. Manifest
file sha256 `ffc5e102…`, internal manifest sha256 `cb002fda…`,
provenance file sha256 `5f448029…`, audio manifest sha256
`fa5e25ef…`, load log sha256 `0bd05606…`, DLL sha256
`20ba355a…` (the `a4fd9b78` build; surv1 was `2729b503…`),
drive sha256 `05d76b0d…`, wire sha256 `a570da95…`, feed
sha256 `820dddbf…`, stopped-reads sha256 `62ca5bfb…`; seed
2855611033. The drive reached waiting, wrote 600 feed entries
at the first-4014 cue (epoch = cue + 5500 ms), and judged
25 wire ticks.

Witnesses required, none met:

- Feed loaded: absent (`feed loaded` count 0). The
  first-failure line appears exactly once, at
  `DirectInputCreateA`: `[1797048399765] feed load failed
  path=Z:\home\arnim\scratch\surv-rerun-296564\surv-rerun1\di-feed\feed.bin (retrying)`
  — about 51 s before the drive wrote the feed at the cue
  (feed epoch target 1797048455630 ms), so it proves only the
  pre-feed state; post-write retries stay silent by design
  (the failure logs once).
- Drained>0: absent (count 0). The only logged
  `GetDeviceData` polls are poll 1 at 1797048439719 and
  poll 2 at 1797048449148, both before the first 4014 tick
  (04:07:30.123Z server log); no drain line follows.
- Life/Bonus: 1000×10, 880, 880, 820, 760, 700, 640, 640,
  550, 430, 370, 310, 190, 130, 10, 0 over 25 ticks, Bonus 0
  at every tick (server `0FAE` Updates #1–25 and wire words
  all zero). Against the unattended curve only ticks 19
  (430 vs 460) and 22 (190 vs 250) differ — worse, inside the
  BP freeze windows, not survival. Death at tick 25 is chart
  ≈17.7 s (04:07:53.302Z − epoch 04:07:35.630Z), before the
  20.70 slot-13 triple.
- BP cluster (same run, marker+16/+20 s): word at
  `0x77ee50` = 640 then 310 (the life-scale field, ticks
  16/21); `0x77ee6c` and `0x791c7c` both 0 at both cycles —
  BP-ZERO, identical to surv1 and sc1.
- Slot-13 energy at chart 18–27: not read. The condition
  (registration proves fixed) is false, so no template
  analysis ran on this pack.

Offline root cause (no rig attempt spent on this): the feed
file is well-formed per both encoders — header `O2DI1701`,
version 1, 600 records, 9616 B, alternating press records
(code `dik | 0x100`) and release records (code `dik`). The C
reader in `tools/di-interposer/dinput-interposer.c:287`
rejects any record with `(code & 0x100u) == 0` — every
release — breaks at record 1 (code `0x0000001f`), frees the
entries, and returns failure. Any post-write retry (worker,
or the `a4fd9b78` state-poll drive) therefore fails
validation before `feed loaded` can log; the poll drive
cannot rescue a feed the reader rejects. The condition is
present since `f1edaeb6`, and the seam guards pin the log
strings and encoder but never this validation term. The
prior lane's scratch-probe loads consequently cannot have
run a press/release-pair feed through this reader (inference;
the probe feed was not re-examined in this lane).

Verdict: OPEN (1 attempt spent, 1 held). Next step, exact:
(1) drop the `(code & 0x100u) == 0` term from record
validation in `read_feed_entries` (bit 8 is the pressed
flag, so 0 is a valid release; keep the `dik != 0` and
bit-7 checks, optionally reject `code & ~0x1ff`), and add a
seam guard that a press/release pair passes the reader
validation; (2) rerun the surv1 command above unchanged —
witnesses in order: `feed loaded count=600`, `drained>0`
lines during Playing, life deviation with nonzero Bonus;
(3) only then read slot-13 per-channel energy at chart
18–27 (pan 14 predicts `gL/gR ≈ 0.075`, OPEN-6 statics) and
expect the first nonzero `0x77ee6c` / `0x791c7c` transition
at the +16/+20 s BP cycles.

## Boot-failure ledger (surv rerun follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Feed reader rejects release records | 1 | 1 substantive (surv-rerun1; fix named, unbuilt) | load.log (no `feed loaded`, one pre-feed failure line) + offline parse of feed.bin against `dinput-interposer.c:287` |
| Loading gate pixel miss (147) | 1 | 1 (label only) | surv-rerun1 drive.log (`badge=0.000`; wire arms bypass it) |

## Script changes in this lane (surv rerun follow-up)

None (docs only). Worktree setup claimed slot1 for this lane.

Scratch-only (not committed): the `surv-rerun1` pack and the
controller log/pid under `~/scratch/surv-rerun-296564/`; the
recipe above reproduces the run from the kit scripts. No
copyrighted bytes are committed.

## Follow-up 2026-12-12 (interposer fix) — reader accepts releases live; judge registration still OPEN

Same pins (exe `83a04541…72c823b`, Memoryer pid 808886 epoch
1797036600 unchanged, packs in
`~/scratch/interposer-fix-d43eaa/`). Build `fe7e58bf` plus the
reader fix below. One substantive rig attempt spent
(`surv-fix2`); a first start (`surv-fix1`) stopped at the
preflight (`install-root` unreadable, exit 14 — this worktree
had no claimed data slot) and is ledgered attempts = 0 per
the runbook taxonomy (no-boot preflight refusal, no stimulus
delivered); `scripts/worktree-setup.sh` then claimed slot1
and the substantive run used the surv1 pack command unchanged
with BP cycles concurrent, exactly as in surv-rerun1.

Fix: dropped the `(code & 0x100u) == 0` term from record
validation in `read_feed_entries`
(`tools/di-interposer/dinput-interposer.c`, was line 287);
the `dik != 0` and bit-7 checks stay, and `pressed` still
derives from bit 8. Seam guards: Rust
`encode_feed_writes_release_with_pressed_bit_clear` pins the
encoder pair (press `0x11f`, release `0x1f` for DIK `0x1f`);
Python `test_di_reader_validation_accepts_press_release_pair`
pins the C reader validation (bad term absent, kept checks
present, both encoders' pair codes). Mutation proof:
reintroducing the term turns the Python guard red
(`AssertionError: '(code & 0x100u) == 0' unexpectedly found`),
restoring the fix returns it green. Suites: `cargo test -p
di-interposer` 10 PASS (the prior 9 plus the new guard;
`cargo fmt --check -p di-interposer` clean), Python wire-mash
suite 18 PASS.

Attempt (`surv-fix2`, the surv1 command unchanged, BP cycles
concurrent):

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode bp --out-dir ~/scratch/interposer-fix-d43eaa/surv-fix2 --drive-log ~/scratch/interposer-fix-d43eaa/surv-fix2/drive.log --offsets 16,20 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/interposer-fix-d43eaa/surv-fix2 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 60 --playing-wire-mash-hold-ms 150 --playing-wire-mash-di --di-interposer --di-interposer-log
```

Pack: status FAILED on the 147 Loading badge label only
(`warm=0.148 badge=0.000`); manifest/audio/cite PASS.
Manifest file sha256 `a258664f…`, internal manifest sha256
`f2378d07…`, provenance file sha256 `288369da…`, audio
manifest sha256 `b10fc390…`, load log sha256 `f24c8845…`,
DLL sha256 `9dab8529…` (the fixed build), drive sha256
`71b12b45…`, wire sha256 `f72fd44c…`, feed sha256
`df492655…`, stopped-reads sha256 `54788837…`; seed
2617923788. The drive reached waiting, wrote 600 feed
entries at the first-4014 cue (epoch = cue + 5500 ms), and
judged 25 wire ticks.

Witnesses, in order:

- Feed loaded: PASS. `feed loaded count=600
  origin_ms=1797049519322` at 1797049513823 (the one
  pre-feed `feed load failed … (retrying)` line is the
  pre-write state, as before). The reader now accepts the
  press/release pair feed live.
- Drained>0: PASS. 415 `Device.GetDeviceData drained=1`
  lines, polls 3–419+, from 1797049519323 (epoch +1 ms).
- Life deviation: FAIL (first failure). Life over the 25
  wire 4014 ticks is the unattended curve
  (1000×10, 880, 880, 820, 760, 700, 640, 640, 640, 430,
  370, 310, 190, 130, 10, 0); Bonus words are zero at every
  tick. Death at tick 25 is chart ≈18.5 s (BGM onset wav
  39.0 s after the 33.0–39.0 s loading-silence gap; first
  4014 at chart ≈−5.5 s), before the 20.70 slot-13 triple.
  Drained buffered records therefore still do not register
  as rated strikes in the Playing judge: the reader fix is
  proven live, judge registration is not.
- BP cluster (same run, marker+16/+20 s): word at
  `0x77ee50` = 640 then 310 (ticks 16/21); `0x77ee6c` and
  `0x791c7c` both 0 at both cycles — BP-ZERO, identical to
  surv1, sc1 and surv-rerun1.
- Slot-13 energy at chart 18–27 (same pack audio, offline
  template search, chart0 = wav 39.0): best correlation
  0.142 at chart 26.6 (post-death; the same spurious value
  as the unattended packs), slots 12/14 best 0.074/0.165,
  nothing above 0.45 anywhere in the pack. No slot-13
  strike sounded; no per-channel gain fit is possible from
  silence. The window is mostly post-death (death chart
  ≈18.5 s), so it cannot witness the 20.70 triple either
  way.

Verdict: reader fix CONFIRMED live (feed loaded + drain);
judge registration OPEN (1 substantive attempt spent,
1 attempts=0 preflight start ledgered). Next step, exact:
the drained records reach `GetDeviceData` but no rated
strike lands, so inspect the buffered-branch statics
(`FUN_00544ca0` flag branches / poster `FUN_00544b50`,
evidence `ev_3b04ec0e3562b73def34a6b9f0cb66287a7875d4018b68dfe213e7a9ff2b75f5`)
for what the judge discards (dwData/dwTimeStamp form), or
feed the pinned chart schedule at the note heads instead
of the blind rotation — one of the two, then rerun this
pack; witnesses unchanged (`feed loaded`, `drained>0`,
life deviation with nonzero Bonus), then slot-13 +
BP-nonzero.

## Boot-failure ledger (interposer fix follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Preflight install-root unreadable (no slot claimed) | 1 | 0 (no-boot refusal, surv-fix1) | surv-fix1 phases-boot.log (`exit 14`) |
| Drained records do not register strikes | 1 | 1 substantive (surv-fix2; feed loaded + drained, life unattended) | load.log (`feed loaded count=600`, 415 drain lines) + wire room-stage.log (25 ticks, Bonus zero) |
| Loading gate pixel miss (147) | 1 | 1 (label only) | surv-fix2 drive.log (`badge=0.000`; wire arms bypass it) |

## Script changes in this lane (interposer fix follow-up)

- `tools/di-interposer/dinput-interposer.c`: drop the
  `(code & 0x100u) == 0` validation term (one line).
- `crates/di-interposer/tests/schedule_to_dik_feed.rs`: new
  encoder-pair guard.
- `scripts/tests/test_wine_scene_wire_mash.py`: new C-reader
  validation guard (mutation-proved).
Worktree setup claimed slot1 for this lane (released by the
lead at landing).

Scratch-only (not committed): the `surv-fix1`/`surv-fix2`
packs, controller logs/pids and the template script under
`~/scratch/interposer-fix-d43eaa/`; the recipe above
reproduces the run from the kit scripts. No copyrighted
bytes are committed.

## Follow-up 2026-12-12 (discard trace) — stamp gate pinned statically; fix built, rerun OPEN

No rig attempts spent in this lane (static-first per brief).
Full own-words spec in `docs/di-interposer.md` § Buffered-discard
trace. Pins: exe `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2 via REA (batch ids there). Offline evidence only:
the surv-fix2 pack load log (`~/scratch/interposer-fix-d43eaa/surv-fix2/di-interposer/load.log`,
415 `drained=1` lines polls 3–419, two pre-feed flush drains)
plus the statics.

Chain, abbreviated: Playing enter `FUN_004dbdd0` (file `0xdbdd0`)
sets input flags `0x8300` via `FUN_005426d0` (file `0x1426d0`) →
thread `FUN_00544ca0` (file `0x144ca0`,
`ev_3b04ec0e3562b73def34a6b9f0cb66287a7875d4018b68dfe213e7a9ff2b75f5`)
runs the mapped buffered branch (mode `+0x30 = 6` pinned by
`FUN_00542770`; map `+0x84 = &DAT_0067ebb0` from `FUN_00542260`;
codes 1–7 via `FUN_00543290` table `+0x344`, defaults
`0x1f 0x20 0x21 0x39 0x24 0x25 0x26`) → queue sink
`FUN_00545910` (file `0x145910`, capacity 100) → consumer
`FUN_004e15f0` (file `0xe15f0`: press gate mode byte
`DAT_0077cd33 ∈ {5,6}` plus `DAT_007789e6`/`DAT_0077ee86` arms;
release ungated; codes >7 die in the UI arm) → forward
`FUN_005714b0` (file `0x1714b0`, pressed-word inversion, stamp
double → i32) → ring `FUN_00579b80` (file `0x179b80`, edge
flags `+0x408[lane]` init 1, 128 slots) → judge
`FUN_00576540` (file `0x176540`) under dispatcher
`FUN_00575d70` (file `0x175d70`, gates `+0x828 == 2`,
`+0x840 == 0`).

Discard condition (pinned): the keydown judge pops ring
events and discards every event with
`event_time < song_start(+0x834)` before the warp
`FUN_0057a240` or any tier test. Song start is a
`timeGetTime()` latch (dispatcher lead-in arm). The stand-in
stamped `target − origin` (≈0–43000 ms): below the gate for
all 600 surv-fix2 entries, presses and releases alike. The
buffered branch, cooperative level (flags 6 passthrough),
sequence numbers, and result-code handling are not gates —
the stamp clock alone explains feed-loaded + drained>0 +
unattended curve + Bonus 0 + BP-ZERO.

Fix (this lane, unrun): `tools/di-interposer/dinput-interposer.c`
`enqueue_event` stamps `timeGetTime() + (target − apply_now)`
(scripted spacing preserved); `build.sh` links `winmm`.
Guard `test_di_stamp_rides_multimedia_clock` (origin-stamp
mutation goes red, restored green). Suites: `cargo test -p
di-interposer` 10 PASS; wire-mash Python 19 PASS; DLL rebuild
clean (sha256 `ee0030bd…0703`).

Verdict: judge registration OPEN until rerun. Next step,
exact: rerun the unchanged surv-fix2 pack command from the
record above (783596, interposer-fix follow-up). Witnesses
in order: `feed loaded count=600`, `drained>0` lines during
Playing, then a life deviation from the unattended curve
with nonzero Bonus — the blind rotation need not survive to
chart 20.7 for registration. Only then read slot-13
per-channel energy at 18–27 s (pan 14 predicts
`gL/gR ≈ 0.075`) and repeat the +16/+20 s BP cycles
expecting the first nonzero `0x77ee6c`/`0x791c7c`
transition. The pinned chart schedule at note heads is no
longer the next step for the discard question; it remains
the survival tool if the rotation dies before 20.7 s.

## Follow-up 2026-12-12 (clock verify) — feed + drain PASS, registration still OPEN

Build `9fd5b7b0` (clock fix `08090a86`). One rig attempt
spent (`surv-clock1`), the surv-fix2 pack command unchanged
(new pack dir only), BP cycles (`--offsets 16,20`) concurrent
as before. No rerun. Pins: exe `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (unchanged), Wine
11.23, DLL sha256 `b4a8b8aad8de83945f7eb8d88ef2b2ab032821214a5487847ae302c5c925c883`
(the clock-fix build, staged by the runner).

Pack `~/scratch/clock-verify-422f0e/surv-clock1`: status
FAILED on the 147 Loading badge label only (`warm=0.039
badge=0.000`); manifest/audio/cite PASS. Manifest file
sha256 `1b4f0f69…`, internal manifest sha256 `1a98ae79…`,
provenance file sha256 `ab349334…`, audio manifest sha256
`2b58d237…`, load log sha256 `415818dc…`, drive sha256
`bca09483…`, wire sha256 `4e0f0146…`, feed sha256
`aa30dd71…`, stopped-reads sha256 `d4e77e2a…`; seed
2399327551. Drive reached waiting, wrote 600 feed entries
at the first-4014 cue (epoch = cue + 5500 ms), judged 25
wire ticks.

Witnesses, in order:

- Feed loaded: PASS. `[1797050941966] feed loaded count=600
  origin_ms=1797050947466` (the one pre-feed `feed load
  failed … (retrying)` line is the pre-write state).
- Drained>0: PASS. 417 `Device.GetDeviceData drained=1`
  lines, polls 3–423, from 1797050947467.
- Life deviation with nonzero Bonus: FAIL (first failure).
  Life over the 25 wire 4014 ticks is `1000`×10, 880, 880,
  820, 760, 700, 640, 640, 550, 460, 370, 310, 190, 130, 10,
  0 — tick-identical to the unattended sc1/xt1/xt2 curves
  — and every word past life/tick is zero at every tick
  (Bonus zero). First-failure log line (tick 18):
  `12:49:19 C2S opcode=4014 (0FAE) len=16 hex=00002602120000000000000000000000`.
  The surv-fix2 ticks 18–19 (640, 430) also occur in
  unattended packs, so that two-tick variant is sample
  phase, not registration.
- BP cluster (same run, marker+16/+20 s, concurrent): word
  at `0x77ee50` = 640 then 310; `0x77ee6c` and `0x791c7c`
  both 0 at both cycles (BP-ZERO), consistent with no
  registration. This is corroboration only; the gate
  already failed at witness 3.
- Slot-13 energy at chart 18–27: not evaluated. The brief
  gates it behind witness 3, and no strike registered.

Verdict: judge registration OPEN (1 attempt spent). The
`timeGetTime()` stamp alone does not register strikes in
this pack. Next step, exact: pin statically when the
song-start word `+0x834` latches (dispatcher lead-in arm,
`FUN_00575d70`) relative to the first-4014 cue and the
feed epoch (cue + 5500 ms), and what chart time the warp
(`FUN_0057a240`) maps the new stamps to at the first note
heads; only then adjust epoch/stamp or timing and rerun
this pack with the same witnesses.

## Boot-failure ledger (clock verify follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Drained records do not register strikes | 1 | 1 substantive (surv-clock1; feed loaded + drained, life unattended, Bonus zero) | load.log (`feed loaded count=600`, 417 drain lines) + wire room-stage.log (25 ticks, Bonus zero) |
| Loading gate pixel miss (147) | 1 | 0 (label only) | surv-clock1 drive.log (`badge=0.000`; wire arms bypass it) |

## Script changes in this lane (clock verify follow-up)

None (docs only). Worktree setup claimed slot1 for this
lane.

Scratch-only (not committed): the `surv-clock1` pack and
the BP controller log under `~/scratch/clock-verify-422f0e/`;
the recipe in the surv-fix2 record above reproduces the
run from the kit scripts. No copyrighted bytes are committed.

## Follow-up 2026-12-12 (latch timing) — epoch pinned to cue+2000; rerun OPEN

No rig attempts spent in this lane (static pin only per
brief; no Wine, no captures). Full own-words spec in
`docs/di-interposer.md` § Song-start latch trace. Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2 via REA (batch ids there). Offline evidence
only: the surv-clock1 pack record above plus local chart/
BGM timing corroboration (no bytes committed).

Pin: the song starter stamps `+0x834` with `timeGetTime()`
and sets lead-in `+0x840 = 1` in the same Playing tick whose
phase arm sends the first 4014 (mode-5 entry arm, file
`0xeaf3b`); the dispatcher re-latches `+0x834` at the first
frame at least 2000 ms later (unsigned `0x7d0` compare,
file `0x175dad`) on the multimedia clock. Warp rows are
(ms key, tick value) from a (0,0) loader origin, so a tap
stamped at latch + chart offset judges at that offset.
The only other same-object `+0x834` writer reachable from
input is the code-`0x26` release pause bracket (file
`0xe2081`–`0xe20e7`), which lane codes 1–7 never take.

Why surv-clock1 stayed unattended: epoch cue + 5500 ms
cleared the gate (stamp >= latch) but judged every tap
about 3500 ms late — outside the 25 ms walk-arm window
for every head — so feed loaded + drained>0 + Bonus zero
+ BP-ZERO all follow from the epoch alone. Corroboration
(secondary, offline): o2ma147 level-2 first lane 7200 ms,
first BGM record 2175 ms plus about 1.2 s BGM head silence,
34th lane 21300 ms, against pack anchors onset
cue+5.2..5.5 s, first life drop tick 11, death tick 25:
cue+2000 fits all three, cue+5500 fits none.

Port: `DI_FEED_LEAD_IN_MS` 5500 -> 2000 in
`scripts/wine-scene.py` (one line; no C change). Guard
`test_di_feed_lead_in_matches_song_start_latch`; mutation
proof: 5500 turns it red (`2000 != 5500`), 2000 green.
Suites: `cargo test -p di-interposer` 10 PASS; wire-mash
Python guards targeted 2 PASS (new guard + stamp guard).

Verdict: latch PINNED; judge registration OPEN until
rerun (1 attempt held for the next lane). Next step,
exact: rerun the unchanged surv-fix2 pack command from
the interposer-fix record above (new pack dir only; it
picks up cue+2000 from `scripts/wine-scene.py`). Witnesses
in order: `feed loaded count=600`, `drained>0` during
Playing, then a life deviation from the unattended curve
with nonzero Bonus; only then slot-13 per-channel energy
at 18–27 s (pan 14 predicts `gL/gR ≈ 0.075`) and the
+16/+20 s BP cycles expecting the first nonzero
`0x77ee6c`/`0x791c7c` transition. Residual OPEN at
note-head scale only: cue-detection lag (10 ms poll plus
tap lag) versus dispatcher frame quantization against
the 6/18/25 ms tiers — pin by a stopped-state read of the
latched `+0x834` against the DLL first-stamp log before
trusting a chart-timed schedule to ±25 ms.

## Boot-failure ledger (latch timing follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Drained records judge 3500 ms late (epoch past latch) | 1 | 0 rig attempts in this lane (static pin; surv-clock1 record stands) | load.log/wire anchors above + latch trace batches in `docs/di-interposer.md` |

## Script changes in this lane (latch timing follow-up)

- `scripts/wine-scene.py`: `DI_FEED_LEAD_IN_MS` 5500 -> 2000
  with the static pin cited in the comment (one line).
- `scripts/tests/test_wine_scene_wire_mash.py`: new
  lead-in guard (mutation-proved).
- `docs/di-interposer.md`: latch trace + OPEN-item updates.

Scratch-only (not committed): the carved o2ma147 BGM ogg
and decoded head-silence measurements under `/tmp`
(removed after measurement); no pack was produced in
this lane. No copyrighted bytes are committed.

## Follow-up 2026-12-12 (lead2000 verify) — feed + drain PASS, registration still OPEN

Build `26a023a8` (main; lead-in fix `75a69f0f`). One rig
attempt spent (`surv-lead2000-1`), the surv-fix2 pack
command unchanged (new pack dir only), BP cycles
(`--offsets 16,20`) concurrent as before. No rerun. Pins:
exe `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (unchanged), Wine
11.23, DLL sha256 `16eed78e4aeedd07442d1a649f30e8dc3139513af2b72efa6947d761b1df4abb`
(the runner-built build, staged by the runner). Latch
statics are the batches pinned in `docs/di-interposer.md`
§ Song-start latch trace (dispatcher assembly
`ev_3bd8fe26c05d1511d5cce9e11d706621db9e0bb273f98a5e0c9ba8e43c4ae12c`,
starter `ev_83126e9c810052ac2b024a9726c964d0bc1985e1b80a33166a59ecaf5a2d8a79`).

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode bp --out-dir ~/scratch/lead2000-verify-4622e4/surv-lead2000-1 --drive-log ~/scratch/lead2000-verify-4622e4/surv-lead2000-1/drive.log --offsets 16,20 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/lead2000-verify-4622e4/surv-lead2000-1 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 60 --playing-wire-mash-hold-ms 150 --playing-wire-mash-di --di-interposer --di-interposer-log
```

Pack `~/scratch/lead2000-verify-4622e4/surv-lead2000-1`:
status FAILED on the 147 Loading badge label only
(`warm=0.148 badge=0.000`); manifest/audio/cite PASS.
Manifest file sha256 `967ee862…`, internal manifest
sha256 `7b2e60e5…`, provenance file sha256 `3a9e5ced…`,
audio manifest sha256 `31947521…`, load log sha256
`390bd6c4…`, DLL sha256 `16eed78e…`, drive sha256
`7deb43e7…`, wire sha256 `c36ede87…`, feed sha256
`e05707cf…`, stopped-reads sha256 `8a00da15…`; seed
4611544. Drive reached waiting, wrote 600 feed entries
at the first-4014 cue (`lead_in_ms=2000`, epoch =
cue + 2000 ms), judged 24 wire ticks.

Witnesses, in order:

- Feed loaded: PASS. `[1797053882090] feed loaded
  count=600 origin_ms=1797053884089` (the one pre-feed
  `feed load failed … (retrying)` line is the pre-write
  state).
- Drained>0: PASS. 449 `Device.GetDeviceData drained=1`
  lines, polls 3–455, from 1797053884089 (the epoch),
  plus two `drained=9` lines (polls 147, 180).
- Life deviation with nonzero Bonus: FAIL (first
  failure). Life over the 24 wire 4014 ticks is
  `1000`×10, 940, 880, 820, 760, 700, 640, 640, 520, 430,
  370, 310, 190, 130, 0 — the unattended family (940 at
  tick 11 occurs in unattended `leg2-pan147-1`; the
  intermediate/end variants occur in unattended
  `leg3-bp-w2`, so these are sample phase, not
  registration) — and every word past life/tick is zero
  at every tick (Bonus zero). First-failure log line
  (tick 11, first life drop):
  `13:38:12 C2S opcode=4014 (0FAE) len=16 hex=0000ac030b0000000000000000000000`.
- BP cluster (same run, marker+16/+20 s, concurrent):
  word at `0x77ee50` = 640 then 310; `0x77ee6c` and
  `0x791c7c` both 0 at both cycles (BP-ZERO). This is
  corroboration only; the gate already failed at
  witness 3.
- Slot-13 energy at chart 18–27: not evaluated. The
  brief gates it behind witness 3, and no strike
  registered.

Verdict: judge registration OPEN (1 attempt spent;
max 1 held and spent). The cue + 2000 ms epoch alone
does not register strikes in this pack. Next step,
exact: pin the residual note-head-scale slack by a
stopped-state read of the latched `+0x834` against the
DLL first-stamp log (cue-detection lag versus
dispatcher frame quantization against the 6/18/25 ms
tiers, per the latch-trace record above); only then
adjust epoch/stamp or timing and rerun this pack with
the same witnesses.

## Boot-failure ledger (lead2000 verify follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Drained records do not register strikes | 1 | 1 substantive (surv-lead2000-1; feed loaded + drained, Bonus zero, BP zero) | load.log (`feed loaded count=600`, 449 drained=1 lines) + wire room-stage.log (24 ticks, Bonus zero) |
| Loading gate pixel miss (147) | 1 | 0 (label only) | surv-lead2000-1 drive.log (`badge=0.000`; wire arms bypass it) |

## Script changes in this lane (lead2000 verify follow-up)

None (docs only). Offline guards rerun before the run:
`test_di_feed_lead_in_matches_song_start_latch` +
`test_di_stamp_rides_multimedia_clock` 2 PASS. Worktree
setup claimed slot1 for this lane.

Scratch-only (not committed): the `surv-lead2000-1` pack
and the BP controller log under
`~/scratch/lead2000-verify-4622e4/`; the recipe above
reproduces the run from the kit scripts. No copyrighted
bytes are committed.

## Follow-up 2026-12-12 (note-head feed) — exact onsets drain, registration still OPEN

Build `a3b0fd89` (main `08d8814c` plus the chart-feed lane).
One rig attempt spent (`notehead1`), the surv pack command
with the feed swapped for the note-head version and BP
cycles concurrent. No rerun. Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (unchanged), Wine
11.23, DLL sha256
`e79a21735285e409f1a2539195edfb49aea77248668549d255622686fabac7fd`
(the runner-built build, staged by the runner). Latch and
judge statics are the batches pinned in
`docs/di-interposer.md` (song-start latch trace and
buffered-discard trace).

Feed build (this lane, committed before the attempt):
`di-chart-schedule` (new Rust bin in `crates/di-interposer`)
reads `o2ma147.ojn` through `o2jam-file` (`parse_ojn`,
`parse_ojn_level_events`), builds level 2 with
`o2jam-game::build_level_chart`, and emits `<ms>:<dik>`
groups at `TempoMap::ms_at_tick` onsets (`tick_at_ms`
round-trip pinned per hit). Level 2 is the pack chart: the
34th lane lands at 21300 ms and the first lane at 7200 ms,
both as pinned offline in the latch-timing record. The
schedule covers chart 0..=27000 ms — the slot-13 window
18–27 s is inside it, and the earlier heads are the
survival precondition every prior pack died without (death
before the 20.70 triple on the unattended curve). Exact
onset list used (30 groups, 47 presses; DIK hex; the
20.70/20.85/21.00 slot-13 triple is lane 5 = DIK `25`):

```text
7200:1f,21   8100:1f,21   9600:24,26   10500:24,26
12000:1f,21  12900:1f,21  14550:21     14850:24
15000:21     15300:24     15450:21     15750:39
16200:39     16800:1f,21  17700:21,24  18900:21,39
19200:24,25  20100:25,26  20700:25     20850:25
21000:25     21150:25     21300:25     21450:25
21600:1f,21  22500:21,24  23700:21,39  24000:24,25
24900:25,26  26400:1f,21
```

Schedule file sha256 `e04a366b…` (scratch:
`~/scratch/notehead-feed-44e2ed/o2ma147-l2-0-27000.txt`;
chart `.ojn` sha256 `9b8887c5…`). Hold 80 ms (the level-2
minimum same-lane gap is the 150 ms slot-13 run; the
rotation's 150 ms hold is recorded in the pack params as
inert for chart mode). Offline check after the run:
`feed.bin` presses decode to exactly this list offset by
the spawn epoch (47/47, order and DIKs).

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode bp --out-dir ~/scratch/notehead-feed-44e2ed/notehead1 --drive-log ~/scratch/notehead-feed-44e2ed/notehead1/drive.log --offsets 16,20 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/notehead-feed-44e2ed/notehead1 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 60 --playing-wire-mash-hold-ms 80 --playing-wire-mash-di --playing-wire-mash-di-chart $HOME/scratch/notehead-feed-44e2ed/o2ma147-l2-0-27000.txt --di-interposer --di-interposer-log
```

Pack `~/scratch/notehead-feed-44e2ed/notehead1`: status
FAILED on the 147 Loading badge label only (`warm=0.164
badge=0.001`); manifest/audio/cite PASS. Manifest file
sha256 `b9244615…`, internal manifest sha256 `16871e4d…`,
provenance file sha256 `2ff28df8…`, audio manifest sha256
`e2d843fe…`, load log sha256 `0e670052…`, DLL sha256
`e79a2173…`, drive sha256 `863af261…`, wire sha256
`1bf671c2…`, feed sha256 `b9555d85…`, stopped-reads sha256
`0fe8065e…`; seed 2692028827. Drive reached waiting, wrote
94 feed entries at the first-4014 cue (`lead_in_ms=2000`,
`source=chart:… groups=30`), judged 24 wire ticks.

Witnesses, in order:

- Feed loaded: PASS. `[1797058381817] feed loaded count=94
  origin_ms=1797058391017` (the one pre-feed `feed load
  failed … (retrying)` line is the pre-write state).
- Drained>0: PASS. 53 `Device.GetDeviceData drained=N`
  lines with N>0 (20× `drained=1`, the rest `drained=2`
  choruses at chord onsets), first at origin+1 ms.
- Life deviation with nonzero Bonus: FAIL (first
  failure). Life over the 24 wire 4014 ticks is `1000`×10,
  940, 880, 820, 760, 700, 640, 640, 520, 430, 370, 310,
  190, 130, 0 — tick-identical to the lead2000 rotation
  pack — and every word past life/tick is zero at every
  tick (Bonus zero). First-failure log line (tick 11,
  first life drop):
  `14:53:11 C2S opcode=4014 (0FAE) len=16 hex=0000ac030b0000000000000000000000`.
  The first two chart heads (7200 ms lanes 0+2, 8100 ms)
  precede that drop, so exact note-head timing at the
  cue+2000 epoch still does not register a rated strike.
- BP cluster (same run, marker+16/+20 s, concurrent):
  word at `0x77ee50` = 640 then 310; `0x77ee6c` and
  `0x791c7c` both 0 at both cycles (BP-ZERO). This is
  corroboration only; the gate already failed at
  witness 3.
- Slot-13 energy at chart 18–27: not evaluated. The
  brief gates it behind witness 3, and no strike
  registered.

Verdict: judge registration OPEN (1 attempt spent; max 1
held and spent). Onsets are now exact and verified
offline against `feed.bin`, so the blind-timing variable
is eliminated: what remains is epoch/stamp alignment at
note-head scale (cue-detection lag versus dispatcher
frame quantization against the 7/19/26 ms judge tiers,
per the latch trace). Next step, exact: pin that residual
by a stopped-state read of the latched song-start word
`+0x834` against the DLL's first-stamp reading in the
same boot (log the first `timeGetTime()` stamp the DLL
enqueues); only then adjust epoch or stamp and rerun
this pack with the same witnesses. The poll-driven load
fix and the multimedia-clock stamp form are unchanged
and proven live again by witnesses 1–2.

## Boot-failure ledger (note-head feed follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Drained records do not register strikes | 1 | 1 substantive (notehead1; feed loaded + drained, Bonus zero, BP zero, life tick-identical to lead2000) | load.log (`feed loaded count=94`, 53 drain lines) + wire room-stage.log (24 ticks, Bonus zero) |
| Loading gate pixel miss (147) | 1 | 0 (label only) | notehead1 drive.log (`badge=0.001`; wire arms bypass it) |

## Script changes in this lane (note-head feed follow-up)

- `crates/di-interposer`: `chart_schedule` module +
  `di-chart-schedule` bin (`o2jam-file`/`o2jam-game`
  deps). Guards: 4 unit tests (exact ms, lane DIKs,
  inclusive window, `tick_at_ms` round-trip); lane-table
  mutation goes red (2 failures), restored green.
- `scripts/wine-scene.py`: `parse_di_chart_schedule` /
  `di_chart_entries` (release-before-press at equal ms)
  and `--playing-wire-mash-di-chart`; the chart spawner
  path fails the cue write on a missing/invalid schedule.
  Guards: 3 new Python tests (23 PASS); sort-order
  mutation goes red (1 failure), restored green.
- `scripts/rig-wine-run.sh`: forward
  `--playing-wire-mash-di-chart`, record
  `wire_mash_di_chart=` in pack params.
- `docs/di-interposer.md`: note-head feed section.
  `cargo test -p di-interposer` 14 PASS (4 unit + 10
  integration); fmt/clippy clean on the crate. The C
  interposer is unchanged.

Scratch-only (not committed): the schedule file and the
`notehead1` pack under `~/scratch/notehead-feed-44e2ed/`;
the recipe above reproduces the run from the kit scripts.
No copyrighted bytes are committed.

## Follow-up 2026-12-12 (clock compare) — delta 488 ms, not 3500; epoch held, OPEN

Build `99fa2812` (main) plus this lane's clock controller mode
and DLL first-stamp log. One rig boot spent (`clock1`); no
survival run and no chart play were evaluated — the pack is
the vehicle for the two stopped-state reads only. Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (unchanged), Wine
11.23, DLL sha256 `d299681b29d59c0b18bced64cedc39212f79f5619d7ea01bb9850ca042a4e268`
(the runner-built build with the first-stamp log line).

Statics pulled fresh this lane (REA, Ghidra 12.2, exe
`83a04541…`; own words, no pseudocode): the handoff
`FUN_004db6e0` in NORMAL mode calls the song starter with
ECX = `[state+0x620]`; that object's embedded subobject at
+0x134 is the dispatcher object G; the starter installs the
sink `0x56e170` at G+0xa14 and the back-pointer G+0x824 = song
object, then stamps G+0x834 with `timeGetTime()`, sets play
state G+0x828 = 2 and lead-in G+0x840 = 1; the dispatcher
`FUN_00575d70` re-latches G+0x834 at the first frame at least
2000 ms later and clears +0x840. Evidence: batch
`ev_58b8c3495b7838025da445228f1535bbfe5d28f7cc83c37a16373f1d139afdcd`
(handoff/song-start/dispatcher),
`ev_afc960e0661ce286cbbcfd00ba716eb30cbbce5b4da1d75d4672d809623b1a38`
(song-start assembly: G = object+0x134, sink/back-pointer,
starter called on G),
`ev_897788b46b2e19a9e79c136d0b1fe085ecf3f1e5ab1e1618eb85d079cd0882c7`
(handoff assembly: NORMAL arm ECX = `[state+0x620]`),
`ev_4bacae57497f232e1e4dbdd93c861a2c6a571e3e94c112513ce333c91646c1e8`
(starter assembly: `timeGetTime()` store at +0x834,
+0x828 = 2, +0x840 = 1). Prior latch batches in
`docs/di-interposer.md` § Song-start latch trace unchanged.

Boot (surv-fix2 pack command unchanged, new pack dir, the BP
controller replaced by the clock controller concurrent; the
attach path is the proven one — Wine pid 304 from
`wine tasklist`, never the unix pid):

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode clock --out-dir ~/scratch/clock-compare-2b71c2/clock1 --drive-log ~/scratch/clock-compare-2b71c2/clock1/drive.log &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/clock-compare-2b71c2/clock1 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 60 --playing-wire-mash-hold-ms 150 --playing-wire-mash-di --di-interposer --di-interposer-log
```

Pack `~/scratch/clock-compare-2b71c2/clock1`: status FAILED
on the 147 Loading badge label only; manifest/audio/cite
PASS. Manifest file sha256 `f010ea01…`, internal manifest
sha256 `490f1bfa…`, provenance file sha256 `6bca9f94…`,
audio manifest sha256 `1a71d9d3…`, load log sha256
`d2addff4…`, DLL sha256 `d299681b…`, drive sha256
`9aeba68a…`, wire sha256 `71c77524…`, feed sha256
`31abfde1…`, stopped-reads sha256 `933f6118…`; seed
450026029. Drive reached waiting, wrote 600 rotation feed
entries at the first-4014 cue (`lead_in_ms=2000`).

The two stopped-state reads (one boot, wpid 304):

- Waiting (`screen=waiting`): `P = 0x18fad28`,
  `S = [P+0xf6c] = 0x63af7f8`, `[S+0x620] = 0x4e` — the
  waiting state holds no song object at +0x620, so no
  +0x834 reading exists at Waiting (verdict
  CLOCK-INVALID/PRESTART baseline; the bogus cluster read
  through `0x4e + 0x134` failed parsing). Pair value at
  Waiting: none (no latched word yet).
- First 4014 (`wire mash first 4014`): `S = 0x65d5608`
  (Playing state), `O = [S+0x620] = 0x63e4b78`,
  `G = O+0x134 = 0x63e4cac`; validators match —
  `[G+0x824] = O`, `[G+0xa14] = 0x56e170`, play
  `[G+0x828] = 2`, lead `[G+0x840] = 1` (pre-latch), so
  `[G+0x834] = 87977309` (`0x53e6d5d`) is the starter
  stamp in the multimedia-clock domain (verdict
  CLOCK-STARTER, chain MATCH).

DLL side (same boot): `[1797059126734] feed loaded
count=600 origin_ms=1797059128733`, and the new first-stamp
line `[1797059128733] feed first stamp_ms=87979797
target_ms=1797059128733 now_ms=1797059128733` — the first
entry enqueued exactly at its target, stamp in the same
multimedia domain as +0x834, log prefix in unix ms at the
same instant.

Delta: planned latch = starter + 2000 = `87979309`;
first-stamp − planned latch = `87979797 − 87979309 =
+488 ms`. Cross-check in the unix domain: the first-stamp
line fixes unix−multimedia offset `1796971148936` for this
boot, giving starter-implied unix `1797059126245` and
origin − starter = 2488 = 2000 + 488. Frame quantization
(the latch lands on the first dispatcher frame at ≥2000 ms)
subtracts at most one frame (tens of ms) from 488; it does
not move the scale. Freeze note: the first-4014 attach
stopped the process pre-latch (`lead = 1`), so this boot's
actual latch shifted on detach by the freeze duration; the
planned latch above (starter read + 2000) is the quantity
the feed epoch targets, and the DLL stamp form
(`timeGetTime() + target − unix_now`) is freeze-invariant
because both clocks advance together across the stop.

Verdict: OPEN. The measured delta is +488 ms, not the
3500 ms scale of the surv-clock1 lateness (that was the old
cue + 5500 epoch against the 2000 latch, already corrected
in `75a69f0f`), so per the lane rule the epoch/stamp is NOT
adjusted: `DI_FEED_LEAD_IN_MS` stays 2000 and the stamp form
is unchanged. What remains pinned is the residual itself:
the first tap judges 488 ms after chart zero, i.e. the
cue-detection chain (wire tap receipt → drive poll →
spawner epoch) plus any starter-to-4014 send path inside
the exe tick totals 488 ms against the starter stamp. The
drive poll is 10 ms (`WIRE_CUE_POLL_SECONDS = 0.01`) and
the tap is line-buffered, so the poll interval alone does
not explain 488; the split between detection lag and an
exe-side starter→send gap is inseparable in this boot.
Corroboration only (the pack was not a chart-play leg):
feed loaded + 467 drained lines, life over the 24 wire
4014 ticks is the unattended family with Bonus zero at
every tick — consistent with a 488 ms judging offset
outside the 25 ms walk-arm tier, not a measurement of it.
Next step, exact: timestamp the wire tap's receipt with a
millisecond epoch in one boot and compare it against the
starter-implied unix above (`1797059126245` class of
anchor, from the first-stamp line's clock offset); if tap
receipt sits at the starter and drive detection is the
+488, anchor the feed epoch to the tap receipt instead of
the spawner wall time, pin the measured lag as the new
lead-in correction, and rerun the notehead pack with the
same witnesses (`feed loaded`, `drained>0`, life deviation
with nonzero Bonus).

## Boot-failure ledger (clock compare follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Cue-to-starter slack 488 ms (epoch judged late, not 3500) | 1 | 1 substantive (clock1; delta measured, epoch held per rule) | stopped-reads-clock-first4014.log (`start834=87977309`, lead=1) + load.log (`feed first stamp_ms=87979797`, `origin_ms=1797059128733`) |
| Waiting state holds no song object at +0x620 | 1 | 1 (baseline read; no +0x834 exists pre-start) | stopped-reads-clock-waiting.log (`[S+0x620]=0x4e`, CLOCK-INVALID) |
| Loading gate pixel miss (147) | 1 | 0 (label only) | clock1 drive.log (wire arms bypass it) |

## Script changes in this lane (clock compare follow-up)

- `scripts/rig-stopped-cycles.py`: new `clock` mode
  (Waiting attach, then first-4014 attach; chain
  `[0x762b44] → P → [P+0xf6c] → [S+0x620] → G = O+0x134`,
  x/12x cluster at G+0x820, sink validator, phase verdict
  PRESTART/STARTER/LATCHED; a Waiting parse failure does
  not abort the first-4014 cycle).
- `tools/di-interposer/dinput-interposer.c`: first enqueued
  stamp logged once (`feed first stamp_ms=… target_ms=…
  now_ms=…`); logging only, stamp form unchanged. Probe
  build sha256 `7c957ffb…`; pack build `d299681b…`.
- `scripts/tests/test_rig_stopped_cycles.py`: 2 new guards
  (starter phase chain, waiting/latched phases + markers),
  9 PASS. `scripts/tests/test_wine_scene_wire_mash.py`:
  1 new guard (first-stamp log pin), 24 PASS.
- No epoch/stamp adjustment (delta rule unmet, above).

Scratch-only (not committed): the `clock1` pack and the
controller log under `~/scratch/clock-compare-2b71c2/`; the
recipe above reproduces the run from the kit scripts. No
copyrighted bytes are committed.

## Follow-up 2026-12-12 (wire receipt stamp) — receipt lags starter by 403 ms; epoch held, OPEN

Build `c3ac407d` (this lane, on main `79fdc6d3`). One
substantive rig boot (`receipt4`, the first boot to reach the
first 4014 tick), preceded by three pre-Waiting join boot
failures (`receipt1`–`receipt3`: dclick sent, `joined=False`,
no `0BBA`, zero `4014` frames; 0 substantive attempts; each
pack kept whole with manifest/audio/cite PASS and
`wire_first4014_receipt_unix_ms=none`). Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 (unchanged), Wine 11.23, tunneled DLL
sha256 `9fb59608…`.

Boot (surv shape, tap train cut to 30 s, clock controller
concurrent as in clock1; the attach path unchanged — Wine pid
304 from `wine tasklist`, never the unix pid):

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode clock --out-dir ~/scratch/wire-stamp-fd2a5f/receipt4 --drive-log ~/scratch/wire-stamp-fd2a5f/receipt4/drive.log &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/wire-stamp-fd2a5f/receipt4 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 30 --playing-wire-mash-hold-ms 150 --playing-wire-mash-di --di-interposer --di-interposer-log
```

Pack `~/scratch/wire-stamp-fd2a5f/receipt4`: status FAILED
on the 147 Loading badge label only (`warm=0.164
badge=0.001`); manifest/audio/cite PASS. Manifest file
sha256 `91d45fe7…`, provenance file sha256 `be62547f…`,
audio manifest sha256 `9adb52e1…`, load log sha256
`9d8c02ec…`, DLL sha256 `9fb59608…`, drive sha256
`862507d9…`, wire sha256 `e3d0d2a9…`, feed sha256
`4dcc65b0…`, stopped-reads sha256 `6abbc10f…`; seed
959611046. Drive reached waiting, wrote 300 rotation feed
entries at the first-4014 cue (`lead_in_ms=2000`).

Witnesses (same boot):

- Receipt timestamp present: PASS. Drive log `wire mash
  first 4014 cue=wire:C2S:4014 receipt_unix_ms=1797061486098
  mono_ns=90264281551663`, and the pack params carry
  `wire_first4014_receipt_unix_ms=1797061486098`.
- Starter anchor (clock read, same boot):
  `stopped-reads-clock-first4014.log` verdict
  CLOCK-STARTER, chain MATCH (`[G+0x824]` back-pointer,
  sink `0x56e170`, play 2, lead 1 pre-latch),
  `start834=90336758`. DLL first-stamp line
  `[1797061488099] feed first stamp_ms=90339161
  target_ms=1797061488098 now_ms=1797061488099` fixes the
  unix−multimedia offset `1797061488098 − 90339161 =
  1796971148937`, so starter-implied unix =
  `90336758 + 1796971148937 = 1797061485695` (this boot's
  anchor, not clock1's `1797059126245`), and first-stamp −
  planned latch = `90339161 − (90336758 + 2000) = +403 ms`,
  reproducing the clock1 method at 403 ms.
- Receipt vs starter: `1797061486098 − 1797061485695 =
  +403 ms`. The receipt stamp therefore reproduces the
  first-stamp delta exactly, with no spawner in between:
  the drive log and the DLL both read `epoch_ms =
  origin_ms = 1797061488098 = receipt + 2000` exactly
  (`origin − receipt = 2000`, `origin − starter = 2403`),
  so the spawner contributes 0 ms here and the 403 ms sits
  at or before drive detection (starter stamp → first 4014
  send inside the exe tick → tap file write → 10 ms drive
  poll). The DLL feed-loaded prefix reads
  `1797061486097`, 1 ms before the drive receipt (FILETIME
  vs `time.time()` rounding on the same host clock); the
  split inside the 403 ms stays inseparable in this boot,
  as in clock1 (488 ms there; the residual varies by boot).
- Verdict: receipt lag explains the miss in magnitude and
  is itself the open residual. The feed epoch lands
  403 ms past the planned latch (starter + 2000), outside
  the 25 ms walk-arm tier, so the first tap judges
  403 ms after chart zero regardless of the spawner.
  Corroboration only (not a chart-play leg): feed loaded
  count=300, 300 `GetDeviceData drained>0` lines, life over
  the 24 wire 4014 ticks is the unattended family
  (`1000`×9, 940, 880, 820, 760, 760, 700, 640, 610, 490,
  430, 310, 310, 190, 100, 0) with every word past
  life/tick zero (Bonus zero). Per the lane rule (delta is
  the 403 ms class of clock1's 488 ms, not the 3500 ms
  scale) the epoch/stamp is NOT adjusted:
  `DI_FEED_LEAD_IN_MS` stays 2000 and the stamp form is
  unchanged. Next step, exact: split the 403 ms inside
  the exe tick — timestamp the 4014 frame inside the tap
  relay (`WireLog.frame` in `wine-room-host.py`, currently
  `HH:MM:SS` only) in one boot, or read the handoff →
  phase-arm frame path statically for the starter-to-send
  gap; only then anchor the feed epoch to the starter
  instead of the spawner wall time and rerun the notehead
  pack with the same witnesses.

## Boot-failure ledger (wire receipt follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Join miss, no 0BBA (pre-Waiting) | 3 | 0 substantive (`receipt1`–`receipt3`; `receipt4` reached the tick) | drive.log `join attempt 1 joined=False` + wire zero `3002`/`4014` + manifests `.../receipt{1,2,3}/manifest.json` (`wire_first4014_receipt_unix_ms=none`) |
| Receipt lags starter 403 ms (epoch judged late) | 1 | 1 substantive (receipt4; delta measured, epoch held per rule) | drive.log (`receipt_unix_ms=1797061486098`) + manifest params (same value) + stopped-reads-clock-first4014.log (`start834=90336758`, lead=1) + load.log (`feed first stamp_ms=90339161`, `origin_ms=1797061488098`) |
| Loading gate pixel miss (147) | 1 | 0 (label only) | receipt4 drive.log (wire arms bypass it) |

## Script changes in this lane (wire receipt follow-up)

- `scripts/wine-scene.py`: `WireMashArm` stamps
  `receipt_unix_ms` (unix ms) at first-4014 detection
  beside `mono_ns` and stores `cue_unix_ms`; logging only,
  cue path and spawner epoch unchanged.
- `scripts/rig-wine-run.sh`: `first4014_receipt_field`
  extracts the stamp from drive.log into pack params as
  `wire_first4014_receipt_unix_ms=…` (`none` when no cue).
- `scripts/tests/test_wine_scene_wire_mash.py`: receipt
  guards extended (arm stamp in the cue window + log
  line; runner param pin). 33 PASS with
  `test_rig_stopped_cycles`.
- No epoch/stamp adjustment (delta rule unmet, above).

Scratch-only (not committed): the `receipt1`–`receipt4`
packs and controller logs under
`~/scratch/wire-stamp-fd2a5f/`; the recipe above reproduces
the substantive run from the kit scripts. No copyrighted
bytes are committed.

## Follow-up 2026-12-12 (4014 handoff static) — exe path straight-line; 403 split OPEN

Static read only (no rig boot, 0 attempts); oracle is the exe
(`83a04541…72c823b`, Ghidra 12.2 via REA). Full hop list with
VA/file offsets and evidence ids:
`docs/di-interposer.md` § 4014 handoff hops. Summary of the
chain from the starter stamp (`+0x834` store in `FUN_005759e0`,
file `0x1759e0`) to the drive receipt:

- Starter → song-start return → handoff tail (`FUN_004db6e0`,
  file `0xdb6e0`) → timed arm (`FUN_004ea800`) → mode-4 arm
  (`FUN_004eae40`, file `0xeae40`) → Playing tick
  (`FUN_004ea8b0`, file `0xea8b0`): synchronous calls in ONE tick
  invocation; phase read `FUN_00570a50` (song `+0x3c == 2`)
  enters `FUN_004eaec0` (file `0xeaec0`) same invocation. Zero
  frames, zero polls, zero queue hops in every body.
- Entry copies the stats template (`FUN_005412e0`, 11×`u16` +
  1×`u32`), then send slot vtable `+0x84` on the Playing vtable
  at `0x64addc` → thunk `FUN_004e5230` → builder `FUN_004dd460`
  `0xfae` case (append kind/value/seq/`u32`×3) → commit
  `FUN_00556270` with `(0, 0)`: both the dedup-queue arm and the
  timeout-wait arm are skipped for these arguments, straight to
  the session virtual send call. No gateway queue drain exists
  on the 4014 path.
- Tap relay: blocking `recv`, line-buffered log write (no poll).
  Drive poll: 10 ms (`WIRE_CUE_POLL_SECONDS = 0.01`), detection
  lag 0..10 ms + scan. Spawner measured 0 ms in receipt4.
- Phase-arm side: play advance `FUN_00571060` (sole direct
  caller `FUN_004de7e0`, frame cadence, no ms constant) →
  dispatcher lead-in (`FUN_00575d70`): re-latch `+0x834` at the
  first invocation ≥2000 ms, then warp `FUN_0057a240` pump.
  Frame quantization applies to the latch only, never to
  starter→4014.

Verdict: OPEN split, narrowed. The exe starter-to-send-
invocation path holds no interval constant and no queue/poll
hop; with drive poll ≤10 ms and spawner 0 ms, at least roughly
393 ms of receipt4's 403 ms sits in hops static cannot price
(final virtual send impl at `*(session+8)` slot `+0x24`,
identity unresolved statically; socket/Wine flush; tap relay
scheduling; host tick scheduling). Next step, exact: stamp the
4014 frame inside the tap relay (`WireLog.frame` in
`scripts/wine-room-host.py`, currently `HH:MM:SS` only) with a
unix-ms epoch in one boot with the clock controller; relay
stamp − starter-implied unix prices exe send + socket + relay,
receipt − relay stamp prices file write + 10 ms poll. No epoch
adjustment (no new constant; `DI_FEED_LEAD_IN_MS` stays 2000).

## Follow-up 2026-12-12 (relay stamp) — receipt side priced at 3 ms; 474 ms pre-relay OPEN

Build `9e9d52f7` (main) plus this lane's `unix_ms=` stamp in
`WireLog.frame` (`scripts/wine-room-host.py`; logging only, the
`HH:MM:SS C2S opcode=` prefix the drive polls is unchanged).
One rig boot spent (`relay1`, the single allowed run; it
reached the first 4014, so 1 substantive attempt). Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (unchanged), Wine 11.23,
tunneled DLL sha256 `dbf9b36e…`. Static hops and evidence ids
unchanged from the 4014 handoff trace above (chain
`ev_2e283393…`, send slot `ev_771d83f3…`, builder
`ev_ce96883c…`, commit `ev_502016cc…`).

Boot (surv shape, tap train 30 s, clock controller concurrent
as in receipt4; attach path unchanged — Wine pid 304 from
`wine tasklist`, never the unix pid):

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode clock --out-dir ~/scratch/relay-stamp-e83c71/relay1 --drive-log ~/scratch/relay-stamp-e83c71/relay1/drive.log &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/relay-stamp-e83c71/relay1 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 30 --playing-wire-mash-hold-ms 150 --playing-wire-mash-di --di-interposer --di-interposer-log
```

Pack `~/scratch/relay-stamp-e83c71/relay1`: status FAILED on
the 147 Loading badge label only (`warm=0.148 badge=0.000`);
manifest/audio/cite PASS. Manifest file sha256 `963d100c…`,
provenance file sha256 `0b452f31…`, citation sha256
`601cb529…`, audio manifest sha256 `c67202df…`, load log
sha256 `39d38167…`, DLL sha256 `dbf9b36e…`, drive sha256
`736fc77b…`, wire sha256 `3b7c8973…`, stopped-reads
first4014 sha256 `0e9cf4de…`, waiting sha256 `b01d113a…`;
seed 854812348. Drive reached waiting, wrote 300 rotation
feed entries at the first-4014 cue (`lead_in_ms=2000`); the
load log shows 300 `drained=1` lines (corroboration only, not
a chart-play leg).

Witnesses (same boot):

- Relay stamp present: first wire line reads
  `16:06:31 C2S opcode=4014 (0FAE) len=16 hex=… unix_ms=1797062791592`.
- Starter anchor (clock read, same boot):
  `stopped-reads-clock-first4014.log` verdict CLOCK-STARTER,
  chain MATCH (back-pointer, sink `0x56e170`, play 2, lead 1
  pre-latch), `start834=91642183`. DLL first-stamp line
  `[1797062793595] feed first stamp_ms=91644660
  target_ms=1797062793595 now_ms=1797062793595` fixes the
  unix−multimedia offset
  `1797062793595 − 91644660 = 1796971148935`, so
  starter-implied unix =
  `91642183 + 1796971148935 = 1797062791118`.
- **Relay − starter = 1797062791592 − 1797062791118 =
  474 ms** — exe send + socket + tap relay recv-to-log.
- **Receipt − relay = 1797062791595 − 1797062791592 =
  3 ms** — file write + 10 ms drive poll, in class.
  Total receipt − starter = 477 ms, and first-stamp −
  planned latch = `91644660 − (91642183 + 2000) = +477 ms`,
  reproducing the clock1 (488 ms) / receipt4 (403 ms)
  method; `origin − receipt = 2000` exactly, so the
  spawner again contributes 0 ms.

Verdict: the split is priced on the receipt side — file
write plus poll cost 3 ms in this boot, well under the
10 ms poll bound — so the hundreds-of-ms residual (474 ms
here) sits before the relay log write: final virtual send
impl at `*(session+8)` slot `+0x24`, socket/Wine flush, tap
relay recv scheduling, or host tick scheduling. No epoch
adjustment (no new constant; `DI_FEED_LEAD_IN_MS` stays
2000). Next step, exact: identify the final virtual send
impl (stopped-state vtable read of `*(session+8)`, or its
ctor xref).

## Boot-failure ledger (relay stamp follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Relay-to-starter lag 474 ms (pre-relay, epoch judged late) | 1 | 1 substantive (relay1; delta measured, epoch held per rule) | wire/room-stage.log:68 (`unix_ms=1797062791592`) + drive.log (`receipt_unix_ms=1797062791595`) + stopped-reads-clock-first4014.log (`start834=91642183`, lead=1) + load.log (`feed first stamp_ms=91644660`, `origin_ms=1797062793595`) |
| Waiting state holds no song object at +0x620 | 1 | 1 (baseline read; no +0x834 exists pre-start) | stopped-reads-clock-waiting.log (CLOCK-PRESTART) |
| Loading gate pixel miss (147) | 1 | 0 (label only) | relay1 drive.log (wire arms bypass it) |

## Script changes in this lane (relay stamp follow-up)

- `scripts/wine-room-host.py`: `WireLog.frame` stamps
  `unix_ms=` (epoch ms from the same `time.time()` reading
  as the `HH:MM:SS` prefix) on every relayed frame line;
  prefix shape, frame bytes, and forwarding unchanged.
- `scripts/tests/test_wine_room_host_wirelog.py`: new guard
  (stamp present and in-window, prefix preserved, shared
  tap parser accepts the line with the body byte-identical).
  Hermetic suites run: new guard 1 PASS, `test_wire_frames`
  6 PASS, `test_wine_scene_wire_mash` 24 PASS,
  `test_join_stimulus` 39 PASS.
- No epoch/stamp adjustment (delta rule unmet, above).

Scratch-only (not committed): the `relay1` pack and the
controller log under `~/scratch/relay-stamp-e83c71/`; the
recipe above reproduces the run from the kit scripts. No
copyrighted bytes are committed.

## Follow-up 2026-12-12 (virtual send static) — final impl pinned; 474 ms case OPEN

Static only (no rig boot, 0 attempts); oracle is the exe
(`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2 via REA). Full trace with VA/file offsets and
evidence ids: `docs/di-interposer.md` § Final virtual send
trace. Summary:

- Identity settled by ctor chain, not a stopped read: session
  global `[0x76835c]` sole writer is the `CNetHandler` ctor
  `FUN_00557cb0` (file `0x157cb0`); its `CNetBase` base ctor
  `FUN_00555ee0` builds an embedded `JNetTCPManager` at
  session+8 (`FUN_00554c30`, vtable `0x64cf8c`) and an embedded
  `JTCPSocket` at session+0x4110 (`FUN_00555980`, vtable
  `0x64cfd8`). So `*(session+8)` is the manager subobject's
  vtable pointer, and slot `+0x24` there is `FUN_00554f70`
  (file `0x154f70`).
- `FUN_00554f70` = enqueue (`FUN_00554800`, file `0x154800`:
  outer critical section at manager `+0x40e8`, fixed `0x2000`
  copies, ring push into the queue at `+0x1c`), then flush
  slot `+4` (`FUN_00554fa0`, file `0x154fa0`): dequeue at most
  one message when no remainder is in flight (`+0x8c`/`+0x90`),
  leave the section, one send attempt through the socket
  object's slot `+0xc` = `JTCPSocket` `FUN_00555b70` (file
  `0x155b70`, handle at socket `+4`, flags 0). Error `0x2733`
  (10035) returns silently with the remainder kept; partial
  sends keep the remainder. The net thread (`FUN_00554d90`)
  re-drives the same flush on FD_WRITE after an INFINITE
  event wait (mask `0x33`).
- No interval in the chain: no sleep, select timeout, or poll
  anywhere in enqueue/flush/send; only the two critical
  sections block. The exe's sole `WSASend` loop with
  `Sleep(10)` (`NetLib::CSocket`, `FUN_005c98c0`) is a
  different 3-argument bool wrapper, excluded by signature.

Verdict: the 474 ms pre-relay leg has no exe-side interval
above the socket when no remainder was in flight (the 4014
send then issues inside its own commit call); when a remainder
was in flight, that flush sends only the old remainder and
the 4014 waits for the next flush / FD_WRITE wake. Which case
held at the first 4014 in `relay1` is OPEN. Next step, exact:
one boot with stopped-state reads at the first 4014
(tasklist-wpid attach as in the clock reads) of manager
`+0x8c` remaining, `+0x90` sent offset, and send-queue count
(queue at manager `+0x1c`, count at queue `+0x10`), manager =
`[0x76835c] + 8`, plus a `TCP_NODELAY` getsockopt read at the
same stop (no `setsockopt` appears in the socket-create
helpers read). No epoch adjustment (no new constant;
`DI_FEED_LEAD_IN_MS` stays 2000); no port and no script
changes in this lane.

## Follow-up 2026-12-12 (queue read) — remaining 0 at the stop; count missed by a controller bug (fixed); transient partial OPEN

Base main `7270d24d`; lane commits `53c571a7` (queue mode) +
`7313a6a1` (embedded-count fix). One rig boot spent (`queue1`;
it reached the first 4014, so 1 substantive attempt). Pins:
exe `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (unchanged), Wine 11.23,
staged DI DLL sha256 `d02681f35138…`. Packs in
`~/scratch/queue-read-76b203/` (git-ignored; no copyrighted
bytes committed). Oracle unchanged (virtual-send statics
above); this capture is the regression net only.

Boot (relay1 shape; `rig-stopped-cycles.py --mode queue`
concurrent, fast 20 ms marker poll, tasklist wpid 304, never
the unix pid; one attach at the first-4014 marker, all reads
in that one stop, plus a best-effort clock anchor):

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode queue --out-dir ~/scratch/queue-read-76b203/queue1 --drive-log ~/scratch/queue-read-76b203/queue1/drive.log --marker-timeout 360 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/queue-read-76b203/queue1 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 30 --playing-wire-mash-hold-ms 150 --playing-wire-mash-di --di-interposer --di-interposer-log
```

Pack `queue1`: status FAILED on the 147 Loading badge label
only (`badge=0.000`); manifest/audio/cite PASS. Manifest file
sha256 `d67f15c8…`, provenance `061a10ac…`, citation
`3f4282b3…`, audio manifest `cee2ede7…`, drive `56f24e4a…`,
wire `44601d98…`, load log `f06c1ea1…`, stopped-reads queue
`ee2d6e16…`, controller log `b0db76c0…` (scratch root). Drive
reached waiting; the first-4014 receipt line is drive.log:49.

Words read at the stop (manager = `[0x76835c] + 8
= 0x383bf98 + 8 = 0x383bfa0`):

| Word | Address | Value |
|---|---|---|
| session `[0x76835c]` | `0x76835c` | `0x383bf98` |
| manager vtable `*(session+8)` (validator) | `0x383bfa0` | `0x64cf8c` PASS |
| socket object `[manager+0xc]` (validator) | `0x383bfac` | `0x38400a8` == session+0x4110 PASS |
| **remaining** `[manager+0x8c]` | `0x383c02c` | **0** |
| **sent offset** `[manager+0x90]` | `0x383c030` | **20** (pair `[0, 20, 0, 356]`; +0x98 word 356 is the thread handle slot) |
| queue word 0 `[manager+0x1c]` | `0x383bfbc` | `0x64ceb0` (informational; see bug below) |
| **queue count** | manager+0x2c | **NOT READ** (controller bug) |

Controller bug (this boot): the queue1 controller treated
queue word 0 as a queue pointer and read `[0x64ceb0+0x10]
= [0x64cec0]` (`otwo+0x24cec0` exe bytes `cec020eb…`), then
emitted `VERDICT QUEUE-QUEUED count=3468697835`. That verdict
is invalid and is retracted here; `3468697835` is not a count.
Statics correction, pulled this lane (REA, Ghidra 12.2, same
exe hash): the flush (`FUN_00554fa0`, file `0x154fa0`,
assembly evidence `ev_c50ae71eca72ef0fa4d8122cd225cb7b2d305a0f0b45d35e293640e5f4da271a`)
computes ECX = manager+0x1c by address arithmetic before the
queue-empty/dequeue helpers — the queue is embedded at
manager+0x1c, never loaded through a pointer — and the ring
push (`FUN_005538a0`, file `0x1538a0`, batch evidence
`ev_4162a3a85f738814424247df7eb77624e11af91c8709f0f77b5e645a02255e41`)
increments the count word at queue+0x10. The count therefore
lives at manager+0x1c+0x10 = manager+0x2c (`0x383bfcc` this
boot), one word past the 4-word read at `0x383bfbc` (words
+0x1c..+0x28), so it was not captured. Fix landed after the
boot (`7313a6a1`): the controller reads manager+0x2c directly
and a decoy-pointer seam guard pins the embedded read; live
proof of the fixed read is pending a future boot.

Timing witnesses (same boot): first wire 4014
`unix_ms=1797064192336` len 16; drive receipt
`receipt_unix_ms=1797064192345` (receipt − relay = 9 ms);
clock anchor in the same stop `CLOCK-STARTER` chain MATCH
`start834=93043022` lead 1; DLL first-stamp line
`stamp_ms=93045409 target_ms=1797064194345` gives offset
`1796971148936`, starter-implied unix `1797064191958`.
**Relay − starter = 378 ms** (receipt − starter 387 ms;
relay1 was 474/477 ms) — the gap class reproduces. Controller
marker seen 8.2 ms after the drive receipt line's mono stamp
(fast poll); the freeze itself is after that (winedbg
handshake, unmeasured), and every read is in the one stop.

Verdict:

- **Partial/10035 remainder rule: answered by the statics.**
  A partial send subtracts/adds and keeps a nonzero
  remainder; error `0x2733` (10035) on a −1 result returns 0
  silently with both words untouched and no retry in the
  call; the next flush sends only the old remainder. A kept
  remainder waits for the next enqueue-flush or the net
  thread's FD_WRITE wake (INFINITE wait, no timer). One send
  attempt per flush. (Flush assembly `ev_c50ae71e…` above,
  batch `ev_4162a3a8…` above, plus the prior trace batches in
  `docs/di-interposer.md`.)
- **Sample: no remainder in flight at the stop.** Remaining
  0 with sent 20 means the last dequeued message had sent in
  full (dequeue zeroes sent, a partial would leave
  remaining > 0). Validators pass live (vtable, socket
  binding), so the manager identity is the pinned one.
- **Count: OPEN.** Not read (bug above); `QUEUE-EMPTY` is
  therefore not proven — only `remaining == 0` is.
- **Transient partial during the 378 ms window: OPEN.**
  The cue is receipt-side: the host logs a frame only when
  complete, and the attach follows the drive receipt line,
  so a partial that FD_WRITE cleared before the host logged
  the frame would read remaining 0 here by construction.
  What the sample excludes is a remainder still held at the
  stop. Next step, exact: (1) rerun this boot shape with
  the fixed controller to capture the count at manager+0x2c
  at the same cue; (2) price a transient at the tap instead
  of by stop timing — stamp first-bytes vs frame-complete
  in the wire relay so a trickled (partial + FD_WRITE)
  frame separates from a whole frame arriving late. A
  `TCP_NODELAY` getsockopt read was not taken in this boot
  (lead scope was the three queue words); it stays open
  from the virtual-send follow-up. No epoch adjustment.

## Boot-failure ledger (queue-read follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Queue-count deref bug (controller read [queue word0+0x10]) | 1 | 1 substantive (remaining/sent read; count missed) | queue1 stopped-reads-queue-cycle1.log (`x/4x 0x64cec0` exe bytes) + fix `7313a6a1` |
| Invalid pack verdict QUEUE-QUEUED from the garbage count | 1 | 0 (retracted above) | queue1 controller.log / stopped-reads.log |
| Loading gate pixel miss (147) | 1 | 0 (label only) | queue1 drive.log (`badge=0.000`) |

## Script changes in this lane (queue-read follow-up)

- `scripts/rig-stopped-cycles.py`: `--mode queue` (one attach
  at the first-4014 marker, 20 ms marker poll, session/manager
  validators, remaining/sent, embedded queue count at
  manager+0x2c after `7313a6a1`, best-effort clock anchor in
  the same stop).
- `scripts/tests/test_rig_stopped_cycles.py`: 12 guards
  (3 new queue guards: empty with anchor, remainder,
  queued/invalid, plus the decoy-pointer embedded-count pin
  folded into the queue table). No Rust files changed.

Scratch-only (not committed): the `queue1` pack and
`controller.log` under `~/scratch/queue-read-76b203/`; the
recipe above reproduces the run from the kit scripts. No
copyrighted bytes are committed.

## Follow-up 2026-12-12 (count boot) — boot failure at preflight, 0 attempts; no retry

Base main `f8a57d88`; lane commit `d4c2e6c9` (tap first-bytes
stamp, below) plus this record. One boot invocation spent
(`count1`); it failed before the first 4014, so it counts as
a boot failure with **0 substantive attempts** and the lane
stopped there (max 1 substantive boot; no retry attempted).
Pins: exe `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (unchanged; `rig-setup.sh
probe` all PASS before the boot), Wine 11.23, staged DI DLL
sha256 `0cbb8361b25a…` (built and staged by the runner before
the preflight refusal, then unstaged). Packs in
`~/scratch/count-boot-8eac86/` (git-ignored; no copyrighted
bytes committed). No new REA evidence this lane: the queue
statics are the prior lane's (flush `FUN_00554fa0` assembly
evidence `ev_c50ae71eca72ef0fa4d8122cd225cb7b2d305a0f0b45d35e293640e5f4da271a`,
ring push `FUN_005538a0` batch evidence
`ev_4162a3a85f738814424247df7eb77624e11af91c8709f0f77b5e645a02255e41`).

Failure (verbatim first observable):

```
rig-preflight: FAIL install-root: .../install-root/O2Jam unreadable — claim a pool slot first (scripts/worktree-setup.sh; symlinks into ~/scratch/install-data) (exit 14)
```

This fresh worktree had not run `scripts/worktree-setup.sh`,
so `install-root/` was absent (lane setup omission). The exe
never launched: no `drive.log`, no first 4014, no stopped
read, and no manifest/provenance/audio pack (the runner kept
the partial pack, status `FAILED`). Recipe attempted (the
queue1 shape, fixed controller, new scratch dir):

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode queue --out-dir ~/scratch/count-boot-8eac86/count1 --drive-log ~/scratch/count-boot-8eac86/count1/drive.log --marker-timeout 360 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/count-boot-8eac86/count1 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 30 --playing-wire-mash-hold-ms 150 --playing-wire-mash-di --di-interposer --di-interposer-log
```

Pack `count1`: report.md sha256 `89905610…`, phases-boot.log
`3ab0f43d…`, status `03cbb6c5…` (`FAILED`), argv.txt
`1e25b9ea…`, wire/room-stage.log `e68046e7…` (listening line
only), controller log `bc7455d3…` (scratch root; `WPID NOT
FOUND`, exit 3 — no exe ever appeared for `wine tasklist`).

Requested witnesses — all NOT measured this boot:

| Witness | Value |
|---|---|
| remaining `[manager+0x8c]` | NOT READ (no stop) |
| sent offset `[manager+0x90]` | NOT READ (no stop) |
| queue count `[manager+0x2c]` (fixed controller) | NOT READ (no stop) |
| first-bytes vs frame-complete delta at the tap | NOT MEASURED (no frames relayed) |

Verdict: **boot failure (preflight, exit 14), 0 substantive
attempts; stopped per instruction.** The fixed queue read
(manager+0x2c direct, `7313a6a1`) and the first-bytes tap
stamp (`d4c2e6c9`) remain live-proof pending. Exact next
step: in a fresh worktree run `scripts/worktree-setup.sh`
(claim a slot; verify `install-root/O2Jam` readable) before
the boot, then rerun the recipe above under a new boot
budget. No epoch adjustment.

## Boot-failure ledger (count-boot follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Driver / setup fault (preflight install-root unreadable, exit 14; worktree slot never claimed) | 1 | 0 (no client boot) | count1 phases-boot.log + report.md (hashes above) |
| Controller WPID not found (consequence; exit 3) | 1 | 0 | count1 controller.log (`WPID NOT FOUND`) |

## Script changes in this lane (count-boot follow-up)

- `scripts/wine-room-host.py`: `FirstBytesSplitter` keeps the
  unix-ms of the recv that delivered each frame's first byte;
  `relay_wire` stamps it through `WireLog.frame`, which adds
  `first_bytes_unix_ms=` / `frame_complete_unix_ms=` /
  `trickle_ms=` before the trailing `unix_ms=` (prefix,
  parsing, and forwarding bytes unchanged).
- `scripts/tests/test_wine_room_host_wirelog.py`: 2 new guards
  (stamp fields on the line; whole/trickled/multi-frame splitter
  accounting, deterministic). `test_join_stimulus.py`: relay
  test double accepts the new stamp argument. Hermetic suites
  run before the boot: wirelog stamp 3 PASS, join_stimulus 39
  PASS, wire_frames 6 PASS, rig_stopped_cycles 12 PASS,
  wine_scene_wire_mash 24 PASS. No Rust files changed.
- No controller change this lane: `--mode queue` already reads
  manager+0x2c directly after `7313a6a1`.

Scratch-only (not committed): the `count1` pack and
`controller.log` under `~/scratch/count-boot-8eac86/`; the
recipe above reproduces the run from the kit scripts. No
copyrighted bytes are committed.

## Follow-up 2026-12-12 (count retry) — count 8 at the stop; first 4014 trickle 0 ms

Base main `11f44391` (the count-boot preflight failure above
merged). Slot claimed first this time
(`scripts/worktree-setup.sh --slot auto` → slot1;
`install-root/O2Jam` verified readable), then the same
`count1` recipe under a new boot budget. One boot spent
(`count1` in this lane's scratch dir); it reached the first
4014, so 1 substantive attempt, and the lane stopped there.
Pins: exe `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (unchanged;
`rig-setup.sh probe` all PASS before the boot), Wine 11.23,
staged DI DLL sha256
`3d8c87485669f4653510f03d869ff1db32c0e6285193af7f5fe1e79886ef9643`.
Packs in `~/scratch/count-retry-5a1a5a/` (git-ignored; no
copyrighted bytes committed). No new REA evidence this lane:
the queue statics are the prior lanes' (flush `FUN_00554fa0`
assembly evidence `ev_c50ae71eca72ef0fa4d8122cd225cb7b2d305a0f0b45d35e293640e5f4da271a`,
ring push `FUN_005538a0` batch evidence
`ev_4162a3a85f738814424247df7eb77624e11af91c8709f0f77b5e645a02255e41`);
the live-proof items were the fixed manager+0x2c read
(`7313a6a1`) and the first-bytes tap stamp (`d4c2e6c9`).

Boot (count1 recipe, fixed controller, new scratch dir):

```sh
bash scripts/worktree-setup.sh --slot auto
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode queue --out-dir ~/scratch/count-retry-5a1a5a/count1 --drive-log ~/scratch/count-retry-5a1a5a/count1/drive.log --marker-timeout 360 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/count-retry-5a1a5a/count1 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 30 --playing-wire-mash-hold-ms 150 --playing-wire-mash-di --di-interposer --di-interposer-log
```

Pack `count1`: status FAILED on the 147 Loading badge label
only (`badge=0.000`; manifest/audio/cite PASS, as in
`queue1`). Manifest file sha256 `be2b441f…`, provenance
`d50f1b59…`, citation `2005b323…`, audio manifest
`7f557123…`, drive `af21fc5f…`, wire `95ad8194…`,
phases-boot `f8e16653…`, report `7c7e8634…`, status
`03cbb6c5…` (FAILED), argv `1e25b9ea…`, stopped-reads queue
`eb91b6c7…`, controller log `9fdcd5ba…` (scratch root).
Drive reached waiting; the first-4014 receipt line is
drive.log `wire mash first 4014` (`receipt_unix_ms=1797066818612`).

Words read at the stop (manager = `[0x76835c] + 8
= 0x383bf88 + 8 = 0x383bf90`, wpid 304):

| Word | Address | Value |
|---|---|---|
| session `[0x76835c]` | `0x76835c` | `0x383bf88` |
| manager vtable `*(session+8)` (validator) | `0x383bf90` | `0x64cf8c` PASS |
| socket object `[manager+0xc]` (validator) | `0x383bf9c` | `0x3840098` == session+0x4110 PASS |
| **remaining** `[manager+0x8c]` | `0x383c01c` | **0** |
| **sent offset** `[manager+0x90]` | `0x383c020` | **20** (pair `[0, 20, 0, 356]`) |
| queue word 0 `[manager+0x1c]` | `0x383bfac` | `0x64ceb0` (embedded; not a pointer) |
| **queue count** `[manager+0x2c]` (fixed read) | `0x383bfbc` | **8** (words `[8, 0, 0, 6605588]`) |

Controller verdict: `QUEUE-QUEUED remaining=0 sent=20
count=8`. The embedded manager+0x2c read (`7313a6a1`) is
live-proven this boot; `queue1`'s count OPEN is answered
for this sample: the queue held **8** messages at the stop
while no remainder was in flight (remaining 0, sent 20 —
the last dequeued message had sent in full, as in `queue1`).

Timing witnesses (same boot): first wire 4014
`unix_ms=1797066818606` len 16 with
`first_bytes_unix_ms=1797066818606`,
`frame_complete_unix_ms=1797066818606`, **`trickle_ms=0`**
(wire/room-stage.log:68); drive receipt
`receipt_unix_ms=1797066818612` (receipt − relay = 6 ms);
controller marker seen 2.2 ms after the drive receipt
line's mono stamp. Boot-wide tap accounting: 114 frames
`trickle_ms=0`, 3 frames `trickle_ms=1`, none larger.
Clock anchor in the same stop: `CLOCK-STARTER` chain MATCH
`start834=95669198` lead 1; DLL first-stamp line
`stamp_ms=95671677 target_ms=1797066820612` gives offset
`1796971148935`, starter-implied unix `1797066818133`.
**Relay − starter = 473 ms** (receipt − starter 479 ms;
`queue1` was 378 ms, `relay1` 474 ms) — the gap class
reproduces.

Verdict:

- **Fixed queue read: live-proven.** Count 8 at
  manager+0x2c with both validators PASS; the
  `QUEUE-QUEUED` verdict here rests on the pinned embedded
  word, not on the retracted `queue1` deref.
- **No remainder in flight at the stop** (remaining 0,
  sent 20), same sample shape as `queue1`; the queue was
  not empty (count 8).
- **First 4014 did not trickle at the tap:**
  first-bytes == frame-complete (delta 0 ms), so at relay
  recv granularity the frame arrived whole and late in
  this boot rather than as a partial cleared by FD_WRITE.
  A sub-millisecond or pre-relay transient is not excluded
  by the 1 ms tap stamp; the priced legs stay as recorded
  in the statics. Sample of one boot; no epoch adjustment
  (no new constant; `DI_FEED_LEAD_IN_MS` stays 2000).
- Pack FAILED is the 147 Loading badge label only
  (`badge=0.000`), as in `queue1`; it does not touch the
  stopped-state or tap witnesses.

## Boot-failure ledger (count-retry follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Loading gate pixel miss (147) | 1 | 0 (label only) | count1 drive.log (`badge=0.000`, stage loading FAILED) |

## Script changes in this lane (count-retry follow-up)

- None. Boot only, against main `11f44391` scripts
  (tap stamp `d4c2e6c9`, embedded-count fix `7313a6a1`).
  Seam guards re-run before the boot: wirelog +
  rig_stopped_cycles 15 PASS (unittest). No Rust files
  changed.

Scratch-only (not committed): the `count1` pack, `controller.log`
and `rig-run.log` under `~/scratch/count-retry-5a1a5a/`; the
recipe above reproduces the run from the kit scripts. No
copyrighted bytes are committed.

## Follow-up 2026-12-12 (consumer arms) — all arms on at first 4014; forward gate not the off arm

Base main `5f3d2926` (count-retry merged on `f8a57d88`); lane
commit `ca7f0dc1` (arms controller mode). One substantive
boot spent (`arms2`); one pre-tick boot before it (`arms1`,
join miss, 0 substantive attempts). Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (unchanged;
`rig-setup.sh probe` all PASS before the boots), Wine 11.23,
staged DI DLL sha256 prefix `2b383bd72544` (manifest param
`di_interposer=2b383bd72544`). Packs in
`~/scratch/consumer-arms-64e528/` (git-ignored; no copyrighted
bytes committed). Slot claimed first
(`scripts/worktree-setup.sh --slot auto` -> slot1).

Statics re-pinned this lane (REA, Ghidra 12.2, same exe hash;
own words): consumer `FUN_004e15f0` (file `0xe15f0`,
pseudocode evidence `ev_353ad3a2778c8a74f9fe9f1fca0ec3742e196a34cd2a9e2fe75ab1211f4ce8eb`)
forwards a press (kind 1) at two call sites to
`FUN_005714b0` (file `0x1714b0`): the first when byte
`0x7789e6 == 0` and byte `0x77cd33` is 5 or 6, the second when
byte `0x7789e6 == 1`, byte `0x77ee86 != 3`, and `0x77cd33` is
5 or 6; a release (kind 2) forwards unconditionally (assembly
evidence `ev_c535494395a2d4e76a7ec875fbbcbd0430780d0574933d6c94cb8fb20043ea49`
for the three forward call sites, each loading ECX =
`[state+0x620]`). The forward adds `0x134` to ECX before the
relay (`ev_c529b3bbbcfd32ae9bdf3507457d703666bea8282ae1b85a76efbdaa43013f0e`),
so the ring producer `FUN_00579b80` (file `0x179b80`,
`ev_b43f131375b29c30db62de0925355e16922a35e3f2ea5b5814860bd2d12f5f1b`)
works on G = `[state+0x620]+0x134`: slots at G+0 (8 bytes),
head G+0x400, tail G+0x404, edge flags u16 at
G+0x408 + lane*2 (init 1). The input manager ctor
(`ev_a2accda93750a75a9440dae66c6deecc4eac174569172e388d1a87fdde964992`)
stores its this at global `0x768124`; the device object is
`[manager+0x58]` and the init (`FUN_00545dd0`,
`ev_e89d29b084f68e88c9382c314c5d2d31eeb7431ffea2abde6dda276492f5034b`)
sets its mode word at +0x30 to 6 through `FUN_00542770`
(`ev_1b73131fe79203d5f243b15491ce4be5028ff62d027aa83e81db7b6306ee2b71`).
Thread/starter/setup evidence as pinned in
`docs/di-interposer.md`: `ev_3b04ec0e3562b73def34a6b9f0cb66287a7875d4018b68dfe213e7a9ff2b75f5`,
`ev_27789ee8550b68c8993ffe1f697acb6935bc457b6f57021613e67845ccea7c2c`,
`ev_107405edd97dc7e56417401645e447d7846ca2eb15aa25466cf8efc9dac0dfc7`.
Live-proof items were the gate-byte reads through their
aligned dwords and the ring/device words below.

Boots (count-retry shape; `rig-stopped-cycles.py --mode arms`
concurrent, fast 20 ms marker poll, tasklist wpid attach,
never the unix pid; one attach at the first-4014 marker, all
reads in that one stop):

```sh
bash scripts/worktree-setup.sh --slot auto
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode arms --out-dir ~/scratch/consumer-arms-64e528/arms2 --drive-log ~/scratch/consumer-arms-64e528/arms2/drive.log --marker-timeout 360 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/consumer-arms-64e528/arms2 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 30 --playing-wire-mash-hold-ms 150 --playing-wire-mash-di --di-interposer --di-interposer-log
```

`arms1` (pre-tick, 0 substantive): drive reached channel,
three enter attempts got no `03EC`, stage room FAILED
(`drive.log`). No 4014, no stop, no stopped-reads file.
Manifest file sha256 `45086e6c…`, drive `fba704f0…`, report
`5cadffb4…`, controller log `46f9108b…` (scratch root).

`arms2` (substantive): status FAILED on the 147 Loading
badge label only (`badge=0.001`); manifest/audio/cite PASS.
Manifest file sha256 `d18f5353…`, provenance `6c27a173…`,
citation `ef4e3eb9…`, audio manifest `4ed3d17a…` (pack
`params` carry `wire_first4014_receipt_unix_ms=1797067793450`),
drive `e3fda990…`, wire `473ca8ef…`, load log `e5852e27…`,
stopped-reads arms `b25b9642…`, controller log `90befb58…`
(scratch root); seed 1448326241. Drive reached waiting,
wrote 300 rotation feed entries at the first-4014 cue
(`lead_in_ms=2000`); wpid 304.

Words read at the stop (one frozen stop; P = `[0x762b44]`
`0x18fad20`, S = `[P+0xf6c]` `0x65d5068`, O = `[S+0x620]`
`0x6303900`, G = O+0x134 = `0x6303a34`):

| Word | Address | Value |
|---|---|---|
| consumer mode dword (byte `0x77cd33` = top byte) | `0x77cd30` | `0x05010200` -> **mode byte 5** |
| arm dword (byte `0x7789e6` = byte 2) | `0x7789e4` | `0x02000300` -> **arm_e6 0** (bytes e4..e7 = 0,3,0,2) |
| mode-arm dword (byte `0x77ee86` = byte 2) | `0x77ee84` | `0x00030000` -> **arm_ee86 3** (bytes 84..87 = 0,0,3,0) |
| clock chain on G | G+0x820 cluster / G+0xa14 | backptr == O MATCH, sink `0x56e170`, play 2, `start834=96644030`, lead 1 (STARTER, pre-latch) |
| ring head `[G+0x400]` | `0x6303a34+0x400` | **0** |
| ring tail `[G+0x404]` | `0x6303a34+0x404` | **0** (empty: head == tail) |
| ring edge flags u16[lane] at G+0x408+lane*2 | `0x6303a34+0x408` | **[1, 1, 1, 1, 1, 1, 1]** (all init 1) |
| ring slots G+0 (first two, stale while empty) | `0x6303a34` | words `[699345327 x4]` = `0x29a7a7a7` filler pattern |
| consumer queue count `[[S+0x34]+0xc]` | `0x65d509c` -> `0x61a5740` | **0** (next word 100 = capacity) |
| input manager `[0x768124]` | `0x768124` | `0x18f1720`; vtable `0x64cd40` PASS |
| input device D `[manager+0x58]` | `0x18f1778` | `0x18f8650` |
| **input mode word [D+0x30]** | `0x18f8680` | **6** |
| input flags [D+0x7c] / map [D+0x84] | `0x18f86cc` | `0x8300` / `0x67ebb0` (mapped-buffered branch values) |
| scancode table [D+0x344] (raw, not gated) | `0x18f8994` | bytes [0, 42, 0, 54, 28, 0, 0, 0], words `[905980416, 28, ...]` |

Controller verdict: `ARMS-ON press_forwardable=True
input_mode6=True edges_init1=True mode_byte=5 arm_e6=0
arm_ee86=3 dev_mode=6 lanes=[1,1,1,1,1,1,1] head=0 tail=0`,
with both validator sets PASS (clock chain MATCH, manager
vtable `0x64cd40`).

Reading the gate: the press arm is open through the FIRST
consumer arm (mode byte 5, which is inside the accepted
{5,6} set, and arm_e6 == 0). The second arm would be closed
in this boot (arm_e6 is not 1 and arm_ee86 == 3), but it is
not needed: with arm_e6 == 0 the first arm forwards. The
input device mode word is 6 as pinned, flags are the Playing
`0x8300` set, and every ring edge flag sits at its init
value 1 with the ring empty and the consumer queue drained
at the stop (the feed epoch is still in the future at this
pre-latch stop, so no tap has been enqueued yet).

Verdict: **all arms on — the forward gate itself is not the
off arm in this boot.** Per the lane rule the lane stops
here: no timing change, no second substantive boot. The
Bonus-zero cause therefore sits outside this gate (the
judge/registration side, still OPEN from the prior records);
the candidate next read for a future lane is a post-epoch
stop (ring head/tail movement and queue count after the
feed drains), which this lane did not run. Corroboration
only (rotation pack, not a chart leg): feed loaded
count=300, first-stamp line present, 274 drain lines in
load.log, 24 wire 4014 ticks with Bonus zero at every tick
(life family as in prior packs). Pack FAILED is the 147
Loading badge label only (`badge=0.001`).

## Boot-failure ledger (consumer-arms follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Join miss, no 03EC (pre-Waiting) | 1 | 0 substantive (`arms1`; `arms2` reached the tick) | arms1 drive.log (`enter attempt 3 got no 03EC`, stage room FAILED) + hashes above |
| Loading gate pixel miss (147) | 1 | 0 (label only) | arms2 drive.log (`badge=0.001`, stage loading FAILED) |

## Script changes in this lane (consumer-arms follow-up)

- `scripts/rig-stopped-cycles.py`: new `--mode arms` (one
  attach at the first-4014 marker, 20 ms poll; gate bytes
  through aligned dwords, clock-chain validators, ring
  head/tail + u16 edge lanes on G, consumer queue count,
  input manager/device chain with [D+0x30] mode word;
  ARMS-ON/OFF/INVALID verdicts).
- `scripts/tests/test_rig_stopped_cycles.py`: 4 new guards
  (arms-on at init, off by mode byte / arm pair (1,3) vs
  (1,0), off by input mode / edge lane, invalid on zero
  manager / bad vtable). Suite: 16 PASS. No Rust files
  changed. No timing change (`DI_FEED_LEAD_IN_MS` stays
  2000, stamp form unchanged).

Scratch-only (not committed): the `arms1`/`arms2` packs and
controller logs under `~/scratch/consumer-arms-64e528/`; the
recipe above reproduces the substantive run from the kit
scripts. No copyrighted bytes are committed.

## Follow-up 2026-12-12 (starter epoch) — starter path live and exact; Bonus still zero, registration OPEN

Base main `98656dce`; lane commit `02d8912b` (manifest
`build` field carries the full hash). One substantive boot
spent (`starter1`); max 1 rig attempt held and spent, no
retry. Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (`rig-setup.sh probe`
all PASS before the boot), Wine 11.23, staged DI DLL sha256
prefix `8ac476c15388` (manifest param `di_interposer=8ac476c15388`),
chart schedule sha256 `e04a366b…` (the notehead1 schedule
file, reused unchanged; chart `.ojn` sha256 `9b8887c5…` per
the note-head record). Slot claimed first
(`scripts/worktree-setup.sh --slot auto` -> slot1). No new
REA pull this lane: the CLOCK chain, starter stamp and latch
are the pinned batches in `docs/di-interposer.md` (starter
`ev_83126e9c810052ac2b024a9726c964d0bc1985e1b80a33166a59ecaf5a2d8a79`,
dispatcher re-latch `ev_3bd8fe26c05d1511d5cce9e11d706621db9e0bb273f98a5e0c9ba8e43c4ae12c`,
handoff/starter clock-compare batches
`ev_58b8c3495b7838025da445228f1535bbfe5d28f7cc83c37a16373f1d139afdcd`,
`ev_afc960e0661ce286cbbcfd00ba716eb30cbbce5b4da1d75d4672d809623b1a38`,
`ev_4bacae57497f232e1e4dbdd93c861a2c6a571e3e94c112513ce333c91646c1e8`);
the live validators this boot are below.

Change (commit `02d8912b`): at the first-4014 cue the DI
spawner parses the same-boot DLL clock offset from the load
log, attaches via winedbg (Wine pid from `wine tasklist` in
the injector env, 5 ms prompt poll), reads the CLOCK chain
(validators back-pointer == O, sink `0x56e170`, play 2,
lead != 0 pre-latch), and writes the feed at
`starter_stamp + offset + 2000`; cue + 2000 is the fallback
only when that read fails, and the wrote line logs
`epoch_source=`. One deviation from the literal first-stamp
plan, forced by causality: the first-stamp line exists only
after the first entry enqueues, by when the epoch must
already be written, so the DLL also logs a boot-time anchor
pair at `DirectInputCreateA` (`feed clock anchor stamp_ms=
… now_ms=…`, back-to-back reads). The parser prefers the
exact first-stamp form (`target_ms - stamp_ms`); this boot
both forms agree exactly (below). Seam guards:
`test_di_feed_epoch_makes_the_starter_arithmetic` +
`test_di_feed_spawner_takes_the_starter_epoch` (clock1
numbers); mutation of the lead-in term (`+ DI_FEED_LEAD_IN_MS`
-> `- …` in the starter branch) fails both guards
(`1797059128245 != 1797059124245`), restored green, file
suite 26 PASS. No rig was needed for the guard.

Boot (notehead1 shape — surv pack, note-head schedule,
BP controller concurrent at marker+16/+20 s):

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode bp --out-dir ~/scratch/starter-epoch-65a8a7/starter1 --drive-log ~/scratch/starter-epoch-65a8a7/starter1/drive.log --offsets 16,20 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/starter-epoch-65a8a7/starter1 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 60 --playing-wire-mash-hold-ms 80 --playing-wire-mash-di --playing-wire-mash-di-chart $HOME/scratch/notehead-feed-44e2ed/o2ma147-l2-0-27000.txt --di-interposer --di-interposer-log
```

Pack `~/scratch/starter-epoch-65a8a7/starter1`: status
FAILED on the 147 Loading badge label only (`warm=0.164
badge=0.001`); manifest/audio/cite PASS. Manifest file
sha256 `e3fa98df…`, provenance `41b7d943…`, citation
`34429277…`, drive `e4515f7d…`, wire `5ede017d…`, load log
`22455bbc…`, feed `9aa96a79…`, stopped-reads bp cycles
`9ef441ef…`/`4a631dd2…`, controller log `4b838627…`, pack
log `728395ed…` (scratch root); seed 902528077. Drive
reached waiting, wrote 94 chart feed entries at the
first-4014 cue on the starter path.

Mechanism witnesses (same boot): anchor line
`[1797068649032] feed clock anchor stamp_ms=97500096
now_ms=1797068649032` (offset 1796971148936); drive
`wire mash first 4014 … receipt_unix_ms=1797068697387` then
`inject di-feed wrote … epoch_ms=1797068698904
epoch_source=starter starter_stamp_ms=97547968
clock_offset_ms=1796971148936
starter_implied_unix_ms=1797068696904 lead_in_ms=2000
entries=94` — receipt − starter = 483 ms (the known
403-488 ms class), so the epoch sits 483 ms ahead of where
the cue fallback would put it. Feed loaded at unix
1797068697841 (454 ms after receipt: attach + write + DLL
poll all inside the starter-to-latch window, planned latch
at receipt + 1517 ms, so the freeze did not shift the
latch). First-stamp cross-check: `[1797068706105] feed first
stamp_ms=97557168 target_ms=1797068706104
now_ms=1797068706104` — target − stamp = 1796971148936,
exactly the anchor offset; first stamp − planned latch
(97547968 + 2000) = 7200 ms exactly, the first chart onset.
Offline feed decode: targets are epoch + chart onsets
exactly (7200, 7200, 7280, …).

Witnesses, in order:

- Feed loaded: PASS. `[1797068697841] feed loaded count=94
  origin_ms=1797068706104` (= epoch + 7200, the first onset).
- Drained>0: PASS. 50 `Device.GetDeviceData drained=`
  lines, first `drained=2 poll=3` at origin + 1 ms.
- Life deviation with nonzero Bonus: FAIL (first failure).
  Life over the 25 wire 4014 ticks is `1000`×10, 880, 880,
  820, 760, 700, 640, 640, 520, 430, 370, 310, 190, 130, 10,
  0 — the unattended family (tick-11 value varies by sample
  phase across packs) — and every word past life/tick is
  zero at every tick (Bonus zero); no 4016 on the wire.
  First-failure log line (tick 11, first life drop):
  `17:45:07 C2S opcode=4014 (0FAE) len=16
  hex=000070030b0000000000000000000000`.
- Slot-13 energy: not evaluated. The brief gates it behind
  witness 3, and no strike registered.
- BP reads (same run, concurrent; corroboration only, the
  gate already failed at witness 3): cycles at marker+16 s
  and +20 s both `BP-ZERO` (`0x77ee6c`/`0x791c7c` = 0);
  cluster word `0x77ee50` = 640 then 310 (the life-tracking
  word, as in prior packs).

Verdict: the starter-anchored epoch mechanism is PINNED
live — exact same-boot offset by both clock-pair forms,
attach inside the latch window, first tap stamped at
exactly its chart onset against the planned latch — yet
judge registration stays OPEN: with the epoch exact, Bonus
still zero at every tick and BP zero, so the epoch is no
longer the (sole) explanation; the cause sits on the
judge/registration side (consistent with the consumer-arms
record: the forward gate is on). Remaining epoch-scale
unknown: the actual latch lands on the first frame at or
after starter + 2000 (frame quantization, at most one
frame against the planned latch). Next step, exact: a
post-epoch stopped-state read around the first heads
(chart 7200/8100 ms: ring head/tail movement, consumer
queue count, judge-side words) in one boot with this epoch,
per the candidate next read named in the consumer-arms
record. The 1 rig attempt is spent; no retry in this lane.

## Boot-failure ledger (starter-epoch follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Drained records do not register strikes (epoch now starter-exact) | 1 | 1 substantive (`starter1`; feed loaded + drained on the starter epoch, Bonus zero, BP zero) | drive.log (`epoch_source=starter`, `starter_stamp_ms=97547968`) + load.log (anchor/first-stamp offset 1796971148936 both forms, 50 drain lines) + wire room-stage.log (25 ticks, Bonus zero) |
| Loading gate pixel miss (147) | 1 | 0 (label only) | starter1 drive.log (`badge=0.001`, stage loading FAILED) |

## Script changes in this lane (starter-epoch follow-up)

- `scripts/wine-scene.py`: starter-anchored feed epoch
  (`parse_di_clock_offset_ms`, `di_feed_epoch_ms`, fast
  `_StarterAttach` winedbg read with CLOCK validators,
  `epoch_source=` logging; cue + 2000 fallback only on
  read failure).
- `tools/di-interposer/dinput-interposer.c`: boot-time
  `feed clock anchor` pair at `DirectInputCreateA` (the
  pre-feed form of the first-stamp clock witness; stamp
  form and feed load unchanged). Runner rebuilds the DLL
  (sha `8ac476c15388` this boot).
- `scripts/tests/test_wine_scene_wire_mash.py`: 2 new
  guards (pure arithmetic on clock1 numbers + spawner
  starter/fallback paths). Suite: 26 PASS. Mutation of
  the starter-branch lead-in term goes red on both new
  guards, restored green. No Rust files changed.

Scratch-only (not committed): the `starter1` pack, BP
controller log and pack log under
`~/scratch/starter-epoch-65a8a7/`; the recipe above
reproduces the run from the kit scripts. No copyrighted
bytes are committed.

## Follow-up 2026-12-12 (judge-side read) — events never reach the ring; judge never sees them

Base main `4d6afb38`; lane commits below (judge controller
mode). One substantive boot spent (`judge2`); one pre-tick
boot before it (`judge1`, join miss, 0 substantive
attempts, same mode as arms1). Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (`rig-setup.sh probe`
all PASS before the boots), Wine 11.23, staged DI DLL sha256
prefix `43522f35ef26` (manifest param
`di_interposer=43522f35ef26`), chart schedule sha256
`e04a366b…` (reused unchanged), slot claimed first
(`scripts/worktree-setup.sh --slot auto` -> slot1). Packs in
`~/scratch/judge-side-read-59e8c8/` (git-ignored; no
copyrighted bytes committed).

Statics re-pinned this lane (REA, Ghidra 12.2, same exe hash;
own words): the judge at file `0x176540` (`FUN_00576540`,
batch evidence
`ev_4e6e822b011c6ca8520182129f4c539cec749c387bd96f4c5f5ab70af73a1b61`)
pops ring events and discards (pops, loops) any whose time
word is below `+0x834`; survivors warp `(time - +0x834)` and
tier against the candidate record with bounds 7/0x13/0x1a
ms. Releases (pressed word 1) take a fast arm keyed on the
armed-record pointer array at `+0x864 + lane*4` (a null armed
pointer drops the release silently); presses take the walk
arm over the per-lane record lists. The mode-0 entry
`FUN_00575c20` (file `0x175c20`, same batch) calls this judge
only when the word at `+0xa18` is 0, else a sibling judge
(`FUN_00577090`). Ring producer `FUN_00579b80` (file
`0x179b80`) writes {lane, pressed, time} at the tail index
`+0x404` and refuses lane >= 7, a pressed word outside
{0,1}, an edge-flag mismatch (down from flag 0, up from
flag 1), or a full ring; pop `FUN_00579c90` (file `0x179c90`)
reads at head `+0x400`. Batch evidence for those two:
`ev_2165bc2843c09675fca1abec6af9c3e89e62bb8a38ce799676f41fc381238a70`.
Key loader `FUN_00543290` (file `0x143290`, batch evidence
`ev_8382553b61162cdf308aaeb2097fae99fb87bc0e8169a964321b4513fa6d1630`)
zeroes the 0x25-byte table at device `+0x344`, fills slots
1-7 from `Option.ini` KEY_1..KEY_7 (defaults DIK
`1f 20 21 39 24 25 26`), then rebuilds the global 128-byte
map at `0x67ebb0`: a DIK in slots 1-7 maps to its slot
index, everything else maps to 0. The input thread's
mapped branch drops a record whose mapped index is 0 (prior
trace, `docs/di-interposer.md`).

Boot (`judge2`; starter1 shape with the judge controller
concurrent in place of the BP cycles; one attach, aimed at
chart 8300 ms from the wrote-line epoch):

```sh
bash scripts/worktree-setup.sh --slot auto
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode judge --out-dir ~/scratch/judge-side-read-59e8c8/judge2 --drive-log ~/scratch/judge-side-read-59e8c8/judge2/drive.log --marker-timeout 360 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/judge-side-read-59e8c8/judge2 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 60 --playing-wire-mash-hold-ms 80 --playing-wire-mash-di --playing-wire-mash-di-chart $HOME/scratch/notehead-feed-44e2ed/o2ma147-l2-0-27000.txt --di-interposer --di-interposer-log
```

`judge1` (pre-tick, 0 substantive): drive reached channel,
three enter attempts got no `03EC`, stage room FAILED. No
4014, no stop. Manifest file sha256 `e0e2af35…`, drive
`4ababe1f…`, report `f08e8372…`.

`judge2` (substantive): status FAILED on the 147 Loading
badge label only; manifest/audio/cite PASS. Manifest file
sha256 `55373583…`, provenance `81e09a64…`, drive
`8eb5b9a7…`, wire `2d1b4d7b…`, load log `ee107f1b…`,
stopped-reads judge `a287b2ae…`, stopped-reads.log
`8fa1bcc0…`, controller log `c4eda71f…` (scratch root),
feed `74f59f2c…`; seed 410617063. Drive reached waiting,
wrote 94 chart feed entries at the first-4014 cue on the
starter path (`epoch_ms=1797069912052`,
`starter_stamp_ms=98761116`,
`clock_offset_ms=1796971148936`).

Words read at the stop (one frozen stop initiated at unix
1797069920352 = epoch + 8300 ms, after the 7200/7280 and
8100/8180 drains below; P = `[0x762b44]` `0x18fad40`,
S = `[P+0xf6c]` `0x65d56d0`, O = `[S+0x620]` `0x63e4c68`,
G = O+0x134 = `0x63e4d9c`):

| Word | Value |
|---|---|
| latched song-start `[G+0x834]` | **98763116** (= starter 98761116 + 2000 exactly; planned latch, frame quantization 0 this boot) |
| play `[G+0x828]` / lead `[G+0x840]` | 2 / **0** (latched) |
| judge selector `[G+0xa18]` | **0** (mode-0 judge `FUN_00576540` is the selected arm) |
| gate bytes mode33 / arm_e6 / arm_ee86 | 5 / 0 / 3 (press arm open, as at first 4014) |
| ring head `[G+0x400]` / tail `[G+0x404]` | **0 / 0** |
| ring edge flags u16[lane] at G+0x408 | **[1,1,1,1,1,1,1]** (all init) |
| ring slots G+0 (all 128 read) | filler `0x29af29af` words; **0 plausible events** |
| armed pointers `[G+0x864..]` | all 0 |
| consumer queue count `[[S+0x34]+0xc]` | **0** (next word 100 = capacity) |
| send queue count `[manager+0x2c]` / remaining / sent | 8 / 0 / 20 (manager = `[0x76835c]`+8, validators as queue lanes) |
| input device mode `[D+0x30]` / flags `[D+0x7c]` / map `[D+0x84]` | 6 / `0x8300` / `0x67ebb0` |

Delivery witnesses before the stop (same boot, load log):
first stamp `stamp_ms=98770316` = latched `+0x834` + 7200
exactly; drains at epoch+7201 (`drained=2`), +7282
(`drained=2`), +8101 (`drained=2`), +8182 (`drained=2`) —
all 8 records (7200/8100 lane 0+2 presses, 7280/8180
releases) left the DLL through `GetDeviceData` before the
freeze initiation. Wire ticks through the stop: life
1000 with Bonus zero (tick 11, life 880, lands after the
freeze resume jump).

Verdict: **JUDGE-RING-NEVER — the stamped events do not
reach the ring at all, so the judge at file `0x176540`
neither discards them below `+0x834` nor tiers them; it
never pops a single event.** Slot 0 still holds filler,
head/tail never moved from init, every edge flag is at
init, and the consumer queue is empty ~118 ms after the
epoch+8182 drain: the drop sits between the DLL drain and
the ring producer, in the input thread's mapped branch
(map index 0 or edge-state), the thread-to-consumer queue
post, or the consumer's pop/forward — all three leave the
same stopped words after the fact. One candidate is
statically named and unchecked live: the arms2 boot read
only the first 8 bytes of the device table at `+0x344` as
`[0, 42, 0, 54, 28, 0, 0, 0]`, which does not match the
loader defaults `[0, 0x1f, 0x20, 0x21, 0x39, 0x24, 0x25,
0x26…]`; if this host's map at `0x67ebb0` holds 0 for the
lane DIKs, the thread drops every record at the mapped
index. That is a hypothesis, not a reading: the map and
table words were not read in this boot.

Next step, exact (one boot, first-4014 stop, no timing
pressure): read the full 0x25-byte device table at
`[D+0x344]` (D = `[[0x768124]+0x58]`), the map bytes at
`0x67ebb0 + DIK` for DIK `1f 20 21 39 24 25 26`, and the
thread edge-state words at `D+0x188 + idx*4` for idx 1-7.
Map byte 0 for a lane DIK proves the thread-stage drop and
points at the key loader / `Option.ini` resolution on this
host (the loader statics above); nonzero map bytes with
the ring still never written move the suspect to the
consumer pop/forward, whose queue-node words then become
the read. No epoch or stamp change is indicated: this
boot's stamp landed on the latched song start + 7200
exactly, and the latch word equalled the planned latch.

## Boot-failure ledger (judge-side follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Join miss, no 03EC (pre-Waiting) | 1 | 0 substantive (`judge1`; `judge2` reached the tick) | judge1 drive.log (`enter attempt 3 got no 03EC`, stage room FAILED) + hashes above |
| Loading gate pixel miss (147) | 1 | 0 (label only) | judge2 drive.log (stage playing FAILED on the badge label; wire/stopped witnesses unaffected) |

## Script changes in this lane (judge-side follow-up)

- `scripts/rig-stopped-cycles.py`: new `--mode judge`
  (epoch-anchored attach at chart offsets from the
  di-feed wrote line; gate bytes, clock validators,
  `+0x834`/play/lead cluster, judge selector at `+0xa18`,
  armed pointers at `+0x864`, ring head/tail/edges, all
  128 slots decoded against `+0x834`, consumer queue
  count, send-queue count at manager+0x2c with
  remaining/sent, input device mode/flags; verdicts
  JUDGE-RING-NEVER/QUEUED/CONSUMED/INVALID).
- `scripts/tests/test_rig_stopped_cycles.py`: 3 new guards
  (consumed with the eight 7200/8100 events, queued +
  never-written, invalid sink + wrote-line epoch parse).
  Suite: 19 PASS. No Rust files changed. No feed, epoch,
  or stamp change (`DI_FEED_LEAD_IN_MS` stays 2000).

Scratch-only (not committed): the `judge1`/`judge2` packs
and controller logs under
`~/scratch/judge-side-read-59e8c8/`; the recipe above
reproduces the substantive run from the kit scripts. No
copyrighted bytes are committed.

## Follow-up 2026-12-12 (map-table read) — MAP-DROP-THREAD proven; live slots 1-7 are not the loader defaults

Base main `d2bc72b7`; lane commits below (map controller mode).
One substantive boot spent (`map4`); three pre-tick boots
before it (`map1`/`map2` stale crash box, `map3` join miss;
0 substantive attempts each, see the ledger). Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (`rig-setup.sh probe`
all PASS before the boots), Wine 11.23, staged DI DLL sha256
prefix `54d85d5b9e8a` (manifest param
`di_interposer=54d85d5b9e8a`), slot claimed first
(`scripts/worktree-setup.sh --slot auto` -> slot1). Packs in
`~/scratch/map-table-read-cc3245/` (git-ignored; no
copyrighted bytes committed).

Statics re-pinned this lane (REA, Ghidra 12.2, same exe hash;
own words): key loader `FUN_00543290` (file `0x143290`,
pseudocode evidence
`ev_7126374e88f4d71f3b1f9565c045570e0c22d901526085607fcbee261d3ad7cf`,
prior batch
`ev_8382553b61162cdf308aaeb2097fae99fb87bc0e8169a964321b4513fa6d1630`)
zeroes the 0x25-byte table at device `+0x344`, fills slots
1-7 from `Option.ini` `KEY_1`..`KEY_7` through
`GetPrivateProfileIntA` with defaults DIK
`1f 20 21 39 24 25 26`, writes the fixed tail slots
(`1, 0x1c, 0xcb, 0xcd, 200, 0xd0, 0x3b..0x44, 0x57, 0x58,
0x2a, 0x1d, 0x38, 0x4b, 0x4c, 0x4d`), then rebuilds the
global map at `0x67ebb0` from the table. Input thread
`FUN_00544ca0` (file `0x144ca0`, pseudocode evidence
`ev_52de0b3ef2ea05f0eaa8f9d7e59eeb89728f7941794998af508aca2826967a42`):
the mapped branch drops any record whose map byte at
`[D+0x84] + dwOfs` is 0, and edge-gates survivors on the
dword at `D+0x188 + idx*4` (a press posts only from stored
0, a release only from stored nonzero).

Boot (`map4`; judge2 shape with the map controller
concurrent; one attach at the first-4014 marker, all reads
in that one stop, no timing pressure):

```sh
bash scripts/worktree-setup.sh --slot auto
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode map --out-dir ~/scratch/map-table-read-cc3245/map4 --drive-log ~/scratch/map-table-read-cc3245/map4/drive.log --marker-timeout 360 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/map-table-read-cc3245/map4 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 60 --playing-wire-mash-hold-ms 80 --playing-wire-mash-di --playing-wire-mash-di-chart $HOME/scratch/notehead-feed-44e2ed/o2ma147-l2-0-27000.txt --di-interposer --di-interposer-log
```

Pre-tick boots (0 substantive each):

- `map1`: drive reached no scene (`stage planet FAILED
  reason=scene did not paint`); the probe frame shows the
  stale crash-report box (blue title, light body, OK/Cancel)
  over the teal desktop. Root cause: the 18:05:25 crash
  dump+log from the judge2 boot sat in
  `~/scratch/run-full-di/` and covers the board at every
  later boot; the playing drive path never calls the
  crash-dismiss arm (side-scene path only,
  `dismiss_stale_crash_report`). Both files were moved to
  `~/scratch/map-table-read-cc3245/stale-dump-removed/`
  (moved, not deleted) before `map4`. Manifest file sha256
  `c93083e3…`, drive `eb60e0cb…`.
- `map2`: identical planet paint miss (same stale box).
  Manifest file sha256 `c7285b5a…`, drive `8eb78e2d…`.
- `map3` (after the cleanup): planet and channel labelled,
  then `enter attempt 3 got no 03EC`, stage room FAILED
  (the known join-miss mode). Manifest file sha256
  `b7ed6d7c…`, drive `ddc2aea5…`.

`map4` (substantive): status FAILED on the 147 Loading
badge label only; manifest/audio/cite PASS. Manifest file
sha256 `d4471409…`, provenance `5b83bd04…`, drive
`3ce4725d…`, wire `a792a6f7…`, load log `baa24b2f…`,
stopped-reads map `ada8e14d…`, stopped-reads-map-cycle1
`72c3b567…`, controller log `527c2d39…` (scratch root);
seed in manifest. Drive reached waiting, wrote 94 chart
feed entries at the first-4014 cue (`epoch_source=cue-fallback`
this boot, `starter_stamp_ms=None`; the map stop precedes
the feed epoch, so the epoch path does not affect the
reads below). Pack `params` carry
`wire_first4014_receipt_unix_ms=1797071831104`; wire shows
the ticking 4014 frames from that receipt.

Words read at the stop (one frozen stop at the first-4014
marker; manager `[0x768124]` `0x18f1720`, vtable `0x64cd40`
PASS; D = `[manager+0x58]` `0x18f8658`, mode `[D+0x30]` 6,
flags `[D+0x7c]` `0x8300`, map pointer `[D+0x84]`
`0x67ebb0`):

| Read | Value |
|---|---|
| full table `[D+0x344]`, 0x25 bytes | `[0, 42, 0, 54, 28, 0, 0, 0, 1, 28, 0, 203, 205, 200, 208, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 87, 88, 42, 29, 56, 75, 76, 77, 0, 0, 0, 0]` |
| loader expected (defaults + fixed tail) | slots 1-7 `[31, 32, 33, 57, 36, 37, 38]` (`1f 20 21 39 24 25 26`), tail from slot 8 as live |
| map bytes at `0x67ebb0+DIK`, DIK `1f 20 21 39 24 25 26` | **`[0, 0, 0, 0, 0, 0, 0]`** |
| nonzero map entries, first 64 bytes | `(0,2), (1,8), (28,4), (42,1), (54,3), (59,15), (60,16), (61,17), (62,18), (63,19)` |
| edge-state words `[D+0x188+idx*4]`, idx 1-7 | `[0, 0, 0, 0, 0, 0, 0]` (cleared value; the stop precedes the feed epoch) |

Controller verdict: `MAP-DROP-THREAD lane_map=[0, 0, 0, 0,
0, 0, 0] dropped_diks=['0x1f', '0x20', '0x21', '0x39',
'0x24', '0x25', '0x26'] table_slots1_7=[42, 0, 54, 28, 0,
0, 0] table_defaults_match=False edges1_7=[0, 0, 0, 0, 0,
0, 0] dev_mode=6 dev_flags=0x8300`.

Reading the values: the live table differs from the loader
statics in slots 1-7 only — `[42, 0, 54, 28, 0, 0, 0]`
against the defaults `[31, 32, 33, 57, 36, 37, 38]` — while
slot 0 and every fixed-tail slot from 8 onward match the
loader writes byte for byte, so the loader ran on this
host. The map agrees with the live table (its nonzero
entries are the first-match slot indices of the live
values: `42->1, 0->2, 54->3, 28->4`, plus tail entries
`1->8, 59->15..63->19` in the first 64 bytes); the
mismatches the controller lists for slots 5-7 are the
duplicate-zero artifact (slots 2/5/6/7 all hold 0 and the
first match, slot 2, owns DIK 0). The arms2 partial read
`[0, 42, 0, 54, 28, 0, 0, 0]` is exactly the first eight
bytes of this full table. No `Option.ini` exists in
`~/scratch/run-full-di/` or `~/scratch/run-full/`
(offline check, depth 2), so the slot 1-7 source on this
host is not a staged ini beside the copy exe: either the
process cwd resolves a different `Option.ini`, or a later
writer overwrote slots 1-7 after the loader. That source
is OPEN below; the drop itself is not.

Verdict: **MAP-DROP-THREAD proven — every lane DIK the
feed sends (`1f 20 21 39 24 25 26`) reads map byte 0 at
the stop, so the input thread's mapped branch drops each
record at the map index before the edge gate, the queue
post, and the ring producer.** This settles the judge-side
record's open branch: a zero lane map byte proves the
thread-stage drop, and the drop sits in the key-table
state on this host (slots 1-7), not in the consumer
pop/forward. The edge words are all zero at this pre-epoch
stop, as expected from the cleared state; they neither
cause nor rescue the drop, since the map check precedes
the edge gate in the thread. Corroboration is unchanged:
the ring never written and Bonus zero from the judge-side
record (`ev_8382553b…` loader batch cited there; fresh
loader/thread evidence above).

Next step, exact: find the slot 1-7 source on this host —
(1) statics: other writers to `+0x345..+0x34b` after
`FUN_00543290` (xref the table stores); (2) live: which
`Option.ini` the process opens under the rig-wine launch
(cwd + any ini in the prefix holding `KEY_1..7` values
42/0/54/28/0/0/0). Then fix the table state (stage the
loader-default `Option.ini` beside the copy exe, or the
writer fix the statics name) — a feed-only remap cannot
bind lanes 2, 5, 6, 7 while slots 2/5/6/7 hold 0. Only
then rerun the judge-side stop expecting ring movement.

## Boot-failure ledger (map-table follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Stale crash-report box covers board (pre-paint) | 2 | 0 substantive (`map1`, `map2`) | map1 drive.log (`stage planet FAILED reason=scene did not paint`) + manifest `c93083e3…`; map2 drive.log (same line) + manifest `c7285b5a…`; dump files moved to `stale-dump-removed/` |
| Join miss, no 03EC (pre-Waiting) | 1 | 0 substantive (`map3`; `map4` reached the tick) | map3 drive.log (`enter attempt 3 got no 03EC`, stage room FAILED) + manifest `b7ed6d7c…` |
| Loading gate pixel miss (147) | 1 | 0 (label only) | map4 drive.log (stage playing FAILED on the badge label; stopped-reads witnesses unaffected) + manifest `d4471409…` |

## Script changes in this lane (map-table follow-up)

- `scripts/rig-stopped-cycles.py`: new `--mode map` (one
  attach at the first-4014 marker, 20 ms poll; manager
  vtable / device mode / flags / map-pointer validators,
  full 0x25-byte table at `D+0x344`, lane map bytes at
  `0x67ebb0+DIK` for DIK `1f 20 21 39 24 25 26` plus every
  nonzero entry in the first 64 map bytes, edge-state
  words at `D+0x188` idx 1-7; verdicts
  MAP-DROP-THREAD/MAP-OK/MAP-INVALID).
- `scripts/tests/test_rig_stopped_cycles.py`: 4 new guards
  (loader defaults read MAP-OK, all-zero lane map reads
  MAP-DROP-THREAD, table-override drops the default DIKs
  with map/table agreement, invalid on zero manager / bad
  vtable). Suite: 23 PASS. No Rust files changed. No feed,
  epoch, or stamp change.

Scratch-only (not committed): the `map1`-`map4` packs,
controller logs and the moved stale dump under
`~/scratch/map-table-read-cc3245/`; the recipe above
reproduces the substantive run from the kit scripts. No
copyrighted bytes are committed.

## Follow-up 2026-12-12 (slot 1-7 writer) — the 3-key loader overwrites slots 1-7 at song load

Base main `1cdb99cf`; static lane only (no rig boot, no
Wine, no data slot claimed). Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(5,029,888 B), Ghidra 12.2 via REA. Question from the
map-table record above: which writer replaced slots 1-7
`[31, 32, 33, 57, 36, 37, 38]` with `[42, 0, 54, 28, 0, 0, 0]`
after the loader ran, and which `Option.ini` path does the
process open.

Method (completeness): program-wide instruction searches
for the displacement operand of each table slot (`0x345`
… `0x34b`, plus `0x344`), each covering 622,326 listed
instructions with no truncation, plus string searches and
xrefs for both ini filename literals (`Option.ini` VA
`0x64527c`, file `0x24527c`; `option.ini` VA `0x645234`,
file `0x245234`; strings `ev_79c3d34656192204c7d6969339c36b2be4fec98de41f2981f73fbb9655dfea1a`,
xrefs `ev_7f0938e2cd84ded0594f03c1a93baa7892f84b100c77152729d51e8f74c72b28`
and `ev_061920944b740cdc1e4738d5f68d98176f1e7fd852c2b1a3f66aae591653b5e0`).
The only byte stores to `+0x345..+0x34b` in the whole
listing are in six functions: the loader `FUN_00543290`
(VA `0x543290`, file `0x143290`) and the five writers
below. Other `+0x348` hits are dword accesses on
unrelated objects, not byte stores. Slot-search evidence:
`ev_8611c7065ffad3ba42994a2b4b727530c57a1be113f04543819a2a87dd8573e3`
(0x345), `ev_55d500a286be8c5767406e86e331756c24043382231b5fc47bea67cf06dbd06d`
(0x346), `ev_1d7360071327cfe9dbd87ac6f92c2c7c5b8c157f6e689d387698493c5e49f6ed`
(0x347), `ev_5c1ca049b342c5e56f51b8fc2d1db5c2abf0e92c942547200e540ad2336aeeda`
(0x348), `ev_981dabb405a30a3a02053a64e844c05cfa7a3925025be0cc20cfd7f0a2a54684`
(0x349), `ev_50cdbcb890e4c3962ce6e259e190201ed4abba4f356bc257748a29ec92486447`
(0x34a), `ev_8ad2920617d0bbb78b28fc89b304e683c5032afcdcb2d031887cd6a25cfe7f1c`
(0x34b), `ev_fbc61178ea781fe52d316403c4d5e69a822742ce0098bcc9af78fc077fd1fa2e`
(0x344).

Writers (own words; `this` is the device object, table at
`this+0x344`, slots 1-7 at `+0x345..+0x34b`; all but the
constant preset rebuild the global map at `0x67ebb0` —
clear map values 1..7 over DIK 0..127, then first-match
slot index per DIK):

- `FUN_005454c0` (VA `0x5454c0`, file `0x1454c0`) —
  **3-key loader, no argument.** Probe-reads section
  `3Key` keys `KEY_1`/`KEY_3`/`KEY_4` from `Option.ini`
  with default 0; whenever a probe returns 0 it writes
  the default (`42`/`54`/`28`) to `option.ini`. Then it
  reads the same three keys with defaults `42`/`54`/`28`
  into slots 1/3/4, stores 0 into slots 2/5/6/7, rebuilds
  the map, and finally sets the map byte for DIK `0x1c`
  (`0x67ebcc`) to 9 when none of slots 1/3/4 holds `0x1c`.
  Reached only through forwarder `FUN_00547d50` (file
  `0x147d50`). Batch evidence `ev_e7ae0ed207707d9ffe0898e45aa63323075751d3f97d005bffb19cfa0e2933fd`.
- `FUN_00543510` (VA `0x543510`, file `0x143510`) —
  3-key setter, one pointer argument (7 bind bytes or
  null). First writes `KEY_1`/`KEY_3`/`KEY_4` under
  section `3Key` to `option.ini`: argument bytes
  `[0]`/`[2]`/`[3]` when present, else `42`/`54`/`28`.
  Then reads them back from `Option.ini` (defaults
  `42`/`54`/`28`) into slots 1/3/4, stores 0 into slots
  2/5/6/7, rebuilds the map. Forwarder `FUN_00547d10`.
  Batch evidence `ev_d86e965dc8be1f5e7d313b65014a5d1bc27e3949de7352d8a9cf7d505d241042`.
- `FUN_00545770` (VA `0x545770`, file `0x145770`) —
  7-key loader, no argument. Reads `KEY_1`..`KEY_7`
  (section string at VA `0x64cd00`, file `0x24cd00`; its
  bytes are `KEY`\0, `ev_fa904e47d026837aa8185b358eccd7c9a7f8984368d557bce7a3e238aa4b972d`)
  from `Option.ini` with defaults `31, 32, 33, 57, 36,
  37, 38` into slots 1-7, stores `0x1c` at `+0x34d`,
  rebuilds the map, sets map[`0x1c`] = 9. Forwarder
  `FUN_00547d70`. Batch `ev_e7ae0ed2…` (above).
- `FUN_005437f0` (VA `0x5437f0`, file `0x1437f0`) —
  7-key setter. Writes `KEY_1`..`KEY_7` (defaults above,
  or argument bytes `[0]`..`[6]`) under the section at
  VA `0x64cd00` to `Option.ini`, reads back into slots
  1-7, rebuilds the map. Forwarder `FUN_00547cf0`.
  Batch `ev_d86e965d…` (above).
- `FUN_00543cd0` (VA `0x543cd0`, file `0x143cd0`) —
  constant preset: slots 1-7 =
  `[0x3b, 0x3c, 0x3d, 0x3e, 0x1c, 0, 0]`, no ini access
  and no map rebuild. Its forwarder `FUN_00547d30` has
  no resolved reference anywhere (`ev_72aadbd4bfecc841bd6baa23dd78311e1c02ec9b0d4f1307de8d815d38c20c28`
  empty), so no static caller chain reaches it;
  indirect or vtable use is not excluded.

Getter: `FUN_00543d30` (VA `0x543d30`, file `0x143d30`)
returns `this+0x345`; resolved callers (through forwarder
`FUN_00547d90`) only read the table back.

Call chains (who runs which writer):

- Device creation: `FUN_00542490` (VA `0x542490`, file
  `0x142490`) runs `DirectInputCreateA`, two setup
  steps, then the loader `FUN_00543290` — so the
  loader's 7-key defaults plus fixed tail are written
  first, at device creation (batch
  `ev_a33bc3fcd8ba9ae7bb42a7abfac63670d9c97d5d226de991f1264a774b56289c`;
  loader instruction list
  `ev_6d00505ef8b4327f9681dfd939573bd96bd9a59a7be235471ce0315e48fcf342`
  shows the literal pushes: section string VA
  `0x64cd00`, keys `KEY_1`..`KEY_7` at VA `0x64cd04` /
  `0x64ccf8` / `0x64ccf0` / `0x64cce8` / `0x64cce0` /
  `0x64ccd8` / `0x64ccd0`, file `Option.ini` VA
  `0x64527c`).
- Song-load dispatch: two loading-init functions,
  `FUN_004e47a0` (file `0xe47a0`) and `FUN_004eb8a0`
  (file `0xeb8a0`), end their setup with the same branch
  on the global key-mode byte at VA `0x7789e4` (file
  `0x3789e4`; dispatch sites VA `0x4e4e8a` / `0x4ebdfc`
  inside the mode-byte xref set
  `ev_28df58a6c873d75440d773d5ea3d0ecfd399b40a4dc96e804cb55c898179b339`):
  byte 0 → `FUN_004e1550`, byte 2 → `FUN_004e15d0`
  (batch `ev_9ccb71a97bfb71988c59e1785a5fa1288a99dd842432cd3256438bcd28fcf8f2`).
  `FUN_004e1550` (file `0xe1550`) calls the 3-key loader
  forwarder unconditionally, then scans the first four
  table bytes (skipping index 1) for DIK `0x1c` and
  stores the 1-based slot at `this+0x394`.
  `FUN_004e15d0` (file `0xe15d0`) is a 22-byte forwarder
  to the 7-key loader. This dispatch needs no UI input:
  it runs on the song-load path the rig drive already
  takes (map4: planet→channel→room→waiting→playing).
- Options handler: `FUN_004383d0` (VA `0x4383d0`, file
  `0x383d0`; no direct callers in the resolved graph,
  `ev_96dc8c233a433d9130adf00493a1b339d4834dc89e005a982947215fd3f0fde3`
  empty — indirect UI dispatch) branches on its own
  mode field at `this+0x1cc` (0 = 3-key arms, 2 = 7-key
  arms) and a lock field at `this+0x1c8`: command
  `0x25200015` resets from a null argument (3-key setter
  or 7-key setter), `0x25200016` applies the bind buffer
  at `this+0x18b`, `0x25201003` switches to 3-key (sets
  mode field 0, runs the 3-key loader), `0x25201004`
  switches to 7-key (mode field 2, 7-key loader) (batch
  `ev_f3e4c1f2867ee9ab2ba290f7525d31eda41805f4fd38c0485999d497c619aa29`).
  The tutorial init `FUN_004f0950` (file `0xf0950`) is
  the one other resolved caller of a setter forwarder:
  it runs the 7-key setter with a null argument at
  tutorial entry (batch `ev_9ccb71a9…` above). Thunk
  call-site census: `ev_52d66cc790f5c529286c225f84b1e154ef7ca2b19ed2346f838092a044459cef`
  (547d10), `ev_9c47750b6bba286442e398ec84685701aa6d0baf739fc589dc6a8a77630ae75f`
  (547d50), `ev_ba0e77b0fb5389144c4a6250f878b911311050c4df97b4d4355a9f29fdf233ad`
  (547cf0), `ev_82900f203941968b77e9ffe417577f8bcb2fa4ae4fa6a1c1ec8d839e0f876c3d`
  (547d70), `ev_7a724918626bce23c0457dea94a7df58e2cc48ab69a0a9b0d888bda05404ae7f`
  (547d90).

Verdict: **the live table `[42, 0, 54, 28, 0, 0, 0]` is
the 3-key loader's output, written after the
device-creation loader.** With no ini file present, the
3-key loader (`FUN_005454c0`) probe-reads return 0, it
writes defaults `42`/`54`/`28` for
`KEY_1`/`KEY_3`/`KEY_4`, then its slot reads fall back
to the same defaults and it hard-stores 0 into slots
2/5/6/7 — byte-for-byte the live slots 1-7, with the
loader's slot 0 and fixed tail untouched and the map
rebuilt to match (live map entries `42->1, 0->2, 54->3,
28->4` plus untouched tail entries). The 3-key setter
(`FUN_00543510`) produces the identical table and map
but is reachable only through the options handler's UI
commands, which the map4 drive path never issues; the
song-load dispatch is the only no-click path, so it is
the writer in the rig boot, gated by mode byte
`0x7789e4 == 0` at dispatch. The constant preset is
excluded (different values, no map rebuild). The loader
defaults `[31, 32, 33, 57, 36, 37, 38]` in
`crates/di-interposer/src/chart_schedule.rs` (`LANE_DIKS`)
remain the feed DIKs the exe needs in 7-key mode; nothing
in this finding changes the feed, so nothing is ported.

`Option.ini` path answer: every key function passes a
bare filename literal — reads `Option.ini` (VA
`0x64527c`), the 3-key writers' creates `option.ini`
(VA `0x645234`) — with no directory prefix and no
module-path construction at the call sites (loader
instruction list `ev_6d00505e…` above). The Windows
profile APIs resolve a bare filename against the process
current directory. The rig launch changes to the exe
directory before exec (`scripts/rig-wine.sh`
`cmd_launch`: change to `dirname "$RIG_WINE_EXE"`, then
exec `wine explorer … "$RIG_WINE_EXE"`), so for the
map4 recipe (`RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe`)
the resolved path is `~/scratch/run-full-di/Option.ini`
under the Wine Z: mapping — the exe directory, not the
worktree and not the Wine prefix `drive_c`. Offline
check for this record: no `*.ini` of any case exists
under `~/scratch/run-full-di/` or `~/scratch/run-full/`
(depth 2) at record time; that absence does not weaken
the verdict, because the 3-key loader's table values
are its read defaults when the file is missing, empty,
or its create fails — the file's contents only matter
if a `[3Key]` section pre-exists with other values.

OPEN sub-question, exact next step: who writes mode byte
`0x7789e4` (66 resolved references, `ev_28df58a6…`
above; writers vs readers not yet separated), i.e. what
sets 7-key mode (value 2) at boot or room entry.
Statics: enumerate store sites to VA `0x7789e4`
(instruction search on the absolute operand) and trace
the boot-time one. Live cross-check (one stopped read):
read the byte at `0x7789e4` in the map-mode stop; 0
confirms the 3-key dispatch above. Fix direction for
the judge boot is unchanged in kind — get the exe into
7-key mode (mode byte 2 at song load, or stage whatever
state its boot-time setter reads) so the 7-key loader
writes `[31, 32, 33, 57, 36, 37, 38]`; staging an
`Option.ini` alone cannot bind lanes 2/5/6/7 in 3-key
mode, because slots 2/5/6/7 are hard-stored 0 there
regardless of file contents.

No Rust files changed; no Wine or rig boot run. Targeted
check per brief: `cargo test -p di-interposer`.

## Follow-up 2026-12-12 (mode-byte writers) — the 3003 join byte is the rig path's only writer

Base main `a8e8b803`; static lane only (no rig boot, no Wine,
no data slot claimed). Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(5,029,888 B), Ghidra 12.2 via REA. Question from the
slot 1-7 record above: who writes the key-mode byte at
VA `0x7789e4` (file `0x3789e4`), and what exact drive
change puts the song in 7-key mode (byte 2 at song load)
so the dispatch in `FUN_004e47a0` / `FUN_004eb8a0` calls
the 7-key loader instead of `FUN_004e1550`.

Method (completeness): the 66-reference xref set for VA
`0x7789e4` (`ev_28df58a6c873d75440d773d5ea3d0ecfd399b40a4dc96e804cb55c898179b339`),
then a program-wide instruction search on the absolute
operand over 622,326 listed instructions, complete with
no truncation (`ev_ebcd39bc91d0b9c4bc80c62b249e464b78c352b22593a71229f1b89008b6dd59`),
a push-immediate sweep for the same operand
(`ev_5cba01c2442dc6c3f56d3256be62ef4ff24d1a62c8d3d46395f98ef7a199e6b6`),
and the loaded image bytes at VA `0x7789d8..0x7789f7`
(`ev_ffa186ace3114eba81ee423bdf32e1bf5f9932385f66a7ae37fa92e876bcfeb8`):
all zero, so the boot value of the byte is 0. Exactly
four direct byte stores and two destination-pointer
reads exist; every other reference is a read. The two
dword stores at VA `0x7789e0` (VA `0x49514b` in
`FUN_00495110`; `FUN_004b7c60`) cover bytes `e0..e3`
only and cannot touch `e4`. Batch decompile of the five
containing functions: `ev_1552312a8526c9c86518e43359bfa8a9cef6df47b12ea47997fa5357379270d1`.

Writers (own words; file offset = VA - `0x400000`):

- VA `0x495155` (file `0x95155`), `FUN_00495110`
  (file `0x95110`): stores immediate 2. This helper is
  the Room FIRSTSTEP / tutorial entry, not a boot
  default: its only resolved callers are the Room board
  dispatch `FUN_0048fd20` arm at VA `0x4902bb` (button
  `0x13200032`) and `FUN_00490870` dialog branch `0x7d1`
  at VA `0x4908f3` (`ev_d93180706e5be09fe98e526e1fb564a39b9f233f702da3d0e20539a4bcf922bb`;
  assembly `ev_0cc747775de3fb0bc3eef6d239237bd3526bd5ca04b7d42e961c918bf7730a13`).
  It writes the tutorial chart globals (song `0x22b8`,
  this byte 2, difficulty byte `e7` 0, speed byte `e9` 1)
  and posts state `0xb`.
- VA `0x491302` (file `0x91302`), `FUN_00491190`
  (file `0x91190`), case `0x7d4` (2004) of the Room
  state's CMsg builder (vtable slot `+0x5c`, table VA
  `0x647c20`): a local byte is set to immediate 2
  (VA `0x4912f5`, file `0x912f5`; load VA `0x4912fc`,
  file `0x912fc`), stored to the global, and the same
  case builds a default-title 2004 body (title format
  literal at VA `0x647ff4`, file `0x247ff4`, bytes
  `ev_3a4cf9f8b2e3681124e60211c3aff3558824f9e5dff9de055ee3af185b389a34`).
  No direct caller reaches it (empty caller set
  `ev_63f1b15b1220ea13cb3fe039089b0c93a7c7692bb682c9635eb37a7700c59a12`;
  sole xref is the vtable slot
  `ev_3ec0728a6a662e90406487c3e9e39d7e958efa02ed3d2edd653f09e8e8586546`),
  so it fires only when the exe itself sends a 2004
  through that builder.
- VA `0x4365e2` (file `0x365e2`), `FUN_00436360`
  (file `0x36360`), sheet-word-7 CREATE arm: after
  queueing the 2004 body (title, sheet key byte `+0x20d`,
  mode byte `+0x20e`, password flag, password, level
  pair, tail word), stores `+0x20d` to the global beside
  `+0x20e` -> `0x7789e6`, then posts the close event.
- VA `0x4368b2` (file `0x368b2`), same dispatch,
  sheet-word-8 (change-room-info) arm: saves the old
  global byte into `0x7789e5` (store VA `0x43688f`,
  file `0x3688f`), queues the 3000 body, then stores
  `+0x20d` to the global. This is the write the Waiting
  `0xbb9` arm later compares against `0x7789e5`.
- Destination read VA `0x55ca5e` (file `0x15ca5e`),
  `FUN_0055ca00` (file `0x15ca00`), the 3001 answer
  handler: reads one byte from the wire into the global
  (the byte reader takes destination and length 1), in
  the order title string, password string, bytes
  `0x7789d4`/`d5`/`d6`, key byte, mode byte `0x7789e6`,
  then a 2-byte word whose high nibble ORs into the
  room-info word `0x7789d8`; posts scene record
  `(0x12, 0xbb9, 0, 0)`. Sole resolved caller is the
  receive dispatcher `FUN_00558080`
  (`ev_3c171c07e2b68b70995cc64ef0b77e8e75915249e9298cc602724a5d6536b59e`),
  compare `0xbb9` at VA `0x5582ca` (file `0x1582ca`,
  `ev_d39b1c011227709f2c30cd89750e9610bea234f2dae482fa8bf545126e776f9c`).
- Destination read VA `0x55cc63` (file `0x15cc63`),
  `FUN_0055cad0` (file `0x15cad0`), the 3003 join
  handler, result-zero arm: reads, in order, seat byte,
  title string, 2-byte music word (low 12 bits into
  `0x7789d8`, high nibble to bits 28-31), 4-byte arena
  word into `0x7789dc`, **1-byte key into the global**,
  1-byte mode into `0x7789e6`, 1-byte difficulty into
  `0x7789e7`, 1 spare byte, 4-byte word `0x778a5c`, user
  count, seven seat records, skill list, premium word.
  Sole resolved caller is the same dispatcher
  (`ev_177b396cb9665e335258d66b26ab554933576d42a366ecb24943e4e1105bf356`),
  switch head `0xbbb` at VA `0x558318` (file `0x158318`,
  `ev_be36d6a7df4ea734d97053085ae6936fc50e77c0653c1ce85eeda4ec5e3076c4`).
  The wire order matches the port's codec
  (`decode_joined_room` in `crates/o2jam-net/src/rooms/mod.rs`:
  member, team, title, music, arena, key_mode, game_mode,
  difficulty, speed, ...).

How the byte is selected (and what does not select it):

- Create sheet: the toggle dispatch `FUN_00435aa0`
  writes only the sheet key byte `+0x20d` (3KEY press 0,
  7KEY press 2, mode press resets the 3 sentinel);
  the open `FUN_004351e0` seeds `+0x20d` from the global
  on a word-8 mount and writes sentinel 3 on a word-7
  mount. Neither writes the global; the CREATE arms
  above copy it across. Wire values are 0 = 3 keys,
  1 = 5 keys, 2 = 7 keys (`KeyMode` in
  `crates/o2jam-net/src/message.rs`).
- Option tab / `Option.ini`: the option handler
  `FUN_004383d0` has no operand reference to
  `0x7789e4` in the program-wide search above — it
  never writes the global. It switches the DIK loader
  table and its own mode field only (previous lane,
  batch `ev_f3e4c1f2867ee9ab2ba290f7525d31eda41805f4fd38c0485999d497c619aa29`),
  and the song-load dispatch re-runs the loader the
  global names, so an options press alone cannot hold
  7-key mode into a song load. The ini `Key`/`3Key`
  sections feed loader DIK values, never this byte.
- Song-load dispatch: byte 0 calls the 3-key loader
  forwarder, byte 2 the 7-key loader (previous lane
  batch `ev_9ccb71a97bfb71988c59e1785a5fa1288a99dd842432cd3256438bcd28fcf8f2`;
  dispatch reads VA `0x4e4e8a` file `0xe4e8a`,
  `ev_eaa27f724f1a6d7afc671638e1659a39c05e6f8c1732d7577e5939e41a4326c7`,
  and VA `0x4ebdfc` file `0xebdfc`,
  `ev_1c7206e07262232e5ade9df2984f81f1665d21ac1a541f1d1cd3c91d08a17c55`).
  Any other byte takes neither arm.

The rig path: the guest exe never creates a room (the
Wine CREATE OK never fires; `scripts/wine-room-host.py`
docstring), never presses FIRSTSTEP, and is not the
master who could receive a 3001. The host bot creates
the room server-side, and its 2004 body is title +
`bytes([0, 0, 0])` + password + level pair `[1, 99]` +
tail word (`create_room` in `scripts/wine-room-host.py`,
line 302) — per the pinned 2004 layout (`CreateRoom` in
`crates/o2jam-net/src/message.rs`: title, key_mode,
game_mode, has_password, password, min/max level,
premium) the first of those three bytes is key_mode 0
= 3 keys. The guest's 3003 snapshot then writes that
same 0 into the global. Offline decode of the map4 wire
tap (`~/scratch/map-table-read-cc3245/map4/wire/room-stage.log`
line 22, sha256 prefix `a792a6f7`): result 0, member 1,
team 1, title `WINEJOIN`, music 147, arena 0,
**key byte 0**, game mode 0, difficulty 2, speed 1.
So in the map4 boot the byte at song load is 0 by two
independent reads of the same fact (wire byte + handler
statics), the dispatch takes the 3-key loader, and no
stopped-state read is needed to settle it: **0 rig boots
spent in this lane** (the previously proposed live read
is demoted to a free witness in the verification run).

Verdict: **the rig-path writer is the 3003 join read in
`FUN_0055cad0`; the value it writes is whatever key
byte the host bot put in its 2004 create body.**

Drive change (exact, one byte): in
`scripts/wine-room-host.py` `create_room`, change
`bytes([0, 0, 0])` to `bytes([2, 0, 0])` — key_mode
SevenKeys in the 2004 body. The server then carries 2
in its room state (the same field its 2005 room list
and 3003 snapshot already echo, per the codecs above),
the guest snapshot writes 2 to the global, and the
song-load dispatch runs the 7-key loader. Threading it
as a host option (default unchanged) vs flipping the
default is the implementing lane's call; the byte is
the change either way. Rejected alternatives, with
statements above: staging `Option.ini` (loader DIKs
only, slots 2/5/6/7 hard-stored 0 in 3-key mode),
pressing 7KEY in the option tab (no global write;
dispatch overwrites at song load), FIRSTSTEP (writes 2
but enters Tutorial with song 8888), and driving the
exe's own create sheet (Wine CREATE OK is dead; the
host bot exists precisely because of that).

Next verification run (exact): the map4 recipe unchanged
except the host key byte, still concurrent:

```sh
# host bot create_room with key byte 2 (the one-byte change above)
python3 scripts/rig-stopped-cycles.py --mode map ... &
bash scripts/rig-wine-run.sh <pack> --target playing --music-id 147 --wire-tap --playing-wire-mash-di --di-interposer --di-interposer-log
```

Witnesses, in order: (1) the pack wire tap's 3003 frame
decodes key byte 2 at the same offset decoded above;
(2) the map stop reads table slots 1-7
`[31, 32, 33, 57, 36, 37, 38]`, lane map bytes at DIK
`1f 20 21 39 24 25 26` all nonzero, verdict MAP-OK
(expected final: the 7-key loader rebuilds the map
from those slots, previous lane); (3) free witness,
read the byte at `0x7789e4` in the same stop (expect
2). Watch items that do not block the witnesses: the
2005 room row now carries key_mode 2, and the 147
Loading badge label may paint the 7-key form instead
of the 3-key badge box the gate probes (label only;
the wire-mash and map arms bypass it). Only then rerun
the judge-side stop expecting ring movement.

No Rust files changed (the byte-2 constant is already
ported and pinned: `KeyMode::SevenKeys` and the
create-sheet copy-back guards cited in
`docs/parity/room-live-input-statics.md`); no host-bot
change made in this lane (recorded above as the exact
drive change for the implementing lane); no Wine or
rig boot run. Targeted check per brief:
`cargo test -p di-interposer`.

## Follow-up 2026-12-12 (seven-key room byte) — MAP-OK in one stop; hits register, long-note Bonus still zero

Base main `f4ddf48b`; lane commits below. One substantive
boot spent (`seven4`, first-4014 reached); three
pre-first-4014 boots before it (`seven1` level-gate
refusal, `seven2` join miss, `seven3` channel-enter miss;
0 substantive attempts each, see the ledger). Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (`rig-setup.sh probe`
all PASS before the boots), Wine 11.23, seven4 DI DLL
sha256 prefix `27575b4942e3` (manifest param
`di_interposer=27575b4942e3`), slot claimed first
(`scripts/worktree-setup.sh --slot auto` -> slot1). Packs
in `~/scratch/seven-key-byte-14fbfc/` (git-ignored; no
copyrighted bytes committed). Static chain re-cited, not
re-pulled except the row gate below: mode-byte writers
batch `ev_1552312a8526c9c86518e43359bfa8a9cef6df47b12ea47997fa5357379270d1`;
3003 handler `FUN_0055cad0` caller
`ev_177b396cb9665e335258d66b26ab554933576d42a366ecb24943e4e1105bf356`;
song-load dispatch batch
`ev_9ccb71a97bfb71988c59e1785a5fa1288a99dd842432cd3256438bcd28fcf8f2`
(dispatch reads `ev_eaa27f724f1a6d7afc671638e1659a39c05e6f8c1732d7577e5939e41a4326c7`,
`ev_1c7206e07262232e5ade9df2984f81f1665d21ac1a541f1d1cd3c91d08a17c55`);
3-key/7-key loaders batch
`ev_e7ae0ed207707d9ffe0898e45aa63323075751d3f97d005bffb19cfa0e2933fd`;
device loader `ev_7126374e88f4d71f3b1f9565c045570e0c22d901526085607fcbee261d3ad7cf`;
input thread `ev_52de0b3ef2ea05f0eaa8f9d7e59eeb89728f7941794998af508aca2826967a42`.

Change (this lane): `create_room` in
`scripts/wine-room-host.py` sends `bytes([2, 0, 0])`
(key_mode SevenKeys, game_mode 0, no password) instead
of `bytes([0, 0, 0])`. Seam guard
`test_create_room_carries_seven_key_mode_byte_2`
(`scripts/tests/test_master_play_chain.py`): the fake
2006 answer captures the 2004 body and pins byte 2 at
the title-string offset. The map controller gained the
third witness read (below). No Rust files changed. No
`Option.ini` exists beside the copy exe before or after
the boots (offline check), so the loader defaults stand.

Staging change (local Memoryer DB only, lead-approved,
left in place and recorded here): tester (`uid=1`)
`Level` 2 -> 4 in `t_o2jam_charinfo`, so the exe row
gate admits the level-2 guest to a 7KEY room (below).
No password or other account changed; the Memoryer
process was not restarted (still pid 808886, epoch
1797036600 in every pack). Wire-verified: the guest
2001 level stat reads 2 in `seven1` and 4 in `seven2`
and `seven4`.

Row-gate statics re-pulled this lane (own words): the
row-press gate `FUN_00493a50` (file `0x93a50`,
pseudocode `ev_501659d329c3cc63fe3517b453eadbe5cbd45482b0c3fe875b7f75f7f1268082`;
prior batch `ev_92af29edd8615724d9797629142e7e4d7219fdf74459ae3b7cd4b52c6c3bf924`)
refuses a press when the row-record mode byte at entry
`+0x8d` is 2 and the player level word `0x77cd20` is
below 4, posting the caption at VA `0x648280` (bytes
`ev_919b69a8e7bce2407a6d4eac6e9b06464d4c0eb11556d44700b1709b47b63d13`;
in meaning: this room is playing in 7Key mode, and
reaching level 4 is required to enjoy 7Key mode).
The same gate then checks room-full, loading-state,
the PT arm, the level window (row min/max bytes
`+0x92`/`+0x93`), and the password byte `+0x85`,
identical to the map4 boot that joined at key 0.

Boot (`seven4`; map4 recipe, controller concurrent —
this is the exact shape of the prior lane's boot block
with `seven4` paths):

```sh
bash scripts/worktree-setup.sh --slot auto
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode map --out-dir ~/scratch/seven-key-byte-14fbfc/seven4 --drive-log ~/scratch/seven-key-byte-14fbfc/seven4/drive.log --marker-timeout 360 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/seven-key-byte-14fbfc/seven4 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 60 --playing-wire-mash-hold-ms 80 --playing-wire-mash-di --playing-wire-mash-di-chart $HOME/scratch/notehead-feed-44e2ed/o2ma147-l2-0-27000.txt --di-interposer --di-interposer-log
```

Pre-first-4014 boots (0 substantive each):

- `seven1` (tester level 2): host created the room and
  the 2003 row already carried difficulty 2, key_mode
  2, game_mode 0 (decoded offline, below), but the
  guest double-click posted no 0BBA and the final frame
  shows the blue refusal popup over the 7KEY row — the
  level gate above. Manifest `4b2c45b6…`, drive
  `ba53ef54…`, wire `8297d3c6…`.
- `seven2` (level staged to 4): guest 2001 level 4,
  row key_mode 2, double-click still posted no 0BBA
  (join miss; no popup in the final frame). Manifest
  `dadc8161…`, drive `7a3ee665…`, wire `dbb712d8…`.
- `seven3`: channel-enter clicks got no 03EC on all
  three attempts (the known map3/judge1 miss mode).
  Manifest `58c80bf5…`, drive `6fb15a6e…`, wire
  `7394b5c0…`.

`seven4` (substantive): status FAILED on the 147
Loading badge signature only (`badge=0.000`, the 7-key
form the gate probes does not match — label only);
manifest/audio/cite PASS. Manifest file sha256
`c43c3c96…`, provenance `49fea181…`, drive
`f064edee…`, wire `da23bc7f…`, load log `33a0fb2d…`,
stopped-reads map `9307318b…`, stopped-reads.log
`c4566424…`, controller log `5333c696…` (scratch root);
seed 2900024630. Join attempt 1 joined, waiting
reached, and the wire-mash first-4014 cue armed the
map stop (controller exit 0).

Witnesses, in order:

1. Guest 3003 (wire tap, 19:32:39, len 128): result 0,
   seat 1, title `WINEJOIN`, music 147, arena 0,
   **key byte 2**, game_mode 0, difficulty 2, speed 1.
   The 2003 row decoded the same way earlier in the
   boot: difficulty 2, key_mode 2, game_mode 0, speed
   1, capacity 8, users 1, min/max level 1/99.
2. Map stop (one frozen stop at the first-4014 marker;
   manager `[0x768124]` `0x18f1720`, vtable `0x64cd40`
   PASS; D = `[manager+0x58]` `0x18f8650`, mode
   `[D+0x30]` 6, flags `[D+0x7c]` `0x8300`, map pointer
   `[D+0x84]` `0x67ebb0`): full table
   `[0, 31, 32, 33, 57, 36, 37, 38, 1, 28, 0, 203, 205,
   200, 208, 59, ...]` — slots 1-7 are the loader
   defaults `[31, 32, 33, 57, 36, 37, 38]`, tail from
   slot 8 as in map4; lane map bytes at DIK
   `1f 20 21 39 24 25 26` are `[1, 2, 3, 4, 5, 6, 7]`;
   verdict **MAP-OK** (`table_defaults_match=True`,
   `map_mismatches=[]`, `dropped_diks=[]`). Edge words
   idx 1-7 are 0 at this pre-feed stop, as expected.
3. Same stop, free witness added this lane: dword at
   `0x7789e4` words `[33555202, 260, 2, 2]`, so the
   byte at `0x7789e4` is **2** (next bytes: gate byte
   at `e6` = 0, difficulty byte at `e7` = 2). The
   3003 handler wrote the wire key byte there and the
   song-load dispatch therefore ran the 7-key loader —
   witness 2 is its table output.

Survival tail (same boot, after the stop detached):
27 life-channel 4014 ticks. Life: `1000`x9, 940, 880,
820, 760, 760, 700, 640, **643**, 584, 554, 434, 434,
314, 285, 165, 105, 45, 0. The running-score word is
0 through tick 16, then 600, 780, 770, 730, 730, 690,
1280, 1240, 1220, 1200, 1180 (max 1280); the long-note
score word (the Bonus word of the prior records) is
0 at every tick; all 27 ticks are life-kind, no 4016.
Feed witnesses: `feed loaded count=94` (57 drain
lines); epoch source is `cue-fallback` this boot
(`starter read FAILED` — the concurrent map stop held
the process through the starter-attach window), so
the chart feed epoch is receipt + 2000 ms rather than
starter + 2000 ms and chart-feed stamps land late
against the latched song start by the known
receipt-minus-starter class; the stamps are still
exact against the DLL clock anchor
(first stamp − target = the anchor offset).

Verdict: **all three map witnesses PASS in one boot
(3003 key byte 2; slots 1-7 defaults with MAP-OK;
`0x7789e4` == 2). Registration now occurs: the score
word rises from tick 17 and the life curve deviates
from the unattended family (tick-10 drop to 940, the
tick-17 rise 640 -> 643, irregular decrements after)
— hits land through the newly mapped lanes where
every prior boot scored 0. The long-note Bonus word
stays 0 at every tick (80 ms mash holds do not hold
long notes, and the chart feed ran on the late
cue-fallback epoch), so the Bonus half of the
registration witness is NOT met and registration is
not claimed closed on Bonus alone.** Next step, exact:
one boot of the same recipe with the map stop absent
(starter epoch live) so the chart feed lands on the
latched start, expecting feed hits in the judge
windows and a nonzero long-note word on held notes;
the judge-side stop can then price ring movement.

## Boot-failure ledger (seven-key follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| 7KEY row-gate refusal at guest level 2 (pre-join) | 1 | 0 substantive (`seven1`) | seven1 drive.log (`join attempt 1 joined=False`, `stage waiting FAILED`) + probe-failure frame (blue popup over the 7KEY row, Level 2 panel) + wire 2003 row key_mode 2; gate `FUN_00493a50` above |
| Join miss, no 0BBA (pre-Waiting press) | 1 | 0 substantive (`seven2`) | seven2 drive.log (`joined=False`) + manifest `dadc8161…` |
| Channel-enter miss, no 03EC (pre-Room) | 1 | 0 substantive (`seven3`) | seven3 drive.log (`enter attempt 3 got no 03EC`, stage room FAILED) + manifest `58c80bf5…` |
| Loading gate pixel miss (147, 7-key badge form) | 1 | 0 (label only) | seven4 drive.log (stage loading FAILED, `badge=0.000`; wire/stopped witnesses unaffected) + manifest `c43c3c96…` |

## Script changes in this lane (seven-key follow-up)

- `scripts/wine-room-host.py`: `create_room` key byte
  0 -> 2 (`bytes([2, 0, 0])`).
- `scripts/tests/test_master_play_chain.py`: seam guard
  `test_create_room_carries_seven_key_mode_byte_2`
  (fake 2006 answer; pins the 2004 body key byte).
- `scripts/rig-stopped-cycles.py`: map mode also reads
  the dword at `0x7789e4` in the same stop and reports
  `key_mode_byte` / `key_mode_0x7789e4=` (report-only;
  the MAP verdict stays keyed on lane map bytes).
- `scripts/tests/test_rig_stopped_cycles.py`: map
  fixture carries `0x7789E4=[2,...]`; the MAP-OK guard
  asserts the new witness lines. Suites: master chain
  5 PASS, stopped cycles 23 PASS, host wirelog 3 PASS,
  wire frames 6 PASS. No Rust files changed.

Scratch-only (not committed): the `seven1`-`seven4`
packs and controller logs under
`~/scratch/seven-key-byte-14fbfc/`; the local Memoryer
DB tester level staging (2 -> 4, recorded above). No
copyrighted bytes are committed.

## Follow-up 2026-12-12 (starter survival) — starter epoch live, ring consumed, Bonus still zero

Base main `a91f516a`; lane commit `c4c78156` (judge-stop
map+Bonus sub-reads, below). One substantive boot spent
(`sev7surv1`, first-4014 reached); no pre-first-4014 boots.
Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (`rig-setup.sh probe`
all PASS before the boot; guest 2001 level reads 4, the
seven-key lane's DB staging still in place), Wine 11.23,
DI DLL sha256 prefix `967d207ef310` (manifest param
`di_interposer=967d207ef310`), chart schedule sha256
`e04a366b...` (unchanged), slot claimed first
(`scripts/worktree-setup.sh --slot auto` -> slot1). Packs
in `~/scratch/starter-survival-084320/` (git-ignored; no
copyrighted bytes committed). Static chain re-cited, not
re-pulled: mode-byte writers batch
`ev_1552312a8526c9c86518e43359bfa8a9cef6df47b12ea47997fa5357379270d1`;
3003 handler caller
`ev_177b396cb9665e335258d66b26ab554933576d42a366ecb24943e4e1105bf356`;
7-key loader batch
`ev_e7ae0ed207707d9ffe0898e45aa63323075751d3f97d005bffb19cfa0e2933fd`;
starter `ev_83126e9c810052ac2b024a9726c964d0bc1985e1b80a33166a59ecaf5a2d8a79`,
dispatcher re-latch
`ev_3bd8fe26c05d1511d5cce9e11d706621db9e0bb273f98a5e0c9ba8e43c4ae12c`;
judge `FUN_00576540` + mode-0 entry batch
`ev_4e6e822b011c6ca8520182129f4c539cec749c387bd96f4c5f5ab70af73a1b61`;
ring producer/pop batch
`ev_2165bc2843c09675fca1abec6af9c3e89e62bb8a38ce799676f41fc381238a70`;
input thread
`ev_52de0b3ef2ea05f0eaa8f9d7e59eeb89728f7941794998af508aca2826967a42`;
hold scan `FUN_00578110` dossier
`ev_737dfe7b...` (`docs/gameplay.md` long-note section).

Boot (`sev7surv1`; the seven4 recipe with the map
controller absent and the judge controller concurrent
instead — the only first-4014 attach is the spawner's
own starter-stamp read, which releases before the feed
write; the judge stop lands at chart 21800 ms, after the
21600 group and its releases, so every wire witness
through tick 24 precedes it):

```sh
bash scripts/worktree-setup.sh --slot auto
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode judge --offsets 21800 --out-dir ~/scratch/starter-survival-084320/sev7surv1 --drive-log ~/scratch/starter-survival-084320/sev7surv1/drive.log --marker-timeout 360 > ~/scratch/starter-survival-084320/sev7surv1-controller.log 2>&1 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/starter-survival-084320/sev7surv1 --display :160 --target playing --music-id 147 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 60 --playing-wire-mash-hold-ms 80 --playing-wire-mash-di --playing-wire-mash-di-chart $HOME/scratch/notehead-feed-44e2ed/o2ma147-l2-0-27000.txt --di-interposer --di-interposer-log
```

Pack: status FAILED on the 147 Loading badge signature
only (`warm=0.000 badge=0.000`, label only);
manifest/audio/cite PASS on re-verify. Manifest file
sha256 `8592a4dd...`, provenance `d1afc425...`, drive
`9554b002...`, wire `a5d10fcb...`, load log `90996696...`,
DLL `967d207e...`, feed `bd21cd00...`, stopped-reads
judge cycle `0584dd2a...`, stopped-reads.log `3f6f097c...`,
citation `e0f2a014...`, controller log `be8d1e74...`
(scratch root); seed 392222054; manifest `build`
`c4c78156e7e8a13a3b98ca12b7c7919cf05aa453`. Join attempt 1
joined, waiting reached, controller exit 0.

Starter mechanism (same boot): receipt
`1797076114752`, then `inject di-feed wrote ...
epoch_ms=1797076116299 epoch_source=starter
starter_stamp_ms=104965363 clock_offset_ms=1796971148936
starter_implied_unix_ms=1797076114299 lead_in_ms=2000
entries=94` — receipt minus starter-implied is 453 ms
(the known 403-488 ms class), so the epoch is the starter
path, not the seven4 cue fallback. First-stamp
cross-check: `feed first stamp_ms=104974563
target_ms=1797076123499` (target minus stamp equals the
anchor offset exactly); the judge stop reads the latched
word `[G+0x834] = 104967363` = starter + 2000 exactly, so
the first stamp sits at latched + 7200 ms exactly.

Witnesses, in order:

1. Guest 3003 (wire tap, 19:48:28, len 128): result 0,
   seat 1, title `WINEJOIN`, music 147, arena 0, **key
   byte 2**, difficulty 2, speed 1 (the 2003 row earlier
   in the boot decoded the same way). The judge stop's
   map sub-read also finds the byte at `0x7789e4` = 2.
2. MAP slots: **MAP-OK in the judge stop** (this boot has
   no first-4014 map stop by design; the map sub-read in
   the judge stop is the only map read): manager
   `[0x768124]` `0x18f1720` vtable `0x64cd40` PASS,
   D=`0x18f86a0`, mode 6, flags `0x8300`, map pointer
   `0x67ebb0`; table slots 1-7 are the loader defaults
   `[31, 32, 33, 57, 36, 37, 38]`, lane map bytes at DIK
   `1f 20 21 39 24 25 26` are `[1, 2, 3, 4, 5, 6, 7]`,
   `table_defaults_match=True`, `dropped_diks=[]`, edge
   words all zero after the 21680 release.
3. Feed loaded: PASS. `feed loaded count=94
   origin_ms=1797076123499` (= epoch + 7200), loaded at
   receipt + 492 ms, inside the starter-to-latch window.
4. Drained>0: PASS. 51 `drained=` lines; first
   `drained=2 poll=3` at origin + 1 ms (both lanes of the
   7200 chord left the DLL), pre-judge drains through
   poll 75 at epoch + 21682. One post-resume backlog line
   (`drained=16 poll=77`) flushes the entries that came
   due during the judge freeze.
5. Life deviation with nonzero score: PASS. 25 life-kind
   4014 ticks, no 4016: life `1000`x10, 941, 941, 912,
   883, 854, 825, 825, 830, 832, 803, 774, 746, 687, 693,
   then 184 at tick 25 (lands on resume after the ~8.1 s
   judge freeze jump). The running-score word is 200 at
   tick 10 and rises through tick 24 (pre-judge max
   4690; memory score word at the stop 4880); tick 25
   reads 4720 after freeze-jump misses cost 10 apiece.
   Against seven4 (score first nonzero at tick 17, max
   1280, life to 0) the starter epoch registers hits from
   the first chart heads.
6. Long-note Bonus word: **FAIL**. The trailing i32
   (long-note) word is 0 at every wire tick, and the
   judge stop reads `bonus_word[0x77ee58]=0` with
   `score_word[0x77ee60]=4880` in the same cluster read
   (`stats_cluster[0x77ee50]=[664, 0, 0, 7, 4880, 0, 0, 0]`;
   the 664 life word and 4880 score word move, so the
   cluster is live and the zero is the Bonus). The 80 ms
   chart holds still do not hold long-note spans, starter
   epoch notwithstanding.

Judge stop (chart 21800 ms, one attach, quit-detach;
P=`0x18fad70`, S=`0x65d5c58`, O=`0x63e4c68`,
G=`0x63e4d9c`, validators PASS):

| Word | Value |
|---|---|
| latched `[G+0x834]` / play / lead | 104967363 (= starter+2000) / 2 / 0 |
| judge selector `[G+0xa18]` | 0 (mode-0 judge selected) |
| gate bytes mode33 / arm_e6 / arm_ee86 | 5 / 0 / 3 (press arm open) |
| ring head `[G+0x400]` / tail `[G+0x404]` | **50 / 50** (init 0/0 in judge2) |
| ring edge flags u16[lane] | [1,1,1,1,1,1,1] |
| plausible ring events | **50** (25 press/release pairs, dt = chart onsets +/-1 ms, queued []) |
| consumer queue count | 0 |
| send queue count / remaining / sent | 8 / 0 / 20 |
| Bonus `[0x77ee58]` / score `[0x77ee60]` | **0 / 4880** |
| input mode / flags / map ptr | 6 / 0x8300 / 0x67ebb0 |

Verdict: **JUDGE-RING-CONSUMED — the stamped events
reach the ring and are consumed: head and tail both moved
0 -> 50, every slot decodes to a chart onset within 1 ms
of the schedule (7200/7280 ... 21599/21679), and the
consumer queue stands empty at the stop.** Judgement
registration for plain heads is therefore closed live on
the starter epoch: exact stamps, nonzero score from
tick 10, life deviating in small miss-sized steps. The
long-note Bonus witness is NOT met (wire trailing word 0
x25, memory word 0 at the stop), so registration is not
claimed closed on Bonus. One new observation inside the
same read: the ring holds exactly one press/release pair
per chart group through 21600 (25 pairs), while the
schedule carries 37 presses there — the 12 second-lane
chord presses (the second DIK of each two-lane group)
left the DLL (`drained=2` at each chord) but never
entered the ring, matching the one-miss-sized life steps
and the +190-per-chord-tick score rhythm (one Cool
credited, one Miss charged). That drop sits between the
DLL drain and the ring producer, on the consumer side;
its cause is OPEN and not priced by this boot.

Next step, exact: a duration-aware chart feed for the
Bonus half — head+tail pairs from the exe's long-note
records for `o2ma147` level 2 (hold each lane from head
onset to tail onset instead of the fixed 80 ms), same
starter-epoch recipe with no first-4014 stop, judge stop
read after the first long span plus its tail, expecting
the trailing 4014 word and `[0x77ee58]` to move from 0;
read the combo-helper mode byte on the score sub-object
(`+0x1853`, the `+10` exemption gate in the hold-bonus
statics) in that stop to separate a hold break from the
exemption. The chord second-lane drop prices in the
same boot if the judge stop is aimed at a chord onset
plus its release: consumer queue count and thread edge
words at that instant name which stage drops it.

## Boot-failure ledger (starter-survival follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Loading gate pixel miss (147, 7-key badge form) | 1 | 0 (label only) | sev7surv1 drive.log (stage loading FAILED, `badge=0.000`; wire/judge witnesses unaffected) + manifest `8592a4dd...` |
| Long-note Bonus zero with ring consumed (80 ms holds) | 1 | 1 substantive (`sev7surv1`; starter epoch exact, score 4880 in memory, Bonus 0 wire x25 and `[0x77ee58]` 0 at the stop) | drive.log (`epoch_source=starter`) + wire room-stage.log (25 ticks, trailing word 0) + stopped-reads-judge-cycle1.log (`JUDGE-RING-CONSUMED head=50 tail=50 bonus_word=0`) |
| Judge freeze jump miss batch (tick 25 life 693 -> 184) | 1 | 0 (post-witness artifact of the stop itself; all witnesses through tick 24 precede it) | wire room-stage.log tick 25 at 19:49:06 + stopped-reads.log header unix_ms (freeze ~8.1 s from attach initiation) |

## Script changes in this lane (starter-survival follow-up)

- `scripts/rig-stopped-cycles.py`: `judge_cycle` also
  reads the stats cluster at `0x77ee50` (Bonus word
  `[0x77ee58]`, score word `[0x77ee60]`, reported in the
  verdict line) and runs the `map_cycle` sub-read in the
  same stop (reported only; the ring verdict is
  unchanged). This prices MAP-OK and Bonus in the judge
  stop of a no-map-stop boot.
- `scripts/tests/test_rig_stopped_cycles.py`: guard
  `test_judge_stop_reads_bonus_score_and_map` (consumed
  ring + Bonus 50 / score 600 cluster + MAP-OK same stop).
  Suite: 24 PASS; wire-mash suite 26 PASS. No Rust files
  changed.

Scratch-only (not committed): the `sev7surv1` pack and
controller log under `~/scratch/starter-survival-084320/`.
No copyrighted bytes are committed.

## Follow-up 2026-12-12 (duration-aware hold feed) — chart correction, build landed, two boots spent at the planet gate, Bonus OPEN

Base main `f79e0b3b`; lane commit `246cebec` (duration-aware
feed + mode-byte read, below). Two boots spent
(`hold100-1`, then `hold100-2` under a rerun authorization
that counts the first as 0 substantive); both died at the
planet gate before login, so no live Bonus witness exists.
Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (`rig-setup.sh probe`
all PASS before each boot), Wine 11.23, DI DLL sha256
prefixes `2d81315694e0` / `d35c93d22051` (manifest params
per pack),
slot1 claimed (`scripts/worktree-setup.sh --slot auto`).
Packs in `~/scratch/hold-bonus-8ee3e9/` (git-ignored; no
copyrighted bytes committed). Static chain re-cited, not
re-pulled: payload hold bits (claim B14, `docs/gameplay.md`
payload-bit rules; head equality test file `0x176105`,
dossier `ev_3d707204…`); hold-bonus scan `FUN_00578110`
dossier `ev_737dfe7b…`; combo helper `FUN_00541620` mode
byte `+0x1853` on the score sub-object (`this + 0x1820`),
`+10` exemption when it reads 6 (files `0x14162a`–`0x141659`,
`docs/gameplay.md` B46).

Chart correction (build-time, offline): the ordered chart
was `o2ma147` level 2, but the repo readers find **zero**
hold heads and zero hold tails there (316 hits; flag-word
histogram `0x0000` x310, `0x000e` x6), so a duration-aware
feed on that chart has no long note to hold and the
`sev7surv1` Bonus zero is explained without the 80 ms
holds. By lead decision (this lane) the run chart changed
to `o2ma100` level 2, which carries 16 heads (`0x0200`)
and 16 tails (`0x0300`) per level; its first span is the
lane-6 head at 3462 ms with the paired tail at 9231 ms
(duration 5769 ms; the only span inside the fed window).

Build (`246cebec`): `di-chart-schedule --holds` pairs each
hold head with the next same-lane tail-marked record and
emits `<dik>@<span_ms>`; the tail record gets no stroke of
its own. `build_feed` and the python `di_chart_entries`
release a held stroke at its tail onset and bare taps after
the fallback hold. The judge stop additionally reads the
mode-byte candidate at `G+0x3673` (score sub-object
`G+0x1820` + `0x1853`) and the hold-accumulator candidate
at `G+0x3978` (sub-object `+0x2158`), best-effort beside the
stats cluster. Seam pins use the real first span
(3462 + 5769 = 9231) on both sides. Suites: Rust
`di-interposer` tests PASS (12 integration incl. the new
hold-span and invalid-hold guards); python stopped-cycles
24 PASS, wire-mash 27 PASS.

Boot (`hold100-1`; the `sev7surv1` recipe with music 100,
the duration-aware schedule below, and the judge stop
re-aimed at chart 10500 ms, after the 9231 ms tail):

```sh
bash scripts/worktree-setup.sh --slot auto
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode judge --offsets 10500 --out-dir ~/scratch/hold-bonus-8ee3e9/hold100-1 --drive-log ~/scratch/hold-bonus-8ee3e9/hold100-1/drive.log --marker-timeout 360 > ~/scratch/hold-bonus-8ee3e9/hold100-1-controller.log 2>&1 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/hold-bonus-8ee3e9/hold100-1 --display :160 --target playing --music-id 100 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 60 --playing-wire-mash-hold-ms 80 --playing-wire-mash-di --playing-wire-mash-di-chart $HOME/scratch/hold-bonus-8ee3e9/o2ma100-l2-holds-0-27000.txt --di-interposer --di-interposer-log
```

Pack `hold100-1`: status FAILED (`drive reached 'none'`,
manifest / audio verify FAIL, citation PASS). Manifest
file sha256 `cb53200e...`, provenance `cf386395...`, drive
`919b80c4...`, wire `d093e0ab...` (listening line only),
probe-failure frame `22906761...`, DLL `2d81315694e0...`;
manifest `build`
`246cebec6927564f1f67f06300b33c39b89b3945`; schedule
sha256 `9903fa40...` (90 groups, 603 hits, holds=1:
lane6 3462>9231; python side compiles 186 entries). The
drive log is three lines: start 20:05:40, then at 20:08:13
`stage planet FAILED reason=scene did not paint` with the
probe-failure shot. That frame shows a modal OK/Cancel
dialog (CP949 text as glyphs) over a teal desktop before
any login: the wire tap recorded zero frames, `di-feed/`
is empty at pack stop (no feed was ever written), and the
judge controller never saw its first-4014 marker (stopped
after the pack stop). No pre-first-4014 witness fired.

Pack `hold100-2` (the authorized rerun, same recipe, fresh
pack, plus an X11 window watcher on `:160` for the modal
identity): identical outcome. Drive 20:10:32 start,
20:13:04 `stage planet FAILED`; manifest sha256
`c4f127b4...`, provenance `24b1f0c1...`, drive
`ff3a7ed6...`, wire `eb11920b...` (listening line only),
DLL `d35c93d22051...`. The probe-failure frame is
byte-identical to `hold100-1` (sha256 `22906761...`): the
same OK/Cancel modal over the teal desktop. The watcher
(`hold100-2-windows.log` `9652a518...`) saw only unnamed
game windows plus `Default IME` and `o2jam - Wine
Desktop` — the modal carries no `WM_NAME` title, and its
Korean body text renders as tofu glyphs in the Xvfb
frame, so the modal identity is: launch OK/Cancel dialog,
focused OK, empty window title, unrendered CP949 text,
zero wire frames before it. That is the launch modal
family the room-stage row-dismiss arm clears later in a
boot (`--row-dismiss`, `rig-wine-run.sh`); at planet-probe
time no arm clears it. `di-feed/` is empty again and the
controller was stopped after the pack stop.

Witnesses, in order:

1. Feed loaded: FAIL (not reached — `di-feed/` empty; the
   first-4014 cue never came). The prepared schedule
   carried exactly one hold: lane 6, 3462 -> 9231 ms
   (5769 ms), plus 92 tap strokes in 0..27000 ms.
2. Drained>0: not reached.
3. Life deviation + nonzero score: not reached.
4. Bonus word nonzero + tick Bonus in wire/BP words: not
   reached. The `+0x1853` mode-byte candidate read was
   built and seam-pinned but never exercised live.

Verdict: **OPEN — the duration-aware feed is built and
seam-pinned, but the live Bonus question is unanswered:**
both authorized boots died at the planet gate on the same
launch modal, before login, so neither the hold-duration
arm nor the mode-6 exemption arm was priced. Recorded
OPEN per the lane order (exact hold durations prepared:
`26@5769` at 3462 ms, taps at the 80 ms fallback; mode
byte unread live). The chart-side fact is closed offline:
`o2ma147` level 2 has no long-note records, so no feed of
any shape can move the Bonus word on that chart. A
same-recipe rerun now needs a launch-modal fix first (the
modal identity above), not another blind boot.

Next step, exact: name the launch modal in the exe statics
(the OK/Cancel dialog shown before any wire frame on
`:160`; empty `WM_NAME`, CP949 body) and either clear it
at probe time or fix why the connect never reaches the
gateway, then rerun this recipe once — the judge stop at
10500 ms reads Bonus/score, the mode-byte candidate at
`G+0x3673`, and the accumulator candidate at `G+0x3978` in
the same stop as the first tail at 9231 ms. If Bonus still
reads 0 with the real hold registered in the ring, the
mode byte separates hold-break from exemption in that one
read.

## Boot-failure ledger (duration-aware follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Planet gate launch modal, scene never painted (pre-login) | 2 | 0 substantive (`hold100-1` + authorized rerun `hold100-2`; zero wire frames, `di-feed/` empty, drive reached none, byte-identical modal frame both attempts) | drive.log (`stage planet FAILED` 20:08:13 / 20:13:04) + probe-failure.png (`22906761...` both packs) + wire room-stage.log (`d093e0ab...` / `eb11920b...`, listening line only) + manifests `cb53200e...` / `c4f127b4...` build `246cebec...` + window watcher `9652a518...` (modal `WM_NAME` empty) |

## Script changes in this lane (duration-aware follow-up)

- `crates/di-interposer/src/lib.rs`: `KeyGroup` strokes are
  typed `KeyStroke { dik, hold_ms }`; the schedule format
  gains `<dik>@<hold_ms>` (invalid holds are a parse error);
  `build_feed` releases held strokes after their explicit
  span. Conversion from the bare `diks` field.
- `crates/di-interposer/src/chart_schedule.rs`: positional
  head/tail pairing (`hold_spans_from_chart`,
  `groups_with_holds_from_chart`,
  `schedule_text_with_holds_from_chart`); tails consumed,
  unpaired heads stay taps. Legacy all-taps generators
  unchanged.
- `crates/di-interposer/src/bin/di-chart-schedule.rs`:
  `--holds` flag; stdout line gains `holds=N spans=...`.
- `scripts/wine-scene.py`: `parse_di_chart_schedule` parses
  `@<hold_ms>` per stroke; `di_chart_entries` releases held
  strokes at press + span, taps at the fallback hold.
- `scripts/rig-stopped-cycles.py`: `judge_cycle` also reads
  the mode-byte candidate at `G+0x3673` and the hold
  accumulator candidate at `G+0x3978` (reported in the
  verdict line; ring verdict unchanged).
- Tests: Rust synthetic pairing/text round-trip guards +
  span pin (3462@5769) + invalid-hold parse guard; python
  `test_di_chart_entries_hold_long_notes_to_their_tails`
  and the extended judge-stop guard (mode byte 6 +
  accumulator 50 beside Bonus 50 / score 600). Suites:
  di-interposer PASS, stopped-cycles 24 PASS, wire-mash
  27 PASS.

Scratch-only (not committed): the `hold100-1` and
`hold100-2` packs, controller logs, window watcher, and
prepared schedule under `~/scratch/hold-bonus-8ee3e9/`.
No copyrighted bytes are committed.

## Follow-up 2026-12-12 (verify-bonus) — Bonus word CONFIRMED live with a real hold; slot-13 audio energy OPEN

Base main `9ac15c68`. One substantive boot spent (`verify1`;
no pre-tick boots needed after the cleanup below, and no
rerun). Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (`rig-setup.sh probe`
all PASS before the boot; guest tester char Level reads 4,
the seven-key lane's DB staging still in place), Wine 11.23,
DI DLL sha256 prefix `3ee15cb898fa` (manifest param
`di_interposer=3ee15cb898fa`), slot1 claimed
(`scripts/worktree-setup.sh --slot auto`). Packs in
`~/scratch/verify-bonus-c272a9/` (git-ignored; no
copyrighted bytes committed). Static chain re-cited, not
re-pulled: mode-byte writers batch
`ev_1552312a8526c9c86518e43359bfa8a9cef6df47b12ea47997fa5357379270d1`;
3003 handler caller
`ev_177b396cb9665e335258d66b26ab554933576d42a366ecb24943e4e1105bf356`;
7-key loader batch
`ev_e7ae0ed207707d9ffe0898e45aa63323075751d3f97d005bffb19cfa0e2933fd`;
starter `ev_83126e9c810052ac2b024a9726c964d0bc1985e1b80a33166a59ecaf5a2d8a79`;
judge `FUN_00576540` + mode-0 entry batch
`ev_4e6e822b011c6ca8520182129f4c539cec749c387bd96f4c5f5ab70af73a1b61`;
ring producer/pop batch
`ev_2165bc2843c09675fca1abec6af9c3e89e62bb8a38ce799676f41fc381238a70`;
hold scan `FUN_00578110` dossier `ev_737dfe7b...`
(`docs/gameplay.md` long-note section); combo-helper mode
byte `FUN_00541620` files `0x14162a`-`0x141659` (claim B46);
BP paint readers batch
`ev_d89f2dd80748760f26b1ea69b58d2948a76960bf62872b87fcd7c2d03653685d`.

Pre-boot fix (0 attempts): the `hold100-1`/`hold100-2`
planet modal is the stale crash-report box of the map-table
lane, not a new launch modal. The `sev7surv1` crash dump+log
(`OTwo 2026-12-12 19-49-06.dmp` sha256 `cd085f9a...`, `.log`
`a9a08abb...`) still sat in `~/scratch/run-full-di/` and
covers the board at every later boot (`docs/wine-boot.md`
stale-`.dmp` box); both files were moved (not deleted) to
`~/scratch/verify-bonus-c272a9/stale-dump-removed/` before
this boot, as in `map1`/`map2`. No new dump appeared after
this pack.

Schedule (offline, committed path): `di-chart-schedule
--holds` on slot1 `o2ma100.ojn` level 2, window 0..27000,
regenerated identical to the hold lane's file (sha256
`9903fa40...`; 90 groups, 603 hits, `holds=1 spans=lane6:3462>9231`).
Chart-side slot-13 fact (offline probe, temporary bin
deleted after use): `o2ma100` level 2 has exactly one
sample-13 lane hit (lane 5 at 14538 ms, `[WAV013]organ1 #006`,
4955 B mono) and zero sample-13 lane or backing hits in
18..27 s, so the 18-27 slot-13 window of the `o2ma147` leg
has no strike to find on this chart (see witness 7).

Boot (`verify1`; the `sev7surv1` recipe with music 100, the
duration-aware schedule, no map stop, and two concurrent
controllers: BP cycles at first-4014 +16/+20 s and one judge
stop at chart 21800 ms — after both BP cycles and after the
14538 sample-13 hit, so the ~8 s judge freeze measured in
`sev7surv1` lands after every pre-judge witness instead of
jumping the chart past 14538 as a 10500 stop would):

```sh
bash scripts/worktree-setup.sh --slot auto
bash scripts/rig-setup.sh probe
mv ~/scratch/run-full-di/*.dmp ~/scratch/run-full-di/*.log ~/scratch/verify-bonus-c272a9/stale-dump-removed/
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode bp --offsets 16,20 --out-dir ~/scratch/verify-bonus-c272a9/verify1 --drive-log ~/scratch/verify-bonus-c272a9/verify1/drive.log --marker-timeout 360 > ~/scratch/verify-bonus-c272a9/verify1-bp-controller.log 2>&1 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE DISPLAY=:160 WINEPREFIX=$HOME/scratch/wine-prefix-ko python3 scripts/rig-stopped-cycles.py --mode judge --offsets 21800 --out-dir ~/scratch/verify-bonus-c272a9/verify1 --drive-log ~/scratch/verify-bonus-c272a9/verify1/drive.log --marker-timeout 360 > ~/scratch/verify-bonus-c272a9/verify1-judge-controller.log 2>&1 &
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XDG_SESSION_TYPE WINEPREFIX=$HOME/scratch/wine-prefix-ko RIG_WINE_EXE=$HOME/scratch/run-full-di/OTwo.exe bash scripts/rig-wine-run.sh ~/scratch/verify-bonus-c272a9/verify1 --display :160 --target playing --music-id 100 --wire-tap --playing-wire-mash-key s,d,f,space,j,k,l --playing-wire-mash-interval-ms 50 --playing-wire-mash-seconds 60 --playing-wire-mash-hold-ms 80 --playing-wire-mash-di --playing-wire-mash-di-chart $HOME/scratch/verify-bonus-c272a9/o2ma100-l2-holds-0-27000.txt --di-interposer --di-interposer-log
```

Pack: status FAILED on the Loading badge signature only
(`warm=0.157 badge=0.001`, label only); manifest/audio/cite
PASS on re-verify (`run-manifest.sh verify` exit 0 after the
boot). Manifest file sha256 `6abb5832...`, provenance
`5d9b03b9...`, drive `c685eb54...`, wire `c4473f39...`, load
log `8d9257b1...`, feed `ad9714c5...`, DLL `3ee15cb8...`,
audio `8b8755b3...`, stopped-reads.log `866ea1f6...`, judge
cycle `f27a877d...`, BP cycles `13ba1dc1...` / `98dee387...`,
citation `c9d5d4e6...`, controller logs `8a63ca40...` (BP) /
`23d183df...` (judge) (scratch root); seed 2921731073;
manifest `build` `9ac15c687098153d376d930be2722ef4d629f8ad`.
Drive reached waiting; both controllers exit 0.

Starter mechanism (same boot): receipt `1797078361982`, then
`inject di-feed wrote ... epoch_ms=1797078363666
epoch_source=starter starter_stamp_ms=107212729
clock_offset_ms=1796971148937
starter_implied_unix_ms=1797078361666 lead_in_ms=2000
entries=186` — receipt minus starter-implied is 316 ms, so
the epoch is the starter path, not a cue fallback. First
stamp cross-check: `feed first stamp_ms=107218191
target_ms=1797078367128` (target minus stamp equals the
anchor offset exactly); the judge stop reads the latched
word `[G+0x834] = 107214729 = starter(107212729) + 2000`
exactly, so the first stamp sits at latched + 3462 ms
exactly (this chart's first event is the hold head).

Witnesses, in order:

1. Key byte 2: guest 3003 (wire tap, len 128): result 0,
   seat 1, title `WINEJOIN`, music 100, arena 0, **key byte
   2** (offset 21), game_mode 0, difficulty 2, speed 1. The
   judge stop's map sub-read also finds the byte at
   `0x7789e4` = 2. PASS.
2. MAP-OK slots (judge-stop sub-read; no first-4014 map stop
   this boot): manager `[0x768124]` `0x18f1720` vtable
   `0x64cd40` PASS, D=`0x18f8650`, mode 6, flags `0x8300`,
   map pointer `0x67ebb0`; table slots 1-7 are the loader
   defaults `[31, 32, 33, 57, 36, 37, 38]`, lane map bytes at
   DIK `1f 20 21 39 24 25 26` are `[1, 2, 3, 4, 5, 6, 7]`,
   `table_defaults_match=True`, `dropped_diks=[]`,
   `map_mismatches=[]`. PASS.
3. Feed loaded (starter epoch above): PASS. `feed loaded
   count=186 origin_ms=1797078367128` (= epoch + 3462),
   loaded at unix `1797078362449`, inside the
   starter-to-latch window.
4. Drained>0: PASS. 88 `drained=` lines, 186 records total
   (every entry); first `drained=1 poll=3` at the origin
   (the 3462 hold head). A drained=16/poll=89-94 backlog
   flush follows the judge freeze.
5. Life deviation + nonzero score: PASS. 26 life-kind 4014
   ticks, no 4016: life `1000`x12, then 941, 942, 945, 951,
   954, 926, 867, 871, 874, 846, 788, 792 (tick 25 reads
   795 on resume after the judge freeze; tick 26 life 0 is
   the pack-stop frame). Score is 0 through tick 6 and
   first nonzero at tick 7 (200, the hold head), rising to
   1200 at tick 12 and 8120 at the judge stop. Against the
   unattended curve (life drains to 0 with score and Bonus
   stuck at 0, every prior 147 boot) the feed registers
   judged hits from the first head.
6. Long-note Bonus word nonzero: **PASS**. Wire trailing
   Bonus word (4014 builder `DAT_0077ee58`): 0 at ticks
   1-6 (chart ~-1694..3318), then **160 / 340 / 510 / 680 /
   860 / 1020** at ticks 7-12 (chart ~4319..9331), then
   plateau **1020** at every remaining tick. The rise sits
   exactly inside the one held span (head 3462, tail 9231)
   and stops at the tail. Memory agrees: `bonus_word
   [0x77ee58]=1020` at BP+16 s, BP+20 s, and the judge stop
   (score word 8120 there, so the cluster is live). Ring:
   slot 0 is lane 6 press at dt **3462**, slot 9 is lane 6
   release at dt **9231** — the head-to-tail hold reached
   the ring producer/judge at its chart times, head/tail
   79/79 (`JUDGE-RING-CONSUMED`, 79 plausible events,
   consumer queue 0, judge selector 0, gate bytes
   mode33/arm_e6/arm_ee86 = 5/0/3). The mode-byte candidate
   at `G+0x3673` reads 0 at the judge stop (the mode-6 `+10`
   exemption gate of `FUN_00541620` is off there); the
   accumulator candidate at `G+0x3978` reads 1523996341,
   not a plausible small counter at this stop, so that
   candidate address is not priced by this boot.
7. Slot-13 energy: **OPEN** (audio-energy sub-witness
   only). Offline fact above: this chart has no sample-13
   hit in 18..27 s to energize. Its one hit (lane 5,
   14538 ms) is judged: ring slot 38 is lane 5 press at dt
   14540 (+2 ms) and the tick-17->18 score step spans it.
   Template search (normalized sliding correlation, mono
   48 kHz, sample `[WAV013]organ1 #006` 0.363 s): whole-file
   best **0.3364** at wav 51.803 s; best inside the
   started_at-aligned chart 18-27 window **0.0920**. Controls
   for strikes that did sound on this chart are no higher
   (sample 1 section at 5538: whole best 0.3267; sample 12
   organ at 14077: 0.2423, peaking at the same wav 51.803;
   sample 6 kick: 0.5770), so the prior lanes' 0.45 sounding
   threshold does not separate this hit from its controls
   in this mix. The audio-energy reading therefore neither
   confirms nor refutes the strike; the ring press is the
   registration witness, and the 18-27 form of this
   witness is inapplicable to `o2ma100` level 2.
8. BP words at +16/+20 s (0x77ee50 cluster, BP controller):
   +16 s cluster `[6685626, 101, 1020, 13, 3980, 0, 0, 0]`,
   `BP_L 0x77ee6c = 0`, `BP_R 0x791c7c = 0` (BP-ZERO);
   +20 s cluster `[6685546, 101, 1020, 15, 5950, 0, 0, 1]`,
   `BP_L = 1` (u32 bits; f32 1.4e-45, i.e. ~0 as a gauge
   value), `BP_R = 0` (BP-NONZERO by the controller's
   u32-nonzero rule). Word 0's low u16 tracks wire life
   at the same ticks (954 at tick 17, 874 at tick 21) and
   word 2/word 4 are the Bonus/score words above, so the
   cluster was live at both cycles; the only transition
   is word 7 `0 -> 1` between +16 s and +20 s, with no
   gauge-scale value at either cycle. Reported raw; no
   shell BP field is claimed from the `0 -> 1` step.

Verdict: **the long-note Bonus word is confirmed live —
a duration-aware head-to-tail hold on the starter epoch
moves `DAT_0077ee58` 0 -> 1020 during the span, plateaus at
the tail, and the ring carries the lane-6 press/release at
exactly 3462/9231 ms.** This closes the Bonus half that
`sev7surv1` (80 ms holds, Bonus 0) and the two planet-gated
`hold100` boots left open, on the same 7-key/starter recipe.
Slot-13 audio energy stays OPEN as a measurement (no
sample-13 strike exists in the instructed 18-27 window on
this chart, and the one real strike's template peak does
not clear the prior threshold against its own controls;
its ring press at +2 ms is recorded above). Pack status
FAILED is the Loading badge label only.

Next step, exact: none for the Bonus word on this recipe.
For slot-13 audio energy, rerun the template fit on a chart
that carries a sample-13 strike in the window being tested
(the `o2ma147` 20.70/20.85/21.00 triple) under the same
7-key/starter/duration-aware recipe — `o2ma147` level 2 has
no hold heads, so that boot prices the pan/strike arm only
and cannot move the Bonus word there.

## Boot-failure ledger (verify-bonus follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Loading gate pixel miss (100, 7-key badge form) | 1 | 0 (label only) | verify1 drive.log (stage loading FAILED, `warm=0.157 badge=0.001`; wire/judge/BP witnesses unaffected) + manifest `6abb5832...` |
| Slot-13 audio template below prior threshold (controls alike) | 1 | 1 substantive analysis (`verify1` audio; ring press at 14540 recorded, template best 0.3364 whole / 0.0920 in aligned 18-27, controls 0.24-0.58) | analysis/nc via FFT normalized correlation over pack-mono48 (scratch) + chart probe (scratch-only bin, deleted) |
| Stale crash-report box covers board (pre-paint) | 0 this boot (root-caused for hold100-1/2, files moved pre-boot) | 0 | `~/scratch/verify-bonus-c272a9/stale-dump-removed/` (dump sha256 `cd085f9a...`) + hold100-1/2 drive logs above |

## Script changes in this lane (verify-bonus follow-up)

None committed. No repo code, script, or curve file changed:
the pack uses the committed `di-chart-schedule --holds`,
the committed controllers (BP + judge modes as landed), and
the committed `create_room` key byte 2. A temporary offline
chart/sample probe bin and the FFT template analysis stayed
in scratch and were deleted/not committed. Suites unchanged
(consumed as-is): the stopped-cycles and wire-mash guards
were not re-run for a docs-only lane; pack manifest/audio/
cite re-verify PASS after the boot (above).

Scratch-only (not committed): the `verify1` pack, both
controller logs, the regenerated schedule, the extracted
sample-13 ogg and analysis wavs/correlation array, and the
moved stale dump pair under
`~/scratch/verify-bonus-c272a9/`. No copyrighted bytes are
committed.

## Follow-up 2026-12-12 (tut-bank lane) — bank+0x134 CONFIRMED per page (entry/page2/page3)

Base `4fdc5cc0` (descends from `4d6afb38`); lane commit
`22d96caf` (direct tick chain in the stopped-cycles
controller, below) plus a one-line scan-screen correction
after the boot. One substantive boot spent (`leg1-bankid1`;
Tutorial reached, reads taken); no pre-Tutorial failures.
Pins: exe
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Memoryer pid 808886 epoch 1797036600 (`rig-setup.sh probe`
all PASS before the boot), Wine 11.23, slot1 claimed
(`scripts/worktree-setup.sh --slot auto`). The exe is the
tutswap copy `~/scratch/run-full-tutswap/OTwo.exe`; its
`Music/Tutorial.ojm` sha256
`9aacee89b17be4238a813efd087d83af9e8fdcdbad94f87b95f318cb3f1902bc`
is the recorded swapped copy from Leg 1 above (mode-3
entries 2/3 swapped whole; slot 2 holds the `bgsplit-03`
body, slot 3 holds `bgsplit-02`). Pack in
`~/scratch/tut-bank-4be8c1/leg1-bankid1/` (git-ignored; no
copyrighted bytes committed, no pack bytes changed). Attach
used the Wine pid from `wine tasklist` (wpid 304), never the
unix pid (error-87 rule, follow-up above).

Statics pulled this lane (REA, Ghidra 12.2, exe `83a04541…`;
own words, no code reproduced): the tick `FUN_004f19e0`
(file `0xf19e0`, batch `ev_449a33600ad114a36ecb2954ae049c79cdf245baae2da5633e81a50ca01035fe`,
assembly `ev_4c79b17b2b5eb94f8e2587ac3d9e3765bc89b76992985c10d55f8121aa5a2f9a`)
carries its page word at this+0x8CC, the 1000 ms latch flag
at +0x8D0 and its stamp at +0x8D4, and float page deadlines
at +0x898; at a deadline it arms the latch, calls the page
setter with 0, increments +0x8CC, and after the latch calls
it with the new page. The player comes from
[[this+0x914]+0x58] (getter `FUN_0050dd90` returns
[ecx+0x58]). The setter `FUN_0042f870` (file `0x2f870`,
assembly `ev_a74c9fe8dde85e18d1bc503dd0eebef4860972578d4bc49a6f088c53fe1249ef`)
stores the page at player+0x164 clamped by player+0x148,
takes the kind-1 bank at player+4 (`FUN_0042fe40`), and
calls `FUN_0041e0f0(page−1)` on that bank (assembly
ev_4418cdf249f0b5c24da5f51d6134827ccdb24ee0fdea8752c63e2cf9d2edf05e),
which writes bank+0x134 only when the zero-based index is
below the bank count (u16 at bank+0x11C). The current-state
pointer is [P+0xf6c] in the dispatcher `FUN_00477990`, whose
tutorial case allocates 0x91c bytes and constructs
`CStateTutorial` (ctor `FUN_004f07f0`, vftable label
0x64b488; callers `ev_84c945ac3f97f30625c19f65e89b32e643b562aa945b14c730d3eb7c894a8738`,
ctor `ev_215798042d451b94282c3eba294c20ba058af56866b2e66e2490b21475abf000`);
entry is `FUN_004f0950` (file `0xf0950`, assembly
ev_ee34a7a8bc1a55e54a3d6a8e2ee3b1fa8ad956b12d8d832317008264d745a9f9).
So the read chain is: [0x762b44] → P, [P+0xf6c] → state,
player = [[state+0x914]+0x58], bank = [player+4], sel =
bank+0x134. The inherited [state+0x518] pair is not this
chain (it read (0,0) again in every cycle below and is
reported only for continuity).

Boot (`leg1-bankid1`; manual pack-shaped shape after the
rig-next `leg1_run.sh`, tutswap exe, rig-run-started
`:165`, drive held by `rig-run stop` until the controller
finished; offsets from the room-firststep click line, the
tutorial-entry stimulus, not the +48 s capture):

```sh
bash scripts/worktree-setup.sh --slot auto
DISPLAY=:165 WINEPREFIX=$HOME/scratch/wine-prefix-ko \
  python3 scripts/rig-stopped-cycles.py --mode tutorial \
  --marker "inject send-click room-firststep" \
  --out-dir ~/scratch/tut-bank-4be8c1/leg1-bankid1 \
  --drive-log ~/scratch/tut-bank-4be8c1/leg1-bankid1/drive.log \
  --offsets 4,38,72
# drive + boot + packaging: ~/scratch/tut-bank-4be8c1/leg1_run_bankid.sh
```

Drive: FIRSTSTEP clicks 20:58:50 / 20:58:52, tutorial guard
pass `white=0.333` at the +48 s capture (20:59:40), drive
done reached planet,channel,room,musicshop,tutorial.
Pack: status FAILED on the controller verdict count only
(cycle 1 rule below); manifest/audio/cite PASS
(`run-manifest.sh verify` re-run exit 0 after the boot).
Manifest file sha256 `8c57c8f9…`, provenance `6b2ceaef…`,
drive `fa64539b…`, stopped-reads `b51f8a55…`, cycle logs
`e69df448…` / `29a790e9…` / `4ad178c6…`, controller log
`f5be17b4…`, citation `e9446e6a…`, tutorial.png `3f3534e3…`,
audio wav `2979d6a5…`, audio manifest `40575ead…`; build
`22d96caf…`. Common to all cycles: P `0x18fad20`, state
`0x63c00f8` (stored vptr read live `0x64b49c`), mode byte
`0x77cd33` = 5, player `0x631ac28` (kind word low u16 1),
bank `0x64da3e0`, bank+0x11C count16 13, player+0x148 13,
deadlines (s) at state+0x898
`[5.0, 32.6, 59.0, 71.0, 92.6, 109.4, 126.2, 150.2, 162.2, 181.4, 193.4, 210.2, 227.0]`.

| Cycle (offset) | tick page +0x8CC | latch | player page +0x164 | bank+0x134 sel | controller verdict |
|---|---|---|---|---|---|
| 1 (+4 s, entry) | 0 | 0 | 0 | **0** | VERDICT-BANK INCONSISTENT (rule requires page ≥ 1) |
| 2 (+38 s) | 2 | 0 | 2 | **1** | TICK-CONSISTENT / VERDICT-BANK CONSISTENT |
| 3 (+72 s) | 3 | 0 | 3 | **2** | TICK-CONSISTENT / VERDICT-BANK CONSISTENT |

Cycle 1 raw shape: the tick page word still reads 0 at
entry+4 s (deadline[0] = 5.0 s not yet crossed at the read),
player page 0, and the bank word already 0. By the tick
assembly that is the entry shape: the deadline arm selects
page 0 (bank word untouched by the −1 arm), increments the
tick page to 1, and the latch arm then selects page 1 with
sel 0. So sel = 0 is the entry record at both the pre-ad-
vance and page-1 reads; the controller rule (page ≥ 1)
flags cycle 1 inconsistent on shape only. Cycles 2/3 land
inside their deadline windows (deadline[1] 32.6 + 1 s latch
< 38 s; deadline[2] 59.0 + 1 s < 72 s < deadline[3] 71.0
chart-s at the read) with sel = page − 1 exactly.

Verdict: **CONFIRMED — the stopped-state bank word reads
0 at entry, 1 at page 2, and 2 at page 3 (sel = page − 1,
with the entry read in its pre-first-advance shape), on
the tutswap copy.** Paired with the Leg 1 audio identity
(entry segment = record 1, corr 0.9914; post-page-2 segment
= the swapped-in slot-2 body `bgsplit-03`, corr
0.9935/0.9918/0.9947), slot identity is closed for entry
and page 2: the exe plays bank slot index sel, and in this
copy slot 1 (zero-based) carries `bgsplit-03`. Page 3's
slot (index 2, swapped-in `bgsplit-02`) is confirmed as
the bank word only; its PCM was not separately
fingerprinted. This closes the stopped-state half left
OPEN in Leg 1 and in the rig-next follow-up above; the
[+0x518] indirection stays refuted as the read path (read
(0,0,6,0) at every cycle with the tutorial screen up).
Next step: none for the bank word. Pages 4–12 follow the
same pinned slot rule (deadlines read above); a page-3
audio fingerprint is the only residual, and only if a
capture contradiction reopens it.

## Boot-failure ledger (tut-bank follow-up)

| Mode | Count | Attempts | Evidence |
|---|---|---|---|
| Tutorial guard flake | 0 | 0 | guard passed first capture (`white=0.333`, drive.log) |
| Controller verdict shape miss at entry page 0 | 1 | 1 substantive (`leg1-bankid1` cycle 1; raw sel=0 values are the entry shape, cycles 2/3 consistent) | stopped-reads.log cycle 1 (`page8cc=0 … sel=0`) vs cycles 2/3 (`TICK-CONSISTENT`) |

## Script changes in this lane (tut-bank follow-up)

- `scripts/rig-stopped-cycles.py`: `tutorial_cycle` also
  probes the direct tick chain on [P+0xf6c] (tick page
  +0x8CC, latch +0x8D0, deadlines +0x898, mode byte
  0x77cd33, player [[+0x914]+0x58], bank [player+4],
  bank+0x134/+0x11C, player+0x148/+0x164) with a screened
  P-vector/slot candidate scan as fallback in the same
  stop; VERDICT-BANK reported beside the inherited
  VERDICT. Post-boot one-line correction: scan screen
  accepts the live-stored vptr 0x64b49c. Seam guards:
  `test_tutorial_direct_tick_chain_matches_the_slot_rule`
  and `test_tutorial_hold_window_keeps_the_previous_sel`
  (26 PASS total). No Rust files changed.
- No drive/boot script changed in the repo: the boot used
  the committed `wine-scene.py` tutorial target and the
  scratch runner below.

Scratch-only (not committed): the `leg1-bankid1` pack and
`leg1_run_bankid.sh` under `~/scratch/tut-bank-4be8c1/`.
No copyrighted bytes are committed.
