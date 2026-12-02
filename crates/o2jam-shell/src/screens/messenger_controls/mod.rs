//! Static dispatch for the Messenger control families.
//!
//! The 7.55 main sheet is parked: the boot stages its rects but no 7.55
//! capture mounts it, so no live input path reaches these arms (ADR-0012,
//! `docs/dialog-frame-states.md`). These modules port the decompiled
//! dispatch behaviour as a seam model and pin its constants. A live mount
//! pin is the next evidence step before any of them can close a
//! player-visible leg.

/// UI event word built by the exe at file `0x478c90`:
/// `(code << 0x10) | (subtype & 0xfff)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SheetEvent {
    /// High word: the sheet event the parent receives.
    pub code: u32,
    /// Low 12 bits: the arm's subtype.
    pub subtype: u32,
}

impl SheetEvent {
    /// Build one UI event with the exe's two fields.
    #[must_use]
    pub const fn new(code: u32, subtype: u32) -> Self {
        Self { code, subtype }
    }
}

pub mod emotion;
pub mod friend_rows;
pub mod main_chrome;
pub mod nickname;
pub mod note_dialog;
pub mod note_rows;
pub mod whisper;
