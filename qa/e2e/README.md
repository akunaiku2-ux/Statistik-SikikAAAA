# Independent native bridge instrumentation

`ci-e2e.yml` copies the independent test to the Android test source set and runs
it on an x86_64 emulator with hardware KVM on relevant main pushes, schedule,
or dispatch. Candidate dispatch uses the same PLATFORM test against an immutable
candidate SHA. The strict XML verifier requires exactly one passed record for
all eight tests, and rejects failures, errors, skips, duplicates, and absent evidence.
Suite-level failure/error/skipped elements are rejected even without counters;
when a suite declares a `tests` count it must equal its descendant testcase
records. This is a fail-closed evidence gate, not test identity deduplication.

The original test loads `NativeEngineGateway` through `EngineGatewayLoader`,
loads the embedded survey sample, and runs a real summary. The second imports a
small CSV, marks a user-missing value, applies OR and replacement AND compound
filters, checks hand-calculated selected-marker summaries, rejects a typed error,
checks raw rows, and exercises undo/redo. A third tests frequency-weighted grouped summaries against explicitly replicated observations, typed group keys, invalid weight edits, clear/undo and raw-row preservation.
A fourth verifies zscore, square, lag, malformed-expression rejection and history with an active filter over raw cases. A fifth tests typed recode, both fallback modes, system/user missing, typed and signed-zero rejection, and history. A sixth checks indicators, reference omission, missingness, name collisions and raw-case discovery with active filter/weight. A seventh tests multi-key sorting, stable ties, missing-last behavior, filter/weight alignment and undo/redo with a hand-calculated weighted summary. An eighth checks numeric and nonnumeric column profiles, system/user-missing accounting, sparkline bins, exact CSV/HTML/LaTeX Booktabs output, Unicode/escaping, JSON envelopes, and standard error codes without changing raw rows. All use the real Android/JNI path, not a fake gateway. Expected summaries are
computed by hand; assertions use absolute tolerance 1e-10.

PR compilation is not runtime evidence. A passing emulator test is not proof for
physical arm64, every operation, UI behavior, ANR freedom, or distribution.
Consult exact source SHA, run, XML and acceleration before asserting a pass.
