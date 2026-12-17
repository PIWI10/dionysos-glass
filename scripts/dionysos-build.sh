#!/usr/bin/env bash
# Compile Dionysos Glass : Shelter épinglé (commit + sha256), binaire Rust, puis CEF à côté.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
. ./pins.env

shelter=src-tauri/injection/shelter.js
if ! echo "$SHELTER_SHA256  $shelter" | sha256sum -c --status 2>/dev/null; then
  echo "→ Shelter $SHELTER_COMMIT"
  tmp=$(mktemp)
  curl -fsSL "https://raw.githubusercontent.com/uwu/shelter-builds/$SHELTER_COMMIT/shelter.js" -o "$tmp"
  echo "$SHELTER_SHA256  $tmp" | sha256sum -c --status || { echo "✗ sha256 de Shelter inattendu" >&2; rm -f "$tmp"; exit 1; }
  mv "$tmp" "$shelter"
fi

python3 -I scripts/gen-vendored-shelter.py

[ -d node_modules ] || pnpm install --frozen-lockfile
ls src-tauri/target/cef/*/cef_linux_x86_64/libcef.so >/dev/null 2>&1 || bash scripts/fetch-cef.sh

pnpm tauri build -c src-tauri/tauri.linux.conf.json --no-bundle
bash scripts/bundle-cef.sh
echo "✓ Binaire : src-tauri/target/release/dionysos-glass (CEF dans src-tauri/.cef)"
