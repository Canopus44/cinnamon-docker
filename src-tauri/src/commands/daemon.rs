//! Comandos Tauri de daemon y sistema.

use crate::docker::system::{self, DaemonStatus};
use crate::error::AppError;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn daemon_status(state: State<'_, AppState>) -> Result<DaemonStatus, AppError> {
    let status = match state.client_or_connect().await {
        Ok(client) => system::daemon_status(&client).await,
        Err(error) => system::failure_status(error),
    };
    Ok(status)
}

#[tauri::command]
pub async fn daemon_retry(state: State<'_, AppState>) -> Result<DaemonStatus, AppError> {
    let status = match state.reconnect().await {
        Ok(client) => system::daemon_status(&client).await,
        Err(error) => system::failure_status(error),
    };
    Ok(status)
}

#[tauri::command]
pub async fn docker_info(state: State<'_, AppState>) -> Result<serde_json::Value, AppError> {
    let client = state.client_or_connect().await?;
    system::info(&client).await
}
