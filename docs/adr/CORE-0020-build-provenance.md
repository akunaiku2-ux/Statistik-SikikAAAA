# ADR CORE-0020: build-time source provenance for `engine_info().git_sha`

- **Date:** 2026-12-19 (UTC)
- **Status:** accepted, implementation in PR
- **Owner:** CORE
- **Addresses:** Issue #190

## Context

A.7.1 includes `git_sha` in the engine-info shape, and every status report needs to name the exact source of the binary it describes. The field was produced with `option_env!("GIT_SHA").unwrap_or("unknown")`, and nothing in the tracked Cargo configuration or the workflows set `GIT_SHA`, so an ordinary build reported `unknown`. A caller that wants the exact source identity then has to trust an out-of-band claim instead of the artifact.

The two candidate channels have different owners: the value can be derived at build time inside `rust-core/stat-ffi` (CORE territory), or injected by the job environment (`.github/workflows`, PLATFORM territory). A mechanism that only works when another agent edits a workflow would leave the defect open, and a mechanism that replaced the reported commit with the workflow control SHA would be wrong: a workflow SHA identifies the job definition, not the candidate source.

## Decision

1. **A build script derives the value; the environment may override it.** `rust-core/stat-ffi/build.rs` resolves provenance once, in this precedence:
   1. an explicit `GIT_SHA` in the build environment, but only when it is a full 40-character hexadecimal commit hash;
   2. the `HEAD` of the repository that contains the workspace, read with `git -C <root> rev-parse HEAD` while compiling;
   3. the literal `unknown`.
2. **The value and its origin are separate.** The script exports `STATFORGE_GIT_SHA` and `STATFORGE_GIT_SHA_ORIGIN` (`environment`, `git`, or `unknown`). The library re-exports them as `SOURCE_SHA` and `SOURCE_SHA_ORIGIN` and keeps writing `SOURCE_SHA` into the frozen `git_sha` field, so the A.7.1 shape and the versioned contract do not change.
3. **`unknown` is intentional and bounded.** It means the source had no Git metadata, or the machine had no working `git`. It is not a fallback for a failed lookup that a caller can ignore: the origin constant makes the case explicit, and a caller that requires exact provenance must reject `unknown` rather than substitute the workflow SHA.
4. **The build never fails over provenance.** Provenance is reporting metadata. A missing `git` binary, a shallow or unreadable repository, or a placeholder value must not block compilation, including the Android and probe builds that do not have the same environment as CI.
5. **Only a full commit is accepted.** A branch name, a short hash, `HEAD`, `undefined`, or an empty string is not provenance; the script rejects the override and falls through to the repository lookup. The value is lowercased so a caller can compare it byte-for-byte with `git rev-parse`.
6. **The script reruns when the checkout moves.** `rerun-if-env-changed=GIT_SHA` plus `rerun-if-changed` on `.git/HEAD` (or on the `.git` file in a worktree) prevents an incremental build from keeping a stale commit.

## Verification

- `engine_info_reports_the_source_commit_recorded_at_build_time` parses the real `engine_info()` JSON, checks that `git_sha` equals `SOURCE_SHA`, and requires `environment`/`git` origins to carry a full commit hash while `unknown` must carry exactly the placeholder.
- `a_checked_out_build_records_a_commit_instead_of_the_placeholder` asserts the checkout case: when `../../.git` exists, the origin must not be `unknown` and the value must be a full commit hash. That is what makes the hosted run evidence meaningful, because the CI job compiles from a checkout.
- The hosted Rust job is the exact-build evidence: a green run means the code compiled, the script resolved a commit, and both tests passed on that commit.

## Consequences

- A build from a checkout now reports the real commit, so `engine_info().git_sha` can be compared with `git rev-parse HEAD` of the source that produced the artifact.
- An injected environment (`GIT_SHA=<candidate>`) still wins, which is what a future release job needs when it builds a candidate commit that differs from the checked-out tree; that injection is PLATFORM's decision and remains optional.
- Source archives and machines without `git` keep compiling and report `unknown` with an explicit origin, so no downstream consumer is silently misled.
- The build script adds one `git` invocation on a cold build and none when the override is present. It stays inside `rust-core/stat-ffi`, so no other agent's path is touched.
