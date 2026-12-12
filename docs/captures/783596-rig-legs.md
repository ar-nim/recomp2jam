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
