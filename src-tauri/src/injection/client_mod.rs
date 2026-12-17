//! Client mods de Dionysos Glass.
//!
//! Différence avec Dorion : aucun code n'est téléchargé au lancement.
//! - Shelter est celui embarqué dans le binaire (`injection/shelter.js`, commit + sha256 de
//!   `pins.env`), et les 13 plugins Shelter de Dorion (réglages, barre de titre, push-to-talk…)
//!   sont servis depuis `vendor/shelter-plugins/` par `injection/vendored_shelter.js`, qui
//!   intercepte fetch() avant Shelter et refuse tout autre téléchargement vers leurs hôtes.
//! - Vencord est embarqué dans le binaire (`injection/vencord/`, Vencord épinglé +
//!   `vencord/userplugins/`, compilé par `vencord/build.sh`). Un build perso posé dans
//!   `<config>/vencord/browser.js` + `browser.css` (`vencord/build.sh --install`) passe devant.
//! - Au premier lancement, les réglages Vencord sont repris (dans l'ordre) de
//!   `<config>/vencord/settings.json`, de Vesktop, puis de Vencord Desktop, tant que le client
//!   n'en a pas encore enregistré.

use include_flate::flate;
use std::path::PathBuf;

use crate::{
  config::{get_config, write_config_file},
  log,
  util::paths::get_config_dir,
};

flate!(pub static SHELTER: str from "./injection/shelter.js");
flate!(pub static VENDORED_SHELTER_PLUGINS: str from "./injection/vendored_shelter.js");
flate!(static VENCORD_JS: str from "./injection/vencord/browser.js");
flate!(static VENCORD_CSS: str from "./injection/vencord/browser.css");

const MODS: [&str; 2] = ["Shelter", "Vencord"];

fn vencord_dir() -> PathBuf {
  get_config_dir().join("vencord")
}

/// Build perso de Vencord dans `<config>/vencord/`, s'il y en a un (sinon : celui embarqué).
fn read_vencord_file(name: &str) -> Option<String> {
  std::fs::read_to_string(vencord_dir().join(name)).ok()
}

fn vencord_js() -> String {
  read_vencord_file("browser.js").unwrap_or_else(|| VENCORD_JS.to_string())
}

fn vencord_css() -> String {
  read_vencord_file("browser.css").unwrap_or_else(|| VENCORD_CSS.to_string())
}

/// Réglages Vencord à reprendre : copie posée à la main, puis Vesktop, puis Vencord Desktop
/// (`~/.config` sous Linux, `%APPDATA%` sous Windows, `~/Library/Application Support` sous macOS).
fn vencord_settings_source() -> Option<String> {
  let mut candidates = vec![vencord_dir().join("settings.json")];
  if let Some(base) = dirs::config_dir() {
    candidates.push(base.join("vesktop").join("settings").join("settings.json"));
    candidates.push(base.join("Vencord").join("settings").join("settings.json"));
  }
  candidates.into_iter().find_map(|path| {
    let text = std::fs::read_to_string(&path).ok()?;
    serde_json::from_str::<serde_json::Value>(&text).ok()?;
    log!("Réglages Vencord disponibles : {}", path.display());
    Some(text)
  })
}

/// Script exécuté avant Vencord : réglages Vesktop importés, seulement si le client n'a encore
/// rien enregistré (Vencord web garde ses réglages dans localStorage["VencordSettings"]).
fn vencord_settings_seed() -> String {
  let Some(settings) = vencord_settings_source() else {
    return String::new();
  };

  let literal = serde_json::to_string(&settings).unwrap_or_default();
  format!(
    "try {{ if (window.top === window && !window.localStorage.getItem('VencordSettings')) {{ window.localStorage.setItem('VencordSettings', {literal}); console.log('[Dionysos] Réglages Vencord importés'); }} }} catch (e) {{ if (e && e.name !== 'SecurityError') console.error('[Dionysos] Import des réglages Vencord impossible', e); }}"
  )
}

#[tauri::command]
pub fn available_mods() -> Vec<String> {
  MODS.iter().map(|s| s.to_string()).collect()
}

pub fn load_mods_js() -> String {
  let config = get_config();
  let mut enabled_mods = config.client_mods.unwrap_or_default();

  // Les plugins Dorion (réglages, barre de titre, push-to-talk…) sont des plugins Shelter :
  // Shelter reste toujours chargé, en premier.
  if !enabled_mods.contains(&"Shelter".to_string()) {
    log!("Shelter absent de la config : ajouté");
    let mut config = get_config();
    enabled_mods.insert(0, "Shelter".to_string());
    config.client_mods = Option::from(enabled_mods.clone());

    write_config_file(serde_json::to_string(&config).unwrap());
  }

  let mut exec = String::new();

  for mod_name in enabled_mods {
    let script = match mod_name.as_str() {
      "Shelter" => format!("{};{}", *VENDORED_SHELTER_PLUGINS, *SHELTER),
      "Vencord" => format!("{};{}", vencord_settings_seed(), vencord_js()),
      other => {
        log!("Client mod inconnu ignoré : {}", other);
        continue;
      }
    };

    exec = format!("{exec};{script}");
  }

  exec
}

#[tauri::command]
pub fn load_mods_css() -> String {
  let config = get_config();
  let enabled_mods = config.client_mods.unwrap_or_default();

  if enabled_mods.iter().any(|m| m == "Vencord") {
    vencord_css()
  } else {
    String::new()
  }
}
