//! Arranque del panel Tauri.

pub mod cli;
mod commands;
mod docker;
pub mod error;
mod state;
pub mod util;

use serde::Serialize;
use state::AppState;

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
        .manage(AppState::new())
        .setup(|app| {
            commands::streams::spawn_events(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            commands::daemon::daemon_status,
            commands::daemon::daemon_retry,
            commands::daemon::docker_info,
            commands::containers::containers_list,
            commands::containers::container_inspect,
            commands::containers::container_start,
            commands::containers::container_stop,
            commands::containers::container_restart,
            commands::containers::container_pause,
            commands::containers::container_unpause,
            commands::containers::container_remove,
            commands::containers::containers_action,
            commands::containers::containers_remove,
            commands::containers::container_create,
            commands::images::images_list,
            commands::images::image_inspect,
            commands::images::image_history,
            commands::images::image_remove,
            commands::images::images_prune,
            commands::images::image_usage,
            commands::volumes::volumes_list,
            commands::volumes::volume_inspect,
            commands::volumes::volume_create,
            commands::volumes::volume_remove,
            commands::volumes::volumes_prune,
            commands::volumes::volume_usage,
            commands::streams::logs_start,
            commands::streams::logs_stop,
            commands::streams::stats_start,
            commands::streams::stats_stop,
            commands::streams::terminal_open,
            commands::streams::terminal_input,
            commands::streams::terminal_resize,
            commands::streams::terminal_close,
            commands::streams::image_pull,
            commands::streams::image_pull_cancel,
            commands::streams::streams_stop_all,
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("error al arrancar el panel de Docker: {error}");
        std::process::exit(1);
    }
}
