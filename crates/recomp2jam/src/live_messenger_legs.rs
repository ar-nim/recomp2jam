//! Tier 3 live legs for the Messenger and window family (spec #315).
//! Boot/gateway/paint helpers come from `crate::live_leg_support` (#926);
//! every leg skips cleanly when the installed archives are absent (CI
//! has no game data, #0a3ba). Win32-only arms are reached through the
//! shell's extracted seam helpers; the legs still boot the real
//! gateway path so a seam pass cannot hide a boot regression.

#[cfg(test)]
mod live_messenger_leg_tests {
    use std::collections::HashMap;

    use crate::live_leg_support::*;
    use crate::session::OnlineSession;

    use o2jam_audio::{AudioBackend, NullBackend, PcmSamples, SceneBgm};
    use o2jam_net::relay::ReportUdpPunchHole;
    use o2jam_net::WireMessage;
    use o2jam_render::{NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::options::{apply_cursor_mode, MouseCursorMode, OptionsSettings};
    use o2jam_shell::screens::game::{
        MessengerControlHit, MessengerControlInputs, MessengerControlSheet,
    };
    use o2jam_shell::screens::messenger::{
        error_popup_from_code, error_popup_from_supplied, web_sheet_for_ui_event,
        window_close_disposition, ErrorPopup, MessengerHost, QuitDisposition, WebSheet,
        WebSheetHost, WindowHandler, BINGO_UI_EVENT, CASH_BILL_UI_EVENT, EXE_SCENE_PLAYING,
        EXE_SCENE_ROOM, PLAYING_QA_UI_EVENT, UHP_SUCCESS_CAPTION,
    };
    use o2jam_shell::screens::messenger_controls::SheetEvent;
    use o2jam_shell::screens::paint::dialog_origin;
    use o2jam_shell::{options::CustomCursorArm, GameLoop, Shell};
    use o2jam_shell::{screens::messenger::QA_PLAYING_RECT_SHIFT, InputSnapshot, Screen};

    /// One synthetic scene bank entry, used only by the NullBackend
    /// leg. No installed audio is read.
    fn silent_bank() -> Vec<Option<PcmSamples>> {
        let mut bank = vec![None; 10];
        bank[7] = Some(PcmSamples {
            samples: vec![0; 441],
            sample_rate: 44_100,
            channels: 2,
        });
        bank
    }

    /// Room's scene cue is one-based record 3, so bank slot 2
    /// (`docs/audio-cue-inventory.md`). Samples are synthetic: no
    /// installed music reaches a device.
    fn room_bgm_bank() -> Vec<Option<PcmSamples>> {
        let mut bank = vec![None; 3];
        bank[2] = Some(PcmSamples {
            samples: vec![0; 441],
            sample_rate: 44_100,
            channels: 2,
        });
        bank
    }

    /// Null sink that counts scene-BGM apply calls. A Messenger sheet
    /// must not cue, re-cue or stop the host track.
    struct BgmCallLog {
        inner: NullBackend,
        calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    impl AudioBackend for BgmCallLog {
        fn play_pcm(&mut self, pcm: &PcmSamples) -> Result<(), o2jam_audio::AudioError> {
            self.inner.play_pcm(pcm)
        }

        fn set_scene_bgm(
            &mut self,
            pcm: Option<&PcmSamples>,
            repeat: bool,
        ) -> Result<(), o2jam_audio::AudioError> {
            self.calls
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            self.inner.set_scene_bgm(pcm, repeat)
        }

        fn scene_bgm_playing(&self) -> bool {
            self.inner.scene_bgm_playing()
        }

        fn samples_played(&self) -> u64 {
            self.inner.samples_played()
        }
    }

    /// Boot through the live gateway, then hand the session to the
    /// window handler that owns the error arms and the paint path.
    fn boot_error_leg() -> (WindowHandler, std::thread::JoinHandle<()>) {
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        assert_eq!(session.screen(), Screen::Planet);
        let handler = WindowHandler::new(Shell::new(Box::new(session)));
        (handler, gateway.server)
    }

    /// Paint one native frame through the shell's game loop.
    fn paint_handler_frame(handler: &mut WindowHandler) -> Vec<u32> {
        let mut buffer = vec![0u32; NATIVE_WIDTH as usize * NATIVE_HEIGHT as usize];
        handler.paint_popup_frame(&mut buffer, NATIVE_WIDTH as usize, NATIVE_HEIGHT as usize);
        buffer
    }

    /// #1112 Tier 3. seam: the boot session has no audio rig, and
    /// the sheet host has no BGM caller in this client (`N-AUDIO`).
    /// The NullBackend cue plus the boot lobby assertion are the whole
    /// coexistence evidence this leg can give; Tier 4 must confirm
    /// the owned sink on a real client. Archives absent -> skip.
    #[test]
    fn live_messenger_sheet_keeps_the_boot_scene_cue_on_the_null_backend() {
        if !archives_present() {
            println!("SKIP live_messenger_sheet_keeps_the_boot_scene_cue_on_the_null_backend: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        let screen = session.screen();

        let bank = silent_bank();
        let mut bgm = SceneBgm::new();
        let pcm = bgm
            .play_scene_music(8, true, &bank)
            .expect("record 8 is the synthetic scene cue");
        let mut backend = NullBackend::new();
        backend.set_scene_bgm(Some(pcm), true).unwrap();
        let latched = bgm.current();

        let mut host = WebSheetHost::new();
        assert!(host.open(WebSheet::CashBill, EXE_SCENE_ROOM, 11).visible);
        assert_eq!(bgm.current(), latched, "sheet open does not cut the cue");
        assert!(
            backend.scene_bgm_playing(),
            "the contained sink keeps its stream"
        );
        assert_eq!(
            screen,
            Screen::Planet,
            "the sheet opened over the boot lobby"
        );

        finish(session, gateway.server);
    }

    /// #1112 / M24 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg -> dismiss_splash -> enter_room_by_clicks
    ///   -> InputSnapshot -> GameLoop::ingest_snapshot
    ///   -> ScreenGame::apply_pointer_down -> click_room_control
    ///   -> RoomControlAction::MessengerLiveness -> paint_information_message.
    /// The exe's `0x5a5190` hub and the three sheet openers
    /// (`0x45e450`, `0x45ecd0`, `0x45f480`) have no direct call to the
    /// scene selector `0x551820` or the UI cue `0x551870` (REA
    /// `ev_3a9eea7d0be2c1526d0d8b3f1dbbbcfb8317f6b546ff67585042d856ecafec74`,
    /// `ev_c814a4e9ecedbd8b8dceff29ae3db67f62a974862dafca5430c3864a02270411`);
    /// one unresolved computed call in the hub stays a static limit.
    /// A Tier 4 owned-sink before/after capture (`N-AUDIO`) is still
    /// needed for real-device parity. Archives absent -> skip cleanly.
    #[test]
    fn tier3_live_room_messenger_sheet_keeps_the_host_scene_cue() {
        if !archives_present() {
            println!("SKIP tier3_live_room_messenger_sheet_keeps_the_host_scene_cue: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        assert_eq!(session.screen(), Screen::Room, "the host is Room");
        let before = paint_frame(&mut session);

        let calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let backend = BgmCallLog {
            inner: NullBackend::new(),
            calls: std::sync::Arc::clone(&calls),
        };
        session
            .game_mut()
            .with_audio(Box::new(backend), HashMap::new());
        session.game_mut().stage_scene_bgm(room_bgm_bank());
        let latched = session
            .game_mut()
            .scene_bgm_selection()
            .expect("Room record 3 cued the synthetic host track");
        let calls_after_entry = calls.load(std::sync::atomic::Ordering::Relaxed);
        assert!(calls_after_entry > 0, "the host cue reached the sink");

        let code = MessengerHost::Room.control_code();
        let (x, y) = staged_code_centre(&mut session, Screen::Room, code);
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
        let mounted = paint_frame(&mut session);
        assert!(
            session.game_mut().messenger_liveness_open(),
            "the Messenger sheet mounted over Room"
        );
        assert!(
            before.iter().zip(&mounted).filter(|(a, b)| a != b).count() > 0,
            "the mounted sheet changed the painted host board"
        );
        assert_eq!(
            session.game_mut().scene_bgm_selection(),
            Some(latched),
            "the sheet kept the host selection"
        );
        assert_eq!(
            calls.load(std::sync::atomic::Ordering::Relaxed),
            calls_after_entry,
            "mounting the sheet did not cue, re-cue or stop the host track"
        );

        let (ok_x, ok_y) = information_ok_centre();
        session.ingest_snapshot(&InputSnapshot::click_at(ok_x, ok_y));
        drop(paint_frame(&mut session));
        assert!(
            !session.game_mut().messenger_liveness_open(),
            "OK clears the sheet"
        );
        assert_eq!(
            session.game_mut().scene_bgm_selection(),
            Some(latched),
            "OK kept the host selection"
        );
        assert_eq!(
            calls.load(std::sync::atomic::Ordering::Relaxed),
            calls_after_entry,
            "OK did not cue or stop the host track"
        );
        finish(session, gateway.server);
    }

    /// #1113 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg -> Shell::new -> WindowHandler::apply_display_mode
    ///   -> display_mode_plan.
    /// The Win32 mode switch has no winit caller; the window handler
    /// seam is the whole runtime path. Archives absent -> skip.
    #[test]
    fn live_display_mode_change_plans_the_native_rebuild_from_boot() {
        if !archives_present() {
            println!("SKIP live_display_mode_change_plans_the_native_rebuild_from_boot: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        let screen = session.screen();

        let mut handler = WindowHandler::new(Shell::new(Box::new(session)));
        let plan = handler
            .apply_display_mode(1)
            .expect("a changed mode rebuilds the window");
        assert!(plan.fullscreen && plan.rebuild_surfaces);
        assert_eq!(plan.client_size, (800, 600));
        assert!(plan.show_and_focus && plan.record_clock);
        assert_eq!(
            handler.apply_display_mode(1),
            None,
            "the same word does not rebuild twice"
        );
        assert_eq!(screen, Screen::Planet, "the boot lobby survives the plan");
        drop(handler);
        gateway.server.join().unwrap();
    }

    /// #1114/#1115 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg -> dismiss_splash
    ///   -> web_sheet_for_ui_event -> WebSheetHost::open.
    /// seam: the UI-event words come from one Win32 `WM_APP+0x32`
    /// arm that winit cannot send; the host/close/show decisions are
    /// the whole behavior. Web content stays blank (#948).
    /// Archives absent -> skip cleanly.
    #[test]
    fn live_cash_bill_and_bingo_ui_events_open_one_sheet_after_the_prior_closes() {
        if !archives_present() {
            println!("SKIP live_cash_bill_and_bingo_ui_events_open_one_sheet_after_the_prior_closes: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);

        let mut host = WebSheetHost::new();
        let cash = web_sheet_for_ui_event(CASH_BILL_UI_EVENT).expect("0x12 names cash bill");
        assert_eq!(cash, WebSheet::CashBill);
        let opened = host.open(cash, EXE_SCENE_ROOM, 21);
        assert!(!opened.closed_previous && opened.visible && opened.focused);

        let bingo = web_sheet_for_ui_event(BINGO_UI_EVENT).expect("0x13 names bingo");
        let reopened = host.open(bingo, EXE_SCENE_ROOM, 22);
        assert!(reopened.closed_previous, "billing chrome cannot stack");
        assert_eq!(host.handles(), [Some(22), None]);
        assert_eq!(session.screen(), Screen::Planet);

        finish(session, gateway.server);
    }

    /// #1116 Tier 3. seam: the Win32 UI-event arm has no winit
    /// counterpart, so the rect shift staged at host open is the
    /// whole behavior observable here.
    /// CONFLICT: the story calls the shift a Playing offset while the
    /// pin names scene 2, which `options.rs` pins as Room. The guard
    /// follows the exe pin. Archives absent -> skip cleanly.
    #[test]
    fn live_qa_ui_event_uses_the_exe_scene_two_rect_shift() {
        if !archives_present() {
            println!("SKIP live_qa_ui_event_uses_the_exe_scene_two_rect_shift: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);

        let qa = web_sheet_for_ui_event(PLAYING_QA_UI_EVENT).expect("0x14 names Q&A");
        assert_eq!(qa, WebSheet::PlayingQa);
        let mut host = WebSheetHost::new();
        let shifted = host.open(qa, EXE_SCENE_ROOM, 31);
        assert_eq!(shifted.qa_rect_shift, QA_PLAYING_RECT_SHIFT);
        let unshifted = host.open(qa, EXE_SCENE_PLAYING, 32);
        assert_eq!(unshifted.qa_rect_shift, 0);
        assert_eq!(session.screen(), Screen::Planet);

        finish(session, gateway.server);
    }

    /// #1123/#1124 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg -> dismiss_splash -> WebSheetHost::open
    ///   -> WebSheetHost::hide_on_app_event.
    /// seam: both global handle words are staged; no browser object
    /// is created. Archives absent -> skip cleanly.
    #[test]
    fn live_both_global_web_sheets_show_then_hide_on_the_app_event() {
        if !archives_present() {
            println!("SKIP live_both_global_web_sheets_show_then_hide_on_the_app_event: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);

        let mut host = WebSheetHost::with_global_handles(41, 42);
        let opened = host.open(WebSheet::BingoEvent, EXE_SCENE_ROOM, 43);
        assert!(opened.visible && opened.focused);
        assert_eq!(host.handles(), [Some(43), Some(42)]);

        let hidden = host.hide_on_app_event();
        assert!(hidden.both_hidden);
        assert!(!host.is_visible() && !host.is_focused());
        assert_eq!(host.handles(), [Some(43), Some(42)]);
        assert_eq!(session.screen(), Screen::Planet);

        finish(session, gateway.server);
    }

    /// #1117 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg -> dismiss_splash -> uhp_start_caption
    ///   -> ReportUdpPunchHole (codec guard at `commands.rs:2143`).
    /// seam: the relay UHP branch is live-battle only and has no Rust
    /// caller; caption plus empty wire frame are the whole pin.
    /// Archives absent -> skip cleanly.
    #[test]
    fn live_uhp_start_names_the_success_caption_and_4046_frame() {
        if !archives_present() {
            println!("SKIP live_uhp_start_names_the_success_caption_and_4046_frame: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);

        assert_eq!(
            o2jam_shell::screens::messenger::uhp_start_caption(
                o2jam_shell::screens::messenger::UhpStartOutcome::Success
            ),
            Some(UHP_SUCCESS_CAPTION)
        );
        assert_eq!(o2jam_shell::screens::messenger::uhp_report_opcode(), 4046);
        assert_eq!(ReportUdpPunchHole.encode(), vec![0x04, 0x00, 0xCE, 0x0F]);
        assert_eq!(session.screen(), Screen::Planet);

        finish(session, gateway.server);
    }

    /// #1118/#1119 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg -> dismiss_splash -> error_popup_from_supplied
    ///   / error_popup_from_code -> fatal_path_disposition.
    /// seam: no Win32 MessageBox or fatal caller exists in this
    /// client; the popup decision is the pinned surface.
    /// Archives absent -> skip cleanly.
    #[test]
    fn live_error_popup_accepts_supplied_text_and_mapped_codes() {
        if !archives_present() {
            println!("SKIP live_error_popup_accepts_supplied_text_and_mapped_codes: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);

        assert_eq!(
            error_popup_from_supplied("display failed", true),
            ErrorPopup::ShowMessage("display failed".to_owned())
        );
        assert_eq!(error_popup_from_code(0, true), None);
        assert_eq!(
            error_popup_from_code(0x8876_0091, true),
            Some(ErrorPopup::ShowMessage(
                "The pixel format was invalid as specified.".to_owned()
            ))
        );
        assert_eq!(session.screen(), Screen::Planet);

        finish(session, gateway.server);
    }

    /// #1118 Tier 3. seam: no production caller reaches the induced
    /// failure hook; it stands in for the missing fatal-error caller.
    /// The boot session and the window redraw paint path from the hook
    /// to pixels are real. Archives absent -> skip cleanly.
    #[test]
    fn live_supplied_error_paints_a_popup_over_the_boot_frame() {
        if !archives_present() {
            println!("SKIP live_supplied_error_paints_a_popup_over_the_boot_frame: missing install-root interface archive");
            return;
        }
        let (mut handler, server) = boot_error_leg();
        let scene = paint_handler_frame(&mut handler);
        let decision = handler.raise_error_from_supplied("display driver failed", true);
        assert_eq!(
            decision,
            ErrorPopup::ShowMessage("display driver failed".to_owned())
        );
        let first = paint_handler_frame(&mut handler);
        assert!(scene != first, "the supplied error must paint a popup");

        handler.raise_error_from_supplied("surface lock failed", true);
        let second = paint_handler_frame(&mut handler);
        assert!(
            first != second,
            "distinct supplied strings must paint distinct boot ink"
        );

        handler.raise_error_from_supplied("", true);
        let empty = paint_handler_frame(&mut handler);
        assert!(
            first != empty && second != empty,
            "supplied text must differ from an empty-message popup"
        );
        drop(handler);
        server.join().unwrap();
    }

    /// #1119 Tier 3. seam: no production caller reaches the induced
    /// failure hook; it stands in for the missing fatal-error caller.
    /// The code map and the window redraw paint path are real.
    /// Archives absent -> skip cleanly.
    #[test]
    fn live_mapped_error_code_paints_the_pinned_text_over_the_boot_frame() {
        if !archives_present() {
            println!("SKIP live_mapped_error_code_paints_the_pinned_text_over_the_boot_frame: missing install-root interface archive");
            return;
        }
        let (mut handler, server) = boot_error_leg();
        let before = paint_handler_frame(&mut handler);
        let decision = handler
            .raise_error_from_code(0x8876_0091, true)
            .expect("a nonzero code stages a popup");
        assert_eq!(
            decision,
            ErrorPopup::ShowMessage("The pixel format was invalid as specified.".to_owned())
        );
        let after = paint_handler_frame(&mut handler);
        assert!(after != before, "the mapped code must change boot pixels");

        handler.dismiss_error_popup();
        handler
            .raise_error_from_code(0xDEAD_BEEF, true)
            .expect("an unmapped code stages the fallback text");
        let fallback_frame = paint_handler_frame(&mut handler);
        assert!(
            after != fallback_frame,
            "the pinned message must differ from the fallback ink"
        );
        drop(handler);
        server.join().unwrap();
    }

    /// #1119 Tier 3. seam: no production caller reaches the induced
    /// failure hook; code zero takes the exe's silent arm before paint.
    /// Archives absent -> skip cleanly.
    // Evidence: docs/pins/input-msg.md:337 (0x5a36d0 shows the box only for a nonzero code).
    #[test]
    fn live_zero_error_code_leaves_the_boot_frame_unchanged() {
        if !archives_present() {
            println!("SKIP live_zero_error_code_leaves_the_boot_frame_unchanged: missing install-root interface archive");
            return;
        }
        let (mut handler, server) = boot_error_leg();
        let before = paint_handler_frame(&mut handler);
        assert_eq!(handler.raise_error_from_code(0, true), None);
        let after = paint_handler_frame(&mut handler);
        assert!(after == before, "code zero must stay silent");
        drop(handler);
        server.join().unwrap();
    }

    /// #1120 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg -> dismiss_splash -> apply_cursor_mode
    ///   -> custom_cursor_arm / cursor_mode_face.
    /// seam: no winit cursor handle exists; the mode-to-arm decision
    /// is the whole behavior Tier 4 must confirm on a pointer.
    /// Archives absent -> skip cleanly.
    #[test]
    fn live_cursor_request_applies_the_persisted_mode_to_the_pointer_arm() {
        if !archives_present() {
            println!("SKIP live_cursor_request_applies_the_persisted_mode_to_the_pointer_arm: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);

        // Exe `0x431f70` (`ev_fe536f87d582ad172b4bcc3dea5da1607209865c34a21a6de3cb7ec677cb3e9f`,
        // `ev_90c58a3318f5346b0d760e4c8c836b527ad84aa9b77d54757a5981d8cefe1987`):
        // raw 0 -> `+0x24 == 0` SetCursor(NULL) software-cursor branch;
        // raw 1 -> `+0x24 != 0` SetCursor handle 1/2 branch.
        let raw_one = OptionsSettings::load_text("[CURSOR]\nMouse_Cursor=1\n");
        assert_eq!(raw_one.mouse_cursor(), MouseCursorMode::Windows);
        let raw_zero = OptionsSettings::load_text("[CURSOR]\nMouse_Cursor=0\n");
        assert_eq!(raw_zero.mouse_cursor(), MouseCursorMode::Image);
        assert_eq!(
            apply_cursor_mode(1, false, 1, raw_zero.mouse_cursor()).arm,
            CustomCursorArm::FirstHandle
        );
        assert_eq!(
            apply_cursor_mode(0, false, 1, raw_one.mouse_cursor()).arm,
            CustomCursorArm::Hide
        );
        assert_eq!(session.screen(), Screen::Planet);

        finish(session, gateway.server);
    }

    /// #1121 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg -> dismiss_splash -> window_close_disposition
    ///   -> winit `CloseRequested` -> `event_loop.exit`.
    /// seam: the close arm has no headless event-loop instance; the
    /// extracted decision is the one the winit arm calls.
    /// Archives absent -> skip cleanly.
    #[test]
    fn live_window_close_takes_the_boot_session_to_the_exit_decision() {
        if !archives_present() {
            println!("SKIP live_window_close_takes_the_boot_session_to_the_exit_decision: missing install-root interface archive");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);
        assert_eq!(session.screen(), Screen::Planet);
        assert_eq!(window_close_disposition(), QuitDisposition::ExitLoop);
        finish(session, gateway.server);
    }

    /// Boot the real gateway path with live art already staged, so the
    /// Messenger sheet rects come from the installed `.bnd`, not a test
    /// literal. Archives absent -> each leg skips cleanly.
    fn boot_messenger_control_leg() -> (OnlineSession, crate::live_leg_support::LiveLegGateway) {
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_prestaged_art(gateway.port, false);
        dismiss_splash(&mut session);
        (session, gateway)
    }

    /// Our UI-event opener is a client-side stand-in: the exe mount is
    /// unpinned (ADR-0012), so no exe event word is claimed here.
    fn open_control_sheet(session: &mut OnlineSession, sheet: MessengerControlSheet) {
        assert_eq!(
            session
                .game_mut()
                .stage_native_web_ui_event(sheet.ui_event(), EXE_SCENE_ROOM),
            None,
            "the client-side opener stages no web sheet"
        );
    }

    /// Press a control by its staged code through the real snapshot
    /// path. The rect comes from the sheet's parsed placements.
    fn click_staged_control(session: &mut OnlineSession, sheet: MessengerControlSheet, code: u32) {
        let (x, y) = {
            let placements = session
                .game_mut()
                .messenger_sheet_placements(sheet.staged_geometry());
            let (origin_x, origin_y) = dialog_origin(placements);
            let placed = placements
                .iter()
                .find(|placed| placed.code == code)
                .unwrap_or_else(|| panic!("no staged rect for {code:#x}"));
            // Several staged rects overlap; find a point where this
            // code actually wins the same hit test the router uses.
            let left = placed.rect.x + origin_x;
            let top = placed.rect.y + origin_y;
            let right = left + placed.rect.w as i32;
            let bottom = top + placed.rect.h as i32;
            (left..right)
                .flat_map(|x| (top..bottom).map(move |y| (x, y)))
                .find(|(x, y)| session.game_mut().messenger_control_code_at(*x, *y) == Some(code))
                .unwrap_or_else(|| panic!("staged rect for {code:#x} never wins the hit test"))
        };
        session.ingest_snapshot(&InputSnapshot::click_at(x, y));
    }

    /// #1206 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg_with_prestaged_art -> dismiss_splash
    ///   -> stage_native_web_ui_event -> stage_messenger_control_ui_event
    ///   -> InputSnapshot -> OnlineSession::ingest_snapshot
    ///   -> ScreenGame::ingest_snapshot -> ScreenGame::click_dispatch
    ///   -> ScreenGame::press_messenger_control_at
    ///   -> ScreenGame::press_messenger_control_code
    ///   -> messenger_control_dispatch::dispatch_and_apply
    ///   -> main_chrome::action_for.
    /// seam: the sheet opener is ours (exe mount OPEN, ADR-0012); the
    /// boot, staged rect, pointer intake and painted frame are live.
    /// Archives absent -> skip cleanly.
    #[test]
    fn live_messenger_control_main_chrome_tab_switch_from_boot() {
        if !archives_present() {
            println!("SKIP live_messenger_control_main_chrome_tab_switch_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_messenger_control_leg();
        open_control_sheet(&mut session, MessengerControlSheet::Main);
        let before = paint_frame(&mut session);
        click_staged_control(&mut session, MessengerControlSheet::Main, 0x8620_B029);
        let after = paint_frame(&mut session);
        assert_eq!(session.game_mut().messenger_control_state().chat_tab(), 2);
        assert_ne!(before, after, "the chat tab must repaint the boot frame");
        assert_eq!(session.screen(), Screen::Planet);
        finish(session, gateway.server);
    }

    /// #1206 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg_with_prestaged_art -> dismiss_splash
    ///   -> stage_native_web_ui_event -> InputSnapshot
    ///   -> OnlineSession::ingest_snapshot -> ScreenGame::click_dispatch
    ///   -> ScreenGame::press_messenger_control_code
    ///   -> messenger_control_dispatch::dispatch_and_apply
    ///   -> friend_rows::action_for.
    /// seam: the sheet opener is ours (exe mount OPEN, ADR-0012).
    /// Archives absent -> skip cleanly.
    #[test]
    fn live_messenger_control_friend_row_select_from_boot() {
        if !archives_present() {
            println!("SKIP live_messenger_control_friend_row_select_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_messenger_control_leg();
        open_control_sheet(&mut session, MessengerControlSheet::Main);
        session
            .game_mut()
            .stage_messenger_control_state(MessengerControlInputs {
                matching_friend: Some(2),
                ..MessengerControlInputs::default()
            });
        let before = paint_frame(&mut session);
        click_staged_control(&mut session, MessengerControlSheet::Main, 0x8604_1003);
        let after = paint_frame(&mut session);
        assert_eq!(session.game_mut().messenger_control_state().chat_tab(), 2);
        assert_ne!(before, after, "the friend face must repaint the tab strip");
        finish(session, gateway.server);
    }

    /// #1206 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg_with_prestaged_art -> dismiss_splash
    ///   -> stage_native_web_ui_event -> InputSnapshot
    ///   -> OnlineSession::ingest_snapshot -> ScreenGame::click_dispatch
    ///   -> ScreenGame::press_messenger_control_code
    ///   -> messenger_control_dispatch::dispatch_and_apply
    ///   -> note_rows::action_for.
    /// seam: the sheet opener is ours (exe mount OPEN, ADR-0012).
    /// Archives absent -> skip cleanly.
    #[test]
    fn live_messenger_control_note_row_event_from_boot() {
        if !archives_present() {
            println!("SKIP live_messenger_control_note_row_event_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_messenger_control_leg();
        open_control_sheet(&mut session, MessengerControlSheet::Main);
        session
            .game_mut()
            .stage_messenger_control_state(MessengerControlInputs {
                note_tab: true,
                ..MessengerControlInputs::default()
            });
        let before = paint_frame(&mut session);
        click_staged_control(&mut session, MessengerControlSheet::Main, 0x8604_2014);
        let after = paint_frame(&mut session);
        assert_eq!(
            session
                .game_mut()
                .messenger_control_state()
                .last_event_code(),
            Some(0x35),
            "note row 2 posts parent event 0x35"
        );
        assert_eq!(
            session
                .game_mut()
                .messenger_control_state()
                .last_note_argument(),
            Some(2),
            "note row 2 passes row 2 + page 0 * 8 as the event data"
        );
        assert_ne!(before, after, "the note event must repaint the boot frame");
        finish(session, gateway.server);
    }

    /// #1206 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg_with_prestaged_art -> dismiss_splash
    ///   -> stage_native_web_ui_event -> InputSnapshot
    ///   -> OnlineSession::ingest_snapshot -> ScreenGame::click_dispatch
    ///   -> ScreenGame::press_messenger_control_code
    ///   -> messenger_control_dispatch::dispatch_and_apply
    ///   -> note_dialog::action_for.
    /// seam: the sheet opener is ours (exe mount OPEN, ADR-0012).
    /// Archives absent -> skip cleanly.
    #[test]
    fn live_messenger_control_note_dialog_close_from_boot() {
        if !archives_present() {
            println!("SKIP live_messenger_control_note_dialog_close_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_messenger_control_leg();
        open_control_sheet(&mut session, MessengerControlSheet::Note);
        let before = paint_frame(&mut session);
        click_staged_control(&mut session, MessengerControlSheet::Note, 0x8920_0002);
        let after = paint_frame(&mut session);
        assert_eq!(
            session.game_mut().messenger_control_state().last_event(),
            Some(SheetEvent::new(100, 0))
        );
        assert_ne!(before, after, "the note close must repaint the boot frame");
        finish(session, gateway.server);
    }

    /// #1206 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg_with_prestaged_art -> dismiss_splash
    ///   -> stage_native_web_ui_event
    ///   -> ScreenGame::press_messenger_control_code
    ///   -> messenger_control_dispatch::dispatch_and_apply
    ///   -> whisper::action_for -> close 100 + parent event (0xf, 1)
    ///   -> FUN_00490870(9, 0x11, 1) lights WHISPER and sets mode 3.
    /// Fresh batch `ev_223bf1082c76b3ba4e0c80675065b3f159331f7bbe8fbe90bf7ea6ed01d545f9`
    /// (`FUN_00457970` gate, close 100, `FUN_00457bc0` user-list select,
    /// parent `0xf`), forwarder/handler batch
    /// `ev_9c0a5522d180e65263022eda151fac0676355d1fe24d72c4d083f18566108f73`
    /// (`FUN_0048c2f0` task push; `FUN_00490870` `0x11`/1 lights
    /// `0x13201011` and writes mode 3; `0x11`/0 lights ALL and mode 0),
    /// peer getter batch
    /// `ev_a2dd0382279e98a04e9f40969e440b9bd3915e8c2cae6a6548f306ea2847173d`
    /// (`FUN_00457600` returns the selected peer name from the `0x10c`-stride
    /// user-list vector; `FUN_00492960` reads mode word `+0x78`). The
    /// sheet is a peer picker: no wire frame. The shell's 2017 frame is
    /// sent later by the Room chat edit Enter arm (2012/2017 choice), not
    /// by this sheet. seam: the sheet opener/form are the shell stand-in
    /// (ADR-0012); the boot, pointer press and wire-quiet check are live.
    /// Archives absent -> skip cleanly.
    #[test]
    fn live_messenger_control_whisper_ok_stages_the_room_target_without_a_wire_frame_from_boot() {
        if !archives_present() {
            println!("SKIP live_messenger_control_whisper_ok_stages_the_room_target_without_a_wire_frame_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_messenger_control_leg();
        open_control_sheet(&mut session, MessengerControlSheet::Whisper);
        session
            .game_mut()
            .stage_messenger_control_state(MessengerControlInputs {
                recipient: "네임".to_owned(),
                ..MessengerControlInputs::default()
            });
        let effect = session
            .game_mut()
            .press_messenger_control_code(0x2920_0004, MessengerControlHit::Basic);
        assert!(effect.is_some(), "OK must answer the staged code");
        assert_eq!(
            session.game_mut().web_whisper_target(),
            Some("네임"),
            "OK stages the typed recipient as the room whisper peer"
        );
        assert_eq!(
            session.game_mut().room_chat_tab(),
            o2jam_shell::screens::game::RoomChatTab::Whisper,
            "the parent 0xf subtype 1 event lights WHISPER and sets mode 3"
        );
        assert!(
            session
                .game_mut()
                .press_messenger_control_code(0x2920_0004, MessengerControlHit::Basic)
                .is_none(),
            "OK posts close 100 and closes the picker"
        );
        paint_frame(&mut session);
        for _ in 0..10 {
            assert!(
                !observed(&gateway.reports).iter().any(|(id, _)| *id == 2017),
                "the whisper peer picker must not post a 2017 frame"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        finish(session, gateway.server);
    }

    /// #1206 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg_with_prestaged_art -> dismiss_splash
    ///   -> stage_native_web_ui_event
    ///   -> ScreenGame::press_messenger_control_code
    ///   -> messenger_control_dispatch::dispatch_and_apply
    ///   -> emotion::action_for.
    /// seam: the emotion sheet has no staged exe rect; its opener is
    /// ours, the boot and painted frame are live. Archives absent -> skip.
    #[test]
    fn live_messenger_control_emotion_page_wrap_from_boot() {
        if !archives_present() {
            println!("SKIP live_messenger_control_emotion_page_wrap_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_messenger_control_leg();
        open_control_sheet(&mut session, MessengerControlSheet::Emotion);
        let before = paint_frame(&mut session);
        assert!(session
            .game_mut()
            .press_messenger_control_code(0x2B20_0003, MessengerControlHit::Basic)
            .is_some());
        let after = paint_frame(&mut session);
        assert_eq!(
            session.game_mut().messenger_control_state().emotion_page(),
            9
        );
        assert_ne!(before, after, "the pager must repaint the boot frame");
        finish(session, gateway.server);
    }

    /// #1206 Tier 3. Live caller chain:
    ///   main.rs::run_play -> connect::connect_and_login_with_transport
    ///   -> boot_live_leg_with_prestaged_art -> dismiss_splash
    ///   -> stage_native_web_ui_event
    ///   -> ScreenGame::stage_messenger_control_state
    ///   -> ScreenGame::press_messenger_control_code
    ///   -> messenger_control_dispatch::dispatch_and_apply
    ///   -> nickname::action_for.
    /// seam: the nickname sheet has no staged exe rect; its opener and
    /// candidate are ours, the boot and painted frame are live.
    /// Archives absent -> skip cleanly.
    #[test]
    fn live_messenger_control_nickname_post_from_boot() {
        if !archives_present() {
            println!("SKIP live_messenger_control_nickname_post_from_boot: missing install-root interface archive");
            return;
        }
        let (mut session, gateway) = boot_messenger_control_leg();
        open_control_sheet(&mut session, MessengerControlSheet::Nickname);
        session
            .game_mut()
            .stage_messenger_control_state(MessengerControlInputs {
                nickname: o2jam_shell::screens::messenger_controls::nickname::NicknameRequest {
                    candidate: b"abc123".to_vec(),
                    current: b"OTHER".to_vec(),
                    max_len: 12,
                    ..Default::default()
                },
                ..MessengerControlInputs::default()
            });
        let before = paint_frame(&mut session);
        assert!(session
            .game_mut()
            .press_messenger_control_code(0x2E20_0004, MessengerControlHit::Basic)
            .is_some());
        let after = paint_frame(&mut session);
        assert_eq!(
            session.game_mut().messenger_control_state().nickname_post(),
            Some(0x13A8)
        );
        assert_ne!(before, after, "the nickname post must repaint the frame");
        finish(session, gateway.server);
    }
}
