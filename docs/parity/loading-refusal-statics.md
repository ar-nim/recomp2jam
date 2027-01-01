# Loading chart refusal — static read (#605)

Target: O2Jam 7.55 `OTwo.exe`, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
REA 6.10.1 / Ghidra 12.2, analysis digest
`547bdf93bd6e607cbb88c4dbd6133b7dc54ce7ab567c389324768dbdb3e68c2c`.
Addresses are VAs; file offset = VA − `0x400000` (verified with
`ev_39432087483f01fb950031bc673982fb05e478cddb524f631de75a7541f0703e`).
No disassembly or decompiled text is copied here; all behavior is described
in our words.

## The chain from the Loading tick

`FUN_004ea8b0` mode 2 → `FUN_004ead50` (VA `0x4ead50`, file `0xead50`)
→ `FUN_004e57d0` (VA `0x4e57d0`, file `0xe57d0`)
→ `FUN_0056ffa0` (VA `0x56ffa0`, file `0x16ffa0`)
→ `FUN_00571d60` (VA `0x571d60`, file `0x171d60`)
→ `FUN_005718b0` (VA `0x5718b0`, file `0x1718b0`, GAP `L-REFUSAL`).

`FUN_005718b0` is the validator named by the ticket. It copies a 300-byte
chart header into the playing object at `+0x6f8`, then rejects the chart
when the header is shorter than 300 bytes, the case-folded tag at `+0x6fc`
does not match `"ojn"`, the id dword at `+0x6f8` masked with `0x0fffffff`
differs from the requested id, the per-difficulty last-measure word at
`+0x72c + level*4` reaches `0x12d`, the BPM-derived value
`round(version_float*10 − 0.9)` falls below `0x1b`, or the song row
(stride `0x6d`) does not match both the id and the title at `+0x764`
and its count at `+0x720 + level*4`. Success stores the difficulty at
`+0x830` and returns 0; every rejection returns 1.
Evidence: `ev_2a8e0e273b133b782836a106cdab0bfa32d099ba8bb29936fa5d3fdc370bc816`.

`FUN_00571d60` calls that validator at VA `0x571dfe`. When it returns 1,
the parser frees the 300-byte header and sets its return word to 1 at
`0x571e23`; the success path sets EAX to 0 at `0x572f37` just before the
shared epilogue. Other malformed-slice and size failures use the same
return-1 exit. Evidence:
`ev_45b151ec6e8bdeb3f8666340e55f4f165a57b3b22c9253cd68faa9e818bbd44e`.

`FUN_0056ffa0` walks the server song table (8-byte records, id masked
`0x0fffffff`), builds the `MUSIC\%s` path, and passes the chart status as
an **argument** to the parser at VA `0x570223`: byte `+6` of the record
maps 2→1, 3→2, 4→3, and a zero word at `+4` clears it. It does not
compute that word into EAX; it calls the parser at `0x57024b`, then the
stack-cookie helper at `0x570255` and returns. The cookie helper is only
`CMP ECX, [cookie]` / `RET`, so it does not change EAX
(`ev_2f68045bb93e18cf5e5b0e6ee412103619352d44e32484dfea5d6b5b916223f0`).
Therefore EAX leaving `FUN_0056ffa0` is the **parser result** (0 or 1),
not the server status word. Evidence:
`ev_4b1f437505bf30a02191a2d29d22260c0bd0c841fc59812f12e69d0e06d521a6`.

## The state word and the refusal pixels

`FUN_004e57d0` calls `FUN_0056ffa0` twice on the selected song row
(indices come from state `+0x538` and `+0x6d8`; row size `0x1b4`, title
offset `+0x6c`). It stores the first call's EAX at stack `−0x10`
(VA `0x4e5a73`) and branches:

| First EAX | Site | What the exe does | Return to tick |
|---|---|---|---|
| `1` (validator/parser rejection) | compare at `0x4e5af4`, dialog call at `0x4e5c4c` | posts `FUN_00478c90(1, 0, text, 0)` with the caption formatted at VA `0x4e5c31` from the template at `0x64aee0` (file `0x24aee0`), which names the song twice: load failed, delete it in the Music Shop, download again | `0` |
| `2` | compare at `0x4e5c5d`, dialog call at `0x4e5d6d` | posts the same helper with the template at `0x64ae88` (file `0x24ae88`), the expired-purchase caption | `0` |
| no selected row | `0x4e5d78` | no dialog | `0` |
| `0` (chart parsed) | `0x4e5d7c` | no dialog | `1` |

The parser only returns 0 or 1, so the `2` branch is **dead on this
chain**. The reachable invalid/uninstalled-chart caption is `0x64aee0`;
its bytes were read at VA `0x64aee0`
(`ev_6143b6d39bfe3cb6494a4f4876c22779117cf4929c10dc398c59116b62ebfd30`).
The dead caption bytes are at `0x64ae88`
(`ev_84526e9dfb2ceb69a3b11c8a87f7507768fdf465d50fba45d40777aceb9b163a`).
The dialog helper at `FUN_00478c90` posts the shared one-OK information
sheet; no new sprite is staged by this path. The Loading cover remains
the `MusicLoading.ojs` overlay mounted by init. Instruction order and
return words: `ev_1a7105e137c32d1b6ffa8541cdc4100eb257d1c9746bafacd19af3c3e5df0e3a`.

`FUN_004ead50` tests that return word at `0x4ead72`:

- word `0` (refusal): **no `0xfac` (4012) send**, no 25 s timer; it issues
  vtable `+0x40(0x12, 0x67, 0, 0)` at `0x4ead76`. Command `0x67` is
  forwarded by `FUN_004e5250` (VA `0x4e5250`, file `0xe5250`) to
  `FUN_004de400` (VA `0x4de400`, file `0xde400`). With argument `0` — not
  the `Playing_Exit` control `0x1b200001` — that handler clears the note
  slots and sends vtable `+0x84(0xbbd, 0)`, i.e. wire **3005 leave**, with
  exit word 0. So the client bounces back out of the room; the sheet
  paints over Loading until the server answer. Evidence:
  `ev_d7e3ac0adaff24b13e5e5401693ceff7cf31a0102cec9a0788a09ed989a3e91c`,
  `ev_0ba9bbfe90b7209847037aeeb41067115c3b177db0621fa96167a60c7924fba1`,
  `ev_57bdf8c089f2b96b9f22fb3141277c828f914cd52da4400ce968cb6199576fae`.
- word `1` (chart accepted): sends `0xfac` (4012) at `0x4eadcc`, then
  arms `FUN_00411ea0(state+0x530, 25000, 1)`; the `+0x530` field is the
  assembly operand at `0x4eadf5`. On expiry the caption at `0x64b348`
  (file `0x24b348`, `ev_d390f6d1996cd3d9f0a4b82414bf6e91c6aa636be8e7a26e761623f3bd96015a`)
  is posted through the same helper and command `0x67` runs.

This corrects the earlier statement in `docs/parity/loading-statics-dossier.md`
(section F1) that both text dialogs were dead on this chain. The status
word *is* an argument, but the branch comparator reads the parser's EAX,
which the cookie helper preserves; the `1` caption is reachable. The
`2` caption remains dead. The exe is the oracle; the contradiction is
recorded here rather than silently merged.

## Port and guards

- `ScreenGame::refuse_loading_chart` posts `LOADING_CHART_REFUSAL_MESSAGE`
  through the existing one-OK information sheet and latches the gate.
  When the rejection is staged before the 4011 edge (our master fetches
  the chart on the select answer, in Waiting), the sheet is deferred to
  `enter_screen(Loading)` so the player's Waiting Confirm is not eaten.
  `paint_loading` draws the sheet over the cover. Title substitution is
  not ported; the static English caption follows the owner's modern-font
  decision, with glyph rasterization explicitly not an exe-parity claim.
- `OnlineSession::refuse_loading_chart` is called by both live chart-failure
  callers (`resolve_song_select` and `stage_guest_room_song`).
  `flush_loading_exit_leave` sends the paired 3005 once from the
  Loading gate (refusal or timeout) and keeps the sheet when the send fails.
- Seam+frame guard:
  `screens::game::game_tests::refused_chart_paints_the_re_download_sheet_and_holds_loading`.
- Deferral guard:
  `screens::game::game_tests::a_chart_refused_in_waiting_posts_its_sheet_on_loading_entry`.
- Scripted-gateway guard:
  `session::session_tests::uninstalled_guest_chart_posts_the_refusal_and_leaves_without_4012`.
- Mutations ran red (exit 101): caption literal changed, 3005 flush
  disabled, and deferred sheet post disabled.

## OPEN

- No qualified invalid-pick capture or hashed refusal frame exists; the
  exact on-screen pixels and the 3005 answer timing stay unverified by a
  rig. Statics name the caption and the wire order.
- The `0x64ae88` expired-purchase caption has no reachable trigger on
  this chain; finding one needs a new trigger hypothesis and a fresh REA
  read or a live probe.
- Dynamic insertion of the selected song title into the caption is not
  ported (modern static text renderer).
- Unresolved computed/indirect calls are absent from Ghidra's resolved
  xrefs; "no other trigger" is not a whole-exe claim.
