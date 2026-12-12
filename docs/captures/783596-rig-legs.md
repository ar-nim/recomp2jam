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
