use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn git_output(repository: &Path, arguments: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(arguments)
        .current_dir(repository)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }

    let value = String::from_utf8(output.stdout).ok()?;
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn normalize_commit_sha(value: &str) -> Option<String> {
    let value = value.trim();
    if !matches!(value.len(), 40 | 64) || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some(value.to_ascii_lowercase())
}

fn resolve_git_path(repository: &Path, path: &str) -> PathBuf {
    let path = PathBuf::from(path);
    if path.is_absolute() {
        path
    } else {
        repository.join(path)
    }
}

fn watch_git_metadata(repository: &Path) {
    let Some(git_directory) = git_output(repository, &["rev-parse", "--absolute-git-dir"]) else {
        return;
    };
    let git_directory = PathBuf::from(git_directory);
    println!(
        "cargo:rerun-if-changed={}",
        git_directory.join("HEAD").display()
    );

    let common_directory = git_output(repository, &["rev-parse", "--git-common-dir"])
        .map(|path| resolve_git_path(repository, &path))
        .unwrap_or_else(|| git_directory.clone());
    println!(
        "cargo:rerun-if-changed={}",
        common_directory.join("packed-refs").display()
    );

    if let Some(reference) = git_output(repository, &["symbolic-ref", "--quiet", "HEAD"]) {
        println!(
            "cargo:rerun-if-changed={}",
            common_directory.join(reference).display()
        );
    }
}

fn main() {
    let manifest_directory = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR for build scripts"),
    );
    let repository =
        git_output(&manifest_directory, &["rev-parse", "--show-toplevel"]).map(PathBuf::from);

    let commit_sha = repository
        .as_deref()
        .and_then(|repository| {
            watch_git_metadata(repository);
            git_output(repository, &["rev-parse", "--verify", "HEAD^{commit}"])
        })
        .and_then(|value| normalize_commit_sha(&value))
        .unwrap_or_else(|| "unknown".to_owned());

    println!("cargo:rustc-env=GIT_SHA={commit_sha}");
}
