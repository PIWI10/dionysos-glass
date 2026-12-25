/*
 * Dionysos Glass : plugin livré avec l'appli.
 * - Témoin : signale que le Vencord embarqué est bien chargé (window.__DIONYSOS_VENCORD__).
 * - Appels : télécommande, qualité de stream par défaut, caméra occupée (calls.ts).
 * - Fenêtres détachées aux couleurs du thème (popouts.ts).
 * - Page « Dionysos Glass » dans les réglages : image de fond, transparence, flou, accent, mises à jour.
 */
import SettingsPlugin from "@plugins/_core/settings";
import { removeFromArray } from "@utils/misc";
import definePlugin, { StartAt } from "@utils/types";

import { onConnected, startCalls } from "./calls";
import GlassTab, { GrapesIcon, invoke, show } from "./GlassTab";
import { startPopouts } from "./popouts";

const KEY = "dionysos_glass";

/**
 * Un seul endroit pour l'apparence : notre page passe en tête de la section Vencord et la page « Themes » de Vencord
 * quitte le menu ; elle s'ouvre depuis la nôtre (thèmes de la communauté). Celle de Dorion, qui choisit des fichiers
 * CSS, porte ce nom-là.
 */
function onePlaceForThemes() {
    const shelterSettings = (window as any).shelter?.settings;
    const register = shelterSettings?.registerSection;
    if (register) {
        shelterSettings.registerSection = (type: string, id?: string, name?: string, ...rest: unknown[]) =>
            register(type, id, id?.endsWith("-themes") ? navigator.language.startsWith("fr") ? "Fichiers CSS" : "CSS files" : name, ...rest);
    }

    const buildLayout = SettingsPlugin.buildLayout as (builder: any) => any[];
    (SettingsPlugin as any).buildLayout = function (builder: any) {
        const layout = buildLayout.call(this, builder);
        const section = Array.isArray(layout) ? layout.find(s => s?.key === "vencord_section") : undefined;
        if (section && !section.dionysos) {
            const entries = section.buildLayout;
            section.dionysos = true;
            section.buildLayout = () => {
                const all = entries().filter((e: any) => e.key !== "vencord_themes");
                return [...all.filter((e: any) => e.key === KEY), ...all.filter((e: any) => e.key !== KEY)];
            };
        }
        return layout;
    };
}

export default definePlugin({
    name: "DionysosGlass",
    description: "Dionysos Glass settings page: background picture, transparency, blur, accent colour and updates.",
    authors: [{ name: "PIWI10", id: 0n }],
    required: true,
    // Démarre dès le chargement de la page, même avant la connexion.
    startAt: StartAt.Init,
    flux: {
        CONNECTION_OPEN() {
            onConnected();
            startPopouts();
        },
    },
    start() {
        (window as any).__DIONYSOS_VENCORD__ = { loadedAt: new Date().toISOString() };
        // Appelé par l'appli quand le thème du bureau a changé.
        (window as any).__DIONYSOS_THEME__ = async () => {
            const enabled = await invoke<string[]>("get_enabled_themes");
            if (enabled.includes("dionysos-glass.css")) show(await invoke<string>("glass_css"));
        };
        startCalls();
        onePlaceForThemes();
        SettingsPlugin.customEntries.push({
            key: KEY,
            title: "Dionysos Glass",
            Component: GlassTab,
            Icon: GrapesIcon
        });
        console.log("[Dionysos] Vencord maison chargé");
    },
    stop() {
        removeFromArray(SettingsPlugin.customEntries, e => e.key === KEY);
    },
});
