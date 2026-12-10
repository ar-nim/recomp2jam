# Parity-blocker rulings (2026-12-10)

The 2026-12-10 grill session settled every open blocker on the road to exe
parity. Six owner rulings, recorded here so the dispositions outlive the
session. Status: accepted.

## Rulings

1. **Music-select scene-parity (#1319): refresh the reference now.**
   The Nov-23 reference drifted from the current data state; the bimodal
   1.0/0.9846 measurements were context artifacts. Re-capture the exe frame
   with current data, re-pin, push the held batch (5 commits incl. the
   option.ini isolation) once green.

2. **Tutorial key judging (#1317): land per the owner's observation.**
   The lane's statics read no judge call in `FUN_004f19e0`, which
   contradicts the owner's play observation. The observation is the
   behavioral oracle; the fix lands now with the contradiction documented
   on the issue and a rig capture as the follow-up evidence step.

3. **Rig-blocked reads (#1303/#1305/#1308): deprioritized, statics-first.**
   Three stopped-state reads stay OPEN, each with a statics next-step;
   the rig recipe gets a focused main-agent session at the endgame, not
   lane attempts (three failed boots).

4. **The live parity harness is a byproduct, not a build item.** The
   contract's harness (execute the reference exe and the Rust binary on a
   smoke corpus; identical exit codes/stdout/side-effects/rendered) is
   satisfied BY the reimplementation itself: statics establish, ports
   literalize, captured-compare and the wire legs refute. No separate
   live-exe A/B tool is built; the harness exists when the
   reimplementation is correct. This defines "done" for the goal.

5. **Font-metric residuals (e8d01) are documented tolerances.** Modern
   rasterizer vs exe GDI leaves advance-width/pitch diffs (captions,
   digits, wallet). Each residual carries its reason in the rendered
   baseline and its owning issue; exe font-metric parity (GDI pitch
   tables as data) is an endgame workstream, not a per-lane blocker.

6. **Data slots: btrfs CoW makes slot copies cheap; add slots as needed.**
   Lane concurrency is capped by slot count, not disk. Direction of
   `worktree-setup` refresh stays main-checkout → slot (never lane →
   slot), and the gate snapshots install-root per run.

Also settled: **#1312 lightboard raise approved** (the +123px cell raise
lands with the e8d01-pitch reason in the baseline); **capture-dependent
items (#1309 theme-room, two-client wire family) are endgame captures** —
#1309 additionally gets a deeper statics attempt now (the applier case
table at `FUN_004ee600`/`FUN_004e7850`).

## Consequences

- The held batch (option.ini isolation, lane geometry #1315, options gate
  #1318, crash-flow guard #1316, writer-audit fixes #1313/#1314, gate
  repairs) unblocks the moment the music-select reference refresh lands.
- Issue hygiene: close #1315, #1318, #1314 with landed evidence; #1313
  keeps two genuinely-open statics (CH_Enter rest writer, MyRoom
  per-button mode args).
- `land-lane.sh` gains rollback-on-red (the merge-before-gate leak found
  during the session).
