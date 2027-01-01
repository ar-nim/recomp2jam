//! CP949 byte-to-text decoding for 7.55 client strings.
//!
//! The exe consumes stored text as CP949 (K claim C10,
//! `docs/claims.md`): one converter at VA `0x406360` calls
//! `MultiByteToWideChar` with codepage `0x3b5` (949) at VA
//! `0x40639a`. Our-side strings are UTF-8 (claim D4 in the same
//! file), so this module is the single boundary where raw client
//! bytes become text. Mirrors `o2jam-file::decode_control_text` so
//! both paths accept exactly the same repertoire; neither invents
//! a mapping beyond the WHATWG `euc-kr` index.

/// Why a CP949 byte string could not decode.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DecodeError {
    /// The byte string holds a sequence the CP949 index rejects
    /// (for example an unpaired lead byte): `sample` is the head
    /// of the offending input, for diagnostics only.
    #[error("malformed CP949 byte sequence (head: {sample:?})")]
    Malformed {
        /// First bytes of the rejected input.
        sample: Vec<u8>,
    },
}

/// Decode CP949 bytes to UTF-8 text, strictly.
///
/// # Errors
///
/// Returns [`DecodeError::Malformed`] when the input holds a byte
/// sequence outside the CP949 repertoire, instead of guessing.
pub fn decode_cp949(bytes: &[u8]) -> Result<String, DecodeError> {
    let (decoded, _, had_errors) = encoding_rs::EUC_KR.decode(bytes);
    if had_errors {
        return Err(malformed(bytes));
    }
    Ok(decoded.into_owned())
}

/// Decode CP949 bytes to UTF-8 text, lossily.
///
/// Unmappable bytes become `U+FFFD`, so this never fails. Prefer
/// [`decode_cp949`] when a silently replaced glyph would hide a
/// bad file.
#[must_use]
pub fn decode_cp949_lossy(bytes: &[u8]) -> String {
    encoding_rs::EUC_KR.decode(bytes).0.into_owned()
}

/// Build the [`DecodeError::Malformed`] diagnostic for `bytes`.
fn malformed(bytes: &[u8]) -> DecodeError {
    const SAMPLE_LEN: usize = 4;
    DecodeError::Malformed {
        sample: bytes[..SAMPLE_LEN.min(bytes.len())].to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CONFIRMED: `C7D1`/`B1DB` are CP949 for `U+D55C`/`U+AE00` (`한글`) and codepage 949 is
    /// the exe's explicit CP949 codepage (`0x3b5`) in `FUN_00406360` (VA `0x40639a` push
    /// `0x3b5`, file `0x639a`) and `FUN_004063e0` (`WideCharToMultiByte(0x3b5, ...)`)
    /// (ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30,
    /// ev_25f42fe7e735903cab846a91860c7e0a6d101954cdfbdf7c8045933e96017cc9). WHATWG `euc-kr`
    /// (`encoding_rs::EUC_KR`) covers CP949's 11172 Hangul syllables including these.
    /// seam: pure CP949 codec; strict `decode_cp949` currently has test callers (production
    /// paint uses `decode_cp949_lossy` via `paint_cp949_into_rect`).
    #[test]
    fn korean_syllables_decode_as_cp949() {
        // U+D55C U+AE00 (한글): high bytes UTF-8 cannot parse.
        let korean = [0xC7, 0xD1, 0xB1, 0xDB];
        assert_eq!(decode_cp949(&korean).unwrap(), "한글");
        assert!(String::from_utf8(korean.to_vec()).is_err());
    }

    /// CONFIRMED: ASCII `0x00..=0x7f` bytes decode verbatim alongside two-byte CP949 `C7D1`
    /// (`한`) under codepage `0x3b5` (`949`), which `FUN_00406360` passes to `MultiByteToWideChar`
    /// (VA `0x40639a`, file `0x639a`, ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30;
    /// second `0x3b5` site at VA `0x40643c` in `FUN_004063e0`, ev_25f42fe7e735903cab846a91860c7e0a6d101954cdfbdf7c8045933e96017cc9).
    /// seam: pure CP949 codec with ASCII single-byte lead-byte boundary (trail `0x81`/`0xD1`
    /// cannot be ASCII, matching MBCS two-byte pairing).
    #[test]
    fn ascii_runs_mixed_with_korean_decode_verbatim() {
        let mut blob = b"Lv.43 ".to_vec();
        blob.extend_from_slice(&[0xC7, 0xD1]);
        assert_eq!(decode_cp949(&blob).unwrap(), "Lv.43 한");
    }

    /// CONFIRMED: empty byte slice decodes to `""` in both strict and lossy modes. Exe strings
    /// are NUL-terminated (`_strlen` length `0` on `""`), and `FUN_0042c4c0` rejects only a NULL
    /// pointer (`param_1 == 0`), not an empty non-null string (VA `0x42c4c0`, file `0x2c4c0`,
    /// ev_5f74181f3c95e1bd2c64dcb51ea5bf3844ec1f6a965cac04d1c26b83ec907826). Codec identity on
    /// empty input is universal to CP949 (`MultiByteToWideChar(0x3b5, ...)` on a NUL byte writes
    /// one wide NUL, file `0x639a`, ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30).
    /// seam: pure CP949 codec identity at the empty boundary.
    #[test]
    fn empty_input_decodes_to_empty_text() {
        assert_eq!(decode_cp949(&[]).unwrap(), "");
        assert_eq!(decode_cp949_lossy(&[]), "");
    }

    /// OPEN DEVIATION (`Err(DecodeError::Malformed { sample })` is our Rust error type, not exe's).
    /// Exe `FUN_00406360` (VA `0x406360`, file `0x6360`) calls `MultiByteToWideChar(0x3b5, 8, ...)`
    /// — flag `8` is `MB_ERR_INVALID_CHARS`, so Windows rejects the unpaired `0x81` — BUT the exe
    /// ignores the return value and unconditionally runs `WideCharToMultiByte` (default char NULL)
    /// and returns `void` (ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30).
    /// seam: strict `decode_cp949` error contract (test callers today).
    /// next evidence step: trace callers of `FUN_00406360` (`0x406100` / `0x4064a0` per
    /// ev_71acfa2b6fb1348ac7ca89558d605e9b217d87a377dc396b308554986a09e3b8) to see what downstream
    /// text shows after a failed conversion, and reconcile with `paint_cp949_into_rect`'s lossy path (#916).
    #[test]
    fn unpaired_lead_byte_is_an_error_not_lossy_text() {
        assert_eq!(
            decode_cp949(&[0x61, 0x81]),
            Err(DecodeError::Malformed {
                sample: vec![0x61, 0x81],
            })
        );
    }

    /// OPEN DEVIATION (`U+FFFD` replacement is `encoding_rs`/WHATWG policy, not pinned to exe).
    /// Exe's converters pass `lpDefaultChar = NULL` to `WideCharToMultiByte` (`0x406360` and
    /// `0x4063e0`, files `0x6360`/`0x63e0`, ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30)
    /// and ignore `MultiByteToWideChar` failures, so exe replacement bytes are Windows default-char
    /// behavior, not proven to be `U+FFFD`.
    /// Live chain: `main.rs::run_play` -> `paint_cp949_into_rect` (`paint.rs:3451`) ->
    /// `decode_cp949_lossy` (also `paint_centered_billing_notice_line`, `paint.rs:2933`).
    /// next evidence step: run a Wine probe calling `MultiByteToWideChar(949, 8)` / `WideCharToMultiByte`
    /// on `[0x61, 0x81]` to capture actual output bytes, or record an ADR pinning `U+FFFD` (#916).
    #[test]
    fn lossy_decode_replaces_unmappable_bytes() {
        let decoded = decode_cp949_lossy(&[0x61, 0x81]);
        assert!(decoded.starts_with('a'));
        assert!(decoded.contains('\u{FFFD}'));
    }

    /// OPEN DEVIATION (`SAMPLE_LEN = 4` diagnostic slice and Display string are Rust-only).
    /// Neither the 4-byte `sample` vector nor `"malformed CP949 byte sequence (head: ...)"`
    /// exists in OTwo.exe; exe conversion helpers return `void` (`FUN_00406360`, VA `0x406360`,
    /// file `0x6360`, ev_a575184682b58c046d5e4b4cffe6ea59b0ef06d8906b0e5d594d9b404fd7ce30), and
    /// client file-error reporting uses `FUN_005a35c0` popups (`ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3`).
    /// seam: pure Rust error-type formatting contract (`Display` impl and `malformed()` helper).
    /// next evidence step: decide via ADR whether malformed input should stay a silent/lossy
    /// paint or surface a logged error with byte offsets instead of a truncated byte head (#916).
    #[test]
    fn malformed_sample_truncates_to_four_bytes() {
        let error = decode_cp949(&[0x81, 0x81, 0x81, 0x81, 0x81]).unwrap_err();
        assert_eq!(
            error,
            DecodeError::Malformed {
                sample: vec![0x81, 0x81, 0x81, 0x81],
            }
        );
        assert_eq!(
            error.to_string(),
            "malformed CP949 byte sequence (head: [129, 129, 129, 129])"
        );
    }
}
