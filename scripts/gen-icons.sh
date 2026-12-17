#!/usr/bin/env bash
# Régénère toutes les icônes de src-tauri/icons/ depuis assets/logo/dionysos.svg
# (les icônes d'état de la barre système — micro, casque… — restent celles de Dorion).
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
svg=assets/logo/dionysos.svg
ic=src-tauri/icons
tmp=$(mktemp -d); trap 'rm -r -- "$tmp"' EXIT

png() { rsvg-convert -w "$1" -h "$1" "$svg" -o "$2"; }

cp "$svg" "$ic/icon.svg"
png 512 "$ic/icon.png"
png 32 "$ic/32x32.png"
png 128 "$ic/128x128.png"
png 256 "$ic/128x128@2x.png"
png 512 "$ic/tray/macos.png"
for s in 30 44 71 89 107 142 150 284 310; do png "$s" "$ic/Square${s}x${s}Logo.png"; done
png 50 "$ic/StoreLogo.png"

for s in 16 24 32 48 64 128 256; do png "$s" "$tmp/$s.png"; done
magick "$tmp"/{16,24,32,48,64,128,256}.png "$ic/icon.ico"

# Barre système, message non lu : le logo + pastille rouge en bas à droite.
magick "$ic/32x32.png" -fill "#f23f43" -stroke "#0d0c11" -strokewidth 2 -draw "circle 25,25 25,18" "$ic/tray/unread.png"
echo "✓ icônes régénérées depuis $svg"
