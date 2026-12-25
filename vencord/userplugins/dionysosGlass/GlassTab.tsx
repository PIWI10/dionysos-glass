/* Page de réglages « Dionysos Glass ». Tout s'applique aussitôt et s'enregistre tout seul. */
import "./style.css";

import { Button } from "@components/Button";
import { Card } from "@components/Card";
import { Heading } from "@components/Heading";
import { Paragraph } from "@components/Paragraph";
import { openSettingsTabModal, SettingsTab, wrapTab } from "@components/settings/tabs/BaseTab";
import VencordThemesTab from "@components/settings/tabs/themes";
import { React, useEffect, useRef, useState } from "@webpack/common";

import { refreshPopouts } from "./popouts";

const FR = {
    off: "Le thème Dionysos Glass est désactivé dans les réglages de Dorion (Fichiers CSS) : ces réglages n'auront aucun effet visible.",
    picture: "Image de fond",
    pictureHelp: "Elle reste nette au centre et devient du verre dépoli derrière les colonnes.",
    choose: "Choisir une image",
    change: "Changer l'image",
    remove: "Retirer l'image",
    badPicture: "Cette image n'a pas pu être lue. Essaie un fichier JPEG, PNG ou WebP.",
    desktopPicture: "Fond d'écran Omarchy",
    themes: "Mes thèmes",
    themesHelp: "Garde plusieurs ambiances et passe de l'une à l'autre en un clic.",
    themeName: "Nom du thème",
    saveTheme: "Enregistrer ce thème",
    deleteTheme: "Supprimer",
    lastLook: "Dernier réglage",
    community: "Thèmes de la communauté",
    look: "Transparence et flou",
    shade: "Voile sur l'image",
    tint: "Teinte des colonnes",
    blur: "Flou des colonnes",
    accent: "Couleur d'accent",
    accentHelp: "Boutons, liens et titres des catégories. Le texte des boutons reste toujours lisible.",
    fromPicture: "Selon l'image",
    fromOmarchy: "Thème Omarchy",
    violet: "Violet",
    custom: "Personnalisée",
    reset: "Réglages d'origine",
    updates: "Mises à jour",
    version: "Version installée :",
    check: "Rechercher une mise à jour",
    checking: "Recherche…",
    upToDate: "Dionysos Glass est à jour.",
    managed: "Cette installation est mise à jour par ton gestionnaire de paquets.",
    updateFailed: "Mise à jour impossible :",
    available: "Une nouvelle version est disponible. L'appli va se fermer, se mettre à jour et se relancer : termine ton appel d'abord.",
    install: "Installer et relancer",
    installing: "Téléchargement en cours. L'appli se relancera toute seule.",
    goBack: "Revenir à la version %s",
    goBackHelp: "Si cette version te pose un problème. L'appli va se fermer et se rouvrir ; tes réglages sont gardés.",
    failed: "L'enregistrement a échoué :",
};

const EN: typeof FR = {
    off: "The Dionysos Glass theme is turned off in Dorion's settings (CSS files): nothing here will be visible.",
    picture: "Background picture",
    pictureHelp: "It stays sharp in the middle and turns into frosted glass behind the columns.",
    choose: "Choose a picture",
    change: "Change picture",
    remove: "Remove picture",
    badPicture: "This picture could not be read. Try a JPEG, PNG or WebP file.",
    desktopPicture: "Omarchy wallpaper",
    themes: "My themes",
    themesHelp: "Keep several looks and switch between them in one click.",
    themeName: "Theme name",
    saveTheme: "Save this theme",
    deleteTheme: "Delete",
    lastLook: "Last look",
    community: "Community themes",
    look: "Transparency and blur",
    shade: "Veil over the picture",
    tint: "Column tint",
    blur: "Column blur",
    accent: "Accent colour",
    accentHelp: "Buttons, links and category titles. Button text always stays readable.",
    fromPicture: "From the picture",
    fromOmarchy: "Omarchy theme",
    violet: "Violet",
    custom: "Custom",
    reset: "Default settings",
    updates: "Updates",
    version: "Installed version:",
    check: "Check for updates",
    checking: "Checking…",
    upToDate: "Dionysos Glass is up to date.",
    managed: "Your package manager updates this install.",
    updateFailed: "Update failed:",
    available: "A new version is available. The app will close, update and reopen: finish your call first.",
    install: "Install and restart",
    installing: "Downloading. The app will reopen by itself.",
    goBack: "Go back to version %s",
    goBackHelp: "If this version gives you trouble. The app will close and reopen; your settings are kept.",
    failed: "Saving failed:",
};

const DEFAULTS: GlassSettings = { shade: 0.34, tint: 0.34, blur: 18, accent: "picture", wallpaper: "own" };
/** Côté maximal envoyé à l'appli : assez pour un écran 1440p, et quelques Mo au plus. */
const MAX_SIDE = 2560;

export function invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    return (window as any).__TAURI__.core.invoke(command, args);
}

export function GrapesIcon({ width = 24, height = 24, className }: { width?: number | string; height?: number | string; className?: string; }) {
    return (
        <svg viewBox="0 0 24 24" width={width} height={height} className={className} fill="currentColor" aria-hidden="true">
            <path d="M12.7 7.2c-.2-2 .5-3.4 1.7-4.5l1.3 1.4c-.8.8-1.2 1.6-1.1 2.9z" />
            <path d="M15 5.6c.9-2.4 3.2-3.5 6-3-.2 2.800-2.300 4.600-5 4.400z" />
            <circle cx="6.600" cy="10.200" r="2.600" /><circle cx="12" cy="10.200" r="2.600" /><circle cx="17.400" cy="10.200" r="2.600" />
            <circle cx="9.300" cy="14.900" r="2.600" /><circle cx="14.700" cy="14.900" r="2.600" />
            <circle cx="12" cy="19.600" r="2.600" />
        </svg>
    );
}

/** Lit n'importe quelle image que le navigateur sait ouvrir, la réduit, la renvoie en base64. */
async function readPicture(file: File): Promise<string> {
    const bitmap = await createImageBitmap(file);
    const scale = Math.min(1, MAX_SIDE / Math.max(bitmap.width, bitmap.height));
    const canvas = document.createElement("canvas");
    canvas.width = Math.round(bitmap.width * scale);
    canvas.height = Math.round(bitmap.height * scale);
    canvas.getContext("2d")!.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    bitmap.close();
    return canvas.toDataURL("image/jpeg", 0.92).split(",")[1];
}

/** Aperçu immédiat des deux réglages qui ne demandent pas de recalculer l'image. */
function preview({ shade, tint }: GlassSettings) {
    const { style } = document.documentElement;
    style.setProperty("--dg-shade", `rgba(6, 6, 12, ${shade})`);
    style.setProperty("--dg-frost-tint", `rgba(14, 13, 22, ${tint})`);
}

export function show(css: string) {
    let el = document.getElementById("dionysos-glass-live");
    if (!el) {
        el = document.createElement("style");
        el.id = "dionysos-glass-live";
    }
    el.textContent = css;
    // En dernier : Dorion pose son propre exemplaire du thème à la fin de <body>.
    document.body.append(el);
    refreshPopouts();
}

/** Page « Themes » de Vencord, dans une fenêtre. */
function openCommunityThemes(title: string) {
    const Tab = () => <VencordThemesTab />;
    Tab.displayName = title;
    openSettingsTabModal(Tab);
}

/** Thèmes enregistrés : une vignette par thème, un clic pour l'appliquer. */
function Themes({ t, onUse, onError }: { t: typeof FR; onUse(id: string): void; onError(e: unknown): void; }) {
    const [themes, setThemes] = useState<GlassTheme[]>([]);
    const [name, setName] = useState("");

    useEffect(() => { invoke<GlassTheme[]>("glass_themes").then(setThemes); }, []);

    function save(e: React.FormEvent) {
        e.preventDefault();
        invoke<GlassTheme[]>("glass_theme_save", { name }).then(list => { setThemes(list); setName(""); }).catch(onError);
    }

    return (
        <div className="dg-block">
            <Heading tag="h3">{t.themes}</Heading>
            <Paragraph>{t.themesHelp}</Paragraph>
            {themes.length > 0 && (
                <div className="dg-themes">
                    {themes.map(theme => (
                        <div className="dg-theme" key={theme.id}>
                            <button type="button" className="dg-theme-use" onClick={() => onUse(theme.id)}>
                                <span className="dg-thumb" style={theme.thumb ? { backgroundImage: `url("data:image/jpeg;base64,${theme.thumb}")` } : undefined}>
                                    <span className="dg-swatch" style={{ background: theme.accent_color }} />
                                </span>
                                <span className="dg-theme-name">{theme.name}</span>
                            </button>
                            <button
                                type="button"
                                className="dg-theme-delete"
                                aria-label={`${t.deleteTheme} ${theme.name}`}
                                onClick={() => invoke<GlassTheme[]>("glass_theme_delete", { id: theme.id }).then(setThemes).catch(onError)}
                            >×</button>
                        </div>
                    ))}
                </div>
            )}
            <form className="dg-row" onSubmit={save}>
                <input className="dg-name" type="text" maxLength={40} value={name} placeholder={t.themeName} aria-label={t.themeName} onChange={e => setName(e.currentTarget.value)} />
                <Button type="submit" variant="secondary" disabled={!name.trim()}>{t.saveTheme}</Button>
            </form>
        </div>
    );
}

function Slider({ label, value, max, step, format, onChange }: {
    label: string; value: number; max: number; step: number; format(v: number): string; onChange(v: number): void;
}) {
    return (
        <label className="dg-slider">
            <span>{label}</span>
            <output>{format(value)}</output>
            <input type="range" min={0} max={max} step={step} value={value} onChange={e => onChange(Number(e.currentTarget.value))} />
        </label>
    );
}

function Updates({ t }: { t: typeof FR; }) {
    const [version, setVersion] = useState("");
    const [status, setStatus] = useState<"idle" | "checking" | "none" | "managed" | "available" | "installing">("idle");
    const [error, setError] = useState("");
    const [previous, setPrevious] = useState<string | null>(null);

    useEffect(() => {
        invoke<string>("glass_version").then(setVersion);
        invoke<string | null>("glass_previous_version").then(setPrevious).catch(() => { });
    }, []);

    async function check() {
        setStatus("checking");
        setError("");
        try {
            setStatus(await invoke<"none" | "managed" | "available">("glass_update_status"));
        } catch (e) {
            fail(e);
        }
    }

    function install() {
        setStatus("installing");
        invoke("do_update", { toUpdate: ["dorion"] }).catch(fail);
    }

    function goBack() {
        setStatus("installing");
        invoke("glass_rollback").catch(fail);
    }

    function fail(e: unknown) {
        setStatus("idle");
        setError(`${t.updateFailed} ${e}`);
    }

    return (
        <div className="dg-block">
            <Heading tag="h3">{t.updates}</Heading>
            <Paragraph>{t.version} {version}</Paragraph>
            {error && <Paragraph role="alert">{error}</Paragraph>}
            {status === "managed" && <Paragraph role="status">{t.managed}</Paragraph>}
            {status === "none" && <Paragraph role="status">{t.upToDate}</Paragraph>}
            {status === "available" && <Paragraph role="status">{t.available}</Paragraph>}
            {status === "installing" && <Paragraph role="status">{t.installing}</Paragraph>}
            <div className="dg-row">
                {status === "available"
                    ? <Button onClick={install}>{t.install}</Button>
                    : <Button variant="secondary" disabled={status === "checking" || status === "installing"} onClick={check}>
                        {status === "checking" ? t.checking : t.check}
                    </Button>}
                {previous && status !== "installing" && <Button variant="secondary" onClick={goBack}>{t.goBack.replace("%s", previous)}</Button>}
            </div>
            {previous && <Paragraph>{t.goBackHelp}</Paragraph>}
        </div>
    );
}

function GlassTab() {
    const t = document.documentElement.lang.startsWith("fr") ? FR : EN;
    const [state, setState] = useState<GlassState | null>(null);
    const [enabled, setEnabled] = useState(true);
    const [error, setError] = useState("");
    const [themesKey, setThemesKey] = useState(0);
    const file = useRef<HTMLInputElement>(null);
    const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
    const queue = useRef<Promise<void>>(Promise.resolve());
    const pending = useRef<GlassSettings | null>(null);

    useEffect(() => {
        invoke<GlassState>("glass_state").then(setState);
        invoke<string[]>("get_enabled_themes").then(names => setEnabled(names.includes("dionysos-glass.css")));
        // Page fermée pendant l'attente : le dernier réglage est enregistré quand même.
        return () => {
            clearTimeout(timer.current);
            if (pending.current) save(pending.current);
        };
    }, []);

    /** Enregistrements à la file : le dernier réglage demandé est toujours le dernier appliqué. */
    function save(settings: GlassSettings, picture?: string) {
        pending.current = null;
        queue.current = queue.current.then(async () => {
            try {
                const css = await invoke<string>("glass_apply", { settings, picture: picture ?? null });
                if (enabled) show(css);
                const { style } = document.documentElement;
                if (!pending.current) {
                    style.removeProperty("--dg-shade");
                    style.removeProperty("--dg-frost-tint");
                }
                const fresh = await invoke<GlassState>("glass_state");
                setState(s => pending.current && s ? { ...fresh, settings: s.settings } : fresh);
                setError("");
            } catch (e) {
                setError(`${t.failed} ${e}`);
            }
        });
    }

    function change(patch: Partial<GlassSettings>) {
        if (!state) return;
        const settings = { ...state.settings, ...patch };
        setState({ ...state, settings });
        if (enabled) preview(settings);
        pending.current = settings;
        clearTimeout(timer.current);
        timer.current = setTimeout(() => save(settings), 300);
    }

    /** Passe à un thème enregistré, après les enregistrements en cours. */
    function useSaved(id: string) {
        clearTimeout(timer.current);
        if (pending.current) save(pending.current);
        queue.current = queue.current.then(async () => {
            try {
                const css = await invoke<string>("glass_theme_use", { id, backup: t.lastLook });
                if (enabled) show(css);
                setState(await invoke<GlassState>("glass_state"));
                setError("");
            } catch (e) {
                setError(`${t.failed} ${e}`);
            }
        }).then(() => setThemesKey(k => k + 1));
    }

    async function pick(e: React.ChangeEvent<HTMLInputElement>) {
        const input = e.currentTarget;
        const chosen = input.files?.[0];
        if (!chosen || !state) return;
        try {
            save({ ...state.settings, wallpaper: "own" }, await readPicture(chosen));
        } catch {
            setError(t.badPicture);
        }
        input.value = "";
    }

    if (!state) return <SettingsTab>{null}</SettingsTab>;

    const { settings } = state;
    const custom = settings.accent.startsWith("#");
    const percent = (v: number) => `${Math.round(v * 100)} %`;
    const choice = (value: string, label: string, color?: string) => (
        <button type="button" role="radio" className="dg-choice" aria-checked={settings.accent === value} onClick={() => change({ accent: value })}>
            {settings.accent === value && <span className="dg-swatch" style={{ background: color ?? state.accent_color }} />}
            {label}
        </button>
    );

    return (
        <SettingsTab>
            <div className="dg-tab">
                {!enabled && <Card variant="warning"><Paragraph>{t.off}</Paragraph></Card>}
                {error && <Card variant="danger"><Paragraph role="alert">{error}</Paragraph></Card>}

                <div className="dg-block">
                    <Heading tag="h3">{t.picture}</Heading>
                    <Paragraph>{t.pictureHelp}</Paragraph>
                    <div className="dg-row">
                        <Button onClick={() => file.current?.click()}>{state.has_picture ? t.change : t.choose}</Button>
                        {state.has_picture && <Button variant="secondary" onClick={() => save({ ...settings, wallpaper: "own" }, "")}>{t.remove}</Button>}
                        {state.omarchy_wallpaper && (
                            <button
                                type="button"
                                className="dg-choice"
                                aria-pressed={settings.wallpaper === "omarchy"}
                                onClick={() => save({ ...settings, wallpaper: settings.wallpaper === "omarchy" ? "own" : "omarchy" })}
                            >{t.desktopPicture}</button>
                        )}
                        <input ref={file} type="file" accept="image/*" hidden onChange={pick} />
                    </div>
                </div>

                <div className="dg-block">
                    <Heading tag="h3">{t.look}</Heading>
                    <Slider label={t.shade} value={settings.shade} max={0.9} step={0.01} format={percent} onChange={shade => change({ shade })} />
                    <Slider label={t.tint} value={settings.tint} max={0.9} step={0.01} format={percent} onChange={tint => change({ tint })} />
                    {state.has_picture && <Slider label={t.blur} value={settings.blur} max={40} step={1} format={String} onChange={blur => change({ blur })} />}
                </div>

                <div className="dg-block">
                    <Heading tag="h3">{t.accent}</Heading>
                    <Paragraph>{t.accentHelp}</Paragraph>
                    <div className="dg-row" role="radiogroup" aria-label={t.accent}>
                        {state.has_picture && choice("picture", t.fromPicture)}
                        {state.omarchy && choice("omarchy", t.fromOmarchy)}
                        {choice("violet", t.violet)}
                        <span className="dg-choice dg-custom" role="radio" aria-checked={custom}>
                            <span className="dg-swatch" style={{ background: custom ? settings.accent : state.accent_color }} />
                            {t.custom}
                            <input type="color" aria-label={t.custom} value={custom ? settings.accent : state.accent_color} onChange={e => change({ accent: e.currentTarget.value })} />
                        </span>
                    </div>
                </div>

                <div className="dg-row">
                    <Button variant="secondary" onClick={() => change(DEFAULTS)}>{t.reset}</Button>
                    <Button variant="secondary" onClick={() => openCommunityThemes(t.community)}>{t.community}</Button>
                </div>

                <Themes key={themesKey} t={t} onUse={useSaved} onError={e => setError(`${t.failed} ${e}`)} />

                <Updates t={t} />
            </div>
        </SettingsTab>
    );
}

export default wrapTab(GlassTab, "Dionysos Glass");
