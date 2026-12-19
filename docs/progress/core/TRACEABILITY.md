# CORE requirements traceability — interim

This is an interim map, not the B.11 final audit. Evidence is bounded to the named commit/run; historical evidence does not prove the current PR head.

| Requirement / task | Owned implementation or record | Current evidence and remaining gap |
|---|---|---|
| A.0 exact master-prompt persistence | `docs/agents/core/MASTER_PROMPT.md` | Byte-identical to supplied file; SHA-256 `68a5a1fcda8eb5afadef32503fbaa2c57e06404a964bb74758f01a811e61f931`; 67,562 bytes, end marker verified. The legacy CORE prompt path `docs/progress/core-master-prompt.md` is synchronized byte-for-byte to the same prompt. |
| A.3.2 serial execution and task status | `docs/progress/core/LEDGER.md`, `JOURNAL.md` | Full 54-row B.13 ledger initialized. C-002 only is `IN_PROGRESS`; C-001 marked done narrowly as bootstrap audit; later tasks TODO. |
| A.3.4 evidence honesty | `docs/progress/core/JOURNAL.md` | PR #208 Rust run 50436816713 green. Quick-subset run 50436816721 fails only at coverage-validation step after the preceding adapter/test/probe steps passed. No passing claim for the quick subset. On engine-source head `78c56d2`, Rust/Android/compile/native-prerequisites and other listed checks passed, while `native-engine` and report-regression skipped. On latest documentation head `ee8c45b`, Rust, Android, compile-test, native-prerequisites, performance, runtime-license-audit, schema, script-contract, and actionlint passed; quick-subset, guard, and ownership failed; native-engine and report-regression skipped. |
| A.4 CORE write ownership | Current branch diff; `.github/ownership.yml` base policy | CORE followed the supplied prompt and wrote only CORE-owned documentation, but base ownership map has not yet admitted `docs/agents/core/**` and `docs/progress/core/**`. Guard and ownership run 50437425618 fail on these policy paths; Issue #219 asks PLATFORM to align base policy and guard tests. No `qa/**`, `tools/**`, `.github/**`, Android, or PLATFORM paths were modified by CORE. |
| B.10 / genuine quick engine-probe comparison | PLATFORM-owned `qa/engine-probe/**`, workflow, fixtures | Current quick subset supports direct OLS, summary, and explore fixtures. Rust dispatch includes 19 implemented methods; 16 additional methods need real bounded adapters/fixtures before fail-closed subset coverage can pass. Requested in PLATFORM issue #218. |
| B.13 C-001 environment/ADR | `docs/adr/CORE-0001-arsitektur.md` | CORE-0001 addendum records current tool availability, own `stat-linalg`, explicit non-adoption of Polars/XLSX with pinned GitHub source metadata, and UniFFI 0.33.0. Exact-head runs 50437425616 (Rust), 50437425642 (Android), and 50437425635 (native prerequisites) passed on `d6a601b1cbfbf0d2049b3e2067afcb276d3fa5cd`; no device/JNI or distribution approval claimed. |
| B.13 C-002 walking skeleton | `rust-core/stat-ffi/src/lib.rs`, `stat-engine`, PR #208 | All global/session/job UniFFI entrypoints in A.7.1 have FFI wrappers. Bounded support is honest but incomplete: open/save are CSV/TSV only; `dataset_apply` implements a bounded set of operations; scripts are a read-only subset; `.splsm` and `.sforge` are supported subsets; `.wf1`, Parquet, SAV/ZSAV, DTA, and XLSX remain unavailable. Registry includes every ID with implemented/planned states. Exact-head Rust run 50438353740 passed on `95450f35158cafa85a19921044589a5bf1e730e0`; quick coverage and base ownership checks fail on that head. C-002 remains `IN_PROGRESS`. |
| B.11 / final Completion Audit | This matrix and CORE docs | Not complete. C1/C2 and C3–C7 remain open; no final two-round audit or `FINAL_REPORT.md` claimed. |

## A.7.1 interface audit — bounded surface, not full C1 support

| Contract entrypoint | CORE implementation / result | Remaining limit |
|---|---|---|
| `engine_info`, `list_methods`, `list_sample_datasets`, `new_session` | `ffi_engine_info`, `ffi_list_methods`, `ffi_list_sample_datasets`, `ffi_new_session`; panic boundary present | `git_sha` is `unknown` unless build provenance is injected; Issue #190 remains open. |
| `dataset_open`, `load_sample_dataset` | `ffi_dataset_open`, `ffi_load_sample_dataset`; CSV/TSV import and embedded samples | Parquet/SAV/ZSAV/DTA/XLSX/project import are not implemented by this path; errors are explicit. |
| `dataset_rows`, `dataset_column_profile` | `ffi_dataset_rows`, `ffi_dataset_column_profile`; windowed rows, missing/unique/basic stats/sparkline | Bounded host/in-memory behavior only. |
| `dataset_apply`, `dataset_undo`, `dataset_redo` | `ffi_dataset_apply`, undo/redo; typed bounded operations, reversible history | Not the complete advertised transform family; no imputation family. |
| `dataset_save` | `ffi_dataset_save`; atomic CSV/TSV publication | Parquet/SAV/ZSAV/DTA/XLSX export not implemented. |
| `validate_request`, `run_method` | `ffi_validate_request`, `ffi_run_method`; typed validation and real dispatch for implemented IDs; planned IDs fail honestly | Only implemented catalog IDs execute numerically. |
| `run_script` | `ffi_run_script`; read-only parsed subset, one Result, snapshot revision | Not a full Stata/SPSS/EViews interpreter; script registry IDs remain planned. |
| `model_import` | `ffi_model_import`; bounded `.splsm` structural import | `.wf1` remains not implemented; this is not SEM estimation. |
| `project_save`, `project_open` | `ffi_project_save`, `ffi_project_open`; bounded `.sforge` stored-manifest subset, dataset-bound | No Parquet payload or cross-session dataset persistence; not B.4-compliant full project support. |
| `export_table` | `ffi_export_table`; CSV, HTML, LaTeX `booktabs` | Bounded table schemas only. |
| `Job.poll`, `Job.cancel` | `ffi_poll`, `ffi_cancel`; persistent result polling and cooperative cancellation | Timing guarantee is bounded by the actual algorithm checkpoints, not Android-device runtime evidence. |

This crosswalk is from source inspection, not proof that every format or downstream platform behavior is complete. The Rust workspace test and Android/native-prerequisite runs on exact head `95450f35158cafa85a19921044589a5bf1e730e0` passed, but `native-engine` was skipped, and the separate quick-subset/ownership blockers remain. C-002 stays active until all task-specific acceptance is met; future codec/profile tasks remain serially gated in the ledger.

## Quick-subset evidence detail

- PR #208 engine-source head: `78c56d24adc4e96beb301c7f706395a643a55c95`; repeated quick-run documentation head: `2fd4a87963c7979de6e21e4d387a24c0fbb0a4be`; latest documentation branch head before this update: `95450f35158cafa85a19921044589a5bf1e730e0`.
- Rust check: [run 50436816713](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50436816713), observed success.
- Quick PR oracle: [run 50436816721](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50436816721), observed failure at `Verify quick-subset coverage fails closed`; annotation is generic. `gh run view --log-failed` and artifact download returned EOF, so detailed stdout/report was unavailable.
- The checker code explicitly errors for an implemented method outside its subset, missing adapters, missing fixtures/reports, or non-pass reports. The catalog/dispatch source contains 19 implemented methods, while the quick map names OLS, summary, and explore. The exact triggering method list is not available from the failed artifact and is intentionally not invented here.
- Repeat on docs-only current head: [run 50437316173](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50437316173), same single failed coverage-validation step.
- Cross-agent work request: [Issue #218](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/218), assigned `for:platform`.
