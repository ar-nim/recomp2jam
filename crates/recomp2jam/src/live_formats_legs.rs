//! Tier 3 live legs for the file-format staging family (#1106).
//! Boot/gateway/paint helpers come from `crate::live_leg_support` (#926);
//! every leg skips cleanly when the installed archives are absent (CI
//! has no game data, #0a3ba).

#[cfg(test)]
mod live_formats_spec_leg_tests {
    use o2jam_file::data_root::install_root;
    use o2jam_shell::options::{WindowCursorStage, WindowCursorSurface};
    use o2jam_shell::screens::paint::{
        window_cursor_arm, SceneArt, WindowCursorArm, WINDOW_CURSOR_SPRITE,
    };
    use o2jam_shell::staging::read_install_archives;
    use o2jam_shell::Screen;

    use crate::live_leg_support::*;

    /// Exe statics: the cursor control lazy-load guard `FUN_00432020`
    /// (VA `0x432020` / file `0x32020`) calls `FUN_00432090` only when
    /// word `+0x24` is 0 and the stored handle at `+0x20` is still null,
    /// then reuses that stored handle. `FUN_00432090` (VA `0x432090`)
    /// loads `Window_Cursor.ojs` through `FUN_00479900` and stores the
    /// handle at `+0x20`. The headless `WindowCursorStage` owns only the
    /// one-load surface and `window_cursor_arm` selects the staged
    /// sprite over the shell amber stand-in once staged (OS cursor
    /// handle and live pointer pixels stay outside this contract).
    /// Evidence: ev_724dfe4c43aa94deef26b0a8f8c005f79959a07b49a9d5d7b2b830749d6b507c,
    /// ev_551650c6013f30e500319549f1a826ee55e7827dab0771f533b64ea4c0d90804.
    /// Archives absent -> skip cleanly.
    /// Live chain: main.rs::run_play -> connect::connect_and_login_with_transport
    /// -> OnlineSession::stage_live_art -> first pointer use ->
    /// WindowCursorStage::stage_on_first_use -> window_cursor_arm.
    /// Verdict: CONFIRMED (pinned in ledger row; evidence and reachability above).
    #[test]
    fn live_window_cursor_stages_the_exe_sprite_on_first_use() {
        if !archives_present() {
            println!(
                "SKIP live_window_cursor_stages_the_exe_sprite_on_first_use: install-root absent"
            );
            return;
        }
        let gateway = spawn_live_leg_gateway(joined_room(0, true));
        let mut session = boot_live_leg(gateway.port, false);
        dismiss_splash(&mut session);

        let archive = read_install_archives(&install_root())
            .interface
            .expect("interface archive behind the guard");
        let figure = o2jam_shell::load_archive_sprite(&archive, WINDOW_CURSOR_SPRITE)
            .expect("the installed Window_Cursor.ojs decodes");
        let layer = figure.layer(0).expect("the sprite has one recorded body");
        let surface = WindowCursorSurface::from_dimensions(layer.image.w, layer.image.h)
            .expect("sprite dimensions fit the exe words");

        let mut stage = WindowCursorStage::default();
        assert_eq!(stage.load_attempts(), 0, "no staging before first use");
        assert_eq!(
            window_cursor_arm(&stage, &SceneArt::default()),
            WindowCursorArm::AmberStandIn,
            "the stand-in is the only arm before the first use"
        );
        assert_eq!(stage.stage_on_first_use(Some(surface)), Some(surface));

        let mut art = SceneArt::default();
        art.figures
            .insert(WINDOW_CURSOR_SPRITE.to_owned(), figure.clone());
        assert_eq!(
            window_cursor_arm(&stage, &art),
            WindowCursorArm::Sprite(&figure),
            "the first use mounts the installed exe sprite"
        );
        assert_eq!(stage.load_attempts(), 1, "no second load");
        assert_eq!(session.screen(), Screen::Planet);

        finish(session, gateway.server);
    }
}
