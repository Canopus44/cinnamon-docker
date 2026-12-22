//! Comandos Tauri de uso de disco y limpieza global.

use crate::docker::system::{self, SystemDiskUsageDto, SystemPruneRequest, SystemPruneResultDto};
use crate::error::AppError;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn system_df(state: State<'_, AppState>) -> Result<SystemDiskUsageDto, AppError> {
    let client = state.client().await?;
    system::disk_usage(&client).await
}

#[tauri::command]
pub async fn system_prune(
    state: State<'_, AppState>,
    request: SystemPruneRequest,
) -> Result<SystemPruneResultDto, AppError> {
    let client = state.client().await?;
    system::prune(&client, request).await
}
