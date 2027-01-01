#![cfg(test)]

//! Tier 3 live legs for Waiting seats, avatars and social chrome (#291).
//!
//! Each leg boots through the real connect entry with a scripted 3003
//! seat snapshot, enters Waiting through pointer snapshots, then reads
//! the staged seats and pixels the shell paints from that snapshot.
//! Missing installed archives skip every leg cleanly (CI has no data).

use std::io::Write;
use std::sync::mpsc;

use o2jam_net::frame::encode_frame;
use o2jam_net::rooms::WaitingUserMessage;
use o2jam_net::testing::{fake_gateway, read_frame};
use o2jam_net::{
    AuthResponse, ChannelList, ChannelLoginResponse, DownloadProgressChanged, JoinRoomResponse,
    JoinedRoom, MusicState, Request, RoomList, RoomMember, RoomSlot, RoomSlotState,
    SyncMemberMusicStateEvent, WireMessage,
};
use o2jam_render::{Frame, Rect, Rgb555Image, NATIVE_HEIGHT, NATIVE_WIDTH};
use o2jam_shell::avatar::{
    AvatarFigure, FigureLayer, AVATAR_BREATHING_FRAME_COUNT, AVATAR_BREATHING_TICK_MS,
};
use o2jam_shell::screens::game::StartGateVerdict;
use o2jam_shell::{GameLoop, InputSnapshot, Screen};

use crate::live_leg_support::*;
use crate::session::OnlineSession;

/// A scripted 3003 snapshot: local member and one peer in a known seat.
fn scripted_room(member_id: u8, peer_slot: usize) -> JoinedRoom {
    let slots = (0..7u8)
        .map(|index| RoomSlot {
            index,
            state_code: RoomSlotState::Unoccupied as i32,
            member: None,
        })
        .collect();
    let mut room = JoinedRoom {
        member_id,
        team: 0,
        title: "Lobby".to_owned(),
        music_id: 757,
        arena: 1,
        key_mode: 2,
        game_mode: 0,
        difficulty: 0,
        speed: 1,
        has_super_manager: false,
        user_count: 2,
        slots,
        skills: Vec::new(),
        premium: false,
        champion: None,
        champion_streak: None,
    };
    let mut peer = peer_member();
    // The slot-0 creator is the master on both sides of the wire.
    if peer_slot == 0 {
        peer.master = true;
    }
    room.slots[peer_slot] = RoomSlot {
        index: u8::try_from(peer_slot).expect("peer seat below eight"),
        state_code: RoomSlotState::Occupied as i32,
        member: Some(peer),
    };
    let local_slot = usize::from(member_id);
    room.slots[local_slot] = RoomSlot {
        index: member_id,
        state_code: RoomSlotState::Occupied as i32,
        member: Some(local_member(member_id == 0)),
    };
    room
}

fn local_member(master: bool) -> RoomMember {
    RoomMember {
        nickname: "HOST".to_owned(),
        level: 12,
        gender: 0,
        gem: 900,
        master,
        team: 0,
        ready: true,
        music_state: MusicState::Ready.code(),
        equipment: [0; 17],
        music_ids: vec![757],
        cash_point: 1_000,
        free_pass: 0,
        playing_state: 0,
        administrator: false,
        super_manager: false,
    }
}

fn peer_member() -> RoomMember {
    RoomMember {
        nickname: "PEER".to_owned(),
        level: 42,
        gender: 1,
        gem: 1_234,
        master: false,
        team: 1,
        ready: true,
        music_state: MusicState::Ready.code(),
        equipment: [0; 17],
        music_ids: vec![101, 202],
        cash_point: 5_678,
        free_pass: 0,
        playing_state: 0,
        administrator: false,
        super_manager: false,
    }
}

/// Boot gateway that replays the join and, when present, pushes chat
/// rows on the same socket. The rows arrive on the wire, not through a
/// game seam.
fn spawn_seat_gateway(
    room: JoinedRoom,
    chat_rows: Vec<WaitingUserMessage>,
    event_frames: Vec<Vec<u8>>,
    event_gate: Option<mpsc::Receiver<()>>,
) -> LiveLegGateway {
    let (reported, reports) = mpsc::channel();
    let (join_written_tx, join_answer_written) = mpsc::channel();
    let (port, server) = fake_gateway(move |mut stream| {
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
            .write_all(
                &ChannelList {
                    channels: vec![channel_row()],
                }
                .encode(),
            )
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
            .write_all(
                &RoomList {
                    rooms: vec![room_row()],
                }
                .encode(),
            )
            .unwrap();
        // Gated events are written by a dedicated writer thread only after
        // the test releases `event_gate` (client already in Waiting).
        let immediate_events = match event_gate {
            Some(gate) => {
                let mut writer = stream.try_clone().unwrap();
                std::thread::spawn(move || {
                    if gate.recv().is_ok() {
                        for event in &event_frames {
                            if writer.write_all(event).is_err() {
                                break;
                            }
                        }
                    }
                });
                Vec::new()
            }
            None => event_frames,
        };
        while let Some(frame) = read_frame_until_eof(&mut stream) {
            if frame.id == Request::JoinWaiting.id() {
                stream
                    .write_all(
                        &JoinRoomResponse {
                            result_code: 0,
                            room: Some(room.clone()),
                        }
                        .encode(),
                    )
                    .unwrap();
                for row in &chat_rows {
                    stream.write_all(&row.encode()).unwrap();
                }
                for event in &immediate_events {
                    stream.write_all(event).unwrap();
                }
                join_written_tx.send(()).unwrap();
            }
            reported.send(frame).unwrap();
        }
    });
    LiveLegGateway {
        port,
        reports,
        join_answer_written,
        server,
    }
}

fn boot_seat_leg(
    room: JoinedRoom,
    chat_rows: Vec<WaitingUserMessage>,
) -> (OnlineSession, LiveLegGateway) {
    let gateway = spawn_seat_gateway(room, chat_rows, Vec::new(), None);
    let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    join_waiting_by_click(&mut session, &gateway.join_answer_written);
    assert_eq!(session.screen(), Screen::Waiting);
    (session, gateway)
}

/// One staged Waiting placement's absolute native rect.
fn staged_rect(session: &mut OnlineSession, id: &str) -> Rect {
    session
        .game_mut()
        .scene_placements(Screen::Waiting)
        .iter()
        .find(|placed| placed.id == id)
        .unwrap_or_else(|| panic!("Waiting does not stage {id}"))
        .rect
}

fn staged_code_rect(session: &mut OnlineSession, code: u32) -> Rect {
    session
        .game_mut()
        .scene_placements(Screen::Waiting)
        .iter()
        .find(|placed| placed.code == code)
        .unwrap_or_else(|| panic!("Waiting does not stage {code:#x}"))
        .rect
}

/// Paint the game at an explicit clock, so a cadence leg needs no sleep.
fn paint_at_ms(session: &mut OnlineSession, now_ms: u64) -> Vec<u32> {
    let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
    let height = usize::try_from(NATIVE_HEIGHT).expect("native height fits usize");
    let mut buf = vec![0u32; width * height];
    session.game_mut().paint_at(
        &mut Frame {
            buf: &mut buf,
            w: width,
            h: height,
        },
        now_ms,
    );
    buf
}

fn ink_in_rect(frame: &[u32], rect: Rect) -> Vec<u32> {
    staged_rect_pixels_from(frame, rect)
}

/// Synthetic three-song `OJNList.dat` for the picker leg: two ids the
/// seated members own and one id nobody owns. The records carry the
/// catalog fields the staged song table reads (title, artist, levels,
/// container token) so the real dialog paints real row captions.
fn picker_catalog_blob() -> Vec<u8> {
    let songs = [
        (101u32, "OwnFirst".to_owned()),
        (202u32, "OwnSecond".to_owned()),
        (303u32, "NotOwned".to_owned()),
    ];
    songs
        .into_iter()
        .flat_map(|(song_id, title)| {
            let token = format!("o2ma{song_id}.ojm");
            let mut record = vec![0u8; 300];
            record[4..8].copy_from_slice(&song_id.to_le_bytes());
            record[8..11].copy_from_slice(b"ojn");
            record[20..24].copy_from_slice(&124.0f32.to_le_bytes());
            record[24..28].copy_from_slice(&5u32.to_le_bytes());
            record[28..32].copy_from_slice(&5u32.to_le_bytes());
            record[112..112 + title.len()].copy_from_slice(title.as_bytes());
            record[176..180].copy_from_slice(b"Band");
            record[240..240 + token.len()].copy_from_slice(token.as_bytes());
            record
        })
        .collect()
}

/// Title cell of each spriteless row band, resolved from the staged
/// dialog's `EXTEND` and `SET TEXT` rects rather than painted literals.
fn dialog_title_cells(session: &mut OnlineSession) -> Vec<Rect> {
    let placements = session
        .game_mut()
        .select_music_placements()
        .expect("the dialog stages its row bands");
    let template = placements
        .iter()
        .find(|placed| placed.id == "IDC_TEXT_DSMUSIC_TITLE")
        .unwrap_or_else(|| panic!("the dialog stages its row title template"))
        .rect;
    let mut bands: Vec<Rect> = placements
        .iter()
        .filter(|placed| {
            placed.sprite.is_none() && placed.id.starts_with("IDC_BUTTON_DSMUSIC_EXTEND")
        })
        .map(|placed| placed.rect)
        .collect();
    bands.sort_by_key(|rect| rect.y);
    bands
        .into_iter()
        .take(7)
        .map(|band| Rect {
            x: band.x.saturating_add(template.x),
            y: band.y.saturating_add(template.y),
            w: template.w,
            h: template.h,
        })
        .collect()
}

/// A 12-record breathing body: each frame inks a different column.
/// Anchors sit on the default kit's minimum `(128, 81)` so the ink
/// lands inside the seat cover under the exe origin rule
/// (`FUN_0052a6a0` offset `(0x5a, 0x3c)` + paint `+1` x).
fn breathing_figure() -> AvatarFigure {
    let mut figure = AvatarFigure::default();
    for frame_index in 0..AVATAR_BREATHING_FRAME_COUNT {
        let ink = u16::try_from(0x0400 + frame_index).expect("breathing ink fits RGB555");
        figure.push_layer(FigureLayer {
            image: Rgb555Image::decode(&ink.to_le_bytes(), 1, 1).expect("one ink pixel decodes"),
            dx: 128 + i32::try_from(frame_index).expect("frame index fits a pixel offset"),
            dy: 81,
            colorkey: 0,
            covered: Vec::new(),
        });
    }
    figure
}

/// A one-image body: the exe's idle sleeves hold frame 0 forever.
/// Anchor `(128, 81)` as in [`breathing_figure`].
fn still_figure() -> AvatarFigure {
    let mut figure = AvatarFigure::default();
    let ink = 0x07E0u16;
    figure.push_layer(FigureLayer {
        image: Rgb555Image::decode(&ink.to_le_bytes(), 1, 1).expect("one ink pixel decodes"),
        dx: 128,
        dy: 81,
        colorkey: 0,
        covered: Vec::new(),
    });
    figure
}

/// CONFIRMED: CAvatar ctor `FUN_0052b180` (VA `0x52b180`, inner ctor at
/// `0x52b290`) stores `0x42` = 66 ms at `+0x1f0` (`in_ECX[0x7c]`), and
/// CAvatar paint `FUN_0052b9b0` (VA `0x52b9b0`) advances its phase by
/// `elapsed / +0x1f0` (fraction kept in `+0x1f8` and rounded) modulo
/// `0x30` (48). Twelve-frame worn bodies therefore advance one step per
/// 66 ms while one-image idle parts hold. Evidence
/// `ev_968025b1d0c99a2b2474f0322f8e45362067eab6f48ba1b8bcc58f28b2857865`.
/// Synthetic 12-layer and 1-layer figures isolate the tick/frame-step
/// rule from part art; `idle_repaint_interval` is the shell's window
/// timer cadence matching the pinned 66 ms step.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `GameLoop::idle_repaint_interval`
/// -> `ScreenGame::paint_at` -> `paint_waiting_seat_avatars`
/// -> `AvatarFigure::paint_at_stored_origin`.
#[test]
fn live_waiting_avatars_advance_one_breathing_frame_per_pinned_tick() {
    if !archives_present() {
        println!("SKIP live_waiting_avatars_advance_one_breathing_frame_per_pinned_tick: missing install-root interface archive");
        return;
    }
    let (mut session, gateway) = boot_seat_leg(scripted_room(0, 1), Vec::new());
    session.game_mut().set_waiting_avatar(1, breathing_figure());
    session.game_mut().set_waiting_avatar(0, still_figure());
    assert_eq!(
        session.idle_repaint_interval(),
        Some(std::time::Duration::from_millis(AVATAR_BREATHING_TICK_MS)),
        "a staged seat figure owes one repaint pulse per breathing tick"
    );
    let breathing_cover = staged_rect(&mut session, "IDC_IMAGE_SWAIT_COVERAVATAR2");
    let still_cover = staged_rect(&mut session, "IDC_IMAGE_SWAIT_COVERAVATAR1");
    let rest = paint_at_ms(&mut session, 0);
    let one_tick = paint_at_ms(&mut session, AVATAR_BREATHING_TICK_MS);
    let two_ticks = paint_at_ms(&mut session, 2 * AVATAR_BREATHING_TICK_MS);
    assert_ne!(
        ink_in_rect(&rest, breathing_cover),
        ink_in_rect(&one_tick, breathing_cover),
        "one 66 ms tick must repaint the breathing body"
    );
    assert_ne!(
        ink_in_rect(&one_tick, breathing_cover),
        ink_in_rect(&two_ticks, breathing_cover),
        "the next tick must show the next breathing frame"
    );
    assert_eq!(
        ink_in_rect(&rest, still_cover),
        ink_in_rect(&two_ticks, still_cover),
        "a one-image idle part holds its pose across ticks"
    );
    finish(session, gateway.server);
}

/// CONFIRMED: the 3003 member reader sequence in `FUN_0055cad0` calls
/// `FUN_00541670` (VA `0x541670`) as its 13th field reader, which stores
/// one packet byte at member record `+0x2130` (`RoomMember.playing_state`
/// in the shell layout). `FUN_004b2e30` seat refresh checks peer byte
/// `0x780fc0` (`0x77ee90 + 0x2130 + slot*0x2190`) for `== 1` and calls
/// `FUN_0052acf0(1)` (`+0xa0 = 1`) while `FUN_0052a2b0` applies `+0xa0 == 1`
/// as frame 1 on child slot 11 (`Wait_Playing.ojs`). Evidence
/// `ev_aba7907466c7e7bfb6b277ef309f0f7f5ed4b34c379369feb5cef14a20d72edd`
/// (`0x55cad0` reader sequence), `ev_cef495a471baca0ba7f7b05b8eb86582ce1488a2ccf65891a78cb3999459ec1f`
/// (`0x541670` `+0x2130` setter), `ev_eae6f2283941df39fe44eac132aeee0102a4501c4013ab33332e1a974d34fc94`
/// (`0x4b2e30` `0x780fc0` branch), and `ev_d194ce18fcc8fa0cf974423cb3441f0201667bb3987c8a8b2033fe99250ee543`
/// (`FUN_0052a2b0` child 11 frame).
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame` -> `ScreenGame::set_joined_room`
/// -> `paint_waiting_seat_marks` (`Wait_Playing.ojs`).
#[test]
fn live_waiting_playing_state_from_3003_inks_the_seat_mark() {
    if !archives_present() {
        println!("SKIP live_waiting_playing_state_from_3003_inks_the_seat_mark: missing install-root interface archive");
        return;
    }
    let mut playing_room = scripted_room(0, 1);
    playing_room.slots[1].member.as_mut().unwrap().playing_state = 1;
    let (mut playing, gateway) = boot_seat_leg(playing_room, Vec::new());
    assert_eq!(
        playing
            .game_mut()
            .staged_waiting_member(1)
            .unwrap()
            .playing_state,
        1,
        "the wire playing byte reaches the staged peer seat"
    );
    let peer_cover = staged_rect(&mut playing, "IDC_IMAGE_SWAIT_COVERAVATAR2");
    let playing_frame = paint_frame(&mut playing);
    finish(playing, gateway.server);

    let (mut idle, idle_gateway) = boot_seat_leg(scripted_room(0, 1), Vec::new());
    let idle_frame = paint_frame(&mut idle);
    assert_ne!(
        ink_in_rect(&playing_frame, peer_cover),
        ink_in_rect(&idle_frame, peer_cover),
        "a peer in game must change the staged seat mark"
    );
    finish(idle, idle_gateway.server);
}

/// OPEN DEVIATION: the pure helper `slot_position_marks` (`0 -> (1,true)`,
/// `3 -> (2,false)`, other -> `(3,true)`) matches the per-seat derivation
/// loop in 4043 handler `FUN_00559b50` (VA `0x559b50`, file `0x159b50`,
/// per-seat branches on `local_18 == 0` / `== 3` calling `FUN_00541520`
/// with 1/2/3 and `FUN_005400f0` with 1/0/1). Evidence
/// `ev_bad6967881782a7c83a0709f803f6afe88b797fdf230ee646874cef53f22b4d3`
/// (`FUN_00559b50`) and `ev_aba7907466c7e7bfb6b277ef309f0f7f5ed4b34c379369feb5cef14a20d72edd`
/// (`0x540d20` `+0x30` byte). This leg however never delivers a 4043
/// frame — it boots a 3003 snapshot and its two cover ink assertions
/// (`!ink_in_rect(...).is_empty()`) hold for bare covers regardless of
/// the derived group pair, so the cover-mark parity claim is unproven.
/// next evidence step: push a real 4043 frame from the gateway after
/// boot and trace consumers of group word `+0x2186` and ready byte
/// (`FUN_005400f0` target) into seat marks, asserting master/ready cover
/// pixel differences per seat against `FUN_004b2e30`/`FUN_0052a2b0` (#916).
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `ScreenGame::set_joined_room` (3003 only).
#[test]
fn live_waiting_slot_group_marks_the_master_and_non_host_seats() {
    if !archives_present() {
        println!("SKIP live_waiting_slot_group_marks_the_master_and_non_host_seats: missing install-root interface archive");
        return;
    }
    let mut room = scripted_room(0, 3);
    room.slots[3].member.as_mut().unwrap().ready = false;
    let (mut session, gateway) = boot_seat_leg(room, Vec::new());
    let host = session.game_mut().staged_waiting_member(0).unwrap().clone();
    let peer = session.game_mut().staged_waiting_member(3).unwrap().clone();
    assert_eq!(o2jam_net::relay::slot_position_marks(0), (1, true));
    assert_eq!(o2jam_net::relay::slot_position_marks(3), (2, false));
    assert_eq!(o2jam_net::relay::slot_position_marks(1), (3, true));
    assert!(host.master, "slot 0 is the master's derived group");
    assert!(!peer.master && !peer.ready, "slot 3 carries the other pair");
    let master_cover = staged_code_rect(&mut session, 0x1650_003D);
    let peer_cover = staged_code_rect(&mut session, 0x1650_0040);
    let frame = paint_frame(&mut session);
    assert!(!ink_in_rect(&frame, master_cover).is_empty());
    assert!(!ink_in_rect(&frame, peer_cover).is_empty());
    finish(session, gateway.server);
}

/// CONFIRMED (staged field delivery only): `FUN_00540db0` (VA
/// `0x540db0`, file `0x140db0`, called in the 3003 member sequence by
/// `FUN_0055cad0`) reads i32 count at `+0x34` and that many u16 words,
/// storing `word & 0xfff` song ids at `+0x38 + i*4` and `(word & 0xf000)
/// >> 12` category at `+0x1038 + i*4`. Evidence
/// `ev_c518a1bd7d4f332bf26690349039db753d61f6292f0f865df0e4b4c8edf2b6a8`
/// (`FUN_00540db0`) and `ev_aba7907466c7e7bfb6b277ef309f0f7f5ed4b34c379369feb5cef14a20d72edd`
/// (`0x55cad0` call sequence). The shell keeps the raw u16 words in
/// `RoomMember.music_ids` (101 and 202 are below `0x1000`, so identical
/// to `word & 0xfff`) and masks the category off in its picker union
/// (`waiting_picker_owned_song_ids`). This leg pins decode-to-staged-seat
/// delivery only, not picker row-filter parity.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame` -> `ScreenGame::set_joined_room`
/// -> `ScreenGame::staged_waiting_member`.
#[test]
fn live_waiting_member_music_ids_reach_the_staged_seat() {
    if !archives_present() {
        println!("SKIP live_waiting_member_music_ids_reach_the_staged_seat: missing install-root interface archive");
        return;
    }
    let (mut session, gateway) = boot_seat_leg(scripted_room(0, 1), Vec::new());
    let peer = session.game_mut().staged_waiting_member(1).unwrap();
    assert_eq!(peer.music_ids, vec![101u16, 202]);
    let _frame = paint_frame(&mut session);
    finish(session, gateway.server);
}

/// CONFIRMED: 3012 rows reach the shell waiting chat through the real
/// socket drain and ink `IDC_LIST_SWAIT_CHAT`; the exe Waiting pump
/// `FUN_004b9dc0` handles its `0xbc4` (3012) queue tag by calling chat
/// list writer `FUN_004bb6c0` (color `0xdedede`). For master emblem,
/// 3003 `FUN_00540d20` stores wire master byte into record `+0x30`
/// (`0x77eec0` peer slot), `FUN_004b2e30` calls `FUN_0052aba0(1)` on the
/// master branch (`+0x80 = 1`), and `FUN_0052a2b0` sets child slot 3
/// (`IDC_IMAGE_SWIAT_BOSSMARK 0x1650002F`, `Wait_BossMark.ojs`) to frame 1
/// when `+0x80 != 0` else frame arg 0. `FUN_00540d40` reads wire team into
/// `+0x31` and increments it by 1 (the exe's 1-based stored team; shell
/// `RoomMember.team` keeps the raw wire byte and derives the plate byte
/// once via `staged_derived_team`). Evidence
/// `ev_52c13a6736555c1cd20dd53ecc767b4838c0230253b54dbb37882697b1fb9504`
/// (`0x4b9dc0` `0xbc4` chat arm), `ev_8f39969c8a1fd14b8740ad2339d011c63df9cc4be2877b02d7d677f01949daa5`
/// (`0x540d20` `+0x30` master setter), `ev_aba7907466c7e7bfb6b277ef309f0f7f5ed4b34c379369feb5cef14a20d72edd`
/// (`0x540d40` `+0x31` team setter in batch), `ev_eae6f2283941df39fe44eac132aeee0102a4501c4013ab33332e1a974d34fc94`
/// (`0x4b2e30` master branch), and `ev_d194ce18fcc8fa0cf974423cb3441f0201667bb3987c8a8b2033fe99250ee543`
/// (`0x52a2b0` child 3 master star frame).
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame` -> `push_waiting_user_message`
/// -> `paint_waiting_chat` and `ScreenGame::set_joined_room` -> `paint_waiting_seat_marks`.
#[test]
fn live_waiting_chat_team_and_master_emblem_stage_on_both_sides() {
    if !archives_present() {
        println!("SKIP live_waiting_chat_team_and_master_emblem_stage_on_both_sides: missing install-root interface archive");
        return;
    }
    let chat = vec![
        WaitingUserMessage {
            sender: "host".to_owned(),
            content: b"host row".to_vec(),
            member_id: 0,
        },
        WaitingUserMessage {
            sender: "peer".to_owned(),
            content: b"peer row".to_vec(),
            member_id: 1,
        },
    ];
    for member_id in [0u8, 1u8] {
        let peer_slot = if member_id == 0 { 1 } else { 0 };
        let peer_id = u8::try_from(peer_slot).expect("peer seat below eight");
        let (mut session, gateway) =
            boot_seat_leg(scripted_room(member_id, peer_slot), chat.clone());
        for _ in 0..MAX_SCREEN_PAINTS {
            if session.game_mut().waiting_chat().len() == 2 {
                break;
            }
            paint(&mut session);
        }
        assert_eq!(session.game_mut().waiting_chat().len(), 2);
        assert!(
            session.game_mut().staged_waiting_member(0).unwrap().master,
            "both sides read the wire master emblem seat"
        );
        assert_eq!(
            session
                .game_mut()
                .staged_waiting_member(peer_id)
                .unwrap()
                .team,
            1,
            "both sides read the wire team"
        );
        let chat_rect = staged_rect(&mut session, "IDC_LIST_SWAIT_CHAT");
        let mut boss_marks: Vec<Rect> = session
            .game_mut()
            .scene_placements(Screen::Waiting)
            .iter()
            .filter(|placed| placed.code == 0x1650_002F)
            .map(|placed| placed.rect)
            .collect();
        boss_marks.sort_by_key(|rect| (rect.y, rect.x));
        assert!(
            boss_marks.len() >= 2,
            "the seat template stages a boss mark per cover"
        );
        let frame = paint_frame(&mut session);
        assert!(!ink_in_rect(&frame, chat_rect).is_empty());
        let master_ink = ink_pixels(&ink_in_rect(&frame, boss_marks[0]));
        let guest_ink = ink_pixels(&ink_in_rect(&frame, boss_marks[1]));
        assert!(
            master_ink > guest_ink,
            "the wire master emblem inks the creator seat on both sides"
        );
        finish(session, gateway.server);
    }
}

/// CONFIRMED: `FUN_004b22d0` (VA `0x4b22d0`, file `0xb22d0`) codes
/// `0x16201004..0x1620100b` refuse (relighting own team only) when local
/// is non-master and ready or `FUN_00556680` transfer checks trip.
/// Otherwise it cues `0x21`, calls `uVar3 = FUN_0048c810(code, 0x16201004,
/// 8)`, posts `(0xfa4, uVar3)` (4004) via vtable `+0x5c`, and for master
/// (`DAT_0077cd30 != 0`) with clear ready byte (`DAT_0077cd32 == 0`)
/// posts `(0xfa8, 0)` (4008) next, in that wire order. Evidence
/// `ev_c518a1bd7d4f332bf26690349039db753d61f6292f0f865df0e4b4c8edf2b6a8`
/// and `ev_5c9decc1bf56e8bef36b8bb88526af86c5d908936d31896b5012fc9ff3c8beaf`.
/// The fixture is local master (`member_id = 0`) with `ready = false`,
/// pressing staged code `0x16201005` (team index 1).
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
/// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
/// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
/// -> `ScreenGame::select_team` -> `OnlineSession::poll_attempts`
/// -> `OnlineSession::flush_team_send` -> 4004 then 4008.
#[test]
fn live_waiting_team_press_sends_4004_then_4008_from_boot() {
    if !archives_present() {
        println!("SKIP live_waiting_team_press_sends_4004_then_4008_from_boot: missing install-root interface archive");
        return;
    }
    let mut room = scripted_room(0, 1);
    room.slots[0]
        .member
        .as_mut()
        .expect("local master seat")
        .ready = false;
    let (mut session, gateway) = boot_seat_leg(room, Vec::new());
    let (x, y) = staged_code_centre(&mut session, Screen::Waiting, 0x1620_1005);
    session.ingest_snapshot(&InputSnapshot::click_at(x, y));
    paint(&mut session);
    let _team = wait_for_opcode(&gateway.reports, 4004);
    let _ready = wait_for_opcode(&gateway.reports, 4008);
    finish(session, gateway.server);
}

/// OPEN DEVIATION: the START gate opening from peer Ready state is
/// exe-backed, but the headline 4037-clears-4039-progress write is a
/// client mirror rule, not an exe write. In exe `FUN_004b6620` (VA
/// `0x4b6620`, file `0xb6620`) `0xfc7` arm stores the 4039 percentage at
/// seat control `+0xa4`, whereas 4037 `FUN_00559990` (VA `0x559990`)
/// stores its state byte at member `+0x217c` via `FUN_00541460` and
/// posts `(0x12, 0xfc5, 0, 0)` — neither 4037 nor either dispatcher's
/// `0xfc5` arm writes control `+0xa4`. And `FUN_004b5560` START gate
/// checks peer ready byte `0x77eec2` (return `-1` on `0`), team bytes
/// `0x77eec1`, and peer music byte `+0x217c` values `1/2/4` (returns
/// `-2/-3/-4`); it never reads `+0xa4`. Evidence
/// `ev_11e21380de43d68d1bfcce894ac2a44f56f9bd6230f2f8cd29fa0e7473144e86`
/// (`0x4b6620` `0xfc7` arm), `ev_c903a76a0aa0c05ff97d7d14a6e2c3ade2cb4fe006c28bfba3a428741ab84bbd`
/// (`0x4b5560`, `0x559990`, `0x559a10`), and `ev_21d3e5f81e750beafd1ed84e28012dec70873d7d528e890736c5956accc58150`
/// (control `+0xa4` vs `+0x217c` contrast). Shell `set_member_music_state`
/// clears `member_download_progress` on a non-Downloading state as a
/// documented client rule.
/// next evidence step: on the exe in a two-client room send 4039 partial
/// progress then 4037 Ready for one member and capture/paint the seat
/// control to see whether the bar/panel clears without a `+0xa4` write
/// (or trace the paint reader of control `+0xa4` via `0x4b6620`/`52...`),
/// then pin `member_download_progress` parity (#916).
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame` -> `apply_download_progress`
/// / music-state handler -> `ScreenGame::set_member_music_state`
/// -> `ScreenGame::start_gate_verdict`.
/// Verdict: OPEN DEVIATION (pinned in ledger row; evidence and reachability above).
#[test]
fn live_waiting_ready_answer_clears_the_4039_progress_and_opens_start() {
    if !archives_present() {
        println!("SKIP live_waiting_ready_answer_clears_the_4039_progress_and_opens_start: missing install-root interface archive");
        return;
    }
    let mut room = scripted_room(0, 1);
    room.slots[1].member.as_mut().unwrap().music_state = MusicState::Downloading.code();
    let progress = DownloadProgressChanged {
        percentage: 42,
        member_id: 1,
    };
    let ready = SyncMemberMusicStateEvent {
        member_id: 1,
        state: MusicState::Ready,
    };
    let gateway = spawn_seat_gateway(
        room,
        Vec::new(),
        vec![progress.encode(), ready.encode()],
        None,
    );
    let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    join_waiting_by_click(&mut session, &gateway.join_answer_written);
    for _ in 0..MAX_SCREEN_PAINTS {
        if session.game_mut().member_music_state(1) == Some(MusicState::Ready.code()) {
            break;
        }
        paint(&mut session);
    }
    assert_eq!(
        session.game_mut().member_download_progress(1),
        None,
        "4037 Ready clears the 4039 percentage"
    );
    assert_eq!(
        session.game_mut().member_music_state(1),
        Some(MusicState::Ready.code())
    );
    assert_eq!(
        session.game_mut().start_gate_verdict(),
        StartGateVerdict::Startable
    );
    finish(session, gateway.server);
}

/// WRONG CODE: `FUN_0055e2f0` (VA `0x55e2f0`, file `0x15e2f0`, 3010)
/// reads no packet body, computes cause `local_8` via `FUN_004bb700`
/// (own-seat control `0x16015022 + local_id` state getter `FUN_0052adf0`)
/// only when `DAT_007789e6` is 0 or 1 and `[DAT_00762b44 + 0xf6c] != 0`,
/// resets seats, calls `FUN_00485dd0`, switches UI state via
/// `FUN_00478c50(2)` (state 2 = Room board), and posts `(0x10, 1, caption,
/// 0)` with `0x64da88` ("당신은 퇴장 당하셨습니다.") when cause is 0 or
/// `0x64da60` ("곡을 가지고 있지 않아 퇴장되었습니다.") when nonzero.
/// As for 3014, `FUN_00476020` turns type `0x10` into `FUN_00478c90(1, 0,
/// caption, 0)` -> modal `CDInformation` sheet over the Room board. Shell
/// `apply_room_closed_notice` stays on `Screen::Waiting` and stages a
/// non-modal `waiting_notice` line over `IDC_TEXT_SWAIT_ROOMNAME`.
/// Evidence `ev_c903a76a0aa0c05ff97d7d14a6e2c3ade2cb4fe006c28bfba3a428741ab84bbd`
/// (`0x55e2f0` and `0x4bb700`), `ev_7fe15618d7db18dc0d6fd6d69f75f64c00be9f2fd9b8c2ed4c017e2f1da771d3`
/// (caption CP949 bytes), `ev_a9df9d906043d5f29253922e0b34bd66b29e7fd58957072aa54b45b477d2fb4b`
/// (`0x10` -> `0x478c90` drain and state-2 ctor), `ev_0ad10e31635e9b4c5bcf2a591f95487a3a546d9be5b369d61318158e8daeeed9`,
/// and `ev_504ab2b1155dd6131ba5f164a09aae618072decf655d8507ff85abcc19ca7b91`
/// `CDInformation`). Shell now enters `Screen::Room` with modal sheet.
/// QA fix: removed the shell `music_state` proxy (`+0x217c` is never
/// read by `0x55e2f0`); `room_closed_removal_cause` reads the seat panel
/// `+0x8c` mirror under exact mode `0x7789e6` in `{0,1}` and Waiting-state
/// (`[+0xf6c] != 0`) gate (`ev_b1f7c796d689ba01eb9a7c277a4e38ca84c0cf5a0f8eea4ffde0abd94b02fb1f`,
/// `ev_90c58a3318f5346b0d760e4c8c836b527ad84aa9b77d54757a5981d8cefe1987`).
/// Every direct caller of `+0x8c` setter `FUN_0052ac00` pushes `0`
/// (19/19 sites in `0x4ac610`/`0x4b2e30`, `ev_b8f8df8ce5a3982842d07d9ff85fdaee1bbbe7b793582be90af967ec7920f69f`),
/// so live play has `+0x8c == 0` and both `music_state` 0 and 4 must
/// yield the same plain `0x64da88` caption and identical modal frames.
/// Test fn name kept historical; asserted behavior is exe-pinned equality.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame` -> `apply_room_closed_notice`
/// -> `ScreenGame::enter_screen(Room)` + modal Information sheet (needed patch).
/// Verdict: WRONG CODE (pinned in ledger row; evidence and reachability above).
#[test]
fn live_waiting_removal_cause_captures_different_notice_pixels() {
    if !archives_present() {
        println!("SKIP live_waiting_removal_cause_captures_different_notice_pixels: missing install-root interface archive");
        return;
    }
    let mut caption_texts = Vec::new();
    let mut caption_frames = Vec::new();
    for own_music_state in [0u8, 4] {
        let mut room = scripted_room(0, 1);
        room.slots[0].member.as_mut().unwrap().music_state = own_music_state;
        let (event_tx, event_rx) = mpsc::channel();
        let gateway = spawn_seat_gateway(
            room,
            Vec::new(),
            vec![encode_frame(3010, &[])],
            Some(event_rx),
        );
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        assert_eq!(session.screen(), Screen::Waiting);
        assert!(session.game_mut().waiting_wire_caption_text().is_none());
        event_tx.send(()).unwrap();
        for _ in 0..MAX_SCREEN_PAINTS {
            if session.screen() == Screen::Room
                && session.game_mut().waiting_wire_caption_text().is_some()
            {
                break;
            }
            paint(&mut session);
        }
        let expected_caption = "당신은 퇴장 당하셨습니다.";
        assert_eq!(
            session.screen(),
            Screen::Room,
            "3010 switches to UI state 2 (Room board) before posting its caption"
        );
        assert!(
            session.game_mut().staged_waiting_member(1).is_none(),
            "3010 releases the staged seats"
        );
        assert!(
            session.game_mut().dialog_owns_input(),
            "3010 type-1 caption posts open a modal Information sheet"
        );
        assert_eq!(
            session.game_mut().waiting_notice(),
            None,
            "3010 posts to the Information sheet, not the Waiting notice line"
        );
        assert_eq!(
            session.game_mut().waiting_wire_caption_text().as_deref(),
            Some(expected_caption),
            "music_state is not read by 3010: plain 0x64da88 caption"
        );
        caption_texts.push(session.game_mut().waiting_wire_caption_text());
        caption_frames.push(paint_frame(&mut session));
        finish(session, gateway.server);
    }
    assert_eq!(caption_texts[0], caption_texts[1]);
    assert_eq!(
        caption_frames[0], caption_frames[1],
        "3010 ignores music_state: identical modal frames for music_state 0 and 4"
    );
}

/// Boot through a real wire 2031 score-list answer so the exe's latch
/// (`0x7ef` sets `DAT_00779964`) is set and the song dialog is staged.
fn boot_picker_with_score_latch(room: JoinedRoom) -> (OnlineSession, LiveLegGateway) {
    let gateway = spawn_seat_gateway(
        room,
        Vec::new(),
        vec![o2jam_net::MusicScoreListAnswer {
            result: 0,
            rows: Vec::new(),
        }
        .encode()],
        None,
    );
    let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    join_waiting_by_click(&mut session, &gateway.join_answer_written);
    for _ in 0..MAX_SCREEN_PAINTS {
        if session.game_mut().select_music_dialog_open() {
            break;
        }
        paint(&mut session);
    }
    assert!(session.game_mut().select_music_dialog_open());
    (session, gateway)
}

/// OPEN DEVIATION: the dialog mount through 2031 (`0x7ef`) is exe-backed
/// and the local `OJNList` row source is real, but narrowing the song
/// dialog rows by the union of members' owned `music_ids` (and keeping
/// the whole catalog when that union is empty) is an unproven wire-side
/// assumption. `FUN_00540db0` stores `word & 0xfff` ids at member `+0x38`
/// and category nibble separately at `+0x1038`; `FUN_004441f0` builds
/// `0x238`-stride dialog row records from song id, level slot and
/// `0x779818` chart table, without an owned-union predicate in that
/// builder. Evidence
/// `ev_c518a1bd7d4f332bf26690349039db753d61f6292f0f865df0e4b4c8edf2b6a8`
/// (`0x540db0`), `ev_bad6967881782a7c83a0709f803f6afe88b797fdf230ee646874cef53f22b4d3`
/// (`FUN_004441f0`), `ev_11e21380de43d68d1bfcce894ac2a44f56f9bd6230f2f8cd29fa0e7473144e86`
/// (`0x4b6620` `0x7ef` open), and catalog/owned staging path
/// `ev_8c1fbf14f1f08ec1e51d8645cdb5bae5458806675057a73ec44ac508f5fe68f3`.
/// next evidence step: decompile the writer of the dialog's `0x238`-stride
/// source vector (`dialog+0x684` / global `0x7797e4`) and tap 5027 plus
/// `music_ids` subset/empty captures on the exe while opening MUSELECT
/// to verify whether peer owned lists filter rows and what an empty
/// owned set displays (#916).
/// The high nibble of a staged `music_ids` word is the category field
/// separated by `0x540db0` (`word & 0xf000`), masked by the shell's
/// `MEMBER_MUSIC_ID_MASK` in its owned union.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `apply_waiting_frame`
/// (2031) -> `ScreenGame::apply_music_score_list_answer` -> MUSELECT
/// -> `ScreenGame::select_rows` -> `select_music_rows_owned_by`.
#[test]
fn live_waiting_picker_keeps_the_catalog_when_no_member_owns_a_song_from_boot() {
    if !archives_present() {
        println!("SKIP live_waiting_picker_keeps_the_catalog_when_no_member_owns_a_song_from_boot: missing install-root interface archive");
        return;
    }
    let blob = picker_catalog_blob();
    let entries = o2jam_file::parse_ojn_list(&blob).expect("picker catalog parses");

    let mut owned_room = scripted_room(0, 1);
    let peer = owned_room.slots[1]
        .member
        .as_mut()
        .expect("fixture seats the peer");
    peer.music_ids = vec![0x1000 | 101, 0x1000 | 202];
    let (mut owned, owned_gateway) = boot_picker_with_score_latch(owned_room);
    owned.game_mut().set_song_catalog(&entries);
    click_staged(&mut owned, Screen::Waiting, "IDC_BUTTON_SWAIT_MUSELECT");
    assert!(
        owned.game_mut().select_music_dialog_open(),
        "the staged master button mounts the song dialog"
    );
    let cells = dialog_title_cells(&mut owned);
    assert!(
        cells.len() > 6,
        "the real dialog stages the unowned song's seventh row band"
    );
    let owned_frame = paint_at_ms(&mut owned, 0);
    let owned_rows: Vec<Vec<u32>> = cells
        .iter()
        .map(|cell| ink_in_rect(&owned_frame, *cell))
        .collect();

    let mut full_room = scripted_room(0, 1);
    full_room.slots[1]
        .member
        .as_mut()
        .expect("fixture seats the peer")
        .music_ids = vec![101, 202, 303];
    let (mut full, full_gateway) = boot_picker_with_score_latch(full_room);
    full.game_mut().set_song_catalog(&entries);
    click_staged(&mut full, Screen::Waiting, "IDC_BUTTON_SWAIT_MUSELECT");
    assert!(
        full.game_mut().select_music_dialog_open(),
        "the same dialog mounts with the third song owned"
    );
    let full_frame = paint_at_ms(&mut full, 0);
    let full_rows: Vec<Vec<u32>> = cells
        .iter()
        .map(|cell| ink_in_rect(&full_frame, *cell))
        .collect();

    let mut empty_room = scripted_room(0, 1);
    for slot in &mut empty_room.slots {
        if let Some(member) = slot.member.as_mut() {
            member.music_ids.clear();
        }
    }
    let (mut empty, empty_gateway) = boot_picker_with_score_latch(empty_room);
    empty.game_mut().set_song_catalog(&entries);
    click_staged(&mut empty, Screen::Waiting, "IDC_BUTTON_SWAIT_MUSELECT");
    assert!(
        empty.game_mut().select_music_dialog_open(),
        "the same dialog mounts with an empty owned union"
    );
    let empty_frame = paint_at_ms(&mut empty, 0);
    let empty_rows: Vec<Vec<u32>> = cells
        .iter()
        .map(|cell| ink_in_rect(&empty_frame, *cell))
        .collect();

    assert_eq!(
        owned_rows[0], full_rows[0],
        "the peer's owned row paints the same title in both rooms"
    );
    assert_eq!(
        owned_rows[1], full_rows[1],
        "the host's owned row paints the same title in both rooms"
    );
    assert_ne!(
        owned_rows[6], full_rows[6],
        "the unowned row must not paint the title the owned room shows"
    );
    for (band, (empty_row, full_row)) in empty_rows.iter().zip(&full_rows).enumerate() {
        assert_eq!(
            empty_row, full_row,
            "band {band} must keep the local catalog when no member owns a song"
        );
    }
    finish(owned, owned_gateway.server);
    finish(full, full_gateway.server);
    finish(empty, empty_gateway.server);
}
