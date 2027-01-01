#![cfg(test)]

//! Tier 3 wire legs for the Waiting/Room session tail (stories #956,
//! #962, #1015, #1017, #1018). Each leg boots through the real connect
//! entry, walks into Waiting through staged pointer snapshots, then
//! pushes one scripted gateway answer. Missing `install-root`
//! archives skip the leg cleanly (CI has no game data, #0a3ba).

use std::io::Write;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use o2jam_net::message::MemberStateChanged;
use o2jam_net::testing::{fake_gateway, read_frame};
use o2jam_net::{
    AuthResponse, ChannelList, ChannelLoginResponse, JoinRoomResponse, Request, RoomList,
    WireMessage,
};
use o2jam_shell::screens::game::JoinAnswerRefusal;
use o2jam_shell::{GameLoop, InputSnapshot, Screen};

use crate::live_leg_support::{
    archives_present, boot_live_leg, channel_row, click_staged, dismiss_splash,
    enter_room_by_clicks, information_ok_centre, join_waiting_by_click, joined_room, paint,
    paint_frame, read_frame_until_eof, room_row, MAX_SCREEN_PAINTS,
};
use crate::session::OnlineSession;

/// Boot gateway with a separate writer for scripted S2C frames. The
/// Waiting client sends no frame after its 3002, so a read-only loop
/// could never reach a queued answer.
struct TailWireGateway {
    port: u16,
    join_answer_written: Receiver<()>,
    script: Sender<Vec<u8>>,
    script_written: Receiver<()>,
    server: JoinHandle<()>,
}

impl TailWireGateway {
    /// Push one whole wire frame and wait for the gateway to write it.
    fn push(&self, bytes: Vec<u8>) {
        self.script.send(bytes).unwrap();
        self.script_written.recv().unwrap();
    }
}

fn spawn_tail_wire_gateway(room: o2jam_net::JoinedRoom) -> TailWireGateway {
    spawn_tail_wire_gateway_with_join_refusal(room, None)
}

/// Every join answers with `refusal`; room entry itself sends no
/// 3002, so the first join is the staged row press.
fn spawn_tail_wire_gateway_with_join_refusal(
    room: o2jam_net::JoinedRoom,
    refusal: Option<i32>,
) -> TailWireGateway {
    let (join_tx, join_answer_written) = mpsc::channel();
    let (script, script_rx) = mpsc::channel::<Vec<u8>>();
    let (script_written_tx, script_written) = mpsc::channel();
    let (port, server) = fake_gateway(move |mut stream: std::net::TcpStream| {
        assert_eq!(read_frame(&mut stream).id, Request::Authorize.id());
        stream
            .write_all(
                &AuthResponse {
                    result_code: 0,
                    tail: Vec::new(),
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

        let mut writer = stream.try_clone().unwrap();
        let writer = thread::spawn(move || {
            for frame in script_rx {
                writer.write_all(&frame).unwrap();
                script_written_tx.send(()).unwrap();
            }
        });
        while let Some(frame) = read_frame_until_eof(&mut stream) {
            if frame.id == Request::JoinWaiting.id() {
                let answer = match refusal {
                    Some(code) => JoinRoomResponse {
                        result_code: u32::from_le_bytes(code.to_le_bytes()),
                        room: None,
                    },
                    None => JoinRoomResponse {
                        result_code: 0,
                        room: Some(room.clone()),
                    },
                };
                stream.write_all(&answer.encode()).unwrap();
                join_tx.send(()).unwrap();
            }
        }
        writer.join().unwrap();
    });
    TailWireGateway {
        port,
        join_answer_written,
        script,
        script_written,
        server,
    }
}

fn boot_waiting_leg(gateway: &TailWireGateway) -> OnlineSession {
    let mut session = boot_live_leg(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    join_waiting_by_click(&mut session, &gateway.join_answer_written);
    session
}

fn finish(session: OnlineSession, gateway: TailWireGateway) {
    drop(session);
    drop(gateway.script);
    gateway.server.join().unwrap();
}

/// Boot into Room through pointer snapshots; room entry sends no
/// 3002 here, so the first staged row press owns the refusal.
fn boot_room_before_refused_row(port: u16) -> OnlineSession {
    let mut session = boot_live_leg(port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    session
}

fn changed_pixels(before: &[u32], after: &[u32]) -> usize {
    assert_eq!(before.len(), after.len());
    before
        .iter()
        .zip(after)
        .filter(|(left, right)| left != right)
        .count()
}

fn press_refused_row_and_await_answer(session: &mut OnlineSession, gateway: &TailWireGateway) {
    click_staged(session, Screen::Room, "IDC_BUTTON_SROOM_EXBUTTON1");
    paint(session);
    gateway
        .join_answer_written
        .recv_timeout(Duration::from_secs(5))
        .expect("the row press was answered by a refusal");
    paint(session);
}

/// CONFIRMED: `FUN_0055cad0` (VA `0x55cad0`, file `0x15cad0`, 3003) case
/// `-6` (also `-4`) posts `FUN_00478c90(1, 0, caption 0x64d9a0, 0)` and
/// parent/UI event `(0x12, 0xbbb, 0, 0)` without switching UI state.
/// Caption at `0x64d9a0` is CP949 "방인원이 모두 찼습니다."
/// (`JoinAnswerRefusal::RoomFull` covers both `-6` and `-4`).
/// `FUN_00478c90` type 1 enters modal dialog pump `FUN_00476330` case 1
/// which constructs `CDInformation` (`FUN_00433ba0` setting
/// `CDInformation::vftable`) and mounts it through its open/create
/// virtuals. Shell stages `JoinAnswerRefusal::RoomFull`, owns input
/// (`dialog_owns_input`) and paints `paint_information_message` over
/// `Screen::Room`. Evidence
/// `ev_aba7907466c7e7bfb6b277ef309f0f7f5ed4b34c379369feb5cef14a20d72edd`
/// (`0x55cad0`), caption bytes `ev_7fe15618d7db18dc0d6fd6d69f75f64c00be9f2fd9b8c2ed4c017e2f1da771d3`,
/// `FUN_00478c90` queue assembly `ev_71a1586080bd77b094041e9483f20c926ca1b00b0dc65777b93b1b9f42cf4646`,
/// pump case 1 `ev_0ad10e31635e9b4c5bcf2a591f95487a3a546d9be5b369d61318158e8daeeed9`,
/// and `CDInformation` ctor `ev_504ab2b1155dd6131ba5f164a09aae618072decf655d8507ff85abcc19ca7b91`.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `paint_at_instant` -> `poll_wire_at`
/// -> `poll_attempts` -> `poll_room_join` -> `drain_room_join`
/// -> `stage_3003_refusal` -> `ScreenGame::stage_join_answer_refusal`.
#[test]
fn live_3003_refusal_posts_the_pinned_full_room_sheet_from_boot() {
    if !archives_present() {
        println!("SKIP live_3003_refusal_posts_the_pinned_full_room_sheet_from_boot: missing install-root interface archive");
        return;
    }
    let gateway = spawn_tail_wire_gateway_with_join_refusal(joined_room(0, true), Some(-6));
    let mut session = boot_room_before_refused_row(gateway.port);
    let before = paint_frame(&mut session);
    press_refused_row_and_await_answer(&mut session, &gateway);

    assert_eq!(session.screen(), Screen::Room, "a refusal stays in Room");
    assert!(
        session.game_mut().dialog_owns_input(),
        "the 3003 refusal owns the next click"
    );
    assert_eq!(
        session.game_mut().join_answer_refusal(),
        Some(JoinAnswerRefusal::RoomFull),
        "the pinned room-full caption is staged"
    );
    assert!(
        changed_pixels(&before, &paint_frame(&mut session)) > 0,
        "the refusal sheet paints over the Room board"
    );
    finish(session, gateway);
}

/// CONFIRMED: the 3003 `-6` caption arrives through `FUN_00478c90(1, 0,
/// 0x64d9a0, 0)` -> `FUN_00476330` case 1 `CDInformation` (a modal one-OK
/// Information sheet); its OK arm closes the sheet locally through the
/// dialog close path (type `100` close in `FUN_00476330` destroys the
/// modal stack entry without a socket write), leaving `Screen::Room`.
/// Shell `click_dispatch` checks `information_ok_hit` while
/// `join_answer_refusal` is set, calls `clear_join_answer_refusal` and
/// returns before screen dispatch, so no 3002 or other wire frame is
/// queued. Evidence
/// `ev_aba7907466c7e7bfb6b277ef309f0f7f5ed4b34c379369feb5cef14a20d72edd`,
/// `ev_0ad10e31635e9b4c5bcf2a591f95487a3a546d9be5b369d61318158e8daeeed9`
/// (case 1 mount and case 100 modal teardown), and `CDInformation` ctor
/// `ev_504ab2b1155dd6131ba5f164a09aae618072decf655d8507ff85abcc19ca7b91`.
/// Live chain: `main.rs::run_play` -> `OnlineSession::ingest_snapshot`
/// -> `ScreenGame::ingest_snapshot` -> `ScreenGame::apply_pointer_up`
/// -> `ScreenGame::click_dispatch` -> `information_ok_hit`
/// -> `ScreenGame::clear_join_answer_refusal`.
#[test]
fn live_3003_refusal_ok_dismisses_the_sheet_without_a_new_wire_frame() {
    if !archives_present() {
        println!("SKIP live_3003_refusal_ok_dismisses_the_sheet_without_a_new_wire_frame: missing install-root interface archive");
        return;
    }
    let gateway = spawn_tail_wire_gateway_with_join_refusal(joined_room(0, true), Some(-6));
    let mut session = boot_room_before_refused_row(gateway.port);
    press_refused_row_and_await_answer(&mut session, &gateway);
    assert!(
        session.game_mut().dialog_owns_input(),
        "the sheet is up before OK"
    );
    let before_ok = paint_frame(&mut session);
    let (ok_x, ok_y) = information_ok_centre();
    session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));

    assert!(
        !session.game_mut().dialog_owns_input(),
        "OK hands input back to the Room board"
    );
    assert_eq!(
        session.game_mut().join_answer_refusal(),
        None,
        "OK clears the staged caption"
    );
    assert!(
        changed_pixels(&before_ok, &paint_frame(&mut session)) > 0,
        "OK removes the painted sheet"
    );
    assert!(
        gateway.join_answer_written.try_recv().is_err(),
        "the dismissal posts no further join"
    );
    finish(session, gateway);
}

/// CONFIRMED: `FUN_00560960` (VA `0x560960`, file `0x160960`, 4026)
/// assembly reads member byte `[EBP-0x1]` and guards `< 8` (`0x560979
/// JL 0x56097d`, else jump to end `0x5609fb`); for peer it computes
/// `ECX = 0x77ee90 + member*0x2190` and calls `FUN_00541670` (reads u8
/// into `+0x2130` playing byte) then `FUN_00541480` (reads u8 into
/// `+0x217c` music byte) and posts `(0x12, 0xfba, member, 0)`. Shell
/// `apply_member_state_changed` maps `[member, playing_state=1,
/// music_state=4]` to `stage_member_playing_state(1, 1)` and
/// `stage_member_music_state(1, 4)`, and both seat marks repaint.
/// Evidence `ev_c285f8e0e3b1c4023caebc0aa3dedd3dcfa791fce8b40e93580c83591175f56e`
/// (`0x560960` assembly) and setter decompiles
/// `ev_cef495a471baca0ba7f7b05b8eb86582ce1488a2ccf65891a78cb3999459ec1f`.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `paint_at_instant` -> `poll_wire_at`
/// -> `poll_waiting_chat` -> `drain_waiting_chat` -> `apply_waiting_frame`
/// -> `apply_member_state_changed` -> `stage_member_playing_state` +
/// `stage_member_music_state` -> `paint_waiting_seat_marks`.
#[test]
fn live_4026_three_byte_state_marks_the_peer_seat_from_boot() {
    if !archives_present() {
        println!("SKIP live_4026_three_byte_state_marks_the_peer_seat_from_boot: missing install-root interface archive");
        return;
    }
    let gateway = spawn_tail_wire_gateway(joined_room(0, true));
    let mut session = boot_waiting_leg(&gateway);
    let before = paint_frame(&mut session);
    gateway.push(
        MemberStateChanged {
            member_id: 1,
            playing_state: 1,
            music_state: 4,
        }
        .encode(),
    );
    for _ in 0..MAX_SCREEN_PAINTS {
        if session
            .game_mut()
            .staged_waiting_member(1)
            .is_some_and(|member| member.playing_state == 1 && member.music_state == 4)
        {
            break;
        }
        paint(&mut session);
    }
    let staged = session.game_mut().staged_waiting_member(1).unwrap();
    assert_eq!(staged.playing_state, 1, "the PLAYING mark's wire word");
    assert_eq!(staged.music_state, 4, "the DOWNLOADING badge's wire word");
    assert_ne!(before, paint_frame(&mut session), "the seat repainted");
    finish(session, gateway);
}
