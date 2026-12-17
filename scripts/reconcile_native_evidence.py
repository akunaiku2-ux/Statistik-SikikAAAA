#!/usr/bin/env python3
"""Compare selected native APK entries against build/Gradle-cache bytes.

Byte identity can help review provenance, but differing bytes may arise from
stripping and neither outcome proves license compliance or complete attribution.
"""
import argparse
import hashlib
import json
import sys
import zipfile
from pathlib import Path

from check_gradle_licenses import COORD

MAX_SO = 100_000_000
MAX_AAR = 100_000_000
JNA_PREFIX = 'net.java.dev.jna/jna/5.18.1'
APK_RUST = 'lib/arm64-v8a/libstatforge.so'
APK_JNA = 'lib/arm64-v8a/libjnidispatch.so'


def digest(stream, max_bytes):
    value = hashlib.sha256()
    size = 0
    while chunk := stream.read(1024 * 1024):
        size += len(chunk)
        if size > max_bytes:
            raise ValueError('evidence input exceeds size limit')
        value.update(chunk)
    return value.hexdigest(), size


def apk_libraries(path):
    libraries = {}
    with zipfile.ZipFile(path) as apk:
        for info in apk.infolist():
            if info.is_dir() or not (info.filename.startswith('lib/') and info.filename.endswith('.so')):
                continue
            parts = info.filename.split('/')
            if len(parts) != 3 or any(part in ('', '.', '..') for part in parts) or '\\' in info.filename:
                raise ValueError(f'unsafe or malformed native APK path: {info.filename!r}')
            if info.filename in libraries:
                raise ValueError(f'duplicate native APK entry: {info.filename}')
            with apk.open(info) as data:
                sha, size = digest(data, MAX_SO)
            libraries[info.filename] = {'sha256': sha, 'size': size}
    if not libraries:
        raise ValueError('no native libraries in APK')
    return dict(sorted(libraries.items()))


def jna_reference(cache):
    candidates = sorted((Path(cache) / JNA_PREFIX).glob('*/jna-5.18.1.aar'))
    aar_hashes, jni_hashes = set(), set()
    for candidate in candidates:
        if Path(cache).resolve() not in candidate.resolve().parents:
            raise ValueError('Gradle AAR path escapes cache root')
        with candidate.open('rb') as stream:
            aar_sha, _ = digest(stream, MAX_AAR)
        aar_hashes.add(aar_sha)
        with zipfile.ZipFile(candidate) as aar:
            entries = [i for i in aar.infolist() if not i.is_dir() and i.filename.endswith('/libjnidispatch.so')
                       and 'arm64-v8a' in i.filename.split('/')]
            if len(entries) != 1:
                return {'status': 'ambiguous-or-missing-jni-entry', 'unique_aar_hashes': len(aar_hashes)}
            with aar.open(entries[0]) as stream:
                sha, _ = digest(stream, MAX_SO)
            jni_hashes.add(sha)
    if len(aar_hashes) != 1 or len(jni_hashes) != 1:
        return {'status': 'missing-or-ambiguous-aar', 'unique_aar_hashes': len(aar_hashes)}
    return {'status': 'available', 'aar_sha256': next(iter(aar_hashes)), 'so_sha256': next(iter(jni_hashes))}


def gradle_candidates(libs, cache, report):
    if not isinstance(report, dict) or report.get('scope') != 'Resolved Gradle releaseRuntimeClasspath; POM declarations only' or report.get('findings') != [] or report.get('complete_distribution_audit') is not False:
        raise ValueError('expected successful preliminary Gradle release POM report')
    components = report.get('components')
    if not isinstance(components, list) or not 1 <= len(components) <= 1000:
        raise ValueError('invalid Gradle component list')
    coordinates = set()
    for item in components:
        coordinate = item.get('component') if isinstance(item, dict) else None
        parts = coordinate.split(':') if isinstance(coordinate, str) else []
        if len(parts) != 3 or not all(COORD.fullmatch(part) and part not in ('.', '..') for part in parts) or coordinate in coordinates:
            raise ValueError('invalid or duplicate Gradle component coordinate')
        coordinates.add(coordinate)
    matches = {name: [] for name in libs}
    inspected = 0
    for coordinate in sorted(coordinates):
        group, module, version = coordinate.split(':')
        directory = Path(cache) / group / module / version
        for aar_path in sorted(directory.glob(f'*/{module}-{version}.aar')):
            if Path(cache).resolve() not in aar_path.resolve().parents:
                raise ValueError('Gradle AAR path escapes cache root')
            inspected += 1
            if inspected > 2000:
                raise ValueError('too many cached Gradle AARs')
            with zipfile.ZipFile(aar_path) as aar:
                candidates = []
                for info in aar.infolist():
                    parts = info.filename.split('/')
                    if info.is_dir() or len(parts) != 3 or parts[0] != 'jni':
                        continue
                    apk_name = 'lib/' + '/'.join(parts[1:])
                    if apk_name in libs:
                        candidates.append((info, apk_name))
                if not candidates:
                    continue
                with aar_path.open('rb') as data:
                    aar_sha, _ = digest(data, MAX_AAR)
                for info, name in candidates:
                    with aar.open(info) as data:
                        sha, _ = digest(data, MAX_SO)
                    matches[name].append({'coordinate': coordinate, 'aar_sha256': aar_sha,
                                          'entry': info.filename, 'so_sha256': sha,
                                          'comparison': 'byte-identical' if libs[name]['sha256'] == sha else 'bytes-differ-review-needed'})
    for name in matches:
        matches[name].sort(key=lambda item: (item['coordinate'], item['aar_sha256'], item['entry']))
    return {'scope': 'Candidate AARs in Gradle cache from releaseRuntimeClasspath metadata; actual APK variant selection is not proven',
            'inspected_aar_files': inspected, 'candidates': matches}


def reconcile(apk, rust_so, cache, gradle_report=None):
    with Path(apk).open('rb') as stream:
        apk_sha, _ = digest(stream, 1_000_000_000)
    libs = apk_libraries(apk)
    rust = {'status': 'missing'}
    if Path(rust_so).is_file():
        with Path(rust_so).open('rb') as stream:
            sha, _ = digest(stream, MAX_SO)
        rust = {'status': 'available', 'so_sha256': sha}
    jna = jna_reference(cache)
    matches = {}
    for name, ref in ((APK_RUST, rust), (APK_JNA, jna)):
        if name not in libs:
            matches[name] = 'apk-entry-missing'
        elif ref['status'] != 'available':
            matches[name] = 'reference-unavailable'
        else:
            matches[name] = 'byte-identical' if libs[name]['sha256'] == ref['so_sha256'] else 'bytes-differ-review-needed'
    result = {'schema': 'statforge.apk-native-evidence.v1', 'apk_sha256': apk_sha,
            'scope': 'Selected APK/source native byte comparisons only; not attribution, notice, or license compliance',
            'complete_distribution_audit': False, 'apk_native_entries': libs,
            'references': {'rust_build': rust, 'jna_5_18_1_gradle_cache': jna},
            'comparisons': matches}
    if gradle_report is not None:
        result['gradle_cache_candidates'] = gradle_candidates(libs, cache, gradle_report)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('apk', type=Path)
    parser.add_argument('--rust-so', type=Path, required=True)
    parser.add_argument('--gradle-cache', type=Path, required=True, help='Gradle caches/modules-2/files-2.1 directory')
    parser.add_argument('--gradle-license-report', type=Path, help='successful releaseRuntimeClasspath POM audit report')
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        gradle_report = json.loads(args.gradle_license_report.read_text(encoding='utf-8')) if args.gradle_license_report else None
        report = reconcile(args.apk, args.rust_so, args.gradle_cache, gradle_report)
        args.output.write_text(json.dumps(report, indent=2, ensure_ascii=True) + '\n', encoding='utf-8')
    except (OSError, ValueError, zipfile.BadZipFile, RuntimeError) as exc:
        print(f'::error::Native byte evidence failed: {exc}', file=sys.stderr)
        return 1
    print('::notice::Native APK byte evidence: ' + json.dumps(report['comparisons'], sort_keys=True) + '; not a license audit.')
    names = list(report['apk_native_entries'])
    details = json.dumps(names[:50], ensure_ascii=True).replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
    print(f'::notice::Native APK has {len(names)} library entries (first 50): {details}; not complete attribution.')
    if 'gradle_cache_candidates' in report:
        exact = {name: sorted({item['coordinate'] for item in candidates if item['comparison'] == 'byte-identical'})
                 for name, candidates in report['gradle_cache_candidates']['candidates'].items()}
        detail = json.dumps(exact, ensure_ascii=True, sort_keys=True).replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
        print('::notice::Byte-identical cached AAR candidates from release POM graph: ' + detail + '; APK selection and attribution not proven.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
