# Wall clock for Playing song time

- Status: Accepted. Supersedes ADR-0001 (`0001-sample-clock-over-wall-clock.md`);
  ADR-0001 stays in the tree as the rejected decision and its rationale.
- Claim: B38 (`docs/claims.md`, EXE-pinned): play advances song time from
  `timeGetTime()` (IAT `0x63f4f8`, call VA `0x575d98`) rebased on song start
  `+0x834` (`0x575da7`), gated on play state `+0x828 == 2` (`0x575d7c`). Tick→ms
  interpolation at `0x57a240` consumes that wall ms. DSOUND only creates the
  device; it does not clock play.
- Revocation rule: ADR-0010. ADR-0001 held the sample clock only while
  B52 equivalence inside the 6/18/25 ms judgement windows was proven. B52
  is still OPEN, and the live trace below refutes the condition.

## Evidence that revoked ADR-0001

Song 757 Hard, null sink, no key presses, Wine live run recorded in
`/home/arnim/scratch/song-bgm-live-1186/findings.md` (issue #1186):

| Wall time (UTC) | `song_ms` | `samples_played` |
|---|---:|---:|
| 15:02:05.669 | 0 | 382,976 |
| 15:02:08.137 | 458 | 404,992 |
| 15:02:10.603 | 2,922 | 523,264 |
| 15:02:13.008 | 5,322 | 638,464 |

In the first 2.47 s of wall time the song advanced 0.46 s; 2.01 s were
parked while the audio queue was empty. After 7.34 s of wall time the song
read 5.32 s. `AudioBackend::samples_played` counts *consumed* frames
(`crates/o2jam-audio/src/lib.rs`, `queue.consumed_frames`), so it cannot be
the exe's song clock: it stops when there is nothing to consume. ADR-0001's
equivalence precondition is not met and its deviation is revoked.

## Decision

`ScreenGame::now_ms` reads a monotonic `Instant` stamped on every Playing
entry (`playing_entered_wall`) and returns elapsed whole milliseconds while
Playing. Paint, highway scroll, life bar, key judgement, chart autoplay
onsets, and the Playing → Result terminal arm all consume that one clock.
It advances at wall rate with a device sink or a null sink, and with no
audio staged at all.

The fixed-clock affordance still overrides `now_ms` for deterministic
replays, and the Tutorial clock keeps its own wall origin. The audio sample
counter stays only as an audio-only probe (`audio_position_ms`) for device
logging; it never gates song time.
`o2jam_shell::song_clock_replay` and its guard
`song_clock_equivalence_replay_stays_inside_the_pinned_windows` stay green:
window math is unchanged, and the guard now documents the window bound that
the retired sample-clock deviation had to meet, not the live source.

## Consequences

- Live behaviour follows the exe's wall-paced song time (B38), including
  silent stretches and drained queues.
- Judgement windows (6/18/25 ms) and `LivePlay` are unchanged; the C++ tick
  interpolation remains OPEN (no disassembly copied; B38 is offset-only).
- Guards: `playing_song_position_advances_at_wall_rate_with_no_audio_staged`,
  `lane_judgement_reads_the_same_playing_clock_as_the_highway_paint`, and
  `chart_music_cues_follow_the_playing_wall_clock`.
- The device-vs-wall latency number in B52 is still OPEN; it no longer blocks
  parity of the song clock source.
