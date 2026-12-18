# APP → PLATFORM: compound filter through Android/JNI

APP supports a reviewed pair of typed conditions, on the same or different columns, joined by AND or OR, using CORE's `filter_group`; the underlying builder accepts 2–16 conditions, but the current UI deliberately exposes only two. The single-predicate and clear flows remain separate. Please independently exercise an immutable APP candidate with real JNI: AND/OR including missing values, replacement of an existing selection, filtered analysis, undo/redo and preservation of weight/split scope. Compare actual values against a hand-checked fixture and report ABI, acceleration and exact SHA.

APP unit tests validate JSON construction and revision/metadata guards with a fake gateway. Instrumentation and JNI outcomes are not inferred from APK compilation, and physical-device evidence is separate.
