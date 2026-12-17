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


def reconcile(apk, rust_so, cache):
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
    return {'schema': 'statforge.apk-native-evidence.v1', 'apk_sha256': apk_sha,
            'scope': 'Selected APK/source native byte comparisons only; not attribution, notice, or license compliance',
            'complete_distribution_audit': False, 'apk_native_entries': libs,
            'references': {'rust_build': rust, 'jna_5_18_1_gradle_cache': jna},
            'comparisons': matches}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('apk', type=Path)
    parser.add_argument('--rust-so', type=Path, required=True)
    parser.add_argument('--gradle-cache', type=Path, required=True, help='Gradle caches/modules-2/files-2.1 directory')
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        report = reconcile(args.apk, args.rust_so, args.gradle_cache)
        args.output.write_text(json.dumps(report, indent=2, ensure_ascii=True) + '\n', encoding='utf-8')
    except (OSError, ValueError, zipfile.BadZipFile, RuntimeError) as exc:
        print(f'::error::Native byte evidence failed: {exc}', file=sys.stderr)
        return 1
    print('::notice::Native APK byte evidence: ' + json.dumps(report['comparisons'], sort_keys=True) + '; not a license audit.')
    names = list(report['apk_native_entries'])
    details = json.dumps(names[:50], ensure_ascii=True).replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
    print(f'::notice::Native APK has {len(names)} library entries (first 50): {details}; not complete attribution.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
