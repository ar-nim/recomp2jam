//! Replay the one real Memoryer session recorded in `docs/captures/`.
//!
//! The recording holds a hash for every body and the actual bytes only
//! for bodies of at most 16 bytes. This module is test-only: it drives
//! the same `o2jam-net` codecs that `OnlineSession::poll_wire_at` reaches
//! from `main.rs::run_online`, so a real body width cannot drift past a
//! scripted fake again. Long bodies get a length probe built from the
//! codec's own field widths; their bytes stay out of the repo.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use o2jam_net::message::{
    ExitPlayingAnswer, KeyModeDescriptorChanged, MemberStateChanged, MusicLoaded, StartGameAnswer,
    WireMessage,
};
use o2jam_net::play::{MusicListAnswer, RoomArenaEcho};
use o2jam_net::relay::{decode_premium_time_rows, PREMIUM_TIME_ROW_LEN};
use o2jam_net::wallet::SyncCashPointResponse;
use o2jam_net::{
    ChannelLoginResponse, CharacterInfo, CreateRoomResponse, GameStatsUpdate, RoomList,
    RoomRemoved, ScoreCompleted, ScoreSubmission, WaitingMusicChanged, HEADER_LEN,
};
use serde::Deserialize;

const NO_CODEC_OPCODES: [u16; 0] = [];
const EXPECTED_SHORT_DECODES: usize = 144;
const EXPECTED_LENGTH_PROBES: usize = 13;
const EXPECTED_FINDINGS: usize = 0;

#[derive(Debug, Clone, Deserialize)]
struct CapturedFrame {
    n: usize,
    id: u16,
    direction: String,
    declared_length: usize,
    body_sha256: String,
    body_hex: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Recording {
    frame_count: usize,
    frames: Vec<CapturedFrame>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CodecVerdict {
    Decoded,
    LengthProbe,
    Finding,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct ReplayReport {
    decoded: usize,
    probed: usize,
    findings: Vec<String>,
    lengths: BTreeMap<u16, BTreeSet<usize>>,
}

#[derive(Debug, Clone)]
struct ReplayError(String);

impl std::fmt::Display for ReplayError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ReplayError {}

fn frame_error(frame: &CapturedFrame, reason: impl std::fmt::Display) -> ReplayError {
    ReplayError(format!(
        "frame {} opcode {} direction {}: {reason}",
        frame.n, frame.id, frame.direction
    ))
}

fn recording_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/captures/session-replay-1187.json")
}

fn load_recording() -> Recording {
    let text = std::fs::read_to_string(recording_path())
        .expect("committed session recording must be readable");
    serde_json::from_str(&text).expect("committed session recording must parse")
}

fn hex_bytes(frame: &CapturedFrame, hex: &str) -> Result<Vec<u8>, ReplayError> {
    if !hex.len().is_multiple_of(2) {
        return Err(frame_error(frame, "body hex has an odd number of digits"));
    }
    hex.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let text = std::str::from_utf8(pair).map_err(|source| frame_error(frame, source))?;
            u8::from_str_radix(text, 16).map_err(|source| frame_error(frame, source))
        })
        .collect()
}

fn assert_sha256_shape(frame: &CapturedFrame) -> Result<(), ReplayError> {
    let is_hash = frame.body_sha256.len() == 64
        && frame
            .body_sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit());
    if is_hash {
        Ok(())
    } else {
        Err(frame_error(frame, "body sha256 is not 64 hex digits"))
    }
}

fn body_len(frame: &CapturedFrame) -> Result<usize, ReplayError> {
    frame
        .declared_length
        .checked_sub(HEADER_LEN)
        .ok_or_else(|| frame_error(frame, "declared length is shorter than the frame header"))
}

fn assert_width(frame: &CapturedFrame, expected: usize) -> Result<(), ReplayError> {
    let actual = body_len(frame)?;
    if actual == expected {
        Ok(())
    } else {
        Err(frame_error(
            frame,
            format!("expected {expected}-byte body, got {actual}"),
        ))
    }
}

fn replay_recording(recording: &Recording) -> Result<ReplayReport, ReplayError> {
    if recording.frame_count != recording.frames.len() {
        return Err(ReplayError(format!(
            "header says {} frames, table has {}",
            recording.frame_count,
            recording.frames.len()
        )));
    }
    let mut report = ReplayReport::default();
    for frame in &recording.frames {
        assert_sha256_shape(frame)?;
    }
    for frame in recording
        .frames
        .iter()
        .filter(|frame| frame.direction == "s2c")
    {
        let body_length = body_len(frame)?;
        report
            .lengths
            .entry(frame.id)
            .or_default()
            .insert(body_length);
        let verdict = match &frame.body_hex {
            Some(body_hex) => decode_short_frame(frame, &hex_bytes(frame, body_hex)?)?,
            None => probe_long_frame(frame, body_len(frame)?)?,
        };
        match verdict {
            CodecVerdict::Decoded => report.decoded += 1,
            CodecVerdict::LengthProbe => report.probed += 1,
            CodecVerdict::Finding => report.findings.push(format!(
                "FINDING frame {} opcode {}: no codec; session reads the body by hand",
                frame.n, frame.id
            )),
        }
    }
    Ok(report)
}

fn decode_short_frame(frame: &CapturedFrame, body: &[u8]) -> Result<CodecVerdict, ReplayError> {
    if NO_CODEC_OPCODES.contains(&frame.id) {
        return decode_no_codec_frame(frame, body);
    }
    match frame.id {
        1005 => decode_channel_login(frame, body),
        2006 => decode_create_room(frame, body),
        2007 => decode_room_removed(frame, body),
        4001 => decode_music_change(frame, body),
        4003 => decode_arena_echo(frame, body),
        4011 => decode_start_answer(frame, body),
        4013 => decode_music_loaded(frame, body),
        4015 => decode_stats_echo(frame, body),
        4017 => decode_score_submission(frame, body),
        4022 => decode_exit_playing_answer(frame, body),
        4026 => decode_member_state(frame, body),
        5029 => decode_wallet_answer(frame, body),
        other => Err(frame_error(
            frame,
            format!("no codec for short frame {other}"),
        )),
    }
}

fn decode_no_codec_frame(frame: &CapturedFrame, body: &[u8]) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 13)?;
    let is_seat = matches!(body.first(), Some(seat) if usize::from(*seat) < 8);
    if !is_seat {
        return Err(frame_error(
            frame,
            "leave answer has no member byte below eight",
        ));
    }
    Ok(CodecVerdict::Finding)
}

fn decode_channel_login(frame: &CapturedFrame, body: &[u8]) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 8)?;
    let answer =
        ChannelLoginResponse::decode_body(body).map_err(|source| frame_error(frame, source))?;
    assert_eq!(answer.result_code, 0, "channel login must succeed");
    assert_eq!(answer.restricted, Some(false), "restriction flag is zero");
    Ok(CodecVerdict::Decoded)
}

fn decode_create_room(frame: &CapturedFrame, body: &[u8]) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 14)?;
    let answer =
        CreateRoomResponse::decode_body(body).map_err(|source| frame_error(frame, source))?;
    assert_eq!(answer.result.as_i32(), 0, "room creation must succeed");
    assert!(answer.info.is_some(), "success carries the room slot");
    Ok(CodecVerdict::Decoded)
}

fn decode_room_removed(frame: &CapturedFrame, body: &[u8]) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 4)?;
    let notice = RoomRemoved::decode_body(body).map_err(|source| frame_error(frame, source))?;
    assert_eq!(notice.number, 0, "BACK disbands room zero");
    Ok(CodecVerdict::Decoded)
}

fn decode_music_change(frame: &CapturedFrame, body: &[u8]) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 4)?;
    let change =
        WaitingMusicChanged::decode_body(body).map_err(|source| frame_error(frame, source))?;
    assert_eq!(change.music_id, 103, "host picked o2ma103");
    assert_eq!(change.difficulty, 2, "host picked Hard");
    assert_eq!(change.speed, 1, "host picked X10");
    Ok(CodecVerdict::Decoded)
}

fn decode_arena_echo(frame: &CapturedFrame, body: &[u8]) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 4)?;
    let echo = RoomArenaEcho::decode_body(body).map_err(|source| frame_error(frame, source))?;
    const FIRST_ARENA_WORD: i32 = i32::from_le_bytes([0x05, 0x00, 0x00, 0x80]);
    assert!(
        echo.arena == FIRST_ARENA_WORD || echo.arena == 0,
        "arena echo is the pinned room word or zero"
    );
    Ok(CodecVerdict::Decoded)
}

fn decode_start_answer(frame: &CapturedFrame, body: &[u8]) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 8)?;
    let answer = StartGameAnswer::decode_body(body).map_err(|source| frame_error(frame, source))?;
    assert_eq!(answer.result, 0, "both START answers carried the seed");
    Ok(CodecVerdict::Decoded)
}

fn decode_music_loaded(frame: &CapturedFrame, body: &[u8]) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 2)?;
    let loaded = MusicLoaded::decode_body(body).map_err(|source| frame_error(frame, source))?;
    assert!(
        loaded.member_id < 8,
        "loaded seat is in the eight-seat table"
    );
    assert_eq!(loaded.state, 1, "loaded state byte is one on the live wire");
    Ok(CodecVerdict::Decoded)
}

fn decode_stats_echo(frame: &CapturedFrame, body: &[u8]) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 13)?;
    let stats = GameStatsUpdate::decode_body(body).map_err(|source| frame_error(frame, source))?;
    assert!(stats.kind().is_some(), "kind word is Life or Jam");
    assert_eq!(stats.ranks.len(), 8, "rank tail has eight bytes");
    Ok(CodecVerdict::Decoded)
}

fn decode_score_submission(
    frame: &CapturedFrame,
    body: &[u8],
) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 1)?;
    let tally = ScoreSubmission::decode_body(body).map_err(|source| frame_error(frame, source))?;
    assert_eq!(tally.member_id, 0, "solo tally names seat zero");
    Ok(CodecVerdict::Decoded)
}

fn decode_exit_playing_answer(
    frame: &CapturedFrame,
    body: &[u8],
) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 13)?;
    let answer =
        ExitPlayingAnswer::decode_body(body).map_err(|source| frame_error(frame, source))?;
    assert!(
        usize::from(answer.member_id) < 8,
        "leave answer names a seat"
    );
    Ok(CodecVerdict::Decoded)
}

fn decode_member_state(frame: &CapturedFrame, body: &[u8]) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 3)?;
    let state =
        MemberStateChanged::decode_body(body).map_err(|source| frame_error(frame, source))?;
    assert_eq!(state.member_id, 0, "state change names seat zero");
    Ok(CodecVerdict::Decoded)
}

fn decode_wallet_answer(frame: &CapturedFrame, body: &[u8]) -> Result<CodecVerdict, ReplayError> {
    assert_width(frame, 8)?;
    let wallet =
        SyncCashPointResponse::decode_body(body).map_err(|source| frame_error(frame, source))?;
    assert_eq!(wallet.gem, 0x3cad, "live gem word is 15533");
    assert_eq!(wallet.cash_point, 0, "cash-point word is zero");
    Ok(CodecVerdict::Decoded)
}

fn probe_long_frame(frame: &CapturedFrame, body_len: usize) -> Result<CodecVerdict, ReplayError> {
    match frame.id {
        1001 => {
            let response = o2jam_net::AuthResponse {
                result_code: 0,
                tail: vec![0; body_len - 4],
            };
            decode_probe(frame, &response.encode_body(), body_len)?;
        }
        1003 => {
            let count = (body_len - 4) / 13;
            let mut body = (count as i32).to_le_bytes().to_vec();
            body.resize(body_len, 0);
            decode_probe(frame, &body, body_len)?;
        }
        2001 => {
            let mut character = CharacterInfo::default();
            let empty_len = character.encode_body().len();
            let padding = body_len.checked_sub(empty_len).ok_or_else(|| {
                frame_error(frame, "character body is shorter than the codec minimum")
            })?;
            character.nickname = "a".repeat(padding);
            decode_probe(frame, &character.encode_body(), body_len)?;
        }
        2003 => decode_probe(frame, &room_list_probe_body(frame, body_len)?, body_len)?,
        2011 => decode_probe(frame, &user_list_probe_body(frame, body_len)?, body_len)?,
        2026 => decode_probe(frame, &rows_probe_body(body_len, 7)?, body_len)?,
        3001 => decode_probe(frame, &descriptor_probe_body(body_len)?, body_len)?,
        4018 => decode_probe(frame, &score_completed_probe_body(body_len)?, body_len)?,
        4031 => decode_probe(frame, &rows_probe_body(body_len, 8)?, body_len)?,
        other => {
            return Err(frame_error(
                frame,
                format!("no length probe for opcode {other}"),
            ))
        }
    }
    Ok(CodecVerdict::LengthProbe)
}

fn decode_probe(
    frame: &CapturedFrame,
    probe_body: &[u8],
    expected_len: usize,
) -> Result<(), ReplayError> {
    if probe_body.len() != expected_len {
        return Err(frame_error(
            frame,
            format!(
                "probe built {} bytes, expected {expected_len}",
                probe_body.len()
            ),
        ));
    }
    match frame.id {
        1001 => {
            o2jam_net::AuthResponse::decode_body(probe_body).map_err(|e| frame_error(frame, e))?;
        }
        1003 => {
            o2jam_net::ChannelList::decode_body(probe_body).map_err(|e| frame_error(frame, e))?;
        }
        2001 => {
            CharacterInfo::decode_body(probe_body).map_err(|e| frame_error(frame, e))?;
        }
        2003 => {
            RoomList::decode_body(probe_body).map_err(|e| frame_error(frame, e))?;
        }
        2011 => {
            o2jam_net::message::RoomUserList::decode_body(probe_body)
                .map_err(|e| frame_error(frame, e))?;
        }
        2026 => {
            let rows = decode_premium_time_rows(probe_body).map_err(|e| frame_error(frame, e))?;
            assert_eq!(rows.len(), (body_len(frame)? - 4) / PREMIUM_TIME_ROW_LEN);
        }
        3001 => {
            KeyModeDescriptorChanged::decode_body(probe_body).map_err(|e| frame_error(frame, e))?;
        }
        4018 => {
            let answer =
                ScoreCompleted::decode_body(probe_body).map_err(|e| frame_error(frame, e))?;
            assert_eq!(
                answer.scores.len(),
                (body_len(frame)? - 5) / 45,
                "every active member<8 probe row decodes one score entry"
            );
        }
        4031 => {
            let answer =
                MusicListAnswer::decode_body(probe_body).map_err(|e| frame_error(frame, e))?;
            assert_eq!(answer.entries.len(), (body_len(frame)? - 3) / 8);
        }
        other => {
            return Err(frame_error(
                frame,
                format!("no probe decoder for opcode {other}"),
            ))
        }
    }
    Ok(())
}

fn room_list_probe_body(frame: &CapturedFrame, body_len: usize) -> Result<Vec<u8>, ReplayError> {
    const EMPTY_ROW_LEN: usize = 24;
    let rows = body_len
        .checked_sub(4)
        .ok_or_else(|| frame_error(frame, "room-list body has no count word"))?
        / EMPTY_ROW_LEN;
    if rows == 0 {
        return Err(frame_error(frame, "room-list body holds no rows"));
    }
    let title_padding = body_len - 4 - rows * EMPTY_ROW_LEN;
    if title_padding >= o2jam_net::ROOM_TITLE_LEN {
        return Err(frame_error(
            frame,
            "room title padding exceeds the wire cap",
        ));
    }
    let mut body = (rows as i32).to_le_bytes().to_vec();
    for index in 0..rows {
        body.extend_from_slice(&0i32.to_le_bytes());
        body.push(0);
        if index == 0 {
            body.extend(std::iter::repeat_n(b'a', title_padding));
        }
        body.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    }
    Ok(body)
}

fn user_list_probe_body(frame: &CapturedFrame, body_len: usize) -> Result<Vec<u8>, ReplayError> {
    let username_len = body_len
        .checked_sub(14)
        .ok_or_else(|| frame_error(frame, "user-list body is shorter than one counted row"))?;
    let mut body = 1i32.to_le_bytes().to_vec();
    body.extend_from_slice(&0i32.to_le_bytes());
    body.extend(std::iter::repeat_n(b'a', username_len));
    body.extend_from_slice(&[0, 0]);
    body.extend_from_slice(&0i32.to_le_bytes());
    Ok(body)
}

fn rows_probe_body(body_len: usize, row_len: usize) -> Result<Vec<u8>, ReplayError> {
    let has_trailing_flag = row_len == 8;
    let prefix = if has_trailing_flag { 2 } else { 4 };
    let payload_len = body_len - usize::from(has_trailing_flag);
    let count = (payload_len - prefix) / row_len;
    let mut body = if has_trailing_flag {
        (count as i16).to_le_bytes().to_vec()
    } else {
        (count as u32).to_le_bytes().to_vec()
    };
    body.resize(payload_len, 0);
    if has_trailing_flag {
        body.push(0);
    }
    Ok(body)
}

fn descriptor_probe_body(body_len: usize) -> Result<Vec<u8>, ReplayError> {
    let mut body = vec![b'a'; body_len - 9];
    body.extend_from_slice(&[0, 0]);
    body.extend_from_slice(&[0; 5]);
    body.extend_from_slice(&0u16.to_le_bytes());
    Ok(body)
}

/// Build a 4018 probe whose rows all carry the 40-byte record the exe
/// reads on active rows: `0x55fbe0` (ev
/// `ev_57df9d4ff033ab262e064545f7c74767b4bf8b3d9532a121fc385d449b0c2eb0`)
/// reads i32 count + u8 master then per row u8 member + i32 value, and
/// reads the 40-byte record (`FUN_005411a0`, ev
/// `ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`)
/// when `member < 8 && value == 1` or `member >= 8`. Zero `value` rows
/// would be 5-byte bare heads (`5 + count*5`), leaving trailing bytes.
fn score_completed_probe_body(body_len: usize) -> Result<Vec<u8>, ReplayError> {
    const HEAD_LEN: usize = 5;
    const ROW_LEN: usize = 45;
    if body_len < HEAD_LEN {
        return Err(ReplayError(format!(
            "4018 probe body shorter than {HEAD_LEN}-byte head: {body_len}"
        )));
    }
    let count = (body_len - HEAD_LEN) / ROW_LEN;
    let mut body = vec![0u8; HEAD_LEN + count * ROW_LEN];
    body[0..4].copy_from_slice(&(count as i32).to_le_bytes());
    body[4] = 0;
    for row in 0..count {
        let row_at = HEAD_LEN + row * ROW_LEN;
        body[row_at] = 0;
        body[row_at + 1..row_at + 5].copy_from_slice(&1i32.to_le_bytes());
    }
    Ok(body)
}

fn with_recording<F>(_test_name: &str, check: F)
where
    F: FnOnce(Recording),
{
    check(load_recording());
}

/// WRONG TEST
/// seam: committed capture fixture `docs/captures/session-replay-1187.json`
/// (tracked in git; NOT machine-local scratch) replayed through shipped
/// `o2jam-net` codecs. Short bodies are actual bytes (<= 16 B); long
/// bodies are length probes built from codec field widths — they verify
/// codec width self-consistency, not captured byte values. Widths
/// cross-checked to exe 4018 `FUN_0055fbe0` (`ev_57df9d4ff033ab262e064545f7c74767b4bf8b3d9532a121fc385d449b0c2eb0`)
/// and 40-byte record reader `FUN_005411a0`
/// (`ev_bc0481cf2e9bbac335ffabef07cf9fb348e53861214aa47136581d31953397cd`)
/// and 4011 `0x55f630` (`ev_f9bcbf8a601ef09b20bfa888c8380a5e19103c14ae430faca6738180c808edc3`).
/// Removed the vestigial install-root archive skip so the committed
/// fixture runs regardless of archives.
#[test]
fn live_memoryer_session_frames_decode_with_the_shipped_codecs() {
    with_recording(
        "live_memoryer_session_frames_decode_with_the_shipped_codecs",
        |recording| {
            let report =
                replay_recording(&recording).expect("every captured S2C frame must decode");
            println!("captured S2C report: {report:?}");
            for (opcode, widths) in &report.lengths {
                println!("  opcode {opcode}: {widths:?}");
            }
            assert_eq!(report.decoded, EXPECTED_SHORT_DECODES);
            assert_eq!(report.probed, EXPECTED_LENGTH_PROBES);
            assert_eq!(report.findings, Vec::<String>::new());
            assert_eq!(report.findings.len(), EXPECTED_FINDINGS);
        },
    );
}

/// CONFIRMED
/// seam: pure replay-guard error contract on the committed fixture
/// `docs/captures/session-replay-1187.json`. Mutating frame 33's 4011 body
/// to 4 bytes (only i32 result, no 4-byte seed) must be refused by the
/// guard naming frame 33 and the 8-byte expected width; exe `0x55f630`
/// reads i32 result then 4-byte seed on result 0 (8-byte success body,
/// `ev_f9bcbf8a601ef09b20bfa888c8380a5e19103c14ae430faca6738180c808edc3`).
#[test]
fn a_four_byte_4011_body_is_named_by_the_replay_guard() {
    with_recording(
        "a_four_byte_4011_body_is_named_by_the_replay_guard",
        |recording| {
            let mut mutated = recording;
            let answer = mutated
                .frames
                .iter_mut()
                .find(|frame| frame.id == 4011 && frame.direction == "s2c")
                .expect("recording holds a START answer");
            answer.declared_length = 8;
            answer.body_hex = Some("00000000".to_owned());
            let error = replay_recording(&mutated).expect_err("the 4-byte body must be refused");
            assert!(
                error.0.contains("frame 33 opcode 4011"),
                "error must name the mutated frame: {error}"
            );
            assert!(
                error.0.contains("expected 8-byte body, got 4"),
                "error must name the lost seed width: {error}"
            );
        },
    );
}
