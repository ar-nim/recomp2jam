//! Guards the scene-pair inventory doc against the live screen enums.
//!
//! The doc is the row-4 census. It must not silently lose a screen when an
//! enum grows, or lose a state that the scene-parity gate compares.

use std::fs;
use std::path::{Path, PathBuf};

const INVENTORY_DOC: &str = "../../docs/parity/scene-pairs.md";
const CHECKER: &str = "../../scripts/check-scene-parity.py";
const SCREEN_SOURCE: &str = "src/screen.rs";
const SIDE_SOURCE: &str = "src/screens/side.rs";

fn repo_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn read_repo_file(relative: &str) -> String {
    let path = repo_path(relative);
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

fn enum_variants(source: &str, enum_name: &str) -> Vec<String> {
    let marker = format!("pub enum {enum_name} {{");
    let after_marker = source
        .split_once(&marker)
        .unwrap_or_else(|| panic!("{enum_name} is missing"))
        .1;
    let body = after_marker
        .split_once("\n}")
        .unwrap_or_else(|| panic!("{enum_name} has no closing brace"))
        .0;
    body.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("///"))
        .map(|line| line.trim_end_matches(',').to_owned())
        .collect()
}

fn inventory_rows() -> String {
    read_repo_file(INVENTORY_DOC)
        .split_once("<!-- scene-inventory:start -->")
        .expect("inventory start marker missing")
        .1
        .split_once("<!-- scene-inventory:end -->")
        .expect("inventory end marker missing")
        .0
        .to_lowercase()
}

fn quoted_keys(block: &str) -> Vec<String> {
    block
        .lines()
        .map(str::trim)
        .filter_map(|line| line.strip_prefix('"'))
        .filter_map(|line| line.split_once('"'))
        .map(|(key, _)| key.to_owned())
        .collect()
}

fn paired_states() -> Vec<String> {
    let checker = read_repo_file(CHECKER);
    let after_marker = checker
        .split_once("PAIRS = {")
        .expect("PAIRS table missing")
        .1;
    let block = after_marker
        .split_once("\n}")
        .expect("PAIRS table has no closing brace")
        .0;
    quoted_keys(block)
}

fn refused_frame_states() -> Vec<String> {
    let checker = read_repo_file(CHECKER);
    let after_marker = checker
        .split_once("FRAME_VERDICTS")
        .expect("verdict table missing")
        .1;
    let block = after_marker
        .split_once("\n}")
        .expect("verdict table has no closing brace")
        .0;
    quoted_keys(block)
        .into_iter()
        .zip(
            block
                .lines()
                .filter(|line| line.contains('"'))
                .map(str::trim),
        )
        .filter(|(_, line)| line.contains("MISLABELLED") || line.contains("UNUSABLE"))
        .map(|(state, _)| state)
        .collect()
}

/// OPEN DEVIATION: repository docs inventory guard; no exe behaviour
/// claim. It checks `docs/parity/scene-pairs.md` covers every screen
/// enum variant and paired state. Next evidence step: none.
#[test]
fn scene_pairs_doc_names_every_screen_and_pair() {
    let rows = inventory_rows();
    let mut screens = enum_variants(&read_repo_file(SCREEN_SOURCE), "Screen");
    screens.extend(enum_variants(&read_repo_file(SIDE_SOURCE), "SideScreen"));

    // The two enums spell the avatar room differently (Myroom/MyRoom).
    let missing_screens: Vec<String> = screens
        .into_iter()
        .filter(|name| !rows.contains(&format!("| {} |", name.to_lowercase())))
        .collect();
    assert!(
        missing_screens.is_empty(),
        "screens absent from scene-pairs.md: {missing_screens:?}"
    );

    let missing_pairs: Vec<String> = paired_states()
        .into_iter()
        .filter(|state| !rows.contains(&format!("`{state}`")))
        .collect();
    assert!(
        missing_pairs.is_empty(),
        "PAIRS states absent from scene-pairs.md: {missing_pairs:?}"
    );
}

/// OPEN DEVIATION: repository docs inventory guard; no exe behaviour
/// claim. It checks the refused frame verdicts in the checker table
/// appear in `docs/parity/scene-pairs.md`. Next evidence step: none.
#[test]
fn scene_pairs_doc_names_refused_frame_verdicts() {
    let doc = read_repo_file(INVENTORY_DOC);
    let refused = refused_frame_states();
    assert!(!refused.is_empty(), "no refused frame verdict to document");
    for state in refused {
        assert!(
            doc.contains(&format!("`{state}`")),
            "refused frame absent from scene-pairs.md: {state}"
        );
    }
}
