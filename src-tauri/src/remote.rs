//! Dionysos Glass : télécommande des appels, pour les raccourcis clavier du bureau et les widgets de barre.
//!
//! `dionysos-glass --call toggle-mute` parle à l'appli déjà ouverte par une prise locale, réservée à
//! l'utilisateur ; `--call status` affiche l'état de l'appel, `--call follow` une ligne à chaque changement.
//! La page (plugin DionysosGlass) exécute l'action et envoie l'état.

use std::{
  io::{BufRead, BufReader, Read, Write},
  os::unix::{
    fs::PermissionsExt,
    net::{UnixListener, UnixStream},
  },
  path::PathBuf,
  sync::Mutex,
  time::Duration,
};

use tauri::Manager;

use crate::{log, util::paths::get_config_dir};

/// Actions transmises à la page ; rien d'autre n'y entre.
const ACTIONS: [&str; 6] = ["toggle-mute", "mute", "unmute", "toggle-deafen", "toggle-camera", "leave"];
const NO_CALL: &str = r#"{"channel":null}"#;
/// L'état envoyé par la page tient en une ligne courte.
const STATE_MAX: usize = 4096;

static STATE: Mutex<String> = Mutex::new(String::new());
static FOLLOWERS: Mutex<Vec<UnixStream>> = Mutex::new(Vec::new());

fn socket_path() -> PathBuf {
  std::env::var_os("XDG_RUNTIME_DIR").map_or_else(get_config_dir, PathBuf::from).join("dionysos-glass.sock")
}

/// Côté commande : envoie `action` à l'appli ouverte et recopie sa réponse.
pub fn send(action: &str) -> Result<(), String> {
  if !ACTIONS.contains(&action) && !["status", "follow"].contains(&action) {
    return Err(format!("Unknown action \"{action}\". Use one of: {}, status, follow", ACTIONS.join(", ")));
  }
  let mut stream = UnixStream::connect(socket_path()).map_err(|_| "Dionysos Glass is not running".to_string())?;
  writeln!(stream, "{action}").map_err(|e| e.to_string())?;
  for line in BufReader::new(stream).lines() {
    let line = line.map_err(|e| e.to_string())?;
    // La sortie fermée (widget arrêté) met fin au suivi.
    if writeln!(std::io::stdout(), "{line}").is_err() {
      break;
    }
  }
  Ok(())
}

fn state() -> String {
  let state = STATE.lock().unwrap();
  if state.is_empty() { NO_CALL.to_string() } else { state.clone() }
}

fn answer(mut stream: UnixStream, app: &tauri::AppHandle<crate::Runtime>) {
  let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
  let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
  let mut action = String::new();
  if BufReader::new((&stream).take(64)).read_line(&mut action).is_err() {
    return;
  }
  match action.trim() {
    "status" => drop(writeln!(stream, "{}", state())),
    "follow" => {
      if writeln!(stream, "{}", state()).is_ok() {
        FOLLOWERS.lock().unwrap().push(stream);
      }
    }
    action if ACTIONS.contains(&action) => {
      if let Some(win) = app.get_webview_window("main") {
        let _ = win.eval(format!("window.__DIONYSOS_CALL__?.('{action}')"));
      }
    }
    _ => {}
  }
}

/// Ouvre la prise. L'appli étant seule (instance unique), une prise restée là vient d'un arrêt brutal.
pub fn listen(app: tauri::AppHandle<crate::Runtime>) {
  let path = socket_path();
  if UnixStream::connect(&path).is_ok() {
    return log!("Télécommande : déjà tenue par une autre instance");
  }
  let _ = std::fs::remove_file(&path);
  let listener = match UnixListener::bind(&path) {
    Ok(l) => l,
    Err(e) => return log!("Télécommande indisponible : {e}"),
  };
  let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
  std::thread::spawn(move || {
    for stream in listener.incoming().flatten() {
      answer(stream, &app);
    }
  });
}

/// État de l'appel, envoyé par la page à chaque changement : une ligne JSON.
#[tauri::command]
pub fn glass_call_state(state: serde_json::Value) {
  let line = state.to_string();
  if line.len() > STATE_MAX {
    return;
  }
  let mut current = STATE.lock().unwrap();
  if *current == line {
    return;
  }
  FOLLOWERS.lock().unwrap().retain_mut(|f| writeln!(f, "{line}").is_ok());
  *current = line;
}
