#!/usr/bin/env bash
# Builds a signed arm64 candidate, or a clearly marked debug-signed fallback.
# Caller supplies ANDROID_HOME/ANDROID_SDK_ROOT and optional STATFORGE_* secrets.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
: "${RUNNER_TEMP:?RUNNER_TEMP must name a private temporary directory}"
sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
[[ -n "$sdk" && -d "$sdk/build-tools" ]] || { echo 'Android build-tools not found' >&2; exit 1; }
build_tools="$(find "$sdk/build-tools" -mindepth 1 -maxdepth 1 -type d -print | sort -V | tail -1)"
zipalign="$build_tools/zipalign"
apksigner="$build_tools/apksigner"
[[ -x "$zipalign" && -x "$apksigner" ]] || { echo 'zipalign/apksigner not found' >&2; exit 1; }
secret_count=0
for key in STATFORGE_KEYSTORE_BASE64 STATFORGE_KEY_ALIAS STATFORGE_STORE_PASSWORD STATFORGE_KEY_PASSWORD; do
  [[ -z "${!key:-}" ]] || secret_count=$((secret_count + 1))
done
if [[ "$secret_count" != 0 && "$secret_count" != 4 ]]; then
  echo 'Signing configuration is incomplete; refusing to fall back silently.' >&2
  exit 1
fi
out="$RUNNER_TEMP/statforge-release"
mkdir -p "$out"
rm -f "$out"/*.apk "$out"/SHA256SUMS "$out"/RELEASE_NOTES.md "$out"/APK_CONTENT_INVENTORY.json "$out"/APK_NATIVE_EVIDENCE.json "$out"/CARGO_ARCHIVE_EVIDENCE.json "$out"/THIRD_PARTY_LICENSES.DRAFT.md
cd "$root/android-app"
if [[ "$secret_count" == 4 ]]; then
  [[ -f "$root/android-app/engine-bridge/build.gradle.kts" && -f "$root/rust-core/Cargo.lock" ]] || {
    echo 'Signed candidate requires the native bridge and CORE Cargo.lock; refusing incomplete engine.' >&2
    exit 1
  }
  env -u STATFORGE_KEYSTORE_BASE64 -u STATFORGE_KEY_ALIAS -u STATFORGE_STORE_PASSWORD -u STATFORGE_KEY_PASSWORD \
    bash ./gradlew --no-daemon -Pstatforge.arm64Only=true assembleRelease
  mapfile -d '' inputs < <(find app/build/outputs/apk/release -type f -name '*.apk' -print0)
  [[ ${#inputs[@]} == 1 ]] || { echo 'Expected exactly one release APK' >&2; exit 1; }
  keystore="$(mktemp "$RUNNER_TEMP/statforge-keystore.XXXXXX")"
  trap 'rm -f "$keystore"' EXIT
  chmod 600 "$keystore"
  printf '%s' "$STATFORGE_KEYSTORE_BASE64" | base64 --decode > "$keystore"
  "$zipalign" -f -P 16 4 "${inputs[0]}" "$out/aligned-unsigned.apk"
  "$apksigner" sign --ks "$keystore" --ks-key-alias "$STATFORGE_KEY_ALIAS" \
    --ks-pass env:STATFORGE_STORE_PASSWORD --key-pass env:STATFORGE_KEY_PASSWORD \
    --out "$out/statforge-arm64-release-signed.apk" "$out/aligned-unsigned.apk"
  rm -f "$out/aligned-unsigned.apk" "$keystore"
  apk="$out/statforge-arm64-release-signed.apk"
  mode='Signed release candidate; distribution remains subject to license and quality gates.'
else
  env -u STATFORGE_KEYSTORE_BASE64 -u STATFORGE_KEY_ALIAS -u STATFORGE_STORE_PASSWORD -u STATFORGE_KEY_PASSWORD \
    bash ./gradlew --no-daemon -Pstatforge.arm64Only=true assembleDebug
  mapfile -d '' inputs < <(find app/build/outputs/apk/debug -type f -name '*.apk' -print0)
  [[ ${#inputs[@]} == 1 ]] || { echo 'Expected exactly one debug APK' >&2; exit 1; }
  apk="$out/statforge-arm64-debug-signed.apk"
  cp "${inputs[0]}" "$apk"
  mode='DEBUG-SIGNED TEST ARTIFACT ONLY; not a production release.'
fi
# The debug-signed fallback may legitimately lack a bridge in an incomplete
# checkout; when native inputs are present it must not silently omit the engine.
if [[ "$secret_count" == 4 || ( -f "$root/android-app/engine-bridge/build.gradle.kts" && -f "$root/rust-core/Cargo.lock" ) ]]; then
  python3 "$root/scripts/check_apk_abi.py" "$apk" --require-engine
else
  python3 "$root/scripts/check_apk_abi.py" "$apk"
fi
"$root/scripts/verify_elf_alignment.sh" "$apk"
"$zipalign" -c -P 16 4 "$apk"
"$apksigner" verify --verbose "$apk"
python3 "$root/scripts/inventory_apk.py" "$apk" "$out/APK_CONTENT_INVENTORY.json"
(cd "$out" && sha256sum "$(basename "$apk")" > SHA256SUMS)
{
  printf '# StatForge build candidate\n\n%s\n\n' "$mode"
  printf 'Automated artifact only: confirm all tests and distribution obligations before release.\n'
  for agent in core app platform; do
    progress="$root/docs/progress/$agent.md"
    if [[ -f "$progress" ]]; then printf '\n## %s progress\n\n' "$agent"; cat "$progress"; fi
  done
} > "$out/RELEASE_NOTES.md"
printf 'Validated candidate saved in %s\n' "$out"
