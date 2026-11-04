//! Comandos Tauri de imágenes.

use crate::docker::images::{self, ImageDto, ImageHistoryDto};
use crate::docker::PruneResultDto;
use crate::error::AppError;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub async fn images_list(state: State<'_, AppState>) -> Result<Vec<ImageDto>, AppError> {
    let client = state.client().await?;
    images::list(&client).await
}

#[tauri::command]
pub async fn image_inspect(
    state: State<'_, AppState>,
    id: String,
) -> Result<serde_json::Value, AppError> {
    let client = state.client().await?;
    images::inspect(&client, &id).await
}

#[tauri::command]
pub async fn image_history(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<ImageHistoryDto>, AppError> {
    let client = state.client().await?;
    images::history(&client, &id).await
}

#[tauri::command]
pub async fn image_remove(
    state: State<'_, AppState>,
    id: String,
    force: bool,
) -> Result<(), AppError> {
    let client = state.client().await?;
    images::remove(&client, &id, force).await
}

#[tauri::command]
pub async fn images_prune(
    state: State<'_, AppState>,
    all: bool,
) -> Result<PruneResultDto, AppError> {
    let client = state.client().await?;
    images::prune(&client, all).await
}

#[tauri::command]
pub async fn image_usage(state: State<'_, AppState>, id: String) -> Result<Vec<String>, AppError> {
    let client = state.client().await?;
    images::usage(&client, &id).await
}
