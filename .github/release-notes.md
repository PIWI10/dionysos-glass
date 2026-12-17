Discord in a Rust window with your own Vencord and a frosted glass theme. Fork of [Dorion](https://github.com/SpikeHD/Dorion) 7.1.0.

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
| `dionysos-glass-windows-x64-setup.exe` | Windows 10/11 x64 (WebView2) |
| `dionysos-glass-macos-arm64.dmg` | macOS on Apple Silicon (system WebKit) |

> Windows and macOS builds are made by CI and have not been tried on a real machine yet. They are not
> signed: expect a SmartScreen warning on Windows and a Gatekeeper warning on macOS.
