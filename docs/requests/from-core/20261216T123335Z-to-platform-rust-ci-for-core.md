# CORE → PLATFORM: Rust CI gate for `rust-core/**`

- **Date:** 2026-12-16 (UTC)
- **Context:** CORE PR #11 (`[CORE] Add five-crate C1 skeleton with cooperative cancellation`) adds a Cargo workspace and tests. The current sandbox has no `cargo`, so it cannot compile, run rustfmt, clippy, or execute Rust tests locally.
- **Evidence:** PR #11 checks completed successfully for Guard (`guard`, `ownership`, `actionlint`), but there is no Rust check. The repository currently has only `ci-contract.yml`, `ci-guard.yml`, and `ci-oracle.yml`; the latter workflows do not run Rust workspace gates for this diff. The PR head is `f46bf48` at the time of this request.
- **Requested outcome:** Please add or enable a PLATFORM-owned CI job triggered when `rust-core/**` changes, running `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo deny check` when the repository policy/configuration is present, on a supported host toolchain. If Android target/toolchain checks are out of scope for this job, report them separately rather than treating host tests as evidence for NDK/16 KB alignment.
- **Acceptance criteria:** A new check appears on PR #11 and reports its exact head SHA; formatting, clippy, workspace tests, and configured license validation run there. Failures should include diagnostics that CORE can fix on its branch. This request does not ask PLATFORM to change CORE-owned files or mark C1 complete.
- **Fallback:** CORE has already run syntax parsing, TOML/path checks, Python source-level checks, and repository Guard/schema suites. These do not replace Rust compilation/tests; C1 remains explicitly incomplete pending the required evidence.

The `for:platform` label is absent from the current repository label list, so this request is recorded in CORE-owned `docs/requests/from-core/` under the non-blocking communication fallback.
