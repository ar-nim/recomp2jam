//! Mutation guard for the rig boot-env seam (#498). The Python script test
//! in `scripts/tests/test_rig_boot_env.py` pins the same behavior in the
//! script suite; this one runs the shipped helper from the workspace suite.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const STRIPPED_NAMES: [&str; 4] = [
    "WAYLAND_DISPLAY",
    "XDG_SESSION_TYPE",
    "QT_QPA_PLATFORM",
    "WAYLAND_SOCKET",
];

fn repo_root() -> PathBuf {
    let mut directory = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    loop {
        if directory.join("scripts/lib/rig-boot-env.sh").is_file() {
            return directory;
        }
        if !directory.pop() {
            panic!("rig boot-env helper is not above CARGO_MANIFEST_DIR");
        }
    }
}

fn boot_child_environment() -> HashMap<String, String> {
    let output = Command::new("bash")
        .arg(repo_root().join("scripts/lib/rig-boot-env.sh"))
        .arg("probe")
        .env("WAYLAND_DISPLAY", "wayland-1")
        .env("XDG_SESSION_TYPE", "wayland")
        .env("QT_QPA_PLATFORM", "wayland")
        .env("WAYLAND_SOCKET", "/run/user/1000/wayland-1")
        .env("DISPLAY", ":99")
        .env("RIG_BOOT_ENV_PROBE", "kept")
        .output()
        .expect("bash runs the rig boot-env helper");
    assert!(
        output.status.success(),
        "boot-env probe failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}

/// OPEN DEVIATION: rig harness guard for `scripts/lib/rig-boot-env.sh`;
/// it strips Wine-incompatible Wayland variables before launch and has
/// no exe behaviour counterpart. Next evidence step: none.
#[test]
fn poisoned_wayland_env_is_absent_from_the_boot_command() {
    let child_environment = boot_child_environment();

    for name in STRIPPED_NAMES {
        assert!(
            !child_environment.contains_key(name),
            "{name} reached the rig boot child"
        );
    }
    assert_eq!(
        child_environment.get("DISPLAY").map(String::as_str),
        Some(":99")
    );
    assert_eq!(
        child_environment
            .get("RIG_BOOT_ENV_PROBE")
            .map(String::as_str),
        Some("kept")
    );
}
