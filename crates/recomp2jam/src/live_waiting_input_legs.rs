//! Tier 3 live-input legs for Waiting speed and skill-ring controls (#916).
//!
//! Each leg boots through `connect::connect_and_login_with_transport`,
//! walks into Waiting with pointer snapshots, presses a staged `.bnd`
//! rect and reads the painted or mirrored outcome. Missing
//! `install-root` skips the leg cleanly (CI has no game data). Exe
//! reads are pinned in `docs/parity/waiting-interaction-statics.md`.

#[cfg(test)]
mod live_waiting_input_tests {
    use o2jam_shell::screens::paint::WaitingSkillItem;
    use o2jam_shell::{GameLoop, InputSnapshot, Screen};

    use crate::live_leg_support::*;
    use crate::session::OnlineSession;

    const SPEED_LEFT: &str = "IDC_BUTTON_SWAIT_SPEED_LEFT";
    const SPEED_RIGHT: &str = "IDC_BUTTON_SWAIT_SPEED_RIGHT";
    const SPEED_NUM: &str = "IDC_IMAGE_SWAIT_SPEED_NUM";
    const FIRST_SKILL: &str = "IDC_IMAGE_SWAIT_1SKILL";
    const SECOND_SKILL: &str = "IDC_IMAGE_SWAIT_2SKILL";
    const THIRD_SKILL: &str = "IDC_IMAGE_SWAIT_3SKILL";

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
            .map(|id| WaitingSkillItem { id, count: 7 })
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
            .map(|id| WaitingSkillItem { id, count: 0 })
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
}
