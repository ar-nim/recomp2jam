# 5029 / relay earn packet — static pin (7.55)

Version pin: `OTwo.exe` == `AngelO2Jam.exe`, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
File offset = VA − `0x400000`. All evidence ids below are REA 6.10.1 /
Ghidra 12.2 observations against that hash. This is a static-first pin:
the decompiled code is the spec; a live Memoryer earn replay can only
verify it, not settle a field the code already fixes.

## The arm

`CRelayServerInfoMsg` (vftable VA `0x64e294`, ctor `0x58d260`) receives
relay-server frames. Its handler at VA `0x58de60` (file `0x18de60`)
reads the frame id with the `CPacket_Str::GetID` helper at `0x5a05d0`
(id at buffer offset 2) and switches on it. Frame id **5** — the
`UpdateGameStats` relay tally — goes to VA `0x58e2d0` (file
`0x18e2d0`, `FUN_0058e2d0`).

`FUN_0058e2d0`:

1. Calls `FUN_004ea3e0` on the packet stream with a `0x44`-byte stack
   stat block. The block helper starts at file `0x18e3e0`, fills block
   `+0x4..+0x41` (62 bytes, i.e. the whole op-5 body), and reads widths
   through the fixed-size packet readers: `0x18` bytes into `+0x4`,
   ten `u16` at `+0x1c`…`+0x2e`, one `u32` at `+0x30`, one `u16` at
   `+0x34`, a two-byte struct pad at `+0x36`, and three `u32` at
   `+0x38`, `+0x3c`, `+0x40`. The readers
   are `FUN_004eb550` (2 bytes), `FUN_004eb510`/`FUN_004eb570`
   (4 bytes) and `FUN_004eb4d0` (24 bytes), all delegating to
   `FUN_005a0b80`, which advances the stream cursor at `+0x1c`.
   Evidence: `ev_233583726ed6f5f1429a7284c6efb04d9a107b7c54304884f7050c59d44052bf`,
   `ev_2f6179951b7da0feb9085bd47c1f7d61a5939876110228db4d3414ac48110cd9`,
   `ev_3871933d77f241c0ed97453859101f990b03a458d358b1fd59e18f9cfeb65383`,
   `ev_431f7b1fd2289ca6ed8932eea1ac68721529c4ce80dbbc82e63773cdf45d5645`.
   The block's first four bytes and last two bytes are not read by this
   helper; no field is claimed for them.
2. Gates the write on `FUN_0058f030`: current state must be `0xA`
   (`FUN_00478a00`, the shop), the packet's sender must differ from the
   local member id (`0x77cd04`), and the live manager pointer at
   `[0x762b44+0xf6c]` must be nonzero. Evidence:
   `ev_233583726ed6f5f1429a7284c6efb04d9a107b7c54304884f7050c59d44052bf`,
   `ev_2f6179951b7da0feb9085bd47c1f7d61a5939876110228db4d3414ac48110cd9`.
3. With global mode word `0x77ee84 == 1`, writes into wallet stat
   object `0x78fb10` and the game stat block at `[manager+0x6d8]+0x1820`.
   With mode `2`, role word `1` (the stat block's first `u16`, body
   offset `0x18`) writes into the self-member object `0x77cd00` and
   `[manager+0x620]+0x1820`; role `2` writes into `0x78fb10` and
   `[manager+0x6d8]+0x1820`. Other mode words and roles write nothing.
   Evidence (instruction-level, with each setter's `ECX`):
   `ev_0d6f8718e351e5a9ef5cc50a27b1db8c0ee17a7b05f12d864cd83ff4ebddf5a8`.

## Body layout and the five setter-fed words

The 62-byte relay op-5 body is the same tally already decoded by
`o2jam_net::relay::RelayStats` (`docs/relay.md` §4). Up to the life
`u16`, a body offset is stat-block offset minus four; after the pad at
block `+0x36`, it is stat-block offset minus six. The five words copied
into both targets
are:

| Body offset | Stat-block offset | Width | `RelayStats` field | Setter (VA) | Wallet / game field |
|---:|---:|---:|---|---|---|
| `0x26` | `+0x2a` | u16 | `jam_combo` | `0x540790` | `+0x214e` / `+0x396e` |
| `0x30` | `+0x34` | u16 | `life` | `0x5407b0` | `+0x2150` / `+0x3970` |
| `0x32` | `+0x38` | u32 | `pill_buildup` (streak) | `0x540890` | `+0x2170` / `+0x3990` |
| `0x36` | `+0x3c` | u32 | `pill_count` | `0x540870` | `+0x216c` / `+0x398c` |
| `0x3a` | `+0x40` | u32 | `score` | `0x540810` | `+0x2160` / `+0x3980` |

The stat block is not a byte image of the wire body. After the life
`u16` at block `+0x34`, the compiler left two bytes at `+0x36` unused;
body `0x32` therefore lands at block `+0x38`, not `+0x34`. The helper
reads fields in order, so the wire body stays 62 bytes while the block
occupies `0x44` bytes. A port that maps block offsets straight to body
offsets shifts every u32 after life by two bytes.

Setter evidence: `ev_16146702f92c77733f4726f0f7cd87aee438cf0bafca787f6e361fc01bbea45b`.
So the streak word is the pill-buildup counter (`body 0x32`), not the
jam-combo or long-note word. The setters write raw: no cap and no local
policy. `pill_stock`/`cool_streak` capping stays the in-play grant path.

The layout is production-consumed in `crates/o2jam-net/src/relay/commands.rs`
as `EARN_*_TAIL_OFFSET` constants used by `RelayStats::decode_body`, and
pinned by `relay_earn_stat_words_match_the_exe_setter_layout_tier_0`
(Tier 0 seam). The guard was red-proved with `scripts/mutate.sh`.

## Wallet readout join

Gateway 5029 is a separate, eight-byte `SyncCashPoint` answer. Its
handler at VA `0x563900` (file `0x163900`) reads the gem/cash word pair
into `0x768b44` / `0x768b58` and applies them through `0x540090`
(`0x77cd00+0x2c`, gem) and `0x540d00` (`0x77cd00+0x2128`, cash point)
— `docs/shop-buy.md` §4a, index 26. The relay earn arm, in mode `2`
with role `1`, writes its stat words into that same self-member object
`0x77cd00` (setter calls at VAs `0x58e6a5`, `0x58e6b3`, `0x58e6c1`).
That is the exe's "one 5029/relay word pair": both packets land in the
same member object, at different offsets, so spending and scoring read
one wallet family. The shop `GEMMONEY` cell is staged by `FUN_004a0660`
(file `0xa0660`) and inked from the folded gem word; our
`WalletState::apply_cash_point` → `ScreenGame::paint_at` →
`paint_shop_wallet` chain is guarded by the Tier 3
`the_wallet_cell_ink_follows_the_pinned_word` (archive-gated).

## OPEN

- The live Memoryer earn replay that checks a captured op-5 body byte
  for byte against this table has not been run. Statics fix every field
  this port reads; the replay is a regression check, not the oracle.
- The Rust client has no relay peer socket, so no production caller
  consumes `RelayStats` yet. The layout pin lives at the codec seam and
  is deliberately not wired to a new receive path: inventing one would
  assert traffic this client does not receive.
- Which runtime value selects mode `0x77ee84` and whether the self
  object `0x77cd00` versus `0x78fb10` is the visible shop wallet in a
  given Live session stays OPEN; mode/role branches above are static
  facts, their runtime triggers are not claimed.
