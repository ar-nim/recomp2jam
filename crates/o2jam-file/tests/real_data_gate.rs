//! Pack-presence gate for file-format real-data tests (#906).
//!
//! Synthetic roots exercise both arms without touching game data: an
//! absent root skips with a named report; a present root missing a
//! required artifact fails instead of skipping. No parser runs here.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use o2jam_file::data_root::{pack_dir_for_test, pack_skip_report};

static FIXTURE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// One temporary root per test invocation: the process id separates
/// concurrent suite runs, the counter separates tests in one run.
fn fixture_root(name: &str) -> PathBuf {
    let serial = FIXTURE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "o2jam-real-data-gate-{name}-{}-{serial}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("fixture root");
    root
}

/// OPEN DEVIATION (test-fixture temp directory naming policy, no exe counterpart).
/// `fixture_root` is defined in this test file; `pid` + `AtomicU64` counter uniqueness
/// is test hygiene, never exe behavior (exe loads fixed paths like `Image\Interface1.opi`
/// in `FUN_00475990` VA `0x475990`, file `0x75990`,
/// ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3).
/// seam: concurrent test-runner fixture isolation (`seam:` also noted below in body).
/// next evidence step: none for exe parity (pure Rust test hygiene); keep pid+counter
/// pattern shared with sibling tests that create temp roots (#906).
#[test]
fn fixture_roots_do_not_collide_for_repeated_calls() {
    // seam: concurrent suite runs must not delete each other's fixture
    // root; no game data or exe behavior is read here.
    let first = fixture_root("parallel");
    let second = fixture_root("parallel");
    assert_ne!(
        first, second,
        "each run gets its own fixture root (reviewer finding 3)"
    );
    std::fs::remove_dir_all(&first).expect("remove first fixture");
    std::fs::remove_dir_all(&second).expect("remove second fixture");
}

fn write_pack(root: &Path, archive_names: &[&str]) {
    let image_dir = root.join("O2Jam/Image");
    let music_dir = root.join("O2Jam/Music");
    std::fs::create_dir_all(&image_dir).expect("fixture image dir");
    std::fs::create_dir_all(&music_dir).expect("fixture music dir");
    for name in archive_names {
        std::fs::write(image_dir.join(name), b"synthetic archive").expect("fixture archive");
    }
    for index in 0..14 {
        let name = format!("song{index}.ojn");
        std::fs::write(music_dir.join(name), b"synthetic chart").expect("fixture chart");
    }
}

/// OPEN DEVIATION (our test-gate SKIP policy, not exe install behavior; #906/#916).
/// `pack_dir_for_test` is a test-harness seam (only called by tests); exe `FUN_00479f90`
/// (`OJNList.dat` reader, VA `0x479f90`, file `0x79f90`) posts `FUN_00478c90(1, 0xffe, …)`
/// when a data file fails to open, and `FUN_0040a5e0` on non-empty archive open failure
/// calls `FUN_005a8840(2/3/4, 0)` on basename match then `FUN_00478c50(0x10)` — never a
/// Rust `SKIP ...: install-root absent` line (and no `FUN_005a35c0` popup except for an
/// empty filename string) (ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba).
/// seam: `data_root::pack_skip_report` / `pack_dir_for_test` contract (`docs/file-formats/corpus.md`).
/// next evidence step: statics pin + live-input guard on exe missing-data directory
/// behavior (`FUN_00478c90(1, 0xffe, …)` notice target) and re-pin per #916.
/// Evidence: ev_e3d2a87f9aa690e8f14383f40c8e110c93e7b09655d8a160c04152ddfcc658c2,
/// ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3.
#[test]
fn absent_pack_reports_skip_and_returns_no_directory() {
    let root = fixture_root("absent");
    let test_name = "absent_pack_reports_skip_and_returns_no_directory";
    let report = pack_skip_report(&root, test_name);
    assert!(
        report.starts_with(&format!("SKIP {test_name}: install-root absent")),
        "skip line names the test and reason: {report}"
    );
    let outcome = catch_unwind(AssertUnwindSafe(|| pack_dir_for_test(&root, test_name)));
    let result = outcome.expect("absent pack must not panic");
    assert!(result.is_none(), "absent pack yields no data directory");
    std::fs::remove_dir_all(&root).expect("remove fixture");
}

/// OPEN DEVIATION (`pack_dir_for_test` panic-on-gap policy is test harness code, not exe).
/// Asserts `pack_dir_for_test` panics when `avatar.opa` is missing from an otherwise
/// present synthetic `O2Jam` tree. Exe `FUN_00475990` (VA `0x475990`, file `0x75990`)
/// registers `Avatar.opa`/`Interface1.opi`/`Playing1.opi` without a `pack_dir_for_test`
/// pre-flight check; its open path `FUN_0040a5e0` (`PackingFile.cpp`) on non-empty open
/// failure runs basename `stricmp` -> `FUN_005a8840(2, 0)` for `Avatar.opa` then
/// `FUN_00478c50(0x10)` (no `FUN_005a35c0` popup), not a test panic
/// (ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba).
/// seam: #906 test-data gate contract (`docs/file-formats/corpus.md` "Real-data pack gate").
/// next evidence step: decompile `FUN_005a8840` and `FUN_00478c50` to pin what `2` and
/// `(0x10)` do downstream when `avatar.opa` is missing at boot (#906, #916).
#[test]
fn present_pack_with_missing_archive_fails_instead_of_skipping() {
    let root = fixture_root("missing-archive");
    write_pack(&root, &["Interface1.opi", "Playing1.opi"]);
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        pack_dir_for_test(
            &root,
            "present_pack_with_missing_archive_fails_instead_of_skipping",
        )
    }));
    assert!(
        outcome.is_err(),
        "present pack missing avatar.opa must fail loudly"
    );
    std::fs::remove_dir_all(&root).expect("remove fixture");
}

/// OPEN DEVIATION (test-gate return value `<root>/O2Jam` is our helper contract).
/// Pins that `pack_dir_for_test` returns `root.join("O2Jam")` (or `o2jam` casing) once
/// three archives, `Music/`, and >=14 `.ojn` files exist. The 3-archive / 14-chart floor
/// is a test gate rule (#906), not an exe constant: exe `FUN_00475990` (VA `0x475990`,
/// file `0x75990`) loads archives directly without counting charts
/// (ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3).
/// seam: #906 test-data gate contract (`docs/file-formats/corpus.md`).
/// next evidence step: verify whether any exe startup code checks `OJNList.dat` count
/// minimums (see `FUN_00479f90` reading count at file `0x79f90`,
/// ev_e3d2a87f9aa690e8f14383f40c8e110c93e7b09655d8a160c04152ddfcc658c2) vs our 14-chart floor (#916).
#[test]
fn present_pack_with_all_artifacts_returns_the_data_directory() {
    let root = fixture_root("complete");
    write_pack(&root, &["Interface1.opi", "Playing1.opi", "avatar.opa"]);
    let data_dir = pack_dir_for_test(
        &root,
        "present_pack_with_all_artifacts_returns_the_data_directory",
    )
    .expect("present pack");
    assert_eq!(data_dir, root.join("O2Jam"));
    std::fs::remove_dir_all(&root).expect("remove fixture");
}

/// OPEN DEVIATION (checks our `pack_dir_for_test` on the real install root, not exe).
/// Asserts that when `game_data_dir` finds `O2Jam/`, `pack_dir_for_test` returns `Some`
/// (passing all #906 artifact floors) and `Image/Interface1.opi` exists inside it. Exe
/// never calls `pack_dir_for_test`; `Interface1.opi` is opened by `FUN_00475990` (VA
/// `0x475990`, file `0x75990`) via `FUN_00408940`/`FUN_0040a5e0`, where non-empty open
/// failure calls `FUN_005a8840(3, 0)` then `FUN_00478c50(0x10)` — no `FUN_005a35c0` popup
/// (ev_2af4aae0f97624b40d9cf194450d100e7979395c543a9002b297f6f689cd22f3,
/// ev_e2aa34563aeede92f55813dd3b7b4b1dc82164957b53b417d3c0b6383ce602ba).
/// Live chain: `cargo test` harness -> `pack_dir_for_test` (test-only gate seam).
/// next evidence step: trace `FUN_00478c50(0x10)` and `FUN_005a8840(3, 0)` downstream to
/// pin what the client displays on a scratch install missing `Interface1.opi` (#916).
#[test]
fn real_install_root_gate_does_not_skip_when_archives_are_present() {
    let root = o2jam_file::data_root::install_root();
    if o2jam_file::data_root::game_data_dir(&root).is_none() {
        let test_name = "real_install_root_gate_does_not_skip_when_archives_are_present";
        println!("{}", pack_skip_report(&root, test_name));
        return;
    }
    let data_dir = pack_dir_for_test(
        &root,
        "real_install_root_gate_does_not_skip_when_archives_are_present",
    )
    .expect("packed root");
    assert!(
        data_dir.join("Image/Interface1.opi").is_file(),
        "present pack has the interface archive"
    );
}
