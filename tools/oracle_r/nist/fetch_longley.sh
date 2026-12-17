#!/usr/bin/env bash
set -euo pipefail
if [[ $# != 1 || -e "$1" ]]; then echo "Usage: $0 NEW_OUTPUT_PATH (must not exist)" >&2; exit 2; fi
out="$1"
tmp="$(mktemp "${out}.tmp.XXXXXX")"
trap 'rm -f "$tmp"' EXIT
curl --fail --location --silent --show-error --retry 2 --max-time 60 'https://www.itl.nist.gov/div898/strd/lls/data/LINKS/DATA/Longley.dat' -o "$tmp"
grep -q 'NIST/ITL StRD' "$tmp"
grep -q 'Dataset Name:  Longley' "$tmp"
mv "$tmp" "$out"
sha256sum "$out"
