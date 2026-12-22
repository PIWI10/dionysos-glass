/* Commandes Rust utilisées par la page (src-tauri/src/glass.rs et release.rs). */
interface GlassSettings {
    /** Voile sombre au centre, 0 à 0,9. */
    shade: number;
    /** Teinte sombre du verre des colonnes, 0 à 0,9. */
    tint: number;
    /** Flou du verre, 0 à 40. */
    blur: number;
    /** "picture", "omarchy", "violet" ou "#rrggbb". */
    accent: string;
}

interface GlassState {
    settings: GlassSettings;
    has_picture: boolean;
    omarchy: boolean;
    accent_color: string;
}
