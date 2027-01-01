//! The eleven 4048/4049 rounds after the 4012/4013 confirm (#601).
//!
//! Static source: `docs/latency-rounds-statics.md`. The exe's relay object
//! holds a round index at `+0x101d0`, a wait gate at `+0x103a8`, a last
//! clock at `+0x101d8`, and eleven sample rows at `+0x30 + index*8`.
//! `FUN_00586600` (VA `0x586600`, file `0x186600`) compares the index
//! with `0xa` before advancing, and `FUN_00586590` averages the ten rows
//! from index `1` to `10`.

use o2jam_net::relay::{LatencyAnswer, LatencyProbe};

/// Eleven samples, indices `0..=10`. The compare literal is `0xa` in the
/// exe at VA `0x563f28` (`ev_73887377…4399d`) and `0x586600`
/// (`ev_ba2b7eab…40db`).
const LAST_ROUND: u32 = 10;
/// Ten averaged rows: the loop at VA `0x586590` starts at `1` and stops
/// before `0xb` (`ev_621c071f…19ed6ae`).
const FIRST_AVERAGED_ROUND: usize = 1;
/// Sample width in the exe: an unsigned time difference doubled before
/// it is stored as a 64-bit row (VA `0x5864c0`, `ev_59edcb49…0c3a4ccd5`).
const SAMPLE_FACTOR: u64 = 2;

/// One client-side mirror of the exe's relay timing record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LatencyRounds {
    started: bool,
    round: u32,
    awaiting: bool,
    local_member: u8,
    last_clock: u32,
    samples: [u64; LAST_ROUND as usize + 1],
    average_ms: u32,
}

impl LatencyRounds {
    /// A fresh record: no probe has left the socket yet.
    pub(super) fn new() -> Self {
        Self {
            started: false,
            round: 0,
            awaiting: false,
            local_member: 0,
            last_clock: 0,
            samples: [0; LAST_ROUND as usize + 1],
            average_ms: 0,
        }
    }

    /// Forget a finished handshake so the next Loading confirm can arm
    /// its own round run.
    pub(super) fn reset(&mut self) {
        *self = Self::new();
    }

    /// `true` while a probe is out and its answer is still expected.
    pub(super) fn is_active(&self) -> bool {
        self.awaiting
    }

    /// `true` once this visit has sent its first probe.
    pub(super) fn has_started(&self) -> bool {
        self.started
    }

    /// The averaged latency written to the exe's `+0x101c8` word after
    /// the eleventh answer.
    pub(super) fn average_ms(&self) -> u32 {
        self.average_ms
    }

    /// The current zero-based round index, also the third word of the
    /// probe on the wire.
    pub(super) fn round(&self) -> u32 {
        self.round
    }

    /// Start a run with the first probe. `clock_ms` stands in for the
    /// exe's `timeGetTime` word; its absolute base is runtime state, not
    /// a wire constant.
    pub(super) fn begin(&mut self, member_id: u8, clock_ms: u32) -> LatencyProbe {
        self.started = true;
        self.awaiting = true;
        self.local_member = member_id;
        self.round = 0;
        self.last_clock = clock_ms;
        self.samples = [0; LAST_ROUND as usize + 1];
        self.average_ms = 0;
        self.probe()
    }

    /// Fold one answer into the timing row and return the next probe.
    /// `None` closes the run: either the answer names another member or
    /// the wait gate was not armed, or this was the eleventh answer.
    pub(super) fn on_answer(&mut self, answer: &LatencyAnswer) -> Option<LatencyProbe> {
        if !self.awaiting || answer.words[0] != u32::from(self.local_member) {
            return None;
        }
        let row = usize::try_from(self.round).ok()?;
        let elapsed = answer.words[1].wrapping_sub(self.last_clock);
        self.samples[row] = u64::from(elapsed) * SAMPLE_FACTOR;
        self.last_clock = answer.words[1];
        if self.round == LAST_ROUND {
            self.awaiting = false;
            self.average_ms = self.averaged_latency();
            return None;
        }
        self.round += 1;
        Some(self.probe())
    }

    /// Build the 20-byte probe the exe writes at file `0xde1f7`:
    /// member, zero, clock, round index, completion flag.
    fn probe(&self) -> LatencyProbe {
        LatencyProbe {
            words: [
                u32::from(self.local_member),
                0,
                self.last_clock,
                self.round,
                u32::from(self.round == LAST_ROUND),
            ],
        }
    }

    /// Ten rows, skipping row zero, divided by ten (`0x586590`).
    fn averaged_latency(&self) -> u32 {
        let total = self
            .samples
            .iter()
            .enumerate()
            .filter(|(index, _)| *index >= FIRST_AVERAGED_ROUND)
            .fold(0u64, |sum, (_, sample)| sum.wrapping_add(*sample));
        u32::try_from(total / LAST_ROUND as u64).unwrap_or(u32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Feed one answer per probe and collect the probes the session would
    /// put on the wire. The first clock is the send clock, not a sample.
    fn run_eleven_rounds(rounds: &mut LatencyRounds) -> (Vec<LatencyProbe>, Vec<LatencyAnswer>) {
        let mut probes = vec![rounds.begin(1, 100)];
        let mut answers = Vec::new();
        for index in 0..=LAST_ROUND {
            let answer = LatencyAnswer {
                words: [1, 100 + (index + 1) * 20, 0, index, 0],
            };
            answers.push(answer);
            if let Some(next) = rounds.on_answer(&answer) {
                probes.push(next);
            }
        }
        (probes, answers)
    }

    /// Live chain: OnlineSession::drain_peer_echoes 4013 arm -> LatencyRounds::begin -> 4048; exe 0x563db0/0x586600/0x4eae40 and probe builder 0x4dd460 (ev_0e7c3e206a85ae4e2d17102fa8c887dcf9e563ad1294819627cecc89bd85a881; ev_4cb54862c9832462e3b275c1327b30b82afa4bce762b26565554fa0d3bb5f002).
    #[test]
    fn rounds_after_4013_send_eleven_probes_and_flag_only_the_last_one() {
        // Live chain: main.rs::run_play -> assembled OnlineSession ->
        // drain_peer_echoes -> 4013 arm -> `LatencyRounds::begin` ->
        // 4048 send; each 4049 answer -> `LatencyRounds::on_answer` ->
        // next 4048. Exe: compare `0xa` at VA `0x563f28`
        // (`ev_73887377…4399d`), wire P3 sha256 `574443b9…` has eleven
        // C2S 4048 bodies with indices `0..=10`.
        let mut rounds = LatencyRounds::new();
        let (probes, _) = run_eleven_rounds(&mut rounds);

        assert_eq!(probes.len(), 11);
        let indices: Vec<u32> = probes.iter().map(|probe| probe.words[3]).collect();
        assert_eq!(indices, (0..=10).collect::<Vec<u32>>());
        let flags: Vec<u32> = probes.iter().map(|probe| probe.words[4]).collect();
        assert_eq!(flags, [0; 10].into_iter().chain([1]).collect::<Vec<u32>>());
        assert!(probes
            .iter()
            .all(|probe| probe.words[0] == 1 && probe.words[1] == 0));
        assert!(!rounds.is_active());
    }

    /// Live chain: LatencyRounds::on_answer; exe 0x5864c0 doubles unsigned delta and 0x586590 sums rows 1..10 then divides by 10 (ev_0e7c3e206a85ae4e2d17102fa8c887dcf9e563ad1294819627cecc89bd85a881).
    #[test]
    fn the_eleventh_answer_averages_ten_doubled_differences() {
        // Exe: VA `0x586590` (file `0x186590`) sums rows `1..=10` and
        // divides by ten; `0x5864c0` doubles each unsigned clock delta
        // (`ev_621c071f…19ed6ae`, `ev_59edcb49…0c3a4ccd5`).
        let mut rounds = LatencyRounds::new();
        let (probes, _) = run_eleven_rounds(&mut rounds);

        assert_eq!(probes.len(), 11);
        // Deltas are 20 ms; row 0 (40 doubled) is excluded, rows 1..=10
        // each hold 40, so the average is 40.
        assert_eq!(rounds.average_ms(), 40);
        assert_eq!(rounds.round(), 10);
    }

    /// Live chain: LatencyRounds::on_answer; exe 0x5864c0 advances only when answer member equals local id and gate set (ev_0e7c3e206a85ae4e2d17102fa8c887dcf9e563ad1294819627cecc89bd85a881).
    #[test]
    fn a_foreign_member_answer_does_not_advance_the_round() {
        // Exe: `0x5864c0` gates sample staging on the answer's member
        // word matching the local member (`ev_59edcb49…0c3a4ccd5`).
        let mut rounds = LatencyRounds::new();
        let first = rounds.begin(1, 100);
        assert_eq!(first.words[3], 0);

        let foreign = LatencyAnswer {
            words: [2, 140, 0, 0, 0],
        };
        assert_eq!(rounds.on_answer(&foreign), None);
        assert_eq!(rounds.round(), 0);
        assert!(rounds.is_active());
    }
}
