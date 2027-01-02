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
    use std::io::Write;
    use std::sync::mpsc::{self, Receiver};

    use crate::live_leg_support::*;

    use o2jam_net::play::SetRoomMusic;
    use o2jam_net::testing::{fake_gateway, read_frame};
    use o2jam_net::{
        AuthResponse, ChannelList, ChannelLoginResponse, JoinRoomResponse, MusicScoreListAnswer,
        Request, RoomList, WireMessage,
    };
    use o2jam_render::{near_xrgb, pack_xrgb, Rect, NATIVE_WIDTH};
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

    /// Boot gateway that pushes a real wire 2031 score-list answer right
    /// after the 3003 join answer, so the exe's `0x7ef` latch and dialog
    /// open run over the live socket drain (latch-zero MUSELECT alone
    /// does not open the dialog).
    fn spawn_music_select_gateway(room: o2jam_net::JoinedRoom) -> LiveLegGateway {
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
                    stream
                        .write_all(
                            &MusicScoreListAnswer {
                                result: 0,
                                rows: Vec::new(),
                            }
                            .encode(),
                        )
                        .unwrap();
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

    /// Boot -> splash -> Room -> Waiting -> wire 2031 latch/open, then a
    /// master MUSELECT press on the already-latched dialog. In
    /// `FUN_004b2540` (`ev_dbc6cfeca614c82190b70840bc9ce070b3fc4889b9c42a191f579f3380c6abc5`)
    /// latch-zero MUSELECT only posts `0x7ee`/`0xfd3`, and
    /// `FUN_004b6620` case `0x7ef` (`ev_11e21380de43d68d1bfcce894ac2a44f56f9bd6230f2f8cd29fa0e7473144e86`)
    /// opens the type-7 song dialog and sets `DAT_00779964 = 1`.
    fn boot_into_music_select(port: u16, join_answer: &Receiver<()>) -> OnlineSession {
        let mut session = boot_live_leg_with_prestaged_art(port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, join_answer);
        for _ in 0..MAX_SCREEN_PAINTS {
            if session.game_mut().select_music_dialog_open() {
                break;
            }
            paint(&mut session);
        }
        assert!(
            session.game_mut().select_music_dialog_open(),
            "the wire 2031 answer opens the song dialog"
        );
        assert!(
            session.game_mut().is_room_master(),
            "member 0 is the master who owns MUSELECT"
        );
        stage_installed_catalog(&mut session);
        click_staged(&mut session, Screen::Waiting, "IDC_BUTTON_SWAIT_MUSELECT");
        assert!(
            session.game_mut().select_music_dialog_open(),
            "latch-set master MUSELECT keeps the song dialog mounted"
        );
        // The exe posts 0xfd3 on the open; the session flushes the empty
        // 4051 on the next paint (`flush_select_music_send`,
        // `FUN_004b2540`/`FUN_004b6be0`, ev_24f355363d60d18f086b1805e183b528bc7a133ab49efbb26869abe1a7f97fe1).
        paint(&mut session);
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

    /// Pixels in one staged rect that sit within `NEAR_INK_TOLERANCE` of `ink`.
    fn ink_pixels_near(frame: &[u32], rect: Rect, ink: u32) -> usize {
        staged_rect_pixels_from(frame, rect)
            .into_iter()
            .filter(|pixel| near_xrgb(*pixel, ink))
            .count()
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

    /// OPEN DEVIATION: exe row-band dispatch `0x27017004..0x2701700d` in
    /// `FUN_0043e9b0` (VA `0x43e9b0`, file `0x3e9b0`) hit-tests row sub-
    /// rects; the result band check hit calls `FUN_004492d0` (VA
    /// `0x4492d0`, file `0x492d0`), which toggles row check word `+0x228`
    /// and adds/removes the row from checked-row vector `+0x694` and
    /// redraws the band — it does NOT write room song global
    /// `DAT_007789d8`. That global is written later by the OK arm
    /// (`0x27200002`) from the selected row. Our shell commits
    /// `selected_music` and queues `pending_music_send` immediately on
    /// row click, though `OnlineSession::flush_music_send` holds wire
    /// 4000 until the dialog closes (so no 4000 leaves early). Evidence
    /// `ev_8c1fbf14f1f08ec1e51d8645cdb5bae5458806675057a73ec44ac508f5fe68f3`
    /// (`0x43e9b0` row + OK arms) and `ev_588bea9493a064cd6278ec636787489c7bb467e7fbb703db71c07fb8fecde055`
    /// (`FUN_004492d0` check toggle). Row id/slot derivation from ordinal
    /// `code - 0x27017004` matches the statics. Row title ink follows the
    /// static pin: `FUN_0044e1a0` writes no row color and `FUN_00527610`
    /// paints every title with the dialog color `+0x74`, so the picked row
    /// keeps its normal white title ink and paints no orange highlight
    /// (`ev_1452ab67f6e0a1d85d2ac643e15f709654ee076a1ea9f68f7620ae4f51e0a712`).
    /// The leg keeps the early `selected_music` mirror and missing
    /// checked-row/band checkbox redraw as OPEN.
    /// next evidence step: trace the parent handler of OK close event
    /// `(0xf, this, 1, 0)` and exe `DAT_007789d8` write timing on a live
    /// row click vs OK capture, then decide whether `selected_music`
    /// should mirror only checked rows before OK; also pin the
    /// `FUN_004492d0` checked-row checkbox/band redraw and capture it
    /// before adding the redraw (#916).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_select_music`
    /// -> `ScreenGame::pick_select_music_row`.
    #[test]
    fn tier3_live_music_select_row_pick_commits_the_song_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_music_select_row_pick_commits_the_song_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_music_select_gateway(joined_room(0, true));
        let mut session = boot_into_music_select(gateway.port, &gateway.join_answer_written);

        let (row_index, expected_id, expected_difficulty) = first_playable_row(&mut session);
        let row_code = FIRST_ROW_CODE + u32::try_from(row_index).expect("row index fits a code");
        let (row_rect, title_rect) = {
            let placements = session
                .game_mut()
                .select_music_placements()
                .expect("the staged dialog owns its placements");
            let row_rect = placements
                .iter()
                .find(|placed| placed.code == row_code)
                .expect("the staged dialog has the picked row band")
                .rect;
            let title_template = placements
                .iter()
                .find(|placed| placed.id == "IDC_TEXT_DSMUSIC_TITLE")
                .expect("the staged dialog has the row title template")
                .rect;
            (
                row_rect,
                Rect {
                    x: row_rect.x.saturating_add(title_template.x),
                    y: row_rect.y.saturating_add(title_template.y),
                    w: title_template.w,
                    h: title_template.h,
                },
            )
        };
        let before = paint_frame(&mut session);
        let white_before = ink_pixels_near(&before, title_rect, pack_xrgb(0xFF, 0xFF, 0xFF));
        assert!(
            white_before > 0,
            "the staged row title starts with normal white ink"
        );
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
        paint(&mut session);
        assert!(
            observed(&gateway.reports)
                .iter()
                .all(|(id, _)| *id != Request::SetRoomMusic.id()),
            "no wire 4000 leaves before the song dialog closes"
        );
        let after = paint_frame(&mut session);
        assert_eq!(
            ink_pixels_near(&after, title_rect, pack_xrgb(0xFF, 0xFF, 0xFF)),
            white_before,
            "the picked row keeps its normal white title ink (FUN_00527610 uses dialog color +0x74)"
        );
        assert_eq!(
            ink_pixels_near(&after, title_rect, pack_xrgb(0xFF, 0xA0, 0x20)),
            0,
            "the picked row must not paint an orange highlight (FUN_0044e1a0 writes no row color)"
        );
        assert_eq!(
            changed_pixels(&before, &after, row_rect),
            0,
            "the picked row band must not re-ink from a color change"
        );
        finish(session, gateway.server);
    }

    /// CONFIRMED: HIGHEST code `0x27201020` is band 4 — `FUN_0043e9b0`
    /// level-tab arm stores `code - 0x2720101c` at dialog dword `+0x1af`
    /// (byte `+0x6bc`), resets later filter columns and calls
    /// `FUN_00446950` (VA `0x446950`, file `0x46950`). `FUN_00446950`
    /// case 4 keeps rows whose u16 level at record `+0x212` satisfies
    /// `level > 0x1a` (`level >= 27`); cases 1..3 are `1..7`, `8..18`,
    /// `19..26`. Evidence `ev_e49b2897e634c5732187005de47bc4253b1cbc2468e00d9ae8d906debfdf985e`
    /// (`FUN_00446950`) and `ev_8c1fbf14f1f08ec1e51d8645cdb5bae5458806675057a73ec44ac508f5fe68f3`
    /// (`FUN_0043e9b0` tab arm) plus `ev_051b61af3081d9cac39e3ad33f59fd1fe9441733b044511e687912a176fa7842`.
    /// Expected rows are computed from the pre-click unfiltered table
    /// with literal threshold 27, independent of the post-click filter.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_select_music`
    /// -> `ScreenGame::click_select_filter` -> `SelectMusicFilter::choose`
    /// -> `select_music_rows` -> `paint_select_music_text`.
    #[test]
    fn tier3_live_music_select_highest_tab_keeps_only_band_four_rows_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_music_select_highest_tab_keeps_only_band_four_rows_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_music_select_gateway(joined_room(0, true));
        let mut session = boot_into_music_select(gateway.port, &gateway.join_answer_written);
        while gateway.reports.try_recv().is_ok() {}

        let before_levels = {
            let game = session.game_mut();
            select_music_rows(game.select_songs(), game.select_filter())
                .iter()
                .map(|row| (row.song.song_id, row.slot, row.song.chart_level(row.slot)))
                .collect::<Vec<_>>()
        };
        let (x, y) = staged_music_code_centre(&mut session, HIGHEST_LEVEL_CODE);
        let before = paint_frame(&mut session);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));

        let mut expected_ids: Vec<(u32, usize)> = before_levels
            .iter()
            .filter(|(_, _, level)| *level >= 27)
            .map(|(id, slot, _)| (*id, *slot))
            .collect();
        expected_ids.sort_unstable();
        let before_count = before_levels.len();
        assert_eq!(
            session.game_mut().select_filter().level,
            SelectLevelBand::Highest,
            "the staged tab stores the exe's band-four choice"
        );
        let kept = {
            let game = session.game_mut();
            select_music_rows(game.select_songs(), game.select_filter())
        };
        assert!(
            !expected_ids.is_empty() && expected_ids.len() < before_count,
            "the installed index has band-four rows and drops other bands ({before_count} -> {})",
            expected_ids.len()
        );
        assert!(kept.iter().all(|row| row.song.chart_level(row.slot) >= 27));
        let mut kept_ids: Vec<(u32, usize)> = kept
            .iter()
            .map(|row| (row.song.song_id, row.slot))
            .collect();
        kept_ids.sort_unstable();
        assert_eq!(
            kept_ids, expected_ids,
            "kept rows are exactly the level >= 27 rows from the pre-click table"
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

    /// CONFIRMED: `FUN_0043e9b0` (VA `0x43e9b0`, file `0x3e9b0`) OK arm
    /// `0x27200002` (with `+0x630` random-mode word clear) requires
    /// non-empty staged/check vectors, calls choice builder helper
    /// `FUN_00452bd0` (VA `0x452bd0`, file `0x52bd0` -> `FUN_004533f0`),
    /// writes chosen row word into `DAT_007789d8` and difficulty byte
    /// into `DAT_007789e7` (unlike CANCEL `0x27200003` which cues 2 and
    /// posts close `(100,0,0,0)` with no commit), cues 1 and notifies
    /// parent `(0xf, this, 1, 0)`. Waiting's confirm path then emits
    /// 4000 (`FUN_004be9c0` and `FUN_004b42d0` call vtable `+0x5c` with
    /// `4000` after updating song/difficulty words). Evidence
    /// `ev_8c1fbf14f1f08ec1e51d8645cdb5bae5458806675057a73ec44ac508f5fe68f3`
    /// (`FUN_0043e9b0` OK and CANCEL arms), `ev_e49b2897e634c5732187005de47bc4253b1cbc2468e00d9ae8d906debfdf985e`
    /// (`FUN_00452bd0`), `ev_5c4c6f49709b108802ff224c04cab44814f368a9094ee06213922d30cdc48d58`
    /// (`FUN_004be9c0` 4000 posts), plus `ev_d2971ec9ce389a265b60843e69a735e873fdf1faa72bb16746e1cabb3c42063f`.
    /// Wire `SetRoomMusic` 4-byte body (`u16 music_id`, `u8 difficulty`,
    /// `u8 speed`) is checked against catalog-derived id and slot.
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_select_music`
    /// -> OK -> `OnlineSession::paint` -> `poll_wire_at` -> `poll_attempts`
    /// -> `OnlineSession::flush_music_send` -> `SetRoomMusic` 4000.
    #[test]
    fn tier3_live_music_select_ok_sends_the_staged_4000_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_music_select_ok_sends_the_staged_4000_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_music_select_gateway(joined_room(0, true));
        let mut session = boot_into_music_select(gateway.port, &gateway.join_answer_written);
        while gateway.reports.try_recv().is_ok() {}

        let (row_index, expected_id, expected_difficulty) = first_playable_row(&mut session);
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
        assert_eq!(
            sent.music_id,
            u16::try_from(expected_id).expect("song id fits 4000 u16"),
            "OK sends the clicked catalog song"
        );
        assert_eq!(
            sent.difficulty,
            u8::try_from(expected_difficulty).expect("slot fits u8"),
            "OK sends the clicked catalog difficulty slot"
        );
        assert_eq!(
            sent.music_id, queued.music_id,
            "wire id matches staged pick"
        );
        assert_eq!(sent.difficulty, queued.difficulty, "wire slot matches pick");
        assert!(
            !session.game_mut().has_pending_music_send(),
            "the bridge consumed the queued pick"
        );
        finish(session, gateway.server);
    }

    /// WRONG CODE: `RANDOM1_ALL 0x2720004e` arm of `FUN_0043e9b0` (VA
    /// `0x43ff59`..`0x4400d6`) first loops codes `0x2720104f..0x27201052`
    /// reading control flag `+0x60` (`FUN_004f72e0`): at `0x43ffa5` `JNZ
    /// 0x43ffbb` a NONZERO flag stores latch `dialog+0x1b8 = 1` and
    /// continues, while a ZERO flag stores `+0x1b8 = 0` and jumps out
    /// (`0x43ffb7 JMP 0x43ffcd`). So loop 1 sets `+0x1b8 = 1` iff all four
    /// are lit and `0` if any is unlit. Loop 2 (`0x43ffcd..0x44009c`)
    /// branches on `+0x1b8` (`0x440024 JNZ`): when `+0x1b8 == 0` it calls
    /// dialog click vtable `+0x28` on controls whose flag is still `0`
    /// (toggling them ON via the `0x2720104f` bit-toggle arm and
    /// `FUN_004500d0`), and when `+0x1b8 == 1` it calls `+0x28` on controls
    /// whose flag is nonzero (toggling them OFF). Finally `0x4400a1..`
    /// inverts `+0x1b8` (`0 -> 1`, `1 -> 0`). Therefore a MIXED mask
    /// (EASY on, others off) becomes ALL ON (`0x0f`) with latch 1, and a
    /// second ALL press from all-on becomes ALL OFF (`0`) with latch 0.
    /// Old test expected `0` then `0x0f`, which matches shell production
    /// `select_random_all_after` whose `random_all_latch` breaks on the
    /// first ON flag instead of the first OFF flag (inverted scan).
    /// Evidence `ev_4330878121f07a2a6b70790d5ccfc404f5bc52f4761d32dec7c08899d6056953`
    /// (jump table / JNZ / JZ addresses), `ev_e01f34b095b92f5248d2ffeaa6cd4cd6f75300b52f9f5edfc56083d2a3239c12`
    /// (latch stores and vtable `+0x28` setup), `ev_b4d334649c9e97074112742bba3279eb079f52fcdca6da663a9aa47595e8b7a7`
    /// (`FUN_004f72e0` and vtable call sites), and
    /// `ev_e49b2897e634c5732187005de47bc4253b1cbc2468e00d9ae8d906debfdf985e`
    /// (`FUN_004f72e0` / `FUN_004f72b0` flag semantics).
    /// Live chain: `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `OnlineSession::ingest_snapshot` -> `ScreenGame::ingest_snapshot`
    /// -> `ScreenGame::apply_pointer_down` -> `ScreenGame::click_dispatch`
    /// -> `ScreenGame::click_waiting` -> `ScreenGame::click_select_music`
    /// -> `ScreenGame::click_select_chrome` -> `select_random_press_after`
    /// -> `select_random_all_after` (needed patch). The leg lights
    /// RANDOMSELECT first because random buttons on the song panel are
    /// dropped (VA `0x43fa52`, see `click_select_chrome`).
    /// Verdict: WRONG CODE (pinned in ledger row; evidence and reachability above).
    #[test]
    fn tier3_live_music_select_random_all_latch_clears_a_mixed_mask_from_boot() {
        if !archives_present() {
            println!("SKIP tier3_live_music_select_random_all_latch_clears_a_mixed_mask_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_music_select_gateway(joined_room(0, true));
        let mut session = boot_into_music_select(gateway.port, &gateway.join_answer_written);
        while gateway.reports.try_recv().is_ok() {}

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

        let normal_rect = session
            .game_mut()
            .select_music_placements()
            .and_then(|placements| placements.iter().find(|placed| placed.code == 0x2720_1050))
            .expect("the staged dialog has the NORMAL random control")
            .rect;
        let before = paint_frame(&mut session);
        let (x, y) = staged_music_code_centre(&mut session, RANDOM_ALL_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().select_random_mask(),
            0x0f,
            "mixed mask (some off) completes all four bits to 0x0f"
        );
        assert!(
            session.game_mut().select_random_all_latch(),
            "after completing all four the inverted scan stores latch 1"
        );
        let after = paint_frame(&mut session);
        assert!(
            changed_pixels(&before, &after, normal_rect) > 0,
            "the newly lit NORMAL difficulty face re-inks its staged body"
        );

        let (x, y) = staged_music_code_centre(&mut session, RANDOM_ALL_CODE);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        assert_eq!(
            session.game_mut().select_random_mask(),
            0,
            "all on makes ALL clear every bit to 0"
        );
        assert!(!session.game_mut().select_random_all_latch());
        assert!(
            observed(&gateway.reports).is_empty(),
            "random mask presses send no wire frame"
        );
        finish(session, gateway.server);
    }
}
