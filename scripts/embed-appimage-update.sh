#!/usr/bin/env bash
set -euo pipefail

usage() {
  echo "Usage: $0 <appimage-path> <github-owner> <github-repo> <zsync-glob-pattern>" >&2
  exit 1
}

if [[ $# -ne 4 ]]; then
  usage
fi

APPIMAGE="$1"
OWNER="$2"
REPO="$3"
PATTERN="$4"

if [[ ! -f "$APPIMAGE" ]]; then
  echo "ERROR: AppImage not found: $APPIMAGE" >&2
  exit 1
fi

if [[ -z "$OWNER" || -z "$REPO" || -z "$PATTERN" ]]; then
  echo "ERROR: owner, repo, and pattern must be non-empty" >&2
  exit 1
fi

UPD_INFO="gh-releases-zsync|${OWNER}|${REPO}|latest|${PATTERN}"
APPIMAGE_DIR="$(cd "$(dirname "$APPIMAGE")" && pwd)"
APPIMAGE_NAME="$(basename "$APPIMAGE")"
FULL_PATH="${APPIMAGE_DIR}/${APPIMAGE_NAME}"
TMP_UPD="$(mktemp)"
trap 'rm -f "$TMP_UPD"' EXIT

# Write update info into the AppImage ELF .upd_info section.
# Pad with NUL bytes to match the existing section size so objcopy never shifts offsets.
SEC_SIZE_HEX="$(readelf -SW "$FULL_PATH" | awk '$2 == ".upd_info" { print $6; exit }')"
if [[ -z "$SEC_SIZE_HEX" ]]; then
  echo "ERROR: ELF .upd_info section not found in $FULL_PATH" >&2
  exit 1
fi

SEC_SIZE=$((16#$SEC_SIZE_HEX))
UPD_LEN=${#UPD_INFO}
if (( UPD_LEN >= SEC_SIZE )); then
  echo "ERROR: Update info (${UPD_LEN} bytes) exceeds .upd_info section (${SEC_SIZE} bytes)" >&2
  exit 1
fi

python3 -c '
import sys
info = sys.argv[1].encode("utf-8")
size = int(sys.argv[2])
out_path = sys.argv[3]
with open(out_path, "wb") as f:
    f.write(info + b"\x00" * (size - len(info)))
' "$UPD_INFO" "$SEC_SIZE" "$TMP_UPD"

objcopy --update-section ".upd_info=${TMP_UPD}" "$FULL_PATH"

# Generate .zsync AFTER embedding .upd_info so block checksums match the published AppImage.
zsyncmake -u "$APPIMAGE_NAME" -o "${FULL_PATH}.zsync" "$FULL_PATH"

echo "Embedded update info: ${UPD_INFO}"
echo "Generated zsync file: ${FULL_PATH}.zsync"
