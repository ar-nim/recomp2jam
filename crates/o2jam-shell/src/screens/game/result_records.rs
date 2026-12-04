//! Result member records staged from the 4018 ScoreCompleted table.
//!
//! The 7.55 result row painter reads fixed words from one
//! `0x2190`-byte member record per seat (`docs/cresult-anchors.md`,
//! `FUN_004c3b40` at file `0xc3b40`). `docs/net-protocol.md` §4c pins
//! the write side: the 4018 row reader (VA `0x5411a0`, file
//! `0x1411a0`) stores the wire fields into those same offsets, and
//! the 4018 head (VA `0x55fbe0`, file `0x15fbe0`) writes the
//! room-master marker. The record lives here, beside its row painter,
//! so both sides name one layout instead of duplicating exe offsets.
//! Evidence IDs: `ev_476a9085…`, `ev_e5954df4…`, `ev_cbd5ca48…`,
//! `ev_6902875a…`, `ev_5308dcbd…`, `ev_d19ae823…`. Version pin: 7.55,
//! 5,029,888 B, sha256 `83a04541…72c823b`.

use o2jam_net::play::{MatchResult, ScoreEntry};

/// One seat's result record words, named after their exe offsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultMemberRecord {
    /// COOL count — record `+0x2142`.
    pub cool: u16,
    /// GOOD count — record `+0x2144`.
    pub good: u16,
    /// BAD count — record `+0x2146`.
    pub bad: u16,
    /// MISS count — record `+0x2148`.
    pub miss: u16,
    /// Max combo — record `+0x215c`.
    pub max_combo: u16,
    /// Jam combo — record `+0x214c`.
    pub jam_combo: u16,
    /// Long-note word — record `+0x2158` (wire `u32`, decoded `i32`).
    pub long_note_score: i32,
    /// Score — record `+0x2160`.
    pub score: u32,
    /// Reward — record `+0x2164`.
    pub reward: u16,
    /// Draw/win/lose byte — record `+0x2166`.
    pub result: MatchResult,
    /// Scroll speed — record `+0x2168`.
    pub speed: u8,
    /// Level — record `+0x20`.
    pub level: i32,
    /// Experience — record `+0x24`.
    pub experience: i32,
    /// Gem — record `+0x2c`.
    pub gem: i32,
    /// Cash point — record `+0x2128`.
    pub cash_point: i32,
    /// Room-master flag — record `+0x30` (head writer, not the row reader).
    pub room_master: bool,
}

impl ResultMemberRecord {
    /// Stage one admitted 4018 row into the exe-pinned words.
    ///
    /// Wire order and destinations come from the row reader (VA
    /// `0x5411a0`, file `0x1411a0`); `room_master` comes from the head's
    /// `+0x30` writer (files `0x15fc66`/`0x15fcc8`/`0x15fd11`). No field
    /// is inferred from a name or borrowed from a neighbouring record.
    #[must_use]
    pub fn from_score_entry(entry: &ScoreEntry, room_master: u8) -> Self {
        Self {
            cool: entry.cool,
            good: entry.good,
            bad: entry.bad,
            miss: entry.miss,
            max_combo: entry.max_combo,
            jam_combo: entry.jam,
            long_note_score: entry.long_note_score,
            score: entry.score,
            reward: entry.reward,
            result: entry.result,
            speed: entry.speed,
            level: entry.level,
            experience: entry.experience,
            gem: entry.gem,
            cash_point: entry.cash_point,
            room_master: entry.member_id == room_master,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // The 4018 head writes `+0x30` on the master's own record and
    // clears it on every other seat (`FUN_0055fbe0`, file `0x15fbe0`,
    // calls at `0x15fc66`/`0x15fcc8`/`0x15fd11`; ev_4024211d…).
    // The row reader never writes that word (`FUN_005411a0`).
    // Live chain: main.rs::run_play -> OnlineSession::paint ->
    // poll_tally -> apply_score_completed ->
    // ResultMemberRecord::from_score_entry. Seam suffices for the
    // role split: it is a pure field comparison on admitted rows,
    // and the browser of the mapped fields is pinned by
    // `result_rows_read_the_two_staged_4018_member_records`.
    fn both_result_rows_use_the_pinned_4018_fields() {
        let peer = ScoreEntry {
            member_id: 1,
            active: true,
            cool: 11,
            good: 22,
            bad: 33,
            miss: 44,
            max_combo: 55,
            jam: 66,
            score: 777,
            reward: 88,
            level: 3,
            experience: 2000,
            result: MatchResult::Win,
            gem: 11_000,
            cash_point: 125,
            speed: 2,
            long_note_score: 60,
        };
        let master = ScoreEntry {
            member_id: 0,
            score: 200,
            ..peer
        };

        let master_view = ResultMemberRecord::from_score_entry(&master, 0);
        let peer_view = ResultMemberRecord::from_score_entry(&peer, 0);
        assert!(master_view.room_master);
        assert!(!peer_view.room_master);
        assert_eq!(master_view.cool, 11);
        assert_eq!(master_view.score, 200);
        assert_eq!(peer_view.score, 777);

        // The same two rows under a promoted peer: the marker follows
        // the head byte, never the row's position in the table.
        let master_view = ResultMemberRecord::from_score_entry(&master, 1);
        let peer_view = ResultMemberRecord::from_score_entry(&peer, 1);
        assert!(!master_view.room_master);
        assert!(peer_view.room_master);
    }
}
