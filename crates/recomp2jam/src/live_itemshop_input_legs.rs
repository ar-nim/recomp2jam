//! Tier 3 live-input legs for the Item Shop chrome gaps (#916).
//!
//! Every leg boots through `connect::connect_and_login_with_transport`,
//! walks Room -> Item Shop with pointer snapshots, presses a `.bnd`-
//! paired control and asserts the painted or wire outcome. Missing
//! `install-root` skips the leg cleanly (CI has no game data). The
//! static spec is `docs/parity/itemshop-live-input-statics.md`.

#[cfg(test)]
mod live_itemshop_input_tests {
    use crate::live_leg_support::*;

    use std::sync::mpsc::{Receiver, RecvTimeoutError};
    use std::time::Duration;

    use o2jam_net::shop::EnterShop;
    use o2jam_net::{EmptyMessage, Frame};
    use o2jam_render::{Rect, NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::screens::side::{
        ShopChromeNotice, SideScreen, SHOP_CART_LEFT_CODE, SHOP_CART_PAGE_CUR_ONES_CODE,
        SHOP_CART_PAGE_TOT_ONES_CODE, SHOP_CART_RIGHT_CODE, SHOP_CHARGE_MONEY_CODE,
        SHOP_CHILD_ORIGIN_Y, SHOP_ITEMBUY_FIRST_CODE, SHOP_ITEMVACATE_CODE,
    };
    use o2jam_shell::{GameLoop, InputSnapshot, Screen};

    use crate::{install_root, session::OnlineSession};

    /// Room top tab `IDC_BUTTON_SROOM_ITEMSHOP` (`0x13200008`).
    const ROOM_ITEMSHOP_CODE: u32 = 0x1320_0008;

    /// Wait for the 5006 entry with a deadline: a missed dispatch
    /// must fail the guard, never park the test binary on `recv`.
    fn wait_for_shop_entry(reports: &Receiver<Frame>) {
        loop {
            match reports.recv_timeout(Duration::from_secs(5)) {
                Ok(frame) if frame.id == EnterShop::COMMAND => {
                    assert!(frame.payload.is_empty(), "shop entry sends empty 5006");
                    return;
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => {
                    panic!("Room ITEMSHOP must queue empty 5006 within 5s")
                }
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("gateway closed before the shop entry frame")
                }
            }
        }
    }

    /// Boot through the same gateway and pointer path as `main.rs`,
    /// then mount the Item Shop side with its installed goods.
    fn boot_item_shop() -> (OnlineSession, LiveLegGateway) {
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        if let Some(source) = o2jam_shell::read_installed_avatar(&install_root()) {
            session
                .game_mut()
                .set_decoded_avatar_source(&source)
                .stage_exe_item_shop_catalog(source.table());
        }
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        let (x, y) = staged_code_centre(&mut session, Screen::Room, ROOM_ITEMSHOP_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        drop(paint_frame(&mut session));
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "the staged Room ITEMSHOP tab mounts the shop side"
        );
        wait_for_shop_entry(&gateway.reports);
        (session, gateway)
    }

    /// One staged control rect from the mounted side board or dialog.
    fn staged_rect(session: &mut OnlineSession, code: u32) -> Rect {
        session
            .game_mut()
            .staged_side_control_rect(code)
            .unwrap_or_else(|| panic!("the mounted side board has no control {code:#x}"))
    }

    /// Press a staged shop control. Priced row buttons answer at the
    /// exe's child origin; every other control answers at its rect.
    fn click_staged(session: &mut OnlineSession, code: u32, y_offset: i32) {
        let rect = staged_rect(session, code);
        let (x, y) = rect_centre(Rect {
            y: rect.y.saturating_add(y_offset),
            ..rect
        });
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
    }

    /// One native frame at an explicit paint clock, so a loaded
    /// scheduler cannot move the assert between two frames.
    fn frame_at(session: &mut OnlineSession, now_ms: u64) -> Vec<u32> {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let height = usize::try_from(NATIVE_HEIGHT).expect("native height fits usize");
        let mut buf = vec![0u32; width * height];
        session.game_mut().paint_at(
            &mut o2jam_render::Frame {
                buf: &mut buf,
                w: width,
                h: height,
            },
            now_ms,
        );
        buf
    }

    /// Count pixels a staged cell rewrote between two frames.
    fn changed_pixels(before: &[u32], after: &[u32], rect: Rect) -> usize {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let top = usize::try_from(rect.y).expect("rect top fits usize");
        let left = usize::try_from(rect.x).expect("rect left fits usize");
        let rows = usize::try_from(rect.h).expect("rect height fits usize");
        let columns = usize::try_from(rect.w).expect("rect width fits usize");
        (top..top + rows)
            .flat_map(|y| (left..left + columns).map(move |x| y * width + x))
            .filter(|index| before[*index] != after[*index])
            .count()
    }

    /// Count bright TEXT ink inside one staged digit cell.
    fn white_ink(frame: &[u32], rect: Rect) -> usize {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let top = usize::try_from(rect.y).expect("rect top fits usize");
        let left = usize::try_from(rect.x).expect("rect left fits usize");
        let rows = usize::try_from(rect.h).expect("rect height fits usize");
        let columns = usize::try_from(rect.w).expect("rect width fits usize");
        (top..top + rows)
            .flat_map(|y| (left..left + columns).map(move |x| y * width + x))
            .filter(|index| {
                let pixel = frame[*index];
                (pixel >> 16) & 0xff >= 180 && (pixel >> 8) & 0xff >= 180 && pixel & 0xff >= 180
            })
            .count()
    }

    /// `0x14200004` CHARGEMONEY. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::OpenCashCharge -> visit_side(Payment) ->
    ///   paint_side -> paint_cash_charge_frame.
    /// The staged web client must paint the b8 dark pixels and the
    /// press must add no shop frame. Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_charge_plate_paints_the_b8_web_chrome_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_charge_plate_paints_the_b8_web_chrome_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let charge_rect = staged_rect(&mut session, SHOP_CHARGE_MONEY_CODE);
        assert!(charge_rect.w > 0 && charge_rect.h > 0);
        while gateway.reports.try_recv().is_ok() {}

        let (x, y) = rect_centre(charge_rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Payment),
            "the staged charge rect leaves the shop for the Cash Charge view"
        );
        assert!(
            session.game_mut().cash_charge_art_staged(),
            "the live boot stages the b8 dialog figures before the press"
        );
        let after = frame_at(&mut session, 20_000);
        // Pinned b8 pack: the web client's centre is RGB (25,24,25)
        // and its left neighbour is chrome, not client. The client is
        // staged by the live boot; this guard only reads the paint.
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let client = after[300 * width + 400];
        let channels = [(client >> 16) as u8, (client >> 8) as u8, client as u8];
        for (painted, captured) in channels.into_iter().zip([25, 24, 25]) {
            assert!(
                painted.abs_diff(captured) <= 1,
                "the staged Cash Charge client must ink the b8 pixels: {channels:?}"
            );
        }
        assert_ne!(
            after[300 * width + 180],
            client,
            "the staged frame chrome borders the web client"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "the charge plate sends no shop frame"
        );
        finish(session, gateway.server);
    }

    /// `0x14200005` ITEMVACATE. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (Room ITEMSHOP) ->
    ///   ScreenGame::click_shop -> shop_action_at_on_board ->
    ///   ShopAction::VacateItem -> ShopState::apply_action ->
    ///   ShopChromeNotice::VacateItem(type 2).
    /// The unconfirmed ordinary item branch must post the notice with
    /// no wire frame. Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_vacate_posts_the_type_two_notice_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_vacate_posts_the_type_two_notice_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let rect = staged_rect(&mut session, SHOP_ITEMVACATE_CODE);
        assert!(rect.w > 0 && rect.h > 0);
        while gateway.reports.try_recv().is_ok() {}

        let (x, y) = rect_centre(rect);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        let notice = session.game_mut().shop_chrome_notice();
        assert!(
            matches!(notice, Some(ShopChromeNotice::VacateItem(_))),
            "the vacate rect posts the ordinary item notice: {notice:?}"
        );
        assert_eq!(
            notice.map(|entry| entry.notice_type()),
            Some(2),
            "the ordinary branch uses the exe's type-2 notice"
        );
        assert_eq!(
            session.game_mut().side(),
            Some(SideScreen::Shop),
            "vacate stays on the shop board"
        );
        drop(frame_at(&mut session, 20_000));
        assert!(
            observed(&gateway.reports).is_empty(),
            "the vacate notice sends no wire frame"
        );
        finish(session, gateway.server);
    }

    /// `0x14200072` / `0x14200073` MYCART_LEFT / MYCART_RIGHT.
    /// Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> assemble_online_session -> boot_live_leg_with_art ->
    ///   GameLoop::ingest_snapshot (ITEMBUY rows and both pager rects) ->
    ///   ScreenGame::click_shop -> ShopAction::CartPrev / CartNext ->
    ///   ShopState::apply_action -> ShopState::shop_cart_page ->
    ///   paint_side -> paint_shop_cart -> cart_pager_digits.
    /// Both arrows must step the staged page digit and send nothing.
    /// Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_itemshop_cart_arrows_step_the_staged_pager_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_itemshop_cart_arrows_step_the_staged_pager_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_item_shop();
        let cur_ones = staged_rect(&mut session, SHOP_CART_PAGE_CUR_ONES_CODE);
        let tot_ones = staged_rect(&mut session, SHOP_CART_PAGE_TOT_ONES_CODE);
        for slot in 0..6 {
            click_staged(
                &mut session,
                SHOP_ITEMBUY_FIRST_CODE + slot,
                SHOP_CHILD_ORIGIN_Y,
            );
        }
        assert_eq!(session.game_mut().shop_cart().len(), 6);
        assert_eq!(session.game_mut().shop_cart_pages(), 2);
        assert_eq!(session.game_mut().shop_cart_page(), 0);
        while gateway.reports.try_recv().is_ok() {}
        let first_page = frame_at(&mut session, 20_000);
        assert!(
            white_ink(&first_page, cur_ones) > 0,
            "the current-page digit must ink before any pager press"
        );

        click_staged(&mut session, SHOP_CART_RIGHT_CODE, 0);
        assert_eq!(
            session.game_mut().shop_cart_page(),
            1,
            "the staged RIGHT rect advances the cart page"
        );
        let second_page = frame_at(&mut session, 40_000);
        assert!(
            changed_pixels(&first_page, &second_page, cur_ones) > 0,
            "RIGHT must re-ink the staged current-page digit"
        );
        assert_eq!(
            white_ink(&second_page, tot_ones),
            white_ink(&first_page, tot_ones),
            "the total-page digit stays two across a page turn"
        );

        click_staged(&mut session, SHOP_CART_LEFT_CODE, 0);
        assert_eq!(
            session.game_mut().shop_cart_page(),
            0,
            "the staged LEFT rect steps the cart page back"
        );
        let back = frame_at(&mut session, 60_000);
        assert!(
            changed_pixels(&second_page, &back, cur_ones) > 0,
            "LEFT must re-ink the staged current-page digit"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "neither pager arrow sends a wire frame"
        );
        finish(session, gateway.server);
    }
}
