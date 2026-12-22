use include_flate::flate;

flate!(static EXTRA_CSS: str from "./html/extra.css");

#[tauri::command]
pub fn get_extra_css() -> String {
  EXTRA_CSS.to_string()
}
