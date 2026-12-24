#!/usr/bin/env bash
# Fabrique le .deb (Debian, Ubuntu, Mint) à partir du dossier `dionysos-glass/` du paquet Linux.
#   packaging/deb/make-deb.sh <dossier> <fichier.deb>
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
app=$1 out=$2
version=$(tr -d '[:space:]' < "$here/../../VERSION")   # 7.1.0-r5 → 7.1.0-5
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"

install -d "$root/usr/lib" "$root/usr/bin" "$root/usr/share/applications" "$root/usr/share/doc/dionysos-glass" \
  "$root/usr/share/dionysos-glass" "$root/usr/share/icons/hicolor/512x512/apps" "$root/DEBIAN"
cp -a "$app" "$root/usr/lib/dionysos-glass"
rm -f "$root/usr/lib/dionysos-glass/dionysos-glass.png"
ln -s ../lib/dionysos-glass/dionysos-glass "$root/usr/bin/dionysos-glass"
install -m644 "$app/dionysos-glass.png" "$root/usr/share/icons/hicolor/512x512/apps/dionysos-glass.png"
install -m644 "$here/../dionysos-glass.desktop" "$root/usr/share/applications/dionysos-glass.desktop"
install -m644 "$here/apparmor" "$root/usr/share/dionysos-glass/apparmor"
install -m644 "$here/../../LICENSE" "$root/usr/share/doc/dionysos-glass/copyright"
install -m755 "$here/postinst" "$here/prerm" "$root/DEBIAN/"
# Bac à sable de Chromium : par les espaces de noms (profil AppArmor), pas par un binaire setuid.
chmod 755 "$root/usr/lib/dionysos-glass/dionysos-glass"

cat > "$root/DEBIAN/control" <<CONTROL
Package: dionysos-glass
Version: ${version/-r/-}
Architecture: amd64
Maintainer: PIWI10 <150927871+PIWI10@users.noreply.github.com>
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: libgtk-3-0t64 | libgtk-3-0, libayatana-appindicator3-1, libnss3, libgbm1, libasound2t64 | libasound2, libxkbcommon-x11-0
Recommends: pipewire-bin
Section: net
Priority: optional
Homepage: https://github.com/PIWI10/dionysos-glass
Description: Discord in a Rust window, with Vencord built in
 Unofficial Discord client, fork of Dorion (Tauri + CEF), with a pinned
 Vencord, a frosted glass theme and Chromium's sandbox on.
CONTROL
dpkg-deb --root-owner-group -Zxz --build "$root" "$out" >/dev/null
echo "✓ $out ($(du -h "$out" | cut -f1))"
