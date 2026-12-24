/*
 * Fenêtres détachées de Discord (appel, stream). Discord les remplit depuis la page principale mais n'y
 * recopie que ses propres styles : on y ajoute le thème et les styles de Vencord.
 */
import { findStoreLazy } from "@webpack";

const PopoutWindowStore = findStoreLazy("PopoutWindowStore");
const STYLES = ["dorion-client-mods-themes", "dorion-theme", "dionysos-glass-live"];
const COPY = "data-dionysos-copy";

let started = false;

function dress() {
    if (!started) return;
    for (const key of PopoutWindowStore.getWindowKeys()) {
        const doc: Document | undefined = PopoutWindowStore.getWindow(key)?.document;
        if (!doc?.body || !PopoutWindowStore.isWindowFullyInitialized(key)) continue;
        // Déjà habillée, et le thème n'a pas changé depuis.
        const live = document.getElementById("dionysos-glass-live")?.textContent ?? "";
        const copies = doc.querySelectorAll(`[${COPY}]`);
        if (copies.length && (doc.getElementById("dionysos-glass-live")?.textContent ?? "") === live) continue;
        copies.forEach(e => e.remove());

        // Clair, sombre, densité… : mêmes classes que la page principale.
        doc.documentElement.classList.add(...document.documentElement.classList);

        const sources = [document.querySelector("vencord-root"), ...STYLES.map(id => document.getElementById(id))];
        for (const source of sources) {
            if (!source) continue;
            const copy = doc.importNode(source, true) as Element;
            copy.setAttribute(COPY, "");
            doc.body.append(copy);
        }
    }
}

export function startPopouts() {
    started = true;
    PopoutWindowStore.removeChangeListener(dress);
    PopoutWindowStore.addChangeListener(dress);
}

/** Après un changement de thème. */
export const refreshPopouts = dress;
