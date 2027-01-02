//! Planet options-dialog state and clicks behind one seam (#139).
//!
//! The dialog owns three staged tab sheets, the open tab, the persisted
//! settings, the install root its SAVE writes beside, and the lane armed
//! for a Key-tab rebind. `ScreenGame` keeps flow and modal ownership;
//! this module answers which button a click hit and what it changes.

use std::collections::HashMap;
use std::io;
use std::path::Path;

use super::super::paint::{
    dialog_origin, dialog_rect_hit, paint_dialog_scene_frames, FrameChoice, SceneArt,
};
use super::super::side::{
    PlanetOptionTab, OPTION_GAME_BLEND_NO, OPTION_GAME_BLEND_YES, OPTION_GAME_EFFECT_HIGH,
    OPTION_GAME_EFFECT_LOW, OPTION_GAME_EFFECT_NORMAL, OPTION_GAME_GUIDE_LONG,
    OPTION_GAME_GUIDE_MIDDLE, OPTION_GAME_GUIDE_NOUSE, OPTION_GAME_GUIDE_SHORT, OPTION_GAME_KEYSET,
    OPTION_GAME_LONGNOTE_NONE, OPTION_GAME_LONGNOTE_USED, OPTION_GAME_MODE_FULL,
    OPTION_GAME_MODE_WIN, OPTION_GAME_NOTETYPE1, OPTION_GAME_NOTETYPE2, OPTION_GAME_SOUNDSET,
    OPTION_KEY_3KEY_FIRST, OPTION_KEY_3KEY_MODE, OPTION_KEY_7KEY_MODE, OPTION_KEY_GAMESET,
    OPTION_KEY_LANE_FIRST, OPTION_KEY_SOUNDSET, OPTION_KEY_TEST, OPTION_SOUND_BG_EFFECT_DOWN,
    OPTION_SOUND_BG_EFFECT_UP, OPTION_SOUND_BG_MUSIC_DOWN, OPTION_SOUND_BG_MUSIC_UP,
    OPTION_SOUND_GAMESET, OPTION_SOUND_GAME_EFFECT_DOWN, OPTION_SOUND_GAME_EFFECT_UP,
    OPTION_SOUND_GAME_MUSIC_DOWN, OPTION_SOUND_GAME_MUSIC_UP, OPTION_SOUND_KEYSET,
    PLANET_OPTION_FIRST_TAB,
};
use super::ui_effect::UiEffectId;
use super::{options_key_labels::is_rebindable_dik, options_key_mode};
use crate::avatar::{anchor_in_frame, AvatarFigure, FigureLayer, ScenePlacement};
use crate::options::{dik_of_keycode, OptionSaveSection, OptionsSettings};
use o2jam_render::{blit_rgb555, Frame, Rgb555Image};

/// What one options click asks the game to do: close the modal, play one
/// pinned effect, and mount a new tab. Keeping all three in one result
/// stops the handler from guessing which branch produced the sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct OptionsClick {
    /// The EXIT (or 0x26200012 Sound apply) button was pressed.
    pub(super) close: bool,
    /// Effect cued by this branch, if the #718 map names one.
    pub(super) effect: Option<UiEffectId>,
    /// Tab mounted by this click. The Sound tab has a scene-music entry
    /// arm in the exe, so the game needs to know it opened.
    pub(super) switched_to: Option<PlanetOptionTab>,
    /// Control refused because key test is on (`FUN_004383d0`
    /// `+0x1c8 != 0`): the caller clears this pressed control's own
    /// `+0x60` latch, never its radio sibling (`FUN_004f72b0(0)`).
    pub(super) refused_code: Option<u32>,
    /// 3KEY/7KEY radio accepted: the caller clears the sibling's
    /// latch (`FUN_00433af0`).
    pub(super) radio_selected: Option<u32>,
}

/// Lane the Key sheet selects when it opens, switches mode or resets:
/// the exe's slot field is 1-based, so slot 1 is lane 0
/// (`FUN_004383d0` -> `FUN_00439780` / `FUN_00439000`).
const FIRST_SLOT_LANE: usize = 0;

/// The options modal as one state cluster: the tab sheets are keyed by
/// declaration order (Key, Sound, Game), and every click reads the open
/// tab's staged `.bnd` rects — never hardcoded geometry (owner rule
/// `f38f3`).
pub(super) struct OptionsDialog {
    art: [Option<SceneArt>; 3],
    tab: PlanetOptionTab,
    settings: OptionsSettings,
    /// Runtime copies of the Game-tab triplet (`Mode`,
    /// `LongnoteMode`, `BlendHalf`): the exe object words at
    /// `DAT_00768128 + 0xa34/+0xa38/+0xa3c`. Dialog edits change
    /// only [`Self::settings`] (the working words at dialog
    /// `+0x194/+0x198/+0x19c`); the runtime words take the
    /// working values solely in the SAVE arm (`FUN_0043ab00`,
    /// file `0xab00`): after the ini writes, the save copies the
    /// three working words into the runtime object. Seeded from
    /// the loaded profile at boot, so working and runtime agree
    /// until the first unsaved edit. Evidence
    /// `ev_1a0656ec224a913a24db79a0bac18c18325e0575fa3801faa2d183a748bcfd23`
    /// (exe SHA-256 `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`).
    runtime: RuntimeTriplet,
    root: Option<std::path::PathBuf>,
    rebind: Option<usize>,
}

/// The three Game-tab words the exe's SAVE copies from the dialog
/// working words into the runtime object (`+0xa34/+0xa38/+0xa3c`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RuntimeTriplet {
    /// Runtime `Mode` word (`+0xa34`).
    pub(super) mode: i32,
    /// Runtime `LongnoteMode` word (`+0xa38`).
    pub(super) longnote_mode: i32,
    /// Runtime `BlendHalf` word (`+0xa3c`).
    pub(super) blend_half: i32,
}

/// Read the runtime triplet out of one settings value.
const fn runtime_triplet_of(settings: &OptionsSettings) -> RuntimeTriplet {
    RuntimeTriplet {
        mode: settings.mode(),
        longnote_mode: settings.longnote_mode(),
        blend_half: settings.blend_half(),
    }
}

impl OptionsDialog {
    /// Fresh dialog on the exe-pinned opening tab, with default settings
    /// and no staged sheets or armed lane.
    pub(super) fn new() -> Self {
        let settings = OptionsSettings::default();
        let runtime = runtime_triplet_of(&settings);
        Self {
            art: [None, None, None],
            tab: PLANET_OPTION_FIRST_TAB,
            settings,
            runtime,
            root: None,
            rebind: None,
        }
    }

    /// Stage the sheet the dialog opens on.
    pub(super) fn stage_first_tab(
        &mut self,
        placements: Vec<ScenePlacement>,
        figures: HashMap<String, AvatarFigure>,
    ) {
        self.stage_tab(PLANET_OPTION_FIRST_TAB, placements, figures);
    }

    /// Stage one options-dialog tab sheet. The dialog paints the
    /// open tab's sheet when staged; tab switches flip between
    /// staged sheets, unstaged tabs keep the fallback title.
    /// Staging never moves the flow.
    pub(super) fn stage_tab(
        &mut self,
        tab: PlanetOptionTab,
        placements: Vec<ScenePlacement>,
        figures: HashMap<String, AvatarFigure>,
    ) {
        self.art[Self::tab_slot(tab)] = Some(SceneArt {
            placements,
            figures,
        });
    }

    /// Storage slot for one options tab (declaration order: Key,
    /// Sound, Game).
    const fn tab_slot(tab: PlanetOptionTab) -> usize {
        match tab {
            PlanetOptionTab::Key => 0,
            PlanetOptionTab::Sound => 1,
            PlanetOptionTab::Game => 2,
        }
    }

    /// Open options tab (the dialog paints this tab's staged sheet).
    pub(super) const fn tab(&self) -> PlanetOptionTab {
        self.tab
    }

    /// Sheet staged for the open tab, if any.
    pub(super) fn staged_art(&self) -> Option<&SceneArt> {
        self.art[Self::tab_slot(self.tab)].as_ref()
    }

    /// Switch the open options tab (the `KEYSET`/`SOUNDSET`/
    /// `GAMESET` buttons): flips the painted sheet and keeps the dialog
    /// open. The Key sheet keeps the slot the exe's `+0x194` field
    /// names; entering it selects the first slot the way the exe's
    /// 3KEY dispatch does (`FUN_004383d0` -> `FUN_00439780`).
    pub(super) fn switch_tab(&mut self, tab: PlanetOptionTab) {
        self.tab = tab;
        if tab == PlanetOptionTab::Key {
            // The Key sheet init dispatches the 3KEY command, which
            // loads the saved 3Key section into the input lanes
            // (`FUN_00438080` -> `FUN_00547d50`/`FUN_005454c0`).
            self.reset_key_sheet();
        }
    }

    /// Reset the Key-tab transient words a fresh `CDOption` constructor
    /// zeroes (`FUN_00437e80`, VA `0x437e80`): key-test `+0x1c8` = 0 and
    /// key-count mode `+0x1cc` = 0 (3K). Used when the modal closes;
    /// opening the Key sheet reloads the saved 3Key section too
    /// (`reset_key_sheet`).
    pub(super) fn reset_key_state(&mut self) {
        self.settings.set_key_test(false);
        self.settings.set_three_key(true);
        self.rebind = None;
    }

    /// Run the Key-sheet open init (`FUN_00438080`, VA `0x438080`):
    /// reset the key-test and mode words, reload the saved 3Key binds,
    /// and dispatch the 3KEY command, which selects slot 1
    /// (`FUN_004383d0(0x25201003)` -> `FUN_00439780`).
    pub(super) fn reset_key_sheet(&mut self) {
        self.settings.set_key_test(false);
        let root = self.root.clone();
        self.settings
            .reload_mode_bind_section(root.as_deref(), true);
        self.rebind = Some(FIRST_SLOT_LANE);
    }

    /// Options-dialog values (every tab's settings).
    pub(super) const fn settings(&self) -> &OptionsSettings {
        &self.settings
    }

    /// Mutable settings, for the session's boot-time profile edits and
    /// tests that stage a value before driving the dialog. Edits
    /// staged here are working words only: the runtime triplet
    /// still holds the loaded values until [`Self::save`] runs.
    pub(super) fn settings_mut(&mut self) -> &mut OptionsSettings {
        &mut self.settings
    }

    /// Runtime `Mode` word (`+0xa34`). The runtime triplet
    /// (`Mode`/`LongnoteMode`/`BlendHalf` at
    /// `DAT_00768128 + 0xa34/+0xa38/+0xa3c`) holds the values every
    /// non-dialog consumer reads; only [`Self::save`] refreshes
    /// them from the working words.
    pub(super) const fn runtime_mode(&self) -> i32 {
        self.runtime.mode
    }

    /// Runtime `LongnoteMode` word (`+0xa38`).
    pub(super) const fn runtime_longnote_mode(&self) -> i32 {
        self.runtime.longnote_mode
    }

    /// Runtime `BlendHalf` word (`+0xa3c`).
    pub(super) const fn runtime_blend_half(&self) -> i32 {
        self.runtime.blend_half
    }

    /// Lane armed for rebind by a Key-tab click (`None` idle).
    pub(super) const fn rebind_armed(&self) -> Option<usize> {
        self.rebind
    }

    /// Forget an armed rebind after a tab switch, EXIT, or Escape.
    pub(super) fn clear_rebind(&mut self) {
        self.rebind = None;
    }

    /// Write a mapped key into the bind tables, then advance the arm
    /// like the exe rebind handlers `0x438e80` / `0x4395e0`: the DIK
    /// lands at `+0x18a + armed`, and an unmapped key or invalid arm
    /// leaves both the tables and the arm alone. Both exe readers write
    /// ONE 7-byte array (`+0x18b`), so a 3-key bind also lands in the
    /// shared table that the lanes, the window key map and `option.ini`
    /// read; the 3-key table keeps its own default set until the
    /// mode-switch default load is ported (OPEN).
    pub(super) fn rebind_armed_lane(
        &mut self,
        lane: usize,
        code: winit::keyboard::KeyCode,
    ) -> bool {
        let is_three_key = self.settings.three_key();
        if self.rebind != Some(lane) || !options_key_mode::is_armable_lane(lane, is_three_key) {
            return false;
        }
        let Some(dik) = dik_of_keycode(code).filter(|dik| is_rebindable_dik(*dik, is_three_key))
        else {
            return false;
        };
        let written = if is_three_key {
            self.settings.set_three_key_dik(lane, dik)
        } else {
            self.settings.rebind_lane(lane, code)
        };
        if written {
            self.rebind = Some(options_key_mode::next_armed_lane(lane, is_three_key));
        }
        written
    }

    /// Load `option.ini` beside `install_root` at boot and remember
    /// the root for SAVE commits: a missing or unreadable file
    /// keeps the exe defaults (misses warn, never fail the scene).
    pub(super) fn load(&mut self, install_root: &Path) {
        self.settings = OptionsSettings::load_from_dir(install_root);
        self.runtime = runtime_triplet_of(&self.settings);
        self.root = Some(install_root.to_owned());
    }

    /// Persist the active tab's exe writer group beside the remembered
    /// install root (Key SAVE `0x25200016` -> `FUN_00547cf0`/
    /// `FUN_00547d10` writes `Key` or `3Key`; Sound SAVE `0x26200011` ->
    /// `FUN_0043b2b0` writes `Sound`; Game SAVE `0x2f20000e` ->
    /// `FUN_0043ab00` writes NOTE/MODE/LONGNOTEMODE/NoteScreen) and copy
    /// the Game-tab triplet into the runtime words (only the Game
    /// section copies runtime `+0xa34/+0xa38/+0xa3c`, `FUN_0043ab00`).
    /// Without a root the settings stay in memory with a warning — the
    /// scene never fails — and only a Game save still copies runtime.
    /// Exe validators `0x439170` / `0x4394c0` reject zero or duplicate
    /// active binds before any Key write; their message text stays
    /// OPEN. Game SAVE also writes the registry values `3DEffectLevel`/
    /// `3D_Mode` (`FUN_00415eb0` / `FUN_00415d90`); the port has no
    /// registry and keeps them in memory.
    ///
    /// # Errors
    ///
    /// `io::Error` when the binds are invalid or the profile write
    /// or rename fails.
    pub(super) fn save(&mut self) -> io::Result<()> {
        let section = match self.tab {
            PlanetOptionTab::Key => {
                if self.settings.three_key() {
                    OptionSaveSection::Key3
                } else {
                    OptionSaveSection::Key7
                }
            }
            PlanetOptionTab::Sound => OptionSaveSection::Sound,
            PlanetOptionTab::Game => OptionSaveSection::Game,
        };
        let copy_runtime = section == OptionSaveSection::Game;
        let write = match self.root.as_ref() {
            None => {
                tracing::warn!("options SAVE without an install root; settings stay in memory");
                Ok(())
            }
            Some(root) => {
                let valid = self.tab != PlanetOptionTab::Key || self.active_binds_are_valid();
                if valid {
                    self.settings.save_section_to_dir(root, section)
                } else {
                    Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "key binds must be nonzero and distinct",
                    ))
                }
            }
        };
        write?;
        // Exe SAVE tail `FUN_0043ab00` (Game SAVE only): the three
        // working words land in runtime `+0xa34/+0xa38/+0xa3c`. Sound
        // EXIT/switches (0x26200012/FUN_0043b2b0) and Key SAVE
        // (FUN_005437f0/FUN_00543510) do not touch runtime.
        if copy_runtime {
            self.runtime = runtime_triplet_of(&self.settings);
        }
        Ok(())
    }

    /// Exe SAVE rule: each active bind is nonzero and no two active
    /// binds match. Inactive 3K index 1 is ignored by `0x4394c0`.
    fn active_binds_are_valid(&self) -> bool {
        let is_three_key = self.settings.three_key();
        let binds = self.settings.lane_dik_for_mode(is_three_key);
        let active = options_key_mode::active_lane_indexes(is_three_key);
        active.iter().enumerate().all(|(position, &lane)| {
            binds[lane] != 0
                && !active[..position]
                    .iter()
                    .any(|&earlier| binds[earlier] == binds[lane])
        })
    }

    /// Staged hit for one options-dialog code on the open tab
    /// (`false` while the tab's sheet is unstaged — unstaged
    /// dialogs answer no button, Escape still closes them). The Key
    /// tab hides the inactive lane family through the same filter
    /// the painter uses, so hidden buttons cannot be armed.
    fn hit(&self, code: u32, x: i32, y: i32) -> bool {
        if self.tab == PlanetOptionTab::Key
            && !options_key_mode::is_visible(code, self.settings.three_key())
        {
            return false;
        }
        self.staged_art()
            .filter(|art| art.has_figures())
            .is_some_and(|art| dialog_rect_hit(&art.placements, code, x, y))
    }

    /// One click inside the open options tab: EXIT/SAVE/DEFAULT,
    /// tab switches, then the tab's value buttons. SAVE persists
    /// beside the install root and stays open; EXIT closes; a failed
    /// write warns and stays open (never fails the scene). The exits
    /// of all three sheets (`0x25200017`/`0x26200012`/`0x2f20000f`)
    /// call `FUN_00551870(2,0)` and cue id 2; tab switches re-enter
    /// the sheet's exit arm and cue the same slot 2; DEFAULT and SAVE
    /// stay silent.
    pub(super) fn click(&mut self, x: i32, y: i32) -> OptionsClick {
        let tab = self.tab;
        if self.hit(tab.exit_code(), x, y) {
            // Sound EXIT/apply `0x26200012` (`FUN_0043b2b0`) writes the
            // three current volume words through their setters before
            // closing; Key EXIT `0x25200017` and Game EXIT `0x2f20000f`
            // do not write profile keys.
            if tab == PlanetOptionTab::Sound {
                if let Err(source) = self.save() {
                    tracing::warn!(%source, "options Sound EXIT failed to commit; values stay in memory");
                }
            }
            self.clear_rebind();
            return OptionsClick {
                close: true,
                effect: Some(UiEffectId::SliderApply),
                ..OptionsClick::default()
            };
        }
        if self.hit(tab.save_code(), x, y) {
            if let Err(source) = self.save() {
                tracing::warn!(%source, "options SAVE failed; settings stay in memory");
            }
            self.clear_rebind();
            return OptionsClick::default();
        }
        if self.hit(tab.default_code(), x, y) {
            match tab {
                PlanetOptionTab::Key => {
                    self.settings.reset_binds();
                    // The exe's DEFAULT reapplies a default set through
                    // `FUN_00439000` / `FUN_00439780`, which select the
                    // first slot.
                    self.rebind = Some(FIRST_SLOT_LANE);
                }
                PlanetOptionTab::Sound => {
                    self.settings.reset_volumes();
                    self.clear_rebind();
                }
                PlanetOptionTab::Game => {
                    self.settings.reset_game();
                    self.clear_rebind();
                }
            }
            // Key DEFAULT (`0x25200015` -> `FUN_00547cf0` / `FUN_00547d10`)
            // writes the mode's defaults to Option.ini; Sound DEFAULT
            // (`0x26200010` -> `FUN_0043b2b0`) and Game DEFAULT
            // (`0x2f20000d` -> `FUN_0043ad20` + `FUN_0043ab00`) write
            // theirs too.
            if let Err(source) = self.save() {
                tracing::warn!(%source, "options DEFAULT failed to commit; values stay in memory");
            }
            return OptionsClick::default();
        }
        // Pinned #314 P4: while key test is checked, rebind cells and
        // sheet tabs refuse the click instead of acting. The exe
        // answers with an error cue; its id stays OPEN (next step:
        // capture one key-test-gated click's cue on the Wine rig).
        if self.settings.key_test() {
            if let Some(code) = self.key_test_gated_code(x, y) {
                return OptionsClick {
                    refused_code: Some(code),
                    ..OptionsClick::default()
                };
            }
        }
        for code in [
            OPTION_KEY_SOUNDSET,
            OPTION_KEY_GAMESET,
            OPTION_SOUND_KEYSET,
            OPTION_SOUND_GAMESET,
            OPTION_GAME_KEYSET,
            OPTION_GAME_SOUNDSET,
        ] {
            if self.hit(code, x, y) {
                if let Some(next) = tab.switch_tab(code) {
                    // Sound switches run the Sound EXIT/apply arm
                    // `0x26200012` (`FUN_0043b2b0`) first, committing
                    // the three volume words before the scene changes.
                    if tab == PlanetOptionTab::Sound {
                        if let Err(source) = self.save() {
                            tracing::warn!(%source, "options Sound switch failed to commit; values stay in memory");
                        }
                    }
                    self.switch_tab(next);
                    return OptionsClick {
                        effect: Some(UiEffectId::OptionTabSwitch),
                        switched_to: Some(next),
                        ..OptionsClick::default()
                    };
                }
                return OptionsClick::default();
            }
        }
        match tab {
            PlanetOptionTab::Key => {
                if let Some(code) = self.click_key_tab(x, y) {
                    return OptionsClick {
                        radio_selected: Some(code),
                        ..OptionsClick::default()
                    };
                }
            }
            PlanetOptionTab::Sound => self.click_sound_tab(x, y),
            PlanetOptionTab::Game => self.click_game_tab(x, y),
        }
        OptionsClick::default()
    }

    /// The control a key-test-gated click hits, if any: rebind cells,
    /// their mode selectors, and sheet tabs. The checkbox itself is
    /// never gated, so the player can uncheck it.
    fn key_test_gated_code(&self, x: i32, y: i32) -> Option<u32> {
        const GATED: [u32; 8] = [
            OPTION_KEY_SOUNDSET,
            OPTION_KEY_GAMESET,
            OPTION_SOUND_KEYSET,
            OPTION_SOUND_GAMESET,
            OPTION_GAME_KEYSET,
            OPTION_GAME_SOUNDSET,
            OPTION_KEY_3KEY_MODE,
            OPTION_KEY_7KEY_MODE,
        ];
        if let Some(code) = GATED.into_iter().find(|&code| self.hit(code, x, y)) {
            return Some(code);
        }
        if let Some(lane) = (0..7u32).find(|&lane| self.hit(OPTION_KEY_LANE_FIRST + lane, x, y)) {
            return Some(OPTION_KEY_LANE_FIRST + lane);
        }
        (0..4u32).find_map(|lane| {
            let armable = usize::try_from(lane)
                .is_ok_and(|index| options_key_mode::is_armable_lane(index, true));
            let code = OPTION_KEY_3KEY_FIRST + lane;
            (armable && self.hit(code, x, y)).then_some(code)
        })
    }

    /// Key-tab value buttons: `KEY1..KEY7` arm their lane for
    /// rebind (the next mapped key press sticks), `3KEY_1..4` arm
    /// the kept 3K lanes (index 1 is skipped at its duplicate rect),
    /// `3KEY`/`7KEY` select the key-count family, and `KEYTEST`
    /// flips its checkbox (selection-only, OPEN). Returns the accepted
    /// radio code when 3KEY/7KEY changed the family.
    fn click_key_tab(&mut self, x: i32, y: i32) -> Option<u32> {
        for lane in 0..7u32 {
            if self.hit(OPTION_KEY_LANE_FIRST + lane, x, y) {
                self.rebind = usize::try_from(lane).ok();
                return None;
            }
        }
        for lane in 0..4u32 {
            let armable = usize::try_from(lane)
                .is_ok_and(|index| options_key_mode::is_armable_lane(index, true));
            if armable && self.hit(OPTION_KEY_3KEY_FIRST + lane, x, y) {
                self.rebind = usize::try_from(lane).ok();
                return None;
            }
        }
        if self.hit(OPTION_KEY_3KEY_MODE, x, y) {
            let root = self.root.clone();
            self.settings
                .reload_mode_bind_section(root.as_deref(), true);
            self.rebind = Some(FIRST_SLOT_LANE);
            Some(OPTION_KEY_3KEY_MODE)
        } else if self.hit(OPTION_KEY_7KEY_MODE, x, y) {
            let root = self.root.clone();
            self.settings
                .reload_mode_bind_section(root.as_deref(), false);
            self.rebind = Some(FIRST_SLOT_LANE);
            Some(OPTION_KEY_7KEY_MODE)
        } else {
            if self.hit(OPTION_KEY_TEST, x, y) {
                let tested = self.settings.key_test();
                self.settings.set_key_test(!tested);
            }
            None
        }
    }

    /// Sound-tab slider buttons (`FUN_0043bf30`, VA `0x43bf30`, file
    /// `0x3bf30`, `ev_1569eab6…`): row 0 (`0x26200002/3`) moves
    /// `BGVolume` and `GameBGVolume`; row 1 (`0x26200004/5`) is the
    /// master over `NoteKeyVolume` and `NoteBGVolume`; row 2
    /// (`0x26200006/7`) is `NoteBGVolume` (51 floor, step 4); row 3
    /// (`0x26200008/9`) is `NoteKeyVolume` (0..=255, step 4).
    fn click_sound_tab(&mut self, x: i32, y: i32) {
        if self.hit(OPTION_SOUND_BG_MUSIC_DOWN, x, y) {
            self.settings.step_bgm_music(false);
        } else if self.hit(OPTION_SOUND_BG_MUSIC_UP, x, y) {
            self.settings.step_bgm_music(true);
        } else if self.hit(OPTION_SOUND_BG_EFFECT_DOWN, x, y) {
            self.settings.step_game_master(false);
        } else if self.hit(OPTION_SOUND_BG_EFFECT_UP, x, y) {
            self.settings.step_game_master(true);
        } else if self.hit(OPTION_SOUND_GAME_MUSIC_DOWN, x, y) {
            self.settings.step_game_music(false);
        } else if self.hit(OPTION_SOUND_GAME_MUSIC_UP, x, y) {
            self.settings.step_game_music(true);
        } else if self.hit(OPTION_SOUND_GAME_EFFECT_DOWN, x, y) {
            self.settings.step_game_effect(false);
        } else if self.hit(OPTION_SOUND_GAME_EFFECT_UP, x, y) {
            self.settings.step_game_effect(true);
        } else {
            return;
        }
        // Sound slider setters write the Sound section immediately
        // (`FUN_00551710`/`FUN_0054baa0`, `FUN_005515c0`, `FUN_00551440`).
        if let Some(root) = self.root.clone() {
            if let Err(source) = self
                .settings
                .save_section_to_dir(&root, OptionSaveSection::Sound)
            {
                tracing::warn!(%source, "options Sound slider write failed; values stay in memory");
            }
        }
    }

    /// Game-tab buttons, pinned by the exe's repaint and click arms
    /// (`FUN_0043a7c0` / `FUN_00439f40`, VA `0x43a7c0` / `0x439f40`,
    /// `ev_4301f811…`, `ev_037c4fc0…`): effect arms `0x2f209002..4`
    /// set in-memory `+0x188` to 2/1/0 (High/Normal/Low), EQ Yes/No →
    /// 1/0, NoteType1/2 (`0x2f209007/8`) → 1/0, guides → 3/2/1/0,
    /// ModeFull/Win → 2/1, Longnote Used/None → 1/0.
    fn click_game_tab(&mut self, x: i32, y: i32) {
        if self.hit(OPTION_GAME_EFFECT_HIGH, x, y) {
            self.settings.set_effect_level(2);
        } else if self.hit(OPTION_GAME_EFFECT_NORMAL, x, y) {
            self.settings.set_effect_level(1);
        } else if self.hit(OPTION_GAME_EFFECT_LOW, x, y) {
            self.settings.set_effect_level(0);
        } else if self.hit(OPTION_GAME_BLEND_YES, x, y) {
            self.settings.set_blend_half(1);
        } else if self.hit(OPTION_GAME_BLEND_NO, x, y) {
            self.settings.set_blend_half(0);
        } else if self.hit(OPTION_GAME_NOTETYPE1, x, y) {
            self.settings.set_note_type(1);
        } else if self.hit(OPTION_GAME_NOTETYPE2, x, y) {
            self.settings.set_note_type(0);
        } else if self.hit(OPTION_GAME_GUIDE_LONG, x, y) {
            self.settings.set_note_tail(3);
        } else if self.hit(OPTION_GAME_GUIDE_MIDDLE, x, y) {
            self.settings.set_note_tail(2);
        } else if self.hit(OPTION_GAME_GUIDE_SHORT, x, y) {
            self.settings.set_note_tail(1);
        } else if self.hit(OPTION_GAME_GUIDE_NOUSE, x, y) {
            self.settings.set_note_tail(0);
        } else if self.hit(OPTION_GAME_MODE_FULL, x, y) {
            self.settings.set_mode(2);
        } else if self.hit(OPTION_GAME_MODE_WIN, x, y) {
            self.settings.set_mode(1);
        } else if self.hit(OPTION_GAME_LONGNOTE_USED, x, y) {
            self.settings.set_longnote_mode(1);
        } else if self.hit(OPTION_GAME_LONGNOTE_NONE, x, y) {
            self.settings.set_longnote_mode(0);
        }
    }
}

/// Staged knob controls in exe order (`0x26500013..16`, `0x43b690`,
/// file `0x3b690`, evidence `ev_aefab8e8…`).
const SOUND_KNOB_CODES: [u32; 4] = [0x2650_0013, 0x2650_0014, 0x2650_0015, 0x2650_0016];

/// Exe divisors for those knobs (`FUN_0043b690`): 255, 255, 204, 255.
/// Row 2 (`0x26500015`, NoteBG) divides by the double at VA
/// `0x645388` = 204.0 (`ev_2e157a45…`); rows 0/1/3 divide by the
/// double at `0x644760` = 255.0 (`ev_89d6bff8…`).
const SOUND_KNOB_DIVISORS: [usize; 4] = [255, 255, 204, 255];
/// Row floor subtracted before the ratio: only row 2 uses `0x33`
/// (51); its clip width is `trunc((v - 51) / 204.0 * width)`.
const SOUND_KNOB_FLOORS: [usize; 4] = [0, 0, 51, 0];

/// Right-cap fill of one staged bar, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct KnobFill {
    /// Bar-art columns still visible after the cap moves left.
    visible_art_width: usize,
    /// Exe's `trunc(volume / divisor * track_width)`.
    filled: usize,
    /// Unfilled columns of the staged track.
    remaining: usize,
}

/// Compute one knob's fill from the staged `.bnd` track width and its
/// volume word, following `FUN_0043b690` (VA `0x43b690`, assembly
/// `ev_5e043553…`): the scaled width is `(volume - floor) / divisor`
/// computed in double, multiplied by the track width; the bar clip
/// right is its truncation and the cap `remaining` is
/// `trunc(track_width - scaled)` (not `track_width - filled`, which
/// differs by one whenever the product is fractional).
fn knob_fill(
    volume: u8,
    divisor: usize,
    floor: usize,
    track_width: usize,
    art_width: usize,
) -> KnobFill {
    let track = track_width as f64;
    let scaled = (i32::from(volume) - i32::try_from(floor).unwrap_or(i32::MAX)) as f64
        / divisor as f64
        * track;
    let filled = scaled.trunc().max(0.0).min(track) as usize;
    let remaining = (track - scaled).trunc().max(0.0).min(track) as usize;
    KnobFill {
        visible_art_width: if filled == 0 {
            0
        } else {
            art_width.saturating_sub(remaining)
        },
        filled,
        remaining,
    }
}

/// Keep the left `visible_width` columns of a staged bar record. The
/// exe clips the static bar art at the right cap instead of moving a
/// record (`docs/captures/t713/findings.md`, `Option_Sound_BGMusicBar.ojs`
/// rec0 at `(283,179)` and `Option_Sound_GameMusicBar.ojs` rec0 at
/// `(283,360)`).
fn crop_bar_figure(figure: &AvatarFigure, visible_width: usize) -> Option<AvatarFigure> {
    let layer = figure.layer(0)?;
    let width = visible_width.min(layer.image.w);
    let mut words = Vec::with_capacity(width.saturating_mul(layer.image.h));
    for row in 0..layer.image.h {
        let start = row.checked_mul(layer.image.w)?;
        let end = start.checked_add(width)?;
        words.extend_from_slice(layer.image.words.get(start..end)?);
    }
    let mut cropped = AvatarFigure::default();
    cropped.push_layer(FigureLayer {
        image: Rgb555Image {
            w: width,
            h: layer.image.h,
            words,
        },
        dx: layer.dx,
        dy: layer.dy,
        colorkey: layer.colorkey,
        covered: Vec::new(),
    });
    Some(cropped)
}

/// Volume word behind each staged knob (the shell's ours-by-design
/// slider↔key map). The exe's first-knob BGVolume/GameBGVolume
/// coupling is applied in `OptionsSettings::step_bgm_music`; which
/// caption owns that knob stays rig-OPEN.
fn sound_knob_volumes(settings: &OptionsSettings) -> [u8; 4] {
    [
        settings.bgm_music(),
        settings.game_master(),
        settings.game_music(),
        settings.game_effect(),
    ]
}

/// Sound-sheet figures with each staged bar clipped to its volume.
fn sound_bar_figures(art: &SceneArt, settings: &OptionsSettings) -> HashMap<String, AvatarFigure> {
    let mut figures = art.figures.clone();
    for (((code, divisor), floor), volume) in SOUND_KNOB_CODES
        .iter()
        .zip(SOUND_KNOB_DIVISORS)
        .zip(SOUND_KNOB_FLOORS)
        .zip(sound_knob_volumes(settings))
    {
        let Some(placement) = art.placements.iter().find(|placed| placed.code == *code) else {
            continue;
        };
        let Some(sprite) = placement.sprite.as_deref() else {
            continue;
        };
        let Some(figure) = art.figures.get(sprite) else {
            continue;
        };
        let track_width = usize::try_from(placement.rect.w).unwrap_or_default();
        let Some(layer) = figure.layer(0).filter(|_| track_width > 0) else {
            continue;
        };
        let fill = knob_fill(volume, divisor, floor, track_width, layer.image.w);
        if fill.visible_art_width == layer.image.w {
            continue;
        }
        if let Some(cropped) = crop_bar_figure(figure, fill.visible_art_width) {
            figures.insert(sprite.to_owned(), cropped);
        }
    }
    figures
}

/// Shared edge-sheet body of the four Sound sliders
/// (`Option_Sound_BarEdge.ojs`, 8 records at 8 anchors: right caps
/// records 0..4 at x300, left caps records 4..8 at x66).
const SOUND_EDGE_SPRITE: &str = "Option_Sound_BarEdge.ojs";
/// Edge control codes in knob order (`0x2650000a..0x2650000d`).
const SOUND_EDGE_CODES: [u32; 4] = [0x2650_000a, 0x2650_000b, 0x2650_000c, 0x2650_000d];

/// One Sound slider edge choice: record index plus the native x shift
/// the exe writes through `FUN_0042ff10` before `FUN_0042f870`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SoundEdgeFace {
    record: usize,
    shift_x: i32,
}

/// Edge frame the exe's knob repaint `FUN_0043b690` (VA `0x43b690`,
/// REA `ev_5e043553f4860ccbced2b79b918b11fdb44eed9020e693f60ef06c8668196882`)
/// selects for one slider row: each EDGE control paints ONE record.
/// Rows 0/1/3 hide at volume 0, take the left-cap record (`row + 4`)
/// at 1..=4, and the right-cap record (`row`) otherwise; the NoteBG
/// row 2 hides at <= `0x33`, takes the left cap at `0x34..=0x37`, and
/// the right cap otherwise. Full volume 0xff uses the anchor without
/// the +2 cap nudge; the normal right-cap arm moves the view left by
/// the unfilled width minus 2.
fn sound_edge_face(row: usize, volume: u8, remaining: i32) -> Option<SoundEdgeFace> {
    let value = i32::from(volume);
    match row {
        0 | 1 | 3 => {
            if value == 0 {
                None
            } else if value == 0xff {
                Some(SoundEdgeFace {
                    record: row,
                    shift_x: -remaining,
                })
            } else if value <= 4 {
                Some(SoundEdgeFace {
                    record: row + 4,
                    shift_x: 0,
                })
            } else {
                Some(SoundEdgeFace {
                    record: row,
                    shift_x: -remaining + 2,
                })
            }
        }
        2 => {
            if value <= 0x33 {
                None
            } else if value == 0xff {
                Some(SoundEdgeFace {
                    record: 2,
                    shift_x: -remaining,
                })
            } else if value <= 0x37 {
                Some(SoundEdgeFace {
                    record: 6,
                    shift_x: 0,
                })
            } else {
                Some(SoundEdgeFace {
                    record: 2,
                    shift_x: -remaining + 2,
                })
            }
        }
        _ => None,
    }
}

/// Unfilled width of one slider's bar art under the exe knob repaint
/// (`FUN_0043b690`, `ev_5e043553…`): the same `trunc(track_width -
/// (volume - floor) / divisor * track_width)` word the bar crop uses.
fn sound_bar_remaining(art: &SceneArt, row: usize, volume: u8) -> i32 {
    let Some(placement) = art
        .placements
        .iter()
        .find(|placed| placed.code == SOUND_KNOB_CODES[row])
    else {
        return 0;
    };
    let Some(layer) = placement
        .sprite
        .as_deref()
        .and_then(|sprite| art.figures.get(sprite))
        .and_then(|figure| figure.layer(0))
    else {
        return 0;
    };
    let track_width = usize::try_from(placement.rect.w).unwrap_or_default();
    let fill = knob_fill(
        volume,
        SOUND_KNOB_DIVISORS[row],
        SOUND_KNOB_FLOORS[row],
        track_width,
        layer.image.w,
    );
    i32::try_from(fill.remaining).unwrap_or(0)
}

/// Paint the four Sound slider edge controls at their exe-selected
/// record and view offset (see [`sound_edge_face`]). The generic
/// dialog pass withholds them because each EDGE control chooses one
/// record from the shared eight-record body.
fn paint_sound_edges(frame: &mut Frame<'_>, art: &SceneArt, settings: &OptionsSettings) {
    let origin = dialog_origin(&art.placements);
    let volumes = sound_knob_volumes(settings);
    for (row, code) in SOUND_EDGE_CODES.into_iter().enumerate() {
        let Some(placed) = art.placements.iter().find(|placed| placed.code == code) else {
            continue;
        };
        let Some(figure) = art.figures.get(SOUND_EDGE_SPRITE) else {
            continue;
        };
        let remaining = sound_bar_remaining(art, row, volumes[row]);
        let Some(face) = sound_edge_face(row, volumes[row], remaining) else {
            continue;
        };
        let Some(layer) = figure.layer(face.record) else {
            continue;
        };
        let at = if layer.dx == 0 && layer.dy == 0 {
            (placed.rect.x + layer.dx, placed.rect.y + layer.dy)
        } else {
            (layer.dx, layer.dy)
        };
        let (x, y) = anchor_in_frame(
            origin.0 + at.0 + face.shift_x,
            origin.1 + at.1,
            frame.w,
            frame.h,
        );
        blit_rgb555(frame, &layer.image.view(), x, y, Some(layer.colorkey));
    }
}

/// Paint the staged Sound sheet with each bar's right cap clipped to
/// its volume word and each slider edge showing the one record its
/// knob repaint selects (`FUN_0043b690`). Both directions come from
/// the words, never from click state.
pub(super) fn paint_sound_tab_with_knobs(
    frame: &mut Frame<'_>,
    art: &SceneArt,
    settings: &OptionsSettings,
) {
    paint_dialog_scene_frames(
        frame,
        &SceneArt {
            placements: art.placements.clone(),
            figures: sound_bar_figures(art, settings),
        },
        |placed| {
            if placed.sprite.as_deref() == Some(SOUND_EDGE_SPRITE) {
                FrameChoice::Hidden
            } else if SOUND_KNOB_CODES.contains(&placed.code) {
                // Fresh REA: `FUN_0043b690` calls `FUN_0042f870` only
                // on edge controls `0x2650000a..d`; it stores a clip
                // rect on each bar through `FUN_0042ffa0`
                // (`ev_b612b458055284d109dfd64e530dcecc5b12f8bdba796e60c58f723379478482`).
                // No bar frame setter is pinned. The record-0 choice
                // is capture-pinned OPEN (coverage/options.md).
                FrameChoice::At(0)
            } else {
                FrameChoice::All
            }
        },
    );
    paint_sound_edges(frame, art, settings);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `FUN_0043b690` (VA `0x43b690`, assembly ev_5e043553f4860ccbced2b79b918b11fdb44eed9020e693f60ef06c8668196882)
    /// double ratio + trunc; seam: the fill/remaining curve is the whole behavior.
    #[test]
    fn knob_fill_truncates_the_exe_ratio_from_the_staged_track_width() {
        // `FUN_0043b690` (VA `0x43b690`, assembly `ev_5e043553…`):
        // scaled = volume / 255.0 * track_width in double; the bar clip
        // right is its trunc, and the cap `remaining` is
        // trunc(track_width - scaled) — one less than
        // track_width - trunc(scaled) whenever the product is
        // fractional. 229 px is the staged BGBAR rect
        // (`Dialog_Option_Sound.bnd` record 19); 239 px is the
        // BGMusicBar rec0 art width (#713).
        let full = knob_fill(255, 255, 0, 229, 239);
        assert_eq!(
            full,
            KnobFill {
                visible_art_width: 239,
                filled: 229,
                remaining: 0
            }
        );
        let down = knob_fill(251, 255, 0, 229, 239);
        assert_eq!(
            down,
            KnobFill {
                visible_art_width: 236,
                filled: 225,
                remaining: 3
            }
        );
        let empty = knob_fill(0, 255, 0, 229, 239);
        assert_eq!(empty.visible_art_width, 0, "volume 0 hides the bar");
    }

    /// Synthetic Sound sheet: the backdrop origin plus the four
    /// `Option_Sound_BarEdge.ojs` controls sharing one eight-record
    /// body at the real anchors (right caps x300 rows 137/227/318/408;
    /// left caps x66 same rows). Each record is a 1x1 red or green
    /// pixel so one painted record is visible as one cell.
    fn edge_scene() -> SceneArt {
        use crate::avatar::{FigureLayer, PlacementRole, ScenePlacement};
        use o2jam_render::Rect;
        let layer = |word: u16, dx: i32, dy: i32| FigureLayer {
            image: Rgb555Image::decode(&word.to_le_bytes(), 1, 1).unwrap(),
            dx,
            dy,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        };
        let mut backdrop = AvatarFigure::default();
        backdrop.push_layer(layer(0x0000, 217, 42));
        let mut edge = AvatarFigure::default();
        let rows = [137, 227, 318, 408];
        // Right caps: records 0..4 red at x=300.
        for y in rows {
            edge.push_layer(layer(0x7C00, 300, y));
        }
        // Left caps: records 4..8 green at x=66.
        for y in rows {
            edge.push_layer(layer(0x03E0, 66, y));
        }
        let mut placements = vec![ScenePlacement {
            id: "IDC_BACK_DOPTIONSOUND".to_owned(),
            code: 0x2610_0001,
            sprite: Some("Dialog_Option_Sound.ojs".to_owned()),
            rect: Rect {
                x: 217,
                y: 42,
                w: 365,
                h: 515,
            },
            role: PlacementRole::Single,
        }];
        for (row, code) in [0x2650_000au32, 0x2650_000b, 0x2650_000c, 0x2650_000d]
            .into_iter()
            .enumerate()
        {
            placements.push(ScenePlacement {
                id: format!("IDC_EDGE_{row}"),
                code,
                sprite: Some("Option_Sound_BarEdge.ojs".to_owned()),
                rect: Rect {
                    x: 53,
                    y: rows[row],
                    w: 5,
                    h: 10,
                },
                role: PlacementRole::Single,
            });
        }
        SceneArt {
            placements,
            figures: HashMap::from([
                ("Dialog_Option_Sound.ojs".to_owned(), backdrop),
                ("Option_Sound_BarEdge.ojs".to_owned(), edge),
            ]),
        }
    }

    fn paint_sound(settings: &OptionsSettings) -> Vec<u32> {
        let art = edge_scene();
        let mut buf = vec![0u32; 800 * 600];
        paint_sound_tab_with_knobs(
            &mut Frame {
                buf: &mut buf,
                w: 800,
                h: 600,
            },
            &art,
            settings,
        );
        buf
    }

    /// `FUN_0043b690` (VA `0x43b690`, ev_202c15d97dfe7cb69310070aec6721618c4bafeccfdf0bc739f996edac106de9)
    /// selects one cap record per volume; seam: painter cap selection is the whole behavior.
    #[test]
    fn sound_edges_select_one_cap_record_per_volume() {
        // Exe knob repaint `FUN_0043b690` (VA `0x43b690`): each EDGE
        // control picks ONE record through `FUN_0042f870`; full volume
        // shows the right cap (records 0..4 red at x300), volume 1..4
        // the left cap (records 4..8 green at x66), zero hides, and
        // the NoteBG row hides below 0x34. All eight records never
        // paint together.
        let full = paint_sound(&OptionsSettings::default());
        let rows = [179usize, 269, 360, 450];
        for y in rows {
            assert_eq!(
                full[y * 800 + 517],
                o2jam_render::pack_xrgb(255, 0, 0),
                "full volume paints the right cap at row y={y}"
            );
            assert_eq!(
                full[y * 800 + 283],
                0,
                "the left cap must stay hidden at full volume, row y={y}"
            );
        }
        let mut low = OptionsSettings::default();
        for _ in 0..63 {
            low.step_bgm_music(false);
            low.step_game_master(false);
            low.step_game_music(false);
        }
        let low_buf = paint_sound(&low);
        for y in [179usize, 269, 450] {
            assert_eq!(
                low_buf[y * 800 + 283],
                o2jam_render::pack_xrgb(0, 255, 0),
                "low volume paints the left cap at row y={y}"
            );
            assert_eq!(
                low_buf[y * 800 + 517],
                0,
                "the right cap must stay hidden at low volume, row y={y}"
            );
        }
        assert_eq!(
            low_buf[360 * 800 + 283],
            0,
            "the NoteBG row hides its cap below the exe threshold"
        );
        let mut zero = OptionsSettings::default();
        for _ in 0..64 {
            zero.step_bgm_music(false);
            zero.step_game_master(false);
            zero.step_game_music(false);
        }
        let zero_buf = paint_sound(&zero);
        assert_eq!(
            zero_buf[179 * 800 + 517],
            0,
            "volume zero hides the BG edge"
        );
    }

    /// `FUN_0043b690` (VA `0x43b690`, ev_5e043553f4860ccbced2b79b918b11fdb44eed9020e693f60ef06c8668196882)
    /// branch table; seam: pure record/offset mapping.
    #[test]
    fn sound_edge_face_matches_the_exe_knob_repaint_arms() {
        // `FUN_0043b690` (VA `0x43b690`, assembly `ev_5e043553…`)
        // record/offset mapping (frame -> record frame - 1) for every
        // branch: volume 0 -> frame 0; 0xff -> right cap frame row+1 /
        // row 3; 1..=4 (rows 0/1/3) or 0x34..=0x37 (row 2) -> left cap
        // frame row+5 / row 7; else right cap with +2 nudge.
        assert_eq!(sound_edge_face(0, 0, 0), None);
        assert_eq!(
            sound_edge_face(0, 0xff, 0),
            Some(SoundEdgeFace {
                record: 0,
                shift_x: 0
            })
        );
        assert_eq!(
            sound_edge_face(0, 3, 4),
            Some(SoundEdgeFace {
                record: 4,
                shift_x: 0
            })
        );
        assert_eq!(
            sound_edge_face(0, 100, 4),
            Some(SoundEdgeFace {
                record: 0,
                shift_x: -2
            })
        );
        assert_eq!(sound_edge_face(2, 0x33, 0), None);
        assert_eq!(
            sound_edge_face(2, 0x34, 0),
            Some(SoundEdgeFace {
                record: 6,
                shift_x: 0
            })
        );
        assert_eq!(
            sound_edge_face(2, 0x37, 0),
            Some(SoundEdgeFace {
                record: 6,
                shift_x: 0
            })
        );
        assert_eq!(
            sound_edge_face(2, 0x38, 4),
            Some(SoundEdgeFace {
                record: 2,
                shift_x: -2
            })
        );
        assert_eq!(
            sound_edge_face(2, 0xff, 0),
            Some(SoundEdgeFace {
                record: 2,
                shift_x: 0
            })
        );
    }

    /// `FUN_0043b690` case `0x26500015` (VA `0x43b690`, ev_5e043553f4860ccbced2b79b918b11fdb44eed9020e693f60ef06c8668196882;
    /// constants ev_2e157a45c8cff85fc6a79712f0773f586505aee4cd0ccfdf5fe0bc4956df4c2e / ev_89d6bff8c236b0581bc4a5a97d53372cefdfb81fd7d9dbb10887d6d9a99d1160);
    /// seam: row divisor/floor curve is the whole behavior.
    #[test]
    fn note_bg_knob_uses_divisor_204_from_the_fifty_one_floor() {
        // `FUN_0043b690` case `0x26500015` (row 2, NoteBG):
        // scaled = (volume - 0x33) / 204.0 * 229 in double, clip right
        // its trunc, cap remaining trunc(229 - scaled); the other rows
        // divide by 255.0 (ev_5e043553…, ev_2e157a45…,
        // ev_89d6bff8…).
        assert_eq!(SOUND_KNOB_DIVISORS, [255, 255, 204, 255]);
        assert_eq!(SOUND_KNOB_FLOORS, [0, 0, 51, 0]);
        assert_eq!(knob_fill(255, 204, 51, 229, 239).remaining, 0);
        let lowered = knob_fill(200, 204, 51, 229, 239);
        assert_eq!(lowered.filled, 167);
        assert_eq!(lowered.remaining, 61);
        assert_eq!(lowered.visible_art_width, 178);
        let note_key = knob_fill(200, 255, 0, 229, 239);
        assert_eq!(note_key.filled, 179);
        assert_eq!(note_key.remaining, 49);
    }

    /// Data-independent seam guard (`FUN_00437e80`, `FUN_00438080`,
    /// `FUN_004383d0`; fresh REA
    /// `ev_d73a1c116c8a1d2280b957ddf2bb20f759f7e672a1b9d22ef1d1f04ba0e1b5fa`):
    /// the Key sheet opens in 3K with key test off; 7KEY is refused
    /// while key test is on and leaves the mode unchanged; the open
    /// reset restores 3K and key test off.
    #[test]
    fn key_test_gates_7key_and_open_resets_mode_and_key_test() {
        use crate::avatar::{FigureLayer, PlacementRole, ScenePlacement};
        use o2jam_render::Rect;
        let mut figure = AvatarFigure::default();
        figure.push_layer(FigureLayer {
            image: Rgb555Image::decode(&0x001F_u16.to_le_bytes(), 1, 1).expect("backdrop pixel"),
            dx: 0,
            dy: 0,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        });
        let placed = |id: &str, code: u32, sprite: Option<&str>, x: i32, y: i32| ScenePlacement {
            role: PlacementRole::Single,
            id: id.to_owned(),
            code,
            sprite: sprite.map(str::to_owned),
            rect: Rect { x, y, w: 40, h: 20 },
        };
        let placements = vec![
            placed("backdrop", 0, Some("Dialog_Option_Key.ojs"), 217, 42),
            placed("keytest", OPTION_KEY_TEST, None, 60, 181),
            placed("3key", OPTION_KEY_3KEY_MODE, None, 110, 181),
            placed("7key", OPTION_KEY_7KEY_MODE, None, 160, 181),
        ];
        let mut dialog = OptionsDialog::new();
        dialog.stage_tab(
            PlanetOptionTab::Key,
            placements,
            HashMap::from([("Dialog_Option_Key.ojs".to_owned(), figure)]),
        );
        dialog.switch_tab(PlanetOptionTab::Key);
        assert!(dialog.settings().three_key(), "Key sheet opens in 3K");
        assert!(!dialog.settings().key_test(), "key test starts off");
        assert_eq!(dialog.rebind_armed(), Some(FIRST_SLOT_LANE));

        // Pointer points are dialog origin (217,42) + local rect centres.
        let keytest = (297, 233);
        let seven_key = (397, 233);
        let keytest_click = dialog.click(keytest.0, keytest.1);
        assert_eq!(keytest_click.refused_code, None);
        assert!(
            dialog.settings().key_test(),
            "KEYTEST click turns key test on"
        );

        let refused = dialog.click(seven_key.0, seven_key.1);
        assert_eq!(refused.refused_code, Some(OPTION_KEY_7KEY_MODE));
        assert_eq!(refused.radio_selected, None);
        assert!(dialog.settings().three_key(), "7KEY is refused in 3K");
        assert!(
            dialog.settings().key_test(),
            "refused click leaves key test on"
        );

        let keytest_off = dialog.click(keytest.0, keytest.1);
        assert_eq!(keytest_off.refused_code, None);
        assert!(
            !dialog.settings().key_test(),
            "second KEYTEST turns key test off"
        );

        let accepted = dialog.click(seven_key.0, seven_key.1);
        assert_eq!(accepted.refused_code, None);
        assert_eq!(accepted.radio_selected, Some(OPTION_KEY_7KEY_MODE));
        assert!(!dialog.settings().three_key(), "7KEY switches to 7K");

        let _ = dialog.click(keytest.0, keytest.1);
        assert!(dialog.settings().key_test());
        let refused_in_7k = dialog.click(seven_key.0, seven_key.1);
        assert_eq!(refused_in_7k.refused_code, Some(OPTION_KEY_7KEY_MODE));
        assert!(!dialog.settings().three_key(), "refused 7KEY keeps 7K mode");
        assert!(
            dialog.settings().key_test(),
            "refused 7KEY keeps key test on"
        );

        // Close/reopen reset restores the fresh 3K/key-test-off words;
        // the key-test-gated 7KEY still refuses afterward.
        dialog.reset_key_state();
        assert!(dialog.settings().three_key());
        assert!(!dialog.settings().key_test());
        dialog.reset_key_sheet();
        assert!(dialog.settings().three_key());
        assert!(!dialog.settings().key_test());
        assert_eq!(dialog.rebind_armed(), Some(FIRST_SLOT_LANE));
        let _ = dialog.click(keytest.0, keytest.1);
        assert!(dialog.settings().key_test());
        let refused_after_open = dialog.click(seven_key.0, seven_key.1);
        assert_eq!(refused_after_open.refused_code, Some(OPTION_KEY_7KEY_MODE));
        assert!(dialog.settings().three_key(), "reopened Key stays 3K");
    }
}
