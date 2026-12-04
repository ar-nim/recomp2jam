# #773 — 4039 Waiting progress: static read

Version and oracle: `OTwo.exe` 7.55, 5,029,888 bytes, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Provider: REA 6.10.1 / Ghidra 12.2. File offsets below are the Ghidra
source-byte offsets; the checked mapping for the handler is
`VA 0x559a10` → `file 0x159a10`
(`ev_1e41a5e68352afcfb32bd4aea641ecedf5a7474f79b3d8c1bbad00ff220b6ce6`).

## What the wire handler does

Wire id 4039 is hex `0x0fc7`, handled by `FUN_00559a10` (VA `0x559a10`,
file `0x159a10`; dispatch census `docs/pins/opcode-census.md`). The
receive dispatcher is `FUN_00558080` (file `0x158080`). Evidence:
`ev_58562cec6d68d9a07fd394b63c833306c550677be0a60ec4a1941e56cf533402`
(decompile batch), `ev_2ba02070b7e0b800b7a3c871a4635d2070f1644552c27b363848b5a02608d85b`
(assembly).

In the handler's own words: it reads exactly two one-byte wire fields
through the shared byte reader at `0x555d20`. The first read goes to the
handler's local byte at stack `-1` and the second to stack `-2`. It then
posts UI event type `0x12`, low word `0xfc7`, with the *second* read as the
first payload word and the *first* read as the second. The assembly makes
the order explicit: the `-1` byte is pushed first and the `-2` byte second
for a cdecl call, so the posted payload is `(second byte, first byte)`.
The first wire byte is the percentage and the second names the member;
this agrees with the codec comment and
`download_progress_changed_reads_percentage_then_member` in
`crates/o2jam-net/src/play.rs:886`. The handler reads **no seat record, no
room state and no paint constant**. It does not call the seat writer at
`0x541460` and does not send any wire frame.

Byte-count pins: one read into each of two single-byte locals; any body
shorter than two bytes leaves a zero in the unread local. The Rust codec
is stricter (exactly two bytes), which is a safe client-side narrowing,
not an exe-derived rejection.

## What the Waiting screen does with the event

Both Waiting message dispatchers send an unhandled `0xfc7` to their common
fallback:

- Normal mode `FUN_004b0a50` (VA `0x4b0a50`, file `0xb0a50`) has cases
  `0xfc3` and `0xfc5` but no `0xfc7`; its default calls
  `FUN_004b6620`. Evidence:
  `ev_23ced60aa50dea8552dcdc05a8aa5c756189e1246bc01d7a3b10d1e54c92ebfe`.
- Live mode `FUN_004ab330` (VA `0x4ab330`, file `0xab330`; resolved from
  the case site `0x4aba51`) likewise has `0xfc3`/`0xfc5` and no `0xfc7`;
  its default calls the same fallback. Evidence:
  `ev_9c0b353bd86ac3bf0cf133a1b231b27f6f03b97f4cf6e2fbc4d2944297cea864`,
  `ev_733558b27007eab378c881412e1b8278648c0a5d27cb26e1a0b82d44c08765dd`.

The fallback `FUN_004b6620` (VA `0x4b6620`, file `0xb6620`) contains the
`0xfc7` arm. Evidence:
`ev_64f4bb2ef1f4db8a3552d467eddf2cd1e7204626137829143abed7d935f47fe4`.
In our own words: it resolves a control with
`FUN_0048bcf0(0x16015022 + member)` — the same eight Waiting seat parents
`0x16015022..0x16015029` used by the seat-name handlers — and stores the
percentage at control offset `+0xa4`. It reads no other field, starts no
download, sends no wire, and does not touch the seat's music-state word.
Control resolution walks the scene's control array (`FUN_0048bcf0`, VA
`0x48bcf0`, file `0x8bcf0`; evidence
`ev_62ffdf27b3f2fd58774df0853527ad96871c08c483dc019b1d7104c92a63b4e7`),
so a member index with no matching control has no place to store the
value. Seat control code `0x16015022 + member` and the `+0xa4` word are
the two constants this arm contributes.

Contrast: the `0xfc5`/4037 handler `FUN_00559990` (VA `0x559990`, file
`0x159990`) reads the member and state bytes and writes the state into
the seat record at `+0x217c` through `FUN_00541460` (VA `0x541460`, file
`0x141460`); the same batch as the 4039 read
(`ev_58562cec6d68d9a07fd394b63c833306c550677be0a60ec4a1941e56cf533402`)
and `ev_69f2a8b7074edde1823f5d65a16672fdda5c1f8c4caaf3eed59509c342de9eff`
pin that writer. Neither 4037 handler nor either dispatcher's `0xfc5`
case writes control `+0xa4`. So the *static* exe behavior is: 4037 sets
the music-state byte; 4039 sets a separate per-seat control word.

## Native state and the ledger

`OnlineSession::apply_download_progress` folds each 4039 into
`ScreenGame::set_member_download_progress`
(`crates/recomp2jam/src/session.rs:4346`,
`crates/o2jam-shell/src/screens/game/mod.rs:3852`), which stages the byte
in `member_download_progress[member]`. `set_member_music_state` clears
that mirror whenever the reported state is not Downloading
(`crates/o2jam-shell/src/screens/game/mod.rs:3840`). Guards:
`download_progress_changed_reads_percentage_then_member` (codec order),
`music_state_4037_and_progress_4039_leave_the_local_badge_unarmed_from_the_gateway`
(no paint arm), and the #773 guard
`ready_state_clears_the_seats_download_progress_and_opens_start`
(Ready clears the staged percentage; tier 2 synthetic, plus tier 3
`live_waiting_ready_answer_clears_the_4039_progress_and_opens_start` when
archives are present). Both pinning guards were mutation-proved in this lane.
Replacing the mirror's `= None` with `= Some(42)` failed with
`left: Some(42) / right: None` at `crates/recomp2jam/src/session.rs:14354`
(exit 101). Swapping the codec's `vec![self.percentage, self.member_id]`
order failed with `left: [5, 42] / right: [42, 5]` at
`crates/o2jam-net/src/play.rs:2610` (exit 101). `scripts/mutate.sh`
restored and rebuilt the tree clean after each.

There is a documented contradiction, not a silent resolution: the exe's
4037 arm has no write to the progress word, while our mirror clears it on
Ready. That clear is a client-side rule pinned by #773's guard and the
matched-wire capture, not an exe-static port. A stopped-state read of the
seat control before and after a 4037 Ready is the next evidence step for
exe parity of the clear.

## OPEN: what the percentage word paints

No Waiting-scope reader of control `+0xa4` was found. A bounded byte
sweep for the displacement `a4 00 00 00` over VA `0x4a9000..0x4bc000`
(`ev_320314aca0c9279047af8c99d8d82c8474ca8b0f7ae5955fcf7429a0ad6de954`)
found the writer inside `FUN_004b6620` plus three unrelated scene-state
uses; a wider sweep (`ev_02adf6468abcbdcbeab83f3d7f971eb2f22c470cdfa6f82c7d0771302a774029`)
is dominated by stack allocations and generic field access, so absence of
a paint consumer is **not** proved. The existing capture result already
refutes a painted badge/bar on 4037/4039 alone
(`docs/music-availability.md` §2, `docs/parity/waiting.md` §#559).

Next evidence step: resolve the control class behind
`FUN_0048bcf0(0x16015022 + member)` and read its draw method, or watch
that control's `+0xa4` in stopped state across one 4039 frame; pair it
with a qualified bar frame before claiming any synthetic fill. Nothing
is painted from this word, and no such paint is ported here.
