//! Whisper-sheet dispatch, ported from file `0x57970` in 7.55.
//!
//! OK reads the typed recipient, accepts a non-empty string shorter than
//! 0x15 bytes, copies 0x40 bytes of the edit buffer and hands the pair to
//! the whisper send path (2017 in `docs/net-protocol.md`). CANCEL posts
//! the close event and stores the control's word at `+0x18c` into the
//! global at `0x7795f4`. Batch evidence: `ev_96765d47…`.

use super::SheetEvent;

/// OK button. File `0x57970`, ev `ev_96765d47…`.
pub const OK_CODE: u32 = 0x2920_0004;
/// Cancel button. File `0x57970`, ev `ev_96765d47…`.
pub const CANCEL_CODE: u32 = 0x2920_0005;
/// The exe rejects a recipient of length 0 or 0x15 and above. File `0x57970`, ev `ev_96765d47…`.
pub const RECIPIENT_LENGTH_EXCLUSIVE_MAX: usize = 0x15;
/// Bytes copied from the edit buffer before the send. File `0x57970`, ev `ev_96765d47…`.
pub const EDIT_COPY_BYTES: usize = 0x40;
/// Word saved by CANCEL. File `0x57970`, ev `ev_96765d47…`.
pub const CANCEL_WORD_OFFSET: u32 = 0x18c;
/// Global receiving that word. File `0x57970`, ev `ev_96765d47…`.
pub const CANCEL_WORD_GLOBAL: u32 = 0x0077_95f4;
/// Close event posted by CANCEL. File `0x478c90`, ev `ev_96765d47…`.
pub const CLOSE_EVENT: SheetEvent = SheetEvent::new(100, 0);
/// C→S opcode from `docs/net-protocol.md` §4c.
pub const WHISPER_OPCODE: u16 = 2017;

/// Text the whisper sheet holds when a button is pressed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WhisperForm {
    /// Recipient nickname read by `FUN_00517fb0`.
    pub recipient: String,
    /// Message body sent with the recipient.
    pub content: String,
}

/// One whisper-sheet arm's outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhisperAction {
    /// Send the addressed whisper through the existing codec.
    Send {
        /// Existing whisper opcode.
        opcode: u16,
        /// Validated recipient.
        recipient: String,
        /// Message body.
        content: String,
        /// Edit bytes copied by the exe.
        copied_bytes: usize,
    },
    /// Close the sheet and save the control's word.
    Cancel {
        /// Close event.
        event: SheetEvent,
        /// Word offset read from the control.
        word_offset: u32,
        /// Global receiving the saved word.
        word_global: u32,
    },
}

/// Resolve one whisper button. An invalid recipient has no OK arm.
#[must_use]
pub fn action_for(code: u32, form: &WhisperForm) -> Option<WhisperAction> {
    match code {
        OK_CODE if valid_recipient(&form.recipient) => Some(WhisperAction::Send {
            opcode: WHISPER_OPCODE,
            recipient: form.recipient.clone(),
            content: form.content.clone(),
            copied_bytes: EDIT_COPY_BYTES,
        }),
        OK_CODE => None,
        CANCEL_CODE => Some(WhisperAction::Cancel {
            event: CLOSE_EVENT,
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
    // is pinned at file 0x57970,
    // ev_96765d47730665aa3d6ea8b22cc4637a98ea3cfd299f06f8dcce1f4488bece98.
    #[test]
    fn whisper_ok_sends_a_one_to_twenty_byte_recipient_with_the_2017_codec() {
        let form = WhisperForm {
            recipient: "네임".to_owned(),
            content: "안녕".to_owned(),
        };
        assert_eq!(
            action_for(OK_CODE, &form),
            Some(WhisperAction::Send {
                opcode: 2017,
                recipient: "네임".to_owned(),
                content: "안녕".to_owned(),
                copied_bytes: 0x40,
            })
        );
    }

    // tier 0 seam: no live sheet mount; the exclusive length gate is at
    // file 0x57970, ev_96765d47… .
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
            Some(WhisperAction::Send { .. })
        ));
    }

    // tier 0 seam: no live sheet mount; CANCEL saves +0x18c and closes.
    // File 0x57970, ev_96765d47… .
    #[test]
    fn whisper_cancel_closes_the_sheet_and_saves_the_control_word() {
        assert_eq!(
            action_for(CANCEL_CODE, &WhisperForm::default()),
            Some(WhisperAction::Cancel {
                event: SheetEvent::new(100, 0),
                word_offset: 0x18c,
                word_global: 0x0077_95f4,
            })
        );
    }
}
