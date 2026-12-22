#!/usr/bin/env bash
# Régénère l'icône macOS (Assets.car + icon.icns) depuis src-tauri/icons/AppIcon.icon.
# Se lance sur un Mac avec Xcode ; le résultat est versionné, la compilation n'a pas besoin de Xcode.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../src-tauri/icons"
out=$(mktemp -d); trap 'rm -r -- "$out"' EXIT
cp -R AppIcon.icon "$out/Icon.icon"
xcrun actool "$out/Icon.icon" --compile "$out" --app-icon Icon --include-all-app-icons \
  --enable-on-demand-resources NO --target-device mac --platform macosx --minimum-deployment-target 10.13 \
  --output-partial-info-plist "$out/info.plist" --errors --warnings
cp "$out/Assets.car" Assets.car
cp "$out/Icon.icns" icon.icns
echo "✓ icône macOS régénérée"
