# X/back inside Loading (#611) — static read

Static-only lane. Method: `docs/parity-method.md`. Oracle: OTwo.exe 7.55,
5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA 6.10.1 / Ghidra 12.2, analysis digest
`547bdf93bd6e607cbb88c4dbd6133b7dc54ce7ab567c389324768dbdb3e68c2c`.
VA = file offset + `0x400000`. No decompiled text or original bytes are
reproduced; behavior is described in our words.

## 1. Which state owns Loading

Loading is the opening phase of the playing state, not a separate exe
state. The state factory's case `10` constructs the two playing states
(`FUN_00477990`, VA `0x477990`, file `0x77990`), then calls the new
state's init slot with that requested id. For the live-playing vtable
(`0x64addc`, file `0x24addc`), slot `+0x10` is `FUN_004e47a0` (VA
`0x4e47a0`, file `0xe47a0`), which stores the supplied id at state
`+0x10`. The scene-id getter `FUN_00478a00` (VA `0x478a00`, file
`0x78a00`) reads that field through the state vtable's `+0xc` getter
`FUN_00409860`. Evidence: `ev_113f649aa52034c4dfdaea9f674ac84da149888d01f669e71636a5b255ab2b7a`,
`ev_0a4ee6a9ea276255ed0f7832085e6d3289d7f138cb038c95dd385df4189772ae`,
`ev_683e6d94d7f86cab2f14e1535b7d57633df49be417a24d194ec23386ab22e070`,
`ev_5bdab6b1cfceb7541d105107be424a3fb1f793692a6e63833260c8865488a620`,
vtable bytes `ev_ebbe78ba727c66e0340151f5f3cf7064f27c12573fde86a67a26985001cabac6`.

So both the song/art loading frame and the later play HUD report scene
id `10` to the window hub. Our client's F8 scene mapping already carries
`"loading" -> 10` (`crates/o2jam-shell/src/options.rs`), so the winit
close arm can use the same id without inventing a new table.

## 2. Window close button (system X) — consumed, no early exit

The window hub `FUN_005a5190` (VA `0x5a5190`, file `0x1a5190`) takes
`WM_SYSCOMMAND` (`0x112`) with command `0xf060` (SC_CLOSE), calls the
exit-confirm body, and returns `1` without forwarding the message to
`DefWindowProcA`. Evidence
`ev_fad54bd3b0e5737cde7f92abb3d6d35f5c09ceda89ef3951c619ce043da96e55`.

The body `FUN_005a5600` (VA `0x5a5600`, file `0x1a5600`) first requires
the shared UI flag at `+0x914`, an idle UI-event queue, and a scene id
that is neither `7` nor `10`. Only then does it post a quit caption:
two lines when the download flag from `FUN_004f7a10` is `1`, otherwise
the plain quit caption. During Loading the scene-id test fails, so
nothing is posted and no exit is requested. No wire send exists on
this arm. Evidence `ev_e4eb44617de04d197d1edb7a21ac5984af3afbe83b5877f2795d3043c42c9198`.

**Verdict: the window X does not close Loading and does not send a
leave packet.** The earlier "window close button OPEN" note in
`docs/parity/loading-gate.md` is now settled statically; the qualified
frame is a regression net, not the oracle.

### Port

`crates/o2jam-shell/src/window.rs` now passes the current F8 scene id
through `exe_scene_close_disposition`. The winit `CloseRequested` arm
leaves the event loop running for scene `10` (and `7`, the other id the
exe refuses) and keeps the old exit path elsewhere. Named constants
pin `7` and `10`. Guard
`tier1_loading_window_close_is_ignored_by_the_exe_scene_gate` reads the
production mapping and helper; it is Tier 1 because the headless test
drives the extracted decision the winit arm consumes, not a real
window event.

## 3. Canvas close control (`Playing_Exit`, `0x1b200001`) — dispatch pinned

The live-playing state's `+0x28` slot is `FUN_004dbd10` (VA
`0x4dbd10`, file `0xdbd10`). For control code `0x1b200001` it posts
UI command `0x67` through vtable `+0x40`: with battle byte
`0x7789e6 == 0` it passes the control code as the third argument; with
battle byte `1` it passes zero. Evidence
`ev_c6f9310e24e14e32aa0aacfe0b89f5d54c3fa17729f3a83d2827690d7b97d397`.
A bounded byte sweep finds `0x1b200001` in five functions; the control
created for the playing screen is `FUN_004f1140` (VA `0x4f1140`, file
`0xf1140`, `Playing_Exit.ojs`) and the network variant is
`FUN_004e5d90` (VA `0x4e5d90`, file `0xe5d90`). Evidence
`ev_3451cdaa7ae6db139374c9e2c18b8f21a45690ded5bdf60509b902a776277eb9`,
`ev_d8d04b32eaa238b477021c4b642962c262b6db56270efd20bd0392b7e4c12653`,
`ev_b855db27deea1fe797daf1d1a591c3525bf2ac1bd5d509781babf72b5da04f76`.

Command `0x67` reaches `FUN_004de400` (VA `0x4de400`, file `0xde400`),
which always calls `FUN_004e3320` to clear note/audio state, then
branches:

- display global `0x768128 + 0x14` zero: clears the local seat index,
  arms mode `8`, and sends wire `0xbbd` (3005) with a zero body.
- third argument `0x1b200001` (canvas X in a non-battle room): walk
  eight seats at stride `0x2190` from `0x780fc0`; if any seat other
  than the local one has byte `1`, post the two-line "another user is
  still loading" caption at `0x64ad38` and send nothing. Otherwise,
  when a room title exists and the gate word `0x798004` is clear,
  advance the local seat and send wire `0xfb5` (4021). With no room or
  a busy gate, that same caption is posted instead.
- any other third argument (keyboard/back or the battle-mode canvas X):
  send wire `0xbbd` (3005).

Evidence `ev_09d750733d9274e35c051314ae82cacdffe1c7e2bea9b8bc244e2962f331a9ad`,
`ev_32d5b3ff790016fa2c24a22280060423d9a5d1bc3ba27248ff5d4603770312be`,
`ev_aaee597242dd109f5c3b187f60c03d3b3f756c80aa14e3f215ce9f9c377dd47e`.
The send wrapper `FUN_004dd460` (VA `0x4dd460`, file `0xdd460`) writes
the two-byte body from state `+0x6d2` and zeroes that word; evidence
`ev_f4adb2c5b2b53d14ea9d55465a88a367e73566fd3e8d056e2c64a536812aea42`.

The shared key-message handler `FUN_004e15f0` (VA `0x4e15f0`, file
`0xe15f0`) has no `0x1b` case; it consumes press/release records for
Backspace, Tab, chat and commands only. Evidence
`ev_ba080de0bf943efe7b735d62cb23418487ad46316188538ee551847677f90ba0`.
This explains why a plain Escape keypress does not create command
`0x67`.

**OPEN (`L-INPUT-CLICK`):** the static read pins the control dispatch
but not whether `Playing_Exit` is hit-testable over the full-bleed Loading
cover. The caption arm's seat byte is pinned as a value to test, not
assigned a wire field. Next evidence step: one qualified 7.55 Loading
frame with a named click point on `Playing_Exit`, plus a wire tap that
distinguishes "no send", 3005 and 4021; then name the seat byte's
writer. No client canvas-X arm is claimed and no guard is added for it.

## 4. Back path — pinned and already ported

The tick `FUN_004ea8b0` (VA `0x4ea8b0`, file `0xea8b0`) posts command
`0x67` with third argument `0` when display `+0x14` is zero, display
`+0x1c` has bit `2`, and mode byte `0x77cd33` is neither `0` nor `8`.
Vtable `+0x40` is the dispatcher `FUN_004e5250` (VA `0x4e5250`, file
`0xe5250`), which forwards unknown commands to `FUN_004de400`; the
latter takes the 3005 arm above. Evidence
`ev_c99eba62fd34b69f12aeebc7fcca521a279d182cbbabaebeaa54660b3d0a0d67`,
`ev_bb450e568b6b1becc51966f9f4bce697a2f8c909d05637cb6fd6d1218e9a6307`,
`ev_09d750733d9274e35c051314ae82cacdffe1c7e2bea9b8bc244e2962f331a9ad`.
A second vtable arm `FUN_004e5130` (VA `0x4e5130`, file `0xe5130`)
also handles `(family 2, command 0x67, arg 1)`: it increments state
`+0x6d2` before the same 3005 send. Evidence
`ev_8ba8d25c35d69321c5df4d372cce1809843e4d0d95d9300f5bb1dbd6e72fdfa9`.

Our live chain is
`Shell::menu_key` -> `OnlineSession::menu_key` ->
`send_waiting_leave` -> `ExitWaiting` 3005 with a zero body. The
existing guard `session::session_tests::loading_back_uses_the_pinned_edge_not_an_invented_exit`
names that chain and asserts that no 2021/2022 is sent. No new port is
claimed for this arm. The wire tap's earlier bounded negative for the
post-4012 frame (`docs/parity/loading-gate.md`) stays a regression net.

## 5. Coverage rows

See `docs/parity/coverage/loading.md`. The window-close row is
`pinned`; the canvas-close dispatch is `specced` with its click/hit-test
arm OPEN; the back row remains `pinned` by the existing live guard.
No story is closed here; #611 stays for the integrator.
