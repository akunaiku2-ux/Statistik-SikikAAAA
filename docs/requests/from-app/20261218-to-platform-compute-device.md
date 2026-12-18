# APP → PLATFORM: independent computed-column JNI/device validation

APP now exposes the bounded CORE `compute` operation as an append-only column with UTF-8/input limits, explicit review, revision guard and checks on returned DatasetInfo. The UI discloses raw-order `lag`/`diff`, unweighted raw-case `zscore`, and row-level missing results.

Please exercise the real Android bridge on an immutable candidate with a small fixture, verifying expression JSON, returned metadata and row values for arithmetic, missing/domain cases, lag offset and zscore, including an active filter/split/weight where feasible; verify rejected expressions and undo without partial changes. Report emulator ABI/acceleration and XML records, and distinguish this from physical arm64 testing.

APP UI run 50216357426 (`da421a4`) uses a fake gateway; independent JNI smoke 50216360540 only loads a sample and runs summary. Neither proves compute JNI end-to-end. This request is non-blocking.
