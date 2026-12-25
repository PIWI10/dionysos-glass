<!-- vitrine:debut -->
<p align="center">
  <img src="docs/vitrine/logo.png" width="200" alt="Dionysos Glass logo">
</p>

<h1 align="center">Dionysos Glass: Discord in Rust, with your own Vencord</h1>

<p align="center"><b>A Discord client in a Rust window, with voice, screen sharing and your own Vencord built in.</b></p>

<p align="center">
  A fork of <a href="https://github.com/SpikeHD/Dorion">Dorion</a> 7.1: no code downloaded at launch, Vencord and Shelter pinned, Chromium sandbox back on (Linux).<br>
  A frosted glass theme over the picture of your choice. Linux, Windows and macOS, installed with one command, nothing to build.
</p>

<p align="center">
  <img src="docs/vitrine/badge-1.png" height="24" alt="Rust: Tauri 2">
  <img src="docs/vitrine/badge-2.png" height="24" alt="Linux · Windows · macOS: one-command install">
  <img src="docs/vitrine/badge-3.png" height="24" alt="Vencord: built in">
  <img src="docs/vitrine/badge-4.png" height="24" alt="licence: GPL-3.0">
</p>

<p align="center">
  <a href="#why-this-fork">Why this fork</a> ·
  <a href="#platforms">Platforms</a> ·
  <a href="#features">Features</a> ·
  <a href="#install">Install</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#known-limits">Known limits</a>
</p>

<p align="center">
  <a href="#install"><img src="docs/vitrine/bouton-1.png" height="36" alt="Install"></a>
  <a href="#why-this-fork"><img src="docs/vitrine/bouton-2.png" height="36" alt="Why this fork"></a>
</p>

<p align="center">
  <img src="docs/vitrine/hero.png" width="100%" alt="The Dionysos Glass theme on the &quot;sapphire&quot; picture: frosted glass columns, sharp picture in the middle (names and avatars blurred).">
</p>
<p align="center"><sub>The Dionysos Glass theme on the "sapphire" picture: frosted glass columns, sharp picture in the middle (names and avatars blurred).</sub></p>
<!-- vitrine:fin -->

> 🍇 [Presentation page](https://piwi10.github.io/dionysos-glass/): try the theme with your own picture, in your browser.
>
> 🇫🇷 [Version française](README.fr.md)

A Discord client **in Rust** for Linux, Windows and macOS, with **your own Vencord** and a glass theme.
It is a fork of [Dorion](https://github.com/SpikeHD/Dorion) 7.1.0 (Tauri + CEF/Chromium),
under the same GPL-3.0 licence.

> Dorion's original README is kept in [`README.dorion.md`](README.dorion.md).

<p align="center">
  <img src="docs/demo.gif" width="760" alt="Dionysos Glass with three backgrounds: the frosted glass columns take the colour of the picture">
</p>

<sub>Real captures of the app, one per background picture (`dionysos-glass --wallpaper`). Names, avatars and server icons are blurred.</sub>

<table>
  <tr>
    <td><img src="docs/screenshots/sapphire.png" alt="Sapphire background"></td>
    <td><img src="docs/screenshots/mars.png" alt="Orange planet background"></td>
    <td><img src="docs/screenshots/montagne.png" alt="Black and white mountains background"></td>
  </tr>
  <tr>
    <td align="center"><sub>sapphire (default)</sub></td>
    <td align="center"><sub>planet</sub></td>
    <td align="center"><sub>mountains</sub></td>
  </tr>
</table>

## Why this fork

Dorion already runs Discord in a Rust window, **with voice and screen sharing** on Linux (it ships
CEF since 7.0). But on every launch it downloads code and injects it into your logged-in session
(Vencord "devbuild", Shelter and 13 Shelter plugins), with no pinned version, and it turns
Chromium's sandbox off. Dionysos Glass fixes that:

| | Dorion 7.1.0 | Dionysos Glass |
|---|---|---|
| Vencord | downloaded on every launch (devbuild) | **your local build**: pinned Vencord + your plugins |
| Shelter | downloaded on every launch | embedded at build time, **commit + sha256 pinned** |
| Dorion's 13 Shelter plugins | downloaded on every launch (spikehd.dev, yellowsink.github.io) | **copied into `vendor/`**, sha256 checked, served locally; any other download from those hosts is refused |
| Chromium engine (Linux) | 146 (April 2026) | **158**, pinned by sha256 and checked weekly for newer builds |
| Local network | a script in the page can read your router, NAS or this computer's services through the app | **refused** (private addresses, DNS and redirects included; only HTTPS services with a valid certificate stay reachable) |
| Chromium sandbox | off (`--no-sandbox`) | **on for web pages** (namespaces + seccomp, `chrome://sandbox`: "adequately sandboxed") |
| WebRTC network (Linux) | all interfaces: a Tailscale interface blocks calls on « DTLS connecting » | **default-route interfaces only**, written as a CEF profile preference (CEF ignores the command-line switch) |
| Updates | notifies about new Dorion releases (optional auto-install) | notice in the app, **installed in one click** after a SHA-256 check; nothing is installed on its own |
| PC sound in a screen share (Linux) | the whole output, call included: viewers hear themselves | **every app except Discord** |
| Theme | none | glass theme on by default, **settings page** (picture, transparency, blur, accent colour) |
| Folders | `~/.config/dorion`… | `dionysos-glass` folders (lives next to Dorion and Vesktop) |
| Install | packages, or build from source | **one command** (prebuilt), or build from source |

The sandbox and WebRTC rows are about Linux, where Dorion (and so Dionysos Glass) bundles CEF.
On Windows and macOS the app uses the system webview (WebView2, WebKit), as Dorion does.

## Platforms

| System | Engine | Package | State |
|---|---|---|---|
| Linux x86_64 | CEF (Chromium 158), bundled | `install.sh`, `.deb`, AUR | used by the author (Arch); **tested** on fresh Ubuntu 22.04 and 24.04 |
| Windows 10/11 x64 | WebView2 (Edge) | NSIS installer, `install.ps1` | **tested** on a fresh Windows (Server 2025), real call on Windows 11 |
| macOS (Apple Silicon) | system WebKit | `.dmg`, installed by `install.sh` | **tested** on a real Mac (M6, macOS 27.3), one-click update included |

Tests: [the smoke test](.github/workflows/smoke-test.yml) installs the latest release with the commands
below on fresh GitHub machines, starts it and checks it: Discord page, Shelter, Vencord, theme, network used by
calls next to a fake Tailscale interface, video codecs offered, accents typed on a French keyboard (Ubuntu); page,
Shelter plugins and install (Windows). Before each release, the packages go through the same
checks plus a real self-update, on Linux and Windows. On **Ubuntu 23.10 and newer**, `install.sh` asks for `sudo`
once to install an AppArmor profile that lets Chromium's sandbox run (as Chrome or VS Code do); without it
the app still starts, without the sandbox. A minimal Ubuntu (no desktop) also needs
`libgtk-3-0 libnss3 libgbm1 libayatana-appindicator3-1 libxkbcommon-x11-0` (the `.deb` pulls them in). On **Linux Mint (Cinnamon)**, the
menu does not watch `~/.local/share/applications` if it did not exist when the session started: for an
account's very first personal launcher, `install.sh` offers to reload Cinnamon (Ctrl+Alt+Esc does the same).

Windows and macOS builds are not signed: expect a SmartScreen warning (Windows) and a Gatekeeper
warning (macOS; `install.sh` removes the download quarantine for you).

## Features

- The whole of Discord in a native window: voice, video, screen sharing, DAVE end-to-end encryption
  (checked on Linux: `RTCPeerConnection`, `RTCRtpScriptTransform` and `getDisplayMedia` are there).
- **Vencord built in**: a pinned Vencord with 181 plugins plus yours (`vencord/userplugins/`), compiled
  into the app. On first launch your Vencord plugin settings are picked up from **Vesktop** or
  **Vencord Desktop** if you have one of them, on any system.
- **Share your screen with the PC's sound** (Linux): games, music and videos are heard, the voices of the call are not,
  so nobody hears themselves. It needs PipeWire and its tools (`pw-loopback`, `pw-dump`, `pw-link`), present on current
  desktops; without them the share works, silently. Default quality: 1080p at 60 FPS if yours was "Source" or 120 FPS.
- **Shortcuts that work in a game**: `dionysos-glass --call toggle-mute` (and `mute`, `unmute`, `toggle-deafen`,
  `toggle-camera`, `leave`) acts on the running app at once. Bind it in your desktop; see [Usage](#usage).
- **[Omarchy](https://omarchy.org) bar widget**: the current voice channel, your microphone and headset, one click away.
- **Detached windows** (call, stream) on Linux too, with the theme.
- Dorion's features are kept: settings, title bar, global push-to-talk, tray icon, notifications,
  Rich Presence (rsRPC), multiple profiles, Dorion themes and plugins.
- **Dionysos Glass** theme: your background picture, sharp in the middle; **frosted glass** columns (a
  blurred copy of the same picture, aligned underneath); glass menus; underlined PinDMs categories. Nothing is
  blurred live: both pictures are prepared once, in Rust, and embedded in the CSS. Without a picture: a
  violet night gradient.
- **Settings page** (Discord settings → Dionysos Glass, in English or French): picture, veil, column tint, blur
  and accent colour, applied at once. The accent comes from the picture, from the current
  Omarchy theme, or from you; button text always stays readable (contrast of 4.5 or more).
- **Saved themes**: keep several looks and switch in one click. On Omarchy, the app can follow the desktop's wallpaper and
  accent colour live.
- **Updates in one click**: the app says when a new version is out, downloads it, checks its SHA-256, installs it and
  reopens. **And back**: the same page puts the previous version back (Linux without the AUR or the `.deb`, macOS). With the `.deb`, it opens the release page instead;
  the AUR package is updated by your AUR helper.
- Its own logo (`assets/logo/dionysos.svg`), a bunch of glass grapes; `scripts/gen-icons.sh` makes
  every icon from it (app, window, tray, "unread" dot).

## Install

**Linux and macOS** — nothing to build, no Rust, Node or ImageMagick:

```bash
curl -fsSL https://raw.githubusercontent.com/PIWI10/dionysos-glass/glass/install.sh | bash
```

**Windows** — in a PowerShell window (Start menu → PowerShell; not Win+R, which the antivirus treats as suspicious):

```powershell
irm https://raw.githubusercontent.com/PIWI10/dionysos-glass/glass/install.ps1 | iex
```

Both download the latest [release](https://github.com/PIWI10/dionysos-glass/releases/latest), check it
against `SHA256SUMS` and install it for your user only. On Linux you get a `dionysos-glass` command and a
"Dionysos Glass" launcher that handles `discord://` links; on macOS, `~/Applications/Dionysos Glass.app`;
on Windows, a Start menu entry. Vesktop is left alone.

**Debian, Ubuntu, Mint**, as a system package. Preferred on Ubuntu 23.10 and newer: its AppArmor profile covers a file
only root can change, while the one `install.sh` sets covers a file in your home folder:

```bash
curl -fLO https://github.com/PIWI10/dionysos-glass/releases/latest/download/dionysos-glass-amd64.deb
sudo apt install ./dionysos-glass-amd64.deb
```

**Arch**: `yay -S dionysos-glass-bin` ([AUR](https://aur.archlinux.org/packages/dionysos-glass-bin)).

```bash
bash install.sh --uninstall     # Linux / macOS: removes the app, keeps your settings
bash install.sh --from-source   # Linux: builds from a clone (Rust 1.96+, Node + pnpm, git)
```

## Usage

- **Look**: Discord settings → **Dionysos Glass**. The settings are kept in `glass.json` in the app's folder
  (`~/.config/dionysos-glass` on Linux), next to your picture.
- **Shortcuts for calls**: bind `dionysos-glass --call <action>` in your desktop (on macOS, the command is
  `~/Applications/Dionysos\ Glass.app/Contents/MacOS/dionysos-glass`). With Hyprland:

  ```
  bind = SUPER, F9, exec, dionysos-glass --call toggle-mute
  # hold to talk: open the microphone while the key is down
  bind = , mouse:276, exec, dionysos-glass --call unmute
  bindr = , mouse:276, exec, dionysos-glass --call mute
  ```

  For your own bar or script: `--call status` prints the call as one line of JSON, `--call follow` prints a line at each change.
- **Omarchy widget** (left click: the call's card; right click: mute; middle click: deafen):

  ```bash
  git clone --depth 1 https://github.com/PIWI10/dionysos-glass /tmp/dionysos-glass
  cp -r /tmp/dionysos-glass/packaging/omarchy-widget ~/.config/omarchy/plugins/piwi.dionysos-glass
  omarchy-shell shell rescanPlugins; omarchy bar put piwi.dionysos-glass --section right
  ```
- **From a terminal** (scripts, theme switchers): `dionysos-glass --wallpaper <picture>`, then Ctrl+R in the app;
  `--wallpaper none` goes back to the gradient.
- **Add a Vencord plugin** (needs a clone, git, Node and pnpm): create `vencord/userplugins/<name>/index.ts`,
  then `vencord/build.sh --install` and restart the app. Your build takes precedence over the one inside
  the app. The `dionysosGlass` witness plugin shows the shape.
- **Theme**: the app writes `dionysos-glass.css` in its themes folder and rebuilds it when your settings or the app
  change. To edit the CSS by hand, copy it under another name and pick that one in Dorion's settings.
- **Updates**: Discord settings → Dionysos Glass → Check for updates. The notice at launch can be turned off in
  Dorion's settings.
- **Troubleshooting** (Linux):
  - `dionysos-glass --safemode` starts without the mods, the theme and the plugins;
  - `DIONYSOS_NO_SANDBOX=1 dionysos-glass` turns Chromium's sandbox off;
  - `DORION_DEBUG_PORT=9334 dionysos-glass` opens Chromium's dev tools port (CDP): any program on the computer can then drive your session, so close the app when done;
  - `DORION_EXTRA_CEF_ARGS="name=value;…"` adds Chromium switches.

## Updating

- **Releases**: raise [`VERSION`](VERSION), then push the `glass-<VERSION>` tag. [The workflow](.github/workflows/glass-release.yml)
  builds Linux, Windows and macOS, installs, checks and updates the packages on fresh Ubuntu and Windows machines, and only then
  publishes the release with its `SHA256SUMS`. Without a tag (run by hand), it builds and checks only.
- **Vencord / Shelter / Chromium**: every Monday, [the upstream watch](.github/workflows/upstream-watch.yml) builds the latest
  versions into the app, checks it on a fresh Ubuntu and opens a pull request (an issue if the check fails). Nothing
  is merged on its own: read the upstream diff first. By hand: `python scripts/bump-pins.py`, which rewrites [`pins.env`](pins.env).
- **AUR**: `packaging/aur/PKGBUILD` (version and sha256), once the release is out.
- **Dorion's Shelter plugins**: `scripts/vendor-shelter-plugins.sh`, read `git diff vendor/`, commit.
- **Dorion**: the watch opens an issue for each new release; `git fetch upstream --tags`, then `git rebase <new tag>` on the `glass` branch (always
  the **tag**, never the "Release" commit).

## Architecture

```
src-tauri/                      Rust (Tauri 2 + tauri-runtime-cef), Dorion's code
  src/injection/client_mod.rs   embedded Shelter, plugins and Vencord; settings import  [changed]
  src/glass.rs                  glass theme: settings, picture, accent colour           [new]
  src/main.rs                   CEF switches: sandbox                                   [changed]
  src/share_audio.rs            PC sound in screen sharing, without the call (PipeWire) [new]
  src/remote.rs                 `--call`: shortcuts and widget, through a local socket  [new]
  src/webrtc_policy.rs          WebRTC limited to the default route (CEF profile pref)  [new]
  src/release.rs                updates and rollback, SHA-256, install and restart      [changed]
  src/util/paths.rs             APP_DIR = dionysos-glass                                [changed]
  src/config.rs                 Vencord + glass theme by default                        [changed]
pins.env                        pinned versions of Shelter, Vencord and Chromium
scripts/fetch-cef-runtime.py    pinned Chromium (CEF), sha256 checked
vendor/shelter-plugins/         Dorion's 13 Shelter plugins + SHA256SUMS
scripts/vendor-shelter-plugins.sh   copies those plugins again (updates)
scripts/gen-vendored-shelter.py     checks the sha256, generates the embedded fetch interceptor
scripts/fetch-shelter.py        pinned Shelter, sha256 checked (Python, any system)
scripts/dionysos-build.sh       Shelter → plugins → Vencord → binary → CEF (build from source)
vencord/build.sh                pinned Vencord + userplugins → embedded (--install: your own build)
vencord/userplugins/            your Vencord plugins; dionysosGlass: settings page, calls, detached windows
packaging/                      .deb (make-deb.sh, AppArmor), AUR (PKGBUILD) and the Omarchy widget
docs/, scripts/gen-site.py      presentation page (texts and template in scripts/site/)
VERSION                         version compared with the latest release
scripts/bump-pins.py            latest Vencord, Shelter and Chromium into pins.env
themes/dionysos-glass.css       glass theme (source)
assets/logo/dionysos.svg        logo; scripts/gen-icons.sh rebuilds src-tauri/icons (Mac icon: gen-macos-icon.sh)
install.sh / install.ps1        one-command install (Linux, macOS / Windows)
.github/workflows/glass-release.yml   builds and checks, release on glass-* tags
.github/workflows/upstream-watch.yml  weekly watch: Vencord, Shelter, Chromium, Dorion
.github/smoke/                  checks run in the installed app, self-update included
```

On launch, the Rust binary opens `https://discord.com/app` (CEF on Linux, the system webview elsewhere) and injects, before
Discord's own code: the interceptor that serves the embedded Shelter plugins, Shelter, your Vencord
settings if there are none yet, then your `browser.js`. Vencord's CSS and the theme come after.
Checked on Linux: out of 1,059 requests while loading, none went to the mods' hosts. The app itself asks GitHub for
the number of the latest version, and downloads nothing until you click.

## Known limits

- **Security, what remains**: Discord's own content security policy is off in the main window, as in Dorion (mods and
  themes need it), so install only plugins you trust: they can do anything your Discord account can. Releases are checked
  against `SHA256SUMS` published next to them, not signed: they are as safe as this GitHub account.
- **Not lighter than Vesktop**: the engine is still Chromium (about 450 MB on disk and 0.9 GB of memory
  on the login page). What you gain is control over the code, not weight.
- **Partial sandbox**: web pages are isolated, but the GPU process and the utility processes run
  without seccomp (Chromium warns about it at startup). Dorion isolated nothing.
- Dorion's settings page has GitHub links (releases, repository): they are the only outgoing calls of
  Dorion's plugins, and only when you open those pages.
- Vencord plugin missing from the web build: **ShikiCodeblocks**. Translate uses Google (DeepL would
  need native code).
- **Video on Linux**: Linux CEF cannot encode H264 while Discord's web client offers H264 first, so camera
  and screen share reached nobody. Dionysos Glass removes H264 from the codecs offered to the voice server
  when the engine cannot encode it: the server picks VP8. Confirmed on a real call (camera and screen share, Tailscale on).
  Two apps cannot use the same webcam at once: the app says so when yours is taken. VP8 is encoded by the processor:
  1080p at 60 FPS takes about two cores. The graphics card is not used: this engine only offers it for AV1, on some cards.
- **PC sound** takes every app: a single app cannot be picked yet, and another Discord open next to this one is heard too.
- The window runs under XWayland, where dead keys work (`ê ô ë`, checked on X11). Dorion has an open bug about them
  on native Wayland (#542).
- **Not checked yet**: microphone, camera and screen sharing from a Mac (a real call was received there, sound and
  video). Calls work both ways on Linux and on Windows 11, camera and screen sharing included. The screenshots in this repository are blurred (names, avatars, server icons).

## Why not webapps-rs (WebKitGTK)

Tested on 2026-12-17 with a local loopback (two WebRTC connections in the same page, not a real call):

1. **WebKitGTK 2.54.3**: no WebRTC at all (`RTCPeerConnection` is missing). Arch turned it on in
   **2.54.5** (2026-12-14, with librice).
2. **WebKitGTK 2.54.5**: the audio link comes up (about 48 KB received), but **frame transforms**
   (`RTCRtpScriptTransform`, which Discord's DAVE encryption has gone through since March 2026) see
   **no frame at all**. Control: the same script in Chromium/CEF passes frames both ways. So Discord
   voice cannot work.

The gap is in the engine, not in webshell: 2.54 still uses the **GStreamer** WebRTC backend
(`webrtcbin`), which has no frame transforms. Good news: WebKit **removed that backend** on 2026-07-24
("[GStreamer] Remove the GstWebRTC backend") and now turns on **libwebrtc** (Safari's and Chrome's,
which has `LibWebRTCRtpSender/ReceiverTransformBackend`) whenever `ENABLE_WEB_RTC` is on. The next major
WebKitGTK release should therefore lift the block; Discord voice will still have to be tried for real.

## Licence

GPL-3.0, like Dorion (© SpikeHD and contributors). Changes © PIWI10.

<!-- vitrine:avis:debut -->
## Disclaimer

Unofficial client, not affiliated with Discord Inc. Discord is a trademark of its owner. Modifying the client (Vencord, Shelter) breaks Discord's Terms of Service: use it at your own risk.
<!-- vitrine:avis:fin -->

<!-- vitrine:famille:debut -->
---

<p align="center"><sub>
  <b>Rust apps</b>, from the same family:<br>
  <a href="https://github.com/PIWI10/FM-RS">FM-RS</a> ·
  <a href="https://github.com/PIWI10/webapps-rs">webapps-rs</a> ·
  <a href="https://github.com/PIWI10/zapfast-glass">ZapFast Glass</a>
</sub></p>
<!-- vitrine:famille:fin -->
