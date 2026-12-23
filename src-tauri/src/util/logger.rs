use chrono::Local;
use std::fmt::Display;
use std::fs::{self, File};
use std::io::Write;
use std::sync::Mutex;

static LOG_FILE: Mutex<Option<File>> = Mutex::new(None);

pub fn init(with_file: bool) {
  if with_file {
    let path = crate::util::paths::log_file_path();

    fs::create_dir_all(path.parent().unwrap_or(&path)).unwrap_or_default();

    // Vidé puis écrit en ajout : pendant une mise à jour, l'ancienne instance y écrit encore un instant.
    File::create(&path).unwrap();
    let file = File::options().append(true).open(path).unwrap();

    *LOG_FILE.lock().unwrap() = Some(file);
  }
}

pub fn log(s: impl AsRef<str> + Display) {
  println!("[{}] {}", Local::now().format("%Y-%m-%d %H:%M:%S"), s);

  let mut file = LOG_FILE.lock().unwrap();

  if let Some(file) = &mut *file {
    writeln!(file, "[{}] {}", Local::now().format("%Y-%m-%d %H:%M:%S"), s).unwrap_or_default();
  }
}

#[macro_export]
macro_rules! log {
  ($($arg:tt)*) => {
    $crate::log(format!($($arg)*))
  };
}
