# Messenger

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`. Scene rows and named Guards:
`docs/interaction-census.md`. Re-screen of unreachable arms:
`docs/pins/control-screening.md` § Post-screen re-check (#1206).

The six sheets are staged at boot but none has a qualified exe mount frame.
Every row below is `pinned` for its static dispatch only. Live reachability
stays OPEN with the next evidence step "pin one mounted sheet frame per host,
then drive its staged rect through the window input path".

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| Main chrome tabs, note paging, send and close select the right action and event pair | file `0x61500` (`FUN_00461500`) | byte offsets: friend page `+0x518` (dword `+0x146`), chat tab `+0x51c` (dword `+0x147`), note page `+0x534` (dword `+0x14d`), note count `+0x538` (dword `+0x14e`), panel `+0x53c` (dword `+0x14f`); friend record stride `0x6a88`; close copies `+0xb8`/`+0xbc` from `in_ECX[0x14b]` into `FUN_00511c70()` (copy target OPEN); events 100/24/22; chat tap up `page>0`, down `page+4 < vector record count` | pinned (copy OPEN) | `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`, `ev_17ec889c1cc868834315c0aa956ff6cb352ae32df075297f6d8b10d97a497f32`, `ev_759285e67bdcf19805919d5d9855e1fc7e3c6775ecba75fc6e45562bea612160` |
| Friend rows pick a chat tab for the matched roster friend, toggle a check flag or emit the row's text | files `0x60730`, `0x60f50`, `0x62670` (`FUN_00460730`, `FUN_00460f50`, `FUN_00462670`) | 11 rows; face array byte `0x460` (dword `0x118`) on the friend tab and byte `0x300` on the chat strip; name/check array byte `0x3b0` (dword `0xec`) toggling dword flag `+0x104`; action array byte `0x460` on the chat strip; roster stride `0x3c`, friend stride `0x6a88`; events `0x19`, `0x43`, `0x1a`; invite arms also read control data `+0x48`/`+0x4b` (shell lacks `+0x48`, OPEN) | pinned | `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee` |
| Note rows on the note tab emit a parent event or the row's sender/date text | file `0x61500` (`FUN_00461500`) | note-tab gate dword at byte `+0x510` (dword `+0x144`) == 1; note page byte `+0x534`, note count byte `+0x538`; eight rows; rect byte offsets `0x280`/`0x180`/`0x200` (dwords `0xa0`/`0x60`/`0x80`), 16-byte stride; body press posts parent event code `0x35` with argument `row + note_page*8`; name/date rects post event 24 subtypes 4/6, text word `+0x9c` | pinned | `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee`, `ev_17ec889c1cc868834315c0aa956ff6cb352ae32df075297f6d8b10d97a497f32`, `ev_759285e67bdcf19805919d5d9855e1fc7e3c6775ecba75fc6e45562bea612160` |
| Note dialog close/search/reply/save | file `0x71430` (`FUN_00471430`) | CLOSE/CANCEL event 100, SEARCH parent event 9, REPLY copies 0x34 bytes `+0x209`→`+0x191`, SAVE new note posts `0x39` then close 100, byte `+0x352` stored branch posts no parent event and shows 3000 ms notice | pinned | `ev_79d30e78a14859d958e2ec438eafb45b1c8be34445d6d4374994afbe5eb514ee` |
| Emotion close/left/right | files `0x59e60`, `0x59fb0` | close posts 100 + hide `0xf`; left/right modulo `+0x180` count (exe has no zero-count guard, shell guard OPEN); refresh five labels | pinned | `ev_18d80274ae6f051ac3bc73b570646ce1e6f133a3abe7f977137f8f40e4dbe7e5` |
| Whisper OK/CANCEL | files `0x57970`, `0x517fb0`, `0x572c0` | OK gate `0 < len < 0x15`, close 100, parent sink `0xf`, 0x40-dword copy, no 2017 frame (shell 2017 codec contract OPEN); CANCEL close 100 + 16-bit word `+0x18c` to `0x7795f4`; edit cap `0x14` | pinned (arm) / OPEN (wire) | `ev_18d80274ae6f051ac3bc73b570646ce1e6f133a3abe7f977137f8f40e4dbe7e5` |
| Note dialog closes, focuses search, copies a reply body or saves with the stored-note notice | file `0x71430` (`FUN_00471430`) | events 100/9/0x39; reply copy `0x34` bytes `+0x209`→`+0x191`; flag `+0x370`; notice gate `+0x352` and 3000 ms | pinned | `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2` |
| Emotion close hides the sheet; left/right wrap the page index and refresh five labels | files `0x59e60`, `0x59fb0` (`FUN_00459e60`, `FUN_00459fb0`) | page count `+0x180`, index `+0x184`, modulo on both turn arms, close event 100/subtype `0xf` | pinned | `ev_2f5cc7b2749ef7e58db2681e14be11481b23ad9575a4bc30d859452ceefb5cd7` |
| Nickname lookup validates the typed name then posts search event `0x13a8` and closes | files `0x5bd50`, `0x402930`, `0x402eb0` (`FUN_0045bd50`, `FUN_00402930`, `FUN_00402eb0`) | forbidden bytes `'`, `"`, space, `&`; ASCII A-Z/0-9; DBCS lead `0xb0..=0xc8`, trail `0xa1..=0xfe`; length word `+0x388`; current name `+0x62`; two word lists | pinned | `ev_b023b934233eb6aaf8d14f7a6210e845a6ac84b23a7bd37e593d44aceaaf431c` |
EOF
python3 - <<'PY'
from pathlib import Path
p = Path('docs/parity-static-coverage.md')
s = p.read_text()
old = '- [Loading](docs/parity/coverage/loading.md)\n'
assert old in s
p.write_text(s.replace(old, old + '- [Messenger](docs/parity/coverage/messenger.md)\n'))
PY
bash scripts/check-parity-ledger.sh --baseline scripts/parity-ledger-baseline.txt