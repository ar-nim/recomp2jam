# Long-note combo digits: when 7.55 paints them (#1289)

Version pin: `OTwo.exe` 5,029,888 bytes, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
VA = file offset + `0x400000`. REA 6.10.1 / Ghidra 12.2. Own words; no
disassembly is reproduced.

The arm is inside `FUN_004e21c0` (VA `0x4e21c0`), reached from the
Playing draw method `FUN_004e8cf0` (VA `0x4e8cf7` dispatches on
`DAT_0077ee84`) through the two-player HUD painter `FUN_004e9030`:
`FUN_004e9030` builds a `0x2190`-byte `CPlayerInfo` snapshot with
`FUN_004e92a0` at VAs `0x4e9227`/`0x4e922c` and calls `FUN_004e21c0`
at VA `0x4e924a`, passing the game object, the staged image bank at
state `+0x53c`/`+0x6dc`, and the snapshot by value. The callee
declares `RET 0x219c`, which fixes the snapshot base at `[EBP+8]`;
snapshot field `+0x215A` is therefore `[EBP+0x2162]`.
Evidence: `ev_9837fb1acfcb30d1fbf9faa2a2c863e7b08a3b75961539c3599f810b4da71efd`,
`ev_45b0a94080de68881b08bdd61413b6fe57d211369f62b2fdf21fa5e9ec9e2bbd`,
`ev_0455a2be36dcecb44dea14bdf765519cc771a76c0aab1d157efe273a44773ad5`.

## What the arm does

- The bank is the four digit controls indexed `0x11..=0x14` (17–20),
  looked up through the staged handles at `param_2[slot]`. The scan at
  VA `0x4e234e` only admits controls whose current frame is 3
  (`FUN_004300f0()`, VA `0x4e238c`). The `Note_LongCombo` art stem is
  referenced only by the three art-staging twins `FUN_004e7850`,
  `FUN_004ee600`, `FUN_004f29c0` (`ev_6ddde060…`, `ev_57027513…`);
  no paint decision reads the caption art.
- **Show while a chain is alive.** VA `0x4e292b` scans the seven lanes'
  armed hold flags at `game + 0xb2c + lane*4` and sets the chain flag
  at VA `0x4e2947`. With it set, VA `0x4e295c` resolves the four
  controls and VA `0x4e2970` makes them visible with `FUN_0042f040(0)`.
- **Per-lane paint.** VA `0x4e2996` reads `game + 0x17fc + lane*4`;
  only those lanes may paint, and only when the control is visible.
  VA `0x4e2a04` loads the snapshot word at `+0x215A`; VA `0x4e2a1b`
  skips all painting when it is zero. Otherwise the painted value is
  `word − 1` (VAs `0x4e2a36`, `0x4e2a92`, `0x4e2ac5`, `0x4e2b56`)
  through `FUN_004e30f0`. There is no threshold except zero: a word
  of 1 paints digit `0`.
- **Hide after the chain, not at the strike.** With no armed lane,
  the branch at VA `0x4e2952` goes to VA `0x4e2b90`; a one-shot timer
  on `game + 0x1818` (1000 ms `0x3e8`, test VAs `0x4e2b9c`–`0x4e2bba`)
  hides the four controls at VA `0x4e2c08` with `FUN_0042f4f0()`.
- **Counter source.** This is not the plain note combo `+0x3972` /
  score `+0x2152`: a raw displacement sweep finds `+0x3972` only at
  the two resets VA `0x4de921`/`0x4de9cf`, the snapshot copy VA
  `0x4dffcc`, the hold-break reset VA `0x56ebd2`, and max tracking VAs
  `0x5706b2`/`0x5706dd` (`ev_0229ebc60bd…`). No paint path reads it.
  The painted snapshot word is the high half of the 32-bit hold-bonus
  accumulator at score `+0x2158` (game `+0x3978`), copied at VA
  `0x4e952b`; that accumulator's writers are the `+10`-per-tick helper
  `FUN_00541620` (VAs `0x541636`–`0x541659`, `ev_566d8e07e7…`), the
  setter `FUN_005414e0`, and the reset helpers `FUN_0053fad0` and
  `FUN_0053fd30` (`ev_819bbccc34…`). No separate 16-bit writer to
  score `+0x215A` exists in the image. OPEN: why the reference photo
  shows a large count is not settled statically; next step is a
  stopped-state read of global `0x77cd00 + 0x2158` during a held note.
  The visibility rule itself is pinned by the VAs above.
- **Resets.** `FUN_004de8b0` VAs `0x4de921`/`0x4de9cf` zero both the
  game long combo and its score copy on song change; `FUN_0056e170`
  case 14 at VA `0x56ebd2` zeroes it on the Bad/Miss hold-break
  bookkeeping event; `FUN_0053fad0`/`FUN_0053fd30` zero the score
  fields at initialisation; `FUN_0058eaa0`/`FUN_0058e2d0` zero the
  game counter on mode changes.

## Our port and guard

`crates/o2jam-shell/src/playing.rs::LivePlay::advance_to` tracks the
active chain and the 1000 ms hide deadline;
`LivePlay::paint_long_combo_count` paints only while that chain state
is visible and the count is nonzero. Tier-3 guard
`live_long_note_combo_hides_after_the_hold_chain_breaks` boots through
`main.rs::run_online` → `assemble_online_session` →
`OnlineSession::stage_live_art` → `GameLoop::ingest_snapshot` →
`ScreenGame::paint_at` → `ScreenGame::paint_playing` →
`LivePlay::paint_avatar_scene` → `LivePlay::paint_long_combo_count`,
compares the photo-pinned digit box against a never-struck boot at the
same instant, and pins both the 999 ms (still visible) and 1000 ms
(hidden) edges. Mutation that removes the hide deadline fails the
guard with an assertion (`left: 30, right: 0`, exit 101).
