//! Rest, hover and active frame states for the six parked Messenger sheets.
//!
//! Statically pinned 7.55 control frame machine (`FUN_004f60c0`,
//! `FUN_0042f5a0`, `FUN_0042f7c0`, `FUN_0042f810`, `FUN_0042f850`,
//! `FUN_0042f870`, `FUN_0042fff0`, `FUN_00416250`, `FUN_004f6a30`,
//! `FUN_004f6e20`, `FUN_004f6fd0`, `FUN_004f7130`, `FUN_00476330`):
//! - `FUN_004f60c0` reads the control kind `code & 0xf000` and selects the
//!   style through `FUN_0042f5a0(style)` (`+0x154`). Kinds 0, `0x1000`,
//!   `0x6000`, `0x7000` and `0xa000` use style 6; kind `0xb000` uses
//!   style 7; kind `0x2000` uses style 1 and then `FUN_0042f910(1)` sets
//!   rest base `+0x168 = 1`; kinds `0x3000`/`0x8000`/`0x9000` use style
//!   1; kinds `0x4000`/`0xc000` use style 2; kind `0x5000` uses style 4.
//! - The body record count (figure `+0x11c`) seeds `+0x148` through
//!   `FUN_0042f760`; styles 5/6/7 decrement it once when nonzero, so
//!   style 6/7 keep `records - 1` as the last 0-based record.
//! - Hover enter `FUN_004f6fd0` calls `FUN_0042f850`
//!   (`+0x164 = +0x168 + 1`) for its kind arms; press `FUN_004f6a30(0)`
//!   sets the per-control `+0x60` word and `FUN_0042f7c0` writes
//!   `+0x164 = +0x148 + 1` for styles 5/6/7; release `FUN_004f6e20`
//!   clears kind-0 `+0x60` and calls `FUN_0042f850`; leave
//!   `FUN_004f7130` calls `FUN_0042f810` (`+0x164 = +0x168`). Paint
//!   `FUN_0042fff0`/`FUN_00416250` selects record `+0x164 - 1`.
//! - Kinds `0x1000` and `0xb000` latch `+0x60` on press and have no
//!   release reset in `FUN_004f6e20`; kind `0x2000` toggles its latch
//!   on press and clamps its active frame to `min(3, +0x148)`.
//! - The dialog pump `FUN_00476330` keeps one active dialog object
//!   pointer; each dialog owns its controls' `+0x60` words, so the
//!   selector keys state by sheet and code.
//!
//! Fresh evidence:
//! `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
//! `ev_300cbafdc1966780dda3d3d2c480addd9f0d28289d02d387c71c1b25e93f0043`,
//! `ev_3dd0998bd78de97e6ff970f29314fcdcaed22051bc9d6a7e4f9186d15957aa16`,
//! `ev_8f1dedd0b93b3c1043ecd3872335ee9e66b48147b6ff7894747fa828d9d27815`,
//! `ev_4da1c5e6bb9984b65142f6f448d9f925ecc47cd1b777b640153129e62ce8328d`.
//! The rendered per-sheet record pair still has no qualified Messenger
//! mount capture; `docs/messenger-frame-states.md` keeps those pixel
//! pairs OPEN and names the capture each sheet needs.
//!
//! The state stays separate from `ScreenGame` so it can be tested with no
//! display and no game data. A record is only selected when the staged
//! figure carries that layer; a missing record paints nothing (ADR-0003).

use crate::avatar::AvatarFigure;
use crate::staging::MessengerSheet;

/// Logical frame state for one control, resolved from pointer and hover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MessengerFramePhase {
    /// No pointer or press on the control.
    #[default]
    Rest,
    /// Pointer on the control.
    Hover,
    /// Press held or per-control `+0x60` latch set.
    Active,
}

/// Exe style setup (`+0x154`, `+0x168`) selected by `FUN_004f60c0`
/// from the control kind `code & 0xf000`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FrameSetup {
    /// Style stored at `+0x154`; 0 when no kind arm runs.
    style: u8,
    /// Rest frame word `+0x168` (`FUN_0042f810` copies it to `+0x164`).
    rest_frame: u32,
}

impl FrameSetup {
    /// Kind switch `FUN_004f60c0` (`ev_c0f1bd7b...`) and `FUN_0042f5a0`
    /// style setup (`ev_300cbafd...`); kind `0x2000` additionally runs
    /// `FUN_0042f910(1)` setting `+0x168 = 1` (`ev_8f1dedd0...`).
    fn from_code(code: u32) -> Self {
        let (style, rest_frame) = match code & 0xf000 {
            0x0000 | 0x1000 | 0x6000 | 0x7000 | 0xa000 => (6, 0),
            0xb000 => (7, 1),
            0x2000 => (1, 1),
            0x3000 | 0x8000 | 0x9000 => (1, 0),
            0x4000 | 0xc000 => (2, 1),
            0x5000 => (4, 0),
            _ => (0, 0),
        };
        Self { style, rest_frame }
    }

    /// `+0x148` after `FUN_0042f5a0`: the figure record count (through
    /// `FUN_0042f760`) is decremented once for styles 5/6/7, so styles
    /// 6/7 keep the last 0-based record index.
    fn record_cap(self, records: usize) -> u32 {
        let records = u32::try_from(records).unwrap_or(u32::MAX);
        if records == 0 {
            return 0;
        }
        if matches!(self.style, 5..=7) {
            records - 1
        } else {
            records
        }
    }
}

/// One control's resolved frame state plus its exe style setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessengerFrame {
    phase: MessengerFramePhase,
    kind: u32,
    setup: FrameSetup,
}

impl MessengerFrame {
    /// Logical state: rest, hover or active.
    #[must_use]
    pub const fn phase(self) -> MessengerFramePhase {
        self.phase
    }

    /// Staged record this state repaints. `None` when the exe frame
    /// word is zero (no repaint) or the staged figure lacks the record,
    /// so no frame is invented from a single-record or record-less
    /// sheet (ADR-0003).
    #[must_use]
    pub fn record(self, figure: &AvatarFigure) -> Option<usize> {
        let cap = self.setup.record_cap(figure.len());
        let frame_word = match self.phase {
            MessengerFramePhase::Rest => self.setup.rest_frame,
            MessengerFramePhase::Hover => hover_frame(self.kind, self.setup, cap),
            MessengerFramePhase::Active => active_frame(self.kind, self.setup, cap),
        };
        let record = frame_word.checked_sub(1)?;
        let record = usize::try_from(record).ok()?;
        figure.layer(record).map(|_| record)
    }
}

/// Frame word (`+0x164`) after hover enter `FUN_004f6fd0`: each kind
/// arm calls `FUN_0042f850` (`+0x168 + 1`), calls `FUN_0042f7c0`
/// (`+0x148 + 1`, kind `0x6000`), or leaves the frame unchanged.
fn hover_frame(kind: u32, setup: FrameSetup, cap: u32) -> u32 {
    match kind {
        0x0000 | 0x1000 | 0x2000 | 0x7000 | 0xb000 | 0xc000 => setup.rest_frame + 1,
        0x6000 => cap + 1,
        0xa000 if cap != 0 => setup.rest_frame + 1,
        _ => setup.rest_frame,
    }
}

/// Frame word (`+0x164`) after press `FUN_004f6a30(0)` for the kinds
/// the Messenger sheets carry. Kind 0/`0x1000`/`0xb000` call
/// `FUN_0042f7c0` (`+0x148 + 1`); kind `0x2000` clamps to
/// `min(3, +0x148)` through `FUN_0042f9b0(1)` and `FUN_0042f870(3, 0)`.
/// Other kind press arms stay at rest here.
fn active_frame(kind: u32, setup: FrameSetup, cap: u32) -> u32 {
    match kind {
        0x0000 | 0x1000 | 0xb000 => cap + 1,
        0x2000 => cap.min(3),
        _ => setup.rest_frame,
    }
}

/// Pointer/press arm for one parked Messenger sheet. State is keyed by
/// sheet and control code so a press on one dialog cannot light another
/// sheet that reuses the code; the pump `FUN_00476330` keeps one active
/// dialog object and each dialog owns its controls' `+0x60` state.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MessengerFrameState {
    pressed: Option<(MessengerSheet, u32)>,
    /// Controls whose `+0x60` latch stays set after pointer release.
    latched: Vec<(MessengerSheet, u32)>,
}

impl MessengerFrameState {
    /// Arm one control on pointer-down (`FUN_004f69f0` -> `FUN_004f6a30(0)`).
    pub fn arm_press(&mut self, sheet: MessengerSheet, code: u32) {
        let entry = (sheet, code);
        match code & 0xf000 {
            // Kinds 0x1000 and 0xb000 latch +0x60 once on press;
            // FUN_004f6e20 has no release reset arm for them.
            0x1000 | 0xb000 => {
                if !self.latched.contains(&entry) {
                    self.latched.push(entry);
                }
            }
            // Kind 0x2000 toggles +0x60 on each press
            // (FUN_004f6a30(0): FUN_0042f9b0(1), then +0x60 ^= 1).
            0x2000 => {
                if let Some(index) = self.latched.iter().position(|&item| item == entry) {
                    self.latched.remove(index);
                } else {
                    self.latched.push(entry);
                }
            }
            _ => {}
        }
        self.pressed = Some(entry);
    }

    /// Drop the held press on release or dismissal. Kind-0 `+0x60`
    /// clears through `FUN_004f6e20`; the latch of kinds
    /// `0x1000`/`0x2000`/`0xb000` stays set because `FUN_004f6e20`
    /// has no reset arm for them.
    pub fn release(&mut self) {
        self.pressed = None;
    }

    /// Resolve one control's frame state. A held press or latch wins
    /// over hover, matching the exe `+0x60` precedence.
    #[must_use]
    pub fn frame_for(
        &self,
        sheet: MessengerSheet,
        hovered: Option<u32>,
        code: u32,
    ) -> MessengerFrame {
        let entry = (sheet, code);
        let kind = code & 0xf000;
        let active = match kind {
            0x1000 | 0x2000 | 0xb000 => self.latched.contains(&entry),
            _ => self.pressed == Some(entry) || self.latched.contains(&entry),
        };
        let phase = if active {
            MessengerFramePhase::Active
        } else if hovered == Some(code) {
            MessengerFramePhase::Hover
        } else {
            MessengerFramePhase::Rest
        };
        MessengerFrame {
            phase,
            kind,
            setup: FrameSetup::from_code(code),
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

    /// Real kind-0 Messenger push-button code (`IDC_BUTTON_MESSENGER_MAIN_CLOSE`,
    /// low word `0x0002`: exe `code & 0xf000 == 0`, `FUN_004f60c0` maps
    /// kind 0 to style 6 via `FUN_0042f5a0(6)`).
    const PUSH_BUTTON_CODE: u32 = 0x8620_0002;

    /// Real kind-`0x1000` tab code (`FRIEND_LIST_TAB_CODE`);
    /// `FUN_004f60c0` also maps kind `0x1000` to style 6.
    const FRIEND_TAB_CODE: u32 = 0x8620_1025;

    /// Real kind-`0x2000` note row code (`NOTE_ROW_FIRST_CODE`);
    /// `FUN_004f60c0` maps kind `0x2000` to style 1 then `FUN_0042f910(1)`
    /// raises rest base `+0x168` to 1.
    const NOTE_ROW_CODE: u32 = 0x8604_2012;

    /// Real kind-`0xb000` chat-tab code (`CHAT_TAB_FIRST_CODE`);
    /// `FUN_004f60c0` maps kind `0xb000` to style 7.
    const CHAT_TAB_CODE: u32 = 0x8620_B027;

    #[test]
    // OPEN: no qualified Messenger mount capture yet (`N-MOUNT`, ADR-0012);
    // `messenger_frame_exe_pin` stays `None`. The static style-6 rest rule
    // (`FUN_0042f5a0(6)`: `+0x168 = 0`, paint frame-1 = -1) is pinned here;
    // the rendered per-sheet pair waits on the mount pack
    // (`docs/messenger-frame-states.md`).
    fn messenger_rest_leaves_the_staged_stack_alone() {
        let state = MessengerFrameState::default();
        let rest = state.frame_for(MessengerSheet::Main, None, FRIEND_TAB_CODE);
        assert_eq!(rest.record(&two_record_figure()), None);
    }

    /// Fresh 7.55 statics: `FUN_004f60c0` maps kind 0 (`code & 0xf000`)
    /// to style 6; `FUN_0042f5a0(6)` sets rest base `+0x168 = 0` and
    /// decrements the body record count `+0x148` (from figure `+0x11c`)
    /// to one for a two-record body. Hover enter `FUN_004f6fd0` calls
    /// `FUN_0042f850` (`+0x164 = +0x168 + 1 = 1`), and paint
    /// `FUN_0042fff0`/`FUN_00416250` selects record `frame - 1 = 0`.
    /// Kind `0xb000` maps to style 7 (`+0x168 = 1`), so its hover frame
    /// is 2 and paints record 1. Evidence:
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
    /// `ev_300cbafdc1966780dda3d3d2c480addd9f0d28289d02d387c71c1b25e93f0043`,
    /// `ev_3dd0998bd78de97e6ff970f29314fcdcaed22051bc9d6a7e4f9186d15957aa16`.
    #[test]
    fn messenger_hover_selects_the_first_record_when_the_sheet_carries_it() {
        let state = MessengerFrameState::default();
        let hover = state.frame_for(
            MessengerSheet::FriendAdd,
            Some(PUSH_BUTTON_CODE),
            PUSH_BUTTON_CODE,
        );
        assert_eq!(hover.record(&two_record_figure()), Some(0));
        assert_eq!(hover.record(&AvatarFigure::default()), None);

        let chat_tab = state.frame_for(MessengerSheet::Main, Some(CHAT_TAB_CODE), CHAT_TAB_CODE);
        assert_eq!(
            chat_tab.record(&three_record_figure()),
            Some(1),
            "kind 0xb000 style 7 has rest base 1, so hover selects record 1"
        );
    }

    /// Fresh 7.55 statics: press `FUN_004f6a30(0)` for kind 0 sets the
    /// per-control `+0x60` word and calls `FUN_0042f7c0`; for styles 5/6/7
    /// that writes `+0x164 = +0x148 + 1`. Style 6's `FUN_0042f5a0(6)`
    /// decremented `+0x148` from the record count, so a two-record body
    /// gets `+0x148 = 1`, frame word 2 and painted record 1; a three-record
    /// body gets `+0x148 = 2`, frame word 3 and record 2. Kind `0xb000`
    /// (style 7) uses the same cap and press setter. Evidence:
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
    /// `ev_300cbafdc1966780dda3d3d2c480addd9f0d28289d02d387c71c1b25e93f0043`.
    #[test]
    fn messenger_held_press_selects_the_second_record_over_hover() {
        let mut push = MessengerFrameState::default();
        push.arm_press(MessengerSheet::Note, PUSH_BUTTON_CODE);
        assert_eq!(
            push.frame_for(
                MessengerSheet::Note,
                Some(PUSH_BUTTON_CODE),
                PUSH_BUTTON_CODE
            )
            .record(&two_record_figure()),
            Some(1)
        );

        let mut tab = MessengerFrameState::default();
        tab.arm_press(MessengerSheet::Main, FRIEND_TAB_CODE);
        assert_eq!(
            tab.frame_for(MessengerSheet::Main, Some(FRIEND_TAB_CODE), FRIEND_TAB_CODE)
                .record(&three_record_figure()),
            Some(2),
            "style 6 +0x148=2 -> press frame 3 -> record 2"
        );

        let mut chat = MessengerFrameState::default();
        chat.arm_press(MessengerSheet::Main, CHAT_TAB_CODE);
        assert_eq!(
            chat.frame_for(MessengerSheet::Main, Some(CHAT_TAB_CODE), CHAT_TAB_CODE)
                .record(&three_record_figure()),
            Some(2),
            "style 7 chat tab pressed paints its last record"
        );
    }

    /// Fresh 7.55 statics: kind-0 release `FUN_004f6e20` clears `+0x60`
    /// and calls `FUN_0042f850` (`+0x164 = +0x168 + 1`), so the kind-0
    /// style-6 control returns to hover record 0; hover leave `FUN_004f7130`
    /// calls `FUN_0042f810` (`+0x164 = +0x168 = 0`) for no repaint.
    /// Kinds `0x1000` and `0xb000` have no reset arm in `FUN_004f6e20`:
    /// their `+0x60` latch stays set and the pressed frame
    /// (`+0x148 + 1`) stays lit after pointer release. Evidence:
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
    /// `ev_300cbafdc1966780dda3d3d2c480addd9f0d28289d02d387c71c1b25e93f0043`.
    #[test]
    fn messenger_release_returns_the_control_to_hover() {
        let mut state = MessengerFrameState::default();
        state.arm_press(MessengerSheet::Question, PUSH_BUTTON_CODE);
        state.release();
        let released = state.frame_for(
            MessengerSheet::Question,
            Some(PUSH_BUTTON_CODE),
            PUSH_BUTTON_CODE,
        );
        assert_eq!(released.record(&two_record_figure()), Some(0));
        assert_eq!(
            state
                .frame_for(MessengerSheet::Question, None, PUSH_BUTTON_CODE)
                .record(&two_record_figure()),
            None,
            "hover leave restores rest base +0x168 = 0"
        );

        let mut tab = MessengerFrameState::default();
        tab.arm_press(MessengerSheet::Main, FRIEND_TAB_CODE);
        tab.release();
        assert_eq!(
            tab.frame_for(MessengerSheet::Main, Some(FRIEND_TAB_CODE), FRIEND_TAB_CODE)
                .record(&two_record_figure()),
            Some(1),
            "kind 0x1000 latches across release"
        );

        let mut chat = MessengerFrameState::default();
        chat.arm_press(MessengerSheet::Main, CHAT_TAB_CODE);
        chat.release();
        assert_eq!(
            chat.frame_for(MessengerSheet::Main, Some(CHAT_TAB_CODE), CHAT_TAB_CODE)
                .record(&three_record_figure()),
            Some(2),
            "kind 0xb000 chat tab latches across release"
        );
    }

    /// Fresh 7.55 statics: the dialog pump `FUN_00476330` keeps one
    /// active dialog object pointer and constructs a new dialog only
    /// while that pointer is null; close type 100 destroys it. Each
    /// dialog owns its controls' `+0x60` state, so a press armed on one
    /// sheet must not light another sheet that reuses the same code.
    /// The selector also keeps the kind/style frame rule: style 6 rest
    /// base 0 paints no record and hover record 0; style 7 (kind `0xb000`)
    /// rest paints record 0 and hover record 1, while a held press lights
    /// the last record. Evidence:
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
    /// `ev_300cbafdc1966780dda3d3d2c480addd9f0d28289d02d387c71c1b25e93f0043`.
    #[test]
    fn messenger_press_on_another_sheet_does_not_light_the_open_sheet() {
        let mut state = MessengerFrameState::default();
        state.arm_press(MessengerSheet::PopUpMenu, PUSH_BUTTON_CODE);
        assert_eq!(
            state
                .frame_for(
                    MessengerSheet::PopUpMenu,
                    Some(PUSH_BUTTON_CODE),
                    PUSH_BUTTON_CODE
                )
                .record(&two_record_figure()),
            Some(1)
        );
        assert_eq!(
            state
                .frame_for(MessengerSheet::Information, None, PUSH_BUTTON_CODE)
                .record(&two_record_figure()),
            None,
            "a stale press must not repaint a different sheet"
        );
        assert_eq!(
            state
                .frame_for(
                    MessengerSheet::Information,
                    Some(PUSH_BUTTON_CODE),
                    PUSH_BUTTON_CODE
                )
                .record(&two_record_figure()),
            Some(0),
            "the open sheet only sees its own hover record"
        );

        let mut chat = MessengerFrameState::default();
        chat.arm_press(MessengerSheet::PopUpMenu, CHAT_TAB_CODE);
        assert_eq!(
            chat.frame_for(
                MessengerSheet::PopUpMenu,
                Some(CHAT_TAB_CODE),
                CHAT_TAB_CODE
            )
            .record(&three_record_figure()),
            Some(2)
        );
        assert_eq!(
            chat.frame_for(MessengerSheet::Information, None, CHAT_TAB_CODE)
                .record(&three_record_figure()),
            Some(0),
            "style 7 rest paints record 0 on the open sheet, not the foreign active frame"
        );
        assert_eq!(
            chat.frame_for(
                MessengerSheet::Information,
                Some(CHAT_TAB_CODE),
                CHAT_TAB_CODE
            )
            .record(&three_record_figure()),
            Some(1)
        );
    }

    /// Fresh 7.55 statics: a one-record body's record count `+0x11c = 1`
    /// reaches `+0x148` through `FUN_0042f760`; `FUN_0042f5a0(6)`
    /// decrements it to 0. Press `FUN_0042f7c0` writes
    /// `+0x164 = +0x148 + 1 = 1`, and paint `FUN_0042fff0`/`FUN_00416250`
    /// selects record `frame - 1 = 0`, the same only record hover paints:
    /// no record 1 is invented (ADR-0003). Evidence:
    /// `ev_3dd0998bd78de97e6ff970f29314fcdcaed22051bc9d6a7e4f9186d15957aa16`,
    /// `ev_300cbafdc1966780dda3d3d2c480addd9f0d28289d02d387c71c1b25e93f0043`,
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`.
    #[test]
    fn messenger_single_record_control_has_no_active_frame() {
        let single = single_record_figure();
        let state = MessengerFrameState::default();
        let hover = state.frame_for(
            MessengerSheet::Main,
            Some(PUSH_BUTTON_CODE),
            PUSH_BUTTON_CODE,
        );
        assert_eq!(hover.record(&single), Some(0));

        let mut pressed = MessengerFrameState::default();
        pressed.arm_press(MessengerSheet::Main, PUSH_BUTTON_CODE);
        let active = pressed.frame_for(
            MessengerSheet::Main,
            Some(PUSH_BUTTON_CODE),
            PUSH_BUTTON_CODE,
        );
        assert_eq!(
            active.record(&single),
            Some(0),
            "style 6 +0x148=0 -> press frame 1 -> record 0; no record 1 is invented"
        );
    }

    /// Fresh 7.55 statics: `FUN_004f60c0` reads `code & 0xf000` and maps
    /// kinds 0/0x1000/0x6000/0x7000/0xa000 to style 6 (`FUN_0042f5a0(6)`:
    /// rest base `+0x168 = 0`, `+0x148` decremented), kind `0xb000` to
    /// style 7 (rest base 1, `+0x148` decremented), kind `0x2000` to
    /// style 1 then `FUN_0042f910(1)` sets rest base 1, and kinds
    /// `0x4000`/`0xc000` to style 2 (rest base 1). Hover enter
    /// `FUN_004f6fd0` runs `FUN_0042f850` (`+0x164 = +0x168 + 1`) only for
    /// its listed kind arms; kind `0x6000` calls `FUN_0042f7c0`
    /// (`+0x148 + 1`), and kinds `0x3000`/`0x5000` have no hover frame
    /// arm. Evidence:
    /// `ev_c0f1bd7b19449c8eaebb5b66267dab489f506434949d2c0af38b9dbf721d3850`,
    /// `ev_300cbafdc1966780dda3d3d2c480addd9f0d28289d02d387c71c1b25e93f0043`,
    /// `ev_8f1dedd0b93b3c1043ecd3872335ee9e66b48147b6ff7894747fa828d9d27815`.
    #[test]
    fn messenger_kind_mask_selects_the_exe_style_setup() {
        let state = MessengerFrameState::default();
        let two = two_record_figure();
        let three = three_record_figure();

        // kind 0x2000 note row: style 1 + FUN_0042f910(1) rest base 1 ->
        // hover frame 2 -> record 1; press clamps to min(3, cap).
        let row = state.frame_for(MessengerSheet::Main, Some(NOTE_ROW_CODE), NOTE_ROW_CODE);
        assert_eq!(row.record(&two), Some(1));
        let mut row_press = MessengerFrameState::default();
        row_press.arm_press(MessengerSheet::Main, NOTE_ROW_CODE);
        assert_eq!(
            row_press
                .frame_for(MessengerSheet::Main, Some(NOTE_ROW_CODE), NOTE_ROW_CODE)
                .record(&three),
            Some(2)
        );

        // kind 0xb000 chat tab: style 7 rest base 1; rest record 0,
        // hover record 1, pressed record 2 on a three-record body.
        assert_eq!(
            state
                .frame_for(MessengerSheet::Main, None, CHAT_TAB_CODE)
                .record(&three),
            Some(0)
        );
        let mut chat = MessengerFrameState::default();
        chat.arm_press(MessengerSheet::Main, CHAT_TAB_CODE);
        assert_eq!(
            chat.frame_for(MessengerSheet::Main, Some(CHAT_TAB_CODE), CHAT_TAB_CODE)
                .record(&three),
            Some(2)
        );

        // kind 0x4000/c000 -> style 2 rest base 1: rest paints record 0.
        assert_eq!(
            state
                .frame_for(MessengerSheet::Main, None, 0x8620_4002)
                .record(&two),
            Some(0)
        );
        // kind 0x3000/0x5000 have no hover arm in FUN_004f6fd0: no repaint.
        assert_eq!(
            state
                .frame_for(MessengerSheet::Main, Some(0x8620_5002), 0x8620_5002)
                .record(&two),
            None
        );
        assert_eq!(
            state
                .frame_for(MessengerSheet::Main, Some(0x8620_3002), 0x8620_3002)
                .record(&two),
            None
        );
        // kind 0x6000 style 6 hover runs FUN_0042f7c0: last record.
        assert_eq!(
            state
                .frame_for(MessengerSheet::Main, Some(0x8620_6002), 0x8620_6002)
                .record(&two),
            Some(1)
        );
    }
}
