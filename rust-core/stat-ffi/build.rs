//! Bakes the source commit of this build into `engine_info().git_sha`.
//!
//! The value has one of three origins, in precedence order:
//!
//! 1. an explicit `GIT_SHA` in the build environment that is a full commit
//!    hash, which is what a job that already resolved the exact candidate
//!    commit should pass;
//! 2. the `HEAD` of the repository containing this workspace, read with
//!    `git rev-parse` while compiling;
//! 3. the literal `unknown` for a source archive without Git metadata or a
//!    machine without the `git` binary.
//!
//! The script never fails the build. Provenance is reporting metadata, so a
//! missing tool or an unreadable repository must not block compilation; the
//! caller learns the origin from `STATFORGE_GIT_SHA_ORIGIN` and decides whether
//! `unknown` is acceptable. ADR `CORE-0020` records the precedence, the
//! intentional `unknown` case, and how a caller verifies the reported value.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=GIT_SHA");
    let repository = repository_root();
    announce_repository_metadata(repository.as_deref());
    let (sha, origin) = match std::env::var("GIT_SHA").ok().and_then(full_commit_hash) {
        Some(value) => (value, "environment"),
        None => match repository.as_deref().and_then(head_commit) {
            Some(value) => (value, "git"),
            None => ("unknown".to_string(), "unknown"),
        },
    };
    println!("cargo:rustc-env=STATFORGE_GIT_SHA={sha}");
    println!("cargo:rustc-env=STATFORGE_GIT_SHA_ORIGIN={origin}");
}

/// Workspace root, but only when Git metadata sits next to it.
fn repository_root() -> Option<PathBuf> {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").ok()?;
    let root = Path::new(&manifest).ancestors().nth(2)?.to_path_buf();
    let git_entry = root.join(".git");
    git_entry.exists().then_some(root)
}

/// Reruns the script when the checkout moves, so an incremental build in the
/// same tree does not keep a stale commit.
fn announce_repository_metadata(root: Option<&Path>) {
    let Some(root) = root else {
        return;
    };
    let git_entry = root.join(".git");
    let watched = if git_entry.is_dir() {
        git_entry.join("HEAD")
    } else {
        git_entry
    };
    println!("cargo:rerun-if-changed={}", watched.display());
}

fn head_commit(root: &Path) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    full_commit_hash(String::from_utf8(output.stdout).ok()?)
}

/// Accepts only a full commit hash, so a branch name, a short hash, or an empty
/// placeholder cannot masquerade as provenance.
fn full_commit_hash(value: String) -> Option<String> {
    let trimmed = value.trim();
    let expected_length = trimmed.len() == 40;
    let hexadecimal = trimmed
        .chars()
        .all(|character| character.is_ascii_hexdigit());
    (expected_length && hexadecimal).then(|| trimmed.to_ascii_lowercase())
}
