# Sample clock over wall clock

Superseded by [ADR-0011](0011-wall-clock-playing-song-time.md): the sample clock parked on a drained queue and its B52 equivalence condition was not met. This document is kept as the rejected decision.

The 7.55 client paces song time from `timeGetTime`; the Rust client paces it from audio samples played. We keep the sample clock as an approved deviation because rhythm parity needs sample accuracy, and we hold it to wall-equivalence inside the 6/18/25 ms judgement windows.

## Considered Options

- Wall clock exact: faithful internals, inherits scheduling jitter and audio drift.
- Sample clock: stable with what the player hears, needs device-rate sync and a null-audio fallback.

## Consequences

- Judgement windows are unchanged; only the song-time source differs.
- Trace replays must prove equivalence inside the windows before the deviation is claimed as parity.
