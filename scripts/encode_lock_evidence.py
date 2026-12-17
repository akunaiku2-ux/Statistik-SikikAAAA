#!/usr/bin/env python3
"""Expose a generated Cargo.lock through check annotations for isolated sandboxes.

Only lockfile bytes are encoded. The SHA-256 and numbered chunks allow detection
of truncated, reordered or altered annotations before anyone adopts the file.
"""
import argparse
import base64
import hashlib
import zlib
from pathlib import Path

CHUNK = 2500
MAX_BYTES = 1_000_000


def encode(data):
    if not data or len(data) > MAX_BYTES:
        raise ValueError('lockfile is empty or unexpectedly large')
    text = base64.b64encode(zlib.compress(data, 9)).decode('ascii')
    chunks = [text[i:i + CHUNK] for i in range(0, len(text), CHUNK)]
    if len(chunks) > 45:
        raise ValueError('lockfile would exceed annotation limit')
    return hashlib.sha256(data).hexdigest(), chunks


def decode(digest, chunks):
    decompressor = zlib.decompressobj()
    data = decompressor.decompress(base64.b64decode(''.join(chunks), validate=True), MAX_BYTES + 1)
    if len(data) > MAX_BYTES or not decompressor.eof or decompressor.unused_data:
        raise ValueError('invalid or oversized compressed lockfile')
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError('lockfile SHA-256 mismatch')
    return data


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('lock', type=Path)
    args = parser.parse_args()
    digest, chunks = encode(args.lock.read_bytes())
    print(f'::notice title=Cargo lock transfer::LOCK-SHA256 {digest} COUNT {len(chunks)}')
    for index, chunk in enumerate(chunks, 1):
        print(f'::notice title=Cargo lock transfer::LOCK-PART {index}/{len(chunks)} {chunk}')


if __name__ == '__main__':
    main()
