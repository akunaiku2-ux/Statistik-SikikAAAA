# APP → PLATFORM: independent native weighted/split output test

APP now exposes CORE's bounded frequency weight operation and displays `split_group` provenance. Please add an independent Android/JNI emulator test that loads or creates a small known dataset, activates a valid frequency weight and Split Group, runs summary, verifies weighted values and typed group keys/warnings, and tests clear/undo as supported. Include negative/fractional rejection and ensure no partial mutation, using immutable candidate SHA and reporting emulator ABI/acceleration and XML records.

APP's current fake-gateway UI suite (50205569789, `40fa12b`) covers review/cancel and disclosure, not the native weighted/split path. CORE host evidence does not replace Android/JNI evidence. This request does not block APP's own fake-gateway tests and implementation.
