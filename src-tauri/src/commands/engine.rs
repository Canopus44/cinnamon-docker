//! Comandos Tauri para gestionar el motor de Docker.

use crate::docker::engine::{self, EngineOp};
use crate::docker::system::DaemonStatus;
use crate::error::AppError;
use crate::state::AppState;
use crate::tray;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn engine_start(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DaemonStatus, AppError> {
    run(&app, &state, EngineOp::Start).await
}

#[tauri::command]
pub async fn engine_stop(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DaemonStatus, AppError> {
    run(&app, &state, EngineOp::Stop).await
}

/// Compartido por la interfaz y la bandeja: ejecuta y sincroniza el menú.
pub async fn run(
    app: &AppHandle,
    state: &AppState,
    op: EngineOp,
) -> Result<DaemonStatus, AppError> {
    let status = engine::run(state, op).await?;
    tray::set_engine_running(app, status.state == "running");
    Ok(status)
}
