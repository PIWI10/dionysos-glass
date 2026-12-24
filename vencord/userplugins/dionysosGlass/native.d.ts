/* Commandes Rust utilisées par la page (src-tauri/src/glass.rs, release.rs et remote.rs). */
interface GlassSettings {
    /** Voile sombre au centre, 0 à 0,9. */
    shade: number;
    /** Teinte sombre du verre des colonnes, 0 à 0,9. */
    tint: number;
    /** Flou du verre, 0 à 40. */
    blur: number;
    /** "picture", "omarchy", "violet" ou "#rrggbb". */
    accent: string;
    /** "own" (image choisie ici) ou "omarchy" (fond d'écran du bureau). */
    wallpaper: string;
}

/** Un thème enregistré, tel que la page l'affiche. */
interface GlassTheme {
    id: string;
    name: string;
    /** Aperçu JPEG en base64 ; vide sans image. */
    thumb: string;
    accent_color: string;
}

interface GlassState {
    settings: GlassSettings;
    has_picture: boolean;
    omarchy: boolean;
    omarchy_wallpaper: boolean;
    accent_color: string;
}
