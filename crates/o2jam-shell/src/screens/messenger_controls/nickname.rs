//! Nickname-lookup dispatch, ported from file `0x5bd50` in 7.55.
//!
//! SEARCH uppercases the typed name, rejects the four forbidden bytes
//! (`'`, `"`, space, `&`), then accepts only A-Z/0-9 or a Korean DBCS pair
//! with lead `0xb0..=0xc8` and trail `0xa1..=0xfe`. It also rejects empty
//! names, names longer than the object's `+0x388` limit, the current name
//! at `+0x62`, and names in the two word lists scanned at files `0x402930`
//! and `0x402eb0`. A valid name posts event `0x13a8` and closes the sheet.
//! Batch evidence: `ev_b023b934…`.

use super::SheetEvent;

/// Nickname search button. File `0x5bd50`, ev `ev_b023b934…`.
pub const SEARCH_CODE: u32 = 0x2e20_0004;
/// Event posted for a valid name. File `0x5bd50`, ev `ev_b023b934…`.
pub const SEARCH_EVENT_CODE: u32 = 0x13a8;
/// Close event posted after the search. File `0x5bd50`, ev `ev_b023b934…`.
pub const CLOSE_EVENT: SheetEvent = SheetEvent::new(100, 0);
/// Forbidden bytes copied from the exe string at file `0x5bd50`, ev `ev_b023b934…`.
pub const FORBIDDEN_BYTES: [u8; 4] = *b"'\" &";
/// Korean lead-byte low bound. File `0x5bd50`, ev `ev_b023b934…`.
pub const DBCS_LEAD_MIN: u8 = 0xb0;
/// Korean lead-byte high bound. File `0x5bd50`, ev `ev_b023b934…`.
pub const DBCS_LEAD_MAX: u8 = 0xc8;
/// Korean trail-byte low bound. File `0x5bd50`, ev `ev_b023b934…`.
pub const DBCS_TRAIL_MIN: u8 = 0xa1;
/// Korean trail-byte high bound. File `0x5bd50`, ev `ev_b023b934…`.
pub const DBCS_TRAIL_MAX: u8 = 0xfe;

/// Inputs read by the lookup arm before it posts the search event.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NicknameRequest {
    /// Typed nickname bytes (CP949), compared in their original case.
    pub candidate: Vec<u8>,
    /// Current nickname bytes at object offset `+0x62`.
    pub current: Vec<u8>,
    /// Maximum length word at object offset `+0x388`.
    pub max_len: usize,
    /// Result of the first word-list scan (file `0x402930`).
    pub bad_word: bool,
    /// Result of the second word-list scan (file `0x402eb0`).
    pub reserved_word: bool,
}

/// Why the exe refused to post the search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NicknameRejection {
    /// One of the four forbidden bytes was present.
    ForbiddenCharacter,
    /// A byte was neither A-Z/0-9 nor a complete Korean pair.
    InvalidCharacter,
    /// Empty or longer than the object's limit.
    EmptyOrTooLong,
    /// Equal to the current nickname.
    SameAsCurrent,
    /// First word-list scan matched.
    BadWord,
    /// Second word-list scan matched.
    ReservedWord,
}

/// Outcome of one nickname search press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NicknameLookupOutcome {
    /// Post the search event, then close the sheet.
    PostAndClose {
        /// Event code `0x13a8`.
        event_code: u32,
        /// Close event.
        close: SheetEvent,
    },
    /// Show the exe's notice for this rejection.
    Rejected(NicknameRejection),
}

/// Resolve the nickname search arm. Unknown codes have no outcome.
#[must_use]
pub fn action_for(code: u32, request: &NicknameRequest) -> Option<NicknameLookupOutcome> {
    if code != SEARCH_CODE {
        return None;
    }
    Some(match validate(request) {
        Ok(()) => NicknameLookupOutcome::PostAndClose {
            event_code: SEARCH_EVENT_CODE,
            close: CLOSE_EVENT,
        },
        Err(reason) => NicknameLookupOutcome::Rejected(reason),
    })
}

/// Reproduce the exe's validation order so the first notice matches.
fn validate(request: &NicknameRequest) -> Result<(), NicknameRejection> {
    let upper: Vec<u8> = request
        .candidate
        .iter()
        .map(u8::to_ascii_uppercase)
        .collect();
    let bytes = upper.as_slice();
    if bytes.iter().any(|byte| FORBIDDEN_BYTES.contains(byte)) {
        return Err(NicknameRejection::ForbiddenCharacter);
    }
    validate_characters(bytes)?;
    if bytes.is_empty() || bytes.len() > request.max_len {
        return Err(NicknameRejection::EmptyOrTooLong);
    }
    if request.candidate == request.current {
        return Err(NicknameRejection::SameAsCurrent);
    }
    if request.bad_word {
        return Err(NicknameRejection::BadWord);
    }
    if request.reserved_word {
        return Err(NicknameRejection::ReservedWord);
    }
    Ok(())
}

/// Walk the uppercased bytes; a DBCS lead consumes its trail byte.
fn validate_characters(bytes: &[u8]) -> Result<(), NicknameRejection> {
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if (DBCS_LEAD_MIN..=DBCS_LEAD_MAX).contains(&byte) {
            let trail = bytes
                .get(index + 1)
                .ok_or(NicknameRejection::InvalidCharacter)?;
            if !(DBCS_TRAIL_MIN..=DBCS_TRAIL_MAX).contains(trail) {
                return Err(NicknameRejection::InvalidCharacter);
            }
            index += 2;
        } else if matches!(byte, b'A'..=b'Z' | b'0'..=b'9') {
            index += 1;
        } else {
            return Err(NicknameRejection::InvalidCharacter);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(candidate: &[u8]) -> NicknameRequest {
        NicknameRequest {
            candidate: candidate.to_vec(),
            current: b"OTHER".to_vec(),
            max_len: 12,
            ..NicknameRequest::default()
        }
    }

    /// Hangul syllables in CP949: each pair is lead 0xb0 and a trail byte.
    fn korean(second_trail: u8) -> Vec<u8> {
        vec![0xb0, 0xa1, 0xb0, second_trail]
    }

    // tier 0 seam: no live nickname sheet mount (ADR-0012); a valid name
    // posts event 0x13a8 and close at file 0x5bd50,
    // ev_b023b934233eb6aaf8d14f7a6210e845a6ac84b23a7bd37e593d44aceaaf431c.
    #[test]
    fn valid_lowercase_nickname_posts_search_event_5032_then_close() {
        assert_eq!(
            action_for(SEARCH_CODE, &request(b"abc123")),
            Some(NicknameLookupOutcome::PostAndClose {
                event_code: 0x13a8,
                close: SheetEvent::new(100, 0),
            })
        );
    }

    // tier 0 seam: no live sheet mount; the four forbidden bytes are
    // checked before any other gate. File 0x5bd50, ev_b023b934… .
    #[test]
    fn forbidden_quote_space_and_ampersand_names_are_rejected_first() {
        for candidate in [b"a'b", b"a\"b", b"a b", b"a&b"] {
            assert_eq!(
                action_for(SEARCH_CODE, &request(candidate)),
                Some(NicknameLookupOutcome::Rejected(
                    NicknameRejection::ForbiddenCharacter
                ))
            );
        }
        assert_eq!(FORBIDDEN_BYTES, *b"'\" &");
    }

    // tier 0 seam: no live sheet mount; DBCS pairs need lead 0xb0..=0xc8
    // and trail 0xa1..=0xfe. File 0x5bd50, ev_b023b934… .
    #[test]
    fn korean_dbcs_pairs_pass_but_bad_or_truncated_pairs_fail() {
        assert_eq!(
            action_for(SEARCH_CODE, &request(&korean(0xa2))),
            Some(NicknameLookupOutcome::PostAndClose {
                event_code: 0x13a8,
                close: CLOSE_EVENT,
            })
        );
        assert_eq!(
            action_for(SEARCH_CODE, &request(b"a!")),
            Some(NicknameLookupOutcome::Rejected(
                NicknameRejection::InvalidCharacter
            ))
        );
        let mut truncated = request(b"a");
        truncated.candidate.push(0xb0);
        assert_eq!(
            action_for(SEARCH_CODE, &truncated),
            Some(NicknameLookupOutcome::Rejected(
                NicknameRejection::InvalidCharacter
            ))
        );
    }

    // tier 0 seam: no live sheet mount; empty, too long and same-name
    // gates follow character validation. File 0x5bd50, ev_b023b934… .
    #[test]
    fn empty_too_long_and_current_names_are_refused_after_character_validation() {
        assert_eq!(
            action_for(SEARCH_CODE, &request(b"")),
            Some(NicknameLookupOutcome::Rejected(
                NicknameRejection::EmptyOrTooLong
            ))
        );
        let mut too_long = request(b"A");
        too_long.candidate = vec![b'A'; 13];
        assert_eq!(
            action_for(SEARCH_CODE, &too_long),
            Some(NicknameLookupOutcome::Rejected(
                NicknameRejection::EmptyOrTooLong
            ))
        );
        let mut same = request(b"SAME");
        same.current = b"SAME".to_vec();
        assert_eq!(
            action_for(SEARCH_CODE, &same),
            Some(NicknameLookupOutcome::Rejected(
                NicknameRejection::SameAsCurrent
            ))
        );
    }

    // tier 0 seam: no live sheet mount; both word lists are scanned at
    // files 0x402930 and 0x402eb0, ev_b023b934… .
    #[test]
    fn bad_word_and_reserved_word_lists_reject_in_exe_order() {
        let mut bad = request(b"NAME");
        bad.bad_word = true;
        bad.reserved_word = true;
        assert_eq!(
            action_for(SEARCH_CODE, &bad),
            Some(NicknameLookupOutcome::Rejected(NicknameRejection::BadWord))
        );
        let mut reserved = request(b"NAME");
        reserved.reserved_word = true;
        assert_eq!(
            action_for(SEARCH_CODE, &reserved),
            Some(NicknameLookupOutcome::Rejected(
                NicknameRejection::ReservedWord
            ))
        );
    }

    // tier 0 seam: no live sheet mount; the exe's all-spaces branch is
    // dead because the space byte is rejected earlier. File 0x5bd50,
    // ev_b023b934…; re-screened in docs/pins/control-screening.md.
    #[test]
    fn all_spaces_hit_the_forbidden_character_gate_not_the_dead_spaces_branch() {
        assert_eq!(
            action_for(SEARCH_CODE, &request(b"   ")),
            Some(NicknameLookupOutcome::Rejected(
                NicknameRejection::ForbiddenCharacter
            ))
        );
    }
}
