//! The audit ratchet is a guard: a newly added orphan must fail it.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    let mut directory = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    loop {
        if directory.join("scripts/reachability-audit.py").is_file() {
            return directory;
        }
        if !directory.pop() {
            panic!("reachability audit script is not above CARGO_MANIFEST_DIR");
        }
    }
}

/// OPEN DEVIATION: repository reachability-ratchet fixture; no exe
/// behaviour claim. It runs `scripts/reachability-audit.py` on a
/// synthetic orphan root and expects failure. Next evidence step: none.
#[test]
fn new_orphan_fails_the_reachability_audit() {
    let root = repo_root();
    let fixtures = root.join("scripts/tests/fixtures/reachability");
    let output = Command::new("python3")
        .arg(root.join("scripts/reachability-audit.py"))
        .arg("--root")
        .arg(fixtures.join("new-orphan-root"))
        .arg("--baseline")
        .arg(fixtures.join("baseline.txt"))
        .output()
        .expect("python3 runs the reachability audit");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "the audit accepted a new orphan: {stdout} {stderr}"
    );
    assert!(
        stdout.contains("o2jam_shell::orphan::brand_new_orphan"),
        "{stdout}"
    );
}
