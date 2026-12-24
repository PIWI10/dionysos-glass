/*
 * Appels : télécommande (`dionysos-glass --call …`, src-tauri/src/remote.rs), qualité de stream par défaut
 * et message clair quand la caméra est prise par une autre appli.
 */
import { DataStore } from "@api/index";
import { findByPropsLazy, findStoreLazy } from "@webpack";
import { ChannelStore, FluxDispatcher, GuildStore, MediaEngineStore, SelectedChannelStore, showToast, UserStore, VoiceStateStore } from "@webpack/common";

import { invoke } from "./GlassTab";

const VoiceActions = findByPropsLazy("toggleSelfMute", "toggleSelfDeaf");
const ChannelActions = findByPropsLazy("selectVoiceChannel", "selectChannel");
const StreamSettings = findStoreLazy("ApplicationStreamingSettingsStore");

const french = () => document.documentElement.lang.startsWith("fr");

// ---------------------------------------------------------------- télécommande

const ACTIONS: Record<string, () => void> = {
    "toggle-mute": () => VoiceActions.toggleSelfMute(),
    "mute": () => { if (!MediaEngineStore.isSelfMute()) VoiceActions.toggleSelfMute(); },
    "unmute": () => { if (MediaEngineStore.isSelfMute()) VoiceActions.toggleSelfMute(); },
    "toggle-deafen": () => VoiceActions.toggleSelfDeaf(),
    "toggle-camera": () => {
        if (SelectedChannelStore.getVoiceChannelId()) {
            FluxDispatcher.dispatch({ type: "MEDIA_ENGINE_SET_VIDEO_ENABLED", enabled: !MediaEngineStore.isVideoEnabled() });
        }
    },
    "leave": () => ChannelActions.selectVoiceChannel(null),
};

function callState() {
    const channelId = SelectedChannelStore.getVoiceChannelId();
    const channel = channelId ? ChannelStore.getChannel(channelId) : undefined;
    const others = channel?.recipients?.map(id => UserStore.getUser(id)?.globalName ?? UserStore.getUser(id)?.username).filter(Boolean);
    return {
        channel: channel ? channel.name || others?.join(", ") || "Discord" : null,
        server: channel?.guild_id ? GuildStore.getGuild(channel.guild_id)?.name ?? null : null,
        people: channelId ? Object.keys(VoiceStateStore.getVoiceStatesForChannel(channelId) ?? {}).length : 0,
        mute: MediaEngineStore.isSelfMute(),
        deaf: MediaEngineStore.isSelfDeaf(),
        camera: MediaEngineStore.isVideoEnabled(),
    };
}

let lastState = "";

/** Sans minuterie : Chromium les ralentit quand la fenêtre est cachée, donc pendant un jeu. */
function sendState() {
    const state = callState();
    const text = JSON.stringify(state);
    if (text === lastState) return;
    lastState = text;
    // Absent de Windows, où la télécommande n'existe pas.
    invoke("glass_call_state", { state }).catch(() => { });
}

// ---------------------------------------------------------------- qualité de stream

const DEFAULTS_KEY = "DionysosGlass_streamDefaults";

/**
 * Une seule fois : 1080p à 60 images/s à la place de « Source » ou de 120 images/s, trop lourds à encoder,
 * et, avec Nitro, à la place du réglage de départ de Discord (720p à 30). Un autre choix est gardé.
 */
async function setStreamDefaults() {
    if (await DataStore.get(DEFAULTS_KEY)) return;
    const { resolution, fps, soundshareEnabled } = StreamSettings.getState();
    const tooHeavy = resolution === 0 || fps > 60;
    const nitro = UserStore.getCurrentUser()?.premiumType === 2;
    if (tooHeavy || (nitro && resolution === 720 && fps === 30)) {
        FluxDispatcher.dispatch({ type: "STREAM_UPDATE_SETTINGS", preset: 3, resolution: 1080, frameRate: 60, soundshareEnabled });
    }
    await DataStore.set(DEFAULTS_KEY, true);
}

// ---------------------------------------------------------------- caméra occupée

function explainBusyCamera() {
    const devices = navigator.mediaDevices;
    const original = devices?.getUserMedia;
    if (!original) return;
    devices.getUserMedia = async function (constraints) {
        try {
            return await original.call(devices, constraints);
        } catch (e) {
            if (constraints?.video && (e as DOMException).name === "NotReadableError") {
                showToast({
                    text: french()
                        ? "Caméra déjà utilisée par une autre appli (navigateur, OBS…). Ferme-la, puis réessaie."
                        : "Another app is using your camera (browser, OBS…). Close it, then try again.",
                    variant: "critical"
                });
            }
            throw e;
        }
    };
}

export function startCalls() {
    explainBusyCamera();
    (window as any).__DIONYSOS_CALL__ = (action: string) => ACTIONS[action]?.();
}

/** Discord est connecté : ses données sont prêtes. */
export function onConnected() {
    for (const store of [MediaEngineStore, SelectedChannelStore, VoiceStateStore]) {
        store.removeChangeListener(sendState);
        store.addChangeListener(sendState);
    }
    sendState();
    setStreamDefaults().catch(e => console.warn("[Dionysos] Stream defaults not set:", e));
}
