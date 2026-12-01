# Channel

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

| behaviour | exe site | reads | status | evidence |
|---|---|---|---|---|
| row rects: 4 visible rows at dialog+0x94 (216,224,572,275 etc.) | `docs/channel-fill.md` (live memory read) | `CHANNEL_ROW_RECTS` / `CHANNEL_VISIBLE_ROWS` | `pinned` | `channel_row_hit_mirrors_the_pinned_row_rects`, `channel_visible_rows_pin_the_exe_dialog_row_count` |
| channel digits paint `channel_id + 1` in two wells | `docs/channel-fill.md` (rig capture) | `channel_digit` | `ported` | rig #304 |


| confirm payload: `ChannelLogin` 1004 carries raw (zero-based) `channel_id` after `gateway_id` | `FUN_0048e280` file `0x8e280` → 1004 send; `ChannelLogin` body | `CHANNEL_LOGIN_COMMAND`, `ChannelLogin::encode_body` | `pinned` | `channel_login_encodes_gateway_then_raw_channel_id` |
| NORMAL-mode notice raised when emblem handler's `FUN_004f7a10()` (this+0x58) == 1 | `FUN_0048e280` file `0x8e280` | `FUN_004f7a10`, `+0x58` | `pinned` | `relay_down_for` (relay_gate) |
| emblem press: lit emblem button (`0x19201002..06`) sets family index and enters Channel | `FUN_0048e280` file `0x8e280` | `PlanetAction::Emblem { band: Some }`, `PlanetBoardState::apply_action` | `pinned` | `lit_emblem_press_sets_the_family_band_before_channel` |
