//! Mises à jour de Dionysos Glass : ce sont NOS versions (étiquettes `glass-…`), jamais celles de
//! Dorion, qui remplaceraient ce fork.
//!
//! - `update_check` compare la version de l'appli à la dernière publiée sur GitHub. Rien n'est
//!   téléchargé sans accord : la fenêtre « mise à jour disponible » appelle `do_update` sur « oui »
//!   (ou toute seule si l'utilisateur a activé la mise à jour automatique dans les réglages).
//! - `do_update` télécharge le paquet de ce système, vérifie sa somme SHA-256, puis :
//!   Linux, remplace le dossier de l'appli et relance ; Windows, lance l'installeur ; macOS, ouvre la
//!   page de la version. L'adresse est fixe : la page ne peut pas en fournir une autre.
//! - Paquet .deb : il n'y a pas de dépôt apt, l'alerte ouvre donc la page de la version. Autres
//!   paquets (AUR…) et dossiers de compilation : rien, le gestionnaire de paquets s'en charge.

#[cfg(target_os = "linux")]
use std::path::Path;
#[cfg(not(target_os = "macos"))]
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};

use crate::{log, util::http::update_client};

const FEED: &str = "https://api.github.com/repos/PIWI10/dionysos-glass/releases/latest";
const PAGE: &str = "https://github.com/PIWI10/dionysos-glass/releases/latest";
const VERSION: &str = include_str!("../../VERSION");

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const ASSET: &str = "dionysos-glass-linux-x86_64.tar.gz";
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
const ASSET: &str = "dionysos-glass-windows-x64-setup.exe";
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const ASSET: &str = "dionysos-glass-macos-arm64.dmg";
#[cfg(not(any(
  all(target_os = "linux", target_arch = "x86_64"),
  all(target_os = "windows", target_arch = "x86_64"),
  all(target_os = "macos", target_arch = "aarch64")
)))]
const ASSET: &str = "";

type Res<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

struct Release {
  tag: String,
  asset_url: String,
  sums_url: String,
}

/// « glass-7.1.0-r5 » → (7, 1, 0, 5). Sans « -r » : révision 1.
fn parse_version(s: &str) -> Option<(u32, u32, u32, u32)> {
  let s = s.trim().trim_start_matches("glass-");
  let (base, rev) = s.split_once("-r").unwrap_or((s, "1"));
  let mut n = base.split('.').map(|p| p.parse::<u32>());
  let version = (n.next()?.ok()?, n.next()?.ok()?, n.next()?.ok()?, rev.parse().ok()?);
  n.next().is_none().then_some(version)
}

fn is_newer(candidate: &str, current: &str) -> bool {
  matches!((parse_version(candidate), parse_version(current)), (Some(a), Some(b)) if a > b)
}

/// Somme SHA-256 d'un fichier dans un `SHA256SUMS`.
fn expected_sum<'a>(sums: &'a str, file: &str) -> Option<&'a str> {
  sums.lines().find_map(|line| {
    let (sum, name) = line.split_once(char::is_whitespace)?;
    (name.trim().trim_start_matches('*') == file && sum.len() == 64).then_some(sum)
  })
}

/// DIONYSOS_UPDATE_FEED : autre source, pour les tests (seul cas où HTTP est accepté).
fn test_feed() -> Option<String> {
  std::env::var("DIONYSOS_UPDATE_FEED").ok()
}

fn client() -> reqwest::Client {
  update_client(test_feed().is_none())
}

async fn latest() -> Res<Option<Release>> {
  let text = client()
    .get(test_feed().unwrap_or_else(|| FEED.into()))
    .header("User-Agent", "dionysos-glass")
    .send()
    .await?
    .error_for_status()?
    .text()
    .await?;
  let json: serde_json::Value = serde_json::from_str(&text)?;
  let tag = json["tag_name"].as_str().ok_or("no tag_name in the release")?.to_string();
  if !is_newer(&tag, VERSION) {
    return Ok(None);
  }
  let url = |name: &str| {
    json["assets"].as_array()?.iter().find(|a| a["name"] == name)?["browser_download_url"].as_str().map(String::from)
  };
  // Version publiée sans paquet pour ce système : rien à proposer.
  Ok(match (url(ASSET), url("SHA256SUMS")) {
    (Some(asset_url), Some(sums_url)) => Some(Release { tag, asset_url, sums_url }),
    _ => None,
  })
}

/// Dossier de l'appli si elle a été posée par `install.sh` (et peut donc se remplacer elle-même).
#[cfg(target_os = "linux")]
fn own_dir() -> Option<PathBuf> {
  let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
  let home = dirs::home_dir()?;
  let ours = dir.starts_with(&home) && dir.file_name()? == "dionysos-glass" && dir.join("libcef.so").exists();
  // `cargo build` : on ne remplace pas un dossier de compilation.
  (ours && !dir.components().any(|c| c.as_os_str() == "target")).then_some(dir)
}

/// Installée par le .deb (aucun dépôt apt ne la mettra à jour).
#[cfg(target_os = "linux")]
fn from_deb() -> bool {
  Path::new("/var/lib/dpkg/info/dionysos-glass.list").exists()
    && std::env::current_exe().is_ok_and(|e| e.starts_with("/usr/lib/dionysos-glass"))
}

#[cfg(not(target_os = "linux"))]
fn from_deb() -> bool {
  false
}

#[cfg(target_os = "linux")]
fn can_update() -> bool {
  own_dir().is_some() || from_deb()
}

#[cfg(not(target_os = "linux"))]
fn can_update() -> bool {
  !cfg!(debug_assertions)
}

/// Dossiers temporaires des mises à jour passées : l'installeur tournait encore quand l'appli s'est fermée.
#[cfg(target_os = "windows")]
fn clear_old_setups() {
  let Ok(entries) = std::fs::read_dir(std::env::temp_dir()) else { return };
  for entry in entries.flatten() {
    let name = entry.file_name().to_string_lossy().into_owned();
    let ours = name.strip_prefix("dionysos-glass-").is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
    if ours && entry.path().join(ASSET).is_file() {
      let _ = std::fs::remove_dir_all(entry.path());
    }
  }
}

#[tauri::command]
pub async fn update_check() -> Vec<String> {
  // La page est chargée et ses plugins tournent : la version précédente ne sert plus.
  #[cfg(target_os = "linux")]
  if let Some(old) = own_dir().map(|d| d.with_extension("old"))
    && old.exists()
  {
    let _ = std::fs::remove_dir_all(old);
  }

  #[cfg(target_os = "windows")]
  clear_old_setups();

  if !can_update() {
    log!("Mises à jour laissées au gestionnaire de paquets");
    return vec![];
  }
  match latest().await {
    Ok(Some(r)) => {
      log!("Mise à jour disponible : {} (ici {})", r.tag, VERSION.trim());
      // Nom attendu par la fenêtre de mise à jour (plugin Shelter de Dorion).
      vec!["dorion".into()]
    }
    Ok(None) => {
      log!("Dionysos Glass {} est à jour", VERSION.trim());
      vec![]
    }
    Err(e) => {
      log!("Recherche de mise à jour impossible : {e}");
      vec![]
    }
  }
}

#[tauri::command]
pub fn glass_version() -> &'static str {
  VERSION.trim()
}

async fn download(url: &str) -> Res<Vec<u8>> {
  let response = client().get(url).header("User-Agent", "dionysos-glass").send().await?.error_for_status()?;
  Ok(response.bytes().await?.to_vec())
}

/// Paquet de ce système, téléchargé et vérifié.
async fn verified_package(release: &Release) -> Res<Vec<u8>> {
  let sums = String::from_utf8(download(&release.sums_url).await?)?;
  let expected = expected_sum(&sums, ASSET).ok_or("no checksum for this package")?.to_lowercase();
  let bytes = download(&release.asset_url).await?;
  let actual: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
  if actual != expected {
    return Err(format!("wrong SHA-256 for {ASSET}: nothing installed").into());
  }
  Ok(bytes)
}

/// Remplace `dir` par le contenu du paquet ; l'ancien dossier reste en `.old` jusqu'au prochain
/// démarrage réussi. En cas d'échec, l'appli en place est remise.
#[cfg(target_os = "linux")]
fn swap_dir(dir: &Path, package: &[u8]) -> Res<()> {
  use std::fs;
  let (work, old) = (dir.with_extension("update"), dir.with_extension("old"));
  let _ = fs::remove_dir_all(&work);
  fs::create_dir_all(&work)?;
  let result = (|| -> Res<()> {
    let archive = work.join("package.tar.gz");
    fs::write(&archive, package)?;
    let status = std::process::Command::new("tar").arg("-xzf").arg(&archive).arg("-C").arg(&work).status()?;
    let new = work.join("dionysos-glass");
    if !status.success() || !new.join("dionysos-glass").is_file() || !new.join("libcef.so").is_file() {
      return Err("incomplete package".into());
    }
    let _ = fs::remove_dir_all(&old);
    fs::rename(dir, &old)?;
    if let Err(e) = fs::rename(&new, dir) {
      fs::rename(&old, dir)?;
      return Err(e.into());
    }
    Ok(())
  })();
  let _ = fs::remove_dir_all(&work);
  result
}

/// Après une mise à jour, l'ancienne instance (dossier renommé en `.old`) peut mettre plusieurs secondes à
/// se fermer. Chromium n'accepte qu'un processus par profil : démarrer trop tôt échouait sans rouvrir l'appli.
/// À appeler avant de toucher au profil CEF.
#[cfg(target_os = "linux")]
pub fn wait_for_previous_instance(identifier: &str) {
  let Some(old) = own_dir().map(|d| d.with_extension("old")) else { return };
  let Some(lock) = dirs::cache_dir().map(|c| c.join(identifier).join("cef").join("SingletonLock")) else { return };
  // Cible du lien : « <machine>-<pid> ».
  let holder = || {
    let target = std::fs::read_link(&lock).ok()?;
    let pid: i32 = target.to_str()?.rsplit_once('-')?.1.parse().ok()?;
    std::fs::read_link(format!("/proc/{pid}/exe")).ok()?.starts_with(&old).then_some(pid)
  };
  let start = std::time::Instant::now();
  while let Some(pid) = holder() {
    if start.elapsed().as_secs() >= 15 {
      log!("L'ancienne version ne se ferme pas : arrêt forcé");
      unsafe { libc::kill(pid, libc::SIGKILL) };
      std::thread::sleep(std::time::Duration::from_millis(500));
      break;
    }
    std::thread::sleep(std::time::Duration::from_millis(100));
  }
  if start.elapsed().as_millis() >= 100 {
    log!("Ancienne version fermée après {} ms", start.elapsed().as_millis());
  }
}

#[cfg(target_os = "linux")]
fn install(app: &tauri::AppHandle<crate::Runtime>, package: Vec<u8>) -> Res<()> {
  use std::os::unix::process::CommandExt;
  let dir = own_dir().ok_or("this install is managed by a package manager")?;
  swap_dir(&dir, &package)?;
  // Sinon la nouvelle instance hérite des connexions et ports de celle-ci (démarrage bloqué ~25 s).
  crate::util::helpers::mark_fds_cloexec();
  // Relance par le chemin (l'exécutable en cours est désormais dans `.old`), une fois l'instance
  // actuelle fermée : une seule instance peut tourner.
  std::process::Command::new("sh")
    .args(["-c", "sleep 2; exec \"$0\""])
    .arg(dir.join("dionysos-glass"))
    .env_remove("DORION_CEF_ARG_REEXEC")
    .process_group(0)
    .spawn()?;
  app.exit(0);
  Ok(())
}

#[cfg(target_os = "windows")]
fn install(app: &tauri::AppHandle<crate::Runtime>, package: Vec<u8>) -> Res<()> {
  // Dossier neuf : un installeur lancé depuis %TEMP% chargerait une DLL qu'un autre programme y a posée.
  let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
  let dir = std::env::temp_dir().join(format!("dionysos-glass-{stamp}"));
  std::fs::create_dir(&dir)?;
  let setup: PathBuf = dir.join(ASSET);
  std::fs::write(&setup, package)?;
  // Installeur NSIS de Tauri : /P = barre de progression seule, /R = relance l'appli à la fin.
  std::process::Command::new(&setup).args(["/P", "/R", "/UPDATE"]).spawn()?;
  app.exit(0);
  Ok(())
}

#[cfg(target_os = "macos")]
fn install(_app: &tauri::AppHandle<crate::Runtime>, _package: Vec<u8>) -> Res<()> {
  Ok(open::that(PAGE)?)
}

async fn update(app: &tauri::AppHandle<crate::Runtime>) -> Res<()> {
  if !can_update() {
    return Err("this install is managed by a package manager".into());
  }
  let Some(release) = latest().await? else { return Ok(()) };
  log!("Mise à jour vers {}…", release.tag);
  if from_deb() {
    return Ok(open::that(PAGE)?);
  }
  let package = if cfg!(target_os = "macos") { vec![] } else { verified_package(&release).await? };
  install(app, package)
}

/// `to_update` vient de la fenêtre de Dorion ; seule notre version peut être installée.
#[tauri::command]
pub async fn do_update(app: tauri::AppHandle<crate::Runtime>, to_update: Vec<String>) -> Result<(), String> {
  // La fenêtre de Dorion et la page de réglages peuvent la demander toutes les deux : une seule à la fois.
  static RUNNING: AtomicBool = AtomicBool::new(false);
  if to_update.is_empty() || RUNNING.swap(true, Ordering::SeqCst) {
    return Ok(());
  }
  let result = update(&app).await;
  RUNNING.store(false, Ordering::SeqCst);
  result.map_err(|e| {
    log!("Mise à jour impossible : {e}");
    // L'appli en place marche toujours : on propose la page de téléchargement.
    let _ = open::that(PAGE);
    e.to_string()
  })
}

/// Pour la page de réglages : « available », « none » ou « managed » (gestionnaire de paquets).
#[tauri::command]
pub async fn glass_update_status() -> Result<&'static str, String> {
  if !can_update() {
    return Ok("managed");
  }
  match latest().await {
    Ok(Some(_)) => Ok("available"),
    Ok(None) => Ok("none"),
    Err(e) => {
      log!("Recherche de mise à jour impossible : {e}");
      Err(e.to_string())
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn versions() {
    assert_eq!(parse_version("glass-7.1.0"), Some((7, 1, 0, 1)));
    assert_eq!(parse_version("7.1.0-r12\n"), Some((7, 1, 0, 12)));
    assert!(is_newer("glass-7.1.0-r10", "7.1.0-r9"));
    assert!(is_newer("glass-7.2.0", "7.1.0-r9"));
    assert!(!is_newer("glass-7.1.0-r4", "7.1.0-r5"));
    assert!(!is_newer("glass-7.1.0-r5", "7.1.0-r5"));
    assert!(!is_newer("v9.0.0", "7.1.0"));
    assert!(parse_version(VERSION).is_some());
  }

  #[test]
  fn checksums() {
    let sum = "a".repeat(64);
    let sums = format!("{sum}  other.dmg\n{}  wanted.tar.gz\n", "b".repeat(64));
    assert_eq!(expected_sum(&sums, "wanted.tar.gz"), Some("b".repeat(64).as_str()));
    assert_eq!(expected_sum(&sums, "wanted"), None);
    assert_eq!(expected_sum("abc  wanted.tar.gz", "wanted.tar.gz"), None);
  }

  #[cfg(target_os = "linux")]
  #[test]
  fn a_bad_package_leaves_the_app_in_place() {
    let base = std::env::temp_dir().join(format!("dg-test-{}", std::process::id()));
    let dir = base.join("dionysos-glass");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("dionysos-glass"), "old").unwrap();
    assert!(swap_dir(&dir, b"not an archive").is_err());
    assert_eq!(std::fs::read_to_string(dir.join("dionysos-glass")).unwrap(), "old");
    assert!(!dir.with_extension("update").exists());
    std::fs::remove_dir_all(base).unwrap();
  }
}
