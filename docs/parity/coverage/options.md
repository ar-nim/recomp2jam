# Options

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| slider step: volume word steps by 4, clamped 0..255; first knob setter writes `GameBGVolume` and `BGVolume` together | `file 0x143bf0`-family → `0x43bf30`, `0x551710(..., 1)` | `GameBGVolume`/`BGVolume`/`NoteBGVolume`/`NoteKeyVolume` | `pinned` | `ev_d3068d91…` |

| apply/save: SAVE writes `NOTE` (NoteType, NoteTail), `MODE` (Mode), `LONGNOTEMODE` (LongnoteMode), `NoteScreen` (BlendHalf) in that order (`FUN_0043ab00`, file `0xab00`); DEFAULT resets in-memory values then saves and repaints (`FUN_0043ad20`+`0xab00`); EXIT discards (no `0xab00` call, dialog closes) | `file 0xab00` / `0xad20` / game tab arms `0x2f20000d`,`0x2f20000e` | `NoteType`/`NoteTail`/`Mode`/`LongnoteMode`/`BlendHalf` | `pinned` | `ev_23a12b92…` |
| key-binding tab: edits seven lanes (3K mode edits lanes 0,2,3 only, skipping index 1) and writes `Key`/`KEY_1..KEY_7` as DirectInput codes; SAVE rejects zero or duplicate active binds (`FUN_00439170`/`0x4394c0`) | `file 0x9170` / `0x94c0` / `0x95e0` / `0x8e80` | `KEY_1..KEY_7` | `pinned` | `ev_7aa795c5…` |
| live application: a slider click persists its volume word to `option.ini` immediately (`FUN_00551710(...,1)` writes `Sound`/`BGVolume` and cues the lobby track) and the new value is read back by the gain paths without a separate apply | `file 0x3bf30` / `0x551710` / `0x5517a0` | `GameBGVolume`/`BGVolume`/`NoteBGVolume`/`NoteKeyVolume` | `pinned` | `ev_4b8b883c…` |
| Sound-tab entry: `FUN_0043af70` stops scene music with the optional flag then selects cue id `0`; id `0` has no `BGM.ojm` record (mode-3 base `1`), so the lobby track must stop when the sheet mounts | `VA 0x43af70` / `file 0x3af70` (CDOptionSound vtable `0x6452bc`, slot `+0x58`) | volume words; selector `0x551850(1)` then `0x551820(0,1)`; silent push `-1` | `pinned` | `sound_tab_entry_stops_the_lobby_track_before_the_sound_knobs`; full read `ev_b74b4e30…` in `docs/audio-open-items-statics.md` |
| apply timing: Mode (/Mode), LongnoteMode and BlendHalf take effect only when SAVE runs - the save writes the ini and then copies the three words into the runtime fields `+0xa34`/`+0xa38`/`+0xa3c` | `file 0xab00` -> `FUN_0043ab00` | writes `+0x194`/`+0x198`/`+0x19c` then `DAT_00768128+0xa34/a38/a3c` | `specced` | `ev_2b8394c6382021fa1e3445c3b0d276de673a67a1d83771ab241fdb52c1b03f09` |
