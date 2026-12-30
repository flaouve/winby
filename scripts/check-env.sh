#!/usr/bin/env bash
set -euo pipefail

check_cmd() {
  local name="$1"
  local required="${2:-required}"
  if command -v "$name" >/dev/null 2>&1; then
    printf '[OK]      %s (%s)\n' "$name" "$(command -v "$name")"
    return 0
  fi
  if [[ "$required" == "required" ]]; then
    printf '[MISSING] %s (required)\n' "$name"
    return 1
  fi
  printf '[INFO]    %s (optional)\n' "$name"
  return 0
}

MISSING=0

check_cmd "podman" "required" || MISSING=1
check_cmd "docker" "optional"
check_cmd "xfreerdp3" "optional"
if ! command -v xfreerdp3 >/dev/null 2>&1 && ! command -v xfreerdp >/dev/null 2>&1; then
  printf '[MISSING] xfreerdp3/xfreerdp (required for RDP)\n'
  MISSING=1
fi

if [[ -e /dev/kvm ]]; then
  printf '[OK]      /dev/kvm\n'
else
  printf '[MISSING] /dev/kvm (hardware virtualization)\n'
  MISSING=1
fi

if command -v getenforce >/dev/null 2>&1; then
  printf '[INFO]    SELinux mode: %s\n' "$(getenforce)"
else
  printf '[INFO]    SELinux mode: unknown (getenforce not found)\n'
fi

if [[ "${CHECK_ENV_STRICT:-0}" == "1" ]] && [[ "$MISSING" -ne 0 ]]; then
  exit 1
fi
