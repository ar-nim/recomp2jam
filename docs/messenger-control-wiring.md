# Messenger control wiring (client-side stand-in)

The seven `screens/messenger_controls/` families have a production caller:

```
window / UI-event hub -> ScreenGame::stage_native_web_ui_event
  -> ScreenGame::stage_messenger_control_ui_event (our event words 0x16..0x1b)
  -> ScreenGame::open_messenger_control_sheet
  -> InputSnapshot -> OnlineSession::ingest_snapshot -> ScreenGame::ingest_snapshot
  -> ScreenGame::apply_pointer_down -> ScreenGame::click_dispatch
  -> ScreenGame::press_messenger_control_at -> ScreenGame::press_messenger_control_code
  -> screens::game::messenger_control_dispatch::dispatch_and_apply
  -> <family>::action_for
```

`ScreenGame::press_messenger_control_code` is also a public headless seam
for a family whose sheet has no staged `.bnd` code (whisper, emotion,
nickname). The pointer path uses the staged code and the placement id's
row sub-hit; no control code is hard-coded in the click router.

No 7.55 mount frame pins these sheets (ADR-0012). The UI-event openers
and the small state band the painter draws are ours-by-design, not exe
claims. This stand-in sheet path emits no wire frame: the whisper picker
only selects the peer and switches Room to whisper mode (parent `0xf`),
and the Room chat edit's Enter arm later builds the 2017 body. The
note/friend/nickname parent events stay local; no opcode is invented.

## Evidence for the arms

- main chrome: file `0x61500`, `ev_77ce5ea5…`
- friend rows: files `0x60730`/`0x60f50`/`0x62670`, `ev_fc93d592…`
- note rows and note dialog: files `0x61500`/`0x71430`, `ev_53972dba…`
- whisper: file `0x57970`, `ev_96765d47…`
- emotion: files `0x59e60`/`0x59fb0`, `ev_2f5cc7b2…`
- nickname: file `0x5bd50`, `ev_b023b934…`

Next evidence step for a true exe mount: a qualified capture of the
`DIALOG_MESSENGER_*` sheet under a message-type `0x17` trigger, then
replace the client-side openers with the pinned codes.
