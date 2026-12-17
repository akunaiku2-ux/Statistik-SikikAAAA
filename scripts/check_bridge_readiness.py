#!/usr/bin/env python3
"""Report missing inputs before attempting a Rust/Android bridge build."""
import argparse
import json
import sys
import tomllib
from pathlib import Path


def check(root):
    cargo = root / 'rust-core/Cargo.toml'
    ffi = root / 'rust-core/stat-ffi/Cargo.toml'
    lock = root / 'rust-core/Cargo.lock'
    app = root / 'android-app'
    gateway = app / 'engine-api/src/main/kotlin/id/statforge/engine/api/EngineGateway.kt'
    properties = app / 'gradle.properties'
    checks = {'rust_workspace': cargo.is_file(), 'stat_ffi_manifest': ffi.is_file(),
              'cargo_lock': lock.is_file(), 'engine_api': gateway.is_file(),
              'gradle_wrapper': (app / 'gradlew').is_file(),
              'gradle_settings': (app / 'settings.gradle.kts').is_file(),
              'root_gradle': (app / 'build.gradle.kts').is_file()}
    values = {}
    if properties.is_file():
        for line in properties.read_text(encoding='utf-8').splitlines():
            stripped = line.strip()
            if stripped and not stripped.startswith(('#', '!')) and '=' in stripped:
                key, value = stripped.split('=', 1)
                values[key.strip()] = value.strip()
    for key in ('statforge.minSdk', 'statforge.compileSdk', 'statforge.targetSdk'):
        checks[key] = bool(values.get(key, '').isdigit())
    checks['ffi_cdylib'] = False
    checks['ffi_uniffi_dependency'] = False
    if ffi.is_file():
        try:
            manifest = tomllib.loads(ffi.read_text(encoding='utf-8'))
            library = manifest.get('lib', {})
            crate_types = library.get('crate-type', []) if isinstance(library, dict) else []
            checks['ffi_cdylib'] = isinstance(crate_types, list) and 'cdylib' in crate_types
            dependencies = manifest.get('dependencies', {})
            checks['ffi_uniffi_dependency'] = isinstance(dependencies, dict) and any(
                name == 'uniffi' or (isinstance(value, dict) and value.get('package') == 'uniffi')
                for name, value in dependencies.items()
            )
        except (ValueError, TypeError) as exc:
            return {'ready': False, 'checks': checks, 'uniffi_versions': [], 'error': f'Invalid stat-ffi Cargo.toml: {exc}'}
    versions = []
    if lock.is_file():
        try:
            data = tomllib.loads(lock.read_text(encoding='utf-8'))
            versions = sorted({entry['version'] for entry in data.get('package', []) if entry.get('name') == 'uniffi' and 'version' in entry})
        except (ValueError, KeyError, TypeError) as exc:
            return {'ready': False, 'checks': checks, 'uniffi_versions': [], 'error': f'Invalid Cargo.lock: {exc}'}
    checks['single_uniffi_version'] = len(versions) == 1
    return {'ready': all(checks.values()), 'checks': checks, 'uniffi_versions': versions}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--root', type=Path, default=Path(__file__).resolve().parents[1])
    args = parser.parse_args()
    result = check(args.root)
    print(json.dumps(result, indent=2))
    return 0 if result['ready'] else 1


if __name__ == '__main__':
    sys.exit(main())
