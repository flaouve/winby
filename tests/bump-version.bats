#!/usr/bin/env bats

setup() {
  TMP_REPO="$(mktemp -d)"
  mkdir -p "$TMP_REPO/scripts" "$TMP_REPO/src-tauri"
  cp "$BATS_TEST_DIRNAME/../scripts/bump-version.sh" "$TMP_REPO/scripts/bump-version.sh"
  chmod +x "$TMP_REPO/scripts/bump-version.sh"

  cat > "$TMP_REPO/Cargo.toml" <<'EOF'
[workspace]
resolver = "2"
members = ["crates/winby-core", "src-tauri"]

[workspace.package]
version = "0.1.0"
edition = "2021"
EOF

  cat > "$TMP_REPO/package.json" <<'EOF'
{
  "name": "winby",
  "version": "0.1.0"
}
EOF

  cat > "$TMP_REPO/src-tauri/tauri.conf.json" <<'EOF'
{
  "productName": "Winby",
  "version": "0.1.0"
}
EOF
}

teardown() {
  rm -rf "$TMP_REPO"
}

@test "bump-version updates Cargo.toml, package.json, and tauri.conf.json" {
  run "$TMP_REPO/scripts/bump-version.sh" "1.2.3"
  [ "$status" -eq 0 ]

  grep -q 'version = "1.2.3"' "$TMP_REPO/Cargo.toml"
  grep -q '"version": "1.2.3"' "$TMP_REPO/package.json"
  grep -q '"version": "1.2.3"' "$TMP_REPO/src-tauri/tauri.conf.json"
}

@test "bump-version rejects invalid SemVer strings" {
  run "$TMP_REPO/scripts/bump-version.sh" "v1.2.3"
  [ "$status" -ne 0 ]

  run "$TMP_REPO/scripts/bump-version.sh" "1.2"
  [ "$status" -ne 0 ]

  run "$TMP_REPO/scripts/bump-version.sh" "1.2.3-beta"
  [ "$status" -ne 0 ]
}

@test "bump-version fails when missing argument" {
  run "$TMP_REPO/scripts/bump-version.sh"
  [ "$status" -ne 0 ]
}
