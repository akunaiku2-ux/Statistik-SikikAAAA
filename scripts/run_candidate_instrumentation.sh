#!/usr/bin/env bash
# Run from the candidate Android project. Each mode owns a separate CI run.
set -euo pipefail
native_smoke="${NATIVE_SMOKE:-}"
filter="${ANDROID_TEST_FILTER:-}"
case "$native_smoke" in
  true)
    if [[ -n "$filter" ]]; then
      echo 'ANDROID_TEST_FILTER cannot be combined with NATIVE_SMOKE=true' >&2
      exit 2
    fi
    exec bash ./gradlew --no-daemon --console=plain :app:connectedDebugAndroidTest \
      -Pandroid.testInstrumentationRunnerArguments.class=id.statforge.platforme2e.NativeEngineSmokeTest
    ;;
  false)
    if [[ -n "$filter" ]]; then
      # Accept only an AndroidJUnitRunner class or class#method selector. Keep
      # this narrow to prevent shell/Gradle argument injection from dispatch input.
      if [[ ! "$filter" =~ ^[A-Za-z0-9_.$]+(#[A-Za-z0-9_]+)?$ ]]; then
        echo 'ANDROID_TEST_FILTER must be a fully-qualified class, optionally followed by #method' >&2
        exit 2
      fi
      exec bash ./gradlew --no-daemon --console=plain :app:connectedDebugAndroidTest \
        "-Pandroid.testInstrumentationRunnerArguments.class=$filter"
    fi
    exec bash ./gradlew --no-daemon --console=plain connectedDebugAndroidTest
    ;;
  *) echo 'NATIVE_SMOKE must be explicitly true or false' >&2; exit 2 ;;
esac
