//! Dionysos Glass (Linux) : le son du PC dans un partage d'écran, sans la voix des autres.
//!
//! Chromium sait capturer la sortie son entière, mais ignore `restrictOwnAudio` sous Linux (mesuré) :
//! ceux qui regardent s'entendraient en écho. On crée donc, le temps du partage, un mélangeur PipeWire
//! (`pw-loopback`) qui se présente comme une entrée son, et on y relie toutes les applis qui jouent du
//! son, sauf celle-ci. Elles gardent leur sortie habituelle : rien ne change pour l'utilisateur.
//! Tout disparaît avec le processus `pw-loopback`, même si l'appli plante.

use std::{
  collections::HashSet,
  os::unix::process::CommandExt,
  process::{Child, Command, Stdio},
  sync::{
    Mutex,
    atomic::{AtomicU32, Ordering},
  },
  time::Duration,
};

use serde_json::Value;

use crate::log;

const SINK: &str = "dionysos-glass-mix";
/// Nom de l'entrée vue par la page (`injection/shared/display_media.ts` la cherche).
const SOURCE_LABEL: &str = "Dionysos Glass (PC sound)";

const SOURCE: &str = "dionysos-glass-share";
const ROUND: Duration = Duration::from_millis(700);
/// Tours sans personne à l'écoute avant d'arrêter le mélangeur (page rechargée, plantée…), soit 10 s.
const IDLE_ROUNDS: u32 = 15;

struct Share {
  id: u32,
  mixer: Child,
}

static SHARE: Mutex<Option<Share>> = Mutex::new(None);
static LAST_ID: AtomicU32 = AtomicU32::new(0);

fn props(node: &Value) -> Option<&Value> {
  node.pointer("/info/props")
}

fn text<'a>(props: &'a Value, key: &str) -> &'a str {
  props.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// Numéros écrits tantôt en nombre, tantôt en texte selon les versions de PipeWire.
fn number(props: &Value, key: &str) -> Option<u64> {
  let v = props.get(key)?;
  v.as_u64().or_else(|| v.as_str()?.parse().ok())
}

/// Un flux son de cette appli : reconnu par ses processus, son nom étant « Chromium » comme d'autres.
fn is_ours(props: &Value, ours: &HashSet<u64>) -> bool {
  number(props, "application.process.id").is_some_and(|pid| ours.contains(&pid))
    || text(props, "application.process.binary") == "dionysos-glass"
}

/// Liaisons à poser : (port de sortie d'une appli, port d'entrée du mélangeur).
fn missing_links(dump: &[Value], ours: &HashSet<u64>) -> Vec<(u64, u64)> {
  let of_type = |kind: &'static str| dump.iter().filter(move |o| o["type"] == kind);
  let nodes = || of_type("PipeWire:Interface:Node").filter_map(|n| Some((n["id"].as_u64()?, props(n)?)));
  let Some(mixer) = nodes().find(|(_, p)| text(p, "node.name") == SINK).map(|(id, _)| id) else {
    return vec![];
  };
  let apps: HashSet<u64> = nodes()
    .filter(|(_, p)| text(p, "media.class") == "Stream/Output/Audio" && !is_ours(p, ours))
    // La sortie du mélangeur lui-même, s'il était pris pour une appli, ferait une boucle.
    .filter(|(_, p)| !text(p, "node.name").starts_with("dionysos-glass"))
    .map(|(id, _)| id)
    .collect();
  let ports = |wanted: &dyn Fn(u64) -> bool, direction: &str| -> Vec<(u64, u64, String)> {
    of_type("PipeWire:Interface:Port")
      .filter_map(|o| {
        let p = props(o)?;
        let node = number(p, "node.id")?;
        let monitor = text(p, "port.monitor") == "true" || p["port.monitor"] == true;
        (wanted(node) && text(p, "port.direction") == direction && !monitor)
          .then(|| Some((o["id"].as_u64()?, node, text(p, "audio.channel").to_string())))?
      })
      .collect()
  };
  let inputs = ports(&|n| n == mixer, "in");
  let existing: HashSet<(u64, u64)> = of_type("PipeWire:Interface:Link")
    .filter_map(|l| Some((l.pointer("/info/output-port-id")?.as_u64()?, l.pointer("/info/input-port-id")?.as_u64()?)))
    .collect();

  let mut links = vec![];
  for (port, _, channel) in ports(&|n| apps.contains(&n), "out") {
    // Gauche et droite vont chacune de leur côté ; un son mono (ou un canal arrière) va des deux.
    let side = |c: &str| match c {
      "FL" | "SL" | "RL" => Some("FL"),
      "FR" | "SR" | "RR" => Some("FR"),
      _ => None,
    };
    for (input, _, input_channel) in &inputs {
      if side(&channel).is_none_or(|s| s == input_channel) && !existing.contains(&(port, *input)) {
        links.push((port, *input));
      }
    }
  }
  links
}

fn dump() -> Option<Vec<Value>> {
  let out = Command::new("pw-dump").stderr(Stdio::null()).output().ok()?;
  serde_json::from_slice(&out.stdout).ok()
}

fn has_sound(dump: &[Value]) -> bool {
  dump.iter().any(|o| props(o).is_some_and(|p| text(p, "media.class").starts_with("Audio/Sink")))
}

/// Cette appli et tous ses processus (le son de Chromium sort d'un processus à part).
fn our_processes() -> HashSet<u64> {
  let parents: Vec<(u64, u64)> = std::fs::read_dir("/proc")
    .into_iter()
    .flatten()
    .flatten()
    .filter_map(|e| {
      let pid: u64 = e.file_name().to_str()?.parse().ok()?;
      let stat = std::fs::read_to_string(e.path().join("stat")).ok()?;
      // « pid (nom) état ppid … » : le nom peut contenir des parenthèses et des espaces.
      Some((pid, stat.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok()?))
    })
    .collect();
  let mut ours = HashSet::from([u64::from(std::process::id())]);
  loop {
    let before = ours.len();
    ours.extend(parents.iter().filter(|(_, parent)| ours.contains(parent)).map(|(pid, _)| *pid).collect::<Vec<_>>());
    if ours.len() == before {
      return ours;
    }
  }
}

/// Quelqu'un écoute-t-il l'entrée « son du PC » ?
fn is_listened_to(dump: &[Value]) -> bool {
  let source = dump
    .iter()
    .find(|o| o["type"] == "PipeWire:Interface:Node" && props(o).is_some_and(|p| text(p, "node.name") == SOURCE));
  source.is_some_and(|source| {
    dump.iter().any(|o| o["type"] == "PipeWire:Interface:Link" && o.pointer("/info/output-node-id") == Some(&source["id"]))
  })
}

fn is_current(id: u32) -> bool {
  SHARE.lock().unwrap().as_ref().is_some_and(|s| s.id == id)
}

/// N'arrête que le partage `id` : quand on change d'écran, l'ancien s'arrête après le début du nouveau.
fn stop(id: u32) {
  let mut share = SHARE.lock().unwrap();
  if share.as_ref().is_some_and(|s| s.id == id)
    && let Some(old) = share.take()
  {
    end(old);
    log!("Son du partage d'écran : arrêté");
  }
}

fn end(mut share: Share) {
  let _ = share.mixer.kill();
  let _ = share.mixer.wait();
}

fn start() -> Result<(u32, &'static str), String> {
  let mut command = Command::new("pw-loopback");
  command
    .args(["--channels", "2", "--channel-map", "[ FL FR ]"])
    .arg("--capture-props")
    .arg(format!(
      "{{ media.class = Audio/Sink node.name = {SINK} node.description = \"Dionysos Glass (screen share)\" node.virtual = true priority.session = 1 priority.driver = 1 }}"
    ))
    .arg("--playback-props")
    .arg(format!(
      "{{ media.class = Audio/Source node.name = {SOURCE} node.description = \"{SOURCE_LABEL}\" node.virtual = true priority.session = 1 priority.driver = 1 }}"
    ))
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());
  // Le mélangeur ne survit pas à l'appli, même si elle est tuée.
  unsafe {
    command.pre_exec(|| {
      libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
      Ok(())
    });
  }
  let mixer = command.spawn().map_err(|e| format!("pw-loopback: {e}"))?;
  let id = LAST_ID.fetch_add(1, Ordering::SeqCst) + 1;
  if let Some(old) = SHARE.lock().unwrap().replace(Share { id, mixer }) {
    end(old);
  }

  // Relie les applis présentes, puis celles qui se mettent à jouer du son pendant le partage.
  std::thread::spawn(move || {
    let mut idle = 0;
    while is_current(id) && idle < IDLE_ROUNDS {
      if let Some(dump) = dump() {
        for (output, input) in missing_links(&dump, &our_processes()) {
          let _ = Command::new("pw-link")
            .args([output.to_string(), input.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        }
        idle = if is_listened_to(&dump) { 0 } else { idle + 1 };
      }
      std::thread::sleep(ROUND);
    }
    stop(id);
  });
  log!("Son du partage d'écran : toutes les applis sauf Discord");
  Ok((id, SOURCE_LABEL))
}

/// Prépare l'entrée « son du PC » et renvoie son numéro et son nom ; erreur sans PipeWire (le partage se fait alors sans son).
#[tauri::command]
pub async fn share_audio_start() -> Result<(u32, &'static str), String> {
  tauri::async_runtime::spawn_blocking(|| {
    let Some(dump) = dump() else {
      return Err("PipeWire tools (pw-dump, pw-link, pw-loopback) not found".to_string());
    };
    // PipeWire présent pour la vidéo seulement, le son étant tenu par PulseAudio (Ubuntu 22.04) : rien à mélanger.
    if !has_sound(&dump) {
      return Err("the sound of this computer does not go through PipeWire".to_string());
    }
    if Command::new("pw-link").arg("--version").stdout(Stdio::null()).status().is_err() {
      return Err("PipeWire tools (pw-dump, pw-link, pw-loopback) not found".to_string());
    }
    start()
  })
  .await
  .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn share_audio_stop(id: u32) {
  let _ = tauri::async_runtime::spawn_blocking(move || stop(id)).await;
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  fn node(id: u64, name: &str, class: &str, pid: u64) -> Value {
    json!({"id": id, "type": "PipeWire:Interface:Node", "info": {"props":
      {"node.name": name, "media.class": class, "application.process.id": pid.to_string()}}})
  }

  fn port(id: u64, node: u64, direction: &str, channel: &str) -> Value {
    json!({"id": id, "type": "PipeWire:Interface:Port", "info": {"props":
      {"node.id": node, "port.direction": direction, "audio.channel": channel}}})
  }

  #[test]
  fn every_app_but_ours_goes_to_the_mixer() {
    let dump = vec![
      node(1, SINK, "Audio/Sink", 10),
      port(11, 1, "in", "FL"),
      port(12, 1, "in", "FR"),
      node(2, "game", "Stream/Output/Audio", 200),
      port(21, 2, "out", "FL"),
      port(22, 2, "out", "FR"),
      node(3, "Chromium", "Stream/Output/Audio", 300), // Discord
      port(31, 3, "out", "FL"),
      node(4, "old-game", "Stream/Output/Audio", 400), // mono
      port(41, 4, "out", "MONO"),
      node(5, "microphone", "Stream/Input/Audio", 500),
      port(51, 5, "in", "MONO"),
      json!({"id": 90, "type": "PipeWire:Interface:Link", "info": {"output-port-id": 21, "input-port-id": 11}}),
    ];
    let links = missing_links(&dump, &HashSet::from([300]));
    assert_eq!(links, vec![(22, 12), (41, 11), (41, 12)]);
    assert!(missing_links(&dump[3..], &HashSet::new()).is_empty(), "no mixer, no link");
    assert!(has_sound(&dump) && !has_sound(&dump[3..]));
  }

  #[test]
  fn someone_must_listen() {
    let mut dump = vec![node(7, SOURCE, "Audio/Source", 10)];
    assert!(!is_listened_to(&dump));
    dump.push(json!({"id": 91, "type": "PipeWire:Interface:Link", "info": {"output-node-id": 7, "input-node-id": 3}}));
    assert!(is_listened_to(&dump));
  }

  #[test]
  fn our_own_process_is_known() {
    assert!(our_processes().contains(&u64::from(std::process::id())));
  }
}
