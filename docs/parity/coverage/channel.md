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

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves when its control code appears in a placement from the production stage call; otherwise it needs an OPEN row below with a reason and a next evidence step.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `STATE_CHANNEL` | 31 | 0 | 31 |

### OPEN paint ids

| id | block | reason |
|---|---|---|
| `IDC_BACK_SCHANNEL_1` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_ANI` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_COUNT1` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_COUNT10` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_COUNT2` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_COUNT3` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_COUNT4` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_COUNT5` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_COUNT6` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_COUNT7` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_COUNT8` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_COUNT9` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_IN1` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_IN10` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_IN100` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_NUMBER1` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_NUMBER10` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_NUMBER100` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_WHOLE1` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_WHOLE10` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_IMAGE_SCHANNEL_WHOLE100` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_TEXT_SCHANNEL_TITLE1` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_TEXT_SCHANNEL_TITLE10` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_TEXT_SCHANNEL_TITLE2` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_TEXT_SCHANNEL_TITLE3` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_TEXT_SCHANNEL_TITLE4` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_TEXT_SCHANNEL_TITLE5` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_TEXT_SCHANNEL_TITLE6` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_TEXT_SCHANNEL_TITLE7` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_TEXT_SCHANNEL_TITLE8` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |
| `IDC_TEXT_SCHANNEL_TITLE9` | `STATE_CHANNEL` | Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call. |

First unresolved id per block with OPEN ids:
- `STATE_CHANNEL`: `IDC_BACK_SCHANNEL_1` — Code-only lobby channel: no `State::Channel` staging row and every entry is art-less; the exe mounts `DIALOG_CHANNEL_INFO` over the planet board (`docs/channel-fill.md`). Next step: pin a live state mount before adding a stage call.
