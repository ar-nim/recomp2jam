//! Conference sheet (`DIALOG_CONFERENCE`) CLOSE dispatch, ported from
//! `FUN_0045f4e0` in 7.55.
//!
//! The sheet class is `CDConference`. Its constructor `FUN_0045ee30` (VA
//! `0x45ee30`, file `0x5ee30`) stamps the primary vftable at `0x6468e4` and
//! the secondary at `0x6468d0`; its show arm `FUN_0045ef60` (VA `0x45ef60`,
//! file `0x5ef60`) runs the writer `FUN_0045f5d0` (VA `0x45f5d0`, file
//! `0x5f5d0`), which resolves the sheet's three paint ids: the frame plate
//! `0x85100001`, the web plate `0x85500002` and the close chrome
//! `0x85200003`. Only the close chrome has a click arm; the two plates are
//! paint targets with no client-side consumer, so they are named here in
//! prose rather than pinned as constants nothing reads. The one click arm
//! is the class' command virtual `FUN_0045f4e0` (VA `0x45f4e0`, file
//! `0x5f4e0`): vtable slot 10 (offset `+0x28`), pointer stored at
//! `0x64690c`, no direct caller, so the control pump reaches it through the
//! slot. A press on `0x85200003` posts the sheet-close event `(100, 0)` and
//! nothing else: no cue, no wire frame, no text write.
//!
//! Evidence: arm read
//! `ev_18a5bda1f4f02a7d4871975b6af1128f79370b0e8149cee4c874ef93121666c9`,
//! constructor/show/writer batch
//! `ev_4dad00e8fcd13157d83ad227e2c1015ae016dad7e1e8be94da1c0eb34f1b63a6`,
//! vtable slot `ev_f2754061f58c93288ecc0f94f66d391adb0e14953cff31f525ae93e4f2c53ae0`,
//! vftable stamps `ev_6683fe8360ed06504da9470c8390e929e90717f015913858cb06b175340a8497`,
//! no direct caller `ev_1494d65c7824b6ad349b9fad355d0258823da912cde491a93d593154b6966f34`,
//! whole-image literal sweep
//! `ev_271ab0a0b5604178b6bcda0f8aaa94b0b694739de335ac83a20444da3b7e5e31`,
//! rect override `ev_fbf02c89c3416455c36bd9ed434f9ddf9d04046685dd9c2791107d2d413301ba`.

use crate::avatar::ScenePlacement;

use super::SheetEvent;

/// `IDC_BUTTON_CONFERENCE_CLOSE`: the sheet's only click arm. File
/// `0x5f4e0`, `FUN_0045f4e0`.
pub const CLOSE_CODE: u32 = 0x8520_0003;
/// Close event posted through `FUN_00478c90`. File `0x5f4e0`,
/// `FUN_0045f4e0`.
pub const CLOSE_EVENT: SheetEvent = SheetEvent::new(100, 0);
/// The show-time writer translates the CLOSE control `+0x32` native px in
/// x before it is drawn or hit-tested: it reads the bind rect through
/// `FUN_00548640` and writes it back through `FUN_005487b0` with both x
/// edges raised by `0x32`. File `0x5f5d0`, `FUN_0045f5d0`; the two rect
/// helpers are pinned in the same evidence id.
pub const CLOSE_RECT_X_SHIFT: i32 = 0x32;

/// What one conference chrome does to the sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConferenceAction {
    /// Post the close event; the arm reads nothing else.
    Close {
        /// Close event posted to the parent.
        event: SheetEvent,
    },
}

/// Resolve one conference control. The frame and web plates are paint
/// targets, so they have no arm; unknown codes have none either.
#[must_use]
pub const fn action_for(code: u32) -> Option<ConferenceAction> {
    match code {
        CLOSE_CODE => Some(ConferenceAction::Close { event: CLOSE_EVENT }),
        _ => None,
    }
}

/// The placements of a mounted conference sheet: the staged bind rects
/// with the CLOSE control translated by [`CLOSE_RECT_X_SHIFT`], exactly
/// what the exe's writer does before the sheet draws. Every other id
/// keeps its bind rect.
#[must_use]
pub fn mounted_placements(bind: &[ScenePlacement]) -> Vec<ScenePlacement> {
    bind.iter()
        .map(|placed| {
            let mut mounted = placed.clone();
            if mounted.code == CLOSE_CODE {
                mounted.rect.x += CLOSE_RECT_X_SHIFT;
            }
            mounted
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placed(code: u32, x: i32, y: i32, w: u32, h: u32) -> ScenePlacement {
        ScenePlacement {
            id: format!("0x{code:08X}"),
            code,
            sprite: None,
            rect: o2jam_render::Rect { x, y, w, h },
            role: crate::avatar::PlacementRole::Single,
        }
    }

    // Tier 0 seam guard. The ids are spelled as literals: a test that reads
    // them back through the constants would stay green under a wrong
    // constant. File 0x5f4e0,
    // ev_18a5bda1f4f02a7d4871975b6af1128f79370b0e8149cee4c874ef93121666c9.
    /// Tier 0 seam guard: parked sheet, static arm is the whole behaviour.
    /// Exe `FUN_0045f4e0` (VA `0x45f4e0`, file `0x5f4e0`) posts close
    /// event `(100, 0)` for `0x85200003`
    /// (`ev_18a5bda1f4f02a7d4871975b6af1128f79370b0e8149cee4c874ef93121666c9`).
    #[test]
    fn conference_close_chrome_closes_the_sheet_with_event_100() {
        assert_eq!(
            action_for(0x8520_0003),
            Some(ConferenceAction::Close {
                event: SheetEvent::new(100, 0)
            })
        );
    }

    // The writer resolves the frame and web plates as paint ids only, and
    // the arm reads nothing but the close code. Files 0x5f4e0 and 0x5f5d0,
    // ev_4dad00e8fcd13157d83ad227e2c1015ae016dad7e1e8be94da1c0eb34f1b63a6.
    /// Tier 0 seam guard: the writer `FUN_0045f5d0` (file `0x5f5d0`)
    /// resolves `0x85100001` and `0x85500002` as paint ids only; no
    /// click arm reads them (`ev_4dad00e8fcd13157d83ad227e2c1015ae016dad7e1e8be94da1c0eb34f1b63a6`).
    #[test]
    fn conference_frame_and_web_plates_carry_no_click_arm() {
        for code in [0x8510_0001, 0x8550_0002, 0x8500_0000, 0] {
            assert_eq!(action_for(code), None, "0x{code:08X} must have no arm");
        }
    }

    // The arm's whole body is the one close event, so the constants are the
    // behaviour: the shipped close id, the event word, and the show-time
    // shift the writer applies to that control. Files 0x5f4e0 and 0x5f5d0.
    /// Tier 0 seam guard: constants are the whole arm. `0x85200003`,
    /// event `(100, 0)`, and the CLOSE rect x shift `0x32` come from
    /// `FUN_0045f4e0`/`FUN_0045f5d0` (files `0x5f4e0`/`0x5f5d0`,
    /// `ev_18a5bda1f4f02a7d4871975b6af1128f79370b0e8149cee4c874ef93121666c9`,
    /// `ev_fbf02c89c3416455c36bd9ed434f9ddf9d04046685dd9c2791107d2d413301ba`).
    #[test]
    fn conference_close_event_is_the_pinned_event_word() {
        assert_eq!(CLOSE_CODE, 0x8520_0003);
        assert_eq!(CLOSE_EVENT.code, 100);
        assert_eq!(CLOSE_EVENT.subtype, 0);
        assert_eq!(CLOSE_RECT_X_SHIFT, 0x32);
    }

    // The show-time writer raises both x edges of the CLOSE control by
    // 0x32 and leaves every other id alone. Files 0x5f5d0 (writer),
    // 0x548640 (rect read) and 0x5487b0 (rect write),
    // ev_fbf02c89c3416455c36bd9ed434f9ddf9d04046685dd9c2791107d2d413301ba.
    /// Tier 0 seam guard: the show writer raises both x edges of the
    /// CLOSE control by `0x32` through `FUN_00548640`/`FUN_005487b0`
    /// (file `0x5f5d0`, `ev_fbf02c89c3416455c36bd9ed434f9ddf9d04046685dd9c2791107d2d413301ba`).
    #[test]
    fn conference_mount_shifts_only_the_close_control_in_x() {
        let bind = [
            placed(0x8510_0001, 300, 150, 200, 300),
            placed(0x8550_0002, 320, 170, 160, 240),
            placed(0x8520_0003, 500, 150, 40, 20),
        ];
        let mounted = mounted_placements(&bind);
        assert_eq!(
            mounted,
            vec![
                placed(0x8510_0001, 300, 150, 200, 300),
                placed(0x8550_0002, 320, 170, 160, 240),
                placed(0x8520_0003, 550, 150, 40, 20),
            ]
        );
    }
}
