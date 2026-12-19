# APP → PLATFORM: independent recode JNI/device validation

APP now exposes a limited 16-rule subset of CORE's typed `recode`, with explicit output type, system-missing target, same-type keep/missing fallback, revision guard and returned column checks. Please run an independent real Android/JNI test on an immutable candidate with string/numeric rules, user/system missing, both fallback modes, signed-zero duplicate rejection, invalid type and undo. Compare raw output values, missing flags and metadata; report emulator ABI/acceleration and exact SHA. Physical arm64 remains distinct.

APP's fake-gateway UI run 50221136023 (`f958464`) tests review/cancel and duplicate UI rules, not native recode output. This request is non-blocking.
