#!/usr/bin/env bash
# Select a CI emulator mode without silently spending 20 minutes on TCG.
set -euo pipefail
[[ $# == 2 ]] || { echo 'Usage: select_emulator_acceleration.sh <kvm-device> <allow-software:true|false>' >&2; exit 2; }
case "$2" in true|false) ;; *) echo 'allow-software must be true or false' >&2; exit 2;; esac
base='-no-window -gpu swiftshader_indirect -noaudio -no-boot-anim -camera-back none'
if [[ -r "$1" && -w "$1" ]]; then
  echo "options=$base"
  echo "mode=hardware-kvm"
  echo 'Hardware KVM access available.' >&2
elif [[ "$2" == true ]]; then
  echo "options=$base -accel off"
  echo "mode=software"
  echo '::warning::KVM unavailable; explicitly requested software emulation may time out.' >&2
else
  echo '::error::KVM unavailable; emulator not started. Opt in to software emulation only for diagnostics.' >&2
  exit 1
fi
