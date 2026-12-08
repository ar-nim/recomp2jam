# Agent habits

Four traps cost real work in one campaign (2026-11-30). Each is cheap to
avoid once named. They live here rather than in `AGENTS.md` because that
file carries pointers, not lore.

## Cite a function by its `0x` offset

This is the repo's convention, not a gate rule: every pin names a
function as "the function at `0x4441f0`, file `0x441f0`", so a reader can
find it without decoding a name. The cited-hash gate used to fail on
`FUN_004441f0` and on a wire body written as hex, which cost four
refusals in one night; it now skips those shapes (#1190), so this is
about precision and consistency, not survival.

A real commit sha is still the way to cite a commit, and a real stale sha
still fails the gate.

## Never write `pkill -f` with a literal pattern

`pgrep -f` and `pkill -f` match the whole command line, and the shell
running the command has that pattern in its own command line.

Use the repo's stop commands (`scripts/rig-run.sh stop`), a pid file, or
a bracket class that cannot match itself: `pkill -f 'Xvfb :19[2]'`.
`scripts/check-shell-patterns.sh` fails the quick gate arm on the literal
form.

Incident: `pkill -f 'Xvfb :192'` killed the invoking shell mid-write
three times, once destroying a ledger entry.

## Never truncate a search whose completeness you rely on

`grep ... | head -8` answers "what are the first eight", not "what are
all". An absence claim from a truncated list is a false fact.

Print the count, or drop the pipe. When the output is large, filter by
what you are proving rather than by line count.

Incident: a truncated list hid two production call sites and produced
"the live session never loads a chart" — a false root cause that nearly
reached a delegated brief.

## Release a data slot with `scripts/worktree-release.sh`

Run it from inside the worktree. `install_data_pool_unlink_worktree` only
removes symlinks; it does not release the claim, so the slot stays
claimed by a directory that no longer exists and the next setup refuses
at four.

If a claim is already stale, delete the claim only after checking the
recorded owner directory is gone.

Incident: three stale claims blocked a setup, and the worktree it was
preparing had no `install-root` at all.

## A port needs a production caller: run the reachability audit

A seam test can call a function that no game path reaches. The eight sheet
arms from #1209 passed their guards while `sheet_controls` had no production
caller (#1213). Run the audit before calling any port reachable:

The EXE read stays the reason those arms are OPEN, not the audit's opinion.
In 7.55 (sha256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`),
the GiftView control function at file `0x5a430` / `FUN_0045a430` dispatches on
the pressed code: OK closes with event `(100, 0)` and queues `(0x12, 0xc)`;
GO_TO_GIFT_BOX navigates only when the gift box is not already open; LEFT and
RIGHT wrap the page word at `+0x184` by the count at `+0x180`, then call the
row and pager refresh functions at files `0x5a620` and `0x5ad30`. RIGHT also
checks the gift-row run before stepping. Batch evidence:
`ev_9980850f2e0dbf20080e6f12b3ad0c70fea49e686707f1432d3e7e1d6e258b03`.
Our seam models match those arms, but no live caller reaches them, so the
next evidence step is a qualified mount frame for each parked sheet.

    python3 scripts/reachability-audit.py

It lists every production `pub fn` under `crates/o2jam-shell/src` with no
non-test caller, groups the rows by module and prints a count. `#[cfg(test)]`
callers never count. Trait impls, `#[must_use] const fn` field accessors whose
body only reads `self.field`, and items explicitly named by `pub use` are
excluded in the script; other paths and imports resolve the caller.

`scripts/reachability-baseline.txt` records today's orphans as **OPEN work**,
not accepted ports. The audit fails on a new orphan and prints `RESOLVED`
when a baselined function gains a caller. The quick gate arm runs it. A new
port must either have a real caller or stay in the baseline with its next
evidence step. The fixture
`scripts/tests/fixtures/reachability/new-orphan-root/` proves that a new
orphan exits 1. The Rust guard
`new_orphan_fails_the_reachability_audit` proves the same through the shared
mutation helper.

## Tool baseline (owner rule, 2026-12-02)

Scripts use only what is already installed. Do not add a dependency.

| need | use |
|---|---|
| arithmetic | `awk 'BEGIN{...}'` or `awk '{s+=$1} END {print s+0}'` |
| JSON | `gh … --jq` or a `python3` one-liner |
| columns/CSV | `paste`, `awk` |
| screenshots | `ffmpeg -f x11grab`, or ImageMagick `import`/`convert`/`magick` |
| HTTP/socket probe | `python3` |

Known absent, so never write them: `bc`, `yq`, `pv`, `socat`, `xmllint`,
`xpath`, `xmlstarlet`, `rsync`, `xwd`. Each was wanted once; `bc` silently
summed to 0 and made a landing script refuse a clean suite of 1793 tests.
`scripts/tests/test_script_tool_baseline.py` fails the gate if one reappears.

## A close comment needs `## State:` before `## Guards`

`scripts/check-guard-evidence.sh --close-gate` splits each guard record on tabs
and reads `state`, `guard`, `annotation`, `tier`. With no `## State:` heading the
state field is empty, and because a tab is whitespace, bash's `read` drops the
empty leading field: every record shifts one column, the guard name becomes the
annotation, and the gate fails with "no test found under crates (ambiguity:
unknown guard name)" for a guard that exists.

I hit this twice on 2026-12-02 (#1208, #1211) and both times the message pointed
at the wrong problem. Write the heading first:

    ## State: waiting, room and channel

    ## Guards

    - `bare_test_name` — tier 3 live chain: `main.rs::run_play` -> ...

Two more rules that cost time the same day: a truncated evidence id in a comment
(`ev_9fc9e96f…`) reads as a stale commit to the cited-hash gate, so cite the
coverage row instead; and every tier 2/3 chain symbol must be a real declaration,
which the gate now enforces, so read the tokens back before posting.

## A mutation script that restores with `mv` poisons the next run

Cargo decides freshness by mtime. A restore that moves the original file back
keeps its OLD mtime, which is earlier than the binary built from the mutant, so
cargo keeps running the mutant binary. Every test after that mutation runs
against code that is no longer in the tree, and a good guard looks broken.

Seen on 2026-12-02 in the `redial` lane: the two-mode dial guard failed 3 of 3
runs because the restored `attempt.rs` was older than the mutant binary, and the
mutant dialled `127.0.0.1:1`. The failure message looked like a production bug.

Rules for every mutation script:

- restore with `git checkout -- <file>` (mtime becomes now), or `touch` the
  restored file inside the EXIT trap;
- after restoring, run `cargo test --no-run` once so the next caller compiles
  from the current source;
- print the restore and the rebuild, so a reader can see both happened.

## One shared mutation helper

`scripts/mutate.sh` is the only mutation script to write or run:

    scripts/mutate.sh --file <path> --from <text> --to <text> \
        --test <full::test::path> [--test <full::test::path> ...]

It refuses a dirty tree, an untracked file, or a `--from` that does not occur
exactly once. It makes one replacement, then runs each named test through
`scripts/t.sh` and requires every test to fail. A guard that stays green is a
MUTATION NOT RED, not a successful mutation.

An EXIT trap always restores with `git checkout -- <file>`, touches the file,
rebuilds with `cargo test --no-run`, and verifies `git status --porcelain` is
empty. It prints the exact test command, the restore, the touch, and the
rebuild. A tree that was dirty before the run, or is dirty after restore, is a
REFUSAL.

Exit codes: `101` = MUTATION RED (non-zero so `scripts/accept-lane.sh` sees the
red), `1` = MUTATION NOT RED, `2` = preflight REFUSAL, `3` = a named test did
not run, `4` = restore or rebuild failed. `mutate.sh` never returns `0` for a
mutation; a reported `0` means the helper did not complete the contract.

`scripts/t.sh <full::test::path>` runs exactly that test:

    cargo test --workspace --all-targets -- --exact <full::test::path> --nocapture

It sums the libtest result lines and refuses a run with zero tests (`ok. 0
passed` is never a pass). Exit `0` means the named test ran and passed; `3`
means no test ran; `4` means cargo failed without a test result; `101` means
the named test ran and failed. Always pass the full path printed by
`cargo test -- --list`, not a bare function name.

Lane-specific mutation scripts are superseded. `scripts/mutate-paint-census-open-row.sh`
and the copy in any lane are no longer the pattern to follow; call the shared
helper with the guard's full test path. `scripts/tests/test_mutate_helper.py`
pins the five outcomes (red, ambiguous `--from`, missing test, green guard,
dirty tree) against a synthetic crate, so changing these contracts breaks a
fast script test instead of the next lane's guard.

## Measure a scene with the repo's metric, never with raw `compare`

`compare -metric SSIM` on the two PNGs is the wrong instrument. The scene gate
(`scripts/check-scene-parity.py::structural`) converts to grayscale and blurs
both images with a 2-px Gaussian before SSIM, because the owner ruled that glyph
raster is presentation, not behaviour. On 2026-12-02 the same pair read 0.0416
with `compare` and 0.9520 with the gate's function; I nearly rejected a correct
lane over the difference. Load the gate's function and use it.

Also: never run `compare -subimage-search` on two 800x600 frames. It is a
search, not a diff, and it does not finish.

## Fail-only-in-main triage order (retro S5, 2026-12-08)

When a test passes in a fresh worktree but fails in the main checkout,
the FIRST checks are `git show HEAD --stat` and `git status` — a stray
or swept commit is the most common cause (2026-12-08: a lane's patch
swept into a docs commit reded two shots legs; the data/env bisect
burned ~15 calls before `git show` found it). Only after the tree is
proven clean do data, env, or artifact-chase bisects.

## Memory scope taxonomy (retro S6, 2026-12-08)

Classify a memory's scope by its CONTENT's applicability, never by how
emphatic the directive was. Any lesson that references project entities
(exe, OTwo, lanes, gates, tickets) gets `project` (or `session`);
`everywhere` is only for entity-free content (pgrep self-match,
~/scratch vs /tmp). Same discipline everywhere: name the correct
external oracle first (exe captures, scope taxonomy), then validate —
never the nearest green internal proxy.

## Never invoke `target/debug/<bin>` directly in the main checkout (2026-12-08)

The main checkout's `.cargo/config.toml` redirects the target dir to
`~/scratch/cargo-target-lanes/main`; a stale `target/` from before the
redirect can sit beside it with days-old binaries that look current.
A "regression" hunted across five bisect worktrees turned out to be a
Dec-4 binary (60 GB of stale artifacts, since deleted). Resolve the
binary the way the gate does (`cargo metadata`'s target_directory) or
run `cargo run`; never trust a bare `target/debug` path in main.
