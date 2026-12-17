<!-- vitrine:debut -->
<p align="center">
  <img src="docs/vitrine/logo.png" width="200" alt="Dionysos Glass logo">
</p>

<h1 align="center">Dionysos Glass: Discord in Rust, with your own Vencord</h1>

<p align="center"><b>A Discord client in a Rust window, with voice, screen sharing and your own Vencord, built locally.</b></p>

<p align="center">
  A fork of <a href="https://github.com/SpikeHD/Dorion">Dorion</a> 7.1: Chromium 146 through CEF, no code downloaded at launch, sandbox back on.<br>
  A frosted glass theme over the picture of your choice, with nothing blurred live. Installed with one command.
</p>

<p align="center">
  <img src="docs/vitrine/badge-1.png" height="24" alt="Rust: Tauri + CEF 146">
  <img src="docs/vitrine/badge-2.png" height="24" alt="fork of: SpikeHD/Dorion">
  <img src="docs/vitrine/badge-3.png" height="24" alt="Vencord: built locally">
  <img src="docs/vitrine/badge-4.png" height="24" alt="licence: GPL-3.0">
</p>

<p align="center">
  <a href="#why-this-fork">Why this fork</a> ·
  <a href="#features">Features</a> ·
  <a href="#install">Install</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#architecture">Architecture</a> ·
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

> 🇫🇷 [Version française](README.fr.md)

A Discord client **in Rust** for Linux, with **your own Vencord** built locally and a glass theme.
It is a fork of [Dorion](https://github.com/SpikeHD/Dorion) 7.1.0 (Tauri + CEF/Chromium 146),
under the same GPL-3.0 licence.

> Dorion's original README is kept in [`README.dorion.md`](README.dorion.md).

<p align="center">
  <img src="docs/demo.gif" width="760" alt="Dionysos Glass with three backgrounds: the frosted glass columns take the colour of the picture">
</p>

<sub>Real captures of the app, one per background picture (`scripts/glass-wallpaper.sh`). Names, avatars and server icons are blurred.</sub>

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
| Chromium sandbox | off (`--no-sandbox`) | **on for web pages** (namespaces + seccomp, `chrome://sandbox`: "adequately sandboxed") |
| WebRTC policy | default | public **and** private interfaces (for Tailscale; not yet checked on a call) |
| Updates | notifies about new Dorion releases (optional auto-install) | off (manual rebase) |
| Theme | none | `dionysos-glass.css` on by default |
| Folders | `~/.config/dorion`… | `~/.config/dionysos-glass`… (lives next to Dorion and Vesktop) |

## Features

- The whole of Discord in a native window: voice, video, screen sharing, DAVE end-to-end encryption
  (checked: `RTCPeerConnection`, `RTCRtpScriptTransform` and `getDisplayMedia` are there).
- **Your own Vencord**: 181 plugins plus yours (`vencord/userplugins/`), plugin settings imported from
  Vesktop. Your Vesktop themes (ClearVision…) and quickCss are copied into the themes folder and can be
  turned on in Dorion's settings (web Vencord does not read theme files).
- Dorion's features are kept: settings, title bar, global push-to-talk, tray icon, notifications,
  Rich Presence (rsRPC), multiple profiles, Dorion themes and plugins.
- **Dionysos Glass** theme: your background picture, sharp in the middle; **frosted glass** columns (a
  blurred copy of the same picture, aligned underneath); glass menus; violet accent; underlined PinDMs
  categories. Nothing is blurred live: both pictures are prepared once and embedded in the CSS.
- Its own logo (`assets/logo/dionysos.svg`), a bunch of glass grapes; `scripts/gen-icons.sh` makes
  every icon from it (app, window, tray, "unread" dot).

## Install

You need Rust (1.96 or newer), Node with pnpm, `curl` and `git`.

```bash
./install.sh               # builds, installs into ~/.local/opt, builds your Vencord, imports Vesktop
./install.sh --no-build    # reinstalls the last build
./install.sh --uninstall   # removes the app (keeps ~/.config/dionysos-glass)
```

You get a `dionysos-glass` command and a "Dionysos Glass" launcher that handles `discord://` links.
Vesktop is left alone.

## Usage

- **Add a Vencord plugin**: create `vencord/userplugins/<name>/index.ts`, run `vencord/build.sh` and
  restart the app. The `dionysosGlass` witness plugin shows the shape.
- **Import Vesktop's settings again**: delete `~/.config/dionysos-glass/vencord/settings.json`, then run
  `vencord/build.sh --import-vesktop` (applied on the next launch if Vencord has not saved anything in
  the app yet). Vesktop's themes and quickCss go to `~/.config/dionysos-glass/themes/`.
- **Background picture**: `scripts/glass-wallpaper.sh <picture or https://…>` (or `omarchy` for your
  current Omarchy wallpaper), then Ctrl+R in the app. Default: ClearVision's "sapphire" picture.
  Transparency: the `--dg-shade` (veil over the middle) and `--dg-frost-tint` (glass of the columns)
  variables at the top of `themes/dionysos-glass.css`, then run the script again.
- **Theme**: generated into `~/.config/dionysos-glass/themes/dionysos-glass.css` from
  `themes/dionysos-glass.css`; can be turned off in Dorion's settings.
- **Troubleshooting**:
  - `DIONYSOS_NO_SANDBOX=1 dionysos-glass` turns Chromium's sandbox off;
  - `DORION_DEBUG_PORT=9334 dionysos-glass` opens Chromium's dev tools port (CDP);
  - `DORION_EXTRA_CEF_ARGS="name=value;…"` adds Chromium switches.

## Updating

- **Vencord / Shelter**: change the commit (and the sha256 for Shelter) in [`pins.env`](pins.env), read
  the upstream diff, then `DIONYSOS_REBUILD_VENCORD=1 ./install.sh`.
- **Dorion's Shelter plugins**: `scripts/vendor-shelter-plugins.sh`, read `git diff vendor/`, commit,
  then `./install.sh`.
- **Dorion**: `git fetch upstream --tags`, then `git rebase <new tag>` on the `glass` branch (always
  the **tag**, never the "Release" commit), then `./install.sh`.

## Architecture

```
src-tauri/                      Rust (Tauri 2 + tauri-runtime-cef), Dorion's code
  src/injection/client_mod.rs   embedded Shelter + plugins, local Vencord, settings      [changed]
  src/main.rs                   CEF switches: sandbox, WebRTC policy                    [changed]
  src/release.rs                auto-update turned off                                  [changed]
  src/util/paths.rs             APP_DIR = dionysos-glass                                [changed]
  src/config.rs                 Vencord + glass theme by default                        [changed]
pins.env                        pinned versions of Shelter and Vencord
vendor/shelter-plugins/         Dorion's 13 Shelter plugins + SHA256SUMS
scripts/vendor-shelter-plugins.sh   copies those plugins again (updates)
scripts/gen-vendored-shelter.py     checks the sha256, generates the embedded fetch interceptor
scripts/dionysos-build.sh       checked Shelter (sha256) → plugins → binary → CEF
vencord/build.sh                pinned Vencord + userplugins → ~/.config/dionysos-glass/vencord
vencord/userplugins/            your Vencord plugins
themes/dionysos-glass.css       glass theme (source)
scripts/glass-wallpaper.sh      sharp + frosted picture → final theme in ~/.config
assets/logo/dionysos.svg        logo; scripts/gen-icons.sh rebuilds src-tauri/icons
install.sh                      user install
```

On launch, the Rust binary starts CEF (Chromium 146) on `https://discord.com/app` and injects, before
Discord's own code: the interceptor that serves the embedded Shelter plugins, Shelter, your Vencord
settings if there are none yet, then your `browser.js`. Vencord's CSS and the theme come after.
Checked: out of 1,059 requests while loading, none went to the mods' hosts.

## Known limits

- **Not lighter than Vesktop**: the engine is still Chromium (about 450 MB on disk and 0.9 GB of memory
  on the login page). What you gain is control over the code, not weight.
- **Partial sandbox**: web pages are isolated, but the GPU process and the utility processes run
  without seccomp (Chromium warns about it at startup). Dorion isolated nothing.
- Dorion's settings page has GitHub links (releases, repository): they are the only outgoing calls of
  Dorion's plugins, and only when you open those pages.
- Vencord plugin missing from the web build: **ShikiCodeblocks**. Translate uses Google (DeepL would
  need native code).
- The window runs under XWayland. Dorion has an open bug about dead keys on native Wayland (#542).
- **Not checked yet**: a real voice call, and screen sharing with the sandbox on. The screenshots in
  this repository are blurred (names, avatars, server icons).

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
