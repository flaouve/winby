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

# Patch the ELF .upd_info section IN-PLACE at sh_offset so the appended SquashFS
# payload of a Type-2 AppImage is NEVER stripped (unlike objcopy).
SEC_META="$(readelf -SW "$FULL_PATH" | awk '$2 == ".upd_info" { print $5, $6; exit }')"
if [[ -z "$SEC_META" ]]; then
  echo "ERROR: ELF .upd_info section not found in $FULL_PATH" >&2
  exit 1
fi

read -r SEC_OFFSET_HEX SEC_SIZE_HEX <<< "$SEC_META"
BEFORE_SIZE="$(stat -c%s "$FULL_PATH")"

python3 -c '
import sys
path = sys.argv[1]
info = sys.argv[2].encode("utf-8")
offset = int(sys.argv[3], 16)
size = int(sys.argv[4], 16)
if len(info) >= size:
    print(f"ERROR: Update info ({len(info)} bytes) exceeds .upd_info section ({size} bytes)", file=sys.stderr)
    sys.exit(1)
with open(path, "r+b") as f:
    f.seek(offset)
    f.write(info + b"\x00" * (size - len(info)))
' "$FULL_PATH" "$UPD_INFO" "$SEC_OFFSET_HEX" "$SEC_SIZE_HEX"

AFTER_SIZE="$(stat -c%s "$FULL_PATH")"
if [[ "$BEFORE_SIZE" -ne "$AFTER_SIZE" ]]; then
  echo "ERROR: AppImage size changed (${BEFORE_SIZE} -> ${AFTER_SIZE})!" >&2
  exit 1
fi

# Generate .zsync AFTER patching .upd_info so block checksums match the published AppImage.
zsyncmake -u "$APPIMAGE_NAME" -o "${FULL_PATH}.zsync" "$FULL_PATH"

echo "Embedded update info (size preserved: ${AFTER_SIZE} bytes): ${UPD_INFO}"
echo "Generated zsync file: ${FULL_PATH}.zsync"
