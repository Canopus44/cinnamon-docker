//! Comandos Tauri de volúmenes.

use crate::docker::volumes::{self, VolumeDto};
use crate::docker::PruneResultDto;
use crate::error::AppError;
use crate::state::AppState;
use std::collections::HashMap;
use tauri::State;

#[tauri::command]
pub async fn volumes_list(state: State<'_, AppState>) -> Result<Vec<VolumeDto>, AppError> {
    let client = state.client().await?;
    volumes::list(&client).await
}

#[tauri::command]
pub async fn volume_inspect(
    state: State<'_, AppState>,
    name: String,
) -> Result<serde_json::Value, AppError> {
    let client = state.client().await?;
    volumes::inspect(&client, &name).await
}

#[tauri::command]
pub async fn volume_create(
    state: State<'_, AppState>,
    name: Option<String>,
    driver: Option<String>,
    labels: HashMap<String, String>,
) -> Result<VolumeDto, AppError> {
    let client = state.client().await?;
    volumes::create(&client, name, driver, labels).await
}

#[tauri::command]
pub async fn volume_remove(
    state: State<'_, AppState>,
    name: String,
    force: bool,
) -> Result<(), AppError> {
    let client = state.client().await?;
    volumes::remove(&client, &name, force).await
}

#[tauri::command]
pub async fn volumes_prune(state: State<'_, AppState>) -> Result<PruneResultDto, AppError> {
    let client = state.client().await?;
    volumes::prune(&client).await
}

#[tauri::command]
pub async fn volume_usage(
    state: State<'_, AppState>,
    name: String,
) -> Result<Vec<String>, AppError> {
    let client = state.client().await?;
    volumes::usage(&client, &name).await
}
