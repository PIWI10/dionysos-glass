Discord in a Rust window with your own Vencord and a frosted glass theme. Fork of [Dorion](https://github.com/SpikeHD/Dorion) 7.1.0.

## New in this version

Security release: please update.

- **Chromium 158** instead of 146 on Linux, which lacked fixes for flaws already used in attacks. New versions are now
  looked for every week.
- **Local network protected**: a script in the Discord page could read your router, your NAS or services on your computer
  through the app. These addresses are now refused.
- **Notifications**: the text of received messages is no longer interpreted as markup (Linux).
- Huge pictures refused before they fill the memory, updates over HTTPS only and never twice at once, build machines
  without write access to this repository.
- The settings page now says when an update check failed, instead of "up to date".
- Dorion's startup animation removed.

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
| `dionysos-glass-linux-x86_64.tar.gz` | Linux x86_64 (CEF / Chromium 158 bundled) |
| `dionysos-glass-amd64.deb` | Debian, Ubuntu, Mint |
| `dionysos-glass-windows-x64-setup.exe` | Windows 10/11 x64 (WebView2) |
| `dionysos-glass-macos-arm64.dmg` | macOS on Apple Silicon (system WebKit) |

> The Windows build is checked on a fresh Windows machine; the macOS file, when present, is still the 7.1.0
> build and has not been tried on a real Mac yet.
> They are not signed: expect a SmartScreen warning on Windows and a Gatekeeper warning on macOS.
