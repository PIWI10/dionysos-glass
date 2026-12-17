#!/usr/bin/env bash
# Fabrique le thème Dionysos Glass avec une image de fond :
#   - version nette (fond de l'appli, assombrie par le thème)
#   - version très floutée (le « verre dépoli » des panneaux, posée exactement au même endroit)
# Les deux sont intégrées au CSS (data:) : aucune image n'est téléchargée par Discord.
#
#   scripts/glass-wallpaper.sh                 image déjà choisie (sinon celle de ClearVision)
#   scripts/glass-wallpaper.sh <image|https://…>   change d'image
#   scripts/glass-wallpaper.sh omarchy         le fond d'écran Omarchy actuel
#
# Puis Ctrl+R dans Dionysos Glass (ou relance) pour recharger le thème.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

conf="${XDG_CONFIG_HOME:-$HOME/.config}/dionysos-glass"
dir="$conf/wallpaper"
src="$dir/source"
out="$conf/themes/dionysos-glass.css"
default_url="https://clearvision.github.io/images/sapphire.jpg"
mkdir -p "$dir" "$conf/themes"

choice="${1:-}"
case "$choice" in
  "") [ -s "$src" ] || curl -fsSL "$default_url" -o "$src" ;;
  omarchy) cp -L "$HOME/.local/state/omarchy/current/background" "$src" ;;
  http://*|https://*) curl -fsSL "$choice" -o "$src" ;;
  *) cp -L "$choice" "$src" ;;
esac

# Nette : 2560 px de large suffit en plein écran 1440p. Floutée : petite, puis étirée (invisible).
magick "$src[0]" -auto-orient -resize '2560x1600^' -strip -quality 82 "$dir/wall.jpg"
# Le verre est assombri (luminosité 58 %) : le texte des colonnes reste lisible même sur une image claire.
magick "$src[0]" -auto-orient -resize '960x600^' -blur 0x18 -modulate 58,110 -strip -quality 80 "$dir/frost.jpg"

{
  printf '/* Généré par scripts/glass-wallpaper.sh à partir de %s — ne pas modifier ici. */\n' "${choice:-image déjà choisie}"
  printf ':root {\n  --dg-wall: url("data:image/jpeg;base64,%s");\n' "$(base64 -w0 "$dir/wall.jpg")"
  printf '  --dg-frost: url("data:image/jpeg;base64,%s");\n}\n\n' "$(base64 -w0 "$dir/frost.jpg")"
  cat themes/dionysos-glass.css
} > "$out.tmp"
mv -f "$out.tmp" "$out"
echo "✓ Thème écrit : $out ($(du -h "$out" | cut -f1))"
