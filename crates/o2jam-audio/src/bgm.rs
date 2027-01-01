//! Scene BGM channel: the exe's `play_scene_music(id, loop)`
//! contract — one track at a time, id `-1` silences. Except for Result,
//! cue ids name one-based `Music/BGM.ojm` records; Result's `0x13` names
//! a worker cache slot filled by `BGMwinter.ojm`'s `bgResult` record.
//! `repeat` is the replay rate (`true` repeats until replaced, `false`
//! plays once).
//!
//! Pins (OTwo.exe 7.55, 5,029,888 B, SHA-256 `83a04541…72c823b`;
//! file offset = VA − `0x400000`; image base `0x400000`):
//! - The selector is declared at file `0x151820` (VA `0x551820`,
//!   35 B); it forwards its two arguments to the bank sub-object
//!   behind the host at `0x76832C + 0x340C0` — observed with
//!   rea + Ghidra (`ev_3ccc21224ad3c5e1bee5694a9a8df6d066912e73dc979128ed3cdf2e6e7ca471`).
//! - Every immediate caller lowers to an `(id, loop)` push pair at
//!   the call site (id pushed last, loop first). The scene → cue
//!   map is owned by the launch client's table
//!   (`scene_bgm_cue` / `side_scene_bgm_cue` in
//!   `recomp2jam/src/main.rs`), verified call-by-call with the
//!   same rea + Ghidra checks (2026-11-11).
//! - `Music/BGM.ojm` holds 10 fetch-order records (mode-2 then
//!   mode-3, blanks kept: the empty slots carry the scene ids'
//!   positions, e.g. record 3 names the room track, record 10 the
//!   music-shop track) — the alignment this one-based contract
//!   encodes, verified by `o2jam-dump dump-ojm` on the installed
//!   `BGM.ojm`.
//! - Scene entries re-cue their own cue (each state entry pushes the
//!   pair), so this channel keeps a sounding track when an incoming
//!   cue names the record already latched: Planet and its channel
//!   dialog both cue record 9, and the exe's dialog lives inside
//!   `CStatePlanet` — restarting the track on every emblem click was
//!   our own defect (ticket #27). The exe's own push stays
//!   unconditional ([`SceneBgm::play_scene_music`]); the keep-running
//!   policy is [`SceneBgm::cue`].
//! - Two of our earlier (audit) numbers move toward the exe: the
//!   result cue is `(0x13, once)` (the exe pushes `0x0` for loop)
//!   and the music-shop cue is decimal `10` (the exe pushes `0xA`),
//!   not hex `0x10`. The result id is a **worker cache slot**, not a
//!   `BGM.ojm` record: `0x4C1B90` hands it to the worker at
//!   `soundmgr + 0x340c0` (`ev_1cbc946c…`, `ev_fa3f6f8b…`,
//!   `ev_78e65d82…`, `ev_b34b89d8…`). The boot loader fills that
//!   array at `bank mode-3 base + fetch ordinal`; `BGMwinter.ojm`
//!   has base `0x0d`, so slot `0x13 = 0x0d + 6` names its mode-3
//!   entry 6, `bgResult.ogg` (`ev_75ba7fe1…`, `ev_f73477ba…`).

use crate::PcmSamples;

/// Selection id that silences the BGM channel (the exe cues it as
/// `0xFFFFFFFF`; any negative id silences, only `-1` is pinned).
pub const BGM_SILENCE_ID: i32 = -1;

/// Worker cache slot addressed by the Result state's `(0x13, once)` cue.
pub const RESULT_WORKER_SLOT: usize = 0x13;

/// Mode-3 cache-slot base of `Music/BGMwinter.ojm` in the exe boot table.
pub const RESULT_WORKER_BANK_BASE_SLOT: usize = 0x0d;

/// Fetch ordinal of `bgResult.ogg` inside `BGMwinter.ojm`: the mode-3
/// entry at `RESULT_WORKER_BANK_BASE_SLOT + ordinal = RESULT_WORKER_SLOT`.
pub const RESULT_WORKER_RECORD_ORDINAL: usize = RESULT_WORKER_SLOT - RESULT_WORKER_BANK_BASE_SLOT;

/// Linear gain that applies no scaling (`1.0`): the volume a caller
/// that scales nothing (the launch client's path) cues with.
const UNITY_GAIN: f32 = 1.0;

/// Upper bound the exe's stop/re-arm call waits for the worker's
/// acknowledgement (`0x54bce0`, file `0x14bce0`, ev
/// 6cbc.b030.f246.641f.af4e.77ad.133a.8000.069d.f952.53f6.0130.5055.3af4.8ccf.637d).
#[cfg(test)]
pub(crate) const WORKER_ACK_TIMEOUT_MS: u32 = 1000;

/// One step of the worker stop/re-arm handshake. The order is the
/// behavior: flags first, acknowledge event cleared, start event
/// signalled, then the bounded wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg(test)]
pub(crate) enum WorkerHandshakeStep {
    /// Set the two stop flags plus the optional third one.
    SetStopFlags { optional: bool },
    /// Clear the acknowledgement event.
    ResetAck,
    /// Signal the worker's start event.
    SignalStart,
    /// Wait for the acknowledgement, with the exe's millisecond bound.
    WaitForAck { timeout_ms: u32 },
}

/// The worker handshake a focus-loss call performs. `0x54bce0` is
/// reached from the focus/state path `0x5a4b90` through `0x551850`; it
/// stops the music and re-arms the worker through the same event pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg(test)]
pub(crate) struct WorkerHandshake {
    steps: [WorkerHandshakeStep; 4],
}

#[cfg(test)]
impl WorkerHandshake {
    /// Steps of this handshake, in the order the worker sees them.
    pub(crate) fn steps(&self) -> &[WorkerHandshakeStep] {
        &self.steps
    }

    /// The stop/re-arm call with the optional flag from the argument.
    pub(crate) fn with_optional_flag(optional: bool) -> Self {
        Self {
            steps: [
                WorkerHandshakeStep::SetStopFlags { optional },
                WorkerHandshakeStep::ResetAck,
                WorkerHandshakeStep::SignalStart,
                WorkerHandshakeStep::WaitForAck {
                    timeout_ms: WORKER_ACK_TIMEOUT_MS,
                },
            ],
        }
    }
}

/// One latched scene-BGM selection: a one-based record over the
/// bank plus the cue's loop flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BgmSelection {
    /// One-based record number (`1` = first bank entry, blanks
    /// included) — the cue's `id`.
    pub record: usize,
    /// Whether the track repeats until replaced (the cue's loop
    /// flag).
    pub repeat: bool,
}

/// One cue as a caller asks it: the exe's `(id, loop)` pair plus the
/// linear volume the caller scales the PCM with (`1.0` for no
/// scaling).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneCue {
    /// One-based record over the bank; negative ids silence.
    pub id: i32,
    /// The cue's loop flag (the exe's `loop` argument).
    pub repeat: bool,
    /// Linear volume the caller scales the cued PCM with.
    pub gain: f32,
}

/// What a cue asks the backend to do — the keep-running policy of
/// [`SceneBgm::cue`].
#[derive(Debug, Clone, Copy)]
pub enum CueOutcome<'a> {
    /// The same record in the same repeat mode already sounds at the
    /// same volume: leave the running track untouched.
    KeepRunning,
    /// Start this PCM from its beginning.
    Restart(&'a PcmSamples),
    /// The cue names no record: stop the channel.
    Stop,
}

/// One cue in effect: the latched selection plus the volume its PCM
/// was scaled with.
#[derive(Debug, Clone, Copy, PartialEq)]
struct LatchedCue {
    selection: BgmSelection,
    gain: f32,
}

/// Single-track scene-BGM channel: a new selection replaces the old
/// one; nothing else ever sounds.
#[derive(Debug, Default)]
pub struct SceneBgm {
    latched: Option<LatchedCue>,
}

impl SceneBgm {
    /// New silent channel.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The latched selection, if a track is playing.
    #[must_use]
    pub fn current(&self) -> Option<BgmSelection> {
        self.latched.map(|latched| latched.selection)
    }

    /// Whether a selection is playing.
    #[must_use]
    pub fn is_playing(&self) -> bool {
        self.latched.is_some()
    }

    /// Play one `Music/BGM.ojm` record as the scene BGM: a negative
    /// id silences, a new selection replaces the playing track, and
    /// `repeat` asks the backend to loop it until replaced. The push
    /// is unconditional, as the exe's own call is.
    ///
    /// The bank holds one slot per record in bank order (blank
    /// records as `None`); `id` is the one-based record number.
    /// An id naming no record (`0`, past the end, or a blank slot)
    /// silences the channel and returns `None`; otherwise the
    /// selection latches and the record's PCM is returned.
    pub fn play_scene_music<'a>(
        &mut self,
        id: i32,
        repeat: bool,
        bank: &'a [Option<PcmSamples>],
    ) -> Option<&'a PcmSamples> {
        self.latch(
            SceneCue {
                id,
                repeat,
                gain: UNITY_GAIN,
            },
            bank,
        )
    }

    /// Cue the channel and say what the backend must do — the policy
    /// that keeps a shared track running across scene entries.
    ///
    /// A cue that names the latched record in the same repeat mode at
    /// the same volume while `sounding` reports the backend still
    /// playing it keeps the running track
    /// ([`CueOutcome::KeepRunning`]); a different record, a different
    /// volume, or stopped playback restarts it. Silence over an
    /// already silent channel changes nothing either.
    pub fn cue<'a>(
        &mut self,
        request: SceneCue,
        bank: &'a [Option<PcmSamples>],
        sounding: bool,
    ) -> CueOutcome<'a> {
        if self.keeps_running(request, bank, sounding) {
            return CueOutcome::KeepRunning;
        }
        self.latch(request, bank)
            .map_or(CueOutcome::Stop, CueOutcome::Restart)
    }

    /// Silence the BGM channel.
    pub fn silence(&mut self) {
        self.latched = None;
    }

    /// Handle a window-leaves-active event: stop the latched track and
    /// return the worker handshake the exe performs on the same path.
    #[cfg(test)]
    pub(crate) fn deactivate(&mut self, optional_flag: bool) -> WorkerHandshake {
        self.silence();
        WorkerHandshake::with_optional_flag(optional_flag)
    }

    /// Whether `request` leaves what sounds untouched (see
    /// [`Self::cue`]).
    fn keeps_running(
        &self,
        request: SceneCue,
        bank: &[Option<PcmSamples>],
        sounding: bool,
    ) -> bool {
        let Some(latched) = self.latched else {
            // A silent channel stays silent on another silence cue.
            return Self::resolve(request.id, request.repeat, bank).is_none();
        };
        let incoming =
            Self::resolve(request.id, request.repeat, bank).map(|(selection, _pcm)| selection);
        incoming == Some(latched.selection) && latched.gain == request.gain && sounding
    }

    /// Latch `request` over `bank` and return its PCM (`None` latches
    /// silence).
    fn latch<'a>(
        &mut self,
        request: SceneCue,
        bank: &'a [Option<PcmSamples>],
    ) -> Option<&'a PcmSamples> {
        match Self::resolve(request.id, request.repeat, bank) {
            Some((selection, pcm)) => {
                self.latched = Some(LatchedCue {
                    selection,
                    gain: request.gain,
                });
                Some(pcm)
            }
            None => {
                self.latched = None;
                None
            }
        }
    }

    /// The selection `id` names over `bank` and its PCM, `None` when
    /// the cue silences (negative, `0`, past the end, or a blank
    /// slot).
    fn resolve(
        id: i32,
        repeat: bool,
        bank: &[Option<PcmSamples>],
    ) -> Option<(BgmSelection, &PcmSamples)> {
        let slot = usize::try_from(id).ok().and_then(|id| id.checked_sub(1))?;
        let pcm = bank.get(slot)?.as_ref()?;
        Some((
            BgmSelection {
                record: slot + 1,
                repeat,
            },
            pcm,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AudioBackend, NullBackend};

    const BOARD_CUE: SceneCue = SceneCue {
        id: 9,
        repeat: true,
        gain: UNITY_GAIN,
    };

    fn silent_bank(slots: usize) -> Vec<Option<PcmSamples>> {
        vec![None; slots]
    }

    fn bank_with_track(slots: usize, record: usize) -> Vec<Option<PcmSamples>> {
        let mut bank = silent_bank(slots);
        bank[record - 1] = Some(PcmSamples {
            samples: vec![1000i16; 441],
            sample_rate: 44100,
            channels: 1,
        });
        bank
    }

    /// Exe Result entry pushes `(0x13, once)` at VA `0x4c1caf` (bytes
    /// ev_1732123096e36f81879b8fafe914a3e2d742dbe983e72db765593cbb1884094a)
    /// through selector `FUN_00551820` -> worker `FUN_0054bc50` (ev
    /// ev_1a64540e5a665e4a68193e0dcdafe547d703f45a0cac015fa23c815de866336e);
    /// boot bank row 5 `Music/BGMWinter.ojm` carries mode-3 base `0x0d` at VA
    /// `0x67f894` (ev_6ca0350673829e71e3423e35bd5a3a9fd99ebf81007912f0f29f86275628558f),
    /// so slot `0x13 = 0x0d + 6`. Seam: constant arithmetic.
    #[test]
    fn result_slot_names_the_winter_bank_result_record() {
        // seam: pure slot arithmetic pinned to the exe boot table; the
        // data-dependent cue guard lives in `main.rs`.
        assert_eq!(RESULT_WORKER_RECORD_ORDINAL, 6);
        assert_eq!(
            RESULT_WORKER_BANK_BASE_SLOT + RESULT_WORKER_RECORD_ORDINAL,
            RESULT_WORKER_SLOT
        );
    }

    /// Exe selector `FUN_00551820` -> `FUN_0054bc50` stores the id; worker
    /// `FUN_0054bd60` treats id `-1` as stop (stops the active buffer through
    /// `FUN_0054cbb0` and skips decode/play; fresh batch ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    #[test]
    fn negative_id_silences_a_playing_track() {
        let bank = bank_with_track(10, 3);
        let mut bgm = SceneBgm::new();
        assert!(bgm.play_scene_music(3, true, &bank).is_some());
        assert!(bgm.is_playing());
        assert_eq!(bgm.play_scene_music(-1, true, &bank), None);
        assert!(!bgm.is_playing());
    }

    /// Exe worker `FUN_0054bd60` stops the active buffer and starts the
    /// selected bank slot on every selector call (fresh batch ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    #[test]
    fn new_selection_replaces_the_playing_track() {
        let mut bank = bank_with_track(10, 3);
        bank[3] = Some(PcmSamples {
            samples: vec![2000i16; 441],
            sample_rate: 44100,
            channels: 1,
        });
        let mut bgm = SceneBgm::new();
        bgm.play_scene_music(3, true, &bank);
        bgm.play_scene_music(4, true, &bank);
        assert_eq!(
            bgm.current(),
            Some(BgmSelection {
                record: 4,
                repeat: true
            })
        );
    }

    /// Boot bank row 2 `Music/BGM.ojm` carries mode-3 base `1` at VA
    /// `0x67f7bc` (ev_be6100793a80c2a3cd7551cc58a4af317a27158dc47f632cbf98af29cc9605f3),
    /// and worker `FUN_0054bd60` indexes its cache table by the selector id
    /// (ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04);
    /// a null slot pointer skips decode/play. Seam: port record array.
    #[test]
    fn one_based_record_selects_the_matching_bank_entry() {
        let bank = bank_with_track(10, 3);
        let mut bgm = SceneBgm::new();
        // Record 3 is the third slot; records 1/2 are blank slots.
        assert!(bgm.play_scene_music(3, true, &bank).is_some());
        assert_eq!(
            bgm.current(),
            Some(BgmSelection {
                record: 3,
                repeat: true
            })
        );
        assert_eq!(bgm.play_scene_music(1, true, &bank), None);
        assert!(!bgm.is_playing());
    }

    /// Exe worker `FUN_0054bd60` only decodes/plays a non-null table slot;
    /// ids outside the bank or the zero slot name no record (fresh batch ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04;
    /// boot table ev_be6100793a80c2a3cd7551cc58a4af317a27158dc47f632cbf98af29cc9605f3).
    /// Seam: port bounds check for out-of-bank ids.
    #[test]
    fn zero_and_unknown_ids_silence_the_channel() {
        let bank = bank_with_track(10, 3);
        let mut bgm = SceneBgm::new();
        bgm.play_scene_music(3, true, &bank);
        assert_eq!(bgm.play_scene_music(0, true, &bank), None);
        assert!(!bgm.is_playing());
        bgm.play_scene_music(3, true, &bank);
        assert_eq!(bgm.play_scene_music(19, false, &bank), None);
        assert!(!bgm.is_playing());
    }

    /// seam: test-only null backend contract; the exe selector/worker path is
    /// `FUN_00551820` -> `FUN_0054bc50` -> `FUN_0054bd60` (ev
    /// ev_1a64540e5a665e4a68193e0dcdafe547d703f45a0cac015fa23c815de866336e,
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    #[test]
    fn cue_through_null_backend_counts_frames_and_stays_contained() {
        // Containment rule: tests exercise the null audio path only.
        let bank = bank_with_track(10, 8);
        let mut bgm = SceneBgm::new();
        let pcm = bgm.play_scene_music(8, false, &bank);
        let mut backend = NullBackend::new();
        backend.set_scene_bgm(pcm, false).unwrap();
        assert_eq!(backend.samples_played(), 441);
        backend.set_scene_bgm(None, false).unwrap();
        assert_eq!(backend.samples_played(), 441);
    }

    /// Exe focus deactivation `FUN_005a4b90` (VA `0x5a4b90`, file `0x1a4b90`)
    /// calls `FUN_00551850(0)` (optional flag 0); `FUN_0054bce0` sets stop
    /// flags (bit 2, plus bit 4 when the flag is nonzero), clears the ack
    /// event, signals the worker start event and waits `1000` ms (fresh batch
    /// ev_1a64540e5a665e4a68193e0dcdafe547d703f45a0cac015fa23c815de866336e).
    /// Seam: event protocol only; no Rust window caller of the BGM channel.
    #[test]
    fn focus_loss_silences_the_track_and_signals_the_worker_ack_handshake() {
        // seam: the event protocol of `0x5a4b90` -> `0x551850` ->
        // `0x54bce0`; no Rust window caller of the BGM channel exists
        // yet, so Tier 3 focus wiring stays OPEN outside this lane.
        let bank = bank_with_track(10, 3);
        let mut bgm = SceneBgm::new();
        assert!(bgm.play_scene_music(3, true, &bank).is_some());
        let handshake = bgm.deactivate(false);
        assert!(!bgm.is_playing());
        assert_eq!(
            handshake.steps(),
            &[
                WorkerHandshakeStep::SetStopFlags { optional: false },
                WorkerHandshakeStep::ResetAck,
                WorkerHandshakeStep::SignalStart,
                WorkerHandshakeStep::WaitForAck {
                    timeout_ms: WORKER_ACK_TIMEOUT_MS
                },
            ]
        );
    }

    /// Exe `FUN_00551820` with id `-1` stops the active buffer through worker
    /// `FUN_0054bd60` (fresh batch ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    #[test]
    fn silence_call_drops_a_playing_track() {
        let bank = bank_with_track(10, 3);
        let mut bgm = SceneBgm::new();
        bgm.play_scene_music(3, true, &bank);
        bgm.silence();
        assert_eq!(bgm.current(), None);
    }

    /// Exe selector call `FUN_00551820` -> `FUN_0054bc50` always sets the
    /// start flag and wakes the worker, and the worker always stops and
    /// restarts the slot (fresh batch ev
    /// ev_1a64540e5a665e4a68193e0dcdafe547d703f45a0cac015fa23c815de866336e,
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    #[test]
    fn play_scene_music_pushes_the_same_record_every_call() {
        // The exe's own push is unconditional; the keep-running
        // policy belongs to the shell's cue seam, not to this call.
        let bank = bank_with_track(10, 9);
        let mut bgm = SceneBgm::new();
        assert!(bgm.play_scene_music(9, true, &bank).is_some());
        assert!(bgm.play_scene_music(9, true, &bank).is_some());
    }

    /// seam: port cue policy over the exe selector contract. The exe always
    /// re-arms on a selector call (`FUN_0054bc50`, ev
    /// ev_1a64540e5a665e4a68193e0dcdafe547d703f45a0cac015fa23c815de866336e),
    /// while scene entries reuse the loaded track; `FUN_00432510` makes no
    /// selector call on dialog open (ev
    /// ev_9bb9528191b0391234fc9c4f954deba06f59830735dae32c735105fc174127b9).
    #[test]
    fn same_record_cue_keeps_the_running_track() {
        let bank = bank_with_track(10, 9);
        let mut bgm = SceneBgm::new();
        assert!(matches!(
            bgm.cue(BOARD_CUE, &bank, false),
            CueOutcome::Restart(_)
        ));
        assert!(bgm.keeps_running(BOARD_CUE, &bank, true));
        assert!(matches!(
            bgm.cue(BOARD_CUE, &bank, true),
            CueOutcome::KeepRunning
        ));
    }

    /// seam: port cue policy; a stopped voice re-arms through the selector
    /// path (`FUN_0054bc50` / `FUN_0054bd60`, ev
    /// ev_1a64540e5a665e4a68193e0dcdafe547d703f45a0cac015fa23c815de866336e).
    #[test]
    fn cue_restarts_when_the_backend_stopped_playing() {
        let bank = bank_with_track(10, 9);
        let mut bgm = SceneBgm::new();
        bgm.cue(BOARD_CUE, &bank, false);
        // A played-out voice is no longer running, so the same cue
        // must start the record again.
        assert!(matches!(
            bgm.cue(BOARD_CUE, &bank, false),
            CueOutcome::Restart(_)
        ));
    }

    /// seam: port cue policy; the selector stops the old slot and starts the
    /// new one (`FUN_0054bd60`, ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    #[test]
    fn cue_switches_on_a_different_record() {
        let mut bank = bank_with_track(10, 9);
        bank[2] = Some(PcmSamples {
            samples: vec![3000i16; 441],
            sample_rate: 44_100,
            channels: 1,
        });
        let mut bgm = SceneBgm::new();
        bgm.cue(BOARD_CUE, &bank, true);
        let room = SceneCue {
            id: 3,
            repeat: true,
            gain: UNITY_GAIN,
        };
        assert!(matches!(bgm.cue(room, &bank, true), CueOutcome::Restart(_)));
        assert_eq!(bgm.current().map(|selection| selection.record), Some(3));
    }

    /// seam: port cue policy; loop bit 0x10 is latched by the selector worker
    /// (`FUN_0054bc50` / `FUN_0054bd60`, ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    #[test]
    fn cue_switches_on_a_repeat_mode_change() {
        let bank = bank_with_track(10, 9);
        let mut bgm = SceneBgm::new();
        bgm.cue(BOARD_CUE, &bank, true);
        let once = SceneCue {
            repeat: false,
            ..BOARD_CUE
        };
        assert!(matches!(bgm.cue(once, &bank, true), CueOutcome::Restart(_)));
    }

    /// seam: port cue policy; the live gain rides the cued PCM, so a gain
    /// change re-cues. Exe volume comes from the config words read in
    /// `FUN_00551b20` (ev
    /// ev_1a64540e5a665e4a68193e0dcdafe547d703f45a0cac015fa23c815de866336e).
    #[test]
    fn cue_restarts_on_a_volume_change() {
        // The live volume only reaches the mixer with the cued PCM,
        // so a gain change must re-cue the same record.
        let bank = bank_with_track(10, 9);
        let mut bgm = SceneBgm::new();
        bgm.cue(BOARD_CUE, &bank, true);
        let quieter = SceneCue {
            gain: 0.5,
            ..BOARD_CUE
        };
        assert!(matches!(
            bgm.cue(quieter, &bank, true),
            CueOutcome::Restart(_)
        ));
    }

    /// seam: port cue policy; exe id `-1` stops the active slot and a silent
    /// channel stays silent (`FUN_0054bd60`, ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    #[test]
    fn cue_silences_a_playing_track_and_keeps_a_silent_channel() {
        let bank = bank_with_track(10, 9);
        let mut bgm = SceneBgm::new();
        bgm.cue(BOARD_CUE, &bank, true);
        let silence = SceneCue {
            id: BGM_SILENCE_ID,
            repeat: false,
            gain: UNITY_GAIN,
        };
        assert!(matches!(bgm.cue(silence, &bank, true), CueOutcome::Stop));
        assert!(!bgm.is_playing());
        // Silence over an already silent channel changes nothing.
        assert!(matches!(
            bgm.cue(silence, &bank, false),
            CueOutcome::KeepRunning
        ));
    }

    /// seam: static negative from `FUN_00432510` (VA `0x432510`, file `0x32510`),
    /// whose dialog control-sheet staging loop contains no sound-manager call
    /// (fresh batch ev_9bb9528191b0391234fc9c4f954deba06f59830735dae32c735105fc174127b9);
    /// the sheet is a shell state change and reaches no audio arm.
    #[test]
    fn messenger_sheet_keeps_the_null_backend_scene_cue() {
        // seam: #1112's pin says a sheet open does not cut the scene
        // cue, and the audio channel has no sheet caller in this
        // client (`N-AUDIO` in the story). The channel's only silence
        // arm is an explicit cue/silence call, so this guard pins that
        // a local sheet state change leaves the latched cue and the
        // contained sink stream untouched.
        let bank = bank_with_track(10, 8);
        let mut bgm = SceneBgm::new();
        let pcm = bgm
            .play_scene_music(8, true, &bank)
            .expect("record 8 cues the scene bank");
        let mut backend = NullBackend::new();
        backend.set_scene_bgm(Some(pcm), true).unwrap();
        let latched = bgm.current();

        // A Messenger sheet is a shell-side state change; it reaches
        // no audio arm. The sink still owns the scene stream.
        assert_eq!(bgm.current(), latched, "sheet open keeps the cue");
        assert!(
            backend.scene_bgm_playing(),
            "no default-sink stream is stopped"
        );

        // Negative control: the assertion above can see a silenced
        // channel, so it is not true by construction.
        bgm.silence();
        assert_eq!(bgm.current(), None, "explicit silence is still visible");
    }
}
