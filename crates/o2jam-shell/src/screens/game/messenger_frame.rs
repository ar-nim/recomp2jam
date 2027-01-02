//! Per-control rest, hover and press frame machine for the six parked
//! Messenger sheets, ported from O2Jam 7.55 statics (`OTwo.exe` sha256
//! `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`).
//!
//! Spec summary (own words; offsets on the control object unless noted):
//! - Kind setup `FUN_004f60c0` switches on `code & 0xf000` and calls
//!   `FUN_0042f5a0(style)` (`+0x154`): kinds 0, `0x1000`, `0x6000`, `0x7000`,
//!   `0xa000` -> style 6; kind `0xb000` -> style 7; kind `0x2000` -> style 1
//!   then `FUN_0042f910(1)` which writes only rest base `+0x168 = 1` (current
//!   frame word `+0x164` stays 0); kinds `0x3000`/`0x8000`/`0x9000` -> style 1;
//!   kinds `0x4000`/`0xc000` -> style 2; kind `0x5000` -> style 4; kinds
//!   `0xd000`..`0xf000` have no arm. `FUN_0042fc10`/`FUN_0042fc70` seed cap
//!   `+0x148` from the figure's `u16` record count (`+0x11c` via `FUN_0041e140`
//!   and `FUN_0042f760`); `FUN_0042f5a0` decrements nonzero `+0x148` once for
//!   styles 5..=7 and sets `+0x168` and `+0x164` (style 1/4 -> 0/0, style 2/7
//!   -> 1/1, style 6 -> 0/0).
//! - Modeled per-control fields are `+0x60` (press word), `+0x148` (cap),
//!   `+0x168` (rest base), `+0x164` (current frame word) and `+0x154` (style),
//!   assuming enabled `+0x58 != 0`. Event dispatch `FUN_004f6760` routes
//!   message 1 to press `FUN_004f69f0` -> `FUN_004f6a30(0)`, message 2 to
//!   release `FUN_004f6e20`, message `0xb` to hover enter `FUN_004f6fd0` and
//!   message `0xc` to hover leave `FUN_004f7130`. Frame helpers:
//!   `FUN_0042f7c0` (`+0x164 = +0x148 + 1` for styles 5..=7), `FUN_0042f810`
//!   (`+0x164 = +0x168`), `FUN_0042f850` (`+0x164 = +0x168 + 1`), `FUN_0042f870`
//!   (set/clamp `+0x164`, optional `+0x168`/`+0x148` update when arg 2 != 0),
//!   `FUN_0042f910` (`+0x168` only, `-1` selects `+0x148`), `FUN_0042f9b0`
//!   (advance `+0x164` by step, wrapping to `+0x168` above `+0x148` or clamping
//!   to `+0x148` below `+0x168` when `+0x148 != 0`) and `FUN_0042f400` frame-word
//!   part (set `+0x164 = +0x168`, then for arg 3 == 0 add 1 and wrap to `+0x168`
//!   when above `+0x148`). Animation timer fields in `FUN_0042f400` are outside
//!   this record selector.
//! - Paint `FUN_0042fff0` (class word `+0x14`) for classes 1/2 calls
//!   `FUN_0041e0f0(frame_word - 1)` and `FUN_0041df80`. `FUN_0041e0f0` writes
//!   the image record index `+0x134` only when unsigned `frame_word - 1` is
//!   below `u16(+0x11c)`; `FUN_0041df80` draws it using the `0x14`-byte-stride
//!   record table `+0x48` for anchors. Class 3 instead calls `FUN_0042eba0`
//!   (stores frame word at `+0x54`) and `FUN_0042ebc0` (reads `+0x54 - 1`), so
//!   the selected record is still `frame_word - 1`. When `+0x164` is 0 or
//!   `+0x164 - 1` is outside the figure, `record` returns `None` rather than
//!   repainting a layer the selector did not select (ADR-0003).
//! - Dialog pump `FUN_00476330` (VA `0x476330`): the dialog pointer local is
//!   stack slot `[EBP-0x128]`, zeroed at VA `0x47636d` on every pump call.
//!   `this+0x178` stores the last command code (VA `0x4766c0`). Constructed
//!   dialogs are appended to the pointer vector at `this+0xf70`
//!   (`FUN_0047f110` call at VA `0x4777bd`); command 100 destroys and pops
//!   from that vector (VAs `0x4774f2`-`0x47758d`). Several dialogs can stay
//!   open at once. State is per control: each control owns its `+0x60` and
//!   `+0x164` fields, so entries key by `(sheet, code)` and hover input is
//!   sheet-scoped `Option<(MessengerSheet, u32)>`.
//!
//! Fresh REA evidence (`batch_decompile` / assembly on the sha256 above):
//! `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
//! `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`,
//! `ev_323090080010388ac7d21a4cb136e47c86bb40bf640f3627bbbc1be61505c058`,
//! `ev_d0555a43f9e2e0f737a8f8ad45553961512c50d9a80fba3e2a05bad290186fb3`,
//! `ev_ab12f721fcb15fc9ffcb859e786b1f07c130229797f48c99a3a0b2986b641fb8`,
//! `ev_c60ebcd20413b00af1774fa73a76f2d78b4ee483a9f926bd05e2f0ced6857cbb`,
//! `ev_cf34a7fa7a8130cd9d5e122d6acb9f02d9ac0897a6f599c94c2b895b553b6cd1`.
//!
//! Reachability: no Messenger sheet is mounted live (`N-MOUNT`). Neither
//! `MessengerFrameState` nor `paint_messenger_frame_record` has a production
//! caller from `ScreenGame` input/paint; guards here are tier-0 seam guards.
//! Live closure needs a qualified mount pack plus live input/paint wiring
//! (`docs/messenger-frame-states.md`).

use crate::avatar::AvatarFigure;
use crate::staging::MessengerSheet;

/// Sentinel for the `-1` argument of `FUN_0042f910`/`FUN_0042f870`.
const FRAME_CAP_SENTINEL: u32 = u32::MAX;

/// Logical pointer/flag phase for one control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MessengerFramePhase {
    /// `+0x60` clear and no sheet-matching pointer hover.
    #[default]
    Rest,
    /// `+0x60` clear and pointer hover on this control on this sheet.
    Hover,
    /// Per-control `+0x60` word is nonzero.
    Active,
}

/// Exe style setup (`+0x154`, `+0x168`, initial `+0x164`) selected by
/// `FUN_004f60c0` from the control kind `code & 0xf000`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FrameSetup {
    /// Style at `+0x154`; 0 when no kind arm runs `FUN_0042f5a0`.
    style: u8,
    /// Rest base `+0x168` after kind setup (including `FUN_0042f910(1)`).
    rest_base: u32,
    /// Current frame word `+0x164` left by kind setup.
    initial_frame: u32,
}

impl FrameSetup {
    /// `FUN_004f60c0` kind switch + `FUN_0042f5a0` + kind-`0x2000`
    /// `FUN_0042f910(1)` (`ev_c0f1bd7b…`, `ev_d4729d74…`).
    fn from_code(code: u32) -> Self {
        let (style, rest_base, initial_frame) = match code & 0xf000 {
            0x0000 | 0x1000 | 0x6000 | 0x7000 | 0xa000 => (6, 0, 0),
            0xb000 => (7, 1, 1),
            // FUN_0042f910(1) writes +0x168 only; +0x164 stays 0.
            0x2000 => (1, 1, 0),
            0x3000 | 0x8000 | 0x9000 => (1, 0, 0),
            0x4000 | 0xc000 => (2, 1, 1),
            0x5000 => (4, 0, 0),
            _ => (0, 0, 0),
        };
        Self {
            style,
            rest_base,
            initial_frame,
        }
    }

    /// Cap `+0x148` after `FUN_0042f5a0`: the figure record count
    /// (`+0x11c` via `FUN_0042f760`) decremented once for styles 5..=7.
    fn record_cap(self, records: usize) -> u32 {
        let records = u32::try_from(records).unwrap_or(u32::MAX);
        if records != 0 && matches!(self.style, 5..=7) {
            records - 1
        } else {
            records
        }
    }
}

/// One control's exe state words (`+0x60`, `+0x148`, `+0x168`, `+0x164`,
/// `+0x154`), updated by the event handlers in `FUN_004f6760`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ControlFrameMachine {
    sheet: MessengerSheet,
    code: u32,
    style: u8,
    cap: u32,
    rest_base: u32,
    frame_word: u32,
    pressed: bool,
}

impl ControlFrameMachine {
    fn new(sheet: MessengerSheet, code: u32, records: usize) -> Self {
        let setup = FrameSetup::from_code(code);
        Self {
            sheet,
            code,
            style: setup.style,
            cap: setup.record_cap(records),
            rest_base: setup.rest_base,
            frame_word: setup.initial_frame,
            pressed: false,
        }
    }

    fn kind(self) -> u32 {
        self.code & 0xf000
    }

    /// `FUN_0042f910` (`+0x168` only; `u32::MAX` is `-1` -> `+0x148`).
    fn set_rest_base(&mut self, value: u32) {
        self.rest_base = if value == FRAME_CAP_SENTINEL {
            self.cap
        } else {
            value
        };
    }

    /// `FUN_0042f7c0` (current frame = cap + 1 for styles 5..=7).
    fn set_press_frame(&mut self) {
        if matches!(self.style, 5..=7) {
            self.frame_word = self.cap.wrapping_add(1);
        }
    }

    /// `FUN_0042f810` (`+0x164 = +0x168`).
    fn restore_rest_frame(&mut self) {
        self.frame_word = self.rest_base;
    }

    /// `FUN_0042f850` (`+0x164 = +0x168 + 1`).
    fn select_hover_frame(&mut self) {
        self.frame_word = self.rest_base.wrapping_add(1);
    }

    /// `FUN_0042f870`: set `+0x164` (`u32::MAX` selects cap), optionally update
    /// `+0x168` and `+0x148` when `base_and_cap` is nonzero, then clamp to cap.
    fn set_frame_clamped(&mut self, value: u32, base_and_cap: u32) {
        self.frame_word = if value == FRAME_CAP_SENTINEL {
            self.cap
        } else {
            value
        };
        if base_and_cap != 0 {
            self.rest_base = self.frame_word;
            self.cap = base_and_cap;
        }
        if self.cap < self.frame_word {
            self.frame_word = self.cap;
        }
    }

    /// `FUN_0042f9b0(1)` frame-word arithmetic when `+0x148 != 0`.
    fn step_frame(&mut self) {
        if self.cap != 0 {
            let next = self.frame_word.wrapping_add(1);
            if self.cap < next {
                self.frame_word = self.rest_base;
            } else if next < self.rest_base {
                self.frame_word = self.cap;
            } else {
                self.frame_word = next;
            }
        }
    }

    /// `FUN_0042f400` frame-word effect for the press calls
    /// (`arg 3 == 0`): `+0x164 = +0x168 + 1`, wrapping to `+0x168` if above cap.
    fn restart_frame_sequence(&mut self) {
        self.frame_word = self.rest_base.wrapping_add(1);
        if self.cap < self.frame_word {
            self.frame_word = self.rest_base;
        }
    }

    /// Press `FUN_004f6a30(0)` from `FUN_004f69f0` (`+0x58 != 0`).
    fn press(&mut self) {
        match self.kind() {
            0x0000 => {
                self.pressed = true;
                self.set_press_frame();
            }
            0x1000 | 0xb000 => {
                if !self.pressed {
                    self.pressed = true;
                    self.set_press_frame();
                }
            }
            0x2000 => {
                self.step_frame();
                self.pressed = !self.pressed;
                if self.pressed {
                    self.set_frame_clamped(3, 0);
                }
            }
            0x3000 | 0x4000 => {
                self.step_frame();
                self.pressed = !self.pressed;
            }
            0x5000 | 0x6000 | 0x8000 => {
                if self.pressed {
                    return;
                }
                self.pressed = true;
                match self.kind() {
                    0x5000 => {
                        self.set_rest_base(FRAME_CAP_SENTINEL);
                        self.restart_frame_sequence();
                    }
                    0x6000 => self.restart_frame_sequence(),
                    _ => self.step_frame(),
                }
            }
            0x7000 => {
                self.pressed = !self.pressed;
                if self.pressed {
                    self.set_press_frame();
                } else {
                    self.set_frame_clamped(0, 1);
                }
            }
            0xa000 => {
                self.pressed = !self.pressed;
                if self.pressed {
                    self.set_press_frame();
                } else {
                    self.restore_rest_frame();
                }
            }
            0xc000 => {
                self.pressed = true;
                self.step_frame();
                if self.frame_word % 3 == 1 {
                    self.set_frame_clamped(self.frame_word.wrapping_add(2), 0);
                } else if self.frame_word % 3 == 2 {
                    self.set_frame_clamped(self.frame_word.wrapping_add(1), 0);
                }
            }
            _ => {}
        }
    }

    /// Release `FUN_004f6e20`. Only kinds with an explicit arm write
    /// `+0x60` or `+0x164`; notably `0x1000`/`0xb000`/`0x5000`/`0x6000`
    /// (while set)/`0x8000` keep `+0x60` set across release.
    fn release(&mut self) {
        match self.kind() {
            0x0000 => {
                self.pressed = false;
                self.select_hover_frame();
            }
            0x2000 | 0x7000 => {
                if !self.pressed {
                    self.select_hover_frame();
                }
            }
            0x6000 => {
                if !self.pressed {
                    self.set_press_frame();
                }
            }
            0xa000 if !self.pressed && self.cap != 0 => {
                self.select_hover_frame();
            }
            0xc000 => {
                self.pressed = false;
                if self.frame_word == self.cap {
                    self.set_rest_base(1);
                    self.set_frame_clamped(1, 0);
                } else {
                    self.step_frame();
                    self.set_rest_base(self.frame_word);
                }
            }
            _ => {}
        }
    }

    /// Hover enter `FUN_004f6fd0`.
    fn hover_enter(&mut self) {
        match self.kind() {
            0x0000 | 0xc000 => self.select_hover_frame(),
            0x1000 | 0x2000 | 0x7000 | 0xb000 => {
                if !self.pressed {
                    self.select_hover_frame();
                }
            }
            0x6000 => {
                if !self.pressed {
                    self.set_press_frame();
                }
            }
            0xa000 if !self.pressed && self.cap != 0 => {
                self.select_hover_frame();
            }
            _ => {}
        }
    }

    /// Hover leave `FUN_004f7130`.
    fn hover_leave(&mut self) {
        match self.kind() {
            0x0000 => self.restore_rest_frame(),
            0x1000 | 0x2000 | 0x6000 | 0x7000 | 0xa000 | 0xb000 => {
                if !self.pressed {
                    self.restore_rest_frame();
                }
            }
            0xc000 => {
                if !self.pressed {
                    self.restore_rest_frame();
                } else {
                    self.set_frame_clamped(self.frame_word.wrapping_sub(1), 0);
                }
            }
            _ => {}
        }
    }
}

/// Resolved snapshot for one control: logical phase plus current frame
/// word `+0x164` used by paint `FUN_0042fff0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessengerFrame {
    phase: MessengerFramePhase,
    frame_word: u32,
}

impl MessengerFrame {
    /// Logical phase (`+0x60` set, else sheet-scoped hover, else rest).
    #[must_use]
    pub const fn phase(self) -> MessengerFramePhase {
        self.phase
    }

    /// Staged record selected by paint `FUN_0042fff0`: `+0x164 - 1` for
    /// classes 1/2 through `FUN_0041e0f0` and for class 3 through
    /// `FUN_0042eba0`/`FUN_0042ebc0` (`+0x54 - 1`). Returns `None` when
    /// `+0x164` is 0 or that record is absent from `figure`, so no layer
    /// outside the figure is claimed (ADR-0003).
    #[must_use]
    pub fn record(self, figure: &AvatarFigure) -> Option<usize> {
        let index = self.frame_word.checked_sub(1)?;
        let index = usize::try_from(index).ok()?;
        figure.layer(index).map(|_| index)
    }
}

/// Per-control frame machines for parked Messenger sheets, keyed by
/// `(sheet, control code)` because each control object owns its `+0x60`
/// and `+0x164` words while dialogs coexist in pump vector `this+0xf70`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MessengerFrameState {
    controls: Vec<ControlFrameMachine>,
}

impl MessengerFrameState {
    fn position(&self, sheet: MessengerSheet, code: u32) -> Option<usize> {
        self.controls
            .iter()
            .position(|c| c.sheet == sheet && c.code == code)
    }

    fn entry_mut(
        &mut self,
        sheet: MessengerSheet,
        code: u32,
        records: usize,
    ) -> &mut ControlFrameMachine {
        let index = self.position(sheet, code).unwrap_or_else(|| {
            self.controls
                .push(ControlFrameMachine::new(sheet, code, records));
            self.controls.len() - 1
        });
        &mut self.controls[index]
    }

    /// Pointer-down `FUN_004f69f0` -> `FUN_004f6a30(0)` (`records` is the
    /// control figure's record count `+0x11c`).
    pub fn arm_press(&mut self, sheet: MessengerSheet, code: u32, records: usize) {
        self.entry_mut(sheet, code, records).press();
    }

    /// Release message 2 -> `FUN_004f6e20` on one `(sheet, code)` control.
    pub fn release(&mut self, sheet: MessengerSheet, code: u32, records: usize) {
        self.entry_mut(sheet, code, records).release();
    }

    /// Hover-enter message `0xb` -> `FUN_004f6fd0` on one control.
    pub fn hover_enter(&mut self, sheet: MessengerSheet, code: u32, records: usize) {
        self.entry_mut(sheet, code, records).hover_enter();
    }

    /// Hover-leave message `0xc` -> `FUN_004f7130` on one control.
    pub fn hover_leave(&mut self, sheet: MessengerSheet, code: u32, records: usize) {
        self.entry_mut(sheet, code, records).hover_leave();
    }

    /// Snapshot for `(sheet, code)`. `hovered` is sheet-scoped
    /// (`Option<(sheet, hovered_code)>`), so a hover on another sheet's
    /// reused code never counts as hover here. Before the first event the
    /// control's `+0x164` is its setup initial frame word.
    #[must_use]
    pub fn frame_for(
        &self,
        sheet: MessengerSheet,
        hovered: Option<(MessengerSheet, u32)>,
        code: u32,
    ) -> MessengerFrame {
        let (pressed, frame_word) = self
            .position(sheet, code)
            .map(|index| {
                let c = &self.controls[index];
                (c.pressed, c.frame_word)
            })
            .unwrap_or_else(|| (false, FrameSetup::from_code(code).initial_frame));
        let phase = if pressed {
            MessengerFramePhase::Active
        } else if hovered == Some((sheet, code)) {
            MessengerFramePhase::Hover
        } else {
            MessengerFramePhase::Rest
        };
        MessengerFrame { phase, frame_word }
    }
}

/// Exe-verified rendered record pin for one sheet. Every row stays `None`
/// until a qualified mount capture names the rest/hover/active records; the
/// guard in `staging/tests.rs` flips when a pin is claimed without it.
#[must_use]
pub const fn messenger_frame_exe_pin(_sheet: MessengerSheet) -> Option<&'static str> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screens::messenger_controls::main_chrome::{
        CHAT_TAB_FIRST_CODE, CLOSE_CODE, FRIEND_LIST_TAB_CODE,
    };
    use crate::screens::messenger_controls::note_rows;

    fn record_figure(records: usize) -> AvatarFigure {
        use crate::avatar::FigureLayer;
        let mut figure = AvatarFigure::default();
        for _ in 0..records {
            figure.push_layer(FigureLayer {
                image: o2jam_render::Rgb555Image::decode(&[0u8; 8], 2, 2).expect("record fixture"),
                dx: 0,
                dy: 0,
                colorkey: 0xFFFF,
                covered: Vec::new(),
            });
        }
        figure
    }

    fn two_record_figure() -> AvatarFigure {
        record_figure(2)
    }

    fn three_record_figure() -> AvatarFigure {
        record_figure(3)
    }

    fn single_record_figure() -> AvatarFigure {
        record_figure(1)
    }

    /// Exe: style-6 rest base `+0x168 = 0` and initial `+0x164 = 0` give
    /// `frame_word - 1 = -1`, which `FUN_0041e0f0` ignores (unsigned compare
    /// against `u16(+0x11c)`), so selector `record` is `None`. Kind `0x2000`
    /// setup leaves `+0x164 = 0` too. `docs/messenger-frame-states.md`,
    /// `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`,
    /// `ev_323090080010388ac7d21a4cb136e47c86bb40bf640f3627bbbc1be61505c058`.
    /// seam: behavior defined entirely by a seam contract (claim cites
    /// `docs/messenger-frame-states.md`, ADR-0003); selector has no runtime caller
    /// because no Messenger sheet is mounted (`N-MOUNT`). Next step: mount pack
    /// plus live selector/paint wiring with a boot-chain guard.
    #[test]
    fn messenger_rest_leaves_the_staged_stack_alone() {
        let state = MessengerFrameState::default();
        for code in [CLOSE_CODE, FRIEND_LIST_TAB_CODE, note_rows::FIRST_CODE] {
            let rest = state.frame_for(MessengerSheet::Main, None, code);
            assert_eq!(rest.phase(), MessengerFramePhase::Rest);
            assert_eq!(rest.record(&two_record_figure()), None);
        }
    }

    /// Exe: kind 0 (`code & 0xf000 == 0`, real `CLOSE_CODE`) is style 6
    /// (`+0x168=0`); hover enter `FUN_004f6fd0` -> `FUN_0042f850` writes
    /// `+0x164=1` (record 0); leave `FUN_004f7130` -> `FUN_0042f810` writes
    /// `+0x164=0` (no repaint). Kind `0xb000` (real `CHAT_TAB_FIRST_CODE`)
    /// is style 7 (`+0x168=1`): rest record 0, hover `+0x164=2` record 1,
    /// leave back to rest record 0. `FUN_0042fff0` -> `FUN_0041e0f0`
    /// (`ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
    /// `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`,
    /// `ev_323090080010388ac7d21a4cb136e47c86bb40bf640f3627bbbc1be61505c058`).
    /// seam: behavior defined entirely by a seam contract (claim cites
    /// `docs/messenger-frame-states.md`, ADR-0003); selector has no runtime caller
    /// because no Messenger sheet is mounted (`N-MOUNT`). Next step: mount pack
    /// plus live selector/paint wiring with a boot-chain guard.
    #[test]
    fn messenger_hover_selects_the_first_record_when_the_sheet_carries_it() {
        let two = two_record_figure();
        let three = three_record_figure();
        let mut state = MessengerFrameState::default();

        state.hover_enter(MessengerSheet::FriendAdd, CLOSE_CODE, two.len());
        let hover = state.frame_for(
            MessengerSheet::FriendAdd,
            Some((MessengerSheet::FriendAdd, CLOSE_CODE)),
            CLOSE_CODE,
        );
        assert_eq!(hover.phase(), MessengerFramePhase::Hover);
        assert_eq!(hover.frame_word, 1);
        assert_eq!(hover.record(&two), Some(0));
        assert_eq!(hover.record(&AvatarFigure::default()), None);

        state.hover_leave(MessengerSheet::FriendAdd, CLOSE_CODE, two.len());
        assert_eq!(
            state
                .frame_for(MessengerSheet::FriendAdd, None, CLOSE_CODE)
                .record(&two),
            None
        );

        let chat_rest = state.frame_for(MessengerSheet::Main, None, CHAT_TAB_FIRST_CODE);
        assert_eq!(chat_rest.frame_word, 1);
        assert_eq!(chat_rest.record(&three), Some(0));
        state.hover_enter(MessengerSheet::Main, CHAT_TAB_FIRST_CODE, three.len());
        let chat_hover = state.frame_for(
            MessengerSheet::Main,
            Some((MessengerSheet::Main, CHAT_TAB_FIRST_CODE)),
            CHAT_TAB_FIRST_CODE,
        );
        assert_eq!(chat_hover.frame_word, 2);
        assert_eq!(chat_hover.record(&three), Some(1));
        state.hover_leave(MessengerSheet::Main, CHAT_TAB_FIRST_CODE, three.len());
        assert_eq!(
            state
                .frame_for(MessengerSheet::Main, None, CHAT_TAB_FIRST_CODE)
                .record(&three),
            Some(0)
        );
    }

    /// Exe: press `FUN_004f6a30(0)` -> `FUN_0042f7c0` for styles 6/7 writes
    /// `+0x164 = +0x148 + 1`. Style 6/7 `+0x148` was decremented from record
    /// count: kind 0 on 2 records gives `+0x164=2` (record 1), kind `0x1000`
    /// on 3 records gives `+0x164=3` (record 2), kind `0xb000` on 3 records
    /// gives `+0x164=3` (record 2). Paint `FUN_0042fff0` -> `FUN_0041e0f0`.
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
    /// `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`,
    /// `ev_323090080010388ac7d21a4cb136e47c86bb40bf640f3627bbbc1be61505c058`.
    /// seam: behavior defined entirely by a seam contract (claim cites
    /// `docs/messenger-frame-states.md`, ADR-0003); selector has no runtime caller
    /// because no Messenger sheet is mounted (`N-MOUNT`). Next step: mount pack
    /// plus live selector/paint wiring with a boot-chain guard.
    #[test]
    fn messenger_held_press_selects_the_second_record_over_hover() {
        let two = two_record_figure();
        let three = three_record_figure();
        let mut push = MessengerFrameState::default();
        push.arm_press(MessengerSheet::Note, CLOSE_CODE, two.len());
        let active = push.frame_for(
            MessengerSheet::Note,
            Some((MessengerSheet::Note, CLOSE_CODE)),
            CLOSE_CODE,
        );
        assert_eq!(active.phase(), MessengerFramePhase::Active);
        assert_eq!(active.frame_word, 2);
        assert_eq!(active.record(&two), Some(1));

        let mut tab = MessengerFrameState::default();
        tab.arm_press(MessengerSheet::Main, FRIEND_LIST_TAB_CODE, three.len());
        let tab_active = tab.frame_for(
            MessengerSheet::Main,
            Some((MessengerSheet::Main, FRIEND_LIST_TAB_CODE)),
            FRIEND_LIST_TAB_CODE,
        );
        assert_eq!(tab_active.frame_word, 3);
        assert_eq!(tab_active.record(&three), Some(2));

        let mut chat = MessengerFrameState::default();
        chat.arm_press(MessengerSheet::Main, CHAT_TAB_FIRST_CODE, three.len());
        let chat_active = chat.frame_for(
            MessengerSheet::Main,
            Some((MessengerSheet::Main, CHAT_TAB_FIRST_CODE)),
            CHAT_TAB_FIRST_CODE,
        );
        assert_eq!(chat_active.frame_word, 3);
        assert_eq!(chat_active.record(&three), Some(2));
    }

    /// Exe: release `FUN_004f6e20` clears kind-0 `+0x60` and calls
    /// `FUN_0042f850` (`+0x164 = +0x168 + 1`, hover frame); kinds `0x1000`
    /// and `0xb000` have no release arm so `+0x60` and `+0x164` stay.
    /// Hover leave `FUN_004f7130` -> `FUN_0042f810` restores rest base.
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
    /// `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`.
    /// seam: behavior defined entirely by a seam contract (claim cites
    /// `docs/messenger-frame-states.md`, ADR-0003); selector has no runtime caller
    /// because no Messenger sheet is mounted (`N-MOUNT`). Next step: mount pack
    /// plus live selector/paint wiring with a boot-chain guard.
    #[test]
    fn messenger_release_returns_the_control_to_hover() {
        let two = two_record_figure();
        let three = three_record_figure();
        let mut state = MessengerFrameState::default();
        state.arm_press(MessengerSheet::Question, CLOSE_CODE, two.len());
        state.release(MessengerSheet::Question, CLOSE_CODE, two.len());
        let released = state.frame_for(
            MessengerSheet::Question,
            Some((MessengerSheet::Question, CLOSE_CODE)),
            CLOSE_CODE,
        );
        assert_eq!(released.phase(), MessengerFramePhase::Hover);
        assert_eq!(released.frame_word, 1);
        assert_eq!(released.record(&two), Some(0));
        state.hover_leave(MessengerSheet::Question, CLOSE_CODE, two.len());
        assert_eq!(
            state
                .frame_for(MessengerSheet::Question, None, CLOSE_CODE)
                .record(&two),
            None
        );

        let mut tab = MessengerFrameState::default();
        tab.arm_press(MessengerSheet::Main, FRIEND_LIST_TAB_CODE, two.len());
        tab.release(MessengerSheet::Main, FRIEND_LIST_TAB_CODE, two.len());
        let tab_after = tab.frame_for(MessengerSheet::Main, None, FRIEND_LIST_TAB_CODE);
        assert_eq!(tab_after.phase(), MessengerFramePhase::Active);
        assert_eq!(tab_after.frame_word, 2);
        assert_eq!(tab_after.record(&two), Some(1));

        let mut chat = MessengerFrameState::default();
        chat.arm_press(MessengerSheet::Main, CHAT_TAB_FIRST_CODE, three.len());
        chat.release(MessengerSheet::Main, CHAT_TAB_FIRST_CODE, three.len());
        assert_eq!(
            chat.frame_for(MessengerSheet::Main, None, CHAT_TAB_FIRST_CODE)
                .record(&three),
            Some(2)
        );
    }

    /// Exe: pump `FUN_00476330` appends constructed dialogs to pointer vector
    /// `this+0xf70` (VA `0x4777bd`) and command 100 pops from it (VA
    /// `0x4774f2`-`0x47758d`); stack local `[EBP-0x128]` zeroed at VA
    /// `0x47636d` is not a persistent dialog pointer and `this+0x178` is the
    /// last command code (VA `0x4766c0`). Each control owns its `+0x60` and
    /// `+0x164` fields, so presses/latches/releases and hover scope must not
    /// cross sheets that share a code.
    /// `ev_cf34a7fa7a8130cd9d5e122d6acb9f02d9ac0897a6f599c94c2b895b553b6cd1`,
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`.
    /// seam: behavior defined entirely by a seam contract (claim cites
    /// `docs/messenger-frame-states.md`, ADR-0003); selector has no runtime caller
    /// because no Messenger sheet is mounted (`N-MOUNT`). Next step: mount pack
    /// plus live selector/paint wiring with a boot-chain guard.
    #[test]
    fn messenger_press_on_another_sheet_does_not_light_the_open_sheet() {
        let two = two_record_figure();
        let mut state = MessengerFrameState::default();
        state.arm_press(MessengerSheet::PopUpMenu, CLOSE_CODE, two.len());

        assert_eq!(
            state
                .frame_for(MessengerSheet::PopUpMenu, None, CLOSE_CODE)
                .record(&two),
            Some(1)
        );
        // Foreign hover on PopUpMenu must not hover Information's button.
        let info_foreign_hover = state.frame_for(
            MessengerSheet::Information,
            Some((MessengerSheet::PopUpMenu, CLOSE_CODE)),
            CLOSE_CODE,
        );
        assert_eq!(info_foreign_hover.phase(), MessengerFramePhase::Rest);
        assert_eq!(info_foreign_hover.record(&two), None);

        // Information's own hover repaints its hover record, not PopUpMenu's press.
        state.hover_enter(MessengerSheet::Information, CLOSE_CODE, two.len());
        let info_hover = state.frame_for(
            MessengerSheet::Information,
            Some((MessengerSheet::Information, CLOSE_CODE)),
            CLOSE_CODE,
        );
        assert_eq!(info_hover.phase(), MessengerFramePhase::Hover);
        assert_eq!(info_hover.record(&two), Some(0));
        assert_eq!(
            state
                .frame_for(MessengerSheet::PopUpMenu, None, CLOSE_CODE)
                .record(&two),
            Some(1)
        );

        // Releasing Information must not release PopUpMenu's control.
        state.release(MessengerSheet::Information, CLOSE_CODE, two.len());
        assert_eq!(
            state
                .frame_for(MessengerSheet::PopUpMenu, None, CLOSE_CODE)
                .record(&two),
            Some(1)
        );

        // A latched kind-0x1000 control on one sheet stays off the other sheet.
        let mut tabs = MessengerFrameState::default();
        tabs.arm_press(MessengerSheet::PopUpMenu, FRIEND_LIST_TAB_CODE, two.len());
        assert_eq!(
            tabs.frame_for(MessengerSheet::Information, None, FRIEND_LIST_TAB_CODE)
                .record(&two),
            None
        );
        tabs.hover_enter(MessengerSheet::Information, FRIEND_LIST_TAB_CODE, two.len());
        assert_eq!(
            tabs.frame_for(
                MessengerSheet::Information,
                Some((MessengerSheet::Information, FRIEND_LIST_TAB_CODE)),
                FRIEND_LIST_TAB_CODE,
            )
            .record(&two),
            Some(0)
        );
        assert_eq!(
            tabs.frame_for(MessengerSheet::PopUpMenu, None, FRIEND_LIST_TAB_CODE)
                .record(&two),
            Some(1)
        );
    }

    /// Exe: one-record body `u16(+0x11c)=1` seeds `+0x148=1`; style 6
    /// decrements `+0x148` to 0. Hover writes `+0x164 = +0x168 + 1 = 1` and
    /// press `FUN_0042f7c0` writes `+0x164 = +0x148 + 1 = 1`, both selecting
    /// record 0 through `FUN_0042fff0` -> `FUN_0041e0f0` (no record 1 exists).
    /// `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`,
    /// `ev_323090080010388ac7d21a4cb136e47c86bb40bf640f3627bbbc1be61505c058`,
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`.
    /// seam: behavior defined entirely by a seam contract (claim cites
    /// `docs/messenger-frame-states.md`, ADR-0003); selector has no runtime caller
    /// because no Messenger sheet is mounted (`N-MOUNT`). Next step: mount pack
    /// plus live selector/paint wiring with a boot-chain guard.
    #[test]
    fn messenger_single_record_style_6_hover_and_press_select_record_zero() {
        let single = single_record_figure();
        let state = MessengerFrameState::default();
        assert_eq!(
            state
                .frame_for(MessengerSheet::Main, None, CLOSE_CODE)
                .record(&single),
            None
        );

        let mut state = MessengerFrameState::default();
        state.hover_enter(MessengerSheet::Main, CLOSE_CODE, single.len());
        assert_eq!(
            state
                .frame_for(
                    MessengerSheet::Main,
                    Some((MessengerSheet::Main, CLOSE_CODE)),
                    CLOSE_CODE
                )
                .record(&single),
            Some(0)
        );

        state.arm_press(MessengerSheet::Main, CLOSE_CODE, single.len());
        let active = state.frame_for(
            MessengerSheet::Main,
            Some((MessengerSheet::Main, CLOSE_CODE)),
            CLOSE_CODE,
        );
        assert_eq!(active.frame_word, 1);
        assert_eq!(active.record(&single), Some(0));
        state.release(MessengerSheet::Main, CLOSE_CODE, single.len());
        assert_eq!(
            state
                .frame_for(
                    MessengerSheet::Main,
                    Some((MessengerSheet::Main, CLOSE_CODE)),
                    CLOSE_CODE,
                )
                .record(&single),
            Some(0)
        );
    }

    /// Exe: kind `0x2000` setup `FUN_004f60c0` -> `FUN_0042f5a0(1)` then
    /// `FUN_0042f910(1)` sets `+0x168=1` while `+0x164` stays 0, so initial
    /// paint changes no layer. Press `FUN_004f6a30(0)` runs `FUN_0042f9b0(1)`
    /// and toggles `+0x60`; second press from `+0x164=3` wraps to `+0x168=1`
    /// (record 0) while `+0x60` clears. `FUN_0042fff0` -> `FUN_0041e0f0`.
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
    /// `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`,
    /// `ev_323090080010388ac7d21a4cb136e47c86bb40bf640f3627bbbc1be61505c058`.
    /// seam: behavior defined entirely by a seam contract (claim cites
    /// `docs/messenger-frame-states.md`, ADR-0003); selector has no runtime caller
    /// because no Messenger sheet is mounted (`N-MOUNT`). Next step: mount pack
    /// plus live selector/paint wiring with a boot-chain guard.
    #[test]
    fn messenger_kind_2000_initial_paint_and_second_press_wrap() {
        let three = three_record_figure();
        let code = note_rows::FIRST_CODE;
        let state = MessengerFrameState::default();
        assert_eq!(
            state.frame_for(MessengerSheet::Main, None, code).frame_word,
            0
        );
        assert_eq!(
            state
                .frame_for(MessengerSheet::Main, None, code)
                .record(&three),
            None,
            "initial +0x164=0 changes no layer"
        );

        let mut state = MessengerFrameState::default();
        state.hover_enter(MessengerSheet::Main, code, three.len());
        assert_eq!(
            state
                .frame_for(
                    MessengerSheet::Main,
                    Some((MessengerSheet::Main, code)),
                    code
                )
                .record(&three),
            Some(1),
            "hover enter writes +0x164 = +0x168 + 1 = 2"
        );

        state.arm_press(MessengerSheet::Main, code, three.len());
        assert_eq!(
            state
                .frame_for(
                    MessengerSheet::Main,
                    Some((MessengerSheet::Main, code)),
                    code
                )
                .record(&three),
            Some(2)
        );
        state.release(MessengerSheet::Main, code, three.len());
        assert_eq!(
            state.frame_for(MessengerSheet::Main, None, code).phase(),
            MessengerFramePhase::Active,
            "kind 0x2000 release leaves +0x60 set while latched"
        );

        state.arm_press(MessengerSheet::Main, code, three.len());
        let after_second = state.frame_for(
            MessengerSheet::Main,
            Some((MessengerSheet::Main, code)),
            code,
        );
        assert_eq!(after_second.phase(), MessengerFramePhase::Hover);
        assert_eq!(after_second.frame_word, 1);
        assert_eq!(
            after_second.record(&three),
            Some(0),
            "second press wraps +0x164 to +0x168=1 (record 0), not hover frame 2"
        );

        state.hover_leave(MessengerSheet::Main, code, three.len());
        assert_eq!(
            state
                .frame_for(MessengerSheet::Main, None, code)
                .record(&three),
            Some(0)
        );
        state.hover_enter(MessengerSheet::Main, code, three.len());
        assert_eq!(
            state
                .frame_for(MessengerSheet::Main, None, code)
                .record(&three),
            Some(1)
        );
    }

    /// Exe: kinds `0x3000`/`0x4000` press calls `FUN_0042f9b0(1)` then toggles
    /// `+0x60`; `FUN_004f6e20` has no release arm so `+0x60` and `+0x164`
    /// persist across release. Kind `0x4000` style 2 starts at `+0x164=1`.
    /// Codes here are synthetic test codes (only `code & 0xf000` is read).
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
    /// `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`.
    /// seam: behavior defined entirely by a seam contract (claim cites
    /// `docs/messenger-frame-states.md`, ADR-0003); selector has no runtime caller
    /// because no Messenger sheet is mounted (`N-MOUNT`). Next step: mount pack
    /// plus live selector/paint wiring with a boot-chain guard.
    #[test]
    fn messenger_kind_3000_and_4000_keep_press_and_frame_across_release() {
        let four = record_figure(4);
        let mut kind_3000 = MessengerFrameState::default();
        let synthetic_3000 = 0x8620_3002;
        kind_3000.arm_press(MessengerSheet::Main, synthetic_3000, four.len());
        kind_3000.release(MessengerSheet::Main, synthetic_3000, four.len());
        let held = kind_3000.frame_for(MessengerSheet::Main, None, synthetic_3000);
        assert_eq!(held.phase(), MessengerFramePhase::Active);
        assert_eq!(held.frame_word, 1);
        assert_eq!(held.record(&four), Some(0));

        // Second press toggles +0x60 off but still advances +0x164 to 2.
        kind_3000.arm_press(MessengerSheet::Main, synthetic_3000, four.len());
        kind_3000.release(MessengerSheet::Main, synthetic_3000, four.len());
        let unlatched = kind_3000.frame_for(MessengerSheet::Main, None, synthetic_3000);
        assert_eq!(unlatched.phase(), MessengerFramePhase::Rest);
        assert_eq!(unlatched.frame_word, 2);
        assert_eq!(unlatched.record(&four), Some(1));

        let mut kind_4000 = MessengerFrameState::default();
        let synthetic_4000 = 0x8620_4002;
        kind_4000.arm_press(MessengerSheet::Main, synthetic_4000, four.len());
        kind_4000.release(MessengerSheet::Main, synthetic_4000, four.len());
        let style2_held = kind_4000.frame_for(MessengerSheet::Main, None, synthetic_4000);
        assert_eq!(style2_held.phase(), MessengerFramePhase::Active);
        assert_eq!(style2_held.frame_word, 2);
        assert_eq!(style2_held.record(&four), Some(1));
    }

    /// Exe: kinds `0x5000`/`0x6000`/`0x8000` press sets `+0x60=1` (when
    /// clear) and `FUN_004f6e20` never clears `+0x60` for them. Codes here
    /// are synthetic test codes. `ev_c0f1bd7b…` (VA `0x4f6a30`/`0x4f6e20`),
    /// `ev_d0555a43f9e2e0f737a8f8ad45553961512c50d9a80fba3e2a05bad290186fb3`
    /// (`FUN_0042f400`), `ev_d4729d74…` (`FUN_0042f910`/`FUN_0042f9b0`).
    /// seam: behavior defined entirely by a seam contract (claim cites
    /// `docs/messenger-frame-states.md`, ADR-0003); selector has no runtime caller
    /// because no Messenger sheet is mounted (`N-MOUNT`). Next step: mount pack
    /// plus live selector/paint wiring with a boot-chain guard.
    #[test]
    fn messenger_press_set_flag_survives_release_for_flag_kinds() {
        let four = record_figure(4);
        // (synthetic kind code, expected +0x164 after first press, expected record)
        for (code, expected_frame_word, expected_record) in [
            (0x8620_5002, 4, 3),
            (0x8620_6002, 1, 0),
            (0x8620_8002, 1, 0),
        ] {
            let mut state = MessengerFrameState::default();
            state.arm_press(MessengerSheet::Main, code, four.len());
            state.release(MessengerSheet::Main, code, four.len());
            let after = state.frame_for(MessengerSheet::Main, None, code);
            assert_eq!(after.phase(), MessengerFramePhase::Active, "{code:#x}");
            assert_eq!(after.frame_word, expected_frame_word, "{code:#x}");
            assert_eq!(after.record(&four), Some(expected_record), "{code:#x}");

            // A repeat press while +0x60 is set is a no-op for these kinds.
            state.arm_press(MessengerSheet::Main, code, four.len());
            assert_eq!(
                state.frame_for(MessengerSheet::Main, None, code).frame_word,
                expected_frame_word
            );
        }
    }

    /// Exe: kinds `0x7000` and `0xa000` toggle `+0x60` on press (set ->
    /// `FUN_0042f7c0`; clear -> `0x7000` `FUN_0042f870(0,1)` / `0xa000`
    /// `FUN_0042f810`). `FUN_004f6e20` never clears `+0x60` for them: when
    /// `+0x60==0` release calls `FUN_0042f850` (`0xa000` also requires cap
    /// `+0x148 != 0`). Synthetic test codes. `ev_c0f1bd7b…`, `ev_d4729d74…`.
    /// seam: behavior defined entirely by a seam contract (claim cites
    /// `docs/messenger-frame-states.md`, ADR-0003); selector has no runtime caller
    /// because no Messenger sheet is mounted (`N-MOUNT`). Next step: mount pack
    /// plus live selector/paint wiring with a boot-chain guard.
    #[test]
    fn messenger_kind_7000_and_a000_toggle_and_release_rules() {
        let four = record_figure(4);
        let synthetic_7000 = 0x8620_7002;
        let mut kind_7000 = MessengerFrameState::default();
        kind_7000.arm_press(MessengerSheet::Main, synthetic_7000, four.len());
        kind_7000.release(MessengerSheet::Main, synthetic_7000, four.len());
        let held = kind_7000.frame_for(MessengerSheet::Main, None, synthetic_7000);
        assert_eq!(held.phase(), MessengerFramePhase::Active);
        assert_eq!(held.frame_word, 4);
        assert_eq!(held.record(&four), Some(3));

        kind_7000.arm_press(MessengerSheet::Main, synthetic_7000, four.len());
        assert_eq!(
            kind_7000
                .frame_for(MessengerSheet::Main, None, synthetic_7000)
                .frame_word,
            0
        );
        kind_7000.release(MessengerSheet::Main, synthetic_7000, four.len());
        let cleared_release = kind_7000.frame_for(MessengerSheet::Main, None, synthetic_7000);
        assert_eq!(cleared_release.phase(), MessengerFramePhase::Rest);
        assert_eq!(cleared_release.frame_word, 1);
        assert_eq!(cleared_release.record(&four), Some(0));

        let synthetic_a000 = 0x8620_A002;
        let mut kind_a000 = MessengerFrameState::default();
        kind_a000.arm_press(MessengerSheet::Main, synthetic_a000, four.len());
        kind_a000.release(MessengerSheet::Main, synthetic_a000, four.len());
        assert_eq!(
            kind_a000
                .frame_for(MessengerSheet::Main, None, synthetic_a000)
                .phase(),
            MessengerFramePhase::Active
        );
        kind_a000.arm_press(MessengerSheet::Main, synthetic_a000, four.len());
        assert_eq!(
            kind_a000
                .frame_for(MessengerSheet::Main, None, synthetic_a000)
                .record(&four),
            None
        );
        kind_a000.release(MessengerSheet::Main, synthetic_a000, four.len());
        assert_eq!(
            kind_a000
                .frame_for(MessengerSheet::Main, None, synthetic_a000)
                .record(&four),
            Some(0)
        );
    }

    /// Exe: kind `0x6000` hover enter calls `FUN_0042f7c0` (`+0x148+1`) and
    /// leave `FUN_0042f810`; kind `0xc000` press steps then maps modulo-3
    /// through `FUN_0042f870`, and release clears `+0x60` and updates
    /// `+0x168` unless `+0x164 == +0x148` (VA `0x4f6fd0`, `0x4f6a30`,
    /// `0x4f6e20`; `ev_c0f1bd7b…`, `ev_d4729d74…`). Synthetic test codes.
    /// seam: behavior defined entirely by a seam contract (claim cites
    /// `docs/messenger-frame-states.md`, ADR-0003); selector has no runtime caller
    /// because no Messenger sheet is mounted (`N-MOUNT`). Next step: mount pack
    /// plus live selector/paint wiring with a boot-chain guard.
    #[test]
    fn messenger_kind_6000_and_c000_run_their_hover_and_cycle_arms() {
        let five = record_figure(5);
        let synthetic_6000 = 0x8620_6002;
        let mut kind_6000 = MessengerFrameState::default();
        kind_6000.hover_enter(MessengerSheet::Main, synthetic_6000, five.len());
        assert_eq!(
            kind_6000
                .frame_for(MessengerSheet::Main, None, synthetic_6000)
                .record(&five),
            Some(4)
        );
        kind_6000.hover_leave(MessengerSheet::Main, synthetic_6000, five.len());
        assert_eq!(
            kind_6000
                .frame_for(MessengerSheet::Main, None, synthetic_6000)
                .record(&five),
            None
        );

        let synthetic_c000 = 0x8620_C002;
        let mut kind_c000 = MessengerFrameState::default();
        kind_c000.arm_press(MessengerSheet::Main, synthetic_c000, five.len());
        assert_eq!(
            kind_c000
                .frame_for(MessengerSheet::Main, None, synthetic_c000)
                .frame_word,
            3
        );
        kind_c000.release(MessengerSheet::Main, synthetic_c000, five.len());
        let after_release = kind_c000.frame_for(MessengerSheet::Main, None, synthetic_c000);
        assert_eq!(after_release.phase(), MessengerFramePhase::Rest);
        assert_eq!(after_release.frame_word, 4);
        // Rest base +0x168 was updated to the post-step frame word (4).
        kind_c000.hover_leave(MessengerSheet::Main, synthetic_c000, five.len());
        assert_eq!(
            kind_c000
                .frame_for(MessengerSheet::Main, None, synthetic_c000)
                .frame_word,
            4
        );
    }

    /// Exe: `FUN_004f60c0` kind table over `code & 0xf000` (`+0x154` style,
    /// `+0x168` rest base, `+0x164` initial frame word, `+0x148` cap from
    /// `u16` record count via `FUN_0042f760` and `FUN_0042f5a0` 5..=7
    /// decrement), including unmapped fallback kinds `0xd000`..`0xf000`.
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
    /// `ev_d4729d74a66e32a27a5c6f3fc77308a82080bd39222c9dbb930ff97d546e0ce4`,
    /// `ev_ab12f721fcb15fc9ffcb859e786b1f07c130229797f48c99a3a0b2986b641fb8`.
    /// seam: behavior defined entirely by a seam contract (claim cites
    /// `docs/messenger-frame-states.md`, ADR-0003); selector has no runtime caller
    /// because no Messenger sheet is mounted (`N-MOUNT`). Next step: mount pack
    /// plus live selector/paint wiring with a boot-chain guard.
    #[test]
    fn messenger_kind_mask_selects_the_exe_style_setup() {
        // (code, expected +0x154 style, expected +0x168, expected initial +0x164,
        //  expected +0x148 on 4 records, expected +0x148 on 1 record).
        // Real control codes for kinds 0, 0x1000, 0x2000 and 0xb000; every
        // other code in this table is an explicitly synthetic kind test code.
        let rows = [
            (CLOSE_CODE, 6, 0, 0, 3, 0),
            (FRIEND_LIST_TAB_CODE, 6, 0, 0, 3, 0),
            (0x8620_6002, 6, 0, 0, 3, 0),
            (0x8620_7002, 6, 0, 0, 3, 0),
            (0x8620_A002, 6, 0, 0, 3, 0),
            (CHAT_TAB_FIRST_CODE, 7, 1, 1, 3, 0),
            (note_rows::FIRST_CODE, 1, 1, 0, 4, 1),
            (0x8620_3002, 1, 0, 0, 4, 1),
            (0x8620_8002, 1, 0, 0, 4, 1),
            (0x8620_9002, 1, 0, 0, 4, 1),
            (0x8620_4002, 2, 1, 1, 4, 1),
            (0x8620_C002, 2, 1, 1, 4, 1),
            (0x8620_5002, 4, 0, 0, 4, 1),
            (0x8620_D002, 0, 0, 0, 4, 1),
            (0x8620_E002, 0, 0, 0, 4, 1),
            (0x8620_F002, 0, 0, 0, 4, 1),
        ];
        assert_eq!(rows.len(), 16, "all 13 kind arms plus 3 fallback kinds");

        let state = MessengerFrameState::default();
        for (code, style, rest_base, initial_frame, cap_four, cap_one) in rows {
            let setup = FrameSetup::from_code(code);
            assert_eq!(setup.style, style, "style for {code:#x}");
            assert_eq!(setup.rest_base, rest_base, "+0x168 for {code:#x}");
            assert_eq!(
                setup.initial_frame, initial_frame,
                "initial +0x164 for {code:#x}"
            );
            assert_eq!(
                setup.record_cap(4),
                cap_four,
                "+0x148 (4 records) for {code:#x}"
            );
            assert_eq!(
                setup.record_cap(1),
                cap_one,
                "+0x148 (1 record) for {code:#x}"
            );
            assert_eq!(setup.record_cap(0), 0, "+0x148 (0 records) for {code:#x}");
            assert_eq!(
                state.frame_for(MessengerSheet::Main, None, code).frame_word,
                initial_frame
            );
        }
    }
}
