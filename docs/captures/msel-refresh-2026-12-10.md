# MUSIC SELECT reference refresh (2026-12-10, #1319)

Fresh exe capture of the paired-shots-v3 `music-select` scene (Waiting room,
guest alone after host stop, song panel closed — not the song-list dialog),
boot+screenshot only via the Wine kit (`rig-run.sh` + `wine-scene.py
--target waiting`, SendInput clicks, XTEST park, ffmpeg x11grab 800x600).
No winedbg, no memory reads. Null sink only; stopped by pidfile.

- PNG (machine-local, not committed):
  `~/scratch/msel-refresh/music-select-exe.png`,
  sha256 `b92a7f4088be960362ccf037c3aa3c782b31095a842dc77954ac79a96f861f39`
- Exe sha256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b` (7.55)
- Manifest + findings: `~/scratch/msel-refresh/manifest.md` /
  `~/scratch/msel-refresh/findings.md`; leg pack `~/scratch/msel-refresh/exe-leg/`

Structural SSIM (`scripts/check-scene-parity.py`, blur-2 grayscale):

| pair | value |
|---|---|
| new vs Nov-23 reference | 0.999922 |
| new vs ours (`musicselect-native`) | 0.984825 |
| old vs ours (control) | 0.984619 |

Verdict: the exe scene did not drift (466 px differ by >10). The gate's
0.9846 gap is scenario-data delta in the synthetic `shots` fixture
(avatar/chat/room-title text), not reference age. Swapping this capture in
gives current provenance but does not clear the 0.99 bar; #1319 stays with
the shots fixture. Swap path:
`~/scratch/msel-refresh/music-select-exe.png` →
`~/scratch/paired-shots-v3/states/music-select/exe.png`.
