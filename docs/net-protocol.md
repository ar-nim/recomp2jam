# Net protocol (7.55 client) — endpoints + packet map

Version pinned to 7.55 (`AngelO2Jam.exe` 5,029,888 B, sha256 `83a04541…72c823b`;
`NowSmartLauncher.ocx` 462,848 B, sha256 `ff8868ed…a19ca`).
Static analysis only: string/file-offset survey plus REA/Ghidra dossiers.
Opcode table cross-checked against Memoryer.Encore `Source/Memoryer`
(supported client v7.55 O2Jam Classic; other builds are version-mismatched
and out of scope). No live-server contact.

## 1. Traffic split (launcher vs game)

| Plane | Owner | Transport | Notes |
|---|---|---|---|
| Patch | `NowSmartLauncher.ocx` (MFC ActiveX) | HTTP zip: `http://%s/O2Jam/pub/O2Jam/%s/%s%2.1f.zip` (@`0x4e044`); registry `Software\Nowcom` `Version_Patcher`/`launcher_version`/`patcher_version`/`channel_info` | Patch-time only; never used in-game |
| Game TCP | `AngelO2Jam.exe` + `O2Net32.dll` | TCP to gateway port `15010` (default), length-framed `CPacket_Str` messages | `O2Net32.dll` is a thin Winsock wrapper (exports `O2Net_StartUp`/`Send`/`Recv`; imports `WSASocketA`/`WSAConnect`/`WSASend`/`WSARecv`) |
| Live relay | game exe (`CRelayServerConnect`, RUDP trio, `CHolePunchingCtrl`) | TCP fallback + UDP primary to 3 hardcoded relay IPs; zlib frames over UDP | Live Mode only (room PvP lane share) |
| Music download | game exe (`CCFtp`) | FTP to `O2JAM_MUSIC_FTP` hosts; `5012` announces completion on game TCP | No HTTP for songs |
| Billing/shop web | game exe (`WININET`: `InternetConnectA`/`HttpSendRequestA`, `CCHtmlFile`, `CBillManager`, `CWeb*Ctrl`) | HTTP `.phtml`/`.aspx`/`.php` pages + `:18000` upload | Cash, gifts, coupons, events |
| Telemetry/crash | `SendWebData.dll` (MFC `CHttpConnection`), dump FTP | HTTP + `O2JAM_DUMP_FTP` | No game opcodes; out of scope |

## 2. Endpoint table (in-exe strings, file offsets)

| Endpoint | Value | File offset | Use |
|---|---|---|---|
| Music FTP 1 | `121.125.76.136` | `0x24b9c0` | `CCFtp` song download |
| Music FTP 2 | `121.125.76.135` | `0x24b9d0` | fallback host |
| FTP user / pass | `hione@nowcom.co.kr` / `anonymous` | `0x24b9e0` / `0x24b9f4` | FTP login pair |
| FTP remote dir | `O2JamMusic/` + key `O2JAM_MUSIC_FTP` | `0x24ba14` / `0x24ba20` | remote listing |
| Staging names | `o2ma`, `.ojn`, `MUSIC\Temp\`, `.\Music\TEMP`, `MUSIC\TEMP\`, `FileStatus%d`/`FileName%d`, `FileNum`/`FileInfo` | `0x24ba00`–`0x24bae0` | `o2ma###` fetch + `FileStatus` flow |
| Registry | `SOFTWARE\NOWCOM\O2Jam` | `0x24baf0` | install/config root |
| Patch host | `game1.o2jam.com` + `Patch` + `b.txt` | `0x24bda0`–`0x24bdb8` | version check |
| Channel hosts | `filedown2.o2jam.com` | `0x2513a4` | bootstrap/download |
| Channel tags | `MONAWA`/`GAMEANGEL`/`NATEON`/`PDBOX`/`O2JAM`, `MEMBERSHIP`/`NULL`/`PCROOM_USER` | `0x251378`–`0x2513cc` | per-publisher channel select |
| Game port | `15010` | `0x2513d8` | gateway TCP default |
| Gateway IP slot | `221.132.84.4` + `PORT%d`/`IP%d` keys | `0x2513e0`/`0x2513f0`–`0x2513f8` | `Identifaction.ini` (sic) server list |
| Launch auth | `USER_INDEX_ID`, `O2JamGameVer[ %s ]`, `IEFrame` | `0x251400`/`0x251498`/`0x251490` | `OTwo.exe … \|test\|??\|addr\|port` argv |
| Crash FTP | `203.238.137.58`, `O2JAM_DUMP_FTP`, `user`/`sksnwk` | `0x2514d0`/`0x2514f0`/`0x2514e0` | `.dmp` upload |
| Relay IPs | `203.238.136.184`/`.182`/`.183` | `0x24e240`/`0x24e250`/`0x24e260` | Live TCP+UDP relays (hardcoded ×3) |
| Relay IP 4 | `203.238.136.52` | `0x24e368` | adjunct relay/UHP host |
| UHP strings | `CHolePunchingCtrl::InsertUHPResult`, `Hole punching Result : %d : IP : %d - Port : %d`, `UHP Start`, `UDP Hole Punching Success~!!` | `0x24e1e4`–`0x24e2c0` | UDP hole-punch flow |
| Score upload | `http://upload.nopp.co.kr:18000/O2JamUpload/FileUpload.aspx` | `0x249420` | HTTP replay/score post |
| Web pages | `cash_bill`, `gift_input.aspx`, `payment_input.aspx`, `coupon.phtml`, `jamcard.asp`, `gamefind…asp`, `gamemusic.asp`, `hot_time.php`, `ticket_add.php`, `mtm/ingame_1n1qna01.phtml`, `bingo/index.asp` | `0x2466d0`–`0x24a2d0`, `0x24b638`–`0x24b87c`, `0x248398`, `0x24a9e7` | billing/gifts/events; unreachable `hot_time.php` crashes startup; guards `billing_request_lines_name_the_pinned_host_page_and_session_join_on_the_scripted_gateway`, `live_billing_url_reads_the_pinned_host_page_and_session_join`; OPEN gift path conflict: `docs/lifecycle.md` §12 names `billing/gift/gift_input.aspx`, while file `0x24b638` (`docs/web-url-archive-audit.md` lines 59/80, `docs/pins/payment.md` #427 row) names `np/billing/gift/gift_input.aspx`; next evidence step: read the exe string at file `0x24b638` and its neighbours |
| Loopback | `127.0.0.1` | `0x253a34` | local reference only |

Wire imports: `WS2_32.dll` `WSASend`/`WSARecv`/`WSASendTo`/`WSARecvFrom` (IAT `0x23f514`/`0x23f590`/`0x23f584`/`0x23f580`);
`NetLib::CClientNet::AppendPacket` + `send() Failed - sendPack : %d` (`0x265678`/`0x26564c`);
RTTI `JNetTCPManager`/`JTCPSocket`/`JUDPSocket`, `CUDPFacade`/`CTCPRelayServClient`/RUDP
receiver/deliver/resender/`CUHPSender`, `CRelayServerConnect`/`CRelayRegisterReq`/
`CRelayConnectCheckReq`/`CConnectTCPConfirmKey`/`CUDPFailTCPConnect`, `CMessengerHandler`/
`MessengerNetTCPMNG`, `CStateRoom`/`CStateWaiting`/`CStateShop`/`CStateMShop`/`CStateResult`,
`CO2JamCoolPack`/`CO2JamMissPack` (`ev_da26a62f`).

## 3. Wire format (in-exe)

`CPacket_Str` carries the id as little-endian u16 at buffer offset 2
(`SetID` writes `[ebp+8]` word at base+2, `FUN_005a0550` file `0x1a0550`,
`ev_861713e2`; `GetID` reads the word at base+2, vaddr `0x5a05d0`).
The length prefix counts the WHOLE frame including itself
(server-verified: Encore `SizePrefixedMessageFramer<short>`
(Memoryer `Program.cs` registers it) writes `payload + prefix`
and reads `size - prefix`, and a live gateway hung waiting for the
2 bytes our old after-header lengths omitted (fixed 2026-11-06).
An empty body thus frames as `04 00 <id>`.
Send-fail logging tags each frame with `sendPack` id (`0x401cfe`).
Direction convention (Memoryer): odd/even pairs — request C→S `N`,
response S→C `N+1`; events S→C broadcasts.

### 3b. String fields (Memoryer/Encore side, pinned)

Reference: Encore framework (`SirusDoma/Encore`, open source),
`Messaging/Codecs/StringMessageFieldCodec.cs` +
`Utilities/StreamExtensions.cs` + `StringMessageFieldCodecTests.cs`.
`[StringMessageField]` defaults: UTF-8, null-terminated (`0x00`), no
length prefix, max 65535 chars. Encode = UTF-8 bytes + terminator,
truncated to `maxLength` *including* the terminator; a length prefix,
when present, counts bytes *including* the terminator. Decode =
consume until the `0x00` unit (encoding-aware) and stop there; empty
stream decodes to empty string. Plain `[MessageField]` on a string
means no terminator and no prefix — it consumes to end of stream.
Test vectors from Encore's own suite: `"abc"` → `61 62 63 00`;
prefixed-u16 unterminated → `03 00 61 62 63`; prefixed-byte
terminated → `04 61 62 63 00`.

Memoryer usage: every Phase-1 string is a bare
`StringMessageField(order: N)` — `AuthRequest` Token (order 6) and
ClientId (order 9) are null-terminated UTF-8 with no prefix.
Room-name fields carry `maxLength`: 22 (`CreateRoomRequest`), 12
(`SetRoomParamsRequest`), 21 elsewhere — as the earlier forensics
note guessed. Still OPEN on the exe side: whether the 7.55 client
emits the `0x00` terminator per string (its builder appends raw
`strlen` bytes), so live interop remains the final check before any
`Authorize` implementation.

## 4. Packet families (opcodes decimal; Memoryer `Source/Memoryer` Commands.cs)

> Dispatch inventory: every dispatched opcode maps to a codec or OPEN in
> `docs/dispatch-inventory.md` (guarded by `dispatch_inventory.rs`). The per-opcode
> status table lives there by lane-partition rule (ticket #896).

### 4a. Game TCP — requests C→S

| Range | Opcodes | Family |
|---|---|---|
| 1000 | 1000 Authorize, 1002 GetChannelList, 1004 ChannelLogin, 1007 SessionKeys | planet/login |
| 2000 | 2000 GetCharacterInfo, 2002 GetChannelInfo, 2004 CreateRoom, 2010 GetUserList, 2012 SendMainRoomMessage, 2015 Announce, 2017 SendWhisper, 2021 ChannelLogout, 2024 SendMusicList, 2027 GetMusicPlayRanking, 2030 GetMusicScoreList, 2032 GetMusicMaxScore, 2034 GetFreeMusicStatus | channel/main-room/song meta |
| 3000 | 3000 SetRoomParams, 3002 JoinWaiting, 3005 ExitWaiting, 3008 UpdateSlot, 3011 SendWaitingMessage | waiting room |
| 4000 | 4000 SetRoomMusic, 4002 SetRoomArena, 4004 SetRoomTeam, 4006 SetInstrument, 4008 Ready, 4010 StartGame, 4012 ConfirmMusicLoaded, 4014 UpdateGameStats, 4016 SubmitScore, 4021 ExitPlaying, 4023 SetRoomSkill, 4025 UpdateMusicState, 4027 SetRoomAlbum, 4030 GetMusicList, 4034 AcquireMusicRequest, 4036 SyncMemberMusicState, 4038 SetDownloadProgress, 4041 FinalizeRank, 4042 GetLiveState, 4044 GetP2PList, 4046 ReportUdpPunchHole, 4048 TestNetworkLatency, 4051 StartSelectMusic, 4053 CancelSelectMusic, 4055 ConfirmRelay, 4057 SetRoomSkillEx | playing/sync/live setup |
| 5000 | 5000 SyncItemPurchase, 5002 SellItem, 5004 EquipItem, 5006 EnterShop, 5007 ExitShop, 5010 SyncMusicPurchase, **5012 SyncMusicDownload**, 5013 SyncPoint, 5015 StartPayment, 5017 GetGiftMessageList, 5019 ReadGiftMessage, 5023 ClaimGift, 5025 SyncFreePass, 5028 SyncCashPoint, 5030 ChangeName, 5032 CheckName, 5034 PenaltyReset, 5036 BagExpansion, 5038 RefershBag (sic), 5040 CheckGiftFreePass | shop/cash/gifts |
| 6000 | 6000 LegacyPing, 6001 Ping | keepalive |
| misc | 65520 (`0xFFF0`) Terminate | session end |

### 4b. Game TCP — responses S→C (request+1) and events

Responses: 50 SubscriptionAlert, 51 ForceReauthorize, 52 MultiSessionError,
1001/1003/1005/1008, 2001/2003/2006/2011/2013/2014/2016/2018/2022/2028/2031/2033/2035,
3003/3006/3012/3013, 4031/4043/4045/4047/4056, 5001/5003/5005/5011/5014/5016/5018/5024/5026/5029/5031/5033/5035/5037/5039/5041.
Events: 2005 RoomCreated, 2007 RoomRemoved, 2008 RoomParamsChanged, 2009 RoomUserCountChanged,
2019 ReceiveWhisper, 2020 RoomStateChanged, 2023 RoomParameterChanged, 2025 RoomSkillChanged,
2026 MusicPremiumTimeList, 2029 RankNotification, 3001/3004/3007/3009/3010/3014 waiting-room,
4001/4003/4005/4007/4009/4011 StartGame/4013 MusicLoaded/4015 GameStatsUpdate/4017 ScoreSubmission/
4018 ScoreCompleted/4022/4024/4026 MemberStateChanged/4028/4029/4035/4037/4039/4040/4049/4050/4052/4054/4058,
5027 SyncMemberMusicList.

- `2005 RoomCreated` S→C: i32 room number, capped title, u8 key mode, u8 game
  mode, u8 password flag, u8 min level, u8 max level, i16 premium flag, u8 room
  type. A local Memoryer probe on 2026-11-19 pushed the 21-byte body
  `0000000050333736524f4f4d000000000163000000` (number 0, `P376ROOM`) to a
  peer that had already entered channel 0/0; the peer's next 2003 listed the
  room in slot 0. The event carries no song, difficulty, speed, capacity,
  player count, or skills; the matching fresh 2003 row had state 1, song 0,
  difficulty 0, speed 1, capacity 8, one seated host, and no skills. The peer
  must stage the row from 2005, not wait for a second 2003 (#376). 2007 is
  `RoomRemoved`, not `RoomCreated`.

- `3004 UserJoinWaiting` S→C (`0x0BBC`, Memoryer
  `Messages/Events/Waiting/UserJoinWaitingEventData.cs`): `u8` member id,
  NUL nickname, `i32` level, `u8` gender, `i32` gem, team/ready/music-state
  bytes, 17 equipment `i32`s, `i32` song-id count plus ids, `i32` cash,
  `u32` free pass, `u8` playing state, `bool` admin. The master's only live
  source for a joining peer: Memoryer excludes the joiner from the
  broadcast, which reads existing seats from its 3003 answer instead.
  Local two-client probe 2026-11-19: 103-byte body, `member_id=1`,
  nickname `tester2`, team 1 (`~/scratch/p379-wire-probe.log`).
- `3005 ExitWaiting` C→S (`0x0BBD`): one `u16` exit type (`0` = Normal).
  An empty body is rejected by the server; the valid frame drew `Exit
  room: [000]: Normal` in the live log (#379).
- `3007 UserLeaveWaiting` S→C (`0x0BBF`): `u8` departing member, `u8`
  promoted master, `i16` premium flag, `i32` super-manager flag, then a
  Live-mode-only seat snapshot (absent in normal rooms). Captured normal
  body: `01 00 00 00 00 00 00 00`. Sent to the remaining members only.
- `4009 UserReadyStateChanged` S→C (`0x0FA9`): `u8` member id + `u8`
  ready flag. Reaches every member, including the sender
  (`~/scratch/p379-wire-probe.log`, room tester/tester2). The master's
  join/leave/ready seat stages all come from these three events (#379).
- `2007 RoomRemoved` S→C (`0x07D7`): one `i32` room number. Memoryer
  `Room.Remove` deletes the room when no member slots remain, then
  `RoomServiceEventPublisher.OnRoomDeleted` broadcasts the number to
  the whole channel. Local probe 2026-11-19: guest leaves first (only
  3007, room stays listed); host leaves last (both legs get 2007 with
  body `00000000`, room disappears from the next 2003). Host leaving
  while a peer remains draws 3007 with `new_master_id` and no 2007
  (`~/scratch/p380-wire-probe.log`, #380). On the client, a 07DA/07DB
  fuse node can read 2007 before the matching room-list drain; frames
  read by that fuse are deferred and replayed through the same handler
  instead of being dropped as foreign (#380). Backoff (#858): the wave-2
  paired side-entry taps show no repeated 2010 after the boot-time one,
  so our fuse sends at most one 07DA per Room visit. A processed 07DB
  or a starved overdue sheet leaves the latch set; leaving Room clears
  it. No refresh trigger is invented. Guard:
  `side_entry_sends_exactly_one_user_list_pair_on_the_scripted_gateway`.

### 4c. Key payload shapes (Memoryer message fields, order = wire order)

- `1000 Authorize` C→S: u8 `1`, i32 relayKey1/2 (from `user:authorize` RSA params), public+local endpoints, i32 userId, str token, gender, u8 `1`, str clientId. Live exe tap (7.55 sha256 `83a04541…`, 2026-11-18, `scripts/rig-wine-run.sh --wire-tap`, tester account blob minted by `scripts/rig-mint-launch-argv.sh --user-index-id 1`): 96-byte body with marker `1`, relay `0/0`, public endpoint `0.0.0.0:0`, local endpoint the exe socket, userId `1` (= blob `UserIndexId`), token = blob `Username`, NUL-terminated gender `"1"` (= blob `Gender`, male), marker `1`, `726PNA-B1YW-28ZG9M-I5SC-Q0OPM6` + NUL. So the exe copies the blob's user id, token, and gender word into 1000 verbatim; the other 16 blob fields and 5 gateway mirrors never enter this frame. Memoryer validates only the token (`AuthController.cs:36,56-58`, `~/mozart-src` 9d87c50, no LICENSE file — behavior reference only); the rest is stored or decoded. `recomp2jam connect --launch-blob BLOB` / `play --online --online-launch-blob BLOB` derive these three fields from the same blob (issue #265).
- `1003 GetChannelList` S→C: i32 count + count rows of {u16 gatewayId, u16 channelId, i32 capacity, i32 population, u8 active} (13 B on the wire, padded to a 16 B slot in the exe's staging table). Exe pin (7.55, `AngelO2Jam.exe` 5,029,888 B, sha256 `83a04541…72c823b`): dispatcher case at file `0x1583f1` (`cmp` packet id `0x3eb` → call handler VA `0x559ff0`, file `0x159ff0`) reads the i32 count into `0x768ba8`, then loops count times reading u16/u16/i32/i32/u8 into `0x768bac` (active at `+0x0c`), with no active-based skip or omission, and copies `0x12c0` B to `0x769e74 + (0x76fc38)*0x12c0`. The enter path (handler VA `0x475260`, file `0x75260`) at file `0x75345` reads the active byte at `[0x76fc34*0x10 + 0x769e80]`: nonzero sends `0x3ec` (1004) with the channel id, zero calls the message box with the string at `0x647334` ("cannot enter channel") and does not send. So inactive rows stay in the list (always `count` rows) and render, but refuse entry. Observed with GNU objdump 2.47 + Python 3.14.9 byte scans over the read-only 7.55 copy; no new REA dossier. Wire pin (local Memoryer Full-mode, `127.0.0.1:15010`, framing per `session.rs`: `Capacity=0`, a full channel, or a "stopped" channel do NOT clear active; `active == false` iff the channel id is absent from `[Gateway:Channels]` (`PlanetController.cs`: `Active = channel != null`). Working rig standard (current board, config.ini): register channel ids 0,1,2,3,4,9 ([Gateway:Channels:0..5], Id=0..4 and 9) → 10 rows, 6 active (0-4 + 9) + 4 inactive (5-8, Ch.06-09). Backup of the prior 7-open/3-zero-cap config: `~/memoryer-local/bin/config.ini.bak-7open3zero`; active config `~/memoryer-local/bin/config.ini` (read-only — never edit). Probe observations (config drift is possible, so always re-read config.ini before assuming the board): 2026-11-13 — ids 5-9 active, 0-4 inactive; 2026-11-16 — ids 0-4 + 9 active, 5-8 inactive. Capacity (including 0) never clears active; only absence from [Gateway:Channels] does.
- `1004 ChannelLogin` C→S: i16 gatewayId, i16 channelId.
- `2021 ChannelLogout` C→S: empty body; `2022 ChannelLogout` S→C: one `i32` result word (0 = success). This is the channel-exit leave (ticket #175 pin; previously a table entry only). Exe send: the channel-scene ControlList dispatch switches on the exit control word `0x13200002` (compare at file `0x48fd58`, `je`) and sends `push 0; push 0x7e5` through the standard vtable `+0x5c` send (files `0x48ff90`–`0x48ffa8`), behind a gate query (`0x556680` over state global `0x76835c`, call file `0x48ff75`; nonzero skips the send). The exit handler function starts at file `0x48fd20`. Wire behavior over local Memoryer Full-mode (scripted python3 TCP probes against :15010, 2026-11-13, framing per `session.rs` tests; authorize tester2 → 1002/1003 → 1004 (0,0) → 1005 success): a second 1004 on the same session without a leave draws NO 1005 — the server answers `1001` with body `feffffff` (`i32` -1, the auth-failure shape) and the socket stays alive; a third 1004 repeats it (server log: each request still logs `Enter channel`). Sending 2021 (empty) first answers `2022` body `00000000` and the follow-up 1004 succeeds again (`1005` result 0). So the leave resets the server's held channel session, and re-entry without it can never complete. `o2jam-net`: `Request::ChannelLogout`; `ChannelLogoutResponse` decodes the one `i32` result; `OnlineSession::apply_lobby_frame` dispatches 2022 to `apply_channel_logout`, which calls `ScreenGame::apply_channel_logout_result` (enters Channel only on result 0).
- `4002 SetRoomArena` C→S: one little-endian `i32` arena word — the room stage with the picker's high-word flag, kept in global `0x7789dc` (send: `0xFA2` pushed before the vtable `+0x5c` call at files `0xbb600`/`0xbb64d`; receive store `arg → 0x7789dc` at file `0x4ad413`, applier `0x4ad350`). Width follows the dword slot and `JoinedRoom::arena` (`i32`); request send is exe-verified, Memoryer corroboration. S→C `4003` is the same one-word `i32` echo (`RoomArenaEcho` in `crates/o2jam-net/src/play.rs`): handler VA `0x55f3c0` (file `0x15f3c0`, 48 B) reads exactly 4 bytes straight into `0x7789dc` through the packet-reader helper (`0x555d20`; size push at file `0x15f3c3`, dest push at file `0x15f3c5`), then forwards (`0x12`, 4003, stored word, 0) into the UI event queue (`0x478d50`; opcode push at file `0x15f3da`) — no member slot, no result code, no slot guard, so the member-broadcast and result-code shapes are ruled out. Dispatcher edge: subtract base `0xFA3` at file `0x15835f`, bound `0x37`, byte/address tables at files `0x158a68`/`0x1589f4` (`ev_c7b26aac…`, `ev_9412e595…` in `extracted/rea-4015-dossier.json`); index 0 holds entry 0 → case at file `0x158655` → the only image-wide relative call into the handler (site file `0x158659`). Observed with GNU objdump 2.47 slices plus Python 3.14.9 byte scans over the read-only 7.55 copy; no new REA dossier filed. The word fans out to the Playing `_` stage resolver (seed files `0xe78db`–`0xe792e`: high word set → low word, else full value) and the waiting map cycle (low word over the table at file `0x249990`, files `0xb3cc6`–`0xb3ce3`; see `docs/stage-bga.md`). Follow-ups: the `Event`/`lib.rs` wiring (touches `command.rs`/`lib.rs`) and a Ghidra function dossier for VA `0x55f3c0` plus case VA `0x558655`.
- `4012 ConfirmMusicLoaded` C→S: i32 powerSkillId, speed; `4014 UpdateGameStats`: type (`0` = Life, `1` = Jam — enum corroborated by Memoryer, usage verified in-exe)/u16 value/i32 seq/u32 score/i32 longNote — sent mid-song from the score path itself (Jam on Cool/Good tails file `0x16e660`/`0x16e7dd`; Life from tick-driven site file `0x4eaec0`, gated on globals byte `!= 6`); Bad/Miss tails send none in this region. Relay TCP op 5 mirrors it C→S in Live mode; S→C echo is `4015 GameStatsUpdate` (handler `FUN_0055fa20`, file `0x15fa20`): u8 memberId + u16 selector; memberId >= 8 exits at 0x55fa4b without reading the value or ranks; otherwise selectors 0/1 read a u16 value + 8 rank bytes (13-byte body), while any other selector reads only the 8 rank bytes at offset 3..11 (11-byte `RankExchange` body); `4016 SubmitScore`: u16 cool/good/bad/miss/maxCombo/jam/maxJam + u32 score + u8 life + speed + i32 longNoteScore (layout corroborated field-for-field by Memoryer).
- `4017 ScoreSubmission` S→C: one `u8` member slot naming the submitting member. Exe-verified handler VA `0x55fba0` (file `0x15fba0`, 58 B): one size-1 read through the packet-reader helper (`0x555d20`; size push at file `0x15fba4`, call at file `0x15fbad`), member guard `< 8` (compare at file `0x15fbb6`, drop past it), then forward (`0x12`, 4017, slot, 0) into the UI event queue (`0x478d50`; pushes at files `0x15fbbd`–`0x15fbc9`, call at file `0x15fbd1`). Dispatcher edge: subtract base `0xFA3` index `0x0E` holds byte-table entry 7 → case at file `0x1586cc` → the only image-wide relative call into the handler (site file `0x1586d0`); Ghidra decompilation of the dispatcher recovers the matching `0xFB1` switch arm. Dossier `extracted/rea-score-handlers-dossier.json`
(re-filed 2026-11-12 by owner ticket #82 — `docs/recovery-disposition.md`;
the 4002/4017 rows above were re-verified byte-identical in that pass
and the bundle now also pins the shop-side earn apply). REA re-check (2026-11-20, target `target-83a045418b62.exe`, Ghidra 12.2): the handler's sole caller is dispatch site `0x5586d0` (`ev_246be0b6…`), its one-byte read plus `< 8` guard are `ev_a395ece8…`, and the opcode-`0xFB1` byte sweep finds only the handler and two Playing-state dispatch arms (`ev_16b2e797…`). The session now traces accepted slots in `OnlineSession::last_submitter_slot` and drops `>= 8` like the exe; the named Result UI notice stays OPEN (#679). REA consumer trace (2026-11-20): the queue's type-`0x12` forwarder at `0x48c2f0` dispatches to a state vtable slot (`ev_3f9d18b5…`, resolution `ev_50db3a75…`); the only `0xFB1` dispatch arms sit in two vftables (`0x64ae1c` and `0x64b3dc`, `ev_17e20066…` / `ev_8299e310…`, byte readback `ev_986877ef…` / `ev_6aab57d7…`). Their behavior in our own words: check the member slot `< 8`, read that member's byte at record `+0x33`, and when it is at least 5 set a member state value to 7 (one arm also clears a UI object at state `+0x1e0`). Both arms belong to the Playing states; no Result arm handles 4017. Our Result rows therefore keep their 4018 record digits only (guard `result_ui_has_no_submitter_marker_from_4017`). The two-member replay with a non-zero submitter slot remains OPEN — multi-client capture is blocked, so no exe marker is asserted.
- `4018 ScoreCompleted` S→C: `i32` row count, `u8` room-master slot, then that many variable rows. Exe-verified handler VA `0x55fbe0` (file `0x15fbe0`, 797 B): count size-4 read (push file `0x15fc28`, call `0x15fc31`) plus master size-1 read (push file `0x15fc36`, call `0x15fc3f`); per-row member size-1 (push file `0x15fd34`, call `0x15fd3d`) plus value size-4 (push file `0x15fd42`, call `0x15fd4b`); for member `< 8` only value `== 1` reads the 40-byte row record (compare file `0x15fd8e`), other values consume no record; member `>= 8` drains the 40-byte record without committing it (row-reader call file `0x15fd75`). The row reader VA `0x5411a0` (file `0x1411a0`, 316 B) then performs the remaining 15 sized reads in fixed wire order — six u16 (slot + `0x2142`/`44`/`46`/`48`/`5C`/`4C`), u32 score via a local into slot + `0x2160`, u16 reward (+`0x2164`), two u32 (+`0x20`/`0x24`), u8 result (+`0x2166`), two u32 (+`0x2C`/`0x2128`), u8 speed (+`0x2168`), u32 long-note (+`0x2158`) — committing into the member slot (`0x77ee90` + member × `0x2190`, self base `0x77cd00`, self arm copies `0x2190` bytes into the table slot). Tail counts the 8 place flags at `0x778a1e` into global `0x7789fc` and forwards (`0x12`, 4018, 0, 0). Dispatcher edge: index `0x0F` holds entry 8 → case file `0x1586dd` → single caller (site file `0x1586e1`). Dossier (`ev_476a9085…`, `ev_e5954df4…`, `ev_cbd5ca48…`, `ev_6902875a…`, `ev_5308dcbd…`, `ev_d19ae823…`; open items `ev_bab8aa66…`, closed below except the global labels). Closed since: no count clamp — the only `push 8` is the flag-array memset length (file `0x15fc17`), the only compare against 8 is the member guard (file `0x15fd54`), and all three loop exits test the index against the count word (files `0x15fc80`/`0x15fce2`/`0x15fd28`, signed `jge`, so negative counts trip zero rows); the decoder 8-cap was Memoryer `maxCount: 8`, never exe behavior, and now accepts any funded count. Slot `+0x30` is the room-master marker — the head splits on master == local id (`0x77cd04`, files `0x55fc5b`/`0x55fcc1`): self `+0x30 = 1` (writer VA `0x5400b0`, call file `0x15fc66`) with table-mirror clears (`0x77eec0` read file `0x15fc8e`, call file `0x15fcb6`) when we are master, else self `+0x30 = 0` (file `0x15fcc8`) with clears (file `0x15fcf8`) plus table master slot `+0x30 = 1` (files `0x15fd05`–`0x15fd11`); the row reader never writes `+0x30`. Still OPEN: gameplay labels for the three self-arm globals — sources pinned (`0x768b68` ← self `+0x24`, files `0x15fe01`–`0x15fe13`; `0x768b44` += word `[0x77ee64]`, files `0x15fe19`–`0x15fe33`; `0x768b70` ← `[0x77ee74]`, files `0x15fe39`–`0x15fe4b`; same triple in the sibling handler at files `0x160060`/`0x160081`/`0x160098`; bulk loader VA `0x55a350`, case file `0x158424`, reads eight dwords into `0x768b44`–`0x768b70` plus a byte into `0x768b6c`). Observed with GNU objdump 2.47 slices plus Python 3.14.9 byte scans over the read-only 7.55 copy; no new REA dossier filed.
- `4040 GameRankUpdate` S→C: eight rank bytes, byte `i` holding the member id on leaderboard place `i`. Exe-verified handler VA `0x559a60` (file `0x159a60`, 227 B): an outer 8-loop reading one byte per pass (size push file `0x159a82`, call file `0x159a8b`) plus an inner 8-seat scan delivering each byte through the notify writer (`0x5414a0`, one store at slot + `0x217d`) — the self seat when the gate byte at `0x77cd05` is set and the local id byte at `0x77cd04` matches, else the table seat whose rank byte at slot + 4 matches — then forward (`0x12`, 4040, 0, 0) (call file `0x159b3c`). Each place lands in its seat at slot `+0x217d` via the notify writer (file `0x1414ad`; self arm file `0x159acf`, table arm file `0x159b1a`), and the slot-reset routine parks `0xff` there (file `0x13fccb`), matching the wire empty-place pad — so the stored verdict is the leaderboard place index. Dossier (`ev_4684b913…`, `ev_ecb961cc…`). No gameplay reader is pinned: a whole-image disp32 scan for `0x217d` finds only the writer (file `0x1414ad`), the reset store (file `0x13fccb`), and one bulk-copy pair inside `FUN_004e92a0` (files `0xe962f`/`0xe9635`, copying `+0x217d` with neighbors `+0x217c`/`+0x2180` from source seat to dest seat) — no result-screen read. The result banner reads the separate win-flag byte at slot `+0x21d2` (files `0xc31ca`/`0xc320c`/`0xc3300`/`0xc3343`), and the rank-number column reads the locally computed table at `+0x10d2c` (`FUN_004c49a0`) — neither consumes the 4040 place index. Gameplay use stays OPEN. Observed with GNU objdump 2.47 plus Python 3.14.9 byte scans over the read-only 7.55 copy; no new REA dossier filed. REA re-verification (2026-11-20, target `target-83a045418b62.exe`, Ghidra 12.2): the handler's only incoming reference is the dispatch case (`ev_41a169aea2681e9c776662a47aa27ee611ee4ad98ad446adc12691b0e14b0837`), the writer's six callers are the notify sites (`ev_aad816d438df37b0801be50a89edd2db0b85843dab6b66d66840f2d2159969d3`), and a whole-image byte sweep finds four `+0x217d` sites — the copy pair, the reset, and the writer — with no result-screen read (`ev_94ff31c9d426a3160e04b4d816280847a8b3090dc57d8e07964169f2bc1b80bc`). The scripted-gateway guard `rank_update_traces_the_eight_place_bytes_from_the_gateway` now keeps the decoded eight bytes in `OnlineSession::last_rank_places`; no painter consumes them. Rule-out guard `result_rank_column_ignores_the_4040_place_bytes` stages two member rows plus a rewritten 4040 place and checks that neither rank digit comes from it. The two-member exe replay (one rewritten place, both Result frames) stays OPEN: multi-client capture is blocked. Named constants `RESULT_RANK_PLACE_OFFSET` / `RESULT_RANK_COLUMN_OFFSET` keep the two sources distinct.
- `5012 SyncMusicDownload` C→S: u16 musicId = FTP-download-complete notice; server marks installed and broadcasts `4026 MemberStateChanged`. Actual bytes move over FTP, never game TCP. Client flow (availability scan, `4025` state byte, post-START enqueue/pump, temp→final promote) is pinned in `docs/music-availability.md`.
- `4038 SetDownloadProgress`: u8 progress + u8 memberId; `4034 AcquireMusicRequest`: u8-counted memberId list.
- `2030 GetMusicScoreList` C→S / `2031 MusicScoreListAnswer` S→C and `2032 GetMusicMaxScore` C→S / `2033 MusicMaxScoreAnswer` S→C: the U4 ranking quartet; full evidence log in `docs/overnight-evidence/u4-ranking-packs.md`. 2030/2032 requests: exe-pinned empty bodies (2030 has two send sites: site 1 gated on the MemberRole word at `0x77ee86` being `2` (Challenger, load file `0xac402`, `cmp` file `0xac417`) and the score-list-loaded latch at `0x779964` being zero, site 2 gated on the own-seat-occupied byte at `0x77cd30` being nonzero (load file `0xb2622`) and the same latch; the latch is a one-way per-process flag — its sole writer is `movl $1` at file `0xb6a39`, armed by the 2031 answer's `0x7ef` forward into the ranking-dialog procedure, never cleared, so the client fetches the score list once and re-renders reopens from the cached table; 2032 sends through the vtable `+0x64` slot, files `0x4151a`–`0x41532`, with a zero third argument at all seven slot call sites). 2031: `i32` result word (negative = no rows, still refresh) + `u16` count + 6-byte rows (`u16` music id + four rank bytes) appended to the best table at `0x779814`. Per-byte difficulty order exe-pinned (claim D22): the result/select procedure scans the table rows by music id (stride 6, files `0x40d5b`–`0x40da8`) and reads `row[2 + d]` where `d` = the selected entry's difficulty word at `entry+0x210` (0 = Easy, 1 = Normal, 2 = Hard; files `0x40f37`–`0x40f4f`, twin site `0x413e1`–`0x413f5`), caching the rank byte at global `0x7797c4` for the `Result_Imgs_Rank` frame chooser. So: body bytes 0–1 = music id, byte 2 = Easy, byte 3 = Normal, byte 4 = Hard; byte 5 rides the wire with no exe reader (Memoryer RX). 2032 staging correction (claim D23, still narrowed-OPEN): the `0x20`-byte area at `0x7797c0` filled before the send holds music id `u16` at `+0` (file `0x41472`), difficulty `u16` at `+2` (file `0x414f0`, from `entry+0x210` — not a note count), cached best rank `u8` at `+4` (files `0x40f4b`/`0x413f5`); every observed reader is dialog UI, none a packet writer — static indication the staged words do not ride the frame, Memoryer's `ushort MusicId + ushort NoteCount` body stays corroborated-not-verified. Slot `+0x64` body unobserved: next step proxy rewrite (`~/scratch/digits-rig/proxy.py`) or a winedbg stopped-state vtable read. `o2jam-net::rooms`: `MusicScoreListAnswer`, `MusicMaxScore{Request,Answer}` shapes unchanged (Memoryer splits labeled).
- `3011 SendWaitingMessage` C→S: raw chat bytes fill the whole body (no prefix, no terminator; empty body = empty line). `3012 WaitingUserMessage` / `3013 WaitingAdminMessage` S→C share one layout: null-terminated UTF-8 sender + raw content bytes + trailing u8 seat id; the content length rides out-of-band (`body.len - sender_used - 1`). Memoryer shapes: `Messages/Requests/Messaging/SendWaitingMessageRequest.cs` (one `CollectionMessageField` byte array), `Messages/Responses/Messaging/Waiting{User,Admin}MessageResponse.cs` (string sender, byte-array content, byte seat id), seat filled from the room slot list (`Controllers/MessagingController.cs`). Encore 1.0.0 `DefaultMessageCodec` encode vectors (opcode bytes included): `abc` → `C3 0B 61 62 63`, empty → bare `C3 0B`; user (`ab`, `abc`, seat 5) → `C4 0B 61 62 00 61 62 63 05`; admin (`ab`, `a`, seat 7) → `C5 0B 61 62 00 61 07`; empty user → `C4 0B 00 00`. Caveat: Encore's own decoder throws `ArgumentOutOfRangeException` on the 3012/3013 vectors (middle-collection plus trailing field), so the encode side is the verified contract and `o2jam-net::rooms` inverts it. Exe side: five send sites push opcode 3011 with a zero word then send indirectly (files `0xb9385`, `0xb95b4`, `0xb9742`, `0xe1aa6`, `0xe1ff7`; `ev_130b4726ca4f7075f8526a05fda5d876`); a receive cluster pushes 3012 (ten sites from file `0x15e601`) and 3013 (three sites from file `0x15f051`) beside the ControlList parent global `0x762B44` (`ev_aba36a3aa42dfa2b7bde94cae4e28a45`). The chat view (`EDIT_SWAIT_CHAT 0x16300014`, one ref at file `0xbaf1a`; `LIST_SWAIT_CHAT 0x1680002B`, five refs from file `0xb8e11`; `ev_f8422c8a059247042312e3d7224dbdff`) stages art, but row template `TEXT_SWAIT_CHAT 0x1640003C` has zero immediate refs — the exact row-feed call stays OPEN.

- `2012 SendMainRoomMessage` C→S: raw chat bytes fill the whole body (no prefix, no terminator; empty body = empty line) — the same layout as 3011. Memoryer (`Messages/Requests/Messaging/SendMainRoomMessageRequest.cs`) carries one `CollectionMessageField(order: 0)` byte array; the server re-broadcasts as 2013 (players) or 2014 (admins) via `Controllers/MessagingController.cs`. Exe send site: file `0x8fa1e` (`push 0; push 0x7dc`, indirect send call) in the lobby slash-command parser — `/w`, `/r`, `/h`, `/help` literals at VAs `0x647d60`–`0x647d34` select the 2017 whisper send (file `0x8fa02`) versus this channel send. `2013 MainRoomUserMessage` / `2014 MainRoomAdminMessage` S→C share one layout: null-terminated UTF-8 sender + raw content bytes to end of body (no seat id, unlike 3012/3013). Memoryer shapes: `Messages/Responses/Messaging/MainRoom{User,Admin}MessageResponse.cs` (string sender, trailing byte-array content). Exe receive handler for 2013 (file `0x15bfa0`) reads sender + content through the packet-reader helper, formats `[%12s] %s` (VA `0x64d8d4`), and feeds the ControlList parent global `0x762B44` (opcode push at file `0x15bff5`); three 2014 sites push `0x7de` beside the same parent (files `0x15c075`, `0x15c11a`, `0x15c151`). Observed with GNU objdump 2.47 slices plus Python 3.14.9 byte scans over the read-only 7.55 copy; no new REA dossier filed. Memoryer shapes are corroboration until per-field exe builder proof lands. `o2jam-net::rooms`: `SendMainRoomMessage`, `MainRoom{User,Admin}Message` (+ shared `MainRoomChatLine`).
- `2017 SendWhisper` C→S: null-terminated recipient + null-terminated content. Memoryer (`Messages/Requests/Messaging/SendWhisperMessageRequest.cs`): string recipient (order 0), string content (order 1); the server 2019-events the named recipient and answers 2018. Exe send sites (`push 0; push 0x7e1`, indirect send call): files `0x8f757`/`0x8fa02` (lobby `/w` branch), `0xb8ffc`/`0xb9369` (waiting room), `0xe1a85`/`0xe1fd3` (beside the 3011 room-chat sends). `2018 SendWhisper` S→C: `i32` invalid word (non-zero = undelivered) + null-terminated recipient + trailing-nullable content (absent when undelivered). Memoryer (`Messages/Responses/Messaging/SendWhisperResponse.cs`): bool `Invalid` as `MessageFieldCodec<int>` (order 0), string recipient (order 1), `string?` content (order 2); exe receive site at file `0x15c20b` (ControlList parent `0x762B44`). `2019 ReceiveWhisper` S→C event: null-terminated sender + null-terminated content (empty content still writes its terminator). Memoryer (`Messages/Events/Common/WhisperEventData.cs`): string sender (order 0), string content (order 1, default empty); exe receive site at file `0x15c5b0` (same ControlList feed). Observed with GNU objdump 2.47 slices plus Python 3.14.9 byte scans over the read-only 7.55 copy; no new REA dossier filed. Memoryer shapes are corroboration until per-field exe builder proof lands. `o2jam-net::rooms`: `SendWhisper`, `SendWhisperResponse`, `ReceiveWhisper`.

- `2015 Announce` C→S + `2016 Announcement` S→C + `2029 RankNotification` S→C event: the lobby notice triple. Announce/Announcement carry one null-terminated UTF-8 notice string, no prefix. Memoryer (`Messages/Requests|Responses/Messaging/Announcement{Request,Response}.cs`): one `StringMessageField(order: 0)`; the server fans 2015 out as 2016 to every channel (`Controllers/MessagingController.cs`). Exe sites: two 2015 sends (files `0x8f585`/`0x8f5dc`, `push 0; push 0x7df`, indirect `+0x5c` send call) on the lobby `/n ` branch (prefix VA `0x647d68`, behind the nonzero gate on byte global `0x768b6c` at file `0x8f53e`); the S→C dispatch subtracts base `0x7d3` (file `0x1582ec`), bounds `0x20` (file `0x1582f8`), and indexes the address table at file `0x158940` — 2015 (index `0x0c`) falls into the default case (file `0x158937`, no client handler), while 2016 (index `0x0d`) lands case file `0x1584df`, which calls handler VA `0x55c0a0` (file `0x15c0a0`). That handler reads exactly one string through the string-reader helper (`0x555ea0`) into a `0x408`-byte stack buffer, then feeds the ControlList parent global `0x762B44`: a count-`0xa` redraw via `0x4793a0`, else the text fans out as `0x7de` admin-message rows `(2, text)`/`(5, text)` via `0x479010` (files `0x15c11a`/`0x15c151`). `RankNotification`: `i32` invalid word (nonzero = drop) + `i32` music id + null-terminated nickname + `i32` ranking. Memoryer (`Messages/Events/MainRoom/RankNotificationEventData.cs`): bool `Invalid` as `MessageFieldCodec<int>` (order 0), music id (order 1), nickname (order 2), ranking (order 4 — order 3 dropped upstream). Exe: same dispatch, index `0x1a` → case file `0x158556` → handler VA `0x55b4d0` (file `0x15b4d0`), which reads the invalid word (`0x555d20`), drops the packet when nonzero (`cmp` file `0x15b527`), stages music/nickname/ranking in `.data` slots `0x77969c`/`0x7796a8`/`0x7796a0`, and forwards `(0, 0, 0x7ed, 0x12)` into the ControlList UI queue (`0x478d50`, file `0x15b575`). Observed with GNU objdump 2.47 slices plus Python byte scans over the read-only 7.55 copy; no new REA dossier filed. The one-string 2016 read byte-verifies the announce shape; the 2029 invalid gate matches the exe `cmp`/`jne`, and its field order is Memoryer corroboration against an exe-verified read sequence. OPEN: practical notice cap implied by the `0x408` stack buffer (Memoryer sets none), non-ASCII notice interop. Live capture 2026-11-08 (local Memoryer Full-mode, logging TCP proxy `127.0.0.1:15011` -> `15010` per `docs/relay.md` §12; authorize tester -> 1002/1004/2000/2002, then 2015 `LIVE-PROBE-2016 hello`): channel enter yields no 2016/2029 (1005/2001/2026/2003 only); the 2015 send frames as `1a 00 df 07` + 22-B NUL-terminated body and echoes as S->C 2016 `1a 00 e0 07` + the identical body, matching the one-string decoder exactly with no decoder change (`announcement_decodes_live_capture` in `rooms.rs`). 2029 untriggered live: Memoryer has no broadcast site (the `FinalizeRank` `GameRankUpdate` emit stays commented out) and 2027->2028 / 2030->2031 / score probes returned no 2029, so the music-id / nickname / ranking byte positions stay Memoryer-corroborated (`i32` invalid + `i32` music + NUL name + `i32` rank) against the exe-verified read sequence. `o2jam-net::rooms`: `Announce`, `Announcement`, `RankNotification`.

### 4d. Relay TCP (Live Mode) — `RelayCommand`, matched in-exe

| Op | Name | Dir | In-exe anchor |
|---|---|---|---|
| 1 | PeerConnected | S→C | `SetID(1)` ctor file `0x18e100`, vtable ref `0x24e2ec` |
| 2 | PeerConfirm | C→S | `SetID(2)` ctor file `0x18ca60`, ref `0x24e27c`; payload: i32 code, 3 endpoints, u16, i32 key1/2, local+public `ConnectionEndpoint` (ports+IP) |
| 3 | PeerEndpointAssigned | S→C | `SetID(3)` ctor file `0x18e1e0`, ref `0x24e2fc` |
| 4 | Ping | C→S | `SetID(4)` ctor file `0x18cc50`, ref `0x24e28c`; payload: code, 3 endpoints, u16, u32 start/tick |
| 5 | UpdateGameStats | C→S | `SetID(5)` ctor file `0xea4e0`, ref `0x24b334` |
| 6 | ComboBroken (`CO2JamMissPack`) | C→S | `SetID(6)` ctor file `0x16dfe0`, ref `0x24dc1c`; RTTI `CO2JamMissPack` |
| 7 | ComboStarted (`CO2JamCoolPack`) | C→S | `SetID(7)` ctor file `0x16e080`, ref `0x24dc2c`; RTTI `CO2JamCoolPack` |
| 10/11 | CreateSession/DeleteSession | C→S | u8-counted member list of (key1,key2) pairs |

UDP relay datagram: `[u16 uncompressedLen][zlib([u8 type][u8 seq][u16 innerSize][u32 cmd][body])]`;
type ∈ {1 Unreliable, 2 Reliable, 3 Ack}; Ack = 4 bytes `[0x03][seq][0x00][0x00]`.
UDP is primary for Live, TCP fallback (freeze-prone at game start).

## 4e. Named decoder list (#898)

This is the named decoder bar. It covers the S→C decoders in
`crates/o2jam-net` whose 7.55 handler or read site carries a file offset
in this document (or in the in-code type docs repeated below). Every
listed decoder has a guard whose comment cites those offsets. Decoders
whose only evidence is a Memoryer shape with no exe offset stay OPEN and
are not in this bar; their next step is a handler sweep in the 7.55 copy.
Historic ticket line numbers (132/133) have drifted; section names are
the stable anchors. The six backlog-row-4 rows share REA batch
`ev_9526c3e80aa5e0b2379581b59b315c55db9ead55db0e59f9ea888f414605e5da`
(exe SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`);
their handler entries below are file offsets (VA minus `0x400000`).

| Decoder | Opcode | Guard(s) | Doc offsets |
|---|---|---|---|
| `ChannelList` | 1003 | `channel_list_decodes_count_prefixed_rows` | §4c: dispatcher `0x1583f1`, handler VA `0x559ff0` / file `0x159ff0` |
| `RoomCreated` | 2005 | `room_created_decodes_the_live_twenty_one_byte_broadcast` | §4b: opcode `0x07D5`, 21-byte body probe |
| `RoomRemoved` | 2007 | `room_removed_decodes_the_live_disband_broadcast` | §4b: opcode `0x07D7`, live disband probe |
| `MainRoomUserMessage` | 2013 | `user_message_carries_sender_plus_raw_content` | §4c: handler file `0x15bfa0` |
| `MainRoomAdminMessage` | 2014 | `admin_message_carries_sender_plus_raw_content` | §4c: receive sites `0x15c075`/`0x15c11a`/`0x15c151` |
| `Announcement` | 2016 | `announcement_decodes_live_capture` | §4c: dispatch base `0x1582ec`, case `0x1584df`, handler VA `0x55c0a0` / file `0x15c0a0` |
| `SendWhisperResponse` | 2018 | `whisper_answer_reports_invalid_without_content` | §4c: receive site file `0x15c20b` |
| `ReceiveWhisper` | 2019 | `receive_whisper_carries_sender_plus_text` | §4c: receive site file `0x15c5b0` |
| `RankNotification` | 2029 | `rank_notification_matches_wire_order` | §4c: case `0x158556`, handler VA `0x55b4d0` / file `0x15b4d0`, invalid gate `0x15b527` |
| `MusicScoreListAnswer` | 2031 | `score_list_answer_pins_easy_normal_hard_byte_order` | §4c: handler VA `0x55b590` / file `0x15b590`, row read `0x15b5fa`; D22 scan `0x40d5b`–`0x40f4f` |
| `JoinRoomResponse` | 3003 | `join_response_3003_reads_a_result_word_before_the_room` | handler VA `0x55cad0` / file `0x15cad0`; field widths in `docs/codec-body-widths.md` |
| `UserJoinedWaiting` | 3004 | `user_joined_waiting_decodes_the_captured_wire_body` | §4c: opcode `0x0BBC`, 103-byte wire body |
| `ExitWaitingAnswer` | 3006 | `exit_waiting_3006_reads_one_result_word_and_tolerates_a_tail` | handler VA `0x55d700` / file `0x15d700` |
| `RoomClosedNotice` | 3010 | `room_closed_3010_carries_bytes_the_handler_never_reads` | handler VA `0x55e2f0` / file `0x15e2f0`; no packet read |
| `RoomDisappearedNotice` | 3014 | `room_disappeared_3014_carries_bytes_the_handler_never_reads` | handler VA `0x55f210` / file `0x15f210`; no packet read |
| `UserLeftWaiting` | 3007 | `user_left_waiting_decodes_the_captured_wire_body` | §4c: opcode `0x0BBF`, eight-byte wire body |
| `WaitingUserMessage` | 3012 | `user_message_matches_encore_vector` | §4c: ten receive sites from file `0x15e601` |
| `WaitingAdminMessage` | 3013 | `admin_message_matches_encore_vector` | §4c: three receive sites from file `0x15f051` |
| `WaitingMusicChanged` | 4001 | `waiting_music_changed_4001_reads_id_difficulty_then_speed` | handler VA `0x55f2d0` / file `0x15f2d0` |
| `RoomArenaEcho` | 4003 | `room_arena_echo_encodes_plain_stage` | §4c 4002: handler VA `0x55f3c0` / file `0x15f3c0`, read `0x15f3c3`, case `0x158655` |
| `SetRoomMusicEcho` | 4005 | `room_music_echo_4005_reads_one_seat_byte_below_eight` | handler VA `0x55f3f0` / file `0x15f3f0` |
| `RoomTeamChanged` | 4007 | `room_team_changed_round_trips_slot_and_key` | handler file `0x15f470` (type doc), slot/key reads, UI forward `0x478d50` |
| `MemberReadyStateChanged` | 4009 | `member_ready_state_changed_encodes_member_then_flag` | handler file `0x15f5b0`, seat store `0x140d77`, ready gate `0xb5560` (type doc) |
| `ScoreSubmission` | 4017 | `score_submission_round_trips_member_byte` | §4c: handler file `0x15fba0`, one-byte read `0x15fbad`, case `0x1586cc` |
| `ScoreCompleted` | 4018 | `score_completed_decodes_live_capture`, `score_completed_reports_unfunded_count_without_capping` | §4c: handler file `0x15fbe0`, memset `0x15fc17`, loop exits `0x15fc80`/`0x15fce2`/`0x15fd28` |
| `GameRankUpdate` | 4040 | `game_rank_update_round_trips_leader_places`, `decoded_4040_places_never_change_the_result_banner_frame` | §4c: handler file `0x159a60`, writer `0x1414ad`, no result-screen reader |
| `ChannelLoginResponse` | 1005 | `channel_login_response_pins_the_second_word_for_result_one`, `channel_login_response_rejects_wrong_body_lengths` | handler VA `0x55a110` / file `0x15a110`; REA `ev_65e7e0c147a0b3c35d06d24286d4c41bbf9f20e58617dfdfca33b1eb13f08774` |
| `ChannelLogoutResponse` | 2022 | `channel_logout_answer_reads_one_result_word`, `channel_logout_answer_keeps_bytes_after_the_result`, `channel_logout_answer_rejects_a_short_result_word` | handler VA `0x55c660` / file `0x15c660`; same REA batch |
| `RoomParameterChanged` | 2023 | `room_parameter_changed_pins_slot_word_and_two_descriptor_bytes`, `room_parameter_changed_rejects_a_body_shorter_than_eight_bytes` | handler VA `0x55c790` / file `0x15c790`; same REA batch |
| `MusicPlayRankingAnswer` | 2028 | `play_ranking_answer_pins_self_row_then_counted_rows`, `play_ranking_answer_rejects_a_row_missing_its_last_word` | handler VA `0x55b230` / file `0x15b230`; same REA batch |
| `MusicMaxScoreAnswer` | 2033 | `max_score_answer_pins_result_and_score_word_widths`, `max_score_answer_rejects_a_body_without_the_score_word` | handler VA `0x55b640` / file `0x15b640`; same REA batch |
| `WaitingSkillChanged` | 4024 | `waiting_skill_4024_pins_counted_u32_ids_value_and_member` | handler VA `0x5602a0` / file `0x1602a0`, REA `ev_a084750239d3e36402e9c375f8a9e14dbeefb436116e401de0b2da2cacd943c7`; body widths in `docs/codec-body-widths.md` |
| `WaitingSkillExChanged` | 4058 | `waiting_skill_4058_tolerates_bytes_after_the_member_byte` | handler VA `0x560600` / file `0x160600`; same REA batch |

`AuthResponse` 1001 and `CharacterInfo` 2001 stay OPEN in the named bar: the
success-side pass-info strings and the post-inventory character word are not
yet named. Their next reads are pinned in `docs/pins/opcode-census.md` §"Field
shapes pinned in the opcode pass".

## 4f. Named scripted-gateway flow list (#899)

This is the named CI bar for request/response round trips. Each row is
driven by `every_named_flow_round_trips_through_the_scripted_gateway` in
`crates/o2jam-net/src/gateway_flows.rs` (tier 2, ADR-0014): the guard
sends the request through `GatewayConnection::exchange`, checks the bytes
at the in-test gateway, and decodes the answer with the production codec.
Event-only flows and player-visible UI legs stay on their existing guards
(`rank_update_traces_the_eight_place_bytes_from_the_gateway`,
`shop_buy_round_trips_through_scripted_gateway`,
`myroom_gift_claim_round_trips_and_lands_in_bag_through_scripted_gateway`); they are
not duplicated here.

| Flow | C→S | S→C | Answer codec |
|---|---|---|---|
| `authorize_1000_1001` | 1000 | 1001 | `AuthResponse` |
| `channel_list_1002_1003` | 1002 | 1003 | `ChannelList` |
| `channel_login_1004_1005` | 1004 | 1005 | `ChannelLoginResponse` |
| `character_info_2000_2001` | 2000 | 2001 | `CharacterInfo` |
| `room_list_2002_2003` | 2002 | 2003 | `RoomList` |
| `create_room_2004_2006` | 2004 | 2006 | `CreateRoomResponse` |
| `join_waiting_3002_3003` | 3002 | 3003 | `JoinRoomResponse` |
| `music_score_list_2030_2031` | 2030 | 2031 | `MusicScoreListAnswer` |
| `submit_score_4016_4018` | 4016 | 4018 | `ScoreCompleted` |
| `shop_buy_5000_5001` | 5000 | 5001 | `SyncItemPurchaseReply` (observed 152-byte shape) |
| `gift_list_5017_5018` | 5017 | 5018 | `GetGiftMessageListResponse` |
| `payment_5015_5016` | 5015 | 5016 | `StartPaymentResponse` |
| `cash_refresh_5028_5029` | 5028 | 5029 | `SyncCashPointResponse` |
| `free_pass_5025_5026` | 5025 | 5026 | `SyncFreePassResponse` |

## 5. Offline-playable verdict

Plays offline (no server): chart load/decrypt (`new`-XOR + `ojn` slices), OJM decode,
`o2jam-game` judgement/scoring, `o2jam-shell` window/input, `play --chart/--ojm/--no-sound`,
`OJNList.dat` song index, `option.ini` display settings.
Needs a server: login/auth (`OTwo.exe` RSA params + gateway 15010), planet/channel/room
lifecycle, any multiplayer incl. Live relay + UHP, `SubmitScore`/rankings,
shop/cash/gifts, FTP song fetch + `5012` sync, all `game1.o2jam.com`/`o2jam.*` web flows.

## 6. Unknowns (not claimed)

- Exact length-prefix semantics of the TCP frame beyond id-at-offset-2; gateway↔channel
  port `15047` is server-side only.
- Per-opcode handler coverage inside the exe (dispatch is virtualized; only relay
  `SetID(1..7)` ctors pinned above).
- `Terminate 65520` trigger; `LegacyPing 6000` vs `Ping 6001` usage split.
- UDP game ports (only TCP `15010` pinned in-exe; relay ports come from server).
