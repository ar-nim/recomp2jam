# Playing song cues — strike, backing, and teardown statics (#1320 item 4)

Static-first audit of the sound the gameplay loop makes in the shipped
7.55 `OTwo.exe` (5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`).
`VA = file offset + 0x400000`. Behavior is described in our own words;
no decompiled text is reproduced. REA MCP with Ghidra 12.2, target
bound to the hash above (identity
`ev_6fb4f8cdb7c38fc0757e03d87ac32d5b96c20fe852c2d38cd7a083ba77aba1b6`).

This settles the five audit questions for the Playing loop: which
sample a strike plays and at what gain, the empty-press sound, the
long-note tick, the in-song gain routing between the four `Sound`
words, the fail/song-end teardown order, and whether a judgement-pass
Miss sounds. Three non-parities were ported; two residuals stay OPEN
with next steps below.

## The strike helper and its two gain terms

`FUN_005703f0` (file `0x1703f0`, evidence
`ev_a5c9e10369185a08f66caee1280c2e224a49eb9620dec114ddd74d727bceedd9`)
turns a full chart payload word into one voice cue:

- The played slot is `(payload & 0xfff) - 1`, or `(payload & 0xfff) +
  999` when payload bit 26 (`0x4000000`, flags bit 10) is set. Slots
  above 1999 are refused by the voice setter.
- Payload bit 24 (`0x1000000`, flags bit 8) selects the clear arm
  `FUN_00551cd0` (file `0x151cd0`) instead of a play: it stores a
  null sample into the channel slot (`FUN_00552590`, file `0x152590`,
  writes the pointer at `this + channel*4`), silencing that channel.
  Bit 24 is the tail marker, so a tail cue never sounds a sample.
- Otherwise `FUN_00551b20` (file `0x151b20`) stops and rewinds the
  channel voice, sets two terms, plays, and stores the sample
  pointer into the channel slot (channels 0..0x21; the value is
  refused outside that range, which no chart path reaches).

The two terms, both in hundredths of a decibel * -30 shaping:

1. **Pan step** — payload bits 16-19 (flags bits 0-3), default 8 when
   the field is zero: `(100 - step * 12.5) * -30`, driven through the
   voice's second setter (`FUN_0054cd20`, file `0x14cd20`).
2. **Volume step** — payload bits 20-23 (flags bits 4-7), default 16
   when zero: `(100 - volume * step / 255 * 6.25) * -30`, driven
   through the volume setter (`FUN_0054ccd0`, file `0x14ccd0`, the
   same setter the `NoteKeyVolume` writer `FUN_00551440` uses).
   `volume` is read fresh from `option.ini` on every cue
   (`FUN_00551580` file `0x151580` for `NoteKeyVolume`,
   `FUN_005516d0` file `0x1516d0` for `NoteBGVolume`), chosen by the
   played slot: below 1000 reads `NoteKeyVolume`, 1000 and above
   reads `NoteBGVolume`. At the defaults (word 255, step 16) the
   term is 0; a zero word gives -3000 (10^-1.5), never silence.

Evidence: batch `ev_a5c9e103…` (helper, voice setter, clear arm),
getters batch `ev_de2f4eccf768c20eb7a712d86a738693745e80f9e11c6b6b2b961b129b5279cc`,
setter batch `ev_44912d8e610d6aebfa5f9ad98ae10479069c8ac490fbff2774521dcfab4830fc`,
voice-wrapper batch `ev_5f30ef99f3a1053976a691311e304335f7d8f94aa9c09071c08332eb0e60a787`.

## Who calls the helper (the sink dispatch)

The rating sink `FUN_0056e170` (file `0x16e170`, evidence
`ev_8d12957b4dd9dbfc885335a496c71f49cff9f2b2b60bb6ee0a23cab5330b6b6f`)
gates and fans out every song cue. Channel = `lane + 2` for playable
lanes, the value-class kind (9+) for backing notes:

| Moment | Sink arm | Sound rule |
|---|---|---|
| Head/tap rated Cool, Good, or Bad (code 1, words `0x10`/`0x20`/`0x40`) | body calls the helper when bit 24 is clear | The note's own sample sounds at every tier; no per-tier gain. A pill-saved Bad takes the same sound arm. |
| Tail rated (code 1, bit 24 set) | helper call gated off; combo helper + code-14 bookkeeping instead | Silent. The release strike makes no sound. |
| Paired-tail kill (code 1, word `0x180`) | scorer only | Silent, always. |
| Expired note rated Miss (code 1, word `0x80`) | helper only when bit 24 is clear **and** mode word `0x77ee84` == 2 **and** song word `+0xb54` == 0 | Sounds in battle mode only; silent in NORMAL (0) and relay (1). `+0xb54` reads 0 in a live song with no reachable writer (`docs/audio-cue-inventory.md` OPEN-6), so the mode word is the live gate. |
| Backing/autoplay note due (code 2 from the scan `FUN_005763d0` file `0x1763d0`, site file `0x1764ed`; code 16 twin from the scroll-line scan) | helper when bit 24 is clear, channel = kind / lane+2 | The song's music samples (e.g. `o2ma757` BGM on 981-992) sound on the chart clock through the same helper, hence the same slot routing and gain terms as a strike. |
| Empty lane press (code 9, four sites in the judge walk `FUN_00576540` files `0x176eec`/`0x176f73`/`0x176ffa`/`0x177081`, evidence `ev_77e216d4dd6f7feaaba47a700dd5748ade4ba73de58f0a5b693b21970a6add22`) | helper unconditionally on the walk candidate record's payload | Sounds the candidate note's sample (the nearest unjudged record the walk selects); no judgement is written. No candidate (iterator at end) dispatches nothing — silence. A tail-bit candidate takes the helper's clear arm: channel stops, no sample. |

The judge walk also rates the release strike on the armed tail
cursor; that rating enters code 1 with the tail payload (bit 24), so
it is silent by the same gate.

## (b) Long-note hold tick: silent

The per-held-frame tick is the combo helper `FUN_00541620` (file
`0x141620`, evidence `ev_5f30ef99…`): it adds 10 to the long-note
bonus accumulator (unless the mode byte at `+0x33` is 6) and 1 to the
combo counter, and nothing else. No sink dispatch, no helper call.
The +10 tick is a score/digit event only.

## (c) Gain routing between the four words

- `GameBGVolume` drives only the scene-BGM voice (the lobby cue);
  it never reaches a song cue.
- `BGVolume` drives UI one-shots only.
- Song cues (strikes, empty presses, backing) split by **played
  slot**, not by origin: slot < 1000 reads `NoteKeyVolume`, slot
  >= 1000 reads `NoteBGVolume`, each combined with the payload
  volume step in the decibel term above. The writers mirror the
  split (`FUN_00551440` refreshes slots 0..999, `FUN_005515c0`
  slots 1000..1999, same batch `ev_44912d8e…`).
- The exe re-reads `option.ini` on every cue. Our client reads the
  staged `OptionsSettings` words (boot load + Sound-tab edits),
  which carry the same values unless `option.ini` is edited
  externally mid-run — recorded as a minor residual below.

## (d) Fail / song-end teardown order

Every Playing exit (clear, life-empty fail, give-up, disconnect)
runs the same release: state change releases the mounted Playing
state (`FUN_00477990` file `0x77990`, evidence
`ev_411068266272249afa08d4d11fbcaf223ea4528acbe3c2919d400655c65632c7`),
whose body `FUN_004d9070` (file `0xd9070`) calls, in address order:

1. `FUN_0056ff50` (file `0x16ff50`) on the song object at
   `[state+0x620]` — call site file `0xd9915` (guarded by the pointer
   test at file `0xd9900`, evidence
   `ev_c2bcd3dfc82e08f14d19d78434a79c3ab65287d1b9b27ece3cf72841636a5e85`;
   xref list `ev_b0a1c2620f61a7dd82f874358758cd5625269d77a179e97bb9780e09216490fe`).
   It persists both song volume words to `option.ini`
   (`FUN_00551440`/`FUN_005515c0` with the refresh flag clear) and
   frees the 2000-slot chart bank (`FUN_00551390`, file `0x151390`).
2. `FUN_0048a190` (file `0x8a190`) — call site file `0xd99d8` (xref
   list `ev_3cc8c25a28b07b07fa40ad28d86db2df2e1d461cb06b9114e39f75cda910ca49`).
   Its tail stops the scene voice (`0x551850(1)`) and then stops
   every UI one-shot slot (`0x551ae0` loops `FUN_00551a90` over all
   `0x34` slots).
3. `FUN_0056ff50` again on the second song object `[state+0x6d8]`
   (two-song arms; call site file `0xd9f18`).

No terminal arm stops chart voices explicitly; chart samples are
short and their buffers die with the bank free. Our shared seam
(`ScreenGame::stop_playing_audio`) drains the queued cues, stops the
scene voice, then clears the one-shot queue — the same audible
order (scene stop before one-shot stop), reached from every exit
including the life-empty fail.

## Verdict table

| # | Question | Exe rule | Ours before this lane | Verdict |
|---|---|---|---|---|
| (a) | Strike sample | Payload-derived slot; Cool/Good/Bad all sound the head sample; tails silent | Same sample/tier behavior; release silent | **Parity** (sample choice) |
| (a) | Strike gain | Per-cue decibel term (volume step × word by slot) + pan term | Flat linear `NoteKeyVolume/255` for every strike | **NON-PARITY → ported** (volume term; pan OPEN) |
| (a) | Empty press | Code 9 sounds the walk candidate's sample; silent with no candidate | Closest unjudged note in lane sounds; silent with none | **Parity** (gain rides the (a) port) |
| (b) | LN hold tick (+10) | Score/combo only, no sound call | Silent ticks | **Parity** |
| (c) | In-song routing | By played slot (< 1000 `NoteKeyVolume`, >= 1000 `NoteBGVolume`), fresh ini read per cue | By pump origin (strikes `NoteKey`, backing `NoteBG`) — backing 981-992 read the wrong word whenever the words differ | **NON-PARITY → ported** (per-cue routing + decibel curve; fresh-read residual OPEN) |
| (c) | Scene vs song words | `GameBGVolume` scene only, `BGVolume` UI only | Same split | **Parity** |
| (d) | Teardown | Bank free + volume persist, then scene stop, then one-shot stops; one seam for every exit | Drain, scene stop, one-shot clear; one seam for every exit | **Parity** (audible order); volume-persist timing residual OPEN |
| (e) | Judgement-pass Miss | Sounds only in battle mode (`0x77ee84` == 2), tail bit clear | Silent in every mode | **NON-PARITY → ported** (battle arm) |

## Ports landed (this lane)

- Payload flags ride the chart path: `LevelChart`
  `hit_onsets_with_flags_ms` / `backing_onsets_with_flags_ms`
  (`o2jam-game`), `LivePlay::new_with_flags`, `QueuedSound { sample,
  flags }` queues in `o2jam-shell`; loaders (`session.rs`,
  `main.rs`) use the flagged onsets. Retry restores flags with the
  chart and the backing schedule.
- `InSongMix::cue_gain(sample, flags)` computes the exe decibel term
  with per-slot word routing; both pumps (`pump_sounds`,
  `pump_backing_sounds`) apply it and skip tail-bit payloads. The
  older linear word gains remain for the scene/UI paths.
- Battle-mode Miss arm: `LivePlay::set_miss_sounds` (wired from
  `room_team_play()` at chart load, the same mapping the Result web
  arms pin for mode word 2) and `RatingSink::set_miss_sounds` in
  `o2jam-game` gate the expired-Miss cue identically.

Guards (backend cue index + gain read at the `AudioBackend` seam,
null sink throughout):

| Guard | Live chain | Pin |
|---|---|---|
| `song_cues_route_gain_by_played_slot_not_by_pump` | chart+backing load → `strike_at`/Playing paint → pumps → `play_key` | `FUN_00551b20` slot split; backing 981 unity at `NoteBGVolume`=0, high-bank strike floors, tail-bit backing silent |
| `key_strike_gain_reads_the_payload_volume_step` | flagged chart → `strike_at` → `play_key` | volume step 8 → -1500 hundredths dB; zero field → step 16 unity |
| `key_strikes_play_at_the_game_effect_gain` (updated) | Sound-tab steps → `strike_at` → `play_key` | decibel curve replaces the old linear pin (word 0 → 10^-1.5) |
| `battle_room_expired_miss_sounds_through_the_strike_pump` | Live room → chart load → empty-lane strike expiry → pump | sink `0x80` arm battle gate; NORMAL stays silent |
| `battle_mode_expired_miss_queues_the_payload_cue_with_flags` / `expired_miss_queues_no_sound_outside_battle_mode` | `LivePlay` seam | same arm at the queue |
| `held_long_note_ticks_bonus_without_queueing_sound` | hold strike → advances | combo helper silence |
| `rating_sink::miss_sounds_only_under_the_battle_arm` | sink seam | same gate in the sink model |

Mutation proof (`scripts/mutate.sh`): reverting the backing pump's
gain to the linear `song_bgm_gain()` made
`song_cues_route_gain_by_played_slot_not_by_pump` fail (exit 101);
tree restored clean.

## OPEN residuals (next evidence steps)

1. **Pan term** — payload bits 16-19 set the voice pan through
   `FUN_0054cd20`. Our backend has no per-cue pan arm. Next step:
   add pan to the playhead mix and verify with a flagged-note
   capture (right/left extremes) on the owned sink.
2. **Channel-slot mono retrigger** — the exe plays one sample per
   channel slot (stop + rewind on retrigger, `FUN_0054cbb0`); our
   `play_key` mixes polyphonically, so rapid same-lane repeats
   overlap where the exe cuts. Next step: channel-aware mixing in
   `PcmQueue` keyed by the sink channel (lane+2 / kind), verified by
   cue-index reads on a rapid retrigger leg.
3. **Fresh ini reads** — the exe re-reads `option.ini` per cue; ours
   reads staged settings. Only an external mid-run edit diverges.
   Next step: ride the settings reload the options dialog already
   performs, or document as accepted.
4. **Volume persist at release** — the exe writes both song words
   back at Playing release (`FUN_0056ff50`); ours persists on dialog
   save. Values are identical in normal flow. Next step: none
   audible; noted for completeness.
5. **Code-9 tail candidate** — the exe walk can select a separate
   tail record (bit 24 → channel clear, no sample); our pending
   model pairs tails into hold spans, so an empty press near a lone
   tail sounds the head model instead. Next step: only if a capture
   contradicts; the paired-tail model is prior-lane pinned.
