# One real Memoryer session as a replay table (#1187)

`session-replay-1187.json` is a wire-table capture, not a screenshot pack.
A pass-through TCP tap sat between our native client and the one local
Memoryer listener. Every complete plaintext `[u16 len][u16 id][body]`
frame was recorded with direction, opcode, declared frame length, body
sha256, and body bytes only when the body is at most 16 bytes. Long
payloads (catalog rows, room lists, character data) are hash-only, so the
repo keeps no copyrighted bytes.

## Provenance

- Captured 2026-11-30 12:35:04Z–12:41:00Z. Client commit `31b973c`.
- Server: local Memoryer, PID 158512, boot epoch 1796016930,
  gateway `127.0.0.1:15010`.
- Client: `recomp2jam` debug binary, Xvfb `:187`, `--no-sound`
  (audio contained on the run's null sink), install data slot 1.
- Tap: `~/scratch/session-replay-1187/tap_proxy.py`, listening on
  `127.0.0.1:15018`; Python 3.14.10, Rust 1.100.0. The full local log is
  `~/scratch/session-replay-1187/wire.ndjson` (sha256 in the JSON).
- Scene sequence from the client's applied-event log: planet, channel,
  waiting, loading, playing, result, waiting, loading, playing, result,
  waiting. The driver resolved every click from staged `.bnd` rects via
  `o2jam-dump rect`; no hand-read canvas coordinate was used. A NORMAL-mode
  notice appeared once after channel entry and was dismissed with Return
  before the room row was clicked.

This capture pins the wire shape our client actually receives. The exe
stays the behavior oracle; no exe bytes or Wine frames are part of this
record.

## Frame counts

311 frames total: 154 C→S and 157 S→C.

| Direction | opcode:count |
|---|---|
| S→C | 1001:1 1003:1 1005:1 2001:1 2003:2 2006:1 2007:1 2011:1 2026:1 3001:2 4001:1 4003:2 4011:2 4013:2 4015:128 4017:2 4018:2 4022:2 4026:1 4031:2 5029:1 |
| C→S | 1000:1 1002:1 1004:1 2000:1 2002:2 2004:1 2010:1 2024:1 4000:1 4002:1 4010:2 4012:2 4014:128 4016:2 4021:3 4025:1 4030:2 4041:2 5028:1 |

Both START answers were `4011` with a 12-byte frame: an 8-byte body
`0000000000000000` (result word plus skills seed). The earlier scripted
tests built 4-byte bodies; this is the live width behind #1183.

## Codec findings

The replay guard in `crates/recomp2jam/src/live_session_replay_legs.rs`
decodes every short body through the shipped `o2jam-net` codecs and
checks length acceptance for the hash-only frames. New to a recorded
end-to-end decode were the 13-byte `4015` stats echo, `4017`, `4026`,
`4001`, `4003`, `4013`, `1005`/`2006`/`2007`, and the hash-only login and
lobby bodies (`1001`, `1003`, `2001`, `2003`, `2011`, `2026`, `3001`,
`4018`, `4031`). `4011` repeated the 8-byte success width already pinned
by #1183. One handled opcode has no codec: `4022` (leave answer, 13-byte
body). `OnlineSession::apply_result_back_answer` reads its first byte
directly, so the replay records it as a finding instead of pretending a
codec exists. The next evidence step is a pinned `4022` body layout, then
a codec that replaces that raw read.

`live_memoryer_session_frames_decode_with_the_shipped_codecs` reports
142 short-body decodes, 13 length probes, and 2 `4022` findings; no
frame is skipped. `a_four_byte_4011_body_is_named_by_the_replay_guard`
mutates only the in-memory table: frame 33's 4011 body goes from 8 bytes
to 4, and the guard must refuse it. Applying that mutation to the main
test for the red proof gave (exit 101):

```text
live_memoryer_session_frames_decode_with_the_shipped_codecs ... FAILED
ReplayError("frame 33 opcode 4011 direction s2c: expected 8-byte body, got 4")
```

The production code was not changed by the mutation; the test was
restored and rerun green afterwards.

The test is a seam test: it calls the same pure codecs that
`main.rs::run_online` reaches through `OnlineSession::poll_wire_at` and
the waiting/tally/result drains. It cannot boot a server in CI, so it
does not claim a live caller-chain close for a player-visible ticket.
