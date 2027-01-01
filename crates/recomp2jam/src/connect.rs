//! Online login flow against a Memoryer gateway.
//!
//! Phase 1 of `docs/client-server-plan.md`: connect, authorize,
//! list channels, optionally log into one — all through
//! [`GatewayConnection::exchange`]. Relay keys normally arrive via
//! the launcher (`OTwo.exe … |test|??|addr|port` argv); without one,
//! they default to zero and the server decides.

use std::net::{SocketAddr, SocketAddrV4};

use crate::live_stats::{apply_peer_update, jam_tick_for_score, life_tick_for_score};
use anyhow::{bail, Context, Result};
use o2jam_game::{PeerBars, QueueEvent, RankDelivery};
use o2jam_net::{
    play::{MusicListAnswer, RoomArenaEcho},
    shop::SyncItemPurchasePrefix,
    wallet::{SyncCashPoint, SyncCashPointResponse},
    EmptyMessage, Frame,
};
use o2jam_net::{
    AuthResponse, AuthResult, AuthorizeRequest, ChannelList, ChannelLogin, ChannelLoginResponse,
    ChannelState, CharacterInfo, ConfirmMusicLoaded, ExitPlaying, FinalizeRank, GameStatsUpdate,
    GatewayConnection, Gender, Generic, GetMusicList, JoinRoom, JoinRoomResponse, MusicState,
    Request, Response, RoomList, RoomListEntry, SendMusicList, SetRoomArena, SetRoomMusic,
    StartGame, StatKind, SubmitScore, UpdateGameStats, UpdateMusicState, WireMessage,
};

/// Lift one wire decode/IO error into an anyhow error, preserving the
/// error's own `{source}` text — the shared tail of every frame read,
/// decode, and send in the login flow and the session loops.
pub(crate) fn net_context(source: impl std::fmt::Display) -> anyhow::Error {
    anyhow::anyhow!("{source}")
}

// The report shape and its renderer live together in the library; the
// login flow keeps these names as its local vocabulary.
pub use o2jam_net::connect_report::{name_result, ConnectReport, SongFlowReport, WalletReport};

/// Login options (see `recomp2jam connect --help`).
#[derive(Debug, Clone)]
pub struct ConnectOptions {
    /// Gateway host.
    pub host: String,
    /// Gateway TCP port.
    pub port: u16,
    /// Account id.
    pub user_id: i32,
    /// Username.
    pub token: String,
    /// Account gender.
    pub gender: Gender,
    /// Relay key from launcher auth (0 without one).
    pub relay_key1: i32,
    /// Relay key from launcher auth (0 without one).
    pub relay_key2: i32,
    /// `(gateway, channel)` to enter after listing; `None` lists only.
    pub channel: Option<(i16, i16)>,
    /// Fetch character info after authorizing.
    pub character: bool,
    /// Fetch wallet balances after character info (needs `character`).
    pub wallet: bool,
    /// `avatar.opa` path: stack the worn figure from the fetched
    /// equipment (`None` skips avatar work; needs `character`).
    pub avatar_opa: Option<String>,
    /// Room number to join after the channel login (`None` skips;
    /// needs a channel).
    pub join_room: Option<i32>,
    /// Password for `--join-room` (empty when unlocked).
    pub room_password: String,
    /// Host song flow after the room join (`None` skips; needs a
    /// room the gateway lets us host).
    pub song: Option<SongFlowOptions>,
}

/// Parse a `--gender` word.
pub fn parse_gender(word: &str) -> Result<Gender> {
    match word.to_ascii_lowercase().as_str() {
        "male" | "m" | "1" => Ok(Gender::Male),
        "female" | "f" | "0" => Ok(Gender::Female),
        "any" | "unknown" | "" => Ok(Gender::Any),
        _ => bail!("unknown gender '{word}' (want male, female, or any)"),
    }
}

/// Parse a `--stat-kind` word (`UpdateGameStats` channel).
pub fn parse_stat_kind(word: &str) -> Result<StatKind> {
    match word.to_ascii_lowercase().as_str() {
        "life" | "0" => Ok(StatKind::Life),
        "jam" | "1" => Ok(StatKind::Jam),
        _ => bail!("unknown stat kind '{word}' (want life or jam)"),
    }
}

/// Host song-flow tunables (plan Phases 3–4).
///
/// Every field maps to one documented `play.rs` wire field; the flow
/// runs select → arena → list → sync → start → loaded → tick →
/// submit → rank → exit. Needs channel membership plus a room the
/// gateway lets us host (host-only steps reject outsiders).
#[derive(Debug, Clone)]
pub struct SongFlowOptions {
    /// Room song id (`SetRoomMusic` 4000).
    pub music_id: u16,
    /// Music state our client announces for that song (`UpdateMusicState`
    /// 4025, `docs/music-availability.md` §2). The caller derives it:
    /// the CLI scans the install's `Music` folder and reports `Ready`
    /// only when the chart file is there.
    pub music_state: MusicState,
    /// Chart difficulty code (0 EX, 1 NX, 2 HX, 3 RX).
    pub difficulty: u8,
    /// Scroll-speed code (`SetRoomMusic` + `ConfirmMusicLoaded`).
    pub speed: u8,
    /// Room stage word (`SetRoomArena` 4002, echoed as 4003).
    pub arena_id: i32,
    /// Room slot the caller holds (`--member-id`).
    ///
    /// No frame in this flow carries it any more: the honest
    /// announcement is the state byte of `UpdateMusicState` (§2), and
    /// the blind `SyncMemberMusicState`/`SetDownloadProgress` pair that
    /// used it is gone. The acquire ping (`4034`/`4036`) and the
    /// download progress (`4038`, per member) that do carry a slot are
    /// slices 3-4 (#276).
    pub member_id: u8,
    /// Power skill-ring id (`ConfirmMusicLoaded` 4012).
    pub power_skill_id: i32,
    /// Life or Jam channel (`UpdateGameStats` 4014).
    pub stat_kind: StatKind,
    /// Channel value for the tick.
    pub stat_value: u16,
    /// Hit sequence number for the tick.
    pub stat_sequence: i32,
    /// Running score for the tick.
    pub stat_score: u32,
    /// Cool hits (`SubmitScore` 4016).
    pub cool: u16,
    /// Good hits.
    pub good: u16,
    /// Bad hits.
    pub bad: u16,
    /// Misses.
    pub miss: u16,
    /// Best combo.
    pub max_combo: u16,
    /// Final jam level.
    pub jam: u16,
    /// Best jam level.
    pub max_jam: u16,
    /// Final score.
    pub final_score: u32,
    /// Remaining life.
    pub life: u8,
    /// Long-note bonus total (tick and tally).
    pub long_note_score: i32,
    /// How long to wait for the peer-bar echo (best effort).
    pub peer_bar_timeout: std::time::Duration,
}

impl SongFlowOptions {
    /// Live-proven synthetic tally for `music_id` (defaults mirror
    /// the fake-gateway test vectors). `music_state` is the honest
    /// 4025 answer for that song; it has no default, because a claim
    /// of `Ready` without the file on disk is exactly the #276 defect.
    #[must_use]
    pub fn new(music_id: u16, music_state: MusicState) -> Self {
        Self {
            music_id,
            music_state,
            difficulty: 2,
            speed: 1,
            arena_id: 0,
            member_id: 0,
            power_skill_id: 0,
            stat_kind: StatKind::Jam,
            stat_value: 3,
            stat_sequence: 1,
            stat_score: 210,
            cool: 10,
            good: 2,
            bad: 0,
            miss: 0,
            max_combo: 12,
            jam: 1,
            max_jam: 1,
            final_score: 2210,
            life: 100,
            long_note_score: 0,
            peer_bar_timeout: std::time::Duration::from_secs(3),
        }
    }

    /// Outgoing 4014 tick for the configured channel and score tail.
    ///
    /// Funneled through the live-stats score builders so the wire
    /// always carries saturated score state, never a hand-built body.
    #[must_use]
    pub fn tick(&self) -> UpdateGameStats {
        match self.stat_kind {
            StatKind::Life => life_tick_for_score(
                self.stat_value,
                u64::from(self.stat_score),
                self.stat_sequence,
                self.long_note_score,
            ),
            StatKind::Jam => jam_tick_for_score(
                u64::from(self.stat_score),
                u32::from(self.stat_value),
                self.stat_sequence,
                self.long_note_score,
            ),
        }
    }
}

/// How long a blocking read waits outside the peer-bar window.
///
/// Mirrors `GatewayConnection`'s own default (`client.rs`
/// `DEFAULT_IO_TIMEOUT`); restored after the peer-bar window so the
/// connection behaves as the login flow left it.
const SONG_FLOW_IO_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// Read until `expected` arrives, collecting broadcasts on the way.
///
/// Keepalives (6000/6001) stay silent; every other skipped id is
/// reported in `skipped` so no server dispatch vanishes quietly.
fn await_lenient(
    gateway: &mut GatewayConnection,
    expected: u16,
    skipped: &mut Vec<u16>,
) -> Result<Frame, o2jam_net::Error> {
    loop {
        let frame = gateway.next_frame()?;
        if frame.id == expected {
            return Ok(frame);
        }
        if Generic::from_id(frame.id).is_none() {
            skipped.push(frame.id);
        }
    }
}

/// Run the host song flow over an authorized, room-joined gateway.
///
/// Fire-and-forget sends carry the play steps (including the honest
/// `UpdateMusicState` 4025 for the room's song); only the arena echo
/// (4002 → 4003) and the music list (4030 → 4031) plus the peer-bar
/// echo (4015, best effort) await replies. Returns what the list
/// step learned.
pub fn run_song_flow(
    gateway: &mut GatewayConnection,
    options: &SongFlowOptions,
) -> Result<SongFlowReport> {
    let mut skipped = Vec::new();
    send_select(gateway, options)?;
    let arena_echo = select_arena(gateway, options, &mut skipped)?;
    let listed = fetch_music_list(gateway, &mut skipped)?;
    send_music_state(gateway, options)?;
    send_start(gateway, options)?;
    send_tick(gateway, options)?;
    let peer_echo = await_peer_bar(gateway, options, &mut skipped);
    let (peer_bar, peers, peer_queue, peer_ranks) = mirror_peer_bar(peer_echo);
    send_tally(gateway, options)?;
    gateway
        .set_timeouts(Some(SONG_FLOW_IO_TIMEOUT))
        .map_err(net_context)?;
    Ok(SongFlowReport {
        music_entries: listed.entries.len(),
        free_music: listed.free_music,
        arena_echo,
        peer_bar,
        peers,
        peer_queue,
        peer_ranks,
        skipped,
    })
}

fn send_select(gateway: &mut GatewayConnection, options: &SongFlowOptions) -> Result<()> {
    let select = SetRoomMusic {
        music_id: options.music_id,
        difficulty: options.difficulty,
        speed: options.speed,
    };
    gateway
        .send_frame(Request::SetRoomMusic.id(), &select.encode_body())
        .map_err(net_context)
}

/// Send the stage word and assert the gateway echoes it back.
///
/// A mismatched echo means the room stage did not take, so the
/// flow fails instead of playing on the wrong stage.
fn select_arena(
    gateway: &mut GatewayConnection,
    options: &SongFlowOptions,
    skipped: &mut Vec<u16>,
) -> Result<RoomArenaEcho> {
    let stage = SetRoomArena::new(options.arena_id);
    gateway
        .send_frame(Request::SetRoomArena.id(), &stage.encode_body())
        .map_err(net_context)?;
    let frame = await_lenient(gateway, RoomArenaEcho::COMMAND, skipped).map_err(net_context)?;
    let echo = RoomArenaEcho::decode_frame(&frame).map_err(net_context)?;
    if echo.arena != options.arena_id {
        bail!(
            "arena echo mismatch: sent {} but got {}",
            options.arena_id,
            echo.arena
        );
    }
    Ok(echo)
}

fn fetch_music_list(
    gateway: &mut GatewayConnection,
    skipped: &mut Vec<u16>,
) -> Result<MusicListAnswer> {
    gateway
        .send_frame(Request::GetMusicList.id(), &GetMusicList.encode_body())
        .map_err(net_context)?;
    let frame = await_lenient(gateway, MusicListAnswer::COMMAND, skipped).map_err(net_context)?;
    MusicListAnswer::decode_frame(&frame).map_err(net_context)
}

/// Announce our music state for the room's song (`UpdateMusicState`
/// 4025).
///
/// `docs/music-availability.md` §2: the exe sends one state byte per
/// announcement — `Ready 0` when the chart file sits in the install's
/// `Music` folder, `NoMusic 1` when it does not — and nothing else
/// rides the frame. The former shape published a bare
/// `SyncMemberMusicState` plus `SetDownloadProgress(100)`, which told
/// the gateway every member had its song whatever the disk said; a
/// download that has not started has no percentage to report (real
/// progress rides `4038` from the FTP engine, §4), so that blind claim
/// is gone rather than re-sent.
fn send_music_state(gateway: &mut GatewayConnection, options: &SongFlowOptions) -> Result<()> {
    let state = UpdateMusicState {
        state: options.music_state,
    };
    gateway
        .send_frame(Request::UpdateMusicState.id(), &state.encode_body())
        .map_err(net_context)
}

fn send_start(gateway: &mut GatewayConnection, options: &SongFlowOptions) -> Result<()> {
    gateway
        .send_frame(Request::StartGame.id(), &StartGame.encode_body())
        .map_err(net_context)?;
    let loaded = ConfirmMusicLoaded {
        power_skill_id: options.power_skill_id,
        speed: options.speed,
    };
    gateway
        .send_frame(Request::ConfirmMusicLoaded.id(), &loaded.encode_body())
        .map_err(net_context)
}

fn send_tick(gateway: &mut GatewayConnection, options: &SongFlowOptions) -> Result<()> {
    gateway
        .send_frame(Request::UpdateGameStats.id(), &options.tick().encode_body())
        .map_err(net_context)
}

enum PeerEcho {
    Stats(GameStatsUpdate),
    Ranks(o2jam_net::play::RankExchange),
}

/// Wait briefly for the tracker's peer-bar echo; `None` means the
/// room stayed quiet (solo rooms may), never a hard failure. Selectors
/// 0/1 carry the 13-byte stats echo; any other selector carries the
/// 11-byte rank exchange (`FUN_0055fa20`, EV_QA `ev_d1cd9c25…`).
fn await_peer_bar(
    gateway: &mut GatewayConnection,
    options: &SongFlowOptions,
    skipped: &mut Vec<u16>,
) -> Option<PeerEcho> {
    gateway.set_timeouts(Some(options.peer_bar_timeout)).ok()?;
    let frame = await_lenient(gateway, GameStatsUpdate::COMMAND, skipped).ok()?;
    if frame.payload.len() < 3 || frame.payload[0] >= 8 {
        return None;
    }
    let selector = u16::from_le_bytes([frame.payload[1], frame.payload[2]]);
    match selector {
        0 | 1 => GameStatsUpdate::decode_frame(&frame)
            .ok()
            .map(PeerEcho::Stats),
        _ => o2jam_net::play::RankExchange::decode_frame(&frame)
            .ok()
            .map(PeerEcho::Ranks),
    }
}

/// Mirror one 4015 echo into fresh peer bars (quiet rooms stay empty).
fn mirror_peer_bar(
    echo: Option<PeerEcho>,
) -> (
    Option<GameStatsUpdate>,
    PeerBars,
    Option<QueueEvent>,
    Vec<RankDelivery>,
) {
    let mut peers = PeerBars::new();
    match echo {
        None => (None, peers, None, Vec::new()),
        Some(PeerEcho::Stats(update)) => {
            let applied = apply_peer_update(&mut peers, update);
            (Some(update), peers, applied.queue, applied.ranks)
        }
        Some(PeerEcho::Ranks(exchange)) => {
            let ranks = peers.apply_rank_broadcast(exchange.ranked_members);
            (None, peers, None, ranks)
        }
    }
}

fn send_tally(gateway: &mut GatewayConnection, options: &SongFlowOptions) -> Result<()> {
    let tally = SubmitScore {
        cool: options.cool,
        good: options.good,
        bad: options.bad,
        miss: options.miss,
        max_combo: options.max_combo,
        jam: options.jam,
        max_jam: options.max_jam,
        score: options.final_score,
        life: options.life,
        speed: options.speed,
        long_note_score: options.long_note_score,
    };
    gateway
        .send_frame(Request::SubmitScore.id(), &tally.encode_body())
        .map_err(net_context)?;
    gateway
        .send_frame(Request::FinalizeRank.id(), &FinalizeRank.encode_body())
        .map_err(net_context)?;
    gateway
        .send_frame(Request::ExitPlaying.id(), &ExitPlaying.encode_body())
        .map_err(net_context)
}

/// Connect, authorize, list channels, and optionally log into one,
/// keeping the transport.
///
/// The windowed client wraps the pair in an online session (see
/// `session::OnlineSession`); the headless `connect` command drops
/// the transport via [`connect_and_login`].
///
/// # Errors
///
/// Whatever the gateway login flow reports.
pub fn connect_and_login_with_transport(
    options: &ConnectOptions,
) -> Result<(ConnectReport, GatewayConnection)> {
    connect_and_login_staged(options, None)
}

/// Same boot, plus the exe's room-stage wire set after channel login:
/// 4030/4031, 2000/2001, 2002/2003, 5028/5029, 2010/2011, then 2024
/// (`#341`, `#850`).
///
/// The ids are the client's installed catalog rows (see
/// [`crate::owned_music_ids`]); the 2024 report drives member
/// DOWNLOADING badges on every other client in the room.
///
/// # Errors
///
/// Whatever the gateway login flow reports.
pub fn connect_and_login_with_room_stage(
    options: &ConnectOptions,
    installed_music_ids: &[u16],
) -> Result<(ConnectReport, GatewayConnection)> {
    connect_and_login_staged(options, Some(installed_music_ids))
}

fn connect_and_login_staged(
    options: &ConnectOptions,
    installed_music_ids: Option<&[u16]>,
) -> Result<(ConnectReport, GatewayConnection)> {
    let address = format!("{}:{}", options.host, options.port);
    let mut gateway = GatewayConnection::connect(address.as_str())
        .with_context(|| format!("connecting to {address}"))?;
    let auth_code = authorize(&mut gateway, options).context("authorizing")?;
    let channels = fetch_channels(&mut gateway).context("listing channels")?;
    let channel_login = match options.channel {
        Some((gateway_id, channel_id)) => Some(
            login_channel(&mut gateway, gateway_id, channel_id).context("logging into channel")?,
        ),
        None => None,
    };
    let staged_ids = channel_login
        .is_some()
        .then_some(installed_music_ids)
        .flatten();
    let mut staged_skipped = Vec::new();
    let mut music_list = None;
    if staged_ids.is_some() {
        // #341: the exe asks for the room catalog before the identity
        // and room-list reads, then polls members and reports its own
        // installed ids. Both reads tolerate channel broadcasts. Keep
        // the answer: the Music Shop right panel joins it to the
        // catalog titles (#878).
        music_list = Some(
            fetch_music_list(&mut gateway, &mut staged_skipped)
                .context("fetching room-stage catalog")?,
        );
    }
    let mut character = if options.character && staged_ids.is_some() {
        Some(fetch_character(&mut gateway).context("fetching character")?)
    } else {
        None
    };
    let rooms = if channel_login.is_some() {
        if staged_ids.is_some() {
            fetch_rooms_lenient(&mut gateway, &mut staged_skipped).context("listing rooms")?
        } else {
            fetch_rooms(&mut gateway).context("listing rooms")?
        }
    } else {
        Vec::new()
    };
    // 7.55 reads the wallet between the room list and the user list
    // (boot-1c tap; #850). The 5029 words come back in the report so
    // the boot can fold them into the same wallet the shop read uses.
    let cash_sync = if staged_ids.is_some() {
        Some(fetch_cash_sync(&mut gateway, &mut staged_skipped).context("syncing channel wallet")?)
    } else {
        None
    };
    if let Some(ids) = staged_ids {
        request_user_list(&mut gateway, &mut staged_skipped).context("listing room users")?;
        report_installed_music(&mut gateway, ids).context("reporting installed music")?;
        if !staged_skipped.is_empty() {
            tracing::debug!(ids = ?staged_skipped, "skipped broadcasts during room stage");
        }
    }
    let join = match (options.join_room, &channel_login) {
        (Some(number), Some(_)) => {
            Some(join_room(&mut gateway, number, &options.room_password).context("joining room")?)
        }
        _ => None,
    };
    let song = match (&options.song, &join) {
        (Some(flow), Some(_)) => {
            Some(run_song_flow(&mut gateway, flow).context("running song flow")?)
        }
        _ => None,
    };
    // Character info requires channel membership (server-verified:
    // `ChannelAuthorizeAttribute` rejects 2000 outside a channel).
    // Without the room stage it still runs after the join.
    if character.is_none() && options.character {
        character = Some(fetch_character(&mut gateway).context("fetching character")?);
    }
    let avatar_layers = match (&options.avatar_opa, &character) {
        (Some(path), Some(hero)) => fetch_avatar(path, hero).context("loading avatar")?.len(),
        _ => 0,
    };
    // Wallet reads ride the channel session like character info, so
    // they run after it and only when it was fetched.
    let wallet = match (options.wallet, &character) {
        (true, Some(_)) => Some(fetch_wallet(&mut gateway).context("fetching wallet")?),
        _ => None,
    };
    let report = ConnectReport {
        auth_code,
        character,
        wallet,
        cash_sync,
        music_list,
        avatar_layers,
        channels,
        channel_login,
        join,
        rooms,
        song,
    };
    Ok((report, gateway))
}

/// Connect, authorize, list channels, and optionally log into one.
///
/// Drops the transport on return; windowed play keeps it via
/// [`connect_and_login_with_transport`].
///
/// # Errors
///
/// Whatever the gateway login flow reports.
pub fn connect_and_login(options: &ConnectOptions) -> Result<ConnectReport> {
    connect_and_login_with_transport(options).map(|(report, _)| report)
}

/// Ask for the room's user list (2010) and drain its 2011 answer,
/// skipping channel broadcasts the way the wallet reads do.
fn request_user_list(gateway: &mut GatewayConnection, skipped: &mut Vec<u16>) -> Result<()> {
    gateway
        .send_frame(Request::GetUserList.id(), &[])
        .map_err(net_context)?;
    await_lenient(gateway, Response::GetUserList as u16, skipped).map_err(net_context)?;
    Ok(())
}

/// Report the client's installed catalog ids under `SendMusicList`
/// 2024. There is no response: the gateway stores the ids on the
/// session actor and publishes them to the other room members.
fn report_installed_music(gateway: &mut GatewayConnection, ids: &[u16]) -> Result<()> {
    let report = SendMusicList {
        music_ids: ids.to_vec(),
    };
    gateway
        .send_frame(Request::SendMusicList.id(), &report.encode_body())
        .map_err(net_context)
}

fn join_room(
    gateway: &mut GatewayConnection,
    number: i32,
    password: &str,
) -> Result<JoinRoomResponse> {
    let request = JoinRoom {
        number,
        music_state: 0,
        password: password.to_owned(),
    };
    let frame = gateway.exchange(
        Request::JoinWaiting.id(),
        &request.encode_body(),
        JoinRoomResponse::COMMAND,
    )?;
    let response = JoinRoomResponse::decode_frame(&frame)?;
    match o2jam_net::JoinResult::from_code(response.result_code) {
        Some(o2jam_net::JoinResult::Success) => Ok(response),
        _ => bail!("join rejected: {}", name_result(response.result_code)),
    }
}

fn fetch_rooms(gateway: &mut GatewayConnection) -> Result<Vec<RoomListEntry>> {
    let frame = gateway.exchange(Request::GetChannelInfo.id(), &[], RoomList::COMMAND)?;
    Ok(RoomList::decode_frame(&frame)?.rooms)
}

/// Room-stage variant: the 2026 channel broadcast can race the 2003
/// answer after the catalog and identity reads, so skip it instead of
/// failing the boot (`connect_and_login_staged`).
fn fetch_rooms_lenient(
    gateway: &mut GatewayConnection,
    skipped: &mut Vec<u16>,
) -> Result<Vec<RoomListEntry>> {
    gateway
        .send_frame(Request::GetChannelInfo.id(), &[])
        .map_err(net_context)?;
    let frame = await_lenient(gateway, RoomList::COMMAND, skipped).map_err(net_context)?;
    Ok(RoomList::decode_frame(&frame)?.rooms)
}

/// Our socket address as IPv4 (login endpoints are IPv4-only).
fn local_ipv4(gateway: &GatewayConnection) -> Result<std::net::SocketAddrV4> {
    match gateway.local_address()? {
        SocketAddr::V4(endpoint) => Ok(endpoint),
        SocketAddr::V6(_) => bail!("gateway resolved IPv6; login endpoints are IPv4-only"),
    }
}

/// Rig-only override for the client id in the 1000 frame (#726).
///
/// The 7.55 exe sends a fixed client id; Memoryer does not use it to
/// deduplicate sessions (it matches the token). Rig boots may still
/// want one distinct logged identity per uid, so `play-local.sh`
/// exports this variable only in its multi-client mode.
const RIG_CLIENT_ID_ENV: &str = "O2JAM_CLIENT_ID";

/// Choose the wire client id: explicit rig override, else the exe's
/// 7.55 literal. An empty override is the same as no override.
fn resolve_client_id(client_id_override: Option<&str>) -> String {
    client_id_override
        .filter(|client_id| !client_id.is_empty())
        .unwrap_or(o2jam_net::MEMORYER_CLIENT_ID)
        .to_owned()
}

/// Boot credentials the session can replay after a channel redial.
///
/// The exe's reconnect helper runs the same authorize exchange as boot
/// on the new socket (`FUN_0058c6c0` file `0x18c6c0`, REA
/// `ev_2afc26795383b68a3597d6de08663f95ea6245510c43a983aa6fdb3bb3098e28`).
/// Only the credential fields are kept here; the endpoint comes from the
/// staged mode press at dial time.
#[derive(Debug, Clone)]
pub struct SessionLogin {
    relay_key1: i32,
    relay_key2: i32,
    user_id: i32,
    token: String,
    gender: Gender,
    client_id: String,
}

impl SessionLogin {
    /// List-only credentials with the exe's client id and no relay keys.
    #[must_use]
    pub fn new(user_id: i32, token: impl Into<String>, gender: Gender) -> Self {
        Self {
            relay_key1: 0,
            relay_key2: 0,
            user_id,
            token: token.into(),
            gender,
            client_id: o2jam_net::MEMORYER_CLIENT_ID.to_owned(),
        }
    }

    /// Credentials from the boot options, including the rig client id.
    #[must_use]
    pub fn from_options(options: &ConnectOptions) -> Self {
        let mut login = Self::new(options.user_id, options.token.clone(), options.gender);
        login.relay_key1 = options.relay_key1;
        login.relay_key2 = options.relay_key2;
        login.client_id = resolve_client_id(std::env::var(RIG_CLIENT_ID_ENV).ok().as_deref());
        login
    }

    /// Authorize a (possibly new) gateway with these credentials.
    ///
    /// # Errors
    ///
    /// Whatever the 1000/1001 exchange reports, including rejection.
    pub fn authorize(&self, gateway: &mut GatewayConnection) -> Result<u32> {
        let local = local_ipv4(gateway)?;
        let request = authorize_request(self, local, self.client_id.clone());
        let frame = gateway.exchange(
            Request::Authorize.id(),
            &request.encode_body(),
            AuthResponse::COMMAND,
        )?;
        let response = AuthResponse::decode_frame(&frame)?;
        match AuthResult::from_code(response.result_code) {
            Some(AuthResult::Success) => Ok(response.result_code),
            _ => bail!("authorize rejected: {}", name_result(response.result_code)),
        }
    }
}

/// Build the 1000 request with the chosen client id. The caller chain
/// is `online` -> `setup_online` -> `connect_and_login` -> `authorize`;
/// keeping the choice here lets the wire encoder be tested without a
/// gateway or a process-global environment change.
fn authorize_request(
    login: &SessionLogin,
    local: SocketAddrV4,
    client_id: String,
) -> AuthorizeRequest {
    let mut request = AuthorizeRequest::new(
        login.relay_key1,
        login.relay_key2,
        local,
        local,
        login.user_id,
        login.token.clone(),
        login.gender,
    );
    request.client_id = client_id;
    request
}

#[cfg(test)]
fn authorize_request_with_client_id(
    options: &ConnectOptions,
    local: SocketAddrV4,
    client_id_override: Option<&str>,
) -> AuthorizeRequest {
    authorize_request(
        &SessionLogin::from_options(options),
        local,
        resolve_client_id(client_id_override),
    )
}

fn authorize(gateway: &mut GatewayConnection, options: &ConnectOptions) -> Result<u32> {
    SessionLogin::from_options(options).authorize(gateway)
}

/// Read a local avatar archive off disk.
///
/// File IO only: parsing and stacking live in [`stack_worn_figure`],
/// so the login flow never touches the filesystem except through this
/// one helper.
///
/// # Errors
///
/// The path is unreadable.
fn read_avatar_archive(opa_path: &str) -> Result<Vec<u8>> {
    std::fs::read(opa_path).with_context(|| format!("reading avatar archive {opa_path}"))
}

/// Stack the worn figure from an in-memory `avatar.opa` image: parse
/// its item table and layer every resolvable part. `Any` gender wears
/// the female parity (documented guess).
///
/// # Errors
///
/// The bytes are not an `.opa` archive, or its item table is missing
/// or corrupt.
pub fn stack_worn_figure(
    archive: &[u8],
    equipment: &[i32],
    male: bool,
) -> Result<o2jam_shell::AvatarFigure> {
    let table = avatar_item_table(archive)?;
    Ok(o2jam_shell::load_worn_figure(
        archive, &table, equipment, male,
    ))
}

/// Stack from a source decoded once by [`o2jam_shell::read_installed_avatar`].
/// A repeated identity landing pays no second item-table parse.
#[must_use]
pub fn stack_from_decoded_source(
    source: &o2jam_shell::AvatarSource,
    equipment: &[i32],
    male: bool,
) -> o2jam_shell::AvatarFigure {
    o2jam_shell::load_worn_figure(source.archive(), source.table(), equipment, male)
}

/// Read an `avatar.opa` image plus its parsed item table: the source
/// [`o2jam_shell::ScreenGame::set_avatar_source`] stacks per-seat
/// waiting figures through on every join.
///
/// # Errors
///
/// The path is unreadable, or the archive lacks a usable item table.
pub fn read_avatar_source(opa_path: &str) -> Result<(Vec<u8>, o2jam_file::AvatarItemTable)> {
    let archive = read_avatar_archive(opa_path)?;
    let table = avatar_item_table(&archive)?;
    Ok((archive, table))
}

/// Parse the item table out of an in-memory `avatar.opa` image.
///
/// # Errors
///
/// The bytes are not an `.opa` archive, or its item table is missing
/// or corrupt.
fn avatar_item_table(archive: &[u8]) -> Result<o2jam_file::AvatarItemTable> {
    o2jam_shell::decode_item_table(archive)
}
/// Stack the worn figure for fetched character info from an in-memory
/// archive image (equipment and `Male` parity come from the hero).
///
/// # Errors
///
/// The archive image is unstackable (see [`stack_worn_figure`]).
fn figure_for_character(archive: &[u8], hero: &CharacterInfo) -> Result<o2jam_shell::AvatarFigure> {
    stack_worn_figure(archive, &hero.equipment, hero.gender == Gender::Male)
}

fn fetch_avatar(opa_path: &str, hero: &CharacterInfo) -> Result<o2jam_shell::AvatarFigure> {
    let archive = read_avatar_archive(opa_path)?;
    figure_for_character(&archive, hero)
}

/// Parse `--equip` (`"1,5,9"`) into item ids; blank means none.
pub fn parse_equipment(list: &str) -> Result<Vec<i32>> {
    if list.trim().is_empty() {
        return Ok(Vec::new());
    }
    list.split(',')
        .map(|part| {
            part.trim()
                .parse::<i32>()
                .with_context(|| format!("bad item id '{part}'"))
        })
        .collect()
}

fn fetch_character(gateway: &mut GatewayConnection) -> Result<CharacterInfo> {
    let frame = gateway.exchange(Request::GetCharacterInfo.id(), &[], CharacterInfo::COMMAND)?;
    let info = CharacterInfo::decode_frame(&frame)?;
    if info.invalid {
        bail!("server flagged the account invalid");
    }
    Ok(info)
}

/// `SyncItemPurchase` 5001 answer id (prefix-only: no full message
/// type, since the entry list is sized from GLOBAL `0x77cce4`).
const SYNC_ITEM_PURCHASE_ANSWER: u16 = 5001;

fn fetch_cash_sync(
    gateway: &mut GatewayConnection,
    skipped: &mut Vec<u16>,
) -> Result<SyncCashPointResponse> {
    let frame = exchange_wallet(
        gateway,
        SyncCashPoint::COMMAND,
        SyncCashPointResponse::COMMAND,
        skipped,
    )?;
    Ok(SyncCashPointResponse::decode_frame(&frame)?)
}

fn fetch_purchase_prefix(
    gateway: &mut GatewayConnection,
    skipped: &mut Vec<u16>,
) -> Result<SyncItemPurchasePrefix> {
    use o2jam_net::shop::SyncItemPurchase;
    let frame = exchange_wallet(
        gateway,
        SyncItemPurchase::COMMAND,
        SYNC_ITEM_PURCHASE_ANSWER,
        skipped,
    )?;
    let (prefix, _rest) = SyncItemPurchasePrefix::decode_prefix(&frame.payload)?;
    Ok(prefix)
}

/// Send one wallet read and await its answer, skipping channel
/// broadcasts on the way (channel entry races 2026-style
/// dispatches past the login steps, so strict `exchange` would
/// fail the fetch on a live gateway; see [`await_lenient`]).
///
/// # Errors
///
/// Whatever sending or awaiting the answer reports.
fn exchange_wallet(
    gateway: &mut GatewayConnection,
    request_id: u16,
    response_id: u16,
    skipped: &mut Vec<u16>,
) -> Result<Frame, o2jam_net::Error> {
    gateway.send_frame(request_id, &[])?;
    await_lenient(gateway, response_id, skipped)
}

/// Read wallet balances: `SyncCashPoint` 5028/5029 plus the
/// `SyncItemPurchase` 5000/5001 prefix words.
///
/// # Errors
///
/// Whatever the two wallet exchanges report.
fn fetch_wallet(gateway: &mut GatewayConnection) -> Result<WalletReport> {
    let mut skipped = Vec::new();
    let cash = fetch_cash_sync(gateway, &mut skipped)?;
    let prefix = fetch_purchase_prefix(gateway, &mut skipped)?;
    Ok(WalletReport {
        gem: cash.gem,
        cash_point: cash.cash_point,
        point: prefix.point,
        o2_cash: prefix.o2_cash,
        skipped,
    })
}

fn fetch_channels(gateway: &mut GatewayConnection) -> Result<Vec<ChannelState>> {
    let frame = gateway.exchange(Request::GetChannelList.id(), &[], ChannelList::COMMAND)?;
    Ok(ChannelList::decode_frame(&frame)?.channels)
}

fn login_channel(
    gateway: &mut GatewayConnection,
    gateway_id: i16,
    channel_id: i16,
) -> Result<ChannelLoginResponse> {
    let request = ChannelLogin {
        gateway_id,
        channel_id,
    };
    let frame = gateway.exchange(
        Request::ChannelLogin.id(),
        &request.encode_body(),
        ChannelLoginResponse::COMMAND,
    )?;
    let response = ChannelLoginResponse::decode_frame(&frame)?;
    match o2jam_net::ChannelLoginResult::from_code(response.result_code) {
        Some(o2jam_net::ChannelLoginResult::Success) => Ok(response),
        _ => bail!(
            "channel login rejected: {}",
            name_result(response.result_code)
        ),
    }
}

#[cfg(test)]
mod connect_flow_tests {
    use std::io::{Read, Write};
    use std::net::{Ipv4Addr, SocketAddrV4, TcpStream};

    use o2jam_net::{
        frame::decode_frame, AuthResponse, ChannelList, ChannelLoginResponse, Frame, HEADER_LEN,
    };

    use super::*;

    /// RGB555 word of the other parity's blue fixture body.
    const BLUE_PIXEL: u16 = 0x001F;

    /// Read one whole frame off the fake server's socket.
    fn read_frame(stream: &mut TcpStream) -> Frame {
        let mut header = [0u8; 4];
        stream.read_exact(&mut header).unwrap();
        let body_len = u16::from_le_bytes([header[0], header[1]]) as usize;
        let mut rest = vec![0u8; body_len - HEADER_LEN];
        stream.read_exact(&mut rest).unwrap();
        let mut bytes = header.to_vec();
        bytes.extend_from_slice(&rest);
        decode_frame(&bytes).unwrap()
    }

    fn test_options(
        port: u16,
        channel: Option<(i16, i16)>,
        character: bool,
        avatar_opa: Option<String>,
    ) -> ConnectOptions {
        ConnectOptions {
            host: "127.0.0.1".to_owned(),
            port,
            user_id: 7,
            token: "tester".to_owned(),
            gender: Gender::Any,
            relay_key1: 0,
            relay_key2: 0,
            channel,
            character,
            wallet: false,
            avatar_opa,
            join_room: None,
            room_password: String::new(),
            song: None,
        }
    }

    /// seam: CLI equipment list parser contract.
    #[test]
    fn parses_equipment_lists() {
        assert_eq!(parse_equipment("").unwrap(), Vec::<i32>::new());
        assert_eq!(parse_equipment("1,5,9").unwrap(), vec![1, 5, 9]);
        assert_eq!(parse_equipment(" 2 , 3 ").unwrap(), vec![2, 3]);
        assert!(parse_equipment("1,nope").is_err());
    }

    /// Live chain: main.rs::play -> connect::read_avatar_source -> stack_worn_figure -> load_worn_figure -> pick_wear_sprites; exe selector FUN_0052e730/restage 0x52b480 (ev_4cb54862c9832462e3b275c1327b30b82afa4bce762b26565554fa0d3bb5f002, ADR-0016).
    #[test]
    fn builds_worn_figure_from_archive() {
        let archive = opa_blob(&[
            ("Itemdata_Korea.dat", &item_table_blob()),
            ("AA.ojs", &red_sprite()),
            ("BB.ojs", &blue_sprite()),
        ]);
        let dir = std::env::temp_dir();
        let path = dir.join("recomp2jam-test-build-avatar.opa");
        std::fs::write(&path, &archive).unwrap();
        let (source, table) = read_avatar_source(&path.to_string_lossy()).unwrap();
        let figure = stack_worn_figure(&source, &[1], false).unwrap();
        std::fs::remove_file(&path).ok();
        assert_eq!(figure.len(), 1);
        assert_eq!(
            figure.layer(0).unwrap().image.words[0],
            BLUE_PIXEL,
            "the female wearer reads the female pose slot"
        );
        assert_eq!(table.rows.len(), 1);
        assert!(read_avatar_source("nonexistent.opa").is_err());
    }

    /// seam: CLI gender word parser contract.
    #[test]
    fn parses_gender_words() {
        assert_eq!(parse_gender("male").unwrap(), Gender::Male);
        assert_eq!(parse_gender("F").unwrap(), Gender::Female);
        assert_eq!(parse_gender("any").unwrap(), Gender::Any);
        assert!(parse_gender("bogus").is_err());
    }

    /// Live chain: main.rs::connect -> connect_and_login -> 1000/1002/1004/2002/2003 exchange; tier-2 scripted gateway seam.
    #[test]
    fn logs_into_fake_gateway_end_to_end() {
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            let authed = AuthResponse {
                result_code: 0,
                tail: vec![],
            };
            stream.write_all(&authed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            let listed = ChannelList { channels: vec![] };
            stream.write_all(&listed.encode()).unwrap();
            let login = read_frame(&mut stream);
            assert_eq!(login.id, Request::ChannelLogin.id());
            let entered = ChannelLoginResponse {
                result_code: 0,
                restricted: Some(false),
            };
            stream.write_all(&entered.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            let rooms = RoomList { rooms: vec![] };
            stream.write_all(&rooms.encode()).unwrap();
        });
        let report = connect_and_login(&test_options(port, Some((1, 2)), false, None)).unwrap();
        server.join().unwrap();
        assert_eq!(report.auth_code, 0);
        assert!(report.channels.is_empty());
        assert_eq!(
            report.channel_login,
            Some(ChannelLoginResponse {
                result_code: 0,
                restricted: Some(false),
            })
        );
    }

    /// Live caller chain: `run_online` ->
    /// `connect_and_login_with_room_stage` -> staged boot exchanges.
    /// The script mirrors the #339/#850 exe tap: 4030, 2000, 2002,
    /// 5028/5029, 2010, 2024 before any room join; the report carries
    /// the install's ids and the wallet words.
    /// OPEN DEVIATION: #339/#850 room-stage order 4030/2000/2002/5028/2010/2024 is capture-pinned; send sites partial/OPEN in docs/send-moments; next evidence step: pin send sites (#916).
    #[test]
    fn room_stage_gateway_sends_exe_wire_sequence() {
        let installed_ids = [0xf361, 0xf2f5];
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            stream
                .write_all(
                    &AuthResponse {
                        result_code: 0,
                        tail: vec![],
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            stream
                .write_all(&ChannelList { channels: vec![] }.encode())
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::ChannelLogin.id());
            stream
                .write_all(
                    &ChannelLoginResponse {
                        result_code: 0,
                        restricted: Some(false),
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(
                read_frame(&mut stream).id,
                Request::GetMusicList.id(),
                "4030 must be asked in the room stage"
            );
            stream
                .write_all(
                    &MusicListAnswer {
                        entries: vec![],
                        free_music: false,
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(
                read_frame(&mut stream).id,
                Request::GetCharacterInfo.id(),
                "2000 must precede 2002"
            );
            stream
                .write_all(&CharacterInfo::default().encode())
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            stream
                .write_all(&RoomList { rooms: vec![] }.encode())
                .unwrap();
            // #850: the exe reads the wallet after 2003, before 2010.
            assert_eq!(read_frame(&mut stream).id, SyncCashPoint::COMMAND);
            stream
                .write_all(
                    &SyncCashPointResponse {
                        gem: 5,
                        cash_point: 6,
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetUserList.id());
            stream
                .write_all(&o2jam_net::testing::encode(
                    Response::GetUserList as u16,
                    &[],
                ))
                .unwrap();
            let report = read_frame(&mut stream);
            assert_eq!(report.id, Request::SendMusicList.id());
            assert_eq!(
                SendMusicList::decode_body(&report.payload)
                    .unwrap()
                    .music_ids,
                installed_ids,
                "2024 must carry the client's installed catalog ids"
            );
        });
        let options = test_options(port, Some((1, 2)), true, None);
        let (report, _gateway) =
            connect_and_login_with_room_stage(&options, &installed_ids).unwrap();
        server.join().unwrap();
        assert_eq!(
            report.cash_sync,
            Some(SyncCashPointResponse {
                gem: 5,
                cash_point: 6
            })
        );
        // Live caller chain: `run_online` -> `connect_and_login_with_room_stage`
        // -> 4030/4031 -> report -> `stage_music_shop_board` -> right
        // panel rows. The boot already reads this answer and must not
        // drop it before the shop paints (#878).
        assert!(
            report.music_list.is_some(),
            "the 4031 room-stage answer reaches the boot report"
        );
    }

    /// Ticket #850: the exe's channel-entry ladder reads the wallet
    /// between the room list (2003) and the user list (2010/2011).
    /// Live caller chain: `main.rs::run_online` ->
    /// `connect::connect_and_login_with_room_stage` ->
    /// `connect_and_login_staged` -> staged 5028/5029 exchange.
    /// OPEN DEVIATION: #850 wallet-before-user-list order is capture-pinned; send sites open; next evidence step: static send-site pin (#916).
    #[test]
    fn channel_entry_sends_the_wallet_read_before_the_user_list() {
        use o2jam_net::frame::encode_frame;

        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            stream
                .write_all(
                    &AuthResponse {
                        result_code: 0,
                        tail: vec![],
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            stream
                .write_all(&ChannelList { channels: vec![] }.encode())
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::ChannelLogin.id());
            stream
                .write_all(
                    &ChannelLoginResponse {
                        result_code: 0,
                        restricted: Some(false),
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetMusicList.id());
            stream
                .write_all(
                    &MusicListAnswer {
                        entries: vec![],
                        free_music: false,
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetCharacterInfo.id());
            stream
                .write_all(&CharacterInfo::default().encode())
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            stream
                .write_all(&RoomList { rooms: vec![] }.encode())
                .unwrap();

            let cash = read_frame(&mut stream);
            assert_eq!(cash.id, SyncCashPoint::COMMAND, "5028 must precede 2010");
            assert!(cash.payload.is_empty(), "5028 carries an empty body");
            stream
                .write_all(&encode_frame(
                    SyncCashPointResponse::COMMAND,
                    &[0x72, 0x02, 0, 0, 0, 0, 0, 0],
                ))
                .unwrap();

            assert_eq!(read_frame(&mut stream).id, Request::GetUserList.id());
            stream
                .write_all(&encode_frame(Response::GetUserList as u16, &[]))
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::SendMusicList.id());
        });
        let options = test_options(port, Some((1, 2)), true, None);
        let (report, _gateway) = connect_and_login_with_room_stage(&options, &[1, 2]).unwrap();
        server.join().unwrap();
        assert_eq!(
            report.cash_sync,
            Some(SyncCashPointResponse {
                gem: 626,
                cash_point: 0
            }),
            "the 5029 words reach the boot report"
        );
    }

    /// Live chain: main.rs::connect -> connect_and_login -> 2000/2001 exchange; tier-2 scripted gateway seam.
    #[test]
    fn fetches_character_after_channel_login() {
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            let authed = AuthResponse {
                result_code: 0,
                tail: vec![],
            };
            stream.write_all(&authed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            let listed = ChannelList { channels: vec![] };
            stream.write_all(&listed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::ChannelLogin.id());
            let entered = ChannelLoginResponse {
                result_code: 0,
                restricted: Some(false),
            };
            stream.write_all(&entered.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            let rooms = RoomList { rooms: vec![] };
            stream.write_all(&rooms.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetCharacterInfo.id());
            let hero = CharacterInfo {
                nickname: "tester".to_owned(),
                gender: Gender::Male,
                level: 3,
                ..Default::default()
            };
            stream.write_all(&hero.encode()).unwrap();
        });
        let report = connect_and_login(&test_options(port, Some((1, 2)), true, None)).unwrap();
        server.join().unwrap();
        let hero = report.character.unwrap();
        assert_eq!(hero.nickname, "tester");
        assert_eq!(hero.level, 3);
        assert!(report.channel_login.is_some());
    }

    /// Minimal sprite-55 body: 1x1 red pixel, colorkey black.
    fn red_sprite() -> Vec<u8> {
        let mut blob = Vec::new();
        blob.extend_from_slice(&1u16.to_le_bytes());
        blob.extend_from_slice(&o2jam_file::SPRITE55_MAGIC.to_le_bytes());
        blob.extend_from_slice(&1u16.to_le_bytes());
        blob.extend_from_slice(&0u16.to_le_bytes());
        for field in [0u16, 0u16, 1u16, 1u16] {
            blob.extend_from_slice(&field.to_le_bytes());
        }
        blob.extend_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(&2u32.to_le_bytes());
        blob.extend_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(&[0x00, 0x7C]);
        blob
    }

    /// Minimal sprite-55 body: 1x1 blue pixel, colorkey black.
    fn blue_sprite() -> Vec<u8> {
        let mut blob = red_sprite();
        let last = blob.len() - 2;
        blob[last..].copy_from_slice(&BLUE_PIXEL.to_le_bytes());
        blob
    }

    /// Minimal `.opa`: header + bodies + trailing entry table.
    fn opa_blob(bodies: &[(&str, &[u8])]) -> Vec<u8> {
        let mut blob = vec![0u8; 16];
        blob[..4].copy_from_slice(&1u32.to_le_bytes());
        blob[4..8].copy_from_slice(&(bodies.len() as u32).to_le_bytes());
        let mut off = 16u32;
        let mut table = Vec::new();
        for (name, body) in bodies {
            let mut entry = vec![0u8; 152];
            entry[..4].copy_from_slice(&1u32.to_le_bytes());
            entry[4..4 + name.len()].copy_from_slice(name.as_bytes());
            entry[132..136].copy_from_slice(&off.to_le_bytes());
            entry[136..140].copy_from_slice(&(body.len() as u32).to_le_bytes());
            entry[140..144].copy_from_slice(&(body.len() as u32).to_le_bytes());
            table.push(entry);
            off += body.len() as u32;
        }
        let mut out = blob;
        for (_, body) in bodies {
            out.extend_from_slice(body);
        }
        for entry in table {
            out.extend_from_slice(&entry);
        }
        out
    }

    /// Minimal item table: one row (id 1) wearing `AA.oji`.
    fn item_table_blob() -> Vec<u8> {
        let mut row = Vec::new();
        row.extend_from_slice(&1u32.to_le_bytes());
        row.extend_from_slice(&0x106u32.to_le_bytes());
        row.extend_from_slice(&[0u8; 22]);
        row.extend_from_slice(b"\x04\0\0\0hair\x03\0\0\0dsc");
        let mut names: Vec<(u8, &str)> = vec![(1, ""); 42];
        names[0] = (1, "i.oji");
        names[1] = (1, "i.oji");
        names[2] = (1, "AA.oji");
        names[3] = (1, "BB.oji");
        for (flag, name) in names {
            row.push(flag);
            row.extend_from_slice(&(name.len() as u32).to_le_bytes());
            row.extend_from_slice(name.as_bytes());
        }
        let mut blob = Vec::new();
        blob.extend_from_slice(&2u32.to_le_bytes());
        blob.extend_from_slice(&[0u8; 80]);
        blob.extend_from_slice(&row);
        blob
    }

    /// Live chain: main.rs::play -> connect::read_avatar_source -> stack_worn_figure; exe FUN_0052e730/0x52b480 (ev_4cb54862c9832462e3b275c1327b30b82afa4bce762b26565554fa0d3bb5f002).
    #[test]
    fn stacks_worn_avatar_from_local_archive() {
        let archive = opa_blob(&[
            ("Itemdata_Korea.dat", &item_table_blob()),
            ("AA.ojs", &red_sprite()),
            ("BB.ojs", &blue_sprite()),
        ]);
        let dir = std::env::temp_dir();
        let path = dir.join("recomp2jam-test-avatar.opa");
        std::fs::write(&path, &archive).unwrap();
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            let authed = AuthResponse {
                result_code: 0,
                tail: vec![],
            };
            stream.write_all(&authed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            let listed = ChannelList { channels: vec![] };
            stream.write_all(&listed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::ChannelLogin.id());
            let entered = ChannelLoginResponse {
                result_code: 0,
                restricted: Some(false),
            };
            stream.write_all(&entered.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            let rooms = RoomList { rooms: vec![] };
            stream.write_all(&rooms.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetCharacterInfo.id());
            let mut hero = CharacterInfo {
                nickname: "tester".to_owned(),
                ..Default::default()
            };
            hero.equipment[0] = 1;
            stream.write_all(&hero.encode()).unwrap();
        });
        let options = test_options(
            port,
            Some((1, 2)),
            true,
            Some(path.to_string_lossy().into_owned()),
        );
        let report = connect_and_login(&options).unwrap();
        server.join().unwrap();
        std::fs::remove_file(&path).ok();
        assert_eq!(report.avatar_layers, 1);
    }

    /// Live chain: main.rs::connect -> connect_and_login -> 3002/3003 exchange; exe 3003 handler FUN_0055cad0 (ev_f5b49547a98d90ab108c8eb931a9c19f0388ae9d201421450c4031425d4551f0); seam.
    #[test]
    fn joins_room_after_channel_login() {
        use o2jam_net::{JoinRoomResponse, JoinedRoom};
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            let authed = AuthResponse {
                result_code: 0,
                tail: vec![],
            };
            stream.write_all(&authed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            let listed = ChannelList { channels: vec![] };
            stream.write_all(&listed.encode()).unwrap();
            let join = read_frame(&mut stream);
            assert_eq!(join.id, Request::ChannelLogin.id());
            let entered = ChannelLoginResponse {
                result_code: 0,
                restricted: Some(false),
            };
            stream.write_all(&entered.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            let rooms = RoomList { rooms: vec![] };
            stream.write_all(&rooms.encode()).unwrap();
            let asked = read_frame(&mut stream);
            assert_eq!(asked.id, Request::JoinWaiting.id());
            let mut slots = Vec::new();
            for index in 0..7u8 {
                slots.push(o2jam_net::RoomSlot {
                    index,
                    state_code: 0,
                    member: None,
                });
            }
            let answered = JoinRoomResponse {
                result_code: 0,
                room: Some(JoinedRoom {
                    member_id: 0,
                    team: 0,
                    title: "Lobby".to_owned(),
                    music_id: 0,
                    arena: 0,
                    key_mode: 2,
                    game_mode: 0,
                    difficulty: 0,
                    speed: 1,
                    has_super_manager: false,
                    user_count: 1,
                    slots,
                    skills: vec![],
                    premium: false,
                    champion: None,
                    champion_streak: None,
                }),
            };
            stream.write_all(&answered.encode()).unwrap();
        });
        let mut options = test_options(port, Some((1, 2)), false, None);
        options.join_room = Some(3);
        let report = connect_and_login(&options).unwrap();
        server.join().unwrap();
        let room = report.join.unwrap().room.unwrap();
        assert_eq!(room.title, "Lobby");
        assert_eq!(room.user_count, 1);
    }

    /// Live chain: main.rs::connect -> connect_and_login -> 1001 result -1 rejected; seam auth contract.
    #[test]
    fn refuses_failed_authorize() {
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            let rejected = AuthResponse {
                result_code: 0xFFFF_FFFF,
                tail: vec![],
            };
            stream.write_all(&rejected.encode()).unwrap();
        });
        let outcome = connect_and_login(&test_options(port, None, false, None));
        server.join().unwrap();
        // Debug format carries the whole anyhow chain (`to_string`
        // shows only the outer context).
        let message = format!("{:?}", outcome.unwrap_err());
        assert!(message.contains("authorize rejected"), "{message}");
        assert!(message.contains("InvalidLogin"), "{message}");
    }

    /// Caller chain: scripts/play-local.sh exports `O2JAM_CLIENT_ID`,
    /// `recomp2jam online` -> `setup_online` -> `connect_and_login` ->
    /// `authorize` -> `authorize_request_with_client_id` ->
    /// `AuthorizeRequest::encode_body` sends the 1000 frame. These guards
    /// pin the pure resolver and wire encoder seam: `std::env::set_var` is
    /// process-global (unsafe in edition 2024) and would race other tests,
    /// while the two-socket live probe pins the environment read itself.
    fn loopback() -> SocketAddrV4 {
        SocketAddrV4::new(Ipv4Addr::LOCALHOST, 15010)
    }

    /// Live chain: main.rs::connect -> authorize_request_with_client_id; exe literal at 0x6472c8 (ev_7ae5d2e04c9cf10344c7b778ea744ab52ebac264d7c75a5271411e90ade5632a); seam resolver.
    #[test]
    fn owner_authorize_frame_keeps_the_exe_client_id() {
        let options = test_options(15010, None, false, None);
        let request = authorize_request_with_client_id(&options, loopback(), None);
        let decoded = AuthorizeRequest::decode_body(&request.encode_body()).unwrap();
        assert_eq!(decoded.client_id, o2jam_net::MEMORYER_CLIENT_ID);
    }

    /// seam: authorize client-id override resolver contract.
    #[test]
    fn two_rig_uids_send_distinct_client_ids_in_authorize_frames() {
        let first = authorize_request_with_client_id(
            &test_options(15010, None, false, None),
            loopback(),
            Some("726PNA-B1YW-28ZG9M-I5SC-Q0OPM6-UID1"),
        );
        let second = authorize_request_with_client_id(
            &test_options(15010, None, false, None),
            loopback(),
            Some("726PNA-B1YW-28ZG9M-I5SC-Q0OPM6-UID2"),
        );
        let first_id = AuthorizeRequest::decode_body(&first.encode_body())
            .unwrap()
            .client_id;
        let second_id = AuthorizeRequest::decode_body(&second.encode_body())
            .unwrap()
            .client_id;
        assert_ne!(first_id, second_id);
    }

    /// seam: authorize client-id fallback to exe literal 0x6472c8 (ev_7ae5d2e04c9cf10344c7b778ea744ab52ebac264d7c75a5271411e90ade5632a).
    #[test]
    fn empty_client_id_override_keeps_the_exe_literal() {
        let request = authorize_request_with_client_id(
            &test_options(15010, None, false, None),
            loopback(),
            Some(""),
        );
        let decoded = AuthorizeRequest::decode_body(&request.encode_body()).unwrap();
        assert_eq!(decoded.client_id, o2jam_net::MEMORYER_CLIENT_ID);
    }
}
/// Avatar IO split: [`read_avatar_archive`] owns the filesystem,
/// [`stack_worn_figure`] and [`figure_for_character`] own the bytes.
#[cfg(test)]
mod avatar_io_tests {
    use super::*;

    /// RGB555 words of the two fixture bodies: red for the male
    /// parity slot, blue for the other parity slot.
    const RED_PIXEL: u16 = 0x7C00;
    const BLUE_PIXEL: u16 = 0x001F;

    /// Minimal sprite-55 body: 1x1 red pixel, colorkey black.
    fn red_sprite() -> Vec<u8> {
        let mut blob = Vec::new();
        blob.extend_from_slice(&1u16.to_le_bytes());
        blob.extend_from_slice(&o2jam_file::SPRITE55_MAGIC.to_le_bytes());
        blob.extend_from_slice(&1u16.to_le_bytes());
        blob.extend_from_slice(&0u16.to_le_bytes());
        for field in [0u16, 0u16, 1u16, 1u16] {
            blob.extend_from_slice(&field.to_le_bytes());
        }
        blob.extend_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(&2u32.to_le_bytes());
        blob.extend_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(&[0x00, 0x7C]);
        blob
    }

    /// Minimal `.opa`: header + bodies + trailing entry table.
    fn opa_blob(bodies: &[(&str, &[u8])]) -> Vec<u8> {
        let mut blob = vec![0u8; 16];
        blob[..4].copy_from_slice(&1u32.to_le_bytes());
        blob[4..8].copy_from_slice(&(bodies.len() as u32).to_le_bytes());
        let mut off = 16u32;
        let mut table = Vec::new();
        for (name, body) in bodies {
            let mut entry = vec![0u8; 152];
            entry[..4].copy_from_slice(&1u32.to_le_bytes());
            entry[4..4 + name.len()].copy_from_slice(name.as_bytes());
            entry[132..136].copy_from_slice(&off.to_le_bytes());
            entry[136..140].copy_from_slice(&(body.len() as u32).to_le_bytes());
            entry[140..144].copy_from_slice(&(body.len() as u32).to_le_bytes());
            table.push(entry);
            off += body.len() as u32;
        }
        let mut out = blob;
        for (_, body) in bodies {
            out.extend_from_slice(body);
        }
        for entry in table {
            out.extend_from_slice(&entry);
        }
        out
    }

    /// Minimal item table: one row (id 1) wearing `AA.oji`.
    fn item_table_blob() -> Vec<u8> {
        let mut row = Vec::new();
        row.extend_from_slice(&1u32.to_le_bytes());
        row.extend_from_slice(&0x106u32.to_le_bytes());
        row.extend_from_slice(&[0u8; 22]);
        row.extend_from_slice(b"\x04\0\0\0hair\x03\0\0\0dsc");
        let mut names: Vec<(u8, &str)> = vec![(1, ""); 42];
        names[0] = (1, "i.oji");
        names[1] = (1, "i.oji");
        names[2] = (1, "AA.oji");
        names[3] = (1, "BB.oji");
        for (flag, name) in names {
            row.push(flag);
            row.extend_from_slice(&(name.len() as u32).to_le_bytes());
            row.extend_from_slice(name.as_bytes());
        }
        let mut blob = Vec::new();
        blob.extend_from_slice(&2u32.to_le_bytes());
        blob.extend_from_slice(&[0u8; 80]);
        blob.extend_from_slice(&row);
        blob
    }

    /// Minimal sprite-55 body: 1x1 blue pixel, colorkey black.
    fn blue_sprite() -> Vec<u8> {
        let mut blob = red_sprite();
        let last = blob.len() - 2;
        blob[last..].copy_from_slice(&BLUE_PIXEL.to_le_bytes());
        blob
    }

    fn worn_archive() -> Vec<u8> {
        opa_blob(&[
            ("Itemdata_Korea.dat", &item_table_blob()),
            ("AA.ojs", &red_sprite()),
            ("BB.ojs", &blue_sprite()),
        ])
    }

    /// Live chain: main.rs::play -> connect::stack_worn_figure -> load_worn_figure; exe selector FUN_0052e730/0x52b480 (ev_4cb54862c9832462e3b275c1327b30b82afa4bce762b26565554fa0d3bb5f002).
    #[test]
    fn stacks_figure_from_memory_without_disk() {
        let archive = worn_archive();
        let figure = stack_worn_figure(&archive, &[1], false).unwrap();
        assert_eq!(figure.len(), 1);
        assert_eq!(
            figure.layer(0).unwrap().image.words[0],
            BLUE_PIXEL,
            "the female wearer reads the female pose slot"
        );
    }

    /// seam: archive parser rejects bare buffers; unknown id yields empty figure.
    #[test]
    fn stacking_rejects_bare_buffers() {
        assert!(stack_worn_figure(&[], &[1], false).is_err());
        assert!(stack_worn_figure(&[0u8; 32], &[1], false).is_err());
        let unknown = stack_worn_figure(&worn_archive(), &[999], false).unwrap();
        assert_eq!(unknown.len(), 0);
    }

    /// seam: archive fixture parser error contract (missing item table); next evidence step: exe item-table loader error path (#916).
    #[test]
    fn missing_item_table_stays_an_error() {
        let archive = opa_blob(&[("AA.ojs", &red_sprite())]);
        assert!(stack_worn_figure(&archive, &[1], false).is_err());
    }

    /// seam: archive disk reader round-trip contract.
    #[test]
    fn archive_reader_round_trips_disk_bytes() {
        let archive = worn_archive();
        let path = std::env::temp_dir().join("recomp2jam-test-avatar-roundtrip.opa");
        std::fs::write(&path, &archive).unwrap();
        let back = read_avatar_archive(&path.to_string_lossy()).unwrap();
        std::fs::remove_file(&path).ok();
        assert_eq!(back, archive);
        assert!(read_avatar_archive("nonexistent-avatar.opa").is_err());
    }

    /// Live chain: main.rs::play -> connect::figure_for_character; exe selector FUN_0052e730/0x52b480 (ev_4cb54862c9832462e3b275c1327b30b82afa4bce762b26565554fa0d3bb5f002).
    #[test]
    fn character_equipment_selects_worn_layers() {
        let archive = worn_archive();
        let mut equipped = CharacterInfo {
            nickname: "tester".to_owned(),
            ..Default::default()
        };
        equipped.equipment[0] = 1;
        let figure = figure_for_character(&archive, &equipped).unwrap();
        assert_eq!(figure.len(), 1);
        assert_eq!(
            figure.layer(0).unwrap().image.words[0],
            BLUE_PIXEL,
            "the other wearer reads the female pose slot"
        );
        let bare = CharacterInfo {
            nickname: "tester".to_owned(),
            ..Default::default()
        };
        let nothing = figure_for_character(&archive, &bare).unwrap();
        assert_eq!(nothing.len(), 0);
    }

    /// Live chain: main.rs::run_play -> setup_online -> connect::figure_for_character; exe parity selector FUN_0052e730 (ev_4cb54862c9832462e3b275c1327b30b82afa4bce762b26565554fa0d3bb5f002, ADR-0016).
    #[test]
    fn male_and_other_heroes_both_stack() {
        // Live chain: main.rs::run_play -> setup_online ->
        // connect::figure_for_character -> stack_worn_figure ->
        // o2jam_shell::load_worn_figure -> pick_wear_sprites.
        // The fixture gives each wearer parity its own pose sprite;
        // neither hero may borrow the other parity's body (ADR-0016).
        let archive = worn_archive();
        let mut male = CharacterInfo {
            nickname: "tester".to_owned(),
            gender: Gender::Male,
            ..Default::default()
        };
        male.equipment[0] = 1;
        let mut other = male.clone();
        other.gender = Gender::Any;
        let male_figure = figure_for_character(&archive, &male).unwrap();
        let other_figure = figure_for_character(&archive, &other).unwrap();
        assert_eq!(male_figure.len(), other_figure.len());
        assert_eq!(
            male_figure.layer(0).unwrap().image.words[0],
            RED_PIXEL,
            "the male wearer reads the male pose slot"
        );
        assert_eq!(
            other_figure.layer(0).unwrap().image.words[0],
            BLUE_PIXEL,
            "the other wearer reads its own pose slot"
        );
    }
}
/// Host song flow over real gateway frames (plan Phases 3–4).
///
/// Fake-gateway proofs for [`run_song_flow`]: the fake server asserts
/// every request id and body, then answers the list step and the
/// peer-bar echo. One env-gated live test replays the same flow
/// against a local Memoryer gateway.
#[cfg(test)]
mod song_flow_tests {
    use std::io::{Read, Write};
    use std::net::TcpStream;

    use o2jam_net::{
        frame::{decode_frame, encode_frame},
        play::{MusicListAnswer, RoomArenaEcho},
        ConfirmMusicLoaded, Frame, GameStatsUpdate, GatewayConnection, MusicState, Request,
        SetRoomArena, SetRoomMusic, StatKind, SubmitScore, UpdateGameStats, UpdateMusicState,
        WireMessage, HEADER_LEN,
    };

    use super::{run_song_flow, SongFlowOptions};

    /// Read one whole frame off the fake server's socket.
    fn read_frame(stream: &mut TcpStream) -> Frame {
        let mut header = [0u8; 4];
        stream.read_exact(&mut header).unwrap();
        let body_len = u16::from_le_bytes([header[0], header[1]]) as usize;
        let mut rest = vec![0u8; body_len - HEADER_LEN];
        stream.read_exact(&mut rest).unwrap();
        let mut bytes = header.to_vec();
        bytes.extend_from_slice(&rest);
        decode_frame(&bytes).unwrap()
    }

    fn flow_options() -> SongFlowOptions {
        let mut options = SongFlowOptions::new(757, MusicState::Ready);
        options.peer_bar_timeout = std::time::Duration::from_millis(200);
        options
    }

    fn list_answer() -> MusicListAnswer {
        use o2jam_net::play::MusicListEntry;
        MusicListAnswer {
            entries: vec![MusicListEntry {
                id: 757,
                notes_ex: 100,
                notes_nx: 200,
                notes_hx: 300,
            }],
            free_music: true,
        }
    }

    /// seam: CLI StatKind parser contract.
    #[test]
    fn parses_stat_kind_words() {
        use super::parse_stat_kind;
        assert_eq!(parse_stat_kind("life").unwrap(), StatKind::Life);
        assert_eq!(parse_stat_kind("Jam").unwrap(), StatKind::Jam);
        assert_eq!(parse_stat_kind("1").unwrap(), StatKind::Jam);
        assert!(parse_stat_kind("bogus").is_err());
    }

    /// Live chain: main.rs::connect --music-id -> run_song_flow; tier-2 scripted gateway; exe handlers 4003/4015/4018/4017 fresh (ev_0e7c3e206a85ae4e2d17102fa8c887dcf9e563ad1294819627cecc89bd85a881; ev_f5b49547a98d90ab108c8eb931a9c19f0388ae9d201421450c4031425d4551f0).
    #[test]
    fn host_song_flow_reaches_exit_over_fake_gateway() {
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            let select = read_frame(&mut stream);
            assert_eq!(select.id, Request::SetRoomMusic.id());
            assert_eq!(
                SetRoomMusic::decode_body(&select.payload).unwrap(),
                SetRoomMusic {
                    music_id: 757,
                    difficulty: 2,
                    speed: 1,
                }
            );
            // A room broadcast lands before the arena echo (as live:
            // the gateway emits `RoomParamsChanged` on select).
            stream.write_all(&encode_frame(4001, &[])).unwrap();
            let stage = read_frame(&mut stream);
            assert_eq!(stage.id, Request::SetRoomArena.id());
            assert_eq!(
                SetRoomArena::decode_body(&stage.payload).unwrap(),
                SetRoomArena::new(0)
            );
            let echoed = RoomArenaEcho::new(0);
            stream.write_all(&echoed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetMusicList.id());
            stream.write_all(&list_answer().encode()).unwrap();
            let music_state = read_frame(&mut stream);
            assert_eq!(music_state.id, Request::UpdateMusicState.id());
            assert_eq!(
                UpdateMusicState::decode_body(&music_state.payload).unwrap(),
                UpdateMusicState {
                    state: MusicState::Ready,
                }
            );
            assert_eq!(read_frame(&mut stream).id, Request::StartGame.id());
            let loaded = read_frame(&mut stream);
            assert_eq!(loaded.id, Request::ConfirmMusicLoaded.id());
            assert_eq!(
                ConfirmMusicLoaded::decode_body(&loaded.payload).unwrap(),
                ConfirmMusicLoaded {
                    power_skill_id: 0,
                    speed: 1,
                }
            );
            let tick = read_frame(&mut stream);
            assert_eq!(tick.id, Request::UpdateGameStats.id());
            let stats = UpdateGameStats::decode_body(&tick.payload).unwrap();
            assert_eq!(stats.kind, StatKind::Jam);
            assert_eq!(stats.value, 3);
            let echo = GameStatsUpdate {
                member_id: 0,
                kind_code: StatKind::Life.as_u16(),
                value: 1000,
                ranks: [0; 8],
            };
            stream.write_all(&echo.encode()).unwrap();
            let tally = read_frame(&mut stream);
            assert_eq!(tally.id, Request::SubmitScore.id());
            let score = SubmitScore::decode_body(&tally.payload).unwrap();
            assert_eq!(score.score, 2210);
            assert_eq!(score.life, 100);
            assert_eq!(read_frame(&mut stream).id, Request::FinalizeRank.id());
            assert_eq!(read_frame(&mut stream).id, Request::ExitPlaying.id());
        });
        let mut gateway = GatewayConnection::connect(format!("127.0.0.1:{port}").as_str()).unwrap();
        let report = run_song_flow(&mut gateway, &flow_options()).unwrap();
        server.join().unwrap();
        assert_eq!(report.music_entries, 1);
        assert!(report.free_music);
        assert_eq!(report.arena_echo.arena, 0);
        assert_eq!(report.skipped, vec![4001]);
        let peer = report.peer_bar.unwrap();
        assert_eq!(peer.member_id, 0);
        assert_eq!(peer.kind(), Some(StatKind::Life));
        assert_eq!(peer.value, 1000);
        assert_eq!(report.peers.life(0), Some(1000));
        assert_eq!(report.peers.jam(0), Some(0));
        let queue = report.peer_queue.expect("life echo forwards a queue event");
        assert_eq!(queue.slot, 0);
        assert_eq!(queue.stat_kind, StatKind::Life.as_u16());
        assert_eq!(report.peer_ranks.len(), 8);
        assert_eq!(report.peers.rank_row(0), Some(0));
    }

    /// Live chain: main.rs::connect -> run_song_flow; tier-2 scripted gateway seam.
    #[test]
    fn song_flow_tolerates_a_quiet_room() {
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::SetRoomMusic.id());
            let stage = read_frame(&mut stream);
            assert_eq!(stage.id, Request::SetRoomArena.id());
            assert_eq!(
                SetRoomArena::decode_body(&stage.payload).unwrap(),
                SetRoomArena::new(0)
            );
            let echoed = RoomArenaEcho::new(0);
            stream.write_all(&echoed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetMusicList.id());
            stream.write_all(&list_answer().encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::UpdateMusicState.id());
            assert_eq!(read_frame(&mut stream).id, Request::StartGame.id());
            assert_eq!(read_frame(&mut stream).id, Request::ConfirmMusicLoaded.id());
            assert_eq!(read_frame(&mut stream).id, Request::UpdateGameStats.id());
            // No peer-bar echo: the client must not hang.
            assert_eq!(read_frame(&mut stream).id, Request::SubmitScore.id());
            assert_eq!(read_frame(&mut stream).id, Request::FinalizeRank.id());
            assert_eq!(read_frame(&mut stream).id, Request::ExitPlaying.id());
        });
        let mut gateway = GatewayConnection::connect(format!("127.0.0.1:{port}").as_str()).unwrap();
        let report = run_song_flow(&mut gateway, &flow_options()).unwrap();
        server.join().unwrap();
        assert_eq!(report.music_entries, 1);
        assert_eq!(report.arena_echo.arena, 0);
        assert!(report.peer_bar.is_none());
        assert!(report.skipped.is_empty());
        assert_eq!(report.peers.life_levels(), [0; 8]);
        assert_eq!(report.peer_queue, None);
        assert!(report.peer_ranks.is_empty());
    }

    /// Live chain: main.rs::connect --music-id -> run_song_flow; exe 4025 state byte and no blind 4038 progress (ev_982fa2fcf735d999074a041e82ef653c02650b50a3ffff9d144681b7dbbab524); seam.
    #[test]
    fn no_music_member_reports_no_music_state_and_no_blind_progress() {
        // Acceptance for #276 slice 2: a member whose chart file is
        // missing reports `NoMusic 1` through `UpdateMusicState` 4025
        // (§2) instead of the old blind `SyncMemberMusicState` plus
        // `SetDownloadProgress(100)`. The frame after the announcement
        // is `StartGame` 4010 — nothing claims a download percentage at
        // a point where no download ran (§4 reports real progress).
        // Live caller chain (docs/live-path-reachability.md):
        //   main.rs::run_command ("connect --music-id") ->
        //   SongFlowParams::into_song_flow ->
        //   main::installed_music_state (§1 scan) ->
        //   connect::connect_and_login_with_transport ->
        //   connect::run_song_flow -> connect::send_music_state.
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::SetRoomMusic.id());
            let stage = read_frame(&mut stream);
            assert_eq!(stage.id, Request::SetRoomArena.id());
            stream.write_all(&RoomArenaEcho::new(0).encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetMusicList.id());
            stream.write_all(&list_answer().encode()).unwrap();
            let announced = read_frame(&mut stream);
            assert_eq!(
                announced.id,
                Request::UpdateMusicState.id(),
                "the honest state rides 4025"
            );
            assert_eq!(
                UpdateMusicState::decode_body(&announced.payload).unwrap(),
                UpdateMusicState {
                    state: MusicState::NoMusic,
                },
                "state byte 1 (§2), not a claimed 100 percent download"
            );
            assert_eq!(
                read_frame(&mut stream).id,
                Request::StartGame.id(),
                "no SetDownloadProgress 4038 (progress 100) rides the flow"
            );
            assert_eq!(read_frame(&mut stream).id, Request::ConfirmMusicLoaded.id());
            assert_eq!(read_frame(&mut stream).id, Request::UpdateGameStats.id());
            assert_eq!(read_frame(&mut stream).id, Request::SubmitScore.id());
            assert_eq!(read_frame(&mut stream).id, Request::FinalizeRank.id());
            assert_eq!(read_frame(&mut stream).id, Request::ExitPlaying.id());
        });
        let mut gateway = GatewayConnection::connect(format!("127.0.0.1:{port}").as_str()).unwrap();
        let mut options = flow_options();
        options.music_state = MusicState::NoMusic;
        run_song_flow(&mut gateway, &options).unwrap();
        server.join().unwrap();
    }

    /// Drive the standard flow against a fake gateway, answering the
    /// arena select with `arena_echoed` and the peer-bar window with
    /// raw 4015 body `peer_echo` (`None` stays quiet).
    fn run_flow_with_arena_and_echo(
        arena_sent: i32,
        arena_echoed: i32,
        peer_echo: Option<Vec<u8>>,
    ) -> anyhow::Result<super::SongFlowReport> {
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::SetRoomMusic.id());
            let stage = read_frame(&mut stream);
            assert_eq!(stage.id, Request::SetRoomArena.id());
            assert_eq!(
                SetRoomArena::decode_body(&stage.payload).unwrap(),
                SetRoomArena::new(arena_sent)
            );
            let echoed = RoomArenaEcho::new(arena_echoed);
            stream.write_all(&echoed.encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetMusicList.id());
            stream.write_all(&list_answer().encode()).unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::UpdateMusicState.id());
            assert_eq!(read_frame(&mut stream).id, Request::StartGame.id());
            assert_eq!(read_frame(&mut stream).id, Request::ConfirmMusicLoaded.id());
            let tick = read_frame(&mut stream);
            assert_eq!(tick.id, Request::UpdateGameStats.id());
            assert_eq!(
                UpdateGameStats::decode_body(&tick.payload).unwrap(),
                flow_options().tick()
            );
            if let Some(body) = peer_echo {
                stream.write_all(&encode_frame(4015, &body)).unwrap();
            }
            assert_eq!(read_frame(&mut stream).id, Request::SubmitScore.id());
            assert_eq!(read_frame(&mut stream).id, Request::FinalizeRank.id());
            assert_eq!(read_frame(&mut stream).id, Request::ExitPlaying.id());
        });
        let mut gateway = GatewayConnection::connect(format!("127.0.0.1:{port}").as_str()).unwrap();
        let mut options = flow_options();
        options.arena_id = arena_sent;
        let report = run_song_flow(&mut gateway, &options);
        server.join().unwrap();
        report
    }

    /// Drive the standard flow against a fake gateway, answering the
    /// peer-bar window with raw 4015 body `echo_body` (`None` stays quiet).
    fn run_flow_with_echo(echo_body: Option<Vec<u8>>) -> super::SongFlowReport {
        run_flow_with_arena_and_echo(0, 0, echo_body).unwrap()
    }

    /// Live chain: connect::run_song_flow -> 4015 echo; exe FUN_0055fa20 selector 1 (ev_0e7c3e206a85ae4e2d17102fa8c887dcf9e563ad1294819627cecc89bd85a881); seam.
    #[test]
    fn jam_echo_mirrors_jam_word_and_ranks() {
        let report = run_flow_with_echo(Some(
            GameStatsUpdate {
                member_id: 1,
                kind_code: StatKind::Jam.as_u16(),
                value: 42,
                ranks: [0; 8],
            }
            .encode_body(),
        ));
        let peer = report.peer_bar.unwrap();
        assert_eq!(peer.kind(), Some(StatKind::Jam));
        assert_eq!(report.peers.jam(1), Some(42));
        assert_eq!(report.peers.life(1), Some(0));
        let queue = report.peer_queue.expect("jam echo forwards a queue event");
        assert_eq!(queue.stat_kind, StatKind::Jam.as_u16());
        assert_eq!(report.peer_ranks.len(), 8);
        assert_eq!(report.peers.rank_row(0), Some(0));
    }

    /// Exe FUN_0055fa20 checks member < 8 at 0x55fa42-0x55fa49; a
    /// 13-byte selector-0 frame with member 8 is not decoded or applied
    /// (EV_QA `ev_d1cd9c25…`, QA pin `ev_47a06c90…`).
    /// Live chain: connect::run_song_flow; exe FUN_0055fa20 member<8 guard (ev_0e7c3e206a85ae4e2d17102fa8c887dcf9e563ad1294819627cecc89bd85a881).
    #[test]
    fn member_at_bound_stats_echo_is_dropped() {
        let report = run_flow_with_echo(Some(vec![8, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
        assert!(report.peer_bar.is_none());
        assert_eq!(report.peer_queue, None);
        assert!(report.peer_ranks.is_empty());
        assert_eq!(report.peers.life(1), Some(0));
        assert_eq!(report.peers.jam(1), Some(0));
    }

    /// OPEN DEVIATION: duplicate all-zero rank ids remap differs from exe outer overwrite; next evidence step: stopped-state +0x217d read (#916).
    #[test]
    fn unknown_channel_echo_keeps_bars_but_broadcasts_ranks() {
        let report = run_flow_with_echo(Some(
            o2jam_net::play::RankExchange {
                member_id: 1,
                rank: 9,
                ranked_members: [0; 8],
            }
            .encode_body(),
        ));
        assert!(report.peer_bar.is_none());
        assert_eq!(report.peer_queue, None);
        assert_eq!(report.peers.life(1), Some(0));
        assert_eq!(report.peers.jam(1), Some(0));
        assert_eq!(report.peer_ranks.len(), 8);
        assert_eq!(report.peers.rank_row(0), Some(0));
    }

    /// Live chain: connect::run_song_flow -> 4002/4003; exe 4003 handler FUN_0055f3c0 i32 echo (ev_0e7c3e206a85ae4e2d17102fa8c887dcf9e563ad1294819627cecc89bd85a881); seam.
    #[test]
    fn arena_stage_sends_word_and_asserts_echo() {
        let report = run_flow_with_arena_and_echo(7, 7, None).unwrap();
        assert_eq!(report.arena_echo.arena, 7);
    }

    /// Live chain: connect::run_song_flow -> 4003 echo mismatch; exe 4003 handler (ev_0e7c3e206a85ae4e2d17102fa8c887dcf9e563ad1294819627cecc89bd85a881); seam.
    #[test]
    fn arena_echo_mismatch_fails_the_flow() {
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::SetRoomMusic.id());
            let stage = read_frame(&mut stream);
            assert_eq!(stage.id, Request::SetRoomArena.id());
            let echoed = RoomArenaEcho::new(8);
            stream.write_all(&echoed.encode()).unwrap();
        });
        let mut options = flow_options();
        options.arena_id = 7;
        let mut gateway = GatewayConnection::connect(format!("127.0.0.1:{port}").as_str()).unwrap();
        let outcome = run_song_flow(&mut gateway, &options);
        server.join().unwrap();
        let message = format!("{:?}", outcome.unwrap_err());
        assert!(message.contains("arena echo mismatch"), "{message}");
    }

    /// seam: SongFlowOptions tick builder contract.
    #[test]
    fn song_options_tick_names_its_channel() {
        let mut options = flow_options();
        assert_eq!(options.tick().kind, StatKind::Jam);
        options.stat_kind = StatKind::Life;
        options.stat_value = 1000;
        let tick = options.tick();
        assert_eq!(tick.kind, StatKind::Life);
        assert_eq!(tick.value, 1000);
        assert_eq!(tick.sequence, options.stat_sequence);
    }

    /// Live proof against a local Memoryer gateway (plan Phase 4).
    ///
    /// Guarded: runs only with `O2JAM_LIVE_GATEWAY=host:port` and
    /// `O2JAM_LIVE_TOKEN=session-guid` (mint via the gateway's
    /// `user:authorize` flow; user id 1, channel 0/0). Creates its own
    /// room (so the flow hosts), drives the full song flow, and checks
    /// the list answer plus the peer-bar echo.
    /// OPEN DEVIATION: env-guarded local Memoryer gateway interaction; not exe statics; next evidence step: exe wire tap (#916).
    #[test]
    fn live_host_song_flow_against_local_gateway() {
        use super::{connect_and_login, ConnectOptions};
        use o2jam_net::{
            AuthResponse, AuthorizeRequest, ChannelLogin, ChannelLoginResponse, CharacterInfo,
            CreateRoom, CreateRoomResponse, GameMode, Gender, KeyMode,
        };

        let _live = crate::live_guard::hold_live_gateway();
        let address = std::env::var("O2JAM_LIVE_GATEWAY").unwrap_or_default();
        if address.is_empty() {
            eprintln!(
                "SKIP live_host_song_flow_against_local_gateway: set O2JAM_LIVE_GATEWAY=host:port"
            );
            return;
        }
        let token = std::env::var("O2JAM_LIVE_TOKEN")
            .expect("O2JAM_LIVE_TOKEN must hold a gateway session guid");
        let (host, port) = address.rsplit_once(':').expect("host:port");
        let port: u16 = port.parse().expect("numeric port");

        let options = ConnectOptions {
            host: host.to_owned(),
            port,
            user_id: 1,
            token,
            gender: Gender::Any,
            relay_key1: 0,
            relay_key2: 0,
            channel: Some((0, 0)),
            character: true,
            wallet: false,
            avatar_opa: None,
            join_room: None,
            room_password: String::new(),
            song: None,
        };
        // Log in on a raw gateway: connect_and_login without a room
        // leaves membership setup to this test (it must host).
        // Channel entry races broadcasts (notably 2026), so every
        // await below skips foreign frames like production does.
        fn expect(gateway: &mut GatewayConnection, want: u16) -> o2jam_net::Frame {
            loop {
                let frame = gateway.next_frame().unwrap();
                if frame.id == want {
                    return frame;
                }
            }
        }
        let mut gateway = GatewayConnection::connect(address.as_str()).unwrap();
        let local = match gateway.local_address().unwrap() {
            std::net::SocketAddr::V4(endpoint) => endpoint,
            std::net::SocketAddr::V6(_) => panic!("gateway resolved IPv6"),
        };
        let auth = AuthorizeRequest::new(0, 0, local, local, 1, options.token.clone(), Gender::Any);
        gateway
            .send_frame(Request::Authorize.id(), &auth.encode_body())
            .unwrap();
        let authed =
            AuthResponse::decode_frame(&expect(&mut gateway, AuthResponse::COMMAND)).unwrap();
        assert_eq!(authed.result_code, 0, "live authorize");
        gateway
            .send_frame(Request::GetChannelList.id(), &[])
            .unwrap();
        assert_eq!(expect(&mut gateway, 1003).id, 1003);
        let login = ChannelLogin {
            gateway_id: 0,
            channel_id: 0,
        };
        gateway
            .send_frame(Request::ChannelLogin.id(), &login.encode_body())
            .unwrap();
        let logged = ChannelLoginResponse::decode_frame(&expect(
            &mut gateway,
            ChannelLoginResponse::COMMAND,
        ))
        .unwrap();
        assert_eq!(logged.result_code, 0, "live channel login");
        gateway
            .send_frame(Request::GetCharacterInfo.id(), &[])
            .unwrap();
        let hero =
            CharacterInfo::decode_frame(&expect(&mut gateway, CharacterInfo::COMMAND)).unwrap();
        assert!(!hero.invalid, "live character valid");

        let create = CreateRoom {
            title: "songflow".to_owned(),
            key_mode: KeyMode::FiveKeys,
            game_mode: GameMode::Normal,
            has_password: false,
            password: String::new(),
            min_level: 1,
            max_level: 99,
            premium: false,
        };
        gateway
            .send_frame(Request::CreateRoom.id(), &create.encode_body())
            .unwrap();
        let created =
            CreateRoomResponse::decode_frame(&expect(&mut gateway, CreateRoomResponse::COMMAND))
                .unwrap();
        assert_eq!(created.result.as_i32(), 0, "live room created");
        assert!(created.info.is_some(), "live room snapshot");

        // Honest 4025 answer for song 757 from the install scan (§1),
        // exactly like the CLI's `installed_music_state`.
        let installed = o2jam_shell::music_install::scan_installed_music()
            .as_ref()
            .is_some_and(|seat| seat.is_installed(757));
        let mut flow = SongFlowOptions::new(757, MusicState::for_installed(installed));
        flow.arena_id = 1;
        let report = run_song_flow(&mut gateway, &flow).unwrap();
        assert!(
            report.music_entries > 0,
            "live catalog non-empty ({})",
            report.music_entries
        );
        assert!(report.free_music, "live gateway runs FreeMusic");
        assert_eq!(
            report.arena_echo.arena, 1,
            "live gateway echoes the arena stage"
        );
        assert!(
            report.peer_bar.is_some(),
            "live tracker echoes the tick (skipped={:?})",
            report.skipped
        );

        // The shared login helper stays the CLI path: prove it still
        // reaches character over the same gateway (separate session).
        // The shared login helper stays the CLI path: prove it still
        // reaches character over the same gateway once this session
        // drains (the gateway holds the token briefly after close).
        drop(gateway);
        let mut helper = Err(anyhow::anyhow!("not attempted"));
        for _ in 0..10 {
            std::thread::sleep(std::time::Duration::from_millis(500));
            helper = connect_and_login(&ConnectOptions {
                song: None,
                ..options.clone()
            });
            if helper.is_ok() {
                break;
            }
        }
        assert!(helper.is_ok(), "helper login still green: {helper:?}");
    }
}
/// Wallet reads over real gateway frames (5028/5029 + 5000/5001).
///
/// Fake-gateway proofs for [`fetch_wallet`] plus the `connect`
/// flag wiring: the fake server asserts both request ids, then
/// answers the cash sync and the purchase prefix. One env-gated
/// live test replays the same fetch against a local Memoryer
/// gateway.
#[cfg(test)]
mod wallet_flow_tests {
    use std::io::{Read, Write};
    use std::net::TcpStream;

    use o2jam_net::{
        frame::{decode_frame, encode_frame},
        shop::{SyncItemPurchase, SyncItemPurchasePrefix},
        wallet::{SyncCashPoint, SyncCashPointResponse},
        AuthResponse, ChannelList, ChannelLoginResponse, CharacterInfo, EmptyMessage, Frame,
        GatewayConnection, Gender, Request, RoomList, WireMessage, HEADER_LEN,
    };

    use super::{connect_and_login, fetch_wallet, ConnectOptions, WalletReport};

    /// Read one whole frame off the fake server's socket.
    fn read_frame(stream: &mut TcpStream) -> Frame {
        let mut header = [0u8; 4];
        stream.read_exact(&mut header).unwrap();
        let body_len = u16::from_le_bytes([header[0], header[1]]) as usize;
        let mut rest = vec![0u8; body_len - HEADER_LEN];
        stream.read_exact(&mut rest).unwrap();
        let mut bytes = header.to_vec();
        bytes.extend_from_slice(&rest);
        decode_frame(&bytes).unwrap()
    }

    fn wallet_options(port: u16) -> ConnectOptions {
        ConnectOptions {
            host: "127.0.0.1".to_owned(),
            port,
            user_id: 7,
            token: "tester".to_owned(),
            gender: Gender::Any,
            relay_key1: 0,
            relay_key2: 0,
            channel: Some((1, 2)),
            character: true,
            wallet: true,
            avatar_opa: None,
            join_room: None,
            room_password: String::new(),
            song: None,
        }
    }

    fn cash_answer() -> SyncCashPointResponse {
        SyncCashPointResponse {
            gem: 5,
            cash_point: 6,
        }
    }

    fn prefix_answer() -> SyncItemPurchasePrefix {
        SyncItemPurchasePrefix {
            gem: 5,
            point: 7,
            o2_cash: 10,
            cash_point: 6,
        }
    }

    fn answer_login(stream: &mut TcpStream) {
        assert_eq!(read_frame(stream).id, Request::Authorize.id());
        stream
            .write_all(
                &AuthResponse {
                    result_code: 0,
                    tail: vec![],
                }
                .encode(),
            )
            .unwrap();
        assert_eq!(read_frame(stream).id, Request::GetChannelList.id());
        stream
            .write_all(&ChannelList { channels: vec![] }.encode())
            .unwrap();
        assert_eq!(read_frame(stream).id, Request::ChannelLogin.id());
        stream
            .write_all(
                &ChannelLoginResponse {
                    result_code: 0,
                    restricted: Some(false),
                }
                .encode(),
            )
            .unwrap();
        assert_eq!(read_frame(stream).id, Request::GetChannelInfo.id());
        stream
            .write_all(&RoomList { rooms: vec![] }.encode())
            .unwrap();
        assert_eq!(read_frame(stream).id, Request::GetCharacterInfo.id());
        stream
            .write_all(
                &CharacterInfo {
                    nickname: "tester".to_owned(),
                    ..Default::default()
                }
                .encode(),
            )
            .unwrap();
    }

    fn answer_wallet(stream: &mut TcpStream) {
        let cash = read_frame(stream);
        assert_eq!(cash.id, SyncCashPoint::COMMAND);
        assert!(cash.payload.is_empty());
        stream.write_all(&cash_answer().encode()).unwrap();
        let cart = read_frame(stream);
        assert_eq!(cart.id, SyncItemPurchase::COMMAND);
        assert!(cart.payload.is_empty());
        let mut body = Vec::new();
        prefix_answer().encode_inner(&mut body);
        stream.write_all(&encode_frame(5001, &body)).unwrap();
    }

    /// Live chain: main.rs::connect -> fetch_wallet; exe 5029 handler FUN_00563900 and 5001 prefix FUN_00560a40 (ev_79e5edeb1b9574917e598c7369351531f857f64eb0fd1a032120d8bb33ae2dad); seam.
    #[test]
    fn wallet_fetch_reads_cash_sync_then_purchase_prefix() {
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            answer_login(&mut stream);
            answer_wallet(&mut stream);
        });
        let report = connect_and_login(&wallet_options(port)).unwrap();
        server.join().unwrap();
        assert_eq!(
            report.wallet,
            Some(WalletReport {
                gem: 5,
                cash_point: 6,
                point: 7,
                o2_cash: 10,
                skipped: Vec::new(),
            })
        );
    }

    /// Live chain: connect::fetch_wallet skips channel broadcast; exe 5029 handler (ev_79e5edeb1b9574917e598c7369351531f857f64eb0fd1a032120d8bb33ae2dad); seam.
    #[test]
    fn wallet_fetch_skips_a_channel_broadcast() {
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            answer_login(&mut stream);
            let cash = read_frame(&mut stream);
            assert_eq!(cash.id, SyncCashPoint::COMMAND);
            // A channel-entry broadcast races the wallet answer
            // (live: 2026 lands here); the fetch keeps it, not drops it.
            stream.write_all(&encode_frame(2026, &[])).unwrap();
            stream.write_all(&cash_answer().encode()).unwrap();
            let cart = read_frame(&mut stream);
            assert_eq!(cart.id, SyncItemPurchase::COMMAND);
            let mut body = Vec::new();
            prefix_answer().encode_inner(&mut body);
            stream.write_all(&encode_frame(5001, &body)).unwrap();
        });
        let report = connect_and_login(&wallet_options(port)).unwrap();
        server.join().unwrap();
        assert_eq!(
            report.wallet,
            Some(WalletReport {
                gem: 5,
                cash_point: 6,
                point: 7,
                o2_cash: 10,
                skipped: vec![2026],
            })
        );
    }

    /// seam: CLI wallet flag gate; no wallet read without flag; next evidence step: live tap (#916).
    #[test]
    fn wallet_fetch_stays_quiet_without_the_flag() {
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            answer_login(&mut stream);
        });
        let mut options = wallet_options(port);
        options.wallet = false;
        let report = connect_and_login(&options).unwrap();
        server.join().unwrap();
        assert_eq!(report.wallet, None);
    }

    /// seam: CLI character-info gate for wallet refresh.
    #[test]
    fn wallet_fetch_needs_character_info() {
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
            stream
                .write_all(
                    &AuthResponse {
                        result_code: 0,
                        tail: vec![],
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelList.id());
            stream
                .write_all(&ChannelList { channels: vec![] }.encode())
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::ChannelLogin.id());
            stream
                .write_all(
                    &ChannelLoginResponse {
                        result_code: 0,
                        restricted: Some(false),
                    }
                    .encode(),
                )
                .unwrap();
            assert_eq!(read_frame(&mut stream).id, Request::GetChannelInfo.id());
            stream
                .write_all(&RoomList { rooms: vec![] }.encode())
                .unwrap();
        });
        let mut options = wallet_options(port);
        options.character = false;
        let report = connect_and_login(&options).unwrap();
        server.join().unwrap();
        assert_eq!(report.wallet, None);
    }

    /// Live chain: connect::fetch_wallet; exe FUN_00560a40 raw reader (ev_79e5edeb1b9574917e598c7369351531f857f64eb0fd1a032120d8bb33ae2dad); strict short-body rejection is seam.
    #[test]
    fn wallet_reads_fail_loudly_on_short_prefix() {
        let (port, server) = o2jam_net::testing::fake_gateway(move |mut stream| {
            let cash = read_frame(&mut stream);
            assert_eq!(cash.id, SyncCashPoint::COMMAND);
            stream.write_all(&cash_answer().encode()).unwrap();
            let cart = read_frame(&mut stream);
            assert_eq!(cart.id, SyncItemPurchase::COMMAND);
            stream.write_all(&encode_frame(5001, &[0x01; 15])).unwrap();
        });
        let mut gateway = GatewayConnection::connect(format!("127.0.0.1:{port}").as_str()).unwrap();
        let outcome = fetch_wallet(&mut gateway);
        server.join().unwrap();
        assert!(outcome.is_err());
    }

    /// Live proof against a local Memoryer gateway.
    ///
    /// Guarded: runs only with `O2JAM_LIVE_GATEWAY=host:port` and
    /// `O2JAM_LIVE_TOKEN=session-guid`; otherwise skips like the
    /// other live tests.
    /// OPEN DEVIATION: env-guarded local Memoryer gateway; not exe statics; next evidence step: exe wire tap (#916).
    #[test]
    fn live_wallet_fetch_against_local_gateway() {
        let _live = crate::live_guard::hold_live_gateway();
        let address = std::env::var("O2JAM_LIVE_GATEWAY").unwrap_or_default();
        if address.is_empty() {
            eprintln!(
                "SKIP live_wallet_fetch_against_local_gateway: set O2JAM_LIVE_GATEWAY=host:port"
            );
            return;
        }
        let token = std::env::var("O2JAM_LIVE_TOKEN")
            .expect("O2JAM_LIVE_TOKEN must hold a gateway session guid");
        let (host, port) = address.rsplit_once(':').expect("host:port");
        let port: u16 = port.parse().expect("numeric port");
        let options = ConnectOptions {
            host: host.to_owned(),
            port,
            user_id: 1,
            token,
            gender: Gender::Any,
            relay_key1: 0,
            relay_key2: 0,
            channel: Some((0, 0)),
            character: true,
            wallet: true,
            avatar_opa: None,
            join_room: None,
            room_password: String::new(),
            song: None,
        };
        let report = connect_and_login(&options).unwrap();
        let wallet = report.wallet.expect("live gateway returns wallet");
        assert!(wallet.gem >= 0, "live gem balance");
        assert!(wallet.cash_point >= 0, "live cash-point balance");
        assert!(wallet.point >= 0, "live point balance");
        assert!(wallet.o2_cash >= 0, "live o2-cash balance");
    }
}
