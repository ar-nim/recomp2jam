//! Scripted-gateway guards for the Waiting wire families (#291 wire stories).
//! Declared `#[cfg(test)]` by `session.rs`, so `use super::*;` reaches the
//! crate-private session items the drain paths live on.

use super::session_tests::{joined_snapshot, joined_waiting_session, member_on_team, paint_until};

/// 3010 room-removal caption choice (`0x55e2f0` -> `0x4bb700` -> `0x52adf0`):
/// own-seat control `+0x8c` dword, gated on `0x7789e6` in {0,1} and active
/// scene object (`Screen::Waiting`), never `music_state` `+0x217c`.
mod removal_notice {
    use std::io::Write;

    use o2jam_net::frame::encode_frame;

    use super::*;

    /// One scripted 3010 through the real session drain with staged
    /// `music_state`, seat-control `+0x8c` mirror, and mode byte `game_mode`.
    fn caption_for_own_seat_state(
        music_state: u8,
        control_8c: i32,
        game_mode: u8,
    ) -> Option<String> {
        let mut room = joined_snapshot();
        room.game_mode = game_mode;
        let local_id = room.member_id;
        let slot_index = room
            .slots
            .iter()
            .position(|slot| slot.index == local_id)
            .unwrap_or(0);
        let slot = &mut room.slots[slot_index];
        let mut member = member_on_team("HOST", true, 0);
        member.music_state = music_state;
        slot.state_code = 1;
        slot.member = Some(member);
        let (mut session, server) = joined_waiting_session(room, move |mut stream| {
            stream.write_all(&encode_frame(3010, &[])).unwrap();
        });
        session
            .game
            .set_waiting_seat_control_8c(local_id, control_8c);
        paint_until(&mut session, |session| {
            session.game.waiting_wire_caption_text().is_some()
        });
        let caption = session.game.waiting_wire_caption_text();
        server.join().unwrap();
        caption
    }

    /// Tier 2 scripted-gateway guard. Live chain: `main.rs::run_play` ->
    /// `OnlineSession::paint` -> `poll_waiting_chat` -> `drain_waiting_chat`
    /// -> `apply_waiting_frame` -> `apply_room_closed_notice` ->
    /// `room_closed_removal_cause` (`0x55e2f0`/`0x4bb700`/`0x52adf0`) ->
    /// modal Information sheet.
    /// Evidence: `ev_b1f7c796d689ba01eb9a7c277a4e38ca84c0cf5a0f8eea4ffde0abd94b02fb1f`.
    #[test]
    fn removal_cause_selects_a_distinct_caption_from_the_gateway() {
        let plain_caption = caption_for_own_seat_state(0, 0, 0);
        let music_changed = caption_for_own_seat_state(4, 0, 0);
        let control_nonzero = caption_for_own_seat_state(0, 2, 1);
        let mode_gated = caption_for_own_seat_state(0, 2, 2);
        assert_eq!(plain_caption.as_deref(), Some("당신은 퇴장 당하셨습니다."));
        assert_eq!(
            music_changed, plain_caption,
            "music_state never feeds 3010 cause"
        );
        assert_eq!(
            control_nonzero.as_deref(),
            Some("곡을 가지고 있지 않아 퇴장되었습니다."),
            "nonzero +0x8c selects 0x64da60"
        );
        assert_eq!(
            mode_gated, plain_caption,
            "mode byte 0x7789e6 outside {{0,1}} skips 0x4bb700 and keeps cause 0"
        );
        assert_ne!(control_nonzero, plain_caption);
    }
}
/// Tier-2 scripted-gateway guards for the 2035/3006/3010/3014/4011
/// answer family (stories #1001, #1004, #1006, #1007, #1010).
mod answer_family {
    use std::io::Write;
    use std::sync::mpsc;

    use o2jam_net::frame::encode_frame;
    use o2jam_net::message::{
        ExitWaitingAnswer, FreeMusicStatusAnswer, RoomClosedNotice, RoomDisappearedNotice,
        StartGameAnswer,
    };
    use o2jam_net::WireMessage;

    use super::super::session_tests::{
        joined_snapshot, joined_waiting_session, paint_frame, paint_until,
    };
    use super::super::*;

    /// One catalog row at level 20: the 2035 cap is the only way the
    /// auto-pick arm can reject it (the default ceiling is `u16::MAX`).
    fn level_twenty_catalog() -> Vec<u8> {
        let mut record = vec![0u8; 300];
        record[0..4].copy_from_slice(&757u32.to_le_bytes());
        record[4..7].copy_from_slice(b"ojn");
        record[16..20].copy_from_slice(&124f32.to_le_bytes());
        record[20..24].copy_from_slice(&20u32.to_le_bytes());
        record[108..113].copy_from_slice(b"First");
        record[172..176].copy_from_slice(b"Band");
        record[236..247].copy_from_slice(b"o2ma757.ojm");
        let mut blob = 1u32.to_le_bytes().to_vec();
        blob.extend_from_slice(&record);
        blob
    }

    /// Live chain: main.rs::run_play -> apply_free_music_status -> set_auto_pick_level_cap; exe 2035 FUN_0055b6d0 reads one byte on result 0 (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5), auto-pick 0x4b42d0 compares level cap (ev_982fa2fcf735d999074a041e82ef653c02650b50a3ffff9d144681b7dbbab524).
    #[test]
    fn free_music_cap_from_2035_stops_the_auto_pick_row() {
        // Live chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport -> assemble_online_session
        // -> OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_free_music_status ->
        // ScreenGame::set_auto_pick_level_cap -> auto_pick_waiting_song.
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(joined_snapshot(), move |mut stream| {
            let answer = FreeMusicStatusAnswer {
                result: 0,
                level_cap: Some(7),
            };
            stream.write_all(&answer.encode()).unwrap();
            written_tx.send(()).unwrap();
        });
        let catalog = level_twenty_catalog();
        let entries = o2jam_file::parse_ojn_list(&catalog).unwrap();
        session.game.set_song_catalog(&entries);
        written.recv().unwrap();
        paint_frame(&mut session);
        server.join().unwrap();
        assert_eq!(
            session.game.auto_pick_waiting_song(),
            AutoPickOutcome::Missed
        );
    }

    /// Live chain: main.rs::run_play -> apply_exit_waiting_answer; exe 3006 FUN_0055d700 result 0 clears seats (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn exit_answer_zero_returns_the_waiting_session_to_the_room_board() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_exit_waiting_answer ->
        // ScreenGame::enter_screen(Room) -> paint_room_list.
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(joined_snapshot(), move |mut stream| {
            let answer = ExitWaitingAnswer {
                result: 0,
                tail: vec![],
            };
            stream.write_all(&answer.encode()).unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session.game.screen() == Screen::Room
        });
        server.join().unwrap();
        assert!(!session.joined_waiting, "the answer released the room");
        assert!(
            (0..8u8).all(|seat| session.game.staged_waiting_member(seat).is_none()),
            "all eight seats were released"
        );
    }

    /// Live chain: main.rs::run_play -> apply_exit_waiting_answer; exe 3006 FUN_0055d700 nonzero keeps state (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn a_refused_exit_answer_keeps_the_waiting_scene() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_exit_waiting_answer (non-zero).
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(joined_snapshot(), move |mut stream| {
            stream
                .write_all(
                    &ExitWaitingAnswer {
                        result: 4,
                        tail: vec![],
                    }
                    .encode(),
                )
                .unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_frame(&mut session);
        server.join().unwrap();
        assert_eq!(session.game.screen(), Screen::Waiting);
        assert!(session.joined_waiting, "a refused exit keeps the room");
    }

    /// Live chain: main.rs::run_play -> apply_room_closed_notice; exe 3010 FUN_0055e2f0 clears seats, captions 0x64da60/0x64da88 (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn room_closed_event_clears_the_waiting_seats() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_room_closed_notice ->
        // ScreenGame::clear_waiting_member_seat. The caption pair is a
        // shell hand-off: these bytes are pinned, not invented.
        const REMOVED_SONG: &str = "곡을 가지고 있지 않아 퇴장되었습니다.";
        const REMOVED_PLAIN: &str = "당신은 퇴장 당하셨습니다.";
        assert_eq!(REMOVED_SONG.chars().count(), 21);
        assert_eq!(REMOVED_PLAIN.chars().count(), 14);
        let (written_tx, written) = mpsc::channel();
        let mut room = joined_snapshot();
        room.slots[1].state_code = 2;
        room.slots[1].member = Some(o2jam_net::RoomMember {
            nickname: "Peer".to_owned(),
            level: 1,
            gender: 0,
            gem: 0,
            master: false,
            team: 1,
            ready: false,
            music_state: 0,
            equipment: [0; 17],
            music_ids: Vec::new(),
            cash_point: 0,
            free_pass: 0,
            playing_state: 0,
            administrator: false,
            super_manager: false,
        });
        let (mut session, server) = joined_waiting_session(room, move |mut stream| {
            stream
                .write_all(&RoomClosedNotice { tail: vec![] }.encode())
                .unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session.game.staged_waiting_member(1).is_none()
        });
        server.join().unwrap();
    }

    /// Live chain: main.rs::run_play -> apply_room_disappeared_notice; exe 3014 FUN_0055f210 clears seats, caption 0x64daa4 (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn room_disappeared_event_clears_the_waiting_seats() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_room_disappeared_notice ->
        // ScreenGame::clear_waiting_member_seat. The 0x64daa4 caption
        // "공연대기실이 사라졌습니다." needs a shell staging setter.
        let (written_tx, written) = mpsc::channel();
        let mut room = joined_snapshot();
        room.slots[1].state_code = 2;
        let (mut session, server) = joined_waiting_session(room, move |mut stream| {
            stream
                .write_all(&RoomDisappearedNotice { tail: vec![] }.encode())
                .unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session.game.staged_waiting_member(1).is_none()
        });
        server.join().unwrap();
    }

    /// Live chain: main.rs::run_play -> apply_start_game_answer -> poll_start_at; exe 4011 FUN_0055f630 result 0 success arm (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn start_answer_zero_arms_the_loading_walk() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_start_game_answer ->
        // poll_start_at -> ScreenGame::force_advance_to_loading.
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(joined_snapshot(), move |mut stream| {
            stream
                .write_all(&StartGameAnswer { result: 0 }.encode())
                .unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session.game.screen() == Screen::Loading
        });
        server.join().unwrap();
    }

    /// Tier 2 scripted-gateway guard for #1183. Live caller chain:
    /// `main.rs::run_online` -> `connect::connect_and_login_with_room_stage`
    /// -> `assemble_online_session` -> `ScreenGame::click_dispatch` at
    /// `IDC_BUTTON_SWAIT_START` -> `OnlineSession::confirm_master_start`
    /// -> `gateway.send_frame(4010 StartGame)` -> Memoryer's 4011 ->
    /// `OnlineSession::paint` -> `poll_waiting_chat` ->
    /// `drain_waiting_chat` -> `apply_waiting_frame` ->
    /// `apply_start_game_answer` -> `poll_start_at` ->
    /// `ScreenGame::force_advance_to_loading`. The boot-to-4010 half is
    /// witnessed by the live wire capture in `docs/music-availability.md`
    /// §4b; this seam substitutes the captured 4011 body at the drain.
    /// Live chain: main.rs::run_online -> confirm_master_start -> apply_start_game_answer; exe 4011 FUN_0055f630 success arm reads 4-byte second word (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn captured_eight_byte_start_success_arms_the_loading_walk() {
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(joined_snapshot(), move |mut stream| {
            stream.write_all(&encode_frame(4011, &[0u8; 8])).unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session.game.screen() == Screen::Loading
        });
        server.join().unwrap();
        assert_eq!(
            session.game.screen(),
            Screen::Loading,
            "the seeded success answer must arm the Loading walk, not a refusal"
        );
    }

    /// Live chain: main.rs::run_play -> apply_start_game_answer; exe 4011 results 1..4 post captions and keep Waiting (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn start_answer_refusal_keeps_the_waiting_scene() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_start_game_answer (non-zero).
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(joined_snapshot(), move |mut stream| {
            stream
                .write_all(&StartGameAnswer { result: 1 }.encode())
                .unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_frame(&mut session);
        server.join().unwrap();
        assert_eq!(session.game.screen(), Screen::Waiting);
    }
}

/// Tier-2 scripted-gateway guards for the seat/state family (stories
/// #1003, #1005, #1009, #1011, #1012, #1015, #1016).
mod seat_state_family {
    use std::io::Write;
    use std::sync::mpsc;

    use o2jam_net::frame::encode_frame;
    use o2jam_net::message::{MusicLoaded, WaitingMemberRows, WaitingValueMemberEvent};
    use o2jam_net::play::MemberReadyStateChanged;
    use o2jam_net::rooms::{RoomMember, RoomSlotAction, RoomSlotUpdate, UserJoinedWaiting};
    use o2jam_net::WireMessage;

    use super::super::session_tests::{
        joined_snapshot, joined_waiting_session, paint_frame, paint_until,
    };
    use super::super::*;

    /// A joined room with peer members on the named seats, so the
    /// per-seat state mirrors have a member to update.
    fn room_with_peers(seats: &[u8]) -> o2jam_net::JoinedRoom {
        let mut room = joined_snapshot();
        for seat in seats {
            let mut member = joining_member();
            member.nickname = format!("Peer{seat}");
            room.slots[usize::from(*seat)].state_code = 2;
            room.slots[usize::from(*seat)].member = Some(member);
        }
        room
    }

    /// One staged member with the fields a 3004 body carries.
    fn joining_member() -> RoomMember {
        RoomMember {
            nickname: "Peer".to_owned(),
            level: 12,
            gender: 1,
            gem: 34,
            master: false,
            team: 1,
            ready: false,
            music_state: 0,
            equipment: [0; 17],
            music_ids: Vec::new(),
            cash_point: 0,
            free_pass: 0,
            playing_state: 0,
            administrator: false,
            super_manager: false,
        }
    }

    /// Live chain: main.rs::run_play -> apply_user_joined; exe 3004 FUN_0055d420 seat<8 and field readers (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5; ev_b1337c3e344546eba5fef9e0d5142bdbe72f44e6a4da9e3be0078e28f0a0a0a6).
    #[test]
    fn join_broadcast_seats_the_member_with_its_staged_fields() {
        // Live chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport -> assemble_online_session
        // -> OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_user_joined ->
        // ScreenGame::seat_waiting_member.
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(joined_snapshot(), move |mut stream| {
            let joined = UserJoinedWaiting {
                member_id: 1,
                member: joining_member(),
            };
            stream.write_all(&joined.encode()).unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session.game.staged_waiting_member(1).is_some()
        });
        server.join().unwrap();
        let staged = session.game.staged_waiting_member(1).unwrap();
        assert_eq!(staged.nickname, "Peer");
        assert_eq!(staged.level, 12);
        assert_eq!(staged.team, 1);
    }

    /// Live chain: main.rs::run_play -> apply_slot_update; exe 3009 FUN_0055e120 action 3 kick and template 0x64da3c (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn slot_update_keeps_the_kick_action_in_the_session_mirror() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_slot_update. The CP949 kick
        // caption at 0x64da3c needs a shell caption setter.
        const KICK_CAPTION: &str = "[정보] %s님이 강퇴 당하셨습니다.";
        assert!(KICK_CAPTION.ends_with("강퇴 당하셨습니다."));
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(joined_snapshot(), move |mut stream| {
            let update = RoomSlotUpdate {
                index: 3,
                action_code: 3,
            };
            stream.write_all(&update.encode()).unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_frame(&mut session);
        server.join().unwrap();
        assert_eq!(session.slot_actions[3], Some(RoomSlotAction::PlayerKicked));
    }

    /// Live chain: main.rs::run_play -> apply_ready_echo; exe 4009 FUN_0055f5b0 member<8 and ready reader 0x540d70 (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5; ev_b1337c3e344546eba5fef9e0d5142bdbe72f44e6a4da9e3be0078e28f0a0a0a6).
    #[test]
    fn ready_echo_lights_the_named_seat() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_ready_echo ->
        // ScreenGame::set_member_ready.
        let (written_tx, written) = mpsc::channel();
        let mut room = joined_snapshot();
        room.slots[1].state_code = 2;
        room.slots[1].member = Some(joining_member());
        let (mut session, server) = joined_waiting_session(room, move |mut stream| {
            stream
                .write_all(
                    &MemberReadyStateChanged {
                        member_id: 1,
                        ready: true,
                    }
                    .encode(),
                )
                .unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session
                .game
                .staged_waiting_member(1)
                .is_some_and(|member| member.ready)
        });
        server.join().unwrap();
        assert_eq!(session.member_ready(1), Some(true));
    }

    /// Live chain: main.rs::run_play -> apply_music_loaded; exe 4013 FUN_0055f950 member and state bytes (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn loaded_state_echo_stages_the_named_seat() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_music_loaded ->
        // OnlineSession::stage_member_playing_state (+0x2130, FUN_0055f950).
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) =
            joined_waiting_session(room_with_peers(&[2]), move |mut stream| {
                let loaded = MusicLoaded {
                    member_id: 2,
                    state: 4,
                };
                stream.write_all(&loaded.encode()).unwrap();
                written_tx.send(()).unwrap();
            });
        let music_before = session.game.member_music_state(2);
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session
                .game
                .staged_waiting_member(2)
                .is_some_and(|member| member.playing_state == 4)
        });
        server.join().unwrap();
        assert_eq!(session.game.member_music_state(2), music_before);
    }

    /// Live chain: main.rs::run_play -> apply_waiting_member_rows; exe 4029 FUN_0055ff00 value-1 row shape (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn counted_member_rows_stage_each_value_one_seat() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_waiting_member_rows (4029
        // FUN_0055ff00 writes stat words, never +0x217c music state).
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) =
            joined_waiting_session(room_with_peers(&[3]), move |mut stream| {
                let event = WaitingMemberRows {
                    rows: vec![
                        o2jam_net::message::WaitingMemberRow {
                            member_id: 3,
                            value: 1,
                            state: Some(4),
                        },
                        o2jam_net::message::WaitingMemberRow {
                            member_id: 4,
                            value: 2,
                            state: None,
                        },
                    ],
                };
                stream.write_all(&event.encode()).unwrap();
                written_tx.send(()).unwrap();
            });
        let music3_before = session.game.member_music_state(3);
        written.recv().unwrap();
        for _ in 0..10 {
            super::super::session_tests::paint_frame(&mut session);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        server.join().unwrap();
        assert_eq!(session.game.member_music_state(3), music3_before);
        assert_eq!(session.game.member_music_state(4), None);
    }

    /// Live chain: main.rs::run_play -> apply_member_state_changed; exe 4026 FUN_00560960 member + playing + music order (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5; ev_b1337c3e344546eba5fef9e0d5142bdbe72f44e6a4da9e3be0078e28f0a0a0a6).
    #[test]
    fn member_state_three_byte_body_stages_both_seat_words() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_wire_at -> poll_waiting_chat ->
        // drain_waiting_chat -> apply_waiting_frame ->
        // apply_member_state_changed -> ScreenGame::set_member_music_state
        // + ScreenGame::seat_waiting_member (playing word).
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) =
            joined_waiting_session(room_with_peers(&[5]), move |mut stream| {
                stream.write_all(&encode_frame(4026, &[5, 1, 4])).unwrap();
                written_tx.send(()).unwrap();
            });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session.game.member_music_state(5) == Some(4)
        });
        server.join().unwrap();
        let staged = session.game.staged_waiting_member(5).unwrap();
        assert_eq!(staged.playing_state, 1, "the +0x2130 playing word");
        assert_eq!(staged.music_state, 4, "the +0x217c music word");
    }

    /// Live chain: main.rs::run_play -> apply_waiting_value_member; exe 4028 FUN_00560a00 reads u32 and member only (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn waiting_value_member_pair_is_accepted_without_an_invented_stage() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_waiting_value_member. The
        // global's shell destination is a hand-off.
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(joined_snapshot(), move |mut stream| {
            let event = WaitingValueMemberEvent {
                value: 12,
                member_id: 6,
                tail: vec![],
            };
            stream.write_all(&event.encode()).unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_frame(&mut session);
        server.join().unwrap();
        assert_eq!(session.game.screen(), Screen::Waiting);
    }
}

/// Tier-2 scripted-gateway guards for the key-mode, pick-echo and
/// skill-list family (stories #1002, #1008, #1013, #1014).
mod descriptor_and_skill_family {
    use std::io::Write;
    use std::sync::mpsc;
    use std::thread::sleep;
    use std::time::Duration;

    use o2jam_net::message::{SetRoomMusicEcho, WaitingSkillChanged, WaitingSkillExChanged};
    use o2jam_net::rooms::KeyModeChanged;
    use o2jam_net::Request;
    use o2jam_net::WireMessage;

    use super::super::session_tests::{
        joined_snapshot, joined_waiting_session, paint_frame, paint_until, read_frame,
    };
    use super::super::*;

    /// Live chain: main.rs::run_play -> apply_key_mode_changed; exe 3001 posts 0xbb9 and UI case 0xbb9 resends 4000 (ev_f5b49547a98d90ab108c8eb931a9c19f0388ae9d201421450c4031425d4551f0; ev_982fa2fcf735d999074a041e82ef653c02650b50a3ffff9d144681b7dbbab524); one-byte body is our legacy placeholder (seam).
    #[test]
    fn key_mode_change_queues_a_fresh_song_echo_for_the_master() {
        // Live chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport -> assemble_online_session
        // -> OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_key_mode_changed ->
        // ScreenGame::apply_key_mode_change -> flush_music_send -> 4000.
        let mut room = joined_snapshot();
        room.music_id = 757;
        room.key_mode = 0;
        let (written_tx, written) = mpsc::channel();
        let (reported_tx, reported) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(room, move |mut stream| {
            let change = KeyModeChanged { key_mode: 2 };
            stream.write_all(&change.encode()).unwrap();
            written_tx.send(()).unwrap();
            let frame = read_frame(&mut stream);
            reported_tx.send(frame.id).unwrap();
        });
        written.recv().unwrap();
        for _ in 0..1000 {
            paint_frame(&mut session);
            if let Ok(id) = reported.try_recv() {
                assert_eq!(id, Request::SetRoomMusic.id());
                break;
            }
            sleep(Duration::from_millis(1));
        }
        assert_eq!(session.game.screen(), Screen::Waiting);
        server.join().unwrap();
    }

    /// Live chain: main.rs::run_play -> apply_music_pick_echo -> announce_music_state; exe 4005 handler FUN_0055f3f0 (ev_f5b49547a98d90ab108c8eb931a9c19f0388ae9d201421450c4031425d4551f0) and 4025 send sites pinned in docs/music-availability §2.
    #[test]
    fn song_pick_echo_reannounces_the_staged_room_song() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_music_pick_echo ->
        // announce_music_state -> 4025.
        let mut room = joined_snapshot();
        room.music_id = 757;
        let (written_tx, written) = mpsc::channel();
        let (reported_tx, reported) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(room, move |mut stream| {
            stream
                .write_all(
                    &SetRoomMusicEcho {
                        member_id: 1,
                        tail: vec![],
                    }
                    .encode(),
                )
                .unwrap();
            written_tx.send(()).unwrap();
            let frame = read_frame(&mut stream);
            reported_tx.send(frame.id).unwrap();
        });
        written.recv().unwrap();
        for _ in 0..1000 {
            paint_frame(&mut session);
            if let Ok(id) = reported.try_recv() {
                assert_eq!(id, Request::UpdateMusicState.id());
                break;
            }
            sleep(Duration::from_millis(1));
        }
        server.join().unwrap();
    }

    /// WRONG CODE/TEST fixed: exe 4024 FUN_005602a0 merges the catalog-resolved ids into the equipped vector 0x778a30/0x778a34 and stores the wide value at 0x778a5c; it does not fill the owned ring vectors (ev_f5b49547a98d90ab108c8eb931a9c19f0388ae9d201421450c4031425d4551f0).
    #[test]
    fn skill_list_stages_the_wire_item_ids_in_the_first_slot() {
        // Live chain: main.rs::run_play -> OnlineSession::paint ->
        // apply_waiting_skill_list -> ScreenGame::apply_equipped_wire_words
        // + set_waiting_skill_word.
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(joined_snapshot(), move |mut stream| {
            let event = WaitingSkillChanged {
                item_ids: vec![11, 22],
                value: 7,
                member_id: 1,
            };
            stream.write_all(&event.encode()).unwrap();
            written_tx.send(()).unwrap();
        });
        session.game.set_avatar_source(
            Vec::new(),
            o2jam_file::AvatarItemTable {
                rows: vec![o2jam_file::AvatarItemRow {
                    item_id: 11,
                    item_type: 0,
                    price: 0,
                    params: [(1 << 24) | (5 << 16), 0, 0, 0],
                    flags: (0, 0),
                    name: String::new(),
                    description: String::new(),
                    sprites: Vec::new(),
                }],
            },
        );
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session.game.waiting_skill_word() == 7
        });
        server.join().unwrap();
        assert_eq!(session.game.waiting_skill_word(), 7, "0x778a5c word");
        let items = session.game.equipped_items();
        assert_eq!(items.len(), 1, "id 22 has no catalog row and is skipped");
        assert_eq!(items[0].item_id, 11);
        assert_eq!(items[0].code_byte, 5);
        assert_eq!(items[0].catalog_type, 1);
        assert!(session.game.skill_slots().selected(0).is_none());
        assert!(session.game.skill_slots().selected(1).is_none());
    }

    /// WRONG CODE/TEST fixed: exe 4058 FUN_00560600 is the same equipped-vector merge + 0x778a5c writer; it does not fill the owned ring vectors (ev_f5b49547a98d90ab108c8eb931a9c19f0388ae9d201421450c4031425d4551f0).
    #[test]
    fn extended_skill_list_stages_the_wire_item_ids_in_the_second_slot() {
        // Live chain: main.rs::run_play -> OnlineSession::paint ->
        // apply_waiting_skill_ex_list -> ScreenGame::apply_equipped_wire_words
        // + set_waiting_skill_word.
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(joined_snapshot(), move |mut stream| {
            let event = WaitingSkillExChanged {
                item_ids: vec![33],
                value: 9,
                member_id: 2,
            };
            stream.write_all(&event.encode()).unwrap();
            written_tx.send(()).unwrap();
        });
        session.game.set_avatar_source(
            Vec::new(),
            o2jam_file::AvatarItemTable {
                rows: vec![o2jam_file::AvatarItemRow {
                    item_id: 33,
                    item_type: 0,
                    price: 0,
                    params: [(2 << 24) | (9 << 16), 0, 0, 0],
                    flags: (0, 0),
                    name: String::new(),
                    description: String::new(),
                    sprites: Vec::new(),
                }],
            },
        );
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session.game.waiting_skill_word() == 9
        });
        server.join().unwrap();
        assert_eq!(session.game.waiting_skill_word(), 9, "0x778a5c word");
        let items = session.game.equipped_items();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].item_id, 33);
        assert_eq!(items[0].code_byte, 9);
        assert_eq!(items[0].catalog_type, 2);
        assert!(session.game.skill_slots().selected(0).is_none());
        assert!(session.game.skill_slots().selected(1).is_none());
    }
}

/// Tier-2 scripted-gateway guards for the 5027 peer music-list family
/// (story #1017). The caption read-back stays at the shell seam: the
/// Waiting `MUSICNAME` caption follows the room song, so a peer's list
/// must not move it.
mod music_list_family {
    use std::io::Write;
    use std::sync::mpsc;

    use o2jam_net::frame::encode_frame;

    use super::super::session_tests::{
        joined_snapshot, joined_waiting_session, member_on_team, paint_until,
    };

    // ev_c129c15e1d0b02f2c35a4032d00f81ce2b3de6336c433efbe78d5439ce250068
    // (0x563880 / file 0x163880, docs/pins/net-c1.md).
    /// Live chain: main.rs::run_play -> apply_member_music_list; exe 5027 FUN_00563880 and 0x540db0 row reader (ev_f5b49547a98d90ab108c8eb931a9c19f0388ae9d201421450c4031425d4551f0; ev_b1337c3e344546eba5fef9e0d5142bdbe72f44e6a4da9e3be0078e28f0a0a0a6).
    #[test]
    fn peer_music_list_lands_on_the_named_seat_and_leaves_our_caption_alone() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_wire_at -> poll_waiting_chat ->
        // drain_waiting_chat -> apply_waiting_frame ->
        // apply_member_music_list -> ScreenGame::seat_waiting_member ->
        // paint_waiting_music (room caption source).
        let mut room = joined_snapshot();
        room.music_id = 757;
        room.slots[0].member = Some(member_on_team("HOST", true, 0));
        room.slots[2].state_code = 2;
        room.slots[2].member = Some(member_on_team("PEER", false, 1));
        let mut body = vec![2u8];
        body.extend_from_slice(&2i32.to_le_bytes());
        body.extend_from_slice(&757u16.to_le_bytes());
        body.extend_from_slice(&900u16.to_le_bytes());
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(room, move |mut stream| {
            stream.write_all(&encode_frame(5027, &body)).unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session
                .game
                .staged_waiting_member(2)
                .is_some_and(|member| member.music_ids.len() == 2)
        });
        server.join().unwrap();
        assert_eq!(
            session.game.staged_waiting_member(2).unwrap().music_ids,
            vec![757, 900],
            "the 0x540db0 row belongs to the named peer seat"
        );
        assert!(
            session
                .game
                .staged_waiting_member(0)
                .is_some_and(|member| member.music_ids.is_empty()),
            "our own row keeps its list"
        );
        assert_eq!(
            session.game.room_music_id(),
            Some(757),
            "the Waiting caption keeps the room song"
        );
    }
}

/// Tier-2 scripted-gateway guard for the 4043 live-state drain arm
/// (story #956). The team byte reaches the peer seat with the exe's
/// `+1` store increment (`0x540d40`, file `0x140d40`).
mod live_state_team_family {
    use std::io::Write;
    use std::sync::mpsc;

    use o2jam_net::relay::{LiveStateResponse, MemberInfo, MemberLiveState};
    use o2jam_net::WireMessage;

    use super::super::session_tests::{
        joined_snapshot, joined_waiting_session, member_on_team, paint_until,
    };

    /// One active peer with raw wire team 3 and all other fields empty.
    fn live_snapshot() -> LiveStateResponse {
        let mut members = std::array::from_fn(|_| MemberLiveState::default());
        members[1] = MemberLiveState {
            active: true,
            info: Some(MemberInfo {
                member_id: 1,
                nickname: "WIREPEER".to_owned(),
                level: 12,
                gender: 0,
                gem: 34,
                team: 3,
                ready: false,
                music_state: 0,
                equipments: [0; 17],
                music_ids: vec![757],
                cash_point: 0,
                free_pass: 0,
                playing_state: 0,
                live_extra: 0,
                is_room_master: false,
                win_streak: 0,
            }),
        };
        LiveStateResponse {
            member_id: 0,
            user_count: 2,
            win_streak: 0,
            members,
        }
    }

    /// Live chain: main.rs::run_play -> apply_live_state; exe 4043 FUN_00559b50 and team reader 0x540d40 stores wire+1 (ev_f5b49547a98d90ab108c8eb931a9c19f0388ae9d201421450c4031425d4551f0; ev_b1337c3e344546eba5fef9e0d5142bdbe72f44e6a4da9e3be0078e28f0a0a0a6).
    #[test]
    fn live_state_4043_lands_the_incremented_team_on_the_named_peer() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_wire_at -> poll_waiting_chat ->
        // drain_waiting_chat -> apply_waiting_frame -> apply_live_state ->
        // ScreenGame::seat_waiting_member -> paint_waiting_seat_marks.
        let mut room = joined_snapshot();
        room.slots[1].state_code = 2;
        room.slots[1].member = Some(member_on_team("PEER", false, 0));
        let snapshot = live_snapshot();
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(room, move |mut stream| {
            stream.write_all(&snapshot.encode()).unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session
                .game
                .staged_waiting_member(1)
                .is_some_and(|member| member.team == 4)
        });
        server.join().unwrap();
        let staged = session.game.staged_waiting_member(1).unwrap();
        assert_eq!(staged.team, 4, "wire team 3 stores as 4 in the seat");
        assert_eq!(staged.music_ids, vec![757], "the same row's music list");
    }
}

/// Tier-2 scripted-gateway guard for the 2026 premium-time handler
/// (story #962). The exact description text stays OPEN; the row format
/// and bitmask line counts are pinned in `o2jam-net::relay`.
mod premium_time_family {
    use std::io::Write;
    use std::sync::mpsc;

    use o2jam_net::frame::encode_frame;
    use o2jam_net::relay::PREMIUM_TIME_COMMAND;

    use super::super::session_tests::{channel_session, paint_until};

    /// Live chain: main.rs::run_online -> apply_premium_time_list; exe 2026 FUN_0055a9a0 reads count and u16+5-byte rows (ev_f5b49547a98d90ab108c8eb931a9c19f0388ae9d201421450c4031425d4551f0).
    #[test]
    fn premium_time_2026_stages_its_rows_on_the_scripted_gateway() {
        // Live chain: main.rs::run_online -> assemble_online_session ->
        // OnlineSession::paint -> poll_wire_at -> poll_lobby_chat ->
        // drain_lobby_chat -> apply_lobby_frame -> apply_premium_time_list.
        let mut body = 2u32.to_le_bytes().to_vec();
        body.extend_from_slice(&0x1234u16.to_le_bytes());
        body.extend_from_slice(&[1, 2, 3, 4, 5]);
        body.extend_from_slice(&0x0807u16.to_le_bytes());
        body.extend_from_slice(&[8, 9, 10, 0, 0]);
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = channel_session(move |mut stream| {
            stream
                .write_all(&encode_frame(PREMIUM_TIME_COMMAND, &body))
                .unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            !session.premium_time_rows.is_empty()
        });
        server.join().unwrap();
        assert_eq!(session.premium_time_rows.len(), 2);
        assert_eq!(session.premium_time_rows[0].song_id, 0x1234);
        assert_eq!(session.premium_time_rows[0].status, [1, 2, 3, 4, 5]);
        assert_eq!(session.premium_time_rows[1].song_id, 0x0807);
    }
}

/// Tier-2 scripted-gateway guards for the 3009 kick notice (#1005).
/// The exe formats the evicted seat's nickname into the template at
/// `0x64da3c`; the 3009 body carries only the seat index and action,
/// so the staged member row is the source of the name.
mod kick_caption_family {
    use std::io::Write;
    use std::sync::mpsc;

    use o2jam_net::rooms::{RoomSlotState, RoomSlotUpdate};
    use o2jam_net::WireMessage;

    use super::super::session_tests::{
        joined_snapshot, joined_waiting_session, member_on_team, paint_until,
    };

    /// Live chain: main.rs::run_play -> apply_slot_update -> stage_player_kicked_caption; exe 3009 template 0x64da3c with seat name (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn slot_update_kick_interpolates_the_staged_member_nickname() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_slot_update ->
        // ScreenGame::stage_player_kicked_caption -> paint_waiting ->
        // paint_information_message.
        let mut room = joined_snapshot();
        room.slots[1].state_code = RoomSlotState::Occupied as i32;
        room.slots[1].member = Some(member_on_team("KICKME", false, 1));
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(room, move |mut stream| {
            let update = RoomSlotUpdate {
                index: 1,
                action_code: 3,
            };
            stream.write_all(&update.encode()).unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session.game.staged_waiting_member(1).is_none()
                && session
                    .game
                    .waiting_chat()
                    .iter()
                    .any(|row| row.text == "[정보] KICKME님이 강퇴 당하셨습니다.")
        });
        server.join().unwrap();
        assert!(
            session.game.staged_waiting_member(1).is_none(),
            "3009 clears occupancy of the evicted seat"
        );
        let rendered: Vec<String> = session
            .game
            .waiting_chat()
            .iter()
            .map(o2jam_shell::screens::paint::waiting_chat_row_text)
            .filter(|line| line.contains("강퇴"))
            .collect();
        assert_eq!(
            rendered,
            vec!["[정보] KICKME님이 강퇴 당하셨습니다.".to_string()],
            "3009 appends the raw formatted caption with no double sender bracket"
        );
    }
}

/// Tier-2 caption guards for 3014 (#1007) and the 4011 settings
/// mismatch (#1010). Both captions are pinned in `docs/pins/net-b.md`.
mod caption_arms_family {
    use std::io::Write;
    use std::sync::mpsc;

    use o2jam_net::message::{RoomDisappearedNotice, StartGameAnswer};
    use o2jam_net::WireMessage;

    use super::super::session_tests::{
        joined_snapshot, joined_waiting_session, member_on_team, paint_until,
    };
    use super::super::*;

    const ROOM_DISAPPEARED: &str = "공연대기실이 사라졌습니다.";
    const START_CONFIG_ERROR: &str = "게임설정 조작 오류로 게임을 중단합니다..";

    /// Live chain: main.rs::run_play -> apply_room_disappeared_notice; exe 3014 FUN_0055f210 caption 0x64daa4 (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn room_disappeared_posts_its_pinned_caption_with_the_seat_clear() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_room_disappeared_notice ->
        // ScreenGame::stage_waiting_wire_caption -> waiting_notice.
        let mut room = joined_snapshot();
        room.slots[1].state_code = 2;
        room.slots[1].member = Some(member_on_team("PEER", false, 1));
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(room, move |mut stream| {
            stream
                .write_all(&RoomDisappearedNotice { tail: vec![] }.encode())
                .unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            session.game.waiting_wire_caption_text().as_deref() == Some(ROOM_DISAPPEARED)
                && session.game.staged_waiting_member(1).is_none()
        });
        server.join().unwrap();
        assert_eq!(
            session.game.waiting_wire_caption_text().as_deref(),
            Some(ROOM_DISAPPEARED)
        );
        assert_eq!(session.game.screen(), Screen::Room);
        assert!(session.game.dialog_owns_input());
    }

    /// One 4011 result-zero answer with the staged settings word set to
    /// `word`. The room's mode 1 / arena 2 expects `1 * 12 + 1 + 2`.
    fn start_answer_with_settings_word_in_room(
        word: i32,
        battle: bool,
    ) -> (OnlineSession, std::thread::JoinHandle<()>) {
        let mut room = joined_snapshot();
        room.difficulty = 1;
        room.arena = 2;
        if battle {
            room.game_mode = o2jam_net::GameMode::Live as u8;
        }
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(room, move |mut stream| {
            stream
                .write_all(&StartGameAnswer { result: 0 }.encode())
                .unwrap();
            written_tx.send(()).unwrap();
        });
        written.recv().unwrap();
        session.game.set_room_settings_word(Some(word));
        (session, server)
    }

    fn start_answer_with_settings_word(word: i32) -> (OnlineSession, std::thread::JoinHandle<()>) {
        start_answer_with_settings_word_in_room(word, false)
    }

    /// Live chain: main.rs::run_play -> apply_start_game_answer; exe 4011 FUN_0055f630 compares settings word and posts 0x64dac0 (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn settings_word_mismatch_on_result_zero_posts_the_config_error_caption() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_start_game_answer ->
        // ScreenGame::stage_waiting_wire_caption -> waiting_notice.
        let (mut session, server) = start_answer_with_settings_word(999);
        paint_until(&mut session, |session| {
            session.game.waiting_wire_caption_text().as_deref() == Some(START_CONFIG_ERROR)
        });
        server.join().unwrap();
        assert_eq!(
            session.game.waiting_wire_caption_text().as_deref(),
            Some(START_CONFIG_ERROR)
        );
        assert!(session.game.dialog_owns_input());
        assert_eq!(session.game.screen(), Screen::Waiting);
    }

    /// Live chain: main.rs::run_play -> apply_start_game_answer; exe 4011 FUN_0055f630 success arm (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn matching_settings_word_keeps_result_zero_on_the_loading_walk() {
        // Live chain: same 4011 drain with the settings words equal;
        // the exe's success arm takes the Loading transition instead.
        let (mut session, server) = start_answer_with_settings_word(15);
        paint_until(&mut session, |session| {
            session.game.screen() == Screen::Loading
        });
        server.join().unwrap();
        assert_eq!(session.game.waiting_notice(), None);
    }

    /// Live chain: main.rs::run_play -> apply_start_game_answer; exe 4011 high-nibble branch compares arena+0x25 (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn battle_settings_word_mismatch_posts_the_config_error_caption() {
        // Live chain: main.rs::run_play -> assemble_online_session ->
        // OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_start_game_answer ->
        // start_settings_word_mismatches (battle arm) ->
        // ScreenGame::stage_waiting_wire_caption -> waiting_notice.
        let (mut session, server) = start_answer_with_settings_word_in_room(999, true);
        paint_until(&mut session, |session| {
            session.game.waiting_wire_caption_text().as_deref() == Some(START_CONFIG_ERROR)
        });
        server.join().unwrap();
        assert_eq!(
            session.game.waiting_wire_caption_text().as_deref(),
            Some(START_CONFIG_ERROR)
        );
        assert!(session.game.dialog_owns_input());
        assert_eq!(session.game.screen(), Screen::Waiting);
    }

    /// Live chain: main.rs::run_play -> apply_start_game_answer; exe 4011 high-nibble branch arena+0x25 success (ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5).
    #[test]
    fn matching_battle_settings_word_keeps_result_zero_on_the_loading_walk() {
        // Live chain: the same 4011 answer with settings equal to
        // arena + 0x25; the battle success arm reaches Loading.
        let (mut session, server) = start_answer_with_settings_word_in_room(2 + 0x25, true);
        paint_until(&mut session, |session| {
            session.game.screen() == Screen::Loading
        });
        server.join().unwrap();
        assert_eq!(session.game.waiting_notice(), None);
    }
}

/// Frame leg for the 2026 premium-row painter (#962). The wire decode
/// and staging guard above pins the packet; this guard proves the
/// staged song ids ink into the Channel frame. The description text
/// source stays unpinned, so no prose is asserted.
mod premium_time_paint_family {
    use std::io::Write;
    use std::sync::mpsc;

    use o2jam_net::frame::encode_frame;
    use o2jam_net::relay::PREMIUM_TIME_COMMAND;

    use super::super::session_tests::{channel_session, paint_until, painted_game_frame};

    /// Live chain: main.rs::run_online -> apply_premium_time_list -> paint_channel; exe 2026 FUN_0055a9a0 rows (ev_f5b49547a98d90ab108c8eb931a9c19f0388ae9d201421450c4031425d4551f0); description text stays OPEN.
    #[test]
    fn premium_time_2026_drain_stages_rows_and_inks_the_channel_frame() {
        // Live chain: main.rs::run_online -> assemble_online_session ->
        // OnlineSession::paint -> poll_wire_at -> poll_lobby_chat ->
        // drain_lobby_chat -> apply_lobby_frame -> apply_premium_time_list
        // -> ScreenGame::set_premium_time_rows -> paint_channel ->
        // paint_premium_time_rows. The description text and rect stay OPEN.
        let mut body = 2u32.to_le_bytes().to_vec();
        body.extend_from_slice(&757u16.to_le_bytes());
        body.extend_from_slice(&[1, 2, 3, 4, 5]);
        body.extend_from_slice(&0x1234u16.to_le_bytes());
        body.extend_from_slice(&[0; 5]);
        let (trigger, start_wire) = mpsc::channel();
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = channel_session(move |mut stream| {
            start_wire.recv().unwrap();
            stream
                .write_all(&encode_frame(PREMIUM_TIME_COMMAND, &body))
                .unwrap();
            written_tx.send(()).unwrap();
        });
        let before = painted_game_frame(&mut session);
        assert!(session.game.premium_time_rows().is_empty());
        trigger.send(()).unwrap();
        written.recv().unwrap();
        paint_until(&mut session, |session| {
            !session.game.premium_time_rows().is_empty()
        });
        let staged = session.game.premium_time_rows().to_vec();
        assert_eq!(staged.len(), 2);
        assert_eq!(staged[0].song_id, 757);
        assert_eq!(staged[0].status, [1, 2, 3, 4, 5]);
        assert_eq!(staged[1].song_id, 0x1234);
        server.join().unwrap();
        let after = painted_game_frame(&mut session);
        assert!(
            before != after,
            "the drained premium rows changed the Channel frame"
        );
    }
}

/// Tier-2 scripted-gateway guard for the 3001 descriptor body
/// (story #1002, VA `0x55ca00` / file `0x15ca00`).
mod key_mode_descriptor_family {
    use std::io::Write;
    use std::sync::mpsc;

    use o2jam_net::message::KeyModeDescriptorChanged;
    use o2jam_net::WireMessage;
    use o2jam_shell::screens::game::WaitingRoomDescriptor;

    use super::super::session_tests::{joined_snapshot, joined_waiting_session, paint_frame};

    /// WRONG CODE fixed: exe 3001 FUN_0055ca00 writes only room-info word 0x7789d8 (ev_f5b49547a98d90ab108c8eb931a9c19f0388ae9d201421450c4031425d4551f0); row member staging removed and test now asserts None.
    #[test]
    fn key_mode_descriptor_3001_stages_the_waiting_descriptor_and_member_word() {
        // Live chain: main.rs::run_play -> setup_online ->
        // connect::connect_and_login_with_transport -> assemble_online_session
        // -> OnlineSession::paint -> poll_waiting_chat -> drain_waiting_chat
        // -> apply_waiting_frame -> apply_key_mode_changed ->
        // ScreenGame::stage_waiting_descriptor + apply_key_mode_descriptor.
        // Exe: FUN_0055ca00 (VA 0x55ca00, ev_0280726978660a604f734f5c35315732c621f62f526aaff0d1e1f29e632238e5)
        // writes only the room-info word 0x7789d8; it writes no room row
        // member word, so room_member_word(3) stays unset.
        let (written_tx, written) = mpsc::channel();
        let (mut session, server) = joined_waiting_session(joined_snapshot(), move |mut stream| {
            let change = KeyModeDescriptorChanged {
                first_string: "Room 3001".to_owned(),
                second_string: "Song 3001".to_owned(),
                flag_bytes: [1, 2, 3, 4, 5],
                member_word_flag: 0xF123,
            };
            stream.write_all(&change.encode()).unwrap();
            written_tx.send(()).unwrap();
        });
        session.game.set_waiting_room_number(3);
        written.recv().unwrap();
        paint_frame(&mut session);
        server.join().unwrap();

        let expected = WaitingRoomDescriptor {
            first_string: "Room 3001".to_owned(),
            second_string: "Song 3001".to_owned(),
            flag_bytes: [1, 2, 3, 4, 5],
        };
        assert_eq!(session.game.waiting_descriptor(), &expected);
        assert_eq!(
            session.game.room_member_word(3),
            None,
            "3001 writes only 0x7789d8, never a room-row member word"
        );
    }
}
