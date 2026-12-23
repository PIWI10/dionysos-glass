Discord in a Rust window with your own Vencord and a frosted glass theme. Fork of [Dorion](https://github.com/SpikeHD/Dorion) 7.1.0.

## New in this version

- **Updates reopen the app** (Linux): with a well-filled profile, the previous version could still be closing when the new
  one started, and the app did not come back. The new version now waits for it. The update itself was always installed:
  if this happens to you while leaving 7.1.0-r7 or older, just open the app again.
- The update notice speaks of Dionysos Glass, in French or English.
- Windows: installer also in French, temporary files of past updates removed. Checked on Windows 11 with the antivirus on:
  one-line install, installer opened by hand and self-update raise no alert. Calls confirmed, camera and screen sharing included.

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
