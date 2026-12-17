#!/usr/bin/env bash
# Copie dans vendor/shelter-plugins/ les plugins Shelter que Dorion charge depuis Internet
# (liste lue dans src-tauri/injection/preinject.ts), et écrit leurs sha256.
# À relancer seulement pour mettre à jour ces plugins : relire le diff avant de committer.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

out=vendor/shelter-plugins
mkdir -p "$out"

grep -o -E "https://[a-z0-9.-]+/shelter-plugins/[a-z0-9-]+/" src-tauri/injection/preinject.ts | sort -u |
while read -r url; do
  rel=${url#https://}
  rel=${rel%/}
  mkdir -p "$out/$rel"
  for f in plugin.json plugin.js; do
    curl -fsSL --retry 3 "${url}${f}" -o "$out/$rel/$f"
  done
  echo "✓ $rel"
done

(cd "$out" && find . -type f -name 'plugin.*' | sort | xargs sha256sum > SHA256SUMS)
echo "✓ $(grep -c 'plugin\.js$' "$out/SHA256SUMS") plugins copiés ; sommes dans $out/SHA256SUMS"
