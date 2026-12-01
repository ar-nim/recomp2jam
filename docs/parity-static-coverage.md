# Static coverage ledger

Every state's player-visible behaviour, and how far each function is from a
ported, pinned implementation. Method: `docs/parity-method.md`.

Status ladder per function:

| status | meaning |
|---|---|
| `found` | located in the exe (VA or file offset known), nothing written yet |
| `specced` | described in our words with offsets, strides, constants and an evidence id |
| `ported` | encoded in Rust, constants named |
| `pinned` | unit test reads the PRODUCTION item and fails if it drifts (`mutation run, not reasoned`) |

A constant no code consumes is documentation, not parity: it may be recorded here, but it cannot lift a row to `pinned` on its own.

Coverage is the count of `pinned` rows over the total rows a state needs.
Frames and rig runs are a regression net and never raise a row's status.

## Per-state files

Each state owns ONE file, so two lanes never edit the same ledger file and a merge never conflicts here.

- [Playing](docs/parity/coverage/playing.md)
- [Tutorial](docs/parity/coverage/tutorial.md)
- [Room](docs/parity/coverage/room.md)
- [Waiting](docs/parity/coverage/waiting.md)
- [Planet](docs/parity/coverage/planet.md)
- [Channel](docs/parity/coverage/channel.md)
- [Item Shop](docs/parity/coverage/item-shop.md)
- [Music Shop](docs/parity/coverage/music-shop.md)
- [Result](docs/parity/coverage/result.md)
- [MyRoom](docs/parity/coverage/myroom.md)
- [Options](docs/parity/coverage/options.md)
- [Loading](docs/parity/coverage/loading.md)

## How to add a row

1. Pull the function with the REA MCP (`batch_decompile`), never the CLI.
2. Write the behaviour in your own words; no pasted pseudocode.
3. Fill `exe site`, `reads`, `evidence`, and the status.
4. Port it and pin the constants; the status moves only when the work it names is done.
