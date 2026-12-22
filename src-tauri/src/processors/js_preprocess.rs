use crate::log;
use crate::util::http::page_get;

pub async fn localize_js(url: String) -> String {
  if url.is_empty() {
    return String::new();
  }

  let Some(request) = page_get(&url) else {
    log!("Refused (private network or invalid address): {}", &url);
    return String::new();
  };

  let response = match request.send().await {
    Ok(r) => r,
    Err(e) => {
      log!("Request failed: {}", e);
      log!("URL: {}", &url);

      return String::new();
    }
  };

  response.text().await.unwrap_or(String::new())
}

#[tauri::command]
pub async fn localize_all_js(urls: Vec<String>) -> Vec<String> {
  let mut localized: Vec<String> = vec![];

  for url in urls {
    localized.push(localize_js(url).await)
  }

  localized
}

pub fn eval_js_imports(window: &tauri::WebviewWindow<crate::Runtime>, scripts: Vec<String>) {
  for script in scripts {
    match window.eval(script.as_str()) {
      Ok(r) => r,
      Err(e) => log(format!("Error evaluating import: {e}")),
    };
  }
}
