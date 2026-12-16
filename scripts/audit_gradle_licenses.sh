#!/usr/bin/env bash
# Resolve actual Gradle release runtime dependencies and validate POM metadata.
set -euo pipefail
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
output_dir="${1:?usage: audit_gradle_licenses.sh OUTPUT_DIRECTORY}"
mkdir -p "$output_dir"
output_dir="$(cd "$output_dir" && pwd)"
rm -f -- "$output_dir/gradle-license-metadata.json" "$output_dir/gradle-license-report.json"
export STATFORGE_LICENSE_METADATA="$output_dir/gradle-license-metadata.json"
(
  cd "$repo_root/android-app"
  bash ./gradlew --no-daemon --no-watch-fs --console=plain \
    --init-script "$repo_root/qa/gradle-license/audit.init.gradle" \
    :app:exportRuntimeLicenseMetadata
)
python3 "$repo_root/scripts/check_gradle_licenses.py" "$STATFORGE_LICENSE_METADATA" \
  --report "$output_dir/gradle-license-report.json"
