//! FREEINFO captions driven by the exe's pass word (#800).
//!
//! `FUN_004a8010` (VA `0x4a8010`, file `0xa8010`,
//! `ev_e69412bf0fccd22b7c48e2a47bbd72746845e6d8029d58ee92a78d04e3905449`)
//! picks two FREEINFO lines and skill rows from the word at `0x768b34`.
//! The wire writer of that word is not traced, so our staged
//! [`MyRoomPassInfo`] supplies it explicitly; the source stays OPEN. No
//! browser or purchase claim is made here. OPEN: the word-0 and
//! word-0x20/0x800 branches also read globals `DAT_007795bc`,
//! `DAT_00768b80`, `DAT_00768b84`, `DAT_0077959c`; this model stages the
//! simple no-extra-globals branch only. Next step: stage those globals
//! from their writers.

use super::{MYROOM_FREEINFO_COUNT, MYROOM_FREEINFO_FIRST_CODE};

/// Second FREEINFO code (`0x15400042`); the common branch writes the
/// skill rows from this code (overwriting the detail line). File
/// `0xa8010`, `ev_e69412bf0fccd22b7c48e2a47bbd72746845e6d8029d58ee92a78d04e3905449`.
const SKILL_ROWS_FROM_SECOND: u32 = MYROOM_FREEINFO_FIRST_CODE + 1;

/// Staged pass state for MyRoom's status face. Every field starts
/// empty, so the exe's blank case is the default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MyRoomPassInfo {
    /// Value of the exe's pass/membership word `0x768b34`.
    pub word: Option<u32>,
    /// Date string the exe formats into its `%s` slots.
    pub until: String,
    /// Names from the four 28-byte skill records, in record order.
    pub skills: Vec<String>,
}

/// First caption code of the four per-row skill labels. The exe's
/// loop starts at `0x15400043`, 28 bytes per record
/// (file `0xa8010`). The trailing two codes are not named FREEINFO in
/// the block dump; no row paints until a skill record is staged.
const FIRST_SKILL_ROW_CODE: u32 = MYROOM_FREEINFO_FIRST_CODE + 2;
/// Number of skill rows the exe loop can reach.
const SKILL_ROW_COUNT: usize = MYROOM_FREEINFO_COUNT;

/// FREEINFO lines and skill rows for the staged pass state. Each arm
/// follows the exe format strings read from `FUN_004a8010` (the CP949
/// bytes sit at files `0x2494a4`, `0x24947c`, `0x249530`, `0x24951c`,
/// `0x2494b8`, `0x2494cc`, `0x249548`, `0x249628`); later skill rows
/// replace an earlier line at the same code, matching the exe's two
/// write passes (file `0xa8010`).
#[must_use]
pub fn myroom_freeinfo_captions(pass: &MyRoomPassInfo) -> Vec<(u32, String)> {
    let Some(word) = pass.word else {
        return Vec::new();
    };
    let detail = "모든 곡을 자유롭게 연주 할 수 있습니다.";
    let mut captions: Vec<(u32, String)>;
    let skill_base: u32;
    match word {
        1 => {
            captions = vec![
                (MYROOM_FREEINFO_FIRST_CODE, "오투잼 PC방 이용 중".to_owned()),
                (
                    MYROOM_FREEINFO_FIRST_CODE + 1,
                    "전곡을 자유롭게 연주 할 수 있습니다.".to_owned(),
                ),
            ];
            skill_base = SKILL_ROWS_FROM_SECOND;
        }
        0x100 => {
            captions = vec![
                (
                    MYROOM_FREEINFO_FIRST_CODE,
                    "'자유이용제'을 이용 중 입니다.".to_owned(),
                ),
                (
                    MYROOM_FREEINFO_FIRST_CODE + 1,
                    format!("{} 까지", pass.until),
                ),
            ];
            skill_base = FIRST_SKILL_ROW_CODE;
        }
        2 | 4 | 8 | 0x10 | 0x40 | 0x80 | 0x200 | 0x400 | 0x420 => {
            captions = vec![
                (
                    MYROOM_FREEINFO_FIRST_CODE,
                    format!("자유이용제 ({})", pass.until),
                ),
                (MYROOM_FREEINFO_FIRST_CODE + 1, detail.to_owned()),
            ];
            skill_base = SKILL_ROWS_FROM_SECOND;
        }
        0x20 | 0x800 => {
            captions = vec![
                (MYROOM_FREEINFO_FIRST_CODE, "'전곡 무료 이용중'".to_owned()),
                (MYROOM_FREEINFO_FIRST_CODE + 1, detail.to_owned()),
            ];
            skill_base = SKILL_ROWS_FROM_SECOND;
        }
        0 => {
            captions = vec![
                (MYROOM_FREEINFO_FIRST_CODE, "'무한반지 이용중'".to_owned()),
                (
                    MYROOM_FREEINFO_FIRST_CODE + 1,
                    "모든 스킬반지를 사용 할 수 있습니다.".to_owned(),
                ),
            ];
            skill_base = SKILL_ROWS_FROM_SECOND;
        }
        _ => return Vec::new(),
    }
    for (index, name) in pass.skills.iter().take(SKILL_ROW_COUNT).enumerate() {
        if name.is_empty() {
            continue;
        }
        let code = skill_base + u32::try_from(index).unwrap_or(u32::MAX);
        captions.push((code, name.clone()));
    }
    let mut deduped: Vec<(u32, String)> = Vec::with_capacity(captions.len());
    for (code, text) in captions {
        if let Some(existing) = deduped.iter_mut().find(|(seen, _)| *seen == code) {
            existing.1 = text;
        } else {
            deduped.push((code, text));
        }
    }
    deduped
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `FUN_004a8010` word 1 writes the two fixed literals at file
    /// `0x2494a4`/`0x24947c` and no date suffix
    /// (`ev_e69412bf0fccd22b7c48e2a47bbd72746845e6d8029d58ee92a78d04e3905449`).
    /// Seam: pure freeinfo
    /// caption selector from the staged pass word; live paint path
    /// `paint_side -> paint_myroom_overlay -> paint_myroom_data`.
    #[test]
    fn picroom_pass_inks_its_pinned_two_lines() {
        let pass = MyRoomPassInfo {
            word: Some(1),
            until: "2026-12-31".to_owned(),
            skills: Vec::new(),
        };
        let captions = myroom_freeinfo_captions(&pass);
        assert_eq!(captions[0].1, "오투잼 PC방 이용 중");
        assert_eq!(captions[1].1, "전곡을 자유롭게 연주 할 수 있습니다.");
    }

    /// `FUN_004a8010` word 0x100 writes FREEINFO1 from the format at
    /// file `0x249530` and FREEINFO2 (`0x15400042`) from the date format
    /// at file `0x24951c`, then skill rows start at `0x15400043`
    /// (`ev_e69412bf0fccd22b7c48e2a47bbd72746845e6d8029d58ee92a78d04e3905449`).
    /// Seam: pure freeinfo caption selector from staged pass state.
    #[test]
    fn long_pass_adds_the_date_line_and_four_skill_rows() {
        let pass = MyRoomPassInfo {
            word: Some(0x100),
            until: "2027-01-01".to_owned(),
            skills: (1..=4).map(|index| format!("Skill{index}")).collect(),
        };
        let captions = myroom_freeinfo_captions(&pass);
        assert_eq!(captions.len(), 6);
        assert_eq!(captions[0].1, "'자유이용제'을 이용 중 입니다.");
        assert_eq!(captions[1].1, "2027-01-01 까지");
        assert_eq!(captions[2].0, FIRST_SKILL_ROW_CODE);
        assert_eq!(captions[2].1, "Skill1");
        assert_eq!(captions[5].1, "Skill4");
    }

    /// The 0x100 branch keeps the date at FREEINFO2 (`0x15400042`)
    /// when no skill records follow
    /// (`ev_e69412bf0fccd22b7c48e2a47bbd72746845e6d8029d58ee92a78d04e3905449`).
    /// Seam: pure freeinfo caption selector.
    #[test]
    fn long_pass_without_skill_rows_keeps_its_extra_date_line() {
        let pass = MyRoomPassInfo {
            word: Some(0x100),
            until: "2027-01-01".to_owned(),
            skills: Vec::new(),
        };
        let captions = myroom_freeinfo_captions(&pass);
        assert_eq!(captions.len(), 2);
        assert_eq!(captions[1].0, MYROOM_FREEINFO_FIRST_CODE + 1);
        assert_eq!(captions[1].1, "2027-01-01 까지");
    }

    #[test]
    fn unstaged_and_unknown_pass_words_leave_the_cells_blank() {
        assert!(myroom_freeinfo_captions(&MyRoomPassInfo::default()).is_empty());
        let unknown = MyRoomPassInfo {
            word: Some(0xFFFF_FFFF),
            ..MyRoomPassInfo::default()
        };
        assert!(myroom_freeinfo_captions(&unknown).is_empty());
    }

    /// Common branch (`word 4`): FREEINFO1 then skill rows starting at
    /// FREEINFO2 (`0x15400042`) overwrite the detail line
    /// (`ev_e69412bf0fccd22b7c48e2a47bbd72746845e6d8029d58ee92a78d04e3905449`).
    /// OPEN DEVIATION: the exe loops over the parsed record vector with
    /// no literal four cap; the four-record limit is our staged-input
    /// bound. Next evidence step: decode the `FUN_00514410` input
    /// format and read the shipped pass record count.
    /// Seam: pure freeinfo caption selector from staged pass state.
    #[test]
    fn skill_rows_never_exceed_the_exe_four_record_loop() {
        let pass = MyRoomPassInfo {
            word: Some(4),
            skills: (1..=8).map(|index| format!("Skill{index}")).collect(),
            ..MyRoomPassInfo::default()
        };
        let captions = myroom_freeinfo_captions(&pass);
        assert_eq!(captions.len(), 5, "headline + four skill rows");
        assert_eq!(captions[1].0, MYROOM_FREEINFO_FIRST_CODE + 1);
        assert_eq!(captions[1].1, "Skill1");
    }
}
