# 4048/4049 rounds after 4013 — static read (#601)

Target: OTwo.exe 7.55, SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
Ghidra 12.2, image base `0x400000`; every file offset below is VA minus
`0x400000` (checked with REA `address_to_file_offset`, not arithmetic only).
Method: `docs/parity-method.md`. No original bytes or decompiled text are
copied here.

## Behaviour in one sentence

After the relay-ready echo, the Loading tick posts one opcode `0xfd0`
(4048) message; the wire-send switch builds a 20-byte probe with a round
index, and each 4049 answer stores one timing sample, advances the index,
and posts the next probe until the tenth answer. The eleventh 4049 closes
the round, averages ten samples, and leaves the final flagged 4048 as the
continuation on the wire.

## Function chain and what each site reads/writes

| VA | file | role | evidence |
|---|---:|---|---|
| `0x55f950` | `0x15f950` | 4013 handler: reads two bytes, writes the named seat's loaded byte, increments a counter, posts opcode `0xfad` UI message. It does **not** start the latency rounds. | `ev_73887377e801e21c83a48aac46eeee7a8fc5ae9f703a9e78056bf8a7f9f4399d` |
| `0x563d90` | `0x163d90` | 4047 punch echo: writes one word at relay object `+0x103b4` to `1`. This is the relay-ready gate, not 4013. | `ev_ab486004a5d690969ba1d18a17c65100fab5e36f484ead69cc2ca43c031a8ca1` |
| `0x4eae40` | `0xeae40` | Loading tick, mode `4` (`DAT_0077cd33 < 5`): if the per-state latch at `+0x228` is clear and relay object `+0x103b4 == 1`, posts one empty opcode `0xfd0` message and sets latch `+0x228 = 1`. | `ev_73887377e801e21c83a48aac46eeee7a8fc5ae9f703a9e78056bf8a7f9f4399d` |
| `0x4dd460`, arm `0x4de1f7`–`0x4de330` | `0xdd460`, `0xde1f7`–`0xde330` | Wire-send switch case `0xfd0` (jump-table entry decoded at `0x4de3bc`/`0x4de3d4`): calls `0x586390`, writes five 4-byte words — local member index, `0`, `timeGetTime`, the current round index copied from relay object `+0x101d0`, and a completion flag `0` — then writes 20 bytes through `0x555d70` and sends through `0x556270`; sets wait gate `+0x103a8 = 1`. | `ev_1869109418125c069e1fccd839940f54228a812e58783b8c698122904b309e02` |
| `0x563db0` | `0x163db0` | 4049 dispatcher arm: calls the fixed-size reader at `0x586470`; if relay object `+0x103a8` is set and answer word 0 equals the local member, writes to `+0x101e0` (member), `+0x101e4` (`0`), `+0x101e8` (fresh clock), `+0x101ec` (copy of current index at `+0x101d0`), and `+0x101f0` (`1` when index is `10`, else `0`); copies the five words into a 20-byte `0xfd0` message and posts it. | `ev_73887377e801e21c83a48aac46eeee7a8fc5ae9f703a9e78056bf8a7f9f4399d` |
| `0x586470` | `0x186470` | Reads exactly 20 wire bytes into the object's `+0x18` area, then forwards the five words to `0x5864c0`. | `ev_73887377e801e21c83a48aac46eeee7a8fc5ae9f703a9e78056bf8a7f9f4399d` |
| `0x5864c0` | `0x1864c0` | On a matching member and active wait gate, doubles the unsigned difference between answer word 1 and the stored clock at `+0x101d8`, stores the 64-bit pair into row `+0x30 + round*8`, calls `0x586600`, and refreshes the clock. A non-matching word 0 instead sets one flag in an `8*10` table at `+0x80 + member*0x28 + answer_word4*4`. Nonzero answer word 5 sets a per-member flag. | `ev_59edcb49cee5bf65b8fcefcb383859fd98f8b65a104ad4fe78e8ffd0c3a4ccd5` |
| `0x586600` | `0x186600` | If round index `+8` is `10`, clears the wait gate at `+0x1e0` and calls `0x586590`; otherwise increments the index. The compare literal is `0xa`, so indices `0..=10` give eleven samples. | `ev_ba2b7eab7c3d72a13594c18328595fe05f0072882856450649966c7d1dcd40db` |
| `0x586590` | `0x186590` | Sums ten samples (loop `1..0xb`), divides by `10`, and writes the average into object word `+0`. The first sample is intentionally excluded. | `ev_621c071f147e4ccbae998a448229e9ce5553cd1de9f4574ffca7de4de19ed6ae` |
| `0x4ea800` / `0x4efdd0` | `0xea800` / `0xefdd0` | Loading/Playing timeout helpers add relay object `+0x101c8` (the averaged latency word) to a fresh clock; the `0x4ea800` arm also requires relay `+0x103b4 == 1` before the phase-5 handoff `0x4db6e0`. | `ev_f7d5256c342755f2b8252833aa9213ba29179175e13f81b2c81150e5060da8d9` |
| `0x4eaec0` / `0x4eb0e0` | `0xeaec0` / `0xeb0e0` | After the rounds, the state machine emits 4014 and 4016 and clears `+0x103b4`. | `ev_571452d3ff6644f5e9f90db56d15f7f6a35aef37fecf446f2c882b3b6b3ec7e9` |
| `0x563fe0` | `0x163fe0` | 4050 handler: writes two one-byte speed values into the self member `+0x2168`, sets `+0x103ac`, drains one wire word. | `docs/pins/net-c1.md` (`ev_7689.1c2f…693d`) |

Offsets are relative to the relay object whose base is held in
`DAT_00768358`: `+8` round index, `+0x101c8` averaged latency, `+0x101d0`
round-index mirror, `+0x101d8` last clock, `+0x101e0..+0x101f4` staged
20-byte probe, `+0x103a8` wait gate, `+0x103ac` 4050 flag, `+0x103b4`
relay-ready flag.

## Wire shape and round count

Qualified two-member wire pack P3 (`docs/captures/journey-audit/292-loading-story-matrix.md`,
`~/scratch/live-lane-1/t1b-loading/wire/room-stage.log`, SHA-256
`574443b9999a09c3af22878b353b614c374d74d23d36fd3bbdfa72d0f60a49ce`)
shows eleven C2S 4048 bodies and eleven S2C 4049 bodies. The C2S third
word (zero-based round index) runs `0..=10`; the fourth word is `0` until
the last body, where it is `1`. The S2C answers echo the same index and
flag. This matches the static compare at `0x586600` and the flag compare
at `0x563f28`.

The exe's 4049 arm posts one more `0xfd0` even after the index reaches
`10`; P3 has no twelfth C2S 4048. The suppression site (message-queue
dedupe or state handoff) is **OPEN**. Next evidence step: stopped-state
watch of the `0xfd0` queue around the eleventh answer, or a two-member
capture whose relay keeps answering after the flagged probe. The port
therefore stops after eleven C2S probes, as the wire shows, and does not
claim a twelfth send.

## What is not read

The 4048 send arm does not read a room member table, chart word, life
word, or any paint state. The 4049 reader consumes exactly 20 bytes. The
averaging loop uses ten samples only, not the first one. No opcode in this
chain paints a pixel; the player-visible effect is the state handoff and
the timed entry into Playing.

## Client state at this base

The Rust port has codecs for 4049 and 4050 and a scripted-gateway seam
for their bodies, but no production 4048 send path, no round counter, and
no 4049-to-probe continuation. `docs/pins/net-c2.md` and
`docs/pins/net-c1.md` still list the receive-side drivers as OPEN. This
lane ports the round state machine; the relay-echo gate that arms it in
the exe (`0x563d90`) stays OPEN on the client side (the two-member
scenario reaches it through the 4012/4013 confirm), and the runtime
consumer of the averaged latency in wall pacing stays OPEN.
