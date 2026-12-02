# Planet

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| emblem board: five button rects (HARD/NORMAL/EASY/FREE/DRUM) in `State_Planet.bnd` rects 1..5, hit-tested by `planet_hit` | `docs/parity/planet.md` (bnd walk) | `PLANET_*_RECT` (side.rs) | `pinned` | shell constants + `static_planet_emblem_tests` |
| emblem pick cues ui effect slot 1 and enters Channel | `mod.rs` `planet_emblem_pick_cues_effect_one` | PlanetAction::Emblem | `ported` | shell test |

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves when its control code appears in a placement from the production stage call; otherwise it needs an OPEN row below with a reason and a next evidence step.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `DIALOG_CHANNEL_INFO` | 12 | 11 | 1 |
| `DIALOG_INFORMATION` | 3 | 2 | 1 |
| `DIALOG_MESSENGER_FRIENDADD` | 3 | 2 | 1 |
| `DIALOG_MESSENGER_INFORMATION` | 5 | 4 | 1 |
| `DIALOG_MESSENGER_MAIN` | 32 | 31 | 1 |
| `DIALOG_MESSENGER_NOTE` | 6 | 5 | 1 |
| `DIALOG_MESSENGER_POPUPMENU` | 2 | 1 | 1 |
| `DIALOG_MESSENGER_QUESTION` | 6 | 5 | 1 |
| `DIALOG_OPTION_GAME` | 4 | 3 | 1 |
| `DIALOG_OPTION_KEY` | 7 | 6 | 1 |
| `DIALOG_OPTION_SOUND` | 12 | 11 | 1 |
| `DIALOG_QUESTION1` | 3 | 2 | 1 |
| `STATE_PLANET` | 7 | 7 | 0 |

### OPEN paint ids

| id | block | reason |
|---|---|---|
| `IDC_DIALOG_CHANNEL_INFO` | `DIALOG_CHANNEL_INFO` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_INFO` | `DIALOG_INFORMATION` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_MESSENGER_FRIENDADD` | `DIALOG_MESSENGER_FRIENDADD` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_MESSENGER_INFORMATION` | `DIALOG_MESSENGER_INFORMATION` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_MESSENGER_MAIN` | `DIALOG_MESSENGER_MAIN` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_MESSENGER_NOTE` | `DIALOG_MESSENGER_NOTE` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_MESSENGER_POPUPMENU` | `DIALOG_MESSENGER_POPUPMENU` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_MESSENGER_QUESTION` | `DIALOG_MESSENGER_QUESTION` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_OPTION_GAME` | `DIALOG_OPTION_GAME` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_OPTION_KEY` | `DIALOG_OPTION_KEY` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_OPTION_SOUND` | `DIALOG_OPTION_SOUND` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_DIALOG_QUESTION1` | `DIALOG_QUESTION1` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |

First unresolved id per block with OPEN ids:
- `DIALOG_CHANNEL_INFO`: `IDC_DIALOG_CHANNEL_INFO` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_INFORMATION`: `IDC_DIALOG_INFO` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_MESSENGER_FRIENDADD`: `IDC_DIALOG_MESSENGER_FRIENDADD` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_MESSENGER_INFORMATION`: `IDC_DIALOG_MESSENGER_INFORMATION` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_MESSENGER_MAIN`: `IDC_DIALOG_MESSENGER_MAIN` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_MESSENGER_NOTE`: `IDC_DIALOG_MESSENGER_NOTE` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_MESSENGER_POPUPMENU`: `IDC_DIALOG_MESSENGER_POPUPMENU` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_MESSENGER_QUESTION`: `IDC_DIALOG_MESSENGER_QUESTION` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_OPTION_GAME`: `IDC_DIALOG_OPTION_GAME` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_OPTION_KEY`: `IDC_DIALOG_OPTION_KEY` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_OPTION_SOUND`: `IDC_DIALOG_OPTION_SOUND` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
- `DIALOG_QUESTION1`: `IDC_DIALOG_QUESTION1` — Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint.
