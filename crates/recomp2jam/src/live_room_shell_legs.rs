#![cfg(test)]

//! Tier 3 shell legs for the Room/Waiting hand-offs (#951, #955).
//!
//! Every leg boots through the real connect entry with a scripted
//! gateway, walks to Waiting through pointer snapshots, and reads the
//! pixels the shell paints from the staged 3003 snapshot. Missing
//! installed archives skip each leg cleanly (CI has no game data).

use o2jam_net::{JoinedRoom, RoomMember, RoomSlot, RoomSlotState};
use o2jam_render::{Rect, NATIVE_WIDTH};
use o2jam_shell::{GameLoop, InputSnapshot, Screen};

use crate::live_leg_support::*;

/// One 3003 snapshot with the two fields under test varied: the peer's
/// gender byte and the local member's raw wire team. All other fields
/// stay identical so a pixel delta names one of those two sources.
fn scripted_shell_room(
    peer_gender: u8,
    local_wire_team: u8,
    local_seat_in_tail: bool,
) -> JoinedRoom {
    let member = |nickname: &str, gender: u8, team: u8, master: bool| RoomMember {
        nickname: nickname.to_owned(),
        level: 12,
        gender,
        gem: 900,
        master,
        team,
        ready: true,
        music_state: 0,
        // The installed naked kit has different male/female bodies;
        // keeping equipment empty isolates the gender source.
        equipment: [0; 17],
        music_ids: Vec::new(),
        cash_point: 1000,
        free_pass: 0,
        playing_state: 0,
        administrator: false,
        super_manager: false,
    };
    let slots = (0..7u8)
        .map(|index| RoomSlot {
            index,
            state_code: if index < 2 {
                RoomSlotState::Occupied as i32
            } else {
                RoomSlotState::Unoccupied as i32
            },
            // The derived-team leg carries the local member in slot 0;
            // the figure leg uses a pure peer tail so its gender byte
            // owns the first wire member.
            member: match index {
                0 => Some(if local_seat_in_tail {
                    member("HOST", 0, local_wire_team, true)
                } else {
                    member("PEER", peer_gender, 0, false)
                }),
                1 => Some(if local_seat_in_tail {
                    member("PEER", peer_gender, 0, false)
                } else {
                    member("PEER2", 0, 0, false)
                }),
                _ => None,
            },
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
        champion: None,
        champion_streak: None,
    }
}

/// Boot the scripted snapshot through a real gateway and enter Waiting
/// only by pointer snapshots and the 3003 answer.
fn boot_shell_leg(room: JoinedRoom) -> (crate::session::OnlineSession, LiveLegGateway) {
    let gateway = spawn_live_leg_gateway(room);
    let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    join_waiting_by_click(&mut session, &gateway.join_answer_written);
    assert_eq!(session.screen(), Screen::Waiting);
    (session, gateway)
}

/// Native pixels of one staged control, read from the same frame the
/// window paints.
fn staged_pixels(session: &mut crate::session::OnlineSession, id: &str) -> Vec<u32> {
    let rect = session
        .game_mut()
        .scene_placements(Screen::Waiting)
        .iter()
        .find(|placed| placed.id == id)
        .unwrap_or_else(|| panic!("no staged placement {id}"))
        .rect;
    let frame = paint_frame(session);
    let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
    let top = usize::try_from(rect.y).expect("rect top fits usize");
    let left = usize::try_from(rect.x).expect("rect left fits usize");
    let rows = usize::try_from(rect.h).expect("rect height fits usize");
    let columns = usize::try_from(rect.w).expect("rect width fits usize");
    (top..top + rows)
        .flat_map(|y| (left..left + columns).map(move |x| (y, x)))
        .map(|(y, x)| frame[y * width + x])
        .collect()
}

/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `assemble_online_session` -> `OnlineSession::poll_wire_at` (3003)
/// -> `ScreenGame::set_joined_room` -> `stage_seat_figures` ->
/// `ScreenGame::paint_at` -> `paint_waiting_seat_avatars`. Exe gender
/// reader `FUN_00540c90` (ev
/// `ev_2f33caac723caf3aa0c6f40a05fa98aaf41e36414e3aee06f5cf1655f9f49344`)
/// passes the raw u8 to `FUN_0053fe50` (ev
/// `ev_35da6ed8f6fbe490634808b6994e3c6fe9842208937afc8462cab02fe012a9d4`),
/// which stores the byte at `+0x28` and selects default base figure
/// `0x24` for byte `0` and `0x23` for every nonzero byte (so byte `2`
/// takes the nonzero branch), reached from 3003 slot loop `0x55cad0`
/// (ev `ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`).
/// Cover 1 (`waiting_avatar(1)` / `COVERAVATAR2`) is the staged peer
/// cover produced by the boot without manual `set_waiting_avatar`
/// rewrites. Archives absent -> skip cleanly.
/// CONFIRMED
#[test]
fn live_room_nonzero_gender_byte_paints_the_paired_seat_figure() {
    if !archives_present() {
        println!("SKIP live_room_nonzero_gender_byte_paints_the_paired_seat_figure: missing install-root interface archive");
        return;
    }
    let (mut female, female_gateway) = boot_shell_leg(scripted_shell_room(0, 0, false));
    assert!(female.game_mut().waiting_avatar(1).is_some());
    let female_pixels = staged_pixels(&mut female, "IDC_IMAGE_SWAIT_COVERAVATAR2");
    finish(female, female_gateway.server);

    let (mut other, other_gateway) = boot_shell_leg(scripted_shell_room(2, 0, false));
    assert!(other.game_mut().waiting_avatar(1).is_some());
    let other_pixels = staged_pixels(&mut other, "IDC_IMAGE_SWAIT_COVERAVATAR2");
    assert_ne!(
        female_pixels, other_pixels,
        "gender byte 2 must select the paired nonzero-gender seat art"
    );
    finish(other, other_gateway.server);
}

/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `assemble_online_session` -> `OnlineSession::poll_wire_at` (3003)
/// -> `ScreenGame::set_joined_room` -> `staged_seats` ->
/// `ScreenGame::paint_at` -> `paint_waiting_seat_marks`. Exe team field
/// reader `FUN_00540d40` (ev
/// `ev_69724e9788d538825562a6c5427d8dc942821a38419645b33f25086ca3383dbc`)
/// stores `wire team + 1` at seat record `+0x31` (`staged_derived_team(3) == 4`
/// literal pin), called from 3003 (`ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`);
/// team plate writer `FUN_0052acf0` (ev
/// `ev_35da6ed8f6fbe490634808b6994e3c6fe9842208937afc8462cab02fe012a9d4`)
/// feeds the seat refresh `0x4b2e30` (ev
/// `ev_19ace17ddb0580096eab0864db531f5e47790a37ad276f6bbe690259f9fba7d4`).
/// `RoomMember.team` keeps raw wire `3` and the plate derives once.
/// Archives absent -> skip cleanly.
/// CONFIRMED
#[test]
fn live_room_derived_team_plate_differs_from_the_raw_wire_seat_team() {
    if !archives_present() {
        println!("SKIP live_room_derived_team_plate_differs_from_the_raw_wire_seat_team: missing install-root interface archive");
        return;
    }
    assert_eq!(
        o2jam_shell::screens::paint::staged_derived_team(3),
        4,
        "the wire team takes the exe's one-step increment"
    );
    let (mut plain, plain_gateway) = boot_shell_leg(scripted_shell_room(0, 0, true));
    let plain_pixels = staged_pixels(&mut plain, "IDC_IMAGE_SWAIT_COVERAVATAR1");
    finish(plain, plain_gateway.server);

    let (mut derived, derived_gateway) = boot_shell_leg(scripted_shell_room(0, 3, true));
    let wire_team = derived
        .game_mut()
        .staged_waiting_member(0)
        .expect("the local 3003 seat is staged")
        .team;
    assert_eq!(wire_team, 3, "the raw wire byte stays on the staged member");
    let derived_pixels = staged_pixels(&mut derived, "IDC_IMAGE_SWAIT_COVERAVATAR1");
    assert_ne!(
        plain_pixels, derived_pixels,
        "the derived team value must select another team-plate frame"
    );
    finish(derived, derived_gateway.server);
}

use std::io::Write;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

use o2jam_net::message::{RoomParameterChanged, RoomUserList, RoomUserListEntry};
use o2jam_net::rooms::SendWhisperResponse;
use o2jam_net::testing::fake_gateway;
use o2jam_net::{
    AuthResponse, ChannelList, ChannelLoginResponse, ChannelState, JoinRoomResponse, Request,
    RoomListEntry, WireMessage,
};
use o2jam_shell::screens::paint::channel_chat_row_text;

/// Boot gateway for a Room-board leg with a chosen channel id and a
/// scripted-frame queue. The frame queue keeps each leg free of wall-
/// clock races: events are sent only after the Room board is on screen.
struct RoomGateway {
    port: u16,
    server: JoinHandle<()>,
}

/// A Room gateway that answers the click's 3002 and still lets the
/// leg inject later broadcasts. The writer thread owns a cloned
/// socket; the reader thread answers the one join and records frames.
struct RosterGateway {
    port: u16,
    server: JoinHandle<()>,
    incoming: Sender<Vec<u8>>,
    join_answer_written: Receiver<()>,
}

/// The four boot answers every live Room leg needs, in wire order.
fn answer_roster_boot(stream: &mut std::net::TcpStream) {
    let mut answer = |id: u16, body: Vec<u8>| {
        assert_eq!(read_frame_until_eof(stream).unwrap().id, id);
        stream.write_all(&body).unwrap();
    };
    answer(
        Request::Authorize.id(),
        AuthResponse {
            result_code: 0,
            tail: Vec::new(),
        }
        .encode(),
    );
    answer(
        Request::GetChannelList.id(),
        ChannelList {
            channels: vec![channel_row()],
        }
        .encode(),
    );
    answer(
        Request::ChannelLogin.id(),
        ChannelLoginResponse {
            result_code: 0,
            restricted: Some(false),
        }
        .encode(),
    );
    answer(
        Request::GetChannelInfo.id(),
        o2jam_net::RoomList {
            rooms: vec![room_row()],
        }
        .encode(),
    );
}

fn spawn_roster_gateway(joined: o2jam_net::JoinedRoom) -> RosterGateway {
    let (incoming, to_send) = mpsc::channel::<Vec<u8>>();
    let (join_written_tx, join_answer_written) = mpsc::channel();
    let (port, server) = fake_gateway(move |mut stream| {
        answer_roster_boot(&mut stream);
        let mut writer = stream.try_clone().unwrap();
        let injector = std::thread::spawn(move || {
            while let Ok(frame) = to_send.recv() {
                writer.write_all(&frame).unwrap();
            }
        });
        while let Some(frame) = read_frame_until_eof(&mut stream) {
            if frame.id == Request::JoinWaiting.id() {
                stream
                    .write_all(
                        &JoinRoomResponse {
                            result_code: 0,
                            room: Some(joined.clone()),
                        }
                        .encode(),
                    )
                    .unwrap();
                join_written_tx.send(()).unwrap();
            }
        }
        injector.join().unwrap();
    });
    RosterGateway {
        port,
        server,
        incoming,
        join_answer_written,
    }
}

/// Boot to the Room board with a gateway that can inject later
/// broadcasts, so the roster leg drives the real socket answers.
fn boot_roster_leg() -> (crate::session::OnlineSession, RosterGateway) {
    let gateway = spawn_roster_gateway(joined_room(0, true));
    let mut session = boot_live_leg_with_art(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    (session, gateway)
}

fn spawn_room_gateway(channel_id: u16) -> (RoomGateway, Sender<Vec<u8>>) {
    spawn_room_gateway_with_rows(channel_id, vec![room_row()])
}

/// Same boot gateway with a chosen room list, so a row-select leg can
/// vary the bound record without touching the shell seam.
fn spawn_room_gateway_with_rows(
    channel_id: u16,
    rooms: Vec<RoomListEntry>,
) -> (RoomGateway, Sender<Vec<u8>>) {
    let (send, receive): (Sender<Vec<u8>>, Receiver<Vec<u8>>) = mpsc::channel();
    let boot = move |mut stream: std::net::TcpStream| {
        assert_eq!(
            read_frame_until_eof(&mut stream).unwrap().id,
            Request::Authorize.id()
        );
        stream
            .write_all(
                &AuthResponse {
                    result_code: 0,
                    tail: vec![],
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
                    channels: vec![ChannelState {
                        gateway_id: 1,
                        channel_id,
                        capacity: 100,
                        population: 1,
                        active: true,
                    }],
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
            .write_all(&o2jam_net::RoomList { rooms }.encode())
            .unwrap();
        while let Ok(frame) = receive.recv() {
            stream.write_all(&frame).unwrap();
        }
    };
    let (port, server) = fake_gateway(boot);
    (RoomGateway { port, server }, send)
}

fn boot_room_leg(channel_id: u16) -> (crate::session::OnlineSession, RoomGateway, Sender<Vec<u8>>) {
    let (gateway, send) = spawn_room_gateway(channel_id);
    let mut session = boot_live_leg(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    (session, gateway, send)
}

/// Native pixels of one staged control on any screen.
fn staged_screen_pixels(
    session: &mut crate::session::OnlineSession,
    screen: Screen,
    id: &str,
) -> Vec<u32> {
    let rect = session
        .game_mut()
        .scene_placements(screen)
        .iter()
        .find(|placed| placed.id == id)
        .unwrap_or_else(|| panic!("no staged placement {id}"))
        .rect;
    frame_pixels_for_rect(session, rect)
}

/// Native pixels inside one absolute frame rect.
fn frame_pixels_for_rect(session: &mut crate::session::OnlineSession, rect: Rect) -> Vec<u32> {
    let frame = paint_frame(session);
    let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
    let top = usize::try_from(rect.y).expect("rect top fits usize");
    let left = usize::try_from(rect.x).expect("rect left fits usize");
    let rows = usize::try_from(rect.h).expect("rect height fits usize");
    let columns = usize::try_from(rect.w).expect("rect width fits usize");
    (top..top + rows)
        .flat_map(|y| (left..left + columns).map(move |x| (y, x)))
        .map(|(y, x)| frame[y * width + x])
        .collect()
}

/// Paint until a boot-driven Room event reaches the shell seam.
fn paint_until_room(
    session: &mut crate::session::OnlineSession,
    ready: impl Fn(&mut crate::session::OnlineSession) -> bool,
) {
    for _ in 0..MAX_SCREEN_PAINTS * 8 {
        std::thread::yield_now();
        paint(session);
        if ready(session) {
            return;
        }
    }
    panic!("scripted Room event never reached the staged shell state");
}

/// OPEN DEVIATION: `paint_channel_button_pair` paints hex id readout text
/// (`format!("{id:#x}")`) onto `IDC_BUTTON_SROOM_SHOW_NORMALMODE`/`_BATTLEMODE`
/// as a shell debug label, explicitly with no pinned exe glyph mapping;
/// this leg pins that readout stand-in, not exe button art. The cited
/// helper `FUN_00540e40` (VA `0x540e40`, file `0x140e40`, ev
/// `ev_63374b969942716ef0c5c63d784d42685e4ff6d235ee2f8faf6781222760778b`)
/// is also a member equipment/default-item reader (callers `0x55cad0` 3003,
/// `0x55d420` 3004, `0x55d820` 3007 etc. per ev
/// `ev_794fa72c0867b360829fe8d003ccc75a6bcc54081db338ed39d3b1e2ac7b7cfe`),
/// and its `0x2fd`/`0x2fe` comparison is on member field `+0x2068` (an item
/// slot written by gender setter `0x53fe50` to `0x23`/`0x24`), not a
/// resident channel id. Shell `channel_button_pair_ids` passes the channel
/// number into that item-id table. next evidence step: find the exe
/// `.text` readers/writers of `IDC_BUTTON_SROOM_SHOW_NORMALMODE` and the
/// consumers of member `+0x2040`/`+0x2048` and pin the real button face
/// writer before replacing the hex readout overlay (#916). Archives
/// absent -> skip cleanly.
#[test]
fn live_room_channel_button_pair_uses_the_default_control_ids() {
    if !archives_present() {
        println!("SKIP live_room_channel_button_pair_uses_the_default_control_ids: missing install-root interface archive");
        return;
    }
    let (mut normal, normal_gateway, _) = boot_room_leg(2);
    let normal_mode = staged_screen_pixels(
        &mut normal,
        Screen::Room,
        "IDC_BUTTON_SROOM_SHOW_NORMALMODE",
    );
    finish(normal, normal_gateway.server);

    // The normal boot already staged the resident 1003 channel id;
    // this alternate id enters through the same boot setter so both
    // frames share one pointer path and one gateway shape.
    let (mut premium, premium_gateway, _) = boot_room_leg(2);
    premium.game_mut().set_waiting_channel_number(0x2fd);
    let premium_mode = staged_screen_pixels(
        &mut premium,
        Screen::Room,
        "IDC_BUTTON_SROOM_SHOW_NORMALMODE",
    );
    assert_ne!(
        normal_mode, premium_mode,
        "channel 0x2fd must paint the premium default id pair"
    );
    finish(premium, premium_gateway.server);
}

/// OPEN DEVIATION: the native `IDC_TEXT_SROOM_DESC` text well stands in for
/// the exe's `CWebFriendCtrl` web user sheet. Exe 2011 `FUN_0055bec0` (VA
/// `0x55bec0`, file `0x15bec0`, ev
/// `ev_61f44f48df38c7adf53f19c11156d49f7aa118e34bc0a19a3e96d0dc696fb5f9`)
/// clears via `0x4866e0`, sizes `0x5648f0` and stages each counted row
/// (`i32` id, two strings, `i32` field) through `0x564c30` and posts
/// `(0x12, 0x7db, 0, 0)`; it never formats DESC well text. Web builder
/// `0x495710` (ev `ev_63374b969942716ef0c5c63d784d42685e4ff6d235ee2f8faf6781222760778b`)
/// builds the `gamefine_main.asp` URL instead. The wire drain itself is
/// live here: `OnlineSession::note_room_user_list` already calls
/// `ScreenGame::set_room_user_sheet`, so this leg removes the old manual
/// seam staging and drains 2011 from the socket. next evidence step:
/// render or capture `gamefine_main.asp` and pin how `0x564c30` rows
/// reach `CWebFriendCtrl` DOM cells to replace the DESC stand-in (#916).
/// Archives absent -> skip cleanly.
#[test]
fn live_room_2011_rows_populate_the_staged_user_sheet() {
    if !archives_present() {
        println!("SKIP live_room_2011_rows_populate_the_staged_user_sheet: missing install-root interface archive");
        return;
    }
    let (mut session, gateway, send) = boot_room_leg(2);
    session.game_mut().open_room_user_sheet(true);
    paint(&mut session);
    let rest = roster_pixels(&mut session);
    let sheet = RoomUserList {
        users: vec![RoomUserListEntry {
            id: 7,
            username: "alice".to_owned(),
            nickname: "Alice".to_owned(),
            level: 42,
        }],
    };
    send.send(sheet.encode()).unwrap();
    paint_until_room(&mut session, |session| {
        session.game_mut().room_user_sheet().len() == 1
    });
    let painted = staged_screen_pixels(&mut session, Screen::Room, "IDC_TEXT_SROOM_DESC");
    assert_eq!(session.game_mut().room_user_sheet()[0].nickname, "Alice");
    assert_eq!(session.game_mut().room_user_sheet()[0].level, 42);
    assert_ne!(
        rest, painted,
        "the drained 2011 row changes the DESC stand-in well"
    );
    drop(send);
    finish(session, gateway.server);
}

/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `assemble_online_session` -> `enter_room_by_clicks` ->
/// `OnlineSession::paint` -> `OnlineSession::poll_wire_at` ->
/// `OnlineSession::poll_lobby_chat` -> `OnlineSession::drain_lobby_chat`
/// -> `OnlineSession::apply_lobby_frame` -> `OnlineSession::apply_whisper_answer`
/// -> `ScreenGame::push_whisper_refusal` -> `ScreenGame::paint_room_chat`.
/// Exe `0x55c190` (VA `0x55c190`, file `0x15c190`, ev
/// `ev_4abe96c99ad41dde2de8e524bed38c46f40c9759baf43149573ce44cd987b161`,
/// assembly `ev_4c6941976e0ed2a18f88f3ba8b175b67f7b0106b8e1c988885c176be9e24a3a5`)
/// nonzero-result arm formats `0x64d8e0` — CP949 `'%s님에게 메시지를 보내지 못했습니다.'`
/// (bytes `ev_e74e0a0a3d6af52f5fe1cc510789ee7b73583a011634f4a613b4cf9deae2bf06`) —
/// and posts `FUN_00479010(line, 0, 0)`. The `param_2`/`param_3` words pack
/// into one dword (`param_3 << 16 | param_2`, ev
/// `ev_aff0cfeec218292a15d599461ff5d60c3962d4d3323237fbd41583f75efe184e`),
/// so consumer `FUN_0048f090` (ev
/// `ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`)
/// sees low16 `0` and high16 `0` and calls `FUN_0048f360(line, 0x129fc9)` —
/// the system ink branch (`0x48f360` appends to `0x13800014`, ev
/// `ev_2f33caac723caf3aa0c6f40a05fa98aaf41e36414e3aee06f5cf1655f9f49344`),
/// NOT a zero-ink invisible row. Archives absent -> skip cleanly.
/// WRONG CODE
#[test]
fn live_room_2018_refusal_inks_no_pixels_in_the_room_chat() {
    if !archives_present() {
        println!("SKIP live_room_2018_refusal_inks_no_pixels_in_the_room_chat: missing install-root interface archive");
        return;
    }
    let (mut session, gateway, send) = boot_room_leg(2);
    let list_rest = staged_screen_pixels(&mut session, Screen::Room, "IDC_LIST_SROOM_CHAT");
    let answer = SendWhisperResponse {
        invalid: true,
        recipient: "ghost".to_owned(),
        content: None,
    };
    send.send(answer.encode()).unwrap();
    paint_until_room(&mut session, |session| {
        session
            .game_mut()
            .room_chat()
            .iter()
            .any(|row| !row.system_line && row.text.contains("ghost"))
    });
    let list_after = staged_screen_pixels(&mut session, Screen::Room, "IDC_LIST_SROOM_CHAT");
    let row = session
        .game_mut()
        .room_chat()
        .iter()
        .rev()
        .find(|row| !row.system_line)
        .expect("the drained refusal row staged")
        .clone();
    assert_eq!(
        channel_chat_row_text(&row),
        "ghost님에게 메시지를 보내지 못했습니다.",
        "0x64d8e0 formats recipient plus the Korean send-failure sentence"
    );
    assert!(
        list_rest.iter().zip(&list_after).any(|(a, b)| a != b),
        "0x48f090 low tag 0 paints the refusal line in 0x129fc9 system ink"
    );
    drop(send);
    finish(session, gateway.server);
}

/// OPEN DEVIATION: the paint half asserts `paint_room_member_word`'s
/// `W{word:#x}` hex text in `IDC_TEXT_SROOM_MUSICTITLE`, which is a shell
/// debug readout overlay, not an exe caption (`0x525240` consumes record
/// dword `+0x88` as `(word & 0xfffffff)` song lookup and `word & 0xf0000000`
/// `"<< Random Room >>"` flag per `0x525240` ev
/// `ev_26d64ff86e9a494d2b3d257acd2740c003b201bb754d392300c76761eceafbfd`).
/// The staged word math itself is exe-pinned: `FUN_0055c790` (VA `0x55c790`,
/// assembly `ev_26691de199798efb281f538a09c12693806bda043e133ff309108d0c09ede037`
/// and batch `ev_482c2c0caa364bfad2cc0023ebf5f923800842148fba9654d354d78d252b5b5a`)
/// overwrites `+0x88` with `(p & 0x0fff) | ((p & 0xf000) << 16)` =
/// `0xA000_0123` for `p = 0xA123`, and shell `stage_room_member_word`
/// computes that literal. Wire check note: `session.rs::apply_room_parameter`
/// DOES call `stage_room_member_word` on wire 2023, so a manual seam call
/// after a wire send would be redundant and would mask a broken wire
/// hand-off. This leg therefore calls `stage_room_member_word` DIRECTLY
/// as a shell-method seam with no wire send and asserts the literal
/// `0xA000_0123`, so it neither claims wire coverage nor breaks when the
/// separate `rewrite_room_row` slot-index `WRONG CODE` fix lands (that
/// wire hand-off and table-slot indexing belong to the S3 wire legs).
/// next evidence step: pin the exe repaint path from the `0x7e7` parent
/// notify to the `+0x88` song/random consumer and replace the hex debug
/// overlay with exe-backed caption art (#916). Archives absent -> skip.
#[test]
fn live_room_2023_high_nibble_reaches_the_painted_member_word() {
    if !archives_present() {
        println!("SKIP live_room_2023_high_nibble_reaches_the_painted_member_word: missing install-root interface archive");
        return;
    }
    let (mut session, gateway, send) = boot_room_leg(2);
    let rest = staged_screen_pixels(&mut session, Screen::Room, "IDC_TEXT_SROOM_MUSICTITLE");
    let change = RoomParameterChanged {
        number: 3,
        parameter: 0xA123,
        descriptor_a: 0,
        descriptor_b: 0,
    };
    // Direct shell-method seam call (no socket send): isolates the word
    // formula and debug readout overlay from the wire slot-index fix.
    session
        .game_mut()
        .stage_room_member_word(change.number, change.parameter);
    assert_eq!(
        session.game_mut().room_member_word(change.number),
        Some(0xA000_0123),
        "the high nibble sits at bits 28..31 above the low twelve bits"
    );
    let painted = staged_screen_pixels(&mut session, Screen::Room, "IDC_TEXT_SROOM_MUSICTITLE");
    assert_ne!(rest, painted, "the shifted nibble changes the member word");
    drop(send);
    finish(session, gateway.server);
}

/// One full wire row: the press stays on the Room board behind its
/// pinned refusal sheet, so the leg can compare two detail frames.
fn detail_leg_row(number: i32, title: &str, music_id: u16) -> RoomListEntry {
    let mut room = room_row();
    room.number = number;
    room.title = title.to_owned();
    room.music_id = music_id;
    room.user_count = room.capacity;
    room
}

/// Boot to the Room board with the chosen rows.
fn boot_detail_leg(rooms: Vec<RoomListEntry>) -> (crate::session::OnlineSession, RoomGateway) {
    let (gateway, _send) = spawn_room_gateway_with_rows(2, rooms);
    let mut session = boot_live_leg(gateway.port, false);
    dismiss_splash(&mut session);
    enter_room_by_clicks(&mut session);
    (session, gateway)
}

/// Select one staged row, then dismiss the refusal sheet its full
/// seats raise, so the next frame shows only the detail readout gate.
fn select_full_room_row(session: &mut crate::session::OnlineSession, panel: &str) {
    click_staged(session, Screen::Room, panel);
    paint(session);
    let (ok_x, ok_y) = information_ok_centre();
    session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
    paint(session);
}

/// Detail wells are authored panel-relative in `State_Room.bnd`, so
/// the readout pixel window follows the selected panel's origin.
fn staged_detail_well(session: &mut crate::session::OnlineSession, panel: &str) -> Vec<u32> {
    let placements = session.game_mut().scene_placements(Screen::Room);
    let origin = placements
        .iter()
        .find(|placed| placed.id == panel)
        .unwrap_or_else(|| panic!("no staged panel {panel}"))
        .rect;
    let well = placements
        .iter()
        .find(|placed| placed.id == "IDC_TEXT_SROOM_MUSICTITLE")
        .expect("no staged music-title well")
        .rect;
    let rect = Rect {
        x: origin.x + well.x,
        y: origin.y + well.y,
        w: well.w,
        h: well.h,
    };
    frame_pixels_for_rect(session, rect)
}

/// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
/// -> `assemble_online_session` -> `enter_room_by_clicks` ->
/// `OnlineSession::ingest_snapshot` -> `GameLoop::ingest_snapshot` ->
/// `ScreenGame::click_room_row` -> `ScreenGame::bind_room_detail` ->
/// `room_detail_enable_is_set` -> `ScreenGame::paint_room` ->
/// `room_detail_readout_art`. Exe `FUN_005251b0` (VA `0x5251b0`, file
/// `0x1251b0`, ev `ev_a6ae36ac20fa760a2617551e56464f116612b725fcaf0a54c92641a7debb33b3`)
/// stores the row record pointer into control `+0x64` and enables/fills
/// the readout (`FUN_00409bd0(1)` + `FUN_00525240`) iff byte `[record + 4]`
/// (state byte `0x76fca0`, written by 2020 `0x55c600` and 2003 `0x55b780`)
/// is nonzero AND unsigned dword `[record + 0x88]` is `>= 100` (`0x64`);
/// title starts at `record + 5` (`0x525240` strlen `record+5` per ev
/// `ev_26d64ff86e9a494d2b3d257acd2740c003b201bb754d392300c76761eceafbfd`
/// and 2003 reader `0x55b780` ev
/// `ev_f07adb90401707f98c13df413eb8502c19d9e7201d25c7dc6a77ab0d77128f29`).
/// Called from row-panel builder `0x4925a0` on record base `0x76fc9c`
/// (ev `ev_482c2c0caa364bfad2cc0023ebf5f923800842148fba9654d354d78d252b5b5a`).
/// So an empty-title row with state 1 and word 100 ENABLES, and a
/// state-0 row with word 100 stays dark. Archives absent -> skip cleanly.
/// WRONG CODE
#[test]
fn live_room_row_select_binds_only_the_gated_detail_readout() {
    if !archives_present() {
        println!("SKIP live_room_row_select_binds_only_the_gated_detail_readout: missing install-root interface archive");
        return;
    }
    let (mut session, gateway) = boot_detail_leg(vec![
        detail_leg_row(3, "Named", 100),
        detail_leg_row(4, "Thin", 99),
        detail_leg_row(5, "", 100),
    ]);

    select_full_room_row(&mut session, "IDC_BUTTON_SROOM_EXBUTTON1");
    let named_target = session.game_mut().room_detail_target().cloned();
    let named_enabled = session.game_mut().room_detail_enabled();
    let named_well = staged_detail_well(&mut session, "IDC_BUTTON_SROOM_EXBUTTON1");

    select_full_room_row(&mut session, "IDC_BUTTON_SROOM_EXBUTTON2");
    let thin_target = session.game_mut().room_detail_target().cloned();
    let thin_enabled = session.game_mut().room_detail_enabled();
    let thin_well = staged_detail_well(&mut session, "IDC_BUTTON_SROOM_EXBUTTON2");

    select_full_room_row(&mut session, "IDC_BUTTON_SROOM_EXBUTTON3");
    let empty_target = session.game_mut().room_detail_target().cloned();
    let empty_enabled = session.game_mut().room_detail_enabled();

    finish(session, gateway.server);

    // Second leg: a state-0 row with title and word 100 stays dark.
    let mut idle_row = detail_leg_row(6, "Idle", 100);
    idle_row.state_code = 0;
    let (mut idle_session, idle_gateway) = boot_detail_leg(vec![idle_row]);
    select_full_room_row(&mut idle_session, "IDC_BUTTON_SROOM_EXBUTTON1");
    let idle_target = idle_session.game_mut().room_detail_target().cloned();
    let idle_enabled = idle_session.game_mut().room_detail_enabled();
    finish(idle_session, idle_gateway.server);

    assert_eq!(named_target.map(|room| room.number), Some(3));
    assert_eq!(thin_target.map(|room| room.number), Some(4));
    assert_eq!(empty_target.map(|room| room.number), Some(5));
    assert_eq!(idle_target.map(|room| room.number), Some(6));
    assert!(named_enabled, "state 1 and word 100 fill the readout");
    assert!(
        !thin_enabled,
        "word 99 below the 0x64 floor leaves the readout dark"
    );
    assert!(
        empty_enabled,
        "exe 0x5251b0 tests state byte +4, not title: empty title with state 1 and word 100 still enables"
    );
    assert!(
        !idle_enabled,
        "state byte 0 leaves the readout dark even with title and word 100"
    );
    assert_ne!(
        named_well, thin_well,
        "only the enabled row lights the well"
    );
}

/// One 3004 member body for the roster legs.
fn roster_join_frame(seat: u8, nickname: &str) -> Vec<u8> {
    let joined = o2jam_net::rooms::UserJoinedWaiting {
        member_id: seat,
        member: o2jam_net::RoomMember {
            nickname: nickname.to_owned(),
            level: 14,
            gender: 0,
            gem: 0,
            master: false,
            team: seat,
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
    };
    joined.encode()
}

/// Native pixels of the staged DESC well that shows the roster.
fn roster_pixels(session: &mut crate::session::OnlineSession) -> Vec<u32> {
    staged_screen_pixels(session, Screen::Room, "IDC_TEXT_SROOM_DESC")
}

/// Leave Waiting through the staged BACK control, then paint Room.
fn return_to_room(session: &mut crate::session::OnlineSession) {
    click_staged(session, Screen::Waiting, "IDC_BUTTON_SWAIT_BACK");
    paint_until_screen(session, Screen::Room);
    paint(session);
}

fn leave_frame(seat: u8, promoted: u8) -> Vec<u8> {
    o2jam_net::rooms::UserLeftWaiting {
        member_id: seat,
        new_master_id: promoted,
        premium: false,
        has_super_manager: false,
    }
    .encode()
}

/// OPEN DEVIATION: native `IDC_TEXT_SROOM_DESC` / `room_user_sheet` roster
/// stand-in. Exe 3003 `FUN_0055cad0` (ev
/// `ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`)
/// seats Waiting member records, calls `FUN_00478c50(5)` into Waiting and
/// never writes `IDC_TEXT_SROOM_DESC` (`0x495710` `CWebFriendCtrl` web page
/// per ev `ev_63374b969942716ef0c5c63d784d42685e4ff6d235ee2f8faf6781222760778b`).
/// Shell copies 3003 slot nicknames into `room_user_sheet` via
/// `ScreenGame::set_room_roster_from_joined` (seam added for #1134) and
/// inks the DESC well. next evidence step: pin the real exe consumer of
/// Room ord 69/70 (`0x13500047` `CWebFriendCtrl` URL/JS bridge) for member
/// rows and capture a web sheet trace to replace the native DESC roster
/// stand-in (#916). Archives absent -> skip cleanly.
#[test]
fn live_room_3003_snapshot_inks_the_native_player_list_from_boot() {
    if !archives_present() {
        println!("SKIP live_room_3003_snapshot_inks_the_native_player_list_from_boot: missing install-root interface archive");
        return;
    }
    let (mut session, gateway) = boot_roster_leg();
    session.game_mut().open_room_user_sheet(false);
    let rest = roster_pixels(&mut session);
    join_waiting_by_click(&mut session, &gateway.join_answer_written);
    return_to_room(&mut session);
    let inked = roster_pixels(&mut session);
    let roster = session.game_mut().room_user_sheet().to_vec();
    drop(gateway.incoming);
    finish(session, gateway.server);

    assert_eq!(roster.len(), 1, "the 3003 peer is the native roster row");
    assert_eq!(roster[0].nickname, "peer");
    assert_ne!(rest, inked, "the staged DESC well inks the joined row");
}

/// OPEN DEVIATION: native `room_user_sheet` / `IDC_TEXT_SROOM_DESC` roster
/// stand-in for 3004. Exe 3004 `FUN_0055d420` (VA `0x55d420`, ev
/// `ev_f9bcbf8a601ef09b20bfa888c8380a5e19103c14ae430faca6738180c808edc3`)
/// seats the joining member into the Waiting seat globals and posts
/// `(0x12, 0xbbc, seat, 0)`; it does not append rows to `IDC_TEXT_SROOM_DESC`
/// (web `CWebFriendCtrl` sheet `0x495710`, ev
/// `ev_63374b969942716ef0c5c63d784d42685e4ff6d235ee2f8faf6781222760778b`).
/// Shell `OnlineSession::apply_user_joined` mirrors `seat_room_roster_member`
/// into that native well. next evidence step: pin whether and how the exe
/// refreshes the Room user page on 3004 (`0xbbc` UI message consumer) and
/// replace the native DESC roster stand-in (#916). Archives absent -> skip.
#[test]
fn live_room_3004_broadcast_repaints_the_added_roster_row() {
    if !archives_present() {
        println!("SKIP live_room_3004_broadcast_repaints_the_added_roster_row: missing install-root interface archive");
        return;
    }
    let (mut session, gateway) = boot_roster_leg();
    session.game_mut().open_room_user_sheet(false);
    join_waiting_by_click(&mut session, &gateway.join_answer_written);
    return_to_room(&mut session);
    let rest = roster_pixels(&mut session);

    join_waiting_by_click(&mut session, &gateway.join_answer_written);
    gateway
        .incoming
        .send(roster_join_frame(2, "NewPeer"))
        .unwrap();
    paint_until_room(&mut session, |session| {
        session.game_mut().room_user_sheet().len() == 2
    });
    return_to_room(&mut session);
    let inked = roster_pixels(&mut session);
    let roster = session.game_mut().room_user_sheet().to_vec();
    drop(gateway.incoming);
    finish(session, gateway.server);

    assert_eq!(roster.len(), 2);
    assert_eq!(roster[1].nickname, "NewPeer");
    assert_ne!(rest, inked, "the new seat inks inside the staged well");
}

/// OPEN DEVIATION: native `room_user_sheet` / `IDC_TEXT_SROOM_DESC` roster
/// stand-in for 3007 leave and master promotion. Exe 3007 `FUN_0055d820`
/// (VA `0x55d820`, ev `ev_f9bcbf8a601ef09b20bfa888c8380a5e19103c14ae430faca6738180c808edc3`)
/// updates master byte via `FUN_005400b0`, clears seat occupancy, decrements
/// `0x7789ec` and posts `(0x12, 0xbbf, seat, 0)` for seats `< 8`; shell
/// `apply_user_left` also calls `clear_room_roster_member` and stages
/// `room_roster_master` on the native DESC well (web `CWebFriendCtrl` per
/// `0x495710` ev `ev_63374b969942716ef0c5c63d784d42685e4ff6d235ee2f8faf6781222760778b`).
/// Exe `0x55d820` in UI state 5 also formats `0x64da20` with the member
/// nickname and calls `FUN_00479010` chat append; shell now appends that
/// raw caption in Waiting and this guard pins its rendered text. In Live
/// mode (`0x7789e6 == 1`) `0x55d820` also reads an optional Live tail
/// (`u8` flag, then when 0 a `u32` count and 8×(`u8` occupancy + roster
/// block when occupied)) which `UserLeftWaiting` leaves as unparsed
/// remainder (`ev_212c36635989eb748b392aca1721deb0b341cf5e6f1598e82ba732abb503ba76`,
/// `ev_89ac65138b73c5abafe3b2b1cee89ba7a432b0c83ff668fe2433be517afb9c76`).
/// next evidence step: pin the `0xbbf` UI message consumer in the Room
/// dialog, decode the Live 3007 tail roster block per field width from
/// `0x540bd0..0x541690`, and capture the exe's Room member web page update
/// on leave before claiming DESC rows as exe behavior (#916). Archives absent -> skip.
#[test]
fn live_room_3007_broadcast_repaints_the_leave_and_promotes_the_master() {
    if !archives_present() {
        println!("SKIP live_room_3007_broadcast_repaints_the_leave_and_promotes_the_master: missing install-root interface archive");
        return;
    }
    let (mut session, gateway) = boot_roster_leg();
    session.game_mut().open_room_user_sheet(false);
    join_waiting_by_click(&mut session, &gateway.join_answer_written);
    return_to_room(&mut session);
    let rest = roster_pixels(&mut session);

    join_waiting_by_click(&mut session, &gateway.join_answer_written);
    let leaver_nick = session
        .game_mut()
        .staged_waiting_member(1)
        .map(|member| member.nickname.clone())
        .expect("seat 1 occupied before leave");
    gateway
        .incoming
        .send(roster_join_frame(2, "NewPeer"))
        .unwrap();
    gateway.incoming.send(leave_frame(1, 2)).unwrap();
    paint_until_room(&mut session, |session| {
        session.game_mut().room_roster_master() == Some(2)
    });
    let expected_leave_line = format!("[정보] {leaver_nick}님이 나갔습니다.");
    assert!(
        session
            .game_mut()
            .waiting_chat()
            .iter()
            .map(o2jam_shell::screens::paint::waiting_chat_row_text)
            .any(|line| line == expected_leave_line),
        "state-5 3007 appends exact 0x64da20 leave caption to Waiting chat"
    );
    return_to_room(&mut session);
    let inked = roster_pixels(&mut session);
    let roster = session.game_mut().room_user_sheet().to_vec();
    let master = session.game_mut().room_roster_master();
    drop(gateway.incoming);
    finish(session, gateway.server);

    assert_eq!(roster.len(), 1);
    assert_eq!(roster[0].nickname, "NewPeer", "the promoted peer remains");
    assert_eq!(master, Some(2));
    assert_ne!(rest, inked, "the departed row leaves the staged well");
}
