# APP Work Journal

Append-only record for the APP charter v2.0.0 migration and current serial work.

## 2026-12-19 — charter refresh and A-017 evidence

- Read the user-supplied APP master prompt (CHARTER v2.0.0; 58,799 bytes, 487 lines). Persisted its exact bytes at `docs/agents/app/MASTER_PROMPT.md` and `/tmp/MASTER_PROMPT_APP.md`; verified the end marker, two `# BAGIAN` headings, 14 `## A.x` headings, 10 `## B.x` headings, and byte equality of both saved copies. Its SHA-256 is `6d3144434fb1b4b4e1bb2dcf187e356b6bb26259f2b52bfaf60d6d524d1d5a5f`.
- Existing `docs/master-prompts/02-AGEN-2-APP-android-ui.md` and root `MASTER-PROMPT-APP.md` carry CHARTER v1.0.0. The v2.0.0 prompt is stored at its designated `docs/agents/app/MASTER_PROMPT.md` path; legacy files were not edited because they are outside the v2 APP write region. The current checkout is the already-open PR #99 branch; branch switching/bootstrap-PR merge was not performed because the session branch is fixed and PR #99 is the active workstream.
- Audited PR #99 at head `f27642e` (OPEN), Issue #209 (OPEN), and current code candidate `813d1633e89c8d860a222f800fee61d0551e72c7`. New `NativeMeasureHistoryTest.realBridgeSetMeasureUndoRedoRestoresMetadataAndPreservesRows` passed via exact-target run `50435783055`, x86_64 hardware-KVM, 99 passed / 0 failure / 0 error / 0 skipped XML records. App integration, debug release-flow, and package audit passed. PR checks on the code/test SHA passed except `native-engine` skipped.
- Added a 40-task ledger from B.9 and this journal/traceability. A-017 is the only `IN_PROGRESS` task; no full A2 or APP DoD completion is claimed. Supporting legacy evidence remains in `docs/progress/app.md` and `docs/progress/app-traceability.md`.

## 2026-12-19 — serial ledger audit correction

- Re-read B.9 in order against actual shell source. Although pill/rail navigation, predictive back, and the missing-engine screen exist, `rg` found no split-pane implementation. Consequently A-013 is the only `IN_PROGRESS` task; A-014 onward are TODO in the serial ledger, with their existing code and test evidence retained as notes rather than advanced statuses. The recent A-017 JNI measure-history pass remains valid evidence but does not make A-017 the active task until prerequisites close.
- Current source: PR #99 head `f27642ec359c5eee0fc247c317c53940a83a6e37`; branch and PR status remain as supplied. No branch switch, new branch, or PR merge is attempted.

## 2026-12-19 — A-013 implementation plan

- Acceptance focus: preserve compact phone pill navigation, use the existing rail from medium width onward, and add a real list/detail split only at expanded width (>=840dp). In Data Studio, a selected column becomes a persistent inspector pane beside the virtualized grid; medium/compact widths keep the existing modal sheet. Width classification is derived from live Compose constraints so resize changes presentation without stale Activity configuration.
- Test first: extend the instrumented adaptive-screen coverage to exercise a selected column at expanded width, assert the side pane, then resize compact and assert the sheet path. Keep existing navigation target-size and selection assertions. Run the full Android check and exact-target x86_64 instrumentation via GitHub Actions before marking A-013 complete.

## 2026-12-16 — A-013 implementation and evidence pending

- Reconciled the ledger against the current serial directive and A-013 source audit: A-013 is the sole `IN_PROGRESS` item; A-014–A-040 remain `TODO`. The earlier real-JNI A-017 run remains historical scoped evidence only, not grounds to activate A-017 or claim A2 completion. Corrected the stale serial-summary line in `LEDGER.md`.
- Implemented width classes from live `BoxWithConstraints` width (compact <600dp, medium 600–<840dp, expanded >=840dp). Medium keeps the navigation rail and Data Studio's modal inspector; expanded adds a virtualized table / column-detail split pane, with an explicit action to open the full inspector sheet. Added English and Indonesian strings and an instrumented test that selects a column at 840dp, checks the side pane and no sheet, then resizes to 320dp and checks the compact sheet.
- `git diff --check` passed. A local `./gradlew testDebugUnitTest lintDebug assembleDebug` attempt did not start: this environment has no `java` command/JAVA_HOME, so it ran no tests. The first GitHub Actions dispatch (`50437904353`) used a mistyped target SHA and failed immutable-target validation; it did not test the candidate. Correct exact-target run `50437993356` validated `b66d5cae42a44bd041f3970b4dcf03cf3e42536a` but found a Kotlin scope error (`AnalyzeScreen` unresolved) due to a missing brace around the new split layout. The build failed, so instrumentation was not executed (skipped, not passed). Fixed the scope and will rerun hosted Android checks plus x86_64 instrumentation; A-013 remains in progress.
