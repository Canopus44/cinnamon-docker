//! Arranque del panel Tauri.

use serde::Serialize;

/// Datos reales del binario, expuestos al frontend.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    name: &'static str,
    version: &'static str,
    tauri_version: &'static str,
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "Docker Cinnamon",
        version: env!("CARGO_PKG_VERSION"),
        tauri_version: tauri::VERSION,
    }
}

pub fn run() {
    let result = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("error al arrancar Docker Cinnamon: {error}");
        std::process::exit(1);
    }
}
