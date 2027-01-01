//! Live stats bridge: 4015 frames into the peer mirror, 4014 ticks out.
//!
//! The gateway leg (`o2jam-net::play`) carries raw bodies; the mirror
//! (`o2jam-game::PeerBars`) holds per-slot Life/Jam plus ranks. This
//! module is the only place that translates between them, and the only
//! place that builds outgoing ticks from live score state, so the CLI
//! online flow never spreads wire/mirror knowledge.

use o2jam_game::{PeerBars, QueueEvent, RankDelivery};
use o2jam_net::{GameStatsUpdate, UpdateGameStats};

/// One applied 4015 echo: the stats-queue forward plus rank deliveries.
#[derive(Debug)]
pub struct AppliedPeerUpdate {
    /// `(0x12, type, slot, 0)` forward; `None` on unknown channel/slot.
    pub queue: Option<QueueEvent>,
    /// Per-position deliveries under the rank-remap rule.
    pub ranks: Vec<RankDelivery>,
}

/// Apply one decoded 4015 frame to the mirror: the stats write first,
/// then the 8-byte rank broadcast (which applies even when the channel
/// word is unknown).
pub fn apply_peer_update(peers: &mut PeerBars, update: GameStatsUpdate) -> AppliedPeerUpdate {
    // Exe FUN_0055fa20 (VA 0x55fa46) jumps to epilogue when member >= 8.
    if update.member_id >= 8 {
        return AppliedPeerUpdate {
            queue: None,
            ranks: Vec::new(),
        };
    }
    let queue = peers.apply_stats_update(update.member_id, update.kind_code, update.value);
    let ranks = peers.apply_rank_broadcast(update.rank_packet());
    AppliedPeerUpdate { queue, ranks }
}

/// Saturate a running total onto the wire (PERF-07: `TryFrom`, no `as`).
fn saturate_score(points: u64) -> u32 {
    u32::try_from(points).unwrap_or(u32::MAX)
}

/// Saturate a jam level onto its channel word (PERF-07: no `as`).
fn saturate_jam(jam_level: u32) -> u16 {
    u16::try_from(jam_level).unwrap_or(u16::MAX)
}

/// Jam tick from score state: channel value is the jam level.
#[must_use]
pub fn jam_tick_for_score(
    points: u64,
    jam_level: u32,
    sequence: i32,
    long_note_score: i32,
) -> UpdateGameStats {
    UpdateGameStats::jam_tick(
        saturate_jam(jam_level),
        sequence,
        saturate_score(points),
        long_note_score,
    )
}

/// Life tick from score state: life rides alongside the running total.
#[must_use]
pub fn life_tick_for_score(
    life: u16,
    points: u64,
    sequence: i32,
    long_note_score: i32,
) -> UpdateGameStats {
    UpdateGameStats::life_tick(life, sequence, saturate_score(points), long_note_score)
}

/// Jam tick from a live play session's score state.
///
/// Hold bonus stays zero: `LivePlay` tracks no long-note accumulator,
/// so there is nothing honest to report yet.
#[allow(
    dead_code,
    reason = "bridge API for the windowed live path; tested below"
)]
#[must_use]
pub fn jam_tick_for_live_play(play: &o2jam_shell::LivePlay, sequence: i32) -> UpdateGameStats {
    jam_tick_for_score(play.score().points, play.score().jam.level(), sequence, 0)
}

/// Life tick from a live play session's score state.
///
/// Hold bonus stays zero, as in [`jam_tick_for_live_play`].
#[allow(
    dead_code,
    reason = "bridge API for the windowed live path; tested below"
)]
#[must_use]
pub fn life_tick_for_live_play(
    play: &o2jam_shell::LivePlay,
    life: u16,
    sequence: i32,
) -> UpdateGameStats {
    life_tick_for_score(life, play.score().points, sequence, 0)
}

#[cfg(test)]
mod live_stats_tests {
    use o2jam_game::PEER_SLOT_COUNT;
    use o2jam_net::{StatKind, WireMessage};

    use super::*;

    fn life_echo() -> GameStatsUpdate {
        GameStatsUpdate {
            member_id: 2,
            kind_code: StatKind::Life.as_u16(),
            value: 1000,
            ranks: [10, 11, 12, 13, 14, 15, 16, 17],
        }
    }

    /// OPEN DEVIATION: the Life word write and queue forward match
    /// `FUN_0055fa20` (`0x55fa20`, file `0x15fa20`, 4015): selector 0
    /// calls `FUN_005410e0` (`0x5410e0`) writing u16 into member
    /// `+0x2150` and posts `(0x12, 0, member, 0)`. But the rank part
    /// asserted here is `PeerBars`'s model snapshot (`stored_rank`
    /// holder lookup and `rank_rows[position]` = packet byte), whereas
    /// in `FUN_0055fa20` the eight trailing bytes are MEMBER IDs matched
    /// against local slot byte `DAT_0077cd04` (when `0x77cd05 != 0`) and
    /// peer slot byte `0x77ee94 + slot*0x2190`, and each match writes the
    /// OUTER position `0..7` through `FUN_005414a0` into that member's
    /// `+0x217d`. Packet bytes 10..17 match no member id 0..7.
    /// Evidence `ev_6051516d35e47137d8444f0093e4e250379b95409061fd102ab73610aeefb08a`
    /// (handler + `0x5410e0`/`0x5414a0` setters) and handler assembly
    /// `ev_de33012dddaeacbdb445880fd2e79e0744b839a26e5d88e4486faecf9b8ec599`.
    /// next evidence step: trace the paint consumer of member `+0x217d`
    /// and reconcile `PeerBars` (`connect::mirror_peer_bar` / shots use
    /// `apply_peer_update`) with member-id lookup and `+0x217d` place
    /// storage (note `ScreenGame::seat_ranked_members` already maps
    /// place bytes to member ids, but also dedups repeated ids whereas
    /// the exe lets a later duplicate overwrite `+0x217d`) (#916).
    /// seam: `apply_peer_update` unit seam over `PeerBars` (`connect::mirror_peer_bar` bridge).
    #[test]
    fn applies_life_echo_to_mirror_bars_and_ranks() {
        let mut peers = PeerBars::new();
        peers.set_global_rank(0xFF);
        for slot in 0..PEER_SLOT_COUNT {
            let rank = u8::try_from(slot).unwrap_or(u8::MAX).saturating_add(10);
            peers.set_stored_rank(slot, rank);
        }
        let applied = apply_peer_update(&mut peers, life_echo());
        let queue = applied.queue.expect("life echo forwards a queue event");
        assert_eq!(queue.slot, 2);
        assert_eq!(queue.stat_kind, StatKind::Life.as_u16());
        assert_eq!(peers.life(2), Some(1000));
        assert_eq!(peers.jam(2), Some(0));
        assert_eq!(applied.ranks.len(), PEER_SLOT_COUNT);
        assert_eq!(peers.rank_row(0), Some(10));
        assert_eq!(peers.rank_row(7), Some(17));
    }

    /// CONFIRMED: `FUN_0055fa20` selector 1 (Jam) calls `FUN_005410c0`
    /// (`0x5410c0`) streaming the u16 value into member word `+0x214e`
    /// and posts `(0x12, 1, member, 0)` via `FUN_00478d50`, leaving Life
    /// word `+0x2150` (`0x5410e0` target) untouched at 0; the outer loop
    /// then runs its 8 iterations. Evidence
    /// `ev_6051516d35e47137d8444f0093e4e250379b95409061fd102ab73610aeefb08a`
    /// and assembly
    /// `ev_de33012dddaeacbdb445880fd2e79e0744b839a26e5d88e4486faecf9b8ec599`.
    /// Live chain for the 4015 drain: `main.rs::run_play` ->
    /// `OnlineSession::paint` -> `poll_wire_at` -> `poll_stats` ->
    /// `drain_peer_echoes` -> `apply_4015_frame` (main session maps these
    /// via `ScreenGame::apply_stats_exchange`; unit seam here tests
    /// `apply_peer_update` for the `connect::mirror_peer_bar` bridge).
    #[test]
    fn applies_jam_echo_to_mirror_jam_word() {
        let mut peers = PeerBars::new();
        let update = GameStatsUpdate {
            member_id: 1,
            kind_code: StatKind::Jam.as_u16(),
            value: 42,
            ranks: [0; 8],
        };
        let applied = apply_peer_update(&mut peers, update);
        assert_eq!(peers.jam(1), Some(42));
        assert_eq!(peers.life(1), Some(0));
        assert!(applied.queue.is_some());
        assert_eq!(applied.ranks.len(), PEER_SLOT_COUNT);
    }

    /// OPEN DEVIATION: the selector-mismatch behavior itself matches
    /// `FUN_0055fa20`: for `member < 8` and unknown kind word `9` (not
    /// 0 or 1), the branch at `0x55fa63` jumps straight to `0x55facb`, so no
    /// bar setter runs (`life`/`jam` stay 0), no `(0x12, ...)` queue event
    /// is posted (`applied.queue` is `None`), and the 8-byte outer loop
    /// still executes (8 positions). Only `rank_row(0)`'s outer-position
    /// value indexing is `PeerBars` model convention: in the exe eight
    /// `0` bytes repeatedly match member id `0` (no dedup check in the
    /// assembly) and the last outer position `7` overwrites that
    /// member's `+0x217d`. Evidence
    /// `ev_6051516d35e47137d8444f0093e4e250379b95409061fd102ab73610aeefb08a`
    /// and assembly
    /// `ev_de33012dddaeacbdb445880fd2e79e0744b839a26e5d88e4486faecf9b8ec599`.
    /// next evidence step: trace member `+0x217d` paint consumers and
    /// reconcile `PeerBars::rank_rows` with per-member `+0x217d` places
    /// (including last-duplicate-wins) (#916).
    /// seam: `apply_peer_update` unit seam over `PeerBars`.
    #[test]
    fn unknown_channel_stores_nothing_but_still_broadcasts_ranks() {
        let mut peers = PeerBars::new();
        let update = GameStatsUpdate {
            member_id: 1,
            kind_code: 9,
            value: 7,
            ranks: [0; 8],
        };
        let applied = apply_peer_update(&mut peers, update);
        assert_eq!(applied.queue, None);
        assert_eq!(peers.life(1), Some(0));
        assert_eq!(peers.jam(1), Some(0));
        assert_eq!(applied.ranks.len(), PEER_SLOT_COUNT);
        assert_eq!(peers.rank_row(0), Some(0));
    }

    /// WRONG CODE: `FUN_0055fa20` guards `member_id < 8` before EVERYTHING
    /// after the u16 kind read: `CMP EDX, 0x8` at VA `0x55fa46`, `JL
    /// 0x55fa50` at `0x55fa49`, and `JMP 0x55fb8f` (function epilogue) at
    /// `0x55fa4b`. A member byte `>= 8` returns without reading the
    /// trailing 8 bytes and without any `+0x217d` write. Production
    /// `apply_peer_update` calls `peers.apply_rank_broadcast` even for
    /// `member_id = 8`, producing 8 deliveries from `ranks: [0; 8]`.
    /// Evidence
    /// `ev_de33012dddaeacbdb445880fd2e79e0744b839a26e5d88e4486faecf9b8ec599`
    /// (assembly) and `ev_6051516d35e47137d8444f0093e4e250379b95409061fd102ab73610aeefb08a`
    /// (`FUN_0055fa20`). Patch adds an early `member_id >= 8` return in
    /// `live_stats.rs::apply_peer_update`.
    /// seam: `apply_peer_update` unit seam over `PeerBars` (`connect::mirror_peer_bar` bridge).
    #[test]
    fn out_of_range_slot_forwards_nothing_but_keeps_ranks() {
        let mut peers = PeerBars::new();
        let update = GameStatsUpdate {
            member_id: 8,
            kind_code: StatKind::Life.as_u16(),
            value: 500,
            ranks: [0; 8],
        };
        let applied = apply_peer_update(&mut peers, update);
        assert_eq!(applied.queue, None);
        assert_eq!(peers.life_levels(), [0; PEER_SLOT_COUNT]);
        assert!(
            applied.ranks.is_empty(),
            "member >= 8 exits 4015 before any rank broadcast write"
        );
    }

    /// CONFIRMED: 4014 builder case `0xfae` (`FUN_004dd460`, VA
    /// `0x4dd460`, file `0xdd460`) for kind 1 writes `u16` jam counter at
    /// `DAT_0077ee4e` (= local object `0x77cd00 + 0x214e`, jam level `X`,
    /// NOT progress `+0x214c`), then increments sequence word `+0x2180`
    /// via `FUN_00540bb0` and writes `u32` at `0x77ee80`, writes `u32`
    /// score at `0x77ee60` (`+0x2160`) and `u32` at `0x77ee58` (`+0x2158`
    /// hold accumulator). Cool arm in `FUN_0056e170` (`0x56e495`) calls
    /// scorer `FUN_00570510` and reaches `(0xfae, 1)` at VA `0x56e660`
    /// when the scorer returns level-up nonzero and `0x778a50 != 1`.
    /// One Cool strike adds 2 jam progress against threshold 50, so
    /// `jam.level()` is 0 (`value` = 0) and score is `200 + X*10 = 200`.
    /// `sequence` is the seam's explicit stand-in for the auto-incremented
    /// `+0x2180` counter; on this tap strike hold bonus is 0. Evidence
    /// `ev_56688547afa578d8e67868069d0d3e566396c5ae4e58198a58e706d6a53e5c9c`
    /// (4014 builder assembly), `ev_15c9f1303afdcfae615cb2c504099b9b61cade9925914e65b8d34feeb5389f75`
    /// (`0x4dd460` and `0x4eaec0`), and `0x56e170` assembly
    /// `ev_25a7614d0dbde4b497c4c0427e09298be854a4fe2ecb9c168ad89d484ed02195`.
    /// Live chain: `main.rs::run_play` -> `OnlineSession::paint` ->
    /// `poll_wire_at` -> `poll_stats` -> `maybe_send_tick` ->
    /// `jam_tick_for_score` -> `UpdateGameStats::encode` -> 4014.
    #[test]
    fn jam_tick_for_live_play_uses_score_and_jam_level() {
        let mut play = o2jam_shell::LivePlay::new(&[(0, 1000, 7)]);
        play.strike_lane(0, 1000);
        let tick = jam_tick_for_live_play(&play, 1);
        assert_eq!(tick.kind, StatKind::Jam);
        assert_eq!(tick.value, 0);
        assert_eq!(tick.score, 200);
        assert_eq!(tick.sequence, 1);
        let frame = o2jam_net::frame::decode_frame(&tick.encode()).unwrap();
        assert_eq!(frame.id, 4014);
    }

    /// CONFIRMED: 4014 builder case `0xfae` kind 0 (`FUN_004dd460`, VA
    /// `0x4dd460`) writes `u16` life word from `DAT_0077ee50` (`+0x2150`)
    /// at VA `0x4dd98a`, `u32` sequence at `0x77ee80`, `u32` score at
    /// `DAT_0077ee60` (`+0x2160`) and `u32` at `0x77ee58`. Life send site
    /// `FUN_004eaec0` invokes vtable `+0x84` with `(0xfae, 0)` on its
    /// 1000 ms timer when `DAT_0077ee50 != 0` and member count
    /// `DAT_00778a50 > 1`. Life value is supplied by the caller seam
    /// (here 1000) and running score after one Cool strike is 200.
    /// Evidence `ev_56688547afa578d8e67868069d0d3e566396c5ae4e58198a58e706d6a53e5c9c`
    /// (builder assembly) and `ev_15c9f1303afdcfae615cb2c504099b9b61cade9925914e65b8d34feeb5389f75`
    /// (`FUN_004dd460` and life tick site `FUN_004eaec0`).
    /// Live chain: `main.rs::run_play` -> `OnlineSession::paint` ->
    /// `poll_wire_at` -> `poll_stats` -> `maybe_send_tick` ->
    /// `life_tick_for_live_play` -> `life_tick_for_score` -> 4014.
    #[test]
    fn life_tick_for_live_play_carries_life_and_score() {
        let mut play = o2jam_shell::LivePlay::new(&[(0, 1000, 7)]);
        play.strike_lane(0, 1000);
        let tick = life_tick_for_live_play(&play, 1000, 2);
        assert_eq!(tick.kind, StatKind::Life);
        assert_eq!(tick.value, 1000);
        assert_eq!(tick.score, 200);
    }

    /// CONFIRMED seam: the 4014 builder writes its channel value as 2
    /// bytes (`PUSH 0x2` before `FUN_00555d70` for `DAT_0077ee50`/`0x77ee4e`)
    /// and its score word as 4 bytes (`PUSH 0x4` for `DAT_0077ee60`),
    /// matching `UpdateGameStats`'s `u16 value` and `u32 score` wire
    /// fields. `saturate_score`/`saturate_jam` narrow the shell's wider
    /// `u64`/`u32` counters without wrap. Evidence (field widths in
    /// builder assembly) `ev_56688547afa578d8e67868069d0d3e566396c5ae4e58198a58e706d6a53e5c9c`.
    /// seam: pure saturating integer narrowing onto pinned 4014 u16/u32 wire fields.
    #[test]
    fn score_ticks_saturate_instead_of_wrapping() {
        let tick = jam_tick_for_score(u64::from(u32::MAX) + 1, u32::from(u16::MAX) + 1, 0, 0);
        assert_eq!(tick.score, u32::MAX);
        assert_eq!(tick.value, u16::MAX);
    }
}
