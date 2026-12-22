/*
 * Dionysos Glass : plugin livré avec l'appli.
 * - Témoin : signale que le Vencord embarqué est bien chargé (window.__DIONYSOS_VENCORD__).
 * - Page « Dionysos Glass » dans les réglages : image de fond, transparence, flou, accent, mises à jour.
 */
import SettingsPlugin from "@plugins/_core/settings";
import { removeFromArray } from "@utils/misc";
import definePlugin, { StartAt } from "@utils/types";

import GlassTab, { GrapesIcon } from "./GlassTab";

const KEY = "dionysos_glass";

export default definePlugin({
    name: "DionysosGlass",
    description: "Dionysos Glass settings page: background picture, transparency, blur, accent colour and updates.",
    authors: [{ name: "PIWI10", id: 0n }],
    required: true,
    // Démarre dès le chargement de la page, même avant la connexion.
    startAt: StartAt.Init,
    start() {
        (window as any).__DIONYSOS_VENCORD__ = { loadedAt: new Date().toISOString() };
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
