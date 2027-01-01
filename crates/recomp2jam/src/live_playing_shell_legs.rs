//! Tier 3 live-path legs for the Playing shell family (#1033-#1036,
//! #1051-#1068). Boot and paint helpers come from
//! `crate::live_leg_support` (#926). Every leg returns early when the
//! installed archives are absent (CI has no game data, #0a3ba).

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use o2jam_audio::{PcmSamples, RecordingBackend, SceneBgmRecorder, RESULT_WORKER_SLOT};
    use o2jam_game::Judgement;
    use o2jam_net::play::SetRoomMusic;
    use o2jam_render::{near_xrgb, Rgb555Image, NATIVE_HEIGHT, NATIVE_WIDTH};
    use o2jam_shell::playing::{PlaySkin, SkinSprite};
    use o2jam_shell::screens::paint::LoadingStatus;
    use o2jam_shell::Screen;

    use crate::live_leg_support::*;
    use crate::session::OnlineSession;

    /// Walk the boot session through the state table into the armed
    /// Loading gate. The gateway's quiet timer can expire while an
    /// unattended leg stages archives, so scene transitions stay on
    /// the shell seam; input-driven walks belong to live_input_legs.
    fn walk_to_playing(session: &mut OnlineSession) {
        for screen in [
            Screen::Channel,
            Screen::Room,
            Screen::Waiting,
            Screen::Loading,
        ] {
            assert!(session.game_mut().enter_screen(screen), "{screen:?} entry");
        }
        session.game_mut().set_selected_music(SetRoomMusic {
            music_id: 757,
            difficulty: 1,
            speed: 1,
        });
        session.game_mut().set_loading_status(LoadingStatus {
            progress: 1.0,
            title: "First".to_owned(),
            artist: "Band".to_owned(),
        });
        assert!(
            session.game_mut().loading_gate_ready(),
            "the live shell must arm the song clock"
        );
        assert!(session.game_mut().enter_screen(Screen::Playing));
        assert_eq!(session.screen(), Screen::Playing, "the loaded gate opened");
    }

    /// Boot into Result with the null recording sink: the scene bank
    /// is the same one `attach_initial_audio` stages in `run_online`.
    fn boot_to_result_with_recorder() -> (OnlineSession, LiveLegGateway, SceneBgmRecorder) {
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        let recorder = SceneBgmRecorder::new();
        session.game_mut().with_audio(
            Box::new(RecordingBackend::new(recorder.clone())),
            HashMap::new(),
        );
        session
            .game_mut()
            .stage_scene_bgm(crate::load_scene_bgm_bank());
        walk_to_playing(&mut session);
        assert!(session.game_mut().enter_screen(Screen::Result));
        (session, gateway, recorder)
    }

    fn marker_sprite(word: u16) -> SkinSprite {
        solid_sprite(10, 10, word)
    }

    fn solid_sprite(w: usize, h: usize, word: u16) -> SkinSprite {
        SkinSprite::new(
            Rgb555Image {
                w,
                h,
                words: vec![word; w * h],
            },
            0,
        )
    }

    fn paint_at_frame(session: &mut OnlineSession, now_ms: u64) -> Vec<u32> {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits a frame index");
        let height = usize::try_from(NATIVE_HEIGHT).expect("native height fits a frame index");
        let mut buffer = vec![0u32; width * height];
        session.game_mut().paint_at(
            &mut o2jam_render::Frame {
                buf: &mut buffer,
                w: width,
                h: height,
            },
            now_ms,
        );
        buffer
    }

    /// CONFIRMED: Planet cue 9 loop and Loading/Playing silence come
    /// from the scene-cue table (`docs/audio-cue-entry-stop-statics.md`,
    /// `Screen::bgm_cue`); this test never enters Result and does not
    /// read `FUN_004c1b90` (that Result cue belongs to row 17).
    #[test]
    // Tier 3 live chain: `main.rs::run_online` ->
    // `connect::connect_and_login_with_transport` ->
    // `boot_live_leg_with_art` -> `attach_initial_audio` ->
    // `ScreenGame::enter_screen` -> `Screen::bgm_cue` ->
    // `SceneBgm::cue`. The backend's own cue index remains OPEN; this
    // leg reads the shell's latched record from the live boot.
    // Archives absent -> skip cleanly (CI has no game data).
    fn live_playing_shell_scene_cues_replace_the_active_record_from_boot() {
        if !archives_present() {
            println!("SKIP live_playing_shell_scene_cues_replace_the_active_record_from_boot: install archives absent");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        // Same null-sink bank attach as `main.rs::run_online`, with
        // audio contained for an unattended leg (#979fb).
        session.attach_initial_audio(false);
        assert_eq!(
            session
                .game_mut()
                .scene_bgm_selection()
                .map(|cue| cue.record),
            Some(9),
            "the Planet entry must latch the pinned BGM record"
        );
        walk_to_playing(&mut session);
        assert_eq!(
            session.game_mut().scene_bgm_selection(),
            None,
            "Playing replaces the active cue with silence"
        );
        paint(&mut session);
        finish(session, gateway.server);
    }

    /// CONFIRMED: the Note_Click event 100 is posted only for a Cool/Good
    /// hold head: payload bit 25 set and bit 24 clear (`FUN_0056e170`
    /// case 1 Cool branch 0x56e550 and Good branch 0x56e6cf gate
    /// `0x3000000 == 0x2000000`, fresh `ev_5bc4842d…`, `ev_72ad92f7…`,
    /// `ev_14ac3e61…`); `FUN_004ec700` case 100 calls
    /// `FUN_0042f400(0,0x1e,0,0)` = 30 ms interval (`ev_c214880a…`,
    /// `ev_470a9933…`, `ev_db1f3d1a…`). Plain taps paint no burst; the
    /// shell steps the staged burst at `HIT_BURST_FRAME_MS` (`0x1e`).
    #[test]
    // Tier 3 live chain: `main.rs::run_online` -> live boot ->
    // `ScreenGame::enter_screen(Playing)` -> `ScreenGame::set_play_skin`
    // -> `ScreenGame::paint_at` -> `LivePlay::paint` -> staged frame
    // selection. No real key or display: the clock is explicit and
    // the backend stays null (audio containment).
    // Archives absent -> skip cleanly (CI has no game data).
    fn live_playing_shell_flash_frames_change_across_paint_at_from_boot() {
        if !archives_present() {
            println!("SKIP live_playing_shell_flash_frames_change_across_paint_at_from_boot: install archives absent");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        session.attach_initial_audio(false);
        walk_to_playing(&mut session);
        // One chart note and a two-frame synthetic burst: a strike at
        // 1000 ms arms the flash, then the explicit clock selects the
        // second staged frame at 1050 ms. A plain tap paints no burst
        // (payload bit 25 clear); a hold head does (bit 25 set, bit 24
        // clear; ev_5bc4842d…).
        session
            .game_mut()
            .load_chart_holds(vec![(3, 1_000, 1_010, 0)]);
        session.game_mut().set_play_skin(
            PlaySkin::default().with_hit_bursts(vec![marker_sprite(0x7C00), marker_sprite(0x001F)]),
        );
        session.game_mut().strike_at(3, 1000);
        let first = paint_at_frame(&mut session, 1000);
        let second = paint_at_frame(&mut session, 1050);
        const FIRST_INK: u32 = 0x00FF_0000;
        const SECOND_INK: u32 = 0x0000_00FF;
        assert!(
            count_colour(&first, FIRST_INK) > 0,
            "the 1000 ms frame must carry the first burst marker (0x7C00)"
        );
        assert_eq!(
            count_colour(&first, SECOND_INK),
            0,
            "the second burst marker must not paint at 1000 ms"
        );
        assert!(
            count_colour(&second, SECOND_INK) > 0,
            "the 1050 ms frame must carry the second burst marker (0x001F) at 30 ms per step"
        );
        assert_eq!(
            count_colour(&second, FIRST_INK),
            0,
            "the first burst marker must be gone at 1050 ms"
        );
        assert_ne!(
            first, second,
            "the painted Playing frame must follow the explicit clock"
        );
        paint(&mut session);
        finish(session, gateway.server);
    }

    /// CONFIRMED: code 9 sink case 9 calls only `FUN_005703f0`
    /// (`ev_14ac3e61…`); no Note_Click event 100. Event 100 is posted
    /// only for a Cool/Good hold head: payload bit 25 set, bit 24 clear
    /// (`FUN_0056e170` case 1 Cool 0x56e550 / Good 0x56e6cf gate
    /// `0x3000000 == 0x2000000`; `ev_5bc4842d…`, `ev_72ad92f7…`), and
    /// `FUN_004ec700` case 100 calls `FUN_0042f400(0,0x1e,0,0)`
    /// (`ev_c214880a…`, `ev_db1f3d1a…`).
    #[test]
    // Tier 3 live chain: `main.rs::run_online` -> live boot ->
    // `ScreenGame::enter_screen(Playing)` -> `ScreenGame::strike_at`
    // -> `LivePlay::strike_lane` -> judge code-9 arm -> sink case 9
    // `FUN_005703f0`; the empty press has a note in another lane, so
    // no head is judged and no Note_Click burst may paint. Archives
    // absent -> skip cleanly (CI has no game data).
    fn live_empty_lane_press_paints_no_code_nine_burst_from_boot() {
        if !archives_present() {
            println!("SKIP live_empty_lane_press_paints_no_code_nine_burst_from_boot: install archives absent");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        session.attach_initial_audio(false);
        walk_to_playing(&mut session);
        session.game_mut().load_chart(vec![(3, 1_000, 0)]);
        session
            .game_mut()
            .set_play_skin(PlaySkin::default().with_hit_bursts(vec![marker_sprite(0x7C1F)]));

        // Literal expected side: the marker word 0x7C1F is magenta, a
        // value production never paints. Compare at the same clock so
        // only the press can change the count.
        const BURST_INK: u32 = 0x00FF_00FF;
        let before = count_colour(&paint_at_frame(&mut session, 1_000), BURST_INK);
        session.game_mut().strike_at(5, 1_000);
        let after = count_colour(&paint_at_frame(&mut session, 1_000), BURST_INK);
        assert_eq!(
            after, before,
            "code 9 posts no Note_Click event, so no burst may paint ({before} -> {after})"
        );
        paint(&mut session);
        finish(session, gateway.server);
    }

    /// CONFIRMED: key-up reads only `+0x864[lane]`, rates `flags&0xf0==0`
    /// with the 7/19/26 ms windows and clears the cursor (`FUN_00576540`,
    /// `ev_e2571dda…`).
    #[test]
    // Tier 3 live chain: `main.rs::run_online` -> live boot ->
    // `ScreenGame::enter_screen(Playing)` -> `ScreenGame::strike_at`
    // (head) -> `ScreenGame::release_at` -> `LivePlay::release_lane` ->
    // `LivePlay::judge_armed_tail` -> `LivePlay::paint` -> staged
    // judgement word, then a second `strike_at` -> `strike_lane`.
    // The key-up branch reads only `+0x864[lane]` (file `0x1765cd`/
    // `0x1765e4`); the tap at 1500 ms must still rate on the next
    // key-down. Archives absent -> skip cleanly.
    fn live_keyup_rates_only_the_armed_tail_and_keeps_the_next_head_from_boot() {
        if !archives_present() {
            println!("SKIP live_keyup_rates_only_the_armed_tail_and_keeps_the_next_head_from_boot: install archives absent");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        session.attach_initial_audio(false);
        walk_to_playing(&mut session);
        session
            .game_mut()
            .load_chart_holds(vec![(3, 1_000, 2_000, 7), (3, 1_500, 1_500, 7)]);
        session.game_mut().set_play_skin(
            PlaySkin::default()
                .with_judgement_word(Judgement::Cool, marker_sprite(0x7C1F))
                .with_judgement_word(Judgement::Miss, marker_sprite(0x03FF)),
        );
        session.game_mut().strike_at(3, 1_000);

        // Literal expected sides: marker words 0x03FF and 0x7C1F are
        // cyan and magenta, colours production never paints.
        const MISS_INK: u32 = 0x0000_FFFF;
        const COOL_INK: u32 = 0x00FF_00FF;
        let before = paint_at_frame(&mut session, 1_490);
        let miss_before = count_colour(&before, MISS_INK);
        session.game_mut().release_at(3, 1_490);
        let released = paint_at_frame(&mut session, 1_490);
        assert!(
            count_colour(&released, MISS_INK) > miss_before,
            "the armed tail must rate Miss at 1490 ms"
        );

        // A key-up that also walked the lane would have judged this
        // tap already; the next key-down would then have no record to
        // rate and would leave the Miss word on screen.
        let cool_before = count_colour(&released, COOL_INK);
        session.game_mut().strike_at(3, 1_500);
        let struck = paint_at_frame(&mut session, 1_500);
        assert!(
            count_colour(&struck, COOL_INK) > cool_before,
            "the tap must survive key-up and rate on the next key-down"
        );
        paint(&mut session);
        finish(session, gateway.server);
    }

    /// Tier 3 live chain: `main.rs::run_online` ->
    /// `connect::connect_and_login_with_transport` ->
    /// `boot_live_leg_with_art` -> `ScreenGame::stage_scene_bgm` ->
    /// `ScreenGame::enter_screen(Screen::Result)` -> `Screen::bgm_cue`
    /// -> `SceneBgm::cue(0x13, once)` ->
    /// `AudioBackend::set_scene_bgm`. The recording backend is a null
    /// sink: no output device opens. Archives absent -> skip cleanly.
    /// CONFIRMED: Result cue 0x13 once (`FUN_004c1b90`, `ev_c214880a…`).
    #[test]
    fn live_result_cue_delivers_decoded_bg_result_to_the_recording_backend_from_boot() {
        if !archives_present() {
            println!("SKIP live_result_cue_delivers_decoded_bg_result_to_the_recording_backend_from_boot: install archives absent");
            return;
        }
        let expected = crate::expected_result_cue_pcm().expect("bgResult decodes from the install");
        let (mut session, gateway, recorder) = boot_to_result_with_recorder();
        let captures = recorder.captures();
        assert_eq!(
            captures.len(),
            6,
            "the walk cues Planet, Room, Waiting, silence, Playing silence, then Result"
        );
        let result_cue = &captures[5];
        assert_eq!(
            result_cue.pcm().map(PcmSamples::content_hash),
            Some(expected.content_hash()),
            "the backend receives the decoded bgResult PCM"
        );
        assert!(!result_cue.repeat(), "the exe pushes loop 0 for Result");
        assert_eq!(
            session
                .game_mut()
                .scene_bgm_selection()
                .map(|cue| (cue.record, cue.repeat)),
            Some((RESULT_WORKER_SLOT, false))
        );
        paint(&mut session);
        finish(session, gateway.server);
    }

    /// Count one exact ink colour inside a test-owned native box.
    /// The box is the exe's combo layout origin (file `0x528e20`,
    /// `ev_03aa0c52…`) written as a literal, so the assertion does not
    /// read the layout constant the production painter uses.
    fn count_colour(frame: &[u32], colour: u32) -> usize {
        frame.iter().filter(|&&pixel| pixel == colour).count()
    }

    fn count_colour_in_box(frame: &[u32], box_rect: (i32, i32, i32, i32), colour: u32) -> usize {
        let width = usize::try_from(NATIVE_WIDTH).expect("native width fits usize");
        let (left, top, right, bottom) = box_rect;
        (top..bottom)
            .flat_map(|row| (left..right).map(move |column| (row, column)))
            .filter(|(row, column)| {
                let (Ok(row), Ok(column)) = (usize::try_from(*row), usize::try_from(*column))
                else {
                    return false;
                };
                frame
                    .get(row * width + column)
                    .is_some_and(|pixel| near_xrgb(*pixel, colour))
            })
            .count()
    }

    /// CONFIRMED: combo clears on Miss/Bad; Normal Miss drains 40
    /// (scorer `FUN_00570510` Miss arm, `ev_230ecfb0…`, life switch
    /// `FUN_00570f90`). The colour probes are the shell's no-archive
    /// fallback painter, not exe art (exe life band is painted whole).
    #[test]
    // Tier 3 live chain: `main.rs::run_online` ->
    // `connect::connect_and_login_with_transport` -> `boot_live_leg_with_art`
    // -> `ScreenGame::enter_screen(Playing)` -> `ScreenGame::strike_at`
    // -> `LivePlay::strike_lane` / `advance_to` -> `Score::apply_rated`
    // -> `AvatarScene::paint_life_bar` and `LivePlay::paint_combo_digits`.
    // The two judge outcomes are driven through the live boot, and the
    // frame is read at the pinned gauge and combo ink boxes. Archives
    // absent -> skip cleanly (CI has no game data).
    fn live_judge_outcomes_repaint_life_gauge_and_break_combo_from_boot() {
        if !archives_present() {
            println!("SKIP live_judge_outcomes_repaint_life_gauge_and_break_combo_from_boot: install archives absent");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        session.attach_initial_audio(false);
        walk_to_playing(&mut session);
        // Procedural digits keep the test's expected colour independent
        // of the staged font; the painter still runs through the boot.
        session.game_mut().set_play_skin(PlaySkin::default());
        session
            .game_mut()
            .load_chart(vec![(3, 1_000, 0), (4, 1_000, 0), (5, 1_000, 0)]);
        session.game_mut().strike_at(3, 1_000);
        session.game_mut().strike_at(4, 1_000);
        let hit = paint_at_frame(&mut session, 1_000);

        // Life-gauge interior (393,217) and top row (392,216) plus the
        // exe combo layout box are literal probes; they are not read
        // from AvatarLayout or the production combo origin helper.
        const GAUGE_FULL: usize = 217 * NATIVE_WIDTH as usize + 393;
        const GAUGE_TOP: usize = 216 * NATIVE_WIDTH as usize + 392;
        const COMBO_BOX: (i32, i32, i32, i32) = (89, 60, 130, 90);
        const FULL_GAUGE: u32 = 0x00FF_B510;
        const EMPTY_GAUGE: u32 = 0x0030_1010;
        const DIGIT_INK: u32 = 0x00FF_FF40;
        assert_eq!(hit[GAUGE_FULL], FULL_GAUGE, "two Cool hits fill the gauge");
        let hit_digits = count_colour_in_box(&hit, COMBO_BOX, DIGIT_INK);
        assert!(hit_digits > 0, "the two-hit combo must ink the digit box");

        // The third note passes the 25 ms bad window; rating its Miss
        // drains Normal life by 40 and resets the combo to zero.
        let miss = paint_at_frame(&mut session, 1_026);
        assert_eq!(
            miss[GAUGE_TOP], EMPTY_GAUGE,
            "the Miss must drain the gauge top row"
        );
        let miss_digits = count_colour_in_box(&miss, COMBO_BOX, DIGIT_INK);
        assert_eq!(miss_digits, 0, "the Miss must clear the combo figure");
        paint(&mut session);
        finish(session, gateway.server);
    }

    /// Tier 3 live chain: `main.rs::run_online` -> live boot ->
    /// `ScreenGame::enter_screen(Playing)` -> `ScreenGame::strike_at` ->
    /// `LivePlay::rate` -> `LivePlay::paint_judgement_word` ->
    /// `PlaySkin::judgement_word`. The marker bodies make the tier
    /// choice observable at the exe-pinned word centre; they replace
    /// the real staged art only in this test. Archives absent -> skip.
    /// OPEN DEVIATION: the probe centre (126,368) is capture-pinned
    /// (#843); the tier selection and mode-0 persistence are exe-static
    /// (`FUN_004deec0`, `FUN_0042f400`, `FUN_0042f040`, `ev_e2571dda…`).
    /// next evidence step: trace the judgement word control rect setter.
    #[test]
    fn live_judgement_word_inks_the_pinned_centre_with_the_rated_tier_from_boot() {
        if !archives_present() {
            println!("SKIP live_judgement_word_inks_the_pinned_centre_with_the_rated_tier_from_boot: install archives absent");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        session.attach_initial_audio(false);
        walk_to_playing(&mut session);
        session
            .game_mut()
            .load_chart(vec![(3, 1_000, 0), (4, 1_020, 0)]);
        // `load_chart` rebuilds `LivePlay`, so stage the markers after it.
        session.game_mut().set_play_skin(
            PlaySkin::default()
                .with_judgement_word(Judgement::Cool, marker_sprite(0x7C00))
                .with_judgement_word(Judgement::Miss, marker_sprite(0x001F)),
        );
        session.game_mut().strike_at(3, 1_000);

        // Literal probe: the paired MISS frame's word centre (126,368),
        // not the helper that supplies the painter's own anchor.
        const WORD_CENTRE: usize = 368 * NATIVE_WIDTH as usize + 126;
        const COOL_INK: u32 = 0x00FF_0000;
        const MISS_INK: u32 = 0x0000_00FF;
        let cool = paint_at_frame(&mut session, 1_000);
        assert_eq!(cool[WORD_CENTRE], COOL_INK, "Cool must ink the word centre");
        // The second note expires past the Bad window: Miss replaces
        // the previous tier at the same screen position.
        let miss = paint_at_frame(&mut session, 1_050);
        assert_eq!(miss[WORD_CENTRE], MISS_INK, "Miss must replace Cool ink");
        paint(&mut session);
        finish(session, gateway.server);
    }

    /// Tier 3 live chain: `main.rs::run_online` -> live boot ->
    /// `ScreenGame::enter_screen(Playing)` -> `ScreenGame::load_chart` ->
    /// `ScreenGame::strike_at` -> `LivePlay::rate` ->
    /// `LivePlay::paint_action_layers` -> `LivePlay::paint_judgement_word`.
    /// The real `Note_Miss1.ojt` body is 128x128; 7.55 halves that sprite
    /// (`FUN_004deec0` VA `0x4deec0`, image scale at file `0xde4c1`,
    /// `FUN_0042ea30` VA `0x42ea30`; evidence
    /// `ev_e7b6a2f61a5617af3fe2dd8f241c3af76c59509c62854996c8da94805df3e5cd`),
    /// so a note outside the half-size quad keeps its ink. Markers replace
    /// the two bodies only:
    /// a solid 128x128 word and a solid lane-3 note head. Archives absent
    /// -> skip cleanly.
    /// OPEN DEVIATION: half-scale 0.5 is exe-static (`FUN_004deec0`
    /// type-3 arm, `ev_e2571dda…`), but the word centre (126,368) is
    /// capture-pinned. next evidence step: trace the word control rect.
    #[test]
    fn live_judgement_word_leaves_note_ink_outside_the_half_size_word() {
        if !archives_present() {
            println!("SKIP live_judgement_word_leaves_note_ink_outside_the_half_size_word: install archives absent");
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, false));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        session.attach_initial_audio(false);
        walk_to_playing(&mut session);
        session
            .game_mut()
            .load_chart(vec![(2, 1_000, 0), (2, 1_501, 0)]);
        // `load_chart` rebuilds `LivePlay`, so stage the markers after it.
        let word = solid_sprite(128, 128, 0x7C00);
        session.game_mut().set_play_skin(
            PlaySkin::default()
                .with_judgement_word(Judgement::Cool, word.clone())
                .with_judgement_word(Judgement::Good, word.clone())
                .with_judgement_word(Judgement::Bad, word.clone())
                .with_judgement_word(Judgement::Miss, word)
                .with_note_head(2, solid_sprite(10, 10, 0x03E0)),
        );
        session.game_mut().strike_at(2, 1_000);

        const WORD_CENTRE: usize = 368 * NATIVE_WIDTH as usize + 126;
        // Lane 3's 10 px head spans x64..73 at this row. The full-size
        // 128x128 word spans x62..189; the exe's half-size quad starts
        // at x94, so x68 is a probe that only survives with the scale.
        const NOTE_OUTSIDE_SCALED_WORD: usize = 368 * NATIVE_WIDTH as usize + 68;
        const WORD_INK: u32 = 0x00FF_0000;
        const NOTE_INK: u32 = 0x0000_FF00;
        let frame = paint_at_frame(&mut session, 1_000);
        assert_eq!(
            frame[WORD_CENTRE], WORD_INK,
            "the rated word must ink its pinned centre"
        );
        assert_eq!(
            frame[NOTE_OUTSIDE_SCALED_WORD], NOTE_INK,
            "the note must ink outside the exe's half-size judgement word"
        );
        paint(&mut session);
        finish(session, gateway.server);
    }

    /// Tier 3 live chain: same boot and cue path as the Result guard,
    /// then `ScreenGame::enter_screen(Screen::Room)` -> `Screen::bgm_cue`
    /// -> `SceneBgm::cue(3, loop)` -> a second
    /// `AudioBackend::set_scene_bgm` with different PCM.
    /// Archives absent -> skip cleanly.
    /// CONFIRMED: Result cue 0x13 once (`FUN_004c1b90`, `ev_c214880a…`)
    /// then Room cue 3 loop (`docs/audio-cue-entry-stop-statics.md`).
    #[test]
    fn live_next_scene_cue_replaces_the_recorded_result_track_from_boot() {
        if !archives_present() {
            println!("SKIP live_next_scene_cue_replaces_the_recorded_result_track_from_boot: install archives absent");
            return;
        }
        let (mut session, gateway, recorder) = boot_to_result_with_recorder();
        let result_cue = recorder.captures().pop().expect("Result cued once");
        assert!(session.game_mut().enter_screen(Screen::Room));
        let captures = recorder.captures();
        assert_eq!(captures.len(), 7, "Room replaces the Result cue");
        let replacement = &captures[6];
        assert_ne!(
            replacement.pcm().map(PcmSamples::content_hash),
            result_cue.pcm().map(PcmSamples::content_hash),
            "the replacement carries a different track"
        );
        assert!(replacement.repeat(), "Room loops its own record");
        paint(&mut session);
        finish(session, gateway.server);
    }
}
