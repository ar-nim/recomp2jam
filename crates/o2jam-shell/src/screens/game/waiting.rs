//! Queued session-bridge sends behind the shell screens: the
//! wire-queue outbox the session seam drains (#139 cluster 1).

use o2jam_net::gift::ClaimGift;
use o2jam_net::play::{SetRoomArena, SetRoomMusic};
use o2jam_net::shop::{
    CheckName, EnterShop, EquipItem, ExitShop, RefreshBag, SyncItemPurchase, SyncMusicPurchase,
};
use o2jam_net::wallet::StartPayment;
use o2jam_net::{
    ChannelState, CreateRoom, ExitPlaying, ExitWaiting, JoinRoom, Ready, SetRoomParams,
    SetRoomTeam, StartGame,
};

/// UI message posted by a staged Waiting ambient control. The exe
/// builds the word as `kind << 16 | (code & 0xfff)` and posts it through
/// `FUN_00478c90` -> `FUN_0047edf0` (dossier `ev_63d154f...`). Neither
/// sheet is staged in this tree, so the press is recorded, never
/// rendered as an invented dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitingAmbientRequest {
    /// Change-title: master-only case `0x16200047`, message `4<<16|8`.
    ChangeTitle,
    /// Emotion help: case `0x16200048`, message `0xb<<16|0x48`.
    Emotion,
}

impl WaitingAmbientRequest {
    /// Request behind one staged control code and local role. The exe's
    /// Waiting dispatcher gates CHANGE_TITLE on the master byte
    /// (`FUN_004b2540` file `0xb26ac`); EMOTION answers for every seat
    /// (`FUN_004b81e0` case `0x16200048`).
    #[must_use]
    pub fn from_code_for_role(code: u32, is_master: bool) -> Option<Self> {
        match code {
            0x1620_0047 => is_master.then_some(Self::ChangeTitle),
            0x1620_0048 => Some(Self::Emotion),
            _ => None,
        }
    }

    /// Control code the exe dispatches for this request.
    #[must_use]
    pub const fn code(self) -> u32 {
        match self {
            Self::ChangeTitle => 0x1620_0047,
            Self::Emotion => 0x1620_0048,
        }
    }

    /// UI message word the exe posts (`kind << 16 | low control word`).
    #[must_use]
    pub const fn message_word(self) -> u32 {
        match self {
            Self::ChangeTitle => 0x0004_0008,
            Self::Emotion => 0x000B_0048,
        }
    }
}

/// Qualified boot-3 Result/RETRY manifest (#418). The checked #294
/// story claimed Waiting re-entry; these frames show the personal-room
/// backdrop instead. Pins live here beside the queued 4010 they name.
#[allow(dead_code)]
pub(crate) const RESULT_RETRY_MANIFEST_SHA256: &str =
    "96b37640e15536e66379cbb3e688ad714636df794207aa37a08553014afed01d";
#[allow(dead_code)]
pub(crate) fn result_retry_manifest_sha256() -> &'static str {
    RESULT_RETRY_MANIFEST_SHA256
}
/// Frame hashes at +0.3/+1/+3 s after the RETRY click (MyRoom pixels).
#[allow(dead_code)]
pub(crate) const RESULT_RETRY_BACKDROP_FRAME_SHA256S: [&str; 3] = [
    "4a89faa5f7bc9655256d25d2c5680276c09be953e93a2c1418ea8bdc5c31e633",
    "74e6a2aeb39a8136cf8f06a3c21f1e9b7db3024aae329ac5589f949a38e84d3d",
    "c2ad594a44b115f7ea87b74dcd033776fa222af2f0bb89e59ec8ae0fda959feb",
];

/// One MyRoom request frame with an already-encoded body. The opcode
/// and body widths stay at the exe-pinned call site; the session seam
/// only owns framing and the gateway write. Used by the short
/// request/reply arms (5038 RefershBag and the confirm-item sends).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MyRoomWireSend {
    /// Request opcode (for example 5038).
    pub command: u16,
    /// Encoded body, empty for the exe's no-field sends.
    pub body: Vec<u8>,
}

/// Queued session-bridge sends behind the shell screens (#139
/// cluster 1: the Data Clump of all thirteen `pending_*` wire
/// queues). Every queueing arm stages its pinned body here and the
/// session seam drains it once through a `take_*` accessor; the
/// `has_pending_*` arms peek without draining. Pure data — no
/// screen, paint, or input logic — so unsent traffic reads without
/// touching the `ScreenGame` God class. `ScreenGame` keeps thin
/// delegates under the same names, so the session bridge and the
/// snapshot surface never change.
#[derive(Default)]
pub(crate) struct PendingOutbox {
    /// Committed create-room body awaiting the session send (2004).
    pub(crate) pending_create_room: Option<CreateRoom>,
    /// Committed change-room body awaiting the session send (3000): the
    /// create sheet's mode-`8` arm rewrites the room the player holds.
    pub(crate) pending_change_room_info: Option<SetRoomParams>,
    /// Committed locked-room join awaiting the session send (3002).
    pub(crate) pending_join: Option<JoinRoom>,
    /// Draft accepted by the change-nickname sheet's OK arm awaiting the
    /// session send (5032 `CheckName`; the exe queues `0x13a8` at file
    /// `0x5c200`).
    pub(crate) pending_check_name: Option<CheckName>,
    /// Queued team send awaiting the session (4004; the toggle owns it).
    pub(crate) pending_room_team: Option<SetRoomTeam>,
    /// Queued ready-clear awaiting the session (4008; the team switch owns it).
    pub(crate) pending_team_ready: bool,
    /// Queued song pick awaiting the session (4000; the dialog row owns it).
    pub(crate) pending_music_send: Option<SetRoomMusic>,
    /// Queued MUSELECT open (4051, empty body; exe control `0x16200003`
    /// posts `0xfd3` in `FUN_004ac280`/`FUN_004b2540`).
    pub(crate) pending_select_music_start: bool,
    /// Queued MUSELECT cancel close (4053, empty body; exe
    /// `FUN_004ab090`/`FUN_004b07e0` post `0xfd5` on `param_3 == 0`).
    pub(crate) pending_select_music_cancel: bool,
    /// Queued map-arrow stage word awaiting the session (4002; the
    /// master's MAPLEFT/RIGHT rects own it).
    pub(crate) pending_arena_send: Option<SetRoomArena>,
    /// Queued RETRY press awaiting the session (4010 `0xfaa`, empty;
    /// the result RETRY button and its Confirm arm own it).
    pub(crate) pending_result_retry: bool,
    /// Queued BACK press awaiting the session (4021 `0xfb5`, empty;
    /// the result BACK button and its Back arm own it).
    pub(crate) pending_result_back: bool,
    /// Queued Waiting room leave awaiting the session (`ExitWaiting`
    /// 3005, u16 exit type 0 — the pinned W8 body; the staged BACK
    /// button owns it). The shell advances locally on the click; the
    /// session flushes this before its next wire poll.
    pub(crate) pending_waiting_exit: Option<ExitWaiting>,
    /// Queued channel row-hit login awaiting the 1004 send
    /// (`FUN_00475260` emits only opcode `0x3ec`; no local Room
    /// transition exists in that arm).
    pub(crate) pending_channel_login: Option<ChannelState>,
    /// Queued channel leave awaiting the session (`ChannelLogout`
    /// 2021, empty — the exe's channel-exit dispatch sends it, ticket
    /// #175 pin; the Room Back key and BACK button own it). Memoryer
    /// stonewalls the next 1004 until it lands (probe: a second 1004
    /// without it draws a 1001 `-1` auth error, never a 1005).
    pub(crate) pending_channel_logout: bool,
    /// Queued battle result entry awaiting the session (4042 `0xfca`,
    /// empty; the song-end Result entry in team play owns it).
    pub(crate) pending_result_battle_entry: bool,
    /// Queued cart buy awaiting the session send (5000; the cart
    /// `BUYITEM` owns it).
    pub(crate) pending_shop_buy: Option<SyncItemPurchase>,
    /// Queued shop exit awaiting the session send (5007; the full-bleed
    /// BACK rect owns it).
    pub(crate) pending_exit_shop: Option<ExitShop>,
    /// Queued Room side entry awaiting the session send (5006; the
    /// three shop-family top tabs own it).
    pub(crate) pending_enter_shop: Option<EnterShop>,
    /// Queued BAGSORT refresh awaiting the session send (5038; the
    /// static arm at file `0x9bfa8` owns it, live wire tap OPEN).
    pub(crate) pending_refresh_bag: Option<RefreshBag>,
    /// Queued payment leg awaiting the session send (5015 empty;
    /// BUYITEM/GIFTITEM mode word `+0x969` 1/2, live tap OPEN).
    pub(crate) pending_start_payment: Option<StartPayment>,
    /// Queued song buy awaiting the session send (5010; the row
    /// buy buttons and the cart `BUYITEM` own it).
    pub(crate) pending_music_buy: Option<SyncMusicPurchase>,
    /// Committed equip send awaiting the session (5004; the apply
    /// button owns it).
    pub(crate) pending_equip: Option<EquipItem>,
    /// Committed gift claim awaiting the session (5023; MOVE owns it).
    pub(crate) pending_gift_claim: Option<ClaimGift>,
    /// MyRoom request frames awaiting the session bridge (5038 and
    /// the special-item confirm family).
    pub(crate) pending_myroom_sends: Vec<MyRoomWireSend>,
}

impl PendingOutbox {
    /// Queued team send for the session bridge, if any (4004). One
    /// take sends once; the next press replaces the queued team.
    pub(crate) fn take_room_team(&mut self) -> Option<SetRoomTeam> {
        self.pending_room_team.take()
    }
    /// Queued ready-clear for the session bridge, if any (4008).
    /// The team switch queues it directly behind its 4004.
    pub(crate) fn take_team_ready(&mut self) -> Option<Ready> {
        if self.pending_team_ready {
            self.pending_team_ready = false;
            Some(Ready)
        } else {
            None
        }
    }
    /// Whether a team-button pair is queued for the session bridge.
    #[must_use]
    pub(crate) fn has_pending_team_send(&self) -> bool {
        self.pending_room_team.is_some() || self.pending_team_ready
    }
    /// Queued song pick for the session bridge, if any (4000). One
    /// take sends once; the next row press replaces the queued pick.
    pub(crate) fn take_music_send(&mut self) -> Option<SetRoomMusic> {
        self.pending_music_send.take()
    }
    /// Discard a staged pick because its room no longer exists. The
    /// master's Waiting exit destroys the room (exe 3005 -> 2007, #268),
    /// so the queued 4000 must not reach another room's session flush.
    pub(crate) fn discard_music_send(&mut self) {
        self.pending_music_send = None;
    }
    /// Whether a dialog row pick is queued for the session bridge.
    #[must_use]
    pub(crate) fn has_pending_music_send(&self) -> bool {
        self.pending_music_send.is_some()
    }
    /// Take the queued MUSELECT open frame (4051, empty body).
    pub(crate) fn take_select_music_start(&mut self) -> bool {
        std::mem::take(&mut self.pending_select_music_start)
    }
    /// Take the queued MUSELECT cancel frame (4053, empty body).
    pub(crate) fn take_select_music_cancel(&mut self) -> bool {
        std::mem::take(&mut self.pending_select_music_cancel)
    }
    /// Queued map stage word for the session bridge, if any (4002).
    /// One take sends once; a later arrow press replaces the unsent word.
    pub(crate) fn take_arena_send(&mut self) -> Option<SetRoomArena> {
        self.pending_arena_send.take()
    }
    /// Queue a map-arrow stage word. A failed send calls this again so
    /// the next wire poll retries the same body.
    pub(crate) fn queue_arena_send(&mut self, arena: i32) {
        self.pending_arena_send = Some(SetRoomArena::new(arena));
    }
    /// Whether a map-arrow stage word is queued for the session bridge.
    #[must_use]
    pub(crate) fn has_pending_arena_send(&self) -> bool {
        self.pending_arena_send.is_some()
    }
    /// Queued RETRY press for the session bridge, if any (`StartGame`
    /// 4010, `0xfaa` — the exe's result RETRY relay event,
    /// `FUN_004c2f00` range, `ev_77ce98f1…`). One take sends once;
    /// the next press replaces the queue.
    pub(crate) fn take_result_retry(&mut self) -> Option<StartGame> {
        if self.pending_result_retry {
            self.pending_result_retry = false;
            Some(StartGame)
        } else {
            None
        }
    }
    /// Queued BACK press for the session bridge, if any (`ExitPlaying`
    /// 4021, `0xfb5` — the exe's result BACK relay event,
    /// `docs/cresult-anchors.md` `ev_77ce98f1…`). One take sends once;
    /// the next press replaces the queue.
    pub(crate) fn take_result_back(&mut self) -> Option<ExitPlaying> {
        if self.pending_result_back {
            self.pending_result_back = false;
            Some(ExitPlaying)
        } else {
            None
        }
    }
    /// Queued Waiting leave for the session bridge, if any
    /// (`ExitWaiting` 3005). One take sends once; a second BACK
    /// replaces the unsent leave.
    pub(crate) fn take_waiting_exit(&mut self) -> Option<ExitWaiting> {
        self.pending_waiting_exit.take()
    }
    /// Queued channel row-hit login, if any (`ChannelLogin` 1004).
    pub(crate) fn take_channel_login(&mut self) -> Option<ChannelState> {
        self.pending_channel_login.take()
    }
    /// Queued channel leave for the session bridge, if any
    /// (`ChannelLogout` 2021, empty — ticket #175 pin). One take sends
    /// once; a leave queued while one is still unsent replaces it.
    pub(crate) fn take_channel_logout(&mut self) -> bool {
        if self.pending_channel_logout {
            self.pending_channel_logout = false;
            true
        } else {
            false
        }
    }
    /// Queued battle result entry for the session bridge, if any
    /// (`GetLiveState` 4042, `0xfca` — byte-verified empty,
    /// `docs/relay.md` §10, gated on the battle global `0x7789e6`).
    /// One take sends once; the next battle entry replaces the queue.
    pub(crate) fn take_result_battle_entry(&mut self) -> Option<o2jam_net::relay::GetLiveState> {
        if self.pending_result_battle_entry {
            self.pending_result_battle_entry = false;
            Some(o2jam_net::relay::GetLiveState)
        } else {
            None
        }
    }
    /// Committed create-room body awaiting the session send (2004).
    pub(crate) fn take_create_room(&mut self) -> Option<CreateRoom> {
        self.pending_create_room.take()
    }
    /// Committed change-room body awaiting the session send (3000).
    pub(crate) fn take_change_room_info(&mut self) -> Option<SetRoomParams> {
        self.pending_change_room_info.take()
    }
    /// Put a failed 3000 back so the next paint retries the same body.
    pub(crate) fn requeue_change_room_info(&mut self, request: SetRoomParams) {
        self.pending_change_room_info = Some(request);
    }
    /// Committed locked-room join awaiting the session send (3002).
    pub(crate) fn take_join(&mut self) -> Option<JoinRoom> {
        self.pending_join.take()
    }
    /// Draft accepted by the change-nickname sheet awaiting the session
    /// send (5032). One take sends once.
    pub(crate) fn take_check_name(&mut self) -> Option<CheckName> {
        self.pending_check_name.take()
    }
    /// Put a failed 5032 back so the next paint retries the same draft.
    pub(crate) fn requeue_check_name(&mut self, request: CheckName) {
        self.pending_check_name = Some(request);
    }
    /// Committed equip send for the session bridge, if any (5004).
    /// One take sends once; the next apply replaces the queued send.
    pub(crate) fn take_equip_send(&mut self) -> Option<EquipItem> {
        self.pending_equip.take()
    }
    /// Put a failed equip send back so the next session paint retries
    /// the same body instead of losing the wire apply.
    pub(crate) fn requeue_equip_send(&mut self, equip: EquipItem) {
        self.pending_equip = Some(equip);
    }
    /// Whether an equip send is queued for the session bridge.
    #[must_use]
    pub(crate) fn has_pending_equip_send(&self) -> bool {
        self.pending_equip.is_some()
    }
    /// Committed gift claim for the session bridge, if any (5023).
    /// One take sends once; the next MOVE replaces the queued claim.
    pub(crate) fn take_gift_claim(&mut self) -> Option<ClaimGift> {
        self.pending_gift_claim.take()
    }
    /// Queue one MyRoom request frame for the session bridge. Bodies
    /// are built at the pinned call site; later presses append, never
    /// replace, so two distinct requests cannot cancel each other.
    pub(crate) fn queue_myroom_send(&mut self, command: u16, body: Vec<u8>) {
        self.pending_myroom_sends
            .push(MyRoomWireSend { command, body });
    }
    /// Drain the MyRoom request queue once, in press order.
    pub(crate) fn take_myroom_sends(&mut self) -> Vec<MyRoomWireSend> {
        std::mem::take(&mut self.pending_myroom_sends)
    }
    /// Whether a MyRoom request frame is still unsent.
    #[must_use]
    pub(crate) fn has_pending_myroom_sends(&self) -> bool {
        !self.pending_myroom_sends.is_empty()
    }
    /// Queued cart buy for the session bridge, if any (5000). One
    /// body per `BUYITEM` commit; the seam drains it.
    pub(crate) fn take_shop_buy(&mut self) -> Option<SyncItemPurchase> {
        self.pending_shop_buy.take()
    }
    /// Queued shop exit for the session bridge, if any (5007). One
    /// BACK press sends once.
    pub(crate) fn take_exit_shop(&mut self) -> Option<ExitShop> {
        self.pending_exit_shop.take()
    }
    /// Queued shop entry for the session bridge, if any (5006). One
    /// Room top-tab press sends once; a rejected visit queues nothing.
    pub(crate) fn take_enter_shop(&mut self) -> Option<EnterShop> {
        self.pending_enter_shop.take()
    }
    /// Queued bag refresh for the session bridge, if any (5038). One
    /// BAGSORT press sends once; the next press replaces an unsent one.
    pub(crate) fn take_refresh_bag(&mut self) -> Option<RefreshBag> {
        self.pending_refresh_bag.take()
    }
    /// Queued 5015 StartPayment for the session bridge, if any.
    pub(crate) fn take_start_payment(&mut self) -> Option<StartPayment> {
        self.pending_start_payment.take()
    }
    /// Queued song buy for the session bridge, if any (5010). One
    /// body per row or cart commit; the seam drains it.
    pub(crate) fn take_music_buy(&mut self) -> Option<SyncMusicPurchase> {
        self.pending_music_buy.take()
    }
}
