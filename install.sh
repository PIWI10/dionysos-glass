#!/usr/bin/env bash
# Installe Dionysos Glass pour l'utilisateur courant, sans toucher à Vesktop ni à un Dorion installé.
#
#   ./install.sh               compile, installe, compile ton Vencord et importe tes réglages Vesktop
#   ./install.sh --no-build    réinstalle le dernier binaire compilé
#   ./install.sh --uninstall   retire l'appli (garde ~/.config/dionysos-glass)
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

opt="$HOME/.local/opt/dionysos-glass"
bin="$HOME/.local/bin/dionysos-glass"
desktop="$HOME/.local/share/applications/dionysos-glass.desktop"
icon="$HOME/.local/share/icons/hicolor/256x256/apps/dionysos-glass.png"
conf="${XDG_CONFIG_HOME:-$HOME/.config}/dionysos-glass"

if [ "${1:-}" = "--uninstall" ]; then
  rm -rf "$opt" "$bin" "$desktop" "$icon"
  echo "✓ Dionysos Glass retiré (réglages gardés dans $conf)"
  exit 0
fi

[ "${1:-}" = "--no-build" ] || bash scripts/dionysos-build.sh

release=src-tauri/target/release
[ -x "$release/dionysos-glass" ] || { echo "✗ binaire absent : lancer ./install.sh sans --no-build" >&2; exit 1; }

if pgrep -x dionysos-glass >/dev/null; then
  echo "✗ Dionysos Glass est ouvert : le fermer avant d'installer" >&2
  exit 1
fi

rm -rf "$opt.new"
mkdir -p "$opt.new/injection" "$opt.new/icons"
cp -a src-tauri/.cef/. "$opt.new/"
install -m755 "$release/dionysos-glass" "$opt.new/dionysos-glass"
install -m644 src-tauri/injection/shelter.js "$opt.new/injection/shelter.js"
install -m644 src-tauri/icons/icon.ico "$opt.new/icons/icon.ico"
rm -rf "$opt" && mv "$opt.new" "$opt"

mkdir -p "$(dirname "$bin")" "$(dirname "$desktop")" "$(dirname "$icon")" "$conf/themes"
ln -sfn "$opt/dionysos-glass" "$bin"
install -m644 src-tauri/icons/icon.png "$icon"
install -m644 themes/dionysos-glass.css "$conf/themes/dionysos-glass.css"

cat > "$desktop" <<DESK
[Desktop Entry]
Type=Application
Name=Dionysos Glass
GenericName=Discord
Comment=Client Discord en Rust (fork de Dorion) avec ton Vencord
Exec=$bin %U
Icon=dionysos-glass
Terminal=false
Categories=Network;InstantMessaging;
MimeType=x-scheme-handler/discord;
StartupWMClass=dionysos-glass
DESK

if [ ! -f "$conf/vencord/browser.js" ] || [ "${DIONYSOS_REBUILD_VENCORD:-0}" = "1" ]; then
  bash vencord/build.sh --import-vesktop
fi

echo "✓ Installé : $bin (lanceur « Dionysos Glass »)"
