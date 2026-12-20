<p align="center">
  <img src="docs/vitrine/logo.png" width="200" alt="Logo de Dionysos Glass">
</p>

<h1 align="center">Dionysos Glass : Discord en Rust, avec ton Vencord</h1>

<p align="center">🇬🇧 <a href="README.md">English version</a></p>

Client Discord **en Rust** pour Linux, Windows et macOS, avec **ton propre Vencord** et un thème glass.
C'est un fork de [Dorion](https://github.com/SpikeHD/Dorion) 7.1.0 (Tauri + CEF/Chromium 146),
sous la même licence GPL-3.0.

> Le README d'origine de Dorion est dans [`README.dorion.md`](README.dorion.md).

<p align="center">
  <img src="docs/demo.gif" width="760" alt="Dionysos Glass avec trois images de fond : les colonnes en verre dépoli prennent la couleur de l'image">
</p>

<sub>Vraies captures de l'appli, une par image de fond (`dionysos-glass --wallpaper`). Noms, avatars et icônes de serveurs sont floutés.</sub>

<table>
  <tr>
    <td><img src="docs/screenshots/sapphire.png" alt="Image sapphire"></td>
    <td><img src="docs/screenshots/mars.png" alt="Image d'une planète orange"></td>
    <td><img src="docs/screenshots/montagne.png" alt="Image de montagnes en noir et blanc"></td>
  </tr>
  <tr>
    <td align="center"><sub>sapphire (par défaut)</sub></td>
    <td align="center"><sub>planète</sub></td>
    <td align="center"><sub>montagnes</sub></td>
  </tr>
</table>

## Pourquoi ce fork

Dorion fait déjà tourner Discord dans une fenêtre Rust, **avec le vocal et le partage d'écran**
sous Linux (il embarque CEF depuis la 7.0). Mais à chaque lancement, il télécharge du code qu'il
injecte dans ta session connectée (Vencord « devbuild », Shelter et 13 plugins Shelter) sans version
figée, et il coupe le bac à sable de Chromium. Dionysos Glass corrige ça :

| | Dorion 7.1.0 | Dionysos Glass |
|---|---|---|
| Vencord | téléchargé à chaque lancement (devbuild) | **ton build local**, Vencord épinglé + tes plugins |
| Shelter | téléchargé à chaque lancement | embarqué au build, **commit + sha256 épinglés** |
| 13 plugins Shelter de Dorion | téléchargés à chaque lancement (spikehd.dev, yellowsink.github.io) | **copiés dans `vendor/`**, sha256 vérifiés, servis en local ; tout autre téléchargement vers ces hôtes est refusé |
| Bac à sable Chromium | coupé (`--no-sandbox`) | **actif pour les pages** (espaces de noms + seccomp, `chrome://sandbox` : « adequately sandboxed ») |
| Réseau WebRTC (Linux) | toutes les interfaces : avec Tailscale, l'appel reste sur « Connexion du protocole DTLS » | **route par défaut seulement**, posée en préférence du profil CEF (CEF ignore l'option de ligne de commande) |
| Mises à jour | signale les nouvelles versions de Dorion (installation auto en option) | désactivées (rebase manuel) |
| Thème | aucun | `dionysos-glass.css` actif par défaut |
| Dossiers | `~/.config/dorion`… | dossiers `dionysos-glass` (cohabite avec Dorion/Vesktop) |
| Installation | paquets, ou compilation | **une commande** (précompilé), ou compilation |

Les lignes bac à sable et WebRTC concernent Linux, où Dorion (donc Dionysos Glass) embarque CEF.
Sous Windows et macOS, l'appli utilise le moteur web du système (WebView2, WebKit), comme Dorion.

## Plateformes

| Système | Moteur | Paquet | État |
|---|---|---|---|
| Linux x86_64 | CEF (Chromium 146), embarqué | `tar.gz`, installé par `install.sh` | utilisé par l'auteur (Arch) ; **testé** sur Ubuntu 22.04 et 24.04 neufs |
| Windows 10/11 x64 | WebView2 (Edge) | installeur NSIS, `install.ps1` | **testé** sur un Windows neuf (Server 2025) |
| macOS (Apple Silicon) | WebKit du système | `.dmg`, installé par `install.sh` | compilé par la CI, **pas encore essayé** |

Tests : [le smoke test](.github/workflows/smoke-test.yml) installe la dernière version avec les commandes
ci-dessous sur des machines GitHub neuves, la lance et la vérifie (page Discord, Shelter, Vencord, thème,
WebRTC sous Ubuntu ; page et plugins Shelter sous Windows). Sous **Ubuntu 23.10 et plus**, `install.sh`
demande `sudo` une fois pour poser un profil AppArmor qui laisse tourner le bac à sable de Chromium (comme
Chrome ou VS Code) ; sans lui, l'appli démarre quand même, sans bac à sable. Un Ubuntu minimal (sans bureau)
demande aussi `libgtk-3-0 libwebkit2gtk-4.1-0 libayatana-appindicator3-1 libxkbcommon-x11-0`. Sous **Linux Mint
(Cinnamon)**, le menu ne surveille pas `~/.local/share/applications` s'il n'existait pas à l'ouverture de la
session : pour le tout premier lanceur personnel d'un compte, `install.sh` propose de recharger Cinnamon
(Ctrl+Alt+Échap fait pareil).

Les versions Windows et macOS ne sont pas signées : avertissement SmartScreen (Windows) et Gatekeeper
(macOS ; `install.sh` retire pour toi la quarantaine du téléchargement).

## Fonctionnalités

- Discord complet dans une fenêtre native : vocal, vidéo, partage d'écran, chiffrement DAVE
  (vérifié sous Linux : `RTCPeerConnection`, `RTCRtpScriptTransform`, `getDisplayMedia` présents).
- **Vencord intégré** : un Vencord épinglé, 181 plugins + les tiens (`vencord/userplugins/`), compilé
  dans l'appli. Au premier lancement, tes réglages de plugins sont repris de **Vesktop** ou de
  **Vencord Desktop** si tu en as un, sur tous les systèmes.
- Fonctions de Dorion conservées : réglages, barre de titre, push-to-talk global, icône de tâches,
  notifications, Rich Presence (rsRPC), profils multiples, thèmes et plugins Dorion.
- Thème **Dionysos Glass** : ton image de fond nette au centre, colonnes en **verre dépoli** (copie
  floutée de la même image, alignée dessous), menus en verre, accent violet, catégories PinDMs soulignées.
  Aucun flou calculé en continu : `dionysos-glass --wallpaper <image>` prépare les deux images une fois
  (en Rust, sur tous les systèmes) et les intègre au CSS. Sans image : un dégradé violet nuit.
- Logo maison (`assets/logo/dionysos.svg`) : grappe de raisin en verre ; icônes générées par
  `scripts/gen-icons.sh` (appli, fenêtre, barre système, pastille « non lu »).

## Installation

**Linux et macOS** : rien à compiler, ni Rust, ni Node, ni ImageMagick :

```bash
curl -fsSL https://raw.githubusercontent.com/PIWI10/dionysos-glass/glass/install.sh | bash
```

**Windows**, dans PowerShell :

```powershell
irm https://raw.githubusercontent.com/PIWI10/dionysos-glass/glass/install.ps1 | iex
```

Les deux téléchargent la dernière [version](https://github.com/PIWI10/dionysos-glass/releases/latest),
la vérifient avec `SHA256SUMS` et l'installent pour ton utilisateur seulement. Sous Linux : commande
`dionysos-glass` et lanceur « Dionysos Glass » (liens `discord://`) ; sous macOS :
`~/Applications/Dionysos Glass.app` ; sous Windows : une entrée du menu Démarrer. Vesktop n'est pas touché.

```bash
bash install.sh --uninstall     # Linux / macOS : retire l'appli, garde tes réglages
bash install.sh --from-source   # Linux : compile depuis un clone (Rust 1.96+, Node + pnpm, git)
```

## Utilisation

- **Image de fond** : `dionysos-glass --wallpaper <image>` (JPEG, PNG ou WebP), puis Ctrl+R dans l'appli ;
  `--wallpaper none` revient au dégradé. Sous Windows : `& "$env:LOCALAPPDATA\Dionysos Glass\dionysos-glass.exe" --wallpaper <image>` (PowerShell) ; sous
  macOS : `"~/Applications/Dionysos Glass.app/Contents/MacOS/dionysos-glass" --wallpaper <image>`.
  Transparence : variables `--dg-shade` (voile du centre) et `--dg-frost-tint` (verre des colonnes) en
  tête de `themes/dionysos-glass.css`.
- **Ajouter un plugin Vencord** (clone, git, Node et pnpm) : créer `vencord/userplugins/<nom>/index.ts`,
  puis `vencord/build.sh --install` et relancer l'appli. Ton build passe devant celui de l'appli. Le
  plugin témoin `dionysosGlass` montre la forme.
- **Thème** : écrit au premier lancement dans le dossier de thèmes de l'appli
  (`~/.config/dionysos-glass/themes` sous Linux), jamais écrasé ensuite ; désactivable dans les réglages Dorion.
- **Dépannage** (Linux) :
  - `DIONYSOS_NO_SANDBOX=1 dionysos-glass` : coupe le bac à sable de Chromium ;
  - `DORION_DEBUG_PORT=9334 dionysos-glass` : outils de dev Chromium (CDP) ;
  - `DORION_EXTRA_CEF_ARGS="nom=valeur;…"` : options Chromium en plus.

## Mettre à jour

- **Versions** : pousser un tag `glass-<version>` ; [le workflow](.github/workflows/glass-release.yml)
  compile Linux, Windows et macOS et publie la release avec ses `SHA256SUMS`.
- **Vencord / Shelter** : changer le commit (et le sha256 pour Shelter) dans [`pins.env`](pins.env),
  relire le diff de l'amont, puis compiler (`DIONYSOS_REBUILD_VENCORD=1 bash install.sh --from-source` en local).
- **Plugins Shelter de Dorion** : `scripts/vendor-shelter-plugins.sh`, relire `git diff vendor/`,
  committer.
- **Dorion** : `git fetch upstream --tags`, puis `git rebase <nouveau tag>` de la branche `glass`
  (toujours le **tag**, pas le commit « Release »).

## Architecture

```
src-tauri/                      Rust (Tauri 2 + tauri-runtime-cef), code de Dorion
  src/injection/client_mod.rs   Shelter, plugins et Vencord embarqués ; reprise réglages [modifié]
  src/glass.rs                  thème glass : défaut au 1er lancement, --wallpaper       [nouveau]
  src/main.rs                   options CEF : bac à sable, politique WebRTC              [modifié]
  src/release.rs                mise à jour auto désactivée                              [modifié]
  src/util/paths.rs             APP_DIR = dionysos-glass                                 [modifié]
  src/config.rs                 Vencord + thème glass par défaut                         [modifié]
pins.env                        versions figées de Shelter et Vencord
vendor/shelter-plugins/         les 13 plugins Shelter de Dorion + SHA256SUMS
scripts/vendor-shelter-plugins.sh   recopie ces plugins (mise à jour)
scripts/gen-vendored-shelter.py     vérifie les sha256, génère l'intercepteur fetch embarqué
scripts/fetch-shelter.py        Shelter épinglé, sha256 vérifié (Python, tout système)
scripts/dionysos-build.sh       Shelter → plugins → Vencord → binaire → CEF (compilation)
vencord/build.sh                Vencord épinglé + userplugins → embarqué (--install : ton build)
vencord/userplugins/            tes plugins Vencord
themes/dionysos-glass.css       thème glass (source)
assets/logo/dionysos.svg        logo ; scripts/gen-icons.sh régénère src-tauri/icons
install.sh / install.ps1        installation en une commande (Linux, macOS / Windows)
.github/workflows/glass-release.yml   compile les trois systèmes, release sur tag glass-*
```

Au lancement, le binaire Rust ouvre `https://discord.com/app` (CEF sous Linux, moteur du système ailleurs) et injecte,
avant le code de Discord : l'intercepteur qui sert les plugins Shelter embarqués, Shelter, tes
réglages Vencord s'il n'y en a pas encore, puis ton `browser.js`. Les CSS de Vencord et du thème
sont ajoutées ensuite. Vérifié sous Linux : sur 1 059 requêtes au chargement, aucune vers les hôtes des mods.

## Limites connues

- **Pas plus léger que Vesktop** : le moteur reste Chromium (≈ 450 Mo sur disque, ≈ 0,9 Go de mémoire
  à la page de connexion). Le gain est le contrôle du code, pas le poids.
- **Bac à sable partiel** : les pages web sont isolées, mais le processus GPU et les processus
  utilitaires tournent sans seccomp (avertissement Chromium au démarrage). Dorion n'isolait rien.
- La page de réglages de Dorion contient des liens GitHub (versions, dépôt) : ce sont les seuls
  appels sortants des plugins Dorion, et seulement si tu ouvres ces pages.
- Plugin Vencord absent de la version web : **ShikiCodeblocks**. Translate passe par Google
  (DeepL demanderait du code natif).
- **Vidéo sous Linux** : le CEF de Linux n'encode pas H264 alors que le client web de Discord le propose en
  premier : caméra et partage d'écran n'arrivaient chez personne. Dionysos Glass retire H264 des codecs
  annoncés au serveur vocal quand le moteur ne l'encode pas : le serveur prend VP8. Corrigé en 7.1.0-r3 ;
  pas encore confirmé sur un vrai appel.
- Fenêtre en XWayland. Bug Dorion ouvert sous Wayland natif sur les touches mortes (#542).
- **Non encore vérifié** : un vrai appel vocal, le partage d'écran avec le bac à sable actif, et les
  versions Windows et macOS sur de vraies machines.
  Les captures du dépôt sont floutées (noms, avatars, icônes de serveurs).

## Pourquoi pas webapps-rs (WebKitGTK)

Testé le 2026-12-17, en boucle locale (deux connexions WebRTC dans la même page, pas un vrai appel) :

1. **WebKitGTK 2.54.3** (installé) : pas de WebRTC du tout (`RTCPeerConnection` absent). Arch l'a
   activé dans la **2.54.5** (14/12/2026, avec librice) ; le miroir Omarchy ne l'a pas encore.
2. **WebKitGTK 2.54.5** : la liaison audio s'établit (≈ 48 Ko reçus), mais les **transformations de
   trames** (`RTCRtpScriptTransform`, par où passe le chiffrement DAVE obligatoire chez Discord depuis
   mars 2026) ne voient **aucune trame**. Témoin : le même script dans Chromium/CEF fait passer les
   trames des deux côtés. Le vocal Discord ne peut donc pas marcher.

Le manque est dans le moteur, pas dans webshell : la 2.54 utilise encore le backend WebRTC
**GStreamer** (`webrtcbin`), qui n'a pas de transformations de trames. Bonne nouvelle : WebKit a
**supprimé ce backend** le 2026-07-24 (« [GStreamer] Remove the GstWebRTC backend ») et active
désormais **libwebrtc** (celui de Safari/Chrome, qui a `LibWebRTCRtpSender/ReceiverTransformBackend`)
dès que `ENABLE_WEB_RTC` est allumé. La prochaine version majeure de WebKitGTK devrait donc lever le
blocage ; il restera à vérifier le vocal Discord pour de vrai.

Côté webapps-rs, il faudra alors (dans `webshell`) : activer `enable-webrtc` et `enable-media-stream`,
répondre aux demandes de micro/caméra/partage d'écran (`permission-request`), injecter Vencord au
démarrage de la page (`UserScript`, `injected-time: start`) et gérer un push-to-talk global (portail
GlobalShortcuts sous Wayland).

## Avertissement

Client non officiel, sans lien avec Discord Inc. Discord est une marque de son propriétaire. Modifier le client (Vencord, Shelter) enfreint les conditions d'utilisation de Discord : à utiliser à tes risques.

## Licence

GPL-3.0, comme Dorion (© SpikeHD et contributeurs). Modifications © PIWI10.
