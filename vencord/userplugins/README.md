# Tes plugins Vencord

Chaque dossier ici est un plugin Vencord (`<nom>/index.ts` ou `index.tsx`, avec `definePlugin`),
copié dans `src/userplugins/` de Vencord au moment de la compilation.

```bash
vencord/build.sh --install   # recompile Vencord avec ces plugins (prioritaire), puis relance Dionysos Glass
```

Doc des plugins : https://docs.vencord.dev/installing/custom-plugins/

`dionysosGlass/` fait partie de l'appli : c'est la page de réglages « Dionysos Glass » (image, transparence, flou,
couleur, mises à jour). Le retirer enlève cette page.
