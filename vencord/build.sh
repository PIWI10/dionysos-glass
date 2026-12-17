#!/usr/bin/env bash
# Compile TON Vencord (version web) : Vencord épinglé + vencord/userplugins/, puis l'installe
# dans le dossier de config de Dionysos Glass.
#
#   vencord/build.sh                   compile et installe browser.js + browser.css
#   vencord/build.sh --import-vesktop  copie aussi tes réglages Vencord de Vesktop (une fois)
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
. "$here/../pins.env"
src="$here/.src"
dest="${XDG_CONFIG_HOME:-$HOME/.config}/dionysos-glass/vencord"

if [ ! -d "$src/.git" ]; then
  git clone -q --filter=blob:none https://github.com/Vendicated/Vencord "$src"
fi
git -C "$src" fetch -q origin "$VENCORD_COMMIT" 2>/dev/null || git -C "$src" fetch -q origin
git -C "$src" checkout -q --force --detach "$VENCORD_COMMIT"
git -C "$src" clean -qfdx src/userplugins

# Tes plugins : chaque dossier de vencord/userplugins/ devient src/userplugins/<nom>/
mkdir -p "$src/src/userplugins"
find "$here/userplugins" -mindepth 1 -maxdepth 1 -type d -exec cp -r {} "$src/src/userplugins/" \;

(cd "$src" && pnpm install --frozen-lockfile --silent && pnpm buildWebStandalone >/dev/null)

install -Dm644 "$src/dist/browser.js" "$dest/browser.js"
install -Dm644 "$src/dist/browser.css" "$dest/browser.css"
echo "✓ Vencord $(git -C "$src" rev-parse --short HEAD) installé dans $dest"

if [ "${1:-}" = "--import-vesktop" ]; then
  vs="${XDG_CONFIG_HOME:-$HOME/.config}/vesktop/settings"
  if [ -f "$dest/settings.json" ]; then
    echo "• $dest/settings.json existe déjà : import ignoré"
  elif [ -f "$vs/settings.json" ]; then
    install -Dm600 "$vs/settings.json" "$dest/settings.json"
    [ -f "$vs/quickCss.css" ] && install -Dm644 "$vs/quickCss.css" "$dest/quickCss.vesktop.css"
    echo "✓ Réglages Vencord de Vesktop copiés (appliqués au premier lancement)"
  else
    echo "• Pas de réglages Vesktop trouvés dans $vs"
  fi
fi
