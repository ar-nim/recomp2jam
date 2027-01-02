//! Dialog control frame states: rest, hover, and active.
//!
//! `docs/hover.md` pins the exe's button language on room and planet
//! chrome. The qualified dialog packs carry rest frames only (spec
//! #316 story 17), so applying that language to dialog buttons is a
//! labeled stand-in. `docs/dialog-frame-states.md` names every sheet
//! whose states stay OPEN and the capture needed to pin them.
//!
//! Keeping the state here, apart from `ScreenGame`, lets the frame
//! choice be tested without a display or game data. The painter gets
//! the chosen record; geometry still comes from staged `.bnd` rects.

/// Which open dialog owns a pressed control. Pairing the press with
/// its host stops a stale press from lighting the next sheet that
/// happens to reuse the same control code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DialogHost {
    /// Planet quit-confirm (`Dialog_Question1`).
    QuitConfirm,
    /// Planet options tabs (`Dialog_Option_*`).
    Options,
    /// Relay-unavailable one-OK sheet (`Dialog_Information`).
    RelayDown,
    /// Refused channel-enter one-OK sheet.
    ChannelRefused,
    /// Room create sheet.
    RoomCreate,
    /// Room password sheet.
    RoomPassword,
    /// Room whisper peer picker.
    WhisperSheet,
    /// Room conference sheet (`Dialog_Conference`).
    ConferenceSheet,
    /// Room 07DA poll-starve one-OK sheet.
    RoomFuse,
    /// MyRoom Messenger liveness one-OK sheet.
    MessengerLiveness,
    /// Item-shop BUYITEM O2CASH shortfall (`Dialog_Question1`, OK/CANCEL).
    ShopChargeConfirm,
    /// Change-nickname sheet (`Dialog_ChangeNickName`), mounted by a
    /// 5033 answer over Shop or MyRoom.
    ChangeNickname,
}

/// One control's frame state. Rest leaves the staged stack alone,
/// hover repaints record 0, and active (press held) repaints record 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum DialogControlFrame {
    /// No pointer or press on the control.
    #[default]
    Rest,
    /// Pointer on the control: full-colour body frame 0.
    Hover,
    /// Press held on the control: body frame 1.
    Active,
}

impl DialogControlFrame {
    /// Staged record the state repaints (`None` keeps the rest stack).
    #[must_use]
    pub(super) const fn record(self) -> Option<usize> {
        match self {
            Self::Rest => None,
            Self::Hover => Some(0),
            Self::Active => Some(1),
        }
    }
}

/// Pointer/press arm for the open dialog's controls.
#[derive(Debug, Default, PartialEq)]
pub(super) struct DialogFrameState {
    pressed: Option<(DialogHost, u32)>,
}

impl DialogFrameState {
    /// Arm one control on pointer-down.
    pub(super) fn arm_press(&mut self, host: DialogHost, code: u32) {
        self.pressed = Some((host, code));
    }

    /// Held press while the pointer is down on the control.
    #[must_use]
    pub(super) const fn held(&self) -> Option<(DialogHost, u32)> {
        self.pressed
    }

    /// Drop the held press on release or dismissal.
    pub(super) fn release(&mut self) {
        self.pressed = None;
    }

    /// Resolve one control's state. A held press wins over hover;
    /// an active control does not revert on hover, matching the
    /// active-tab rule in `docs/hover.md`.
    #[must_use]
    pub(super) fn frame_for(
        &self,
        host: DialogHost,
        hovered: Option<u32>,
        code: u32,
    ) -> DialogControlFrame {
        if self.pressed == Some((host, code)) {
            DialogControlFrame::Active
        } else if hovered == Some(code) {
            DialogControlFrame::Hover
        } else {
            DialogControlFrame::Rest
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// OPEN DEVIATION — dialog frame states are a labelled stand-in
    /// (`docs/dialog-frame-states.md`); exe style records come from
    /// `FUN_0042f5a0`/`FUN_0042f850`/`FUN_0042f7c0` (`ev_ab4dbb06…`).
    /// Next evidence step: per-sheet A/B capture.
    #[test]
    fn rest_control_repaints_no_record() {
        let state = DialogFrameState::default();
        assert_eq!(
            state.frame_for(DialogHost::QuitConfirm, None, 0x1234),
            DialogControlFrame::Rest
        );
        assert_eq!(DialogControlFrame::Rest.record(), None);
    }

    /// OPEN DEVIATION — generic dialog hover record 0 is a stand-in;
    /// exe hover record is rest+1 (`FUN_0042f850`, `ev_ab4dbb06…`).
    /// Next evidence step: per-sheet A/B capture.
    #[test]
    fn hovered_control_repaints_the_first_record() {
        let state = DialogFrameState::default();
        assert_eq!(
            state.frame_for(DialogHost::QuitConfirm, Some(0x1234), 0x1234),
            DialogControlFrame::Hover
        );
        assert_eq!(DialogControlFrame::Hover.record(), Some(0));
    }

    /// OPEN DEVIATION — generic dialog active record 1 is a stand-in;
    /// exe held face model `FUN_0042f7c0`/`FUN_00416250` (`ev_ab4dbb06…`).
    /// Next evidence step: per-sheet A/B capture.
    #[test]
    fn held_press_arms_the_active_record_over_hover() {
        let mut state = DialogFrameState::default();
        state.arm_press(DialogHost::QuitConfirm, 0x1234);
        assert_eq!(
            state.frame_for(DialogHost::QuitConfirm, Some(0x1234), 0x1234),
            DialogControlFrame::Active
        );
        assert_eq!(DialogControlFrame::Active.record(), Some(1));
    }

    /// OPEN DEVIATION — release returns to generic hover record 0; dialog
    /// frame states stand-in (`docs/dialog-frame-states.md`). Next
    /// evidence step: per-sheet A/B capture.
    #[test]
    fn release_returns_the_control_to_hover() {
        let mut state = DialogFrameState::default();
        state.arm_press(DialogHost::QuitConfirm, 0x1234);
        state.release();
        assert_eq!(
            state.frame_for(DialogHost::QuitConfirm, Some(0x1234), 0x1234),
            DialogControlFrame::Hover
        );
    }

    /// CONFIRMED — the pump `FUN_00476330` (VA `0x476330`, file `0x76330`,
    /// fresh REA
    /// `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`)
    /// keeps one active dialog object pointer (`local_12c`) and constructs a
    /// class only while that pointer is null; it does not destroy a live
    /// dialog on a message-type change. Destruction runs on close type 100
    /// and when the show call (`+0x58`) returns 0, and the pointer clears
    /// then. Each dialog object owns its controls' press state (`FUN_00433ba0`,
    /// `FUN_00434f10`, `FUN_0043adb0`, ...), so a press held on one sheet
    /// cannot light another.
    #[test]
    fn press_on_another_host_does_not_light_the_open_sheet() {
        let mut state = DialogFrameState::default();
        state.arm_press(DialogHost::Options, 0x1234);
        assert_eq!(
            state.frame_for(DialogHost::QuitConfirm, None, 0x1234),
            DialogControlFrame::Rest,
            "a stale press must not repaint a different sheet"
        );
    }
}
