#!/usr/bin/env bash
# Compile Dionysos Glass depuis les sources : Shelter épinglé (commit + sha256), plugins Shelter
# embarqués, Vencord embarqué (compilé s'il manque), binaire Rust, puis CEF à côté (Linux).
#   DIONYSOS_REBUILD_VENCORD=1  recompile Vencord même s'il est déjà là
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

python3 scripts/fetch-shelter.py
python3 scripts/gen-vendored-shelter.py
[ -d node_modules ] || pnpm install --frozen-lockfile
if [ ! -s src-tauri/injection/vencord/browser.js ] || [ "${DIONYSOS_REBUILD_VENCORD:-0}" = "1" ]; then
  bash vencord/build.sh
fi

case "$(uname -s)" in
  Linux)
    ls src-tauri/target/cef/*/cef_linux_x86_64/libcef.so >/dev/null 2>&1 || bash scripts/fetch-cef.sh
    pnpm tauri build -c src-tauri/tauri.linux.conf.json --no-bundle
    bash scripts/bundle-cef.sh
    echo "✓ Binaire : src-tauri/target/release/dionysos-glass (CEF dans src-tauri/.cef)" ;;
  *)
    pnpm tauri build --no-bundle
    echo "✓ Binaire dans src-tauri/target/release/" ;;
esac
