# Playing spec rows 9, 17 and 18 — static-first read

Scope: the first three unchecked rows of #293, in list order. Method:
`docs/parity-method.md`. The 7.55 `OTwo.exe` is the oracle: 5,029,888 B,
SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Ghidra 12.2 through REA 6.10.1 (document identity
`ev_696158c42763ef469cb735213401bf31c2ad2491166f43c4e42f3f17adba8e7d`).
File offset = VA − `0x400000`. Behavior below is described in prose; no
decompiled text or copyrighted bytes are reproduced.

The rows remain player-visible capture stories. This lane settles what the
exe's code says, ports the one native gap it found, and names the exact live
leg each row still needs.

## Row 9 — key-down/head and key-up/tail routing

Fresh read: `FUN_00576540`, VA `0x576540` / file `0x176540`, batch
`ev_e546e43827f26871ffda4cda53208f7bd77f1919251e51b68c240c94aafe2aa8`;
instruction and prose dossier in `docs/parity/playing-input-statics-dossier.md`
(`ev_957650308f9b926db34bcd7d92924500f7af59bdcb22031a281d3547def5de85`,
`ev_9d2a86414d8c44eac0a4447128225a0d0a0bd53d81fab4a4627e0b2961fde11b`).

The judge drains one ring byte. A compare at VA `0x5765cd` sends byte 0
(key-down) into the lane walk at VA `0x576719` and keeps byte 1 (key-up) in
the cursor branch. The key-up side reads only `+0x864 + lane*4` (VA
`0x5765e4`), accepts an unjudged record (`flags & 0xf0 == 0`), tiers the
absolute release difference in the 6/18/25 ms chain (VA `0x576646`–
`0x576687`), and clears that one cursor slot (VA `0x576709`). The key-down
side walks `+0x480 + lane*8` / `+0x484 + lane*8` and `+0x42c + lane*0xc`,
skips bit-24 tails, rates the nearest unjudged record, and arms the cursor
only for a Cool/Good bit-25 head (VA `0x576e60`). With no candidate, or with
a candidate outside the Bad window, the judge emits rating code 9 with tier
zero and changes no score or judged word (VA `0x576eec`, `0x576f73`,
`0x576ffa`, `0x577081`).

Native side: the `+0x864` one-shot tail cursor, the empty-press code-9 arm,
and the tier flags are already ported and pinned under #625:
`empty_press_skips_the_note_click_burst_without_rating_a_note`,
`keyup_rates_only_the_armed_tail_and_leaves_other_heads_unjudged`, and the
rating-sink constants. No production gap was found in this lane.

Still OPEN, and not a static question: one qualified playing boot with an
epoch-stamped injector, the DI queue push and ring byte, and the judged log
under the same epoch, one stimulus per boot (#699 first-hit alignment, #700
DI interposer). That capture, not another seam test, is what ticks row 9.

## Row 17 — master's 4016 field row and Result sheet with a peer

### The 4016 build arm

`FUN_004dd460` (VA `0x4dd460` / file `0xdd460`), case `0xfb0` starting at VA
`0x4dda90`: decompile `ev_ba428790ac3c548d22311aa4ccaee1c4485b5ee238d10c75b1007b22124ab82d`,
instruction read `ev_c2d34550848edba63bd7a5b7aa22cc6de1d793739298ac7f87813e03d3dd197c`.

The builder writes the 4016 opcode and a four-byte body marker, then the
local member byte at `0x77cd04`. It appends seven `u16` from the local member
record in this order: `+0x2142`, `+0x2144`, `+0x2146`, `+0x2148`, `+0x215c`,
`+0x2140`, `+0x215e`; then the `u32` at `+0x2160`; then the life
byte: the `u16` at `+0x2150` (read at file `0xddb83`) scaled by
100, less one half, divided by 1000.0 and truncated toward
zero — over `0..=1000` exactly `(word - 1) / 10`, so a full bar
submits 99 (2026-12-10 re-read, `ev_e48b6c1a…` /
`ev_6b477c90…`; ported as `SubmitScore::life_wire_byte`); then the speed byte at `0x779808`; then the `u32` at
`DAT_0077ee58`. Absolute references to that last word are enumerated in
`ev_12b3b5c7419a262f26a880e047093623dca51ced4425dadf4644cfb051ab669d`; it
is the self record's `+0x2158` word, written by the 4018 row reader when the
local seat is the submitting member.

The Rust `SubmitScore` codec (`crates/o2jam-net/src/play.rs`) and
`OnlineSession::tally_packet` (`crates/recomp2jam/src/session.rs`) already
carry those fields in that order. No codec gap was found.

### The Result row arm

`FUN_004c3b40` (VA `0x4c3b40` / file `0xc3b40`), whole-function read
`ev_0e6b9fef80fe0b8dbbb19cb3a96353d4f7fd744efb4e15e61f4966b1d0a11c42`,
is called once per ranked member by `FUN_004c3120` (VA `0x4c3120` / file
`0xc3120`). It reads one `0x2190`-stride member record and prints:

- judgement counts from `+0x2142/44/46/48` as `%5d /%5d /%3d /%3d`;
- maximum and jam combos from `+0x215c`/`+0x214c` as `%4d /%4d`;
- the score cell as the record's `+0x2160` **plus** `DAT_0077ee58` (read at
  VA `0x4c3c97`), formatted `%8d`;
- the reward cell from `+0x2164` as `+ %d`;
- the speed cell from `+0x2168` through a twelve-entry label ladder.

The local long-note source is pinned by the 4018 handler
`FUN_0055fbe0` (VA `0x55fbe0` / file `0x15fbe0`): its self arm sets the row
reader's record pointer to `0x77cd00` at VA `0x55fdba` before that reader
writes `+0x2158`; instruction evidence
`ev_bb3b552a181e1246422ca044d409ca0e28b8fca11440372c9fa51b3845bb7c92`.

Native gap found and ported: `ScreenGame::result_rank_rows` printed the
record's score without the exe's local long-note word. The port adds that
word to every admitted row's score cell and keeps the other five columns
untouched. The seam guard stages two member records and reads the rows;
it is sufficient for the arithmetic because the painter consumes exactly
the `ResultRankRow` fields, and the live chain from boot to that painter is
already named by `result_rows_read_the_two_staged_4018_member_records`.

Still OPEN: the row requires the master's own 4016 body and Result sheet
with a peer seated. Exact next step: the #378 two-client leg, tap both
sockets at the same START→submit checkpoint, hash both Result frames in one
manifest, and pair each 4018 answer row with the seat it names. No exe frame
is claimed here.

## Row 18 — peer's 4016 row and Result verdict frame

The verdict arm is the same `FUN_004c3120` (`ev_0e6b9fef…`). With battle off,
or with fewer than two players, it selects the solo frame even when a member
record is present. In a battle it reads the local member record at
`0x77cd04 * 0x2190 + 0x21d2` and maps bytes 1, 2 and 3 to verdict frames 1,
2 and 3; role 3 takes frame 0. An instruction sweep for the `+0x21d2`
displacement finds four sites, all inside this verdict function
(`ev_b3425b56cd4d18cd73fe44e5fe704f9575478128e88b3249412859ffe6d335a0`).
Resolution (fresh REA): state `+0x21d2` is member record `+0x2166` under
the state `+0x6c` table base; the 4018 row reader `FUN_005411a0` writes
the wire result byte there (`0x54126a`–`0x541279`,
`ev_10a268ee744be856f4b1dc3896dce1de2c6d259ddffc4b7984e6e3fd5bc8f9ce`),
and `FUN_0055fbe0` commits it (`0x55fddf`/`0x55fe66`,
`ev_c21d101e1196c040c36def9286875a04aee1aa0d40fed17ba51d8013f57c79d6`).
The earlier sweep missed the store because it names record `+0x2166`.

Contradiction resolved on the exe side: no client-side team-total sort
exists; the Rust `result_verdict` now reads the local admitted 4018
`result` byte instead of `ScreenGame::battle_verdict`, and
`docs/net-protocol.md` §4c records that the 4040 place index (`+0x217d`)
is not that byte and that the rank column reads a separate local table.

Still OPEN: no two-client peer Result frame exists. The writer is no longer
open: state `+0x21d2` is record `+0x2166` under the state `+0x6c` table
copy; the 4018 row reader `FUN_005411a0` stores the wire result byte there
(`0x54126a`–`0x541279`, `ev_10a268ee…`) and `FUN_0055fbe0` commits it
(`0x55fddf`/`0x55fe66`, `ev_c21d101e…`). `ScreenGame::result_verdict` reads
that local admitted 4018 `result` byte. Exact next step: pair a qualified
#378 peer frame with both 4016 bodies and both 4018 row bodies and record
the two painted frames; no stopped-state writer read is needed.

## Coverage rows

- `docs/parity/coverage/playing.md`: routing read, status `pinned` under #625.
- `docs/parity/coverage/result.md`: score-cell read, status `pinned` by the
  new seam guard; verdict source is `pinned` (state `+0x21d2` = record
  `+0x2166`, writer `FUN_005411a0`, `ev_10a268ee…`, `ev_c21d101e…`). The
  relay role feed `0x77ee86` still has its own OPEN next step.
