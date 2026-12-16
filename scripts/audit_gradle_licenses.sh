#!/usr/bin/env bash
# Resolve actual Gradle release runtime dependencies and validate POM metadata.
set -euo pipefail
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
output_dir="${1:?usage: audit_gradle_licenses.sh OUTPUT_DIRECTORY}"
mkdir -p "$output_dir"
output_dir="$(cd "$output_dir" && pwd)"
rm -f -- "$output_dir/gradle-license-metadata.json" "$output_dir/gradle-license-report.json" "$output_dir/gradle-license-gradle.log" "$output_dir/GRADLE_RUNTIME_LICENSE_INVENTORY.md"
export STATFORGE_LICENSE_METADATA="$output_dir/gradle-license-metadata.json"
set +e
(
  cd "$repo_root/android-app"
  bash ./gradlew --no-daemon --no-watch-fs --console=plain \
    --init-script "$repo_root/qa/gradle-license/audit.init.gradle" \
    :app:exportRuntimeLicenseMetadata
) > "$output_dir/gradle-license-gradle.log" 2>&1
status=$?
set -e
cat "$output_dir/gradle-license-gradle.log"
if [[ "$status" -ne 0 ]]; then
  python3 "$repo_root/scripts/summarize_build_error.py" "$output_dir/gradle-license-gradle.log" GRADLE-LICENSE
  exit "$status"
fi
python3 "$repo_root/scripts/check_gradle_licenses.py" "$STATFORGE_LICENSE_METADATA" \
  --report "$output_dir/gradle-license-report.json"
python3 "$repo_root/scripts/render_gradle_inventory.py" "$output_dir/gradle-license-report.json" \
  "$output_dir/GRADLE_RUNTIME_LICENSE_INVENTORY.md"
