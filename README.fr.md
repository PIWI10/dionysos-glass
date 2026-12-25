<p align="center">
  <img src="docs/vitrine/logo.png" width="200" alt="Logo de Dionysos Glass">
</p>

<h1 align="center">Dionysos Glass : Discord en Rust, avec ton Vencord</h1>

<p align="center">🇬🇧 <a href="README.md">English version</a></p>

Client Discord **en Rust** pour Linux, Windows et macOS, avec **ton propre Vencord** et un thème glass.
C'est un fork de [Dorion](https://github.com/SpikeHD/Dorion) 7.1.0 (Tauri + CEF/Chromium),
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
| Moteur Chromium (Linux) | 146 (avril 2026) | **158**, épinglé par sha256, nouvelles versions cherchées chaque semaine |
| Réseau local | un script de la page peut lire ta box, ton NAS ou les services de ce PC à travers l'appli | **refusé** (adresses privées, DNS et redirections compris ; seuls les services HTTPS au certificat valide restent joignables) |
| Bac à sable Chromium | coupé (`--no-sandbox`) | **actif pour les pages** (espaces de noms + seccomp, `chrome://sandbox` : « adequately sandboxed ») |
| Réseau WebRTC (Linux) | toutes les interfaces : avec Tailscale, l'appel reste sur « Connexion du protocole DTLS » | **route par défaut seulement**, posée en préférence du profil CEF (CEF ignore l'option de ligne de commande) |
| Mises à jour | signale les nouvelles versions de Dorion (installation auto en option) | signalées dans l'appli, **installées en un clic** après contrôle SHA-256 ; rien ne s'installe tout seul |
| Son du PC dans un partage d'écran (Linux) | toute la sortie, appel compris : ceux qui regardent s'entendent | **toutes les applis sauf Discord** |
| Thème | aucun | thème glass actif par défaut, **page de réglages** (image, transparence, flou, couleur d'accent) |
| Dossiers | `~/.config/dorion`… | dossiers `dionysos-glass` (cohabite avec Dorion/Vesktop) |
| Installation | paquets, ou compilation | **une commande** (précompilé), ou compilation |

Les lignes bac à sable et WebRTC concernent Linux, où Dorion (donc Dionysos Glass) embarque CEF.
Sous Windows et macOS, l'appli utilise le moteur web du système (WebView2, WebKit), comme Dorion.

## Plateformes

| Système | Moteur | Paquet | État |
|---|---|---|---|
| Linux x86_64 | CEF (Chromium 158), embarqué | `install.sh`, `.deb`, AUR | utilisé par l'auteur (Arch) ; **testé** sur Ubuntu 22.04 et 24.04 neufs |
| Windows 10/11 x64 | WebView2 (Edge) | installeur NSIS, `install.ps1` | **testé** sur un Windows neuf (Server 2025), vrai appel sous Windows 11 |
| macOS (Apple Silicon) | WebKit du système | `.dmg`, installé par `install.sh` | **testé** sur un vrai Mac (M6, macOS 27.3) , mise à jour en un clic comprise |

Tests : [le smoke test](.github/workflows/smoke-test.yml) installe la dernière version avec les commandes
ci-dessous sur des machines GitHub neuves, la lance et la vérifie : page Discord, Shelter, Vencord, thème, réseau
utilisé par les appels à côté d'une fausse interface Tailscale, codecs vidéo annoncés, accents tapés au clavier
français (Ubuntu) ; page et plugins Shelter (Windows). Avant chaque publication, les paquets passent les mêmes
contrôles et une vraie mise à jour automatique, sous Linux et Windows. Sous **Ubuntu 23.10 et plus**, `install.sh`
demande `sudo` une fois pour poser un profil AppArmor qui laisse tourner le bac à sable de Chromium (comme
Chrome ou VS Code) ; sans lui, l'appli démarre quand même, sans bac à sable. Un Ubuntu minimal (sans bureau)
demande aussi `libgtk-3-0 libnss3 libgbm1 libayatana-appindicator3-1 libxkbcommon-x11-0` (le `.deb` les installe). Sous **Linux Mint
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
- **Partage d'écran avec le son du PC** (Linux) : jeux, musique et vidéos s'entendent, pas les voix de l'appel, donc
  personne ne s'entend en écho. Il faut PipeWire et ses outils (`pw-loopback`, `pw-dump`, `pw-link`), présents sur les
  bureaux actuels ; sans eux, le partage marche, muet. Qualité par défaut : 1080p à 60 images/s si la tienne était
  « Source » ou 120.
- **Raccourcis qui marchent en jeu** : `dionysos-glass --call toggle-mute` (et `mute`, `unmute`, `toggle-deafen`,
  `toggle-camera`, `leave`) agit aussitôt sur l'appli ouverte. À lier dans ton bureau, voir [Utilisation](#utilisation).
- **Widget de barre [Omarchy](https://omarchy.org)** : le salon vocal en cours, ton micro et ton casque, à un clic.
- **Fenêtres détachées** (appel, stream) sous Linux aussi, aux couleurs du thème.
- Fonctions de Dorion conservées : réglages, barre de titre, push-to-talk global, icône de tâches,
  notifications, Rich Presence (rsRPC), profils multiples, thèmes et plugins Dorion.
- Thème **Dionysos Glass** : ton image de fond nette au centre, colonnes en **verre dépoli** (copie
  floutée de la même image, alignée dessous), menus en verre, catégories PinDMs soulignées. Aucun flou calculé
  en continu : les deux images sont préparées une fois, en Rust, et intégrées au CSS. Sans image : un dégradé
  violet nuit.
- **Page de réglages** (réglages Discord → Dionysos Glass, en français ou en anglais) : image, voile, teinte des
  colonnes, flou et couleur d'accent, appliqués aussitôt. L'accent vient de l'image, du thème
  Omarchy en cours, ou de toi ; le texte des boutons reste lisible (contraste d'au moins 4,5).
- **Thèmes enregistrés** : garde plusieurs ambiances et passe de l'une à l'autre en un clic. Sous Omarchy, l'appli peut
  suivre en direct le fond d'écran et la couleur du bureau.
- **Mises à jour en un clic** : l'appli signale une nouvelle version, la télécharge, contrôle son SHA-256, l'installe
  et se relance. **Et retour** : la même page remet la version précédente (Linux hors AUR et `.deb`, macOS). Avec le `.deb`, elle ouvre la page de la
  version ; le paquet AUR se met à jour avec ton assistant AUR.
- Logo maison (`assets/logo/dionysos.svg`) : grappe de raisin en verre ; icônes générées par
  `scripts/gen-icons.sh` (appli, fenêtre, barre système, pastille « non lu »).

## Installation

**Linux et macOS** : rien à compiler, ni Rust, ni Node, ni ImageMagick :

```bash
curl -fsSL https://raw.githubusercontent.com/PIWI10/dionysos-glass/glass/install.sh | bash
```

**Windows**, dans une fenêtre PowerShell (menu Démarrer → PowerShell ; pas Win+R, que l'antivirus juge suspect) :

```powershell
irm https://raw.githubusercontent.com/PIWI10/dionysos-glass/glass/install.ps1 | iex
```

Les deux téléchargent la dernière [version](https://github.com/PIWI10/dionysos-glass/releases/latest),
la vérifient avec `SHA256SUMS` et l'installent pour ton utilisateur seulement. Sous Linux : commande
`dionysos-glass` et lanceur « Dionysos Glass » (liens `discord://`) ; sous macOS :
`~/Applications/Dionysos Glass.app` ; sous Windows : une entrée du menu Démarrer. Vesktop n'est pas touché.

**Debian, Ubuntu, Mint**, en paquet système. À préférer sous Ubuntu 23.10 et plus : son profil AppArmor vise un
fichier que seul root peut changer, celui d'`install.sh` un fichier de ton dossier personnel :

```bash
curl -fLO https://github.com/PIWI10/dionysos-glass/releases/latest/download/dionysos-glass-amd64.deb
sudo apt install ./dionysos-glass-amd64.deb
```

**Arch** : `yay -S dionysos-glass-bin` ([AUR](https://aur.archlinux.org/packages/dionysos-glass-bin)).

```bash
bash install.sh --uninstall     # Linux / macOS : retire l'appli, garde tes réglages
bash install.sh --from-source   # Linux : compile depuis un clone (Rust 1.96+, Node + pnpm, git)
```

## Utilisation

- **Apparence** : réglages Discord → **Dionysos Glass**. Tout est gardé dans `glass.json`, dans le dossier de l'appli
  (`~/.config/dionysos-glass` sous Linux), à côté de ton image.
- **Raccourcis d'appel** : lie `dionysos-glass --call <action>` dans ton bureau (sous macOS, la commande est
  `~/Applications/Dionysos\ Glass.app/Contents/MacOS/dionysos-glass`). Avec Hyprland :

  ```
  bind = SUPER, F9, exec, dionysos-glass --call toggle-mute
  # maintenir pour parler : le micro n'est ouvert que touche enfoncée
  bind = , mouse:276, exec, dionysos-glass --call unmute
  bindr = , mouse:276, exec, dionysos-glass --call mute
  ```

  Pour ta barre ou un script : `--call status` affiche l'appel en une ligne de JSON, `--call follow` une ligne à chaque changement.
- **Widget Omarchy** (clic : la carte de l'appel ; clic droit : couper le micro ; clic du milieu : couper le son) :

  ```bash
  git clone --depth 1 https://github.com/PIWI10/dionysos-glass /tmp/dionysos-glass
  cp -r /tmp/dionysos-glass/packaging/omarchy-widget ~/.config/omarchy/plugins/piwi.dionysos-glass
  omarchy-shell shell rescanPlugins; omarchy bar put piwi.dionysos-glass --section right
  ```
- **En ligne de commande** (scripts, changement de thème) : `dionysos-glass --wallpaper <image>`, puis Ctrl+R dans
  l'appli ; `--wallpaper none` revient au dégradé.
- **Ajouter un plugin Vencord** (clone, git, Node et pnpm) : créer `vencord/userplugins/<nom>/index.ts`,
  puis `vencord/build.sh --install` et relancer l'appli. Ton build passe devant celui de l'appli. Le
  plugin témoin `dionysosGlass` montre la forme.
- **Thème** : l'appli écrit `dionysos-glass.css` dans son dossier de thèmes et le refait quand tes réglages ou l'appli
  changent. Pour modifier le CSS à la main, copie-le sous un autre nom et choisis-le dans les réglages de Dorion.
- **Mises à jour** : réglages Discord → Dionysos Glass → Rechercher une mise à jour. L'avis au lancement se coupe
  dans les réglages de Dorion.
- **Dépannage** (Linux) :
  - `dionysos-glass --safemode` : démarre sans mods, ni thème, ni plugins ;
  - `DIONYSOS_NO_SANDBOX=1 dionysos-glass` : coupe le bac à sable de Chromium ;
  - `DORION_DEBUG_PORT=9334 dionysos-glass` : outils de dev Chromium (CDP) : tout programme du PC peut alors piloter ta session, ferme l'appli ensuite ;
  - `DORION_EXTRA_CEF_ARGS="nom=valeur;…"` : options Chromium en plus.

## Mettre à jour

- **Versions** : augmenter [`VERSION`](VERSION), puis pousser le tag `glass-<VERSION>`. [Le workflow](.github/workflows/glass-release.yml)
  compile Linux, Windows et macOS, installe, contrôle et met à jour les paquets sur des Ubuntu et Windows neufs, et seulement ensuite
  publie la version avec ses `SHA256SUMS`. Sans tag (lancé à la main), il compile et contrôle sans publier.
- **Vencord / Shelter / Chromium** : chaque lundi, [la veille](.github/workflows/upstream-watch.yml) compile les dernières
  versions dans l'appli, la contrôle sur un Ubuntu neuf et ouvre une pull request (une issue si le contrôle échoue).
  Rien n'est intégré tout seul : relire d'abord le diff de l'amont. À la main : `python scripts/bump-pins.py`, qui
  réécrit [`pins.env`](pins.env).
- **AUR** : `packaging/aur/PKGBUILD` (version et sha256), une fois la version publiée.
- **Plugins Shelter de Dorion** : `scripts/vendor-shelter-plugins.sh`, relire `git diff vendor/`,
  committer.
- **Dorion** : la veille ouvre une issue à chaque nouvelle version ; `git fetch upstream --tags`, puis `git rebase <nouveau tag>` de la branche `glass`
  (toujours le **tag**, pas le commit « Release »).

## Architecture

```
src-tauri/                      Rust (Tauri 2 + tauri-runtime-cef), code de Dorion
  src/injection/client_mod.rs   Shelter, plugins et Vencord embarqués ; reprise réglages [modifié]
  src/glass.rs                  thème glass : réglages, image, couleur d'accent          [nouveau]
  src/main.rs                   options CEF : bac à sable                                [modifié]
  src/share_audio.rs            son du PC dans le partage d'écran, sans l'appel (PipeWire) [nouveau]
  src/remote.rs                 `--call` : raccourcis et widget, par une prise locale    [nouveau]
  src/webrtc_policy.rs          WebRTC limité à la route par défaut (profil CEF)         [nouveau]
  src/release.rs                mises à jour et retour en arrière, SHA-256, relance      [modifié]
  src/util/paths.rs             APP_DIR = dionysos-glass                                 [modifié]
  src/config.rs                 Vencord + thème glass par défaut                         [modifié]
pins.env                        versions figées de Shelter, Vencord et Chromium
scripts/fetch-cef-runtime.py    Chromium (CEF) épinglé, sha256 vérifié
vendor/shelter-plugins/         les 13 plugins Shelter de Dorion + SHA256SUMS
scripts/vendor-shelter-plugins.sh   recopie ces plugins (mise à jour)
scripts/gen-vendored-shelter.py     vérifie les sha256, génère l'intercepteur fetch embarqué
scripts/fetch-shelter.py        Shelter épinglé, sha256 vérifié (Python, tout système)
scripts/dionysos-build.sh       Shelter → plugins → Vencord → binaire → CEF (compilation)
vencord/build.sh                Vencord épinglé + userplugins → embarqué (--install : ton build)
vencord/userplugins/            tes plugins Vencord ; dionysosGlass : page de réglages, appels, fenêtres détachées
packaging/                      .deb (make-deb.sh, AppArmor), AUR (PKGBUILD) et widget Omarchy
docs/, scripts/gen-site.py      page de présentation (textes et modèle dans scripts/site/)
VERSION                         version comparée à la dernière publiée
scripts/bump-pins.py            derniers Vencord, Shelter et Chromium dans pins.env
themes/dionysos-glass.css       thème glass (source)
assets/logo/dionysos.svg        logo ; scripts/gen-icons.sh régénère src-tauri/icons (icône Mac : gen-macos-icon.sh)
install.sh / install.ps1        installation en une commande (Linux, macOS / Windows)
.github/workflows/glass-release.yml   compile et contrôle, publie sur tag glass-*
.github/workflows/upstream-watch.yml  veille hebdomadaire : Vencord, Shelter, Chromium, Dorion
.github/smoke/                  contrôles dans l'appli installée, mise à jour comprise
```

Au lancement, le binaire Rust ouvre `https://discord.com/app` (CEF sous Linux, moteur du système ailleurs) et injecte,
avant le code de Discord : l'intercepteur qui sert les plugins Shelter embarqués, Shelter, tes
réglages Vencord s'il n'y en a pas encore, puis ton `browser.js`. Les CSS de Vencord et du thème
sont ajoutées ensuite. Vérifié sous Linux : sur 1 059 requêtes au chargement, aucune vers les hôtes des mods.
L'appli demande elle-même à GitHub le numéro de la dernière version, et ne télécharge rien sans ton clic.

## Limites connues

- **Sécurité, ce qui reste** : la politique de sécurité (CSP) de Discord est coupée dans la fenêtre principale, comme
  chez Dorion (mods et thèmes en ont besoin). N'installe que des plugins de confiance : ils peuvent tout faire avec ton
  compte Discord. Les versions sont contrôlées avec le `SHA256SUMS` publié à côté, pas signées : elles valent la
  sécurité de ce compte GitHub.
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
  confirmé en vrai appel (caméra et partage d'écran, Tailscale allumé). Deux applis ne peuvent pas utiliser la même
  webcam en même temps : l'appli le dit quand la tienne est prise. VP8 est encodé par le processeur : le 1080p à
  60 images/s prend environ deux cœurs. La carte graphique ne sert pas : ce moteur ne la propose que pour l'AV1, sur
  certaines cartes.
- **Son du PC** : toutes les applis à la fois, on ne peut pas encore en choisir une seule ; un autre Discord ouvert à
  côté s'entend aussi.
- Fenêtre en XWayland, où les touches mortes marchent (`ê ô ë`, vérifié sous X11). Bug Dorion ouvert à leur sujet
  sous Wayland natif (#542).
- **Non encore vérifié** : le micro, la caméra et le partage d'écran depuis un Mac (un vrai appel y a été reçu, son et
  image). Les appels marchent dans les deux sens sous Linux et Windows 11, caméra et partage d'écran compris.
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
