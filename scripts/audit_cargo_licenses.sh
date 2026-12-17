#!/usr/bin/env bash
# Audit the locked Cargo workspace metadata before producing a native candidate.
# This does not establish which packages are in the APK or include license texts.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:?usage: audit_cargo_licenses.sh OUTPUT_DIRECTORY}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
rm -f -- "$out/cargo-metadata.json" "$out/cargo-license-check.log"
[[ -f "$root/rust-core/Cargo.lock" ]] || { echo 'Cargo.lock missing: native license metadata audit not run.' >&2; exit 1; }
set +e
cargo metadata --locked --all-features --format-version 1 --manifest-path "$root/rust-core/Cargo.toml" \
  > "$out/cargo-metadata.json" 2> "$out/cargo-license-check.log"
status=$?
if [[ "$status" -eq 0 ]]; then
  python3 "$root/scripts/check_cargo_licenses.py" "$out/cargo-metadata.json" >> "$out/cargo-license-check.log" 2>&1
  status=$?
fi
set -e
cat "$out/cargo-license-check.log"
if [[ "$status" -ne 0 ]]; then
  python3 "$root/scripts/annotate_failure.py" "$out/cargo-license-check.log" cargo-metadata-license
  exit "$status"
fi
printf 'Locked Cargo metadata license declarations audited; not an APK license-text or distribution audit.\n'
