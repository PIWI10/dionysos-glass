#!/usr/bin/env bash
# Compile Vencord (version web) : Vencord épinglé (pins.env) + tes plugins de vencord/userplugins/.
# Marche sous Linux, macOS et Windows (Git Bash) ; demande git, Node et pnpm.
#
#   vencord/build.sh             compile → src-tauri/injection/vencord/ (embarqué au prochain build)
#   vencord/build.sh --install   compile et pose aussi le résultat dans ton dossier de config :
#                                l'appli installée l'utilise à la place de celui qu'elle embarque
#
# Les réglages Vencord de Vesktop ou de Vencord Desktop sont repris tout seuls au premier lancement.
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
root=$(cd -- "$here/.." && pwd)
VENCORD_COMMIT=$(sed -n 's/^VENCORD_COMMIT=//p' "$root/pins.env")
src="$here/.src"
embed="$root/src-tauri/injection/vencord"

config_dir() {
  case "$(uname -s)" in
    Darwin) echo "$HOME/Library/Application Support/dionysos-glass" ;;
    MINGW*|MSYS*|CYGWIN*) echo "${APPDATA:?}/dionysos-glass" ;;
    *) echo "${XDG_CONFIG_HOME:-$HOME/.config}/dionysos-glass" ;;
  esac
}

if [ ! -d "$src/.git" ]; then
  git clone -q --filter=blob:none https://github.com/Vendicated/Vencord "$src"
fi
git -C "$src" fetch -q origin "$VENCORD_COMMIT" 2>/dev/null || git -C "$src" fetch -q origin
git -C "$src" checkout -q --force --detach "$VENCORD_COMMIT"
rm -rf "$src/src/userplugins"
mkdir -p "$src/src/userplugins"
for plugin in "$here"/userplugins/*/; do
  # Sans la barre finale : avec elle, le cp de macOS copie le contenu du dossier, pas le dossier.
  [ -d "$plugin" ] && cp -R "${plugin%/}" "$src/src/userplugins/"
done

(cd "$src" && pnpm install --frozen-lockfile --silent && pnpm buildWebStandalone >/dev/null)

mkdir -p "$embed"
cp "$src/dist/browser.js" "$src/dist/browser.css" "$embed/"
echo "✓ Vencord $(git -C "$src" rev-parse --short HEAD) → $embed (embarqué au prochain build)"

if [ "${1:-}" = "--install" ]; then
  dest="$(config_dir)/vencord"
  mkdir -p "$dest"
  cp "$embed/browser.js" "$embed/browser.css" "$dest/"
  echo "✓ Build perso posé dans $dest (prioritaire sur celui de l'appli)"
fi
