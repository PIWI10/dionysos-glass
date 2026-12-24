Discord in a Rust window with your own Vencord and a frosted glass theme. Fork of [Dorion](https://github.com/SpikeHD/Dorion) 7.1.0.

## New in this version

- **PC sound in screen sharing** (Linux), without the voices of the call: your viewers hear the game, not themselves.
- **Shortcuts that work in a game**: `dionysos-glass --call toggle-mute`, `toggle-deafen`, `leave`… to bind in your desktop.
- **Omarchy bar widget**: current voice channel, microphone and headset.
- **Saved themes**, switched in one click; on Omarchy, the app can follow the desktop's wallpaper and accent colour live.
- **Detached windows** (call, stream) now open on Linux.
- **Go back to the previous version** in one click, from the settings page (Linux, macOS). macOS now updates in one click too.
- Streams start in 1080p at 60 FPS instead of "Source, 120 FPS", and the app says when another one is using your camera.
- Versions are now numbered by date (2026.12.0). The base is still Dorion 7.1.0.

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
