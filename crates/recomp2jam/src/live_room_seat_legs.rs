#![cfg(test)]

//! Tier 3 live legs for the Room roster and Waiting seat readouts.
//!
//! Every leg boots through the real `connect` entry with a scripted
//! 3003 seat snapshot, joins Waiting by pointer snapshots, and reads
//! the staged seats or pixels the shell paints from that snapshot.
//! Missing installed archives skip the leg cleanly (CI has no data).

use o2jam_net::{JoinedRoom, RoomMember, RoomSlot, RoomSlotState};
use o2jam_render::{Rect, NATIVE_WIDTH};
use o2jam_shell::Screen;

use crate::live_leg_support::*;

/// One 3003 seat snapshot: the local member and one peer with distinct
/// values for every roster and readout field under test.
fn scripted_seat_room(peer_ready: bool, streak: Option<i32>) -> JoinedRoom {
    let local = RoomMember {
        nickname: "HOST".to_owned(),
        level: 12,
        gender: 0,
        gem: 900,
        master: true,
        team: 0,
        ready: true,
        music_state: 0,
        equipment: [0; 17],
        music_ids: Vec::new(),
        cash_point: 1000,
        free_pass: 0,
        playing_state: 0,
        administrator: false,
        super_manager: false,
    };
    let peer = RoomMember {
        nickname: "PEER".to_owned(),
        level: 42,
        gender: 1,
        gem: 1234,
        master: false,
        team: 3,
        ready: peer_ready,
        music_state: 0,
        equipment: [
            11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
        ],
        music_ids: vec![100, 200],
        cash_point: 5678,
        free_pass: 2,
        playing_state: 0,
        administrator: false,
        super_manager: false,
    };
    let slots = (0..7u8)
        .map(|index| RoomSlot {
            index,
            state_code: RoomSlotState::Occupied as i32,
            member: Some(match index {
                0 => local.clone(),
                1 => peer.clone(),
                _ => RoomMember {
                    nickname: String::new(),
                    level: 0,
                    gender: 0,
                    gem: 0,
                    master: false,
                    team: 0,
                    ready: false,
                    music_state: 0,
                    equipment: [0; 17],
                    music_ids: Vec::new(),
                    cash_point: 0,
                    free_pass: 0,
                    playing_state: 0,
                    administrator: false,
                    super_manager: false,
                },
            }),
        })
        .collect();
    JoinedRoom {
        member_id: 0,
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
        champion: Some(1),
        champion_streak: streak,
    }
}

/// Boot the scripted seat snapshot through the real gateway and enter
/// Waiting through pointer snapshots only.
fn boot_scripted_seat_leg(room: JoinedRoom) -> (crate::session::OnlineSession, LiveLegGateway) {
    let gateway = spawn_live_leg_gateway(room);
    let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    join_waiting_by_click(&mut session, &gateway.join_answer_written);
    assert_eq!(session.screen(), Screen::Waiting);
    (session, gateway)
}

/// One staged `.bnd` placement by its authored id.
fn staged_id_rect(session: &mut crate::session::OnlineSession, id: &str) -> Rect {
    session
        .game_mut()
        .scene_placements(Screen::Waiting)
        .iter()
        .find(|placed| placed.id == id)
        .unwrap_or_else(|| panic!("no staged placement {id}"))
        .rect
}

/// Count one exact ink word inside a staged rect of a painted frame.
fn count_ink(frame: &[u32], rect: Rect, ink: u32) -> usize {
    let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
    let rows = i32::try_from(rect.h).expect("rect height fits i32");
    let columns = i32::try_from(rect.w).expect("rect width fits i32");
    (rect.y..rect.y + rows)
        .flat_map(move |y| (rect.x..rect.x + columns).map(move |x| (y, x)))
        .filter(|(y, x)| {
            frame[usize::try_from(*y).expect("y fits usize") * width
                + usize::try_from(*x).expect("x fits usize")]
                == ink
        })
        .count()
}

/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `assemble_online_session` -> `GameLoop::ingest_snapshot` (splash, emblem,
/// row, join) -> `OnlineSession::poll_wire_at` (3003) ->
/// `ScreenGame::set_joined_room` -> `ScreenGame::staged_waiting_member` ->
/// `GameLoop::paint_at`. Exe 3003 `FUN_0055cad0` (VA `0x55cad0`, ev
/// `ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`)
/// for each state-1 slot calls 15 field readers plus one trailing dword
/// in exact wire order and width: `0x540bf0` NUL string nickname
/// (`strncpy` `+5` max `0x17`), `0x540c50` i32 level `+0x20`, `0x540c90`
/// u8 gender (`0x53fe50` `+0x28`), `0x540cc0` i32 gem `+0x2c`, `0x540d20`
/// u8 master `+0x30`, `0x540d40` u8 team (`+0x31` then `+1`), `0x540d70`
/// u8 ready `+0x32`, `0x541480` u8 music state `+0x217c`, `0x540e40`
/// 17 i32 equipment slots, `0x540db0` i32 count + u16 music ids,
/// `0x540ce0` i32 `+0x2128`, `0x5415a0` i32 `+0x212c`, `0x541670` u8
/// `+0x2130` playing state, `0x541690` u8 `+0x2131`, and final i32 to
/// `0x780fc4 + seat*0x2190` (`ev_c9333a2a9969b1b2833f0233370c7664e537f83998f6aa57ceb6b21e7ae17b53`,
/// `ev_2f33caac723caf3aa0c6f40a05fa98aaf41e36414e3aee06f5cf1655f9f49344`,
/// `ev_35da6ed8f6fbe490634808b6994e3c6fe9842208937afc8462cab02fe012a9d4`,
/// `ev_69724e9788d538825562a6c5427d8dc942821a38419645b33f25086ca3383dbc`).
/// Codec `decode_room_member`/`decode_member_profile` field widths and
/// order match that sequence 1:1. Field names `cash_point`/`free_pass`
/// label the two i32s at `+0x2128`/`+0x212c`; `RoomMember` stores raw
/// team byte and wire-order equipment while exe stores `team+1` and
/// permuted equipment slots. Archives absent -> skip cleanly.
/// CONFIRMED
#[test]
fn live_room_3003_member_fields_stage_the_roster_and_readouts() {
    if !archives_present() {
        println!("SKIP live_room_3003_member_fields_stage_the_roster_and_readouts: missing install-root interface archive");
        return;
    }
    let (mut session, gateway) = boot_scripted_seat_leg(scripted_seat_room(true, None));
    let peer = session
        .game_mut()
        .staged_waiting_member(1)
        .expect("the 3003 peer seat is staged")
        .clone();
    assert_eq!(peer.nickname, "PEER", "member id names the staged seat");
    assert_eq!(peer.level, 42);
    assert_eq!(peer.gem, 1234);
    assert_eq!(peer.cash_point, 5678);
    assert_eq!(peer.free_pass, 2);
    assert!(!peer.master, "the wire peer is not the room master");
    assert_eq!(
        peer.equipment,
        [11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27]
    );
    let local = session
        .game_mut()
        .staged_waiting_member(0)
        .expect("the local 3003 seat is staged");
    assert!(local.master, "the wire master flag reaches the local seat");
    let frame = paint_frame(&mut session);
    assert!(
        frame.iter().any(|word| *word != 0),
        "the staged scene painted"
    );
    finish(session, gateway.server);
}

/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `assemble_online_session` -> `OnlineSession::poll_wire_at` (3003)
/// -> `ScreenGame::set_joined_room` -> `ScreenGame::staged_waiting_member`.
/// Exe `FUN_00540c90` (ev
/// `ev_2f33caac723caf3aa0c6f40a05fa98aaf41e36414e3aee06f5cf1655f9f49344`)
/// reads one u8 and calls `FUN_0053fe50` (`ev_35da6ed8f6fbe490634808b6994e3c6fe9842208937afc8462cab02fe012a9d4`),
/// which stores the raw gender byte at member `+0x28` (so `0` and `1`
/// stay `0` and `1` on the staged record) from the 3003 loop
/// (`ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`).
/// Archives absent -> skip cleanly.
/// CONFIRMED
#[test]
fn live_room_gender_byte_from_3003_reaches_the_staged_seat() {
    if !archives_present() {
        println!("SKIP live_room_gender_byte_from_3003_reaches_the_staged_seat: missing install-root interface archive");
        return;
    }
    let (mut session, gateway) = boot_scripted_seat_leg(scripted_seat_room(true, None));
    let local_gender = session
        .game_mut()
        .staged_waiting_member(0)
        .expect("local seat staged")
        .gender;
    let peer_gender = session
        .game_mut()
        .staged_waiting_member(1)
        .expect("peer seat staged")
        .gender;
    assert_eq!(local_gender, 0);
    assert_eq!(peer_gender, 1);
    let _frame = paint_frame(&mut session);
    finish(session, gateway.server);
}

/// One seat-template child clone by parent seat and control code.
fn seat_child_rect(session: &mut crate::session::OnlineSession, seat: usize, code: u32) -> Rect {
    let parent = format!("IDC_BUTTON_SWAIT_EXTEND{}", seat + 1);
    session
        .game_mut()
        .scene_placements(Screen::Waiting)
        .iter()
        .find(|placed| placed.id == parent && placed.code == code)
        .unwrap_or_else(|| panic!("no clone {code:#x} under {parent}"))
        .rect
}

/// FIXED CODE: exe `FUN_0052a2b0` (VA `0x52a2b0`, file `0x12a2b0`, ev
/// `ev_aa3a0b7d42d344cfced70baea3fef5c9ac0be3a9399dfea1430f24302878547a`)
/// resolves the twelve authored `SET 0x0C 0x00015000` children and sets
/// slot 0 `Wait_ReadyWindow.ojs` from `+0x88` (team byte written wire+1
/// by `FUN_004b5850`/`FUN_00540d40`, mode `0x7789e6 == 0`), slot 3
/// `Wait_BossMark.ojs` from `+0x80` (`FUN_0052aba0`), and slot 4
/// `Wait_ReadyText.ojs` from `+0x84` (`FUN_0052ab40`). Seat refresh
/// `FUN_004b2e30` drives them from the 3003 seat record. This leg now
/// checks the staged slots 0/3/4 pixels and verifies no shell 3x5 ready
/// dot is painted in the staged path. Archives absent -> skip cleanly.
#[test]
fn live_room_team_ready_and_master_marks_paint_from_the_wire_seat() {
    if !archives_present() {
        println!("SKIP live_room_team_ready_and_master_marks_paint_from_the_wire_seat: missing install-root interface archive");
        return;
    }
    let (mut ready_session, ready_gateway) = boot_scripted_seat_leg(scripted_seat_room(true, None));
    let (host_master, peer_master, peer_team, peer_ready) = {
        let game = ready_session.game_mut();
        let host = game.staged_waiting_member(0).expect("host seat staged");
        let peer = game.staged_waiting_member(1).expect("peer seat staged");
        (host.master, peer.master, peer.team, peer.ready)
    };
    assert!(host_master, "wire master lands on the host seat");
    assert!(!peer_master, "only the wire master seat holds the badge");
    assert_eq!(peer_team, 3, "wire team lands on the peer seat");
    assert!(peer_ready, "wire ready lands on the peer seat");
    let host_team_rect = seat_child_rect(&mut ready_session, 0, 0x1650_002C);
    let peer_team_rect = seat_child_rect(&mut ready_session, 1, 0x1650_002C);
    let host_boss_rect = seat_child_rect(&mut ready_session, 0, 0x1650_002F);
    let peer_boss_rect = seat_child_rect(&mut ready_session, 1, 0x1650_002F);
    let peer_ready_rect = seat_child_rect(&mut ready_session, 1, 0x1650_0030);
    let cover = staged_id_rect(&mut ready_session, "IDC_IMAGE_SWAIT_COVERAVATAR2");
    let dot = Rect {
        x: cover.x - 6,
        y: cover.y,
        w: 3,
        h: 5,
    };
    let ready_ink = 0x0030_E030;
    let ready_frame = paint_frame(&mut ready_session);
    assert_eq!(
        count_ink(&ready_frame, dot, ready_ink),
        0,
        "the staged path paints no shell 3x5 ready dot"
    );
    assert_ne!(
        staged_rect_pixels_from(&ready_frame, host_team_rect),
        staged_rect_pixels_from(&ready_frame, peer_team_rect),
        "slot 0 team plate follows the wire team byte"
    );
    assert_ne!(
        staged_rect_pixels_from(&ready_frame, host_boss_rect),
        staged_rect_pixels_from(&ready_frame, peer_boss_rect),
        "slot 3 master mark follows the wire master flag"
    );
    let ready_plate = staged_rect_pixels_from(&ready_frame, peer_ready_rect);
    let ready_dot_area = staged_rect_pixels_from(&ready_frame, dot);
    finish(ready_session, ready_gateway.server);

    let (mut idle_session, idle_gateway) = boot_scripted_seat_leg(scripted_seat_room(false, None));
    let idle_ready_rect = seat_child_rect(&mut idle_session, 1, 0x1650_0030);
    assert_eq!(idle_ready_rect, peer_ready_rect);
    let idle_frame = paint_frame(&mut idle_session);
    assert_eq!(
        count_ink(&idle_frame, dot, ready_ink),
        0,
        "an unready wire seat paints no shell ready dot"
    );
    assert_eq!(
        staged_rect_pixels_from(&idle_frame, dot),
        ready_dot_area,
        "the staged cover corner is identical for ready and idle wire seats"
    );
    assert_ne!(
        staged_rect_pixels_from(&idle_frame, idle_ready_rect),
        ready_plate,
        "slot 4 ready plate changes with the wire ready flag"
    );
    finish(idle_session, idle_gateway.server);
}

/// OPEN DEVIATION: `paint_waiting_wins` decimal streak text in
/// `IDC_TEXT_SWAIT_WINNERSCROE` (`WINNERSCORE`) is an unpainted/unverified
/// exe consumer stand-in, and codec `champion`/`champion_streak` tail
/// parse diverges from exe outside Live mode. Exe 3003 `FUN_0055cad0`
/// after the 7 slot records reads an i32 skill count and i32 skill ids,
/// then a u16 into `DAT_00778a3c`, and ONLY when `DAT_007789e6 == 1`
/// reads one u8 plus one i32 and passes the i32 to `FUN_00541560` (stores
/// `+0x218c`) (batch ev
/// `ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`,
/// also `ev_5336dbe5254d48f17d33ad7ed0b4fa0789916c58000848416bc3de2d0fc881f3`).
/// There is no standalone `champion` u8 outside the `0x7789e6 == 1`
/// branch, whereas shell codec `decode_joined_room` reads optional u8
/// `champion` then i32 `champion_streak` whenever tail bytes remain
/// (`scripted_seat_room` sets `game_mode`/`key_mode` non-1 while feeding
/// `Some(1), Some(7)`). next evidence step: pin the exe painter/control
/// consumer of the `0x778a3c`/`+0x218c` streak fields (or capture a Live
/// room 3003 Wins-box frame) and align `JoinedRoom` tail decode with
/// `0x7789e6 == 1` before claiming Wins well parity (#916). Archives
/// absent -> skip cleanly.
#[test]
fn live_room_champion_streak_inks_the_wins_well_from_3003() {
    if !archives_present() {
        println!("SKIP live_room_champion_streak_inks_the_wins_well_from_3003: missing install-root interface archive");
        return;
    }
    let (mut with_streak, streak_gateway) =
        boot_scripted_seat_leg(scripted_seat_room(true, Some(7)));
    let well = staged_id_rect(&mut with_streak, "IDC_TEXT_SWAIT_WINNERSCROE");
    let streak_frame = paint_frame(&mut with_streak);
    let streak_pixels = staged_rect_pixels_from(&streak_frame, well);
    assert!(
        streak_pixels.iter().any(|word| *word != 0),
        "the staged Wins well shows the wire streak"
    );
    finish(with_streak, streak_gateway.server);

    let (mut without_streak, plain_gateway) =
        boot_scripted_seat_leg(scripted_seat_room(true, None));
    let plain_frame = paint_frame(&mut without_streak);
    let plain_pixels = staged_rect_pixels_from(&plain_frame, well);
    assert_ne!(
        streak_pixels, plain_pixels,
        "no wire streak leaves the Wins well unchanged"
    );
    finish(without_streak, plain_gateway.server);
}
