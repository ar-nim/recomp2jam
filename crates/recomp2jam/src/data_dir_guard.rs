//! Guardrails for the git-ignored data directories (retro 2026-11-12).
//!
//! A tracked `extracted` symlink once merged over the git-ignored
//! `extracted/` directory; git silently replaced the directory's
//! contents and the census was lost. These tests pin the two
//! guardrails that prevent recurrence: no tracked path may shadow the
//! data dirs, and `.gitignore` must ignore their bare names (a
//! trailing-slash rule matches directories only, never symlinks).

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::process::Command;

    fn repo_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// OPEN DEVIATION: `git ls-files` check that no tracked path has
    /// top-level `install-root` or `extracted` is repository data-safety
    /// policy (retro 2026-11-12 incident), with no exe counterpart. Exe
    /// artifact identity `ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8`.
    /// seam: behavior defined entirely by a seam contract (repository
    /// CI hygiene guard; skips when git is absent). next evidence step:
    /// keep guard in CI and re-run after worktree slot changes (#916).
    #[test]
    fn no_tracked_path_may_shadow_the_git_ignored_data_dirs() {
        let out = Command::new("git")
            .args(["ls-files"])
            .current_dir(repo_root())
            .output();
        let Ok(out) = out else {
            return; // no git available here: nothing to check
        };
        if !out.status.success() {
            return; // not a git worktree (e.g. a source tarball)
        }
        let tracked = String::from_utf8_lossy(&out.stdout);
        for path in tracked.lines() {
            let top = path.split('/').next().unwrap_or(path);
            assert!(
                !matches!(top, "install-root" | "extracted"),
                "tracked path {path:?} shadows a git-ignored data directory — \
                 a merge can silently delete local data (2026-11-12 incident)"
            );
        }
    }

    /// OPEN DEVIATION: `.gitignore` must contain bare `install-root` and
    /// `extracted` lines so symlink paths are ignored, not only directory
    /// trailing-slash rules — gitignore semantics are a git tool contract,
    /// not game/exe code (exe identity `ev_ae7bfbe62771a474ecbab141cbf82d0e1dbf04f70b38f6b8d0dec5b131ca7fd8`).
    /// seam: behavior defined entirely by a seam contract (repository
    /// `.gitignore` hygiene rule). next evidence step: keep bare names
    /// alongside `worktree-setup.sh` slot symlink flow (#916).
    #[test]
    fn gitignore_bare_names_cover_symlinks_too() {
        let text =
            std::fs::read_to_string(repo_root().join(".gitignore")).expect(".gitignore readable");
        for need in ["install-root", "extracted"] {
            assert!(
                text.lines().any(|l| l.trim() == need),
                ".gitignore must carry the bare name {need:?}: a trailing-slash \
                 rule matches directories only, not symlinks"
            );
        }
    }
}
