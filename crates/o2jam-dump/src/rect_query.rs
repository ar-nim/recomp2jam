//! Rect query: native coords for a BND control id, resolved from
//! staged placements (control-list entry paired with its `.bnd`
//! rect by code ordinal).

use anyhow::{Context, Result};
use o2jam_file::{
    decode_control_text, find_opi_entry, opi_entry_body, pair_entries_with_rects, parse_bnd,
    parse_control_list, parse_opi, ControlBlock, ControlList, PlacedControl,
};
use std::path::Path;

/// Native coords resolved for one control id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlRect {
    /// Block that owns the control (`STATE_*` / `DIALOG_*`).
    pub block: String,
    /// Left edge.
    pub x: i32,
    /// Top edge.
    pub y: i32,
    /// Width.
    pub w: i32,
    /// Height.
    pub h: i32,
    /// Raw `.bnd` corners, for cross-checking.
    pub x1: u32,
    pub y1: u32,
    pub x2: u32,
    pub y2: u32,
}

/// Resolve `id` to its native rect inside `archive`.
///
/// # Errors
///
/// Returns an error when the archive cannot be parsed, no control
/// list carries `id`, or its block has no `.bnd` to pair.
pub fn query_control_rect(archive: &[u8], id: &str) -> Result<ControlRect> {
    let entries = parse_opi(archive).context("parsing archive")?;
    for list_name in control_list_names(&entries) {
        let list_entry =
            find_opi_entry(&entries, &list_name).context("control list entry missing")?;
        let body = opi_entry_body(archive, list_entry).context("reading control list")?;
        let text = decode_control_text(body).context("decoding control list")?;
        let list = parse_control_list(&text).context("parsing control list")?;
        if let Some(found) = search_list(&entries, archive, &list, id)? {
            return Ok(found);
        }
    }
    anyhow::bail!("unknown control id: {id}")
}

/// Names of every `ControlList_*.txt` entry in the archive.
fn control_list_names(entries: &[o2jam_file::OpiEntry]) -> Vec<String> {
    let mut names: Vec<String> = entries
        .iter()
        .map(|entry| entry.name.clone())
        .filter(|name| {
            let lower = name.to_ascii_lowercase();
            lower.starts_with("controllist_") && lower.ends_with(".txt")
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Search one parsed control list for `id`; return its rect when found.
fn search_list(
    entries: &[o2jam_file::OpiEntry],
    archive: &[u8],
    list: &ControlList,
    id: &str,
) -> Result<Option<ControlRect>> {
    for block in &list.blocks {
        if !block.all_entries().iter().any(|entry| entry.id == id) {
            continue;
        }
        let Some(bind_name) = block.bound_file.as_ref() else {
            anyhow::bail!("control {id} has no BOUND file");
        };
        let bind_entry = find_opi_entry(entries, bind_name)
            .with_context(|| format!("missing bind file {bind_name}"))?;
        let bind_body = opi_entry_body(archive, bind_entry)
            .with_context(|| format!("reading bind file {bind_name}"))?;
        let bind = parse_bnd(bind_body).context("parsing bind file")?;
        for placed in pair_entries_with_rects(block, &bind) {
            if placed.entry.id != id {
                continue;
            }
            return Ok(Some(rect_from_placed(block, placed)));
        }
    }
    Ok(None)
}

/// Convert a placed control's `.bnd` rect to native coords.
fn rect_from_placed(block: &ControlBlock, placed: PlacedControl<'_>) -> ControlRect {
    let corners = placed.rect.expect("pairing always yields a rect");
    ControlRect {
        block: block.name.clone(),
        x: corners.x1.min(corners.x2) as i32,
        y: corners.y1.min(corners.y2) as i32,
        w: corners.x2.saturating_sub(corners.x1) as i32,
        h: corners.y2.saturating_sub(corners.y1) as i32,
        x1: corners.x1,
        y1: corners.y1,
        x2: corners.x2,
        y2: corners.y2,
    }
}

/// Read an archive from disk.
pub fn read_archive(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).with_context(|| format!("reading {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use o2jam_file::test_archive;

    fn bnd_bytes() -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&0xFFFFFFFFu32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&10u32.to_le_bytes());
        out.extend_from_slice(&20u32.to_le_bytes());
        out.extend_from_slice(&30u32.to_le_bytes());
        out.extend_from_slice(&40u32.to_le_bytes());
        out
    }

    fn control_text() -> &'static str {
        "NUMBER_OF_STATE 0x1\nSTATE_TEST 0x1\nBOUND \"Test.bnd\"\nIDC_CHROME_FOO 0x00000001 \"Foo.ojs\"\n"
    }

    /// CONFIRMED for the BND ordinal selection and rect corners; `w`/`h` subtraction is
    /// our diagnostic struct's conversion on non-inverted rects.
    /// Exe `FUN_00548640` (VA `0x548640`, file `0x48640`) selects BND record
    /// `(code & 0xfff) - 1` (`0x00000001` -> record 0, within count) and copies the four
    /// 32-bit corner words (`0x10`-byte stride) verbatim
    /// (ev_c707839c1b09a5d252df10e084f7eb6e9e68677360d6d2a83f7dc5c5a69bad5b). For corners
    /// `(10,20)`/`(30,40)`, `(x, y, w, h) = (10, 20, 20, 20)` and raw corners match.
    /// Note: `rect_from_placed` computes `x` via `min(x1,x2)` but `w` via `saturating_sub`
    /// (inverted rects are not symmetric — untested here). Exe's zero-rect fallback on
    /// out-of-range ordinals is handled in `selected_rect`, not tested here.
    /// Live chain: `o2jam-dump` binary `main` (`src/main.rs:283`) -> `query_control_rect`
    /// -> `pair_entries_with_rects` -> `selected_rect` (rect ordinal `(code & 0xfff)-1`).
    #[test]
    fn resolves_known_control_rect() {
        let archive = test_archive::build_archive(&[
            ("ControlList_Interface.txt", control_text().as_bytes()),
            ("Test.bnd", &bnd_bytes()),
        ]);
        let rect = query_control_rect(&archive, "IDC_CHROME_FOO").unwrap();
        assert_eq!(rect.block, "STATE_TEST");
        assert_eq!((rect.x, rect.y, rect.w, rect.h), (10, 20, 20, 20));
        assert_eq!((rect.x1, rect.y1, rect.x2, rect.y2), (10, 20, 30, 40));
    }

    /// OPEN DEVIATION (stage-1 unknown-string-name error is our CLI tool contract, not exe).
    /// Two distinct stages: (1) our `query_control_rect` matches the STRING name in
    /// `ControlList_Interface.txt` and bails (`"unknown control id: IDC_MISSING"`) when no
    /// entry has that name — BEFORE any `.bnd` load or numeric ordinal lookup. Fresh parser
    /// trace: FUN_004115f0 stores each entry's code at record +0 and its id string at +4
    /// through FUN_0040ade0 (ev_d6f8cdef15a337bcd5f7962b8dad2c21eb5777925ce6ba3fb662142735441353);
    /// the loader FUN_00410f40/00411310 has no error return
    /// (ev_36d3124fd2bbcf0489c753d2ca3ce52064ffbd3e7b139a0a9edcb0aac36f3649).
    /// (2) Exe rect selector `FUN_00548640` is numeric only: `(code & 0xfff) - 1` into
    /// 0x10-stride rects, all-zero 16-byte fallback on a miss, never `Err`
    /// (ev_ed97717dfef6bb4c2e8dca16f56b5020ce75d7916d702776f64798f0bf83ba75). So this
    /// test's error comes from stage 1 and is not modeled on `FUN_00548640`'s fallback.
    /// Live chain: `o2jam-dump` binary `main` (`src/main.rs:283`) -> `query_control_rect`.
    /// Policy note: the CLI name lookup is a tool contract; next evidence step is to locate
    /// the exe consumer's name-to-code helper (if any) and decide whether the dump tool
    /// keeps the loud error or returns the exe zero rect (#916).
    #[test]
    fn unknown_control_fails_loudly() {
        let archive = test_archive::build_archive(&[
            ("ControlList_Interface.txt", control_text().as_bytes()),
            ("Test.bnd", &bnd_bytes()),
        ]);
        assert!(query_control_rect(&archive, "IDC_MISSING").is_err());
    }

    /// OPEN DEVIATION (duplicate stage-1 miss arm of `unknown_control_fails_loudly`).
    /// Fails in `query_control_rect`'s string-name search of ControlList blocks BEFORE any
    /// numeric ordinal is computed. `FUN_00548640` (VA `0x548640`, file `0x48640`) belongs
    /// to a later, numeric stage: given a code whose `(code & 0xfff) - 1` ordinal is out of
    /// range it returns a zero 16-byte rect, never a `Result` error
    /// (ev_c707839c1b09a5d252df10e084f7eb6e9e68677360d6d2a83f7dc5c5a69bad5b,
    /// ev_faa168c38351cb5b5dd8c7c34904694a769970060c3ce32d86128cc0e525b482). Here we assert
    /// the stage-1 error names the missing id and specific message (no coords on `Err`),
    /// while `unknown_control_fails_loudly` keeps the broader `is_err()` check.
    /// Live chain: `o2jam-dump` binary `main` (`src/main.rs:283`) -> `query_control_rect`.
    /// next evidence step: statics pin + live-input guard on exe's unknown-control creation
    /// path (and consider merging this duplicate test once one exe behavior is pinned); re-pin per #916.
    #[test]
    fn no_coords_on_unknown() {
        let archive = test_archive::build_archive(&[
            ("ControlList_Interface.txt", control_text().as_bytes()),
            ("Test.bnd", &bnd_bytes()),
        ]);
        // Unknown id must error before any printing; function returns Err.
        let result = query_control_rect(&archive, "IDC_MISSING");
        let error = result.expect_err("unknown id must return Err without coordinates");
        assert!(
            format!("{error:#}").contains("unknown control id: IDC_MISSING"),
            "error names the unknown id: {error:#}"
        );
    }
}
