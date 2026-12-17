"""Control-flow tests with fake signing/zipalign tools, not cryptographic tests."""
import base64
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class ReleaseFlowTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        for directory in ('scripts', 'android-app', 'sdk/build-tools/36.0.0', 'temp'):
            (self.root / directory).mkdir(parents=True)
        for name in ('release_apk.sh', 'check_apk_abi.py', 'verify_elf_alignment.sh', 'verify_elf_alignment.py', 'inventory_apk.py'):
            shutil.copy(ROOT / 'scripts' / name, self.root / 'scripts' / name)
        source = self.root / 'sample.c'
        source.write_text('int f(void) {return 1;}\n')
        self.lib = self.root / 'sample.so'
        subprocess.run(['gcc', '-shared', '-fPIC', '-Wl,-z,max-page-size=16384', '-o', str(self.lib), str(source)], check=True)
        self.tool('android-app/gradlew', '''#!/usr/bin/env bash
set -euo pipefail
for k in STATFORGE_KEYSTORE_BASE64 STATFORGE_KEY_ALIAS STATFORGE_STORE_PASSWORD STATFORGE_KEY_PASSWORD; do
  [[ -z "${!k:-}" ]] || exit 55
done
[[ "$*" == *-Pstatforge.arm64Only=true* ]] || exit 56
if [[ "$*" == *assembleDebug* ]]; then variant=debug; else variant=release; fi
mkdir -p "app/build/outputs/apk/$variant"
python3 - "$variant" "$FAKE_SOURCE" <<'PY'
import sys, zipfile
with zipfile.ZipFile('app/build/outputs/apk/' + sys.argv[1] + '/candidate.apk', 'w') as z:
    z.write(sys.argv[2], 'lib/arm64-v8a/' + ('libplaceholder.so' if __import__('os').environ.get('FAKE_OMIT_ENGINE') else 'libstatforge.so'))
PY
''')
        self.tool('sdk/build-tools/36.0.0/zipalign', '''#!/usr/bin/env bash
set -euo pipefail
[[ "$1" == -c ]] && exit 0
cp "${@: -2:1}" "${@: -1}"
''')
        self.tool('sdk/build-tools/36.0.0/apksigner', '''#!/usr/bin/env bash
set -euo pipefail
[[ "$1" == verify ]] && exit 0
out=''
while [[ $# -gt 0 ]]; do
  if [[ "$1" == --out ]]; then out="$2"; shift 2; else input="$1"; shift; fi
done
cp "$input" "$out"
''')
        self.env = os.environ.copy()
        self.env.update({'ANDROID_HOME': str(self.root / 'sdk'), 'RUNNER_TEMP': str(self.root / 'temp'), 'FAKE_SOURCE': str(self.lib)})
        for key in ('STATFORGE_KEYSTORE_BASE64', 'STATFORGE_KEY_ALIAS', 'STATFORGE_STORE_PASSWORD', 'STATFORGE_KEY_PASSWORD'):
            self.env.pop(key, None)

    def tearDown(self):
        self.temp.cleanup()

    def tool(self, name, text):
        path = self.root / name
        path.write_text(text)
        path.chmod(0o755)

    def run_release(self):
        return subprocess.run([str(self.root / 'scripts/release_apk.sh')], env=self.env, capture_output=True, text=True)

    def test_debug_fallback_is_labelled(self):
        result = self.run_release()
        self.assertEqual(result.returncode, 0, result.stderr)
        out = self.root / 'temp/statforge-release'
        self.assertTrue((out / 'statforge-arm64-debug-signed.apk').exists())
        self.assertIn('DEBUG-SIGNED TEST ARTIFACT ONLY', (out / 'RELEASE_NOTES.md').read_text())
        self.assertTrue((out / 'SHA256SUMS').exists())
        self.assertTrue((out / 'APK_CONTENT_INVENTORY.json').exists())

    def test_rebuild_removes_stale_native_evidence(self):
        out = self.root / 'temp/statforge-release'
        out.mkdir()
        (out / 'APK_NATIVE_EVIDENCE.json').write_text('stale')
        (out / 'CARGO_ARCHIVE_EVIDENCE.json').write_text('stale')
        result = self.run_release()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertFalse((out / 'APK_NATIVE_EVIDENCE.json').exists())
        self.assertFalse((out / 'CARGO_ARCHIVE_EVIDENCE.json').exists())

    def test_debug_native_candidate_requires_engine(self):
        (self.root / 'android-app/engine-bridge').mkdir()
        (self.root / 'android-app/engine-bridge/build.gradle.kts').touch()
        (self.root / 'rust-core').mkdir()
        (self.root / 'rust-core/Cargo.lock').touch()
        self.env['FAKE_OMIT_ENGINE'] = '1'
        result = self.run_release()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('libstatforge.so', result.stderr)

    def test_partial_secrets_fail_closed(self):
        self.env['STATFORGE_KEY_ALIAS'] = 'alias'
        result = self.run_release()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('incomplete', result.stderr)

    def test_configured_signing_flow_does_not_pass_secrets_to_gradle(self):
        self.env.update({'STATFORGE_KEYSTORE_BASE64': base64.b64encode(b'dummy').decode(),
                         'STATFORGE_KEY_ALIAS': 'alias', 'STATFORGE_STORE_PASSWORD': 'secret', 'STATFORGE_KEY_PASSWORD': 'secret'})
        result = self.run_release()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('requires the native bridge', result.stderr)
        (self.root / 'android-app/engine-bridge').mkdir()
        (self.root / 'android-app/engine-bridge/build.gradle.kts').touch()
        (self.root / 'rust-core').mkdir()
        (self.root / 'rust-core/Cargo.lock').touch()
        # Stub tools cover only gate ordering, never a real bridge or cryptographic signature.
        result = self.run_release()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((self.root / 'temp/statforge-release/statforge-arm64-release-signed.apk').exists())
        self.assertFalse(list((self.root / 'temp').glob('statforge-keystore.*')))
