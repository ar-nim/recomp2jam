# Parity method: static-first

Owner ruling 2026-12-01. This is the fastest route to an identical client, and
the only one that can reach 100%: the exe's **code** is the spec, not its
pixels.

## Why pixels are not the oracle

Measured on 2026-12-01, not assumed:

- The exe's DirectDraw surface does not reach X under Xvfb (`MESA-EGL: DRI3
  error: Could not get DRI3 device`, `wined3d … llvmpipe`). A control on the
  same display captured Wine's own GDI window at mean luma 152.7 and the game
  at 0.0 at every sample. The oracle was, for a while, silently unavailable.
- A screenshot answers one question about one moment: "do these pixels
  match?". It cannot say **why**, cannot separate a scenario difference from a
  layout difference, and cannot cover a path nobody photographed. Four states
  are gated this way; seventeen frames exist; dozens of tickets wait on a rig.
- A decompiled function answers the whole question at once: fields, strides,
  constants, conditions and call order.

So: screenshots and rig runs are a **regression net**. They answer "did this
drift". They never answer "what is correct".

## The loop

1. **Name the behaviour** — one sentence, player-visible, e.g. "the note scan
   arms a note when its time has come and emits rating event code 1".
2. **Find the function.** The exe ships no PDB, so Ghidra shows `FUN_<VA>`.
   Locate it from what the repo already pins (file offsets in `docs/`), from a
   state vtable, or from xrefs. `list_procedures` / `search_procedures` explore
   the inventory; an absent entry does not prove absence (see REA's
   `procedure_not_found` remediation).
3. **Decompile in batches.** `batch_decompile` takes a list of addresses and
   returns one evidence id for the batch:

   ```
   mcp_call rea batch_decompile {"addresses": ["0x1760dc"], "detail": "complete"}
   ```

   **Address vs file offset.** The repo cites file offsets; Ghidra's base is
   `0x400000`, so `VA = file offset + 0x400000`. Passing a file offset resolves
   to the *containing* function — check `procedure.address` against the site you
   meant, and cite both (`file 0x1760dc` → `FUN_00575fa0`).
4. **Write the spec in your own words**, with what the code reads, in a row of
   `docs/parity-static-coverage.md` and (for a state with a lot of behaviour) a
   section in its `docs/` note. **Never paste pseudocode** (repo rule). Record:

   - field offsets, strides, counts (`+0x480 + lane*8`, `+0x42c + lane*0xc`);
   - constants and masks (`flags & 0xf0 == 0`, tier `0x10`);
   - call order and the condition for each branch;
   - what the function does **not** read — that is what makes a wire body
     tolerant (see `docs/codec-body-widths.md`);
   - the evidence id and the exe hash.
5. **Port it** under the `clean-code` and `rust-best-practices` skills. The code
   names the behaviour, not the offset: the offset lives in a comment on the
   constant, with the evidence id.
6. **Pin the extracted constants in unit tests** — one assertion per constant
   that a wrong port would break: the tier mask, the stride, the window edges.
   These tests need no game data and no display, so they run in CI.
7. **Guard the wiring** only where a live chain exists (`docs/live-path-reachability.md`):
   the test names the caller chain from boot, or states why the seam suffices.
8. **Then, optionally, the regression net**: if the state has a pinned frame,
   the scene-parity gate tells you whether the pixels moved. It does not tell
   you which is right; the spec does.

## What makes a lane "done"

- Every behaviour it claims cites a **decompiled read**: function, fields read,
  evidence id.
- Every constant it introduces has a test that fails under mutation.
- Mutations are **run and quoted**, never reasoned about. A guard that has
  never been seen red is not a guard (six false greens in one night proved it).
- A negative result is a result: "this cannot be settled statically; next
  evidence step is X" is an acceptable report and beats a guessed port.

## Anti-patterns (each one cost real time)

| anti-pattern | what it looks like |
|---|---|
| pixel tuning | nudging a constant until SSIM rises; the number moves, the cause is unknown |
| scenario drift | comparing two different rooms, or a dressed avatar against a bare mannequin |
| tautological guard | the test stages the thing it then asserts, so the production path can be deleted and it stays green |
| reasoned mutation | "restoring the defect would fail" — no it would not, until you run it |
| one-capture width | a wire body pinned as exact length from a single capture (#1183) |
| rebuilt detector | a lane adds machinery for a check that already exists |
| mislabelled reference | a pinned frame whose name lies; see `docs/parity/scene-parity-gate.md` |

## Measuring progress

Static coverage is countable: per state, the functions that carry player-visible
behaviour, and whether each is specced with an evidence id, ported, and pinned
by tests. That ledger is `docs/parity-static-coverage.md`. A state is "done"
when its row is complete — not when its frame looks right.

## Working directory rule (learned 2026-12-01)

A lane works in its OWN worktree (`scripts/worktree-setup.sh --slot auto`).
Never in the main checkout: three lanes took the main checkout this session,
one commit swept two lanes' files together, and a `git checkout main` by the
reviewer would have silently destroyed whichever lane had uncommitted edits.
If the main checkout is on a `lane/*` branch, that is a fault: report it, do
not commit around it.

## Before a lane reports (owner speed ruling 2026-12-02)

Run `scripts/accept-lane.sh --base main --mutation "<command that must go red>"`.
It is the review, executable. It checks: every touched crate passes and no
suite is empty; `pin-audit` finds no tautology, documentation-only pin or
missing evidence; production changes come with a new test; and your mutation
actually **fails**. A lane that cannot make it exit 0 is not done — fix the
branch, do not hand the reviewer a claim.

Ten lanes reported this session; five claims did not survive. Every one of
them is a check in that script. Running it locally is the difference between
one round trip and none.

## Wave pipeline (owner caps: 4 lanes, gate every wave)

With concurrency and verification fixed, the remaining speed comes from making
each lane count:

1. **A lane covers a state or a state-pair, not one function.** The cap is on
   concurrency, not scope; a lane that ports three behaviours costs one review.
2. **Briefs carry addresses, not directions.** Before dispatch, the integrator
   batch-decompiles the wave's starting functions and puts the `file 0x…` →
   `FUN_…` + evidence id in the brief. A lane that has to hunt for its entry
   point burns half its window on search.
3. **Slots never idle.** The next lane spawns the moment one lands; a wave is
   not a barrier except for `land-lane.sh --verify`.
4. **Zero round trips.** `accept-lane.sh` must be green before a lane reports;
   a rejected lane costs another whole lane.

## What CI proves, and what only the RE loop can prove

CI has no exe, no game data and no REA. That is by design, not a gap.

| question | answered by | where |
|---|---|---|
| What does 7.55 actually do? | decompiled code + evidence id | **local RE loop** (REA + this session) |
| Does our port still do it? | the guards those answers produced | **CI**: unit pins, script tests, hidden arm |
| Is a pin real, or a tautology? | `pin-audit` ratchet | **CI** |
| Does a ledger row still carry its evidence? | `check-parity-ledger` ratchet | **CI** |
| Does the screen match the exe's frame? | scene parity, when the frames exist | local (CI skips: no frames) |

Both ratchets baselined today's debt (`scripts/pin-audit-baseline.txt`,
`scripts/parity-ledger-baseline.txt`) and fail on anything **new**. When the
reverse-engineering phase ends, the ledger is the record that survives: each
row names its exe site, the fields it reads and an evidence id, and CI keeps
that true without ever needing the binary.

## The rendered oracle (2026-12-08)

Statics pin behavior; the rendered oracle proves the COMPOSITION.
The two failure modes it exists to catch: correct parts integrated
wrong (z-order, staging order, record selection), and invented art
passing blurred structural metrics.

The recipe (each step was learned by a failure):

1. **State-matched captures or nothing.** A reference frame and our
   frame must show the SAME state: same chart (the REAL o2ma757 Hard
   chart, not a scripted fixture — the fixture leaves MISS 0 and a
   full life bar where the exe's all-miss capture drains to 0), same
   room state (the venue is the ROOM's arena-stage word, not the
   chart's), same input outcomes (an all-miss capture compares
   against a no-input walk), same instant class (a flat diff across
   a wide instant sweep means the residual is structural — the
   alignment is done).
2. **Native 800x600 only**, per-region numbers (the 4x3 grid),
   baseline-delta gating: a region may only move DOWN; an
   intentional honest-gap raise carries its reason in the baseline
   file.
3. **View the pair.** Every acceptance includes crops the reviewer
   opens; numbers localise, eyes identify.
4. **Never trust a bare `target/debug` binary in the main checkout**
   (the `.cargo` target redirect leaves stale binaries that look
   current — a 4-day-old binary produced a phantom 63% regression
   and a five-worktree bisect; resolve via `cargo metadata`).
5. **The oracle covers what it covers.** Cells at parity in the
   captured state say nothing about hover/dialog/transition states —
   an unreproduced owner symptom (B2) is a capture-coverage gap, not
   a refutation.

References live machine-local (`~/scratch/references-o2jam/<scene>/`),
never in the repo (copyrighted bytes). The compare:
`scripts/check-rendered-compare.py` (gate quick+full).
