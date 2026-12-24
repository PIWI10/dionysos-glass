//! Mises à jour de Dionysos Glass : ce sont NOS versions (étiquettes `glass-…`), jamais celles de
//! Dorion, qui remplaceraient ce fork.
//!
//! - `update_check` compare la version de l'appli à la dernière publiée sur GitHub. Rien n'est
//!   téléchargé sans accord : la fenêtre « mise à jour disponible » appelle `do_update` sur « oui »
//!   (ou toute seule si l'utilisateur a activé la mise à jour automatique dans les réglages).
//! - `do_update` télécharge le paquet de ce système, vérifie sa somme SHA-256, puis :
//!   Linux, remplace le dossier de l'appli et relance ; Windows, lance l'installeur ; macOS, remplace
//!   l'appli par celle du .dmg et relance. L'adresse est fixe : la page ne peut pas en fournir une autre.
//! - `glass_rollback` réinstalle de la même façon la version publiée juste avant celle-ci, et l'alerte
//!   de mise à jour ne propose plus la version quittée.
//! - Paquet .deb : il n'y a pas de dépôt apt, l'alerte ouvre donc la page de la version. Autres
//!   paquets (AUR…) et dossiers de compilation : rien, le gestionnaire de paquets s'en charge.

#[cfg(target_os = "linux")]
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};

use crate::{
  config::{get_config, set_config},
  log,
  util::{http::update_client, paths::get_config_dir},
};

const FEED: &str = "https://api.github.com/repos/PIWI10/dionysos-glass/releases/latest";
const FEED_ALL: &str = "https://api.github.com/repos/PIWI10/dionysos-glass/releases?per_page=30";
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

async fn feed(url: &str) -> Res<serde_json::Value> {
  let text = client()
    .get(url)
    .header("User-Agent", "dionysos-glass")
    .send()
    .await?
    .error_for_status()?
    .text()
    .await?;
  Ok(serde_json::from_str(&text)?)
}

/// Version publiée, si elle a un paquet pour ce système et sa somme.
fn release_from(json: &serde_json::Value) -> Option<Release> {
  let url = |name: &str| {
    json["assets"].as_array()?.iter().find(|a| a["name"] == name)?["browser_download_url"].as_str().map(String::from)
  };
  Some(Release { tag: json["tag_name"].as_str()?.to_string(), asset_url: url(ASSET)?, sums_url: url("SHA256SUMS")? })
}

async fn latest() -> Res<Option<Release>> {
  let json = feed(&test_feed().unwrap_or_else(|| FEED.into())).await?;
  Ok(release_from(&json).filter(|r| is_newer(&r.tag, VERSION)))
}

/// La plus récente des versions plus anciennes que `current`.
fn previous_in(releases: &serde_json::Value, current: &str) -> Option<Release> {
  releases
    .as_array()?
    .iter()
    .filter(|r| r["draft"] != true && r["prerelease"] != true)
    .filter_map(release_from)
    .filter(|r| is_newer(current, &r.tag))
    .max_by_key(|r| parse_version(&r.tag))
}

async fn previous() -> Res<Option<Release>> {
  let url = std::env::var("DIONYSOS_UPDATE_FEED_ALL").unwrap_or_else(|_| FEED_ALL.into());
  Ok(previous_in(&feed(&url).await?, VERSION))
}

/// Version quittée par un retour en arrière : l'alerte automatique ne la repropose pas.
fn skipped_path() -> PathBuf {
  get_config_dir().join("skipped-version")
}

/// Au démarrage : la version quittée est de nouveau en place, donc réinstallée exprès. On oublie le retour
/// en arrière et l'alerte se rallume.
pub fn forget_rollback() {
  if is_skipped(VERSION) {
    let _ = std::fs::remove_file(skipped_path());
    let mut config = get_config();
    config.update_notify = Some(true);
    set_config(config);
  }
}

fn is_skipped(tag: &str) -> bool {
  std::fs::read_to_string(skipped_path()).is_ok_and(|s| parse_version(&s).is_some() && parse_version(&s) == parse_version(tag))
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
    Ok(Some(r)) if is_skipped(&r.tag) => {
      log!("{} non proposée : quittée par un retour en arrière", r.tag);
      vec![]
    }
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

/// L'appli en place (`….app`), si elle peut être remplacée : ni ouverte depuis le .dmg, ni déplacée par
/// macOS dans un dossier provisoire en lecture seule (appli jamais rangée après son téléchargement).
#[cfg(target_os = "macos")]
fn own_bundle() -> Option<PathBuf> {
  let exe = std::env::current_exe().ok()?;
  let bundle = exe.ancestors().find(|p| p.extension().is_some_and(|e| e == "app"))?.to_path_buf();
  let movable = !bundle.starts_with("/Volumes") && !bundle.to_string_lossy().contains("/AppTranslocation/");
  let probe = bundle.parent()?.join(format!(".dionysos-glass-{}", std::process::id()));
  let writable = std::fs::create_dir(&probe).and_then(|()| std::fs::remove_dir(&probe)).is_ok();
  (movable && writable).then_some(bundle)
}

#[cfg(target_os = "macos")]
fn run(program: &str, args: &[&std::ffi::OsStr]) -> Res<()> {
  let out = std::process::Command::new(program).args(args).output()?;
  if out.status.success() {
    return Ok(());
  }
  Err(format!("{program}: {}", String::from_utf8_lossy(&out.stderr).trim()).into())
}

/// Sort l'appli du .dmg, vérifie sa signature, prend la place de l'ancienne et relance. L'ancienne est
/// remise si quelque chose échoue.
#[cfg(target_os = "macos")]
fn install(app: &tauri::AppHandle<crate::Runtime>, package: Vec<u8>) -> Res<()> {
  use std::{fs, os::unix::process::CommandExt};
  let bundle = own_bundle().ok_or("move Dionysos Glass to the Applications folder first")?;
  let parent = bundle.parent().ok_or("no folder")?;
  // À côté de l'appli : un renommage n'est instantané que sur le même disque.
  let work = parent.join(format!(".dionysos-glass-update-{}", std::process::id()));
  fs::create_dir(&work)?;
  let (image, mount, new, old) = (work.join(ASSET), work.join("mnt"), work.join("new.app"), work.join("old.app"));
  let result = (|| -> Res<()> {
    fs::write(&image, package)?;
    fs::create_dir(&mount)?;
    run("hdiutil", &["attach".as_ref(), "-nobrowse".as_ref(), "-readonly".as_ref(), "-mountpoint".as_ref(), mount.as_ref(), image.as_ref()])?;
    let copied = fs::read_dir(&mount)?
      .flatten()
      .map(|e| e.path())
      .find(|p| p.extension().is_some_and(|e| e == "app"))
      .ok_or_else(|| "no app in the package".into())
      .and_then(|source| run("ditto", &[source.as_ref(), new.as_ref()]));
    let _ = run("hdiutil", &["detach".as_ref(), "-force".as_ref(), mount.as_ref()]);
    copied?;
    run("codesign", &["--verify".as_ref(), "--deep".as_ref(), "--strict".as_ref(), new.as_ref()])?;
    fs::rename(&bundle, &old)?;
    if let Err(e) = fs::rename(&new, &bundle) {
      fs::rename(&old, &bundle)?;
      return Err(e.into());
    }
    Ok(())
  })();
  if let Err(e) = result {
    let _ = fs::remove_dir_all(&work);
    return Err(e);
  }
  std::process::Command::new("sh")
    .args(["-c", "sleep 2; rm -rf \"$1\"; open \"$0\""])
    .arg(&bundle)
    .arg(&work)
    .process_group(0)
    .spawn()?;
  app.exit(0);
  Ok(())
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
  // Demandée exprès : un retour en arrière passé ne compte plus.
  let _ = std::fs::remove_file(skipped_path());
  install(app, verified_package(&release).await?)
}

/// La fenêtre de Dorion et la page de réglages peuvent demander une installation toutes les deux : une seule à la fois.
static RUNNING: AtomicBool = AtomicBool::new(false);

/// Retour en arrière possible ici ? Pas encore essayé sous Windows, donc pas proposé.
fn can_rollback() -> bool {
  can_update() && !from_deb() && !cfg!(target_os = "windows")
}

/// Version précédente, pour la page de réglages ; rien si cette installation ne peut pas se remplacer.
#[tauri::command]
pub async fn glass_previous_version() -> Option<String> {
  if !can_rollback() {
    return None;
  }
  let release = previous().await.inspect_err(|e| log!("Version précédente inconnue : {e}")).ok()??;
  Some(release.tag.trim_start_matches("glass-").to_string())
}

/// Réinstalle la version publiée juste avant celle-ci.
#[tauri::command]
pub async fn glass_rollback(app: tauri::AppHandle<crate::Runtime>) -> Result<(), String> {
  if !can_rollback() {
    return Err("this install is managed by a package manager".into());
  }
  if RUNNING.swap(true, Ordering::SeqCst) {
    return Ok(());
  }
  let result = async {
    let release = previous().await?.ok_or("no earlier version")?;
    log!("Retour à {}…", release.tag);
    let package = verified_package(&release).await?;
    std::fs::write(skipped_path(), VERSION.trim())?;
    let mut config = get_config();
    config.autoupdate = Some(false);
    // Les versions d'avant 2026.12 ne connaissent pas ce fichier : elles reproposeraient celle-ci à chaque lancement.
    if parse_version(&release.tag) < Some((2026, 12, 0, 1)) {
      config.update_notify = Some(false);
    }
    set_config(config);
    install(&app, package)
  }
  .await;
  RUNNING.store(false, Ordering::SeqCst);
  result.map_err(|e: Box<dyn std::error::Error + Send + Sync>| {
    log!("Retour en arrière impossible : {e}");
    let _ = std::fs::remove_file(skipped_path());
    e.to_string()
  })
}

/// `to_update` vient de la fenêtre de Dorion ; seule notre version peut être installée.
#[tauri::command]
pub async fn do_update(app: tauri::AppHandle<crate::Runtime>, to_update: Vec<String>) -> Result<(), String> {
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
  fn the_previous_version_is_the_newest_older_one() {
    let release = |tag: &str, draft: bool| {
      let asset = |name: &str| serde_json::json!({"name": name, "browser_download_url": format!("https://x/{tag}/{name}")});
      serde_json::json!({"tag_name": tag, "draft": draft, "prerelease": false, "assets": [asset(ASSET), asset("SHA256SUMS")]})
    };
    let mut no_package = release("glass-7.1.0-r8", false);
    no_package["assets"] = serde_json::json!([]);
    let all = serde_json::json!([
      release("glass-7.1.0-r10", false), release("glass-7.1.0-r9", false), no_package, release("glass-7.1.0-r7", true),
      release("glass-7.1.0-r2", false), release("glass-7.1.0-r6", false), {"tag_name": "nightly", "assets": []},
    ]);
    assert_eq!(previous_in(&all, "7.1.0-r9").unwrap().tag, "glass-7.1.0-r6");
    assert_eq!(previous_in(&all, "2027.1.0").unwrap().tag, "glass-7.1.0-r10");
    assert!(previous_in(&all, "7.1.0-r2").is_none());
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
