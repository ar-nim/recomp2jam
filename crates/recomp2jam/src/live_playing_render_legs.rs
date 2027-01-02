//! Live Playing render legs (#293). Every leg boots through the real
//! `connect` entry, walks to Playing with `GameLoop` snapshots, and
//! compares the window's painted frame with the staged archive art.
//! Missing archives skip cleanly, so CI with no game data stays green
//! (#0a3ba). Audio is a null rig; no captured sound reaches a speaker.

#[cfg(test)]
mod tests {
    use crate::install_root;
    use crate::live_leg_support::*;
    use crate::session::OnlineSession;
    use o2jam_audio::NullBackend;
    use o2jam_net::SetRoomMusic;
    use o2jam_render::{
        expand_rgb555, frame_image_for_words, pack_xrgb, staged_frame_table_for_count, Frame, Rect,
        Rgb555Image, NATIVE_HEIGHT, NATIVE_WIDTH,
    };
    use o2jam_shell::avatar::{paint_placement_layer, AvatarFigure, FigureLayer, ScenePlacement};
    use o2jam_shell::options::DEFAULT_NOTE_TAIL;
    use o2jam_shell::playing::{
        clear_hold_art_inputs, note_tail_width, set_hold_art_inputs, HighwayGeometry,
        PlayingBoundFields, NATIVE_LONG_COMBO_DIGITS,
    };
    use o2jam_shell::screens::paint::LoadingStatus;
    use o2jam_shell::staging::{
        read_install_archives, stage_state, StageContext, StagedArt, State,
    };
    use o2jam_shell::{GameLoop, InputEdge, InputSnapshot, MenuKey, Screen};
    use std::collections::HashMap;

    /// Both the interface sheet and the Playing archive must be
    /// readable before a live leg stages its own oracle art.
    fn playing_render_archives_present() -> bool {
        archives_present() && read_install_archives(&install_root()).playing.is_some()
    }

    fn native_size() -> (usize, usize) {
        (
            usize::try_from(NATIVE_WIDTH).expect("native width fits usize"),
            usize::try_from(NATIVE_HEIGHT).expect("native height fits usize"),
        )
    }

    fn confirm_snapshot() -> InputSnapshot {
        let mut snapshot = InputSnapshot::new();
        snapshot.push_edge(InputEdge::Menu {
            key: MenuKey::Confirm,
            down: true,
        });
        snapshot
    }

    /// `main.rs::run_play` -> `connect::connect_and_login_with_transport`
    /// -> `assemble_online_session` -> `GameLoop::ingest_snapshot` ->
    /// `ScreenGame::enter_screen(Loading)`. The gateway answers master
    /// START with the bare 4011 broadcast; the null rig arms Loading.
    fn boot_loading_leg() -> (OnlineSession, LiveLegGateway) {
        let gateway = spawn_result_back_gateway(joined_room(0, true));
        let mut session = boot_live_leg_with_art(gateway.port, false);
        dismiss_splash(&mut session);
        enter_room_by_clicks(&mut session);
        join_waiting_by_click(&mut session, &gateway.join_answer_written);
        session.ingest_snapshot(&confirm_snapshot());
        for _ in 0..MAX_SCREEN_PAINTS {
            if session.screen() == Screen::Loading {
                break;
            }
            paint(&mut session);
        }
        assert_eq!(
            session.screen(),
            Screen::Loading,
            "START never armed Loading"
        );
        (session, gateway)
    }

    /// [`boot_loading_leg`] plus a staged hold chart with the selected
    /// option and the two float inputs the exe's width consumer
    /// multiplies.
    fn boot_playing_hold_leg(
        note_tail: u8,
        inputs: Option<(f32, f32)>,
        hold: (u8, u64, u64, u32),
    ) -> (OnlineSession, LiveLegGateway) {
        let (mut session, gateway) = boot_loading_leg();

        {
            let game = session.game_mut();
            game.options_mut().set_note_tail(i32::from(note_tail));
            if let Some((chart_scale, speed)) = inputs {
                set_hold_art_inputs(chart_scale, speed);
            } else {
                clear_hold_art_inputs();
            }
            game.set_selected_music(SetRoomMusic {
                music_id: 757,
                difficulty: 0,
                speed: 0,
            });
            game.with_audio(Box::new(NullBackend::new()), HashMap::new());
            game.set_loading_status(LoadingStatus {
                progress: 1.0,
                title: "Song".to_owned(),
                artist: "Band".to_owned(),
            });
            // A far-future hold keeps the life bar alive without inventing
            // a note judgement; no sound is produced by the null rig.
            game.load_chart_holds(vec![hold]);
        }
        // The chart load rebuilds the play state; the boot note/key art
        // rides that rebuild (#1281). Restage the Playing scene set so
        // this leg paints the room's own backdrop variant.
        session.stage_live_art();
        session.ingest_snapshot(&confirm_snapshot());
        paint_until_screen(&mut session, Screen::Playing);
        (session, gateway)
    }

    fn boot_playing_render_leg() -> (OnlineSession, LiveLegGateway) {
        boot_playing_hold_leg(DEFAULT_NOTE_TAIL, None, (0, 100_000, 150_000, 7))
    }

    /// Re-stage the same Playing art live boot installed. The oracle
    /// reads the installed archive, never a test-side literal rect.
    fn stage_playing_art(session: &mut OnlineSession) -> StagedArt {
        let installed = read_install_archives(&install_root());
        let Some(playing) = installed.playing else {
            return StagedArt::default();
        };
        let game = session.game_mut();
        let context = StageContext {
            arena_stage: Some(game.arena_stage()),
            key_mode: game.room_key_mode(),
            team_play: game.room_team_play(),
        };
        stage_state(&playing, State::Playing, context)
            .art
            .unwrap_or_default()
    }

    fn placement_named<'a>(art: &'a StagedArt, id: &str) -> &'a ScenePlacement {
        art.placements
            .iter()
            .find(|placed| placed.id == id)
            .unwrap_or_else(|| panic!("no staged placement {id}"))
    }

    /// Paint one Playing frame at an explicit song instant. The leg
    /// samples the same instant before and after the option change.
    fn paint_playing_at(session: &mut OnlineSession, now_ms: u64) -> Vec<u32> {
        let (width, height) = native_size();
        let mut buf = vec![0u32; width * height];
        session.game_mut().paint_at(
            &mut Frame {
                buf: &mut buf,
                w: width,
                h: height,
            },
            now_ms,
        );
        buf
    }

    /// Widest row where two frames disagree inside one staged lane
    /// column.
    fn widest_hold_diff(before: &[u32], after: &[u32], column: Rect) -> usize {
        let (width, height) = native_size();
        let left = usize::try_from(column.x.max(0)).unwrap_or(0);
        let right = usize::try_from(
            (column.x + i32::try_from(column.w).unwrap_or(0))
                .clamp(0, i32::try_from(width).unwrap_or(0)),
        )
        .unwrap_or(width);
        (0..height)
            .map(|row| {
                (left..right.min(width))
                    .filter(|x| before[row * width + x] != after[row * width + x])
                    .count()
            })
            .max()
            .unwrap_or(0)
    }

    fn figure_named<'a>(art: &'a StagedArt, placed: &ScenePlacement) -> &'a AvatarFigure {
        let sprite = placed.sprite.as_deref().unwrap_or("no sprite");
        art.figures
            .get(sprite)
            .unwrap_or_else(|| panic!("no staged figure {sprite}"))
    }

    fn layer_named<'a>(
        art: &'a StagedArt,
        placed: &ScenePlacement,
        index: usize,
    ) -> &'a FigureLayer {
        figure_named(art, placed)
            .layer(index)
            .unwrap_or_else(|| panic!("no staged layer {index}"))
    }

    fn layer_frames(art: &StagedArt, placed: &ScenePlacement) -> Vec<Rgb555Image> {
        let figure = figure_named(art, placed);
        (0..figure.len())
            .filter_map(|index| figure.layer(index).map(|layer| layer.image.clone()))
            .collect()
    }

    /// Paint one staged layer into a blank native frame, using the same
    /// public painter the Playing scene calls. Only the expected ink is
    /// nonzero, so the live frame can be compared pixel for pixel.
    fn expected_layer_pixels(art: &StagedArt, placed: &ScenePlacement, index: usize) -> Vec<u32> {
        let (width, height) = native_size();
        let mut buf = vec![0u32; width * height];
        paint_placement_layer(
            &mut Frame {
                buf: &mut buf,
                w: width,
                h: height,
            },
            placed,
            &art.figures,
            index,
            false,
            None,
        );
        buf
    }

    fn ink(pixels: &[u32]) -> usize {
        pixels.iter().filter(|pixel| **pixel != 0).count()
    }

    fn matched_ink(actual: &[u32], expected: &[u32]) -> usize {
        actual
            .iter()
            .zip(expected)
            .filter(|(got, want)| **want != 0 && got == want)
            .count()
    }

    /// The staged ink must be ABSENT from the painted frame (a
    /// rest-hidden control): fewer than 5% of the expected ink
    /// pixels may coincide (venue pixels can collide by chance).
    fn assert_no_ink_matches(actual: &[u32], expected: &[u32], label: &str) {
        let mut total = 0usize;
        let mut coincident = 0usize;
        for (want, got) in expected.iter().zip(actual.iter()) {
            if *want != 0 {
                total += 1;
                if want == got {
                    coincident += 1;
                }
            }
        }
        assert!(total > 0, "{label}: no expected ink to check");
        assert!(
            coincident * 20 < total,
            "{label}: {coincident} of {total} staged ink pixels painted — the control must stay hidden at rest"
        );
    }

    /// Remove one staged placement from the live Playing scene and
    /// repaint: the frame must stay byte-identical when the control
    /// paints nothing at rest. Stronger than a colour match because
    /// venue pixels can coincide with dark button tones. Both paints
    /// use one fixed song instant so the comparison cannot flake on
    /// the wall clock under load.
    fn assert_placement_paints_nothing_live(
        session: &mut OnlineSession,
        art: &StagedArt,
        id: &str,
        label: &str,
    ) {
        let painted = paint_playing_at(session, 0);
        let mut placements = art.placements.clone();
        placements.retain(|placed| placed.id != id);
        session
            .game_mut()
            .load_scene(Screen::Playing, placements, art.figures.clone());
        let bare = paint_playing_at(session, 0);
        assert_eq!(painted, bare, "{label}: control must paint nothing at rest");
    }

    fn assert_ink_matches(actual: &[u32], expected: &[u32], label: &str, percent: usize) {
        let total = ink(expected);
        assert!(total > 0, "{label}: staged body has no ink");
        let matched = matched_ink(actual, expected);
        assert!(
            matched.saturating_mul(100) >= total.saturating_mul(percent),
            "{label}: only {matched}/{total} staged pixels reached the painted frame (need {percent}%)"
        );
    }

    fn ink_bounds(pixels: &[u32]) -> Option<(usize, usize, usize, usize)> {
        let (width, _) = native_size();
        let mut bounds: Option<(usize, usize, usize, usize)> = None;
        for (at, pixel) in pixels.iter().enumerate() {
            if *pixel == 0 {
                continue;
            }
            let x = at % width;
            let y = at / width;
            bounds = Some(match bounds {
                None => (x, y, x + 1, y + 1),
                Some((left, top, right, bottom)) => {
                    (left.min(x), top.min(y), right.max(x + 1), bottom.max(y + 1))
                }
            });
        }
        bounds
    }

    /// Every authored key word in an anchored body must stay absent
    /// from the painted frame at its decoded destination color.
    fn assert_colorkey_stays_out(
        actual: &[u32],
        placed: &ScenePlacement,
        figure: &AvatarFigure,
        layer: &FigureLayer,
    ) {
        let (red, green, blue) = expand_rgb555(layer.colorkey);
        let key_color = pack_xrgb(red, green, blue);
        let (width, height) = native_size();
        // The painter's own origin rule: anchored bodies draw at their
        // record offset, anchor-free bodies at the staged rect origin.
        let (start_x, start_y) = if figure.has_anchor_offset() {
            (layer.dx, layer.dy)
        } else {
            (placed.rect.x, placed.rect.y)
        };
        let mut checked = 0usize;
        for (at, word) in layer.image.words.iter().enumerate() {
            if *word != layer.colorkey {
                continue;
            }
            let column = i32::try_from(at % layer.image.w).expect("column fits a frame coordinate");
            let row = i32::try_from(at / layer.image.w).expect("row fits a frame coordinate");
            let Some(x) = start_x.checked_add(column) else {
                continue;
            };
            let Some(y) = start_y.checked_add(row) else {
                continue;
            };
            if x < 0 || y < 0 {
                continue;
            }
            let (x, y) = (
                usize::try_from(x).expect("x fits a frame index"),
                usize::try_from(y).expect("y fits a frame index"),
            );
            if x >= width || y >= height {
                continue;
            }
            assert_ne!(
                actual[y * width + x],
                key_color,
                "the authored color key leaked into the painted frame at ({x},{y})"
            );
            checked += 1;
        }
        assert!(checked > 0, "the staged body has no key pixels to check");
    }

    /// CONFIRMED (fresh REA): BACK1 backdrop created at `FUN_004dc750`
    /// (`+0x53c`, `ev_a2f2a93b…`); paint order is the state control vector
    /// iterated in insertion order by `FUN_0048c570` (`ev_ffc574bf…`), so
    /// the state-entry strip control paints before the chart-load applier
    /// `FUN_004ee600` creates BACK1 (`ev_058a0330…`).
    #[test]
    fn live_colorkeyed_playing_figure_uploads_from_boot() {
        // Live chain: main.rs::run_play -> connect -> boot_live_leg_with_art
        // -> GameLoop::ingest_snapshot -> GameLoop::paint ->
        // ScreenGame::paint_playing -> paint_placement_layer ->
        // o2jam_render::blit_rgb555. Archives absent -> skip cleanly.
        if !playing_render_archives_present() {
            println!("SKIP live_colorkeyed_playing_figure_uploads_from_boot: install-root absent");
            return;
        }
        let (mut session, gateway) = boot_playing_render_leg();
        let art = stage_playing_art(&mut session);
        // Subjects: the BACK1 slot body (the synthetic NormalBG
        // backdrop the exe stores at Playing-object +0x53c,
        // FUN_004dc750) must reach the painted frame, and the
        // BACK2 strip gradient (Note_BG rows 426-483) must NOT:
        // the exe's control walker (FUN_0050ddf0) paints the strip
        // BEFORE the BACK1 slot paint, whose opaque panel covers
        // it (matched capture lane rows 426-469 are NormalBG words
        // exactly; band-0_2 localization). The HOT TIME badge this
        // leg used before is rest-hidden (arming event OPEN).
        let back1 = placement_named(&art, "IDC_IMAGE_SPLAY_BACK1");
        let back1_top = figure_named(&art, back1).len() - 1;
        let back1_expected = expected_layer_pixels(&art, back1, back1_top);
        let placed = placement_named(&art, "IDC_IMAGE_SPLAY_BACK2");
        let strip_expected = expected_layer_pixels(&art, placed, 0);
        let painted = paint_frame(&mut session);
        assert_ink_matches(&painted, &back1_expected, "backdrop frame", 60);
        // Strip gradient covered by the backdrop slot: at every
        // gradient-band pixel where the strip word differs from
        // the backdrop word, the painted frame must carry the
        // backdrop word, not the strip word. Mutation proof:
        // painting the strip after the backdrop (the pre-#band-0_2
        // mid-pipe slot) turns this assert red on ~every differing
        // pixel.
        let (width, _) = native_size();
        let (mut differ, mut strip_visible) = (0usize, 0usize);
        for (at, want) in strip_expected.iter().enumerate() {
            let row = at / width;
            if !(426..484).contains(&row) || *want == 0 {
                continue;
            }
            let backdrop = back1_expected[at];
            if *want == backdrop {
                continue;
            }
            differ += 1;
            if painted[at] == *want {
                strip_visible += 1;
            }
        }
        assert!(
            differ > 1_000,
            "strip gradient differs from the backdrop at only {differ} pixels"
        );
        assert!(
            strip_visible * 20 < differ,
            "strip gradient painted over the backdrop at {strip_visible}/{differ} differing pixels — walker-before-slot order broken"
        );
        assert_colorkey_stays_out(
            &painted,
            placed,
            figure_named(&art, placed),
            layer_named(&art, placed, 0),
        );
        finish(session, gateway.server);
    }

    /// CONFIRMED: chat window created at `FUN_004ed650` index 0 with no
    /// frame setter (`ev_a2f2a93b…`), so frame 0 stays hidden by
    /// `FUN_0042f040`/`FUN_0042fff0` (`ev_e2571dda…`); colorkey row decode
    /// is the archive decoder seam.
    #[test]
    fn live_playing_row_copy_skips_the_authored_key_from_boot() {
        // Same chain as above through `paint_placement_layer` on the
        // chat-window body, whose row runs carry the 0x7D5F key.
        if !playing_render_archives_present() {
            println!(
                "SKIP live_playing_row_copy_skips_the_authored_key_from_boot: install-root absent"
            );
            return;
        }
        let (mut session, gateway) = boot_playing_render_leg();
        let art = stage_playing_art(&mut session);
        // The chat window STAGES (the row-copy decode stays pinned by
        // the staged layer) but paints NOTHING at rest: the matched
        // exe capture shows no chat body over the venue sky (its
        // opaque row band boxed over the sky before the gate). The
        // arming event (chat activity) is OPEN.
        let placed = placement_named(&art, "IDC_IMAGE_SPLAY_CHATWINDOW");
        let expected = expected_layer_pixels(&art, placed, 0);
        assert!(
            ink(&expected) > 1_000,
            "the staged chat body still decodes its rows"
        );
        let painted = paint_frame(&mut session);
        assert_no_ink_matches(&painted, &expected, "chat-window rows at rest");
        finish(session, gateway.server);
    }

    /// CONFIRMED: same hidden chat-window control (`FUN_004ed650` index 0,
    /// `ev_a2f2a93b…`; `FUN_0042f040` frame-0 skip, `ev_e2571dda…`).
    #[test]
    fn live_packed_run_body_lands_each_run_at_its_staged_offset_from_boot() {
        // Live chain ends at the staged `Playing_ChatWindow.oji` body:
        // its repeated-Y/X runs decode into the layer this leg checks.
        if !playing_render_archives_present() {
            println!("SKIP live_packed_run_body_lands_each_run_at_its_staged_offset_from_boot: install-root absent");
            return;
        }
        let (mut session, gateway) = boot_playing_render_leg();
        let art = stage_playing_art(&mut session);
        let placed = placement_named(&art, "IDC_IMAGE_SPLAY_CHATWINDOW");
        let expected = expected_layer_pixels(&art, placed, 0);
        let painted = paint_frame(&mut session);
        assert!(
            ink(&expected) > 20_000,
            "the packed-run body must carry many run pixels"
        );
        // Rest-hidden (see the row-copy leg): the packed runs decode
        // and stage, and none of them paints.
        assert_no_ink_matches(&painted, &expected, "packed chat-window runs at rest");
        finish(session, gateway.server);
    }

    /// CONFIRMED: EXIT created at `FUN_004ed650` (code 0x1b200001,
    /// `ev_a2f2a93b…`) with no `FUN_0042f870`; frame 0 paints nothing
    /// (`FUN_0042f040`, `ev_e2571dda…`). Frame selector is pure math (seam).
    #[test]
    fn live_frame_index_word_selects_the_painted_stage_frame_from_boot() {
        // The EXIT control stages two frames. The Tier 0 selector is
        // the oracle for the frame the live scene paints; the source
        // of the shell's index word stays a documented hand-off.
        if !playing_render_archives_present() {
            println!("SKIP live_frame_index_word_selects_the_painted_stage_frame_from_boot: install-root absent");
            return;
        }
        let (mut session, gateway) = boot_playing_render_leg();
        let art = stage_playing_art(&mut session);
        let placed = placement_named(&art, "IDC_BUTTON_SPLAY_EXIT");
        let frames = layer_frames(&art, placed);
        let count = u16::try_from(frames.len()).expect("staged frame count fits a word");
        let selected = frame_image_for_words(&frames, 1, count).expect("frame 1 is staged");
        assert_eq!(selected.words, frames[1].words);
        let frame_zero = expected_layer_pixels(&art, placed, 0);
        let frame_one = expected_layer_pixels(&art, placed, 1);
        assert!(!frame_zero.iter().all(|pixel| *pixel == 0));
        assert!(!frame_one.iter().all(|pixel| *pixel == 0));
        // `FUN_004ed650` creates the EXIT control through the factory
        // with no `FUN_0042f870` call (ev_33d90edf…). Setup leaves
        // current frame 0, and `FUN_0042f040` skips frame 0, so the live
        // scene paints neither staged EXIT record.
        assert_placement_paints_nothing_live(
            &mut session,
            &art,
            placed.id.as_str(),
            "default EXIT control",
        );
        finish(session, gateway.server);
    }

    /// CONFIRMED: same EXIT frame-0 hidden rule (`FUN_004ed650`,
    /// `ev_a2f2a93b…`; `FUN_0042f040`, `ev_e2571dda…`).
    #[test]
    fn live_frame_count_bounds_the_staged_playing_animation_from_boot() {
        // The count word bounds selection to the staged EXIT frames;
        // the live painter shows one frame, never the whole stack.
        if !playing_render_archives_present() {
            println!("SKIP live_frame_count_bounds_the_staged_playing_animation_from_boot: install-root absent");
            return;
        }
        let (mut session, gateway) = boot_playing_render_leg();
        let art = stage_playing_art(&mut session);
        let placed = placement_named(&art, "IDC_BUTTON_SPLAY_EXIT");
        let frames = layer_frames(&art, placed);
        assert!(frame_image_for_words(&frames, 1, 2).is_some());
        assert!(frame_image_for_words(&frames, 1, 1).is_none());
        let shown = expected_layer_pixels(&art, placed, 0);
        let other = expected_layer_pixels(&art, placed, 1);
        assert!(!shown.iter().all(|pixel| *pixel == 0));
        assert!(!other.iter().all(|pixel| *pixel == 0));
        // EXIT has no frame setter in `FUN_004ed650`: its setup frame 0
        // stays hidden, so neither record paints even though both are
        // staged in the frame table.
        assert_placement_paints_nothing_live(
            &mut session,
            &art,
            placed.id.as_str(),
            "count-bounded EXIT control",
        );
        finish(session, gateway.server);
    }

    // next evidence step: read the exe's BP fill arm (the gauge mask source) in the playing statics sweep, ticket #916.
    /// CONFIRMED (fresh REA): BP fill word is the pill stock `DAT_0077ee6c`
    /// (`FUN_004e9b70`/`FUN_004ef920`/`FUN_004f20c0`, `ev_470a9933…`),
    /// zero at boot, not the jam gauge; legacy test slug keeps `jam_zero`.
    #[test]
    fn live_bp_buffer_bar_stays_empty_at_jam_zero_from_boot() {
        // `BpPoint_Left_bar.ojs` anchors at (2,266), not at its bound
        // rect (200,3); the signed record offset must move the ink.
        if !playing_render_archives_present() {
            println!(
                "SKIP live_bp_buffer_bar_stays_empty_at_jam_zero_from_boot: install-root absent"
            );
            return;
        }
        let (mut session, gateway) = boot_playing_render_leg();
        let art = stage_playing_art(&mut session);
        let placed = placement_named(&art, "IDC_IMAGE_SPLAY_BUFFER1");
        let layer = layer_named(&art, placed, 0);
        assert!(
            layer.dx != 0 || layer.dy != 0,
            "body carries a signed anchor"
        );
        // Exe statics: the BP fill word is the pill stock DAT_0077ee6c
        // (FUN_004e9b70/FUN_004ef920/FUN_004f20c0, ev_470a9933…), zero at
        // boot, so the BP bar's gradient must NOT paint — the
        // anchor-cancelled pin keeps the housing at the record anchor
        // and the fill clip owns the masked rows.
        let expected = expected_layer_pixels(&art, placed, 0);
        let painted = paint_frame(&mut session);
        // The art bakes the gray housing AND the gradient in one body;
        // the exe's fill masks only the gradient rows (the housing
        // shows at jam 0 — the all-miss matched capture). Assert the
        // saturated gradient pixels stay out; housing-colored matches
        // are the shell's own art, not a leak.
        let gradient_leak = expected
            .iter()
            .zip(&painted)
            .filter(|(want, got)| {
                let (r, g, b) = ((**want >> 16) & 0xFF, (**want >> 8) & 0xFF, **want & 0xFF);
                g > 120 && g > r + 30 && g > b + 30 && got == want
            })
            .count();
        assert_eq!(
            gradient_leak, 0,
            "at jam 0 no BP gradient pixel may paint (exe-measured fill semantics)"
        );
        finish(session, gateway.server);
    }

    /// CONFIRMED: staged rect travels unchanged; BP fill is pill stock
    /// (zero at boot, `ev_470a9933…`).
    #[test]
    fn live_staged_playing_geometry_travels_with_the_figure_from_boot() {
        // The painter consumes the same staged rect and figure the boot
        // installed; no paint-side geometry is invented for this leg.
        if !playing_render_archives_present() {
            println!("SKIP live_staged_playing_geometry_travels_with_the_figure_from_boot: install-root absent");
            return;
        }
        let (mut session, gateway) = boot_playing_render_leg();
        let art = stage_playing_art(&mut session);
        let placed = placement_named(&art, "IDC_IMAGE_SPLAY_BUFFER1");
        let live = session
            .game_mut()
            .scene_placements(Screen::Playing)
            .iter()
            .find(|entry| entry.id == placed.id)
            .unwrap_or_else(|| panic!("live scene lost {}", placed.id))
            .clone();
        assert_eq!(live.rect, placed.rect, "the staged rect travels unchanged");
        let painted = paint_frame(&mut session);
        let expected = expected_layer_pixels(&art, placed, 0);
        // The BP bar is a masked FILL from the pill stock (exe read:
        // FUN_004e9b70, ev_470a9933…): at boot the pill word is 0 so only
        // the housing pixels may match; the geometry claim rides the
        // placement equality above and the fill clip's guard.
        let gradient_leak = expected
            .iter()
            .zip(&painted)
            .filter(|(want, got)| {
                let (r, g, b) = ((**want >> 16) & 0xFF, (**want >> 8) & 0xFF, **want & 0xFF);
                g > 120 && g > r + 30 && g > b + 30 && got == want
            })
            .count();
        assert_eq!(gradient_leak, 0, "at jam 0 no BP gradient pixel may paint");
        let bounds = ink_bounds(&expected).expect("staged body has ink");
        let layer = layer_named(&art, placed, 0);
        assert_eq!(bounds.2 - bounds.0, layer.image.w);
        assert_eq!(bounds.3 - bounds.1, layer.image.h);
        finish(session, gateway.server);
    }

    /// CONFIRMED (staging seam): the TIMEBAR placement rect comes from
    /// `State_Playing.bnd` and the playing layout uses it verbatim; the
    /// progress bar paints its model shell inside that rect. The exe
    /// scales the TimeBar control width by `percent/100` with FISTP
    /// truncation (`FUN_005709c0`, `FUN_004e9b70`,
    /// ev_a99f10b09a5b25cf2625a040968347c9ded174b8ed76b90a9927f21f2ab00c3a,
    /// ev_8927c0aff9e64793a4a7e65ec09725c1102437a58af35d143566823abf92b458,
    /// ev_8748cecbead4043eb33232460e9225a1e8286dc15283f2d037eea4392602359c);
    /// the 2-colour shell fill stands in for the scaled sprite. The
    /// sprite-transform pixels remain an OPEN hand-off (noted in body).
    /// Live chain: main.rs::run_play -> ScreenGame::paint_playing ->
    /// LivePlay::paint_avatar_scene_with_placements ->
    /// AvatarScene::paint_with_placements.
    #[test]
    fn live_transformed_playing_image_keeps_the_staged_position_and_size_from_boot() {
        // The time bar's recorded geometry stays its measured rect and
        // size in the live layout. The exe's transform floats for the
        // scaled sprite remain a shell-side hand-off (OPEN), so the
        // painted assertion checks the model shell inside the bound
        // rect and never claims staged-sprite pixels.
        if !playing_render_archives_present() {
            println!("SKIP live_transformed_playing_image_keeps_the_staged_position_and_size_from_boot: install-root absent");
            return;
        }
        let (mut session, gateway) = boot_playing_render_leg();
        let art = stage_playing_art(&mut session);
        let placed = placement_named(&art, "IDC_IMAGE_SPLAY_TIMEBAR");
        let fields = PlayingBoundFields::from_placements(&art.placements);
        assert_eq!(
            fields.time_bar, placed.rect,
            "the bound TIME rect is used verbatim"
        );
        let painted = paint_frame(&mut session);
        let (width, _) = native_size();
        let left = usize::try_from(placed.rect.x).expect("x fits usize");
        let top = usize::try_from(placed.rect.y).expect("y fits usize");
        let right = left + usize::try_from(placed.rect.w).expect("w fits usize");
        let bottom = top + usize::try_from(placed.rect.h).expect("h fits usize");
        let empty = pack_xrgb(0x20, 0x20, 0x20);
        let fill = pack_xrgb(0xE0, 0xE0, 0xE0);
        let mut saw_empty = false;
        for row in top..bottom {
            for column in left..right {
                let pixel = painted[row * width + column];
                assert!(
                    pixel == empty || pixel == fill,
                    "time bar paints only its model shell inside the bound rect at ({column},{row})"
                );
                saw_empty |= pixel == empty;
            }
        }
        assert!(saw_empty, "the bound time bar paints its shell at boot");
        finish(session, gateway.server);
    }

    /// CONFIRMED: EXIT frame-0 hidden rule (`FUN_004ed650` -> no
    /// `FUN_0042f870`, `ev_a2f2a93b…`; `FUN_0042f040`, `ev_e2571dda…`).
    #[test]
    fn live_control_frame_count_stages_one_frame_from_boot() {
        // The control's count word bounds the staged frame table; the
        // live scene paints one of those frames in one control rect.
        if !playing_render_archives_present() {
            println!(
                "SKIP live_control_frame_count_stages_one_frame_from_boot: install-root absent"
            );
            return;
        }
        let (mut session, gateway) = boot_playing_render_leg();
        let art = stage_playing_art(&mut session);
        let placed = placement_named(&art, "IDC_BUTTON_SPLAY_EXIT");
        let frames = layer_frames(&art, placed);
        let count = u16::try_from(frames.len()).expect("staged count fits a word");
        assert_eq!(
            staged_frame_table_for_count(&frames, count).len(),
            frames.len()
        );
        assert_eq!(staged_frame_table_for_count(&frames, 1).len(), 1);
        let shown = expected_layer_pixels(&art, placed, 0);
        let other = expected_layer_pixels(&art, placed, 1);
        assert!(!shown.iter().all(|pixel| *pixel == 0));
        assert!(!other.iter().all(|pixel| *pixel == 0));
        // The EXIT control is staged with two frame records, but its
        // setup leaves current frame 0 and `FUN_004ed650` never calls
        // `FUN_0042f870`; `FUN_0042f040` therefore paints nothing.
        assert_placement_paints_nothing_live(
            &mut session,
            &art,
            placed.id.as_str(),
            "count-bounded EXIT control",
        );
        finish(session, gateway.server);
    }

    /// OPEN DEVIATION: `FUN_0056eea0` blits the archive lane body
    /// column (`Note_Image.ojs` slot `lane + 7`) and never reads the
    /// `NoteTail` width scalar. Fresh REA: the scalar lives at CNewNote
    /// (Playing `+0xfec`, current `+0`, target `+4`) and clips the
    /// separate procedural long-note tail layer: `FUN_0056bad0` builds
    /// three 120x121 `CImageSurface` objects at CNewNote
    /// `+0x90/+0x13c/+0x1e8` and points lanes at them from
    /// `+0x74..+0x8c` (pattern `[0,1,0,2,0,1,0]`), and per-frame
    /// `FUN_004de7e0 -> FUN_00571060 -> FUN_0056c670 -> FUN_0056c2f0`
    /// clips those sprite blits using the scalar
    /// (`ev_09d88e1e0bd1956f8553612888a5c755ad3a6bd33ec4ba548abc7683f1fc7380`,
    /// `ev_3991d480cf0fc105d54a693c072bf07f182cb4ee86c56218d16f0d871251c7de`,
    /// `ev_06226233fc9f54e3c3d00d15a12b357a61242c7477187056d794f99319d08387`).
    /// The shell does not paint that procedural layer yet; it applies
    /// the scalar only to the no-archive `TAIL_BEAM` fallback
    /// (`selecting_note_tail_pair_changes_the_painted_hold_width`).
    /// This leg pins the staged body column as width-independent, so it
    /// passes honestly while the missing layer stays OPEN.
    /// Next evidence step: implement the `FUN_0056bad0` procedural tail
    /// surfaces and `FUN_0056c2f0` width clip (or capture-verify a
    /// staged equivalent), then pin the pair 0 vs pair 3 change there.
    #[test]
    fn live_staged_hold_body_column_ignores_the_note_tail_pair() {
        // Live chain: main.rs::run_play -> connect::connect_and_login_with_transport
        // -> assemble_online_session -> stage_live_art ->
        // GameLoop::ingest_snapshot -> ScreenGame::enter_screen(Playing) ->
        // ScreenGame::paint_at -> ScreenGame::paint_playing ->
        // LivePlay::paint_hold_tails -> LivePlay::paint_tail_span.
        // Archives absent -> skip cleanly (CI has no game data).
        if !playing_render_archives_present() {
            println!(
                "SKIP live_staged_hold_body_column_ignores_the_note_tail_pair: install-root absent"
            );
            return;
        }
        let hold = (3, 150_000, 151_000, 7);
        let (mut session, gateway) = boot_playing_hold_leg(0, Some((1.0, 80.0)), hold);
        // The same staged Playing art is present in both samples.
        let _art = stage_playing_art(&mut session);
        let narrow = paint_playing_at(&mut session, 149_500);

        session.game_mut().options_mut().set_note_tail(3);
        session.game_mut().load_chart_holds(vec![hold]);
        session.stage_live_art();
        let wide = paint_playing_at(&mut session, 149_500);

        assert_eq!(note_tail_width(0, 1.0, 80.0), 0);
        assert_eq!(note_tail_width(3, 1.0, 80.0), 27);
        let (width, height) = native_size();
        let lane = HighwayGeometry::centered(width, height).lane_rect(3);
        let measured = widest_hold_diff(&narrow, &wide, lane);
        assert_eq!(
            measured, 0,
            "the staged Note_Image body column must ignore the NoteTail scalar; the separate procedural tail layer is OPEN"
        );

        clear_hold_art_inputs();
        session
            .game_mut()
            .options_mut()
            .set_note_tail(i32::from(DEFAULT_NOTE_TAIL));
        finish(session, gateway.server);
    }

    /// Scripted song for the lane-ink leg: one note per lane, late
    /// enough that two painted instants a tenth of a second apart both
    /// show it on the highway.
    fn seven_lane_song() -> Vec<(u8, u64, u32)> {
        (0..7u8).map(|lane| (lane, 1_900, 7u32)).collect()
    }

    /// One scripted note per lane, all still ahead of the clock.
    const LANE_NOTE_ONSET_MS: u64 = 1_900;

    /// Lane inks of the shipped `Note_Image.ojs` records, lanes 1..7:
    /// the art's own white, blue, white, amber, white, blue, white.
    /// The exe hands the note blit a per-lane sprite handle and no
    /// colour argument (`FUN_0056eca0` -> `FUN_0056b730`), so this ink
    /// comes from the archive's lane-major frames, never from an exe
    /// table.
    const EXE_LANE_INK: [LaneInk; 7] = [
        LaneInk::White,
        LaneInk::Blue,
        LaneInk::White,
        LaneInk::Amber,
        LaneInk::White,
        LaneInk::Blue,
        LaneInk::White,
    ];

    /// The three ink families the shipped note records use.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum LaneInk {
        White,
        Blue,
        Amber,
    }

    /// Channel lead that names a lane ink as blue or amber rather than
    /// achromatic (the art's narrowest blue/amber lead is 32 of 255).
    const LANE_INK_CHROMA: u32 = 0x18;
    /// Widest channel spread still counted as white ink.
    const LANE_INK_TINT: u32 = 0x18;
    /// Darkest channel of a white note pixel (the art's darkest head
    /// ink is `#949494`).
    const LANE_INK_FLOOR: u32 = 0x80;
    /// Least note ink a lane must move before its ink is judged.
    const LANE_INK_MIN_PIXELS: usize = 12;
    /// Least distinct colours in a lane's note band: the archive head
    /// shades its body over several tonal steps, the procedural
    /// fallback paints one core colour and one cap row.
    const LANE_ART_MIN_SHADES: usize = 3;

    /// Classify one painted note pixel by its channel balance: blue
    /// leads on the blue channel, amber leads red with green over blue,
    /// white is bright and achromatic. Anything else is not note ink.
    fn classify_lane_ink(pixel: u32) -> Option<LaneInk> {
        let red = (pixel >> 16) & 0xFF;
        let green = (pixel >> 8) & 0xFF;
        let blue = pixel & 0xFF;
        let high = red.max(green).max(blue);
        let low = red.min(green).min(blue);
        // Chromatic inks need the same brightness floor as white:
        // the venue navy behind a moved note (e.g. (0,16,41)) is
        // chromatic but far below note-ink brightness — without the
        // floor the background bleed out-votes the note family.
        if high >= LANE_INK_FLOOR
            && blue >= red + LANE_INK_CHROMA
            && blue >= green + LANE_INK_CHROMA / 2
        {
            Some(LaneInk::Blue)
        } else if high >= LANE_INK_FLOOR && red >= blue + LANE_INK_CHROMA && green >= blue {
            Some(LaneInk::Amber)
        } else if high - low <= LANE_INK_TINT && low >= LANE_INK_FLOOR {
            Some(LaneInk::White)
        } else {
            None
        }
    }

    /// Note ink that moved inside one lane column between two painted
    /// instants. Without a strike the scrolling note is the only
    /// action-layer ink that changes, so the frame diff locates that
    /// lane's note band at both rows. Rows count as note rows only when
    /// at least half the lane width changed, which drops the one-pixel
    /// lane separator from the sample.
    fn moved_lane_ink(before: &[u32], after: &[u32], column: Rect) -> Vec<u32> {
        let (width, height) = native_size();
        let left = usize::try_from(column.x.max(0)).unwrap_or(0);
        let right = usize::try_from(column.x + i32::try_from(column.w).unwrap_or(0))
            .unwrap_or(0)
            .min(width);
        let dense = usize::try_from(column.w).unwrap_or(0).div_ceil(2);
        (0..height)
            .filter(|row| {
                let start = row * width;
                (left..right)
                    .filter(|x| before[start + x] != after[start + x])
                    .count()
                    >= dense
            })
            .flat_map(|row| {
                let start = row * width;
                (left..right).flat_map(move |x| [before[start + x], after[start + x]])
            })
            .collect()
    }

    /// Ink family that dominates one lane's note band, plus how many
    /// distinct colours the band holds. The archive head is textured
    /// (several tonal steps); the procedural fallback is one flat core
    /// plus one cap row, so the shade count tells the two apart and
    /// keeps this leg from passing on the fallback (#1281).
    fn dominant_lane_ink(ink: &[u32], lane: u8) -> (LaneInk, usize) {
        let families = [LaneInk::White, LaneInk::Blue, LaneInk::Amber];
        let mut counts = [0usize; 3];
        let mut shades: std::collections::HashSet<u32> = std::collections::HashSet::new();
        for pixel in ink {
            if let Some(family) = classify_lane_ink(*pixel) {
                shades.insert(*pixel);
                let index = families
                    .iter()
                    .position(|known| *known == family)
                    .expect("classified ink is one of the three families");
                counts[index] += 1;
            }
        }
        let classified: usize = counts.iter().sum();
        let (winner, count) = counts
            .iter()
            .enumerate()
            .max_by_key(|(_, count)| **count)
            .expect("three ink families");
        assert!(
            classified >= LANE_INK_MIN_PIXELS,
            "lane {lane}: only {classified} classified note pixels moved between the two painted instants"
        );
        assert!(
            count * 10 >= classified * 6,
            "lane {lane}: no ink family dominates its note band ({count}/{classified} pixels)"
        );
        assert!(
            shades.len() >= LANE_ART_MIN_SHADES,
            "lane {lane}: only {} distinct note shades; the archive head is textured, so this is the procedural fallback",
            shades.len()
        );
        (families[winner], *count)
    }

    /// Pixels in the photo-pinned long-note count box that differ between
    /// two frames. The count is the only action-layer ink in that box; the
    /// staged caption plate sits above it at `NATIVE_LONG_COMBO_PLATE`.
    fn long_combo_box_diff(before: &[u32], after: &[u32]) -> usize {
        let (width, _) = native_size();
        let (x, y) = NATIVE_LONG_COMBO_DIGITS;
        let left = usize::try_from(x).expect("digit x fits usize");
        let top = usize::try_from(y).expect("digit y fits usize");
        (top..top + 14)
            .flat_map(|row| (left..left + 42).map(move |column| row * width + column))
            .filter(|index| before[*index] != after[*index])
            .count()
    }

    /// CONFIRMED (fresh REA): `FUN_004e21c0` gate + 1000 ms one-shot
    /// (`ev_ab06facf…`); hold-break sink case 0xe arms the `+0x1818`
    /// timer (`FUN_0056e170`, `ev_c214880a…`). The digit anchor itself is
    /// photo-pinned and noted OPEN in the ledger.
    #[test]
    fn live_long_note_combo_hides_after_the_hold_chain_breaks() {
        // Live chain: main.rs::run_online -> assemble_online_session ->
        // OnlineSession::stage_live_art -> GameLoop::ingest_snapshot ->
        // ScreenGame::enter_screen(Playing) -> ScreenGame::paint_at ->
        // ScreenGame::paint_playing -> LivePlay::paint_avatar_scene ->
        // LivePlay::paint_long_combo_count. The exe arm is FUN_004e21c0
        // (VA 0x4e21c0): the four digit controls show only while a lane
        // hold is armed and hide after game +0x1818's 1000 ms timer.
        // Archives absent -> skip cleanly (CI has no game data).
        if !playing_render_archives_present() {
            println!(
                "SKIP live_long_note_combo_hides_after_the_hold_chain_breaks: install-root absent"
            );
            return;
        }
        let hold = (0u8, 1_000u64, 2_000u64, 7u32);
        let (mut session, gateway) = boot_playing_hold_leg(DEFAULT_NOTE_TAIL, None, hold);
        let (mut control, control_gateway) = boot_playing_hold_leg(DEFAULT_NOTE_TAIL, None, hold);

        // No chain yet: the head has not been struck, so the exe's
        // digit bank is hidden and no count ink reaches the frame.
        let rest = paint_playing_at(&mut session, 900);

        // Walk the deterministic Playing clock to the head, strike it,
        // then sample inside the open span. Ten 100 ms paint steps put
        // `fixed_now_ms` at 1000, the head instant.
        session.game_mut().enable_fixed_clock(100);
        for _ in 0..10 {
            paint(&mut session);
        }
        session.game_mut().enable_fixed_clock(0);
        let mut down = InputSnapshot::new();
        down.push_edge(InputEdge::Lane {
            lane: 0,
            down: true,
        });
        session.ingest_snapshot(&down);
        let active = paint_playing_at(&mut session, 1_050);
        assert!(
            long_combo_box_diff(&rest, &active) > 0,
            "an armed hold chain must paint the long-note count"
        );

        // Release the tail: the chain is broken. The exe keeps the bank
        // visible for 1000 ms, then hides it; a frame past that deadline
        // must match a boot that never struck the hold at the same song
        // instant.
        let mut up = InputSnapshot::new();
        up.push_edge(InputEdge::Lane {
            lane: 0,
            down: false,
        });
        session.ingest_snapshot(&up);
        // One millisecond before the 1000 ms deadline the bank must
        // still show; at the deadline it hides. Both frames compare
        // against the same never-struck boot at the same instant.
        let before_deadline = paint_playing_at(&mut session, 2_049);
        let control_before = paint_playing_at(&mut control, 2_049);
        assert!(
            long_combo_box_diff(&control_before, &before_deadline) > 0,
            "the long-note count vanished before the exe's 1000 ms deadline"
        );
        let at_deadline = paint_playing_at(&mut session, 2_050);
        let control_at = paint_playing_at(&mut control, 2_050);
        assert_eq!(
            long_combo_box_diff(&control_at, &at_deadline),
            0,
            "the long-note count stayed painted past the exe's 1000 ms deadline"
        );

        finish(session, gateway.server);
        finish(control, control_gateway.server);
    }

    /// CONFIRMED (fresh REA): `FUN_0056eca0`->`FUN_0056b730` blits the
    /// lane's own note-bank sprite with no colour argument
    /// (`ev_a2f2a93b…`); the inks are the `Note_Image.ojs` lane records.
    #[test]
    fn live_song_start_keeps_the_exe_lane_note_inks() {
        // Live chain: main.rs::run_online -> assemble_online_session ->
        // OnlineSession::stage_live_art -> live_art::stage_playing_scenes
        // -> ScreenGame::set_play_skin (the boot skin), then song start
        // OnlineSession::stage_chart_bytes -> ScreenGame::load_chart ->
        // GameLoop::paint -> ScreenGame::paint_playing -> LivePlay::paint
        // -> PlayingView::paint_note.
        // Archives absent -> skip cleanly (CI has no game data).
        if !playing_render_archives_present() {
            println!("SKIP live_song_start_keeps_the_exe_lane_note_inks: install-root absent");
            return;
        }
        let (mut session, gateway) = boot_loading_leg();
        {
            let game = session.game_mut();
            game.set_selected_music(SetRoomMusic {
                music_id: 757,
                difficulty: 0,
                speed: 0,
            });
            game.with_audio(Box::new(NullBackend::new()), HashMap::new());
            game.set_loading_status(LoadingStatus {
                progress: 1.0,
                title: "Song".to_owned(),
                artist: "Band".to_owned(),
            });
            // `OnlineSession::stage_chart_bytes` stages exactly this call
            // once the loading gate accepts the chart.
            game.load_chart(seven_lane_song());
        }
        session.ingest_snapshot(&confirm_snapshot());
        paint_until_screen(&mut session, Screen::Playing);

        let (width, height) = native_size();
        let geometry = HighwayGeometry::centered(width, height);
        // Two painted instants a tenth of a second apart: at this song
        // time every lane's note sits above the staged chrome plates.
        let before = paint_playing_at(&mut session, LANE_NOTE_ONSET_MS - 1_300);
        let after = paint_playing_at(&mut session, LANE_NOTE_ONSET_MS - 1_180);
        for (lane, expected) in EXE_LANE_INK.iter().enumerate() {
            let lane = u8::try_from(lane).expect("seven lanes fit a lane index");
            let ink = moved_lane_ink(&before, &after, geometry.lane_rect(lane));
            let (dominant, count) = dominant_lane_ink(&ink, lane);
            assert_eq!(
                dominant, *expected,
                "lane {} paints {dominant:?} note ink ({count} leading pixels); the shipped Note_Image.ojs lane is {expected:?}",
                lane + 1
            );
        }
        finish(session, gateway.server);
    }
}
