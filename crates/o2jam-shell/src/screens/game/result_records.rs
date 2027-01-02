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

/// One member's inputs to the exe's Result rank pass.
///
/// The exe reads the team byte from the member record at `+0x31`
/// (1-based) and uses byte minus one as the bucket index; the joined
/// room's team is already that zero-based bucket. The bucket total
/// is the record's long-note word plus its score word in 32-bit
/// wrapping arithmetic, and team places compare those total words
/// unsigned (`FUN_004c49a0`, VA `0x4c49a0` / file `0xc49a0`;
/// decompile `ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0`,
/// assembly `ev_d43a9e3e88bec8a554a4de99fab7ef5ffa6a2524311693b9c2cde76554f41293`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultRankSeat {
    /// Member id used by the 4018 row reader (`0..8`).
    pub member_id: u8,
    /// Zero-based team bucket (`record +0x31 - 1`).
    pub team: u8,
    /// Record `+0x2160`, added as a 32-bit wrapping word.
    pub score: u32,
    /// Record `+0x2158`.
    pub long_note_score: i32,
}

/// Battle rooms keep only the top two team places. The exe writes
/// 1 for a first-place bucket, 2 for a second-place bucket and zero
/// for every other bucket (`FUN_004c49a0`, VA `0x4c49a0` / file
/// `0xc49a0`, ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0;
/// assembly `ev_d43a9e3e88bec8a554a4de99fab7ef5ffa6a2524311693b9c2cde76554f41293`).
/// The shell maps a non-top place to `None` (hidden). OPEN: the row
/// painter prints the byte with `%d` at 2+ players and has no zero
/// guard (ev_8ec14800b6f2167f9ff99a25f6e89ebf77f1dbfb21784e85c8a56053ba502710);
/// whether a zero-bearing row is reached depends on the OPEN fill
/// gate/member selection, next step a 3+ team Result capture.
#[must_use]
pub fn result_battle_ranks(ranks: [Option<u8>; 8]) -> [Option<u8>; 8] {
    ranks.map(|rank| match rank {
        Some(1) => Some(1),
        Some(2) => Some(2),
        _ => None,
    })
}

/// One team's rank-pass tally, in the exe's eight 32-byte buckets.
#[derive(Debug, Default, Clone, Copy)]
struct TeamTally {
    /// Wrapping `long_note_score + score` sum.
    total: i32,
}

/// Rank byte per member id as the exe writes them at state
/// `+0x10d2c + member` (`FUN_004c49a0`). `None` means no rank was
/// written for that member. Empty team buckets do not take part in
/// the ordering; tied totals share a rank and the next rank skips.
#[must_use]
pub fn result_member_ranks(seats: &[ResultRankSeat]) -> [Option<u8>; 8] {
    let teams = team_tallies(seats);
    let occupied: Vec<(usize, i32)> = teams
        .iter()
        .enumerate()
        .filter_map(|(team, tally)| tally.map(|tally| (team, tally.total)))
        .collect();
    let ranks_by_team = team_ranks(&occupied);

    let mut ranks = [None; 8];
    for seat in seats {
        let member = usize::from(seat.member_id);
        let rank = ranks_by_team.get(usize::from(seat.team)).copied().flatten();
        if let (Some(rank), Some(slot)) = (rank, ranks.get_mut(member)) {
            *slot = Some(rank);
        }
    }
    ranks
}

/// File one seat into its team bucket. The exe starts every bucket
/// empty, appends the member and adds both record words into the
/// bucket total (`ev_0acf6f92…`).
fn team_tallies(seats: &[ResultRankSeat]) -> [Option<TeamTally>; 8] {
    let mut teams = [None; 8];
    for seat in seats {
        let Some(bucket) = teams.get_mut(usize::from(seat.team)) else {
            continue;
        };
        let tally = bucket.get_or_insert_with(TeamTally::default);
        let score_word = i32::from_le_bytes(seat.score.to_le_bytes());
        tally.total = i32::wrapping_add(tally.total, score_word.wrapping_add(seat.long_note_score));
    }
    teams
}

/// Rank each occupied team against the other occupied teams. Every
/// team starts with the occupied count and loses one place for each
/// other team whose total is not greater than its own; the exe
/// compares the totals as unsigned 32-bit words (`CMP`/`JC` at
/// `0x4c4cb9`/`0x4c4cc0`, ev_d43a9e3e88bec8a554a4de99fab7ef5ffa6a2524311693b9c2cde76554f41293).
fn team_ranks(occupied: &[(usize, i32)]) -> [Option<u8>; 8] {
    let mut ranks = [None; 8];
    for &(team, total) in occupied {
        let total_bits = u32::from_le_bytes(total.to_le_bytes());
        let not_greater = occupied
            .iter()
            .filter(|&&(other, other_total)| {
                other != team && u32::from_le_bytes(other_total.to_le_bytes()) <= total_bits
            })
            .count();
        let rank = occupied.len().saturating_sub(not_greater);
        if let (Some(rank), Some(slot)) = (u8::try_from(rank).ok(), ranks.get_mut(team)) {
            *slot = Some(rank);
        }
    }
    ranks
}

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
    /// Wire result byte — record `+0x2166`, the exe verdict win-flag
    /// (state `+0x21d2`; `FUN_004c3120` maps 1 -> frame 1, 2 -> frame 2,
    /// else -> frame 3; writer `FUN_005411a0` store at `0x54126f`/`0x541279`,
    /// `ev_10a268ee744be856f4b1dc3896dce1de2c6d259ddffc4b7984e6e3fd5bc8f9ce`).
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

    /// One seat for the rank-pass tests. Expected ranks are chosen by
    /// hand from the exe comparison rule, never read from production.
    fn seat(member_id: u8, team: u8, score: u32, long_note_score: i32) -> ResultRankSeat {
        ResultRankSeat {
            member_id,
            team,
            score,
            long_note_score,
        }
    }

    /// Exe team-rank pass (`FUN_004c49a0`, VA `0x4c49a0` / file `0xc49a0`,
    /// ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0;
    /// assembly ev_d43a9e3e88bec8a554a4de99fab7ef5ffa6a2524311693b9c2cde76554f41293).
    /// Live chain: main.rs::run_play -> OnlineSession::paint -> poll_tally ->
    /// apply_score_completed -> ScreenGame::result_rank_rows ->
    /// result_member_ranks. Seam: the seed calls the same production rank
    /// pass the row path calls.
    #[test]
    fn result_member_ranks_put_the_higher_team_first_and_skip_tied_places() {
        // Two top teams tie and both own the first rank; the lower
        // team keeps the third rank, exactly as the exe's start-at-N
        // and decrement-on-not-greater compare produces.
        let ranks =
            result_member_ranks(&[seat(0, 0, 200, 0), seat(1, 1, 300, 0), seat(2, 2, 300, 0)]);

        assert_eq!(ranks[1], Some(1));
        assert_eq!(ranks[2], Some(1));
        assert_eq!(ranks[0], Some(3));
    }

    /// Exe team-rank pass sums record `+0x2160` plus `+0x2158`
    /// (`FUN_004c49a0`, ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0).
    /// Live chain: main.rs::run_play -> OnlineSession::paint -> poll_tally ->
    /// apply_score_completed -> ScreenGame::result_rank_rows ->
    /// result_member_ranks. Seam: same production pass as the row path.
    #[test]
    fn result_member_ranks_add_the_long_note_word_to_the_score() {
        // The lower raw score wins only after the `+0x2158` word is
        // added; dropping that word from the port flips both digits.
        let ranks = result_member_ranks(&[seat(0, 0, 500, 0), seat(1, 1, 450, 100)]);

        assert_eq!(ranks[0], Some(2));
        assert_eq!(ranks[1], Some(1));
    }

    /// OPEN DEVIATION: the exe battle arm writes 1/2 for the top two
    /// buckets and 0 for every other bucket (`FUN_004c49a0`,
    /// ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0); the row
    /// painter prints that byte with `%d` at 2+ players without a zero
    /// guard (ev_8ec14800b6f2167f9ff99a25f6e89ebf77f1dbfb21784e85c8a56053ba502710).
    /// The shell maps below-top places to None (hidden); whether a zero
    /// row is reached depends on the OPEN fill gate/member selection.
    /// Next evidence step: a 3+ team Result capture plus stopped-state
    /// read of fill member ids `+0x4350` and byte `+0x10d2c`.
    /// Live chain: main.rs::run_play -> OnlineSession::paint -> poll_tally ->
    /// apply_score_completed -> ScreenGame::result_rank_rows ->
    /// result_battle_ranks.
    #[test]
    fn battle_result_ranks_keep_only_the_top_two_places() {
        // OPEN: exe writes 0 below second place and the row painter
        // formats it as "0"; this helper hides it as None until the
        // fill row-gate capture settles which rows reach the painter.
        let solo = [Some(1), Some(2), Some(3), Some(4), None, None, None, None];

        assert_eq!(
            result_battle_ranks(solo),
            [Some(1), Some(2), None, None, None, None, None, None]
        );
    }

    /// Exe team-rank pass files every member into a team bucket and
    /// writes the bucket's rank back to each member id (`FUN_004c49a0`,
    /// ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0).
    /// Live chain: main.rs::run_play -> OnlineSession::paint -> poll_tally ->
    /// apply_score_completed -> ScreenGame::result_rank_rows ->
    /// result_member_ranks. Seam: same production pass as the row path.
    #[test]
    fn result_member_ranks_share_one_team_rank_across_its_members() {
        // The exe files every member into a team bucket first and
        // writes the bucket's rank back to each member id, not to the
        // order in which rows happen to be painted.
        let ranks =
            result_member_ranks(&[seat(0, 0, 100, 0), seat(1, 0, 200, 0), seat(2, 1, 250, 0)]);

        assert_eq!(ranks[0], Some(1));
        assert_eq!(ranks[1], Some(1));
        assert_eq!(ranks[2], Some(2));
    }

    /// Exe 4018 head writes `+0x30` on the master's own record and
    /// clears it on every other seat (`FUN_0055fbe0` VA `0x55fbe0` / file
    /// `0x15fbe0`, setter `FUN_005400b0` writes `+0x30`,
    /// ev_c96b45fcac375a8c1b6e44e04163149941a4e06c44d6fe9557416d2ad6472d01,
    /// ev_a687d4d042ebb83a40fb23b1e1fb8f066f35881020b84af130e12b804db77f8f); the
    /// row reader writes the record fields and never `+0x30`
    /// (`FUN_005411a0`, ev_c96b45fcac375a8c1b6e44e04163149941a4e06c44d6fe9557416d2ad6472d01).
    /// Live chain: main.rs::run_play -> OnlineSession::paint -> poll_tally ->
    /// apply_score_completed -> ResultMemberRecord::from_score_entry.
    /// Seam: pure field mapping on admitted rows; the field browser is
    /// pinned by `result_rows_read_the_two_staged_4018_member_records`.
    #[test]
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

    /// Exe team-rank pass compares bucket total words unsigned
    /// (`CMP`/`JC` at `0x4c4cb9`/`0x4c4cc0`, assembly
    /// ev_d43a9e3e88bec8a554a4de99fab7ef5ffa6a2524311693b9c2cde76554f41293;
    /// decompile ev_56852ee4aadf4b3cd50db876ff34835cc457ca29190bd990fa96e7d9c1de6db0):
    /// a total with the high bit set outranks a small positive total.
    /// Live chain: main.rs::run_play -> OnlineSession::paint -> poll_tally ->
    /// apply_score_completed -> ScreenGame::result_rank_rows ->
    /// result_member_ranks. Seam: same production pass as the row path.
    #[test]
    fn result_member_ranks_order_totals_as_unsigned_words() {
        let ranks = result_member_ranks(&[seat(0, 0, 0xFFFF_FFFB, 0), seat(1, 1, 100, 0)]);
        assert_eq!(ranks[0], Some(1));
        assert_eq!(ranks[1], Some(2));
    }
}
