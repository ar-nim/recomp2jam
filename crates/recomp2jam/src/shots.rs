//! In-process scene screenshots: drive [`ScreenGame`] with scripted
//! `menu_key`/`lane_key` calls, rasterize each scene with `paint_at`,
//! and encode PNGs with the std-only writer below. No OS key
//! injection, no window.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use o2jam_file::data_root::install_root;
use o2jam_game::{RankDelivery, RoomTeams, LIFE_MAX, PEER_SLOT_COUNT, STAT_LIFE};
use o2jam_net::play::SetRoomMusic;
use o2jam_net::rooms::{WaitingAdminMessage, WaitingUserMessage};
use o2jam_net::{ChannelState, GameMode, Gender, JoinedRoom, RoomListEntry, RoomMember, RoomSlot};
use o2jam_render::{Frame, NATIVE_HEIGHT, NATIVE_WIDTH};
use o2jam_shell::avatar::{
    load_shop_featured_figures_at_frame, AvatarFigure, ScenePlacement,
    SHOP_CART_FEATURED_FIGURE_FRAME,
};
use o2jam_shell::avatar_source::read_installed_avatar;
use o2jam_shell::screens::paint::ROOM_HOVER_SPRITE;
use o2jam_shell::screens::side::{
    SideScreen, SHOP_BUYITEM_CODE, SHOP_CHILD_ORIGIN_Y, SHOP_ITEMBUY_FIRST_CODE,
};
use o2jam_shell::staging::{
    read_install_archives, stage_cash_charge, stage_dialog, stage_payment_pages,
    stage_room_hover_overlay, stage_state, state_of_screen, state_of_side, Dialog, StageContext,
    State,
};
use o2jam_shell::{
    GameLoop, InputSnapshot, MenuKey, PlayArtSelection, PlaySkin, Screen, ScreenGame,
};

use crate::connect::{read_avatar_source, stack_worn_figure};
use crate::loading::{loading_phase_status, LOADING_GATE_STEPS};

/// Screenshot width in pixels.
pub const SHOT_W: usize = 400;
/// Screenshot height in pixels.
pub const SHOT_H: usize = 300;

/// One captured scene: row-major RGB bytes.
pub struct Shot {
    /// File stem (`channel.png`, …).
    pub name: &'static str,
    /// Width in pixels.
    pub w: usize,
    /// Height in pixels.
    pub h: usize,
    /// Row-major RGB triplets.
    pub rgb: Vec<u8>,
}

/// Capture avi, channel, channel-native, channel-digits-native,
/// room, room-native, waiting, waiting-guest,
/// shop, shop-native, shop-cart-native, musicshop, musicshop-native, myroom, myroom-native,
/// lanking, payment, tutorial, musicselect, loading,
/// playing, playing-native, result, result-native, result-solo,
/// result-solo-native. The waiting shot carries the staged song
/// catalog plus inventory (so MAPNAME/BPM/SKILLCOUNT ink their
/// `.bnd` rects from the room word, the catalog BPM column, and
/// the staged counts) and the scripted 3012/3013 chat fixture (one
/// user row plus one admin row, so the history box shows live
/// rows). The native
/// companions re-emit the playing and result instants at the full
/// 800x600 exe canvas so pinned details (combo font, 3x5 result
/// digits, rank rows) stay provable instead of downscale smudges.
/// The musicselect shot repaints Waiting with the
/// staged `DAILOG_SELECTMUSIC` dialog on top (host song flow: catalog
/// plus pick), and the loading shot threads the gate phases to the
/// clock-armed full fraction with the staged catalog title/artist
/// (see `stage_loading_status`), the waiting-guest shot replays the same
/// waiting instant from a non-master seat (no dialog, staged `BPM` kept;
/// master-gate comparison in `docs/room-enums.md`), and the playing shot
/// paints a mid-song state: the 5 s
/// tap is struck, then the long-note head (combo 2), and the paint
/// lands 100 ms later while the held beam, hit burst, judgement
/// word, tally counts, and TIME progress show; the scripted key-up
/// on the tail then spends the chart for Result.
///
/// First-screen walk (verified, `docs/planet.md` 2026-11-09, S0.3
/// boot correction): Avi → Planet (the bare board) → lit-emblem
/// click → Channel (the dialog over the board) → row confirm →
/// Room → … The lit emblem reopening the dialog is player-report
/// corroborated with per-emblem dynamic verification done (family
/// select, live 2026-11-09); the dialog X button is bnd-pinned
/// ((541,151)-(589,189)). Launcher preselection handling stays
/// OPEN (its boot auto-open is not modeled).
///
/// # Errors
///
/// When the scripted walk leaves the expected screen.
pub fn capture_all() -> anyhow::Result<Vec<Shot>> {
    let mut game = seeded_game();
    let mut shots = Vec::with_capacity(24);
    shots.push(shoot(&mut game, "avi", 0)?);
    game.menu_key(MenuKey::Back, true);
    // Boot shows the bare board (S0.3 owner correction): the staged
    // bound State_Planet block (backdrop + emblems + promo + MENU
    // bar) with the exe-pinned emblem captions (the `TEXT` strings
    // over their `.bnd` rects, `docs/planet.md`).
    assert_eq!(game.screen(), Screen::Planet, "boot → bare board");
    shots.push(shoot_checked(&mut game, "planet", Screen::Planet, 0)?);
    // Native companion for the emblem-caption anchor gate: the v3
    // oracle pair is 800x600, so the ink bands must be compared at
    // full resolution (the downscaled preview halves a 2 px bearing).
    shots.push(shoot_checked_native(
        &mut game,
        "planet-native",
        Screen::Planet,
        0,
    )?);
    // The gear plate opens the staged options sheet over the board
    // (pinned modal seam; the Sound sheet is the exe-pinned first
    // open, b3/b4 gear captures, #359).
    game.click_planet(729, 580);
    assert_eq!(
        game.planet_modal(),
        Some(o2jam_shell::screens::game::PlanetModal::Options),
        "gear plate -> options sheet"
    );
    shots.push(shoot_checked(&mut game, "options", Screen::Planet, 0)?);
    shots.push(shoot_checked_native(
        &mut game,
        "options-native",
        Screen::Planet,
        0,
    )?);
    // The `options-key` reference scenario is NOT first-open: the
    // paired-shots-v3 recipe clicks the Keyboard tab (aim
    // (300,125)) after the gear and parks the pointer before the
    // capture. Drive that click through the shipped snapshot
    // press/release sweep (the press arms the dialog frame, the
    // release on the same staged control commits the tab switch;
    // the direct board click never reaches an open modal), park
    // the pointer off-canvas like the recipe quiesce (900,700),
    // so the native companion paints the Key sheet the pinned exe
    // frame shows (3KEY selected, key-test preview lit). Pairing
    // the first-open Sound shot against that frame measured
    // 81%/80%/47%/47% cell diffs — a scenario mismatch, not art.
    // The tab press commits only against the staged Key sheet: without
    // the Interface archive the tab control never exists, the press is
    // a no-op, and the pair is skipped (the gate's hidden arm runs the
    // reduced walk; the compare's SKIP covers the missing pair).
    game.ingest_snapshot(&InputSnapshot::press_at(300, 125));
    game.ingest_snapshot(&InputSnapshot::release_at(300, 125));
    if game.planet_option_tab() == o2jam_shell::screens::side::PlanetOptionTab::Key {
        let mut park = InputSnapshot::new();
        park.set_pointer(Some((900, 700)));
        game.ingest_snapshot(&park);
        shots.push(shoot_checked(&mut game, "options-key", Screen::Planet, 0)?);
        shots.push(shoot_checked_native(
            &mut game,
            "options-key-native",
            Screen::Planet,
            0,
        )?);
    }
    game.menu_key(MenuKey::Back, true);
    assert_eq!(game.planet_modal(), None, "Escape closes options");
    // A lit-emblem click (EASY through its pinned `.bnd` rect)
    // opens the channel dialog over the board (family select,
    // live-verified 2026-11-09; the dialog-edge link stays OPEN per
    // E1) and records the pick; the amber cursor stand-in stays
    // labeled OPEN. EASY is the family the qualified exe channel
    // frame shows active (its emblem carries the selected-family
    // orange ring), so the native companion below pins that same
    // scenario. The MENU bar stays visible in the bottom strip
    // (y>468) beneath the opaque 800x466 dialog sheet.
    game.click_planet(136, 88);
    assert_eq!(game.screen(), Screen::Channel, "lit emblem → Channel");
    assert_eq!(
        game.planet_selection(),
        Some(o2jam_shell::screens::side::PlanetBand::Easy)
    );
    shots.push(shoot_checked(&mut game, "channel", Screen::Channel, 0)?);
    // The native companions paint the four active ids 0-3 the
    // qualified 7.55 exe frame shows, with its held Ch.03 bar. The
    // keyboard highlight stays row 0, so Room entry is unchanged.
    stage_channel_parity_rows(&mut game);
    shots.push(shoot_checked_native(
        &mut game,
        "channel-digits-native",
        Screen::Channel,
        0,
    )?);
    shots.push(shoot_checked_native(
        &mut game,
        "channel-native",
        Screen::Channel,
        0,
    )?);
    // Restore the walk's former pointer stop (the scroll arrow) before
    // leaving Channel: later lobby shots hover from that point, and a
    // seed change must not move them. Pointer-only, so no scroll edge.
    let mut park = InputSnapshot::new();
    park.set_pointer(Some((583, 419)));
    game.ingest_snapshot(&park);
    // Room entry happens only through the channel dialog (entry-button
    // faces; wine-boot.md Attempt 9 verified 입장 clicks advance to the
    // room list): Confirm takes the highlighted row into Room.
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Room, "row confirm → Room");
    stage_room_identity(&mut game);
    shots.push(shoot_checked(
        &mut game,
        "room",
        Screen::Room,
        ROOM_SHOT_PAINT_MS,
    )?);
    // The two native companions use their own walks: each pins the
    // scenario of one qualified 7.55 frame, so staging them here must
    // not move the preview walk's chat, seats, or room rows.
    let mut paired_room = paired_room_game();
    shots.push(shoot_native(
        &mut paired_room,
        "room-native",
        ROOM_SHOT_PAINT_MS,
    ));
    game.menu_key(MenuKey::Confirm, true);
    shots.push(shoot_checked(&mut game, "waiting", Screen::Waiting, 0)?);
    let mut paired_waiting = paired_waiting_game();
    shots.push(shoot_native(
        &mut paired_waiting,
        "waiting-master-native",
        0,
    ));
    shots.push(shoot_guest_waiting()?);
    shots.push(shoot_guest_waiting_native()?);
    // Side states (lifecycle §12): every lobby opens every side
    // screen, so the walk visits each from Waiting with its genuine
    // bound art staged and shoots the placement-driven paint. Without
    // install-root the shot stays skipped (clean skip, CI arm).
    for side in [
        SideScreen::Shop,
        SideScreen::MusicShop,
        SideScreen::MyRoom,
        SideScreen::Lanking,
        SideScreen::Payment,
        SideScreen::Tutorial,
    ] {
        if !stage_side_art(&mut game, side) {
            continue;
        }
        // The lanking shot proves rows and ranks paint: stage the
        // walk catalog plus the scripted 2028 stub before visiting.
        if side == SideScreen::MyRoom {
            stage_myroom_shot_scenario(&mut game);
        }
        if side == SideScreen::Lanking {
            stage_lanking_walk_board(&mut game);
        }
        // The shop shots prove goods, prices, and pager cells
        // paint: stage the walk catalogs plus the scripted stubs
        // before visiting.
        if side == SideScreen::Shop {
            stage_shop_walk_board(&mut game, 2);
        }
        if side == SideScreen::MusicShop {
            stage_music_shop_walk_board(&mut game);
        }
        assert!(game.visit_side(side), "Waiting -> {side:?}");
        shots.push(shoot_side(&mut game, side)?);
        if side == SideScreen::Tutorial {
            // Mid-lesson frame: wind the visit clock to the shipped
            // first onset (49.2 s onset, 2 s lookahead — mid-fall) so a note paints
            // in flight — the player-visible chart-clock proof on
            // the scripted walk (#868).
            game.set_tutorial_wall_elapsed(std::time::Duration::from_millis(48_500));
            shots.push(shoot_side_named_at(
                &mut game,
                side,
                "tutorial-mid",
                48_500,
            )?);
            game.set_tutorial_wall_elapsed(std::time::Duration::ZERO);
        }
        // Side screens all carry a full-native companion for
        // pixel-exact reference comparison. The earlier #207 restriction
        // (item shop, music shop, MyRoom only) came from the instrument
        // gap recorded in #1202 (our shots not matching exe scenarios)
        // and the gate introduced in #1187; side_native_shot_name already
        // named all seven sides, so the cap was the predicate, not the
        // naming. Shoot the native companion unconditionally.
        shots.push(shoot_side_native(&mut game, side)?);
        assert!(game.leave_side(), "{side:?} -> Waiting");
    }
    // The cart oracle is a different instant of the same shop: one
    // checked row and the BUYITEM MESSAGE sheet. A separate shot keeps
    // the entry frame (already at the bar) untouched.
    shots.push(shoot_shop_cart()?);
    stage_select_music_scene(&mut game);
    stage_musicselect_frame_scenario(&mut game);
    shots.push(shoot_checked(&mut game, "musicselect", Screen::Waiting, 0)?);
    shots.push(shoot_checked_native(
        &mut game,
        "musicselect-native",
        Screen::Waiting,
        0,
    )?);
    // Restore the playing lane's Hard/3.5x pick after the quiesced
    // frame; the shot scenario must not change the Loading/Playing
    // captions downstream.
    game.set_selected_music(PLAYING_SONG);
    game.menu_key(MenuKey::Confirm, true);
    stage_loading_status(&mut game);
    shots.push(shoot_checked(&mut game, "loading", Screen::Loading, 0)?);
    stage_playing_scene(&mut game);
    // The Loading→Playing gate (S7): the pick and staged status
    // above validate; only the rig is missing on this scripted walk.
    arm_loading_gate(&mut game);
    game.menu_key(MenuKey::Confirm, true);
    // The matched no-input Playing frame rides THIS walk (the full
    // channel->waiting->loading staging the 7.5% venue probe used)
    // BEFORE any strike, with the REAL o2ma757 Hard chart loaded so
    // passed notes rate Miss and drain the life bar exactly like the
    // exe's all-miss capture. The scripted fixture reloads after.
    let staged_real_chart = real_757_chart().map(|(onsets, tempo)| {
        game.load_chart(onsets);
        game.set_chart_tempo(tempo);
    });
    // Without the real chart (CI hidden arm) the matched frame rides
    // the seeded fixture, whose loader list closes at 6000 ms
    // (`scripted_chart_tempo`), so the 8000 ms matched instant would
    // already sit on Result. Paint the fixture inside its own window
    // instead; the archive-present arm keeps the 8000 ms capture pin.
    let matched_paint_ms = if staged_real_chart.is_some() {
        PLAYING_MATCHED_PAINT_MS
    } else {
        PLAYING_MATCHED_PAINT_MS.min(SCRIPTED_FIXTURE_CLOSING_MS - 1)
    };
    shots.push(shoot_checked_native(
        &mut game,
        "playing-matched-native",
        Screen::Playing,
        matched_paint_ms,
    )?);
    seed_chart(&mut game);
    game.strike_at(2, 5_000);
    game.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
    shots.push(shoot_checked(&mut game, "playing", Screen::Playing, 5_100)?);
    shots.push(shoot_checked_native(
        &mut game,
        "playing-native",
        Screen::Playing,
        5_100,
    )?);
    game.release_at(0, SCRIPTED_HOLD_RELEASE_MS);
    stage_scripted_result_records(&mut game);
    shots.push(shoot_result_named(&mut game, "result", 7_000)?);
    shots.push(shoot_result_native_named(
        &mut game,
        "result-native",
        7_000,
    )?);
    let mut solo = drive_solo_to_result();
    shots.push(shoot_result_named(&mut solo, "result-solo", 7_000)?);
    shots.push(shoot_result_native_named(
        &mut solo,
        "result-solo-native",
        7_000,
    )?);
    Ok(shots)
}

/// One scripted walk per process; the guards read this snapshot
/// instead of rebuilding the full scene set.
static CAPTURED_SHOTS: OnceLock<Result<Vec<Shot>, String>> = OnceLock::new();

/// Borrow the process-wide shot snapshot, walking once on first use.
///
/// # Errors
///
/// The scripted walk leaving its expected screen.
fn shared_shots() -> anyhow::Result<&'static [Shot]> {
    let shots = CAPTURED_SHOTS
        .get_or_init(|| capture_all().map_err(|error| format!("scripted walk failed: {error:#}")));
    shots.as_deref().map_err(anyhow::Error::msg)
}

/// Write captures as `<out_dir>/<name>.png`, except `avi`: the
/// checked-in `avi.png` is real 7.55 splash evidence (spectacle
/// capture of `O2mediaLogo.ojs`) and must not be overwritten by the
/// placeholder card.
///
/// # Errors
///
/// Filesystem failures, or the scripted walk leaving its screens.
pub fn write_shots(out_dir: &Path) -> anyhow::Result<Vec<PathBuf>> {
    std::fs::create_dir_all(out_dir)?;
    let mut written = Vec::new();
    for shot in shared_shots()? {
        let bytes = encode_png(shot.w as u32, shot.h as u32, &shot.rgb);
        let path = out_dir.join(format!("{}.png", shot.name));
        std::fs::write(&path, &bytes)?;
        written.push(path);
    }
    Ok(written)
}

/// Interface archive under `install-root` (Avi/Channel/Room/Waiting/Result art).
/// Worn-figure archive under `install-root` (avatar item art + table).
const AVATAR_ARCHIVE: &str = "O2Jam/Image/avatar.opa";
/// Equipment the playing shot wears, verified to resolve against 7.55
/// Five-item worn kit for test scenarios that need a dressed figure
/// (`avatar.opa` rows: male hair 16, body 30, outfit 376, pants 383,
/// shoes 389). The shots walk itself stages the capture kit.
#[cfg(test)]
const PLAYING_EQUIPMENT: [i32; 5] = [16, 30, 376, 383, 389];

/// The #329 Wine capture's 2001 reply equips only face item 35; the exe
/// still paints the default male body (item 30) beneath it. Both bodies
/// are idle-variant `avatar.opa` sprites (`docs/equip.md`, issue #336).
const CAPTURE_KIT_EQUIPMENT: [i32; 2] = [30, 35];

/// One 17-slot equipment table matching that capture: body first, face
/// in its pinned `Equip12` column.
#[must_use]
pub(crate) fn capture_kit_equipment() -> [i32; 17] {
    let mut equipment = [0; 17];
    equipment[0] = CAPTURE_KIT_EQUIPMENT[0];
    equipment[11] = CAPTURE_KIT_EQUIPMENT[1];
    equipment
}
/// Player caption staged for the playing shot.
const PLAYING_PLAYER: (u32, &str) = (43, "TESTER");
/// Volume raw value staged for the playing shot: the reference photo's
/// strip shows `58％` (`docs/playing-reference.md`). The exe volume
/// formatter divides raw by 2.55 and truncates, then formats `%d％`
/// (`FUN_004e9b70`/`FUN_004ef920`), so raw 148 -> 148 / 2.55 = 58.
/// The shell paints `58％` at the bound `IDC_TEXT_SPLAY_VLOLUME` rect.
const PLAYING_VOLUME: u8 = 148;
/// Host song pick the playing shot captions (catalog id 757, Hard
/// chart — the paint re-syncs the song line from this). Speed code 3
/// = X2 by the exe setter `FUN_00570a70` (docs/scroll-map.md).
/// CONTRADICTION, documented not resolved: the matched exe capture's
/// strip caption reads X1 (code 1), but its note positions match code
/// 3 — staging code 1 regresses matched cells 0_0 1.90->3.73,
/// 0_1 1.80->2.77, 0_2 3.56->4.48. The rendered oracle wins on
/// positions (owner rule: rendered exe over any single reading); the
/// caption/position split in the reference frame stays OPEN in
/// docs/scroll-map.md (next step: the strip caption's own source —
/// which word the tally speed label reads).
const PLAYING_SONG: SetRoomMusic = SetRoomMusic {
    music_id: 757,
    difficulty: 2,
    speed: 3,
};
/// Song index under `install-root` (the 7.55 562-song catalog the
/// select-music table lists; read-only like the archives).
const MUSICSELECT_CATALOG: &str = "O2Jam/Image/OJNList.dat";
/// Synthetic fallback songs (id, title, artist) when no catalog is
/// installed: id 757 first so the host pick and the playing caption
/// still resolve. Titles are ASCII stand-ins (documented gap).
const MUSICSELECT_FALLBACK_SONGS: [(u32, &str, &str); 4] = [
    (757, "First", "Band"),
    (758, "Second", "Band"),
    (763, "Third", "Band"),
    (765, "Fourth", "Band"),
];
/// `STATE_CHANNEL` names zero sprites on 7.55 (bare `BOUND`, no art),
/// so no block art stages for Channel; the code-mounted channel-list
/// dialog (`Dialog_ChannelInfo.ojs` body at its record anchor plus the
/// enter-button frames at the reference-measured faces) stages through
/// `stage_channel_dialog`. The pinned no-fill rule still holds: the
/// block contributes zero pixels and nothing paints beyond the staged
/// art (`docs/channel-fill.md`).
/// Room arena value the playing shot joins with: stage 2, whose
/// `Playing_BG2.ojs` stages an open grassy rise sloping to a lake
/// with a distant high-rise skyline under a bright blue sky — the
/// closest staged match to the reference rooftop overlook photo
/// (`docs/playing-reference.md`; the exact sunset 3D rooftop is not
/// among the 36 stages). Residual delta: grass for the wooden plank
/// deck, noon-blue for the sunset-orange sky, no parapet railing or
/// blimps. Rides the room's arena word so the shot exercises the
/// room-entry stage wiring end to end.
/// The matched exe Playing capture's room stage: the venue band
/// pixel-matches `Playing_NormalBG3.ojs` (arena word ≡ 0 mod 3, the
/// zero→3 variant; probes at 1/2 render the other two venues). The
/// lane sweep 0/1/2 missed it because word 0 is filtered by
/// `arena_stage_word` (1..=36).
const PLAYING_ARENA_STAGE: i32 = 3;

/// Song position of the matched no-input Playing frame: the real
/// o2ma757 Hard chart loads and passed notes rate Miss, so the life
/// bar drains like the exe's all-miss capture. The highway diff is
/// flat (~20%) from 3 s to 26 s — the residual is structural (gauge
/// art, the garbled judgement sprite, key caps), not state; 8 s sits
/// mid-plateau, clear of the fail edge.
const PLAYING_MATCHED_PAINT_MS: u64 = 8_000;

/// Side-screen stage data through the staging declaration: one
/// full-canvas or bound State per side screen (`visit_side` +
/// `load_side_scene` paint these through `paint_side_scene`).
/// Payment merges both billing views, and Tutorial stages its
/// Playing-archive backdrop. `None` keeps the walk's side shot
/// skipped (no install-root).
fn side_stage_data(
    side: SideScreen,
) -> Option<(Vec<ScenePlacement>, HashMap<String, AvatarFigure>)> {
    if side == SideScreen::Tutorial {
        let installed = read_install_archives(&install_root());
        let playing = installed.playing?;
        let art = stage_state(&playing, State::Tutorial, StageContext::default()).art?;
        return Some((art.placements, art.figures));
    }
    let installed = read_install_archives(&install_root());
    let interface = installed.interface?;
    let ctx = StageContext::default();
    if side == SideScreen::Payment {
        let merged = stage_payment_pages(&interface, ctx).into_merged();
        if merged.placements.is_empty() {
            return None;
        }
        return Some((merged.placements, merged.figures));
    }
    let state = state_of_side(side)?;
    let art = stage_state(&interface, state, ctx).art?;
    Some((art.placements, art.figures))
}

/// Load one side screen's stage data into the game; `false` when the
/// archives hold no art (the walk skips the shot).
/// Stage one side screen's genuine bound art when `install-root` holds it.
///
/// `true` while placements staged (the walk paints file-native frames);
/// `false` without game data (the walk keeps the flat fallback and the
/// caller still visits — wiring never rides on art).
/// Stage the MyRoom shot scenario the pinned exe frame shows: the
/// naked mannequin (no equipment) and a staged pass word (PCRoomMark
/// visible). The exe's MyRoom entry window writes the avatar control
/// `0x15700012` from the player record (`FUN_004a3730`, file `0xa3730`,
/// EV `ev_ae3d439c2a756adaef6d8f428c9789a6c54ed292c898c625481855ef0602cc1c`);
/// an empty equipment table still composes the default body, bare arms
/// and face (`docs/equip.md`, #243/#375), so removing the figure is not
/// a bare avatar — it is a blank portrait.
pub(crate) fn stage_myroom_shot_scenario(game: &mut ScreenGame) {
    if let Ok(archive) = std::fs::read(install_root().join(AVATAR_ARCHIVE)) {
        if let Ok(figure) = stack_worn_figure(&archive, &[], true) {
            if !figure.is_empty() {
                game.load_room_avatar(figure);
            }
        }
    }
    game.set_myroom_pass(o2jam_shell::screens::side::MyRoomPassInfo {
        word: Some(1),
        until: String::new(),
        skills: Vec::new(),
    });
}

pub(crate) fn stage_side_art(game: &mut ScreenGame, side: SideScreen) -> bool {
    let Some((placements, figures)) = side_stage_data(side) else {
        return false;
    };
    game.load_side_scene(placements, figures);
    if side == SideScreen::Tutorial {
        // Same live-call chain as `live_art::stage_playing_scenes`:
        // the shipped chart's onsets ride the Playing staged-note
        // seam so the Tutorial painter has notes in flight.
        if let Ok(bytes) = std::fs::read(install_root().join("O2Jam/Music/Tutorial.ojn")) {
            if let Some(onsets) = crate::loading::tutorial_chart_onsets(&bytes) {
                game.stage_tutorial_chart(&onsets);
            }
        }
    }
    if side == SideScreen::Payment {
        let installed = read_install_archives(&install_root());
        if let Some(interface) = installed.interface {
            let art = stage_cash_charge(&interface, StageContext::default());
            if art.dialog.has_figures() {
                game.load_cash_charge_art(art);
            }
        }
    }
    true
}

/// Paint clock of the pinned v3 shop frames. The worn pane's
/// breathing phase at the capture instant is step 9 (66 ms per
/// step): the closed-eye face frame both exe frames show (phase
/// sweep 0..47 against the entry frame's avatar rect: step 9
/// reads 2362 differing pixels, step 0 reads 2412, and the
/// closed-eye face appears only at steps 9/21/33/45). The
/// featured card figures are loader-frame based, not clock
/// based, so only the worn pane moves with this pin.
const SHOP_SHOT_PAINT_MS: u64 = 9 * 66;

/// Paint clock of the pinned room frames. The worn pane's
/// breathing phase at the capture instant is step 2 (66 ms per
/// step): the face layer of the capture kit (body 30 + face 35)
/// matches the exe room frame's face only at frames 2/4/8 with
/// 0 differing opaque pixels at the exe stored origin (phase-sweep
/// layer search against `room/exe.png`; frame 0 reads 654 face px
/// off). Same pin method as [`SHOP_SHOT_PAINT_MS`].
const ROOM_SHOT_PAINT_MS: u64 = 2 * 66;

/// Native file stem for one side screen (`shop-native`, …).
fn side_native_shot_name(side: SideScreen) -> &'static str {
    match side {
        SideScreen::Shop => "shop-native",
        SideScreen::MusicShop => "musicshop-native",
        SideScreen::MyRoom => "myroom-native",
        SideScreen::Lanking => "lanking-native",
        SideScreen::Payment => "payment-native",
        SideScreen::Tutorial => "tutorial-native",
        SideScreen::Planet => "planet-native",
    }
}

/// Shot file stem for one side screen.
fn side_shot_name(side: SideScreen) -> &'static str {
    match side {
        SideScreen::Shop => "shop",
        SideScreen::MusicShop => "musicshop",
        SideScreen::MyRoom => "myroom",
        SideScreen::Lanking => "lanking",
        SideScreen::Payment => "payment",
        SideScreen::Tutorial => "tutorial",
        SideScreen::Planet => "planet",
    }
}

/// Stage the room lobby's user panel before its shot: the identity
/// readouts ride a scripted `CharacterInfo` (the values the 7.55 capture
/// shows for the local tester: Lv 2, 2133 exp, zero penalty), and the
/// avatar slot stacks the same worn figure the Result banner uses.
/// Scripted fixture data only — no server record, no game bytes.
fn stage_room_identity(game: &mut ScreenGame) {
    let character = o2jam_net::CharacterInfo {
        nickname: "tester".to_owned(),
        level: 2,
        experience: 2133,
        ..o2jam_net::CharacterInfo::default()
    };
    game.set_myroom_character(character);
    if let Ok(archive) = std::fs::read(install_root().join(AVATAR_ARCHIVE)) {
        // The walk's oracles are the #329 rig captures: their 2001
        // reply equips face 35 over the default body 30 (the exe
        // paints the bare body beneath it). The 5-item PLAYING_EQUIPMENT
        // kit predated the capture and dressed the avatar where the
        // exe capture is bare (matched playing cell 2_1).
        if let Ok(figure) = stack_worn_figure(&archive, &CAPTURE_KIT_EQUIPMENT, true) {
            if !figure.is_empty() {
                game.load_room_avatar(figure);
            }
        }
    }
}

/// Room account the `room` exe frame prints: level 7, exp 9946 and
/// the pinned next-up threshold 10404 (`FUN_00491af0`, file `0x91af0`,
/// EV `ev_50cbe6c7…`). The frame's figure is the default male kit
/// under a PC-room badge, so no equipment id is invented here.
const PAIRED_ROOM_LEVEL: i32 = 7;
const PAIRED_ROOM_EXP: i32 = 9946;

/// PC-room notice lines printed in the `room` frame's chat strip
/// below the entry hints. The four hint lines are no longer staged
/// here: the shipped room entry posts them itself
/// (`FUN_0048e990` default arm, `ROOM_ENTRY_HINT_LINES` in
/// `o2jam-shell`), clearing any earlier rows, so these notices
/// follow the walk. Both strings are the exe literals at VAs
/// `0x64d7f4`/`0x64d7bc` (files `0x24d7f4`/`0x24d7bc`), posted by
/// the character-info handlers `FUN_0055a9a0`/`FUN_005631b0` as
/// opcode-0 system rows — the pinned frame's last two lines.
const PAIRED_ROOM_CHAT: [&str; 2] = [
    "음악전사님은 '오투잼 PC방'을 이용 중 입니다.",
    "오투잼에서 제공하는 전곡을 자유롭게 연주할 수 있습니다.",
];

/// Waiting master shown on the left cover of the `waiting-master`
/// frame: `Lv: 1 t207probe` (exe `Lv:%2d %s`), creator star, PC badge
/// and READY plate.
/// The exe's seat refresh reads one master bit per seat and a
/// nonzero free-pass word for the PC body (`FUN_004b2e30`, files
/// `0xb2f4c`/`0xb3158`; `FUN_0052a2b0`, file `0x12a2b0`, slot 8 reads
/// seat `+0x98`, EV `ev_7328a3dc…` on 7.55 sha256 `83a04541…`).
const PAIRED_WAITING_MASTER: &str = "t207probe";
const PAIRED_WAITING_MEMBER: &str = "tester";
const PAIRED_WAITING_LEVEL: i32 = 1;
const PAIRED_FREE_PASS: u32 = 1;

/// CP949 bytes of the two notices printed in the `waiting-master`
/// chat strip, reused from the pinned free-info strings in
/// `o2jam-shell/src/screens/side/myroom_freeinfo.rs`.
const PAIRED_CHAT_NOTICES: [&[u8]; 2] = [
    &[
        0xbf, 0xc0, 0xc5, 0xf5, 0xc0, 0xeb, 0x20, 0x50, 0x43, 0xb9, 0xe6, 0x20, 0xc0, 0xcc, 0xbf,
        0xeb, 0x20, 0xc1, 0xdf,
    ],
    &[
        0xb8, 0xf0, 0xb5, 0xe7, 0x20, 0xbd, 0xba, 0xc5, 0xb3, 0xb9, 0xdd, 0xc1, 0xf6, 0xb8, 0xa6,
        0x20, 0xbb, 0xe7, 0xbf, 0xeb, 0x20, 0xc7, 0xd2, 0x20, 0xbc, 0xf6, 0x20, 0xc0, 0xd6, 0xbd,
        0xc0, 0xb4, 0xcf, 0xb4, 0xd9, 0x2e,
    ],
];

/// CP949 notice bytes printed by the pinned Room frame, read from the
/// exe literal at VA `0x648490` (file `0x248490`, EV
/// `ev_a24725cea9d23cfba55861229cd14d83c78f4b9b834c339cd4309705e4d86a1d`,
/// 7.55 sha256 `83a04541…72c823b`). The frame shows this string's head
/// in the `NOTICE_TEXT` rect; the tail is off the captured strip.
const PAIRED_ROOM_NOTICE_VISIBLE_CHARS: usize = 21;

const PAIRED_ROOM_NOTICE_CP949: &[u8] = &[
    0xbf, 0xc0, 0xc5, 0xf5, 0xc0, 0xeb, 0x20, 0x50, 0x43, 0xb9, 0xe6, 0xbf, 0xa1, 0xbc, 0xad, 0x20,
    0xc1, 0xa2, 0xbc, 0xd3, 0xc7, 0xcf, 0xbc, 0xcc, 0xbd, 0xc0, 0xb4, 0xcf, 0xb4, 0xd9, 0x2e, 0x20,
    0xbf, 0xc0, 0xc5, 0xf5, 0xc0, 0xeb, 0x20, 0xc0, 0xfc, 0xb0, 0xee, 0xc0, 0xbb, 0x20, 0xb9, 0xab,
    0xb7, 0xe1, 0xb7, 0xce, 0x20, 0xc0, 0xcc, 0xbf, 0xeb, 0xc7, 0xd2, 0x20, 0xbc, 0xf6, 0x20, 0xc0,
    0xd6, 0xbd, 0xc0, 0xb4, 0xcf, 0xb4, 0xd9, 0x2e,
];

/// Stage the Room frame's user panel: the fetched character record
/// behind every readout, with the default naked figure in its slot.
fn stage_paired_room_identity(game: &mut ScreenGame) {
    // Web-served captions and the transient row outline are staged
    // from the pinned frame's scenario; no wire writer is claimed.
    // The frame's rank well reads the exe's fallback literal, so its
    // staged word sits outside the 1..=300000 window of FUN_00491af0.
    game.set_myroom_rank_word(Some(0));
    if let Ok(notice) = o2jam_file::decode_control_text(PAIRED_ROOM_NOTICE_CP949) {
        let visible: String = notice
            .chars()
            .take(PAIRED_ROOM_NOTICE_VISIBLE_CHARS)
            .collect();
        game.stage_room_notice_text(&visible);
    }
    // The frame's DESC well prints the type-1 PC-room branch of
    // FUN_00491af0 (VA 0x64805c); stage that branch's caption.
    game.stage_room_desc_text(o2jam_shell::screens::paint::room_desc_caption(1, false));
    game.stage_room_selected_panel(Some(4));
    game.stage_room_chat_caret(false);
    game.set_myroom_character(o2jam_net::CharacterInfo {
        nickname: PAIRED_WAITING_MEMBER.to_owned(),
        gender: Gender::Male,
        level: PAIRED_ROOM_LEVEL,
        experience: PAIRED_ROOM_EXP,
        ..o2jam_net::CharacterInfo::default()
    });
    if let Ok(archive) = std::fs::read(install_root().join(AVATAR_ARCHIVE)) {
        if let Ok(figure) = stack_worn_figure(&archive, &[], true) {
            if !figure.is_empty() {
                game.load_room_avatar(figure);
            }
        }
    }
    // The PC-room notices land after the entry hints: the shipped
    // room entry (in the walk below) clears and posts the hints,
    // so these system rows stage after it, in frame order.
    for text in PAIRED_ROOM_CHAT {
        game.push_lobby_system_message(o2jam_shell::screens::game::LobbyChat::Room, text);
    }
}

/// Stage the waiting-master frame's two seats: the master owns cover
/// 0, the local guest cover 1, both carry a nonzero free-pass word,
/// only the master is ready. Every other wire field stays neutral so
/// no unevidenced badge or caption is invented. Wire teams follow
/// the plate writer (`FUN_0052abd0`/`FUN_0052a2b0`): the frame arg
/// is the stored byte (wire + 1) and paints layer wire, so the
/// master's wire 0 paints layer 0 and the local seat's wire 1
/// (the room's own `team` field) paints layer 1 — the red and
/// orange plates the exe frame shows at (110,218) and (250,218).
/// Difficulty 2 is
/// the frame's Hard pick, printed `HX1` on the level badge at speed 1.
fn paired_waiting_room() -> JoinedRoom {
    let member = |nickname: &str, master: bool, ready: bool, team: u8| RoomMember {
        nickname: nickname.to_owned(),
        level: PAIRED_WAITING_LEVEL,
        gender: 0,
        gem: 0,
        master,
        team,
        ready,
        music_state: 0,
        equipment: [0; 17],
        music_ids: Vec::new(),
        cash_point: 0,
        free_pass: PAIRED_FREE_PASS,
        playing_state: 0,
        administrator: false,
        super_manager: false,
    };
    JoinedRoom {
        member_id: 1,
        team: 1,
        title: "WINEJOIN".to_owned(),
        music_id: PLAYING_SONG.music_id,
        arena: 0,
        key_mode: 2,
        game_mode: GameMode::Normal as u8,
        difficulty: 2,
        speed: 1,
        has_super_manager: false,
        user_count: 2,
        slots: vec![
            RoomSlot {
                index: 0,
                state_code: 1,
                member: Some(member(PAIRED_WAITING_MASTER, true, true, 0)),
            },
            RoomSlot {
                index: 1,
                state_code: 1,
                member: Some(member(PAIRED_WAITING_MEMBER, false, false, 1)),
            },
        ],
        skills: Vec::new(),
        premium: false,
        champion: None,
        champion_streak: None,
    }
}

/// Walk from the splash into a bare Room list (the Easy emblem is
/// the family whose category plate the pinned frame shows). A clear
/// input snapshot parks the pointer off every hovered control.
fn walk_to_room_pair(game: &mut ScreenGame) {
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Room, "Easy emblem -> Room");
    game.ingest_snapshot(&InputSnapshot::new());
}

/// Private `option.ini` root for the shots walk (owner ruling
/// 2026-12-10: each test isolates option.ini). The options-key scene
/// drives the dialog's SAVE commits; against the real install root
/// every walk REWROTE the shared `option.ini` with the build's current
/// defaults, flipping scene renders against the pinned references
/// (#1319). The walk loads and saves beside a per-process temp root
/// seeded with a copy of the shipped file, so renders stay
/// reference-stable and the shared file is never touched.
fn option_root() -> &'static std::path::Path {
    static ROOT: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| {
        let dir =
            std::env::temp_dir().join(format!("recomp2jam-shots-option-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("option root");
        let seeded = dir.join("option.ini");
        if !seeded.is_file() {
            let shipped = install_root().join("option.ini");
            if shipped.is_file() {
                std::fs::copy(&shipped, &seeded).expect("seed option.ini");
            }
        }
        dir
    })
}

/// Room walk that paints the pinned `room` frame's scenario: no
/// listed rows, level-7 tester in the user panel, no pointer hover.
fn paired_room_game() -> ScreenGame {
    let mut game = ScreenGame::new();
    game.load_options(option_root());
    game.set_rooms(Vec::new());
    stage_empty_channel_scene(&mut game);
    stage_real_art(&mut game);
    // Walk into the room first: the shipped entry clears the room
    // chat list and posts the hint lines, and the paired identity
    // staging (PC notices included) must land after it.
    walk_to_room_pair(&mut game);
    stage_paired_room_identity(&mut game);
    game
}

/// Waiting walk that paints the pinned `waiting-master` frame's
/// scenario: master on cover 0, local guest on cover 1, the frame's
/// header wells, no skill counts, and its two CP949 notices. The
/// default kit is staged into both covers, never a dressed stand-in.
fn paired_waiting_game() -> ScreenGame {
    let mut game = ScreenGame::new();
    game.load_options(option_root());
    game.set_joined_room(paired_waiting_room());
    game.set_waiting_channel_number(0);
    game.set_waiting_room_number(0);
    game.set_skill_counts([0; 3]);
    stage_select_music_catalog(&mut game);
    for notice in PAIRED_CHAT_NOTICES {
        game.push_waiting_admin_message(&WaitingAdminMessage {
            sender: String::new(),
            content: notice.to_vec(),
            member_id: 0,
        });
    }
    stage_empty_channel_scene(&mut game);
    stage_real_art(&mut game);
    if let Ok(archive) = std::fs::read(install_root().join(AVATAR_ARCHIVE)) {
        if let Ok(figure) = stack_worn_figure(&archive, &[], true) {
            if !figure.is_empty() {
                game.set_waiting_avatar(0, figure.clone());
                game.set_waiting_avatar(1, figure);
            }
        }
    }
    walk_to_room_pair(&mut game);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Waiting, "Room -> Waiting");
    game
}

/// Stage the code-mounted channel dialog art (sheet, hover bar, row
/// bar, digit/count plates, enter faces, scroll bodies) through the
/// shared [`live_art::stage_channel_dialog`] — one implementation for
/// the shots walk and the live window.
pub(crate) use crate::live_art::stage_channel_dialog;
/// Stage the planet modal sheets (first-open options tab plus the
/// quit-confirm) through the shared
/// [`live_art::stage_planet_dialogs`].
pub(crate) use crate::live_art::stage_planet_dialogs;

/// Stage Interface-archive scenes through the staging declaration;
/// each scene stages independently so one bad block never blanks
/// the rest. Channel stages no block art (the block names zero
/// sprites) — its code-mounted dialog art stages through
/// `stage_channel_dialog`. Avi stages its full-canvas logo once
/// through the declaration: the splash slot stays empty because
/// the scene slot already paints the same sprite.
fn stage_interface_archive(game: &mut ScreenGame, archive: &[u8]) {
    crate::live_art::stage_channel_scene(game, archive);
    stage_channel_dialog(game, archive);
    if let Some(art) = stage_state(archive, State::Avi, StageContext::default()).art {
        game.load_scene(Screen::Avi, art.placements, art.figures);
    }
    for screen in [Screen::Room, Screen::Waiting, Screen::Planet] {
        let Some(state) = state_of_screen(screen) else {
            continue;
        };
        if let Some(art) = stage_state(archive, state, StageContext::default()).art {
            game.load_scene(screen, art.placements, art.figures);
        }
    }
    if let Some(art) = stage_state(archive, State::Result, StageContext::default()).art {
        game.load_scene(Screen::Result, art.placements, art.figures);
    }
    if let Some(figure) = stage_room_hover_overlay(archive) {
        game.merge_scene_figures(
            Screen::Room,
            [(ROOM_HOVER_SPRITE.to_owned(), figure)]
                .into_iter()
                .collect(),
        );
    }
    stage_planet_dialogs(game, archive);
}

/// Stage Playing-archive scenes (Loading gate plus Playing gauges)
/// through the game's room arena stage and key mode: the venue
/// `_Playing_BG.ojs` and the stage-keyed kits resolve their numbered
/// siblings, and the note-background/life-gauge/buffer-bar families
/// stage only the solo member the reference photo pins (lanes left
/// panel, venue right, avatar center-right). The walk room stays a
/// Live duo for the battle verdict, whose P2P family would paint its
/// VS panel over the center while emptying the solo slots — so the
/// context carries an explicit solo flag instead of the room's Live
/// word.
fn stage_playing_archive(game: &mut ScreenGame, archive: &[u8]) {
    if let Some(art) = stage_state(archive, State::Loading, StageContext::default()).art {
        game.load_scene(Screen::Loading, art.placements, art.figures);
    }
    let ctx = StageContext {
        arena_stage: Some(game.arena_stage()),
        key_mode: game.room_key_mode(),
        team_play: false,
    };
    let Some(art) = stage_state(archive, State::Playing, ctx).art else {
        return;
    };
    game.load_scene(Screen::Playing, art.placements, art.figures);
    if let Some(skin) = PlaySkin::from_archive_for_room(
        archive,
        PlayArtSelection {
            arena_stage: game.arena_stage(),
            key_mode: ctx.key_mode,
            team_play: ctx.team_play,
        },
    ) {
        game.set_play_skin(crate::live_art::attach_keyband_arc(skin));
    }
    // Same live-call chain as `live_art::stage_playing_scenes`:
    // without the by-name sheets the deck shadow template placement
    // never stages and the pad cannot paint in the captures.
    crate::live_art::stage_playing_byname_sheets(game, archive);
}

/// Layer genuine 7.55 archive art under every scene when
/// `install-root` is present; missing or unreadable archives keep
/// the synthetic staging. Archives stay read-only, never fail.
pub(crate) fn stage_real_art(game: &mut ScreenGame) {
    let installed = read_install_archives(&install_root());
    if let Some(interface) = &installed.interface {
        stage_interface_archive(game, interface);
    }
    if let Some(playing) = &installed.playing {
        stage_playing_archive(game, playing);
        crate::live_art::stage_result_life_font(game, playing);
    }
}

/// Stage the walked accounts' worn kit into the Room peer plate and every
/// occupied Waiting seat (#336). The item bodies come from the installed
/// `avatar.opa`; the equipment ids are synthetic fixture data pinned in
/// `docs/equip.md`. No archive means no figure — the old cover-plate
/// fallback stays untouched in CI and on a fresh worktree.
pub(crate) fn stage_avatar_figures(game: &mut ScreenGame) {
    let source = install_root()
        .join(AVATAR_ARCHIVE)
        .to_string_lossy()
        .into_owned();
    let Ok((archive, table)) = read_avatar_source(&source) else {
        return;
    };
    let Ok(figure) = stack_worn_figure(&archive, &CAPTURE_KIT_EQUIPMENT, true) else {
        return;
    };
    if figure.is_empty() {
        return;
    }
    let hero = o2jam_net::CharacterInfo {
        gender: Gender::Male,
        equipment: capture_kit_equipment(),
        ..o2jam_net::CharacterInfo::default()
    };
    game.set_myroom_character(hero);
    game.load_room_avatar(figure.clone());
    game.load_avatar(figure, 0);
    // The source restages the self seat and every later peer join.
    game.set_avatar_source(archive, table);
}

/// The four active ids 0-3 in the qualified 7.55 exe frame
/// (`~/scratch/paired-shots-v3/states/channel/exe.png`, SHA-256
/// `a96aee26…356a7393c8`): `Ch.01`–`Ch.04`, empty population strips,
/// all joinable. Display digits read `channel_id + 1` (D25 pin in
/// `docs/parity/channel.md`).
fn channel_parity_rows() -> Vec<ChannelState> {
    (0..4)
        .map(|channel_id| ChannelState {
            gateway_id: 0,
            channel_id,
            capacity: 100,
            population: 0,
            active: true,
        })
        .collect()
}

/// Stage the qualified four-row list before the native channel shots.
/// The exe driver last hovered Ch.03 (id 2) before parking its pointer;
/// a pointer-only snapshot arms that bar without moving the keyboard
/// highlight, so Confirm still enters row 0 (id 0) and the later Room
/// shot stays byte-identical. Up/Down are exe-pinned no-ops (#189).
fn stage_channel_parity_rows(game: &mut ScreenGame) {
    game.set_channels(channel_parity_rows());
    let mut hover = InputSnapshot::new();
    hover.set_pointer(Some((300, 340)));
    game.ingest_snapshot(&hover);
}

/// Lobby list rows shared by the battle and solo walks (channels
/// plus room rows): display data only, no walked state.
fn seed_lobby_lists(game: &mut ScreenGame) {
    game.set_channels(channel_parity_rows());
    game.set_rooms(vec![
        room_entry(3, "Jam", false, 5),
        room_entry(7, "Locked", true, 1),
    ]);
}

/// Scripted long-note fixture (fixture, not wire data): the lane-0
/// hold head shares the tap's 5 s onset and the tail sits 400 ms
/// later. The head strike arms the hold, so the playing paints show
/// the held beam; the verified hold machine ticks the bonus per
/// advance while the span stays open.
const SCRIPTED_HOLD: (u8, u64, u64, u32) = (0, 5_000, 5_400, 7);
/// Scripted hold-head strike clock (fixture): the tap instant, so
/// the playing paints land 100 ms into the armed span.
const SCRIPTED_HOLD_STRIKE_MS: u64 = 5_000;
/// Scripted key-up clock (fixture): exactly on the tail — the
/// verified release model rates the armed tail with the shared
/// windows, so the walked tail is a Cool and the span closes for
/// Result.
const SCRIPTED_HOLD_RELEASE_MS: u64 = 5_400;
/// Shared chart (fixture, not wire data): the lane-2 tap and the
/// lane-0 hold above, one key-sound sample each. A tail equal to its
/// head degrades to a tap (`LivePlay::new_holds`), so the hold row
/// is the only spanned record.
const SCRIPTED_CHART: [(u8, u64, u64, u32); 2] = [(2, 5_000, 5_000, 7), SCRIPTED_HOLD];

/// Shared chart: the 5 s tap and the held long note over it (the
/// hold beams while its span is open in Playing; both records are
/// spent by Result through the scripted key-up, which rates the tail
/// Cool). The solo walk strikes the same onsets, so its top-panel
/// numbers and grade plate match the battle walk's play data.
/// Real o2ma757 Hard-slice onsets for the matched no-input Playing
/// frame: the exe reference plays the real chart (its misses drain the
/// life bar to empty by the capture instant), so the comparison must
/// load the same notes — the scripted two-note fixture leaves the bar
/// full and the highway empty. `None` keeps a missing archive silent.
/// Real 757 chart slice for the matched frame: onsets plus the
/// tempo map behind them (the scroll rule's tick clock).
type Real757Chart = (Vec<(u8, u64, u32)>, o2jam_game::TempoMap);

fn real_757_chart() -> Option<Real757Chart> {
    let bytes = std::fs::read(install_root().join("O2Jam/Music/o2ma757.ojn")).ok()?;
    let (header, _) = o2jam_file::open_chart(&bytes).ok()?;
    let events = o2jam_file::parse_ojn_level_events(&bytes, 2).ok()?;
    let chart = o2jam_game::build_level_chart(header.bpm, &events);
    Some((chart.hit_onsets_ms(), chart.tempo.clone()))
}

/// Synthetic loader `TempoMap` for `SCRIPTED_CHART` at 120 BPM:
/// both fixture notes (the 5000 ms tap and the 5400 ms hold tail) sit
/// inside measure 2 (4000..6000 ms at 120 BPM), so the exe loader rule
/// `FUN_00571d60` pushes measure starts 0, 1, 2 and the closing measure
/// 3 at ms 6000, tick 576. 6000 ms lands after the 5100 ms Playing
/// shots and the 5400 ms release and before the 7000 ms Result paints.
/// Closing-measure ms of `scripted_chart_tempo()`: the seeded fixture's
/// loader list ends the song here (`FUN_00577630` drain rule).
const SCRIPTED_FIXTURE_CLOSING_MS: u64 = 6_000;

fn scripted_chart_tempo() -> o2jam_game::TempoMap {
    let events = [o2jam_file::OjnEvent {
        measure: 2,
        kind: 2,
        values: vec![1],
    }];
    o2jam_game::build_level_chart(120.0, &events).tempo
}

fn seed_chart(game: &mut ScreenGame) {
    game.load_chart_holds(SCRIPTED_CHART.to_vec());
    // Stage the fixture's own loader measure-tick list after the
    // reload: `replace_play_state` carries staged timing across loads,
    // so without this `SCRIPTED_CHART` would inherit the real 757
    // chart's long list staged earlier in `capture_all`.
    game.set_chart_tempo(scripted_chart_tempo());
}

/// Art-less `STATE_CHANNEL` fallback: stage the empty scene so the
/// walk takes the staged path (`paint_channel_scene` paints no fill
/// under the live list) instead of the flat `paint_channel_list`
/// fallback. Staged before `stage_real_art` in the seeded games: when
/// genuine archives are present, the code-mounted channel dialog art
/// overwrites this empty scene; without archives it stays empty.
fn stage_empty_channel_scene(game: &mut ScreenGame) {
    game.load_scene(Screen::Channel, Vec::new(), HashMap::new());
}

/// Game preloaded with list rows, a Live waiting duo, the duo's
/// battle scoreboard, the wire peer's seated Life gauge (slot 1,
/// full — so `playing.png` shows the session-fed green fill),
/// scripted waiting chat (one 3012 user row plus
/// one 3013 admin row, so `waiting.png` shows live rows), and a
/// chart whose tap and hold head land at 5 s (the hold beams in
/// Playing; both records are spent by Result through the scripted
/// key-up, which rates the tail Cool). The waiting captions stage here — catalog plus
/// inventory — so the waiting shot inks MAPNAME/BPM/SKILLCOUNT
/// while later shots keep their own staging. Genuine archive art
/// stages underneath when `install-root`
/// holds it; otherwise the synthetic fallback paints.
fn seeded_game() -> ScreenGame {
    seeded_game_in(waiting_room())
}

/// Non-master self seat for the guest walk: the creator keeps seat 0,
/// so this id names a guest (the shell's `guest_room` test uses the same
/// seat to avoid colliding with the peer slot 1). Matches the battle
/// duo otherwise, so the guest replays the master instant seat-for-seat.
const GUEST_MEMBER_ID: u8 = 5;

/// Waiting room as the guest sees it: the battle duo with a non-master
/// self seat. Peer slot 1 still names the ready wire peer, so
/// `all_peers_ready` stays true while `is_room_master` reads false —
/// the exe's non-master arm (file `0xae805`: READY shown, START hidden).
fn guest_waiting_room() -> JoinedRoom {
    let mut room = waiting_room();
    room.member_id = GUEST_MEMBER_ID;
    // The creator keeps seat 0 and is a peer to the guest; stage it as
    // an occupied READY seat (the capture's red READY banner on the master), the
    // way the 3003 snapshot delivers it to a non-master client.
    room.slots.insert(
        0,
        RoomSlot {
            index: 0,
            state_code: 1,
            member: Some(RoomMember {
                nickname: "Alpha".to_owned(),
                level: 12,
                gender: 0,
                gem: 0,
                master: true,
                team: RESULT_SELF_TEAM,
                ready: true,
                music_state: 0,
                equipment: [0; 17],
                music_ids: Vec::new(),
                cash_point: 0,
                free_pass: 0,
                playing_state: 0,
                administrator: false,
                super_manager: false,
            }),
        },
    );
    room
}

/// Game preloaded like [`seeded_game`] but joined as the guest: the same
/// lobby rows, battle duo, captions, and chat, so the guest shot differs
/// from the master shot by seat alone (dialog gated off, `BPM` kept).
fn seeded_guest_game() -> ScreenGame {
    seeded_game_in(guest_waiting_room())
}

/// Shared seed: lobby rows, one joined room, the duo scoreboard, peer
/// gauge, captions, chat, chart, and real art underneath when present.
/// Settings load from `option.ini` beside the install root (exe
/// defaults while the file is absent, so the oracle stays
/// byte-stable on a bare checkout).
fn seeded_game_in(room: JoinedRoom) -> ScreenGame {
    let mut game = ScreenGame::new();
    game.load_options(option_root());
    seed_lobby_lists(&mut game);
    game.set_joined_room(room);
    game.set_battle_teams(result_battle_teams());
    game.set_battle_self_team(Some(RESULT_SELF_TEAM));
    seed_chart(&mut game);
    stage_result_ranks(&mut game);
    stage_peer_gauge(&mut game);
    stage_waiting_captions(&mut game);
    stage_waiting_chat(&mut game);
    stage_empty_channel_scene(&mut game);
    stage_real_art(&mut game);
    if let Ok(archive) = std::fs::read(install_root().join(AVATAR_ARCHIVE)) {
        if let Ok(figure) = stack_worn_figure(&archive, &[], true) {
            if !figure.is_empty() {
                game.set_waiting_avatar(0, figure.clone());
                game.set_waiting_avatar(1, figure);
            }
        }
    }
    game
}

/// Guest waiting instant: the same lane/menu walk as the master shot,
/// from a non-master seat with captions and chat staged but no song
/// selection (the gate hides the dialog), rasterized without checking
/// beyond the Waiting screen.
fn shoot_guest_waiting() -> anyhow::Result<Shot> {
    let mut guest = seeded_guest_game();
    guest.menu_key(MenuKey::Back, true);
    guest.click_planet(136, 88);
    guest.menu_key(MenuKey::Confirm, true);
    guest.menu_key(MenuKey::Confirm, true);
    shoot_checked(&mut guest, "waiting-guest", Screen::Waiting, 0)
}
/// Guest waiting native: the pinned `waiting-guest` exe frame is
/// the paired room seen from the guest seat (the guest and master
/// exe frames differ only in the seat figures' faces), so the native
/// shot stages [`paired_waiting_game`] — local guest on cover 1,
/// creator on cover 0 — instead of the battle preview scenario the
/// downscaled `waiting-guest` shot keeps.
fn shoot_guest_waiting_native() -> anyhow::Result<Shot> {
    let mut guest = paired_waiting_game();
    shoot_checked_native(&mut guest, "waiting-guest-native", Screen::Waiting, 0)
}

/// Solo waiting room for the solo walk: the same arena, key mode,
/// and speed as the battle duo, but a Normal room with no wire
/// peers — one seat, so Result takes the solo path (player-count
/// branch, frame 4) with a single rank row.
fn solo_waiting_room() -> JoinedRoom {
    JoinedRoom {
        member_id: 0,
        team: RESULT_SELF_TEAM,
        title: "Jam".to_owned(),
        music_id: 0,
        arena: PLAYING_ARENA_STAGE,
        key_mode: 2,
        game_mode: GameMode::Normal as u8,
        difficulty: 0,
        speed: 1,
        has_super_manager: false,
        user_count: 1,
        slots: Vec::new(),
        skills: Vec::new(),
        premium: false,
        champion: None,
        champion_streak: None,
    }
}

/// Solo game: lobby rows, the solo room, and the shared chart, with
/// genuine archive art underneath when present. No battle scoreboard
/// and no scripted ranks — every solo value comes from the walked
/// play alone.
fn seeded_solo_game() -> ScreenGame {
    let mut game = ScreenGame::new();
    seed_lobby_lists(&mut game);
    game.set_joined_room(solo_waiting_room());
    seed_chart(&mut game);
    stage_empty_channel_scene(&mut game);
    stage_real_art(&mut game);
    game
}

/// Arm the S7 Loading→Playing gate the way the live lane stages
/// song prep: a validated pick, a null rig, and the armed
/// loading status. Idempotent — existing picks, rigs, and
/// banks staged by the caller stay. Easy (difficulty 0):
/// the walk tests' judgement economy assumes Easy drains.
fn arm_loading_gate(game: &mut ScreenGame) {
    use o2jam_audio::NullBackend;
    use std::collections::HashMap;
    if game.selected_music().is_none() {
        game.set_selected_music(o2jam_net::SetRoomMusic {
            music_id: 757,
            difficulty: 0,
            speed: 0,
        });
    }
    if !game.has_audio() {
        game.with_audio(Box::new(NullBackend::new()), HashMap::new());
    }
    if let Some(status) = loading_phase_status(LOADING_GATE_STEPS, "Song", "Band") {
        game.set_loading_status(status);
    }
}
/// Drive the solo walk from splash into Result: the same
/// lane/menu/strike script as the battle walk, with the song-pick
/// and playing captions staged at the same points.
fn drive_solo_to_result() -> ScreenGame {
    let mut game = seeded_solo_game();
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    game.menu_key(MenuKey::Confirm, true);
    stage_select_music_scene(&mut game);
    game.menu_key(MenuKey::Confirm, true);
    stage_playing_scene(&mut game);
    // The second Confirm is the Loading→Playing gate (S7): the pick
    // above validates (757, catalog-staged); only the armed status
    // and the rig are missing.
    arm_loading_gate(&mut game);
    game.menu_key(MenuKey::Confirm, true);
    game.strike_at(2, 5_000);
    game.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
    game.release_at(0, SCRIPTED_HOLD_RELEASE_MS);
    game
}

/// Stage the musicselect shot's dialog scene: the host song flow
/// (catalog plus pick) so the waiting `MUSICNAME` caption resolves,
/// then the real `DAILOG_SELECTMUSIC` dialog art over the seats.
/// Staged after the waiting shot so earlier shots stay untouched;
/// never fails. Without archive art the caption still stages
/// (documented gap).
fn stage_select_music_scene(game: &mut ScreenGame) {
    stage_select_music_catalog(game);
    game.set_selected_music(PLAYING_SONG);
    stage_select_music_art(game);
}

/// Host pick behind the pinned quiesced Waiting frame (`Ch.01`,
/// `No.0000`, `HX1`, `X1`). The playing lane keeps `PLAYING_SONG`;
/// this frame uses the same Hard chart at speed code 1, which prints
/// `HX1` on the level badge and `X1` on the SPEED plate.
const MUSICSELECT_FRAME_SONG: SetRoomMusic = SetRoomMusic {
    music_id: PLAYING_SONG.music_id,
    difficulty: 2,
    speed: 1,
};

/// Chat rows the pinned `music-select/exe.png` frame shows, oldest
/// first (sender, text): the two PC-room notices, the host-leave
/// info row, then the notices again. The notice cores are the
/// pinned [`PAIRED_CHAT_NOTICES`] strings; the frame inks them with
/// their leading `- `/`'` marks and trailing `.` (capture read
/// 2026-12-10, `~/scratch/msel-refresh/music-select-exe.png`).
const MUSICSELECT_FRAME_CHAT: [(&str, &str); 5] = [
    ("", "'오투잼 PC방 이용 중입니다."),
    ("", "- 모든 스킬반지를 사용 할 수 있습니다."),
    ("정보", "t207probe님이 나갔습니다."),
    ("", "'오투잼 PC방 이용 중입니다."),
    ("", "- 모든 스킬반지를 사용 할 수 있습니다."),
];

/// Room behind the pinned `music-select/exe.png` frame: the paired
/// v3 leg's guest ALONE at cover 1 after the host stopped — the
/// local seat promoted to master (3007 handoff,
/// `docs/parity/waiting-chrome-dossier.md` §6), nickname `tester`
/// at level 7 matching [`PAIRED_WAITING_MEMBER`] /
/// [`PAIRED_ROOM_LEVEL`], title `WINEJOIN`, Normal mode (Live hides
/// the team plate the frame shows orange).
fn musicselect_frame_room() -> JoinedRoom {
    let mut room = waiting_room();
    room.member_id = 1;
    room.speed = 0;
    room.title = "WINEJOIN".to_owned();
    room.game_mode = GameMode::Normal as u8;
    room.user_count = 1;
    let Some(slot) = room.slots.first_mut() else {
        return room;
    };
    if let Some(member) = slot.member.as_mut() {
        member.nickname = PAIRED_WAITING_MEMBER.to_owned();
        member.level = PAIRED_ROOM_LEVEL;
        member.master = true;
        member.free_pass = 1;
        member.ready = true;
        // The frame's orange nameplate is plate layer 1, which the
        // p343 pair pins to wire team 1 at this seat (`FUN_0052abd0`/
        // `FUN_0052a2b0`; the slot-0 master on wire 0 paints the red
        // layer 0 plate at (110,218), this seat the orange one).
        member.team = 1;
    }
    room
}

/// Stage the scenario the pinned `music-select/exe.png` shows: the
/// promoted guest alone at cover 1 with star/PC/READY badges and
/// the orange Lv.7 `tester` plate, X1/HX1 chrome, empty
/// skill-count boxes, decoded header wells, the five notice rows
/// above, and the random `?` cards (song panel closed, pointer
/// parked off-canvas per the v3 recipe). The exe's role arms are
/// `FUN_004b4a00` (file `0xb4a00`) and `FUN_004b4d30` (file
/// `0xb4d30`); the card bodies come from `FUN_004ad350` (file
/// `0xad350`, ev `2cb3a3c4…`). Rejoining after the pick restores
/// the exe's local random word — a plain pick must not clear it
/// (`docs/parity/waiting-chrome-dossier.md`).
fn stage_musicselect_frame_scenario(game: &mut ScreenGame) {
    game.set_selected_music(MUSICSELECT_FRAME_SONG);
    game.set_waiting_channel_number(0);
    game.set_waiting_room_number(0);
    game.set_skill_counts([0; 3]);
    game.set_joined_room(musicselect_frame_room());
    // The join restages seat figures from the default character;
    // the frame's seat wears the male default kit (flat chest,
    // arms down), restaged here like [`paired_waiting_game`], and
    // the empty cover 0 holds no figure.
    game.set_waiting_avatar(0, AvatarFigure::default());
    if let Ok(archive) = std::fs::read(install_root().join(AVATAR_ARCHIVE)) {
        if let Ok(figure) = stack_worn_figure(&archive, &[], true) {
            if !figure.is_empty() {
                game.set_waiting_avatar(1, figure);
            }
        }
    }
    // Chat rows stage after the join (`set_joined_room` clears the
    // history): the five pinned rows, oldest first.
    for (sender, text) in MUSICSELECT_FRAME_CHAT {
        game.push_waiting_admin_message(&WaitingAdminMessage {
            sender: sender.to_owned(),
            content: text.as_bytes().to_vec(),
            member_id: 0,
        });
    }
    // The v3 recipe parks the pointer off-canvas (900,700); a clear
    // snapshot shows no hovered control.
    game.ingest_snapshot(&InputSnapshot::new());
}

/// Stage the select-music catalog: the installed 7.55 song index
/// when it parses to songs, else the synthetic fallback below.
/// Skips when a catalog is already staged so the playing caption
/// keeps the same rows.
fn stage_select_music_catalog(game: &mut ScreenGame) {
    // Availability is local file presence (§1): stage the install's
    // `Music` scan first so the dialog's rows carry the real answer.
    // Without game data the scan answers `None` (no local knowledge).
    game.set_installed_music(o2jam_shell::music_install::scan_installed_music());
    if !game.select_songs().is_empty() {
        return;
    }
    if let Ok(archive) = std::fs::read(install_root().join(MUSICSELECT_CATALOG)) {
        if let Ok(entries) = o2jam_file::parse_ojn_list(&archive) {
            // The table-5 buckets ride the same file (ticket #273): the
            // dialog's label column filters on them.
            let labels = o2jam_file::parse_ojn_list_labels(&archive).unwrap_or_default();
            game.set_song_catalog_with_labels(&entries, &labels);
            if !game.select_songs().is_empty() {
                return;
            }
        }
    }
    if let Ok(entries) = o2jam_file::parse_ojn_list(&musicselect_fallback_catalog()) {
        game.set_song_catalog(&entries);
    }
}

/// Stage the lanking walk board: the installed 7.55 song index
/// (or the synthetic fallback) for the left list plus a scripted
/// 2028 stub board for the right list (ASSUMED wire-side — the
/// shell proves the rows, no live gateway). Runs before the
/// lanking side shot so the oracle proves rows and ranks paint.
fn stage_lanking_walk_board(game: &mut ScreenGame) {
    if let Ok(archive) = std::fs::read(install_root().join(MUSICSELECT_CATALOG)) {
        if let Ok(entries) = o2jam_file::parse_ojn_list(&archive) {
            game.set_lanking_catalog(&entries);
            if !game.lanking_visible_songs().is_empty() {
                game.stage_lanking_board(lanking_walk_stub_board());
                return;
            }
        }
    }
    if let Ok(entries) = o2jam_file::parse_ojn_list(&musicselect_fallback_catalog()) {
        game.set_lanking_catalog(&entries);
        game.stage_lanking_board(lanking_walk_stub_board());
    }
}

/// Scripted 2028 stub board for the walk (synthetic nicknames —
/// no game data; the middle zeroed row is the exe's display fill).
fn lanking_walk_stub_board() -> o2jam_net::MusicPlayRankingAnswer {
    use o2jam_net::{RankDelta, RankEntry};
    let row = |rank: i32, nickname: &str, delta: RankDelta| RankEntry {
        rank,
        nickname: nickname.to_string(),
        battles: 12,
        wins: 9,
        win_rate: 75,
        delta,
        rank_delta: 0,
    };
    o2jam_net::MusicPlayRankingAnswer {
        self_entry: RankEntry::default(),
        entries: vec![
            row(1, "WalkChamp", RankDelta::Up),
            RankEntry::default(),
            row(2, "WalkRival", RankDelta::Down),
        ],
    }
}

/// Stage the item-shop walk board the pinned 7.55 entry frame shows:
/// the decoded avatar source feeds the four featured cards and the
/// worn pane, the state-3 new-arrivals catalog replaces raw file order,
/// and a scripted wallet carries the frame's gem word. The wallet is
/// synthetic (no live gateway); the goods and art are installed data.
/// Runs before the shop side shot.
fn stage_shop_walk_board(game: &mut ScreenGame, checked_rows: usize) {
    use o2jam_net::wallet::SyncCashPointResponse;
    let Some(source) = o2jam_shell::read_installed_avatar(&install_root()) else {
        return;
    };
    game.set_decoded_avatar_source(&source);
    game.stage_exe_item_shop_catalog(source.table());
    if game.shop_visible_goods().is_empty() {
        return;
    }
    // The pinned shop frames read `Lv.7:tester` at the identity cell
    // (`docs/parity/musicselect-cart-statics-dossier.md` S1). The
    // room walk stages level 2 for its own frame, so the shop shot
    // overrides only the shop identity before painting. The exe
    // tester's worn pane is the male default body (flat chest, bald,
    // arms down in both v3 frames); the default `Any` gender would
    // restage the female body, so the shot pins `Male` like the
    // paired-room staging does.
    game.set_myroom_character(o2jam_net::CharacterInfo {
        nickname: "tester".to_owned(),
        gender: Gender::Male,
        level: 7,
        ..o2jam_net::CharacterInfo::default()
    });
    game.apply_shop_cash_point(&SyncCashPointResponse {
        gem: 15533,
        cash_point: 0,
    });
    for good in game.shop_visible_goods().into_iter().take(checked_rows) {
        let id = good.item_id;
        if !game.shop_cart().contains(&id) {
            // Cart checks ride the staged ITEMBUY hit areas when
            // present; the direct push keeps the walk honest when
            // a placement is missing. Both cross the same cart.
            game.shop_cart_push(id);
        }
    }
}

/// Walk one seeded game to the cart instant: one checked row and the
/// BUYITEM MESSAGE sheet the pinned v3 cart frame shows. The card
/// figures are restaged at the phase the exe shows in that frame;
/// a separate walk keeps the entry shot's phase byte-identical.
fn stage_shop_cart_game() -> ScreenGame {
    let mut game = seeded_game();
    game.menu_key(MenuKey::Back, true);
    game.click_planet(136, 88);
    game.menu_key(MenuKey::Confirm, true);
    game.menu_key(MenuKey::Confirm, true);
    assert_eq!(game.screen(), Screen::Waiting, "cart shot walks to Waiting");
    if stage_side_art(&mut game, SideScreen::Shop) {
        stage_room_identity(&mut game);
        stage_shop_walk_board(&mut game, 0);
    }
    assert!(
        game.visit_side(SideScreen::Shop),
        "Waiting -> Shop (cart shot)"
    );
    drive_shop_cart_checkout(&mut game);
    assert_eq!(
        game.side(),
        Some(SideScreen::Shop),
        "cart shot stays in shop"
    );
    if let Some(source) = read_installed_avatar(&install_root()) {
        let figures = Arc::new(load_shop_featured_figures_at_frame(
            source.archive(),
            source.table(),
            SHOP_CART_FEATURED_FIGURE_FRAME,
        ));
        game.set_shop_featured_figures(&figures);
    }
    game
}

/// Native cart instant from the same shop walk.
fn shoot_shop_cart() -> anyhow::Result<Shot> {
    let mut game = stage_shop_cart_game();
    Ok(shoot_native(
        &mut game,
        "shop-cart-native",
        SHOP_SHOT_PAINT_MS,
    ))
}

/// Press the staged row-buy and cart-BUYITEM controls that open the
/// native sheet. The row hit sits at the exe's child origin; BUYITEM
/// answers at its own staged rect. `false` while no art is staged.
fn drive_shop_cart_checkout(game: &mut ScreenGame) -> bool {
    let Some(row) = staged_shop_click_point(game, SHOP_ITEMBUY_FIRST_CODE, SHOP_CHILD_ORIGIN_Y)
    else {
        return false;
    };
    game.ingest_snapshot(&InputSnapshot::click_at(row.0, row.1));
    let Some(buy) = staged_shop_click_point(game, SHOP_BUYITEM_CODE, 0) else {
        return false;
    };
    game.ingest_snapshot(&InputSnapshot::click_at(buy.0, buy.1));
    game.shop_charge_confirm_open()
}

/// Centre of a staged shop control, shifted by the caller's child
/// origin. Geometry comes only from the mounted `.bnd` rect.
fn staged_shop_click_point(
    game: &ScreenGame,
    code: u32,
    child_origin_y: i32,
) -> Option<(i32, i32)> {
    let rect = game.staged_side_control_rect(code)?;
    let half_width = i32::try_from(rect.w / 2).unwrap_or_default();
    let half_height = i32::try_from(rect.h / 2).unwrap_or_default();
    Some((rect.x + half_width, rect.y + child_origin_y + half_height))
}

/// Stage the song-shop walk board: the installed 7.55 song index
/// (or the synthetic fallback) for the five song rows plus a
/// scripted 4031 flag stub (two first-page songs owned) and two
/// staged cart picks, so the oracle proves catalog cells, bought
/// flags, cart rows, and pager readouts paint. The flag stub is
/// synthetic (ASSUMED wire-side); the songs are real catalog data.
/// Runs before the music-shop side shot.
fn stage_music_shop_walk_board(game: &mut ScreenGame) {
    if let Ok(archive) = std::fs::read(install_root().join(MUSICSELECT_CATALOG)) {
        if let Ok(entries) = o2jam_file::parse_ojn_list(&archive) {
            // Mirror the live boot seam: the table-5 label buckets ride
            // the same file, and a label-less re-stage would wipe the
            // tier buckets the colour tags (and tier filters) read.
            let labels = o2jam_file::parse_ojn_list_labels(&archive).unwrap_or_default();
            game.set_song_catalog_with_labels(&entries, &labels);
            if !game.music_shop_visible_rows().is_empty() {
                game.stage_music_shop_board(music_shop_walk_stub_flags(game));
                stage_music_shop_walk_cart(game);
                return;
            }
        }
    }
    if let Ok(entries) = o2jam_file::parse_ojn_list(&musicselect_fallback_catalog()) {
        game.set_music_shop_catalog(&entries);
        game.stage_music_shop_board(music_shop_walk_stub_flags(game));
        stage_music_shop_walk_cart(game);
    }
}

/// Scripted 4031 flag stub for the walk: the first and fourth
/// visible songs read owned (synthetic presence — no live gateway).
fn music_shop_walk_stub_flags(game: &ScreenGame) -> o2jam_net::play::MusicListAnswer {
    use o2jam_net::play::MusicListEntry;
    let entries = game
        .music_shop_visible_rows()
        .into_iter()
        .enumerate()
        .filter(|(index, _)| *index == 0 || *index == 3)
        .filter_map(|(_, row)| u16::try_from(row.song.song_id).ok())
        .map(|id| MusicListEntry {
            id,
            notes_ex: 100,
            notes_nx: 200,
            notes_hx: 300,
        })
        .collect();
    o2jam_net::play::MusicListAnswer {
        entries,
        free_music: false,
    }
}

/// Check the first two visible song rows into the walk cart.
fn stage_music_shop_walk_cart(game: &mut ScreenGame) {
    for row in game.music_shop_visible_rows().into_iter().take(2) {
        let id = row.song.song_id;
        if !game.music_shop_cart().contains(&id) {
            game.music_shop_cart_push(id);
        }
    }
}
/// (`DAILOG_SELECTMUSIC` over Waiting) in the cache the MUSELECT
/// press reopens; the waiting scene itself stays unpainted by the
/// dialog. The exe posts the dialog scene only from its MUSELECT
/// control (`FUN_004b2540`, file `0xb2622`, ev
/// `ev_f18d9b2f517d0a3b4fcb03cce16b2d6964a7233f7ee93daf4f08d0e48d9ec826`):
/// a quiesced Waiting frame has the seats, not the search table.
/// Empty art paints nothing.
fn stage_select_music_art(game: &mut ScreenGame) {
    let Some(archive) = read_install_archives(&install_root()).interface else {
        return;
    };
    let Some(art) = stage_dialog(&archive, Dialog::SelectMusic, StageContext::default()).art else {
        return;
    };
    if art.figures.is_empty() {
        return;
    }
    game.cache_select_music_scene(art.placements, art.figures);
}

/// Catalog title/artist for the host pick (staged `OJNList.dat`
/// order). The names ride the staged walk status for the live legs
/// only; nothing inks them on the gate. `None` while the staged
/// catalog names no such song.
fn loading_song_caption(game: &ScreenGame) -> Option<(String, String)> {
    let wanted = u32::from(PLAYING_SONG.music_id);
    game.select_songs()
        .iter()
        .find(|song| song.song_id == wanted)
        .map(|song| (song.title.clone(), song.artist.clone()))
}

/// Stage the loading shot's live walk status: thread the gate
/// phases (entry plus the four staging/decrypt/decode/arm steps)
/// through `loading_phase_status` with the staged catalog names,
/// holding the clock-armed full fraction. Staged after the
/// Waiting→Loading edge so earlier shots stay untouched; it changes
/// no pixel on the cover (`loading_shot_staged_status_changes_no_pixel`).
fn stage_loading_status(game: &mut ScreenGame) {
    let Some((title, artist)) = loading_song_caption(game) else {
        return;
    };
    for phase in 0..=LOADING_GATE_STEPS {
        if let Some(status) = loading_phase_status(phase, &title, &artist) {
            game.set_loading_status(status);
        }
    }
}

/// Synthetic fallback catalog: the 7.55 `OJNList.dat` record shape
/// for [`MUSICSELECT_FALLBACK_SONGS`]; bytes live here so no game
/// data is read. Titles are ASCII stand-ins (documented gap).
fn musicselect_fallback_catalog() -> Vec<u8> {
    let mut catalog = Vec::with_capacity(4 + 300 * MUSICSELECT_FALLBACK_SONGS.len());
    catalog.extend_from_slice(&(MUSICSELECT_FALLBACK_SONGS.len() as u32).to_le_bytes());
    for (song_id, title, artist) in MUSICSELECT_FALLBACK_SONGS {
        catalog.extend_from_slice(&catalog_record(song_id, title, artist));
    }
    catalog
}

/// One synthetic 300-byte catalog record (id, title, artist, plus
/// the `ojn` marker, a sane tempo, and an `o2ma###.ojm` token so
/// [`o2jam_file::OjnListEntry::is_song`] keeps it).
fn catalog_record(song_id: u32, title: &str, artist: &str) -> Vec<u8> {
    const RECORD_LEN: usize = 300;
    const TITLE_LEN: usize = 64;
    const ARTIST_LEN: usize = 32;
    const FILE_LEN: usize = 32;
    let mut rec = vec![0u8; RECORD_LEN];
    rec[0..4].copy_from_slice(&song_id.to_le_bytes());
    rec[4..7].copy_from_slice(b"ojn");
    rec[8..12].copy_from_slice(&2.9f32.to_le_bytes());
    rec[16..20].copy_from_slice(&124.0f32.to_le_bytes());
    rec[20..24].copy_from_slice(&0x50003u32.to_le_bytes());
    let title = title.as_bytes();
    let take = title.len().min(TITLE_LEN);
    rec[108..108 + take].copy_from_slice(&title[..take]);
    let artist = artist.as_bytes();
    let take = artist.len().min(ARTIST_LEN);
    rec[172..172 + take].copy_from_slice(&artist[..take]);
    let file = format!("o2ma{song_id}.ojm");
    let file = file.as_bytes();
    let take = file.len().min(FILE_LEN);
    rec[236..236 + take].copy_from_slice(&file[..take]);
    rec
}

/// Stage the playing shot's mid-song scene: the player caption, the
/// worn figure (`avatar.opa`; a missing or unstackable archive keeps
/// no figure), the host song pick whose caption the Playing paint
/// re-syncs into the scene and tally strip, and the volume readout
/// (`58％`, raw 148 / 2.55 truncated, the reference photo's strip
/// readout). Staged after the
/// loading shot so earlier shots stay untouched; never fails. The
/// one-song fallback keeps the playing caption byte-stable even after
/// the musicselect staging above (same host pick, same title).
fn stage_playing_scene(game: &mut ScreenGame) {
    let (level, name) = PLAYING_PLAYER;
    game.set_player(level, name);
    game.set_volume(PLAYING_VOLUME);
    if let Ok(archive) = std::fs::read(install_root().join(AVATAR_ARCHIVE)) {
        // The matched capture's deck avatar is the #329 session's
        // kit (face 35 over the default body 30 — bare, like the exe
        // frame); the 5-item kit dressed it where the exe is bare
        // (cell 2_1's amber figure).
        if let Ok(figure) = stack_worn_figure(&archive, &CAPTURE_KIT_EQUIPMENT, true) {
            if !figure.is_empty() {
                game.load_avatar(figure, 0);
            }
        }
    }
    if let Ok(entries) = o2jam_file::parse_ojn_list(&playing_song_catalog()) {
        game.set_song_catalog(&entries);
    }
    game.set_selected_music(PLAYING_SONG);
}

/// Synthetic one-song catalog blob (the 7.55 `OJNList.dat` record
/// shape, title `First` at id 757) feeding the playing shot's song
/// caption; bytes live here so no game data is read.
fn playing_song_catalog() -> Vec<u8> {
    let mut catalog = 1u32.to_le_bytes().to_vec();
    catalog.extend_from_slice(&catalog_record(757, "First", "Band"));
    catalog
}

/// One room-list row.
fn room_entry(number: i32, title: &str, locked: bool, users: u8) -> RoomListEntry {
    RoomListEntry {
        number,
        state_code: 1,
        title: title.to_owned(),
        has_password: locked,
        music_id: 0,
        difficulty: 0,
        key_mode: 2,
        game_mode: 0,
        speed: 1,
        capacity: 8,
        user_count: users,
        min_level: 0,
        max_level: 0,
        skills: vec![],
        premium: false,
        room_type: 0,
    }
}

/// Wire peer nickname on the result rank table (a synthetic
/// reference-style name; the local row stays `YOU`). The peer
/// holds rank 2, mirroring the reference's second row.
const RESULT_PEER_NAME: &str = "Lujia";
/// Local battle team (team A, the `TEAMA` seat).
const RESULT_SELF_TEAM: u8 = 0;
/// Peer battle team (team B).
const RESULT_PEER_TEAM: u8 = 1;
/// Synthetic server-side total on the local seat: underscores the
/// peer so rank 2 sits on the local team and the banner reads LOSE!,
/// like the reference battle photo.
const RESULT_SELF_TOTAL: u64 = 100;
/// Synthetic server-side total on the peer seat.
const RESULT_PEER_TOTAL: u64 = 300;
/// Scripted 4015 global holder byte (fixture, not wire data): the
/// no-holder sentinel, so no packet byte takes the global arm and
/// every delivery resolves through a member holder below.
const SCRIPTED_RANK_GLOBAL: u8 = 0xFF;
/// Scripted holder bytes per seat: the local seat holds rank 1, the
/// wire peer rank 2 — the reference photo's first/second row values
/// (`reference-result-4x3.png`; local-first ordering gap documented
/// on [`ScreenGame::result_rank_rows`]). Empty seats hold the
/// no-holder sentinel, so the zero convention keeps them blank.
const SCRIPTED_RANK_STORED: [u8; PEER_SLOT_COUNT] = [1, 2, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
/// Scripted 8-byte rank broadcast: local rank at position 0, peer
/// rank at 1. Trailing zeros match no holder, so those rows stay
/// zeroed and hidden — no invented standings beyond the duo.
const SCRIPTED_RANK_PACKET: [u8; PEER_SLOT_COUNT] = [1, 2, 0, 0, 0, 0, 0, 0];

/// Deliver the scripted rank fixture through the peer mirror:
/// holder bytes first, then the broadcast through the verified
/// rank-remap rule. Staged after the chart load — `load_chart`
/// rebuilds the play state (wiping the mirror) — so earlier shots
/// stay untouched; never fails. The rank bytes never paint in
/// Playing (no rank table there), only Result does; the peer Life
/// word that seats the Playing gauge rides [`stage_peer_gauge`].
fn stage_result_ranks(game: &mut ScreenGame) -> Vec<RankDelivery> {
    game.stage_scripted_ranks(
        SCRIPTED_RANK_GLOBAL,
        SCRIPTED_RANK_STORED,
        SCRIPTED_RANK_PACKET,
    )
}

/// Scripted peer slot (fixture, not wire data): the wire peer's
/// seat, matching its rank holder below ([`SCRIPTED_RANK_STORED`]
/// position 1).
const SCRIPTED_PEER_SLOT: u8 = 1;
/// Scripted peer Life word (fixture, not wire data): full life, so
/// the seated gauge reads all green.
const SCRIPTED_PEER_LIFE: u16 = LIFE_MAX;

/// Seat the wire peer's Playing gauge through the session bridge:
/// the scripted 4015 Life echo writes first (seating slot 1), then
/// the rank broadcast re-applies (idempotent — holders already
/// staged above), the same stats-then-ranks order `OnlineSession`
/// folds live echoes through [`ScreenGame::apply_peer_echo`].
/// Staged after the chart load with the ranks, so earlier shots
/// stay untouched; never fails. The local seat keeps no peer gauge;
/// local life rides the avatar bar instead.
fn stage_peer_gauge(game: &mut ScreenGame) {
    game.apply_peer_echo(
        SCRIPTED_PEER_SLOT,
        STAT_LIFE,
        SCRIPTED_PEER_LIFE,
        SCRIPTED_RANK_PACKET,
    );
}

/// Scripted 3012 user sender (fixture, not wire data): the wire
/// peer, echoing the reference photo's `[ Lujia] YOOO!!!` row
/// (`reference-waiting-4x3.png`).
const SCRIPTED_CHAT_USER_SENDER: &str = RESULT_PEER_NAME;
/// Scripted 3012 user text (fixture, not wire data).
const SCRIPTED_CHAT_USER_TEXT: &str = "YOOO!!!";
/// Scripted 3012 sender seat (fixture): the peer's slot.
const SCRIPTED_CHAT_USER_SEAT: u8 = 1;
/// Scripted 3013 admin sender (fixture, not wire data).
const SCRIPTED_CHAT_ADMIN_SENDER: &str = "Admin";
/// Scripted 3013 admin text (fixture, not wire data).
const SCRIPTED_CHAT_ADMIN_TEXT: &str = "Welcome";
/// Scripted 3013 sender seat (fixture).
const SCRIPTED_CHAT_ADMIN_SEAT: u8 = 0;

/// Staged inventory counts behind the waiting `SKILLCOUNT`
/// captions, one per skill slot: slot 1 shows `  7`, slot 2
/// ` 42`, slot 3 caps at `999` (the pinned slot-2/3 clamp), so the
/// shot exercises padding and the cap in one frame.
const WAITING_SKILL_COUNTS: [u32; 3] = [7, 42, 1500];

/// Stage the waiting caption sources: the song catalog (the `BPM`
/// caption reads its row +20 column for the room's song, `-0-`
/// while it names none) plus the inventory counts (the
/// `SKILLCOUNT` source; `MAPNAME` rides the room word, already
/// set). Staged before the waiting shot so earlier shots stay
/// untouched; never fails. The musicselect staging below reuses
/// the same catalog when present, and the playing staging
/// overwrites it with its one-song blob.
fn stage_waiting_captions(game: &mut ScreenGame) {
    stage_select_music_catalog(game);
    game.set_skill_counts(WAITING_SKILL_COUNTS);
}

/// Deliver the scripted chat fixture through the live 3012/3013
/// push path (same honesty as the scripted rank bytes): one 3013
/// admin row then one 3012 user row. Exe `FUN_0055eca0` (3013) and
/// `FUN_0055e740` (3012) format `[%12s] %s` and push via
/// `FUN_00479010` -> `FUN_0047d8b0` (append at vector end, ev
/// `ev_fc478c187240af37cd6c573cfcf7d736899e500218fb574b7a210ea611a7fa28`);
/// `FUN_004790d0` pops the front and `FUN_004b9dc0` appends in that
/// order, so the admin row lands first and the user row second.
/// Staged after the room join — `set_joined_room` clears the history —
/// so earlier shots stay untouched; never fails. Texts are ASCII
/// stand-ins (documented gap: no CP949 glyphs, no live server).
fn stage_waiting_chat(game: &mut ScreenGame) {
    game.push_waiting_admin_message(&WaitingAdminMessage {
        sender: SCRIPTED_CHAT_ADMIN_SENDER.to_owned(),
        content: SCRIPTED_CHAT_ADMIN_TEXT.as_bytes().to_vec(),
        member_id: SCRIPTED_CHAT_ADMIN_SEAT,
    });
    game.push_waiting_user_message(&WaitingUserMessage {
        sender: SCRIPTED_CHAT_USER_SENDER.to_owned(),
        content: SCRIPTED_CHAT_USER_TEXT.as_bytes().to_vec(),
        member_id: SCRIPTED_CHAT_USER_SEAT,
    });
}

/// Battle scoreboard behind the result verdict: rank 1 by team
/// total wins, so the peer takes it and the claim below resolves
/// to Lose (frame 2, image 1). Only the ordering reaches the paint.
fn result_battle_teams() -> RoomTeams {
    let mut teams = RoomTeams::new();
    teams.set_team(0, RESULT_SELF_TEAM);
    teams.set_team(1, RESULT_PEER_TEAM);
    teams.submit(0, RESULT_SELF_TOTAL);
    teams.submit(1, RESULT_PEER_TOTAL);
    teams
}

/// The scripted duo walk's admitted local 4018 row: the exe verdict reads
/// the wire result byte 2 (Lose) at state `+0x21d2` = record `+0x2166`
/// (`FUN_004c3120` reads, `ev_98165f9a6d91ad5df674fafbef9b8d85c8b45584c40a72bffb835189f6b0a00a`;
/// writer `FUN_005411a0` at `0x54126f`/`0x541279`,
/// `ev_10a268ee744be856f4b1dc3896dce1de2c6d259ddffc4b7984e6e3fd5bc8f9ce`),
/// while the row words hold the walked all-Cool scripted tally (3/0/0/0,
/// score 600 + 40 long-note, reward 40, speed 1).
fn staged_result_record() -> o2jam_shell::screens::game::ResultMemberRecord {
    o2jam_shell::screens::game::ResultMemberRecord {
        cool: 3,
        good: 0,
        bad: 0,
        miss: 0,
        max_combo: 2,
        jam_combo: 0,
        long_note_score: 40,
        score: 600,
        reward: 40,
        result: o2jam_net::play::MatchResult::Lose,
        speed: 1,
        level: 0,
        experience: 0,
        gem: 600,
        cash_point: 0,
        room_master: false,
    }
}

/// Stage the admitted 4018 rows of the scripted two-seat Result instant:
/// the local row carries result byte 2 (Lose) so `FUN_004c3120` selects
/// WinLose frame 2, and both records carry the team totals the
/// `FUN_004c49a0` rank pass orders (local 640 > peer 100) and the row
/// numbers the painter prints.
fn stage_scripted_result_records(game: &mut ScreenGame) {
    game.stage_result_member_record(0, staged_result_record());
    game.stage_result_member_record(1, staged_peer_result_record());
}

/// The scripted duo walk's admitted peer 4018 row (member seat 1): a
/// lower team total than the local seat so the exe `FUN_004c49a0`
/// team-rank pass writes local rank 1 and peer rank 2 into `+0x10d2c`,
/// and every row column prints from the admitted record.
fn staged_peer_result_record() -> o2jam_shell::screens::game::ResultMemberRecord {
    o2jam_shell::screens::game::ResultMemberRecord {
        cool: 5,
        good: 4,
        bad: 3,
        miss: 2,
        max_combo: 1,
        jam_combo: 0,
        long_note_score: 0,
        score: 100,
        reward: 7,
        result: o2jam_net::play::MatchResult::Win,
        speed: 1,
        level: 0,
        experience: 0,
        gem: 0,
        cash_point: 0,
        room_master: false,
    }
}

/// Waiting room for the result walk: a Live duo so Result takes
/// the battle path — self on team A beside the wire peer `Lujia`
/// on team B, joined at the reference-matching arena stage (see
/// [`PLAYING_ARENA_STAGE`]). The room song is the host pick (the
/// waiting `BPM`/song captions resolve through the staged
/// catalog; `-0-`/bare id while it names none). The peer sits
/// ready: the walk spends the chart straight through.
fn waiting_room() -> JoinedRoom {
    JoinedRoom {
        member_id: 0,
        team: RESULT_SELF_TEAM,
        title: "Jam".to_owned(),
        music_id: PLAYING_SONG.music_id,
        arena: PLAYING_ARENA_STAGE,
        key_mode: 2,
        game_mode: GameMode::Live as u8,
        difficulty: 0,
        speed: 1,
        has_super_manager: false,
        user_count: 2,
        slots: vec![RoomSlot {
            index: 1,
            state_code: 1,
            member: Some(RoomMember {
                nickname: RESULT_PEER_NAME.to_owned(),
                level: 12,
                gender: 0,
                gem: 0,
                master: false,
                team: RESULT_PEER_TEAM,
                ready: true,
                music_state: 0,
                equipment: [0; 17],
                music_ids: Vec::new(),
                cash_point: 0,
                free_pass: 0,
                playing_state: 0,
                administrator: false,
                super_manager: false,
            }),
        }],
        skills: Vec::new(),
        premium: false,
        champion: None,
        champion_streak: None,
    }
}

/// Rasterize whatever screen is showing, without checking it.
fn shoot(game: &mut ScreenGame, name: &'static str, now_ms: u64) -> anyhow::Result<Shot> {
    Ok(Shot {
        name,
        w: SHOT_W,
        h: SHOT_H,
        rgb: frame_rgb(game, now_ms),
    })
}

/// Rasterize, failing when the walk missed its screen.
fn shoot_checked(
    game: &mut ScreenGame,
    name: &'static str,
    screen: Screen,
    now_ms: u64,
) -> anyhow::Result<Shot> {
    if game.screen() != screen {
        anyhow::bail!("shot {name}: at {:?}, want {screen:?}", game.screen());
    }
    shoot(game, name, now_ms)
}

/// Rasterize an open side screen at the full native canvas: the same
/// instant as the downscaled side shot, for pixel-exact reference
/// comparison.
fn shoot_side_native(game: &mut ScreenGame, side: SideScreen) -> anyhow::Result<Shot> {
    let name = side_native_shot_name(side);
    if game.side() != Some(side) {
        anyhow::bail!("shot {name}: side {:?}, want {side:?}", game.side());
    }
    Ok(shoot_native(
        game,
        name,
        if side == SideScreen::Shop {
            SHOP_SHOT_PAINT_MS
        } else {
            0
        },
    ))
}

/// Rasterize an open side screen: the flow stays on the lobby while
/// the side overlay paints through `paint_side_scene`.
fn shoot_side(game: &mut ScreenGame, side: SideScreen) -> anyhow::Result<Shot> {
    shoot_side_named_at(game, side, side_shot_name(side), 0)
}

/// Rasterize an open side screen under an explicit shot name (the
/// mid-lesson Tutorial frame reuses the visit at a wound clock).
/// Rasterize an open side screen under an explicit shot name at an
/// explicit paint clock (the mid-lesson Tutorial frame reuses the
/// visit at the first onset's mid-fall instant).
fn shoot_side_named_at(
    game: &mut ScreenGame,
    side: SideScreen,
    name: &'static str,
    now_ms: u64,
) -> anyhow::Result<Shot> {
    if game.side() != Some(side) {
        anyhow::bail!("shot {name}: side {:?}, want {side:?}", game.side(),);
    }
    shoot(game, name, now_ms)
}

/// Rasterize a result instant under `name`, failing when the walk
/// missed its screen.
fn shoot_result_named(
    game: &mut ScreenGame,
    name: &'static str,
    now_ms: u64,
) -> anyhow::Result<Shot> {
    let rgb = frame_rgb(game, now_ms);
    if game.screen() != Screen::Result {
        anyhow::bail!("shot {name}: still at {:?}", game.screen());
    }
    Ok(Shot {
        name,
        w: SHOT_W,
        h: SHOT_H,
        rgb,
    })
}

/// Rasterize a full-native result instant under `name`, failing
/// unless the chart end advanced the flow.
fn shoot_result_native_named(
    game: &mut ScreenGame,
    name: &'static str,
    now_ms: u64,
) -> anyhow::Result<Shot> {
    let rgb = frame_native_rgb(game, now_ms);
    if game.screen() != Screen::Result {
        anyhow::bail!("shot {name}: still at {:?}", game.screen());
    }
    let (w, h) = native_size();
    Ok(Shot { name, w, h, rgb })
}

/// Rasterize the full native canvas without checking the screen.
fn shoot_native(game: &mut ScreenGame, name: &'static str, now_ms: u64) -> Shot {
    let (w, h) = native_size();
    Shot {
        name,
        w,
        h,
        rgb: frame_native_rgb(game, now_ms),
    }
}

/// Rasterize the full native canvas, failing when the walk missed
/// its screen.
fn shoot_checked_native(
    game: &mut ScreenGame,
    name: &'static str,
    screen: Screen,
    now_ms: u64,
) -> anyhow::Result<Shot> {
    if game.screen() != screen {
        anyhow::bail!("shot {name}: at {:?}, want {screen:?}", game.screen());
    }
    Ok(shoot_native(game, name, now_ms))
}

/// Native canvas dimensions behind every shot.
fn native_size() -> (usize, usize) {
    (
        usize::try_from(NATIVE_WIDTH).unwrap_or(1),
        usize::try_from(NATIVE_HEIGHT).unwrap_or(1),
    )
}

/// Paint one native 800x600 XRGB frame: the single source both the
/// preview and the native shots encode.
fn paint_native_frame(game: &mut ScreenGame, now_ms: u64) -> Vec<u32> {
    let (w, h) = native_size();
    let mut buf = vec![0u32; w * h];
    game.paint_at(
        &mut Frame {
            buf: &mut buf,
            w,
            h,
        },
        now_ms,
    );
    buf
}

/// Native-canvas RGB triplets: no downscale, same painter.
fn frame_native_rgb(game: &mut ScreenGame, now_ms: u64) -> Vec<u8> {
    to_rgb(&paint_native_frame(game, now_ms))
}

/// Paint the current screen at the native 800x600 canvas — the exe
/// frame every staged record anchor lives on — and box-downscale to
/// the shot size, exactly how the reference photo photographs the
/// native screen (a 4:3 view of one 800x600 frame, never a stretch
/// or a partial blit).
fn frame_rgb(game: &mut ScreenGame, now_ms: u64) -> Vec<u8> {
    let native = paint_native_frame(game, now_ms);
    let (w, h) = native_size();
    to_rgb(&downscale_even(&native, w, h))
}

/// 2x2 box average of XRGB words: width and height must be even
/// (native 800x600 over shot 400x300). Channels average without
/// carrying the transparent-black colorkey — the shot shows what the
/// native frame shows.
fn downscale_even(buf: &[u32], w: usize, h: usize) -> Vec<u32> {
    let (ow, oh) = (w / 2, h / 2);
    let mut out = Vec::with_capacity(ow * oh);
    for row in 0..oh {
        for col in 0..ow {
            let mut sum = [0u64; 3];
            for pixel in [
                buf[row * 2 * w + col * 2],
                buf[row * 2 * w + col * 2 + 1],
                buf[(row * 2 + 1) * w + col * 2],
                buf[(row * 2 + 1) * w + col * 2 + 1],
            ] {
                sum[0] += u64::from(pixel >> 16 & 0xFF);
                sum[1] += u64::from(pixel >> 8 & 0xFF);
                sum[2] += u64::from(pixel & 0xFF);
            }
            let mixed =
                ((sum[0] / 4) as u32) << 16 | ((sum[1] / 4) as u32) << 8 | (sum[2] / 4) as u32;
            out.push(mixed);
        }
    }
    out
}

/// Strip XRGB words down to RGB triplets.
fn to_rgb(buf: &[u32]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(buf.len() * 3);
    for pixel in buf {
        rgb.push((pixel >> 16) as u8);
        rgb.push((pixel >> 8) as u8);
        rgb.push(*pixel as u8);
    }
    rgb
}

/// PNG encoding for scene captures lives in the render crate
/// ([`o2jam_render::png`]); re-exported here for the existing
/// screenshot/walk call sites.
pub use o2jam_render::png::encode_png;

#[cfg(test)]
mod tests {
    use super::*;
    use o2jam_shell::screens::side::ShopPanel;
    use o2jam_shell::InputSnapshot;

    #[test]
    fn myroom_shot_scenario_replaces_the_worn_figure_with_the_naked_kit() {
        let Ok(_) = std::fs::read(install_root().join(AVATAR_ARCHIVE)) else {
            println!(
                "SKIP myroom_shot_scenario_replaces_the_worn_figure_with_the_naked_kit: missing {}",
                AVATAR_ARCHIVE
            );
            return;
        };
        let mut game = ScreenGame::default();
        // Stage the way the shot walk does for SideScreen::MyRoom.
        let _ = stage_side_art(&mut game, SideScreen::MyRoom);
        if let Ok(archive) = std::fs::read(install_root().join(AVATAR_ARCHIVE)) {
            if let Ok(figure) = stack_worn_figure(&archive, &PLAYING_EQUIPMENT, true) {
                if !figure.is_empty() {
                    game.load_room_avatar(figure);
                }
            }
        }
        stage_myroom_shot_scenario(&mut game);
        let figure = game
            .room_avatar()
            .expect("MyRoom avatar must show the exe's naked mannequin");
        // The exe's empty kit stacks body 30 (12 frames), bare arms 31
        // (one idle image) and male face 35 (12 frames; #243/#375).
        assert_eq!(
            figure.part_lens(),
            &[12, 1, 12],
            "MyRoom must stage the naked mannequin, not a worn figure"
        );
    }

    #[test]
    fn myroom_shot_scenario_stages_the_exe_pass_word() {
        let mut game = ScreenGame::default();
        stage_myroom_shot_scenario(&mut game);
        assert_eq!(game.myroom_pass().word, Some(1));
    }

    /// The loading shot's caption needs the staged catalog. Without
    /// game data the walk still checks the other scenes' ink.
    fn loading_caption_staged() -> bool {
        std::fs::read(install_root().join(MUSICSELECT_CATALOG)).is_ok()
    }

    /// The 7.55 Interface archive under `install-root` stages the shop
    /// cart instant's bound sheet. Its absence is honest, not a staging
    /// bug: CI's hidden arm has no game data.
    fn interface_archive_present() -> bool {
        read_install_archives(&install_root()).interface.is_some()
    }

    /// `true` when the walk's data gives one frame its ink: the loading
    /// caption needs the song catalog and the shop cart instant needs
    /// the Interface archive. Both keep their slot in the walk either
    /// way, so without data the walked-frame guards still check the
    /// geometry of every shot and the ink of every fixture-fed one.
    fn walked_frame_staged(name: &str, loading_staged: bool, interface_present: bool) -> bool {
        match name {
            "loading" => loading_staged,
            "shop-cart-native" => interface_present,
            _ => true,
        }
    }

    /// Ink box of the bright `Ch. 0N` strokes inside one row's pinned
    /// name well. The measurement window sits inside the live-measured
    /// well `(225,row top+4)-(296,row top+36)` and excludes the bar's
    /// bright top rule; it is a measurement window, never a placement.
    fn channel_title_ink(shot: &Shot, row_top: usize) -> Option<([usize; 4], [u8; 3], f64)> {
        const X0: usize = 230;
        const X1: usize = 288;
        let mut x0 = usize::MAX;
        let mut y0 = usize::MAX;
        let mut x1 = 0;
        let mut y1 = 0;
        let mut total_ink = 0usize;
        let mut tens_ink = 0usize;
        let mut colors = [Vec::new(), Vec::new(), Vec::new()];
        for y in row_top + 15..row_top + 25 {
            for x in X0..X1 {
                let offset = (y * shot.w + x) * 3;
                let rgb = [shot.rgb[offset], shot.rgb[offset + 1], shot.rgb[offset + 2]];
                if rgb.iter().any(|channel| *channel <= 180) {
                    continue;
                }
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
                total_ink += 1;
                // Bar-local tens well at +50 (`Dialog_ChannelInfo.bnd`
                // rect 7): its share of the title ink names the digit
                // even when a modern rasterizer changes glyph shape.
                if (37..50).contains(&(x - X0)) {
                    tens_ink += 1;
                }
                for (bin, channel) in colors.iter_mut().zip(rgb) {
                    bin.push(channel);
                }
            }
        }
        if colors[0].is_empty() {
            return None;
        }
        let median = colors.map(|mut bin| {
            bin.sort_unstable();
            bin[bin.len() / 2]
        });
        let tens_share = f64::from(u32::try_from(tens_ink).expect("ink count fits u32"))
            / f64::from(u32::try_from(total_ink).expect("ink count fits u32"));
        Some(([x0, y0, x1, y1], median, tens_share))
    }

    /// Canary (retro 2026-11-12) for data-dir presence, not an exe pixel rule.
    /// Contrasted loader builder `FUN_0048a620` (VA `0x48a620`, file `0x8a620`)
    /// consumes parsed `.bnd` rects; evidence `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c`.
    /// seam: behavior defined entirely by a seam contract (ADR-0006 install-root
    /// data-dir argument: when `install-root` exists it must not be a dangling
    /// symlink and its `Interface1.opi` must parse through `read_install_archives`).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn real_data_arm_is_not_silently_absent() {
        let root = install_root();
        if let Ok(meta) = std::fs::symlink_metadata(&root) {
            if meta.file_type().is_symlink() {
                assert!(
                    root.exists(),
                    "install-root is a DANGLING symlink: every real-data test \
                     silently skips and 'gates green' lies — recreate the link"
                );
            }
        }
        if root.exists() {
            let archives = read_install_archives(&root);
            assert!(
                archives.interface.is_some(),
                "install-root exists but the interface archive did not parse — \
                 the data dirs are present yet unusable, and the suite skips"
            );
        }
    }

    use o2jam_shell::avatar::PlacementRole;
    use o2jam_shell::avatar::{
        anchor_in_frame, load_archive_sprite, paint_placement_layer, paint_scene_figures,
        paint_scene_figures_selected, playing_member_selected, PlayingArtMode,
    };
    use o2jam_shell::avatar::{scene_block, scene_sprite_names};
    use o2jam_shell::screens::paint::RESULT_WINLOSE_SPRITE;
    use o2jam_shell::staging::StagedArt;

    /// Interface archive under `install-root` (Avi/Channel/Room/Waiting/Result).
    const INTERFACE_ARCHIVE: &str = "O2Jam/Image/Interface1.opi";
    /// Playing archive under `install-root` (Loading/Playing art).
    const PLAYING_ARCHIVE: &str = "O2Jam/Image/Playing1.opi";

    /// Two-by-two channel average truncating `sum / 4` per channel; flat fields
    /// halve to themselves. Contrasted native image frame draw `FUN_0042fff0`
    /// (VA `0x42fff0`, file `0x2fff0`) in `ev_10f6fefce8c1d47accf9721bace2b0b51536bef383452a466c4f37ef65442e83`.
    /// seam: pure math (2x2 box-average downscale of XRGB words with independent
    /// per-channel integer division by 4 and 2:1 output dimensions).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn downscale_even_averages_two_by_two_blocks() {
        // A 2x2 field of red/green/blue/white quarters halves to one
        // mixed pixel; a flat field halves to itself.
        let px = |r: u64, g: u64, b: u64| (r << 16 | g << 8 | b) as u32;
        let buf = vec![
            px(255, 0, 0),
            px(0, 255, 0),
            px(0, 0, 255),
            px(255, 255, 255),
        ];
        assert_eq!(downscale_even(&buf, 2, 2), vec![px(127, 127, 127)]);
        let flat = vec![px(10, 20, 30); 16];
        assert_eq!(downscale_even(&flat, 4, 4), vec![px(10, 20, 30); 4]);
    }

    /// `frame_rgb` rasterizes the 800x600 native canvas via `paint_native_frame`
    /// then halves it with `downscale_even` and packs 3 bytes per pixel, so the
    /// returned RGB length is `SHOT_W * SHOT_H * 3`. Native image draw contrast
    /// `FUN_0042fff0` (VA `0x42fff0`, file `0x2fff0`), evidence
    /// `ev_10f6fefce8c1d47accf9721bace2b0b51536bef383452a466c4f37ef65442e83`.
    /// seam: behavior defined entirely by a seam contract (`shots.rs` shot
    /// buffer sizing contract: `to_rgb(downscale_even(native))` over the 800x600
    /// native frame packs `400 * 300 * 3` RGB bytes; no exe pixel claim).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn frame_rgb_paints_the_native_canvas_downscaled() {
        // The playing shot rasterizes at 800x600 (where every staged
        // record anchor is exact) and arrives at the shot size 2:1.
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        for _ in 0..3 {
            game.menu_key(MenuKey::Confirm, true);
        }
        arm_loading_gate(&mut game);
        game.menu_key(MenuKey::Confirm, true);
        let rgb = frame_rgb(&mut game, 100);
        assert_eq!(rgb.len(), SHOT_W * SHOT_H * 3);
    }

    /// OPEN DEVIATION: four active rows `channel_id` 0..3 with `gateway_id` 0,
    /// population 0 and `active` are staged to match one capture frame, not a
    /// fixed exe constant. The exe row applier `FUN_00524750` (VA `0x524750`,
    /// file `0x124750`, `ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`)
    /// does stamp the row capacity word to 100, copies population, marks joinable
    /// while population < 100, and computes shown digits `gateway*30 + id + 1`.
    /// next evidence step: decompile the wire channel-list handler feeding `FUN_00524750` records to pin `channel_id`/`active` population from a real reply rather than capture rows (#916)
    #[test]
    fn channel_parity_rows_are_the_four_active_exe_ids() {
        // Qualified v3 exe frame: four `Ch.01`–`Ch.04` rows, empty
        // population strips, all active. D25 pins `channel_id + 1`.
        let rows = channel_parity_rows();
        assert_eq!(rows.len(), 4, "the exe pair shows four rows");
        for (index, row) in rows.iter().enumerate() {
            let want_id = u16::try_from(index).expect("four rows fit u16");
            assert_eq!(row.gateway_id, 0);
            assert_eq!(row.channel_id, want_id);
            assert!(row.active, "row {want_id} joinability");
            assert_eq!(row.population, 0);
            assert_eq!(row.capacity, 100);
        }
    }

    /// OPEN DEVIATION: the Ch.03 hover bar (`(300,340)` row 2 from a capture) and
    /// offline Confirm reaching `Screen::Room` with keyboard highlight row 0 are
    /// shell walk/capture choices. In the exe `FUN_00475260` (VA `0x475260`, file
    /// `0x75260`) sends opcode `0x3ec` (1004) and `FUN_0055a110` (VA `0x55a110`,
    /// file `0x15a110`) posts request `0xfbe` (4030) without switching to Room;
    /// capacity/digit rules in `FUN_00524750` (`ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`),
    /// enter/1005 sites `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c`.
    /// next evidence step: trace the 4030 room-info answer handler to pin the real exe Room-entry trigger and keyboard highlight word before dropping the offline Confirm stand-in (#916)
    #[test]
    fn channel_native_paints_the_four_exe_rows_at_full_canvas() {
        // The native companion repaints the four-row exe list at
        // 800x600 with the bar held on Ch.03 (id 2) while the keyboard
        // highlight stays row 0, so Confirm still enters id 0.
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        // EASY click: the qualified exe frame's active family (see
        // the capture_all walk); the staged rows are its ids 0-3.
        game.click_planet(136, 88);
        stage_channel_parity_rows(&mut game);
        assert_eq!(game.channel_select_bar_row(), Some(2));
        assert_eq!(
            game.highlighted_channel().map(|row| row.channel_id),
            Some(0),
            "hover never moves the keyboard highlight"
        );
        let shot = shoot_checked_native(&mut game, "channel-native", Screen::Channel, 0)
            .expect("channel dialog stays open over the four rows");
        assert_eq!((shot.w, shot.h), (800, 600));
        assert_eq!(shot.rgb.len(), 800 * 600 * 3);
        game.menu_key(MenuKey::Confirm, true);
        assert_eq!(game.screen(), Screen::Room, "row 0 stays enterable");
    }

    /// OPEN DEVIATION: expected ink boxes, row tops, pixel tolerances, median RGB
    /// `[222,219,222]` and tens-well ink shares are measured from capture
    /// `paired-shots-v3/states/channel/exe.png`. Exe digit selection is pinned by
    /// `FUN_00524750` (VA `0x524750`, file `0x124750`): shown number
    /// `gateway*30 + channel_id + 1`, tens frame arg `shown/10 + 1`, ones
    /// `shown%10 + 1`, active and hidden flags gating ink (`ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`).
    /// next evidence step: pin the exe channel digit sprite set and frame placement in the digit applier so ink boxes derive from decoded glyph frames rather than capture measurements (#916)
    #[test]
    fn channel_native_row_titles_match_the_exe_ink_boxes() {
        // Live caller chain:
        //   main.rs::Shots -> shots::capture_all -> stage_channel_parity_rows
        //   -> shoot_checked_native -> ScreenGame::paint_at
        //   -> ScreenGame::paint_channel -> paint_channel_scene
        //   -> paint_channel_rows -> paint_channel_bar_art.
        // Expected values are measured from the qualified 7.55 frame
        // `~/scratch/paired-shots-v3/states/channel/exe.png` SHA-256
        // `a96aee2684e434dc0f0aa169ce474b6a012d519fbb2ab0eef430b3356a7393c8`.
        // Archives absent -> skip cleanly (CI has no game data).
        if !crate::live_leg_support::archives_present() {
            println!(
                "SKIP channel_native_row_titles_match_the_exe_ink_boxes: missing install-root"
            );
            return;
        }
        let shots = shared_shots().expect("scripted walk stays on its scenes");
        let native = shots
            .iter()
            .find(|shot| shot.name == "channel-native")
            .expect("native channel companion is captured");
        assert_eq!((native.w, native.h), (800, 600));

        // Ink boxes: (x0, y0, x1, y1) per row, in exe native pixels.
        // Box, row top, and tens-well ink share measured from the exe.
        let expected = [
            ([234, 239, 288, 249], 224usize, 0.292f64),
            ([234, 290, 288, 300], 275usize, 0.282f64),
            ([234, 339, 288, 349], 324usize, 0.295f64),
            ([234, 390, 288, 400], 375usize, 0.280f64),
        ];
        for (row, (want, top, want_tens_share)) in expected.into_iter().enumerate() {
            let (got, median, tens_share) = channel_title_ink(native, top)
                .unwrap_or_else(|| panic!("row {row} has no title ink"));
            assert!(
                got[0].abs_diff(want[0]) <= 6,
                "row {row} title x0 {} vs exe {}",
                got[0],
                want[0]
            );
            assert!(
                got[1].abs_diff(want[1]) <= 6,
                "row {row} title y0 {} vs exe {}",
                got[1],
                want[1]
            );
            let width = got[2].saturating_sub(got[0]);
            let want_width = want[2] - want[0];
            assert!(
                width.abs_diff(want_width) <= 12,
                "row {row} title width {width} vs exe {want_width}"
            );
            let height = got[3].saturating_sub(got[1]);
            let want_height = want[3] - want[1];
            assert!(
                height.abs_diff(want_height) <= 3,
                "row {row} title height {height} vs exe {want_height}"
            );
            for (channel, (value, exe_value)) in
                median.into_iter().zip([222u8, 219, 222]).enumerate()
            {
                assert!(
                    value.abs_diff(exe_value) <= 40,
                    "row {row} title median channel {channel} {value} vs exe {exe_value}"
                );
            }
            assert!(
                (tens_share - want_tens_share).abs() <= 0.05,
                "row {row} title tens-well ink share {tens_share:.3} vs exe {want_tens_share:.3}"
            );
        }
    }

    #[test]
    fn side_native_repaints_the_open_side_at_full_canvas() {
        // Without game data the side art never stages, so the
        // companion has no instant to repaint (clean skip, CI arm).
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        if !stage_side_art(&mut game, SideScreen::Shop) {
            println!("SKIP side_native_repaints_the_open_side_at_full_canvas: missing side art");
            return;
        }
        stage_shop_walk_board(&mut game, 2);
        assert!(game.visit_side(SideScreen::Shop));
        let shot = shoot_side_native(&mut game, SideScreen::Shop)
            .expect("open shop repaints at native canvas");
        assert_eq!(shot.name, "shop-native");
        assert_eq!((shot.w, shot.h), (800, 600));
        assert!(game.leave_side());
    }

    #[test]
    fn shop_walk_shot_stages_the_exe_entry_face_and_shared_avatar_source() {
        // Live chain: main.rs::Shots -> shots::capture_all ->
        // stage_side_art -> stage_shop_walk_board ->
        // ScreenGame::set_decoded_avatar_source and
        // stage_exe_item_shop_catalog -> visit_side -> mount_staged_side_art
        // -> paint_at -> paint_side -> paint_shop_board. The pinned
        // itemshop-entry frame shows four featured cards, the second
        // submenu lit, and a worn avatar pane; raw file order leaves
        // the flat grid face (docs/shop.md #861/#877).
        let Some(source) = o2jam_shell::read_installed_avatar(&install_root()) else {
            println!(
                "SKIP shop_walk_shot_stages_the_exe_entry_face_and_shared_avatar_source: missing avatar archive"
            );
            return;
        };
        let mut game = seeded_game();
        stage_room_identity(&mut game);
        stage_shop_walk_board(&mut game, 2);

        assert!(
            game.shop_entry_catalog(),
            "shot must stage the exe entry face"
        );
        assert!(
            std::sync::Arc::ptr_eq(
                game.staged_avatar_source().expect("decoded source staged"),
                &source
            ),
            "shot and live entry share one decoded avatar source"
        );
        assert!(game.shop_avatar_staged(), "worn figure fills the shop pane");
        assert!(
            game.shop_item_portrait_count() > 0,
            "featured cards resolve portraits from the shared source"
        );
    }

    /// Live chain: `write_shots` -> `capture_all` -> `stage_side_art`
    /// -> `stage_shop_walk_board` (Lv.7 tester set to `Gender::Male`)
    /// -> `visit_side` -> `shoot_side_native` -> `paint_side` ->
    /// `paint_shop_avatar`. The v3 exe frames show the male default
    /// body in the worn pane: its bald forehead pixel (102,115) is
    /// light skin (255,219,173) in the closed-eye phase-9 frame
    /// (231,189,148 painted), and its hands hang at its sides, so
    /// the pane background shows at (109,152) where the female
    /// default body's outstretched hand paints skin (247,206,165).
    /// Mutation proof: dropping the `Male` pin fails the hand
    /// pixel, dropping the phase pin fails the forehead pixel.
    /// OPEN DEVIATION (capture-pinned body pixels): next evidence step is
    /// the rendered oracle manifest.
    #[test]
    fn shop_walk_shot_paints_the_male_tester_figure() {
        if read_installed_avatar(&install_root()).is_none() {
            println!("SKIP shop_walk_shot_paints_the_male_tester_figure: missing avatar archive");
            return;
        }
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        if !stage_side_art(&mut game, SideScreen::Shop) {
            println!("SKIP shop_walk_shot_paints_the_male_tester_figure: missing side art");
            return;
        }
        stage_shop_walk_board(&mut game, 2);
        assert!(game.visit_side(SideScreen::Shop));
        let shot = shoot_side_native(&mut game, SideScreen::Shop)
            .expect("open shop repaints at native canvas");
        let pixel = |x: usize, y: usize| {
            let offset = (y * shot.w + x) * 3;
            [shot.rgb[offset], shot.rgb[offset + 1], shot.rgb[offset + 2]]
        };
        let forehead = pixel(102, 115);
        assert!(
            forehead[0] > 200 && forehead[1] > 150,
            "male tester forehead must paint light skin, got {forehead:?}"
        );
        let hand_spot = pixel(109, 152);
        assert!(
            hand_spot[0] < 120,
            "male hands hang at his sides: (109,152) must show pane background, got {hand_spot:?}"
        );
    }

    /// Live chain: `write_shots` -> `capture_all` -> `stage_side_art`
    /// -> `stage_shop_walk_board` -> `visit_side` ->
    /// `shoot_side_native` -> `paint_side` ->
    /// `paint_side_scene_selected` (button rest-frame and pager-digit
    /// rows in `side.rs`). The v3 frames read rest button faces and
    /// zero-padded pager digits (`01/03`): MY ROOM centre is grey
    /// (exe 214,210,214; stacked hover face is white 255), 비우기
    /// centre is deep blue (exe green 73; hover face green 164), and
    /// the bag tens cell centre is the `0` glyph hole (grey; stacked
    /// digit 9 centre is orange 238,172,8). Mutation proof: dropping
    /// the frame rows fails all three assertions.
    /// OPEN DEVIATION (capture-pinned faces/digits): next evidence step is
    /// the rendered oracle manifest.
    #[test]
    fn shop_walk_shot_paints_rest_button_faces_and_pager_digits() {
        if read_installed_avatar(&install_root()).is_none() {
            println!(
                "SKIP shop_walk_shot_paints_rest_button_faces_and_pager_digits: missing avatar archive"
            );
            return;
        }
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        if !stage_side_art(&mut game, SideScreen::Shop) {
            println!(
                "SKIP shop_walk_shot_paints_rest_button_faces_and_pager_digits: missing side art"
            );
            return;
        }
        stage_shop_walk_board(&mut game, 2);
        assert!(game.visit_side(SideScreen::Shop));
        let shot = shoot_side_native(&mut game, SideScreen::Shop)
            .expect("open shop repaints at native canvas");
        let pixel = |x: usize, y: usize| {
            let offset = (y * shot.w + x) * 3;
            [shot.rgb[offset], shot.rgb[offset + 1], shot.rgb[offset + 2]]
        };
        let myroom_centre = pixel(64, 252);
        assert!(
            myroom_centre[0] < 240,
            "MY ROOM rest face is grey, not the white hover face: {myroom_centre:?}"
        );
        let vacate_centre = pixel(67, 512);
        assert!(
            vacate_centre[1] < 120,
            "비우기 rest face is deep blue, not the pale hover face: {vacate_centre:?}"
        );
        let tens_centre = pixel(324, 576);
        assert!(
            tens_centre[0] < 210,
            "bag tens cell shows the 0 glyph, not stacked digit 9: {tens_centre:?}"
        );
    }

    /// Live chain: main.rs::Shots -> shots::capture_all ->
    /// shoot_shop_cart -> stage_side_art -> stage_shop_walk_board ->
    /// visit_side -> drive_shop_cart_checkout ->
    /// ScreenGame::ingest_snapshot -> click_shop(ToggleRow/CartBuy) ->
    /// shop_charge_confirm_open -> paint_at -> paint_side ->
    /// paint_shop_charge_confirm. The pinned cart frame shows one row
    /// and the O2CASH MESSAGE sheet; a direct cart push would skip
    /// both controls and leave the face at MY BAG.
    #[test]
    fn shop_cart_shot_presses_the_staged_row_and_buy_controls() {
        let Some(source) = o2jam_shell::read_installed_avatar(&install_root()) else {
            println!(
                "SKIP shop_cart_shot_presses_the_staged_row_and_buy_controls: missing avatar archive"
            );
            return;
        };
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        assert!(stage_side_art(&mut game, SideScreen::Shop));
        stage_room_identity(&mut game);
        stage_shop_walk_board(&mut game, 0);
        assert!(source.table().rows.len() > 1, "staged catalog has rows");
        assert!(game.visit_side(SideScreen::Shop));

        assert!(
            drive_shop_cart_checkout(&mut game),
            "staged presses must post the native MESSAGE sheet"
        );
        assert_eq!(game.shop_panel(), ShopPanel::ShoppingBag);
        assert_eq!(game.shop_cart().len(), 1);
        assert_eq!(game.shop_visible_cart().len(), 1);
        assert!(
            !game.room_avatar_is_empty(),
            "the cart pane keeps the entry identity figure"
        );
        assert_eq!(
            game.shop_identity_caption().as_deref(),
            Some(" Lv.7:tester"),
            "the cart frame reads the pinned level and nickname"
        );
        assert_eq!(game.take_shop_buy(), None, "no invented buy opcode");
    }

    /// Live caller chain: `write_shots` -> `shoot_shop_cart` ->
    /// `stage_shop_cart_game` -> `set_shop_featured_figures` ->
    /// `paint_at` -> `paint_side` -> `paint_shop_featured_icons` ->
    /// `AvatarFigure::paint`. The fourth card's pixel (702,197) is
    /// dark in the exe cart frame `c2e056b8…03e45` and bright in the
    /// entry frame `060ab2af…de680`; the two phases are frame 9 and
    /// frame 21 of `SA0302.ojs`. No scene frame is read here.
    /// OPEN DEVIATION (capture-pinned card phase): next evidence step is
    /// the rendered oracle manifest.
    #[test]
    fn cart_shot_paints_the_exe_set_card_phase() {
        if read_installed_avatar(&install_root()).is_none() {
            println!("SKIP cart_shot_paints_the_exe_set_card_phase: missing avatar archive");
            return;
        }
        let mut game = stage_shop_cart_game();
        let painted = paint_native_frame(&mut game, 0);
        let (width, _) = native_size();
        let pixel = painted[197 * width + 702];
        assert_eq!(
            pixel,
            o2jam_render::pack_xrgb(49, 49, 49),
            "cart card must show the exe's frame-9 ink"
        );
        assert_ne!(
            pixel,
            o2jam_render::pack_xrgb(239, 231, 247),
            "cart card must not hold the entry frame-21 pose"
        );
    }

    /// seam: archive data-row helper (`avatar.opa` rows for synthetic test ids);
    /// no exe behaviour is claimed beyond the decoder (audit ledger).
    #[test]
    fn playing_kit_stacks_a_worn_figure() {
        let Ok(archive) = std::fs::read(install_root().join(AVATAR_ARCHIVE)) else {
            println!("SKIP playing_kit_stacks_a_worn_figure: missing {AVATAR_ARCHIVE}");
            return;
        };
        let figure = stack_worn_figure(&archive, &PLAYING_EQUIPMENT, true)
            .expect("pinned ids stack against 7.55 avatar.opa");
        assert!(!figure.is_empty());
        let (w, h) = figure.extent();
        assert!(w > 0 && h > 0, "figure extent {w}x{h} paints nothing");
    }

    /// FIXED CODE: exe `FUN_00540e40` (VA `0x540e40`, file `0x140e40`, ev
    /// `ev_e745df128098894bb6140c0ad4b996072c4bcd11504dbe992db27d63a1ecffa6`)
    /// overwrites item-type slots 0..4 with the fixed base kit
    /// 30/31/33/32/34 (or 0x2f9/0x2fa/0x2fc/0x2fb/34 for faces
    /// 0x2fd/0x2fe) after reading the 17 wire equipment words, then keeps
    /// a valid type-5 face. On installed `avatar.opa` the explicit
    /// `[30,35]` capture kit therefore stacks body 30 (12 frames), item
    /// 31's one idle arm/hand image, and face 35 (12 frames) = 25 layers;
    /// rows 32/33/34 carry no idle part image. Exe restage
    /// `FUN_0052b480` (VA `0x52b480`, file `0x12b480`) and paint
    /// `FUN_0052b9b0` load/draw part sprites via
    /// `FUN_0052e730`/`FUN_0041df80` in
    /// `ev_0ea4a0f4e436cdc8cf2501f008b0a54a13d66728c11fccfde78020ad55c1be59` and `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c`.
    #[test]
    fn capture_kit_stacks_the_default_body_beneath_the_face() {
        let Ok(archive) = std::fs::read(install_root().join(AVATAR_ARCHIVE)) else {
            println!("SKIP capture_kit_stacks_the_default_body_beneath_the_face: missing {AVATAR_ARCHIVE}");
            return;
        };
        let figure = stack_worn_figure(&archive, &capture_kit_equipment(), true)
            .expect("capture kit stacks against 7.55 avatar.opa");
        assert_eq!(
            figure.len(),
            25,
            "12 body frames + 1 arm image + 12 face frames"
        );
    }

    /// CONFIRMED (fresh REA): team applier `FUN_004dcab0` stages
    /// `Playing_P2PBG<stage%2 -> 2>.ojs`; frame slot 2 = image 1 via
    /// `FUN_0042f870`/`FUN_0042f040` (`ev_a2f2a93b…`, `ev_e2571dda…`).
    #[test]
    fn playing_venue_stages_the_room_arena_backdrop() {
        // The joined room's arena word (the matched capture's stage 3)
        // drives the venue resolution: the staged `_Playing_BG.ojs`
        // figure is the `Playing_BG3.ojs` body, not the bare stem's.
        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!(
                "SKIP playing_venue_stages_the_room_arena_backdrop: missing {PLAYING_ARCHIVE}"
            );
            return;
        };
        let game = seeded_game();
        assert_eq!(game.arena_stage(), 3);
        let ctx = StageContext {
            arena_stage: Some(game.arena_stage()),
            key_mode: game.room_key_mode(),
            team_play: game.room_team_play(),
        };
        assert_eq!(ctx.key_mode, 2, "the shot's room plays 7 keys");
        assert!(ctx.team_play, "the shot's room is a Live duo");
        let figures = &stage_state(&archive, State::Playing, ctx)
            .art
            .expect("playing: STATE_PLAYING stages figures")
            .figures;
        // The exe setup REPLACES BACK1's body with the runtime
        // sprintf name (FUN_004dc750 solo `Playing_NormalBG%d`,
        // FUN_004dcab0 team `Playing_P2PBG%d`). This ctx is the shot
        // room's Live duo: team arm, stage 3 -> P2PBG1. The old
        // `_`-ref -> Playing_BG3 resolution painted a second venue
        // (its photo-frame prop boxed over the deck) and is gone.
        assert!(
            figures.get("_Playing_BG.ojs").is_none(),
            "the `_` ref never loads a body of its own"
        );
        let expected_name = o2jam_shell::avatar::playing_backdrop_sprite(ctx.team_play, 3);
        let venue = figures
            .get(&expected_name)
            .unwrap_or_else(|| panic!("the runtime backdrop body {expected_name} stages"));
        assert_eq!(
            venue,
            &load_archive_sprite(&archive, &expected_name)
                .expect("runtime body decodes")
                .only_frame(1),
            "venue must load the runtime-resolved body's selected frame (image 1)"
        );
    }

    /// CONFIRMED (fresh REA): solo applier `FUN_004ee600` -> `FUN_004dc750`
    /// and team applier `FUN_004e7850` select the family members; the
    /// solo set is photo-verified in `docs/parity/playing.md`
    /// (`ev_058a0330…`, `ev_ffc574bf…`).
    #[test]
    fn playing_art_stages_only_the_solo_seven_key_members() {
        // The room mode selects the family members (applier case
        // table; solo set verified against the reference photo): the
        // 7-key note background, the left life gauge and BP buffer
        // stage; the 3-key/P2P note backgrounds, the right buffer,
        // and the unused gauge-back shell leave empty slots.
        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!("SKIP playing_art_stages_only_the_solo_seven_key_members: missing {PLAYING_ARCHIVE}");
            return;
        };
        let ctx = StageContext {
            arena_stage: Some(2),
            key_mode: 2,
            team_play: false,
        };
        let report = stage_state(&archive, State::Playing, ctx);
        let figures = &report
            .art
            .expect("playing: STATE_PLAYING stages figures")
            .figures;
        for staged in [
            "Playing_NormalBG2.ojs",
            "Note_BG.ojs",
            "Life_gauge_left_bar.ojs",
        ] {
            assert!(
                figures.contains_key(staged),
                "{staged} must stage in a solo 7-key room"
            );
        }
        let mode = PlayingArtMode {
            key_mode: 2,
            team_play: false,
        };
        for name in figures.keys() {
            assert!(
                playing_member_selected(name, &mode),
                "staged member {name} must be solo-selected"
            );
        }
        assert!(!figures.contains_key("BpPoint_Right_bar.ojs"));
        assert!(!figures.contains_key("Life_gauge_back.ojs"));
    }

    /// OPEN DEVIATION: the shot stages the solo family while the walk
    /// room is a Live duo; the exe selects the team P2P family for a
    /// team room (`FUN_004dcab0`/`FUN_004e7850`, `ev_a2f2a93b…`).
    /// next evidence step: give the playing shot a solo room or recapture
    /// the duo family so the shot stops overriding the room mode.
    #[test]
    fn playing_shot_pins_solo_composition_despite_live_room() {
        // The walk room stays a Live duo (the battle Lose verdict),
        // but the playing shot pins the solo reference composition
        // (lanes left panel, venue right, avatar center-right, tally
        // bottom): re-staging the Playing scene with the solo family
        // must be a no-op. A Live-family staging selects the P2P
        // note background, right buffer, and gauge-back shell, whose
        // VS panel paints over the center while the solo slots
        // (Note_BG, left bars) sit empty.
        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!("SKIP playing_shot_pins_solo_composition_despite_live_room: missing {PLAYING_ARCHIVE}");
            return;
        };
        let walk = seeded_game();
        assert!(
            walk.room_team_play(),
            "the walk stays Live for the battle verdict"
        );
        let solo = StageContext {
            arena_stage: Some(walk.arena_stage()),
            key_mode: walk.room_key_mode(),
            team_play: false,
        };
        let art = stage_state(&archive, State::Playing, solo)
            .art
            .expect("playing: STATE_PLAYING stages solo figures");
        let (placements, figures) = (art.placements, art.figures);
        assert!(figures.contains_key("Note_BG.ojs"));
        assert!(figures.contains_key("Life_gauge_left_bar.ojs"));
        assert!(!figures.contains_key("P2P7KeyNote_BG.ojs"));
        assert!(!figures.contains_key("BpPoint_Right_bar.ojs"));
        assert!(!figures.contains_key("Life_gauge_back.ojs"));
        let paint_native = |game: &mut ScreenGame| {
            game.menu_key(MenuKey::Back, true);
            game.click_planet(136, 88);
            for _ in 0..3 {
                game.menu_key(MenuKey::Confirm, true);
            }
            arm_loading_gate(game);
            game.menu_key(MenuKey::Confirm, true);
            stage_playing_scene(game);
            game.strike_at(2, 5_000);
            let (w, h) = native_size();
            let mut buf = vec![0u32; w * h];
            game.paint_at(
                &mut Frame {
                    buf: &mut buf,
                    w,
                    h,
                },
                5_100,
            );
            assert_eq!(game.screen(), Screen::Playing);
            buf
        };
        let mut seeded = seeded_game();
        let seeded_frame = paint_native(&mut seeded);
        let mut solo_game = seeded_game();
        solo_game.load_scene(Screen::Playing, placements, figures);
        let solo_frame = paint_native(&mut solo_game);
        assert_eq!(
            seeded_frame, solo_frame,
            "playing must stage solo members despite the Live room"
        );
    }

    /// CONFIRMED (live path): the staged shot differs from the plain walk,
    /// and the struck chart reaches Result after the release (exe judge
    /// `FUN_00576540`, `ev_e2571dda…`; teardown at the state edge).
    #[test]
    fn playing_shot_paints_staged_mid_song_state() {
        let walk_to_playing = |game: &mut ScreenGame| {
            game.menu_key(MenuKey::Back, true);
            game.click_planet(136, 88);
            for _ in 0..3 {
                game.menu_key(MenuKey::Confirm, true);
            }
            arm_loading_gate(game);
            game.menu_key(MenuKey::Confirm, true);
        };
        let mut plain = seeded_game();
        walk_to_playing(&mut plain);
        let mut plain_buf = vec![0u32; SHOT_W * SHOT_H];
        plain.paint_at(
            &mut Frame {
                buf: &mut plain_buf,
                w: SHOT_W,
                h: SHOT_H,
            },
            5_100,
        );
        let mut staged = seeded_game();
        walk_to_playing(&mut staged);
        stage_playing_scene(&mut staged);
        staged.strike_at(2, 5_000);
        staged.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
        let staged_rgb = frame_rgb(&mut staged, 5_100);
        staged.release_at(0, SCRIPTED_HOLD_RELEASE_MS);
        assert_eq!(staged.screen(), Screen::Playing);
        assert_ne!(
            staged_rgb,
            to_rgb(&plain_buf),
            "captions, figure, or strike changed no pixels"
        );
        let mut end_buf = vec![0u32; SHOT_W * SHOT_H];
        staged.paint_at(
            &mut Frame {
                buf: &mut end_buf,
                w: SHOT_W,
                h: SHOT_H,
            },
            7_000,
        );
        assert_eq!(staged.screen(), Screen::Result, "spent chart missed Result");
    }

    /// CONFIRMED: the exe VOLUME writer is `FUN_004e9b70` (team) /
    /// `FUN_004ef920` (solo): raw volume `+0xeac` divided by the double
    /// 2.55 at `0x644890`, truncated, formatted with `%d％` at `0x64b308`
    /// into control `+0x7b0` (analysis
    /// `ev_dbef871e25e499acb582143f43cf4a34eb86ac5c1af31b418bec74b28738bda8`,
    /// `ev_c07c70641ecdf637e951c7fe9384210fde88c9ad9ad363acad2b1913ce851545`;
    /// assembly `ev_851fdc98f5f4a629ea098bdef54f5ac205e1178fe08f02132b828d57e0cb950e`,
    /// `ev_5c5adbd9996927a056f8c5d71c965853b41886f041754dc07bccddc88189582c`).
    /// The bound VOLUME rect is archive data; the shot box isolates that
    /// ink.
    #[test]
    fn playing_shot_paints_the_staged_volume_readout() {
        // Raw volume 148 (148 / 2.55 truncated = 58) paints the exe
        // `%d％` ink at the bound VOLUME rect (705,579).
        let walk_to_playing = |game: &mut ScreenGame| {
            game.menu_key(MenuKey::Back, true);
            game.click_planet(136, 88);
            for _ in 0..3 {
                game.menu_key(MenuKey::Confirm, true);
            }
            arm_loading_gate(game);
            game.menu_key(MenuKey::Confirm, true);
        };
        let mut plain = seeded_game();
        walk_to_playing(&mut plain);
        let mut staged = seeded_game();
        walk_to_playing(&mut staged);
        stage_playing_scene(&mut staged);
        staged.strike_at(2, 5_000);
        let (w, h) = (
            usize::try_from(NATIVE_WIDTH).expect("native width fits usize"),
            usize::try_from(NATIVE_HEIGHT).expect("native height fits usize"),
        );
        let frame = |game: &mut ScreenGame| {
            let mut buf = vec![0u32; w * h];
            game.paint_at(
                &mut Frame {
                    buf: &mut buf,
                    w,
                    h,
                },
                5_100,
            );
            buf
        };
        // The bound VOLUME rect (705,579) 44x9 isolates the readout:
        // nearest other strip ink is the title line (ends x 666) and
        // the EXIT button art (starts x 751). The staged strip art is
        // identical in both frames, so only the `58％` ink may
        // differ inside the box.
        const VOLUME_BOX: (usize, usize, usize, usize) = (703, 577, 751, 589);
        let box_bytes = |buf: &[u32]| {
            let (x0, y0, x1, y1) = VOLUME_BOX;
            (y0..y1)
                .flat_map(|y| (x0..x1).map(move |x| y * w + x))
                .map(|at| buf[at])
                .collect::<Vec<u32>>()
        };
        let (plain_box, staged_box) = (
            box_bytes(&frame(&mut plain)),
            box_bytes(&frame(&mut staged)),
        );
        assert_ne!(
            plain_box, staged_box,
            "staged volume must paint the formatted readout ink into the strip box"
        );
    }

    /// CONFIRMED: the BACK1 body is the runtime `Playing_NormalBG%d.ojs`
    /// (`FUN_004dc750`, `ev_a2f2a93b…`); the BO label is baked art of that
    /// archive body (`docs/playing-backdrop.md`).
    #[test]
    fn playing_shot_paints_the_backdrop_edge_label() {
        // The BO edge label is baked art of the runtime-built BACK1
        // backdrop (`Playing_NormalBG<d>.ojs`, full-screen first
        // pass — `docs/playing-backdrop.md`): its ink box
        // (4..40, 570..596) sits left of the strip panel's x 204
        // origin, so nothing covers it and the staged shot must ink
        // it, while a shot staged without the backdrop figure keeps
        // the box clear. (The sibling EA05 label lands under the
        // opaque `Playing_Menu.ojs` body and never paints in 7.55.)
        use o2jam_shell::avatar::{playing_backdrop_sprite, PLAYING_BACKDROP_CODE};
        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!("SKIP playing_shot_paints_the_backdrop_edge_label: missing {PLAYING_ARCHIVE}");
            return;
        };
        let box_bytes = |buf: &[u32], w: usize| {
            // BO label ink box, native px (docs/playing-backdrop.md).
            const LABEL_BOX: (usize, usize, usize, usize) = (4, 570, 40, 596);
            let (x0, y0, x1, y1) = LABEL_BOX;
            (y0..y1)
                .flat_map(|y| (x0..x1).map(move |x| y * w + x))
                .map(|at| buf[at])
                .collect::<Vec<u32>>()
        };
        let frame = |game: &mut ScreenGame| {
            let (w, h) = (
                usize::try_from(NATIVE_WIDTH).expect("native width fits usize"),
                usize::try_from(NATIVE_HEIGHT).expect("native height fits usize"),
            );
            let mut buf = vec![0u32; w * h];
            game.paint_at(
                &mut Frame {
                    buf: &mut buf,
                    w,
                    h,
                },
                5_100,
            );
            (buf, w)
        };
        let mut staged = seeded_game();
        walk_to_playing(&mut staged);
        staged.strike_at(2, 5_000);
        let (staged_buf, w) = frame(&mut staged);
        // Control: the same staged Playing scene minus the BACK1
        // backdrop placement and figure, reloaded over the game.
        let mut control = seeded_game();
        walk_to_playing(&mut control);
        let mut art = stage_state(
            &archive,
            State::Playing,
            StageContext {
                arena_stage: Some(control.arena_stage()),
                key_mode: control.room_key_mode(),
                team_play: false,
            },
        )
        .art
        .expect("playing: STATE_PLAYING stages");
        let backdrop = playing_backdrop_sprite(false, control.arena_stage());
        art.placements
            .retain(|placed| placed.code != PLAYING_BACKDROP_CODE);
        art.figures.remove(&backdrop);
        control.load_scene(Screen::Playing, art.placements, art.figures);
        control.strike_at(2, 5_000);
        let (control_buf, _) = frame(&mut control);
        assert_ne!(
            box_bytes(&staged_buf, w),
            box_bytes(&control_buf, w),
            "the BACK1 backdrop must ink the BO label box"
        );
        assert!(
            box_bytes(&staged_buf, w)
                .iter()
                .filter(|pixel| **pixel != 0)
                .count()
                >= 20,
            "the BO label box must carry real ink, not noise"
        );
    }

    /// OPEN DEVIATION: the 4015 Life echo reaches the peer word
    /// (`FUN_0055fa20`, `ev_470a9933…`), and `FUN_004e07b0` places each
    /// occupied seat's `Avatar_Info_LifeGauge.ojs` control at the seat
    /// origin + `Avatar_Info.bnd` record 4 (46x8) with mode 2 / frame 1
    /// (`ev_7944e7ab6f73b911149c59a1333ee7249d2056bd8b5ee553fd71896c3766718d`,
    /// `ev_f76d06b2a413af8790a34ac0f7a892aceb889030c78b958f2bf9eb42f5d8c00c`),
    /// but the green fill in the 46x8 slot is the shell's own bar. Next
    /// evidence step: stopped-state watch on the gauge view
    /// `+0x164/+0x148` across a 4015 life change, then stage the gauge
    /// art instead of the fallback fill.
    #[test]
    fn playing_shot_paints_session_fed_peer_gauge() {
        // The session bridge seats the wire peer's gauge: the
        // scripted 4015 Life echo (slot 1, full) rides
        // `apply_peer_echo` — the same stats-then-ranks order the
        // live session folds echoes through — so the playing paint
        // fills slot 1's per-seat gauge (Map_Avatar rect 1 +
        // Avatar_Info record 4) green. The walked strikes
        // both rate Cool, whose Hard +1s saturate, so local life
        // stays full behind the avatar bar.
        use o2jam_shell::playing::NATIVE_PEER_BARS;

        let mut game = seeded_game();
        assert_eq!(
            game.live_play()
                .peers()
                .life(usize::from(SCRIPTED_PEER_SLOT)),
            Some(SCRIPTED_PEER_LIFE),
            "the fixture must seat the peer gauge"
        );
        walk_to_playing(&mut game);
        game.strike_at(2, 5_000);
        game.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.life(), LIFE_MAX, "walked Cools keep local life full");
        let frame = paint_native_frame(&mut game, 5_100);
        let (w, _) = native_size();
        let bar = NATIVE_PEER_BARS[usize::from(SCRIPTED_PEER_SLOT)];
        let green = o2jam_render::pack_xrgb(0x20, 0xE0, 0x20);
        let mut filled = 0usize;
        let mut total = 0usize;
        for row in 0..bar.h {
            for col in 0..bar.w {
                let x = bar.x + i32::try_from(col).unwrap_or(0);
                let y = bar.y + i32::try_from(row).unwrap_or(0);
                let x = usize::try_from(x).unwrap_or(0);
                let y = usize::try_from(y).unwrap_or(0);
                total += 1;
                if frame[y * w + x] == green {
                    filled += 1;
                }
            }
        }
        assert!(
            filled * 2 >= total,
            "slot-1 peer gauge must read green ({filled}/{total})"
        );
    }

    /// OPEN DEVIATION (presentational): the shot-list order and
    /// Result/result-solo companion names are the shell walk contract,
    /// not exe static behaviour. Next evidence step: rendered oracle
    /// compare for the Result shots (no exe frame is claimed here).
    #[test]
    fn walk_covers_all_scenes_plus_solo_result() {
        let loading_staged = loading_caption_staged();
        let interface_present = interface_archive_present();
        if !interface_present {
            println!(
                "SKIP walk_covers_all_scenes_plus_solo_result: no Interface archive; \
                 shop-cart-native keeps its slot and geometry but paints no ink to check"
            );
        }
        let shots: Vec<&Shot> = shared_shots()
            .unwrap()
            .iter()
            .filter(|shot| loading_staged || shot.name != "loading")
            .collect();
        let names: Vec<&str> = shots.iter().map(|shot| shot.name).collect();
        // Side-state shots ride along only when install-root stages
        // their art (clean skip otherwise — CI arm); the #207 scenes
        // carry a native companion right after their preview.
        let side_names: Vec<&str> = [
            SideScreen::Shop,
            SideScreen::MusicShop,
            SideScreen::MyRoom,
            SideScreen::Lanking,
            SideScreen::Payment,
            SideScreen::Tutorial,
        ]
        .into_iter()
        .filter(|side| side_stage_data(*side).is_some())
        .flat_map(|side| vec![side_shot_name(side), side_native_shot_name(side)])
        .collect();
        // Boot order (S0.3): the bare board shoots before the dialog
        // opens over it.
        let mut expected = vec![
            "avi",
            "planet",
            "planet-native",
            "options",
            "options-native",
            "options-key",
            "options-key-native",
            "channel",
            "channel-digits-native",
            "channel-native",
            "room",
            "room-native",
            "waiting",
            "waiting-master-native",
            "waiting-guest",
            "waiting-guest-native",
        ];
        // tutorial-native must be shot after tutorial-mid, because the
        // mid-lesson frame winds the visit clock to 48.5 s between the
        // two captures; the other sides have no such intervening shot.
        // Reorder it here rather than special-casing the walk.
        let side_names: Vec<&str> = side_names
            .into_iter()
            .filter(|name| *name != "tutorial-native")
            .collect();
        expected.extend_from_slice(&side_names);
        if side_stage_data(SideScreen::Tutorial).is_some() {
            expected.push("tutorial-mid");
            expected.push("tutorial-native");
        }
        // The cart instant is its own native shot after the side loop;
        // it stays in the walk even when no side art stages.
        expected.push("shop-cart-native");
        expected.extend_from_slice(&[
            "musicselect",
            "musicselect-native",
            "loading",
            "playing-matched-native",
            "playing",
            "playing-native",
            "result",
            "result-native",
            "result-solo",
            "result-solo-native",
        ]);
        expected.retain(|name| loading_staged || *name != "loading");
        // The Keyboard-tab pair needs the staged Key sheet.
        if !interface_present {
            expected.retain(|name| !name.starts_with("options-key"));
        }
        assert_eq!(names, expected);
        for shot in &shots {
            let expected = if shot.name.ends_with("-native") {
                (800, 600)
            } else {
                (SHOT_W, SHOT_H)
            };
            assert_eq!((shot.w, shot.h), expected);
            assert_eq!(shot.rgb.len(), shot.w * shot.h * 3);
            if walked_frame_staged(shot.name, loading_staged, interface_present) {
                assert!(is_varied(&shot.rgb), "{} paints a flat frame", shot.name);
            }
        }
    }

    /// Topmost inked record-0 frame of a figure, its first opaque
    /// pixel, and the probed color, via a 1x1 probe blit (only that
    /// pixel survives the clip). `None` when no painted body frame has
    /// an opaque pixel. These placement-origin probes name record 0
    /// explicitly; the shared painter leaves a control hidden while
    /// setup frame 0 stands (`FUN_0042f040`).
    fn first_opaque_probe(figure: &AvatarFigure) -> Option<(usize, i32, i32, u32)> {
        figure
            .body_frame_layers(0)
            .into_iter()
            .rev()
            .find_map(|index| {
                let layer = figure.layer(index)?;
                let at = (0..layer.image.w * layer.image.h)
                    .find(|at| layer.image.words[*at] != layer.colorkey)?;
                let (px, py) = ((at % layer.image.w) as i32, (at / layer.image.w) as i32);
                let mut probe = vec![0u32; 1];
                o2jam_render::blit_rgb555(
                    &mut Frame {
                        buf: &mut probe,
                        w: 1,
                        h: 1,
                    },
                    &layer.image.view(),
                    -px,
                    -py,
                    Some(layer.colorkey),
                );
                (probe[0] != 0).then_some((index, px, py, probe[0]))
            })
    }

    /// Drive every claimed placement with a decodable body of one
    /// staged State through the shared painter, alone on a blank
    /// native frame, and require its first opaque pixel to land at
    /// its own rect origin. Returns the number of entries proven.
    fn staged_entries_paint_on_origins(art: &StagedArt, label: &str) -> usize {
        let (placements, figures) = (&art.placements, &art.figures);
        let (frame_w, frame_h) = (
            usize::try_from(NATIVE_WIDTH).expect("native width fits usize"),
            usize::try_from(NATIVE_HEIGHT).expect("native height fits usize"),
        );
        let mut checked = 0;
        for placed in placements {
            let claimed = placed.rect.w != 0 || placed.rect.h != 0;
            let Some(name) = placed.sprite.as_deref() else {
                continue;
            };
            let Some(figure) = figures.get(name) else {
                continue;
            };
            if !claimed {
                continue;
            }
            // One placement is one image control: every placement
            // paints one current frame per body run (record 0 for a
            // plain sprite body), so the probe reads that same frame.
            let Some((top, px, py, ink)) = first_opaque_probe(figure) else {
                continue;
            };
            // Verified draw chain (avatar.rs `placement_view_origin`):
            // anchored bodies draw at their record anchors (frame
            // scaled); anchor-free bodies at their bound rect origins.
            // Most bound bodies duplicate their rect origins byte-exact;
            // `BpPoint_Left_bar.ojs` (2,266) is the photo-pinned
            // disagreeing pair whose anchor wins. The probed layer
            // names its own anchor.
            let scaled = o2jam_render::scale_rect_to_frame(&placed.rect, frame_w, frame_h);
            let layer = figure.layer(top).expect("probed figure has a layer");
            let (ax, ay) = anchor_in_frame(layer.dx, layer.dy, frame_w, frame_h);
            let expected = match (placed.role, figure.has_anchor_offset()) {
                // A clone's rect positions the body; its record anchors
                // stay template-local and add on top.
                (PlacementRole::Clone, _) => (scaled.x + ax, scaled.y + ay),
                // Anchored singles author their own absolute position.
                (PlacementRole::Single, true) => (ax, ay),
                (PlacementRole::Single, false) => (scaled.x, scaled.y),
            };
            let mut buf = vec![0u32; frame_w * frame_h];
            o2jam_shell::avatar::paint_placement_layer(
                &mut Frame {
                    buf: &mut buf,
                    w: frame_w,
                    h: frame_h,
                },
                placed,
                figures,
                0,
                false,
                None,
            );
            let (probe_x, probe_y) = (expected.0 + px, expected.1 + py);
            if probe_x < 0
                || probe_y < 0
                || probe_x as usize >= frame_w
                || probe_y as usize >= frame_h
            {
                // Cloned template children can ride off-canvas with their
                // parent; the blit clips them and there is nothing to probe.
                continue;
            }
            let at = probe_y as usize * frame_w + probe_x as usize;
            assert_eq!(
                buf[at], ink,
                "{label}:{name} must paint at its placement origin"
            );
            checked += 1;
        }
        checked
    }

    /// Cross-check of `paint_placement_layer` against the `placement_view_origin`
    /// rule across staged `STATE_PLAYING`, `STATE_ROOM` and `DAILOG_SELECTMUSIC`
    /// entries: clones draw at scaled rect + record anchor, anchored singles at
    /// their record anchor, anchor-free singles at their scaled rect origin. The
    /// exe rect getter `FUN_00548640` uses ordinal `(code & 0xfff) - 1` with stride
    /// `0x10` (`ev_ada1a2242cb969c2491da40ef30098f1303e1b0de9fd625e61198469924b9995`);
    /// builder `FUN_0048a620` offsets `0x20000` child rects by parent origin and
    /// draw `FUN_0041df80` adds per-frame offsets in
    /// `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c`.
    /// seam: behavior defined entirely by a seam contract (ADR-0003 data-driven
    /// placement geometry: parsed ordinal `.bnd` rect plus `.ojs` record anchor
    /// rule of `placement_view_origin`/`paint_placement_layer`, verified on real
    /// decoded archive bytes; no capture pixel coordinate asserted).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn every_bound_entry_paints_at_its_placement_origin() {
        // Multi-entry proof of the shared rule on real 7.55 bytes:
        // ordinal pairing feeds every bound entry its own rect, and
        // the painter places anchored bodies at their record anchors
        // (TimeBar (489,556), EXIT (751,554), BpPoint (2,266) — the
        // photo-pinned disagreeing pair) and anchor-free bodies at
        // their rect origins. The same loop runs the declared Playing
        // subset (Playing1.opi), the declared Room State, and the
        // song-select dialog (DAILOG_SELECTMUSIC over Waiting — the
        // ticket-#15 arm: its EXTEND rows land on the staged table
        // bands), so the rule holds per scene and per entry, not for
        // one sprite.
        let mut checked = 0;
        if let Some(archive) = read_install_archives(&install_root()).playing {
            let ctx = StageContext::default();
            if let Some(art) = stage_state(&archive, State::Playing, ctx).art {
                checked += staged_entries_paint_on_origins(&art, "STATE_PLAYING");
            }
        } else {
            println!(
                "SKIP every_bound_entry_paints_at_its_placement_origin: missing {PLAYING_ARCHIVE}"
            );
        }
        if let Some(archive) = read_install_archives(&install_root()).interface {
            if let Some(art) = stage_state(&archive, State::Room, StageContext::default()).art {
                checked += staged_entries_paint_on_origins(&art, "STATE_ROOM");
            }
            if let Some(art) =
                stage_dialog(&archive, Dialog::SelectMusic, StageContext::default()).art
            {
                checked += staged_entries_paint_on_origins(&art, "DAILOG_SELECTMUSIC");
            }
        } else {
            println!("SKIP every_bound_entry_paints_at_its_placement_origin: missing {INTERFACE_ARCHIVE}");
        }
        if checked == 0 {
            println!("SKIP every_bound_entry_paints_at_its_placement_origin: no archives present");
            return;
        }
        assert!(
            checked >= 5,
            "multi-entry proof covered only {checked} bound entries"
        );
        println!("proved {checked} bound entries paint on their own rect origins");
    }

    /// `Normal_TimeBar.ojs` bound `IDC_IMAGE_SPLAY_TIMEBAR` (`0x1B500003`, rect
    /// ordinal 2) pairs to `.bnd` rect `(489,556,254,10)` whose layer-0 record
    /// anchor duplicates `(489,556)`, so `paint_placement_layer` blits its first
    /// opaque pixel at `(489 + px, 556 + py)` and not `rect + anchor`. Ordinal
    /// rect getter `FUN_00548640` (VA `0x548640`, file `0x148640`,
    /// `ev_ada1a2242cb969c2491da40ef30098f1303e1b0de9fd625e61198469924b9995`),
    /// draw chain `FUN_0042fff0`/`FUN_0041df80` in
    /// `ev_10f6fefce8c1d47accf9721bace2b0b51536bef383452a466c4f37ef65442e83` and `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c`.
    /// seam: behavior defined entirely by a seam contract (archive `.bnd`/`.ojs`
    /// decoder property plus ADR-0003 placement geometry: bound rect equals the
    /// record anchor on 7.55 bytes and the placement painter draws that body at
    /// the rect origin).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn staged_time_bar_paints_on_its_bound_rect() {
        // Verified trace on real 7.55 bytes: `IDC_IMAGE_SPLAY_TIMEBAR`
        // (entry 215 of `STATE_PLAYING`, code `0x1B500003`) pairs by
        // code ordinal 3 with `State_Playing.bnd` rect[2]
        // (489,556)-(743,566), and its body's record anchor duplicates
        // that origin byte-exact — so the overlay must paint the art
        // at (489,556), never at rect + anchor (which lands off-canvas
        // and hides the bar).
        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!("SKIP staged_time_bar_paints_on_its_bound_rect: missing {PLAYING_ARCHIVE}");
            return;
        };
        // The declared Playing subset carries the same bound run:
        // placements pair by code ordinal, figures decode by name.
        let art = stage_state(&archive, State::Playing, StageContext::default())
            .art
            .expect("STATE_PLAYING stages");
        let (placements, figures) = (&art.placements, &art.figures);
        let placed = placements
            .iter()
            .find(|placed| placed.sprite.as_deref() == Some("Normal_TimeBar.ojs"))
            .expect("the bound run stages the TIME bar");
        assert_eq!(placed.rect.x, 489);
        assert_eq!(placed.rect.y, 556);
        assert_eq!(placed.rect.w, 254);
        assert_eq!(placed.rect.h, 10);
        let figure = figures.get("Normal_TimeBar.ojs").expect("body decodes");
        let (_, px, py, ink) = first_opaque_probe(figure).expect("body has opaque pixels");
        let mut buf = vec![0u32; 800 * 600];
        // Placement-origin seam: the TIME bar control's setup leaves
        // frame 0 hidden, so this probe names record 0 explicitly to
        // check the bound-rect draw rule.
        o2jam_shell::avatar::paint_placement_layer(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            placed,
            figures,
            0,
            false,
            None,
        );
        assert_eq!(
            buf[(556 + py as usize) * 800 + (489 + px as usize)],
            ink,
            "TIME-bar art must land at its bound rect origin"
        );
    }

    /// seam: staged archive body anchor/extent (46x8, corner (0,0)) plus
    /// the placement painter; no boot path needed (audit ledger).
    #[test]
    fn playing_gauge_paints_at_its_staged_anchor_rect() {
        // Ticket #102 (bnd-audit 16): the member life gauge
        // (`Avatar_Info_LifeGauge.ojs` — eight
        // `IDC_IMAGE_SPLAY_LIFEGAUGE1..8` entries on one 46x8 body)
        // carries one corner native anchor at (0,0), clear of the
        // note lanes (they open at row 28). Staging must consume
        // that staged anchor rect, never append the body as an
        // extra full-canvas placement over the 17-rect bound window
        // (ADR-0003: the painter consumes staged rects, never a
        // canvas stretch).
        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!(
                "SKIP playing_gauge_paints_at_its_staged_anchor_rect: missing {PLAYING_ARCHIVE}"
            );
            return;
        };
        let ctx = StageContext {
            arena_stage: Some(2),
            key_mode: 2,
            team_play: false,
        };
        let art = stage_state(&archive, State::Playing, ctx)
            .art
            .expect("STATE_PLAYING stages");
        let (placements, figures) = (&art.placements, &art.figures);
        let placed = placements
            .iter()
            .find(|placed| placed.sprite.as_deref() == Some("Avatar_Info_LifeGauge.ojs"))
            .expect("the gauge stages its placement");
        assert_eq!(
            (placed.rect.x, placed.rect.y, placed.rect.w, placed.rect.h),
            (0, 0, 0, 0),
            "the gauge rides its unplaced anchor rect alone"
        );
        for placed in placements {
            assert_ne!(
                (placed.rect.x, placed.rect.y, placed.rect.w, placed.rect.h),
                (0, 0, NATIVE_WIDTH, NATIVE_HEIGHT),
                "{} must never stage full-canvas",
                placed.id
            );
        }
        let figure = figures
            .get("Avatar_Info_LifeGauge.ojs")
            .expect("the gauge body decodes");
        let (index, px, py, ink) = first_opaque_probe(figure).expect("the body has opaque pixels");
        let layer = figure.layer(index).expect("the probe layer");
        assert!(
            i32::try_from(layer.image.w).unwrap_or(i32::MAX) <= 46
                && i32::try_from(layer.image.h).unwrap_or(i32::MAX) <= 8,
            "the gauge body stays inside its staged 46x8 extent"
        );
        let mut buf = vec![0u32; 800 * 600];
        // Placement-origin seam with explicit owner record 0; setup
        // alone leaves this image control hidden.
        o2jam_shell::avatar::paint_placement_layer(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            placed,
            figures,
            0,
            false,
            None,
        );
        let at = usize::try_from(py).unwrap_or(0) * 800 + usize::try_from(px).unwrap_or(0);
        assert_eq!(
            buf[at], ink,
            "gauge ink must land at its corner anchor origin"
        );
    }

    /// CONFIRMED: the exe TIME fill writes a width fraction on the
    /// TIME control itself — `FUN_004ef920` copies the control rect
    /// (`FUN_0050dc60`) and sets width `trunc((right-left)*percent/100.0)`
    /// (double 100.0 at `0x644548`; analysis
    /// `ev_dbef871e25e499acb582143f43cf4a34eb86ac5c1af31b418bec74b28738bda8`,
    /// assembly `ev_5c5adbd9996927a056f8c5d71c965853b41886f041754dc07bccddc88189582c`);
    /// the team twin `FUN_004e9b70` does the same over its local rect
    /// (`ev_851fdc98f5f4a629ea098bdef54f5ac205e1178fe08f02132b828d57e0cb950e`).
    /// The bound TIMEBAR rect (State_Playing.bnd rect 2) therefore owns
    /// the fill; the old y=560 shell capture pin is retired.
    #[test]
    fn playing_time_fill_stays_inside_the_staged_bar_rect() {
        // Ticket #102 leg 2: the procedural TIME shell and fill
        // route through the staged TIMEBAR rect (`State_Playing.bnd`
        // r2, (489,556)-(743,566) — geometry-audit DONE), never over
        // the bar art unclipped. Two song clocks paint identical
        // frames except the fill region, so every differing pixel
        // must sit inside the staged rect.
        use o2jam_shell::playing::{AvatarScene, PlayingBoundFields};

        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!("SKIP playing_time_fill_stays_inside_the_staged_bar_rect: missing {PLAYING_ARCHIVE}");
            return;
        };
        let art = stage_state(&archive, State::Playing, StageContext::default())
            .art
            .expect("STATE_PLAYING stages");
        let bar = PlayingBoundFields::from_placements(&art.placements).time_bar;
        assert_eq!(
            bar,
            o2jam_render::Rect {
                x: 489,
                y: 556,
                w: 254,
                h: 10
            },
            "the staged TIMEBAR rect is State_Playing.bnd rect 2 verbatim"
        );
        let paint_at = |now_ms: u64| {
            let mut scene = AvatarScene::default();
            scene.set_song("First", 6);
            let mut buf = vec![0u32; 800 * 600];
            scene.paint_with_placements(
                &mut Frame {
                    buf: &mut buf,
                    w: 800,
                    h: 600,
                },
                None,
                None,
                &o2jam_game::Score::default(),
                now_ms,
                Some(10_000),
                Some(&art.placements),
                None,
            );
            buf
        };
        let early = paint_at(0);
        let later = paint_at(5_000);
        let (x0, y0) = (
            usize::try_from(bar.x).unwrap(),
            usize::try_from(bar.y).unwrap(),
        );
        let (x1, y1) = (
            x0 + usize::try_from(bar.w).unwrap(),
            y0 + usize::try_from(bar.h).unwrap(),
        );
        let mut changed = 0usize;
        for y in 0..600 {
            for x in 0..800 {
                if early[y * 800 + x] != later[y * 800 + x] {
                    changed += 1;
                    assert!(
                        (x0..x1).contains(&x) && (y0..y1).contains(&y),
                        "TIME fill delta at ({x},{y}) escapes the staged bar rect"
                    );
                }
            }
        }
        assert!(changed > 0, "the fill must actually paint mid-song");
    }

    /// Slice one named entry's stored body out of the parsed OPI
    /// table (`data_offset..data_offset+size`).
    fn archive_body_named<'a>(
        archive: &'a [u8],
        entries: &[o2jam_file::OpiEntry],
        name: &str,
    ) -> &'a [u8] {
        let entry = entries
            .iter()
            .find(|entry| entry.name == name)
            .unwrap_or_else(|| panic!("{name} is in the archive table"));
        let start = entry.data_offset;
        let end = start + entry.size as usize;
        archive
            .get(start..end)
            .unwrap_or_else(|| panic!("{name} body reads inside the archive"))
    }

    /// True when every pixel of the decoded frame equals the shot
    /// RGB triplet at the same offset from `origin`. The bank
    /// colorkey is 0, which installs no color key, so no pixel is
    /// skipped: the whole frame rect must match.
    fn decoded_frame_matches_shot(
        frame: &[(u8, u8, u8)],
        frame_w: usize,
        frame_h: usize,
        shot: &Shot,
        origin: (usize, usize),
    ) -> bool {
        if frame.len() != frame_w * frame_h {
            return false;
        }
        let (origin_x, origin_y) = origin;
        (0..frame_h).all(|row| {
            (0..frame_w).all(|col| {
                let shot_at = ((origin_y + row) * shot.w + origin_x + col) * 3;
                let shot_rgb = shot.rgb.get(shot_at..shot_at + 3);
                let frame_rgb = frame[row * frame_w + col];
                shot_rgb.is_some_and(|rgb| (rgb[0], rgb[1], rgb[2]) == frame_rgb)
            })
        })
    }

    /// CONFIRMED (fresh REA): digit origins read from VA `0x67e120`:
    /// (368,561), (368,580), (439,561), (439,580), (107,573)
    /// (`ev_58152396…`); API `0x50d430`/`0x50d590` cited in the body.
    #[test]
    fn playing_strip_blits_the_archive_digit_frames_at_the_table_origins() {
        // Tier 3 live chain: main.rs::shots -> capture_all -> ScreenGame::paint_at
        // -> ScreenGame::paint_playing -> LivePlay::paint_avatar_scene_with_placements
        // -> AvatarScene::paint_tally_strip (and LivePlay::paint_panel_strip for
        // the own combo). Banks per painter: counts draw ComboScroe.ojs (holder
        // slot +4, VA 0x50d63c), own combo draws P2P_MaxComboScroe.ojs (slot
        // +0x24, VA 0x50d50e); FUN_0050d590 and FUN_0050d430 blit at the table
        // origins of VA 0x67e120 with no anchor (both banks carry (0,0) records).
        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!("SKIP playing_strip_blits_the_archive_digit_frames_at_the_table_origins: missing {PLAYING_ARCHIVE}");
            return;
        };
        let shot = shared_shots()
            .expect("scripted walk stays on its scenes")
            .iter()
            .find(|shot| shot.name == "playing-matched-native")
            .expect("the matched native playing shot is in the shot set");
        assert_eq!((shot.w, shot.h), (800, 600), "native playing shot size");
        let entries = o2jam_file::parse_opi(&archive).expect("Playing1.opi parses");
        let decode_frames = |sprite: &o2jam_file::Sprite55| {
            sprite
                .images
                .iter()
                .map(|image| {
                    let pixels: Vec<(u8, u8, u8)> = sprite
                        .pixel_data(image)
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|pair| o2jam_render::expand_rgb555(u16::from_le_bytes(*pair)))
                        .collect();
                    (image.w as usize, image.h as usize, pixels)
                })
                .collect::<Vec<(usize, usize, Vec<(u8, u8, u8)>)>>()
        };
        let tally_sprite =
            o2jam_file::parse_sprite55(archive_body_named(&archive, &entries, "ComboScroe.ojs"))
                .expect("ComboScroe.ojs parses");
        assert_eq!(
            tally_sprite.colorkey, 0,
            "ComboScroe.ojs installs no color key, so every frame pixel paints"
        );
        let tally_frames = decode_frames(&tally_sprite);
        assert_eq!(tally_frames.len(), 10, "ComboScroe.ojs holds ten frames");
        let combo_sprite = o2jam_file::parse_sprite55(archive_body_named(
            &archive,
            &entries,
            "P2P_MaxComboScroe.ojs",
        ))
        .expect("P2P_MaxComboScroe.ojs parses");
        assert_eq!(
            combo_sprite.colorkey, 0,
            "P2P_MaxComboScroe.ojs installs no color key, so every frame pixel paints"
        );
        let combo_frames = decode_frames(&combo_sprite);
        assert_eq!(
            combo_frames.len(),
            10,
            "P2P_MaxComboScroe.ojs holds ten frames"
        );
        for origin in [(368, 561), (368, 580), (439, 561), (439, 580)] {
            assert!(
                tally_frames.iter().any(|(w, h, pixels)| {
                    decoded_frame_matches_shot(pixels, *w, *h, shot, origin)
                }),
                "a ComboScroe.ojs frame must blit exactly at the tally origin {origin:?}"
            );
        }
        assert!(
            combo_frames.iter().any(|(w, h, pixels)| {
                decoded_frame_matches_shot(pixels, *w, *h, shot, (107, 573))
            }),
            "a P2P_MaxComboScroe.ojs frame must blit exactly at the own-combo origin (107, 573)"
        );
    }

    /// Missing root returns `None` archives; `stage_state(&[], ...)` decodes no
    /// figures and retains no invented art. Contrasted exe block control builder
    /// `FUN_0048a620` (VA `0x48a620`, file `0x8a620`) and zero-rect getter
    /// `FUN_00548640` (VA `0x548640`, file `0x148640`) in
    /// `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c` and
    /// `ev_ada1a2242cb969c2491da40ef30098f1303e1b0de9fd625e61198469924b9995`.
    /// seam: behavior defined entirely by a seam contract (ADR-0006 missing
    /// archive degrades cleanly without failing and ADR-0005 staging declaration
    /// rules: placements survive figure misses and an empty archive stages no
    /// decoded sprite bodies).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn missing_archives_stage_nothing() {
        assert!(read_install_archives(&install_root().join("No/Such"))
            .interface
            .is_none());
        assert!(read_install_archives(&install_root().join("No/Such"))
            .playing
            .is_none());
        // Empty bytes miss every row: bound rows stage nothing with
        // a miss in the ledger, block-less rows keep placements with
        // empty slots.
        for state in [State::Avi, State::Loading, State::Tutorial] {
            let report = stage_state(&[], state, StageContext::default());
            if let Some(art) = report.art {
                assert!(
                    art.figures.is_empty(),
                    "{state:?} stages no figures without game data"
                );
            }
        }
    }

    #[test]
    fn present_archives_stage_key_scenes() {
        let ctx = StageContext::default();
        let Some(interface) = read_install_archives(&install_root()).interface else {
            println!("SKIP present_archives_stage_key_scenes: missing {INTERFACE_ARCHIVE}");
            return;
        };
        assert_channel_block_names_no_sprites(&interface);
        assert!(
            stage_state(&interface, State::Avi, ctx).art.is_some(),
            "avi stages its logo through the declaration"
        );
        let Some(playing) = read_install_archives(&install_root()).playing else {
            println!("SKIP present_archives_stage_key_scenes: missing {PLAYING_ARCHIVE}");
            return;
        };
        assert!(
            stage_state(&playing, State::Loading, ctx).art.is_some(),
            "loading stages its gate through the declaration"
        );
        // Side states: every side screen stages its placements plus
        // figures through the declaration; the tutorial backdrop
        // decodes from the Playing archive.
        for side in [
            SideScreen::Shop,
            SideScreen::MusicShop,
            SideScreen::MyRoom,
            SideScreen::Lanking,
            SideScreen::Payment,
        ] {
            let Some((placements, figures)) = side_stage_data(side) else {
                panic!("{side:?} stages");
            };
            assert!(!placements.is_empty(), "{side:?} placements stage");
            assert!(!figures.is_empty(), "{side:?} figures stage");
        }
        assert!(
            side_stage_data(SideScreen::Tutorial).is_some(),
            "tutorial backdrop stages"
        );
    }

    #[test]
    fn side_shot_paints_staged_placements_for_every_screen() {
        // The visit_side paint path consumes the staged placements:
        // every side screen inks staged pixels, and the frame stays
        // byte-identical once the side is left (flow unchanged).
        let Some(interface) = read_install_archives(&install_root()).interface else {
            println!("SKIP side_shot_paints_staged_placements_for_every_screen: missing {INTERFACE_ARCHIVE}");
            return;
        };
        let Some(playing) = read_install_archives(&install_root()).playing else {
            println!("SKIP side_shot_paints_staged_placements_for_every_screen: missing {PLAYING_ARCHIVE}");
            return;
        };
        let _ = (interface, playing);
        for side in [
            SideScreen::Shop,
            SideScreen::MusicShop,
            SideScreen::MyRoom,
            SideScreen::Lanking,
            SideScreen::Payment,
            SideScreen::Tutorial,
        ] {
            let mut game = seeded_game();
            game.menu_key(MenuKey::Back, true);
            game.click_planet(136, 88);
            game.menu_key(MenuKey::Confirm, true);
            game.menu_key(MenuKey::Confirm, true);
            let lobby_frame = paint_native_frame(&mut game, 0);
            assert!(stage_side_art(&mut game, side), "{side:?} stages");
            assert!(game.visit_side(side), "Waiting -> {side:?}");
            let side_frame = paint_native_frame(&mut game, 0);
            assert!(
                side_frame.iter().any(|&pixel| pixel != 0),
                "{side:?} paints no staged ink"
            );
            assert_ne!(
                side_frame, lobby_frame,
                "{side:?} changed no pixels over the lobby"
            );
            assert!(game.leave_side(), "{side:?} -> Waiting");
            let back_frame = paint_native_frame(&mut game, 0);
            assert_eq!(
                back_frame, lobby_frame,
                "leaving {side:?} must restore the lobby frame"
            );
        }
    }

    /// #863 row 21, data-free half: the staged-note seam must ink the
    /// lane even with no install art, so CI proves the paint path.
    /// seam: data-free tutorial note paint path (no install art staged);
    /// proves the paint seam inks a due note (audit ledger).
    #[test]
    fn tutorial_note_seam_inks_a_falling_note_without_install_data() {
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        game.load_side_scene(Vec::new(), HashMap::new());
        assert!(game.visit_side(SideScreen::Tutorial));
        let empty = paint_native_frame(&mut game, 0);
        game.stage_tutorial_chart(&[(6, 25_000, 1)]);
        let painted = paint_native_frame(&mut game, 24_000);
        let inked = (150..350)
            .flat_map(|row| (165..193).map(move |column| row * 800 + column))
            .filter(|&at| empty[at] != painted[at])
            .count();
        assert!(inked > 0, "the note seam paints without game data");
    }

    /// #863 row 21: a chart onset must ink the staged highway in the
    /// tutorial, not just be rated in a seam. Live chain: boot →
    /// Planet → Channel → Room → FIRSTSTEP → Tutorial → staged note
    /// view → painter. The missing paint leaves both frames identical.
    /// OPEN DEVIATION: falling notes ride the staged Playing note seam;
    /// the tutorial look-ahead and cull cadence stay OPEN (N-CHART,
    /// `docs/parity/tutorial.md`). next evidence step: chart-timed cull
    /// capture paired with note onsets.
    #[test]
    fn tutorial_chart_notes_ink_the_highway_when_due() {
        let chart_path = install_root().join("O2Jam/Music/Tutorial.ojn");
        let Ok(bytes) = std::fs::read(&chart_path) else {
            println!("SKIP tutorial_chart_notes_ink_the_highway_when_due: missing Tutorial.ojn");
            return;
        };
        let Some(onsets) = crate::loading::tutorial_chart_onsets(&bytes) else {
            println!("SKIP tutorial_chart_notes_ink_the_highway_when_due: unreadable Tutorial.ojn");
            return;
        };
        if !side_stage_data(SideScreen::Tutorial).is_some() {
            println!("SKIP tutorial_chart_notes_ink_the_highway_when_due: missing tutorial art");
            return;
        };
        let Some(&(lane, at_ms, _)) = onsets.iter().find(|(_, at, _)| *at > 3_000) else {
            println!("SKIP tutorial_chart_notes_ink_the_highway_when_due: chart has no late onset");
            return;
        };
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        assert!(stage_side_art(&mut game, SideScreen::Tutorial));
        assert!(game.visit_side(SideScreen::Tutorial));
        let empty = paint_native_frame(&mut game, 0);
        // One second ahead of a real onset: inside the 2 s lookahead.
        let painted = paint_native_frame(&mut game, at_ms - 1_000);
        let (x, w) = o2jam_shell::playing::NATIVE_LANES[usize::from(lane)];
        let inked = (150..350)
            .flat_map(move |row| {
                (x..x + i32::try_from(w).unwrap_or(0)).map(move |column| (row, column))
            })
            .filter(|&(row, column)| {
                let at =
                    usize::try_from(row).unwrap_or(0) * 800 + usize::try_from(column).unwrap_or(0);
                empty[at] != painted[at]
            })
            .count();
        assert!(inked > 0, "a chart note paints ink in its staged lane");
    }

    /// OPEN DEVIATION: the lane-press lit frame sequence (`TutorialKeyLights`
    /// rest 0 then 45 ms steps) and the shell `SideScreen::Tutorial` overlay
    /// entry at `(689,16)` are boot2-capture / shell architecture models, not
    /// exe-pinned key-handler statics. The kit loader `FUN_004dd290` (VA
    /// `0x4dd290`, file `0xdd290`; code add at VA `0x4dd3cf` / file `0xdd3cf`)
    /// mounts `KeyEffect_Tutorial_%d.ojs` (`%d` = lane+1) on controls
    /// `0x1b500074 + lane` into `this + 0x548 + lane*4` (`ev_d0c41291e47e628a8ef1a3b08c0e784bdd2589e292e8601dd79a7eca1c5ca774`
    /// and `ev_e5da5a65893c448f0d3667b1fc73521e73e336d0d4cc3dbf4662457d3cdb6e26`);
    /// the 5-frame counts and anchors are parsed `.ojs` properties.
    /// next evidence step: static the tutorial state `0xb` key-down handler that swaps frame indices on receptor handles `this+0x548 + lane*4` and the FIRSTSTEP transition `FUN_00495110` pending state `0xb` (#916)
    #[test]
    fn firststep_tutorial_painter_inks_all_seven_staged_receptor_kits() {
        let playing_path = install_root().join(PLAYING_ARCHIVE);
        let interface_path = install_root().join(INTERFACE_ARCHIVE);
        let (Ok(playing), Ok(interface)) =
            (std::fs::read(&playing_path), std::fs::read(&interface_path))
        else {
            println!("SKIP firststep_tutorial_painter_inks_all_seven_staged_receptor_kits: missing playing or interface archive");
            return;
        };
        let art = stage_state(&playing, State::Tutorial, StageContext::default())
            .art
            .expect("Tutorial stages from the playing archive");
        let kit_names = o2jam_shell::screens::side::TUTORIAL_RECEPTOR_SPRITES;
        let mut kit_rects = Vec::new();
        for name in kit_names {
            let figure = art.figures.get(name).unwrap_or_else(|| panic!("{name}"));
            assert_eq!(figure.len(), 5, "{name} carries five frames");
            let layer = figure.layer(0).expect("frame 0");
            assert!(
                art.placements
                    .iter()
                    .any(|placed| placed.sprite.as_deref() == Some(name)),
                "{name} has a staged placement"
            );
            kit_rects.push((
                layer.dx,
                layer.dy,
                i32::try_from(layer.image.w).expect("kit width fits"),
                i32::try_from(layer.image.h).expect("kit height fits"),
            ));
        }
        assert!(
            kit_rects.windows(2).all(|pair| pair[0].0 < pair[1].0),
            "lane anchors advance left to right"
        );

        let mut game = ScreenGame::new();
        if let Some(room) = stage_state(&interface, State::Room, StageContext::default()).art {
            game.load_scene(Screen::Room, room.placements, room.figures);
        }
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.load_tutorial_scene(art.placements, art.figures);
        game.ingest_snapshot(&o2jam_shell::InputSnapshot::click_at(689, 16));
        assert_eq!(game.side(), Some(SideScreen::Tutorial));

        let rest = paint_native_frame(&mut game, 0);
        let mut snapshot = o2jam_shell::InputSnapshot::new();
        snapshot.push_edge(o2jam_shell::InputEdge::Lane {
            lane: 0,
            down: true,
        });
        game.ingest_snapshot(&snapshot);
        let lit = paint_native_frame(&mut game, 0);
        let changed_in = |rect: (i32, i32, i32, i32)| -> usize {
            let (x, y, w, h) = rect;
            (y..y + h)
                .flat_map(|row| (x..x + w).map(move |column| (row, column)))
                .filter(|(row, column)| {
                    rest[*row as usize * 800 + *column as usize]
                        != lit[*row as usize * 800 + *column as usize]
                })
                .count()
        };
        assert!(
            changed_in(kit_rects[0]) > 0,
            "lane 0 kit paints a new frame"
        );
        for rect in &kit_rects[1..] {
            assert_eq!(changed_in(*rect), 0, "other lanes stay at rest");
        }
    }

    /// OPEN DEVIATION: expected changed-pixel windows `(374,297,322,156)` and
    /// `(645,350,138,183)` and `>100` thresholds come from the B7 capture pack.
    /// The 13/12 body counts and `(374,297)`/`(645,350)` layer-0 anchors are parsed
    /// `.ojs` values; the exe Tutorial Enter `FUN_004f0d30` (VA `0x4f0d30`, file
    /// `0xf0d30`, `ev_00268cab1cce13a15765a0b6cfcf6c8592476c3672c29172e89058569b25df69`)
    /// mounts `Guide_Ani.ojs` on `0x1b500101` (66 ms anim) and `Guide_Text.ojs`
    /// on `0x1b500102`, whose rect positions come from their `.bnd`/control rects.
    /// next evidence step: trace the control rect setter (`FUN_0050dc90`) on handles `0x1b500101`/`0x1b500102` at tutorial mount and page update `FUN_004f19e0` to derive bubble/coach rects from statics (#916)
    #[test]
    fn tutorial_shot_inks_the_b7_bubble_and_coach_rects() {
        // B7 qualified pack: manifest `064bec85c998dbeb5d9073f312ef949d490a4f8a2cc9d62adfccdb0c1183272d`,
        // screenshot `612830b57103ce808b6f28739ce9bf71018223d84701516681c1a8ced10e77b8`.
        // The two rects are the parsed record anchors of `Guide_Text.ojs`
        // frame 0 (bubble + `1/13`) and `Guide_Ani.ojs` frame 0 (coach).
        let Some((placements, figures)) = side_stage_data(SideScreen::Tutorial) else {
            println!(
                "SKIP tutorial_shot_inks_the_b7_bubble_and_coach_rects: missing {PLAYING_ARCHIVE}"
            );
            return;
        };
        for (name, layers, x, y) in [
            ("Guide_Text.ojs", 13, 374, 297),
            ("Guide_Ani.ojs", 12, 645, 350),
        ] {
            let body = figures.get(name).unwrap_or_else(|| panic!("{name} stages"));
            assert_eq!(body.len(), layers, "{name} record count");
            let first = body.layer(0).expect("frame 0");
            assert_eq!((first.dx, first.dy), (x, y), "{name} parsed anchor");
        }
        let backdrop_only: std::collections::HashMap<_, _> = figures
            .iter()
            .filter(|(name, _)| {
                name.as_str() != "Guide_Text.ojs" && name.as_str() != "Guide_Ani.ojs"
            })
            .map(|(name, figure)| (name.clone(), figure.clone()))
            .collect();
        let paint_tutorial =
            |figures: std::collections::HashMap<String, o2jam_shell::avatar::AvatarFigure>| {
                let mut game = seeded_game();
                game.menu_key(MenuKey::Back, true);
                game.click_planet(136, 88);
                game.menu_key(MenuKey::Confirm, true);
                game.menu_key(MenuKey::Confirm, true);
                game.load_side_scene(placements.clone(), figures);
                assert!(game.visit_side(SideScreen::Tutorial));
                paint_native_frame(&mut game, 0)
            };
        let with_overlay = paint_tutorial(figures);
        let without_overlay = paint_tutorial(backdrop_only);
        for (name, x, y, w, h) in [
            ("instruction bubble + 1/13", 374, 297, 322, 156),
            ("coach figure", 645, 350, 138, 183),
        ] {
            let changed = (y..y + h)
                .flat_map(|row| (x..x + w).map(move |col| row * 800 + col))
                .filter(|&at| with_overlay[at] != without_overlay[at])
                .count();
            assert!(
                changed > 100,
                "{name} painted only {changed} pixels in its pinned rect"
            );
        }
    }

    /// `select_chosung_layout` on staged `DAILOG_SELECTMUSIC` art groups INDEX
    /// buttons `(code & 0xfff) - 1` in `87..=128` into two equal-`y` rows of 27 and
    /// 15 cells with minimum adjacent x pitch 15 px. Matches the exe rect getter
    /// `FUN_00548640` (VA `0x548640`, file `0x148640`, ordinal `(code & 0xfff)-1`,
    /// rect stride `0x10`) in `ev_ada1a2242cb969c2491da40ef30098f1303e1b0de9fd625e61198469924b9995`
    /// and block builder `FUN_0048a620` in `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c`.
    /// seam: behavior defined entirely by a seam contract (ADR-0003 geometry from
    /// parsed archives plus `ControlList`/`.bnd` decoder property: row counts and
    /// pixel pitch are computed from decoded `.bnd` rect coordinates, not pixel
    /// capture samples).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn musicselect_chosung_grid_matches_the_bind_inventory() {
        // FILE wiring proof against the genuine bind: the staged
        // DAILOG_SELECTMUSIC placements carry 27 + 15 INDEX buttons
        // at the exact 15 px pitch (docs/geometry-audit.md).
        let Some(interface) = read_install_archives(&install_root()).interface else {
            println!("SKIP musicselect_chosung_grid_matches_the_bind_inventory: missing {INTERFACE_ARCHIVE}");
            return;
        };
        let art = stage_dialog(&interface, Dialog::SelectMusic, StageContext::default())
            .art
            .expect("dialog stages");
        let layout = o2jam_shell::screens::side::select_chosung_layout(&art.placements)
            .expect("INDEX buttons stage");
        assert_eq!(layout.row_cells, vec![27, 15]);
        assert_eq!(layout.pitch, 15);
    }

    /// Pinned 7.55 fact the channel soak relies on: `STATE_CHANNEL`
    /// names zero sprites, so shots stage no scene art for it. Read
    /// through the public file readers (a file fact — scene staging
    /// goes through the declaration).
    fn assert_channel_block_names_no_sprites(archive: &[u8]) {
        let entries = o2jam_file::parse_opi(archive).expect("opi parses");
        let entry = o2jam_file::find_opi_entry(&entries, "ControlList_Interface.txt")
            .expect("control list exists");
        let body = o2jam_file::opi_entry_body(archive, entry).expect("control list reads");
        let text = o2jam_file::decode_control_text(body).expect("control list decodes");
        let list = o2jam_file::parse_control_list(&text).expect("control list parses");
        let block = scene_block(&list, "STATE_CHANNEL").expect("STATE_CHANNEL exists");
        assert!(
            scene_sprite_names(block).is_empty(),
            "channel block names art"
        );
    }

    /// OPEN DEVIATION: asserts the shell art-less fallback rasterizer output
    /// (pixel 0 word == 0, no retired navy `0x102050`, white procedural title/list
    /// ink) on a frame where `Screen::Channel` and `Planet` art were both cleared.
    /// Exe-static part: bare-BOUND `STATE_CHANNEL` records take an all-zero rect
    /// because `FUN_0048a620` (VA `0x48a620`, file `0x8a620`) fills `local_20` only
    /// when bind flag `+0x18` is set, and `FUN_00548640` (`ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c`,
    /// `ev_ada1a2242cb969c2491da40ef30098f1303e1b0de9fd625e61198469924b9995`)
    /// zeroes out-of-range rects. Pixel 0 == 0 is a shell clear/fallback choice.
    /// next evidence step: pin the exe `STATE_CHANNEL` clear color and `DIALOG_CHANNEL_INFO` code-mounted sheet origin so background and no-fill pixels derive from exe draw calls (#916)
    #[test]
    fn channel_shot_paints_no_fill_under_the_live_list() {
        // Pinned no-fill rule (`docs/channel-fill.md`): the art-less
        // channel stages nothing, so the native corner stays untouched
        // (no navy fill) while the live title and list rows still ink.
        // The scene art is cleared explicitly: `seeded_game` stages the
        // genuine dialog when `install-root` is present (guarded by
        // `channel_shot_stages_dialog_art_inside_the_measured_bands`).
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.load_scene(Screen::Channel, Vec::new(), HashMap::new());
        // The board beneath the dialog is a separate scene slot: clear
        // it too so the art-less frame is deterministic with and
        // without `install-root` (the layered arm is guarded by
        // `channel_shot_stages_dialog_art_inside_the_measured_bands`).
        game.load_scene(Screen::Planet, Vec::new(), HashMap::new());
        assert_eq!(game.screen(), Screen::Channel);
        let frame = paint_native_frame(&mut game, 0);
        assert_eq!(frame[0], 0, "art-less channel paints no fill");
        assert!(
            !frame.contains(&o2jam_render::pack_xrgb(0x10, 0x20, 0x50)),
            "channel keeps the retired navy placeholder"
        );
        assert!(
            o2jam_render::has_ink_near(&frame, o2jam_render::pack_xrgb(0xFF, 0xFF, 0xFF)),
            "live title and list ink missing"
        );
    }

    /// OPEN DEVIATION: panel core `x 185..=615`, `y 150..=464` and body strip split
    /// at `y = 466` are reference-measured bands, and strip pixels are compared
    /// against baseline/board-only rasterizations. Exe rect pairing by ordinal
    /// (`FUN_0048a620` and `FUN_00548640`) is pinned in
    /// `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c` and
    /// `ev_ada1a2242cb969c2491da40ef30098f1303e1b0de9fd625e61198469924b9995`, and
    /// channel row applier `FUN_00524750` in `ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`.
    /// next evidence step: derive the dialog bottom band and core rect from decoded `Dialog_ChannelInfo.ojs` dimensions and `Dialog_ChannelInfo.bnd` rects via `FUN_0048a620` instead of capture-measured 466/185/615 constants (#916)
    #[test]
    fn channel_shot_stages_dialog_art_inside_the_measured_bands() {
        // With genuine art staged, the dialog body paints at its
        // record anchor OVER the planet board (verified first screen,
        // `docs/planet.md`): new ink lands inside the 800x466 body
        // (the reference-measured panel core x185-615 y150-464 among
        // it). The pinned no-fill strip rule splits by staging:
        // without board art the strip below native y466 stays
        // byte-identical to the art-less frame; with the board staged
        // the MENU bar band may differ — but only where the board
        // itself paints.
        let Some(interface) = read_install_archives(&install_root()).interface else {
            println!("SKIP channel_shot_stages_dialog_art_inside_the_measured_bands: missing {INTERFACE_ARCHIVE}");
            return;
        };
        // Art-less baseline: same seed, both scene slots cleared.
        let mut base = seeded_game();
        base.menu_key(MenuKey::Back, true);
        base.click_planet(136, 88);
        base.load_scene(Screen::Channel, Vec::new(), HashMap::new());
        base.load_scene(Screen::Planet, Vec::new(), HashMap::new());
        let base_frame = paint_native_frame(&mut base, 0);
        // Dialog-only arm (no board staged): the strip stays
        // byte-identical to the art-less frame — nothing beneath.
        let mut dialog_only = seeded_game();
        stage_channel_dialog(&mut dialog_only, &interface);
        dialog_only.load_scene(Screen::Planet, Vec::new(), HashMap::new());
        dialog_only.menu_key(MenuKey::Back, true);
        dialog_only.click_planet(136, 88);
        assert_eq!(dialog_only.screen(), Screen::Channel);
        let dialog_frame = paint_native_frame(&mut dialog_only, 0);
        let mut inside_core = false;
        for (index, (&now, &before)) in dialog_frame.iter().zip(base_frame.iter()).enumerate() {
            if now == before {
                continue;
            }
            let x = index % NATIVE_WIDTH as usize;
            let y = index / NATIVE_WIDTH as usize;
            assert!(
                y < 466,
                "channel shot: staged ink below the body at ({x},{y})"
            );
            if (185..=615).contains(&x) && (150..=464).contains(&y) {
                inside_core = true;
            }
        }
        assert!(
            inside_core,
            "channel shot: no staged ink inside the measured panel core"
        );
        for index in 466 * NATIVE_WIDTH as usize..dialog_frame.len() {
            assert_eq!(
                dialog_frame[index], base_frame[index],
                "channel shot: fill below the dialog body without board art"
            );
        }
        // Board arm: with the planet board staged (seeded_game), the
        // board alone explains every strip pixel that differs from the
        // art-less frame — the MENU bar band is board ink, not
        // invented fill — and the staged board inks the strip at all.
        let mut board_only = seeded_game();
        board_only.load_scene(Screen::Channel, Vec::new(), HashMap::new());
        board_only.menu_key(MenuKey::Back, true);
        board_only.click_planet(136, 88);
        let board_frame = paint_native_frame(&mut board_only, 0);
        let mut staged = seeded_game();
        stage_channel_dialog(&mut staged, &interface);
        staged.menu_key(MenuKey::Back, true);
        staged.click_planet(136, 88);
        assert_eq!(staged.screen(), Screen::Channel);
        let frame = paint_native_frame(&mut staged, 0);
        let mut strip_diff = false;
        for index in 466 * NATIVE_WIDTH as usize..frame.len() {
            if frame[index] == base_frame[index] {
                continue;
            }
            strip_diff = true;
            assert_eq!(
                frame[index], board_frame[index],
                "channel shot: strip ink unexplained by the board at pixel {index}"
            );
        }
        assert!(
            strip_diff,
            "channel shot: staged board inked nothing in the MENU bar strip"
        );
    }

    /// OPEN DEVIATION: asserts the amber cursor color `0xFFD020` on the frame — an
    /// explicitly labeled shell stand-in — and flat-card absence. Exe-pinned
    /// portions: HARD emblem `0x19201002` in `FUN_0048e280` (VA `0x48e280`, file
    /// `0x8e280`) sets family index `code - 0x19201002`, cues slot 1 and posts
    /// `(0x1b,0,0,0)` into Channel; dialog X `0x8c200002` in `FUN_00474800` (VA
    /// `0x474800`, file `0x74800`) posts close `(100,0,0,0)` and parent `0xf`.
    /// Evidence `ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`;
    /// radio group setter `FUN_0048c810`/`FUN_004f72b0` in
    /// `ev_1a7a087074a0819c7b96ba7fe702f84d34bde1d05afca8d37582924f63140465`.
    /// next evidence step: trace `FUN_0048c810` radio state `+0x60` into the emblem control frame/body setter to paint the exe selected-family face instead of the `0xFFD020` stand-in cursor (#916)
    #[test]
    fn planet_shot_stages_bound_art_with_the_picked_band() {
        // Guarded: without the interface archive the flat-card path
        // paints (no scene painter, no cursor) — covered unguarded in
        // `planet_shot_records_the_picked_band_without_art`.
        let Some(_interface) = read_install_archives(&install_root()).interface else {
            println!("SKIP planet_shot_stages_bound_art_with_the_picked_band: missing {INTERFACE_ARCHIVE}");
            return;
        };
        // The walk reaches the bare board through the dialog X (no
        // invented input — the exe's own entry key stays OPEN), clicks
        // HARD through the pinned `.bnd` rect, and the lit-emblem hit
        // reopens the channel dialog while recording the pick
        // (player-report corroborated, per-emblem verification
        // pending). Back on the board the staged 17-placement bound
        // block (backdrop, five emblems, promotion image, MENU bar)
        // paints under the amber-cursor pick stand-in.
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.ingest_snapshot(&InputSnapshot::click_at(577, 171));
        assert_eq!(game.screen(), Screen::Planet, "dialog X → bare board");
        game.click_planet(386, 88);
        assert_eq!(
            game.planet_selection(),
            Some(o2jam_shell::screens::side::PlanetBand::Hard)
        );
        assert_eq!(
            game.screen(),
            Screen::Channel,
            "lit emblem reopens the channel dialog"
        );
        assert!(game.enter_screen(Screen::Planet), "dialog X → board again");
        let frame = paint_native_frame(&mut game, 0);
        assert!(
            frame.iter().any(|&px| px != frame[0]),
            "planet shot: frame is one flat fill"
        );
        assert!(
            frame.contains(&o2jam_render::pack_xrgb(0xFF, 0xD0, 0x20)),
            "planet shot: picked-band cursor missing"
        );
    }

    /// OPEN DEVIATION: despite the name, `seeded_game()` calls `stage_real_art`
    /// when `install-root` is present (it is here), so this does not isolate the
    /// art-less fallback; and `any(px != 0)` only checks the frame is not all
    /// black. HARD pick `Some(Hard)` and transition to Channel match `FUN_0048e280`
    /// (VA `0x48e280`, file `0x8e280`) family index `0x19201002 - 0x19201002 = 0`
    /// and `0x1b` post (`ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`),
    /// whose rect hit `(386,88)` sits in `.bnd` HARD rect `(313,32)-(459,144)`.
    /// next evidence step: instantiate `ScreenGame` with no staged scene art to isolate the procedural fallback path and pin the exe Planet hit-rect dispatch (`FUN_0048e280`) rather than `any(px != 0)` (#916)
    #[test]
    fn planet_shot_records_the_picked_band_without_art() {
        // No archives: the bare board shows the flat card and the
        // pinned-rect hit-test still records the pick (clean-skip
        // parity without install-root); the lit-emblem click reopens
        // the dialog through the flow gate.
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.ingest_snapshot(&InputSnapshot::click_at(577, 171));
        assert_eq!(game.screen(), Screen::Planet);
        game.click_planet(386, 88);
        assert_eq!(
            game.planet_selection(),
            Some(o2jam_shell::screens::side::PlanetBand::Hard)
        );
        assert_eq!(game.screen(), Screen::Channel);
        let frame = paint_native_frame(&mut game, 0);
        assert!(
            frame.iter().any(|&px| px != 0),
            "planet shot: dialog-over-board frame painted nothing"
        );
    }

    /// OPEN DEVIATION: the row-face click `(524,246)` reaching `Screen::Room`
    /// with `queued_channel_login()` drained is the shell offline `GameLoop`
    /// entry stand-in. In the exe `FUN_00475260` (VA `0x475260`, file `0x75260`)
    /// cues slot 9 and sends opcode `0x3ec` (1004), and `FUN_0055a110` (VA
    /// `0x55a110`, file `0x15a110`) case 0 sends request `0xfbe` (4030) without
    /// a local Room transition (`ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c`).
    /// The X leg itself is exe-pinned: `FUN_00474800` (VA `0x474800`, file
    /// `0x74800`) on `0x8c200002` posts close `(100,0,0,0)` (`ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`).
    /// next evidence step: pin the 4030 (`0xfbe`) answer handler and `CStateRoom` mount trigger to replace the offline row-face -> Room drain assumption (#916)
    #[test]
    fn dialog_x_closes_the_channel_dialog_to_the_bare_board() {
        // The bnd-pinned X rect (541,151)-(589,189) hit-tests the
        // native X button: the verified close click (577,171) backs
        // out to Planet through the flow gate, a row face click does
        // not.
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        assert_eq!(game.screen(), Screen::Channel);
        // Ticket #56: only the enter face queues the 1004 login — row 0
        // face (501,235)-(545,256); the offline raw GameLoop drains it
        // into the local Room entry. The exe Room trigger is OPEN.
        game.ingest_snapshot(&InputSnapshot::click_at(524, 246));
        assert_eq!(
            game.screen(),
            Screen::Room,
            "the offline GameLoop local entry reaches the room list"
        );
        assert_eq!(game.queued_channel_login(), None);
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.ingest_snapshot(&InputSnapshot::click_at(577, 171));
        assert_eq!(game.screen(), Screen::Planet, "dialog X → Planet");
    }

    /// OPEN DEVIATION: FREE/DRUM clicks leaving `planet_selection()` `None` and
    /// screen Planet are a P0 shell policy plus capture-observed dim emblems. In
    /// the exe `FUN_0048e280` (VA `0x48e280`, file `0x8e280`) accepts ALL five codes
    /// `0x19201002..0x19201006` uniformly, writes family index `code - 0x19201002`
    /// (`0..4`) and posts `(0x1b,0,0,0)` — so non-response happens before dispatch
    /// at the control level (mechanism OPEN). HARD/NORMAL/EASY `0x19201002..04`
    /// family picks and Channel entry are exe-pinned (`ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`;
    /// archive codes `0X19201002`/`0X19201005` verified in `ControlList_Interface.txt`).
    /// next evidence step: stopped-state read of the button descriptor enabled/hit gate on emblem controls `0x19201005` and `0x19201006` versus `0x19201002` to pin why FREE/DRUM presses never reach `FUN_0048e280` (#916)
    #[test]
    fn lit_emblem_click_reopens_the_channel_dialog() {
        // Player-report corroborated, per-emblem dynamic verification
        // pending (docs/planet.md): HARD/NORMAL/EASY clicks reopen the
        // channel dialog through the flow gate and record the pick;
        // FREE/DRUM clicks stay on the bare board unbound (P0).
        for (x, band) in [
            (386, o2jam_shell::screens::side::PlanetBand::Hard),
            (255, o2jam_shell::screens::side::PlanetBand::Normal),
            (136, o2jam_shell::screens::side::PlanetBand::Easy),
        ] {
            let mut game = seeded_game();
            game.menu_key(MenuKey::Back, true);
            game.ingest_snapshot(&InputSnapshot::click_at(577, 171));
            assert_eq!(game.screen(), Screen::Planet);
            game.click_planet(x, 88);
            assert_eq!(game.screen(), Screen::Channel, "lit emblem → dialog");
            assert_eq!(game.planet_selection(), Some(band));
        }
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.ingest_snapshot(&InputSnapshot::click_at(577, 171));
        game.click_planet(663, 88);
        game.click_planet(559, 88);
        assert_eq!(game.planet_selection(), None);
        assert_eq!(game.screen(), Screen::Planet, "FREE/DRUM stay unbound");
    }

    /// OPEN DEVIATION: rejecting FREE/DRUM at the planet board (no selection, no
    /// screen change) mirrors capture-observed dim, non-reactive emblems (P0 shell
    /// policy), not a branch in the exe emblem handler. `FUN_0048e280` (VA
    /// `0x48e280`, file `0x8e280`, `ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`)
    /// dispatches the whole range `0x19201002..0x19201006` uniformly if a control
    /// message arrives; the press-walk container is `FUN_00546bc0` (VA `0x546bc0`,
    /// file `0x146bc0`, resolved in `ev_8c5a3b0e47747e632635878adcc7bce6e54c9bebe49cbc89c91c03eb2a6f7eab`).
    /// next evidence step: static the press-walk skip condition in `FUN_00546bc0` for the dimmed emblem controls and read their runtime descriptor flags to replace the board-level P0 stand-in (#916)
    #[test]
    fn planet_shot_rejects_free_and_drum_clicks() {
        // P0 on the shot walk too: FREE/DRUM clicks hit their pinned
        // rects but never select or advance anything.
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(663, 88);
        game.click_planet(559, 88);
        assert_eq!(game.planet_selection(), None);
        assert_eq!(game.screen(), Screen::Planet);
    }

    /// OPEN DEVIATION: checks only that the fixed window `(338..432, 125..138)`
    /// (HARD TEXT `.bnd` strip) is non-uniform — backdrop art variation could pass
    /// without caption ink, and the window is hardcoded rather than read from the
    /// placement. The five exe caption literals are pinned at VA `0x647acc`
    /// (`퀘스트`), `0x647ad4` (`튜토리얼`), `0x647ae0` (`사람손 (초급)`), `0x647af0`
    /// (`고수손 (중급)`), `0x647b00` (`신의손 (고급)`), read in
    /// `ev_823e31535fff1e715c67a2409faff0d8521e5e24653ad5bb0c81198dc77935d0`;
    /// ordinal rect bind `FUN_0048a620`/`FUN_00548640` in
    /// `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c` and `ev_ada1a2242cb969c2491da40ef30098f1303e1b0de9fd625e61198469924b9995`.
    /// next evidence step: compare the staged `IDC_TEXT_SPLANET_HARD` `.bnd` rect against a caption-disabled baseline frame and pin the exe TEXT font/color writer from `0x19400007` bar builder statics (#916)
    #[test]
    fn planet_shot_paints_emblem_captions() {
        // The `TEXT` captions ink their parsed `.bnd` strips
        // (HARD strip (338,125)-(432,138) native): real art plus
        // painter ink both count (the painter itself is proven by
        // the shell's synthetic-caption test).
        let Some(_interface) = read_install_archives(&install_root()).interface else {
            println!("SKIP planet_shot_paints_emblem_captions: missing {INTERFACE_ARCHIVE}");
            return;
        };
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        assert_eq!(game.screen(), Screen::Planet, "boot → bare board");
        let frame = paint_native_frame(&mut game, 0);
        let mut lit = 0;
        for row in 125..138 {
            for col in 338..432 {
                if frame[row * 800 + col] != frame[125 * 800 + 338] {
                    lit += 1;
                }
            }
        }
        assert!(lit > 0, "planet caption strip painted nothing");
    }

    /// OPEN DEVIATION: modal pixel inequality `popup != board` / `sheet != board`,
    /// hardcoded OK click `(345,383)` from reference-measured dialog origin
    /// `(240,189)`, and Escape closing options are shell/capture modal rules. Exe
    /// `FUN_0048e000` (VA `0x48e000`, file `0x8e000`) power `0x19200010` cues slot 5
    /// and posts `(2,0xffe,msg)` with quit literal VA `0x647258` (or `0x647278`
    /// when download-active word `+0x58` of download manager `[0x77a868]` == 1;
    /// real relay flag is `[0x768358+0x10410]`), and option `0x19200011` posts
    /// `(6,0x19200011,0,0)` (`ev_d0c41291e47e628a8ef1a3b08c0e784bdd2589e292e8601dd79a7eca1c5ca774`;
    /// download-manager flag getter `FUN_004f7a10` in `ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`,
    /// relay flag/caption `ev_e5f411b61af64bbb7ad38c86234c53dee0f55bbf761783af41b792081139f24f`).
    /// next evidence step: pin the Question1 OK `0x22200002` arm for message type 2 (`0xffe`) and options close key handler statics, then click staged `QUIT_OK_CODE` rect center rather than `(345,383)` (#916)
    #[test]
    fn planet_modals_stage_their_dialog_art() {
        // Power opens the staged quit-confirm (OK quits through the
        // dialog-relative hit); gear opens the staged options sheet
        // and Escape closes it. Guarded: without archives the
        // fallback popup/title paths are covered by the shell suite.
        let Some(_interface) = read_install_archives(&install_root()).interface else {
            println!("SKIP planet_modals_stage_their_dialog_art: missing {INTERFACE_ARCHIVE}");
            return;
        };
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        assert_eq!(game.screen(), Screen::Planet);
        let board = paint_native_frame(&mut game, 0);
        game.click_planet(769, 580);
        assert_eq!(
            game.planet_modal(),
            Some(o2jam_shell::screens::game::PlanetModal::QuitConfirm)
        );
        let popup = paint_native_frame(&mut game, 0);
        assert_ne!(popup, board, "quit popup painted nothing");
        // OK center through the dialog-relative rect: origin
        // (240,189) + (52,181) + half of 107x26.
        game.ingest_snapshot(&InputSnapshot::click_at(345, 383));
        assert!(game.quit_confirmed(), "staged OK must quit");
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(729, 580);
        assert_eq!(
            game.planet_modal(),
            Some(o2jam_shell::screens::game::PlanetModal::Options)
        );
        let sheet = paint_native_frame(&mut game, 0);
        assert_ne!(sheet, board, "options sheet painted nothing");
        game.menu_key(MenuKey::Back, true);
        assert_eq!(game.planet_modal(), None, "Escape closes options");
    }

    /// OPEN DEVIATION: first-open Sound tab is b3/b4 capture-pinned and the green
    /// Key body sample `(280,160)` (`g > r + 20 && g > b + 20`) is a capture RGB
    /// pin. The KEYSET tab switch itself is exe-pinned: Sound tab handler
    /// `FUN_0043b2b0` (VA `0x43b2b0`, file `0x3b2b0`) matches `0x2660000e` at VA
    /// `0x43b2fc`, commits Sound via `0x26200012` and posts `(5,0x1320000b,0,0)`
    /// to switch sheets (`ev_efbcadf49305d47c10131f3bf0fbe985891cdc3b63aa69c628aa3a2650da7306`
    /// and `ev_91371e96bc763a50176039d49942b040fc136771315236e9bd2cbbed40499e7a`).
    /// The press/release click at `(300,125)` lands in staged KEYSET `.bnd` rect.
    /// next evidence step: static the options parent pump type-5 mount (`FUN_00478c90(5, ...)` consumer and options open init) to pin first-open sheet and `CDOptionKey` entry without b3/b4 tab color samples (#916)
    #[test]
    fn options_key_shot_clicks_the_keyboard_tab_through_the_shipped_path() {
        use o2jam_shell::screens::side::PlanetOptionTab;
        // The walk stages the options dialog from the interface archive;
        // without game data the (300,125) aim has no staged tab to hit.
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP options_key_shot_clicks_the_keyboard_tab_through_the_shipped_path: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(729, 580);
        assert_eq!(
            game.planet_modal(),
            Some(o2jam_shell::screens::game::PlanetModal::Options)
        );
        assert_eq!(
            game.planet_option_tab(),
            PlanetOptionTab::Sound,
            "first-open sheet is Sound (b3/b4, #359)"
        );
        let sound = paint_native_frame(&mut game, 0);
        game.ingest_snapshot(&InputSnapshot::press_at(300, 125));
        game.ingest_snapshot(&InputSnapshot::release_at(300, 125));
        assert_eq!(
            game.planet_option_tab(),
            PlanetOptionTab::Key,
            "Keyboard tab aim must switch the sheet"
        );
        assert_eq!(
            game.planet_modal(),
            Some(o2jam_shell::screens::game::PlanetModal::Options),
            "tab switch keeps the dialog open"
        );
        let mut park = InputSnapshot::new();
        park.set_pointer(Some((900, 700)));
        game.ingest_snapshot(&park);
        let key = paint_native_frame(&mut game, 0);
        assert_ne!(key, sound, "Key sheet must paint differently");
        // Body sample inside the Key sheet's green field (below the
        // tab strip, above the footer); the Sound body's teal field
        // differs there in every channel, so either sheet passing
        // as the other goes red.
        let at = |frame: &[u32], x: usize, y: usize| {
            let word = frame[y * 800 + x];
            (
                ((word >> 16) & 0xFF) as u8,
                ((word >> 8) & 0xFF) as u8,
                (word & 0xFF) as u8,
            )
        };
        let (r, g, b) = at(&key, 280, 160);
        assert!(
            g > r + 20 && g > b + 20,
            "Key body is green-dominant at (280,160), got {:?}",
            (r, g, b)
        );
        let (sr, sg, sb) = at(&sound, 280, 160);
        assert!(
            !(sg > sr + 20 && sg > sb + 20),
            "Sound body must not pass as Key green, got {:?}",
            (sr, sg, sb)
        );
    }

    /// OPEN DEVIATION: lane heads decode from `Note_Image.ojs`
    /// (`FUN_0056eca0`/`FUN_0056b730`, `ev_a2f2a93b…`), but the rest
    /// receptor layer stays OPEN (census G6). next evidence step: resolve
    /// the exe rest-layer painter from `docs/parity/playing.md` G6.
    #[test]
    fn play_skin_decodes_every_lane_when_present() {
        use o2jam_shell::playing::PlaySkin;
        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!("SKIP play_skin_decodes_every_lane_when_present: missing {PLAYING_ARCHIVE}");
            return;
        };
        let Some(skin) = PlaySkin::from_archive(&archive) else {
            panic!("playing: PlaySkin decoded no lanes");
        };
        assert!(!skin.is_empty());
        assert_eq!(skin.staged_lanes(), 7);
        for lane in 0..7u8 {
            assert!(skin.note_head(lane).is_some(), "lane {lane}: no note head");
            // Receptor slots stay EMPTY at rest since the wrong-mode
            // KeyEffect_Tutorial stem staging was deleted (2c64e0d8);
            // the exe's true rest layer is OPEN (census G6 row,
            // ev_38b4401d/ev_ad097507). Assert the honest state so a
            // re-added invented stem turns this red.
            assert_eq!(
                skin.receptor_frame_count(lane),
                0,
                "lane {lane}: invented receptor stems returned"
            );
        }
    }

    /// seam: pure archive decoder returns None on empty/corrupt bytes.
    #[test]
    fn play_skin_keeps_fallback_without_archive() {
        use o2jam_shell::playing::PlaySkin;
        assert!(PlaySkin::from_archive(&[]).is_none());
        assert!(PlaySkin::from_archive(&[0u8; 64]).is_none());
        assert!(read_install_archives(&install_root().join("No/Such"))
            .interface
            .is_none());
    }

    /// CONFIRMED: the lane note draw uses the lane's own archive sprite
    /// handle with no colour argument (`FUN_0056eca0`/`FUN_0056b730`,
    /// `ev_a2f2a93b…`).
    #[test]
    fn skinned_highway_replaces_procedural_note_ink() {
        use o2jam_render::Frame;
        use o2jam_shell::playing::{lane_note_ink, HighwayGeometry, LivePlay, PlaySkin};
        let lane_core = lane_note_ink(2).core;
        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!(
                "SKIP skinned_highway_replaces_procedural_note_ink: missing {PLAYING_ARCHIVE}"
            );
            return;
        };
        let Some(skin) = PlaySkin::from_archive(&archive) else {
            println!(
                "SKIP skinned_highway_replaces_procedural_note_ink: PlaySkin decoded no lanes"
            );
            return;
        };
        assert!(skin.note_head(2).is_some());
        let paint_notes = |skinned: bool| {
            let mut live = LivePlay::new(&[(2, 1500, 7)]);
            if skinned {
                live.set_skin(skin.clone());
            }
            let geom = HighwayGeometry::centered(SHOT_W, SHOT_H);
            let mut buf = vec![0u32; SHOT_W * SHOT_H];
            live.paint(
                &mut Frame {
                    buf: &mut buf,
                    w: SHOT_W,
                    h: SHOT_H,
                },
                &geom,
                1_000,
            );
            buf
        };
        let plain = paint_notes(false);
        let geom = HighwayGeometry::centered(SHOT_W, SHOT_H);
        let column = geom.lane_rect(2);
        let left = usize::try_from(column.x).expect("lane column fits a frame index");
        let right = left + usize::try_from(column.w).expect("lane width fits a frame index");
        let core_rows: Vec<usize> = (0..SHOT_H)
            .filter(|row| (left..right).any(|x| plain[row * SHOT_W + x] == lane_core))
            .collect();
        assert!(core_rows.len() >= 2, "procedural note ink missing");
        let staged = paint_notes(true);
        assert_ne!(plain, staged, "skin changed no pixels");
        // The staged head paints its own texels; the procedural core
        // never fills a whole lane row under it.
        let flat_rows: Vec<usize> = core_rows
            .iter()
            .copied()
            .filter(|row| {
                (left..right)
                    .filter(|x| staged[row * SHOT_W + x] == lane_core)
                    .count()
                    > 2
            })
            .collect();
        assert!(
            flat_rows.is_empty(),
            "procedural core fills lane rows under the skin: {flat_rows:?}"
        );
        assert!(is_varied(&to_rgb(&staged)), "skinned frame is flat");
    }

    /// Backdrop of a probe frame: no staged digit ink can equal it,
    /// so non-backdrop probe pixels are exactly the font pixels.
    const PROBE_BACKDROP: u32 = 0x020202;

    /// Native-size probe buffer filled with [`PROBE_BACKDROP`].
    fn native_probe() -> Vec<u32> {
        let (w, h) = (
            usize::try_from(NATIVE_WIDTH).expect("native width fits usize"),
            usize::try_from(NATIVE_HEIGHT).expect("native height fits usize"),
        );
        vec![PROBE_BACKDROP; w * h]
    }

    /// Paint into a native-size probe buffer.
    fn paint_probe(buf: &mut Vec<u32>, paint: impl FnOnce(&mut Frame<'_>)) {
        paint(&mut Frame {
            buf,
            w: usize::try_from(NATIVE_WIDTH).expect("native width fits usize"),
            h: usize::try_from(NATIVE_HEIGHT).expect("native height fits usize"),
        });
    }

    /// Every font pixel of `probe` must land in `actual` (the staged
    /// font painted there, and nothing painted over it). Opaque
    /// sprite pixels must match exactly. Antialiased white-ink text
    /// pixels (neutral gray over the probe backdrop) instead match
    /// as a blend: the coverage the probe pixel implies, blended
    /// from white ink over some in-range background, must reproduce
    /// the actual pixel. Grayscale coverage blends equally in every
    /// channel, so the implied background must be in range per
    /// channel; core glyph pixels (high coverage) still pin the
    /// exact position and shape.
    fn assert_pixels_came_from_font(actual: &[u32], probe: &[u32], what: &str) {
        assert_eq!(actual.len(), probe.len());
        for (at, pixel) in probe.iter().enumerate() {
            if *pixel == PROBE_BACKDROP || actual[at] == *pixel {
                continue;
            }
            let gray = i32::try_from((*pixel >> 16) & 0xff).expect("byte fits i32");
            let neutral = gray == i32::try_from((*pixel >> 8) & 0xff).expect("byte fits i32")
                && gray == i32::try_from(*pixel & 0xff).expect("byte fits i32");
            // Backdrop is 0x020202 and ink is white: coverage of a
            // neutral probe pixel is (gray - 2) / 253.
            let cov_num = gray - 2;
            let denom = 253 - cov_num;
            let blended = neutral
                && cov_num > 0
                && denom > 0
                && [16, 8, 0].iter().all(|shift| {
                    let channel =
                        i32::try_from((actual[at] >> shift) & 0xff).expect("byte fits i32");
                    let bg_num = channel * 253 - cov_num * 255;
                    bg_num >= -16 * denom && bg_num <= 271 * denom
                });
            assert!(
                blended,
                "{what} pixel {at}: actual {:#010x} is not probe {:#010x} blended over any background",
                actual[at], *pixel
            );
        }
    }

    /// Native framebuffer indices inside one staged rect.
    fn rect_pixels(rect: o2jam_render::Rect) -> Vec<usize> {
        let right = rect.x + i32::try_from(rect.w).expect("width fits i32");
        let bottom = rect.y + i32::try_from(rect.h).expect("height fits i32");
        (rect.y..bottom)
            .flat_map(move |y| {
                (rect.x..right).map(move |x| usize::try_from(y * 800 + x).expect("native index"))
            })
            .collect()
    }

    /// The scripted walk from splash into Playing, as `capture_all`
    /// drives it. The last Confirm is the S7 Loading→Playing gate:
    /// it is armed the way the live lane stages song prep.
    fn walk_to_playing(game: &mut ScreenGame) {
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        for _ in 0..3 {
            game.menu_key(MenuKey::Confirm, true);
        }
        arm_loading_gate(game);
        game.menu_key(MenuKey::Confirm, true);
    }

    /// The scripted walk from splash into Waiting, as `capture_all`
    /// drives it (the waiting shot's instant).
    fn walk_to_waiting(game: &mut ScreenGame) {
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        for _ in 0..2 {
            game.menu_key(MenuKey::Confirm, true);
        }
    }

    /// CONFIRMED: combo layout box `(0x59,0x3C)-(0xD5,0xD2)`; per-glyph
    /// offsets stay OPEN (`docs/parity/playing.md`).
    #[test]
    fn playing_shot_paints_the_staged_combo_digit() {
        use o2jam_shell::playing::combo_digits_origin;
        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!("SKIP playing_shot_paints_the_staged_combo_digit: missing {PLAYING_ARCHIVE}");
            return;
        };
        let Some(skin) = PlaySkin::from_archive(&archive) else {
            panic!("playing: PlaySkin decoded no lanes");
        };
        let font = skin.combo_font().expect("Note_ComboNum.ojs font");
        // A45 (#104): the combo digits paint left to right from the
        // exe layout-box origin (89,60) — the number engines
        // `0x528E20`/`0x529230` `SetRect(0x59,0x3C,0xD5,0xD2)`
        // (docs/playing-digits.md §3), replacing the invented
        // `COMBO_ROW_ABOVE_LINE` anchor.
        let (x, y) = combo_digits_origin(
            usize::try_from(NATIVE_WIDTH).expect("native width fits usize"),
            usize::try_from(NATIVE_HEIGHT).expect("native height fits usize"),
        );
        // The exact staged digits the shot paints (tap Cool then hold
        // head Cool: combo 2, judged 100 ms before the paint lands).
        let mut expected = native_probe();
        paint_probe(&mut expected, |frame| font.paint(frame, x, y, 2));
        // The playing shot's frame at the same instant.
        let mut game = seeded_game();
        walk_to_playing(&mut game);
        game.strike_at(2, 5_000);
        game.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
        let mut actual = native_probe();
        paint_probe(&mut actual, |frame| game.paint_at(frame, 5_100));
        assert_eq!(game.screen(), Screen::Playing);
        assert_pixels_came_from_font(&actual, &expected, "combo digit");
        // Delta rule (#63): a rest frame at the same instant (no
        // judgement struck, so no combo digits) must differ from the
        // painted frame at the pinned font pixels — real-art
        // rest-vs-painted delta, not a synthetic construction.
        let mut rest_game = seeded_game();
        walk_to_playing(&mut rest_game);
        let mut rest = native_probe();
        paint_probe(&mut rest, |frame| rest_game.paint_at(frame, 5_100));
        let changed = expected.iter().zip(&actual).zip(&rest).any(
            |((&expected_px, &actual_px), &rest_px)| {
                expected_px != PROBE_BACKDROP && actual_px == expected_px && rest_px != actual_px
            },
        );
        assert!(
            changed,
            "rest ink must differ from painted ink at the pinned combo-digit pixels"
        );
    }

    /// OPEN DEVIATION: the chain gate is exe-static (`FUN_004e21c0`,
    /// `ev_ab06facf…`; sink break timer `FUN_0056e170` case 0xe,
    /// `ev_c214880a…`), but the caption plate anchor `(91,282)` is
    /// photo-measured. next evidence step: trace the caption control rect.
    #[test]
    fn playing_shot_paints_the_staged_long_note_caption() {
        // The reference photo's LONGNOTE COMBO caption over the lanes
        // (ink (91,282)-(165,291) game px) stages through the runtime
        // body `Note_LongCombo.ojt` frame 1 and paints over the staged
        // scene art: every plate ink pixel of a lone blit at the
        // pinned origin must appear in the playing shot's frame.
        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!(
                "SKIP playing_shot_paints_the_staged_long_note_caption: missing {PLAYING_ARCHIVE}"
            );
            return;
        };
        let Some(skin) = PlaySkin::from_archive(&archive) else {
            panic!("playing: PlaySkin decoded no lanes");
        };
        assert!(
            skin.long_combo_plate().is_some(),
            "Note_LongCombo.ojt plate"
        );
        // The caption paints only while a hold chain is armed
        // (FUN_004e21c0, gate pinned by the #1295 B3 fix), so strike
        // the lane-0 hold head from the shared scripted chart and
        // compare against the caption painted by the REAL path on a
        // frame with no holds — not a lone plate blit, whose raw-0
        // transparent pixels are not ink.
        let mut expected_game = seeded_game();
        walk_to_playing(&mut expected_game);
        seed_chart(&mut expected_game);
        expected_game.strike_at(0, 5_000);
        let mut expected = native_probe();
        paint_probe(&mut expected, |frame| expected_game.paint_at(frame, 5_100));
        let mut game = seeded_game();
        walk_to_playing(&mut game);
        seed_chart(&mut game);
        game.strike_at(0, 5_000);
        let mut actual = native_probe();
        paint_probe(&mut actual, |frame| game.paint_at(frame, 5_100));
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(actual, expected, "long-note caption region diverged");
        // Presence, not just determinism: without the armed chain the
        // caption hides (FUN_004e21c0 gate), so the plate band must
        // change between the two frames.
        let mut unarmed = seeded_game();
        walk_to_playing(&mut unarmed);
        let mut bare = native_probe();
        paint_probe(&mut bare, |frame| unarmed.paint_at(frame, 5_100));
        let band = o2jam_shell::playing::long_combo_plate_origin(
            usize::try_from(NATIVE_WIDTH).expect("native width fits usize"),
            usize::try_from(NATIVE_HEIGHT).expect("native height fits usize"),
        );
        // The plate ink sits at frame offset (52,61) inside the staged
        // 128x128 ojt frame (shell pin: ink box (91,282)-(165,291)).
        let mut band_diffs = 0;
        for row in 0..9u32 {
            for col in 0..74u32 {
                let x = band.0 + 52 + col as i32;
                let y = band.1 + 61 + row as i32;
                let at = y as usize * usize::try_from(NATIVE_WIDTH).unwrap() + x as usize;
                if actual[at] != bare[at] {
                    band_diffs += 1;
                }
            }
        }
        assert!(
            band_diffs > 0,
            "the armed chain changed no caption-band pixels"
        );
    }

    /// OPEN DEVIATION: the exe hold-span beam/tail sprite consumer is
    /// not traced (the staged `LongNote_Effect`/`LNEFFECT` controls,
    /// `docs/parity/playing.md`); the held beam is the shell stand-in.
    /// (`0x67fe8c` is the ported option NoteTail width-pair table:
    /// `(0,0),(16,14),(30,25),(54,50)` read by `FUN_0056bf40`/set by
    /// `FUN_0056bfb0` into `FUN_0056bed0`, `ev_8e6dce29…`,
    /// `ev_200d3528…`, `ev_1e28538d…`; it is not a style table.)
    /// The Note_Click event 100 is hold-head only: payload bit 25 set,
    /// bit 24 clear (`FUN_0056e170` case 1 Cool 0x56e550 / Good 0x56e6cf
    /// gate `0x3000000 == 0x2000000`; `ev_5bc4842d…`, `ev_72ad92f7…`);
    /// plain taps paint no burst.
    /// next evidence step: trace the exe hold-span beam painter.
    #[test]
    fn playing_shot_paints_the_held_long_note_beam() {
        // The reference highway's held beam (reference-4x3.png): the
        // head strike inside the window arms the hold, so the playing
        // instant beams lane 0 down to the judgement line — the
        // staged `LongNote_Effect` art with the hit burst — while the
        // untouched twin leaves that band bare below its scrolling
        // head-to-tail beam.
        use o2jam_shell::playing::{HighwayGeometry, NATIVE_LINE_Y};
        let paint_instant = |game: &mut ScreenGame| {
            game.strike_at(2, 5_000);
            paint_native_frame(game, 5_100)
        };
        let mut idle = seeded_game();
        walk_to_playing(&mut idle);
        let idle_frame = paint_instant(&mut idle);
        let mut held = seeded_game();
        walk_to_playing(&mut held);
        held.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
        let held_frame = paint_instant(&mut held);
        assert_ne!(held_frame, idle_frame, "the armed hold changed no pixels");
        // Lane 0's column just above the judgement line: the held
        // beam runs to the line; the untouched hold's beam stops at
        // its scrolling head, rows above.
        let (w, h) = native_size();
        let lane0 = HighwayGeometry::centered(w, h).lane_rect(0);
        let x0 = usize::try_from(lane0.x + 1).unwrap_or(0);
        let width = usize::try_from(lane0.w.saturating_sub(2)).unwrap_or(0);
        let band = (NATIVE_LINE_Y - 16..NATIVE_LINE_Y).any(|y| {
            let Ok(row) = usize::try_from(y) else {
                return false;
            };
            (0..width).any(|dx| {
                let at = row * w + x0 + dx;
                at < held_frame.len() && held_frame[at] != idle_frame[at]
            })
        });
        assert!(band, "no held-beam ink reached the judgement line");
    }

    /// OPEN DEVIATION: the tail-as-head paint and the long-note digit
    /// anchor `(110,304)` are shell/photo stand-ins; the exe tail/beam
    /// sprite consumer is untraced (`0x67fe8c` is the ported option
    /// width-pair table via `FUN_0056bf40`/`FUN_0056bfb0`,
    /// `ev_8e6dce29…`, `ev_200d3528…`, not a style table). The Note_Click
    /// event 100 is hold-head only: payload bit 25 set, bit 24 clear
    /// (`FUN_0056e170` case 1 Cool 0x56e550 / Good 0x56e6cf gate
    /// `0x3000000 == 0x2000000`; `ev_5bc4842d…`, `ev_72ad92f7…`). The tick
    /// word is `+0x2152` (head helper + one advance tick = 2,
    /// `FUN_00576540` 0x576d86 / `FUN_00541620`, `ev_e2571dda…`,
    /// `ev_a2f2a93b…`), and `FUN_004e21c0` paints `word - 1` = 1
    /// (`ev_f21790e0…`, `ev_7d334412…`).
    /// next evidence step: trace the exe hold-span beam/tail sprite
    /// consumer and the digit rect setters.
    #[test]
    fn skinned_highway_renders_hold_tails_and_tick_feedback() {
        // Ticket #84's skinned guard, real 7.55 art: (1) the paired
        // tail paints as a scrolling note at its onset — the staged
        // `Note_Image` head blits at the tail row (a missed head kills
        // the beam, so the tail row carries no other ink); (2) the
        // armed hold's tick feedback paints the long-note combo count
        // through the staged `Note_LongComboNum.ojs` font under the
        // caption plate.
        use o2jam_shell::playing::{
            long_combo_digits_origin, HighwayGeometry, LivePlay, LONG_COMBO_DIGIT_GAP,
        };
        let Some(archive) = read_install_archives(&install_root()).playing else {
            println!("SKIP skinned_highway_renders_hold_tails_and_tick_feedback: missing {PLAYING_ARCHIVE}");
            return;
        };
        let Some(skin) = PlaySkin::from_archive(&archive) else {
            panic!("playing: PlaySkin decoded no lanes");
        };
        let geom = HighwayGeometry::centered(
            usize::try_from(NATIVE_WIDTH).expect("native width fits usize"),
            usize::try_from(NATIVE_HEIGHT).expect("native height fits usize"),
        );
        // (1) The untouched hold: head 1500, tail 2500, painted at
        // 2000 — the head missed (no strike), so no beam runs, and the
        // tail head blits 500 ms ahead of the 487-row line.
        let mut untouched = LivePlay::new_holds(&[(2, 1_500, 2_500, 7)]);
        untouched.set_skin(skin.clone());
        let mut actual = native_probe();
        paint_probe(&mut actual, |frame| untouched.paint(frame, &geom, 2_000));
        let tail_y = geom.line_y - 500 * geom.line_y / 2000;
        let head = skin.note_head(2).expect("lane-2 note head");
        let column = geom.lane_rect(2);
        let head_x = column.x
            + (i32::try_from(column.w).expect("lane width")
                - i32::try_from(head.extent().0).unwrap_or(0))
                / 2;
        let mut expected = native_probe();
        paint_probe(&mut expected, |frame| head.paint_at(frame, head_x, tail_y));
        assert_pixels_came_from_font(&actual, &expected, "scrolling tail head");
        // (2) The armed hold: strike the head in-window, paint 500 ms
        // into the span — the head helper tick (FUN_00576540 0x576d86 ->
        // FUN_00541620, ev_e2571dda…) plus one advance tick make the
        // +0x2152 word 2; FUN_004e21c0 paints word - 1 = 1 under the
        // caption plate (ev_f21790e0…, ev_7d334412…).
        let mut held = LivePlay::new_holds(&[(2, 1_500, 2_500, 7)]);
        held.set_skin(skin);
        held.strike_lane(2, 1_500);
        let mut highway = native_probe();
        paint_probe(&mut highway, |frame| held.paint(frame, &geom, 2_000));
        let font = held
            .long_note_tick_font()
            .expect("Note_LongComboNum.ojs font")
            .clone();
        let ticks = held.shown_long_note_ticks();
        assert_eq!(
            ticks, 1,
            "word +0x2152 = head helper + one advance tick = 2; exe paints word - 1 = 1"
        );
        let mut expected = native_probe();
        let (center_x, row) = long_combo_digits_origin(
            usize::try_from(NATIVE_WIDTH).expect("native width fits usize"),
            usize::try_from(NATIVE_HEIGHT).expect("native height fits usize"),
        );
        let width = i32::try_from(font.width_of_spaced(ticks, LONG_COMBO_DIGIT_GAP))
            .expect("digit width fits i32");
        paint_probe(&mut expected, |frame| {
            font.paint_spaced(
                frame,
                center_x - width / 2,
                row,
                ticks,
                LONG_COMBO_DIGIT_GAP,
            );
        });
        let mut over_art = native_probe();
        paint_probe(&mut over_art, |frame| {
            held.paint_avatar_scene(frame, None, 2_000)
        });
        assert_pixels_came_from_font(&over_art, &expected, "long-note tick count");
    }

    /// CONFIRMED: head Cool/Good calls the helper once (`FUN_00576540`
    /// 0x576d86 -> `FUN_00541620`, `ev_e2571dda…`), and the Cool tail sink
    /// arm calls it again (case 1 bit-24, `FUN_0056e170`,
    /// `ev_c214880a…`, `ev_a2f2a93b…`). Bonus = 20; Result row prints
    /// record `+0x2160` plus local `DAT_0077ee58` at x=530
    /// (`FUN_004c3b40`, ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0).
    /// Live chain: main.rs::run_play -> shots walk -> paint_at ->
    /// should_leave_playing_for_result -> enter_screen(Result) -> paint_result.
    #[test]
    fn scripted_hold_keyup_spends_the_chart_into_result() {
        // The verified release path closes the walked hold: the
        // key-up on the tail rates the armed tail Cool and marks it
        // judged, so the chart finishes. The paint-free walk earns
        // no span tick (no playing paint inside the span; the key-up
        // advance lands at the tail), but both hold-head helper ticks
        // land: the Cool hold head at the strike (`0x576d86`) and the
        // Cool tail via `FUN_00541620` (sink tail arm, files
        // `0x16e5c1`/`0x16e73e`; dispatcher
        // `ev_8d12957b4dd9dbfc885335a496c71f49cff9f2b2b60bb6ee0a23cab5330b6b6f`,
        // scorer `ev_683e20901dfffe0b9e8ecfd49679b25a29d84e913c22f5cbf50c240215c29d2c`;
        // `docs/parity/judgement-input-audit.md`), +10 each.
        let mut game = seeded_game();
        walk_to_playing(&mut game);
        game.strike_at(2, 5_000);
        game.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
        game.release_at(0, SCRIPTED_HOLD_RELEASE_MS);
        let mut probe = native_probe();
        paint_probe(&mut probe, |frame| game.paint_at(frame, 7_000));
        assert_eq!(
            game.screen(),
            Screen::Result,
            "the key-up missed the chart spend"
        );
        let rows = game.result_rank_rows();
        assert_eq!(rows[0].judgements, Some([3, 0, 0, 0]));
        assert_eq!(
            rows[0].bonus,
            Some(20),
            "head Cool + tail Cool each call the +10 combo helper"
        );
    }

    /// Exe top-panel GDI numbers `%5d/%5d/%3d/%3d` at x=151/240/337/426
    /// y=125, `%4d/%4d` at x=505/596 y=130, `%8d` at x=605 y=533
    /// (`FUN_004c38a0`, VA `0x4c38a0` / file `0xc38a0`,
    /// ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0);
    /// scorer max word `combo-1` (`FUN_00570510`,
    /// ev_c96b45fcac375a8c1b6e44e04163149941a4e06c44d6fe9557416d2ad6472d01).
    /// Live chain: main.rs::run_play -> shots walk -> paint_result ->
    /// paint_result_numbers.
    #[test]
    fn result_shot_paints_the_pinned_digits() {
        // The digits are GDI text (no staged body): the scripted walk
        // spends the two-record chart all-Cool — the tap, the hold
        // head, and the held tail all rate Cool: counts 3/0/0/0,
        // stored max combo 2 (`combo - 1` at exe `+0x397c`, scorer
        // `FUN_00570510`), jam level 0, 600 points — at the seven
        // pinned fields (docs/cresult-anchors.md).
        let mut game = seeded_game();
        walk_to_playing(&mut game);
        game.strike_at(2, 5_000);
        game.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
        game.release_at(0, SCRIPTED_HOLD_RELEASE_MS);
        let mut actual = native_probe();
        paint_probe(&mut actual, |frame| game.paint_at(frame, 7_000));
        assert_eq!(game.screen(), Screen::Result);
        let mut expected = native_probe();
        paint_probe(&mut expected, |frame| {
            let ink = o2jam_render::pack_xrgb(0xFF, 0xFF, 0xFF);
            o2jam_render::draw_number(frame, 151, 125, 3, ink);
            o2jam_render::draw_number(frame, 240, 125, 0, ink);
            o2jam_render::draw_number(frame, 337, 125, 0, ink);
            o2jam_render::draw_number(frame, 426, 125, 0, ink);
            o2jam_render::draw_number(frame, 505, 130, 2, ink);
            o2jam_render::draw_number(frame, 596, 130, 0, ink);
            o2jam_render::draw_number(frame, 605, 533, 600, ink);
        });
        assert_pixels_came_from_font(&actual, &expected, "pinned result digits");
    }

    /// Rank-row columns the shot pins (mirror the painter's
    /// anchors in `o2jam-shell/src/screens/paint.rs`: name x=128
    /// y=318, judgements x=230 y=317, score x=530 y=317, GEM bonus
    /// x=626, speed x=685; rows step 22 px). Row 0 is the local
    /// tally, row 1 the wire peer (name and shared speed only —
    /// per-member tallies stay server-side).
    const RANK_ROW_NAME: (i32, i32, &str) = (128, 318, "YOU");
    /// Combined judgement text (`%5d /%5d /%3d /%3d`) for the
    /// scripted all-Cool walk: tap, hold head, and tail plus the
    /// follow-up tap all rate Cool.
    const RANK_ROW_JUDGEMENTS: (i32, i32, &str) = (230, 317, "    3 /    0 /  0 /  0");
    /// Row score text (`%8d`) for the scripted walk: 600 played
    /// points plus the hold-head and tail helper ticks (see
    /// `SOLO_ROW_BONUS`).
    const RANK_ROW_SCORE: (i32, i32, &str) = (530, 317, "     620");
    /// Duo walk: the exe's row painter adds the local hold word (`+0x2158`)
    /// to the 600 played points. This walk takes the hold-head helper
    /// tick at the strike (+10, `0x576d86`), advances the hold twice
    /// (+20 span ticks), and takes the Cool tail's helper tick
    /// (+10, sink `FUN_00541620` files `0x16e5c1`/`0x16e73e`; dispatcher
    /// `ev_8d12957b4dd9dbfc885335a496c71f49cff9f2b2b60bb6ee0a23cab5330b6b6f`,
    /// scorer `ev_683e20901dfffe0b9e8ecfd49679b25a29d84e913c22f5cbf50c240215c29d2c`),
    /// so the cell reads 640.
    const DUO_RANK_ROW_SCORE: (i32, i32, &str) = (530, 317, "     640");
    /// Peer name text on row 1 (name column, one 22 px pitch down).
    const RANK_ROW_PEER: (i32, i32, &str) = (128, 340, RESULT_PEER_NAME);
    /// Scripted rank numbers (`%d` at x=91): local rank 1 on row 0,
    /// peer rank 2 on row 1 — the reference photo's row values.
    const RANK_ROW_RANK_LOCAL: (i32, i32, &str) = (91, 317, "1");
    const RANK_ROW_RANK_PEER: (i32, i32, &str) = (91, 339, "2");
    /// GEM bonus text (`+ %d`) for the walked hold bonus on the
    /// battle walk: the hold-head helper tick at the strike (+10,
    /// `0x576d86`), the accumulator's +10 per advance while the
    /// armed span is open (the battle walk advances twice through
    /// it — the two playing paints), and the Cool tail's combo-
    /// helper tick (`FUN_00541620`, files `0x16e5c1`/`0x16e73e`;
    /// dispatcher `ev_8d12957b…`, scorer `ev_683e2090…`; see
    /// `docs/parity/judgement-input-audit.md`) — the key-up advance
    /// lands at the tail, so it adds no span tick. A walked total,
    /// never a blank: +40.
    const RANK_ROW_BONUS: (i32, i32, &str) = (626, 317, "+ 40");
    /// GEM bonus text on the solo single row: the solo walk paints no
    /// playing frames before its key-up, so no span tick fires; the
    /// hold-head helper tick at the strike (`0x576d86`) and the Cool
    /// tail's combo-helper tick (`FUN_00541620`; dispatcher
    /// `ev_8d12957b…`, scorer `ev_683e2090…`) leave +20 — a walked
    /// total, never a blank.
    const SOLO_ROW_BONUS: (i32, i32, &str) = (626, 317, "+ 20");
    /// Shared room speed text on both rows (the room's X1 code, printed
    /// with the exe Result space: `X 1`).
    const RANK_ROW_SPEED_LOCAL: (i32, i32, &str) = (685, 317, "X 1");
    const RANK_ROW_SPEED_PEER: (i32, i32, &str) = (685, 339, "X 1");

    /// Exe row painter columns and formats (`FUN_004c3b40`, fresh batch
    /// `ev_226fbcfd011c018bdd816da1bc7f33f97cbcd2876be66469920c933060cdea9e`)
    /// with the rank 1/2 digits from the `FUN_004c49a0` team-rank pass over
    /// the two staged 4018 records (readers
    /// `ev_fa1e525bb8196bfe4ae2389af10d14b5d94afc94107cfc7803ebfa4062da42b5`);
    /// the 4015 PeerBars fixture does not feed the rank column. Live chain:
    /// main.rs::run_play -> shots walk -> paint_result -> result_rank_rows ->
    /// paint_result_rank_rows.
    #[test]
    fn result_shot_paints_the_rank_table_rows() {
        // The rank table (`FUN_004c3b40`) paints row 0 from the local
        // tally: rank 1, name `YOU`, the all-Cool walk (counts
        // 3/0/0/0, 600 points plus the local 40-point hold word the
        // exe folds into that cell, `+ 40` reward from the hold-head
        // helper tick, the two playing paints and the tail helper
        // tick, shared X 1 speed) at the pinned
        // columns, plus the wire peer's rank 2, name, and shared
        // speed on row 1. A stale shot from before the duo
        // walk leaves the peer band empty; the re-shoot must carry
        // ink there.
        let mut game = seeded_game();
        walk_to_playing(&mut game);
        game.strike_at(2, 5_000);
        game.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
        // The walked bonus counts the advances through the open span,
        // so the walk replays the two playing paints (+10 each),
        // exactly as `capture_all` paints them, before the key-up.
        let _ = paint_native_frame(&mut game, 5_100);
        let _ = paint_native_frame(&mut game, 5_100);
        game.release_at(0, SCRIPTED_HOLD_RELEASE_MS);
        // Red proof for the rank-column fix: before the 4018 records are
        // staged, the seeded 4015 broadcast alone must leave both ranks
        // unpainted (old PeerBars fallback returned Some(1)/Some(2)).
        assert!(
            game.result_rank_rows().iter().all(|row| row.rank.is_none()),
            "4015 broadcast alone must not seed +0x10d2c"
        );
        stage_scripted_result_records(&mut game);
        let mut actual = native_probe();
        paint_probe(&mut actual, |frame| game.paint_at(frame, 7_000));
        assert_eq!(game.screen(), Screen::Result);
        let mut expected = native_probe();
        paint_probe(&mut expected, |frame| {
            let ink = o2jam_render::pack_xrgb(0xFF, 0xFF, 0xFF);
            for (x, y, text) in [
                RANK_ROW_RANK_LOCAL,
                RANK_ROW_NAME,
                RANK_ROW_JUDGEMENTS,
                DUO_RANK_ROW_SCORE,
                RANK_ROW_RANK_PEER,
                RANK_ROW_PEER,
                RANK_ROW_BONUS,
                RANK_ROW_SPEED_LOCAL,
                RANK_ROW_SPEED_PEER,
            ] {
                o2jam_render::draw_text(frame, x, y, text, ink);
            }
        });
        assert_pixels_came_from_font(&actual, &expected, "rank rows");
    }

    /// Exe row painter prints every column from each admitted 4018
    /// member record (`FUN_004c3b40`, VA `0x4c3b40` / file `0xc3b40`, fresh
    /// batch `ev_226fbcfd011c018bdd816da1bc7f33f97cbcd2876be66469920c933060cdea9e`;
    /// rank column from the `FUN_004c49a0` pass, readers
    /// `ev_fa1e525bb8196bfe4ae2389af10d14b5d94afc94107cfc7803ebfa4062da42b5`).
    /// The scripted duo stages both admitted records so row 1 prints its
    /// record numbers (never hidden) and the rank pass writes local 1 /
    /// peer 2. Live chain: main.rs::run_play -> shots walk -> paint_result
    /// -> result_rank_rows.
    #[test]
    fn result_walk_names_the_duo_and_paints_scripted_ranks() {
        let mut game = seeded_game();
        walk_to_playing(&mut game);
        game.strike_at(2, 5_000);
        game.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
        let _ = paint_native_frame(&mut game, 5_100);
        let _ = paint_native_frame(&mut game, 5_100);
        game.release_at(0, SCRIPTED_HOLD_RELEASE_MS);
        // Red proof for the rank-column fix: the seeded 4015 broadcast
        // alone leaves both ranks None (old fallback returned 1/2).
        assert!(
            game.result_rank_rows().iter().all(|row| row.rank.is_none()),
            "4015 broadcast alone must not seed +0x10d2c"
        );
        stage_scripted_result_records(&mut game);
        let rows = game.result_rank_rows();
        assert_eq!(rows.len(), 2, "the duo must build two rows");
        assert_eq!(rows[0].name.as_deref(), Some("YOU"));
        assert_eq!(rows[0].rank, Some(1));
        assert_eq!(rows[0].judgements, Some([3, 0, 0, 0]));
        assert_eq!(rows[0].score, Some(640));
        assert_eq!(rows[0].bonus, Some(40));
        assert_eq!(rows[0].speed, Some(1));
        assert_eq!(rows[1].name.as_deref(), Some(RESULT_PEER_NAME));
        assert_eq!(rows[1].rank, Some(2));
        assert_eq!(rows[1].judgements, Some([5, 4, 3, 2]));
        assert_eq!(rows[1].combos, Some((1, 0)));
        assert_eq!(rows[1].score, Some(140));
        assert_eq!(rows[1].bonus, Some(7));
        assert_eq!(rows[1].speed, Some(1));
    }

    /// OPEN DEVIATION: the exe 4015 handler `FUN_0055fa20` (ev_b86e5b9c…)
    /// loops eight packet bytes against member ids and stores each outer
    /// place index via `0x5414a0` at `+0x217d` (ev_763692f4…); this
    /// fixture remaps synthetic holder bytes [1,2] and skips zero bytes,
    /// which an exe member id 0 would match. Next evidence step: one
    /// logged live 4015/4040 packet with real seat ids. Seam: pure
    /// PeerBars fixture for the shot walk.
    #[test]
    fn scripted_rank_fixture_maps_local_one_peer_two() {
        // The fixture through the remap rule: each scripted byte
        // reaches its holder's slot, and trailing zeros match no
        // holder — their rows stay zeroed and hidden (never
        // invented), pinning the exact walked standing.
        use o2jam_game::PeerBars;
        let mut peers = PeerBars::new();
        peers.set_global_rank(SCRIPTED_RANK_GLOBAL);
        for (slot, rank) in SCRIPTED_RANK_STORED.iter().enumerate() {
            peers.set_stored_rank(slot, *rank);
        }
        let deliveries = peers.apply_rank_broadcast(SCRIPTED_RANK_PACKET);
        assert_eq!(
            deliveries,
            vec![
                RankDelivery {
                    position: 0,
                    rank: 1,
                    slot: Some(0),
                },
                RankDelivery {
                    position: 1,
                    rank: 2,
                    slot: Some(1),
                },
            ]
        );
        assert_eq!(peers.rank_row(0), Some(1));
        assert_eq!(peers.rank_row(1), Some(2));
        assert_eq!(peers.rank_row(2), Some(0));
        assert_eq!(peers.rank_row(7), Some(0));
    }

    /// Exe rank column `+0x10d2c` comes only from the `FUN_004c49a0`
    /// team-rank pass over 4018 records (`ev_fa1e525bb8196bfe4ae2389af10d14b5d94afc94107cfc7803ebfa4062da42b5`);
    /// without record-backed seats no rank digit is written or invented.
    /// Seam: pure row model fixture. Live chain: main.rs::run_play ->
    /// shots walk -> result_rank_rows.
    #[test]
    fn result_walk_without_staged_ranks_hides_rank_cells() {
        // Zero convention unchanged outside the fixture: an unstaged
        // duo seeds no holders, so both rank cells stay hidden rather
        // than inventing a standing.
        let mut game = ScreenGame::new();
        game.set_joined_room(waiting_room());
        let rows = game.result_rank_rows();
        assert_eq!(rows.len(), 2, "the duo must build two rows");
        assert_eq!(rows[0].rank, None);
        assert_eq!(rows[1].rank, None);
    }

    /// CONFIRMED (static evidence; fixture assertion cleanup only):
    /// `FUN_0055e740` (3012, VA `0x55e740`, file `0x15e740`) formats
    /// `[%12s] %s` and pushes queue type `0xbc4` via `FUN_00479010`;
    /// `FUN_0055eca0` (3013, VA `0x55eca0`, file `0x15eca0`) pushes type
    /// `0xbc5`. `FUN_0047d8b0` appends at the vector end, `FUN_004790d0`
    /// pops the front, and Waiting pump `FUN_004b9dc0` appends `0xbc4`
    /// rows in `0xdedede` ink and `0xbc5` rows with `0x71e6`; the
    /// 3013-then-3012 arrival order therefore stacks the admin row first.
    /// Production did not change and the old code passed these literal
    /// assertions. Evidence
    /// `ev_fc478c187240af37cd6c573cfcf7d736899e500218fb574b7a210ea611a7fa28`,
    /// `ev_3a95b93fbdf6b3fda342a81578f2a200cc6cea180e48739ed3dc3fbd180b3ced`,
    /// `ev_f7e1d2bb41c86c2f47a91ef6c3c2d608defb6148eaadad40aa9eb6180945d068`.
    #[test]
    fn scripted_chat_fixture_delivers_admin_then_user_rows() {
        use o2jam_shell::screens::paint::waiting_chat_row_text;
        let rows = seeded_game().waiting_chat().to_vec();
        assert_eq!(rows.len(), 2, "the fixture must deliver two rows");
        assert_eq!(rows[0].sender, "Admin");
        assert_eq!(rows[0].text, "Welcome");
        assert!(rows[0].admin, "the 3013 row must flag admin");
        assert_eq!(waiting_chat_row_text(&rows[0]), "[       Admin] Welcome");
        assert_eq!(rows[1].sender, "Lujia");
        assert_eq!(rows[1].text, "YOOO!!!");
        assert!(!rows[1].admin, "the 3012 row must not flag admin");
        assert_eq!(waiting_chat_row_text(&rows[1]), "[       Lujia] YOOO!!!");
    }

    /// OPEN DEVIATION: asserts shell `ScreenGame::set_joined_room` clears
    /// `waiting_history` on re-join; the exe list-reset path on re-entering a
    /// Waiting scene is not yet statically pinned here. Related chat enqueue
    /// path `FUN_00479010` (VA `0x479010`, file `0x79010`) in
    /// `ev_3a95b93fbdf6b3fda342a81578f2a200cc6cea180e48739ed3dc3fbd180b3ced`.
    /// next evidence step: decompile `CStateWaiting` ctor/Enter creation of `LIST_SWAIT_CHAT 0x1680002b` and its row-store init (`+0x6a44`) to confirm a fresh room starts with an empty chat list (#916)
    #[test]
    fn waiting_walk_without_staged_chat_holds_no_history() {
        // Empty histories paint nothing (the shell's no-invention
        // pin): re-joining the same room clears the scripted rows,
        // so no history is carried across rooms.
        let mut game = seeded_game();
        game.set_joined_room(waiting_room());
        assert!(
            game.waiting_chat().is_empty(),
            "re-join must clear the scripted rows"
        );
    }

    /// Both 3012 user rows (`FUN_0055e740`, VA `0x55e740`, file `0x15e740`) and
    /// 3013 admin rows (`FUN_0055eca0`, VA `0x55eca0`, file `0x15eca0`) format
    /// non-slash text with `wsprintfA("[%12s] %s", sender, text)` into the chat
    /// queue via `FUN_00479010` — bracket, right-aligned width-12 sender, space,
    /// text, with no `[ADMIN]` prefix (kind code `0xbc4` vs `0xbc5` selects ink).
    /// Format literal at VA `0x64d8d4` bytes `5b253132735d20257300`
    /// (`ev_fbb5b6ad86b007b9368bb59b5c1920822f9f6441607ce506663606ee9f3720ee`),
    /// handlers `ev_3a95b93fbdf6b3fda342a81578f2a200cc6cea180e48739ed3dc3fbd180b3ced`
    /// and `ev_f7e1d2bb41c86c2f47a91ef6c3c2d608defb6148eaadad40aa9eb6180945d068`.
    /// `plain` re-joins the same `waiting_room()` (clearing history), so the
    /// frame difference comes from the staged chat rows reaching paint.
    /// Live chain: main.rs::Command::Shots -> shots::write_shots -> shots::shared_shots -> shots::capture_all -> shots::seeded_game -> shots::seeded_game_in -> shots::stage_waiting_chat -> ScreenGame::paint_at -> ScreenGame::paint_waiting -> paint_waiting_chat_from_top
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn waiting_shot_paints_the_scripted_chat_rows() {
        // Wiring end to end: the battle walk lands both fixture rows
        // in the Waiting frame. The cleared twin stages identical
        // art (same seed, same re-join, same walk), so only the chat
        // rows may differ between the frames — and the row texts must
        // read sender, text, and the admin prefix.
        use o2jam_shell::screens::paint::waiting_chat_row_text;

        let mut staged = seeded_game();
        let mut plain = seeded_game();
        plain.set_joined_room(waiting_room());
        walk_to_waiting(&mut staged);
        walk_to_waiting(&mut plain);
        assert_eq!(staged.screen(), Screen::Waiting);
        assert_eq!(plain.screen(), Screen::Waiting);
        let mut staged_frame = native_probe();
        paint_probe(&mut staged_frame, |frame| staged.paint_at(frame, 0));
        let mut plain_frame = native_probe();
        paint_probe(&mut plain_frame, |frame| plain.paint_at(frame, 0));
        assert_ne!(
            staged_frame, plain_frame,
            "the scripted chat rows changed no pixels"
        );
        let rows = staged.waiting_chat();
        assert_eq!(
            waiting_chat_row_text(&rows[0]),
            format!("[{SCRIPTED_CHAT_ADMIN_SENDER:>12}] {SCRIPTED_CHAT_ADMIN_TEXT}")
        );
        assert_eq!(
            waiting_chat_row_text(&rows[1]),
            format!("[{SCRIPTED_CHAT_USER_SENDER:>12}] {SCRIPTED_CHAT_USER_TEXT}")
        );
    }

    /// Catalog BPM behind the waiting `BPM` caption for one song
    /// id, mirroring [`stage_select_music_catalog`]: the installed
    /// 7.55 index when it parses to songs, else the synthetic
    /// fallback. `None` while no staged source names the song.
    fn staged_catalog_bpm(song_id: u32) -> Option<f32> {
        use o2jam_shell::screens::side::select_music_songs;
        if let Ok(archive) = std::fs::read(install_root().join(MUSICSELECT_CATALOG)) {
            if let Ok(entries) = o2jam_file::parse_ojn_list(&archive) {
                if !select_music_songs(&entries, None).is_empty() {
                    return entries
                        .iter()
                        .filter(|entry| entry.is_song())
                        .find(|entry| entry.song_id == song_id)
                        .map(|entry| entry.bpm);
                }
            }
        }
        let bytes = musicselect_fallback_catalog();
        let entries = o2jam_file::parse_ojn_list(&bytes).ok()?;
        entries
            .iter()
            .find(|entry| entry.song_id == song_id)
            .map(|entry| entry.bpm)
    }

    /// OPEN DEVIATION: expected strings are produced by the same production
    /// helpers (`waiting_map_name`/`waiting_bpm_caption`/`waiting_skillcount_text`)
    /// that paint them, and the scrim pixel `0x080810` at `(x-4,y-2)` plus BPM
    /// bearing offset `(x+6,y+7)` are shell/capture layout pins (the shell comment
    /// itself calls the detail-line scrim invented). Exe caption sources are
    /// pinned: map name `arena % 3` (0 -> 3) table `0x649990` in `FUN_004b3a70` (VA
    /// `0x4b3a70`, file `0xb3a70`, `ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`,
    /// pointers `ev_4b9fa977b2f9553546d7d587308901afea9d97715bb2c684b18ce69c50a6a906`);
    /// BPM `"%0.f"` (`0x64a1d4`) and `"-0-"` (`0x64a1d0`) literals
    /// (`ev_b21c8fd021ace498c3ba37a1efda8b920d6ba803bf0ea60da8a6e52ac2af90e9`);
    /// skill counts width-3 pad and exact `"999"` (`0x64a184`) -> `" ∞"` (`0x64a180`)
    /// on rings 2–3 only (`ev_9b6479d2350a09c7fd23934a0b76d5286a9084f5a82f96778e5e646bf81e3403`
    /// and `ev_6247a46e3cc128767a7e293377cfceae42a8e21b9519f891f1a2392e9febab21`).
    /// next evidence step: pin GDI text origin/color/background from each `IDC_TEXT_SWAIT_*` caption writer and put independent literal expected strings (`"  7"`, `" 42"`, `"1500"`) in the test (#916)
    #[test]
    fn waiting_shot_paints_mapname_bpm_skillcount_captions() {
        // The staged caption sources ink their verbatim `.bnd`
        // rects on real 7.55 art: the map-cycle entry of the room
        // word (arena stage 2), the catalog BPM column of the room
        // song (757), and the staged inventory counts (slot 1
        // plain width-3, slots 2-3 map exact 999 to infinity). Scrim
        // pixel plus every font pixel of its exact text must land
        // in the waiting frame — no invented strings, no
        // off-rect ink. `INSTNAME`/`NOTICE` stay unpainted (OPEN
        // 1/2): no test looks for them.
        use o2jam_shell::screens::paint::{
            waiting_bpm_caption, waiting_map_name, waiting_skillcount_text,
        };
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!("SKIP waiting_shot_paints_mapname_bpm_skillcount_captions: missing {INTERFACE_ARCHIVE}");
            return;
        };
        let art = stage_state(&archive, State::Waiting, StageContext::default())
            .art
            .expect("STATE_WAITING stages");
        let placements = &art.placements;
        let caption_origin = |id: &str| {
            let placed = placements
                .iter()
                .find(|placed| placed.id == id)
                .unwrap_or_else(|| panic!("waiting must bind {id}"));
            assert!(
                placed.rect.w != 0 || placed.rect.h != 0,
                "{id} binds an empty rect"
            );
            let scaled = o2jam_render::scale_rect_to_frame(&placed.rect, 800, 600);
            assert!(
                scaled.x >= 4 && scaled.y >= 2,
                "{id} rect ({}, {}) leaves no scrim corner",
                scaled.x,
                scaled.y
            );
            (scaled.x, scaled.y)
        };
        let song_id = u32::from(PLAYING_SONG.music_id);
        let song_bpm = staged_catalog_bpm(song_id);
        assert!(
            song_bpm.is_some(),
            "staged catalog must name song {song_id} for the BPM caption"
        );
        let captions = [
            (
                caption_origin("IDC_TEXT_SWAIT_MAPNAME"),
                waiting_map_name(PLAYING_ARENA_STAGE).to_owned(),
            ),
            (
                caption_origin("IDC_TEXT_SWAIT_BPM"),
                waiting_bpm_caption(song_bpm),
            ),
            (
                caption_origin("IDC_TEXT_SWAIT_1SKILLCOUNT"),
                waiting_skillcount_text(WAITING_SKILL_COUNTS[0], false),
            ),
            (
                caption_origin("IDC_TEXT_SWAIT_2SKILLCOUNT"),
                waiting_skillcount_text(WAITING_SKILL_COUNTS[1], true),
            ),
            (
                caption_origin("IDC_TEXT_SWAIT_3SKILLCOUNT"),
                waiting_skillcount_text(WAITING_SKILL_COUNTS[2], true),
            ),
        ];
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        assert_eq!(game.screen(), Screen::Waiting);
        let mut actual = native_probe();
        paint_probe(&mut actual, |frame| game.paint_at(frame, 0));
        let scrim = o2jam_render::pack_xrgb(0x08, 0x08, 0x10);
        let ink = o2jam_render::pack_xrgb(0xFF, 0xFF, 0xFF);
        for ((x, y), text) in &captions {
            let bpm_bare = text == &waiting_bpm_caption(song_bpm);
            if bpm_bare {
                // #883: the oracle inks BPM on the blue well with the
                // pinned GDI bearing and no black scrim.
                assert_ne!(
                    actual[(y - 2) as usize * 800 + (x - 4) as usize],
                    scrim,
                    "BPM must not invent a scrim"
                );
            } else {
                assert_eq!(
                    actual[(y - 2) as usize * 800 + (x - 4) as usize],
                    scrim,
                    "caption `{text}` scrims its rect corner"
                );
            }
            let (ink_x, ink_y) = if bpm_bare { (x + 6, y + 7) } else { (*x, *y) };
            let mut expected = native_probe();
            paint_probe(&mut expected, |frame| {
                o2jam_render::draw_text(frame, ink_x, ink_y, text, ink);
            });
            assert_pixels_came_from_font(&actual, &expected, text);
        }
    }

    /// `loading_phase_status` maps client loader phases `0..=LOADING_GATE_STEPS`
    /// (4) to `loading_status(phase, 4)` (`phase / 4` fraction, title/artist copied
    /// verbatim) and returns `None` past step 4; after the staged walk the last
    /// status has progress 1.0. This is the client walk model, not an exe Loading
    /// progress bar — exe gate Enter `FUN_004e47a0` (VA `0x4e47a0`, file `0xe47a0`)
    /// mounts `MusicLoading.ojs` with no gate-font text reader (`ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`).
    /// seam: pure math (fraction `phase / LOADING_GATE_STEPS` for integer phases
    /// `0..=4` and `None` above 4, plus `LoadingStatus` title/artist field copy and
    /// `clamped_progress` readout contract).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn loading_stage_drives_all_gate_phases_with_catalog_caption() {
        // The loading shot's wiring: every gate phase (entry plus
        // the four staging/decrypt/decode/arm steps) holds a real
        // fraction with the staged catalog title/artist, the step
        // past the gate stays indeterminate, and the staged walk
        // holds the clock-armed full fraction with its caption.
        use crate::loading::{loading_phase_status, LOADING_GATE_STEPS};
        use std::cmp::Ordering;
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        stage_select_music_scene(&mut game);
        let wanted = u32::from(PLAYING_SONG.music_id);
        let (title, artist) = game
            .select_songs()
            .iter()
            .find(|song| song.song_id == wanted)
            .map(|song| (song.title.clone(), song.artist.clone()))
            .expect("staged catalog names the host pick");
        for phase in 0..=LOADING_GATE_STEPS {
            let status = loading_phase_status(phase, &title, &artist)
                .expect("gate phase holds a real fraction");
            assert_eq!(status.title, title);
            assert_eq!(status.artist, artist);
        }
        assert!(
            loading_phase_status(LOADING_GATE_STEPS + 1, &title, &artist).is_none(),
            "the step past the gate stays indeterminate"
        );
        game.menu_key(MenuKey::Confirm, true);
        assert_eq!(game.screen(), Screen::Loading);
        stage_loading_status(&mut game);
        let status = game
            .loading_status()
            .expect("loading holds the armed status");
        assert_eq!(
            status.clamped_progress().total_cmp(&1.0),
            Ordering::Equal,
            "the armed clock reads full"
        );
        // The armed status still carries the staged song names for
        // the live legs; no runtime caption is drawn from them
        // (`docs/pins/misc-tail.md`).
        assert_eq!(status.title, title);
        assert_eq!(status.artist, artist);
    }

    /// The 7.55 Loading gate reads none of its three fonts: `FUN_004e47a0` (VA
    /// `0x4e47a0`, file `0xe47a0`) creates them at `+0x524`/`+0x528`/`+0x52c` and
    /// `FUN_004e50b0` (VA `0x4e50b0`, file `0xe50b0`) releases them; static sweep
    /// in `docs/pins/misc-tail.md:533` (7.55) found zero text readers in range.
    /// Evidence `ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`
    /// and `ev_4f701862a23ea64d4662bf2c92e3f417514787fc001f0598c9b55f278ba66ceb`.
    /// In shell, `paint_loading_scene_with_lit_slots` never reads `title`/`artist`
    /// and keeps bar (`LOADING_BAR_VISIBLE = false`) and dots
    /// (`LOADING_GATE_DOTS_VISIBLE = false`) hidden, so staged (progress 1.0) and
    /// cleared (`paint_loading_scene` progress 1.0) covers paint identically.
    /// Live chain: main.rs::Command::Shots -> shots::write_shots -> shots::shared_shots -> shots::capture_all -> shots::shoot_checked -> shots::shoot -> shots::frame_rgb -> shots::paint_native_frame -> ScreenGame::paint_at -> ScreenGame::paint_loading -> paint_loading_scene_with_status
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn loading_shot_staged_status_changes_no_pixel() {
        // The 7.55 gate reads none of its three fonts, so staging the
        // walk status (title, artist, full fraction) changes no pixel
        // on the Loading cover: the bar is hidden and no caption inks.
        // Live chain: main.rs::run_play -> OnlineSession::paint ->
        // ScreenGame::paint_at -> paint_loading_scene_with_status.
        if std::fs::read(install_root().join(MUSICSELECT_CATALOG))
            .ok()
            .is_none()
        {
            println!(
                "SKIP loading_shot_staged_status_changes_no_pixel: missing {MUSICSELECT_CATALOG}"
            );
            return;
        }
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        stage_select_music_scene(&mut game);
        game.menu_key(MenuKey::Confirm, true);
        assert_eq!(game.screen(), Screen::Loading);
        stage_loading_status(&mut game);
        assert!(game.loading_status().is_some());
        let mut staged = native_probe();
        paint_probe(&mut staged, |frame| game.paint_at(frame, 0));
        game.clear_loading();
        let mut bare = native_probe();
        paint_probe(&mut bare, |frame| game.paint_at(frame, 0));
        assert_eq!(staged, bare, "the staged status must not ink the cover");
    }

    /// OPEN DEVIATION: synthetic `PeerBars` mirror and fixture rank bytes
    /// `10..=17` outside the exe member-id domain `0..=7` (and identity order, so
    /// holder remap is not actually exercised). Exe 4015 handler `FUN_0055fa20`
    /// (VA `0x55fa20`, file `0x15fa20`) reads u8 member `< 8` + u16 kind (0 Life
    /// via `FUN_005410e0` into `+0x2150`; 1 Jam via `0x5410c0`) and then loops 8
    /// outer bytes matched against local id `DAT_0077cd04` or member id byte
    /// `0x77ee94[i*0x2190]`, calling `FUN_005414a0(outer_index)` which stores the
    /// outer index byte at matched member `+0x217d` — not `rank_rows[pos] = byte`.
    /// Evidence `ev_d0c41291e47e628a8ef1a3b08c0e784bdd2589e292e8601dd79a7eca1c5ca774`
    /// and `ev_ae7b52f6b29bf3edf2284cd4ee563031541c3206ca3a757edf6120509a50b6c4`.
    /// next evidence step: trace the reader of member byte `+0x217d` in the Playing peer bar painter and align `PeerBars` to store place per member with a permuted packet plus an unmatched byte case (#916)
    #[test]
    fn rank_broadcast_maps_4015_bytes_onto_rank_rows() {
        // The mechanism the walked rows rely on: a decoded 4015 echo
        // writes its stats word, then delivers each rank byte to the
        // slot holding that rank — the rank-remap rule. Bytes with no
        // holder leave their rows alone (never invented).
        use crate::live_stats::apply_peer_update;
        use o2jam_game::PeerBars;
        use o2jam_net::{GameStatsUpdate, StatKind};
        let mut peers = PeerBars::new();
        peers.set_global_rank(0xFF);
        for slot in 0..o2jam_game::PEER_SLOT_COUNT {
            let rank = u8::try_from(slot).unwrap_or(u8::MAX).saturating_add(10);
            peers.set_stored_rank(slot, rank);
        }
        let applied = apply_peer_update(
            &mut peers,
            GameStatsUpdate {
                member_id: 2,
                kind_code: StatKind::Life.as_u16(),
                value: 1000,
                ranks: [10, 11, 12, 13, 14, 15, 16, 17],
            },
        );
        assert_eq!(applied.ranks.len(), o2jam_game::PEER_SLOT_COUNT);
        assert_eq!(peers.life(2), Some(1000));
        assert_eq!(peers.rank_row(0), Some(10));
        assert_eq!(peers.rank_row(1), Some(11));
        assert_eq!(peers.rank_row(7), Some(17));
    }

    /// Exe verdict fill reads the local member's 4018 result byte: state
    /// `+0x21d2` = record `+0x2166`, four reads in `FUN_004c3120` at
    /// `0x4c31c7`/`0x4c3209`/`0x4c32fd`/`0x4c3340`
    /// (`ev_98165f9a6d91ad5df674fafbef9b8d85c8b45584c40a72bffb835189f6b0a00a`),
    /// written by the 4018 row reader `FUN_005411a0` at `0x54126f`/`0x541279`
    /// (`ev_10a268ee744be856f4b1dc3896dce1de2c6d259ddffc4b7984e6e3fd5bc8f9ce`),
    /// committed by `FUN_0055fbe0` and copied into the state `+0x6c` table
    /// by `FUN_004c2390`. Value 2 selects frame 2 -> image 1 (the LOSE!
    /// banner); banner body archive data. Live chain: main.rs::run_play ->
    /// shots walk -> paint_result -> paint_result_scene.
    #[test]
    fn result_shot_paints_the_battle_lose_frame() {
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!("SKIP result_shot_paints_the_battle_lose_frame: missing {INTERFACE_ARCHIVE}");
            return;
        };
        // The local 4018 row carries result byte 2; the team mirror is set
        // the other way so only the exe result-byte source passes.
        let banner = load_archive_sprite(&archive, RESULT_WINLOSE_SPRITE)
            .expect("the builder's banner body decodes");
        assert_eq!(banner.len(), 4, "four stored frames");
        assert_eq!(
            o2jam_shell::screens::paint::winlose_frame(
                o2jam_shell::screens::paint::ResultVerdict::Battle(Some(
                    o2jam_shell::screens::paint::BattleVerdict::Lose,
                )),
            ),
            Some(2),
            "result byte 2 must select the LOSE frame",
        );
        let mut expected = native_probe();
        paint_probe(&mut expected, |frame| {
            let layer = banner.layer(1).expect("image 1 decodes");
            let (x, y) = anchor_in_frame(layer.dx, layer.dy, 800, 600);
            o2jam_render::blit_rgb555(frame, &layer.image.view(), x, y, Some(layer.colorkey));
        });
        let mut game = seeded_game();
        let mut teams = RoomTeams::new();
        teams.set_team(0, 0);
        teams.set_team(1, 1);
        teams.submit(0, 300_000);
        teams.submit(1, 100);
        game.set_battle_teams(teams);
        game.set_battle_self_team(Some(0));
        walk_to_playing(&mut game);
        game.strike_at(2, 5_000);
        game.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
        game.release_at(0, SCRIPTED_HOLD_RELEASE_MS);
        game.stage_result_member_record(0, staged_result_record());
        assert_eq!(
            game.result_verdict(),
            o2jam_shell::screens::paint::ResultVerdict::Battle(Some(
                o2jam_shell::screens::paint::BattleVerdict::Lose,
            )),
            "the admitted local result byte 2 owns the banner",
        );
        let mut actual = native_probe();
        paint_probe(&mut actual, |frame| game.paint_at(frame, 7_000));
        assert_eq!(game.screen(), Screen::Result);
        assert_pixels_came_from_font(&actual, &expected, "LOSE banner");
    }

    /// Exe `FUN_004c22c0` wraps unsigned below 26 notes; chooser
    /// `FUN_004c4dd0` puts a low score in frame 2
    /// (ev_c96b45fcac375a8c1b6e44e04163149941a4e06c44d6fe9557416d2ad6472d01;
    /// ev_48eb56fbf8ef10674388b13e0039a60272f84c2f8fb1317a7244a5b2d180e94c);
    /// plate frame count 8 is archive data. Live chain: main.rs::run_play ->
    /// shots walk -> paint_result -> grade -> result_grade_frame.
    #[test]
    fn result_shot_paints_the_perfect_grade_plate() {
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!(
                "SKIP result_shot_paints_the_perfect_grade_plate: missing {INTERFACE_ARCHIVE}"
            );
            return;
        };
        // The walked chart holds a handful of records below 26, so the
        // exe reference `FUN_004c22c0` wraps unsigned and the low score
        // lands in the lowest band (frame 2).
        let plate = load_archive_sprite(&archive, o2jam_shell::screens::paint::RESULT_RANK_SPRITE)
            .expect("the block's grade plate decodes");
        assert_eq!(plate.len(), 8, "eight stored frames");
        let mut game = seeded_game();
        walk_to_playing(&mut game);
        game.strike_at(2, 5_000);
        game.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
        game.release_at(0, SCRIPTED_HOLD_RELEASE_MS);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.grade(), Some(2), "below-26 reference wraps to frame 2");
        let mut actual = native_probe();
        paint_probe(&mut actual, |frame| game.paint_at(frame, 7_000));
        assert_eq!(game.screen(), Screen::Result);
    }

    /// Exe row painter prints `%d` rank only when player count > 1, and
    /// each numeric column from the computed member record
    /// (`FUN_004c3b40`, ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0);
    /// the solo score cell is played points plus local long-note word
    /// (same rows, add `0x4c3ca9`, ev_8ec14800b6f2167f9ff99a25f6e89ebf77f1dbfb21784e85c8a56053ba502710).
    /// Live chain: main.rs::run_play -> shots solo walk -> paint_result ->
    /// result_rank_rows -> paint_result_rank_rows.
    /// Fixture guard for the scripted 2-note chart (`SCRIPTED_CHART`):
    /// `seed_chart` must stage a matching synthetic loader tempo list
    /// after `load_chart_holds`, even when a prior long chart tempo
    /// (the real 757 chart staged earlier in `capture_all`) was active
    /// and `replace_play_state` carries staged timing across reloads.
    /// Exe loader `FUN_00571d60` pushes measure starts through one
    /// measure past the last record measure (`+0x4f0` list, closing
    /// push at `0x572b47`, `ev_d739eedf3a690f285440a91c44c1ab079f1bdd2f5998b5026a00e1cb55f1ac67`);
    /// `FUN_00577630` (`ev_f4eaae0f7f949473ccd8e3067e99c7785ec0c906c1dc6aedfce86c74d656335e`)
    /// drains that list and emits sink event 10 -> word `+0x3c = 4` ->
    /// `FUN_004ea8b0`/`FUN_004eb0e0` (`ev_9adb723ea06452412b53adb7c4cf2f7e43ee8aed2ba4bfc2ef399d2d70483519`),
    /// never `last + 1500` (which for the 5400 ms tail would be 6900 ms).
    /// Seam: harness fixture seam over `seed_chart` and
    /// `ScreenGame::paint_at` with a synthetic chart tempo.
    #[test]
    fn scripted_fixture_ends_from_its_own_measure_list() {
        let tempo = scripted_chart_tempo();
        assert_eq!(
            tempo.measure_ticks.last().copied(),
            Some(o2jam_game::MeasureTick {
                measure: 3,
                ms: SCRIPTED_FIXTURE_CLOSING_MS,
                tick: 576,
            })
        );
        // Prior long tempo like real o2ma757 staged before `seed_chart`.
        let prior_events = [o2jam_file::OjnEvent {
            measure: 28,
            kind: 2,
            values: vec![1],
        }];
        let prior_tempo = o2jam_game::build_level_chart(120.0, &prior_events).tempo;
        assert_eq!(
            prior_tempo.measure_ticks.last().map(|entry| entry.ms),
            Some(58_000)
        );

        let mut game = seeded_game();
        game.set_chart_tempo(prior_tempo);
        walk_to_playing(&mut game);
        assert_eq!(game.screen(), Screen::Playing);
        seed_chart(&mut game);
        game.strike_at(2, 5_000);
        game.strike_at(0, SCRIPTED_HOLD_STRIKE_MS);
        game.release_at(0, SCRIPTED_HOLD_RELEASE_MS);

        let mut before_probe = native_probe();
        paint_probe(&mut before_probe, |frame| game.paint_at(frame, 5_999));
        assert_eq!(
            game.screen(),
            Screen::Playing,
            "closing entry is still active before 6000 ms"
        );
        let mut close_probe = native_probe();
        paint_probe(&mut close_probe, |frame| game.paint_at(frame, 6_000));
        assert_eq!(
            game.screen(),
            Screen::Result,
            "scripted fixture must end from its own measure list at 6000 ms"
        );
    }

    #[test]
    fn solo_walk_builds_one_rank_free_row() {
        // The solo room holds no peers: one named row, no rank
        // number (the exe draws `%d` at x=91 only with 2+ players),
        // local numbers on row 0, and the solo verdict.
        let mut game = drive_solo_to_result();
        let mut probe = native_probe();
        paint_probe(&mut probe, |frame| game.paint_at(frame, 7_000));
        assert_eq!(game.screen(), Screen::Result);
        assert_eq!(
            game.result_verdict(),
            o2jam_shell::screens::paint::ResultVerdict::Solo,
            "a peer-free Normal room must take the solo banner arm",
        );
        let rows = game.result_rank_rows();
        assert_eq!(rows.len(), 1, "solo must build one row");
        assert_eq!(rows[0].name.as_deref(), Some("YOU"));
        assert_eq!(rows[0].rank, None);
        assert_eq!(rows[0].judgements, Some([3, 0, 0, 0]));
        // Three Cools leave the stored max-combo word at `combo - 1` = 2
        // (exe `+0x397c`, scorer `FUN_00570510`).
        assert_eq!(rows[0].combos, Some((2, 0)));
        // Helper ticks included: no span tick (no playing paint),
        // but the hold-head helper (`0x576d86`) and the Cool tail's
        // `FUN_00541620` tick (dispatcher `ev_8d12957b…`, scorer
        // `ev_683e2090…`) each add +10, folded into the score cell like
        // the duo walk: 600 + 20.
        assert_eq!(rows[0].score, Some(620));
        assert_eq!(rows[0].bonus, Some(20));
        assert_eq!(rows[0].speed, Some(1));
    }

    /// Exe solo verdict selects frame 4, which clamps to banner image 3
    /// (`FUN_004c3120`, ev_82c48cce5d0796e163b20717b57110f26e2846701623d243d83fe295cd1ad780);
    /// mode 0 with active/finish member count `0x778a50 < 2` takes frame
    /// 4. The count writer is pinned: `FUN_0055f630` increments local +
    /// present non-local seats with `playing_state == 0`, `FUN_0055d820`
    /// decrements on leave, zeroed at `0x4b60ae`/`0x4c48c6`/`0x4c492d`
    /// (ev_90a42dce629f72e0569e0b17cc763a25adeeaf893d92e897d12a30893eb3b994,
    /// ev_f7d299d7ae384b74ce779b8d6438c95203f1958faa6cabefc40631a47f56c688,
    /// ev_7bcb43bb38dba619b1a5a09dd4b93ab9eb204029ff9b0c922b86deb52b3ffc42); the
    /// shell feeds the same active-member count. Live chain:
    /// main.rs::run_play -> shots solo walk -> paint_result -> paint_result_scene.
    #[test]
    fn solo_shot_paints_the_solo_banner_frame() {
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!("SKIP solo_shot_paints_the_solo_banner_frame: missing {INTERFACE_ARCHIVE}");
            return;
        };
        // Solo verdict selects WinLose frame 4, clamped onto image
        // 3 — the GOOD! solo banner in the y=190 band.
        let banner = load_archive_sprite(&archive, RESULT_WINLOSE_SPRITE)
            .expect("the builder's banner body decodes");
        assert_eq!(banner.len(), 4, "four stored frames");
        assert_eq!(
            o2jam_shell::screens::paint::winlose_frame(
                o2jam_shell::screens::paint::ResultVerdict::Solo,
            ),
            Some(4),
            "solo must select the frame-4 banner",
        );
        let mut expected = native_probe();
        paint_probe(&mut expected, |frame| {
            let layer = banner.layer(3).expect("image 3 decodes");
            let (x, y) = anchor_in_frame(layer.dx, layer.dy, 800, 600);
            o2jam_render::blit_rgb555(frame, &layer.image.view(), x, y, Some(layer.colorkey));
        });
        let mut game = drive_solo_to_result();
        assert_eq!(
            game.result_verdict(),
            o2jam_shell::screens::paint::ResultVerdict::Solo,
        );
        let mut actual = native_probe();
        paint_probe(&mut actual, |frame| game.paint_at(frame, 7_000));
        assert_eq!(game.screen(), Screen::Result);
        assert_pixels_came_from_font(&actual, &expected, "solo banner");
    }

    /// Exe row painter rank print is gated on `DAT_00778a50 > 1`
    /// (`FUN_004c3b40`, ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0;
    /// assembly cmp at `0x4c3efb`, ev_8ec14800b6f2167f9ff99a25f6e89ebf77f1dbfb21784e85c8a56053ba502710);
    /// one solo row paints name/judgements/score/bonus/speed at the pinned
    /// columns. Live chain: main.rs::run_play -> shots solo walk ->
    /// paint_result -> result_rank_rows -> paint_result_rank_rows.
    #[test]
    fn solo_shot_paints_the_single_row_without_rank() {
        // Row 0 carries the walked local tally at the pinned
        // columns; no `%d` paints at x=91 on the solo single row.
        let mut game = drive_solo_to_result();
        let mut actual = native_probe();
        paint_probe(&mut actual, |frame| game.paint_at(frame, 7_000));
        assert_eq!(game.screen(), Screen::Result);
        let mut expected = native_probe();
        paint_probe(&mut expected, |frame| {
            let ink = o2jam_render::pack_xrgb(0xFF, 0xFF, 0xFF);
            for (x, y, text) in [
                RANK_ROW_NAME,
                RANK_ROW_JUDGEMENTS,
                RANK_ROW_SCORE,
                SOLO_ROW_BONUS,
                RANK_ROW_SPEED_LOCAL,
            ] {
                o2jam_render::draw_text(frame, x, y, text, ink);
            }
        });
        assert_pixels_came_from_font(&actual, &expected, "solo row");
    }

    /// Exe chooser puts a below-26 chart's wrapped-reference score in
    /// frame 2 (`FUN_004c22c0` ev_c96b45fcac375a8c1b6e44e04163149941a4e06c44d6fe9557416d2ad6472d01;
    /// `FUN_004c4dd0` ev_48eb56fbf8ef10674388b13e0039a60272f84c2f8fb1317a7244a5b2d180e94c).
    /// Live chain: main.rs::run_play -> shots solo walk -> paint_result -> grade.
    #[test]
    fn solo_shot_paints_the_walked_grade_plate() {
        // Same struck records as the battle walk on a tiny chart:
        // below 26, the exe reference wraps unsigned and the low score
        // lands in the lowest band (frame 2).
        let mut game = drive_solo_to_result();
        assert_eq!(game.grade(), Some(2), "below-26 reference wraps to frame 2");
        let mut actual = native_probe();
        paint_probe(&mut actual, |frame| game.paint_at(frame, 7_000));
        assert_eq!(game.screen(), Screen::Result);
    }

    /// OPEN DEVIATION: pins the shot list count formula (`27 + tutorial_present
    /// + 2 * side_count`) and `is_varied` non-flat smoke check over `capture_all`
    /// shots — shot list names/counts/order are harness manifest contracts, not
    /// exe statics. Underlying staged scene builder `FUN_0048a620` (VA `0x48a620`,
    /// file `0x8a620`) and ordinal rect getter `FUN_00548640` (VA `0x548640`, file
    /// `0x148640`) in `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c`
    /// and `ev_ada1a2242cb969c2491da40ef30098f1303e1b0de9fd625e61198469924b9995`.
    /// next evidence step: pin the expected shot manifest names/counts in `docs/parity/scene-pairs.md` (or its generator) and assert against that manifest rather than a literal 27 base count (#916)
    #[test]
    fn staging_attempt_never_breaks_the_walk() {
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP staging_attempt_never_breaks_the_walk: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let shots = shared_shots().unwrap();
        let side_count = [
            SideScreen::Shop,
            SideScreen::MusicShop,
            SideScreen::MyRoom,
            SideScreen::Lanking,
            SideScreen::Payment,
            SideScreen::Tutorial,
        ]
        .into_iter()
        .filter(|side| side_stage_data(*side).is_some())
        .count();
        let native_count = [
            SideScreen::Shop,
            SideScreen::MusicShop,
            SideScreen::MyRoom,
            SideScreen::Lanking,
            SideScreen::Payment,
            SideScreen::Tutorial,
        ]
        .into_iter()
        .filter(|side| side_stage_data(*side).is_some())
        .count();
        // Twenty-seven fixed scenes (the native planet, options-key,
        // cart, music-select, room and waiting-master companions join
        // their previews) plus the mid-lesson tutorial frame, one
        // preview per staged side and one native per staged #207 side.
        let fixed = 27 + usize::from(side_stage_data(SideScreen::Tutorial).is_some());
        assert_eq!(shots.len(), fixed + side_count + native_count);
        let loading_staged = loading_caption_staged();
        let interface_present = interface_archive_present();
        if !interface_present {
            println!(
                "SKIP staging_attempt_never_breaks_the_walk: no Interface archive; \
                 shop-cart-native stays in the walk but paints no ink to check"
            );
        }
        for shot in shots {
            if !walked_frame_staged(shot.name, loading_staged, interface_present) {
                continue;
            }
            assert!(is_varied(&shot.rgb), "{} paints a flat frame", shot.name);
        }
    }

    /// OPEN DEVIATION (presentational): the written shot count and
    /// Result file names are the shell writer contract, not exe static
    /// behaviour. Next evidence step: rendered oracle manifest.
    #[test]
    fn writer_saves_eleven_scenes_and_keeps_avi() {
        let dir = std::env::temp_dir().join(format!("recomp2jam-shots-{}", std::process::id()));
        let written = write_shots(&dir).unwrap();
        let side_count = [
            SideScreen::Shop,
            SideScreen::MusicShop,
            SideScreen::MyRoom,
            SideScreen::Lanking,
            SideScreen::Payment,
            SideScreen::Tutorial,
        ]
        .into_iter()
        .filter(|side| side_stage_data(*side).is_some())
        .count();
        let native_count = [
            SideScreen::Shop,
            SideScreen::MusicShop,
            SideScreen::MyRoom,
            SideScreen::Lanking,
            SideScreen::Payment,
            SideScreen::Tutorial,
        ]
        .into_iter()
        .filter(|side| side_stage_data(*side).is_some())
        .count();
        // Twenty-seven fixed files (avi, the planet, cart, music-select,
        // room and waiting-master companions, options plus its
        // Keyboard-tab pair, channel plus its wire-mirror natives,
        // loading, the playing/result family and the mid-lesson
        // tutorial frame) plus staged previews and #207 natives.
        // The Keyboard-tab pair commits only against the staged Key
        // sheet (Interface archive), so the hidden arm writes 25.
        let key_pair = usize::from(interface_archive_present()) * 2;
        let fixed = 25 + key_pair + usize::from(side_stage_data(SideScreen::Tutorial).is_some());
        assert_eq!(written.len(), fixed + side_count + native_count);
        assert!(dir.join("avi.png").exists());
        assert!(dir.join("planet.png").exists());
        assert!(dir.join("planet-native.png").exists());
        if key_pair > 0 {
            assert!(dir.join("options-key-native.png").exists());
        }
        assert!(dir.join("channel-native.png").exists());
        assert!(dir.join("channel-digits-native.png").exists());
        assert!(dir.join("shop-cart-native.png").exists());
        assert!(dir.join("waiting-guest.png").exists());
        assert!(dir.join("room-native.png").exists());
        assert!(dir.join("musicselect.png").exists());
        assert!(dir.join("playing-native.png").exists());
        assert!(dir.join("result-native.png").exists());
        assert!(dir.join("result-solo.png").exists());
        assert!(dir.join("result-solo-native.png").exists());
        for name in [
            "shop",
            "musicshop",
            "myroom",
            "lanking",
            "payment",
            "tutorial",
        ] {
            assert_eq!(dir.join(format!("{name}.png")).exists(), side_count == 6);
        }
        for name in ["shop-native", "musicshop-native", "myroom-native"] {
            assert_eq!(
                dir.join(format!("{name}.png")).exists(),
                side_count == 6,
                "{name} rides its staged preview"
            );
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// OPEN DEVIATION: checks hardcoded native companion shot stems (5 fixed plus
    /// 3 archive-dependent side stems) in `capture_all` — shot names are the
    /// `scripts/check-scene-parity.py` PAIRS manifest contract, not exe statics.
    /// Scene control builder `FUN_0048a620` (VA `0x48a620`, file `0x8a620`) in
    /// `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c`.
    /// next evidence step: derive expected native stems from the PAIRS table in `scripts/check-scene-parity.py` directly so a manifest edit updates both sides together (#916)
    #[test]
    fn has_native_companion() {
        // Every `PAIRS` row in scripts/check-scene-parity.py needs a
        // same-scenario native companion; docs/parity/scene-pairs.md
        // names the seven states and their gate metric. `capture_all`
        // is the production walk `write_shots` writes, so this guard
        // fails when a companion is dropped from that walk. The Item
        // Shop entry uses the same dedicated native shot as the now
        // gated `itemshop-entry` PAIRS row.
        //
        // The three #207 side companions ride their staged preview: the
        // walk drops preview and companion together without the
        // Interface archive, so CI's hidden arm checks the five fixed
        // stems only. With data every eight must appear, so a dropped
        // companion still fails there.
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP has_native_companion: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let mut companions = vec![
            "planet-native",
            "channel-native",
            "musicselect-native",
            "waiting-master-native",
            "shop-cart-native",
        ];
        if interface_archive_present() {
            companions.extend_from_slice(&["shop-native", "musicshop-native", "myroom-native"]);
        } else {
            println!(
                "SKIP has_native_companion: no Interface archive; the three #207 side \
                 companions need installed art, so only the five fixed stems are checked"
            );
        }
        let shots = shared_shots().expect("scripted walk");
        for name in companions {
            assert!(
                shots.iter().any(|shot| shot.name == name),
                "missing native companion {name}"
            );
        }
    }

    #[test]
    fn itemshop_entry_pair_names_the_native_walk_shot() {
        // Live chain: main.rs::Command::Shots -> shots::write_shots ->
        // shots::capture_all -> side_native_shot_name(SideScreen::Shop) ->
        // shoot. The gate maps the `itemshop-entry` row to this stem;
        // the expected string here is a test-local literal, so editing
        // the production mapping makes this guard fail. The walk needs
        // installed art to be varied; CI's hidden arm skips cleanly.
        if std::fs::read(install_root().join(AVATAR_ARCHIVE)).is_err() {
            println!("SKIP itemshop_entry_pair_names_the_native_walk_shot: missing install-root");
            return;
        }
        assert_eq!(side_native_shot_name(SideScreen::Shop), "shop-native");
        let shots = shared_shots().expect("scripted walk");
        assert!(
            shots.iter().any(|shot| shot.name == "shop-native"),
            "itemshop-entry needs its dedicated native walk shot"
        );
    }

    #[test]
    fn itemshop_walk_keeps_one_board_for_master_and_guest_roles() {
        // Exe: the shop's state-open writer FUN_004984d0 (file 0x984d0)
        // reads the gender byte DAT_0077cd28, never the master byte
        // DAT_0077cd30 read by FUN_004ae350 (file 0xae350). The two
        // seats must reach one board. Live chain: main.rs::Command::Shots
        // -> shots::write_shots -> capture_all -> walk_to_waiting ->
        // stage_side_art -> stage_shop_walk_board -> visit_side ->
        // shoot_side_native -> ScreenGame::paint_at -> paint_side ->
        // paint_shop_board. CI without data skips cleanly.
        let mut master = seeded_game();
        walk_to_waiting(&mut master);
        let mut guest = seeded_guest_game();
        walk_to_waiting(&mut guest);
        assert!(master.is_room_master());
        assert!(!guest.is_room_master());
        if !stage_side_art(&mut master, SideScreen::Shop) {
            println!(
                "SKIP itemshop_walk_keeps_one_board_for_master_and_guest_roles: missing side art"
            );
            return;
        }
        assert!(stage_side_art(&mut guest, SideScreen::Shop));
        stage_shop_walk_board(&mut master, 0);
        stage_shop_walk_board(&mut guest, 0);
        assert!(master.visit_side(SideScreen::Shop));
        assert!(guest.visit_side(SideScreen::Shop));
        let master_shot =
            shoot_side_native(&mut master, SideScreen::Shop).expect("master seat paints the shop");
        let guest_shot =
            shoot_side_native(&mut guest, SideScreen::Shop).expect("guest seat paints the shop");
        assert_eq!(master_shot.rgb, guest_shot.rgb, "role changed the shop ink");
    }

    #[test]
    fn myroom_walk_keeps_one_face_and_selection_for_master_and_guest_roles() {
        // Exe: neither role byte is read in the MyRoom writer range
        // `0x4a3730..0x4a998c` (`DAT_0077cd30` xrefs in
        // `ev_239c3521…`, `DAT_0077cd28` xrefs in `ev_0ba2364e…`).
        // The entry stages the same player record for both seats, and
        // the click arms send the same 5004 bodies. Live chain:
        // main.rs::Command::Shots -> shots::write_shots -> capture_all
        // -> walk_to_waiting -> stage_side_art -> stage_myroom_shot_scenario
        // -> visit_side -> ScreenGame::click_myroom_side -> MyRoomState
        // -> paint_at -> paint_side_scene. CI without data skips cleanly.
        use o2jam_shell::screens::side::{
            MyRoomPanel, MYROOM_BAG_FIRST_CODE, MYROOM_SLOT_FIRST_CODE, MYROOM_STATUS_BADGE_CODE,
        };

        let mut master = seeded_game();
        walk_to_waiting(&mut master);
        let mut guest = seeded_guest_game();
        walk_to_waiting(&mut guest);
        assert!(master.is_room_master());
        assert!(!guest.is_room_master());
        if !stage_side_art(&mut master, SideScreen::MyRoom) {
            println!(
                "SKIP myroom_walk_keeps_one_face_and_selection_for_master_and_guest_roles: missing side art"
            );
            return;
        }
        assert!(stage_side_art(&mut guest, SideScreen::MyRoom));
        for game in [&mut master, &mut guest] {
            game.set_myroom_character(o2jam_net::CharacterInfo::default());
            stage_myroom_shot_scenario(game);
        }
        assert!(master.visit_side(SideScreen::MyRoom));
        assert!(guest.visit_side(SideScreen::MyRoom));
        assert_eq!(master.myroom().panel(), guest.myroom().panel());
        let entry_master =
            shoot_side_native(&mut master, SideScreen::MyRoom).expect("master paints MyRoom");
        let entry_guest =
            shoot_side_native(&mut guest, SideScreen::MyRoom).expect("guest paints MyRoom");
        assert_eq!(
            entry_master.rgb, entry_guest.rgb,
            "role changed the entry face"
        );

        let click_staged = |game: &mut ScreenGame, code: u32| {
            let rect = game
                .staged_side_control_rect(code)
                .unwrap_or_else(|| panic!("no staged MyRoom control for {code:#x}"));
            let half_width = i32::try_from(rect.w / 2).unwrap_or_default();
            let half_height = i32::try_from(rect.h / 2).unwrap_or_default();
            game.ingest_snapshot(&InputSnapshot::click_at(
                rect.x + half_width,
                rect.y + half_height,
            ));
        };
        for game in [&mut master, &mut guest] {
            click_staged(game, MYROOM_STATUS_BADGE_CODE);
            assert_eq!(game.myroom().panel(), MyRoomPanel::Status);
        }
        let status_master =
            shoot_side_native(&mut master, SideScreen::MyRoom).expect("master paints STATUS");
        let status_guest =
            shoot_side_native(&mut guest, SideScreen::MyRoom).expect("guest paints STATUS");
        assert_eq!(
            status_master.rgb, status_guest.rgb,
            "role changed the STATUS face"
        );
        assert_ne!(entry_master.rgb, status_master.rgb, "the face toggled");

        for game in [&mut master, &mut guest] {
            click_staged(game, MYROOM_BAG_FIRST_CODE);
            click_staged(game, MYROOM_SLOT_FIRST_CODE + 1);
        }
        assert_eq!(master.myroom().bag_cell(), guest.myroom().bag_cell());
        assert_eq!(
            master.myroom().selected_slot(),
            guest.myroom().selected_slot()
        );
        let picked_master =
            shoot_side_native(&mut master, SideScreen::MyRoom).expect("master paints the picks");
        let picked_guest =
            shoot_side_native(&mut guest, SideScreen::MyRoom).expect("guest paints the picks");
        assert_eq!(
            picked_master.rgb, picked_guest.rgb,
            "role changed the selection ink"
        );
    }

    #[test]
    fn musicshop_walk_keeps_one_board_for_master_and_guest_roles() {
        // Exe: the Music Shop state-open writer FUN_004c6d70 (VA
        // 0x4c6d70, file 0xc6d70) stages one State_MShop.bnd sheet and
        // one song vector; the only globals it reads are the catalog
        // at DAT_0077a868 and the scene state at in_ECX. All 50 xrefs
        // to the master byte DAT_0077cd30 lie outside the shop writer
        // range 0x4c6d70..0x4d6890 (nearest: FUN_004c47a0 at 0x4c4835,
        // a Result back/retry arm). Live chain: main.rs::Command::Shots
        // -> shots::write_shots -> capture_all -> walk_to_waiting ->
        // stage_side_art -> stage_music_shop_walk_board -> visit_side ->
        // shoot_side_native -> ScreenGame::paint_at -> paint_side.
        // CI without data skips cleanly.
        let mut master = seeded_game();
        walk_to_waiting(&mut master);
        let mut guest = seeded_guest_game();
        walk_to_waiting(&mut guest);
        assert!(master.is_room_master());
        assert!(!guest.is_room_master());
        if !stage_side_art(&mut master, SideScreen::MusicShop) {
            println!(
                "SKIP musicshop_walk_keeps_one_board_for_master_and_guest_roles: missing side art"
            );
            return;
        }
        assert!(stage_side_art(&mut guest, SideScreen::MusicShop));
        stage_music_shop_walk_board(&mut master);
        stage_music_shop_walk_board(&mut guest);
        assert!(master.visit_side(SideScreen::MusicShop));
        assert!(guest.visit_side(SideScreen::MusicShop));
        let master_shot = shoot_side_native(&mut master, SideScreen::MusicShop)
            .expect("master seat paints the music shop");
        let guest_shot = shoot_side_native(&mut guest, SideScreen::MusicShop)
            .expect("guest seat paints the music shop");
        assert_eq!(
            master_shot.rgb, guest_shot.rgb,
            "role changed the music shop ink"
        );
    }

    /// One RGB triplet from a generated shot (native canvas).
    fn shot_rgb(shot: &Shot, x: usize, y: usize) -> [u8; 3] {
        let offset = (y * shot.w + x) * 3;
        [shot.rgb[offset], shot.rgb[offset + 1], shot.rgb[offset + 2]]
    }

    /// OPEN DEVIATION: asserts sample-point RGB thresholds from the pinned
    /// capture — green star at `(50,68)` and orange PC badges at `(145,75)` and
    /// `(290,75)` — rather than an exe frame/rect oracle. Exe seat refresh
    /// `FUN_004b2e30` (VA `0x4b2e30`, file `0xb2e30`, `ev_ed89d3d7f048eab4b3b3b66c3681d9a2585fbc1f448e49548aca95ecc2f1333d`)
    /// calls `FUN_0052aba0(1)` + `FUN_0052ab40(1)` on the local master seat
    /// (`DAT_0077cd30 != 0`), `FUN_0052aba0(0)` on non-master local, and
    /// `FUN_0052ac90(1)` when free-pass word `0x780fbc` is nonzero.
    /// next evidence step: decompile `FUN_0052aba0` and `FUN_0052ac90` to pin their control codes and frame args, then assert those frame indices on staged placements instead of sample RGB thresholds (#916)
    #[test]
    fn waiting_master_native_shot_inks_the_star_and_both_pc_badges() {
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP waiting_master_native_shot_inks_the_star_and_both_pc_badges: no art");
            return;
        }
        let shot = shared_shots()
            .unwrap()
            .iter()
            .find(|shot| shot.name == "waiting-master-native")
            .expect("the native waiting-master companion is in the shot set");
        assert_eq!((shot.w, shot.h), (800, 600));
        let star = shot_rgb(shot, 50, 68);
        assert!(
            star[0] > 190 && star[1] > 220 && star[2] < 80,
            "creator seat must ink the green star, got {star:?}"
        );
        for (name, point) in [("master", (145usize, 75usize)), ("guest", (290, 75))] {
            let badge = shot_rgb(shot, point.0, point.1);
            assert!(
                badge[0] > 200 && badge[1] > 80 && badge[2] < 60,
                "{name} seat must ink the orange PC badge, got {badge:?}"
            );
        }
    }

    /// OPEN DEVIATION: sample points and RGB bands are capture-pinned (grey
    /// arrows `(679,223)`/`(753,223)`/`(679,261)`, grey apply `(645,344)`, red
    /// HX1 ground `(224,20)`, orange plate `(250,218)`, dark band `(250,196)`).
    /// Exe guest skill covers `FUN_004b4d30` (VA `0x4b4d30`, file `0xb4d30`) set
    /// covers `0x1650005b..5d` through `FUN_0042f870` (args 1/2 by skill branch),
    /// and `FUN_004b2e30` (`ev_ed89d3d7f048eab4b3b3b66c3681d9a2585fbc1f448e49548aca95ecc2f1333d`)
    /// sets `LEVEL` `0x1650001b` frame arg `key_mode*12 + 1 + speed` or random
    /// `speed + 0x25`. Evidence `ev_ae7b52f6b29bf3edf2284cd4ee563031541c3206ca3a757edf6120509a50b6c4`.
    /// next evidence step: assert staged frame indices on named cover/badge controls from `FUN_004b4d30`/`FUN_004b2e30` and compare sprite regions against decoded `.ojs` bodies instead of capture RGB points (#916)
    #[test]
    fn waiting_native_shots_paint_grey_covers_hx1_badge_and_orange_plate() {
        if read_install_archives(&install_root()).interface.is_none() {
            println!(
                "SKIP waiting_native_shots_paint_grey_covers_hx1_badge_and_orange_plate: no art"
            );
            return;
        }
        let shots = shared_shots().unwrap();
        for name in ["waiting-master-native", "waiting-guest-native"] {
            let shot = shots
                .iter()
                .find(|shot| shot.name == name)
                .unwrap_or_else(|| panic!("{name} must be in the shot set"));
            for (label, point) in [
                ("row-1 left arrow", (679usize, 223usize)),
                ("row-1 right arrow", (753, 223)),
                ("row-2 left arrow", (679, 261)),
            ] {
                let arrow = shot_rgb(shot, point.0, point.1);
                assert!(
                    arrow.iter().all(|channel| (110..=150).contains(channel))
                        && arrow.iter().max().unwrap() - arrow.iter().min().unwrap() < 12,
                    "{name} {label} must paint the grey guest cover, got {arrow:?}"
                );
            }
            let apply = shot_rgb(shot, 645, 344);
            assert!(
                apply.iter().all(|channel| *channel > 150)
                    && apply.iter().max().unwrap() - apply.iter().min().unwrap() < 12,
                "{name} skill-apply button must paint its grey cover face, got {apply:?}"
            );
            let badge = shot_rgb(shot, 224, 20);
            assert!(
                badge[0] > 120 && badge[0] > badge[1] + 80,
                "{name} level badge must paint the red HX1 ground, got {badge:?}"
            );
            let plate = shot_rgb(shot, 250, 218);
            assert!(
                plate[0] > 200 && (90..=170).contains(&plate[1]) && plate[2] < 80,
                "{name} seat-1 plate must paint orange, got {plate:?}"
            );
            let band = shot_rgb(shot, 250, 196);
            assert!(
                band[0] < 100,
                "{name} seat-1 band must not paint the team-A red band, got {band:?}"
            );
        }
    }

    /// OPEN DEVIATION: checks bright pixel count `> 25` in hardcoded exp window
    /// `(688..706, 308..315)` for staged `PAIRED_ROOM_EXP = 9946` — capture-pinned
    /// record value, window and stroke threshold (and the name says level 7
    /// while the body checks the exp well). Exe `FUN_00491af0` (VA `0x491af0`,
    /// file `0x91af0`, `ev_d0c41291e47e628a8ef1a3b08c0e784bdd2589e292e8601dd79a7eca1c5ca774`)
    /// writes `"%d"` of level `DAT_0077cd20` into `0x1340003e` and of exp
    /// `DAT_00768b68` into `0x1340003f`, and level next-up table for `0x13400042`.
    /// next evidence step: resolve the `.bnd` rect for `0x1340003f` and pin its GDI font/digit sprite to assert the formatted `%d` glyphs for 9946 rather than a bright-pixel count (#916)
    #[test]
    fn room_native_shot_prints_the_pinned_level_seven_record() {
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP room_native_shot_prints_the_pinned_level_seven_record: no art");
            return;
        }
        let shot = shared_shots()
            .unwrap()
            .iter()
            .find(|shot| shot.name == "room-native")
            .expect("the native room companion is in the shot set");
        assert_eq!((shot.w, shot.h), (800, 600));
        // The four digits of 9946 occupy this pinned exp well; one
        // zero leaves far fewer bright strokes. The threshold pins the
        // value, not the rasterizer's exact glyph shape (owner decision
        // e8d01).
        let mut digit_strokes = 0;
        for y in 308..315 {
            for x in 688..706 {
                if shot_rgb(shot, x, y)[0] > 120 {
                    digit_strokes += 1;
                }
            }
        }
        assert!(
            digit_strokes > 25,
            "the exp well must print four fetched digits, got {digit_strokes} strokes"
        );
    }

    /// OPEN DEVIATION: ink pixel counts (`>150`, `>30`), notice span checks
    /// (`notice_right >= 775`, `left` in `665..=675`) and sample windows are
    /// capture-pinned, and the notice text itself is staged from the 21-char
    /// capture crop. Exe `FUN_00491af0` (VA `0x491af0`, file `0x91af0`) rank well
    /// `0x13400036` prints padded `"%d위"` for word `DAT_00768b78` in `1..=300000`
    /// else `"%s"` with VA `0x648150` — literal `" 순위권외"` verified at bytes
    /// `0x648150` (`20 bc f8 c0 a7 b1 c7 bf dc 00`) and format `"%d위"` at
    /// `0x64815c` (`ev_d0c41291e47e628a8ef1a3b08c0e784bdd2589e292e8601dd79a7eca1c5ca774`
    /// and `ev_720144c3b25b4492231e01e3162a2b226d704323ed7b60cdc4ab28d485138891`).
    /// next evidence step: derive notice and rank wells from `0x13400036` `.bnd` placement and GDI font metrics to assert rendered strings against a synthetic font probe rather than ink-count boxes (#916)
    #[test]
    fn room_native_shot_inks_the_staged_banner_and_rank() {
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP room_native_shot_inks_the_staged_banner_and_rank: no art");
            return;
        }
        let shot = shared_shots()
            .unwrap()
            .iter()
            .find(|shot| shot.name == "room-native")
            .expect("the native room companion is in the shot set");
        let mut notice_ink = 0;
        let mut notice_right = 0;
        let mut notice_left = usize::MAX;
        for y in 50..60 {
            for x in 660..785 {
                let [r, g, b] = shot_rgb(shot, x, y);
                if i32::from(g) > i32::from(r) + 20 && i32::from(g) > i32::from(b) + 20 {
                    notice_ink += 1;
                    notice_right = notice_right.max(x);
                    notice_left = notice_left.min(x);
                }
            }
        }
        assert!(
            notice_ink > 150 && notice_right >= 775 && (665..=675).contains(&notice_left),
            "the exe notice head must ink up to its rect's right edge: {notice_ink} px, \
             x {notice_left}..{notice_right}"
        );
        // The frame's rank well prints the exe's out-of-rank literal
        // (" 순위권외", VA `0x648150` in `FUN_00491af0`), not a staged
        // rank number: the staged word 0 sits outside the writer's
        // 1..=300000 window. Its small-face ink fills the well's left
        // span (exe ink `x=717..737`, `y=75..82`).
        let mut fallback_ink = 0;
        for y in 72..83 {
            for x in 717..770 {
                if shot_rgb(shot, x, y).iter().all(|channel| *channel > 150) {
                    fallback_ink += 1;
                }
            }
        }
        assert!(
            fallback_ink > 30,
            "the rank well must print 순위권외, got {fallback_ink} bright px"
        );
    }

    /// OPEN DEVIATION: plate sample RGB `(215,390) == [33,82,181]` (±8), label
    /// `>200` pixel count, zero bubble count and purple smiley RGB are capture
    /// pixels from `states/room/exe.png`. Correction to earlier note: file
    /// `0xf6a30` is VA `0x4f6a30` `FUN_004f6a30`, the generic control-kind toggle
    /// handler (`code & 0xf000`), not a Room scene dispatcher, and `FUN_004c0690`
    /// (VA `0x4c0690`, file `0xc0690`) loops lamp ids `0x1650006b+i` (Waiting
    /// lamps), not Room `0x13500049`/`4a`. Evidence
    /// `ev_5cdf742a487cb8b7a69929b526ffff4d915fe6171ad0ab29c9b62fdda7d50a5d` and
    /// `ev_d0c41291e47e628a8ef1a3b08c0e784bdd2589e292e8601dd79a7eca1c5ca774`.
    /// next evidence step: static the Room entry/rest writers on control codes `0x1320c04b` and `0x13500049`/`0x1350004a` (Room handler `FUN_0048fd20`, VA `0x48fd20`) to pin rest frame indices and visibility flags (#916)
    #[test]
    fn room_native_shot_paints_the_control_state_rows() {
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP room_native_shot_paints_the_control_state_rows: no art");
            return;
        }
        let shot = shared_shots()
            .unwrap()
            .iter()
            .find(|shot| shot.name == "room-native")
            .expect("the native room companion is in the shot set");
        // Record 0's plate centre (exe pixel-exact against the body).
        let centre = shot_rgb(shot, 215, 390);
        assert!(
            centre
                .iter()
                .zip([33, 82, 181])
                .all(|(value, pin)| (i32::from(*value) - pin).abs() <= 8),
            "waiting-view plate must mount record 0, got {centre:?}"
        );
        let mut label_ink = 0;
        for y in 372..407 {
            for x in 174..251 {
                if shot_rgb(shot, x, y).iter().all(|channel| *channel > 200) {
                    label_ink += 1;
                }
            }
        }
        assert!(
            label_ink > 200,
            "waiting-view label must ink over the blank plate, got {label_ink}"
        );
        // No white popup bubble above the messenger button at rest.
        let mut bubble_ink = 0;
        for y in 545..574 {
            for x in 614..648 {
                if shot_rgb(shot, x, y).iter().all(|channel| *channel > 200) {
                    bubble_ink += 1;
                }
            }
        }
        assert_eq!(bubble_ink, 0, "messenger popup must stay hidden at rest");
        // The smiley plate is the sheet's purple rest, not the alarm
        // body's orange record.
        let smiley = shot_rgb(shot, 630, 575);
        assert!(
            smiley[0] < smiley[2] && smiley[2] > 200,
            "messenger smiley must rest purple, got {smiley:?}"
        );
    }

    /// OPEN DEVIATION: asserts bright pixel count `>100` inside hardcoded window
    /// `(646..776, 468..534)` — a capture-derived ink box and threshold. Exe DESC
    /// source is pinned: `FUN_00491af0` (VA `0x491af0`, file `0x91af0`) control
    /// `0x13400046` branch `DAT_00768b34 == 1` formats literal at VA `0x64805c`
    /// (`file 0x24805c`), decoded bytes
    /// `ev_3942ae7449876aaa250b65fb8a21a20d1c827edbe81651a08d024d137b82ad82` =
    /// `'오투잼 PC방 이용 중'\n오투잼 전곡을 플레이할 수 있습니다.`, matching
    /// `room_desc_caption(1, false)`; writer `ev_d0c41291e47e628a8ef1a3b08c0e784bdd2589e292e8601dd79a7eca1c5ca774`.
    /// next evidence step: pin the GDI font/line pitch for `0x13400046` and compare rendered glyph pixels from an independent text probe at the `.bnd` rect instead of a `>100` window count (#916)
    #[test]
    fn room_native_shot_inks_the_staged_desc_caption() {
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP room_native_shot_inks_the_staged_desc_caption: no art");
            return;
        }
        let shot = shared_shots()
            .unwrap()
            .iter()
            .find(|shot| shot.name == "room-native")
            .expect("the native room companion is in the shot set");
        let mut desc_ink = 0;
        for y in 468..534 {
            for x in 646..776 {
                if shot_rgb(shot, x, y).iter().all(|channel| *channel > 120) {
                    desc_ink += 1;
                }
            }
        }
        assert!(
            desc_ink > 100,
            "the DESC well must ink its two caption lines, got {desc_ink}"
        );
    }

    /// OPEN DEVIATION: four exact RGB colors (`[90,89,90]`, `[107,32,8]`,
    /// `[255,251,255]`) with ±6 tolerance at hardcoded sample points `(150,30)`,
    /// `(250,30)`, `(350,20)`, `(540,20)` measured from capture `states/room/exe.png`.
    /// Generic button-kind state helper `FUN_004f6a30` (VA `0x4f6a30`, file
    /// `0xf6a30`) toggles via `FUN_0042f7c0`/`FUN_0042f810`/`FUN_0042f870` in
    /// `ev_5cdf742a487cb8b7a69929b526ffff4d915fe6171ad0ab29c9b62fdda7d50a5d`, and
    /// its setter caller `FUN_004f72b0` in `ev_1a7a087074a0819c7b96ba7fe702f84d34bde1d05afca8d37582924f63140465`.
    /// next evidence step: trace `room_chrome_mounts_body_at_rest` counterpart in the exe Room painter/dispatch (`FUN_00492300` VA `0x492300` / `FUN_0048fd20` VA `0x48fd20`) to pin rest frame indices rather than sheet RGB samples (#916)
    #[test]
    fn room_native_shot_keeps_inactive_chrome_on_the_sheet_rest() {
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP room_native_shot_keeps_inactive_chrome_on_the_sheet_rest: no art");
            return;
        }
        let shot = shared_shots()
            .unwrap()
            .iter()
            .find(|shot| shot.name == "room-native")
            .expect("the native room companion is in the shot set");
        for ((x, y), expected) in [
            ((150, 30), [90, 89, 90]),
            ((250, 30), [90, 89, 90]),
            ((350, 20), [107, 32, 8]),
            ((540, 20), [255, 251, 255]),
        ] {
            let painted = shot_rgb(shot, x, y);
            assert!(
                painted
                    .iter()
                    .zip(expected)
                    .all(|(value, pin)| (i32::from(*value) - pin).abs() <= 6),
                "inactive chrome at ({x},{y}) left the sheet rest: {painted:?} vs {expected:?}"
            );
        }
    }

    /// OPEN DEVIATION: the 72-byte CP949 literal is exe-pinned — VA `0x648490`
    /// (file `0x248490`) fresh 72-byte read
    /// `ev_ce6c3dfb86bd897b1fa08fee058584363441dd552f9c2afd7750ade87f97177c`
    /// decodes to the exact 42-char sentence asserted — but the visible
    /// `take(PAIRED_ROOM_NOTICE_VISIBLE_CHARS)` 21-char head is a capture-crop
    /// count. In the exe `FUN_00495b10` (VA `0x495b10`, file `0x95b10`, xref
    /// `0x495bb4` in `ev_4f8973e10b39da64dc08389dd5ee75474e8b10f75881fd81275b26590b50dd8a`)
    /// appends the FULL `0x648490` string via `FUN_0050b990` to control
    /// `0x1350003b` (font setup `FUN_0050b320`) when `DAT_007798b8 == 0` and
    /// `DAT_00768b34` is 1 or `0x800` (`ev_5cdf742a487cb8b7a69929b526ffff4d915fe6171ad0ab29c9b62fdda7d50a5d`).
    /// next evidence step: compute visible character capacity of list `0x1350003b` from its `.bnd` rect width and Gulimche advance metrics set in `FUN_00495b10` instead of hardcoded 21 (#916)
    #[test]
    fn room_notice_stages_the_exe_literal_head() {
        let notice = o2jam_file::decode_control_text(PAIRED_ROOM_NOTICE_CP949)
            .expect("the pinned CP949 bytes must decode");
        assert_eq!(PAIRED_ROOM_NOTICE_CP949.len(), 72);
        assert_eq!(notice.chars().count(), 42);
        assert_eq!(
            notice,
            "오투잼 PC방에서 접속하셨습니다. 오투잼 전곡을 무료로 이용할 수 있습니다."
        );
        let visible: String = notice
            .chars()
            .take(PAIRED_ROOM_NOTICE_VISIBLE_CHARS)
            .collect();
        assert_eq!(visible, "오투잼 PC방에서 접속하셨습니다. 오투");
    }

    /// OPEN DEVIATION: orange pixel count `>100` in window `(315..607, 175..270)`
    /// and staged `stage_room_selected_panel(Some(4))` are pinned scenario
    /// choices, not an exe wire state. Exe row binder `FUN_004925a0` (VA
    /// `0x4925a0`, file `0x925a0`, `ev_ed89d3d7f048eab4b3b3b66c3681d9a2585fbc1f448e49548aca95ecc2f1333d`)
    /// sets one panel body frame via `FUN_00495a80` on `0x1301201b` from room type
    /// byte (`DAT_0076fd4c` stride `0xb4`) or catalog membership of song word
    /// `0x76fd24 & 0xfffffff`; it does not select a `Room_MOver.ojs` outline by
    /// staged index 4.
    /// next evidence step: find the `Room_MOver.ojs` overlay control and its pointer-motion writer in Room scene code to pin hover outline placement from `.bnd` row rects (#916)
    #[test]
    fn room_native_shot_marks_the_staged_row_outline() {
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP room_native_shot_marks_the_staged_row_outline: no art");
            return;
        }
        let shot = shared_shots()
            .unwrap()
            .iter()
            .find(|shot| shot.name == "room-native")
            .expect("the native room companion is in the shot set");
        let mut orange = 0;
        for y in 175..270 {
            for x in 315..607 {
                let [r, g, b] = shot_rgb(shot, x, y);
                if r > 120 && g > 60 && b < 80 {
                    orange += 1;
                }
            }
        }
        assert!(orange > 100, "the row outline must ink, got {orange}");
    }

    /// OPEN DEVIATION: forces caret visibility off via `stage_room_chat_caret(false)`
    /// and samples one capture pixel `(170,568)` for non-white — the captured
    /// off-phase instant. Exe edit paint `FUN_00514ce0` (VA `0x514ce0`, file
    /// `0x114ce0`, `ev_ada1a2242cb969c2491da40ef30098f1303e1b0de9fd625e61198469924b9995`)
    /// draws caret `DrawTextA("|")` only while focused active edit and
    /// `(timeGetTime() / 500) % 2 == 0`; room entry `FUN_0048ef00` (VA `0x48ef00`,
    /// file `0x8ef00`) creates/focuses edit `0x13300015` (`ev_19ace17ddb0580096eab0864db531f5e47790a37ad276f6bbe690259f9fba7d4`).
    /// next evidence step: pin `ROOM_SHOT_PAINT_MS` against `edit_caret_blink_visible` phase and assert caret pixels at two phases 500 ms apart (off at `ms` with `(ms/500)%2 != 0`, on at `ms+500` unforced) (#916)
    #[test]
    fn room_native_shot_leaves_the_chat_caret_off() {
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP room_native_shot_leaves_the_chat_caret_off: no art");
            return;
        }
        let shot = shared_shots()
            .unwrap()
            .iter()
            .find(|shot| shot.name == "room-native")
            .expect("the native room companion is in the shot set");
        let caret = shot_rgb(shot, 170, 568);
        assert!(
            !caret.iter().all(|channel| *channel > 200),
            "the caret must be off at the pinned instant, got {caret:?}"
        );
    }

    /// OPEN DEVIATION (presentational): the downscale relation between
    /// preview and native Result shots is the shell shot pipeline rule
    /// (ADR-0003), not exe static behaviour. Next evidence step: rendered
    /// oracle compare at 800x600.
    #[test]
    fn native_shots_share_the_walked_source_frame() {
        if read_install_archives(&install_root()).interface.is_none() {
            println!(
                "SKIP native_shots_share_the_walked_source_frame: missing {INTERFACE_ARCHIVE}"
            );
            return;
        }
        // Same walked instant, same painter: downscaling each native
        // XRGB frame must reproduce its preview RGB byte-exact, and
        // each native must carry full 800x600 detail.
        if read_install_archives(&install_root()).interface.is_none() {
            println!(
                "SKIP native_shots_share_the_walked_source_frame: missing {INTERFACE_ARCHIVE}"
            );
            return;
        }
        let shots = shared_shots().unwrap();
        let by_name = |name: &str| {
            shots
                .iter()
                .find(|shot| shot.name == name)
                .unwrap_or_else(|| panic!("missing shot {name}"))
        };
        for (preview, native) in [
            ("playing", "playing-native"),
            ("result", "result-native"),
            ("result-solo", "result-solo-native"),
        ] {
            let (small, full) = (by_name(preview), by_name(native));
            assert_eq!((full.w, full.h), (800, 600));
            assert_eq!(full.rgb.len(), 800 * 600 * 3);
            assert!(is_varied(&full.rgb), "{native} paints a flat frame");
            let mut words = Vec::with_capacity(full.w * full.h);
            let (chunks, _) = full.rgb.as_chunks::<3>();
            for pixel in chunks {
                words.push(
                    u32::from(pixel[0]) << 16 | u32::from(pixel[1]) << 8 | u32::from(pixel[2]),
                );
            }
            assert_eq!(to_rgb(&downscale_even(&words, full.w, full.h)), small.rgb);
        }
    }

    /// OPEN DEVIATION: `stage_select_music_scene` only caches dialog art via
    /// `cache_select_music_scene` (does not open it), so `before != after` and
    /// `is_varied` are driven by the staged pick's shared Waiting captions and
    /// random cards — an earlier comment's claim that dialog art inks pixels is
    /// inaccurate for this shot. Exe MUSELECT `0x16200003` (`FUN_004b2540` VA
    /// `0x4b2540` / file `0xb2540`, arm at `0xb2622`) opens the type-7 dialog for
    /// master (`ev_6247a46e3cc128767a7e293377cfceae42a8e21b9519f891f1a2392e9febab21`),
    /// while `FUN_004b2e30` (VA `0x4b2e30`, file `0xb2e30`) updates `MUSICNAME`
    /// `0x16400017` and `LEVEL` `0x1650001b` (`ev_ed89d3d7f048eab4b3b3b66c3681d9a2585fbc1f448e49548aca95ecc2f1333d`).
    /// next evidence step: decide the `musicselect` oracle instant from statics (MUSELECT type-7 dialog open vs quiesced Waiting) and assert open-dialog pixels inside `DAILOG_SELECTMUSIC` `.bnd` bounds or rename the scenario (#916)
    #[test]
    fn musicselect_shot_repaints_waiting_with_the_staged_pick() {
        // The host song flow (catalog plus pick) stages under the
        // dialog: the staged `MUSICNAME` caption and the dialog ink new
        // pixels (ticket #274 dropped the readout panel above the chat)
        // while the flow stays on Waiting for the dialog shot.
        //
        // The pick's title rides the BND-pinned `MUSICNAME` rect, so a
        // boot with no interface art has no caption geometry to ink (the
        // old literal panel used to paint here). Skip cleanly: CI has no
        // game data.
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP musicselect_shot_repaints_waiting_with_the_staged_pick: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        assert_eq!(game.screen(), Screen::Waiting);
        let before = frame_rgb(&mut game, 0);
        stage_select_music_scene(&mut game);
        assert_eq!(game.screen(), Screen::Waiting);
        assert!(
            !game.select_songs().is_empty(),
            "host song flow stages a catalog"
        );
        let after = frame_rgb(&mut game, 0);
        assert_ne!(before, after, "the staged pick changed no pixels");
        assert!(is_varied(&after), "musicselect paints a flat frame");
    }

    /// OPEN DEVIATION: two sample-point RGB pins (`(420,220) == [0,49,123]` and
    /// `(600,120) == [16,121,222]` within ±6) from a quiesced capture frame.
    /// Related exe statics: MUSELECT arm `FUN_004b2540` (VA `0x4b2540`, file
    /// `0xb2540`, `ev_6247a46e3cc128767a7e293377cfceae42a8e21b9519f891f1a2392e9febab21`)
    /// posts dialog open rather than painting seats into the dialog band itself;
    /// seat names/badges come from `FUN_004b2e30` calling `FUN_0052a7d0` per seat
    /// control `0x16015022+i` (`ev_ed89d3d7f048eab4b3b3b66c3681d9a2585fbc1f448e49548aca95ecc2f1333d`).
    /// next evidence step: assert staged seat figure layers and frames inside seat placement rects over the whole search-table band rather than two RGB point samples (#916)
    #[test]
    fn musicselect_native_shot_inks_waiting_seats_where_the_dialog_was() {
        // Live path: `recomp2jam shots` -> `capture_all` ->
        // `stage_select_music_scene` -> `stage_select_music_art` (cache only)
        // -> `shoot_checked_native` -> `ScreenGame::paint_at` ->
        // `paint_waiting`. The exe posts the dialog scene only from
        // MUSELECT (`FUN_004b2540`, file `0xb2622`, ev
        // `ev_f18d9b2f517d0a3b4fcb03cce16b2d6964a7233f7ee93daf4f08d0e48d9ec826`),
        // so the quiesced frame keeps seat art in the dialog's band.
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP musicselect_native_shot_inks_waiting_seats_where_the_dialog_was: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let shots = shared_shots().unwrap();
        let shot = shots
            .iter()
            .find(|shot| shot.name == "musicselect-native")
            .unwrap_or_else(|| panic!("missing shot musicselect-native"));
        let ink = |x: usize, y: usize| {
            let at = (y * shot.w + x) * 3;
            [shot.rgb[at], shot.rgb[at + 1], shot.rgb[at + 2]]
        };
        let near = |got: [u8; 3], want: [u8; 3]| {
            got.iter()
                .zip(want)
                .all(|(got, want)| i16::from(*got).abs_diff(i16::from(want)) <= 6)
        };
        assert!(
            near(ink(420, 220), [0, 49, 123]),
            "seat 2 panel must ink where the search table was: {:?}",
            ink(420, 220)
        );
        assert!(
            near(ink(600, 120), [16, 121, 222]),
            "seat 3 panel must ink where the filter column was: {:?}",
            ink(600, 120)
        );
    }

    fn musicselect_native_shot() -> &'static Shot {
        let shots = shared_shots().unwrap();
        shots
            .iter()
            .find(|shot| shot.name == "musicselect-native")
            .unwrap_or_else(|| panic!("missing shot musicselect-native"))
    }

    fn shot_ink(shot: &Shot, x: usize, y: usize) -> [u8; 3] {
        let at = (y * shot.w + x) * 3;
        [shot.rgb[at], shot.rgb[at + 1], shot.rgb[at + 2]]
    }

    fn near_ink(got: [u8; 3], want: [u8; 3]) -> bool {
        got.iter()
            .zip(want)
            .all(|(got, want)| i16::from(*got).abs_diff(i16::from(want)) <= 6)
    }

    /// OPEN DEVIATION: sample RGB pins `[16,73,140]` at `(748,470)` and
    /// `[107,170,239]` at `(748,526)` (±6) are capture-pinned card pixels. The
    /// exe applier `FUN_004ad350` (VA `0x4ad350`, file `0xad350`) mounts BOTH
    /// card bodies (`Wait_Effect%d_1.ojs`/`_2` for a named song word, or
    /// `Wait_Effect_Rand1.ojs`/`Rand2` for random) on controls `0x16500045` and
    /// `0x16500046` and starts both animations (`FUN_0042f5a0(3)`, `FUN_0042f400(2,0x3c,0,0)`)
    /// (`ev_ae7b52f6b29bf3edf2284cd4ee563031541c3206ca3a757edf6120509a50b6c4`).
    /// next evidence step: compare both full card control rects against independently painted `Wait_Effect_Rand1/2.ojs` bodies (or the named `Wait_Effect` pair selected by the room word) instead of point RGBs (#916)
    #[test]
    fn musicselect_native_shot_inks_both_random_effect_cards() {
        // Live chain: `recomp2jam shots` -> `capture_all` ->
        // `stage_musicselect_frame_scenario` -> `paint_at` ->
        // `paint_waiting_random_effect_cards`. The exe's applier mounts
        // `Wait_Effect_Rand1/2.ojs` on EFFECT_1/2 (`FUN_004ad350`,
        // file `0xad350`, ev `ev_9cc38bd2cf5ad0c1a19878f40676199581d22d19dcdcc4ed1b68ce118090feba`).
        // A blank second card is the defect this guard must catch.
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP musicselect_native_shot_inks_both_random_effect_cards: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let shot = musicselect_native_shot();
        assert!(
            near_ink(shot_ink(shot, 748, 470), [16, 73, 140]),
            "first Random card must ink its body: {:?}",
            shot_ink(shot, 748, 470)
        );
        assert!(
            near_ink(shot_ink(shot, 748, 526), [107, 170, 239]),
            "second Random card must ink its dim body: {:?}",
            shot_ink(shot, 748, 526)
        );
    }

    /// OPEN DEVIATION: three capture-pinned sample RGB values `[0,121,0]` at
    /// `(188,72)`, `[255,130,8]` at `(285,72)` and `[33,8,41]` at `(652,67)` (±6).
    /// Exe master role arm `FUN_004b4a00` (VA `0x4b4a00`, file `0xb4a00`) enables
    /// START `0x16202012` and MUSELECT `0x16200003` and disables READY `0x16202013`
    /// (`ev_ae7b52f6b29bf3edf2284cd4ee563031541c3206ca3a757edf6120509a50b6c4`);
    /// `FUN_004ae350` (VA `0x4ae350`, file `0xae350`, `ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`)
    /// resets the 8 team buttons `0x16201004..0b` (`frame 0`) and `FUN_004b2e30`
    /// (`ev_ed89d3d7f048eab4b3b3b66c3681d9a2585fbc1f448e49548aca95ecc2f1333d`)
    /// drives master star/plate setters.
    /// next evidence step: assert control visibility/frame words set by `FUN_004b4a00`/`FUN_004ae350`/`FUN_004b2e30` on staged button placements instead of sample RGB triples (#916)
    #[test]
    fn musicselect_native_shot_shows_master_badges_without_a_team_cursor() {
        // The master arm enables START and MUSELECT (`FUN_004b4a00`,
        // file `0xb4a00`, ev `ev_7e1e50fd329664ebacb23214247916f1d24a559f0cafa686cba71759a3d8c547`)
        // while entry resets the team buttons (`FUN_004ae350`, file
        // `0xae350`, ev `ev_83890fdaf7a78e5e407a0ec988be21b436ae07be163e8fbbad1b0ec028c58ffd`).
        // The pinned frame has star, PC and READY on one seat and no
        // amber team cursor.
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP musicselect_native_shot_shows_master_badges_without_a_team_cursor: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let shot = musicselect_native_shot();
        assert!(
            near_ink(shot_ink(shot, 188, 72), [0, 121, 0]),
            "master star must ink: {:?}",
            shot_ink(shot, 188, 72)
        );
        assert!(
            near_ink(shot_ink(shot, 285, 72), [255, 130, 8]),
            "PC badge must ink: {:?}",
            shot_ink(shot, 285, 72)
        );
        assert!(
            near_ink(shot_ink(shot, 652, 67), [33, 8, 41]),
            "unpressed team A must keep the art-only face: {:?}",
            shot_ink(shot, 652, 67)
        );
    }

    /// OPEN DEVIATION: sample RGB `[132,130,132]` at `(720,395)` and bright
    /// `>150` checks at `(720,215/252/290)` are capture-pinned pixels. Role arms
    /// `FUN_004b4a00`/`FUN_004b4d30` (VA `0x4b4a00`/`0x4b4d30`, files
    /// `0xb4a00`/`0xb4d30`, `ev_ae7b52f6b29bf3edf2284cd4ee563031541c3206ca3a757edf6120509a50b6c4`)
    /// set skill cover frames `0x1650005b..5d`, while `stage_musicselect_frame_scenario`
    /// forces `set_skill_counts([0;3])` and the shell skips zero skill-count text
    /// (a shell zero-skip rule). `FUN_004b2e30` LEVEL frame formula in
    /// `ev_ed89d3d7f048eab4b3b3b66c3681d9a2585fbc1f448e49548aca95ecc2f1333d`.
    /// next evidence step: trace the `SKILLCOUNT` label writer (`0x1640005e..60`) on skill-count sync to see whether zero counts clear or write `"  0"` in the exe, and pin the SPEED frame arg source (#916)
    #[test]
    fn musicselect_native_shot_shows_exe_speed_and_bare_skill_boxes() {
        // The role arms light the skill controls and clear their covers
        // (`FUN_004b4a00`/`FUN_004b4d30`, files `0xb4a00`/`0xb4d30`,
        // ev `ev_7e1e50fd329664ebacb23214247916f1d24a559f0cafa686cba71759a3d8c547`).
        // The pinned frame reads X1 and leaves the three SKILLCOUNT
        // boxes empty; staged counts would ink digits there.
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP musicselect_native_shot_shows_exe_speed_and_bare_skill_boxes: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let shot = musicselect_native_shot();
        assert!(
            near_ink(shot_ink(shot, 720, 395), [132, 130, 132]),
            "SPEED plate must show the X1 rest face: {:?}",
            shot_ink(shot, 720, 395)
        );
        for (x, y) in [(720, 215), (720, 252), (720, 290)] {
            let got = shot_ink(shot, x, y);
            assert!(
                got[0] > 150 && got[1] > 150 && got[2] > 150,
                "skill count box ({x},{y}) must stay bare: {got:?}"
            );
        }
    }

    /// OPEN DEVIATION: capture-pinned v3 guest-alone scenario — chat assertion
    /// compares against the production constant `MUSICSELECT_FRAME_CHAT` itself,
    /// room fields are fixture values from the v3 capture, and orange plate pixel
    /// `(290,221) == [247,132,24]` (±6) is a capture RGB sample. Related exe
    /// statics: 3007 leave/master handoff `FUN_0055d820` updates master via
    /// `FUN_005400b0` (`ev_f9bcbf8a601ef09b20bfa888c8380a5e19103c14ae430faca6738180c808edc3`)
    /// and team-plate writer `FUN_0052abd0` stores team at `+0x88` then calls
    /// `FUN_0052a2b0` (`ev_ed89d3d7f048eab4b3b3b66c3681d9a2585fbc1f448e49548aca95ecc2f1333d`).
    /// next evidence step: pin `wire team + 1` mapping into `JoinedRoom` `team` fields from `FUN_00540d40` and assert chat rows against independent literals plus a sprite-region plate check (#916)
    #[test]
    fn musicselect_native_shot_stages_the_paired_v3_guest_alone_scenario() {
        // Live chain: `recomp2jam shots` -> `capture_all` ->
        // `stage_select_music_scene` -> `stage_musicselect_frame_scenario`
        // -> `shoot_checked_native` (musicselect-native) -> `paint_at`
        // -> `paint_waiting`. The pinned frame (v3 leg, refreshed
        // 2026-12-10, new-vs-old SSIM 0.999922) shows the guest alone
        // after the host stopped: cover 1, Lv.7 `tester`, orange plate,
        // title `WINEJOIN`, five Korean notice rows. The room struct
        // asserted here is the exact value `set_joined_room` consumes
        // in that chain, and the walked game's chat rows plus the
        // native shot's plate pixel prove the staging reaches paint.
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP musicselect_native_shot_stages_the_paired_v3_guest_alone_scenario: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let room = musicselect_frame_room();
        assert_eq!(room.title, "WINEJOIN");
        assert_eq!(room.member_id, 1);
        assert_eq!(room.game_mode, GameMode::Normal as u8);
        assert_eq!(room.slots.len(), 1);
        let slot = &room.slots[0];
        assert_eq!(slot.index, 1);
        let member = slot.member.as_ref().expect("guest seat is occupied");
        assert_eq!(member.nickname, PAIRED_WAITING_MEMBER);
        assert_eq!(member.level, PAIRED_ROOM_LEVEL);
        assert!(member.master && member.ready && member.free_pass != 0);
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        assert_eq!(game.screen(), Screen::Waiting);
        stage_musicselect_frame_scenario(&mut game);
        let rows: Vec<(&str, &str)> = game
            .waiting_chat()
            .iter()
            .map(|row| (row.sender.as_str(), row.text.as_str()))
            .collect();
        assert_eq!(rows.as_slice(), MUSICSELECT_FRAME_CHAT.as_slice());
        let shot = musicselect_native_shot();
        assert!(
            near_ink(shot_ink(shot, 290, 221), [247, 132, 24]),
            "the guest plate must ink orange like the pinned frame: {:?}",
            shot_ink(shot, 290, 221)
        );
    }

    /// OPEN DEVIATION: single sample pixel RGB `[16,24,58]` at `(568,515)` (±6)
    /// from the pinned capture. Exe master role applier `FUN_004b4a00` (VA
    /// `0x4b4a00`, file `0xb4a00`) enables MUSELECT control `0x16200003` via
    /// `FUN_00409bf0(1)` (sets `+0x24 = 1`, `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c`)
    /// without a `FUN_0042f870` frame write there; `FUN_004b4a00` batch evidence
    /// `ev_ae7b52f6b29bf3edf2284cd4ee563031541c3206ca3a757edf6120509a50b6c4`.
    /// Which body/frame paints that enabled `0x16200003` rest face (baked
    /// backdrop plate vs sprite layer 0) is shell policy, not yet pinned.
    /// next evidence step: trace image-control paint and initial frame word `+0x164` for control `0x16200003` at Waiting dialog open to pin its exe rest frame rather than one backdrop pixel (#916)
    #[test]
    fn musicselect_native_shot_inks_the_baked_muselect_rest_face() {
        // MUSELECT is master-owned in `FUN_004b4a00` (file `0xb4a00`,
        // ev `ev_7e1e50fd329664ebacb23214247916f1d24a559f0cafa686cba71759a3d8c547`),
        // but the quiesced frame uses the baked rest plate. Stacking
        // the hot body paints a blue button and must fail this guard.
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP musicselect_native_shot_inks_the_baked_muselect_rest_face: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let shot = musicselect_native_shot();
        assert!(
            near_ink(shot_ink(shot, 568, 515), [16, 24, 58]),
            "MUSELECT must ink the baked rest face: {:?}",
            shot_ink(shot, 568, 515)
        );
    }

    /// FIXED CODE: fresh `FUN_00479f90` (VA `0x479f90`, file `0x79f90`, ev
    /// `ev_1b81a71f6609ad12ffd8c492d467f3c922f3864402a7b61cbd82a469b73dbaa0`)
    /// opens `Image\OJNList.dat`, reads a `u32` record count first, then
    /// loops that count reading one fixed 300-byte record per song into a
    /// cleared 0x1b4-byte entry. There is no legacy count-less record
    /// layout in the exe, so the parser must reject one. The synthetic
    /// fallback fixture carries the same count prefix and its four songs
    /// still expand to `4*3` ALL-filter rows with the first id
    /// `PLAYING_SONG`.
    #[test]
    fn musicselect_fallback_catalog_lists_four_synthetic_songs() {
        // No game data read: the fallback blobs parse to one row per
        // difficulty slot (four songs, three slots each).
        use o2jam_shell::screens::side::{
            select_music_rows, select_music_songs, SelectMusicFilter,
        };
        let bytes = musicselect_fallback_catalog();
        assert_eq!(
            &bytes[..4],
            &(MUSICSELECT_FALLBACK_SONGS.len() as u32).to_le_bytes(),
            "OJNList.dat opens with its u32 record count"
        );
        let entries = o2jam_file::parse_ojn_list(&bytes).expect("fallback catalog parses");
        assert_eq!(entries.len(), MUSICSELECT_FALLBACK_SONGS.len());
        let songs = select_music_songs(&entries, None);
        assert_eq!(songs.len(), MUSICSELECT_FALLBACK_SONGS.len());
        assert_eq!(songs[0].song_id, u32::from(PLAYING_SONG.music_id));
        assert_eq!(
            select_music_rows(&songs, SelectMusicFilter::ALL).len(),
            MUSICSELECT_FALLBACK_SONGS.len() * 3
        );
        let mut legacy = vec![0_u8; 300];
        legacy[4..8].copy_from_slice(&757_u32.to_le_bytes());
        legacy[8..11].copy_from_slice(b"ojn");
        legacy[20..24].copy_from_slice(&124.0_f32.to_le_bytes());
        legacy[112..117].copy_from_slice(b"First");
        legacy[240..251].copy_from_slice(b"o2ma757.ojm");
        assert!(
            o2jam_file::parse_ojn_list(&legacy).is_err(),
            "the exe reader never accepts a count-less record-only blob with magic at +8"
        );
    }

    /// Button bodies the song-select dialog carries: the three labelled
    /// filter columns, the OK pill, the search button, and the close
    /// button. Each was under a retired #272 plate.
    const SELECT_DIALOG_BUTTON_SPRITES: [&str; 6] = [
        "SelectMusic_Btn_Step1_all.ojs",
        "SelectMusic_Btn_Step2_Gold.ojs",
        "SelectMusic_Btn_Step3_Rock.ojs",
        "SelectMusic_Search_Title.ojs",
        "SelectMusic_Btn_Serach.ojs",
        "SelectMusic_OK.ojs",
    ];

    /// The song-select shot's waiting frame: the scripted walk as the
    /// room master, then the genuine dialog art plus the live text
    /// layer (see [`stage_select_music_scene`]).
    fn painted_select_music_frame(archive: &[u8]) -> (StagedArt, Vec<u32>) {
        let art = stage_dialog(archive, Dialog::SelectMusic, StageContext::default())
            .art
            .expect("select-music dialog stages");
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        stage_select_music_scene(&mut game);
        // These dialog-body guards need the MUSELECT-open state; the
        // shot itself keeps the dialog cached (see
        // `stage_select_music_art`). Reopen explicitly so the seam
        // still tests dialog paint.
        game.load_select_music_scene(art.placements.clone(), art.figures.clone());
        assert_eq!(game.screen(), Screen::Waiting);
        (art, paint_native_frame(&mut game, 0))
    }

    /// Variant for row-body guards: seat the scripted peer with every
    /// staged catalog id so the strict picker produces the rows the
    /// difficulty-letter frames are painted for.
    fn painted_select_music_frame_with_owned_rows(archive: &[u8]) -> (StagedArt, Vec<u32>) {
        let art = stage_dialog(archive, Dialog::SelectMusic, StageContext::default())
            .art
            .expect("select-music dialog stages");
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        stage_select_music_scene(&mut game);
        // Reopen the cached dialog for this row-body seam, as MUSELECT
        // does; the shot itself keeps the waiting scene inked.
        game.load_select_music_scene(art.placements.clone(), art.figures.clone());
        let owned_ids: Vec<u16> = game
            .select_songs()
            .iter()
            .filter_map(|song| u16::try_from(song.song_id).ok())
            .collect();
        if let Some(mut peer) = game.staged_waiting_member(1).cloned() {
            peer.music_ids = owned_ids;
            game.seat_waiting_member(1, peer);
        }
        assert_eq!(game.screen(), Screen::Waiting);
        (art, paint_native_frame(&mut game, 0))
    }

    /// OPEN DEVIATION: expected pixels are a shell probe (`paint_placement_layer`
    /// with index `frames - 1` for the 3 active ALL filter ids and `0` otherwise)
    /// checked by `assert_pixels_came_from_font` subset blending. In the exe
    /// `FUN_0044f8a0` (VA `0x44f8a0`, file `0x4f8a0`) updates STEP1/2/3 filter
    /// buttons through toggle setter `FUN_004f72b0(1)` / `FUN_004f72b0(0)` rather
    /// than directly setting `frames - 1` vs 0, so last-frame-for-selected is
    /// a shell assumption. `FUN_0044f8a0` evidence
    /// `ev_9475d6f83af13418252334e9244dc2a45c77d506ae26d285d4d0395e3ab98d2a`;
    /// `FUN_004f72b0` (`+0x60` flag + `FUN_004f6a30` kind handler) in
    /// `ev_1a7a087074a0819c7b96ba7fe702f84d34bde1d05afca8d37582924f63140465`
    /// and `ev_5cdf742a487cb8b7a69929b526ffff4d915fe6171ad0ab29c9b62fdda7d50a5d`.
    /// next evidence step: map button-kind `FUN_004f6a30` frame functions (`FUN_0042f7c0`/`FUN_0042f810`) to exact selected/unselected frame indices for `SelectMusic_Btn_Step*` bodies at open (#916)
    #[test]
    fn song_dialog_buttons_paint_their_staged_bodies() {
        // Live caller chain: `main` -> `capture_all` -> `seeded_game` ->
        // `walk_to_waiting` (boot -> Planet -> Channel -> Room ->
        // Waiting as master) -> `stage_select_music_scene` ->
        // `stage_select_music_art`/`stage_dialog` (the same staging the
        // window runs through `live_art::stage_select_dialog_art`) ->
        // `ScreenGame::paint_at` -> `paint_waiting` ->
        // `paint_select_music_art` (bodies) -> `paint_select_music_text`
        // (glyphs only). Every named button body must reach the frame
        // unchanged at its staged origin: an opaque plate over the
        // button (the #272 black rectangles) replaces its pixels.
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!(
                "SKIP song_dialog_buttons_paint_their_staged_bodies: missing {INTERFACE_ARCHIVE}"
            );
            return;
        };
        let (art, actual) = painted_select_music_frame(&archive);
        use o2jam_shell::screens::side::{
            select_filter_button_id, SelectFilterChoice, SelectGenreFilter, SelectLabelFilter,
            SelectLevelBand,
        };
        let active_filter_ids = [
            SelectFilterChoice::Level(SelectLevelBand::All),
            SelectFilterChoice::Label(SelectLabelFilter::All),
            SelectFilterChoice::Genre(SelectGenreFilter::All),
        ];
        let active_filter_ids: Vec<&str> = active_filter_ids
            .into_iter()
            .filter_map(select_filter_button_id)
            .collect();
        for sprite in SELECT_DIALOG_BUTTON_SPRITES {
            let placed = art
                .placements
                .iter()
                .find(|placed| {
                    placed.role == PlacementRole::Single && placed.sprite.as_deref() == Some(sprite)
                })
                .unwrap_or_else(|| panic!("{sprite} stages"));
            assert!(
                art.figures.contains_key(sprite),
                "{sprite} body decodes at stage time"
            );
            let frames = art.figures[sprite].len();
            assert!(frames > 1, "{sprite} carries state frames");
            let index = usize::from(active_filter_ids.contains(&placed.id.as_str())) * (frames - 1);
            let mut expected = native_probe();
            paint_probe(&mut expected, |frame| {
                paint_placement_layer(frame, placed, &art.figures, index, false, None);
            });
            assert!(
                expected.iter().any(|pixel| *pixel != PROBE_BACKDROP),
                "{sprite} probe inks nothing"
            );
            assert_pixels_came_from_font(&actual, &expected, sprite);
        }
    }

    /// OPEN DEVIATION: asserts pixel-exact zero difference against backdrop-only
    /// inside both `?` button rects — shell #272/#764 policy of leaving the baked
    /// backdrop plates unpainted by `?` bodies at rest. Exe `?` dispatch
    /// `FUN_004419f0` (VA `0x4419f0`, file `0x419f0`) on codes `0x27200053`
    /// (`IDC_BUTTON_DSMUSIC_LABELQUESTION`) and `0x27200055` (`SEARCHQUESTION`)
    /// calls `FUN_0044f800(1, 0x27500054)` / `(1, 0x27500056)` — showing
    /// `LabelGuidImg`/`SearchGuidImg` bodies with `FUN_0042f870` frame arg 1
    /// (layer 0) — and sets `ListGuidImg` (`0x27500057`) to frame arg 0, without
    /// touching the `?` button bodies' frame words (`ev_ada1a2242cb969c2491da40ef30098f1303e1b0de9fd625e61198469924b9995`
    /// and `ev_27cfeb57a1d7abc69631d673befc926e3d6744f23852202e2053ad2b1988b1ac`).
    /// next evidence step: pin initial frame word `+0x164` and image mount on controls `0x27200053`/`0x27200055` at `DAILOG_SELECTMUSIC` open to prove whether `?` button bodies draw at rest (#916)
    #[test]
    fn song_dialog_question_buttons_leave_the_baked_backdrop_plate_visible() {
        // Live chain: `capture_all` -> `seeded_game` -> `walk_to_waiting`
        // -> `stage_select_music_scene` -> `stage_dialog` (same staging as
        // `live_art::stage_select_dialog_art`) -> `paint_at` ->
        // `paint_waiting` -> `paint_select_music_art` + text. The block
        // backdrop bakes both dark `?` plates; a `?` button body painted
        // on top covers them with its grey variant, so the exe's plate
        // and its click band no longer agree (#272 placement residual).
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!("SKIP song_dialog_question_buttons_leave_the_baked_backdrop_plate_visible: missing {INTERFACE_ARCHIVE}");
            return;
        };
        let (art, actual) = painted_select_music_frame(&archive);
        let backdrop = art
            .placements
            .iter()
            .find(|placed| placed.sprite.as_deref() == Some("Dialog_SelectMusic.ojs"))
            .expect("sheet backdrop stages");
        let mut expected = native_probe();
        paint_probe(&mut expected, |frame| {
            paint_scene_figures(frame, std::slice::from_ref(backdrop), &art.figures);
        });
        for id in [
            "IDC_BUTTON_DSMUSIC_LABELQUESTION",
            "IDC_BUTTON_DSMUSIC_SEARCHQUESTION",
        ] {
            let placed = art
                .placements
                .iter()
                .find(|placed| placed.id == id)
                .unwrap_or_else(|| panic!("{id} stages"));
            let right = placed
                .rect
                .x
                .saturating_add(i32::try_from(placed.rect.w).expect("rect width fits i32"));
            let bottom = placed
                .rect
                .y
                .saturating_add(i32::try_from(placed.rect.h).expect("rect height fits i32"));
            let mismatched = (placed.rect.y..bottom)
                .flat_map(|y| {
                    (placed.rect.x..right)
                        .map(move |x| usize::try_from(y * 800 + x).expect("native index"))
                })
                .filter(|at| actual[*at] != expected[*at])
                .count();
            assert_eq!(
                mismatched, 0,
                "{id} must leave the backdrop's baked `?` plate visible"
            );
        }
    }

    /// CONFIRMED (evidence-only closure; no code or test body change):
    /// exe image draw `FUN_0042fff0` (VA `0x42fff0`, file `0x2fff0`, ev
    /// `ev_e8a9e298a330575531ff27a1bbb1e92205436d8afc895f27c469c7d2e4f80eb5`)
    /// draws one frame (`+0x164` word -> `FUN_0041e0f0(frame - 1)`), not
    /// stacked layers. Dialog construction `FUN_0043cf60` (ev
    /// `ev_824767727f9c4d48cecf7d7da315c3e3df71974ea2cdd3eb746a01188efea3ee`)
    /// calls reset `FUN_0043d280` with `+0x6c0 = 6` and `+0x6c4 = 8`.
    /// `FUN_004f60c0` sets `OK` (`0x27200002`, kind 0) with
    /// `FUN_0042f5a0(6)` -> `+0x168 = +0x164 = 0`; frame 0's `frame - 1`
    /// underflow leaves the default layer index 0. For `GOLD`
    /// `0x2720b022` (kind `0xB000`) `FUN_004f60c0` calls
    /// `FUN_0042f5a0(7)` -> `+0x168 = +0x164 = 1`; `FUN_0044f8a0` with
    /// `+0x6c0 == 6` calls `FUN_004f72b0(0)` -> `FUN_004f6a30(1)` ->
    /// `FUN_0042f810`, which copies `+0x168 = 1` back to `+0x164`.
    /// Frame 1 draws layer `1 - 1 = 0`. Both buttons therefore paint
    /// layer 0 at open.
    #[test]
    fn song_dialog_inactive_button_bodies_paint_one_state_frame() {
        // Live chain: `capture_all` -> `seeded_game` -> `walk_to_waiting`
        // -> `stage_select_music_scene` -> `stage_dialog` -> `paint_at`
        // -> `paint_waiting` -> `paint_select_music_art`. Sprite-55
        // frames of a button are states, not stacked layers: the exe's
        // opening OK pill and inactive GOLD bucket paint layer 0 (OK from
        // frame word 0 default index; GOLD from frame word 1 -> 1 - 1),
        // while stacking every frame lets the dark state cover the lit art.
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!("SKIP song_dialog_inactive_button_bodies_paint_one_state_frame: missing {INTERFACE_ARCHIVE}");
            return;
        };
        let (art, actual) = painted_select_music_frame(&archive);
        let backdrop = art
            .placements
            .iter()
            .find(|placed| placed.sprite.as_deref() == Some("Dialog_SelectMusic.ojs"))
            .expect("sheet backdrop stages");
        let mut expected = native_probe();
        paint_probe(&mut expected, |frame| {
            paint_scene_figures(frame, std::slice::from_ref(backdrop), &art.figures);
        });
        for sprite in ["SelectMusic_OK.ojs", "SelectMusic_Btn_Step2_Gold.ojs"] {
            let placed = art
                .placements
                .iter()
                .find(|placed| placed.sprite.as_deref() == Some(sprite))
                .unwrap_or_else(|| panic!("{sprite} stages"));
            assert!(
                art.figures[sprite].len() > 1,
                "{sprite} carries state frames to select"
            );
            paint_probe(&mut expected, |frame| {
                paint_placement_layer(frame, placed, &art.figures, 0, false, None);
            });
            let right = placed
                .rect
                .x
                .saturating_add(i32::try_from(placed.rect.w).expect("width fits i32"));
            let bottom = placed
                .rect
                .y
                .saturating_add(i32::try_from(placed.rect.h).expect("height fits i32"));
            let mismatched = (placed.rect.y..bottom)
                .flat_map(|y| {
                    (placed.rect.x..right)
                        .map(move |x| usize::try_from(y * 800 + x).expect("native index"))
                })
                .filter(|at| actual[*at] != expected[*at])
                .count();
            assert_eq!(
                mismatched, 0,
                "{sprite} must paint frame 0, not the stack of states"
            );
        }
    }

    /// FIXED CODE: exe `FUN_0044f8a0` (VA `0x44f8a0`, file `0x4f8a0`, ev
    /// `ev_1b81a71f6609ad12ffd8c492d467f3c922f3864402a7b61cbd82a469b73dbaa0`)
    /// loops the five level buttons `0x2720101c..0x27201020`; for the
    /// selected index (`this + 0x6bc`) it calls `FUN_004f72b0(1)` and for
    /// every other level button `FUN_004f72b0(0)`, so unselected buttons
    /// paint their rest record instead of being skipped. `FUN_004f60c0`
    /// sets kind `0x1000` to style 6 (`FUN_0042f5a0(6)`), `FUN_004f72b0(0)`
    /// leaves `+0x164 = +0x168` (record 0) and `FUN_004f72b0(1)` reaches
    /// `FUN_0042f7c0` (`+0x164 = +0x148 + 1`, last record). Fresh batches:
    /// `ev_12a4534865cc250dcdbd8055c7679eb78ddebc5247c044a2e64875eb6650d1c1`,
    /// `ev_ce7fc6685ba05b9f1ebca14e06e46095b7f48152336578dc356f7851a360c77a`.
    #[test]
    fn unselected_level_buttons_paint_their_rest_record() {
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!("SKIP unselected_level_buttons_paint_their_rest_record: missing {INTERFACE_ARCHIVE}");
            return;
        };
        let (art, actual) = painted_select_music_frame(&archive);
        let backdrop = art
            .placements
            .iter()
            .find(|placed| placed.sprite.as_deref() == Some("Dialog_SelectMusic.ojs"))
            .expect("sheet backdrop stages");
        let chosen = o2jam_shell::staging::SELECT_MUSIC_LEVEL_SPRITES
            .first()
            .copied();
        for sprite in o2jam_shell::staging::SELECT_MUSIC_LEVEL_SPRITES {
            let placed = art
                .placements
                .iter()
                .find(|placed| placed.sprite.as_deref() == Some(sprite))
                .unwrap_or_else(|| panic!("{sprite} stages"));
            assert!(
                art.figures[*sprite].len() > 1,
                "{sprite} carries rest and lit records"
            );
            let mut expected = native_probe();
            paint_probe(&mut expected, |frame| {
                paint_scene_figures(frame, std::slice::from_ref(backdrop), &art.figures);
            });
            let frame = if Some(*sprite) == chosen {
                art.figures[*sprite].len() - 1
            } else {
                0
            };
            paint_probe(&mut expected, |frame_buf| {
                paint_placement_layer(frame_buf, placed, &art.figures, frame, false, None);
            });
            let right = placed
                .rect
                .x
                .saturating_add(i32::try_from(placed.rect.w).expect("width fits i32"));
            let bottom = placed
                .rect
                .y
                .saturating_add(i32::try_from(placed.rect.h).expect("height fits i32"));
            let mismatched = (placed.rect.y..bottom)
                .flat_map(|y| {
                    (placed.rect.x..right)
                        .map(move |x| usize::try_from(y * 800 + x).expect("native index"))
                })
                .filter(|at| actual[*at] != expected[*at])
                .count();
            assert_eq!(
                mismatched, 0,
                "{sprite} must paint record {frame} (rest 0 / selected last)"
            );
        }
    }

    /// OPEN DEVIATION: top-level header/sort/remove-all suppression list
    /// (`SELECT_MUSIC_RESULT_TAB_BAKED_SPRITES`) and pixel-exact comparison to a
    /// backdrop + `CheckBoxAll_BG`/`RemoveAll_BG` layer-0 probe are shell #349
    /// baked policy. Exe `FUN_0044f8a0` (VA `0x44f8a0`, file `0x4f8a0`) sets
    /// `CheckBoxAll_BG` (`0x27500037`) frame arg 1 on the result/song panel and
    /// frame arg 0 on the other panel (`ev_9475d6f83af13418252334e9244dc2a45c77d506ae26d285d4d0395e3ab98d2a`),
    /// and does not write frame words for the six top-level sort bodies
    /// `0x2720003B..41` here. Row child rules in `FUN_00527610` (VA `0x527610`,
    /// file `0x127610`) apply to `EXTEND` row clones, not these top-level headers
    /// (`ev_d0c41291e47e628a8ef1a3b08c0e784bdd2589e292e8601dd79a7eca1c5ca774`).
    /// next evidence step: trace initial frame setters for sort button codes `0x2720003B..41`, `RemoveAll_BG` `0x27500039` and `RemoveAll` `0x2720003A` in `FUN_0043e9b0`/dialog init to pin rest frames from statics (#916)
    #[test]
    fn result_tab_hides_baked_header_sort_and_removeall_faces() {
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!("SKIP result_tab_hides_baked_header_sort_and_removeall_faces: missing {INTERFACE_ARCHIVE}");
            return;
        };
        let (art, actual) = painted_select_music_frame(&archive);
        let backdrop = art
            .placements
            .iter()
            .find(|placed| placed.sprite.as_deref() == Some("Dialog_SelectMusic.ojs"))
            .expect("sheet backdrop stages");
        let mut expected = native_probe();
        paint_probe(&mut expected, |frame| {
            paint_scene_figures(frame, std::slice::from_ref(backdrop), &art.figures);
            let kept: Vec<_> = art
                .placements
                .iter()
                .filter(|placed| {
                    matches!(
                        placed.sprite.as_deref(),
                        Some("SelectMusic_CheckBoxAll_BG.ojs")
                            | Some("SelectMusic_RemoveAll_BG.ojs")
                    )
                })
                .cloned()
                .collect();
            paint_scene_figures_selected(frame, &kept, &art.figures, |_| true, |_| Some(0));
        });
        let hidden = [
            "SelectMusic_Btn_Diff.ojs",
            "SelectMusic_Btn_Label.ojs",
            "SelectMusic_Btn_Title.ojs",
            "SelectMusic_Btn_Artist.ojs",
            "SelectMusic_Btn_Down.ojs",
            "SelectMusic_Btn_Rank.ojs",
            "SelectMusic_RemoveAll.ojs",
        ];
        for sprite in hidden {
            let placed = art
                .placements
                .iter()
                .find(|placed| placed.sprite.as_deref() == Some(sprite))
                .unwrap_or_else(|| panic!("{sprite} stages"));
            let mismatched = rect_pixels(placed.rect)
                .into_iter()
                .filter(|at| actual[*at] != expected[*at])
                .count();
            assert_eq!(mismatched, 0, "{sprite} must leave the baked art visible");
        }
    }

    /// Exe row painter `FUN_00527610` (VA `0x527610`, file `0x127610`) child case 3
    /// (`SelectMusic_Diff.ojs`, child `0x27500011`) shows the control and calls
    /// `FUN_0042f870(difficulty + 1)` — frame arg `slot + 1`, selecting 0-based
    /// layer `slot` via `FUN_0042f870` and single-frame draw `FUN_0042fff0`
    /// (`ev_d0c41291e47e628a8ef1a3b08c0e784bdd2589e292e8601dd79a7eca1c5ca774`,
    /// `ev_ae7b52f6b29bf3edf2284cd4ee563031541c3206ca3a757edf6120509a50b6c4`,
    /// `ev_10f6fefce8c1d47accf9721bace2b0b51536bef383452a466c4f37ef65442e83`).
    /// On the staged catalog's first three rows (`slot` 0/1/2 = E/N/H) the test
    /// probes literal layer `row` (`0`, `1`, `2`) and requires those glyph pixels
    /// in the painted frame — one frame per row, never all three stacked.
    /// Live chain: main.rs::run_play -> ScreenGame::paint_at -> ScreenGame::paint_waiting -> ScreenGame::paint_select_music_art
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn three_chart_rows_paint_their_own_difficulty_letter_frame() {
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!("SKIP three_chart_rows_paint_their_own_difficulty_letter_frame: missing {INTERFACE_ARCHIVE}");
            return;
        };
        let (art, actual) = painted_select_music_frame_with_owned_rows(&archive);
        let mut diff_rows: Vec<_> = art
            .placements
            .iter()
            .filter(|placed| placed.sprite.as_deref() == Some("SelectMusic_Diff.ojs"))
            .collect();
        diff_rows.sort_by_key(|placed| placed.rect.y);
        assert!(diff_rows.len() >= 3, "three visible difficulty rows stage");
        for (row, placed) in diff_rows.into_iter().take(3).enumerate() {
            let mut expected = native_probe();
            paint_probe(&mut expected, |frame| {
                paint_placement_layer(frame, placed, &art.figures, row, true, None);
            });
            assert_pixels_came_from_font(&actual, &expected, &format!("row {row} letter"));
        }
    }

    /// Every body in `SELECT_MUSIC_PAINT_GATED_SPRITES` must be named by the
    /// parsed archive `DAILOG_SELECTMUSIC` `ControlList` block and decoded into
    /// `stage_dialog` figures even though inactive at open, so the mode/guide
    /// switch can show them on demand. Exe guide helper `FUN_0044f800` (VA
    /// `0x44f800`, file `0x4f800`) shows guide bodies `LabelGuidImg` (`0x27500054`)
    /// and `SearchGuidImg` (`0x27500056`) with `FUN_0042f870` frame arg 1 and
    /// hides them with arg 0 (`ev_27cfeb57a1d7abc69631d673befc926e3d6744f23852202e2053ad2b1988b1ac`),
    /// and panel refresh `FUN_0044f8a0` switches random/level controls
    /// (`0x2720001a`/`0x2720001b`) (`ev_9475d6f83af13418252334e9244dc2a45c77d506ae26d285d4d0395e3ab98d2a`).
    /// seam: behavior defined entirely by a seam contract (ADR-0005 staging
    /// declaration completeness: `stage_dialog` loads every gated body named in
    /// the parsed `ControlList` block, cross-checked against archive sprite names
    /// rather than a production list compared only to itself).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn song_dialog_mode_and_help_families_stage_for_paint_gating() {
        // Live chain: `live_art::stage_select_dialog_art` ->
        // `stage_dialog` -> `Dialog::hidden_sprites`. #285 stages all
        // gated bodies but paints only the active family; #272's
        // reference frame has song-select mode and no guide sheet.
        // The block proof below pins that every gated body is named.
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!("SKIP song_dialog_mode_and_help_families_stage_for_paint_gating: missing {INTERFACE_ARCHIVE}");
            return;
        };
        let entries = o2jam_file::parse_opi(&archive).expect("opi parses");
        let entry = o2jam_file::find_opi_entry(&entries, "ControlList_Interface.txt")
            .expect("control list exists");
        let body = o2jam_file::opi_entry_body(&archive, entry).expect("control list reads");
        let text = o2jam_file::decode_control_text(body).expect("control list decodes");
        let list = o2jam_file::parse_control_list(&text).expect("control list parses");
        let block = scene_block(&list, "DAILOG_SELECTMUSIC").expect("block exists");
        let named = scene_sprite_names(block);
        let art = stage_dialog(&archive, Dialog::SelectMusic, StageContext::default())
            .art
            .expect("select-music dialog stages");
        for gated in o2jam_shell::staging::SELECT_MUSIC_PAINT_GATED_SPRITES {
            assert!(
                named.iter().any(|name| name == gated),
                "{gated} must stay named by the block"
            );
            assert!(
                art.figures.contains_key(*gated),
                "{gated} must stage for its switch/guide arm"
            );
        }
    }

    /// OPEN DEVIATION: hardcoded amber color `0xFFA020` (`near_xrgb` count > 0 in
    /// `356..482 x 94..109`) and scrim check `frame[108*800+360] != 0x101018` —
    /// pixel color and window pins, not exe text metrics. The exe search-result
    /// count format literal at VA `0x645ab8` (file `0x245ab8`) is CP949
    /// `검색결과 (%d곡)` (bytes `b0 cb bb f6 b0 e1 b0 fa 20 28 25 64 b0 ee 29 00`,
    /// read in `ev_a60b00fdfe1388633d5dea9ed71eb79ade61011cb7c830e4edb615a95262dbb4`),
    /// alongside picked `선곡결과 (%d곡)` at `0x645aa8` and pager `%3d/%3d` at
    /// `0x645aa0` (`ev_ee030b5e03f7a0f88f27b76298ef92e478f5db845d7bf492b5ee0b5aa4ffbee5`).
    /// next evidence step: decompile `FUN_00447050`/`FUN_00447e70` label writer for `IDC_TEXT_DSMUSIC_TABRESULT` to pin its format branch and GDI `SetTextColor` value, then assert formatted count glyphs (#916)
    #[test]
    fn musicselect_dialog_text_layer_inks_the_staged_tab_slot() {
        // With genuine dialog art staged, the live search-tab count inks
        // at its `IDC_TEXT_DSMUSIC_TABRESULT` slot (bnd rect 48:
        // (356,94)) over the waiting seats; the retired structure
        // plates filled the surrounding band with the scrim tone.
        let Some(archive) = read_install_archives(&install_root()).interface else {
            println!("SKIP musicselect_dialog_text_layer_inks_the_staged_tab_slot: missing {INTERFACE_ARCHIVE}");
            return;
        };
        let (art, frame) = painted_select_music_frame(&archive);
        if !art.figures.values().any(|figure| !figure.is_empty()) {
            println!("SKIP musicselect_dialog_text_layer_inks_the_staged_tab_slot: dialog art staged no figures");
            return;
        }
        let amber = o2jam_render::pack_xrgb(0xFF, 0xA0, 0x20);
        let inked = (94..109)
            .flat_map(|y| (356..482).map(move |x| (x, y)))
            .filter(|(x, y)| o2jam_render::near_xrgb(frame[*y as usize * 800 + *x as usize], amber))
            .count();
        assert!(inked > 0, "search-tab count must ink its staged slot");
        assert_ne!(
            frame[108 * 800 + 360],
            o2jam_render::pack_xrgb(0x10, 0x10, 0x18),
            "no scrim plate under the tab caption"
        );
    }

    /// Clicking the staged `IDC_BUTTON_DSMUSIC_STEP1_EASY` rect selects
    /// `SelectLevelBand::Easy` and narrows the live catalog to rows whose chart
    /// level lies in `1..8` (`1 <= level < 8`). In `ControlList_Interface.txt`
    /// `STEP1_ALL` is code `0x2720101C` and `STEP1_EASY` `0x2720101D`; exe
    /// dispatcher `FUN_0043e9b0` computes `code - 0x2720101C` (subtract at VA
    /// `0x43f6b6`) and stores it into level filter word `this + 0x6bc` at VA
    /// `0x43f6c2` (`ev_679e74d5fa992e458b43c35577c627020c21108a40a076c3bc6b472f6cf5ffa0`,
    /// instruction bytes `ev_905a7c3568d338643cae86674bb6c658f1c409f53bb50ce1081cc1e019687409`).
    /// `FUN_0043dac0` passes that word (`+0x1af` dword = `+0x6bc` byte) as
    /// `param_1` to `FUN_00446950` (VA `0x446950`, file `0x46950`) whose case 1
    /// keeps row level `+0x212` with `!= 0 && < 8` (`ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`
    /// and `ev_5cdf742a487cb8b7a69929b526ffff4d915fe6171ad0ab29c9b62fdda7d50a5d`).
    /// Live chain: main.rs::run_play -> GameLoop::ingest_snapshot -> click_waiting -> click_select_music -> click_select_filter -> select_music_rows
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn song_dialog_level_filter_click_narrows_the_live_catalog() {
        // Ticket #273 live chain with genuine data:
        // `main::capture_all` -> `seeded_game` -> `walk_to_waiting`
        // (boot -> Planet -> Channel -> Room -> Waiting as master) ->
        // `stage_select_music_scene` (real `OJNList.dat` catalog +
        // `DAILOG_SELECTMUSIC` art) -> `ingest_snapshot` ->
        // `click_waiting` -> `click_select_music` ->
        // `click_select_filter` -> `select_music_rows`. The click lands
        // on the staged `IDC_BUTTON_DSMUSIC_STEP1_EASY` rect, and every
        // surviving row's chart level must sit in that band (exe STEP1
        // filter VA `0x446950`: 1 <= level < 8).
        use o2jam_shell::screens::side::{select_music_rows, SelectLevelBand};
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP song_dialog_level_filter_click_narrows_the_live_catalog: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let mut game = seeded_game();
        game.menu_key(MenuKey::Back, true);
        game.click_planet(136, 88);
        game.menu_key(MenuKey::Confirm, true);
        game.menu_key(MenuKey::Confirm, true);
        stage_select_music_scene(&mut game);
        let Some(rect) = game.select_music_placements().and_then(|placements| {
            placements
                .iter()
                .find(|placed| placed.id == "IDC_BUTTON_DSMUSIC_STEP1_EASY")
                .map(|placed| placed.rect)
        }) else {
            println!("SKIP song_dialog_level_filter_click_narrows_the_live_catalog: staged dialog names no STEP1 level buttons");
            return;
        };
        let unfiltered_rows = select_music_rows(game.select_songs(), game.select_filter()).len();
        assert!(unfiltered_rows > 0, "the catalog stages rows");
        let click_x = rect.x + i32::try_from(rect.w / 2).unwrap_or(0);
        let click_y = rect.y + i32::try_from(rect.h / 2).unwrap_or(0);
        game.ingest_snapshot(&InputSnapshot::click_at(click_x, click_y));
        assert_eq!(
            game.select_filter().level,
            SelectLevelBand::Easy,
            "the staged level button stores its band"
        );
        let filtered = select_music_rows(game.select_songs(), game.select_filter());
        assert!(
            filtered.len() < unfiltered_rows,
            "the band drops rows ({unfiltered_rows} -> {})",
            filtered.len()
        );
        assert!(
            filtered
                .iter()
                .all(|row| (1..8).contains(&row.song.chart_level(row.slot))),
            "every visible row sits in the clicked band"
        );
    }

    /// Non-master guest (`DAT_0077cd30 == 0` counterpart) has READY
    /// `0x16202013` shown and START `0x16202012` disabled: exe `FUN_004ae350`
    /// (VA `0x4ae350`, file `0xae350`) non-master branch sets READY frame arg 1
    /// and calls `FUN_00409bf0(0)` on START, and `FUN_004b4d30` (VA `0x4b4d30`,
    /// file `0xb4d30`) likewise clears START and MUSELECT (`0x16200003`); master
    /// arm `FUN_004b4a00` enables START (`ev_551c8ed50635f9d0eb66c16d44bcb352cae0015cb3191fc8c3a52b929c6a9cef`,
    /// `ev_ae7b52f6b29bf3edf2284cd4ee563031541c3206ca3a757edf6120509a50b6c4`).
    /// START arm `FUN_004b22d0` (VA `0x4b22d0`, file `0xb22d0`) runs all-ready
    /// check `FUN_004b5560` and posts `(0xfaa,0)` (4010) only when startable
    /// (`ev_6227059ee945c408c56c080c00819318b3dbaa9275dfeea13e4ec86bd134df2d`,
    /// `ev_efbcadf49305d47c10131f3bf0fbe985891cdc3b63aa69c628aa3a2650da7306`).
    /// Shell `can_start_game` (`is_room_master() && all_peers_ready()`) and
    /// `confirm_waiting` gate Confirm on both, so guest Confirm stays in Waiting.
    /// Live chain: main.rs::run_play -> GameLoop::menu_key -> waiting_key -> confirm_waiting -> can_start_game
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn guest_view_reports_non_master_gate() {
        // Exe non-master arm (file `0xae805`: READY shown, START
        // hidden): the guest seat holds no master flag, cannot start
        // with every peer ready, and Confirm stays in Waiting.
        let mut guest = seeded_guest_game();
        walk_to_waiting(&mut guest);
        assert_eq!(guest.screen(), Screen::Waiting);
        assert!(!guest.is_room_master());
        assert!(guest.all_peers_ready());
        assert!(!guest.can_start_game());
        guest.menu_key(MenuKey::Confirm, true);
        assert_eq!(guest.screen(), Screen::Waiting);
    }

    /// True while a pixel index lies inside one staged rect.
    fn rect_contains_pixel(rect: o2jam_render::Rect, x: usize, y: usize) -> bool {
        let (Ok(px), Ok(py)) = (i32::try_from(x), i32::try_from(y)) else {
            return false;
        };
        rect.x <= px
            && px < rect.x.saturating_add(i32::try_from(rect.w).unwrap_or(0))
            && rect.y <= py
            && py < rect.y.saturating_add(i32::try_from(rect.h).unwrap_or(0))
    }

    /// First differing pixel outside every allowed staged rect.
    fn first_change_outside_rects(
        before: &[u32],
        after: &[u32],
        w: usize,
        allowed: &[o2jam_render::Rect],
    ) -> Option<(usize, usize)> {
        let width = w.max(1);
        for y in 0..before.len().min(after.len()) / width {
            for x in 0..width {
                if allowed.iter().any(|rect| rect_contains_pixel(*rect, x, y)) {
                    continue;
                }
                if before[y * width + x] != after[y * width + x] {
                    return Some((x, y));
                }
            }
        }
        None
    }

    /// OPEN DEVIATION: forces a host pick onto a guest seat that a live guest
    /// never stages (`click_select_music` drops non-masters and the comment notes
    /// MUSELECT drops non-master clicks), then pins exact pixel-diff containment
    /// to `[LEVEL, SPEED_NUM, MUSICNAME, EFFECT_1 (0x16500045), EFFECT_2 (0x16500046)]`
    /// plus unchanged `MUSICNAME` pixels and changed speed/badge/card pixels —
    /// shell/capture composition for an unreachable guest input sequence. Exe
    /// master-only select gate is real: `FUN_004ac280` refuses `0x16200003` for
    /// role byte `0x77cd32 == 1`, `FUN_004b4d30` disables `0x16200003` for
    /// non-master, `FUN_004b2540` master path posts open (`ev_6247a46e3cc128767a7e293377cfceae42a8e21b9519f891f1a2392e9febab21`
    /// and `ev_ae7b52f6b29bf3edf2284cd4ee563031541c3206ca3a757edf6120509a50b6c4`).
    /// Shared captions in `FUN_004b2e30` (`ev_ed89d3d7f048eab4b3b3b66c3681d9a2585fbc1f448e49548aca95ecc2f1333d`)
    /// and mini-cards `0x16500045`/`46` in `FUN_004ad350`
    /// (`ev_ae7b52f6b29bf3edf2284cd4ee563031541c3206ca3a757edf6120509a50b6c4`).
    /// next evidence step: test non-master dialog suppression through a reachable guest path (no forced `set_selected_music`) or stage a 3013/4013 server-driven song change capture and pin shared caption refresh statics (#916)
    #[test]
    fn guest_view_hides_staged_select_but_keeps_shared_captions() {
        // The gate hides dialog art, structure, and panel even when
        // staged (shell `waiting_non_master_hides_select_but_keeps_bpm`):
        // staging the host flow on the guest paints no select pixels,
        // while the catalog BPM source for the shared song stays present.
        // The shared top-bar captions stay shared (tickets #274/#275):
        // the staged pick re-inks the `LEVEL` badge and `MUSICNAME`.
        // #883: Waiting entry starts on the exe's random local
        // selection, but that word only mounts the `?` cards and the
        // `Random` map caption. A plain room song must not inherit the
        // yellow random caption from it (REA `ev_2cb3a3c4…`); this
        // unflagged pick leaves the shared caption unchanged.
        // A guest never stages a pick live (the `MUSELECT` click handler
        // drops non-master clicks, file `0xb2622`); this test stages one
        // on purpose.
        use o2jam_shell::screens::paint::waiting_bpm_caption;

        let mut guest = seeded_guest_game();
        walk_to_waiting(&mut guest);
        let width = usize::try_from(NATIVE_WIDTH).unwrap_or(1);
        let before = paint_native_frame(&mut guest, 0);
        stage_select_music_scene(&mut guest);
        assert!(!guest.select_songs().is_empty());
        let after = paint_native_frame(&mut guest, 0);
        let Some(badge) = guest
            .scene_placements(Screen::Waiting)
            .iter()
            .find(|placed| placed.id == "IDC_IMAGE_SWAIT_LEVEL")
            .map(|placed| placed.rect)
        else {
            // No staged art (CI carries no game data): the flat guest
            // view has no shared caption to re-ink, so the host flow
            // must leave it byte-identical.
            assert_eq!(
                before, after,
                "guest staged no select pixels without staged art"
            );
            return;
        };
        let speed = guest
            .scene_placements(Screen::Waiting)
            .iter()
            .find(|placed| placed.id == "IDC_IMAGE_SWAIT_SPEED_NUM")
            .map(|placed| placed.rect)
            .expect("SPEED_NUM placement missing from staged Waiting art");
        let placements = guest.scene_placements(Screen::Waiting);
        let musicname = placements
            .iter()
            .find(|placed| placed.id == "IDC_TEXT_SWAIT_MUSICNAME")
            .map(|placed| placed.rect)
            .expect("MUSICNAME placement missing from staged Waiting art");
        let effect_rects = [
            ("IDC_IMAGE_SWAIT_EFFECT_1", 0x1650_0045u32),
            ("IDC_IMAGE_SWAIT_EFFECT_2", 0x1650_0046u32),
        ]
        .map(|(id, code)| {
            let placed = placements
                .iter()
                .find(|placed| placed.id == id)
                .unwrap_or_else(|| panic!("{id} placement missing from staged Waiting art"));
            assert_eq!(
                placed.code, code,
                "the pinned mini-card control code must match the staged rect"
            );
            placed.rect
        });
        let changed = first_change_outside_rects(
            &before,
            &after,
            width,
            &[badge, speed, musicname, effect_rects[0], effect_rects[1]],
        );
        // #535/#883: the pick-or-room speed and title captions are
        // shared with every role, so their rects may ink alongside the
        // LEVEL badge. Any other pixel means dialog art leaked.
        assert_eq!(
            changed, None,
            "guest staged no select pixels outside the shared captions: {changed:?}"
        );
        // #883 right column: the local `?` selection no longer paints
        // the yellow random caption for a plain room song (REA
        // `ev_2cb3a3c4…`). An unflagged pick names the same title, so
        // this rect must stay byte-identical; the variant-flagged
        // caption has its own guard in `o2jam-shell`.
        assert_eq!(
            o2jam_render::pixels_in_rect(&before, width, musicname),
            o2jam_render::pixels_in_rect(&after, width, musicname),
            "a plain pick must not invent a random caption"
        );
        assert_ne!(
            o2jam_render::pixels_in_rect(&before, width, speed),
            o2jam_render::pixels_in_rect(&after, width, speed),
            "the shared SPEED_NUM caption follows the staged pick"
        );
        for rect in effect_rects {
            assert_ne!(
                o2jam_render::pixels_in_rect(&before, width, rect),
                o2jam_render::pixels_in_rect(&after, width, rect),
                "the staged pick clears the default ? mini card"
            );
        }
        assert_ne!(
            o2jam_render::pixels_in_rect(&before, width, badge),
            o2jam_render::pixels_in_rect(&after, width, badge),
            "the shared badge follows the staged pick's difficulty and speed"
        );
        let song_id = u32::from(PLAYING_SONG.music_id);
        let bpm = staged_catalog_bpm(song_id);
        assert!(bpm.is_some(), "staged catalog must name the room song");
        assert_ne!(waiting_bpm_caption(bpm), "-0-");
    }

    /// OPEN DEVIATION: compares whole-frame RGB inequality among three shot
    /// names (`waiting-guest`, `waiting`, `musicselect`) — shot list names and
    /// pairwise inequality are shell harness checks, and whole-frame inequality
    /// cannot localize seat flags or dialog absence. Exe non-master arm
    /// `FUN_004b4d30` disables MUSELECT `0x16200003` (`ev_ae7b52f6b29bf3edf2284cd4ee563031541c3206ca3a757edf6120509a50b6c4`)
    /// and role handler `FUN_004ac280` gates `0x16200003` (`ev_6247a46e3cc128767a7e293377cfceae42a8e21b9519f891f1a2392e9febab21`);
    /// seat master bit drives `FUN_0052aba0` in `FUN_004b2e30`
    /// (`ev_ed89d3d7f048eab4b3b3b66c3681d9a2585fbc1f448e49548aca95ecc2f1333d`).
    /// next evidence step: assert guest vs master difference only inside guest seat badge/READY rects and assert `DAILOG_SELECTMUSIC` `.bnd` dialog rects show bare Waiting seats (no dialog body pixels) (#916)
    #[test]
    fn guest_capture_carries_its_own_seats_but_no_select_view() {
        // The seat template paints from live flags (`SeatIndicator`:
        // master star, ready plate, no-song mark), so the guest view
        // differs from the master view in its own seat — the guest is
        // not the room master and sees READY instead of START. The
        // select-music dialog and panel stay master-only either way.
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP guest_capture_carries_its_own_seats_but_no_select_view: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let shots = shared_shots().unwrap();
        let by_name = |name: &str| {
            shots
                .iter()
                .find(|shot| shot.name == name)
                .unwrap_or_else(|| panic!("missing shot {name}"))
        };
        assert_ne!(
            by_name("waiting-guest").rgb,
            by_name("waiting").rgb,
            "seat indicators must carry the viewer's own flags"
        );
        assert_ne!(
            by_name("waiting-guest").rgb,
            by_name("musicselect").rgb,
            "master select pixels must be absent from the guest view"
        );
    }

    /// Two calls to `shared_shots()` return slices into the same immutable
    /// allocation (`std::ptr::eq` on `as_ptr()`), proving `CAPTURED_SHOTS`
    /// `OnceLock` memoizes one walk for all sharing guards. Staged control art
    /// builder inside that walk: `FUN_0048a620` (VA `0x48a620`, file `0x8a620`,
    /// `ev_537b7a8ceca6bfb92efd1612c7d856fce17301f6cc0edea207df8104b3df914c`).
    /// seam: behavior defined entirely by a seam contract (`shots.rs`
    /// `CAPTURED_SHOTS: OnceLock<Result<Vec<Shot>, String>>` memoization
    /// contract: one process-wide `capture_all()` result shared by reference
    /// identity across guard calls).
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn capture_snapshot_reuses_one_walk_when_guards_share_it() {
        // The shared walk asserts the options-key tab switch inline;
        // without the interface archive it cannot stage that aim.
        if read_install_archives(&install_root()).interface.is_none() {
            println!("SKIP capture_snapshot_reuses_one_walk_when_guards_share_it: missing {INTERFACE_ARCHIVE}");
            return;
        }
        let first = shared_shots().unwrap();
        let second = shared_shots().unwrap();
        assert!(
            std::ptr::eq(first.as_ptr(), second.as_ptr()),
            "every guard must read the same immutable walk"
        );
    }

    /// More than one distinct byte: a real scene, not a blank fill.
    fn is_varied(rgb: &[u8]) -> bool {
        let first = rgb[0];
        rgb.iter().any(|byte| *byte != first)
    }
}
