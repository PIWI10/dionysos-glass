<!-- vitrine:debut -->
<p align="center">
  <img src="docs/vitrine/logo.png" width="200" alt="Logo de Dionysos Glass">
</p>

<h1 align="center">Dionysos Glass : Discord en Rust, avec ton Vencord, en verre</h1>

<p align="center"><b>Un client Discord dans une fenêtre Rust, avec le vocal, le partage d'écran et ton propre Vencord compilé en local.</b></p>

<p align="center">
  Fork de <a href="https://github.com/SpikeHD/Dorion">Dorion</a> 7.1 : Chromium 146 via CEF, aucun code téléchargé au lancement, bac à sable réactivé.<br>
  Thème en verre dépoli sur l'image de ton choix, sans flou calculé en continu. Installation en une commande.
</p>

<p align="center">
  <img src="docs/vitrine/badge-1.png" height="24" alt="Rust : Tauri + CEF 146">
  <img src="docs/vitrine/badge-2.png" height="24" alt="fork de : SpikeHD/Dorion">
  <img src="docs/vitrine/badge-3.png" height="24" alt="Vencord : compilé en local">
  <img src="docs/vitrine/badge-4.png" height="24" alt="licence : GPL-3.0">
</p>

<p align="center">
  <a href="#pourquoi-ce-fork">Pourquoi ce fork</a> ·
  <a href="#fonctionnalités">Fonctionnalités</a> ·
  <a href="#installation">Installation</a> ·
  <a href="#utilisation">Utilisation</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#limites-connues">Limites connues</a>
</p>

<p align="center">
  <a href="#installation"><img src="docs/vitrine/bouton-1.png" height="36" alt="Installation"></a>
  <a href="#pourquoi-ce-fork"><img src="docs/vitrine/bouton-2.png" height="36" alt="Pourquoi ce fork"></a>
</p>

<p align="center">
  <img src="docs/vitrine/hero.png" width="100%" alt="Le thème Dionysos Glass sur l'image « sapphire » : colonnes en verre dépoli, image nette au centre (noms et avatars floutés).">
</p>
<p align="center"><sub>Le thème Dionysos Glass sur l'image « sapphire » : colonnes en verre dépoli, image nette au centre (noms et avatars floutés).</sub></p>
<!-- vitrine:fin -->

Client Discord **en Rust** pour Linux, avec **ton propre Vencord** compilé en local et un thème glass.
C'est un fork de [Dorion](https://github.com/SpikeHD/Dorion) 7.1.0 (Tauri + CEF/Chromium 146),
sous la même licence GPL-3.0.

> Dépôt privé. Le README d'origine de Dorion est dans [`README.dorion.md`](README.dorion.md).

<p align="center">
  <img src="docs/demo.gif" width="760" alt="Dionysos Glass avec trois images de fond : les colonnes en verre dépoli prennent la couleur de l'image">
</p>

<sub>Vraies captures de l'appli, une par image de fond (`scripts/glass-wallpaper.sh`). Noms, avatars et icônes de serveurs sont floutés.</sub>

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
| Politique WebRTC | par défaut | interfaces publiques **et** privées (pour Tailscale ; effet pas encore vérifié en appel) |
| Mises à jour | signale les nouvelles versions de Dorion (installation auto en option) | désactivées (rebase manuel) |
| Thème | aucun | `dionysos-glass.css` actif par défaut |
| Dossiers | `~/.config/dorion`… | `~/.config/dionysos-glass`… (cohabite avec Dorion/Vesktop) |

## Fonctionnalités

- Discord complet dans une fenêtre native : vocal, vidéo, partage d'écran, chiffrement DAVE
  (vérifié : `RTCPeerConnection`, `RTCRtpScriptTransform`, `getDisplayMedia` présents).
- **Vencord maison** : 181 plugins + les tiens (`vencord/userplugins/`), réglages des plugins repris
  de Vesktop. Tes thèmes Vesktop (ClearVision…) et ton quickCss sont copiés dans le dossier de thèmes,
  activables dans les réglages Dorion (Vencord web ne lit pas de fichiers de thème).
- Fonctions de Dorion conservées : réglages, barre de titre, push-to-talk global, icône de tâches,
  notifications, Rich Presence (rsRPC), profils multiples, thèmes et plugins Dorion.
- Thème **Dionysos Glass** : ton image de fond nette au centre, colonnes en **verre dépoli** (copie
  floutée de la même image, alignée dessous), menus en verre, accent violet, catégories PinDMs soulignées.
  Aucun flou calculé en continu : les deux images sont préparées une fois et intégrées au CSS.
- Logo maison (`assets/logo/dionysos.svg`) : grappe de raisin en verre ; icônes générées par
  `scripts/gen-icons.sh` (appli, fenêtre, barre système, pastille « non lu »).

## Installation

Prérequis : Rust (≥ 1.96), Node + pnpm, `curl`, `git`.

```bash
./install.sh               # compile, installe dans ~/.local/opt, compile ton Vencord, importe Vesktop
./install.sh --no-build    # réinstalle le dernier binaire compilé
./install.sh --uninstall   # retire l'appli (garde ~/.config/dionysos-glass)
```

Résultat : commande `dionysos-glass`, lanceur « Dionysos Glass » (gère les liens `discord://`).
Vesktop n'est pas touché.

## Utilisation

- **Ajouter un plugin Vencord** : créer `vencord/userplugins/<nom>/index.ts`, puis
  `vencord/build.sh` et relancer l'appli. Le plugin témoin `dionysosGlass` montre la forme.
- **Réimporter les réglages Vesktop** : supprimer `~/.config/dionysos-glass/vencord/settings.json`,
  puis `vencord/build.sh --import-vesktop` (appliqués au lancement suivant si Vencord n'a encore rien
  enregistré dans l'appli). Thèmes et quickCss de Vesktop vont dans `~/.config/dionysos-glass/themes/`.
- **Image de fond** : `scripts/glass-wallpaper.sh <image ou https://…>` (ou `omarchy` pour ton fond
  d'écran actuel), puis Ctrl+R dans l'appli. Par défaut : l'image « sapphire » de ClearVision.
  Transparence : variables `--dg-shade` (voile du centre) et `--dg-frost-tint` (verre des colonnes)
  en tête de `themes/dionysos-glass.css`, puis relancer le script.
- **Thème** : généré dans `~/.config/dionysos-glass/themes/dionysos-glass.css` à partir de
  `themes/dionysos-glass.css` ; activable dans les réglages Dorion.
- **Dépannage** :
  - `DIONYSOS_NO_SANDBOX=1 dionysos-glass` : coupe le bac à sable de Chromium ;
  - `DORION_DEBUG_PORT=9334 dionysos-glass` : outils de dev Chromium (CDP) ;
  - `DORION_EXTRA_CEF_ARGS="nom=valeur;…"` : options Chromium en plus.

## Mettre à jour

- **Vencord / Shelter** : changer le commit (et le sha256 pour Shelter) dans [`pins.env`](pins.env),
  relire le diff de l'amont, puis `DIONYSOS_REBUILD_VENCORD=1 ./install.sh`.
- **Plugins Shelter de Dorion** : `scripts/vendor-shelter-plugins.sh`, relire `git diff vendor/`,
  committer, puis `./install.sh`.
- **Dorion** : `git fetch upstream --tags`, puis `git rebase <nouveau tag>` de la branche `glass`
  (toujours le **tag**, pas le commit « Release »), puis `./install.sh`.

## Architecture

```
src-tauri/                      Rust (Tauri 2 + tauri-runtime-cef), code de Dorion
  src/injection/client_mod.rs   Shelter + plugins embarqués, Vencord local, réglages     [modifié]
  src/main.rs                   options CEF : bac à sable, politique WebRTC              [modifié]
  src/release.rs                mise à jour auto désactivée                              [modifié]
  src/util/paths.rs             APP_DIR = dionysos-glass                                 [modifié]
  src/config.rs                 Vencord + thème glass par défaut                         [modifié]
pins.env                        versions figées de Shelter et Vencord
vendor/shelter-plugins/         les 13 plugins Shelter de Dorion + SHA256SUMS
scripts/vendor-shelter-plugins.sh   recopie ces plugins (mise à jour)
scripts/gen-vendored-shelter.py     vérifie les sha256, génère l'intercepteur fetch embarqué
scripts/dionysos-build.sh       Shelter vérifié (sha256) → plugins → binaire → CEF
vencord/build.sh                Vencord épinglé + userplugins → ~/.config/dionysos-glass/vencord
vencord/userplugins/            tes plugins Vencord
themes/dionysos-glass.css       thème glass (source)
scripts/glass-wallpaper.sh      image nette + dépolie → thème final dans ~/.config
assets/logo/dionysos.svg        logo ; scripts/gen-icons.sh régénère src-tauri/icons
install.sh                      installation utilisateur
```

Au lancement, le binaire Rust démarre CEF (Chromium 146) sur `https://discord.com/app` et injecte,
avant le code de Discord : l'intercepteur qui sert les plugins Shelter embarqués, Shelter, tes
réglages Vencord s'il n'y en a pas encore, puis ton `browser.js`. Les CSS de Vencord et du thème
sont ajoutées ensuite. Vérifié : sur 1 059 requêtes au chargement, aucune vers les hôtes des mods.

## Limites connues

- **Pas plus léger que Vesktop** : le moteur reste Chromium (≈ 450 Mo sur disque, ≈ 0,9 Go de mémoire
  à la page de connexion). Le gain est le contrôle du code, pas le poids.
- **Bac à sable partiel** : les pages web sont isolées, mais le processus GPU et les processus
  utilitaires tournent sans seccomp (avertissement Chromium au démarrage). Dorion n'isolait rien.
- La page de réglages de Dorion contient des liens GitHub (versions, dépôt) : ce sont les seuls
  appels sortants des plugins Dorion, et seulement si tu ouvres ces pages.
- Plugin Vencord absent de la version web : **ShikiCodeblocks**. Translate passe par Google
  (DeepL demanderait du code natif).
- Fenêtre en XWayland. Bug Dorion ouvert sous Wayland natif sur les touches mortes (#542).
- **Non encore vérifié** : un vrai appel vocal, le partage d'écran avec le bac à sable actif,
  pas de captures dans le dépôt (elles montreraient des comptes de tiers).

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

<!-- vitrine:avis:debut -->
## Avertissement

Client non officiel, sans lien avec Discord Inc. Discord est une marque de son propriétaire. Modifier le client (Vencord, Shelter) enfreint les conditions d'utilisation de Discord : à utiliser à tes risques.
<!-- vitrine:avis:fin -->

## Licence

GPL-3.0, comme Dorion (© SpikeHD et contributeurs). Modifications © PIWI10.

<!-- vitrine:famille:debut -->
---

<p align="center"><sub>
  <b>Applis Rust</b>, dans la même famille :<br>
  <a href="https://github.com/PIWI10/cerveau-rs">cerveau</a> ·
  <a href="https://github.com/PIWI10/deezer-rs">deezer-rs</a> ·
  <a href="https://github.com/PIWI10/nordvpn-rs">nordvpn-rs</a> ·
  <a href="https://github.com/PIWI10/othelys-portail">Portail Othelys</a>
</sub></p>
<!-- vitrine:famille:fin -->
