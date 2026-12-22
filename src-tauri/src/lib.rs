//! Arranque del panel Tauri.

pub mod cli;
mod commands;
mod docker;
pub mod error;
mod state;
mod tray;
pub mod util;

use serde::Serialize;
use state::AppState;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};

/// Datos reales del binario, expuestos al frontend.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    name: &'static str,
    version: &'static str,
    tauri_version: &'static str,
}

/// Argumentos con los que se lanzó una segunda instancia.
#[derive(Clone, Serialize)]
struct SingleInstancePayload {
    args: Vec<String>,
    cwd: String,
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "Docker Cinnamon",
        version: env!("CARGO_PKG_VERSION"),
        tauri_version: tauri::VERSION,
    }
}

/// Salida explícita cuando la ventana no tiene bandeja que la mantenga viva.
#[tauri::command]
fn app_quit(app: AppHandle) {
    app.state::<tray::TrayState>().request_quit();
    app.exit(0);
}

pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            tray::show_main(app);
            let _ = app.emit("single-instance", SingleInstancePayload { args, cwd });
        }))
        .manage(AppState::new())
        .manage(tray::TrayState::new())
        .setup(|app| {
            if let Err(error) = tray::init(app.handle()) {
                eprintln!("no se pudo crear la bandeja del sistema: {error}");
            }
            commands::streams::spawn_events(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            let WindowEvent::CloseRequested { api, .. } = event else {
                return;
            };
            let tray = window.state::<tray::TrayState>();
            if tray.quit_requested() || !tray.is_available() {
                return;
            }
            api.prevent_close();
            let _ = window.hide();
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            app_quit,
            commands::daemon::daemon_status,
            commands::daemon::daemon_retry,
            commands::daemon::docker_info,
            commands::engine::engine_start,
            commands::engine::engine_stop,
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
            commands::networks::networks_list,
            commands::networks::network_inspect,
            commands::networks::network_create,
            commands::networks::network_remove,
            commands::networks::networks_prune,
            commands::networks::network_connect,
            commands::networks::network_disconnect,
            commands::system::system_df,
            commands::system::system_prune,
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
            commands::streams::export_container_logs,
            commands::streams::streams_stop_all,
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("error al arrancar el panel de Docker: {error}");
        std::process::exit(1);
    }
}
