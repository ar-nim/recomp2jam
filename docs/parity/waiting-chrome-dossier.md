# Waiting-chrome residuals (#883, #884) — static pins and shell fixes

Target: O2Jam 7.55 `OTwo.exe`, 5,029,888 B, SHA-256
`83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`.
`VA = file offset + 0x400000`. Tool: REA MCP, Ghidra 12.2, target
`target-83a045418b62.exe` (session evidence
`ev_696158c42763ef469cb735213401bf31c2ad2491166f43c4e42f3f17adba8e7d`).
No disassembly or copyrighted bytes are copied here; behavior is
described in our own words with file offsets and evidence IDs.
Geometry comes from the parsed `ControlList` + `State_Waiting.bnd` pairs,
never from literals in the painter.

## 1. Random `?` cards — PINNED (both issues)

- `FUN_004ad350` (entry file `0xad350`, dossier
  `ev_b3755aabd025cdf0f695783ed706bffc07583d1d9a89dc36ce38a9021d0ee096`)
  is the song-change applier. It range-checks the low 16 bits of the room
  word, then branches on the variant nibble (the high 16 bits):
  - unflagged word: `RANDMAP` (`0x1650004F`, control-search matches at
    files `0xad46d`/`0xad555`) takes frame 0; it composes the
    stage-numbered `Wait_Effect<1|2>_1.ojs` / `_2.ojs` from the low-word
    parity (zero folds to 2), using the strings at file `0x249868` and
    the table at `0x2496b0`.
  - random song: `RANDMAP` takes frame 1 and the two effect controls
    `EFFECT_1/2` (`0x16500045/46`) receive the fixed bodies
    `Wait_Effect_Rand1.ojs` / `Wait_Effect_Rand2.ojs` (strings at files
    `0x24988c`/`0x249874`, instruction matches for the two control
    codes at files `0xad75b`/`0xad795` and `0xad872`). The same function
    then sets a frame on each of those two controls and starts their
    animation.
- Entry default (v10 re-pin, corrects the v10 room-song condition):
  `FUN_004aac80` (Waiting entry, file `0xaac80`, dossier
  `ev_c5761f68c58d3061d3b7fb30998b533336200f6d93b4f66452008c529664eb11`)
  calls the role setup, then seeds the LOCAL selection word
  `DAT_007789dc` from `FUN_004bb2c0` whenever that word is zero. The
  condition does not read the room song word. `FUN_004bb2c0` (file
  `0xbb2c0`, dossier
  `ev_17124597c0cfc47ad96457d9127450d22f7ab63df25d149977533df277b757ed`)
  always ORs `0x80000000` into its result and falls back to
  `0x80000001`. Crucially, `FUN_004ad350` only applies a word whose low
  16 bits are `< 0x25`; a 4001 room song id 757 (`0x2F5`) fails that
  range check and cannot replace the effect bodies. So the exe enters
  Waiting with a random-flagged local selection and keeps all three
  `?` cards even when host set 757/2/1 before entry, with zero clicks.
  This refutes both the earlier “random-only” assumption and the later
  `room.music_id == 0` gate.
- Byte scans for the two control immediates
  (`ev_e94fdec1fd56bf4579ed1d91f01ec6f92f4132f8d7192eaad95ad9ea630c73f9`,
  `ev_4587850db441cf3f7d097a6234e9d8d0ccf8e5b7f45d42be14ad880ce836359b`)
  place every reference in this applier or its music-select twin
  `FUN_004b3a70` (file `0xb3a70`). The same branch exists in both
  classes, so one pin covers the waiting-master and music-select cards.
- `ControlList_Interface.txt` (archive slot 1595) authors
  `IDC_IMAGE_SWAIT_EFFECT_1/2 0X16500045/46` without a sprite, and
  `State_Waiting.bnd` pairs them by ordinal `(code & 0xFFF) - 1` with
  rects 68/69 `(719,450)-(779,498)` / `(719,507)-(779,555)`. The code
  mounts the body; the `.bnd` owns the rect.
- Archive read-only inventory (`Interface1.opi`, slot 1269/1270):
  both fixed bodies are one raw RGB555 60x48 image at anchor `(0,0)`,
  colorkey `0x7D5F`, and carry the striped `?` card. The big card
  `Wait_Map_Random.ojs` (slot 1276) is a 89x65 copy of the same art.
- Shell fix: `set_joined_room` always sets
  `waiting_local_selection_random = true`, mirroring the exe's entry
  seed; `set_room_music` does not clear it, because a song id above the
  applier's `0x25` range cannot move the local effect selection. Only
  an explicit staged local pick (`set_selected_music`) clears the
  default. `captions.random` therefore stands without a click and the
  painter inks both staged effect rects from the staged Random card
  body. The body selection is presentation; the rects stay parsed.
  With no staged card body nothing is invented.

## 2. Bottom-left white chat bubble — PINNED (issue #883)

- The purple face is the staged `MESSENGER` button at bound rect 92
  `(668,569,40x24)`. The extra white bubble in our frame sits at rect
  94, `IDC_IMAGE_SWAIT_MESSENGER_ALRAM1 0x1650006C`, bound to
  `(657,545,34x29)` — the `Wait_Messenger_Alram_PopUp.ojs` body, not
  a room emblem or chat icon.
- `FUN_004c0690` (entry file `0xc0690`, dossier
  `ev_f04e5757fe3fa175927a4346b021eeddcea80bee8861aad01f48703be3192d42`)
  loops over `0x1650006B + index`, i.e. both lamps. A nonzero argument
  starts an 800 ms animation; a zero argument only calls the stopper
  `FUN_0042f4f0` (file `0x2f4f0`, dossier
  `ev_893e8c67a4c3d96a85b782534c997726522bb95056b4f13912bd8dd410cc5461`),
  which clears the animation word and restores its rest frame. It does
  not paint a lamp body. Callers
  (`ev_6b34fcb3365fc5560694f449ef0506473409dfaf499475fd4762102993a38f63`)
  are the Waiting `MESSENGER` press (`0x4b81e0`, file `0xb81e0`, with 0)
  and six messenger-dialog callbacks. No live alert stands in the
  quiesced pair, which shows only the purple button.
- Shell fix: both lamp bodies stay unpainted until an alert stands; the
  ON interval remains the existing 800 ms seam (individual animation
  frames stay OPEN — next step: one qualified messenger-alert capture).

## 3. START vs READY and the enabled skill arrows — PINNED (#884)

- The role gate is the local seat's `+0x30` master word, not peer
  presence or the local ready byte. `FUN_004ae350` (file `0xe350`,
  dossier `ev_aa74bced2e8264910180f80e1642cd4aa751dc3e64570b7ddb61ac7310b08663`)
  reads byte `0x77cd30` at file `0xe38e`: master enables START
  (`0x16202012`, file `0xe3d3`) and clears READY (`0x16202013`, file
  `0xe3ff`); guest sets READY frame 1 and disables START (file
  `0xe805`). This matches the earlier map in `docs/room-enums.md`.
- The writer is `FUN_005400b0` (file `0x1400b0`; batch dossier
  `ev_5e025271413ea6e8523be2e9a9deb39ad28191142fa97044d2ae98a4df31cba4`),
  which stores the argument at seat `+0x30`. Its network caller
  `FUN_00559b50` (file `0x159b50`, dossier
  `ev_3cad68dd2f4463f40bae572f3ca4f02b52cc547b6e95ee38d25a131d3eb2462b`)
  reads one byte from the 4043 live-state header, stores it as the local
  member id through `FUN_0053fff0` (file `0x13fff0`, dossier
  `ev_69f3bfa8aae5d068678fc9da08f3f0c49d9eb03301f911e739b4d8693063fdd0`,
  writing seat `+4` / `DAT_0077cd04`), then branches on that stored id
  when writing `+0x30`. The joined-room snapshot
  (3003 `RoomInfo`) carries the same word as `RoomMember.master`; the
  3007 leave promotion names the announced master id. Direct `0x77cd30`
  reads (`ev_767d75e2...`) and per-instruction reads
  (`ev_db71843f...`, `ev_3dacddb1...`, `ev_5e3f393e...`) confirm that
  the label, MUSELECT and START gate all read this word. Full IDs:
  `ev_767d75e2a70846b2454af133ecc6381b2381a371e62d4db57f7e199a04fc442f`,
  `ev_db71843f9bdf6408d7abb329b27e48fd3d694544bed0aae791487aa3f2104d8f`,
  `ev_3dacddb1fa9f00c69023493222c552c4fce035992aef48cef9c359b7636114f7`,
  `ev_5e3f393edc17f73450c45d19515f43e78a8b87095c7a083cc2b2fa1c1fef0434`.
- `FUN_004b4a00` (file `0xb4a00`, dossier
  `ev_7e1e50fd329664ebacb23214247916f1d24a559f0cafa686cba71759a3d8c547`)
  is the master arm: it enables START and all six skill arrow controls
  `0x16200050..55`, and clears the three gray skill covers
  `0x1650005B..5D`. `FUN_004b4d30` (file `0xb4d30`, dossier
  `ev_87a8bffa39dbb33077311ecd66b3aa361a2296690557ef09a83854814a6c2baf`)
  is the guest arm, but only its no-skill-selection branch disables all
  arrows and sets every skill cover to frame 1. With a skill selected it
  arms `SKILLSEL` and the first two arrows (`0x16200050/51`), disables
  the last four (`0x16200052..55`), and sets covers `0x1650005B/5C` to
  frame 2 and `0x1650005D` to frame 0. `FUN_00409bf0` (file `0x9bf0`, dossier
  `ev_694dfc15dd90b0d7d13d1aa9525d030825dfd20c458cdd894cca987bfcfe282a`)
  writes the control's `+0x24` arm word (1 enabled, 0 disabled); this
  is the enabled-state tint, not a new sprite frame.
- Archive inventory: `Wait_1/2/3SkillLeft/Right.ojs` (slots 1161-1166)
  hold the bright arrow art; `Wait_Cover_SkillLeft/Right.ojs` (slots
  1589/1590) hold the gray disabled arrows; `Wait_No_skill_Image.ojs`
  (slot 1280) is the X box. The quiesced exe frame shows bright arrows
  with gray X boxes; our guest-painted frame showed the gray covers.
- Shell fix: a 3007 handoff id wins over member rows; without a handoff,
  the joined snapshot's local `RoomMember.master` flag wins. When no
  seat claims master and no handoff stands, it keeps the seat-0 default
  for rooms staged without member rows. Both
  `ScreenGame::is_room_master` and the Waiting painter consume that
  helper, so START/READY, the enabled arrows and the master emblem
  agree with one wire field.

## Refutation / remaining OPEN

- The v6 master-name delta (`사람손` exe vs `서이이` ours) has OPEN cause.
  The earlier “different accounts” claim is withdrawn: the v3 and v6
  recipes both log in as user 1 and both hosts use user 3, so the
  attribution is unsupported. Per the owner A/B rule its next evidence
  step is wire plus server log from the two legs. No paint change is
  warranted either way.
- The messenger ON animation frames, the code-mounted normal-song
  effect bodies `Wait_Effect<songid>_1/2.ojs`, and the exact pixel path
  from the control `+0x24` word to the arrow tint remain OPEN. The
  enabled/disabled gate and the art bodies are pinned; a qualified
  alert/arrow capture is the next step for the frame-level claim.
- No v7 re-pair was run in this lane; SSIM impact is an expectation,
  not a measured result.

## Guards and red proofs (worktree `cb2/lane-waiting-chrome`)

| Guard | Red before fix | Green after |
|---|---|---|
| `random_song_inks_both_mini_cards_from_the_staged_card_body` | FAIL (`0` vs `255`) | PASS |
| `messenger_lamps_hide_at_rest_and_ink_only_on_an_alert` | FAIL (rest rects inked) | PASS |
| `wire_master_flag_paints_start_and_the_live_skill_arrows` | FAIL (`is_room_master` false) | PASS |
| `default_waiting_entry_inks_the_mini_question_cards` (no song and named 757) | FAIL (`0` vs `16711680` on 757) | PASS |
| `handoff_master_id_wins_over_stale_member_rows` | FAIL (local `+0x30` flag won) | PASS |

Logs: `~/scratch/waiting-chrome/red-random.log`, `red-lamp.log`,
`red-role.log`, `green-focused2.log`, `shell-lib2.log`.

## 5. v11 right-column residual (#883) — named deltas and fixes

Pair: exe `~/scratch/paired-shots-v3/states/waiting-master/exe.png`,
Rust `~/scratch/paired-shots-v6/legs/waiting-master/rust/states/waiting-master-p1.png`
(build `bc16c78`). Crop x 640–800, y 0–600; region masks and a
side-by-side sheet are in
`~/scratch/lane-waiting-right-column/`. The v11 structural score is
0.9897.

| Delta (exe → rust) | Control / source | Pin | Shell fix |
|---|---|---|---|
| Green top-bar caption blank, badge `HX1` red → yellow `<< Random 선택 >>`, badge `AX15` blue | `MUSICNAME` (`0x16400017`) and `LEVEL` (`0x1650001B`) read the room song's `0x7789d8 & 0xf0000000`, not the entry's local selection word | `FUN_004b2e30`, files `0x4b30a2`–`0x4b30cd` / `0x4b33d4`–`0x4b33e9` (caption dossier `ev_46c80b83…`, `ev_1ff89f1f…`); 4001 nibble writer file `0x15f2d0` | `waiting_random_song()` no longer ORs `waiting_local_selection_random`; the `?` cards stay on their own local word |
| `Random` label over the big card absent | `MAPNAME` `0x16400018`, bind rect 23 `(620,448,707,462)`; the applier's high-word branch centres the literal at rdata file `0x2498a4` | `FUN_004ad350` dossier `ev_2cb3a3c4386ec6191b3b1f10f7107e0e373d8f4e9fe0bfeb6383ee3e48d079f4` | `WaitingCaptions::local_random_selection` stages `Random` for the paired arena-0 room. Non-zero arena + Random stays OPEN (next step: a named-arena capture). |
| No team highlight → amber tab on TEAM B | Entry frame-resets all eight buttons `0x16201004..0B` in **both** role branches; the press mapper lights the pressed button on both gated and send paths | `FUN_004ae350` dossier `ev_83890fdaf7a78e5e407a0ec988be21b436ae07be163e8fbbad1b0ec028c58ffd` (review dossier `ev_5905bbd…`); `FUN_004b22d0` dossier `ev_dad8a2f721eb43d34c2a7ce07432e938264c3f5eaeb5d3454a3078d1ffa115ad` | dark at entry; a local team press arms the highlight for master **and** guest |
| Team tiles stacked bright (cell_3_0 10.0575%) → baked dim tiles, B lit | Unlit team buttons paint **nothing**: entry `FUN_0042f870(0,0)` publishes no record (unsigned clamp in `FUN_0041e0f0`), so the backdrop sheet's baked tiles show; the entry highlight lights the own wire team (`FUN_004b06a0` → `FUN_0048c890(code,1)` → `FUN_004f72b0(1)`) and a press moves the light (`FUN_0048c810`). Lit face = `Wait_Team?.ojs` record 1 | `FUN_004b06a0` `ev_67fb29dc380edbb85468a440287478d44d8a607dbe8e4f706b7a7adee5f63d36`; `FUN_0042f870` `ev_5ce481b19cedfc77173eb562628599d0cb09e3dffe86654b272a3059f60e50d7`; `FUN_0041e0f0` `ev_82c9f28a0a4927918aa92a415ae33ffc6c06392580efd38cef84f158c9e70fd0`; `FUN_0048c810` `ev_e9f783fce3671c057d37820439860dbf27036d606c2c75100eee35d4c61e0b23`; `FUN_004f72b0` `ev_32b42c57ab3e4965716db0ec9b9fe5a1743a86e4fc3cbaabf3aa6100374a8dbe` (2026-12-10, waiting-c30; paired captures pin B pixel-exact to record 1 and unlit tiles pixel-exact to `State_Waiting.ojs` rec0) | backdrop pass excludes the eight team buttons; `paint_waiting_team_highlight` paints record 1 on the room's wire team only. The amber-cursor stand-in is withdrawn. Cell_3_0 residual 1.0875% = banner glyphs (font-metric class). Rest-frame record after a press stays OPEN (next step: one exe capture after a team switch) |
| Dark skill arrows → bright arrows | Guest skill covers `0x1650005B..5D` (bind rects 90..92) take frame 1 over the arrow bodies | same batch; art `Wait_Cover_SkillLeft/Right.ojs` | `paint_waiting_guest_skill_covers` paints record 1 after the generic pass |
| No purple corners on the speed row → thin purple corners | `SPEEDBUTTEONINACTIVE 0x1650006F` (bind rect 110) is shown by the state-3 branch and reset to frame 0 by state 2 / the master arm (`docs/room-enums.md` §"Waiting master gate"); the body has one record | same batch, state-3 branch | the generic stack is skipped only for role 2 and the master; state 3 keeps the overlay |
| EFFECT_1 bright magenta border, EFFECT_2 dim → reversed | Applier mounts `Wait_Effect_Rand1/2.ojs` at bind rects 68/69; staged effect-button bodies carry bright record 1 and dim record 0 | `FUN_004ad350` `ev_2cb3a3c4…`, init `FUN_00495110` `ev_a3538fc8c72f4bcffda25b4568f09db915985864f597b5345bb29be5b50f08b9` | quiesced arena-0 border pass paints record 1 then 0. The click animation is OPEN. |
| BACK dark face → blue face | `0x16200002`, bind rect 1 `(711,569,794,593)`. Corrected in #934/T8: the quiesced crop equals record 0 of the full-canvas `State_Waiting.ojs` at that rect, not a record of the hot `Wait_Back.ojs` body; both real hot records are bright blue | code-reference scan `ev_cfdec478bf1c6aad889b118f2e8a91960000443bfa1be0354c4442e37ca5eda9` finds only a control pin in the missing-song path, **not** a frame setter | **PINNED presentation**: `paint_waiting_back_rest` cuts the baked sheet's record 0 at the bound rect; the hot body's second record stays for the press animation. The earlier synthetic-figure reading of `Wait_Back.ojs` record 0 is withdrawn (real archive bytes contradict it). Live-paint guard `live_waiting_back_rest_inks_the_staged_exe_plate_from_boot` |

Writer audit (2026-12-09) for the skill-cover row above: the guest
arm `FUN_004b4d30` (VA `0x4b4d30`, file `0xb4d30`; REA batch
`ev_17aabdd8f7daca28c7a169f05c2a5903eac93b8de7bf47bacb9caa81b62ea182`)
writes frame arg 1 on covers `0x1650005B..5D` through the setter
`FUN_0042f870` (1-based: arg 1 = layer 0) in both its
no-skill-selection branches, and frame args 2 / 2 / 0
(`0x5B`/`0x5C` = layer 1, `0x5D` = hidden) in its skill-selected
branch; the master arm `FUN_004b4a00` (file `0xb4a00`, same batch)
writes frame arg 0 (hidden) on all three. **Verdict: CONFIRMED**
for the landed shell value (guest rest paints layer 0, master
paints nothing). The skill-selected guest arm is now modelled by
`guest_skill_selected` with this rule: with the readiness word
`0x778a5c` at zero it takes the 2 / 2 / 0 branch only when the first
owned vector holds a kind-8 record (the scan stops at the first such
record); reaching the vector end without one takes the all-disabled
branch with frame arg 1 on all three covers. Correction 2026-12-11:
the loop condition was read as the find predicate; the listing
`ev_3c07431c469a2cee76ffa3359bade88efe29c9b32958e866822318c97783e92d` shows
the scan stops at the first kind-8 record and finding one takes the 2 / 2 / 0
branch.

The v6 master-name mismatch was a **content verdict**: both legs used
the same account, so a wire-plus-server-log A/B was the next evidence
step (owner rule); no paint change was warranted then. V13 keeps that
prior withdrawal and adds a paint source for the plate — see §6. It
does not reopen the account attribution.

Red proofs for all seven guards are in
`~/scratch/lane-waiting-right-column/red-proof-all.log` (each guard
fails when its exact behavior is mutated back). Both gate arms are in
`~/scratch/lane-waiting-right-column/` (`*-nodata*`, `*-data2*`,
`test-data5.log`). One stale data-arm guard in
`crates/recomp2jam/src/shots.rs` was updated to the corrected pin: a
plain pick keeps the shared caption byte-identical instead of
expecting the removed yellow random caption.

## 6. V13 music-select residual (#884) — named deltas, pins, fixes

Pair: exe `~/scratch/paired-shots-v3/states/music-select/exe.png`,
Rust `~/scratch/paired-shots-v6/legs/music-select/rust/states/music-select-p2.png`
(build `2cb52f5`, structural 0.9745). Diff map (threshold 30, 100 px
bands), masks and crops: `~/scratch/lane-musicselect-panel/`. Target
7.55 SHA-256 `83a04541…72c823b`; REA session
`ev_696158c42763ef469cb735213401bf31c2ad2491166f43c4e42f3f17adba8e7d`.
Full pin table: `~/scratch/lane-musicselect-panel/reports/rea-pins.md`.

| Delta (exe → ours) | Pin / verdict | Fix |
|---|---|---|
| Top-left plate `사람손` → `서이이` | **PINNED, was OPEN**: `FUN_004bcaa0` (file `0xbcaa0`) sets `IDC_IMAGE_SWAIT_CHCATEGORY 0x16500049` to frame `DAT_0076fc38 + 1` (`ev_6b57088a…`, immediate `ev_592fd517…`). The global is the five-emblem family index (file `0x48e2fb`, `docs/captures/static-play/pins.md`; xrefs `ev_5d228649…`); both legs click the EASY/H plate (136,88) = family 2. Six-record body has record 2 = `사람손`, record 5 = the last stacked body (`ev_8bea5f5b…`; `서이이` has no exe bytes, `ev_0d720380…`) | `WaitingCaptions::channel_family` (`WaitingChannelFamily`) from `ScreenGame::planet_selection()` (`HARD 0 / NORMAL 1 / EASY 2`); painter inks one record. Guard `the_picked_planet_family_inks_only_its_waiting_category_plate` — red `16711935` vs blue `255`, green after |
| Second mini-card border dim → bright magenta | `FUN_004ad350` applier (`ev_2cb3a3c4…`) mounts `?` bodies on the spriteless EFFECT_1/2 rects; both records of `Wait_Btn_EffectBottom.ojs` carry a magenta border (art inventory), so no frame makes the exe's dim border | Random quiesced pass paints only the top bright record and skips the exclusive toggle for arena-0 random. Guard `local_random_selection_lights_the_first_effect_card_record` — red magenta vs clear, green after |
| Seat 0 empty, seat 1 master/START/song-select/bright arrows/chat → two seats, guest READY/BPM/gray arrows/no chat | **Content, wire + server-log pinned** (owner A/B rule): exe `wire/room-stage.log` has S2C `3007 body=0001000000000000` (departing 0, promoted master 1) at 21:47:38 then `2007`; its `host/host.log` ends at `host guest JOINED` with no later opcode. Rust logs show neither event; `host/host.log` records `opcode 0BBF len=8 ... 0100000000000000` at 08:27:40. Both server-identity files show matched setup (host user 3, channel 0/0, WINEJOIN, 757/2/1), but different boots: PID 37333 vs 616689 — the verdict is matched setup plus each leg's own two logs, not a shared PID. Handler `ev_50242b6c…`; role `ev_aa74bced…`, skills batch `ev_b401b64b…`. Chat text appears in neither wire log; its local append source is **OPEN** (below) | No paint change. Our `promote_waiting_master` / `clear_waiting_member_seat` are already guarded by `solo_promoted_master_paints_the_start_face_not_the_guest_ready_face` and `handoff_master_id_wins_over_stale_member_rows` |
| Top-bar caption font, `Random` label, BACK face | Approved modern-font presentation choice (owner) / quiesced-pair rule with static setter still OPEN (BACK) | No forced paint change |

Chat append source stays **OPEN**: `FUN_0055d820` (3007 handler) has
`referenced_strings: 0` in REA (`ev_f1758b60a156a73195b00b422f96d127cae120e05ae3d33bb9924d6b5e2d8ae8`);
that evidence pins leave dispatch only, not chat generation. Next step:
pin the chat-list append call reached from the 3007/2007 handlers (xref
sweep from `LIST_SWAIT_CHAT 0x1680002B` / `TEXT_SWAIT_CHAT 0x1640003C`,
then one qualified leave capture with a memory read of the list object).

Both gate arms green in `~/scratch/lane-musicselect-panel/logs/` (`*-nodata*`, `*-data*`).
