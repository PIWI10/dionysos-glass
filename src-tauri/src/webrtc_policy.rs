//! Dionysos Glass (Linux) : appels bloqués sur « Connexion du protocole DTLS » avec Tailscale.
//!
//! WebRTC rassemble des candidats sur toutes les interfaces, y compris celle de Tailscale
//! (100.64.0.0/10, MTU 1280) : la poignée de main DTLS du vocal Discord s'y perd. Chromium sait
//! s'en tenir aux interfaces de la route par défaut (`webrtc.ip_handling_policy` =
//! `default_public_and_private_interfaces`), mais CEF ignore l'option de ligne de commande
//! `--force-webrtc-ip-handling-policy` (mesuré : mêmes candidats avec ou sans). C'est une
//! préférence du profil : on l'écrit dans le fichier `Preferences` des profils CEF avant le
//! démarrage du moteur, y compris celui de la fenêtre principale avant sa toute première création.

use std::{
  fs,
  os::unix::fs::{DirBuilderExt, PermissionsExt},
  path::{Path, PathBuf},
};

use base64::Engine;
use sha2::{Digest, Sha256};

use crate::log;

const POLICY: &str = "default_public_and_private_interfaces";

/// Dossier de profil que tauri-runtime-cef dérive d'un `data_directory` hors de sa racine de cache
/// (même calcul que `resolve_request_context_cache_path`).
fn derived_profile(root: &Path, data_directory: &Path) -> PathBuf {
  let hash = Sha256::digest(data_directory.as_os_str().as_encoded_bytes());
  let suffix = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&hash[..16]);
  root.join(format!("Profile-{suffix}"))
}

fn pin_in(profile: &Path) {
  let file = profile.join("Preferences");
  let mut prefs: serde_json::Value = fs::read_to_string(&file)
    .ok()
    .and_then(|s| serde_json::from_str(&s).ok())
    .unwrap_or_else(|| serde_json::json!({}));
  if prefs.pointer("/webrtc/ip_handling_policy").and_then(|v| v.as_str()) == Some(POLICY) {
    return;
  }
  let Some(root) = prefs.as_object_mut() else { return };
  let webrtc = root.entry("webrtc").or_insert_with(|| serde_json::json!({}));
  if !webrtc.is_object() {
    *webrtc = serde_json::json!({});
  }
  webrtc["ip_handling_policy"] = serde_json::json!(POLICY);

  // Droits de Chromium pour ses profils : lisibles par ce compte seulement. Écrit à côté puis
  // renommé : une coupure ne vide pas les préférences.
  let write = || {
    fs::DirBuilder::new().recursive(true).mode(0o700).create(profile)?;
    let tmp = profile.join("Preferences.dionysos");
    fs::write(&tmp, prefs.to_string())?;
    fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600))?;
    fs::rename(tmp, &file)
  };
  if let Err(e) = write() {
    log!("Politique WebRTC non posée ({}) : {}", file.display(), e);
  } else {
    log!("Politique WebRTC posée : {} ({})", POLICY, file.display());
  }
}

/// À appeler avant `tauri_runtime_cef::configure`.
pub fn pin(identifier: &str, data_directory: &Path) {
  let Some(cache) = dirs::cache_dir() else { return };
  let root = cache.join(identifier).join("cef");

  let mut profiles = vec![root.join("Default"), derived_profile(&root, data_directory)];
  if let Ok(entries) = fs::read_dir(&root) {
    for entry in entries.flatten() {
      if entry.file_name().to_string_lossy().starts_with("Profile-") {
        profiles.push(entry.path());
      }
    }
  }
  profiles.sort();
  profiles.dedup();
  for profile in profiles {
    pin_in(&profile);
    // Les dossiers créés par une version précédente étaient lisibles par les autres comptes.
    let _ = fs::set_permissions(&profile, fs::Permissions::from_mode(0o700));
  }
}
