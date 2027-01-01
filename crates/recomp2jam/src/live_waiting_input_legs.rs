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

    /// CONFIRMED: `FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`) speed
    /// LEFT `0x16200064` decrements speed global `0x779808` only when it
    /// is nonzero, mirrors `0x7789e9`, and recomputes the LEVEL frame
    /// word `0x768570` (`difficulty*12 + 1 + speed`, or `speed + 0x25`
    /// when `0x7789d8 & 0xf0000000 != 0`); no socket write. Evidence
    /// `ev_a2254d3e1ec5342fd06843a3f67274d8636b0c15652215ada0ab6d41397671c7`
    /// and `ev_4f169d0e833be119aea7a9a2d945423fb3dea32cc5981ac9190df7a271deba88`.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::step_waiting_speed` -> `paint_waiting_speed_art`.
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

    /// CONFIRMED: `FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`) speed
    /// RIGHT `0x16200065` increments `0x779808` only when it differs
    /// from `0xb` (ceiling 11), mirrors `0x7789e9` and LEVEL word
    /// `0x768570`, and sends no wire frame. Evidence
    /// `ev_a2254d3e1ec5342fd06843a3f67274d8636b0c15652215ada0ab6d41397671c7`
    /// and `ev_4f169d0e833be119aea7a9a2d945423fb3dea32cc5981ac9190df7a271deba88`.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::step_waiting_speed` -> `paint_waiting_speed_art`.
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

    /// CONFIRMED: `FUN_004bb760` (VA `0x4bb760`, file `0xbb760`) owns
    /// `0x16200050`/`51` over vector `0x779610..0x779614` (stride `0xc`)
    /// with selection word `this+0x35c`: LEFT wraps a negative index to
    /// `count - 1`, RIGHT wraps `>= count` to `0`, and ring `0x16500058`
    /// plus count caption `0x1640005e` update without a wire send.
    /// Fallback `FUN_004b81e0` gates this pair on `this[+0x368]` clear
    /// and `0x778a5c == 0`. Evidence
    /// `ev_4f169d0e833be119aea7a9a2d945423fb3dea32cc5981ac9190df7a271deba88`
    /// and `ev_6247a46e3cc128767a7e293377cfceae42a8e21b9519f891f1a2392e9febab21`.
    /// Owned rows are staged explicitly through `set_skill_slot_items`
    /// (2001 owned-list fill is not driven by this leg).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::skill_step_at` -> `paint_waiting_skillcounts`.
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

    /// CONFIRMED: `FUN_004bbb30` (VA `0x4bbb30`, file `0xbbb30`) owns
    /// `0x16200052`/`53` over vector `0x779620` (stride `0xc`) and
    /// selection word `+0x360`; LEFT wraps to `count - 1`, RIGHT wraps
    /// to `0`, ring `0x16500059` and count `0x1640005f` repaint, and no
    /// wire frame is sent. Fallback `FUN_004b81e0` gates `52..55` on
    /// the selection/ready word clear (without the `0x778a5c` gate).
    /// Evidence `ev_6247a46e3cc128767a7e293377cfceae42a8e21b9519f891f1a2392e9febab21`.
    /// Owned rows are staged explicitly via `set_skill_slot_items`.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::skill_step_at` -> `paint_waiting_skillcounts`.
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

    /// CONFIRMED: `FUN_004bbf20` (VA `0x4bbf20`, file `0xbbf20`) owns
    /// `0x16200054`/`55` over vector `0x779630` (stride `0xc`) and
    /// selection word `+0x364`; LEFT wraps to `count - 1`, RIGHT wraps
    /// to `0`, ring `0x1650005a` and count `0x16400060` repaint, and no
    /// wire frame is sent. Fallback `FUN_004b81e0` gates `52..55` on
    /// the selection/ready word clear. Evidence
    /// `ev_6247a46e3cc128767a7e293377cfceae42a8e21b9519f891f1a2392e9febab21`.
    /// Owned rows are staged explicitly via `set_skill_slot_items`.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::skill_step_at` -> `paint_waiting_skillcounts`.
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

    /// OPEN DEVIATION: `EXTEND2` (`0x16015023`) maps to seat 1 in
    /// `FUN_004b7c60` (VA `0x4b7c60`, file `0xb7c60`, range
    /// `0x16015022..0x16015029`) and `FUN_004b8b90` (VA `0x4b8b90`,
    /// file `0xb8b90`, `code - 0x16015022`), and the first arm copies
    /// at most `0x14` name bytes, rejects empty or local-name strings
    /// (`0x77cd05`), and calls `FUN_00457bc0` with no socket write. What
    /// is not statically closed is the shell assertion target: the leg
    /// reads shell mirrors `last_waiting_seat_press` and
    /// `web_whisper_target` (`room_whisper_target`), whereas `0x4b7c60`
    /// hands the name to `FUN_00457bc0` over the list at `this+0x11058`
    /// and index `+0x11064` whose whisper UI consumer is untraced.
    /// Evidence `ev_a2254d3e1ec5342fd06843a3f67274d8636b0c15652215ada0ab6d41397671c7`
    /// and `ev_4f169d0e833be119aea7a9a2d945423fb3dea32cc5981ac9190df7a271deba88`.
    /// next evidence step: trace readers of NormalWaiting `+0x11058` and
    /// `+0x11064` after `FUN_00457bc0` and capture one EXTEND2 press on
    /// the exe to pin which whisper compose control/window opens, then
    /// assert that surface instead of the mirror field (#916).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::waiting_seat_at`.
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

    /// OPEN DEVIATION: `EXTEND6` (`0x16015027`) maps to seat 5 in
    /// `FUN_004b7c60` and `FUN_004b8b90` (`0x16015027 - 0x16015022`),
    /// and the `0x4b7c60` whisper arm rejects only empty/own names
    /// before calling `FUN_00457bc0` without a socket send. The leg
    /// pins shell mirror fields (`last_waiting_seat_press`,
    /// `web_whisper_target`) instead of the untraced consumer of the
    /// `this+0x11058` name list and `+0x11064` index. Evidence
    /// `ev_a2254d3e1ec5342fd06843a3f67274d8636b0c15652215ada0ab6d41397671c7`
    /// and `ev_4f169d0e833be119aea7a9a2d945423fb3dea32cc5981ac9190df7a271deba88`.
    /// next evidence step: trace readers of NormalWaiting `+0x11058` and
    /// `+0x11064` after `FUN_00457bc0` and capture a live EXTEND6 press
    /// to identify the opened whisper surface (#916).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::waiting_seat_at`.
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

    /// OPEN DEVIATION: `EXTEND3` (`0x16015024`) maps to seat 2 in
    /// `FUN_004b7c60` and `FUN_004b8b90`, and the `0x4b7c60` whisper arm
    /// copies `< 0x15` name bytes, rejects empty/own names, and calls
    /// `FUN_00457bc0` with no socket write. The leg asserts shell mirror
    /// fields (`last_waiting_seat_press`, `web_whisper_target`) rather
    /// than the untraced consumer of `this+0x11058` / `+0x11064`.
    /// Evidence `ev_a2254d3e1ec5342fd06843a3f67274d8636b0c15652215ada0ab6d41397671c7`
    /// and `ev_4f169d0e833be119aea7a9a2d945423fb3dea32cc5981ac9190df7a271deba88`.
    /// next evidence step: trace readers of NormalWaiting `+0x11058` and
    /// `+0x11064` after `FUN_00457bc0` and capture a live EXTEND3 press
    /// to identify the opened whisper surface (#916).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::waiting_seat_at`.
    #[test]
    fn tier3_live_waiting_extend3_whispers_the_third_seat_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_extend3_whispers_the_third_seat_from_boot: missing install-root interface archive");
            return;
        }
        assert_seat_whispers("IDC_BUTTON_SWAIT_EXTEND3", 2, "seat two");
    }

    /// OPEN DEVIATION: `EXTEND4` (`0x16015025`) maps to seat 3 in
    /// `FUN_004b7c60` and `FUN_004b8b90`, and the `0x4b7c60` whisper arm
    /// rejects empty/own names and calls `FUN_00457bc0` with no socket
    /// write. The leg asserts shell mirror fields rather than the
    /// untraced consumer of `this+0x11058` / `+0x11064`. Evidence
    /// `ev_a2254d3e1ec5342fd06843a3f67274d8636b0c15652215ada0ab6d41397671c7`
    /// and `ev_4f169d0e833be119aea7a9a2d945423fb3dea32cc5981ac9190df7a271deba88`.
    /// next evidence step: trace readers of NormalWaiting `+0x11058` and
    /// `+0x11064` after `FUN_00457bc0` and capture a live EXTEND4 press
    /// to identify the opened whisper surface (#916).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::waiting_seat_at`.
    #[test]
    fn tier3_live_waiting_extend4_whispers_the_fourth_seat_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_extend4_whispers_the_fourth_seat_from_boot: missing install-root interface archive");
            return;
        }
        assert_seat_whispers("IDC_BUTTON_SWAIT_EXTEND4", 3, "seat three");
    }

    /// OPEN DEVIATION: `EXTEND5` (`0x16015026`) maps to seat 4 in
    /// `FUN_004b7c60` and `FUN_004b8b90`; `0x4b7c60` copies at most
    /// `0x14` name bytes, rejects empty/own names, and calls
    /// `FUN_00457bc0` without a socket send. The leg asserts shell
    /// mirror fields rather than the untraced consumer of `this+0x11058`
    /// and `+0x11064`. Evidence
    /// `ev_a2254d3e1ec5342fd06843a3f67274d8636b0c15652215ada0ab6d41397671c7`
    /// and `ev_4f169d0e833be119aea7a9a2d945423fb3dea32cc5981ac9190df7a271deba88`.
    /// next evidence step: trace readers of NormalWaiting `+0x11058` and
    /// `+0x11064` after `FUN_00457bc0` and capture a live EXTEND5 press
    /// to identify the opened whisper surface (#916).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::waiting_seat_at`.
    #[test]
    fn tier3_live_waiting_extend5_whispers_the_fifth_seat_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_extend5_whispers_the_fifth_seat_from_boot: missing install-root interface archive");
            return;
        }
        assert_seat_whispers("IDC_BUTTON_SWAIT_EXTEND5", 4, "seat four");
    }

    /// OPEN DEVIATION: `EXTEND7` (`0x16015028`) maps to seat 6 in
    /// `FUN_004b7c60` and `FUN_004b8b90`, and the `0x4b7c60` whisper arm
    /// feeds `FUN_00457bc0` with no socket write. The leg asserts shell
    /// mirror fields rather than the untraced consumer of `this+0x11058`
    /// and `+0x11064`. Evidence
    /// `ev_a2254d3e1ec5342fd06843a3f67274d8636b0c15652215ada0ab6d41397671c7`
    /// and `ev_4f169d0e833be119aea7a9a2d945423fb3dea32cc5981ac9190df7a271deba88`.
    /// next evidence step: trace readers of NormalWaiting `+0x11058` and
    /// `+0x11064` after `FUN_00457bc0` and capture a live EXTEND7 press
    /// to identify the opened whisper surface (#916).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::waiting_seat_at`.
    #[test]
    fn tier3_live_waiting_extend7_whispers_the_seventh_seat_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_extend7_whispers_the_seventh_seat_from_boot: missing install-root interface archive");
            return;
        }
        assert_seat_whispers("IDC_BUTTON_SWAIT_EXTEND7", 6, "seat six");
    }

    /// OPEN DEVIATION: `EXTEND8` (`0x16015029`) maps to seat 7 in
    /// `FUN_004b7c60` and `FUN_004b8b90` (`code - 0x16015022`). The 3003
    /// loop in `FUN_0055cad0` (VA `0x55cad0`, file `0x15cad0`) states
    /// seven entries (`local_204c < 7`), while `FUN_0055d420` (3004)
    /// accepts any seat byte `< 8` at stride `0x2190`, so seat 7 arrives
    /// by the real 3004 broadcast this leg pushes. Still unclosed is
    /// the whisper destination: the leg reads shell mirror fields
    /// (`last_waiting_seat_press`, `web_whisper_target`) rather than
    /// the consumer of `this+0x11058` / `+0x11064` after `FUN_00457bc0`.
    /// Evidence `ev_a2254d3e1ec5342fd06843a3f67274d8636b0c15652215ada0ab6d41397671c7`,
    /// `ev_4f169d0e833be119aea7a9a2d945423fb3dea32cc5981ac9190df7a271deba88`,
    /// `ev_aba7907466c7e7bfb6b277ef309f0f7f5ed4b34c379369feb5cef14a20d72edd`,
    /// and `ev_f9bcbf8a601ef09b20bfa888c8380a5e19103c14ae430faca6738180c808edc3`.
    /// next evidence step: trace readers of NormalWaiting `+0x11058` and
    /// `+0x11064` after `FUN_00457bc0` and capture a live EXTEND8 press
    /// after a 3004 seat-7 join to identify the whisper surface (#916).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::waiting_seat_at`.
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

    /// CONFIRMED: `FUN_004b2540` (VA `0x4b2540`, file `0xb2540`) on
    /// `MASTER_SKILLSEL` (`0x16202056`) checks `FUN_00556680` gates, then
    /// indexes `+0x35c` (dword `this[0xd7]`) into owned vector
    /// `0x779610..0x779614` (stride `0xc`) and tests its FIRST byte `== 8`
    /// together with `0x778a5c != 0` and `this[+0x368] == 0`. Only that
    /// branch posts `0x649a58` (`FUN_0050c4b0`, CP949 text "이미 슈퍼방장이
    /// 적용된 상태에서는 슈퍼방장 아이템을 사용할 수 없습니다..") and leaves
    /// selection `+0x35c` untouched, with no socket write. Evidence
    /// `ev_dbc6cfeca614c82190b70840bc9ce070b3fc4889b9c42a191f579f3380c6abc5`
    /// and literal read `ev_cfcbc908e3d7418f011e3c757d15afc7a72255e3098a28ed2cc65692ad710c2c`.
    /// Ring rows come from staged catalog items 1531 (kind 8) and 808
    /// (kind 1).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::waiting_skill_selector_hit` -> `ScreenGame::press_waiting_skill_selector`.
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

    /// Gateway that writes the 3003 join answer and then holds scripted
    /// S2C frames in a channel until the test pushes them, so a press
    /// before `push` cannot race an inbound 2031 answer.
    struct ScriptOnDemandGateway {
        port: u16,
        join_answer_written: mpsc::Receiver<()>,
        script: mpsc::Sender<Vec<u8>>,
        script_written: mpsc::Receiver<()>,
        server: std::thread::JoinHandle<()>,
    }

    fn spawn_script_on_demand_gateway(room: o2jam_net::JoinedRoom) -> ScriptOnDemandGateway {
        let (join_tx, join_answer_written) = mpsc::channel();
        let (script, script_rx) = mpsc::channel::<Vec<u8>>();
        let (script_written_tx, script_written) = mpsc::channel();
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
                    join_tx.send(()).unwrap();
                    break;
                }
            }
            while let Ok(frame) = script_rx.recv() {
                stream.write_all(&frame).unwrap();
                script_written_tx.send(()).unwrap();
            }
        });
        ScriptOnDemandGateway {
            port,
            join_answer_written,
            script,
            script_written,
            server,
        }
    }

    /// WRONG TEST (fixed): the old test expected one MUSELECT click to
    /// mount the dialog immediately. In `FUN_004b2540` (VA `0x4b2540`,
    /// file `0xb2540`) master MUSELECT `0x16200003` branches on score-list
    /// latch `DAT_00779964`: at `0` it only posts `0x7ee` and `0xfd3`,
    /// and at nonzero it stages and posts type-7 open `(7, 0x16200003)`.
    /// The type-7 open is also what `FUN_004b6620` case `0x7ef` (2031
    /// answer) posts before setting `DAT_00779964 = 1`.
    /// `FUN_00476330` case 7 constructs the dialog (`FUN_0043cf60`) and
    /// case 1 constructs `CDInformation` (evidence below); the shell's
    /// 2031 answer drain opens the dialog and sets its latch, while its
    /// latch-zero click arm likewise leaves the overlay closed.
    /// Evidence `ev_dbc6cfeca614c82190b70840bc9ce070b3fc4889b9c42a191f579f3380c6abc5`,
    /// `ev_11e21380de43d68d1bfcce894ac2a44f56f9bd6230f2f8cd29fa0e7473144e86`,
    /// and `ev_0ad10e31635e9b4c5bcf2a591f95487a3a546d9be5b369d61318158e8daeeed9`.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_waiting_chat`
    /// -> `drain_waiting_chat` -> `apply_waiting_frame`
    /// -> `ScreenGame::apply_music_score_list_answer` -> `restage_music_select_dialog`.
    #[test]
    fn tier3_live_waiting_muselect_opens_the_song_dialog_for_the_master_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_muselect_opens_the_song_dialog_for_the_master_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_script_on_demand_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        assert!(
            session.game_mut().is_room_master(),
            "the seat-zero creator owns MUSELECT"
        );
        assert!(!session.game_mut().waiting_music_score_latch());

        press(&mut session, MUSELECT);
        assert!(
            !session.game_mut().select_music_dialog_open(),
            "latch-zero MUSELECT posts 0x7ee/0xfd3 only, not the type-7 open"
        );
        let before = paint_frame(&mut session);

        gateway
            .script
            .send(
                o2jam_net::MusicScoreListAnswer {
                    result: 0,
                    rows: Vec::new(),
                }
                .encode(),
            )
            .unwrap();
        gateway.script_written.recv().unwrap();
        for _ in 0..MAX_SCREEN_PAINTS {
            if session.game_mut().select_music_dialog_open() {
                break;
            }
            paint(&mut session);
        }
        assert!(
            session.game_mut().select_music_dialog_open(),
            "the 2031 / 0x7ef arm opens the song dialog"
        );
        assert!(
            session.game_mut().waiting_music_score_latch(),
            "the 0x7ef arm sets DAT_00779964"
        );
        assert_ne!(
            paint_frame(&mut session),
            before,
            "the mounted song dialog repaints the screen"
        );
        drop(session);
        drop(gateway.script);
        gateway.server.join().unwrap();
    }

    /// CONFIRMED: `FUN_004b81e0` (VA `0x4b81e0`, file `0xb81e0`) case
    /// `MESSENGER 0x1620006a` calls `FUN_004c0690(0)`; `FUN_004c0690`
    /// (VA `0x4c0690`, file `0xc0690`) stores its argument at `+0x50c`
    /// and loops lamp controls `0x1650006b`/`0x1650006c`, calling the
    /// animation stopper `FUN_0042f4f0` on non-null handles for argument
    /// zero, with no socket write. Evidence
    /// `ev_6247a46e3cc128767a7e293377cfceae42a8e21b9519f891f1a2392e9febab21`.
    /// The lit pre-condition is seeded through the named
    /// `pulse_messenger_lamp` seam (the alert's messenger-dialog source
    /// is outside this leg); the press reset is the staged MESSENGER rect.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `clear_messenger_lamp` -> `paint_waiting`.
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

    /// WRONG TEST (fixed): the old comment claimed one arrow press moves
    /// `trunc(51/7) = 7` rows. That came from Ghidra dropping `FDIV` in
    /// `FUN_0050ec20`: `FUN_0050ebf0(n)` passes `n * [+0xc8]` and
    /// `FUN_0050ec20` (`0x50ec20`, file `0x10ec20`) divides by `+0xc8`
    /// again (`FDIV` at file `0x10ec5c`) and truncates, so an arrow press
    /// adds `±1` to logical thumb word `+0xb8` and `FUN_0050ee50` notifies
    /// the parent with unit delta `±1`. `FUN_0050fcc0` adds that unit to
    /// first-visible-row offset `+0x6a48` clamped to `rows - page`.
    /// Evidence `ev_554dc3c0e00bf7b1ee705887d208672106336c78d9b350f27aa1b4e835eb9307`,
    /// `ev_8865350f7454dc6c64ad37e26ea9ed0ce4e7f512565d77a3782eb60aa44b0229`,
    /// and `ev_0ded4bced47daf13cb141393a1810c4796444030c69f8c64cda1884419860677`.
    /// `ScreenGame::chat_viewport_top` is the shell's hidden-below-newest
    /// unit, not `+0x6a48`: for 12 rows and page 5 the newest window has
    /// store offset `7` and `chat_viewport_top` `0`. DOWN holds at 0; one
    /// UP moves store offset `7 -> 6` (`chat_viewport_top` `0 -> 1`); DOWN
    /// returns store offset `7` (`chat_viewport_top` `0`). Production's
    /// `line_step` is already fixed to 1 logical unit.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::press_chat_scroll`.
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
            1,
            "one UP press steps one logical row back (store offset 7 to 6, hidden 0 to 1)"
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

    /// WRONG TEST (fixed): `FUN_0050ed00` (VA `0x50ed00`, file `0x10ed00`)
    /// absolute-sets logical thumb word `+0xb8` from the cursor's pixel
    /// offset below the track origin by dividing by the `+0xc8` double
    /// (`FDIV` at file `0x10ed1b`, also dropped by Ghidra pseudocode) and
    /// truncating, then clamps to `[0, +0xbc - +0xc0]`; `FUN_0050ee50`
    /// notifies `new_thumb - old_thumb`, which the parent adds to row
    /// store offset `+0x6a48` via `FUN_0050fcc0`. Assembly evidence
    /// `ev_74504586c6df61c0289b0ab1f3f66e58c2c9d2d6a545297667475fac8f4f6c46`,
    /// scrollbar batch `ev_8865350f7454dc6c64ad37e26ea9ed0ce4e7f512565d77a3782eb60aa44b0229`.
    /// For 12 rows, page 5, track 69 px, thumb 18 px, `+0xc8 = 51/7` px per
    /// unit and limit `7`. `chat_viewport_top` reports rows hidden below
    /// the newest line (`7 - store_offset`). Pixel 68 converts to
    /// `trunc(68/(51/7)) = 9 -> 7` (holds at hidden 0); pixel 0 sets target
    /// 0 (store offset 0, hidden 7); pixel 30 converts to `trunc(30/(51/7)) = 4`
    /// (store offset 4, hidden 3); pixel 4 converts to `trunc(4/(51/7)) = 0`
    /// (store offset 0, hidden 7). Production's `track_press_rows` already
    /// applies the FDIV rule.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::press_chat_track`.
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

        session.ingest_snapshot(&InputSnapshot::click_at(x, track.y));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Waiting),
            7,
            "pixel 0 maps to thumb unit 0 (store offset 0, seven rows hidden below newest)"
        );
        let after_top = paint_frame(&mut session);
        assert_ne!(
            staged_ink(&mut session, &after_top, CHAT_LIST),
            list_before,
            "the jumped viewport re-inks the staged chat list"
        );

        session.ingest_snapshot(&InputSnapshot::click_at(x, track.y + 30));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Waiting),
            3,
            "30 px converts to trunc(30/(51/7)) = 4 units (store offset 4, hidden 3)"
        );
        let after_thirty = paint_frame(&mut session);
        assert_ne!(
            staged_ink(&mut session, &after_thirty, CHAT_LIST),
            staged_ink(&mut session, &after_top, CHAT_LIST),
            "30 px target unit 4 shows different rows from unit 0"
        );

        session.ingest_snapshot(&InputSnapshot::click_at(x, track.y + 4));
        assert_eq!(
            session.game_mut().chat_viewport_top(Screen::Waiting),
            7,
            "4 px is under one unit (trunc(4/(51/7)) = 0), absolute-set back to unit 0"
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

    /// WRONG TEST (fixed): the old test expected a reopened sheet to
    /// pre-fill the committed title "rock". In `FUN_00436360` mode-8 arm
    /// (VA `0x436360`, file `0x36360`) the 3000 body uses the edit text
    /// (`FUN_00517fb0`), and the commit stores the previous key byte into
    /// `0x7789e5` and form mode/key bytes into `0x7789e6`/`0x7789e4` before
    /// posting dialog close `(100, 0, 0, 0)`. It never calls the mode-7
    /// string copy into room-title global `DAT_00778954` (VA `0x778954`);
    /// only the mode-7 arm copies form title into `0x778954`. Since
    /// `open_change_title_sheet` seeds from `room_info` title, the wire
    /// 3000 carries "rock" while the reopened form pre-fills "Lobby".
    /// Evidence `ev_8998c2d706d3d46081b19075a94df8bd878f64db07eef3f387e6e501c55e8d8b`
    /// (`0x436360`) and `ev_dbc6cfeca614c82190b70840bc9ce070b3fc4889b9c42a191f579f3380c6abc5`
    /// (`FUN_004b2540` change-title master post `(4, 8, 0, 0)`).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::press_waiting_ambient` -> `ScreenGame::open_change_title_sheet`
    /// -> `ScreenGame::click_room_dialog` -> `ScreenGame::commit_create_sheet`
    /// -> `OnlineSession::poll_attempts` -> `OnlineSession::flush_change_room_info`.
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
        press(&mut session, "IDC_BUTTON_SWAIT_CHANGE_TITLE");
        assert_eq!(
            session.game_mut().create_room_form().title,
            "Lobby",
            "mode 8 never writes form title to 0x778954, so reopen pre-fills the room title"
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

    /// CONFIRMED: `FUN_00435aa0` (VA `0x435aa0`, file `0x35aa0`) NORMAL
    /// (`0x2420b004`) and LIVE (`0x2420b005`) arms both branch on sheet
    /// word `+0x238 == 8` (LIVE after its relay-down `[0x768358+0x10410] == 1`
    /// check): on `8` they unlight/adjust only control `+0x60` via
    /// `FUN_004f72b0` and post hint `0x644df4` via `FUN_0050c4b0` without
    /// writing mode byte `+0x20e` or key byte `+0x20d`. `0x436360` mode 8
    /// then builds 3000 from the unchanged seeded bytes `0` and `0`.
    /// Evidence `ev_c518a1bd7d4f332bf26690349039db753d61f6292f0f865df0e4b4c8edf2b6a8`,
    /// `ev_8998c2d706d3d46081b19075a94df8bd878f64db07eef3f387e6e501c55e8d8b`,
    /// and hint bytes `ev_34d283ee54e31461bdda5a155d3e07884ef657c78d85cc6290a5b0cea6999dbd`.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::press_waiting_ambient` -> `ScreenGame::open_change_title_sheet`
    /// -> `ScreenGame::click_room_dialog` -> `ScreenGame::press_create_sheet_mode_face`
    /// -> `ScreenGame::commit_create_sheet` -> `OnlineSession::poll_attempts`
    /// -> `OnlineSession::flush_change_room_info`.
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

    /// CONFIRMED: `FUN_00436360` mode-8 arm (VA `0x436360`, file `0x36360`)
    /// checks key byte `+0x20d == 2` and local level `DAT_0077cd20 < 4`
    /// before the body build or member scan: it posts close `(100,0,0,0)`
    /// then `FUN_00478c90(1, 0, caption 0x644cc0, 0)` and jumps to the
    /// epilogue, so no 3000 is written and `0x778954`/`0x7789e4` stay
    /// unchanged on reopen. Evidence
    /// `ev_8998c2d706d3d46081b19075a94df8bd878f64db07eef3f387e6e501c55e8d8b`
    /// and caption bytes `ev_962878ac91760b957935885cd6db2aed336b84292b92791f300614573daefa3b`.
    /// Local level 3 is staged through the character record seam that
    /// feeds `0x77cd20` (`stage_player_level`).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::press_waiting_ambient` -> `ScreenGame::open_change_title_sheet`
    /// -> `ScreenGame::click_room_dialog` -> `ScreenGame::commit_create_sheet`
    /// -> `ScreenGame::change_title_seven_key_refusal`.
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

    /// CONFIRMED: `FUN_00437460` (VA `0x437460`, file `0x37460`) scans the
    /// eight seat slots `0..7`: occupied (`0x778a16[i] == 1`) non-local
    /// (`i != DAT_0077cd04`) members whose level dword `< 4` make it
    /// return `0`. `FUN_00436360` mode-8 arm runs it after the own-level
    /// gate and on `0` posts close `(100,0,0,0)` then caption `0x644e28`
    /// ("4레벨이 되지 못한 유저가 있어서 7Key로 변경할수 없습니다.") with
    /// no wire frame. Evidence
    /// `ev_8998c2d706d3d46081b19075a94df8bd878f64db07eef3f387e6e501c55e8d8b`
    /// and caption bytes `ev_119d1f6355462edf3877cb1213ab174c86fddbe5704100074b70dc1a79a20913`.
    /// Here the 3003 peer sits at level 1 (from `joined_room`) while the
    /// staged local level 10 clears the first gate.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::press_waiting_ambient` -> `ScreenGame::open_change_title_sheet`
    /// -> `ScreenGame::click_room_dialog` -> `ScreenGame::commit_create_sheet`
    /// -> `ScreenGame::change_title_seven_key_refusal`.
    #[test]
    fn tier3_live_waiting_change_title_refuses_a_low_room_member_level_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_waiting_change_title_refuses_a_low_room_member_level_from_boot: missing install-root interface archive");
            return;
        }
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

    /// CONFIRMED: in `FUN_00436360` mode-8 arm (VA `0x436360`, file
    /// `0x36360`) seven-key `+0x20d == 2` passes both pre-gates when own
    /// level `DAT_0077cd20 >= 4` and `FUN_00437460` finds no occupied
    /// non-local member with level `< 4` (level 4 passes `< 4` refusals).
    /// With `FUN_00436ac0` title validation nonzero it sends one 3000
    /// carrying key byte `+0x20d` (2), mode byte `+0x20e` (0), password
    /// bytes, and room-info word `DAT_007789d8` (757), then closes via
    /// `(100,0,0,0)` with no 2004 and no new notice. Evidence
    /// `ev_8998c2d706d3d46081b19075a94df8bd878f64db07eef3f387e6e501c55e8d8b`.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_waiting_button`
    /// -> `ScreenGame::press_waiting_ambient` -> `ScreenGame::open_change_title_sheet`
    /// -> `ScreenGame::click_room_dialog` -> `ScreenGame::commit_create_sheet`
    /// -> `OnlineSession::poll_attempts` -> `OnlineSession::flush_change_room_info`.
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
