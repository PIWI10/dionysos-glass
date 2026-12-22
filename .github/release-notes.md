Discord in a Rust window with your own Vencord and a frosted glass theme. Fork of [Dorion](https://github.com/SpikeHD/Dorion) 7.1.0.

## New in this version

- **Calls confirmed**: camera and screen sharing on Linux reach the others, on a real call, with Tailscale on.
- **macOS is back**: this version, tested on a real Mac (install, settings, a real call received), with its own icon.
- **Theme**: the settings window, the dialogs and the voice panel no longer let the page behind show through.

7.1.0-r6 was a security release (Chromium 158, local network protected): update if you are on an older version.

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

> The Windows build is checked on a fresh Windows machine, the macOS build was tried on a real Mac (M6, macOS 27.3).
> They are not signed: expect a SmartScreen warning on Windows and a Gatekeeper warning on macOS.
