# Tes plugins Vencord

Chaque dossier ici est un plugin Vencord (`<nom>/index.ts` ou `index.tsx`, avec `definePlugin`),
copié dans `src/userplugins/` de Vencord au moment de la compilation.

```bash
vencord/build.sh --install   # recompile Vencord avec ces plugins (prioritaire), puis relance Dionysos Glass
```

Doc des plugins : https://docs.vencord.dev/installing/custom-plugins/
