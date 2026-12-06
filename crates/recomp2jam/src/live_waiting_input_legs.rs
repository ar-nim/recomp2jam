//! Tier 3 live-input legs for Waiting speed and skill-ring controls (#916).
//!
//! Each leg boots through `connect::connect_and_login_with_transport`,
//! walks into Waiting with pointer snapshots, presses a staged `.bnd`
//! rect and reads the painted or mirrored outcome. Missing
//! `install-root` skips the leg cleanly (CI has no game data). Exe
//! reads are pinned in `docs/parity/waiting-interaction-statics.md`.

#[cfg(test)]
mod live_waiting_input_tests {
    use std::io::Write;
    use std::sync::mpsc;

    use o2jam_net::rooms::WaitingUserMessage;
    use o2jam_net::testing::{fake_gateway, read_frame};
    use o2jam_net::{
        AuthResponse, ChannelList, ChannelLoginResponse, JoinRoomResponse, Request, RoomList,
        RoomSlot, RoomSlotState, SetRoomParams, WireMessage,
    };
    use o2jam_shell::screens::lobby_controls::{
        WAITING_CHAT_SCROLL_DOWN_CODE, WAITING_CHAT_SCROLL_UP_CODE, WAITING_CHAT_TRACK_CODE,
    };
    use o2jam_shell::screens::paint::WaitingSkillItem;
    use o2jam_shell::screens::side::{
        CreateSheetHint, CreateSheetMode, MyRoomNotice, RoomDialog, CREATE_ROOM_CANCEL_CODE,
        CREATE_ROOM_CREATE_CODE, CREATE_ROOM_LIVE_MODE_CODE, CREATE_ROOM_NORMAL_MODE_CODE,
    };
    use o2jam_shell::staging::Dialog;
    use o2jam_shell::{GameLoop, InputSnapshot, Keymap, Screen};
    use winit::keyboard::KeyCode;

    use crate::live_leg_support::*;
    use crate::session::OnlineSession;

    const SPEED_LEFT: &str = "IDC_BUTTON_SWAIT_SPEED_LEFT";
    const SPEED_RIGHT: &str = "IDC_BUTTON_SWAIT_SPEED_RIGHT";
    const SPEED_NUM: &str = "IDC_IMAGE_SWAIT_SPEED_NUM";
    const FIRST_SKILL: &str = "IDC_IMAGE_SWAIT_1SKILL";
    const SECOND_SKILL: &str = "IDC_IMAGE_SWAIT_2SKILL";
    const THIRD_SKILL: &str = "IDC_IMAGE_SWAIT_3SKILL";
    const MUSELECT: &str = "IDC_BUTTON_SWAIT_MUSELECT";
    const MESSENGER: &str = "IDC_BUTTON_SWAIT_MESSENGER";
    const MESSENGER_LAMP: &str = "IDC_IMAGE_SWAIT_MESSENGER_ALRAM";
    const CHAT_LIST: &str = "IDC_LIST_SWAIT_CHAT";
    /// Rows a chat leg pushes: more than the five-row box, so a step
    /// has somewhere to go.
    const CHAT_ROWS: usize = 12;

    /// Absolute centre of one staged Waiting control. Geometry comes
    /// from the installed `.bnd`, never from a literal point.
    fn staged_centre(session: &mut OnlineSession, id: &str) -> (i32, i32) {
        rect_centre(staged_rect(session, id))
    }

    /// One staged Waiting control's absolute rect.
    fn staged_rect(session: &mut OnlineSession, id: &str) -> o2jam_render::Rect {
        session
            .game_mut()
            .scene_placements(Screen::Waiting)
            .iter()
            .find(|placed| placed.id == id)
            .unwrap_or_else(|| panic!("Waiting does not stage {id}"))
            .rect
    }

    /// Native pixels of one staged control, painted through the same
    /// session paint call the window uses.
    fn staged_pixels(session: &mut OnlineSession, id: &str) -> Vec<u32> {
        let rect = staged_rect(session, id);
        staged_rect_pixels(session, rect)
    }

    /// One staged Waiting control's rect, by control code: the chat
    /// scrollbar's children carry no `ControlList` id of their own here.
    fn staged_code_rect(session: &mut OnlineSession, code: u32) -> o2jam_render::Rect {
        session
            .game_mut()
            .scene_placements(Screen::Waiting)
            .iter()
            .find(|placed| placed.code == code)
            .unwrap_or_else(|| panic!("Waiting does not stage {code:#x}"))
            .rect
    }

    /// Click a staged rect through the live input seam.
    fn press(session: &mut OnlineSession, id: &str) {
        let (x, y) = staged_centre(session, id);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
    }

    /// Stage one owned ring explicitly; the exe's server item fill
    /// is still OPEN (`docs/caption-sources.md`), so the test names
    /// its source instead of inventing a wire reply.
    fn stage_skill_slot(session: &mut OnlineSession, slot: usize, ids: [i32; 3]) {
        let items = ids
            .into_iter()
            .map(|id| WaitingSkillItem::owned(id, 7, 0))
            .collect();
        assert!(
            session.game_mut().set_skill_slot_items(slot, items),
            "slot {slot} accepts the staged owned ring"
        );
    }

    /// Selected owned-item id of one staged ring.
    fn selected_skill_id(session: &mut OnlineSession, slot: usize) -> Option<i32> {
        session
            .game_mut()
            .skill_slots()
            .selected(slot)
            .map(|item| item.id)
    }

    /// Boot through the real socket to Waiting, then drain the join
    /// answer frames so a later wire assertion sees only this press.
    fn boot_waiting(gateway: &LiveLegGateway) -> OnlineSession {
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        while gateway.reports.try_recv().is_ok() {}
        session
    }

    /// Scripted 3003 answer whose only peer occupies the named seat.
    /// The gateway sends this snapshot; no test writes the shell's
    /// waiting room directly.
    fn joined_room_with_peer_in_seat(seat: usize) -> o2jam_net::JoinedRoom {
        let mut room = joined_room(0, true);
        let peer = room.slots[1]
            .member
            .take()
            .expect("the joined room carries a peer");
        room.slots[1].state_code = RoomSlotState::Unoccupied as i32;
        room.slots[seat] = RoomSlot {
            index: u8::try_from(seat).expect("a Waiting seat fits a byte"),
            state_code: RoomSlotState::Occupied as i32,
            member: Some(peer),
        };
        room
    }

    /// The room's mirrored speed, read from the joined snapshot.
    fn room_speed(session: &mut OnlineSession) -> u8 {
        session
            .game_mut()
            .room_music_selection()
            .expect("the joined room carries a song")
            .speed
    }

    /// #916 speed LEFT: the exe's `FUN_004b7c60` (VA `0x4b7c60`,
    /// file `0xb7c60`, `ev_737b6e4c…`) subtracts one from its speed
    /// global only while the global is nonzero, mirrors the result,
    /// and rebuilds the LEVEL caption. Our arm floors at zero and
    /// queues no 4000 body.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::step_waiting_speed` -> `paint_waiting_speed_art`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_waiting_speed_left_mirrors_and_repaints_the_lower_step_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_speed_left_mirrors_and_repaints_the_lower_step_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        while gateway.reports.try_recv().is_ok() {}
        let before = staged_pixels(&mut session, SPEED_NUM);

        press(&mut session, SPEED_LEFT);
        assert_eq!(
            room_speed(&mut session),
            0,
            "LEFT from the wired speed 1 steps the mirror down to 0"
        );
        assert!(
            staged_pixels(&mut session, SPEED_NUM) != before,
            "the stepped speed must repaint its staged number plate"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a speed press stages art without sending a wire frame"
        );
        finish(session, gateway.server);
    }

    /// #916 speed RIGHT: the same exe arm (`FUN_004b7c60`, VA
    /// `0x4b7c60`, file `0xb7c60`, `ev_737b6e4c…`) increments only
    /// while its global is below `0xb`, so a second press at the
    /// ceiling stays on `XR`. The guard drives two real presses on
    /// the staged rect.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::step_waiting_speed` -> `paint_waiting_speed_art`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_waiting_speed_right_stays_at_the_eleven_ceiling_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_speed_right_stays_at_the_eleven_ceiling_from_boot: missing install-root interface archive");
            return;
        }
        let mut room = joined_room(0, true);
        room.speed = 10;
        let gateway = spawn_live_leg_gateway(room);
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        while gateway.reports.try_recv().is_ok() {}
        let before = staged_pixels(&mut session, SPEED_NUM);

        press(&mut session, SPEED_RIGHT);
        assert_eq!(
            room_speed(&mut session),
            11,
            "RIGHT from the wired speed 10 reaches the XR ceiling"
        );
        assert!(
            staged_pixels(&mut session, SPEED_NUM) != before,
            "the ceiling speed must repaint its staged number plate"
        );
        press(&mut session, SPEED_RIGHT);
        assert_eq!(
            room_speed(&mut session),
            11,
            "a second RIGHT at the ceiling stays on 11"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a speed press stages art without sending a wire frame"
        );
        finish(session, gateway.server);
    }

    /// #916 first skill ring: `FUN_004bb760` (VA `0x4bb760`, file
    /// `0xbb760`, `ev_737b6e4c…`) steps the selection at control
    /// `+0x35c` over an owned vector at `0x779610` with stride `0xc`;
    /// LEFT wraps from the first item to the last, RIGHT wraps back
    /// to the first, and the chosen id repaints the skill rect.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::skill_step_at` -> `WaitingSkillSlots::cycle` ->
    /// `paint_waiting_skills` -> `paint_waiting_skillcounts`.
    /// The server item fill is OPEN (`docs/caption-sources.md`), so
    /// the leg stages three owned ids explicitly. Archives absent ->
    /// skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_waiting_first_skill_arrows_wrap_the_staged_ring_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_first_skill_arrows_wrap_the_staged_ring_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        while gateway.reports.try_recv().is_ok() {}
        let items = [111, 222, 333]
            .into_iter()
            .map(|id| WaitingSkillItem::owned(id, 0, 0))
            .collect();
        assert!(
            session.game_mut().set_skill_slot_items(0, items),
            "the first skill slot accepts the staged owned ring"
        );
        let ring_before = staged_pixels(&mut session, FIRST_SKILL);

        press(&mut session, "IDC_BUTTON_SWAIT_1SKILLLEFT");
        assert_eq!(
            session
                .game_mut()
                .skill_slots()
                .selected(0)
                .map(|item| item.id),
            Some(333),
            "LEFT from the first item wraps to the last owned item"
        );
        assert!(
            staged_pixels(&mut session, FIRST_SKILL) != ring_before,
            "the wrapped ring must repaint its selected id"
        );
        press(&mut session, "IDC_BUTTON_SWAIT_1SKILLRIGHT");
        assert_eq!(
            session
                .game_mut()
                .skill_slots()
                .selected(0)
                .map(|item| item.id),
            Some(111),
            "RIGHT from the last item wraps to the first owned item"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a skill press stages art without sending a wire frame"
        );
        finish(session, gateway.server);
    }

    /// #916 second skill ring: the exe arm `FUN_004bbb30` (VA
    /// `0x4bbb30`, file `0xbbb30`,
    /// `ev_f07c9022d989b1d5b2511bbc657c548bf4b5769f88a4b39deb39f91d2cef94ff`)
    /// owns `0x16200052`/`0x16200053`. Its selection word is control
    /// `+0x360`; the owned vector runs `0x779620..0x779624` with a
    /// `0xc` stride (id at `+4`, count halfword at `+8`). LEFT wraps
    /// to the last item and RIGHT wraps to zero; the chosen id paints
    /// ring `0x16500059` and count caption `0x1640005f`, with no wire
    /// send. The ready gate at control `+0xda` comes from
    /// `FUN_004b81e0` (VA `0x4b81e0`, file `0xb81e0`, same evidence).
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::skill_step_at` -> `WaitingSkillSlots::cycle` ->
    /// `paint_waiting_skills` -> `paint_waiting_skillcounts`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_waiting_second_skill_arrows_wrap_the_staged_ring_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_second_skill_arrows_wrap_the_staged_ring_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        while gateway.reports.try_recv().is_ok() {}
        stage_skill_slot(&mut session, 1, [444, 555, 666]);
        let ring_before = staged_pixels(&mut session, SECOND_SKILL);

        press(&mut session, "IDC_BUTTON_SWAIT_2SKILLLEFT");
        assert_eq!(
            selected_skill_id(&mut session, 1),
            Some(666),
            "LEFT from the second-ring first item wraps to the last owned item"
        );
        assert!(
            staged_pixels(&mut session, SECOND_SKILL) != ring_before,
            "the wrapped second ring must repaint its selected id"
        );
        press(&mut session, "IDC_BUTTON_SWAIT_2SKILLRIGHT");
        assert_eq!(
            selected_skill_id(&mut session, 1),
            Some(444),
            "RIGHT from the second-ring last item wraps to the first owned item"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a second-ring press stages art without sending a wire frame"
        );
        finish(session, gateway.server);
    }

    /// #916 third skill ring: the exe arm `FUN_004bbf20` (VA
    /// `0x4bbf20`, file `0xbbf20`,
    /// `ev_f07c9022d989b1d5b2511bbc657c548bf4b5769f88a4b39deb39f91d2cef94ff`)
    /// owns `0x16200054`/`0x16200055`. Its selection word is control
    /// `+0x364`; the owned vector runs `0x779630..0x779634` with a
    /// `0xc` stride (id at `+4`, count halfword at `+8`). LEFT wraps
    /// to the last item and RIGHT wraps to zero; the chosen id paints
    /// ring `0x1650005a` and count caption `0x16400060`, with no wire
    /// send. The ready gate at control `+0xda` comes from
    /// `FUN_004b81e0` (VA `0x4b81e0`, file `0xb81e0`, same evidence).
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::skill_step_at` -> `WaitingSkillSlots::cycle` ->
    /// `paint_waiting_skills` -> `paint_waiting_skillcounts`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_waiting_third_skill_arrows_wrap_the_staged_ring_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_third_skill_arrows_wrap_the_staged_ring_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        while gateway.reports.try_recv().is_ok() {}
        stage_skill_slot(&mut session, 2, [777, 888, 999]);
        let ring_before = staged_pixels(&mut session, THIRD_SKILL);

        press(&mut session, "IDC_BUTTON_SWAIT_3SKILLLEFT");
        assert_eq!(
            selected_skill_id(&mut session, 2),
            Some(999),
            "LEFT from the third-ring first item wraps to the last owned item"
        );
        assert!(
            staged_pixels(&mut session, THIRD_SKILL) != ring_before,
            "the wrapped third ring must repaint its selected id"
        );
        press(&mut session, "IDC_BUTTON_SWAIT_3SKILLRIGHT");
        assert_eq!(
            selected_skill_id(&mut session, 2),
            Some(777),
            "RIGHT from the third-ring last item wraps to the first owned item"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a third-ring press stages art without sending a wire frame"
        );
        finish(session, gateway.server);
    }

    /// #916 `EXTEND2` (`0x16015023`): the exe's `FUN_004b7c60`
    /// (VA `0x4b7c60`, file `0xb7c60`, `ev_9546963…`) answers every
    /// seat code through `0x16015029`; `FUN_004b8b90` (VA `0x4b8b90`,
    /// file `0xb8b90`, same batch) subtracts `0x16015022`, so this
    /// rect names seat 1. An occupied row with a name other than the
    /// local player's feeds the whisper compose path and no socket.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::click_waiting_button` -> `ScreenGame::waiting_seat_at`
    /// -> `waiting_seat_index`. Archives absent -> skip cleanly (CI
    /// has no game data).
    #[test]
    fn tier3_live_waiting_extend2_whispers_the_second_seat_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_extend2_whispers_the_second_seat_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_waiting(&gateway);

        press(&mut session, "IDC_BUTTON_SWAIT_EXTEND2");
        assert_eq!(
            session.game_mut().last_waiting_seat_press(),
            Some((1, "peer")),
            "EXTEND2 must name the peer in seat one"
        );
        assert_eq!(
            session.game_mut().web_whisper_target(),
            Some("peer"),
            "the second seat must stage the whisper recipient"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a seat press stages a whisper target without sending a wire frame"
        );
        finish(session, gateway.server);
    }

    /// #916 `EXTEND6` (`0x16015027`): the same exe seat arm
    /// (`FUN_004b7c60` VA `0x4b7c60`, file `0xb7c60`,
    /// `ev_9546963…`) answers the whole `0x16015022..0x16015029`
    /// range, and the second arm maps this code to seat 5 (file
    /// `0xb8b90`). The guard drives the staged rect from the boot
    /// walk with a peer staged in that seat by the scripted 3003
    /// answer.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::click_waiting_button` -> `ScreenGame::waiting_seat_at`
    /// -> `waiting_seat_index`. Archives absent -> skip cleanly (CI
    /// has no game data).
    #[test]
    fn tier3_live_waiting_extend6_whispers_the_sixth_seat_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_extend6_whispers_the_sixth_seat_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room_with_peer_in_seat(5));
        let mut session = boot_waiting(&gateway);

        press(&mut session, "IDC_BUTTON_SWAIT_EXTEND6");
        assert_eq!(
            session.game_mut().last_waiting_seat_press(),
            Some((5, "peer")),
            "EXTEND6 must name the peer in seat five"
        );
        assert_eq!(
            session.game_mut().web_whisper_target(),
            Some("peer"),
            "the sixth seat must stage the whisper recipient"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a seat press stages a whisper target without sending a wire frame"
        );
        finish(session, gateway.server);
    }

    /// Boot to Waiting while the scripted 3003 answer seats its only
    /// peer in `seat`. The gateway holds the socket through the press,
    /// so the wire assertion that follows sees only this click.
    fn boot_with_peer_in_seat(seat: usize) -> (OnlineSession, LiveLegGateway) {
        let gateway = spawn_live_leg_gateway(joined_room_with_peer_in_seat(seat));
        let session = boot_waiting(&gateway);
        (session, gateway)
    }

    /// Press one staged seat rect and assert the exe's whisper target.
    /// The range and the seat number are pinned in
    /// `docs/parity/waiting-interaction-statics.md` (fifth wave).
    fn assert_seat_whispers(id: &str, seat: usize, seat_word: &str) {
        let (mut session, gateway) = boot_with_peer_in_seat(seat);

        press(&mut session, id);
        assert_eq!(
            session.game_mut().last_waiting_seat_press(),
            Some((seat, "peer")),
            "{id} must name the peer in {seat_word}"
        );
        assert_eq!(
            session.game_mut().web_whisper_target(),
            Some("peer"),
            "{id} must stage the whisper recipient"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a seat press stages a whisper target without sending a wire frame"
        );
        finish(session, gateway.server);
    }

    /// #916 `EXTEND3` (`0x16015024`): `FUN_004b7c60` (VA `0x4b7c60`,
    /// file `0xb7c60`, `ev_2cabcbfa…`) accepts codes above `0x16015021`
    /// and below `0x1601502a`; `FUN_004b8b90` (VA `0x4b8b90`, file
    /// `0xb8b90`, same batch) subtracts `0x16015022`, naming seat 2.
    /// Occupied rows with a foreign name feed the whisper compose path.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::click_waiting_button` -> `ScreenGame::waiting_seat_at`
    /// -> `waiting_seat_index`. Archives absent -> skip cleanly (CI has
    /// no game data).
    #[test]
    fn tier3_live_waiting_extend3_whispers_the_third_seat_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_extend3_whispers_the_third_seat_from_boot: missing install-root interface archive");
            return;
        }
        assert_seat_whispers("IDC_BUTTON_SWAIT_EXTEND3", 2, "seat two");
    }

    /// #916 `EXTEND4` (`0x16015025`): the same seat range in
    /// `FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`,
    /// `ev_2cabcbfa…`) and the wrapped subtraction in `FUN_004b8b90`
    /// (VA `0x4b8b90`, file `0xb8b90`, same batch) name seat 3.
    /// Neither arm writes a socket.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::click_waiting_button` -> `ScreenGame::waiting_seat_at`
    /// -> `waiting_seat_index`. Archives absent -> skip cleanly (CI has
    /// no game data).
    #[test]
    fn tier3_live_waiting_extend4_whispers_the_fourth_seat_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_extend4_whispers_the_fourth_seat_from_boot: missing install-root interface archive");
            return;
        }
        assert_seat_whispers("IDC_BUTTON_SWAIT_EXTEND4", 3, "seat three");
    }

    /// #916 `EXTEND5` (`0x16015026`): `FUN_004b7c60` (VA `0x4b7c60`,
    /// file `0xb7c60`, `ev_2cabcbfa…`) copies at most `0x14` bytes of
    /// the row name, and `FUN_004b8b90` (VA `0x4b8b90`, file
    /// `0xb8b90`, same batch) maps this code to seat 4 by subtracting
    /// `0x16015022`. An occupied foreign row feeds the whisper compose
    /// path without a wire send.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::click_waiting_button` -> `ScreenGame::waiting_seat_at`
    /// -> `waiting_seat_index`. Archives absent -> skip cleanly (CI has
    /// no game data).
    #[test]
    fn tier3_live_waiting_extend5_whispers_the_fifth_seat_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_extend5_whispers_the_fifth_seat_from_boot: missing install-root interface archive");
            return;
        }
        assert_seat_whispers("IDC_BUTTON_SWAIT_EXTEND5", 4, "seat four");
    }

    /// #916 `EXTEND7` (`0x16015028`): inside the `0x16015022..0x1601502a`
    /// range of `FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`,
    /// `ev_2cabcbfa…`) the code maps to seat 6 in `FUN_004b8b90`
    /// (VA `0x4b8b90`, file `0xb8b90`, same batch). The seat record at
    /// stride `0x2190` supplies the whisper name; the press sends no
    /// wire frame.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::click_waiting_button` -> `ScreenGame::waiting_seat_at`
    /// -> `waiting_seat_index`. Archives absent -> skip cleanly (CI has
    /// no game data).
    #[test]
    fn tier3_live_waiting_extend7_whispers_the_seventh_seat_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_extend7_whispers_the_seventh_seat_from_boot: missing install-root interface archive");
            return;
        }
        assert_seat_whispers("IDC_BUTTON_SWAIT_EXTEND7", 6, "seat six");
    }

    /// #916 `EXTEND8` (`0x16015029`): inside the `0x16015022..0x1601502a`
    /// range of `FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`,
    /// `ev_2cabcbfa…`), and the second seat arm `FUN_004b8b90`
    /// (VA `0x4b8b90`, file `0xb8b90`, same batch) subtracts
    /// `0x16015022`, so the eighth rect names seat 7.
    ///
    /// Seat 7 is not in the 3003 answer: that body states seven seats
    /// (`FUN_0055cad0` file `0x15cad0`, `ev_5336dbe5254d48f1`) because
    /// the local member's own seat rides the room's member byte. The
    /// exe still seats a peer there — the 3004 join arm writes its
    /// eight-entry member table at `seat * 0x2190` for any seat byte
    /// below 8 with no precondition (`FUN_0055d420` file `0x15d420`,
    /// `ev_04663b11f7a41a8b`). This leg delivers that join broadcast
    /// right after the join answer and reads the seat back through the
    /// press.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `spawn_live_leg_gateway_with_peer_join` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::click_waiting_button` -> `ScreenGame::waiting_seat_at`
    /// -> `waiting_seat_index`. Archives absent -> skip cleanly (CI has
    /// no game data).
    #[test]
    fn tier3_live_waiting_extend8_whispers_the_eighth_seat_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_extend8_whispers_the_eighth_seat_from_boot: missing install-root interface archive");
            return;
        }
        let gateway =
            spawn_live_leg_gateway_with_peer_join(joined_room(0, true), 7, eighth_member());
        let mut session = boot_waiting(&gateway);
        wait_for_join_notice(&mut session, "eighth");

        press(&mut session, "IDC_BUTTON_SWAIT_EXTEND8");
        assert_eq!(
            session.game_mut().last_waiting_seat_press(),
            Some((7, "eighth")),
            "EXTEND8 must name the peer in seat seven"
        );
        assert_eq!(
            session.game_mut().web_whisper_target(),
            Some("eighth"),
            "the eighth seat must stage the whisper recipient"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a seat press stages a whisper target without sending a wire frame"
        );
        finish(session, gateway.server);
    }

    /// The peer the 3004 join seats in the eighth seat. Only the fields
    /// the whisper arm reads are set; the record shape is the pinned
    /// `UserJoinedWaiting` body.
    fn eighth_member() -> o2jam_net::RoomMember {
        o2jam_net::RoomMember {
            nickname: "eighth".to_owned(),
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
        }
    }

    /// Paint until the 3004 join row reaches the board: the join notice
    /// is the shell's own record that the seated member arrived, so the
    /// press that follows cannot race the gateway thread.
    fn wait_for_join_notice(session: &mut OnlineSession, nickname: &str) {
        for _ in 0..40 {
            let joined = session
                .game_mut()
                .waiting_chat()
                .iter()
                .any(|row| row.text.contains(nickname));
            if joined {
                return;
            }
            paint(session);
        }
        panic!("the 3004 join of {nickname} never reached the waiting board");
    }

    /// #916 `MASTER_SKILLSEL` (`0x16202056`) / `SKILLSEL`
    /// (`0x16202057`): `FUN_004b2540` (VA `0x4b2540`, file `0xb2540`,
    /// evidence
    /// `ev_f18d9b2f517d0a3b4fcb03cce16b2d6964a7233f7ee93daf4f08d0e48d9ec826`)
    /// indexes its `+0x35c` selection word into the first owned vector
    /// (record stride `0xc`, id at `+4`) and checks the record's FIRST
    /// byte. When that byte is `8` — the super-manager ring's catalog
    /// kind, `Itemdata_Korea.dat` row byte `+10` — and the 4024 word at
    /// `0x778a5c` is nonzero, it posts the notice at VA `0x649a58` and
    /// arms nothing; the selection word at `+0x35c` is left alone. Ring
    /// rows come from the 2001 item list resolved through the staged
    /// catalog, so the leg stages a real shipped ring id (1531, kind 8,
    /// category 1) instead of a synthetic record, then repeats with a
    /// kind-1 ring (808) to show the test reads the byte and not the
    /// press.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::click_waiting_button` ->
    /// `ScreenGame::waiting_skill_selector_hit` ->
    /// `ScreenGame::press_waiting_skill_selector` ->
    /// `ScreenGame::stage_waiting_wire_caption`. Archives absent ->
    /// skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_waiting_master_skillsel_posts_the_super_manager_notice_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_master_skillsel_posts_the_super_manager_notice_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_waiting(&gateway);
        assert!(
            session.game_mut().is_room_master(),
            "the seat-zero creator owns the master skill selector"
        );
        assert_eq!(
            session.game_mut().stage_owned_ring_items(&[(1531, 10)]),
            1,
            "the shipped super-manager ring resolves through the staged catalog"
        );
        assert_eq!(
            session
                .game_mut()
                .skill_slots()
                .selected(0)
                .map(|item| (item.id, item.kind)),
            Some((1531, 8)),
            "catalog row byte +10 stages as the owned record's kind byte"
        );
        session.game_mut().set_waiting_skill_word(1);

        press(&mut session, "IDC_BUTTON_SWAIT_MASTER_SKILLSEL");
        assert_eq!(
            session.game_mut().waiting_notice(),
            Some("\u{c774}\u{bbf8} \u{c288}\u{d37c}\u{bc29}\u{c7a5}\u{c774} \u{c801}\u{c6a9}\u{b41c} \u{c0c1}\u{d0dc}\u{c5d0}\u{c11c}\u{b294} \u{c288}\u{d37c}\u{bc29}\u{c7a5} \u{c544}\u{c774}\u{d15c}\u{c744} \u{c0ac}\u{c6a9}\u{d560} \u{c218} \u{c5c6}\u{c2b5}\u{b2c8}\u{b2e4}.."),
            "the master selector must post the pinned 0x649a58 notice"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the notice branch writes no socket"
        );

        session.game_mut().clear_waiting_notice();
        assert_eq!(
            session.game_mut().stage_owned_ring_items(&[(808, 10)]),
            1,
            "a kind-1 ring resolves through the same catalog join"
        );
        press(&mut session, "IDC_BUTTON_SWAIT_MASTER_SKILLSEL");
        assert_eq!(
            session.game_mut().waiting_notice(),
            None,
            "a ring whose kind is not 8 must not post the super-manager notice"
        );
        finish(session, gateway.server);
    }

    /// #916 `MUSELECT` (`0x16200003`): `FUN_004ac280` (VA `0x4ac280`,
    /// file `0xac280`, `ev_603e29…`) refuses when the local role word
    /// at `0x77cd32` is `1`; otherwise the master posts the type-7
    /// song dialog through the UI router and event `0xfd3`. The
    /// seated-in-room dispatch in `FUN_004b2540` (VA `0x4b2540`,
    /// file `0xb2540`, case at file `0xb2622`) checks master byte
    /// `0x77cd30` for the same dialog. Both arms route to UI code;
    /// neither writes a socket.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::click_waiting_button` ->
    /// `ScreenGame::load_select_music_scene`. Archives absent ->
    /// skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_waiting_muselect_opens_the_song_dialog_for_the_master_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_muselect_opens_the_song_dialog_for_the_master_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_waiting(&gateway);
        assert!(
            session.game_mut().is_room_master(),
            "the seat-zero creator owns MUSELECT"
        );
        let before = staged_pixels(&mut session, MUSELECT);

        press(&mut session, MUSELECT);
        assert!(
            session.game_mut().select_music_dialog_open(),
            "the master's staged MUSELECT rect mounts the song dialog"
        );
        assert!(
            staged_pixels(&mut session, MUSELECT) != before,
            "the mounted song dialog must repaint the staged Waiting rect"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a MUSELECT press mounts a local dialog without a wire frame"
        );
        finish(session, gateway.server);
    }

    /// #916 `MESSENGER` (`0x1620006a`): `FUN_004c0690` (VA
    /// `0x4c0690`, file `0xc0690`, `ev_603e29…`) stores its argument
    /// at control `+0x50c` and loops the two lamp controls
    /// `0x1650006b`/`0x1650006c`. With argument zero it calls the
    /// animation stopper; the dispatcher case at file `0xb81e0`
    /// supplies that zero. No socket is touched. This guard pulses
    /// the lamp from the named seam, paints the staged rect, then
    /// presses the staged button through the boot input path.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::click_waiting_button` -> `ChatState::clear_messenger_lamp`
    /// -> `paint_waiting_messenger_lamps`. Archives absent -> skip
    /// cleanly (CI has no game data).
    #[test]
    fn tier3_live_waiting_messenger_clears_the_lit_lamps_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_messenger_clears_the_lit_lamps_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_waiting(&gateway);
        session.game_mut().enable_fixed_clock(0);
        let resting = staged_pixels(&mut session, MESSENGER_LAMP);

        session.game_mut().pulse_messenger_lamp(0);
        let lit = staged_pixels(&mut session, MESSENGER_LAMP);
        assert_ne!(lit, resting, "the alert must ink the staged lamp rect");
        assert!(
            session.game_mut().messenger_lamp_lit_at(0),
            "the staged alert stands at the fixed clock"
        );

        press(&mut session, MESSENGER);
        assert!(
            !session.game_mut().messenger_lamp_lit_at(0),
            "the MESSENGER press must clear the alert"
        );
        assert_eq!(
            staged_pixels(&mut session, MESSENGER_LAMP),
            resting,
            "the cleared lamp must return to its rest frame"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a MESSENGER press resets local lamps without a wire frame"
        );
        finish(session, gateway.server);
    }

    /// Boot gateway that pushes the scripted Waiting chat rows on the
    /// same socket right after the join answer, so the list's rows
    /// arrive on the wire instead of through a shell seam.
    fn spawn_waiting_chat_gateway(
        room: o2jam_net::JoinedRoom,
        rows: Vec<WaitingUserMessage>,
    ) -> LiveLegGateway {
        let (reported, reports) = mpsc::channel();
        let (join_written_tx, join_answer_written) = mpsc::channel();
        let (port, server) = fake_gateway(move |mut stream| {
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
                    for row in &rows {
                        stream.write_all(&row.encode()).unwrap();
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

    /// Paint until the scripted chat rows reach the Waiting panel.
    fn paint_until_waiting_chat_rows(session: &mut OnlineSession, rows: usize) {
        for _ in 0..MAX_SCREEN_PAINTS {
            if session.game_mut().waiting_chat().len() == rows {
                return;
            }
            paint(session);
        }
        panic!("the wire chat rows never reached the Waiting panel");
    }

    /// Native pixels of one staged control inside a painted frame.
    fn staged_ink(session: &mut OnlineSession, frame: &[u32], id: &str) -> Vec<u32> {
        let rect = staged_rect(session, id);
        staged_rect_pixels_from(frame, rect)
    }

    /// #916 `IDC_BUTTON_SWAIT_SCROLLUP` (`0x16200038`) and
    /// `IDC_BUTTON_SWAIT_SCROLLDOWN` (`0x16200039`). Neither code has a
    /// dispatch arm: the four-byte search over `.text` finds no literal
    /// (`ev_5dbee59b…` for `0x38`, `ev_a76d018e…` for `0x39`), and the
    /// scrollbar class handles the press instead. `FUN_0050e8d0` (VA
    /// `0x50e8d0`, file `0x10e8d0`, `ev_bedf98f7…`) answers mouse message
    /// kind `1` by stepping the first arrow sub-rect (`+0x78`) one unit
    /// down through `FUN_0050ebf0(-1)` and the second (`+0x88`) one unit
    /// up through `FUN_0050ebf0(1)`; the step scales the line width at
    /// `+0xc8` (`FUN_0050ebf0` -> `FUN_0050ec20`, `ev_64ec2820…`,
    /// `ev_567e28ee…`) and `FUN_0050ee50` notifies the parent with kind
    /// `0xd`/word `0x13` for a positive move and kind `0xe`/word `0x14`
    /// for a negative one (`ev_e3843f57…`). The Waiting arms `FUN_004b9a10`
    /// (word `0x13`) and `FUN_004b9a60` (word `0x14`) require the parent
    /// code `0x1602102a` and the list lookup `0x1680002b`, then add the
    /// delta to the row store `FUN_0050fcc0` (`ev_ef0333c3…`).
    ///
    /// The step is not one row. `FUN_0050e4e0` copies the composite's
    /// children in ordinal order into `+0x78 + index * 0x10`, so `+0x78`
    /// is the staged top arrow (18x18 at the scrollbar's `(0,0)`) and
    /// `+0x88` the staged bottom arrow; the one that steps `-1` therefore
    /// notifies the **negative** word `0x14`. The class scales one line by
    /// the `+0xc8` double, `(track - thumb) / (range - page)`, and
    /// `FUN_0050ec20` adds only its whole pixel part; the parent then adds
    /// those thumb pixels straight onto its row offset. For this scene
    /// the page is `5` (the authored `"O2_SBS_VERT 5 35"`), the range is
    /// the live row count (`FUN_004ba6c0` seeds zero, `FUN_00510730` adds
    /// one per row), the track is `69` px and the thumb `18` px: twelve
    /// rows give `51 / 7 = 7.28` px per row, so one press moves **7** rows.
    /// The store's offset names the first visible row and the row store
    /// clamps it to `[rows - 0x66, rows - visible]`, so a twelve-row chat
    /// sits on the last page already: the down arrow holds, and the up
    /// arrow steps seven rows back.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` -> scripted
    /// `WaitingUserMessage` rows -> `OnlineSession::poll_waiting_chat` ->
    /// `ScreenGame::push_waiting_user_message` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::click_waiting_button` -> `ScreenGame::press_chat_scroll`
    /// -> `paint_waiting_chat_from_top`. Archives absent -> skip cleanly
    /// (CI has no game data).
    #[test]
    fn tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_chat_scroll_arrows_step_the_staged_list_from_boot: missing install-root interface archive");
            return;
        }
        let rows: Vec<WaitingUserMessage> = (0..CHAT_ROWS)
            .map(|index| WaitingUserMessage {
                sender: format!("peer{index}"),
                content: format!("line {index}").into_bytes(),
                member_id: 1,
            })
            .collect();
        let gateway = spawn_waiting_chat_gateway(joined_room(0, true), rows);
        let mut session = boot_waiting(&gateway);
        session.game_mut().enable_fixed_clock(0);
        paint_until_waiting_chat_rows(&mut session, CHAT_ROWS);
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Waiting),
            0,
            "the Waiting chat list starts at row zero"
        );
        let before = paint_frame(&mut session);
        let list_before = staged_ink(&mut session, &before, CHAT_LIST);

        // The store's offset names the first visible row, so a twelve-row
        // chat opens on the last page (`12 - 5 = 7`): the DOWN arrow has
        // nowhere to go, and UP steps `trunc(51 / 7) = 7` rows back to the
        // oldest row.
        let (down_x, down_y) =
            staged_code_centre(&mut session, Screen::Waiting, WAITING_CHAT_SCROLL_DOWN_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(down_x, down_y));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Waiting),
            0,
            "the staged DOWN arrow cannot pass the newest row"
        );
        let after_held = paint_frame(&mut session);
        assert_eq!(
            staged_ink(&mut session, &after_held, CHAT_LIST),
            list_before,
            "a held DOWN arrow repaints nothing"
        );

        let (up_x, up_y) =
            staged_code_centre(&mut session, Screen::Waiting, WAITING_CHAT_SCROLL_UP_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(up_x, up_y));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Waiting),
            7,
            "the staged UP arrow steps trunc(51 / (12 - 5)) rows back to the oldest row"
        );
        let after_up = paint_frame(&mut session);
        assert_ne!(
            staged_ink(&mut session, &after_up, CHAT_LIST),
            list_before,
            "the stepped viewport re-inks the staged chat list"
        );

        session.ingest_snapshot(&InputSnapshot::click_at(down_x, down_y));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Waiting),
            0,
            "DOWN returns to the newest rows"
        );
        let after_down = paint_frame(&mut session);
        assert_eq!(
            staged_ink(&mut session, &after_down, CHAT_LIST),
            list_before,
            "the follow window restores the newest rows"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the scrollbar is local: no opcode is queued"
        );
        finish(session, gateway.server);
    }

    /// `IDC_BUTTON_SWAIT_SCROLLBAR` (`0x1620003A`, the thumb face) and
    /// `IDC_BUTTON_SWAIT_SCROLLRANGE` (`0x1620003B`, the track face).
    ///
    /// The press pump (`FUN_0050e8d0`, VA `0x50e8d0`, file `0x10e8d0`,
    /// `ev_bedf98f7…`) tests the track pair `+0xa8` first and the thumb
    /// rect `+0x98` second; both set the capture word `+0xc4` and press
    /// the child face under the cursor, and neither steps. The motion
    /// tick (`FUN_0050e7c0`, VA `0x50e7c0`, file `0x10e7c0`) then reads
    /// the cursor, returns while it is outside the track's `+0xac`..`+0xb4`
    /// span, and passes `cursorY - +0xac` to the absolute setter
    /// (`FUN_0050ed00`, VA `0x50ed00`, file `0x10ed00`). The setter clamps
    /// the thumb to `[0, +0xbc - +0xc0]` and `FUN_0050ee50` reports the
    /// difference in thumb pixels; the parent arm adds it as rows. So a
    /// track press jumps the view by as many rows as the cursor is pixels
    /// below the track top, and the thumb snaps to the cursor: there is no
    /// grab offset, and the thumb face behaves like the track.
    ///
    /// Twelve rows, page `5`, track `69` px, thumb `18` px: the list opens
    /// on the last page, so a press one pixel above the track bottom asks
    /// for thumb `68`, clamps back to the limit `12 - 5 = 7`, and holds; a
    /// press on the track top puts the thumb on zero and the list on the
    /// oldest row.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` -> scripted
    /// `WaitingUserMessage` rows -> `OnlineSession::poll_waiting_chat` ->
    /// `ScreenGame::push_waiting_user_message` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::click_waiting_button` ->
    /// `ScreenGame::press_chat_track` ->
    /// `paint_waiting_chat_from_top`. Archives absent -> skip cleanly
    /// (CI has no game data).
    #[test]
    fn tier3_live_waiting_chat_scroll_track_press_maps_pixels_to_rows_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_chat_scroll_track_press_maps_pixels_to_rows_from_boot: missing install-root interface archive");
            return;
        }
        let rows: Vec<WaitingUserMessage> = (0..CHAT_ROWS)
            .map(|index| WaitingUserMessage {
                sender: format!("peer{index}"),
                content: format!("line {index}").into_bytes(),
                member_id: 1,
            })
            .collect();
        let gateway = spawn_waiting_chat_gateway(joined_room(0, true), rows);
        let mut session = boot_waiting(&gateway);
        session.game_mut().enable_fixed_clock(0);
        paint_until_waiting_chat_rows(&mut session, CHAT_ROWS);
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Waiting),
            0,
            "the Waiting chat list starts at row zero"
        );
        let list_before = {
            let frame = paint_frame(&mut session);
            staged_ink(&mut session, &frame, CHAT_LIST)
        };
        let track = staged_code_rect(&mut session, WAITING_CHAT_TRACK_CODE);
        assert_eq!(
            track.h, 69,
            "the staged track is the 69 px SCROLLRANGE face"
        );

        // Twelve rows open on the last page: the store's offset is 7 and
        // the thumb sits on its limit, 7. One pixel above the track bottom
        // therefore asks for pixel 68, which clamps back to 7: the list
        // holds.
        let x = track.x + i32::try_from(track.w).unwrap() / 2;
        let bottom = track.y + i32::try_from(track.h).unwrap() - 1;
        session.ingest_snapshot(&InputSnapshot::click_at(x, bottom));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Waiting),
            0,
            "the last page is where a twelve-row chat already sits"
        );
        let after_bottom = paint_frame(&mut session);
        assert_eq!(
            staged_ink(&mut session, &after_bottom, CHAT_LIST),
            list_before,
            "a press that holds the thumb repaints nothing"
        );

        // The track top: thumb pixel 0, the difference is -7, so the list
        // jumps to the oldest row the store still holds.
        session.ingest_snapshot(&InputSnapshot::click_at(x, track.y));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Waiting),
            7,
            "a press at the track top reaches the oldest row"
        );
        let after_top = paint_frame(&mut session);
        assert_ne!(
            staged_ink(&mut session, &after_top, CHAT_LIST),
            list_before,
            "the jumped viewport re-inks the staged chat list"
        );

        // Two pixels down the track are two rows, not a page: the pixel is
        // the row, which is why the class needs no row height here.
        session.ingest_snapshot(&InputSnapshot::click_at(x, track.y + 2));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Waiting),
            5,
            "two pixels down the track step two rows back"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the scrollbar is local: no opcode is queued"
        );
        finish(session, gateway.server);
    }

    /// The 3003 snapshot in a three-key normal room: the change-title
    /// sheet's CREATE arm copies key byte `0` and mode byte `0` back into
    /// its 3000 body, and the exe's two seven-key refusals (web level
    /// `0x77cd20`, channel scan `FUN_00437460`) gate the key byte `2`
    /// arm only.
    fn joined_room_three_key_normal() -> o2jam_net::JoinedRoom {
        let mut room = joined_room(0, true);
        room.key_mode = 0;
        room.game_mode = 0;
        room
    }

    /// #916 `IDC_BUTTON_SWAIT_CHANGE_TITLE` (`0x16200047`) into
    /// `IDC_BUTTON_DCROOM_CREATE` (`0x24200002`). The master's press
    /// posts the type-`4` record with second word `8` (`FUN_004b2540`,
    /// VA `0x4b2540`, file `0xb2540`, case at file `0xb26ac`), the
    /// pump's type-`4` case opens `CDCreateRoom` with that word as the
    /// sheet mode (`FUN_004351e0`, VA `0x4351e0`, file `0x351e0`,
    /// store at file `0x35241`), and the sheet's CREATE arm on mode `8`
    /// builds the `0xbb8` (3000) room-info body (`FUN_00436360`, VA
    /// `0x436360`, file `0x36360`). Live caller chain:
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting`
    /// -> `ScreenGame::press_waiting_ambient` ->
    /// `ScreenGame::open_change_title_sheet` -> `click_room_dialog` ->
    /// `ScreenGame::commit_create_sheet` -> `flush_change_room_info` ->
    /// `C2S 3000`. Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_waiting_change_title_commit_posts_one_3000_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_change_title_commit_posts_one_3000_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room_three_key_normal());
        let mut session = boot_waiting(&gateway);
        assert!(
            session.game_mut().is_room_master(),
            "seat zero owns the change-title row"
        );
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "no sheet is mounted before the press"
        );

        press(&mut session, "IDC_BUTTON_SWAIT_CHANGE_TITLE");
        assert_eq!(
            session.game_mut().room_dialog(),
            Some(RoomDialog::CreateRoom),
            "the change-title press mounts the create sheet"
        );
        assert_eq!(
            session.game_mut().create_sheet_mode(),
            CreateSheetMode::ChangeTitle,
            "the record's second word 8 is the sheet mode"
        );
        let form = session.game_mut().create_room_form();
        assert_eq!(form.title, "Lobby", "the form opens on the room-info title");
        assert!(form.title_selected, "the open selects the whole title");
        assert_eq!(
            form.seven_key,
            Some(false),
            "the room's key byte 0 lights 3KEY at open"
        );
        assert_eq!(
            form.live_battle,
            Some(false),
            "the room's mode byte 0 lights NORMAL at open"
        );
        let sheet_open = paint_frame(&mut session);
        assert!(
            observed(&gateway.reports).is_empty(),
            "the mount itself writes no socket"
        );

        let mut keymap = Keymap::new();
        for (code, text) in [
            (KeyCode::KeyR, "r"),
            (KeyCode::KeyO, "o"),
            (KeyCode::KeyC, "c"),
            (KeyCode::KeyK, "k"),
        ] {
            let _ = route_raw_key(&mut session, &mut keymap, code, Some(text));
        }
        assert_eq!(
            session.game_mut().create_room_form().title,
            "rock",
            "the first typed char replaces the selected pre-fill"
        );

        let (x, y) = staged_dialog_centre(Dialog::CreateRoom, CREATE_ROOM_CREATE_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "CREATE closes the sheet before the answer arrives"
        );
        paint(&mut session);

        let body = wait_for_opcode(&gateway.reports, Request::SetRoomParams.id());
        let sent = SetRoomParams::decode_body(&body).expect("the 3000 body decodes");
        assert_eq!(sent.title, "rock", "title from the sheet's title edit");
        assert_eq!(sent.key_mode, o2jam_net::KeyMode::ThreeKeys);
        assert_eq!(sent.game_mode, o2jam_net::GameMode::Normal);
        assert!(!sent.has_password, "an unlocked room carries no flag");
        assert_eq!(sent.password, "", "the 8 arm sends no 0x31 placeholder");
        assert_eq!((sent.min_level, sent.max_level), (0, 0));
        assert_eq!(
            sent.room_info, 757,
            "the tail is the whole room-info word: the room's song id"
        );
        assert_eq!(
            sent.encode_body().len(),
            body.len(),
            "one frame, exactly the pinned layout"
        );
        assert_eq!(
            observed(&gateway.reports)
                .iter()
                .filter(|(id, _)| *id == Request::CreateRoom.id())
                .count(),
            0,
            "the change arm never posts a 2004"
        );
        assert_eq!(
            observed(&gateway.reports)
                .iter()
                .filter(|(id, _)| *id == Request::SetRoomParams.id())
                .count(),
            0,
            "one CREATE press posts one 3000, never a second"
        );
        assert_eq!(
            session.game_mut().screen(),
            Screen::Waiting,
            "the player keeps the room they were in"
        );
        let closed_once = paint_frame(&mut session);
        // The arm copies its title back into the room-info word before
        // the close event (file `0x36520`), so the next open of the same
        // sheet pre-fills the title just committed.
        press(&mut session, "IDC_BUTTON_SWAIT_CHANGE_TITLE");
        assert_eq!(
            session.game_mut().create_room_form().title,
            "rock",
            "the committed title became the room-info title"
        );
        assert_eq!(
            session.game_mut().create_sheet_mode(),
            CreateSheetMode::ChangeTitle
        );
        let reopened = paint_frame(&mut session);
        assert!(
            reopened != closed_once,
            "the reopened sheet inks the board again"
        );
        assert!(
            observed(&gateway.reports)
                .iter()
                .all(|(id, _)| *id != Request::SetRoomParams.id()),
            "opening the sheet again posts nothing"
        );
        let (cancel_x, cancel_y) =
            staged_dialog_centre(Dialog::CreateRoom, CREATE_ROOM_CANCEL_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(cancel_x, cancel_y));
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "CANCEL closes the reopened sheet"
        );
        let closed = paint_frame(&mut session);
        assert!(
            closed != sheet_open,
            "the closed sheet stops inking the board underneath"
        );
        finish(session, gateway.server);
    }

    /// The 2001 identity record the exe's level word `0x77cd20` holds.
    /// This gateway boot fetches no character, so the leg stages the same
    /// record a channel login installs; the gate still runs on the live
    /// press chain.
    fn stage_player_level(session: &mut OnlineSession, level: i32) {
        session
            .game_mut()
            .set_myroom_character(o2jam_net::CharacterInfo {
                nickname: "Tester".to_owned(),
                level,
                ..o2jam_net::CharacterInfo::default()
            });
    }

    /// Press change-title, then CREATE, and return the sheet's own
    /// pre-arm state: the form's key face and the pixels before the
    /// press. Geometry comes from the staged `Dialog_CreateRoom.bnd`.
    fn open_change_title_sheet(session: &mut OnlineSession) -> Vec<u32> {
        press(session, "IDC_BUTTON_SWAIT_CHANGE_TITLE");
        assert_eq!(
            session.game_mut().room_dialog(),
            Some(RoomDialog::CreateRoom),
            "the master's change-title press mounts the create sheet"
        );
        assert_eq!(
            session.game_mut().create_sheet_mode(),
            CreateSheetMode::ChangeTitle,
            "the record's second word 8 is the sheet mode"
        );
        assert_eq!(
            session.game_mut().create_room_form().seven_key,
            Some(true),
            "the seven-key room lights the 7KEY face at open"
        );
        paint_frame(session)
    }

    /// Press the sheet's CREATE code through the staged rect.
    fn press_create(session: &mut OnlineSession) {
        let (x, y) = staged_dialog_centre(Dialog::CreateRoom, CREATE_ROOM_CREATE_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
    }

    /// Press one mode face of the mounted create sheet through its staged
    /// rect.
    fn press_create_mode_face(session: &mut OnlineSession, code: u32) {
        let (x, y) = staged_dialog_centre(Dialog::CreateRoom, code);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
    }

    /// #1222 the change-mode sheet refuses both mode faces. Each mode arm
    /// of the toggle dispatch (`FUN_00435aa0`, VA `0x435aa0`, file
    /// `0x35aa0`) reads the sheet word `+0x238` against `8` before it
    /// writes anything: on `8` it toggles the pressed face back off and
    /// paints the hint at file `0x244df4`, and both the family byte
    /// `+0x20e` and the key byte `+0x20d` keep their seeded values
    /// (NORMAL arm compare VA `0x435b40` / file `0x35b40`, hint push VA
    /// `0x435b72` / file `0x35b72`; LIVE arm compare VA `0x435d5d` / file
    /// `0x35d5d`, hint push VA `0x435d8f` / file `0x35d8f`). So a player
    /// in change mode cannot switch NORMAL/LIVE BATTLE, and the CREATE
    /// arm still sends the mode the sheet opened with.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::press_waiting_ambient` ->
    /// `ScreenGame::open_change_title_sheet` -> `ScreenGame::click_room_dialog`
    /// -> `ScreenGame::press_create_sheet_mode_face` ->
    /// `ScreenGame::create_sheet_hint` -> `ScreenGame::paint_room` ->
    /// `paint_information_message` -> `ScreenGame::commit_create_sheet` ->
    /// `flush_change_room_info` -> `C2S 3000`. Archives absent -> skip
    /// cleanly (CI has no game data).
    #[test]
    fn tier3_live_waiting_change_title_mode_face_press_paints_the_hint_and_keeps_the_seeded_mode_from_boot(
    ) {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_change_title_mode_face_press_paints_the_hint_and_keeps_the_seeded_mode_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room_three_key_normal());
        let mut session = boot_waiting(&gateway);
        assert!(
            session.game_mut().is_room_master(),
            "seat zero owns the change-title row"
        );
        press(&mut session, "IDC_BUTTON_SWAIT_CHANGE_TITLE");
        assert_eq!(
            session.game_mut().create_sheet_mode(),
            CreateSheetMode::ChangeTitle,
            "the change-title press mounts the sheet on word 8"
        );
        assert_eq!(
            session.game_mut().create_room_form().live_battle,
            Some(false),
            "the room's mode byte 0 lights NORMAL at open"
        );
        assert_eq!(
            session.game_mut().create_sheet_hint(),
            None,
            "the sheet opens with no caption"
        );
        let sheet_open = paint_frame(&mut session);

        press_create_mode_face(&mut session, CREATE_ROOM_LIVE_MODE_CODE);
        assert_eq!(
            session.game_mut().create_sheet_hint(),
            Some(CreateSheetHint::ChangeTitleModeFixed),
            "the refused LIVE press paints the caption at file 0x244df4"
        );
        assert_eq!(
            session.game_mut().room_dialog(),
            Some(RoomDialog::CreateRoom),
            "the refusal leaves the sheet mounted"
        );
        let form = session.game_mut().create_room_form();
        assert_eq!(
            form.live_battle,
            Some(false),
            "the mode byte keeps the seeded NORMAL, so the face never flips"
        );
        assert_eq!(
            form.seven_key,
            Some(false),
            "the refusal writes no key byte either: 3KEY stays lit"
        );
        let hint_painted = paint_frame(&mut session);
        assert!(
            hint_painted != sheet_open,
            "the caption inks over the sheet it refused on"
        );

        press_create_mode_face(&mut session, CREATE_ROOM_NORMAL_MODE_CODE);
        assert_eq!(
            session.game_mut().create_sheet_hint(),
            Some(CreateSheetHint::ChangeTitleModeFixed),
            "the NORMAL face refuses on the same sheet word"
        );
        assert_eq!(
            session.game_mut().create_room_form().seven_key,
            Some(false),
            "still no key byte write on the second refusal"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a refused face press posts no frame"
        );

        press_create(&mut session);
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "CREATE closes the change sheet"
        );
        assert_eq!(
            session.game_mut().create_sheet_hint(),
            None,
            "the caption leaves with the sheet it refused on"
        );
        paint(&mut session);
        let body = wait_for_opcode(&gateway.reports, Request::SetRoomParams.id());
        let sent = SetRoomParams::decode_body(&body).expect("the 3000 body decodes");
        assert_eq!(
            sent.game_mode,
            o2jam_net::GameMode::Normal,
            "the commit sends the seeded mode, not the refused press"
        );
        assert_eq!(sent.key_mode, o2jam_net::KeyMode::ThreeKeys);
        assert_eq!(sent.title, "Lobby", "the sheet's own seeded title");
        assert_eq!(
            observed(&gateway.reports)
                .iter()
                .filter(|(id, _)| *id == Request::SetRoomParams.id())
                .count(),
            0,
            "one CREATE press posts one 3000"
        );
        finish(session, gateway.server);
    }

    /// #916 seven-key pre-gate, first of the two. A seven-key room whose
    /// local player is below level four is refused before the body is
    /// built: the arm closes the sheet and then posts the caption at file
    /// `0x244cc0` (`FUN_00436360`, level word read at file `0x36629`,
    /// caption push at file `0x3665b`). No wire frame: the room-info
    /// words keep their old values, so the room never changes.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `dismiss_splash` ->
    /// `enter_room_by_clicks` -> `join_waiting_by_click` ->
    /// `OnlineSession::ingest_snapshot` -> `ScreenGame::click_waiting` ->
    /// `ScreenGame::press_waiting_ambient` ->
    /// `ScreenGame::open_change_title_sheet` -> `click_room_dialog` ->
    /// `ScreenGame::commit_create_sheet` -> `change_title_seven_key_refusal`
    /// -> `myroom_notice`. Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_waiting_change_title_refuses_seven_keys_below_the_level_floor_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_change_title_refuses_seven_keys_below_the_level_floor_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room_with_peer_level(0, true, 6));
        let mut session = boot_waiting(&gateway);
        stage_player_level(&mut session, 3);
        assert!(
            session.game_mut().is_room_master(),
            "seat zero owns the row"
        );
        let sheet_open = open_change_title_sheet(&mut session);

        press_create(&mut session);
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "the refusal closes the sheet before it posts the caption"
        );
        assert_eq!(
            session.game_mut().myroom_notice(),
            Some(&MyRoomNotice::SevenKeyNeedsLevelFour),
            "the level floor posts the caption at file 0x244cc0"
        );
        let refused = paint_frame(&mut session);
        assert!(
            refused != sheet_open,
            "the one-OK sheet inks over the board the closed sheet left"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a refused commit posts no frame at all"
        );
        assert_eq!(session.screen(), Screen::Waiting, "the board stays Waiting");

        let (ok_x, ok_y) = information_ok_centre();
        session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
        paint(&mut session);
        assert_eq!(
            session.game_mut().myroom_notice(),
            None,
            "OK dismisses the refusal sheet"
        );
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "no sheet is left behind after the refusal"
        );
        // The arm never copies the form back into the room-info words
        // (a refused commit skips files `0x36431`-`0x36564`), so the next
        // open still pre-fills the room's own title and key face.
        press(&mut session, "IDC_BUTTON_SWAIT_CHANGE_TITLE");
        assert_eq!(
            session.game_mut().create_room_form().title,
            "Lobby",
            "the refused commit left the room-info title untouched"
        );
        assert_eq!(
            session.game_mut().create_room_form().seven_key,
            Some(true),
            "and the room is still a seven-key room"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "reopening the sheet posts nothing"
        );
        finish(session, gateway.server);
    }

    /// #916 seven-key pre-gate, second of the two. The level word passes,
    /// so the arm runs the member scan `FUN_00437460`: a peer whose level
    /// dword is below four refuses the commit with the caption at file
    /// `0x244e28` (push at file `0x366c1`), again after the close event
    /// and with no wire frame. The scan reads the room's own member table,
    /// not the channel list: the caption names a user below level four.
    ///
    /// Live caller chain: same press chain as the sibling leg, reaching
    /// `change_title_gate::seven_key_refusal` over the seats the 3003
    /// answer staged.
    #[test]
    fn tier3_live_waiting_change_title_refuses_a_low_room_member_level_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_change_title_refuses_a_low_room_member_level_from_boot: missing install-root interface archive");
            return;
        }
        // The 3003 snapshot's peer sits at level one, as `joined_room`
        // stages it; the local player clears the first gate.
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_waiting(&gateway);
        stage_player_level(&mut session, 10);
        let sheet_open = open_change_title_sheet(&mut session);

        press_create(&mut session);
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "the member refusal closes the sheet first"
        );
        assert_eq!(
            session.game_mut().myroom_notice(),
            Some(&MyRoomNotice::SevenKeyRoomMemberTooLow),
            "the member scan posts the caption at file 0x244e28"
        );
        let refused = paint_frame(&mut session);
        assert!(
            refused != sheet_open,
            "the one-OK sheet inks over the board"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a refused commit posts no frame at all"
        );
        assert_eq!(session.screen(), Screen::Waiting, "the board stays Waiting");
        finish(session, gateway.server);
    }

    /// #916 seven-key pass-through: both pre-gates clear, so the arm runs
    /// the shared validator and builds the 3000 room-info body exactly as
    /// a three-key sheet does. Level four is the floor (the compare at
    /// file `0x374ba` is a `JGE`), so the local player at four and the
    /// peer at four pass.
    ///
    /// Live caller chain: same press chain, reaching
    /// `ScreenGame::commit_create_sheet` -> `flush_change_room_info` ->
    /// `C2S 3000`.
    #[test]
    fn tier3_live_waiting_change_title_seven_key_commit_posts_one_3000_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_change_title_seven_key_commit_posts_one_3000_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room_with_peer_level(0, true, 4));
        let mut session = boot_waiting(&gateway);
        stage_player_level(&mut session, 4);
        let sheet_open = open_change_title_sheet(&mut session);

        press_create(&mut session);
        assert_eq!(
            session.game_mut().room_dialog(),
            None,
            "CREATE closes the sheet"
        );
        assert_eq!(
            session.game_mut().myroom_notice(),
            None,
            "a gate that passes posts no notice"
        );
        let closed = paint_frame(&mut session);
        assert!(closed != sheet_open, "the closed sheet stops inking");

        let body = wait_for_opcode(&gateway.reports, Request::SetRoomParams.id());
        let sent = SetRoomParams::decode_body(&body).expect("the 3000 body decodes");
        assert_eq!(sent.title, "Lobby", "title from the sheet's title edit");
        assert_eq!(
            sent.key_mode,
            o2jam_net::KeyMode::SevenKeys,
            "the seven-key byte rides the body"
        );
        assert_eq!(sent.game_mode, o2jam_net::GameMode::Normal);
        assert!(!sent.has_password, "an unlocked room carries no flag");
        assert_eq!(sent.password, "", "the 8 arm sends no 0x31 placeholder");
        assert_eq!((sent.min_level, sent.max_level), (0, 0));
        assert_eq!(sent.room_info, 757, "the tail is the room-info word");
        assert_eq!(
            observed(&gateway.reports)
                .iter()
                .filter(|(id, _)| *id == Request::SetRoomParams.id())
                .count(),
            0,
            "one CREATE press posts one 3000, never a second"
        );
        assert_eq!(
            observed(&gateway.reports)
                .iter()
                .filter(|(id, _)| *id == Request::CreateRoom.id())
                .count(),
            0,
            "the change arm never posts a 2004"
        );
        assert_eq!(session.screen(), Screen::Waiting, "the board stays Waiting");
        finish(session, gateway.server);
    }
}
