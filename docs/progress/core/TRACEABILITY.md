# CORE requirements traceability — interim

This is an interim map, not the B.11 final audit. Evidence is bounded to the named commit/run; historical evidence does not prove the current PR head.

| Requirement / task | Owned implementation or record | Current evidence and remaining gap |
|---|---|---|
| A.0 exact master-prompt persistence | `docs/agents/core/MASTER_PROMPT.md` | Byte-identical to supplied file; SHA-256 `68a5a1fcda8eb5afadef32503fbaa2c57e06404a964bb74758f01a811e61f931`; 67,562 bytes, end marker verified. The legacy CORE prompt path `docs/progress/core-master-prompt.md` is synchronized byte-for-byte to the same prompt. |
| A.3.2 serial execution and task status | `docs/progress/core/LEDGER.md`, `JOURNAL.md` | Full 54-row B.13 ledger initialized. C-002 only is `IN_PROGRESS`; C-001 marked done narrowly as bootstrap audit; later tasks TODO. |
| A.3.4 evidence honesty | `docs/progress/core/JOURNAL.md` | PR #208 Rust run 50436816713 green. Quick-subset run 50436816721 fails only at coverage-validation step after the preceding adapter/test/probe steps passed. No passing claim for the quick subset. Current PR rollup: Android, compile-test, native-prerequisites, actionlint, ownership, performance, runtime-license-audit, schema, script-contract, guard, and Rust passed; `native-engine` and report-regression were skipped. |
| A.4 CORE write ownership | Current branch diff; `.github/ownership.yml` base policy | CORE followed the supplied prompt and wrote only CORE-owned documentation, but base ownership map has not yet admitted `docs/agents/core/**` and `docs/progress/core/**`. Guard and ownership run 50437425618 fail on these policy paths; Issue #219 asks PLATFORM to align base policy and guard tests. No `qa/**`, `tools/**`, `.github/**`, Android, or PLATFORM paths were modified by CORE. |
| B.10 / genuine quick engine-probe comparison | PLATFORM-owned `qa/engine-probe/**`, workflow, fixtures | Current quick subset supports direct OLS, summary, and explore fixtures. Rust dispatch includes 20 methods; 17 additional implemented methods need real bounded adapters/fixtures before fail-closed subset coverage can pass. Requested in PLATFORM issue #218. |
| B.13 C-001 environment/ADR | `docs/adr/CORE-0001-arsitektur.md` | CORE-0001 addendum records current tool availability, own `stat-linalg`, explicit non-adoption of Polars/XLSX with pinned GitHub source metadata, and UniFFI 0.33.0. Exact-head runs 50437425616 (Rust), 50437425642 (Android), and 50437425635 (native prerequisites) passed on `d6a601b1cbfbf0d2049b3e2067afcb276d3fa5cd`; no device/JNI or distribution approval claimed. |
| B.13 C-002 walking skeleton | `rust-core/**`, PR #208 | Partial: workspace and method dispatch exist, but A.7.1 entry points and cross-method oracle integration remain incomplete. Current exact-head Rust check passes; quick subset fails closed. |
| B.11 / final Completion Audit | This matrix and CORE docs | Not complete. C1/C2 and C3–C7 remain open; no final two-round audit or `FINAL_REPORT.md` claimed. |

## Quick-subset evidence detail

- PR #208 engine-source head: `78c56d24adc4e96beb301c7f706395a643a55c95`; repeated quick-run documentation head: `2fd4a87963c7979de6e21e4d387a24c0fbb0a4be`; latest documentation branch head before this update: `d6a601b1cbfbf0d2049b3e2067afcb276d3fa5cd`.
- Rust check: [run 50436816713](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50436816713), observed success.
- Quick PR oracle: [run 50436816721](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50436816721), observed failure at `Verify quick-subset coverage fails closed`; annotation is generic. `gh run view --log-failed` and artifact download returned EOF, so detailed stdout/report was unavailable.
- The checker code explicitly errors for an implemented method outside its subset, missing adapters, missing fixtures/reports, or non-pass reports. The catalog/dispatch source contains 20 methods, while the quick map names OLS, summary, and explore. The exact triggering method list is not available from the failed artifact and is intentionally not invented here.
- Repeat on docs-only current head: [run 50437316173](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50437316173), same single failed coverage-validation step.
- Cross-agent work request: [Issue #218](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/218), assigned `for:platform`.
