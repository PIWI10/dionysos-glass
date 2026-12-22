#!/usr/bin/env bash
# Installe Dionysos Glass pour l'utilisateur courant (Linux ou macOS), sans toucher à Vesktop.
#
#   curl -fsSL https://raw.githubusercontent.com/PIWI10/dionysos-glass/glass/install.sh | bash
#
#   install.sh                 télécharge la dernière version (aucun outil de compilation requis)
#   install.sh --from-source   compile depuis ce dépôt (Rust, Node + pnpm, git), Linux seulement
#   install.sh --uninstall     retire l'appli (garde tes réglages)
#
# Windows : install.ps1 (PowerShell).
set -euo pipefail

repo="PIWI10/dionysos-glass"
mode="${1:-download}"

case "$(uname -s)" in
  Linux) os=linux ;;
  Darwin) os=macos ;;
  *) echo "✗ Système non pris en charge ici : sous Windows, utiliser install.ps1" >&2; exit 1 ;;
esac

# Linux
opt="$HOME/.local/opt/dionysos-glass"
bin="$HOME/.local/bin/dionysos-glass"
desktop="$HOME/.local/share/applications/dionysos-glass.desktop"
icon="$HOME/.local/share/icons/hicolor/256x256/apps/dionysos-glass.png"
# macOS
app="$HOME/Applications/Dionysos Glass.app"

apparmor_file="/etc/apparmor.d/dionysos-glass"

# Ubuntu 23.10+ : AppArmor interdit les espaces de noms utilisateur aux programmes sans profil, et le
# bac à sable de Chromium ne démarre pas. Ce profil les autorise pour Dionysos Glass seulement (comme
# Chrome ou VS Code). Sans lui, l'appli tourne quand même, mais sans bac à sable.
apparmor_profile() {
  [ "$(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns 2>/dev/null)" = 1 ] || return 0
  command -v apparmor_parser >/dev/null || return 0
  echo "→ AppArmor bloque le bac à sable de Chromium ici : pose du profil dionysos-glass (sudo)"
  local profile='abi <abi/4.0>,
include <tunables/global>

# Dionysos Glass : espaces de noms utilisateur pour le bac à sable de Chromium (CEF).
profile dionysos-glass @{HOME}/.local/opt/dionysos-glass/dionysos-glass flags=(unconfined) {
  userns,
  include if exists <local/dionysos-glass>
}'
  if printf '%s\n' "$profile" | sudo tee "$apparmor_file" >/dev/null && sudo apparmor_parser -r "$apparmor_file"; then
    echo "✓ Profil AppArmor posé : bac à sable Chromium actif"
  else
    echo "• Profil non posé : Dionysos Glass tournera sans bac à sable Chromium" >&2
  fi
}

uninstall() {
  if [ "$os" = linux ]; then
    rm -rf "$opt" "$bin" "$desktop" "$icon"
    if [ -f "$apparmor_file" ]; then
      sudo apparmor_parser -R "$apparmor_file" 2>/dev/null || true
      sudo rm -f "$apparmor_file" || true
    fi
  else
    rm -rf "$app"
  fi
  echo "✓ Dionysos Glass retiré (réglages gardés)"
}

running() {
  pgrep -x dionysos-glass >/dev/null 2>&1 || pgrep -f "Dionysos Glass.app/" >/dev/null 2>&1
}

sha256() {
  if command -v sha256sum >/dev/null; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

# Cinnamon ne surveille pas ~/.local/share/applications s'il n'existait pas à l'ouverture de la
# session : le tout premier lanceur personnel d'un compte n'apparaît qu'après un rechargement.
apps_dir_was_missing=false
[ -d "$(dirname "$desktop")" ] || apps_dir_was_missing=true

refresh_menus() {
  # KDE : reconstruit son cache de lanceurs.
  for k in kbuildsycoca6 kbuildsycoca5; do
    command -v "$k" >/dev/null && { "$k" >/dev/null 2>&1 || true; break; }
  done
  case "${XDG_CURRENT_DESKTOP:-}" in *Cinnamon*) ;; *) return 0 ;; esac
  "$apps_dir_was_missing" || return 0
  echo "• Cinnamon ne verra ce lanceur qu'après un rechargement (premier lanceur personnel de ce compte)."
  local answer=n
  if [ -r /dev/tty ] && { exec 3</dev/tty; } 2>/dev/null; then
    printf "  Recharger Cinnamon maintenant ? Les fenêtres restent ouvertes. [O/n] " >/dev/tty
    read -r answer <&3 || answer=n
    exec 3<&-
    answer="${answer:-o}"
  fi
  case "$answer" in
    [oOyY]*)
      if dbus-send --session --type=method_call --dest=org.Cinnamon /org/Cinnamon org.Cinnamon.RestartCinnamon boolean:false 2>/dev/null; then
        echo "✓ Cinnamon rechargé : « Dionysos Glass » est dans le menu (Internet)"
        return 0
      fi ;;
  esac
  echo "  Pour le faire apparaître : Ctrl+Alt+Échap (recharge Cinnamon), ou se déconnecter puis se reconnecter."
}

write_desktop() {
  mkdir -p "$(dirname "$bin")" "$(dirname "$desktop")" "$(dirname "$icon")"
  ln -sfn "$opt/dionysos-glass" "$bin"
  cat > "$desktop" <<DESK
[Desktop Entry]
Type=Application
Name=Dionysos Glass
GenericName=Discord
Comment=Discord in Rust with your own Vencord
Exec=$bin %U
Icon=dionysos-glass
Terminal=false
Categories=Network;InstantMessaging;
Keywords=Discord;Vencord;Chat;Voice;
MimeType=x-scheme-handler/discord;
StartupWMClass=dionysos-glass
DESK
}

tmp=""
cleanup() { [ -n "$tmp" ] && rm -rf "$tmp"; return 0; }
trap cleanup EXIT

download() {
  local arch asset url expected
  arch="$(uname -m)"
  case "$os-$arch" in
    linux-x86_64) asset="dionysos-glass-linux-x86_64.tar.gz" ;;
    macos-arm64) asset="dionysos-glass-macos-arm64.dmg" ;;
    *) echo "✗ Pas de version précompilée pour $os-$arch : essayer --from-source" >&2; exit 1 ;;
  esac
  # Sur le disque : /tmp est souvent en mémoire, trop petit pour 500 Mo quand il est déjà rempli.
  local work="${TMPDIR:-${XDG_CACHE_HOME:-$HOME/.cache}}"
  mkdir -p "$work"
  tmp="$(mktemp -d "${work%/}/dionysos-glass.XXXXXX")"
  # DIONYSOS_RELEASE_URL : autre source des fichiers (tests, miroir), ex. file:///chemin/vers/dossier
  url="${DIONYSOS_RELEASE_URL:-https://github.com/$repo/releases/latest/download}"
  echo "→ $asset"
  curl -fL --progress-bar "$url/$asset" -o "$tmp/$asset"
  curl -fsSL "$url/SHA256SUMS" -o "$tmp/SHA256SUMS"
  expected="$(grep " $asset\$" "$tmp/SHA256SUMS" | cut -d' ' -f1)"
  if [ -z "$expected" ] || [ "$(sha256 "$tmp/$asset")" != "$expected" ]; then
    echo "✗ Somme SHA-256 incorrecte pour $asset : rien n'est installé" >&2
    exit 1
  fi

  if [ "$os" = linux ]; then
    tar -xzf "$tmp/$asset" -C "$tmp"
    rm -rf "$opt.new"
    mkdir -p "$(dirname "$opt")"
    mv "$tmp/dionysos-glass" "$opt.new"
    rm -rf "$opt" && mv "$opt.new" "$opt"
    write_desktop
    install -m644 "$opt/dionysos-glass.png" "$icon"
    command -v update-desktop-database >/dev/null && update-desktop-database -q "$(dirname "$desktop")" || true
    apparmor_profile
    echo "✓ Installé : commande dionysos-glass, lanceur « Dionysos Glass »"
    refresh_menus
  else
    local mnt
    mnt="$(mktemp -d)"
    hdiutil attach -nobrowse -quiet -mountpoint "$mnt" "$tmp/$asset"
    mkdir -p "$HOME/Applications"
    rm -rf "$app"
    cp -R "$mnt/Dionysos Glass.app" "$app"
    hdiutil detach -quiet "$mnt"
    # Build non signé : on retire la quarantaine posée par le téléchargement.
    xattr -dr com.apple.quarantine "$app" 2>/dev/null || true
    echo "✓ Installé : $app"
  fi
}

from_source() {
  [ "$os" = linux ] || { echo "✗ --from-source n'est prévu que sous Linux" >&2; exit 1; }
  local here
  here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]:-$0}")" && pwd)"
  [ -f "$here/scripts/dionysos-build.sh" ] || { echo "✗ --from-source se lance depuis un clone du dépôt" >&2; exit 1; }
  cd "$here"
  bash scripts/dionysos-build.sh
  rm -rf "$opt.new"
  mkdir -p "$opt.new"
  cp -a src-tauri/.cef/. "$opt.new/"
  install -m755 src-tauri/target/release/dionysos-glass "$opt.new/dionysos-glass"
  install -m644 src-tauri/icons/icon.png "$opt.new/dionysos-glass.png"
  rm -rf "$opt" && mv "$opt.new" "$opt"
  write_desktop
  install -m644 "$opt/dionysos-glass.png" "$icon"
  apparmor_profile
  echo "✓ Installé depuis les sources : commande dionysos-glass, lanceur « Dionysos Glass »"
  refresh_menus
}

case "$mode" in
  --uninstall) uninstall; exit 0 ;;
esac

if running; then
  echo "✗ Dionysos Glass est ouvert : le fermer avant d'installer" >&2
  exit 1
fi

case "$mode" in
  download) download ;;
  --from-source) from_source ;;
  *) echo "Usage : install.sh [--from-source | --uninstall]" >&2; exit 1 ;;
esac

echo "  Image de fond du thème : dionysos-glass --wallpaper <image>   (none = dégradé)"
