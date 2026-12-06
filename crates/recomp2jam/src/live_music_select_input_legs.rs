//! Tier 3 live-input legs for Music Select player controls (#916).
//!
//! Every leg boots through `connect::connect_and_login_with_transport`,
//! walks into Waiting with pointer snapshots, opens the staged song
//! dialog, presses a `.bnd`-paired control and observes the painted
//! or wire outcome. Missing `install-root` skips the leg cleanly
//! (CI has no game data). The exe pins are in
//! `docs/parity/music-select-live-input-statics.md`.

#[cfg(test)]
mod live_music_select_input_tests {
    use std::sync::mpsc::Receiver;

    use crate::live_leg_support::*;

    use o2jam_net::play::SetRoomMusic;
    use o2jam_net::{Request, WireMessage};
    use o2jam_render::{Rect, NATIVE_WIDTH};
    use o2jam_shell::screens::side::{select_music_rows, SelectLevelBand, SelectMusicMode};
    use o2jam_shell::{GameLoop, InputSnapshot, Screen};

    use crate::{install_root, session::OnlineSession};

    /// Installed song index, the same path the production walk reads.
    const SONG_INDEX_PATH: &str = "O2Jam/Image/OJNList.dat";
    /// `IDC_BUTTON_DSMUSIC_EXTEND1` (`0x27017004`), first visible row.
    const FIRST_ROW_CODE: u32 = 0x2701_7004;
    /// `IDC_BUTTON_DSMUSIC_STEP1_HIGHEST` (`0x27201020`), exe band 4.
    const HIGHEST_LEVEL_CODE: u32 = 0x2720_1020;
    /// `IDC_BUTTON_DSMUSIC_OK` (`0x27200002`).
    const OK_CODE: u32 = 0x2720_0002;
    /// `IDC_BUTTON_DSMUSIC_RANDOM1_ALL` (`0x2720004e`), the ALL latch.
    const RANDOM_ALL_CODE: u32 = 0x2720_004e;
    /// `IDC_BUTTON_DSMUSIC_RANDOM1_EASY` (`0x2720104f`), mask bit 0.
    const EASY_CODE: u32 = 0x2720_104f;

    /// Main.rs's install scan, then the installed index with its label
    /// buckets. No synthetic song enters a live leg: every row comes
    /// from the shipped index and every availability bit from Music/.
    fn stage_installed_catalog(session: &mut OnlineSession) {
        let installed = o2jam_shell::music_install::scan_installed_music()
            .expect("install-root Music folder lists chart files");
        session.set_installed_music(Some(installed));
        let bytes = std::fs::read(install_root().join(SONG_INDEX_PATH))
            .expect("installed OJNList.dat behind the archive guard");
        let entries = o2jam_file::parse_ojn_list(&bytes).expect("installed song index parses");
        let labels = o2jam_file::parse_ojn_list_labels(&bytes).unwrap_or_default();
        session.set_song_catalog_with_labels(&entries, &labels);
        let game = session.game_mut();
        let rows = select_music_rows(game.select_songs(), game.select_filter());
        assert!(!rows.is_empty(), "the installed index stages dialog rows");
    }

    /// Boot -> splash -> Room -> Waiting -> MUSELECT, all through the
    /// same pointer path as `main.rs::run_play`. The card's master
    /// owns MUSELECT; a guest click would be dropped by the exe arm.
    fn boot_into_music_select(port: u16, join_answer: &Receiver<()>) -> OnlineSession {
        let mut session = boot_live_leg_with_prestaged_art(port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, join_answer);
        assert!(
            session.game_mut().is_room_master(),
            "member 0 is the master who owns MUSELECT"
        );
        stage_installed_catalog(&mut session);
        click_staged(&mut session, Screen::Waiting, "IDC_BUTTON_SWAIT_MUSELECT");
        assert!(
            session.game_mut().select_music_dialog_open(),
            "the staged MUSELECT rect mounts the song dialog"
        );
        session
    }

    /// Absolute centre of one control in the mounted dialog. The
    /// point comes from the staged `.bnd` placement, never a literal.
    fn staged_centre(session: &mut OnlineSession, id: &str) -> (i32, i32) {
        let rect = session
            .game_mut()
            .select_music_placements()
            .and_then(|placements| placements.iter().find(|placed| placed.id == id))
            .unwrap_or_else(|| panic!("the staged dialog has no {id}"))
            .rect;
        rect_centre(rect)
    }

    /// Absolute centre of one dispatch code in the mounted dialog.
    /// Row codes are ordinal, so the code names the band, not its
    /// authoring label.
    fn staged_music_code_centre(session: &mut OnlineSession, code: u32) -> (i32, i32) {
        let rect = session
            .game_mut()
            .select_music_placements()
            .and_then(|placements| placements.iter().find(|placed| placed.code == code))
            .unwrap_or_else(|| panic!("the staged dialog has no control {code:#x}"))
            .rect;
        rect_centre(rect)
    }

    /// First installed, playable row in the live table. The catalog
    /// owns the song id and difficulty slot; the ordinal owns the code.
    fn first_playable_row(session: &mut OnlineSession) -> (usize, u32, usize) {
        let game = session.game_mut();
        let rows = select_music_rows(game.select_songs(), game.select_filter());
        let index = rows
            .iter()
            .position(|row| row.playable())
            .expect("the installed catalog has a playable row");
        let row = rows[index];
        (index, row.song.song_id, row.slot)
    }

    /// Paint atoms a staged control rewrote between two frames.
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

    /// #916 row pick: a real pointer press on a staged `EXTEND` band
    /// commits the installed catalog row and queues its 4000 body.
    ///
    /// Live caller chain (7.55 dispatch `FUN_0043e9b0`, file `0x3e9b0`,
    /// VA `0x43e9b0`: codes `0x27017004..0x2701700d` at file
    /// `0x3ea43` branch to VA `0x4408c5`, file `0x408c5`;
    /// `ev_42853cff726013de76a069551b091742983dfcc554bdd48392faf9db715e519f`,
    /// `ev_19dffa64bea019352e2853498b4daa2c0bd5df458c50c4d22e6dbf204f76b20e`):
    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `boot_live_leg_with_prestaged_art` -> `join_waiting_by_click`
    /// -> staged MUSELECT -> `OnlineSession::ingest_snapshot` ->
    /// `ScreenGame::click_waiting` -> `ScreenGame::click_select_music` ->
    /// `ScreenGame::pick_select_music_row` -> `PendingOutbox`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_music_select_row_pick_commits_the_song_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_music_select_row_pick_commits_the_song_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_into_music_select(gateway.port, &gateway.join_answer_written);

        let (row_index, expected_id, expected_difficulty) = first_playable_row(&mut session);
        let row_code = FIRST_ROW_CODE + u32::try_from(row_index).expect("row index fits a code");
        let row_rect = session
            .game_mut()
            .select_music_placements()
            .and_then(|placements| placements.iter().find(|placed| placed.code == row_code))
            .expect("the staged dialog has the picked row band")
            .rect;
        let before = paint_frame(&mut session);
        let (x, y) = staged_music_code_centre(&mut session, row_code);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));

        let picked = session
            .game_mut()
            .selected_music()
            .expect("a staged row click commits the song");
        assert_eq!(
            u32::from(picked.music_id),
            expected_id,
            "the clicked catalog row supplies the song id"
        );
        assert_eq!(
            usize::from(picked.difficulty),
            expected_difficulty,
            "the clicked row supplies its difficulty slot"
        );
        assert!(
            session.game_mut().has_pending_music_send(),
            "the pick must queue a 4000 body for the session bridge"
        );
        let after = paint_frame(&mut session);
        assert!(
            changed_pixels(&before, &after, row_rect) > 0,
            "the committed row must re-ink its staged band"
        );
        finish(session, gateway.server);
    }

    /// #916 difficulty tab: the HIGHEST button is the exe's band 4,
    /// `level >= 27` (`FUN_00446950`, VA `0x446950`/file `0x46950`,
    /// 5-arm table VA `0x447038`; the click stores `code - 0x2720101c`
    /// at dialog dword `+0x1af` = byte `+0x6bc` in file `0x3f5e1`..
    /// `0x3f65e` and reruns the filter chain), evidence
    /// `ev_051b61af3081d9cac39e3ad33f59fd1fe9441733b044511e687912a176fa7842`,
    /// with the band boundaries in `docs/select-filters.md`.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `join_waiting_by_click` ->
    /// staged MUSELECT -> `OnlineSession::ingest_snapshot` ->
    /// `ScreenGame::click_waiting` -> `ScreenGame::click_select_music` ->
    /// `ScreenGame::click_select_filter` -> `SelectMusicFilter::choose` ->
    /// `select_music_rows` -> `paint_select_music_text`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_music_select_highest_tab_keeps_only_band_four_rows_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_music_select_highest_tab_keeps_only_band_four_rows_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_into_music_select(gateway.port, &gateway.join_answer_written);
        while gateway.reports.try_recv().is_ok() {}

        let before_rows = {
            let game = session.game_mut();
            select_music_rows(game.select_songs(), game.select_filter()).len()
        };
        let (x, y) = staged_music_code_centre(&mut session, HIGHEST_LEVEL_CODE);
        let before = paint_frame(&mut session);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));

        assert_eq!(
            session.game_mut().select_filter().level,
            SelectLevelBand::Highest,
            "the staged tab stores the exe's band-four choice"
        );
        let kept = {
            let game = session.game_mut();
            select_music_rows(game.select_songs(), game.select_filter())
        };
        let expected = kept
            .iter()
            .filter(|row| row.song.chart_level(row.slot) >= 27)
            .count();
        assert!(
            expected > 0 && expected < before_rows,
            "the installed index has band-four rows and drops other bands ({before_rows} -> {expected})"
        );
        assert_eq!(
            kept.len(),
            expected,
            "every displayed row is in the exe's level >= 27 band"
        );
        let after = paint_frame(&mut session);
        let table = staged_music_code_centre(&mut session, FIRST_ROW_CODE);
        let rect = Rect {
            x: table.0 - 8,
            y: table.1 - 8,
            w: 200,
            h: 20,
        };
        assert!(
            changed_pixels(&before, &after, rect) > 0,
            "the narrowed table must re-ink its first row"
        );
        assert!(
            observed(&gateway.reports).is_empty(),
            "a filter press sends no wire frame"
        );
        finish(session, gateway.server);
    }

    /// #916 OK: the confirm button closes the dialog only after the
    /// row pick is staged; the session bridge then flushes the queued
    /// 4000. The exe's OK arm (`FUN_00452bd0`, VA `0x452bd0`/file
    /// `0x52bd0`, called at file `0x3ec29`) builds the choice body
    /// and passes `1` to the sheet close helper, unlike CANCEL's `0`.
    /// Evidence `ev_d2971ec9ce389a265b60843e69a735e873fdf1faa72bb16746e1cabb3c42063f`,
    /// `ev_31184524955abadc03a972d3bdf69e083e270e4890892d1795746fbc773ec211`.
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `join_waiting_by_click` ->
    /// staged MUSELECT -> `OnlineSession::ingest_snapshot` ->
    /// `ScreenGame::click_waiting` -> `ScreenGame::click_select_music` ->
    /// staged OK -> `OnlineSession::poll_attempts` ->
    /// `OnlineSession::flush_music_send` -> `SetRoomMusic` 4000.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_music_select_ok_sends_the_staged_4000_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_music_select_ok_sends_the_staged_4000_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_into_music_select(gateway.port, &gateway.join_answer_written);
        while gateway.reports.try_recv().is_ok() {}

        let (row_index, _, _) = first_playable_row(&mut session);
        let row_code = FIRST_ROW_CODE + u32::try_from(row_index).expect("row index fits a code");
        let (x, y) = staged_music_code_centre(&mut session, row_code);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        let queued = session
            .game_mut()
            .selected_music()
            .expect("the row press stages a pick");
        assert!(
            session.game_mut().has_pending_music_send(),
            "OK is only meaningful after a row queues a pick"
        );

        let (x, y) = staged_centre(&mut session, "IDC_BUTTON_DSMUSIC_OK");
        assert_eq!(OK_CODE, 0x2720_0002, "the OK rect carries the pinned code");
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert!(
            !session.game_mut().select_music_dialog_open(),
            "OK must close the staged dialog with its pick queued"
        );
        paint(&mut session);

        let body = wait_for_opcode(&gateway.reports, Request::SetRoomMusic.id());
        let sent = SetRoomMusic::decode_body(&body).expect("the 4000 body decodes");
        assert_eq!(sent.music_id, queued.music_id, "OK sends the staged song");
        assert_eq!(
            sent.difficulty, queued.difficulty,
            "OK sends the staged difficulty slot"
        );
        assert!(
            !session.game_mut().has_pending_music_send(),
            "the bridge consumed the queued pick"
        );
        finish(session, gateway.server);
    }

    /// #1224 random panel: `RANDOM1_ALL 0x2720004e` reads the four
    /// difficulty flags the dialog syncs from the mask byte at
    /// `dialog+0x1b4`, clears every difficulty when one is on and lights
    /// all four when none is, then stores the inverted scan in the latch
    /// at `dialog+0x1b8` (VA `0x43ff59`..file `0x400d6`;
    /// `ev_45e9eb5505cfaab6a86799a1b2bca128c6747d3323e514b743a1f0eacb5d6378`,
    /// `ev_5362a3c9d25ad73d3c339cd3da7362a523c8589a1a468beedf7b93ae9475439c`,
    /// `ev_5dbb4648aa28b50d0660cd7a1e9f9c8e6059ebad75d473f5a20906af2b741c10`).
    ///
    /// Live caller chain: `main.rs::run_play` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_prestaged_art` -> `join_waiting_by_click` ->
    /// staged MUSELECT -> `OnlineSession::ingest_snapshot` ->
    /// `ScreenGame::click_waiting` -> `ScreenGame::click_select_music` ->
    /// `ScreenGame::click_select_chrome` -> `select_random_press_after` ->
    /// `ScreenGame::select_random_mask` + `paint_select_music_art`.
    /// Archives absent -> skip cleanly (CI has no game data).
    #[test]
    fn tier3_live_music_select_random_all_latch_clears_a_mixed_mask_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_music_select_random_all_latch_clears_a_mixed_mask_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_into_music_select(gateway.port, &gateway.join_answer_written);
        while gateway.reports.try_recv().is_ok() {}

        // The exe drops random presses on the song panel (VA `0x43fa52`),
        // so the leg lights the random panel first.
        let (x, y) = staged_centre(&mut session, "IDC_BUTTON_DSMUSIC_RANDOMSELECT");
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().select_mode(),
            SelectMusicMode::Random,
            "the staged RANDOMSELECT rect lights the random panel"
        );

        let (x, y) = staged_music_code_centre(&mut session, EASY_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().select_random_mask(),
            1,
            "EASY stages only its own mask bit"
        );

        let easy_rect = session
            .game_mut()
            .select_music_placements()
            .and_then(|placements| {
                placements
                    .iter()
                    .find(|placed| placed.code == EASY_CODE)
            })
            .expect("the staged dialog has the EASY control")
            .rect;
        let before = paint_frame(&mut session);
        let (x, y) = staged_music_code_centre(&mut session, RANDOM_ALL_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().select_random_mask(),
            0,
            "one difficulty on makes ALL clear every bit"
        );
        assert!(
            session.game_mut().select_random_all_latch(),
            "the stored latch is the inverted scan"
        );
        let after = paint_frame(&mut session);
        assert!(
            changed_pixels(&before, &after, easy_rect) > 0,
            "the cleared difficulty faces re-ink their staged bodies"
        );

        let (x, y) = staged_music_code_centre(&mut session, RANDOM_ALL_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().select_random_mask(),
            0x0f,
            "the second ALL press lights all four difficulties"
        );
        assert!(!session.game_mut().select_random_all_latch());
        assert!(
            observed(&gateway.reports).is_empty(),
            "random mask presses send no wire frame"
        );
        finish(session, gateway.server);
    }
}
