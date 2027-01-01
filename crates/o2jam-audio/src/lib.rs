//! Audio for recomp2jam: Vorbis decode (replacing libvorbis) plus a
//! backend trait so game logic stays testable without hardware:
//! [`NullBackend`] (silent, deterministic), [`decode_vorbis`] via
//! `lewton`, and [`CpalBackend`] for live output.

mod bgm;

use std::cell::RefCell;
use std::rc::Rc;

pub use bgm::{
    BgmSelection, CueOutcome, SceneBgm, SceneCue, BGM_SILENCE_ID, RESULT_WORKER_BANK_BASE_SLOT,
    RESULT_WORKER_RECORD_ORDINAL, RESULT_WORKER_SLOT,
};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use thiserror::Error;

/// Audio errors.
#[derive(Debug, Error)]
pub enum AudioError {
    /// Vorbis decode failure.
    #[error("vorbis decode failed: {0}")]
    Decode(String),
    /// Backend failure.
    #[error("audio backend failed: {0}")]
    Backend(String),
}

/// Basis and prime of the stable FNV-1a digest in
/// [`PcmSamples::content_hash`].
const CONTENT_HASH_BASIS: u64 = 0xCBF2_9CE4_8422_2325;
const CONTENT_HASH_PRIME: u64 = 0x1_0000_01B3;

/// Decoded PCM: interleaved `i16` samples + sample rate + channels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmSamples {
    /// Interleaved little-endian PCM16.
    pub samples: Vec<i16>,
    /// Sample rate in Hz (e.g. 44100).
    pub sample_rate: u32,
    /// Channel count.
    pub channels: u8,
}

impl PcmSamples {
    /// Duration in milliseconds.
    #[must_use]
    pub fn duration_ms(&self) -> u64 {
        if self.sample_rate == 0 || self.channels == 0 {
            return 0;
        }
        let frames = self.samples.len() as u64 / u64::from(self.channels);
        frames * 1000 / u64::from(self.sample_rate)
    }

    /// Stable digest of the exact PCM (rate, channels, and every
    /// little-endian sample). Lets a test name which track a backend
    /// received without pasting the samples into an assertion.
    #[must_use]
    pub fn content_hash(&self) -> u64 {
        self.sample_rate
            .to_le_bytes()
            .into_iter()
            .chain(self.channels.to_le_bytes())
            .chain(self.samples.iter().flat_map(|sample| sample.to_le_bytes()))
            .fold(CONTENT_HASH_BASIS, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(CONTENT_HASH_PRIME)
            })
    }
}

/// Decode an OGG Vorbis blob (e.g. one `.ojm` payload) to PCM16.
///
/// # Errors
///
/// `AudioError::Decode` when the bytes are not a decodable OGG stream.
pub fn decode_vorbis(ogg: &[u8]) -> Result<PcmSamples, AudioError> {
    let cursor = std::io::Cursor::new(ogg);
    let mut reader = lewton::inside_ogg::OggStreamReader::new(cursor)
        .map_err(|e| AudioError::Decode(e.to_string()))?;
    let sample_rate = reader.ident_hdr.audio_sample_rate;
    let channels = reader.ident_hdr.audio_channels;
    let mut samples = Vec::new();
    while let Some(packet) = reader
        .read_dec_packet_itl()
        .map_err(|e| AudioError::Decode(e.to_string()))?
    {
        samples.extend_from_slice(&packet);
    }
    Ok(PcmSamples {
        samples,
        sample_rate,
        channels,
    })
}

/// DirectSound pan extreme for full left (`DSBPAN_LEFT`): the
/// right channel stands attenuated by 100 dB.
pub const DS_PAN_LEFT: i32 = -10_000;

/// DirectSound pan extreme for full right (`DSBPAN_RIGHT`): the
/// left channel stands attenuated by 100 dB.
pub const DS_PAN_RIGHT: i32 = 10_000;

/// Stereo channel gains for one DirectSound pan value (hundredths
/// of a decibel, clamped to [`DS_PAN_LEFT`]..=[`DS_PAN_RIGHT`]).
/// The documented contract (Microsoft `IDirectSoundBuffer::SetPan`):
/// pan is measured in hundredths of a decibel, `0` leaves both
/// channels at full volume, and at any other setting one channel
/// stays at full volume while the other is attenuated by the
/// absolute pan value. So a left pan (`< 0`) keeps the left gain at
/// `1.0` and scales the right by `10^(pan/2000)`; a right pan
/// (`> 0`) is the mirror image. The exe's per-cue value comes from
/// the payload pan step (`FUN_00551b20`, file `0x151b20`,
/// `ev_7bda32e1b7699863e3f8922eae5ab415ec8ca87a3fb93c2c659fddc30a25e180`;
/// assembly `ev_74bbaa2d21da1fd0bc8e6d9db9f206abd58b8ffe0ecbb6e706df68af4c52698a`).
#[must_use]
pub fn pan_channel_gains(pan_hundredths_db: i32) -> (f32, f32) {
    let pan = pan_hundredths_db.clamp(DS_PAN_LEFT, DS_PAN_RIGHT);
    // The clamp bounds the value to +/-10000, exact in `i16`/`f32`.
    let pan = f32::from(i16::try_from(pan).unwrap_or(0));
    if pan < 0.0 {
        (1.0, 10f32.powf(pan / 2000.0))
    } else if pan > 0.0 {
        (10f32.powf(-pan / 2000.0), 1.0)
    } else {
        (1.0, 1.0)
    }
}

/// Minimal audio sink. Game code plays key-sounds/BGM through this;
/// tests use [`NullBackend`].
///
/// The song clock is [`AudioBackend::samples_played`]: device frames
/// consumed so far. Mixing a key sound never moves the clock; the voice
/// starts at the playhead (front of the not-yet-played queue), so its
/// onset latency is one callback quantum plus the device base latency
/// (see [`LatencyProbe`])..
pub trait AudioBackend {
    /// Queue decoded PCM for playback (fire-and-forget at this layer).
    ///
    /// # Errors
    ///
    /// `AudioError::Backend` when the device rejects the samples.
    fn play_pcm(&mut self, pcm: &PcmSamples) -> Result<(), AudioError>;
    /// Mix one struck key sound at the current song position.
    ///
    /// Linear `gain` (`1.0` is unity); silent gains (`<= 0.0`) are a
    /// no-op. The default routes through [`AudioBackend::play_pcm`] so
    /// clock-only sinks (like [`NullBackend`]) keep counting struck
    /// frames; [`CpalBackend`] overrides this with a true playhead mix.
    ///
    /// # Errors
    ///
    /// `AudioError::Backend` when the device rejects the voice.
    fn play_key(&mut self, pcm: &PcmSamples, gain: f32) -> Result<(), AudioError> {
        if gain <= 0.0 {
            return Ok(());
        }
        self.play_pcm(pcm)
    }
    /// Mix one struck key sound at the current song position with a
    /// voice pan in DirectSound pan units (hundredths of a decibel,
    /// [`DS_PAN_LEFT`]..=[`DS_PAN_RIGHT`], `0` centered): the pan
    /// setter `FUN_0054cd20` (file `0x14cd20`) passes exactly this
    /// value to the voice buffer's `SetPan` slot `+0x40` on every
    /// song cue (`FUN_00551b20`, file `0x151b20`). The default routes
    /// through [`AudioBackend::play_key`] so clock-only sinks keep
    /// counting struck frames and gain-only probes keep observing;
    /// [`CpalBackend`] overrides this with a true stereo pan mix and
    /// [`SongMixer::add_voice_panned`] is its offline twin.
    ///
    /// # Errors
    ///
    /// `AudioError::Backend` when the sink rejects the voice.
    fn play_key_panned(
        &mut self,
        pcm: &PcmSamples,
        gain: f32,
        pan_hundredths_db: i32,
    ) -> Result<(), AudioError> {
        let _ = pan_hundredths_db;
        self.play_key(pcm, gain)
    }
    /// Start (repeat) or stop (`None`) the scene BGM alongside the
    /// queued audio (the exe's `play_scene_music` contract, see
    /// [`SceneBgm`]): a selection replaces the playing one. One-shot
    /// cues mix over this voice; they never pause or duck it.
    ///
    /// The default counts the cue once through
    /// [`AudioBackend::play_pcm`] (clock-only sinks stay silent and
    /// deterministic); a live tail that actually repeats is a
    /// [`CpalBackend`] feature. `repeat` is the cue's loop flag:
    /// `true` repeats the record until a new selection replaces
    /// it, `false` plays it once.
    ///
    /// # Errors
    ///
    /// `AudioError::Backend` when the backend rejects the voice.
    fn set_scene_bgm(&mut self, pcm: Option<&PcmSamples>, repeat: bool) -> Result<(), AudioError> {
        let _ = repeat;
        if let Some(pcm) = pcm {
            self.play_pcm(pcm)?;
        }
        Ok(())
    }
    /// Drop the queued one-shot voices that carry a song's chart
    /// audio. Called once when Playing exits, as the exe's
    /// `CPlayingGame` teardown releases its chart sample slots
    /// (`FUN_00551390` via `FUN_0056ff50`, VA `0x56ff8b`).
    ///
    /// The scene-BGM voice has its own cue seam and is untouched
    /// here. Sinks without a one-shot queue accept the no-op default;
    /// a sink with queued voices must clear them so no chart audio
    /// rings into the next scene.
    ///
    /// # Errors
    ///
    /// `AudioError::Backend` when the sink cannot reach its queue.
    fn stop_song_audio(&mut self) -> Result<(), AudioError> {
        Ok(())
    }
    /// Whether the scene-BGM voice is still sounding: `true` while
    /// a cued track plays, `false` once it stopped (a once-voice
    /// that played out, or a stop cue). The shell's cue policy asks
    /// this before it keeps a running track instead of restarting it
    /// (see [`SceneBgm::cue`]).
    ///
    /// The default answers `false`: a sink that models no BGM voice
    /// cannot confirm playback, so every cue re-applies (the exe's
    /// unconditional push).
    fn scene_bgm_playing(&self) -> bool {
        false
    }
    /// Song position in device frames (see trait docs).
    fn samples_played(&self) -> u64;
    /// Device sample rate in Hz: the rate [`Self::samples_played`]
    /// counts at. The song clock converts frames with this, so a
    /// live device at (say) 48000 Hz runs at the right speed.
    /// Sinks that count staged frames at their own rate return it.
    fn sample_rate(&self) -> u32 {
        44_100
    }
    /// Queued-but-unplayed frames behind the playhead. Defaults to
    /// zero for clock-only sinks; live backends report real depth for
    /// [`LatencyProbe`].
    fn pending_frames(&self) -> u64 {
        0
    }
}

/// Silent deterministic backend for tests and headless runs.
#[derive(Debug, Default)]
pub struct NullBackend {
    played: u64,
    bgm: Option<NullBgmVoice>,
}

/// The scene-BGM voice a [`NullBackend`] holds: a clock-only sink
/// takes every pushed frame at once, so only a repeating track stays
/// installed (a once track plays out inside its own push).
#[derive(Debug, Clone, Copy)]
struct NullBgmVoice {
    repeat: bool,
}

impl NullBackend {
    /// Create a new silent backend.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl AudioBackend for NullBackend {
    fn play_pcm(&mut self, pcm: &PcmSamples) -> Result<(), AudioError> {
        self.played += pcm.samples.len() as u64 / pcm.channels.max(1) as u64;
        Ok(())
    }

    fn set_scene_bgm(&mut self, pcm: Option<&PcmSamples>, repeat: bool) -> Result<(), AudioError> {
        self.bgm = pcm.map(|_| NullBgmVoice { repeat });
        match pcm {
            Some(pcm) => self.play_pcm(pcm),
            None => Ok(()),
        }
    }

    fn scene_bgm_playing(&self) -> bool {
        self.bgm.is_some_and(|voice| voice.repeat)
    }

    fn samples_played(&self) -> u64 {
        self.played
    }
}

/// One `set_scene_bgm` call observed by a [`RecordingBackend`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneBgmCapture {
    pcm: Option<PcmSamples>,
    repeat: bool,
}

impl SceneBgmCapture {
    /// The exact PCM handed to the backend, or `None` for a stop cue.
    #[must_use]
    pub const fn pcm(&self) -> Option<&PcmSamples> {
        self.pcm.as_ref()
    }

    /// The cue's loop flag.
    #[must_use]
    pub const fn repeat(&self) -> bool {
        self.repeat
    }

    /// Digest of the cued PCM, or `None` for a stop cue.
    #[must_use]
    pub fn content_hash(&self) -> Option<u64> {
        self.pcm.as_ref().map(PcmSamples::content_hash)
    }

    fn new(pcm: Option<&PcmSamples>, repeat: bool) -> Self {
        Self {
            pcm: pcm.cloned(),
            repeat,
        }
    }
}

/// Read-only handle on the cue log a [`RecordingBackend`] writes.
///
/// The backend moves into the game's audio rig; keeping this handle
/// outside lets a live-path test read the calls the shell made after
/// boot without reaching into the rig.
#[derive(Clone, Debug, Default)]
pub struct SceneBgmRecorder {
    captures: Rc<RefCell<Vec<SceneBgmCapture>>>,
    /// Playing-exit stop calls, counted separately from scene cues so a
    /// guard can tell a shared teardown from the next scene's re-cue.
    song_audio_stops: Rc<RefCell<usize>>,
}

impl SceneBgmRecorder {
    /// Create an empty cue log.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Snapshot the cues in call order.
    #[must_use]
    pub fn captures(&self) -> Vec<SceneBgmCapture> {
        self.captures.borrow().clone()
    }

    fn record(&self, pcm: Option<&PcmSamples>, repeat: bool) {
        self.captures
            .borrow_mut()
            .push(SceneBgmCapture::new(pcm, repeat));
    }

    /// Number of Playing-exit song-audio stops seen by this sink.
    #[must_use]
    pub fn song_audio_stops(&self) -> usize {
        *self.song_audio_stops.borrow()
    }

    fn record_song_audio_stop(&self) {
        *self.song_audio_stops.borrow_mut() += 1;
    }
}

/// Null sink that records every scene-BGM cue it receives. It never
/// opens a device: the inner [`NullBackend`] keeps the clock and the
/// silence, while the shared log keeps the exact PCM for tests.
#[derive(Debug, Default)]
pub struct RecordingBackend {
    inner: NullBackend,
    recorder: SceneBgmRecorder,
}

impl RecordingBackend {
    /// Record into the log held by `recorder`.
    #[must_use]
    pub fn new(recorder: SceneBgmRecorder) -> Self {
        Self {
            inner: NullBackend::new(),
            recorder,
        }
    }
}

impl AudioBackend for RecordingBackend {
    fn play_pcm(&mut self, pcm: &PcmSamples) -> Result<(), AudioError> {
        self.inner.play_pcm(pcm)
    }

    fn set_scene_bgm(&mut self, pcm: Option<&PcmSamples>, repeat: bool) -> Result<(), AudioError> {
        self.recorder.record(pcm, repeat);
        self.inner.set_scene_bgm(pcm, repeat)
    }

    fn stop_song_audio(&mut self) -> Result<(), AudioError> {
        self.recorder.record_song_audio_stop();
        self.inner.stop_song_audio()
    }

    fn scene_bgm_playing(&self) -> bool {
        self.inner.scene_bgm_playing()
    }

    fn samples_played(&self) -> u64 {
        self.inner.samples_played()
    }
}

/// Resample interleaved `f32` frames by linear interpolation.
/// Exact when rates match; empty in/out stays empty.
fn resample_linear(frames: &[f32], channels: usize, from_rate: u32, to_rate: u32) -> Vec<f32> {
    if from_rate == to_rate || from_rate == 0 || to_rate == 0 || channels == 0 {
        return frames.to_vec();
    }
    let in_frames = frames.len() / channels;
    let out_frames = in_frames * to_rate as usize / from_rate as usize;
    let mut out = Vec::with_capacity(out_frames * channels);
    for i in 0..out_frames {
        let pos = i as f64 * from_rate as f64 / to_rate as f64;
        let lo = pos.floor() as usize;
        let frac = (pos - lo as f64) as f32;
        let hi = (lo + 1).min(in_frames.saturating_sub(1));
        for ch in 0..channels {
            let a = frames[lo * channels + ch];
            let b = frames[hi * channels + ch];
            out.push(a + (b - a) * frac);
        }
    }
    out
}

/// Convert decoded PCM to normalized device-rate `f32` frames.
///
/// Shared by the live queue and [`SongMixer`] voices so a struck key
/// sounds identical mixed live or baked offline: mono duplicates to
/// every output channel, wider input folds down by averaging, narrower
/// input picks its channel subset. Output holds whole frames only.
fn voice_frames(pcm: &PcmSamples, out_channels: usize, out_rate: u32) -> Vec<f32> {
    voice_frames_panned(pcm, out_channels, out_rate, 0)
}

/// [`voice_frames`] with a DirectSound pan value applied per output
/// channel ([`pan_channel_gains`]): channel 0 takes the left gain,
/// channel 1 the right, and any further channels alternate
/// left/right by parity (the front pair first). A single-channel
/// device cannot pan, so mono output stays at unity.
fn voice_frames_panned(
    pcm: &PcmSamples,
    out_channels: usize,
    out_rate: u32,
    pan_hundredths_db: i32,
) -> Vec<f32> {
    let out_channels = out_channels.max(1);
    let (left_gain, right_gain) = if out_channels == 1 {
        (1.0, 1.0)
    } else {
        pan_channel_gains(pan_hundredths_db)
    };
    let channel_gain = |ch: usize| {
        if ch.is_multiple_of(2) {
            left_gain
        } else {
            right_gain
        }
    };
    let in_channels = pcm.channels.max(1) as usize;
    let mono: Vec<f32> = pcm
        .samples
        .iter()
        .map(|s| f32::from(*s) / 32768.0)
        .collect();
    let resampled = resample_linear(&mono, in_channels, pcm.sample_rate, out_rate);
    let in_frames = resampled.len() / in_channels.max(1);
    let mut frames = Vec::with_capacity(in_frames * out_channels);
    for i in 0..in_frames {
        if in_channels == 1 {
            for ch in 0..out_channels {
                frames.push(resampled[i] * channel_gain(ch));
            }
        } else if in_channels >= out_channels {
            for ch in 0..out_channels {
                frames.push(resampled[i * in_channels + ch] * channel_gain(ch));
            }
        } else {
            let mut sum = 0.0;
            for c in 0..in_channels {
                sum += resampled[i * in_channels + c];
            }
            let average = sum / in_channels as f32;
            for ch in 0..out_channels {
                frames.push(average * channel_gain(ch));
            }
        }
    }
    frames
}

/// A scene-BGM voice independent of the one-shot queue: device-rate
/// frames converted once at selection time and pulled by the realtime
/// callback on every device sample, even while effects or key sounds
/// are queued. `repeat` wraps the voice when it ends; a once-voice
/// clears itself when played out.
#[derive(Debug)]
struct LoopVoice {
    frames: Vec<f32>,
    pos: usize,
    repeat: bool,
}

/// Device-side sample queue: converted/resampled frames plus the
/// consumed-frame counter that anchors the song clock.
#[derive(Debug, Default)]
struct PcmQueue {
    buf: std::collections::VecDeque<f32>,
    consumed_frames: u64,
    bgm: Option<LoopVoice>,
}

impl PcmQueue {
    fn push_pcm(&mut self, pcm: &PcmSamples, out_channels: usize, out_rate: u32) {
        self.buf.extend(voice_frames(pcm, out_channels, out_rate));
    }

    /// Layer `voice` (device-rate frames, already gain-scaled) over the
    /// pending queue starting at the playhead: indices before the
    /// playhead do not exist, so mixing starts at the front of what is
    /// still queued and extends the tail when the voice rings past it.
    /// The BGM is a separate voice and is untouched here. Sums clamp to
    /// `[-1.0, 1.0]` (no wraparound), matching [`SongMixer::mix`].
    /// Never moves `consumed_frames`.
    fn mix_at_playhead(&mut self, voice: &[f32]) {
        for (i, sample) in voice.iter().enumerate() {
            match self.buf.get_mut(i) {
                Some(slot) => *slot = (*slot + *sample).clamp(-1.0, 1.0),
                None => self.buf.push_back(sample.clamp(-1.0, 1.0)),
            }
        }
    }

    /// Samples still queued behind the playhead.
    fn pending_samples(&self) -> u64 {
        u64::try_from(self.buf.len()).unwrap_or(u64::MAX)
    }

    /// Buffered sample count for the realtime callback's underflow check.
    fn buffered_samples(&self) -> usize {
        self.buf.len()
    }

    /// Drop queued one-shots while leaving the BGM voice and the
    /// consumed-frame clock untouched (Playing's song clock is
    /// wall-derived, so a stop must not move it).
    fn clear_one_shots(&mut self) {
        self.buf.clear();
    }

    /// Pull one device sample: queued one-shots layer over a BGM
    /// voice that advances on every sample, so an effect cannot pause
    /// or duck the music. Silence when neither voice has audio.
    fn pop_sample(&mut self) -> f32 {
        let queued = self.buf.pop_front().unwrap_or(0.0);
        let bgm = self.next_bgm_sample().unwrap_or(0.0);
        (queued + bgm).clamp(-1.0, 1.0)
    }

    /// Note one fully served device frame (realtime side only).
    fn mark_frame_consumed(&mut self) {
        self.consumed_frames = self.consumed_frames.saturating_add(1);
    }

    /// Start a scene-BGM voice (the one at a time): a selection
    /// replaces the playing voice. It runs in parallel with queued
    /// one-shots from the first device sample. Empty audio starts no
    /// voice.
    fn start_bgm(&mut self, pcm: &PcmSamples, out_channels: usize, out_rate: u32, repeat: bool) {
        let frames = voice_frames(pcm, out_channels, out_rate);
        if frames.is_empty() {
            self.stop_bgm();
            return;
        }
        self.bgm = Some(LoopVoice {
            frames,
            pos: 0,
            repeat,
        });
    }

    /// Stop the scene-BGM voice.
    fn stop_bgm(&mut self) {
        self.bgm = None;
    }

    /// Whether a BGM voice is installed (the queue never runs dry
    /// while one plays).
    fn has_bgm(&self) -> bool {
        self.bgm.is_some()
    }

    /// Next BGM sample, wrapping on `repeat`; a played-out
    /// once-voice clears itself. `None` with no voice installed.
    fn next_bgm_sample(&mut self) -> Option<f32> {
        let voice = self.bgm.as_mut()?;
        if voice.frames.is_empty() {
            return None;
        }
        let sample = voice.frames[voice.pos];
        let at_end = voice.pos + 1 >= voice.frames.len();
        voice.pos = if at_end { 0 } else { voice.pos + 1 };
        if at_end && !voice.repeat {
            self.bgm = None;
        }
        Some(sample)
    }
}

/// The output sink one session attach plays through.
///
/// The choice is one pure decision ([`SinkChoice::for_session`]) built
/// by one constructor ([`SinkChoice::open`]), so every attach site
/// picks the hardware backend deliberately or gets the null sink
/// (#283: no test arm may reach the speakers by omission).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinkChoice {
    /// The OS default output device: the live player's speakers.
    Hardware,
    /// A sink that discards every write: tests, rigs, headless runs.
    Null,
}

impl SinkChoice {
    /// The one sink decision: hardware needs a live player and no rig
    /// fence. Every other shape stays on the null sink.
    #[must_use]
    pub const fn for_session(live_player: bool, rig_fenced: bool) -> Self {
        if live_player && !rig_fenced {
            Self::Hardware
        } else {
            Self::Null
        }
    }

    /// Build the backend for this choice. Only [`Self::Hardware`] opens
    /// a device, and a device that will not open degrades to the null
    /// sink: a headless run stays silent instead of failing. Guards
    /// read [`Self::for_session`], never this call.
    #[must_use]
    pub fn open(self) -> Box<dyn AudioBackend> {
        match self {
            Self::Null => Box::new(NullBackend::new()),
            Self::Hardware => match CpalBackend::try_new() {
                Ok(backend) => Box::new(backend),
                Err(source) => {
                    eprintln!("audio unavailable ({source}); continuing silent");
                    Box::new(NullBackend::new())
                }
            },
        }
    }
}

/// Live audio backend: pushes decoded PCM through the OS mixer and
/// reports device frames consumed, which anchors the song clock.
/// Created with [`CpalBackend::try_new`]; needs real hardware, so no
/// unit test constructs one (see `PcmQueue` for the tested logic).
pub struct CpalBackend {
    queue: std::sync::Arc<std::sync::Mutex<PcmQueue>>,
    channels: u16,
    rate: u32,
    _stream: cpal::Stream,
}

impl CpalBackend {
    /// Open the default output device. Fails cleanly headless.
    ///
    /// The only device-open call in the workspace: session attaches
    /// reach it through [`SinkChoice::open`].
    ///
    /// # Errors
    ///
    /// `AudioError::Backend` with no device, config, or stream.
    pub fn try_new() -> Result<Self, AudioError> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| AudioError::Backend("no default output device".into()))?;
        let supported = device
            .default_output_config()
            .map_err(|e| AudioError::Backend(e.to_string()))?;
        let channels = supported.channels();
        let rate = supported.sample_rate();
        match supported.sample_format() {
            cpal::SampleFormat::F32 => Self::build::<f32>(&device, &supported.into()),
            cpal::SampleFormat::I16 => Self::build::<i16>(&device, &supported.into()),
            cpal::SampleFormat::U16 => Self::build::<u16>(&device, &supported.into()),
            fmt => Err(AudioError::Backend(format!("unsupported format {fmt:?}"))),
        }
        .map(|(queue, stream)| Self {
            queue,
            channels,
            rate,
            _stream: stream,
        })
    }

    fn build<T>(
        device: &cpal::Device,
        config: &cpal::StreamConfig,
    ) -> Result<(std::sync::Arc<std::sync::Mutex<PcmQueue>>, cpal::Stream), AudioError>
    where
        T: cpal::Sample + cpal::SizedSample + cpal::FromSample<f32> + Send + 'static,
    {
        let queue = std::sync::Arc::new(std::sync::Mutex::new(PcmQueue::default()));
        let worker = std::sync::Arc::clone(&queue);
        let channels = config.channels as usize;
        let stream = device
            .build_output_stream(
                *config,
                move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                    // Realtime context: never block, allocate, or panic
                    // (CONCURRENCY-02/20, ERRORS-06, PERF-07). A contended
                    // or poisoned queue emits silence for this quantum;
                    // the song clock stalls with it instead of tearing.
                    let Ok(mut guard) = worker.try_lock() else {
                        for slot in data.iter_mut() {
                            *slot = T::from_sample(0.0);
                        }
                        return;
                    };
                    for frame in data.chunks_mut(channels.max(1)) {
                        if guard.buffered_samples() < frame.len() && !guard.has_bgm() {
                            for slot in frame.iter_mut() {
                                *slot = T::from_sample(0.0);
                            }
                            continue;
                        }
                        for slot in frame.iter_mut() {
                            *slot = T::from_sample(guard.pop_sample());
                        }
                        guard.mark_frame_consumed();
                    }
                },
                |err| eprintln!("audio stream error: {err}"),
                None,
            )
            .map_err(|e| AudioError::Backend(e.to_string()))?;
        stream
            .play()
            .map_err(|e| AudioError::Backend(e.to_string()))?;
        Ok((queue, stream))
    }

    /// Device sample rate in Hz.
    #[must_use]
    pub fn sample_rate(&self) -> u32 {
        self.rate
    }

    /// Device channel count.
    #[must_use]
    pub fn channels(&self) -> u16 {
        self.channels
    }

    /// Layer one struck key sound over the pending queue at the current
    /// song position (the playhead). Same conversion as [`SongMixer`]
    /// voices, so live strikes match baked mixes; silent gains
    /// (`<= 0.0`) are a no-op and the consumed-frame clock is untouched.
    ///
    /// # Errors
    ///
    /// `AudioError::Backend` when the queue lock is poisoned.
    pub fn play_key(&mut self, pcm: &PcmSamples, gain: f32) -> Result<(), AudioError> {
        self.play_key_panned(pcm, gain, 0)
    }

    /// Layer one struck key sound over the pending queue at the
    /// current song position with a DirectSound pan value
    /// ([`AudioBackend::play_key_panned`]): the voice converts with
    /// per-channel pan gains before the linear `gain` applies, so
    /// a panned strike keeps the exe's pan/volume split audible
    /// instead of folding the pan into the gain.
    ///
    /// # Errors
    ///
    /// `AudioError::Backend` when the queue lock is poisoned.
    pub fn play_key_panned(
        &mut self,
        pcm: &PcmSamples,
        gain: f32,
        pan_hundredths_db: i32,
    ) -> Result<(), AudioError> {
        if gain <= 0.0 {
            return Ok(());
        }
        let voice: Vec<f32> = voice_frames_panned(
            pcm,
            usize::from(self.channels.max(1)),
            self.rate,
            pan_hundredths_db,
        )
        .iter()
        .map(|sample| sample * gain)
        .collect();
        let mut guard = self
            .queue
            .lock()
            .map_err(|_| AudioError::Backend("audio queue poisoned".into()))?;
        guard.mix_at_playhead(&voice);
        Ok(())
    }

    /// Start (repeat) or stop (`None`) the scene BGM alongside the
    /// queued audio: the voice converts once here (never in the
    /// callback) and sounds on the next device sample, under any
    /// queued one-shots.
    ///
    /// # Errors
    ///
    /// `AudioError::Backend` when the queue lock is poisoned.
    pub fn set_scene_bgm(
        &mut self,
        pcm: Option<&PcmSamples>,
        repeat: bool,
    ) -> Result<(), AudioError> {
        let mut guard = self
            .queue
            .lock()
            .map_err(|_| AudioError::Backend("audio queue poisoned".into()))?;
        match pcm {
            Some(pcm) => guard.start_bgm(pcm, usize::from(self.channels.max(1)), self.rate, repeat),
            None => guard.stop_bgm(),
        }
        Ok(())
    }

    /// Queued-but-unplayed device frames behind the playhead — the
    /// BGM is not counted: it is a (possibly endless) parallel voice,
    /// not queue depth.
    #[must_use]
    pub fn pending_frames(&self) -> u64 {
        let channels = u64::from(self.channels.max(1));
        self.queue
            .lock()
            .map_or(0, |q| q.pending_samples() / channels)
    }

    /// Snapshot a [`LatencyProbe`] for this backend: pending queue depth
    /// at the device rate plus the caller's device base latency.
    #[must_use]
    pub fn latency_probe(&self, device_latency_frames: u64) -> LatencyProbe {
        LatencyProbe::new(self.rate, self.pending_frames(), device_latency_frames)
    }

    /// Drop every queued chart voice when Playing exits; the scene-BGM
    /// voice and the consumed-frame clock stay as they are.
    ///
    /// # Errors
    ///
    /// `AudioError::Backend` when the queue lock is poisoned.
    pub fn stop_song_audio(&mut self) -> Result<(), AudioError> {
        let mut guard = self
            .queue
            .lock()
            .map_err(|_| AudioError::Backend("audio queue poisoned".into()))?;
        guard.clear_one_shots();
        Ok(())
    }
}

impl AudioBackend for CpalBackend {
    fn play_pcm(&mut self, pcm: &PcmSamples) -> Result<(), AudioError> {
        let mut guard = self
            .queue
            .lock()
            .map_err(|_| AudioError::Backend("audio queue poisoned".into()))?;
        guard.push_pcm(pcm, usize::from(self.channels.max(1)), self.rate);
        Ok(())
    }

    fn play_key(&mut self, pcm: &PcmSamples, gain: f32) -> Result<(), AudioError> {
        CpalBackend::play_key(self, pcm, gain)
    }

    fn play_key_panned(
        &mut self,
        pcm: &PcmSamples,
        gain: f32,
        pan_hundredths_db: i32,
    ) -> Result<(), AudioError> {
        CpalBackend::play_key_panned(self, pcm, gain, pan_hundredths_db)
    }

    fn set_scene_bgm(&mut self, pcm: Option<&PcmSamples>, repeat: bool) -> Result<(), AudioError> {
        CpalBackend::set_scene_bgm(self, pcm, repeat)
    }

    fn scene_bgm_playing(&self) -> bool {
        self.queue.lock().is_ok_and(|queue| queue.has_bgm())
    }

    fn stop_song_audio(&mut self) -> Result<(), AudioError> {
        CpalBackend::stop_song_audio(self)
    }

    fn samples_played(&self) -> u64 {
        self.queue.lock().map_or(0, |q| q.consumed_frames)
    }

    fn sample_rate(&self) -> u32 {
        self.rate
    }

    fn pending_frames(&self) -> u64 {
        CpalBackend::pending_frames(self)
    }
}

/// One mixed voice: normalized frames plus a linear gain and a start
/// offset in song frames. Gain `1.0` is unity; `0.0` is silent.
#[derive(Debug, Clone)]
struct MixerVoice {
    frames: Vec<f32>,
    gain: f32,
    start_frame: u64,
}

/// Song mixer: sums BGM plus per-note key-sounds into one PCM blob.
///
/// Voices are resampled to the mixer rate on `add_voice`, then summed
/// in `mix` with clamping (no wraparound). Mono voices duplicate to
/// every mixer channel, extra channels fold down by averaging.
#[derive(Debug, Default)]
pub struct SongMixer {
    sample_rate: u32,
    channels: usize,
    voices: Vec<MixerVoice>,
}

impl SongMixer {
    /// Create a mixer for song-rate output (`channels` > 0).
    #[must_use]
    pub fn new(sample_rate: u32, channels: usize) -> Self {
        Self {
            sample_rate,
            channels: channels.max(1),
            voices: Vec::new(),
        }
    }

    /// Mixer output rate in Hz.
    #[must_use]
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Mixer channel count.
    #[must_use]
    pub fn channels(&self) -> usize {
        self.channels
    }

    /// Queue one note/BGM voice with a linear per-note `gain`.
    /// Negative gains clamp to silence; the voice starts at
    /// `start_frame` song frames.
    pub fn add_voice(&mut self, pcm: &PcmSamples, gain: f32, start_frame: u64) {
        self.add_voice_panned(pcm, gain, start_frame, 0);
    }

    /// Queue one note/BGM voice with a linear per-note `gain` and a
    /// DirectSound pan value ([`pan_channel_gains`]): the offline
    /// twin of [`AudioBackend::play_key_panned`]. A single-channel
    /// mixer cannot pan and stays at unity.
    pub fn add_voice_panned(
        &mut self,
        pcm: &PcmSamples,
        gain: f32,
        start_frame: u64,
        pan_hundredths_db: i32,
    ) {
        let (left_gain, right_gain) = if self.channels == 1 {
            (1.0, 1.0)
        } else {
            pan_channel_gains(pan_hundredths_db)
        };
        let gain = gain.max(0.0);
        if gain == 0.0 {
            return;
        }
        let in_channels = pcm.channels.max(1) as usize;
        let mono: Vec<f32> = pcm
            .samples
            .iter()
            .map(|s| f32::from(*s) / 32768.0)
            .collect();
        let resampled = resample_linear(&mono, in_channels, pcm.sample_rate, self.sample_rate);
        let in_frames = resampled.len() / in_channels.max(1);
        let mut frames = Vec::with_capacity(in_frames * self.channels);
        for i in 0..in_frames {
            for ch in 0..self.channels {
                let sample = if in_channels == 1 {
                    resampled[i]
                } else if in_channels >= self.channels {
                    resampled[i * in_channels + ch]
                } else {
                    let mut sum = 0.0;
                    for c in 0..in_channels {
                        sum += resampled[i * in_channels + c];
                    }
                    sum / in_channels as f32
                };
                let pan_gain = if ch.is_multiple_of(2) {
                    left_gain
                } else {
                    right_gain
                };
                frames.push(sample * pan_gain);
            }
        }
        self.voices.push(MixerVoice {
            frames,
            gain,
            start_frame,
        });
    }

    /// Song length in frames (longest voice end).
    #[must_use]
    pub fn song_frames(&self) -> u64 {
        self.voices
            .iter()
            .map(|voice| voice.start_frame + voice.frames.len() as u64 / self.channels as u64)
            .max()
            .unwrap_or(0)
    }

    /// Sum all voices into one clamped PCM blob.
    #[must_use]
    pub fn mix(&self) -> PcmSamples {
        let total = self.song_frames() as usize;
        let mut acc = vec![0.0f32; total * self.channels];
        for voice in &self.voices {
            let start = voice.start_frame as usize * self.channels;
            for (i, sample) in voice.frames.iter().enumerate() {
                if let Some(slot) = acc.get_mut(start + i) {
                    *slot += *sample * voice.gain;
                }
            }
        }
        let samples = acc
            .iter()
            .map(|s| (s.clamp(-1.0, 1.0) * 32767.0).round() as i16)
            .collect();
        PcmSamples {
            samples,
            sample_rate: self.sample_rate,
            channels: self.channels as u8,
        }
    }
}

/// Convert a device frame counter to song milliseconds. This wires the
/// song clock to audio time: callers pass
/// [`AudioBackend::samples_played`] and the device rate.
#[must_use]
pub fn song_position_ms(samples_played: u64, sample_rate: u32) -> u64 {
    if sample_rate == 0 {
        return 0;
    }
    samples_played.saturating_mul(1000) / u64::from(sample_rate)
}

/// Song clock anchored on audio device frames: the single seam
/// between game timing and the audio backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SongClock {
    sample_rate: u32,
    start_sample: u64,
}

impl SongClock {
    /// Anchor a song at `start_sample` device frames.
    #[must_use]
    pub fn new(sample_rate: u32, start_sample: u64) -> Self {
        Self {
            sample_rate,
            start_sample,
        }
    }

    /// Song position in ms for a `samples_played` reading.
    #[must_use]
    pub fn position_ms(&self, samples_played: u64) -> u64 {
        song_position_ms(
            samples_played.saturating_sub(self.start_sample),
            self.sample_rate,
        )
    }

    /// Signed drift in ms: positive means the audio clock runs ahead
    /// of the expected (frame-clock) position.
    #[must_use]
    pub fn drift_ms(&self, samples_played: u64, expected_ms: u64) -> i64 {
        self.position_ms(samples_played) as i64 - expected_ms as i64
    }
}

/// Measure effective output latency through a backend's sample clock:
/// queue a silent `marker`, then read the frames sitting behind the
/// playhead. The reading is exact on a synthetic clock (a scripted
/// drain) and is the queue-depth half of the live number; the device's
/// own base latency is not exposed by cpal, so live callers pass `0`
/// there and the device-number arm stays OPEN until the loopback rig
/// (#98) pins it.
///
/// The marker is silent so a live run hears nothing; only the queue
/// accounting moves.
pub fn measure_output_latency(
    backend: &mut impl AudioBackend,
    marker: &PcmSamples,
    device_latency_frames: u64,
) -> LatencyProbe {
    // The marker is silent so a live run hears nothing; only the
    // queue accounting moves. Probe contract: a failed enqueue keeps
    // the probe usable with a zero queue depth (the device-latency
    // arm still reports), but the failure is never silent — the
    // caller sees a warning next to the probe reading.
    if let Err(source) = backend.play_pcm(marker) {
        tracing::warn!(%source, "latency marker enqueue failed; probe reports zero queue depth");
        return LatencyProbe::new(backend.sample_rate(), 0, device_latency_frames);
    }
    LatencyProbe::new(
        backend.sample_rate(),
        backend.pending_frames(),
        device_latency_frames,
    )
}

/// Output-latency probe: queued-but-unplayed frames plus the device's
/// own base latency, all reported in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatencyProbe {
    sample_rate: u32,
    queued_frames: u64,
    device_latency_frames: u64,
}

impl LatencyProbe {
    /// Snapshot a probe reading; zeros guard divide-by-zero callers.
    #[must_use]
    pub fn new(sample_rate: u32, queued_frames: u64, device_latency_frames: u64) -> Self {
        Self {
            sample_rate,
            queued_frames,
            device_latency_frames,
        }
    }

    /// Milliseconds of audio queued but not yet played.
    #[must_use]
    pub fn pending_ms(&self) -> u64 {
        song_position_ms(self.queued_frames, self.sample_rate)
    }

    /// Total output latency: device base plus queued audio.
    #[must_use]
    pub fn total_ms(&self) -> u64 {
        song_position_ms(
            self.queued_frames
                .saturating_add(self.device_latency_frames),
            self.sample_rate,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// seam: port PCM duration helper; no exe counterpart
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn pcm_duration_math() {
        let pcm = PcmSamples {
            samples: vec![0i16; 44100 * 2],
            sample_rate: 44100,
            channels: 2,
        };
        assert_eq!(pcm.duration_ms(), 1000);
    }

    /// seam: port recording harness. Exe Playing teardown `FUN_004d9070`
    /// calls chart teardown `FUN_0056ff50` and scene/one-shot stop
    /// `FUN_0048a190` (`FUN_00551850(1)` + `FUN_00551ae0`; fresh batch ev
    /// ev_9bb9528191b0391234fc9c4f954deba06f59830735dae32c735105fc174127b9).
    #[test]
    fn recording_backend_counts_a_song_stop_separately_from_scene_cues() {
        let recorder = SceneBgmRecorder::new();
        let mut backend = RecordingBackend::new(recorder.clone());

        backend.stop_song_audio().unwrap();
        backend.set_scene_bgm(None, false).unwrap();

        assert_eq!(recorder.song_audio_stops(), 1);
        assert_eq!(recorder.captures().len(), 1, "the stop is not a scene cue");
    }

    /// seam: port cue recorder. Exe selector `FUN_0054bc50` latches bit
    /// 0x10 for loop and stores the id (`FUN_0054bd60` worker; fresh batch ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    #[test]
    fn recording_backend_captures_the_exact_scene_pcm_and_loop_flag() {
        let pcm = stereo_pcm(&[1000, -1000, 2000, -2000]);
        let recorder = SceneBgmRecorder::new();
        let mut backend = RecordingBackend::new(recorder.clone());

        backend.set_scene_bgm(Some(&pcm), true).unwrap();

        let captures = recorder.captures();
        assert_eq!(captures.len(), 1);
        assert_eq!(captures[0].pcm(), Some(&pcm), "exact samples are retained");
        assert!(captures[0].repeat());
        assert_eq!(backend.samples_played(), 2, "the sink stays clock-only");
    }

    /// seam: port cue recorder; exe stop cue is selector id `-1` or
    /// `FUN_00551850` (`FUN_0054bc50` / `FUN_0054bce0`, fresh batch ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    #[test]
    fn recording_backend_captures_a_stop_cue_without_pcm() {
        let recorder = SceneBgmRecorder::new();
        let mut backend = RecordingBackend::new(recorder.clone());

        backend.set_scene_bgm(None, false).unwrap();

        let captures = recorder.captures();
        assert_eq!(captures.len(), 1);
        assert_eq!(captures[0].pcm(), None);
        assert_eq!(captures[0].content_hash(), None);
        assert!(!captures[0].repeat());
    }

    /// seam: port FNV-1a digest helper; no exe counterpart
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn pcm_content_hash_changes_with_samples_and_metadata() {
        let original = stereo_pcm(&[1000, -1000]);
        let changed_samples = stereo_pcm(&[1001, -1000]);
        let changed_rate = PcmSamples {
            sample_rate: 48_000,
            ..original.clone()
        };
        assert_ne!(original.content_hash(), changed_samples.content_hash());
        assert_ne!(original.content_hash(), changed_rate.content_hash());
        assert_eq!(original.content_hash(), original.clone().content_hash());
    }

    /// seam: port silent sink frame accounting; no exe counterpart
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn null_backend_counts_frames() {
        let mut b = NullBackend::new();
        let pcm = PcmSamples {
            samples: vec![0i16; 100],
            sample_rate: 44100,
            channels: 2,
        };
        b.play_pcm(&pcm).unwrap();
        assert_eq!(b.samples_played(), 50);
    }

    /// Live chain (#283): every session attach site
    /// (`recomp2jam::session` `attach_initial_audio` /
    /// `attach_bank_for_song`) and every rig arm reaches a sink through
    /// this one decision. A test arm asks for no live player, or holds
    /// the rig fence, or both — never hardware. Asserts the choice
    /// only: `SinkChoice::open` is the call that opens a device.
    /// seam: port containment contract; no exe counterpart (identity ev
    /// ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn sink_choice_never_reaches_hardware_for_a_test_arm() {
        assert_eq!(SinkChoice::for_session(false, false), SinkChoice::Null);
        assert_eq!(SinkChoice::for_session(false, true), SinkChoice::Null);
        assert_eq!(SinkChoice::for_session(true, true), SinkChoice::Null);
        assert_eq!(
            SinkChoice::for_session(true, false),
            SinkChoice::Hardware,
            "the live player is the one arm that unfences"
        );
    }

    /// seam: port decoder error contract (lewton replaces libvorbis). Exe
    /// OJM body decode goes through `FUN_0054f580` -> `FUN_00412620` ->
    /// `FUN_004125b0` (fresh ev
    /// ev_6c74602ba70f5449b8ad001e3d406ab647cd2b1a2f0f510585dba11ea3917bbd,
    /// ev_d61587610d1c26b280550a4f2656a39e7a773a3ef61363adb60db0061f38fc18).
    #[test]
    fn garbage_is_not_valid_ogg() {
        assert!(matches!(
            decode_vorbis(b"definitely not ogg data................"),
            Err(AudioError::Decode(_))
        ));
    }

    /// OPEN DEVIATION: decodes the real `bgRoom.ogg` from a 7.55 install and
    /// compares the lewton decoder's PCM shape against a 2026-11-05 local
    /// read (stereo 44100 Hz, 4746240 samples, 53.8 s). The exe decodes OJM
    /// bodies through `FUN_0054f580` -> `FUN_00412620` (fresh ev
    /// ev_6c74602ba70f5449b8ad001e3d406ab647cd2b1a2f0f510585dba11ea3917bbd) and
    /// libvorbis; lewton/decoder parity is data-pinned, not exe-static. Next
    /// evidence step: decode the same blob with libvorbis (or capture exe
    /// output) and compare PCM hashes. Skips when `install-root` is absent.
    #[test]
    fn decodes_real_bgm_sample() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../install-root/O2Jam/Music/BGM.ojm");
        let Ok(bytes) = std::fs::read(&path) else {
            println!("SKIP decodes_real_bgm_sample: missing {}", path.display());
            return;
        };
        let blob = &bytes[128..128 + 2_381_130];
        let pcm = decode_vorbis(blob).expect("bgRoom decodes");
        assert_eq!(pcm.channels, 2);
        assert_eq!(pcm.sample_rate, 44100);
        assert_eq!(pcm.samples.len(), 4746240);
        assert_eq!(pcm.duration_ms(), 53812);
    }

    fn stereo_pcm(values: &[i16]) -> PcmSamples {
        PcmSamples {
            samples: values.to_vec(),
            sample_rate: 44100,
            channels: 2,
        }
    }

    /// OPEN DEVIATION: port linear resampler replaces DirectSound's device
    /// rate conversion; the exe code has no software resample path (DSOUND
    /// only creates the device, ADR-0011 context). Next evidence step: capture
    /// exe output at a non-matching device rate and compare. seam: port
    /// resampler; OTwo 7.55 identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn resample_keeps_rate_matched_audio_exact() {
        let frames = vec![0.25, -0.25, 0.5, -0.5];
        assert_eq!(resample_linear(&frames, 2, 44100, 44100), frames);
    }

    /// OPEN DEVIATION: port linear resampler (no exe software resample path;
    /// next evidence step: matched-rate capture comparison). seam: port
    /// resampler; OTwo 7.55 identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn resample_doubles_constant_frames() {
        let frames = vec![1.0, 1.0, 1.0, 1.0];
        let doubled = resample_linear(&frames, 2, 22050, 44100);
        assert_eq!(doubled.len(), 8);
        assert!(doubled.iter().all(|&s| (s - 1.0).abs() < 1e-6));
    }

    /// Drain whole frames the way the realtime callback does: full
    /// frames pop and advance the song clock, short tails stay silent
    /// without moving it.
    fn drain_frames(queue: &mut PcmQueue, channels: usize, out: &mut [f32]) -> usize {
        let mut frames = 0;
        for frame in out.chunks_mut(channels.max(1)) {
            if queue.buffered_samples() < frame.len() {
                break;
            }
            for sample in frame.iter_mut() {
                *sample = queue.pop_sample();
            }
            queue.mark_frame_consumed();
            frames += 1;
        }
        frames
    }

    /// OPEN DEVIATION: port device-frame counter stands in for the DirectSound
    /// device clock; the exe's audio playback/mixing order is OPEN
    /// (`docs/parity/coverage/playing.md` Music row). Next evidence step: REA
    /// dossier of the DirectSound mode or a loopback capture. seam: port
    /// queue; OTwo 7.55 identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn queue_counts_consumed_device_frames() {
        let mut queue = PcmQueue::default();
        queue.push_pcm(&stereo_pcm(&[1000, -1000, 2000, -2000]), 2, 44100);
        let mut out = [0.0f32; 4];
        assert_eq!(drain_frames(&mut queue, 2, &mut out), 2);
        assert_eq!(queue.consumed_frames, 2);
        assert_eq!(drain_frames(&mut queue, 2, &mut out), 0);
        assert_eq!(queue.consumed_frames, 2);
    }

    /// OPEN DEVIATION: port channel conversion; DirectSound buffer
    /// format/channel conversion is not statically traceable in exe code
    /// (next evidence step: device-rate capture comparison). seam: port
    /// queue; OTwo 7.55 identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn queue_duplicates_mono_to_stereo() {
        let mut queue = PcmQueue::default();
        let mono = PcmSamples {
            samples: vec![16384],
            sample_rate: 44100,
            channels: 1,
        };
        queue.push_pcm(&mono, 2, 44100);
        let mut out = [0.0f32; 2];
        assert_eq!(drain_frames(&mut queue, 2, &mut out), 1);
        assert_eq!(out, [0.5, 0.5]);
    }

    /// OPEN DEVIATION: software mixing order/level replaces the exe
    /// DirectSound multi-buffer mix (coverage Music row OPEN; next evidence
    /// step: DirectSound playback-order read or loopback capture). seam: port
    /// mix; OTwo 7.55 identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn key_voice_mixes_over_pending_audio_at_playhead() {
        let mut queue = PcmQueue::default();
        queue.push_pcm(&stereo_pcm(&[10000, -10000, 20000, -20000]), 2, 44100);
        let voice = voice_frames(&stereo_pcm(&[10000, 10000]), 2, 44100);
        queue.mix_at_playhead(&voice);
        let mut out = [0.0f32; 4];
        assert_eq!(drain_frames(&mut queue, 2, &mut out), 2);
        assert!((out[0] - 20000.0 / 32768.0).abs() < 1e-6);
        assert_eq!(queue.consumed_frames, 2);
    }

    /// OPEN DEVIATION: port playhead/clock contract; exe plays the voice on
    /// a DirectSound buffer and the clock source is wall time (ADR-0011). Next
    /// evidence step: loopback capture. seam: port playhead; OTwo 7.55 identity
    /// ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn key_voice_rings_past_tail_without_moving_clock() {
        let mut queue = PcmQueue::default();
        let voice = voice_frames(&mono_pcm(&[16384]), 1, 44100);
        queue.mix_at_playhead(&voice);
        assert_eq!(queue.consumed_frames, 0);
        let mut out = [0.0f32; 1];
        assert_eq!(drain_frames(&mut queue, 1, &mut out), 1);
        assert!((out[0] - 0.5).abs() < 1e-6);
    }

    /// Pull exactly `count` device samples the way the realtime callback
    /// does: BGM and queued one-shots are read together.
    fn pull_samples(queue: &mut PcmQueue, count: usize) -> Vec<f32> {
        (0..count).map(|_| queue.pop_sample()).collect()
    }

    /// Live caller chain (#721 cue + #718 mix):
    /// `main.rs::run_play` → `OnlineSession::attach_initial_audio` →
    /// `SinkChoice::open` → `CpalBackend::set_scene_bgm` → `PcmQueue::start_bgm`;
    /// `ScreenGame::cue_ui_effect` → `AudioBackend::play_key` →
    /// `CpalBackend::play_key` → `PcmQueue::mix_at_playhead`; callback →
    /// `PcmQueue::pop_sample`. No hardware needed for the mixing seam.
    /// OPEN DEVIATION: mixing order/level over continuous BGM is a port
    /// software mix (coverage Music row OPEN; next evidence step: DirectSound
    /// mix capture). seam: port mix; OTwo 7.55 identity
    /// ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn bgm_keeps_its_sample_sequence_while_a_ui_effect_cue_plays() {
        let mut queue = PcmQueue::default();
        let bgm = mono_pcm(&[8192, -8192, 12288, -12288]);
        queue.start_bgm(&bgm, 1, 44_100, true);
        assert_eq!(pull_samples(&mut queue, 2), [0.25, -0.25]);

        let effect = voice_frames(&mono_pcm(&[4096, 4096, 4096, 4096]), 1, 44_100);
        queue.mix_at_playhead(&effect);

        let heard = pull_samples(&mut queue, 4);
        let bgm_under_effect = [12288i16, -12288, 8192, -8192];
        let expected: Vec<f32> = bgm_under_effect
            .iter()
            .zip(&effect)
            .map(|(sample, effect)| f32::from(*sample) / 32768.0 + effect)
            .collect();
        assert_eq!(heard, expected);
        assert_eq!(pull_samples(&mut queue, 2), [0.375, -0.375]);
    }

    /// Live chain: same cue path as the single-effect guard above; two
    /// `ScreenGame::cue_ui_effect` calls land in quick succession.
    /// OPEN DEVIATION: overlapping software voices are a port replacement for
    /// DirectSound buffers (coverage Music row OPEN; next evidence step:
    /// loopback capture). seam: port mix; OTwo 7.55 identity
    /// ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn two_overlapping_ui_effect_cues_mix_over_continuous_bgm() {
        let mut queue = PcmQueue::default();
        queue.start_bgm(&mono_pcm(&[8192, -8192, 12288, -12288]), 1, 44_100, true);
        let first_effect = voice_frames(&mono_pcm(&[4096; 6]), 1, 44_100);
        queue.mix_at_playhead(&first_effect);
        assert_eq!(pull_samples(&mut queue, 1), [0.375]);

        let second_effect = voice_frames(&mono_pcm(&[-2048; 4]), 1, 44_100);
        queue.mix_at_playhead(&second_effect);

        let heard = pull_samples(&mut queue, 5);
        let bgm_samples = [-8192i16, 12288, -12288, 8192, -8192];
        let expected: Vec<f32> = bgm_samples
            .iter()
            .zip(&first_effect[1..])
            .enumerate()
            .map(|(index, (sample, first))| {
                let second = second_effect.get(index).copied().unwrap_or(0.0);
                f32::from(*sample) / 32768.0 + first + second
            })
            .collect();
        assert_eq!(heard, expected);
        assert_eq!(pull_samples(&mut queue, 1), [0.375]);
    }

    /// Exe selector loop flag bit 0x10 is latched in `FUN_0054bc50` and the
    /// worker decodes/plays a loop accordingly (`FUN_0054bd60`, fresh batch ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    /// Seam: port queue wrap timing.
    #[test]
    fn looping_bgm_repeats_until_replaced() {
        let mut queue = PcmQueue::default();
        queue.start_bgm(&mono_pcm(&[16384, -16384]), 1, 44100, true);
        let mut out = [0.0f32; 6];
        for slot in &mut out {
            *slot = queue.pop_sample();
        }
        assert_eq!(out, [0.5, -0.5, 0.5, -0.5, 0.5, -0.5]);
        assert!(queue.has_bgm());
        queue.stop_bgm();
        assert_eq!(queue.pop_sample(), 0.0);
    }

    /// seam: backend half of Playing exit. Exe teardown `FUN_004d9070` frees
    /// chart samples/volumes through `FUN_0056ff50` and stops scene BGM and
    /// one-shots through `FUN_0048a190` (`FUN_00551850(1)` + `FUN_00551ae0`;
    /// fresh batch ev_9bb9528191b0391234fc9c4f954deba06f59830735dae32c735105fc174127b9).
    /// The port splits it: `clear_one_shots` drops chart voices while the
    /// shell separately calls `set_scene_bgm(None)`.
    #[test]
    fn playing_exit_clears_queued_song_voices_but_keeps_the_scene_bgm() {
        let mut queue = PcmQueue::default();
        queue.start_bgm(&mono_pcm(&[16384, -16384]), 1, 44_100, true);
        queue.push_pcm(&mono_pcm(&[8192; 16]), 1, 44_100);
        queue.mark_frame_consumed();
        let before = queue.consumed_frames;

        queue.clear_one_shots();

        assert_eq!(
            queue.pending_samples(),
            0,
            "no chart tail rings into Result"
        );
        assert!(queue.has_bgm(), "the scene channel keeps its own cue seam");
        assert_eq!(queue.pop_sample(), 0.5, "the BGM voice is untouched");
        assert_eq!(queue.consumed_frames, before, "the clock does not move");
    }

    /// Exe loop bit clear (selector `FUN_0054bc50` sets bit 0x10 only for a
    /// nonzero loop argument) leaves the worker one-shot (ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    /// Seam: port queue timing.
    #[test]
    fn once_bgm_plays_the_track_once_then_stops() {
        let mut queue = PcmQueue::default();
        queue.start_bgm(&mono_pcm(&[16384]), 1, 44100, false);
        assert_eq!(queue.pop_sample(), 0.5);
        assert!(!queue.has_bgm());
        assert_eq!(queue.pop_sample(), 0.0);
    }

    /// Exe selector worker `FUN_0054bd60` stops the active buffer before
    /// starting the new slot (fresh batch ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    /// Seam: port queue slot replacement.
    #[test]
    fn new_bgm_selection_replaces_the_looping_voice() {
        let mut queue = PcmQueue::default();
        queue.start_bgm(&mono_pcm(&[16384]), 1, 44100, true);
        queue.start_bgm(&mono_pcm(&[-16384]), 1, 44100, true);
        assert_eq!(queue.pop_sample(), -0.5);
        assert_eq!(queue.pop_sample(), -0.5);
    }

    /// OPEN DEVIATION: software layering of queue over BGM replaces the
    /// DirectSound mix (coverage Music row OPEN; next evidence step: DirectSound
    /// mix read or loopback capture). seam: port mix; OTwo 7.55 identity
    /// ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn queued_audio_layers_over_the_bgm_voice() {
        let mut queue = PcmQueue::default();
        queue.push_pcm(&mono_pcm(&[8192]), 1, 44100);
        queue.start_bgm(&mono_pcm(&[16384]), 1, 44100, true);
        assert_eq!(queue.pop_sample(), 0.75);
        assert_eq!(queue.pop_sample(), 0.5);
    }

    /// Exe worker `FUN_0054bd60` skips decode/play when the selected slot
    /// pointer is null or decoding yields no length (fresh batch ev
    /// ev_c9c1212bd5385ac4e85abea0227013169b77da4fe3e784b3aa1fd60b69e4ab04).
    /// Seam: port queue empty-voice guard.
    #[test]
    fn empty_bgm_starts_no_voice() {
        let mut queue = PcmQueue::default();
        let empty = PcmSamples {
            samples: vec![],
            sample_rate: 44100,
            channels: 1,
        };
        queue.start_bgm(&empty, 1, 44100, true);
        assert!(!queue.has_bgm());
    }

    /// seam: port silent sink counts struck frames; no exe counterpart
    /// (ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8).
    #[test]
    fn null_backend_key_hit_counts_frames_like_struck_note() {
        let mut backend = NullBackend::new();
        let pcm = PcmSamples {
            samples: vec![0i16; 100],
            sample_rate: 44100,
            channels: 2,
        };
        backend.play_key(&pcm, 1.0).unwrap();
        assert_eq!(backend.samples_played(), 50);
        assert_eq!(backend.pending_frames(), 0);
    }

    /// seam: port `AudioBackend::play_key` silent-gain guard (`gain <= 0` is a
    /// no-op). The exe cue volume formula `(100 - vol*step/255*6.25)*-30`
    /// floors at -3000 hundredths dB and is never zero (`FUN_00551b20`, ev
    /// ev_450ebdd88e0048f5ccfa2e17547fe44d4689580e0c2d35a61792544a8ddab86c).
    #[test]
    fn null_backend_silent_key_gain_leaves_clock_untouched() {
        let mut backend = NullBackend::new();
        let pcm = PcmSamples {
            samples: vec![1000i16; 100],
            sample_rate: 44100,
            channels: 2,
        };
        backend.play_key(&pcm, 0.0).unwrap();
        assert_eq!(backend.samples_played(), 0);
    }

    /// OPEN DEVIATION: `PcmQueue` depth is port mixer bookkeeping; exe
    /// DirectSound buffer sizing/order is OPEN (coverage Music row; next
    /// evidence step: DirectSound district REA plus capture). seam: port
    /// queue; OTwo 7.55 identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn mixer_voice_conversion_matches_live_queue_depth() {
        let pcm = stereo_pcm(&[16384, -16384, 16384, -16384]);
        let mut queue = PcmQueue::default();
        queue.push_pcm(&pcm, 2, 44100);
        assert_eq!(queue.pending_samples(), 4);
    }

    fn mono_pcm(values: &[i16]) -> PcmSamples {
        PcmSamples {
            samples: values.to_vec(),
            sample_rate: 44100,
            channels: 1,
        }
    }

    /// OPEN DEVIATION: `SongMixer` per-voice linear gain is the port offline
    /// mixer; exe sets DirectSound buffer volume in hundredths dB
    /// (`FUN_00551b20`, ev
    /// ev_450ebdd88e0048f5ccfa2e17547fe44d4689580e0c2d35a61792544a8ddab86c`)
    /// and the device mix order is OPEN (coverage Music row). Next evidence
    /// step: DirectSound mix dossier or capture.
    #[test]
    fn mixer_applies_per_note_gain() {
        let mut mixer = SongMixer::new(44100, 1);
        mixer.add_voice(&mono_pcm(&[10000, 10000]), 1.0, 0);
        mixer.add_voice(&mono_pcm(&[10000, 10000]), 0.5, 0);
        let mixed = mixer.mix();
        assert_eq!(mixed.samples.len(), 2);
        assert!((mixed.samples[0] - 15000).abs() <= 2);
        assert!((mixed.samples[1] - 15000).abs() <= 2);
    }

    /// Exe pin: `FUN_00551b20` (VA `0x551b20`, file `0x151b20`) computes the
    /// pan value `(100 - step*12.5)*-30` and passes it to the voice `SetPan`
    /// slot `+0x40` (`FUN_0054cd20`, file `0x14cd20`); assembly ev
    /// ev_450ebdd88e0048f5ccfa2e17547fe44d4689580e0c2d35a61792544a8ddab86c,
    /// `FUN_0054cd20` batch ev
    /// ev_1a64540e5a665e4a68193e0dcdafe547d703f45a0cac015fa23c815de866336e.
    /// The attenuation law is the DirectSound `SetPan` contract (hundredths of
    /// a decibel, one channel full, other by |pan|).
    #[test]
    fn pan_channel_gains_follow_the_directsound_hundredths_law() {
        assert_eq!(pan_channel_gains(0), (1.0, 1.0), "center leaves both full");
        let attenuated = 10f32.powf(-2625.0 / 2000.0);
        assert_eq!(pan_channel_gains(-2625), (1.0, attenuated));
        assert_eq!(pan_channel_gains(2625), (attenuated, 1.0));
        assert_eq!(pan_channel_gains(DS_PAN_LEFT), (1.0, 1e-5));
        assert_eq!(pan_channel_gains(DS_PAN_RIGHT), (1e-5, 1.0));
        assert_eq!(
            pan_channel_gains(-99_999),
            (1.0, 1e-5),
            "out-of-range pans clamp to the DirectSound extremes"
        );
        assert_eq!(pan_channel_gains(99_999), (1e-5, 1.0));
    }

    /// Seam: `voice_frames_panned` is the conversion `CpalBackend::
    /// play_key_panned` mixes at the playhead (live chain:
    /// `ScreenGame::pump_sounds` -> `play_key_panned` -> queue mix).
    /// File `0x151b20` pan term ev
    /// ev_450ebdd88e0048f5ccfa2e17547fe44d4689580e0c2d35a61792544a8ddab86c;
    /// pan setter `FUN_0054cd20` ev
    /// ev_1a64540e5a665e4a68193e0dcdafe547d703f45a0cac015fa23c815de866336e.
    #[test]
    fn panned_voice_frames_attenuate_only_the_opposite_channel() {
        let mono = mono_pcm(&[16384]);
        let left = voice_frames_panned(&mono, 2, 44_100, DS_PAN_LEFT);
        assert_eq!(left, vec![0.5, 0.5e-5], "full left keeps only the left");
        let right = voice_frames_panned(&mono, 2, 44_100, DS_PAN_RIGHT);
        assert_eq!(right, vec![0.5e-5, 0.5], "full right keeps only the right");
        let centered = voice_frames_panned(&mono, 2, 44_100, 0);
        assert_eq!(centered, vec![0.5, 0.5]);
        let mono_out = voice_frames_panned(&mono, 1, 44_100, DS_PAN_LEFT);
        assert_eq!(mono_out, vec![0.5], "a mono device cannot pan");
    }

    /// OPEN DEVIATION: `SongMixer::add_voice_panned` is the offline twin of
    /// the live panned mix; the pan law is pinned (`FUN_00551b20`, ev
    /// ev_450ebdd88e0048f5ccfa2e17547fe44d4689580e0c2d35a61792544a8ddab86c) but
    /// the mixer itself replaces the DirectSound mix (coverage Music row OPEN;
    /// next evidence step: DirectSound dossier or capture).
    #[test]
    fn mixer_panned_voice_attenuates_only_the_opposite_channel() {
        let mut mixer = SongMixer::new(44_100, 2);
        mixer.add_voice_panned(&mono_pcm(&[10000]), 1.0, 0, -2625);
        let mixed = mixer.mix();
        let expected_right = 10000.0 * 10f32.powf(-2625.0 / 2000.0);
        assert!(
            (mixed.samples[0] - 10000).abs() <= 2,
            "left stays full: {:?}",
            mixed.samples
        );
        assert!(
            (f32::from(mixed.samples[1]) - expected_right).abs() <= 2.0,
            "right carries the -2625 hundredths attenuation: {:?}",
            mixed.samples
        );
    }

    /// Seam: the default `play_key_panned` routes gain-only sinks
    /// through `play_key`, so clock counting matches a centered cue.
    /// Live chain: `ScreenGame::pump_sounds` -> backend seam. Exe pan value
    /// pass through `FUN_00551b20`/`FUN_0054cd20` (ev
    /// ev_450ebdd88e0048f5ccfa2e17547fe44d4689580e0c2d35a61792544a8ddab86c).
    #[test]
    fn null_backend_panned_key_counts_frames_like_play_key() {
        let mut backend = NullBackend::new();
        let pcm = PcmSamples {
            samples: vec![1000i16; 100],
            sample_rate: 44_100,
            channels: 2,
        };
        backend.play_key_panned(&pcm, 1.0, -2625).unwrap();
        assert_eq!(backend.samples_played(), 50);
        backend.play_key_panned(&pcm, 0.0, 2625).unwrap();
        assert_eq!(backend.samples_played(), 50, "silent gain stays a no-op");
    }

    /// OPEN DEVIATION: `SongMixer` output clamp replaces DirectSound device
    /// mixing (coverage Music row OPEN; next evidence step: DirectSound
    /// dossier or capture). seam: port mixer; OTwo 7.55 identity
    /// ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn mixer_clamps_instead_of_wrapping() {
        let mut mixer = SongMixer::new(44100, 1);
        mixer.add_voice(&mono_pcm(&[30000]), 1.0, 0);
        mixer.add_voice(&mono_pcm(&[30000]), 1.0, 0);
        let mixed = mixer.mix();
        assert_eq!(mixed.samples, vec![32767]);
    }

    /// OPEN DEVIATION: `SongMixer` late-voice frame offset is port offline
    /// mixing; exe DirectSound buffer schedule is OPEN (coverage Music row;
    /// next evidence step: DirectSound dossier). seam: port mixer; OTwo 7.55
    /// identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn mixer_offsets_late_voices_with_silence() {
        let mut mixer = SongMixer::new(44100, 1);
        mixer.add_voice(&mono_pcm(&[10000]), 1.0, 0);
        mixer.add_voice(&mono_pcm(&[20000]), 1.0, 2);
        let mixed = mixer.mix();
        assert_eq!(mixed.samples.len(), 3);
        assert!((mixed.samples[0] - 10000).abs() <= 2);
        assert_eq!(mixed.samples[1], 0);
        assert!((mixed.samples[2] - 20000).abs() <= 2);
    }

    /// OPEN DEVIATION: `SongMixer` gain filtering is port offline mixing
    /// (coverage Music row OPEN; next evidence step: DirectSound dossier). seam:
    /// port mixer; OTwo 7.55 identity
    /// ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn mixer_ignores_silent_and_negative_gains() {
        let mut mixer = SongMixer::new(44100, 1);
        mixer.add_voice(&mono_pcm(&[10000]), 0.0, 0);
        mixer.add_voice(&mono_pcm(&[10000]), -1.0, 0);
        assert_eq!(mixer.song_frames(), 0);
        assert!(mixer.mix().samples.is_empty());
    }

    /// OPEN DEVIATION (ADR-0011): the exe song clock is wall time from
    /// `timeGetTime` (`FUN_00575d70`), and the port sample counter is kept only
    /// as an audio probe. Do not claim song-time parity from this conversion;
    /// next evidence step: device-drift loopback capture. seam: probe;
    /// OTwo 7.55 identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn song_position_converts_frames_to_ms() {
        assert_eq!(song_position_ms(44100, 44100), 1000);
        assert_eq!(song_position_ms(0, 44100), 0);
        assert_eq!(song_position_ms(22050, 0), 0);
    }

    /// OPEN DEVIATION (ADR-0011): audio-time clock and drift stay as an
    /// audio-only probe; live song time is wall clock. Next evidence step:
    /// loopback timing on the sample clock under Wine. seam: probe; OTwo 7.55
    /// identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn song_clock_tracks_audio_time_and_drift() {
        let clock = SongClock::new(44100, 44100);
        assert_eq!(clock.position_ms(88200), 1000);
        assert_eq!(clock.position_ms(0), 0);
        assert_eq!(clock.drift_ms(88200, 900), 100);
        assert_eq!(clock.drift_ms(88200, 1100), -100);
    }

    /// OPEN DEVIATION: port probe accounting; the device-base latency number
    /// is OPEN until the loopback rig fills it (`docs/parity/coverage/playing.md`
    /// Music row). Next evidence step: loopback timing under Wine. seam: probe;
    /// OTwo 7.55 identity ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn latency_probe_reports_pending_and_total() {
        let probe = LatencyProbe::new(44100, 4410, 4410);
        assert_eq!(probe.pending_ms(), 100);
        assert_eq!(probe.total_ms(), 200);
        assert_eq!(LatencyProbe::new(0, 999, 999).total_ms(), 0);
    }

    /// Synthetic-clock backend for the latency probe: queued frames
    /// drain exactly when the test calls `drain`, so the probe reads a
    /// fully deterministic depth. Stands in for a device callback.
    #[derive(Debug, Default)]
    struct SyntheticClockBackend {
        queued_frames: u64,
        sample_rate: u32,
    }

    impl AudioBackend for SyntheticClockBackend {
        fn play_pcm(&mut self, pcm: &PcmSamples) -> Result<(), AudioError> {
            self.queued_frames += pcm.samples.len() as u64 / u64::from(pcm.channels.max(1));
            if self.sample_rate == 0 {
                self.sample_rate = pcm.sample_rate;
            }
            Ok(())
        }

        fn samples_played(&self) -> u64 {
            0
        }

        fn sample_rate(&self) -> u32 {
            self.sample_rate
        }

        fn pending_frames(&self) -> u64 {
            self.queued_frames
        }
    }

    impl SyntheticClockBackend {
        fn drain(&mut self, frames: u64) {
            self.queued_frames = self.queued_frames.saturating_sub(frames);
        }
    }

    /// OPEN DEVIATION: synthetic-clock probe shape; the device-number arm is
    /// OPEN (coverage Music row; next evidence step: loopback re-sync capture).
    /// seam: probe; OTwo 7.55 identity
    /// ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn probe_measures_queued_depth_on_a_synthetic_clock() {
        let mut clock = SyntheticClockBackend::default();
        let marker = mono_pcm(&[0i16; 4410]); // 100 ms at 44.1 kHz
        let probe = measure_output_latency(&mut clock, &marker, 2205);
        assert_eq!(probe.pending_ms(), 100);
        assert_eq!(probe.total_ms(), 150);
        clock.drain(4410);
        let drained = measure_output_latency(&mut clock, &marker, 2205);
        assert_eq!(drained.pending_ms(), 100);
        assert_eq!(drained.total_ms(), 150);
    }

    /// OPEN DEVIATION: probe accounting on a synthetic clock (claim C40 /
    /// B51); the milestone-3 budget number hangs on #76 and the device-number
    /// arm is OPEN. Next evidence step: loopback timing on the sample clock
    /// under Wine fills `device_latency_frames`; exe identity ev
    /// ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8.
    #[test]
    fn latency_probe_guard_records_measurement_for_budget_gate() {
        let mut clock = SyntheticClockBackend::default();
        let marker = mono_pcm(&[0i16; 8820]); // 200 ms at 44.1 kHz
        let probe = measure_output_latency(&mut clock, &marker, 0);
        assert_eq!(probe.pending_ms(), 200);
        // Device base unknown (cpal exposes none): the total equals the
        // queue half until the loopback rig pins the device number.
        assert_eq!(probe.total_ms(), 200);
    }
}
