#![cfg(test)]

//! Tier 3 wire legs for the Room board (lane room-wire).
//!
//! Each leg boots through the real connect entry, walks to Room through
//! pointer snapshots, then pushes one scripted gateway event. Missing
//! `install-root` archives skip the leg cleanly (#0a3ba).

use std::io::Write;
use std::sync::mpsc::{self, Sender};
use std::thread::JoinHandle;

use o2jam_net::message::{
    RoomDescriptorChanged, RoomSkillChanged, RoomStateChanged, RoomUserCountChanged,
};
use o2jam_net::rooms::SendWhisperResponse;
use o2jam_net::testing::fake_gateway;
use o2jam_net::{AuthResponse, ChannelList, ChannelLoginResponse, Request, WireMessage};
use o2jam_render::{has_ink_near, pack_xrgb};
use o2jam_shell::screens::paint::channel_chat_row_text;
use o2jam_shell::Screen;

use crate::live_leg_support::{
    archives_present, boot_live_leg, channel_row, dismiss_splash, enter_room_by_clicks, finish,
    paint, paint_frame, read_frame_until_eof, room_row, MAX_SCREEN_PAINTS,
};
use crate::session::OnlineSession;

/// Boot gateway plus the socket's scripted-frame queue.
struct WireBootGateway {
    port: u16,
    server: JoinHandle<()>,
}

/// Boot handshake plus a scripted-frame queue. The queue keeps a leg
/// free of timing races: the test sends an event only after the Room
/// board is on screen, so no Channel drain can consume it first.
fn spawn_wire_gateway() -> (WireBootGateway, Sender<Vec<u8>>) {
    let (send, receive): (Sender<Vec<u8>>, std::sync::mpsc::Receiver<Vec<u8>>) = mpsc::channel();
    let boot = move |mut stream: std::net::TcpStream| {
        assert_eq!(
            read_frame_until_eof(&mut stream).unwrap().id,
            Request::Authorize.id()
        );
        stream
            .write_all(
                &AuthResponse {
                    result_code: 0,
                    tail: Vec::new(),
                }
                .encode(),
            )
            .unwrap();
        assert_eq!(
            read_frame_until_eof(&mut stream).unwrap().id,
            Request::GetChannelList.id()
        );
        stream
            .write_all(
                &ChannelList {
                    channels: vec![channel_row()],
                }
                .encode(),
            )
            .unwrap();
        assert_eq!(
            read_frame_until_eof(&mut stream).unwrap().id,
            Request::ChannelLogin.id()
        );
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
            read_frame_until_eof(&mut stream).unwrap().id,
            Request::GetChannelInfo.id()
        );
        stream
            .write_all(
                &o2jam_net::RoomList {
                    rooms: vec![room_row()],
                }
                .encode(),
            )
            .unwrap();
        while let Ok(frame) = receive.recv() {
            stream.write_all(&frame).unwrap();
        }
    };
    let (port, server) = fake_gateway(boot);
    (WireBootGateway { port, server }, send)
}

/// Paint a bounded number of turns until `ready` holds; returns `true`
/// on success so the caller fails on its own literal assertion rather
/// than a helper panic.
fn try_paint_until_row(
    session: &mut OnlineSession,
    mut ready: impl FnMut(&mut OnlineSession) -> bool,
) -> bool {
    for _ in 0..MAX_SCREEN_PAINTS * 4 {
        std::thread::yield_now();
        paint(session);
        if ready(session) {
            return true;
        }
    }
    ready(session)
}

/// Paint a fixed number of turns (for negative "nothing moves" checks).
fn paint_turns(session: &mut OnlineSession, turns: usize) {
    for _ in 0..turns {
        std::thread::yield_now();
        paint(session);
    }
}

/// Exe room-row wire handlers take a zero-based `0xb4` table slot index,
/// not the room-number field (`0x55b710` reads row count into `0x76fc98`,
/// `0x55b780` writes room number into record `+0`, and `0x55bdf0`
/// multiplies wire index by `0xb4`).
const SLOT0_OF_ONE_ROOM_LIST: i32 = 0;
const OUT_OF_RANGE_SLOT_FOR_ONE_ROOM: i32 = 3;

/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `assemble_online_session` -> `OnlineSession::paint` ->
/// `OnlineSession::poll_wire_at` -> `OnlineSession::poll_lobby_chat` ->
/// `OnlineSession::drain_lobby_chat` -> `OnlineSession::apply_lobby_frame`
/// -> `OnlineSession::apply_room_user_count` -> `OnlineSession::rewrite_room_row`
/// -> `ScreenGame::upsert_room` -> `paint_room_list`.
/// Exe `FUN_0055bdf0` (VA `0x55bdf0`, file `0x15bdf0`, batch ev
/// `ev_61f44f48df38c7adf53f19c11156d49f7aa118e34bc0a19a3e96d0dc696fb5f9`
/// and assembly ev `ev_5bcbbfb339cc31ab53abe39f342fe9de792b2e6bfb6117f5a3867d1b07243f97`)
/// reads i32 table slot index, drops only when signed `idx > [0x76fc98]`
/// (`JG`), then writes byte `0x76fd2c + idx*0xb4` (capacity), byte
/// `+0x91` (`0x76fd2d`, user count), u16 `+0xa4` and byte `+0xb0`, and
/// posts `(0x12, 0x7d9, idx, 0)`. `0x76fc98` is the row count read by
/// 2003 `0x55b710` (ev
/// `ev_6b52aa40136f39181a816fa9bd378fb212dce2cf07a1567798142543665a5c71`),
/// and record `+0` holds the separate room number (`0x55b780` ev
/// `ev_f07adb90401707f98c13df413eb8502c19d9e7201d25c7dc6a77ab0d77128f29`):
/// with 1 room of room-number 3, slot index is `0` and index `3` is out
/// of range (`3 > 1`), so an update naming `3` must NOT touch row 0.
/// Archives absent -> skip cleanly.
/// WRONG CODE
#[test]
fn live_room_wire_2009_user_count_repaints_the_row_from_boot() {
    if !archives_present() {
        println!(
            "SKIP live_room_wire_2009_user_count_repaints_the_row_from_boot: install-root absent"
        );
        return;
    }
    let (gateway, send) = spawn_wire_gateway();
    let mut session = boot_live_leg(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    assert_eq!(session.game_mut().listed_rooms().len(), 1);
    assert_eq!(session.game_mut().listed_rooms()[0].number, 3);

    let before = paint_frame(&mut session);
    send.send(
        RoomUserCountChanged {
            number: SLOT0_OF_ONE_ROOM_LIST,
            capacity: 8,
            user_count: 5,
            descriptor_word: 0x0102,
            descriptor_byte: 7,
        }
        .encode(),
    )
    .unwrap();
    let reached = try_paint_until_row(&mut session, |session| {
        session.game_mut().listed_rooms()[0].user_count == 5
    });
    assert!(reached, "slot-index 0 2009 updates row 0 occupancy");
    let row = session.game_mut().listed_rooms()[0].clone();
    assert_eq!((row.capacity, row.user_count), (8, 5));
    assert_eq!(row.number, 3, "room-number field is not the slot index");
    let after_valid = paint_frame(&mut session);
    assert!(
        before.iter().zip(&after_valid).any(|(a, b)| a != b),
        "2009 row rewrite repaints the Room board"
    );

    // Out-of-range slot index 3 (`3 > count 1`) is dropped by `JG` even
    // though a row whose room number is 3 exists at slot 0.
    send.send(
        RoomUserCountChanged {
            number: OUT_OF_RANGE_SLOT_FOR_ONE_ROOM,
            capacity: 6,
            user_count: 2,
            descriptor_word: 0,
            descriptor_byte: 0,
        }
        .encode(),
    )
    .unwrap();
    paint_turns(&mut session, 16);
    let row_after_oob = session.game_mut().listed_rooms()[0].clone();
    assert_eq!(
        (row_after_oob.capacity, row_after_oob.user_count),
        (8, 5),
        "index 3 exceeds one-row table count 1 and must be dropped"
    );
    drop(send);
    finish(session, gateway.server);
}

/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `assemble_online_session` -> `OnlineSession::paint` ->
/// `OnlineSession::poll_wire_at` -> `OnlineSession::poll_lobby_chat` ->
/// `OnlineSession::drain_lobby_chat` -> `OnlineSession::apply_lobby_frame`
/// -> `OnlineSession::apply_whisper_answer` -> Room chat list paint.
/// Exe `FUN_0055c190` (VA `0x55c190`, file `0x15c190`, assembly ev
/// `ev_4c6941976e0ed2a18f88f3ba8b175b67f7b0106b8e1c988885c176be9e24a3a5`
/// and `ev_4abe96c99ad41dde2de8e524bed38c46f40c9759baf43149573ce44cd987b161`)
/// on result 0 reads recipient string (`local_224` at `EBP-0x220`, NOT
/// passed to format) and content string (`EBP-0x208`), formats one line
/// `wsprintfA("[%12s] << %s", FUN_00457600(0), content)` where `%12s` is
/// `FUN_00457600(0)` on global `0x768590` cursor (ev
/// `ev_bc30429fde2be57b9806a2aa35e4f04768f279997b5617ce4c8905976d3e2ef8`),
/// and posts `FUN_00479010(line, 0x7e2, u16 [0x7795f4])`. Queue consumer
/// `FUN_0048f090` (ev
/// `ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`)
/// matches low16 `0x7e2` and calls `FUN_0048f360(line, 0xffc800)` — COLORREF
/// `0xffc800` = XRGB `(0, 200, 255)` — via `0x48f360` (ev
/// `ev_2f33caac723caf3aa0c6f40a05fa98aaf41e36414e3aee06f5cf1655f9f49344`)
/// into list `0x13800014`. The literal `<<` sits outside the brackets
/// before content, and recipient is not formatted as `recipient: content`.
/// Archives absent -> skip cleanly.
/// WRONG CODE
#[test]
fn live_room_wire_2018_answer_stages_a_delivery_line_from_boot() {
    if !archives_present() {
        println!(
            "SKIP live_room_wire_2018_answer_stages_a_delivery_line_from_boot: install-root absent"
        );
        return;
    }
    let (gateway, send) = spawn_wire_gateway();
    let mut session = boot_live_leg(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    let answer = SendWhisperResponse {
        invalid: false,
        recipient: "peer".to_owned(),
        content: Some("psst".to_owned()),
    };
    send.send(answer.encode()).unwrap();
    assert!(
        try_paint_until_row(&mut session, |session| {
            session
                .game_mut()
                .room_chat()
                .iter()
                .any(|row| !row.system_line)
        }),
        "delivery 2018 reaches the Room chat list below the four entry hints"
    );
    let rendered = session
        .game_mut()
        .room_chat()
        .iter()
        .find(|row| !row.system_line)
        .map(channel_chat_row_text)
        .expect("one non-hint delivery row staged");
    assert!(
        rendered.ends_with("] << psst") && !rendered.contains("peer: psst"),
        "exe renders '[<name>] << psst', not '[<<] peer: psst': {rendered:?}"
    );
    let list_pixels = o2jam_render::pixels_in_rect(
        &paint_frame(&mut session),
        usize::try_from(o2jam_render::NATIVE_WIDTH).unwrap(),
        session
            .game_mut()
            .scene_placements(Screen::Room)
            .iter()
            .find(|placed| placed.id == "IDC_LIST_SROOM_CHAT")
            .unwrap()
            .rect,
    );
    assert!(
        has_ink_near(&list_pixels, pack_xrgb(0x00, 0xC8, 0xFF)),
        "delivery tag 0x7e2 paints in 0xffc800 COLORREF (XRGB 0,200,255)"
    );
    drop(send);
    finish(session, gateway.server);
}

/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `assemble_online_session` -> `OnlineSession::paint` ->
/// `OnlineSession::poll_wire_at` -> `OnlineSession::poll_lobby_chat` ->
/// `OnlineSession::drain_lobby_chat` -> `OnlineSession::apply_lobby_frame`
/// -> `OnlineSession::apply_room_state` / `OnlineSession::apply_room_skills`
/// -> `OnlineSession::rewrite_room_row` -> `ScreenGame::upsert_room`.
/// Exe `FUN_0055c600` (2020, VA `0x55c600`, file `0x15c600`, ev
/// `ev_61f44f48df38c7adf53f19c11156d49f7aa118e34bc0a19a3e96d0dc696fb5f9`)
/// writes one state byte to `0x76fca0 + idx*0xb4` (record `+4` state byte
/// per `0x55b780` layout ev
/// `ev_f07adb90401707f98c13df413eb8502c19d9e7201d25c7dc6a77ab0d77128f29`)
/// when i32 index `idx <= DAT_0076fc98` and posts `(0x12, 0x7e4, idx, 0)`;
/// `FUN_0055c940` (2025, VA `0x55c940`, ev
/// `ev_482c2c0caa364bfad2cc0023ebf5f923800842148fba9654d354d78d252b5b5a`)
/// applies the same index guard, clears the row skill vector via
/// `FUN_00437500` and appends i32 count ids via `FUN_0047d8b0` before
/// posting `(0x12, 0x7e9, idx, 0)`. Index is the `0xb4` slot position,
/// so with one room (count 1) slot `0` updates and slot `3` (`> 1`) is
/// dropped. Archives absent -> skip cleanly.
/// WRONG CODE
#[test]
fn live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot() {
    if !archives_present() {
        println!("SKIP live_room_wire_2020_state_and_2025_skills_change_the_row_from_boot: install-root absent");
        return;
    }
    let (gateway, send) = spawn_wire_gateway();
    let mut session = boot_live_leg(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    assert_eq!(session.game_mut().listed_rooms()[0].number, 3);
    assert_eq!(session.game_mut().listed_rooms()[0].state_code, 1);

    send.send(
        RoomStateChanged {
            number: SLOT0_OF_ONE_ROOM_LIST,
            state_code: 2,
        }
        .encode(),
    )
    .unwrap();
    send.send(
        RoomSkillChanged {
            number: SLOT0_OF_ONE_ROOM_LIST,
            skills: vec![11, 22],
        }
        .encode(),
    )
    .unwrap();
    let reached = try_paint_until_row(&mut session, |session| {
        let row = &session.game_mut().listed_rooms()[0];
        row.state_code == 2 && row.skills == [11, 22]
    });
    assert!(
        reached,
        "slot-index 0 2020/2025 updates row 0 state and skills"
    );
    let row = session.game_mut().listed_rooms()[0].clone();
    assert_eq!(row.state_code, 2);
    assert_eq!(row.skills, [11, 22]);

    send.send(
        RoomStateChanged {
            number: OUT_OF_RANGE_SLOT_FOR_ONE_ROOM,
            state_code: 1,
        }
        .encode(),
    )
    .unwrap();
    send.send(
        RoomSkillChanged {
            number: OUT_OF_RANGE_SLOT_FOR_ONE_ROOM,
            skills: vec![99],
        }
        .encode(),
    )
    .unwrap();
    paint_turns(&mut session, 16);
    let after_oob = session.game_mut().listed_rooms()[0].clone();
    assert_eq!(after_oob.state_code, 2, "slot index 3 > count 1 is dropped");
    assert_eq!(
        after_oob.skills,
        [11, 22],
        "slot index 3 skills dropped too"
    );
    drop(send);
    finish(session, gateway.server);
}

/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `assemble_online_session` -> `OnlineSession::paint` ->
/// `OnlineSession::poll_wire_at` -> `OnlineSession::poll_lobby_chat` ->
/// `OnlineSession::drain_lobby_chat` -> `OnlineSession::apply_lobby_frame`
/// -> `OnlineSession::apply_room_descriptor` -> `OnlineSession::rewrite_room_row`
/// -> `ScreenGame::upsert_room` -> `paint_room_list`.
/// Exe `FUN_0055bcb0` (VA `0x55bcb0`, file `0x15bcb0`, batch ev
/// `ev_61f44f48df38c7adf53f19c11156d49f7aa118e34bc0a19a3e96d0dc696fb5f9`)
/// reads i32 slot index, guards signed `idx <= DAT_0076fc98`, then
/// writes title string to `0x76fca1 + idx*0xb4` (title at record `+5`),
/// three descriptor bytes (`+0x8d`, `+0x8e`, `+0x85`), second string to
/// `+0x45`, two level-limit bytes (`+0x92`, `+0x93` compared in row gate
/// `0x493a50`) and dword to `+0x88` (`0x76fd24`), then posts
/// `(0x12, 0x7d8, idx, 0)`. Row number lives at record `+0` (2003 reader
/// `0x55b780` ev `ev_f07adb90401707f98c13df413eb8502c19d9e7201d25c7dc6a77ab0d77128f29`),
/// so slot `0` renames the room-number-3 row and slot `3` is out of
/// range for a 1-room table. Codec field order/widths match this body.
/// Archives absent -> skip cleanly.
/// WRONG CODE
#[test]
fn live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board() {
    if !archives_present() {
        println!("SKIP live_room_wire_2008_descriptor_rewrite_reaches_the_painted_board: install-root absent");
        return;
    }
    let (gateway, send) = spawn_wire_gateway();
    let mut session = boot_live_leg(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    let before = paint_frame(&mut session);
    let change = RoomDescriptorChanged {
        number: SLOT0_OF_ONE_ROOM_LIST,
        title: "WireRenamed".to_owned(),
        descriptor_a: 2,
        descriptor_b: 3,
        descriptor_c: 4,
        secondary_title: "Stage".to_owned(),
        descriptor_d: 5,
        descriptor_e: 6,
        descriptor_word: 0x1234,
    };
    send.send(change.encode()).unwrap();
    let reached = try_paint_until_row(&mut session, |session| {
        session.game_mut().listed_rooms()[0].title == "WireRenamed"
    });
    assert!(reached, "slot-index 0 2008 renames row 0 title");
    let after = paint_frame(&mut session);
    assert_ne!(before, after, "the 2008 rename changed the painted board");

    send.send(
        RoomDescriptorChanged {
            number: OUT_OF_RANGE_SLOT_FOR_ONE_ROOM,
            title: "OutOfRangeTitle".to_owned(),
            descriptor_a: 0,
            descriptor_b: 0,
            descriptor_c: 0,
            secondary_title: String::new(),
            descriptor_d: 0,
            descriptor_e: 0,
            descriptor_word: 0,
        }
        .encode(),
    )
    .unwrap();
    paint_turns(&mut session, 16);
    assert_eq!(
        session.game_mut().listed_rooms()[0].title,
        "WireRenamed",
        "2008 slot index 3 beyond count 1 must not rewrite row 0"
    );
    drop(send);
    finish(session, gateway.server);
}
