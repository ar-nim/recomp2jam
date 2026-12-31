# Static coverage ledger

Every state's player-visible behaviour, and how far each function is from a
ported, pinned implementation. Method: `docs/parity-method.md`.

Status ladder per function:

| status | meaning |
|---|---|
| `found` | located in the exe (VA or file offset known), nothing written yet |
| `specced` | described in our words with offsets, strides, constants and an evidence id |
| `ported` | encoded in Rust, constants named |
| `pinned` | unit test reads the PRODUCTION item and fails if it drifts (`mutation run, not reasoned`) |

A constant no code consumes is documentation, not parity: it may be recorded here, but it cannot lift a row to `pinned` on its own.

Coverage is the count of `pinned` rows over the total rows a state needs.
Frames and rig runs are a regression net and never raise a row's status.

## Per-state files

Each state owns ONE file, so two lanes never edit the same ledger file and a merge never conflicts here.

- [Playing](docs/parity/coverage/playing.md)
- [Tutorial](docs/parity/coverage/tutorial.md)
- [Room](docs/parity/coverage/room.md)
- [Waiting](docs/parity/coverage/waiting.md)
- [Planet](docs/parity/coverage/planet.md)
- [Channel](docs/parity/coverage/channel.md)
- [Item Shop](docs/parity/coverage/item-shop.md)
- [Music Shop](docs/parity/coverage/music-shop.md)
- [Music Select](docs/parity/coverage/music-select.md)
- [Result](docs/parity/coverage/result.md)
- [MyRoom](docs/parity/coverage/myroom.md)
- [Options](docs/parity/coverage/options.md)
- [Loading](docs/parity/coverage/loading.md)

Cross-scene notes (one sheet, not a state):

- [Long-note combo visibility](docs/parity/playing-long-combo-visibility.md) — the `FUN_004e21c0` armed-chain show gate, the 1000 ms hide timer, the counter word and reset points, with the tier-3 guard and its red mutation.
- [Playing spec rows 9/17/18](docs/parity/playing-battle-result-statics.md) — key routing, the 4016 build and Result row arms, and the verdict-source contradiction, with the live legs each row still needs.
- [Playing exits and audio teardown](docs/parity/playing-exit-audio-statics.md) — the life-zero scorer gate, song-end marker, shared state-release teardown, and the failure-arm negative; the ported `enter_screen` seam with three backend-probed guards.
- [Playing spec rows 20–22](docs/parity/playing-battle-stats-hold-statics.md) — the 4015 value word before the place bytes, the Cool/Good-only 4014 jam gate, and the seat-local hold machine, with each live leg still OPEN.
- [Playing spec rows 57 and 70–78](docs/parity/playing-edit-control-statics.md) — image draw mode, room-row cells and captions, and the seven edit-control/IME arms: fresh exe reads, shell ports, tier-0 guards and ten assertion-red mutations. Each row's Tier 3 leg stays OPEN.
- [Messenger open arms](docs/parity/messenger-open-statics.md) — the
  Q&A scene-2 x/w deltas, the Room friend-control construction and the
  resolved-call negative for BGM coexistence, with tier-0/tier-3 guards.
- [Music info sheet](docs/music-info-sheet.md) — the exe's type-`0x17`
  messenger mount for `DIALOG_MUSICINFO`; client geometry staged, input
  mount still OPEN.
- [Gift view sheet](docs/gift-view-sheet.md) — the exe's 5018 scene
  type-`0xc` mount for `DIALOG_GIFTVIEW`; client geometry staged, the
  5018 answer mounts the sheet, and the four chrome arms answer from
  boot (gift-box gate, remaining-count reader and line split stay OPEN).
- [Parked dialog sheets](docs/parked-dialog-mounts.md) — real exe
  mounts on message types `0xb`/`0xd` (Emotion/SkillInfo) and `0xe`/`0xa`/
  `0x9`/`0x3` (ChangeNickname/ChangeTitle/Whisper/Question2); client
  geometry staged on boot, all input mounts still OPEN. The type-`4`
  title-press word contradicts the type-`0xa` mount and stays OPEN.
- [First ten re-scoped rig stories](docs/parity/rig-first-ten-statics.md)
  — static reads and guard names for the ten Playing rows in
  `docs/parity/rig-rescope.md`; frames remain a regression net.
- [Music Shop SEARCH / CASHFILLUP](docs/musicshop-search-cashfillup-statics.md)
  — the `0x1a20007c` local filter and the `0x1a200009` web-entry claim
  (`FUN_00556680`) with its `0x12` notice → cash-bill page chain. Port
  stages the request shape; runtime host/user-index sources stay OPEN.
- [Web-frame request statics](docs/parity/web-frame-request-statics.md) —
  `FUN_0057de00`'s POST/header navigation arm, the Jamcard/coupon control
  arms, and the negative ajax sweep; exact request line and page bodies stay
  OPEN. 2026-12-06 follow-up: the per-arm body split (`FUN_0045e010`
  cash-charge switch, `FUN_0045ea60` bingo, `FUN_0045f190` Q&A, `FUN_004c1b90`
  / `FUN_004f5730` Result arm, `FUN_004f38b0` billing) is specced, ported as
  `PageRequest` and pinned by two tier-0 guards; page bodies stay OPEN.
  2026-12-06 #1282: the Result arm's host is **created hidden** — style
  `0x80000000` without `WS_VISIBLE`, no `ShowWindow` in `CStateResult`'s
  `0x1bbd` arm, activation show arm skipped on state `7` — so the port
  stages that page with no stand-in and ends the mount with the Result
  scene; the two sheet arms keep their shown stand-ins.
- [Music-select sort, bulk and random statics](docs/parity/music-select-control-statics.md)
  — fresh reads of the `0x3e9b0` dispatcher, `0x4e4d0` sorter and
  `0x4ac50` CHECKALL arm. CHECKALL gained the exe's `+0x218` download
  gate and a red-proved guard. Wave 90 (#1224) settled the RANDOM ALL
  arm at VA `0x43ff59`: the mask byte `dialog+0x1b4`, the latch dword
  `+0x1b8`, the "any difficulty on clears all four" rule, the stored
  inverse and the missing-control skip, ported with a tier-3 leg and five
  tier-0 guards. The random-list rebuild (`FUN_004500d0`) stays OPEN: this
  client has no local random list to fill.
- [Audio OPEN items](docs/audio-open-items-statics.md) — static pass over
  dialog-open re-cue (negative), Sound-tab preview id `0` (ported guard),
  Tutorial record and Playing bank shape (OPEN with named next steps).
- [Result member rows and rank digits](docs/parity/result-rank-statics.md)
  — the team-rank pass (`FUN_004c49a0`), the rank-ordered row fill
  (`FUN_004c3120`) and the per-member row painter (`FUN_004c3b40`).
  Rank digit is ported and mutation-pinned; the `+0x2130` member gate
  and row sequence stay OPEN with a two-member stopped-state step.
- [Lanking region sources](docs/parity/lanking-statics.md) — static
  negative: the 2028 row fill is pinned, but no Lanking control, UI-event,
  rank-vector reader or paint path was found. Region ownership is staged
  BND/ControlList only; no cell ink is exe-pinned.
- [Two-member scenario sort](docs/parity/two-member-statics.md) — #672/#673
  read-side and #686 RETRY cover handoff are static-closable and pinned;
  #623/#655/#657/#659 need their named two-client captures.
- [Create-room click model](docs/create-room-click-model.md) — static-first
  read of the 7.55 oracle covering the per-control owner down/up
  timing (`FUN_00433840`: event 1/code 10 → primary vtable `+0x24` on
  down; event 2/code 10 → `+0x28` on release-inside), kind-`0xb000`
  three-record toggle faces (rest 1 / hover 2 / held 3), mode and key
  sentinel writes with two-wide radio pairs, one-shot `+0x20`/`+0x24`
  key-group arming and reset on a mode press, and CANCEL's unconditional
  close plus chat-edit focus. Evidence IDs
  `ev_25e1766ad83b95d887667b84c3a8e404650d13c2c1021a4a386d5f7ea6400410`,
  `ev_8e3790e202ae4dc04d0497b2c00e0e842c1fb66f979d02977c5ce7339eaee1ed`,
  `ev_e8d44eb9da79f557db480a2f7c91b2188e5d13f416b00282bc1dee01ac1c4795`,
  `ev_34fd2ff2c2b79275b5d647945471f3dc10dfb68ed26dffc6b63c02d7e535dff0`,
  `ev_0fc23cf2a59b383047b37371478d8040ca98a95150d3e35b58c36ca7fc5a1d0f`,
  `ev_b43a557c57ae84fda90c6e4b199192c6adfe563d44432b41b50173f65516b7c9`,
  `ev_6fb3d31a581b13de07659f6608b1d4e646b38905b5bdd4356e6d023b31682a0f`,
  `ev_b25e9f8cf889bcec8bbd8fafa02561f65bc728f6f0982f583b92023088d3ff59`,
  `ev_3d80eb305173b9e0b61f3cdfec4de76638bbf69ac683ab9502d7a63124da2549`,
  `ev_a17f810ffdbf1bfeb77891b724638a667b77b8c9650d43f7fe072b27ead84418`,
  `ev_428dabc4e96951fc0c25824f133cce4735abfbca4ccf00e7ca529cf7d986ac83`,
  `ev_2e204d58904a6d3d369e08af1493793bbe2c5283d0fc24e0e6c90fc3e6a804a3`,
  `ev_baf8e98d97394c9a4a3e0804da1a00cab2815ba3ba4ae390c113c31709f3e0b8`,
  `ev_f0173a9a1bb183a2710bfa1dd0d15950aedae1747667952c973fe801ffcb9f61`,
  `ev_b8e0a2c235a53f324c033d6b3eb0632acdab53fc066ab6abd04cfbd9300410dc`,
  `ev_34fc07f0c23f3c373c050c0727ec87a0e0c113727dfe5e4db0e48c273d04fc75`,
  `ev_408f4949bbe9191e0878dfca196903e300339a3cc2622f427eff52863e420213`,
  `ev_bd47f7d3b83266bb4161d655b3c3d7fc2a858c26899df017143be09c8cd07538`,
  `ev_8718b1032a325d05cbc1029d6fcf7338927e2693ecb1be7f94b9e255ff4db8b3`,
  `ev_29a1ea8b6ec2fe95a0925efecd3c99cd0592320d29de96b4f69cfa26d1ab2326`,
  `ev_1d167c3bdd3d9aafd8f5f2e713616a88f493769c680dccae7182988bf6a91e94`,
  `ev_5b4a063dccf1583caaac964ab77bd6d70b62c3d8f11527c799c83d7c2c6da9a5`,
  `ev_7979d537fac93f02030cee85883958544b3b8f74ed2779598f6846d1798319f3`,
  `ev_9ff611c68b8344914d97677e70b4bf1466f8f16408f298f7a339c612b44e64c2`,
  `ev_914c96e6ba504efb6721df45cd13af0168035a108d869be7978396a15214f043`,
  `ev_c4b46a353bbd40b679ab2532cbd1bdbae0adde8199b1912ed84cf9a5ab4bbac2`,
  `ev_4d60a17a1707e5feda077b8a7fe86eb727c9aec0a4c0f6bdc7883ea0d72c2df0`,
  `ev_736550db548962f38bd4dc2af6fdc0929c7316bcc8eeb4eca2c5a1345acc1ce7`.
  Ported with guards `create_room_mode_toggles_fire_on_down_and_up_only_clears_the_held_face`,
  `create_room_cancel_fires_on_release_inside_not_on_press`,
  `create_room_cancel_release_off_every_control_cancels_the_arm`,
  `quit_confirm_ok_holds_the_action_until_release_inside`,
  `information_ok_holds_until_release_inside_and_release_off_cancels`,
  `password_dialog_holds_ok_until_release_inside_and_cancel_releases_off`,
  `conference_close_holds_until_release_inside_and_release_off_cancels`,
  `two_record_dialog_button_holds_its_active_face_until_release_off`,
  `channel_enter_face_enters_room_on_down_and_release_dispatches_nothing_more`,
  `channel_x_holds_until_release_inside_and_release_off_cancels`,
  `channel_exit_holds_until_release_inside_and_release_off_cancels`,
  `fresh_open_key_click_selects_nothing_and_paints_no_held_face`,
  `normal_mode_press_arms_both_key_rest_faces`,
  `selecting_seven_key_then_normal_clears_the_key_selection`,
  `held_three_record_toggle_paints_the_third_record_while_mode_and_key_act_on_down`
  and `change_title_mode_refusal_keeps_restored_key_selection_and_key_clicks_work`.
  Static tier only: no rendered comparison, Wine run, or rig oracle; the
  two-record push-button frame choice and dialog hover/press A/B packs
  stay labeled stand-ins (`docs/dialog-frame-states.md`). OPEN there:
  create-room edit-focus down/up edge, `+0x58` record gating, the refusal
  globals `[0x768358]+0x10410`, `DAT_0076fc38`, `DAT_0077cd20`, and whether
  the gate-layout object in `FUN_00546bc0`/`FUN_005468d0` is the create-room
  dialog host.

## How to add a row

1. Pull the function with the REA MCP (`batch_decompile`), never the CLI.
2. Write the behaviour in your own words; no pasted pseudocode.
3. Fill `exe site`, `reads`, `evidence`, and the status.
4. Port it and pin the constants; the status moves only when the work it names is done.

## Screening is generated, not merged by hand

`docs/pins/control-screening.md` is derived: one row per interactive id the census marks UNHANDLED/UNKNOWN, a residual queue of the UNPORTED ids grouped by census scene, and counts over both. The source lanes edit is `docs/pins/control-screening.tsv` (code, verdict, evidence), sorted by code. Name, scene and previous status come from the census, so a lane only flips a verdict and its evidence.

Workflow: flip the verdict in the TSV, run `python3 scripts/gen-control-screening.py`, and commit BOTH files in the same commit. Never hand-edit the markdown: `python3 scripts/gen-control-screening.py --check` fails when the committed markdown differs from generated output, and `scripts/gate-check.sh --arm quick` runs that check. `scripts/tests/test_control_screening.py` checks that the screening covers every census target exactly once and that queue sizes equal the UNPORTED count.

The screening queue is empty. The last 3 music-select ids were blocked on data writers (rank `+0x21c`, date bytes `+0x230..+0x232`, picked record word `+0x52`); their EXE reads, ports and red-proved guards now live in `docs/select-chrome.md` §Row data writers and `docs/parity/coverage/music-select.md`. The date bytes have no live source on the shipped `OJNList.dat` (`docs/ojnlist-trailer.md`), so that comparator is pinned at a staged-data seam while its source stays OPEN. That lore lives here, not in the generated file, so the queue stays derivable from the verdict source. An earlier census change moved 43 rows out of the screening; that history is in git, not in the generated counts.

## The denominator (measured, not estimated)

100% parity is a count against surfaces that the EXE itself declares. Two
sources give the list, and both are generated, never typed:

| surface | count | source | file |
|---|---:|---|---|
| controls (interactive) | **619** | `Interface1.opi` declarations | `docs/parity/census.md` |
| controls (paint only) | **683** | same | `docs/parity/census.md` |
| wire opcodes the EXE dispatches | **82** | `FUN_00558080` (file `0x158080`) switch tables | `docs/pins/opcode-census.md` |
| total surfaces | **1,384** | — | — |

Inside that total, the split that matters for work:

- **619 interactive controls** own a behaviour. Each needs an EXE read, a port, and a Guard.
  Status (2026-12-02): every interactive id is screened in
  `docs/pins/control-screening.md`; the unported residual is **3**, all
  music-select, all blocked on data writers rather than controls. The queue is
  the task list: an id leaves it when its arm is ported and a Guard names the
  caller chain, or when the census marks it handled by range arithmetic.
- **683 paint controls** own a staging assertion, covered in bulk by the asset-fidelity guards (`paint-census`), not one row each.
- **82 opcodes**: all 82 have a codec. The shop/cash answers (5001, 5014, 5035, 5037, 5039) were the biggest missing family and are now pinned; 2022 gained `ChannelLogoutResponse`. Backlog row 4 closed as static pins: 3003, 3006, 3010, 3014, 4001 and 4005 have handler offsets, a REA batch id and named decoder guards (`docs/codec-body-widths.md`). The last two, 4024 and 4058, share a counted-u32-id body with a u32 value and u8 member, tolerate bytes after the member, and have handler offsets plus REA `ev_a084750239d3e36402e9c375f8a9e14dbeefb436116e401de0b2da2cacd943c7`; their catalog byte lookup and per-seat value write stay OPEN.

Pinned behaviours in this ledger today: **46**. So the distance to parity is
a number, not a claim, and it moves only when a row reaches `pinned`.
