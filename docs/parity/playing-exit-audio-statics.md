# Playing exits and their audio teardown — #1290

Static-first read of the shipped 7.55 `OTwo.exe`: 5,029,888 bytes,
SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2 through REA 6.10.1. `VA = file offset + 0x400000`. Behavior is
described in our own words; no decompiled text or copyrighted bytes are
reproduced. Target identity:
`ev_2ae4aeeeaf75e475707feba85f65a05ff25d847632e0b2bc8a16df5f59958bfa`.

## The life-zero path

The life word is game `+0x3970`. Scorer `FUN_00570510` (VA `0x570510`, file
`0x170510`) snapshots it on entry (VA `0x57051c`). When the snapshot reads
zero, every Cool/Good/Bad/Miss tier block is skipped: counts, score, jam,
combo and life all freeze, and only the per-note display word at
`+0xb58 + grade*2` is cleared (VA `0x57099b`). The scorer calls no state
setter and emits no music stop. Evidence batch
`ev_966d5800a4d21d559bad88f8ac27ceb430b236a5c27f6bf7cd98c3a947e25d8f`.

A whole-image byte sweep found no instruction comparing the life word to
zero in a fail arm (`ev_3c7a6b631f015989588a39e9fbb07c8612bab1a821b694b1c5dbab4857ed05b9`,
`ev_94837bf64c0bcdf067484a281c658e6ca8457a49405e0cb9ff1fe08b5456c1f8f40a7c474b35fba5`,
both with zero matches). The only immediate writer of game `+0x3c = 4`
is the song-end marker arm of the rating sink `FUN_0056e170` (VA
`0x56e170`), at VA `0x56ebad` (file `0x16ebad`); the sink pointer at
game `+0xa14` is installed by `FUN_005702b0` (VA `0x5702b0`) at VA
`0x570323`. The chart-end scan `FUN_00577630` (VA `0x577630`) emits code
10 through that pointer at VA `0x5777a2` when its note queue runs out.
Evidence `ev_463f4617159fb19234d271fe272eb186923d42c3306b54001bbce75d33940ee8`,
`ev_8f2f86cf2f281048a56bf5990062c1c59b4631436bc7b691e86b1606a4278dd2`,
`ev_a2a8849dd5bb712892cab190f132ac36b7c7561dc3951695b258812e787c304e`,
`ev_c0569f6d400979a184ea0edd2c439ec1e82e04c8f3503cc5d3aba7394889f65c`.

The game tick `FUN_004ea8b0` (VA `0x4ea8b0`) reads that word through
`FUN_00570a50` (VA `0x570a50`) at VA `0x4ea974` with ECX = state+`0x620`.
Value 2 routes to `FUN_004eaec0` (VA `0x4eaec0`), value 4 to
`FUN_004eb0e0` (VA `0x4eb0e0`). The latter posts `4016` (`0xfb0`) and
sets the play phase to 7 via `FUN_00540110(7)`. State manager
`FUN_00477990` (VA `0x477990`) builds `CStateResult` with
`FUN_004c1730` (VA `0x4c1730`, call site VA `0x4786ac`) for state 7,
and `CStateNormalPlaying` / `CStateLivePlaying` for state 10 (call sites
VA `0x478535` / `0x4785ba`). Evidence
`ev_b8d3552c032afefb21be6fa6c7fc73e8ba99a724bc9787532e335f218167e7b6`,
`ev_ee8ab3f1e8b19792f4f30259b90d33fff647721c398354375d98f7244cfcd9a1`,
`ev_8823cb18694c4fdf31e20aac2c70a113ec36fe83d1f629f5a51ba77c42f6c8df`.

OPEN: no lifebar-zero-specific state transition was found. Next evidence
step is a stopped-state watch on game `+0x3970` and `+0x3c` during an
unattended chart; if the word stays 2 when the bar empties, the early
Result in our port is a local addition and the exe's fail reaches Result
through the server's phase path.

## Every Playing exit runs one teardown

`FUN_00477990` (VA `0x477990`) handles a pending state word at `+0x54` by
calling the mounted state's vtable slot 1 (release) and slot 0
(destructor, flag 1), clearing `+0xf6c`, then constructing the next state.
There is no per-exit audio branch there. Evidence
`ev_9d2de90cfe264841ca054eaf3bed1cb6bb2e228ea6b74501c78e481dcd108545`.

`CStateNormalPlaying::vftable` at `0x64b39c` (name evidence
`ev_7c4042d196829797c5220d32d8039afae32e1f01be5fccd173f60f31a95ead0f`,
table bytes `ev_ac4a6087be1a4c0dbb8855bfa672ecfa1c9a4d69d786322a16bc73bd0272b3e6`)
points slot 0 at `FUN_004eb800` (VA `0x4eb800`, which calls
`FUN_004eb830`) and slot 1 at `FUN_004ebe50` (VA `0x4ebe50`). The
release helper deletes controls and calls `FUN_004d9070` at VA `0x4ec624`;
the live flavour's `FUN_004e50b0` (VA `0x4e50b0`) calls the same helper at
VA `0x4e5123`. Evidence `ev_135672a91e46e21397f45bf2dc8c8da98c4568f1b016bbe363de178905127d52`,
`ev_8dfa1f3b3cdc6b64077645587a540f6c27b09e1ad339e0d4ec83975f486a94cc`,
`ev_ce33d7e506825c8d69edfffff94d3e19295e10393cbb146c23195166cca0e54c`,
`ev_54d83748a3ab45e7b97499833b4cb4b89c1fa421a829f1d6b492fac4171ace99`.

`FUN_004d9070` (VA `0x4d9070`) is the shared `CPlayingGame` teardown. At
VA `0x4d9915` and `0x4d9f18` it calls `FUN_0056ff50` (VA `0x56ff50`),
which resets NoteKeyVolume / NoteBGVolume (`FUN_00551440`, `FUN_005515c0`)
and frees every non-null entry of the 2000-slot chart sample cache through
`FUN_00551390` (call VA `0x56ff8b`). At VA `0x4d99d8` it calls
`FUN_0048a190` (VA `0x48a190`), which destroys the state/control list and
then calls scene-music stop `FUN_00551850(1)` (VA `0x551850`, call site
`0x48a3f6`) and stops all `0x34` one-shot slots via `FUN_00551ae0`
(call site `0x48a401`). Evidence `ev_e998bbc4bcb943b09ba8b176bed4062c7bf0ae8517fe15eab14ae580ffc7a427`,
`ev_846337c55c4529139364ef1e844e54f56d8c89c41802cdc281d37ca43641ef10`,
`ev_3cc8cda3cb82563985d4bdafebd8f2caa6cb393619a805df8214ca7bcbce412f`,
`ev_b905984c3c56f750b1d82a719973ec01372d0fe8475b8302730d5cd2bc99cc8d`,
`ev_1794d1609105758f0d2f34e42a506ab68eca6cc145acaebcd69c17c84e6346cf`,
`ev_262008df4f9a6236a744e6237cd9d7cc68b71512a0b6b77976663c10a31e9bd5`.

| Playing exit | How it asks for the change | Teardown |
|---|---|---|
| Clear / song end | `FUN_00577630` code 10 → `+0x3c=4` → `FUN_004eb0e0` (`4016`, phase 7) | state manager release → `FUN_004d9070` |
| Fail (life zero) | no separate terminal arm found; scorer freezes and the server phase path stays OPEN | any eventual state change uses the same release → `FUN_004d9070` |
| ESC give-up / quit | no separate stop call found in the Playing district; quit → networked Result (`docs/lifecycle.md` §10) | same release → `FUN_004d9070` |
| Disconnect / focus exit | `FUN_005a4b90` (VA `0x5a4b90`) deactivation stops the worker through `0x551850(0)` | state change still uses the same release → `FUN_004d9070` |

The exe therefore does not put a music stop in any terminal arm. The stop
lives in one shared Playing-exit teardown; Result entry then cues its own
`0x13` record (`docs/audio-cue-entry-stop-statics.md`).

## Why our port missed it

`ScreenGame::paint_at` had two terminal arms behind
`should_leave_playing_for_result`: chart end and dead life. Both reached
`enter_screen(Result)`, but the only thing that ended chart audio was
`paint_playing` → `advance_song_audio` no longer running after the scene
change. Natural song end coincidentally sounds stopped because the chart's
queued samples have played out; an early fail exits with long BGM voices
still queued in `AudioBackend::play_key`, so they ring into Result. Give-up
and disconnect had no shared audio exit at all. This is the same smell as
#1281/#1282/#1283: behavior was tied to a particular path (here, the
Playing painter's cue pump) instead of the exe's shared seam.

The port now wires the teardown once at `ScreenGame::enter_screen`, for
every `Playing → other` transition: it drops the Playing schedule and
queued one-shots, silences the scene channel, and calls
`AudioBackend::stop_song_audio` before the next scene's cue runs. The
backend clears its queued voices without moving the device-frame clock.
Guards read the backend's stop counter and scene-cue log after a dead-bar
fail, an ESC give-up, and a focus/disconnect exit; each was mutation-proved
red when the shared seam is skipped.
