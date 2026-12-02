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
| Main chrome tabs, note paging, send and close select the right action and event pair | file `0x61500` (`FUN_00461500`) | dwords `+0x146` page, `+0x147` tab, `+0x14d` note page, `+0x14e` count; friend record stride `0x6a88`, copied words `+0xb8`/`+0xbc`; events 100/24/22 | pinned | `ev_77ce5ea5b590915fb63abd28883e64d511d141ffbda129bc27bd95b81d01aa86` |
| Friend rows pick a chat tab for the matched roster friend, toggle a check byte or emit the row's text | files `0x60730`, `0x60f50`, `0x62670` (`FUN_00460730`, `FUN_00460f50`, `FUN_00462670`) | 11 rows, `0x10`-byte rect stride from `+0xec`/`+0x118`/`+0x300`/`+0x460`; roster stride `0x3c`, friend stride `0x6a88`; check byte `+0x104`; events `0x19`, `0x43`, `0x1a` | pinned | `ev_fc93d592ae4f862d79378a5ccdff078174760706f7f6da43692ea71c09fb9409` |
| Note rows on the note tab emit a parent event or the row's sender/date text | file `0x61500` (`FUN_00461500`) | byte `+0x144 == 1`; eight rows, `0x10`-byte rects at `+0xa0`/`+0x60`/`+0x80`; event `0x35 + row`, event 24 subtypes 4/6, text word `+0x9c` | pinned | `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2` |
| Note dialog closes, focuses search, copies a reply body or saves with the stored-note notice | file `0x71430` (`FUN_00471430`) | events 100/9/0x39; reply copy `0x34` bytes `+0x209`→`+0x191`; flag `+0x370`; notice gate `+0x352` and 3000 ms | pinned | `ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2` |
| Whisper OK validates the recipient then sends; CANCEL closes and saves its word | files `0x57970`, `0x517fb0` (`FUN_00457970`, `FUN_00517fb0`) | length `0 < len < 0x15`, `0x40` edit bytes, word `+0x18c` to global `0x7795f4`, opcode 2017 from `docs/net-protocol.md` | pinned | `ev_96765d47730665aa3d6ea8b22cc4637a98ea3cfd299f06f8dcce1f4488bece98` |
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