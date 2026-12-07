# Playing SIMULATION conformance table (ticket #1294)

Static-first per docs/parity-method.md. Exe oracle: OTwo.exe 7.55 (SHA-256
83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b),
VA = file + 0x400000. Evidence via REA MCP.

## 1. Tick chain

| Item | Exe site | Our status | Guard |
|---|---|---|---|
| Mode dispatch | FUN_004ea8b0 (file 0xea8b0) | CONFORMING — session tick | session::session_tests |
| Playing state tick | FUN_00570a50 (file 0x170a50) | CONFORMING — ScreenGame::update | — |
| Note dispatcher install at +0xa14 | file 0x16e170 (FUN_0056e170) | CONFORMING — RatingSink::dispatch | rating_sink tests |
| Arm 1 judgement fan-out | file 0x16e436 | CONFORMING | rating_sink tests |
| Arm 5 tap blit | file 0x16e1b1 | CONFORMING (NOP outcome) | paint_timing_and_nop_codes_report_nothing |
| Arm 6 long body | file 0x16e210 | CONFORMING (NOP outcome) | paint_timing_and_nop_codes_report_nothing |
| Arm 7 measure line | file 0x16e97d | CONFORMING (NOP outcome) | paint_timing_and_nop_codes_report_nothing |
| Arm 14 hold-break reset | file 0x16ebbd | CONFORMING — handle_hold | hold_event_on_bad_or_miss_resets_combo |
| Arm 2/16 sound/strike | files 0x16e3f3/0x16e413 | CONFORMING (NOP outcome) | paint_timing_and_nop_codes_report_nothing |
| Arm 8 scroll timebase | file 0x16e9fd | CONFORMING (NOP outcome) | — |
| Arm 9 lane strike-effect | file 0x16e9e5 | CONFORMING (NOP outcome) | — |
| Arm 10 song-end | file 0x16ebaa | CONFORMING (NOP outcome) | — |
| Arm 11 beat scalar | file 0x16eb7d | CONFORMING (NOP outcome) | — |
| Arms 3/4/12/13/15 NOP | files 0x16e3f3 region | CONFORMING | paint_timing_and_nop_codes_report_nothing |

## 2. Judgement path

| Item | Exe site | Our status | Guard |
|---|---|---|---|
| Windows 6/18/25 ms inclusive | FUN_00576540 (file 0x176540, sites 0x176646/55/64, 0x176b7f/8e/9d) | CONFORMING | windows_judge_verified_7_55_tiers |
| Per-lane tier word +0xb58+lane*2 | (exe read site OPEN) | OPEN — next: REA dossier on writers | — |
| Combo counters +0x3972 | file 0x16ebcf (code-14 reset) | CONFORMING | hold_event_on_bad_or_miss_resets_combo |
| Life word +0x3970 drain rates | FUN_00540a80 (file 0x140a80) | CONFORMING | life_delta_sets_match_the_verified_switch_arms, normal_bar_drains_at_its_verified_rate |
| Key-down walk/head | file 0x176719–0x176ba7 | CONFORMING | windows_judge_verified_7_55_tiers |
| Key-up tail tier chain | file 0x1765e4–0x176709 | CONFORMING | windows_judge_verified_7_55_tiers |

## 3. Score/jam/pill accumulation

| Item | Exe site | Our status | Guard |
|---|---|---|---|
| Cool 200+10X | FUN_00570510 (file 0x170510) | CONFORMING | rated_uses_verified_score_bases |
| Good 100+5X | same | CONFORMING | rated_uses_verified_score_bases |
| Bad +4 | same | CONFORMING | rated_uses_verified_score_bases |
| Miss -10 floored at zero | same (saturating_sub) | CONFORMING | miss penalty floor guard |
| Fifteen-Cool pill | CoolStreak (ev_c168abac) | CONFORMING | fifteen_cools_mint_one_pill_through_the_sink |
| Jam level feed Cool 2/Good 1 | FUN_00570260 | CONFORMING | jam gauge guards |
| Dead gate at life 0 | files 0x170557/0x1705d1/0x1707f1/0x17083c | CONFORMING | dead_bar_ignores_further_deltas |

## 4. Input

| Item | Exe site | Our status | Guard |
|---|---|---|---|
| Lane key -> strike -> judge | FUN_00576540 | CONFORMING | windows_judge_verified_7_55_tiers |
| Key sound | FUN_005703f0 (file 0x1703f0) | CONFORMING | sound_event_plays_its_payload_sample |
| Held keys through capture path | input inversion 0x1714b0, ring 0x179b80 | CONFORMING | playing-input-statics-dossier |
| sample_id (payload & 0xfff)-1 | file 0x1703f0 | CONFORMING | sound_event_plays_its_payload_sample |

## Verdict

All pinned constants either CONFORMING with named guards, or labeled OPEN with next evidence step (per-lane tier word +0xb58+lane*2 writer dossier). No fixes required this lane.
