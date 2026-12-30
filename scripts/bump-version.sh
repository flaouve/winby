#!/usr/bin/env bash
set -euo pipefail

usage() {
  echo "Usage: $0 <major.minor.patch>" >&2
  exit 1
}

if [[ $# -ne 1 ]]; then
  usage
fi

NEW_VERSION="$1"
if ! [[ "$NEW_VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "ERROR: Version '$NEW_VERSION' must match major.minor.patch" >&2
  exit 1
fi

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CARGO_TOML="$ROOT_DIR/Cargo.toml"
PACKAGE_JSON="$ROOT_DIR/package.json"
TAURI_CONF="$ROOT_DIR/src-tauri/tauri.conf.json"

for f in "$CARGO_TOML" "$PACKAGE_JSON" "$TAURI_CONF"; do
  if [[ ! -f "$f" ]]; then
    echo "ERROR: Missing required file: $f" >&2
    exit 1
  fi
done

node -e '
const fs = require("node:fs");
const [cargoPath, pkgPath, tauriPath, newVer] = process.argv.slice(1);

// 1. Update Cargo.toml [workspace.package] version
let cargo = fs.readFileSync(cargoPath, "utf8");
const cargoRegex = /(\[workspace\.package\][\s\S]*?^version\s*=\s*")[^"]+(")/m;
if (!cargoRegex.test(cargo)) {
  console.error("ERROR: Could not find version in [workspace.package] of Cargo.toml");
  process.exit(1);
}
cargo = cargo.replace(cargoRegex, (_, prefix, suffix) => prefix + newVer + suffix);
fs.writeFileSync(cargoPath, cargo);

// 2. Update package.json
const pkg = JSON.parse(fs.readFileSync(pkgPath, "utf8"));
pkg.version = newVer;
fs.writeFileSync(pkgPath, JSON.stringify(pkg, null, 2) + "\n");

// 3. Update src-tauri/tauri.conf.json
const tauri = JSON.parse(fs.readFileSync(tauriPath, "utf8"));
tauri.version = newVer;
fs.writeFileSync(tauriPath, JSON.stringify(tauri, null, 2) + "\n");
' "$CARGO_TOML" "$PACKAGE_JSON" "$TAURI_CONF" "$NEW_VERSION"

echo "Updated version to $NEW_VERSION in Cargo.toml, package.json, and src-tauri/tauri.conf.json"
