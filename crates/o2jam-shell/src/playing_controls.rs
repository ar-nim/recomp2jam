//! Playing-state control machine: the exe's control vector as DATA.
//!
//! The exe paints the Playing HUD by walking ONE control vector in
//! ControlList order (`FUN_0050ddf0`, the control-vector walker:
//! for each record with a live body, call vtable+0x24). Everything
//! that looks like a special case in a painter — a hidden banner, a
//! masked gauge, a translucent strip — is a STATE WORD on the exe's
//! 0x11c-byte control record, not a branch in the painter. This
//! module carries those words as data so the painter is one walker
//! and new evidence lands as table edits, never as new `if`s.
//!
//! Evidence classes per row:
//! - `rest-hidden`: the matched 7.55 capture (`playing/exe.png`)
//!   paints nothing for the control at rest (#1308 owns the arming
//!   events).
//! - `masked fill`: the capture shows the gauge empty/partial where
//!   a whole blit would paint full art (BP band: empty gray housing
//!   at jam 0; JAM bar: dark housing at level progress 0).
//! - `sprite-player blit`: the control's paint rides the sprite
//!   player chain (walker -> vtable+0x24 -> `FUN_0042f040` ->
//!   `FUN_0042fff0` -> `FUN_0041df80` -> per-class draw ptr;
//!   ev_8085fa68 / ev_910519b5 / ev_78aeff49), whose blit skips zero
//!   words. Every control in this vector rides it; NON-control art
//!   (the venue backdrop, `Playing_BG*` variants) loads through
//!   `DXSurface::Load` and keeps zero words opaque (#371/#373).

/// How a control's art composites.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlitPath {
    /// The sprite-player chain: zero words are transparent (the
    /// loaded figure carries the zero-word alias).
    SpritePlayer,
    /// `DXSurface::Load` semantics: zero words paint opaque black
    /// unless the stored key is nonzero.
    SurfaceLoad,
}

/// A gauge fill arm: the control paints its art clipped to a live
/// progress word instead of blitting whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FillArm {
    /// BP edge gauge (`IDC_IMAGE_SPLAY_BUFFER1`): fill word = pill
    /// stock (`sub +0x216c`, cap 5; left `DAT_77ee6c`, right peer
    /// `DAT_791c7c`), painted through the exe rect-top write
    /// `trunc(bottom - word*(bottom/5.0))` (`FUN_004ef920` file
    /// `0xef9ec`-`0xefa0f`). Pinned (#1303 follow-up); the retired
    /// provisional jam-progress clip is gone.
    PillStock,
    /// JAM bar (`IDC_IMAGE_SPLAY_JAMGAUGE`): fill = raw progress
    /// inside the current jam level (`0..JAM_PROGRESS_PER_LEVEL`).
    JamLevelProgress,
}

/// One control's rest-state words.
#[derive(Debug, Clone, Copy)]
pub struct PlayingControlState {
    /// Control code (`0x1B5xxxxx` / `0x1B2xxxxx` id word).
    pub code: u32,
    /// Debug name (the ControlList id).
    pub name: &'static str,
    /// The record's visibility word at rest.
    pub visible_at_rest: bool,
    /// Masked-fill arm, when the control is a gauge.
    pub fill: Option<FillArm>,
    /// Composite path.
    pub blit: BlitPath,
}

const SPRITE_PLAYER: PlayingControlState = PlayingControlState {
    code: 0,
    name: "",
    visible_at_rest: true,
    fill: None,
    blit: BlitPath::SpritePlayer,
};

/// The derived state rows. Only controls whose words DIFFER from the
/// vector default (visible, no fill, sprite-player blit) need a row;
/// the default itself is exe-derived (the walker paints every live
/// record through the sprite-player chain).
pub const PLAYING_CONTROL_STATES: &[PlayingControlState] = &[
    PlayingControlState {
        code: 0x1B50_0002,
        name: "IDC_IMAGE_SPLAY_CHATWINDOW",
        // Matched capture: no chat body over the venue sky at rest.
        visible_at_rest: false,
        ..SPRITE_PLAYER
    },
    PlayingControlState {
        code: 0x1B50_000F,
        name: "IDC_IMAGE_SPLAY_HOTTIME_ALRAM",
        // Matched capture: no event banner at rest.
        visible_at_rest: false,
        ..SPRITE_PLAYER
    },
    PlayingControlState {
        code: 0x1B50_0073,
        name: "IDC_IMAGE_SPLAY_BACK3",
        // Matched capture: the dark counter band shows, never the
        // blue swoosh art — BACK3 does not paint at rest.
        visible_at_rest: false,
        ..SPRITE_PLAYER
    },
    PlayingControlState {
        code: 0x1B50_0004,
        name: "IDC_IMAGE_SPLAY_BUFFER1",
        visible_at_rest: true,
        fill: Some(FillArm::PillStock),
        ..SPRITE_PLAYER
    },
    PlayingControlState {
        code: 0x1B50_007F,
        name: "IDC_IMAGE_SPLAY_JAMGAUGE",
        visible_at_rest: true,
        fill: Some(FillArm::JamLevelProgress),
        ..SPRITE_PLAYER
    },
];

/// The state words for one control code: its table row, or the
/// vector default (visible, whole blit, sprite-player path).
#[must_use]
pub fn playing_control_state(code: u32) -> PlayingControlState {
    PLAYING_CONTROL_STATES
        .iter()
        .find(|row| row.code == code)
        .copied()
        .unwrap_or(PlayingControlState {
            code,
            ..SPRITE_PLAYER
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rest_hidden_rows_match_the_matched_capture() {
        // The matched 7.55 capture paints none of these at rest;
        // #1308 owns the arming events. If a row flips, the rendered
        // compare must move with it — never edit a row to silence a
        // cell without new exe evidence.
        for code in [0x1B50_0002, 0x1B50_000F, 0x1B50_0073] {
            assert!(
                !playing_control_state(code).visible_at_rest,
                "{code:#x} must stay rest-hidden"
            );
        }
    }

    #[test]
    fn gauge_rows_carry_their_fill_arms() {
        assert_eq!(
            playing_control_state(0x1B50_0004).fill,
            Some(FillArm::PillStock)
        );
        assert_eq!(
            playing_control_state(0x1B50_007F).fill,
            Some(FillArm::JamLevelProgress)
        );
    }

    #[test]
    fn unknown_controls_default_to_visible_sprite_player() {
        let state = playing_control_state(0x1B50_0071);
        assert!(state.visible_at_rest);
        assert_eq!(state.fill, None);
        assert_eq!(state.blit, BlitPath::SpritePlayer);
    }
}
