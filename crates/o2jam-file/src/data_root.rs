//! Runtime install root for data-bearing tests and the live client.
//!
//! Test binaries used to bake `CARGO_MANIFEST_DIR/../../install-root`
//! into the binary, so a stale binary could read another worktree's
//! archives during a hidden-data arm (issue #1174). [`install_root`]
//! reads `O2JAM_INSTALL_ROOT` at runtime and otherwise resolves the
//! data root from the running process: the checkout routes first,
//! then (with no manifest directory) the exe-parity routes beside the
//! working directory and the executable. [`checkout_install_root`]
//! names that fallback alone, resolved from the running process so
//! the probe can compare both routes.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Environment variable naming the runtime data root. `o2jam-dump`
/// reads the same name (scripts/lib/data-root.sh on the gate side).
pub const INSTALL_ROOT_ENV: &str = "O2JAM_INSTALL_ROOT";

/// The root data-dependent code must read: the runtime override when
/// set, otherwise the checkout's git-ignored `install-root`.
#[must_use]
pub fn install_root() -> PathBuf {
    let override_value = std::env::var_os(INSTALL_ROOT_ENV);
    root_from_override(override_value.as_deref())
}

/// The fallback root, named independently of the runtime override so
/// the hidden-arm probe can see a stale fallback.
///
/// Full order (see `data_root_for`): the checkout routes name
/// `<checkout>/install-root`; only when no manifest directory is set
/// does a data-bearing working directory, then a data-bearing
/// executable directory or ancestor, win instead.
///
/// The manifest directory comes from the running process: Cargo reuses
/// an unchanged test binary in another checkout, so a compile-time
/// `CARGO_MANIFEST_DIR` could name a different checkout's archives
/// (issue #1174).
#[must_use]
pub fn checkout_install_root() -> PathBuf {
    running_data_root()
}

/// The data root this process resolves from its own environment,
/// executable, and working directory. See `data_root_for` for the
/// full route order.
fn running_data_root() -> PathBuf {
    const MANIFEST_DIR_ENV: &str = "CARGO_MANIFEST_DIR";
    let manifest_dir = std::env::var_os(MANIFEST_DIR_ENV).filter(|value| !value.is_empty());
    let executable = std::env::current_exe().ok();
    let working_dir = std::env::current_dir().ok();
    data_root_for(
        manifest_dir.as_deref(),
        executable.as_deref(),
        working_dir.as_deref(),
    )
}

/// Choose the checkout root from the three routes. Pure, so a test can drive
/// the case that regressed: a launched client has no manifest directory.
fn checkout_root_for(
    manifest_dir: Option<&OsStr>,
    executable: Option<&Path>,
    working_dir: Option<&Path>,
) -> PathBuf {
    if let Some(manifest_dir) = manifest_dir {
        return checkout_root_from_manifest_dir(Path::new(manifest_dir));
    }
    if let Some(root) = executable
        .and_then(Path::parent)
        .and_then(find_checkout_root)
    {
        return root;
    }
    if let Some(root) = working_dir.and_then(find_checkout_root) {
        return root;
    }
    working_dir.map(Path::to_path_buf).unwrap_or_default()
}

/// How many directories beside an executable the data routes may
/// climb: the executable's own directory plus four levels up.
const EXECUTABLE_DIR_AND_FOUR_ANCESTORS: usize = 5;

/// Choose the install root from the checkout routes, then the
/// exe-parity data routes. Pure, so a unit test can drive every case.
///
/// Order:
///
/// 1. The checkout routes ([`checkout_root_for`]): manifest dir,
///    executable ancestors, working-dir ancestors. Their
///    `<checkout>/install-root` wins when it holds game data.
/// 2. Only when NO manifest directory is set (so cargo test binaries
///    keep the hidden-arm semantics): the working directory when it
///    holds game data, then the executable's directory and each
///    ancestor up to four levels up, first with game data. The exe
///    opens `Image\...` relative to its working directory, with the
///    data beside the executable, so this is the parity route for a
///    client launched away from its build checkout.
/// 3. Otherwise the checkout routes' answer unchanged:
///    `<chosen checkout>/install-root`, which is
///    `<working dir>/install-root` when no checkout was found, so a
///    SKIP line names the same path as before.
fn data_root_for(
    manifest_dir: Option<&OsStr>,
    executable: Option<&Path>,
    working_dir: Option<&Path>,
) -> PathBuf {
    let checkout_install_root =
        checkout_root_for(manifest_dir, executable, working_dir).join("install-root");
    if root_has_game_data(&checkout_install_root) {
        return checkout_install_root;
    }
    if manifest_dir.is_some_and(|value| !value.is_empty()) {
        return checkout_install_root;
    }
    if let Some(working_dir) = working_dir {
        if root_has_game_data(working_dir) {
            return working_dir.to_path_buf();
        }
    }
    if let Some(root) = data_root_beside_executable(executable) {
        return root;
    }
    checkout_install_root
}

/// The first directory at or above the executable (up to four levels
/// up) that holds game data.
fn data_root_beside_executable(executable: Option<&Path>) -> Option<PathBuf> {
    let executable_dir = executable.and_then(Path::parent)?;
    executable_dir
        .ancestors()
        .take(EXECUTABLE_DIR_AND_FOUR_ANCESTORS)
        .find(|dir| root_has_game_data(dir))
        .map(Path::to_path_buf)
}

fn checkout_root_from_manifest_dir(manifest_dir: &Path) -> PathBuf {
    manifest_dir.join("../..")
}

/// The first ancestor of `start` that is a checkout: it holds `Cargo.toml`
/// and a `crates/` directory.
fn find_checkout_root(start: &Path) -> Option<PathBuf> {
    let mut dir = start;
    loop {
        if dir.join("Cargo.toml").is_file() && dir.join("crates").is_dir() {
            return Some(dir.to_path_buf());
        }
        dir = dir.parent()?;
    }
}

/// Resolve an explicit override without depending on global environment
/// state (the seam the unit tests drive).
#[must_use]
pub fn root_from_override(value: Option<&OsStr>) -> PathBuf {
    value
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(checkout_install_root)
}

/// The 7.55 data folder inside `root`, under either casing.
#[must_use]
pub fn game_data_dir(root: &Path) -> Option<PathBuf> {
    ["O2Jam", "o2jam"]
        .iter()
        .map(|name| root.join(name))
        .find(|path| path.is_dir())
}

/// True when `root` exposes the 7.55 data folder under either casing.
/// Matches the gate's `data_root_has_archives` probe.
#[must_use]
pub fn root_has_game_data(root: &Path) -> bool {
    game_data_dir(root).is_some()
}

/// The SKIP line a real-data test emits when the pack is absent.
#[must_use]
pub fn pack_skip_report(root: &Path, test_name: &str) -> String {
    format!("SKIP {test_name}: install-root absent ({})", root.display())
}

/// Resolve the data folder for a real-data test. An absent pack prints
/// the named SKIP line and yields `None`; a present pack must pass the
/// artifact check, so a gap fails the test instead of skipping (issue
/// #906).
#[must_use]
pub fn pack_dir_for_test(root: &Path, test_name: &str) -> Option<PathBuf> {
    let Some(data_dir) = game_data_dir(root) else {
        println!("{}", pack_skip_report(root, test_name));
        return None;
    };
    require_pack_artifacts(&data_dir, test_name);
    Some(data_dir)
}

/// Fail when a present pack lacks an artifact the file-format guards
/// read. The 14-chart floor is the small-install invariant already
/// pinned by the bit-26 sweep; a wider pack only raises it.
fn require_pack_artifacts(data_dir: &Path, test_name: &str) {
    for name in ["Interface1.opi", "Playing1.opi", "avatar.opa"] {
        let path = data_dir.join("Image").join(name);
        assert!(
            path.is_file(),
            "PACK GAP {test_name}: missing {}",
            path.display()
        );
    }
    let music_dir = data_dir.join("Music");
    assert!(
        music_dir.is_dir(),
        "PACK GAP {test_name}: missing {}",
        music_dir.display()
    );
    let chart_count = std::fs::read_dir(&music_dir)
        .unwrap_or_else(|error| panic!("PACK GAP {test_name}: {music_dir:?}: {error}"))
        .filter_map(Result::ok)
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "ojn"))
        .count();
    assert!(
        chart_count >= 14,
        "PACK GAP {test_name}: expected at least 14 charts, found {chart_count}"
    );
}

/// True when two root spellings name one directory. An absent root
/// falls back to an absolute spelling, never to the bare relative path.
#[must_use]
pub fn same_root(left: &Path, right: &Path) -> bool {
    resolve_root(left) == resolve_root(right)
}

fn resolve_root(root: &Path) -> PathBuf {
    root.canonicalize()
        .unwrap_or_else(|_| std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_override_wins_over_the_checkout_fallback() {
        let explicit = Path::new("/tmp/o2jam-explicit-root");
        assert_eq!(root_from_override(Some(explicit.as_os_str())), explicit);
    }

    #[test]
    fn empty_override_falls_back_to_the_checkout_root() {
        assert_eq!(
            root_from_override(Some(OsStr::new(""))),
            checkout_install_root()
        );
    }

    #[test]
    fn unset_override_falls_back_to_the_checkout_root() {
        assert_eq!(root_from_override(None), checkout_install_root());
    }

    #[test]
    fn a_manifest_directory_names_its_checkout_root() {
        let manifest_dir = Path::new("/other-checkout/crates/o2jam-file");
        // The helper joins, it does not normalise: `crates/<crate>/../..`
        // is the checkout root once the filesystem resolves the hops.
        assert_eq!(
            checkout_root_from_manifest_dir(manifest_dir),
            manifest_dir.join("../..")
        );
    }

    /// Regression 2026-11-30: a client launched from `target/<profile>/<bin>`
    /// has no `CARGO_MANIFEST_DIR`, so the fallback root must come from
    /// walking up from the executable. Before this, it resolved to
    /// `<cwd>/../..`, found no archives, and the client painted fallbacks.
    #[test]
    fn a_binary_under_target_finds_its_own_checkout_root() {
        let root = temp_checkout("client-under-target");
        let bin_dir = root.join("target/debug");
        std::fs::create_dir_all(&bin_dir).unwrap();
        assert_eq!(
            find_checkout_root(&bin_dir).as_deref(),
            Some(root.as_path())
        );
        std::fs::remove_dir_all(&root).ok();
    }

    /// The real client is launched as `target/release/recomp2jam` with the
    /// working directory set to the checkout, and no `CARGO_MANIFEST_DIR`.
    /// Walking up from that binary must land on this checkout.
    #[test]
    fn this_checkout_is_found_from_its_target_directory() {
        let exe_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/release");
        let root = find_checkout_root(&exe_dir).expect("a checkout root above target/release");
        assert!(root.join("Cargo.toml").is_file(), "{root:?}");
        assert!(root.join("crates").is_dir(), "{root:?}");
    }

    /// The regression itself, through the production route chooser: no
    /// manifest directory, an executable under `target/release`, and a
    /// working directory that is not a checkout. Before the fix this
    /// resolved `<working dir>/../..` and the client painted fallbacks.
    #[test]
    fn a_launched_client_without_a_manifest_dir_uses_its_executable() {
        let root = temp_checkout("launched-client");
        let executable = root.join("target/release/recomp2jam");
        let working_dir = std::env::temp_dir();
        assert_eq!(
            checkout_root_for(None, Some(&executable), Some(&working_dir)),
            root
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_manifest_directory_still_wins_over_the_executable() {
        let executable = Path::new("/some-checkout/target/release/recomp2jam");
        assert_eq!(
            checkout_root_for(
                Some(OsStr::new("/other/crates/o2jam-file")),
                Some(executable),
                None
            ),
            checkout_root_from_manifest_dir(Path::new("/other/crates/o2jam-file"))
        );
    }

    #[test]
    fn a_working_dir_with_game_data_is_the_root_without_a_manifest_dir() {
        let root = data_route_root("data-route-workdir");
        let working_dir = root.join("work");
        make_game_data(&working_dir, "O2Jam");
        assert_eq!(data_root_for(None, None, Some(&working_dir)), working_dir);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn an_executable_ancestor_with_game_data_is_the_root_without_a_manifest_dir() {
        let root = data_route_root("data-route-exe-ancestor");
        let data_home = root.join("home");
        make_game_data(&data_home, "o2jam");
        let working_dir = root.join("work");
        std::fs::create_dir_all(&working_dir).unwrap();
        let executable = data_home.join("one/two/three/recomp2jam");
        assert_eq!(
            data_root_for(None, Some(&executable), Some(&working_dir)),
            data_home
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_manifest_dir_route_wins_over_a_working_dir_with_game_data() {
        let root = data_route_root("data-route-manifest-wins");
        let checkout = root.join("checkout");
        make_game_data(&checkout.join("install-root"), "O2Jam");
        let working_dir = root.join("work");
        make_game_data(&working_dir, "O2Jam");
        let manifest_dir = checkout.join("crates/o2jam-file");
        let expected = checkout_root_from_manifest_dir(&manifest_dir).join("install-root");
        assert_eq!(
            data_root_for(Some(manifest_dir.as_os_str()), None, Some(&working_dir)),
            expected
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_manifest_dir_without_game_data_is_not_rescued_by_the_data_routes() {
        let root = data_route_root("data-route-manifest-no-rescue");
        let checkout = root.join("checkout");
        std::fs::create_dir_all(checkout.join("crates/o2jam-file")).unwrap();
        let working_dir = root.join("work");
        make_game_data(&working_dir, "O2Jam");
        let data_home = root.join("home");
        make_game_data(&data_home, "o2jam");
        let executable = data_home.join("bin/recomp2jam");
        let manifest_dir = checkout.join("crates/o2jam-file");
        let expected = checkout_root_from_manifest_dir(&manifest_dir).join("install-root");
        assert_eq!(
            data_root_for(
                Some(manifest_dir.as_os_str()),
                Some(&executable),
                Some(&working_dir)
            ),
            expected
        );
        std::fs::remove_dir_all(&root).ok();
    }

    // OPEN: the no-data-anywhere fallback is our own rule, not 7.55 behaviour.
    // next evidence step: #1174 keeps the runtime resolution pinned; #916 tracks the inert-guard policy.
    #[test]
    fn with_no_data_anywhere_the_fallback_names_the_working_dirs_install_root() {
        let root = data_route_root("data-route-nothing");
        let working_dir = root.join("work");
        std::fs::create_dir_all(&working_dir).unwrap();
        let executable = root.join("bin/recomp2jam");
        assert_eq!(
            data_root_for(None, Some(&executable), Some(&working_dir)),
            working_dir.join("install-root")
        );
        std::fs::remove_dir_all(&root).ok();
    }

    fn data_route_root(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("o2jam-{tag}-{}", std::process::id()))
    }

    fn make_game_data(root: &Path, folder: &str) {
        std::fs::create_dir_all(root.join(folder).join("Image")).unwrap();
    }

    // OPEN: the fallback root's no-checkout case is our own rule, not 7.55 behaviour.
    // next evidence step: #1174 keeps the runtime resolution pinned; #916 tracks the inert-guard policy.
    #[test]
    fn a_directory_outside_a_checkout_has_no_root() {
        let dir = std::env::temp_dir().join(format!("o2jam-no-checkout-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(find_checkout_root(&dir).is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A minimal checkout in the system temp dir: `Cargo.toml` plus `crates/`.
    fn temp_checkout(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("o2jam-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(root.join("crates")).unwrap();
        std::fs::write(root.join("Cargo.toml"), "[workspace]\n").unwrap();
        root
    }

    #[test]
    fn lowercase_data_folder_is_recognised() {
        let root = data_folder_fixture("lowercase", "o2jam");
        assert!(root_has_game_data(&root));
        std::fs::remove_dir_all(&root).expect("remove fixture");
    }

    #[test]
    fn uppercase_data_folder_is_recognised() {
        let root = data_folder_fixture("uppercase", "O2Jam");
        assert!(root_has_game_data(&root));
        std::fs::remove_dir_all(&root).expect("remove fixture");
    }

    #[test]
    // OPEN: this negative assertion is not yet exe-pinned.
    // next evidence step: statics pin + live-input guard; re-pin against the exe per #916.
    fn root_without_a_data_folder_has_no_game_data() {
        let root = std::env::temp_dir().join("o2jam-data-root-empty-probe");
        std::fs::create_dir_all(&root).expect("fixture root dir");
        assert!(!root_has_game_data(&root));
        std::fs::remove_dir(&root).expect("remove fixture");
    }

    #[test]
    fn roots_with_a_parent_component_compare_equal_when_present() {
        let root = std::env::temp_dir().join("o2jam-same-root-probe");
        std::fs::create_dir_all(root.join("child")).expect("fixture child dir");
        let indirect = root.join("child/..");
        assert!(same_root(&root, &indirect));
        std::fs::remove_dir_all(&root).expect("remove fixture");
    }

    fn data_folder_fixture(name: &str, folder: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("o2jam-data-root-{name}-probe"));
        std::fs::create_dir_all(root.join(folder)).expect("fixture data dir");
        root
    }
}
