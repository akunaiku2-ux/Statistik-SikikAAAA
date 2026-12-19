# PLATFORM Work Ledger — Charter v2.0.0

Sumber tugas: `docs/agents/platform/MASTER_PROMPT.md`, SHA-256 `8aca92bf7362b543c7d09e9389831e4488e0fc5a44afe67956acf8e5e8edf69a`.

Aturan: serial; hanya satu `IN_PROGRESS`. Status `DONE` hanya dengan bukti acceptance pada sumber kebenaran repo/GitHub. Tugas historis yang sudah ada akan diaudit ulang terhadap kriteria v2 sebelum ditandai selesai.

| ID | Tugas | Kriteria selesai | Status | Bukti / catatan |
|---|---|---|---|---|
| P-001 | Audit repo, sandbox, kapabilitas GitHub | Stack, workflows, repo visibility, `gh` auth/permissions, kuota; ADR PLATFORM-0001 diperbarui. | DONE | `gh auth status` authenticated; repo API `private=false`, default `main`, permissions admin/maintain/push/pull/triage. 14 workflows; Rust/Cargo, Gradle/Kotlin, R, Python; 14/14 timeout; cache refs gradle setup v5, rust-cache v2, setup-r v2. ADR and blockers updated. Actions permissions and branch protection endpoints return 403 `Resource not accessible by integration`, documented. Current branch fixed by Arena. |
| P-002 | PR optimasi CI/CD | B.3 seluruhnya diaudit; perubahan workflow/caching, trigger/concurrency/permissions/path/retention/job names; PR merged dan CI terbukti. | DONE | PR #217 merged 2026-12-19 as `16039addc3b66776410a6c63c16cc8dfbad70594`; exact tested head `e9e298e8e8036d49fd0ffba90bf3b9f627b03eeb`. Hosted Guard/actionlint/ownership, Rust, Android, native prerequisites, contract, quick-oracle, release-flow validation, and cross-agent checks passed (runs 50438329934, 50438329957, 50438329976, 50438329933, 50438329942, 50438329926, 50438329947, 50438330046); native-engine, app instrumentation, core oracle, release execution skipped by design. Local validator and YAML parse 14/14; 29 targeted tests passed. Prompt/progress paths were kept local through P-002 because base policy excluded them; P-004 merged the ownership migration and P-003 is now publishing them. |
| P-003 | Pengaturan repo, label, templat, berkas akar | Repo setting/labels/templates dan file akar B.6; Apache-2.0 ADR; izin kurang dicatat. | BLOCKED_EXTERNAL | Permitted setup and exact prompt/memory/root policy files merged in PR #225 at `f1b7ccd4330f163b4640fc7e655e29b3013e73af`; exact head `c27f4d9b3cf13dc3b21e9066098e89f999b7fbc7` passed Guard/actionlint/ownership run `50439740087`. PR #222 templates and PR #223 policy migration also merged; role labels created. Remaining external-only: repository settings PATCH/CLI/GraphQL mutation denied (HTTP 403); GPL-3.0 cannot be replaced by Apache-2.0 absent rights-holder authority, tracked in OPEN issue #220 and ADR PLATFORM-0002. Revisit at task boundaries and before final report. |
| P-004 | Penjaga kepemilikan jalur | Guard branch prefix + `Agent:` trailer + violation PR test, issue audit. | DONE | PR #223 squash-merged at `c61be5de55918c55448fce7a2321d2eae2d846bf` after exact final head `c34e50788ebbfa7ab86ffa65e488ad3bc7a95a51` passed hosted Guard/actionlint/ownership run `50439507174` and Rust `50439507180`; local guard test 9 passed / 16 subtests. Controlled unauthorized sentinel at `39e4b668591f1b800a1e01b218c859d6066a5e18` caused expected hosted ownership/Guard failure in `50439452457`, then was removed immediately in final passing head. Issue #221 closed after merge. |
| P-005 | Workflow `dev-*` untuk rekan | `dev-rust`, `dev-oracle`, `dev-android` dispatch tersedia, terverifikasi, summary menghasilkan bukti. | IN_PROGRESS | None existed; local additions and selector test are ready. Validator 17/17, workflows 30 passed, selector 5 passed / 3 subtests, ownership 9 passed / 16 subtests, run blocks `bash -n`, fixture selection 12 files. No hosted run or remote commit evidence yet. GitHub CLI reports both environment tokens invalid; reconnect required for push/Actions. |
| P-006 | CI kualitas repo | Guard memeriksa Conventional Commits, trailer, secret, size, cleanliness/pola terlarang sesuai B.9. | TODO | Existing ci-guard perlu pemetaan ulang terhadap B.9 v2. |
| P-007 | Charter/README/status | `docs/CHARTER.md` persis Bagian A v2; README, `scripts/status.sh`, generated `docs/STATUS.md` terkini dari LEDGER/JOURNAL/issues/catalog. | TODO | Existing status generator masih memakai progress lama; perlu penyesuaian B.9. |
| P-008 | Skema kontrak | JSON schemas A.7.3–A.7.6 dan self-validation. | TODO | Existing schema/tests perlu re-audit. |
| P-009 | Modul engine-bridge | Android build valid dengan/tanpa Rust; generated UniFFI; exact ABI mapping. | TODO | Existing bridge; latest source/CI acceptance perlu exact-SHA audit. |
| P-010 | Verifikasi 16 KB | ELF checker geïntegreed CI, rejects LOAD < 0x4000. | TODO | Existing checker/workflows perlu exact acceptance audit. |
| P-011 | Infrastruktur oracle R | R fixture schema, pinned/locked env, NIST fetcher, README. | TODO | Existing Oracle workflow; audit pins and actual current evidence. |
| P-012 | Harness | `ContractEngine`, `ReplayEngine`, `FfiEngine`, honest per-method reports. | TODO | Existing harness; re-audit interface and CI. |
| P-013 | Contract tests | Real output against schemas + registry/planned/errors/panic/cancel/determinism invariants. | TODO | Local per-suite test evidence exists but dirty worktree; exact hosted validation needed. |
| P-014 | Audit lisensi | Cargo + Gradle APK dependency audit, `THIRD_PARTY_LICENSES`, deny GPL/AGPL/LGPL in APK. | TODO | Existing work identifies missing distribution/source evidence; audit full acceptance. |
| P-015 | Oracle fixtures: general dasar | Implemented family fixtures with per-ID/profile evidence. | TODO | Existing exact-main coverage is narrow; enumerate against actual catalog. |
| P-016 | Oracle fixtures: general lanjutan | Regression, GLM, survival, etc. fixtures per implemented IDs. | TODO | TODO pending catalog audit. |
| P-017 | Oracle fixtures: time series | `econ.ts.*`, `econ.diag.*`, EViews profile. | TODO | TODO pending catalog audit. |
| P-018 | Oracle fixtures: panel/micro | `econ.panel.*`, `econ.micro.*`, `econ.post.*`, Stata profile. | TODO | TODO pending catalog audit. |
| P-019 | Oracle fixtures: causal | `causal.*` P1 fixtures. | TODO | TODO pending catalog audit. |
| P-020 | Oracle fixtures: SEM | `sem.*` P1 fixtures and compatible references. | TODO | TODO pending catalog audit. |
| P-021 | Full CI Oracle/reporting | Full main/scheduled, quick PR subset, artifacts and summary, honest coverage. | TODO | Existing R Oracle workflow, audit current design/run. |
| P-022 | Emulator E2E | Main/scheduled APK load, gateway discovery, sample, method, no ANR/crash. | TODO | Exact-main x86_64 smoke passed; v2 needs current gate/full evidence. |
| P-023 | Performance | 100k×30 and 5,000 bootstrap with baseline comparison and regression issue. | TODO | 100k×30 smoke only; baseline/bootstrap incomplete. |
| P-024 | Release workflow + readiness | `release.yml`, `release_readiness.sh`, dry-run and readiness evidence. | TODO | Release readiness tools/evidence need audit. |
| P-025 | P2 oracle families | Serial sub-tasks for P2 families as methods become implemented. | TODO | Long-lived, catalog-driven. |
| P-026 | README screenshots (optional) | Emulator CI screenshot in README. | TODO | Optional quality task; not evidenced. |
| P-027 | Continuous monitoring/expansion | Update fixtures/oracle, issues/status, guard, A.12; CORE and APP final/blocked plus all implemented fixtures green. | TODO | Active ongoing; APP full suite candidate `8159886` passed run `50424233872`, but APP final/blocked artifacts not verified. |
| P-028 | Release Readiness Gate | Run RRG, fix owned blockers; issue blockers for peer-owned items; repeat to all green. | TODO | Must not bypass unresolved peer blockers. |
| P-029 | Stable release | Only after RRG green: signed arm64 release, checksum/SBOM/provenance/notes and post-release verification. | TODO | Not started; no release gate evidence. |
| P-030 | Completion audit round 1 | Full v2 prompt/repo audit; add discovered tasks to ledger. | TODO | Prior v1 audit does not satisfy v2. |
| P-031 | Completion audit round 2 | Independent skeptical second pass. | TODO | Serial after P-030. |
| P-032 | Final report | `FINAL_REPORT.md` with mandated evidence/blocker/human-action sections. | TODO | Only after all DoD or external blockers are documented. |

## Current serial pointer

`P-001`, `P-002`, and `P-004` are DONE. P-003 is `BLOCKED_EXTERNAL` for repo-settings write access and GPL relicensing authority; revisit it at every task boundary. P-005 is the sole `IN_PROGRESS` task: implement/audit the three dev-dispatch workflows and seek hosted proof. Current GitHub auth has failed for both environment token variables; do not request or store credentials in chat.
