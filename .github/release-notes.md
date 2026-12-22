Discord in a Rust window with your own Vencord and a frosted glass theme. Fork of [Dorion](https://github.com/SpikeHD/Dorion) 7.1.0.

## New in this version

- **Settings page** (Discord settings → Dionysos Glass): picture, transparency, blur and accent colour.
- **Accent colour** taken from your picture or from the current Omarchy theme, or your own.
- **One-click updates**: the app tells you about new versions, checks their SHA-256, installs them and reopens.
- **Windows fix**: on the first launch, Discord could open without Vencord, the theme and the settings (15 times out of 21
  on test machines). The app now waits for the page.
- **`.deb`** for Debian, Ubuntu and Mint, and an **AUR** package (`dionysos-glass-bin`).
- Vencord updated. OpenSSL is now built in: no `libssl` needed on the system.
- Every Linux package is now installed and checked on a fresh Ubuntu before it is published.

Coming from 7.1.0-r4 or older, update once more by hand with the command below; the app does it from then on.

## Install

**Linux / macOS** (no Rust, Node or ImageMagick needed):

```bash
curl -fsSL https://raw.githubusercontent.com/PIWI10/dionysos-glass/glass/install.sh | bash
```

**Windows** (PowerShell):

```powershell
irm https://raw.githubusercontent.com/PIWI10/dionysos-glass/glass/install.ps1 | iex
```

Or download the file for your system below and check it against `SHA256SUMS`.

| File | System |
|---|---|
| `dionysos-glass-linux-x86_64.tar.gz` | Linux x86_64 (CEF / Chromium 146 bundled) |
| `dionysos-glass-amd64.deb` | Debian, Ubuntu, Mint |
| `dionysos-glass-windows-x64-setup.exe` | Windows 10/11 x64 (WebView2) |
| `dionysos-glass-macos-arm64.dmg` | macOS on Apple Silicon (system WebKit) |

> The Windows build is checked on a fresh Windows machine; the macOS build has not been tried on a real Mac yet.
> They are not signed: expect a SmartScreen warning on Windows and a Gatekeeper warning on macOS.
