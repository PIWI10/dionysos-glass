/*
 * Dionysos Glass : plugin témoin du Vencord maison.
 * Il signale dans la console que ce build local est bien chargé (window.__DIONYSOS_VENCORD__).
 */
import definePlugin, { StartAt } from "@utils/types";

export default definePlugin({
    name: "DionysosGlass",
    description: "Témoin du Vencord compilé par Dionysos Glass (aucun effet visible).",
    authors: [{ name: "PIWI10", id: 0n }],
    required: true,
    // Démarre dès le chargement de la page, même avant la connexion.
    startAt: StartAt.Init,
    start() {
        (window as any).__DIONYSOS_VENCORD__ = { loadedAt: new Date().toISOString() };
        console.log("[Dionysos] Vencord maison chargé");
    },
});
