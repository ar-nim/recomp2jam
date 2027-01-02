//! Dialog control frame states: rest, hover, and active.
//!
//! The exe's control frame machine is statically pinned (7.55
//! `FUN_004f60c0`, `FUN_004f6a30`, `FUN_004f6e20`, `FUN_004f6fd0`,
//! `FUN_004f7130`, `FUN_0042f5a0(6)`, `FUN_0042f7c0`, `FUN_0042f810`;
//! `docs/dialog-frame-states.md`): kind 0 push buttons hover on record
//! 0 and hold record 1; kind `0xa000` toggles a per-control `+0x60`
//! latch on press; kind `0x1000` latches record 1 until the owner
//! clears the radio group. Qualified rendered A/B packs remain absent,
//! so no pixel-equality claim is made.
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
    /// Per-control `+0x60` latch bits (kind `0xa000` toggles, kind
    /// `0x1000` radio selections). The exe stores one word per
    /// control, so two latched controls coexist until the dialog is
    /// closed or the owner clears a radio sibling.
    latched: Vec<(DialogHost, u32)>,
}

impl DialogFrameState {
    /// Kinds whose press arm changes the persistent `+0x60` control
    /// state: `0xa000` toggles the latch on each press, `0x1000` latches
    /// it once until the owner clears the radio group (`FUN_004f6a30`,
    /// fresh evidence
    /// `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`).
    const fn toggles_on_press(code: u32) -> bool {
        code & 0xf000 == 0xa000
    }

    const fn latches_on_press(code: u32) -> bool {
        code & 0xf000 == 0x1000
    }

    /// Whether this control's `+0x60` latch is set.
    #[must_use]
    fn is_latched(&self, host: DialogHost, code: u32) -> bool {
        self.latched.contains(&(host, code))
    }

    /// Arm one control on pointer-down.
    pub(super) fn arm_press(&mut self, host: DialogHost, code: u32) {
        let entry = (host, code);
        if Self::toggles_on_press(code) {
            if let Some(index) = self.latched.iter().position(|&item| item == entry) {
                self.latched.remove(index);
            } else {
                self.latched.push(entry);
            }
        } else if Self::latches_on_press(code) && !self.is_latched(host, code) {
            self.latched.push(entry);
        }
        self.pressed = Some(entry);
    }

    /// Set one control's latch without a pointer press (owner init:
    /// `FUN_00433b60(0x25201003)` calls `FUN_004f72b0(1)` for 3KEY on
    /// the Key sheet open).
    pub(super) fn set_latched(&mut self, host: DialogHost, code: u32) {
        if !self.is_latched(host, code) {
            self.latched.push((host, code));
        }
    }

    /// Clear one control's latch (the owner's radio-group clear or a
    /// refused key-test click's own clear).
    pub(super) fn clear_latched(&mut self, host: DialogHost, code: u32) {
        self.latched.retain(|&item| item != (host, code));
    }

    /// Clear every latch and held press owned by one dialog host. The
    /// exe destroys a dialog's controls on close (`FUN_00476330`) and
    /// remounts fresh controls on open, so no `+0x60` word survives a
    /// close/reopen or a sheet remount.
    pub(super) fn clear_host(&mut self, host: DialogHost) {
        self.latched.retain(|&(item_host, _)| item_host != host);
        if self.pressed.is_some_and(|(item_host, _)| item_host == host) {
            self.pressed = None;
        }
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
        if self.is_latched(host, code) {
            return DialogControlFrame::Active;
        }
        if self.pressed == Some((host, code)) {
            // A kind-`0xa000` press that clears the latch paints rest
            // (`FUN_0042f810`); a kind-`0x1000` radio does not clear by
            // press. Both are handled by the latch check above.
            if Self::toggles_on_press(code) {
                return DialogControlFrame::Rest;
            }
            return DialogControlFrame::Active;
        }
        if hovered == Some(code) {
            DialogControlFrame::Hover
        } else {
            DialogControlFrame::Rest
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Exe QuitConfirm OK is code `0x22200002` (kind `0`). `FUN_004f60c0`
    /// maps kind 0 to style 6 (`FUN_0042f5a0(6)`): base frame arg
    /// `+0x168 = 0`, current `+0x164 = 0`, so the control paints no
    /// record at rest (the staged rest face shows). The hover enter
    /// `FUN_004f6fd0` calls `FUN_0042f850` (`+0x164 = +0x168 + 1 = 1`),
    /// which `FUN_0042f870` paints as record 0. The separate press arm
    /// `FUN_004f6a30(0)` sets `+0x60 = 1` and calls `FUN_0042f7c0`
    /// (`+0x164 = +0x148 + 1`); style 6's `FUN_0042f5a0(6)` decremented
    /// `+0x148` from the two-record body count to 1, so the held frame
    /// arg is 2 and the painted record is 1 (`docs/create-room-click-
    /// model.md` §1). Release `FUN_004f6e20` calls `FUN_0042f850` (hover
    /// record 0) while `+0x60 == 0`; hover-leave `FUN_004f7130` calls
    /// `FUN_0042f810` (rest base). Kind `0x1000` uses the same style 6
    /// setup and press arm, but its release has no reset arm: it latches
    /// the held record until the owner clears the radio group. Fresh
    /// evidence:
    /// `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`
    /// (`FUN_004f60c0`, `FUN_004f6a30`, `FUN_004f6e20`, `FUN_004f6fd0`,
    /// `FUN_004f7130`, `FUN_0042f810`),
    /// `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5`
    /// (`FUN_0042f850`, `FUN_0042f870`, `FUN_0042f7c0`, `FUN_0042f5a0`).
    #[test]
    fn rest_control_repaints_no_record() {
        const QUIT_OK_CODE: u32 = 0x2220_0002;
        let state = DialogFrameState::default();
        assert_eq!(
            state.frame_for(DialogHost::QuitConfirm, None, QUIT_OK_CODE),
            DialogControlFrame::Rest
        );
        assert_eq!(DialogControlFrame::Rest.record(), None);
    }

    /// Exe: hover enter `FUN_004f6fd0` -> `FUN_0042f850` sets frame arg
    /// `+0x168 + 1`; for kind 0 style 6 (`FUN_0042f5a0(6)`) base is 0,
    /// so `FUN_0042f870` paints record `frame - 1 = 0`. Fresh evidence:
    /// `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`,
    /// `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5`.
    #[test]
    fn hovered_control_repaints_the_first_record() {
        const QUIT_OK_CODE: u32 = 0x2220_0002;
        let state = DialogFrameState::default();
        assert_eq!(
            state.frame_for(DialogHost::QuitConfirm, Some(QUIT_OK_CODE), QUIT_OK_CODE),
            DialogControlFrame::Hover
        );
        assert_eq!(DialogControlFrame::Hover.record(), Some(0));
    }

    /// Exe: press `FUN_004f6a30(0)` for kind 0 sets `+0x60` and calls
    /// `FUN_0042f7c0`; style 6's `+0x148` is 1 for a two-record body,
    /// so frame arg `+0x164 = +0x148 + 1 = 2` paints record 1. Fresh
    /// evidence:
    /// `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`,
    /// `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5`.
    #[test]
    fn held_press_arms_the_active_record_over_hover() {
        const QUIT_OK_CODE: u32 = 0x2220_0002;
        let mut state = DialogFrameState::default();
        state.arm_press(DialogHost::QuitConfirm, QUIT_OK_CODE);
        assert_eq!(
            state.frame_for(DialogHost::QuitConfirm, Some(QUIT_OK_CODE), QUIT_OK_CODE),
            DialogControlFrame::Active
        );
        assert_eq!(DialogControlFrame::Active.record(), Some(1));
    }

    /// Exe: a kind-0 push button's release arm `FUN_004f6e20` calls
    /// `FUN_0042f850` (hover record 0) while `+0x60 == 0`; a kind-0x1000
    /// radio control has no release reset, so it keeps the latched held
    /// record until its owner clears the group. Fresh evidence:
    /// `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`,
    /// `ev_f98ea90a800dce1b00b7e23a946d12142efe6b0b8abeb79fa6d2a247858110c5`.
    #[test]
    fn release_returns_the_control_to_hover() {
        const QUIT_OK_CODE: u32 = 0x2220_0002;
        let mut state = DialogFrameState::default();
        state.arm_press(DialogHost::QuitConfirm, QUIT_OK_CODE);
        state.release();
        assert_eq!(
            state.frame_for(DialogHost::QuitConfirm, Some(QUIT_OK_CODE), QUIT_OK_CODE),
            DialogControlFrame::Hover
        );

        let mut radio = DialogFrameState::default();
        radio.arm_press(DialogHost::QuitConfirm, 0x1234);
        radio.release();
        assert_eq!(
            radio.frame_for(DialogHost::QuitConfirm, None, 0x1234),
            DialogControlFrame::Active,
            "kind 0x1000 latches the held record across release"
        );
    }

    /// CONFIRMED — per-control ownership in the pump `FUN_00476330` (VA
    /// `0x476330`, file `0x76330`): its dialog pointer local is stack slot
    /// `[EBP-0x128]`, zeroed on every pump call at VA `0x47636d` (not a
    /// persistent pointer); `this+0x178` holds the last command code (VA
    /// `0x4766c0`). Constructed dialogs append to vector `this+0xf70` (VA
    /// `0x4777bd`) and command 100 destroys/pops from it (VAs
    /// `0x4774f2`-`0x47758d`), so several dialogs stay open at once. Each
    /// control owns its own `+0x60` press word, and this selector keys state
    /// by `(host, code)`, so a press on one sheet cannot light another.
    /// Fresh assembly read: `ev_cf34a7fa7a8130cd9d5e122d6acb9f02d9ac0897a6f599c94c2b895b553b6cd1`.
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

    /// Exe: each control owns its own `+0x60` latch (`FUN_004f6a30`,
    /// VA `0x4f6a30`), so a latched KEYTEST (`0x2520a005`, kind
    /// `0xa000`) and a latched 7KEY radio (`0x25201004`, kind `0x1000`)
    /// coexist; toggling one does not clear the other. Dialog close
    /// destroys the controls (`FUN_00476330`), so closing clears every
    /// latch and the reopened sheet starts at rest. Fresh evidence:
    /// `ev_6ff9539467c707da11885e58953d5cfddc028b388909ee1899520859331ff2f4`,
    /// `ev_efccd914a1daf965fd5704fae08113b55b51956f7b5619efb3797084f9f70c67`.
    #[test]
    fn latches_are_per_control_and_clear_on_dialog_close() {
        const KEYTEST: u32 = 0x2520_a005;
        const SEVEN_KEY: u32 = 0x2520_1004;
        let mut state = DialogFrameState::default();
        state.arm_press(DialogHost::Options, KEYTEST);
        state.release();
        assert_eq!(
            state.frame_for(DialogHost::Options, None, KEYTEST),
            DialogControlFrame::Active
        );
        state.arm_press(DialogHost::Options, SEVEN_KEY);
        state.release();
        assert_eq!(
            state.frame_for(DialogHost::Options, None, KEYTEST),
            DialogControlFrame::Active,
            "a second latched control must not clear KEYTEST"
        );
        assert_eq!(
            state.frame_for(DialogHost::Options, None, SEVEN_KEY),
            DialogControlFrame::Active
        );
        state.arm_press(DialogHost::Options, KEYTEST);
        state.release();
        assert_eq!(
            state.frame_for(DialogHost::Options, None, KEYTEST),
            DialogControlFrame::Rest,
            "the KEYTEST toggle clears only its own latch"
        );
        assert_eq!(
            state.frame_for(DialogHost::Options, None, SEVEN_KEY),
            DialogControlFrame::Active
        );
        state.clear_host(DialogHost::Options);
        assert_eq!(
            state.frame_for(DialogHost::Options, None, SEVEN_KEY),
            DialogControlFrame::Rest,
            "dialog close clears the remaining latches"
        );
        assert_eq!(state, DialogFrameState::default());
    }
}
