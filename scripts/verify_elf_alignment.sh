#!/usr/bin/env bash
# Usage: verify_elf_alignment.sh path/to/apk-or-shared-object
set -euo pipefail
if [[ $# != 1 || ! -f "$1" ]]; then echo "Usage: $0 APK_OR_SO" >&2; exit 2; fi
python3 "$(dirname "$0")/verify_elf_alignment.py" "$1"
