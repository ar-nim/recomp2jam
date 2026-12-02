//! Note-row dispatch, ported from file `0x61500` in 7.55.
//!
//! The arm runs only while object byte `+0x144` is one (the note tab). It
//! walks eight 16-byte hit rects at `+0xa0`, `+0x60` and `+0x80`. A press
//! on the first array calls the parent with event `0x35 + row`; the other
//! two arrays post event 24 with subtype 4 or 6 and text read from the
//! control's `+0x9c` data word. Batch evidence: `ev_53972dba…`.

use super::SheetEvent;

/// First note row. File `0x61500`, ev `ev_53972dba…`.
pub const FIRST_CODE: u32 = 0x8604_2012;
/// Last note row. File `0x61500`, ev `ev_53972dba…`.
pub const LAST_CODE: u32 = 0x8604_2019;
/// The note list has eight rows. File `0x61500`, ev `ev_53972dba…`.
pub const ROW_COUNT: u32 = 8;
/// Object byte `+0x144` must equal one. File `0x61500`, ev `ev_53972dba…`.
pub const NOTE_TAB_WORD: u32 = 1;
/// Parent event for the first row; later rows add their index. File `0x61500`, ev `ev_53972dba…`.
pub const ROW_EVENT_FIRST: u32 = 0x35;
/// Hit rect arrays advance one `tagRECT` per row. File `0x61500`, ev `ev_53972dba…`.
pub const RECT_STRIDE: u32 = 0x10;
/// First rect array. File `0x61500`, ev `ev_53972dba…`.
pub const BODY_RECT_BASE: u32 = 0xa0;
/// Second rect array. File `0x61500`, ev `ev_53972dba…`.
pub const NAME_RECT_BASE: u32 = 0x60;
/// Third rect array. File `0x61500`, ev `ev_53972dba…`.
pub const DATE_RECT_BASE: u32 = 0x80;
/// Event used by the second and third arrays. File `0x61500`, ev `ev_53972dba…`.
pub const TEXT_EVENT: u32 = 0x18;
/// Subtype from the second array. File `0x61500`, ev `ev_53972dba…`.
pub const NAME_SUBTYPE: u32 = 4;
/// Subtype from the third array. File `0x61500`, ev `ev_53972dba…`.
pub const DATE_SUBTYPE: u32 = 6;
/// Row control's text data word. File `0x61500`, ev `ev_53972dba…`.
pub const ROW_TEXT_WORD: u32 = 0x9c;

/// Which of the note row's three hit rectangles received the press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteRowHit {
    /// First rect: open the note on the parent.
    Body,
    /// Second rect: show the sender text.
    Name,
    /// Third rect: show the date text.
    Date,
}

/// State word tested before the note-row loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoteRowState {
    /// Object dword `+0x144`: one while the note tab is shown.
    pub tab_word: u32,
}

/// One note-row arm's outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteRowAction {
    /// Parent event `0x35 + row` for the pressed note.
    Select {
        /// Zero-based note row.
        row: u32,
        /// Event code passed to the parent.
        event: u32,
    },
    /// Event 24 with the formatted text of the pressed row.
    ShowText {
        /// Zero-based note row.
        row: u32,
        /// Four or six, per the hit rect.
        subtype: u32,
        /// Sheet event posted through the event builder.
        event: SheetEvent,
    },
}

/// Resolve one note-row control. Unknown codes and inactive tabs have no arm.
#[must_use]
pub fn action_for(code: u32, hit: NoteRowHit, state: NoteRowState) -> Option<NoteRowAction> {
    if state.tab_word != NOTE_TAB_WORD {
        return None;
    }
    let row = row_for_code(code)?;
    match hit {
        NoteRowHit::Body => Some(NoteRowAction::Select {
            row,
            event: ROW_EVENT_FIRST + row,
        }),
        NoteRowHit::Name => Some(NoteRowAction::ShowText {
            row,
            subtype: NAME_SUBTYPE,
            event: SheetEvent::new(TEXT_EVENT, NAME_SUBTYPE),
        }),
        NoteRowHit::Date => Some(NoteRowAction::ShowText {
            row,
            subtype: DATE_SUBTYPE,
            event: SheetEvent::new(TEXT_EVENT, DATE_SUBTYPE),
        }),
    }
}

/// Translate one control code to its zero-based note row.
#[must_use]
pub const fn row_for_code(code: u32) -> Option<u32> {
    if code >= FIRST_CODE && code <= LAST_CODE {
        Some(code - FIRST_CODE)
    } else {
        None
    }
}

/// Byte offset of one row's rect in the named array.
#[must_use]
pub const fn rect_offset(base: u32, row: u32) -> u32 {
    base + row * RECT_STRIDE
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE_TAB: NoteRowState = NoteRowState {
        tab_word: NOTE_TAB_WORD,
    };

    // tier 0 seam: no live Messenger sheet mount (ADR-0012); the eight
    // rows are pinned at file 0x61500,
    // ev_53972dba56ef0659711d2986a4f68352bbf250e17684718ac1bb8db2319b84b2.
    #[test]
    fn all_eight_note_rows_share_one_contiguous_dispatch_range() {
        for row in 0..ROW_COUNT {
            assert_eq!(row_for_code(FIRST_CODE + row), Some(row));
        }
        assert_eq!(row_for_code(FIRST_CODE - 1), None);
        assert_eq!(row_for_code(LAST_CODE + 1), None);
    }

    // tier 0 seam: no live sheet mount; the first rect calls the parent
    // with 0x35 + row. Exe file 0x61500, ev_53972dba… .
    #[test]
    fn note_body_press_calls_the_parent_with_53_plus_the_row_index() {
        assert_eq!(
            action_for(FIRST_CODE, NoteRowHit::Body, NOTE_TAB),
            Some(NoteRowAction::Select {
                row: 0,
                event: 0x35,
            })
        );
        assert_eq!(
            action_for(LAST_CODE, NoteRowHit::Body, NOTE_TAB),
            Some(NoteRowAction::Select {
                row: 7,
                event: 0x3c,
            })
        );
    }

    // tier 0 seam: no live sheet mount; the other two rects post event 24
    // with subtypes 4 and 6. Exe file 0x61500, ev_53972dba… .
    #[test]
    fn note_name_and_date_presses_post_event_24_with_subtypes_four_and_six() {
        assert_eq!(
            action_for(FIRST_CODE + 3, NoteRowHit::Name, NOTE_TAB),
            Some(NoteRowAction::ShowText {
                row: 3,
                subtype: 4,
                event: SheetEvent::new(0x18, 4),
            })
        );
        assert_eq!(
            action_for(FIRST_CODE + 3, NoteRowHit::Date, NOTE_TAB),
            Some(NoteRowAction::ShowText {
                row: 3,
                subtype: 6,
                event: SheetEvent::new(0x18, 6),
            })
        );
        assert_eq!(ROW_TEXT_WORD, 0x9c);
    }

    // tier 0 seam: no live sheet mount; the loop is gated by byte +0x144.
    // Exe file 0x61500, ev_53972dba… .
    #[test]
    fn note_rows_have_no_arm_outside_the_note_tab() {
        assert_eq!(
            action_for(FIRST_CODE, NoteRowHit::Body, NoteRowState::default()),
            None
        );
        assert_eq!(
            action_for(LAST_CODE, NoteRowHit::Date, NoteRowState { tab_word: 2 }),
            None
        );
    }

    // tier 0 seam: no live sheet mount; the three arrays use a 16-byte
    // row stride. Exe file 0x61500, ev_53972dba… .
    #[test]
    fn note_row_rect_arrays_have_sixteen_byte_rows() {
        assert_eq!(rect_offset(BODY_RECT_BASE, 5), 0xa0 + 0x50);
        assert_eq!(rect_offset(NAME_RECT_BASE, 5), 0x60 + 0x50);
        assert_eq!(rect_offset(DATE_RECT_BASE, 5), 0x80 + 0x50);
    }
}
