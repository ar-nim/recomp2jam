//! Change-nickname sheet dispatch, ported from `FUN_0045bd50` (file `0x5bd50`).
//!
//! The sheet's dispatcher holds three arms. `0x2e200004` is the messenger's
//! `IDC_BUTTON_SEARCHNICKNAME` and carries the whole nickname lookup; the
//! sheet's own OK `0x2e200005` re-enters that same arm through the object's
//! control virtual (file `0x5c225`), so OK behaves exactly like SEARCH.
//! CANCEL `0x2e200006` posts the close event and notifies the parent.
//!
//! The accepted arm queues request `0x13a8` (5032 `CheckName`) and closes;
//! it does not notify the parent and does not clear the edit.
//!
//! Evidence: assembly `ev_a0784c645e5640da271f0889e80c151752e68078226c81cc64984a83a7efa80a`,
//! sender `ev_1e483f3b8ac3842dc5144c263c091209ab43ecf5daa55733b3b55fe0783887d5`.

use crate::avatar::ScenePlacement;
use crate::screens::paint::{dialog_origin, rect_hit};
use o2jam_render::Rect;

use super::super::messenger_controls::nickname::{
    self, NicknameLookupOutcome, NicknameRejection, NicknameRequest,
};
use super::super::messenger_controls::nickname::{
    NOTICE_EMPTY_OR_TOO_LONG, NOTICE_SAME_AS_CURRENT,
};
use super::SheetEvent;

/// `IDC_BUTTON_CHANGENICKNAME_OK`. Compare at file `0x5bddb`.
pub const OK_CODE: u32 = 0x2e20_0005;
/// `IDC_BUTTON_SEARCHNICKNAME`, the arm OK forwards to. Compare at file `0x5bdcf`.
pub const SEARCH_FORWARD_CODE: u32 = 0x2e20_0004;
/// `IDC_BUTTON_CHANGENICKNAME_CANCEL`. Compare at file `0x5bdeb`.
pub const CANCEL_CODE: u32 = 0x2e20_0006;
/// Wire request the accepted arm queues. Pushed at file `0x5c200`.
pub const REQUEST_ID: u16 = 0x13a8;
/// Parent notification first argument. Pushed at file `0x5c260`.
pub const PARENT_EVENT: u32 = 0xf;
/// Close event both closing arms post. Files `0x5c210` and `0x5c23f`.
pub const CLOSE_EVENT: SheetEvent = SheetEvent::new(100, 0);

/// Parent notification the cancel arm emits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParentNotification {
    /// First argument of the parent virtual, always `0xf`.
    pub event: u32,
    /// The dialog's own word at `+0x10`, passed as the second argument.
    pub dialog_word: u32,
}

/// One change-nickname press outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeNicknameAction {
    /// Queue request `0x13a8` with the drafted name, then close.
    Accept {
        /// Wire request id.
        request: u16,
        /// Close event the arm posts after the request.
        event: SheetEvent,
    },
    /// Show the notice named by the rejected gate and leave the sheet open.
    Refuse(NicknameRejection),
    /// Close and notify the parent, posting no request.
    Cancel {
        /// Close event the arm posts.
        event: SheetEvent,
        /// Notification the arm emits.
        notification: ParentNotification,
    },
}

/// Resolve one change-nickname press. Unknown codes have no arm.
#[must_use]
pub fn action_for(
    code: u32,
    request: &NicknameRequest,
    dialog_word: u32,
) -> Option<ChangeNicknameAction> {
    match code {
        SEARCH_FORWARD_CODE | OK_CODE => {
            match nickname::action_for(SEARCH_FORWARD_CODE, request)? {
                NicknameLookupOutcome::PostAndClose { event_code, close } => {
                    Some(ChangeNicknameAction::Accept {
                        request: u16::try_from(event_code).expect("the search request id fits u16"),
                        event: close,
                    })
                }
                NicknameLookupOutcome::Rejected(reason) => {
                    Some(ChangeNicknameAction::Refuse(reason))
                }
            }
        }
        CANCEL_CODE => Some(ChangeNicknameAction::Cancel {
            event: CLOSE_EVENT,
            notification: ParentNotification {
                event: PARENT_EVENT,
                dialog_word,
            },
        }),
        _ => None,
    }
}

/// Caption the writer stages when the sheet opens. The mount passes the
/// server's answer as text; the writer parses it with `_atol` and shows one
/// of three captions (`FUN_0045b7e0`, file `0x5b7e0`, notices at files
/// `0x6461a8`, `0x646168` and `0x646120`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeNicknamePrelude {
    /// Answer `0`: the nickname is available.
    Available,
    /// Answer `1`: the nickname is taken.
    Unavailable,
    /// Answer `-99`: the rename is refused.
    Refused,
}

impl ChangeNicknamePrelude {
    /// Prelude the answer word selects, if any.
    #[must_use]
    pub const fn for_answer(answer: i32) -> Option<Self> {
        match answer {
            0 => Some(Self::Available),
            1 => Some(Self::Unavailable),
            -99 => Some(Self::Refused),
            _ => None,
        }
    }

    /// Text address the writer shows for this prelude.
    #[must_use]
    pub const fn caption(self) -> u32 {
        match self {
            Self::Available => super::NOTICE_NICKNAME_AVAILABLE,
            Self::Unavailable => super::NOTICE_NICKNAME_UNAVAILABLE,
            Self::Refused => super::NOTICE_NICKNAME_REFUSED,
        }
    }
}

/// The sheet's label control, the target of the opening caption and of every
/// refusal notice (`FUN_0050f520` on the dialog's `+0x38c`, files `0x5bee8`
/// and `0x5c0d5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeNicknameSheet {
    draft: String,
    current: String,
    caption: u32,
}

/// Runtime inputs the OK gates read that ship no local copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SheetInputs {
    /// The edit's own character cap at `+0xc8`. `None` is OPEN: the writer
    /// derives it from the control's rect and character advance
    /// (`FUN_00517f00`, file `0x117f00`), so no static number can stand in.
    pub cap: Option<usize>,
    /// First word list matched (object `0x762b40`, file `0x402930`).
    pub banned_word: bool,
    /// Second word list matched (object `0x762b40`, file `0x402eb0`).
    pub reserved_word: bool,
}

impl ChangeNicknameSheet {
    /// Mount the sheet with the current nickname already in its edit and the
    /// caption the answer word selects. The label starts on that caption
    /// because the writer shows it before any gate can refuse a draft
    /// (`FUN_0045b7e0`, file `0x5b7e0`).
    #[must_use]
    pub fn new(current: &str, prelude: ChangeNicknamePrelude) -> Self {
        Self {
            draft: current.to_owned(),
            current: current.to_owned(),
            caption: prelude.caption(),
        }
    }

    /// Text currently in the edit.
    #[must_use]
    pub fn draft(&self) -> &str {
        &self.draft
    }

    /// Nickname the sheet opened with, compared at `+0x188`.
    #[must_use]
    pub fn current(&self) -> &str {
        &self.current
    }

    /// Text address the label currently shows.
    #[must_use]
    pub const fn caption(&self) -> u32 {
        self.caption
    }

    /// Type one char. Control characters never enter the edit.
    pub fn push_char(&mut self, typed: char) -> bool {
        if typed.is_control() {
            return false;
        }
        self.draft.push(typed);
        true
    }

    /// Erase one char. Returns `false` when the edit was empty.
    pub fn pop(&mut self) -> bool {
        self.draft.pop().is_some()
    }

    /// Replace the label text, the exe's refusal path.
    pub fn show(&mut self, caption: u32) {
        self.caption = caption;
    }

    /// Inputs the dispatcher reads for the draft now in the edit.
    #[must_use]
    pub fn request(&self, inputs: SheetInputs) -> NicknameRequest {
        NicknameRequest {
            candidate: self.draft.as_bytes().to_vec(),
            current: self.current.as_bytes().to_vec(),
            max_len: inputs.cap.unwrap_or(usize::MAX),
            bad_word: inputs.banned_word,
            reserved_word: inputs.reserved_word,
        }
    }
}

/// Label control the caption and the refusal notices are written into
/// (`0x2e400003`, `IDC_TEXT_CHANGENICKNAME`).
pub const LABEL_CODE: u32 = 0x2e40_0003;
/// Edit control holding the drafted nickname (`0x2e300002`,
/// `IDC_EDIT_CHANGENICKNAME`).
pub const EDIT_CODE: u32 = 0x2e30_0002;

/// Opening caption for answer `0` (file `0x2461a8`): the sheet asks for the
/// duplicate check first and names its 2-to-10-character window.
const CAPTION_AVAILABLE: &[u8] = &[
    0xB4, 0xD0, 0xB3, 0xD7, 0xC0, 0xD3, 0x20, 0xC1, 0xDF, 0xBA, 0xB9, 0x20, 0xB0, 0xCB, 0xBB, 0xE4,
    0xB8, 0xA6, 0x20, 0xB8, 0xD5, 0xC0, 0xFA, 0x20, 0xC3, 0xBC, 0xC5, 0xA9, 0xC7, 0xD8, 0xC1, 0xD6,
    0xBC, 0xBC, 0xBF, 0xE4, 0x21, 0x0A, 0x0A, 0x32, 0xB1, 0xDB, 0xC0, 0xDA, 0x20, 0xC0, 0xCC, 0xBB,
    0xF3, 0x20, 0x31, 0x30, 0xB1, 0xDB, 0xC0, 0xDA, 0xC0, 0xCC, 0xC7, 0xCF, 0xB7, 0xCE, 0x20, 0xC0,
    0xD4, 0xB7, 0xC2, 0xC7, 0xD8, 0xC1, 0xD6, 0xBC, 0xBC, 0xBF, 0xE4,
];
/// Opening caption for answer `1` (file `0x246168`): the name is in use.
const CAPTION_UNAVAILABLE: &[u8] = &[
    0xC7, 0xF6, 0xC0, 0xE7, 0x20, 0xC0, 0xD4, 0xB7, 0xC2, 0xC7, 0xCF, 0xBD, 0xC5, 0x20, 0xB4, 0xD0,
    0xB3, 0xD7, 0xC0, 0xD3, 0xC0, 0xBA, 0x20, 0xBB, 0xE7, 0xBF, 0xEB, 0xC1, 0xDF, 0xC0, 0xD4, 0xB4,
    0xCF, 0xB4, 0xD9, 0x21, 0x0A, 0x0A, 0xB4, 0xD9, 0xBD, 0xC3, 0x20, 0xC0, 0xD4, 0xB7, 0xC2, 0xC7,
    0xD8, 0xC1, 0xD6, 0xBC, 0xBC, 0xBF, 0xE4, 0x21,
];
/// Opening caption for answer `-99` (file `0x246120`): a symbol error.
const CAPTION_REFUSED: &[u8] = &[
    0xC0, 0xD4, 0xB7, 0xC2, 0xC7, 0xCF, 0xBD, 0xC5, 0x20, 0xB4, 0xDC, 0xBE, 0xEE, 0xC1, 0xDF, 0x20,
    0xC6, 0xAF, 0xBC, 0xF6, 0x28, 0xB1, 0xE2, 0xC8, 0xA3, 0x29, 0xB9, 0xAE, 0xC0, 0xDA, 0x0A, 0xBF,
    0xC0, 0xB7, 0xF9, 0xB0, 0xA1, 0x20, 0xB9, 0xDF, 0xBB, 0xFD, 0xC7, 0xDF, 0xBD, 0xC0, 0xB4, 0xCF,
    0xB4, 0xD9, 0x2E, 0x0A, 0xB4, 0xD9, 0xBD, 0xC3, 0x20, 0xC0, 0xD4, 0xB7, 0xC2, 0xC7, 0xD8, 0xC1,
    0xD6, 0xBC, 0xBC, 0xBF, 0xE4, 0x21,
];
/// Empty or over-cap refusal (file `0x246278`): the sheet asks for the name.
const CAPTION_EMPTY_OR_TOO_LONG: &[u8] = &[
    0xBA, 0xAF, 0xB0, 0xE6, 0xC7, 0xD2, 0x20, 0xB4, 0xD0, 0xB3, 0xD7, 0xC0, 0xD3, 0xC0, 0xBB, 0x20,
    0xC0, 0xD4, 0xB7, 0xC2, 0xC7, 0xCF, 0xBC, 0xBC, 0xBF, 0xE4, 0x21,
];
/// Unchanged-name refusal (file `0x246260`).
const CAPTION_SAME_AS_CURRENT: &[u8] = &[
    0xC7, 0xF6, 0xC0, 0xE7, 0x20, 0xB4, 0xD0, 0xB3, 0xD7, 0xC0, 0xD3, 0xB0, 0xFA, 0x20, 0xB0, 0xB0,
    0xBD, 0xC0, 0xB4, 0xCF, 0xB4, 0xD9, 0x21,
];

/// Control under one native point. The sheet frames its own dispatch codes
/// with `Dialog_*` sprites, and the shared dialog hit test skips such a
/// placement as a backdrop (`is_dialog_backdrop`, `paint.rs`), so the sheet
/// owns its own lookup the way the whisper sheet does (`whisper_control_at`,
/// `side.rs`). Child rects are parent-relative in storage, so the point is
/// tested against `dialog_origin + rect`.
#[must_use]
pub fn control_at(placements: &[ScenePlacement], x: i32, y: i32) -> Option<u32> {
    let (origin_x, origin_y) = dialog_origin(placements);
    placements
        .iter()
        .filter(|placed| matches!(placed.code, OK_CODE | CANCEL_CODE | SEARCH_FORWARD_CODE))
        .find(|placed| {
            rect_hit(
                &Rect {
                    x: placed.rect.x + origin_x,
                    y: placed.rect.y + origin_y,
                    w: placed.rect.w,
                    h: placed.rect.h,
                },
                x,
                y,
            )
        })
        .map(|placed| placed.code)
}

/// CP949 bytes for the four label texts this module renders. The other five
/// refusal texts stay address-only pins until a leg needs their ink.
#[must_use]
pub const fn caption_text(address: u32) -> Option<&'static [u8]> {
    match address {
        super::NOTICE_NICKNAME_AVAILABLE => Some(CAPTION_AVAILABLE),
        super::NOTICE_NICKNAME_UNAVAILABLE => Some(CAPTION_UNAVAILABLE),
        super::NOTICE_NICKNAME_REFUSED => Some(CAPTION_REFUSED),
        NOTICE_EMPTY_OR_TOO_LONG => Some(CAPTION_EMPTY_OR_TOO_LONG),
        NOTICE_SAME_AS_CURRENT => Some(CAPTION_SAME_AS_CURRENT),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(candidate: &[u8]) -> NicknameRequest {
        NicknameRequest {
            candidate: candidate.to_vec(),
            current: b"OTHER".to_vec(),
            max_len: 12,
            ..NicknameRequest::default()
        }
    }

    // Guard: the sheet's OK re-enters the SEARCH arm and the accepted bind
    // queues request 0x13a8 then closes, with no parent notification
    // (FUN_0045bd50, file 0x5bd50, files 0x5c1fc..0x5c223; sender
    // FUN_0045c330 file 0x5c330).
    /// Tier 0 seam guard: no live emitter posts the sheet mount yet
    /// (`docs/parity/coverage/dialogs.md`), so the static arm is the
    /// whole behaviour. Exe `FUN_0045bd50` (VA `0x45bd50`, file
    /// `0x5bd50`, `ev_faac94fb3cedffd4356314a8ef092457b1b8ae562eeab4b5e246a82d8e03c622`):
    /// OK code `0x2e200004` validates, then `FUN_0045c330(0x13a8,0,0)`
    /// and `FUN_00478c90(100,0,0,0)`; `0x2e200005` re-enters the same
    /// arm; no parent notification fires.
    #[test]
    fn change_nickname_ok_forwards_to_the_search_arm_and_posts_request_5032() {
        assert_eq!(
            action_for(OK_CODE, &request(b"peer"), 47),
            Some(ChangeNicknameAction::Accept {
                request: 0x13a8,
                event: SheetEvent::new(100, 0),
            })
        );
        assert_eq!(
            action_for(SEARCH_FORWARD_CODE, &request(b"peer"), 47),
            action_for(OK_CODE, &request(b"peer"), 47),
            "OK and SEARCH share one validation arm"
        );
        assert_eq!(REQUEST_ID, 5032);
    }

    // Guard: a refused OK leaves the sheet mounted and names the gate that
    // refused it (forbidden byte first, then the character class), so the
    // notice text differs per gate (FUN_0045bd50, files 0x5bedd and 0x5c036).
    /// Tier 0 seam guard. Exe `FUN_0045bd50` checks the forbidden-byte
    /// scan first (`' " &`, file `0x5bedd`, notice VA `0x6462cc`), then
    /// the ASCII/DBSCS character class (file `0x5c036`, notice VA
    /// `0x646294`); each refusal writes its caption and leaves the
    /// sheet mounted (`ev_faac94fb3cedffd4356314a8ef092457b1b8ae562eeab4b5e246a82d8e03c622`).
    #[test]
    fn change_nickname_ok_refusals_keep_the_sheet_and_name_their_gate() {
        assert_eq!(
            action_for(OK_CODE, &request(b"a b"), 0),
            Some(ChangeNicknameAction::Refuse(
                NicknameRejection::ForbiddenCharacter
            ))
        );
        assert_eq!(
            action_for(OK_CODE, &request(b"a-b"), 0),
            Some(ChangeNicknameAction::Refuse(
                NicknameRejection::InvalidCharacter
            ))
        );
        assert_eq!(
            NicknameRejection::ForbiddenCharacter.notice_address(),
            0x0064_62cc
        );
        assert_eq!(
            NicknameRejection::InvalidCharacter.notice_address(),
            0x0064_6294
        );
    }

    // Guard: CANCEL posts no request and emits the parent notification the
    // accepted arm does not (FUN_0045bd50, file 0x5bd50, arm at file
    // 0x5c23f pushing 0xf at file 0x5c260).
    /// Tier 0 seam guard. Exe `FUN_0045bd50` arm `0x2e200006` (file
    /// `0x5c23f`) posts `FUN_00478c90(100,0,0,0)` then calls the parent
    /// virtual with `(0xf, this+4, 0, 0)`; it posts no request
    /// (`ev_faac94fb3cedffd4356314a8ef092457b1b8ae562eeab4b5e246a82d8e03c622`).
    /// `OK` returns no parent notification (the accepted arm above).
    #[test]
    fn change_nickname_cancel_closes_and_notifies_the_parent_without_a_request() {
        assert_eq!(
            action_for(CANCEL_CODE, &request(b"peer"), 47),
            Some(ChangeNicknameAction::Cancel {
                event: SheetEvent::new(100, 0),
                notification: ParentNotification {
                    event: 0xf,
                    dialog_word: 47,
                },
            })
        );
        assert_eq!(action_for(0x2e20_0007, &request(b"peer"), 47), None);
    }

    // Guard: only answers 0, 1 and -99 stage an opening caption, and each
    // one has its own text site (FUN_0045b7e0, file 0x5b7e0; compare chain
    // at files 0x5b840..0x5b8a0).
    /// Tier 0 seam guard. Exe prelude `FUN_0045b7e0` (VA `0x45b7e0`,
    /// file `0x5b7e0`) reads the answer string with `_atol` and writes
    /// VA `0x6461a8` for 0, `0x646168` for 1, `0x646120` for -99; every
    /// other value writes nothing (`ev_f41f2d2b90d2b8ce3274e9341fbba9520a449e29efc7e841f9298a6b5998a38c`).
    #[test]
    fn change_nickname_preludes_are_keyed_by_the_answer_word() {
        assert_eq!(
            ChangeNicknamePrelude::for_answer(0).map(ChangeNicknamePrelude::caption),
            Some(0x0064_61a8)
        );
        assert_eq!(
            ChangeNicknamePrelude::for_answer(1).map(ChangeNicknamePrelude::caption),
            Some(0x0064_6168)
        );
        assert_eq!(
            ChangeNicknamePrelude::for_answer(-99).map(ChangeNicknamePrelude::caption),
            Some(0x0064_6120)
        );
        assert_eq!(ChangeNicknamePrelude::for_answer(7), None);
    }
}
