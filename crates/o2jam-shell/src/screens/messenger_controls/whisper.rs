//! Whisper-sheet dispatch, ported from file `0x57970` in 7.55.
//!
//! The sheet is a peer picker, not a message composer: its mount record
//! carries a nickname prompt (literal at file `0x247d70`), and the
//! writer focuses one recipient edit capped at `0x14` bytes. OK reads
//! that edit, accepts a non-empty string shorter than `0x15` bytes,
//! posts the close event 100, copies `0x100` bytes of the name, resolves
//! it against the user-list vector with `FUN_00457bc0` (storing the
//! match index at `+0x11064`), and posts parent event `(0xf, 1)` to the
//! screen's secondary interface. In Room that forwarder
//! (`FUN_0048c2f0`) pushes task `0xf`; the state task handler
//! `FUN_00490870` sees code `0x11`/subtype 1 and lights the WHISPER tab
//! with mode word `+0x78 = 3`. CANCEL posts close 100, saves the sheet's
//! 16-bit `+0x18c` into global `0x7795f4`, and posts parent `(0xf, 0)`
//! (ALL tab, mode 0). Neither arm posts a wire frame; the next Room
//! chat Enter reads mode `+0x78` (`FUN_00492960`) and the selected peer
//! name (`FUN_00457600`) to choose 2017. Fresh batches:
//! `ev_223bf1082c76b3ba4e0c80675065b3f159331f7bbe8fbe90bf7ea6ed01d545f9`
//! (`FUN_00457970`), `ev_9c0a5522d180e65263022eda151fac0676355d1fe24d72c4d083f18566108f73`
//! (`FUN_0048c2f0`, `FUN_00490870`),
//! `ev_a2dd0382279e98a04e9f40969e440b9bd3915e8c2cae6a6548f306ea2847173d`
//! (`FUN_00457600`, `FUN_00492960`).

use super::SheetEvent;

/// OK button. File `0x57970`, ev `ev_96765d47…`.
pub const OK_CODE: u32 = 0x2920_0004;
/// Cancel button. File `0x57970`, ev `ev_96765d47…`.
pub const CANCEL_CODE: u32 = 0x2920_0005;
/// Recipient edit the writer focuses on the mount (`0x29300003`).
/// Writer `FUN_004572c0` VA `0x4572c0` / file `0x572c0`, ev
/// `ev_2211eb8f41faed9254864e38faf192f8fdf2079d45e4168a0e66ad48a9b97457`.
pub const RECIPIENT_EDIT_CODE: u32 = 0x2930_0003;
/// Byte cap the writer writes into that edit (`0x14`), the same limit the
/// OK arm reads back. File `0x572c0`, ev `ev_2211eb8f…`.
pub const RECIPIENT_EDIT_MAX_BYTES: usize = 0x14;
/// The exe rejects a recipient of length 0 or 0x15 and above. File `0x57970`, ev `ev_96765d47…`.
pub const RECIPIENT_LENGTH_EXCLUSIVE_MAX: usize = 0x15;
/// Bytes copied from the edit buffer before the name is resolved: the
/// exe copies `0x40` dwords, so `0x100` bytes. File `0x57970`, ev
/// `ev_2211eb8f…`.
pub const EDIT_COPY_BYTES: usize = 0x100;
/// Word saved by CANCEL. File `0x57970`, ev `ev_96765d47…`.
pub const CANCEL_WORD_OFFSET: u32 = 0x18c;
/// Global receiving that word. File `0x57970`, ev `ev_96765d47…`.
pub const CANCEL_WORD_GLOBAL: u32 = 0x0077_95f4;
/// Close event posted by both arms. File `0x478c90`, ev `ev_96765d47…`.
pub const CLOSE_EVENT: SheetEvent = SheetEvent::new(100, 0);
/// Parent sink event code both arms post. `FUN_00457970`, batch
/// `ev_223bf1082c76b3ba4e0c80675065b3f159331f7bbe8fbe90bf7ea6ed01d545f9`.
pub const PARENT_EVENT_CODE: u32 = 0x0f;
/// OK parent subtype: lights the WHISPER tab and writes mode 3 through
/// `FUN_00490870`, batch
/// `ev_9c0a5522d180e65263022eda151fac0676355d1fe24d72c4d083f18566108f73`.
pub const OK_PARENT_SUBTYPE: u32 = 1;
/// CANCEL parent subtype: relights ALL and writes mode 0 through
/// `FUN_00490870`, same batch.
pub const CANCEL_PARENT_SUBTYPE: u32 = 0;

/// Text the whisper sheet holds when a button is pressed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WhisperForm {
    /// Recipient nickname read by `FUN_00517fb0`.
    pub recipient: String,
    /// Message body sent with the recipient.
    pub content: String,
}

/// The sheet's one edit: the recipient nickname the player types.
///
/// The mount writer clears the edit, focuses it and caps it at
/// [`RECIPIENT_EDIT_MAX_BYTES`] bytes (`FUN_004572c0`, file `0x572c0`,
/// ev `ev_2211eb8f…`). The cap counts bytes, not characters, because the
/// exe hands the buffer to a byte-count gate.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WhisperRecipient {
    recipient: String,
}

impl WhisperRecipient {
    /// A freshly mounted sheet starts with an empty edit.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Typed recipient so far.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.recipient
    }

    /// Type one char. Returns `false` when the byte cap refuses it.
    pub fn push_char(&mut self, typed: char) -> bool {
        let grown = self.recipient.len() + typed.len_utf8();
        if typed.is_control() || grown > RECIPIENT_EDIT_MAX_BYTES {
            return false;
        }
        self.recipient.push(typed);
        true
    }

    /// Erase one char. Returns `false` when the edit was empty.
    pub fn pop(&mut self) -> bool {
        self.recipient.pop().is_some()
    }

    /// The form the OK/CANCEL arms read. The sheet carries no message
    /// body (its record text asks for a nickname), so `content` stays
    /// empty.
    #[must_use]
    pub fn form(&self) -> WhisperForm {
        WhisperForm {
            recipient: self.recipient.clone(),
            content: String::new(),
        }
    }
}

/// One whisper-sheet arm's outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhisperAction {
    /// OK: close the sheet, select the typed peer, and switch the Room
    /// chat to whisper mode. No wire frame rides this arm.
    SelectPeer {
        /// Validated recipient.
        recipient: String,
        /// Edit bytes copied by the exe.
        copied_bytes: usize,
        /// Close event 100 posted first.
        close_event: SheetEvent,
        /// Parent sink event `(0xf, 1)`.
        parent_event: SheetEvent,
    },
    /// Close the sheet, save the control's word, and return to public
    /// chat mode. No wire frame rides this arm.
    Cancel {
        /// Close event 100.
        event: SheetEvent,
        /// Parent sink event `(0xf, 0)`.
        parent_event: SheetEvent,
        /// Word offset read from the control.
        word_offset: u32,
        /// Global receiving the saved word.
        word_global: u32,
    },
}

/// True for the two control codes the sheet dispatches (`OK`, `CANCEL`).
/// The sheet's other three rects are its frame, list and edit
/// (`0x29100001`, `0x29400002`, `0x29300003`), which only the writer
/// touches.
#[must_use]
pub const fn is_sheet_control(code: u32) -> bool {
    matches!(code, OK_CODE | CANCEL_CODE)
}

/// Resolve one whisper button. An invalid recipient has no OK arm.
#[must_use]
pub fn action_for(code: u32, form: &WhisperForm) -> Option<WhisperAction> {
    match code {
        OK_CODE if valid_recipient(&form.recipient) => Some(WhisperAction::SelectPeer {
            recipient: form.recipient.clone(),
            copied_bytes: EDIT_COPY_BYTES,
            close_event: CLOSE_EVENT,
            parent_event: SheetEvent::new(PARENT_EVENT_CODE, OK_PARENT_SUBTYPE),
        }),
        OK_CODE => None,
        CANCEL_CODE => Some(WhisperAction::Cancel {
            event: CLOSE_EVENT,
            parent_event: SheetEvent::new(PARENT_EVENT_CODE, CANCEL_PARENT_SUBTYPE),
            word_offset: CANCEL_WORD_OFFSET,
            word_global: CANCEL_WORD_GLOBAL,
        }),
        _ => None,
    }
}

/// Byte length gate read at file `0x57970`: `0 < len < 0x15`.
fn valid_recipient(recipient: &str) -> bool {
    let length = recipient.len();
    length > 0 && length < RECIPIENT_LENGTH_EXCLUSIVE_MAX
}

#[cfg(test)]
mod tests {
    use super::*;

    // tier 0 seam: no live Whisper sheet mount (ADR-0012); OK validation
    // (`0 < len < 0x15`, 0x40-dword = 0x100-byte copy, close 100, parent
    // sink `(0xf, 1)`) is `FUN_00457970`, VA `0x457970`, batch
    // `ev_223bf1082c76b3ba4e0c80675065b3f159331f7bbe8fbe90bf7ea6ed01d545f9`.
    // The sheet carries no message body; its OK selects the peer in the
    // user list (`FUN_00457bc0`) and the parent `0xf` task switches Room
    // to WHISPER mode 3 (`FUN_0048c2f0`/`FUN_00490870`, batch
    // `ev_9c0a5522d180e65263022eda151fac0676355d1fe24d72c4d083f18566108f73`).
    #[test]
    fn whisper_ok_sends_a_one_to_twenty_byte_recipient_with_the_2017_codec() {
        let form = WhisperForm {
            recipient: "네임".to_owned(),
            content: "안녕".to_owned(),
        };
        assert_eq!(
            action_for(OK_CODE, &form),
            Some(WhisperAction::SelectPeer {
                recipient: "네임".to_owned(),
                copied_bytes: 0x100,
                close_event: SheetEvent::new(100, 0),
                parent_event: SheetEvent::new(0x0f, 1),
            })
        );
    }

    // tier 0 seam: no live sheet mount; the exclusive length gate
    // (`len != 0 && len < 0x15`) is `FUN_00457970`, VA `0x457970`,
    // `ev_18d80274ae6f051ac3bc73b570646ce1e6f133a3abe7f977137f8f40e4dbe7e5`.
    #[test]
    fn whisper_ok_rejects_an_empty_or_twenty_one_byte_recipient() {
        let empty = WhisperForm::default();
        assert_eq!(action_for(OK_CODE, &empty), None);
        let too_long = WhisperForm {
            recipient: "a".repeat(0x15),
            ..WhisperForm::default()
        };
        assert_eq!(action_for(OK_CODE, &too_long), None);
        let last_valid = WhisperForm {
            recipient: "a".repeat(0x14),
            ..WhisperForm::default()
        };
        assert!(matches!(
            action_for(OK_CODE, &last_valid),
            Some(WhisperAction::SelectPeer { .. })
        ));
    }

    // tier 0 seam: the byte cap is the whole behavior of the edit until
    // the sheet mounts from boot (the Room leg
    // `tier3_live_room_whisper_tab_mounts_the_parked_sheet_from_boot`
    // drives the same field through the staged rects). Writer
    // `FUN_004572c0`, VA `0x4572c0`, pushes 0x14 into the edit writer
    // (`ev_18d80274ae6f051ac3bc73b570646ce1e6f133a3abe7f977137f8f40e4dbe7e5`).
    #[test]
    fn whisper_recipient_edit_stops_at_the_exe_byte_cap() {
        let mut edit = WhisperRecipient::new();
        for typed in "abcdefghij".chars() {
            assert!(edit.push_char(typed), "ten ASCII bytes fit");
        }
        // The cap counts bytes: each Hangul syllable costs three, so the
        // third one reaches nineteen bytes and the fourth cannot enter.
        for _ in 0..3 {
            assert!(
                edit.push_char('\u{c544}'),
                "three more bytes stay under 0x14"
            );
        }
        assert!(
            !edit.push_char('\u{c544}'),
            "twenty-two bytes overflow 0x14"
        );
        assert_eq!(edit.as_str().len(), 10 + 9, "only whole chars enter");
        assert!(edit.pop());
        assert_eq!(edit.as_str().len(), 10 + 6, "one erase removes one char");
        assert_eq!(
            edit.form(),
            WhisperForm {
                recipient: "abcdefghij\u{c544}\u{c544}".to_owned(),
                content: String::new(),
            },
            "the sheet carries a nickname and no message body"
        );
    }

    // tier 0 seam: no live sheet mount; CANCEL posts close 100 and
    // stores the 16-bit word at +0x18c into global 0x7795f4
    // (`FUN_00457970`, VA `0x457970`,
    // `ev_18d80274ae6f051ac3bc73b570646ce1e6f133a3abe7f977137f8f40e4dbe7e5`).
    #[test]
    fn whisper_cancel_closes_the_sheet_and_saves_the_control_word() {
        assert_eq!(
            action_for(CANCEL_CODE, &WhisperForm::default()),
            Some(WhisperAction::Cancel {
                event: SheetEvent::new(100, 0),
                parent_event: SheetEvent::new(0x0f, 0),
                word_offset: 0x18c,
                word_global: 0x0077_95f4,
            })
        );
    }
}
