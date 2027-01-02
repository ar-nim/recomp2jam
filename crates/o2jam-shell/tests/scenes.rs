//! Scene-by-scene parity harness: every screen on the main flow,
//! checked for composition (what it paints) and for the transitions,
//! input, and timing edges the 7.55 client performs.
//!
//! Composition pins art-backed layering per scene: a staged figure
//! behind the live UI (figure ink present, UI ink on top, never one
//! flat fill), plus the flat fallback that shows with no art staged
//! (see `docs/parity.md`: art cells stay FAIL until real `.ojs`/`.bnd`
//! bytes load, which cannot ship in-repo). Transitions pin the
//! documented journey (`docs/lifecycle.md`): splash → channel → room
//! → waiting → loading → playing → result, with retry/leave-back
//! edges. Only the public API is used, the way the window uses it.

use std::collections::HashMap;

use o2jam_game::{MeasureTick, TempoMap};
use o2jam_net::{ChannelState, JoinedRoom, RoomListEntry, RoomMember, RoomSlot};
use o2jam_render::{
    has_ink_near, pack_xrgb, Frame, Rect, Rgb555Image, NATIVE_HEIGHT, NATIVE_WIDTH,
};
use o2jam_shell::avatar::{PlacementRole, ScenePlacement};
use o2jam_shell::{
    can_enter, paint_screen, AvatarFigure, FigureLayer, GameLoop, MenuKey, Screen, ScreenFlow,
    ScreenGame,
};

/// Corner ink of the splash placeholder (logo card on dark ground).
fn splash_background() -> u32 {
    pack_xrgb(0x08, 0x08, 0x10)
}

/// Corner ink of the channel list placeholder.
fn channel_background() -> u32 {
    pack_xrgb(0x10, 0x20, 0x50)
}

/// Corner ink of the room list placeholder.
fn room_background() -> u32 {
    pack_xrgb(0x10, 0x50, 0x20)
}

/// Corner ink of the waiting-room placeholder.
fn waiting_background() -> u32 {
    pack_xrgb(0x50, 0x40, 0x10)
}

/// Corner ink of the loading gate placeholder.
fn loading_background() -> u32 {
    pack_xrgb(0x18, 0x18, 0x18)
}

/// Corner ink of the playing highway placeholder.
fn playing_background() -> u32 {
    pack_xrgb(0x0A, 0x0A, 0x0A)
}

/// Corner ink of the results placeholder.
fn result_background() -> u32 {
    pack_xrgb(0x10, 0x10, 0x08)
}

/// Paint one screen headlessly into a fresh buffer.
fn painted_screen(screen: Screen, w: usize, h: usize) -> Vec<u32> {
    let mut buf = vec![0u32; w * h];
    paint_screen(
        &mut Frame {
            buf: &mut buf,
            w,
            h,
        },
        screen,
    );
    buf
}

/// Paint a driven game headlessly into a fresh buffer.
fn painted_game(game: &mut ScreenGame, w: usize, h: usize, now_ms: u64) -> Vec<u32> {
    let mut buf = vec![0u32; w * h];
    game.paint_at(
        &mut Frame {
            buf: &mut buf,
            w,
            h,
        },
        now_ms,
    );
    buf
}

/// Walk the menu journey from splash to the loading gate.
fn walk_to_loading(game: &mut ScreenGame) {
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    game.menu_key(MenuKey::Confirm, true);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Loading);
}

/// Walk the menu journey from splash to gameplay. The Loading
/// Confirm runs the gate, so the walk stages the session shape
/// first: a validated pick, the null audio rig, and the walk at
/// the armed phase (decrypt and Vorbis init already staged).
fn walk_to_playing(game: &mut ScreenGame) {
    walk_to_loading(game);
    game.set_selected_music(o2jam_net::play::SetRoomMusic {
        music_id: 757,
        difficulty: 1,
        speed: 0,
    });
    game.with_audio(
        Box::new(o2jam_audio::NullBackend::new()),
        std::collections::HashMap::new(),
    );
    game.set_loading_status(o2jam_shell::screens::paint::LoadingStatus {
        progress: 1.0,
        title: "First".to_owned(),
        artist: "Band".to_owned(),
    });
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Playing);
}

/// Two listed channels: one joinable, one dark.
fn two_channels() -> Vec<ChannelState> {
    vec![
        ChannelState {
            gateway_id: 0,
            channel_id: 2,
            capacity: 100,
            population: 5,
            active: true,
        },
        ChannelState {
            gateway_id: 0,
            channel_id: 9,
            capacity: 0,
            population: 0,
            active: false,
        },
    ]
}

/// One room row; the lock flag switches the `!` marker.
fn room_row(locked: bool) -> RoomListEntry {
    RoomListEntry {
        number: 3,
        state_code: 1,
        title: "Jam".to_owned(),
        has_password: locked,
        music_id: 0,
        difficulty: 0,
        key_mode: 2,
        game_mode: 0,
        speed: 1,
        capacity: 8,
        user_count: 5,
        min_level: 0,
        max_level: 0,
        skills: Vec::new(),
        premium: false,
        room_type: 0,
    }
}

/// Joined room with one ready host beside our own seat.
fn seated_room() -> JoinedRoom {
    let host = RoomMember {
        nickname: "host".to_owned(),
        level: 9,
        gender: 0,
        gem: 0,
        master: true,
        team: 0,
        ready: true,
        music_state: 0,
        equipment: [0; 17],
        music_ids: Vec::new(),
        cash_point: 0,
        free_pass: 0,
        playing_state: 0,
        administrator: false,
        super_manager: false,
    };
    JoinedRoom {
        member_id: 0,
        team: 1,
        title: "Jam".to_owned(),
        music_id: 0,
        arena: 0,
        key_mode: 2,
        game_mode: 0,
        difficulty: 0,
        speed: 1,
        has_super_manager: false,
        user_count: 2,
        slots: vec![RoomSlot {
            index: 0,
            state_code: 1,
            member: Some(host),
        }],
        skills: Vec::new(),
        premium: false,
        champion: None,
        champion_streak: None,
    }
}

/// CONFIRMED: splash paints background, card band and logo ink. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic paint fixture.
#[test]
fn splash_paints_logo_card_over_background() {
    let buf = painted_screen(Screen::Avi, 32, 24);
    assert_eq!(buf[0], splash_background());
    let card = pack_xrgb(0x20, 0x60, 0xC0);
    assert!(buf.contains(&card));
    assert!(has_ink_near(&buf, pack_xrgb(0xFF, 0xFF, 0xFF)));
}

/// OPEN DEVIATION — fallback flat colours and amber cursor are ADR-0003
/// presentation, not exe art. Next evidence step: stage real
/// `Dialog_ChannelInfo`/row art or capture a qualified native frame.
#[test]
fn channel_lists_entries_with_highlight_cursor() {
    let mut game = ScreenGame::new();
    game.set_channels(two_channels());
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    assert_eq!(game.screen(), Screen::Channel);
    let buf = painted_game(&mut game, 64, 48, 0);
    assert_eq!(buf[0], channel_background());
    assert!(has_ink_near(&buf, pack_xrgb(0xFF, 0xFF, 0xFF)));
    assert!(buf.contains(&pack_xrgb(0xFF, 0xD0, 0x20)));
}

/// OPEN DEVIATION — flat fallback row text/`!` mark is shell presentation (ADR-0003), not exe static. Next evidence step: staged row art or exe lock marker read.
#[test]
fn room_marks_locked_room_row() {
    // The row line is 96 px wide here: the proportional TTF run is
    // wider than the old bitmap run, so the `!` mark must stay on
    // frame for the open/locked rows to differ.
    let mut open_game = ScreenGame::new();
    open_game.set_rooms(vec![room_row(false)]);
    open_game.menu_key(MenuKey::Back, true);
    open_game.click_planet(136, 88);
    open_game.menu_key(MenuKey::Confirm, true);
    let mut locked_game = ScreenGame::new();
    locked_game.set_rooms(vec![room_row(true)]);
    locked_game.menu_key(MenuKey::Back, true);
    locked_game.click_planet(136, 88);
    locked_game.menu_key(MenuKey::Confirm, true);
    let open = painted_game(&mut open_game, 96, 48, 0);
    let locked = painted_game(&mut locked_game, 96, 48, 0);
    assert_eq!(open[0], room_background());
    assert!(open.contains(&pack_xrgb(0xFF, 0xD0, 0x20)));
    // Locked rows suffix `!` on the room line; open rows do not —
    // the two frames differ in text ink.
    assert_ne!(open, locked);
}

#[test]
fn waiting_shows_ready_dot_for_occupied_seat() {
    let mut game = ScreenGame::new();
    game.set_joined_room(seated_room());
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Waiting);
    let buf = painted_game(&mut game, 80, 64, 0);
    assert_eq!(buf[0], waiting_background());
    assert!(buf.contains(&pack_xrgb(0x30, 0xE0, 0x30)));
}

/// OPEN DEVIATION — fallback colour/presentation ADR; the exe static
/// negative has no bar control in `FUN_004e47a0` (EV_LOAD). Next evidence
/// step: capture one qualified native staged Loading frame.
#[test]
fn loading_hides_the_unpinned_progress_bar() {
    let mut game = ScreenGame::new();
    walk_to_loading(&mut game);
    let buf = painted_game(&mut game, 64, 48, 0);
    assert_eq!(buf[0], loading_background());
    // 7.55 shows no bar at load-complete or mid-load; the OPEN
    // placeholder stays out of the fallback and art scenes.
    assert!(!buf.contains(&pack_xrgb(0x30, 0xB0, 0x30)));
}

// Evidence: the exe note draw selects the lane's own sprite from the
// note bank `+0x40 + mode*0x38 + lane*8` (`FUN_0056eca0` file
// `0x16eca0`, blit `FUN_0056b730` file `0x16b730`) and places it at
// y = 0x1e0 - (onset - now)*rate[lane] + height[lane] (`FUN_0056e170`
// case 5/6, ev_9c00f0a8c386813a28300b4a959af54e611f5cb1f1a3d4035ffb1a5f5355207b).
// Seam: ScreenGame painter seam with a synthetic chart; the lane ink
// table itself is pinned in `o2jam-shell::playing`.
#[test]
fn playing_places_struck_note_on_highway() {
    let mut game = ScreenGame::new();
    game.load_chart(vec![(2, 1500, 7)]);
    walk_to_playing(&mut game);
    let buf = painted_game(&mut game, 70, 60, 1000);
    assert_eq!(buf[0], playing_background());
    assert!(buf.contains(&o2jam_shell::playing::lane_note_ink(2).core));
}

/// FIXED CODE — live chain: `main.rs::run_play` -> `ScreenGame::paint_at`
/// -> `ScreenGame::should_leave_playing_for_result` ->
/// `LivePlay::is_finished` -> `ScreenGame::enter_screen(Result)` ->
/// `paint_result`. Exe song clock `FUN_00575d70` (VA `0x575d70`) feeds
/// the truncated song tick to the scan `FUN_00577630` (VA `0x577630`),
/// which drains the loader's per-measure tuple list at `+0x4f0` while
/// `max(0, now_tick - +0x884)` exceeds an entry's tick and then sets
/// state `+0x828 = 4` and emits sink event 10; `FUN_0056e170` case 10
/// writes state `+0x3c` word = 4 (fresh batch
/// `ev_d739eedf3a690f285440a91c44c1ab079f1bdd2f5998b5026a00e1cb55f1ac67`,
/// assembly `ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`,
/// `ev_b175249e849db61c10504a3a519936d6eea8b18c297049cd7f8184751fd706ba`).
/// The tempo interpolation `FUN_0057a240` (assembly
/// `ev_37e02d82a642f10890faa5536842b798c48f0c003a0657247b08b975ad1f0333`)
/// returns the `1.0e9` sentinel once the closing node's ms is reached
/// (`ev_70fb2357952ce3dd3cc0dfe61e46a0d56ddc1833db3da904ef711ba11ea06e4a`),
/// draining the closing entry. The game tick `FUN_004ea8b0` routes
/// `+0x3c = 4` (read by `FUN_00570a50`) to `FUN_004eb0e0` (4016 `0xfb0`,
/// phase 7 via `FUN_00540110(7)`), and the state manager `FUN_00477990`
/// case 6 mounts `CStateResult` through `FUN_004c1730`
/// (`ev_9adb723ea06452412b53adb7c4cf2f7e43ee8aed2ba4bfc2ef399d2d70483519`).
/// Result entry `FUN_004c1b90` has no score-digit control writer (same
/// `ev_b175249e...` batch). The loader list closes at measure 3,
/// ms 6000, tick 576 for a three-measure chart at 120 BPM, and
/// `FUN_005702b0` writes `+0x884 = 0`
/// (`ev_4b65c383512f4a246a1589d13d6126eca22c8f1f8e82a21b57d32c268d967d89`),
/// so the guard paints the boundary: 5999 ms stays Playing and the
/// closing-node ms 6000 lands on Result; small frames paint no GDI
/// digits (shell presentational guard, ADR-0003). The ScreenGame
/// integration seam drives the live `paint_at` transition path with a
/// synthetic chart and loader-shaped measure list.
#[test]
fn finished_song_lands_on_result_without_invented_score_digits() {
    let tempo = TempoMap {
        base_bpm: 120.0,
        changes: Vec::new(),
        meters: Vec::new(),
        measure_ticks: vec![
            MeasureTick {
                measure: 0,
                ms: 0,
                tick: 0,
            },
            MeasureTick {
                measure: 1,
                ms: 2000,
                tick: 192,
            },
            MeasureTick {
                measure: 2,
                ms: 4000,
                tick: 384,
            },
            MeasureTick {
                measure: 3,
                ms: 6000,
                tick: 576,
            },
        ],
    };
    let mut game = ScreenGame::new();
    game.load_chart(vec![(2, 5000, 7)]);
    game.set_chart_tempo(tempo.clone());
    walk_to_playing(&mut game);
    game.strike_at(2, 5000);
    let mut still = vec![0u32; 70 * 60];
    game.paint_at(
        &mut Frame {
            buf: &mut still,
            w: 70,
            h: 60,
        },
        5_999,
    );
    assert_eq!(
        game.screen(),
        Screen::Playing,
        "the closing entry is still active before its 6000 ms node"
    );
    let buf = painted_game(&mut game, 70, 60, 6_000);
    assert_eq!(game.screen(), Screen::Result);
    assert_eq!(buf[0], result_background());
    // The invented (16,16) score anchor stays UNPAINTED (anchors
    // pending REA, docs/cresult-anchors.md).
    assert_ne!(buf[16 * 70 + 16], pack_xrgb(0xFF, 0xFF, 0xFF));
    assert!(!has_ink_near(&buf, pack_xrgb(0xFF, 0xFF, 0xFF)));
}

/// OPEN DEVIATION (unstaged shell fallback): exe song end is the
/// measure-tick list exhaustion scan `FUN_00577630` (`entry.tick` at `+8`
/// drained against `max(0, now_tick - +0x884)` from the `+0x4f0` tuples,
/// assembly `ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`)
/// -> sink event 10 -> game word `+0x3c = 4` (`FUN_0056e170` case 10,
/// `ev_b175249e849db61c10504a3a519936d6eea8b18c297049cd7f8184751fd706ba`);
/// Result entry `FUN_004c1b90`
/// (`ev_786be8d84142b6d5fe2d2be8e3a5675b16e98faeaef2d37ba81a58c0df4ec5bc`).
/// The list rule is ported for staged charts, but this walk calls
/// `load_chart` without `set_chart_tempo`, so its 7000 ms transition
/// explicitly still rides the shell legacy `last + 1500` fallback
/// (last note 5000 + 1500 = 6500 ms; OPEN shell-only fallback).
/// Next evidence step: stage loader `measure_ticks` timing through
/// `ScreenGame::set_chart_tempo` on this walk and re-pin the walk paint
/// ms to the closing node ms (then trace the live menu walk).
/// Seam: ScreenGame seam walk with a synthetic unstaged chart.
#[test]
fn menu_walks_full_session_to_results() {
    let mut game = ScreenGame::new();
    game.load_chart(vec![(2, 5000, 7)]);
    walk_to_playing(&mut game);
    game.strike_at(2, 5000);
    let mut buf = vec![0u32; 70 * 60];
    game.paint_at(
        &mut Frame {
            buf: &mut buf,
            w: 70,
            h: 60,
        },
        7000,
    );
    assert_eq!(game.screen(), Screen::Result);
}

/// Exe BACK sends empty `0xfb5` (4021) and RETRY sends empty `0xfaa`
/// (4010) (`FUN_004c2cf0`, VA `0x4c2cf0`,
/// ev_82c48cce5d0796e163b20717b57110f26e2846701623d243d83fe295cd1ad780); the 4022
/// answer installs Waiting. OPEN DEVIATION: the shell `menu_key`
/// Confirm/Back drive Result->Waiting/Room locally; the session bridge
/// owns the exe wire answer. Next evidence step: qualified 4021/4022
/// Result BACK frame pair. Live chain: main.rs::run_play ->
/// ScreenGame::menu_key -> enter_screen(Waiting/Room).
#[test]
fn result_retries_to_waiting_and_leaves_to_room() {
    let mut retry = ScreenGame::new();
    retry.load_chart(vec![(2, 5000, 7)]);
    walk_to_playing(&mut retry);
    retry.strike_at(2, 5000);
    let mut buf = vec![0u32; 70 * 60];
    retry.paint_at(
        &mut Frame {
            buf: &mut buf,
            w: 70,
            h: 60,
        },
        7000,
    );
    retry.menu_key(MenuKey::Confirm, true);
    assert_eq!(retry.screen(), Screen::Waiting);

    let mut leave = ScreenGame::new();
    leave.load_chart(vec![(2, 5000, 7)]);
    walk_to_playing(&mut leave);
    leave.strike_at(2, 5000);
    let mut buf = vec![0u32; 70 * 60];
    leave.paint_at(
        &mut Frame {
            buf: &mut buf,
            w: 70,
            h: 60,
        },
        7000,
    );
    leave.menu_key(MenuKey::Back, true);
    assert_eq!(leave.screen(), Screen::Room);
}

/// OPEN DEVIATION — Waiting menu Back to Room is ours-by-design (#735: no exe Waiting key handler). Next evidence step: static key table or ADR acceptance.
#[test]
fn waiting_backs_out_to_room_list() {
    // #735: menu-edge Back from Waiting is ours-by-design; the exe
    // statics find no Waiting scene key handler for that transition.
    // The staged BACK button is the pinned path (3005, #734) and is
    // guarded separately in `recomp2jam`.
    let mut game = ScreenGame::new();
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Waiting);
    game.menu_key(MenuKey::Back, true);
    assert_eq!(game.screen(), Screen::Room);
}

#[test]
fn loading_back_returns_to_waiting() {
    let mut game = ScreenGame::new();
    walk_to_loading(&mut game);
    game.menu_key(MenuKey::Back, true);
    assert_eq!(game.screen(), Screen::Waiting);
}

// OPEN DEVIATION: the splash (CStateAvi) ignores key-release input;
// this is a shell seam assertion not re-derived from exe statics.
// Next evidence step: trace the CStateAvi input/UI-message handler
// for key-up events. Seam: ScreenGame input seam.
#[test]
fn splash_ignores_key_release() {
    let mut game = ScreenGame::new();
    game.lane_key(0, false);
    assert_eq!(game.screen(), Screen::Avi);
}

#[test]
// OPEN: this negative assertion is not yet exe-pinned.
// next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
fn unfinished_chart_stays_in_playing() {
    let mut game = ScreenGame::new();
    game.load_chart(vec![(2, 5000, 7)]);
    walk_to_playing(&mut game);
    let buf = painted_game(&mut game, 70, 60, 4995);
    assert_eq!(game.screen(), Screen::Playing);
    assert_eq!(buf[0], playing_background());
}

// OPEN DEVIATION: the rejected transition list comes from
// docs/lifecycle.md, not from a fresh static read of the exe state
// table. Fresh Result entry reads: `FUN_004c1b90`
// (ev_82c48cce5d0796e163b20717b57110f26e2846701623d243d83fe295cd1ad780) and
// verdict fill `FUN_004c3120` (same batch). Next evidence step: trace
// the exe state-change call sites (state factory/exit commands) and
// re-pin every `can_enter` row. Seam: pure state-machine table.
/// OPEN DEVIATION: the rejected transition list comes from
/// `docs/lifecycle.md`, not from fresh exe state-change reads; the list
/// includes MyRoom/Lanking edges. Next evidence step: trace each exe
/// state-change call site and re-pin every `can_enter` row.
/// Seam: pure state-machine table.
#[test]
fn flow_rejects_jumps_the_client_never_makes() {
    let illegal = [
        (Screen::Avi, Screen::Playing),
        (Screen::Avi, Screen::Room),
        (Screen::Avi, Screen::Channel),
        (Screen::Avi, Screen::Lanking),
        (Screen::Channel, Screen::Playing),
        (Screen::Room, Screen::Loading),
        (Screen::Planet, Screen::Playing),
        (Screen::Planet, Screen::Waiting),
        (Screen::Lanking, Screen::Playing),
        (Screen::Lanking, Screen::Waiting),
        (Screen::Avi, Screen::Myroom),
        (Screen::Myroom, Screen::Playing),
        (Screen::Myroom, Screen::Waiting),
        (Screen::Avi, Screen::Shop),
        (Screen::Shop, Screen::Playing),
        (Screen::Shop, Screen::Waiting),
        (Screen::Avi, Screen::MusicShop),
        (Screen::MusicShop, Screen::Playing),
        (Screen::MusicShop, Screen::Waiting),
        (Screen::Loading, Screen::Result),
        (Screen::Playing, Screen::Waiting),
        (Screen::Result, Screen::Loading),
        (Screen::Result, Screen::Playing),
    ];
    for (from, to) in illegal {
        assert!(!can_enter(from, to), "{from:?} -> {to:?}");
    }
    let mut flow = ScreenFlow::new();
    assert!(flow.go(Screen::Playing).is_err());
    assert_eq!(flow.current(), Screen::Avi);
}

// OPEN DEVIATION: the allowed transition list comes from
// docs/lifecycle.md; the Focus-return exits (`0x5a4b90`) are
// offset-pinned in docs/pins, the rest are not re-derived here.
// Fresh Result entry/fill reads: `FUN_004c1b90`/`FUN_004c3120`
// (ev_82c48cce5d0796e163b20717b57110f26e2846701623d243d83fe295cd1ad780).
// Next evidence step: trace each exe state transition call site and
// re-pin every `can_enter` row. Seam: pure state-machine table.
#[test]
fn flow_allows_every_documented_edge() {
    let journey = [
        (Screen::Avi, Screen::Planet),
        (Screen::Planet, Screen::Channel),
        (Screen::Channel, Screen::Room),
        (Screen::Channel, Screen::Planet),
        (Screen::Room, Screen::Waiting),
        (Screen::Room, Screen::Channel),
        (Screen::Waiting, Screen::Loading),
        (Screen::Waiting, Screen::Room),
        (Screen::Loading, Screen::Playing),
        (Screen::Loading, Screen::Waiting),
        (Screen::Playing, Screen::Result),
        (Screen::Result, Screen::Waiting),
        (Screen::Result, Screen::Room),
    ];
    assert_eq!(journey.len(), 13);
    // (Planet→Channel once: boot board → dialog; Avi→Channel never:
    // launcher preselection is not a boot order.)
    for (from, to) in journey {
        assert!(can_enter(from, to), "{from:?} -> {to:?}");
    }
}

/// Staged-figure ink: one red pixel proving archive art sits behind
/// the live UI (a synthetic stand-in; real `.ojs` bytes stay out of
/// the repo).
fn staged_ink() -> u32 {
    pack_xrgb(255, 0, 0)
}

/// One decoded red pixel; colorkey white keeps the pixel opaque.
fn staged_figure() -> AvatarFigure {
    let mut figure = AvatarFigure::default();
    figure.push_layer(FigureLayer {
        image: Rgb555Image::decode(&[0x00, 0x7C], 1, 1).unwrap(),
        dx: 0,
        dy: 0,
        colorkey: 0xFFFF,
        covered: Vec::new(),
    });
    figure
}

/// Stage one full-canvas figure for a screen (mirrors the unbound
/// blocks: splash, channel, and loading cover the native canvas, so
/// the figure lands on the frame origin at any size).
fn stage_screen_art(game: &mut ScreenGame, screen: Screen, name: &str) {
    let placements = vec![ScenePlacement {
        role: PlacementRole::Single,
        id: "IDC_HARNESS".to_owned(),
        // Synthetic art harness is a non-control mounted layer: its
        // explicit setup-visible frame is record 0.
        code: 0x0010_0000,
        sprite: Some(name.to_owned()),
        rect: Rect {
            x: 0,
            y: 0,
            w: NATIVE_WIDTH,
            h: NATIVE_HEIGHT,
        },
    }];
    game.load_scene(
        screen,
        placements,
        HashMap::from([(name.to_owned(), staged_figure())]),
    );
}

/// Art-backed composition: the staged figure shows through, every
/// live UI ink paints on top, and the frame is never one flat fill.
fn assert_composed(buf: &[u32], ui_inks: &[u32]) {
    assert!(buf.contains(&staged_ink()));
    for ink in ui_inks {
        // Text inks antialias through the TTF: probe the near-ink
        // band instead of exact pixels.
        assert!(has_ink_near(buf, *ink));
    }
    assert!(buf.iter().any(|pixel| *pixel != buf[0]));
}

/// CONFIRMED: splash paints only through the bound scene staging. Evidence: ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8; seam: synthetic paint fixture.
#[test]
fn splash_paints_logo_through_scene_art_only() {
    // One staging path serves the splash: the bound `STATE_AVI`
    // record stages the logo through `load_scene`; no second splash
    // slot paints on top.
    let mut game = ScreenGame::new();
    stage_screen_art(&mut game, Screen::Avi, "O2mediaLogo.ojs");
    let buf = painted_game(&mut game, 32, 24, 0);
    assert_composed(&buf, &[]);
}

#[test]
fn channel_layers_list_over_staged_art() {
    let mut game = ScreenGame::new();
    game.set_channels(two_channels());
    stage_screen_art(&mut game, Screen::Channel, "Dialog_ChannelSelectBar.ojs");
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    assert_eq!(game.screen(), Screen::Channel);
    let buf = painted_game(&mut game, 64, 48, 0);
    // The staged select bar is the highlight: it paints at the
    // highlighted row's rect (scaled (216,row_top) ≈ (17,17)), the
    // live list inks on top, and the amber cursor stand-in is gone.
    assert_eq!(buf[17 * 64 + 17], staged_ink());
    assert_composed(&buf, &[pack_xrgb(0xFF, 0xFF, 0xFF)]);
    assert!(!buf.contains(&pack_xrgb(0xFF, 0xD0, 0x20)));
}

/// CONFIRMED — painter order: rows ink over staged sheet; `FUN_00492300`/`FUN_00495a80` (`ev_589c17fc…`). Seam: synthetic staged sheet.
#[test]
fn room_layers_rows_over_staged_art() {
    let mut game = ScreenGame::new();
    game.set_rooms(vec![room_row(false)]);
    stage_screen_art(&mut game, Screen::Room, "Room_List.ojs");
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Room);
    let buf = painted_game(&mut game, 64, 48, 0);
    assert_composed(
        &buf,
        &[pack_xrgb(0xFF, 0xFF, 0xFF), pack_xrgb(0xFF, 0xD0, 0x20)],
    );
}

#[test]
fn waiting_layers_seats_over_staged_art() {
    let mut game = ScreenGame::new();
    game.set_joined_room(seated_room());
    stage_screen_art(&mut game, Screen::Waiting, "Wait_TeamA.ojs");
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Waiting);
    let buf = painted_game(&mut game, 80, 64, 0);
    assert_composed(
        &buf,
        &[pack_xrgb(0xFF, 0xFF, 0xFF), pack_xrgb(0x30, 0xE0, 0x30)],
    );
}

#[test]
fn loading_layers_staged_art_without_the_open_bar() {
    let mut game = ScreenGame::new();
    stage_screen_art(&mut game, Screen::Loading, "MusicLoading.ojs");
    walk_to_loading(&mut game);
    let buf = painted_game(&mut game, 64, 48, 0);
    assert_composed(&buf, &[]);
    assert!(!buf.contains(&pack_xrgb(0x30, 0xB0, 0x30)));
}

// Evidence: lane note ink comes from the note bank per lane
// (`FUN_0056eca0`/`FUN_0056b730`, file `0x16eca0`/`0x16b730`),
// ev_9c00f0a8c386813a28300b4a959af54e611f5cb1f1a3d4035ffb1a5f5355207b.
// Seam: synthetic staged-figure composition test over the painter;
// the staged figure is a test-owned stand-in, not archive art.
#[test]
fn playing_layers_notes_over_staged_gauges() {
    let mut game = ScreenGame::new();
    game.load_chart(vec![(2, 1500, 7)]);
    stage_screen_art(&mut game, Screen::Playing, "Playing_Panel.ojs");
    walk_to_playing(&mut game);
    let buf = painted_game(&mut game, 70, 60, 1000);
    assert_composed(&buf, &[o2jam_shell::playing::lane_note_ink(2).core]);
}

/// Exe Result fill draws the staged background; GDI digits paint only
/// on the native canvas and the retired caption is gone
/// (`FUN_004c3120`, ev_82c48cce5d0796e163b20717b57110f26e2846701623d243d83fe295cd1ad780;
/// `FUN_004c38a0`, ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0).
/// OPEN: the retired (16,16) anchor negative is a shell presentational
/// guard; next evidence step: staged Result frame render compare.
/// Live chain: main.rs::run_play -> ScreenGame::paint_at -> paint_result_scene.
#[test]
fn result_layers_staged_art_without_invented_digits() {
    let mut game = ScreenGame::new();
    game.load_chart(vec![(2, 5000, 7)]);
    stage_screen_art(&mut game, Screen::Result, "Result_WinLose.ojs");
    walk_to_playing(&mut game);
    game.strike_at(2, 5000);
    let buf = painted_game(&mut game, 70, 60, 7000);
    assert_eq!(game.screen(), Screen::Result);
    assert_composed(&buf, &[]);
    // The invented (16,16) score anchor stays UNPAINTED over the
    // staged art (anchors pending REA, docs/cresult-anchors.md).
    assert_ne!(buf[16 * 70 + 16], pack_xrgb(0xFF, 0xFF, 0xFF));
    assert!(!has_ink_near(&buf, pack_xrgb(0xFF, 0xFF, 0xFF)));
}
