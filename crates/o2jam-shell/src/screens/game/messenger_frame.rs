//! Rest, hover and active frame states for the six parked Messenger sheets.
//!
//! The selector follows the exe's static dialog button record machine:
//! kind-0 controls use style 6 (`FUN_0042f5a0(6)` rest base `+0x168 = 0`),
//! hover `FUN_004f6fd0` -> `FUN_0042f850` sets `+0x164 = base + 1`, a
//! held press `FUN_004f6a30` sets `+0x60 = 1` and calls `FUN_0042f7c0`
//! (`+0x164 = +0x148 + 1`), release `FUN_004f6e20` returns to hover,
//! leave `FUN_004f7130` restores the base, and paint uses frame word - 1
//! (`FUN_0042f870`/`FUN_0042fff0`). Fresh batch
//! `ev_c7f0d828bffe7d66e0caaafc9039e47425276a9116250e7fefbf0477d1a92e30`,
//! paint batch `ev_72b4ff8c34a6f197ced663bed99a010b3e8dd2e456ae851a355a5bede9e6a7cd`.
//! The rendered per-sheet record pair still has no qualified Messenger
//! mount capture; `docs/messenger-frame-states.md` keeps those pixel
//! pairs OPEN and names the capture each sheet needs.
//!
//! The state stays separate from `ScreenGame` so it can be tested with no
//! display and no game data. A record is only selected when the staged
//! figure carries that layer; a missing record paints nothing (ADR-0003).

use crate::avatar::AvatarFigure;
use crate::staging::MessengerSheet;

/// One control's frame state. Rest leaves the staged stack alone,
/// hover repaints record 0, and active (press held) repaints record 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MessengerFrame {
    /// No pointer or press on the control.
    #[default]
    Rest,
    /// Pointer on the control: full-colour body frame 0.
    Hover,
    /// Press held on the control: body frame 1.
    Active,
}

impl MessengerFrame {
    /// Staged record this state repaints. `None` when rest has no
    /// repaint or the staged figure lacks the record, so no frame is
    /// invented from a sheet that only carries one.
    #[must_use]
    pub fn record(self, figure: &AvatarFigure) -> Option<usize> {
        let index = match self {
            Self::Rest => return None,
            Self::Hover => 0,
            Self::Active => 1,
        };
        figure.layer(index).map(|_| index)
    }
}

/// Pointer/press arm for one parked Messenger sheet. The sheet is part
/// of the press key so a stale press cannot light another sheet that
/// reuses the same control code.
#[derive(Debug, Default)]
pub struct MessengerFrameState {
    pressed: Option<(MessengerSheet, u32)>,
}

impl MessengerFrameState {
    /// Arm one control on pointer-down.
    pub fn arm_press(&mut self, sheet: MessengerSheet, code: u32) {
        self.pressed = Some((sheet, code));
    }

    /// Drop the held press on release or dismissal.
    pub fn release(&mut self) {
        self.pressed = None;
    }

    /// Resolve one control's state. A held press wins over hover,
    /// matching the dialog family's active-tab rule.
    #[must_use]
    pub fn frame_for(
        &self,
        sheet: MessengerSheet,
        hovered: Option<u32>,
        code: u32,
    ) -> MessengerFrame {
        if self.pressed == Some((sheet, code)) {
            MessengerFrame::Active
        } else if hovered == Some(code) {
            MessengerFrame::Hover
        } else {
            MessengerFrame::Rest
        }
    }
}

/// Exe-verified frame pair for one sheet. Every row stays `None` until
/// a qualified mount capture names the rest/hover/active records; the
/// guard in `staging/tests.rs` flips when a pin is claimed without it.
#[must_use]
pub const fn messenger_frame_exe_pin(_sheet: MessengerSheet) -> Option<&'static str> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_record_figure() -> AvatarFigure {
        use crate::avatar::FigureLayer;
        let mut figure = AvatarFigure::default();
        for _ in 0..2 {
            figure.push_layer(FigureLayer {
                image: o2jam_render::Rgb555Image::decode(&[0u8; 8], 2, 2)
                    .expect("two-record fixture"),
                dx: 0,
                dy: 0,
                colorkey: 0xFFFF,
                covered: Vec::new(),
            });
        }
        figure
    }

    /// Real kind-0 Messenger push-button code (`IDC_BUTTON_MESSENGER_MAIN_CLOSE`,
    /// low word `0x0002`: `code & 0xf000 == 0`). The record machine branches on
    /// that kind word; fake `0x1234` would select kind `0x1000` (radio latch).
    const PUSH_BUTTON_CODE: u32 = 0x8620_0002;

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn messenger_rest_leaves_the_staged_stack_alone() {
        let state = MessengerFrameState::default();
        assert_eq!(
            state.frame_for(MessengerSheet::Main, None, 0x1234),
            MessengerFrame::Rest
        );
        assert_eq!(MessengerFrame::Rest.record(&two_record_figure()), None);
    }

    // Static pin: kind-0 hover `FUN_004f6fd0` calls `FUN_0042f850`, setting
    // frame word `+0x164 = +0x168 + 1 = 1` for style-6 rest base 0; paint
    // (`FUN_0042f870`/`FUN_0042fff0`) subtracts one and shows record 0.
    // Fresh `FUN_004f6fd0`/`FUN_0042f850`/`FUN_0042f5a0` batch
    // `ev_c7f0d828bffe7d66e0caaafc9039e47425276a9116250e7fefbf0477d1a92e30`,
    // paint batch `ev_72b4ff8c34a6f197ced663bed99a010b3e8dd2e456ae851a355a5bede9e6a7cd`.
    // Per-sheet rendered hover pair stays OPEN (`docs/messenger-frame-states.md`).
    #[test]
    fn messenger_hover_selects_the_first_record_when_the_sheet_carries_it() {
        let state = MessengerFrameState::default();
        assert_eq!(
            state.frame_for(
                MessengerSheet::FriendAdd,
                Some(PUSH_BUTTON_CODE),
                PUSH_BUTTON_CODE
            ),
            MessengerFrame::Hover
        );
        assert_eq!(MessengerFrame::Hover.record(&two_record_figure()), Some(0));
    }

    // Static pin: kind-0 press `FUN_004f6a30` sets `+0x60 = 1` and calls
    // `FUN_0042f7c0`; style 6 (`FUN_0042f5a0(6)`) decrements `+0x148` to
    // 1 for a two-record body, so `+0x164 = +0x148 + 1 = 2` paints record
    // 1 and the held press wins over hover. Fresh batch
    // `ev_c7f0d828bffe7d66e0caaafc9039e47425276a9116250e7fefbf0477d1a92e30`,
    // paint batch `ev_72b4ff8c34a6f197ced663bed99a010b3e8dd2e456ae851a355a5bede9e6a7cd`.
    // Per-sheet rendered press pair stays OPEN (`docs/messenger-frame-states.md`).
    #[test]
    fn messenger_held_press_selects_the_second_record_over_hover() {
        let mut state = MessengerFrameState::default();
        state.arm_press(MessengerSheet::Note, PUSH_BUTTON_CODE);
        assert_eq!(
            state.frame_for(
                MessengerSheet::Note,
                Some(PUSH_BUTTON_CODE),
                PUSH_BUTTON_CODE
            ),
            MessengerFrame::Active
        );
        assert_eq!(MessengerFrame::Active.record(&two_record_figure()), Some(1));
    }

    // Static pin: kind-0 release `FUN_004f6e20` clears `+0x60` and calls
    // `FUN_0042f850`, setting frame word `+0x164 = +0x168 + 1 = 1` so the
    // control returns to hover record 0; hover-leave `FUN_004f7130` calls
    // `FUN_0042f810` (base). Fresh batch
    // `ev_c7f0d828bffe7d66e0caaafc9039e47425276a9116250e7fefbf0477d1a92e30`.
    // Per-sheet rendered pair stays OPEN (`docs/messenger-frame-states.md`).
    #[test]
    fn messenger_release_returns_the_control_to_hover() {
        let mut state = MessengerFrameState::default();
        state.arm_press(MessengerSheet::Question, PUSH_BUTTON_CODE);
        state.release();
        assert_eq!(
            state.frame_for(
                MessengerSheet::Question,
                Some(PUSH_BUTTON_CODE),
                PUSH_BUTTON_CODE
            ),
            MessengerFrame::Hover
        );
    }

    // Static pin: the modal pump `FUN_00476330` keeps one active dialog
    // object and each dialog owns its controls' press state (`+0x60`);
    // pump evidence `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`.
    // The sheet key mirrors that one-host ownership: a stale press on one
    // sheet cannot set another sheet's `+0x60` latch. Fresh frame batch
    // `ev_c7f0d828bffe7d66e0caaafc9039e47425276a9116250e7fefbf0477d1a92e30`.
    // Per-sheet rendered pair stays OPEN (`docs/messenger-frame-states.md`).
    #[test]
    fn messenger_press_on_another_sheet_does_not_light_the_open_sheet() {
        let mut state = MessengerFrameState::default();
        state.arm_press(MessengerSheet::PopUpMenu, PUSH_BUTTON_CODE);
        assert_eq!(
            state.frame_for(MessengerSheet::Information, None, PUSH_BUTTON_CODE),
            MessengerFrame::Rest,
            "a stale press must not repaint a different sheet"
        );
    }

    // Static pin: style-6 press computes frame word `+0x148 + 1` and paint
    // subtracts one (`FUN_0042f7c0`/`FUN_0042f870`/`FUN_0042fff0`, fresh
    // batch `ev_c7f0d828bffe7d66e0caaafc9039e47425276a9116250e7fefbf0477d1a92e30`,
    // paint batch `ev_72b4ff8c34a6f197ced663bed99a010b3e8dd2e456ae851a355a5bede9e6a7cd`).
    // A one-record staged body carries no record 1, so the active state
    // paints nothing instead of inventing a second record (ADR-0003).
    // Per-sheet rendered pair stays OPEN (`docs/messenger-frame-states.md`).
    #[test]
    fn messenger_single_record_control_has_no_active_frame() {
        let mut figure = AvatarFigure::default();
        figure.push_layer(crate::avatar::FigureLayer {
            image: o2jam_render::Rgb555Image::decode(&[0u8; 8], 2, 2)
                .expect("single-record fixture"),
            dx: 0,
            dy: 0,
            colorkey: 0xFFFF,
            covered: Vec::new(),
        });
        assert_eq!(MessengerFrame::Hover.record(&figure), Some(0));
        assert_eq!(
            MessengerFrame::Active.record(&figure),
            None,
            "no invented frame 1 where the staged art has one record"
        );
    }
}
