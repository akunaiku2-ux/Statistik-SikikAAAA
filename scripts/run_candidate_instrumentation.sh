#!/usr/bin/env bash
# Run from the candidate Android project. Each mode owns a separate CI run.
set -euo pipefail
case "${NATIVE_SMOKE:-}" in
  true)
    exec bash ./gradlew --no-daemon --console=plain :app:connectedDebugAndroidTest \
      -Pandroid.testInstrumentationRunnerArguments.class=id.statforge.platforme2e.NativeEngineSmokeTest
    ;;
  false)
    exec bash ./gradlew --no-daemon --console=plain connectedDebugAndroidTest
    ;;
  *) echo 'NATIVE_SMOKE must be explicitly true or false' >&2; exit 2 ;;
esac
