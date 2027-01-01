#![cfg(test)]

//! Tier 3 wire legs for the Waiting answer family (#291).
//!
//! Each leg boots through the real connect entry, walks into Waiting
//! through pointer snapshots, then pushes one scripted gateway answer.
//! Missing `install-root` archives skip the leg cleanly (#0a3ba).

use std::io::Write;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use o2jam_net::frame::encode_frame;
use o2jam_net::message::{
    ExitWaitingAnswer, FreeMusicStatusAnswer, KeyModeDescriptorChanged, MusicLoaded,
    RoomDisappearedNotice, StartGameAnswer, WaitingMemberRows,
};
use o2jam_net::play::MemberReadyStateChanged;
use o2jam_net::rooms::RoomSlotUpdate;
use o2jam_net::testing::{fake_gateway, read_frame};
use o2jam_net::{
    AuthResponse, ChannelList, ChannelLoginResponse, JoinRoomResponse, Request, RoomList,
    WireMessage,
};
use o2jam_shell::screens::game::WaitingRoomDescriptor;
use o2jam_shell::GameLoop;

use crate::live_leg_support::{
    archives_present, boot_live_leg, channel_row, dismiss_splash, enter_room_by_clicks,
    information_ok_centre, join_waiting_by_click, joined_room, paint, paint_frame,
    read_frame_until_eof, room_row, MAX_SCREEN_PAINTS,
};
use crate::session::OnlineSession;

/// Boot gateway plus the two command channels a wire leg needs: the
/// 3003 answer signal and the scripted S2C queue.
struct WaitingWireGateway {
    port: u16,
    join_answer_written: Receiver<()>,
    script: Sender<Vec<u8>>,
    script_written: Receiver<()>,
    server: JoinHandle<()>,
}

impl WaitingWireGateway {
    /// Push one binary wire frame and wait until the gateway wrote it.
    fn push(&self, bytes: Vec<u8>) {
        self.script.send(bytes).unwrap();
        self.script_written.recv().unwrap();
    }
}

/// One boot handshake, then a join answer and a writer thread for the
/// scripted frames. The writer is separate because a waiting client
/// sends no frames after its 3002, so a read-only gateway loop could
/// never reach a queued answer.
fn spawn_waiting_wire_gateway(room: o2jam_net::JoinedRoom) -> WaitingWireGateway {
    let (reported_tx, _reported) = mpsc::channel();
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
                stream
                    .write_all(
                        &JoinRoomResponse {
                            result_code: 0,
                            room: Some(room.clone()),
                        }
                        .encode(),
                    )
                    .unwrap();
                join_tx.send(()).unwrap();
            }
            let _ = reported_tx.send(frame);
        }
        writer.join().unwrap();
    });
    WaitingWireGateway {
        port,
        join_answer_written,
        script,
        script_written,
        server,
    }
}

/// Walk from Planet to Waiting through the staged pointer path and
/// return a session with the scripted answer already queued.
fn boot_into_waiting(gateway: &WaitingWireGateway) -> OnlineSession {
    let mut session = boot_live_leg(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    join_waiting_by_click(&mut session, &gateway.join_answer_written);
    session
}

/// Paint until the boot walk reaches `want`; counting frames, not wall
/// time, keeps a loaded fleet out of the assertion.
fn paint_until_screen(session: &mut OnlineSession, want: o2jam_shell::Screen) {
    for _ in 0..MAX_SCREEN_PAINTS {
        if session.screen() == want {
            return;
        }
        paint(session);
    }
    panic!("live wire leg never reached {want:?}");
}

/// Close the client and the gateway; dropping the script sender ends
/// the writer thread so `server.join()` cannot hang.
fn finish(session: OnlineSession, gateway: WaitingWireGateway) {
    drop(session);
    drop(gateway.script);
    gateway.server.join().unwrap();
}

/// Paint until a staged wire field reaches `ready`. Counting frames,
/// not wall time, keeps a loaded fleet out of the assertion.
fn paint_until(session: &mut OnlineSession, ready: impl Fn(&mut OnlineSession) -> bool) {
    for _ in 0..MAX_SCREEN_PAINTS {
        if ready(session) {
            return;
        }
        paint(session);
    }
    panic!("live wire leg never staged the scripted fields");
}

/// Two synthetic OJNList rows: the first has level 20, the second
/// level 5. The 2035 cap is the only source that can reject the first
/// row before the auto-pick arm walks to the second.
fn two_level_catalog() -> Vec<u8> {
    [(757u32, 20u32), (758, 5)]
        .into_iter()
        .flat_map(|(song_id, level)| {
            let mut record = vec![0u8; 300];
            record[4..8].copy_from_slice(&song_id.to_le_bytes());
            record[8..11].copy_from_slice(b"ojn");
            record[20..24].copy_from_slice(&124f32.to_le_bytes());
            record[24..28].copy_from_slice(&level.to_le_bytes());
            record[112..117].copy_from_slice(b"First");
            record[176..180].copy_from_slice(b"Band");
            record[240..251].copy_from_slice(b"o2ma757.ojm");
            record
        })
        .collect()
}

/// CONFIRMED: `FUN_0055d700` (VA `0x55d700`, file `0x15d700`) on result 0
/// resets Waiting globals/seat words, releases occupied seats and calls
/// `FUN_00478c50(2)` (UI state 2); `FUN_00477990` case 2 constructs the
/// Room board scene (`FUN_0048e700`) and the nonzero result arm leaves
/// Waiting unchanged. Evidence
/// `ev_0aa371a1cb774bf102be8c75366b2a6e30bc86e53a5a19911f00a46886563e62`
/// and state switch `ev_a9df9d906043d5f29253922e0b34bd66b29e7fd58957072aa54b45b477d2fb4b`.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame`
/// -> `apply_exit_waiting_answer` -> `ScreenGame::enter_screen`.
#[test]
fn live_3006_answer_returns_the_waiting_room_to_the_board_from_boot() {
    if !archives_present() {
        println!("SKIP live_3006_answer_returns_the_waiting_room_to_the_board_from_boot: missing install-root interface archive");
        return;
    }
    let gateway = spawn_waiting_wire_gateway(joined_room(0, true));
    let mut session = boot_into_waiting(&gateway);
    let waiting_frame = paint_frame(&mut session);
    gateway.push(
        ExitWaitingAnswer {
            result: 0,
            tail: vec![],
        }
        .encode(),
    );
    paint_until_screen(&mut session, o2jam_shell::Screen::Room);
    let room_frame = paint_frame(&mut session);
    assert_ne!(waiting_frame, room_frame, "the Room board repainted");
    finish(session, gateway);
}

/// CONFIRMED: `FUN_0055f630` (VA `0x55f630`, file `0x15f630`) reads i32
/// result and, for result 0 with matching `0x768570` settings word
/// (`difficulty*12 + 1 + arena` or `arena + 0x25` when `0x7789d8 &
/// 0xf0000000 != 0`), sets local start state via `FUN_00540110(1)` when
/// `0x77cd33 == 0` and switches UI state via `FUN_00478c50(10)`; state
/// 10 constructs the Loading scene in `FUN_00477990` (`0x477990`).
/// `StartGameAnswer` result-0 wire body is 8 bytes (i32 + u32 seed),
/// matching the 4-byte result read plus `FUN_00541440` seed read.
/// Evidence `ev_0aa371a1cb774bf102be8c75366b2a6e30bc86e53a5a19911f00a46886563e62`
/// and state 10 scene switch `ev_a9df9d906043d5f29253922e0b34bd66b29e7fd58957072aa54b45b477d2fb4b`.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame`
/// -> `apply_start_game_answer` -> `OnlineSession::poll_start_at` -> `Screen::Loading`.
#[test]
fn live_4011_answer_enters_loading_from_boot() {
    if !archives_present() {
        println!("SKIP live_4011_answer_enters_loading_from_boot: missing install-root interface archive");
        return;
    }
    let gateway = spawn_waiting_wire_gateway(joined_room(0, true));
    let mut session = boot_into_waiting(&gateway);
    let waiting_frame = paint_frame(&mut session);
    gateway.push(StartGameAnswer { result: 0 }.encode());
    paint_until_screen(&mut session, o2jam_shell::Screen::Loading);
    let loading_frame = paint_frame(&mut session);
    assert_ne!(waiting_frame, loading_frame, "the Loading cover repainted");
    finish(session, gateway);
}

/// WRONG CODE: `FUN_0055f950` (VA `0x55f950`, file `0x15f950`, 4013)
/// reads member byte `local_5` and state byte `local_6`; for peer
/// `local_5 < 8` it writes `local_6` to `0x780fc0 + local_5*0x2190`
/// (= member record `0x77ee90 + slot*0x2190 + 0x2130`, the `playing_state`
/// field written by `FUN_00541670`, not `+0x217c` music state), for the
/// local member writes global `DAT_0077ee30` (`0x77cd00 + 0x2130`), calls
/// `FUN_00540110(4)`, increments loaded counter `0x7789f8`, and posts
/// `(0x12, 0xfad, member, 0)`. It never writes `+0x217c` (`0x78100c`).
/// Our production `apply_music_loaded` calls `set_member_music_state`
/// (`+0x217c` mirror) instead of `stage_member_playing_state` (`+0x2130`
/// mirror). With state byte 4, `FUN_004b2e30` (`0x780fc0` checked only
/// for `== 0` / `== 1`) changes no seat plate frame, so this guard pins
/// the field destinations and literal initial values rather than a
/// badge pixel delta. Evidence
/// `ev_0aa371a1cb774bf102be8c75366b2a6e30bc86e53a5a19911f00a46886563e62`,
/// `ev_cef495a471baca0ba7f7b05b8eb86582ce1488a2ccf65891a78cb3999459ec1f`
/// (`0x541670` `+0x2130` setter vs `0x541480` `+0x217c` setter), and
/// `ev_eae6f2283941df39fe44eac132aeee0102a4501c4013ab33332e1a974d34fc94`
/// (`FUN_004b2e30` seat refresh consumers).
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame` -> `apply_music_loaded`
/// -> `stage_member_playing_state` (needed patch).
#[test]
fn live_4013_stages_the_peer_loaded_state_from_boot() {
    if !archives_present() {
        println!("SKIP live_4013_stages_the_peer_loaded_state_from_boot: missing install-root interface archive");
        return;
    }
    let gateway = spawn_waiting_wire_gateway(joined_room(0, true));
    let mut session = boot_into_waiting(&gateway);
    assert_eq!(session.game_mut().member_music_state(1), Some(0));
    assert_eq!(
        session
            .game_mut()
            .staged_waiting_member(1)
            .map(|m| m.playing_state),
        Some(0)
    );
    gateway.push(
        MusicLoaded {
            member_id: 1,
            state: 4,
        }
        .encode(),
    );
    for _ in 0..MAX_SCREEN_PAINTS {
        if session
            .game_mut()
            .staged_waiting_member(1)
            .is_some_and(|m| m.playing_state == 4)
        {
            break;
        }
        paint(&mut session);
    }
    assert_eq!(
        session
            .game_mut()
            .staged_waiting_member(1)
            .map(|m| m.playing_state),
        Some(4),
        "4013 stores its state byte at member +0x2130"
    );
    assert_eq!(
        session.game_mut().member_music_state(1),
        Some(0),
        "4013 never writes the +0x217c music-state byte"
    );
    finish(session, gateway);
}

/// WRONG CODE: `FUN_0055ff00` (VA `0x55ff00`, file `0x15ff00`, 4029)
/// zeroes 8 flag bytes at `0x778a1e`, reads i32 count and per row u8
/// member + i32 value. For `member < 8` and `value == 1` it calls
/// `FUN_005411a0` (40-byte stat record into `+0x2142..0x2168`, `+0x20`,
/// `+0x24`, `+0x2c`, `+0x2128` — never `+0x217c`) and reads one extra
/// byte (`local_21` for a peer) that is not stored; it then marks the
/// flag byte indexed by the row's team byte and finally posts
/// `(0x12, 0xfbd, local_22, 0)`. `local_22` is only set on the local-seat
/// arm, so a peer's extra byte is discarded. Our production
/// `apply_waiting_member_rows` wrongly maps `row.state` to
/// `set_member_music_state` (`+0x217c`). Evidence
/// `ev_0aa371a1cb774bf102be8c75366b2a6e30bc86e53a5a19911f00a46886563e62`
/// and `FUN_005411a0` field reads `ev_b8483a2a3ad470575ad85c9542249a63dd2b30218318e4624b92105808b2e390`.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame` -> `apply_waiting_member_rows`.
#[test]
fn live_4029_stages_counted_member_rows_from_boot() {
    if !archives_present() {
        println!("SKIP live_4029_stages_counted_member_rows_from_boot: missing install-root interface archive");
        return;
    }
    let gateway = spawn_waiting_wire_gateway(joined_room(0, true));
    let mut session = boot_into_waiting(&gateway);
    assert_eq!(session.game_mut().member_music_state(1), Some(0));
    gateway.push(
        WaitingMemberRows {
            rows: vec![o2jam_net::message::WaitingMemberRow {
                member_id: 1,
                value: 1,
                state: Some(3),
            }],
        }
        .encode(),
    );
    for _ in 0..4 {
        paint(&mut session);
    }
    assert_eq!(
        session.game_mut().member_music_state(1),
        Some(0),
        "4029 never writes the peer's +0x217c music-state byte"
    );
    assert!(
        session.game_mut().staged_waiting_member(1).is_some(),
        "4029 keeps the occupied peer seated"
    );
    assert_eq!(session.screen(), o2jam_shell::Screen::Waiting);
    finish(session, gateway);
}

/// CONFIRMED: `FUN_0055f5b0` (VA `0x55f5b0`, file `0x15f5b0`, 4009)
/// reads member byte `< 8`; for a peer it sets `ECX = 0x77ee90 +
/// member*0x2190` and calls `FUN_00540d70` (reads one packet byte into
/// record `+0x32`, the ready byte that `FUN_004b5560` checks at
/// `0x77eec2` for unready peers), and posts `(0x12, 0xfa9, member, 0)`.
/// Shell `member.ready` drives `ReadyPlate` (`Wait_ReadyText.ojs`) frame 1.
/// Evidence `ev_d6bc8f9d1d0719820ac6e82945c826b1131c8375bd40b24f8a5e2726b551aa50`
/// (4009 assembly), `ev_cef495a471baca0ba7f7b05b8eb86582ce1488a2ccf65891a78cb3999459ec1f`
/// (`0x540d70` `+0x32` setter), `ev_c903a76a0aa0c05ff97d7d14a6e2c3ade2cb4fe006c28bfba3a428741ab84bbd`
/// (`0x4b5560` ready-byte gate), and `ev_d194ce18fcc8fa0cf974423cb3441f0201667bb3987c8a8b2033fe99250ee543`
/// (`FUN_0052a2b0` child slot 4 frame from `+0x84`).
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame` -> `apply_ready_echo`
/// -> `ScreenGame::set_member_ready` -> `paint_waiting_seat_marks`.
#[test]
fn live_4009_echo_lights_the_peer_ready_mark_from_boot() {
    if !archives_present() {
        println!("SKIP live_4009_echo_lights_the_peer_ready_mark_from_boot: missing install-root interface archive");
        return;
    }
    let gateway = spawn_waiting_wire_gateway(joined_room(0, false));
    let mut session = boot_into_waiting(&gateway);
    let before = paint_frame(&mut session);
    gateway.push(
        MemberReadyStateChanged {
            member_id: 1,
            ready: true,
        }
        .encode(),
    );
    for _ in 0..MAX_SCREEN_PAINTS {
        if session
            .game_mut()
            .staged_waiting_member(1)
            .is_some_and(|member| member.ready)
        {
            break;
        }
        paint(&mut session);
    }
    assert!(session
        .game_mut()
        .staged_waiting_member(1)
        .is_some_and(|member| member.ready));
    assert_ne!(
        before,
        paint_frame(&mut session),
        "the ready mark repainted"
    );
    finish(session, gateway);
}

/// CONFIRMED: `FUN_0055ca00` (VA `0x55ca00`, file `0x15ca00`, 3001)
/// reads two strings into `0x778954` and `0x778994`, five bytes into
/// `0x7789d4`/`d5`/`d6`/`e4`/`e6`, and one u16 flag word whose high nibble
/// `(w & 0xf000) << 16` is ORed into room-info word `0x7789d8` (not into
/// any room-row member word), then posts `(0x12, 0xbb9, 0, 0)`. It never
/// writes a room row member word, so `room_member_word(3)` stays `None`.
/// Evidence `ev_3e2fc8bb695ae3d628e3e897ac4a37154bfe9475c0adf3048918e3e2e496a2d4`
/// and assembly `ev_efe0571fda44627981bb041730c5972eed1b0770549c04212bd0dc65d6385103`.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame` -> `apply_key_mode_changed`
/// -> `stage_key_mode_descriptor` -> `ScreenGame::stage_waiting_descriptor`.
#[test]
fn live_3001_descriptor_frame_stages_the_waiting_room_descriptor_from_boot() {
    // Live caller chain: main.rs::run_play ->
    // connect::connect_and_login_with_transport -> assemble_online_session
    // -> boot pointer walk -> OnlineSession::paint -> poll_waiting_chat
    // -> drain_waiting_chat -> apply_waiting_frame -> apply_key_mode_changed
    // -> stage_key_mode_descriptor -> ScreenGame::stage_waiting_descriptor.
    // Exe FUN_0055ca00 (VA 0x55ca00, ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5)
    // writes no room row member word.
    // Archives absent -> skip cleanly (CI has no game data).
    if !archives_present() {
        println!("SKIP live_3001_descriptor_frame_stages_the_waiting_room_descriptor_from_boot: missing install-root interface archive");
        return;
    }
    let gateway = spawn_waiting_wire_gateway(joined_room(0, true));
    let mut session = boot_into_waiting(&gateway);
    gateway.push(
        KeyModeDescriptorChanged {
            first_string: "WireRoom".to_owned(),
            second_string: "WireSong".to_owned(),
            flag_bytes: [1, 2, 3, 4, 5],
            member_word_flag: 0xF123,
        }
        .encode(),
    );
    paint_until(&mut session, |session| {
        session.game_mut().waiting_descriptor().first_string == "WireRoom"
    });

    let expected = WaitingRoomDescriptor {
        first_string: "WireRoom".to_owned(),
        second_string: "WireSong".to_owned(),
        flag_bytes: [1, 2, 3, 4, 5],
    };
    assert_eq!(session.game_mut().waiting_descriptor(), &expected);
    assert_eq!(
        session.game_mut().room_member_word(3),
        None,
        "the 3001 handler writes no room row member word"
    );
    let pixels = paint_frame(&mut session);
    assert!(
        pixels.iter().any(|pixel| *pixel != 0),
        "the Waiting board painted after the descriptor frame"
    );
    finish(session, gateway);
}

/// CONFIRMED: `FUN_0055b6d0` (VA `0x55b6d0`, file `0x15b6d0`, 2035) reads
/// i32 result and only on result `0` reads one u8 level-cap byte into
/// `DAT_007798bc` (`0x7798bc`). Auto-pick `FUN_004b42d0` (VA `0x4b42d0`,
/// file `0xb42d0`, called from Waiting UI dispatcher `FUN_004b0a50`)
/// compares catalog level word `+0x1a8` against `(ushort)DAT_007798bc`
/// (accepting `0` or `<= cap`) for the master, selects a fitting row and
/// posts `4000` via vtable `+0x5c`. This leg drives two 3007-triggered
/// auto-pick passes with a staged two-row catalog (level 20 then level 5)
/// and `level_cap: 7`. Evidence
/// `ev_b8483a2a3ad470575ad85c9542249a63dd2b30218318e4624b92105808b2e390`,
/// cap xrefs `ev_ca1454f3b073776bce4224342807f93829009c3f199880cefc956f8714f5f9ac`,
/// and caller `ev_5cc6045528494784e9fce25cfa1cd4c12efe560e02536dc2b6b56c93212c23bf`.
/// The queued 4000 outbox entry after the first pick is consumed before
/// the cap frame so its select-attempt drain cannot eat the next frame.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame`
/// -> `apply_free_music_status` -> `ScreenGame::set_auto_pick_level_cap`,
/// then `apply_user_left` -> `apply_auto_pick_after_seat_change` -> `ScreenGame::auto_pick_waiting_song`.
#[test]
fn live_2035_cap_changes_the_auto_picked_row_from_boot() {
    if !archives_present() {
        println!("SKIP live_2035_cap_changes_the_auto_picked_row_from_boot: missing install-root interface archive");
        return;
    }
    let mut room = joined_room(0, true);
    room.music_id = 0;
    let gateway = spawn_waiting_wire_gateway(room);
    let mut session = boot_into_waiting(&gateway);
    let catalog_blob = two_level_catalog();
    let catalog = o2jam_file::parse_ojn_list(&catalog_blob).unwrap();
    session.game_mut().set_song_catalog(&catalog);

    let leave = encode_frame(3007, &[1, 0, 0, 0, 0, 0, 0, 0]);
    gateway.push(leave.clone());
    paint_until(&mut session, |session| {
        session.game_mut().room_music_id() == Some(757)
    });
    assert_eq!(
        session.game_mut().room_music_id(),
        Some(757),
        "without a ceiling the first catalog row wins"
    );
    assert!(session.game_mut().take_music_send().is_some());

    gateway.push(
        FreeMusicStatusAnswer {
            result: 0,
            level_cap: Some(7),
        }
        .encode(),
    );
    gateway.push(leave);
    paint_until(&mut session, |session| {
        session.game_mut().room_music_id() == Some(758)
    });
    assert_eq!(
        session.game_mut().room_music_id(),
        Some(758),
        "the 2035 ceiling rejects level 20 and picks the level 5 row"
    );
    finish(session, gateway);
}

/// WRONG CODE: `FUN_0055e120` (VA `0x55e120`, file `0x15e120`, 3009)
/// action 3 with `index < 8`, `index != DAT_0077cd04`, and
/// `FUN_00478a00() == 5` (UI state 5 = Waiting with active scene match)
/// formats `0x64da3c` (`[정보] %s님이 강퇴 당하셨습니다.`) with seat nickname
/// `0x77ee95 + index*0x2190`, clears occupancy `0x778a16[index] = 0`,
/// calls `FUN_0053fd10`, decrements `0x7789ec`, appends the line through
/// `FUN_00479010(text, 0, 5)` and posts `(0x12, 0xbc1, index, 3)`. The
/// `FUN_00479010` queue (`manager+0x17c` strings, `+0x18c` tags) is
/// drained by Waiting pump `FUN_004b9dc0` whose `tag & 0xffff == 0` arm
/// calls chat list writer `FUN_004bb6c0` (`0x129fc9` ink). It is a
/// Waiting chat line, NOT an Information sheet. Shell production stages
/// `waiting_wire_sheet` via `stage_player_kicked_caption` and never
/// clears the seat from `game.waiting`. Evidence
/// `ev_3e2fc8bb695ae3d628e3e897ac4a37154bfe9475c0adf3048918e3e2e496a2d4`
/// (`0x55e120`), string `ev_7fe15618d7db18dc0d6fd6d69f75f64c00be9f2fd9b8c2ed4c017e2f1da771d3`,
/// queue push `ev_639e7d97626850498f7029c2607d5a519219804c8a7b134fd4595a97ada8b3a1`,
/// pop helper `ev_aaa694814b61cb1867a4620c4c0a8e5311a3b1c55d1f6035573b28176bbf7773`,
/// and Waiting drain `ev_52c13a6736555c1cd20dd53ecc767b4838c0230253b54dbb37882697b1fb9504`.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame` -> `apply_slot_update`
/// -> `ScreenGame::clear_waiting_member_seat` + waiting chat append (needed patch).
#[test]
fn live_3009_kick_shows_the_staged_member_nickname_from_boot() {
    if !archives_present() {
        println!("SKIP live_3009_kick_shows_the_staged_member_nickname_from_boot: missing install-root interface archive");
        return;
    }
    let mut room = joined_room(0, true);
    room.slots[1]
        .member
        .as_mut()
        .expect("the join answer seats the peer")
        .nickname = "KICKME".to_owned();
    let gateway = spawn_waiting_wire_gateway(room);
    let mut session = boot_into_waiting(&gateway);
    let before = paint_frame(&mut session);
    gateway.push(
        RoomSlotUpdate {
            index: 1,
            action_code: 3,
        }
        .encode(),
    );
    // Exe 0x55e120 formats the whole 0x64da3c line and appends the raw
    // string (ev_eba9fe94f23fa8df3f349286add5789f637e83bca736f6035afef7a9b1e12597,
    // ev_ad99465a270f02175f087e722fa273d61d85b0a45aca0a08762ddd50b2fd2a42,
    // sink ev_2f8a1708c25420d828e2ce359868519d382bf14b832bf5d0bcc96c4c320bf648).
    for _ in 0..MAX_SCREEN_PAINTS {
        let row_arrived = session.game_mut().waiting_chat().iter().any(|row| {
            o2jam_shell::screens::paint::waiting_chat_row_text(row)
                == "[정보] KICKME님이 강퇴 당하셨습니다."
        });
        if row_arrived || session.game_mut().waiting_wire_caption_text().is_some() {
            break;
        }
        paint(&mut session);
    }
    let rendered_kick: Vec<String> = session
        .game_mut()
        .waiting_chat()
        .iter()
        .map(o2jam_shell::screens::paint::waiting_chat_row_text)
        .filter(|line| line.contains("강퇴"))
        .collect();
    assert_eq!(
        rendered_kick,
        vec!["[정보] KICKME님이 강퇴 당하셨습니다.".to_string()],
        "rendered 3009 kick row is the raw 0x64da3c line with no double [정보] prefix"
    );
    assert!(
        session.game_mut().staged_waiting_member(1).is_none(),
        "3009 clears occupancy of the evicted seat"
    );
    assert_eq!(
        session.game_mut().waiting_wire_caption_text(),
        None,
        "3009 posts to chat, not to an Information sheet"
    );
    assert_eq!(session.screen(), o2jam_shell::Screen::Waiting);
    assert_ne!(before, paint_frame(&mut session));
    finish(session, gateway);
}

/// WRONG CODE: `FUN_0055f210` (VA `0x55f210`, file `0x15f210`, 3014)
/// reads no packet body, resets the five seat globals, loops occupied
/// seats through `FUN_0053fd10`, calls `FUN_00485dd0`, switches UI state
/// to 2 via `FUN_00478c50(2)` (state 2 constructs Room board scene
/// `FUN_0048e700` in `FUN_00477990`), and posts `(0x10, 1, caption
/// 0x64daa4, 0)` via `FUN_00478d50`. `FUN_00476020` drains type `0x10`
/// into `FUN_00478c90(local_10 = 1, 0, caption, 0)` (`CDInformation` via
/// `FUN_00476330` case 1 `FUN_00433ba0`), a modal one-OK Information
/// sheet over the Room board — not a Waiting notice line. Shell
/// production `apply_room_disappeared_notice` stays on `Screen::Waiting`
/// and stages `waiting_notice`. Evidence
/// `ev_0aa371a1cb774bf102be8c75366b2a6e30bc86e53a5a19911f00a46886563e62`,
/// and `0x10` drain + state-2 scene switch
/// `ev_a9df9d906043d5f29253922e0b34bd66b29e7fd58957072aa54b45b477d2fb4b`,
/// modal pump `ev_0ad10e31635e9b4c5bcf2a591f95487a3a546d9be5b369d61318158e8daeeed9`.
/// Literal string bytes `ev_7fe15618d7db18dc0d6fd6d69f75f64c00be9f2fd9b8c2ed4c017e2f1da771d3`.
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame`
/// -> `apply_room_disappeared_notice` -> `ScreenGame::enter_screen(Room)`
/// + modal `CDInformation` caption sheet (needed patch).
#[test]
fn live_3014_shows_the_room_disappeared_caption_from_boot() {
    if !archives_present() {
        println!("SKIP live_3014_shows_the_room_disappeared_caption_from_boot: missing install-root interface archive");
        return;
    }
    let gateway = spawn_waiting_wire_gateway(joined_room(0, true));
    let mut session = boot_into_waiting(&gateway);
    let before = paint_frame(&mut session);
    gateway.push(RoomDisappearedNotice { tail: vec![] }.encode());
    for _ in 0..MAX_SCREEN_PAINTS {
        if session.screen() == o2jam_shell::Screen::Room
            && session.game_mut().waiting_wire_caption_text().is_some()
        {
            break;
        }
        paint(&mut session);
    }
    assert_eq!(
        session.screen(),
        o2jam_shell::Screen::Room,
        "3014 switches UI state to 2 (Room board), not Waiting"
    );
    assert_eq!(
        session.game_mut().waiting_wire_caption_text().as_deref(),
        Some("공연대기실이 사라졌습니다."),
        "3014 posts the pinned 0x64daa4 caption on an Information sheet"
    );
    assert!(session.game_mut().dialog_owns_input());
    assert!(
        session.game_mut().staged_waiting_member(1).is_none(),
        "3014 released the staged peer seat"
    );
    assert_ne!(before, paint_frame(&mut session));

    let (ok_x, ok_y) = information_ok_centre();
    session.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(ok_x, ok_y));
    paint(&mut session);
    assert!(
        !session.game_mut().dialog_owns_input(),
        "OK dismisses the sheet"
    );
    assert_eq!(session.game_mut().waiting_wire_caption_text(), None);
    assert_eq!(session.screen(), o2jam_shell::Screen::Room);
    finish(session, gateway);
}

/// WRONG CODE: `FUN_0055f630` (VA `0x55f630`, file `0x15f630`, 4011)
/// result-0 settings mismatch (`0x768570` differs from `difficulty*12 +
/// 1 + arena` or random `arena + 0x25`) sets local flag and posts
/// `FUN_00478c90(1, 0xffe, caption 0x64dac0, 0)` without calling
/// `FUN_00478c50(10)`. `FUN_00478c90` type 1 enters `FUN_00476330`
/// case 1 -> `FUN_00433ba0` (`CDInformation::vftable`), a modal one-OK
/// Information sheet, and Waiting UI state 5 is kept. Shell production
/// calls `stage_waiting_wire_caption` which only sets non-modal
/// `waiting_notice` (`dialog_owns_input() == false`). Evidence
/// `ev_0aa371a1cb774bf102be8c75366b2a6e30bc86e53a5a19911f00a46886563e62`,
/// dialog pump `ev_0ad10e31635e9b4c5bcf2a591f95487a3a546d9be5b369d61318158e8daeeed9`,
/// `CDInformation` ctor `ev_504ab2b1155dd6131ba5f164a09aae618072decf655d8507ff85abcc19ca7b91`,
/// and string `ev_7fe15618d7db18dc0d6fd6d69f75f64c00be9f2fd9b8c2ed4c017e2f1da771d3`.
/// The writer of `0x768570` stays OPEN in the shell, so the leg stages
/// mismatching word 999 (expected is `0*12 + 1 + 1 = 2`).
/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
/// -> `drain_waiting_chat` -> `apply_waiting_frame` -> `apply_start_game_answer`
/// -> `start_settings_word_mismatches` -> modal `CDInformation` sheet (needed patch).
#[test]
fn live_4011_settings_mismatch_posts_the_config_error_sheet_from_boot() {
    if !archives_present() {
        println!("SKIP live_4011_settings_mismatch_posts_the_config_error_sheet_from_boot: missing install-root interface archive");
        return;
    }
    let gateway = spawn_waiting_wire_gateway(joined_room(0, true));
    let mut session = boot_into_waiting(&gateway);
    session.game_mut().set_room_settings_word(Some(999));
    let before = paint_frame(&mut session);
    gateway.push(StartGameAnswer { result: 0 }.encode());
    for _ in 0..MAX_SCREEN_PAINTS {
        if session.game_mut().waiting_wire_caption_text().is_some() {
            break;
        }
        paint(&mut session);
    }
    assert_eq!(
        session.game_mut().waiting_wire_caption_text().as_deref(),
        Some("게임설정 조작 오류로 게임을 중단합니다.."),
        "4011 mismatch posts caption 0x64dac0 on the Information sheet"
    );
    assert!(
        session.game_mut().dialog_owns_input(),
        "FUN_00478c90 type 1 opens a modal CDInformation sheet"
    );
    assert_eq!(session.screen(), o2jam_shell::Screen::Waiting);
    assert_ne!(before, paint_frame(&mut session));

    let (ok_x, ok_y) = information_ok_centre();
    session.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(ok_x, ok_y));
    paint(&mut session);
    assert!(
        !session.game_mut().dialog_owns_input(),
        "OK dismisses the sheet"
    );
    assert_eq!(session.game_mut().waiting_wire_caption_text(), None);
    assert_eq!(session.screen(), o2jam_shell::Screen::Waiting);
    finish(session, gateway);
}
