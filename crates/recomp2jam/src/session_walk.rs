//! Windowed-session walk: live online play with per-stage screenshots.
//!
//! Headless framebuffer walk (no window, no OS input): it runs the
//! same [`crate::session::OnlineSession`] wiring `play --window
//! --online` builds (authorize, channel, room, Waiting, START,
//! select, loading, playing ticks, tally, rank, result) against a
//! live Memoryer gateway and rasterizes each stage with
//! [`ScreenGame::paint_at`] into `docs/screenshots/session/`.
//! Xvfb or headless buffers only — never the real display.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use o2jam_file::OJN_LEVEL_COUNT;
use o2jam_net::play::{MusicListAnswer, RoomArenaEcho};
use o2jam_net::{
    GameRankUpdate, GameStatsUpdate, GatewayConnection, Gender, Request, Response, ScoreCompleted,
    ScoreSubmission, WireMessage,
};
use o2jam_render::{Frame, NATIVE_HEIGHT, NATIVE_WIDTH};
use o2jam_shell::staging::{
    read_install_archives, stage_dialog, stage_state, Dialog, StageContext, State,
};
use o2jam_shell::{GameLoop, MenuKey, PlayArtSelection, PlaySkin, Screen, ScreenGame};

use crate::connect::{connect_and_login_with_transport, ConnectOptions};
use crate::session::{OnlineSession, SongChoice};
use crate::shots::{encode_png, SHOT_H, SHOT_W};

/// Walk configuration (one named bundle, no flag-argument soup).
#[derive(Debug, Clone)]
pub struct WalkConfig {
    /// Gateway host.
    pub host: String,
    /// Gateway TCP port.
    pub port: u16,
    /// Account id.
    pub user_id: i32,
    /// Session token (gateway session guid).
    pub token: String,
    /// Gateway id to enter.
    pub gateway_id: i16,
    /// Channel id to enter.
    pub channel_id: i16,
    /// Host song pick.
    pub music_id: u16,
    /// Chart difficulty code.
    pub difficulty: u8,
    /// Scroll-speed code.
    pub speed: u8,
    /// Room stage word.
    pub arena_id: i32,
    /// Screenshot directory.
    pub out_dir: PathBuf,
}

impl WalkConfig {
    /// Local-Memoryer defaults (the handoff rig).
    #[must_use]
    pub fn local(out_dir: PathBuf, token: String) -> Self {
        Self {
            host: "127.0.0.1".to_owned(),
            port: 15010,
            user_id: 1,
            token,
            gateway_id: 0,
            channel_id: 0,
            music_id: 757,
            difficulty: 2,
            speed: 1,
            arena_id: 1,
            out_dir,
        }
    }
}

/// One captured stage: its PNG stem plus the opcodes exchanged.
#[derive(Debug, Clone)]
pub struct WalkStage {
    /// PNG stem (`01-connect-avi`, …).
    pub name: &'static str,
    /// Opcodes exchanged to reach the stage.
    pub opcodes: Vec<u16>,
}

/// Ordered stage stems (the screenshot story).
pub const STAGE_NAMES: [&str; 11] = [
    "01-connect-avi",
    "02-channel",
    "03-room",
    "04-waiting",
    "05-ready-start",
    "06-song-select",
    "07-loading",
    "08-playing",
    "09-submit",
    "10-rank",
    "11-result",
];

/// Drive the full windowed-session walk and write one PNG per stage.
///
/// # Errors
///
/// Whatever the gateway transport, the loading gate, or the
/// filesystem reports (ERRORS-01/02: `Result` + `?`, never `unwrap`
/// per ERRORS-06).
pub fn drive_walk(config: &WalkConfig) -> Result<Vec<WalkStage>> {
    let (report, gateway) = connect_transport(config)?;
    let mut session = build_session(config, gateway)?;
    stage_lobby_art(session.game_mut());
    stage_live_lists(&mut session, &report);
    std::fs::create_dir_all(&config.out_dir)
        .with_context(|| format!("creating screenshot dir {}", config.out_dir.display()))?;
    clear_stage_shots(&config.out_dir)?;
    let mut stages = Vec::with_capacity(STAGE_NAMES.len());
    paint_stage(&mut session, STAGE_NAMES[0], 0, &config.out_dir)?;
    stages.push(WalkStage {
        name: STAGE_NAMES[0],
        opcodes: vec![Request::Authorize as u16, Response::Authorize as u16],
    });
    session.menu_key(MenuKey::Back, true);
    // Emblem-gated dialog (S0.3 boot correction): the bare board
    // needs a lit-emblem click before the channel list shows.
    session.game_mut().click_planet(136, 88);
    require_screen(&session, Screen::Channel, "emblem opens dialog")?;
    paint_stage(&mut session, STAGE_NAMES[1], 0, &config.out_dir)?;
    stages.push(WalkStage {
        name: STAGE_NAMES[1],
        opcodes: vec![
            Request::GetChannelList as u16,
            Response::GetChannelList as u16,
            Request::ChannelLogin as u16,
            Response::ChannelLogin as u16,
        ],
    });
    session.menu_key(MenuKey::Confirm, true);
    paint_stage(&mut session, STAGE_NAMES[2], 0, &config.out_dir)?;
    stages.push(WalkStage {
        name: STAGE_NAMES[2],
        opcodes: vec![Request::GetChannelInfo as u16, Response::RoomList as u16],
    });
    host_walk_room(&mut session)?;
    session.menu_key(MenuKey::Confirm, true);
    require_screen(&session, Screen::Waiting, "room enter")?;
    paint_stage(&mut session, STAGE_NAMES[3], 0, &config.out_dir)?;
    stages.push(WalkStage {
        name: STAGE_NAMES[3],
        opcodes: vec![
            Request::CreateRoom as u16,
            Response::CreateRoom as u16,
            Request::GetChannelInfo as u16,
            Response::RoomList as u16,
        ],
    });
    run_song_select(&mut session, config)?;
    stage_performance_art(session.game_mut());
    paint_stage(&mut session, STAGE_NAMES[4], 0, &config.out_dir)?;
    stage_select_music_art(session.game_mut());
    paint_stage(&mut session, STAGE_NAMES[5], 0, &config.out_dir)?;
    stages.push(WalkStage {
        name: STAGE_NAMES[4],
        opcodes: vec![
            Request::SetRoomMusic as u16,
            Request::SetRoomArena as u16,
            RoomArenaEcho::COMMAND,
            Request::GetMusicList as u16,
            MusicListAnswer::COMMAND,
        ],
    });
    stages.push(WalkStage {
        name: STAGE_NAMES[5],
        opcodes: vec![Request::SetRoomMusic as u16],
    });
    send_start_and_drain(&mut session)?;
    paint_stage(&mut session, STAGE_NAMES[6], 0, &config.out_dir)?;
    stages.push(WalkStage {
        name: STAGE_NAMES[6],
        opcodes: vec![Request::StartGame as u16, start_broadcast_id()],
    });
    confirm_loaded(&mut session)?;
    strike_playing(&mut session);
    drain_playing_ticks(&mut session);
    paint_stage(
        &mut session,
        STAGE_NAMES[7],
        PLAYING_NOW_MS,
        &config.out_dir,
    )?;
    stages.push(WalkStage {
        name: STAGE_NAMES[7],
        opcodes: vec![
            Request::ConfirmMusicLoaded as u16,
            Request::UpdateGameStats as u16,
            GameStatsUpdate::COMMAND,
        ],
    });
    finish_chart(&mut session, config.music_id, config.difficulty)?;
    drain_rank_table(&mut session);
    paint_stage(&mut session, STAGE_NAMES[8], RESULT_NOW_MS, &config.out_dir)?;
    stages.push(WalkStage {
        name: STAGE_NAMES[8],
        opcodes: vec![Request::SubmitScore as u16],
    });
    drain_rank_table(&mut session);
    paint_stage(&mut session, STAGE_NAMES[9], RESULT_NOW_MS, &config.out_dir)?;
    stages.push(WalkStage {
        name: STAGE_NAMES[9],
        opcodes: vec![
            ScoreSubmission::COMMAND,
            ScoreCompleted::COMMAND,
            GameRankUpdate::COMMAND,
        ],
    });
    paint_stage(
        &mut session,
        STAGE_NAMES[10],
        RESULT_NOW_MS,
        &config.out_dir,
    )?;
    stages.push(WalkStage {
        name: STAGE_NAMES[10],
        opcodes: vec![Request::FinalizeRank as u16, Request::ExitPlaying as u16],
    });
    Ok(stages)
}

/// Remove prior stage PNGs so a partial walk never masquerades
/// as a complete story (only `<out_dir>/*.png` is touched).
fn clear_stage_shots(out_dir: &Path) -> Result<()> {
    let entries = std::fs::read_dir(out_dir)
        .with_context(|| format!("listing screenshot dir {}", out_dir.display()))?;
    for entry in entries {
        let entry = entry.with_context(|| "listing screenshot dir entry")?;
        let path = entry.path();
        let is_shot = path.extension().is_some_and(|ext| ext == "png");
        if is_shot {
            std::fs::remove_file(&path)
                .with_context(|| format!("clearing stale shot {}", path.display()))?;
        }
    }
    Ok(())
}

/// Fail loudly when the shell missed its stage (a wrong-screen
/// screenshot would fake the story).
fn require_screen(session: &OnlineSession, want: Screen, step: &str) -> Result<()> {
    let got = session.screen();
    if got == want {
        return Ok(());
    }
    anyhow::bail!("{step}: at {got:?}, want {want:?}")
}

/// Authorize plus list-only login (channels and rooms staged later).
fn connect_transport(
    config: &WalkConfig,
) -> Result<(crate::connect::ConnectReport, GatewayConnection)> {
    let options = ConnectOptions {
        host: config.host.clone(),
        port: config.port,
        user_id: config.user_id,
        token: config.token.clone(),
        gender: Gender::Any,
        relay_key1: 0,
        relay_key2: 0,
        channel: Some((config.gateway_id, config.channel_id)),
        character: false,
        wallet: false,
        avatar_opa: None,
        join_room: None,
        room_password: String::new(),
        song: None,
    };
    connect_and_login_with_transport(&options).context("windowed walk login")
}

/// Pair the game with its gateway and remember the host pick.
fn build_session(config: &WalkConfig, gateway: GatewayConnection) -> Result<OnlineSession> {
    // Audio containment (#283): the walk never unfences. `OnlineSession`
    // starts on the rig fence, and only the windowed live boot lifts it
    // with `--no-sound`'s value, so every walk (rig capture and the
    // audible gate test) attaches its bank on the null sink.
    let mut session = OnlineSession::new(ScreenGame::new(), gateway);
    session.game_mut().load_options(&install_root());
    stage_catalog(&mut session);
    session.set_local_user(&config.token);
    session.set_pending_song(SongChoice {
        music_id: config.music_id,
        difficulty: config.difficulty,
        speed: config.speed,
        arena_id: config.arena_id,
    });
    Ok(session)
}

/// Stage live channels, rooms, and the select caption into the game.
fn stage_live_lists(session: &mut OnlineSession, report: &crate::connect::ConnectReport) {
    session.game_mut().set_channels(report.channels.clone());
    session.game_mut().set_rooms(report.rooms.clone());
}

/// Installed `OJNList.dat` rows (missing files keep the dialog row-less).
fn stage_catalog(session: &mut OnlineSession) {
    let path = install_root().join("O2Jam/Image/OJNList.dat");
    let Ok(bytes) = std::fs::read(path) else {
        return;
    };
    let Ok(entries) = o2jam_file::parse_ojn_list(&bytes) else {
        return;
    };
    session.set_song_catalog(&entries);
}

/// Game-data root resolved at runtime (see `o2jam_file::data_root`).
fn install_root() -> PathBuf {
    o2jam_file::data_root::install_root()
}

/// Stage Interface-archive scenes through the declaration; each scene
/// stages independently so one bad block never blanks the rest.
/// Channel stages nothing: the art-less state paints no fill under
/// the live list. The Avi splash stages through the bound `STATE_AVI`
/// record like every other scene; the Result banner merges
/// through the declaration row.
fn stage_interface_archive(game: &mut ScreenGame, archive: &[u8]) {
    let ctx = StageContext::default();
    crate::live_art::stage_channel_scene(game, archive);
    for (screen, state) in [
        (Screen::Avi, State::Avi),
        (Screen::Room, State::Room),
        (Screen::Waiting, State::Waiting),
        (Screen::Result, State::Result),
    ] {
        if let Some(art) = stage_state(archive, state, ctx).art {
            game.load_scene(screen, art.placements, art.figures);
        }
    }
}

/// Stage Playing-archive scenes (Loading gate plus Playing gauges)
/// through the game's room arena stage and key mode: the venue
/// `_Playing_BG.ojs` and the stage-keyed kits resolve their numbered
/// siblings, and the note-background/life-gauge/buffer-bar families
/// stage the room mode's members. The walk rooms play solo, so the
/// room's own team word selects the members.
fn stage_playing_archive(game: &mut ScreenGame, archive: &[u8]) {
    if let Some(art) = stage_state(archive, State::Loading, StageContext::default()).art {
        game.load_scene(Screen::Loading, art.placements, art.figures);
    }
    let ctx = StageContext {
        arena_stage: Some(game.arena_stage()),
        key_mode: game.room_key_mode(),
        team_play: game.room_team_play(),
    };
    let Some(art) = stage_state(archive, State::Playing, ctx).art else {
        return;
    };
    game.load_scene(Screen::Playing, art.placements, art.figures);
    if let Some(skin) = PlaySkin::from_archive_for_room(
        archive,
        PlayArtSelection {
            arena_stage: game.arena_stage(),
            key_mode: game.room_key_mode(),
            team_play: game.room_team_play(),
        },
    ) {
        game.set_play_skin(crate::live_art::attach_keyband_arc(skin));
    }
}

/// Art-less `STATE_CHANNEL`: stage the empty scene so the walk takes
/// the staged path instead of the flat fallback.
fn stage_empty_channel_scene(game: &mut ScreenGame) {
    game.load_scene(Screen::Channel, Vec::new(), HashMap::new());
}

/// Stage lobby scenes (Avi splash, Room, Waiting, Result, plus the
/// art-less Channel staged path) before the first paint, so every
/// lobby shot layers live UI over genuine archive art. Missing or
/// unreadable archives keep the bare paint; never fails.
fn stage_lobby_art(game: &mut ScreenGame) {
    if let Some(archive) = read_install_archives(&install_root()).interface {
        stage_interface_archive(game, &archive);
    }
    stage_empty_channel_scene(game);
}

/// Stage performance scenes (Loading gate plus Playing gauges) once
/// the joined room names its arena stage and key mode, so the venue
/// and gauge families resolve through the walk's own room word.
/// Missing or unreadable archives keep the bare paint; never fails.
fn stage_performance_art(game: &mut ScreenGame) {
    if let Some(archive) = read_install_archives(&install_root()).playing {
        stage_playing_archive(game, &archive);
    }
}

/// Stage real song-select dialog art (`DAILOG_SELECTMUSIC` placements
/// plus figures) over the waiting seats for the song-select shot;
/// empty art paints nothing. Missing archives keep the bare paint;
/// never fails.
fn stage_select_music_art(game: &mut ScreenGame) {
    let Some(archive) = read_install_archives(&install_root()).interface else {
        return;
    };
    let Some(art) = stage_dialog(&archive, Dialog::SelectMusic, StageContext::default()).art else {
        return;
    };
    if art.figures.is_empty() {
        return;
    }
    game.load_select_music_scene(art.placements, art.figures);
}

/// Create a room and join it back for the full snapshot.
fn host_walk_room(session: &mut OnlineSession) -> Result<()> {
    let title = format!("walk{}", std::process::id() % 1000);
    session.create_and_join_room(&title)?;
    Ok(())
}

/// Run select plus the chart fetch (the host Confirm shape): the
/// select resolves on the per-frame poll (ticket #172), so the walk
/// pumps paints like the START drain below instead of blocking on
/// the wire. The explicit chart fetch stays: it keeps the walk's
/// strict failure shape while the poll only warns past a staged pick.
fn run_song_select(session: &mut OnlineSession, config: &WalkConfig) -> Result<()> {
    let choice = SongChoice {
        music_id: config.music_id,
        difficulty: config.difficulty,
        speed: config.speed,
        arena_id: config.arena_id,
    };
    session.begin_song_select(choice);
    for _ in 0..SELECT_POLLS {
        drain_frames(session);
        if session.selected_song().is_some() {
            break;
        }
        std::thread::sleep(SELECT_REST);
    }
    if session.selected_song().is_none() {
        anyhow::bail!("song select did not stage a pick");
    }
    session.note_arena_selected(choice.arena_id);
    let level = usize::from(config.difficulty).min(OJN_LEVEL_COUNT - 1);
    session.fetch_and_stage_chart(config.music_id, level)?;
    Ok(())
}

/// Select poll rounds before giving up (each round drains + rests).
const SELECT_POLLS: usize = 200;
/// Rest between select polls (the 4003/4031 round-trip window).
const SELECT_REST: std::time::Duration = std::time::Duration::from_millis(50);

/// START broadcast id (4011, the host Confirm answer).
fn start_broadcast_id() -> u16 {
    4011
}

/// Send START through the Waiting Confirm gate, then drain the 4011
/// broadcast until the shell reaches Loading. The broadcast follows
/// the send by a server round-trip, far past the 1 ms per-frame
/// drain window, so this polls with rests instead of one paint.
///
/// # Errors
///
/// No Loading within the poll window (the START never took).
fn send_start_and_drain(session: &mut OnlineSession) -> Result<()> {
    session.menu_key(MenuKey::Confirm, true);
    for _ in 0..START_POLLS {
        drain_frames(session);
        if session.screen() == Screen::Loading {
            return Ok(());
        }
        std::thread::sleep(START_REST);
    }
    anyhow::bail!("START broadcast did not advance to Loading")
}

/// START poll rounds before giving up (each round drains + rests).
const START_POLLS: usize = 200;
/// Rest between START polls (the 4011 round-trip window).
const START_REST: std::time::Duration = std::time::Duration::from_millis(50);

/// Confirm the loaded music and enter Playing.
///
/// # Errors
///
/// No Playing after the loaded Confirm (the 4012 never took).
fn confirm_loaded(session: &mut OnlineSession) -> Result<()> {
    session.menu_key(MenuKey::Confirm, true);
    if session.screen() != Screen::Playing {
        session.game_mut().menu_key(MenuKey::Confirm, true);
    }
    require_screen(session, Screen::Playing, "loaded confirm")
}

/// Mid-song paint instant (the shots walk strikes the 5 s tap here).
const PLAYING_NOW_MS: u64 = 5_100;

/// Strike two lanes at the paint instant (hit bursts over the live chart).
fn strike_playing(session: &mut OnlineSession) {
    session.game_mut().strike_at(2, PLAYING_NOW_MS);
    session.game_mut().strike_at(3, PLAYING_NOW_MS);
}

/// Far-future clock: spends the chart so the paint reaches Result.
const RESULT_NOW_MS: u64 = 10_000_000;

/// Spend the chart (far-future paint advances Playing to Result).
///
/// Strikes every onset at its own clock first: `is_finished`
/// needs every note judged, and the far-future paint alone never
/// judges the untouched tail. Exact-onset strikes rate Cool, so the
/// tally submits the honestly played count sheet.
///
/// # Errors
///
/// Unreadable chart bytes, a rejected loading gate, or a chart that
/// ignored the far-future clock (still Playing).
fn finish_chart(session: &mut OnlineSession, music_id: u16, difficulty: u8) -> Result<()> {
    let struck = strike_full_chart(session, music_id, difficulty)?;
    tracing::info!(struck, "walk chart spent");
    let mut buf = vec![0u32; 800 * 600];
    let mut frame = Frame {
        buf: &mut buf,
        w: 800,
        h: 600,
    };
    session.game_mut().paint_at(&mut frame, RESULT_NOW_MS);
    require_screen(session, Screen::Result, "chart finish")
}

/// Strike every chart onset at its own clock (the autoplay shape:
/// exact-onset strikes rate Cool through the verified windows).
/// Returns the judged note count.
///
/// # Errors
///
/// Unreadable chart bytes or a rejected loading gate.
fn strike_full_chart(session: &mut OnlineSession, music_id: u16, difficulty: u8) -> Result<usize> {
    let path = install_root()
        .join("O2Jam/Music")
        .join(format!("o2ma{music_id}.ojn"));
    let bytes =
        std::fs::read(&path).with_context(|| format!("reading walk chart {}", path.display()))?;
    let level = usize::from(difficulty).min(OJN_LEVEL_COUNT - 1);
    let prepared = crate::loading::prepare_chart(&bytes, level)
        .with_context(|| format!("loading gate rejected {}", path.display()))?;
    let events = o2jam_file::parse_ojn_level_events(&bytes, level)
        .with_context(|| format!("walking level events {}", path.display()))?;
    let chart = o2jam_game::build_level_chart(prepared.bpm, &events);
    let onsets = chart.hit_onsets_ms();
    let judged = onsets.len();
    for (lane, at_ms, _) in onsets {
        session.game_mut().strike_at(usize::from(lane), at_ms);
    }
    Ok(judged)
}
/// drains broadcasts without touching the screenshot clock).
fn drain_frames(session: &mut OnlineSession) {
    let mut buf = vec![0u32; 800 * 600];
    let mut frame = Frame {
        buf: &mut buf,
        w: 800,
        h: 600,
    };
    session.paint(&mut frame);
}

/// Poll Playing until the tick echo folds into the peer mirror (the
/// server answers our 4014s with 4015 after a round-trip, far past
/// one 1 ms paint drain). Quiet rooms keep the local-only mirror.
fn drain_playing_ticks(session: &mut OnlineSession) {
    for _ in 0..TICK_POLLS {
        drain_frames(session);
        if session.screen() != Screen::Playing {
            break;
        }
        std::thread::sleep(TICK_REST);
    }
}

/// Poll Result until the ranked table lands (the server computes
/// rewards between our submit and its 4018 broadcast). A quiet
/// table keeps the local-only result; the warn says so.
fn drain_rank_table(session: &mut OnlineSession) {
    for _ in 0..RANK_POLLS {
        drain_frames(session);
        if !session.peer_ranks().is_empty() {
            return;
        }
        std::thread::sleep(RANK_REST);
    }
    tracing::warn!("rank table not observed; result stays local-only");
}

/// Playing tick poll rounds (each round drains + rests).
const TICK_POLLS: usize = 100;
/// Rest between tick polls (the 4015 round-trip window).
const TICK_REST: std::time::Duration = std::time::Duration::from_millis(50);
/// Rank poll rounds (each round drains up to 100 ms + rests).
const RANK_POLLS: usize = 200;
/// Rest between rank polls (the tally compute window).
const RANK_REST: std::time::Duration = std::time::Duration::from_millis(100);

/// Paint one stage at `now_ms` and write `<out_dir>/<name>.png`.
fn paint_stage(
    session: &mut OnlineSession,
    name: &'static str,
    now_ms: u64,
    out_dir: &Path,
) -> Result<PathBuf> {
    let rgb = shot_rgb(session, now_ms)?;
    let width = u32::try_from(SHOT_W).map_err(|_| anyhow::anyhow!("shot width overflows u32"))?;
    let height = u32::try_from(SHOT_H).map_err(|_| anyhow::anyhow!("shot height overflows u32"))?;
    let bytes = encode_png(width, height, &rgb);
    let path = out_dir.join(format!("{name}.png"));
    std::fs::write(&path, &bytes)
        .with_context(|| format!("writing stage shot {}", path.display()))?;
    Ok(path)
}

/// Native-paint plus 2:1 downscale triplets for one stage instant.
fn shot_rgb(session: &mut OnlineSession, now_ms: u64) -> Result<Vec<u8>> {
    let w = usize::try_from(NATIVE_WIDTH).map_err(|_| anyhow::anyhow!("native width unknown"))?;
    let h = usize::try_from(NATIVE_HEIGHT).map_err(|_| anyhow::anyhow!("native height unknown"))?;
    let mut buf = vec![0u32; w * h];
    session.game_mut().paint_at(
        &mut Frame {
            buf: &mut buf,
            w,
            h,
        },
        now_ms,
    );
    Ok(to_rgb(&downscale_even(&buf, w, h)))
}

/// 2x2 box average (native 800x600 over shot 400x300).
fn downscale_even(buf: &[u32], w: usize, h: usize) -> Vec<u32> {
    let (ow, oh) = (w / 2, h / 2);
    let mut out = Vec::with_capacity(ow * oh);
    for row in 0..oh {
        for col in 0..ow {
            let mut sum = [0u64; 3];
            for pixel in [
                buf[row * 2 * w + col * 2],
                buf[row * 2 * w + col * 2 + 1],
                buf[(row * 2 + 1) * w + col * 2],
                buf[(row * 2 + 1) * w + col * 2 + 1],
            ] {
                sum[0] += u64::from(pixel >> 16 & 0xFF);
                sum[1] += u64::from(pixel >> 8 & 0xFF);
                sum[2] += u64::from(pixel & 0xFF);
            }
            out.push(
                (u32::try_from(sum[0] / 4).unwrap_or(u32::MAX) << 16)
                    | (u32::try_from(sum[1] / 4).unwrap_or(u32::MAX) << 8)
                    | u32::try_from(sum[2] / 4).unwrap_or(u32::MAX),
            );
        }
    }
    out
}

/// Strip XRGB words down to RGB triplets.
fn to_rgb(buf: &[u32]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(buf.len() * 3);
    for pixel in buf {
        rgb.push(u8::try_from(pixel >> 16 & 0xFF).unwrap_or(0xFF));
        rgb.push(u8::try_from(pixel >> 8 & 0xFF).unwrap_or(0xFF));
        rgb.push(u8::try_from(*pixel & 0xFF).unwrap_or(0xFF));
    }
    rgb
}

#[cfg(test)]
mod session_walk_tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    };

    /// Shared strike-to-emission probe: one counter pair behind the
    /// attached backend, so the walk test observes emission itself —
    /// frames out plus nonzero samples out — not per-leg proofs.
    #[derive(Debug, Clone, Default)]
    struct EmissionProbe {
        frames: Arc<AtomicU64>,
        nonzero: Arc<AtomicU64>,
    }

    /// Counting backend over the real decoded bank: every struck key
    /// sound lands here through `ScreenGame::pump_sounds`.
    struct ProbeBackend {
        probe: EmissionProbe,
    }

    impl o2jam_audio::AudioBackend for ProbeBackend {
        fn play_pcm(
            &mut self,
            pcm: &o2jam_audio::PcmSamples,
        ) -> Result<(), o2jam_audio::AudioError> {
            let channels = u64::from(pcm.channels.max(1));
            self.probe
                .frames
                .fetch_add(pcm.samples.len() as u64 / channels, Ordering::Relaxed);
            let audible = pcm.samples.iter().filter(|sample| **sample != 0).count() as u64;
            self.probe.nonzero.fetch_add(audible, Ordering::Relaxed);
            Ok(())
        }

        fn samples_played(&self) -> u64 {
            self.probe.frames.load(Ordering::Relaxed)
        }
    }

    /// Live-plus-install guard: the walk config plus the chart path
    /// for one installed song, or `None` (after a skip note) without
    /// gateway credentials or without its chart and bank files.
    fn guard_live_song_paths(test_name: &str, music_id: u16) -> Option<(WalkConfig, PathBuf)> {
        let address = std::env::var("O2JAM_LIVE_GATEWAY").unwrap_or_default();
        if address.is_empty() {
            eprintln!("SKIP {test_name}: set O2JAM_LIVE_GATEWAY=host:port");
            return None;
        }
        let token =
            std::env::var("O2JAM_LIVE_TOKEN").expect("O2JAM_LIVE_TOKEN must hold a session guid");
        let music =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../install-root/O2Jam/Music");
        let stem = format!("o2ma{music_id}");
        let chart = music.join(format!("{stem}.ojn"));
        let bank = music.join(format!("{stem}.ojm"));
        for path in [&chart, &bank] {
            if !path.is_file() {
                eprintln!("SKIP {test_name}: missing {}", path.display());
                return None;
            }
        }
        let dir = std::env::temp_dir().join(format!("walk-audible-{}", std::process::id()));
        Some((WalkConfig::local(dir, token), chart))
    }

    /// Drive the live session walk to Playing (connect, host, select,
    /// START, loaded confirm) without screenshots or the result tail.
    fn walk_live_session_to_playing(config: &WalkConfig) -> Result<OnlineSession> {
        let (report, gateway) = connect_transport(config)?;
        let mut session = build_session(config, gateway)?;
        stage_lobby_art(session.game_mut());
        stage_live_lists(&mut session, &report);
        session.menu_key(MenuKey::Back, true);
        session.game_mut().click_planet(136, 88);
        session.menu_key(MenuKey::Confirm, true);
        host_walk_room(&mut session)?;
        session.menu_key(MenuKey::Confirm, true);
        require_screen(&session, Screen::Waiting, "room enter")?;
        run_song_select(&mut session, config)?;
        stage_performance_art(session.game_mut());
        send_start_and_drain(&mut session)?;
        confirm_loaded(&mut session)?;
        Ok(session)
    }

    /// OPEN DEVIATION: the eleven PNG stem names (`01-connect-avi` ..
    /// `11-result`) and count 11 are our screenshot-walk narrative list,
    /// not exe scene names (exe states use `FUN_00478a00`/`FUN_00478c50`,
    /// e.g. `FUN_00495110` switches to state `0xb` via `FUN_00478c50`,
    /// `ev_5eab56a5395be35d7c5552b311620496c929dc7db082183bb0a79eec3e5efcde`).
    /// Live chain: `session_walk::drive_walk` -> `paint_stage` ->
    /// `ScreenGame::paint_at`. next evidence step: align stage stems
    /// with captured state names from a Wine walk manifest (#916).
    #[test]
    fn stage_names_cover_every_windowed_step() {
        assert_eq!(STAGE_NAMES.len(), 11);
        assert_eq!(STAGE_NAMES[0], "01-connect-avi");
        assert_eq!(STAGE_NAMES[3], "04-waiting");
        assert_eq!(STAGE_NAMES[7], "08-playing");
        assert_eq!(STAGE_NAMES[10], "11-result");
    }

    /// OPEN DEVIATION: `WalkConfig::local` defaults (host `127.0.0.1`,
    /// TCP port `15010`, `user_id` 1, `gateway_id`/`channel_id` 0, music
    /// `757`) are local Memoryer harness defaults, not exe network
    /// constants (exe image base and PE metadata `ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8`).
    /// seam: behavior defined entirely by a seam contract (local rig
    /// `WalkConfig` constructor). next evidence step: check Memoryer
    /// listener port against the rig launch script (#916).
    #[test]
    fn local_defaults_match_the_handoff_rig() {
        let config = WalkConfig::local(PathBuf::from("/tmp/walk"), "tester".to_owned());
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 15010);
        assert_eq!(config.user_id, 1);
        assert_eq!(config.gateway_id, 0);
        assert_eq!(config.channel_id, 0);
        assert_eq!(config.music_id, 757);
    }

    /// Staging scene art (`stage_lobby_art`, `stage_performance_art`,
    /// `stage_select_music_art`) only loads scene placements/figures
    /// (`FUN_0048a060` ControlList loader, `ev_5e237010372adcb71d9d8d571fff215a6867199fc2e9d13119d143eb08f91a06`)
    /// and never changes `ScreenGame::screen()` (stays `Screen::Avi`).
    /// seam: behavior defined entirely by a seam contract (staging
    /// populates scene art without dispatching screen transitions).
    /// Live chain: `main.rs::run_play` / `session_walk::drive_walk` ->
    /// `stage_lobby_art` / `stage_performance_art` -> `ScreenGame::load_scene`.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn staging_without_readable_archives_keeps_the_flow() {
        // Archive-agnostic: with or without install-root, every
        // staging entry never fails and never walks the flow.
        let mut game = ScreenGame::new();
        stage_lobby_art(&mut game);
        stage_performance_art(&mut game);
        stage_select_music_art(&mut game);
        assert_eq!(game.screen(), Screen::Avi);
    }

    /// OPEN DEVIATION: malformed archive bytes (`0xFF`x64) yielding
    /// `art == None` plus non-empty `misses` — and `Loading` keeping an
    /// empty-figure placement — is our staging helper's fallback/diagnostic
    /// policy, not exe code: on scene load failure the exe's state init
    /// reports error `#-6000002` (`FUN_004984d0` calls `FUN_005a8840(6,...)`
    /// after `FUN_0048a060` returns 0, `ev_5e237010372adcb71d9d8d571fff215a6867199fc2e9d13119d143eb08f91a06`).
    /// seam: behavior defined entirely by a seam contract (`stage_state`/
    /// `stage_dialog` miss-report contract). next evidence step: pin
    /// which archive record families map to which `State` from the exe
    /// resource table and compare malformed `.bnd` handling (#916).
    #[test]
    fn garbage_archive_bytes_stage_nothing() {
        // Every staging call degrades without failing: bound rows
        // stage nothing with a miss in the ledger, while the
        // block-less Loading row keeps its placement with an empty
        // slot and a miss.
        let garbage = vec![0xFFu8; 64];
        let ctx = StageContext::default();
        for state in [
            State::Avi,
            State::Room,
            State::Waiting,
            State::Result,
            State::Playing,
        ] {
            let report = stage_state(&garbage, state, ctx);
            assert!(report.art.is_none(), "{state} stages art from garbage");
            assert!(!report.misses.is_empty(), "{state} misses silently");
        }
        let loading = stage_state(&garbage, State::Loading, ctx);
        let art = loading.art.expect("loading keeps its placement");
        assert!(art.figures.is_empty());
        assert!(!loading.misses.is_empty());
        let dialog = stage_dialog(&garbage, Dialog::SelectMusic, ctx);
        assert!(dialog.art.is_none());
        assert!(!dialog.misses.is_empty());
    }

    /// OPEN DEVIATION: which archive supplies which scene/dialog block
    /// (`SelectMusic` from `interface` and never `playing`, `RESULT_WINLOSE_SPRITE`
    /// merged into `Result`) is install-archive layout plus our
    /// `stage_state`/`stage_dialog` mapping, not an exe code constant in
    /// the loader `FUN_0048a060` (`ev_5e237010372adcb71d9d8d571fff215a6867199fc2e9d13119d143eb08f91a06`).
    /// Live chain: `main.rs::run_play` -> `stage_live_art` / staging
    /// `read_install_archives` -> `stage_state` -> `ScreenGame::load_scene`.
    /// next evidence step: trace the exe `.bnd`/archive binding table
    /// that pairs each state/dialog id with its `.opi`/`.ojt` file (#916).
    #[test]
    fn walk_staging_resolves_bound_scenes_from_real_archives() {
        let archives = read_install_archives(&install_root());
        let Some(interface) = archives.interface else {
            eprintln!("SKIP walk_staging_resolves_bound_scenes_from_real_archives: missing interface archive");
            return;
        };
        let Some(playing) = archives.playing else {
            eprintln!("SKIP walk_staging_resolves_bound_scenes_from_real_archives: missing playing archive");
            return;
        };
        let ctx = StageContext::default();
        for state in [State::Avi, State::Room, State::Waiting, State::Result] {
            let staged = stage_state(&interface, state, ctx);
            assert!(
                staged
                    .art
                    .is_some_and(|art| !art.placements.is_empty() && !art.figures.is_empty()),
                "{state} stages placements plus figures"
            );
        }
        assert!(
            stage_state(&interface, State::Result, ctx)
                .art
                .is_some_and(|art| art
                    .figures
                    .contains_key(o2jam_shell::screens::paint::RESULT_WINLOSE_SPRITE)),
            "STATE_RESULT merges the verdict banner"
        );
        let ctx = StageContext {
            arena_stage: Some(1),
            key_mode: 1,
            team_play: false,
        };
        let staged = stage_state(&playing, State::Playing, ctx);
        assert!(
            staged
                .art
                .is_some_and(|art| !art.placements.is_empty() && !art.figures.is_empty()),
            "STATE_PLAYING stages placements plus figures"
        );
        assert!(
            stage_state(&playing, State::Loading, StageContext::default())
                .art
                .is_some()
        );
        assert!(
            stage_dialog(&playing, Dialog::SelectMusic, StageContext::default())
                .art
                .is_none(),
            "select-music stages from the interface archive, never playing"
        );
        assert!(
            stage_dialog(&interface, Dialog::SelectMusic, StageContext::default())
                .art
                .is_some()
        );
    }

    /// Pure 2x2 box-average math (`downscale_even`): averaging four equal
    /// XRGB words yields that same word, halving 4x4 to 2x2 pixels.
    /// seam: pure math with no runtime caller beyond the seam (walk PNG
    /// downscale helper).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn downscale_halves_a_flat_field() {
        let flat = vec![0x000A_141Eu32; 16];
        assert_eq!(downscale_even(&flat, 4, 4), vec![0x000A_141Eu32; 4]);
    }

    /// Pure byte packing (`to_rgb`): one `0x12_34_56` XRGB word becomes
    /// the byte triplet `[0x12, 0x34, 0x56]`.
    /// seam: pure math/byte packing with no runtime caller beyond the
    /// seam (PNG RGB encoder helper).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn rgb_strips_one_xrgb_word() {
        assert_eq!(to_rgb(&[0x12_34_56]), vec![0x12, 0x34, 0x56]);
    }

    /// `load_sound_bank` returns an empty bank for `b"garbage"` and `b""`:
    /// `M30` prefix misses and OJM entry walkers reject short/garbage
    /// headers. Exe OJM sniffer `FUN_0054e7c0` (VA `0x54e7c0` / file
    /// `0x14e7c0`, `ev_a5817cb713f962c1b1461a073ea3f4f17918c8b9867ecaa885c0e7384a0c3b26`)
    /// likewise returns descriptor `0` for a 4-byte tag that is not `M30`,
    /// `OMC` or `OJM`.
    /// seam: pure parser/codec magic gate with no runtime caller beyond
    /// the seam (`load_sound_bank` loader entry).
    /// Live chain: `session_walk::drive_walk` -> `OnlineSession::bank_for_song`
    /// -> `load_sound_bank`.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn walk_bank_decode_rejects_garbage() {
        assert!(crate::loading::load_sound_bank(b"garbage", 2.9).is_empty());
        assert!(crate::loading::load_sound_bank(&[], 2.9).is_empty());
    }

    /// `NullBackend` frame accounting: playing 88 interleaved stereo
    /// `i16` samples at 44.1 kHz records `44` frames (`88 / 2`).
    /// seam: behavior defined entirely by a seam contract (test-double
    /// `NullBackend` counts interleaved samples divided by channel count).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn null_backend_counts_an_emitted_walk_note() {
        use o2jam_audio::{AudioBackend, NullBackend};
        let mut backend = NullBackend::new();
        let pcm = o2jam_audio::PcmSamples {
            samples: vec![1000i16; 88],
            sample_rate: 44100,
            channels: 2,
        };
        backend.play_pcm(&pcm).unwrap();
        assert_eq!(backend.samples_played(), 44);
    }

    /// Striking a synthetic banked onset at its exact chart time rates
    /// Cool (combo 1) and emits nonzero PCM through the attached key-sound
    /// bank backend (`ProbeBackend`). Exe key-sound dispatcher
    /// `FUN_005703f0` (VA `0x5703f0` / file `0x1703f0`,
    /// `ev_4cd51ee3d093515b0d6e476fbbae2b618373cca77a5ed7ee9745689591cd52fe`)
    /// dispatches sample `(payload & 0xfff) - 1` via `FUN_00551b20`/
    /// `FUN_00551cd0` while the sound-disable word `+0xb54` is clear.
    /// Live chain: `main.rs::run_play` -> `ScreenGame::strike_at` ->
    /// `LivePlay` judge -> key-sound bank lookup -> `AudioBackend::play_pcm`.
    /// seam: synthetic one-note chart and bank fixture pin the local
    /// strike-to-bank emission path without a server.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn struck_walk_notes_emit_through_the_bank() {
        // The walk strikes banked onsets at the paint instant: the
        // strike judges Cool (combo 1) and the pump drains the queued
        // key sound into the backend (silent here — `NullBackend`).
        use std::collections::HashMap;
        let mut game = ScreenGame::new();
        let bank = HashMap::from([(
            7u32,
            o2jam_audio::PcmSamples {
                samples: vec![1200i16; 88],
                sample_rate: 44100,
                channels: 2,
            },
        )]);
        let probe = EmissionProbe::default();
        game.with_audio(
            Box::new(ProbeBackend {
                probe: probe.clone(),
            }),
            bank,
        );
        game.load_chart(vec![(2, PLAYING_NOW_MS, 7)]);
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        for _ in 0..3 {
            game.menu_key(MenuKey::Confirm, true);
        }
        // The Loading→Playing gate (S7): the rig is staged above, so
        // only the validated pick and the armed status are missing.
        // Easy (difficulty 0): the walk's judgement economy.
        game.set_selected_music(o2jam_net::SetRoomMusic {
            music_id: 757,
            difficulty: 0,
            speed: 0,
        });
        if let Some(status) =
            crate::loading::loading_phase_status(crate::loading::LOADING_GATE_STEPS, "Song", "Band")
        {
            game.set_loading_status(status);
        }
        game.menu_key(MenuKey::Confirm, true);
        assert_eq!(game.screen(), Screen::Playing);
        game.strike_at(2, PLAYING_NOW_MS);
        assert_eq!(game.live_play().score().combo, 1);
        assert!(
            probe.frames.load(Ordering::Relaxed) > 0,
            "the strike pumps bank sample 7 frames into the backend"
        );
        assert!(
            probe.nonzero.load(Ordering::Relaxed) > 0,
            "emitted frames carry the bank's nonzero PCM"
        );
    }

    /// Live walk (env-gated on `O2JAM_LIVE_GATEWAY`/`O2JAM_LIVE_TOKEN` and
    /// installed song 757) strikes the first chart onset and emits real
    /// decoded bank PCM (`probe.frames > 0` and `probe.nonzero > 0`) plus
    /// combo 1. Exe key-sound dispatcher `FUN_005703f0` (VA `0x5703f0` /
    /// file `0x1703f0`, `ev_4cd51ee3d093515b0d6e476fbbae2b618373cca77a5ed7ee9745689591cd52fe`)
    /// routes non-muted strike samples to the sample channels.
    /// Live chain: `session_walk::walk_live_session_to_playing` (boot via
    /// `connect_and_login_with_transport`) -> `OnlineSession::strike_at`
    /// -> `LivePlay` judge -> key-sound bank pump -> `ProbeBackend::play_pcm`.
    /// Skips cleanly when live gateway env or song files are absent.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn struck_live_notes_emit_audible_frames_through_real_bank() {
        let _live = crate::live_guard::hold_live_gateway();
        let Some((config, chart_path)) = guard_live_song_paths(
            stringify!(struck_live_notes_emit_audible_frames_through_real_bank),
            757,
        ) else {
            return;
        };
        let mut session =
            walk_live_session_to_playing(&config).expect("live session walk to Playing");
        let level = usize::from(config.difficulty).min(o2jam_file::OJN_LEVEL_COUNT - 1);
        let prepared = session
            .fetch_and_stage_chart(config.music_id, level)
            .expect("live chart fetch stages");
        let bank = session.bank_for_song(config.music_id, prepared.format_version);
        assert!(!bank.is_empty(), "real bank decodes entries");
        assert!(
            bank.values()
                .any(|pcm| pcm.samples.iter().any(|sample| *sample != 0)),
            "bank carries nonzero PCM"
        );
        let chart_bytes = std::fs::read(&chart_path).expect("walk chart reads");
        let events =
            o2jam_file::parse_ojn_level_events(&chart_bytes, level).expect("walk level walks");
        let chart = o2jam_game::build_level_chart(prepared.bpm, &events);
        let (lane, at_ms, _) = chart
            .hit_onsets_ms()
            .first()
            .copied()
            .expect("walk chart taps a note");
        let probe = EmissionProbe::default();
        session.game_mut().with_audio(
            Box::new(ProbeBackend {
                probe: probe.clone(),
            }),
            bank,
        );
        let game = session.game_mut();
        game.strike_at(usize::from(lane), at_ms);
        assert_eq!(game.live_play().score().combo, 1);
        assert!(
            probe.frames.load(Ordering::Relaxed) > 0,
            "struck note emits frames"
        );
        assert!(
            probe.nonzero.load(Ordering::Relaxed) > 0,
            "emitted frames carry nonzero PCM"
        );
    }

    /// OPEN DEVIATION: `audio_sink(true)` returning `SinkChoice::Null` is
    /// our rig speaker-safety fence (#283), an intentional harness policy
    /// with no exe equivalent — the exe opens its real DirectSound output
    /// (sound dispatch `FUN_005703f0`, VA `0x5703f0` / file `0x1703f0`,
    /// `ev_4cd51ee3d093515b0d6e476fbbae2b618373cca77a5ed7ee9745689591cd52fe`).
    /// Live chain (#283): `session_walk::drive_walk` -> `build_session` ->
    /// `OnlineSession::audio_sink(true)` -> `SinkChoice::Null`. The test
    /// builds the same session through `build_session` over a loopback
    /// gateway without opening a device.
    /// next evidence step: keep the null-sink fence as a harness contract
    /// and verify speaker output only in the explicit rig lane (#916).
    #[test]
    fn live_walk_bank_attach_stays_on_the_null_sink() {
        use o2jam_audio::SinkChoice;
        let (port, server) = o2jam_net::testing::fake_gateway(|_stream| {});
        let gateway =
            GatewayConnection::connect(format!("127.0.0.1:{port}").as_str()).expect("gateway");
        let config = WalkConfig::local(
            std::env::temp_dir().join(format!("walk-fence-{}", std::process::id())),
            "fence-token".to_owned(),
        );
        let session = build_session(&config, gateway).expect("walk session builds");
        assert_eq!(
            session.audio_sink(true),
            SinkChoice::Null,
            "the audible walk must ask for the null sink, never the speakers"
        );
        server.join().unwrap();
    }

    /// OPEN DEVIATION: drives `session_walk::drive_walk` against a live
    /// Memoryer (`O2JAM_LIVE_GATEWAY`/`O2JAM_LIVE_TOKEN`) and checks our
    /// walk's eleven PNG stems and non-empty opcode summaries. PNG file
    /// stems/count are walk-report contract, not exe state constants
    /// (exe state switch `FUN_00478c50` in `FUN_00495110`,
    /// `ev_5eab56a5395be35d7c5552b311620496c929dc7db082183bb0a79eec3e5efcde`).
    /// Live chain: `session_walk::drive_walk` -> `connect_transport` ->
    /// `OnlineSession` walk -> `paint_stage` -> `ScreenGame::paint_at`.
    /// next evidence step: compare the walk's wire opcode sequence
    /// against a Wine gateway tap of a full solo song (#916).
    #[test]
    fn walk_reaches_result_against_local_gateway() {
        let _live = crate::live_guard::hold_live_gateway();
        let address = std::env::var("O2JAM_LIVE_GATEWAY").unwrap_or_default();
        if address.is_empty() {
            eprintln!(
                "SKIP walk_reaches_result_against_local_gateway: set O2JAM_LIVE_GATEWAY=host:port"
            );
            return;
        }
        let token =
            std::env::var("O2JAM_LIVE_TOKEN").expect("O2JAM_LIVE_TOKEN must hold a session guid");
        let dir = std::env::temp_dir().join(format!("walk-test-{}", std::process::id()));
        let config = WalkConfig::local(dir.clone(), token);
        let stages = drive_walk(&config).expect("live session walk");
        assert_eq!(stages.len(), STAGE_NAMES.len());
        for stage in &stages {
            assert!(dir.join(format!("{}.png", stage.name)).is_file());
            assert!(!stage.opcodes.is_empty());
        }
        std::fs::remove_dir_all(&dir).ok();
    }
}
