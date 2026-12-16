import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('bridge_readiness', Path(__file__).resolve().parents[2] / 'scripts/check_bridge_readiness.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


def write(root, path, text=''):
    target = root / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text)


class BridgeReadinessTest(unittest.TestCase):
    def test_empty_is_not_ready(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertFalse(module.check(Path(tmp))['ready'])

    def test_missing_or_ambiguous_uniffi_is_not_ready(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for p in ('rust-core/Cargo.toml', 'rust-core/stat-ffi/Cargo.toml', 'android-app/gradlew',
                      'android-app/settings.gradle.kts', 'android-app/build.gradle.kts',
                      'android-app/engine-api/src/main/kotlin/id/statforge/engine/api/EngineGateway.kt'):
                write(root, p)
            write(root, 'android-app/gradle.properties', 'statforge.minSdk=26\nstatforge.compileSdk=35\nstatforge.targetSdk=35\n')
            write(root, 'rust-core/Cargo.lock', '[[package]]\nname="uniffi"\nversion="0.1.0"\n')
            self.assertTrue(module.check(root)['ready'])
            with (root / 'rust-core/Cargo.lock').open('a') as f:
                f.write('[[package]]\nname="uniffi"\nversion="0.2.0"\n')
            self.assertFalse(module.check(root)['ready'])
            write(root, 'rust-core/Cargo.lock', 'this is not TOML')
            self.assertIn('error', module.check(root))
