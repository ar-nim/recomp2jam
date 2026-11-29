## Loading gate (song select → play)

| Dimension | 7.55 expectation (evidence) | Shell status | Verdict |
|---|---|---|---|
| Composition | `MusicLoading.ojs`, Trebuchet/Arial fonts, song-table walk + clock arm (`FUN_004e47a0` file `0xe47a0`, ev `68d920c2…`); OJN decrypt + Vorbis init precede it (lifecycle §9) | Soak stages genuine planet art full-canvas (`loading.png`); bare `BOUND` makes full-bleed the documented fallback, but per-sprite native sizes are ignored (audit 23). Re-shot 2026-11-08: the walk threads the gate phases (entry plus staging/decrypt/decode/arm) through `loading_phase_status` with the staged catalog title/artist (song 757, `OJNList.dat` row through the CP949 decode (ticket #15 — real glyphs) and holds the clock-armed full fraction, so the frame proves the `with_status` path (252 px of new caption ink at the placeholder row, bar unchanged full). Ticket #16 (2026-11-10): the caption inks through the exe-pinned Trebuchet 27x65 cell (`Cell::Loading`, `0x4e47a0` `+0x524` per `docs/loading-type.md`/`docs/gdi-text.md`); Arial 7x14 keeps no cell (OPEN). The OJN/Vorbis legs are implemented file-side (`o2jam_file::loading`: select validation, staging extract names, OJN open, sample-format and channel checks; CLI `prepare_chart`/`load_gated_level`) and the walked OJN cover stages over the planet fallback (`stage_loading_cover`/`has_loading_cover`). Wall pacing now rides `LoadingGatePacing` from `docs/loading-wall-trace.md` (660 ms confirm, 300 ms handoff inside the 232-396 ms pin), advancing through `OnlineSession::poll_wire`; the four internal leg timings stay OPEN. Centred bar/caption rows are RETIRED (2026-11-29, #1089): no `.bnd` names the gate (bnd-audit 35) and the sprite-55 walk pins `MusicLoading.ojs` to one 800x600 body with no sub-rect; the exe's real indicators are the six baked bead slots measured below. No centred literals were painted (ADR-0003). Guards: `loading_stage_drives_all_gate_phases_with_catalog_caption`, `loading_shot_paints_staged_fraction_and_caption`, `loading_hand_session_holds_then_arms_and_hands_off`, `loading_caption_routes_through_the_display_cell`, `loading_cell_pins_the_gate_trebuchet_face`, `loading_paints_the_staged_walk_fraction`, `loading_paints_the_staged_song_caption`; smoke `docs/smoke/loading-hand-session.md` (hand-driven passage `loading→loading→playing` with trace hashes). Still OPEN: Arial cell; phase wall-clock pacing (Timing row); a qualified live gate capture with a stopped-state overlay-mount read (the wine-mono dialog blocked the one boot, #1176). Bar/dot rects are closed from the hashed frame below. Scoping #73 (2026-11-12): the OJNList trailer (719×300 B records + 148 B of 28 B `;HD`/date entries, per-difficulty levels +280–288) is minted as claim C40; its consumer sweep (#96) settles the `;HD` semantics — patch manifest vs dead data — alongside C17's pinned negative for the in-archive patch index (ev: `docs/loading-type.md` `0x4e47a0`+`0x524`, `docs/gdi-text.md`, claims A29/A36/C5/C11–C13, `loading.png` shot + `~/scratch` verify pass 2026-11-08) | PASS (R+G, v: 9692d41) (gate art + fonts + legs; dot rects closed from pixels; pacing OPEN with named next step) |
| Input | Host start triggers gate | Confirm is the S7 gate: it holds in Loading until the armed walk (validation `0x5718b0`, staging/decrypt/decode/arm phases, audio rig) passes; failures latch and hold the scene honest. Guards: `loading_hand_session_holds_then_arms_and_hands_off` (hand-driven passage with trace), `blocked_loaded_confirm_holds_the_solo_gate_in_loading` (no invented 4012, no Playing on a refused send) plus the hold/failure/armlatch leg guards (ev: guard `loading_hand_session_holds_then_arms_and_hands_off`, smoke `docs/smoke/loading-hand-session.md`) | PASS (R+G, v: 9692d41) (gate; live Wine validation of the full chain blocked by E2) |
| Timing | Select validation `0x5718b0` → staging `0x4f8b80` → decrypt `0x412180` → codec `0x54db40` → load screen | Gate phases threaded through `loading_phase_status` (S7), clock armed on the sample clock at Playing entry (ev: leg offsets `0x5718b0`/`0x4f8b80`/`0x412180`/`0x54db40`, timing rig recipe `~/scratch/planet-verify/`) | PASS (R+G, v: cb2/w171) (joined gate paced from qualified solo wall trace `docs/loading-wall-trace.md`: cover before confirm, 4012 at 660 ms, Playing 232-396 ms later; four internal leg timings stay OPEN; #620 records outer wall brackets below, never in-exe call durations) |
| Transitions | `Waiting → Loading → Playing`, `Loading → Waiting` | Implemented + tested (guards: `loading_hand_session_holds_then_arms_and_hands_off`, `loading_back_returns_to_waiting`, `flow_allows_every_documented_edge`) (ev: guards `loading_back_returns_to_waiting` + `flow_allows_every_documented_edge`, smoke `docs/smoke/loading-hand-session.md`) | PASS (R+G, v: 9692d41) |

## Four-leg wall brackets (#620) — one boot, not exe pacing

The static legs are named by the file-side pin: validation `0x5718b0`
(`validate_selection`), staging `0x4f8b80` (`stage_extract_name`), OJN
open/decrypt `0x412180` (`open_chart`), and codec init `0x54db40`
(`validate_sample_format` / Vorbis init). `scripts/wine-scene.py` cannot see
those calls in `OTwo.exe`. It stamps drive-observable cues on
`time.monotonic_ns()`: a read-only wire observer stamps `4011`/`4012` at
10 ms, and `LoadingFrameWatch.accept` stamps the first signature-passing
frame. Each leg gets an outer bracket; the brackets overlap and are never
summed into a gate span.

| Leg | Bracket start | Bracket end | One boot |
|---|---|---|---:|
| validation | host start command (C2S 4010 stimulus) | first S2C 4011 | 505.608 ms |
| staging | first S2C 4011 | first C2S 4012 | 413.805 ms |
| decrypt | first S2C 4011 | first accepted Loading frame | 444.835 ms |
| codec | first C2S 4012 | first accepted Loading frame | 31.030 ms |

The decrypt bracket was the largest in this boot; codec was the smallest.
These numbers describe one read of cue-order brackets, not the duration of
the four static functions inside the exe.

Conditions: build `c9b5671`, exe sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
Wine/Xvfb display `:150`, per-run null sink `rig_null_931576` with
`route=sink`, `on_default_sink=0`, `preboot_breach=0`, Memoryer PID 136698
(boot epoch 1795975940), guest uid 1 / host uid 3, music 757, dclick join,
and one boot at 03:11 local time. `loading.png` matched the #1178 hash
`454af50a8dd800d95f3893d72d942c7a149df5bf90a3afb8982508f6673eb668`.
The pack's TSV is `~/scratch/impl-2026-11-25/lane-rig-timing/boot-620/artifacts/loading-gate-timing.tsv`
(sha256 `0c051e319a89cdad787b4eb57c8a4ed8925d54e306cfb393098e00dad87021e4`).

One boot is one sample, and wall pacing moves with machine load; no
load-free window was established. Several boots on the same build in a quiet
window, with median and spread per leg, are needed before these brackets can
be treated as pacing. The runbook's N-200 budget bar is not met, so no budget
number is claimed. The exact handoff instant and the four in-exe call
durations stay OPEN.

## Gate bar/dot anchors (#1089, 2026-11-29) — CLOSED from pixels

Version pin: `OTwo.exe`, 5,029,888 B, sha256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`; REA 6.10.1 / Ghidra 12.2, analysis digest `547bdf93bd6e607cbb88c4dbd6133b7dc54ce7ab567c389324768dbdb3e68c2c`.

**Deviation.** The story asks for a stopped-state overlay-mount read or a bar-fill offset. Part A found neither; the exe has no runtime gate rect, so its indicators are baked cover pixels. A hashed qualified exe frame is the direct oracle for those pixels and replaces the mount read here.

**Static negative (kept).** No bar-fill offset or pinned bar/dot rect exists in the pins or the dossier. `0x4e47a0` has 21 resolved callees (REA `ev_2b7b99897d973fe6459a0160d2a783bbb44483d3b1c3b06daa5accd2cff0689c`, parent `ev_bc943506…`); each resolves to `FUN_00…` (`0x5f1ef0` is `_memset`), and `search_procedures (?i)fill` finds **0 rows** (`ev_2f24946eaf4a51b686b454f502121e2f47a219b44878b26dcc0bebc49d6634b4`). Bounded negative: PDB names are largely absent. The dossier (`ev_68d920c2…`) names the `MusicLoading.ojs` overlay mount at VA `0x64ae64` (via `0x4795a0`/`0x40d3d0`/`0x479750`) and no literal rect. The art walk (bnd-audit 35, channel-fill item 5) finds one 800×600 sprite-55 body at anchor `(0,0)`, no sub-rect.

**Measurement.** Frame `~/scratch/live-lane-1/t1b-loading/artifacts/screenshots/loading.png`, sha256 `b555123f6d099f64330f000ea52cd4f2eeeb3716f9fa4139a6bf362466eaaaed` (qualified exe pack P1). Pillow 13.0.0 and numpy 2.5.5. Crop `(620,180,780,280)`: ice-blue cores by `B > R+35 && G > R+25 && B > 120`, green cores by `G > R+50 && G > B+50`; six connected components give the core centres. From each centre a luminance-trough scan (`mean(R,G,B) < 30`) along its core row and column finds the dark bead outline. All six outer boxes are 24×24 inclusive. The old placeholder band `(200,272,320,28)` holds 0 green-dominant pixels.

| Gate slot | Inclusive box | Origin | Size | State in this frame |
|---|---|---|---|---|
| top row, bead 1 | `(641,197)-(664,220)` | `(641,197)` | `24×24` | ice-blue, unlit |
| top row, bead 2 | `(689,197)-(712,220)` | `(689,197)` | `24×24` | ice-blue, unlit |
| top row, bead 3 | `(738,197)-(761,220)` | `(738,197)` | `24×24` | **green, lit** |
| bottom row, bead 1 | `(641,237)-(664,260)` | `(641,237)` | `24×24` | ice-blue, unlit |
| bottom row, bead 2 | `(689,237)-(712,260)` | `(689,237)` | `24×24` | ice-blue, unlit |
| bottom row, bead 3 | `(738,237)-(761,260)` | `(738,237)` | `24×24` | **green, lit** |

These six rects are the gate bar/dot anchors. The lit dot is per-slot state drawn at the slot's origin, not a separate rect. The table lives in `crates/o2jam-shell/src/screens/paint.rs` as `LOADING_GATE_DOT_SLOTS`; no gate-dot painter exists yet, so this table is what the painter will read. Guard `screens::paint::paint_tests::loading_gate_six_bead_slots_match_the_hashed_exe_frame` pins box, origin, size and the lit set; moving any anchor turns it red.

**Still OPEN.** The one gate boot stopped at Wine's wine-mono install dialog (`#1176`); no new gate capture exists. A stopped-state overlay-mount read remains a cross-check, not a precondition for these pixel anchors.

## X/back taps inside Loading (#611, 2026-11-30) — two boots, bounded negative

Version pin: `OTwo.exe`, 5,029,888 B, sha256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`
(7.55). Statics lead: `docs/parity/loading-statics-dossier.md` §611 F3:
2021 stays OPEN with the `0x48fd20` / `0x491190` leads, 2022 has a bounded
negative; a live pixel/wire pair was still missing. This section supplies
that pair for the two named key arms. REA 6.10.1 / Ghidra 12.2, analysis
digest `547bdf93bd6e607cbb88c4dbd6133b7dc54ce7ab567c389324768dbdb3e68c2c`.

**What was tapped, and why.** The SendInput key arms were `x` (boot 1) and
`escape` (boot 2), one per boot. They are UI keys, not wire opcodes: 2021 is
a C2S `ChannelLogout` frame and 2022 is its S2C answer, so neither can be
"pressed" on the canvas. The read-only wire tap stayed up in both boots and
was read before and after each tap; the verdict below names what the wire
did, rather than injecting an opcode into the session.

Both taps landed on a judged Loading frame. Each BEFORE PNG is the #1178
signature frame, sha256
`454af50a8dd800d95f3893d72d942c7a149df5bf90a3afb8982508f6673eb668`,
pixel sha256 `89971b5d93f77ef1d76dbbb508e9a6157b0c53d8803c28495db329bb99586e11`.
The wire already showed `C2S 4012` and `S2C 4013` at that instant, so the
observation covers the post-confirm Loading pixels, not a pre-4012 frame.
Each AFTER frame was sampled exactly 10 paints later (10 fps x11grab,
`elapsed_ms` 855 / 850 measured around the SendInput pair).

| Boot | Arm | BEFORE sha256 | AFTER sha256 | AFTER label | changed_fraction | Wire added after the tap |
|---|---|---|---|---|---:|---|
| 1 (`~/scratch/impl-2026-11-25/lane-rig-input/boot1-x`) | SendInput `x` down/up | `454af50a8dd800d95f3893d72d942c7a149df5bf90a3afb8982508f6673eb668` | `1a9526d70c6279f145caaceec81614af8bc416b0a76598207af192cc7797bd8d` | Playing (visual read of the AFTER PNG) | 0.960 | `C2S 4050`, `C2S 4014`, `S2C 4015`, plus the 4048/4049 rounds already running |
| 2 (`~/scratch/impl-2026-11-25/lane-rig-input/boot2-escape`) | SendInput `escape` down/up | `454af50a8dd800d95f3893d72d942c7a149df5bf90a3afb8982508f6673eb668` | `243031a3eb767303a67646131dc47f4bd6019d4d2d0ff4e933842b01d6a98394` | Playing (visual read of the AFTER PNG) | 0.960 | `C2S 4014`, `S2C 4015`, plus the 4048/4049 rounds already running |

**Ranking of what changed.** Largest: the canvas leaves the loader art for
the play HUD (96% of pixels differ in both boots). Next: gameplay wire starts
(`C2S 4014` / `S2C 4015` in both; boot 2 had already logged `C2S 4050`
before the tap, boot 1 logged it after). Nothing changed on the leave keys:
`C2S 2021=False`, `S2C 2022=False`, `C2S 3005=False` in both boots. The two
AFTER PNGs differ from each other because the play scene animates; both show
the same scene. Boot 2's helper log names the delivered calls
(`opendesktop=0x54 ... key escape down`, `... key escape up`); boot 1 used
the same winegcc-built helper but the drive did not yet print helper detail
for keys.

**Verdict.** For a SendInput `x` or `escape` press on a post-4012 Loading
frame, the exe does not send 2021 or 2022, does not send 3005, and does not
exit early: the 4012 → Playing handoff continues. No guard was added or
corrected. The observation does not settle the pre-4012 window, the window
close button, or a click on a Loading X control; the Loading tick's
conditional exit command (`0x67`, gated by display flags and mode byte) is
still static-only. `2021 on X/back` stays OPEN with the F3 leads, and story
row `LOADING-BACK-X` is not closed by these two boots.

Conditions: build `6be18bd`, guest uid 1, host uid 3, music 757, dclick
join, row-dismiss auto, private Xvfb `:150`, lane-local Korean Wine prefix,
per-run null sink (`route=sink`, `peak_dbfs=0.0`, `preboot_breach=0`,
`on_default_sink=0`), Memoryer PID 136698, `RIG_LIVE_LOCK_TIMEOUT=120` set
under load. One boot is one sample; the two boots varied only in the tapped
key. The packs and drive/wire logs stay in git-ignored scratch at the paths
named in the table; hashes above are the citable record.
