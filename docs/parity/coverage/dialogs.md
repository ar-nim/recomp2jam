# Dialogs

Status ladder and rules: `docs/parity-static-coverage.md`.
Method: `docs/parity-method.md`.

## Paint-id census

Guard: `paint_declared_ids_are_staged_or_documented_open` in `crates/o2jam-shell/tests/paint_id_census.rs`. A declared paint id resolves when its control code appears in a placement from the production stage call; otherwise it needs an OPEN row below with a reason and a next evidence step.

| block | declared | resolved | OPEN |
|---|---|---:|---:|
| `DIALOG_CHANGENICKNAME` | 3 | 0 | 3 |
| `DIALOG_CHANGETITLE` | 3 | 0 | 3 |
| `DIALOG_CONFERENCE` | 3 | 0 | 3 |
| `DIALOG_EMOTION` | 7 | 0 | 7 |
| `DIALOG_EVENT` | 3 | 0 | 3 |
| `DIALOG_GIFTVIEW` | 16 | 0 | 16 |
| `DIALOG_MUSICINFO` | 21 | 0 | 21 |
| `DIALOG_QUESTION2` | 3 | 0 | 3 |
| `DIALOG_SKILLIINFO` | 11 | 0 | 11 |
| `DIALOG_WHISPER` | 3 | 0 | 3 |

### OPEN paint ids

| id | block | reason |
|---|---|---|
| `IDC_BACK_CHANGENICKNAME` | `DIALOG_CHANGENICKNAME` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_DIALOG_CHANGENICKNAME` | `DIALOG_CHANGENICKNAME` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_TEXT_CHANGENICKNAME` | `DIALOG_CHANGENICKNAME` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_BACK_CHANGETITLE` | `DIALOG_CHANGETITLE` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_DIALOG_CHANGETITLE` | `DIALOG_CHANGETITLE` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_TEXT_CHANGETITLE` | `DIALOG_CHANGETITLE` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_BACK_CONFERENCE` | `DIALOG_CONFERENCE` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_DIALOG_CONFERENCE` | `DIALOG_CONFERENCE` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_IMAGE_CONFERENCE_WEB` | `DIALOG_CONFERENCE` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_BACK_EMOTION` | `DIALOG_EMOTION` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_DIALOG_EMOTION` | `DIALOG_EMOTION` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_IMAGE_EMOTION_CONTENTS` | `DIALOG_EMOTION` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_IMAGE_EMOTION_PAGE01` | `DIALOG_EMOTION` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_IMAGE_EMOTION_PAGE10` | `DIALOG_EMOTION` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_IMAGE_EMOTION_TPAGE01` | `DIALOG_EMOTION` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_IMAGE_EMOTION_TPAGE10` | `DIALOG_EMOTION` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_BACK_EVENT` | `DIALOG_EVENT` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_DIALOG_EVENT` | `DIALOG_EVENT` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_IMAGE_EVENT_WEB` | `DIALOG_EVENT` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_BACK_GIFTVIEW` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_DIALOG_GIFTVIEW` | `DIALOG_GIFTVIEW` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_IMAGE_GIFT_PAGE01` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_IMAGE_GIFT_PAGE10` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_IMAGE_GIFT_TPAGE01` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_IMAGE_GIFT_TPAGE10` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_GIFT_CONTENTS1` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_GIFT_CONTENTS2` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_GIFT_CONTENTS3` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_GIFT_CONTENTS4` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_GIFT_CONTENTS5` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_GIFT_CONTENTS6` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_GIFT_SEND_DATETIME` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_GIFT_SEND_NICKNAME` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_GIFT_SEND_TITLE1` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_GIFT_SEND_TITLE2` | `DIALOG_GIFTVIEW` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_BACK_DIALOG_MUSICINFO` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_DIALOG_MUSICINFO` | `DIALOG_MUSICINFO` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_IMAGE_MUSICINFO_ALLCOM` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_IMAGE_MUSICINFO_ALLCOOL` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_IMAGE_MUSICINFO_CLEAR` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_IMAGE_MUSICINFO_GUIDIMG` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_IMAGE_MUSICINFO_MUSICIMAGE` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_IMAGE_MUSICINFO_RANKIMAGE` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_ARTIST` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_BPM` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_DATE` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_EDITOR` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_GANRE` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_LABEL` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_LAVEL_E` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_LAVEL_H` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_LAVEL_N` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_MAXSCORE` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_NOTECNT` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_RANKRESULT` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_MUSICINFO_TITLE` | `DIALOG_MUSICINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_BACK_DQUESTION2` | `DIALOG_QUESTION2` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_DIALOG_QUESTION2` | `DIALOG_QUESTION2` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_TEXT_DQUESTION2_MESSAGE` | `DIALOG_QUESTION2` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_BACK_SKILLINFO` | `DIALOG_SKILLIINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_DIALOG_SKILLINFO` | `DIALOG_SKILLIINFO` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_IMAGE_SKILLINFO_SKILLIMAGE` | `DIALOG_SKILLIINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_SKILLINFO_COUNT` | `DIALOG_SKILLIINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_SKILLINFO_DESC1` | `DIALOG_SKILLIINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_SKILLINFO_DESC2` | `DIALOG_SKILLIINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_SKILLINFO_DESC3` | `DIALOG_SKILLIINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_SKILLINFO_DESC4` | `DIALOG_SKILLIINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_SKILLINFO_DESC5` | `DIALOG_SKILLIINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_SKILLINFO_ITEMNAME` | `DIALOG_SKILLIINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_TEXT_SKILLINFO_SKILLNAME` | `DIALOG_SKILLIINFO` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_BACK_WHISPER` | `DIALOG_WHISPER` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |
| `IDC_DIALOG_WHISPER` | `DIALOG_WHISPER` | Block-self id: code low word 0, so the exe's `.bnd` pairing has no rect (`entry_takes_rect`, file `0x548640`, ev `3a869bb7…`); no placement, no paint. |
| `IDC_TEXT_WHISPER` | `DIALOG_WHISPER` | Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call. |

First unresolved id per block with OPEN ids:
- `DIALOG_CHANGENICKNAME`: `IDC_BACK_CHANGENICKNAME` — Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call.
- `DIALOG_CHANGETITLE`: `IDC_BACK_CHANGETITLE` — Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call.
- `DIALOG_CONFERENCE`: `IDC_BACK_CONFERENCE` — Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call.
- `DIALOG_EMOTION`: `IDC_BACK_EMOTION` — Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call.
- `DIALOG_EVENT`: `IDC_BACK_EVENT` — Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call.
- `DIALOG_GIFTVIEW`: `IDC_BACK_GIFTVIEW` — Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call.
- `DIALOG_MUSICINFO`: `IDC_BACK_DIALOG_MUSICINFO` — Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call.
- `DIALOG_QUESTION2`: `IDC_BACK_DQUESTION2` — Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call.
- `DIALOG_SKILLIINFO`: `IDC_BACK_SKILLINFO` — Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call.
- `DIALOG_WHISPER`: `IDC_BACK_WHISPER` — Parked dialog sheet with no production staging row and no live mount in the 7.55 captures (ADR-0012 census, `docs/dialog-frame-states.md`). Next step: pin a qualified live mount, then add a stage call.
