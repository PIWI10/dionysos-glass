# Dionysos Glass

Client Discord **en Rust** pour Linux, avec **ton propre Vencord** compilé en local et un thème glass.
C'est un fork de [Dorion](https://github.com/SpikeHD/Dorion) 7.1.0 (Tauri + CEF/Chromium 146),
sous la même licence GPL-3.0.

> Dépôt privé. Le README d'origine de Dorion est dans [`README.dorion.md`](README.dorion.md).

## Pourquoi ce fork

Dorion fait déjà tourner Discord dans une fenêtre Rust, **avec le vocal et le partage d'écran**
sous Linux (il embarque CEF depuis la 7.0). Mais au lancement, il télécharge du code distant
(Vencord « devbuild », Shelter) sans version figée, impose Shelter, coupe le bac à sable de Chromium
et se met à jour tout seul depuis l'amont. Dionysos Glass corrige ça :

| | Dorion 7.1.0 | Dionysos Glass |
|---|---|---|
| Vencord | téléchargé à chaque lancement (devbuild) | **ton build local**, Vencord épinglé + tes plugins |
| Shelter | téléchargé à chaque lancement | embarqué au build, **commit + sha256 épinglés** |
| Bac à sable Chromium | coupé (`--no-sandbox`) | **actif** (espaces de noms + seccomp) |
| Politique WebRTC | par défaut | interfaces publiques **et** privées (Tailscale) |
| Mise à jour auto | remplace par le Dorion officiel | désactivée (rebase manuel) |
| Thème | aucun | `dionysos-glass.css` actif par défaut |
| Dossiers | `~/.config/dorion`… | `~/.config/dionysos-glass`… (cohabite avec Dorion/Vesktop) |

## Fonctionnalités

- Discord complet dans une fenêtre native : vocal, vidéo, partage d'écran, chiffrement DAVE
  (vérifié : `RTCPeerConnection`, `RTCRtpScriptTransform`, `getDisplayMedia` présents).
- **Vencord maison** : 181 plugins + les tiens (`vencord/userplugins/`), réglages repris de Vesktop.
- Fonctions de Dorion conservées : réglages, barre de titre, push-to-talk global, icône de tâches,
  notifications, Rich Presence (rsRPC), profils multiples, thèmes et plugins Dorion.
- Thème **Dionysos Glass** : verre graphite neutre, fond `#121113` à halos fixes, sans flou plein écran.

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
  enregistré dans l'appli). Le quickCss de Vesktop est copié à côté (`quickCss.vesktop.css`).
- **Thème** : `~/.config/dionysos-glass/themes/dionysos-glass.css`, activable dans les réglages Dorion.
- **Dépannage** :
  - `DIONYSOS_NO_SANDBOX=1 dionysos-glass` : coupe le bac à sable de Chromium ;
  - `DORION_DEBUG_PORT=9334 dionysos-glass` : outils de dev Chromium (CDP) ;
  - `DORION_EXTRA_CEF_ARGS="nom=valeur;…"` : options Chromium en plus.

## Mettre à jour

- **Vencord / Shelter** : changer le commit (et le sha256 pour Shelter) dans [`pins.env`](pins.env),
  relire le diff de l'amont, puis `DIONYSOS_REBUILD_VENCORD=1 ./install.sh`.
- **Dorion** : `git fetch upstream --tags`, puis `git rebase <nouveau tag>` de la branche `glass`
  (toujours le **tag**, pas le commit « Release »), puis `./install.sh`.

## Architecture

```
src-tauri/                      Rust (Tauri 2 + tauri-runtime-cef), code de Dorion
  src/injection/client_mod.rs   Shelter embarqué + Vencord local + import des réglages   [modifié]
  src/main.rs                   options CEF : bac à sable, politique WebRTC              [modifié]
  src/release.rs                mise à jour auto désactivée                              [modifié]
  src/util/paths.rs             APP_DIR = dionysos-glass                                 [modifié]
  src/config.rs                 Vencord + thème glass par défaut                         [modifié]
pins.env                        versions figées de Shelter et Vencord
scripts/dionysos-build.sh       Shelter vérifié (sha256) → binaire → CEF
vencord/build.sh                Vencord épinglé + userplugins → ~/.config/dionysos-glass/vencord
vencord/userplugins/            tes plugins Vencord
themes/dionysos-glass.css       thème glass
install.sh                      installation utilisateur
```

Au lancement, le binaire Rust démarre CEF (Chromium 146) sur `https://discord.com/app` et injecte,
avant le code de Discord : Shelter (avec les plugins Dorion), puis tes réglages Vencord s'il n'y en a
pas encore, puis ton `browser.js`. Les CSS de Vencord et du thème sont ajoutées ensuite.

## Limites connues

- **Pas plus léger que Vesktop** : le moteur reste Chromium (≈ 450 Mo sur disque, ≈ 0,9 Go de mémoire
  à la page de connexion). Le gain est le contrôle du code, pas le poids.
- **Les plugins de Dorion se chargent encore depuis `spikehd.dev`** et `yellowsink.github.io`
  (réglages, barre de titre, push-to-talk…), via Shelter. Prochaine étape : les servir en local.
- Plugin Vencord absent de la version web : **ShikiCodeblocks**. Translate passe par Google
  (DeepL demanderait du code natif).
- Fenêtre en XWayland. Bug Dorion ouvert sous Wayland natif sur les touches mortes (#542).
- **Non encore vérifié** : un vrai appel vocal et le thème sur l'interface connectée
  (la session de test n'était pas connectée) ; captures d'écran à ajouter.

## Pourquoi pas webapps-rs (WebKitGTK)

Testé le 2026-12-17 : WebKitGTK 2.54.3 n'a pas WebRTC. La 2.54.5 d'Arch (14/12/2026) l'active et
établit bien une liaison audio, mais les **transformations de trames** (`RTCRtpScriptTransform`, dont
le chiffrement DAVE de Discord a besoin) n'y font passer **aucune trame** : le vocal Discord ne peut
pas fonctionner. Le manque est dans le moteur WebKit (C++/GStreamer), pas dans le code Rust.

## Licence

GPL-3.0, comme Dorion (© SpikeHD et contributeurs). Modifications © PIWI10.
