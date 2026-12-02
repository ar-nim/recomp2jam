# Parity census findings (Interface1.opi)

Method: `docs/parity-method.md`. The exe is the oracle; the pinned archive is
its data. No bytes from the archive are copied into this note.

## Measured 2026-12-02

`install-root/O2Jam/Image/Interface1.opi`: 75,100,702 B. Every `IDC_*` line is
a definition, including full-line `//` comments. There are 1,305 definition
lines and 1,302 distinct ids. Per distinct id, by kind token: 562 `BUTTON`,
354 `IMAGE`, 263 `TEXT`, 39 `BACK`, 27 `DIALOG`, 19 `BUTTON2`, 15 `EDIT`,
12 `STATE`, 8 `SCROLL`, 3 `LIST`.

Three ids carry two spellings: a commented-out scroll-subset name and an active
name. The census keeps one row per id, lists both names in that row, and uses
the active spelling to derive the subject. No id carries two different subjects.

`scripts/parity-census-scenes.tsv` (owner-authored, copied from main into this
lane) is the only subject-to-scene map. The generator reads it at run time; no
mapping is hard-coded in Python. The token after the kind is the subject. A
missing subject is `UNKNOWN`; `NOSUBJECT` in the TSV handles names without one.

## Authority contradiction, recorded not resolved

The TSV lists `MMS` twice with two different scenes (`messenger` and
`message`). Both lines are authoritative and cannot both fit one state column.
The generator maps a subject with conflicting scenes to `UNKNOWN` and reports
it with its size. One TSV line edit resolves it; the Python needs no change.

`DIALOG` occurs as a subject (`IDC_BACK_DIALOG_MUSICINFO`). It is absent from
the TSV, so it is `UNKNOWN`; the following `MUSICINFO` token is not guessed.

## Proof log

Generated from the data (1,305 definitions, one row per distinct id):
`TOTALS: ids=1302 interactive=619 paint=683 states=19`. Interactive is
`BUTTON 562 + BUTTON2 19 + EDIT 15 + SCROLL 8 + LIST 3 + STATE 12`; paint is
`IMAGE 354 + TEXT 263 + BACK 39 + DIALOG 27`. Scene counts: avi 2, channel 78,
event 4, info 4, item-shop 200, lanking 74, messenger 137, music-select 157,
music-shop 100, myroom 152, options 73, password 6, payment 27, planet 18,
playing 12, question 10, result 8, room 102, waiting 116, UNKNOWN 22.

`python3 -m unittest scripts.tests.test_parity_census -v`: 5 ran, 5 ok, 0 skip.
With `O2JAM_INSTALL_ROOT=` (explicit empty root): 5 ran, 0 ok, 5 skip.

Stale-file mutation, run and restored:

```
FROM | 0x1A200041 | IDC_IMAGE_MMS_GEM_BUY | UNKNOWN | paint | OPEN |
TO   | 0x1A200041 | IDC_IMAGE_MMS_GEM_BUY | UNKNOWN | paint | CLOSED |
```

The guard went red (exit 1, 2 failures: stale-file comparison and status pin);
after restore, exit 0. Logs: `~/scratch/census-gen-proof/`.

`scripts/gate-check.sh --arm quick`: exit 0 on commit `4436f56a`, including
the script-test step that prints the UNKNOWN line. `scripts/accept-lane.sh
--base main`: exit 0; no Rust changed, so its mutation branch does not apply
(the Python stale-file mutation above was run separately).
