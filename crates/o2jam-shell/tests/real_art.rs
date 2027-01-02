//! Soak main scenes with genuine 7.55 archive art (local-only).
//!
//! Reads `install-root` archives read-only, stages each scene through
//! the State-keyed staging declaration (`stage_state`/`stage_dialog`)
//! plus `paint_scene_figures`, drives `ScreenGame` to that scene, and asserts
//! staged ink survives under the live UI ink. Skips (passes) when the
//! archives are absent. Never embeds asset bytes.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use o2jam_file::data_root::install_root;
use o2jam_file::{
    decode_control_text, find_opi_entry, opi_entry_body, parse_bnd, parse_control_list, parse_opi,
    Bnd,
};
use o2jam_net::{ChannelState, JoinedRoom, MemberRole, RoomListEntry, RoomMember, RoomSlot};
use o2jam_render::{pack_xrgb, rect_from_corners, Frame};
use o2jam_shell::avatar::{paint_placement_layer, AvatarFigure, PlacementRole, ScenePlacement};
use o2jam_shell::screens::paint::RESULT_WINLOSE_SPRITE;
use o2jam_shell::screens::side::{
    PlanetOptionTab, ROOM_BACK_BUTTON_CODE, ROOM_BACK_BUTTON_ID, ROOM_OPTION_BUTTON_CODE,
    ROOM_OPTION_BUTTON_ID,
};
use o2jam_shell::staging::{
    read_install_archives, stage_byname_sheet, stage_dialog, stage_state, Dialog, InstallArchives,
    StageContext, State, BYNAME_TABLE,
};
use o2jam_shell::InputSnapshot;
use o2jam_shell::{GameLoop, MenuKey, Screen, ScreenGame};

/// Probe frame dimensions (matches the `shots.rs` aspect).
const PROBE_W: usize = 400;
/// Probe frame height in pixels.
const PROBE_H: usize = 300;

/// Interface archive under `install-root` (Avi/Channel/Room/Waiting/Result).
const INTERFACE_ARCHIVE: &str = "O2Jam/Image/Interface1.opi";
/// Playing archive under `install-root` (Playing/Loading).
const PLAYING_ARCHIVE: &str = "O2Jam/Image/Playing1.opi";

/// `STATE_CHANNEL` names zero sprites (verified), so the soak stages
/// the code-mounted channel dialog art instead: the dialog body at
/// its record anchor plus the bnd-part figures — enter-button faces,
/// row bars, digit/count plates, scroll bodies — which the painter
/// mounts at their bnd-derived origins (see `docs/channel-fill.md`
/// "METHOD CORRECTION 2026-11-10"). The channel dialog opens OVER the
/// planet board (verified first screen, `docs/planet.md`), so the
/// soak stages the bound `State_Planet` block beneath the dialog art
/// too.
const CHANNEL_PROBE_W: usize = 800;
/// Native probe height for the channel soak (record anchors exact).
const CHANNEL_PROBE_H: usize = 600;
/// Small corner life gauge: the Playing bound window stages no decodable
/// art (shadows only, TBD subset), and the block's full-bleed backdrops
/// would blanket the highway, so the soak pins this gauge full-canvas.
/// Its native anchor sits at the frame corner, clear of the note lane.
const PLAYING_GAUGE_SPRITE: &str = "Avatar_Info_LifeGauge.ojs";

/// Live list text ink.
const WHITE_TEXT: u32 = pack_xrgb(0xFF, 0xFF, 0xFF);
/// Highlight cursor ink.
const AMBER_CURSOR: u32 = pack_xrgb(0xFF, 0xD0, 0x20);
/// OPEN loading progress-bar ink; absent from the exe's gate frames.
const OPEN_BAR_GREEN: u32 = pack_xrgb(0x30, 0xB0, 0x30);
/// Highway note ink of the lane the Playing soak charts a note on
/// (lane 2, a white lane in the shipped note art).
const LANE_NOTE_INK: u32 = o2jam_shell::playing::lane_note_ink(2).core;

/// Archive path under `install-root`.
fn archive_path(name: &str) -> PathBuf {
    install_root().join(name)
}

/// Archives read once per test (`None` per missing file means skip
/// the test).
fn install_archives() -> InstallArchives {
    read_install_archives(&install_root())
}

/// Distinct staged pixels painted alone on a blank frame.
fn staged_palette(
    placements: &[ScenePlacement],
    figures: &HashMap<String, AvatarFigure>,
) -> HashSet<u32> {
    let mut buf = vec![0u32; PROBE_W * PROBE_H];
    let mut frame = Frame {
        buf: &mut buf,
        w: PROBE_W,
        h: PROBE_H,
    };
    // Palette seam: collect every staged record (all layers) through
    // the explicit-layer painter. The live scene then paints its own
    // owner-selected records; checking that some staged ink survives
    // the live UI does not depend on the setup frame gate.
    for placed in placements {
        let Some(figure) = placed.sprite.as_deref().and_then(|name| figures.get(name)) else {
            continue;
        };
        for index in 0..figure.len() {
            paint_placement_layer(&mut frame, placed, figures, index, false, None);
        }
    }
    buf.into_iter().filter(|pixel| *pixel != 0).collect()
}

/// Staged ink survives the UI overlay, every UI ink paints, and the
/// frame is never one flat fill.
fn assert_composed(frame: &[u32], staged: &HashSet<u32>, ui_inks: &[u32], scene: &str) {
    assert!(!staged.is_empty(), "{scene}: no staged ink decoded");
    assert!(
        frame.iter().any(|pixel| staged.contains(pixel)),
        "{scene}: staged ink missing under UI"
    );
    for ink in ui_inks {
        assert!(frame.contains(ink), "{scene}: UI ink missing");
    }
    assert!(
        frame.iter().any(|pixel| *pixel != frame[0]),
        "{scene}: frame is one flat fill"
    );
}

/// Paint a driven game headlessly into a fresh buffer.
fn painted(game: &mut ScreenGame, now_ms: u64) -> Vec<u32> {
    let mut buf = vec![0u32; PROBE_W * PROBE_H];
    game.paint_at(
        &mut Frame {
            buf: &mut buf,
            w: PROBE_W,
            h: PROBE_H,
        },
        now_ms,
    );
    buf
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

/// One room row.
fn one_room() -> RoomListEntry {
    RoomListEntry {
        number: 3,
        state_code: 1,
        title: "Jam".to_owned(),
        has_password: false,
        music_id: 0,
        difficulty: 0,
        key_mode: 2,
        game_mode: 0,
        speed: 1,
        capacity: 8,
        user_count: 5,
        min_level: 0,
        max_level: 0,
        skills: vec![],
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
    game.with_audio(Box::new(o2jam_audio::NullBackend::new()), HashMap::new());
    game.set_loading_status(o2jam_shell::screens::paint::LoadingStatus {
        progress: 1.0,
        title: "First".to_owned(),
        artist: "Band".to_owned(),
    });
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Playing);
}

/// CONFIRMED: real STATE_AVI bound IDC_BACK_LOGO stages and paints the archive logo. Evidence: ev_557c792f6326dd3766b79ec0a98b06849d0076208fa34c8049b6127802dc3724; seam: install-data proof; bound pairing FUN_00548640; skips without install-root.
#[test]
fn avi_paints_real_logo_through_the_bound_record() {
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!(
            "SKIP avi_paints_real_logo_through_the_bound_record: avi: missing {}",
            path.display()
        );
        return;
    };
    let Some(art) = stage_state(&archive, State::Avi, StageContext::default()).art else {
        panic!("avi: STATE_AVI staged no figures");
    };
    let (placements, figures) = (art.placements, art.figures);
    assert!(
        placements.iter().any(|placed| placed.id == "IDC_BACK_LOGO"),
        "avi: the bound IDC_BACK_LOGO record stages the logo"
    );
    let staged = staged_palette(&placements, &figures);
    let logo_ink: HashSet<u32> = {
        let Some(logo) = figures.get("O2mediaLogo.ojs") else {
            panic!("avi: O2mediaLogo.ojs staged no figure");
        };
        let mut buf = vec![0u32; PROBE_W * PROBE_H];
        logo.paint(
            &mut Frame {
                buf: &mut buf,
                w: PROBE_W,
                h: PROBE_H,
            },
            0,
            0,
        );
        buf.into_iter().filter(|pixel| *pixel != 0).collect()
    };
    let mut game = ScreenGame::new();
    game.load_scene(Screen::Avi, placements, figures);
    let frame = painted(&mut game, 0);
    assert_composed(&frame, &staged, &[], "avi");
    assert!(
        frame.iter().any(|pixel| logo_ink.contains(pixel)),
        "avi: staged logo ink missing"
    );
}

// seam: archive-data soak over the real dialog and planet block; skips when
// install-root is absent. Exe board host `FUN_0048dd10` /
// `FUN_0048e280` (ev_ae34eeeb11bff29e0114ba5219cf0332c41693a3e7e32e7d96068ebdfe620d0c)
// and row child applier `FUN_00524750`
// (ev_4fbdafa05f3be9dbf424f40194caab189a0318bfb48e1bee418b7efd56b90e2c).
#[test]
fn channel_layers_list_over_real_dialog_art() {
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!(
            "SKIP channel_layers_list_over_real_dialog_art: channel: missing {}",
            path.display()
        );
        return;
    };
    // The channel dialog stages through the declaration (bound
    // `DIALOG_CHANNEL_INFO` bodies). The hover bar stays out: the exe
    // mounts it at the Dialog object, not from the table (OPEN), and
    // only the live window hand-stages it — without it the amber
    // cursor stand-in paints.
    let figures = stage_dialog(&archive, Dialog::ChannelInfo, StageContext::default())
        .art
        .map(|art| art.figures)
        .unwrap_or_default();
    assert!(
        !figures.is_empty(),
        "channel: dialog body staged no figures"
    );
    // Verified first screen (docs/planet.md, 2026-11-09): the channel
    // dialog opens OVER the planet board, so the soak stages the bound
    // State_Planet block (backdrop + emblems + promo + MENU bar)
    // beneath the dialog art, exactly like the shots walk.
    let Some(board) = stage_state(&archive, State::Planet, StageContext::default()).art else {
        panic!("channel: STATE_PLANET staged no board figures");
    };
    let (planet_placements, planet_figures) = (board.placements, board.figures);
    // Art-less baseline: same channels, both scene slots empty.
    let mut base_game = ScreenGame::new();
    base_game.set_channels(two_channels());
    base_game.load_scene(Screen::Channel, Vec::new(), HashMap::new());
    base_game.load_scene(Screen::Planet, Vec::new(), HashMap::new());
    base_game.menu_key(MenuKey::Back, true);
    base_game.click_planet(136, 88);
    let mut base = vec![0u32; CHANNEL_PROBE_W * CHANNEL_PROBE_H];
    base_game.paint_at(
        &mut Frame {
            buf: &mut base,
            w: CHANNEL_PROBE_W,
            h: CHANNEL_PROBE_H,
        },
        0,
    );
    // Dialog-only arm (no board staged): the strip below the 466-tall
    // body stays byte-identical to the art-less frame (pinned no-fill
    // corner, nothing beneath).
    let mut dialog_game = ScreenGame::new();
    dialog_game.set_channels(two_channels());
    dialog_game.load_scene(Screen::Channel, Vec::new(), figures.clone());
    dialog_game.load_scene(Screen::Planet, Vec::new(), HashMap::new());
    dialog_game.menu_key(MenuKey::Back, true);
    dialog_game.click_planet(136, 88);
    assert_eq!(dialog_game.screen(), Screen::Channel);
    let mut dialog_frame = vec![0u32; CHANNEL_PROBE_W * CHANNEL_PROBE_H];
    dialog_game.paint_at(
        &mut Frame {
            buf: &mut dialog_frame,
            w: CHANNEL_PROBE_W,
            h: CHANNEL_PROBE_H,
        },
        0,
    );
    // Board-only arm: the staged board alone explains the MENU bar band.
    let mut board_game = ScreenGame::new();
    board_game.set_channels(two_channels());
    board_game.load_scene(Screen::Channel, Vec::new(), HashMap::new());
    board_game.load_scene(Screen::Planet, planet_placements.clone(), planet_figures);
    board_game.menu_key(MenuKey::Back, true);
    board_game.click_planet(136, 88);
    let mut board_frame = vec![0u32; CHANNEL_PROBE_W * CHANNEL_PROBE_H];
    board_game.paint_at(
        &mut Frame {
            buf: &mut board_frame,
            w: CHANNEL_PROBE_W,
            h: CHANNEL_PROBE_H,
        },
        0,
    );
    // Full composition: board beneath the opaque dialog sheet.
    let mut game = ScreenGame::new();
    game.set_channels(two_channels());
    game.load_scene(Screen::Channel, Vec::new(), figures);
    game.load_scene(
        Screen::Planet,
        planet_placements,
        planet_figures_full(&archive),
    );
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    assert_eq!(game.screen(), Screen::Channel);
    let mut frame = vec![0u32; CHANNEL_PROBE_W * CHANNEL_PROBE_H];
    game.paint_at(
        &mut Frame {
            buf: &mut frame,
            w: CHANNEL_PROBE_W,
            h: CHANNEL_PROBE_H,
        },
        0,
    );
    // Staged dialog ink survives under the live list ink; the frame
    // is never one flat fill.
    assert!(
        frame.iter().any(|&px| px != frame[0]),
        "channel: frame is one flat fill"
    );
    for ink in [WHITE_TEXT, AMBER_CURSOR] {
        assert!(frame.contains(&ink), "channel: UI ink {ink:#x} missing");
    }
    // Reference-measured mount proof: every pixel the dialog-only
    // stage changes against the art-less baseline sits inside the
    // mounted 800x466 dialog body (record anchor (0,0)); nothing
    // paints at or below native y466 without board art, and some new
    // ink lands inside the measured panel core (x185-615, y150-464).
    let mut inside_core = false;
    for (index, (&now, &before)) in dialog_frame.iter().zip(base.iter()).enumerate() {
        if now == before {
            continue;
        }
        let x = index % CHANNEL_PROBE_W;
        let y = index / CHANNEL_PROBE_W;
        assert!(
            y < 466,
            "channel: staged ink below the dialog body at ({x},{y})"
        );
        if (185..=615).contains(&x) && (150..=464).contains(&y) {
            inside_core = true;
        }
    }
    assert!(
        inside_core,
        "channel: no staged ink inside the measured panel core"
    );
    // No-fill corner rule without board art: the strip below the body
    // stays byte-identical to the art-less frame.
    for index in 466 * CHANNEL_PROBE_W..dialog_frame.len() {
        assert_eq!(
            dialog_frame[index], base[index],
            "channel: fill below the body without board art"
        );
    }
    // Layered rule with board art: every strip pixel that differs from
    // the art-less frame must equal the board-only paint (the MENU bar
    // band is board ink, not invented fill), and the board inks the
    // strip at all — it stays visible beneath the dialog sheet.
    let mut strip_diff = false;
    for index in 466 * CHANNEL_PROBE_W..frame.len() {
        if frame[index] == base[index] {
            continue;
        }
        strip_diff = true;
        assert_eq!(
            frame[index], board_frame[index],
            "channel: strip ink unexplained by the board at pixel {index}"
        );
    }
    assert!(
        strip_diff,
        "channel: staged board inked nothing in the MENU bar strip"
    );
}

/// Stage the full planet board figures for the layered channel soak:
/// the bound `State_Planet` block art (backdrop + emblems + promo +
/// MENU bar) the channel dialog opens over (`docs/planet.md`).
fn planet_figures_full(archive: &[u8]) -> HashMap<String, AvatarFigure> {
    stage_state(archive, State::Planet, StageContext::default())
        .art
        .map_or_else(HashMap::new, |art| art.figures)
}

// seam: archive-data staged-art composition, skips without install-root.
// Exe `FUN_0048dd10` disables `0x19201005/06` via `FUN_00409bf0(0)` and
// `FUN_0048e280` records the emblem family before the channel dialog
// (ev_ae34eeeb11bff29e0114ba5219cf0332c41693a3e7e32e7d96068ebdfe620d0c).
#[test]
fn planet_layers_staged_art_under_the_live_cursor() {
    // The bound planet block stages behind the live chrome: a FREE
    // click stays unbound (P0), a HARD click records the pick AND
    // reopens the channel dialog (player-report corroborated,
    // per-emblem verification pending — docs/planet.md); back on the
    // board the amber cursor stand-in plus the staged button art all
    // ink the frame.
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!(
            "SKIP planet_layers_staged_art_under_the_live_cursor: planet: missing {}",
            path.display()
        );
        return;
    };
    let Some(art) = stage_state(&archive, State::Planet, StageContext::default()).art else {
        panic!("planet: STATE_PLANET staged no figures");
    };
    let (placements, figures) = (art.placements, art.figures);
    let staged = staged_palette(&placements, &figures);
    let mut game = ScreenGame::new();
    game.load_scene(Screen::Planet, placements, figures);
    game.menu_key(MenuKey::Back, true);
    assert_eq!(game.screen(), Screen::Planet, "boot → bare board");
    game.click_planet(614 + 49, 32 + 56);
    assert_eq!(
        game.planet_selection(),
        None,
        "planet: FREE click must stay unbound (P0)"
    );
    game.click_planet(510 + 49, 32 + 56);
    assert_eq!(
        game.planet_selection(),
        None,
        "planet: DRUM click must stay unbound (P0)"
    );
    assert_eq!(
        game.screen(),
        Screen::Planet,
        "unbound clicks stay on the board"
    );
    game.click_planet(313 + 73, 32 + 56);
    assert_eq!(
        game.planet_selection(),
        Some(o2jam_shell::screens::side::PlanetBand::Hard)
    );
    assert_eq!(
        game.screen(),
        Screen::Channel,
        "planet: lit emblem reopens the channel dialog"
    );
    assert!(game.enter_screen(Screen::Planet), "dialog X → board");
    let frame = painted(&mut game, 0);
    assert_composed(&frame, &staged, &[AMBER_CURSOR], "planet");
}

// OPEN DEVIATION: ADR-0003 no-archive fallback card presentation; no exe
// static paint path. Next evidence step: native staged frame without art.
#[test]
fn planet_without_art_keeps_the_flat_card() {
    // No staged art: the caller's flat-card fallback paints (the
    // scene painter is never invoked), and a click still records
    // the pick through the pinned rects.
    let mut game = ScreenGame::new();
    game.menu_key(MenuKey::Back, true);
    assert_eq!(game.screen(), Screen::Planet);
    game.click_planet(206 + 49, 32 + 56);
    assert_eq!(
        game.planet_selection(),
        Some(o2jam_shell::screens::side::PlanetBand::Normal)
    );
    let frame = painted(&mut game, 0);
    assert!(
        frame.iter().any(|&px| px != frame[0]),
        "planet: flat card painted nothing"
    );
}

/// CONFIRMED — `FUN_00492300` clears/binds row bodies after the sheet; `ev_589c17fc…`. Seam: real `STATE_ROOM` art layers, archive-gated.
#[test]
fn room_layers_rows_over_bound_room_art() {
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!(
            "SKIP room_layers_rows_over_bound_room_art: room: missing {}",
            path.display()
        );
        return;
    };
    let Some(art) = stage_state(&archive, State::Room, StageContext::default()).art else {
        panic!("room: STATE_ROOM staged no figures");
    };
    let (placements, figures) = (art.placements, art.figures);
    let staged = staged_palette(&placements, &figures);
    let mut game = ScreenGame::new();
    game.set_rooms(vec![one_room()]);
    game.load_scene(Screen::Room, placements, figures);
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Room);
    let frame = painted(&mut game, 0);
    assert_composed(&frame, &staged, &[WHITE_TEXT, AMBER_CURSOR], "room");
}

/// CONFIRMED — `FUN_0050fcc0` lift + `FUN_0050ee50` track-origin thumb layout; `ev_460d6e0e…`. Seam: shipped sheet parse, archive-gated.
#[test]
fn room_chat_thumb_lifts_from_the_staged_sheet() {
    // The sheet stages the strip as the exe arranges it: the track pair
    // `+0xa8` is the 18x89 `IDC_BUTTON_SROOM_SCROLLRANGE` entry and the
    // thumb `+0x98` the 18x18 `Room_Scroll_Bar.ojs` `SET` child, both
    // authored on the composite's own (1,19). The exe keeps the sheet's
    // thumb size, lays the rect from the track origin, and moves it by
    // `trunc(thumb pixel * pixels per row)` (`FUN_0050ee50`, VA
    // `0x50ee50`, file `0x10ee50`, ev
    // `ev_18b8c6b7fcf832e1e079afa6f5e3a32c1b5bf60813b98b4084cdd6d62d1521e6`);
    // the thumb pixel is the store's lift `range - (rows - offset)`
    // (store `FUN_0050fcc0`, VA `0x50fcc0`, file `0x10fcc0`, ev
    // `ev_e5315bfabefc02c4b089467b96df7a9a7f1d34e61c8a3adbda98ab5b94729fb4`).
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!(
            "SKIP room_chat_thumb_lifts_from_the_staged_sheet: missing {}",
            path.display()
        );
        return;
    };
    let Some(art) = stage_state(&archive, State::Room, StageContext::default()).art else {
        panic!("room thumb: STATE_ROOM staged no art");
    };
    let mut game = ScreenGame::new();
    game.load_scene(Screen::Room, art.placements, art.figures);
    game.set_rooms(vec![one_room()]);
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Room);
    assert_eq!(
        game.chat_thumb_rect(Screen::Room),
        Some(o2jam_render::Rect {
            x: 592,
            y: 447,
            w: 18,
            h: 18
        }),
        "an empty list has no range above its page, so the thumb rests on the track origin"
    );
    for index in 0..12 {
        game.push_lobby_user_message(
            o2jam_shell::screens::game::LobbyChat::Room,
            &o2jam_net::rooms::MainRoomUserMessage {
                sender: format!("peer{index}"),
                content: b"line".to_vec(),
            },
        );
    }
    assert_eq!(
        game.chat_thumb_rect(Screen::Room),
        Some(o2jam_render::Rect {
            x: 592,
            y: 518,
            w: 18,
            h: 18
        }),
        "twelve rows put the thumb on the track bottom: 447 + trunc(5 * 71 / 5)"
    );
}

/// CONFIRMED — seam: shipped `Interface1.opi` `.bnd` data gives BACK id/rect `711,569,83,24`; code `0x13200002` (`ev_3f99aeb2…`). Archive-gated.
#[test]
fn room_stages_pinned_back_button() {
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!(
            "SKIP room_stages_pinned_back_button: room back: missing {}",
            path.display()
        );
        return;
    };
    let Some(art) = stage_state(&archive, State::Room, StageContext::default()).art else {
        panic!("room back: STATE_ROOM staged no art");
    };
    let Some(placed) = art
        .placements
        .iter()
        .find(|placed| placed.code == ROOM_BACK_BUTTON_CODE)
    else {
        panic!("room back: IDC_BUTTON_SROOM_BACK missing from staged STATE_ROOM");
    };
    assert_eq!(placed.id, ROOM_BACK_BUTTON_ID);
    assert_eq!((placed.rect.x, placed.rect.y), (711, 569));
    assert_eq!((placed.rect.w, placed.rect.h), (83, 24));
}

/// CONFIRMED — seam: shipped `.bnd` data gives OPTION id/rect `727,1,60,32`; code `0x1320000b` opens options via type 6 (`ev_3f99aeb2…`). Archive-gated.
#[test]
fn room_stages_pinned_option_button() {
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!(
            "SKIP room_stages_pinned_option_button: room option: missing {}",
            path.display()
        );
        return;
    };
    let Some(art) = stage_state(&archive, State::Room, StageContext::default()).art else {
        panic!("room option: STATE_ROOM staged no art");
    };
    let Some(placed) = art
        .placements
        .iter()
        .find(|placed| placed.code == ROOM_OPTION_BUTTON_CODE)
    else {
        panic!("room option: IDC_BUTTON_SROOM_OPTION missing from staged STATE_ROOM");
    };
    assert_eq!(placed.id, ROOM_OPTION_BUTTON_ID);
    assert_eq!((placed.rect.x, placed.rect.y), (727, 1));
    assert_eq!((placed.rect.w, placed.rect.h), (60, 32));
}

#[test]
fn waiting_layers_seats_over_bound_waiting_art() {
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!(
            "SKIP waiting_layers_seats_over_bound_waiting_art: waiting: missing {}",
            path.display()
        );
        return;
    };
    let Some(art) = stage_state(&archive, State::Waiting, StageContext::default()).art else {
        panic!("waiting: STATE_WAITING staged no figures");
    };
    let (placements, figures) = (art.placements, art.figures);
    let staged = staged_palette(&placements, &figures);
    let ready = placements
        .iter()
        .find(|placed| placed.code == 0x1650_0030 && placed.id == "IDC_BUTTON_SWAIT_EXTEND1")
        .expect("seat 0 stages the Wait_ReadyText clone");
    let ready_figure = figures
        .get("Wait_ReadyText.ojs")
        .expect("Wait_ReadyText.ojs stages");
    let ready_layer = ready_figure.layer(0).expect("ready plate layer 0");
    let ready_sprite = ready_layer.image.view();
    let mut ready_counts = HashMap::new();
    for &word in ready_sprite.pixels {
        if word != ready_layer.colorkey {
            *ready_counts.entry(word).or_insert(0usize) += 1;
        }
    }
    let (&ready_word, _) = ready_counts
        .iter()
        .max_by_key(|(_, count)| **count)
        .expect("ready plate has an opaque pixel");
    let ready_index = ready_sprite
        .pixels
        .iter()
        .position(|pixel| *pixel == ready_word)
        .expect("ready word in sprite");
    let (ready_px, ready_py) = (ready_index % ready_sprite.w, ready_index / ready_sprite.w);
    let (ready_r, ready_g, ready_b) = o2jam_file::rgb555_to_rgb888(ready_word);
    let expected_ready_ink = pack_xrgb(ready_r, ready_g, ready_b);
    let ready_rect = o2jam_render::scale_rect_to_frame(&ready.rect, PROBE_W, PROBE_H);
    let ready_x =
        usize::try_from(ready_rect.x + ready_layer.dx + ready_px as i32).expect("ready x fits");
    let ready_y =
        usize::try_from(ready_rect.y + ready_layer.dy + ready_py as i32).expect("ready y fits");

    let mut game = ScreenGame::new();
    game.set_joined_room(seated_room());
    game.load_scene(Screen::Waiting, placements, figures);
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Waiting);
    let frame = painted(&mut game, 0);
    assert_composed(&frame, &staged, &[WHITE_TEXT], "waiting");
    assert_eq!(
        frame[ready_y * PROBE_W + ready_x],
        expected_ready_ink,
        "ready seat paints the staged Wait_ReadyText.ojs child frame"
    );
}

/// #343: the shipped `State_Waiting.ojs` carries a plain eight-card
/// record and a VS record. At a normal base-ready room the exe selects
/// the plain record and leaves the select overlay unpainted; only a
/// Challenger role selects the VS record and arms the popup.
#[test]
fn waiting_real_art_selects_one_backdrop_record_per_role() {
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!("SKIP waiting_real_art_selects_one_backdrop_record_per_role: waiting backdrop: missing {}", path.display());
        return;
    };
    let art = stage_state(&archive, State::Waiting, StageContext::default())
        .art
        .expect("waiting: STATE_WAITING staged no art");
    let backdrop = art
        .figures
        .get("State_Waiting.ojs")
        .expect("waiting: backdrop sheet staged");
    assert!(backdrop.layer(1).is_some(), "the VS record is in the sheet");
    assert!(
        art.placements
            .iter()
            .any(|placed| placed.code == 0x1650_0074),
        "the select popup control pairs with the bnd"
    );
    let mut game = ScreenGame::new();
    game.set_joined_room(seated_room());
    game.load_scene(Screen::Waiting, art.placements, art.figures);
    for screen in [
        Screen::Planet,
        Screen::Channel,
        Screen::Room,
        Screen::Waiting,
    ] {
        assert!(game.enter_screen(screen), "walk to {screen:?}");
    }
    let base = painted(&mut game, 0);
    game.set_waiting_member_role(MemberRole::Challenger);
    let challenger = painted(&mut game, 100);
    // Probe frames are half native resolution (400x300).
    let card = 50 * PROBE_W + 50;
    assert_ne!(
        base[card], challenger[card],
        "seat-card backing follows role"
    );
    let popup_ink =
        (105..140).any(|y| (90..220).any(|x| base[y * PROBE_W + x] != challenger[y * PROBE_W + x]));
    assert!(popup_ink, "popup overlay follows Challenger role");
}

/// Bottom edge (native px) of the Waiting scene's top button band:
/// every chrome button fully inside this band belongs to the top row
/// (the seat parents at y 55 with h 150 reach far below it).
const WAITING_TOP_BAND_BOTTOM: i32 = 120;

#[test]
fn waiting_top_buttons_sit_on_their_own_block_rects() {
    // Install-guarded (ticket #57, follow-up to #40): every top-band
    // chrome button of the staged STATE_WAITING scene (block decl
    // `0x63`, `State_Waiting.bnd`) must pair with its `.bnd` rect by
    // the code-ordinal rule — re-derived here from an independent
    // ControlList + bind parse, not from the staging output — must
    // equal that rect exactly, and must overlap no other top button.
    // This is the per-button no-overlap lock of the #40
    // template-at-origin family: a clone inheriting a template origin
    // or a pairing slip lands here as a wrong rect or an overlap.
    // Skips when install-root is absent.
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!("SKIP waiting_top_buttons_sit_on_their_own_block_rects: waiting top buttons: missing {}", path.display());
        return;
    };
    // Independent oracle: parse the ControlList and the bind section
    // straight from the archive, pair entries with rects through the
    // shared exe-verified rule, and index the expected rect by code.
    let entries = o2jam_file::parse_opi(&archive).expect("Interface1.opi parses");
    let list_entry = o2jam_file::find_opi_entry(&entries, "ControlList_Interface.txt")
        .expect("ControlList_Interface.txt entry exists");
    let list_body = o2jam_file::opi_entry_body(&archive, list_entry).expect("list body in bounds");
    let list_text = o2jam_file::decode_control_text(list_body).expect("list text decodes");
    let list = o2jam_file::parse_control_list(&list_text).expect("control list parses");
    let block = o2jam_shell::avatar::scene_block(&list, "STATE_WAITING").expect("block exists");
    let bind_name = block
        .bound_file
        .clone()
        .expect("STATE_WAITING carries its BOUND line");
    let bind_entry = o2jam_file::find_opi_entry(&entries, &bind_name).expect("bind entry exists");
    let bind_body = o2jam_file::opi_entry_body(&archive, bind_entry).expect("bind body in bounds");
    let bind = o2jam_file::parse_bnd(bind_body).expect("bind parses");
    let expected: HashMap<u32, o2jam_render::Rect> =
        o2jam_file::pair_entries_with_rects(block, &bind)
            .into_iter()
            .filter_map(|placed| {
                placed.rect.map(|corners| {
                    (
                        placed.entry.code,
                        o2jam_render::Rect {
                            x: corners.x1 as i32,
                            y: corners.y1 as i32,
                            w: corners.x2 - corners.x1,
                            h: corners.y2 - corners.y1,
                        },
                    )
                })
            })
            .collect();
    // The staging under test.
    let Some(art) = stage_state(&archive, State::Waiting, StageContext::default()).art else {
        panic!("waiting top buttons: STATE_WAITING staged no art");
    };
    let top_buttons: Vec<&ScenePlacement> = art
        .placements
        .iter()
        .filter(|placed| {
            placed.role == PlacementRole::Single
                && placed.id.starts_with("IDC_BUTTON_SWAIT")
                && placed.rect.y + placed.rect.h as i32 <= WAITING_TOP_BAND_BOTTOM
        })
        .collect();
    assert!(
        top_buttons.len() >= 8,
        "the top band stages the chrome button row (team buttons plus scroll/change-title)"
    );
    for placed in &top_buttons {
        let want = expected
            .get(&placed.code)
            .unwrap_or_else(|| panic!("{} pairs with a .bnd rect", placed.id));
        assert_eq!(
            &placed.rect, want,
            "{} sits on its own State_Waiting.bnd rect",
            placed.id
        );
    }
    // Per-button no-overlap: no two top-band buttons share a pixel.
    for (index, a) in top_buttons.iter().enumerate() {
        for b in &top_buttons[index + 1..] {
            let overlap_x =
                a.rect.x < b.rect.x + b.rect.w as i32 && b.rect.x < a.rect.x + a.rect.w as i32;
            let overlap_y =
                a.rect.y < b.rect.y + b.rect.h as i32 && b.rect.y < a.rect.y + a.rect.h as i32;
            assert!(
                !(overlap_x && overlap_y),
                "top buttons {} and {} overlap",
                a.id,
                b.id
            );
        }
    }
}

// seam: archive-data soak; skips without install-root. Exe `FUN_004e47a0`
// mounts `MusicLoading.ojs` only when the song load returns 0
// (ev_c834cc87ec88e94b3ff6b22e51156e68b2b17f75817b4637bf7a8a518b3af640);
// no open-bar control exists in the gate chain.
#[test]
fn loading_layers_real_art_without_the_open_bar() {
    let path = archive_path(PLAYING_ARCHIVE);
    let Some(archive) = install_archives().playing else {
        println!(
            "SKIP loading_layers_real_art_without_the_open_bar: loading: missing {}",
            path.display()
        );
        return;
    };
    let Some(art) = stage_state(&archive, State::Loading, StageContext::default()).art else {
        panic!("loading: MusicLoading.ojs staged no figures");
    };
    let (placements, figures) = (art.placements, art.figures);
    let staged = staged_palette(&placements, &figures);
    let mut game = ScreenGame::new();
    game.load_scene(Screen::Loading, placements, figures);
    walk_to_loading(&mut game);
    let frame = painted(&mut game, 0);
    assert_composed(&frame, &staged, &[], "loading");
    assert!(
        !frame.contains(&OPEN_BAR_GREEN),
        "loading: OPEN progress bar must stay unpainted"
    );
}

// Evidence: exe string `0x643864` `Playing1.opi` is referenced from the
// archive open path (`FUN_0040a5e0`/`FUN_00410f40`), not a Playing-state
// call site (ev_543bd6190c6f6f68931e82834bbcd91f59a656e3f33bc347ad8e856ec55c84bc);
// `FUN_004ed650` (file `0xed650`) creates the bound Playing controls
// including `BpPoint_Left_bar.ojs` and `Normal_TimeBar.ojs`
// (ev_da4f4cc21bc03c7e034696d90764709700c880856d2364163c1ab37ba6230b5e).
// Seam: data-gated soak over the real archive; skips cleanly when
// install-root is absent (CI).
#[test]
fn playing_layers_notes_over_bound_gauges() {
    let path = archive_path(PLAYING_ARCHIVE);
    let Some(archive) = install_archives().playing else {
        println!(
            "SKIP playing_layers_notes_over_bound_gauges: playing: missing {}",
            path.display()
        );
        return;
    };
    // The Playing subset stages through the room mode of a fresh
    // game (7-key solo): the venue, the selected note background,
    // and the gauge family, including the corner life gauge.
    let probe = ScreenGame::new();
    let ctx = StageContext {
        arena_stage: Some(probe.arena_stage()),
        key_mode: probe.room_key_mode(),
        team_play: probe.room_team_play(),
    };
    let Some(art) = stage_state(&archive, State::Playing, ctx).art else {
        panic!("playing: STATE_PLAYING staged no figures");
    };
    let (placements, figures) = (art.placements, art.figures);
    assert!(
        figures.contains_key(PLAYING_GAUGE_SPRITE),
        "playing: gauge sprite decoded nothing"
    );
    let staged = staged_palette(&placements, &figures);
    let mut game = ScreenGame::new();
    game.load_chart(vec![(2, 1500, 7)]);
    game.load_scene(Screen::Playing, placements, figures);
    walk_to_playing(&mut game);
    let frame = painted(&mut game, 1000);
    assert_composed(&frame, &staged, &[LANE_NOTE_INK], "playing");
}

/// Exe Result builder loads `StateResult_Top.ojs`, `StateResult_Bottom.ojs`,
/// `Result_WinLose.ojs`, `Result_NumFont_Blue.ojs`, `PointNum.ojs`
/// (`FUN_004c2390`, VA `0x4c2390` / file `0xc2390`,
/// ev_82c48cce5d0796e163b20717b57110f26e2846701623d243d83fe295cd1ad780); the
/// top-panel GDI numbers paint over the staged art (`FUN_004c38a0`,
/// ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0).
/// Live chain: main.rs::run_play -> stage_live_scenes -> stage_state(Result)
/// -> ScreenGame::paint_at -> paint_result_scene.
#[test]
fn result_layers_digits_over_bound_result_art() {
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!(
            "SKIP result_layers_digits_over_bound_result_art: result: missing {}",
            path.display()
        );
        return;
    };
    let Some(art) = stage_state(&archive, State::Result, StageContext::default()).art else {
        panic!("result: STATE_RESULT staged no figures");
    };
    let (placements, figures) = (art.placements, art.figures);
    assert!(
        figures.contains_key(RESULT_WINLOSE_SPRITE),
        "result: verdict banner stages through the declaration"
    );
    let staged = staged_palette(&placements, &figures);
    let mut game = ScreenGame::new();
    game.load_chart(vec![(2, 5000, 7)]);
    game.load_scene(Screen::Result, placements, figures);
    walk_to_playing(&mut game);
    game.strike_at(2, 5000);
    let frame = painted(&mut game, 7000);
    assert_eq!(game.screen(), Screen::Result);
    assert_composed(&frame, &staged, &[WHITE_TEXT], "result");
}

/// One Playing-archive sheet parsed by name (`None` skips the caller
/// when the archives are absent; a present archive missing the entry
/// fails loudly — the census pins all four names).
fn playing_sheet(name: &str) -> Option<Bnd> {
    let path = archive_path(PLAYING_ARCHIVE);
    let archive = install_archives().playing?;
    let entries = parse_opi(&archive).unwrap();
    let entry = find_opi_entry(&entries, name)
        .unwrap_or_else(|| panic!("playing: {name} missing from {}", path.display()));
    let body = opi_entry_body(&archive, entry).unwrap();
    Some(parse_bnd(body).unwrap_or_else(|err| panic!("playing: {name} parses: {err:?}")))
}

/// The network sheet parses its 19 exit-path rects (#165): the exe
/// loads `State_Playing_network.bnd` literally by name (`FUN_004e5d90`
/// file `0xe5d90`; ev_da4f4cc21bc03c7e034696d90764709700c880856d2364163c1ab37ba6230b5e,
/// string `0x64b080` in ev_543bd6190c6f6f68931e82834bbcd91f59a656e3f33bc347ad8e856ec55c84bc),
/// and `paint.rs` pins record 18 to the Winner/Challenger exit-path
/// placement. The 19 rect values are archive data, not exe statics.
/// Seam: pure archive parser; skips cleanly when install-root is absent.
#[test]
fn playing_network_sheet_parses_nineteen_exit_path_rects() {
    let Some(bind) = playing_sheet("State_Playing_network.bnd") else {
        println!(
            "SKIP playing_network_sheet_parses_nineteen_exit_path_rects: playing network: missing {}",
            archive_path(PLAYING_ARCHIVE).display()
        );
        return;
    };
    assert_eq!(bind.rects.len(), 19, "network sheet keeps its 19 rects");
    let winner = &bind.rects[17];
    assert_eq!(
        (winner.x1, winner.y1, winner.x2, winner.y2),
        (265, 472, 389, 482),
        "network record 18 stays the Winner_image exit-path placement"
    );
    let challenger = &bind.rects[18];
    assert_eq!(
        (challenger.x1, challenger.y1, challenger.x2, challenger.y2),
        (410, 472, 534, 482),
        "network record 19 stays the Challenger_image exit-path placement"
    );
}

/// The avatar-info sheet parses its 10 member-gauge rects (#165):
/// the exe loads `Avatar_Info.bnd` literally by name (`FUN_004da630`
/// file `0xda630` calls `FUN_00548450` with string `0x64ab9c`;
/// ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8,
/// ev_543bd6190c6f6f68931e82834bbcd91f59a656e3f33bc347ad8e856ec55c84bc).
/// The ten rect values are archive data, not exe statics.
/// Seam: pure archive parser; skips cleanly when install-root is absent.
#[test]
fn avatar_info_sheet_parses_ten_gauge_rects() {
    let Some(bind) = playing_sheet("Avatar_Info.bnd") else {
        println!(
            "SKIP avatar_info_sheet_parses_ten_gauge_rects: avatar info: missing {}",
            archive_path(PLAYING_ARCHIVE).display()
        );
        return;
    };
    assert_eq!(bind.rects.len(), 10, "avatar-info sheet keeps its 10 rects");
}

/// The seat-map sheet parses its 8 avatar-seat rects (#165): the exe
/// loads `Map_Avatar.bnd` literally by name (`FUN_004da630` file
/// `0xda630` calls `FUN_00548450` with string `0x64abac`;
/// ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8,
/// ev_543bd6190c6f6f68931e82834bbcd91f59a656e3f33bc347ad8e856ec55c84bc),
/// and `playing.rs` pins rect 0 to the solo seat box the reference
/// photo verifies. The eight rect values are archive data.
/// Seam: pure archive parser; skips cleanly when install-root is absent.
#[test]
fn map_avatar_sheet_parses_eight_seat_rects() {
    let Some(bind) = playing_sheet("Map_Avatar.bnd") else {
        println!(
            "SKIP map_avatar_sheet_parses_eight_seat_rects: map avatar: missing {}",
            archive_path(PLAYING_ARCHIVE).display()
        );
        return;
    };
    assert_eq!(bind.rects.len(), 8, "seat-map sheet keeps its 8 rects");
    let seat = &bind.rects[0];
    assert_eq!(
        (seat.x1, seat.y1, seat.x2, seat.y2),
        (307, 161, 607, 461),
        "seat-map rect 0 stays the solo avatar seat box"
    );
}

/// One by-name sheet stages exactly its parsed `.bnd` rects (#166):
/// the declaration names the literal file, the arm parses it through
/// the existing `parse_bnd` path, and each placement carries its
/// file-order rect verbatim — no `ControlList` block pairs it, and
/// no block names a body, so no figure stages (paint wiring rides a
/// later ticket).
fn assert_byname_sheet_stages_parsed_rects(bind_file: &str, expected: usize) {
    let Some(archive) = install_archives().playing else {
        println!(
            "skip by-name staging: missing {}",
            archive_path(PLAYING_ARCHIVE).display()
        );
        return;
    };
    let bind = playing_sheet(bind_file)
        .unwrap_or_else(|| panic!("playing: {bind_file} parses before it stages"));
    assert_eq!(
        bind.rects.len(),
        expected,
        "{bind_file}: keeps its parsed rect count"
    );
    let row = BYNAME_TABLE
        .iter()
        .find(|row| row.bind_file == bind_file)
        .unwrap_or_else(|| panic!("playing: {bind_file} has a by-name row"));
    let report = stage_byname_sheet(&archive, row);
    assert!(report.misses.is_empty(), "{bind_file}: stages with no miss");
    let art = report
        .art
        .unwrap_or_else(|| panic!("{bind_file}: stages by name"));
    assert_eq!(
        art.placements.len(),
        bind.rects.len(),
        "{bind_file}: one placement per parsed rect"
    );
    for (placed, corners) in art.placements.iter().zip(bind.rects.iter()) {
        assert_eq!(
            placed.rect,
            rect_from_corners(corners.x1, corners.y1, corners.x2, corners.y2),
            "{bind_file}: staged placement keeps its parsed rect"
        );
    }
    assert!(
        art.figures.is_empty(),
        "{bind_file}: no block names a body, so no figure stages"
    );
}

/// The network sheet stages its 19 exit-path rects by name (#166):
/// the exe loads `State_Playing_network.bnd` literally (`FUN_004e5d90`
/// file `0xe5d90`; ev_da4f4cc21bc03c7e034696d90764709700c880856d2364163c1ab37ba6230b5e,
/// string `0x64b080` ev_543bd6190c6f6f68931e82834bbcd91f59a656e3f33bc347ad8e856ec55c84bc),
/// so the by-name row stages the file's own contents beside the
/// Playing scene.
/// Seam: archive stager over the real file; skips when archives are absent.
#[test]
fn playing_network_sheet_stages_nineteen_rects_by_name() {
    assert_byname_sheet_stages_parsed_rects("State_Playing_network.bnd", 19);
}

/// The avatar-info sheet stages its 10 member-gauge rects by name
/// (#166): the exe loads `Avatar_Info.bnd` literally (`FUN_004da630`
/// string `0x64ab9c`; ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8,
/// ev_543bd6190c6f6f68931e82834bbcd91f59a656e3f33bc347ad8e856ec55c84bc),
/// so the by-name row stages the file's own contents beside the
/// Playing scene.
/// Seam: archive stager over the real file; skips when archives are absent.
#[test]
fn avatar_info_sheet_stages_ten_rects_by_name() {
    assert_byname_sheet_stages_parsed_rects("Avatar_Info.bnd", 10);
}

/// The seat-map sheet stages its 8 avatar-seat rects by name (#166):
/// the exe loads `Map_Avatar.bnd` literally (`FUN_004da630` string
/// `0x64abac`; ev_279769408486819b70f02ed4154f9a468c0c6e136a086f432b3b466f8ea01dc8,
/// ev_543bd6190c6f6f68931e82834bbcd91f59a656e3f33bc347ad8e856ec55c84bc),
/// so the by-name row stages the file's own contents beside the
/// Playing scene.
/// Seam: archive stager over the real file; skips when archives are absent.
#[test]
fn map_avatar_sheet_stages_eight_rects_by_name() {
    assert_byname_sheet_stages_parsed_rects("Map_Avatar.bnd", 8);
}

/// The Playing list mounts only the solo sheet (#165):
/// `ControlList_Playing.txt` declares exactly one block
/// (`STATE_PLAYING` -> `State_Playing.bnd`), so the trio above has no
/// `BOUND` row for `resolve_bound_row` to consume, the negative
/// evidence (ADR-0009) behind the missing table rows. The block
/// count and bound name are archive data (the exe reads the block's
/// bound sheet pointer at `+0x18` in `FUN_004ed650`,
/// ev_da4f4cc21bc03c7e034696d90764709700c880856d2364163c1ab37ba6230b5e).
/// Seam: pure archive parser; skips cleanly when install-root is absent.
#[test]
fn playing_control_list_mounts_only_the_solo_sheet() {
    let path = archive_path(PLAYING_ARCHIVE);
    let Some(archive) = install_archives().playing else {
        println!(
            "SKIP playing_control_list_mounts_only_the_solo_sheet: playing list: missing {}",
            path.display()
        );
        return;
    };
    let entries = parse_opi(&archive).unwrap();
    let entry = find_opi_entry(&entries, "ControlList_Playing.txt")
        .unwrap_or_else(|| panic!("playing: list missing from {}", path.display()));
    let body = opi_entry_body(&archive, entry).unwrap();
    let text = decode_control_text(body).unwrap();
    let list = parse_control_list(&text).unwrap();
    assert_eq!(list.blocks.len(), 1, "playing list keeps its single block");
    assert_eq!(list.blocks[0].name, "STATE_PLAYING");
    assert_eq!(
        list.blocks[0].bound_file.as_deref(),
        Some("State_Playing.bnd"),
        "the lone block still binds the solo sheet"
    );
}

/// #303 live-chain guard: the master emblem is the seat-template
/// `BOSSMARK` control (`0x1650002F`, `Wait_BossMark.ojs`) paired by
/// code ordinal to `State_Waiting.bnd`. Its rest image must ink the
/// room creator's seat only — not a duplicate of that seat in the
/// peer list. Geometry comes from an independent ControlList/bind
/// parse; the frame is driven through `ScreenGame` from boot walk.
#[test]
fn master_emblem_stages_only_on_the_creator_seat_with_real_art() {
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!("SKIP master_emblem_stages_only_on_the_creator_seat_with_real_art: master emblem: missing {}", path.display());
        return;
    };
    let entries = parse_opi(&archive).expect("Interface1.opi parses");
    let list_entry = find_opi_entry(&entries, "ControlList_Interface.txt").unwrap();
    let list_body = opi_entry_body(&archive, list_entry).unwrap();
    let list = parse_control_list(&decode_control_text(list_body).unwrap()).unwrap();
    let block = o2jam_shell::avatar::scene_block(&list, "STATE_WAITING").unwrap();
    let bind_name = block.bound_file.clone().unwrap();
    let bind_entry = find_opi_entry(&entries, &bind_name).unwrap();
    let bind = parse_bnd(opi_entry_body(&archive, bind_entry).unwrap()).unwrap();
    let paired: HashMap<u32, o2jam_render::Rect> =
        o2jam_file::pair_entries_with_rects(block, &bind)
            .into_iter()
            .filter_map(|placed| {
                placed.rect.map(|c| {
                    (
                        placed.entry.code,
                        o2jam_render::Rect {
                            x: c.x1 as i32,
                            y: c.y1 as i32,
                            w: c.x2 - c.x1,
                            h: c.y2 - c.y1,
                        },
                    )
                })
            })
            .collect();
    const BOSS_CODE: u32 = 0x1650_002F;
    const FIRST_SEAT_CODE: u32 = 0x1601_5022;
    let boss = paired
        .get(&BOSS_CODE)
        .expect("BOSSMARK pairs with a bnd rect");
    let first_seat = paired
        .get(&FIRST_SEAT_CODE)
        .expect("EXTEND1 pairs with a bnd rect");
    let art = stage_state(&archive, State::Waiting, StageContext::default())
        .art
        .expect("waiting art staged");
    let staged = art
        .placements
        .iter()
        .find(|placed| {
            placed.code == BOSS_CODE && placed.role == o2jam_shell::avatar::PlacementRole::Clone
        })
        .expect("BOSSMARK clone staged");
    assert_eq!(
        staged.rect.x,
        first_seat.x + boss.x,
        "staged rect uses the bound seat origin"
    );
    let figure = art.figures.get("Wait_BossMark.ojs").expect("boss figure");
    let layer = figure.layer(0).expect("master emblem image");
    let sprite = layer.image.view();
    // The most common opaque word is the star body (not its dark
    // outline), so the sample survives the half-resolution probe.
    let mut counts = HashMap::new();
    for &word in sprite.pixels {
        if word != layer.colorkey {
            *counts.entry(word).or_insert(0usize) += 1;
        }
    }
    let (&word, _) = counts
        .iter()
        .filter(|(word, count)| {
            let (r, g, b) = o2jam_file::rgb555_to_rgb888(**word);
            **count >= 5 && r > 200 && g > 220 && b < 80
        })
        .max_by_key(|(_, count)| **count)
        .expect("emblem has a gold star body");
    let index = sprite
        .pixels
        .iter()
        .position(|pixel| *pixel == word)
        .expect("dominant word is in the sprite");
    let (px, py) = (index % sprite.w, index / sprite.w);
    let (r, g, b) = o2jam_file::rgb555_to_rgb888(word);
    let star_ink = pack_xrgb(r, g, b);
    let ink_at_seat = |game: &mut ScreenGame, seat: usize| {
        let parent = paired
            .get(&(FIRST_SEAT_CODE + seat as u32))
            .unwrap_or_else(|| panic!("seat {seat} pairs with a bnd rect"));
        let rect = o2jam_render::Rect {
            x: parent.x + boss.x,
            y: parent.y + boss.y,
            w: boss.w,
            h: boss.h,
        };
        let scaled = o2jam_render::scale_rect_to_frame(&rect, PROBE_W, PROBE_H);
        let (x, y) = (
            usize::try_from(scaled.x + layer.dx + px as i32).unwrap(),
            usize::try_from(scaled.y + layer.dy + py as i32).unwrap(),
        );
        painted(game, 0)[y * PROBE_W + x]
    };

    let mut host = seated_room();
    host.member_id = 0;
    host.slots.push(RoomSlot {
        index: 1,
        state_code: 1,
        member: None,
    });
    host.slots[1].member = Some(RoomMember {
        nickname: "guest".to_owned(),
        master: false,
        ..host.slots[0].member.clone().unwrap()
    });
    let mut game = ScreenGame::new();
    game.set_joined_room(host);
    game.load_scene(Screen::Waiting, art.placements.clone(), art.figures.clone());
    for screen in [
        Screen::Planet,
        Screen::Channel,
        Screen::Room,
        Screen::Waiting,
    ] {
        assert!(game.enter_screen(screen), "walk to {screen:?}");
    }
    assert_eq!(
        ink_at_seat(&mut game, 0),
        star_ink,
        "creator's seat shows the bound emblem"
    );
    assert_ne!(
        ink_at_seat(&mut game, 1),
        star_ink,
        "no duplicate emblem on the next seat"
    );

    let mut guest = seated_room();
    guest.member_id = 1;
    guest.slots.push(RoomSlot {
        index: 1,
        state_code: 1,
        member: None,
    });
    guest.slots[1].member = Some(RoomMember {
        nickname: "guest".to_owned(),
        master: false,
        ..guest.slots[0].member.clone().unwrap()
    });
    game.set_joined_room(guest);
    assert_eq!(
        ink_at_seat(&mut game, 0),
        star_ink,
        "guest sees the emblem on slot 0, the master peer"
    );
    assert_ne!(
        ink_at_seat(&mut game, 1),
        star_ink,
        "guest's own slot 1 has no master emblem"
    );
}

/// OPEN DEVIATION: real sound-slider step repaints the bar right cap in place. Evidence: ev_4476627852d6d23450c687636c84cc51b9f2562f8ea4a7c8f88ea12674d8787b; next evidence step: next evidence step: rendered diff against the 7.55 options frame for the real bar cap (#916); seam: install-data art staging proof.
#[test]
fn sound_slider_step_repaints_the_real_bar_fill_without_moving_the_record() {
    // Real 7.55 bytes (skips when install-root is hidden): the #713
    // capture pinned `Option_Sound_BGMusicBar.ojs` rec0 as a static
    // record at (283,179) whose right fill cap shortens. Drive the
    // staged sheet through the live gear -> click_sound_tab -> painter
    // chain and compare that band across one Down/Up pair.
    let path = archive_path(INTERFACE_ARCHIVE);
    let Some(archive) = install_archives().interface else {
        println!("SKIP sound_slider_step_repaints_the_real_bar_fill_without_moving_the_record: sound bar repaint: missing {}", path.display());
        return;
    };
    let art = stage_dialog(&archive, Dialog::PlanetOptionSound, StageContext::default())
        .art
        .expect("sound sheet stages with real bytes");
    let mut game = ScreenGame::new();
    game.load_planet_option_tab(PlanetOptionTab::Sound, art.placements, art.figures);
    // Hermetic settings: the real install-root option.ini is MUTABLE (an
    // owner playtest saves slider positions there), so a known value
    // needs a temp profile - never the live file (flake: 143 != 255
    // after an attended session saved its sliders, 2026-11-21).
    let temp_root = std::env::temp_dir().join(format!("recomp2jam-slider-{}", std::process::id()));
    std::fs::create_dir_all(&temp_root).expect("temp profile root");
    std::fs::write(temp_root.join("option.ini"), "[Sound]\nBGMusic=255\n").expect("temp ini");
    game.load_options(&temp_root);
    game.menu_key(MenuKey::Back, true);
    game.click_planet(729, 580);
    assert_eq!(game.planet_option_tab(), PlanetOptionTab::Sound);

    let bar_band = |game: &mut ScreenGame| {
        let mut buf = vec![0u32; CHANNEL_PROBE_W * CHANNEL_PROBE_H];
        game.paint_at(
            &mut Frame {
                buf: &mut buf,
                w: CHANNEL_PROBE_W,
                h: CHANNEL_PROBE_H,
            },
            0,
        );
        let mut band = Vec::with_capacity(10 * 240);
        for y in 179..189 {
            for x in 283..523 {
                band.push(buf[y * CHANNEL_PROBE_W + x]);
            }
        }
        band
    };
    let full = bar_band(&mut game);
    assert_eq!(game.options().bgm_music(), 255);
    // First Down arrow `.bnd` rect (49,159) + the capture's (220,43)
    // click offset — never the art anchor (217,42).
    // The last four art columns are already baked into the sheet, so
    // the first 4-unit step paints no visible delta (#713 null result).
    // Two steps cross into the bar's distinct right cap.
    for _ in 0..2 {
        game.ingest_snapshot(&InputSnapshot::click_at(269, 202));
    }
    assert_eq!(game.options().bgm_music(), 247, "each exe step is 4");
    let lowered = bar_band(&mut game);
    let changed = lowered
        .iter()
        .zip(&full)
        .filter(|(after, before)| after != before)
        .count();
    assert!(
        changed > 0,
        "two steps must change the real bar's right cap"
    );
    for _ in 0..2 {
        game.ingest_snapshot(&InputSnapshot::click_at(466, 202));
    }
    let restored = bar_band(&mut game);
    assert!(
        restored == full,
        "the Up arrow restores the same bar pixels ({} changed)",
        restored.iter().zip(&full).filter(|(a, b)| a != b).count()
    );
}
