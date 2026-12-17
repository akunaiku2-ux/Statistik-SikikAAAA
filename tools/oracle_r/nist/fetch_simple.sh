#!/usr/bin/env bash
set -euo pipefail
if [[ $# != 2 || ( "$1" != Norris && "$1" != NoInt1 && "$1" != Filip && "$1" != Wampler1 ) || -e "$2" ]]; then
  echo "Usage: $0 Norris|NoInt1|Filip|Wampler1 NEW_OUTPUT_PATH (must not exist)" >&2
  exit 2
fi
name="$1"
out="$2"
tmp="$(mktemp "${out}.tmp.XXXXXX")"
trap 'rm -f "$tmp"' EXIT
curl --fail --location --silent --show-error --retry 2 --max-time 60 "https://www.itl.nist.gov/div898/strd/lls/data/LINKS/DATA/${name}.dat" -o "$tmp"
grep -q 'NIST/ITL StRD' "$tmp"
grep -Eq "Dataset Name:[[:space:]]+${name}[[:space:]]" "$tmp"
mv "$tmp" "$out"
sha256sum "$out"
