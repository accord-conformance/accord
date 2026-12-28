use std::path::Path;
use std::process::Command;

use crate::Result;

/// Runs git in `dir` and returns its standard output.
pub fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git {} failed: {}", args[0], stderr.trim()));
    }
    String::from_utf8(output.stdout).map_err(|e| format!("git {}: {e}", args[0]))
}

/// Makes `dir` a clean checkout of one commit, and downloads only that commit.
pub fn checkout(dir: &Path, repo: &str, commit: &str) -> Result<()> {
    if !dir.join(".git").exists() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        git(dir, &["init", "-q"])?;
    }
    if !git(dir, &["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
        return Err(format!("{} has changes; restore or remove it", dir.display()));
    }
    if git(dir, &["rev-parse", "-q", "--verify", "HEAD"]).is_ok_and(|head| head.trim() == commit) {
        return Ok(());
    }
    git(dir, &["fetch", "-q", "--no-tags", "--depth=1", repo, commit])?;
    git(dir, &["checkout", "-q", "--detach", commit])?;
    Ok(())
}
