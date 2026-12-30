#!/usr/bin/env bats

@test "embed-appimage-update fails with missing arguments" {
  run bash "$BATS_TEST_DIRNAME/../scripts/embed-appimage-update.sh"
  [ "$status" -ne 0 ]
  [[ "$output" == *"Usage:"* ]]
}

@test "embed-appimage-update fails when AppImage file does not exist" {
  run bash "$BATS_TEST_DIRNAME/../scripts/embed-appimage-update.sh" "/nonexistent/Winby.AppImage" "flaouve" "winby" "Winby_*_amd64.AppImage.zsync"
  [ "$status" -ne 0 ]
  [[ "$output" == *"AppImage not found"* ]]
}

@test "embed-appimage-update embeds upd_info and generates zsync when tools exist" {
  if ! command -v readelf >/dev/null 2>&1 || ! command -v objcopy >/dev/null 2>&1 || ! command -v zsyncmake >/dev/null 2>&1; then
    skip "readelf/objcopy/zsyncmake not available in this container"
  fi

  TMP_DIR="$(mktemp -d)"

  printf 'int main(void){return 0;}\n' > "$TMP_DIR/dummy.c"
  python3 -c '
import sys
with open(sys.argv[1], "wb") as f:
    f.write(b"\x00" * 1024)
' "$TMP_DIR/upd.bin"
  gcc "$TMP_DIR/dummy.c" -o "$TMP_DIR/Winby_0.0.1_amd64.AppImage"
  objcopy --add-section ".upd_info=$TMP_DIR/upd.bin" "$TMP_DIR/Winby_0.0.1_amd64.AppImage"

  run bash "$BATS_TEST_DIRNAME/../scripts/embed-appimage-update.sh" \
    "$TMP_DIR/Winby_0.0.1_amd64.AppImage" \
    "flaouve" \
    "winby" \
    "Winby_*_amd64.AppImage.zsync"
  local zsync_exists=0
  [[ -f "$TMP_DIR/Winby_0.0.1_amd64.AppImage.zsync" ]] && zsync_exists=1
  rm -rf "$TMP_DIR"

  [ "$status" -eq 0 ]
  [ "$zsync_exists" -eq 1 ]
  [[ "$output" == *"gh-releases-zsync|flaouve|winby|latest|Winby_*_amd64.AppImage.zsync"* ]]
}
