# APP Requirements Traceability — CHARTER v2.0.0

| Requirement | Implementation / evidence | Status and limitation |
|---|---|---|
| Master prompt persistence | `docs/agents/app/MASTER_PROMPT.md`; `/tmp/MASTER_PROMPT_APP.md`; 58,799 bytes; marker and heading counts checked; SHA-256 `6d3144434fb1b4b4e1bb2dcf187e356b6bb26259f2b52bfaf60d6d524d1d5a5f` | Saved exactly from attachment. Legacy v1 files remain unchanged outside the v2 APP write region. |
| A-001–A-012 foundation | Design references, ADR-0001, Gradle modules, EngineGateway, design system and common helpers | DONE based on committed source/docs and hosted checks recorded in existing progress docs. |
| A-013 app shell | `MainActivity.kt`, `StatForgeScreen.kt`, pill/rail navigation and predictive-back tests | IN_PROGRESS: phone bar/expanded rail and back behavior exist, but a source audit found no split-pane layout. This is the active serial task. |
| A-014–A-016 prior implementation evidence | Walking skeleton, grid, inspector and CI/test records in existing progress files | Existing code/evidence is retained, but these are TODO until the strict serial ledger reaches and closes them; no claim is inferred from the current A2 runs. |
| A-016 Data Studio inspector | `ColumnInspector.kt`, Compose inspector tests, measurement controller and UI checks | Existing implementation/evidence retained, but TODO under the serial ledger until A-013 through A-015 close. |
| A-017 Data Studio operations/history | `WorkspaceController.kt`, operation dialog/parser/controller tests; `NativeMeasureHistoryTest.realBridgeSetMeasureUndoRedoRestoresMetadataAndPreservesRows` | Existing real-JNI evidence: run `50435783055`, SHA `813d1633e89c8d860a222f800fee61d0551e72c7`, 99/0/0/0 XML on x86_64 hardware-KVM. Validates set_measure history and row preservation, not all operation families or physical ARM64. A-017 is TODO until serial prerequisites close. |
| A-018 data I/O | SAF selected test `WorkspaceUiTest.datasetImportAndExportUseTheSelectedSafDocuments` | Run `50369514345` passed one selected CSV round-trip on `e6703ab`; does not establish all-format support. |
| A-019–A-040 | See `docs/progress/app/LEDGER.md` | TODO. Product completion, device/accessibility/performance evidence, final audits, and report remain open. |
| PR / issue state | PR #99; Issue #209 | PR #99 OPEN; Issue #209 OPEN. The latest validated code/test SHA is `813d1633e89c8d860a222f800fee61d0551e72c7`; later documentation updates do not change `android-app`. |
