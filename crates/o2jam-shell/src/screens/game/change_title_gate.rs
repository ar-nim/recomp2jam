//! The two seven-key pre-gates the change-title sheet's CREATE arm runs
//! before it builds its 3000 body.
//!
//! Oracle: OTwo.exe 7.55, sha256
//! `83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b`,
//! Ghidra 12.2 via REA. The arm is the sheet-word `8` branch of
//! `FUN_00436360` (VA `0x436360`, file `0x36360`; decompile
//! `ev_e52574bca731029acce16171918d213f2f7da3b0a278f6cdbb34ebcf5572a78a`);
//! the scan is `FUN_00437460` (VA `0x437460`, file `0x37460`; assembly
//! `ev_d1bf6f692925911354d7b5fe329e52d4a2afcb78be621271ddaea360319dee60`).
//! The prose spec is `docs/parity/room-live-input-statics.md` §
//! Create-room dialog. Fresh audit reads: `FUN_00436360` batch
//! `ev_e67a3939bb66db220975bcbea81c0d1422f2cae7d2c3cdb4ed1b44e42eefe3fa`
//! and assembly `ev_d5398e3fbed1e70c3544ce05f354f190f4da4e1abda4fde035ac71c41d51b6ee`;
//! `FUN_00437460` batch `ev_3f99aeb28630f3244f8a4c34a11e845e19c4137406222272f3f37e08c2671ade`
//! and assembly `ev_0c85915490f9c4467b22b1495aac5afe5b9afcc4fd690e303d364e619c05ced9`.

use super::super::side::MyRoomNotice;

/// Seats the member scan walks: the loop bound is the literal `8` at file
/// `0x37482`, so slots `0..=7`.
pub const ROOM_SEATS: usize = 8;

/// Key byte `+0x20d` that selects seven keys, and the only byte the two
/// gates look at (`cmp byte ptr [self + 0x20d], 2`, in the `8` arm).
pub const SEVEN_KEY_BYTE: u8 = 2;

/// Level the local player must have reached. The arm loads the global
/// word `0x77cd20` (file `0x36629`) and compares it against the literal
/// `4`.
pub const SEVEN_KEY_MIN_LEVEL: i32 = 4;

/// Level every other seated member must have reached. The scan reads the
/// member's level dword at member-table offset `+0x20` (file `0x374b1`,
/// stride `0x2190` at file `0x374ab`) and compares it against the
/// literal `4` (file `0x374ba`).
pub const ROOM_MEMBER_MIN_LEVEL: i32 = 4;

/// Which of the two gates refuses one seven-key change-title commit, in
/// the order the arm runs them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SevenKeyRefusal {
    /// The local player's level word is below [`SEVEN_KEY_MIN_LEVEL`];
    /// the arm posts the caption at file `0x244cc0`.
    PlayerLevel,
    /// Another seated member's level is below [`ROOM_MEMBER_MIN_LEVEL`];
    /// the arm posts the caption at file `0x244e28`.
    RoomMemberLevel,
}

impl SevenKeyRefusal {
    /// The one-OK information sheet this refusal posts, after the sheet's
    /// close event (`(100, 0, 0, 0)` then `(1, 0, caption, 0)`, files
    /// `0x3665b` and `0x366c1`).
    #[must_use]
    pub const fn notice(self) -> MyRoomNotice {
        match self {
            Self::PlayerLevel => MyRoomNotice::SevenKeyNeedsLevelFour,
            Self::RoomMemberLevel => MyRoomNotice::SevenKeyRoomMemberTooLow,
        }
    }
}

/// Whether the two gates apply to one sheet key byte. The arm tests the
/// byte against `2` and nothing else, so a three-key (`0`), five-key
/// (`1`) or untouched (`3`) sheet takes neither gate, and neither does
/// the fresh create sheet in sheet mode `7` (that arm has no gate at
/// all).
#[must_use]
pub const fn seven_key_gate_applies(key_byte: u8) -> bool {
    key_byte == SEVEN_KEY_BYTE
}

/// The arm's refusal for one seven-key commit, or `None` when both gates
/// pass. `player_level` is the shell's stand-in for the global word
/// `0x77cd20`: an unstaged identity leaves the exe's word at zero, which
/// is below the floor, so `None` refuses. `seat_levels` is the member
/// table by seat index — `None` is a vacant seat, whose occupancy byte
/// `0x778a16[seat]` reads zero and which the scan skips — and
/// `local_seat` is the local member byte `0x77cd04`, which the scan
/// skips because it compares that byte at file `0x374a3`.
#[must_use]
pub fn seven_key_refusal(
    player_level: Option<i32>,
    seat_levels: &[Option<i32>],
    local_seat: u8,
) -> Option<SevenKeyRefusal> {
    if player_level.is_none_or(|level| level < SEVEN_KEY_MIN_LEVEL) {
        return Some(SevenKeyRefusal::PlayerLevel);
    }
    if seat_levels
        .iter()
        .enumerate()
        .any(|(seat, level)| seat_is_below_floor(seat, *level, local_seat))
    {
        return Some(SevenKeyRefusal::RoomMemberLevel);
    }
    None
}

/// One seat's test from the scan: a vacant seat is skipped, the local
/// seat is skipped, and an occupied seat whose level is below the floor
/// refuses.
fn seat_is_below_floor(seat: usize, level: Option<i32>, local_seat: u8) -> bool {
    if seat == usize::from(local_seat) {
        return false;
    }
    level.is_some_and(|level| level < ROOM_MEMBER_MIN_LEVEL)
}

#[cfg(test)]
mod gate_tests {
    use super::*;

    /// The numbers the arm and the scan compare against, site by site. A
    /// port that widens either floor, walks a different seat count or
    /// gates another key byte fails here. Sites: the arm's level read at
    /// file `0x36629` (`ev_01bbdb44aadae19d7ecebd7827496e931a48009f31ce8c893ebbf431cbf76b50`),
    /// the scan's loop bound and compares at files `0x37482`-`0x374ba`
    /// (`ev_d1bf6f692925911354d7b5fe329e52d4a2afcb78be621271ddaea360319dee60`).
    #[test]
    fn the_gate_constants_match_the_exe_compares() {
        assert_eq!(SEVEN_KEY_BYTE, 2, "cmp [self+0x20d], 2 in the 8 arm");
        assert_eq!(
            SEVEN_KEY_MIN_LEVEL, 4,
            "the word 0x77cd20 read at file 0x36629"
        );
        assert_eq!(ROOM_MEMBER_MIN_LEVEL, 4, "the compare at file 0x374ba");
        assert_eq!(ROOM_SEATS, 8, "the loop bound at file 0x37482");
    }

    /// Only the seven-key byte is gated: three keys, five keys and the
    /// untouched sentinel take neither gate. The arm's branch is
    /// `cmp byte ptr [self + 0x20d], 2` inside `sheet word == 8`
    /// (`ev_e52574bca731029acce16171918d213f2f7da3b0a278f6cdbb34ebcf5572a78a`).
    #[test]
    fn only_the_seven_key_byte_is_gated() {
        assert!(seven_key_gate_applies(2), "the seven-key byte is gated");
        assert!(!seven_key_gate_applies(0), "three keys take neither gate");
        assert!(!seven_key_gate_applies(1), "five keys take neither gate");
        assert!(
            !seven_key_gate_applies(3),
            "the sentinel takes neither gate"
        );
    }

    /// The two gates in the arm's order: the level word first, the
    /// member scan only when it passes
    /// (`ev_e52574bca731029acce16171918d213f2f7da3b0a278f6cdbb34ebcf5572a78a`).
    #[test]
    fn the_level_word_is_refused_before_the_member_scan() {
        let low_member = [Some(10), Some(1), None, None, None, None, None, None];
        assert_eq!(
            seven_key_refusal(Some(3), &low_member, 0),
            Some(SevenKeyRefusal::PlayerLevel),
            "a low player level is the first refusal even when the scan also refuses"
        );
        assert_eq!(
            seven_key_refusal(Some(4), &low_member, 0),
            Some(SevenKeyRefusal::RoomMemberLevel),
            "level 4 passes, so the scan is reached"
        );
        assert_eq!(
            seven_key_refusal(Some(4), &[Some(4), Some(4)], 0),
            None,
            "both gates pass"
        );
    }

    /// The floor is inclusive: level 4 passes, level 3 refuses, and a
    /// negative level refuses too, because the arm compares the loaded
    /// word with a signed branch (`ev_01bbdb44aadae19d7ecebd7827496e931a48009f31ce8c893ebbf431cbf76b50`).
    #[test]
    fn the_level_floor_is_four_and_inclusive() {
        assert_eq!(
            seven_key_refusal(Some(4), &[], 0),
            None,
            "4 reaches the floor"
        );
        assert_eq!(
            seven_key_refusal(Some(3), &[], 0),
            Some(SevenKeyRefusal::PlayerLevel)
        );
        assert_eq!(
            seven_key_refusal(Some(-1), &[], 0),
            Some(SevenKeyRefusal::PlayerLevel),
            "the compare is signed (JGE), so a negative word refuses"
        );
        assert_eq!(
            seven_key_refusal(None, &[], 0),
            Some(SevenKeyRefusal::PlayerLevel),
            "an unstaged level word reads zero, which is below the floor"
        );
    }

    /// The scan skips the local seat and every vacant seat, and refuses
    /// as soon as one other occupied seat is under the floor (skips at
    /// files `0x37492`/`0x374a3`, `ev_d1bf6f692925911354d7b5fe329e52d4a2afcb78be621271ddaea360319dee60`).
    #[test]
    fn the_member_scan_skips_the_local_seat_and_vacant_seats() {
        assert_eq!(
            seven_key_refusal(Some(9), &[Some(1), Some(9), Some(9)], 0),
            None,
            "the local seat's own level is never scanned"
        );
        assert_eq!(
            seven_key_refusal(Some(9), &[Some(9), None, Some(3)], 1),
            Some(SevenKeyRefusal::RoomMemberLevel),
            "a vacant seat is skipped, the occupied one refuses"
        );
        assert_eq!(
            seven_key_refusal(Some(9), &[Some(9), Some(4)], 0),
            None,
            "level 4 passes the scan"
        );
        assert_eq!(
            seven_key_refusal(Some(9), &[Some(9), Some(3)], 0),
            Some(SevenKeyRefusal::RoomMemberLevel)
        );
        assert_eq!(
            seven_key_refusal(Some(9), &[Some(9), Some(0)], 0),
            Some(SevenKeyRefusal::RoomMemberLevel),
            "an occupied seat whose level word was never staged reads zero"
        );
    }
}
